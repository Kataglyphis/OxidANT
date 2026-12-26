//! Which primitives moved by themselves since the last resolved frame, and the motion picture drawn of them.

use glam::Mat4;

use super::frame::FrameView;
use super::primitive::{placed, GpuPrimitive};
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::motion::{Geometry, Moves, Placement};
use crate::scene::blend_morph_targets;
use kataglyphis_render_core::temporal::Resolve;

/// How a resolved frame drew one primitive.
pub(super) struct Pose {
    model: Mat4,
    root: Mat4,
    instances: Vec<Mat4>,
    joints: Vec<Mat4>,
    weights: Vec<f32>,
}

impl Pose {
    fn of(prim: &GpuPrimitive, joints: &[Mat4]) -> Self {
        Self {
            model: prim.model,
            root: prim.root,
            instances: prim.instance_transforms.clone(),
            joints: joints.to_vec(),
            weights: prim.morph_weights.clone(),
        }
    }

    fn holds(&self, prim: &GpuPrimitive, joints: &[Mat4]) -> bool {
        self.model == prim.model
            && self.root == prim.root
            && self.instances == prim.instance_transforms
            && self.joints == joints
            && self.weights == prim.morph_weights
    }
}

/// The instances as drawn, at least one.
fn drawn_instances(root: Mat4, transforms: &[Mat4]) -> Vec<Mat4> {
    let mut instances = placed(root, transforms);
    if instances.is_empty() {
        instances.push(Mat4::IDENTITY);
    }
    instances
}

impl ForwardRenderer {
    /// Collects what moved since the last resolved frame, before the plan, whose motion picture it decides.
    pub(super) fn collect_moves(&mut self) {
        let mut moves = Moves::default();
        let last = &self.temporal_state.poses;
        if self.temporal_runs() && last.len() == self.primitives.len() {
            for (index, (prim, last)) in self.primitives.iter().zip(last).enumerate() {
                let joints = self.animation.joints_of(prim.skin_index);
                let joints = joints.unwrap_or_default();
                // Neither a blended surface nor glass leaves a depth, so nothing says where it was drawn.
                if prim.alpha_blend || prim.is_glass() || last.holds(prim, joints) {
                    continue;
                }
                let instances = drawn_instances(prim.root, &prim.instance_transforms);
                let before = drawn_instances(last.root, &last.instances);
                // Which one of another number of instances was where, nothing says.
                if instances.len() != before.len() {
                    continue;
                }
                let morphed = (last.weights != prim.morph_weights)
                    .then(|| {
                        blend_morph_targets(&prim.base_vertices, &prim.morph_targets, &last.weights)
                    })
                    .filter(|vertices| !vertices.is_empty());
                let now = Placement {
                    model: prim.model,
                    joints,
                    instances: &instances,
                };
                let last = Placement {
                    model: last.model,
                    joints: &last.joints,
                    instances: &before,
                };
                moves.add(index, &now, &last, morphed);
            }
        }
        self.post.motion.set_moves(moves);
    }

    /// Uploads the moves of the frame `resolve` resolves, and keeps the poses it is drawn in for the next one.
    pub(super) fn prepare_motion(&mut self, gpu: &GpuContext, view: &FrameView, resolve: &Resolve) {
        if self.post.motion.runs() {
            self.post.motion.prepare(
                gpu,
                (view.view_proj, resolve.jitter),
                resolve.last_view_projection,
                self.targets.view(Resource::Depth),
            );
        }
        let poses = &mut self.temporal_state.poses;
        poses.truncate(self.primitives.len());
        for (index, prim) in self.primitives.iter().enumerate() {
            let joints = self.animation.joints_of(prim.skin_index);
            let joints = joints.unwrap_or_default();
            match poses.get_mut(index) {
                Some(kept) if kept.holds(prim, joints) => {}
                Some(kept) => *kept = Pose::of(prim, joints),
                None => poses.push(Pose::of(prim, joints)),
            }
        }
    }

    /// The motion picture, in the temporal pass's scope and before its resolve.
    pub(super) fn encode_motion(&self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        let targets = [Resource::Motion, Resource::MotionDepth].map(|r| self.targets.view(r));
        let scope = self.gpu_timing.scope(TimedPass::Temporal);
        self.post
            .motion
            .encode(encoder, targets, (scope, 2), |index| {
                let prim = &self.primitives[index];
                let (indices, index_count) = prim.indices_for(view.lod.as_ref());
                (!self.frustum_culls(prim, view)).then_some(Geometry {
                    vertices: &prim.streams.base,
                    indices,
                    index_count,
                    skin: &prim.skinning.motion,
                })
            });
    }
}
