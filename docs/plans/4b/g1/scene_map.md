# Plan: `bt_game_core::world::scene`, the map's models (from `core2/1E97EF0.c`, `core2/1E9F060.c`; decomp `dd255b2`)

Read `manager.md` §0 first (conventions, cross-plan items, the group's
open questions Q-4b1-…). The module's second unit is `scene_draw.md`.

## 1. Summary

The unit holds the state of `world::scene` and its two traits, and ports
the map model's block: the two layers of a map (opaque and translucent)
with their collision list, mesh groups, point lights, vertex sets, vertex
effects and textures; the map's bounds; the values of the model's
switchable parts; the tint the layers are drawn with and its fade. It
draws a layer, runs the layers' lighting each frame, and hands the
layers' data out to `world::spatial`, the leaves and the content.

The shape: readers and setters of the block are methods on `MapModel`;
what calls into the renderer, the mesh effects or a leaf is a free
function over the world. The map's sections (`gc/mapsects`) and the
block's set-up (`gc/mapDll`) are 4d's leaves; this unit reads the one
byte that says whether the map has sections and calls the leaves through
`SceneWorld`.

## 2. Contract (ids C…)

`L` is a layer's record. "getter" rows read one field and have no calls,
stops or wraps.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800BE7F8` (2: C3, C4) | r `L`, `tint`, `part_selectors`, `points`, `zones`; w `L.vertex_set` | nothing without a model or while not visible; else C22 with the map's selectors, then H1: `set_point_buffer`, for the opaque layer `set_zone_state`, `set_render_mode` (one of two literals by layer), with a slot `set_anim_texture_slot`, `set_env_colour`, `set_texture_block`, `set_vertex_block`, `set_draw_distance`, `set_frustum_test`, `select_geometry_table`; `draw_model` (no position, no rotation, scale 1); with vertex effects `apply_vertex_effects`; with a second set: `update_enabled()`, and if set H2 | none | `visible`, `anim_texture_slot` tested against 0 | `vertex_set ^ 1` (a byte) | layer 0 and 1; model present or not; visible 0 and other; second set present or not; `update_enabled` 0 and other | the handles as references to objects of the case | the draw itself |
| C2 | `func_800BE9B0` (1: the draw pass) | r `sections_enabled` | with sections `prepare_sections_for_draw` | none | the byte tested | none | 0 and other | – | – |
| C3 | `func_800BE9E4`, `func_800BEA24` (1 each: the draw pass) | as C1, `sections_enabled` | C1 for the layer; with sections `draw_opaque_sections` / `draw_translucent_sections` | none | – | none | as C1 | – | – |
| C4 | `func_800BEA88`, `func_800BEB28`, `func_800BEC28` (wave 5: 2; water leaf: 1; `kit::zone`, the player's appearance) | r `L.mesh_groups`, `L.model`, `L.zone_section` | getter | none | – | none | layer 0 and 1 (Q-4b1-6) | handle for the stored address | – |
| C5 | `func_800BEAAC` (2: the player's collision, the camera) | r `sections_enabled` | with sections `section_water_level_at(point)` | none | [D] the callee's result is returned as it is (P2-113: `Some(level)` as 1 and the level, `None` as 0) | none | – | the float goes through the caller's pointer only with sections | – |
| C6 | `func_800BEAF4` (1: the party), `func_800BF710` (1: the world's update) | r `sections_enabled` | with sections `refresh_sections` / `update_sections` | none | – | none | – | – | – |
| C7 | `func_800BEB64` (1: C24), `func_800BEB98` (1: C24) | r `L.vertex_sets`, `L.vertex_set` | getter | none | the index byte as it is | none | – | – | – |
| C8 | `func_800BEBD4` (1: C24) | r `L.model` | `model_section(model, …)` (the section `func_800B27A0` reads) | none | [D] the callee's result | none | – | – | – |
| C9 | `func_800BEC10`, `func_800BEC1C` (1; 4) | r `points`, `zones` | getter | none | – | none | – | – | – |
| C10 | `func_800BEC4C` (1: the cube grid's leaf) | r `opaque_bounds`, `row` margins | – (`divide_bounds_down` runs) | **the division by `divisor`; both corners are stored before it** (X1) | the margins are signed bytes | 32-bit sums | divisor 0 (stops), 1 and the cube sizes | – | – |
| C11 | `func_800BECCC` (2: physics), `func_800BECE0` (1: C10), `func_800BED18` (2: world bounds, camera) | r the two boxes | – | none (an integer to float) | – | none | – | – | – |
| C12 | `func_800BF3E4` (1: the draw pass) | r `row.opaque_model`, `row.translucent_model`, `sections_enabled` | – | none | – | none | each of the three 0 and other | – | – |
| C13 | `func_800BF420`, `func_800BF8BC` (lifecycle; `init_world`) | – | `free_map_model_data`; `load_map_textures(map)` | none | – | none | – | the block's address is the stub's argument | – |
| C14 | `func_800BF48C` (1: C31) | w `tint` | – | none | stores what it gets | the low bytes | any `int` | – | – |
| C15 | `func_800BF4A4` (none) | r `L.collision`, w `L.collision_enabled` | – | none | stores what it gets [O1] | the low byte | with and without a collision list | – | – |
| C16 | `func_800BF4DC` (1: the sections' leaf) | r/w `L.visible`, r `L.mesh_groups` | if the value differs and there are mesh groups `set_mesh_effects_enabled(groups, visible)` [D: K&R, the second argument stays in its register] | none | the comparison is `int` against the unsigned byte | the low byte | equal, different, 256 (differs, stores 0) | – | – |
| C17 | `func_800BF544`, `func_800BF99C` (none) | r `L.mesh_groups`, `L.vertex_effects`, `L.vertex_effect_section` | `set_mesh_effects_enabled_except`; for C17b `set_vertex_effect_enabled` then `set_mesh_effect_enabled`, each only with its object | none | – | none | – | – | – |
| C18 | `func_800BF68C` (lifecycle) | w `light_state` | `set_up_map_layers` | none | – | none | – | – | – |
| C19 | `func_800BF6B8` (1: the world-bounds check) | r `sections_enabled` | with sections `sections_lost_player` | none | – | none | – | – | – |
| C20 | `func_800BF704` (15: the leaves, `kit::section`, C28) | – | – | none | the block's address | none | – | – | – |
| C21 | `func_800BF744`, `func_800BFCD0` (map-model leaf, intro cues, 18 TUs of wave 5; sky leaf) | w `part_selectors` | – | none | – | none | part 1 to 59 (Q-4b1-6); a part below the highest, equal, above | – | – |
| C22 | `func_800BF774`, `func_800BFD00` (C1, the sections' leaf: 2; the sky's draw) | r `part_selectors` | `set_part_selector(part, value)` for part 1 to the highest | none | – | none | highest 0, 1, 59 | – | – |
| C23 | `func_800BF58C` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |
| C24 | `func_800BF7E0` (1: the world's update) | r both `L` | per layer with point lights: C7a, C8, `update_map_point_lights(grid, vertices, section, C7b)`; then per layer with vertex effects `update_vertex_effects` | none | – | none | each of the four objects present or not | – | – |
| C25 | `func_800BF8B0`, `func_800BFAA4` (none; 1: the player's input) | r `sections_enabled` | – | none | the byte as it is | none | – | – | – |
| C26 | `func_800BF8E4` (9: framework, player, effects) | r/w `light_state`; r `L.point_lights`, `L.vertex_effects`, `L.vertex_effect_section` | only while -1: per layer with vertex effects `vertex_effect_record_exists(section, 0)` | none | the signed byte, returned sign-extended | none | state -1, 0, 1, 2; the four objects | – | – |
| C27 | `func_800C5770` (lifecycle) | – | – | none | – | none | – | – | – |
| C28 | `func_800C5778` (lifecycle) | w `tint` fade (all of it) | – | none | – | none | – | – | – |
| C30 | `func_800C57C0` (2: C31, C32) | r `tint.colour`, w `map.tint` | C14 | none | – | none | – | – | – |
| C31 | `func_800C5968`, `func_800C59F0` (1; 2: the drone's transformation) | w the fade, `map.tint` | C30 when the duration is 0 | none | the three components' low bytes | the low bytes | duration exactly 0 and other; components beyond a byte | – | – |
| C32 | `func_800C57F0` (1: the world's update) | r/w the fade | `FrameTime::delta` (runs), C30 | none: the clamped mix lies between two bytes (the conversion to unsigned cannot stop for a duration other than 0, which C31 guarantees while `active`) | – | none | `active` false and true; the time left reaching 0 exactly | the duration in the specification not 0 while active | – |

**Exception X1 (C10, O6).** `grid_bounds` keeps the two corners as
`&mut` parameters: the original copies both boxes' corners into the
caller's arrays and then divides (in `bt_core`'s `divide_bounds_down`);
the division stops for a divisor of 0 with the copies in place. Stopping
input (O9): `divisor` 0 with any box.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_801285B0` (0x1B4 bytes, six views) | game state | `Scene::map: MapModel` (T9) with `[MapLayerRecord; 2]` (T5) |
| `D_801285B0` +0x58 (14 bytes) | a copy of a ROM row (the leaf copies it at a map's set-up) | `MapModel::row: MapModelRow` (T6); the table is the leaf's |
| `D_801285B0` +0x68 to +0x76 | the leaf `map_sections`' part | not in this unit's struct (R-leaf: the leaf's planner adds its field) |
| `D_801285B0` +0x88 (0xF0 bytes) | game state | `MapModel::part_selectors: PartSelectors` (T7) |
| `D_8012AA20` (0x12 bytes) | game state | `Scene::tint: MapTintFade` (T10) |
| `D_80128770`, `D_80132E80`, `D_80132E9C` | game state | `Scene::sky`, `draw_lists`, `current_layer` (plan `scene_draw.md`) |
| the heap blocks behind +0x04, +0x08, +0x10, +0x1C, +0x178, +0x17C | objects of other modules | handles (`MeshGroupsRef`, `PointLightGridRef`, `VertexBufferRef`, `Box<VertexEffects>`, `ModelPointsHandle`, `ZoneSetRef`); `func_800BF58C` (their defragmentation) is dropped |

The two vertex sets and their flip are kept (Q-4b1-17).

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/scene_map.rs`):

```rust
//! `world::scene`, unit "the map's models" (plan `scene_map.md`): the
//! module's state and traits, the map model's block and its 37 functions of
//! `core2/1E97EF0.c`, the map tint's fade (`core2/1E9F060.c`). Port files:
//! `world/scene.rs` (S2, F1, F2, T1-T4), `world/scene/map_layers.rs`
//! (T5-T9, F3-F37), `world/scene/map_tint.rs` (T10, F38-F42).

use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;

use crate::iface::traits::MeshFxWorld;
use crate::manager::{ManagerWorld, MapId};
use crate::scene_draw::{DrawEntry, Sky, SpritePropDraw};
use crate::spatial_map::GeometryWorld;
use crate::standins::*;

// ---------------------------------------------------------------- ids (4b T18-T20) [fixed]

/// T1 [fixed, 4b T18; the constants preferred]. One of the seven lists a
/// frame's props are drawn from. [O2]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DrawLayer(pub u8);

impl DrawLayer {
    pub const COUNT: usize = 7;
    /// Drawn after the players' opaque pass; props without a marker that are not solid.
    pub const DEFAULT: Self = Self(0);
    /// Drawn first, after the opaque map; props without a marker that are solid.
    pub const SOLID: Self = Self(1);
    /// Drawn after the translucent map and the players' last pass.
    pub const AFTER_TRANSLUCENT_MAP: Self = Self(2);
    /// Drawn by the frame's 2D pass, before the dialog (`bt_render::gfx` asks for it).
    pub const OVERLAY: Self = Self(3);
    /// Drawn by the frame's 2D pass, after the dialog.
    pub const OVERLAY_LAST: Self = Self(4);
    /// Drawn right after `SOLID`, before the players.
    pub const SOLID_LATE: Self = Self(5);
    /// Drawn after the reflection pass.
    pub const AFTER_REFLECTION: Self = Self(6);
}

/// T2 [fixed, 4b T19]. The layers a marker's prop is drawn in (bits 8..1 of the marker's word +0x28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DrawLayerMask(pub u8);

impl DrawLayerMask {
    pub fn of(layer: DrawLayer) -> Self { todo!() }
    pub fn has(self, layer: DrawLayer) -> bool { todo!() }
}

/// T3 [fixed, 4b T20]. The two models of a map. [O2; O5: Q-4b1-6]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MapLayer {
    Opaque = 0,
    Translucent = 1,
}

impl MapLayer {
    pub const ALL: [MapLayer; 2] = [MapLayer::Opaque, MapLayer::Translucent];
}

// ---------------------------------------------------------------- state

/// S2 [fixed, 4b]. The state of `world::scene`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// `D_801285B0`.
    pub map: MapModel,
    /// `D_8012AA20`.
    pub tint: MapTintFade,
    /// `D_80128770`.
    pub sky: Sky,
    /// NEW [P4-04: Q-4dL7-7; R-leaf]: L7's sky table (`sky.md`).
    pub sky_table: SkyTable,
    /// NEW [P4-04: Q-4dL7-7; R-leaf]: L7's lens-flare table (`lens_flare.md`).
    pub flare_table: FlareTable,
    /// `D_80132E80`: the seven draw lists, each sorted from the farthest to the nearest.
    pub draw_lists: [Option<Vec<DrawEntry>>; DrawLayer::COUNT],
    /// `D_80132E9C`: the layer drawn last; -1 before the first [O2: a halfword, read as it is].
    pub current_layer: i16,
}

