//! The parked members of the party and the places they were left at.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/party_members.md` fills it in
//! its own step. Wave 4c's step K0-E ports [`restore_camera`] (`func_800F8D80`), which K0-a
//! deferred for want of a constructible roster. Wave 4c's step K1a ports the members' accessors
//! that call the search `Party::parked` (`func_800F88A0`): [`Party::member_is_parked`]
//! (`func_800F8DA8`), [`Party::parked_map`] (`func_800F8A5C`), [`Party::unpark`]
//! (`func_800F8E78`), [`Party::set_controlled`] (`func_800F9070`) and
//! [`Party::follower_transformation`] (`func_800F929C`).
//!
//! Step K1b ports the rest of the file: [`unpark_player`] (`func_800F8EBC`), [`place_beside`]
//! (`func_800F9240`), [`rest_form_of`] (`func_800F9214`), [`record_member`] (`func_800F8914`),
//! [`park_member`] (`func_800F8EE4`) and [`respawn_parked_members`] (`func_800F8B94`).
//!
//! Equivalence decisions of step K1b:
//! - The plan's private functions are `pub` (the oracle's adapter lives in another crate).
//! - `_plcamera_entrypoint_14` (the player's dynamic camera's position and rotation, which the
//!   parked member keeps) has no method on main: [`MemberCameraWorld::player_camera_pose`]
//!   declares it.
//! - The original's "record" is a vector element: `record_member` takes its index.
//! - `func_800F8EE4` goes through the vector's `push_back`, which needs the vector; the port
//!   panics "park_member: the party holds no vector of members" where the party has none
//!   (before `init_party`; the original's `vector_push_back` reads through NULL; glitch
//!   candidate).
//! - The respawn calls the spawn, the transformation change, the placement, the rotation, the
//!   duo and the forced state through the world's services (`PartyWorld`, `PlayerWorld`,
//!   `StateMachineWorld`), whose bodies are other steps'.
//!
//! Equivalence decisions (plan C6, C11, C13):
//! - Every original takes the transformation id in the register its caller left (K&R: no
//!   parameter is declared, `func_800F88A0` receives the register as it is); here it is a
//!   parameter.
//! - `func_800F8A5C` and `func_800F9070` go on through NULL where the party holds no member of
//!   the id (the first reads a halfword at +0x22 of address 0, the second stores a byte at address
//!   1): the port panics there with a message of its own (glitch candidates, DEVIATIONS).
//! - The parked members' vector is a `Vec`; its erase keeps the order (`Vec::remove`), as the
//!   original's erase moves the tail down.

use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::api::state::in_first_person_family;
use crate::actors::player::party::Party;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::CameraWorld;
use crate::world::manager::ManagerWorld;
use bt_core::math::vec3::Vec3;

/// T10 (party_members). A member of the party that is not played now (0x3C bytes of
/// `D_801354F0`'s vector). Replaces 4c's T31 with the bytes +0x02 to +0x20 named (L1).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ParkedMember {
    pub transformation: TransformationId, // +0x00
    /// +0x01 [O1: `func_800F9070` stores its argument as it comes].
    pub controlled: u8,
    /// +0x02: how the member rests: 1, or 2 when it was in a resting state (`func_800F9214`) \[O2: newtype\].
    pub rest: RestForm,
    /// +0x03: padding inside the element (O10: travels with the element, nothing reads it).
    pub padding_03: u8,
    /// +0x04, +0x10: the camera's two vectors (`_plcamera_entrypoint_14` fills them, `_12` restores them).
    pub camera: [Vec3; 2],
    /// +0x1C, +0x1D: the common state's bytes +0x55 and +0x54 (`func_800A3360`, `func_800A3354`:
    /// the player pushes others apart, can be pushed), restored through
    /// `CommonState::set_bytes_54` \[O1: stored as they come\]. (P: group 2 names the bytes)
    pub pushes_others: u8,
    pub pushable: u8,
    /// +0x1E, +0x1F: padding (O10).
    pub padding_1e: [u8; 2],
    /// +0x20: written 2 when parked; nothing reads it (O10: kept, the element is compared whole).
    pub parked_mark: u8,
    pub entrance: u8,   // +0x21 (the halfword `func_800EA090` gives, its low byte)
    pub map: i16,       // +0x22 (4b's map id, its low halfword)
    pub position: Vec3, // +0x24
    pub rotation: Vec3, // +0x30
}

/// T11. How a parked member rests (+0x02) [O2: `func_800F9214` writes 1 or 2; the respawn
/// switch has no default].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RestForm(pub u8);
impl RestForm {
    pub const PLAIN: Self = Self(1);
    pub const RESTING: Self = Self(2);
}

