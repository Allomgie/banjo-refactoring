//! The fake wall panel inside Mumbo's skull in Hailfire Peaks and Jolly Roger's Lagoon
//! (`overlays/ch/mumbo/skullfakearchpanellava.c`, overlay `chmumboskullfakearchpanellava`): a hit
//! explodes it and sets the map's wall-smashed flag; it then no longer spawns. The overlay's
//! second kind, the anchor, only zeroes its position.

use crate::interactables::breakables::{BreakSound, BreakablesWorld, burst};
use crate::interactables::kind_data;
use bt_core::math::vec3::clear;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

/// Hailfire Peaks and its smashed-wall flag.
const HAILFIRE_PEAKS: MapId = MapId(0x134);
const HAILFIRE_PEAKS_SMASHED: GameFlag = GameFlag(0x39C);

/// Jolly Roger's Lagoon and its smashed-wall flag.
const JOLLY_ROGERS_LAGOON: MapId = MapId(0xEF);
const JOLLY_ROGERS_LAGOON_SMASHED: GameFlag = GameFlag(0x39D);

/// The options of the explosion: shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xC);

/// The panel's ROM content: the particles of its debris and its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FakeWallData {
    /// `D_80800160_chmumboskullfakearchpanellava`.
    pub debris: ParticleScriptRef,
    /// `D_808001CC_chmumboskullfakearchpanellava`.
    pub sound: SoundScriptRef,
}

/// The panel's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(498, 0x808001E0),
        info: info::<W>,
    }
}

/// The panel's descriptor: the hooks of this module.
#[doc(alias = "chmumboskullfakearchpanellava_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The anchor's entry for the registry.
pub fn anchor_entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(498, 0x80800228),
        info: anchor_info::<W>,
    }
}

/// The anchor's descriptor: its first update.
#[doc(alias = "chmumboskullfakearchpanellava_entrypoint_1")]
pub fn anchor_info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(anchor_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The smashed-wall flag of the map the game is in; 0 on the other maps (read and set as the
/// original does).
#[doc(alias = "func_80800000_chmumboskullfakearchpanellava")]
pub fn smashed_flag<W: BreakablesWorld>(world: &mut W) -> GameFlag {
    if world.current_map() == HAILFIRE_PEAKS {
        return HAILFIRE_PEAKS_SMASHED;
    }
    if world.current_map() == JOLLY_ROGERS_LAGOON {
        return JOLLY_ROGERS_LAGOON_SMASHED;
    }
    GameFlag(0)
}

/// The panel is gone at load once the wall is smashed.
#[doc(alias = "func_80800054_chmumboskullfakearchpanellava")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let flag = smashed_flag(world);
    if world.progress_flag(flag) {
        world.mark_for_deletion(actor);
    }
}

/// A hit explodes the panel, bursts its debris and sets the flag.
#[doc(alias = "func_8080008C_chmumboskullfakearchpanellava")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    world.explode(actor, &position, EXPLOSION);
    let data = world.content().interactables.fake_wall;
    burst(
        world,
        actor,
        scale,
        data.debris,
        BreakSound::Script(data.sound),
    );
    let flag = smashed_flag(world);
    world.set_progress_flag(flag);
    1
}

/// The anchor sits at the origin.
#[doc(alias = "func_8080012C_chmumboskullfakearchpanellava")]
pub fn anchor_first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    clear(&mut world.actors_mut().get_mut(actor).position);
}
