//! `su/baddie/fade.c` (an actor's tint, alpha and fade): wave 4a, group 1
//! (`presentation.md`). The flag views of the fade are in
//! [`flags`](crate::actors::framework::flags).
//!
//! Step K0-g1 ports `subaddiefade_entrypoint_0` ([`Actor::alpha`]), `_2`
//! ([`Actor::start_fade_in`]), `_5` ([`Actor::start_fade_out`]) and `_9`
//! ([`Actor::tint_as`]), and, as [`grey`](crate::actors::framework::floor::grey),
//! `func_80800450_subaddiefade`; the rest of the TU is later steps'.
//!
//! - **\[D\]** `subaddiefade_entrypoint_9` writes the actor's tint, widened to
//!   integers, through its second argument and has no `return`; the port
//!   returns the colour (O6).

use crate::actors::framework::array::Actor;
use crate::actors::framework::flags::FadeState;
use bt_core::math::color::{IntRgb, rgb8_to_int_rgb};

impl Actor {
    /// The actor's alpha.
    #[doc(alias = "subaddiefade_entrypoint_0")]
    pub fn alpha(&self) -> u8 {
        self.alpha
    }

    /// Starts a fade in from alpha 0: the alpha is 0 and the fade state is
    /// [`FadeState::In`].
    #[doc(alias = "subaddiefade_entrypoint_2")]
    pub fn start_fade_in(&mut self) {
        self.alpha = 0;
        self.presentation.set_fade_state(FadeState::In);
    }

    /// Starts a fade out: the fade state is [`FadeState::Out`] whatever it
    /// was (the original sets both bits). The alpha stays.
    #[doc(alias = "subaddiefade_entrypoint_5")]
    pub fn start_fade_out(&mut self) {
        self.presentation.set_fade_state(FadeState::Out);
    }

    /// The actor's tint with integer components.
    #[doc(alias = "subaddiefade_entrypoint_9")]
    pub fn tint_as(&self) -> IntRgb {
        let mut tint = IntRgb::default();
        rgb8_to_int_rgb(&mut tint, &self.tint);
        tint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::math::color::Rgb8;

    #[test]
    fn the_fade_starts_set_the_state_and_keep_the_other_bits() {
        let mut actor = Actor::default();
        actor.presentation.0 = 0xFFFF_FFFF;
        actor.alpha = 200;
        actor.start_fade_in();
        assert_eq!(actor.presentation.0, 0xFFFD_FFFF);
        assert_eq!(actor.alpha(), 0);
        actor.alpha = 77;
        actor.presentation.0 = 0;
        actor.start_fade_out();
        assert_eq!(actor.presentation.0, 3 << 16);
        assert_eq!(actor.alpha(), 77);
        actor.presentation.0 = 2 << 16;
        actor.start_fade_out();
        assert_eq!(actor.presentation.fade_state(), FadeState::Out);
    }

    #[test]
    fn the_tint_is_widened() {
        let actor = Actor {
            tint: Rgb8::new(1, 2, 255),
            ..Actor::default()
        };
        assert_eq!(actor.tint_as(), IntRgb::new(1, 2, 255));
    }
}
