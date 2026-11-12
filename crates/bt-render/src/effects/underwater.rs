//! The underwater view: the wobble of the camera and the blue tint over
//! the screen.
//!
//! Ported from `core2/1EEE770.c` (decomp `dd255b2`): the two functions of
//! the file that the mapping gives to the effects. The other functions of the
//! file (the effect's allocation, the table lookup by map, the ray that
//! finds out whether the camera is under the water, the flag's reader) are
//! `bt_game::subsystems::camera`.
//!
//! # What the original does
//!
//! Every camera with the underwater effect has a small state block. Each
//! frame the game casts a ray up from the camera and sets the block's
//! `submerged` flag and the `depth` of the water over the camera. If the
//! camera is submerged, [`UnderwaterView::wobble`] shakes its view: it adds
//! a sine-shaped offset to the field of view and the aspect ratio of the
//! view slot (through the camera shake of `bt_render::camera::lens`), unless
//! the game's mode forbids it, and advances the wobble's phase. When the
//! frame is drawn, [`UnderwaterView::draw_tint`] covers the screen with a
//! tint that gets stronger with the depth: the colour of the map's table
//! entry moves towards black by up to 0.4 of its value, and the alpha rises
//! with the depth up to twice the entry's alpha, over the first 3000 units.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80114EEC` | [`UnderwaterView::wobble`] |
//! | `func_80114FA4` | [`UnderwaterView::draw_tint`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | the effect's block (0x14 bytes, `heap_alloc`ed by `func_80115118`) | [`UnderwaterView`] |
//! | `D_80124A50` (5 bytes per map) | [`UnderwaterTint`], an argument |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The block** is a struct with the fields these two functions use and
//!   those the functions of `bt_game::subsystems::camera` write (`camera`,
//!   `table_index`, `depth`, `submerged`, `enabled`); the original's block
//!   has no bytes besides them (0x14 bytes with padding). The flag bytes
//!   hold 0 or 1 in the original (they are only ever stored as truth
//!   values), and are `bool` here.
//! - **The table** `D_80124A50` is ROM content (R-1.10): an array of
//!   [`UnderwaterTint`], the colour and alpha of each map's tint, passed to
//!   [`UnderwaterView::draw_tint`] and indexed by `table_index`. The build's
//!   table has the one entry that every map uses (index 0); a larger index
//!   panics here, where the original reads whatever follows the table.
//! - **The colour** is computed in single precision, term by term as the
//!   C: `colour + (-colour) * fade` with the colour as an unsigned integer in
//!   the first term and as a signed one in the second, which are the same
//!   byte; the result is truncated to an `s32` for the tint.
//! - **The second argument** of `func_80114EEC` (`cam`) is not used by the
//!   original and not part of the port; its one caller (`func_801151C4`,
//!   `bt_game::subsystems::camera`) passes the camera.
//! - **Which slot shakes.** The chain that turns the block's camera into
//!   the view slot (camera, its dynamic camera, the player, the player's
//!   slot: `func_80110014`, `func_80110840`, `func_800A940C`) is asked in
//!   this order through [`UnderwaterEnvironment`].
//! - **Reachability of the flags:** `submerged` and `enabled` are set by
//!   `bt_game::subsystems::camera`; the effect is off on the maps of
//!   `D_80124A58` (`enabled` is false), where the tint is not drawn but the
//!   wobble is.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig;

use super::fog::FogState;
use super::tint::tint_active_scissor;
use crate::camera::aspect::WidescreenSetting;
use crate::camera::lens::{ViewLenses, ViewSlots};
use crate::gfx::display_list::DisplayList;
use crate::gfx::frame::FrameState;

/// The amplitude of the wobble: it scales both sines, in the units of the
/// shake (a literal of the C).
const WOBBLE_AMPLITUDE: f32 = 1.5;
/// How much faster the phase of the second sine runs (a literal of the C).
const SECOND_SINE_RATE: f32 = 1.5;
/// How far the phase advances per frame that the camera wobbles, in degrees
/// (a literal of the C).
const PHASE_STEP: f32 = 2.0;
/// The depth from which the tint is as strong as it gets (a literal of the
/// C).
const FULL_TINT_DEPTH: f32 = 3000.0;
/// One over [`FULL_TINT_DEPTH`] as the single-precision literal of the C.
const TINT_PER_DEPTH: f32 = 0.000_333_333_33;
/// How far the colour moves towards black at full depth, as a fraction (a
/// literal of the C).
const COLOR_FADE: f32 = 0.4;
/// The bit of the game's mode word (`func_800EA068`) under which the camera
/// does not wobble (a literal of the C).
const NO_WOBBLE_MODE: i32 = 0x20;

/// What the underwater view asks of the rest of the game, on top of the
/// view slots (`core2/1E80A70.c`, not ported yet).
pub trait UnderwaterEnvironment: ViewSlots {
    /// Whether a bit of the game's mode word is set. The original's
    /// `func_800EA068`; the wobble asks for 0x20.
    fn game_mode_has(&mut self, flag: i32) -> bool;
    /// The dynamic camera of a camera control. The original's
    /// `func_80110014`.
    fn dynamic_camera(&mut self, camera: i32) -> i32;
    /// The player a dynamic camera follows. The original's `func_80110840`.
    fn camera_player(&mut self, dynamic_camera: i32) -> i32;
    /// The view slot a player is drawn in. The original's `func_800A940C`.
    fn player_view_slot(&mut self, player: i32) -> usize;
}

