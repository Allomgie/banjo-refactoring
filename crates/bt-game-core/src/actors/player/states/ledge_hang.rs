//! `actors::player::states::ledge_hang` (TU `bs/ledge.c`, overlay `bsledge`): the pair (and Banjo
//! alone) hanging from a ledge. Six states of one session (the state class
//! [`StateClass::LEDGE_HANG`]): the grab (0xA8), the hang (0xA6) with its random fidgets, the shimmy
//! (0xA7) along the ledge by the stick, the pull up (0xAA), Kazooie's attack from the ledge (0xA9)
//! and the rest while hanging (0x18F). The session's start and end switch the collision to the
//! ledge mode, the hit spheres, the camera, the floor tint and the shadow.
//!
//! Equivalence decisions:
//! - The scratch words are views: the shimmy's side (word 0, signed: 1 to the right, -1 to the
//!   left), the fidget (word 1, [`LedgeFidget`]), the fidget's position in its table (word 2) and
//!   the bytes at +0x168 (the countdown to the next sound) and +0x169 (the sound's index).
//! - The three tables (`D_80801340_bsledge` of 3 read `s16`, `D_80801388_bsledge` of 8 read bytes,
//!   `D_80801390_bsledge` of 5 read bytes) are ROM content ([`LedgeTables`], read through
//!   [`LedgeTablesWorld`]; no value is written here). Their read lengths are the code's.
//! - The fidgets' table bytes are stored as the fidget without a check (a value above 4 starts no
//!   animation and is kept, as the original's `switch` has no case for it).
//! - `func_808008D4_bsledge` and `func_80800AC0_bsledge` have identical bodies (the session's end);
//!   they are one item, [`ledge_exit`]. The static `func_80800324_bsledge` is [`reset_fidget_sound`].
//! - The four updates of the hang, the shimmy, the attack and the grab end in the same tests (pull
//!   up, attack, Z, the grip); `ledge_tail` holds the three that share them in this order, the
//!   grab's own order (pull up, shimmy, attack, Z) is written out.
//! - The state tables (`D_80801348_bsledge` to `D_808013A8_bsledge`) are the getters
//!   [`ledge_attack_hook`], [`pull_up_hook`], [`ledge_grab_hook`], [`shimmy_hook`],
//!   [`ledge_hang_hook`] and [`ledge_rest_hook`]; the rest table's two trailing null entries are
//!   never reached (a script is 0 to 3). The interrupt entry of every table is
//!   `func_80099B94` ([`AttackServices::answer_interrupt`]).
//! - The class tests, the collision, the ledge probe, the camera, the floor tint, the shadow, the
//!   rest family and the random numbers are services, one method per original callee
//!   ([`LedgeServices`]; `enter_rest_with` and `update_rest_with` redeclare `_bsrest_entrypoint_15`
//!   and `_bsrest_entrypoint_19`, whose second argument is the target to face: 0 or NULL here).
//!
//! # Panics
//!
//! The pull up's enter panics "ledge: pull-up without a dynamic camera" for a player whose camera
//! has no dynamic camera, where the original reads through NULL (glitch candidate; every player in
//! play has one). A fidget sound's index beyond the read table (3), a table's position beyond its
//! read length and a state beyond the state table panic through the table's own index.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::collision::ledge_grab::LedgeProbe;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateClass,
    StateHook, StateScript, TransformationId, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::components::TargetMode;
use crate::subsystems::camera::dynamic::DynamicMode;
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::{abs_f32, lerp};
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;

/// The fidget of the hang (T1; scratch word 1). Values above 4 are stored without an animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LedgeFidget(pub u32);

impl LedgeFidget {
    /// No fidget (the state's exit).
    pub const NONE: Self = Self(0);
    /// The swing (animation 0x52, 1.8 seconds; the backpack hangs lower).
    pub const SWING: Self = Self(1);
    /// The look around (animation 0x55).
    pub const LOOK: Self = Self(2);
    /// The squawk (animation 0x56, with its cues).
    pub const SQUAWK: Self = Self(3);
    /// The swing while talking (animation 0x52, 2 seconds).
    pub const SWING_TALKING: Self = Self(4);
}

