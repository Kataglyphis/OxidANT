//! Orbit/zoom controls for [`OrbitCamera`], shared by the native viewer and the browser demo.
//! Mouse: left-drag orbits, wheel zooms. Touch: one finger orbits, two pinch to zoom and drag together to pan.

use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};

use crate::scene::camera::OrbitCamera;

/// The radius range before a scene is framed: twice the default camera's 0.1 m near plane, half its 1 km far one.
pub const DEFAULT_RADIUS_RANGE: (f32, f32) = (0.2, 500.0);
/// Logical pixels of a pixel-precise scroll per wheel notch.
const WHEEL_POINTS_PER_NOTCH: f64 = 60.0;
/// Radii the target moves per logical pixel of a two-finger drag: about the target's plane under a 45-degree, 550-point view.
pub const PAN_RADII_PER_POINT: f32 = 0.0015;

pub struct OrbitController {
    /// Keep spinning until the user interacts.
    pub auto_orbit: bool,
    /// Degrees per logical pixel of drag, so a HiDPI screen or a phone turns as far per finger travel as 100 %.
    pub rotate_speed_deg_per_px: f32,
    pub zoom_step: f32,
    /// The radius the wheel and a pinch keep to; framing fits it to the scene's size.
    pub radius_range: (f32, f32),
    /// Physical pixels per logical pixel: cursor, touch and wheel pixel deltas arrive in physical pixels.
    scale_factor: f64,
    dragging: bool,
    last_cursor: Option<(f64, f64)>,
    /// Active touch points in insertion order, so `touches[0]` started the gesture.
    touches: Vec<(u64, (f64, f64))>,
    /// Two-finger distance on the previous move; cleared whenever the finger count changes.
    last_pinch_distance: Option<f64>,
}

impl Default for OrbitController {
    fn default() -> Self {
        Self {
            auto_orbit: true,
            rotate_speed_deg_per_px: 0.25,
            zoom_step: 0.1,
            radius_range: DEFAULT_RADIUS_RANGE,
            scale_factor: 1.0,
            dragging: false,
            last_cursor: None,
            touches: Vec::new(),
            last_pinch_distance: None,
        }
    }
}

impl OrbitController {
    /// The window's scale factor, which turns the events' physical pixels into logical ones; a bogus one reads as 1.
    pub fn set_scale_factor(&mut self, scale_factor: f64) {
        self.scale_factor = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
    }

    /// Feeds a window event; returns true when the event changed the camera.
    pub fn handle_event(&mut self, event: &WindowEvent, camera: &mut OrbitCamera) -> bool {
        match event {
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = *state == ElementState::Pressed;
                if self.dragging {
                    self.auto_orbit = false;
                    self.last_cursor = None;
                }
                false
            }
            WindowEvent::CursorMoved { position, .. } => {
                let current = (position.x, position.y);
                let moved = if self.dragging {
                    if let Some((lx, ly)) = self.last_cursor {
                        self.apply_drag(camera, (current.0 - lx) as f32, (current.1 - ly) as f32);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                self.last_cursor = Some(current);
                moved
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(pos) => {
                        (pos.y / self.scale_factor / WHEEL_POINTS_PER_NOTCH) as f32
                    }
                };
                self.apply_zoom(camera, amount);
                true
            }
            WindowEvent::Touch(touch) => self.handle_touch(
                touch.id,
                touch.phase,
                (touch.location.x, touch.location.y),
                camera,
            ),
            WindowEvent::Focused(false) => {
                self.forget_pointers();
                false
            }
            _ => false,
        }
    }

