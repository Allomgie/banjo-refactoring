//! The game modes and the main game loop (`bt_game::session`).
//!
//! This is the session's root: the state [`Session`] and the traits its
//! functions reach the rest of the game through. The files of the root are
//!
//! - `main_loop` (`core1/1E29B60.c`): the boot, the step of one frame, the
//!   main mode and its pending switch, the start map;
//! - `game` (`core2/1E80A70.c`, the session part): the game-mode machine
//!   over [`GameCore`](bt_game_core::world::manager::GameCore): the mode
//!   switch, the start and the shutdown of the game, the update of a frame,
//!   the getters of the state;
//! - [`game_init`] (`overlays/gc/game.c`): the set-up and the shutdown of the
//!   game's subsystems;
//! - [`start_maps`] (`overlays/co/section.c`): the two maps a game starts on.
//!
//! The functions are free functions generic over a bundle of service traits
//! (5-0 K3). Every callee that is not a plain accessor of the state the
//! function owns ([`Session`], [`GameCore`](bt_game_core::world::manager::GameCore))
//! is one method of a narrow trait, named after the original it replaces, so
//! that the oracle stubs it at its address and the concrete world forwards it
//! to its owner.
//!
//! # Dropped calls
//!
//! The port has no heap, no overlay loader and no tamper checks (D-13, D-20,
//! D-21); the calls that belong to them are not ported:
//!
//! - the tidy thread (`func_80013430`, `func_800133A0`) and the defragmentation
//!   `func_800A71E0` (its first call, the second release of the deferred
//!   assets, stays: [`ManagerWorld::unload_map`](bt_game_core::world::manager::ManagerWorld::unload_map)
//!   and [`GameServices::release_deferred_assets`] carry it);
//! - the boot's heap calls (`func_8001E7E8`, `heap_setup`, `func_800E692C`),
//!   the overlay table's set-up (`func_800815CC`) and loader (`func_80019EC0`),
//!   and the compression's boot set-up (`func_8001C1C0`, `func_801168F0`);
//! - the overlay ageing of every frame (`func_8008160C`);
//! - the code check (`do_crc_check`, with its time test `func_800D9004`) and its
//!   start (`init_crc_check`): the anti-tamper code of D-21;
//! - the two marker words the boot stores (`D_80043388` +0x400, +0x404, and
//!   `D_800459D8`): nothing reads them;
//! - the endless loop of the main thread (`func_800124EC`) and the thread's
//!   creation: the driver of the frame (B-4) calls [`boot`] once and
//!   [`run_frame`] every frame.

mod game;
pub mod game_init;
mod main_loop;
pub mod start_maps;

use bt_game_core::actors::framework::world::PlatformWorld as FrameworkPlatformWorld;

pub use self::game::{
    GameServices, GameWorld, SpecialSequenceServices, game_mode, game_running, game_timer,
    mark_memory_purged, memory_purged, mode_after_load, set_game_mode, shut_down_game, start_game,
    step_frame_time, update_game,
};
pub use self::main_loop::{
    MainLoop, MainLoopServices, MainLoopWorld, MainMode, boot, main_mode, request_intro,
    request_main_mode, request_new_game, run_frame, set_start_map, switch_main_mode,
};

/// The state of the session that no other module owns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    /// The main loop's three globals.
    pub main: MainLoop,
}

/// Access to the session's state (the world owns it).
pub trait SessionState {
    /// The session.
    fn session(&self) -> &Session;
    /// The session, to change.
    fn session_mut(&mut self) -> &mut Session;
}

/// The resets that more than one file of the session makes.
pub trait ResetServices {
    /// Sets the frame counter back to zero (`func_80012128`).
    fn reset_frame_counter(&mut self);

    /// Sets the primary random sequence back (`func_800DC310`).
    fn reset_primary_rng(&mut self);

    /// Sets the numbering of the markers back (`func_800EBB5C`).
    fn reset_marker_numbers(&mut self);
}

/// The session's calls into the platform (`bt_platform`: the operating system,
/// the video and audio devices, the controller packs, the debugger).
///
/// One method per original; the host that drives the game answers them. The
/// wait for the graphics task (`func_8001A2B0`) is the framework's
/// [`wait_for_graphics`](FrameworkPlatformWorld::wait_for_graphics).
pub trait PlatformWorld: FrameworkPlatformWorld {
    /// Stores the size of the memory (`osGetMemSize`, `D_800459D0`).
    fn record_memory_size(&mut self);

    /// Starts the copy protection's thread (`func_8001DDF0`).
    fn start_copy_protection(&mut self);

    /// Starts the video (`func_80014FE8`).
    fn start_video(&mut self);

    /// Allocates the frame buffers (`func_80014E6C`).
    fn allocate_framebuffers(&mut self);

    /// Allocates the depth buffer (`func_8001A080`).
    fn allocate_depth_buffer(&mut self);

    /// Starts the graphics scheduler (`func_8001A2D0`).
    fn start_scheduler(&mut self);

    /// Places the end of the code (`func_800121D0`).
    fn place_code_end(&mut self);

    /// Starts the controllers (`func_80016734`).
    fn start_controllers(&mut self);

    /// Starts the controller packs (`func_800184E8`).
    fn start_controller_paks(&mut self);

    /// Starts the audio (`func_800125B0`).
    fn start_audio(&mut self);

    /// Clears the frame buffers (`func_800155BC`).
    fn clear_framebuffers(&mut self);

    /// Lets go of the frame's synchronisation (`func_8001A290`).
    fn release_frame_sync(&mut self);

    /// Serves the copy protection's request (`func_8001E010`).
    fn service_copy_protection(&mut self);

    /// Whether the crash debugger waits to run (the test of `D_8011A3F4` and
    /// `D_8011A3F0`).
    fn crash_debugger_pending(&mut self) -> bool;

    /// Steps the crash debugger (`func_800A8278`).
    fn step_crash_debugger(&mut self);

    /// The copy protection's byte, 0 for a genuine cartridge
    /// (`func_8001E204`; [`SessionWorld::population_suppressed`] forwards it).
    ///
    /// [`SessionWorld::population_suppressed`]: bt_game_core::session::SessionWorld::population_suppressed
    fn copy_protection_byte(&mut self) -> u8;

    /// The processor's cycle counter (`osGetCount`).
    fn real_time_count(&mut self) -> u32;
}

/// The frame's draw, which the frame renderer of `bt_render` ports later
/// (`func_800A7840`).
pub trait SessionDraw {
    /// Draws the game's frame; `mode` is the original's argument.
    fn draw_frame(&mut self, mode: i32);
}

/// What the session calls in the front ends (the file select, the status of
/// the running game and the attract mode: other units of the session).
pub trait FrontEndWorld {
    /// Sets the multiplayer set-up to its defaults
    /// (`_gcstatusDll_entrypoint_0`).
    fn set_multiplayer_defaults(&mut self);

    /// Applies the saved set-up of the game (`func_800D37FC`).
    fn apply_saved_setup(&mut self);

    /// Resets the set-up of the game (`func_800D3970`).
    fn reset_setup(&mut self);

    /// Clears the attract mode's playlist (`_gsattract_entrypoint_4`).
    fn clear_attract_playlist(&mut self);
}
