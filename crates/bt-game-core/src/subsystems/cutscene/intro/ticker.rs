//! `subsystems::cutscene::intro::ticker` (TU `ch/intro/ticker.c`, overlay `chintroticker`): the director of the story
//! cutscenes. For each cutscene map it starts the music and the sound effect that the map lists, sets the story's
//! game flags, chains on to the next map of the story or warps back into the game when the story ends, and lets
//! Start skip the rest of the chain. Its clock is the intro's ([`crate::subsystems::cutscene::intro_sync`]), which sits in another overlay and is a
//! service here.
//!
//! # What is ported
//!
//! The eleven functions of the TU (`l2/ticker.md` C99 to C109): the music start, the group of the map, the flags of
//! the start and of the end, the first update, the empty on-remove hook, the end of the chain, the step to the next
//! map, the skip, the update and the descriptor. The overlay's eight-byte jump stub is not a function of the port.
//!
//! # State
//!
//! The ticker's **group** ([`TickerGroup`], T29) is kept in the actor's presentation bits 23 to 20 (the original's
//! `unk79_4`). The two clocks ([`TickerLocal`], T30) are the floats at +0x28 and +0x2C of the actor, words 4 and 5
//! of its local block. Bit 20 of the lifecycle word marks a ticker whose cutscene id is 0x68: it starts the next map
//! as a cutscene instead of a warp.
//!
//! # Equivalence decisions
//!
//! - **The ROM tables** (the music rows, the front-end value of a group, the map that resets the clock and the
//!   chain) are read at run time through [`TickerData`]; no value is written into the port.
//! - **The group of the map** is always stored and the function answers 1, so the first update's branch that
//!   deletes the actor on a 0 never runs: the port keeps the answer and does not carry the branch (decision; the
//!   original cannot reach it).
//! - **The end flags** are read from the actor's byte at +0x79: the original calls the function without
//!   arguments and reads the actor from the register its caller left, which is the actor.
//! - **The skip** finds the first chain row of the map and then the first row from it whose next map is negative;
//!   the original's loops are the decompiler's `goto`s, the port is two iterator searches.
//! - **The update's walk** of the chain goes on after a row matched: every row of the map is a call of
//!   [`go_to_next`].

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::effects::ambient_kit::{local_float, set_local_float};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;

/// The number of rows of the music table (`D_80800830_chintroticker`).
pub const MUSIC_ROWS: usize = 15;
/// The number of rows of the chain table (`D_808008C4_chintroticker`).
pub const CHAIN_ROWS: usize = 28;
/// The number of maps that reset the intro's clock (`D_808008C0_chintroticker`).
pub const CLOCK_RESET_MAPS: usize = 1;

/// The lifecycle bit 20: the next map starts as a cutscene.
const CHAINED_CUTSCENE: u32 = 1 << 20;
/// The cutscene id of the story that chains as cutscenes.
const CHAINED_CUTSCENE_ID: i32 = 0x68;
/// The first word of the actor's local block that is the ticker's (+0x28).
const LOCAL_UNCLAMPED: usize = 4;
/// The second word of the local block that is the ticker's (+0x2C).
const LOCAL_CLOCK: usize = 5;
/// The volume step of the music's fade (the original's `0x2EE0`).
const MUSIC_FADE_STEP: i32 = 0x2EE0;
/// The game flag whose old value gates the chain's walk.
const CHAIN_GATE_FLAG: GameFlag = GameFlag(0);
/// The game flag that, set, lets the attract group return to the front end.
const ATTRACT_EXIT_FLAG: GameFlag = GameFlag(0xD56);
/// The pad the ticker reads.
const PAD: usize = 0;
/// The button whose hold skips the chain.
const SKIP_BUTTON: i32 = 1;

/// T29. The ticker's group (presentation bits 23 to 20): which story sequence it drives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TickerGroup(pub u8);

