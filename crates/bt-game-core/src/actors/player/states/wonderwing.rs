//! `actors::player::states::wonderwing` (TU `bs/bwhirl.c`, overlay `bsbwhirl`): the wonderwing, Kazooie's
//! golden-feather invulnerability. Seven states (start 0x1A, idle 0x1B, walk 0x1C, jump 0x1D, end 0x1E,
//! drone 0xA4, rest 0xA5), each as `<state>_enter`, `_update`, `_exit` and the state table's getter
//! `<state>_hook`. The player spends one golden feather every two seconds, carries a light that follows
//! the model and throws sparkles; damage interrupts are answered "taken" and ignored. The family has an
//! exit session ([`leave_wonderwing_session`]: the six states 0x1B to 0x1E, 0xA4 and 0xA5 keep it, the
//! start 0x1A does not, as the original's list), no enter session and no memory of its own.
//!
//! The scratch words and floats pass between the states: word 0 is the jump's phase, word 1 the light's
//! 1-based id (0 none; cleared by the start alone), float 0 the feather timer and float 1 the sparkle
//! angle in degrees.
//!
//! The states run over the trot's bound ([`TalonTrotBounds`], whose services are the player's controls,
//! the state machine and the footsteps), the trot's situation services (the shared drone and rest states)
//! and [`WonderwingServices`]: one method per original callee that is another owner's code (the light
//! list, the emitters, the music, the item spending, the feather, the model's aim offset). The two ROM
//! tables of the overlay (the light's colour, 12 bytes; the sparkles' particle script, 60 bytes) belong to
//! the concrete world: the methods that use them name them in their documentation.
//!
//! Equivalence decisions:
//! - The calls without arguments (`func_80800200_bsbwhirl()`, `_bsdrone_entrypoint_0()`,
//!   `baphysics_reset_gravity()`, `func_8080017C_bsbwhirl()` and the like) pass the player still in `$a0`:
//!   the port passes it. `func_8080017C_bsbwhirl` and `func_80800200_bsbwhirl` are K&R definitions.
//! - The light's fade passes the duration 0.25 as the bits `0x3E800000` of an `int` and the light twice
//!   (the callee reads one); the port passes the float and the light once. The fade's result, always 0,
//!   becomes the light's word again (`None`).
//! - `bsbwhirl_entrypoint_28` is `func_80800EA0_bsbwhirl` with the handler `func_80099B94`, the only one
//!   passed: one hook, [`wonderwing_interrupt`].
//! - Glitch candidates: the sparkle box's four float-to-int conversions stop the game on NaN or a value
//!   beyond `i32` (the panic of `truncate_to_i32`); the halfwords the box keeps wrap as the original's.

use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::talon_trot::{TalonTrotBounds, TalonTrotSituations};
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerIntentId, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::lerp;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, add_assign, add_assign_xz_direction, set_xz_direction_keep_y};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::{Direction, PlaybackType};
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The button whose release ends the wonderwing (Z).
const WHIRL_BUTTON: ControllerButton = ControllerButton::Z;
/// The jump button (A).
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The state of the water (row 0x2D), the swim the stick-and-button decision falls back to.
const SWIM_STATE: PlayerStateId = PlayerStateId(0x2D);
/// The state of the water's landing (row 0x4C), which overrides the swim.
const WATER_LANDING_STATE: PlayerStateId = PlayerStateId(0x4C);
/// The grip grab (row 0xA8).
const GRIP_GRAB_STATE: PlayerStateId = PlayerStateId(0xA8);
/// The standing state (row 1).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
/// The music track of the wonderwing.
const WONDERWING_TRACK: i32 = 0x0D;
/// The item a feather is (golden feathers).
const GOLDEN_FEATHER: i32 = 0x47;
/// The interrupts the wonderwing answers "taken" and ignores (the damage codes).
const DAMAGE_INTERRUPTS: [InterruptId; 6] = [
    InterruptId(0x1F),
    InterruptId(0x20),
    InterruptId(0x21),
    InterruptId(0x4E),
    InterruptId(0x51),
    InterruptId(0x52),
];
/// The states that keep the wonderwing's session on leaving (the start, 0x1A, is not among them).
const WONDERWING_STATES: [PlayerStateId; 6] = [
    PlayerStateId::WONDERWING_IDLE,
    PlayerStateId::WONDERWING_WALK,
    PlayerStateId::WONDERWING_JUMP,
    PlayerStateId::WONDERWING_END,
    PlayerStateId::WONDERWING_DRONE,
    PlayerStateId::WONDERWING_REST,
];

