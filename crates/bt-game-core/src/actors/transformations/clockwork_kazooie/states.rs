//! `actors::transformations::clockwork_kazooie::states` (TU `bs/babykaz.c`, overlay `bsbabykaz`):
//! the states of the clockwork Kazooie, the player-controlled egg: land, fall, jump, walk, idle,
//! rest, drone and the detonation. The family's session (the collision size, the stick zones, the
//! hit spheres, the wind-up key's pose), the explosion and the fit test are here too. `ba/bykaz.c`
//! (the fuse) is the parent module.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook` (a `match`
//! over the script), and each update ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The detonation's stage is a newtype (O2, [`DetonationStage`]); the fall's and the jump's
//!   phases are private enums with `of(word)`: a word outside them runs no arm (the original's
//!   `switch` has no `default`). The words stay raw in the scratch (O3).
//! - A call without arguments (`bsbabykaz_entrypoint_3()`, `func_80091E6C()`, …) passes the
//!   player still in `$a0` (G5); a hook declared `int` without `return` returns nothing.
//! - A float the C passes as its bit pattern through an unprototyped call is the float it stands
//!   for (the animation's end and duration, the footstep sounds' pitches, the walk's floor
//!   alignment).
//! - The eight getter tables `D_80801730` to `D_808017A0` are the getters' `match`; seven of their
//!   interrupt words are the core2 trampoline of [`clockwork_interrupt`], the eighth is
//!   [`detonate_interrupt`].
//! - The services the states call on other owners' code are the narrow trait
//!   [`ClockworkServices`] (the existing traits of those owners are far wider than the thirty-odd
//!   calls made here) over the detonator's bundle, which holds the shared state services. The
//!   session functions (`bsbabykaz_entrypoint_0`, `_3`, `_4`, `_5`) need none of the detonator's
//!   bundle: their eight calls are [`ClockworkSessionServices`] over the fuse's bound
//!   ([`ClockworkSessionBounds`]), so the first person calls them directly.
//!
//! The sixteen hit codes of [`HIT_CODES`] have no names in the original; they are the codes of
//! other owners' attacks, so they are numbers here.

use super::{ClockworkInput, FuseBounds, launcher_slot, stop_fuse_music, update_fuse};
use crate::actors::framework::messages::Message;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};

use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    ControlMask, DroneMode, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook, StateScript,
    StateTraits, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{DetonatorBounds, DetonatorStates};
use crate::world::manager::MapOptions;
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

// ===================================================================== names

impl PlayerStateId {
    /// The detonation (4c-3's block, group T2: the first ported unit of the group declares them).
    pub const CLOCKWORK_DETONATE: Self = Self(0x94);
    /// The clockwork Kazooie's land.
    pub const CLOCKWORK_LAND: Self = Self(0x132);
    /// The clockwork Kazooie's fall.
    pub const CLOCKWORK_FALL: Self = Self(0x133);
    /// The clockwork Kazooie's jump.
    pub const CLOCKWORK_JUMP: Self = Self(0x134);
    /// The clockwork Kazooie's walk.
    pub const CLOCKWORK_WALK: Self = Self(0x135);
    /// The clockwork Kazooie's idle.
    pub const CLOCKWORK_IDLE: Self = Self(0x136);
    /// The clockwork Kazooie's rest.
    pub const CLOCKWORK_REST: Self = Self(0x137);
    /// The clockwork Kazooie's drone.
    pub const CLOCKWORK_DRONE: Self = Self(0x138);
}

impl InterruptId {
    /// Blow up now (the codes `0x86`, `0x87` and `0x8E` are the family's own).
    pub const DETONATE_NOW: Self = Self(0x86);
    /// Detonate: the countdown of the detonation state starts at once.
    pub const DETONATE: Self = Self(0x87);
    /// Detonate without hurting anybody.
    pub const DETONATE_HARMLESS: Self = Self(0x8E);
}

/// The attacks of other owners that set the clockwork Kazooie off (the `case` labels of
/// `bsbabykaz_entrypoint_1`); no names in the original.
pub const HIT_CODES: [InterruptId; 16] = [
    InterruptId(0x1F),
    InterruptId(0x20),
    InterruptId(0x21),
    InterruptId(0x23),
    InterruptId(0x24),
    InterruptId(0x2D),
    InterruptId(0x2E),
    InterruptId(0x45),
    InterruptId(0x4E),
    InterruptId(0x51),
    InterruptId(0x52),
    InterruptId(0x59),
    InterruptId(0x5A),
    InterruptId(0x5B),
    InterruptId(0x5C),
    InterruptId(0x91),
];

/// The interrupt a state gets when the party's cutscene gives the clockwork Kazooie back
/// (`func_808011EC`'s `case 0x17`).
const CUTSCENE_RETURN: InterruptId = InterruptId(0x17);
/// An interrupt the states do not answer (`case 0x66`).
const IGNORED_CODE: InterruptId = InterruptId(0x66);

/// The button that jumps.
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The button that blows the egg up.
const DETONATE_BUTTON: ControllerButton = ControllerButton::B;

