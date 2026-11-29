//! The pair's block and the split-off, rejoin and partner functions.
//!
//! Provenance: `overlays/ba/duo.c`, plan `4c/g1/duo.md` F3 (C3). Step K0-a ported the block's
//! accessors (level 0): [`Duo::meeting_requested`] (`baduo_entrypoint_3`), [`Duo::apart`] (`_4`),
//! [`Duo::set_meeting_requested`] (`_10`), [`Duo::set_apart`] (`_11`), [`Duo::set_meeting_point`]
//! (`_8`) and [`Duo::set_meeting_yaw`] (`_9`). The rest of the plan (wave 4c, L5) adds the state
//! ([`Duo::state`], `_1`; [`Duo::free`], `_5`), the link's life ([`init_duo`], `_6`;
//! [`set_duo_state`], `_7`; [`update_duo`], `_13`), the partner ([`duo_partner`], `_2`) and the
//! ways a second player leaves the first ([`split_off_in_first_person`], `_14`; [`split_off`],
//! `_15`, `_17`, `_18`, `_20`; [`split_up`], `_16`; [`rejoin_after_mumbo`], `_19`;
//! [`launch_torpedo_partner`], `_21`), and the shoes' step of the swap
//! ([`take_off_shoes_and_swap`], `_12`). `_0` (the block's size) is dropped. The original's helpers
//! `func_80800008_baduo` (the camera handover), `func_80800C78_baduo` and `func_80800CA8_baduo`
//! are private functions here.
//!
//! Equivalence decisions:
//! - The two flag setters store the low byte of the `int` they get (O1); the port's argument is
//!   the byte (`as u8` at the caller's door), the spec draws the `int` whole.
//! - `baduo_entrypoint_8` is declared with one parameter and copies the point its caller left in
//!   the second argument register (K&R, category D): the port takes the point explicitly.
//! - `baduo_entrypoint_2` is declared without a parameter and returns what the last call left in
//!   the result register: the slot of the other of Banjo and Kazooie, and 0 for another
//!   transformation (category D, [`duo_partner`] returns slot 0 there; DEVIATIONS row). It reads
//!   the player from the register its caller left.
//! - `baduo_entrypoint_12` calls `func_8008E39C()` without an argument: the register still holds
//!   the player (`Player::wears_shoes` of the player).
//! - `baduo_entrypoint_7` stores the state byte as it comes (any byte, \[O2\]) and runs the entry
//!   actions of the states 1 to 4 only.
//! - The splits of `_15`, `_17`, `_18` and `_20` share the partner's spawn and place
//!   ([`split_off`]); each arm keeps its original's order of calls (the oracle compares the log
//!   of the stubbed services in order). `_15`'s camera steps (60) run when the point is farther
//!   than 1e6 (squared) from the player.
//! - What other modules own is called through their service traits (the oracle stubs the
//!   originals); a leaf of 4d or of 4b that main has no service for goes through [`DuoWorld`]:
//!   the camera handover's two steps (`func_801100E4`, `func_80110588`), the link of a player and
//!   its clockwork Kazooie (`_bsfirstp_entrypoint_28`), the egg's fuse (`_bababykaz_entrypoint_8`),
//!   the first-time text (`_sudialog_entrypoint_0`), the goliath's timer
//!   (`_bsstatue_entrypoint_1`) and the message to the pair's listener (`func_80101180`).
//!
//! Glitch candidates (the original goes through a null pointer; the port panics, DEVIATIONS rows):
//! - The camera handover of a player that has no camera: "copy_camera_to_partner: the player of
//!   slot N has no camera".
//! - The clockwork Kazooie's far split without a dynamic camera: "split_off: the clockwork Kazooie
//!   has no dynamic camera".

use crate::actors::framework::messages::Message;
use crate::actors::player::DuoState;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::effects::PlayerEffectsWorld;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::party::swap::set_party_mode;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::vitals::VitalsWorld;
use crate::actors::player::{
    ControlLock, OptionalComponent, PartyMode, PlayerSlot, PlayerStateId, PlayersState, ShoesMode,
    TransformationId,
};
use crate::subsystems::camera::{CameraRef, CameraWorld};
use crate::subsystems::ui::UiWorld;
use crate::world::transit::TransitWorld;
use bt_core::math::angle::yaw_offset_to_point;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::Vec3;
use bt_core::math::vec3::{self, distance_squared};

