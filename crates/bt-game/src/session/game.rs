//! The game-mode machine (`core2/1E80A70.c`, the session's part): the switch
//! of the game's mode, the start and the shutdown of the game, the update of
//! one frame and the getters of the game's block.
//!
//! The *game mode* is `GameCore::mode`: loading ([`GameCore::MODE_LOADING`]),
//! playing, paused or a special sequence. The state lives in the game's block
//! (`D_80127630`, [`GameCore`]), which [`ManagerWorld::game`] gives.
//!
//! # Equivalence decisions
//!
//! - **\[O7\] The order of the stores into the game's block** in
//!   [`start_game`] is the original's, and the calls between them stay in
//!   place.
//! - **The warp's kind is cleared before the switch** on it, in any case; a
//!   kind outside `1..=3` is no warp (the original's switch has no default).
//! - **The special sequence falls through into playing** (the original's
//!   `case 5:` has no `break`): [`set_game_mode`]'s arm for it calls the
//!   playing arm's helper.
//! - **\[D\] Dropped calls** are listed in the module doc of
//!   [`session`](super).

use super::{FrontEndWorld, PlatformWorld, ResetServices, SessionState};
use bt_game_core::session::SessionWorld;
use bt_game_core::world::manager::{GameCore, ManagerWorld, MapId, WarpKind, WorldState};

/// The seconds in the playing mode before the game may be paused.
const PAUSE_DELAY: f32 = 0.6;

/// What the special sequence's unit does for the game modes (`core2/1E831D0.c`
/// is the session unit that follows this one).
pub trait SpecialSequenceServices {
    /// Starts the sequence the mode switch enters (`func_800A9998`).
    fn enter_special_sequence_mode(&mut self);

    /// Ends the sequence the mode switch leaves (`func_800A9AF8`).
    fn leave_special_sequence_mode(&mut self);

    /// Updates the sequence of the frame (`func_800A9A14`).
    fn update_special_sequence(&mut self);

    /// Prepares the sequence a warp of the kind "special sequence" goes to
    /// (`func_800A9924`).
    fn begin_special_sequence_warp(&mut self, map: MapId, entrance: u8);
}

/// What the game modes call besides the session's own functions (each method
/// is one original; the manager's own calls come with [`ManagerWorld`], the
/// session's other leaves with [`SessionWorld`]).
pub trait GameServices: ResetServices {
    /// Throws away the queued timed calls when the game leaves or enters the
    /// pause (`func_800C9B84`).
    #[doc(alias = "func_800C9B84")]
    fn clear_timed_calls(&mut self);

    /// Throws away the queued timed calls when the game shuts down
    /// (`func_800CA060`, the same function under another address).
    #[doc(alias = "func_800CA060")]
    fn clear_timed_calls_at_shutdown(&mut self);

    /// Closes the pause menu (`func_800C0920`).
    fn close_pause_menu(&mut self);

    /// Opens the pause menu (`func_800C08F8`).
    fn open_pause_menu(&mut self);

    /// Updates the open pause menu; nonzero when it closes (`func_800C0948`).
    fn update_pause_menu(&mut self) -> i32;

    /// Whether the pause button is pressed (`func_800C0A34`).
    fn pause_pressed(&mut self) -> bool;

    /// Starts the main entry of the screen transitions
    /// (`func_800C9598`, `TransitionPool::start_main_entry`).
    fn start_main_transition(&mut self);

    /// Reads the controllers (`func_8001608C`, `InputState::update`).
    fn update_input(&mut self);

    /// Whether the main transition covers the screen (`func_800C9510`).
    fn main_transition_covers_screen(&mut self) -> bool;

    /// The frame's time step in seconds (`func_800D8FF8`).
    fn delta(&mut self) -> f32;

    /// The retraces the last frame took (`func_80014F4C`).
    fn retraces_last_frame(&mut self) -> i32;

    /// Starts the frame time over (`func_800D8F84`, `FrameTime::reset`).
    fn reset_frame_time(&mut self);

    /// Steps the frame time by `retraces` (`func_800D8FA0`,
    /// `FrameTime::update`).
    fn update_frame_time(&mut self, retraces: i32);

    /// Restarts the zone's music track (`func_800C7900`).
    fn restart_zone_track(&mut self);

    /// Updates the sound sources (`func_800C427C`).
    fn update_sound_sources(&mut self);

