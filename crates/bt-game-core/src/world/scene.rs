//! The order in which the world is drawn each frame: the map's models, the
//! sky, the seven draw lists and the map tint.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the ids [`DrawLayer`] (T18),
//! [`DrawLayerMask`] (T19) and [`MapLayer`] (T20), the state [`Scene`] (S2)
//! with the state trait [`SceneState`] (F1), the service trait [`SceneWorld`]
//! (F21 and the methods the plans add) and [`LayerGeometry`], which
//! `world::spatial`'s map queries read. The submodules are the files the two
//! plans of this module name in their section 6 (`g1/scene_map.md`:
//! [`map_layers`], [`map_tint`]; `g1/scene_draw.md`: [`draw_lists`],
//! [`culling`], [`prop_draw`], [`sky_layers`]); each declares the records its
//! plan puts there and is filled by that plan's functions.
//!
//! Original globals: `D_801285B0` is [`Scene::map`], `D_8012AA20` is
//! [`Scene::tint`], `D_80128770` is [`Scene::sky`], `D_80132E80` and
//! `D_80132E9C` are [`Scene::draw_lists`] and [`Scene::current_layer`].

use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{
    ActorWorld, AssetRef, FrameworkWorld, MeshGroupsRef, ModelRenderWorld, ModelSectionRef,
    ParticleWorld, ScreenEffectWorld, VertexBufferRef,
};
use crate::actors::player::party::PartyWorld;
use crate::subsystems::camera::{CameraWorld, ViewWorld};
use crate::world::manager::{ManagerWorld, MapId};
use crate::world::scene::draw_lists::DrawEntry;
use crate::world::scene::map_layers::{SectionCheck, VertexEffects};
use crate::world::scene::map_tint::MapTintFade;
use crate::world::scene::prop_draw::SpritePropDraw;
use crate::world::scene::sky_layers::Sky;
use crate::world::spatial::GridWorld;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;
use draw_lists::draw_layer;
use map_layers::{MapModel, draw_opaque_map, draw_translucent_map, prepare_map_sections};
use sky_layers::draw_sky;

pub mod culling;
pub mod draw_lists;
pub mod lens_flare;
pub mod map_layers;
pub mod map_model;
pub mod map_sections;
pub mod map_tint;
pub mod prop_draw;
pub mod props;
pub mod sky;
pub mod sky_layers;

/// T1 \[fixed, 4b T18; the constants preferred\]. One of the seven lists a
/// frame's props are drawn from. \[O2\]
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

/// T2 \[fixed, 4b T19\]. The layers a marker's prop is drawn in (bits 8..1 of the marker's word +0x28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DrawLayerMask(pub u8);

impl DrawLayerMask {
    /// The mask of one layer.
    ///
    /// # Panics
    ///
    /// If the layer is not one of the eight bits the marker stores.
    pub fn only(layer: DrawLayer) -> DrawLayerMask {
        assert!(
            layer.0 < 8,
            "a draw layer is one of the marker's eight bits"
        );
        DrawLayerMask(1 << layer.0)
    }

    /// Whether the mask contains the layer (layers from 8 are never in it).
    pub fn contains(self, layer: DrawLayer) -> bool {
        layer.0 < 8 && self.0 & 1 << layer.0 != 0
    }
}

/// T3 \[fixed, 4b T20\]. The two models of a map. \[O2; O5: Q-4b1-6\]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MapLayer {
    Opaque = 0,
    Translucent = 1,
}

impl MapLayer {
    pub const ALL: [MapLayer; 2] = [MapLayer::Opaque, MapLayer::Translucent];
}

/// L7's sky table (`gl/sky`, `sky.md`). **Provisional declaration of wave
/// 4b's step K0-D** (R-leaf, P4-04: Q-4dL7-7): the owner is 4d's leaf.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyTable {}

