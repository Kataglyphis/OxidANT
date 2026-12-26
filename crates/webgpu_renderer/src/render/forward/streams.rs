//! A primitive's vertices on the GPU, one buffer for each use, and what poses them: a skin's matrices and joints.

use glam::Mat4;

use super::animate::JOINT_MATRIX_BYTES;
use super::upload::init_buffer;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::motion::MotionPass;
use crate::scene::qem::Level;
use crate::scene::{AlphaMode, BaseVertex, CpuPrimitive, PositionVertex, SkinVertex, Vertex};

/// `forward.slang`'s `jointMatrices` and `skinVertices`, in group 0 of the scene's and the casters' pipelines.
const SKIN_BINDINGS: [u32; 2] = [13, 20];

/// The full mesh's vertices and behind them each simplified level's, as the levels' indices count them.
fn all_vertices<'a>(
    prim: &'a CpuPrimitive,
    levels: &'a [Level],
) -> (usize, impl Iterator<Item = &'a Vertex>) {
    let levels = levels.iter().map(|level| &level.vertices);
    let count = levels.clone().map(Vec::len).sum::<usize>() + prim.vertices.len();
    (count, prim.vertices.iter().chain(levels.flatten()))
}

/// How many levels of `level_vertices` fit behind a mesh of `full` vertices in one base stream of `limit` bytes.
pub(super) fn levels_that_fit(
    full: usize,
    level_vertices: impl Iterator<Item = usize>,
    limit: u64,
) -> usize {
    let most = limit / std::mem::size_of::<BaseVertex>() as u64;
    level_vertices
        .scan(full as u64, |sum, level| {
            *sum += level as u64;
            Some(*sum)
        })
        .take_while(|sum| *sum <= most)
        .count()
}

/// A primitive's vertex buffers.
pub(super) struct VertexStreams {
    /// [`BaseVertex`]es, of every level.
    pub(super) base: wgpu::Buffer,
    /// The full mesh's [`PositionVertex`]es; `None` for a MASK primitive, whose caster tests the alpha at its UVs.
    positions: Option<wgpu::Buffer>,
}

impl VertexStreams {
    pub(super) fn new(
        device: &wgpu::Device,
        prim: &CpuPrimitive,
        levels: &[Level],
        i: usize,
    ) -> Self {
        let mut usage = wgpu::BufferUsages::VERTEX;
        if !prim.morph_targets.is_empty() {
            // `write` replaces the blended vertices.
            usage |= wgpu::BufferUsages::COPY_DST;
        }
        let (count, vertices) = all_vertices(prim, levels);
        let base = vertices.map(BaseVertex::from);
        let masked = matches!(prim.material.alpha_mode, AlphaMode::Mask(_));
        Self {
            base: buffer_desc::filled(device, &format!("vertices_{i}"), usage, (count, base)),
            positions: (!masked).then(|| {
                let positions = prim.vertices.iter().map(PositionVertex::from);
                let positions = (prim.vertices.len(), positions);
                buffer_desc::filled(device, &format!("positions_{i}"), usage, positions)
            }),
        }
    }

    /// Replaces a morphed mesh's vertices, which has no simplified levels.
    pub(super) fn write(&self, queue: &wgpu::Queue, vertices: &[Vertex]) {
        let base: Vec<BaseVertex> = vertices.iter().map(BaseVertex::from).collect();
        queue.write_buffer(&self.base, 0, bytemuck::cast_slice(&base));
        if let Some(buffer) = &self.positions {
            let positions: Vec<PositionVertex> =
                vertices.iter().map(PositionVertex::from).collect();
            queue.write_buffer(buffer, 0, bytemuck::cast_slice(&positions));
        }
    }

    /// What the primitive's caster pipeline reads: positions alone, but for a MASK one.
    pub(super) fn for_caster(&self) -> &wgpu::Buffer {
        self.positions.as_ref().unwrap_or(&self.base)
    }
}

