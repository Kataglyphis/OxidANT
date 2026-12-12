//! KTX2 loading: BCn, ETC2 and ASTC blocks as stored, and Basis (ETC1S, UASTC) transcoded to BC7.
//! Any other format or supercompression is an error, so callers fall back instead of rendering garbage.

use anyhow::Context as _;

use crate::scene::{AstcBlock, CompressedFormat, CompressedTexture, CpuTexture};

/// VkFormat values used by KTX2 for the block formats we accept.
const VK_FORMAT_BC1_RGBA_UNORM_BLOCK: u32 = 133;
const VK_FORMAT_BC1_RGBA_SRGB_BLOCK: u32 = 134;
const VK_FORMAT_BC3_UNORM_BLOCK: u32 = 137;
const VK_FORMAT_BC3_SRGB_BLOCK: u32 = 138;
const VK_FORMAT_BC5_UNORM_BLOCK: u32 = 141;
const VK_FORMAT_BC7_UNORM_BLOCK: u32 = 145;
const VK_FORMAT_BC7_SRGB_BLOCK: u32 = 146;
const VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK: u32 = 147;
const VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK: u32 = 148;
const VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK: u32 = 149;
const VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK: u32 = 150;
const VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK: u32 = 151;
const VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK: u32 = 152;
/// The ASTC footprints' VkFormats: each footprint's UNORM and SRGB pair follows the previous one's.
const VK_FORMAT_ASTC_4X4_UNORM_BLOCK: u32 = 157;

/// The ASTC footprint of a VkFormat, and whether that VkFormat is sRGB; `None` for any other value.
fn astc_format(vk_format: u32) -> Option<(AstcBlock, bool)> {
    let offset = vk_format.checked_sub(VK_FORMAT_ASTC_4X4_UNORM_BLOCK)?;
    let block = *AstcBlock::ALL.get((offset / 2) as usize)?;
    Some((block, offset % 2 == 1))
}

fn map_format(vk_format: u32) -> Option<CompressedFormat> {
    if let Some((block, _)) = astc_format(vk_format) {
        return Some(CompressedFormat::Astc(block));
    }
    match vk_format {
        VK_FORMAT_BC1_RGBA_UNORM_BLOCK | VK_FORMAT_BC1_RGBA_SRGB_BLOCK => {
            Some(CompressedFormat::Bc1RgbaUnorm)
        }
        VK_FORMAT_BC3_UNORM_BLOCK | VK_FORMAT_BC3_SRGB_BLOCK => {
            Some(CompressedFormat::Bc3RgbaUnorm)
        }
        VK_FORMAT_BC5_UNORM_BLOCK => Some(CompressedFormat::Bc5RgUnorm),
        VK_FORMAT_BC7_UNORM_BLOCK | VK_FORMAT_BC7_SRGB_BLOCK => {
            Some(CompressedFormat::Bc7RgbaUnorm)
        }
        VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK | VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK => {
            Some(CompressedFormat::Etc2Rgb8Unorm)
        }
        VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK | VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK => {
            Some(CompressedFormat::Etc2Rgb8A1Unorm)
        }
        VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK | VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK => {
            Some(CompressedFormat::Etc2Rgba8Unorm)
        }
        _ => None,
    }
}

/// The block format a non-Basis KTX2 stores, `None` for one this loader refuses.
pub(crate) fn stored_format(reader: &ktx2::Reader<&[u8]>) -> Option<CompressedFormat> {
    map_format(reader.header().format?.value())
}

/// Whether a vkFormat declares sRGB; `None` for data formats with no colour space (BC5).
fn declared_srgb_for(vk_format: u32) -> Option<bool> {
    if let Some((_, srgb)) = astc_format(vk_format) {
        return Some(srgb);
    }
    match vk_format {
        VK_FORMAT_BC1_RGBA_SRGB_BLOCK
        | VK_FORMAT_BC3_SRGB_BLOCK
        | VK_FORMAT_BC7_SRGB_BLOCK
        | VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK
        | VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK
        | VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK => Some(true),
        VK_FORMAT_BC1_RGBA_UNORM_BLOCK
        | VK_FORMAT_BC3_UNORM_BLOCK
        | VK_FORMAT_BC7_UNORM_BLOCK
        | VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK
        | VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK
        | VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK => Some(false),
        _ => None,
    }
}

/// Rejects an empty mip chain, too many levels, or a level too small for its block dimensions.
pub fn validate_mip_chain(
    width: u32,
    height: u32,
    format: CompressedFormat,
    mips: &[Vec<u8>],
) -> anyhow::Result<()> {
    anyhow::ensure!(!mips.is_empty(), "KTX2 contains no mip levels");

    let max_levels = 32 - width.max(height).leading_zeros();
    anyhow::ensure!(
        mips.len() as u32 <= max_levels,
        "KTX2 declares {} mip levels but a {width}x{height} texture has at most {max_levels}",
        mips.len()
    );

    let (block_w, block_h) = format.block_extent();
    let block_bytes = format.block_bytes();
    for (level, data) in mips.iter().enumerate() {
        let w = (width >> level).max(1);
        let h = (height >> level).max(1);
        let expected = w.div_ceil(block_w) * h.div_ceil(block_h) * block_bytes;
        anyhow::ensure!(
            data.len() as u32 >= expected,
            "KTX2 mip level {level} has {} bytes but a {w}x{h} block-compressed \
             level needs at least {expected}",
            data.len()
        );
    }

    Ok(())
}

