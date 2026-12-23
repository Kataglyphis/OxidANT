//! A scene's clips played over its node graph: the world matrices, morph weights and lights of one moment, which the
//! WebGPU renderer draws and, through [`crate::rig`], the C++ engine.

use std::sync::Arc;

use glam::Mat4;

use crate::animation::{keyframe_lerp_indices, sample_morph_weights, sample_quat, sample_vec3};
use crate::scene::{
    ChannelValues, CpuAnimation, CpuAnimationChannel, CpuLight, CpuNode, CpuScene, CpuSkin,
};

/// One primitive's morph weights: the file's, and what the clip on its node makes of them.
#[derive(Clone, Debug, Default, PartialEq)]
struct MorphTrack {
    node: Option<usize>,
    rest: Vec<f32>,
    weights: Vec<f32>,
}

/// What the file fixes, shared by every copy of an [`Animator`].
#[derive(Debug, Default, PartialEq)]
struct Source {
    clips: Vec<CpuAnimation>,
    skins: Vec<CpuSkin>,
    nodes: Vec<CpuNode>,
}

/// A scene's clips, node graph, skins and lights, at the pose of the last [`Animator::pose`]; at the file's before it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animator {
    source: Arc<Source>,
    /// The clip and time posed last.
    posed: Option<(usize, f64)>,
    nodes: Vec<CpuNode>,
    world: Vec<Mat4>,
    morphs: Vec<MorphTrack>,
    lights: Vec<CpuLight>,
}

impl Animator {
    /// `scene` at the file's pose; its primitives' morph weights keep their order.
    pub fn for_scene(scene: &CpuScene) -> Self {
        Self::new(
            (&scene.nodes, &scene.animations, &scene.skins),
            scene
                .primitives
                .iter()
                .map(|prim| (prim.node_index, prim.morph_weights.clone())),
            scene.lights.clone(),
        )
    }

    /// The same from a file's parts: `morphs` is each primitive's node and default morph weights.
    pub(crate) fn new(
        (nodes, clips, skins): (&[CpuNode], &[CpuAnimation], &[CpuSkin]),
        morphs: impl Iterator<Item = (Option<usize>, Vec<f32>)>,
        lights: Vec<CpuLight>,
    ) -> Self {
        Self {
            source: Arc::new(Source {
                clips: clips.to_vec(),
                skins: skins.to_vec(),
                nodes: nodes.to_vec(),
            }),
            posed: None,
            nodes: nodes.to_vec(),
            world: CpuScene::compute_world_transforms(nodes),
            morphs: morphs
                .map(|(node, rest)| MorphTrack {
                    node,
                    weights: rest.clone(),
                    rest,
                })
                .collect(),
            lights,
        }
    }

    /// The clips in file order.
    pub fn clips(&self) -> &[CpuAnimation] {
        &self.source.clips
    }

    pub fn skins(&self) -> &[CpuSkin] {
        &self.source.skins
    }

    /// Every node's world matrix.
    pub fn world(&self) -> &[Mat4] {
        &self.world
    }

    /// The scene's punctual lights, each tied to a node placed by it.
    pub fn lights(&self) -> &[CpuLight] {
        &self.lights
    }

    /// The morph weights of primitive `primitive`, empty without targets.
    pub fn morph_weights(&self, primitive: usize) -> &[f32] {
        self.morphs
            .get(primitive)
            .map_or(&[], |track| track.weights.as_slice())
    }

    /// Poses the scene `time` seconds into clip `clip`, wrapped into its length; past the last clip, at the file's pose.
    /// The pose depends on nothing else: what the clip does not drive is where the file has it, whatever played before.
    /// False when it is the last pose again, as every frame of a paused clip is.
    pub fn pose(&mut self, clip: usize, time: f64) -> bool {
        if self.posed.replace((clip, time)) == Some((clip, time)) {
            return false;
        }
        let source = Arc::clone(&self.source);
        self.nodes.clone_from(&source.nodes);
        for track in &mut self.morphs {
            track.weights.clone_from(&track.rest);
        }
        if let Some(clip) = source.clips.get(clip) {
            let t = clip_time(clip, time);
            for channel in &clip.channels {
                self.sample(channel, t);
            }
        }
        self.world = CpuScene::compute_world_transforms(&self.nodes);
        for light in &mut self.lights {
            if let Some(world) = light.node.and_then(|node| self.world.get(node)) {
                light.pose_at(*world);
            }
        }
        true
    }

