//! `actors::transformations::washing_machine::states` (TU `bs/washer.c`, overlay `bswasher`): the
//! states of the washing machine (Grunty Industries' transformation, class 21): die, drone, fall,
//! jump, walk, spin-out, bounce, rest, idle, washing a dirty factory worker and the laundry shot,
//! one module per state. This module holds what they share: the names, the services, the scratch
//! views, the table's rows, the session (the family's enter, leave and update), the stick's
//! speed, the ground's decision, the interrupt and the step's dust.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The states' phase words stay raw in the scratch (G1): a phase is an enum with `of(word)`
//!   (the wash's setter and the death's are the ones the oracle reaches); a word outside it runs
//!   no arm (the original's `switch` has no `default`).
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3).
//! - A call without arguments (`bawasher_entrypoint_1()`, `_baspin_entrypoint_1()`, …) passes the
//!   player still in `$a0` (G4); a hook declared `int` or `s32` without `return` returns nothing
//!   (G5).
//! - The fall's and the jump's phases are the detonator's (the same words and meaning); the
//!   interrupt hooks the table names (`func_80099AA8`, `_basudie_entrypoint_11`,
//!   `_bsdrone_entrypoint_3`) are the detonator's thin hooks.
//! - The services the states call on other owners' code are the narrow traits of the
//!   detonator's family, [`WasherServices`] and wave 5's [`SkivvyWorld`] (the dirty worker; no
//!   deferred entry).
//! - The pitch factor the session computes and drops (the van stores it, the washer has no
//!   engine) is not computed.
//! - The interrupt answer of nine states runs after the wash worker's branch, as the original (no
//!   `return`): both calls happen.
//!
//! Glitch candidates (a panic, one row in DEVIATIONS each): a wash state that runs without a
//! worker passes `None` to wave 5 (no panic); the deferred laundry of a missing player stops
//! ("laundry for a missing player", in `component`).

use super::component::update_washer_form;
use super::laundry::LaundryBounds;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{BoneOverridesRef, DeferredWorld, ParticleScriptRef};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    InterruptId, PlayerFlagId, PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript,
    StepTimerId, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{DetonatorBounds, DetonatorStates};
use bt_audio::sfx::SourceId;
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

pub mod bounce;
pub mod die;
pub mod drone;
pub mod fall;
pub mod idle;
pub mod jump;
pub mod rest;
pub mod shoot;
pub mod spin;
pub mod walk;
pub mod wash_worker;

// ===================================================================== names

impl PlayerStateId {
    /// The washing machine's idle.
    pub const WASHER_IDLE: Self = Self(0x32);
    /// The washing machine's walk.
    pub const WASHER_WALK: Self = Self(0x33);
    /// The washing machine's jump.
    pub const WASHER_JUMP: Self = Self(0x35);
    /// The washing machine's fall.
    pub const WASHER_FALL: Self = Self(0x36);
    /// The washing machine washes a dirty factory worker.
    pub const WASHER_WASH_WORKER: Self = Self(0x37);
    /// The washing machine's laundry shot.
    pub const WASHER_SHOOT: Self = Self(0x38);
    /// The washing machine's spin-out.
    pub const WASHER_SPIN_OUT: Self = Self(0x3E);
    /// The washing machine's death.
    pub const WASHER_DIE: Self = Self(0x43);
    /// The washing machine's drone.
    pub const WASHER_DRONE: Self = Self(0x5D);
    /// The washing machine's bounce (the hurt one).
    pub const WASHER_BOUNCE: Self = Self(0x8E);
    /// The washing machine's rest.
    pub const WASHER_REST: Self = Self(0x92);
}

impl InterruptId {
    /// A dirty factory worker asks to be washed: its marker comes in the arguments (wave 5's
    /// worker sends it).
    pub const WASH_WORKER: Self = Self(0x65);
}

/// Step timer 2: the drone's shot cooldown.
pub const SHOT_COOLDOWN: StepTimerId = StepTimerId(2);

/// The sounds of the shot, of the wash and of the idle, and of the crash.
pub const SHOT_SOUND: i32 = 0x573;
pub const SHOT_VOICE: i32 = 0x406;
pub const WASH_THUMP: i32 = 0x5E7;
pub const WASH_SPLASH: i32 = 0x519;
pub const IDLE_HUM: i32 = 0x4A1;
pub const CRASH_SOUND: i32 = 0x417;
pub const CRASH_VOICE: i32 = 0x428;
/// The volume of the shot's sounds and of the wash's sounds.
pub const SHOT_VOLUME: i32 = 0x4E20;