impl Scene {
    /// F31 [fixed]. The map's block, as the leaves and `kit::section`
    /// reach it. In the original a getter of the block's address.
    #[doc(alias = "func_800BF704")]
    pub fn map_model(&self) -> &MapModel { todo!() }
}

/// F1 [fixed, 4b]. The state trait.
pub trait SceneState {
    fn scene(&self) -> &Scene;
    fn scene_mut(&mut self) -> &mut Scene;
}

/// T4 [fixed]. What `world::spatial`'s map queries read of a layer: copies and handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayerGeometry {
    pub collision: Option<ModelSectionRef>,
    pub vertices: Option<VertexBufferRef>,
    pub model: Option<AssetRef>,
    /// The byte as it is [O1].
    pub collision_enabled: u8,
}

/// NEW [P4-04: Q-4c5-9; R-up]. 4c-5's `ZoneWorld`: the map's environment
/// zones for the second model's look-up. Named `MapZoneWorld` here because
/// `world::spatial` has a `ZoneWorld` (the territories).
pub trait MapZoneWorld {
    /// `func_800BEC1C`, `func_800BEC28(0)`: the map's zone set, if it has one.
    fn zone_set(&mut self) -> Option<i32>;
    /// `_dbzone_entrypoint_4`: the zone at a point; fills the three halfwords.
    fn zone_at(&mut self, set: i32, position: &Vec3, data: &mut [i16; 3]) -> u8;
    /// `_glzone_entrypoint_6`: whether the zone is shown.
    fn zone_visible(&mut self, set: i32, data: &[i16; 3], zone: u8) -> bool;
}

