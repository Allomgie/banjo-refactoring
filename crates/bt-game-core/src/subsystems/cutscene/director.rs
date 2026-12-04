//! `subsystems::cutscene::director` (TU `gl/cutDll.c`, overlay `glcutDll`): the cutscene
//! director, a six-step machine that asks for the change into a cutscene's map, parks the
//! players while it plays, ends it in place or by a change back to the return map, and gives the
//! players back. Some 150 actors start cutscenes and ask whether one runs.
//!
//! # What is ported
//!
//! The 28 functions of the TU (`l2/director.md` F1 to F28): the record's setters and getters
//! (methods of [`CutsceneDirector`] where a function touches only the record), the step machine
//! [`set_step`] with one helper per step and the three shared helpers, and the entry points as
//! free functions. The root ([`super::Cutscenes`]) holds the record as its field `director`;
//! [`super::CutsceneWorld`]'s methods of this TU forward to the functions here (the concrete
//! world's job).
//!
//! # Equivalence decisions
//!
//! - **The record.** `D_801275E8` (0x11 bytes) is [`CutsceneDirector`]. Every writer of the
//!   booleans stores 0 or 1 (O1), so they are `bool`; the step stores a literal 1 to 6 or 0
//!   (O2), so it is [`DirectorStep`]; the maps are [`MapId`] (the original stores the word as a
//!   halfword), the unlock byte and the warp's transition stay bytes as stored.
//! - **The step machine has no default** (the original's `switch`): step 0 and every step
//!   without an arm store the step only. The order of the stores inside each arm is the
//!   original's (the calls it makes are observable through [`DirectorServices`]).
//! - **The services.** What the director calls of other owners (the music, the progress flags,
//!   the map table, the warp, the players under cutscene control) is [`DirectorServices`], one
//!   method per original function, implemented by the concrete world. A narrow trait of this
//!   unit instead of the widely implemented progress, manager, transit and player traits.
//! - **`glcutDll_entrypoint_19` has no return path when the ids differ** (the C has none; the
//!   matching build's assembly returns the comparison): the port answers `false`.
//! - **`glcutDll_entrypoint_2`** has an empty body; it stays as [`prepare_cutscene_director`]
//!   because the session calls it.
//! - **`glcutDll_entrypoint_24`'s -1** tests the unsigned words; the port takes
//!   `Option<MapId>` and `Option<i32>` (`None` is -1, P2-106).

use super::CutsceneState;
use crate::actors::player::ControlLock;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::{LevelId, MapId};

/// The step of the director (`D_801275E8.state`). Every writer stores a literal, so the set is
/// closed (T1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectorStep {
    /// 0: only [`clear_cutscene_director`] stores it, before step 1.
    #[default]
    Cleared,
    /// 1: nothing runs.
    Idle,
    /// 2: the change into the cutscene's map is asked for.
    EnterMap,
    /// 3: the players are parked for the cutscene.
    Play,
    /// 4: the cutscene ends in the map it ran in.
    EndHere,
    /// 5: the change back to the return map is asked for.
    ReturnMap,
    /// 6: the players are given back.
    CleanUp,
}

impl DirectorStep {
    /// The step of the byte the original stores (`None` above 6: no writer stores one).
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Cleared,
            1 => Self::Idle,
            2 => Self::EnterMap,
            3 => Self::Play,
            4 => Self::EndHere,
            5 => Self::ReturnMap,
            6 => Self::CleanUp,
            _ => return None,
        })
    }

    /// The byte the original stores.
    pub fn byte(self) -> u8 {
        match self {
            Self::Cleared => 0,
            Self::Idle => 1,
            Self::EnterMap => 2,
            Self::Play => 3,
            Self::EndHere => 4,
            Self::ReturnMap => 5,
            Self::CleanUp => 6,
        }
    }
}

