//! `actors::player::states::drone::transform` (TU `bs/drone/xform.c`): the drone's mode "transform",
//! the generic change of transformation (the plan `plans/4d/s1/drone_transform.md`).
//!
//! Nine timed phases: the player floats up 90 units inside two opposing sparkle spirals while the
//! model wobbles and the screen turns red (1), the tint settles and the model squashes (2 to 4), a
//! burst of sparkles (5), the change of transformation (6), the reverse (7 to 9), then the resting
//! state.
//!
//! Equivalence decisions:
//! - The memory (`+0x18C`) is [`DroneMemory`]: the five one-store setters of the original
//!   (`func_808003BC`, `func_808003CC`, `func_808003DC`, `func_80800704`, `func_80800714`) are plain
//!   stores to its fields and carry their aliases there; `func_80800000_bsdronexform` is
//!   [`start_emitter`](crate::actors::player::states::drone::start_emitter) in the family's root.
//! - Everything the mode asks of other owners' code is a method of [`DroneTransformServices`] (one
//!   per original callee) or of the sparkle services the vanish shares; the player's own blocks
//!   (step timer 0, the flags, the position, the memory) are used directly.
//! - The pose hook (`bsdronexform_entrypoint_0`) is [`wobble_pose`], set by [`start_wobble`] and
//!   cleared by [`stop_wobble`]; it reads the memory of the player of the slot it is handed.
//! - Phase 8 counts the timer down after its stores, every other phase before them (the original's
//!   order); the stores of the phases read the timer as it is then.
//! - The memory is the one of the mode: a function that reads it outside the mode panics (the
//!   original reads through a pointer the lifecycle cleared), with its message.
//! - Truncations to a halfword and to a word are `truncate_to_i32`, which panics where the console
//!   stops the game (a NaN direction or progress: the stop points of the plan's contract).

use super::{DroneSharedServices, DroneSparkleServices, DroneSparkleTablesWorld};
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::states::memory::{DroneMemory, TransformPhase};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayersState, StepTimerId,
    TransformationId, TurnMode, YawUpdateMode,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{fmod, fraction_of_period, lerp, remap_clamped, sine_wave};
use bt_core::math::trig::{cos_degrees, sin_cos_degrees, sin_degrees};
use bt_core::math::vec3::Vec3;
use bt_render::animation::PoseBuffers;
use bt_render::gfx::split_screen::ViewHandle;
use bt_render::particles::manager::EmitterId;

/// The step timer of the phases (timer 0).
const PHASE_TIMER: StepTimerId = StepTimerId(0);

/// The flag the mode sets while it runs (`PlayerFlagId::TRANSFORMING`, 0x1B).
const TRANSFORMING: PlayerFlagId = PlayerFlagId::TRANSFORMING;

/// The capacity of each sparkle emitter.
const EMITTER_CAPACITY: i32 = 0x32;

/// The assets of the two spiral emitters.
const SPIRAL_ASSETS: [i32; 2] = [0x6F7, 0x6F8];

/// The step the spirals advance by (0.017 s) and the sparkles' size at the start of the mode.
const SPIRAL_STEP: f32 = 0.017;

/// The pose hook of a player, as the animation's post-process stores it.
pub type DronePoseHook<W> = crate::actors::player::appearance::animation::PoseHook<W>;

/// What the transform mode asks of other owners' code besides the sparkle services: one method per
/// original callee (the verification adapter answers each by a stub at the callee's address).
pub trait DroneTransformServices: PlayersState + DroneSharedServices {
    /// `func_8009C128`. Where the player is.
    /// Stands for `MovementWorld::player_own_position` on main: the unit drone folds it in.
    fn player_own_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009C150`. The height of the player's position.
    fn own_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009C118`. Sets the height of the player's position.
    fn set_own_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_8008FE68`. The main player's position (the original's: not this player's).
    /// Stands for `PlayerWorld::player_position` on main: the unit drone folds it in.
    fn player_position(&mut self) -> Vec3;
    /// `func_800BA930`. Makes an emitter's velocity a box between two vectors.
    fn set_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA75C`. Sets an emitter's origin.
    fn set_emitter_origin(&mut self, emitter: EmitterId, position: &Vec3);
    /// `func_800BA7C4`. Sets an emitter's range of start sizes.
    fn set_start_size_range(&mut self, emitter: EmitterId, min: f32, max: f32);
    /// `func_800BA22C`. Spawns particles of an emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800C59F0`. Tints the screen (the duration is 0).
    fn set_screen_tint(&mut self, red: i32, green: i32, blue: i32);
    /// `func_800DFF64`. Sets the scale of a bone of a pose.
    fn set_bone_scale(&mut self, pose: <Self as PoseBuffers>::Buffer, bone: i32, scale: &Vec3);
    /// `func_8008C9D8`. Sets the hook the animation's post-process calls last.
    fn set_pose_hook(&mut self, player: PlayerSlot, hook: Option<DronePoseHook<Self>>);

    /// `func_8009BA9C` with none. Clears the velocity.
    fn clear_velocity(&mut self, player: PlayerSlot);
    /// `func_8009B94C` with none. Clears the velocity the walk aims at.
    fn clear_target_velocity(&mut self, player: PlayerSlot);
    /// `func_8009BF5C`. Sets the pitch the player turns to.
    fn set_pitch_ideal(&mut self, player: PlayerSlot, angle: f32);
    /// `baroll_setIdeal`. Sets the roll the player turns to.
    fn set_roll_ideal(&mut self, player: PlayerSlot, angle: f32);