/// The sound scripts, by symbol (G10): places in the table the world loads.
pub mod sounds {
    use crate::actors::framework::world::SoundScriptRef;
    /// `D_80801E50_bswasher` (16 bytes): the walk's loop.
    pub const WALK_SOUND: SoundScriptRef = SoundScriptRef(0);
    /// `D_80801EB0_bswasher` (20 bytes): the wash's loop.
    pub const WASH_SOUND: SoundScriptRef = SoundScriptRef(1);
}

/// The particle scripts, by symbol (G10): places in the table the world loads.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_80801D60_bswasher` (a table of 0xAC bytes): the dust of a step.
    pub const STEP_DUST: ParticleScriptRef = ParticleScriptRef(0);
}

/// The buttons the states read: the jump button (`bakey_pressed(player, 8)`) and the shot's
/// button (`bakey_pressed(player, 1)`).
pub(super) const JUMP_BUTTON: ControllerButton = ControllerButton::A;
pub(super) const SHOT_BUTTON: ControllerButton = ControllerButton::Z;

/// The animations of the states (animation assets by number).
pub(super) const DIE_ANIMATION: i32 = 0x32;
pub(super) const JUMP_ANIMATION: i32 = 0x355;
pub(super) const WASH_ANIMATION: i32 = 0x354;
pub(super) const IDLE_ANIMATION: i32 = 0x356;
pub(super) const SHOT_ANIMATION: i32 = 0x357;
pub(super) const BOUNCE_ANIMATION: i32 = 0x358;
pub(super) const WALK_ANIMATION: i32 = 0x359;

// ================================================================== services

/// The services of other owners' code the washer's states and form call (level 4).
pub trait WasherServices {
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D820`. One of two cries on the voice.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009DBB0`. A sound at a random pitch between two bounds, at a volume.
    fn play_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume: i32,
    );
    /// `func_8009DEC0`. A voice at a random pitch between two bounds, at a random volume.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_800C35E8`. Puts a source at a position.
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C31DC`. Sets a source's pitch.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_80092CDC`. Where a bone of the model is; `None` where the model has no such point.
    fn bone_position(&mut self, player: PlayerSlot, bone: i32) -> Option<Vec3>;
    /// `func_80092AD8`. The list of bone overrides of the player's model.
    ///
    /// # Panics
    ///
    /// For a model without a list.
    fn washer_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef;
    /// `func_800E0AF0`. Sets the list's weight.
    fn washer_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone.
    fn washer_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    );
    /// `_baeggfire_entrypoint_3`. Where a shot starts and where it goes, from the egg cursor
    /// through the view.
    fn shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `_baeggcursor_entrypoint_8`. Pulses the egg cursor.
    fn pulse_egg_cursor(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_2`. Starts a death with a knock away (speed, vertical velocity,
    /// gravity).
    fn start_death(&mut self, player: PlayerSlot, speed: f32, vertical_velocity: f32, gravity: f32);
    /// `_basudie_entrypoint_5`. A frame of a death.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `_baspin_entrypoint_2`. Starts the spin-out.
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    );
    /// `_baspin_entrypoint_1`. Ends the spin-out.
    fn end_spin_out(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_3`. The spin-out's step (2 when it is over).
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32;
}

/// Wave 5 (`actors::npc::skivvy`, R-outside; Q-4dT1-14): what the washer asks of a dirty factory
/// worker (the three entry points of `ch/factoryworkerdirty.c`). The worker is the marker that
/// sent interrupt 0x65; `None` when it sent none.
pub trait SkivvyWorld {
    /// `_chfactoryworkerdirty_entrypoint_1`. Sets the worker's wash phase (1 to 4).
    fn set_wash_phase(&mut self, worker: Option<MarkerId>, phase: i32);
    /// `_chfactoryworkerdirty_entrypoint_2`. Pulls the worker towards a point by an amount.
    fn pull_worker(&mut self, worker: Option<MarkerId>, origin: &Vec3, amount: f32);
    /// `_chfactoryworkerdirty_entrypoint_3`. Spins the worker.
    fn spin_worker(&mut self, worker: Option<MarkerId>, speed: f32);
}

/// The family's bounds (T5): the detonator's bundle, the washer's services, the dirty worker,
/// the laundry and the deferred queue.
pub trait WasherBounds:
    DetonatorBounds + WasherServices + SkivvyWorld + LaundryBounds + DeferredWorld
{
}

impl<W> WasherBounds for W where
    W: DetonatorBounds + WasherServices + SkivvyWorld + LaundryBounds + DeferredWorld
{
}

// ================================================================ the scratch

/// T2. The phase word (+0x15C).
pub(super) fn phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// +0x16C: the death's speed.
pub(super) const DEATH_SPEED_SLOT: usize = 0;