impl PlayerStateId {
    /// The wonderwing's start (row 0x1A).
    pub const WONDERWING_START: Self = Self(0x1A);
    /// The wonderwing's idle (row 0x1B).
    pub const WONDERWING_IDLE: Self = Self(0x1B);
    /// The wonderwing's walk (row 0x1C).
    pub const WONDERWING_WALK: Self = Self(0x1C);
    /// The wonderwing's jump (row 0x1D).
    pub const WONDERWING_JUMP: Self = Self(0x1D);
    /// The wonderwing's end (row 0x1E).
    pub const WONDERWING_END: Self = Self(0x1E);
    /// The wonderwing's drone (row 0xA4).
    pub const WONDERWING_DRONE: Self = Self(0xA4);
    /// The wonderwing's rest (row 0xA5).
    pub const WONDERWING_REST: Self = Self(0xA5);
}

/// What the wonderwing asks of other owners' code: one method per original callee (the verification
/// adapter answers each by a stub at the callee's address). A narrow trait of this unit (note 12).
pub trait WonderwingServices {
    /// `func_800BF8E4`. The map's light state; above 0 the map has lights.
    fn map_light_state(&mut self) -> i32;
    /// `func_800C8A98`. Allocates a light of the light list.
    fn allocate_light(&mut self) -> LightId;
    /// `func_800C8E54`. The light's inner and outer radius.
    fn set_light_radii(&mut self, light: LightId, inner: f32, outer: f32);
    /// `func_800C8F64`. The light's flags.
    fn set_light_flags(&mut self, light: LightId, flags: i32);
    /// `func_800C8E84` over the overlay's colour table (`D_80800F50_bsbwhirl`, three words of ROM data: the
    /// concrete world names it). The light's colour.
    fn set_light_color(&mut self, light: LightId);
    /// `func_800C8CB8`. The light's position.
    fn set_light_position(&mut self, light: LightId, position: &Vec3);
    /// `_chlightfader_entrypoint_1`. Fades a light out through a helper actor; its result is the light's
    /// word afterwards (always 0).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `func_80092B8C`. The centre of the model's bounds and its radius.
    fn aim_offset(&mut self, player: PlayerSlot) -> (Vec3, f32);
    /// `func_80092BE8`. The yaw the model is drawn at.
    fn drawn_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_800B5BE4`. The emitter of a slot of the shared emitters.
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BABB8` over the overlay's sparkle script (`D_80800F5C_bsbwhirl`, 60 bytes of ROM data: the
    /// concrete world names it): runs the script on the emitter at a point, at scale 1.
    fn run_sparkle_script(&mut self, emitter: EmitterId, point: &Vec3);
    /// `func_800BA930`. The box of the velocities of the emitter's particles; the original passes the
    /// minimum as halfwords and the maximum as words, of which the emitter keeps the low halfwords.
    fn set_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i32; 3]);
    /// `func_800BA22C`. Spawns particles of the emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800FC660`. Starts a music track (at its own volume).
    fn start_track(&mut self, track: i32);
    /// `func_800FC74C`. Stops a music track.
    fn stop_track(&mut self, track: i32);
    /// `func_800FCAE0`. Fades a music track to a volume in a number of steps.
    fn fade_track(&mut self, track: i32, volume: i32, steps: i32);
    /// `_suinv_entrypoint_0`. Spends an amount of an item for a state machine of a kind: stores the success
    /// state or, with too little of the item, the failure state (-1 stores nothing).
    fn spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32);
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `_chusefeather_entrypoint_1`. Spends a feather of a kind (0 red, else golden) for the player of a
    /// slot.
    fn use_feather(&mut self, slot: PlayerSlot, kind: i32);
    /// `func_8009D7A4`. The sound of the hop cycle at a pitch between two.
    fn play_hop_cycle(&mut self, player: PlayerSlot, pitch_min: f32, pitch_max: f32);
    /// `func_8008E148`. Whether the player slides on a slope it cannot hold.
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DA24`. Whether the player can grip a ledge.
    fn can_grip_grab(&mut self, player: PlayerSlot) -> bool;
}

/// The bound of the wonderwing's states: the trot's own bound (the controls, the state machine and the
/// footsteps), its situational services (the shared drone and rest states) and the wonderwing's.
pub trait WonderwingBounds: TalonTrotBounds + TalonTrotSituations + WonderwingServices {}

impl<W> WonderwingBounds for W where W: TalonTrotBounds + TalonTrotSituations + WonderwingServices {}

// ================================================================ the scratch

/// The jump's phase (word 0).
fn wonderwing_jump_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

fn set_wonderwing_jump_phase(scratch: &mut StateScratch, phase: u32) {
    scratch.words[0] = phase;
}

/// The light (word 1: its 1-based id, 0 none).
fn wonderwing_light(scratch: &StateScratch) -> Option<LightId> {
    match scratch.words[1] {
        0 => None,
        id => Some(LightId(id as i32)),
    }
}

fn set_wonderwing_light(scratch: &mut StateScratch, light: Option<LightId>) {
    scratch.words[1] = light.map_or(0, |light| light.0 as u32);
}

/// The feather timer in seconds (float 0).
fn wonderwing_feather_timer(scratch: &StateScratch) -> f32 {
    scratch.floats[0]
}

fn set_wonderwing_feather_timer(scratch: &mut StateScratch, seconds: f32) {
    scratch.floats[0] = seconds;
}

/// The sparkle angle in degrees (float 1).
fn wonderwing_sparkle_angle(scratch: &StateScratch) -> f32 {
    scratch.floats[1]
}

fn set_wonderwing_sparkle_angle(scratch: &mut StateScratch, degrees: f32) {
    scratch.floats[1] = degrees;
}

// ============================================================ the helpers

/// Clears the light (`func_80800000_bsbwhirl`): the start does it alone.
#[doc(alias = "func_80800000_bsbwhirl")]
pub fn clear_wonderwing_light(scratch: &mut StateScratch) {
    set_wonderwing_light(scratch, None);
}

/// Keeps the light with the player (`func_80800008_bsbwhirl`): on a map with lights the light is made on
/// the first call (radii 80 and 350, flags 11, the overlay's colour) and put at the model's centre, moved
/// forward by its radius along the drawn yaw and up by it.
#[doc(alias = "func_80800008_bsbwhirl")]
pub fn update_wonderwing_light<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    if world.map_light_state() <= 0 {
        return;
    }
    let light = match wonderwing_light(&world.player(player).scratch) {
        Some(light) => light,
        None => {
            let light = world.allocate_light();
            set_wonderwing_light(&mut world.player_mut(player).scratch, Some(light));
            world.set_light_radii(light, 80.0, 350.0);
            world.set_light_flags(light, 11);
            world.set_light_color(light);
            light
        }
    };
    let (offset, height) = world.aim_offset(player);
    let mut point = world.position(player);
    add_assign(&mut point, &offset);
    let yaw = world.drawn_yaw(player);
    add_assign_xz_direction(&mut point, yaw, height);
    point.y += height;
    world.set_light_position(light, &point);
}

/// Fades the light out (`func_808000D8_bsbwhirl`): when there is a light, a fade of a quarter second;
/// the light's word becomes what the fade answers (0).
#[doc(alias = "func_808000D8_bsbwhirl")]
pub fn fade_wonderwing_light<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(light) = wonderwing_light(&world.player(player).scratch) {
        let word = world.fade_out_light(light, 0.25, 2);
        let light = (word != 0).then_some(LightId(word));
        set_wonderwing_light(&mut world.player_mut(player).scratch, light);
    }
}

/// The speed the stick asks for (`func_80800114_bsbwhirl`): 0 in the dead zone, else the zone's position
/// from 80 to 425.
#[doc(alias = "func_80800114_bsbwhirl")]
pub fn apply_wonderwing_speed<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).stick.zone_position();
    if world.player(player).stick.zone() == StickZone::Dead {
        world.player_mut(player).physics.set_target_speed(0.0);
    } else {
        let speed = lerp(position, 80.0, 425.0);
        world.player_mut(player).physics.set_target_speed(speed);
    }
}

/// The end of a wonderwing state (`func_8080017C_bsbwhirl`, K&R): unless the state after is one of the
/// six that keep the session, the stick's zones, the face, the music and the light are put back; the
/// animation's update mode is set to the normal in any case.
#[doc(alias = "func_8080017C_bsbwhirl")]
pub fn leave_wonderwing_session<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.player(player).state.next();
    if !WONDERWING_STATES.contains(&next) {
        let block = world.player_mut(player);
        block.stick.reset_zones();
        block.appearance.set_expression(0);
        world.stop_track(WONDERWING_TRACK);
        fade_wonderwing_light(world, player);
    }
    world
        .player_mut(player)
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
}

/// Throws the sparkles (`func_80800200_bsbwhirl`, K&R): the sparkle script at a point 48 in front of the
/// player on the shared emitter 0x0E; the box of the velocities of the particles is a quarter turn wide
/// around the turning sparkle angle at 250, carried by the player's velocity; two particles are spawned
/// and the angle moves on 45 degrees.
///
/// The box is made of the four conversions `truncate_to_i32` (each stops the game on NaN or a value
/// beyond `i32`); the minimum goes through `i16` as the original's call does, the maximum as a word.
#[doc(alias = "func_80800200_bsbwhirl")]
pub fn throw_sparkles<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut point = world.position(player);
    let mut offset = Vec3::ZERO;
    set_xz_direction_keep_y(&mut offset, world.player(player).yaw.get(), 48.0);
    offset.y = 0.0;
    add_assign(&mut point, &offset);
    let emitter = world.slot_emitter(0x0E);
    world.run_sparkle_script(emitter, &point);
    let velocity = world.player(player).physics.velocity();
    let angle = wonderwing_sparkle_angle(&world.player(player).scratch);
    let mut min = Vec3::ZERO;
    let mut max = Vec3::ZERO;
    set_xz_direction_keep_y(&mut min, angle, 250.0);
    set_xz_direction_keep_y(&mut max, angle + 45.0, 250.0);
    min.y = 0.0;
    max.y = 0.0;
    add_assign(&mut min, &velocity);
    add_assign(&mut max, &velocity);
    if max.x < min.x {
        std::mem::swap(&mut max.x, &mut min.x);
    }
    if max.z < min.z {
        std::mem::swap(&mut max.z, &mut min.z);
    }
    set_wonderwing_sparkle_angle(
        &mut world.player_mut(player).scratch,
        normalize_degrees(angle + 45.0),
    );
    let min_x = truncate_to_i32(min.x) as i16;
    let min_z = truncate_to_i32(min.z) as i16;
    let max_x = truncate_to_i32(max.x);
    let max_z = truncate_to_i32(max.z);
    world.set_velocity_box(emitter, [min_x, 250, min_z], [max_x, 250, max_z]);
    world.spawn_particles(emitter, 2);
}

/// The state the stick and the buttons ask for (`func_808003A8_bsbwhirl`): the walk when the stick is
/// pushed, the end when Z is released, the jump on A with the player stable, the swim in water (each
/// overriding the one before); `next` when nothing applies.
#[doc(alias = "func_808003A8_bsbwhirl")]
pub fn wonderwing_next_state<W: WonderwingBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut state = next;
    if world.player(player).stick.zone() != StickZone::Dead {
        state = PlayerStateId::WONDERWING_WALK;
    }
    if world.button_released(player, WHIRL_BUTTON) {
        state = PlayerStateId::WONDERWING_END;
    }
    if world.button_pressed(player, JUMP_BUTTON) && world.is_stable(player) {
        state = PlayerStateId::WONDERWING_JUMP;
    }
    if world.in_water(player) {
        state = SWIM_STATE;
    }
    state
}

/// Spends a feather every two seconds (`func_80800430_bsbwhirl`): the timer counts the frame time; past 2
/// it restarts and a golden feather is spent through `next` (the failure state is the end 0x1E, success
/// leaves it); unless the spending failed, a voice sounds and the feather is used.
#[doc(alias = "func_80800430_bsbwhirl")]
pub fn spend_wonderwing_feather<W: WonderwingBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: &mut PlayerStateId,
) {
    let delta = world.frame_time().delta();
    let timer = wonderwing_feather_timer(&world.player(player).scratch) + delta;
    set_wonderwing_feather_timer(&mut world.player_mut(player).scratch, timer);
    if timer > 2.0 {
        set_wonderwing_feather_timer(&mut world.player_mut(player).scratch, 0.0);
        world.spend_item(
            &mut next.0,
            PlayerStateId::WONDERWING_END.0,
            -1,
            GOLDEN_FEATHER,
            1,
        );
        if *next != PlayerStateId::WONDERWING_END {
            world.play_voice_with_volume(player, 0x3E9, 0.8, 0x6D60);
            let slot = world.player(player).slot;
            world.use_feather(slot, 1);
        }
    }
}

/// The row of a state of the table: the exit, the enter, the update and the interrupt hook.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(exit),
        StateScript::Enter => Some(enter),
        StateScript::Update => Some(update),
        StateScript::Interrupt => Some(interrupt),
    }
}

/// The camera's rotation right on or off (the start switches it off, its update and exit on again).
fn enable_camera_rotation<W: WonderwingBounds>(world: &mut W, player: PlayerSlot, on: bool) {
    world
        .player_mut(player)
        .action_input
        .enable(PlayerIntentId::ROTATE_CAMERA_RIGHT, on);
}

// ================================================================== the start (0x1A)

/// The start's enter (`bsbwhirl_entrypoint_0`): the start animation once, the modes, the speed 0, the stick's
/// zones, the face, the timers 0, the music, no light, the squawk and the camera's rotation right off.
#[doc(alias = "bsbwhirl_entrypoint_0")]
pub fn wonderwing_start_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, 0x22, 0.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    block.appearance.set_expression(1);
    set_wonderwing_sparkle_angle(&mut block.scratch, 0.0);
    set_wonderwing_feather_timer(&mut block.scratch, 0.0);
    world.start_track(WONDERWING_TRACK);
    clear_wonderwing_light(&mut world.player_mut(player).scratch);
    world.play_squawk(player);
    enable_camera_rotation(world, player, false);
}

/// The start's update (`bsbwhirl_entrypoint_1`): the camera's rotation on again; the idle once the animation
/// has stopped; the light.
#[doc(alias = "bsbwhirl_entrypoint_1")]
pub fn wonderwing_start_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    enable_camera_rotation(world, player, true);
    if world.player(player).animation.controller().is_stopped() {
        next = PlayerStateId::WONDERWING_IDLE;
    }
    update_wonderwing_light(world, player);
    world.set_state(player, next);
}

/// The start's exit (`bsbwhirl_entrypoint_2`): the camera's rotation on again and the session's end.
#[doc(alias = "bsbwhirl_entrypoint_2")]
pub fn wonderwing_start_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    enable_camera_rotation(world, player, true);
    leave_wonderwing_session(world, player);
}

/// The start's row of the state table (`bsbwhirl_entrypoint_3`).
#[doc(alias = "bsbwhirl_entrypoint_3")]
pub fn wonderwing_start_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_start_exit,
        wonderwing_start_enter,
        wonderwing_start_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the idle (0x1B)

/// The idle's enter (`bsbwhirl_entrypoint_4`): the standing loop, the modes and the speed 0.
#[doc(alias = "bsbwhirl_entrypoint_4")]
pub fn wonderwing_idle_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, 0x23, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The idle's update (`bsbwhirl_entrypoint_5`): the sparkles, the buttons' decision, the feather, the
/// light, the drone's slide on a slip and the water's landing (each overriding the one before).
#[doc(alias = "bsbwhirl_entrypoint_5")]
pub fn wonderwing_idle_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    throw_sparkles(world, player);
    let mut next = wonderwing_next_state(world, player, PlayerStateId::NONE);
    spend_wonderwing_feather(world, player, &mut next);
    update_wonderwing_light(world, player);
    if world.slip_requested(player) {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.in_water(player) {
        next = WATER_LANDING_STATE;
    }
    world.set_state(player, next);
}

/// The idle's exit (`bsbwhirl_entrypoint_6`, K&R).
#[doc(alias = "bsbwhirl_entrypoint_6")]
pub fn wonderwing_idle_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    leave_wonderwing_session(world, player);
}

/// The idle's row (`bsbwhirl_entrypoint_7`).
#[doc(alias = "bsbwhirl_entrypoint_7")]
pub fn wonderwing_idle_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_idle_exit,
        wonderwing_idle_enter,
        wonderwing_idle_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the walk (0x1C)

/// The walk's enter (`bsbwhirl_entrypoint_8`): the walking loop, the animation's speed range and the modes.
#[doc(alias = "bsbwhirl_entrypoint_8")]
pub fn wonderwing_walk_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block.animation.play_loop_smooth(&settings, 0x11, 0.53);
    block.animation.set_speed_range(80.0, 425.0, 0.56, 0.4);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
}

/// The walk's update (`bsbwhirl_entrypoint_9`): the sparkles, the footsteps at 0.47 and 0.97 of the
/// animation, the stick's speed; the idle when the stick rests and the player is slow; the end when Z is
/// released; the jump on A with the player stable; the water's landing; the feather; the light; the
/// drone's slide on a slip (each overriding the one before).
#[doc(alias = "bsbwhirl_entrypoint_9")]
pub fn wonderwing_walk_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    throw_sparkles(world, player);
    world.step_at_frame(player, 0.47, 4);
    world.step_at_frame(player, 0.97, 3);
    apply_wonderwing_speed(world, player);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = PlayerStateId::WONDERWING_IDLE;
    }
    if world.button_released(player, WHIRL_BUTTON) {
        next = PlayerStateId::WONDERWING_END;
    }
    if world.button_pressed(player, JUMP_BUTTON) && world.is_stable(player) {
        next = PlayerStateId::WONDERWING_JUMP;
    }
    if world.in_water(player) {
        next = WATER_LANDING_STATE;
    }
    spend_wonderwing_feather(world, player, &mut next);
    update_wonderwing_light(world, player);
    if world.slip_requested(player) {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    world.set_state(player, next);
}

/// The walk's exit (`bsbwhirl_entrypoint_10`, K&R).
#[doc(alias = "bsbwhirl_entrypoint_10")]
pub fn wonderwing_walk_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    leave_wonderwing_session(world, player);
}

/// The walk's row (`bsbwhirl_entrypoint_11`).
#[doc(alias = "bsbwhirl_entrypoint_11")]
pub fn wonderwing_walk_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_walk_exit,
        wonderwing_walk_enter,
        wonderwing_walk_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the jump (0x1D)

/// The jump's enter (`bsbwhirl_entrypoint_12`): the jump's animation (the first 0.4495 of it, once, from
/// 0.14), the modes, the heading of the stick, the stick's speed, the take-off of 693.5 under a gravity of
/// -1200, the hop's sound and the phase 0.
#[doc(alias = "bsbwhirl_entrypoint_12")]
pub fn wonderwing_jump_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(0x1B);
    controller.set_duration(0.8);
    controller.set_transition_duration(0.134);
    controller.set_start(0.14);
    controller.set_subrange(0.0, 0.4495);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_wonderwing_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(693.5);
    block.physics.set_gravity(-1200.0);
    world.play_hop_cycle(player, 0.91, 1.09);
    set_wonderwing_jump_phase(&mut world.player_mut(player).scratch, 0);
}

/// The jump's update (`bsbwhirl_entrypoint_13`): the sparkles, the stick's speed, the gravity let go with
/// the button on the way up; the phases (0 waits for the landing's height and slows the animation's end, 1
/// for the floor, 2 for the animation's end and then the buttons' decision); the feather, the light, the
/// grip grab and the water's landing (each overriding the one before).
#[doc(alias = "bsbwhirl_entrypoint_13")]
pub fn wonderwing_jump_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    throw_sparkles(world, player);
    apply_wonderwing_speed(world, player);
    let velocity = world.player(player).physics.velocity();
    if world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0 {
        world.reset_gravity(player);
    }
    match wonderwing_jump_phase(&world.player(player).scratch) {
        0 => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                let controller = block.animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_duration(0.8);
                controller.set_playback_type(PlaybackType::Once);
                set_wonderwing_jump_phase(&mut block.scratch, 1);
            }
        }
        1 => {
            if world.in_water(player) {
                next = SWIM_STATE;
            }
            if world.is_stable(player) {
                set_wonderwing_jump_phase(&mut world.player_mut(player).scratch, 2);
                world.refresh_footsteps(player);
            }
        }
        2 => {
            if world.player(player).animation.controller().is_stopped() {
                next = PlayerStateId::WONDERWING_IDLE;
            }
            next = wonderwing_next_state(world, player, next);
        }
        _ => {}
    }
    spend_wonderwing_feather(world, player, &mut next);
    update_wonderwing_light(world, player);
    if world.can_grip_grab(player) {
        next = GRIP_GRAB_STATE;
    }
    if world.in_water(player) {
        next = WATER_LANDING_STATE;
    }
    world.set_state(player, next);
}

/// The jump's exit (`bsbwhirl_entrypoint_14`, K&R): the gravity back to the default, the session's end.
#[doc(alias = "bsbwhirl_entrypoint_14")]
pub fn wonderwing_jump_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_wonderwing_session(world, player);
}

/// The jump's row (`bsbwhirl_entrypoint_15`).
#[doc(alias = "bsbwhirl_entrypoint_15")]
pub fn wonderwing_jump_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_jump_exit,
        wonderwing_jump_enter,
        wonderwing_jump_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the end (0x1E)

/// The end's enter (`bsbwhirl_entrypoint_16`): the ending animation once (without the smooth transition,
/// the direction 0), the animation's update mode, the turn mode, the speed 0 and the music's fade out.
#[doc(alias = "bsbwhirl_entrypoint_16")]
pub fn wonderwing_end_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_direction(Direction::Backward);
    controller.set_animation_index(0x22);
    controller.set_duration(0.5);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    block
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.turn_control.set_mode(TurnMode(2));
    block.physics.set_target_speed(0.0);
    world.fade_track(WONDERWING_TRACK, 0, 4000);
}

/// The end's update (`bsbwhirl_entrypoint_17`): the standing state once the animation has stopped; the
/// light.
#[doc(alias = "bsbwhirl_entrypoint_17")]
pub fn wonderwing_end_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.controller().is_stopped() {
        next = STAND_STATE;
    }
    update_wonderwing_light(world, player);
    world.set_state(player, next);
}

/// The end's exit (`bsbwhirl_entrypoint_18`, K&R).
#[doc(alias = "bsbwhirl_entrypoint_18")]
pub fn wonderwing_end_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    leave_wonderwing_session(world, player);
}

/// The end's row (`bsbwhirl_entrypoint_19`).
#[doc(alias = "bsbwhirl_entrypoint_19")]
pub fn wonderwing_end_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_end_exit,
        wonderwing_end_enter,
        wonderwing_end_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the drone (0xA4)

/// The drone's enter (`bsbwhirl_entrypoint_20`, K&R): the shared drone's enter.
#[doc(alias = "bsbwhirl_entrypoint_20")]
pub fn wonderwing_drone_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_enter(player);
}

/// The drone's update (`bsbwhirl_entrypoint_21`): the sparkles, the light, the shared drone's update.
#[doc(alias = "bsbwhirl_entrypoint_21")]
pub fn wonderwing_drone_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    throw_sparkles(world, player);
    update_wonderwing_light(world, player);
    world.drone_update(player);
}

/// The drone's exit (`bsbwhirl_entrypoint_22`): the shared drone's exit, then the session's end.
#[doc(alias = "bsbwhirl_entrypoint_22")]
pub fn wonderwing_drone_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_wonderwing_session(world, player);
}

/// The drone's row (`bsbwhirl_entrypoint_23`): the interrupt is the shared drone's
/// ([`wonderwing_drone_interrupt`]).
#[doc(alias = "bsbwhirl_entrypoint_23")]
pub fn wonderwing_drone_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_drone_exit,
        wonderwing_drone_enter,
        wonderwing_drone_update,
        wonderwing_drone_interrupt,
    )
}

/// The drone's interrupt hook: the table's entry is the shared drone's (`_bsdrone_entrypoint_3`).
pub fn wonderwing_drone_interrupt<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

// ================================================================== the rest (0xA5)

/// The rest's exit (`bsbwhirl_entrypoint_24`): the shared rest's end, then the session's.
#[doc(alias = "bsbwhirl_entrypoint_24")]
pub fn wonderwing_rest_exit<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_wonderwing_session(world, player);
}

/// The rest's enter (`bsbwhirl_entrypoint_25`, K&R): the shared rest's start.
#[doc(alias = "bsbwhirl_entrypoint_25")]
pub fn wonderwing_rest_enter<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    world.enter_rest(player);
}

/// The rest's update (`bsbwhirl_entrypoint_26`): the sparkles, the light; the state the shared rest ends
/// in once it is over.
#[doc(alias = "bsbwhirl_entrypoint_26")]
pub fn wonderwing_rest_update<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    throw_sparkles(world, player);
    update_wonderwing_light(world, player);
    if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    world.set_state(player, next);
}

/// The rest's row (`bsbwhirl_entrypoint_27`): the original's table has six words (two trailing zeros); the
/// getter reads the first four.
#[doc(alias = "bsbwhirl_entrypoint_27")]
pub fn wonderwing_rest_hook<W: WonderwingBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wonderwing_rest_exit,
        wonderwing_rest_enter,
        wonderwing_rest_update,
        wonderwing_interrupt,
    )
}

// ================================================================== the interrupt

/// The interrupt of the wonderwing's states (`bsbwhirl_entrypoint_28` with `func_80800EA0_bsbwhirl`, whose
/// handler argument is always `func_80099B94`): the damage codes are answered "taken" and ignored (the
/// wonderwing is invulnerable); any other is answered as a state does.
#[doc(alias = "bsbwhirl_entrypoint_28")]
#[doc(alias = "func_80800EA0_bsbwhirl")]
pub fn wonderwing_interrupt<W: WonderwingBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if DAMAGE_INTERRUPTS.contains(&interrupt) {
        world.player_mut(player).state.set_reply(InterruptReply(1));
        return;
    }
    world.answer_interrupt(player);
}

#[cfg(test)]
mod tests;