/// L7's lens-flare table (`ch/lensflare`, `lens_flare.md`). **Provisional
/// declaration of wave 4b's step K0-D** (R-leaf, P4-04: Q-4dL7-7): the owner
/// is 4d's leaf.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlareTable {}

/// S2 \[fixed, 4b\]. The state of `world::scene`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// `D_801285B0`.
    pub map: MapModel,
    /// `D_8012AA20`.
    pub tint: MapTintFade,
    /// `D_80128770`.
    pub sky: Sky,
    /// NEW \[P4-04: Q-4dL7-7; R-leaf\]: L7's sky table (`sky.md`).
    pub sky_table: SkyTable,
    /// NEW \[P4-04: Q-4dL7-7; R-leaf\]: L7's lens-flare table (`lens_flare.md`).
    pub flare_table: FlareTable,
    /// `D_80132E80`: the seven draw lists, each sorted from the farthest to the nearest.
    pub draw_lists: [Option<Vec<DrawEntry>>; DrawLayer::COUNT],
    /// `D_80132E9C`: the layer drawn last; -1 before the first \[O2: a halfword, read as it is\].
    pub current_layer: i16,
}

/// F1 \[fixed, 4b\]. The state trait.
#[allow(clippy::too_many_arguments)]
pub trait SceneState {
    fn scene(&self) -> &Scene;
    fn scene_mut(&mut self) -> &mut Scene;
}

/// T4 \[fixed\]. What `world::spatial`'s map queries read of a layer: copies and handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayerGeometry {
    pub collision: Option<ModelSectionRef>,
    pub vertices: Option<VertexBufferRef>,
    pub model: Option<AssetRef>,
    /// The byte as it is \[O1\].
    pub collision_enabled: u8,
}

/// NEW \[P4-04: Q-4c5-9; R-up\]. 4c-5's `ZoneWorld`: the map's environment
/// zones for the second model's look-up. Named `MapZoneWorld` here because
/// `world::spatial` has a `ZoneWorld` (the territories).
#[allow(clippy::too_many_arguments)]
pub trait MapZoneWorld {
    /// `func_800BEC1C`, `func_800BEC28(0)`: the map's zone set, if it has one.
    fn zone_set(&mut self) -> Option<i32>;
    /// `_dbzone_entrypoint_4`: the zone at a point; fills the three halfwords.
    fn zone_at(&mut self, set: i32, position: &Vec3, data: &mut [i16; 3]) -> u8;
    /// `_glzone_entrypoint_6`: whether the zone is shown.
    fn zone_visible(&mut self, set: i32, data: &[i16; 3], zone: u8) -> bool;
}