/// The director's record (`D_801275E8`, 0x11 bytes; T2): the root's field
/// [`super::Cutscenes::director`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CutsceneDirector {
    /// +0: the map the cutscene plays in.
    pub cutscene_map: MapId,
    /// +2: the map to return to.
    pub return_map: MapId,
    /// +4: the cutscene's id (0: none).
    pub cutscene: i16,
    /// +6: the players were parked by step 3 or by the keeping start.
    pub players_parked: bool,
    /// +7: step 3 parks the players.
    pub parks_players: bool,
    /// +8: the step.
    pub step: DirectorStep,
    /// +9: the answer of [`CutsceneDirector::playing`].
    pub playing: bool,
    /// +0xA: the warps hold the level's theme.
    pub hold_theme: bool,
    /// +0xB: the zone music is left alone.
    pub keep_zone_music: bool,
    /// +0xC: step 2 asked for the change of map.
    pub map_requested: bool,
    /// +0xD: step 5 asked for the change of map.
    pub return_requested: bool,
    /// +0xE: as stored by [`set_cutscene_unlock`] (any byte; step 4 tests it).
    pub unlock_player: u8,
    /// +0xF: the zone music is suspended.
    pub zone_music_suspended: bool,
    /// +0x10: the warps' transition, passed on as it is.
    pub transition: u8,
}

impl CutsceneDirector {
    /// Whether the players were parked (`func_80800000_glcutDll` stores it).
    #[doc(alias = "func_80800000_glcutDll")]
    pub fn set_players_parked(&mut self, parked: bool) {
        self.players_parked = parked;
    }

    /// Stores whether a cutscene is playing (`func_8080000C_glcutDll`).
    #[doc(alias = "func_8080000C_glcutDll")]
    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    /// Whether a cutscene is playing.
    #[doc(alias = "glcutDll_entrypoint_1")]
    #[doc(alias = "_glcutDll_entrypoint_1")]
    pub fn playing(&self) -> bool {
        self.playing
    }

    /// The map the cutscene plays in.
    #[doc(alias = "glcutDll_entrypoint_8")]
    #[doc(alias = "_glcutDll_entrypoint_8")]
    pub fn cutscene_map(&self) -> MapId {
        self.cutscene_map
    }

    /// The map to return to after the cutscene.
    #[doc(alias = "glcutDll_entrypoint_9")]
    #[doc(alias = "_glcutDll_entrypoint_9")]
    pub fn return_map(&self) -> MapId {
        self.return_map
    }

    /// The id of the cutscene that plays (0: none; the original returns the halfword).
    #[doc(alias = "glcutDll_entrypoint_18")]
    #[doc(alias = "_glcutDll_entrypoint_18")]
    pub fn cutscene_id(&self) -> i32 {
        i32::from(self.cutscene)
    }
}

/// What the director calls of other owners, one method per original function (the concrete
/// world forwards each to the function its doc names).
pub trait DirectorServices {
    /// `func_800FE844`: how the level's theme is held over the warp (2: held).
    fn set_theme_hold(&mut self, hold: u32);
    /// `func_800FE734`: suspends or resumes the level's theme.
    fn set_theme_suspended(&mut self, suspended: bool);
    /// `func_800C78CC`: suspends (1) or resumes (0) the zone music.
    fn suspend_or_resume_zone_music(&mut self, suspend: u32);
    /// `func_800DA298`: whether a game flag is set.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a game flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DB9B0`: whether a cutscene runs (the flag of the cutscene storage).
    fn in_cutscene(&mut self) -> bool;
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `D_8012762C`: the level the world is in (state, not a call).
    fn current_level(&self) -> LevelId;
    /// `_gcsectionDll_entrypoint_4`: the level of a map.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// `func_800A8230`: the warp keeps the level.
    fn set_keep_level(&mut self);
    /// `func_800A7990`: asks for the change into a map.
    fn request_warp(&mut self, map: MapId, entrance: i32, transition: i32);
    /// `func_800D9290`: parks every player.
    fn park_all_players(&mut self);
    /// `func_800D92F4`: gives the controlled member back.
    fn unpark_controlled_member(&mut self);
    /// `func_800D9330`: interrupts every player.
    fn interrupt_all_players(&mut self, interrupt: u32);
    /// `func_800D92EC`: the cutscene hook (empty).
    fn cutscene_hook(&mut self);
    /// `func_80090708`: sets the main player's control lock.
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
}