    /// `baphysics_set_type`. Sets the physics integrator.
    /// Stands for `MovementWorld::set_physics_mode` on main: the unit drone folds it in.
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);

    /// `func_800A33F8`. The transformation the mode changes to.
    fn wanted_transformation(&mut self, player: PlayerSlot) -> u8;
    /// `func_800A3410`. Makes the player a transformation.
    /// Stands for `LifecycleWorld::set_transformation` on main: the unit drone folds it in.
    fn set_transformation(&mut self, player: PlayerSlot, transformation: TransformationId);
    /// `func_800D5034`. Refills the health on a change of transformation.
    fn refill_on_change(&mut self, from: TransformationId, to: TransformationId);

    /// `func_8009DE38`. Plays a voice.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);

    /// `func_800A4C48`. The player's camera view.
    fn player_view(&mut self, player: PlayerSlot) -> Option<ViewHandle>;
    /// `func_800CA3F4`. Moves a point towards a view's position by a distance (the point is read
    /// and written through).
    fn move_towards_view(&mut self, view: Option<ViewHandle>, position: &mut Vec3, distance: f32);
    /// `func_800E1610`. Starts a shake at a point (the axis is the original's 2).
    fn start_shake_at(&mut self, axis: i32, amplitude: f32, decay: f32, position: &Vec3);
    /// `func_8009CEE8`. Lets the control locks announce themselves again.
    fn announce_again(&mut self, player: PlayerSlot);
}

/// The bound of the transform mode's functions.
pub trait DroneTransformBounds:
    PlayersState + DroneSparkleServices + DroneSparkleTablesWorld + DroneTransformServices
{
}

impl<W> DroneTransformBounds for W where
    W: PlayersState + DroneSparkleServices + DroneSparkleTablesWorld + DroneTransformServices
{
}

/// The mode's memory, read.
fn memory<W: PlayersState>(world: &W, player: PlayerSlot) -> &DroneMemory {
    world
        .player(player)
        .drone_memory
        .as_ref()
        .expect("the drone's transform memory is read outside the mode")
}

/// The mode's memory, written.
fn memory_mut<W: PlayersState>(world: &mut W, player: PlayerSlot) -> &mut DroneMemory {
    world
        .player_mut(player)
        .drone_memory
        .as_mut()
        .expect("the drone's transform memory is written outside the mode")
}

/// The emitter in a slot of the memory.
fn emitter_of<W: PlayersState>(world: &W, player: PlayerSlot, slot: usize) -> EmitterId {
    memory(world, player).emitters[slot].expect("the spiral's emitter is missing")
}

/// Creates the two sparkle emitters and sets the spirals' start values
/// (`func_80800304_bsdronexform`).
#[doc(alias = "func_80800304_bsdronexform")]
pub fn create_spirals<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    for (slot, asset) in SPIRAL_ASSETS.into_iter().enumerate() {
        let emitter = world.add_emitter(EMITTER_CAPACITY);
        memory_mut(world, player).emitters[slot] = Some(emitter);
        let script = world.drone_sparkle_scripts().transform_emitter.clone();
        super::start_emitter(world, emitter, &script, asset);
    }
    let memory = memory_mut(world, player);
    memory.spiral_countdown = 0.0;
    memory.spiral_time = 0.0;
    memory.spiral_speed = 1.0;
    memory.spiral_radius = 55.0;
    memory.sparkle_size = 0.35;
    memory.spiral_active = false;
}

/// Removes both sparkle emitters, the second first (`func_808002CC_bsdronexform`).
#[doc(alias = "func_808002CC_bsdronexform")]
pub fn free_spirals<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    let second = emitter_of(world, player, 1);
    world.remove_emitter(second);
    let first = emitter_of(world, player, 0);
    world.remove_emitter(first);
}

/// Points a sparkle emitter's velocity along a direction and sets its start size
/// (`func_80800050_bsdronexform`): the box of the velocity is the direction times 30, truncated to a
/// halfword, and 10 up, at both corners.
#[doc(alias = "func_80800050_bsdronexform")]
pub fn aim_sparkles<W: DroneTransformBounds>(
    world: &mut W,
    player: PlayerSlot,
    emitter: EmitterId,
    direction_x: f32,
    direction_z: f32,
) {
    let velocity_x = truncate_to_i32(direction_x * 30.0);
    let velocity_z = truncate_to_i32(direction_z * 30.0);
    let corner = [velocity_x as i16, 10, velocity_z as i16];
    world.set_velocity_box(emitter, corner, corner);
    let size = memory(world, player).sparkle_size;
    world.set_start_size_range(emitter, size, size);
}

/// Moves the two sparkle emitters along opposing spirals around the main player, one step
/// (`func_808000E4_bsdronexform`).
#[doc(alias = "func_808000E4_bsdronexform")]
pub fn step_spirals<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player_position();
    let time = memory(world, player).spiral_time;
    let fraction = fraction_of_period(time, 0.38);
    let sin_cos = sin_cos_degrees(360.0 * fraction);
    let (direction_x, direction_z) = (sin_cos.sin, sin_cos.cos);
    let radius = memory(world, player).spiral_radius;
    position.x += direction_x * radius;
    position.y += lerp(fraction_of_period(time, 1.14), 0.0, 130.0);
    position.z += direction_z * radius;
    let second = emitter_of(world, player, 1);
    aim_sparkles(world, player, second, direction_x, direction_z);
    world.set_emitter_origin(second, &position);
    world.spawn_particles(second, 1);

    let mut position = world.player_position();
    let angle = (1.0 - fmod(fraction + 0.5, 1.0)) * 360.0;
    let radius = memory(world, player).spiral_radius;
    position.x -= sin_degrees(angle) * radius;
    position.y += lerp(fraction_of_period(time, 1.14), 130.0, 0.0);
    position.z -= cos_degrees(angle) * radius;
    let first = emitter_of(world, player, 0);
    aim_sparkles(world, player, first, direction_x, direction_z);
    world.set_emitter_origin(first, &position);
    world.spawn_particles(first, 1);
}

/// Advances the spirals in fixed steps until the countdown catches up
/// (`func_8080051C_bsdronexform`): the countdown goes down by the frame's time, and while it is
/// below zero a step runs, the time grows by the step times the speed and the countdown by the
/// step (a NaN countdown skips the loop).
#[doc(alias = "func_8080051C_bsdronexform")]
pub fn run_spirals<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    memory_mut(world, player).spiral_countdown -= delta;
    while memory(world, player).spiral_countdown < 0.0 {
        step_spirals(world, player);
        let memory = memory_mut(world, player);
        memory.spiral_time += SPIRAL_STEP * memory.spiral_speed;
        memory.spiral_countdown += SPIRAL_STEP;
    }
}

