//! `subsystems::cutscene::intro_sync` (TU `gl/introsyncDll.c`, overlay `glintrosyncDll`): the
//! intro's clock, which keeps the intro in step with its music. The start stores the CPU's cycle
//! count and the row of the map in a start table; the wait spins until real time has caught up
//! with the row's scripted time; the clock's time advances by the ticker's frame time and slows
//! to a fixed speed from a fixed time on; the scaled frame time (the speed times the frame
//! time) drives the animation controllers, the paths and the pod camera; the speed is looked up
//! per map inside the intro's level.
//!
//! # What is ported
//!
//! The 9 functions of the TU (`l2/director.md` F29 to F37): the two helpers
//! ([`intro_row_of`], [`micros_since`]) and the seven entry points. The clock is the root's
//! field [`super::Cutscenes::intro_clock`] ([`IntroClock`], `D_80127194` +0x43C to +0x44B).
//!
//! # Equivalence decisions
//!
//! - **The intro byte** (+0x44C of the original's block, `D_801275E0`) belongs to
//!   `bt_assets::anim::AnimationSettings`; [`set_intro_speed_for`] writes it through
//!   [`IntroSyncServices::set_intro_level_flag`] (Q-4dL2-3).
//! - **The tables** (the start rows `D_808004A0_glintrosyncDll`, 11 rows, and the speed rows
//!   `D_808004F8_glintrosyncDll`, 27 rows) are ROM content: the world hands them out
//!   ([`IntroSyncServices::intro_start_rows`], [`IntroSyncServices::intro_speed_rows`]); no value
//!   is written here. The decompiler's unrolled search of the start rows is one loop.
//! - **The spin** of [`wait_for_intro_step`] stays a loop over
//!   [`IntroSyncServices::cycle_count`] (Q-4dL2-7): the pacer supplies the counter.
//! - **`glintrosyncDll_entrypoint_0` has no return value** (the C declares `int` and has no
//!   `return`; the register holds the row, and the caller ignores it, Q-4dL2-8).
//! - **`glintrosyncDll_entrypoint_6` calls the level of the map without its argument**: the map
//!   passes through the first argument register (`[D]`, read in the assembly of the matching
//!   build, Q-4dL2-9); the port passes it explicitly.
//! - **The conversions.** The microseconds are a signed difference converted to `f32`, scaled,
//!   and converted to `u32` once ([`truncate_to_u32`], which panics where the console stops);
//!   the wait's target is converted once as well.

use super::CutsceneState;
use crate::world::manager::{LevelId, MapId};
use bt_core::math::float::truncate_to_u32;

/// The intro's clock (`D_80127194` +0x43C to +0x44B; T3): the root's field
/// [`super::Cutscenes::intro_clock`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntroClock {
    /// +0: the cycle count at the start.
    pub start_count: u32,
    /// +4: the row of the start table; `None` is the original's -1 (the one test is `>= 0`).
    pub step: Option<u8>,
    /// +8: the intro's time in seconds.
    pub time: f32,
    /// +0xC: the intro's speed.
    pub speed: f32,
}

/// A row of the start table (ROM, [`START_ROWS`] rows, symbol `D_808004A0_glintrosyncDll`): a
/// map and the intro's scripted time at its start.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntroStartRow {
    pub map: i32,
    pub time: f32,
}

/// A row of the speed table (ROM, [`SPEED_ROWS`] rows, symbol `D_808004F8_glintrosyncDll`): a
/// map and the intro's speed in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntroSpeedRow {
    pub map: i32,
    pub speed: f32,
}

/// The rows of the start table.
pub const START_ROWS: usize = 11;
/// The rows of the speed table.
pub const SPEED_ROWS: usize = 27;

