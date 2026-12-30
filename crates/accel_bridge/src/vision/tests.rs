//! The vision area as the engine calls it: its numbers, its refusals and one picture there and back.

use super::*;

fn frame(data: &[u8]) -> ffi::Frame<'_> {
    ffi::Frame {
        data,
        format: ffi::PixelFormat::Rgb,
        width: 2,
        height: 2,
        row_stride_bytes: 0,
        plane_offset_bytes: 0,
    }
}

const INPUT: ffi::Input = ffi::Input {
    width: 4,
    height: 2,
    letterbox: true,
};

fn options(layout: ffi::Layout) -> ffi::Options {
    ffi::Options {
        layout,
        score_threshold: 0.5,
        iou_threshold: 0.45,
        class_count: 2,
        one_per_object: false,
    }
}

#[test]
fn an_extra_box_goes_only_where_the_engine_asks() {
    let rows = [
        [0.0, 0.0, 10.0, 10.0, 0.9, 1.0],
        [0.0, 0.0, 10.0, 9.0, 0.8, 1.0],
    ]
    .concat();
    let mapping = ffi::Mapping {
        scale_x: 1.0,
        scale_y: 1.0,
        frame_width: 20,
        frame_height: 20,
        ..Default::default()
    };
    let every_row = options(ffi::Layout::XyxyScoreClass);
    let one_each = ffi::Options {
        one_per_object: true,
        ..every_row
    };
    let boxes = |options| {
        decode(&[1, 2, 6], &rows, options, &mapping)
            .detections
            .len()
    };
    assert_eq!((boxes(&every_row), boxes(&one_each)), (2, 1));
}

#[test]
fn a_letterboxed_frame_and_its_boxes_map_there_and_back() {
    let pixels: Vec<u8> = (0..12).collect();
    let frame = frame(&pixels);
    let needed = tensor_len(&frame, &INPUT);
    assert_eq!((needed.status, needed.values), (ffi::Status::Ok, 24));
    let mut tensor = vec![9.0; needed.values];
    let done = preprocess(&frame, &INPUT, &mut tensor);
    assert_eq!(done.status, ffi::Status::Ok);
    let grey = 114.0 / 255.0;
    assert_eq!(tensor[..4], [grey, 0.0, 3.0 / 255.0, grey]);
    let mapping = ffi::Mapping {
        scale_x: 1.0,
        scale_y: 1.0,
        pad_x: 1.0,
        pad_y: 0.0,
        frame_width: 2,
        frame_height: 2,
    };
    assert_eq!(done.mapping, mapping);

    let row = [2.0, 1.0, 2.0, 2.0, 1.0, 0.25, 0.75];
    let found = decode(
        &[1, 1, 7],
        &row,
        &options(ffi::Layout::CxcywhObjectnessScores),
        &mapping,
    );
    assert_eq!(found.status, ffi::Status::Ok);
    let whole = ffi::Detection {
        x1: 0.0,
        y1: 0.0,
        x2: 2.0,
        y2: 2.0,
        score: 0.75,
        class_id: 1,
    };
    assert_eq!(found.detections, [whole]);
}

#[test]
fn a_frame_that_cannot_be_read_is_an_invalid_input() {
    let short = [0_u8; 11];
    let unknown = ffi::Frame {
        format: ffi::PixelFormat { repr: 9 },
        ..frame(&[0; 12])
    };
    for frame in [frame(&short), unknown] {
        let needed = tensor_len(&frame, &INPUT);
        assert_eq!(
            (needed.status, needed.values),
            (ffi::Status::InvalidInput, 0)
        );
        let done = preprocess(&frame, &INPUT, &mut [0.0; 24]);
        assert_eq!(done.status, ffi::Status::InvalidInput);
        assert_eq!(done.mapping, ffi::Mapping::default());
    }
    let wrong_buffer = preprocess(&frame(&[0; 12]), &INPUT, &mut [0.0; 23]);
    assert_eq!(wrong_buffer.status, ffi::Status::InvalidInput);
}

#[test]
fn an_output_the_layout_cannot_read_and_a_mapping_without_a_frame_have_statuses_of_their_own() {
    let on_a_frame = ffi::Mapping {
        scale_x: 1.0,
        scale_y: 1.0,
        frame_width: 8,
        frame_height: 8,
        ..ffi::Mapping::default()
    };
    let row = [0.0; 6];
    for layout in [
        ffi::Layout::CxcywhScoresByAnchor,
        ffi::Layout::Unnamed,
        ffi::Layout { repr: 42 },
    ] {
        let refused = decode(&[1, 1, 6], &row, &options(layout), &on_a_frame);
        assert_eq!(refused.status, ffi::Status::InvalidOutput, "{layout:?}");
        assert!(refused.detections.is_empty());
    }
    let corners = options(ffi::Layout::XyxyScoreClass);
    let no_frame = decode(&[1, 1, 6], &row, &corners, &ffi::Mapping::default());
    assert_eq!(no_frame.status, ffi::Status::InvalidInput);
    assert_eq!(
        decode(&[1, 1, 6], &row, &corners, &on_a_frame).status,
        ffi::Status::Ok
    );
}

#[test]
fn a_layout_comes_from_its_metadata_name_and_a_class_from_the_shared_list() {
    for (name, layout) in [
        (&b"xyxy_score_class"[..], ffi::Layout::XyxyScoreClass),
        (
            b"cxcywh_objectness_scores",
            ffi::Layout::CxcywhObjectnessScores,
        ),
        (
            b"cxcywh_scores_by_anchor",
            ffi::Layout::CxcywhScoresByAnchor,
        ),
        (b"", ffi::Layout::Unnamed),
        (b"auto", ffi::Layout::Unnamed),
        (b"\xff", ffi::Layout::Unnamed),
    ] {
        assert_eq!(layout_from_metadata(name), layout, "{name:?}");
    }
    assert_eq!((coco_class_name(0), coco_class_name(15)), ("person", "cat"));
    for outside in [-1, 80, i32::MIN, i32::MAX] {
        assert_eq!(coco_class_name(outside), "", "{outside}");
    }
}

#[test]
fn a_stretched_frame_keeps_its_colours_and_drops_the_fourth_byte() {
    let red = [255, 0, 0, 9].repeat(4);
    let rgba = ffi::Frame {
        format: ffi::PixelFormat::Rgba,
        ..frame(&red)
    };
    let stretched = ffi::Input {
        letterbox: false,
        ..INPUT
    };
    let mut tensor = vec![0.5; tensor_len(&rgba, &stretched).values];
    assert_eq!(tensor.len(), 3 * 4 * 2);
    let done = preprocess(&rgba, &stretched, &mut tensor);
    assert_eq!(done.status, ffi::Status::Ok);
    assert_eq!((done.mapping.scale_x, done.mapping.scale_y), (2.0, 1.0));
    // No bar is left at the side, which a letterbox fills with grey.
    assert_eq!(tensor[..8], [1.0; 8]);
    assert_eq!(tensor[8..], [0.0; 16]);
}

#[test]
fn a_panic_has_a_status_of_its_own() {
    assert_eq!(failed("index out of bounds"), ffi::Status::Failed);
}
