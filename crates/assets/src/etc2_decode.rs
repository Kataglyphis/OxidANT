//! CPU decoding of ETC2 RGBA8 blocks (EAC alpha, then ETC2 RGB in all five modes), for an adapter without
//! TEXTURE_COMPRESSION_ETC2. Layouts follow the Khronos Data Format specification's ETC2 chapter.

/// ETC1 intensity modifiers per table: the small and the large step.
const ETC1_MODIFIERS: [[i32; 2]; 8] = [
    [2, 8],
    [5, 17],
    [9, 29],
    [13, 42],
    [18, 60],
    [24, 80],
    [33, 106],
    [47, 183],
];

/// The T and H modes' distances.
const DISTANCES: [i32; 8] = [3, 6, 11, 16, 23, 32, 41, 64];

/// EAC alpha modifiers per table.
const EAC_MODIFIERS: [[i32; 8]; 16] = [
    [-3, -6, -9, -15, 2, 5, 8, 14],
    [-3, -7, -10, -13, 2, 6, 9, 12],
    [-2, -5, -8, -13, 1, 4, 7, 12],
    [-2, -4, -6, -13, 1, 3, 5, 12],
    [-3, -6, -8, -12, 2, 5, 7, 11],
    [-3, -7, -9, -11, 2, 6, 8, 10],
    [-4, -7, -8, -11, 3, 6, 7, 10],
    [-3, -5, -8, -11, 2, 4, 7, 10],
    [-2, -6, -8, -10, 1, 5, 7, 9],
    [-2, -5, -8, -10, 1, 4, 7, 9],
    [-2, -4, -8, -10, 1, 3, 7, 9],
    [-2, -5, -7, -10, 1, 4, 6, 9],
    [-3, -4, -7, -10, 2, 3, 6, 9],
    [-1, -2, -3, -10, 0, 1, 2, 9],
    [-4, -6, -8, -9, 3, 5, 7, 8],
    [-3, -5, -7, -9, 2, 4, 6, 8],
];

/// One 16-byte ETC2 RGBA8 block's texels, row by row.
pub(crate) fn etc2_rgba8_block(block: &[u8; 16]) -> [[u8; 4]; 16] {
    let alpha = eac_alpha_block(u64::from_be_bytes(std::array::from_fn(|i| block[i])));
    let mut texels = etc2_rgb_block(u64::from_be_bytes(std::array::from_fn(|i| block[8 + i])));
    for (texel, a) in texels.iter_mut().zip(alpha) {
        texel[3] = a;
    }
    texels
}

/// `count` bits of `word` ending at bit `hi`, the specification's numbering (63 is the first byte's top bit).
fn bits(word: u64, hi: u32, count: u32) -> i32 {
    ((word >> (hi + 1 - count)) & ((1 << count) - 1)) as i32
}

/// Both formats number texels column by column: the column-major number of the row-major texel `i`.
fn column_major(i: usize) -> u32 {
    ((i % 4) * 4 + i / 4) as u32
}

fn eac_alpha_block(word: u64) -> [u8; 16] {
    let (base, multiplier, table) = (
        bits(word, 63, 8),
        bits(word, 55, 4),
        bits(word, 51, 4) as usize,
    );
    std::array::from_fn(|i| {
        let index = bits(word, 47 - 3 * column_major(i), 3) as usize;
        (base + EAC_MODIFIERS[table][index] * multiplier).clamp(0, 255) as u8
    })
}

fn etc2_rgb_block(word: u64) -> [[u8; 4]; 16] {
    let differential = bits(word, 33, 1) == 1;
    if !differential {
        let nibble = |hi| bits(word, hi, 4) * 17;
        let bases = [
            [nibble(63), nibble(55), nibble(47)],
            [nibble(59), nibble(51), nibble(43)],
        ];
        return etc1_texels(word, bases);
    }
    // A differential channel past 0..=31 is no colour: the first that overflows names the mode.
    let channel = |hi| {
        let base = bits(word, hi, 5);
        let delta = (bits(word, hi - 5, 3) << 29) >> 29;
        (base, base + delta)
    };
    let (r, g, b) = (channel(63), channel(55), channel(47));
    let fits = |c: (i32, i32)| (0..32).contains(&c.1);
    if !fits(r) {
        return t_mode(word);
    }
    if !fits(g) {
        return h_mode(word);
    }
    if !fits(b) {
        return planar(word);
    }
    let expand = |v: i32| (v << 3) | (v >> 2);
    etc1_texels(
        word,
        [
            [expand(r.0), expand(g.0), expand(b.0)],
            [expand(r.1), expand(g.1), expand(b.1)],
        ],
    )
}

