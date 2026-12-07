//! Split-sum IBL checked against properties the maths guarantees, not driver-dependent golden images.
//! A dropped sin(theta) solid-angle weight doubles irradiance yet looks plausible on a rendered frame.

use kataglyphis_webgpu_renderer::render::ibl::{
    BrdfLut, IblEnvironment, BRDF_LUT_SIZE, ENV_SIZE, IRRADIANCE_SIZE, PREFILTER_MIPS,
    PREFILTER_SIZE,
};
use kataglyphis_webgpu_renderer::{
    decode_hdr, load_gltf, EquirectImage, ForwardRenderer, GpuContext, OrbitCamera,
};

fn cube_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets/cube.gltf")
}

/// Bright above the equator, dark below: its variance is resolution-independent across mips.
fn split_environment(width: u32, height: u32, upper: f32, lower: f32) -> EquirectImage {
    let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let value = if y < height / 2 { upper } else { lower };
        for _ in 0..width {
            rgba32f.extend_from_slice(&[value, value, value, 1.0]);
        }
    }
    EquirectImage::new(width, height, rgba32f).expect("split environment is well formed")
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
}

fn variance(values: &[f32]) -> f32 {
    let m = mean(values);
    values.iter().map(|v| (v - m) * (v - m)).sum::<f32>() / values.len() as f32
}

#[test]
fn a_constant_environment_convolves_to_its_own_radiance() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // Constant L gives E = PI * L and the map stores E / PI, so every texel reads back L.
    let environment =
        IblEnvironment::bake(&gpu, &EquirectImage::constant(64, 32, [0.25, 0.5, 0.7]));
    // L as the half-float environment holds it: rounding 0.7 there and the result again would take two steps.
    let radiance = environment.read_environment_face(&gpu, 0, 0)[0];

    let mut worst = 0.0f32;
    for face in 0..6u32 {
        let texels = environment.read_irradiance_face(&gpu, face);
        assert_eq!(texels.len(), (IRRADIANCE_SIZE * IRRADIANCE_SIZE) as usize);
        for texel in &texels {
            for channel in 0..3 {
                let relative = (texel[channel] - radiance[channel]).abs() / radiance[channel];
                worst = worst.max(relative);
            }
        }
    }

    // 0.001 fails a regression to left-endpoint quadrature yet allows half-float storage.
    assert!(
        worst < 0.001,
        "constant environment did not convolve to itself: worst relative error {worst}"
    );
    eprintln!("uniform-environment irradiance: worst relative error {worst:.6}");
}

/// A one-colour cube lights like that colour as the sky pass draws it: the cube bake reaches the irradiance map.
#[test]
fn a_one_colour_skybox_lights_with_its_drawn_radiance() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let faces =
        kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces::solid([[180, 120, 60, 255]; 6]);
    let panorama = EquirectImage::from_cubemap(&faces, 64, 32);
    let radiance: [f32; 3] = std::array::from_fn(|channel| panorama.rgba32f[channel]);
    assert!(
        radiance[0] > radiance[1] && radiance[1] > radiance[2],
        "{radiance:?}"
    );
    let environment = IblEnvironment::bake(&gpu, &panorama);
    // The colour as the half-float environment holds it, so the tolerance covers only the result's own rounding.
    let radiance = environment.read_environment_face(&gpu, 0, 0)[0];
    for face in 0..6u32 {
        for texel in environment.read_irradiance_face(&gpu, face) {
            for channel in 0..3 {
                let relative = (texel[channel] - radiance[channel]).abs() / radiance[channel];
                assert!(
                    relative < 0.001,
                    "face {face} channel {channel}: {} against {}",
                    texel[channel],
                    radiance[channel]
                );
            }
        }
    }
}

#[test]
fn a_constant_environment_prefilters_to_its_own_radiance_at_every_roughness() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // A normalised average leaves a constant untouched; a bad `total_weight` darkens with roughness.
    let radiance = [0.4f32, 0.4, 0.4];
    let environment = IblEnvironment::bake(&gpu, &EquirectImage::constant(64, 32, radiance));

    for mip in 0..PREFILTER_MIPS {
        let mut worst = 0.0f32;
        for face in 0..6u32 {
            for texel in environment.read_prefiltered_face(&gpu, face, mip) {
                worst = worst.max((texel[0] - radiance[0]).abs() / radiance[0]);
            }
        }
        assert!(
            worst < 0.01,
            "prefilter mip {mip} (roughness {}) drifted from a constant environment: {worst}",
            mip as f32 / (PREFILTER_MIPS - 1) as f32
        );
        eprintln!("prefilter mip {mip}: worst relative error {worst:.5}");
    }
}

