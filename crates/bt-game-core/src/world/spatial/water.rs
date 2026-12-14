//! `world::spatial::water` (TU `gc/water.c`, overlay `gcwater`; plan `plans/4d/l7/cube_grid.md` F13): the flag
//! that says the map has water.
//!
//! | Original | Rust |
//! |---|---|
//! | `gcwater_entrypoint_0` | [`mark_water_map`] |
//!
//! The function is generic over [`WaterWorld`], a narrow trait with one method per original callee. The original
//! declares an `int` and returns nothing; the port returns nothing.

use crate::subsystems::progress::GameFlag;
use crate::world::scene::MapLayer;

/// What the map's water check calls in the rest of the game.
pub trait WaterWorld {
    /// A map layer's model (`func_800BEB28`).
    type Model: Copy;
    /// A model's collision section (`func_800B2720`).
    type Collision: Copy;
    /// `func_800BEB28`: the model of a map layer, if the map has one.
    fn map_layer_model(&mut self, layer: MapLayer) -> Option<Self::Model>;
    /// `func_800B2720`: the model's collision section, if it has one.
    fn model_collision(&mut self, model: Self::Model) -> Option<Self::Collision>;
    /// `func_800AAD80`: the number of water triangles of a collision section.
    fn water_triangle_count(&mut self, collision: Self::Collision) -> i32;
    /// `func_800DA3B8`: stores a progress flag.
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
}

/// The water triangles of a layer: none if the map has no such layer or the layer has no collision section.
fn layer_water<W: WaterWorld>(world: &mut W, layer: MapLayer) -> i32 {
    let Some(model) = world.map_layer_model(layer) else {
        return 0;
    };
    let Some(collision) = world.model_collision(model) else {
        return 0;
    };
    world.water_triangle_count(collision)
}

/// F13 \[fixed\]. Sets the progress flag `START_UNDERWATER` to whether the translucent layer has water triangles, or,
/// if it has none, the opaque layer (`gcwater_entrypoint_0`).
#[doc(alias = "gcwater_entrypoint_0")]
#[doc(alias = "_gcwater_entrypoint_0")]
pub fn mark_water_map<W: WaterWorld>(world: &mut W) {
    let mut found = layer_water(world, MapLayer::Translucent);
    if found == 0 {
        found = layer_water(world, MapLayer::Opaque);
    }
    world.store_progress_flag(GameFlag::START_UNDERWATER, i32::from(found != 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world with a model and a collision section per layer and a water count per section.
    #[derive(Default)]
    struct World {
        models: [Option<u32>; 2],
        sections: [Option<u32>; 2],
        counts: [i32; 2],
        log: Vec<String>,
    }

    impl WaterWorld for World {
        type Model = u32;
        type Collision = u32;
        fn map_layer_model(&mut self, layer: MapLayer) -> Option<u32> {
            self.log.push(format!("model {}", layer as i32));
            self.models[layer as usize]
        }
        fn model_collision(&mut self, model: u32) -> Option<u32> {
            self.log.push(format!("section {model}"));
            self.sections[model as usize - 1]
        }
        fn water_triangle_count(&mut self, collision: u32) -> i32 {
            self.log.push(format!("count {collision}"));
            self.counts[collision as usize - 1]
        }
        fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
            self.log.push(format!("flag {:#x} {value}", flag.0));
        }
    }

    fn world(counts: [i32; 2]) -> World {
        // Layer 0 (opaque) has model 1, layer 1 (translucent) model 2; sections are their models.
        World {
            models: [Some(1), Some(2)],
            sections: [Some(1), Some(2)],
            counts,
            ..World::default()
        }
    }

    #[test]
    fn the_translucent_layer_decides_first() {
        let mut w = world([5, 3]);
        mark_water_map(&mut w);
        assert_eq!(w.log, ["model 1", "section 2", "count 2", "flag 0x6b5 1"]);
    }

    #[test]
    fn the_opaque_layer_is_asked_when_the_translucent_has_no_water() {
        let mut w = world([5, 0]);
        mark_water_map(&mut w);
        assert_eq!(
            w.log,
            [
                "model 1",
                "section 2",
                "count 2",
                "model 0",
                "section 1",
                "count 1",
                "flag 0x6b5 1"
            ]
        );
        let mut none = world([0, 0]);
        mark_water_map(&mut none);
        assert_eq!(none.log.last().unwrap(), "flag 0x6b5 0");
    }

    #[test]
    fn a_layer_without_a_model_or_a_section_has_no_water() {
        let mut w = world([5, 5]);
        w.models[1] = None;
        w.sections[0] = None;
        mark_water_map(&mut w);
        assert_eq!(w.log, ["model 1", "model 0", "section 1", "flag 0x6b5 0"]);
    }

    #[test]
    fn any_nonzero_count_is_water() {
        let mut w = world([0, -1]);
        mark_water_map(&mut w);
        assert_eq!(w.log.last().unwrap(), "flag 0x6b5 1");
    }
}
