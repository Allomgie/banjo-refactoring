//! The clockwork Kazooie's egg fuse (`ba/bykaz.c`, overlay `bababykaz`): the block
//! ([`ClockworkEggFuse`], +0x10 of the player), the lifecycle's two steps, the input lock and the
//! fuse's frame. [`states`] is `bs/babykaz.c`, the family's states, session and detonation.
//!
//! The clockwork Kazooie is the egg Kazooie launches (`ch/egg/clockwork.c`) and then plays: a
//! twenty-second fuse runs on the HUD, the music switches, and when the fuse runs out, B is
//! pressed, the launcher is gone or the player is too deep under water, the egg explodes.
//!
//! Equivalence decisions:
//! - The block's two bytes are numbers, not flags (O1): the setters store the low byte of their
//!   argument (`as u8`), the getters hand the byte out zero-extended. `-1` is stored as 255 and
//!   read back as 255 (O4 not applied).
//! - The size function `bababykaz_entrypoint_0` is dropped (G2, D-20): the type is the size. Its
//!   alias is on [`ClockworkEggFuse`].
//! - The services the fuse calls on other owners' code are the narrow trait [`FuseServices`]: the
//!   existing traits of those owners are far wider than the dozen calls made here (the concrete
//!   world implements it by calling the owners' functions; the verification adapter by stubs).
//! - `update_fuse` converts two floats to integers (the HUD's seconds, the stored whole seconds):
//!   [`truncate_to_i32`] panics where the console stops.
//!
//! [`states`]: self::states
//! [`truncate_to_i32`]: bt_core::math::float::truncate_to_i32

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::{
    PartyMode, PlayerFlagId, PlayerSlot, PlayersState, StepTimerId, TransformationId,
};
use crate::subsystems::ui::HudItem;
use crate::world::manager::MapOptions;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{max_f32, remap_clamped};

pub mod states;

/// T1. +0x10, `BaBabyKaz` (8 bytes, `ba/bykaz.c`): the clockwork Kazooie egg.
/// Owner: group T2. Read by S5 (first person) and by 4c through the methods below.
///
/// The size function `bababykaz_entrypoint_0` is dropped (D-20): the type is the size.
#[doc(alias = "bababykaz_entrypoint_0")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClockworkEggFuse {
    /// +0x00: the slot of the player the clockwork Kazooie was launched by, as the low byte of what
    /// [`set_launcher`](Self::set_launcher) got (255 for "none") \[O1: a number; O4 not applied:
    /// `-1` is stored and read back as 255\].
    pub launcher: u8,
    /// +0x01: the detonation is asked for \[O1: the setter stores its argument's low byte; the
    /// getter hands the byte out\].
    pub detonation: u8,
    /// +0x04: the seconds left on the fuse (whole seconds after each update).
    pub seconds_left: f32,
}

impl ClockworkEggFuse {
    /// The fuse's full time in seconds (a literal of the code).
    pub const FUSE_SECONDS: f32 = 20.0;

    /// `_bababykaz_entrypoint_3`. The detonation byte as it is.
    #[doc(alias = "bababykaz_entrypoint_3")]
    #[doc(alias = "_bababykaz_entrypoint_3")]
    pub fn detonation(&self) -> i32 {
        i32::from(self.detonation)
    }

    /// Whether the detonation is asked for (the byte is not 0); for callers that only test.
    pub fn detonation_requested(&self) -> bool {
        self.detonation != 0
    }

    /// `_bababykaz_entrypoint_4`. The launcher byte, zero-extended.
    #[doc(alias = "bababykaz_entrypoint_4")]
    #[doc(alias = "_bababykaz_entrypoint_4")]
    pub fn launcher(&self) -> i32 {
        i32::from(self.launcher)
    }

    /// `_bababykaz_entrypoint_7`. Stores the low byte of `value` (wraps: `as u8`).
    #[doc(alias = "bababykaz_entrypoint_7")]
    #[doc(alias = "_bababykaz_entrypoint_7")]
    pub fn set_detonation(&mut self, value: i32) {
        self.detonation = value as u8;
    }