/// Up-calls into `world::scene` and its leaves (`map_model`, `map_sections`,
/// `lens_flare`, `sky`; 4b's F21 with the methods the plans add by R-up and
/// R-leaf). The first fourteen methods are the interface plan's F21 and
/// 4a's; the rest are the functions of the root that other modules call and
/// the leaves' functions the root calls (`g1/scene_map.md`,
/// `g1/scene_draw.md`). **State, not a call:** `map_layer_geometry`,
/// `map_sections_enabled`, `map_opaque_bounds` and `last_hit_model`.
#[allow(clippy::too_many_arguments)]
pub trait SceneWorld {
    /// Whether the map has environment zones, which the update keeps up to
    /// date for each actor. The original's `func_800BEC1C`.
    fn map_has_zones(&mut self) -> bool;
    /// The environment zone of a point in the map's zone model, keeping
    /// the previous one while it still holds the point (`func_800BEC28`
    /// with `_glzone_entrypoint_5`; 4b's name).
    fn environment_zone_at(&mut self, position: &Vec3, previous: u8) -> u8;
    /// The flag of a zone in the frame's zone set (`func_800BEC1C` with
    /// `_glzone_entrypoint_4`).
    fn environment_zone_flag(&mut self, zone: u8) -> u8;
    /// The map's light state, as the word the original hands out
    /// (`func_800BF8E4`). Step R-D, `g2/spawn_respawn.md` §5.4.
    fn map_light_state(&mut self) -> i32;
    /// The map's far distance (`func_800D2F20`; 4b interface plan row 8: it
    /// is `world::scene`'s, `g1/animation.md` called it
    /// `SpatialWorld::far_distance`). Step R-D.
    fn far_distance(&mut self) -> i32;
    /// Makes the scene's seven draw lists (`func_800EB70C`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn init_draw_lists(&mut self);
    /// Frees the scene's draw lists (`func_800EB750`). Step R-D,
    /// `g2/spawn_respawn.md` §5.4.
    fn free_draw_lists(&mut self);
    /// Empties the seven draw lists (`func_800EB800`). Step R-D,
    /// `g3/damage_targets.md` §0.2.
    fn clear_draw_lists(&mut self);
    /// Sorts a prop into a draw list by its distance to a reference point,
    /// in whole units (`func_800EB3D0`; the layer is the marker's draw
    /// layer, `g3/damage_targets.md` Q-g3-1). Step R-D.
    fn add_to_draw_list(&mut self, prop: CubePropRef, layer: DrawLayer, reference: &ShortVec3);
    /// NEW \[P4-04: Q-4dL7-8, Q-4dL7-50; R-up\]: `_gcmapDll_entrypoint_5` (L7's
    /// cube grid): the map's cube size; it reads the current map itself.
    fn map_cube_size(&mut self) -> i32;
    /// `func_800BECCC`.
    fn map_floor_level(&mut self) -> f32;
    /// `func_800BED18`.
    fn play_bounds(&mut self) -> (IntVec3, IntVec3);
    /// `func_800BEAAC`.
    fn section_value_at(&mut self, point: &Vec3, value: &mut f32) -> i32;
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
    fn draw_model_prop(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: u16,
    );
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
    fn update_vertex_effects(
        &mut self,
        effects: &mut VertexEffects,
        section: Option<ModelSectionRef>,
    );
    /// `_vpmodule_entrypoint_3` (4d's `apply_vertex_effects`, with the vertex set as the third argument: Q-4b1-7).
    fn apply_vertex_effects(
        &mut self,
        effects: &mut VertexEffects,
        section: Option<ModelSectionRef>,
        vertices: Option<VertexBufferRef>,
    );
    /// `_vpmodule_entrypoint_4` (4d's `set_vertex_effect_enabled`).
    fn set_vertex_effect_enabled(
        &mut self,
        effects: &mut VertexEffects,
        section: Option<ModelSectionRef>,
        id: i32,
        enabled: i32,
    ) -> bool;
    /// `_idworldmake_entrypoint_5`, `_6`, `_7` (4d's names; the owner is the layer's mesh groups: Q-4b1-7).
    fn set_mesh_effects_enabled(&mut self, owner: MeshGroupsRef, enabled: i32);
    fn set_mesh_effects_enabled_except(&mut self, owner: MeshGroupsRef, enabled: i32, kinds: u32);
    fn set_mesh_effect_enabled(&mut self, owner: MeshGroupsRef, mesh: i32, enabled: i32);
}

/// What the draw pass reaches (plan `g1/scene_draw.md`, the stand-ins of
/// its bounds taken from the traits on main: `PropsAccess` is
/// [`ActorWorld`]). Every world that has the traits has it.
pub trait WorldDraw:
    SceneState
    + SceneWorld
    + ManagerWorld
    + ViewWorld
    + ScreenEffectWorld
    + GridWorld
    + PartyWorld
    + ParticleWorld
    + CameraWorld
    + ModelRenderWorld
    + ActorWorld
    + FrameworkWorld
{
}

impl<
    W: SceneState
        + SceneWorld
        + ManagerWorld
        + ViewWorld
        + ScreenEffectWorld
        + GridWorld
        + PartyWorld
        + ParticleWorld
        + CameraWorld
        + ModelRenderWorld
        + ActorWorld
        + FrameworkWorld,
