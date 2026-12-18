//! `actors::player::states::wading_boots` (TU `bs/blongleg.c`, overlay `bsblongleg`): Banjo and
//! Kazooie in the wading boots (plan `4d/s3/wading_boots.md`). Eight states: the put-on (0x25), the
//! idle (0x26), the walk (0x27), the jump (0x28), the take-off (0x29), the slide (0x55), the rest
//! (0x62) and the drone (0x9B).
//!
//! The states share the boots' session (state class 8, [`StateClass::WADING_BOOTS`]): when the state
//! before (after) is not of the class, [`enter_session`] ([`leave_session`]) sets (puts back) the
//! collision's height, the stick's zones, the poses, the pitch's and the roll's rates, flag 3, the
//! model's facing and the alarm. State timer 2 runs the shoes out: the alarm beeps as it runs down
//! ([`tick_alarm`]), the take-off follows when it is done, the plunge when the player reaches
//! water. The put-on and the take-off hold a sound source in a scratch byte from their enter to
//! their exit.
//!
//! Four functions are the same code in Kazooie's boots (`bs/kaz/stilt.c`, a later unit): the water
//! test, the footstep, the walk speed and the alarm's tick ([`in_water`], [`play_footstep`],
//! [`set_walk_speed`], [`tick_alarm`]) and the rest's update ([`rest_update`]); they carry both
//! aliases. The frames of the idle, the walk, the jump, the slide and the drone differ between the
//! two translation units only in the states they go on to, the jump's animation and the slide's
//! test; they are helpers that take a [`WadingBootsProfile`] ([`idle_step`], [`walk_step`],
//! [`begin_jump`], [`jump_step`], [`begin_slide`], [`slide_step`], [`drone_step`]). Banjo's profile
//! is [`BANJO`]; Kazooie's belongs to the later unit.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's four hooks are the eight getters `*_hook`.
//! - The calls into other units' functions are the methods of [`WadingBootsServices`], one per
//!   original callee that [`KazooieServices`] does not have (the oracle stubs each at its
//!   address). The player's own blocks (the stick, the timers, the flags, the pitch, the roll, the
//!   yaw, the physics, the animation, the scratch and the state) are used directly.
//! - The K&R definitions (`func_8080013C`, `func_80800204`, `func_808000C8`, `func_80800994`) and
//!   the calls without an argument (`func_80800204_bsblongleg()` in the exits, `func_808000C8` in
//!   the updates, `baanim_getAnimCtrlPtr()`, `baphysics_reset_gravity()`, `_bsrest_entrypoint_14()`,
//!   `_bsdrone_entrypoint_2()`) find the player in the argument register: the port passes it
//!   (category D of the plan).
//! - The session's two zone limits and the walk's speed range are float bit patterns the original
//!   passes as integer words; the port passes the floats.
//! - The scratch word at +0x15C is the phase of the put-on, the take-off ([`WadingBootsTwoStepPhase`])
//!   and the jump ([`WadingBootsJumpPhase`]); the byte at +0x160 is the sound source
//!   ([`boots_sound`]); the floats at +0x16C and +0x170 are the jump's landing time and height.
//!   A phase outside its closed set does nothing, as the original's `switch` without a default.
//! - The slide's yaw from a floor normal without a direction is 0, as the original's callee stores
//!   it.
//! - The interrupt entries of the state tables are the carrying answer (`func_8009AB78`, the
//!   put-on, the idle, the walk, the take-off and the slide), the default answer
//!   (`func_80099B94`, the jump and the rest) and the drone's own (`_bsdrone_entrypoint_3`).

use super::kazooie::{KazooieBounds, KazooieServices, hook_of};
use super::swim_underwater::ids::DIVE_PLUNGE;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::{DroneRequest, StateScratch};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayerStateTimerId, PlayersState, StateClass, StateHook, StateScript, StateTraits, StepTimerId,
    TurnMode, YawUpdateMode,
};
use bt_audio::sfx::{ReleasePolicy, SourceId};
use bt_core::math::angle::yaw_of_xz_vector;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::{Direction, PlaybackType};

/// The states the module sets, hands over to or names (the numbers are the original's; 4c-3
/// declares only the put-on).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x26: the idle.
    pub const WADING_BOOTS_IDLE: PlayerStateId = PlayerStateId(0x26);
    /// 0x27: the walk.
    pub const WADING_BOOTS_WALK: PlayerStateId = PlayerStateId(0x27);
    /// 0x28: the jump.
    pub const WADING_BOOTS_JUMP: PlayerStateId = PlayerStateId(0x28);
    /// 0x29: the take-off.
    pub const WADING_BOOTS_TAKE_OFF: PlayerStateId = PlayerStateId(0x29);
    /// 0x55: the slide.
    pub const WADING_BOOTS_SLIDE: PlayerStateId = PlayerStateId(0x55);
    /// 0x62: the rest.
    pub const WADING_BOOTS_REST: PlayerStateId = PlayerStateId(0x62);
    /// 0x9B: the drone.
    pub const WADING_BOOTS_DRONE: PlayerStateId = PlayerStateId(0x9B);
    /// 1: the state the pair goes on in when the boots are off.
    pub const PAIR_WALK: PlayerStateId = PlayerStateId(0x01);
}

