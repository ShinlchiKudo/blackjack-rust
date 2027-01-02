//! The mood at the table: the casino lamp, and how gold, wood and chips shine under it.

use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Light, Shadow, Shine};

/// A warm lamp above the dealer's side, a bit to the left. The middle of the table is bright, the rim gets darker.
pub const CASINO_LAMP: Light = Light {
    lamp: Vec3::new(-0.35, 0.95, -0.35),
    color: Vec3::new(0.66, 0.62, 0.54),
    room: Vec3::new(0.42, 0.41, 0.40),
    front: 0.60,
    middle: Vec2::new(0.0, 0.02),
    reach: 0.50,
    edge: 0.42,
    shadow: Shadow {
        strength: 0.85,
        lamp: 0.36,
        contact: 0.75,
        // Behind the table, too: there the dealer shadows herself.
        corner: Vec2::new(-0.80, -0.80),
        size: Vec2::new(1.60, 1.25),
    },
};

/// The gold print on the cloth: a wide flow in the coloe of the gold.
pub const GOLD_SHINE: Shine = Shine {
    strength: 0.55,
    focus: 14.0,
    metal: 1.0,
};

/// Polished wood: the frame of the table and the sign with the bet.
pub const WOOD_SHINE: Shine = Shine {
    strength: 0.10,
    focus: 40.0,
    metal: 0.3,
};

/// Glass: a bright spot in the color of the lamp.
pub const GLASS_SHINE: Shine = Shine {
    strength: 0.60,
    focus: 24.0,
    metal: 0.0,
};

/// The chips: a small, weak spot, so also the black one keeps its color.
pub const CHIP_SHINE: Shine = Shine {
    strength: 0.06,
    focus: 60.0,
    metal: 0.0,
};

/// Skin and eyes: a wide, weak glow.
pub const SKIN_SHINE: Shine = Shine {
    strength: 0.10,
    focus: 22.0,
    metal: 0.0,
};

/// Satin and hair: a wide, soft glow, partly in their own color.
pub const SATIN_SHINE: Shine = Shine {
    strength: 0.30,
    focus: 12.0,
    metal: 0.2,
};
