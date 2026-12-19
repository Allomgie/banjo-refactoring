//! The poster of Grunty Industries' wall that tears when the player passes it
//! (`overlays/ch/factory/poster.c`, overlay `chfactoryposter`): a sound, the map's model variant
//! switches, flag 0x3D is set and the poster goes away (at once when the flag is already set).

use super::breakables::BreakablesWorld;
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that stays set once the poster is torn.
pub const TORN: GameFlag = GameFlag(0x3D);

/// The part of the map the poster's model variant is set on, and the variants.
const MAP_PART: i32 = 2;
const WHOLE: i32 = 1;
const TORN_VARIANT: i32 = 2;

/// The state number in which the poster tears.
const TEARING_STATE: u32 = 1;

/// The poster's ROM content: its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PosterData {
    /// `D_80800158_chfactoryposter`.
    pub sound: SoundScriptRef,
}

/// The poster's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(374, 0x80800110),
        info: info::<W>,
    }
}

/// The poster's descriptor: the hooks of this module.
#[doc(alias = "chfactoryposter_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// A poster whose flag is set is torn from the start and goes away.
#[doc(alias = "func_8080000C_chfactoryposter")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(TORN) {
        world.set_map_part(MAP_PART, TORN_VARIANT);
        world.mark_for_deletion(actor);
    } else {
        world.set_map_part(MAP_PART, WHOLE);
    }
}

/// The poster tears when the main player passes it from the right (a smaller x), in its state.
#[doc(alias = "func_8080005C_chfactoryposter")]
pub fn update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let (state, position) = {
        let this = world.actors().get(actor);
        (this.territory.kind_state(), this.position)
    };
    if state != TEARING_STATE {
        return;
    }
    let player = world.main_player();
    if !world.is_present(player) {
        return;
    }
    let player = world.main_player();
    let player_position = world.player_position_of(player);
    if player_position.x < position.x {
        let sound = world.content().interactables.poster.sound;
        world.play_one_shot(actor, &position, sound);
        world.set_map_part(MAP_PART, TORN_VARIANT);
        world.set_progress_flag(TORN);
        world.mark_for_deletion(actor);
    }
}