/// T20 (duo). The pair's block (+0x58, 0x14 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Duo {
    /// +0x00 (T25) \[O2\].
    pub state: DuoState,
    /// +0x01: a meeting point was given (set with the point and the yaw by the state
    /// machine's answers) [O1: `_baduo_entrypoint_10` stores the low byte of its argument]. (P)
    pub meeting_requested: u8,
    /// +0x02: 1 when split, 0 when together [O1: `_baduo_entrypoint_11` stores the low byte]. (P)
    pub apart: u8,
    /// +0x03: padding (O10).
    pub padding_03: u8,
    /// +0x04.
    pub meeting_yaw: f32,
    /// +0x08.
    pub meeting_point: Vec3,
}

/// T21. The four ways a second player leaves the first (4c's `SplitOff`, kept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitOff {
    ClockworkKazooie,
    Partner,
    Mumbo,
    GoldenGoliath,
}

impl Duo {
    /// Whether a meeting point was given.
    #[doc(alias = "baduo_entrypoint_3", alias = "_baduo_entrypoint_3")]
    pub fn meeting_requested(&self) -> u8 {
        self.meeting_requested
    }

    /// Whether the pair is split (1) or together (0).
    #[doc(alias = "baduo_entrypoint_4", alias = "_baduo_entrypoint_4")]
    pub fn apart(&self) -> u8 {
        self.apart
    }

    /// Stores the flag's byte.
    #[doc(alias = "baduo_entrypoint_10", alias = "_baduo_entrypoint_10")]
    pub fn set_meeting_requested(&mut self, value: u8) {
        self.meeting_requested = value;
    }

    /// Stores the flag's byte.
    #[doc(alias = "baduo_entrypoint_11", alias = "_baduo_entrypoint_11")]
    pub fn set_apart(&mut self, value: u8) {
        self.apart = value;
    }

    /// Copies the point the pair meets at.
    #[doc(alias = "baduo_entrypoint_8", alias = "_baduo_entrypoint_8")]
    pub fn set_meeting_point(&mut self, point: &Vec3) {
        self.meeting_point = *point;
    }

    /// Stores the yaw the pair meets at.
    #[doc(alias = "baduo_entrypoint_9", alias = "_baduo_entrypoint_9")]
    pub fn set_meeting_yaw(&mut self, yaw: f32) {
        self.meeting_yaw = yaw;
    }
}

/// What the split-offs ask of the world that is neither the party nor the player block: the
/// camera handover's two steps (4b-3's `copy_camera` and `update_dynamic_camera`, free functions
/// with bounds of their own) and four leaves of 4d (the clockwork Kazooie's fuse, the link of a
/// player and its clockwork Kazooie, the first-time text, the goliath's timer). A narrow trait of
/// this step (4c's rest of `g1/duo`); the concrete `World` implements it by calling the owners.
pub trait DuoWorld {
    /// `func_801100E4` (`subsystems::camera::controller::copy_camera`, 4b-3). Copies the camera
    /// `from` to the camera `to`.
    fn copy_camera(&mut self, to: CameraRef, from: CameraRef);
    /// `func_80110588` (`subsystems::camera::dynamic::update_dynamic_camera`, 4b-3). One step of
    /// a dynamic camera.
    fn step_dynamic_camera(&mut self, camera: CameraRef);
    /// `_bsfirstp_entrypoint_28` (4d, group S5). Links a player and its clockwork Kazooie.
    fn link_clockwork(&mut self, player: PlayerSlot, other: PlayerSlot);
    /// `_bababykaz_entrypoint_8` (4d, group T2). Sets the egg's fuse to 20 seconds and starts its
    /// music or counter.
    fn start_clockwork_fuse(&mut self, player: PlayerSlot);
    /// `_sudialog_entrypoint_0` (4d, `subsystems::dialog`). Shows a first-time text once (the
    /// original's two words: the text and the transformation it is for).
    fn show_first_time_text(&mut self, text: i32, transformation: i32);
    /// `_bsstatue_entrypoint_1` (4d, group S3). Starts the golden goliath's game timer.
    fn start_goliath_timer(&mut self, player: PlayerSlot);
    /// `func_80101180` (`actors::framework::messages::send_to_actor_id`). Sends a message to
    /// every actor of the id.
    fn send_to_actor_id(&mut self, actor_id: i32, message: Message, arg: i32);
}

