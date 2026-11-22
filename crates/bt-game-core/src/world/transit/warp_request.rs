//! The warp request: what asks the game to load another map and how
//! (`func_800A791C` to `func_800A8264`, `core2/1E80A70.c`).
//!
//! Step `rest_transit` of wave 4b ports the 17 functions of the TU that the
//! mapping gives to `bt_game::world::transit` (F12 to F27 of `g1/transit.md`;
//! the table gives each original and its Rust item). The request's record
//! [`WarpRequest`] and the game's block [`GameCore`] belong to
//! `world::manager` (Q-4b-5); their methods are written here, as inherent
//! `impl` blocks of the one crate.
//!
//! | Original | Port |
//! |---|---|
//! | `func_800A7584`, `func_800A7FB4` | [`GameCore::queue_mode`] |
//! | `func_800A8230`, `func_800A8240`, `func_800A824C` | [`GameCore::set_keep_level`], [`GameCore::clear_keep_level`], [`GameCore::keep_level`] |
//! | `func_800A7A5C`, `func_800A7A6C`, `func_800A7B18`, `func_800A8264` | [`WarpRequest::reload_level_on_next_warp`], [`WarpRequest::set_target`], [`WarpRequest::set_kind`], [`WarpRequest::is_pending`] |
//! | `func_800A791C`, `func_800A794C`, `func_800A7990` | [`request_warp_with_reset`], [`request_return_warp`], [`request_warp`] |
//! | `func_800A79D4`, `func_800A7A18` | [`target_warp_with_reset`], [`target_warp_with_level_reload`] |
//! | `func_800A7A90`, `func_800A7AD4` | [`set_warp_transition`], [`set_listed_warp_transition`] |
//! | `func_800A81C4` | [`warp_changes_level`] |
//!
//! Original globals: `D_80127630` is [`ManagerWorld::game`] (`world::manager`'s
//! block: state, not a call), the part +0x10 to +0x18 of it
//! [`GameCore::warp`].
//!
//! Equivalence decisions:
//!
//! - **\[E\] Narrowing stores.** The request's fields are the original's
//!   bytes and halfwords: a store of an `int` keeps its low byte (the
//!   transition, the entrance, the kind, the queued mode, the transition's
//!   list entry) or its low halfword (the target map, which is the
//!   unsigned [`MapId`] here). A test on the whole `int` is made before the
//!   store narrows it: the transition 256 is stored as 0 and still asks the
//!   screen for its transition.
//! - **\[E\] The three targets stay three functions** ([`target_warp_with_reset`],
//!   [`target_warp_with_level_reload`], [`WarpRequest::set_target`]): they
//!   differ in the two flag bytes and in the call they make, and each is
//!   compared with its own original.
//! - **\[E\] The level theme is asked twice** by [`request_return_warp`]: once by
//!   the function itself and once through [`target_warp_with_level_reload`],
//!   as the original does. [`request_warp`] asks once (its target setter
//!   makes no call).
//! - **\[E\] `int` without a result.** `func_800A794C` is declared `int` and
//!   returns nothing; the callers do not read a result. K&R: `func_800A7FB4`
//!   passes its own two arguments on to `func_800A7584`, and `func_800A794C`,
//!   `func_800A7990` and `func_800A7A18` pass the map that is still in its
//!   register to the level theme's switch (`func_800FE8EC`): the port passes
//!   them explicitly.
//! - **\[E\] The map, as an `int`.** The theme's switch gets the map as the
//!   `int` the caller passed (the unsigned halfword). The map the request
//!   holds is read back by [`warp_changes_level`] as the level table's
//!   argument: the original's halfword is signed (`s16`), the port's
//!   [`MapId`] is not; they differ from the map 0x8000 on, and no map of the
//!   game is above 0x1FF.

use crate::actors::framework::world::{MusicWorld, ScreenEffectWorld};
use crate::world::manager::{GameCore, ManagerWorld, MapId, WarpKind, WarpRequest};

impl GameCore {
    /// F12 \[fixed\]. Queues a change of the game's mode for the next
    /// update: the low byte of the mode plus one, and of the second
    /// argument. `func_800A7FB4` is the same call (K&R: its two arguments
    /// pass through) and has no caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A7584")]
    #[doc(alias = "func_800A7FB4")]
    pub fn queue_mode(&mut self, mode: i32, fade_in: i32) {
        self.queued_mode = mode.wrapping_add(1) as u8;
        self.queued_mode_fade_in = fade_in as u8;
    }