/// Parses a KTX2 file into a `CpuTexture` carrying its compressed mip chain.
pub fn load_ktx2(bytes: &[u8]) -> anyhow::Result<CpuTexture> {
    let reader = ktx2::Reader::new(bytes).context("not a valid KTX2 container")?;
    check_header(&reader)?;
    if super::basis::is_basis(&reader) {
        return super::basis::transcode_basis(&reader);
    }
    load_block_compressed(&reader)
}

/// A 2D texture within the pixel cap and a level count its size allows, checked before anything is transcoded.
pub(crate) fn check_header(reader: &ktx2::Reader<&[u8]>) -> anyhow::Result<()> {
    let header = reader.header();
    crate::image_decode::check_dimensions(header.pixel_width.max(1), header.pixel_height.max(1))?;
    anyhow::ensure!(
        header.level_count
            <= crate::levels::full_level_count(header.pixel_width, header.pixel_height),
        "KTX2 declares {} levels for a {}x{} texture",
        header.level_count,
        header.pixel_width,
        header.pixel_height
    );

    anyhow::ensure!(
        header.face_count <= 1,
        "KTX2 cubemaps ({} faces) are not supported yet, only 2D textures",
        header.face_count
    );
    anyhow::ensure!(
        header.layer_count <= 1,
        "KTX2 array textures ({} layers) are not supported yet, only 2D textures",
        header.layer_count
    );
    anyhow::ensure!(
        header.pixel_depth <= 1,
        "KTX2 3D textures (depth {}) are not supported yet, only 2D textures",
        header.pixel_depth
    );
    Ok(())
}