/// F2 [fixed: the first thirteen are 4b's F21, `init_map_model` is 4d's;
/// the rest added by R-up]. What the rest of the core asks of `world::scene`.
pub trait SceneWorld {
    // 4b F21
    /// `func_800BEC1C` (committed).
    fn map_has_zones(&mut self) -> bool;
    /// NEW [P4-04: Q-4dL7-8, Q-4dL7-50; R-up]: `_gcmapDll_entrypoint_5` (L7's
    /// cube grid): the map's cube size; it reads the current map itself.
    fn map_cube_size(&mut self) -> i32;
    /// `func_800BEC28` and `_glzone_entrypoint_5`.
    fn environment_zone_at(&mut self, position: &Vec3, previous: u8) -> u8;
    /// `func_800BEC1C` and `_glzone_entrypoint_4`.
    fn environment_zone_flag(&mut self, zone: u8) -> u8;
    /// `func_800BF8E4`.
    fn map_light_state(&mut self) -> i32;
    /// `func_800D2F20`.
    fn far_distance(&mut self) -> i32;
    /// `func_800BECCC`.
    fn map_floor_level(&mut self) -> f32;
    /// `func_800BED18`.
    fn play_bounds(&mut self) -> (IntVec3, IntVec3);
    /// `func_800BEAAC`.
    fn section_value_at(&mut self, point: &Vec3, value: &mut f32) -> i32;
    /// `func_800EB70C`, `func_800EB750`, `func_800EB800`.
    fn init_draw_lists(&mut self);
    fn free_draw_lists(&mut self);
    fn clear_draw_lists(&mut self);
    /// `func_800EB3D0`.
    fn add_to_draw_list(&mut self, prop: CubePropRef, layer: DrawLayer, reference: &ShortVec3);
    /// `_chlensflare_entrypoint_0`.
    fn map_has_lens_flare(&mut self) -> bool;
    // 4d F11
    /// `_gcmapDll_entrypoint_3`.
    fn init_map_model(&mut self);
    // the root's functions that other modules call (R-up)
    /// `func_800BF8BC`, `func_800BF68C`, `func_800BF420`.
    fn load_map_model(&mut self, map: MapId);
    fn finish_map_model_load(&mut self);
    fn free_map_model(&mut self);
    /// `func_800BF710`, `func_800BEAF4`.
    fn update_map_sections(&mut self);
    fn refresh_map_sections(&mut self);
    /// `func_800BF7E0`.
    fn update_map_lighting(&mut self);
    /// `func_800BEA88`, `func_800BEB28`, `func_800BEC10`.
    fn map_layer_mesh_groups(&mut self, layer: MapLayer) -> Option<MeshGroupsRef>;
    fn map_layer_model(&mut self, layer: MapLayer) -> Option<AssetRef>;
    fn map_points(&mut self) -> Option<ModelPointsHandle>;
    /// `func_800BEC4C`.
    fn grid_bounds(&mut self, low: &mut IntVec3, high: &mut IntVec3, divisor: i32);
    /// `func_800BF4DC`.
    fn set_layer_visible(&mut self, layer: MapLayer, visible: i32);
    /// `func_800BF744` (5a-1's name), `func_800BF774`.
    fn set_map_part(&mut self, part: i32, value: i32);
    fn apply_map_part_selectors(&mut self);
    /// `func_800BFAA4`: the byte as it is.
    fn map_has_sections(&mut self) -> u8;
    /// `func_800BF6B8`.
    fn section_check(&mut self) -> SectionCheck;
    /// `func_800C5770`, `func_800C5778`, `func_800C57F0`, `func_800C59F0`.
    fn free_map_tint(&mut self);
    fn reset_map_tint(&mut self);
    fn update_map_tint(&mut self);
    fn set_map_tint_now(&mut self, red: i32, green: i32, blue: i32);
    /// `func_800BFF28`, `func_800BFF4C`, `func_800C0064`, `func_800BFF70`, `func_800BFCD0`, `func_800BFFB4` (plan `scene_draw.md`).
    fn free_sky(&mut self);
    fn load_sky(&mut self);
    fn load_sky_textures(&mut self, map: MapId);
    fn advance_sky(&mut self);
    fn set_sky_part(&mut self, part: i32, value: i32);
    fn sky_point(&mut self, layer: usize, index: i32) -> Option<Vec3>;
    /// `func_800E9F20`, `func_800EB51C`, `func_800EB854`, `func_800D3104`, `func_800BFAD0`, `func_800BFB58` (plan `scene_draw.md`).
    fn draw_world(&mut self, list: &mut DisplayList, pane: i32);
    fn draw_layer(&mut self, layer: DrawLayer, list: &mut DisplayList);
    fn current_draw_layer(&mut self) -> i32;
    fn collect_visible_cubes(&mut self);
    fn draw_model_prop(&mut self, list: &mut DisplayList, position: &Vec3, rotation: &Vec3, scale: f32, model: u16);
    fn draw_sprite_prop(&mut self, list: &mut DisplayList, sprite: &SpritePropDraw);
    // state, not calls: what `world::spatial`'s map queries read and write (Q-4b1-2)
    fn map_layer_geometry(&self, layer: MapLayer) -> LayerGeometry;
    fn map_sections_enabled(&self) -> u8;
    fn map_opaque_bounds(&self) -> (IntVec3, IntVec3);
    fn last_hit_model(&self) -> Option<AssetRef>;
    fn set_last_hit_model(&mut self, model: Option<AssetRef>);
    // the leaves' functions the root calls (R-leaf; named here by R-up)
    /// `_gcmapDll_entrypoint_6`, `_1`, `_4`.
    /// Loads the layers' textures only (renamed from `load_map_model_data`:
    /// P2-32, Q-4dL7-21).
    fn load_map_textures(&mut self, map: MapId);
    fn set_up_map_layers(&mut self);
    fn free_map_model_data(&mut self);
    /// `_gcmapsects_entrypoint_17`, `_18`, `_19`.
    fn prepare_sections_for_draw(&mut self);
    fn draw_opaque_sections(&mut self, list: &mut DisplayList);
    fn draw_translucent_sections(&mut self, list: &mut DisplayList);
    /// `_gcmapsects_entrypoint_8`, `_9`, `_24` (names from their callers: Q-4b1-9).
    /// `refresh_sections` only clears each section's `loaded`; the wanted
    /// models load again at the next update (P2-33: Q-4dL7-31).
    fn refresh_sections(&mut self);
    fn update_sections(&mut self);
    fn sections_lost_player(&mut self) -> bool;
    /// `_gcskyDll_entrypoint_0`, `_1`, `_2`.
    fn free_sky_layers(&mut self);
    fn load_sky_layers(&mut self);
    fn load_sky_layer_textures(&mut self, map: MapId);
    /// `_gspropprop_entrypoint_2`, `_3`.
    fn advance_sprite_prop(&mut self, prop: CubePropRef);
    fn draw_plain_prop(&mut self, prop: CubePropRef, list: &mut DisplayList);
    /// `_vpmodule_entrypoint_2` (NEW in `MeshFxWorld`, declared here as a stand-in): a frame of a layer's vertex effects.
    fn update_vertex_effects(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>);
    /// `_vpmodule_entrypoint_3` (4d's `apply_vertex_effects`, with the vertex set as the third argument: Q-4b1-7).
    fn apply_vertex_effects(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>, vertices: Option<VertexBufferRef>);
    /// `_vpmodule_entrypoint_4` (4d's `set_vertex_effect_enabled`).
    fn set_vertex_effect_enabled(&mut self, effects: &mut VertexEffects, section: Option<ModelSectionRef>, id: i32, enabled: i32) -> bool;
    /// `_idworldmake_entrypoint_5`, `_6`, `_7` (4d's names; the owner is the layer's mesh groups: Q-4b1-7).
    fn set_mesh_effects_enabled(&mut self, owner: MeshGroupsRef, enabled: i32);
    fn set_mesh_effects_enabled_except(&mut self, owner: MeshGroupsRef, enabled: i32, kinds: u32);
    fn set_mesh_effect_enabled(&mut self, owner: MeshGroupsRef, mesh: i32, enabled: i32);
}

