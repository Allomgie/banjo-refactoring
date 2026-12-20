//! The slab door of Hailfire Peaks (`overlays/ch/lava/slab.c`): a slab that
//! slides sideways when the flag `0x38F` is set, built with the door library.
//!
//! The kind's switch is [`slab_switch`]; the door is
//! the library's slider with the slab's numbers: 430 units wide scaled by the
//! actor, a quarter turn from where the slab faces, the flag `0x38F`, and the
//! sound preset 10. The variant `0x33` of the placement opens after a delay.

pub mod slab_switch;

use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook, SpawnHook};
use bt_game_core::actors::framework::model_draw::DrawWorld;
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindDataRef, KindEntry, OverlayRef};
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::paths::registry::PathsEnv;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::ManagerWorld;
use bt_game_core::world::scene::SceneWorld;

use super::door::{self, DoorOptions, DoorWorld};

/// What the slab door's functions need of the game: the door library's
/// bundle and what the standard hooks of its descriptor reach.
pub trait SlabDoorWorld: DoorWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld {}

impl<W: DoorWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld> SlabDoorWorld for W {}

/// The flag that opens the slab (the slab switch sets it too).
const SLAB_OPEN: GameFlag = GameFlag(0x38F);

/// The placement value of the slab that opens faster.
const FAST_VARIANT: u32 = 0x33;

/// The seconds the fast slab waits before it opens.
const FAST_OPEN_DELAY: f32 = 6.0;

/// The width of the slab's slide, in units of its scale.
const SLIDE_PER_SCALE: f32 = 430.0;

/// The sound preset of the slab.
const SOUND_PRESET: usize = 10;

/// Where the descriptor lies: the overlay `chlavaslab` (number 496) and its
/// offset in the overlay's data (`D_808000A0_chlavaslab`).
pub const KIND_DATA: KindDataRef = KindDataRef {
    overlay: OverlayRef(496),
    offset: 0xA0,
};

/// The kind's entry for the registry.
pub fn slab_door_entry<W: SlabDoorWorld>() -> KindEntry<W> {
    KindEntry {
        data: KIND_DATA,
        info: slab_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chlavaslab_entrypoint_0")]
pub fn slab_door_info<W: SlabDoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(slab_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update (`func_80800000_chlavaslab`): builds the slab as a
/// sliding door a quarter turn from its yaw; if it exists, the variant that
/// opens faster waits a delay, and the slab takes its sounds.
#[doc(alias = "func_80800000_chlavaslab")]
pub fn slab_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (yaw, scale, variant) = (
        this.rotation.y + 90.0,
        this.scale,
        this.behaviour.placement_value(),
    );
    if door::make_sliding(
        world,
        actor,
        yaw,
        0.0,
        scale * SLIDE_PER_SCALE,
        DoorOptions::NONE,
        Some(SLAB_OPEN),
    )
    .exists()
    {
        if variant == FAST_VARIANT {
            door::set_open_delay(world, actor, FAST_OPEN_DELAY);
        }
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
}
