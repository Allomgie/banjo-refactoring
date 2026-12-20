use crate::world::World;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_game_core::actors::framework::props::CubePropRef;
use bt_game_core::actors::framework::world::{AssetRef, MeshGroupsRef};
use bt_game_core::world::manager::MapId;
use bt_game_core::world::mesh_fx::registry::MapMeshEffectKinds;
use bt_game_core::world::scene::prop_draw::SpritePropDraw;
use bt_game_core::world::scene::*;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;

/// `func_800BEC1C`: whether the map has environment zones, the original's non-null check of the zone set.
pub(in crate::world) fn map_has_zones(world: &mut World) -> bool {
    world.scene.map.zones().is_some()
}

/// `world::scene::map_layers::load_map_model`.
pub(in crate::world) fn load_map_model(world: &mut World, map: MapId) {
    bt_game_core::world::scene::map_layers::load_map_model(world, map)
}

/// `world::scene::map_layers::finish_map_model_load`.
pub(in crate::world) fn finish_map_model_load(world: &mut World) {
    bt_game_core::world::scene::map_layers::finish_map_model_load(world)
}

/// `world::scene::map_layers::free_map_model`.
pub(in crate::world) fn free_map_model(world: &mut World) {
    bt_game_core::world::scene::map_layers::free_map_model(world)
}

/// `world::scene::map_layers::update_map_sections`.
pub(in crate::world) fn update_map_sections(world: &mut World) {
    bt_game_core::world::scene::map_layers::update_map_sections(world)
}

/// `world::scene::map_layers::refresh_map_sections`.
pub(in crate::world) fn refresh_map_sections(world: &mut World) {
    bt_game_core::world::scene::map_layers::refresh_map_sections(world)
}

/// `world::scene::map_tint::update_map_tint`.
pub(in crate::world) fn update_map_tint(world: &mut World) {
    bt_game_core::world::scene::map_tint::update_map_tint(world)
}

/// `world::scene::sky_layers::free_sky`.
pub(in crate::world) fn free_sky(world: &mut World) {
    bt_game_core::world::scene::sky_layers::free_sky(world)
}

/// `world::scene::sky_layers::load_sky`.
pub(in crate::world) fn load_sky(world: &mut World) {
    bt_game_core::world::scene::sky_layers::load_sky(world)
}

/// `world::scene::sky_layers::load_sky_textures`.
pub(in crate::world) fn load_sky_textures(world: &mut World, map: MapId) {
    bt_game_core::world::scene::sky_layers::load_sky_textures(world, map)
}

/// `world::scene::sky_layers::advance_sky`.
pub(in crate::world) fn advance_sky(world: &mut World) {
    bt_game_core::world::scene::sky_layers::advance_sky(world)
}

/// `world::scene::sky_layers::set_sky_part`.
pub(in crate::world) fn set_sky_part(world: &mut World, part: i32, value: i32) {
    bt_game_core::world::scene::sky_layers::set_sky_part(world, part, value)
}

/// `world::scene::sky_layers::sky_point`.
pub(in crate::world) fn sky_point(world: &mut World, layer: usize, index: i32) -> Option<Vec3> {
    bt_game_core::world::scene::sky_layers::sky_point(world, layer, index)
}

/// `world::scene::draw_world`.
pub(in crate::world) fn draw_world(world: &mut World, list: &mut DisplayList, pane: i32) {
    bt_game_core::world::scene::draw_world(world, list, pane)
}

/// `world::scene::draw_lists::draw_layer`.
pub(in crate::world) fn draw_layer(world: &mut World, layer: DrawLayer, list: &mut DisplayList) {
    bt_game_core::world::scene::draw_lists::draw_layer(world, layer, list)
}

/// `Scene::current_draw_layer`.
pub(in crate::world) fn current_draw_layer(world: &mut World) -> i32 {
    world.scene.current_draw_layer()
}

/// `world::scene::culling::collect_visible_cubes`.
pub(in crate::world) fn collect_visible_cubes(world: &mut World) {
    bt_game_core::world::scene::culling::collect_visible_cubes(world)
}

/// `world::scene::prop_draw::draw_model_prop`.
pub(in crate::world) fn draw_model_prop(
    world: &mut World,
    list: &mut DisplayList,
    position: &Vec3,
    rotation: &Vec3,
    scale: f32,
    model: u16,
) {
    bt_game_core::world::scene::prop_draw::draw_model_prop(
        world, list, position, rotation, scale, model,
    )
}

/// `world::scene::prop_draw::draw_sprite_prop`.
pub(in crate::world) fn draw_sprite_prop(
    world: &mut World,
    list: &mut DisplayList,
    sprite: &SpritePropDraw,
) {
    bt_game_core::world::scene::prop_draw::draw_sprite_prop(world, list, sprite)
}

/// `world::scene::map_model::set_up_map_layers`.
pub(in crate::world) fn set_up_map_layers(world: &mut World) {
    bt_game_core::world::scene::map_model::set_up_map_layers(world)
}

/// `world::scene::map_model::free_map_model_data`.
pub(in crate::world) fn free_map_model_data(world: &mut World) {
    bt_game_core::world::scene::map_model::free_map_model_data(world)
}

/// `world::scene::map_sections::draw_opaque_sections`.
pub(in crate::world) fn draw_opaque_sections(world: &mut World, list: &mut DisplayList) {
    bt_game_core::world::scene::map_sections::draw_opaque_sections(world, list)
}