/// The message the clockwork Kazooie's end sends to the props around it.
const END_MESSAGE: Message = Message(0x39);
/// The actor id of the props that answer the end message in the clockwork level (`0x418`).
const END_ACTOR_ID: i32 = 0x418;
/// The level in which the end message goes to the actor id above (`D_8012762C`).
const END_LEVEL: i32 = 0x18;

/// Step timer 0: the delay of the detonation state.
const DETONATION_TIMER: StepTimerId = StepTimerId(0);

/// The hit mask of the fit test (`0x400005`).
const FIT_MASK: i32 = 0x0040_0005;

/// The detonation's stage in the scratch word +0x15C (`CLOCKWORK_DETONATE`) \[O2: a newtype; the
/// word is shared by every state (O3) and the update has no arm for other values\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DetonationStage(pub u32);

impl DetonationStage {
    /// Counting down with no launcher to hand back to.
    pub const ALONE: Self = Self(1);
    /// Counting down after the launcher became the main player again.
    pub const HANDED_BACK: Self = Self(2);
    /// Exploded; the update does nothing more.
    pub const DONE: Self = Self(3);
}

/// The bone the wind-up key's first rotation is on.
const KEY_BONE_A: u8 = 0x5B;
/// The bone the key turns on.
const KEY_BONE_B: u8 = 0x5D;
/// How fast the key turns, degrees per second.
const KEY_SPEED: f32 = 500.0;

/// The animation of the jump, the fall and the walk's cycle.
const JUMP_ANIMATION: i32 = 0xA9;
/// The animation of the walk.
const WALK_ANIMATION: i32 = 0xA6;
/// The animation of the idle.
const IDLE_ANIMATION: i32 = 0xA4;

/// The voice of the jump (`func_8009DE38(player, 0x432, 1.4)`).
const JUMP_VOICE: i32 = 0x432;

// ===================================================================== services

/// What the clockwork Kazooie's session functions (`bsbabykaz_entrypoint_0`, `_3`, `_4` and `_5`) ask of
/// other owners' code: eight calls, narrow enough for a world that is not the detonator's (the
/// first person calls the functions directly).
pub trait ClockworkSessionServices {
    /// `func_800A4D6C`. Sets the camera's zoom scales for the player.
    fn set_zoom_scales(&mut self, player: PlayerSlot, flat: f32, height: f32);
    /// `func_80095A74`. Skips the collision's check in the map `0xB8` or not.
    fn skip_in_map_b8(&mut self, player: PlayerSlot, on: bool);
    /// `func_80096694`. The kind of the floor under the player.
    fn floor_surface_kind(&mut self, player: PlayerSlot) -> i32;
    /// `func_80092AD8`. The list of bone overrides of the player's model.
    fn key_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef;
    /// `func_800E0AF0`. Sets the list's weight.
    fn set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone.
    fn add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    );
    /// `_cheggclockwork_entrypoint_3`. The explosion of the clockwork egg at a point.
    fn explode_clockwork_egg(&mut self, at: &Vec3, yaw_bits: u32, owner: i32, hurts: i32);
    /// `func_800F7180`. Whether the slot's player is a drone waiting for the clockwork Kazooie.
    fn waits_for_clockwork(&mut self, slot: PlayerSlot) -> bool;
}

/// The bound of the session functions: the fuse's bound ([`FuseBounds`]) and [`ClockworkSessionServices`].
pub trait ClockworkSessionBounds: FuseBounds + ClockworkSessionServices {}

impl<W> ClockworkSessionBounds for W where W: FuseBounds + ClockworkSessionServices {}

/// What the clockwork Kazooie's states ask of other owners' code, beyond the detonator's bundle:
/// one method per original function.
pub trait ClockworkServices {
    /// `func_8009FE58`. Refreshes the footsteps.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_8009DBB0`. A sound at a random pitch between two.
    fn play_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume: i32,
    );
    /// `func_8009DE38`. A sound on the voice source.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8008D544`. Whether the ability that lets the jump rise is learned.
    fn jump_ability_learned(&mut self) -> bool;
    /// `func_801013A8`. A message to the props near a point.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    /// `func_80101180`. A message to every actor with the actor id.
    fn send_to_actor_id(&mut self, actor_id: i32, message: Message, argument: i32) -> i32;
    /// `func_800DB9B0`. Whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `D_8012762C`. The level the player is in.
    fn current_level(&mut self) -> i32;
    /// `func_800F9AFC`. The party's end of the clockwork, the pair returns.
    fn return_from_clockwork(&mut self);
    /// `func_800F9B54`. The party's end of the clockwork: the main player takes over again.
    fn hand_back_from_clockwork(&mut self);
    /// `func_800F9BA4`. The party's cutscene returns to the parked clockwork Kazooie.
    fn leave_clockwork_cutscene(&mut self);
    /// `func_800F82C0`. Marks the slot's player as leaving at the end of the update.
    fn mark_leaving(&mut self, slot: PlayerSlot);
    /// `func_800F80D8`. Makes the slot's player the main player.
    fn set_main_player(&mut self, slot: PlayerSlot);
    /// `func_800F8EBC`. Lets go of the parked member of the slot's transformation.
    fn unpark_player(&mut self, slot: PlayerSlot);
    /// `func_800F54E4`. The main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6D24`. Whether the slot's player has a control lock on.
    fn player_is_locked(&mut self, slot: PlayerSlot) -> bool;
    /// `func_800F9ADC`. The party's end of the clockwork Kazooie (the swap's state 12).
    fn end_clockwork_kazooie(&mut self);
    /// `func_800C6A7C`. Whether a segment hits the collision (the hit point is not read).
    fn segment_hits(&mut self, from: &Vec3, to: &Vec3, mask: i32) -> bool;
    /// `func_800C6C94`. Whether a sphere hits the collision (the hit point is not read).
    fn sphere_hits(&mut self, center: &Vec3, radius: f32, mask: i32) -> bool;
}