/// The overlay's tables (T2), read from the ROM: the three sounds of the shimmy, and the fidgets
/// the hang goes through for the pair and for Banjo alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LedgeTables {
    /// `D_80801340_bsledge`: 3 read entries.
    pub fidget_sounds: Vec<i16>,
    /// `D_80801388_bsledge`: 8 read entries.
    pub pair_fidgets: Vec<u8>,
    /// `D_80801390_bsledge`: 5 read entries.
    pub banjo_fidgets: Vec<u8>,
}

/// Where the ledge states read their tables.
pub trait LedgeTablesWorld {
    /// The overlay's tables.
    fn ledge_tables(&self) -> &LedgeTables;
}

/// What the ledge states ask of other owners' code beside [`AttackServices`] and [`WalkServices`]
/// (one method per original callee; the verification adapter answers each by a stub at the
/// callee's address).
pub trait LedgeServices {
    /// `func_8009E77C`. Whether the state before the current one is of a class.
    fn previous_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_8009E74C`. Whether the state the player changes to is of a class.
    fn next_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_8008E23C`. Whether the pair is split up.
    fn is_split_up(&mut self, player: PlayerSlot) -> bool;
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the player's view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_800974FC`. The yaw of the direction towards the wall.
    fn ledge_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_80097524`. The state the last ledge probe left.
    fn ledge_probe(&mut self, player: PlayerSlot) -> LedgeProbe;
    /// `func_80097530`. Whether there is room above the ledge for the player.
    fn ledge_room_clear(&mut self, player: PlayerSlot) -> bool;
    /// `func_80096388`. The collision mode.
    fn collision_mode(&mut self, player: PlayerSlot) -> CollisionMode;
    /// `func_800961AC`. Sets the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_800A4DFC`. Puts the player's camera in the state mode of a dynamic mode.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: DynamicMode);
    /// `func_800A4E30`. Clears the forced camera type.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800A4CA8`. The player's dynamic camera; `None` for a player without one.
    fn dynamic_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_801124D0`. Sets the target mode of a dynamic camera.
    fn set_target_mode(&mut self, camera: CameraRef, mode: TargetMode);
    /// `func_800A2018`. The floor tint's mode; -1 goes back to the one before.
    fn set_floor_tint_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80092880`. Switches the model's shadow on or off.
    fn set_shadow_enabled(&mut self, player: PlayerSlot, enabled: i32);
    /// `_batranslate_entrypoint_3`. Sets the root motion's mode.
    fn set_root_motion_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A0D14`. Sets the expression after a delay.
    fn set_expression_after(&mut self, player: PlayerSlot, expression: i32, delay: f32);
    /// `func_8009DEC0`. A voice at a random pitch and volume.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DF58`. A sound on the effect source at the plain volume.
    fn play_effect(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_800A3274`. What the player is at the moment.
    fn transformation(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800DC128`. A random integer between two bounds.
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178`. A random float between two bounds.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `_bsrest_entrypoint_14`. The end of a family's rest state.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_15`. The start of a family's rest state; `face_target` is its second
    /// argument.
    fn enter_rest_with(&mut self, player: PlayerSlot, face_target: bool);
    /// `_bsrest_entrypoint_19`. A frame of a family's rest state; `true` once no control lock is in
    /// force.
    fn update_rest_with(&mut self, player: PlayerSlot, face_target: bool) -> bool;
}

/// The bound of the ledge states' functions.
pub trait LedgeBounds:
    PlayersState + AttackServices + WalkServices + LedgeServices + LedgeTablesWorld
{
}

impl<W> LedgeBounds for W where
    W: PlayersState + AttackServices + WalkServices + LedgeServices + LedgeTablesWorld
{
}

/// The states of the session and the ones they lead to.
const IDLE_STATE: PlayerStateId = PlayerStateId(0x01);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
pub const HANG_STATE: PlayerStateId = PlayerStateId(0xA6);
pub const SHIMMY_STATE: PlayerStateId = PlayerStateId(0xA7);
pub const ATTACK_STATE: PlayerStateId = PlayerStateId(0xA9);
pub const PULL_UP_STATE: PlayerStateId = PlayerStateId(0xAA);

/// The scratch words and bytes.
const SIDE_WORD: usize = 0;
const FIDGET_WORD: usize = 1;
const POSITION_WORD: usize = 2;
const COUNTDOWN_BYTE: usize = 12;
const SOUND_BYTE: usize = 13;

/// The animations of the states.
const ATTACK_LEFT_ANIMATION: i32 = 0x1E;
const ATTACK_RIGHT_ANIMATION: i32 = 0x0D;
const PULL_UP_ANIMATION: i32 = 0x12;
const GRAB_ANIMATION: i32 = 0x13;
const SHIMMY_LEFT_ANIMATION: i32 = 0x51;
const SHIMMY_RIGHT_ANIMATION: i32 = 0x06;
/// The hang's fidget animations.
const SWING_ANIMATION: i32 = 0x52;
const LOOK_ANIMATION: i32 = 0x55;
const SQUAWK_ANIMATION: i32 = 0x56;

/// The physics mode of the pull up (the physics stand still).
const FROZEN_PHYSICS: PlayerPhysicsMode = PlayerPhysicsMode(7);
/// The yaw's mode every state of the session sets, and the turn's.
const SESSION_YAW: YawUpdateMode = YawUpdateMode(1);
const SESSION_TURN: TurnMode = TurnMode(3);

/// How many of the table's entries the code reads, and how many sounds.
const PAIR_FIDGETS_LENGTH: u32 = 8;
const BANJO_FIDGETS_LENGTH: u32 = 5;
/// The sounds cycle through three entries.
const SOUND_COUNT: u8 = 3;

/// Whether Kazooie's attack is asked for: the pair is together and B went down
/// (`func_80800000_bsledge`).
#[doc(alias = "func_80800000_bsledge")]
pub fn wants_ledge_attack<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    !world.is_split_up(player) && world.button_pressed(player, ControllerButton::B)
}

