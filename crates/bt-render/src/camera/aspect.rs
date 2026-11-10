//! The aspect ratio of a view from the size of its viewport, and the
//! widescreen setting that stretches it.
//!
//! Ported from `core1/1E2C940.c` (decomp `dd255b2`): the three functions
//! the mapping gives to the camera (`set_widescreen`, `func_80015CE8`,
//! `func_80015D14`). The rest of that TU is the video side of the frame
//! loop and the viewport pool (`bt_platform::gfx_backend`,
//! `bt_render::gfx`, `bt_core::time`).
//!
//! # What the original does
//!
//! With the widescreen option on, the game draws the same 304 by 228
//! picture for a 16:9 screen: every view gets an aspect ratio that is 4/3
//! times the ratio of its viewport, so the television's stretch undoes it.
//! `func_80015D14` computes that ratio from a viewport handle, and
//! `func_80015CE8` gives it to a view.
//!
//! # Shape of the port
//!
//! The global `widescreen_enabled` (an `s16`) is the field of
//! [`WidescreenSetting`]. The viewport handle belongs to the viewport
//! pool of `bt_render::gfx`; the two functions read only its width and
//! height (two `s16` at +8 and +10), so the port takes those.
//!
//! | Original | Rust |
//! |---|---|
//! | `set_widescreen` | [`WidescreenSetting::set`] |
//! | `func_80015D14` | [`WidescreenSetting::viewport_aspect`] |
//! | `func_80015CE8` | [`WidescreenSetting::apply_viewport_aspect`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `widescreen_enabled` | [`WidescreenSetting::enabled`] |
//!
//! # Equivalence decisions
//!
//! - **The flag is a `bool`.** The original stores the low 16 bits of the
//!   argument and tests the word for zero. Its one caller (the settings
//!   overlay) passes a truth value.
//! - **An empty viewport.** A height of 0 gives an infinite ratio, as in
//!   the original; a width and height of 0 is the invalid operation 0/0,
//!   at which the console stops, and a NaN here (category A of the
//!   findings report).
//! - **The type of the handle.** The C declares the handle as libultra's
//!   `OSLogItem`, whose `argCount` and `eventID` happen to lie where the
//!   width and the height are (a decomp artefact).

use super::view::View;

/// The factor on the aspect ratio while the widescreen option is on.
pub const WIDESCREEN_ASPECT_FACTOR: f32 = 1.333_333_4;

/// The widescreen option of the game's settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WidescreenSetting {
    /// Whether the picture is drawn for a 16:9 screen.
    #[doc(alias = "widescreen_enabled")]
    pub enabled: bool,
}

impl WidescreenSetting {
    /// The setting at start-up: off.
    pub const fn new() -> WidescreenSetting {
        WidescreenSetting { enabled: false }
    }

    /// Turns the option on or off.
    #[doc(alias = "set_widescreen")]
    pub fn set(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// The aspect ratio for a viewport of `width` by `height` pixels:
    /// the width by the height, times 4/3 while the option is on.
    #[doc(alias = "func_80015D14")]
    pub fn viewport_aspect(&self, width: i16, height: i16) -> f32 {
        let mut aspect = f32::from(width) / f32::from(height);
        if self.enabled {
            aspect *= WIDESCREEN_ASPECT_FACTOR;
        }
        aspect
    }

    /// Gives `view` the aspect ratio of a viewport of `width` by `height`
    /// pixels ([`View::set_aspect`]).
    ///
    /// # Panics
    ///
    /// As [`View::set_aspect`].
    #[doc(alias = "func_80015CE8")]
    pub fn apply_viewport_aspect(&self, view: &mut View, width: i16, height: i16) {
        view.set_aspect(self.viewport_aspect(width, height));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ratio_is_stretched_only_while_the_option_is_on() {
        let mut setting = WidescreenSetting::new();
        assert_eq!(setting.viewport_aspect(304, 228), 304.0 / 228.0);
        setting.set(true);
        assert_eq!(
            setting.viewport_aspect(304, 228),
            (304.0f32 / 228.0) * WIDESCREEN_ASPECT_FACTOR
        );
        setting.set(false);
        assert_eq!(setting.viewport_aspect(-4, 2), -2.0);
        assert_eq!(setting.viewport_aspect(1, 0), f32::INFINITY);
    }
}
