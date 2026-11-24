//! The party's mode and the swap between its members.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/party_members.md` fills it in
//! its own step. Wave 4c's step K0-E ports three of its world functions, which K0-a deferred for
//! want of a constructible roster: [`set_party_mode`] (`func_800F911C`), [`reveal_screen`]
//! (`func_800F9400`) and [`cover_screen`] (`func_800F9444`).
//!
//! Equivalence decisions:
//! - `func_800F9400` and `func_800F9444` are declared `int` and return nothing (category D; no
//!   caller reads the word): they return `()`.
//! - The two screen functions are `pub` here although the plan keeps them private: their caller,
//!   the swap's state entry (`func_800F9488`), is a later step's.

use crate::actors::framework::world::ScreenEffectWorld;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::vitals::VitalsWorld;

/// The transition-list entry of the swap's "reveal" for Banjo and Banjo-Kazooie.
const REVEAL_BANJO: i32 = 0xC;
/// The entry of the swap's "cover" for Banjo and Banjo-Kazooie.
const COVER_BANJO: i32 = 0xD;
/// The entry of the swap's "reveal" for every other transformation.
const REVEAL_OTHER: i32 = 0xE;
/// The entry of the swap's "cover" for every other transformation.
const COVER_OTHER: i32 = 0xF;

/// Sets the party's mode, as it comes (any byte \[O1\]). The air's timer pauses while the mode is
/// [`PartyMode::SWAPPING`]: it is paused after the store when the new mode is, and resumed before
/// it when the old mode was.
#[doc(alias = "func_800F911C")]
pub fn set_party_mode<W: PlayersState + VitalsWorld>(world: &mut W, mode: PartyMode) {
    if world.players().party.mode == PartyMode::SWAPPING {
        world.pause_air(0);
    }
    world.players_mut().party.mode = mode;
    if mode == PartyMode::SWAPPING {
        world.pause_air(1);
    }
}

/// Whether the swap's screen effects for a member are Banjo's (Banjo-Kazooie's, Banjo's) or
/// another's.
fn is_banjo_side(who: TransformationId) -> bool {
    who == TransformationId::BANJO || who == TransformationId::BANJO_KAZOOIE
}

/// Starts the transition that uncovers the screen for a member.
#[doc(alias = "func_800F9400")]
pub fn reveal_screen<W: ScreenEffectWorld>(world: &mut W, who: TransformationId) {
    let entry = if is_banjo_side(who) {
        REVEAL_BANJO
    } else {
        REVEAL_OTHER
    };
    world.start_listed_transition(entry);
}

/// Starts the transition that covers the screen for a member.
#[doc(alias = "func_800F9444")]
pub fn cover_screen<W: ScreenEffectWorld>(world: &mut W, who: TransformationId) {
    let entry = if is_banjo_side(who) {
        COVER_BANJO
    } else {
        COVER_OTHER
    };
    world.start_listed_transition(entry);
}
