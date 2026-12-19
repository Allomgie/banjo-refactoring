//! The game session: game mode, multiplayer, the special sequences and the
//! status of the running game (`bt_game::session`).
//!
//! Only the trait the actor framework calls is declared here so far: the
//! owner is stage F's tail (4a interface plan §16, APPLY_DECISIONS #9), and
//! 4b's interface plan (F39) names the methods two groups share. The session's
//! own unit (`bt_game::session`, 6-1) adds the methods the lower crates call.

use crate::actors::player::TransformationId;
use crate::world::manager::MapId;

/// An item of the replay menu (the original's index, `_gcfrontend_entrypoint_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReplayEntry(pub i32);

/// The kind of a special sequence (the first two bytes of `D_80127760`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SequenceKind(pub u8);

impl SequenceKind {
    /// No special sequence.
    pub const NONE: Self = Self(0);
    /// The Jiggywiggy challenge.
    pub const JIGGYWIGGY_CHALLENGE: Self = Self(1);
    /// The attract mode's demo.
    pub const ATTRACT_DEMO: Self = Self(2);
}

/// The session as the actor framework and its kit reach it.
pub trait SessionWorld {
    /// Whether a special sequence (an intro, an ending, a demo) runs. The
    /// original's `func_800A9C98` (4b interface plan F39).
    fn in_special_sequence(&mut self) -> bool;

    /// The special sequence's byte as it is (0: none; the auto-spawn asks
    /// for 1). The original's `func_800A9CD0` (`autospawn_snapshot.md`
    /// §5.3).
    fn special_sequence(&mut self) -> u8;

    /// Whether the game plays Bottles' Revenge (the play mode of the
    /// original's `func_800D3934`; 4b's `game_mode` is a different state).
    fn in_bottles_revenge(&mut self) -> bool;

    /// Whether the game runs a replay (the original's `func_800D395C`).
    fn in_replay_mode(&mut self) -> bool;

    /// Whether the replay menu's entry is unlocked (the original's
    /// `_gcfrontend_entrypoint_3`).
    fn replay_entry_unlocked(&mut self, entry: crate::session::ReplayEntry) -> bool;

    /// Whether the population of the map is suppressed: the actors the map
    /// places do not appear (`func_8001E204`; `g2/spawn_respawn.md` Q-g2-11;
    /// step R-D).
    fn population_suppressed(&mut self) -> bool;

    /// Whether the game runs in multiplayer (`func_800D3948`; 4b interface
    /// plan F39's `in_multiplayer`; `g3/damage_targets.md` C1, the contact
    /// handlers' guard; step R-D).
    fn in_multiplayer(&mut self) -> bool;

    /// The game's mode, the halfword as it is (`func_800A8184`; 4b's F39).
    fn game_mode(&mut self) -> i16;

    /// The number of players (`_gcstatusDll_entrypoint_11`; 4b's F39).
    fn player_count(&mut self) -> i32;

    /// Asks the special sequence to end: sets its byte to 1 if it is clear
    /// (`func_800A9CDC`; 4b's `world::transit`, `g1/transit.md` F11, D-4b-5;
    /// `g1/manager.md` names it too).
    fn end_special_sequence(&mut self);

    /// Whether the game's memory has been purged, the halfword as it is
    /// (`func_800A8178`; added by `subsystems::ui`, D-4b-5; `g4/progress.md`
    /// names it). The paused game's layer draws only while it is 0.
    fn memory_purged(&mut self) -> i16;

    /// Switches the game's mode; `fade_in` is only tested (`func_800A759C`;
    /// `g1/manager.md` F20, D-4b-5).
    fn set_game_mode(&mut self, mode: i16, fade_in: i32);

    /// Shuts the game's subsystems down (`_gcgame_entrypoint_1`;
    /// `g1/manager.md` F18, D-4b-5).
    fn free_game(&mut self);

    /// Sets the game's subsystems up; `with_fixups` is only tested
    /// (`_gcgame_entrypoint_0`; `g1/manager.md` F18, D-4b-5).
    fn init_game(&mut self, with_fixups: bool);
    /// Whether the game runs: the frame's mode is 3 or 5 (`func_800A819C`;
    /// added by `subsystems::dialog`, D-4b-5; `g4/progress.md` names it). The
    /// dialog's frame goes on only then.
    fn game_running(&mut self) -> bool;

