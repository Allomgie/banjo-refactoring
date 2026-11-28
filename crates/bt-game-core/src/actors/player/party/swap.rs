//! The party's mode and the swap between its members.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/party_members.md` fills it in
//! its own step. Wave 4c's step K0-E ports three of its world functions, which K0-a deferred for
//! want of a constructible roster: [`set_party_mode`] (`func_800F911C`), [`reveal_screen`]
//! (`func_800F9400`) and [`cover_screen`] (`func_800F9444`). Wave 4c's step K1a ports the two
//! readers of the main player that return their out-parameters, [`main_and_other`]
//! (`func_800F9354`) and [`main_and_transformation`] (`func_800F93C4`).
//!
//! Equivalence decisions:
//! - `func_800F9400` and `func_800F9444` are declared `int` and return nothing (category D; no
//!   caller reads the word): they return `()`.
//! - The two screen functions and the two readers of the main player are `pub` here although the
//!   plan keeps them private: their callers (the swap's state entry `func_800F9488` and the
//!   swap's other functions) are later steps'.
//! - The out-parameters of `func_800F9354` and `func_800F93C4` are returned (O6). Where the main
//!   player is neither Banjo (0xA) nor Kazooie (0xB), `func_800F9354` leaves its third
//!   out-parameter as the caller had it (a local never written, category D): the port returns
//!   `None` there and the callers decide (plan C19).

use crate::actors::framework::world::ScreenEffectWorld;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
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

/// The main player's slot and transformation, and the other member of the pair: Kazooie (0xB)
/// for Banjo (0xA) and the reverse; `None` for any other transformation, where the original
/// leaves its out-parameter unwritten.
#[doc(alias = "func_800F9354")]
pub fn main_and_other<W: PlayersState>(
    world: &W,
) -> (PlayerSlot, TransformationId, Option<TransformationId>) {
    let (main, id) = main_and_transformation(world);
    let other = match id {
        TransformationId::BANJO => Some(TransformationId::KAZOOIE),
        TransformationId::KAZOOIE => Some(TransformationId::BANJO),
        _ => None,
    };
    (main, id, other)
}

/// The main player's slot and its transformation.
///
/// # Panics
///
/// If the main player's slot holds no player ([`PlayersState::player`]).
#[doc(alias = "func_800F93C4")]
pub fn main_and_transformation<W: PlayersState>(world: &W) -> (PlayerSlot, TransformationId) {
    let main = world.players().main();
    (main, world.player(main).common.transformation())
}
