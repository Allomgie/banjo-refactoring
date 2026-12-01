//! The air meter under water (`core2/1EA78C0.c`'s air functions and `ba/airr`'s entry).
//!
//! The meter runs on the timer slot 1 ([`TimerSlot::AIR`]): the player's air is that timer's time,
//! the pieces of the display its display. Every function here is a free function over the world
//! ([`AirBounds`]); the state is [`AirMeter`] (`Players::air`), the ROM rows of the waters come
//! from [`AirTableQuery`].
//!
//! Equivalence decisions:
//!
//! * The stack of waters is indexed as the original does, with "the timer runs" (0 or 1), not with
//!   a depth (air.md §7, Q-4c2-10): an entry while nothing runs writes place 0, a nested entry
//!   writes place 1 (never read), a leave writes 9 into place 1, and the current water is always
//!   place 0. The refill, the sound and the expiry use the first water's row; a nested water's
//!   full air is used while it is entered.
//! * The refill goes up to the full air of water 0, whatever water runs.
//! * The row of water 8 reads its drown interval from the word after the 8 rows' table; the
//!   table query hands out nine rows and the ninth carries that word (P1-24).
//! * A water outside the nine rows panics (the original reads beyond the table; the callers pass
//!   0 to 8).
//! * The functions whose result nobody reads (`func_800CF700`, `func_800CF840`) return nothing.

use crate::actors::player::InterruptId;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationMask;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::session::SessionWorld;
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::subsystems::timers::{
    TimerExpiry, TimerSlot, TimerState, TimersEnv, enable_timer, hold_timer, set_timer_display,
    set_timer_expiry, set_timer_paused, set_timer_time, show_timer, start_timer, timer_display,
    timer_running, timer_time,
};
use crate::subsystems::ui::TransformationChange;
use crate::world::manager::WorldState;

/// The air (`D_8012B160`, 0x20 bytes; game state).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirMeter {
    /// +0x00: the waters entered. The original indexes it with "the timer is enabled" (0 or 1),
    /// not with a depth: an entry reads place 0, a nested entry writes place 1, a leave writes
    /// 9 into place 1; places 2 and 3 are written by the init only (air.md §7, Q-4c2-10).
    pub water_stack: [WaterType; 4],
    /// +0x08: leaves of water still to ignore after the air ran out.
    pub pending_leaves: i16,
    /// +0x0A: the meter's pieces at the last sound.
    pub last_display: i16,
    /// +0x0C: drowning \[O1\].
    pub drowning: u8,
    /// +0x10: the air kept over a map change.
    pub saved_air: f32,
    /// +0x14, +0x18: the drowning's interval and countdown; +0x1C: its interrupt.
    pub drown_interval: f32,
    pub drown_countdown: f32,
    pub drown_interrupt: i32,
}

/// A kind of water (`D_8011AA80`'s row) [O2: callers pass the literals 1 to 8; 9 marks a free
/// place of the stack; 0 is the air outside water].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaterType(pub i16);
impl WaterType {
    pub const NONE: Self = Self(0);
    pub const PLAIN: Self = Self(1);
    pub const EMPTY_SLOT: Self = Self(9);
}

/// One water's row of `D_8011AA80` (0x14 bytes; ROM content, read at run time) [R-1.10].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirRow {
    /// +0x00: the air one piece of the meter holds.
    pub air_per_piece: f32,
    /// +0x04, +0x06, +0x08: the sound when the display changes: its id, its volume and its value
    /// (below 0: a jingle is started instead).
    pub sound: i16,
    pub sound_arg: i16,
    pub sound_value: f32,
    /// +0x0C: the interrupt a drowning sends.
    pub drown_interrupt: i16,
    /// +0x0E: the water makes the player cough (the interrupts 0x56 and 0x57 start and stop it).
    pub coughs: i16,
    /// +0x10: the seconds between two losses of health while drowning (0: none).
    pub drown_interval: f32,
}

