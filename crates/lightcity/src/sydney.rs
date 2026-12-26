//! What `cityart`'s baked Sydney holds, so a game builds collision for the
//! same buildings the model draws, and draws the rest itself.

use lightmath::geom::{Aabb2, Footprint, Vec2};

use crate::Building;
use crate::cut::boxes;

/// World units to the metre. `cityart`'s model is in metres, but which
/// buildings it leaves out near the middle is worked out at this scale.
pub const SCALE: f32 = 0.125;
/// No building stands nearer the origin than this, in world units: the
/// middle is left open for the game.
pub const CLEARING: f32 = 12.5;
/// The baked skyline holds buildings at least this tall, in metres.
pub const SKYLINE: f32 = 24.0;

/// The boxes that block for a building whose outline is `outline`, in world
/// units: none if any comes within `CLEARING` of the origin.
pub fn building_boxes(outline: &[Vec2]) -> Vec<Aabb2> {
    let parts = boxes(outline, 0.5, 0.0625);
    let crowds = |&r: &Aabb2| Footprint::Aabb(r).distance(Vec2::ZERO) < CLEARING;
    if parts.iter().any(crowds) {
        return Vec::new();
    }
    parts
}

/// Whether `b`, in map metres, is one of the Harbour Bridge's abutments,
/// which are also mapped as buildings. `sights::arch_bridge` stands its own.
pub fn bridge_pylon(b: &Building) -> bool {
    b.height == 89.0 && b.outline.iter().any(|p| p.y < -600.0 && p.x.abs() < 300.0)
}

/// Whether `b`, in map metres, is tall enough for the baked skyline.
pub fn in_skyline(b: &Building) -> bool {
    b.height >= SKYLINE
}

/// Whether `b`, in map metres, is in the baked model.
pub fn in_model(b: &Building) -> bool {
    let scaled = || b.outline.iter().map(|&p| p * SCALE).collect::<Vec<_>>();
    !bridge_pylon(b) && in_skyline(b) && !building_boxes(&scaled()).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Landmark, Streets, Use, baked};

    fn block(at: Vec2, height: f32) -> Building {
        let corner = |x: f32, y: f32| at + Vec2::new(x, y);
        Building {
            outline: vec![
                corner(-10.0, -10.0),
                corner(10.0, -10.0),
                corner(10.0, 10.0),
                corner(-10.0, 10.0),
            ],
            height,
            kind: Use::Office,
        }
    }

    #[test]
    fn the_model_holds_tall_buildings_clear_of_the_middle() {
        assert!(in_model(&block(Vec2::new(300.0, 0.0), 24.0)));
        assert!(!in_model(&block(Vec2::new(300.0, 0.0), 23.0)), "low");
        assert!(!in_model(&block(Vec2::new(105.0, 0.0), 24.0)), "crowds");
        assert!(in_model(&block(Vec2::new(115.0, 0.0), 24.0)));
    }

    #[test]
    fn the_map_marks_both_abutments_of_the_bridge() {
        let map = Streets::decode(baked(Landmark::Sydney)).expect("decodes");
        assert_eq!(map.buildings.iter().filter(|b| bridge_pylon(b)).count(), 2);
    }
}