/// The pose hook: squashes and stretches the model per axis (`bsdronexform_entrypoint_0`). It reads
/// the memory of the player of the slot it is handed.
#[doc(alias = "bsdronexform_entrypoint_0")]
pub fn wobble_pose<W: DroneTransformBounds>(
    world: &mut W,
    pose: <W as PoseBuffers>::Buffer,
    slot: PlayerSlot,
) {
    let memory = memory(world, slot);
    let (elapsed, scale, wobble) = (memory.elapsed, memory.scale, memory.wobble);
    let mut scales = [0.0f32; 3];
    for (axis, out) in scales.iter_mut().enumerate() {
        *out = sine_wave(elapsed + (axis as f32 / 3.0) * 0.5, 0.5) * (scale * wobble) + scale;
    }
    world.set_bone_scale(pose, 3, &Vec3::new(scales[0], scales[1], scales[2]));
}

/// Takes the pose hook off (`func_8080069C_bsdronexform`).
#[doc(alias = "func_8080069C_bsdronexform")]
pub fn stop_wobble<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    world.set_pose_hook(player, None);
}

/// Starts the wobble: no time elapsed, the scale 1, no wobble, and the pose hook on
/// (`func_808006BC_bsdronexform`).
#[doc(alias = "func_808006BC_bsdronexform")]
pub fn start_wobble<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    let memory = memory_mut(world, player);
    memory.elapsed = 0.0;
    memory.scale = 1.0;
    memory.wobble = 0.0;
    world.set_pose_hook(player, Some(wobble_pose::<W>));
}

/// Lets the wobble's time run by the frame's time (`func_80800724_bsdronexform`).
#[doc(alias = "func_80800724_bsdronexform")]
pub fn advance_wobble<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    memory_mut(world, player).elapsed += delta;
}

/// Runs the eight scripts of the burst of sparkles at a point, three chains (`func_808003EC_bsdronexform`):
/// the first two alone, the third, fourth and fifth chained through the emitter each run ends on,
/// then the sixth, seventh and eighth.
#[doc(alias = "func_808003EC_bsdronexform")]
pub fn burst_sparkles<W: DroneTransformBounds>(world: &mut W, position: &Vec3) {
    let scripts = world.drone_sparkle_scripts().transform_burst.clone();
    world.run_particle_script(None, Some(position), 1.0, &scripts[0]);
    world.run_particle_script(None, Some(position), 1.0, &scripts[1]);
    let mut emitter = world.run_particle_script(None, Some(position), 1.0, &scripts[2]);
    emitter = world.run_particle_script(emitter, Some(position), 1.0, &scripts[3]);
    world.run_particle_script(emitter, Some(position), 1.0, &scripts[4]);
    let mut emitter = world.run_particle_script(None, Some(position), 1.0, &scripts[5]);
    emitter = world.run_particle_script(emitter, Some(position), 1.0, &scripts[6]);
    world.run_particle_script(emitter, Some(position), 1.0, &scripts[7]);
}

/// How far a phase is, remapped: the timer of the phases over `duration` down to 0, mapped from
/// `from` to `to` (`func_80800B5C_bsdronexform`).
#[doc(alias = "func_80800B5C_bsdronexform")]
pub fn timer_progress<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    duration: f32,
    from: f32,
    to: f32,
) -> f32 {
    let timer = world.player(player).step_timers.get(PHASE_TIMER);
    remap_clamped(timer, duration, 0.0, from, to)
}

/// Enters a phase of the sequence and sets its timer (`func_80800758_bsdronexform`): the phase is
/// stored first.
#[doc(alias = "func_80800758_bsdronexform")]
pub fn enter_phase<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot, phase: i8) {
    memory_mut(world, player).phase = TransformPhase(phase);
    match phase {
        1 => {
            let height = world.own_height(player);
            let memory = memory_mut(world, player);
            memory.spiral_active = true;
            memory.start_height = height;
            memory.spiral_speed = 0.28;
            memory.spiral_radius = 180.0;
            memory.sparkle_size = 0.04;
            memory.wobble = 0.05;
            world.set_physics_mode(player, PlayerPhysicsMode(7));
            world.player_mut(player).step_timers.set(PHASE_TIMER, 2.8);
            world.play_voice_with_volume(player, 0x5D2, 1.0, 0x4E20);
        }
        2 => {
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.5);
            world.set_physics_mode(player, PlayerPhysicsMode(0xB));
        }
        3 => world.player_mut(player).step_timers.set(PHASE_TIMER, 0.05),
        4 => world.player_mut(player).step_timers.set(PHASE_TIMER, 0.8),
        5 => {
            let mut position = world.player_own_position(player);
            position.y += 30.0;
            let view = world.player_view(player);
            world.move_towards_view(view, &mut position, 80.0);
            burst_sparkles(world, &position);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.1);
        }
        6 => {
            let position = world.player_own_position(player);
            world.start_shake_at(2, 80.0, 0.85, &position);
            world.play_voice(player, 0x490, 1.0);
            let from = world.transformation(player);
            let wanted = world.wanted_transformation(player);
            world.refill_on_change(from, TransformationId(wanted));
            let wanted = world.wanted_transformation(player);
            world.set_transformation(player, TransformationId(wanted));
            world.reload_model(player);
            let animation = world.state_animation(player, AnimationTable::TransformEnd);
            world.play_loop_smooth(player, i32::from(animation.animation), animation.duration);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.1);
        }
        7 => world.player_mut(player).step_timers.set(PHASE_TIMER, 0.8),
        8 => world.player_mut(player).step_timers.set(PHASE_TIMER, 1.0),
        9 => {
            memory_mut(world, player).spiral_active = false;
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.7);
            world.set_physics_mode(player, PlayerPhysicsMode(7));
        }
        _ => {}
    }
}