/// The bound of the director's functions: the root's state and the services.
pub trait DirectorBounds: CutsceneState + DirectorServices {}

impl<W> DirectorBounds for W where W: CutsceneState + DirectorServices {}

/// How the level's theme is held over a warp: held.
const THEME_HELD: u32 = 2;
/// The entrance of the director's warps.
const WARP_ENTRANCE: i32 = 0;
/// The interrupt step 3 sends to every player.
const PLAYERS_INTERRUPT: u32 = 1;
/// The ids of the cutscene that ends the game (`glcutDll_entrypoint_20`).
const ENDING_CUTSCENES: [i16; 2] = [0x8C, 0x8A];

/// The step machine (`func_80800018_glcutDll`): runs the step's actions, then stores the step.
/// There is no arm for step 0, and none is needed.
#[doc(alias = "func_80800018_glcutDll")]
pub fn set_step<W: DirectorBounds>(world: &mut W, step: DirectorStep) {
    match step {
        DirectorStep::Idle => go_idle(world),
        DirectorStep::EnterMap => enter_cutscene_map(world),
        DirectorStep::Play => begin_play(world),
        DirectorStep::EndHere => end_here(world),
        DirectorStep::ReturnMap => return_to_map(world),
        DirectorStep::CleanUp => clean_up(world),
        DirectorStep::Cleared => {}
    }
    world.cutscenes_mut().director.step = step;
}

/// Step 1: nothing runs.
fn go_idle<W: DirectorBounds>(world: &mut W) {
    let director = &mut world.cutscenes_mut().director;
    director.set_playing(false);
    director.set_players_parked(false);
    director.map_requested = false;
    world.set_theme_suspended(false);
}

/// Step 2: asks for the change into the cutscene's map and suspends the zone music.
fn enter_cutscene_map<W: DirectorBounds>(world: &mut W) {
    if warp_needed(world) {
        let map = world.cutscenes().director.cutscene_map;
        warp_for_cutscene(world, map);
    }
    world.set_progress_flag(GameFlag::CUTSCENE_STORAGE_ACTIVE);
    let director = world.cutscenes().director;
    if !director.keep_zone_music && !director.zone_music_suspended {
        world.suspend_or_resume_zone_music(1);
        world.cutscenes_mut().director.zone_music_suspended = true;
    }
    world.cutscenes_mut().director.map_requested = true;
}

/// Step 3: parks the players, if step 2 asked for a change of map and the cutscene parks them.
fn begin_play<W: DirectorBounds>(world: &mut W) {
    if world.cutscenes().director.step == DirectorStep::EnterMap
        && warp_needed(world)
        && world.cutscenes().director.parks_players
    {
        let director = &mut world.cutscenes_mut().director;
        director.set_players_parked(true);
        director.set_playing(false);
        world.park_all_players();
        world.interrupt_all_players(PLAYERS_INTERRUPT);
    }
}

/// Step 4: the cutscene ends in the map it ran in.
fn end_here<W: DirectorBounds>(world: &mut W) {
    if world.cutscenes().director.players_parked {
        world.unpark_controlled_member();
    }
    world.clear_progress_flag(GameFlag::CUTSCENE_STORAGE_ACTIVE);
    resume_zone_music(world);
    if world.cutscenes().director.unlock_player != 0 {
        world.set_main_player_control_lock(ControlLock::NONE);
    }
    let director = &mut world.cutscenes_mut().director;
    director.set_playing(false);
    director.cutscene = 0;
    world.clear_progress_flag(GameFlag::FORCE_CUTSCENE_WARP);
}

/// Step 5: asks for the change back to the return map.
fn return_to_map<W: DirectorBounds>(world: &mut W) {
    let map = world.cutscenes().director.return_map;
    warp_for_cutscene(world, map);
    world.clear_progress_flag(GameFlag::CUTSCENE_STORAGE_ACTIVE);
    resume_zone_music(world);
    let director = &mut world.cutscenes_mut().director;
    if director.players_parked {
        director.set_playing(true);
    }
    director.cutscene = 0;
    director.return_requested = true;
    world.clear_progress_flag(GameFlag::FORCE_CUTSCENE_WARP);
}

