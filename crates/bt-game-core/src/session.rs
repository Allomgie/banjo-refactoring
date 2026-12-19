//! The game session: game mode, multiplayer, the special sequences and the
//! status of the running game (`bt_game::session`).
//!
//! Only the trait the actor framework calls is declared here so far: the
//! owner is stage F's tail (4a interface plan §16, APPLY_DECISIONS #9), and
//! 4b's interface plan (F39) names the methods two groups share. The other
//! methods come with the units that port them.

/// The session as the actor framework and its kit reach it.
pub trait SessionWorld {
    /// Whether a special sequence (an intro, an ending, a demo) runs. The
    /// original's `func_800A9C98` (4b interface plan F39).
    fn in_special_sequence(&mut self) -> bool;

    /// The special sequence's byte as it is (0: none; the auto-spawn asks
    /// for 1). The original's `func_800A9CD0` (`autospawn_snapshot.md`
    /// §5.3).
    fn special_sequence(&mut self) -> u8;

    /// Whether the game runs in the story mode (the game mode of the
    /// original's `func_800D3934`; 4b's `game_mode` is the same state read
    /// as the halfword).
    fn in_story_mode(&mut self) -> bool;

    /// Whether the game runs a replay (the original's `func_800D395C`).
    fn in_replay_mode(&mut self) -> bool;

    /// Whether the replay menu's entry is unlocked (the original's
    /// `_gcfrontend_entrypoint_3`).
    fn replay_entry_unlocked(&mut self, entry: i32) -> bool;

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

    /// The frame's sub-mode of the game, the halfword as it is
    /// (`func_800A8178`; added by `subsystems::ui`, D-4b-5; `g4/progress.md`
    /// names it). The paused game's layer draws only in sub-mode 0.
    fn game_sub_mode(&mut self) -> i16;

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
    fn set_status_map(&mut self, map: crate::world::manager::MapId);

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
}
