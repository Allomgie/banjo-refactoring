//! `actors::transformations::trex::states` (TUs `bs/trexsmall.c` and `bs/trexlarge.c`, overlays
//! `bstrexsmall` and `bstrexlarge`): what the two T-Rex forms of Terrydactyland share, and the
//! two families' modules [`small`] and [`large`]. The small T-Rex (class 16, states 0x13B to
//! 0x146) and the large one (class 17, 0x147 to 0x152) have twelve states each in the same order
//! of getters: landing, death, drone, fall, jump, flinch, knockback, rest, roar, run, idle, walk.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook` (a `match`
//! over the script), and each hook ends in at most one `set_state`. The two TUs are separate
//! modules with shared helpers (Q-4d-6): the helpers here carry both sizes' aliases once the
//! large form is ported (`large.rs` is the next unit); until then they carry the small form's.
//!
//! Equivalence decisions:
//! - The states' phase bytes stay raw in the scratch (G1): a phase is an enum with `of(byte)`;
//!   a byte outside it runs no arm (the originals' `switch` has no `default`). The setters take
//!   the enum: every call site passes a literal (O5).
//! - A byte of the scratch is read and written through [`StateScratch::byte`] and
//!   [`StateScratch::set_byte`] (G2).
//! - A call without arguments (`bstrexsmall_entrypoint_1()`, `func_80099B94()`, …) passes the
//!   player still in `$a0` (G4); a hook declared `int` without `return` returns nothing (G5).
//! - The services the states call on other owners' code are the narrow trait [`TrexServices`]
//!   (the concrete world implements it by calling the owners' functions, the verification
//!   adapter by stubs).
//! - The arms of the shared helpers that serve the large form only (`TrexSize::Large`) are
//!   written with the large unit: they panic "large T-Rex: not ported yet" until then.
//!
//! Glitch candidate (a panic, one row in DEVIATIONS): the walk's and run's next-state helper
//! reads a stack slot that was never written for a stick zone outside 0 to 2 ("T-Rex next
//! state: stick zone {zone} has no state"; both TUs, checked in the assembly).

pub mod large;
pub mod small;

use crate::actors::framework::messages::Message;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    AbilityId, InterruptId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::SourceId;
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

// ===================================================================== names

impl PlayerStateId {
    /// 4c-3's block for T3's states (P1-04: the first ported unit of the group declares them).
    /// The small T-Rex's landing.
    pub const TREX_SMALL_LANDING: Self = Self(0x13B);
    /// The small T-Rex's death.
    pub const TREX_SMALL_DEATH: Self = Self(0x13C);
    /// The small T-Rex's drone.
    pub const TREX_SMALL_DRONE: Self = Self(0x13D);
    /// The small T-Rex's fall.
    pub const TREX_SMALL_FALL: Self = Self(0x13E);
    /// The small T-Rex's jump.
    pub const TREX_SMALL_JUMP: Self = Self(0x13F);
    /// The small T-Rex's flinch.
    pub const TREX_SMALL_FLINCH: Self = Self(0x140);
    /// The small T-Rex's knockback.
    pub const TREX_SMALL_KNOCKBACK: Self = Self(0x141);
    /// The small T-Rex's rest.
    pub const TREX_SMALL_REST: Self = Self(0x142);
    /// The small T-Rex's roar.
    pub const TREX_SMALL_ROAR: Self = Self(0x143);
    /// The small T-Rex's run.
    pub const TREX_SMALL_RUN: Self = Self(0x144);
    /// The small T-Rex's idle.
    pub const TREX_SMALL_IDLE: Self = Self(0x145);
    /// The small T-Rex's walk.
    pub const TREX_SMALL_WALK: Self = Self(0x146);
    /// The large T-Rex's landing.
    pub const TREX_LARGE_LANDING: Self = Self(0x147);
    /// The large T-Rex's death.
    pub const TREX_LARGE_DEATH: Self = Self(0x148);
    /// The large T-Rex's drone.
    pub const TREX_LARGE_DRONE: Self = Self(0x149);
    /// The large T-Rex's fall.
    pub const TREX_LARGE_FALL: Self = Self(0x14A);
    /// The large T-Rex's jump.
    pub const TREX_LARGE_JUMP: Self = Self(0x14B);
    /// The large T-Rex's flinch.
    pub const TREX_LARGE_FLINCH: Self = Self(0x14C);
    /// The large T-Rex's knockback.
    pub const TREX_LARGE_KNOCKBACK: Self = Self(0x14D);
    /// The large T-Rex's rest.
    pub const TREX_LARGE_REST: Self = Self(0x14E);
    /// The large T-Rex's roar.
    pub const TREX_LARGE_ROAR: Self = Self(0x14F);
    /// The large T-Rex's run.
    pub const TREX_LARGE_RUN: Self = Self(0x150);
    /// The large T-Rex's idle.
    pub const TREX_LARGE_IDLE: Self = Self(0x151);
    /// The large T-Rex's walk.
    pub const TREX_LARGE_WALK: Self = Self(0x152);
}

impl AbilityId {
    /// The T-Rex roar (the small T-Rex's roar needs it; 4c-2 names the abilities, Q-4dT3-4).
    pub const TREX_ROAR: Self = Self(0x20);
}

/// The jump button (`bakey_pressed(player, 8)`) and the roar's button (`bakey_pressed(player, 9)`).
pub const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The roar's button.
pub const ROAR_BUTTON: ControllerButton = ControllerButton::B;

// ================================================================== services