    /// `_bababykaz_entrypoint_10`. Stores the low byte of `value` (wraps: `as u8`).
    #[doc(alias = "bababykaz_entrypoint_10")]
    #[doc(alias = "_bababykaz_entrypoint_10")]
    pub fn set_launcher(&mut self, value: i32) {
        self.launcher = value as u8;
    }

    /// `_bababykaz_entrypoint_12`. The seconds left, truncated.
    ///
    /// # Panics
    ///
    /// Where the console stops: for a NaN, an infinite, a subnormal or an out-of-range value
    /// ([`truncate_to_i32`]).
    #[doc(alias = "bababykaz_entrypoint_12")]
    #[doc(alias = "_bababykaz_entrypoint_12")]
    pub fn whole_seconds_left(&self) -> i32 {
        truncate_to_i32(self.seconds_left)
    }
}

/// The step timer the fuse's seconds run on (`_batimer_set(self, 0xC, ...)`).
pub const FUSE_TIMER: StepTimerId = StepTimerId(0xC);

/// The track the fuse plays in a minigame map (`func_800FC660(0x68)`).
pub const FUSE_TRACK: i32 = 0x68;
/// The music mode the fuse sets outside a minigame map (`func_800C77DC(4)`).
pub const FUSE_MUSIC_MODE: i32 = 4;
/// The music mode the fuse's end sets back (`func_800C77DC(1)`).
pub const NORMAL_MUSIC_MODE: i32 = 1;

/// The HUD counter's item (`func_800D2498(0xC9, ...)`).
const FUSE_COUNTER: HudItem = HudItem::TRANSFORMATION_COUNTER;

/// How deep under the water the clockwork Kazooie may go before it blows up.
const DEPTH_LIMIT: f32 = 40.0;