#[test]
fn irradiance_never_exceeds_the_brightest_radiance_in_the_environment() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // (1/PI) * integral of L cos(theta) dw <= L_max; over-counted solid angle breaks it.
    let bright = 4.0f32;
    let image = split_environment(64, 32, bright, 0.0);
    assert_eq!(image.max_radiance(), bright);
    let environment = IblEnvironment::bake(&gpu, &image);

    let mut highest = 0.0f32;
    let mut lowest = f32::INFINITY;
    for face in 0..6u32 {
        for texel in environment.read_irradiance_face(&gpu, face) {
            highest = highest.max(texel[0]);
            lowest = lowest.min(texel[0]);
        }
    }

    assert!(
        highest <= bright * 1.01,
        "irradiance {highest} exceeds the environment's maximum radiance {bright}"
    );
    // Not trivially: up- and down-facing normals must span most of the range.
    assert!(
        highest > bright * 0.8,
        "the up-facing normal should see nearly the full bright hemisphere, got {highest}"
    );
    assert!(
        lowest < bright * 0.2,
        "the down-facing normal should see nearly none of it, got {lowest}"
    );
    eprintln!("bounded-environment irradiance: max {highest:.4}, min {lowest:.4}, bound {bright}");
}

#[test]
fn higher_roughness_prefilter_mips_are_strictly_blurrier() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    let environment = IblEnvironment::bake(&gpu, &split_environment(128, 64, 1.0, 0.0));

    // Face 4 (+Z) straddles the equator; blur moves texels to the mean, so variance falls.
    let variances: Vec<f32> = (0..PREFILTER_MIPS)
        .map(|mip| {
            let face: Vec<f32> = environment
                .read_prefiltered_face(&gpu, 4, mip)
                .into_iter()
                .map(|texel| texel[0])
                .collect();
            assert_eq!(
                face.len(),
                ((PREFILTER_SIZE >> mip) * (PREFILTER_SIZE >> mip)) as usize
            );
            variance(&face)
        })
        .collect();

    eprintln!("prefilter variance by mip (roughness 0 -> 1): {variances:?}");
    for mip in 1..PREFILTER_MIPS as usize {
        assert!(
            variances[mip] < variances[mip - 1],
            "mip {mip} (variance {}) is not blurrier than mip {} (variance {})",
            variances[mip],
            mip - 1,
            variances[mip - 1]
        );
    }
    // Substantially: roughness 1.0 should smear the edge nearly flat.
    assert!(
        variances[PREFILTER_MIPS as usize - 1] < variances[0] * 0.25,
        "roughness 1.0 barely blurred anything: {variances:?}"
    );
}

#[test]
fn the_brdf_lut_stays_in_range_and_conserves_energy() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    let lut = BrdfLut::new(&gpu);
    let table = lut.read_back(&gpu);
    assert_eq!(table.len(), (BRDF_LUT_SIZE * BRDF_LUT_SIZE) as usize);

    let mut worst_sum = 0.0f32;
    for entry in &table {
        assert!(
            (0.0..=1.0).contains(&entry[0]) && (0.0..=1.0).contains(&entry[1]),
            "BRDF LUT entry out of [0,1]: {entry:?}"
        );
        // scale + bias is the reflectance at F0 = 1, which cannot exceed 1.
        worst_sum = worst_sum.max(entry[0] + entry[1]);
    }
    assert!(
        worst_sum <= 1.0 + 1e-2,
        "BRDF LUT creates energy: max scale + bias = {worst_sum}"
    );
    eprintln!("BRDF LUT: max scale + bias = {worst_sum:.4}");
}