/// Whether the pull up is asked for: A went down and there is room above the ledge
/// (`func_808003D0_bsledge`).
#[doc(alias = "func_808003D0_bsledge")]
pub fn wants_pull_up<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.button_pressed(player, ControllerButton::A) && world.ledge_room_clear(player)
}

/// Whether the player still hangs: the collision mode is the ledge's and the last probe did not
/// find the floor below (`func_80800410_bsledge`).
#[doc(alias = "func_80800410_bsledge")]
pub fn still_hanging<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.collision_mode(player) == CollisionMode::LEDGE
        && world.ledge_probe(player) != LedgeProbe::FloorBelow
}

/// Whether the player shimmies: it moves horizontally (`func_80800450_bsledge`).
#[doc(alias = "func_80800450_bsledge")]
pub fn shimmying<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.player(player).physics.horizontal_speed() > 0.0
}

/// The velocity the stick asks along the ledge (`func_80800040_bsledge`): zero without the stick
/// or while it points along the wall's normal (within 10 degrees); else along the ledge to the
/// side the stick points to (the side is stored in word 0), faster the further the stick is.
#[doc(alias = "func_80800040_bsledge")]
pub fn shimmy_vector<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let distance = world.player(player).stick.distance();
    if distance == 0.0 {
        return Vec3::ZERO;
    }
    let angle = world.stick_angle_in_view(player);
    let ledge_yaw = world.ledge_yaw(player);
    let difference = signed_angle_difference(angle, ledge_yaw);
    let mut folded = abs_f32(difference);
    if folded > 90.0 {
        folded = 180.0 - folded;
    }
    if abs_f32(folded) < 10.0 {
        return Vec3::ZERO;
    }
    let side: i32 = if difference < 0.0 { 1 } else { -1 };
    world.player_mut(player).scratch.words[SIDE_WORD] = side as u32;
    let turn = -(side as f32) * 90.0;
    let speed = lerp(distance, 40.0, 200.0);
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut velocity, ledge_yaw + turn, speed);
    velocity
}

/// The start of a state of the session (`func_80800238_bsledge`), unless the state before was one
/// of it: the hit spheres are saved and shrunk, the collision is the ledge's, the player faces the
/// wall, the side and the sound's countdown are reset, the backpack hangs in pose 4 (when the
/// pair is split and nothing rides in it), the camera, the floor tint and the shadow follow.
#[doc(alias = "func_80800238_bsledge")]
pub fn enter_ledge_session<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    if world.previous_is(player, StateClass::LEDGE_HANG) {
        return;
    }
    world.save_hit_spheres(player);
    world.set_hit_radius(player, 0, 32.0);
    world.set_hit_height(player, 0, 30.0);
    world.set_hit_radius(player, 1, 28.0);
    world.set_hit_height(player, 1, 30.0);
    world.set_collision_mode(player, CollisionMode::LEDGE);
    let yaw = world.ledge_yaw(player);
    let this = world.player_mut(player);
    this.yaw.set_ideal(yaw);
    this.yaw.apply_ideal();
    this.scratch.words[SIDE_WORD] = 0;
    reset_fidget_sound(world, player);
    if world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, 4);
    }
    world.set_state_camera(player, DynamicMode::LEDGE);
    world.set_floor_tint_mode(player, 3);
    world.set_shadow_enabled(player, 0);
}

