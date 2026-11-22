//! Cutscene control and delayed actions.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the state [`Cutscenes`] (S14, empty:
//! the module has no global of its own) with the state trait [`CutsceneState`]
//! (F14), the records [`DelayedSound`] and [`DelayedLine`] and the service trait
//! [`CutsceneWorld`] (F34 and the methods `g4/cutscene.md` adds). The module is
//! one file (`g4/cutscene.md` section 6), which the functions of
//! `core2/1EA1DA0.c` (the game-side delayed actions), `core2/1EB2B30.c` and
//! `core2/1EB45C0.c` fill.

use crate::actors::framework::markers::MarkerId;
use crate::world::manager::MapId;
use bt_core::math::vec3::Vec3;

/// T25 \[fixed 4b S14\]. The state of `subsystems::cutscene`: the root has no
/// global of its own; the leaf `director` (4d L2) adds `Cutscenes::director`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cutscenes {}

/// The state trait \[fixed 4b F14\].
pub trait CutsceneState {
    fn cutscenes(&self) -> &Cutscenes;
    fn cutscenes_mut(&mut self) -> &mut Cutscenes;
}

/// T27 \[preferred\]. The block of a delayed positional sound (`S_C9C70`, in
/// the queue's block of `BLOCK_SIZE` bytes, encoded in the original's order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedSound {
    pub sound: u32,
    pub pitch: f32,
    pub volume: u32,
    pub position: Vec3,
    pub near: f32,
    pub far: f32,
}

/// T28b \[preferred\]. The block of a delayed line of the talk kit (`S_C9CD0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedLine {
    pub marker: u32,
    pub text: u32,
    pub options: u32,
    /// The zero vector stands for "no position" (the scheduler stores it
    /// for a null pointer; the callback tests it, `func_800EEEA8`).
    pub position: Vec3,
    pub voice: i16,
}

/// Up-calls into `subsystems::cutscene` and its leaf `director` (4b's F34
/// with the methods the plans add by R-up and R-leaf). The first six methods
/// are 4a's committed ones; the rest are the root's functions with a caller
/// outside the unit (`g4/cutscene.md`).
pub trait CutsceneWorld {
    /// Whether a cutscene runs (the progress flag of the cutscene storage).
    /// The original's `func_800DB9B0`.
    fn in_cutscene(&mut self) -> bool;
    /// Whether a cutscene is playing (`_glcutDll_entrypoint_1`).
    fn cutscene_playing(&mut self) -> bool;
    /// The id of the cutscene that is playing (`_glcutDll_entrypoint_18`).
    fn cutscene_id(&mut self) -> i32;
    /// Whether the cutscene of an id runs (`_glcutDll_entrypoint_19`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    /// Whether the ending cutscene runs (`_glcutDll_entrypoint_20`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// The map the cutscene plays in (`_glcutDll_entrypoint_8`; 4b's
    /// `cutscene_map() -> MapId`, row 5). Step R-D,
    /// `g2/autospawn_snapshot.md` §5.3 (a neighbour of K1-c3's
    /// declarations for the auto-spawn rules).
    fn cutscene_map(&mut self) -> MapId;
    // -- NEW: the root's functions with a caller outside the unit (wave 5's
    // actors and the game select; 4c's party; 4d L2's director)
    /// `func_800C9BB4`, `func_800C9C70`, `func_800C9F48`, `func_800C9C04`,
    /// `func_800C9C34`, `func_800C9CD0`.
    fn play_sound_later(&mut self, delay: f32, sound: i32, value: f32, extra: i32);
    fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
    fn send_message_later(&mut self, delay: f32, marker: MarkerId, argument: i32);
    fn start_music_later(&mut self, delay: f32, track: i32, volume: i32);
    fn fade_music_later(&mut self, delay: f32, track: i32, target: i32, rate: i32);
    fn say_later(&mut self, delay: f32, line: DelayedLine);
    /// `func_800D9240`, `func_800D9290`, `func_800D92EC`, `func_800D92F4`, `func_800D9330`.
    fn return_to_parked_member(&mut self, member: i32);
    fn park_all_players(&mut self);
    fn cutscene_hook(&mut self);
    fn unpark_controlled_member(&mut self);
    fn interrupt_all_players(&mut self, interrupt: u32);
    // -- NEW: the root's call into its leaf (R-leaf, 4d §5.5 L2 `gl/cutDll.c` 12)
    /// `_glcutDll_entrypoint_12` (L2's `suppress_theme_hold`, P2-56: the
    /// callers pass a flag; the word stores "is 0").
    fn suppress_theme_hold(&mut self, suppress: bool);
    /// `_glcutDll_entrypoint_10` (4d F4 `set_cutscene_return_map`; repeated here as the root calls it).
    fn set_cutscene_return_map(&mut self, map: MapId);

    /// Starts the clock of a map's scripted timing
    /// (`_glintrosyncDll_entrypoint_0`, the leaf `intro_sync`: its signature
    /// takes the target map, P2-102; `g1/manager.md` F20, D-4b-5).
    fn start_intro_sync(&mut self, map: MapId);

    /// Waits until real time has caught up with the script
    /// (`_glintrosyncDll_entrypoint_1`; `g1/manager.md` F20, D-4b-5).
    fn wait_for_intro_sync(&mut self);
}
