//! The five betting chips share one mesh and use different textures.

mod motion;

use loadoutlab_engine::glam::{Mat4, Vec2, Vec3};
use loadoutlab_engine::{Engine, MeshId, Object, Pose, TextureId};
pub(crate) use motion::FLIGHT;
use motion::{Motion, State};

use crate::{assets, layout};

const RADIUS: f32 = 0.020;
const HEIGHT: f32 = 0.0034;
const TOLERANCE: f32 = 0.001;
const LIFT: f32 = 0.002;

#[derive(Debug, PartialEq)]
pub(super) enum Target {
    Chip(usize),
    Oval,
    Cloth,
}

fn hits_chip(bottom: Vec3, top: Vec3, center: Vec3) -> bool {
    let start = Vec2::new(bottom.x - center.x, bottom.z - center.z);
    let step = Vec2::new(top.x - bottom.x, top.z - bottom.z);
    let length_squared = step.length_squared();
    let t = if length_squared > 0.0 {
        (-start.dot(step) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (start + step * t).length_squared() <= (RADIUS + TOLERANCE).powi(2)
}

fn inside_oval(point: Vec3) -> bool {
    let offset = point - layout::BETTING_SPOT;
    let x = offset.x / (layout::BETTING_WIDTH * 0.5);
    let z = offset.z / (layout::BETTING_LENGTH * 0.5);
    x * x + z * z <= 1.0
}

/// Clip a section of the viewing ray to the two faces, then check the round edge.
/// Returning the entry distance lets the nearest moving chip win on overlap.
fn chip_entry(eye: Vec3, floor: Vec3, pose: Pose) -> Option<f32> {
    let inverse = pose.rotation.conjugate();
    let start = inverse * (eye - pose.position);
    let delta = inverse * (floor - eye);
    let half = HEIGHT * 0.5;
    let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
    if delta.y.abs() < 1e-7 {
        if start.y.abs() > half {
            return None;
        }
    } else {
        let a = (-half - start.y) / delta.y;
        let b = (half - start.y) / delta.y;
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    let origin = Vec2::new(start.x, start.z);
    let step = Vec2::new(delta.x, delta.z);
    let length = step.length_squared();
    let radius = RADIUS + TOLERANCE;
    if length < 1e-12 {
        if origin.length_squared() > radius * radius {
            return None;
        }
    } else {
        let closest = -origin.dot(step) / length;
        let remaining = radius * radius - (origin + step * closest).length_squared();
        if remaining < 0.0 {
            return None;
        }
        let span = (remaining / length).sqrt();
        enter = enter.max(closest - span);
        exit = exit.min(closest + span);
    }
    (enter <= exit).then_some(enter)
}

pub(super) struct Selection {
    slot: Option<usize>,
    motions: [Motion; 5],
    /// True during a round: the chosen chip lies on the oval, the others are out of sight.
    pub(super) in_round: bool,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            slot: None,
            motions: std::array::from_fn(|i| Motion::resting(i, false)),
            in_round: false,
        }
    }
}

impl Selection {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
        self.motions = std::array::from_fn(Motion::away);
    }

    fn update(&mut self, hover: Option<Target>, seconds: f32) {
        for (i, motion) in self.motions.iter_mut().enumerate() {
            if self.in_round {
                let chosen = self.slot == Some(i);
                let state = if chosen { State::Placed } else { State::Away };
                motion.update(i, state, seconds);
                continue;
            }
            let state = if self.slot == Some(i) {
                State::Selected
            } else if hover == Some(Target::Chip(i)) {
                State::Hover
            } else {
                State::Flat
            };
            motion.update(i, state, seconds);
        }
    }

    /// Every chip jumps to where it is going, as the cards do.
    pub(super) fn finish(&mut self) {
        self.update(None, f32::INFINITY);
    }

    /// No chip is chosen and all five stay away: the last chance is not one of their bets.
    pub(super) fn sit_out(&mut self) {
        self.slot = None;
        self.in_round = true;
    }

    fn chip_at(&self, floor: Vec3) -> Option<usize> {
        let eye = layout::CAMERA_EYE;
        let visible = self
            .motions
            .iter()
            .enumerate()
            .filter_map(|(i, m)| chip_entry(eye, floor, m.pose).map(|t| (i, t)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = visible {
            return Some(i);
        }

        // Keep each original slot clickable throughout the jump and return.
        let ray = |y| floor.lerp(eye, y / eye.y);
        let base = layout::bet_chips(0).y;
        let bottom = ray(base);
        let top = ray(base + HEIGHT + LIFT);
        (0..5).find(|&i| hits_chip(bottom, top, layout::bet_chips(i)))
    }

    pub(super) fn target_at(&self, engine: &Engine, point: Vec2) -> Option<Target> {
        if engine.label_at(point).is_some() {
            return None;
        }
        let floor = engine.point_at_height(point, 0.0)?;
        if let Some(i) = self.chip_at(floor) {
            return Some(Target::Chip(i));
        }
        if inside_oval(engine.point_at_height(point, layout::BETTING_SPOT.y)?) {
            return Some(Target::Oval);
        }
        layout::on_cloth(engine, point).then_some(Target::Cloth)
    }

    pub(super) fn cycle(&mut self, right: bool) {
        self.slot = Some(match (self.slot, right) {
            (None, true) => 0,
            (None, false) => 4,
            (Some(i), true) => (i + 1) % 5,
            (Some(i), false) => (i + 4) % 5,
        });
    }

    pub(super) fn confirmed(&self) -> Option<usize> {
        self.slot.map(|i| i + 1)
    }

    pub(super) fn click(&mut self, target: Target) -> Option<usize> {
        match target {
            Target::Chip(i) if self.slot == Some(i) => return self.confirmed(),
            Target::Chip(i) => self.slot = Some(i),
            Target::Oval => return self.confirmed(),
            Target::Cloth => self.slot = None,
        }
        None
    }

    /// The table's bets are sorted from smallest to largest.
    pub(super) fn preselect(&mut self, table: u32, balance: u32) {
        self.in_round = false;
        if let Some(last) = self.slot {
            let bets = blackjack::table::bets(table);
            self.slot = bets[..=last].iter().rposition(|&bet| bet <= balance);
        }
    }

    /// The bet is accepted. Its original stake counts even if the player later doubles or splits.
    pub(super) fn place(&mut self, number: usize) {
        self.slot = Some(number - 1);
        self.in_round = true;
    }
}

pub struct Chips {
    pub(super) selection: Selection,
    mesh: MeshId,
    faces: [TextureId; 5],

    /// One local text object per distinct bet amount.
    values: std::collections::HashMap<u32, Object>,
}

impl Chips {
    /// Loads the chip faces in ascending bet order.
    pub fn load(engine: &mut Engine) -> Self {
        // Two identical halves meet at the center, with both recessed faces outward.
        let mesh = engine.rounded_disc("chip face", RADIUS, HEIGHT * 0.5);
        let faces = ["white", "red", "green", "blue", "black"].map(|name| {
            let path = assets::path(&format!("chips/{name}.png"));
            engine
                .load_texture(&path)
                .unwrap_or_else(|error| panic!("could not load {}: {error}", path.display()))
        });
        Self {
            selection: Selection::default(),
            mesh,
            faces,
            values: Self::load_values(engine),
        }
    }

    /// Builds each amount once, even when several tables share it.
    fn load_values(engine: &mut Engine) -> std::collections::HashMap<u32, Object> {
        use blackjack::table;

        let mesh = engine.rectangle("bet value", 1.0, 1.0, [1.0; 3]);
        let mut values = std::collections::HashMap::new();
        for amount in (1..=table::COUNT).flat_map(table::bets) {
            values.entry(amount).or_insert_with(|| {
                let (texture, aspect) = engine
                    .text_texture(&amount.to_string(), [70, 39, 24])
                    .expect("load the font before the bet values");

                let height = value_height(amount, aspect);
                let size = Vec3::new(height * aspect, 1.0, height);
                // The recess is 40% of the bevel depth (18% of the half-height).
                let face = HEIGHT * 0.5 * (1.0 - 0.18 * 0.4);
                let lift = Mat4::from_translation(Vec3::Y * (face + 0.0001));
                Object {
                    mesh,
                    texture,
                    transform: lift * Mat4::from_scale(size),
                }
            });
        }
        values
    }

    /// `reacts` is false while the chips only lie there, for example behind a menu.
    pub(super) fn update(&mut self, engine: &Engine, seconds: f32, reacts: bool) {
        let hover = engine
            .mouse()
            .filter(|_| reacts)
            .and_then(|point| self.selection.target_at(engine, point));
        self.selection.update(hover, seconds);
    }

    /// Places the same artwork and upright amount on opposite sides of each chip.
    pub(super) fn draw(&self, engine: &mut Engine, bets: [u32; 5]) {
        for (slot, bet) in bets.into_iter().enumerate() {
            for transform in self.selection.motions[slot].faces() {
                engine.objects.push(Object {
                    mesh: self.mesh,
                    texture: self.faces[slot],
                    transform,
                });
                let mut value = self.values[&bet];
                value.transform = transform * value.transform;
                engine.objects.push(value);
            }
        }
    }
}

/// Leave an extra half millimeter on each side of four-digit values.
fn value_height(amount: u32, aspect: f32) -> f32 {
    let diameter = if amount >= 1000 { 0.018 } else { 0.019 };
    0.008_f32.min(diameter / aspect.hypot(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor_under(point: Vec3) -> Vec3 {
        let eye = layout::CAMERA_EYE;
        eye + (point - eye) * (eye.y / (eye.y - point.y))
    }

    #[test]
    fn hovering_lifts_and_lowers_without_selecting() {
        let mut s = Selection::default();
        let start = s.motions[2].pose;
        s.update(Some(Target::Chip(2)), 0.05);
        assert!(s.motions[2].pose.position.y > start.position.y);
        s.update(Some(Target::Chip(2)), 0.05);
        assert_eq!(s.motions[2].pose.position, start.position + Vec3::Y * LIFT);
        assert_eq!(s.confirmed(), None);
        s.update(None, 0.1);
        assert_eq!(s.motions[2].pose, start);
    }

    #[test]
    fn moving_chip_and_original_slot_confirm_throughout_spin() {
        for slot in 0..5 {
            let mut s = Selection::default();
            let original = floor_under(s.motions[slot].pose.position);
            s.click(Target::Chip(slot));
            for _ in 0..80 {
                s.update(None, 0.01);
                let current = floor_under(s.motions[slot].pose.position);
                for point in [original, current] {
                    let hit = s.chip_at(point).unwrap();
                    assert_eq!(s.click(Target::Chip(hit)), Some(slot + 1));
                }
            }
        }
    }

    #[test]
    fn switching_mid_spin_reverses_immediately_and_allows_reselection() {
        let mut s = Selection::default();
        s.cycle(true);
        s.update(None, 0.33);
        let before = s.motions[0].pose;
        s.cycle(true);
        s.update(None, 0.0);
        assert!(s.motions[0].pose.position.distance(before.position) < 1e-6);
        assert!(s.motions[0].pose.rotation.dot(before.rotation).abs() > 0.99999);
        s.update(None, 0.1);
        assert!(s.motions[0].pose.position.y < before.position.y);
        assert!(s.motions[1].pose.position.y > 0.01);
        s.click(Target::Chip(0));
        s.update(None, 0.1);
        assert_eq!(s.click(Target::Oval), Some(1));
        s.click(Target::Cloth);
        s.update(None, 0.2);
        for (i, m) in s.motions.iter().enumerate() {
            assert_eq!(m.pose, Motion::resting(i, false).pose);
        }
    }

    #[test]
    fn automatic_selection_slides_in_upright_and_stays_still() {
        let mut s = Selection::default();
        s.place(4);
        s.finish();
        s.preselect(1, 150);
        let expected = Motion::resting(2, true).pose;
        for _ in 0..50 {
            s.update(None, 0.01);
            let rotation = s.motions[2].pose.rotation;
            assert!(rotation.dot(expected.rotation).abs() > 0.99999);
        }
        assert_eq!(s.motions[2].pose, expected);
        // The chip of the last bet is back in its slot, together with the other three.
        for i in [0, 1, 3, 4] {
            assert_eq!(s.motions[i].pose, Motion::resting(i, false).pose);
        }
        s.update(Some(Target::Chip(2)), 0.32);
        assert_eq!(s.motions[2].pose, expected);
    }

    #[test]
    fn a_round_keeps_one_chip_on_the_oval_and_hides_the_others() {
        let mut s = Selection::default();
        s.place(3);
        s.finish();
        assert!(inside_oval(s.motions[2].pose.position));
        for i in [0, 1, 3, 4] {
            assert!(s.motions[i].pose.position.z > 0.25);
        }
        s.sit_out();
        s.finish();
        assert!(s.motions.iter().all(|m| m.pose.position.z > 0.25));
        assert_eq!(s.confirmed(), None);
    }

    #[test]
    fn chip_margin_and_side_are_clickable() {
        let center = Vec3::ZERO;
        let inside = Vec3::X * 0.0209;
        let outside = Vec3::X * 0.0211;
        assert!(hits_chip(inside, inside, center));
        assert!(!hits_chip(outside, outside, center));
        assert!(hits_chip(outside, inside, center));
    }

    #[test]
    fn oval_excludes_transparent_corners() {
        let center = layout::BETTING_SPOT;
        assert!(inside_oval(center));
        assert!(inside_oval(center + Vec3::Z * 0.054));
        assert!(!inside_oval(center + Vec3::new(0.029, 0.0, 0.054)));
    }

    #[test]
    fn clicking_selects_switches_confirms_and_cancels() {
        let mut s = Selection::default();
        assert_eq!(s.click(Target::Oval), None);
        assert_eq!(s.click(Target::Chip(0)), None);
        assert_eq!(s.click(Target::Chip(2)), None);
        assert_eq!(s.click(Target::Chip(2)), Some(3));
        assert_eq!(s.click(Target::Oval), Some(3));
        assert_eq!(s.click(Target::Cloth), None);
        assert_eq!(s.confirmed(), None);
    }

    #[test]
    fn arrows_wrap_in_both_directions() {
        let mut s = Selection::default();
        s.cycle(false);
        assert_eq!(s.confirmed(), Some(5));
        s.cycle(true);
        assert_eq!(s.confirmed(), Some(1));
        s.cycle(false);
        assert_eq!(s.confirmed(), Some(5));
        s.clear();
        s.cycle(true);
        assert_eq!(s.confirmed(), Some(1));
    }

    #[test]
    fn preselection_never_increases_the_stake() {
        let mut s = Selection::default();
        s.place(4);
        s.preselect(1, 1000);
        assert_eq!(s.confirmed(), Some(4));
        s.preselect(1, 150);
        assert_eq!(s.confirmed(), Some(3));
        s.preselect(1, 10);
        assert_eq!(s.confirmed(), None);
    }

    #[test]
    fn only_four_digit_bets_get_the_extra_margin() {
        let aspect = 3.0_f32;
        for (bet, diameter) in [(900, 0.019), (1000, 0.018), (3000, 0.018)] {
            let diagonal = value_height(bet, aspect) * aspect.hypot(1.0);
            assert!((diagonal - diameter).abs() < 1e-6);
        }
        assert_eq!(value_height(20, 1.5), 0.008);
    }
}
