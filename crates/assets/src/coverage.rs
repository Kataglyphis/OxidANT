//! A cut-out texture's coverage down its mip chain. Averaging pulls a leaf's alpha towards its card's mean, so a distant
//! cut-out thins out or vanishes; scaling a level's alpha lets as much of it pass the cut as of the base (Castaño 2010).

use crate::scene::AlphaMode;

/// Samples are counted in quarters of a byte: a texel, two halfway to its neighbours and one between all four.
const QUARTERS: usize = 4;
/// Every sample value, and one past them that no sample reaches.
const BINS: usize = 255 * QUARTERS + 2;

/// What a MASK material keeps of a texture: the smallest byte that passes, and which of a texel's four it reads.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AlphaCut {
    threshold: u8,
    channel: u8,
}

impl AlphaCut {
    /// The cut `mode` makes in a texture's alpha times `factor`; `None` where every texel passes, or none can.
    pub fn of(mode: AlphaMode, factor: f32) -> Option<Self> {
        let AlphaMode::Mask(cutoff) = mode else {
            return None;
        };
        // The slack keeps a cutoff that is a byte over 255 at that byte.
        let threshold = (cutoff / factor * 255.0 - 1e-3).ceil();
        (factor > 0.0 && (1.0..=255.0).contains(&threshold)).then_some(Self {
            threshold: threshold as u8,
            channel: 3,
        })
    }

    /// The same cut in the red channel, where an OBJ's `map_d` holds its mask.
    pub fn in_red(self) -> Self {
        Self { channel: 0, ..self }
    }

    fn bin(self) -> usize {
        usize::from(self.threshold) * QUARTERS
    }
}

/// How many of a level's samples have each value.
struct Samples {
    counts: Vec<u32>,
    total: f64,
}

impl Samples {
    /// `None` for an empty level or one whose bytes are not `width` x `height` RGBA8 texels.
    fn of(cut: AlphaCut, (width, height, texels): (u32, u32, &[u8])) -> Option<Self> {
        let row_bytes = width as usize * 4;
        if row_bytes == 0 || height == 0 || texels.len() != row_bytes * height as usize {
            return None;
        }
        let mut counts = vec![0u32; BINS];
        let channel = usize::from(cut.channel);
        let rows = || texels.chunks_exact(row_bytes);
        // The neighbours wrap, as a texture repeats unless its sampler says otherwise.
        for (row, below) in rows().zip(rows().cycle().skip(1)) {
            let pairs = || {
                let bytes = row.iter().zip(below).skip(channel).step_by(4);
                bytes.map(|(&a, &c)| (usize::from(a), usize::from(c)))
            };
            for ((a, c), (b, d)) in pairs().zip(pairs().cycle().skip(1)) {
                for sample in [4 * a, 2 * (a + b), 2 * (a + c), a + b + c + d] {
                    counts[sample] += 1;
                }
            }
        }
        let total = f64::from(width) * f64::from(height) * 4.0;
        Some(Self { counts, total })
    }

    /// The share of the samples at or above `bin`.
    fn coverage(&self, bin: usize) -> f64 {
        let passing: u64 = self.counts[bin..].iter().map(|&n| u64::from(n)).sum();
        passing as f64 / self.total
    }

    /// The value that must land on the cut for a coverage nearest to `target`; of several the one nearest to `cut`, so a
    /// level that is right already stays as it is.
    fn value_for(&self, target: f64, cut: usize) -> usize {
        let mut passing = 0u64;
        let mut best = (f64::MAX, 0, cut);
        for value in (1..BINS).rev() {
            passing += u64::from(self.counts[value]);
            let miss = (passing as f64 / self.total - target).abs();
            let candidate = (miss, value.abs_diff(cut), value);
            if candidate < best {
                best = candidate;
            }
        }
        best.2
    }
}

