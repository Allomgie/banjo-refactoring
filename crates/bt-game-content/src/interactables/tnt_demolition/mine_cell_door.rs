//! The mine cell door of Glitter Gulch Mine (`overlays/ch/tnt/minecelldoor.c`, overlay
//! `chtntminecelldoor`, 4 functions): a door that the detonator blows open.
//!
//! The detonator tells it (`TARGET_DETONATE`) to explode; the exploder's answer (`EXPLODED`)
//! tunes the pieces and sets the flag [`BLOWN_UP`]; when it is activated it links the nearest
//! detonator, or is gone if the flag is set.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtntminecelldoor_entrypoint_0` | [`info`] |
//! | `func_8080000C_chtntminecelldoor` | [`first_update`] |
//! | `func_80800034_chtntminecelldoor` | [`on_message`] |
//! | `func_808000F4_chtntminecelldoor` | [`blown_up`] |

use crate::interactables::breakables::{destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use crate::interactables::tnt::TntServices;
use crate::interactables::tnt::detonator::link_target;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag of the door once it is blown up.
pub const BLOWN_UP: GameFlag = GameFlag(0x85);

/// Where the explosion starts: in front of the door and above it.
const EXPLOSION_AHEAD: f32 = 100.0;
const EXPLOSION_RISE: f32 = 25.0;
/// The options of the explosion: remove the source and shake.
const EXPLOSION: ExploderOptions = ExploderOptions(0x28);
/// What the door's exploder is tuned to.
const IMPACT_SOUND: i32 = 1;
const PIECE_RADIUS: i32 = 60;

/// The door's entry for the registry.
pub fn entry<W: TntServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(233, 0x80800140),
        info: info::<W>,
    }
}

/// The door's descriptor: the hooks of this module.
#[doc(alias = "chtntminecelldoor_entrypoint_0")]
pub fn info<W: TntServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door is lit by the map and solid.
#[doc(alias = "func_8080000C_chtntminecelldoor")]
pub fn first_update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    world.set_tint_from_ambient(actor);
    world.set_prop_flag(actor);
}

/// The door's messages: the detonator's makes it explode, the exploder's tunes the pieces, and its
/// activation links the nearest detonator.
#[doc(alias = "func_80800034_chtntminecelldoor")]
pub fn on_message<W: TntServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TARGET_DETONATE => {
            explode_ahead(
                world,
                actor,
                EXPLOSION_AHEAD,
                Some(EXPLOSION_RISE),
                EXPLOSION,
            );
        }
        Message::EXPLODED => blown_up(world),
        Message::ACTIVATED => {
            link_target(world, actor, BLOWN_UP);
        }
        _ => return 0,
    }
    1
}

/// The exploder of the door is tuned and the flag is set.
#[doc(alias = "func_808000F4_chtntminecelldoor")]
pub fn blown_up<W: TntServices>(world: &mut W) {
    let exploder = destroyed_exploder(world);
    world.set_exploder_impact_sound(exploder, IMPACT_SOUND);
    world.set_exploder_radius(exploder, PIECE_RADIUS);
    world.set_progress_flag(BLOWN_UP);
}
