//! What ModelANT's cases leave open: odd shapes, values that are no numbers, and the order of cutting and suppressing.

use super::*;

const NAN: f32 = f32::NAN;
const INF: f32 = f32::INFINITY;

fn frame(src_w: u32, src_h: u32) -> ImageMapping {
    ImageMapping {
        src_w,
        src_h,
        scale_x: 1.0,
        scale_y: 1.0,
        pad_x: 0.0,
        pad_y: 0.0,
    }
}

fn options(layout: OutputLayout, class_count: usize) -> DecodeOptions {
    DecodeOptions {
        layout,
        score_threshold: 0.5,
        iou_threshold: 0.45,
        class_count,
    }
}

/// Candidates as the columns of `[1, 4 + classes, anchors]`.
fn columns(candidates: &[&[f32]]) -> ([usize; 3], Vec<f32>) {
    let channels = candidates[0].len();
    let data = (0..channels)
        .flat_map(|channel| candidates.iter().map(move |c| c[channel]))
        .collect();
    ([1, channels, candidates.len()], data)
}

fn corners(d: &Detection) -> [f32; 4] {
    [d.x1, d.y1, d.x2, d.y2]
}

#[test]
fn every_layout_has_the_name_the_metadata_uses() {
    for layout in OutputLayout::ALL {
        assert_eq!(OutputLayout::from_metadata(layout.as_str()), Some(layout));
    }
    for other in ["", "XYXY_SCORE_CLASS", "xyxy_score_class ", "auto"] {
        assert_eq!(OutputLayout::from_metadata(other), None, "{other:?}");
    }
}

#[test]
fn anchor_columns_keep_the_strongest_of_an_overlap_and_map_to_the_frame() {
    let (shape, data) = columns(&[
        &[10.0, 20.0, 4.0, 6.0, 0.1, 0.9, 0.2],
        &[10.5, 20.0, 4.0, 6.0, 0.1, 0.8, 0.2],
        &[50.0, 50.0, 2.0, 2.0, 0.3, 0.4, 0.2],
        &[30.0, 5.0, 2.0, 4.0, 0.0, 0.0, 0.7],
    ]);
    let half = ImageMapping {
        scale_x: 0.5,
        scale_y: 0.5,
        ..frame(200, 200)
    };
    let found = decode(
        &shape,
        &data,
        &options(OutputLayout::CxcywhScoresByAnchor, 3),
        half,
    )
    .unwrap();
    let kept: Vec<_> = found.iter().map(|d| (d.class_id, d.score)).collect();
    assert_eq!(kept, [(1, 0.9), (2, 0.7)]);
    assert_eq!(corners(&found[0]), [16.0, 34.0, 24.0, 46.0]);
}

/// Uncut the two overlap at 3/7 and both stay; cut first they would be one sliver, and one would go.
#[test]
fn boxes_are_suppressed_before_they_are_cut() {
    let (shape, data) = columns(&[
        &[-10.0, 5.0, 30.0, 10.0, 0.9],
        &[-30.0, 5.0, 70.0, 10.0, 0.8],
    ]);
    let found = decode(
        &shape,
        &data,
        &options(OutputLayout::CxcywhScoresByAnchor, 1),
        frame(64, 64),
    )
    .unwrap();
    assert_eq!(found.len(), 2);
    for detection in &found {
        assert_eq!(corners(detection), [0.0, 0.0, 5.0, 10.0]);
    }
}

#[test]
fn a_row_without_class_scores_is_judged_by_its_objectness() {
    let layout = OutputLayout::CxcywhObjectnessScores;
    let row = [10.0, 10.0, 4.0, 4.0, 0.8];
    for (classes, shape) in [(80, [1, 5]), (0, [1, 5])] {
        let found = decode(&shape, &row, &options(layout, classes), frame(64, 64)).unwrap();
        assert_eq!((found[0].class_id, found[0].score), (0, 0.8));
    }
    // Scores past the class count name no class: the 0.9 is not read.
    let wide = [10.0, 10.0, 4.0, 4.0, 1.0, 0.6, 0.9];
    let found = decode(&[1, 7], &wide, &options(layout, 1), frame(64, 64)).unwrap();
    assert_eq!((found[0].class_id, found[0].score), (0, 0.6));
}

#[test]
fn a_value_that_is_no_number_or_a_negative_side_is_no_box() {
    let layout = OutputLayout::CxcywhObjectnessScores;
    let rows: [[f32; 7]; 10] = [
        [1.0, 1.0, 1.0, 1.0, NAN, 0.9, 0.0],
        [1.0, 1.0, 1.0, 1.0, INF, 0.9, 0.0],
        [NAN, 1.0, 1.0, 1.0, 0.9, 0.9, 0.0],
        [1.0, INF, 1.0, 1.0, 0.9, 0.9, 0.0],
        [1.0, 1.0, -INF, 1.0, 0.9, 0.9, 0.0],
        [1.0, 1.0, 1.0, 1.0, 0.9, NAN, NAN],
        [1.0, 1.0, 1.0, 1.0, 0.9, INF, 0.0],
        [9.0, 9.0, -4.0, 4.0, 0.9, 0.9, 0.0],
        [9.0, 9.0, 4.0, -4.0, 0.9, 0.9, 0.0],
        // A point has no side, and stays, as an end-to-end row's does.
        [9.0, 9.0, 0.0, 0.0, 0.9, 0.9, 0.0],
    ];
    let found = decode(
        &[10, 7],
        rows.as_flattened(),
        &options(layout, 2),
        frame(64, 64),
    )
    .unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(corners(&found[0]), [9.0; 4]);
}

