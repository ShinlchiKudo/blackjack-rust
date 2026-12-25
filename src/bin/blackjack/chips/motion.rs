//! Interruptible poses for the five chips. These never block game input.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use loadoutlab_engine::glam::{Mat4, Quat, Vec3};
use loadoutlab_engine::{Pose, ease_in_out};

use super::{HEIGHT, LIFT, RADIUS, layout};

const CENTER_HEIGHT: f32 = 0.035;
const TOWARD_DEALER: f32 = 0.010;
/// 1 is parallel to the screen, 0 stands vertically on the table.
const CAMERA_TILT: f32 = 1.0;
const RISE: f32 = 0.20;
const SPIN: f32 = 0.45;
const SETTLE: f32 = 0.05;
const RETURN: f32 = 0.20;
const HOVER: f32 = 0.10;
const OVERSHOOT: f32 = 0.001;
/// Seconds for the flight between a slot and the oval. The cards wait for it.
pub(crate) const FLIGHT: f32 = 0.35;
/// Seconds for the other chips to slide out of the picture.
const LEAVE: f32 = 0.25;
/// Seconds for the chips to slide back in and settle.
const ARRIVE: f32 = 0.45;
/// How much higher the chip is halfway through its flight, in meters.
const ARC: f32 = 0.040;
/// How far the chip swings to the side and back during its flight: 30 degrees.
const SWING: f32 = PI / 6.0;
/// How far the chips slide towards the player until nobody can see them, in meters.
const OUT_OF_SIGHT: f32 = 0.10;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum State {
    Flat,
    Hover,
    Selected,
    Placed,
    Away,
}

/// The same pose below the lower edge of the picture, out of sight.
fn below(pose: Pose) -> Pose {
    Pose {
        position: pose.position + Vec3::Z * OUT_OF_SIGHT,
        ..pose
    }
}

/// The way between a slot and the oval: an arc with a small swing to the side and back.
fn fly(from: Pose, to: Pose, part: f32) -> Pose {
    let t = ease_in_out(part);
    let mut pose = Pose::between(from, to, t);
    // 0 at both ends and 1 halfway, so the chip starts and lands exactly in its place.
    let middle = (PI * t).sin();
    pose.position.y += ARC * middle;
    pose.rotation = Quat::from_rotation_y(SWING * middle) * pose.rotation;
    pose
}

/// The way back into the picture: slightly past the slot, then gently back.
fn arrive(from: Pose, to: Pose, part: f32) -> Pose {
    let rest = part - 1.0;
    Pose::between(from, to, 1.0 + rest * rest * (2.0 * rest + 1.0))
}

fn destination(slot: usize, state: State) -> Pose {
    let base = layout::bet_chips(slot);
    let center = base + Vec3::Y * (HEIGHT / 2.0);
    match state {
        State::Flat => Pose::at(center),
        State::Hover => Pose::at(center + Vec3::Y * LIFT),
        State::Placed => Pose::at(Vec3::new(
            layout::BETTING_SPOT.x,
            center.y,
            layout::BETTING_SPOT.z,
        )),
        State::Away => below(Pose::at(center)),
        State::Selected => {
            let position = Vec3::new(base.x, CENTER_HEIGHT, base.z - TOWARD_DEALER);
            // All five faces share the camera orientation, even at the ends of the arc.
            let eye = layout::CAMERA_EYE - layout::CAMERA_TARGET;
            let yaw = eye.x.atan2(eye.z);
            let tilt = eye.y.atan2(eye.x.hypot(eye.z)) * CAMERA_TILT;
            Pose::at(position)
                .turned(Quat::from_rotation_y(yaw))
                .turned(Quat::from_rotation_x(FRAC_PI_2 - tilt))
        }
    }
}

pub(super) struct Motion {
    pub(super) pose: Pose,
    from: Pose,
    to: Pose,
    state: State,
    elapsed: f32,
    duration: f32,
    previous: State,
}

/// Both sides of a chip. The back shares the front's upright axis throughout the turn.
pub(super) fn faces(pose: Pose) -> [Mat4; 2] {
    let front = pose.matrix();
    [front, front * Mat4::from_rotation_z(PI)]
}

