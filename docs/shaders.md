# Shader sources and regeneration

`shaders/` owns the WebGPU Slang entry points and shared math. Its manifest
defines the entry points, WGSL destinations and minimum compiler version. A
depth texture is declared as one (`DepthTexture2D`, `DepthTexture2DArray`). `crates/webgpu_renderer/src/shaders/`, the GUI's shader
directory and the renderer's `tests/shaders/` contain generated WGSL, all of
it: `histogram.wgsl` comes from `shaders/histogram/histogram.slang` since 2026-11-23.

Every WebGPU pass is target-neutral Slang: a fullscreen pass takes its uv from
`fullscreen_vs` (the IBL bake included, whose own triangle would have mirrored
the faces and the BRDF LUT on SPIR-V) and a projected point's texel from
`fullscreen_ndc_to_uv` (`ssao`, `gpu_cull`). Atomics are Slang's `Atomic<uint>`,
which slangc 2026.17 emits as WGSL's `atomic<u32>` for a storage buffer and a
`groupshared` array alike; `InterlockedAdd` does not compile for WGSL. A pass
gets a SPIR-V row with the C++ change that binds it. The forward pass's shadow
lookups still convert NDC to uv by hand, WebGPU's way; the shared shadow Slang
replaces them.

Hand a function a copy of a uniform struct, as `sky_grid` and `cloud_unpack` do.
slangc 2026.24.2 otherwise passes a pointer into the uniform, which naga refuses.
Fill a wrapper struct such as `LightRowTaps` member by member. 2026.23.1 and 2026.24.2 emit different WGSL for `{ taps }`,
and an image may carry either.

Run in the family build image from the repository root:

```bash
bash scripts/linux/compile-slang-shaders.sh
bash scripts/linux/compile-slang-shaders.sh --check
```

On Windows use `pwsh -File scripts/windows/Build-SlangShaders.ps1`, with `-Check`
to compare fresh output with the committed WGSL. The check uses a temporary
destination and fails on missing or changed output. Linux's `fmt-clippy` step
runs it. Compiler resolution, import paths, caching and emit validation belong
to ANTfrastructure's Slang driver.

BeschleunigerBallett imports this manifest and shared math from its pinned
OxidANT submodule. Its Vulkan entry points and material modules stay in that
repository. Commit source and generated WGSL here before updating its pin;
an OxidANT checkout needs no parent source tree to run its shader parity tests.

Seven leaf modules under `common/` import nothing and hold what more than one shader needs:
`constants.slang` (`PI`, `MIN_ROUGHNESS`), `hdr_safe.slang` (`HDR_MAX`, 65000, `hdr_safe`, which
finds a NaN by its bits because WGSL may assume floats are finite, and `is_finite`, which reads the exponent bits
for the same reason), `trace_constants.slang` (every
secondary ray's `TRACE_TMIN`, `TRACE_TMAX`, `TRACE_SURFACE_OFFSET` and the punctual shadow ray's
`TRACE_LIGHT_SPAN`), `scene_depth.slang` (`NEAR_DEPTH` 1 and `FAR_DEPTH` 0, the depths of the camera's planes, which the
C++ engine includes and a test holds `render_core::lens` to), `aces.slang` (the five ACES coefficients, `aces_tonemap`, `aces_tonemap_inverse`,
`linear_to_srgb`) and `fullscreen.slang` (`fullscreen_vs`, `fullscreen_uv_to_ndc` and its inverse
`fullscreen_ndc_to_uv`, switched per target, and `fullscreen_ndc_uv_y_sign`, the sign a map's uv-space depth
slope takes in y). `limits.slang` holds the limits both renderers and Rust share
(`CASCADE_COUNT`, `MAX_PCF_RADIUS`, the light limits) as `static const int` lines only, because the C++ engine includes it and
`kataglyphis_render_core::shader_limits` reads it at compile time; `alpha_mode.slang` holds the glTF alpha modes
the same way. The light limits are `LIGHT_TILE_SIZE`, `MAX_LIGHTS_PER_TILE` and `MAX_PUNCTUAL_LIGHTS`. `gltf_material.slang` holds the material rules both renderers sample with: `transform_uv`, the
normal-texel decode with its BC5 z rebuild, `apply_normal_map`, the mirror sign and cofactor normal transform, the
metallic and roughness clamps, `alpha_masked_out` and `material_occlusion` (`lerp(1, texel, strength)`, which
scales the ambient term only). BeschleunigerBallett's shaders import the same files.
`scripts/check-shared-shader-copies.py`, run by `pre-push-checks.sh`, fails a file outside the owner
that declares one of these names, writes one of their literals (3.14159, 0.045, 65000, an ACES
coefficient, a ray bound), compares a depth with a literal 0 or 1 or has a NaN check (`isnan`, the exponent mask, `x == x`), or defines one of their functions; a `fullscreen` importer
also may not convert between uv and NDC by hand. `render::tonemap`'s `aces_tonemap` and
`aces_tonemap_inverse` are the CPU twins, whose unit test reads the coefficients from `aces.slang`.

`shaders/common/bvh_walk.slang` walks the two-level hierarchy `kataglyphis_assets::bvh` builds. Its `IBvhScene` says where
nodes and corners lie. It also says whether a triangle's alpha lets the ray through. The tracer here and the C++ engine's
compute fallback both use it. So the visiting order, the triangle test and the rule for ties exist once.

The triangle test is watertight (Woop, Benthin and Wald, 2013). It moves the corners to where the ray runs along z through
the origin, then asks on which side of each edge the ray passes. A corner gets the same bits in every triangle that has
it. `edge_side` always starts from the lower of an edge's two ends, so two neighbours do the same arithmetic and get
opposite signs. That holds whether or not a compiler fuses `a * b - c * d`, as long as it treats the inlined copies alike.
A ray right on an edge counts to one side, as if it stood a hair beside it. So a closed surface is met once: never by
none of its triangles, and not by two, which glass would show as a line.

Other tests measured on llvmpipe, with 200000 rays at the seams of a fine sheet:

| Test | Through the seam | Both triangles | Furthest hit past the outline |
| --- | --- | --- | --- |
| Möller-Trumbore, before | 23050 | 70313 | 6.7e-7 |
| with a tolerance of 1e-5 | 244 | 174586 | 8.2e-7 |
| with one scaled by the triangle | 0 | 200000 | 1.2e-5 |
| Woop's, each triangle in its own order | 0 | 14302 | 3.6e-7 |
| the same, fused | 1254 | 13022 | 3.6e-7 |
| `intersect_triangle` | 0 | 0 | 3.6e-7 |
| the same, fused | 0 | 0 | 3.6e-7 |

A whole walk costs what it did: 85 to 91 ms for 300000 rays with each test. The walk works out the ray's part of the test
once a level (`level_ray`). A box's margin, `TRACE_EXIT_SCALE`, must cover the rounding of the triangle test too, or the walk skips the box of the one
triangle that catches the ray. Without a margin 24536 of 200000 rays slip through a flat sheet, whose boxes meet in the
seams. The bound is 9 half ulps, so the margin went from 6 to 16. No ray was found that needed more than 6.

`shaders/common/vertex_pose.slang` is how both renderers pose a vertex. `blend_joints` weighs its four joints'
matrices. `is_weighted` tells a vertex that no joint holds, which its primitive's own matrix moves. `posed_normal`
and `posed_tangent` bring its frame along, the handedness included. `shows_front` tells the side of a triangle, by its
normal where only some of a skin's joints mirror and no winding holds. `forward.slang` skins in its vertex stage.
BeschleunigerBallett writes the posed vertices once per frame, for raster and its acceleration structures alike.

`shaders/common/camera_ray.slang` is the camera's ray in both renderers: `camera_ray(clip_to_world, ndc)` unprojects
the near and far plane, so a traced ray starts on the near plane, where raster clips, with the far plane as
its length; `camera_ray_through_pixel` takes a pixel through `fullscreen_uv_to_ndc`. The tracer's `pixel_ray`,
the sky and the cloud march take it (the last two only its direction; the march starts at the eye), and so do
BeschleunigerBallett's ray-generation shader, path tracer and cloud compute pass, which hand it
`mul(inv_view, inv_projection)`. The copy gate also fails a near- or far-plane unprojection, inline or through a
clip-space point declared a statement before, and the eye as a ray origin, written outside it.