/// The tint of the first phase's end and of the eighth's start: one channel's progress, truncated.
fn tint<W: PlayersState>(world: &W, player: PlayerSlot, duration: f32, from: f32, to: f32) -> i32 {
    truncate_to_i32(timer_progress(world, player, duration, from, to))
}

/// Counts the phase's timer down by the frame's time; true when it ran out.
fn count_down_phase<W: PlayersState>(world: &mut W, player: PlayerSlot, delta: f32) -> bool {
    world
        .player_mut(player)
        .step_timers
        .count_down(PHASE_TIMER, delta)
}

/// The mode's exit hook (`bsdronexform_entrypoint_1`).
#[doc(alias = "bsdronexform_entrypoint_1")]
pub fn drone_transform_exit<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    world.set_collision_mode(player, CollisionMode::SWEEP);
    world.set_screen_tint(0xFF, 0xFF, 0xFF);
    free_spirals(world, player);
    stop_wobble(world, player);
    world.announce_again(player);
    world.player_mut(player).flags.clear(TRANSFORMING);
    world.player_mut(player).release_drone_memory();
}

/// The mode's enter hook (`bsdronexform_entrypoint_2`).
#[doc(alias = "bsdronexform_entrypoint_2")]
pub fn drone_transform_enter<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .hold_drone_memory(DroneMemory::default());
    let animation = world.state_animation(player, AnimationTable::Transform);
    world.play_loop_smooth(player, i32::from(animation.animation), animation.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    world.clear_velocity(player);
    world.clear_target_velocity(player);
    world.set_pitch_ideal(player, 0.0);
    world.set_roll_ideal(player, 0.0);
    world.set_collision_mode(player, CollisionMode(6));
    create_spirals(world, player);
    start_wobble(world, player);
    let from = world.transformation(player);
    memory_mut(world, player).from_transformation = from.0;
    let wanted = world.wanted_transformation(player);
    memory_mut(world, player).target_transformation = wanted;
    world.player_mut(player).flags.set(TRANSFORMING);
    memory_mut(world, player).phase = TransformPhase(0);
    enter_phase(world, player, 1);
}

/// The mode's update hook (`bsdronexform_entrypoint_3`): the spirals and the wobble run, then the
/// phase's stores and its timer; the timer running out enters the next phase (the last one changes
/// to the resting state).
#[doc(alias = "bsdronexform_entrypoint_3")]
pub fn drone_transform_update<W: DroneTransformBounds>(world: &mut W, player: PlayerSlot) {
    if memory(world, player).spiral_active {
        run_spirals(world, player);
    }
    advance_wobble(world, player);
    let delta = world.frame_delta();
    let start_height = memory(world, player).start_height;
    match memory(world, player).phase.0 {
        1 => {
            let done = count_down_phase(world, player, delta);
            let height = start_height + timer_progress(world, player, 2.8, 0.0, 90.0);
            world.set_own_height(player, height);
            let speed = timer_progress(world, player, 2.8, 0.28, 1.0);
            let radius = timer_progress(world, player, 2.8, 180.0, 55.0);
            let size = timer_progress(world, player, 2.8, 0.04, 0.35);
            let scale = timer_progress(world, player, 2.8, 1.0, 0.8);
            let wobble = timer_progress(world, player, 2.8, 0.05, 0.4);
            let memory = memory_mut(world, player);
            memory.spiral_speed = speed;
            memory.spiral_radius = radius;
            memory.sparkle_size = size;
            memory.scale = scale;
            memory.wobble = wobble;
            let red = tint(world, player, 2.8, 255.0, 200.0);
            let green = tint(world, player, 2.8, 255.0, 80.0);
            let blue = tint(world, player, 2.8, 255.0, 80.0);
            world.set_screen_tint(red, green, blue);
            if done {
                enter_phase(world, player, 2);
            }
        }
        2 => {
            let done = count_down_phase(world, player, delta);
            memory_mut(world, player).wobble = timer_progress(world, player, 0.5, 0.4, 0.6);
            if done {
                enter_phase(world, player, 3);
            }
        }
        3 => {
            let done = count_down_phase(world, player, delta);
            memory_mut(world, player).scale = timer_progress(world, player, 0.05, 0.8, 1.2);
            if done {
                enter_phase(world, player, 4);
            }
        }
        4 => {
            let done = count_down_phase(world, player, delta);
            memory_mut(world, player).scale = timer_progress(world, player, 0.8, 1.2, 0.09);
            if done {
                enter_phase(world, player, 5);
            }
        }
        5 => {
            if count_down_phase(world, player, delta) {
                enter_phase(world, player, 6);
            }
        }
        6 => {
            if count_down_phase(world, player, delta) {
                enter_phase(world, player, 7);
            }
        }
        7 => {
            let done = count_down_phase(world, player, delta);
            memory_mut(world, player).scale = timer_progress(world, player, 0.8, 0.09, 1.0);
            if done {
                enter_phase(world, player, 8);
            }
        }
        8 => {
            let size = timer_progress(world, player, 1.0, 0.35, 0.03);
            let wobble = timer_progress(world, player, 1.0, 0.6, 0.05);
            let memory = memory_mut(world, player);
            memory.sparkle_size = size;
            memory.wobble = wobble;
            let red = tint(world, player, 1.0, 200.0, 255.0);
            let green = tint(world, player, 1.0, 80.0, 255.0);
            let blue = tint(world, player, 1.0, 80.0, 255.0);
            world.set_screen_tint(red, green, blue);
            if count_down_phase(world, player, delta) {
                enter_phase(world, player, 9);
            }
        }
        9 => {
            let done = count_down_phase(world, player, delta);
            let height = start_height + timer_progress(world, player, 0.7, 90.0, 0.0);
            world.set_own_height(player, height);
            if done {
                let state = world.resting_state(player);
                world.set_state(player, state);
            }
        }
        _ => {}
    }
}

