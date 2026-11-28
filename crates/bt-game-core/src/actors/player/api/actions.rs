//! The by-slot interface: the actions (lock, freeze, push, hurt, give).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_by_slot.md` fills it in
//! its own steps. Wave 4c's step K1a ports [`take_talk_button`] (`func_800F5FA8`),
//! [`input_frozen`] (`func_800F8004`) and [`input_fully_locked`] (`func_800F8088`).

use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use bt_input::mapping::ControllerButton;

/// The lock the talk button gets: until the next update releases it (`ButtonLock::ForFrame`).
const FOR_FRAME: i32 = 2;

/// Locks the player's talk button (the B button) for a frame (a lock that holds stays). The
/// original returns 1 and no caller reads it.
#[doc(alias = "func_800F5FA8")]
pub fn take_talk_button<W: PlayersState>(world: &mut W, player: PlayerSlot) -> bool {
    world
        .player_mut(player)
        .buttons
        .set_lock(ControllerButton::B, FOR_FRAME);
    true
}

/// Whether the player's input is frozen: some button is locked or the clockwork Kazooie holds
/// the buttons, and the stick is frozen or the clockwork Kazooie holds it.
#[doc(alias = "func_800F8004")]
pub fn input_frozen<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let player = world.player(player);
    let buttons = player.buttons.all_locked() || player.buttons.clockwork_hold() != 0;
    let stick = player.stick.is_frozen() || player.stick.clockwork_hold() != 0;
    buttons && stick
}

/// Whether every button of the player is locked and its stick is frozen.
#[doc(alias = "func_800F8088")]
pub fn input_fully_locked<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let player = world.player(player);
    player.buttons.all_locked() && player.stick.is_frozen()
}
