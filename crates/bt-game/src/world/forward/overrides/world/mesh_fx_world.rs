use crate::world::World;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::MeshGroupsRef;
use bt_game_core::world::mesh_fx::registry::MapEffectIndex;
use bt_game_core::world::mesh_fx::*;

/// `world::mesh_fx::update_mesh_bounce_before_actors`.
pub(in crate::world) fn update_mesh_bounce_before_actors(world: &mut World) {
    bt_game_core::world::mesh_fx::update_mesh_bounce_before_actors(world)
}

/// `world::mesh_fx::update_mesh_bounce_after_actors`.
pub(in crate::world) fn update_mesh_bounce_after_actors(world: &mut World) {
    bt_game_core::world::mesh_fx::update_mesh_bounce_after_actors(world)
}

/// `MeshFx::running_flash_effect`.
pub(in crate::world) fn running_flash_effect(world: &mut World, id: i32) -> Option<MeshEffectSlot> {
    world.mesh_fx.running_flash_effect(id)
}

/// `world::mesh_fx::init_controller`.
pub(in crate::world) fn init_controller(
    world: &mut World,
    effect: &mut ControllerEffect,
    range_index: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    bt_game_core::world::mesh_fx::init_controller(world, effect, range_index, groups, mesh)
}

/// `world::mesh_fx::update_controller`.
pub(in crate::world) fn update_controller(
    world: &mut World,
    effect: &mut ControllerEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    bt_game_core::world::mesh_fx::update_controller(world, effect, groups, mesh)
}

/// `world::mesh_fx::release_controller`.
pub(in crate::world) fn release_controller(world: &mut World, effect: &mut ControllerEffect) {
    bt_game_core::world::mesh_fx::release_controller(world, effect)
}

/// `world::mesh_fx::init_map_mesh_wave`.
pub(in crate::world) fn init_map_mesh_wave(
    world: &mut World,
    wave: &mut MapMeshWave,
    argument: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    bt_game_core::world::mesh_fx::init_map_mesh_wave(world, wave, argument, groups, mesh)
}

/// `func_8010649C`: the controller of an actor's instance with an id.
pub(in crate::world) fn find_mesh_controller(
    world: &mut World,
    actor: ActorIndex,
    id: i32,
) -> Option<MeshEffectSlot> {
    let instance = world.framework.actors.get(actor).mesh_fx;
    world.mesh_fx.find_controller(instance, id)
}

/// `func_801065A4`: the mesh groups of an actor's instance.
pub(in crate::world) fn mesh_fx_groups(
    world: &mut World,
    actor: ActorIndex,
) -> Option<MeshGroupsRef> {
    let instance = world.framework.actors.get(actor).mesh_fx;
    world.mesh_fx.groups_of(instance)
}

/// `func_80106314`: the marker of the actor whose effect is being made.
pub(in crate::world) fn mesh_fx_making_for(world: &mut World) -> Option<MarkerId> {
    world.mesh_fx.making_for()
}

/// `idbounce_entrypoint_7`.
pub(in crate::world) fn mesh_bounce_after_actors(world: &mut World) {
    bt_game_core::world::mesh_fx::bounce::end_bounce_frame(world);
}

/// `D_80127EF8`: the map has mesh effects once its registry exists (state).
pub(in crate::world) fn has_map_mesh_effects(world: &World) -> bool {
    world.mesh_fx.map_effects.entries.is_some()
}

/// `idworld_entrypoint_0` with `idglowa_entrypoint_1`.
pub(in crate::world) fn find_map_glow_alpha(
    world: &mut World,
    mesh: i32,
) -> Option<MapEffectIndex> {
    world.mesh_fx.map_effects.find_glow_alpha(mesh)
}

/// `idworld_entrypoint_4` with `idwibble_entrypoint_5`.
pub(in crate::world) fn find_map_wibble(
    world: &mut World,
    owner: MeshGroupsRef,
    mesh: i32,
) -> Option<MapEffectIndex> {
    world.mesh_fx.map_effects.find_wibble(owner, mesh)
}