/// The party's mode while Banjo and Kazooie are split up.
const SPLIT_UP: PartyMode = PartyMode(2);

impl Party {
    /// Whether a member of the transformation is parked.
    #[doc(alias = "func_800F8DA8")]
    pub fn member_is_parked(&self, who: TransformationId) -> bool {
        self.parked(who).is_some()
    }

    /// The map the parked member of the transformation was parked in.
    ///
    /// # Panics
    ///
    /// "parked_map: no parked member of that transformation" where the original reads through
    /// NULL (glitch candidate).
    #[doc(alias = "func_800F8A5C")]
    pub fn parked_map(&self, who: TransformationId) -> i16 {
        self.parked(who)
            .expect("parked_map: no parked member of that transformation")
            .map
    }

    /// Removes the first parked member of the transformation; the others keep their order.
    /// Nothing for a transformation that is not parked.
    #[doc(alias = "func_800F8E78")]
    pub fn unpark(&mut self, who: TransformationId) {
        let Some(members) = self.members.as_mut() else {
            return;
        };
        if let Some(at) = members
            .iter()
            .position(|member| member.transformation == who)
        {
            members.remove(at);
        }
    }

    /// Stores the parked member's "controlled" byte, the argument as it comes (its low byte).
    ///
    /// # Panics
    ///
    /// "set_controlled: no parked member of that transformation" where the original stores
    /// through NULL (glitch candidate).
    #[doc(alias = "func_800F9070")]
    pub fn set_controlled(&mut self, who: TransformationId, controlled: u8) {
        let member = self
            .members
            .as_mut()
            .and_then(|members| {
                members
                    .iter_mut()
                    .find(|member| member.transformation == who)
            })
            .expect("set_controlled: no parked member of that transformation");
        member.controlled = controlled;
    }

    /// The transformation the follower has: Kazooie (0xB) while the party is split up (the mode
    /// is 2), else Banjo-Kazooie (1) \[D\].
    #[doc(alias = "func_800F929C")]
    pub fn follower_transformation(&self) -> TransformationId {
        if self.mode() == SPLIT_UP {
            TransformationId::KAZOOIE
        } else {
            TransformationId::BANJO_KAZOOIE
        }
    }
}

/// Gives a player's camera the two vectors a parked member kept (`_plcamera_entrypoint_14` filled
/// them): queues a placement of the camera at the first, with the second as its rotation. The
/// member is an index of the party's parked members.
///
/// `pub` although the plan keeps it private: its caller, `restore_member_camera`
/// (`func_800F8D50`), is a later step's.
///
/// # Panics
///
/// "restore_camera: no parked member at that index" where the original reads through a NULL
/// record (the party holds no members, or fewer than the index asks for; glitch candidate).
#[doc(alias = "func_800F8D80")]
pub fn restore_camera<W: PlayersState + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    member: usize,
) {
    let [position, rotation] = world
        .players()
        .party
        .members
        .as_deref()
        .and_then(|members| members.get(member))
        .map(|member| member.camera)
        .expect("restore_camera: no parked member at that index");
    world.queue_camera_placement(player, &position, &rotation);
}

/// What the parked members' record needs of the camera beside [`CameraWorld`]: declared by step
/// K1b (narrow; the owner is 4b's `pl/camera`, whose facade asks the player's camera for the
/// dynamic camera's pose).
pub trait MemberCameraWorld {
    /// The position and the rotation of the player's dynamic camera (`_plcamera_entrypoint_14`:
    /// `func_80110848` of the controller's dynamic camera, `DynamicCamera::pose`).
    fn player_camera_pose(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
}

/// Lets go of the parked member of the player's transformation (`func_800F8EBC`).
#[doc(alias = "func_800F8EBC")]
pub fn unpark_player<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let who = world.player(player).common.transformation();
    world.players_mut().party.unpark(who);
}

/// A point beside the player, 200 away along x and z (`func_800F9240`; the original writes it
/// through a pointer).
#[doc(alias = "func_800F9240")]
pub fn place_beside<W: PlayersState>(world: &W, player: PlayerSlot) -> Vec3 {
    let at = world.player(player).position();
    Vec3::new(at.x + 200.0, at.y, at.z + 200.0)
}

/// How a player rests: resting if it is in the first-person family of states, else plain
/// (`func_800F9214`).
#[doc(alias = "func_800F9214")]
pub fn rest_form_of<W: PlayersState>(world: &W, player: PlayerSlot) -> RestForm {
    if in_first_person_family(world, player) {
        RestForm::RESTING
    } else {
        RestForm::PLAIN
    }
}