#[test]
fn the_brdf_lut_reproduces_the_known_mirror_and_grazing_behaviour() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    let table = BrdfLut::new(&gpu).read_back(&gpu);
    let at = |n_dot_v_index: u32, roughness_index: u32| {
        table[(roughness_index * BRDF_LUT_SIZE + n_dot_v_index) as usize]
    };

    let smooth = 0u32;
    let rough = BRDF_LUT_SIZE - 1;
    let grazing = 0u32;
    let normal_incidence = BRDF_LUT_SIZE - 1;
    // A perfect mirror is lossless: scale + bias is 1 at every angle, Fresnel only splits it.

    for n_dot_v in [grazing, BRDF_LUT_SIZE / 2, normal_incidence] {
        let [scale, bias] = at(n_dot_v, smooth);
        assert!(
            (scale + bias - 1.0).abs() < 0.02,
            "a mirror must be lossless at N.V index {n_dot_v}: {scale} + {bias}"
        );
    }

    // At normal incidence F = F0, so the whole answer is the scale on F0.
    let [scale, bias] = at(normal_incidence, smooth);
    assert!(
        scale > 0.98 && bias < 0.02,
        "mirror at normal incidence should be (1, 0), got ({scale}, {bias})"
    );

    // At grazing incidence Fresnel goes to 1 whatever F0 is, so the bias dominates.
    let [grazing_scale, grazing_bias] = at(grazing, smooth);
    assert!(
        grazing_bias > grazing_scale,
        "grazing Fresnel should be F0-independent, got scale {grazing_scale} bias {grazing_bias}"
    );

    // Roughness costs energy: the Smith term loses light to shadowing and masking.
    let smooth_total = {
        let [s, b] = at(BRDF_LUT_SIZE / 2, smooth);
        s + b
    };
    let rough_total = {
        let [s, b] = at(BRDF_LUT_SIZE / 2, rough);
        s + b
    };
    assert!(
        rough_total < smooth_total,
        "roughness 1 ({rough_total}) must lose more energy than roughness 0 ({smooth_total})"
    );
    eprintln!(
        "BRDF LUT: mirror total {smooth_total:.4}, roughest total {rough_total:.4}, \
         grazing (scale {grazing_scale:.4}, bias {grazing_bias:.4})"
    );
}

#[test]
fn the_equirect_projection_puts_the_sky_on_the_right_faces() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // A flipped latitude or mirrored basis swaps +Y and -Y, which a smooth panorama hides.
    let environment = IblEnvironment::bake(&gpu, &split_environment(128, 64, 1.0, 0.0));
    let face_mean = |face: u32| {
        let values: Vec<f32> = environment
            .read_environment_face(&gpu, face, 0)
            .into_iter()
            .map(|texel| texel[0])
            .collect();
        mean(&values)
    };

    let up = face_mean(2);
    let down = face_mean(3);
    assert!(
        up > 0.95,
        "+Y face must be entirely the bright half, got {up}"
    );
    assert!(
        down < 0.05,
        "-Y face must be entirely the dark half, got {down}"
    );

    // Side faces straddle the equator; one taking latitude from the wrong axis would not.
    for face in [0u32, 1, 4, 5] {
        let side = face_mean(face);
        assert!(
            (side - 0.5).abs() < 0.1,
            "side face {face} should straddle the equator, got mean {side}"
        );
    }
}

/// Renders the bundled cube and returns the frame bytes.
fn render(renderer: &mut ForwardRenderer, gpu: &GpuContext) -> Vec<u8> {
    renderer
        .render_to_pixels(gpu, 128, 128, &OrbitCamera::default())
        .expect("headless render must succeed")
}

#[test]
fn with_no_environment_the_analytic_path_renders_exactly_what_it_always_did() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    let scene = load_gltf(cube_path()).expect("cube.gltf must load");
    let mut renderer = ForwardRenderer::new(&gpu, 128, 128);
    renderer.upload_scene(&gpu, &scene);
    assert!(
        !renderer.environment_enabled(),
        "IBL must be off until an environment is set"
    );
    let baseline = render(&mut renderer, &gpu);

    // Setting and clearing an environment must restore the analytic frame byte for byte.
    let mut round_tripped = ForwardRenderer::new(&gpu, 128, 128);
    round_tripped.upload_scene(&gpu, &scene);
    round_tripped.set_environment(&gpu, &EquirectImage::sky(64, 32));
    assert!(round_tripped.environment_enabled());
    round_tripped.clear_environment(&gpu);
    assert!(!round_tripped.environment_enabled());

    assert_eq!(
        baseline,
        render(&mut round_tripped, &gpu),
        "clearing the environment did not restore the analytic path exactly"
    );
}