/// The party's mode while the pair is split up.
const SPLIT_UP: PartyMode = PartyMode(2);
/// The actor id the rejoin and the split-up tell (`func_80101180`'s first argument).
const PAIR_LISTENER: i32 = 0x158;
/// The messages those tell.
const MESSAGE_REJOINED: Message = Message(0x17);
const MESSAGE_SPLIT_UP: Message = Message(0x16);
/// The distance squared beyond which a clockwork Kazooie's camera is stepped to its place.
const FAR_CAMERA: f32 = 1_000_000.0;
/// The camera steps taken for a far partner.
const FAR_CAMERA_STEPS: i32 = 60;
/// The sound of a partner leaving as Mumbo, and of Mumbo's rejoining.
const SOUND_MUMBO_LEAVES: i32 = 0x5A2;
const SOUND_MUMBO_REJOINS: i32 = 0x5A4;
const SOUND_PITCH: f32 = 0.9;
const SOUND_VOLUME: i32 = 0x6D60;
/// The transformations the split-offs make.
const BANJO_KAZOOIE: i32 = 1;
const TORPEDO_KAZOOIE: i32 = 11;
const TORPEDO_BANJO: i32 = 10;
const CLOCKWORK_KAZOOIE: i32 = 0x11;
const MUMBO: i32 = 13;
const GOLDEN_GOLIATH: i32 = 0xE;
const FIRST_TIME_TEXT_CLOCKWORK: i32 = 0xE8;
const FIRST_TIME_TEXT_GOLIATH: i32 = 0x50;

impl Duo {
    /// The link's state byte (no caller in the game).
    #[doc(alias = "baduo_entrypoint_1", alias = "_baduo_entrypoint_1")]
    pub fn state(&self) -> DuoState {
        self.state
    }

    /// The block's end of life (nothing to give back: the block is a field).
    #[doc(alias = "baduo_entrypoint_5", alias = "_baduo_entrypoint_5")]
    pub fn free(&mut self) {}
}

/// Copies the camera of one player to another (`func_80800008_baduo`: `from`'s camera onto
/// `to`'s).
///
/// # Panics
///
/// "copy_camera_to_partner: the player has no camera" where the original hands a null camera on
/// (glitch candidate).
#[doc(alias = "func_80800008_baduo")]
fn copy_camera_to_partner<W: PlayerWorld + DuoWorld>(
    world: &mut W,
    from: PlayerSlot,
    to: PlayerSlot,
) {
    let target = world.camera_of(to).unwrap_or_else(|| {
        panic!(
            "copy_camera_to_partner: the player of slot {} has no camera",
            to.0
        )
    });
    let source = world.camera_of(from).unwrap_or_else(|| {
        panic!(
            "copy_camera_to_partner: the player of slot {} has no camera",
            from.0
        )
    });
    world.copy_camera(target, source);
}

/// The other of Banjo and Kazooie's slot; 0 for another transformation (the K&R call leaves the
/// register, category D: the port returns the 0 the original's register holds).
#[doc(alias = "baduo_entrypoint_2", alias = "_baduo_entrypoint_2")]
pub fn duo_partner<W: PlayersState + PlayerWorld>(world: &mut W, player: PlayerSlot) -> PlayerSlot {
    match world.transformation_of(player) {
        TransformationId::BANJO => world.players().slot_of(TransformationId::KAZOOIE),
        TransformationId::KAZOOIE => world.players().slot_of(TransformationId::BANJO),
        _ => PlayerSlot(0),
    }
}

/// Starts the link of a new player: nothing met, together, and the state the party's mode says
/// (`baduo_entrypoint_6`).
#[doc(alias = "baduo_entrypoint_6", alias = "_baduo_entrypoint_6")]
pub fn init_duo<W: PlayersState + PlayerWorld + AbilitiesWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let duo = &mut world.player_mut(player).duo;
    duo.set_meeting_requested(0);
    duo.set_apart(0);
    duo.set_meeting_yaw(0.0);
    vec3::clear(&mut duo.meeting_point);
    duo.state = DuoState::NONE;
    let pair = matches!(
        world.transformation_of(player),
        TransformationId::BANJO | TransformationId::KAZOOIE
    );
    let state = if pair && world.players().party.mode() == SPLIT_UP {
        DuoState::CAN_REJOIN
    } else {
        DuoState::TOGETHER
    };
    set_duo_state(world, player, state);
}