// ---------------------------------------------------------------- the map model's block (T5-T9)

/// T5 [fixed]. One of the two models of a map (0x2C bytes of `D_801285B0`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapLayerRecord {
    /// +0x00: the model's collision list [O14].
    pub collision: Option<ModelSectionRef>,
    /// +0x04: the model's mesh groups; also the key of its mesh effects.
    pub mesh_groups: Option<MeshGroupsRef>,
    /// +0x08: the grid of the map's point lights over the layer.
    pub point_lights: Option<PointLightGridRef>,
    /// +0x0C.
    pub model: Option<AssetRef>,
    /// +0x10: the two vertex sets; the second only where effects write vertices.
    pub vertex_sets: [Option<VertexBufferRef>; 2],
    /// +0x18: the model's vertex-effect section.
    pub vertex_effect_section: Option<ModelSectionRef>,
    /// +0x1C: the layer's vertex effects (4d, L6).
    pub vertex_effects: Option<Box<VertexEffects>>,
    /// +0x20: the model's zone section.
    pub zone_section: Option<ModelSectionRef>,
    /// +0x24.
    pub textures: Option<TextureBlockRef>,
    /// +0x28: 0 for none.
    pub anim_texture_slot: u8,
    /// +0x29: which vertex set is drawn, 0 or 1 (flipped with `^ 1`).
    pub vertex_set: u8,
    /// +0x2A [O1: the setter stores the low byte of its argument].
    pub collision_enabled: u8,
    /// +0x2B [O1: as +0x2A; compared with the caller's `int`].
    pub visible: u8,
}