    /// Feeds an event the overlay consumed, so the first event after capture produces no delta.
    pub fn note_consumed_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.last_cursor = Some((position.x, position.y));
            }
            WindowEvent::Focused(false) => self.forget_pointers(),
            WindowEvent::Touch(touch) => self.note_consumed_touch(
                touch.id,
                touch.phase,
                (touch.location.x, touch.location.y),
            ),
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = false;
                self.last_cursor = None;
            }
            _ => {}
        }
    }

    /// A drag and every finger end with the window's focus; a finger lifted elsewhere would stay down forever.
    fn forget_pointers(&mut self) {
        self.dragging = false;
        self.last_cursor = None;
        self.touches.clear();
        self.last_pinch_distance = None;
    }

    /// A finger egui took still lifts or moves here, or a ghost finger turns every later one-finger orbit into a pinch.
    fn note_consumed_touch(&mut self, id: u64, phase: TouchPhase, position: (f64, f64)) {
        match phase {
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.touches.retain(|(existing, _)| *existing != id);
            }
            TouchPhase::Moved => {
                if let Some(slot) = self
                    .touches
                    .iter_mut()
                    .find(|(existing, _)| *existing == id)
                {
                    slot.1 = position;
                }
            }
            TouchPhase::Started => return,
        }
        // The next pinch measures from here, not across the travel egui swallowed.
        self.last_pinch_distance = None;
    }

    /// One finger orbits, two pinch to zoom and pan by their midpoint, at `position` in physical pixels; true when the camera moved.
    pub fn handle_touch(
        &mut self,
        id: u64,
        phase: TouchPhase,
        position: (f64, f64),
        camera: &mut OrbitCamera,
    ) -> bool {
        match phase {
            TouchPhase::Started => {
                self.auto_orbit = false;
                // Replace a re-reported id: a duplicate would pinch against itself.
                if let Some(slot) = self
                    .touches
                    .iter_mut()
                    .find(|(existing, _)| *existing == id)
                {
                    slot.1 = position;
                } else {
                    self.touches.push((id, position));
                }
                // The spread from the moment two fingers rest, so the first move of either pinches from it and nothing lurches.
                self.last_pinch_distance = self.pinch_spread();
                false
            }
            TouchPhase::Moved => {
                let Some(index) = self
                    .touches
                    .iter()
                    .position(|(existing, _)| *existing == id)
                else {
                    // Unknown finger: a synthesised start would turn its position into a huge delta.
                    return false;
                };
                let previous = self.touches[index].1;
                self.touches[index].1 = position;

                match self.touches.len() {
                    1 => {
                        self.apply_drag(
                            camera,
                            (position.0 - previous.0) as f32,
                            (position.1 - previous.1) as f32,
                        );
                        true
                    }
                    2 => {
                        let distance = touch_distance(self.touches[0].1, self.touches[1].1);
                        // Relative change, so zoom per finger travel is DPI-independent.
                        if let Some(previous_distance) = self.last_pinch_distance {
                            if previous_distance > 1.0 && distance > 1.0 {
                                self.apply_pinch(camera, previous_distance as f32, distance as f32);
                            }
                        }
                        self.last_pinch_distance = Some(distance);
                        // The midpoint moves half as far as the one finger that moved.
                        self.apply_pan(
                            camera,
                            ((position.0 - previous.0) * 0.5) as f32,
                            ((position.1 - previous.1) * 0.5) as f32,
                        );
                        true
                    }
                    // Three or more fingers: tracked, not interpreted.
                    _ => false,
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.touches.retain(|(existing, _)| *existing != id);
                // As in Started: the two fingers left, if two are, pinch from their own spread.
                self.last_pinch_distance = self.pinch_spread();
                false
            }
        }
    }

    /// The two resting fingers' distance; none for any other count.
    fn pinch_spread(&self) -> Option<f64> {
        match self.touches.as_slice() {
            [(_, a), (_, b)] => Some(touch_distance(*a, *b)),
            _ => None,
        }
    }

    /// Drag in physical pixels -> yaw/pitch, turned by the scale factor once. Exposed for tests.
    pub fn apply_drag(&self, camera: &mut OrbitCamera, dx_px: f32, dy_px: f32) {
        let deg_per_px = self.rotate_speed_deg_per_px / self.scale_factor as f32;
        camera.yaw_deg += dx_px * deg_per_px;
        camera.pitch_deg = (camera.pitch_deg + dy_px * deg_per_px).clamp(-89.0, 89.0);
    }

    /// Moves the target with the fingers' midpoint, `dx_px` right and `dy_px` down in physical pixels, so the scene follows them.
    pub fn apply_pan(&self, camera: &mut OrbitCamera, dx_px: f32, dy_px: f32) {
        let forward = (camera.target - camera.eye()).normalize_or_zero();
        let right = forward.cross(glam::Vec3::Y).normalize_or_zero();
        let up = right.cross(forward);
        let world_per_px = camera.radius * PAN_RADII_PER_POINT / self.scale_factor as f32;
        let shift = (up * dy_px - right * dx_px) * world_per_px;
        if shift.is_finite() {
            camera.target += shift;
        }
    }

    /// Positive amount zooms in, each unit by `zoom_step`. Exposed for tests.
    pub fn apply_zoom(&self, camera: &mut OrbitCamera, amount: f32) {
        // A power, not `1 - amount * step`: that hit zero at ten notches, and in-then-out drifted.
        let factor = (1.0 - self.zoom_step).max(f32::MIN_POSITIVE).powf(amount);
        if factor.is_finite() {
            camera.radius = self.clamp_radius(camera.radius * factor);
        }
    }

    /// Pinch zoom by the inverse separation ratio, so out-and-back returns to the start radius.
    pub fn apply_pinch(
        &self,
        camera: &mut OrbitCamera,
        previous_distance: f32,
        current_distance: f32,
    ) {
        if previous_distance.is_nan()
            || previous_distance <= 0.0
            || current_distance.is_nan()
            || current_distance <= 0.0
        {
            return;
        }
        camera.radius = self.clamp_radius(camera.radius * (previous_distance / current_distance));
    }

    /// `radius` within [`Self::radius_range`], or the default range while that is not a positive interval.
    fn clamp_radius(&self, radius: f32) -> f32 {
        let (low, high) = self.radius_range;
        let (low, high) = if low > 0.0 && low <= high && high.is_finite() {
            (low, high)
        } else {
            DEFAULT_RADIUS_RANGE
        };
        radius.clamp(low, high)
    }
}

