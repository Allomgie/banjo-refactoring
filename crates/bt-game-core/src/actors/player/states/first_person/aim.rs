//! `actors::player::states::first_person::aim` (TU `bs/firstp.c`): the egg cursor's state
//! machine, the pitch and the automatic pitch of the first person.
//!
//! Declared empty by wave 4d's step 4d-0; the plan `plans/4d/s5/aim.md` fills it. Wave 4d's
//! step K-S5 ported the functions the cycle's other units call forward: the cursor's request
//! and its five changes ([`request_cursor`]), the aim flag ([`set_cursor_aim`]), the pitch's
//! reset ([`reset_pitch`]) and the automatic pitch's target and state ([`auto_pitch_target`],
//! [`set_auto_pitch`]). The cursor, the pitch and the automatic pitch are fields of
//! [`FirstPersonMemory`](super::FirstPersonMemory); the cursor's display is the player's egg
//! cursor (4c).
//!
//! Equivalence decisions:
//! - The cursor's four requests are the closed enum [`CursorRequest`] (the original's `switch`
//!   on the literals 0 to 3 ignores any other value; the callers pass literals).
//! - `func_80802438` stores its argument as a word; the callers pass 0 and 1, so the port takes
//!   a `bool`.

use super::{memory, memory_mut};
use crate::actors::player::abilities::eggs::cursor::{EggCursorMode, set_egg_cursor_mode};
use crate::actors::player::{PlayerSlot, PlayersState};

/// The centre of the cursor's screen (`func_80801D70`'s literals).
const CURSOR_CENTRE: [f32; 2] = [152.0, 114.0];

/// What [`request_cursor`] asks of the cursor \[O2: closed, the four literals of the callers\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorRequest {
    /// Closes the cursor and recentres it.
    Reset = 0,
    /// Opens the cursor.
    Start = 1,
    /// Parks an open cursor.
    Suspend = 2,
    /// Takes a parked cursor back.
    Resume = 3,
}

/// Changes the cursor's state (`func_80801B64`).
#[doc(alias = "func_80801B64_bsfirstp")]
pub fn request_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot, request: CursorRequest) {
    match request {
        CursorRequest::Reset => reset_cursor(world, player),
        CursorRequest::Start => start_cursor(world, player),
        CursorRequest::Suspend => suspend_cursor(world, player),
        CursorRequest::Resume => resume_cursor(world, player),
    }
}

/// Closes the cursor: idle display, centred, state off (`func_80801BDC`).
#[doc(alias = "func_80801BDC_bsfirstp")]
pub fn reset_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    recentre_cursor(world, player);
    memory_mut(world, player).cursor_state = 0;
}

/// Parks an open cursor: the state and the aim are saved and the cursor is idle
/// (`func_80801C18`). A cursor that is off or parked stays as it is.
#[doc(alias = "func_80801C18_bsfirstp")]
pub fn suspend_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let state = memory(world, player).cursor_state;
    if state == 0 || state == 2 {
        return;
    }
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    let block = memory_mut(world, player);
    block.saved_cursor_state = state;
    block.cursor_state = 2;
    block.saved_cursor_aim = block.cursor_aim;
    block.cursor_aim = 0;
}

/// Takes a parked cursor back (`func_80801C74`): off stays off; on is recentred and gets its
/// aim back. Any other saved state, and a cursor that is not parked, change nothing.
#[doc(alias = "func_80801C74_bsfirstp")]
pub fn resume_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    if block.cursor_state != 2 {
        return;
    }
    match block.saved_cursor_state {
        0 => block.cursor_state = 0,
        1 => {
            block.cursor_state = 1;
            recentre_cursor(world, player);
            match memory(world, player).saved_cursor_aim {
                0 => {
                    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
                    set_cursor_aim(world, player, false);
                }
                1 => {
                    set_egg_cursor_mode(world, player, EggCursorMode::Aiming);
                    set_cursor_aim(world, player, true);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// Opens the cursor: on, the toggle at its first step, idle display, no aim
/// (`func_80801D30`).
#[doc(alias = "func_80801D30_bsfirstp")]
pub fn start_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.cursor_state = 1;
    block.cursor_toggle = 0;
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    set_cursor_aim(world, player, false);
}

/// Puts the cursor in the middle of the screen and clears its blend and its edge push
/// (`func_80801D70`).
#[doc(alias = "func_80801D70_bsfirstp")]
pub fn recentre_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.cursor = CURSOR_CENTRE;
    block.cursor_blend = 0.0;
    block.edge_push = [0.0, 0.0];
    let [x, y] = CURSOR_CENTRE;
    world.player_mut(player).egg_cursor.set_position(x, y);
}

/// Sets whether the cursor aims (`func_80802438`).
#[doc(alias = "func_80802438_bsfirstp")]
pub fn set_cursor_aim<W: PlayersState>(world: &mut W, player: PlayerSlot, aims: bool) {
    memory_mut(world, player).cursor_aim = i32::from(aims);
}

/// Resets the pitch to the automatic pitch's target, without a rate (`func_808067B0`).
#[doc(alias = "func_808067B0_bsfirstp")]
pub fn reset_pitch<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.pitch = block.auto_pitch.target;
    block.pitch_rate = [0.0, 0.0];
}

/// The automatic pitch's target (`func_80809D94`).
#[must_use]
#[doc(alias = "func_80809D94_bsfirstp")]
pub fn auto_pitch_target<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    memory(world, player).auto_pitch.target
}

