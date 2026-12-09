//! The WAV reader: 16-bit PCM mono at any sample rate, every other layout refused.

use crate::Error;

const PCM: u16 = 1;
const EXTENSIBLE: u16 = 0xFFFE;

/// The samples of a 16-bit PCM mono WAV file, as the file has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WavAudio {
    pub sample_rate: u32,
    pub samples: Vec<i16>,
}

impl WavAudio {
    /// The samples scaled to -1.0..1.0, the range whisper.cpp reads.
    pub fn to_f32(&self) -> Vec<f32> {
        self.samples
            .iter()
            .map(|&s| f32::from(s) / 32_768.0)
            .collect()
    }
}

/// Parses a RIFF/WAVE file; a data chunk longer than the file is read to its end.
pub fn read_wav(bytes: &[u8]) -> Result<WavAudio, Error> {
    if bytes.get(0..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
        return Err(Error::Wav("no RIFF/WAVE header"));
    }
    let mut sample_rate = None;
    let mut pos = 12;
    while let Some(header) = bytes.get(pos..pos + 8) {
        let declared = le_u32(header, 4) as usize;
        let body_start = pos + 8;
        let body_end = body_start.saturating_add(declared).min(bytes.len());
        let body = &bytes[body_start..body_end];
        match &header[0..4] {
            b"fmt " => sample_rate = Some(parse_fmt(body)?),
            b"data" => {
                let sample_rate = sample_rate.ok_or(Error::Wav("data chunk before fmt chunk"))?;
                let samples = body
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&pair| i16::from_le_bytes(pair))
                    .collect();
                return Ok(WavAudio {
                    sample_rate,
                    samples,
                });
            }
            _ => {}
        }
        // Chunks are padded to an even length.
        pos = body_end + (declared & 1);
    }
    Err(Error::Wav("no data chunk"))
}

/// Checks the fmt chunk and returns its sample rate; anything but 16-bit PCM mono is refused.
fn parse_fmt(body: &[u8]) -> Result<u32, Error> {
    if body.len() < 16 {
        return Err(Error::Wav("fmt chunk shorter than 16 bytes"));
    }
    let tag = le_u16(body, 0);
    // An extensible format keeps its real tag in the first two bytes of the sub-format GUID.
    let format = if tag == EXTENSIBLE && body.len() >= 26 {
        le_u16(body, 24)
    } else {
        tag
    };
    let channels = le_u16(body, 2);
    let bits = le_u16(body, 14);
    if format != PCM || channels != 1 || bits != 16 {
        return Err(Error::Format {
            format,
            channels,
            bits,
        });
    }
    match le_u32(body, 4) {
        0 => Err(Error::Wav("sample rate is 0")),
        rate => Ok(rate),
    }
}