/// A world for the unit tests of the two modes: a roster with two players, a log of every service
/// call and scripted answers.
#[cfg(test)]
pub(crate) mod probe {
    use super::super::vanish::DroneVanishServices;
    use super::*;
    use crate::actors::player::collision::CollisionMode;
    use crate::actors::player::movement::physics::{GotoEasing, GotoStepHook};
    use crate::actors::player::state_machine::DroneRequest;
    use crate::actors::player::state_machine::form_data::StateAnimation;
    use crate::actors::player::states::answers::StateAnswers;
    use crate::actors::player::states::drone::DroneSparkleScripts;
    use crate::actors::player::{InterruptId, InterruptReply, PlayerStateId};
    use crate::actors::player::{Player, Players};
    use bt_assets::anim::AnimationSettings;
    use bt_render::animation::controller::AnimationController;
    use bt_render::animation::pose_cache::PoseCache;
    use bt_render::animation::{AnimationEvaluator, PoseHandle};
    use std::collections::BTreeMap;

    /// The player the modes run for, and the main player (another slot).
    pub(crate) const SLOT: PlayerSlot = PlayerSlot(1);
    pub(crate) const MAIN: PlayerSlot = PlayerSlot(0);

    #[derive(Default)]
    pub(crate) struct DroneProbe {
        pub(crate) players: Players<DroneProbe>,
        pub(crate) log: Vec<String>,
        pub(crate) scripts: DroneSparkleScripts,
        ints: BTreeMap<&'static str, i64>,
        floats: BTreeMap<&'static str, f32>,
        next_emitter: u32,
        pub(crate) hook: Option<DronePoseHook<DroneProbe>>,
    }

    impl DroneProbe {
        /// The synthetic sine table of the tests of `bt_core::math` (not the game's, D-18).
        fn install_test_table() {
            use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};
            let words: Vec<u32> = (0..SINE_TABLE_LEN)
                .map(|k| {
                    let exact = match k {
                        0 | 1024 => Some(0.0),
                        512 => Some(1.0),
                        1536 => Some(-1.0),
                        _ => None,
                    };
                    exact
                        .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                        .to_bits()
                })
                .collect();
            SineTable::from_words(&words).unwrap().install();
        }

        pub(crate) fn new() -> Self {
            Self::install_test_table();
            let mut probe = DroneProbe::default();
            for slot in [MAIN, SLOT] {
                let mut player = Player::new(slot);
                player.animation.controller = Some(AnimationController::new(
                    &mut PoseCache::new(),
                    &AnimationSettings::new(0),
                ));
                probe.players.slots[slot.index()] = Some(Box::new(player));
            }
            probe.scripts.transform_emitter = vec![1];
            for (index, script) in probe.scripts.transform_burst.iter_mut().enumerate() {
                *script = vec![10 + index as i16];
            }
            probe.scripts.vanish_emitter = vec![2];
            probe.scripts.vanish_low = vec![3];
            probe.scripts.vanish_high = vec![4];
            probe.set_float("frame_delta", 0.05);
            probe
        }

        pub(crate) fn set(&mut self, key: &'static str, value: i64) {
            self.ints.insert(key, value);
        }

        pub(crate) fn set_float(&mut self, key: &'static str, value: f32) {
            self.floats.insert(key, value);
        }

        fn int(&self, key: &'static str) -> i64 {
            self.ints.get(key).copied().unwrap_or(0)
        }

        fn log(&mut self, text: String) {
            self.log.push(text);
        }

        pub(crate) fn calls(&self, name: &str) -> Vec<&str> {
            self.log
                .iter()
                .filter(|line| line.starts_with(name))
                .map(String::as_str)
                .collect()
        }

