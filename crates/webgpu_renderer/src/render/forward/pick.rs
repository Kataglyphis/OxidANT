//! Where the primitives stand on screen, for a click that asks what it met.

use kataglyphis_assets::pick::PickPose;

use super::ForwardRenderer;

impl ForwardRenderer {
    /// Primitive `index` as the last frame posed it.
    pub fn pick_pose(&self, index: usize) -> PickPose {
        let Some(prim) = self.primitives.get(index) else {
            return PickPose::default();
        };
        let joints = self.animation.joints_of(prim.skin_index);
        PickPose {
            own: prim.model,
            joints: joints.unwrap_or_default().to_vec(),
            weights: prim.morph_weights.clone(),
            instances: prim.placed_instances(),
        }
    }
}