/// The rows of the waters: 9 entries, the water 0 (the air) first (`D_8011AA80`; the last row's
/// interval is the word after the table, Q-4c2-7).
pub trait AirTableQuery {
    fn air_rows(&self) -> &[AirRow];
}

/// What the air asks of the world: the timers' services, the players, the cheats and flags, the
/// special-sequence test and the rows.
pub trait AirBounds:
    TimersEnv
    + PlayersState
    + PlayerWorld
    + StateMachineWorld
    + SessionWorld
    + ProgressWorld
    + CheatWorld
    + AirTableQuery
{
}
impl<W> AirBounds for W where
    W: TimersEnv
        + PlayersState
        + PlayerWorld
        + StateMachineWorld
        + SessionWorld
        + ProgressWorld
        + CheatWorld
        + AirTableQuery
{
}

/// The expiry id of [`air_ran_out`] (the number of 4b-2's list of the ids).
pub const AIR_RAN_OUT: TimerExpiry = TimerExpiry(1);

/// The game flag of the air upgrade (`func_800CF6D0`, `func_800CF700`).
const AIR_UPGRADE_FLAG: GameFlag = GameFlag(0x1BF);
/// The flag of the oxygenated water (`baairbar_entrypoint_0`).
const OXYGENATED_WATER_FLAG: GameFlag = GameFlag(0xE9);
/// The level feature that makes the water safe (`_gclevel_entrypoint_4(0x10)`).
const SAFE_WATER_FEATURE: i32 = 0x10;
/// The transformations that do not breathe under water (`func_800F64A4`'s mask 0x1A000).
const NO_AIR_TRANSFORMATIONS: TransformationMask = TransformationMask(0x1A000);
/// The interrupts that start and stop the cough.
const COUGH_ON: InterruptId = InterruptId(0x56);
const COUGH_OFF: InterruptId = InterruptId(0x57);

impl AirMeter {
    /// Starts a drowning: every `interval` seconds the main player loses health, until the air is
    /// back; `interrupt` is sent when the health is gone (`func_800CF160`).
    #[doc(alias = "func_800CF160")]
    pub fn start_drowning(&mut self, interval: f32, interrupt: i32) {
        self.drowning = 1;
        self.drown_interval = interval;
        self.drown_countdown = 0.0;
        self.drown_interrupt = interrupt;
    }

    /// Ends the drowning (`func_800CF184`).
    #[doc(alias = "func_800CF184")]
    pub fn stop_drowning(&mut self) {
        self.drowning = 0;
    }
}

/// The row of a water.
///
/// # Panics
///
/// If the water is outside the rows.
fn row<W: AirTableQuery>(world: &W, water: WaterType) -> AirRow {
    let rows = world.air_rows();
    usize::try_from(water.0)
        .ok()
        .and_then(|index| rows.get(index))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "water {} is outside the {} rows of the air table",
                water.0,
                rows.len()
            )
        })
}

/// The air pieces of the display: 10 with the upgrade, else 6 (`func_800CF6D0`).
#[doc(alias = "func_800CF6D0")]
pub fn air_capacity<W: ProgressWorld>(world: &mut W) -> i32 {
    if world.progress_flag(AIR_UPGRADE_FLAG) {
        10
    } else {
        6
    }
}

/// The full air of a water: its air per piece times the capacity (`func_800CEF00`, the argument
/// of the capacity ignored).
#[doc(alias = "func_800CEF00")]
pub fn full_air<W: AirTableQuery + ProgressWorld>(world: &mut W, water: WaterType) -> f32 {
    let per_piece = row(world, water).air_per_piece;
    per_piece * air_capacity(world) as f32
}

/// How much the water makes the player cough (`func_800CEF48`): the row's value as a float.
#[doc(alias = "func_800CEF48")]
pub fn cough_of<W: AirTableQuery>(world: &W, water: WaterType) -> f32 {
    f32::from(row(world, water).coughs)
}