/// `world::scene::map_sections::draw_translucent_sections`.
pub(in crate::world) fn draw_translucent_sections(world: &mut World, list: &mut DisplayList) {
    bt_game_core::world::scene::map_sections::draw_translucent_sections(world, list)
}

/// `world::scene::map_sections::update_sections`.
pub(in crate::world) fn update_sections(world: &mut World) {
    bt_game_core::world::scene::map_sections::update_sections(world)
}

/// `world::scene::map_sections::sections_lost_player`.
pub(in crate::world) fn sections_lost_player(world: &mut World) -> bool {
    bt_game_core::world::scene::map_sections::sections_lost_player(world)
}

/// `world::scene::sky::load_sky_layers`.
pub(in crate::world) fn load_sky_layers(world: &mut World) {
    bt_game_core::world::scene::sky::load_sky_layers(world)
}

/// `world::scene::sky::load_sky_layer_textures`.
pub(in crate::world) fn load_sky_layer_textures(world: &mut World, map: MapId) {
    bt_game_core::world::scene::sky::load_sky_layer_textures(world, map)
}

/// `world::scene::props::draw_plain_prop`.
pub(in crate::world) fn draw_plain_prop(
    world: &mut World,
    prop: CubePropRef,
    list: &mut DisplayList,
) {
    bt_game_core::world::scene::props::draw_plain_prop(world, prop, list)
}

/// `func_800BEA88`: a layer's mesh groups.
pub(in crate::world) fn map_layer_mesh_groups(
    world: &mut World,
    layer: MapLayer,
) -> Option<MeshGroupsRef> {
    world.scene.map.layer_mesh_groups(layer)
}

/// `func_800BEB28`: a layer's model.
pub(in crate::world) fn map_layer_model(world: &mut World, layer: MapLayer) -> Option<AssetRef> {
    world.scene.map.layer_model(layer)
}

/// `func_800BEC10`: the map's model points.
pub(in crate::world) fn map_points(world: &mut World) -> Option<ModelPointsHandle> {
    world.scene.map.points()
}

/// `func_800BF744`: stores one part's selector.
pub(in crate::world) fn set_map_part(world: &mut World, part: i32, value: i32) {
    world.scene.map.part_selectors.set(part, value);
}

/// `func_800BF774`: gives the draw settings the stored selectors; the caller copies them out of the state first.
pub(in crate::world) fn apply_map_part_selectors(world: &mut World) {
    let selectors = world.scene.map.part_selectors;
    bt_game_core::world::scene::map_layers::apply_part_selectors(world, &selectors);
}

/// `func_800C5770`: frees the tint fade.
pub(in crate::world) fn free_map_tint(world: &mut World) {
    world.scene.free_tint();
}

/// `func_800C5778`: resets the tint fade.
pub(in crate::world) fn reset_map_tint(world: &mut World) {
    world.scene.tint.reset();
}

/// `func_800C59F0`: `Scene::set_tint` with a duration of 0.
pub(in crate::world) fn set_map_tint_now(world: &mut World, red: i32, green: i32, blue: i32) {
    world.scene.set_tint(red, green, blue, 0.0);
}

/// `func_800BEB28`, `func_800BEB64` and the layer's collision list: what the map queries read of a layer (state, not a call).
pub(in crate::world) fn map_layer_geometry(world: &World, layer: MapLayer) -> LayerGeometry {
    let map = &world.scene.map;
    let record = map.layer(layer);
    LayerGeometry {
        collision: record.collision,
        vertices: map.layer_vertices(layer),
        model: record.model,
        collision_enabled: record.collision_enabled,
    }
}

/// `func_800BF8B0`: how many sections are enabled.
pub(in crate::world) fn map_sections_enabled(world: &World) -> u8 {
    world.scene.map.sections_enabled()
}

/// `func_800BECE0`: the opaque model's bounds.
pub(in crate::world) fn map_opaque_bounds(world: &World) -> (IntVec3, IntVec3) {
    world.scene.map.opaque_bounds()
}

/// `func_800BEB4C`: the model the last map cast hit (state).
pub(in crate::world) fn last_hit_model(world: &World) -> Option<AssetRef> {
    world.scene.map.last_hit_model
}

/// `func_800BEB58`: stores the model the last map cast hit (state).
pub(in crate::world) fn set_last_hit_model(world: &mut World, model: Option<AssetRef>) {
    world.scene.map.last_hit_model = model;
}

/// `idworldmake_entrypoint_6`: the trait's mask is the registry's kind set as its raw word (`MapMeshEffectKinds` keeps it so).
pub(in crate::world) fn set_mesh_effects_enabled_except(
    world: &mut World,
    owner: MeshGroupsRef,
    enabled: i32,
    kinds: u32,
) {
    world
        .mesh_fx
        .map_effects
        .set_enabled_except(owner, enabled, MapMeshEffectKinds(kinds));
}

/// `idworldmake_entrypoint_7`.
pub(in crate::world) fn set_mesh_effect_enabled(
    world: &mut World,
    owner: MeshGroupsRef,
    mesh: i32,
    enabled: i32,
) {
    world
        .mesh_fx
        .map_effects
        .set_mesh_enabled(owner, mesh, enabled);
}
