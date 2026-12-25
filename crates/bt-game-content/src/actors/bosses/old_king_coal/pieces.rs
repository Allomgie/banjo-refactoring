//! What Old King Coal throws: his arms and his head (entry points 1 to 3 of `chboilerboss`).
//!
//! A piece appears where he stands when he throws it. In its first frame it takes itself off his
//! body: the bit that shows it on him goes, and the bit that marks it as lost comes. Then it flies
//! along its animation, rattles, and fades when the animation has ended.

use super::{OVERLAY, OldKingCoalServices, data, flags};
use crate::actor_ids::{OLD_KING_COAL_HEAD, OLD_KING_COAL_LEFT_ARM, OLD_KING_COAL_RIGHT_ARM};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::{Marker, MarkerId, MarkerPacked};
use bt_game_core::actors::framework::world::ActorWorld;

/// A piece of his that he can throw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    LeftArm,
    RightArm,
    Head,
}

impl Piece {
    /// The three, in the order he throws them.
    pub const ALL: [Piece; 3] = [Piece::LeftArm, Piece::RightArm, Piece::Head];

    /// The kind that flies when he has thrown it.
    pub fn actor_id(self) -> ActorId {
        match self {
            Piece::LeftArm => OLD_KING_COAL_LEFT_ARM,
            Piece::RightArm => OLD_KING_COAL_RIGHT_ARM,
            Piece::Head => OLD_KING_COAL_HEAD,
        }
    }

    /// The piece of a kind; `None` for another kind.
    pub fn of_actor_id(id: ActorId) -> Option<Piece> {
        Piece::ALL.into_iter().find(|piece| piece.actor_id() == id)
    }

    /// Whether his marker says that he still has it.
    pub fn is_on(self, marker: MarkerPacked) -> bool {
        match self {
            Piece::LeftArm => marker.marker_bit_13(),
            Piece::RightArm => marker.marker_bit_12(),
            Piece::Head => marker.marker_bit_11(),
        }
    }

    /// Puts it on him or takes it off.
    pub fn set_on(self, marker: &mut MarkerPacked, on: bool) {
        match self {
            Piece::LeftArm => marker.set_marker_bit_13(on),
            Piece::RightArm => marker.set_marker_bit_12(on),
            Piece::Head => marker.set_marker_bit_11(on),
        }
    }

    /// Its bit among the [`lost_pieces`].
    fn lost_bit(self) -> u32 {
        match self {
            Piece::LeftArm => 1,
            Piece::RightArm => 2,
            Piece::Head => 4,
        }
    }
}

/// The pieces he has lost, a bit each: what his hit test is asked with
/// ([`Marker::hit_test_parts`]).
fn lost_pieces(marker: &Marker) -> u32 {
    marker.hit_test_parts()
}

/// The pieces with the actor ids they are registered under.
pub fn piece_kinds<W: OldKingCoalServices>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = |address, info| KindEntry {
        data: kind_data(OVERLAY, address),
        info,
    };
    vec![
        (
            OLD_KING_COAL_LEFT_ARM,
            entry(0x8080_2C54, left_arm_info::<W>),
        ),
        (
            OLD_KING_COAL_RIGHT_ARM,
            entry(0x8080_2C9C, right_arm_info::<W>),
        ),
        (OLD_KING_COAL_HEAD, entry(0x8080_2CE4, head_info::<W>)),
    ]
}

/// The left arm's descriptor.
#[doc(alias = "chboilerboss_entrypoint_1")]
pub fn left_arm_info<W: OldKingCoalServices>() -> ActorInfo<W> {
    piece_info(Piece::LeftArm)
}

/// The right arm's descriptor.
#[doc(alias = "chboilerboss_entrypoint_2")]
pub fn right_arm_info<W: OldKingCoalServices>() -> ActorInfo<W> {
    piece_info(Piece::RightArm)
}

/// The head's descriptor.
#[doc(alias = "chboilerboss_entrypoint_3")]
pub fn head_info<W: OldKingCoalServices>() -> ActorInfo<W> {
    piece_info(Piece::Head)
}

/// The three descriptors have the same hooks.
fn piece_info<W: OldKingCoalServices>(piece: Piece) -> ActorInfo<W> {
    ActorInfo {
        actor_id: piece.actor_id(),
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// A piece's first update: none flies once he has been beaten.
#[doc(alias = "func_80801F10_chboilerboss")]
pub fn first_update<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(flags::DEFEATED) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// A piece's update: it leaves his body, flies and fades.
#[doc(alias = "func_80801F44_chboilerboss")]
pub fn update<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    if !this.lifecycle.kind_latch() {
        let owner = this.partner.expect("a piece knows who threw it");
        if let Some(piece) = Piece::of_actor_id(this.ids.actor_id()) {
            take_off(world, owner, piece);
        }
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(true);
    }
    if world.is_stopped(actor) {
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
    }
    rattle(world, actor);
}

/// He no longer has the piece.
fn take_off<W: ActorWorld>(world: &mut W, owner: MarkerId, piece: Piece) {
    let marker = world.markers_mut().get_mut(owner);
    piece.set_on(&mut marker.packed, false);
    marker.set_hit_test_parts(lost_pieces(marker) | piece.lost_bit());
}

/// The rattle of a flying piece, at the times of its animation: the arms' or the head's.
#[doc(alias = "func_80802098_chboilerboss")]
pub fn rattle<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let position = this.position;
    let piece = Piece::of_actor_id(this.ids.actor_id());
    let content = data(world);
    let (sound, arm_times, head_times) = (
        content.rattle_sound,
        content.arm_rattles,
        content.head_rattles,
    );
    let times: &[f32] = match piece {
        Some(Piece::LeftArm | Piece::RightArm) => &arm_times,
        Some(Piece::Head) => &head_times,
        None => return,
    };
    world.play_one_shot_at_any(actor, Some(&position), sound, times);
}