use ids::{
    PAIR_WALK, WADING_BOOTS_IDLE, WADING_BOOTS_JUMP, WADING_BOOTS_SLIDE, WADING_BOOTS_TAKE_OFF,
    WADING_BOOTS_WALK,
};

/// State timer 2: the boots' time.
const BOOTS_TIMER: PlayerStateTimerId = PlayerStateTimerId::WADING_BOOTS;
/// Step timer 0 of the slide (the jump's lock) and 4 (counted up at the session's exit).
const SLIDE_TIMER: StepTimerId = StepTimerId(0);
const EXIT_TIMER: StepTimerId = StepTimerId(4);
/// Flag 0xE: the player touches the boots' pad.
const TOUCHING_BOOTS: PlayerFlagId = PlayerFlagId::TOUCHING_WADING_BOOTS;
/// Flag 3: set during the session.
const SESSION_FLAG: PlayerFlagId = PlayerFlagId::DAMAGE_FLOOR_SAFE;
/// The sound source's scratch byte (+0x160).
const SOUND_BYTE: usize = 4;
/// The jump's landing time and height (+0x16C, +0x170).
const LANDING_TIME: usize = 0;
const LANDING_HEIGHT: usize = 1;

/// The animations (the numbers are the original's asset indices).
const PUT_ON_ANIMATION: i16 = 0x40;
const LEAD_IN_ANIMATION: i16 = 0x16;
const IDLE_ANIMATION: i32 = 0x41;
const WALK_ANIMATION: i16 = 0x42;
const TAKE_OFF_ANIMATION: i16 = 0x40;
const TAKE_OFF_END_ANIMATION: i16 = 7;

/// The boots' sound (`0x41D`) the sources play.
const BOOTS_SOUND: i32 = 0x41D;