/// The services of other owners' code the T-Rex states call (level 4): the state machine, the
/// input, the drone, the rest, the death, the knockback, the sounds, the dust, the footsteps and
/// the world's messages.
pub trait TrexServices {
    /// `bakey_pressed`. Whether the button went down since the last frame.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_released`. Whether the button is up.
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_newlyReleased`. Whether the button went up since the last frame.
    fn button_just_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800C6E38`. Whether an ability is learned.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `bs_setState`. The change of state (nothing for `NONE`).
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_8009FFD8`. The animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `func_8009D3A8` (`Player::align_to_floor(false)`).
    fn align_to_floor(&mut self, player: PlayerSlot);
    /// `func_8008DF8C` (`Player::about_to_land`).
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `bainput_should_enter_first_person`.
    fn first_person_requested(&mut self, player: PlayerSlot) -> bool;
    /// `_badrone_entrypoint_24`: asks the drone for a mode and hands out its state.
    fn request_drone(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_0`.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`: the rest's step; whether it is over.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_bsrest_entrypoint_13`: the state after the rest.
    fn state_after_rest(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_basudie_entrypoint_3`. Starts a death with the camera (speed, height, drop, time).
    fn start_death_with_camera(
        &mut self,
        player: PlayerSlot,
        speed: f32,
        height: f32,
        drop: f32,
        time: f32,
    );
    /// `_basudie_entrypoint_5`. A frame of a death.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_4`.
    fn start_knockback(&mut self, player: PlayerSlot, mode: i32);
    /// `_babounce_entrypoint_3`.
    fn end_knockback(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_9`.
    fn knockback_done(&mut self, player: PlayerSlot) -> bool;
    /// `_babounce_entrypoint_5`.
    fn play_knockback_animation(&mut self, player: PlayerSlot, animation: i32, range_end: f32);
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DEC0`. A sound on the voice source at a pitch and a volume drawn between two each.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DBB0`. A sound at a pitch drawn between two.
    fn play_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume: i32,
    );
    /// `func_8009D820`. One of two cries on the voice.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009E058`. The death's low cry.
    fn play_death_cry_low(&mut self, player: PlayerSlot);
    /// `reset_gravity`. The player's gravity goes back to the standard one.
    fn reset_gravity(&mut self, player: PlayerSlot);
    /// `_bamotor_entrypoint_1`. The rumble (the fading request).
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
    /// `_badust_entrypoint_5`. A low puff of dust at an angle and a speed.
    fn puff_low(&mut self, player: PlayerSlot, angle: f32, speed: f32);
    /// `_badust_entrypoint_9`. The dust of a slide.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `func_8009D454`. Starts a sound source of a script.
    fn start_source(
        &mut self,
        player: PlayerSlot,
        source: Option<SourceId>,
        script: SoundScriptRef,
    ) -> SourceId;
    /// `func_800C2FDC`. Finishes a sound source.
    fn finish_source(&mut self, source: SourceId);
    /// `func_800C3058`. Sets a source's volume.
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    /// `func_800C3920`. A source's volume.
    fn source_volume(&mut self, source: SourceId) -> i16;
    /// `func_800A2CE8`. A step's sound at a frame of the animation.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A2E18`. Refreshes the footsteps.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800951B4` (`EyeBlink::open_eyes`).
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_800909CC`. The idle blink sequence starts.
    fn start_idle_sequence(&mut self, player: PlayerSlot);
    /// `func_80090A2C`. The blink sequence stops.
    fn stop_sequence(&mut self, player: PlayerSlot);
    /// `func_800DB9B0`. Whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `func_801013A8`. A message to the props near a position.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    /// `func_8008DAE8` (`PlayerInputWorld::faces_away_from`).
    fn faces_away_from(&mut self, player: PlayerSlot, target: &Vec3, tolerance: f32) -> bool;
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle in the view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
}

/// The two answers to an interrupt that the rows of the drone and death states name directly
/// (H10): other owners' functions the T-Rex's table hands out as its own entries.
pub trait InterruptServices {
    /// `_basudie_entrypoint_11`. The death's answer to an interrupt.
    fn answer_death_interrupt(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone's answer to an interrupt.
    fn drone_interrupt(&mut self, player: PlayerSlot);
}

/// The family's bounds (T4): the animation's and the T-Rex's services.
pub trait TrexBounds: AnimationBounds + TrexServices + InterruptServices {}

impl<W> TrexBounds for W where W: AnimationBounds + TrexServices + InterruptServices {}

// ============================================================== the tunings

/// T1 (fixed). Which T-Rex a shared helper serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrexSize {
    /// `bs/trexsmall.c`.
    Small,
    /// `bs/trexlarge.c`.
    Large,
}

/// T2 \[G1\]. The fall's phases (byte 0 of the scratch; both sizes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrexFallPhase {
    /// 0: not started or over.
    Ended = 0,
    /// 1: falling.
    Falling = 1,
    /// 2: landing.
    Landing = 2,
}

impl TrexFallPhase {
    /// The phase of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Ended),
            1 => Some(Self::Falling),
            2 => Some(Self::Landing),
            _ => None,
        }
    }
}

/// T2 \[G1\]. The jump's phases (byte 0 of the scratch; both sizes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrexJumpPhase {
    /// 0: not started or over.
    Ended = 0,
    /// 1: rising.
    Rising = 1,
    /// 2: landing.
    Landing = 2,
}

impl TrexJumpPhase {
    /// The phase of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Ended),
            1 => Some(Self::Rising),
            2 => Some(Self::Landing),
            _ => None,
        }
    }
}

/// T3. A walk's or run's start (H9): the animation, its duration, the modes, the yaw's bounds and
/// the speed ranges of the stride.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stride {
    /// The looped animation.
    pub animation: i32,
    /// Its duration.
    pub duration: f32,
    /// The physics mode of `set_modes(2, 3, 1, physics)`.
    pub physics: PlayerPhysicsMode,
    /// The bounded yaw's limit.
    pub yaw_limit: f32,
    /// The bounded yaw's rate.
    pub yaw_rate: f32,
    /// The speed range's four numbers (`func_8008C9F0`).
    pub speeds: [f32; 4],
}

/// T3. The jump's differences (H3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpTuning {
    /// The vertical velocity.
    pub vertical_velocity: f32,
    /// The gravity.
    pub gravity: f32,
    /// The random pitch's range.
    pub pitch: (f32, f32),
    /// The sound's volume.
    pub volume: i32,
}

/// T3. The idle's four sound cues (H9): the frames, and the pitches of the voices (the second
/// one's drawn between two).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdleCues {
    /// The first cue's frame.
    pub first: f32,
    /// The second cue's frame.
    pub second: f32,
    /// The third cue's frame.
    pub third: f32,
    /// The fourth cue's frame.
    pub fourth: f32,
    /// The pitch of the first cue's voice.
    pub first_pitch: f32,
    /// The range the second cue's pitch is drawn from.
    pub second_pitch: (f32, f32),
    /// The pitch of the third cue's voice.
    pub third_pitch: f32,
    /// The pitch of the fourth cue's voice.
    pub fourth_pitch: f32,
}

/// T3. The roar's reach (H4), distances squared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoarReach {
    /// Within this the roar always reaches.
    pub near_squared: f32,
    /// Beyond this it never does.
    pub far_squared: f32,
}

// ================================================================ the scratch

/// Byte 0 (+0x15C) of both sizes: the state's phase \[G2\].
pub fn phase(scratch: &StateScratch) -> u8 {
    scratch.byte(0)
}

/// Stores byte 0 (+0x15C).
pub fn set_phase(scratch: &mut StateScratch, value: u8) {
    scratch.set_byte(0, value);
}

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out (script 0 exit, 1 enter,
/// 2 update, 3 interrupt).
pub fn row<W>(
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

// ============================================================== shared helpers

/// The walk's and the run's top speeds of a size (H1).
fn speed_range(size: TrexSize) -> (f32, f32) {
    match size {
        TrexSize::Small => (300.0, 600.0),
        TrexSize::Large => (400.0, 1000.0),
    }
}

/// The states the next-state choosers (H5, H6) name, by size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SizeStates {
    idle: PlayerStateId,
    walk: PlayerStateId,
    run: PlayerStateId,
    roar: PlayerStateId,
    fall: PlayerStateId,
    jump: PlayerStateId,
}

/// The states of a size.
fn size_states(size: TrexSize) -> SizeStates {
    match size {
        TrexSize::Small => SizeStates {
            idle: PlayerStateId::TREX_SMALL_IDLE,
            walk: PlayerStateId::TREX_SMALL_WALK,
            run: PlayerStateId::TREX_SMALL_RUN,
            roar: PlayerStateId::TREX_SMALL_ROAR,
            fall: PlayerStateId::TREX_SMALL_FALL,
            jump: PlayerStateId::TREX_SMALL_JUMP,
        },
        TrexSize::Large => SizeStates {
            idle: PlayerStateId::TREX_LARGE_IDLE,
            walk: PlayerStateId::TREX_LARGE_WALK,
            run: PlayerStateId::TREX_LARGE_RUN,
            roar: PlayerStateId::TREX_LARGE_ROAR,
            fall: PlayerStateId::TREX_LARGE_FALL,
            jump: PlayerStateId::TREX_LARGE_JUMP,
        },
    }
}

/// Whether a long fall may start (H5, H6): the small form always may; the large one only when
/// its ground grace is over (the original's third argument, the literal 1 at the three callers
/// of each helper).
fn can_fall<W: PlayersState>(world: &W, player: PlayerSlot, size: TrexSize) -> bool {
    match size {
        TrexSize::Small => true,
        TrexSize::Large => large::ground_grace_over(&world.player(player).scratch),
    }
}

/// H1. The stick's push on the target speed (`func_808004B4_bstrexlarge`,
/// `func_808002B8_bstrexsmall`): 0 in the dead zone, in the first zone the zone's position over
/// a range, in the second one over the next; the other zones leave it.
#[doc(alias = "func_808002B8_bstrexsmall")]
#[doc(alias = "func_808004B4_bstrexlarge")]
pub fn apply_stick_speed<W: TrexBounds>(world: &mut W, player: PlayerSlot, size: TrexSize) {
    let (walk, run) = speed_range(size);
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    match block.stick.zone() {
        StickZone::Dead => block.physics.set_target_speed(0.0),
        StickZone::First => block.physics.set_target_speed(lerp(position, 100.0, walk)),
        StickZone::Second => block.physics.set_target_speed(lerp(position, walk, run)),
        _ => {}
    }
}

/// H2. The fall's phase setter (`func_80800934_bstrexlarge`, `func_80800A24_bstrexsmall`): the
/// falling phase starts the animation, the landing one runs it out; the byte is stored after.
#[doc(alias = "func_80800A24_bstrexsmall")]
#[doc(alias = "func_80800934_bstrexlarge")]
pub fn set_fall_phase<W: TrexBounds>(world: &mut W, player: PlayerSlot, phase: TrexFallPhase) {
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    match phase {
        TrexFallPhase::Falling => {
            let controller = block.animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(0x1D1);
            controller.set_duration(4.0);
            controller.set_subrange(0.0, 0.715);
            controller.set_playback_type(PlaybackType::Once);
            controller.set_start(0.45);
            controller.start();
        }
        TrexFallPhase::Landing => block.animation.set_end_and_duration(1.0, 0.8),
        TrexFallPhase::Ended => {}
    }
    set_phase(&mut block.scratch, phase as u8);
}

/// H3. The jump's phase setter (`func_80800BC4_bstrexlarge`, `func_80800CA4_bstrexsmall`): the
/// byte is stored first; the rising phase starts the animation, aims along the stick and
/// launches (one random draw picks the sound), the landing one runs the animation out, the end
/// puts the gravity back.
#[doc(alias = "func_80800CA4_bstrexsmall")]
#[doc(alias = "func_80800BC4_bstrexlarge")]
pub fn set_jump_phase<W: TrexBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: TrexJumpPhase,
    tuning: &JumpTuning,
) {
    let settings = *world.animation_settings();
    set_phase(&mut world.player_mut(player).scratch, phase as u8);
    match phase {
        TrexJumpPhase::Rising => {
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(0x1D1);
            controller.set_duration(2.2);
            controller.set_subrange(0.0, 0.715);
            controller.set_playback_type(PlaybackType::Once);
            controller.set_start(0.194);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            if world.player(player).stick.distance() != 0.0 {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            }
            let block = world.player_mut(player);
            let ideal = block.yaw.ideal();
            block.physics.set_target_yaw(ideal);
            let ideal = block.yaw.ideal();
            let speed = block.physics.target_speed();
            block.physics.set_horizontal_velocity(ideal, speed);
            block
                .physics
                .set_vertical_velocity(tuning.vertical_velocity);
            block.physics.set_gravity(tuning.gravity);
            let sound = if world.rng_mut().next_unit() > 0.5 {
                0x4D8
            } else {
                0x4D9
            };
            world.play_sound_random_pitch(
                player,
                sound,
                tuning.pitch.0,
                tuning.pitch.1,
                tuning.volume,
            );
        }
        TrexJumpPhase::Landing => world
            .player_mut(player)
            .animation
            .set_end_and_duration(1.0, 0.8),
        TrexJumpPhase::Ended => world.player_mut(player).physics.set_gravity(-3000.0),
    }
}

/// H4. Whether a roar reaches a point (`bstrexlarge_entrypoint_7`, `bstrexsmall_entrypoint_7`):
/// always within the near distance, never beyond the far one, between them as the player's test
/// against the point within 90 degrees answers (`func_8008DAE8`, taken as it comes).
pub fn roar_reaches<W: TrexBounds>(
    world: &mut W,
    player: PlayerSlot,
    target: &Vec3,
    reach: &RoarReach,
) -> bool {
    let position = world.player(player).position.get();
    let distance_squared = bt_core::math::vec3::distance_squared_xz(&position, target);
    if distance_squared < reach.near_squared {
        return true;
    }
    if distance_squared > reach.far_squared {
        return false;
    }
    world.faces_away_from(player, target, 90.0)
}

/// The state of a stick zone (H5).
///
/// # Panics
///
/// "T-Rex next state: stick zone {zone} has no state" for a zone outside 0 to 2.
fn zone_state(states: &SizeStates, zone: StickZone) -> PlayerStateId {
    match zone {
        StickZone::Dead => states.idle,
        StickZone::First => states.walk,
        StickZone::Second => states.run,
        other => panic!("T-Rex next state: stick zone {} has no state", other as u32),
    }
}

/// H5. The state a walk or run goes on to (`func_808002E0_bstrexlarge`,
/// `func_80800154_bstrexsmall`): the stick's zone chooses idle, walk or run, the current state
/// is kept when it is that one; the roar, a long fall (the large form's only after its ground
/// grace) and the jump override in that order.
///
/// # Panics
///
/// "T-Rex next state: stick zone {zone} has no state" for a stick zone outside 0 to 2, where the
/// original reads a stack slot it never wrote (glitch candidate).
#[doc(alias = "func_80800154_bstrexsmall")]
#[doc(alias = "func_808002E0_bstrexlarge")]
pub fn move_next_state<W: PlayersState + TrexServices>(
    world: &mut W,
    player: PlayerSlot,
    size: TrexSize,
    next: PlayerStateId,
) -> PlayerStateId {
    let states = size_states(size);
    let falls = can_fall(world, player, size);
    let target = zone_state(&states, world.player(player).stick.zone());
    let mut state = next;
    if world.player(player).state.current() != target {
        state = target;
    }
    if roar_requested(world, player, size) {
        state = states.roar;
    }
    if falls && world.player(player).is_falling_far() {
        state = states.fall;
    }
    if jump_requested(world, player) {
        state = states.jump;
    }
    state
}

/// H6. The state a stand (landing, idle) goes on to (`func_808003C4_bstrexlarge`,
/// `func_8080020C_bstrexsmall`): the walk or run zones, the first-person look, the roar, a long
/// fall (the large form's only after its ground grace) and the jump override in that order.
#[doc(alias = "func_8080020C_bstrexsmall")]
#[doc(alias = "func_808003C4_bstrexlarge")]
pub fn stand_next_state<W: PlayersState + TrexServices>(
    world: &mut W,
    player: PlayerSlot,
    size: TrexSize,
    next: PlayerStateId,
) -> PlayerStateId {
    let states = size_states(size);
    let falls = can_fall(world, player, size);
    let mut state = next;
    match world.player(player).stick.zone() {
        StickZone::First => state = states.walk,
        StickZone::Second => state = states.run,
        _ => {}
    }
    if world.first_person_requested(player) {
        state = world.request_drone(player, DroneRequest::Look);
    }
    if roar_requested(world, player, size) {
        state = states.roar;
    }
    if falls && world.player(player).is_falling_far() {
        state = states.fall;
    }
    if jump_requested(world, player) {
        state = states.jump;
    }
    state
}

/// H7. Whether the jump is asked for (`func_80800160_bstrexlarge`, `func_8080003C_bstrexsmall`):
/// the jump button went down.
#[doc(alias = "func_8080003C_bstrexsmall")]
#[doc(alias = "func_80800160_bstrexlarge")]
pub fn jump_requested<W: PlayersState + TrexServices>(world: &mut W, player: PlayerSlot) -> bool {
    world.button_pressed(player, JUMP_BUTTON)
}

/// H8. Whether the roar is asked for (`func_80800140_bstrexlarge`, `func_80800000_bstrexsmall`):
/// the roar's button went down and, for the small T-Rex, the roar is learned.
#[doc(alias = "func_80800000_bstrexsmall")]
#[doc(alias = "func_80800140_bstrexlarge")]
pub fn roar_requested<W: PlayersState + TrexServices>(
    world: &mut W,
    player: PlayerSlot,
    size: TrexSize,
) -> bool {
    if !world.button_pressed(player, ROAR_BUTTON) {
        return false;
    }
    match roar_ability(size) {
        Some(ability) => world.ability_learned(ability),
        None => true,
    }
}

/// The ability the roar needs (H8): the small T-Rex's roar is learned; the large one's is not.
fn roar_ability(size: TrexSize) -> Option<AbilityId> {
    match size {
        TrexSize::Small => Some(AbilityId::TREX_ROAR),
        TrexSize::Large => None,
    }
}

/// H9. The common part of the walk and run enters: the looped animation, the modes, the yaw's
/// bounds and the duration and speed ranges.
pub fn start_stride<W: TrexBounds>(world: &mut W, player: PlayerSlot, stride: &Stride) {
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        stride.animation,
        stride.duration,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(3),
        TurnMode(1),
        stride.physics,
    );
    let block = world.player_mut(player);
    block
        .yaw
        .set_bounded_speed(stride.yaw_limit, stride.yaw_rate);
    block.animation.set_duration_range(0.1, 10.0);
    block.animation.set_speed_range(
        stride.speeds[0],
        stride.speeds[1],
        stride.speeds[2],
        stride.speeds[3],
    );
    block.animation.set_duration_scale(1.0);
}

/// H9. The idle's four sound cues: a voice, a random voice, a voice and a voice at their frames.
pub fn play_idle_cues<W: TrexBounds>(world: &mut W, player: PlayerSlot, cues: &IdleCues) {
    if world.player(player).animation.is_at(cues.first) {
        world.play_voice_with_volume(player, 0x570, cues.first_pitch, 0x4650);
    }
    if world.player(player).animation.is_at(cues.second) {
        let (low, high) = cues.second_pitch;
        world.play_voice_random(player, 0x56F, low, high, 0x4E20, 0x55F0);
    }
    if world.player(player).animation.is_at(cues.third) {
        world.play_voice_with_volume(player, 0x570, cues.third_pitch, 0x4E20);
    }
    if world.player(player).animation.is_at(cues.fourth) {
        world.play_voice_with_volume(player, 0x570, cues.fourth_pitch, 0x32C8);
    }
}

/// H10 (G6). The table's entry `_basudie_entrypoint_11`.
pub fn death_interrupt_hook<W: InterruptServices>(world: &mut W, player: PlayerSlot) {
    world.answer_death_interrupt(player);
}

/// H10 (G6). The table's entry `_bsdrone_entrypoint_3`.
pub fn drone_interrupt_hook<W: InterruptServices>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// The interrupt codes the roar's interrupt hooks ignore (the four control codes).
pub fn is_control_interrupt(interrupt: InterruptId) -> bool {
    matches!(interrupt.0, 0x1C | 0x1D | 0x1E | 0x25)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    #[test]
    fn the_phase_is_byte_zero_of_the_scratch() {
        let mut scratch = StateScratch::default();
        set_phase(&mut scratch, 2);
        assert_eq!(phase(&scratch), 2);
        assert_eq!(scratch.words[0], 0x0200_0000);
        set_phase(&mut scratch, 0xFF);
        assert_eq!(scratch.words[0], 0xFF00_0000);
    }

    #[test]
    fn a_phase_byte_outside_the_enums_runs_no_arm() {
        assert_eq!(TrexFallPhase::of(0), Some(TrexFallPhase::Ended));
        assert_eq!(TrexFallPhase::of(1), Some(TrexFallPhase::Falling));
        assert_eq!(TrexFallPhase::of(2), Some(TrexFallPhase::Landing));
        assert_eq!(TrexFallPhase::of(3), None);
        assert_eq!(TrexJumpPhase::of(0), Some(TrexJumpPhase::Ended));
        assert_eq!(TrexJumpPhase::of(1), Some(TrexJumpPhase::Rising));
        assert_eq!(TrexJumpPhase::of(2), Some(TrexJumpPhase::Landing));
        assert_eq!(TrexJumpPhase::of(3), None);
        assert_eq!(TrexJumpPhase::of(0xFF), None);
    }

    #[test]
    fn the_sizes_differ_in_speeds_and_in_the_roars_ability() {
        assert_eq!(speed_range(TrexSize::Small), (300.0, 600.0));
        assert_eq!(speed_range(TrexSize::Large), (400.0, 1000.0));
        assert_eq!(roar_ability(TrexSize::Small), Some(AbilityId::TREX_ROAR));
        assert_eq!(roar_ability(TrexSize::Large), None);
    }

    #[test]
    fn the_zones_choose_idle_walk_and_run() {
        let small = size_states(TrexSize::Small);
        assert_eq!(
            zone_state(&small, StickZone::Dead),
            PlayerStateId::TREX_SMALL_IDLE
        );
        assert_eq!(
            zone_state(&small, StickZone::First),
            PlayerStateId::TREX_SMALL_WALK
        );
        assert_eq!(
            zone_state(&small, StickZone::Second),
            PlayerStateId::TREX_SMALL_RUN
        );
        let large = size_states(TrexSize::Large);
        assert_eq!(
            zone_state(&large, StickZone::Dead),
            PlayerStateId::TREX_LARGE_IDLE
        );
        assert_eq!(
            zone_state(&large, StickZone::First),
            PlayerStateId::TREX_LARGE_WALK
        );
        assert_eq!(
            zone_state(&large, StickZone::Second),
            PlayerStateId::TREX_LARGE_RUN
        );
    }

    #[test]
    fn the_sizes_name_their_own_states() {
        let small = size_states(TrexSize::Small);
        let large = size_states(TrexSize::Large);
        assert_eq!(small.roar, PlayerStateId::TREX_SMALL_ROAR);
        assert_eq!(small.fall, PlayerStateId::TREX_SMALL_FALL);
        assert_eq!(small.jump, PlayerStateId::TREX_SMALL_JUMP);
        assert_eq!(large.roar, PlayerStateId::TREX_LARGE_ROAR);
        assert_eq!(large.fall, PlayerStateId::TREX_LARGE_FALL);
        assert_eq!(large.jump, PlayerStateId::TREX_LARGE_JUMP);
    }

    #[test]
    #[should_panic(expected = "T-Rex next state: stick zone 3 has no state")]
    fn the_third_zone_has_no_state() {
        zone_state(&size_states(TrexSize::Small), StickZone::Third);
    }

    #[test]
    #[should_panic(expected = "T-Rex next state: stick zone 4 has no state")]
    fn the_fourth_zone_has_no_state() {
        zone_state(&size_states(TrexSize::Large), StickZone::Fourth);
    }

    /// Counts what the bridges to other owners' functions call.
    #[derive(Default)]
    struct Bridges {
        death: Vec<PlayerSlot>,
        drone: Vec<PlayerSlot>,
    }

    impl InterruptServices for Bridges {
        fn answer_death_interrupt(&mut self, player: PlayerSlot) {
            self.death.push(player);
        }
        fn drone_interrupt(&mut self, player: PlayerSlot) {
            self.drone.push(player);
        }
    }

    /// The world of the next-state decisions: which buttons are down and whether the roar is
    /// learned; every other service is not reached by them.
    #[derive(Default)]
    struct DecisionWorld {
        players: Players<DecisionWorld>,
        jump_down: bool,
        roar_down: bool,
        roar_learned: bool,
    }

    impl PoseBuffers for DecisionWorld {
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

    impl AnimationEvaluator for DecisionWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for DecisionWorld {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl TrexServices for DecisionWorld {
        fn button_pressed(&mut self, _: PlayerSlot, button: ControllerButton) -> bool {
            match button {
                ControllerButton::A => self.jump_down,
                ControllerButton::B => self.roar_down,
                _ => unreachable!(),
            }
        }
        fn button_released(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
            unreachable!()
        }
        fn button_just_released(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
            unreachable!()
        }
        fn ability_learned(&mut self, _: AbilityId) -> bool {
            self.roar_learned
        }
        fn set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
            unreachable!()
        }
        fn set_modes(
            &mut self,
            _: PlayerSlot,
            _: PlayerAnimUpdateMode,
            _: YawUpdateMode,
            _: TurnMode,
            _: PlayerPhysicsMode,
        ) {
            unreachable!()
        }
        fn align_to_floor(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn about_to_land(&mut self, _: PlayerSlot, _: i32) -> bool {
            unreachable!()
        }
        fn first_person_requested(&mut self, _: PlayerSlot) -> bool {
            false
        }
        fn request_drone(&mut self, _: PlayerSlot, _: DroneRequest<'_>) -> PlayerStateId {
            unreachable!()
        }
        fn answer_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_enter(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_update(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_exit(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_rest(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn enter_rest(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn update_rest(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn state_after_rest(&mut self, _: PlayerSlot) -> PlayerStateId {
            unreachable!()
        }
        fn start_death_with_camera(&mut self, _: PlayerSlot, _: f32, _: f32, _: f32, _: f32) {
            unreachable!()
        }
        fn update_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_knockback(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn end_knockback(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn knockback_done(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn play_knockback_animation(&mut self, _: PlayerSlot, _: i32, _: f32) {
            unreachable!()
        }
        fn play_voice_with_volume(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_voice_random(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32, _: i32) {
            unreachable!()
        }
        fn play_sound_random_pitch(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_random_cry(&mut self, _: PlayerSlot, _: f32) {
            unreachable!()
        }
        fn play_death_cry_low(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn reset_gravity(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn rumble(&mut self, _: PlayerSlot, _: RumbleRequest) {
            unreachable!()
        }
        fn puff_low(&mut self, _: PlayerSlot, _: f32, _: f32) {
            unreachable!()
        }
        fn puff_cycle(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_source(
            &mut self,
            _: PlayerSlot,
            _: Option<SourceId>,
            _: SoundScriptRef,
        ) -> SourceId {
            unreachable!()
        }
        fn finish_source(&mut self, _: SourceId) {
            unreachable!()
        }
        fn set_source_volume(&mut self, _: SourceId, _: u32) {
            unreachable!()
        }
        fn source_volume(&mut self, _: SourceId) -> i16 {
            unreachable!()
        }
        fn step_at_frame(&mut self, _: PlayerSlot, _: f32, _: i8) {
            unreachable!()
        }
        fn refresh_footsteps(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn open_eyes(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_idle_sequence(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn stop_sequence(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn in_cutscene(&mut self) -> bool {
            unreachable!()
        }
        fn send_message_around(&mut self, _: &Vec3, _: Message, _: i32) -> i32 {
            unreachable!()
        }
        fn faces_away_from(&mut self, _: PlayerSlot, _: &Vec3, _: f32) -> bool {
            unreachable!()
        }
        fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
    }

    fn decision_world() -> DecisionWorld {
        let mut world = DecisionWorld::default();
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        world
    }

    #[test]
    fn the_roar_wins_over_the_zone_when_the_jump_is_not_asked_for() {
        let mut world = decision_world();
        world.roar_down = true;
        world.roar_learned = true;
        let slot = PlayerSlot(0);
        assert_eq!(
            move_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_ROAR
        );
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_ROAR
        );
        world.roar_learned = false;
        assert_ne!(
            stand_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_ROAR
        );
    }

    #[test]
    fn the_jump_wins_over_the_roar() {
        let mut world = decision_world();
        world.roar_down = true;
        world.roar_learned = true;
        world.jump_down = true;
        let slot = PlayerSlot(0);
        assert_eq!(
            move_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_JUMP
        );
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_JUMP
        );
    }

    #[test]
    fn the_large_form_roars_and_jumps_into_its_own_states() {
        let mut world = decision_world();
        let slot = PlayerSlot(0);
        world.roar_down = true;
        for size_state in [
            move_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            stand_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
        ] {
            assert_eq!(size_state, PlayerStateId::TREX_LARGE_ROAR);
        }
        world.jump_down = true;
        assert_eq!(
            move_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::TREX_LARGE_JUMP
        );
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::TREX_LARGE_JUMP
        );
    }

    #[test]
    fn the_large_form_falls_only_after_its_ground_grace() {
        let mut world = decision_world();
        let slot = PlayerSlot(0);
        let block = world.player_mut(slot);
        block.position.set(&Vec3::new(0.0, 500.0, 0.0));
        assert!(block.is_falling_far());
        block.scratch.words[3] = 2;
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::NONE
        );
        assert_eq!(
            move_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::TREX_LARGE_IDLE
        );
        world.player_mut(slot).scratch.words[3] = 0;
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::TREX_LARGE_FALL
        );
        assert_eq!(
            move_next_state(&mut world, slot, TrexSize::Large, PlayerStateId::NONE),
            PlayerStateId::TREX_LARGE_FALL
        );
        // The small form has no grace.
        world.player_mut(slot).scratch.words[3] = 2;
        assert_eq!(
            stand_next_state(&mut world, slot, TrexSize::Small, PlayerStateId::NONE),
            PlayerStateId::TREX_SMALL_FALL
        );
    }

    #[test]
    fn the_large_roar_needs_no_ability_only_the_button() {
        let mut world = decision_world();
        let slot = PlayerSlot(0);
        assert!(!roar_requested(&mut world, slot, TrexSize::Large));
        world.roar_down = true;
        assert!(roar_requested(&mut world, slot, TrexSize::Large));
        assert!(!roar_requested(&mut world, slot, TrexSize::Small));
        world.roar_learned = true;
        assert!(roar_requested(&mut world, slot, TrexSize::Small));
    }

    #[test]
    fn the_death_and_drone_rows_name_the_other_owners_answers() {
        let mut world = Bridges::default();
        death_interrupt_hook(&mut world, PlayerSlot(0));
        assert_eq!((world.death.len(), world.drone.len()), (1, 0));
        drone_interrupt_hook(&mut world, PlayerSlot(0));
        assert_eq!((world.death.len(), world.drone.len()), (1, 1));
    }

    #[test]
    fn the_states_ids_are_the_tables_rows() {
        let small = [
            PlayerStateId::TREX_SMALL_LANDING,
            PlayerStateId::TREX_SMALL_DEATH,
            PlayerStateId::TREX_SMALL_DRONE,
            PlayerStateId::TREX_SMALL_FALL,
            PlayerStateId::TREX_SMALL_JUMP,
            PlayerStateId::TREX_SMALL_FLINCH,
            PlayerStateId::TREX_SMALL_KNOCKBACK,
            PlayerStateId::TREX_SMALL_REST,
            PlayerStateId::TREX_SMALL_ROAR,
            PlayerStateId::TREX_SMALL_RUN,
            PlayerStateId::TREX_SMALL_IDLE,
            PlayerStateId::TREX_SMALL_WALK,
        ];
        let large = [
            PlayerStateId::TREX_LARGE_LANDING,
            PlayerStateId::TREX_LARGE_DEATH,
            PlayerStateId::TREX_LARGE_DRONE,
            PlayerStateId::TREX_LARGE_FALL,
            PlayerStateId::TREX_LARGE_JUMP,
            PlayerStateId::TREX_LARGE_FLINCH,
            PlayerStateId::TREX_LARGE_KNOCKBACK,
            PlayerStateId::TREX_LARGE_REST,
            PlayerStateId::TREX_LARGE_ROAR,
            PlayerStateId::TREX_LARGE_RUN,
            PlayerStateId::TREX_LARGE_IDLE,
            PlayerStateId::TREX_LARGE_WALK,
        ];
        for (offset, id) in small.iter().enumerate() {
            assert_eq!(id.0, 0x13B + offset as i32);
        }
        for (offset, id) in large.iter().enumerate() {
            assert_eq!(id.0, 0x147 + offset as i32);
        }
        assert_eq!(AbilityId::TREX_ROAR.0, 0x20);
    }

    #[test]
    fn the_four_control_codes_are_the_ones_the_roar_ignores() {
        for code in 0..=0x40 {
            let ignored = matches!(code, 0x1C | 0x1D | 0x1E | 0x25);
            assert_eq!(
                is_control_interrupt(InterruptId(code)),
                ignored,
                "{code:#X}"
            );
        }
    }
}

#[cfg(test)]
mod row_tests {
    use super::large::TrexLargeServices;
    use super::*;
    use super::{large, small};
    use crate::actors::framework::world::{BoneOverridesRef, EngineWorld};
    use crate::actors::player::{Players, StateScript};
    use crate::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
    use bt_core::math::vec3::Vec3;
    use bt_render::animation::{
        AnimationEvaluator, ControllerTiming, PoseBuffers, PoseHandle, PosedModelDrawing,
    };

    /// A world only the hooks' types are checked against: nothing runs.
    struct RowWorld {
        players: Players<RowWorld>,
        faces: bool,
    }

    impl PoseBuffers for RowWorld {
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

    impl AnimationEvaluator for RowWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PosedModelDrawing for RowWorld {
        type Skeleton = ();
        fn build_bone_matrices_with_overrides(&mut self, _: i16, _: (), _: ()) {
            unreachable!()
        }
        fn build_bone_matrices(&mut self, _: i16, _: (), _: ()) {
            unreachable!()
        }
    }

    impl ControllerTiming for RowWorld {
        fn frame_delta(&mut self) -> f32 {
            unreachable!()
        }
        fn intro_sync_delta(&mut self) -> f32 {
            unreachable!()
        }
    }

    impl EngineWorld for RowWorld {
        fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
            unreachable!()
        }
        fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
            unreachable!()
        }
        fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
            unreachable!()
        }
        fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
            unreachable!()
        }
        fn frame_time(&self) -> &bt_core::time::FrameTime {
            unreachable!()
        }
        fn frame_counter(&self) -> &bt_core::time::FrameCounter {
            unreachable!()
        }
        fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
            unreachable!()
        }
        fn pose_cache_mut(&mut self) -> &mut bt_render::animation::pose_cache::PoseCache {
            unreachable!()
        }
        fn animation_settings(&self) -> &bt_assets::anim::AnimationSettings {
            unreachable!()
        }
        fn model_points(
            &self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> &bt_render::model::points::ModelPoints {
            unreachable!()
        }
        fn add_model_points(
            &mut self,
            _: bt_render::model::points::ModelPoints,
        ) -> bt_render::model::settings::ModelPointsHandle {
            unreachable!()
        }
        fn remove_model_points(
            &mut self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> bt_render::model::points::ModelPoints {
            unreachable!()
        }
        fn input(&self) -> &bt_input::controller::InputState {
            unreachable!()
        }
        fn rumble_mut(&mut self) -> &mut bt_input::controller::Rumble {
            unreachable!()
        }
        fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
            unreachable!()
        }
        fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
            unreachable!()
        }
        fn age_pose_buffers(&mut self) {
            unreachable!()
        }
        fn release_pose_buffers(&mut self) {
            unreachable!()
        }
    }

    impl PlayersState for RowWorld {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl InterruptServices for RowWorld {
        fn answer_death_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
    }

    impl TrexLargeServices for RowWorld {
        fn set_zoom_scales(&mut self, _: PlayerSlot, _: f32, _: f32) {
            unreachable!()
        }
        fn step_variant_at_frame(&mut self, _: PlayerSlot, _: f32, _: i8) {
            unreachable!()
        }
        fn settle_steps(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_shake_at(&mut self, _: ShakeAxis, _: f32, _: f32, _: &Vec3) -> ShakeRef {
            unreachable!()
        }
        fn set_shake_decay(&mut self, _: ShakeRef, _: f32) {
            unreachable!()
        }
        fn bone_overrides(&mut self, _: PlayerSlot) -> Option<BoneOverridesRef> {
            unreachable!()
        }
        fn set_bone_override_weight(&mut self, _: BoneOverridesRef, _: f32) {
            unreachable!()
        }
        fn rotate_bone(&mut self, _: BoneOverridesRef, _: u8, _: f32, _: Vec3) {
            unreachable!()
        }
    }

    impl TrexServices for RowWorld {
        fn button_pressed(&mut self, _: PlayerSlot, button: ControllerButton) -> bool {
            match button {
                ControllerButton::A => unreachable!(),
                ControllerButton::B => unreachable!(),
                _ => unreachable!(),
            }
        }
        fn button_released(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
            unreachable!()
        }
        fn button_just_released(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
            unreachable!()
        }
        fn ability_learned(&mut self, _: AbilityId) -> bool {
            unreachable!()
        }
        fn set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
            unreachable!()
        }
        fn set_modes(
            &mut self,
            _: PlayerSlot,
            _: PlayerAnimUpdateMode,
            _: YawUpdateMode,
            _: TurnMode,
            _: PlayerPhysicsMode,
        ) {
            unreachable!()
        }
        fn align_to_floor(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn about_to_land(&mut self, _: PlayerSlot, _: i32) -> bool {
            unreachable!()
        }
        fn first_person_requested(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn request_drone(&mut self, _: PlayerSlot, _: DroneRequest<'_>) -> PlayerStateId {
            unreachable!()
        }
        fn answer_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_enter(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_update(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_exit(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_rest(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn enter_rest(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn update_rest(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn state_after_rest(&mut self, _: PlayerSlot) -> PlayerStateId {
            unreachable!()
        }
        fn start_death_with_camera(&mut self, _: PlayerSlot, _: f32, _: f32, _: f32, _: f32) {
            unreachable!()
        }
        fn update_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_knockback(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn end_knockback(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn knockback_done(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn play_knockback_animation(&mut self, _: PlayerSlot, _: i32, _: f32) {
            unreachable!()
        }
        fn play_voice_with_volume(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_voice_random(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32, _: i32) {
            unreachable!()
        }
        fn play_sound_random_pitch(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_random_cry(&mut self, _: PlayerSlot, _: f32) {
            unreachable!()
        }
        fn play_death_cry_low(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn reset_gravity(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn rumble(&mut self, _: PlayerSlot, _: RumbleRequest) {
            unreachable!()
        }
        fn puff_low(&mut self, _: PlayerSlot, _: f32, _: f32) {
            unreachable!()
        }
        fn puff_cycle(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_source(
            &mut self,
            _: PlayerSlot,
            _: Option<SourceId>,
            _: SoundScriptRef,
        ) -> SourceId {
            unreachable!()
        }
        fn finish_source(&mut self, _: SourceId) {
            unreachable!()
        }
        fn set_source_volume(&mut self, _: SourceId, _: u32) {
            unreachable!()
        }
        fn source_volume(&mut self, _: SourceId) -> i16 {
            unreachable!()
        }
        fn step_at_frame(&mut self, _: PlayerSlot, _: f32, _: i8) {
            unreachable!()
        }
        fn refresh_footsteps(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn open_eyes(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_idle_sequence(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn stop_sequence(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn in_cutscene(&mut self) -> bool {
            unreachable!()
        }
        fn send_message_around(&mut self, _: &Vec3, _: Message, _: i32) -> i32 {
            unreachable!()
        }
        fn faces_away_from(&mut self, _: PlayerSlot, _: &Vec3, _: f32) -> bool {
            self.faces
        }
        fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
    }

    /// A state's getter hands out the four hooks in the order of the scripts.
    fn is_row(
        getter: fn(StateScript) -> Option<StateHook<RowWorld>>,
        hooks: [StateHook<RowWorld>; 4],
    ) {
        for (script, hook) in [
            StateScript::Exit,
            StateScript::Enter,
            StateScript::Update,
            StateScript::Interrupt,
        ]
        .into_iter()
        .zip(hooks)
        {
            let got = getter(script).expect("a hook for every script");
            assert!(got as usize == hook as usize, "{script:?}");
        }
    }

    #[test]
    fn the_small_forms_rows_name_their_own_hooks() {
        is_row(
            small::landing_hook::<RowWorld>,
            [
                small::landing_exit::<RowWorld>,
                small::landing_enter::<RowWorld>,
                small::landing_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::death_hook::<RowWorld>,
            [
                small::death_exit::<RowWorld>,
                small::death_enter::<RowWorld>,
                small::death_update::<RowWorld>,
                death_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::drone_hook::<RowWorld>,
            [
                small::drone_exit::<RowWorld>,
                small::drone_enter::<RowWorld>,
                small::drone_update::<RowWorld>,
                drone_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::fall_hook::<RowWorld>,
            [
                small::fall_exit::<RowWorld>,
                small::fall_enter::<RowWorld>,
                small::fall_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::jump_hook::<RowWorld>,
            [
                small::jump_exit::<RowWorld>,
                small::jump_enter::<RowWorld>,
                small::jump_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::flinch_hook::<RowWorld>,
            [
                small::flinch_exit::<RowWorld>,
                small::flinch_enter::<RowWorld>,
                small::flinch_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::knockback_hook::<RowWorld>,
            [
                small::knockback_exit::<RowWorld>,
                small::knockback_enter::<RowWorld>,
                small::knockback_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::rest_hook::<RowWorld>,
            [
                small::rest_exit::<RowWorld>,
                small::rest_enter::<RowWorld>,
                small::rest_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::roar_hook::<RowWorld>,
            [
                small::roar_exit::<RowWorld>,
                small::roar_enter::<RowWorld>,
                small::roar_update::<RowWorld>,
                small::roar_interrupt::<RowWorld>,
            ],
        );
        is_row(
            small::run_hook::<RowWorld>,
            [
                small::run_exit::<RowWorld>,
                small::run_enter::<RowWorld>,
                small::run_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::idle_hook::<RowWorld>,
            [
                small::idle_exit::<RowWorld>,
                small::idle_enter::<RowWorld>,
                small::idle_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            small::walk_hook::<RowWorld>,
            [
                small::walk_exit::<RowWorld>,
                small::walk_enter::<RowWorld>,
                small::walk_update::<RowWorld>,
                small::answer_interrupt_hook::<RowWorld>,
            ],
        );
    }

    #[test]
    fn the_large_forms_rows_name_their_own_hooks() {
        is_row(
            large::landing_hook::<RowWorld>,
            [
                large::landing_exit::<RowWorld>,
                large::landing_enter::<RowWorld>,
                large::landing_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::death_hook::<RowWorld>,
            [
                large::death_exit::<RowWorld>,
                large::death_enter::<RowWorld>,
                large::death_update::<RowWorld>,
                death_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::drone_hook::<RowWorld>,
            [
                large::drone_exit::<RowWorld>,
                large::drone_enter::<RowWorld>,
                large::drone_update::<RowWorld>,
                large::drone_answer_hook::<RowWorld>,
            ],
        );
        is_row(
            large::fall_hook::<RowWorld>,
            [
                large::fall_exit::<RowWorld>,
                large::fall_enter::<RowWorld>,
                large::fall_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::jump_hook::<RowWorld>,
            [
                large::jump_exit::<RowWorld>,
                large::jump_enter::<RowWorld>,
                large::jump_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::flinch_hook::<RowWorld>,
            [
                large::flinch_exit::<RowWorld>,
                large::flinch_enter::<RowWorld>,
                large::flinch_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::knockback_hook::<RowWorld>,
            [
                large::knockback_exit::<RowWorld>,
                large::knockback_enter::<RowWorld>,
                large::knockback_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::rest_hook::<RowWorld>,
            [
                large::rest_exit::<RowWorld>,
                large::rest_enter::<RowWorld>,
                large::rest_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::roar_hook::<RowWorld>,
            [
                large::roar_exit::<RowWorld>,
                large::roar_enter::<RowWorld>,
                large::roar_update::<RowWorld>,
                large::roar_interrupt::<RowWorld>,
            ],
        );
        is_row(
            large::run_hook::<RowWorld>,
            [
                large::run_exit::<RowWorld>,
                large::run_enter::<RowWorld>,
                large::run_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::idle_hook::<RowWorld>,
            [
                large::idle_exit::<RowWorld>,
                large::idle_enter::<RowWorld>,
                large::idle_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
        is_row(
            large::walk_hook::<RowWorld>,
            [
                large::walk_exit::<RowWorld>,
                large::walk_enter::<RowWorld>,
                large::walk_update::<RowWorld>,
                large::answer_interrupt_hook::<RowWorld>,
            ],
        );
    }

    fn world_with_player(faces: bool) -> RowWorld {
        let mut world = RowWorld {
            players: Players::new(),
            faces,
        };
        world.players.slots[0] = Some(Box::new(crate::actors::player::Player::new(PlayerSlot(0))));
        world
    }

    #[test]
    fn the_roar_reaches_with_the_forms_own_reach() {
        let slot = PlayerSlot(0);
        let between_large = Vec3::new(1000.0, 0.0, 0.0);
        let near_large = Vec3::new(300.0, 0.0, 0.0);
        // Between the large reaches the cone decides; beyond the small far reach nothing does.
        assert!(large::roar_reaches(
            &mut world_with_player(true),
            slot,
            &between_large
        ));
        assert!(!large::roar_reaches(
            &mut world_with_player(false),
            slot,
            &between_large
        ));
        assert!(!small::roar_reaches(
            &mut world_with_player(true),
            slot,
            &between_large
        ));
        // Within the large near reach it reaches, between the small ones the cone decides.
        assert!(large::roar_reaches(
            &mut world_with_player(false),
            slot,
            &near_large
        ));
        assert!(!small::roar_reaches(
            &mut world_with_player(false),
            slot,
            &near_large
        ));
        assert!(small::roar_reaches(
            &mut world_with_player(true),
            slot,
            &near_large
        ));
    }
}
