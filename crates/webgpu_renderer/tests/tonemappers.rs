//! The three tonemappers on an unlit card: a monotone ramp from black to white, PBR Neutral's identity, the highlights
//! Neutral and AgX desaturate, and the dither that mixes a shallow gradient's bands without moving its mean.

use kataglyphis_assets::color_lut::ColorLut;
use kataglyphis_assets::levels::linear_to_srgb;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tonemap::{aces_tonemap, Tonemapper};
use kataglyphis_webgpu_renderer::scene::Vertex;
use kataglyphis_webgpu_renderer::{
    CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const W: u32 = 256;
const H: u32 = 256;

/// An unlit card far wider than the frame, whose radiance is `left` at x = -50 and `right` at x = 50.
fn unlit_card(left: [f32; 3], right: [f32; 3]) -> CpuScene {
    let corners = [
        (-50.0f32, -50.0f32, left),
        (50.0, -50.0, right),
        (50.0, 50.0, right),
        (-50.0, 50.0, left),
    ];
    let vertices = corners
        .iter()
        .map(|&(x, y, [r, g, b])| Vertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0, 1.0],
            joints: [0.0; 4],
            weights: [0.0; 4],
            color: [r, g, b, 1.0],
            uv1: [0.0, 0.0],
        })
        .collect();
    let card = CpuPrimitive {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: glam::Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: [1.0; 4],
            unlit: true,
            double_sided: true,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    };
    CpuScene {
        primitives: vec![card],
        ..CpuScene::default()
    }
}

/// Head on from +z, so the card fills the frame.
fn head_on() -> OrbitCamera {
    OrbitCamera {
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

/// A renderer whose display bytes are the tonemap of the card's radiance alone: no bloom, AO, FXAA or dither.
fn plain_renderer(gpu: &GpuContext, scene: &CpuScene) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, W, H);
    renderer.upload_scene(gpu, scene);
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    renderer.fxaa = FxaaMode::Off;
    renderer.dither = false;
    renderer
}

fn render(gpu: &GpuContext, renderer: &mut ForwardRenderer) -> Vec<u8> {
    renderer
        .render_to_pixels(gpu, W, H, &head_on())
        .expect("headless render must succeed")
}

fn centre(frame: &[u8]) -> [u8; 3] {
    let i = (((H / 2) * W + W / 2) * 4) as usize;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// Under every tonemapper a grey card brightened stop by stop climbs from black to white, and stays grey.
#[test]
fn every_tonemapper_ramps_a_grey_card_from_black_to_white() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = plain_renderer(&gpu, &unlit_card([1.0; 3], [1.0; 3]));
    for tonemapper in Tonemapper::ALL {
        renderer.tonemapper = tonemapper;
        let ramp: Vec<(i32, [u8; 3])> = (-12..=10)
            .map(|ev| {
                renderer.exposure_ev = ev as f32;
                (ev, centre(&render(&gpu, &mut renderer)))
            })
            .collect();
        eprintln!("{tonemapper:?}: {ramp:?}");
        for (ev, [r, g, b]) in &ramp {
            assert!(
                r.abs_diff(*g) <= 1 && g.abs_diff(*b) <= 1,
                "{tonemapper:?} tints a grey card at {ev} EV: {r} {g} {b}"
            );
        }
        for pair in ramp.windows(2) {
            assert!(
                pair[1].1[1] >= pair[0].1[1],
                "{tonemapper:?} darkens from {:?} to {:?}",
                pair[0],
                pair[1]
            );
        }
        let level = |ev: i32| ramp.iter().find(|(e, _)| *e == ev).map(|(_, rgb)| rgb[1]);
        assert!(
            level(-12) <= Some(1),
            "{tonemapper:?} is not black 12 stops down"
        );
        assert!(
            level(10) >= Some(254),
            "{tonemapper:?} is not white 10 stops up"
        );
        let mid: Vec<u8> = (-4..=2).map(|ev| level(ev).unwrap_or(0)).collect();
        assert!(
            mid.windows(2).all(|pair| pair[1] > pair[0]),
            "{tonemapper:?} flattens the mid-tones: {mid:?}"
        );
    }
}