    /// Runs the music's part of the frame (`func_800FB968`).
    fn update_music_frame(&mut self);

    /// Ends the frame of the actors (`func_800FFC14`, `finish_frame`).
    fn finish_frame(&mut self);

    /// Interrupts every player (`func_800F8850`).
    fn interrupt_all_players(&mut self);

    /// Runs the timed calls that are due (`func_800CA0A8`).
    fn run_due_timed_calls(&mut self);

    /// Updates every screen transition (`func_800C92A8`).
    fn update_transitions(&mut self);

    /// Carries out every queued release of the cache (`func_800D58CC`; what
    /// is left of the defragmentation `func_800A71E0`).
    fn release_deferred_assets(&mut self);

    // The shutdown.

    /// Clears the print state (`func_800B5DF4`).
    fn clear_print_state(&mut self);

    /// Lets the settings go (`func_800DF35C`).
    fn release_settings(&mut self);

    /// Frees the pose buffers (`func_8008B64C`).
    fn free_pose_buffers(&mut self);

    /// Shuts the music's tracks down (`func_800FB908`).
    fn shut_down_music_tracks(&mut self);

    /// Shuts the sound sources down (`func_800C2A90`).
    fn shut_down_sound_sources(&mut self);

    /// Shuts the split screen down (`func_800A8710`).
    fn shut_down_split_screen(&mut self);

    /// Clears the camera's view context (`func_800E4290`).
    fn clear_view_context_last(&mut self);

    /// Clears the cutscene director (`_glcutDll_entrypoint_2`).
    fn clear_cutscene_director(&mut self);

    // The start.

    /// Sets whether the actors spawn after the map is loaded
    /// (`func_800A5CF0`).
    fn set_spawn_after_load(&mut self, value: i32);

    /// Clears the global progress flags (`func_800DA238`).
    fn clear_global_progress(&mut self);

    /// Clears the extra progress flags (`func_800DA268`).
    fn clear_extra_progress(&mut self);

    /// The length of the global settings' image (`_glglobaldata_entrypoint_0`).
    fn settings_image_len(&mut self);

    /// Loads the global settings (`_glglobalsettings_entrypoint_1`).
    fn load_settings(&mut self);

    /// The length of the game's image (`_glgamedata_entrypoint_0`).
    fn image_len(&mut self);

    /// Clears the camera's view context (`func_800E4278`).
    fn clear_view_context_first(&mut self);

    /// Sets the split screen up (`func_800A861C`).
    fn init_split_screen(&mut self);

    /// Sets the sound sources up (`func_800C2A08`).
    fn init_sound_sources(&mut self);

    /// Starts the music's tracks (`func_800FB808`).
    fn start_music_tracks(&mut self);

    /// Prepares the cutscene director (`_glcutDll_entrypoint_3`).
    fn prepare_cutscene_director(&mut self);

    /// Sets the elapsed time of the timed calls back (`func_800CA098`).
    fn reset_timed_elapsed(&mut self);

    /// Builds the font's glyph map (`func_800D34A0`).
    fn build_glyph_map(&mut self);

    /// Fills the default gradient (`func_800B5DD4`).
    fn fill_default_gradient(&mut self);

    /// Starts the settings (`func_800DF38C`).
    fn start_settings(&mut self);

    /// Sets the pose cache up (`func_8008B610`).
    fn initialise_pose_cache(&mut self);
}

/// Everything the game modes reach.
pub trait GameWorld:
    SessionState
    + ManagerWorld
    + SessionWorld
    + PlatformWorld
    + FrontEndWorld
    + GameServices
    + SpecialSequenceServices
{
}

impl<W> GameWorld for W where
    W: SessionState
        + ManagerWorld
        + SessionWorld
        + PlatformWorld
        + FrontEndWorld
        + GameServices
        + SpecialSequenceServices
{
}

/// Switches the game's mode: leaves the old one, stores the new one and
/// enters it. `fade_in` is only tested (`func_800A759C`).
#[doc(alias = "func_800A759C")]
pub fn set_game_mode<W: GameWorld>(world: &mut W, mode: i16, fade_in: i32) {
    let old = game_mode(world);
    leave_mode(world, old, mode);
    world.game_mut().mode = mode;
    match mode {
        GameCore::MODE_LOADING => world.set_world_state(WorldState::LOADING),
        GameCore::MODE_SPECIAL_SEQUENCE => {
            world.enter_special_sequence_mode();
            enter_playing(world, old, fade_in);
        }
        GameCore::MODE_PLAYING => enter_playing(world, old, fade_in),
        GameCore::MODE_PAUSED => {
            world.set_update_enabled(0);
            world.update_input();
            world.open_pause_menu();
        }
        _ => {}
    }
}

