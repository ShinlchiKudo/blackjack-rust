//! The five betting chips share one mesh and use different textures.

use loadoutlab_engine::glam::Mat4;
use loadoutlab_engine::{Engine, MeshId, Object, TextureId};

use crate::{assets, layout};

pub struct Chips {
    mesh: MeshId,
    faces: [TextureId; 5],

    /// One local text object per distinct bet amount.
    values: std::collections::HashMap<u32, Object>,
}

impl Chips {
    /// Loads the chip faces in ascending bet order.
    pub fn load(engine: &mut Engine) -> Self {
        let mesh = engine.rounded_disc("bet chip", 0.020, 0.0034);
        let faces = ["white", "red", "green", "blue", "black"].map(|name| {
            let path = assets::path(&format!("chips/{name}.png"));
            engine
                .load_texture(&path)
                .unwrap_or_else(|error| panic!("could not load {}: {error}", path.display()))
        });
        Self {
            mesh,
            faces,
            values: Self::load_values(engine),
        }
    }

    /// Builds each amount once, even when several tables share it.
    fn load_values(engine: &mut Engine) -> std::collections::HashMap<u32, Object> {
        use blackjack::table;
        use loadoutlab_engine::glam::Vec3;

        let mesh = engine.rectangle("bet value", 1.0, 1.0, [1.0; 3]);
        let mut values = std::collections::HashMap::new();
        for amount in (1..=table::COUNT).flat_map(table::bets) {
            values.entry(amount).or_insert_with(|| {
                let (texture, aspect) = engine
                    .text_texture(&amount.to_string(), [70, 39, 24])
                    .expect("load the font before the bet values");

                let height = value_height(amount, aspect);
                let size = Vec3::new(height * aspect, 1.0, height);
                let lift = Mat4::from_translation(Vec3::Y * 0.0032552);
                Object {
                    mesh,
                    texture,
                    transform: lift * Mat4::from_scale(size),
                }
            });
        }
        values
    }

    /// Applies each chip's pose to its local value.
    pub fn value_objects(&self, chips: &[Object; 5], bets: [u32; 5]) -> [Object; 5] {
        std::array::from_fn(|slot| {
            let mut value = self.values[&bets[slot]];
            value.transform = chips[slot].transform * value.transform;
            value
        })
    }

    /// Places one chip in each slot of the betting arc.
    pub fn objects(&self) -> [Object; 5] {
        std::array::from_fn(|slot| Object {
            mesh: self.mesh,
            texture: self.faces[slot],
            transform: Mat4::from_translation(layout::bet_chips(slot)),
        })
    }
}

/// Leave an extra half millimeter on each side of four-digit values.
fn value_height(amount: u32, aspect: f32) -> f32 {
    let diameter = if amount >= 1000 { 0.018 } else { 0.019 };
    0.008_f32.min(diameter / aspect.hypot(1.0))
}

#[cfg(test)]
mod tests {
    use super::value_height;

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