    /// F24 \[fixed\]. The next change of map keeps the level.
    #[doc(alias = "func_800A8230")]
    pub fn set_keep_level(&mut self) {
        self.keep_level = 1;
    }

    /// F25 \[fixed\]. The next change of map leaves and enters the level as
    /// usual.
    #[doc(alias = "func_800A8240")]
    pub fn clear_keep_level(&mut self) {
        self.keep_level = 0;
    }

    /// F26 \[fixed\]. The halfword as it is.
    #[doc(alias = "func_800A824C")]
    pub fn keep_level(&self) -> i16 {
        self.keep_level
    }
}

impl WarpRequest {
    /// F18 \[fixed\]. Makes the next plain warp reload the level.
    #[doc(alias = "func_800A7A5C")]
    pub fn reload_level_on_next_warp(&mut self) {
        self.reload_level_next = 1;
    }

    /// F19 \[fixed\]. A plain target: the level is reloaded only if the
    /// one-shot byte asks for it (which is used up); no reset of the game.
    #[doc(alias = "func_800A7A6C")]
    pub fn set_target(&mut self, map: MapId, entrance: i32) {
        self.reload_level = self.reload_level_next;
        self.reset_game = 0;
        self.map = map;
        self.entrance = entrance as u8;
        self.reload_level_next = 0;
    }

    /// F22 \[fixed\]. Stores the low byte of the kind \[O2\].
    #[doc(alias = "func_800A7B18")]
    pub fn set_kind(&mut self, kind: u32) {
        self.kind = WarpKind(kind as u8);
    }

    /// F27 \[fixed\]. Whether a warp is asked for: the kind is not 0.
    #[doc(alias = "func_800A8264")]
    pub fn is_pending(&self) -> bool {
        self.kind != WarpKind::NONE
    }
}

/// What the warp's setters reach: the game's block, the music (the level
/// theme, the theme's stop) and the screen's transitions.
pub trait WarpWorld: ManagerWorld + MusicWorld + ScreenEffectWorld {}

impl<W: ManagerWorld + MusicWorld + ScreenEffectWorld> WarpWorld for W {}

/// F13 \[fixed\]. A warp that resets the game: the target, the transition, the
/// kind `PLAY`.
#[doc(alias = "func_800A791C")]
pub fn request_warp_with_reset<W: WarpWorld>(
    world: &mut W,
    map: MapId,
    entrance: i32,
    transition: i32,
) {
    target_warp_with_reset(world, map, entrance);
    set_warp_transition(world, transition);
    world.game_mut().warp.set_kind(u32::from(WarpKind::PLAY.0));
}

/// F14 \[fixed\]. A warp back to a return point: the level theme's switch
/// (asked twice: here and by the target's setter), a level-reloading
/// target, the transition, the kind `PLAY`. \[D\]: `int` without a result.
#[doc(alias = "func_800A794C")]
pub fn request_return_warp<W: WarpWorld>(
    world: &mut W,
    map: MapId,
    entrance: i32,
    transition: i32,
) {
    world.switch_level_theme(i32::from(map.0));
    target_warp_with_level_reload(world, map, entrance);
    set_warp_transition(world, transition);
    world.game_mut().warp.set_kind(u32::from(WarpKind::PLAY.0));
}

/// F15 \[fixed\]. A plain warp: the level theme's switch, the plain target,
/// the transition, the kind `PLAY`.
#[doc(alias = "func_800A7990")]
pub fn request_warp<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32, transition: i32) {
    world.switch_level_theme(i32::from(map.0));
    world.game_mut().warp.set_target(map, entrance);
    set_warp_transition(world, transition);
    world.game_mut().warp.set_kind(u32::from(WarpKind::PLAY.0));
}

/// F16 \[fixed\]. Stops the theme, then the target with a reset of the game
/// and no forced level reload.
#[doc(alias = "func_800A79D4")]
pub fn target_warp_with_reset<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32) {
    world.stop_theme();
    let request = &mut world.game_mut().warp;
    request.reset_game = 1;
    request.reload_level = 0;
    request.map = map;
    request.entrance = entrance as u8;
}