/// What the intro's clock calls of other owners and reads of the ROM, one method per original
/// function or table (the concrete world forwards each to the item its doc names).
pub trait IntroSyncServices {
    /// `osGetCount`: the CPU's cycle counter.
    fn cycle_count(&mut self) -> u32;
    /// `func_800D8FF8`: the frame's time.
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9004`: the frame's time, not clamped.
    fn unclamped_frame_delta(&mut self) -> f32;
    /// `func_800C954C`: whether the main screen transition is on.
    fn main_transition_active(&mut self) -> bool;
    /// `_gcsectionDll_entrypoint_4`: the level of a map.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// Writes the intro byte of the animation settings (`D_801275E0`, Q-4dL2-3).
    fn set_intro_level_flag(&mut self, on: bool);
    /// The start table (ROM, `D_808004A0_glintrosyncDll`).
    fn intro_start_rows(&self) -> &[IntroStartRow; START_ROWS];
    /// The speed table (ROM, `D_808004F8_glintrosyncDll`).
    fn intro_speed_rows(&self) -> &[IntroSpeedRow; SPEED_ROWS];
}

/// The bound of the clock's functions: the root's state and the services.
pub trait IntroSyncBounds: CutsceneState + IntroSyncServices {}

impl<W> IntroSyncBounds for W where W: CutsceneState + IntroSyncServices {}

/// The microseconds one cycle of the counter lasts, times the scale the original multiplies by.
const MICROS_PER_COUNT: f32 = 0.021_333_333;
/// The seconds of the intro's time from which the speed is slowed, and the speed then.
const SLOWDOWN_TIME: f32 = 364.5;
const SLOWED_SPEED: f32 = 0.86;
/// The level the intro plays in.
const INTRO_LEVEL: LevelId = LevelId(0xD);
/// Microseconds in a second, as the original's float literal.
const MICROS_PER_SECOND: f32 = 1_000_000.0;

/// The row of a map in the start table (`func_80800000_glintrosyncDll`); `None` is the
/// original's -1.
#[doc(alias = "func_80800000_glintrosyncDll")]
pub fn intro_row_of(rows: &[IntroStartRow; START_ROWS], map: MapId) -> Option<u8> {
    rows.iter()
        .position(|row| row.map == i32::from(map.0))
        .map(|row| row as u8)
}

/// The microseconds since a cycle count, the counter's wrap handled
/// (`func_808000BC_glintrosyncDll`).
#[doc(alias = "func_808000BC_glintrosyncDll")]
pub fn micros_since<W: IntroSyncServices>(world: &mut W, start: u32) -> u32 {
    let now = world.cycle_count();
    // The original keeps the difference in a signed word before it converts it.
    let delta = now.wrapping_sub(start) as i32;
    truncate_to_u32(delta as f32 * MICROS_PER_COUNT)
}

/// Starts the clock: stores the cycle count and the row of the map the world warps to
/// (`glintrosyncDll_entrypoint_0`).
#[doc(alias = "glintrosyncDll_entrypoint_0")]
#[doc(alias = "_glintrosyncDll_entrypoint_0")]
pub fn start_intro_sync<W: IntroSyncBounds>(world: &mut W, map: MapId) {
    let count = world.cycle_count();
    let step = intro_row_of(world.intro_start_rows(), map);
    let clock = &mut world.cutscenes_mut().intro_clock;
    clock.start_count = count;
    clock.step = step;
}

/// Spins until real time has caught up with the scripted time of the current step, then adds
/// the real time to the clock's time (`glintrosyncDll_entrypoint_1`).
#[doc(alias = "glintrosyncDll_entrypoint_1")]
#[doc(alias = "_glintrosyncDll_entrypoint_1")]
pub fn wait_for_intro_step<W: IntroSyncBounds>(world: &mut W) {
    let clock = world.cutscenes().intro_clock;
    let Some(step) = clock.step else {
        return;
    };
    let scripted = world.intro_start_rows()[usize::from(step)].time;
    let target = (scripted - clock.time) * MICROS_PER_SECOND;
    let target = if target < 0.0 {
        0
    } else {
        truncate_to_u32(target)
    };
    while micros_since(world, clock.start_count) < target {}
    let elapsed = micros_since(world, clock.start_count);
    world.cutscenes_mut().intro_clock.time += elapsed as f32 / MICROS_PER_SECOND;
}

/// Stores the clock's time (`glintrosyncDll_entrypoint_2`).
#[doc(alias = "glintrosyncDll_entrypoint_2")]
#[doc(alias = "_glintrosyncDll_entrypoint_2")]
pub fn set_intro_time<W: IntroSyncBounds>(world: &mut W, time: f32) {
    world.cutscenes_mut().intro_clock.time = time;
}

/// The clock's time (`glintrosyncDll_entrypoint_3`).
#[doc(alias = "glintrosyncDll_entrypoint_3")]
#[doc(alias = "_glintrosyncDll_entrypoint_3")]
pub fn intro_time<W: IntroSyncBounds>(world: &mut W) -> f32 {
    world.cutscenes().intro_clock.time
}

/// Advances the clock by the frame time; the speed slows from 364.5 seconds on
/// (`glintrosyncDll_entrypoint_4`).
#[doc(alias = "glintrosyncDll_entrypoint_4")]
#[doc(alias = "_glintrosyncDll_entrypoint_4")]
pub fn advance_intro_clock<W: IntroSyncBounds>(world: &mut W, delta: f32) {
    let clock = &mut world.cutscenes_mut().intro_clock;
    let time = clock.time;
    if time < SLOWDOWN_TIME && time + delta >= SLOWDOWN_TIME {
        clock.speed = SLOWED_SPEED;
    }
    clock.time = time + delta;
}

/// The frame time scaled by the intro's speed: the frame's time while the main transition is
/// on, else the unclamped one (`glintrosyncDll_entrypoint_5`).
#[doc(alias = "glintrosyncDll_entrypoint_5")]
#[doc(alias = "_glintrosyncDll_entrypoint_5")]
pub fn scaled_frame_time<W: IntroSyncBounds>(world: &mut W) -> f32 {
    let speed = world.cutscenes().intro_clock.speed;
    if world.main_transition_active() {
        speed * world.frame_delta()
    } else {
        speed * world.unclamped_frame_delta()
    }
}

/// Looks the intro's speed up for a map: 1.0 outside the intro's level, else the first row of
/// the speed table with the map, else 1.0 (`glintrosyncDll_entrypoint_6`).
#[doc(alias = "glintrosyncDll_entrypoint_6")]
#[doc(alias = "_glintrosyncDll_entrypoint_6")]
pub fn set_intro_speed_for<W: IntroSyncBounds>(world: &mut W, map: MapId) {
    let in_intro = world.map_level(map) == INTRO_LEVEL;
    world.set_intro_level_flag(in_intro);
    let mut speed = 1.0;
    if in_intro {
        let row = world
            .intro_speed_rows()
            .iter()
            .find(|row| row.map == i32::from(map.0));
        if let Some(row) = row {
            speed = row.speed;
        }
    }
    world.cutscenes_mut().intro_clock.speed = speed;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::cutscene::Cutscenes;

    /// A world whose counter answers a script (made-up values): the wait's loop decisions show
    /// in the number of reads it takes.
    struct ScriptedWorld {
        cutscenes: Cutscenes,
        start_rows: [IntroStartRow; START_ROWS],
        speed_rows: [IntroSpeedRow; SPEED_ROWS],
        counts: Vec<u32>,
        reads: usize,
    }

    impl ScriptedWorld {
        fn new(scripted_time: f32, clock_time: f32, start: u32, counts: Vec<u32>) -> Self {
            let mut start_rows = [IntroStartRow::default(); START_ROWS];
            start_rows[0].time = scripted_time;
            let cutscenes = Cutscenes {
                intro_clock: IntroClock {
                    start_count: start,
                    step: Some(0),
                    time: clock_time,
                    speed: 1.0,
                },
                ..Cutscenes::default()
            };
            Self {
                cutscenes,
                start_rows,
                speed_rows: [IntroSpeedRow::default(); SPEED_ROWS],
                counts,
                reads: 0,
            }
        }
    }

    impl CutsceneState for ScriptedWorld {
        fn cutscenes(&self) -> &Cutscenes {
            &self.cutscenes
        }
        fn cutscenes_mut(&mut self) -> &mut Cutscenes {
            &mut self.cutscenes
        }
    }

    impl IntroSyncServices for ScriptedWorld {
        fn cycle_count(&mut self) -> u32 {
            let count = self.counts[self.reads.min(self.counts.len() - 1)];
            self.reads += 1;
            count
        }
        fn frame_delta(&mut self) -> f32 {
            0.0
        }
        fn unclamped_frame_delta(&mut self) -> f32 {
            0.0
        }
        fn main_transition_active(&mut self) -> bool {
            false
        }
        fn map_level(&mut self, _map: MapId) -> LevelId {
            LevelId(0)
        }
        fn set_intro_level_flag(&mut self, _on: bool) {}
        fn intro_start_rows(&self) -> &[IntroStartRow; START_ROWS] {
            &self.start_rows
        }
        fn intro_speed_rows(&self) -> &[IntroSpeedRow; SPEED_ROWS] {
            &self.speed_rows
        }
    }

    #[test]
    fn the_wait_ends_when_the_time_equals_the_target() {
        // The first read lands exactly on the target (one second): the wait ends at once and
        // the second read is the elapsed time.
        let start = 1000;
        let delta = (46_800_000_u32..47_000_000)
            .find(|delta| truncate_to_u32(*delta as i32 as f32 * MICROS_PER_COUNT) == 1_000_000)
            .expect("a count that lasts exactly one second");
        let counts = vec![
            start + delta,
            start + delta + 2_000_000,
            start + delta + 4_000_000,
        ];
        let mut world = ScriptedWorld::new(1.0, 0.0, start, counts);
        wait_for_intro_step(&mut world);
        assert_eq!(world.reads, 2);
        let elapsed = truncate_to_u32((delta + 2_000_000) as i32 as f32 * MICROS_PER_COUNT);
        assert_eq!(
            world.cutscenes.intro_clock.time,
            elapsed as f32 / MICROS_PER_SECOND
        );
    }

    #[test]
    fn a_target_in_the_past_ends_the_wait_at_zero_microseconds() {
        // The scripted time is behind the clock: the target is 0, and a read of 0 microseconds
        // is not below it.
        let start = 1000;
        let counts = vec![start + 10, start + 5_000_000, start + 9_000_000];
        let mut world = ScriptedWorld::new(0.5, 1.0, start, counts);
        wait_for_intro_step(&mut world);
        assert_eq!(world.reads, 2);
    }

    #[test]
    fn a_wait_below_the_target_reads_again() {
        let start = 1000;
        let counts = vec![start + 1_000_000, start + 100_000_000, start + 200_000_000];
        let mut world = ScriptedWorld::new(2.0, 0.0, start, counts);
        wait_for_intro_step(&mut world);
        assert_eq!(world.reads, 3);
    }
}