/// Stores the link's state, as it comes (any byte \[O2\]), and runs the entry actions of the states
/// 1 to 4 (`baduo_entrypoint_7`).
#[doc(alias = "baduo_entrypoint_7", alias = "_baduo_entrypoint_7")]
pub fn set_duo_state<W: PlayersState + PlayerWorld + AbilitiesWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
    state: DuoState,
) {
    world.player_mut(player).duo.state = state;
    enter_duo_state(world, player);
}

/// The entry actions of the state the block holds.
fn enter_duo_state<W: PlayersState + PlayerWorld + AbilitiesWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    match world.player(player).duo.state {
        DuoState::TOGETHER => {
            let block = world.player_mut(player);
            block.duo.set_apart(0);
            block.switches.set(OptionalComponent::Duo, 0);
        }
        DuoState::SPLIT => {
            let duo = &mut world.player_mut(player).duo;
            duo.set_meeting_requested(0);
            duo.set_apart(1);
        }
        DuoState::CAN_REJOIN => {
            let controlled = world.is_controlled(player);
            let block = world.player_mut(player);
            block.common.set_push_switches(u8::from(controlled), 1);
            block.switches.set(OptionalComponent::Duo, 1);
        }
        DuoState::REJOINING => {
            world.set_shoes(player, ShoesMode(1));
            let main = world.players().main();
            world
                .player_mut(main)
                .set_control_lock(ControlLock::LISTENING);
        }
        _ => {}
    }
}

/// Takes the shoes off when they are worn and starts the swap (`baduo_entrypoint_12`). The
/// original's `func_8008E39C` has no argument: the register still holds the player.
#[doc(alias = "baduo_entrypoint_12", alias = "_baduo_entrypoint_12")]
pub fn take_off_shoes_and_swap<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + AbilitiesWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + TransitWorld
        + VitalsWorld
        + UiWorld,
{
    if world.player(player).wears_shoes() {
        world.set_shoes(player, ShoesMode(2));
    }
    world.start_swap();
}

/// The per-frame step of the link (`baduo_entrypoint_13`): the state 3 goes on to 4 when Banjo may
/// rejoin; the state 4 rejoins once the main player is locked to listen.
#[doc(alias = "baduo_entrypoint_13", alias = "_baduo_entrypoint_13")]
pub fn update_duo<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + AbilitiesWorld
        + AppearanceWorld
        + CameraWorld
        + DuoWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerInputWorld
        + PlayerWorld
        + StateMachineWorld
        + VitalsWorld,
{
    let current = world.players().main();
    let state = world.player(player).duo.state;
    match state {
        DuoState::CAN_REJOIN => {
            if world.transformation_of(player) == TransformationId::BANJO
                && world.can_rejoin(player)
            {
                set_duo_state(world, player, DuoState::REJOINING);
            }
        }
        DuoState::REJOINING if world.control_lock_of(current) == ControlLock::LISTENING => {
            rejoin(world, player, current);
        }
        _ => {}
    }
}

/// The rejoin: the partner goes, the pair is together, control and camera come back, and Banjo
/// turns to where the partner was.
fn rejoin<W>(world: &mut W, player: PlayerSlot, current: PlayerSlot)
where
    W: PlayersState
        + AbilitiesWorld
        + AppearanceWorld
        + CameraWorld
        + DuoWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + VitalsWorld,
{
    let other = duo_partner(world, player);
    let own = world.player(player).slot;
    if current == own {
        let kazooie = world.players().slot_of(TransformationId::KAZOOIE);
        world.unpark_player(kazooie);
        world
            .player_mut(current)
            .set_control_lock(ControlLock::NONE);
    } else {
        world.unpark_player(own);
        world
            .player_mut(current)
            .set_control_lock(ControlLock::NONE);
        world.player_mut(own).set_control_lock(ControlLock::NONE);
    }
    world.set_backpack_pose(player, 1);
    set_party_mode(world, PartyMode::TOGETHER);
    world.players_mut().set_main(own);
    let from = world.transformation_of(player);
    world.refill_health_on_change(from, TransformationId(BANJO_KAZOOIE as u8));
    world.set_transformation(player, TransformationId(BANJO_KAZOOIE as u8));
    world.player_mut(own).common.set_push_switches(0, 1);
    if current != own {
        copy_camera_to_partner(world, other, own);
    }
    let yaw = world.player(player).yaw.get();
    let other_at = world.player_position_of(other);
    let player_at = world.player(player).position.get();
    world.remove_player(other);
    world.player_mut(player).common.set_push_switches(1, 1);
    world.show_slot_view(own.0);
    set_duo_state(world, player, DuoState::TOGETHER);
    let turned = abs_f32(yaw_offset_to_point(&player_at, &other_at, yaw));
    world.set_state(
        player,
        PlayerStateId(if turned > 90.0 { 0x69 } else { 0x6A }),
    );
    world.send_to_actor_id(PAIR_LISTENER, MESSAGE_REJOINED, 0);
}