#[test]
fn setting_an_environment_actually_changes_the_rendered_frame() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // The only test that fails if the baked maps never reach the shader.
    let scene = load_gltf(cube_path()).expect("cube.gltf must load");
    let mut renderer = ForwardRenderer::new(&gpu, 128, 128);
    renderer.upload_scene(&gpu, &scene);
    let analytic = render(&mut renderer, &gpu);

    // Far brighter than the analytic sky, so the cube's shaded side must lift.
    renderer.set_environment(&gpu, &EquirectImage::constant(64, 32, [3.0, 3.0, 3.0]));
    let lit = render(&mut renderer, &gpu);
    assert_ne!(
        analytic, lit,
        "the baked environment never reached the frame"
    );

    // Cube pixels only: the sky pass ignores IBL and would dilute the signal.
    let cube_luma = |pixels: &[u8]| {
        let mut total = 0u64;
        let mut count = 0u64;
        for pixel in pixels.as_chunks::<4>().0 {
            // The cube is red-dominant; the sky is blue-dominant.
            if pixel[0] > pixel[2] {
                total += pixel[0] as u64 + pixel[1] as u64 + pixel[2] as u64;
                count += 1;
            }
        }
        assert!(count > 100, "found only {count} cube pixels to compare");
        total as f64 / count as f64
    };

    let analytic_luma = cube_luma(&analytic);
    let lit_luma = cube_luma(&lit);
    eprintln!("cube mean luma: analytic {analytic_luma:.2}, environment-lit {lit_luma:.2}");
    assert!(
        lit_luma > analytic_luma + 5.0,
        "a 3.0-radiance environment should brighten the cube: {analytic_luma} -> {lit_luma}"
    );

    // A dark environment must push the other way, so adding a constant cannot pass.
    renderer.set_environment(&gpu, &EquirectImage::constant(64, 32, [0.01, 0.01, 0.01]));
    let dim_luma = cube_luma(&render(&mut renderer, &gpu));
    eprintln!("cube mean luma: dark environment {dim_luma:.2}");
    assert!(
        dim_luma < analytic_luma,
        "a near-black environment should darken the cube: {analytic_luma} -> {dim_luma}"
    );
}

/// Encodes a flat (unRLE'd) `.hdr`; test-local, since the renderer only reads `.hdr`.
fn encode_hdr_flat(image: &EquirectImage) -> Vec<u8> {
    let mut out = format!(
        "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {} +X {}\n",
        image.height, image.width
    )
    .into_bytes();
    for texel in image.rgba32f.as_chunks::<4>().0 {
        let max = texel[0].max(texel[1]).max(texel[2]);
        if max < 1e-32 {
            out.extend_from_slice(&[0; 4]);
            continue;
        }
        // frexp by hand, matching Radiance's setcolr: max = v * 2^e, v in [0.5, 1).
        let mut e = 0i32;
        let mut v = max;
        while v >= 1.0 {
            v *= 0.5;
            e += 1;
        }
        while v < 0.5 {
            v *= 2.0;
            e -= 1;
        }
        let scale = f64::from(v) * 256.0 / f64::from(max);
        out.extend_from_slice(&[
            (f64::from(texel[0]) * scale) as u8,
            (f64::from(texel[1]) * scale) as u8,
            (f64::from(texel[2]) * scale) as u8,
            (e + 128) as u8,
        ]);
    }
    out
}

