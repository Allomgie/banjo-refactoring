//! The map tint's fade (`D_8012AA20`, `core2/1E9F060.c`): the colour the map is
//! drawn with and how it changes over time.
//!
//! The record of `g1/scene_map.md` T10, which [`Scene::tint`] holds (declared
//! by wave 4b's step K0-D), and its functions F38 to F42, ported by the plan's
//! rest, part `rest_scene_map_b`:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C5770` | [`Scene::free_tint`] (F38) |
//! | `func_800C5778` | [`MapTintFade::reset`] (F39) |
//! | `func_800C57C0` | [`Scene::apply_tint`] (F40) |
//! | `func_800C57F0` | [`update_map_tint`] (F41) |
//! | `func_800C5968`, `func_800C59F0` | [`Scene::set_tint`] (F42) |
//!
//! Original global: `D_8012AA20` (0x12 bytes) is [`Scene::tint`]; the colour
//! it gives the map model goes through [`MapModel::set_tint`], which stores
//! it at `D_801285B0` +0x85.
//!
//! Equivalence decisions:
//!
//! * `func_800C59F0` is `func_800C5968` with a duration of 0: both are
//!   [`Scene::set_tint`], the second with `0.0`. The original's `int` result
//!   of `func_800C59F0` is not set (the function returns what the register
//!   holds), the port returns nothing.
//! * A fade's `active` byte is a `bool` (O1): every writer stores 0 or 1 and
//!   the one reader tests it for not 0.
//! * `func_800C57F0` converts each mixed colour component to an unsigned
//!   integer and stores its low byte, one component after the other. The mix
//!   ([`remap_clamped`]) lies between the fade's two bytes, so the conversion
//!   ([`truncate_to_u32`]) does not stop; a `duration` of 0 with a fade
//!   running gives the target (an input range of zero width).
//! * The frame's time step is read through [`EngineWorld::frame_time`]
//!   (`func_800D8FF8`).
//!
//! [`MapModel::set_tint`]: super::map_layers::MapModel::set_tint

use super::{Scene, SceneState};
use crate::actors::framework::world::EngineWorld;
use bt_core::math::float::truncate_to_u32;
use bt_core::math::scalar::{max_f32, remap_clamped};

/// T10 \[fixed\]. The map tint's fade (`D_8012AA20`, 0x12 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapTintFade {
    /// +0x00.
    pub time_left: f32,
    /// +0x04.
    pub duration: f32,
    /// +0x08: the tint now.
    pub colour: [u8; 3],
    /// +0x0B.
    pub target: [u8; 3],
    /// +0x0E.
    pub start: [u8; 3],
    /// +0x11 \[O1: every writer stores 0 or 1, the one reader tests it\].
    pub active: bool,
}

impl MapTintFade {
    /// F39 \[fixed\]. White, no fade, both times 0.
    #[doc(alias = "func_800C5778")]
    pub fn reset(&mut self) {
        *self = MapTintFade {
            time_left: 0.0,
            duration: 0.0,
            colour: [0xFF; 3],
            target: [0xFF; 3],
            start: [0xFF; 3],
            active: false,
        };
    }
}

impl Scene {
    /// F38 \[fixed\]. Empty in the game: the tint's part of the map's free.
    #[doc(alias = "func_800C5770")]
    pub fn free_tint(&mut self) {}

    /// F40 \[fixed\]. Gives the map model the fade's colour.
    #[doc(alias = "func_800C57C0")]
    pub fn apply_tint(&mut self) {
        let [red, green, blue] = self.tint.colour;
        self.map
            .set_tint(i32::from(red), i32::from(green), i32::from(blue));
    }

    /// F42 \[fixed\]. With a duration: starts a fade from the colour now to
    /// the given one. With 0: stops the fade, sets the colour and applies it.
    /// The components are stored as low bytes \[raw\].
    /// `func_800C59F0` is this with a duration of 0.
    #[doc(alias = "func_800C5968")]
    #[doc(alias = "func_800C59F0")]
    pub fn set_tint(&mut self, red: i32, green: i32, blue: i32, duration: f32) {
        let colour = [red as u8, green as u8, blue as u8];
        let fade = &mut self.tint;
        if duration != 0.0 {
            fade.active = true;
            fade.time_left = duration;
            fade.duration = duration;
            fade.target = colour;
            fade.start = fade.colour;
            return;
        }
        fade.active = false;
        fade.colour = colour;
        self.apply_tint();
    }
}

/// F41 \[fixed\]. A frame of the fade: the time left less the frame's time
/// (not below 0), each component from start to target by the time left,
/// stored one by one; the colour applied; the fade ends at 0.
#[doc(alias = "func_800C57F0")]
pub fn update_map_tint<W: SceneState + EngineWorld>(world: &mut W) {
    if !world.scene().tint.active {
        return;
    }
    let delta = world.frame_time().delta();
    let scene = world.scene_mut();
    let fade = &mut scene.tint;
    fade.time_left = max_f32(0.0, fade.time_left - delta);
    for part in 0..3 {
        let mixed = remap_clamped(
            fade.time_left,
            fade.duration,
            0.0,
            f32::from(fade.start[part]),
            f32::from(fade.target[part]),
        );
        fade.colour[part] = truncate_to_u32(mixed) as u8;
    }
    scene.apply_tint();
    if scene.tint.time_left == 0.0 {
        scene.tint.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reset_fade_is_white_and_still() {
        let mut fade = MapTintFade {
            time_left: 3.0,
            duration: 4.0,
            colour: [1, 2, 3],
            target: [4, 5, 6],
            start: [7, 8, 9],
            active: true,
        };
        fade.reset();
        assert_eq!(
            fade,
            MapTintFade {
                time_left: 0.0,
                duration: 0.0,
                colour: [255; 3],
                target: [255; 3],
                start: [255; 3],
                active: false,
            }
        );
    }

    #[test]
    fn a_duration_starts_a_fade_from_the_colour_now() {
        let mut scene = Scene::default();
        scene.tint.colour = [10, 20, 30];
        scene.set_tint(0x1FF, -1, 0x100, 2.5);
        let fade = scene.tint;
        assert!(fade.active);
        assert_eq!((fade.time_left, fade.duration), (2.5, 2.5));
        assert_eq!(fade.target, [0xFF, 0xFF, 0]);
        assert_eq!(fade.start, [10, 20, 30]);
        // the colour and the map's tint are untouched until a frame runs
        assert_eq!(fade.colour, [10, 20, 30]);
        assert_eq!(scene.map.tint, [0; 3]);
    }

    #[test]
    fn no_duration_sets_the_colour_and_the_maps_tint_at_once() {
        let mut scene = Scene::default();
        scene.tint.active = true;
        scene.set_tint(1, 2, 0x103, 0.0);
        assert!(!scene.tint.active);
        assert_eq!(scene.tint.colour, [1, 2, 3]);
        assert_eq!(scene.map.tint, [1, 2, 3]);
    }

    #[test]
    fn applying_the_tint_gives_the_map_the_fades_colour() {
        let mut scene = Scene::default();
        scene.tint.colour = [9, 8, 7];
        scene.apply_tint();
        assert_eq!(scene.map.tint, [9, 8, 7]);
    }
}