/// What the unit's translation unit asks of other owners' code besides what [`KazooieServices`]
/// has, one method per original callee (the oracle stubs each at its address; plan
/// `s3/wading_boots` §9). A new narrow trait (note 12): the concrete world forwards each method to
/// its owner's function.
pub trait WadingBootsServices {
    /// `_baalarm_new`. Gives the player an alarm source.
    fn new_alarm(&mut self, player: PlayerSlot);
    /// `_baalarm_free`. Gives the alarm's source back.
    fn free_alarm(&mut self, player: PlayerSlot);
    /// `_baalarm_entrypoint_3`. The beeps of a countdown between two times.
    fn alarm_beep(&mut self, player: PlayerSlot, previous: f32, now: f32);
    /// `func_800A3394`. The time the boots last (the handover's).
    fn boots_time(&mut self, player: PlayerSlot) -> f32;
    /// `func_800C77DC`. Sets the music's zone state.
    fn set_music_zone(&mut self, zone: i32);
    /// `func_800C2E04`. Allocates a sound source.
    fn allocate_source(&mut self) -> SourceId;
    /// `func_800C301C`. Sets the sound a source plays.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C330C`. Sets the release policy of a source.
    fn set_source_policy(&mut self, source: SourceId, policy: ReleasePolicy);
    /// `func_800C3730`. Sets a source's pitch sweep: from, to, rate.
    fn set_source_pitch_sweep(&mut self, source: SourceId, from: f32, to: f32, rate: f32);
    /// `func_800C3BDC`. Plays a source.
    fn play_source(&mut self, source: SourceId);
    /// `func_800C2FDC`. Finishes a source.
    fn finish_source(&mut self, source: SourceId);
    /// `func_8009E53C`. Sets the height of a sphere of the player's collision.
    fn set_collision_height(&mut self, player: PlayerSlot, sphere: usize, height: f32);
    /// `func_800A0CF4`. Sets the face's expression.
    fn set_expression(&mut self, player: PlayerSlot, expression: i32);
    /// `func_800A0CE8`. Sets the legs' pose.
    fn set_leg_pose(&mut self, player: PlayerSlot, pose: i32);
    /// `func_800A0DD0`. Sets the long legs.
    fn set_long_legs(&mut self, player: PlayerSlot, value: i32);
    /// `func_800931AC`. Sets the model's facing.
    fn set_model_facing(&mut self, player: PlayerSlot, facing: i32);
    /// `func_8009D3A8`. The pitch and roll aligned to the floor in full.
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool);
    /// `func_8009D874`. The squawk.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `func_8009D658`. The slide's loop sound.
    fn play_slide_loop(&mut self, player: PlayerSlot);
    /// `func_8008E148`. Whether a slip is asked for (`Player::slip_requested`).
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_800963C0`. The floor's normal.
    fn floor_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009C150`. The player's height (the position's y).
    fn player_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_80096364`. The height of the floor under the player.
    fn floor_height(&mut self, player: PlayerSlot) -> f32;
}

/// The bound of the module: the family's bound and the unit's services.
pub trait WadingBootsBounds: KazooieBounds + WadingBootsServices {}

impl<W> WadingBootsBounds for W where W: KazooieBounds + WadingBootsServices {}

/// T2. The phase of the put-on and the take-off, word 0 of the scratch (+0x15C): the lead-in or
/// first animation, the main or second one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WadingBootsTwoStepPhase {
    /// The first animation.
    First = 0,
    /// The second animation.
    Second = 1,
}

impl WadingBootsTwoStepPhase {
    /// The phase of a scratch word; `None` for a word outside the two.
    #[must_use]
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::First),
            1 => Some(Self::Second),
            _ => None,
        }
    }
}

/// T3. The phase of the jump, word 0 of the scratch (+0x15C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WadingBootsJumpPhase {
    /// Rising.
    Rising = 0,
    /// Falling.
    Falling = 1,
    /// Landing: the animation follows the height.
    Landing = 2,
    /// Recovering after the landing.
    Recovering = 3,
}

impl WadingBootsJumpPhase {
    /// The phase of a scratch word; `None` for a word outside the four.
    #[must_use]
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Rising),
            1 => Some(Self::Falling),
            2 => Some(Self::Landing),
            3 => Some(Self::Recovering),
            _ => None,
        }
    }
}

/// T5. The test the slide goes on by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WadingBootsSlideTest {
    /// The slip is asked for (`func_8008E148`): Banjo's.
    Slipping,
    /// The player slides on a steep floor (`func_8008DF18`): Kazooie's.
    SlidingOnSteep,
}

/// T6. What differs between Banjo's boots and Kazooie's in the shared frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WadingBootsProfile {
    /// The idle state.
    pub idle: PlayerStateId,
    /// The walk state.
    pub walk: PlayerStateId,
    /// The jump state.
    pub jump: PlayerStateId,
    /// The take-off state.
    pub take_off: PlayerStateId,
    /// The slide state.
    pub slide: PlayerStateId,
    /// The state the water ends the boots in.
    pub in_water: PlayerStateId,
    /// The animation of the jump and of the slide.
    pub jump_animation: i16,
    /// The test the slide goes on by.
    pub slide_test: WadingBootsSlideTest,
}

/// Banjo's profile (the numbers are the original's).
pub const BANJO: WadingBootsProfile = WadingBootsProfile {
    idle: WADING_BOOTS_IDLE,
    walk: WADING_BOOTS_WALK,
    jump: WADING_BOOTS_JUMP,
    take_off: WADING_BOOTS_TAKE_OFF,
    slide: WADING_BOOTS_SLIDE,
    in_water: DIVE_PLUNGE,
    jump_animation: 0x3D,
    slide_test: WadingBootsSlideTest::Slipping,
};

/// T7. The pitch sweep of the boots' sound: from, to, rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WadingBootsSound {
    /// The pitch it starts at.
    pub from: f32,
    /// The pitch it ends at.
    pub to: f32,
    /// The rate it moves at.
    pub rate: f32,
}

/// The put-on's sweep.
pub const PUT_ON: WadingBootsSound = WadingBootsSound {
    from: 0.8,
    to: 1.9,
    rate: 1.2,
};

/// The take-off's sweep.
pub const TAKE_OFF: WadingBootsSound = WadingBootsSound {
    from: 1.4,
    to: 0.4,
    rate: -1.2,
};

/// T1. The sound source the put-on and the take-off hold (the scratch byte at +0x160).
#[must_use]
pub fn boots_sound(scratch: &StateScratch) -> SourceId {
    SourceId(scratch.byte(SOUND_BYTE))
}

/// Stores the sound source.
pub fn set_boots_sound(scratch: &mut StateScratch, source: SourceId) {
    scratch.set_byte(SOUND_BYTE, source.0);
}

/// The player's own sound source, read from the scratch.
fn source_of<W: PlayersState>(world: &W, player: PlayerSlot) -> SourceId {
    boots_sound(&world.player(player).scratch)
}

/// The water test (`func_80800000_bsblongleg`, `func_80800000_bskazstilt`).
#[doc(alias = "func_80800000_bsblongleg")]
#[doc(alias = "func_80800000_bskazstilt")]
pub fn in_water<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) -> bool {
    KazooieServices::in_water(world, player)
}

/// A footstep's sound, higher or lower (`func_80800020_bsblongleg`, `func_80800020_bskazstilt`).
#[doc(alias = "func_80800020_bsblongleg")]
#[doc(alias = "func_80800020_bskazstilt")]
pub fn play_footstep<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot, high: bool) {
    let pitch = if high { 0.88 } else { 0.96 };
    KazooieServices::play_voice(world, player, 0x4433, pitch);
}

/// The target speed from the stick: 0 in the centre zone, else the zone's position between 80 and
/// 500 (`func_80800064_bsblongleg`, `func_80800064_bskazstilt`).
#[doc(alias = "func_80800064_bsblongleg")]
#[doc(alias = "func_80800064_bskazstilt")]
pub fn set_walk_speed<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(lerp(position, 80.0, 500.0));
    }
}

/// The frame's upkeep of the shoes' timer: the alarm's beeps as it runs down, the end sound at
/// 0.01 (`func_808000C8_bsblongleg`, `func_808000C8_bskazstilt`).
#[doc(alias = "func_808000C8_bsblongleg")]
#[doc(alias = "func_808000C8_bskazstilt")]
pub fn tick_alarm<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let timers = &world.player(player).state_timers;
    let (previous, now) = (timers.previous(BOOTS_TIMER), timers.get(BOOTS_TIMER));
    world.alarm_beep(player, previous, now);
    if world.player(player).state_timers.is_at(BOOTS_TIMER, 0.01) {
        KazooieServices::play_voice(world, player, 0x3EB, 1.0);
    }
}

/// Allocates the boots' sound source into the scratch and configures it (the first lines of the
/// put-on's and the take-off's enters).
pub fn open_boots_sound<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: &WadingBootsSound,
) {
    let source = world.allocate_source();
    set_boots_sound(&mut world.player_mut(player).scratch, source);
    let source = source_of(world, player);
    world.set_source_sound(source, BOOTS_SOUND);
    world.set_source_policy(source, ReleasePolicy::HELD);
    world.set_source_pitch_sweep(source, sound.from, sound.to, sound.rate);
}

/// The session's enter (`func_8080013C_bsblongleg`): unless the state before was of the class, the
/// collision's height, the stick's zones, the poses, the rates, flag 3, the model's facing and the
/// alarm are set.
#[doc(alias = "func_8080013C_bsblongleg")]
pub fn enter_session<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_is(table, StateClass::WADING_BOOTS)
    {
        return;
    }
    world.set_collision_height(player, 1, -50.0);
    let block = world.player_mut(player);
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    world.set_expression(player, 1);
    world.set_leg_pose(player, 1);
    world.set_long_legs(player, 1);
    let block = world.player_mut(player);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.flags.set(SESSION_FLAG);
    world.set_model_facing(player, 2);
    world.new_alarm(player);
}

/// The session's exit (`func_80800204_bsblongleg`): unless the state after is of the class, the
/// alarm is freed, the height and the stick's zones, the poses, the facing, the ideal angles, timer
/// 2 and flag 3 are put back, the music's zone too; step timer 4 counts up and the alarm ticks.
#[doc(alias = "func_80800204_bsblongleg")]
pub fn leave_session<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_is(table, StateClass::WADING_BOOTS)
    {
        return;
    }
    world.free_alarm(player);
    world.set_collision_height(player, 1, 0.0);
    world.player_mut(player).stick.reset_zones();
    world.set_expression(player, 0);
    world.set_leg_pose(player, 0);
    world.set_long_legs(player, 0);
    world.set_model_facing(player, 1);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.state_timers.clear(BOOTS_TIMER);
    world.set_music_zone(1);
    let block = world.player_mut(player);
    block.flags.clear(SESSION_FLAG);
    block.step_timers.count_up(EXIT_TIMER, 0.5);
    tick_alarm(world, player);
}

/// The put-on's main animation (`func_808002D8_bsblongleg`): time 2 starts, the music's zone 2, the
/// source plays; the phase is the second.
#[doc(alias = "func_808002D8_bsblongleg")]
pub fn begin_put_on<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(PUT_ON_ANIMATION);
    controller.set_duration(1.0);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    let time = world.boots_time(player);
    world.player_mut(player).state_timers.set(BOOTS_TIMER, time);
    world.set_music_zone(2);
    let source = source_of(world, player);
    world.play_source(source);
    world.player_mut(player).scratch.words[0] = WadingBootsTwoStepPhase::Second as u32;
}

/// The put-on's lead-in (`func_80800378_bsblongleg`): the phase is the first.
#[doc(alias = "func_80800378_bsblongleg")]
pub fn begin_put_on_lead_in<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(LEAD_IN_ANIMATION);
    controller.set_duration(0.5);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    block.scratch.words[0] = WadingBootsTwoStepPhase::First as u32;
}

/// The take-off's first animation (`func_80800994_bsblongleg`): played backwards; the phase is the
/// first.
#[doc(alias = "func_80800994_bsblongleg")]
pub fn begin_take_off<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_direction(Direction::Backward);
    controller.set_animation_index(TAKE_OFF_ANIMATION);
    controller.set_duration(0.4);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    block.scratch.words[0] = WadingBootsTwoStepPhase::First as u32;
}

/// The take-off's second animation (`func_80800A18_bsblongleg`): the phase is the second.
#[doc(alias = "func_80800A18_bsblongleg")]
pub fn begin_take_off_end<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(TAKE_OFF_END_ANIMATION);
    controller.set_duration(0.3);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    block.scratch.words[0] = WadingBootsTwoStepPhase::Second as u32;
}

/// The put-on's enter (`bsblongleg_entrypoint_0`): the source, flag 0xE cleared, the animation (the
/// main one when coming from the talon trot, else the lead-in), the modes, no speed, the session,
/// the squawk.
#[doc(alias = "bsblongleg_entrypoint_0")]
#[doc(alias = "_bsblongleg_entrypoint_0")]
pub fn put_on_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    open_boots_sound(world, player, &PUT_ON);
    world.player_mut(player).flags.clear(TOUCHING_BOOTS);
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_has(table, StateTraits::TALON_TROT)
    {
        begin_put_on(world, player);
    } else {
        begin_put_on_lead_in(world, player);
    }
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    enter_session(world, player);
    world.play_squawk(player);
}

/// The put-on's update (`bsblongleg_entrypoint_1`): the alarm, the floor alignment; the main
/// animation after the lead-in; the idle after the main one.
#[doc(alias = "bsblongleg_entrypoint_1")]
#[doc(alias = "_bsblongleg_entrypoint_1")]
pub fn put_on_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
    let block = world.player(player);
    let stopped = block.animation.controller().is_stopped();
    match WadingBootsTwoStepPhase::of(block.scratch.words[0]) {
        Some(WadingBootsTwoStepPhase::First) => {
            if stopped {
                begin_put_on(world, player);
            }
        }
        Some(WadingBootsTwoStepPhase::Second) if stopped => next = WADING_BOOTS_IDLE,
        _ => {}
    }
    KazooieServices::set_state(world, player, next);
}

/// The put-on's exit (`bsblongleg_entrypoint_2`): the session's exit, then the source is finished.
#[doc(alias = "bsblongleg_entrypoint_2")]
#[doc(alias = "_bsblongleg_entrypoint_2")]
pub fn put_on_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    leave_session(world, player);
    let source = source_of(world, player);
    world.finish_source(source);
}

/// The idle's enter (`bsblongleg_entrypoint_4`): the animation loops, the modes, no speed, the
/// model's facing, the session.
#[doc(alias = "bsblongleg_entrypoint_4")]
#[doc(alias = "_bsblongleg_entrypoint_4")]
pub fn idle_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, 1.0);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.set_model_facing(player, 2);
    enter_session(world, player);
}

/// The idle's frame (`bsblongleg_entrypoint_5`): the alarm and the alignment; first person asks
/// the drone's look; B clears timer 2; the stick out of the centre goes to the walk, a steep floor
/// to the slide, A while stable to the jump, the timer's end to the take-off, water to the
/// profile's water state (the last that holds wins).
pub fn idle_step<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
    if KazooieServices::wants(
        world,
        player,
        crate::actors::player::input::Intent::EnterFirstPerson,
    ) {
        next = StateAnswers::drone_state(world, player, DroneRequest::Look);
    }
    if KazooieServices::button_pressed(world, player, ControllerButton::B) {
        world.player_mut(player).state_timers.clear(BOOTS_TIMER);
    }
    if world.player(player).stick.zone() > StickZone::Dead {
        next = profile.walk;
    }
    if KazooieServices::sliding_on_steep(world, player) {
        next = profile.slide;
    }
    if KazooieServices::button_pressed(world, player, ControllerButton::A)
        && KazooieServices::is_stable(world, player)
    {
        next = profile.jump;
    }
    if world.player(player).state_timers.is_done(BOOTS_TIMER) {
        next = profile.take_off;
    }
    if in_water(world, player) {
        next = profile.in_water;
    }
    KazooieServices::set_state(world, player, next);
}

/// The idle's update.
#[doc(alias = "bsblongleg_entrypoint_5")]
pub fn idle_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    idle_step(world, player, &BANJO);
}

/// The exit of the idle, the walk and the slide (`bsblongleg_entrypoint_6`, `_10`, `_22`): the
/// session's exit.
#[doc(alias = "bsblongleg_entrypoint_6")]
#[doc(alias = "_bsblongleg_entrypoint_6")]
#[doc(alias = "bsblongleg_entrypoint_10")]
#[doc(alias = "_bsblongleg_entrypoint_10")]
#[doc(alias = "bsblongleg_entrypoint_22")]
#[doc(alias = "_bsblongleg_entrypoint_22")]
pub fn boots_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    leave_session(world, player);
}

/// The walk's enter (`bsblongleg_entrypoint_8`): the animation loops from its start, the modes,
/// the speed range of the animation.
#[doc(alias = "bsblongleg_entrypoint_8")]
#[doc(alias = "_bsblongleg_entrypoint_8")]
pub fn walk_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(WALK_ANIMATION);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_speed_range(80.0, 500.0, 1.0, 0.8);
}

/// The walk's frame (`bsblongleg_entrypoint_9`): as the idle's with the footsteps' dust and
/// sounds, the walk speed, B only at no target speed, the idle in the centre zone when slow.
pub fn walk_step<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
    KazooieServices::step_at_frame(world, player, 0.47, 4);
    KazooieServices::step_at_frame(world, player, 0.97, 3);
    let passed = |world: &W, point: f32| {
        world
            .player(player)
            .animation
            .controller()
            .has_passed(point)
    };
    if passed(world, 0.7781) {
        play_footstep(world, player, false);
    }
    if passed(world, 0.2781) {
        play_footstep(world, player, true);
    }
    set_walk_speed(world, player);
    if KazooieServices::button_pressed(world, player, ControllerButton::B)
        && world.player(player).physics.target_speed() == 0.0
    {
        world.player_mut(player).state_timers.clear(BOOTS_TIMER);
    }
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = profile.idle;
    }
    if KazooieServices::sliding_on_steep(world, player) {
        next = profile.slide;
    }
    if KazooieServices::button_pressed(world, player, ControllerButton::A)
        && KazooieServices::is_stable(world, player)
    {
        next = profile.jump;
    }
    if world.player(player).state_timers.is_done(BOOTS_TIMER) {
        next = profile.take_off;
    }
    if in_water(world, player) {
        next = profile.in_water;
    }
    KazooieServices::set_state(world, player, next);
}

/// The walk's update.
#[doc(alias = "bsblongleg_entrypoint_9")]
pub fn walk_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    walk_step(world, player, &BANJO);
}

/// The take-off's enter (`bsblongleg_entrypoint_12`): the first animation, the update and the turn
/// mode, no speed, the source.
#[doc(alias = "bsblongleg_entrypoint_12")]
#[doc(alias = "_bsblongleg_entrypoint_12")]
pub fn take_off_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    begin_take_off(world, player);
    let block = world.player_mut(player);
    block.animation.set_update_mode(PlayerAnimUpdateMode(1));
    block.turn_control.set_mode(TurnMode(2));
    block.physics.set_target_speed(0.0);
    open_boots_sound(world, player, &TAKE_OFF);
}

/// The take-off's update (`bsblongleg_entrypoint_13`): the alignment; the first animation plays
/// the source at its point and goes on to the second, the second ends in the pair's walk; water
/// takes the plunge.
#[doc(alias = "bsblongleg_entrypoint_13")]
#[doc(alias = "_bsblongleg_entrypoint_13")]
pub fn take_off_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, true);
    let block = world.player(player);
    let stopped = block.animation.controller().is_stopped();
    match WadingBootsTwoStepPhase::of(block.scratch.words[0]) {
        Some(WadingBootsTwoStepPhase::First) => {
            if block.animation.controller().has_passed(0.68) {
                let source = source_of(world, player);
                world.play_source(source);
            }
            if world.player(player).animation.controller().is_stopped() {
                begin_take_off_end(world, player);
            }
        }
        Some(WadingBootsTwoStepPhase::Second) if stopped => next = PAIR_WALK,
        _ => {}
    }
    if in_water(world, player) {
        next = DIVE_PLUNGE;
    }
    KazooieServices::set_state(world, player, next);
}

/// The take-off's exit (`bsblongleg_entrypoint_14`): the source is finished, then the session's
/// exit.
#[doc(alias = "bsblongleg_entrypoint_14")]
#[doc(alias = "_bsblongleg_entrypoint_14")]
pub fn take_off_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let source = source_of(world, player);
    world.finish_source(source);
    leave_session(world, player);
}

/// The jump's start (`bsblongleg_entrypoint_16`): the landing time starts at 0.14, the animation
/// plays up to 0.42, the modes, the yaw from the stick when it is out of the centre, the speeds
/// and the gravity, the voice; the phase is rising.
pub fn begin_jump<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    block.scratch.floats[LANDING_TIME] = 0.14;
    let start = block.scratch.floats[LANDING_TIME];
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(profile.jump_animation);
    controller.set_transition_duration(0.134);
    controller.set_duration(1.0);
    controller.set_start(start);
    controller.set_subrange(0.0, 0.42);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = KazooieServices::stick_angle_in_view(world, player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    set_walk_speed(world, player);
    let block = world.player_mut(player);
    let (ideal, speed) = (block.yaw.ideal(), block.physics.target_speed());
    block.physics.set_horizontal_velocity(ideal, speed);
    block.physics.set_vertical_velocity(400.0);
    block.physics.set_gravity(-800.0);
    KazooieServices::play_voice(world, player, 0x4432, 0.9);
    world.player_mut(player).scratch.words[0] = WadingBootsJumpPhase::Rising as u32;
}

/// The jump's enter.
#[doc(alias = "bsblongleg_entrypoint_16")]
pub fn jump_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    begin_jump(world, player, &BANJO);
}

/// The height of the player above the floor.
fn height_above_floor<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    let height = world.player_height(player);
    height - world.floor_height(player)
}

/// The jump's frame (`bsblongleg_entrypoint_17`): the alarm and the walk speed; A released while
/// rising resets the gravity; then the phase's step (rising: the animation shortens near the top
/// and goes on at its end; falling: the landing's time and height are recorded below a height;
/// landing: the animation follows the height, at a stable floor the footsteps and the recovery;
/// recovering: the idle, A (jump again), the timer's end (take-off)); water last.
pub fn jump_step<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    set_walk_speed(world, player);
    let velocity = world.player(player).physics.velocity();
    if KazooieServices::button_released(world, player, ControllerButton::A) && velocity.y > 0.0 {
        KazooieServices::reset_gravity(world, player);
    }
    let above = height_above_floor(world, player);
    let phase = WadingBootsJumpPhase::of(world.player(player).scratch.words[0]);
    match phase {
        Some(WadingBootsJumpPhase::Rising) => jump_rising(world, player, velocity.y, above),
        Some(WadingBootsJumpPhase::Falling) => jump_falling(world, player, above),
        Some(WadingBootsJumpPhase::Landing) => jump_landing(world, player, above),
        Some(WadingBootsJumpPhase::Recovering) => {
            KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
            if world.player(player).animation.controller().is_stopped() {
                next = profile.idle;
            }
            if KazooieServices::button_pressed(world, player, ControllerButton::A) {
                next = profile.jump;
            }
            if world.player(player).state_timers.is_done(BOOTS_TIMER) {
                next = profile.take_off;
            }
        }
        _ => {}
    }
    if in_water(world, player) {
        next = profile.in_water;
    }
    KazooieServices::set_state(world, player, next);
}

/// The jump's rising phase.
fn jump_rising<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    vertical_speed: f32,
    above: f32,
) {
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    if vertical_speed < 100.0 || above < 10.0 {
        controller.set_duration(0.4);
    }
    if controller.is_stopped() {
        controller.set_subrange(0.0, 0.5282);
        controller.set_duration(4.5);
        controller.set_playback_type(PlaybackType::Once);
        block.scratch.words[0] = WadingBootsJumpPhase::Falling as u32;
    }
}

/// The jump's falling phase.
fn jump_falling<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot, above: f32) {
    let block = world.player_mut(player);
    let time = block.animation.controller().animation_timer();
    if time > 0.4 && above < 70.0 {
        block.scratch.floats[LANDING_TIME] = time;
        block.scratch.floats[LANDING_HEIGHT] = above;
        block
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Stopped);
        block.scratch.words[0] = WadingBootsJumpPhase::Landing as u32;
    }
}

/// The jump's landing phase.
fn jump_landing<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot, above: f32) {
    let block = world.player_mut(player);
    let (time, height) = (
        block.scratch.floats[LANDING_TIME],
        block.scratch.floats[LANDING_HEIGHT],
    );
    block
        .animation
        .controller_mut()
        .set_animation_timer(remap_clamped(above, height, 1.0, time, 0.6703));
    KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
    if KazooieServices::is_stable(world, player) {
        KazooieServices::refresh_footsteps(world, player);
        let block = world.player_mut(player);
        let controller = block.animation.controller_mut();
        controller.set_subrange(0.0, 1.0);
        controller.set_duration(1.3);
        controller.set_playback_type(PlaybackType::Once);
        block.scratch.words[0] = WadingBootsJumpPhase::Recovering as u32;
    }
}

/// The jump's update.
#[doc(alias = "bsblongleg_entrypoint_17")]
pub fn jump_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    jump_step(world, player, &BANJO);
}

/// The jump's exit (`bsblongleg_entrypoint_18`): the gravity back, the session's exit.
#[doc(alias = "bsblongleg_entrypoint_18")]
#[doc(alias = "_bsblongleg_entrypoint_18")]
pub fn jump_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::reset_gravity(world, player);
    leave_session(world, player);
}

/// The slide's start without the session (`bsblongleg_entrypoint_20`): the animation stopped at
/// its start, the modes, the yaw's ideal as the heading and the target speed as the speed, the
/// poses, the rates, no target speed, the slide's loop sound, step timer 0 at 1.
pub fn begin_slide<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(profile.jump_animation);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.set_start(0.0865);
    controller.start();
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    let ideal = block.yaw.ideal();
    block.physics.set_target_yaw(ideal);
    let (ideal, speed) = (block.yaw.ideal(), block.physics.target_speed());
    block.physics.set_horizontal_velocity(ideal, speed);
    world.set_expression(player, 1);
    world.set_leg_pose(player, 1);
    let block = world.player_mut(player);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.physics.set_target_speed(0.0);
    world.play_slide_loop(player);
    world.player_mut(player).step_timers.set(SLIDE_TIMER, 1.0);
}

/// The slide's enter: the slide's start, then the session's enter.
#[doc(alias = "bsblongleg_entrypoint_20")]
pub fn slide_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    begin_slide(world, player, &BANJO);
    enter_session(world, player);
}

/// The slide's frame (`bsblongleg_entrypoint_21`): the alarm, the loop sound, step timer 0 down;
/// while the profile's test holds the heading follows the floor's normal, the alignment, the speed
/// from the pitch, the dust; else the idle; timer 0 at zero with A the jump; water last.
pub fn slide_step<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    world.play_slide_loop(player);
    let delta = KazooieServices::frame_delta(world);
    world
        .player_mut(player)
        .step_timers
        .count_down(SLIDE_TIMER, delta);
    let sliding = match profile.slide_test {
        WadingBootsSlideTest::Slipping => world.slip_requested(player),
        WadingBootsSlideTest::SlidingOnSteep => KazooieServices::sliding_on_steep(world, player),
    };
    if sliding {
        let normal = world.floor_normal(player);
        let yaw = yaw_of_xz_vector(&normal).unwrap_or(0.0);
        KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
        let block = world.player_mut(player);
        let speed = remap_clamped(block.pitch.ideal(), 20.0, 60.0, 550.0, 700.0);
        block.physics.set_target_speed(speed);
        block.physics.set_target_yaw(yaw);
        KazooieServices::puff_alternating(world, player);
    } else {
        next = profile.idle;
    }
    if world.player(player).step_timers.is_zero(SLIDE_TIMER)
        && KazooieServices::button_pressed(world, player, ControllerButton::A)
    {
        next = profile.jump;
    }
    if in_water(world, player) {
        next = profile.in_water;
    }
    KazooieServices::set_state(world, player, next);
}

/// The slide's update.
#[doc(alias = "bsblongleg_entrypoint_21")]
pub fn slide_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    slide_step(world, player, &BANJO);
}

/// The rest's exit (`bsblongleg_entrypoint_24`): the rest's end, then the session's exit.
#[doc(alias = "bsblongleg_entrypoint_24")]
#[doc(alias = "_bsblongleg_entrypoint_24")]
pub fn rest_exit<W: WadingBootsBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_session(world, player);
}

/// The rest's enter (`bsblongleg_entrypoint_25`): the session's enter, then the rest's start.
#[doc(alias = "bsblongleg_entrypoint_25")]
#[doc(alias = "_bsblongleg_entrypoint_25")]
pub fn rest_enter<W: WadingBootsBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`bsblongleg_entrypoint_26`, `bskazstilt_entrypoint_26`): the alarm, the
/// alignment; the state the rest goes on to when it is over.
#[doc(alias = "bsblongleg_entrypoint_26")]
#[doc(alias = "_bsblongleg_entrypoint_26")]
#[doc(alias = "bskazstilt_entrypoint_26")]
#[doc(alias = "_bskazstilt_entrypoint_26")]
pub fn rest_update<W: WadingBootsBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    WadingBootsServices::align_to_floor(world, player, true);
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    KazooieServices::set_state(world, player, next);
}

/// The drone's enter (`bsblongleg_entrypoint_28`): the session's enter, then the drone's.
#[doc(alias = "bsblongleg_entrypoint_28")]
#[doc(alias = "_bsblongleg_entrypoint_28")]
pub fn drone_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    enter_session(world, player);
    KazooieServices::drone_enter(world, player);
}

/// The drone's frame (`bsblongleg_entrypoint_29`): the alarm, the drone's update; the take-off
/// state when the timer is done.
pub fn drone_step<W: WadingBootsBounds>(
    world: &mut W,
    player: PlayerSlot,
    profile: &WadingBootsProfile,
) {
    tick_alarm(world, player);
    KazooieServices::drone_update(world, player);
    if world.player(player).state_timers.is_done(BOOTS_TIMER) {
        KazooieServices::set_state(world, player, profile.take_off);
    }
}

/// The drone's update.
#[doc(alias = "bsblongleg_entrypoint_29")]
pub fn drone_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    drone_step(world, player, &BANJO);
}

/// The drone's exit (`bsblongleg_entrypoint_30`): the drone's exit, then the session's.
#[doc(alias = "bsblongleg_entrypoint_30")]
#[doc(alias = "_bsblongleg_entrypoint_30")]
pub fn drone_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_exit(world, player);
    leave_session(world, player);
}

/// The carrying answer of the family (the table entry `func_8009AB78`, ported by 4c).
pub fn answer_interrupt_carrying_hook<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt_carrying(world, player);
}

/// The default answer of the family (the table entry `func_80099B94`, ported by 4c).
pub fn answer_interrupt_hook<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The drone's interrupt (the table entry `_bsdrone_entrypoint_3`, s1/drone's stub).
pub fn drone_interrupt<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_interrupt(world, player);
}

/// The put-on's row of the state table (`D_80801470_bsblongleg`, `bsblongleg_entrypoint_3`).
#[doc(alias = "bsblongleg_entrypoint_3")]
#[doc(alias = "_bsblongleg_entrypoint_3")]
#[must_use]
pub fn put_on_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        put_on_exit::<W>,
        put_on_enter::<W>,
        put_on_update::<W>,
        answer_interrupt_carrying_hook::<W>,
    )
}

/// The idle's row (`D_80801480_bsblongleg`, `bsblongleg_entrypoint_7`).
#[doc(alias = "bsblongleg_entrypoint_7")]
#[doc(alias = "_bsblongleg_entrypoint_7")]
#[must_use]
pub fn idle_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        boots_exit::<W>,
        idle_enter::<W>,
        idle_update::<W>,
        answer_interrupt_carrying_hook::<W>,
    )
}

/// The walk's row (`D_80801490_bsblongleg`, `bsblongleg_entrypoint_11`).
#[doc(alias = "bsblongleg_entrypoint_11")]
#[doc(alias = "_bsblongleg_entrypoint_11")]
#[must_use]
pub fn walk_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        boots_exit::<W>,
        walk_enter::<W>,
        walk_update::<W>,
        answer_interrupt_carrying_hook::<W>,
    )
}

/// The take-off's row (`D_808014A0_bsblongleg`, `bsblongleg_entrypoint_15`).
#[doc(alias = "bsblongleg_entrypoint_15")]
#[doc(alias = "_bsblongleg_entrypoint_15")]
#[must_use]
pub fn take_off_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        take_off_exit::<W>,
        take_off_enter::<W>,
        take_off_update::<W>,
        answer_interrupt_carrying_hook::<W>,
    )
}

/// The jump's row (`D_808014B0_bsblongleg`, `bsblongleg_entrypoint_19`).
#[doc(alias = "bsblongleg_entrypoint_19")]
#[doc(alias = "_bsblongleg_entrypoint_19")]
#[must_use]
pub fn jump_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        jump_exit::<W>,
        jump_enter::<W>,
        jump_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The slide's row (`D_808014C0_bsblongleg`, `bsblongleg_entrypoint_23`).
#[doc(alias = "bsblongleg_entrypoint_23")]
#[doc(alias = "_bsblongleg_entrypoint_23")]
#[must_use]
pub fn slide_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        boots_exit::<W>,
        slide_enter::<W>,
        slide_update::<W>,
        answer_interrupt_carrying_hook::<W>,
    )
}

/// The rest's row (`D_808014D0_bsblongleg`, `bsblongleg_entrypoint_27`).
#[doc(alias = "bsblongleg_entrypoint_27")]
#[doc(alias = "_bsblongleg_entrypoint_27")]
#[must_use]
pub fn rest_hook<W: WadingBootsBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rest_exit::<W>,
        rest_enter::<W>,
        rest_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone's row (`D_808014E0_bsblongleg`, `bsblongleg_entrypoint_31`).
#[doc(alias = "bsblongleg_entrypoint_31")]
#[doc(alias = "_bsblongleg_entrypoint_31")]
#[must_use]
pub fn drone_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        drone_exit::<W>,
        drone_enter::<W>,
        drone_update::<W>,
        drone_interrupt::<W>,
    )
}

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;