#[test]
fn hdr_bytes_decode_and_bake_into_the_same_environment_as_the_source_pixels() {
    // sky -> .hdr -> decode -> bake against baking the sky directly; only the bake needs a GPU.
    let sky = EquirectImage::sky(64, 32);
    let bytes = encode_hdr_flat(&sky);
    let decoded = decode_hdr(&bytes).expect("the encoded sky must decode");
    assert_eq!((decoded.width, decoded.height), (sky.width, sky.height));

    let mut worst = 0.0f32;
    for (got, want) in decoded
        .rgba32f
        .as_chunks::<4>()
        .0
        .iter()
        .zip(sky.rgba32f.as_chunks::<4>().0)
    {
        let max = want[0].max(want[1]).max(want[2]);
        for channel in 0..3 {
            worst = worst.max((got[channel] - want[channel]).abs() / max);
        }
    }
    eprintln!("hdr round-trip of the sky: worst relative error {worst:.6}");
    assert!(
        worst < 1.0 / 128.0,
        "RGBE round-trip error {worst} exceeds its quantum"
    );

    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    let direct = IblEnvironment::bake(&gpu, &sky);
    let via_hdr = IblEnvironment::bake_hdr(&gpu, &bytes).expect("bake_hdr composes decode + bake");

    // Averaging cannot grow the RGBE quantum; 2% also covers half-float storage.
    let mut worst = 0.0f32;
    for face in 0..6u32 {
        let a = direct.read_irradiance_face(&gpu, face);
        let b = via_hdr.read_irradiance_face(&gpu, face);
        for (x, y) in a.iter().zip(&b) {
            for channel in 0..3 {
                worst = worst.max((x[channel] - y[channel]).abs() / x[channel].max(1e-3));
            }
        }
    }
    eprintln!("irradiance from .hdr vs from source pixels: worst relative diff {worst:.6}");
    assert!(
        worst < 0.02,
        "baking the decoded .hdr diverged from the source: {worst}"
    );
}

#[test]
fn the_brdf_table_is_baked_once_and_shared_across_environments() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };

    // The LUT has no environment term, so rebaking it per environment would be waste.
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    assert!(
        renderer.brdf_lut().is_none(),
        "nothing should bake before use"
    );

    renderer.set_environment(&gpu, &EquirectImage::constant(32, 16, [1.0, 1.0, 1.0]));
    let first = renderer
        .brdf_lut()
        .expect("set_environment bakes the LUT")
        .read_back(&gpu);

    renderer.set_environment(&gpu, &EquirectImage::sky(32, 16));
    let second = renderer
        .brdf_lut()
        .expect("the LUT survives")
        .read_back(&gpu);

    assert_eq!(
        first, second,
        "the BRDF LUT must not depend on the environment"
    );
}

/// A small sun moved by a quarter cube texel is found every time: a bake that aliased it would lose it at some offsets,
/// and the irradiance towards it would keep the sun the directional light already supplies.
#[test]
fn a_small_sun_is_found_and_left_out_at_any_sub_texel_offset() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    // Four panorama texels per cube texel; the panorama's centre is +X, the irradiance face 0.
    let (width, height) = (2048u32, 1024u32);
    let sky = 0.1f32;
    let mut irradiance = Vec::new();
    for shift in 0..4u32 {
        let mut rgba32f = vec![sky; (width * height * 4) as usize];
        for v in height / 2 - 1..height / 2 + 1 {
            for u in width / 2 + shift..width / 2 + shift + 2 {
                let i = ((v * width + u) * 4) as usize;
                rgba32f[i..i + 3].copy_from_slice(&[1.0e4; 3]);
            }
        }
        let image = EquirectImage::new(width, height, rgba32f).expect("well formed");
        let environment = IblEnvironment::bake(&gpu, &image);
        let mask = environment.read_sun_mask(&gpu);
        let off = angle_degrees(mask.direction, [1.0, 0.0, 0.0]);
        // A point sun is found to within a 2.8-degree texel of the search's finer mip, well inside the 10-degree disk.
        assert!(
            off < 2.5,
            "shift {shift}: the search put the sun at {:?}, {off} degrees off +X",
            mask.direction
        );
        let face = environment.read_irradiance_face(&gpu, 0);
        let centre = IRRADIANCE_SIZE / 2;
        irradiance.push(face[(centre * IRRADIANCE_SIZE + centre) as usize][0]);
    }
    eprintln!("irradiance towards the left-out sun per quarter-texel shift: {irradiance:?}");
    // The sun alone, baked, adds about 0.12 to the sky's 0.1.
    assert!(
        irradiance.iter().all(|&e| (e - sky).abs() < 0.01 * sky),
        "the sky's {sky} with the sun left out, got {irradiance:?}"
    );
}

