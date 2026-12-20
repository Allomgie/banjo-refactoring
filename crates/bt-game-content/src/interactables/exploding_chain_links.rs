//! The exploding chain links (`overlays/ch/explodingainlinks.c`, overlay `chexplodingchainlinks`):
//! a prop that always faces the camera and, told it is broken (message 5), bursts a puff of dust
//! and shatters through the exploder. The overlay's first update (`func_8080000C`) is empty; its
//! slot holds the framework's empty hook.

use super::breakables::{BreakablesWorld, destroyed_exploder};
use crate::interactables::kind_data;
use bt_core::math::vec3::{Vec3, copy};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_render::gfx::display_list::DisplayList;

/// How strongly the links shake each frame.
const SHAKE: i32 = 0xB;

/// The options of the explosion: detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(8);

/// The scale and the count of the dust.
const DUST_SCALE: f32 = 0.8;
const DUST_COUNT: i32 = 4;

/// The speed range of the pieces.
const PIECE_SPEED: (f32, f32) = (300.0, 400.0);

/// The links' ROM content: the particles of the dust.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainLinksData {
    /// `D_808001B8_chexplodingchainlinks`.
    pub dust: ParticleScriptRef,
}

/// The links' entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(366, 0x80800170),
        info: info::<W>,
    }
}

/// The links' descriptor: the hooks of this module.
#[doc(alias = "chexplodingchainlinks_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    let draw: DrawHook<W> = draw::<W>;
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The links' empty first update (`func_8080000C`): the original does nothing, so the descriptor has no hook for it.
#[doc(alias = "func_8080000C_chexplodingchainlinks")]
pub fn first_update_nothing() {}

/// The links shake.
#[doc(alias = "func_80800014_chexplodingchainlinks")]
pub fn update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    world.shake(actor, SHAKE);
}

/// The links face the camera: they take the current view's yaw.
#[doc(alias = "func_80800034_chexplodingchainlinks")]
pub fn draw<W: BreakablesWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let rotation = world.current_view_rotation();
    world.actors_mut().get_mut(actor).rotation.y = rotation.y;
    world.draw_standard(actor, list);
}

/// Message 5 (broken) bursts the dust and shatters the links, at the point the message names;
/// the exploder's message sets the pieces' speed.
#[doc(alias = "func_80800070_chexplodingchainlinks")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TARGET_DETONATE => {
            let point = world.reply_vector();
            dust(world, actor, &point);
            world.explode(actor, &point, EXPLOSION);
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
        }
        _ => return 0,
    }
    1
}

/// A puff of dust at the links' x and z, at the height of the point.
#[doc(alias = "func_8080010C_chexplodingchainlinks")]
pub fn dust<W: BreakablesWorld>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let script = world.content().interactables.chain_links.dust;
    let mut at = Vec3::ZERO;
    copy(&mut at, &world.actors().get(actor).position);
    at.y = point.y;
    world.create_from_script(&at, Some(&at), DUST_SCALE, DUST_COUNT, script);
}