/// The 2-bit index of texel `i`: its most significant bit in the upper half of the low word.
fn pixel_index(word: u64, i: usize) -> usize {
    let at = column_major(i);
    (((word >> (16 + at)) & 1) << 1 | ((word >> at) & 1)) as usize
}

/// The individual and differential modes: two subblocks, each a base colour and a modifier table.
fn etc1_texels(word: u64, bases: [[i32; 3]; 2]) -> [[u8; 4]; 16] {
    let flip = bits(word, 32, 1) == 1;
    let tables = [bits(word, 39, 3) as usize, bits(word, 36, 3) as usize];
    std::array::from_fn(|i| {
        let (x, y) = (i % 4, i / 4);
        let sub = usize::from(if flip { y >= 2 } else { x >= 2 });
        let [small, large] = ETC1_MODIFIERS[tables[sub]];
        let modifier = [small, large, -small, -large][pixel_index(word, i)];
        let [r, g, b] = bases[sub].map(|c| (c + modifier).clamp(0, 255) as u8);
        [r, g, b, 255]
    })
}

/// Four paint colours, picked per texel by its 2-bit index.
fn painted(word: u64, paint: [[i32; 3]; 4]) -> [[u8; 4]; 16] {
    std::array::from_fn(|i| {
        let [r, g, b] = paint[pixel_index(word, i)].map(|c| c.clamp(0, 255) as u8);
        [r, g, b, 255]
    })
}

fn shifted(colour: [i32; 3], by: i32) -> [i32; 3] {
    colour.map(|c| c + by)
}

fn t_mode(word: u64) -> [[u8; 4]; 16] {
    let nibble = |hi| bits(word, hi, 4) * 17;
    let first = [
        (bits(word, 60, 2) << 2 | bits(word, 57, 2)) * 17,
        nibble(55),
        nibble(51),
    ];
    let second = [nibble(47), nibble(43), nibble(39)];
    let d = DISTANCES[(bits(word, 35, 2) << 1 | bits(word, 32, 1)) as usize];
    painted(
        word,
        [first, shifted(second, d), second, shifted(second, -d)],
    )
}

fn h_mode(word: u64) -> [[u8; 4]; 16] {
    let first4 = [
        bits(word, 62, 4),
        bits(word, 58, 3) << 1 | bits(word, 52, 1),
        bits(word, 51, 1) << 3 | bits(word, 49, 3),
    ];
    let second4 = [bits(word, 46, 4), bits(word, 42, 4), bits(word, 38, 4)];
    let packed = |c: [i32; 3]| c[0] << 8 | c[1] << 4 | c[2];
    // The distance's lowest bit is not stored: it is the order of the two colours.
    let order = i32::from(packed(first4) >= packed(second4));
    let d = DISTANCES[(bits(word, 34, 1) << 2 | bits(word, 32, 1) << 1 | order) as usize];
    let (first, second) = (first4.map(|c| c * 17), second4.map(|c| c * 17));
    painted(
        word,
        [
            shifted(first, d),
            shifted(first, -d),
            shifted(second, d),
            shifted(second, -d),
        ],
    )
}