/// The WebGPU cube face `dir` hits and its row-major texel on a `size`-texel face, as `ibl.rs`'s `cube_face_st`.
fn cube_texel(dir: [f32; 3], size: u32) -> (u32, usize) {
    let [x, y, z] = dir;
    let (face, s, t, major) = if x.abs() >= y.abs() && x.abs() >= z.abs() {
        if x > 0.0 {
            (0, -z, -y, x.abs())
        } else {
            (1, z, -y, x.abs())
        }
    } else if y.abs() >= z.abs() {
        if y > 0.0 {
            (2, x, z, y.abs())
        } else {
            (3, x, -z, y.abs())
        }
    } else if z > 0.0 {
        (4, x, -y, z.abs())
    } else {
        (5, -x, -y, z.abs())
    };
    let texel = |c: f32| ((0.5 * (c / major + 1.0) * size as f32) as u32).min(size - 1);
    (face, (texel(t) * size + texel(s)) as usize)
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / length)
}

fn angle_degrees(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (a, b) = (unit(a), unit(b));
    (a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

/// BeschleunigerBallett's photo sky's sun, measured from its faces: the centroid of their saturated texels.
const PHOTO_SUN: [f32; 3] = [0.6248, 0.6769, 0.3891];
/// What `aces_tonemap_inverse` makes of a saturated photo texel: the radiance of the photo's sun disk.
const SATURATED: f32 = 7.242;

/// `radiance` along each texel's direction, panoramised as `from_cubemap` does.
fn panorama((width, height): (u32, u32), radiance: impl Fn([f32; 3]) -> [f32; 3]) -> EquirectImage {
    let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let latitude = (0.5 - (y as f32 + 0.5) / height as f32) * std::f32::consts::PI;
        for x in 0..width {
            let longitude = ((x as f32 + 0.5) / width as f32 - 0.5) * std::f32::consts::TAU;
            let [r, g, b] = radiance([
                latitude.cos() * longitude.cos(),
                latitude.sin(),
                latitude.cos() * longitude.sin(),
            ]);
            rgba32f.extend_from_slice(&[r, g, b, 1.0]);
        }
    }
    EquirectImage::new(width, height, rgba32f).expect("well formed")
}

/// A sky of one radiance with a disk of `disk` within `radius_deg` of `sun`.
fn sky_with_disk(
    size: (u32, u32),
    sky: [f32; 3],
    (sun, radius_deg): ([f32; 3], f32),
    disk: f32,
) -> EquirectImage {
    panorama(size, |dir| {
        if angle_degrees(dir, sun) < radius_deg {
            [disk; 3]
        } else {
            sky
        }
    })
}

/// The worst relative deviation from `sky` over every texel of every face, per map.
fn worst_off(faces: impl Iterator<Item = Vec<[f32; 3]>>, sky: [f32; 3]) -> f32 {
    faces
        .flatten()
        .flat_map(|texel| (0..3).map(move |c| (texel[c] - sky[c]).abs() / sky[c]))
        .fold(0.0, f32::max)
}

/// The photo sky's saturated sun lights the scene through the directional Sun only: every map the bake writes is the
/// sky around the disk, while 4 degrees of 7.2 would light a mirror facing it 7 times as bright.
#[test]
fn a_photo_skys_saturated_sun_is_left_out_of_every_map() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let sky = [0.5f32, 0.7, 1.0];
    let sun = unit(PHOTO_SUN);
    let image = sky_with_disk((256, 128), sky, (sun, 4.0), SATURATED);
    assert_eq!(image.max_radiance(), SATURATED);
    let environment = IblEnvironment::bake(&gpu, &image);

    let mask = environment.read_sun_mask(&gpu);
    let off = angle_degrees(mask.direction, sun);
    eprintln!(
        "photo sun: found {:?}, {off:.2} degrees off, ring {:?}",
        mask.direction, mask.ring
    );
    assert!(off < 1.5, "the search put the sun {off} degrees off");
    for c in 0..3 {
        assert!(
            (mask.ring[c] - sky[c]).abs() < 0.01 * sky[c],
            "the ring {:?} is not the sky {sky:?}",
            mask.ring
        );
    }

    let environment_off = worst_off(
        (0..6).map(|f| environment.read_environment_face(&gpu, f, 0)),
        sky,
    );
    let irradiance_off = worst_off(
        (0..6).map(|f| environment.read_irradiance_face(&gpu, f)),
        sky,
    );
    let (face, texel) = cube_texel(sun, PREFILTER_SIZE);
    let mirror = environment.read_prefiltered_face(&gpu, face, 0)[texel];
    let (face, texel) = cube_texel(sun, PREFILTER_SIZE >> 1);
    let glossy = environment.read_prefiltered_face(&gpu, face, 1)[texel];
    eprintln!(
        "worst off the sky: environment {environment_off:.4}, irradiance {irradiance_off:.4}; \
         prefiltered towards the sun: mip 0 {mirror:?}, mip 1 {glossy:?}"
    );
    assert!(
        environment_off < 0.01,
        "the environment keeps the sun: {environment_off}"
    );
    assert!(
        irradiance_off < 0.002,
        "the irradiance keeps the sun: {irradiance_off}"
    );
    for c in 0..3 {
        assert!(
            (mirror[c] - sky[c]).abs() < 0.01 * sky[c],
            "a mirror sees {mirror:?}"
        );
        assert!(
            (glossy[c] - sky[c]).abs() < 0.01 * sky[c],
            "a glossy lobe sees {glossy:?}"
        );
    }
}