/// What the fuse's functions ask of the world beyond the players' state.
pub trait FuseServices {
    /// `func_800EA068`. Whether the current map's record has the options.
    fn fuse_map_has(&mut self, options: MapOptions) -> bool;
    /// `func_800EA05C`. The current map's number.
    fn fuse_current_map(&mut self) -> i32;
    /// `func_800FC660`. Starts a music track.
    fn fuse_start_track(&mut self, track: i32);
    /// `func_800C77DC`. Sets the music's zone mode.
    fn fuse_set_music_mode(&mut self, mode: i32);
    /// `func_800C954C`. Whether the main player's view is covered by a transition object.
    fn fuse_transition_active(&mut self) -> bool;
    /// `func_800C0638`. Whether a dialog is active.
    fn fuse_dialog_active(&mut self) -> bool;
    /// `func_800D3948`. Whether the game runs in multiplayer.
    fn fuse_in_multiplayer(&mut self) -> bool;
    /// `func_800D2498`. Shows a HUD counter.
    fn fuse_show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_800F8B88`. The party's mode.
    fn fuse_party_mode(&mut self) -> PartyMode;
    /// `func_800F8A5C`. The map a parked member of the transformation waits in.
    ///
    /// # Panics
    ///
    /// Where nobody of that transformation is parked (the original reads through NULL).
    fn fuse_parked_map(&mut self, who: TransformationId) -> i32;
    /// `_plsu_entrypoint_1`. The slot of the first player with the transformation, `NONE` for none.
    fn fuse_slot_of(&mut self, who: TransformationId) -> PlayerSlot;
    /// `func_800F99E8`. Whether a swap of the party runs.
    fn fuse_swap_running(&mut self) -> bool;
    /// `func_800F8004`. Whether the slot's input is frozen.
    fn fuse_input_frozen(&mut self, slot: PlayerSlot) -> bool;
    /// `func_800F68B8`. Whether the slot's player is a drone that walks to a target.
    fn fuse_walking_as_drone(&mut self, slot: PlayerSlot) -> bool;
    /// `func_8009EA14`. The seconds the handover keeps for the clockwork Kazooie.
    fn fuse_handover_seconds(&mut self) -> f32;
    /// `func_8009EA94`. Keeps the seconds in the handover.
    fn fuse_set_handover_seconds(&mut self, seconds: f32);
}

/// What the fuse's world functions ask of the world.
pub trait FuseBounds: PlayersState + EngineWorld + FuseServices {}
impl<W: PlayersState + EngineWorld + FuseServices> FuseBounds for W {}

impl<W: PlayersState> crate::actors::player::Player<W> {
    /// `_bababykaz_entrypoint_6`. Step timer `FUSE` := the seconds left, clamped to the fuse's
    /// range (bt-core `remap_clamped`).
    #[doc(alias = "bababykaz_entrypoint_6")]
    #[doc(alias = "_bababykaz_entrypoint_6")]
    pub fn restore_fuse_timer(&mut self) {
        let seconds = remap_clamped(
            self.egg_fuse.seconds_left,
            0.0,
            ClockworkEggFuse::FUSE_SECONDS,
            0.0,
            ClockworkEggFuse::FUSE_SECONDS,
        );
        self.step_timers.set(FUSE_TIMER, seconds);
    }
}

/// The clockwork Kazooie's input lock: player methods (level 2; the interface's
/// `ClockworkInput`, pattern case 5).
pub trait ClockworkInput {
    /// `_bababykaz_entrypoint_13`. Flag `CLOCKWORK_LAUNCH` set, then the stick's and the buttons'
    /// clockwork hold 1.
    fn lock_clockwork_input(&mut self);
    /// `_bababykaz_entrypoint_14`. The flag cleared, then both holds 0.
    fn unlock_clockwork_input(&mut self);
    /// `_bsbabykaz_entrypoint_13`. Asks for the detonation (`set_detonation(1)`).
    fn request_clockwork_detonation(&mut self);
}

impl<W: PlayersState> ClockworkInput for crate::actors::player::Player<W> {
    #[doc(alias = "bababykaz_entrypoint_13")]
    #[doc(alias = "_bababykaz_entrypoint_13")]
    fn lock_clockwork_input(&mut self) {
        self.flags.set(PlayerFlagId::CLOCKWORK_LAUNCH);
        self.stick.set_clockwork_hold(1);
        self.buttons.set_clockwork_hold(1);
    }

    #[doc(alias = "bababykaz_entrypoint_14")]
    #[doc(alias = "_bababykaz_entrypoint_14")]
    fn unlock_clockwork_input(&mut self) {
        self.flags.clear(PlayerFlagId::CLOCKWORK_LAUNCH);
        self.stick.set_clockwork_hold(0);
        self.buttons.set_clockwork_hold(0);
    }

    #[doc(alias = "bsbabykaz_entrypoint_13")]
    #[doc(alias = "_bsbabykaz_entrypoint_13")]
    fn request_clockwork_detonation(&mut self) {
        self.egg_fuse.set_detonation(1);
    }
}

/// `_bababykaz_entrypoint_1`, the lifecycle's free step: a clockwork Kazooie outside
/// `MapOptions::SPLIT_SCREEN` hands its seconds to the handover.
#[doc(alias = "bababykaz_entrypoint_1")]
#[doc(alias = "_bababykaz_entrypoint_1")]
pub fn release_fuse<W: FuseBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).common.transformation() == TransformationId::CLOCKWORK_KAZOOIE
        && !world.fuse_map_has(MapOptions::SPLIT_SCREEN)
    {
        let seconds = world.player(player).egg_fuse.seconds_left;
        world.fuse_set_handover_seconds(seconds);
    }
}

/// `_bababykaz_entrypoint_2`, the lifecycle's init step: the seconds from the handover (0.0 in
/// `SPLIT_SCREEN` maps), both bytes 0.
#[doc(alias = "bababykaz_entrypoint_2")]
#[doc(alias = "_bababykaz_entrypoint_2")]
pub fn init_fuse<W: FuseBounds>(world: &mut W, player: PlayerSlot) {
    let seconds = if world.fuse_map_has(MapOptions::SPLIT_SCREEN) {
        0.0
    } else {
        world.fuse_handover_seconds()
    };
    let fuse = &mut world.player_mut(player).egg_fuse;
    fuse.seconds_left = seconds;
    fuse.launcher = 0;
    fuse.detonation = 0;
}

/// `_bababykaz_entrypoint_5`. The slot of the member that launched the clockwork Kazooie (Kazooie
/// while the party is split up, else the pair), if it is parked in this map; `PlayerSlot::NONE`
/// otherwise. The original's argument is not read.
///
/// # Panics
///
/// Where nobody of the transformation is parked ([`FuseServices::fuse_parked_map`]).
#[doc(alias = "bababykaz_entrypoint_5")]
#[doc(alias = "_bababykaz_entrypoint_5")]
pub fn launcher_slot<W: FuseBounds>(world: &mut W) -> PlayerSlot {
    let who = if world.fuse_party_mode() == PartyMode(2) {
        TransformationId::KAZOOIE
    } else {
        TransformationId::BANJO_KAZOOIE
    };
    let parked_map = world.fuse_parked_map(who);
    if parked_map != world.fuse_current_map() {
        return PlayerSlot::NONE;
    }
    world.fuse_slot_of(who)
}

/// `_bababykaz_entrypoint_8` (`TransformationsWorld::start_clockwork_fuse`): the fuse at its full
/// time, then its music (`MapOptions::MINIGAME`: the track, else the music mode).
#[doc(alias = "bababykaz_entrypoint_8")]
#[doc(alias = "_bababykaz_entrypoint_8")]
pub fn start_fuse<W: FuseBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).egg_fuse.seconds_left = ClockworkEggFuse::FUSE_SECONDS;
    if world.fuse_map_has(MapOptions::MINIGAME) {
        world.fuse_start_track(FUSE_TRACK);
    } else {
        world.fuse_set_music_mode(FUSE_MUSIC_MODE);
    }
}

/// `_bababykaz_entrypoint_9` (the interface's `end_clockwork_fuse_counter`, renamed
/// `stop_clockwork_fuse_music` by P1-10): the music mode back, outside `MINIGAME` maps.
#[doc(alias = "bababykaz_entrypoint_9")]
#[doc(alias = "_bababykaz_entrypoint_9")]
pub fn stop_fuse_music<W: FuseBounds>(world: &mut W, _player: PlayerSlot) {
    if !world.fuse_map_has(MapOptions::MINIGAME) {
        world.fuse_set_music_mode(NORMAL_MUSIC_MODE);
    }
}

/// `_bababykaz_entrypoint_11`. A frame of the fuse: the timer steps while nothing holds it, the
/// detonation is asked for when it runs out, the whole seconds are stored and shown, and too deep
/// under water asks for it too.
///
/// # Panics
///
/// Where the console stops: the two float conversions ([`truncate_to_i32`]).
#[doc(alias = "bababykaz_entrypoint_11")]
#[doc(alias = "_bababykaz_entrypoint_11")]
pub fn update_fuse<W: FuseBounds>(world: &mut W, player: PlayerSlot) {
    let can_tick = fuse_can_tick(world, player);
    let show_hud = can_tick && !(world.fuse_dialog_active() || world.fuse_in_multiplayer());
    if can_tick {
        let delta = world.frame_time().delta();
        let block = world.player_mut(player);
        if block.step_timers.count_down(FUSE_TIMER, delta) {
            block.egg_fuse.set_detonation(1);
        }
    }
    let block = world.player_mut(player);
    let time_left = block.step_timers.get(FUSE_TIMER);
    let whole = truncate_to_i32(
        remap_clamped(time_left, 0.0, ClockworkEggFuse::FUSE_SECONDS, 1.0, 21.0) - 0.0001,
    );
    block.egg_fuse.seconds_left = max_f32(0.0, whole as f32);
    let shown = block.egg_fuse.whole_seconds_left();
    if show_hud {
        world.fuse_show_counter(FUSE_COUNTER, shown as u32, 0);
    }
    let block = world.player(player);
    if block.in_water() != 0 && DEPTH_LIMIT < block.collision.water_height() - block.position.y() {
        world.player_mut(player).egg_fuse.set_detonation(1);
    }
}

/// Private helper of [`update_fuse`]: whether nothing holds the fuse (the five tests of the
/// original, in its order, stopping at the first true).
fn fuse_can_tick<W: FuseBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let slot = world.player(player).slot;
    !(world.player(player).is_locked()
        || world.fuse_transition_active()
        || world.fuse_input_frozen(slot)
        || world.fuse_swap_running()
        || world.fuse_walking_as_drone(slot))
}