/// A list of bone overrides of a model (`func_80092AD8`'s result): a place in the world's table.
pub use crate::actors::framework::world::BoneOverridesRef;

/// What the family's hooks ask of the world (`<Family>Bounds`, §4.1).
pub trait ClockworkBounds: DetonatorBounds + ClockworkSessionBounds + ClockworkServices {}

impl<W> ClockworkBounds for W where W: DetonatorBounds + ClockworkSessionBounds + ClockworkServices {}

// ================================================================ the scratch

/// +0x15C: the phase word (the fall's and the jump's phases, the detonation's stage).
fn phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// +0x160, the whole session: whether the explosion hurts (1; 0 after `DETONATE_HARMLESS`) \[O1:
/// passed on as a word\].
fn explosion_hurts(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

/// +0x170, the whole session: the wind-up key's angle in degrees.
const KEY_ANGLE_SLOT: usize = 1;

/// The fall's phases (+0x15C), G7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FallPhase {
    /// Waiting for the landing's height.
    Falling = 0,
    /// The landing's animation plays.
    Landing = 1,
}

impl FallPhase {
    fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Falling),
            1 => Some(Self::Landing),
            _ => None,
        }
    }
}

/// The jump's phases (+0x15C), G7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JumpPhase {
    /// The rising animation plays.
    Rising = 0,
    /// The peak's animation plays.
    Peak = 1,
    /// The landing's animation plays.
    Landing = 2,
}

impl JumpPhase {
    fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Rising),
            1 => Some(Self::Peak),
            2 => Some(Self::Landing),
            _ => None,
        }
    }
}

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
fn row<W>(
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

/// Leaves the family (`bsbabykaz_entrypoint_3`, K&R; every exit hook of the family): unless the
/// next state has the trait too, the stick's zones, the camera's zoom, the collision size and its
/// probe, the water's depths, the hit spheres, the egg option, the shadow and the skip are put
/// back.
#[doc(alias = "bsbabykaz_entrypoint_3")]
#[doc(alias = "_bsbabykaz_entrypoint_3")]
pub fn leave_clockwork_session<W: PlayersState + ClockworkSessionServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world
        .player(player)
        .state
        .next_has(&world.players().state_table, StateTraits::CLOCKWORK_KAZOOIE)
    {
        return;
    }
    world.player_mut(player).stick.pop_zones();
    world.set_zoom_scales(player, 1.0, 1.0);
    let block = world.player_mut(player);
    block.collision.reset_size();
    block.collision.set_probe_top(0.0);
    block.water.pop_depths();
    block.hit_spheres.restore();
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.model.set_shadow_scale(1.0);
    world.skip_in_map_b8(player, false);
}

/// Enters the family (`bsbabykaz_entrypoint_4`, K&R; every enter hook of the family): unless the
/// previous state has the trait too, the detonation is cleared, the water's depths, the stick's
/// zones, the camera's zoom, the collision, the hit spheres, the launcher, the fuse's timer, the
/// egg option, the key's angle, the session's word, the shadow and the skip are set.
#[doc(alias = "bsbabykaz_entrypoint_4")]
#[doc(alias = "_bsbabykaz_entrypoint_4")]
pub fn enter_clockwork_session<W: PlayersState + ClockworkSessionServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world
        .player(player)
        .state
        .previous_has(&world.players().state_table, StateTraits::CLOCKWORK_KAZOOIE)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_fuse.set_detonation(0);
    block.water.push_depths(20.0, 40.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    world.set_zoom_scales(player, 0.329_986_57, 0.329_986_57);
    let block = world.player_mut(player);
    block.collision.set_size(35.0, 12.0);
    block.collision.set_probe_top(35.0);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 20.0);
    block.hit_spheres.set_height(0, 0.0);
    block.hit_spheres.set_radius(1, 0.0);
    block.egg_fuse.set_launcher(-1);
    block.restore_fuse_timer();
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    reset_key_angle(world, player);
    let block = world.player_mut(player);
    block.scratch.words[1] = 1;
    block.model.set_shadow_scale(0.299_987_8);
    world.skip_in_map_b8(player, true);
}

