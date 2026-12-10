//! `actors::player::states::drone::vanish` (TU `bs/drone/vanish.c`): the drone's mode "vanish" (the
//! plan `plans/4d/s1/drone_transform.md`, C10 and C11).
//!
//! Three timed phases: sparkles rise around the player (1), the music stops and the model fades
//! out (2), the model is hidden and the music fades (3), then the resting state.
//!
//! Equivalence decisions:
//! - The memory is [`VanishMemory`]; the originals' `func_8080019C_bsdronevanish` is
//!   [`start_emitter`] in the family's root.
//! - Everything the mode asks of other owners' code is a method of [`DroneVanishServices`] or of
//!   the services the transform mode shares; the player's own blocks are used directly.
//! - [`enter_vanish_phase`] stores the phase after its effects; the transform mode's stores it
//!   before (the original's order, kept per mode).
//! - `func_808001E4_bsdronevanish` is called without arguments in the original: it reads the
//!   memory of the player the lifecycle handed the exit hook, here the exit's own player.
//! - The exit hook's original has no `return` although it is an `int` function: the result is not
//!   used.

use super::transform::DroneTransformServices;
use super::{DroneSparkleServices, DroneSparkleTablesWorld, start_emitter};
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::states::memory::{StateMemory, VanishMemory, VanishPhase};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StepTimerId,
    TurnMode, YawUpdateMode,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// The step timer of the phases (timer 0).
const PHASE_TIMER: StepTimerId = StepTimerId(0);

/// The capacity of each sparkle emitter.
const EMITTER_CAPACITY: i32 = 60;

/// The assets of the two emitters.
const EMITTER_ASSETS: [i32; 2] = [0x9E5, 0x9E2];

/// The step the sparkles advance by (0.02 s).
const SPARKLE_STEP: f32 = 0.02;

/// The music track of the vanish.
const TRACK: i32 = 0x1C;