impl TickerGroup {
    /// A map that is none of the stories.
    pub const PLAIN: TickerGroup = TickerGroup(0);
    /// The attract sequence.
    pub const ATTRACT: TickerGroup = TickerGroup(1);
    /// The intro.
    pub const INTRO: TickerGroup = TickerGroup(2);
    /// The first story sequence.
    pub const STORY_A: TickerGroup = TickerGroup(3);
    /// The second story sequence.
    pub const STORY_B: TickerGroup = TickerGroup(4);
    /// The ending.
    pub const ENDING: TickerGroup = TickerGroup(5);
}

/// T30. The ticker's two clocks (the floats at +0x28 and +0x2C): the time not clamped and the time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TickerLocal {
    /// +0x28: the sum of the unclamped frame times.
    pub elapsed_unclamped: f32,
    /// +0x2C: the sum of the frame times.
    pub elapsed: f32,
}

/// T31. A row of the map's music table (ROM, [`MUSIC_ROWS`] rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickerMusicRow {
    /// The map the row is for.
    pub map: i32,
    /// The track; -1 for none.
    pub music: i32,
    /// The sound effect's track; -1 for none.
    pub effect: i32,
}

/// T32. A row of the chain table (ROM, [`CHAIN_ROWS`] rows); a negative next map ends the chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainRow {
    /// The map the row is for.
    pub map: i16,
    /// The map that follows; negative at the end of a chain.
    pub next_map: i16,
}

/// The ROM content of the ticker's overlay, read by symbol at run time (D-18).
pub trait TickerData {
    /// Row `row` of the music table (`D_80800830_chintroticker`, 8 bytes a row).
    fn music_row(&mut self, row: usize) -> TickerMusicRow;
    /// The front-end value of a group (`D_808008A8_chintroticker[group]`, six words).
    fn front_end_value(&mut self, group: TickerGroup) -> i32;
    /// Entry `entry` of the maps that reset the clock (`D_808008C0_chintroticker`).
    fn clock_reset_map(&mut self, entry: usize) -> i32;
    /// Row `row` of the chain table (`D_808008C4_chintroticker`, 4 bytes a row).
    fn chain_row(&mut self, row: usize) -> ChainRow;
}