/// Forgets the air kept over a map change (`func_800CEF6C`).
#[doc(alias = "func_800CEF6C")]
pub fn forget_air<W: PlayersState>(world: &mut W) {
    world.players_mut().air.saved_air = 0.0;
}

/// Keeps the timer's air over a map change (`func_800CF2B0`).
#[doc(alias = "func_800CF2B0")]
pub fn save_air<W: PlayersState + TimerState>(world: &mut W) {
    let air = timer_time(world, TimerSlot::AIR);
    world.players_mut().air.saved_air = air;
}

/// Sets the air up for a map: the timer holds the full air of water 0, with the air kept over
/// the map change if there is one; the stack is empty (`func_800CEF7C`; the original returns the
/// display without a `return`, nothing reads it).
#[doc(alias = "func_800CEF7C")]
pub fn init_air<W: AirBounds>(world: &mut W) {
    let full = full_air(world, WaterType::NONE);
    let capacity = air_capacity(world);
    start_timer(world, TimerSlot::AIR, full, capacity as i16);
    let saved = world.players().air.saved_air;
    if saved != 0.0 {
        set_timer_time(world, TimerSlot::AIR, saved, true);
    }
    let display = timer_display(world, TimerSlot::AIR);
    let air = &mut world.players_mut().air;
    air.water_stack = [WaterType::EMPTY_SLOT; 4];
    air.pending_leaves = 0;
    air.last_display = display;
    air.drowning = 0;
}

/// The water the player is in: the first one entered while the timer runs, else 0
/// (`func_800CF640`).
#[doc(alias = "func_800CF640")]
pub fn current_water<W: PlayersState + TimerState>(world: &W) -> WaterType {
    if timer_running(world, TimerSlot::AIR) {
        world.players().air.water_stack[0]
    } else {
        WaterType::NONE
    }
}

/// The air left as a fraction of the current water's full air (`func_800CF67C`).
#[doc(alias = "func_800CF67C")]
pub fn air_fraction<W: AirBounds>(world: &mut W) -> f32 {
    let air = timer_time(world, TimerSlot::AIR);
    let water = current_water(world);
    air / full_air(world, water)
}

/// Whether the air counts now: no special sequence, no honey cheat, the main player in play,
/// unlocked, not in a transformation without air and the party not swapping (`func_800CF580`).
#[doc(alias = "func_800CF580")]
pub fn air_applies<W: AirBounds>(world: &mut W) -> bool {
    if world.in_special_sequence() {
        return false;
    }
    if world.cheat_active(Cheat::HONEYKING) {
        return false;
    }
    let main = world.main_player();
    if !world.slot_in_use(main) {
        return false;
    }
    if world.is_locked(main) {
        return false;
    }
    if world.has_transformation_in(main, NO_AIR_TRANSFORMATIONS) {
        return false;
    }
    world.party_mode() != PartyMode::SWAPPING
}

/// A frame of the air while the world plays (`func_800CF264`): the refill, then the drowning.
#[doc(alias = "func_800CF264")]
pub fn update_air<W: AirBounds>(world: &mut W) {
    if world.world_state() == WorldState::PLAYING {
        refill_air(world);
        if world.players().air.drowning != 0 {
            drown(world);
        }
    }
}

/// The refill of one frame (`func_800CF01C`): where the air applies, no leave is pending and the
/// timer is not running, it fills up to the full air of water 0; a change of the display plays
/// the current water's sound. Where it does not apply the timer is held.
#[doc(alias = "func_800CF01C")]
pub fn refill_air<W: AirBounds>(world: &mut W) {
    let draining = i32::from(timer_running(world, TimerSlot::AIR))
        + i32::from(world.players().air.pending_leaves);
    let mut air = timer_time(world, TimerSlot::AIR);
    let full = full_air(world, WaterType::NONE);
    if !air_applies(world) {
        hold_timer(world, TimerSlot::AIR);
        return;
    }
    if draining == 0 && air < full {
        air += world.frame_time().delta();
        if full < air {
            air = full;
        }
        set_timer_time(world, TimerSlot::AIR, air, false);
    }
    let display = timer_display(world, TimerSlot::AIR);
    if display != world.players().air.last_display {
        let water = current_water(world);
        let row = row(world, water);
        if row.sound_value >= 0.0 {
            world.play_sound_with_value(
                i32::from(row.sound),
                row.sound_value,
                i32::from(row.sound_arg),
            );
        } else {
            world.start_track_at(i32::from(row.sound), i32::from(row.sound_arg));
        }
        world.players_mut().air.last_display = display;
    }
}

