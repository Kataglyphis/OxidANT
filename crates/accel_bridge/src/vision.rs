//! The detector's maths for the engine, in the C++ namespace `kataglyphis::oxidant::accel::vision`:
//! `kataglyphis_vision_core`'s preprocessing, its decoder of every layout and the COCO names. The engine keeps its own
//! types and its ONNX Runtime session; a frame, the tensor and the model's output are borrowed, never copied.

use kataglyphis_core::coco;
use kataglyphis_vision_core::{self as vision, DecodeError, ImageMapping};

use crate::{guarded, nothing};

#[allow(unsafe_code)]
#[cxx::bridge(namespace = "kataglyphis::oxidant::accel::vision")]
pub mod ffi {
    /// Why a call was refused, as far as the engine's `OnnxError` tells the reasons apart.
    #[derive(Debug)]
    enum Status {
        Ok = 0,
        /// The engine's `InvalidInputShape`: a frame, an input size or a mapping that cannot be read.
        InvalidInput = 1,
        /// The engine's `InvalidOutputShape`: an output the layout cannot read.
        InvalidOutput = 2,
        /// OxidANT panicked; its record says why.
        Failed = 3,
    }

    /// The engine's `YoloOutputLayout`, value for value; `Unnamed` is its `Auto`, which no output can be decoded by.
    #[derive(Debug)]
    enum Layout {
        CxcywhObjectnessScores = 0,
        XyxyScoreClass = 1,
        CxcywhScoresByAnchor = 2,
        Unnamed = 3,
    }

    /// The byte order of a frame's pixels.
    #[derive(Debug)]
    enum PixelFormat {
        Rgb = 0,
        Rgba = 1,
    }

    /// One frame: rows `row_stride_bytes` apart, 0 for packed ones, from `plane_offset_bytes` on.
    struct Frame<'a> {
        data: &'a [u8],
        format: PixelFormat,
        width: u32,
        height: u32,
        row_stride_bytes: usize,
        plane_offset_bytes: usize,
    }

    /// The model's input and how a frame is fitted into it: letterboxed or stretched.
    #[derive(Clone, Copy, Debug)]
    struct Input {
        width: u32,
        height: u32,
        letterbox: bool,
    }

    /// Where a frame went in the model's input, and its size.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Mapping {
        scale_x: f32,
        scale_y: f32,
        pad_x: f32,
        pad_y: f32,
        frame_width: u32,
        frame_height: u32,
    }

    /// The values the tensor of a frame needs, for the engine to size its buffer; 0 for a refused frame.
    #[derive(Debug)]
    struct TensorLen {
        status: Status,
        values: usize,
    }

    /// The mapping of a preprocessed frame; the default one for a refused frame.
    #[derive(Debug)]
    struct Preprocessed {
        status: Status,
        mapping: Mapping,
    }

    /// How a model's output is read.
    #[derive(Clone, Copy, Debug)]
    struct Options {
        layout: Layout,
        score_threshold: f32,
        iou_threshold: f32,
        class_count: usize,
        /// Leaves one box per object of an end-to-end model; without it every row stays, as ModelANT's contract asks.
        one_per_object: bool,
    }

    /// One detection, its corners in frame pixels.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Detection {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        score: f32,
        class_id: i32,
    }

    /// The detections of one output; none for one that was refused.
    #[derive(Debug)]
    struct Decoded {
        status: Status,
        detections: Vec<Detection>,
    }

    extern "Rust" {
        /// Checks a frame against an input size before the engine sizes its buffer by the answer.
        fn tensor_len(frame: &Frame, input: &Input) -> TensorLen;
        /// Writes a frame as the model's NCHW tensor into a buffer of exactly `tensor_len` values.
        fn preprocess(frame: &Frame, input: &Input, tensor: &mut [f32]) -> Preprocessed;
        /// Decodes a `[rows, values]` or `[1, rows, values]` output, raw heads with their overlaps suppressed.
        fn decode(shape: &[usize], output: &[f32], options: &Options, mapping: &Mapping)
            -> Decoded;
        /// The layout a model's `kataglyphis.output` metadata names, or `Unnamed`.
        fn layout_from_metadata(value: &[u8]) -> Layout;
        /// The COCO name of a class, or an empty one for a class the list lacks.
        fn coco_class_name(class_id: i32) -> &'static str;
    }
}

/// Never unwinds into C++, like every bridged call.
pub fn tensor_len(frame: &ffi::Frame, input: &ffi::Input) -> ffi::TensorLen {
    guarded(
        || {
            let needed = vision_frame(frame)
                .and_then(|f| vision::tensor_len(&f, input.width, input.height).ok());
            let (status, values) = match needed {
                Some(values) => (ffi::Status::Ok, values),
                None => (ffi::Status::InvalidInput, 0),
            };
            ffi::TensorLen { status, values }
        },
        |reason| ffi::TensorLen {
            status: failed(&reason),
            values: 0,
        },
    )
}