/// The end of a state of the session (`func_808001A8_bsledge`), unless the state after is one of
/// it: the hit spheres are restored, the ledge collision gives way to the sweep, the backpack
/// hangs in pose 3 (as above), the forced camera, the floor tint and the shadow go back.
#[doc(alias = "func_808001A8_bsledge")]
pub fn leave_ledge_session<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    if world.next_is(player, StateClass::LEDGE_HANG) {
        return;
    }
    world.restore_hit_spheres(player);
    if world.collision_mode(player) == CollisionMode::LEDGE {
        world.set_collision_mode(player, CollisionMode::SWEEP);
    }
    if world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, 3);
    }
    world.clear_forced_camera(player);
    world.set_floor_tint_mode(player, -1);
    world.set_shadow_enabled(player, 1);
}

/// The shimmy's sound countdown starts at 2 and its sound's index at 0 (`func_80800324_bsledge`,
/// static).
#[doc(alias = "func_80800324_bsledge")]
pub fn reset_fidget_sound<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(COUNTDOWN_BYTE, 2);
    scratch.set_byte(SOUND_BYTE, 0);
}

/// The shimmy's sound (`func_80800334_bsledge`): the countdown runs down (and wraps); on 0 it
/// starts again at 1 to 3 and the next of the three sounds plays at a pitch of 0.8 to 1.0.
#[doc(alias = "func_80800334_bsledge")]
pub fn play_fidget_sound<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let old = world.player(player).scratch.byte(COUNTDOWN_BYTE);
    world
        .player_mut(player)
        .scratch
        .set_byte(COUNTDOWN_BYTE, old.wrapping_sub(1));
    if old != 0 {
        return;
    }
    let countdown = world.next_int_in(1, 3);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(COUNTDOWN_BYTE, countdown as u8);
    let index = scratch.byte(SOUND_BYTE);
    let sound = world
        .ledge_tables()
        .fidget_sounds
        .get(usize::from(index))
        .copied()
        .unwrap_or_else(|| panic!("ledge: the fidget sound {index} lies outside its table"));
    let next = index.wrapping_add(1);
    world
        .player_mut(player)
        .scratch
        .set_byte(SOUND_BYTE, if next >= SOUND_COUNT { 0 } else { next });
    let pitch = world.next_float_in(0.8, 1.0);
    world.play_voice_with_volume(player, i32::from(sound), pitch, 10000);
}

/// Sets the velocity to a vector, or clears it (`func_80800488_bsledge`).
#[doc(alias = "func_80800488_bsledge")]
pub fn set_hang_velocity<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    velocity: Option<&Vec3>,
) {
    world.player_mut(player).physics.set_velocity(velocity);
}

/// The velocity the stick asks along the ledge becomes the player's (`func_808004A8_bsledge`).
#[doc(alias = "func_808004A8_bsledge")]
pub fn apply_shimmy<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let velocity = shimmy_vector(world, player);
    set_hang_velocity(world, player, Some(&velocity));
}

/// The ideal yaw is the direction towards the wall (`func_808004D8_bsledge`).
#[doc(alias = "func_808004D8_bsledge")]
pub fn face_ledge<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let yaw = world.ledge_yaw(player);
    world.player_mut(player).yaw.set_ideal(yaw);
}

/// The modes every state of the session sets, with the animation's and the physics' of the state.
fn set_session_modes<W: LedgeBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: PlayerAnimUpdateMode,
    physics: PlayerPhysicsMode,
) {
    world.set_modes(player, animation, SESSION_YAW, SESSION_TURN, physics);
}

/// The tail of the updates of the hang, the shimmy and the attack: the pull up, the attack and
/// Z each overwrite `next`, then (with `grip_test`) a player that does not hang any more falls.
fn ledge_tail<W: LedgeBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
    grip_test: bool,
) -> PlayerStateId {
    if wants_pull_up(world, player) {
        next = PULL_UP_STATE;
    }
    if wants_ledge_attack(world, player) {
        next = ATTACK_STATE;
    }
    if world.button_pressed(player, ControllerButton::Z) {
        next = FALL_STATE;
    }
    if grip_test && !still_hanging(world, player) {
        next = FALL_STATE;
    }
    next
}