/// T6 [fixed: the fields the root reads]. The map's row of the map-model
/// table (14 bytes copied to +0x58; ROM content; the leaf `map_model`
/// owns the table and names the rest).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapModelRow {
    /// +0x58.
    pub map: i16,
    /// +0x5A, +0x5C: the asset ids of the two models, 0 for none.
    pub opaque_model: u16,
    pub translucent_model: u16,
    /// +0x5E, +0x61: added to the grid's bounds, per axis.
    pub low_margin: [i8; 3],
    pub high_margin: [i8; 3],
    /// +0x64 [P4-04: Q-4dL7-7, L7 `map_model.md`]: the second vertex set's bytes.
    pub second_vertex_set: [u8; 2],
}

/// T7 [fixed]. The values the draw gives the model's switchable parts
/// (`D_801285B0` +0x88 and `D_80128770` +0x30: a count and 59 words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSelectors {
    /// The highest part set so far.
    pub highest: i32,
    /// Part `n` (1-based) is `values[n - 1]`.
    pub values: [i32; PartSelectors::CAPACITY],
}

impl Default for PartSelectors {
    fn default() -> Self { todo!() }
}

impl PartSelectors {
    /// R-4.11: the original has room for 59 and does not test.
    pub const CAPACITY: usize = 59;

    /// F29 [fixed; O5 narrowed: Q-4b1-6]. Stores a part's value and raises
    /// `highest` to the part. Panics for a part outside 1..=59 (the original
    /// writes the count for 0 and past the block above 59).
    #[doc(alias = "func_800BF744")]
    #[doc(alias = "func_800BFCD0")]
    pub fn set(&mut self, part: i32, value: i32) { todo!() }
}

/// F30 [fixed]. Gives the draw settings every part's value, from part 1 to
/// the highest (ascending, as the original). The caller copies the
/// selectors out of the state.
#[doc(alias = "func_800BF774")]
#[doc(alias = "func_800BFD00")]
pub fn apply_part_selectors<W: ModelRenderWorld>(world: &mut W, selectors: &PartSelectors) { todo!() }

/// T8 [fixed]. What the map sections say to the world-bounds check. [O2: the function makes exactly these]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionCheck {
    /// The map has no sections: the bounds decide (0).
    NoSections = 0,
    /// The sections hold the player: no bounds check (1).
    Covered = 1,
    /// The sections lost the player: as outside the bounds (2).
    Lost = 2,
}

/// T9 [fixed]. The map model's block `D_801285B0` (0x1B4 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct MapModel {
    /// +0x00.
    pub layers: [MapLayerRecord; 2],
    /// +0x58.
    pub row: MapModelRow,
    /// +0x66: named by the leaf `map_model`.
    pub unknown_66: [u8; 2],
    /// +0x68..+0x83 [P4-04: Q-4dL7-7, Q-4dL7-26; R-leaf]: the leaf
    /// `map_sections`' state, 4d L7's `MapSections`; +0x77 is its records'
    /// count (`sections.records.len() as u8`, O1), read by
    /// `sections_enabled` (was the field `sections_enabled`, and `unknown_78`).
    pub sections: MapSections,
    /// +0x84: 0, 1 or 2 once worked out; -1 before [4b: the result is an `i32`].
    pub light_state: i8,
    /// +0x85: the tint the layers are drawn with.
    pub tint: [u8; 3],
    /// +0x88.
    pub part_selectors: PartSelectors,
    /// +0x178: the point buffer the layers' draw fills.
    pub points: Option<ModelPointsHandle>,
    /// +0x17C: the map's zone set.
    pub zones: Option<ZoneSetRef>,
    /// +0x180, +0x18C: the opaque layer's box.
    pub opaque_bounds: (IntVec3, IntVec3),
    /// +0x198, +0x1A4: the box of both layers.
    pub bounds: (IntVec3, IntVec3),
    /// +0x1B0: the model of the layer the last map query hit (Q-4b1-2).
    pub last_hit_model: Option<AssetRef>,
}

impl Default for MapModel {
    fn default() -> Self { todo!() }
}

impl MapModel {
    pub fn layer(&self, layer: MapLayer) -> &MapLayerRecord { todo!() }
    pub fn layer_mut(&mut self, layer: MapLayer) -> &mut MapLayerRecord { todo!() }

    /// F7 [fixed]. A layer's mesh groups. [D]: the decomp calls it the collision data; the address is the block's +0x04.
    #[doc(alias = "func_800BEA88")]
    pub fn layer_mesh_groups(&self, layer: MapLayer) -> Option<MeshGroupsRef> { todo!() }

    /// F10 [fixed]. A layer's model.
    #[doc(alias = "func_800BEB28")]
    pub fn layer_model(&self, layer: MapLayer) -> Option<AssetRef> { todo!() }

    /// F11 [fixed]. The vertex set a layer is drawn from now.
    #[doc(alias = "func_800BEB64")]
    pub fn layer_vertices(&self, layer: MapLayer) -> Option<VertexBufferRef> { todo!() }

    /// F12 [fixed]. 2 for a layer with a second vertex set, else 1.
    #[doc(alias = "func_800BEB98")]
    pub fn layer_vertex_set_count(&self, layer: MapLayer) -> i32 { todo!() }

    /// F14 [fixed]. The point buffer.
    #[doc(alias = "func_800BEC10")]
    pub fn points(&self) -> Option<ModelPointsHandle> { todo!() }

    /// F15 [fixed]. The zone set (`map_has_zones` is `is_some()`).
    #[doc(alias = "func_800BEC1C")]
    pub fn zones(&self) -> Option<ZoneSetRef> { todo!() }

    /// F16 [fixed]. A layer's zone section.
    #[doc(alias = "func_800BEC28")]
    pub fn layer_zone_section(&self, layer: MapLayer) -> Option<ModelSectionRef> { todo!() }