fn touch_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::dpi::PhysicalPosition;
    use winit::event::DeviceId;

    fn cursor_moved(x: f64, y: f64) -> WindowEvent {
        WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: PhysicalPosition::new(x, y),
        }
    }

    fn left_button(state: ElementState) -> WindowEvent {
        WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        }
    }

    #[test]
    fn losing_focus_ends_a_drag() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();

        controller.handle_event(&left_button(ElementState::Pressed), &mut camera);
        controller.handle_event(&cursor_moved(100.0, 100.0), &mut camera);
        controller.handle_event(&cursor_moved(140.0, 100.0), &mut camera);
        let yaw_before_focus_loss = camera.yaw_deg;

        controller.handle_event(&WindowEvent::Focused(false), &mut camera);
        controller.handle_event(&cursor_moved(400.0, 100.0), &mut camera);

        assert_eq!(
            camera.yaw_deg, yaw_before_focus_loss,
            "a move after losing focus must not keep orbiting the camera"
        );
    }

    #[test]
    fn a_consumed_move_does_not_become_a_delta_when_the_cursor_returns() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();

        controller.handle_event(&left_button(ElementState::Pressed), &mut camera);
        controller.handle_event(&cursor_moved(100.0, 100.0), &mut camera);
        let yaw_before = camera.yaw_deg;

        // The overlay swallows this move (e.g. a panel was hovered).
        controller.note_consumed_event(&cursor_moved(400.0, 100.0));
        controller.handle_event(&cursor_moved(410.0, 100.0), &mut camera);

        let expected_delta = 10.0 * controller.rotate_speed_deg_per_px;
        assert!(
            (camera.yaw_deg - yaw_before - expected_delta).abs() < 1e-3,
            "expected a 10px delta ({expected_delta} deg), got {}",
            camera.yaw_deg - yaw_before
        );
    }

    #[test]
    fn one_finger_drag_orbits() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        let start_yaw = camera.yaw_deg;

        controller.handle_touch(1, TouchPhase::Started, (100.0, 100.0), &mut camera);
        let moved = controller.handle_touch(1, TouchPhase::Moved, (140.0, 100.0), &mut camera);

        assert!(
            moved,
            "a one-finger move must report that the camera changed"
        );
        assert!(
            camera.yaw_deg > start_yaw,
            "dragging right should increase yaw"
        );
        assert!(!controller.auto_orbit, "touching must stop the idle spin");
    }

    #[test]
    fn a_second_finger_does_not_jump_the_camera() {
        // The new finger's absolute position must not become a drag delta.
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();

        controller.handle_touch(1, TouchPhase::Started, (100.0, 100.0), &mut camera);
        controller.handle_touch(1, TouchPhase::Moved, (110.0, 100.0), &mut camera);
        let yaw_before = camera.yaw_deg;
        let radius_before = camera.radius;

        controller.handle_touch(2, TouchPhase::Started, (700.0, 500.0), &mut camera);

        assert_eq!(
            camera.yaw_deg, yaw_before,
            "a finger landing must not rotate the camera"
        );
        assert_eq!(
            camera.radius, radius_before,
            "a finger landing must not zoom the camera"
        );
    }

    #[test]
    fn pinching_apart_zooms_in_and_together_zooms_out() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera {
            radius: 10.0,
            ..OrbitCamera::default()
        };

        controller.handle_touch(1, TouchPhase::Started, (100.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Started, (200.0, 300.0), &mut camera);
        // First move only establishes the baseline distance.
        controller.handle_touch(2, TouchPhase::Moved, (200.0, 300.0), &mut camera);
        let baseline = camera.radius;

        // Fingers apart: 100px -> 300px.
        controller.handle_touch(2, TouchPhase::Moved, (400.0, 300.0), &mut camera);
        assert!(
            camera.radius < baseline,
            "spreading fingers must zoom in (smaller radius)"
        );

        // And back together.
        let after_spread = camera.radius;
        controller.handle_touch(2, TouchPhase::Moved, (200.0, 300.0), &mut camera);
        assert!(
            camera.radius > after_spread,
            "pinching in must zoom out (larger radius)"
        );
    }

    #[test]
    fn pinch_is_reversible() {
        // Out and back must return to the start, or repeated gestures drift.
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera {
            radius: 10.0,
            ..OrbitCamera::default()
        };

        controller.handle_touch(1, TouchPhase::Started, (100.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Started, (200.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Moved, (200.0, 300.0), &mut camera);
        let start = camera.radius;

        controller.handle_touch(2, TouchPhase::Moved, (500.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Moved, (200.0, 300.0), &mut camera);

        assert!(
            (camera.radius - start).abs() < 1e-3,
            "pinch out and back should return to {start}, got {}",
            camera.radius
        );
    }

    #[test]
    fn two_fingers_dragged_together_pan_and_keep_the_radius_and_the_view() {
        let mut controller = OrbitController::default();
        controller.set_scale_factor(3.0);
        let mut camera = OrbitCamera {
            radius: 10.0,
            yaw_deg: 90.0,
            pitch_deg: 0.0,
            ..OrbitCamera::default()
        };
        controller.handle_touch(1, TouchPhase::Started, (300.0, 600.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Started, (600.0, 600.0), &mut camera);
        // Both fingers 180 physical pixels down in six moves each: the midpoint travels 60 logical pixels.
        for step in 1..=6 {
            let y = 600.0 + 30.0 * f64::from(step);
            controller.handle_touch(1, TouchPhase::Moved, (300.0, y), &mut camera);
            controller.handle_touch(2, TouchPhase::Moved, (600.0, y), &mut camera);
        }
        assert!(
            (camera.radius - 10.0).abs() < 1e-4,
            "an unchanged spread must not zoom"
        );
        assert_eq!((camera.yaw_deg, camera.pitch_deg), (90.0, 0.0));
        // Looking down -Z at the horizon: fingers down drag the scene down, so the target climbs.
        let expected = 60.0 * 10.0 * PAN_RADII_PER_POINT;
        assert!(camera.target.x.abs() < 1e-5 && camera.target.z.abs() < 1e-5);
        // Each finger's move swings the spread and the radius a little until the other follows.
        assert!(
            (camera.target.y / expected - 1.0).abs() < 0.02,
            "{:?}",
            camera.target
        );
        // Sideways, to the right: the scene follows, so the target moves left, against the view's right, +X.
        controller.handle_touch(1, TouchPhase::Moved, (330.0, 780.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Moved, (630.0, 780.0), &mut camera);
        assert!(camera.target.x < -0.01, "{:?}", camera.target);
        assert!((camera.radius - 10.0).abs() < 1e-4);
    }

    #[test]
    fn one_finger_never_pans() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        controller.handle_touch(1, TouchPhase::Started, (100.0, 100.0), &mut camera);
        controller.handle_touch(1, TouchPhase::Moved, (180.0, 160.0), &mut camera);
        assert_eq!(camera.target, glam::Vec3::ZERO);
    }

    #[test]
    fn lifting_one_finger_of_two_does_not_jump() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera {
            radius: 10.0,
            ..OrbitCamera::default()
        };

        controller.handle_touch(1, TouchPhase::Started, (100.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Started, (300.0, 300.0), &mut camera);
        controller.handle_touch(2, TouchPhase::Moved, (300.0, 300.0), &mut camera);

        controller.handle_touch(2, TouchPhase::Ended, (300.0, 300.0), &mut camera);
        let radius_after_lift = camera.radius;
        let yaw_after_lift = camera.yaw_deg;

        // The remaining finger must orbit from its own last position.
        controller.handle_touch(1, TouchPhase::Moved, (110.0, 300.0), &mut camera);

        assert_eq!(
            camera.radius, radius_after_lift,
            "lifting a finger must not zoom"
        );
        let yaw_delta = (camera.yaw_deg - yaw_after_lift).abs();
        assert!(
            yaw_delta < 5.0,
            "one finger moving 10px should not swing yaw by {yaw_delta} degrees"
        );
    }

    fn touch(id: u64, phase: TouchPhase, x: f64) -> WindowEvent {
        WindowEvent::Touch(winit::event::Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: PhysicalPosition::new(x, 300.0),
            force: None,
            id,
        })
    }

    #[test]
    fn a_finger_lifted_on_the_overlay_leaves_no_ghost_behind() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        controller.handle_event(&touch(1, TouchPhase::Started, 100.0), &mut camera);
        // The press landed on a panel, so egui consumed the lift.
        controller.note_consumed_event(&touch(1, TouchPhase::Ended, 100.0));
        let (yaw, radius) = (camera.yaw_deg, camera.radius);
        controller.handle_event(&touch(2, TouchPhase::Started, 400.0), &mut camera);
        controller.handle_event(&touch(2, TouchPhase::Moved, 440.0), &mut camera);
        assert!(camera.yaw_deg > yaw, "one finger must orbit");
        assert_eq!(camera.radius, radius, "one finger must not pinch");
    }

    #[test]
    fn a_consumed_move_and_lost_focus_leave_no_finger_behind() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera {
            radius: 10.0,
            ..OrbitCamera::default()
        };
        controller.handle_event(&touch(1, TouchPhase::Started, 100.0), &mut camera);
        controller.handle_event(&touch(2, TouchPhase::Started, 200.0), &mut camera);
        controller.handle_event(&touch(2, TouchPhase::Moved, 200.0), &mut camera);
        // egui swallows finger 2's travel; the next pinch must start from where it went.
        controller.note_consumed_event(&touch(2, TouchPhase::Moved, 500.0));
        controller.handle_event(&touch(2, TouchPhase::Moved, 500.0), &mut camera);
        assert_eq!(camera.radius, 10.0, "swallowed travel must not zoom");
        controller.note_consumed_event(&WindowEvent::Focused(false));
        let yaw = camera.yaw_deg;
        controller.handle_event(&touch(3, TouchPhase::Started, 100.0), &mut camera);
        controller.handle_event(&touch(3, TouchPhase::Moved, 140.0), &mut camera);
        assert!(camera.yaw_deg > yaw, "both fingers went with the focus");
        assert_eq!(camera.radius, 10.0);
    }

    #[test]
    fn a_move_for_an_unknown_finger_is_ignored() {
        // Happens after Cancelled, or if the first event of a session is lost.
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        let yaw = camera.yaw_deg;

        let moved = controller.handle_touch(9, TouchPhase::Moved, (800.0, 600.0), &mut camera);

        assert!(!moved);
        assert_eq!(
            camera.yaw_deg, yaw,
            "an unknown finger must not move the camera"
        );
    }

    #[test]
    fn cancelled_touches_are_forgotten() {
        let mut controller = OrbitController::default();
        let mut camera = OrbitCamera::default();

        controller.handle_touch(1, TouchPhase::Started, (100.0, 100.0), &mut camera);
        controller.handle_touch(1, TouchPhase::Cancelled, (100.0, 100.0), &mut camera);
        let yaw = camera.yaw_deg;

        let moved = controller.handle_touch(1, TouchPhase::Moved, (500.0, 100.0), &mut camera);

        assert!(!moved, "a cancelled finger must not keep orbiting");
        assert_eq!(camera.yaw_deg, yaw);
    }

    #[test]
    fn drag_rotates_and_clamps_pitch() {
        let controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        let yaw0 = camera.yaw_deg;

        controller.apply_drag(&mut camera, 40.0, 0.0);
        assert!((camera.yaw_deg - yaw0 - 10.0).abs() < 1e-4);

        controller.apply_drag(&mut camera, 0.0, 100000.0);
        assert!((camera.pitch_deg - 89.0).abs() < 1e-4);
    }

    #[test]
    fn a_large_wheel_delta_zooms_in_proportion_and_reverses_exactly() {
        // A 300 CSS-px flick at devicePixelRatio 2 arrives as one 600 px event: 10 notches.
        let controller = OrbitController::default();
        let mut camera = OrbitCamera {
            radius: 100.0,
            ..OrbitCamera::default()
        };
        controller.apply_zoom(&mut camera, 12.0);
        let expected = 100.0 * 0.9f32.powi(12);
        assert!(
            (camera.radius - expected).abs() < 1e-3,
            "12 notches must zoom to {expected}, got {}",
            camera.radius
        );
        for amount in [0.5, 3.0, 15.0] {
            let mut camera = OrbitCamera {
                radius: 50.0,
                ..OrbitCamera::default()
            };
            controller.apply_zoom(&mut camera, amount);
            controller.apply_zoom(&mut camera, -amount);
            assert!(
                (camera.radius - 50.0).abs() < 1e-3,
                "zooming {amount} in and out must return to 50, got {}",
                camera.radius
            );
        }
    }

    #[test]
    fn zoom_scales_radius_and_clamps() {
        let controller = OrbitController::default();
        let mut camera = OrbitCamera::default();
        let r0 = camera.radius;

        controller.apply_zoom(&mut camera, 1.0);
        assert!(camera.radius < r0);

        for _ in 0..200 {
            controller.apply_zoom(&mut camera, 1.0);
        }
        assert!(camera.radius >= 0.2);
    }

    fn wheel(delta: MouseScrollDelta) -> WindowEvent {
        WindowEvent::MouseWheel {
            device_id: DeviceId::dummy(),
            delta,
            phase: TouchPhase::Moved,
        }
    }

    #[test]
    fn an_orbit_drag_turns_as_far_per_logical_pixel_at_every_scale() {
        let turn = |scale: f64, physical_px: f32| {
            let mut controller = OrbitController::default();
            controller.set_scale_factor(scale);
            let mut camera = OrbitCamera::default();
            let yaw = camera.yaw_deg;
            controller.apply_drag(&mut camera, physical_px, 0.0);
            camera.yaw_deg - yaw
        };
        assert_eq!(turn(1.0, 40.0), 10.0);
        assert_eq!(turn(2.0, 80.0), 10.0);
        assert!((turn(1.5, 60.0) - 10.0).abs() < 1e-4);
        assert_eq!(turn(0.0, 40.0), 10.0, "a bogus scale falls back to 100 %");
        assert_eq!(turn(f64::NAN, 40.0), 10.0);
    }

    #[test]
    fn a_wheel_scroll_zooms_as_far_per_logical_pixel_at_every_scale() {
        // Pixel deltas are physical: at devicePixelRatio 2 one Chrome notch used to zoom two notches.
        for scale in [1.0, 1.5, 2.0, 3.0] {
            let mut controller = OrbitController::default();
            controller.set_scale_factor(scale);
            let mut camera = OrbitCamera {
                radius: 100.0,
                ..OrbitCamera::default()
            };
            let notch = PhysicalPosition::new(0.0, WHEEL_POINTS_PER_NOTCH * scale);
            controller.handle_event(&wheel(MouseScrollDelta::PixelDelta(notch)), &mut camera);
            assert!(
                (camera.radius - 90.0).abs() < 1e-3,
                "scale {scale}: {}",
                camera.radius
            );
            controller.handle_event(&wheel(MouseScrollDelta::LineDelta(0.0, -1.0)), &mut camera);
            assert!(
                (camera.radius - 100.0).abs() < 1e-3,
                "a line notch is one notch at scale {scale}: {}",
                camera.radius
            );
        }
    }

    #[test]
    fn each_pixel_delta_is_scaled_once() {
        // The host hands over only the window's scale: a rate it divided as well would halve every drag.
        let mut controller = OrbitController::default();
        controller.set_scale_factor(2.0);
        let mut camera = OrbitCamera {
            radius: 100.0,
            ..OrbitCamera::default()
        };
        let yaw = camera.yaw_deg;
        controller.handle_event(&left_button(ElementState::Pressed), &mut camera);
        controller.handle_event(&cursor_moved(100.0, 100.0), &mut camera);
        controller.handle_event(&cursor_moved(180.0, 100.0), &mut camera);
        let turned = camera.yaw_deg - yaw;
        assert!(
            (turned - 10.0).abs() < 1e-4,
            "80 px at 200 % are 40 points: {turned}"
        );
        controller.handle_event(&left_button(ElementState::Released), &mut camera);
        controller.handle_touch(1, TouchPhase::Started, (100.0, 100.0), &mut camera);
        controller.handle_touch(1, TouchPhase::Moved, (180.0, 100.0), &mut camera);
        let turned = camera.yaw_deg - yaw;
        assert!(
            (turned - 20.0).abs() < 1e-4,
            "a finger turns as the pointer: {turned}"
        );
        let notch = PhysicalPosition::new(0.0, 120.0);
        controller.handle_event(&wheel(MouseScrollDelta::PixelDelta(notch)), &mut camera);
        assert!(
            (camera.radius - 90.0).abs() < 1e-3,
            "120 px at 200 % are one notch: {}",
            camera.radius
        );
    }

    #[test]
    fn the_wheel_and_a_pinch_keep_to_the_radius_range() {
        let controller = OrbitController {
            radius_range: (2.0, 20_000.0),
            ..OrbitController::default()
        };
        let mut camera = OrbitCamera {
            radius: 15_000.0,
            ..OrbitCamera::default()
        };
        controller.apply_zoom(&mut camera, 1.0);
        assert!((camera.radius - 13_500.0).abs() < 0.1, "{}", camera.radius);
        controller.apply_zoom(&mut camera, -100.0);
        assert_eq!(camera.radius, 20_000.0);
        controller.apply_pinch(&mut camera, 100.0, 1e9);
        assert_eq!(camera.radius, 2.0);
        // Not a positive interval: the default range, where `f32::clamp` would panic or pass NaN on.
        for range in [
            (5.0, 1.0),
            (f32::NAN, 10.0),
            (0.0, 10.0),
            (1.0, f32::INFINITY),
        ] {
            let controller = OrbitController {
                radius_range: range,
                ..OrbitController::default()
            };
            let mut camera = OrbitCamera {
                radius: 1000.0,
                ..OrbitCamera::default()
            };
            controller.apply_zoom(&mut camera, 0.0);
            assert_eq!(camera.radius, DEFAULT_RADIUS_RANGE.1, "{range:?}");
        }
    }
}