/// Scales the byte `cut` reads in each of `levels` until its coverage is as near to `base`'s as its values allow. A level
/// is a width, a height and RGBA8 texels; one of another size stays as it is, and so do all below a base cut nowhere.
pub fn keep_coverage<'a>(
    cut: AlphaCut,
    base: (u32, u32, &[u8]),
    levels: impl IntoIterator<Item = (u32, u32, &'a mut [u8])>,
) {
    let Some(target) = Samples::of(cut, base).map(|samples| samples.coverage(cut.bin())) else {
        return;
    };
    if target <= 0.0 || target >= 1.0 {
        return;
    }
    for (width, height, texels) in levels {
        let Some(samples) = Samples::of(cut, (width, height, texels)) else {
            continue;
        };
        let value = samples.value_for(target, cut.bin());
        if value == cut.bin() {
            continue;
        }
        for byte in texels.iter_mut().skip(usize::from(cut.channel)).step_by(4) {
            // Rounded down: a value below the chosen one must stay below the cut.
            *byte = (usize::from(*byte) * cut.bin() / value).min(255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::box_filtered_chain;

    const HALF: AlphaCut = AlphaCut {
        threshold: 128,
        channel: 3,
    };

    /// White cards with leaves of several sizes at fixed places, hard-edged as an author's mask is.
    fn leaves(side: u32) -> Vec<u8> {
        let blobs: Vec<(f32, f32, f32)> = (0..40u32)
            .map(|i| {
                let at = |step: f32| (i as f32 * step).fract();
                (at(0.618_034), at(0.414_214), 0.015 + 0.05 * at(0.732_051))
            })
            .collect();
        let covered = |x: u32, y: u32| {
            let place = |t: u32| (t as f32 + 0.5) / side as f32;
            blobs.iter().any(|&(cx, cy, r)| {
                let apart = |a: f32, b: f32| (a - b).abs().min(1.0 - (a - b).abs());
                apart(place(x), cx).hypot(apart(place(y), cy)) < r
            })
        };
        (0..side * side)
            .flat_map(|i| {
                [
                    200,
                    220,
                    40,
                    if covered(i % side, i / side) { 255 } else { 0 },
                ]
            })
            .collect()
    }

    fn coverages(chain: &crate::levels::TextureChain) -> Vec<f64> {
        let levels = chain.levels();
        levels
            .map(|level| Samples::of(HALF, level).unwrap().coverage(HALF.bin()))
            .collect()
    }

    #[test]
    fn a_cut_reads_the_byte_a_texel_needs_after_the_factor() {
        let threshold = |mode, factor| AlphaCut::of(mode, factor).map(|cut| cut.threshold);
        assert_eq!(threshold(AlphaMode::Mask(0.5), 1.0), Some(128));
        assert_eq!(threshold(AlphaMode::Mask(0.4), 1.0), Some(102));
        assert_eq!(threshold(AlphaMode::Mask(0.25), 0.5), Some(128));
        assert_eq!(threshold(AlphaMode::Mask(1.0), 1.0), Some(255));
        // Nothing passes, everything passes, and what is no cut at all.
        for (mode, factor) in [
            (AlphaMode::Mask(0.8), 0.5),
            (AlphaMode::Mask(0.5), 0.0),
            (AlphaMode::Mask(0.0), 1.0),
            (AlphaMode::Mask(0.0), 0.0),
            (AlphaMode::Mask(f32::NAN), 1.0),
            (AlphaMode::Opaque, 1.0),
            (AlphaMode::Blend, 1.0),
        ] {
            assert_eq!(AlphaCut::of(mode, factor), None, "{mode:?} times {factor}");
        }
    }

    #[test]
    fn leaves_keep_their_coverage_where_a_box_filter_loses_it() {
        let plain = box_filtered_chain(leaves(256), 256, 256, true);
        let mut kept = plain.clone();
        kept.keep_coverage(HALF);
        let (plain_cover, kept_cover) = (coverages(&plain), coverages(&kept));
        println!("plain {plain_cover:.3?}\nkept  {kept_cover:.3?}");
        // Down to 16x16; below it one texel is more than the tolerance.
        for level in 1..5 {
            let miss = (kept_cover[level] - kept_cover[0]).abs();
            assert!(miss < 0.01, "level {level} misses the base by {miss}");
        }
        assert!(plain_cover[0] - plain_cover[5] > 0.1);
        // The base, the colours and every level's size stay.
        assert_eq!(kept.bytes[..256 * 256 * 4], plain.bytes[..256 * 256 * 4]);
        assert_eq!(kept.bytes.len(), plain.bytes.len());
        let colours = |chain: &crate::levels::TextureChain| -> Vec<[u8; 3]> {
            let (texels, _) = chain.bytes.as_chunks::<4>();
            texels.iter().map(|&[r, g, b, _]| [r, g, b]).collect()
        };
        assert_eq!(colours(&kept), colours(&plain));
    }

    #[test]
    fn a_level_that_covers_as_much_as_the_base_stays() {
        let base = box_filtered_chain(leaves(64), 64, 64, false);
        let mut level = base.bytes[..64 * 64 * 4].to_vec();
        let before = level.clone();
        keep_coverage(HALF, (64, 64, &before), [(64, 64, level.as_mut_slice())]);
        assert_eq!(level, before);
    }

    #[test]
    fn a_mask_in_red_scales_red_alone() {
        let grey = |bytes: Vec<u8>| -> Vec<u8> {
            let (texels, _) = bytes.as_chunks::<4>();
            let gray = |&[.., a]: &[u8; 4]| [a, a, a, 255];
            texels.iter().flat_map(gray).collect()
        };
        let mut chain = box_filtered_chain(grey(leaves(64)), 64, 64, false);
        let mut alpha = box_filtered_chain(leaves(64), 64, 64, false);
        chain.keep_coverage(HALF.in_red());
        alpha.keep_coverage(HALF);
        let byte = |chain: &crate::levels::TextureChain, at: usize| -> Vec<u8> {
            chain.bytes.iter().skip(at).step_by(4).copied().collect()
        };
        assert_eq!(byte(&chain, 0), byte(&alpha, 3));
        assert_ne!(byte(&chain, 0), byte(&chain, 1));
        assert!(byte(&chain, 3).iter().all(|&a| a == 255));
    }

    #[test]
    fn a_texture_that_is_cut_nowhere_or_everywhere_stays() {
        for alpha in [0, 100, 128, 255] {
            let plain = box_filtered_chain([9, 9, 9, alpha].repeat(64), 8, 8, false);
            let mut kept = plain.clone();
            kept.keep_coverage(HALF);
            assert_eq!(kept, plain, "alpha {alpha}");
        }
        let mut empty = crate::levels::TextureChain::default();
        empty.keep_coverage(HALF);
        assert_eq!(empty, crate::levels::TextureChain::default());
    }

    #[test]
    fn a_level_of_another_size_stays_and_the_next_is_still_scaled() {
        let stripes = |alpha: u8| [0, 0, 0, alpha, 0, 0, 0, 0].repeat(2);
        let (mut short, mut faint) = (vec![100; 7], stripes(100));
        let levels = [(2, 2, short.as_mut_slice()), (2, 2, faint.as_mut_slice())];
        keep_coverage(HALF, (2, 2, &stripes(255)), levels);
        assert_eq!(short, vec![100; 7]);
        assert_eq!(faint, stripes(128));
    }
}
