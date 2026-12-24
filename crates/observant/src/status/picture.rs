//! The latest annotated frame and the snapshot `/snapshot.jpg` answers with.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use gstreamer as gst;

use super::Status;

/// The picture's size and rate, and the last one pushed.
#[derive(Default)]
pub(super) struct Picture {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) fps: u32,
    frame: Mutex<Option<gst::Buffer>>,
    /// Counts the frames pushed, so a snapshot is encoded once per frame however often it is asked for.
    pub(super) frame_seq: AtomicU64,
    /// The last snapshot and the frame it shows; its lock lets one encode run at a time.
    snapshot: Mutex<Option<(u64, bytes::Bytes)>>,
}

impl Picture {
    pub(super) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ..Self::default()
        }
    }
}

impl Status {
    /// The camera's frame rate, for `/healthz`.
    pub fn at_fps(mut self, fps: u32) -> Self {
        self.picture.fps = fps;
        self
    }

    /// Keeps a reference to the frame just pushed; a buffer is refcounted, so this copies nothing.
    pub fn set_frame(&self, frame: &gst::Buffer) {
        if let Ok(mut current) = self.picture.frame.lock() {
            *current = Some(frame.clone());
            self.picture.frame_seq.fetch_add(1, Ordering::Relaxed);
        }
        if let Ok(mut last) = self.last_frame.lock() {
            *last = Some(Instant::now());
        }
    }

    /// The latest annotated frame as JPEG, or `None` before the first frame; encoded once per frame,
    /// one encode at a time, so a client asking in a loop cannot starve detection.
    pub fn snapshot_jpeg(&self) -> anyhow::Result<Option<bytes::Bytes>> {
        let mut cached = self
            .picture
            .snapshot
            .lock()
            .map_err(|_| anyhow::anyhow!("snapshot lock"))?;
        let (seq, buffer) = match self.picture.frame.lock() {
            Ok(frame) => (
                self.picture.frame_seq.load(Ordering::Relaxed),
                frame.clone(),
            ),
            Err(_) => return Ok(None),
        };
        let Some(buffer) = buffer else {
            return Ok(None);
        };
        if let Some((at, jpeg)) = cached.as_ref() {
            if *at == seq {
                return Ok(Some(jpeg.clone()));
            }
        }
        let map = buffer
            .map_readable()
            .map_err(|_| anyhow::anyhow!("map frame"))?;
        let i420 = map
            .as_slice()
            .get(..crate::frame::size(self.picture.width, self.picture.height))
            .ok_or_else(|| anyhow::anyhow!("frame smaller than its caps"))?;
        let rgba = crate::frame::to_rgba(i420, self.picture.width, self.picture.height);
        let jpeg = bytes::Bytes::from(encode_jpeg(&rgba, self.picture.width, self.picture.height)?);
        *cached = Some((seq, jpeg.clone()));
        Ok(Some(jpeg))
    }
}

/// RGBA to JPEG; the alpha channel is dropped, as JPEG has none.
pub fn encode_jpeg(rgba: &[u8], width: u32, height: u32) -> anyhow::Result<Vec<u8>> {
    let pixels = (width as usize) * (height as usize);
    anyhow::ensure!(
        rgba.len() >= pixels * 4,
        "frame smaller than {width}x{height}"
    );
    let (rgba_pixels, _) = rgba[..pixels * 4].as_chunks::<4>();
    let rgb: Vec<u8> = rgba_pixels
        .iter()
        .flat_map(|&[r, g, b, _]| [r, g, b])
        .collect();
    let mut out = Vec::with_capacity(pixels / 4);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode(
        &rgb,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_is_a_jpeg_of_the_last_frame() {
        gst::init().unwrap();
        let status = Status::new("Cam", false, 16, 8);
        assert!(status.snapshot_jpeg().unwrap().is_none());
        status.set_frame(&gst::Buffer::from_mut_slice(vec![
            200u8;
            crate::frame::size(16, 8)
        ]));
        let jpeg = status.snapshot_jpeg().unwrap().unwrap();
        assert_eq!(&jpeg[..2], &[0xFF, 0xD8]);
        // Asked again for the same frame: the very same bytes, no second encode.
        let again = status.snapshot_jpeg().unwrap().unwrap();
        assert_eq!(again.as_ptr(), jpeg.as_ptr());
        status.set_frame(&gst::Buffer::from_mut_slice(vec![
            20u8;
            crate::frame::size(16, 8)
        ]));
        let next = status.snapshot_jpeg().unwrap().unwrap();
        assert_ne!(next.as_ptr(), jpeg.as_ptr());
        assert_ne!(next, jpeg);
    }
}