/// The family's update (`bsbabykaz_entrypoint_5`, K&R; every update hook of the family): unless
/// the first-person class holds the player, the launcher's and the floor's detonation tests; then
/// the key and the fuse.
#[doc(alias = "bsbabykaz_entrypoint_5")]
#[doc(alias = "_bsbabykaz_entrypoint_5")]
pub fn update_clockwork_session<W: ClockworkSessionBounds>(world: &mut W, player: PlayerSlot) {
    if !world
        .player(player)
        .in_first_person_class(&world.players().state_table)
    {
        let launcher = launcher_slot(world);
        if launcher != PlayerSlot::NONE && !world.waits_for_clockwork(launcher) {
            world.player_mut(player).request_clockwork_detonation();
        }
        let block = world.player(player);
        if block.is_stable() && world.floor_surface_kind(player) == 0x14 {
            world.player_mut(player).request_clockwork_detonation();
        }
    }
    turn_key(world, player);
    update_fuse(world, player);
}

/// The key's angle to 0 (`func_80800050_bsbabykaz`; K&R `unsigned int` without a return: nothing).
#[doc(alias = "func_80800050_bsbabykaz")]
pub fn reset_key_angle<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.floats[KEY_ANGLE_SLOT] = 0.0;
}

/// Poses the wind-up key (two bone overrides) and advances its angle by the frame
/// (`func_8080005C_bsbabykaz`).
#[doc(alias = "func_8080005C_bsbabykaz")]
pub fn turn_key<W: ClockworkSessionBounds>(world: &mut W, player: PlayerSlot) {
    let overrides = world.key_bone_overrides(player);
    world.set_bone_weight(overrides, 1.0);
    world.add_bone_rotation(overrides, KEY_BONE_A, 1.0, Vec3::new(-50.0, 0.0, 0.0));
    let angle = world.player(player).scratch.floats[KEY_ANGLE_SLOT];
    world.add_bone_rotation(overrides, KEY_BONE_B, 1.0, Vec3::new(0.0, angle, 0.0));
    let delta = world.frame_time().delta();
    world.player_mut(player).scratch.floats[KEY_ANGLE_SLOT] += delta * KEY_SPEED;
}

// ============================================================== shared steps

/// The explosion at the player (`bsbabykaz_entrypoint_0`, `TransformationsWorld::
/// explode_clockwork_kazooie`; the interface's `spawn_clockwork_shell`): the clockwork egg's
/// explosion with the yaw, the launcher byte and the session's `explosion_hurts` word.
#[doc(alias = "bsbabykaz_entrypoint_0")]
#[doc(alias = "_bsbabykaz_entrypoint_0")]
pub fn explode_clockwork_kazooie<W: PlayersState + ClockworkSessionServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    let block = world.player(player);
    let position = block.position.get();
    let yaw_bits = block.yaw.get().to_bits();
    let launcher = block.egg_fuse.launcher();
    let hurts = explosion_hurts(&block.scratch) as i32;
    world.explode_clockwork_egg(&position, yaw_bits, launcher, hurts);
}

/// B asks for the detonation; whether it is asked for (`func_808000F8_bsbabykaz`; declared `int`
/// without a `return`: the getter's result).
#[doc(alias = "func_808000F8_bsbabykaz")]
pub fn detonation_button<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) -> bool {
    if world.button_pressed(player, DETONATE_BUTTON) {
        world.player_mut(player).request_clockwork_detonation();
    }
    world.player(player).egg_fuse.detonation() != 0
}

/// The stick's push on the target speed (`func_80800134_bsbabykaz`): 0 in the dead zone, the
/// zone's position over 80 to 400 in the walking zone, nothing beyond.
#[doc(alias = "func_80800134_bsbabykaz")]
pub fn apply_stick_speed<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    match block.stick.zone() {
        StickZone::Dead => block.physics.set_target_speed(0.0),
        StickZone::First => block.physics.set_target_speed(lerp(position, 80.0, 400.0)),
        _ => {}
    }
}

/// Walk, jump and detonation from the input, over `next` (`func_808001A8_bsbabykaz`; the zone is
/// asked without an argument: the player).
#[doc(alias = "func_808001A8_bsbabykaz")]
pub fn next_state_from_input<W: ClockworkBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    if world.player(player).stick.zone() == StickZone::First {
        next = PlayerStateId::CLOCKWORK_WALK;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::CLOCKWORK_JUMP;
    }
    if detonation_button(world, player) {
        next = PlayerStateId::CLOCKWORK_DETONATE;
    }
    next
}

/// Blows up now (`func_80800214_bsbabykaz`): the end message at the player's position, the state
/// `REMOVED`, the fuse's music off, the slot leaving and the party's end of the clockwork.
#[doc(alias = "func_80800214_bsbabykaz")]
pub fn blow_up<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    world.send_message_around(&position, END_MESSAGE, 0);
    world.set_state(player, PlayerStateId::REMOVED);
    stop_fuse_music(world, player);
    let slot = world.player(player).slot;
    world.mark_leaving(slot);
    world.return_from_clockwork();
}