/// The drowning of one frame (`func_800CF190`): with air back it ends; else, where the air
/// applies, the meter and the health display show, the countdown runs and at 0 the main player
/// loses a health; with none left the drowning interrupt is sent and the drowning ends.
#[doc(alias = "func_800CF190")]
pub fn drown<W: AirBounds>(world: &mut W) {
    if air_fraction(world) != 0.0 {
        world.players_mut().air.stop_drowning();
        return;
    }
    if !air_applies(world) {
        return;
    }
    show_air_meter(world, true);
    world.show_health_display(1);
    let delta = world.frame_time().delta();
    let air = &mut world.players_mut().air;
    bt_core::time::countdown_step(&mut air.drown_countdown, delta);
    if air.drown_countdown <= 0.0 {
        air.drown_countdown = air.drown_interval;
        let interrupt = air.drown_interrupt;
        world.main_player_lose_health();
        if world.main_player_health() == 0 {
            let main = world.main_player();
            world.send_interrupt(main, InterruptId(interrupt));
            world.players_mut().air.stop_drowning();
        }
    }
}

/// Enters a water (`func_800CF2D4`): the stack takes it (at the place "timer runs"), the timer
/// starts with its full air at the same fraction as before, the expiry is set and the timer
/// enabled; the cough starts or stops as the water asks. Nothing happens with the honey cheat.
#[doc(alias = "func_800CF2D4")]
pub fn enter_water<W: AirBounds>(world: &mut W, water: WaterType) {
    if world.cheat_active(Cheat::HONEYKING) {
        return;
    }
    let place = usize::from(timer_running(world, TimerSlot::AIR));
    world.players_mut().air.water_stack[place] = water;
    let fraction = air_fraction(world);
    let full = full_air(world, water);
    let capacity = air_capacity(world);
    start_timer(world, TimerSlot::AIR, full, capacity as i16);
    set_timer_time(world, TimerSlot::AIR, fraction * full, false);
    set_timer_expiry(world, TimerSlot::AIR, Some((AIR_RAN_OUT, 0)));
    enable_timer(world, TimerSlot::AIR, true);
    // The original asks for the main player again at each send.
    let main = world.main_player();
    if world.is_coughing(main) {
        if cough_of(world, water) == 0.0 {
            let main = world.main_player();
            world.send_interrupt(main, COUGH_OFF);
        }
    } else if cough_of(world, water) != 0.0 {
        let main = world.main_player();
        world.send_interrupt(main, COUGH_ON);
    }
}

/// Adds air in pieces, up to the current water's full air (`func_800CF40C`; no caller).
#[doc(alias = "func_800CF40C")]
pub fn add_air<W: AirBounds>(world: &mut W, pieces: i32) {
    let mut air = timer_time(world, TimerSlot::AIR);
    let water = current_water(world);
    let full = full_air(world, water);
    air += pieces as f32 * full / air_capacity(world) as f32;
    if full < air {
        air = full;
    }
    set_timer_time(world, TimerSlot::AIR, air, false);
}