/// The attack's exit (`func_80800504_bsledge`): the session's end, the face relaxes and the third
/// hit sphere closes.
#[doc(alias = "func_80800504_bsledge")]
pub fn ledge_attack_exit<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    leave_ledge_session(world, player);
    world.set_expression(player, 0);
    world.set_hit_radius(player, 2, 0.0);
}

/// The attack's enter (`func_80800540_bsledge`): the animation of the side, once, 1.3 seconds;
/// the third hit sphere opens.
#[doc(alias = "func_80800540_bsledge")]
pub fn ledge_attack_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    let animation = if (world.player(player).scratch.words[SIDE_WORD] as i32) < 0 {
        ATTACK_LEFT_ANIMATION
    } else {
        ATTACK_RIGHT_ANIMATION
    };
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, 1.3);
    set_session_modes(
        world,
        player,
        PlayerAnimUpdateMode::NORMAL,
        PlayerPhysicsMode::LEDGE,
    );
    set_hang_velocity(world, player, None);
    world.set_expression(player, 1);
    world.set_hit_radius(player, 2, 30.0);
    world.set_hit_height(player, 2, 10.0);
}

/// The attack's update (`func_808005E0_bsledge`): the player faces the wall; the hang again once
/// the animation stopped; two sounds; after 0.6329 of it the stick, the pull up, the attack and Z
/// may lead on; a player that does not hang any more falls.
#[doc(alias = "func_808005E0_bsledge")]
pub fn ledge_attack_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    face_ledge(world, player);
    if world.player(player).animation.is_stopped() {
        next = HANG_STATE;
    }
    if world.player(player).animation.is_at(0.1233) {
        world.play_effect_with_volume(player, 0x442C, 1.15, 22000);
    }
    if world.player(player).animation.is_at(0.3) {
        world.play_effect_with_volume(player, 0x442C, 1.1, 22000);
    }
    if world.player(player).animation.timer() > 0.6329 {
        let velocity = shimmy_vector(world, player);
        if vec3::is_nonzero(&velocity) {
            next = SHIMMY_STATE;
        }
        next = ledge_tail(world, player, next, false);
    }
    if !still_hanging(world, player) {
        next = FALL_STATE;
    }
    world.set_state(player, next);
}

/// The attack's state table (`D_80801348_bsledge`, `bsledge_entrypoint_0`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_0")]
#[must_use]
pub fn ledge_attack_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ledge_attack_exit::<W>,
        ledge_attack_enter::<W>,
        ledge_attack_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The pull up's exit (`func_8080072C_bsledge`): the session's end, the collision sweeps again,
/// the root motion's mode 1.
#[doc(alias = "func_8080072C_bsledge")]
pub fn pull_up_exit<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    leave_ledge_session(world, player);
    world.set_collision_mode(player, CollisionMode::SWEEP);
    world.set_root_motion_mode(player, 1);
}

/// The pull up's enter (`func_80800764_bsledge`): the animation once, 1.7 seconds, the physics
/// frozen, the collision tracks only, the root motion's mode 2, the dynamic camera holds its
/// target.
///
/// # Panics
///
/// "ledge: pull-up without a dynamic camera" (see the module).
#[doc(alias = "func_80800764_bsledge")]
pub fn pull_up_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, PULL_UP_ANIMATION, 1.7);
    set_session_modes(world, player, PlayerAnimUpdateMode::NORMAL, FROZEN_PHYSICS);
    world.set_collision_mode(player, CollisionMode::TRACKER_ONLY);
    world.set_root_motion_mode(player, 2);
    set_hang_velocity(world, player, None);
    let camera = world
        .dynamic_camera(player)
        .expect("ledge: pull-up without a dynamic camera");
    world.set_target_mode(camera, TargetMode::HELD);
}

/// The pull up's update (`func_808007F4_bsledge`): two voices, the player faces the wall, the
/// idle once the animation stopped.
#[doc(alias = "func_808007F4_bsledge")]
pub fn pull_up_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.2) {
        world.play_voice_random(player, 0x583, 0.95, 1.05, 20000, 20000);
    }
    if world.player(player).animation.is_at(0.7) {
        world.play_voice_random(player, 0x584, 0.95, 1.05, 12000, 12000);
    }
    face_ledge(world, player);
    if world.player(player).animation.is_stopped() {
        next = IDLE_STATE;
    }
    world.set_state(player, next);
}