pub fn preprocess(frame: &ffi::Frame, input: &ffi::Input, tensor: &mut [f32]) -> ffi::Preprocessed {
    guarded(
        || {
            let mode = if input.letterbox {
                vision::ResizeMode::Letterbox
            } else {
                vision::ResizeMode::Stretch
            };
            let mapped = vision_frame(frame).and_then(|f| {
                vision::preprocess_frame_to_slice(&f, input.width, input.height, mode, tensor).ok()
            });
            match mapped {
                Some(mapping) => ffi::Preprocessed {
                    status: ffi::Status::Ok,
                    mapping: engine_mapping(mapping),
                },
                None => unmapped(ffi::Status::InvalidInput),
            }
        },
        |reason| unmapped(failed(&reason)),
    )
}

pub fn decode(
    shape: &[usize],
    output: &[f32],
    options: &ffi::Options,
    mapping: &ffi::Mapping,
) -> ffi::Decoded {
    guarded(
        || {
            let Some(layout) = vision_layout(options.layout) else {
                return undecoded(ffi::Status::InvalidOutput);
            };
            let read = if options.one_per_object {
                vision::decode_objects
            } else {
                vision::decode
            };
            let options = vision::DecodeOptions {
                layout,
                score_threshold: options.score_threshold,
                iou_threshold: options.iou_threshold,
                class_count: options.class_count,
            };
            match read(shape, output, &options, vision_mapping(mapping)) {
                Ok(found) => ffi::Decoded {
                    status: ffi::Status::Ok,
                    detections: found.iter().map(engine_detection).collect(),
                },
                Err(DecodeError::NoFrame) => undecoded(ffi::Status::InvalidInput),
                Err(_) => undecoded(ffi::Status::InvalidOutput),
            }
        },
        |reason| undecoded(failed(&reason)),
    )
}

pub fn layout_from_metadata(value: &[u8]) -> ffi::Layout {
    guarded(
        || {
            let named = std::str::from_utf8(value)
                .ok()
                .and_then(vision::OutputLayout::from_metadata);
            named.map_or(ffi::Layout::Unnamed, engine_layout)
        },
        |_| ffi::Layout::Unnamed,
    )
}

pub fn coco_class_name(class_id: i32) -> &'static str {
    guarded(|| coco::name(class_id.into()).unwrap_or_default(), nothing)
}

/// `None` for a pixel format this bridge does not name, which only a cast could make.
fn vision_frame<'a>(frame: &ffi::Frame<'a>) -> Option<vision::Frame<'a>> {
    let format = match frame.format {
        ffi::PixelFormat::Rgb => vision::PixelFormat::Rgb,
        ffi::PixelFormat::Rgba => vision::PixelFormat::Rgba,
        _ => return None,
    };
    Some(vision::Frame {
        data: frame.data,
        format,
        width: frame.width,
        height: frame.height,
        row_stride_bytes: frame.row_stride_bytes,
        plane_offset_bytes: frame.plane_offset_bytes,
    })
}

fn vision_layout(layout: ffi::Layout) -> Option<vision::OutputLayout> {
    match layout {
        ffi::Layout::CxcywhObjectnessScores => Some(vision::OutputLayout::CxcywhObjectnessScores),
        ffi::Layout::XyxyScoreClass => Some(vision::OutputLayout::XyxyScoreClass),
        ffi::Layout::CxcywhScoresByAnchor => Some(vision::OutputLayout::CxcywhScoresByAnchor),
        _ => None,
    }
}

fn engine_layout(layout: vision::OutputLayout) -> ffi::Layout {
    match layout {
        vision::OutputLayout::CxcywhObjectnessScores => ffi::Layout::CxcywhObjectnessScores,
        vision::OutputLayout::XyxyScoreClass => ffi::Layout::XyxyScoreClass,
        vision::OutputLayout::CxcywhScoresByAnchor => ffi::Layout::CxcywhScoresByAnchor,
    }
}

fn engine_mapping(m: ImageMapping) -> ffi::Mapping {
    ffi::Mapping {
        scale_x: m.scale_x,
        scale_y: m.scale_y,
        pad_x: m.pad_x,
        pad_y: m.pad_y,
        frame_width: m.src_w,
        frame_height: m.src_h,
    }
}

fn vision_mapping(m: &ffi::Mapping) -> ImageMapping {
    ImageMapping {
        src_w: m.frame_width,
        src_h: m.frame_height,
        scale_x: m.scale_x,
        scale_y: m.scale_y,
        pad_x: m.pad_x,
        pad_y: m.pad_y,
    }
}

fn engine_detection(d: &vision::Detection) -> ffi::Detection {
    ffi::Detection {
        x1: d.x1,
        y1: d.y1,
        x2: d.x2,
        y2: d.y2,
        score: d.score,
        // Below the class count, which the engine keeps in an int; a larger one saturates instead of wrapping.
        class_id: i32::try_from(d.class_id).unwrap_or(i32::MAX),
    }
}

/// The reason reaches the engine as a log record, like every bridged call's.
fn failed(reason: &str) -> ffi::Status {
    log::error!("OxidANT panicked: {reason}");
    ffi::Status::Failed
}

fn unmapped(status: ffi::Status) -> ffi::Preprocessed {
    ffi::Preprocessed {
        status,
        mapping: ffi::Mapping::default(),
    }
}

fn undecoded(status: ffi::Status) -> ffi::Decoded {
    ffi::Decoded {
        status,
        detections: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