    /// F17 [fixed; O6 exception X1]. The opaque layer's box divided down by
    /// `divisor` and widened by the row's margins. The corners are stored
    /// before the division, which stops for a divisor of 0.
    #[doc(alias = "func_800BEC4C")]
    pub fn grid_bounds(&self, low: &mut IntVec3, high: &mut IntVec3, divisor: i32) { todo!() }

    /// F18 [fixed]. The y of the opaque box's low corner, as a float.
    #[doc(alias = "func_800BECCC")]
    pub fn floor_level(&self) -> f32 { todo!() }

    /// F19 [fixed]. The opaque layer's box. K&R: `grid_bounds` passes a third argument it does not take.
    #[doc(alias = "func_800BECE0")]
    pub fn opaque_bounds(&self) -> (IntVec3, IntVec3) { todo!() }

    /// F20 [fixed, 4b]. The box of both layers.
    #[doc(alias = "func_800BED18")]
    pub fn play_bounds(&self) -> (IntVec3, IntVec3) { todo!() }

    /// F21 [fixed]. Whether the frame draws a translucent pass: a translucent
    /// model, and an opaque model or sections.
    #[doc(alias = "func_800BF3E4")]
    pub fn has_translucent_pass(&self) -> bool { todo!() }

    /// F23 [fixed]. Stores the low bytes [raw].
    #[doc(alias = "func_800BF48C")]
    pub fn set_tint(&mut self, red: i32, green: i32, blue: i32) { todo!() }

    /// F24 [fixed]. Stores the low byte, only for a layer with a collision
    /// list [O1]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BF4A4")]
    pub fn set_layer_collision_enabled(&mut self, layer: MapLayer, enabled: u32) { todo!() }

    /// F35 [fixed]. The sections' byte: the records' count (Q-4dL7-26); two
    /// copies in the original.
    /// `func_800BF8B0` has no caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BF8B0")]
    #[doc(alias = "func_800BFAA4")]
    pub fn sections_enabled(&self) -> u8 { todo!() }
}

// ---------------------------------------------------------------- the map's draw and set-up (free functions)

/// What the layers' draw reaches.
pub trait MapDraw: SceneState + SceneWorld + ModelRenderWorld + ManagerWorld {}

/// F3 [fixed]. Draws a layer that has a model and is visible: the part
/// selectors, the settings of §6.1 in the original's order, the draw, the
/// vertex effects, and with a second vertex set and the world's update
/// enabled the flip of the sets (the mesh groups get the old set as their
/// other list, then the new set as their list).
#[doc(alias = "func_800BE7F8")]
pub fn draw_map_layer<W: MapDraw>(world: &mut W, list: &mut DisplayList, layer: MapLayer) { todo!() }

/// H1 [preferred]. The draw settings of a layer, up to the geometry table (thirteen up-calls).
fn set_up_layer_draw<W: MapDraw>(world: &mut W, layer: MapLayer) { todo!() }

/// H2 [preferred]. The flip of a layer's vertex sets.
fn flip_layer_vertices<W: MapDraw>(world: &mut W, layer: MapLayer) { todo!() }

/// F4 [fixed]. With sections: the sections' step before the frame's draw.
#[doc(alias = "func_800BE9B0")]
pub fn prepare_map_sections<W: SceneState + SceneWorld>(world: &mut W) { todo!() }

/// F5 [fixed]. The opaque layer, then with sections their opaque models. [D]: `int` without a result.
#[doc(alias = "func_800BE9E4")]
pub fn draw_opaque_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) { todo!() }

/// F6 [fixed]. The translucent layer, then with sections their translucent models.
#[doc(alias = "func_800BEA24")]
pub fn draw_translucent_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) { todo!() }

/// F8 [fixed, 4b]. 0 on a map without sections (`value` untouched); else
/// what `GeometryWorld::section_water_level_at` answers (P2-113): 1 and the
/// level through `value` for `Some(level)`, 0 for `None` [O6: the float is
/// written only on that path, and the callers read their variable after
/// either path].
#[doc(alias = "func_800BEAAC")]
pub fn section_value_at<W: SceneState + GeometryWorld>(world: &mut W, point: &Vec3, value: &mut f32) -> i32 { todo!() }

/// F9 [fixed]. With sections: the sections' refresh (one caller, the party).
#[doc(alias = "func_800BEAF4")]
pub fn refresh_map_sections<W: SceneState + SceneWorld>(world: &mut W) { todo!() }

/// F13 [fixed]. The section of a layer's model that the point lights
/// recolour. [D]: `int` without a `return`; the callee's result is used.
#[doc(alias = "func_800BEBD4")]
pub fn layer_light_section<W: SceneState + ModelWorld>(world: &mut W, layer: MapLayer) -> Option<ModelSectionRef> { todo!() }

/// F22 [fixed]. Frees the map's models (the leaf's step).
#[doc(alias = "func_800BF420")]
pub fn free_map_model<W: SceneWorld>(world: &mut W) { todo!() }

/// F25 [fixed]. Makes a layer visible or not: when the value differs from
/// the stored byte and the layer has mesh groups, switches their mesh
/// effects (K&R: the value reaches the callee in its register); then
/// stores the low byte.
#[doc(alias = "func_800BF4DC")]
pub fn set_layer_visible<W: SceneState + SceneWorld>(world: &mut W, layer: MapLayer, visible: i32) { todo!() }

/// F26 [fixed]. Switches a layer's mesh effects but for the kinds of a
/// mask. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800BF544")]
pub fn set_layer_mesh_effects_enabled_except<W: SceneState + SceneWorld>(world: &mut W, layer: MapLayer, enabled: i32, kinds: u32) { todo!() }

/// F27 [fixed]. The leaf's set-up of both layers (lights, effects,
/// textures), then the light state back to "not worked out".
#[doc(alias = "func_800BF68C")]
pub fn finish_map_model_load<W: SceneState + SceneWorld>(world: &mut W) { todo!() }

/// F28 [fixed]. What the sections say to the world-bounds check.
#[doc(alias = "func_800BF6B8")]
pub fn section_check<W: SceneState + SceneWorld>(world: &mut W) -> SectionCheck { todo!() }