/// Step 6: gives the players back.
fn clean_up<W: DirectorBounds>(world: &mut W) {
    if world.cutscenes().director.playing {
        world.unpark_controlled_member();
        let director = &mut world.cutscenes_mut().director;
        director.set_players_parked(false);
        director.set_playing(false);
        world.set_theme_suspended(false);
    }
    let director = &mut world.cutscenes_mut().director;
    director.map_requested = false;
    director.return_requested = false;
}

/// The warp of steps 2 and 5: the theme's hold, the level's keep, the warp.
fn warp_for_cutscene<W: DirectorBounds>(world: &mut W, map: MapId) {
    if world.cutscenes().director.hold_theme {
        world.set_theme_hold(THEME_HELD);
        world.set_theme_suspended(true);
    }
    if world.map_level(map) != world.current_level() {
        world.set_keep_level();
    }
    let transition = world.cutscenes().director.transition;
    world.request_warp(map, WARP_ENTRANCE, i32::from(transition));
}

/// The resume of steps 4 and 5: the zone music plays again if it was suspended.
fn resume_zone_music<W: DirectorBounds>(world: &mut W) {
    let director = world.cutscenes().director;
    if !director.keep_zone_music && director.zone_music_suspended {
        world.suspend_or_resume_zone_music(0);
        world.cutscenes_mut().director.zone_music_suspended = false;
    }
}

/// Whether the change of map is needed: the maps differ or the force flag is set (the flag is
/// asked for only when the maps are equal).
fn warp_needed<W: DirectorBounds>(world: &mut W) -> bool {
    let director = world.cutscenes().director;
    director.cutscene_map != director.return_map
        || world.progress_flag(GameFlag::FORCE_CUTSCENE_WARP)
}

/// Resets the director: the return map is the current map, the music's settings their defaults
/// (`glcutDll_entrypoint_0`).
#[doc(alias = "glcutDll_entrypoint_0")]
#[doc(alias = "_glcutDll_entrypoint_0")]
pub fn reset_cutscene_director<W: DirectorBounds>(world: &mut W) {
    set_step(world, DirectorStep::Idle);
    let current = world.current_map();
    set_cutscene_return_map(world, current);
    set_cutscene_parks_players(world, true);
    let director = &mut world.cutscenes_mut().director;
    director.set_players_parked(false);
    director.hold_theme = true;
    director.keep_zone_music = false;
    director.zone_music_suspended = false;
    director.transition = 0;
    director.cutscene = 0;
    director.unlock_player = 0;
}

/// Prepares the director (`glcutDll_entrypoint_2`): empty; the session calls it.
#[doc(alias = "glcutDll_entrypoint_2")]
#[doc(alias = "_glcutDll_entrypoint_2")]
pub fn prepare_cutscene_director<W: DirectorBounds>(_world: &mut W) {}

/// Clears the director (`glcutDll_entrypoint_3`): every field its default, then step 1.
#[doc(alias = "glcutDll_entrypoint_3")]
#[doc(alias = "_glcutDll_entrypoint_3")]
pub fn clear_cutscene_director<W: DirectorBounds>(world: &mut W) {
    world.cutscene_hook();
    let director = &mut world.cutscenes_mut().director;
    director.set_playing(false);
    director.set_players_parked(false);
    director.hold_theme = true;
    director.keep_zone_music = false;
    director.zone_music_suspended = false;
    director.transition = 0;
    director.map_requested = false;
    director.return_requested = false;
    director.cutscene = 0;
    director.unlock_player = 0;
    director.step = DirectorStep::Cleared;
    set_step(world, DirectorStep::Idle);
}

/// The step 6 of the machine unless it is idle (`glcutDll_entrypoint_4`).
#[doc(alias = "glcutDll_entrypoint_4")]
#[doc(alias = "_glcutDll_entrypoint_4")]
pub fn clean_up_cutscene<W: DirectorBounds>(world: &mut W) {
    if world.cutscenes().director.step != DirectorStep::Idle {
        set_step(world, DirectorStep::CleanUp);
    }
}