/// T3. The worker that asked to be washed (+0x160): the marker's index plus one, 0 is none.
pub(super) fn worker(scratch: &StateScratch) -> Option<MarkerId> {
    match scratch.words[1] {
        0 => None,
        word => Some(MarkerId((word - 1) as u8)),
    }
}

/// T3. Sets the worker (+0x160).
pub(super) fn set_worker(scratch: &mut StateScratch, worker: Option<MarkerId>) {
    scratch.words[1] = worker.map_or(0, |marker| u32::from(marker.0) + 1);
}

/// T3. The wash's sound source (+0x164; 0 is none).
pub(super) fn wash_source(scratch: &StateScratch) -> Option<SourceId> {
    match scratch.byte(8) {
        0 => None,
        source => Some(SourceId(source)),
    }
}

/// T3. Sets the wash's sound source.
pub(super) fn set_wash_source(scratch: &mut StateScratch, source: Option<SourceId>) {
    scratch.set_byte(8, source.map_or(0, |source| source.0));
}

/// T3. The walk's sound source (+0x165; 0 is none).
pub(super) fn walk_source(scratch: &StateScratch) -> Option<SourceId> {
    match scratch.byte(9) {
        0 => None,
        source => Some(SourceId(source)),
    }
}

/// T3. Sets the walk's sound source.
pub(super) fn set_walk_source(scratch: &mut StateScratch, source: Option<SourceId>) {
    scratch.set_byte(9, source.map_or(0, |source| source.0));
}

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
pub(super) fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    })
}

// ================================================================== the session

/// Leaves the family (`func_808000F0_bswasher`, K&R; every exit hook of the family): unless the
/// next state is of the class too, the egg option, the pitch's and roll's targets and rates, the
/// stick's zones, the collision size, the water surfaces, the hit spheres, the two floor flags
/// and the shadow are put back.
#[doc(alias = "func_808000F0_bswasher")]
pub fn leave_washer_session<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::WASHING_MACHINE)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.pop_zones();
    block.collision.reset_size();
    block.collision.skip_water_surfaces(false);
    block.hit_spheres.restore();
    block.flags.clear(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.clear(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    block.model.set_shadow_scale(1.0);
}

/// Enters the family (`func_808001A8_bswasher`, K&R; every enter hook of the family): unless the
/// previous state is of the class too, the block is reset and the pitch's and roll's rates, the
/// stick's zones, the collision size, the water surfaces, the hit spheres, the two floor flags,
/// the egg option and the shadow are set.
#[doc(alias = "func_808001A8_bswasher")]
pub fn enter_washer_session<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::WASHING_MACHINE)
    {
        return;
    }
    let block = world.player_mut(player);
    block.washer.reset_motion();
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.collision.set_size(100.0, 52.0);
    block.collision.skip_water_surfaces(true);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 70.0);
    block.hit_spheres.set_radius(1, 78.0);
    block.flags.set(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.set(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    block.model.set_shadow_scale(1.799_987_8);
}

/// The feet's spin for a horizontal speed: none at or below 1, else the speed scaled 30..900 to
/// 45..1350.
fn foot_speed_for(speed: f32) -> f32 {
    if speed > 1.0 {
        remap_clamped(speed, 30.0, 900.0, 45.0, 1350.0)
    } else {
        0.0
    }
}

/// The family's update (`func_80800300_bswasher`, K&R; every update hook of the family but the
/// wash's and the shot's and the bounce's): the legs lean with the yaw's difference, the feet
/// spin with the horizontal speed; then the block's frame.
#[doc(alias = "func_80800300_bswasher")]
pub fn update_washer_session<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let difference = signed_angle_difference(block.yaw.ideal(), block.yaw.get());
    block.washer.set_target_lean(difference);
    let speed = block.physics.horizontal_speed();
    block.washer.set_foot_speed(foot_speed_for(speed));
    update_washer_form(world, player);
}

// ============================================================== shared helpers

/// The yaw's update type 3 and its bounded speed (`func_808000BC_bswasher`).
#[doc(alias = "func_808000BC_bswasher")]
pub fn set_turning<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let yaw = &mut world.player_mut(player).yaw;
    yaw.set_update_mode(YawUpdateMode(3));
    yaw.set_bounded_speed(300.0, 6.0);
}

/// The stick's push on the target speed (`func_80800000_bswasher`): 0 in the dead zone, else
/// the zone's position over 30 to 900.
#[doc(alias = "func_80800000_bswasher")]
pub fn apply_stick_speed<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(lerp(position, 30.0, 900.0));
    }
}

/// The state the first person or the jump button asks for on the ground
/// (`func_80800064_bswasher`); the last asked wins.
#[doc(alias = "func_80800064_bswasher")]
pub fn ground_next_state<W: WasherBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut next = state;
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::WASHER_JUMP;
    }
    next
}

