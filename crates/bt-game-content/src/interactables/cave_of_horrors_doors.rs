//! The breakable doors of the Cave of Horrors in Witchyworld (`overlays/ch/caveofhorrorsdoors.c`,
//! overlay `chcaveofhorrorsdoors`): each has its own broken flag (0x65 plus its placement value);
//! a shot breaks it, the exploder's message plays a sound, sets the flag and removes the door.

use super::breakables::{BreakablesWorld, destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::actors::player::ControlLock;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The first of the doors' flags; a door's own is this plus its placement value.
const FIRST_FLAG: u16 = 0x65;

/// The ignored hit sources of a door that is still whole.
const IGNORED_HIT_SOURCES: u32 = 0x40;

/// The options of the explosion: rumble, shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(7);

/// How far in front of the door and how far above its position the explosion is centred.
const EXPLOSION_DISTANCE: f32 = -80.0;
const EXPLOSION_RISE: f32 = 150.0;

/// The doors below this placement value lock the player's controls when they break.
const LOCKING_VARIANTS: u32 = 0x34;

/// The control lock a breaking door puts on the main player.
const BREAK_LOCK: ControlLock = ControlLock(2);

/// The radius of the pieces' collision sphere.
const PIECE_RADIUS: i32 = 0x3C;

/// The doors' ROM content: the sound of a destroyed door.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CaveOfHorrorsDoorsData {
    /// `D_80800208_chcaveofhorrorsdoors`.
    pub sound: SoundScriptRef,
}

/// The doors' entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(212, 0x808001C0),
        info: info::<W>,
    }
}

/// The doors' descriptor: the hooks of this module.
#[doc(alias = "chcaveofhorrorsdoors_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The door's broken flag: 0x65 plus its placement value.
#[doc(alias = "func_808001A4_chcaveofhorrorsdoors")]
pub fn door_flag<W: BreakablesWorld>(world: &W, actor: ActorIndex) -> GameFlag {
    let variant = world.actors().get(actor).behaviour.placement_value();
    GameFlag(variant as u16 + FIRST_FLAG)
}

/// A door that is already broken goes away; a whole one ignores some hit sources, takes the map's
/// light and turns solid.
#[doc(alias = "func_8080000C_chcaveofhorrorsdoors")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let flag = door_flag(world, actor);
    if world.progress_flag(flag) {
        world.mark_for_deletion(actor);
    } else {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
        world.set_tint_from_ambient(actor);
        world.set_prop_flag(actor);
    }
}

/// A shot breaks the door (and, for the first doors, locks the main player's controls); the
/// exploder's message finishes it.
#[doc(alias = "func_8080006C_chcaveofhorrorsdoors")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            explode_ahead(
                world,
                actor,
                EXPLOSION_DISTANCE,
                Some(EXPLOSION_RISE),
                EXPLOSION,
            );
            let (variant, position) = {
                let this = world.actors().get(actor);
                (this.behaviour.placement_value(), this.position)
            };
            if variant < LOCKING_VARIANTS {
                let player = world.main_player();
                world.set_control_lock_at(player, BREAK_LOCK, Some(&position));
            }
        }
        Message::EXPLODED => destroyed(world, actor),
        _ => return 0,
    }
    1
}

/// The door is destroyed: the pieces get their radius, a sound plays, the flag is set and the
/// door goes away.
#[doc(alias = "func_80800144_chcaveofhorrorsdoors")]
pub fn destroyed<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let exploder = destroyed_exploder(world);
    world.set_exploder_radius(exploder, PIECE_RADIUS);
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.cave_of_horrors_doors.sound;
    world.play_sound_script(&position, sound);
    let flag = door_flag(world, actor);
    world.set_progress_flag(flag);
    world.mark_for_deletion(actor);
}
