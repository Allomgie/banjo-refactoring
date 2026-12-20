use crate::world::World;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::components::MeshFxId;
use bt_game_core::actors::framework::markers::MarkerId;

/// The actor's instance (+0x90).
pub(in crate::world) fn actor_mesh_fx(world: &World, actor: ActorIndex) -> Option<MeshFxId> {
    world.framework.actors.get(actor).mesh_fx
}

/// Stores the actor's instance (+0x90).
pub(in crate::world) fn set_actor_mesh_fx(
    world: &mut World,
    actor: ActorIndex,
    id: Option<MeshFxId>,
) {
    world.framework.actors.get_mut(actor).mesh_fx = id;
}

/// The actor's marker (+0x00); an actor with a mesh effect has one.
pub(in crate::world) fn actor_marker(world: &World, actor: ActorIndex) -> MarkerId {
    world
        .framework
        .actors
        .get(actor)
        .marker
        .expect("mesh effects: the actor has a marker")
}

/// The marker's model asset (+0x14).
pub(in crate::world) fn marker_model_asset(world: &World, marker: MarkerId) -> u16 {
    world.framework.markers.get(marker).model
}

/// Territory bit 24: the actor alternates between two vertex buffers.
pub(in crate::world) fn actor_has_two_buffers(world: &World, actor: ActorIndex) -> bool {
    world.framework.actors.get(actor).territory.alternates()
}

/// Territory bit 3.
pub(in crate::world) fn actor_resources_acquired(world: &World, actor: ActorIndex) -> bool {
    world
        .framework
        .actors
        .get(actor)
        .territory
        .resources_acquired()
}

/// Activity bit 12: the actor was drawn this frame.
pub(in crate::world) fn actor_drawn(world: &World, actor: ActorIndex) -> bool {
    world
        .framework
        .actors
        .get(actor)
        .activity
        .drawn_this_frame()
}