/// Writes what the parked member `member` keeps of `player` (`func_800F8914`): the position, the
/// rotation, the camera's pose, how it rests, its transformation, whether it is played, the map
/// and the entrance, the parked mark 2 and the two push bytes. The padding bytes stay.
///
/// # Panics
///
/// "record_member: no parked member at that index" for an index the vector does not hold (the
/// original writes beside it).
#[doc(alias = "func_800F8914")]
pub fn record_member<W: PlayersState + ManagerWorld + MemberCameraWorld>(
    world: &mut W,
    member: usize,
    player: PlayerSlot,
) {
    let (position, rotation) = {
        let block = world.player(player);
        (block.position(), block.rotation())
    };
    let camera = world.player_camera_pose(player);
    let rest = rest_form_of(world, player);
    let block = world.player(player);
    let transformation = block.common.transformation();
    let (pushable, pushes_others) = (block.common.pushable(), block.common.pushes_others());
    let controlled = world
        .players()
        .is_controlled_in(player, world.current_level());
    let map = world.current_map();
    let entrance = world.map_entrance();
    let record = world
        .players_mut()
        .party
        .members
        .as_mut()
        .and_then(|members| members.get_mut(member))
        .expect("record_member: no parked member at that index");
    record.position = position;
    record.rotation = rotation;
    record.camera = [camera.0, camera.1];
    record.rest = rest;
    record.transformation = transformation;
    record.controlled = u8::from(controlled);
    record.map = map.0 as i16;
    record.entrance = entrance as u8;
    record.parked_mark = 2;
    record.pushable = pushable;
    record.pushes_others = pushes_others;
}

/// Parks a player: its member's record is written, a new member is added for a transformation
/// that has none (`func_800F8EE4`).
///
/// # Panics
///
/// "park_member: the party holds no vector of members" before the party's init (the original's
/// `vector_push_back` reads through NULL; glitch candidate).
#[doc(alias = "func_800F8EE4")]
pub fn park_member<W: PlayersState + ManagerWorld + MemberCameraWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let who = world.player(player).common.transformation();
    let members = world
        .players_mut()
        .party
        .members
        .as_mut()
        .expect("park_member: the party holds no vector of members");
    let index = match members
        .iter()
        .position(|member| member.transformation == who)
    {
        Some(index) => index,
        None => {
            members.push(ParkedMember::default());
            members.len() - 1
        }
    };
    record_member(world, index, player);
}

/// Brings back every parked member that waits in the current map (`func_800F8B94`): a new player
/// takes the member's transformation, push bytes, place and rotation (the place Banjo or
/// Kazooie was left at if a member died, for these two), is made the main player if it was
/// played, lets the duo rejoin unless the party is together, rests as it did, and gets its camera
/// back if it was played.
#[doc(alias = "func_800F8B94")]
pub fn respawn_parked_members<
    W: PlayersState + ManagerWorld + CameraWorld + PartyWorld + PlayerWorld + StateMachineWorld,
>(
    world: &mut W,
) {
    let count = world
        .players()
        .party
        .members
        .as_ref()
        .map_or(0, |members| members.len());
    for member in 0..count {
        respawn_member(world, member);
    }
}

/// The party's member that comes back, if the map is the one it was parked in.
fn respawn_member<
    W: PlayersState + ManagerWorld + CameraWorld + PartyWorld + PlayerWorld + StateMachineWorld,
>(
    world: &mut W,
    index: usize,
) {
    let record = |world: &W| {
        world
            .players()
            .party
            .members
            .as_ref()
            .and_then(|members| members.get(index))
            .expect("respawn_member: no parked member at that index")
            .clone()
    };
    let member = record(world);
    if i32::from(world.current_map().0) != i32::from(member.map) {
        return;
    }
    let slot = world.spawn_player(0);
    world.become_transformation(slot, member.transformation);
    world
        .player_mut(slot)
        .common
        .set_push_switches(member.pushable, member.pushes_others);
    let party = &world.players().party;
    let is_pair = member.transformation == TransformationId::BANJO
        || member.transformation == TransformationId::KAZOOIE;
    let at = if party.member_died != 0 && is_pair {
        if member.transformation == TransformationId::BANJO {
            party.banjo_left_at
        } else {
            party.kazooie_left_at
        }
    } else {
        member.position
    };
    world.place(slot, &at);
    world.set_rotation(slot, &member.rotation);
    if member.controlled != 0 {
        world.players_mut().set_main(slot);
    }
    if world.players().party.mode != PartyMode::TOGETHER && is_pair {
        world.let_duo_rejoin(slot);
    }
    if member.rest == RestForm::RESTING {
        world.force_state(slot, 2);
    }
    if member.controlled != 0 {
        restore_camera(world, slot, index);
    }
}