`shaders/common/ambient.slang` is the sky's share of a surface's light. `ambient_split_sum` combines an irradiance and a
reflection by `brdf_direct`'s compensated albedo: the diffuse lobe takes `1 - E_spec` of the irradiance, the
specular lobe `E_spec` of the reflection. `analytic_ambient` feeds it the procedural sky when no environment is
baked: `sky_model.slang`'s `hemisphere_irradiance`, and the reflected gradient blurred towards that irradiance by
roughness squared. It takes no sun disk: `brdf_direct`'s GGX lobe carries the sun, so a disk here counted it twice
and kept a glossy surface's glint inside the sun's shadow (`forward_ambient.rs`'
`the_analytic_ambient_adds_the_sky_and_no_sun`). `sky_ambient<M : IAmbientMaps>` takes one or the other on a
uniform flag: the split sum over a renderer's baked irradiance, prefiltered map and table, which it reads through
`IAmbientMaps`, else `analytic_ambient`. Its `sky_yaw` turns the maps' lookups as `sky.slang` turns the drawn photo, so
the baked light follows the sun without a new bake.

Its `ground` is what lies under a photo sky. A photo's own ground is dark whatever the Sun does. So
`render_core::photo_sun::ground_light` lights one of albedo 0.3 with the scene's Sun. The computed sky's table holds the
same ground. A surface takes the part of its lobes that looks below the horizon (`share_below_horizon`). For the diffuse
lobe that is `(1 - n.y) / 2`. For the reflection it is a fit to the prefilter's GGX lobe, within 0.01 of the integral that
`ambient.json` holds. The rule does not know what stands on the ground, so a wall in its own building's shade would take this
light too. The clouds and the fog take none.

`shaders/common/sky_visibility.slang` knows. `kataglyphis_assets::sky_visibility` traces rays from every cell of a grid
over the scene, on a thread of its own, and keeps how much sky, sunlit ground and lit surface each cell sees in every
direction. A lit surface counts by its colour, and light may be sent back up to three times. `sky_ambient`'s overload scales the two lights by it and adds what the surfaces around send back. A surface
reads the grid a little before itself, so a wall does not darken its own front. The forward, deferred and ray-traced
modes read it; the path tracer finds the same light by its bounces. Without a grid every cell sees everything.

`forward_lighting.slang`'s `ibl_ambient` and the tracer's
`traced_ambient` call `sky_ambient` over their own bindings and scale it by the ambient strength and the occlusion;
BeschleunigerBallett's forward, deferred and closest-hit shaders call it over the maps its `AmbientMaps` bakes from the
drawn skybox with `ibl.slang` (its `fs_skybox_to_cube`, `fs_find_sun` and `vs_vulkan_fullscreen` are SPIR-V for that bake), scaled by
the Sun's ambient, after the sun's shadow. Both path tracers get the sky and the ground through their bounces' misses.
The copy gate fails a second definition of these functions.

`shaders/sky/sky.slang` is the sky both renderers draw into their HDR target, tonemapped with
the scene. The C++ renderer compiles `vs_vulkan_main` and `fs_main` to SPIR-V and fills
`SkyUniforms` itself; its vertex entry takes `SV_VulkanVertexID`, because `SV_VertexID`
subtracts the base vertex through draw parameters a Raspberry Pi 5's v3dv lacks. The
combined `sky.wgsl` carries that entry too; the Rust renderer draws `vs_main`. The
manifest builds both C++ entries to SPIR-V here as well, so a change that breaks that
target fails before the pin moves.

`shaders/common/exposure.slang` is exposure in both renderers: the histogram's 64 bins over log2 luminance -10 to 4
(`HISTOGRAM_BINS`, `MIN_LOG_LUMINANCE`, `MAX_LOG_LUMINANCE`, `BLACK_THRESHOLD`, `EXPOSURE_KEY`), `exposure_luminance`
(Rec. 709), `histogram_bin` and its inverse `bin_luminance`, `exposure_target_ev` (the EV that puts a log-average on
middle grey 0.18), `adapt_exposure_ev` (exponential in the frame time, so 60 and 120 Hz settle alike; a non-finite
EV takes the target, a frame of no time holds, speed 0 snaps) and `exposure_scale` (`exp2`). `render::auto_exposure`
is its CPU twin, whose constants `crates/webgpu_renderer/tests/histogram_constants.rs` pins against the module. `shaders/histogram/histogram.slang`
runs it over the HDR target into the two-float `[adapted EV, target EV]` buffer that `tonemap.slang` and
`bloom.slang` read; its three kernels are the C++ renderer's auto exposure too, through their SPIR-V rows, and the
C++ post pass reads the same buffer.

`shaders/common/bloom_filter.slang` is bloom's arithmetic in both renderers: `bloom_bright`, the exposed radiance less
`BLOOM_THRESHOLD` (1) per channel through `hdr_safe`, and `bloom_tap_weight`, the separable 9-tap Gaussian's weight
at an offset (`BLOOM_TAP_RADIUS` 4, nothing past it; the nine sum to one within 6e-7, so the blur keeps the energy).
`shaders/bloom/bloom.slang`'s bright pass and blurs use them, and the C++ renderer compiles its three fragment entries to
SPIR-V behind its own vertex entry.

`shaders/common/tonemappers.slang` is the display transform both post passes pick by a uniform (`TONEMAPPER_*`, the editors'
order): `apply_tonemapper` over `aces_tonemap`, `pbr_neutral_tonemap` (Khronos PBR Neutral: below 0.76 a colour shows as
it is, less a 0.04 toe offset) and `agx_tonemap` (Sobotka's AgX with its default look, Wrensch's sixth-order sigmoid
fit, a 2.2 decode to linear), any other value drawing ACES. `encode_display` is the sRGB encode with an 8x8 Bayer dither
after it (`dither_offset`: centred, under half a code, every aligned tile summing to zero); a dithered encode then
rounds to a whole code (`floor(255 x + 1/2) / 255`), so a target that truncates through fp16 cannot write it one code
low. `srgb_to_linear` undoes the encode for a target whose format encodes again. The photo skybox stays
`aces_tonemap_inverse`'s radiance under every pick: the scene, its IBL bake and the traced misses never depend on the
display transform. `tonemap.slang` reads the pick and the dither from `TonemapUniforms.display`, the C++ post pass from
its push constants; `render::tonemap::Tonemapper` is the Rust pick, whose unit test reads the indices from the module.

`shaders/common/color_lut.slang` lays a colour table over the tonemapped picture. `kataglyphis_assets::color_lut` reads it
from a `.cube` file: a 3D table of 2 to 128 colours a side over 0 to 1, for display-encoded colours. `graded` encodes the
picture as sRGB, looks each colour up and mixes the result in by the strength. `lut_color` blends the four colours of the
table that lie nearest (tetrahedral), which keeps greys grey where the table does. A renderer hands it the texels through
`IColorLut` and fetches them unfiltered. Both post passes call `graded` between the tonemapper and the dither.

`shaders/common/hdr_display.slang` is what an HDR surface needs. `hdr_highlights` keeps the tonemapped picture up to
`HDR_KNEE` (0.5, linear) and lets its highlights run up to the display's peak, where SDR ends at white. It works on the
display's colours, so every tonemapper and every colour table keeps its look. `hdr_surface` lays the editor over the
picture in sRGB codes, as on an SDR surface, and turns the result into what the surface takes. `shaders/hdr_present`
runs it as the last pass: linear scRGB natively, encoded extended sRGB in a browser. The scene goes into a 16-bit
picture first, the editor into one of its own. An SDR surface runs none of this. The sizes of paper white and the peak
are `render_core::hdr_display`'s.

`shaders/fxaa/fxaa.slang`'s `fs_main` is the C++ renderer's FXAA too, behind its own
`SV_VulkanVertexID` fullscreen vertex, with the same three bindings and
`FxaaUniforms`; a change to either reaches its `FxaaStage` with the pin. Its manifest
row builds `fs_main` to SPIR-V too.