/// One entry of the build's table of tints per map (`D_80124A50`): the
/// colour and alpha the underwater tint has on the map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnderwaterTint {
    /// The red, green and blue of the tint at the surface.
    pub color: [u8; 3],
    /// The alpha of the tint at the surface.
    pub alpha: u8,
}

/// The state of the underwater effect of one camera.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnderwaterView {
    /// The camera control the effect belongs to (+0x00).
    pub camera: i32,
    /// The index of the map's entry in the table of tints (+0x04).
    pub table_index: i32,
    /// How far the water surface is over the camera (+0x08).
    pub depth: f32,
    /// Whether the camera is under the water (+0x0C).
    pub submerged: bool,
    /// Set by the wobble: the camera was shaken this frame (+0x0D). Nothing
    /// in the two functions of this module reads it.
    pub wobbled: bool,
    /// Whether the effect is on (+0x0E); off on a few maps.
    pub enabled: bool,
    /// The phase of the wobble, in degrees (+0x10).
    pub phase: f32,
}

impl UnderwaterView {
    /// Shakes the view slot of the camera's player by a wobble that follows
    /// the phase, and advances the phase by 2 degrees. Nothing happens
    /// (and the phase stays) while the game's mode has the bit 0x20.
    ///
    /// # Panics
    ///
    /// As [`trig::sin_degrees`] for a phase that is not a finite number the
    /// console converts.
    #[doc(alias = "func_80114EEC")]
    pub fn wobble(
        &mut self,
        env: &mut impl UnderwaterEnvironment,
        lenses: &mut ViewLenses,
        widescreen: &WidescreenSetting,
    ) {
        let fov_offset = trig::sin_degrees(self.phase) * WOBBLE_AMPLITUDE;
        let aspect_offset = trig::sin_degrees(self.phase * SECOND_SINE_RATE) * WOBBLE_AMPLITUDE;
        if !env.game_mode_has(NO_WOBBLE_MODE) {
            let dynamic_camera = env.dynamic_camera(self.camera);
            let player = env.camera_player(dynamic_camera);
            let view_slot = env.player_view_slot(player);
            lenses.add_shake(env, widescreen, view_slot, fov_offset, aspect_offset);
            self.phase += PHASE_STEP;
            self.wobbled = true;
        }
    }

    /// Covers the active scissor with the tint of the map if the camera is
    /// submerged and the effect is on. The tint is `table[table_index]`; its
    /// colour moves towards black and its alpha grows with the depth.
    ///
    /// # Panics
    ///
    /// If `table_index` is not an index of `table` (the console reads
    /// whatever follows the table), and as [`truncate_to_i32`] for a
    /// tint the console cannot convert (a depth that is not a number).
    #[doc(alias = "func_80114FA4")]
    pub fn draw_tint(
        &self,
        list: &mut DisplayList,
        fog: &mut FogState,
        frame: &FrameState,
        table: &[UnderwaterTint],
    ) {
        if self.submerged && self.enabled {
            let fraction = if self.depth > FULL_TINT_DEPTH {
                1.0
            } else {
                self.depth * TINT_PER_DEPTH
            };
            let fade = fraction * COLOR_FADE;
            let tint = &table[usize::try_from(self.table_index).expect("a table index")];
            let color = tint
                .color
                .map(|channel| truncate_to_i32(f32::from(channel) + -f32::from(channel) * fade));
            let alpha = f32::from(tint.alpha);
            tint_active_scissor(
                list,
                fog,
                frame,
                truncate_to_i32(alpha * fraction + alpha),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: [UnderwaterTint; 1] = [UnderwaterTint {
        color: [30, 80, 239],
        alpha: 32,
    }];

    #[test]
    fn the_tint_is_drawn_only_while_submerged_and_enabled() {
        let (mut list, mut fog, frame) = (DisplayList::new(), FogState::new(), FrameState::new());
        let mut view = UnderwaterView {
            depth: 1500.0,
            submerged: true,
            enabled: false,
            ..UnderwaterView::default()
        };
        view.draw_tint(&mut list, &mut fog, &frame, &TABLE);
        assert_eq!(list.len(), 0);
        view.enabled = true;
        view.submerged = false;
        view.draw_tint(&mut list, &mut fog, &frame, &TABLE);
        assert_eq!(list.len(), 0);
        view.submerged = true;
        view.draw_tint(&mut list, &mut fog, &frame, &TABLE);
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn the_tint_stops_growing_at_three_thousand_units() {
        let frame = FrameState::new();
        let draw = |depth: f32| {
            let (mut list, mut fog) = (DisplayList::new(), FogState::new());
            let view = UnderwaterView {
                depth,
                submerged: true,
                enabled: true,
                ..UnderwaterView::default()
            };
            view.draw_tint(&mut list, &mut fog, &frame, &TABLE);
            format!("{:?}", list.commands())
        };
        assert_eq!(draw(3000.5), draw(1.0e6));
        assert_ne!(draw(2000.0), draw(3000.5));
    }
}