/// The step 3 of the machine unless it is idle (`glcutDll_entrypoint_5`).
#[doc(alias = "glcutDll_entrypoint_5")]
#[doc(alias = "_glcutDll_entrypoint_5")]
pub fn begin_cutscene_play<W: DirectorBounds>(world: &mut W) {
    if world.cutscenes().director.step != DirectorStep::Idle {
        set_step(world, DirectorStep::Play);
    }
}

/// Starts a cutscene: resets the director, stores the map and the id, and asks for the change
/// of map (`glcutDll_entrypoint_6`).
#[doc(alias = "glcutDll_entrypoint_6")]
#[doc(alias = "_glcutDll_entrypoint_6")]
pub fn start_cutscene<W: DirectorBounds>(world: &mut W, cutscene_map: MapId, cutscene: i32) {
    reset_cutscene_director(world);
    set_cutscene_map(world, cutscene_map);
    set_cutscene_id(world, cutscene);
    request_cutscene_map(world);
}

/// Stores the cutscene's map (`glcutDll_entrypoint_7`).
#[doc(alias = "glcutDll_entrypoint_7")]
#[doc(alias = "_glcutDll_entrypoint_7")]
pub fn set_cutscene_map<W: DirectorBounds>(world: &mut W, map: MapId) {
    world.cutscenes_mut().director.cutscene_map = map;
}

/// Stores the map to return to (`glcutDll_entrypoint_10`).
#[doc(alias = "glcutDll_entrypoint_10")]
#[doc(alias = "_glcutDll_entrypoint_10")]
pub fn set_cutscene_return_map<W: DirectorBounds>(world: &mut W, map: MapId) {
    world.cutscenes_mut().director.return_map = map;
}

/// Stores whether step 3 parks the players (`glcutDll_entrypoint_11`).
#[doc(alias = "glcutDll_entrypoint_11")]
#[doc(alias = "_glcutDll_entrypoint_11")]
pub fn set_cutscene_parks_players<W: DirectorBounds>(world: &mut W, parks: bool) {
    world.cutscenes_mut().director.parks_players = parks;
}

/// Stores whether the warps leave the level's theme alone (`glcutDll_entrypoint_12`): the hold
/// is the negation of the flag.
#[doc(alias = "glcutDll_entrypoint_12")]
#[doc(alias = "_glcutDll_entrypoint_12")]
pub fn suppress_theme_hold<W: DirectorBounds>(world: &mut W, suppress: bool) {
    world.cutscenes_mut().director.hold_theme = !suppress;
}

/// Stores whether the zone music is left alone (`glcutDll_entrypoint_13`): the word 0 keeps it
/// alone, any other word does not.
#[doc(alias = "glcutDll_entrypoint_13")]
#[doc(alias = "_glcutDll_entrypoint_13")]
pub fn set_keep_zone_music<W: DirectorBounds>(world: &mut W, value: i32) {
    world.cutscenes_mut().director.keep_zone_music = value == 0;
}

/// Stores the warps' transition (`glcutDll_entrypoint_14`).
#[doc(alias = "glcutDll_entrypoint_14")]
#[doc(alias = "_glcutDll_entrypoint_14")]
pub fn set_cutscene_transition<W: DirectorBounds>(world: &mut W, transition: u8) {
    world.cutscenes_mut().director.transition = transition;
}

/// Stores whether step 4 unlocks the player (`glcutDll_entrypoint_15`; any byte, step 4 tests
/// it for not 0).
#[doc(alias = "glcutDll_entrypoint_15")]
#[doc(alias = "_glcutDll_entrypoint_15")]
pub fn set_cutscene_unlock<W: DirectorBounds>(world: &mut W, value: u8) {
    world.cutscenes_mut().director.unlock_player = value;
}

/// Asks for the change into the cutscene's map: step 2 (`glcutDll_entrypoint_16`).
#[doc(alias = "glcutDll_entrypoint_16")]
#[doc(alias = "_glcutDll_entrypoint_16")]
pub fn request_cutscene_map<W: DirectorBounds>(world: &mut W) {
    set_step(world, DirectorStep::EnterMap);
}