`shaders/common/temporal.slang` is both renderers' temporal anti-aliasing, which `shaders/taa/taa.slang` runs after the
clouds and before the exposure, bloom and the tonemap. `kataglyphis_render_core::temporal` decides for both where in its
pixels a frame samples (a Halton sequence moved into the projection), the matrix from this frame's clip space to the
last's, and the most frames a mean may span: 10 while the camera moves, 16 while only the scene does, 64 while nothing
does. `temporal_resolve` then finds a pixel in the last mean by the nearest depth of its 3x3 neighbours, as an edge moves
with what is in front, and reads it with a cubic a little sharper than Catmull-Rom's (`TEMPORAL_TENSION`), since every
read between texels blurs a panned picture a little more. It loads the cubic's twelve texels and tone-maps each: a
filtering sampler would blend radiance, and under a slow pan a bright sky would eat more than half a pixel into what
stands before it. It clips what it finds towards the neighbours' mean, 1.25 of their standard deviations in YCoCg. A clip
that moves the colour by over a tenth of the display's range (`TEMPORAL_REFUSED`) says that another surface was there, so
that pixel's count, the picture's alpha, starts anew: ten frames later a trail is about a third of what the same mean
leaves without it. Sixteen frames after the last change it reads the last mean texel by texel and clips nothing, so an
edge reaches each side's exact share. Until then it clips on: beside an edge that has just come to lie there one frame
alone lets nine tenths of a wrong history through.

Below a render scale of 1 the mean has the output's size, and the scene stays small. The jitter lays the scene's samples
on every output pixel in turn. `temporal_reading` weighs the nine around a pixel by a Gaussian of their distance
(`TEMPORAL_FALLOFF`). The sum of these weights is what the pixel's count grows by. A sample that falls beside a pixel
therefore hardly moves it. The forward path has four MSAA samples a pixel. Where an edge runs between them, their mean
would spread it over a scene pixel, so `fs_samples` and `fs_clouds_samples` read each at its own place. Samples that
agree are one surface, shaded once in the pixel's middle, and are read there, or its texture would blur. Only these
frames store the MSAA colour (`FrameConfig::keeps_samples`). The materials are sampled with `mip_bias`, or the mean
would hold a smaller picture's texture levels. Exposure, bloom and the tonemap then work on the output's pixels.

Frames are averaged in `c / (1 + luma(c))` at the exposure the display last had, or one sample of the sun would outweigh
its pixel. `temporal_stored` rounds to a half before the target does, which cuts the last bits off on llvmpipe and would
darken a long mean. `fs_clouds` composites the clouds first; bloom and the tonemap leave them alone then.

A depth says where the camera's motion put a surface, but nothing of a surface that moved by itself. For those
`shaders/motion/motion.slang` draws the *motion picture* first: how far each instance, joint-driven or morphed mesh moved
over the picture since the last resolved frame. Only what moved is drawn, so a still scene pays nothing. A fragment whose
depth is not the frame's own is dropped (`temporal_drawn`): it is hidden, or its alpha cut it out. The resolve takes the
motion of the nearest moved surface of the 3x3 neighbours, unless a surface clearly in front of it carries the pixel
(`TEMPORAL_RIM`), and the camera's motion everywhere else. Glass has no motion of its own, and neither has a shadow.

On the forward path each frame is multisampled already, which spreads an edge over about 1.75 pixels instead of one.
`crates/webgpu_renderer/tests/temporal.rs` holds still, panned, sliding and moved edges to their exact coverage. The pass is not
called `temporal.slang`: a file with an imported module's name imports itself.

`shaders/common/volumetric_clouds.slang` is the volumetric clouds' mathematics for both
renderers: the noise texels, the unpack of the C++ `SceneUBO` cloud block, the
box, the density and the march. Its functions take an `ICloudNoise`, which
Slang specializes per caller, so each renderer binds the noise volume its own
way: `shaders/clouds/cloud_march.slang` a texture and a sampler, the C++ `clouds_main` a
combined `Sampler3D`. `march_clouds` takes the sky's ambient as a `CloudAmbient`,
which each host fills from the sky it draws. The block's `cloudLightMarch.yzw`
is the wind's offset of the noise, its velocity times the app's clock wrapped to
the noise's period, which both hosts pack (`CloudSettings::wind_offset`, the C++
`cloudWindOffset`).
`shaders/tests/volumetric_clouds_test.slang` compiles the C++ way to SPIR-V, so a change
that breaks that target fails here before it reaches the pin. WebGPU writes
`rgba16float` only through a write-only storage texture, which Slang emits from
`[format("rgba16f")] WTexture3D`; an `RWTexture3D` would emit `read_write`.

`shaders/common/cloud_shadow.slang` is both renderers' cloud shadow on the sun. A 512x512 r32float map holds the box's
optical depth along the sun. `cloud_shadow_space` fits its orthographic frame to the box. `cloud_shadow_bake` fills
one texel with `light_optical_depth`, at most `CLOUD_SHADOW_MAX_STEPS` steps. `cloud_sun_transmittance` blends four
texels by hand, since core WebGPU filters no r32float. Off the shadow it returns 1 exactly. Inside the box only the
chord ahead of the point counts. A non-finite texel lights. The path tracers call it through
`ITracedScene::sun_transmittance`, in `sun_light_sample`. Raster multiplies the cascades' visibility by it.
The same map dims the sky's light. `cloud_sky_transmittance` rescales the map's depth at a ray's middle to that ray's
chord. It takes the two-stream loss for diffuse light, `1 / (1 + 0.375 tau)`. `ITracedScene::bounce_sky` applies it to a
bounce that misses. The raster and ray-traced ambient takes `cloud_ambient_transmittance`. That is the box's share of the
sky in closed form (`cloud_corner_share`) times the loss along nine rays to the box. The surface's own cosine weights each
ray. It sums the box faces the point sees, which cover the box once: one face below a cloud layer, three at most. Inside
the box it sums all six from within. Under an even sky the result is within 0.05 of the exact sum outside the box and 0.08 inside. The drawn sky is brighter
at the horizon, which only the path tracer weighs. So it keeps about 0.05 more light right under a small box.

`shaders/common/shadow_pcf.slang` is the directional shadows' PCF kernel for both
renderers. `pcf_visibility` compares each tap at the receiver plane's depth
beneath it, which `receiver_plane_depth_slope` derives from the shading normal
and the affine light-space matrix (its cofactor rows), not from screen-space
derivatives, so the deferred pass can call it after non-uniform control flow.
The slope stops growing past `PCF_MIN_RECEIVER_COS` (84 degrees to the light
axis). Taps go through an `IShadowTaps`, so `shaders/forward/forward_lighting.slang`
binds a texture and a comparison sampler and the C++ `cascaded_shadow.slang` a
combined `Sampler2DArrayShadow`. Each `lit` counts an out-of-map tap as lit in
the statement that samples, where the C++ suite's
`BuildIntegrity.EveryPcfKernelBoundsChecksItsTaps` looks for the check;
`shaders/tests/shadow_pcf_test.slang` is the SPIR-V guard. It filters for a sun without a size.

`shaders/common/soft_shadow.slang` filters for a sun with one. `soft_visibility` reads the map 24 times (`IShadowTaps::depth`)
over the cone the sun's disk opens to the light's near plane, and averages how far the blockers stand before the receiver.
A tap's radii run in even steps of their logarithm, so a near wall's narrow cone is searched as closely as a far roof's
wide one, and a blocker outside its own cone hardly counts. Without a blocker the point is lit, at the price of the 5x5
square filter. Otherwise 32 comparison taps fill a disk as wide as the penumbra, or as the PCF radius where that is wider
(`pcf_disk_radius`, the disk that blurs an edge as much as the square). Each tap's reference moves towards the light by
80 % of its own cone's depth, so the wall a receiver touches does not darken it from the side. That holds in the open. A
map shows only what lies on top, so under a roof's edge a table seems to end where the roof begins. There the move shrinks
with the share of the eight nearest taps that find a blocker, down to none where all do. The pattern is the same
at every pixel, as noise would need a temporal filter, and lies along the light's rows (`light_rows`), so both renderers
sample the same ground. `cascade_cone_reach` turns the sun's size into map units per unit of depth.

`shaders/common/sun_disk.slang` is the same sun for the shadow rays. `sun_disk_direction` points at a place on its disk.
The path tracer draws the place (`drawn_sun_direction`). The ray tracers send four rays near the rim and one inside, for
what looks smaller than the sun, and eleven more where those disagree (`sun_ray_point`, `sun_rays_agree`).

