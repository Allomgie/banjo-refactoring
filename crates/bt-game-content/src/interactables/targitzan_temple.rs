//! The doors of Targitzan's temple in Mayahem Temple (`overlays/ch/temple/`): the internal doors,
//! the doors that ask for broken jade statues and the lobby's door to the boss, and the broken
//! door piece.
//!
//! - [`internal_doors`] (`ch/temple/internaldoor.c`): one kind over a ROM table of thirteen rows;
//! - [`statue_doors`] (`ch/temple/bossdoor.c`, `ch/temple/lobbydoor.c`): the statue doors and the
//!   boss lobby door;
//! - [`broken_door_piece`] (`ch/temple/brokendoorpiece.c`): the piece that explodes when shot.
//!
//! The door kinds are built with the door library ([`door`](super::door)); what they reach of the
//! game besides the library's bundle is [`TempleDoorsServices`].
//!
//! - **\[D\] The services are one narrow trait.** [`TempleDoorsServices`] adds, to the library's
//!   bundle and what the standard hooks of a door's descriptor reach, one method per callee of the
//!   temple's doors whose port item is bound by more than the framework; the oracle replaces each
//!   by the stub of its original. The rest (the door library, the kit's animation calls, the
//!   camera's pod, the cutscene's delayed line, the progress flags) is called directly and the
//!   specifications let its originals run.

pub mod broken_door_piece;
pub mod internal_doors;
pub mod statue_doors;

use super::door::{DoorKindsWorld, DoorWorld};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::{ActorIndex, KindEntry};
use bt_game_core::actors::player::TransformationId;
use bt_game_core::actors::player::{InterruptId, InterruptReply, PlayerSlot};
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::world::manager::ManagerWorld;

use self::internal_doors::InternalDoorRow;
use crate::state::ContentWorld;

/// What the temple's doors reach of the game: the door library's bundle, what the standard hooks
/// of their descriptors reach, and one method per callee that leaves the content.
pub trait TempleDoorsServices: DoorWorld + ManagerWorld {
    /// How many of a category the player has collected (`func_800D035C`;
    /// `collectibles::registry::collected_count`, `CollectibleServices`).
    fn collected_count(&mut self, category: CollectibleCategory) -> i32;

    /// Gives an actor a model and an animation asset, releasing what the old model had
    /// (`func_80103140`; `model::set_model`, `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// The transformation the game starts the player in (`func_8009E958`;
    /// `LifecycleWorld::starting_transformation`).
    fn starting_transformation(&mut self) -> TransformationId;

    /// Sends a player an interrupt (`func_800F7B9C`; `state_machine::send_interrupt`,
    /// `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;

    /// Marks the actor of a marker for deletion (`func_800FFA88`;
    /// `Framework::mark_marker_for_deletion`).
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);

    /// The main player's slot (`func_800F54E4`; `Roster::main`).
    fn main_player(&mut self) -> PlayerSlot;

    /// Sends a player walking to the first-person view: the drone's arrival hook is the raise
    /// (`func_800F49D4` with `_bsfirstp_entrypoint_18`; `Drone::set_on_arrival` with
    /// `first_person::raise_from_actor`, `FirstPersonStatesBounds`).
    fn raise_first_person_on_arrival(&mut self, player: PlayerSlot);

    /// Queues the delivery of the alternate message to an actor after the actor loop
    /// (`func_80108BD4`; `spawn::defer_alternate_message`, `DeferredWorld`).
    fn defer_alternate_message(&mut self, actor: ActorIndex, argument: u32);

    /// Starts a dialog with the camera looking at a point; the dialog system's answer
    /// (`_subaddiedialog_entrypoint_11`; `talk::start_dialog`, `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;

    /// The approach dialog of a kind with fixed texts: the dialog started, `None` for none
    /// (`_subaddiedialog_entrypoint_7`; `talk::approach`, `ApproachWorld`).
    fn approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog)
    -> Option<u32>;
}

/// The temple doors' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TempleDoorsContent {
    /// `D_80800208_chtempleinternaldoor`: the internal doors' rows, by variant.
    pub internal_doors: Vec<InternalDoorRow>,
    /// `D_808003E8_chtemplelobbydoor`: the boss lobby door's hint. The overlay's static: the door
    /// writes its texts, and they stay written.
    pub boss_lobby_hint: ApproachDialog,
    /// The broken door piece's scripts.
    pub broken_piece: broken_door_piece::BrokenPieceData,
}

/// The kinds of the temple's doors with the actor id each is registered under.
pub fn targitzan_temple_kinds<
    W: TempleDoorsServices + super::breakables::BreakablesWorld + DoorKindsWorld,
>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            internal_doors::INTERNAL_DOOR,
            internal_doors::internal_door_entry(),
        ),
        (statue_doors::STATUE_DOOR, statue_doors::statue_door_entry()),
        (
            statue_doors::BOSS_LOBBY_DOOR,
            statue_doors::boss_lobby_door_entry(),
        ),
        (
            broken_door_piece::BROKEN_DOOR_PIECE,
            broken_door_piece::broken_piece_entry(),
        ),
    ]
}

/// The marker of an actor.
fn marker_of<W: ContentWorld + bt_game_core::actors::framework::ActorWorld>(
    world: &W,
    actor: ActorIndex,
) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker")
}