/// F32 [fixed]. With sections: their frame.
#[doc(alias = "func_800BF710")]
pub fn update_map_sections<W: SceneState + SceneWorld>(world: &mut W) { todo!() }

/// F33 [fixed]. A frame of the layers' lighting: each layer's point lights
/// (the layer's vertices, its light section, its number of vertex sets),
/// then each layer's vertex effects.
#[doc(alias = "func_800BF7E0")]
pub fn update_map_lighting<W: SceneState + SceneWorld + ModelWorld + LightingWorld>(world: &mut W) { todo!() }

/// F34 [fixed]. Loads the map's models (the leaf's step with the map).
#[doc(alias = "func_800BF8BC")]
pub fn load_map_model<W: SceneWorld>(world: &mut W, map: MapId) { todo!() }

/// F36 [fixed, 4b]. 0, 1 or 2, worked out once per map and kept: 1 with
/// point lights on a layer, 2 with vertex effects whose section has the
/// record 0 (the later layer and the later test win).
#[doc(alias = "func_800BF8E4")]
pub fn map_light_state<W: SceneState + ModelWorld>(world: &mut W) -> i32 { todo!() }

/// F37 [fixed]. Switches one effect of a layer: its vertex effect with the
/// id, then its mesh effect of the mesh id. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800BF99C")]
pub fn set_layer_effect_enabled<W: SceneState + SceneWorld>(world: &mut W, layer: MapLayer, id: i32, enabled: i32) { todo!() }

// ---------------------------------------------------------------- the map tint (T10, F38-F42)

/// T10 [fixed]. The map tint's fade (`D_8012AA20`, 0x12 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapTintFade {
    /// +0x00.
    pub time_left: f32,
    /// +0x04.
    pub duration: f32,
    /// +0x08: the tint now.
    pub colour: [u8; 3],
    /// +0x0B.
    pub target: [u8; 3],
    /// +0x0E.
    pub start: [u8; 3],
    /// +0x11 [O1: every writer stores 0 or 1, the one reader tests it].
    pub active: bool,
}

impl MapTintFade {
    /// F39 [fixed]. White, no fade, both times 0.
    #[doc(alias = "func_800C5778")]
    pub fn reset(&mut self) { todo!() }
}

impl Scene {
    /// F38 [fixed]. Empty in the game: the tint's part of the map's free.
    #[doc(alias = "func_800C5770")]
    pub fn free_tint(&mut self) {}

    /// F40 [fixed]. Gives the map model the fade's colour.
    #[doc(alias = "func_800C57C0")]
    pub fn apply_tint(&mut self) { todo!() }

    /// F42 [fixed]. With a duration: starts a fade from the colour now to
    /// the given one. With 0: stops the fade, sets the colour and applies
    /// it. The components are stored as low bytes [raw].
    /// `func_800C59F0` is this with a duration of 0.
    #[doc(alias = "func_800C5968")]
    #[doc(alias = "func_800C59F0")]
    pub fn set_tint(&mut self, red: i32, green: i32, blue: i32, duration: f32) { todo!() }
}

/// F41 [fixed]. A frame of the fade: the time left less the frame's time
/// (not below 0), each component from start to target by the time left,
/// stored one by one; the colour applied; the fade ends at 0.
#[doc(alias = "func_800C57F0")]
pub fn update_map_tint<W: SceneState + EngineWorldAdditions>(world: &mut W) { todo!() }

// a use of the imports the bounds name
fn _bounds<W: MeshFxWorld>() {}
```

Catalogue entries: new `Scene`, `MapModel` (origin `D_801285B0`; aliases
`MapState`, `MapRecord`, `D_801285B0_unk`, `E_BEB98`, `E_BF4DC` of
`core2/1E97EF0.c`, `MapDllState`, `GCMapLights`, `MapBoundingBoxes` of
`gc/mapDll.c`), `MapLayerRecord`, `MapModelRow` (alias `MapEnt`),
`PartSelectors` (alias `MapSlot88`), `MapTintFade` (alias `StateC57F0`),
`SectionCheck`, `LayerGeometry`, `DrawLayer`, `DrawLayerMask`, `MapLayer`.

Every function of the mapping, once: the 42 items F3 to F42 (F31 is
`func_800BF704`; F29 and F30 carry the sky's `func_800BFCD0` and
`func_800BFD00`, which `scene_draw.md` lists as merged here; F35 carries
two originals; F42 two); dropped: `func_800BF58C` (defragmentation of the
block's pointers, D-20).

Demand on other plans: 4a group 1's `ModelRenderWorld::draw_model` takes
the position and the rotation by reference; the map's layers pass NULL
for both (**Q-4b1-19**, against `g1/model_draw.md`: recommended
`Option<&Vec3>` for both; assumed so in the stand-in). The NEW methods of
`ModelRenderWorld`, `ModelWorld`, `LightingWorld` in `standins.rs`.

## 6. The cut

- `world/scene.rs`: `Scene`, `SceneState`, `SceneWorld`, the three ids,
  `LayerGeometry`, and the draw pass (plan `scene_draw.md`).
- `world/scene/map_layers.rs`: T5 to T9 and F3 to F37: everything that
  reads or writes the map model's block.
- `world/scene/map_tint.rs`: T10, F38 to F42.

`func_800BE7F8` (51 lines) is cut into F3, H1 (the settings) and H2 (the
flip, which is `scene_draw.md`'s shared helper `flip_vertex_sets`). No
function of the unit has more than 80 lines.

## 7. Idioms

- **A layer by its enum**, never by `layer * 0x2C` (R-4.8): the six
  views of the block are one struct.
- **C1's order is the original's, statement by statement** (the stub log
  is compared): the settings before the draw, the vertex effects after
  it, the flip last. The flip asks `update_enabled` only when the layer
  has a second set.
- **C24's argument order:** the layer's vertices, then its light section
  (an up-call), then the number of sets; all three before the lights'
  call. Both layers' lights come before either layer's vertex effects.
- **C26:** "worked out once" is the test for -1; the loop goes over both
  layers and a later match overwrites an earlier one (2 wins over 1, and
  layer 1 over layer 0).
- **C16:** the comparison uses the whole `int`, the store its low byte;
  do not compare the stored bytes.
- **C22:** part numbers are 1-based; `values[part - 1]`; ascending.
- **C32:** the three components are converted and stored one after the
  other (a float to an unsigned byte through `truncate_to_u32`).
- `func_800BF704` survives only as the accessor (F31): the leaves name
  `SceneState` (R-leaf).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_801285B0` | the **map model** (`MapModel`); a model of it is a **layer** (4b N6) |