/// Leaves a water (`func_800CF494`): a pending leave is used up first; else, while the timer
/// runs, the stack's place 1 is emptied, the timer is disabled and restarted with the current
/// water's full air at the same fraction, and a cough stops. Nothing happens with the honey
/// cheat.
#[doc(alias = "func_800CF494")]
pub fn leave_water<W: AirBounds>(world: &mut W) {
    if world.cheat_active(Cheat::HONEYKING) {
        return;
    }
    let running = timer_running(world, TimerSlot::AIR);
    let pending = world.players().air.pending_leaves;
    if pending != 0 {
        world.players_mut().air.pending_leaves = pending.wrapping_sub(1);
        return;
    }
    if running {
        world.players_mut().air.water_stack[1] = WaterType::EMPTY_SLOT;
        let fraction = air_fraction(world);
        enable_timer(world, TimerSlot::AIR, false);
        let water = current_water(world);
        let full = full_air(world, water);
        let capacity = air_capacity(world);
        start_timer(world, TimerSlot::AIR, full, capacity as i16);
        set_timer_time(world, TimerSlot::AIR, fraction * full, false);
        let main = world.main_player();
        if world.is_coughing(main) {
            let main = world.main_player();
            world.send_interrupt(main, COUGH_OFF);
        }
    }
}

/// The timer's expiry (`func_800CF734`): the current water's row may start a drowning; the
/// leaves still owed are made (as many as the timer runs: 0 or 1) and remembered as pending; the
/// expiry is set again.
#[doc(alias = "func_800CF734")]
pub fn air_ran_out<W: AirBounds>(world: &mut W, _slot: TimerSlot, _argument: i32) {
    let water = current_water(world);
    let row = row(world, water);
    if row.drown_interval > 0.0 {
        world
            .players_mut()
            .air
            .start_drowning(row.drown_interval, i32::from(row.drown_interrupt));
    }
    let leaves = i32::from(timer_running(world, TimerSlot::AIR));
    for _ in 0..leaves {
        leave_water(world);
    }
    world.players_mut().air.pending_leaves = leaves as i16;
    set_timer_expiry(world, TimerSlot::AIR, Some((AIR_RAN_OUT, 0)));
}

/// Shows or hides the air meter (`func_800CF7F4`): shown only where the air applies and the
/// health display is not changing; hiding always goes through.
#[doc(alias = "func_800CF7F4")]
pub fn show_air_meter<W: AirBounds>(world: &mut W, show: bool) {
    if (air_applies(world) && world.transformation_change() == TransformationChange::NONE) || !show
    {
        show_timer(world, TimerSlot::AIR, show);
    }
}

/// The pieces of the meter shown (`func_800CF6B0`; the original is `void` and the caller reads
/// the display, so it is returned).
#[doc(alias = "func_800CF6B0")]
pub fn air_pieces<W: TimerState>(world: &W) -> i16 {
    timer_display(world, TimerSlot::AIR)
}

/// The air upgrade: the flag is set and the meter shows the new capacity (`func_800CF700`).
#[doc(alias = "func_800CF700")]
pub fn learn_air_upgrade<W: AirBounds>(world: &mut W) {
    world.set_progress_flag(AIR_UPGRADE_FLAG);
    let capacity = air_capacity(world);
    set_timer_display(world, TimerSlot::AIR, capacity as i16);
}

/// Pauses or resumes the air's timer: the argument's low byte is stored (`func_800CF840`).
#[doc(alias = "func_800CF840")]
pub fn pause_air<W: TimerState>(world: &mut W, paused: i32) {
    set_timer_paused(world, TimerSlot::AIR, paused as u8);
}

/// The swim states' entry to the air (`baairbar_entrypoint_0`): 1 leaves a water, 2 enters the
/// plain water; nothing happens in the oxygenated water of a safe level, for a player that is
/// not the main one or while the party swaps.
#[doc(alias = "baairbar_entrypoint_0")]
pub fn swim_air<W: AirBounds>(world: &mut W, player: PlayerSlot, change: i32) {
    if world.progress_flag(OXYGENATED_WATER_FLAG) && world.level_feature(SAFE_WATER_FEATURE) != 0 {
        return;
    }
    if !world.is_controlled(player) {
        return;
    }
    if world.party_mode() == PartyMode::SWAPPING {
        return;
    }
    match change {
        1 => leave_water(world),
        2 => enter_water(world, WaterType::PLAIN),
        _ => {}
    }
}