impl Motion {
    /// Automatic preselection starts at the destination, without a spin.
    pub(super) fn resting(slot: usize, selected: bool) -> Self {
        let state = if selected {
            State::Selected
        } else {
            State::Flat
        };
        let pose = destination(slot, state);
        Self {
            pose,
            from: pose,
            to: pose,
            state,
            previous: state,
            elapsed: 0.0,
            duration: 0.0,
        }
    }

    /// A chip that waits out of sight and slides in with the next update.
    pub(super) fn away(slot: usize) -> Self {
        let pose = destination(slot, State::Away);
        Self {
            pose,
            from: pose,
            to: pose,
            state: State::Away,
            ..Self::resting(slot, false)
        }
    }

    /// True until the chip has reached its slot from the oval or from out of sight.
    pub(super) fn is_traveling(&self) -> bool {
        let far = |state| matches!(state, State::Away | State::Placed);
        far(self.state) || far(self.previous) && self.elapsed < self.duration
    }

    pub(super) fn update(&mut self, slot: usize, state: State, seconds: f32) {
        let state = if state == State::Hover && self.is_traveling() {
            State::Flat
        } else {
            state
        };
        if self.state != state {
            // A new input replaces the remaining motion at the exact displayed pose.
            self.duration = match (self.state, state) {
                (State::Placed, _) | (_, State::Placed) => FLIGHT,
                (_, State::Away) => LEAVE,
                (State::Away, _) => ARRIVE,
                (_, State::Selected) => RISE + SPIN + SETTLE,
                (State::Selected, _) => RETURN,
                _ => HOVER,
            };
            self.from = self.pose;
            self.to = destination(slot, state);
            if self.state == State::Away {
                self.from = below(self.to);
            }
            self.previous = self.state;
            self.state = state;
            self.elapsed = 0.0;
        }
        self.elapsed += seconds;
        if self.elapsed >= self.duration {
            self.pose = self.to;
            return;
        }
        let part = self.elapsed / self.duration;
        self.pose = match state {
            _ if self.previous == State::Placed || state == State::Placed => {
                fly(self.from, self.to, part)
            }
            _ if self.previous == State::Away => arrive(self.from, self.to, part),
            State::Selected if self.elapsed < RISE => {
                let t = ease_in_out(self.elapsed / RISE);
                let mut pose = Pose::between(self.from, self.to, t);
                pose.position.y += OVERSHOOT * t;
                pose
            }
            State::Selected => {
                // A full turn has identical endpoints. Interpolate the angle explicitly
                // around the chip's own upright axis so the back reads upright too.
                let turn = ease_in_out((self.elapsed - RISE) / SPIN);
                let mut pose = self.to.turned(Quat::from_rotation_z(TAU * turn));
                pose.position.y +=
                    OVERSHOOT * (1.0 - ease_in_out((self.elapsed - RISE - SPIN) / SETTLE));
                pose
            }
            _ => Pose::between(self.from, self.to, ease_in_out(part)),
        };

        // A return can begin edge-on. Keep the lowest point of the tilted disc clear.
        let normal = self.pose.rotation * Vec3::Y;
        let extent = RADIUS * normal.x.hypot(normal.z) + HEIGHT * 0.5 * normal.y.abs();
        self.pose.position.y = self.pose.position.y.max(layout::bet_chips(slot).y + extent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_chips_are_out_of_the_picture() {
        let eye = layout::CAMERA_EYE;
        let forward = (layout::CAMERA_TARGET - eye).normalize();
        let up = forward.cross(Vec3::Y).cross(forward).normalize();
        // The camera sees 45 degrees from top to bottom, so half of that below the middle.
        let edge = 22.5_f32.to_radians().tan();
        for slot in 0..5 {
            for state in [State::Flat, State::Selected] {
                let place = below(destination(slot, state)).matrix();
                for step in 0..32 {
                    let around = Quat::from_rotation_y(TAU * step as f32 / 32.0);
                    let rim = around * Vec3::new(RADIUS, HEIGHT / 2.0, 0.0);
                    let ray = place.transform_point3(rim) - eye;
                    assert!(ray.dot(up) / ray.dot(forward) < -edge);
                }
            }
        }
    }

    #[test]
    fn flight_starts_mid_spin_and_lands_flat_on_the_oval() {
        let mut motion = Motion::resting(4, false);
        motion.update(4, State::Selected, RISE + SPIN * 0.4);
        let start = motion.pose;
        motion.update(4, State::Placed, 0.0);
        assert!(motion.pose.position.distance(start.position) < 1e-6);
        assert!(motion.pose.rotation.dot(start.rotation).abs() > 0.99999);
        motion.update(4, State::Placed, FLIGHT / 2.0);
        assert!(motion.pose.position.y > start.position.y);
        motion.update(4, State::Placed, FLIGHT);
        assert_eq!(motion.pose, destination(4, State::Placed));
    }

    #[test]
    fn the_mouse_does_not_hurry_an_arriving_chip() {
        let (mut hovered, mut alone) = (Motion::away(2), Motion::away(2));
        for _ in 0..40 {
            hovered.update(2, State::Hover, 0.01);
            alone.update(2, State::Flat, 0.01);
            assert_eq!(hovered.pose, alone.pose);
        }
    }

    #[test]
    fn selected_faces_project_as_upright_circles_in_every_slot() {
        let eye = layout::CAMERA_EYE;
        let forward = (layout::CAMERA_TARGET - eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let project = |point: Vec3| {
            let ray = point - eye;
            loadoutlab_engine::glam::Vec2::new(ray.dot(right), ray.dot(up)) / ray.dot(forward)
        };
        for slot in 0..5 {
            let mut motion = Motion::resting(slot, false);
            for (seconds, side) in [(RISE, 0), (SPIN / 2.0, 1), (SPIN / 2.0 + SETTLE, 0)] {
                motion.update(slot, State::Selected, seconds);
                let face = faces(motion.pose)[side];
                let edge = |x, z| project(face.transform_point3(Vec3::new(x, HEIGHT / 2.0, z)));
                let horizontal = edge(RADIUS, 0.0) - edge(-RADIUS, 0.0);
                let vertical = edge(0.0, -RADIUS) - edge(0.0, RADIUS);
                assert!(horizontal.y.abs() < 1e-6 && vertical.x.abs() < 1e-6);
                assert!(horizontal.x > 0.0 && vertical.y > 0.0);
                assert!((horizontal.x - vertical.y).abs() < 1e-6);
            }
            assert_eq!(motion.pose, Motion::resting(slot, true).pose);
        }
    }

    #[test]
    fn one_turn_shows_the_upright_back_then_faces_the_camera() {
        for slot in 0..5 {
            let mut motion = Motion::resting(slot, false);
            let target = destination(slot, State::Selected);
            let normal = target.rotation * Vec3::Y;
            assert!(normal.dot((layout::CAMERA_EYE - layout::CAMERA_TARGET).normalize()) > 0.99999);
            assert!((target.position.y - 0.035).abs() < 1e-6);
            assert!((layout::bet_chips(slot).z - target.position.z - 0.010).abs() < 1e-6);

            motion.update(slot, State::Selected, RISE);
            for quarter in 1..=4 {
                motion.update(slot, State::Selected, SPIN / 4.0);
                let rotation = motion.pose.rotation;
                let facing = (rotation * Vec3::Y).dot(normal);
                assert!((rotation * Vec3::Z).dot(target.rotation * Vec3::Z) > 0.99999);
                match quarter {
                    1 | 3 => assert!(facing.abs() < 0.7),
                    2 => assert!(facing < -0.99999),
                    _ => assert!(facing > 0.99999),
                }
            }
            motion.update(slot, State::Selected, SETTLE + 1e-6);
            assert_eq!(motion.pose, target);
        }
    }

    #[test]
    fn interrupted_returns_never_cut_through_the_table() {
        for frame in 1..70 {
            let mut motion = Motion::resting(0, false);
            motion.update(0, State::Selected, frame as f32 * 0.01);
            for _ in 0..20 {
                motion.update(0, State::Flat, 0.01);
                let axis = motion.pose.rotation * Vec3::Y;
                let bottom = motion.pose.position.y
                    - RADIUS * axis.x.hypot(axis.z)
                    - HEIGHT * 0.5 * axis.y.abs();
                assert!(bottom > 0.0);
            }
        }
    }
}