    /// One channel at `t` seconds, into its node or into the weights of the primitives on it.
    fn sample(&mut self, channel: &CpuAnimationChannel, t: f32) {
        let (i0, i1, frac, dt) = keyframe_lerp_indices(&channel.times, t);
        let interpolation = channel.interpolation;
        let node = self.nodes.get_mut(channel.node);
        match (&channel.values, node) {
            (ChannelValues::Translation(values), Some(node)) => {
                if let Some(v) = sample_vec3(values, interpolation, i0, i1, frac, dt) {
                    node.translation = v;
                }
            }
            (ChannelValues::Rotation(values), Some(node)) => {
                if let Some(q) = sample_quat(values, interpolation, i0, i1, frac, dt) {
                    node.rotation = q;
                }
            }
            (ChannelValues::Scale(values), Some(node)) => {
                if let Some(v) = sample_vec3(values, interpolation, i0, i1, frac, dt) {
                    node.scale = v;
                }
            }
            // A flat list, one value per target and key, so each primitive's target count strides it.
            (ChannelValues::MorphWeights(values), _) => {
                for track in &mut self.morphs {
                    if track.node == Some(channel.node) && !track.rest.is_empty() {
                        let targets = track.rest.len();
                        track.weights =
                            sample_morph_weights(values, targets, interpolation, i0, i1, frac, dt);
                    }
                }
            }
            (_, None) => {}
        }
    }
}

/// `time` wrapped into the clip in f64, then narrowed: in f32 the wrap itself loses the fraction. The clip's end is its
/// last key, not its first again. A clip without a length holds its first key, and so does a time that is no number.
pub fn clip_time(clip: &CpuAnimation, time: f64) -> f32 {
    let duration = f64::from(clip.duration);
    if duration <= 0.0 || !time.is_finite() {
        0.0
    } else if (0.0..=duration).contains(&time) {
        time as f32
    } else {
        time.rem_euclid(duration) as f32
    }
}

/// Which of a scene's nodes, skins and morph weights any of its clips moves.
pub struct Motion<'a> {
    clips: &'a [CpuAnimation],
    nodes: Vec<bool>,
}

impl<'a> Motion<'a> {
    pub fn new(nodes: &[CpuNode], clips: &'a [CpuAnimation]) -> Self {
        let mut moved = vec![false; nodes.len()];
        for channel in clips.iter().flat_map(|clip| &clip.channels) {
            if matches!(channel.values, ChannelValues::MorphWeights(_)) {
                continue;
            }
            if let Some(flag) = moved.get_mut(channel.node) {
                *flag = true;
            }
        }
        // Parents can follow their children in the table, so repeat until nothing changes.
        let mut changed = moved.iter().any(|moves| *moves);
        while changed {
            changed = false;
            for (i, node) in nodes.iter().enumerate() {
                let parent_moves = node
                    .parent
                    .is_some_and(|parent| moved.get(parent).copied().unwrap_or(false));
                if parent_moves && !moved[i] {
                    moved[i] = true;
                    changed = true;
                }
            }
        }
        Self {
            clips,
            nodes: moved,
        }
    }

    /// Whether a clip moves `node`, directly or through an ancestor.
    pub fn moves_node(&self, node: Option<usize>) -> bool {
        node.is_some_and(|node| self.nodes.get(node).copied().unwrap_or(false))
    }

    /// Whether a clip moves one of `skin`'s joints.
    pub fn moves_skin(&self, skin: &CpuSkin) -> bool {
        skin.joints
            .iter()
            .any(|&joint| self.moves_node(Some(joint)))
    }

    /// Whether a clip drives the morph weights of the mesh on `node`.
    pub fn drives_weights(&self, node: Option<usize>) -> bool {
        self.clips
            .iter()
            .flat_map(|clip| &clip.channels)
            .any(|channel| {
                Some(channel.node) == node
                    && matches!(channel.values, ChannelValues::MorphWeights(_))
            })
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};

    use super::*;
    use crate::scene::{CpuLightKind, Interpolation};