    /// Hands the map to the status of the running game
    /// (`_gcstatusDll_entrypoint_1`, declared without a parameter: the map
    /// passes through in `$a0`; `g3/views.md` Q-4b3-13, step
    /// `rest_camera_views_b`, D-4b-5).
    fn set_status_map(&mut self, map: MapId);

    /// Goes back to the replay menu (`_gcfrontend_entrypoint_12`; added by
    /// `g1/spatial_map.md` F17, D-4b-5: the world-bounds check ends a
    /// multiplayer or replay game with it; the interface plan puts it in
    /// `SessionWorld`).
    fn return_to_replay_menu(&mut self);

    /// Unlocks an entry of the replay menu (`_gcfrontend_entrypoint_9`; added
    /// by the wave-5 pre-step PS-2, D-W5-19: the temple's replay unlock and
    /// the jiggy's unlock notice call it). The code chamber's local
    /// declaration of the same call stays.
    fn unlock_frontend_entry(&mut self, entry: i32);

    /// The game's timer in seconds (`func_800A8258`; the animation's cheat
    /// bones read it as `GameTimer::game_timer`).
    fn game_timer(&mut self) -> f32;

    /// Writes the saved game back (`func_800D389C`).
    fn flush_saved_game(&mut self);

    /// The transformation the session starts in (`func_800D3B60`).
    fn session_start_transformation(&mut self) -> TransformationId;

    /// The replay entry being played (`func_800D3D04`).
    fn current_replay_entry(&mut self) -> ReplayEntry;

    /// The controller of a player (`func_800D3DA4`; panics outside 0..4).
    fn player_controller(&mut self, player: i32) -> i32;

    /// The number of players that joined the multiplayer game
    /// (`_gcstatusDll_entrypoint_10`).
    fn joined_player_count(&mut self) -> i32;

    /// The character of a player (`_gcstatusDll_entrypoint_13`).
    fn character_of(&mut self, player: i32) -> i32;

    /// The multiplayer game's kind (`_gcstatusDll_entrypoint_14`).
    fn game_kind(&mut self) -> i32;

    /// The designated player (`_gcstatusDll_entrypoint_15`).
    fn designated_player(&mut self) -> i32;

    /// The team of a player (`_gcstatusDll_entrypoint_16`).
    fn team_of(&mut self, player: i32) -> i32;

    /// The time limit (`_gcstatusDll_entrypoint_17`).
    fn time_limit(&mut self) -> i32;

    /// The score limit (`_gcstatusDll_entrypoint_18`).
    fn score_limit(&mut self) -> i32;

    /// The weapon set (`_gcstatusDll_entrypoint_19`).
    fn weapon_set(&mut self) -> i32;

    /// The match mode (`_gcstatusDll_entrypoint_20`).
    fn match_mode(&mut self) -> i32;

    /// The first entry of a replay group (`_gcfrontend_entrypoint_5`).
    fn first_replay_entry(&mut self, group: i32) -> ReplayEntry;

    /// Starts a replay entry (`_gcfrontend_entrypoint_7`).
    fn start_replay_entry(&mut self, entry: ReplayEntry, mode: i32);

    /// Leaves the replay entry (`_gcfrontend_entrypoint_10`).
    fn leave_replay_entry(&mut self);

    /// Restarts the replay entry (`_gcfrontend_entrypoint_11`).
    fn restart_replay_entry(&mut self);

    /// Quits to the title screen (`_gcfrontend_entrypoint_13`).
    fn quit_to_title(&mut self);

    /// Prepares a special sequence; empty in the original (`func_800A9B84`).
    fn prepare_special_sequence(&mut self);

    /// Sets the map and entrance a special sequence returns to
    /// (`func_800A9B8C`).
    fn set_special_sequence_return(&mut self, map: MapId, entrance: i32);

    /// Starts a special sequence (`func_800A9BA0`).
    fn start_special_sequence(&mut self, kind: SequenceKind, map: MapId, entrance: i32);

    /// Returns from the special sequence (`func_800A9C50`).
    fn return_from_special_sequence(&mut self);

    /// Starts the attract mode with a playlist (`_gsattract_entrypoint_5`).
    fn start_attract_mode(&mut self, playlist: i32);

    /// Shows a step of the attract mode's banner (`_chattract_entrypoint_1`).
    fn show_attract_banner(&mut self, step: i32);
}