| record +0x00 … +0x2B | `collision`, `mesh_groups`, `point_lights`, `model`, `vertex_sets`, `vertex_effect_section`, `vertex_effects`, `zone_section`, `textures`, `anim_texture_slot`, `vertex_set`, `collision_enabled`, `visible` |
| +0x58 | the **row** (of the map-model table); +0x5A, +0x5C the layers' model ids; +0x5E, +0x61 the **margins** |
| +0x77 | `sections_enabled` (4b N5: map section) |
| +0x84 | `light_state` (4b's `map_light_state`) |
| +0x85 | the **tint** (4a N28) |
| +0x88 | the **part selectors** (the port's word: `DrawSettings::set_part_selector`) |
| +0x180, +0x198 | `opaque_bounds`, `bounds` (4b's `play_bounds` is the second) |
| `D_8012AA20` | the tint's **fade** |
| `func_800BF6B8`'s results | `SectionCheck::{NoSections, Covered, Lost}` |

## 9. For the specification and the adapter

- **State:** `D_801285B0` as one block with a layout of T9's fields (two
  records of 0x2C bytes; the pointer fields NULL or references to small
  objects); `D_8012AA20` as a block of T10's fields.
- **C1:** specials: `visible` 0, 1, 2; `anim_texture_slot` 0 and 5;
  `vertex_set` 0 and 1; the second set NULL and present; the stub
  `func_800EA340` returning 0, 1 and a third value. Every renderer
  callee is a stub; the log's arguments include the handles as
  references.
- **C10:** the entry with the stopping divisor in a file of its own
  (`traps` set); the margins' specials -128, -1, 0, 127.
- **C16:** inputs 0, 1, 255, 256 against stored 0, 1, 255.
- **C21:** parts 1, 2, 59 with `highest` 0, 1, 59; no part 0 and none
  above 59 (Q-4b1-6).
- **C26:** `light_state` -1, 0, 1, 2; the stub
  `_dbvpl_entrypoint_0` drawing 0 and a non-zero value per case
  (`random_bool` cannot tell layer 0's call from layer 1's: a second
  entry fixes the value to 0, a third to 1).
- **C32:** time left just above, at and just below the frame's time;
  start and target 0, 255 and equal; `duration` never 0 while `active`
  (the adapter's domain; a duration of 0 with `active` set would divide
  by zero in the mix).
- **Stubs that return a test** draw `random_bool`:
  `sections_lost_player`, `vertex_effect_record_exists`,
  `set_vertex_effect_enabled`.
- **Unit tests only:** `PartSelectors::set` outside 1 to 59 (panics);
  `MapModel::default` (the light state starts at 0 as zeroed memory; the
  set-up stores -1).

## 10. Considered and rejected

- **One vertex set per layer** (ARCHITECTURE §5): Q-4b1-17.
- **`bool` for `collision_enabled`, `visible`, `sections_enabled`:** the
  setters store their argument, one getter hands the byte out (O1).
- **An enum for `light_state`:** 4b fixes the result as `i32`; the byte
  is compared.
- **`Option<SectionCheck>` or a `bool` pair for `func_800BF6B8`:** three
  results the function alone makes (O2: an enum).
- **`section_value_at` returning `Option<(i32, f32)>`:** 4b fixes the
  signature; the float is not written on a map without sections, which
  the `&mut` keeps.
- **The sections' part and the row as fields declared here in full:**
  R-leaf gives them to the leaves' planners.
- **`grid_bounds` by value:** X1.
- **`PartSelectors` as a `Vec`:** a fixed block of 60 words (R-4.11).
- **The tint functions as free functions over the world:** they touch
  only `Scene`; one of them (F41) reads the frame's time and is a free
  function.

- **`load_map_model_data`** for `_gcmapDll_entrypoint_6`: it loads the
  layers' textures only; `load_map_textures` (P2-32).
- **`MapModel::sections_enabled` and `unknown_78` as fields,
  `MapModelRow::unknown_0c`:** the leaf's `MapSections` (+0x77 its
  records' count) and `second_vertex_set` (P4-04).

## 11. Open questions

Q-4b1-2, Q-4b1-6, Q-4b1-7, Q-4b1-9, Q-4b1-13 (5), Q-4b1-17 of
`manager.md` §0.3, and:

- **Q-4b1-19 (against 4a group 1, `model_draw.md`).** `draw_model`'s
  position and rotation: the map's layers pass NULL for both. Options:
  (a) `Option<&Vec3>`; (b) references, the callers pass zero vectors
  (the stub log then differs: a pointer where the original passes NULL).
  Recommended and assumed: (a).

## 12. Checks

- [x] The C of all 43 functions was read in full; each appears once.
- [x] The contract table is complete (there is no C29).
- [x] Thresholds: C32's end of time (specials in §9); C16's comparison.
- [x] Pointers into tables and to objects: handles (O14); the row is a copy.
- [x] Flags and sets cite O1 or O2.
- [x] `&mut` outputs: `section_value_at` (4b), `grid_bounds` (X1, with
      its stopping input).
- [x] No duplicate type: grepped for `MapModel`, `MapLayer`, `Sky`,
      `Tint`, `PartSelector`; used `ModelPointsHandle`, `GeometryTable`,
      `VertexList` (lower crates).
- [x] No function over 80 lines uncut; no signature over seven parameters.
- [x] Repeated blocks: the per-layer getters are one method each with the
      layer as a parameter; the vertex-set flip is one helper (O7 in
      `scene_draw.md`).
- [x] Names: the glossary; Q-4b1-9 for the weak ones.
- [x] No value of initialised data; the row is ROM content.
- [x] The declarations compile.
- [ ] Not checked: the assembly for C5, C8, C16 ([D]); which `Section`
      `func_800B27A0` reads (the porter takes it from `bt_assets`); the
      callers of C4 and C21 in wave 5.