/// Restarts the world as the transformation and tells the health display
/// (`func_80800C78_baduo`; its first parameter, the player, is not used).
#[doc(alias = "func_80800C78_baduo")]
fn restart_with_display<W: TransitWorld + UiWorld>(world: &mut W, transformation: i32) {
    world.restart_as(TransformationId(transformation as u8));
    world.request_transformation_change(transformation as u32);
}

/// Refills the health for the change from one player's transformation to the other's
/// (`func_80800CA8_baduo`).
#[doc(alias = "func_80800CA8_baduo")]
fn refill_health_on_change<W: PlayerWorld + VitalsWorld>(
    world: &mut W,
    from: PlayerSlot,
    to: PlayerSlot,
) {
    let (from, to) = (world.transformation_of(from), world.transformation_of(to));
    world.refill_health_on_change(from, to);
}

/// Spawns the partner of the player and puts it at the point: the beginning of every split-off.
fn spawn_split_partner<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    own: PlayerSlot,
    at: &Vec3,
) -> PlayerSlot {
    let partner = world.spawn_partner(own);
    world.place(partner, at);
    partner
}

/// Splits the partner off in the first person: a clockwork Kazooie beside, in its first state
/// (`baduo_entrypoint_14`).
#[doc(alias = "baduo_entrypoint_14", alias = "_baduo_entrypoint_14")]
pub fn split_off_in_first_person<W>(world: &mut W, player: PlayerSlot, at: &Vec3)
where
    W: PlayersState
        + AppearanceWorld
        + CameraWorld
        + DuoWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld,
{
    let own = world.player(player).slot;
    let partner = spawn_split_partner(world, own, at);
    world.set_transformation(partner, TransformationId(CLOCKWORK_KAZOOIE as u8));
    world.reload_model(partner);
    copy_camera_to_partner(world, player, partner);
    world.start_clockwork_fuse(partner);
    world.set_state(partner, PlayerStateId(0x139));
    let (yaw, ideal) = {
        let yaw = &world.player(player).yaw;
        (yaw.get(), yaw.ideal())
    };
    let turning = &mut world.player_mut(partner).yaw;
    turning.set(yaw);
    turning.set_ideal(ideal);
    world.player_mut(partner).egg_fuse.unknown_00 = own.0 as u8;
    world.link_clockwork(player, partner);
    world.show_slot_view(partner.0);
    world.player_mut(player).common.set_push_switches(0, 1);
}

/// The player splits up with the partner: both face the same way, the partner gets the camera,
/// both are split and the pair's place is kept (`baduo_entrypoint_16`).
#[doc(alias = "baduo_entrypoint_16", alias = "_baduo_entrypoint_16")]
pub fn split_up<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + AbilitiesWorld
        + CameraWorld
        + DuoWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + VitalsWorld,
{
    let own = world.player(player).slot;
    let partner = world.spawn_partner(own);
    let yaw = world.player(player).yaw.get();
    world.player_mut(player).yaw.set_ideal(yaw);
    let turning = &mut world.player_mut(partner).yaw;
    turning.set_ideal(yaw);
    turning.apply_ideal();
    world.set_state(partner, PlayerStateId(0xBA));
    copy_camera_to_partner(world, player, partner);
    set_duo_state(world, partner, DuoState::SPLIT);
    set_duo_state(world, player, DuoState::SPLIT);
    set_party_mode(world, SPLIT_UP);
    let meeting = world.player(player).duo.meeting_point;
    world.leave_at(TransformationId(10), &meeting);
    let meeting_yaw = world.player(player).duo.meeting_yaw;
    world.players_mut().party.set_left_yaw(meeting_yaw);
    world.refill_health_on_change(TransformationId(1), TransformationId(10));
    world.refill_health_on_change(TransformationId(1), TransformationId(11));
    world.park_member(partner);
    world.set_main_player(world.player(player).slot);
    world.send_to_actor_id(PAIR_LISTENER, MESSAGE_SPLIT_UP, 0);
}

