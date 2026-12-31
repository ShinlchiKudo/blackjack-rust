//! The five betting chips and the two special ones share one mesh and use different textures.

mod motion;
pub mod settling;
pub mod special;
pub mod stakes;

use loadoutlab_engine::glam::{Mat4, Vec2, Vec3};
use loadoutlab_engine::{Engine, MeshId, Object, Pose, TextureId, Thing};
pub(crate) use motion::FLIGHT;
use motion::{Motion, State};

use crate::chip_tray;
use crate::playback::Playback;
use crate::light;
use crate::{assets, layout};

pub const RADIUS: f32 = 0.020;
pub const HEIGHT: f32 = 0.0034;
const TOLERANCE: f32 = 0.001;
const LIFT: f32 = 0.002;

/// The faces of the special chips come after those of the five bets.
pub(crate) const GOLD: usize = 5;
const PURPLE: usize = 6;

/// The number of the gold chip among the chips to choose from, after the bets 1 to 5.
pub(super) const ALL_IN: usize = GOLD + 1;

/// How many colors there are: the five bets, gold and purple.
pub const COLORS: usize = PURPLE + 1;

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

/// The chip the player chooses for the next bet: one of the five, or the gold one. The gold
/// chip moves by itself (see `SpecialChip`), so there are only five motions here.
pub(super) struct Selection {
    slot: Option<usize>,
    motions: [Motion; 5],
    /// True during a round: the chosen chip lies on the oval, the others are out of sight.
    pub(super) in_round: bool,
    /// How fast the chips go over the table: 1.0 is normal.
    pub(super) speed: f32,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            slot: None,
            motions: std::array::from_fn(|i| Motion::resting(i, false)),
            in_round: false,
            speed: 1.0,
        }
    }
}

impl Selection {
    /// All five lie ready and none is chosen, as in the main menu. After a round they slide in.
    pub(super) fn rest(&mut self) {
        self.slot = None;
        self.in_round = false;
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
        self.motions = std::array::from_fn(Motion::away);
    }

