//! The grate of Spiral Mountain that hides the pink Stop 'n' Swop egg (`overlays/ch/spiralgrill.c`,
//! overlay `chspiralgrill`): an egg hit shatters it, shows a camera shot and sets the flag that
//! says it is broken.

use super::breakables::{BreakablesWorld, destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The flag that stays set once the grate is broken.
pub const OPENED: GameFlag = GameFlag(0x33);

/// The actor the camera shot follows when there is one.
pub const SHOT_TRACK: ActorId = ActorId(0x51A);

/// The ignored hit sources of the grate.
const IGNORED_HIT_SOURCES: u32 = 0x40;

/// The options of the explosion: shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xC);

/// How far in front of the grate and how far above its position the explosion is centred.
const EXPLOSION_DISTANCE: f32 = 300.0;
const EXPLOSION_RISE: f32 = 120.0;

/// The node camera of the shot.
const SHOT_NODE: i32 = 0x1A;

/// The pod's options: freeze the player; with an actor to follow, track its target too.
const SHOT_OPTIONS: PodFlags = PodFlags(0x10);
const SHOT_OPTIONS_TRACKING: PodFlags = PodFlags(0x11);

/// The speed range of the pieces and how often they bounce.
const PIECE_SPEED: (f32, f32) = (600.0, 800.0);
const PIECE_BOUNCES: i32 = 3;

/// The grate's ROM content: its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EggGrateData {
    /// `D_808001C8_chspiralgrill`.
    pub sound: SoundScriptRef,
}

/// The grate's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(387, 0x80800180),
        info: info::<W>,
    }
}

/// The grate's descriptor: the hooks of this module.
#[doc(alias = "chspiralgrill_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The grate is drawn on the default layer and ignores some hit sources.
#[doc(alias = "func_8080000C_chspiralgrill")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    world.set_draw_layer(actor, DrawLayer::DEFAULT);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
}

/// An egg hit shatters the grate and shows the shot; the exploder's message tunes the pieces and
/// plays the sound.
#[doc(alias = "func_8080003C_chspiralgrill")]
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
            let followed = world.first_of_id(SHOT_TRACK);
            let own = world.actors().get(actor).marker;
            let (track, options) = match followed {
                Some(followed) => (world.actors().get(followed).marker, SHOT_OPTIONS_TRACKING),
                None => (own, SHOT_OPTIONS),
            };
            world.enter_pod_with_node_camera(track, own, SHOT_NODE, options);
            world.set_progress_flag(OPENED);
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            let position = world.actors().get(actor).position;
            let sound = world
                .content()
                .interactables
                .spiral_mountain_egg_grate
                .sound;
            world.play_one_shot(actor, &position, sound);
            world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
            world.set_exploder_max_bounces(exploder, PIECE_BOUNCES);
        }
        _ => return 0,
    }
    1
}
