//! `su/baddie/fade.c` (an actor's tint, alpha and fade): wave 4a, group 1
//! (`presentation.md`). The flag views of the fade are in
//! [`flags`](crate::actors::framework::flags).
//!
//! Step K0-g1 ports `subaddiefade_entrypoint_0` ([`Actor::alpha`]), `_2`
//! ([`Actor::start_fade_in`]), `_5` ([`Actor::start_fade_out`]) and `_9`
//! ([`Actor::tint_as`]), and, as [`grey`],
//! `func_80800450_subaddiefade`. Step K1 ports `subaddiefade_entrypoint_11`
//! ([`set_tint`]) and `_12` ([`set_tint_components`]); the rest of the TU is
//! later steps'.
//!
//! - **\[D\]** `subaddiefade_entrypoint_9` writes the actor's tint, widened to
//!   integers, through its second argument and has no `return`; the port
//!   returns the colour (O6).

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::flags::FadeState;
use crate::actors::framework::floor::grey;
use crate::actors::framework::world::ActorWorld;
use bt_core::math::color::{IntRgb, int_rgb_to_rgb8, rgb8_to_int_rgb};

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

/// Sets the actor's tint (the low byte of each component). An actor with the
/// grey tint (territory bit 2) gets the grey of the colour instead: the three
/// components added, divided by 3 and truncated, in every component.
///
/// \[D\] The original calls the grey function with one argument and relies on
/// the colour still being in the second argument register; the port passes
/// the colour.
#[doc(alias = "subaddiefade_entrypoint_11")]
pub fn set_tint<W: ActorWorld>(world: &mut W, actor: ActorIndex, colour: &IntRgb) {
    let this = world.actors_mut().get_mut(actor);
    if this.territory.grey_tint() {
        int_rgb_to_rgb8(&mut this.tint, &grey(*colour));
    } else {
        int_rgb_to_rgb8(&mut this.tint, colour);
    }
}

/// Sets the actor's tint from three components ([`set_tint`]).
///
/// \[D\] The original's second to fourth arguments are passed in the
/// registers of its caller; the C declares one parameter.
#[doc(alias = "subaddiefade_entrypoint_12")]
pub fn set_tint_components<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    r: i32,
    g: i32,
    b: i32,
) {
    set_tint(world, actor, &IntRgb { r, g, b });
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