/// The interrupt of seven states (`bsbabykaz_entrypoint_1`, reached through the core2 trampoline
/// `_bsbabykaz_entrypoint_1`): sixteen attacks set the egg off, `DETONATE` and
/// `DETONATE_HARMLESS` start the countdown, `DETONATE_NOW` blows up; any other goes to the
/// answer of most states.
#[doc(alias = "bsbabykaz_entrypoint_1")]
#[doc(alias = "_bsbabykaz_entrypoint_1")]
pub fn clockwork_interrupt<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if HIT_CODES.contains(&interrupt) {
        world.set_state(player, PlayerStateId::CLOCKWORK_DETONATE);
        accept(world, player);
    } else if interrupt == IGNORED_CODE {
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::IGNORED);
    } else if interrupt == InterruptId::DETONATE {
        world.set_state(player, PlayerStateId::CLOCKWORK_DETONATE);
        accept(world, player);
        world
            .player_mut(player)
            .step_timers
            .set(DETONATION_TIMER, 0.0);
    } else if interrupt == InterruptId::DETONATE_NOW {
        blow_up(world, player);
        accept(world, player);
    } else if interrupt == InterruptId::DETONATE_HARMLESS {
        world.player_mut(player).scratch.words[1] = 0;
        world.set_state(player, PlayerStateId::CLOCKWORK_DETONATE);
        accept(world, player);
        world
            .player_mut(player)
            .step_timers
            .set(DETONATION_TIMER, 0.0);
    } else {
        world.answer_interrupt(player);
    }
}

/// The reply `ACCEPTED` (`func_8009E830(player, 2)`).
fn accept<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .state
        .set_reply(InterruptReply::ACCEPTED);
}

/// Whether a position is free for the clockwork Kazooie: two segments between its feet and its
/// head and a sphere at its head against the collision (`bsbabykaz_entrypoint_14`,
/// `TransformationsWorld::clockwork_fits_at`).
#[doc(alias = "bsbabykaz_entrypoint_14")]
#[doc(alias = "_bsbabykaz_entrypoint_14")]
pub fn clockwork_fits_at<W: ClockworkServices>(world: &mut W, position: &Vec3) -> bool {
    let feet = *position;
    let head = Vec3::new(position.x, position.y + 35.0, position.z);
    if world.segment_hits(&head, &feet, FIT_MASK) {
        return false;
    }
    if world.segment_hits(&feet, &head, FIT_MASK) {
        return false;
    }
    if world.sphere_hits(&head, 12.0, FIT_MASK) {
        return false;
    }
    true
}

// ================================================================== animations

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop_smooth<W: ClockworkBounds>(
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

/// Resets the animation controller on the jump's animation (`anctrl_reset`, `_setIndex`).
fn reset_controller<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION as i16);
}

// ================================================================== the states

// ---------------------------------------------------------- land (0x132)

/// The land's exit (`func_808003D0_bsbabykaz`).
#[doc(alias = "func_808003D0_bsbabykaz")]
pub fn land_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    leave_clockwork_session(world, player);
}

/// The land's enter (`func_808003F0_bsbabykaz`; declared `int` without a `return`): the modes, the
/// target speed 0.
#[doc(alias = "func_808003F0_bsbabykaz")]
pub fn land_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The land's update (`func_80800438_bsbabykaz`): the idle when the animation has stopped, the
/// fall when falling far, then the input's states.
#[doc(alias = "func_80800438_bsbabykaz")]
pub fn land_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_clockwork_session(world, player);
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::CLOCKWORK_IDLE;
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::CLOCKWORK_FALL;
    }
    let next = next_state_from_input(world, player, next);
    world.set_state(player, next);
}

/// The land's row of the state table (`bsbabykaz_entrypoint_2`).
#[doc(alias = "bsbabykaz_entrypoint_2")]
#[doc(alias = "_bsbabykaz_entrypoint_2")]
pub fn land_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        land_exit,
        land_enter,
        land_update,
        clockwork_interrupt,
    )
}

// ---------------------------------------------------------- drone (0x138)

/// The drone's exit (`func_8080072C_bsbabykaz`).
#[doc(alias = "func_8080072C_bsbabykaz")]
pub fn drone_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    leave_clockwork_session(world, player);
    world.drone_exit(player);
}