/// What leaving `old` for `new` does.
fn leave_mode<W: GameWorld>(world: &mut W, old: i16, new: i16) {
    let (playing, paused) = (GameCore::MODE_PLAYING, GameCore::MODE_PAUSED);
    if (old == playing && new != paused) || (old == paused && new != playing) {
        world.clear_timed_calls();
    }
    if old == paused && new != paused {
        world.close_pause_menu();
    }
    if old == GameCore::MODE_SPECIAL_SEQUENCE {
        world.leave_special_sequence_mode();
    }
}

/// What entering the playing mode does (the special sequence runs it after
/// its own start).
fn enter_playing<W: GameWorld>(world: &mut W, old: i16, fade_in: i32) {
    if old != GameCore::MODE_PAUSED {
        world.set_world_state(WorldState::PLAYING);
    }
    if fade_in != 0 && world.game().warp.transition_entry == 0 {
        world.start_main_transition();
    }
    world.game_mut().pause_delay = 0.0;
}

/// Shuts the game down (`func_800A7B24`).
#[doc(alias = "func_800A7B24")]
pub fn shut_down_game<W: GameWorld>(world: &mut W) {
    set_game_mode(world, GameCore::MODE_LOADING, 0);
    world.clear_print_state();
    world.clear_timed_calls_at_shutdown();
    world.release_settings();
    world.unload_map(false);
    world.release_map(false);
    world.leave_level();
    world.free_game();
    world.free_pose_buffers();
    world.shut_down_music_tracks();
    world.shut_down_sound_sources();
    world.shut_down_split_screen();
    world.clear_view_context_last();
    world.clear_cutscene_director();
}

/// Starts the game on `map` (`func_800A7BB8`).
#[doc(alias = "func_800A7BB8")]
pub fn start_game<W: GameWorld>(world: &mut W, map: MapId) {
    world.set_spawn_after_load(1);
    {
        let game = world.game_mut();
        game.warp.kind = WarpKind::NONE;
        game.warp.map = MapId::NONE;
        game.warp.entrance = 0;
        game.warp.transition = 0;
        game.warp.transition_entry = 0;
        game.warp.reload_level = 0;
        game.warp.reset_game = 0;
        game.queued_mode = 0;
        game.queued_mode_fade_in = 0;
        game.memory_purged = 0;
        game.clear_keep_level();
    }
    world.clear_global_progress();
    world.clear_extra_progress();
    world.settings_image_len();
    world.load_settings();
    world.image_len();
    world.reset_setup();
    world.clear_view_context_first();
    world.init_split_screen();
    world.init_sound_sources();
    world.start_music_tracks();
    world.prepare_cutscene_director();
    world.reset_timed_elapsed();
    world.build_glyph_map();
    world.fill_default_gradient();
    world.start_settings();
    world.initialise_pose_cache();
    world.reset_primary_rng();
    world.release_frame_sync();
    world.reset_frame_time();
    world.clear_attract_playlist();
    world.reset_marker_numbers();
    world.init_game(false);
    {
        let game = world.game_mut();
        game.mode = GameCore::MODE_LOADING;
        game.timer = 0.0;
    }
    world.update_frame_time(0);
    world.enter_level(map, 0);
    world.prepare_map(map);
    world.release_deferred_assets();
    world.load_map(map, 0, false, false);
    world.game_mut().carried_over = 0;
    set_game_mode(world, GameCore::MODE_PLAYING, 1);
}

/// Steps the frame time: by nothing while the game's timer is still zero (its
/// first frame), else by the retraces the last frame took (`func_800A7D30`).
#[doc(alias = "func_800A7D30")]
pub fn step_frame_time<W: GameWorld>(world: &mut W) {
    if world.game().timer == 0.0 {
        world.update_frame_time(0);
    } else {
        let retraces = world.retraces_last_frame();
        world.update_frame_time(retraces);
    }
}