/// A block-compressed KTX2's levels as stored.
fn load_block_compressed(reader: &ktx2::Reader<&[u8]>) -> anyhow::Result<CpuTexture> {
    let header = reader.header();
    anyhow::ensure!(
        header.supercompression_scheme.is_none(),
        "KTX2 supercompression {:?} is supported only for Basis payloads (ETC1S, UASTC)",
        header.supercompression_scheme
    );

    let vk_format = header
        .format
        .context("KTX2 has no vkFormat and no Basis data format descriptor")?
        .value();
    let format = map_format(vk_format).with_context(|| {
        format!("unsupported KTX2 vkFormat {vk_format} (expected BC1/3/5/7, ETC2 or ASTC)")
    })?;
    let declared_srgb = declared_srgb_for(vk_format);

    let mips: Vec<Vec<u8>> = reader.levels().map(|level| level.data.to_vec()).collect();
    anyhow::ensure!(!mips.is_empty(), "KTX2 contains no mip levels");

    let width = header.pixel_width.max(1);
    let height = header.pixel_height.max(1);
    // WebGPU creates block-compressed textures only from whole blocks; an error lets callers fall back.
    let (block_w, block_h) = format.block_extent();
    anyhow::ensure!(
        width.is_multiple_of(block_w) && height.is_multiple_of(block_h),
        "KTX2 base {width}x{height} is not whole {block_w}x{block_h} blocks, which WebGPU requires for block formats"
    );
    validate_mip_chain(width, height, format, &mips)
        .context("KTX2 mip chain does not match the declared dimensions")?;

    Ok(CpuTexture {
        width,
        height,
        rgba8: Vec::new(),
        compressed: Some(CompressedTexture {
            format,
            mips,
            declared_srgb,
            basis_source: None,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_format_accepts_bcn_etc2_rgba8_and_astc_4x4_and_rejects_others() {
        assert_eq!(
            map_format(VK_FORMAT_BC1_RGBA_SRGB_BLOCK),
            Some(CompressedFormat::Bc1RgbaUnorm)
        );
        assert_eq!(
            map_format(VK_FORMAT_BC3_UNORM_BLOCK),
            Some(CompressedFormat::Bc3RgbaUnorm)
        );
        assert_eq!(
            map_format(VK_FORMAT_BC5_UNORM_BLOCK),
            Some(CompressedFormat::Bc5RgUnorm)
        );
        assert_eq!(
            map_format(VK_FORMAT_BC7_SRGB_BLOCK),
            Some(CompressedFormat::Bc7RgbaUnorm)
        );
        assert_eq!(
            map_format(VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK),
            Some(CompressedFormat::Etc2Rgba8Unorm)
        );
        assert_eq!(
            map_format(VK_FORMAT_ASTC_4X4_UNORM_BLOCK),
            Some(CompressedFormat::Astc(AstcBlock::B4x4))
        );
        assert_eq!(map_format(147), Some(CompressedFormat::Etc2Rgb8Unorm));
        assert_eq!(map_format(150), Some(CompressedFormat::Etc2Rgb8A1Unorm));
        assert_eq!(
            map_format(184),
            Some(CompressedFormat::Astc(AstcBlock::B12x12))
        );
        assert_eq!(
            map_format(161),
            Some(CompressedFormat::Astc(AstcBlock::B5x5))
        );
        assert_eq!(map_format(185), None, "past the 14 footprints");
        assert_eq!(map_format(156), None, "below ASTC 4x4");
        // 37 is VK_FORMAT_R8G8B8A8_UNORM: uncompressed, so no passthrough.
        assert_eq!(map_format(37), None);
        assert_eq!(map_format(0), None);
    }

    #[test]
    fn declared_srgb_follows_the_container_vkformat() {
        assert_eq!(declared_srgb_for(VK_FORMAT_BC7_SRGB_BLOCK), Some(true));
        assert_eq!(declared_srgb_for(VK_FORMAT_BC1_RGBA_SRGB_BLOCK), Some(true));
        assert_eq!(
            declared_srgb_for(VK_FORMAT_BC1_RGBA_UNORM_BLOCK),
            Some(false)
        );
        assert_eq!(declared_srgb_for(VK_FORMAT_BC3_UNORM_BLOCK), Some(false));
        assert_eq!(
            declared_srgb_for(VK_FORMAT_BC5_UNORM_BLOCK),
            None,
            "BC5 is a two-channel data format with no colour space to declare"
        );
    }

    #[test]
    fn loads_a_valid_bc1_container() {
        let bytes = include_bytes!("../tests/assets/red_bc1.ktx2");
        let tex = load_ktx2(bytes).expect("red_bc1.ktx2 should load");
        assert!(
            tex.width >= 1 && tex.height >= 1,
            "dimensions must be positive"
        );
        assert!(
            tex.rgba8.is_empty(),
            "a compressed texture carries no rgba8"
        );
        let compressed = tex
            .compressed
            .expect("BC1 file must produce a compressed payload");
        assert_eq!(compressed.format, CompressedFormat::Bc1RgbaUnorm);
        assert!(
            !compressed.mips.is_empty(),
            "must have at least one mip level"
        );
        assert!(
            !compressed.mips[0].is_empty(),
            "the base mip must carry block data"
        );
    }

    /// The hand-written BC5 fixture: red a checker of BC4 indices 0 and 1 (255 and 0), green solid, two of four levels.
    #[test]
    fn the_bc5_fixture_holds_two_levels_of_a_red_checker_over_solid_green() {
        let texture = load_ktx2(include_bytes!("../tests/assets/rg_two_levels_bc5.ktx2")).unwrap();
        assert_eq!((texture.width, texture.height), (8, 8));
        let compressed = texture.compressed.unwrap();
        assert_eq!(compressed.format, CompressedFormat::Bc5RgUnorm);
        assert_eq!(compressed.declared_srgb, None);
        let checker: u64 = (0..16).map(|t| ((t % 4 + t / 4) % 2) << (3 * t)).sum();
        let block = |green: u8| {
            let mut block = vec![255, 0];
            block.extend_from_slice(&checker.to_le_bytes()[..6]);
            block.extend([green, green, 0, 0, 0, 0, 0, 0]);
            block
        };
        assert_eq!(compressed.mips, [block(64).repeat(4), block(192)]);
    }

    #[test]
    fn rejects_non_ktx2_bytes_without_panicking() {
        assert!(load_ktx2(b"not a ktx2 file at all").is_err());
        assert!(load_ktx2(&[]).is_err());
    }

    /// A correctly-sized 4x4 BC1 mip chain: one 8-byte block per level.
    fn valid_4x4_bc1_chain(levels: usize) -> Vec<Vec<u8>> {
        (0..levels).map(|_| vec![0u8; 8]).collect()
    }

    #[test]
    fn validate_mip_chain_rejects_more_levels_than_the_dimensions_allow() {
        // A 4x4 pyramid has 3 levels (4x4, 2x2, 1x1).
        let five_levels = valid_4x4_bc1_chain(5);
        assert!(validate_mip_chain(4, 4, CompressedFormat::Bc1RgbaUnorm, &five_levels).is_err());

        let three_levels = valid_4x4_bc1_chain(3);
        assert!(validate_mip_chain(4, 4, CompressedFormat::Bc1RgbaUnorm, &three_levels).is_ok());
    }

    #[test]
    fn validate_mip_chain_rejects_a_truncated_level() {
        let mut chain = valid_4x4_bc1_chain(3);
        chain.last_mut().unwrap().pop();
        assert!(validate_mip_chain(4, 4, CompressedFormat::Bc1RgbaUnorm, &chain).is_err());
    }

    #[test]
    fn validate_mip_chain_accepts_a_base_only_chain() {
        let chain = valid_4x4_bc1_chain(1);
        assert!(validate_mip_chain(4, 4, CompressedFormat::Bc1RgbaUnorm, &chain).is_ok());
    }
}