/// Ends the cutscene (`glcutDll_entrypoint_17`): in place if the world is in the return map,
/// else by a change of map.
#[doc(alias = "glcutDll_entrypoint_17")]
#[doc(alias = "_glcutDll_entrypoint_17")]
pub fn end_cutscene<W: DirectorBounds>(world: &mut W) {
    if world.current_map() == world.cutscenes().director.return_map {
        set_step(world, DirectorStep::EndHere);
        set_step(world, DirectorStep::Idle);
    } else {
        set_step(world, DirectorStep::ReturnMap);
    }
}

/// Whether the cutscene of an id runs (`glcutDll_entrypoint_19`): the id is the director's and
/// a cutscene runs. The C has no return path when the ids differ; the matching build answers
/// the comparison, `false`.
#[doc(alias = "glcutDll_entrypoint_19")]
#[doc(alias = "_glcutDll_entrypoint_19")]
pub fn cutscene_runs<W: DirectorBounds>(world: &mut W, cutscene: i32) -> bool {
    cutscene == world.cutscenes().director.cutscene_id() && world.in_cutscene()
}

/// Whether the ending cutscene (id 0x8C or 0x8A) runs (`glcutDll_entrypoint_20`).
#[doc(alias = "glcutDll_entrypoint_20")]
#[doc(alias = "_glcutDll_entrypoint_20")]
pub fn ending_cutscene_runs<W: DirectorBounds>(world: &mut W) -> bool {
    world.in_cutscene() && ENDING_CUTSCENES.contains(&world.cutscenes().director.cutscene)
}

/// Sets the flag that forces the warp of steps 2 and 3 when the maps are equal
/// (`glcutDll_entrypoint_21`).
#[doc(alias = "glcutDll_entrypoint_21")]
#[doc(alias = "_glcutDll_entrypoint_21")]
pub fn force_cutscene_warp<W: DirectorBounds>(world: &mut W) {
    world.set_progress_flag(GameFlag::FORCE_CUTSCENE_WARP);
}

/// Stores the cutscene's id (`glcutDll_entrypoint_22`; the original stores the word as a
/// halfword).
#[doc(alias = "glcutDll_entrypoint_22")]
#[doc(alias = "_glcutDll_entrypoint_22")]
pub fn set_cutscene_id<W: DirectorBounds>(world: &mut W, cutscene: i32) {
    world.cutscenes_mut().director.cutscene = cutscene as i16;
}

/// Whether the world is in the cutscene's map and that is not the return map
/// (`glcutDll_entrypoint_23`).
#[doc(alias = "glcutDll_entrypoint_23")]
#[doc(alias = "_glcutDll_entrypoint_23")]
pub fn in_cutscene_map<W: DirectorBounds>(world: &mut W) -> bool {
    let director = world.cutscenes().director;
    director.cutscene_map != director.return_map && world.current_map() == director.cutscene_map
}

/// Starts a cutscene and keeps the music's settings (`glcutDll_entrypoint_24`): the settings
/// are saved, the director reset, the settings put back; `None` (the C's -1) keeps the return
/// map or the id.
#[doc(alias = "glcutDll_entrypoint_24")]
#[doc(alias = "_glcutDll_entrypoint_24")]
pub fn start_cutscene_keeping_music<W: DirectorBounds>(
    world: &mut W,
    cutscene_map: MapId,
    return_map: Option<MapId>,
    cutscene: Option<i32>,
) {
    let saved = world.cutscenes().director;
    reset_cutscene_director(world);
    set_cutscene_parks_players(world, false);
    let director = &mut world.cutscenes_mut().director;
    director.hold_theme = saved.hold_theme;
    director.keep_zone_music = saved.keep_zone_music;
    director.transition = saved.transition;
    director.zone_music_suspended = saved.zone_music_suspended;
    set_cutscene_id(world, cutscene.unwrap_or(i32::from(saved.cutscene)));
    set_cutscene_map(world, cutscene_map);
    set_cutscene_return_map(world, return_map.unwrap_or(saved.return_map));
    request_cutscene_map(world);
    world.cutscenes_mut().director.set_players_parked(true);
}