/// The photo sky's white disk over the glow below it, which saturates green and blue out to 16 degrees.
fn photo_sun_over_its_glow() -> EquirectImage {
    let sky = [0.5f32, 0.7, 1.0];
    let glow = [0.9f32, SATURATED, SATURATED];
    let sun = unit(PHOTO_SUN);
    panorama((256, 128), |dir| match angle_degrees(dir, sun) {
        a if a < 4.0 => [SATURATED; 3],
        a if a < 16.0 && dir[1] < sun[1] => glow,
        _ => sky,
    })
}

/// The direction `degrees` below `sun` on its meridian.
fn below_sun(sun: [f32; 3], degrees: f32) -> [f32; 3] {
    let level = unit([sun[0], 0.0, sun[2]]);
    let elevation = sun[1].asin() - degrees.to_radians();
    [
        level[0] * elevation.cos(),
        elevation.sin(),
        level[2] * elevation.cos(),
    ]
}

/// Below the photo sky's white disk a glow saturates green and blue, nearly as bright in luminance (5.9 against
/// 7.2): the search keys on the dimmest channel, so it centres on the disk, and the glow past 12 degrees stays.
#[test]
fn a_photo_skys_glow_does_not_pull_the_search_off_its_sun() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let sun = unit(PHOTO_SUN);
    let environment = IblEnvironment::bake(&gpu, &photo_sun_over_its_glow());
    let mask = environment.read_sun_mask(&gpu);
    let off = angle_degrees(mask.direction, sun);
    eprintln!(
        "photo sun over its glow: found {:?}, {off:.2} degrees off, ring {:?}",
        mask.direction, mask.ring
    );
    assert!(
        off < 1.5,
        "the glow pulled the search {off} degrees off the sun"
    );

    let (face, texel) = cube_texel(sun, PREFILTER_SIZE);
    let mirror = environment.read_prefiltered_face(&gpu, face, 0)[texel];
    // 13 degrees below the sun, in the glow and past the feather where the bake's cap ends.
    let (face, texel) = cube_texel(below_sun(sun, 13.0), ENV_SIZE);
    let kept = environment.read_environment_face(&gpu, face, 0)[texel];
    eprintln!("a mirror facing the sun sees {mirror:?}; the glow below it keeps {kept:?}");
    assert!(
        mirror[0] < 0.3 * SATURATED,
        "a mirror facing the sun sees its disk: {mirror:?}"
    );
    assert!(
        kept[1] > 0.9 * SATURATED,
        "the glow outside the disk lost its light: {kept:?}"
    );
}