/// The drone's enter (`func_80800754_bsbabykaz`).
#[doc(alias = "func_80800754_bsbabykaz")]
pub fn drone_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_8080077C_bsbabykaz`): the drone's step, the session, and the
/// detonation when asked unless the drone walks.
#[doc(alias = "func_8080077C_bsbabykaz")]
pub fn drone_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
    update_clockwork_session(world, player);
    let block = world.player(player);
    if block.egg_fuse.detonation() != 0 && block.drone.mode() != DroneMode::WALK {
        world.set_state(player, PlayerStateId::CLOCKWORK_DETONATE);
    }
}

/// The drone's row of the state table (`bsbabykaz_entrypoint_6`).
#[doc(alias = "bsbabykaz_entrypoint_6")]
#[doc(alias = "_bsbabykaz_entrypoint_6")]
pub fn drone_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        clockwork_interrupt,
    )
}

// ----------------------------------------------------------- fall (0x133)

/// The fall's exit (`func_808007EC_bsbabykaz`).
#[doc(alias = "func_808007EC_bsbabykaz")]
pub fn fall_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    leave_clockwork_session(world, player);
}

/// The fall's enter (`func_8080080C_bsbabykaz`): the animation as a loop, the modes, the phase 0.
#[doc(alias = "func_8080080C_bsbabykaz")]
pub fn fall_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    play_loop_smooth(world, player, JUMP_ANIMATION, 0.38);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).scratch.words[0] = FallPhase::Falling as u32;
}

/// The fall's update (`func_80800864_bsbabykaz`): the steering, the phases wait for the landing
/// and play the animation; on the ground the land or the idle follow, and the detonation wins.
#[doc(alias = "func_80800864_bsbabykaz")]
pub fn fall_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_clockwork_session(world, player);
    if world.player(player).flags.get(PlayerFlagId(15)) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_stick_speed(world, player);
    }
    if FallPhase::of(phase(&world.player(player).scratch)) == Some(FallPhase::Falling)
        && world.about_to_land(player, 90)
    {
        let settings = *world.animation_settings();
        let block = world.player_mut(player);
        let controller = block.animation.controller_mut();
        controller.reset(&settings);
        controller.set_animation_index(JUMP_ANIMATION as i16);
        controller.set_start(0.6667);
        controller.set_duration(2.0);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
        block.scratch.words[0] = FallPhase::Landing as u32;
    }
    if world.player(player).is_stable() {
        world.refresh_footsteps(player);
        next = if world.player(player).animation.controller().playback_type() == PlaybackType::Once
        {
            PlayerStateId::CLOCKWORK_LAND
        } else {
            PlayerStateId::CLOCKWORK_IDLE
        };
    }
    if detonation_button(world, player) {
        next = PlayerStateId::CLOCKWORK_DETONATE;
    }
    world.set_state(player, next);
}

/// The fall's row of the state table (`bsbabykaz_entrypoint_7`).
#[doc(alias = "bsbabykaz_entrypoint_7")]
#[doc(alias = "_bsbabykaz_entrypoint_7")]
pub fn fall_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        clockwork_interrupt,
    )
}

// ----------------------------------------------------------- jump (0x134)

/// The jump's exit (`func_808009C4_bsbabykaz`; `baphysics_reset_gravity()` gets the player in
/// `$a0`).
#[doc(alias = "func_808009C4_bsbabykaz")]
pub fn jump_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_clockwork_session(world, player);
}

/// The jump's enter (`func_808009EC_bsbabykaz`): the animation plays once over its first half,
/// the heading follows the stick, the speed the stick asks for, a jump of 475 and a voice.
#[doc(alias = "func_808009EC_bsbabykaz")]
pub fn jump_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    reset_controller(world, player);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_duration(1.9);
    controller.set_transition_duration(0.134);
    controller.set_start(0.3);
    controller.set_subrange(0.0, 0.5042);
    controller.set_playback_type(PlaybackType::Once);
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
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_stick_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(475.0);
    block.physics.set_gravity(-1200.0);
    block.scratch.words[0] = JumpPhase::Rising as u32;
    world.play_voice(player, JUMP_VOICE, 1.4);
}

/// The jump's update (`func_80800B54_bsbabykaz`): the gravity is let go when the button is or the
/// ability is gone; the phases follow the animation to the landing; on the ground the land
/// follows and the detonation wins.
#[doc(alias = "func_80800B54_bsbabykaz")]
pub fn jump_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_clockwork_session(world, player);
    if world.player(player).flags.get(PlayerFlagId(15)) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_stick_speed(world, player);
    }
    let velocity = world.player(player).physics.velocity();
    if (world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0)
        || !world.jump_ability_learned()
    {
        world.reset_gravity(player);
    }
    match JumpPhase::of(phase(&world.player(player).scratch)) {
        Some(JumpPhase::Landing) => {}
        Some(JumpPhase::Rising) => {
            if world.player(player).animation.controller().is_stopped() {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(0.6667, 4.0);
                block.scratch.words[0] = JumpPhase::Peak as u32;
            }
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 1.4);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            }
        }
        Some(JumpPhase::Peak) => {
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::CLOCKWORK_FALL;
            }
            if world.about_to_land(player, 0x5A) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 2.0);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            }
        }
        None => {}
    }
    if world.player(player).is_stable() {
        world.refresh_footsteps(player);
        next = PlayerStateId::CLOCKWORK_LAND;
    }
    if detonation_button(world, player) {
        next = PlayerStateId::CLOCKWORK_DETONATE;
    }
    world.set_state(player, next);
}

/// The jump's row of the state table (`bsbabykaz_entrypoint_8`).
#[doc(alias = "bsbabykaz_entrypoint_8")]
#[doc(alias = "_bsbabykaz_entrypoint_8")]
pub fn jump_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        clockwork_interrupt,
    )
}

// ----------------------------------------------------------- rest (0x137)

/// The rest's exit (`func_80800D18_bsbabykaz`; `_bsrest_entrypoint_14()` gets the player).
#[doc(alias = "func_80800D18_bsbabykaz")]
pub fn rest_exit<W: ClockworkBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_clockwork_session(world, player);
}

/// The rest's enter (`func_80800D40_bsbabykaz`).
#[doc(alias = "func_80800D40_bsbabykaz")]
pub fn rest_enter<W: ClockworkBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_80800D68_bsbabykaz`): the idle when the rest is over, and the
/// detonation when asked.
#[doc(alias = "func_80800D68_bsbabykaz")]
pub fn rest_update<W: ClockworkBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = PlayerStateId::CLOCKWORK_IDLE;
    }
    update_clockwork_session(world, player);
    if world.player(player).egg_fuse.detonation() != 0 {
        next = PlayerStateId::CLOCKWORK_DETONATE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bsbabykaz_entrypoint_9`).
#[doc(alias = "bsbabykaz_entrypoint_9")]
#[doc(alias = "_bsbabykaz_entrypoint_9")]
pub fn rest_hook<W: ClockworkBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        clockwork_interrupt,
    )
}

// ----------------------------------------------------------- walk (0x135)

/// The walk's exit (`func_80800DD4_bsbabykaz`): the pitch's and roll's targets level.
#[doc(alias = "func_80800DD4_bsbabykaz")]
pub fn walk_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    leave_clockwork_session(world, player);
}

/// The walk's enter (`func_80800E0C_bsbabykaz`): the animation as a loop, the modes, the
/// animation's speed range and scale, the pitch's and roll's rates.
#[doc(alias = "func_80800E0C_bsbabykaz")]
pub fn walk_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    play_loop_smooth(world, player, WALK_ANIMATION, 0.66);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(80.0, 400.0, 0.54, 0.35);
    block.animation.set_duration_scale(1.0);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
}

/// The walk's update (`func_80800EC8_bsbabykaz`): the floor alignment, the two footsteps, the
/// stick's speed, then the idle when the stick rests and the player is slow, the slide, the fall,
/// the jump and the detonation (the last asked wins).
#[doc(alias = "func_80800EC8_bsbabykaz")]
pub fn walk_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_clockwork_session(world, player);
    world.player_mut(player).align_to_floor_scaled(false, 0.5);
    if world.player(player).animation.is_at(0.47) {
        world.play_sound_random_pitch(player, 0x555, 1.25, 1.35, 10000);
    }
    if world.player(player).animation.is_at(0.97) {
        world.play_sound_random_pitch(player, 0x556, 1.25, 1.35, 10000);
    }
    apply_stick_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead
        && world.player(player).physics.slower_than(3.0)
    {
        next = PlayerStateId::CLOCKWORK_IDLE;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::CLOCKWORK_FALL;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::CLOCKWORK_JUMP;
    }
    if detonation_button(world, player) {
        next = PlayerStateId::CLOCKWORK_DETONATE;
    }
    world.set_state(player, next);
}

/// The walk's row of the state table (`bsbabykaz_entrypoint_10`).
#[doc(alias = "bsbabykaz_entrypoint_10")]
#[doc(alias = "_bsbabykaz_entrypoint_10")]
pub fn walk_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        walk_exit,
        walk_enter,
        walk_update,
        clockwork_interrupt,
    )
}

// ----------------------------------------------------------- idle (0x136)

/// The idle's exit (`func_80801014_bsbabykaz`): the blink stops, the eyes open.
#[doc(alias = "func_80801014_bsbabykaz")]
pub fn idle_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink(player);
    world.open_eyes(player);
    leave_clockwork_session(world, player);
}

/// The idle's enter (`func_80801044_bsbabykaz`): the animation as a loop, the modes, the target
/// speed 0, the blink.
#[doc(alias = "func_80801044_bsbabykaz")]
pub fn idle_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 6.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's update (`func_808010AC_bsbabykaz`): the slide, the fall, then the input's states.
#[doc(alias = "func_808010AC_bsbabykaz")]
pub fn idle_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_clockwork_session(world, player);
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::CLOCKWORK_FALL;
    }
    let next = next_state_from_input(world, player, next);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bsbabykaz_entrypoint_11`).