fn le_u16(bytes: &[u8], at: usize) -> u16 {
    bytes
        .get(at..at + 2)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

fn le_u32(bytes: &[u8], at: usize) -> u32 {
    bytes
        .get(at..at + 4)
        .map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt_body(format: u16, channels: u16, rate: u32, bits: u16) -> Vec<u8> {
        let block = channels * bits / 8;
        let mut body = Vec::new();
        body.extend(format.to_le_bytes());
        body.extend(channels.to_le_bytes());
        body.extend(rate.to_le_bytes());
        body.extend((rate * u32::from(block)).to_le_bytes());
        body.extend(block.to_le_bytes());
        body.extend(bits.to_le_bytes());
        body
    }

    fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(body);
        if body.len() % 2 == 1 {
            out.push(0);
        }
        out
    }

    fn riff(chunks: &[Vec<u8>]) -> Vec<u8> {
        let body = chunks.concat();
        let mut out = b"RIFF".to_vec();
        out.extend((4 + body.len() as u32).to_le_bytes());
        out.extend(b"WAVE");
        out.extend(body);
        out
    }

    fn pcm_bytes(samples: &[i16]) -> Vec<u8> {
        samples.iter().flat_map(|s| s.to_le_bytes()).collect()
    }

    fn mono16(rate: u32, samples: &[i16]) -> Vec<u8> {
        riff(&[
            chunk(b"fmt ", &fmt_body(PCM, 1, rate, 16)),
            chunk(b"data", &pcm_bytes(samples)),
        ])
    }

    #[test]
    fn reads_16_bit_mono_pcm_at_its_rate() {
        let samples = [0, 1, -1, i16::MAX, i16::MIN, 1234];
        let audio = read_wav(&mono16(16_000, &samples)).unwrap();
        assert_eq!(
            audio,
            WavAudio {
                sample_rate: 16_000,
                samples: samples.to_vec()
            }
        );
    }

    #[test]
    fn reads_other_rates_without_resampling() {
        let audio = read_wav(&mono16(44_100, &[5, -5])).unwrap();
        assert_eq!(audio.sample_rate, 44_100);
    }

    #[test]
    fn skips_odd_sized_chunks_before_the_data() {
        let bytes = riff(&[
            chunk(b"fmt ", &fmt_body(PCM, 1, 16_000, 16)),
            chunk(b"LIST", b"INFOx"),
            chunk(b"data", &pcm_bytes(&[7, 8])),
        ]);
        assert_eq!(read_wav(&bytes).unwrap().samples, vec![7, 8]);
    }

    #[test]
    fn accepts_extensible_pcm() {
        let mut body = fmt_body(EXTENSIBLE, 1, 16_000, 16);
        body.extend([22, 0, 16, 0, 4, 0, 0, 0]);
        body.extend([
            1, 0, 0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xAA, 0, 0x38, 0x9B, 0x71,
        ]);
        let bytes = riff(&[chunk(b"fmt ", &body), chunk(b"data", &pcm_bytes(&[3]))]);
        assert_eq!(read_wav(&bytes).unwrap().samples, vec![3]);
    }

    #[test]
    fn refuses_layouts_other_than_16_bit_pcm_mono() {
        let cases = [
            (PCM, 2, 16, "stereo"),
            (PCM, 1, 8, "8-bit"),
            (3, 1, 32, "float"),
        ];
        for (format, channels, bits, what) in cases {
            let bytes = riff(&[
                chunk(b"fmt ", &fmt_body(format, channels, 16_000, bits)),
                chunk(b"data", &[0; 4]),
            ]);
            assert!(
                matches!(read_wav(&bytes), Err(Error::Format { .. })),
                "{what} was accepted"
            );
        }
    }

    #[test]
    fn refuses_bytes_that_are_not_a_wave_file() {
        assert!(matches!(read_wav(b"RIFX\0\0\0\0WAVE"), Err(Error::Wav(_))));
        assert!(matches!(read_wav(b"short"), Err(Error::Wav(_))));
    }

    #[test]
    fn refuses_a_file_without_data() {
        let bytes = riff(&[chunk(b"fmt ", &fmt_body(PCM, 1, 16_000, 16))]);
        assert!(matches!(read_wav(&bytes), Err(Error::Wav("no data chunk"))));
    }

    #[test]
    fn reads_a_data_chunk_that_runs_past_the_end_to_the_end() {
        let mut bytes = mono16(16_000, &[10, 20, 30]);
        bytes.truncate(bytes.len() - 2);
        let declared = u32::try_from(bytes.len()).unwrap();
        bytes[40..44].copy_from_slice(&(declared + 100).to_le_bytes());
        assert_eq!(read_wav(&bytes).unwrap().samples, vec![10, 20]);
    }

    #[test]
    fn scales_samples_to_unit_range() {
        let audio = WavAudio {
            sample_rate: 16_000,
            samples: vec![i16::MIN, 0, 16_384],
        };
        assert_eq!(audio.to_f32(), vec![-1.0, 0.0, 0.5]);
    }
}
