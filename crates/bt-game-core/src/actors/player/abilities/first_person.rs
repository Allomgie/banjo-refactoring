//! The first-person control (`FirstPerson`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/first_person.md` fills it in. Step K0-c ports
//! the five level-0 reads and writes of the block: [`FirstPerson::look_scale`]
//! (`bafpctrl_entrypoint_3`), [`FirstPerson::mode`] (`bafpctrl_entrypoint_4`),
//! [`FirstPerson::is_aiming_eggs`] (`bafpctrl_entrypoint_5`), [`FirstPerson::set_follows_body`]
//! (`bafpctrl_entrypoint_9`) and [`FirstPerson::set_options`] (`bafpctrl_entrypoint_11`).
//!
//! Equivalence decisions:
//! - `bafpctrl_entrypoint_3` is a K&R function without a `return`: the mapped value stays in the
//!   float result register and the callers use it, so the port returns it.
//! - The view is read as a byte and compared with 2; the port's view is the enum of its three
//!   values, so the oracle draws those.

use crate::actors::player::FirstPersonMode;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;

/// U3 T1. +0x90 (0x1C bytes).
#[derive(Default)]
pub struct FirstPerson {
    pub options: FirstPersonOptions,
    pub fixed_angles: Vec3,
    pub mode: FirstPersonMode,
    pub follows_body: u8,
    pub eggs_blocked: u8,
    pub allowed: u8,
    pub view: FirstPersonView,
    pub aim_armed: bool,
    pub aim_entered: u8,
    pub field_of_view: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FirstPersonOptions(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FirstPersonView {
    #[default]
    None = 0,
    Look = 1,
    EggAim = 2,
}

impl FirstPerson {
    /// How fast the view turns with the stick: the field of view from 10 to 40 mapped to 0.2 to 1.
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_3")]
    pub fn look_scale(&self) -> f32 {
        remap_clamped(self.field_of_view, 10.0, 40.0, 0.2, 1.0)
    }

    /// The control's mode (1 off, 2 available, 3 active).
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_4")]
    pub fn mode(&self) -> FirstPersonMode {
        self.mode
    }

    /// Whether the view is the egg aim.
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_5")]
    pub fn is_aiming_eggs(&self) -> bool {
        self.view == FirstPersonView::EggAim
    }

    /// Stores the byte that says the body follows the view.
    #[doc(alias = "bafpctrl_entrypoint_9")]
    pub fn set_follows_body(&mut self, follows: u8) {
        self.follows_body = follows;
    }

    /// Sets the mask's bits of the options, or clears them.
    #[doc(alias = "bafpctrl_entrypoint_11")]
    pub fn set_options(&mut self, mask: u32, on: bool) {
        if on {
            self.options.0 |= mask;
        } else {
            self.options.0 &= !mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> FirstPerson {
        FirstPerson {
            options: FirstPersonOptions(0b1010),
            fixed_angles: Vec3::ZERO,
            mode: FirstPersonMode(2),
            follows_body: 0,
            eggs_blocked: 0,
            allowed: 0,
            view: FirstPersonView::EggAim,
            aim_armed: false,
            aim_entered: 0,
            field_of_view: 25.0,
        }
    }

    #[test]
    fn the_look_scale_follows_the_field_of_view() {
        let mut block = block();
        block.field_of_view = 10.0;
        assert_eq!(block.look_scale(), 0.2);
        block.field_of_view = 40.0;
        assert_eq!(block.look_scale(), 1.0);
        block.field_of_view = 100.0;
        assert_eq!(block.look_scale(), 1.0);
    }

    #[test]
    fn the_options_are_set_and_cleared_by_mask() {
        let mut block = block();
        block.set_options(0b0101, true);
        assert_eq!(block.options.0, 0b1111);
        block.set_options(0b0011, false);
        assert_eq!(block.options.0, 0b1100);
    }

    #[test]
    fn the_small_accessors_read_and_write_their_bytes() {
        let mut block = block();
        assert_eq!(block.mode(), FirstPersonMode(2));
        assert!(block.is_aiming_eggs());
        block.view = FirstPersonView::Look;
        assert!(!block.is_aiming_eggs());
        block.set_follows_body(7);
        assert_eq!(block.follows_body, 7);
    }
}