/// Sets the automatic pitch's state and clears its latch (`func_80809DA0`). State 0 is taken
/// only while the state is negative.
#[doc(alias = "func_80809DA0_bsfirstp")]
pub fn set_auto_pitch<W: PlayersState>(world: &mut W, player: PlayerSlot, state: i32) {
    let auto_pitch = &mut memory_mut(world, player).auto_pitch;
    if state == 0 && auto_pitch.state >= 0 {
        return;
    }
    auto_pitch.state = state;
    auto_pitch.latch = 0;
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Probe, SLOT};
    use super::*;

    fn state(world: &Probe) -> (i32, i32, i32, i32) {
        let memory = memory(world, SLOT);
        (
            memory.cursor_state,
            memory.cursor_aim,
            memory.saved_cursor_state,
            memory.saved_cursor_aim,
        )
    }

    #[test]
    fn starting_opens_the_cursor_without_aim() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).cursor_aim = 1;
        request_cursor(&mut world, SLOT, CursorRequest::Start);
        assert_eq!(state(&world), (1, 0, 0, 0));
        assert_eq!(world.player(SLOT).egg_cursor.mode, EggCursorMode::Idle);
    }

    #[test]
    fn resetting_recentres_and_turns_the_state_off() {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.cursor_state = 1;
        block.cursor = [1.0, 2.0];
        block.cursor_blend = 0.5;
        block.edge_push = [3.0, 4.0];
        request_cursor(&mut world, SLOT, CursorRequest::Reset);
        let block = memory(&world, SLOT);
        assert_eq!(block.cursor_state, 0);
        assert_eq!(block.cursor, CURSOR_CENTRE);
        assert_eq!(block.cursor_blend, 0.0);
        assert_eq!(block.edge_push, [0.0, 0.0]);
    }

    #[test]
    fn suspending_parks_an_open_cursor_and_resuming_takes_it_back() {
        let mut world = Probe::new();
        request_cursor(&mut world, SLOT, CursorRequest::Start);
        set_cursor_aim(&mut world, SLOT, true);
        request_cursor(&mut world, SLOT, CursorRequest::Suspend);
        assert_eq!(state(&world), (2, 0, 1, 1));
        request_cursor(&mut world, SLOT, CursorRequest::Resume);
        assert_eq!(state(&world), (1, 1, 1, 1));
        assert_eq!(world.player(SLOT).egg_cursor.mode, EggCursorMode::Aiming);
    }

    #[test]
    fn suspending_a_closed_or_parked_cursor_changes_nothing() {
        for closed in [0, 2] {
            let mut world = Probe::new();
            memory_mut(&mut world, SLOT).cursor_state = closed;
            request_cursor(&mut world, SLOT, CursorRequest::Suspend);
            assert_eq!(state(&world), (closed, 0, 0, 0));
        }
    }

    #[test]
    fn resuming_a_cursor_that_is_not_parked_changes_nothing() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).cursor_state = 1;
        request_cursor(&mut world, SLOT, CursorRequest::Resume);
        assert_eq!(state(&world), (1, 0, 0, 0));
    }

    #[test]
    fn the_pitch_resets_to_the_automatic_pitchs_target() {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.auto_pitch.target = 12.5;
        block.pitch = 1.0;
        block.pitch_rate = [2.0, 3.0];
        reset_pitch(&mut world, SLOT);
        assert_eq!(auto_pitch_target(&world, SLOT), 12.5);
        let block = memory(&world, SLOT);
        assert_eq!((block.pitch, block.pitch_rate), (12.5, [0.0, 0.0]));
    }

    #[test]
    fn the_automatic_pitch_state_zero_is_taken_only_below_zero() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).auto_pitch.state = 1;
        memory_mut(&mut world, SLOT).auto_pitch.latch = 5;
        set_auto_pitch(&mut world, SLOT, 0);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 1);
        assert_eq!(memory(&world, SLOT).auto_pitch.latch, 5);
        memory_mut(&mut world, SLOT).auto_pitch.state = -1;
        set_auto_pitch(&mut world, SLOT, 0);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 0);
        set_auto_pitch(&mut world, SLOT, 2);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 2);
        assert_eq!(memory(&world, SLOT).auto_pitch.latch, 0);
    }
}
