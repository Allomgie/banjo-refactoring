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
use crate::actors::player::party::Party;
use crate::subsystems::camera::CameraWorld;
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