/// Carries out the warp the game's block asks for; whether it changed the map.
fn take_warp<W: GameWorld>(world: &mut W) -> bool {
    if world.main_transition_covers_screen() {
        return false;
    }
    let warp = world.game().warp;
    world.game_mut().warp.kind = WarpKind::NONE;
    match warp.kind {
        WarpKind::PLAY => world.change_map(GameCore::MODE_PLAYING),
        WarpKind::KEEP_MODE => {
            let mode = game_mode(world);
            world.change_map(mode);
        }
        WarpKind::SPECIAL_SEQUENCE => {
            world.begin_special_sequence_warp(warp.map, warp.entrance);
            world.change_map(GameCore::MODE_SPECIAL_SEQUENCE);
        }
        _ => return false,
    }
    true
}

/// Carries out the change of mode the game's block queues.
fn apply_queued_mode<W: GameWorld>(world: &mut W) {
    let game = world.game();
    let (queued, fade_in) = (game.queued_mode, game.queued_mode_fade_in);
    if queued != 0 {
        set_game_mode(world, i16::from(queued) - 1, i32::from(fade_in));
        world.game_mut().queued_mode = 0;
    }
}

/// What a frame does by the game's mode; `world_updated` is the world's
/// answer to its update.
fn update_by_mode<W: GameWorld>(world: &mut W, world_updated: bool) {
    match game_mode(world) {
        GameCore::MODE_SPECIAL_SEQUENCE => world.update_special_sequence(),
        GameCore::MODE_PLAYING => {
            let delta = world.delta();
            world.game_mut().pause_delay += delta;
            if PAUSE_DELAY < world.game().pause_delay && world.pause_pressed() {
                set_game_mode(world, GameCore::MODE_PAUSED, 0);
            } else if !world_updated {
                set_game_mode(world, GameCore::MODE_PLAYING, 1);
            }
        }
        GameCore::MODE_PAUSED if world.update_pause_menu() != 0 => {
            world.set_update_enabled(1);
            world.set_draw_enabled(1);
            set_game_mode(world, GameCore::MODE_PLAYING, 0);
            world.finish_frame();
            world.interrupt_all_players();
        }
        _ => {}
    }
}

/// The update of one frame (`func_800A7D84`); false when a warp changed the
/// map, so that the frame is not drawn.
#[doc(alias = "func_800A7D84")]
pub fn update_game<W: GameWorld>(world: &mut W) -> bool {
    let delta = world.delta();
    world.game_mut().timer += delta;
    if take_warp(world) {
        return false;
    }
    apply_queued_mode(world);
    let world_updated = world.update_world();
    if world.crash_debugger_pending() {
        world.step_crash_debugger();
    }
    world.restart_zone_track();
    world.update_sound_sources();
    world.update_music_frame();
    update_by_mode(world, world_updated);
    if game_running(world) {
        world.run_due_timed_calls();
    }
    world.update_transitions();
    true
}

/// Marks the memory as purged (`func_800A8168`).
#[doc(alias = "func_800A8168")]
pub fn mark_memory_purged<W: ManagerWorld>(world: &mut W) {
    world.game_mut().memory_purged = 1;
}

/// Whether the memory was purged, the halfword as it is (`func_800A8178`).
#[doc(alias = "func_800A8178")]
pub fn memory_purged<W: ManagerWorld>(world: &W) -> i16 {
    world.game().memory_purged
}

/// The game's mode, the halfword as it is (`func_800A8184`).
#[doc(alias = "func_800A8184")]
pub fn game_mode<W: ManagerWorld>(world: &W) -> i16 {
    world.game().mode
}

/// The mode the game goes to after the running change of map
/// (`func_800A8190`).
#[doc(alias = "func_800A8190")]
pub fn mode_after_load<W: ManagerWorld>(world: &W) -> u8 {
    world.game().mode_after_load
}

/// Whether the game runs: it plays or a special sequence plays
/// (`func_800A819C`).
#[doc(alias = "func_800A819C")]
pub fn game_running<W: ManagerWorld>(world: &W) -> bool {
    let mode = world.game().mode;
    mode == GameCore::MODE_PLAYING || mode == GameCore::MODE_SPECIAL_SEQUENCE
}

/// The game's timer in seconds (`func_800A8258`).
#[doc(alias = "func_800A8258")]
pub fn game_timer<W: ManagerWorld>(world: &W) -> f32 {
    world.game().timer
}