/// PBR Neutral shows a base colour under unit light as it is, less its toe's 0.04; ACES and AgX move it.
#[test]
fn pbr_neutral_keeps_a_base_colour_below_its_compression() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let base = [0.5, 0.3, 0.1];
    let mut renderer = plain_renderer(&gpu, &unlit_card(base, base));
    let mut shown = Vec::new();
    for tonemapper in Tonemapper::ALL {
        renderer.tonemapper = tonemapper;
        shown.push(centre(&render(&gpu, &mut renderer)));
    }
    let expected = base.map(|c| linear_to_srgb(c - 0.04));
    eprintln!("ACES, PBR Neutral, AgX: {shown:?}; Neutral expected {expected:?}");
    for (got, want) in shown[1].iter().zip(expected) {
        assert!(
            got.abs_diff(want) <= 1,
            "PBR Neutral showed {:?}, not {expected:?}",
            shown[1]
        );
    }
    let aces = base.map(|c| linear_to_srgb(aces_tonemap(c)));
    for (got, want) in shown[0].iter().zip(aces) {
        assert!(
            got.abs_diff(want) <= 1,
            "ACES showed {:?}, not {aces:?}",
            shown[0]
        );
    }
    assert!(
        shown[0][0].abs_diff(shown[1][0]) > 10,
        "the pick did not reach the tonemap"
    );
    let agx_moved = (0..3).map(|c| shown[2][c].abs_diff(shown[1][c])).max();
    assert!(
        agx_moved > Some(10),
        "AgX drew Neutral's colour: {:?}",
        shown[2]
    );
}

/// A bright red card stays saturated under ACES, which maps each channel alone, and pales towards white under the others.
#[test]
fn neutral_and_agx_desaturate_a_bright_saturated_card() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let red = [8.0, 0.05, 0.05];
    let mut renderer = plain_renderer(&gpu, &unlit_card(red, red));
    let mut shown = Vec::new();
    for tonemapper in Tonemapper::ALL {
        renderer.tonemapper = tonemapper;
        shown.push(centre(&render(&gpu, &mut renderer)));
    }
    eprintln!("ACES, PBR Neutral, AgX: {shown:?}");
    assert_eq!(shown[0][0], 255, "ACES clips the red channel");
    assert!(
        shown[0][1] < 90,
        "ACES lifted the dim green: {:?}",
        shown[0]
    );
    for (tonemapper, rgb) in Tonemapper::ALL.iter().zip(&shown).skip(1) {
        assert!(rgb[0] >= 230, "{tonemapper:?} dimmed the red: {rgb:?}");
        assert!(
            rgb[1] > shown[0][1] + 40 && rgb[2] > shown[0][2] + 40,
            "{tonemapper:?} kept the highlight saturated: {rgb:?} against ACES's {:?}",
            shown[0]
        );
    }
}

/// What a table shows for a corner's colour: each channel bent its own way, then red and blue swapped.
fn bent([r, g, b]: [f32; 3]) -> [f32; 3] {
    [0.1 + 0.8 * b, g * g, 1.0 - r]
}

fn bent_table(size: u32) -> ColorLut {
    let at = |index: u32| index as f32 / (size - 1) as f32;
    let mut texels = Vec::new();
    for (b, g, r) in
        (0..size).flat_map(|b| (0..size).flat_map(move |g| (0..size).map(move |r| (b, g, r))))
    {
        let [r, g, b] = bent([at(r), at(g), at(b)]);
        texels.push([r, g, b, 1.0]);
    }
    ColorLut { size, texels }
}

/// On both target kinds, at half and at full strength; a table taken away leaves the picture of before.
#[test]
fn a_colour_table_grades_the_encoded_picture() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let base = [0.5, 0.3, 0.1];
    let mut renderer = plain_renderer(&gpu, &unlit_card(base, base));
    for format in [
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ] {
        let shown = |renderer: &mut ForwardRenderer| {
            let frame = renderer.render_to_pixels_with_format(&gpu, W, H, &head_on(), format);
            centre(&frame.expect("headless render must succeed"))
        };
        assert!(!renderer.color_table_loaded());
        let plain = shown(&mut renderer);
        renderer.set_color_table(&gpu, Some(&bent_table(33)));
        assert!(renderer.color_table_loaded());
        let encoded = base.map(|c| f32::from(linear_to_srgb(aces_tonemap(c))) / 255.0);
        for strength in [1.0, 0.5, 0.0] {
            renderer.color_table_strength = strength;
            let graded = shown(&mut renderer);
            let expected: [f32; 3] = std::array::from_fn(|c| {
                255.0 * (encoded[c] + (bent(encoded)[c] - encoded[c]) * strength)
            });
            eprintln!("{format:?} at {strength}: {plain:?} becomes {graded:?}, for {expected:?}");
            for (got, want) in graded.iter().zip(expected) {
                let off = (f32::from(*got) - want).abs();
                assert!(
                    off <= 1.5,
                    "{format:?} at {strength}: {graded:?}, not {expected:?}"
                );
            }
        }
        renderer.color_table_strength = 1.0;
        renderer.set_color_table(&gpu, None);
        assert_eq!(shown(&mut renderer), plain, "{format:?}");
    }
}