fn planar(word: u64) -> [[u8; 4]; 16] {
    let six = |v: i32| (v << 2) | (v >> 4);
    let seven = |v: i32| (v << 1) | (v >> 6);
    let origin = [
        six(bits(word, 62, 6)),
        seven(bits(word, 56, 1) << 6 | bits(word, 54, 6)),
        six(bits(word, 48, 1) << 5 | bits(word, 44, 2) << 3 | bits(word, 41, 3)),
    ];
    let horizontal = [
        six(bits(word, 38, 5) << 1 | bits(word, 32, 1)),
        seven(bits(word, 31, 7)),
        six(bits(word, 24, 6)),
    ];
    let vertical = [
        six(bits(word, 18, 6)),
        seven(bits(word, 12, 7)),
        six(bits(word, 5, 6)),
    ];
    std::array::from_fn(|i| {
        let (x, y) = ((i % 4) as i32, (i / 4) as i32);
        let channel = |c: usize| {
            let o = origin[c];
            ((x * (horizontal[c] - o) + y * (vertical[c] - o) + 4 * o + 2) >> 2).clamp(0, 255) as u8
        };
        [channel(0), channel(1), channel(2), 255]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::CompressedFormat;

    /// Texel indices for the T and H blocks: k = 0 and 3 read 3, k = 4 reads 1, k = 2 reads 2, k = 15 reads 0.
    const INDICES: [u8; 4] = [0x0F, 0x0F, 0x33, 0x33];

    /// An opaque ETC2 RGBA8 block around `color`: alpha base 255, multiplier 0.
    fn opaque(color: [u8; 8]) -> [u8; 16] {
        let mut block = [0u8; 16];
        block[0] = 255;
        block[8..].copy_from_slice(&color);
        block
    }

    fn at(texels: &[[u8; 4]; 16], x: usize, y: usize) -> [u8; 4] {
        texels[y * 4 + x]
    }

    #[test]
    fn a_red_overflow_is_t_mode() {
        // R base 0 and delta -4 overflow. C1 = (0, 15, 0), C2 = (8, 8, 8) as 4 bits; distance index 0b011 = 16.
        let [a, b, c, d] = INDICES;
        let texels = etc2_rgba8_block(&opaque([0x04, 0xF0, 0x88, 0x87, a, b, c, d]));
        assert_eq!(at(&texels, 3, 3), [0, 255, 0, 255], "index 0 is C1");
        assert_eq!(at(&texels, 1, 0), [152, 152, 152, 255], "index 1 is C2 + d");
        assert_eq!(at(&texels, 0, 2), [136, 136, 136, 255], "index 2 is C2");
        assert_eq!(at(&texels, 0, 0), [120, 120, 120, 255], "index 3 is C2 - d");
    }

    #[test]
    fn a_green_overflow_is_h_mode_and_the_colour_order_gives_the_distance_s_low_bit() {
        // C1 = (1, 0, 0) and C2 = (15, 0, 0) as 4 bits; C1 < C2, so the index is 0b100 = 23, not 0b101 = 32.
        let [a, b, c, d] = INDICES;
        let texels = etc2_rgba8_block(&opaque([0x08, 0x04, 0x78, 0x06, a, b, c, d]));
        assert_eq!(at(&texels, 3, 3), [40, 23, 23, 255], "index 0 is C1 + d");
        assert_eq!(
            at(&texels, 1, 0),
            [0, 0, 0, 255],
            "index 1 is C1 - d, clamped"
        );
        assert_eq!(
            at(&texels, 0, 2),
            [255, 23, 23, 255],
            "index 2 is C2 + d, clamped"
        );
        assert_eq!(at(&texels, 0, 0), [232, 0, 0, 255], "index 3 is C2 - d");
    }

    #[test]
    fn a_blue_overflow_is_planar() {
        // O = (130, 64, 134), H = (255, 0, 0), V = (0, 255, 255) after the 6- and 7-bit expansion.
        let texels = etc2_rgba8_block(&opaque([0x40, 0x41, 0x04, 0xFF, 0x00, 0x00, 0x1F, 0xFF]));
        assert_eq!(at(&texels, 0, 0), [130, 64, 134, 255], "the origin is O");
        assert_eq!(at(&texels, 3, 0), [224, 16, 34, 255]);
        assert_eq!(at(&texels, 0, 3), [33, 207, 225, 255]);
        assert_eq!(at(&texels, 3, 3), [126, 159, 124, 255]);
    }

    #[test]
    fn eac_alpha_reads_indices_column_by_column_and_clamps() {
        // Base 100, multiplier 2, table 13; texel (0, 0) reads index 7 (+9), every other index 3 (-10).
        let mut block = opaque([0; 8]);
        block[..8].copy_from_slice(&[100, 0x2D, 0xED, 0xB6, 0xDB, 0x6D, 0xB6, 0xDB]);
        let alpha = etc2_rgba8_block(&block).map(|t| t[3]);
        assert_eq!(alpha[0], 118);
        assert!(alpha[1..].iter().all(|&a| a == 80), "{alpha:?}");
        // Base 250, multiplier 15, table 0: index 7 adds 14 * 15 and clamps to 255.
        block[..2].copy_from_slice(&[250, 0xF0]);
        assert_eq!(etc2_rgba8_block(&block)[0][3], 255);
    }

    #[test]
    fn a_stored_etc2_level_decodes_through_the_block_decoder() {
        let block = etc2_rgba8_block(&opaque([0x40, 0x41, 0x04, 0xFF, 0x00, 0x00, 0x1F, 0xFF]));
        let level = [0x40, 0x41, 0x04, 0xFF, 0x00, 0x00, 0x1F, 0xFF];
        let bytes: Vec<u8> = (0..4).flat_map(|_| opaque(level)).collect();
        let rgba8 = crate::bc_decode::decode_level(CompressedFormat::Etc2Rgba8Unorm, 8, 8, &bytes)
            .expect("four whole blocks");
        assert_eq!(rgba8.len(), 8 * 8 * 4);
        let texel =
            |x: usize, y: usize| <[u8; 4]>::try_from(&rgba8[(y * 8 + x) * 4..][..4]).unwrap();
        assert_eq!(texel(7, 7), at(&block, 3, 3), "the last block's last texel");
        assert_eq!(texel(4, 0), at(&block, 0, 0));
    }
}