#[doc(alias = "bsbabykaz_entrypoint_11")]
#[doc(alias = "_bsbabykaz_entrypoint_11")]
pub fn idle_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        clockwork_interrupt,
    )
}

// ------------------------------------------------------- detonate (0x94)

/// Sets the stage; the stages 1 and 2 also set step timer 0 (`MapOptions::SHORT_FUSE`: the short
/// delay) (`func_80801134_bsbabykaz`, K&R).
#[doc(alias = "func_80801134_bsbabykaz")]
pub fn set_stage<W: ClockworkBounds>(world: &mut W, player: PlayerSlot, stage: DetonationStage) {
    if stage == DetonationStage::ALONE || stage == DetonationStage::HANDED_BACK {
        let delay = if world.fuse_map_has(MapOptions::SHORT_FUSE) {
            0.3
        } else {
            2.0
        };
        world
            .player_mut(player)
            .step_timers
            .set(DETONATION_TIMER, delay);
    }
    world.player_mut(player).scratch.words[0] = stage.0;
}

/// The detonation's interrupt (`func_808011EC_bsbabykaz`): `DETONATE` runs the timer out at once;
/// the cutscene's return with the first word 1 hands the player back and ends; a second-stage
/// detonation hands back to the main player and ends.
#[doc(alias = "func_808011EC_bsbabykaz")]
pub fn detonate_interrupt<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == InterruptId::DETONATE {
        world
            .player_mut(player)
            .step_timers
            .set(DETONATION_TIMER, 0.0);
        accept(world, player);
    } else if interrupt == CUTSCENE_RETURN {
        if world.player(player).interrupt.word(0) == 1 {
            world.leave_clockwork_cutscene();
            set_stage(world, player, DetonationStage::DONE);
            accept(world, player);
        }
    } else if interrupt == InterruptId::CODE_94
        && phase(&world.player(player).scratch) == DetonationStage::HANDED_BACK.0
    {
        world.hand_back_from_clockwork();
        set_stage(world, player, DetonationStage::DONE);
    }
}