/// The encoded level ACES and sRGB give each pixel of `hdr` before the target rounds it, on a 0..255 scale.
fn exact_levels(hdr: &[u16]) -> Vec<[f64; 3]> {
    hdr.as_chunks::<4>()
        .0
        .iter()
        .map(|texel| {
            std::array::from_fn(|c| {
                let mapped = f64::from(aces_tonemap(half_to_f32(texel[c])));
                let encoded = if mapped < 0.003_130_8 {
                    mapped * 12.92
                } else {
                    1.055 * mapped.powf(1.0 / 2.4) - 0.055
                };
                encoded * 255.0
            })
        })
        .collect()
}

/// Per 8x8 tile, the mean of |shown - exact| over channels and tiles: how far rounding moved each tile's mean.
fn tile_mean_error(frame: &[u8], exact: &[[f64; 3]]) -> f64 {
    let (mut total, mut tiles) = (0.0, 0.0);
    for ty in 0..H / 8 {
        for tx in 0..W / 8 {
            for c in 0..3 {
                let (mut shown, mut wanted) = (0.0, 0.0);
                for k in 0..64 {
                    let p = ((ty * 8 + k / 8) * W + tx * 8 + k % 8) as usize;
                    shown += f64::from(frame[p * 4 + c]);
                    wanted += exact[p][c];
                }
                total += ((shown - wanted) / 64.0).abs();
                tiles += 1.0;
            }
        }
    }
    total / tiles
}

/// The most any byte moved between two frames.
fn widest_move(a: &[u8], b: &[u8]) -> u8 {
    a.iter()
        .zip(b)
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap_or(0)
}

/// How far a frame's mean RGB byte sits from the exact levels' mean.
fn mean_bias(frame: &[u8], exact: &[[f64; 3]]) -> f64 {
    let count = (exact.len() * 3) as f64;
    let exact_mean = exact.iter().flatten().sum::<f64>() / count;
    frame
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| &p[..3])
        .map(|&b| f64::from(b))
        .sum::<f64>()
        / count
        - exact_mean
}

/// A shallow ramp, half a level per tile: undithered, each band rounds to one level; dithered, each tile's mean tracks
/// the exact value, no pixel moves by more than one level, and the mean stays where the target's encode puts it. The
/// non-sRGB target encodes in the shader, exactly; an sRGB target re-encodes the decoded code in its own rounding.
#[test]
fn the_dither_breaks_a_gradients_bands_and_keeps_its_mean() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    for format in [
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ] {
        let mut renderer = plain_renderer(&gpu, &unlit_card([0.18; 3], [0.24; 3]));
        let frame = |renderer: &mut ForwardRenderer| {
            renderer
                .render_to_pixels_with_format(&gpu, W, H, &head_on(), format)
                .expect("headless render must succeed")
        };
        let banded = frame(&mut renderer);
        let exact = exact_levels(&renderer.read_hdr_target(&gpu).expect("HDR readback"));
        renderer.dither = true;
        let dithered = frame(&mut renderer);

        let (banded_error, dithered_error) = (
            tile_mean_error(&banded, &exact),
            tile_mean_error(&dithered, &exact),
        );
        let moved = banded.iter().zip(&dithered).filter(|(a, b)| a != b).count();
        let widest = widest_move(&banded, &dithered);
        let (banded_bias, dithered_bias) =
            (mean_bias(&banded, &exact), mean_bias(&dithered, &exact));
        eprintln!(
            "{format:?}: tile mean error banded {banded_error:.4}, dithered {dithered_error:.4}; {moved} bytes \
             moved, at most {widest}; mean against the exact levels: banded {banded_bias:.4}, dithered \
             {dithered_bias:.4}"
        );
        assert!(
            banded_error > 0.1,
            "{format:?}: the ramp shows no bands to break: {banded_error}"
        );
        assert!(
            widest <= 1,
            "{format:?}: the dither moved a byte by {widest} levels"
        );
        assert!(
            moved > banded.len() / 8,
            "{format:?}: the dither moved only {moved} bytes"
        );
        if format.is_srgb() {
            // The target's encode rounds its own way (llvmpipe's low by 0.24 levels); the dither may only lessen that.
            assert!(
                dithered_error < 0.5 * banded_error,
                "{format:?}: the dither left the bands: tile error {dithered_error} against {banded_error}"
            );
            assert!(
                dithered_bias.abs() <= banded_bias.abs(),
                "{format:?}: the dither moved the mean by {dithered_bias} against the bands' {banded_bias}"
            );
        } else {
            assert!(
                dithered_error < 0.25 * banded_error,
                "{format:?}: the dither left the bands: tile error {dithered_error} against {banded_error}"
            );
            assert!(
                dithered_bias.abs() < 0.02,
                "{format:?}: the dithered mean is {dithered_bias} levels off the exact one"
            );
        }
    }
}
