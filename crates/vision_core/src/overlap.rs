//! The step after the decode: a box on a better one of its class goes. ModelANT's rule 4 keeps it in the decode itself.

use crate::detection::Detection;

/// Two boxes of one class that share more than this, as intersection over union, show one object. Real pairs reached 0.47,
/// the weakest repeat 0.53; against the smaller box, a group's box would take the animals in it (docs/running.md).
pub const SAME_OBJECT_IOU: f32 = 0.5;

/// The area of an x1, y1, x2, y2 box; 0 when its corners are not in order.
pub fn area(b: &[f32; 4]) -> f32 {
    (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0)
}

/// Intersection over union of two x1, y1, x2, y2 boxes; 0 for two points.
pub fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let shared = area(&[
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]);
    let union = area(a) + area(b) - shared;
    if union > 0.0 {
        shared / union
    } else {
        0.0
    }
}

/// `detections` in their order, each object once: a box goes when it lies on a better one of its class that stays.
pub fn without_extra_boxes(detections: Vec<Detection>) -> Vec<Detection> {
    let mut kept = best_first(detections, SAME_OBJECT_IOU);
    kept.sort_unstable_by_key(|&(row, _)| row);
    kept.into_iter().map(|(_, d)| d).collect()
}

/// Each box with its row, by descending score, without those that share more than `limit` with a better one of their class
/// that stays.
pub(crate) fn best_first(detections: Vec<Detection>, limit: f32) -> Vec<(usize, Detection)> {
    let corners = |d: &Detection| [d.x1, d.y1, d.x2, d.y2];
    let mut ranked: Vec<(usize, Detection)> = detections.into_iter().enumerate().collect();
    // Stable, so of two equal scores the earlier row stays, as in ModelANT's raw heads.
    ranked.sort_by(|(_, a), (_, b)| b.score.total_cmp(&a.score));
    let mut kept: Vec<(usize, Detection)> = Vec::with_capacity(ranked.len().min(64));
    for (row, d) in ranked {
        let extra = kept.iter().any(|(_, better)| {
            better.class_id == d.class_id && iou(&corners(better), &corners(&d)) > limit
        });
        if !extra {
            kept.push((row, d));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAT: i64 = 15;

    fn found(rows: &[([f32; 4], f32, i64)]) -> Vec<Detection> {
        rows.iter()
            .map(|&([x1, y1, x2, y2], score, class_id)| Detection {
                x1,
                y1,
                x2,
                y2,
                score,
                class_id,
            })
            .collect()
    }

    fn scores(detections: Vec<Detection>) -> Vec<f32> {
        without_extra_boxes(detections)
            .iter()
            .map(|d| d.score)
            .collect()
    }

    /// DEIM-D-FINE-N's rows for OmniAccelerANT's example picture: two cats, a second box on each and one round both.
    #[test]
    fn five_boxes_on_the_apps_two_cats_become_two() {
        let rows = found(&[
            ([0.0, 495.39, 821.78, 959.46], 0.935, CAT),
            ([63.95, 75.18, 546.99, 760.62], 0.521, CAT),
            ([3.46, 75.83, 543.26, 789.57], 0.390, CAT),
            ([375.73, 502.31, 819.29, 958.3], 0.333, CAT),
            ([0.38, 82.62, 824.16, 958.63], 0.296, CAT),
        ]);
        assert_eq!(scores(rows), [0.935, 0.521]);
    }

    /// The model's rows for ModelANT's two_cats.png: the cats share 0.47, and the third box is half of the one behind.
    #[test]
    fn a_cat_behind_another_stays_and_its_second_box_goes() {
        let rows = found(&[
            ([0.32, 234.32, 472.61, 643.2], 0.89, CAT),
            ([1.22, 2.08, 480.0, 648.47], 0.58, 57),
            ([0.68, 1.47, 311.23, 654.07], 0.56, CAT),
            ([1.22, 2.08, 480.0, 648.47], 0.30, 56),
            ([10.42, 1.16, 311.04, 385.15], 0.28, CAT),
        ]);
        // The couch and the chair share one box; only a class of its own counts.
        assert_eq!(scores(rows), [0.89, 0.58, 0.56, 0.30]);
    }

    /// The photo cats-midnight-rail: a sure box round two animals must not take each one's own, though it holds both whole.
    #[test]
    fn a_box_round_two_animals_leaves_each_its_own() {
        let rows = found(&[
            ([410.0, 239.0, 1151.0, 890.0], 0.59, 16),
            ([737.0, 470.0, 1154.0, 891.0], 0.49, 16),
            ([411.0, 244.0, 740.0, 690.0], 0.26, 16),
        ]);
        assert_eq!(scores(rows), [0.59, 0.49, 0.26]);
    }

    #[test]
    fn exactly_half_stays_and_more_goes() {
        let pair = |right: f32| {
            found(&[
                ([0.0, 0.0, 100.0, 100.0], 0.9, CAT),
                ([0.0, 0.0, right, 100.0], 0.8, CAT),
            ])
        };
        assert_eq!(scores(pair(50.0)), [0.9, 0.8]);
        assert_eq!(scores(pair(51.0)), [0.9]);
    }

    #[test]
    fn the_row_order_stays_and_the_first_of_two_equal_scores_wins() {
        let rows = found(&[
            ([50.0, 0.0, 60.0, 10.0], 0.3, 1),
            ([0.0, 0.0, 10.0, 10.0], 0.6, 2),
            ([0.0, 0.0, 10.0, 9.0], 0.6, 2),
            ([50.0, 50.0, 60.0, 60.0], 0.9, 3),
        ]);
        let left = without_extra_boxes(rows.clone());
        assert_eq!(left, [rows[0], rows[1], rows[3]]);
        assert_eq!(without_extra_boxes(Vec::new()), []);
    }

    /// The third box lies on the second alone, and the second is gone.
    #[test]
    fn only_a_box_that_stays_removes_another() {
        let row = |x: f32, score| ([x, 0.0, x + 100.0, 100.0], score, CAT);
        let rows = found(&[row(0.0, 0.9), row(30.0, 0.8), row(60.0, 0.7)]);
        assert_eq!(scores(rows), [0.9, 0.7]);
    }

    /// ObservANT asks at 0.1 while it records and applies its score afterwards.
    #[test]
    fn a_weaker_box_never_removes_a_better_one() {
        let rows = found(&[
            ([0.0, 0.0, 100.0, 100.0], 0.2, CAT),
            ([0.0, 0.0, 100.0, 90.0], 0.7, CAT),
            ([0.0, 0.0, 100.0, 80.0], 0.4, CAT),
        ]);
        assert_eq!(scores(rows), [0.7]);
    }

    #[test]
    fn the_overlap_is_shared_area_over_all_covered_area() {
        let square = [0.0, 0.0, 10.0, 10.0];
        assert_eq!(iou(&square, &square), 1.0);
        assert_eq!(iou(&square, &[5.0, 0.0, 15.0, 10.0]), 50.0 / 150.0);
        // Apart in both directions: two negative sides must not make a shared area.
        assert_eq!(iou(&square, &[20.0, 20.0, 30.0, 30.0]), 0.0);
        assert_eq!(iou(&[5.0; 4], &[5.0; 4]), 0.0);
    }
}
