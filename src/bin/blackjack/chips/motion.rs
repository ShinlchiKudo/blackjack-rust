//! Interruptible poses for the five chips. These never block game input.

use std::f32::consts::{FRAC_PI_2, TAU};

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

#[derive(Clone, Copy, PartialEq)]
pub(super) enum State {
    Flat,
    Hover,
    Selected,
}

fn destination(slot: usize, state: State) -> Pose {
    let base = layout::bet_chips(slot);
    let center = base + Vec3::Y * (HEIGHT / 2.0);
    match state {
        State::Flat => Pose::at(center),
        State::Hover => Pose::at(center + Vec3::Y * LIFT),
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
}

impl Motion {
    /// The back shares the front's upright axis throughout the turn.
    pub(super) fn faces(&self) -> [Mat4; 2] {
        let front = self.pose.matrix();
        [front, front * Mat4::from_rotation_z(std::f32::consts::PI)]
    }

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
            elapsed: 0.0,
            duration: 0.0,
        }
    }

    pub(super) fn update(&mut self, slot: usize, state: State, seconds: f32) {
        if self.state != state {
            // A new input replaces the remaining motion at the exact displayed pose.
            self.duration = match (self.state, state) {
                (_, State::Selected) => RISE + SPIN + SETTLE,
                (State::Selected, _) => RETURN,
                _ => HOVER,
            };
            self.from = self.pose;
            self.to = destination(slot, state);
            self.state = state;
            self.elapsed = 0.0;
        }
        self.elapsed += seconds;
        if self.elapsed >= self.duration {
            self.pose = self.to;
            return;
        }
        self.pose = if state != State::Selected {
            Pose::between(
                self.from,
                self.to,
                ease_in_out(self.elapsed / self.duration),
            )
        } else if self.elapsed < RISE {
            let t = ease_in_out(self.elapsed / RISE);
            let mut pose = Pose::between(self.from, self.to, t);
            pose.position.y += OVERSHOOT * t;
            pose
        } else {
            // A full turn has identical endpoints. Interpolate the angle explicitly
            // around the chip's own upright axis so the back reads upright too.
            let turn = ease_in_out((self.elapsed - RISE) / SPIN);
            let mut pose = self.to.turned(Quat::from_rotation_z(TAU * turn));
            pose.position.y +=
                OVERSHOOT * (1.0 - ease_in_out((self.elapsed - RISE - SPIN) / SETTLE));
            pose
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
                let face = motion.faces()[side];
                let edge = |x, z| project(face.transform_point3(Vec3::new(x, HEIGHT / 2.0, z)));
                let horizontal = edge(RADIUS, 0.0) - edge(-RADIUS, 0.0);
                let vertical = edge(0.0, -RADIUS) - edge(0.0, RADIUS);
                assert!(horizontal.y.abs() < 1e-6 && vertical.x.abs() < 1e-6);
                assert!(horizontal.x > 0.0 && vertical.y > 0.0);
                assert!((horizontal.x - vertical.y).abs() < 1e-6);
            }
            assert_eq!(motion.faces(), Motion::resting(slot, true).faces());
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