    fn update(&mut self, hover: Option<Target>, seconds: f32) {
        for (i, motion) in self.motions.iter_mut().enumerate() {
            // Choosing a chip always feels the same; only its ways over the table follow the
            // speed of the game.
            let travels = self.in_round || motion.is_traveling();
            let seconds = if travels {
                seconds * self.speed
            } else {
                seconds
            };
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

    /// No chip is chosen and all five stay away: an all-in is not one of their bets.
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

    /// Chooses the chip to the right or to the left. The gold one lies between the black and
    /// the white one.
    pub(super) fn cycle(&mut self, right: bool) {
        self.slot = Some(match (self.slot, right) {
            (None, true) => 0,
            (None, false) => GOLD,
            (Some(i), true) => (i + 1) % ALL_IN,
            (Some(i), false) => (i + GOLD) % ALL_IN,
        });
    }

    /// Chooses the gold chip.
    pub(super) fn choose_all_in(&mut self) {
        self.slot = Some(GOLD);
    }

    /// True while the gold chip is chosen.
    pub(super) fn is_all_in(&self) -> bool {
        self.slot == Some(GOLD)
    }

    /// The number of the chosen chip: a bet from 1 to 5, or `ALL_IN`.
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

    /// The bet is accepted. It stays the choice even if the player later doubles or splits.
    pub(super) fn place(&mut self, number: usize) {
        self.slot = Some(number - 1);
        self.in_round = true;
    }

    /// The chips of the round take over once the chosen one has landed on the oval. It waits
    /// out of sight with the others and slides in with them for the next bet.
    pub(super) fn hand_over(&mut self) {
        self.motions = std::array::from_fn(Motion::away);
    }
}

pub struct Chips {
    pub(super) selection: Selection,
    mesh: MeshId,
    faces: [TextureId; COLORS],

    /// The flat shape every number is printed on.
    value_mesh: MeshId,
    /// One local text object per distinct number.
    values: std::collections::HashMap<String, Object>,
}

impl Chips {
    /// Loads the chip faces: the five bets in ascending order, then gold and purple.
    pub fn load(engine: &mut Engine) -> Self {
        // Two identical halves meet at the center, with both recessed faces outward.
        let mesh = engine.rounded_disc("chip face", RADIUS, HEIGHT * 0.5);
        let names = ["white", "red", "green", "blue", "black", "gold", "purple"];
        let faces = names.map(|name| {
            let path = assets::path(&format!("chips/{name}.png"));
            engine
                .load_texture(&path)
                .unwrap_or_else(|error| panic!("could not load {}: {error}", path.display()))
        });
        for face in faces {
            engine.set_shine(face, light::CHIP_SHINE);
        }
        let mut chips = Self {
            selection: Selection::default(),
            mesh,
            faces,
            value_mesh: engine.rectangle("bet value", 1.0, 1.0, [1.0; 3]),
            values: std::collections::HashMap::new(),
        };
        // The words and the numbers of every normal bet are ready before the first round.
        let words = [GOLD, PURPLE].map(|slot| word(slot).to_string());
        for text in amounts().map(|amount| amount.to_string()).chain(words) {
            chips.value(engine, text);
        }
        chips
    }

    /// The number or the word on a chip. Each one is built only once; the numbers of an all-in
    /// can be anything, so they are built when they are needed.
    fn value(&mut self, engine: &mut Engine, text: String) -> Object {
        if let Some(&value) = self.values.get(&text) {
            return value;
        }
        let (texture, aspect) = engine
            .text_texture(&text, [70, 39, 24])
            .expect("load the font before the bet values");
        let height = value_height(&text, aspect);
        let size = Vec3::new(height * aspect, 1.0, height);
        // The recess is 40% of the bevel depth (18% of the half-height).
        let face = HEIGHT * 0.5 * (1.0 - 0.18 * 0.4);
        let lift = Mat4::from_translation(Vec3::Y * (face + 0.0001));
        let value = Object {
            mesh: self.value_mesh,
            texture,
            transform: lift * Mat4::from_scale(size),
            thing: None,
        };
        self.values.insert(text, value);
        value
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
    pub(super) fn draw(&mut self, engine: &mut Engine, bets: [u32; 5]) {
        for (slot, bet) in bets.into_iter().enumerate() {
            let pose = self.selection.motions[slot].pose;
            self.draw_chip(engine, slot, Some(bet), pose, ("chip", slot));
        }
    }

    /// Draws the chips of the round: the bets, those of the settled hands in the same color,
    /// and the two special chips with everything the dealer pays for them.
    pub(super) fn draw_round(&mut self, engine: &mut Engine, bets: [u32; 5], playback: &Playback) {
        let slot = playback.color;
        for (i, pose) in playback.stakes.poses().enumerate() {
            self.draw_chip(engine, slot, Some(bets[slot]), pose, ("bet", i));
        }
        for (i, chip) in playback.settled.iter().enumerate() {
            if let Some(pose) = chip.pose() {
                let amount = chip.paid.unwrap_or(bets[slot]);
                self.draw_chip(engine, slot, Some(amount), pose, ("settled", i));
            }
        }
        let specials = [
            (GOLD, "gold", &playback.gold),
            (PURPLE, "purple", &playback.purple),
        ];
        for (slot, name, special) in specials {
            for (i, amount, pose) in special.chips() {
                self.draw_chip(engine, slot, amount, pose, (name, i));
            }
        }
    }

    /// The artwork of a color, also for the edges of the chips in the dealer's tray.
    pub fn face(&self, color: usize) -> TextureId {
        self.faces[color]
    }

    /// A chip without a number, as it stands in the dealer's tray.
    pub fn blank(&self, color: usize, pose: Pose) -> [Object; 2] {
        motion::faces(pose).map(|transform| Object {
            mesh: self.mesh,
            texture: self.faces[color],
            transform,
            thing: None,
        })
    }

    /// One chip with the artwork of `slot` and its amount on both sides. A special chip that is
    /// no bet has none and shows its word. `thing` tells the engine which chip this is.
    fn draw_chip(
        &mut self,
        engine: &mut Engine,
        slot: usize,
        amount: Option<u32>,
        pose: Pose,
        thing: Thing,
    ) {
        let text = amount.map_or_else(|| word(slot).to_string(), |amount| number(slot, amount));
        let value = self.value(engine, text);
        let size = chip_tray::number_size(pose);
        for transform in motion::faces(pose) {
            engine.objects.push(Object {
                mesh: self.mesh,
                texture: self.faces[slot],
                transform,
                thing: Some(thing),
            });
            if size > 0.0 {
                let flat = Vec3::new(size, 1.0, size);
                engine.objects.push(Object {
                    transform: transform * value.transform * Mat4::from_scale(flat),
                    ..value
                });
            }
        }
    }
}

/// What stands on a special chip while it lies ready. The word is the same in every language.
fn word(slot: usize) -> &'static str {
    if slot == GOLD { "All-in" } else { "Insurance" }
}

/// What stands on a bet. From 10 000 on the gold one shows only the full thousands ("12k").
fn number(slot: usize, amount: u32) -> String {
    if slot == GOLD && amount >= 10_000 {
        format!("{}k", amount / 1000)
    } else {
        amount.to_string()
    }
}

/// Every amount on the chips of a normal bet: the bets, and what the dealer pays for them.
/// Insurance costs half a bet and pays a whole one, so its numbers are among them.
fn amounts() -> impl Iterator<Item = u32> {
    use blackjack::table;

    // Half of a bet comes back on a surrender, 3:2 is a Blackjack, and a won double pays twice.
    (1..=table::COUNT)
        .flat_map(table::bets)
        .flat_map(|bet| [bet, bet / 2, bet * 3 / 2, bet * 2])
}

/// Leave an extra half millimeter on each side of values with four digits. A word is long and
/// low, so it may come closer to the edge.
fn value_height(text: &str, aspect: f32) -> f32 {
    let is_word = text.starts_with(|c: char| c.is_alphabetic());
    let diameter = match text.len() {
        _ if is_word => 0.0205,
        4.. => 0.018,
        _ => 0.019,
    };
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
    fn only_the_ways_over_the_table_follow_the_speed() {
        let has_landed = |speed| {
            let mut s = Selection {
                speed,
                ..Selection::default()
            };
            s.place(3);
            s.update(None, 0.0);
            s.update(None, FLIGHT * 0.6);
            let pose = s.motions[2].pose;
            s.finish();
            pose == s.motions[2].pose
        };
        // It lands after `FLIGHT`, or twice as early.
        assert!(!has_landed(1.0) && has_landed(2.0));
        let lifted = |speed| {
            let mut s = Selection {
                speed,
                ..Selection::default()
            };
            s.update(Some(Target::Chip(2)), 0.03);
            s.motions[2].pose
        };
        assert_eq!(lifted(1.0), lifted(3.0));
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
        // The gold chip lies between the black and the white one.
        s.cycle(false);
        assert_eq!(s.confirmed(), Some(ALL_IN));
        s.cycle(true);
        assert_eq!(s.confirmed(), Some(1));
        s.cycle(false);
        assert_eq!(s.confirmed(), Some(ALL_IN));
        s.cycle(false);
        assert_eq!(s.confirmed(), Some(5));
        s.cycle(true);
        assert_eq!(s.confirmed(), Some(ALL_IN));
        s.clear();
        s.cycle(true);
        assert_eq!(s.confirmed(), Some(1));
    }

    #[test]
    fn the_gold_chip_is_chosen_like_the_five() {
        let mut s = Selection::default();
        s.click(Target::Chip(2));
        assert_eq!(s.click(Target::Chip(GOLD)), None);
        assert!(s.is_all_in());
        // The other chip lies down again.
        s.finish();
        for (i, m) in s.motions.iter().enumerate() {
            assert_eq!(m.pose, Motion::resting(i, false).pose);
        }
        assert_eq!(s.click(Target::Chip(GOLD)), Some(ALL_IN));
        assert_eq!(s.click(Target::Oval), Some(ALL_IN));
        s.click(Target::Cloth);
        assert!(!s.is_all_in() && s.confirmed().is_none());
        s.choose_all_in();
        assert_eq!(s.click(Target::Chip(0)), None);
        assert_eq!(s.confirmed(), Some(1));
    }

    #[test]
    fn an_all_in_preselects_nothing() {
        let mut s = Selection::default();
        s.choose_all_in();
        s.sit_out();
        s.preselect(1, 2000);
        assert_eq!(s.confirmed(), None);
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
        for (bet, diameter) in [("900", 0.019), ("1000", 0.018), ("3000", 0.018)] {
            let diagonal = value_height(bet, aspect) * aspect.hypot(1.0);
            assert!((diagonal - diameter).abs() < 1e-6);
        }
        assert_eq!(value_height("20", 1.5), 0.008);
        // The words stay on the flat middle of the chip, which is 22 mm wide.
        for slot in [GOLD, PURPLE] {
            let diagonal = value_height(word(slot), aspect) * aspect.hypot(1.0);
            assert!((diagonal - 0.0205).abs() < 1e-6);
        }
    }

    #[test]
    fn only_the_gold_chip_shortens_thousands() {
        for (amount, text) in [
            (15, "15"),
            (9_999, "9999"),
            (10_000, "10k"),
            (10_999, "10k"),
            (12_700, "12k"),
            (123_456, "123k"),
        ] {
            assert_eq!(number(GOLD, amount), text);
            assert_eq!(number(0, amount), amount.to_string());
        }
    }
}