        pub(crate) fn me(&mut self) -> &mut Player<DroneProbe> {
            self.player_mut(SLOT)
        }
    }

    impl PoseBuffers for DroneProbe {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for DroneProbe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for DroneProbe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl DroneSparkleTablesWorld for DroneProbe {
        fn drone_sparkle_scripts(&self) -> &DroneSparkleScripts {
            &self.scripts
        }
    }

    impl DroneSparkleServices for DroneProbe {
        fn add_emitter(&mut self, capacity: i32) -> EmitterId {
            self.next_emitter += 1;
            let emitter = EmitterId(self.next_emitter);
            self.log(format!("add_emitter{:?}", (capacity, emitter)));
            emitter
        }
        fn remove_emitter(&mut self, emitter: EmitterId) {
            self.log(format!("remove_emitter{:?}", (emitter,)));
        }
        fn run_particle_script(
            &mut self,
            target: Option<EmitterId>,
            position: Option<&Vec3>,
            scale: f32,
            script: &[i16],
        ) -> Option<EmitterId> {
            self.log(format!(
                "run_particle_script{:?}",
                (target, position.copied(), scale, script)
            ));
            target.or(Some(EmitterId(100 + u32::from(script[0] as u16))))
        }
        fn set_emitter_asset(&mut self, emitter: EmitterId, asset: i32) {
            self.log(format!("set_emitter_asset{:?}", (emitter, asset)));
        }
    }

    impl DroneVanishServices for DroneProbe {
        fn player_position_of(&mut self, player: PlayerSlot) -> Vec3 {
            self.player(player).position.get()
        }
        fn set_model_alpha(&mut self, _: PlayerSlot, alpha: i32) {
            self.log(format!("set_model_alpha{:?}", (alpha,)));
        }
        fn set_model_shown(&mut self, _: PlayerSlot, shown: i32) {
            self.log(format!("set_model_shown{:?}", (shown,)));
        }
        fn start_music_track(&mut self, track: i32, volume: i32) {
            self.log(format!("start_music_track{:?}", (track, volume)));
        }
        fn stop_music_track_at_zero(&mut self, track: i32) {
            self.log(format!("stop_music_track_at_zero{:?}", (track,)));
        }
        fn fade_music_track(&mut self, track: i32, volume: i32, steps: i32) {
            self.log(format!("fade_music_track{:?}", (track, volume, steps)));
        }
    }

    impl DroneTransformServices for DroneProbe {
        fn player_own_position(&mut self, player: PlayerSlot) -> Vec3 {
            self.log(format!("player_own_position{:?}", (player,)));
            self.player(player).position.get()
        }
        fn own_height(&mut self, player: PlayerSlot) -> f32 {
            self.player(player).position.y()
        }
        fn set_own_height(&mut self, player: PlayerSlot, height: f32) {
            self.player_mut(player).position.set_y(height);
        }
        fn player_position(&mut self) -> Vec3 {
            self.player(MAIN).position.get()
        }
        fn set_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]) {
            self.log(format!("set_velocity_box{:?}", (emitter, min, max)));
        }
        fn set_emitter_origin(&mut self, emitter: EmitterId, position: &Vec3) {
            self.log(format!("set_emitter_origin{:?}", (emitter, position)));
        }
        fn set_start_size_range(&mut self, emitter: EmitterId, min: f32, max: f32) {
            self.log(format!("set_start_size_range{:?}", (emitter, min, max)));
        }
        fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
            self.log(format!("spawn_particles{:?}", (emitter, count)));
        }
        fn set_screen_tint(&mut self, red: i32, green: i32, blue: i32) {
            self.log(format!("set_screen_tint{:?}", (red, green, blue)));
        }
        fn set_bone_scale(&mut self, _: (), bone: i32, scale: &Vec3) {
            self.log(format!("set_bone_scale{:?}", (bone, scale)));
        }
        fn set_pose_hook(&mut self, _: PlayerSlot, hook: Option<DronePoseHook<Self>>) {
            self.log(format!("set_pose_hook{:?}", (hook.is_some(),)));
            self.hook = hook;
        }

        fn clear_velocity(&mut self, _: PlayerSlot) {
            self.log("clear_velocity".to_string());
        }
        fn clear_target_velocity(&mut self, _: PlayerSlot) {
            self.log("clear_target_velocity".to_string());
        }
        fn set_pitch_ideal(&mut self, _: PlayerSlot, angle: f32) {
            self.log(format!("set_pitch_ideal{:?}", (angle,)));
        }
        fn set_roll_ideal(&mut self, _: PlayerSlot, angle: f32) {
            self.log(format!("set_roll_ideal{:?}", (angle,)));
        }

        fn set_physics_mode(&mut self, _: PlayerSlot, mode: PlayerPhysicsMode) {
            self.log(format!("set_physics_mode{:?}", (mode,)));
        }

        fn wanted_transformation(&mut self, _: PlayerSlot) -> u8 {
            self.int("wanted") as u8
        }
        fn set_transformation(&mut self, _: PlayerSlot, transformation: TransformationId) {
            self.log(format!(
                "set_transformation{:?}",
                (i32::from(transformation.0),)
            ));
        }
        fn refill_on_change(&mut self, from: TransformationId, to: TransformationId) {
            self.log(format!("refill_on_change{:?}", (from, to)));
        }

        fn play_voice(&mut self, _: PlayerSlot, sound: i32, pitch: f32) {
            self.log(format!("play_voice{:?}", (sound, pitch)));
        }

        fn player_view(&mut self, _: PlayerSlot) -> Option<ViewHandle> {
            Some(ViewHandle(5))
        }
        fn move_towards_view(
            &mut self,
            view: Option<ViewHandle>,
            position: &mut Vec3,
            distance: f32,
        ) {
            self.log(format!(
                "move_towards_view{:?}",
                (view, &*position, distance)
            ));
            position.x += 1.0;
        }
        fn start_shake_at(&mut self, axis: i32, amplitude: f32, decay: f32, position: &Vec3) {
            self.log(format!(
                "start_shake_at{:?}",
                (axis, amplitude, decay, position)
            ));
        }
        fn announce_again(&mut self, _: PlayerSlot) {
            self.log("announce_again".to_string());
        }
    }
    impl DroneSharedServices for DroneProbe {
        fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
            TransformationId(self.int("transformation") as u8)
        }
        fn state_animation(&mut self, _: PlayerSlot, table: AnimationTable) -> StateAnimation {
            self.log(format!("state_animation{:?}", (table,)));
            StateAnimation {
                state: 0,
                animation: 7,
                duration: 1.5,
            }
        }
        fn play_loop_smooth(&mut self, _: PlayerSlot, animation: i32, duration: f32) {
            self.log(format!("play_loop_smooth{:?}", (animation, duration)));
        }
        fn set_modes(
            &mut self,
            _: PlayerSlot,
            animation: PlayerAnimUpdateMode,
            yaw: YawUpdateMode,
            turn: TurnMode,
            physics: PlayerPhysicsMode,
        ) {
            self.log(format!("set_modes{:?}", (animation, yaw, turn, physics)));
        }
        fn set_state(&mut self, _: PlayerSlot, state: PlayerStateId) {
            self.log(format!("set_state{:?}", (state,)));
        }
        fn resting_state(&mut self, _: PlayerSlot) -> PlayerStateId {
            PlayerStateId(self.int("resting") as i32)
        }
        fn falling_state(&mut self, _: PlayerSlot) -> PlayerStateId {
            unreachable!("DroneSharedServices::falling_state is not reached by this file's tests")
        }
        fn frame_delta(&mut self) -> f32 {
            self.floats["frame_delta"]
        }
        fn set_keep_position(&mut self, _: PlayerSlot, _: i32) {
            unreachable!(
                "DroneSharedServices::set_keep_position is not reached by this file's tests"
            )
        }
        fn set_target_speed(&mut self, _: PlayerSlot, _: f32) {
            unreachable!(
                "DroneSharedServices::set_target_speed is not reached by this file's tests"
            )
        }
        fn set_ideal_yaw(&mut self, _: PlayerSlot, _: f32) {
            unreachable!("DroneSharedServices::set_ideal_yaw is not reached by this file's tests")
        }
        fn interrupt_code(&mut self, _: PlayerSlot) -> InterruptId {
            unreachable!("DroneSharedServices::interrupt_code is not reached by this file's tests")
        }
        fn set_reply(&mut self, _: PlayerSlot, _: InterruptReply) {
            unreachable!("DroneSharedServices::set_reply is not reached by this file's tests")
        }
        fn goto_reset(&mut self, _: PlayerSlot) {
            unreachable!("DroneSharedServices::goto_reset is not reached by this file's tests")
        }
        fn goto_set_destination(&mut self, _: PlayerSlot, _: &Vec3) {
            unreachable!(
                "DroneSharedServices::goto_set_destination is not reached by this file's tests"
            )
        }
        fn goto_set_duration(&mut self, _: PlayerSlot, _: f32) {
            unreachable!(
                "DroneSharedServices::goto_set_duration is not reached by this file's tests"
            )
        }
        fn goto_set_hooks(
            &mut self,
            _: PlayerSlot,
            _: Option<GotoEasing<Self>>,
            _: Option<GotoStepHook<Self>>,
        ) {
            unreachable!("DroneSharedServices::goto_set_hooks is not reached by this file's tests")
        }
        fn goto_start(&mut self, _: PlayerSlot) {
            unreachable!("DroneSharedServices::goto_start is not reached by this file's tests")
        }
        fn goto_arrived(&mut self, _: PlayerSlot) -> bool {
            unreachable!("DroneSharedServices::goto_arrived is not reached by this file's tests")
        }
        fn goto_distance_left(&mut self, _: PlayerSlot) -> f32 {
            unreachable!(
                "DroneSharedServices::goto_distance_left is not reached by this file's tests"
            )
        }
        fn play_voice_with_volume(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            self.log(format!(
                "play_voice_with_volume{:?}",
                (sound, pitch, volume)
            ));
        }
        fn set_collision_mode(&mut self, _: PlayerSlot, mode: CollisionMode) {
            self.log(format!("set_collision_mode{:?}", (mode,)));
        }
        fn reload_model(&mut self, _: PlayerSlot) {
            self.log("reload_model".to_string());
        }
    }

    impl StateAnswers for DroneProbe {
        fn answer_interrupt(&mut self, _: PlayerSlot) {
            self.log("answer_interrupt".to_string());
        }
        fn answer_interrupt_later(&mut self, _: PlayerSlot) {
            self.log("answer_interrupt_later".to_string());
        }
        fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
            unreachable!(
                "StateAnswers::answer_interrupt_carrying is not reached by this file's tests"
            )
        }
        fn drone_state(&mut self, _: PlayerSlot, _: DroneRequest<'_>) -> PlayerStateId {
            unreachable!("StateAnswers::drone_state is not reached by this file's tests")
        }
        fn state_from_flags(&mut self, _: PlayerSlot, _: PlayerStateId) -> PlayerStateId {
            unreachable!("StateAnswers::state_from_flags is not reached by this file's tests")
        }
        fn attack_state(&mut self, _: PlayerSlot, _: PlayerStateId, _: bool) -> PlayerStateId {
            unreachable!("StateAnswers::attack_state is not reached by this file's tests")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::probe::{DroneProbe, MAIN, SLOT};
    use super::*;

    fn entered() -> DroneProbe {
        let mut probe = DroneProbe::new();
        probe.set("transformation", 3);
        probe.set("wanted", 5);
        drone_transform_enter(&mut probe, SLOT);
        probe
    }

    fn memory_of(probe: &mut DroneProbe) -> &mut DroneMemory {
        probe.me().drone_memory.as_mut().unwrap()
    }

    #[test]
    fn enter_sets_the_first_phase_up() {
        let mut probe = entered();
        let memory = memory_of(&mut probe).clone();
        assert_eq!(memory.phase, TransformPhase(1));
        assert_eq!(memory.from_transformation, 3);
        assert_eq!(memory.target_transformation, 5);
        assert!(memory.spiral_active);
        assert_eq!(memory.spiral_speed, 0.28);
        assert_eq!(memory.spiral_radius, 180.0);
        assert_eq!(memory.sparkle_size, 0.04);
        assert_eq!(memory.wobble, 0.05);
        assert_eq!(memory.scale, 1.0);
        assert_eq!(probe.me().step_timers.get(PHASE_TIMER), 2.8);
        assert!(probe.me().flags.get(TRANSFORMING) != 0);
        assert_eq!(probe.calls("add_emitter").len(), 2);
        assert_eq!(probe.calls("set_pose_hook"), ["set_pose_hook(true,)"]);
    }

    #[test]
    fn exit_frees_the_second_emitter_first_and_the_memory() {
        let mut probe = entered();
        probe.log.clear();
        drone_transform_exit(&mut probe, SLOT);
        let removed = probe.calls("remove_emitter");
        assert_eq!(
            removed,
            [
                "remove_emitter(EmitterId(2),)",
                "remove_emitter(EmitterId(1),)"
            ]
        );
        assert!(probe.me().drone_memory.is_none());
        assert!(!probe.me().flags.get(TRANSFORMING) != 0);
        assert_eq!(probe.calls("set_pose_hook"), ["set_pose_hook(false,)"]);
    }

    #[test]
    fn the_first_phase_moves_the_player_up_and_tints_the_screen() {
        let mut probe = entered();
        probe.set_float("frame_delta", 1.4);
        drone_transform_update(&mut probe, SLOT);
        // half of 2.8 s left: halfway up, the tint halfway.
        assert_eq!(probe.me().position.y(), 45.0);
        assert_eq!(
            probe.calls("set_screen_tint").last().copied(),
            Some("set_screen_tint(227, 167, 167)")
        );
    }

    #[test]
    fn a_timer_that_runs_out_enters_the_next_phase() {
        let mut probe = entered();
        probe.set_float("frame_delta", 3.0);
        drone_transform_update(&mut probe, SLOT);
        assert_eq!(memory_of(&mut probe).phase, TransformPhase(2));
        assert_eq!(probe.me().step_timers.get(PHASE_TIMER), 0.5);
        assert!(
            probe
                .calls("set_physics_mode")
                .contains(&"set_physics_mode(PlayerPhysicsMode(11),)")
        );
    }

    #[test]
    fn phase_six_changes_the_transformation_and_refills_first() {
        let mut probe = entered();
        probe.log.clear();
        enter_phase(&mut probe, SLOT, 6);
        let names: Vec<_> = probe
            .log
            .iter()
            .map(|line| line.split('(').next().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "player_own_position",
                "start_shake_at",
                "play_voice",
                "refill_on_change",
                "set_transformation",
                "reload_model",
                "state_animation",
                "play_loop_smooth"
            ]
        );
        assert_eq!(
            probe.calls("refill_on_change"),
            ["refill_on_change(TransformationId(3), TransformationId(5))"]
        );
    }

    #[test]
    fn phase_eight_counts_down_after_its_stores_and_the_last_phase_rests() {
        let mut probe = entered();
        memory_of(&mut probe).phase = TransformPhase(8);
        probe.me().step_timers.set(PHASE_TIMER, 0.5);
        probe.set_float("frame_delta", 0.25);
        drone_transform_update(&mut probe, SLOT);
        // the stores saw the timer at 0.5 (before the count): halfway.
        assert_eq!(memory_of(&mut probe).sparkle_size, 0.19);
        assert_eq!(probe.me().step_timers.get(PHASE_TIMER), 0.25);
        memory_of(&mut probe).phase = TransformPhase(9);
        probe.set("resting", 77);
        probe.set_float("frame_delta", 1.0);
        drone_transform_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), ["set_state(PlayerStateId(77),)"]);
    }

    #[test]
    fn the_spirals_step_until_the_countdown_catches_up_and_a_nan_skips() {
        let mut probe = entered();
        probe.me().position.set_y(0.0);
        probe.set_float("frame_delta", 0.05);
        run_spirals(&mut probe, SLOT);
        // 0.05 s: three steps of 0.017 (-0.05, -0.033, -0.016, +0.001).
        assert_eq!(probe.calls("spawn_particles").len(), 6);
        memory_of(&mut probe).spiral_countdown = f32::NAN;
        probe.log.clear();
        run_spirals(&mut probe, SLOT);
        assert!(probe.calls("spawn_particles").is_empty());
    }

    #[test]
    fn a_countdown_that_reaches_exactly_zero_runs_no_step() {
        let mut probe = entered();
        probe.set_float("frame_delta", 0.5);
        memory_of(&mut probe).spiral_countdown = 0.5;
        probe.log.clear();
        run_spirals(&mut probe, SLOT);
        assert!(probe.calls("spawn_particles").is_empty());
        assert_eq!(memory_of(&mut probe).spiral_countdown, 0.0);
    }

    #[test]
    fn the_sparkles_aim_along_the_direction_times_thirty() {
        let mut probe = entered();
        probe.log.clear();
        aim_sparkles(&mut probe, SLOT, EmitterId(1), 0.5, -1.0);
        assert_eq!(
            probe.calls("set_velocity_box"),
            ["set_velocity_box(EmitterId(1), [15, 10, -30], [15, 10, -30])"]
        );
    }

    #[test]
    fn the_main_players_position_is_the_spirals_centre() {
        let mut probe = entered();
        probe.player_mut(MAIN).position.set_y(1000.0);
        probe.log.clear();
        step_spirals(&mut probe, SLOT);
        let origins = probe.calls("set_emitter_origin");
        assert_eq!(origins.len(), 2);
        // the height is the main player's 1000 plus 0 to 130: never the transforming player's.
        assert!(
            origins.iter().all(|line| line.contains("y: 1")),
            "{origins:?}"
        );
    }

    #[test]
    fn the_pose_hook_is_the_wobble_and_reads_its_own_players_memory() {
        let mut probe = entered();
        let hook = probe.hook.expect("the hook is set");
        assert!(std::ptr::fn_addr_eq(
            hook,
            wobble_pose::<DroneProbe> as DronePoseHook<DroneProbe>
        ));
        memory_of(&mut probe).wobble = 0.0;
        memory_of(&mut probe).scale = 2.0;
        probe.log.clear();
        hook(&mut probe, (), SLOT);
        assert_eq!(
            probe.calls("set_bone_scale"),
            ["set_bone_scale(3, Vec3 { x: 2.0, y: 2.0, z: 2.0 })"]
        );
    }

    #[test]
    #[should_panic(expected = "the drone's transform memory is read outside the mode")]
    fn reading_the_memory_outside_the_mode_panics() {
        let mut probe = DroneProbe::new();
        probe.set_float("frame_delta", 0.1);
        drone_transform_update(&mut probe, SLOT);
    }

    #[test]
    fn the_burst_chains_its_scripts_through_the_emitters_they_end_on() {
        let mut probe = DroneProbe::new();
        burst_sparkles(&mut probe, &Vec3::new(1.0, 2.0, 3.0));
        let runs = probe.calls("run_particle_script");
        assert_eq!(runs.len(), 8);
        assert!(runs[0].contains("None"));
        assert!(runs[3].contains("Some(EmitterId(112))"));
        assert!(runs[4].contains("Some(EmitterId(112))"));
        assert!(runs[6].contains("Some(EmitterId(115))"));
    }

    #[test]
    fn timer_progress_maps_the_timer_between_its_ends() {
        let mut probe = DroneProbe::new();
        probe.me().step_timers.set(PHASE_TIMER, 0.5);
        assert_eq!(timer_progress(&probe, SLOT, 1.0, 0.0, 10.0), 5.0);
    }

    #[test]
    fn phase_five_bursts_at_the_point_the_view_pulled_thirty_above_the_player() {
        let mut probe = entered();
        probe.me().position.set_y(10.0);
        probe.log.clear();
        enter_phase(&mut probe, SLOT, 5);
        assert_eq!(
            probe.calls("move_towards_view"),
            ["move_towards_view(Some(ViewHandle(5)), Vec3 { x: 0.0, y: 40.0, z: 0.0 }, 80.0)"]
        );
        // the probe's view moves the point 1 along x: the burst is at the moved point.
        let runs = probe.calls("run_particle_script");
        assert_eq!(runs.len(), 8);
        assert!(
            runs.iter().all(|run| run.contains("x: 1.0, y: 40.0")),
            "{runs:?}"
        );
        assert_eq!(probe.me().step_timers.get(PHASE_TIMER), 0.1);
    }
}
