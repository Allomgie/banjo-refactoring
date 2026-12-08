//! The static torch (`ch/statictor.c`, overlay `chstatictorch`, actor 0x2AE; plan `4d/l5/fire.md` C26 to C32): a
//! model with a flame at its bone 5 and a loop sound.

use super::RELOAD;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The torch's actor id.
pub const STATIC_TORCH: ActorId = ActorId(0x2AE);

/// The bone of the model the flame sits on.
const FLAME_BONE: i32 = 5;
/// How far above the bone the flame is.
const FLAME_LIFT: f32 = 10.0;
/// The player's poke: the radius and the two strengths.
const POKE_RADIUS: f32 = 40.0;
const POKE_STRENGTH: (f32, f32) = (0.0, 1.0);
/// The flame's block and its parameters when it is made.
const FLAME_BLOCK: i32 = 1;
const FLAME_PARTICLES: i32 = 15;
const FLAME_SPRITE: i32 = 0x9EB;
/// The parameters of the flame when it starts.
const FLAME_START: TorchFlameStart = TorchFlameStart {
    low: 0.4,
    high: 0.5,
    height: 11.0,
    count: 3,
    fade: 0.95,
};

/// The parameters `_suflamefx_entrypoint_7` starts a torch's flame with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TorchFlameStart {
    /// The first of the two sizes.
    pub low: f32,
    /// The second of the two sizes.
    pub high: f32,
    /// The flame's height.
    pub height: f32,
    /// How many particles.
    pub count: i32,
    /// How fast they fade.
    pub fade: f32,
}

/// What the static torch asks of the rest of the game besides [`FireServices`](super::FireServices) (R-reach).
pub trait TorchServices {
    /// The torch's local point (+0x18 of the actor): the flame's place, written by the draw.
    fn torch_point(&mut self, actor: ActorIndex) -> &mut Vec3;
    /// `func_80101870`: the standard draw of an actor.
    fn draw_actor(&mut self, actor: ActorIndex, gfx: &mut DisplayList);
    /// `func_800DBEFC(func_80104130(), bone, point)`: where a bone of the current pose is.
    fn bone_position(&mut self, bone: i32) -> Vec3;
    /// `func_80100094(actor, 1) != 0`: whether the torch has its flame.
    fn has_flame(&mut self, actor: ActorIndex) -> bool;
    /// `_suflamefx_entrypoint_3`: draws the flame.
    fn draw_flame(&mut self, actor: ActorIndex, gfx: &mut DisplayList);
    /// `_suflamefx_entrypoint_2`: updates the flame at a point.
    fn update_flame(&mut self, actor: ActorIndex, point: &Vec3);
    /// `_suflamefx_entrypoint_1`: frees the flame.
    fn free_flame(&mut self, actor: ActorIndex);
    /// `_suflamefx_entrypoint_0`: makes the flame of the torch (block, particles, sprite).
    fn create_flame(&mut self, actor: ActorIndex, block: i32, particles: i32, sprite: i32);
    /// `_suflamefx_entrypoint_7`: starts the flame at a point.
    fn start_flame(&mut self, actor: ActorIndex, position: &Vec3, start: &TorchFlameStart);
    /// `func_8008FB10`: lets the torch's flame poke the player within a radius.
    fn poke_player(&mut self, position: &Vec3, radius: f32, low: f32, high: f32);
    /// `_subaddieaudioloop_entrypoint_4`: starts or moves the torch's loop sound (a table, `D_80800230`) at a
    /// point.
    fn loop_sound_with_table(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_800C2FDC`: finishes a source.
    fn finish_source(&mut self, source: SourceId);
}

/// What the static torch's functions need of the world.
pub trait TorchBounds: ActorWorld + TorchServices {}

impl<W> TorchBounds for W where W: ActorWorld + TorchServices {}

/// F29. The torch's descriptor (`chstatictorch_entrypoint_0`): its id and its hooks. The rest of the descriptor
/// is initialised data of the build.
#[doc(alias = "chstatictorch_entrypoint_0")]
pub fn static_torch_entry<W: TorchBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: STATIC_TORCH,
        update: Some(torch_update::<W>),
        draw: Some(torch_draw::<W>),
        on_remove: Some(torch_remove::<W>),
        first_update: Some(torch_first_update::<W>),
        on_message: Some(torch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F30. Draws the torch (`func_80800000_chstatictorch`): the model; while it was drawn this frame, the flame's
/// point is the bone's, lifted, and the flame is drawn.
#[doc(alias = "func_80800000_chstatictorch")]
pub fn torch_draw<W: TorchBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    world.draw_actor(actor, gfx);
    if world.actors().get(actor).activity.drawn_this_frame() {
        let mut point = world.bone_position(FLAME_BONE);
        point.y += FLAME_LIFT;
        *world.torch_point(actor) = point;
        if world.has_flame(actor) {
            world.draw_flame(actor, gfx);
        }
    }
}

/// F31. A frame of the torch (`func_80800090_chstatictorch`): pokes the player, updates the flame at its point and
/// plays the sound.
#[doc(alias = "func_80800090_chstatictorch")]
pub fn torch_update<W: TorchBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.poke_player(&position, POKE_RADIUS, POKE_STRENGTH.0, POKE_STRENGTH.1);
    let point = *world.torch_point(actor);
    world.update_flame(actor, &point);
    update_torch_sound(world, actor);
}

/// F32. The torch's first update (`func_808000E4_chstatictorch`): nothing.
#[doc(alias = "func_808000E4_chstatictorch")]
pub fn torch_first_update<W: TorchBounds>(_world: &mut W, _actor: ActorIndex) {}

/// F33. Removes the torch (`func_808000EC_chstatictorch`): frees its flame and finishes its loop sound.
#[doc(alias = "func_808000EC_chstatictorch")]
pub fn torch_remove<W: TorchBounds>(world: &mut W, actor: ActorIndex) {
    if world.has_flame(actor) {
        world.free_flame(actor);
    }
    if let Some(source) = world.actors_mut().get_mut(actor).loop_sound.take() {
        world.finish_source(source);
    }
}

/// F34. The torch's loop sound (`func_80800140_chstatictorch`): at the flame's point while the torch was drawn,
/// else at the actor.
#[doc(alias = "func_80800140_chstatictorch")]
pub fn update_torch_sound<W: TorchBounds>(world: &mut W, actor: ActorIndex) {
    let position = if world.actors().get(actor).activity.drawn_this_frame() {
        *world.torch_point(actor)
    } else {
        world.actors().get(actor).position
    };
    world.loop_sound_with_table(actor, &position);
}

/// F35. The torch's message hook (`func_80800180_chstatictorch`): the reload message makes and starts the
/// flame; the answer is whether the message was the reload.
#[doc(alias = "func_80800180_chstatictorch")]
pub fn torch_on_message<W: TorchBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != RELOAD {
        return 0;
    }
    world.create_flame(actor, FLAME_BLOCK, FLAME_PARTICLES, FLAME_SPRITE);
    let position = world.actors().get(actor).position;
    world.start_flame(actor, &position, &FLAME_START);
    1
}