    fn node(parent: Option<usize>, translation: Vec3) -> CpuNode {
        CpuNode {
            parent,
            translation,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    fn channel(node: usize, values: ChannelValues) -> CpuAnimationChannel {
        CpuAnimationChannel {
            node,
            times: vec![0.0, 2.0],
            values,
            interpolation: Interpolation::Linear,
        }
    }

    fn clip(name: &str, channels: Vec<CpuAnimationChannel>) -> CpuAnimation {
        CpuAnimation {
            name: name.to_owned(),
            duration: 2.0,
            channels,
        }
    }

    fn slide(node: usize, to: Vec3) -> CpuAnimationChannel {
        channel(node, ChannelValues::Translation(vec![Vec3::ZERO, to]))
    }

    /// Node 0 carries node 1 and a light; clip 0 slides node 0, clip 1 swells the primitive on node 1.
    fn animator() -> Animator {
        let nodes = [node(None, Vec3::Y), node(Some(0), Vec3::X)];
        let clips = [
            clip("slide", vec![slide(0, Vec3::new(4.0, 0.0, 0.0))]),
            clip(
                "swell",
                vec![channel(1, ChannelValues::MorphWeights(vec![0.0, 1.0]))],
            ),
        ];
        let light = CpuLight {
            kind: CpuLightKind::Point,
            color: [1.0; 3],
            intensity: 1.0,
            range: 0.0,
            position: [0.0, 1.0, 0.0],
            direction: [0.0, 0.0, -1.0],
            node: Some(0),
        };
        Animator::new(
            (&nodes, &clips, &[]),
            [(Some(1), vec![0.25])].into_iter(),
            vec![light],
        )
    }

    fn at(animator: &Animator, node: usize) -> Vec3 {
        animator.world()[node].transform_point3(Vec3::ZERO)
    }

    #[test]
    fn a_clip_moves_its_node_with_its_children_and_lights() {
        let mut animator = animator();
        assert_eq!(at(&animator, 1), Vec3::new(1.0, 1.0, 0.0), "the file's");
        animator.pose(0, 1.0);
        assert_eq!(at(&animator, 0), Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(at(&animator, 1), Vec3::new(3.0, 0.0, 0.0));
        assert_eq!(animator.lights()[0].position, [2.0, 0.0, 0.0]);
        assert_eq!(
            animator.morph_weights(0),
            [0.25],
            "the clip drives no weight"
        );
    }

    /// What played before leaves nothing behind: each pose is a function of the clip and the time.
    #[test]
    fn what_a_clip_does_not_drive_returns_to_the_file() {
        let mut animator = animator();
        animator.pose(0, 1.0);
        animator.pose(1, 1.0);
        assert_eq!(at(&animator, 0), Vec3::Y, "the slide does not linger");
        assert_eq!(animator.morph_weights(0), [0.5]);
        animator.pose(7, 1.0);
        let file = super::tests::animator();
        assert_eq!(animator.world(), file.world(), "past the last clip");
        assert_eq!(animator.morph_weights(0), file.morph_weights(0));
        assert_eq!(animator.lights(), file.lights());
    }

    #[test]
    fn only_a_new_clip_or_time_poses_again() {
        let mut animator = animator();
        assert!(animator.pose(0, 0.0), "the first pose, even at the start");
        assert!(!animator.pose(0, 0.0));
        assert!(animator.pose(0, 0.1) && animator.pose(1, 0.1));
    }

    #[test]
    fn a_time_past_the_clip_or_before_it_wraps() {
        let mut animator = animator();
        for time in [0.5, 2.5, -1.5, 200.5] {
            animator.pose(0, time);
            assert_eq!(at(&animator, 0).x, 1.0, "at {time} s");
        }
        for time in [f64::NAN, f64::INFINITY] {
            animator.pose(0, time);
            assert_eq!(at(&animator, 0).x, 0.0, "{time} holds the first key");
        }
        animator.pose(0, 2.0);
        assert_eq!(at(&animator, 0).x, 4.0, "the end is the last key");
    }

    #[test]
    fn clip_time_keeps_its_fraction_after_days_of_uptime() {
        // 2^18 s is three days, where consecutive f32 seconds are 1/32 s apart: a 144 Hz frame is 1/144 s.
        let clip = CpuAnimation {
            name: "clip".to_owned(),
            duration: 1.0,
            channels: Vec::new(),
        };
        let base = f64::from(1u32 << 18);
        let frames: Vec<f64> = (0..60).map(|k| base + f64::from(k) / 144.0).collect();
        let wrapped: Vec<f32> = frames.iter().map(|&t| clip_time(&clip, t)).collect();
        assert!(
            wrapped.windows(2).all(|pair| pair[1] > pair[0]),
            "every frame must advance the clip: {wrapped:?}"
        );
        // Negative control: the same frames as f32 seconds repeat.
        let in_f32: Vec<f32> = frames.iter().map(|&t| (t as f32) % 1.0).collect();
        assert!(in_f32.windows(2).any(|pair| pair[1] <= pair[0]));
    }

    #[test]
    fn motion_reaches_children_and_skins_and_keeps_weights_apart() {
        // Node 2's child is node 0, listed before it.
        let nodes = [
            node(Some(2), Vec3::ZERO),
            node(None, Vec3::ZERO),
            node(None, Vec3::ZERO),
        ];
        let clips = [clip(
            "both",
            vec![
                slide(2, Vec3::X),
                channel(1, ChannelValues::MorphWeights(vec![0.0, 1.0])),
            ],
        )];
        let motion = Motion::new(&nodes, &clips);
        let moved: Vec<bool> = (0..3).map(|n| motion.moves_node(Some(n))).collect();
        assert_eq!(moved, [true, false, true]);
        assert!(!motion.moves_node(None) && !motion.moves_node(Some(9)));
        assert!(motion.drives_weights(Some(1)) && !motion.drives_weights(Some(2)));
        let skin = |joint| CpuSkin {
            joints: vec![1, joint],
            inverse_bind_matrices: Vec::new(),
        };
        assert!(motion.moves_skin(&skin(0)) && !motion.moves_skin(&skin(1)));
    }
}
