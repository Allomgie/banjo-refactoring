//! The fairground workers of Witchyworld (`ch/fair/groundworker.c`, overlay `chfairgroundworker`, 8
//! functions): four walkers that differ in their looks only. Each has a blob shadow, and its stomp
//! throws up a ring of particles.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfairgroundworker_entrypoint_0` to `_3` | [`info`] |
//! | `func_80800030_chfairgroundworker` | [`first_update`] |
//! | `func_80800098_chfairgroundworker` | [`update`] |
//! | `func_808000FC_chfairgroundworker` | [`on_message`] |
//! | `func_8080013C_chfairgroundworker` | [`emit_stomp_ring`] |
//!
//! - **\[D\] The four getters are one [`info`]:** their descriptors have the same hooks; the four
//!   places of the data are in [`WORKERS`].

use super::ai::walker::common::{GroundRing, GroundRingServices, emit_ground_ring};
use super::ai::walker::{self, Walker};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;

/// The overlay `chfairgroundworker`'s place in the overlay table.
pub const OVERLAY: u16 = 215;
/// The four workers' actor ids and descriptors (`D_80800308_chfairgroundworker`,
/// `D_80800350_chfairgroundworker`, `D_80800398_chfairgroundworker`,
/// `D_808003E0_chfairgroundworker`).
pub const WORKERS: [(ActorId, KindDataRef); 4] = [
    (ActorId(0x327), kind_data(OVERLAY, 0x8080_0308)),
    (ActorId(0x328), kind_data(OVERLAY, 0x8080_0350)),
    (ActorId(0x329), kind_data(OVERLAY, 0x8080_0398)),
    (ActorId(0x32A), kind_data(OVERLAY, 0x8080_03E0)),
];

/// How much smaller than placed a worker is, and the scale of its collision.
const SCALE: f32 = 0.85;
const COLLISION_SCALE: f32 = 0.7;
/// The bone the shadow lies under in some states, and the shadow's scale for a worker's of 1.
const SHADOW_BONE: i32 = 3;
const SHADOW_SCALE: f32 = 1.529_411_7;
/// The ring of a worker's stomp, its count, and the scale of a particle.
const STOMP_RING: GroundRing = GroundRing {
    distance: 300.0,
    drop: 0.0,
    radius: 5.0,
};
const RING_COUNT: i32 = 5;
const PARTICLE_SCALE: f32 = 1.0;

/// The workers' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FairgroundWorkerData {
    /// `D_80800428_chfairgroundworker`: the states in which the shadow lies under
    /// the bone and not under the worker's position; the list ends at -1.
    pub shadow_bone_states: Vec<i16>,
    /// `D_80800430_chfairgroundworker`: a particle of the stomp's ring.
    pub stomp_particle: ParticleScriptRef,
}

/// What the workers reach of the rest of the game besides the walker's and the ring's services.
pub trait FairgroundWorkerServices: GroundRingServices {
    /// `_chbadshad_entrypoint_3`: places the actor's shadow under a bone while the actor is in a
    /// state of the list, else at the position (`shadow::place_shadow_by_state`; bound
    /// `ShadowWorld + ResourceWorld`).
    fn place_shadow_by_state(
        &mut self,
        owner: ActorIndex,
        position: &Vec3,
        bone: i32,
        scale: f32,
        bone_states: &[i16],
    );
}

/// What the workers' functions need of the world.
pub trait FairgroundWorkerWorld: FairgroundWorkerServices {}

impl<W: FairgroundWorkerServices> FairgroundWorkerWorld for W {}

/// The kinds of the module: the four workers.
pub fn fairground_worker_kinds<W: FairgroundWorkerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    WORKERS
        .iter()
        .map(|&(id, data)| {
            let entry = KindEntry {
                data,
                info: info::<W>,
            };
            (id, entry)
        })
        .collect()
}

/// The workers' descriptor: the walker's draw, remove and contact hooks, and the other hooks of
/// this module.
#[doc(alias = "chfairgroundworker_entrypoint_0")]
#[doc(alias = "chfairgroundworker_entrypoint_1")]
#[doc(alias = "chfairgroundworker_entrypoint_2")]
#[doc(alias = "chfairgroundworker_entrypoint_3")]
pub fn info<W: FairgroundWorkerWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The first update: starts the walker, makes the worker smaller and gives it a shadow.
#[doc(alias = "func_80800030_chfairgroundworker")]
pub fn first_update<W: FairgroundWorkerWorld>(world: &mut W, actor: ActorIndex) {
    walker::start::<W, Walker>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_scale(body.scale * SCALE);
    body.set_collision_scale(COLLISION_SCALE);
    body.components.set_shadow_at_spawn(true);
}

/// A frame: the walker's, then the shadow of a worker that was drawn.
#[doc(alias = "func_80800098_chfairgroundworker")]
pub fn update<W: FairgroundWorkerWorld>(world: &mut W, actor: ActorIndex) {
    walker::update::<W, Walker>(world, actor);
    let body = world.actors().get(actor);
    if body.activity.drawn_this_frame() {
        let (position, scale) = (body.position, body.scale * SHADOW_SCALE);
        let data = &world.content().enemies.fairground_worker;
        let bone_states = data.shadow_bone_states.clone();
        world.place_shadow_by_state(actor, &position, SHADOW_BONE, scale, &bone_states);
    }
}

/// The message hook: the ring at a stomp, then the walker's hook, whose reply is the worker's (the
/// original has no `return`; the walker's result stands in the register).
#[doc(alias = "func_808000FC_chfairgroundworker")]
pub fn on_message<W: FairgroundWorkerWorld>(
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

/// The ring of particles a stomp throws up in front of the worker.
#[doc(alias = "func_8080013C_chfairgroundworker")]
pub fn emit_stomp_ring<W: FairgroundWorkerWorld>(world: &mut W, actor: ActorIndex) {
    let script = world.content().enemies.fairground_worker.stomp_particle;
    emit_ground_ring(
        world,
        actor,
        RING_COUNT,
        &STOMP_RING,
        PARTICLE_SCALE,
        script,
    );
}