/// What the vanish mode asks of other owners' code besides the services it shares with the
/// transform mode (one method per original callee).
pub trait DroneVanishServices {
    /// `func_800F3BB0`. Where a player is.
    /// Stands for `PlayerWorld::player_position_of` on main: the unit drone folds it in.
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80092EBC`. Sets the model's alpha.
    fn set_model_alpha(&mut self, player: PlayerSlot, alpha: i32);
    /// `func_80093370`. Sets whether the model is shown.
    fn set_model_shown(&mut self, player: PlayerSlot, shown: i32);
    /// `func_800FC508`'s wrapper. Starts a track at a volume (the original's -1: the base's).
    fn start_music_track(&mut self, track: i32, volume: i32);
    /// `func_800FCA90`. Stops the track once its volume is 0.
    fn stop_music_track_at_zero(&mut self, track: i32);
    /// `func_800FCB9C`. Fades a track to a volume over a number of steps.
    fn fade_music_track(&mut self, track: i32, volume: i32, steps: i32);
}

/// The bound of the vanish mode's functions.
pub trait DroneVanishBounds:
    PlayersState
    + DroneSparkleServices
    + DroneSparkleTablesWorld
    + DroneTransformServices
    + DroneVanishServices
{
}

impl<W> DroneVanishBounds for W where
    W: PlayersState
        + DroneSparkleServices
        + DroneSparkleTablesWorld
        + DroneTransformServices
        + DroneVanishServices
{
}

/// The mode's memory, read.
fn memory<W: PlayersState>(world: &W, player: PlayerSlot) -> &VanishMemory {
    world
        .player(player)
        .state_memory
        .as_ref()
        .expect("the drone's vanish memory is read outside the mode")
        .vanish()
}

/// The mode's memory, written.
fn memory_mut<W: PlayersState>(world: &mut W, player: PlayerSlot) -> &mut VanishMemory {
    world
        .player_mut(player)
        .state_memory
        .as_mut()
        .expect("the drone's vanish memory is written outside the mode")
        .vanish_mut()
}

/// The emitter in a slot of the memory.
fn emitter_of<W: PlayersState>(world: &W, player: PlayerSlot, slot: usize) -> EmitterId {
    memory(world, player).emitters[slot].expect("the vanish's emitter is missing")
}

/// Enters a phase and sets its effects (`func_80800000_bsdronevanish`); the phase is stored last.
#[doc(alias = "func_80800000_bsdronevanish")]
pub fn enter_vanish_phase<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot, phase: u8) {
    match phase {
        1 => world.player_mut(player).step_timers.set(PHASE_TIMER, 0.3),
        2 => {
            world.start_music_track(TRACK, -1);
            world.stop_music_track_at_zero(TRACK);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.4);
        }
        3 => {
            world.set_model_shown(player, 0);
            world.fade_music_track(TRACK, 0, 2000);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 2.0);
        }
        _ => {}
    }
    memory_mut(world, player).phase = VanishPhase(phase);
}

/// Creates the two sparkle emitters and sets the countdown, the time and the speed
/// (`func_8080021C_bsdronevanish`).
#[doc(alias = "func_8080021C_bsdronevanish")]
pub fn create_vanish_emitters<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    let memory = memory_mut(world, player);
    memory.sparkle_countdown = 0.0;
    memory.sparkle_time = 0.0;
    memory.sparkle_speed = 1.0;
    for (slot, asset) in EMITTER_ASSETS.into_iter().enumerate() {
        let emitter = world.add_emitter(EMITTER_CAPACITY);
        memory_mut(world, player).emitters[slot] = Some(emitter);
        let script = world.drone_sparkle_scripts().vanish_emitter.clone();
        start_emitter(world, emitter, &script, asset);
    }
}

/// Removes the two sparkle emitters, the second first (`func_808001E4_bsdronevanish`).
#[doc(alias = "func_808001E4_bsdronevanish")]
pub fn free_vanish_emitters<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    let second = emitter_of(world, player, 1);
    world.remove_emitter(second);
    let first = emitter_of(world, player, 0);
    world.remove_emitter(first);
}

/// Spawns the sparkles of one step: the low script at the player's feet, then the high one 130
/// above, each on the second emitter and then the first (`func_808000CC_bsdronevanish`).
#[doc(alias = "func_808000CC_bsdronevanish")]
pub fn spawn_vanish_sparkles<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player_position_of(player);
    let scripts = world.drone_sparkle_scripts();
    let (low, high) = (scripts.vanish_low.clone(), scripts.vanish_high.clone());
    let first = emitter_of(world, player, 0);
    let second = emitter_of(world, player, 1);
    world.run_particle_script(Some(second), Some(&position), 1.0, &low);
    world.run_particle_script(Some(first), Some(&position), 1.0, &low);
    position.y += 130.0;
    world.run_particle_script(Some(second), Some(&position), 1.0, &high);
    world.run_particle_script(Some(first), Some(&position), 1.0, &high);
}

/// Advances the sparkles in fixed steps until the countdown catches up
/// (`func_808002A4_bsdronevanish`): as [`run_spirals`](super::transform::run_spirals), with the
/// step 0.02.
#[doc(alias = "func_808002A4_bsdronevanish")]
pub fn run_vanish_sparkles<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    memory_mut(world, player).sparkle_countdown -= delta;
    while memory(world, player).sparkle_countdown < 0.0 {
        spawn_vanish_sparkles(world, player);
        let memory = memory_mut(world, player);
        memory.sparkle_time += SPARKLE_STEP * memory.sparkle_speed;
        memory.sparkle_countdown += SPARKLE_STEP;
    }
}

/// The mode's enter hook (`bsdronevanish_entrypoint_0`).
#[doc(alias = "bsdronevanish_entrypoint_0")]
pub fn drone_vanish_enter<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .hold_state_memory(StateMemory::Vanish(VanishMemory::default()));
    let animation = world.state_animation(player, AnimationTable::Look);
    world.play_loop_smooth(player, i32::from(animation.animation), animation.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    world.set_collision_mode(player, CollisionMode(6));
    create_vanish_emitters(world, player);
    memory_mut(world, player).phase = VanishPhase(0);
    enter_vanish_phase(world, player, 1);
}

/// The mode's update hook (`bsdronevanish_entrypoint_1`).
#[doc(alias = "bsdronevanish_entrypoint_1")]
pub fn drone_vanish_update<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let count_down = |world: &mut W| {
        world
            .player_mut(player)
            .step_timers
            .count_down(PHASE_TIMER, delta)
    };
    // The original asks for a change of state in every frame; `NONE` changes nothing.
    let mut next = PlayerStateId::NONE;
    match memory(world, player).phase.0 {
        1 => {
            run_vanish_sparkles(world, player);
            if count_down(world) {
                enter_vanish_phase(world, player, 2);
            }
        }
        2 => {
            run_vanish_sparkles(world, player);
            let done = count_down(world);
            let timer = world.player(player).step_timers.get(PHASE_TIMER);
            let alpha = truncate_to_i32(remap_clamped(timer, 0.0, 0.4, 0.0, 255.0));
            world.set_model_alpha(player, alpha);
            if done {
                enter_vanish_phase(world, player, 3);
            }
        }
        3 => {
            let done = count_down(world);
            if done {
                next = world.resting_state(player);
            }
        }
        _ => {}
    }
    world.set_state(player, next);
}

/// The mode's exit hook (`bsdronevanish_entrypoint_2`).
#[doc(alias = "bsdronevanish_entrypoint_2")]
pub fn drone_vanish_exit<W: DroneVanishBounds>(world: &mut W, player: PlayerSlot) {
    free_vanish_emitters(world, player);
    world.set_collision_mode(player, CollisionMode::SWEEP);
    world.reload_model(player);
    world.player_mut(player).release_state_memory();
}

#[cfg(test)]
mod tests {
    use super::super::transform::probe::{DroneProbe, SLOT};
    use super::*;

    fn entered() -> DroneProbe {
        let mut probe = DroneProbe::new();
        drone_vanish_enter(&mut probe, SLOT);
        probe
    }

    fn phase_of(probe: &mut DroneProbe) -> VanishPhase {
        probe.me().state_memory.as_ref().unwrap().vanish().phase
    }

    #[test]
    fn enter_makes_two_emitters_and_starts_the_first_phase() {
        let mut probe = entered();
        assert_eq!(
            probe.calls("add_emitter"),
            [
                "add_emitter(60, EmitterId(1))",
                "add_emitter(60, EmitterId(2))"
            ]
        );
        assert_eq!(
            probe.calls("set_emitter_asset"),
            [
                "set_emitter_asset(EmitterId(1), 2533)",
                "set_emitter_asset(EmitterId(2), 2530)"
            ]
        );
        assert_eq!(phase_of(&mut probe), VanishPhase(1));
        assert_eq!(probe.me().step_timers.get(PHASE_TIMER), 0.3);
        assert_eq!(probe.calls("state_animation"), ["state_animation(Look,)"]);
        assert_eq!(
            probe.calls("set_collision_mode"),
            ["set_collision_mode(CollisionMode(6),)"]
        );
    }

    #[test]
    fn the_phases_run_in_order_and_the_last_one_rests() {
        let mut probe = entered();
        probe.set("resting", 9);
        probe.set_float("frame_delta", 0.4);
        drone_vanish_update(&mut probe, SLOT);
        assert_eq!(phase_of(&mut probe), VanishPhase(2));
        assert_eq!(
            probe.calls("start_music_track"),
            ["start_music_track(28, -1)"]
        );
        assert_eq!(
            probe.calls("stop_music_track_at_zero"),
            ["stop_music_track_at_zero(28,)"]
        );
        drone_vanish_update(&mut probe, SLOT);
        assert_eq!(phase_of(&mut probe), VanishPhase(3));
        assert_eq!(probe.calls("set_model_shown"), ["set_model_shown(0,)"]);
        assert_eq!(
            probe.calls("fade_music_track"),
            ["fade_music_track(28, 0, 2000)"]
        );
        // the alpha at the end of phase 2 is 0.
        assert_eq!(
            probe.calls("set_model_alpha").last().copied(),
            Some("set_model_alpha(0,)")
        );
        probe.set_float("frame_delta", 2.5);
        drone_vanish_update(&mut probe, SLOT);
        // Every frame asks for a state (NONE changes nothing); only the last one asks for the rest.
        assert_eq!(
            probe.calls("set_state"),
            [
                "set_state(PlayerStateId(0),)",
                "set_state(PlayerStateId(0),)",
                "set_state(PlayerStateId(9),)"
            ]
        );
    }

    #[test]
    fn the_alpha_follows_the_timer_as_a_truncated_ramp() {
        let mut probe = entered();
        probe.state_memory_phase(2);
        probe.me().step_timers.set(PHASE_TIMER, 0.3);
        probe.set_float("frame_delta", 0.1);
        drone_vanish_update(&mut probe, SLOT);
        // the timer is 0.2 after the count: 0.2 / 0.4 of 255 is 127.5, truncated.
        assert_eq!(probe.calls("set_model_alpha"), ["set_model_alpha(127,)"]);
    }

    #[test]
    fn the_sparkles_spawn_low_then_high_on_the_second_emitter_first() {
        let mut probe = entered();
        probe.me().position.set_y(5.0);
        probe.log.clear();
        spawn_vanish_sparkles(&mut probe, SLOT);
        let runs = probe.calls("run_particle_script");
        assert_eq!(runs.len(), 4);
        assert!(
            runs[0].contains("Some(EmitterId(2))")
                && runs[0].contains("y: 5.0")
                && runs[0].ends_with("[3])")
        );
        assert!(runs[1].contains("Some(EmitterId(1))") && runs[1].ends_with("[3])"));
        assert!(runs[2].contains("y: 135.0") && runs[2].ends_with("[4])"));
        assert!(runs[3].contains("Some(EmitterId(1))") && runs[3].ends_with("[4])"));
    }

    #[test]
    fn the_sparkle_loop_steps_by_a_fiftieth_and_a_nan_skips() {
        let mut probe = entered();
        probe.set_float("frame_delta", 0.05);
        probe.log.clear();
        run_vanish_sparkles(&mut probe, SLOT);
        // -0.05, -0.03, -0.01, +0.01: three steps of four scripts.
        assert_eq!(probe.calls("run_particle_script").len(), 12);
        probe
            .me()
            .state_memory
            .as_mut()
            .unwrap()
            .vanish_mut()
            .sparkle_countdown = f32::NAN;
        probe.log.clear();
        run_vanish_sparkles(&mut probe, SLOT);
        assert!(probe.calls("run_particle_script").is_empty());
    }

    #[test]
    fn a_countdown_that_reaches_exactly_zero_runs_no_step() {
        let mut probe = entered();
        probe.set_float("frame_delta", 0.5);
        probe
            .me()
            .state_memory
            .as_mut()
            .unwrap()
            .vanish_mut()
            .sparkle_countdown = 0.5;
        probe.log.clear();
        run_vanish_sparkles(&mut probe, SLOT);
        assert!(probe.calls("run_particle_script").is_empty());
    }

    #[test]
    fn exit_frees_the_emitters_second_first_and_drops_the_memory() {
        let mut probe = entered();
        probe.log.clear();
        drone_vanish_exit(&mut probe, SLOT);
        assert_eq!(
            probe
                .log
                .iter()
                .map(|l| l.split('(').next().unwrap())
                .collect::<Vec<_>>(),
            [
                "remove_emitter",
                "remove_emitter",
                "set_collision_mode",
                "reload_model"
            ]
        );
        assert_eq!(
            probe.calls("remove_emitter")[0],
            "remove_emitter(EmitterId(2),)"
        );
        assert!(probe.me().state_memory.is_none());
    }

    #[test]
    #[should_panic(expected = "the drone's vanish memory is read outside the mode")]
    fn reading_the_memory_outside_the_mode_panics() {
        let mut probe = DroneProbe::new();
        drone_vanish_update(&mut probe, SLOT);
    }

    impl DroneProbe {
        fn state_memory_phase(&mut self, phase: u8) {
            self.me().state_memory.as_mut().unwrap().vanish_mut().phase = VanishPhase(phase);
        }
    }
}