/// The dust of one step (`bswasher_entrypoint_0`; the step callback of 4c-5): a shared emitter
/// runs the dust's script at the player's position.
#[doc(alias = "bswasher_entrypoint_0")]
pub fn spawn_washer_step_dust<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(8);
    let position = world.player(player).position.get();
    world.run_particle_script(emitter, &position, 1.0, scripts::STEP_DUST);
}

// ===================================================================== animation

/// What a state sets on the animation controller, in the original's order: the subrange, the
/// duration (before the start), the start, the duration (after the start), the playback.
pub(super) struct ControllerSetup {
    pub animation: i32,
    pub smooth: bool,
    pub subrange: Option<(f32, f32)>,
    pub duration_first: Option<f32>,
    pub start: Option<f32>,
    pub duration_last: Option<f32>,
    pub playback: PlaybackType,
}

/// Starts the animation controller (`anctrl_reset`, `_setIndex`, `_start`, …).
pub(super) fn start_controller<W: WasherBounds>(
    world: &mut W,
    player: PlayerSlot,
    setup: ControllerSetup,
) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    if !setup.smooth {
        controller.set_smooth_transition(false);
    }
    controller.set_animation_index(setup.animation as i16);
    if let Some((start, end)) = setup.subrange {
        controller.set_subrange(start, end);
    }
    if let Some(duration) = setup.duration_first {
        controller.set_duration(duration);
    }
    if let Some(start) = setup.start {
        controller.set_start(start);
    }
    if let Some(duration) = setup.duration_last {
        controller.set_duration(duration);
    }
    controller.set_playback_type(setup.playback);
    controller.start();
}

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
pub(super) fn play_once_smooth<W: WasherBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
}

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
pub(super) fn play_loop_smooth<W: WasherBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Whether the player's animation has stopped (`anctrl_isStopped` on `baanim_getAnimCtrlPtr`).
pub(super) fn animation_stopped<W: WasherBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).animation.controller().is_stopped()
}

/// The ideal pitch and roll to 0 (`func_8009BF5C(player, 0)`, `baroll_setIdeal(player, 0)`).
pub(super) fn level_out<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

// ================================================================== interrupts

/// The interrupt of nine states (`func_80800EC8_bswasher`): a dirty worker (0x65) keeps its
/// marker and sends the player to the wash; then, as written (no `return`), the family's answer
/// of most states.
#[doc(alias = "func_80800EC8_bswasher")]
pub fn washer_interrupt<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::WASH_WORKER {
        let marker = world.player(player).interrupt.marker();
        set_worker(&mut world.player_mut(player).scratch, marker);
        world.set_state(player, PlayerStateId::WASHER_WASH_WORKER);
    }
    DetonatorStates::answer_interrupt(world, player);
}

#[cfg(test)]
mod tests {
    use super::{StateScratch, foot_speed_for, set_worker, worker};
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::player::PlayerStateId;

    #[test]
    fn the_feet_spin_only_above_a_speed_of_one() {
        assert_eq!(foot_speed_for(1.0), 0.0);
        assert_eq!(foot_speed_for(0.0), 0.0);
        assert!(foot_speed_for(1.5) > 0.0);
        assert_eq!(foot_speed_for(900.0), 1350.0);
    }

    #[test]
    fn the_worker_is_the_markers_index_plus_one() {
        let mut scratch = StateScratch::default();
        set_worker(&mut scratch, Some(MarkerId(4)));
        assert_eq!(scratch.words[1], 5);
        assert_eq!(worker(&scratch), Some(MarkerId(4)));
        set_worker(&mut scratch, None);
        assert_eq!(scratch.words[1], 0);
        assert_eq!(worker(&scratch), None);
    }

    #[test]
    fn the_states_have_the_ids_of_the_build() {
        let ids = [
            (PlayerStateId::WASHER_IDLE, 0x32),
            (PlayerStateId::WASHER_WALK, 0x33),
            (PlayerStateId::WASHER_JUMP, 0x35),
            (PlayerStateId::WASHER_FALL, 0x36),
            (PlayerStateId::WASHER_WASH_WORKER, 0x37),
            (PlayerStateId::WASHER_SHOOT, 0x38),
            (PlayerStateId::WASHER_SPIN_OUT, 0x3E),
            (PlayerStateId::WASHER_DIE, 0x43),
            (PlayerStateId::WASHER_DRONE, 0x5D),
            (PlayerStateId::WASHER_BOUNCE, 0x8E),
            (PlayerStateId::WASHER_REST, 0x92),
        ];
        for (state, id) in ids {
            assert_eq!(state.0, id);
        }
    }
}