/// Mumbo's rejoining: the player gets control back, Mumbo is removed and the player restarts as
/// Banjo-Kazooie (`baduo_entrypoint_19`).
#[doc(alias = "baduo_entrypoint_19", alias = "_baduo_entrypoint_19")]
pub fn rejoin_after_mumbo<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + CameraWorld
        + DuoWorld
        + PartyWorld
        + PlayerWorld
        + PlayerEffectsWorld
        + TransitWorld
        + UiWorld
        + VitalsWorld,
{
    let mumbo = world.players().slot_of(TransformationId(0xD));
    world.player_mut(player).set_control_lock(ControlLock::NONE);
    world.player_mut(player).common.set_push_switches(1, 1);
    let own = world.player(player).slot;
    world.unpark_player(own);
    copy_camera_to_partner(world, mumbo, player);
    world.set_main_player(own);
    refill_health_on_change(world, mumbo, player);
    world.remove_player(mumbo);
    restart_with_display(world, BANJO_KAZOOIE);
    world.play_sound(player, SOUND_MUMBO_REJOINS, SOUND_PITCH, SOUND_VOLUME);
}

/// Splits off the partner as Kazooie in a torpedo (`baduo_entrypoint_21`).
#[doc(alias = "baduo_entrypoint_21", alias = "_baduo_entrypoint_21")]
pub fn launch_torpedo_partner<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + AppearanceWorld
        + CameraWorld
        + DuoWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + UiWorld
        + VitalsWorld,
{
    set_party_mode(world, PartyMode::SWAPPING);
    let own = world.player(player).slot;
    let partner = world.spawn_partner(own);
    let at = world.player(player).position.get();
    world.place(partner, &at);
    world.set_transformation(player, TransformationId(TORPEDO_BANJO as u8));
    world.set_transformation(partner, TransformationId(TORPEDO_KAZOOIE as u8));
    world.reload_model(partner);
    let yaw = world.player(player).yaw.get();
    world.player_mut(player).yaw.set_ideal(yaw);
    let turning = &mut world.player_mut(partner).yaw;
    turning.set_ideal(yaw);
    turning.apply_ideal();
    world.players_mut().set_main(partner);
    world.set_state(partner, PlayerStateId(0x153));
    world.show_slot_view(partner.0);
    copy_camera_to_partner(world, player, partner);
    world.park_member(own);
    world.player_mut(player).common.set_push_switches(0, 1);
    world.set_shared_health(1);
    world.hold_health_display(true);
    world.request_health_hide();
    world.player_mut(partner).talon_torpedo.restart();
}