/// What poses a primitive's vertices. The vertex stage reads both arrays, the second by vertex index.
#[derive(Clone)]
pub(super) struct Skinning {
    /// The skin's joints at the current pose.
    pub(super) matrices: wgpu::Buffer,
    /// [`SkinVertex`]es, of every level.
    vertices: wgpu::Buffer,
    /// The motion pass's group over `vertices`.
    pub(super) motion: wgpu::BindGroup,
}

impl Skinning {
    /// What every primitive without a skin shares: `skin_of` finds no weights in it for any vertex.
    pub(super) fn none(device: &wgpu::Device, motion: &MotionPass) -> Self {
        let unmoved = SkinVertex {
            joints: [0.0; 4],
            weights: [0.0; 4],
        };
        Self::over(
            device,
            motion,
            joint_matrices(device, "joints_none", 1),
            init_buffer(
                device,
                "skin_none",
                bytemuck::bytes_of(&unmoved),
                wgpu::BufferUsages::STORAGE,
            ),
        )
    }

    /// The buffers of primitive `i`, whose skin has `joints`.
    pub(super) fn new(
        device: &wgpu::Device,
        motion: &MotionPass,
        (prim, levels, i): (&CpuPrimitive, &[Level], usize),
        joints: usize,
    ) -> Self {
        let max_joints =
            (device.limits().max_storage_buffer_binding_size / JOINT_MATRIX_BYTES) as usize;
        if joints > max_joints {
            log::warn!(
                "primitive {i}: its skin has {joints} joints; the device binds {max_joints}"
            );
        }
        let (count, vertices) = all_vertices(prim, levels);
        Self::over(
            device,
            motion,
            joint_matrices(device, &format!("joints_{i}"), joints.clamp(1, max_joints)),
            buffer_desc::filled(
                device,
                &format!("skin_{i}"),
                wgpu::BufferUsages::STORAGE,
                (count, vertices.map(SkinVertex::from)),
            ),
        )
    }

    fn over(
        device: &wgpu::Device,
        motion: &MotionPass,
        matrices: wgpu::Buffer,
        vertices: wgpu::Buffer,
    ) -> Self {
        Self {
            motion: motion.skin_group(device, &vertices),
            matrices,
            vertices,
        }
    }

    pub(super) fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 2] {
        SKIN_BINDINGS
            .map(|binding| bind_layout::storage_buffer(binding, wgpu::ShaderStages::VERTEX, true))
    }

    pub(super) fn entries(&self) -> [wgpu::BindGroupEntry<'_>; 2] {
        let [matrices, vertices] = SKIN_BINDINGS;
        [(matrices, &self.matrices), (vertices, &self.vertices)].map(|(binding, buffer)| {
            wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            }
        })
    }
}