/// The pull up's state table (`D_80801358_bsledge`, `bsledge_entrypoint_1`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_1")]
#[must_use]
pub fn pull_up_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        pull_up_exit::<W>,
        pull_up_enter::<W>,
        pull_up_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The exit of the grab and of the shimmy: the session's end (`func_808008D4_bsledge` and
/// `func_80800AC0_bsledge`, bodies identical).
#[doc(alias = "func_808008D4_bsledge")]
#[doc(alias = "func_80800AC0_bsledge")]
pub fn ledge_exit<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    leave_ledge_session(world, player);
}

/// The grab's enter (`func_808008F4_bsledge`): the animation once, 0.8 seconds, and a voice by
/// the state before (a fall or other).
#[doc(alias = "func_808008F4_bsledge")]
pub fn ledge_grab_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, GRAB_ANIMATION, 0.8);
    set_session_modes(
        world,
        player,
        PlayerAnimUpdateMode::NORMAL,
        PlayerPhysicsMode::LEDGE,
    );
    set_hang_velocity(world, player, None);
    if world.previous_state(player) == FALL_STATE {
        world.play_voice_random(player, 0x58E, 0.95, 1.05, 26000, 26000);
        return;
    }
    world.play_voice_random(player, 0x584, 0.95, 1.05, 12000, 12000);
}

/// The grab's update (`func_808009C8_bsledge`): the stick moves the player along the ledge, it
/// faces the wall; after 0.3 of the animation the pull up, the shimmy, the attack and Z may lead
/// on (in this order); the hang once the animation stopped.
#[doc(alias = "func_808009C8_bsledge")]
pub fn ledge_grab_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_shimmy(world, player);
    face_ledge(world, player);
    if world.player(player).animation.timer() > 0.3 {
        if wants_pull_up(world, player) {
            next = PULL_UP_STATE;
        }
        if shimmying(world, player) {
            next = SHIMMY_STATE;
        }
        if wants_ledge_attack(world, player) {
            next = ATTACK_STATE;
        }
        if world.button_pressed(player, ControllerButton::Z) {
            next = FALL_STATE;
        }
    }
    if world.player(player).animation.is_stopped() {
        next = HANG_STATE;
    }
    world.set_state(player, next);
}

/// The grab's state table (`D_80801368_bsledge`, `bsledge_entrypoint_2`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_2")]
#[must_use]
pub fn ledge_grab_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ledge_exit::<W>,
        ledge_grab_enter::<W>,
        ledge_grab_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The shimmy's animation for the side (`func_80800AA0_bsledge`): to the left for a negative side.
#[doc(alias = "func_80800AA0_bsledge")]
pub fn shimmy_animation<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    if (world.player(player).scratch.words[SIDE_WORD] as i32) < 0 {
        SHIMMY_LEFT_ANIMATION
    } else {
        SHIMMY_RIGHT_ANIMATION
    }
}

/// The shimmy's enter (`func_80800AE0_bsledge`): the animation of the side, looped, 1 second,
/// scaled by the horizontal speed in the range 0.2 to 2 seconds (speeds 40 to 200 over 1.5 to
/// 0.65 times the duration).
#[doc(alias = "func_80800AE0_bsledge")]
pub fn shimmy_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    let animation = shimmy_animation(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, 1.0);
    set_session_modes(
        world,
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        PlayerPhysicsMode::LEDGE,
    );
    let animation = &mut world.player_mut(player).animation;
    animation.set_duration_range(0.2, 2.0);
    animation.set_speed_range(40.0, 200.0, 1.5, 0.65);
}

