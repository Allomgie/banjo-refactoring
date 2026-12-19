//! The set-up and the shutdown of the game's subsystems (`overlays/gc/game.c`,
//! module `session::game_init`): [`init_game`] sets about twenty of them up in
//! a fixed order and starts a new game, [`free_game`] shuts them down again.
//!
//! # Equivalence decisions
//!
//! - **\[D\] Dropped calls.** The heap functions of the inventory
//!   (`func_800D1510`'s allocation, `func_800D1604`) are the language's
//!   allocation; the collectibles' second entry point
//!   (`_gccollectDll_entrypoint_3`) is empty. Neither is called.
//! - **The argument of [`init_game`]** is only tested: a new game applies the
//!   saved set-up and the fix-ups.

use super::{FrontEndWorld, ResetServices};

/// What the set-up and the shutdown call (each method is one original).
pub trait GameInitServices: FrontEndWorld + ResetServices {
    /// Sets the controllers' pads back (`func_80016864`).
    fn reset_pads(&mut self);

    /// Sets the first block of the progress back (`func_800DA0B4`).
    fn reset_first_progress_block(&mut self);

    /// Sets the second block of the progress back (`func_800DA0D8`).
    fn reset_second_progress_block(&mut self);

    /// Sets the party up (`func_800F8E08`, `init_party`).
    fn init_party(&mut self);

    /// Sets the players back for a new game (`func_8009E8D4`).
    fn reset_players_for_game(&mut self);

    /// Sets the HUD's counters back (`func_800D2438`).
    fn reset_counters(&mut self);

    /// Sets the collectibles' item counts back (`func_800D1510`).
    fn reset_items(&mut self);

    /// Sets the levels' play times back (`func_800DACD0`).
    fn reset_level_times(&mut self);

    /// Clears the flags of every collectible (`_gccollectDll_entrypoint_2`).
    fn clear_all_collectible_flags(&mut self);

    /// Sets the taxi pack back (`func_800CB618`).
    fn reset_taxi_pack(&mut self);

    /// Sets the records back (`func_800D2014`).
    fn reset_records(&mut self);

    /// Forgets the air the players hold (`func_800CEF6C`).
    fn forget_air(&mut self);

    /// Sets the throttle's words back (`func_800C7170`).
    fn reset_throttle(&mut self);

    /// Carries out the fix-ups of a started game (`_gcgamefix_entrypoint_0`).
    fn apply_game_fixups(&mut self);

    /// Sets the health display back (`func_800A1364`).
    fn reset_health_display(&mut self);

    /// Applies the cheats' capacities, or removes them when `enable` is 0
    /// (`func_800D3FD4`).
    fn apply_cheat_capacities(&mut self, enable: i32);

    /// Refreshes the HUD's counter of every item (`func_800D162C`).
    fn refresh_all_items(&mut self);

    /// Stops the theme music (`func_800FE4E4`).
    fn stop_theme(&mut self);

    /// Ends the taxi pack's map (`func_800CB610`).
    fn taxi_pack_map_end(&mut self);

    /// Sets the players back for the session (`func_8009E8B4`).
    fn reset_players_for_session(&mut self);

    /// Frees the party (`func_800F8DD8`).
    fn free_party(&mut self);

    /// Frees the progress flags' blocks (`func_800DA188`).
    fn free_flag_blocks(&mut self);
}

/// Everything the set-up and the shutdown reach.
pub trait GameInitWorld: GameInitServices {}

impl<W: GameInitServices> GameInitWorld for W {}

/// Sets the game's subsystems up; with `with_fixups` it is a new game and the
/// saved set-up and the fix-ups apply (`_gcgame_entrypoint_0`).
#[doc(alias = "_gcgame_entrypoint_0")]
#[doc(alias = "gcgame_entrypoint_0")]
pub fn init_game<W: GameInitWorld>(world: &mut W, with_fixups: bool) {
    world.reset_pads();
    world.reset_primary_rng();
    world.reset_marker_numbers();
    world.reset_frame_counter();
    world.reset_first_progress_block();
    world.reset_second_progress_block();
    world.init_party();
    world.reset_players_for_game();
    world.reset_counters();
    world.reset_items();
    world.reset_level_times();
    world.clear_all_collectible_flags();
    world.reset_taxi_pack();
    world.reset_records();
    world.forget_air();
    world.reset_throttle();
    if with_fixups {
        world.apply_saved_setup();
        world.apply_game_fixups();
    }
    world.reset_health_display();
    world.apply_cheat_capacities(0);
    world.refresh_all_items();
}

/// Shuts the game's subsystems down (`_gcgame_entrypoint_1`).
#[doc(alias = "_gcgame_entrypoint_1")]
#[doc(alias = "gcgame_entrypoint_1")]
pub fn free_game<W: GameInitWorld>(world: &mut W) {
    world.stop_theme();
    world.taxi_pack_map_end();
    world.reset_players_for_session();
    world.free_party();
    world.free_flag_blocks();
}