/// The detonation's exit (`func_808012C4_bsbabykaz`; `func_80091E6C()` gets the player).
#[doc(alias = "func_808012C4_bsbabykaz")]
pub fn detonate_exit<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).control_mask.pop();
    leave_clockwork_session(world, player);
}

/// The detonation's enter (`func_808012EC_bsbabykaz`): the launcher is stored before the
/// explosion reads it; the fuse's music stops and the controls are masked; without a launcher the
/// egg counts down alone, else the launcher is the main player again.
#[doc(alias = "func_808012EC_bsbabykaz")]
pub fn detonate_enter<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    enter_clockwork_session(world, player);
    let launcher = launcher_slot(world);
    world.player_mut(player).egg_fuse.set_launcher(launcher.0);
    explode_clockwork_kazooie(world, player);
    stop_fuse_music(world, player);
    world
        .player_mut(player)
        .control_mask
        .push(ControlMask(0x20));
    if launcher.0 < 0 {
        set_stage(world, player, DetonationStage::ALONE);
    } else {
        world.set_main_player(launcher);
        world.unpark_player(launcher);
        set_stage(world, player, DetonationStage::HANDED_BACK);
    }
}

/// The detonation's update (`func_80801384_bsbabykaz`): the timer runs; unless a control lock, a
/// cutscene or a locked main player hold it, the first stage ends the egg (the end message to the
/// actors of id `0x418` in the clockwork level) and the second stage tells the props around.
#[doc(alias = "func_80801384_bsbabykaz")]
pub fn detonate_update<W: ClockworkBounds>(world: &mut W, player: PlayerSlot) {
    let stage = DetonationStage(phase(&world.player(player).scratch));
    if stage == DetonationStage::DONE {
        return;
    }
    let delta = world.frame_time().delta();
    let block = world.player_mut(player);
    block.step_timers.count_down(DETONATION_TIMER, delta);
    let timer_done = block.step_timers.is_zero(DETONATION_TIMER);
    if world.player(player).control_locks.top() != crate::actors::player::ControlLock::NONE
        || world.in_cutscene()
    {
        return;
    }
    let main = world.main_player();
    if world.player_is_locked(main) {
        return;
    }
    if stage == DetonationStage::ALONE {
        if timer_done {
            let reply = if world.current_level() == END_LEVEL {
                world.send_to_actor_id(END_ACTOR_ID, END_MESSAGE, 0)
            } else {
                0
            };
            if reply != 1 {
                world.end_clockwork_kazooie();
            }
            set_stage(world, player, DetonationStage::DONE);
        }
    } else if stage == DetonationStage::HANDED_BACK && timer_done {
        let position = world.player(player).position.get();
        world.send_message_around(&position, END_MESSAGE, 0);
        world.end_clockwork_kazooie();
        set_stage(world, player, DetonationStage::DONE);
    }
}

/// The detonation's row of the state table (`bsbabykaz_entrypoint_12`).
#[doc(alias = "bsbabykaz_entrypoint_12")]
#[doc(alias = "_bsbabykaz_entrypoint_12")]
pub fn detonate_hook<W: ClockworkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        detonate_exit,
        detonate_enter,
        detonate_update,
        detonate_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_the_originals_words() {
        assert_eq!(DetonationStage::ALONE.0, 1);
        assert_eq!(DetonationStage::HANDED_BACK.0, 2);
        assert_eq!(DetonationStage::DONE.0, 3);
    }

    #[test]
    fn phases_of_other_words_run_no_arm() {
        assert_eq!(FallPhase::of(2), None);
        assert_eq!(JumpPhase::of(3), None);
        assert_eq!(JumpPhase::of(2), Some(JumpPhase::Landing));
    }
}