/// What the ticker asks of the rest of the game, one method per original callee that the oracle replaces by a
/// stub.
pub trait TickerServices {
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800D8FF8`: the frame's time step.
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9004`: the frame's time step, not clamped.
    fn unclamped_frame_delta(&mut self) -> f32;
    /// `_glintrosyncDll_entrypoint_2`: stores the intro clock's time
    /// ([`set_intro_time`](crate::subsystems::cutscene::intro_sync::set_intro_time)).
    fn set_intro_time(&mut self, time: f32);
    /// `_glintrosyncDll_entrypoint_4`: advances the intro clock by a time step
    /// ([`advance_intro_clock`](crate::subsystems::cutscene::intro_sync::advance_intro_clock)).
    fn advance_intro_clock(&mut self, delta: f32);
    /// `func_800FCCD4`: whether the track is in a slot.
    fn track_playing(&mut self, track: i32) -> bool;
    /// `func_800FCAE0(track, volume, step)`: fades a track to a volume.
    fn fade_track(&mut self, track: i32, volume: i32, step: i32);
    /// `func_800FCA90`: stops the track once its volume is 0.
    fn stop_track_at_zero(&mut self, track: i32);
    /// `func_800FC6B0`: starts the track if no slot has it.
    fn start_track_if_free(&mut self, track: i32);
    /// `_gcfrontend_entrypoint_9`: a front-end unlock.
    fn unlock_in_frontend(&mut self, value: i32);
    /// `_gcfrontend_entrypoint_10`: returns to the front end.
    fn return_to_frontend(&mut self);
    /// `_gcfrontend_entrypoint_13`: the ending's page is done.
    fn finish_ending(&mut self);
    /// `func_800167F4`: whether the controller reports an error.
    fn controller_error(&mut self) -> bool;
    /// `_chattract_entrypoint_1`: starts the attract sequence in a mode.
    fn start_attract(&mut self, mode: i32);
    /// `_gsattract_entrypoint_5`: leaves the attract sequence.
    fn leave_attract(&mut self, mode: i32);
    /// `func_800DA544`: sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a game flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA298`: whether a game flag is set.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA9E4`: stores a value into a game flag and returns the old value as a flag.
    fn replace_progress_flag(&mut self, flag: GameFlag, value: i32) -> bool;
    /// `_glcutDll_entrypoint_18`: the id of the running cutscene.
    fn cutscene_id(&mut self) -> i32;
    /// `func_800DB9B0`: whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `_glcutDll_entrypoint_12`: sets whether the cutscene's end suppresses the theme's hold.
    fn suppress_theme_hold(&mut self, suppress: bool);
    /// `_glcutDll_entrypoint_17`: ends the cutscene.
    fn end_cutscene(&mut self);
    /// `_glcutDll_entrypoint_14`: sets the cutscene's transition.
    fn set_cutscene_transition(&mut self, transition: i32);
    /// `_glcutDll_entrypoint_24(map, -1, -1)`: starts a cutscene in a map and keeps the music, the return map
    /// and the cutscene id.
    fn start_cutscene_keeping_music(&mut self, map: MapId);
    /// `func_800D395C`: whether the game runs a replay.
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800EA334`: switches the world's update on or off.
    fn set_update_enabled(&mut self, enabled: i32);
    /// `func_800A8264`: whether a warp is pending.
    fn warp_pending(&mut self) -> bool;
    /// `func_800A7990`: asks for a warp.
    fn request_warp(&mut self, map: MapId, entrance: i32, transition: i32);
    /// `func_80015FA0`: the pad's start button's hold frames, once the pad is ready.
    fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32;
    /// `func_80016B30`: the hold frames of a button of a pad.
    fn hold_frames(&mut self, pad: usize, button: i32) -> i32;
}

/// What the ticker's functions need of the world.
pub trait TickerBounds: ActorWorld + TickerServices + TickerData {}

impl<W> TickerBounds for W where W: ActorWorld + TickerServices + TickerData {}

/// The group the actor holds (presentation bits 23 to 20).
fn group_of(actor: &Actor) -> TickerGroup {
    TickerGroup(((actor.presentation.0 >> 20) & 0xF) as u8)
}

/// Stores the group into the actor's presentation bits 23 to 20.
fn set_group(actor: &mut Actor, group: TickerGroup) {
    actor.presentation.0 =
        (actor.presentation.0 & !(0xF << 20)) | ((u32::from(group.0) & 0xF) << 20);
}

/// The ticker's clocks as the actor holds them.
pub fn ticker_local(actor: &Actor) -> TickerLocal {
    TickerLocal {
        elapsed_unclamped: local_float(actor, LOCAL_UNCLAMPED),
        elapsed: local_float(actor, LOCAL_CLOCK),
    }
}

/// Stores the ticker's clocks into the actor.
fn set_ticker_local(actor: &mut Actor, local: TickerLocal) {
    set_local_float(actor, LOCAL_UNCLAMPED, local.elapsed_unclamped);
    set_local_float(actor, LOCAL_CLOCK, local.elapsed);
}

/// Starts the music and the effect that the current map's rows list (`func_80800000_chintroticker`): a track that
/// is in a slot is faded to 0 and stopped at 0; an effect is started if no slot has it.
#[doc(alias = "func_80800000_chintroticker")]
pub fn start_ticker_music<W: TickerBounds>(world: &mut W, _actor: ActorIndex) {
    let map = i32::from(world.current_map().0);
    for row in 0..MUSIC_ROWS {
        if world.music_row(row).map == map {
            let music = world.music_row(row).music;
            if music != -1 && world.track_playing(music) {
                world.fade_track(music, 0, MUSIC_FADE_STEP);
                world.stop_track_at_zero(music);
            }
            let effect = world.music_row(row).effect;
            if effect != -1 {
                world.start_track_if_free(effect);
            }
        }
    }
}

/// The group of a map (the switch of `func_808000B0_chintroticker`).
fn group_of_map(map: i32) -> TickerGroup {
    match map {
        0xA1..=0xAC => TickerGroup::INTRO,
        0x17E | 0x18C..=0x190 => TickerGroup::STORY_A,
        0x192..=0x195 | 0x197..=0x199 => TickerGroup::STORY_B,
        0x191 | 0x196 => TickerGroup::ENDING,
        0x18B => TickerGroup::ATTRACT,
        _ => TickerGroup::PLAIN,
    }
}

/// Stores the group of the map into the actor, after the front-end unlock of the group when it has one; answers 1
/// (`func_808000B0_chintroticker`, K&R).
#[doc(alias = "func_808000B0_chintroticker")]
pub fn set_ticker_group<W: TickerBounds>(world: &mut W, actor: ActorIndex, map: i32) -> bool {
    let group = group_of_map(map);
    let value = world.front_end_value(group);
    if value != 0 {
        world.unlock_in_frontend(value);
    }
    set_group(world.actors_mut().get_mut(actor), group);
    true
}

/// The story flags at the start of the maps that begin a story (`func_80800188_chintroticker`, K&R).
#[doc(alias = "func_80800188_chintroticker")]
pub fn set_start_flags<W: TickerBounds>(world: &mut W, actor: ActorIndex, map: i32) {
    if !matches!(map, 0xA1 | 0x18B | 0x18E | 0x194 | 0x196) {
        return;
    }
    match group_of(world.actors().get(actor)) {
        TickerGroup::ATTRACT => {
            if world.controller_error() {
                world.start_attract(3);
            }
        }
        TickerGroup::INTRO => world.set_progress_flag(GameFlag(0x578)),
        TickerGroup::STORY_A => {
            world.clear_progress_flag(GameFlag(0x360));
            world.clear_progress_flag(GameFlag(0x3B));
        }
        TickerGroup::STORY_B => {
            world.set_progress_flag(GameFlag(0x360));
            world.clear_progress_flag(GameFlag(0x3B));
            world.clear_progress_flag(GameFlag(0x578));
        }
        _ => {}
    }
}

/// The story flags at the end of the chain, by the actor's group (`func_80800254_chintroticker`, K&R).
#[doc(alias = "func_80800254_chintroticker")]
pub fn set_end_flags<W: TickerBounds>(world: &mut W, actor: ActorIndex) {
    match group_of(world.actors().get(actor)) {
        TickerGroup::INTRO => world.clear_progress_flag(GameFlag(0x578)),
        TickerGroup::STORY_A => {
            world.set_progress_flag(GameFlag(0x360));
            world.clear_progress_flag(GameFlag(0x3B));
        }
        TickerGroup::STORY_B => {
            world.clear_progress_flag(GameFlag(0x360));
            world.set_progress_flag(GameFlag(0x3B));
            world.clear_progress_flag(GameFlag(0x1A5));
            world.set_progress_flag(GameFlag(0x578));
        }
        _ => {}
    }
}

/// The first update (`func_808002DC_chintroticker`): resets the intro's clock in the maps that reset it, stores the
/// group, sets the start flags, marks the ticker of cutscene 0x68, starts the music and zeroes the clocks.
#[doc(alias = "func_808002DC_chintroticker")]
pub fn ticker_first_update<W: TickerBounds>(world: &mut W, actor: ActorIndex) {
    let map = i32::from(world.current_map().0);
    for entry in 0..CLOCK_RESET_MAPS {
        if map == world.clock_reset_map(entry) {
            world.set_intro_time(0.0);
        }
    }
    set_ticker_group(world, actor, map);
    set_start_flags(world, actor, map);
    if world.cutscene_id() == CHAINED_CUTSCENE_ID {
        world.actors_mut().get_mut(actor).lifecycle.0 |= CHAINED_CUTSCENE;
    }
    start_ticker_music(world, actor);
    set_ticker_local(world.actors_mut().get_mut(actor), TickerLocal::default());
}

/// The on-remove hook (`func_808003BC_chintroticker`): empty.
#[doc(alias = "func_808003BC_chintroticker")]
pub fn ticker_on_remove<W: TickerBounds>(_world: &mut W, _actor: ActorIndex) {}

/// The end of the chain (`func_808003C4_chintroticker`): the end flags, then a replay returns to the front end, a
/// running cutscene ends, and else the group's own way out.
#[doc(alias = "func_808003C4_chintroticker")]
pub fn finish_chain<W: TickerBounds>(world: &mut W, actor: ActorIndex) {
    set_end_flags(world, actor);
    if world.in_replay_mode() {
        world.return_to_frontend();
        world.set_update_enabled(1);
        return;
    }
    if world.in_cutscene() {
        world.suppress_theme_hold(true);
        world.end_cutscene();
        return;
    }
    match group_of(world.actors().get(actor)) {
        TickerGroup::INTRO => world.request_warp(MapId(0xAF), 4, 1),
        TickerGroup::ATTRACT => world.leave_attract(0),
        TickerGroup::STORY_B => world.request_warp(MapId(0x160), 4, 1),
        TickerGroup::ENDING => world.finish_ending(),
        _ => {}
    }
}

/// The step to the next map (`func_808004A8_chintroticker`): unless a warp is pending, a map starts as a cutscene
/// (the ticker of cutscene 0x68) or as a warp, and no map ends the chain.
#[doc(alias = "func_808004A8_chintroticker")]
pub fn go_to_next<W: TickerBounds>(world: &mut W, actor: ActorIndex, next_map: i32) {
    if world.warp_pending() {
        return;
    }
    if next_map < 0 {
        finish_chain(world, actor);
    } else if world.actors().get(actor).lifecycle.0 & CHAINED_CUTSCENE != 0 {
        world.set_cutscene_transition(1);
        world.start_cutscene_keeping_music(MapId(next_map as u16));
    } else {
        world.request_warp(MapId(next_map as u16), 0, 1);
    }
}

/// The skip (`func_80800530_chintroticker`): finds the first chain row of the map, then the first row from it whose
/// next map is negative, and steps to that next map (the end of the chain).
#[doc(alias = "func_80800530_chintroticker")]
pub fn skip_chain<W: TickerBounds>(world: &mut W, actor: ActorIndex, map: i32) {
    let Some(first) = (0..CHAIN_ROWS).find(|&row| i32::from(world.chain_row(row).map) == map)
    else {
        return;
    };
    if let Some(end) = (first..CHAIN_ROWS).find(|&row| world.chain_row(row).next_map < 0) {
        let next_map = i32::from(world.chain_row(end).next_map);
        go_to_next(world, actor, next_map);
    }
}

/// The update (`func_808005AC_chintroticker`): the chain's step when the gate flag was set, the group's input (the
/// attract group returns to the front end on Start, the others skip), then the clocks advance.
#[doc(alias = "func_808005AC_chintroticker")]
pub fn ticker_update<W: TickerBounds>(world: &mut W, actor: ActorIndex) {
    let map = i32::from(world.current_map().0);
    if world.replace_progress_flag(CHAIN_GATE_FLAG, 0) {
        for row in 0..CHAIN_ROWS {
            let row = world.chain_row(row);
            if map == i32::from(row.map) {
                go_to_next(world, actor, i32::from(row.next_map));
            }
        }
    }
    if group_of(world.actors().get(actor)) == TickerGroup::ATTRACT {
        if world.progress_flag(ATTRACT_EXIT_FLAG)
            && !world.warp_pending()
            && world.start_hold_frames_when_ready(PAD) == 1
        {
            world.return_to_frontend();
        }
    } else if world.hold_frames(PAD, SKIP_BUTTON) == 1 {
        skip_chain(world, actor, map);
    }
    let step = world.unclamped_frame_delta();
    world.advance_intro_clock(step);
    let unclamped = world.unclamped_frame_delta();
    let delta = world.frame_delta();
    let mut local = ticker_local(world.actors().get(actor));
    local.elapsed_unclamped += unclamped;
    local.elapsed += delta;
    set_ticker_local(world.actors_mut().get_mut(actor), local);
}

/// The kind's hooks (`chintroticker_entrypoint_0`): the update, the removal and the first update; the rest of the
/// descriptor is initialised data of the build.
#[doc(alias = "chintroticker_entrypoint_0")]
#[doc(alias = "_chintroticker_entrypoint_0")]
pub fn intro_ticker_entry<W: TickerBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(ticker_update::<W>),
        on_remove: Some(ticker_on_remove::<W>),
        first_update: Some(ticker_first_update::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests;
