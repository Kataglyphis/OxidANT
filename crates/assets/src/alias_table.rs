//! An alias table (Vose): draws an index by its weight from two uniform numbers, whatever the number of weights.

/// A slot of an [`alias_table`]: a uniform draw picks a slot, a second one of at least `keep` moves on to `alias`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AliasSlot {
    pub keep: f32,
    pub alias: u32,
    /// How often this index is drawn, as a multiple of the even share of 1 in the table's length.
    pub share: f32,
}

/// The table that draws index `i` in proportion to `weights[i]`. A negative, infinite or NaN weight counts as zero and is
/// never drawn; without a weight above zero there is nothing to draw, and the table is empty.
pub fn alias_table(weights: &[f32]) -> Vec<AliasSlot> {
    let sane = |weight: f32| {
        f64::from(if weight.is_finite() {
            weight.max(0.0)
        } else {
            0.0
        })
    };
    let total: f64 = weights.iter().copied().map(sane).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    // In f64: the largest f32 weights add up without an overflow, and the smallest divide without a zero.
    let mut left: Vec<f64> = weights
        .iter()
        .map(|&weight| sane(weight) * weights.len() as f64 / total)
        .collect();
    let mut slots: Vec<AliasSlot> = left
        .iter()
        .zip(0..)
        .map(|(&share, alias)| AliasSlot {
            keep: 1.0,
            alias,
            share: share as f32,
        })
        .collect();
    let (mut small, mut large): (Vec<usize>, Vec<usize>) =
        (0..left.len()).partition(|&i| left[i] < 1.0);
    while let (Some(&under), Some(&over)) = (small.last(), large.last()) {
        small.pop();
        slots[under].keep = left[under] as f32;
        slots[under].alias = over as u32;
        left[over] -= 1.0 - left[under];
        if left[over] < 1.0 {
            large.pop();
            small.push(over);
        }
    }
    // Slots left over keep their draws: in f64 rounding leaves only shares next to 1 here, never a slot of no weight.
    slots
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// How often the table draws each index, as a multiple of the even share.
    fn drawn(slots: &[AliasSlot]) -> Vec<f64> {
        let mut drawn = vec![0.0; slots.len()];
        for (index, slot) in slots.iter().enumerate() {
            drawn[index] += f64::from(slot.keep);
            drawn[slot.alias as usize] += 1.0 - f64::from(slot.keep);
        }
        drawn
    }

    #[test]
    fn indices_are_drawn_by_their_weight() {
        let slots = alias_table(&[1.0, 3.0, 0.0, 4.0]);
        let shares: Vec<f32> = slots.iter().map(|slot| slot.share).collect();
        assert_eq!(shares, [0.5, 1.5, 0.0, 2.0]);
        assert_eq!(drawn(&slots), [0.5, 1.5, 0.0, 2.0]);
    }

    #[test]
    fn equal_weights_keep_every_draw() {
        for slot in alias_table(&[0.7; 5]) {
            assert_eq!((slot.keep, slot.share), (1.0, 1.0));
        }
    }

    #[test]
    fn one_weight_is_always_drawn() {
        let only = AliasSlot {
            keep: 1.0,
            alias: 0,
            share: 1.0,
        };
        assert_eq!(alias_table(&[42.0]), [only]);
    }

    #[test]
    fn nothing_to_draw_is_an_empty_table() {
        let nothing: [&[f32]; 5] = [
            &[],
            &[0.0; 4],
            &[-1.0, -0.0],
            &[f32::NAN, f32::INFINITY],
            &[f32::NEG_INFINITY, -3.0, f32::NAN],
        ];
        for weights in nothing {
            assert_eq!(alias_table(weights), [], "for {weights:?}");
        }
    }

    #[test]
    fn a_broken_weight_is_never_drawn_and_leaves_the_others_theirs() {
        let slots = alias_table(&[f32::NAN, 1.0, f32::INFINITY, -5.0, 3.0]);
        assert_eq!(drawn(&slots), [0.0, 1.25, 0.0, 0.0, 3.75]);
    }

    #[test]
    fn the_largest_and_the_smallest_weights_stay_finite() {
        assert_eq!(drawn(&alias_table(&[f32::MAX; 3])), [1.0; 3]);
        let tiny = f32::from_bits(1);
        assert_eq!(drawn(&alias_table(&[tiny, 0.0, tiny])), [1.5, 0.0, 1.5]);
    }

    /// In f32 each faint weight would round off the bright one's remainder, and those without a weight get draws.
    #[test]
    fn one_bright_cell_among_a_whole_skys_faint_ones_leaves_the_black_ones_undrawn() {
        let mut weights = vec![3.7e-8_f32; 24_576];
        weights[..4].fill(0.0);
        weights[4] = 1.0;
        let drawn = drawn(&alias_table(&weights));
        assert_eq!(drawn[..4], [0.0; 4]);
        let total: f64 = weights.iter().map(|&w| f64::from(w)).sum();
        for (drawn, &weight) in drawn.iter().zip(&weights) {
            let share = f64::from(weight) * weights.len() as f64 / total;
            assert!(
                (drawn - share).abs() <= 1e-6 * share.max(1.0),
                "{drawn}, not {share}"
            );
        }
    }

    fn weight() -> impl Strategy<Value = f32> {
        prop_oneof![
            6 => 0.0_f32..10.0,
            2 => Just(0.0_f32),
            2 => (0.0_f32..30.0).prop_map(|e| 10.0_f32.powf(e)),
            1 => any::<f32>(),
        ]
    }

    proptest! {
        #[test]
        fn any_weights_are_drawn_in_proportion(weights in prop::collection::vec(weight(), 0..200)) {
            let slots = alias_table(&weights);
            let sane: Vec<f64> = weights
                .iter()
                .map(|w| f64::from(if w.is_finite() { w.max(0.0) } else { 0.0 }))
                .collect();
            let total: f64 = sane.iter().sum();
            prop_assert_eq!(slots.len(), if total > 0.0 { weights.len() } else { 0 });
            for ((slot, drawn), weight) in slots.iter().zip(drawn(&slots)).zip(sane) {
                let share = weight * slots.len() as f64 / total;
                prop_assert!((0.0..=1.0).contains(&slot.keep), "a chance of {}", slot.keep);
                prop_assert!((drawn - share).abs() <= 1e-4 * share.max(1.0), "drawn {drawn}, its share {share}");
                prop_assert!((f64::from(slot.share) - share).abs() <= 1e-6 * share + 1e-37);
                prop_assert!(weight > 0.0 || drawn == 0.0, "an index of no weight is drawn");
            }
        }
    }
}
