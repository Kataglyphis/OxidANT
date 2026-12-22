//! Animation playback: the shared animator's pose brought to the primitives, their bounds, the joints and the lights.

use glam::{Mat4, Vec3};
use kataglyphis_assets::animator::Animator;
use kataglyphis_assets::skin::joint_matrices;

use super::primitive::is_mirrored;
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::bounds::{instanced_bounds, normal_matrix_of};
use crate::render::lights::pack_punctual_lights;
use crate::scene::{CpuLight, CpuScene};

/// Bytes per joint in a joint buffer: one column-major mat4.
pub(super) const JOINT_MATRIX_BYTES: u64 = std::mem::size_of::<[[f32; 4]; 4]>() as u64;

/// The uploaded scene's clips at their current pose.
#[derive(Default)]
pub(super) struct SceneAnimation {
    pub(super) animator: Animator,
    /// Each skin's joint matrices at the current pose.
    joints: Vec<Vec<Mat4>>,
    /// The joint buffers hold an older pose.
    joints_dirty: bool,
}

impl SceneAnimation {
    /// The uploaded scene at the file's pose.
    pub(super) fn for_scene(scene: &CpuScene) -> Self {
        let mut animation = Self {
            animator: Animator::for_scene(scene),
            ..Self::default()
        };
        // A scene without a clip is never posed again, so its joints are placed here.
        animation.pose_joints();
        animation
    }

    /// The joint matrices of a skin at the current pose, `None` for a primitive without one.
    pub(super) fn joints_of(&self, skin: Option<usize>) -> Option<&[Mat4]> {
        self.joints.get(skin?).map(Vec::as_slice)
    }

    fn pose_joints(&mut self) {
        let world = self.animator.world();
        self.joints = self
            .animator
            .skins()
            .iter()
            .map(|skin| joint_matrices(skin, world))
            .collect();
        self.joints_dirty = !self.joints.is_empty();
    }
}

impl ForwardRenderer {
    /// True when the uploaded scene carries animations.
    pub fn has_animations(&self) -> bool {
        !self.animation.animator.clips().is_empty()
    }

    /// Names of the uploaded clips in file order, for [`Self::set_active_animation`].
    pub fn animation_names(&self) -> Vec<&str> {
        self.animation_clips().map(|(name, _)| name).collect()
    }

    /// Each uploaded clip's name and length in seconds, in file order.
    pub fn animation_clips(&self) -> impl Iterator<Item = (&str, f32)> {
        let clips = self.animation.animator.clips();
        clips.iter().map(|clip| (clip.name.as_str(), clip.duration))
    }

    /// The one clip that plays, since clips on the same nodes would overwrite each other; the first after an upload.
    pub fn active_animation(&self) -> usize {
        self.playback.clip
    }

    /// Plays clip `index` from the next pose on; an index past the last clip is ignored.
    pub fn set_active_animation(&mut self, index: usize) {
        if index < self.animation.animator.clips().len() {
            self.playback.clip = index;
        }
    }

    /// Plays [`Self::playback`] on by `step_s` seconds and poses the scene where that comes to.
    pub fn advance_animation(&mut self, step_s: f32) {
        let clip = self.animation.animator.clips().get(self.playback.clip);
        let duration = clip.map_or(0.0, |clip| clip.duration);
        self.playback.advance(step_s, duration);
        self.set_animation_time(self.playback.time_s);
    }

    /// Poses the active clip at `time` (s): transforms, joints, weights, lights, bounds and blend centres. A host with a
    /// clock of its own calls this instead of [`Self::advance_animation`].
    /// Takes f64 too: f32 seconds step by 1/64 s after 36 hours, which stutters a long-running app.
    pub fn set_animation_time(&mut self, time: impl Into<f64>) {
        let animation = &mut self.animation;
        // A scene without a clip stays as uploaded, and a paused one needs no second pose.
        if animation.animator.clips().is_empty()
            || !animation.animator.pose(self.playback.clip, time.into())
        {
            return;
        }
        animation.pose_joints();
        self.scene_changed();
        self.retarget_primitives();
        if !self.animation.animator.lights().is_empty() {
            self.repack_lights();
        }
        self.recompute_scene_bounds();
    }

    /// Packs the scene's lights where the Model tab's root places them.
    pub(super) fn repack_lights(&mut self) {
        let root = self.placed_root;
        let placed: Vec<CpuLight> = self
            .animation
            .animator
            .lights()
            .iter()
            .map(|light| CpuLight {
                position: root
                    .transform_point3(Vec3::from_array(light.position))
                    .to_array(),
                direction: root
                    .transform_vector3(Vec3::from_array(light.direction))
                    .to_array(),
                ..*light
            })
            .collect();
        let (packed, count) = pack_punctual_lights(&placed);
        self.lights.punctual = packed;
        self.lights.punctual_count = count;
    }