/// F17 \[fixed\]. Switches the level theme, then the target with a level
/// reload and no reset. K&R: the map for the theme is the one in the
/// register.
#[doc(alias = "func_800A7A18")]
pub fn target_warp_with_level_reload<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32) {
    world.switch_level_theme(i32::from(map.0));
    let request = &mut world.game_mut().warp;
    request.reset_game = 0;
    request.reload_level = 1;
    request.map = map;
    request.entrance = entrance as u8;
}

/// F20 \[fixed\]. Stores the transition (no list entry) and, for a
/// transition other than 0 while the screen is not covered, starts the exit
/// transition. K&R. The test is on the whole `int`, the store keeps its low
/// byte.
#[doc(alias = "func_800A7A90")]
pub fn set_warp_transition<W: WarpWorld>(world: &mut W, transition: i32) {
    let request = &mut world.game_mut().warp;
    request.transition = transition as u8;
    request.transition_entry = 0;
    if transition != 0 && !world.transition_covers_screen() {
        world.start_exit_transition();
    }
}

/// F21 \[fixed\]. As F20 with an entry of the transition list, which is
/// started instead (the entry as the `int` it came).
#[doc(alias = "func_800A7AD4")]
pub fn set_listed_warp_transition<W: WarpWorld>(world: &mut W, transition: i32, entry: i32) {
    let request = &mut world.game_mut().warp;
    request.transition = transition as u8;
    request.transition_entry = entry as u8;
    if transition != 0 && !world.transition_covers_screen() {
        world.start_listed_transition(entry);
    }
}

/// F23 \[fixed\]. Whether the requested warp leaves the level: a target is
/// set, its level differs from the current map's, and the level is not kept.
/// The level of the target is asked before the current map's.
#[doc(alias = "func_800A81C4")]
pub fn warp_changes_level<W: ManagerWorld>(world: &mut W) -> bool {
    let target = world.game().warp.map;
    if target == MapId::NONE {
        return false;
    }
    let target_level = world.map_level(target);
    let current = world.current_map();
    let current_level = world.map_level(current);
    current_level != target_level && world.game().keep_level == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queued_mode_is_the_low_byte_of_the_mode_plus_one() {
        let mut game = GameCore::default();
        game.queue_mode(3, 1);
        assert_eq!((game.queued_mode, game.queued_mode_fade_in), (4, 1));
        game.queue_mode(255, 256);
        assert_eq!((game.queued_mode, game.queued_mode_fade_in), (0, 0));
        game.queue_mode(-1, -1);
        assert_eq!((game.queued_mode, game.queued_mode_fade_in), (0, 255));
        game.queue_mode(i32::MAX, 0x1FF);
        assert_eq!((game.queued_mode, game.queued_mode_fade_in), (0, 255));
    }

    #[test]
    fn the_keep_level_halfword_is_set_cleared_and_read() {
        let mut game = GameCore::default();
        assert_eq!(game.keep_level(), 0);
        game.set_keep_level();
        assert_eq!(game.keep_level(), 1);
        game.clear_keep_level();
        assert_eq!(game.keep_level(), 0);
        // The getter gives the halfword as it is.
        game.keep_level = 0x100;
        assert_eq!(game.keep_level(), 0x100);
    }

    #[test]
    fn a_plain_target_uses_up_the_one_shot_reload() {
        let mut request = WarpRequest::default();
        request.set_target(MapId(0x12), 0x1FF);
        assert_eq!(
            (
                request.map,
                request.entrance,
                request.reload_level,
                request.reset_game
            ),
            (MapId(0x12), 0xFF, 0, 0)
        );
        request.reload_level_on_next_warp();
        assert_eq!(request.reload_level_next, 1);
        request.set_target(MapId(0x13), 2);
        assert_eq!((request.reload_level, request.reload_level_next), (1, 0));
        request.set_target(MapId(0x14), 2);
        assert_eq!(request.reload_level, 0);
    }

    #[test]
    fn the_kind_keeps_the_low_byte_and_a_warp_is_pending_for_any_kind_but_none() {
        let mut request = WarpRequest::default();
        assert!(!request.is_pending());
        request.set_kind(1);
        assert_eq!(request.kind, WarpKind::PLAY);
        assert!(request.is_pending());
        request.set_kind(0x100);
        assert_eq!(request.kind, WarpKind::NONE);
        assert!(!request.is_pending());
        request.set_kind(0xFFFF_FFFF);
        assert_eq!(request.kind, WarpKind(255));
        assert!(request.is_pending());
    }
}