/// Finite values whose corners are not: the box is the whole frame, never NaN.
#[test]
fn a_box_past_every_float_is_cut_to_the_frame() {
    let row = [f32::MAX, 0.0, f32::MAX, f32::MAX, 0.9, 0.9];
    let layout = OutputLayout::CxcywhObjectnessScores;
    let tiny = ImageMapping {
        scale_x: 1e-3,
        scale_y: 1e-3,
        ..frame(64, 48)
    };
    let found = decode(&[1, 6], &row, &options(layout, 1), tiny).unwrap();
    assert_eq!(corners(&found[0]), [64.0, 0.0, 64.0, 48.0]);
    let unscaled = ImageMapping {
        scale_x: 0.0,
        scale_y: 0.0,
        ..frame(64, 48)
    };
    let origin = [0.0, 0.0, 0.0, 0.0, 0.9, 0.9];
    let found = decode(&[1, 6], &origin, &options(layout, 1), unscaled).unwrap();
    assert_eq!(corners(&found[0]), [0.0; 4]);
}

#[test]
fn end_to_end_rows_keep_their_order_and_their_overlaps() {
    let rows = [
        [10.0, 10.0, 50.0, 50.0, 0.6, 15.0],
        [11.0, 10.0, 50.0, 50.0, 0.9, 15.0],
    ];
    let found = decode(
        &[1, 2, 6],
        rows.as_flattened(),
        &options(OutputLayout::XyxyScoreClass, 80),
        frame(64, 64),
    )
    .unwrap();
    assert_eq!(
        found.iter().map(|d| d.score).collect::<Vec<_>>(),
        [0.6, 0.9]
    );
}

#[test]
fn a_shape_the_layout_cannot_read_is_named() {
    let refuse = |shape: &[usize], values: usize, layout, classes| {
        decode(
            shape,
            &vec![0.0; values],
            &options(layout, classes),
            frame(64, 64),
        )
        .unwrap_err()
    };
    use OutputLayout::{CxcywhObjectnessScores, CxcywhScoresByAnchor, XyxyScoreClass};
    assert_eq!(
        refuse(&[2, 4], 8, CxcywhObjectnessScores, 2),
        DecodeError::TooFewColumns {
            shape: vec![2, 4],
            needed: 5
        }
    );
    assert_eq!(
        refuse(&[2, 5], 10, XyxyScoreClass, 2),
        DecodeError::TooFewColumns {
            shape: vec![2, 5],
            needed: 6
        }
    );
    // One class too few would read the next anchor's values, one too many would drop its scores.
    for classes in [2, 4, usize::MAX] {
        let error = refuse(&[1, 7, 3], 21, CxcywhScoresByAnchor, classes);
        assert_eq!(
            error,
            DecodeError::ClassCount {
                shape: vec![1, 7, 3],
                class_count: classes
            }
        );
        assert!(error.to_string().contains("7, 3"), "{error}");
    }
    for layout in OutputLayout::ALL {
        for (shape, values) in [
            (&[2, 7, 1][..], 14),
            (&[7][..], 7),
            (&[1, 7, 2][..], 13),
            (&[1, 7, 2][..], 15),
            (&[usize::MAX, 7][..], 0),
        ] {
            refuse(shape, values, layout, 3);
        }
    }
}

#[test]
fn a_mapping_without_a_frame_is_refused_before_any_row_is_read() {
    for mapping in [frame(0, 0), frame(64, 0), frame(0, 64)] {
        for layout in OutputLayout::ALL {
            let refused = decode(&[9], &[], &options(layout, 1), mapping);
            assert_eq!(refused, Err(DecodeError::NoFrame));
        }
    }
}

#[test]
fn an_output_without_rows_or_anchors_has_no_detections() {
    for (shape, layout) in [
        ([1, 0, 6], OutputLayout::XyxyScoreClass),
        ([1, 0, 6], OutputLayout::CxcywhObjectnessScores),
        ([1, 6, 0], OutputLayout::CxcywhScoresByAnchor),
    ] {
        assert_eq!(
            decode(&shape, &[], &options(layout, 2), frame(64, 64)),
            Ok(vec![])
        );
    }
}

/// Two cats, and a second box on the first.
#[test]
fn one_box_per_object_is_a_step_after_the_decode() {
    let rows = [
        [0.0, 495.0, 822.0, 959.0, 0.93, 15.0],
        [376.0, 502.0, 819.0, 958.0, 0.63, 15.0],
        [64.0, 75.0, 547.0, 761.0, 0.52, 15.0],
    ]
    .concat();
    let options = options(OutputLayout::XyxyScoreClass, 80);
    let scores = |found: Result<Vec<Detection>, DecodeError>| {
        let found = found.unwrap();
        found.iter().map(|d| d.score).collect::<Vec<_>>()
    };
    let mapping = frame(900, 967);
    let shape = [1, 3, 6];
    assert_eq!(
        scores(decode(&shape, &rows, &options, mapping)),
        [0.93, 0.63, 0.52]
    );
    assert_eq!(
        scores(decode_objects(&shape, &rows, &options, mapping)),
        [0.93, 0.52]
    );
}

/// The boxes share 0.6: more than the end-to-end limit, less than the one this caller chose.
#[test]
fn a_raw_head_keeps_the_callers_own_limit() {
    let rows = [
        [50.0, 50.0, 40.0, 40.0, 1.0, 0.9],
        [60.0, 50.0, 40.0, 40.0, 1.0, 0.8],
    ]
    .concat();
    let options = DecodeOptions {
        iou_threshold: 0.7,
        ..options(OutputLayout::CxcywhObjectnessScores, 1)
    };
    let found = decode_objects(&[1, 2, 6], &rows, &options, frame(100, 100)).unwrap();
    assert_eq!(found.len(), 2);
}