    /// Gives every node-driven primitive its pose's weights and, but for a skinned one, its node's matrix, and re-derives
    /// its bounds.
    fn retarget_primitives(&mut self) {
        let animation = &self.animation;
        let mut winding_flipped = false;
        for (i, prim) in self.primitives.iter_mut().enumerate() {
            let Some(world) = prim
                .node_index
                .and_then(|node| animation.animator.world().get(node))
            else {
                continue;
            };
            let weights = animation.animator.morph_weights(i);
            if weights != prim.morph_weights {
                prim.morph_weights.clear();
                prim.morph_weights.extend_from_slice(weights);
                prim.morph_dirty = true;
            }
            let joints = animation.joints_of(prim.skin_index);
            // glTF ignores a skinned mesh's node transform: only its joints move it.
            if joints.is_none() {
                prim.model = *world;
                prim.normal_matrix = normal_matrix_of(*world);
                winding_flipped |= prim.mirrored != is_mirrored(world);
                prim.mirrored = is_mirrored(world);
                prim.uniforms_dirty = true;
            }
            let joints = joints.unwrap_or_default();
            let bounds = prim
                .pose_bounds
                .posed(prim.model, joints, &prim.morph_weights);
            // The posed box moved, so re-apply the instances on top.
            prim.pre_instance_aabb = bounds;
            let (min, max) = instanced_bounds(bounds, &prim.placed_instances());
            prim.aabb_min = min;
            prim.aabb_max = max;
            prim.world_center = (min + max) * 0.5;
        }
        // An animated negative scale reverses the winding the shadow bundles baked in.
        if winding_flipped {
            self.shadow.caster_bundles = None;
        }
    }

    /// Uploads the skins' joint matrices when a pose moved them.
    pub(super) fn update_joint_matrices(&mut self, gpu: &GpuContext) {
        if !std::mem::take(&mut self.animation.joints_dirty) {
            return;
        }
        for prim in &self.primitives {
            let Some(joints) = self.animation.joints_of(prim.skin_index) else {
                continue;
            };
            // The device's binding limit may have clamped the buffer below the skin's joint count.
            let capacity = (prim.joint_buffer.size() / JOINT_MATRIX_BYTES) as usize;
            let matrices: Vec<[[f32; 4]; 4]> = joints
                .iter()
                .take(capacity)
                .map(Mat4::to_cols_array_2d)
                .collect();
            if !matrices.is_empty() {
                gpu.queue
                    .write_buffer(&prim.joint_buffer, 0, bytemuck::cast_slice(&matrices));
            }
        }
    }

    /// Re-blends and re-uploads the vertex buffer of every morphed primitive whose weights moved.
    pub(super) fn apply_morph_targets(&mut self, gpu: &GpuContext) {
        for prim in &mut self.primitives {
            if !prim.morph_dirty || prim.base_vertices.is_empty() {
                continue;
            }
            let blended = crate::scene::blend_morph_targets(
                &prim.base_vertices,
                &prim.morph_targets,
                &prim.morph_weights,
            );
            gpu.queue
                .write_buffer(&prim.vertex_buffer, 0, bytemuck::cast_slice(&blended));
            prim.morph_dirty = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{ChannelValues, CpuAnimation, CpuAnimationChannel, Interpolation};
    use glam::{Quat, Vec3};

    #[test]
    fn lights_on_animated_nodes_follow_them() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/point_light.gltf");
        let mut scene = crate::load_gltf(&path).expect("point_light.gltf must load");
        let point_node = scene.lights[0].node.expect("a KHR light carries its node");
        let spot_node = scene.lights[1].node.expect("a KHR light carries its node");
        let channel = |node, values| CpuAnimationChannel {
            node,
            times: vec![0.0, 2.0],
            values,
            interpolation: Interpolation::Linear,
        };
        scene.animations = vec![CpuAnimation {
            name: "move".to_string(),
            duration: 2.0,
            channels: vec![
                channel(
                    point_node,
                    ChannelValues::Translation(vec![
                        Vec3::new(-2.0, 1.0, 0.0),
                        Vec3::new(2.0, 1.0, 0.0),
                    ]),
                ),
                channel(spot_node, ChannelValues::Rotation(vec![Quat::IDENTITY; 2])),
            ],
        }];
        let mut renderer = ForwardRenderer::new(&gpu, 4, 4);
        renderer.upload_scene(&gpu, &scene);
        renderer.set_animation_time(1.0);

        let row = |light: usize, row: usize| {
            let r = renderer.lights.punctual[light * 4 + row];
            Vec3::new(r[0], r[1], r[2])
        };
        assert!(
            row(0, 0).abs_diff_eq(Vec3::new(0.0, 1.0, 0.0), 1e-5),
            "the point light must sit at its node's animated position, got {}",
            row(0, 0)
        );
        assert!(
            row(1, 2).abs_diff_eq(Vec3::NEG_Z, 1e-5),
            "an unrotated spot points down -Z, got {}",
            row(1, 2)
        );
    }
}
