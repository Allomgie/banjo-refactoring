//! The goblin of Grunty Industries (`ch/factory/goblin.c`, overlay `chfactorygoblin`, 4
//! functions): a walker whose stomp throws up a ring of particles.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorygoblin_entrypoint_0` | [`info`] |
//! | `func_8080000C_chfactorygoblin` | [`first_update`] |
//! | `func_8080003C_chfactorygoblin` | [`on_message`] |
//! | `func_8080007C_chfactorygoblin` | [`emit_stomp_ring`] |

use super::ai::walker::common::{GroundRing, GroundRingServices, emit_ground_ring};
use super::ai::walker::{self, Walker};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;

/// The overlay `chfactorygoblin`'s place in the overlay table.
pub const OVERLAY: u16 = 294;
/// The goblin's descriptor (`D_80800298_chfactorygoblin`).
pub const GOBLIN_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0298);
/// The goblin's actor id.
pub const GOBLIN: ActorId = ActorId(0x3C3);

/// The scale of the goblin's collision.
const COLLISION_SCALE: f32 = 0.75;
/// The ring of the goblin's stomp, the bounds of its count, and the scale of a particle for a
/// goblin's scale of 1.
const STOMP_RING: GroundRing = GroundRing {
    distance: 200.0,
    drop: 5.0,
    radius: 20.0,
};
const RING_COUNT: [i32; 2] = [6, 8];
const PARTICLE_SCALE: f32 = 0.5;

/// The goblin's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GoblinData {
    /// `D_808002E0_chfactorygoblin`: a particle of the stomp's ring.
    pub stomp_particle: ParticleScriptRef,
}

/// What the goblin reaches of the rest of the game besides the walker's and the ring's services.
pub trait GoblinServices: GroundRingServices {
    /// `func_800DC128`: a random integer between two bounds (`Rng::next_int_in`; bound
    /// `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
}

/// What the goblin's functions need of the world.
pub trait GoblinWorld: GoblinServices {}

impl<W: GoblinServices> GoblinWorld for W {}

/// The kind of the module.
pub fn goblin_kinds<W: GoblinWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: GOBLIN_DATA,
        info: info::<W>,
    };
    vec![(GOBLIN, entry)]
}

/// The goblin's descriptor: the walker's hooks, and the first update and the message hook of its
/// own.
#[doc(alias = "chfactorygoblin_entrypoint_0")]
pub fn info<W: GoblinWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The first update: starts the walker and sets the scale of the collision.
#[doc(alias = "func_8080000C_chfactorygoblin")]
pub fn first_update<W: GoblinWorld>(world: &mut W, actor: ActorIndex) {
    walker::start::<W, Walker>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
}

/// The message hook: the ring at a stomp, then the walker's hook, whose reply is the goblin's (the
/// original has no `return`; the walker's result stands in the register).
#[doc(alias = "func_8080003C_chfactorygoblin")]
pub fn on_message<W: GoblinWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::STOMPED {
        emit_stomp_ring(world, actor);
    }
    walker::on_message::<W, Walker>(world, actor, message, argument)
}

/// The ring of particles a stomp throws up in front of the goblin.
#[doc(alias = "func_8080007C_chfactorygoblin")]
pub fn emit_stomp_ring<W: GoblinWorld>(world: &mut W, actor: ActorIndex) {
    let count = world.next_int_in(RING_COUNT[0], RING_COUNT[1]);
    let particle_scale = world.actors().get(actor).scale * PARTICLE_SCALE;
    let script = world.content().enemies.goblin.stomp_particle;
    emit_ground_ring(world, actor, count, &STOMP_RING, particle_scale, script);
}
