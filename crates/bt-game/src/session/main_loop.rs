//! The main loop of the game (`core1/1E29B60.c`): the boot, the step of one
//! frame, the main mode and the switch of it, and the map the game starts on.
//!
//! The *main mode* is the loop's own mode: 0 before the game starts, 1 while
//! the game runs ([`MainMode::GAME`]). It is not the game mode of the game's
//! block (`GameCore::mode`: loading, playing, paused). A switch of the main
//! mode is asked for with [`request_main_mode`] and carried out at the end of
//! the frame.
//!
//! # Equivalence decisions
//!
//! - **The loop is the driver's.** The original's thread entry runs the boot
//!   once and the step forever; here the driver calls [`boot`] and then
//!   [`run_frame`] once per frame.
//! - **\[D\] Dropped calls** are listed in the module doc of
//!   [`session`](super).

use super::game::{GameWorld, game_mode, shut_down_game, start_game, step_frame_time, update_game};
use super::start_maps::{intro_map, new_game_map};
use super::{PlatformWorld, ResetServices, SessionDraw, SessionState};
use bt_game_core::world::manager::{GameCore, MapId};

/// The mode of the main loop (T3, `D_80043380`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MainMode(pub u8);

impl MainMode {
    /// The mode the boot stores before the first switch.
    pub const NONE: Self = Self(0);
    /// The game runs.
    pub const GAME: Self = Self(1);
}

/// The main loop's state (T2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MainLoop {
    /// `D_80043380`.
    pub main_mode: MainMode,
    /// `D_80043384`: the switch the end of the frame carries out, as the mode
    /// plus one; 0 for none.
    pub pending_main_mode: u8,
    /// `D_800459CC`: the map [`start_game`] loads.
    pub start_map: MapId,
}

/// What the boot and the step of a frame call besides the session's own
/// functions (each method is one original).
pub trait MainLoopServices: SessionState + PlatformWorld + SessionDraw + ResetServices {
    /// Carries out the cache's deferred releases of the frame before
    /// (`func_800D5E74`, `SlotTable::flush_deferred`).
    #[doc(alias = "func_800D5E74")]
    fn flush_deferred_assets(&mut self);

    /// Starts the frame's arenas (`func_8001A3A0`, `FrameArenas::start`).
    fn start_frame_arenas(&mut self);

    /// Empties the aged cache (`func_800D66AC`, `AgedCache::reset`).
    fn reset_aged_cache(&mut self);

    /// Sets the asset cache up (`func_800D5D70`, `AssetCache::init`).
    fn init_asset_cache(&mut self);

    /// Forgets every screen transition (`func_800C929C`,
    /// `TransitionPool::forget_all`).
    fn forget_all_transitions(&mut self);

    /// Sets the population up (`func_800A5BE0`, `init_population`).
    fn init_population(&mut self);

    /// Clears the paths' step-again mark (`func_800D740C`,
    /// `clear_step_again`).
    fn clear_step_again(&mut self);

    /// Counts one frame (`D_800459C8 += 1`, `FrameCounter::advance`).
    fn advance_frame_counter(&mut self);

    /// Advances the rumble's clock (`func_80018444`, `Rumble::advance_elapsed`).
    fn advance_rumble(&mut self);

    /// Ends the frame of the actors (`func_800A5D1C`, `end_frame`).
    fn end_frame(&mut self);
}

/// Everything the main loop reaches.
pub trait MainLoopWorld: MainLoopServices + GameWorld {}

impl<W> MainLoopWorld for W where W: MainLoopServices + GameWorld {}

/// Carries out the cache's deferred releases (`func_8001207C`).
#[doc(alias = "func_8001207C")]
fn flush_assets<W: MainLoopServices>(world: &mut W) {
    world.flush_deferred_assets();
}

/// Switches the main mode: leaves the old one, goes to the new one and, for
/// the game, starts it on the start map (`func_8001209C`).
#[doc(alias = "func_8001209C")]
pub fn switch_main_mode<W: MainLoopWorld>(world: &mut W, mode: MainMode) {
    let old = main_mode(world);
    world.wait_for_graphics();
    world.clear_framebuffers();
    if old == MainMode::GAME {
        shut_down_game(world);
    }
    flush_assets(world);
    world.session_mut().main.main_mode = mode;
    if mode == MainMode::GAME {
        let map = world.session().main.start_map;
        start_game(world, map);
    }
}

/// Starts the game on the intro (`func_80012134`).
#[doc(alias = "func_80012134")]
pub fn request_intro<W: MainLoopWorld>(world: &mut W) {
    set_start_map(world, intro_map());
    request_main_mode(world, MainMode::GAME);
}

/// Starts the game on Spiral Mountain (`func_80012164`).
#[doc(alias = "func_80012164")]
pub fn request_new_game<W: MainLoopWorld>(world: &mut W) {
    set_start_map(world, new_game_map());
    request_main_mode(world, MainMode::GAME);
}

/// Sets every subsystem up, then starts the game on the intro
/// (`func_80012214`).
#[doc(alias = "func_80012214")]
pub fn boot<W: MainLoopWorld>(world: &mut W) {
    world.record_memory_size();
    world.start_copy_protection();
    world.start_video();
    world.allocate_framebuffers();
    world.allocate_depth_buffer();
    world.start_scheduler();
    world.place_code_end();
    world.start_controllers();
    world.start_controller_paks();
    world.start_audio();
    world.start_frame_arenas();
    world.reset_aged_cache();
    world.init_asset_cache();
    world.set_multiplayer_defaults();
    world.forget_all_transitions();
    world.session_mut().main.main_mode = MainMode::NONE;
    world.reset_frame_counter();
    world.init_population();
    world.clear_step_again();
    set_start_map(world, intro_map());
    switch_main_mode(world, MainMode::GAME);
}

/// Updates the game and draws its frame (`func_800123BC`).
#[doc(alias = "func_800123BC")]
fn game_frame<W: MainLoopWorld>(world: &mut W) {
    if update_game(world) {
        world.draw_frame(0);
    }
    world.end_frame();
}

/// One frame of the main loop (`func_800123F4`): the driver calls it once per
/// frame.
#[doc(alias = "func_800123F4")]
pub fn run_frame<W: MainLoopWorld>(world: &mut W) {
    flush_assets(world);
    let in_game = main_mode(world) == MainMode::GAME;
    if !(in_game && game_mode(world) == GameCore::MODE_PAUSED) {
        world.advance_frame_counter();
    }
    if main_mode(world) == MainMode::GAME {
        step_frame_time(world);
    }
    world.update_input();
    world.advance_rumble();
    if main_mode(world) == MainMode::GAME {
        game_frame(world);
    }
    world.service_copy_protection();
    let pending = world.session().main.pending_main_mode;
    if pending != 0 {
        switch_main_mode(world, MainMode(pending - 1));
        world.session_mut().main.pending_main_mode = 0;
    }
}

/// Asks for a switch of the main mode at the end of the frame
/// (`func_80012520`).
#[doc(alias = "func_80012520")]
pub fn request_main_mode<W: SessionState>(world: &mut W, mode: MainMode) {
    world.session_mut().main.pending_main_mode = mode.0 + 1;
}

/// The main mode (`func_80012530`).
#[doc(alias = "func_80012530")]
pub fn main_mode<W: SessionState>(world: &W) -> MainMode {
    world.session().main.main_mode
}

/// Sets the map [`start_game`] loads (`func_8001253C`).
#[doc(alias = "func_8001253C")]
pub fn set_start_map<W: SessionState>(world: &mut W, map: MapId) {
    world.session_mut().main.start_map = map;
}