/// The cap fades out from the disk's 10 degrees to the ring's 12, so the glow below the photo's sun climbs back to its
/// own radiance there: a cap that stopped at 10 degrees drew a circle on a mirror facing the sun.
#[test]
fn the_mask_fades_into_a_photo_skys_glow_across_its_feather() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let environment = IblEnvironment::bake(&gpu, &photo_sun_over_its_glow());
    let mask = environment.read_sun_mask(&gpu);
    let faces: Vec<_> = (0..6)
        .map(|f| environment.read_environment_face(&gpu, f, 0))
        .collect();
    let green = |degrees: f32| {
        let (face, texel) = cube_texel(below_sun(unit(mask.direction), degrees), ENV_SIZE);
        faces[face as usize][texel][1]
    };
    // Half the ring's taps lie in the glow, so inside the disk the glow's green comes down to about 4.
    let ring = mask.ring[1];
    let walk: Vec<(f32, f32)> = (0..=22)
        .map(|step| 8.5 + 0.25 * step as f32)
        .map(|degrees| (degrees, green(degrees)))
        .collect();
    eprintln!("the glow's green below the found sun, ring {ring}: {walk:?}");
    assert!(
        ring < 0.7 * SATURATED,
        "the ring {ring} is the glow: the test cannot tell a cap from none"
    );
    for &(degrees, g) in &walk {
        if degrees <= 9.5 {
            assert!(
                (g - ring).abs() < 0.03 * ring,
                "{degrees} degrees, inside the disk: {g} is not the ring's {ring}"
            );
        } else if degrees >= 13.0 {
            assert!(
                g > 0.97 * SATURATED,
                "{degrees} degrees, past the feather: {g} is not the glow's {SATURATED}"
            );
        }
    }
    let back = (green(11.0) - ring) / (SATURATED - ring);
    assert!(
        (0.1..0.9).contains(&back),
        "11 degrees off, in the feather, the cap should be partly lifted: {back} of the way back to the glow"
    );
    // Half-float storage rounds 7.24 to within 0.004.
    for pair in walk.windows(2) {
        assert!(
            pair[1].1 >= pair[0].1 - 0.01,
            "the feather dips from {:?} to {:?}",
            pair[0],
            pair[1]
        );
    }
}

/// A real HDR's sun outshines a photo's ten thousand times; the bake leaves it out the same way and stays finite.
#[test]
fn an_hdr_sun_far_brighter_than_a_photos_is_left_out_too() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let sky = [1.0f32, 1.0, 1.0];
    let sun = unit(PHOTO_SUN);
    // The real sun's quarter degree in a 2K panorama: a few texels at 5e4.
    let image = sky_with_disk((2048, 1024), sky, (sun, 0.27), 5.0e4);
    let environment = IblEnvironment::bake(&gpu, &image);
    let mask = environment.read_sun_mask(&gpu);
    let off = angle_degrees(mask.direction, sun);
    eprintln!(
        "HDR sun: found {:?}, {off:.2} degrees off, ring {:?}",
        mask.direction, mask.ring
    );
    assert!(off < 2.5, "the search put the sun {off} degrees off");
    let environment_off = worst_off(
        (0..6).map(|f| environment.read_environment_face(&gpu, f, 0)),
        sky,
    );
    let irradiance_off = worst_off(
        (0..6).map(|f| environment.read_irradiance_face(&gpu, f)),
        sky,
    );
    let (face, texel) = cube_texel(sun, PREFILTER_SIZE);
    let mirror = environment.read_prefiltered_face(&gpu, face, 0)[texel];
    eprintln!("worst off the sky: environment {environment_off:.4}, irradiance {irradiance_off:.4}; mirror {mirror:?}");
    assert!(
        environment_off < 0.01,
        "the environment keeps the sun: {environment_off}"
    );
    assert!(
        irradiance_off < 0.002,
        "the irradiance keeps the sun: {irradiance_off}"
    );
    assert!(
        mirror.iter().all(|c| (c - 1.0).abs() < 0.01),
        "a mirror sees {mirror:?}"
    );
}

/// A sky without a sun leaves nothing out: the gradient's horizon, a constant, a bright half and a 25-degree patch.
#[test]
fn a_sky_without_a_sun_leaves_nothing_out() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let skies = [
        ("the gradient", EquirectImage::sky(256, 128)),
        (
            "a constant",
            EquirectImage::constant(64, 32, [0.4, 0.4, 0.4]),
        ),
        ("a bright upper half", split_environment(128, 64, 4.0, 0.0)),
        (
            "a bright patch of 25 degrees",
            sky_with_disk(
                (256, 128),
                [0.5, 0.7, 1.0],
                (unit(PHOTO_SUN), 25.0),
                SATURATED,
            ),
        ),
    ];
    for (name, image) in &skies {
        let mask = IblEnvironment::bake(&gpu, image).read_sun_mask(&gpu);
        eprintln!("{name}: {mask:?}");
        assert_eq!(mask.direction, [0.0; 3], "{name}: the bake left a sun out");
    }
}