`shaders/common/specular_aa.slang` keeps a highlight from sparkling where it is narrower than a pixel's spread of normals.
Both raster paths raise the roughness by what the shading normal turns from pixel to pixel (`roughness_over_pixel`). The
traced modes need none, as their samples spread over the pixel.

`shaders/common/debug_view.slang` is what a debug view shows of a surface (`debug_view_color`), for both renderers.
`kataglyphis_render_core::debug_view::DebugView` has the values of its `DEBUG_VIEW_*`. A colour shows as light. Any other
value shows as its code: a roughness of 0.5 is 128 on the screen (`debug_code` undoes the display's encode).
`forward_lighting.slang` calls it for `fs_main` and `fs_deferred_lighting`, both with what the G-buffer holds of the
surface, so the two paths agree. The frame then has no pass that belongs to light, and `tonemap.slang` only encodes
(`DISPLAY_PLAIN`). `vs_wire` and `fs_wire` draw the wireframe from `kataglyphis_assets::wireframe::edge_indices`. A line lies
up to half a pixel beside its face, whose depth would hide it at a slant. WebGPU takes no depth bias for lines, so the
faces take one: a wireframe draws them one pixel's depth further back (`FACES_BACK`).
`crates/webgpu_renderer/tests/debug_view.rs` holds every view to stated codes.

`shaders/debug_lines/debug_lines.slang` draws the debug lines in both renderers. `kataglyphis_render_core::debug_lines`
collects them on the CPU and hands over their ends in clip space, so the shader binds nothing. Each renderer draws the
buffer twice, last in the scene's pass: whole where the line lies before the depth buffer, a fifth where it lies behind.
A traced frame draws them after `trace_resolve.slang` has copied the mean and its first hits' depth into the scene's
targets, so no line enters the mean. The C++ engine keeps that depth in a storage image, so its `fs_traced` compares by
itself.

`shaders/outline/outline.slang` draws the line round the picked part. `ForwardRenderer::encode_outline` first draws the
part alone, white, into a mask of the picture's size with four samples and no depth, by `forward.slang`'s `vs_shadow` and
`fs_silhouette`, so skins, morphs and cut-outs are in it. The shader then takes the greatest coverage within reach of each
pixel outside. Across a straight edge the line's shares add up to its width. Only the app calls it, over the finished
picture, so no other output has it. The unit tests in `render/forward/outline` hold its width at two distances.

`shaders/common/contact_shadow.slang` finds the shadows the maps' texels are too coarse for, where things touch. From each
surface `ssao.slang` walks `ShadowSettings::contact` scene units towards the sun over the depth (`contact_visibility`). A
sample behind the visible surface hides the sun, unless it lies so far behind that light passes. The blur and the upsample
are SSAO's, in the same target. The blur skips surfaces that face away from the sun: a wall's unshadowed back would light
the floor at its foot. The lit passes take the darker of the maps' shadow and this one. The traced modes need
none. 0, the default, turns it off.
`crates/webgpu_renderer/tests/sun_size.rs` holds every mode's penumbra to the closed form for a straight edge, and the
shadow rays to a leaf smaller than the sun.

`shaders/common/thin_lens.slang` gives the path tracer depth of field. `thin_lens_ray` starts a camera ray on a disk
in the near plane. It aims at the pinhole ray's point on the focus plane. Only what lies there stays sharp.

`shaders/common/blend_chance.slang` decides which BLEND surfaces a ray meets. Each ray carries a choice (`blends`). A
shadow ray meets every one. A pixel's depth takes those that cover more than half. A path's own ray meets each with the
chance of its alpha. That chance is a hash of the ray's choice and the triangle. So a hardware traversal and `bvh_walk`
agree, in whatever order they find the triangles. A scene without glass draws the numbers it drew before. The sky's light
passes glass by the same chance, or the two halves of its estimate would not add up. The ray tracer has one ray a pixel.
It goes on behind each surface and lays up to `BLEND_LAYERS` over each other.

`shaders/common/ray_cone.slang` tells a ray which mip level to read, as raster's derivatives tell a pixel. A `RayCone` has
a width where its ray starts and grows by `spread` a metre. `camera_cone` takes both from the neighbour pixel's ray.
`cone_footprint` lays the cone on the hit triangle as an ellipse. `cone_taps` works out what a 16x anisotropic sampler reads
over it: the level of its short axis, and up to 16 points along the long one. The shader reads them itself, because a
sampler's answer to given gradients depends on the driver. llvmpipe takes them from the pixels beside instead. The ray tracer's
cone is a pixel wide, or less where temporal anti-aliasing fills a larger picture. The path tracer's is a quarter of a
pixel (`PATH_PIXEL_SHARE`), since its samples blur the pixel themselves. `bounced_cone` widens it by an eighth of the disk
that the bounce's density stands for (`PATH_LOBE_SHARE`): a mirror's reflection stays sharp, a rough wall reads small
levels. An alpha test reads the finest level, as in raster.

`shaders/common/box_cull.slang` decides whether a world box can show. `box_outside_plane` is the frustum's test, which
`draw_cull.slang` runs too. The `hi_z_*` functions are occlusion culling over a pyramid of depths. Level 0 has half the depth
buffer's side, and each texel holds the farthest depth of its sources. The last texel of an odd side takes the one left
over, so no pixel is lost (`hi_z_last_source`, `hi_z_texel`). `hi_z_footprint` finds the pixels a box covers and its nearest
corner's depth. `hi_z_level` picks the level where four texels hold them all. `hi_z_hides` answers yes only where every
one of the four is nearer than the box. A box that reaches behind the camera is never hidden. The C++ engine binds them;
the passes are its own.

`shaders/common/light_tiles.slang` is the lookup of the tile-light grid. `tile_lights` picks a fragment's tile, clamped to
the grid's edge, and returns its list. It returns every light when the grid has no tiles or the tile overflows.
`tile_light_index` walks the list. Each renderer reads its own buffers through an `ITileLightGrid`.
`kataglyphis_render_core::tile_grid` bins the lights on the CPU.

`shaders/common/cascade_visibility.slang` is the sun's cascades over it for both renderers: `select_cascade` by the view
depth, `cascade_hit` (the map uv through `fullscreen_ndc_to_uv`, so each target reads the rows its shadow pass
rasterised), `find_cascade` (the selected cascade, else the first coarser one whose box holds the point, each
renderer's light matrices behind an `ICascadeSpaces`; none counts as lit), `cascade_bias` and `cascade_visibility`, which
picks the square filter or the disk by the sun's size. Without `ShadowSettings::soft_edges` that size is 0. Both lit
passes call `cascaded_visibility` over an `ICascadeMap`. Across the last `CASCADE_FADE_PERCENT` of a slice `cascade_fade`
blends into the next cascade. `render_core::cascades` widens that cascade's box to hold the band. `shaders/common/punctual_shadow.slang`'s `punctual_shadow_visibility` is both renderers'
five-tap cube shadow behind an `IPunctualShadowTaps`: this renderer's 2D face array through
`punctual_shadow_face_coord`, the C++ engine's cube array. `shaders/common/surface_lighting.slang` holds the
`SurfacePoint`, `surface_reflectance`, how its terms combine (the sun shadowed by strength, then punctual, ambient and
emissive) and `screen_space_occlusion`, SSAO's factor on the ambient and IBL term alone (`lerp(1, texel, strength)`,
1 for a BLEND surface, whose texel lies behind it), which both renderers' forward and deferred lighting multiply
into their ambient only, and `shaders/common/gbuffer.slang` both deferred paths' G-buffer: rgba16f normal and metallic, whose sign -1
marks unlit; rgba8 sRGB albedo and occlusion; rgba16f roughness and emissive; rgba8 the
dielectric's reflectance by its square root. `shaders/common/cloud_upsample.slang` is
both cloud upsamples, behind an `ICloudUpsampleTexels`.

`shaders/common/gtao.slang` is both renderers' SSAO, ground-truth ambient occlusion after Jimenez et al. (2016), which
`ssao.slang` runs at half size from the depth alone. `gtao_slice` cuts the surface with a plane through the view vector,
`gtao_rise` gives how high a sample stands over the surface and how much its distance lets it count, `gtao_horizon` the
horizon the highest one on a side makes and `gtao_visible` the cosine-weighted light over it. Heights count from the
surface, not from the view vector, so a flat one never hides itself and no bias is needed. `gtao_step` takes the next
sample outwards and adds the light it hides under a newly raised horizon, times its share. The paper lowers the horizon
with the distance instead, which leaves a corner about 0.08 too bright against cast rays, 0.01 this way. The image shows
only the front of what stands between a point and the eye. One or two samples there may be a wire. Three in a row
(`GtaoWalk.fronts`) are a body, which goes on behind its front, so they hide the light up to their own line of sight:
the floor under a car or a table. That light counts by how low the body hangs, as its underside is nearer than its
front; by the front's distance the floor would grow light again deep under a car. The body is taken to reach three radii
back, which also casts a faint halo on open floor that close behind it. Where a walk ends on a body, two samples still
tell it and the last alone half of one (`gtao_end`). The mean of two neighbouring samples' shares stands for the surface
between them, capped at twice the farther one's, so a wire far before a surface casts none. One slice of eight samples a
side is enough, as the blur averages sixteen turned ones and `gtao_side` places them. A floor the eye looks along is a
strip of a few pixels at the foot of its wall, which even steps leap over. So where a sample raises the horizon but
counts far less than the last one (`gtao_jumps`), the next ones halve the gap between the two before the walk goes on.
Five degrees over a floor that takes the wall's error from 0.095 to 0.036 (rms) without another depth read. The rest
keeps to a surface. `gtao_slope` rebuilds the normal from the side of a texel that shares its plane, and
`gtao_same_surface` weighs a texel by its nearness (1 / distance to a factor, linear over a plane's image) against what
the plane predicts there. The blur weighs by it, and so does `gtao_upsample`, through which each lit pass reads its
half-size texels (`IGtaoTexels`): no corner's darkness crosses a silhouette before it. A wire one or two pixels wide has
no neighbour in its plane, and one that passes between the half-size texels has none at all. The first is taken to face
the eye, since the slope to the wall behind would tilt it until it hid most of its sky, and the second keeps its light.
`crates/webgpu_renderer/tests/ambient_occlusion.rs` holds it to cast rays.

For bent normals the same walk also says where the light it finds hidden would have come from. `gtao_visible_way` is
`gtao_visible` with each part of the light times its direction. `GtaoWalk.way` adds it up as `hidden` adds the light.
`fs_ssao_bent` and `fs_blur_bent` write it to a second half-size target in view space. `ambient.slang`'s `bent_normal` takes
it off the whole sky's mean direction. The diffuse light is then looked up about what is left, on both raster paths, and
SSAO's factor scales it as before. The mirrored light keeps the plain factor. Two cones, about the open and the hidden way,
followed cast rays far better there. But they strayed further from the path tracer on polished steel, because what stands
before a mirror is not black. Without bent normals the second target is not allocated, nor while rays find the
occlusion: their share says how much is hidden and not where.

`shaders/common/screen_reflection.slang` lets a surface mirror the picture itself, on the deferred path
(`ForwardRenderer::reflections`, off by default). `reflection_levels.slang` first halves the depths level by level and
keeps the nearest of each four. `box_cull.slang`'s pyramid keeps the farthest instead. A box is hidden behind the farthest
depth, but a ray may pass only before the nearest. `ssr_ray` projects the mirrored ray, a straight line in pixels and in
depth. `ssr_march` walks it in 96 steps at most, over the largest texels it passes before. It ends at the pixel whose
surface it meets. The depth holds only the front of a thing, so each is taken to be 3 % of its distance thick. A ray
behind more than that goes on. `ssr_rise` keeps a mirror from meeting itself.

What the ray meets is looked up in this frame's lit picture. The sky, the blended geometry and the layered materials are
not in it yet. Its levels blur as the lobe widens with the distance (`ssr_level`). `fs_reflections` takes the sky's
reflection out of the pixel, as `mirrored_sky` puts it in. It adds the picture's by the same factors, so no light counts
twice. The hit's share does both. It falls to nothing over the last tenth of the picture before an edge, and over the last
quarter of the roughness limit. It also falls where the met side turns away from the mirror. Where the share is 0 the
pixel stays the sky's. A surface under layers mirrors the sky alone. So does everything on the forward path, whose prepass
keeps no normals and no materials.

`shaders/common/path_integrator.slang` is both path tracers: `trace_path<S : ITracedScene>` walks a path
over the renderer's scene (its closest hit, its shadow rays, its drawn sky and bounce sky, its sun,
punctual lights and furnace), with `next_event`, `sun_sample` and `punctual_sample` shared with the
ray tracers. An `ITracedScene` is an `ISkyTable` too. `sky_light_sample` draws a direction from it, and `path_miss`
weighs what a bounce finds in the sky by what the table could have drawn. A renderer without a table returns 0 from
`sky_table_edge`. Its paths then draw the numbers and find the light they did before there was one. It is an `IEmitters` as well:
`emitter_light_sample` draws a point of a glowing triangle, and `emission_share` weighs what a bounce finds on one. A
renderer without a table returns 0 from `emitter_instances`. A `PathDepth` probe takes the loop's first pass, so the clouds' depth ray needs no
traversal of its own. `shaders/common/drawn_sky.slang` is the sky the sky pass draws, per direction, which
both path tracers' camera misses read.

`shaders/common/sky_table.slang` draws a direction by the sky's light. An `ISkyTable` hands out the cells of an alias
table over a cube map: the chance to keep a draw, the cell that gets it otherwise, and how often each of the two is
drawn. `draw_sky` picks a cell with two numbers and a place in it with two more, and returns the density per steradian
there. `sky_table_pdf` gives that density for a direction that came from elsewhere. Both turn with the sky
(`sky_table_yaw`). `cube_direction` and `cube_place` are a cube map's two mappings, which `ibl.slang`'s bake shares.
`kataglyphis_assets::sky_table` builds the cells from what outshines three times the sky's mean, so an even sky has none.
`alias_table` under it is Vose's method: a NaN, infinite or negative weight counts as zero, and without a weight the
table is empty.

`shaders/common/emitters.slang` draws a point of a glowing triangle. An `IEmitters` hands out two kinds of cells, one an
instance and one a triangle, and a triangle's corners in the world. `draw_emitter` returns the point, its normal and its
density per area, and `emitter_pdf` turns that into one per steradian as a surface sees it. `emitter_density` finds the
density for a triangle that a ray met: it halves the mesh's cells, which stand in the triangles' order.
`kataglyphis_assets::emitter_table` builds both kinds on `alias_table`, by the light that `kataglyphis_assets::glowing`
estimates for both renderers.

`shaders/common/denoise.slang` filters a path tracer's young mean (SVGF, Schied et al. 2017). It works on the light alone:
`denoise_albedo` divides out what the surface makes of it, so no texture blurs. `denoise_begun` measures how much a
pixel's mean still varies and joins it with what the last view held of the same surface, found by position and normal.
`denoise_filtered` then averages 25 pixels in each of five passes, every pass reaching twice as far. A pixel counts as
far as it lies on the same plane, faces the same way and differs by no more than the noise.

An edge inside a pixel is its own, though, and no neighbour's. `denoise_settled`, the last pass, therefore draws a pixel
back to its own mean in two cases. In the first, other surfaces share the pixel: the path tracer counts the samples that
met the surface in its middle (`DenoiseSurface::whole`). In the second, the 3 by 3 pixels around it lie further off the
filtered light than their noise explains, as at a shadow's edge. So edges stay smooth and the filter fades with more samples.

The last view's share is gone after 512 samples (`DENOISE_FORGOTTEN`). `kataglyphis_render_core::denoise` decides for both
renderers which view's light may go on: only a moved camera's. Such a view also goes on with the random numbers
(`DenoiseView::stream`). The same ones in each view would bring the same noise, which no mean over views lowers.

`shaders/common/traced_occlusion.slang` finds the sun's shadow and the ambient occlusion of a raster frame by rays. A renderer
gives it the G-buffer's depth (`IGtaoDepth`) and its scene (`IOcclusionScene`): whether a ray is blocked, and how far off
the nearest surface is. `occlusion_found` casts from a pixel, and a sky ray hides light by the distance as SSAO does.
`shaders/tracer/occlusion_rays.slang` is this renderer's kernel for it, over the tracer's BVH. The C++ engine's asks the
hardware. Both meet every BLEND surface, as shadows do in every mode. `shaders/tracer/occlusion_passes.slang` then joins and
filters the shares with `denoise.slang`. `fs_deferred_lighting` reads them (`tracedShares`) in place of the maps and SSAO.
A blended surface keeps the maps. The rays start from the depth behind it.

`shaders/common/sky_view.slang` is the computed sky, a clear day's after Hillaire (2020). `kataglyphis_render_core`'s
`atmosphere` bakes it on the CPU for both renderers: how much light the air lets through and scatters again and again,
then one table of 64 by 96 texels as an eye half a kilometre up sees that sky. A first bake takes about 55 ms, a moved
sun 3 and a changed haze 45, and a turned one nothing, as `sky_view_place` counts the columns by azimuth from the sun.
Its rows crowd at the horizon, which lies between two of them, so no texel mixes the ground with the sky. The sky pass,
the path tracers' camera misses and `ibl.slang`'s `fs_sky_view_to_cube`, which bakes the maps that light the scene, all
read it through `sky_view_radiance` over an `ISkyViewTexels`. `sky_view_sun` adds the disk, as wide as the Sun's size and
as bright as ten times its light, to what a camera sees alone: the directional Sun brings its light. That Sun is the one
above the air, whose dimmed and reddened light `Atmosphere::sunlight` returns, none once it has set. The maps are baked
once with the sun towards +X, and lookups turn as the photo's do (`photo_sky.slang`).

`shaders/common/fog.slang` is both renderers' height fog, which lies over the scene's bottom and thins with height by e.
`kataglyphis_render_core::fog` packs the settings, the scene's box, the view, the sky's light and the Sun into
`FogParams`, the last member of every pass's uniforms. Two functions are all a pass calls. `seen_at` is for surfaces:
the forward and deferred lighting, unlit surfaces, glass and the ray tracer. `fogged` is for the sky. The air along a
ray has a closed form (`fog_optical_depth`), so nothing marches there. What it hides it replaces with the sky's light
and the Sun's, scattered once (`fog_glow`). Only how much of the way the Sun reaches needs shadows: `fog_column` walks
one column of a volume of 160 by 96 by 64 texels away from the eye and stores the mean of that share, weighed by the
light each slice sends to the eye. Its slices grow with the distance (`fog_slice_depth`), and four samples a slice at
different places in the texel hide their steps. `shaders/forward/fog_volume.slang` fills the volume from the cascades
and the clouds' shadow when either is there. It shares the frame's uniforms and shadows with the lit passes through
`frame_sun.slang`. Past the volume's reach the Sun counts as reaching all of the fog. The path tracers have no volume:
`path_fog` draws one point on the way from the eye (`fog_drawn_distance`) and asks one shadow ray there.
`crates/webgpu_renderer/tests/fog.rs` holds every mode to the closed form and the volume's shafts to the path tracer's.

`seen_at` first draws the far air of the computed sky, then the fog. A scene's units say nothing of its real size, so
`AtmosphereSettings::distance` says how many kilometres its size stands for; 0 leaves this air out. The air is that at
the sky's eye, half a kilometre up, and alike all the way. So `through_far_air` is one exponential a channel. What it
hides turns into `far_air_light`: the Sun's light off the molecules and the haze, and the glow of light scattered more
than once. An endless way looks much like the horizon behind it. The sky and the clouds do not pass through it, no
shadow falls into it, and it does not thin with height. `computed_sky.rs` holds every mode to the closed form.

`shaders/common/sun_mask.slang` leaves a sky's sun out of both renderers' IBL bake, so the directional Sun alone lights
with it (BeschleunigerBallett's owner, 2026-11-25). `ibl.slang` draws the environment cube twice: `fs_find_sun`
reads the first one's mips into a 2x1 target, the sun's direction and the ring around it, and the second
`fs_equirect_to_cube` or `fs_skybox_to_cube` (`source_resolution.y` 1) brings every channel of a tap within 10
degrees of that direction down to the ring's. From 10 to 12 degrees `sun_masked` fades that cap out (a smoothstep
in the cosine), so a photo's glow that outshines the ring climbs back to its own radiance instead of drawing a
circle on a mirror. `find_sun` takes the brightest cell of a 10-degree grid on the 8-texel mip, where a sunlit
cloud stays below the sun's glow, centres it twice on what outshines half of it on the 32-texel mip, and averages
16 taps at 12 degrees; a disk that does not outshine that ring three times is no sun
(BeschleunigerBallett's photo sky's does 12 times, the gradient's horizon 1.3). Brightness is a texel's dimmest
channel: a sun outshines its sky in all three, and below that photo's white disk a glow saturates green and blue,
whose luminance pulled the search 7 degrees off the disk. It searches the sky, not the Sun's direction: that
photo's sun sits 11 degrees from the default Sun, and the Sun moves. A clamp would cut the two sunlit clouds below
it as well, which saturate alike. An `.hdr`'s sun, far brighter, goes the same way, and so
would any patch within 10 degrees that outshines its ring three times, a window in an interior panorama say. The
drawn sky keeps its sun: the sky pass, the path tracers' camera misses and the clouds' ambient never read the bake.

`shaders/common/path_estimator.slang` is both path tracers' estimator, ported from the
C++ `path_tracing.slang`: the sampler (`PathRng`, an Owen-scrambled Sobol sequence whose first two dimensions are
stratified together, scrambled anew per pixel and per pair of numbers), Russian roulette,
the branchless orthonormal basis, visible-normal GGX sampling and its density,
the lobe probability and `sample_bounce`, which picks a lobe, draws the next
direction and weights it by `brdf_sampled` over the mixture's density. `bounce_towards` gives that weight and
density for a direction drawn elsewhere, and `power_heuristic` shares a sample between two ways to draw it. It names
no binding, so `shaders/tracer/traced.slang` and the C++ kernel each trace their own
rays around it.

A reflectance is four numbers: rgb head on, a at grazing angles. `KHR_materials_ior` and `KHR_materials_specular`
set a dielectric's (`scene::dielectric_reflectance`), which is 4 % and 1 without them.

### Layered materials

These modules shade what the `KHR_materials` extensions lay on a surface. `surface_lighting.slang` holds the
`SurfaceLayers` a material's row gives. `layered_brdf.slang` lights them, and `ambient.slang`'s `layered_ambient` gives
each layer its share of the sky. `layered_bounce.slang` samples them in the path tracers. A surface without layers takes
the same numbers as before from each of them. `scene::MaterialLayers` is the row, read by `kataglyphis_assets` from the
factors alone. A layer's textures are reported in the log and not drawn: they would need more texture bindings than the
material has.

Clearcoat (`KHR_materials_clearcoat`) is a second GGX lobe of a plain dielectric with its own roughness. It follows
the smooth vertex normal, because the material's normal map belongs to the surface below. `coat_albedo` is what it
reflects of a uniform sky towards the viewer. The base and its emission keep `1 - coat_albedo`, so a coated white surface
still returns the whole sky. Like the diffuse term's `1 - E_spec`, that share looks at the viewer's angle only.

Sheen (`KHR_materials_sheen`) is the fibres of a cloth: Charlie's distribution with the extension's own masking, in
`sheen.slang`. It lies between the coat and the base and follows the normal map. `sheen_energy` fits what the lobe
returns of a uniform sky, and the base keeps one minus that share of the brightest colour channel, as the extension asks.
Below a roughness of 0.07 the lobe is a rim thinner than a sample finds, so the shaders hold it there. That rim also
returns more light than fell on it at grazing angles, so the lobe is divided by its share where that passes 1. In the
ambient term the fibres take the diffuse light, and the surface's glow passes them undimmed.

Anisotropy (`KHR_materials_anisotropy`) is no layer, but it takes the same way through both raster paths and the path
tracers. `anisotropy.slang` has the base's GGX lobe with a width along the stretch and one across it. The masking takes the
remap of the width towards each direction, so at strength 0 it is `brdf.slang`'s lobe. The stretch follows the mesh's
tangent, turned by the rotation. A mesh without tangents keeps a round highlight. Two widths and two angles are too many
for a fitted energy, so `stretched_energy` takes 32 samples of the lobe at each shading point. It misses the true value by
1 % on average and 3.5 % at worst. The sky's reflection is looked up once, about the bent normal the extension proposes. So
in the ambient term a stretched highlight is a shifted one, not a band. The path tracer draws the band.

Transmission (`KHR_materials_transmission`) and volume (`KHR_materials_volume`) let light through; `transmission.slang` has
their rules. The share `transmission` of the light that a diffuse surface would scatter goes through instead, tinted by the
base colour at each crossing. A metal lets nothing through. Without a volume the surface is a thin wall: it bends nothing,
and its lobe is the mirrored one folded to the far side. With a thickness it is the skin of a body. Light bends there by the
index, and the body absorbs it by its way inside (Beer and Lambert). From inside, the angle outside decides what is mirrored,
and past the critical angle all is. A body's lobe is narrower than a wall's, by how much less a microfacet turns light it bends
than light it mirrors. At the least roughness the glass is clear: a bounce goes straight on, and no light source finds that way.
The path tracer follows all of this. A light or a lamp inside the body is drawn from its skin and loses what the body absorbs on
the way, as a bounce to it does. Radiance is not scaled by the index inside a body, which cancels out on the way back out.

Dispersion (`KHR_materials_dispersion`) gives a body an index for each colour: red `(ior - 1) * 0.025 * dispersion` less
than the file's, blue as much more. A thin wall disperses nothing. Raster reads the picture once for each colour. The ray
tracer sends each colour on alone, three rays through clear glass and 24 through frosted. It picks them at the first glass,
so a dispersing body seen through a plain one shows none. A path carries one colour from the first dispersing surface on, at
the brightness of all three. Shadow rays go straight, so a shadow has no coloured edge.

The ray tracer sends a ray on through up to eight glass or blended surfaces, and eight rays through a frosted one. The
file's alpha wins over its transmission on a BLEND material, which draws as it always did. It mirrors the sky on
glass, as it does on all else, and the scene only past total reflection inside a body. Raster draws glass after everything
opaque and the sky. It takes that picture with its depth, halves it level by level (`scene_behind.slang`), and draws the glass
over it. A pixel of glass reads the picture where its bent ray leaves the body, at the level as wide as its lobe is at the
distance of what lies there. The lobe has long tails, and a level has none. An edge behind strongly frosted
glass is 0.04 off the path tracer's in the mean of its row. The ray tracer's eight rays dither over 8 x 8 pixels instead. So raster shows only the opaque scene of the same picture behind glass: neither other glass nor
blended surfaces, nothing from beyond the picture's edge and nothing the glass's far side would mirror. Screen-space reflections come before the glass,
so it is in none and has none. Traced occlusion takes glass for solid, as it takes a blended surface. The body's far side is taken for
one more surface like the near one, at the thickness from the material. Glass leaves no depth in any mode, so the clouds, the
ambient occlusion, the culling and the temporal mean see what lies behind it. Raster casts its whole shadow,
as it does a blended surface's. A frame without glass takes no copy, and a debug view shows glass as the surface it is on.
Both renderers share the reading of the picture (`glass_view.slang`) and the ray tracer's way through a surface
(`glass_rays.slang`).

In the traced modes glass casts a coloured shadow. A shadow ray goes straight on through up to eight glass surfaces, and
`light_left` in `path_integrator.slang` keeps what each lets through: its transmission, its base colour, and what the film,
the layers and Fresnel leave. Inside a body the way absorbs. The ray does not bend, so there are no caustics: no bright spot
under a glass ball and no light that a prism turns aside. Both skins of a body take the angle outside, so the straight ray
knows no total reflection. A ninth surface, a blended one, an unlit one and a metal keep all light. Only a ray that meets
glass searches for the closest surface, once for each. All others end at the first hit, as before.

The path tracer must not find one light twice, so each light has one rule (`PASSES_*`):

- The Sun, the lamps and the fog's Sun have no surface that a bounce could meet. Their shadow ray passes clear glass, bodies
  too. It stops at frosted glass, because a bounce finds their light there, at the pane, spread by its lobe.
- The sky and the glowing triangles are found by draws and by bounces. A draw passes clear glass that does not bend: there a
  bounce goes the same straight way. The bounce keeps its density through such a pane, so the power heuristic still shares
  the light. A draw passes only as many panes as the path has bounces left for. Bent light and frosted glass stay the
  bounces' own.

The ray tracer has no bounces, so its shadow rays pass frosted glass too, and that shadow has no blur. It is a little brighter
than the path tracer's, whose lobe loses what a microfacet hides: 18 % under a wide pane of roughness 0.6. The deferred path's
traced shadows and its ambient occlusion keep the whole shadow, as raster does.

Iridescence (`KHR_materials_iridescence`) is a film as thin as light is long, on the base and below the coat. `thin_film.slang`
adds the waves its two faces mirror, for the colour of a white light (Belcour and Barla 2017). The result is a reflectance
like any other: the one head on whose Schlick curve goes through the film's value at the view's angle. So every lobe, the
sky's split sum and the light left for the base take the film without a rule of their own. Inside a glass body the angle outside
decides, as for the glass itself. Two things differ from the extension's sample code. White light stays white where the waves
do not differ, which the sample tints red. And a film of the air's index changes nothing. Against a sum over the
wavelengths, 900 films over dielectrics are 0.004 off in the median and 0.04 at worst. Over metals it is 0.01 and 0.18, the
latter near the rim.

A path-traced bounce picks one lobe by its share of the light: the coat's, the base's GGX, the cosine lobe, the
sheen's or the transmitted one, at least one in ten each. The sheen's samples spread evenly over the hemisphere, because its light sits at the
rim, where a cosine lobe has few. `layered_towards` gives the light and the density for any direction, and the density
counts all five lobes. So the sky table's directions and the bounces' share the sky off a layered surface as they do off
a plain one. A lobe never draws a half vector behind its own normal. Under a normal map the coat's normal is not the
base's, so the density leaves those out for each. The denoiser filters the light alone, so it divides the
picture by what a surface returns: `layered_albedo`, the layers' own share included.

The G-buffer has no room for layers: a pixel already takes all 32 bytes WebGPU allows. The deferred path writes a
layered surface like any other, for its depth and what screen-space passes read. The lighting pass then draws it once
more with forward's own `fs_main`, over its own depth. So both paths shade it with the same code. A layered pixel is lit
twice, and one without layers costs nothing more.

`shaders/common/brdf.slang` compensates the GGX lobe's lost multiple scattering (Turquin 2019):
the specular term is scaled by `1 + f0 (1 / E_ss - 1)`, and the diffuse term takes
`1 - E_spec(mu)` of the light, not `1 - F`, keeping `1 - metallic`. A white surface then
returns all of a uniform sky at every roughness and angle; single scattering returned 0.67
of it for a white metal at roughness 0.7. `ggx_energy(n_dot_v, roughness)` evaluates E_ss
split by Schlick's Fresnel (scale, bias) from `shaders/common/brdf_energy_fit.slang`: a 14 x 14
cubic B-spline over coordinates uniform in n.v's cube root from brdf.slang's n.v floor 1e-4
and in roughness's square root from `MIN_ROUGHNESS`. Its coefficients are a table that each
call indexes by the coordinates' cell, so a call evaluates the 16 nonzero terms of the 196:
the whole tensor product, written out, took the web demo's path tracer past what headless
Chrome on SwiftShader would run. It fits `brdf_sampled`'s own lobe and serves both remaps: the
analytic remap's extra masking shapes a punctual highlight and loses no bounce, and its own
E_ss would multiply a smooth metal's highlight by 13 at n.v 0.05 and 175 at 0.01 (the
sampled lobe's: 1.04 and 1.21). `shaders/tests/brdf_energy_bake.slang`'s `cs_bake` integrates
`ggx_single_scatter` on a 64 x 64 lattice with BeschleunigerBallett's furnace quadrature
(`GoldenMetrics.hpp`: 2048 CDF rows over the floored lobe, 128 azimuth columns);
`crates/webgpu_renderer/tests/brdf_energy.rs` fits the spline to it by least squares and fails
a stale one; `KATAGLYPHIS_UPDATE_BRDF_ENERGY=1` with that test refits it, then regenerate the
WGSL.

The fit against the quadrature at the lattice's cell centres, where a spline strays furthest
(measured 2026-11-21 with `brdf_energy.rs`): the albedo within 1.4 % from n.v 1e-4, 0.56 %
from 0.01, 0.13 % from 0.05 and 0.04 % from 0.2, the bias within 0.0098, 0.0047, 0.0012 and
0.0003; the largest misses sit below n.v 0.01, within 0.6 degrees of the horizon. A fit, not
a table, by measurement on aarch64 lavapipe: a 32 x 32 bilinear table matched the quadrature
about as well (2.0 % from n.v 1e-4, 0.21 % from 0.1), but Slang emits a `static const` array
as WGSL `var<private>` (SPIR-V: a constant stored into a function variable), which lavapipe
fills per invocation: a million invocations took 28 ms against 1.2 ms from a storage buffer,
a pipeline's first dispatch spent 6 s in the JIT, and the renderer's test binaries ran 2.3
to 2.9 times as long. The spline's cost: a million invocations evaluating it four times take
12 to 14 ms (the storage-buffer table 1.2 to 2.8, the private one 28 to 42), its module 7 to
9 ms to create (the private table 150) and its first dispatch 16 to 30 ms. Least-squares
polynomials on the same axes missed by 7 % with 55 coefficients a channel and 3.7 % with 78,
rational fits put poles in the domain, a low-rank spline needed rank 6 for 2 %, and Karis'
`env_brdf_approx`, which the analytic sky's ambient used before, misses this lobe by -26 %
to +52 %. `ibl_ambient` takes the same compensation, from the split sum's own BRDF LUT with
a baked environment and from `ggx_energy` without one.

A shading point evaluates the fit once: `brdf_smith_k`, `brdf_direct`, `brdf_sampled` and
`sample_bounce` take `energy`, `ggx_energy(dot(n, v), roughness)`, from their caller, the
value `brdf_smith_k` computed itself (`ggx_energy` clamps n.v and roughness as it floored
them), so `brdf.json` and `path_estimator.json` did not change. `shade_surface` hands it to
the sun, every punctual light and `ibl_ambient`, which branches on the environment flag, a
uniform, instead of sampling the environment and evaluating the analytic sky for every
fragment; the ray tracer evaluates it once per hit, the path tracer once per path vertex.
`crates/webgpu_renderer/tests/brdf.rs`' `the_energy_fit_runs_once_per_shading_point` counts its call sites in
`forward.wgsl` and `traced.wgsl`. On aarch64 lavapipe the light loop paid nothing extra before:
LLVM already hoisted the loop-invariant fit, so a 512 x 512 plane under 0 to 64 point lights
renders in the same GPU time (new against old within -2.3 % and +1.6 %). Pipelines compile about
2 % faster and the render-heavy test binaries ran 4 % faster (166.2 s against 173.3 s,
interleaved); the explicit hoist keeps the cost off compilers that do not move it (2026-11-22).

A mesh uploads three vertex streams (`scene::streams`). `BaseVertex` is `VsIn`, in the C++ engine's order. `PositionVertex`
is all that an opaque shadow caster reads. `SkinVertex` holds joints and weights in a storage buffer, which `skin_of` reads by
vertex index, so a skinned mesh needs no pipelines of its own. A mesh without a skin binds an empty one, and `is_weighted`
says no. An attribute's number in Slang (`ATTRIBUTE6`) is its location in the WGSL. A struct inside a vertex input loses its
numbers from the second entry point on, so `VsIn` and `VsPositionIn` are flat.
`shader_export::a_vertex_stage_reads_two_storage_buffers_at_most` keeps the vertex stages within WebGPU's downlevel limits.

Instance vertex attributes contain matrix columns. `instance_matrix` transposes
the Slang row constructor so instances and equivalent node transforms agree.
`skinned_bounds::a_non_uniform_instance_scale_shades_like_the_same_node_scale`
checks this on the GPU and stays enabled.

## Vector kernels

`tests/<module>_test.slang` runs every public function of `common/<module>.slang`
once per case of `tests/vectors/<module>.json`: `brdf`, `noise`, `path_estimator`, `hdr_safe`,
`aces`, `fullscreen`, `camera_ray`, `ambient`, `gltf_material`, `cascade_visibility`, `punctual_shadow`,
`surface_lighting`, `gbuffer`, `cloud_upsample`, `drawn_sky`, `path_integrator`, `sun_mask`, `exposure`, `bloom_filter`,
`tonemappers`, `cloud_shadow`, `light_tiles`, `vertex_pose`, `gtao`, `soft_shadow`, `sun_disk`, `specular_aa`, `debug_view`, `contact_shadow`, `sky_view`, `sky_visibility`, `temporal`, `fog`, `color_lut`, `denoise`, `hdr_display`, `layered_brdf`, `layered_bounce`, `sheen`, `anisotropy`, `thin_lens`, `box_cull`,
`bvh_walk`, `traced_occlusion`, `ray_cone`, `screen_reflection`, `sky_table`, `emitters` and `particles` today. A generic's interface is a kernel's own struct, a
texture-free stand-in whose result both targets share: `path_integrator`'s is a floor under a sky, some under a lamp or panes of glass, `cloud_shadow`'s a constant noise, `sky_table`'s and `emitters`' a formula for each cell, `bvh_walk`'s two stands of three cards, whose reference tests every triangle, and `sun_mask`'s a sky with one disk, alike at every mip. `light_tiles`'s offsets name the tile read. `hdr_safe` takes its radiance as bits, so a case can hand it NaN and
the infinities, which JSON cannot spell; `fullscreen`'s uv differs per target, so its kernel writes
only what both targets share: the positions, x, each mapping's round trip through its inverse, and its
distance from `shaders/tests/clip_y.slang`'s own top row per target, so a swapped `__target_switch` branch fails;
`camera_ray`'s writes its pixel ray's difference from the ray through that file's NDC of the same pixel.
`shaders/tests/constants_test.slang` is the SPIR-V guard of the two constant-only modules. A file holds the inputs, the f64 references and each
output's tolerance: an f32 passes within `abs + rel * |ref|`, a u32 or i32 must
be equal. `shaders/tests/kernel_vectors.slang` reads the inputs and writes the outputs
one 32-bit word per component, in the file's field order, after a header of
input and output words per case. The references come from
`scripts/shader_model.py`, a Python twin of each module with every literal at
its f32 value, never from the kernel: `scripts/generate-shader-vectors.py`
evaluates each case in f64 and in emulated f32, stops on one an f32 kernel
cannot meet or whose branch or whole-code rounding sits within 1e-5 of its edge, and writes the files;
`--check`, in `pre-push-checks.sh`, fails a stale one. The brdf model reads
the generated `shaders/common/brdf_energy_fit.slang`'s coefficient table and mirrors its
cell evaluation, so a refit stales `brdf.json` and `path_estimator.json`.
`crates/webgpu_renderer/tests/shader_vectors.rs` dispatches the committed WGSL
(`crates/webgpu_renderer/tests/shaders/`) on the test device and names every
component that misses; under `KATAGLYPHIS_REQUIRE_GPU=1` a missing adapter
fails it. BeschleunigerBallett checks the SPIR-V of the same kernels against
the same files.

The tolerances assume correctly rounded f32 `sin` and `cos`, as the model computes
them. Vulkan and WGSL promise only 2^-11 absolute error inside [-pi, pi], and
`sample_ggx_visible_normal` and `sample_bounce`'s diffuse lobe take both of an
angle that reaches 2 pi, so those outputs and `sample_bounce`'s weight could miss
on a conforming device with a coarse `sin`. They stay tight (owner decision
2026-11-21): loosen one only when a device that runs correct code fails it.

A new shared module adds the same four things: a kernel with a manifest row
(`spirv`, `wgsl`) and a `wgslMap` row into `crates/webgpu_renderer/tests/shaders/`;
its functions in `shader_model.py`; a `Module` with its cases and tolerances in
the generator; a `KERNELS` row in `shader_vectors.rs`, whose
`every_public_function_has_vectors` fails while a function has no output.

## Color space

Lighting and tonemapping operate in linear space. An sRGB render target encodes
the result in hardware; the web canvas needs the piecewise IEC 61966-2-1 encode
in `tonemap.slang` when `params.w` enables it. The dither works on the encoded value, so on an sRGB target the
tonemap decodes the dithered code back to linear for the hardware to encode again. The headless regression
`non_srgb_target_is_gamma_encoded_like_an_srgb_one` compares both target formats.
BeschleunigerBallett retains the broader
[texture and swapchain audit](https://github.com/Kataglyphis/BeschleunigerBallett/blob/develop/docs/source/webgpu-srgb-audit.md).