/// `count` joints at rest.
fn joint_matrices(device: &wgpu::Device, label: &str, count: usize) -> wgpu::Buffer {
    init_buffer(
        device,
        label,
        bytemuck::cast_slice(&vec![Mat4::IDENTITY.to_cols_array_2d(); count]),
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::GpuContext;
    use crate::render::forward::ForwardRenderer;
    use crate::scene::camera::OrbitCamera;
    use crate::scene::qem::{level_chain, Mesh};
    use crate::scene::{blend_morph_targets, CpuScene};

    const SIZE: u32 = 96;

    fn fixture(name: &str) -> CpuScene {
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets");
        crate::load_gltf(assets.join(name)).expect("the fixture loads")
    }

    fn uploaded(gpu: &GpuContext, scene: &CpuScene) -> ForwardRenderer {
        let mut renderer = ForwardRenderer::new(gpu, SIZE, SIZE);
        renderer.shadows.resolution = 1024;
        renderer.upload_scene(gpu, scene);
        renderer
    }

    fn picture(gpu: &GpuContext, renderer: &mut ForwardRenderer) -> Vec<u8> {
        renderer
            .render_to_pixels(gpu, SIZE, SIZE, &OrbitCamera::default())
            .expect("the frame reads back")
    }

    /// A vertex took 104 bytes in every mesh, 32 of them joints and weights.
    #[test]
    fn a_mesh_uploads_what_its_passes_read_and_no_more() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut masked = fixture("cube.gltf");
        masked.primitives[0].material.alpha_mode = AlphaMode::Mask(0.5);
        let cases = [
            ("a static mesh", fixture("cube.gltf"), [72, 12, 0]),
            ("a morphed one", fixture("cube_morph.gltf"), [72, 12, 0]),
            ("a MASK one", masked, [72, 0, 0]),
            ("a skinned one", fixture("skinned_bar.gltf"), [72, 12, 32]),
        ];
        for (what, scene, expected) in cases {
            let renderer = uploaded(&gpu, &scene);
            let prim = &renderer.primitives[0];
            let shared = prim.skinning.vertices == renderer.unskinned.vertices;
            let bytes = [
                prim.streams.base.size(),
                prim.streams
                    .positions
                    .as_ref()
                    .map_or(0, wgpu::Buffer::size),
                if shared {
                    0
                } else {
                    prim.skinning.vertices.size()
                },
            ];
            let vertices = scene.primitives[0].vertices.len() as u64;
            assert_eq!(bytes, expected.map(|each| each * vertices), "{what}");
        }
    }

    /// The cascades are drawn once more after the base streams are destroyed, which no submit may read then.
    #[test]
    fn only_an_alpha_tested_caster_reads_more_than_positions() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        for (alpha_mode, reads_more) in [
            (AlphaMode::Opaque, false),
            (AlphaMode::Blend, false),
            (AlphaMode::Mask(0.5), true),
        ] {
            let mut scene = fixture("cube_on_plane.gltf");
            for prim in &mut scene.primitives {
                prim.material.alpha_mode = alpha_mode;
            }
            let mut renderer = uploaded(&gpu, &scene);
            picture(&gpu, &mut renderer);
            let drawn = renderer.read_shadow_map(&gpu).expect("the map reads back");
            assert!(
                drawn.iter().any(|depth| *depth < 1.0),
                "{alpha_mode:?}: no caster"
            );
            for prim in &renderer.primitives {
                prim.streams.base.destroy();
            }
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            renderer.encode_shadow_cascades(&gpu, &mut encoder);
            gpu.queue.submit([encoder.finish()]);
            let error = pollster::block_on(scope.pop());
            assert_eq!(error.is_some(), reads_more, "{alpha_mode:?}: {error:?}");
            if !reads_more {
                let again = renderer.read_shadow_map(&gpu).expect("the map reads back");
                assert!(again == drawn, "{alpha_mode:?}: another shadow map");
            }
        }
    }

    #[test]
    fn a_morphed_mesh_casts_the_shadow_of_its_blended_vertices() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let shadow = |scene: &CpuScene| {
            let mut renderer = uploaded(&gpu, scene);
            // The cascades are fitted to the scene's bounds, which a morph target widens.
            renderer.scene_bounds = Some((glam::Vec3::splat(-3.0), glam::Vec3::splat(3.0)));
            picture(&gpu, &mut renderer);
            renderer.read_shadow_map(&gpu).expect("the map reads back")
        };
        let mut scene = fixture("cube_morph.gltf");
        let mut shadow_at = |weight: f32| {
            scene.primitives[0].morph_weights = vec![weight];
            shadow(&scene)
        };
        let (neutral, morphed) = (shadow_at(0.0), shadow_at(1.0));
        let prim = &mut scene.primitives[0];
        prim.vertices = blend_morph_targets(&prim.vertices, &prim.morph_targets, &[1.0]);
        prim.morph_targets.clear();
        prim.morph_weights.clear();
        assert!(morphed == shadow(&scene), "not the blended mesh's shadow");
        assert!(morphed != neutral, "the morph moves nothing");
    }

    /// glTF ignores a mesh's JOINTS_0 and WEIGHTS_0 where its node names no skin.
    #[test]
    fn weights_without_a_skin_move_nothing() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut scene = fixture("cube.gltf");
        scene.primitives[0].transform = Mat4::from_translation(glam::Vec3::new(0.6, 0.3, 0.0));
        let plain = picture(&gpu, &mut uploaded(&gpu, &scene));
        for vertex in &mut scene.primitives[0].vertices {
            vertex.weights = [1.0, 0.0, 0.0, 0.0];
        }
        assert!(picture(&gpu, &mut uploaded(&gpu, &scene)) == plain);
    }

    /// The bar's two joints under a flat sheet that has vertices to spare.
    fn sheet_on_joints() -> CpuScene {
        const SIDE: u32 = 40;
        let mut scene = fixture("skinned_bar.gltf");
        let prim = &mut scene.primitives[0];
        let rows = (0..=SIDE).flat_map(|y| (0..=SIDE).map(move |x| [x, y]));
        let sheet = rows.map(|at| at.map(|k| k as f32 / SIDE as f32));
        prim.vertices = sheet
            .map(|[u, v]| Vertex {
                position: [u - 0.5, 2.0 * v, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [u, v],
                tangent: [1.0, 0.0, 0.0, 1.0],
                joints: [0.0, 1.0, 0.0, 0.0],
                weights: [1.0 - v, v, 0.0, 0.0],
                color: [1.0; 4],
                uv1: [u, v],
            })
            .collect();
        let row = SIDE + 1;
        prim.indices = (0..SIDE * SIDE)
            .map(|cell| cell / SIDE * row + cell % SIDE)
            .flat_map(|k| [k, k + 1, k + row + 1, k, k + row + 1, k + row])
            .collect();
        prim.material.unlit = true;
        prim.material.double_sided = true;
        scene
    }

    /// A level's vertices lie behind the full mesh's in both arrays, and it is drawn as if it were a mesh of its own.
    #[test]
    fn a_simplified_level_bends_with_its_skin() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let sheet = sheet_on_joints();
        let mut alone = sheet.clone();
        let mut chain = level_chain(&Mesh::of(&sheet.primitives[0])).expect("the sheet is sound");
        let levels = chain.len();
        let coarsest = chain.pop().expect("levels");
        // Its rest pose is flat, so only the skin keeps it from being drawn up close.
        assert!(coarsest.error > 0.1, "an error of {}", coarsest.error);
        let prim = &mut alone.primitives[0];
        (prim.vertices, prim.indices) = (coarsest.vertices, coarsest.indices);
        let vertices = |scene: &CpuScene| scene.primitives[0].vertices.len();
        assert!(vertices(&alone) < vertices(&sheet));
        let bent = |scene: &CpuScene, lod: bool, time: f32| {
            let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
            renderer.skybox_enabled = false;
            renderer.lod_enabled = lod;
            renderer.upload_scene(&gpu, scene);
            assert_eq!(renderer.lod_level_count(0), if lod { levels } else { 0 });
            // Drawn at once, for the pictures to differ.
            renderer.primitives[0].lod_errors.fill(0.0);
            renderer.set_animation_time(time);
            picture(&gpu, &mut renderer)
        };
        let level = bent(&sheet, true, 0.5);
        assert!(level == bent(&alone, false, 0.5), "another mesh's vertices");
        assert!(level != bent(&sheet, true, 0.0), "the pose moves nothing");
        assert!(level != bent(&sheet, false, 0.5), "the full mesh was drawn");
    }

    #[test]
    fn levels_that_pass_the_devices_buffer_are_left_out() {
        let bytes = std::mem::size_of::<BaseVertex>() as u64;
        let fit = |limit: u64| levels_that_fit(100, [50, 25, 12].into_iter(), limit);
        assert_eq!(fit(187 * bytes), 3);
        assert_eq!(fit(187 * bytes - 1), 2);
        assert_eq!(fit(150 * bytes), 1);
        assert_eq!(fit(100 * bytes), 0);
        assert_eq!(fit(0), 0);
    }
}