/// The shimmy's update (`func_80800B70_bsledge`): the stick moves the player, it faces the wall,
/// the animation of the side plays, the steps sound at four marks (two of them the fidget's
/// voice); the hang again once the player stands still; the pull up, the attack, Z and a lost
/// grip lead on.
#[doc(alias = "func_80800B70_bsledge")]
pub fn shimmy_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_shimmy(world, player);
    face_ledge(world, player);
    let animation = shimmy_animation(world, player);
    if world.player(player).animation.controller().animation_id() != animation {
        let settings = world.animation_settings();
        world
            .player_mut(player)
            .animation
            .play_loop_smooth(&settings, animation, 1.0);
    }
    if world.player(player).animation.is_at(0.15) {
        world.play_effect_with_volume(player, 0x46E, 0.77, 10000);
    }
    if world.player(player).animation.is_at(0.22) {
        play_fidget_sound(world, player);
    }
    if world.player(player).animation.is_at(0.65) {
        world.play_effect_with_volume(player, 0x46E, 0.87, 10000);
    }
    if world.player(player).animation.is_at(0.72) {
        play_fidget_sound(world, player);
    }
    if !shimmying(world, player) {
        next = HANG_STATE;
    }
    next = ledge_tail(world, player, next, true);
    world.set_state(player, next);
}

/// The shimmy's state table (`D_80801378_bsledge`, `bsledge_entrypoint_3`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_3")]
#[must_use]
pub fn shimmy_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ledge_exit::<W>,
        shimmy_enter::<W>,
        shimmy_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The next byte of a table of `length` entries from `position` (`func_80800CF4_bsledge`): the
/// position goes back to 0 at the length, the byte at it is the fidget and the position moves on.
///
/// # Panics
///
/// "ledge: the fidget position lies outside its table" for a table shorter than the length read.
#[doc(alias = "func_80800CF4_bsledge")]
pub fn next_fidget_from(table: &[u8], length: u32, position: &mut u32) -> LedgeFidget {
    if *position >= length {
        *position = 0;
    }
    let fidget = *table
        .get(*position as usize)
        .expect("ledge: the fidget position lies outside its table");
    *position += 1;
    LedgeFidget(u32::from(fidget))
}

/// The next fidget (`func_80800D24_bsledge`): from the table of Banjo alone (5 read entries) or
/// the pair's (8), at the position of word 2.
#[doc(alias = "func_80800D24_bsledge")]
pub fn next_fidget<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> LedgeFidget {
    let banjo = world.transformation(player) == TransformationId::BANJO;
    let mut position = world.player(player).scratch.words[POSITION_WORD];
    let fidget = {
        let tables = world.ledge_tables();
        if banjo {
            next_fidget_from(&tables.banjo_fidgets, BANJO_FIDGETS_LENGTH, &mut position)
        } else {
            next_fidget_from(&tables.pair_fidgets, PAIR_FIDGETS_LENGTH, &mut position)
        }
    };
    world.player_mut(player).scratch.words[POSITION_WORD] = position;
    fidget
}

/// Changes the fidget (`func_80800D78_bsledge`): the old one is left (the swing lets the backpack
/// hang in pose 1 unless the pair is split and nothing rides in it; the squawk and the swing
/// while talking let the face relax), the new one stored and started with its expression, its
/// animation (once) and its pose of the backpack.
#[doc(alias = "func_80800D78_bsledge")]
pub fn set_fidget<W: LedgeBounds>(world: &mut W, player: PlayerSlot, fidget: LedgeFidget) {
    match LedgeFidget(world.player(player).scratch.words[FIDGET_WORD]) {
        LedgeFidget::SWING => {
            if !world.apart_and_backpack_free(player) {
                world.set_backpack_pose(player, 1);
            }
        }
        LedgeFidget::SQUAWK | LedgeFidget::SWING_TALKING => {
            world.set_expression_after(player, 0, 0.2);
        }
        _ => {}
    }
    world.player_mut(player).scratch.words[FIDGET_WORD] = fidget.0;
    let (animation, duration) = match fidget {
        LedgeFidget::SWING => {
            world.set_expression(player, 0);
            (SWING_ANIMATION, 1.8)
        }
        LedgeFidget::LOOK => (LOOK_ANIMATION, 4.5),
        LedgeFidget::SQUAWK => {
            world.set_expression(player, 1);
            (SQUAWK_ANIMATION, 5.0)
        }
        LedgeFidget::SWING_TALKING => {
            world.set_expression(player, 1);
            (SWING_ANIMATION, 2.0)
        }
        _ => return,
    };
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
    if fidget == LedgeFidget::SWING && !world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, 5);
    }
}