> WorldDraw for W
{
}

/// F1 \[fixed\]. Draws the world into a pane: with the draw switched off
/// only the perspective; else the steps of the plan's section 6.1 in the
/// original's order (the opaque pass, then the translucent one). The
/// original's second parameter is not used and not ported; its display list
/// comes from the frame's buffers (`func_800A7180`) and is the caller's
/// here. \[D\]: `int` without a result.
#[doc(alias = "func_800E9F20")]
pub fn draw_world<W: WorldDraw>(world: &mut W, list: &mut DisplayList, pane: i32) {
    if world.draw_switch() == 0 {
        world.load_perspective(list);
        return;
    }
    draw_opaque_pass(world, list);
    draw_translucent_pass(world, list, pane);
}

/// H1 \[preferred\]. The steps before the players: the sections'
/// preparation, the sky, the perspective, the fog, the reflection's set-up,
/// the opaque map, the lists' fill and the two solid layers.
fn draw_opaque_pass<W: WorldDraw>(world: &mut W, list: &mut DisplayList) {
    prepare_map_sections(world);
    draw_sky(world, list);
    world.load_perspective(list);
    world.emit_fog(list);
    world.set_up_reflection(list);
    draw_opaque_map(world, list);
    world.fill_draw_lists(list);
    draw_layer(world, DrawLayer::SOLID, list);
    draw_layer(world, DrawLayer::SOLID_LATE, list);
}

/// H2 \[preferred\]. From the players to the camera's effects and the
/// players' overlays.
fn draw_translucent_pass<W: WorldDraw>(world: &mut W, list: &mut DisplayList, pane: i32) {
    world.draw_players(list);
    draw_layer(world, DrawLayer::DEFAULT, list);
    world.draw_emitters_second_pass(list);
    if world.scene().map.has_translucent_pass() {
        draw_translucent_map(world, list);
    }
    world.draw_weather();
    world.draw_players_last(list);
    draw_layer(world, DrawLayer::AFTER_TRANSLUCENT_MAP, list);
    world.draw_emitters_first_pass(list);
    world.draw_reflection(list);
    draw_layer(world, DrawLayer::AFTER_REFLECTION, list);
    if world.has_screen_flashes() {
        world.draw_screen_flashes(list);
    }
    world.draw_camera_effects(list, pane);
    world.draw_player_overlays();
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_draw_layers_have_the_plans_numbers() {
        assert_eq!(DrawLayer::DEFAULT, DrawLayer(0));
        assert_eq!(DrawLayer::SOLID, DrawLayer(1));
        assert_eq!(DrawLayer::AFTER_TRANSLUCENT_MAP, DrawLayer(2));
        assert_eq!(DrawLayer::OVERLAY, DrawLayer(3));
        assert_eq!(DrawLayer::OVERLAY_LAST, DrawLayer(4));
        assert_eq!(DrawLayer::SOLID_LATE, DrawLayer(5));
        assert_eq!(DrawLayer::AFTER_REFLECTION, DrawLayer(6));
        assert_eq!(MapLayer::ALL, [MapLayer::Opaque, MapLayer::Translucent]);
    }

    use super::*;

    #[test]
    fn a_layer_is_one_bit_of_the_mask() {
        for layer in 0..8 {
            let mask = DrawLayerMask::only(DrawLayer(layer));
            assert_eq!(mask.0, 1 << layer);
            for other in 0..8 {
                assert_eq!(mask.contains(DrawLayer(other)), other == layer);
            }
        }
        assert!(!DrawLayerMask(0xFF).contains(DrawLayer(8)));
        assert_eq!(DrawLayer::COUNT, 7);
    }

    #[test]
    #[should_panic(expected = "a draw layer is one of the marker's eight bits")]
    fn a_ninth_layer_has_no_bit() {
        let _ = DrawLayerMask::only(DrawLayer(8));
    }
}