/// One of the four ways a second player leaves the first (`baduo_entrypoint_15`, `_17`, `_18`
/// and `_20`): what each does is in its arm, in the original's order. `yaw` is used by
/// [`SplitOff::GoldenGoliath`] only.
///
/// # Panics
///
/// "split_off: the clockwork Kazooie has no dynamic camera" where the original steps a null
/// camera (glitch candidate).
#[doc(alias = "baduo_entrypoint_15", alias = "_baduo_entrypoint_15")]
#[doc(alias = "baduo_entrypoint_17", alias = "_baduo_entrypoint_17")]
#[doc(alias = "baduo_entrypoint_18", alias = "_baduo_entrypoint_18")]
#[doc(alias = "baduo_entrypoint_20", alias = "_baduo_entrypoint_20")]
pub fn split_off<W>(world: &mut W, player: PlayerSlot, how: SplitOff, at: &Vec3, yaw: f32)
where
    W: PlayersState
        + AppearanceWorld
        + CameraWorld
        + DuoWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerWorld
        + PlayerEffectsWorld
        + StateMachineWorld
        + TransitWorld
        + UiWorld
        + VitalsWorld,
{
    let own = world.player(player).slot;
    match how {
        SplitOff::ClockworkKazooie => {
            let partner = spawn_split_partner(world, own, at);
            world.set_transformation(partner, TransformationId(CLOCKWORK_KAZOOIE as u8));
            world.reload_model(partner);
            world.start_clockwork_fuse(partner);
            copy_camera_to_partner(world, player, partner);
            let camera = world.dynamic_camera_of(partner);
            let player_at = world.player(player).position.get();
            if distance_squared(at, &player_at) > FAR_CAMERA {
                let camera =
                    camera.expect("split_off: the clockwork Kazooie has no dynamic camera");
                for _ in 0..FAR_CAMERA_STEPS {
                    world.step_dynamic_camera(camera);
                }
            }
            world.set_state(partner, PlayerStateId(0x136));
            world.set_main_player(partner);
            world.player_mut(player).common.set_push_switches(0, 1);
            world.park_member(world.player(player).slot);
            let waiting = world.drone_state(player, DroneRequest::WaitForClockwork);
            world.set_state(player, waiting);
            world.show_first_time_text(FIRST_TIME_TEXT_CLOCKWORK, 0xC);
            restart_with_display(world, CLOCKWORK_KAZOOIE);
            refill_health_on_change(world, player, partner);
            let partner_own = world.player(partner).slot;
            world
                .players_mut()
                .set_previous(partner_own.0, CLOCKWORK_KAZOOIE);
        }
        SplitOff::Partner => {
            let player_at = world.player(player).position.get();
            let partner = spawn_split_partner(world, own, at);
            world.set_state(partner, PlayerStateId(1));
            world
                .player_mut(partner)
                .set_control_lock_at(ControlLock::LISTENING, &player_at);
        }
        SplitOff::Mumbo => {
            let partner = spawn_split_partner(world, own, at);
            world.set_transformation(partner, TransformationId(MUMBO as u8));
            world.reload_model(partner);
            world.set_state(partner, PlayerStateId(0xE5));
            copy_camera_to_partner(world, player, partner);
            world.player_mut(player).common.set_push_switches(0, 1);
            world.set_main_player(partner);
            world.park_member(world.player(player).slot);
            world
                .player_mut(player)
                .set_control_lock_at(ControlLock::LISTENING, at);
            let turning = &mut world.player_mut(partner).yaw;
            turning.set_ideal(0.0);
            turning.apply_ideal();
            restart_with_display(world, MUMBO);
            refill_health_on_change(world, player, partner);
            world.play_sound(player, SOUND_MUMBO_LEAVES, SOUND_PITCH, SOUND_VOLUME);
        }
        SplitOff::GoldenGoliath => {
            let partner = spawn_split_partner(world, own, at);
            copy_camera_to_partner(world, player, partner);
            world.set_transformation(partner, TransformationId(GOLDEN_GOLIATH as u8));
            world.reload_model(partner);
            let turning = &mut world.player_mut(partner).yaw;
            turning.set_ideal(yaw);
            turning.apply_ideal();
            world.start_goliath_timer(player);
            world.set_state(partner, PlayerStateId(0xF9));
            world.set_main_player(partner);
            world.park_member(world.player(player).slot);
            world
                .player_mut(player)
                .set_control_lock_at(ControlLock::LISTENING, at);
            world.player_mut(player).common.set_push_switches(0, 1);
            world.show_first_time_text(FIRST_TIME_TEXT_GOLIATH, GOLDEN_GOLIATH);
            restart_with_display(world, GOLDEN_GOLIATH);
            refill_health_on_change(world, player, partner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_setter_reaches_its_own_getter_only() {
        let mut duo = Duo::default();
        duo.set_meeting_requested(1);
        assert_eq!((duo.meeting_requested(), duo.apart()), (1, 0));
        duo.set_apart(0xFF);
        duo.set_meeting_requested(0);
        assert_eq!((duo.meeting_requested(), duo.apart()), (0, 0xFF));
    }

    #[test]
    fn the_state_is_handed_out_as_stored_and_the_end_of_life_leaves_the_block_alone() {
        let mut duo = Duo {
            state: DuoState(0xFF),
            apart: 1,
            ..Duo::default()
        };
        assert_eq!(duo.state(), DuoState(0xFF));
        duo.free();
        assert_eq!((duo.state(), duo.apart()), (DuoState(0xFF), 1));
    }

    #[test]
    fn the_point_and_the_yaw_are_stored_whole() {
        let mut duo = Duo::default();
        duo.set_meeting_point(&Vec3 {
            x: 1.0,
            y: -2.0,
            z: 3.5,
        });
        duo.set_meeting_yaw(-0.25);
        assert_eq!(
            duo.meeting_point,
            Vec3 {
                x: 1.0,
                y: -2.0,
                z: 3.5
            }
        );
        assert_eq!(duo.meeting_yaw, -0.25);
    }
}