/// The marks and cues of the squawk: the squawk itself, a voice and a rumble, the effects of the
/// flapping (`func_80800F70_bsledge`'s case 3).
fn play_squawk_cues<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(0.007) {
        world.play_squawk(player);
    }
    if world.player(player).animation.is_at(0.1983) || world.player(player).animation.is_at(0.2302)
    {
        world.play_effect_with_volume(player, 0x418, 1.8, 16000);
        world.rumble(
            player,
            RumbleRequest::Fading {
                start: 0.5,
                end: 0.25,
                duration: 0.4,
            },
        );
    }
    if world.player(player).animation.is_at(0.2502) {
        world.play_effect_with_volume(player, 0x445, 1.0, 28000);
    }
    if world.player(player).animation.is_at(0.376) {
        world.play_effect(player, 0x43EF, 1.6);
    }
    if world.player(player).animation.is_at(0.4095) {
        world.play_effect(player, 0x43EF, 1.45);
    }
    if world.player(player).animation.is_at(0.4495) {
        world.play_effect(player, 0x43EF, 1.4);
    }
    if world.player(player).animation.is_at(0.5395) {
        world.play_effect_with_volume(player, 0x449, 1.0, 14000);
    }
}

/// The hang's exit (`func_80800EE0_bsledge`): no fidget, the session's end.
#[doc(alias = "func_80800EE0_bsledge")]
pub fn ledge_hang_exit<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    set_fidget(world, player, LedgeFidget::NONE);
    leave_ledge_session(world, player);
}

/// The hang's enter (`func_80800F0C_bsledge`): the modes, no velocity, the swing first.
#[doc(alias = "func_80800F0C_bsledge")]
pub fn ledge_hang_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    set_session_modes(
        world,
        player,
        PlayerAnimUpdateMode::NORMAL,
        PlayerPhysicsMode::LEDGE,
    );
    set_hang_velocity(world, player, None);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[POSITION_WORD] = 0;
    scratch.words[FIDGET_WORD] = 0;
    set_fidget(world, player, LedgeFidget::SWING);
}

/// The hang's update (`func_80800F70_bsledge`): the stick moves the player, it faces the wall, the
/// fidget plays its cues and the next one starts when its animation stopped; the shimmy, the pull
/// up, the attack, Z and a lost grip lead on.
#[doc(alias = "func_80800F70_bsledge")]
pub fn ledge_hang_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_shimmy(world, player);
    face_ledge(world, player);
    match LedgeFidget(world.player(player).scratch.words[FIDGET_WORD]) {
        LedgeFidget::SWING | LedgeFidget::LOOK | LedgeFidget::SWING_TALKING => {
            if world.player(player).animation.is_stopped() {
                let fidget = next_fidget(world, player);
                set_fidget(world, player, fidget);
            }
        }
        LedgeFidget::SQUAWK => {
            play_squawk_cues(world, player);
            if world.player(player).animation.is_stopped() {
                let fidget = next_fidget(world, player);
                set_fidget(world, player, fidget);
            }
        }
        _ => {}
    }
    if shimmying(world, player) {
        next = SHIMMY_STATE;
    }
    next = ledge_tail(world, player, next, true);
    world.set_state(player, next);
}

/// The hang's state table (`D_80801398_bsledge`, `bsledge_entrypoint_4`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_4")]
#[must_use]
pub fn ledge_hang_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ledge_hang_exit::<W>,
        ledge_hang_enter::<W>,
        ledge_hang_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The rest's exit (`bsledge_entrypoint_5`): the rest family's end, the session's end.
#[doc(alias = "bsledge_entrypoint_5")]
pub fn ledge_rest_exit<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_ledge_session(world, player);
}

/// The rest's enter (`bsledge_entrypoint_6`): the session's start, no velocity, the rest family's
/// start.
#[doc(alias = "bsledge_entrypoint_6")]
pub fn ledge_rest_enter<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    enter_ledge_session(world, player);
    set_hang_velocity(world, player, None);
    world.enter_rest_with(player, false);
}

/// The rest's update (`bsledge_entrypoint_7`): the hang once the rest family is done.
#[doc(alias = "bsledge_entrypoint_7")]
pub fn ledge_rest_update<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest_with(player, false) {
        next = HANG_STATE;
    }
    world.set_state(player, next);
}

/// The rest's state table (`D_808013A8_bsledge`, `bsledge_entrypoint_8`): the hook of a script.
#[doc(alias = "bsledge_entrypoint_8")]
#[must_use]
pub fn ledge_rest_hook<W: LedgeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ledge_rest_exit::<W>,
        ledge_rest_enter::<W>,
        ledge_rest_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests;
