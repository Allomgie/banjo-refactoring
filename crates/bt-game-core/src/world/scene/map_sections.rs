//! `world::scene::map_sections` (TU `gc/mapsects.c`, the scene's part): the
//! sections of a map. Some maps (in the game only the three parts of
//! Jolly Roger's Lagoon) are cut into boxes with an opaque and a
//! translucent model, up to four neighbours and flags. Wave 5's set-up of
//! each lagoon map reserves and adds the sections and sets a frame hook;
//! each frame the update places the player and the camera in the sections,
//! unloads the sections nobody wants, loads or streams the wanted models and
//! keeps their vertex sets bound; before the draw the sky and the map's
//! translucent layer follow the drawn sections, and the two draw passes
//! draw the drawn sections' models.
//!
//! The state is the leaf's `MapSections` (`MapModel` +0x68 to +0x83, the
//! field `sections`); the spatial part of the TU (`world::spatial`) reads it
//! through `SceneState`. The root calls the leaf through `SceneWorld`'s leaf
//! methods; wave 5 calls the set-up functions directly (they are `pub`) and
//! the leaf calls wave 5 through the up-call trait `JollyRogersLagoonWorld`.
//!
//! | Original | Rust |
//! |---|---|
//! | `gcmapsects_entrypoint_0` | `add_section` |
//! | `gcmapsects_entrypoint_1` to `_3` | `set_section_wants_sky`, `set_section_shows_translucent`, `link_sections` |
//! | `gcmapsects_entrypoint_10` to `_14` | `reserve_sections`, `set_next_sky_and_translucent`, `set_section_hook`, `set_point_mode`, `set_vertex_set_mask` |
//! | `gcmapsects_entrypoint_15`, `_16` | `init_sections`, `free_sections` |
//! | `gcmapsects_entrypoint_8`, `_9`, `_17` to `_19`, `_24`, `_27` | `refresh_sections`, `update_sections`, `prepare_sections_for_draw`, `draw_opaque_sections`, `draw_translucent_sections`, `sections_lost_player`, `end_drawn_section_use` |
//! | `func_80800250` to `func_80800C54` | `load_section_textures`, `free_section_textures`, `unload_section`, `sync_vertex_sets`, `load_sections`, `stream_sections`, `unload_all_sections` |
//! | `func_80800DC8` to `func_80801724` | `enter_section_box`, `show_section_if_visible`, `enter_section_sphere`, `hide_linked_sections`, `place_player`, `place_camera`, `set_section_mode` |
//!
//! # Deviations from the plan
//!
//! * The bound is `MapSectionsWorld`: the state, the unit's own narrow trait
//!   `MapSectionsServices` (one method per original callee, in the manner of
//!   `MapModelServices`) and the up-call trait. The plan's long bound alias
//!   (`ModelWorld`, `ModelRenderWorld`, `ViewWorld`, `PlayerWorld`, ...) was
//!   "preferred"; the narrow trait lets the oracle's adapter implement the
//!   callees one by one.
//! * `MapSections::default` is the boot (BSS) state with the mode `Off`
//!   (the enum has no zero value; the init writes the mode before any read).
//!
//! # Glitches
//!
//! * G-L7-8: `add_section` does not test the capacity (past it the original
//!   writes beside the records' block); the port panics.
//! * G-L7-9: a model the cache does not give is read through the null asset
//!   (`load_section_textures`, `sync_vertex_sets`); the port panics.
//! * G-L7-10: `free_sections` sets the mode `Off` without leaving
//!   `Cutscene` properly; the control mask pushed by the cutscene stays
//!   pushed. Reproduced.

use super::{MapLayer, SceneState};
use crate::actors::framework::world::{AssetRef, MeshGroupsRef, TextureBlockRef, VertexBufferRef};
use crate::actors::player::ControlMask;
use crate::world::manager::MapId;
use crate::world::mesh_fx::MeshEffectHost;
use bt_core::math::geometry::{is_point_in_box, is_point_in_sphere};
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

/// The map's sections: `MapModel` +0x68 to +0x83 (the field
/// `MapModel::sections`). +0x70 and +0x7C are written by the init and the
/// free and read by nothing (no fields).
#[derive(Clone, Debug, PartialEq)]
pub struct MapSections {
    /// +0x68 and +0x77 (the count): the records, in the order added.
    pub records: Vec<MapSection>,
    /// +0x76 (the low byte of the reserve's argument).
    pub capacity: u8,
    /// +0x6C: the hook run every frame (wave 5's functions).
    pub hook: Option<LagoonPart>,
    /// +0x74: the section that held the player at the last placement; -1 none.
    pub current: i16,
    /// +0x78: the wanted models were loaded outside a cutscene.
    pub loaded: u8,
    /// +0x79: copied to `sky_wanted` at each frame.
    pub next_sky: u8,
    /// +0x7A: whether the sky is loaded.
    pub sky_shown: u8,
    /// +0x7B: whether a drawn section wants the sky.
    pub sky_wanted: u8,
    /// +0x7D: copied to `translucent_visible` at each frame.
    pub next_translucent: u8,
    /// +0x7E: the map's translucent layer is drawn; also the lagoon hooks' byte.
    pub translucent_visible: u8,
    /// +0x7F.
    pub mode: SectionMode,
    /// +0x80: 0 tests a point against the boxes, else against the spheres
    /// and the view (the low byte of the setter's argument).
    pub point_mode: u8,
    /// +0x81: bit i lets layer i of a section have a vertex set.
    pub vertex_set_mask: u8,
    /// +0x82: the player was placed once (the lost-player test's guard).
    pub player_placed: u8,
    /// +0x83: every section stays wanted (set for the lagoon's three maps;
    /// never cleared, as in the original).
    pub keep_all: u8,
}

/// A section (0x58 bytes in the original).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSection {
    /// +0x00: also the translation of its vertex sets and its draw position.
    pub origin: Vec3,
    /// +0x0C, +0x18: the box, grown by the margin.
    pub low: Vec3,
    pub high: Vec3,
    /// +0x24, +0x30: the box's bounding sphere.
    pub centre: Vec3,
    pub radius: f32,
    /// +0x34: the add's sixth argument (the spatial part's water level).
    pub water_level: f32,
    /// +0x38: up to four neighbours; 0xFF free.
    pub neighbours: [u8; 4],
    /// +0x3C: sections hidden while this one holds the camera; 0xFF free
    /// (only ever 0xFF in the game).
    pub hidden_links: [u8; 4],
    /// +0x40, +0x42: the opaque and the translucent model (0 none).
    pub models: [u16; 2],
    /// +0x44, +0x48.
    pub textures: [Option<TextureBlockRef>; 2],
    /// +0x4C.
    pub flags: SectionFlags,
    /// +0x50: per layer, the vertex set (mesh groups) with mesh effects.
    pub vertex_sets: [Option<MeshGroupsRef>; 2],
}

/// The control mask `set_section_mode` pushes for a cutscene (the code literal
/// of `func_80801724`).
pub const SECTIONS_CUTSCENE_MASK: ControlMask = ControlMask(0x77);

/// The far draw distance of the two draw passes (`R_808029A0`, a code
/// constant of the TU's late rodata).
pub const FAR: f32 = 29999.0;

/// The margin the box of a section is grown by (`D_808029B0`, the TU's one
/// initialised datum: three times 50).
pub const SECTION_MARGIN: Vec3 = Vec3::new(50.0, 50.0, 50.0);

/// The host of the vertex sets' mesh effects (the constant 2 of
/// `func_808005D0`).
const SECTION_HOST: MeshEffectHost = MeshEffectHost(2);

/// The maps whose set-up is wave 5's lagoon (`gcmapsects_entrypoint_15`'s
/// literals).
mod maps {
    pub const JRL_JOLLY_ROGERS_LAGOON: u16 = 0x1A7;
    pub const JRL_ATLANTIS: u16 = 0x1A8;
    pub const JRL_SEA_BOTTOM: u16 = 0x1A9;
}

/// The word `MapSection::flags` (+0x4C; the original's bitfield, the first
/// field the top bit). Bit 25 is never set or read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SectionFlags(pub u32);

impl SectionFlags {
    /// Bit 31: drawn this frame.
    pub const DRAWN: u32 = 1 << 31;
    /// Bit 30: holds the point this frame.
    pub const HOLDS_POINT: u32 = 1 << 30;
    /// Bit 29: wanted (its models stay loaded).
    pub const WANTED: u32 = 1 << 29;
    /// Bit 28: the opaque model is held by the section.
    pub const MODEL_HELD: u32 = 1 << 28;
    /// Bit 27: drawing the section wants the sky.
    pub const WANTS_SKY: u32 = 1 << 27;
    /// Bit 26: wanted in the frame before.
    pub const WAS_WANTED: u32 = 1 << 26;
    /// Bit 24: drawing the section shows the map's translucent layer.
    pub const SHOWS_TRANSLUCENT: u32 = 1 << 24;

    /// Whether the bit is set.
    #[must_use]
    pub fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }

    /// Sets or clears the bit.
    pub fn set(&mut self, bit: u32, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// The mode of the sections (+0x7F; exactly the three values the module writes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionMode {
    /// 1: the player and the camera place the sections.
    Play = 1,
    /// 2: a cutscene runs; the main player's controls are masked.
    Cutscene = 2,
    /// 3: before the sections are set up.
    Off = 3,
}

/// The lagoon's parts: the set-ups and the hooks are wave 5's
/// (`world::environments::jolly_rogers_lagoon::map_sections`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LagoonPart {
    /// The top part (`JRL_JOLLY_ROGERS_LAGOON`).
    #[doc(alias = "gcmapsects_lagoontop_entrypoint_1")]
    Top,
    /// The middle part (`JRL_ATLANTIS`).
    #[doc(alias = "gcmapsects_lagoonmid_entrypoint_1")]
    Mid,
    /// The bottom part (`JRL_SEA_BOTTOM`).
    #[doc(alias = "gcmapsects_lagoonbot_entrypoint_1")]
    Bottom,
}

/// The up-call to wave 5: the lagoon's set-ups and frame hooks. The hooks get
/// the world and reach the sections through `SceneState`.
pub trait JollyRogersLagoonWorld {
    /// `gcmapsects_lagoontop_entrypoint_0`, `_lagoonmid_`, `_lagoonbot_`.
    fn set_up_lagoon_sections(&mut self, part: LagoonPart);
    /// The hooks `gcmapsects_lagoon*_entrypoint_1`.
    fn run_lagoon_section_hook(&mut self, part: LagoonPart);
}

impl Default for MapSections {
    /// The state at boot (BSS): everything zero, the mode `Off`.
    fn default() -> Self {
        MapSections {
            records: Vec::new(),
            capacity: 0,
            hook: None,
            current: 0,
            loaded: 0,
            next_sky: 0,
            sky_shown: 0,
            sky_wanted: 0,
            next_translucent: 0,
            translucent_visible: 0,
            mode: SectionMode::Off,
            point_mode: 0,
            vertex_set_mask: 0,
            player_placed: 0,
            keep_all: 0,
        }
    }
}

/// What the unit's functions call: one method per original callee.
pub trait MapSectionsServices {
    /// `func_800D73CC`: whether the asset is in the cache.
    fn asset_in_cache(&mut self, id: u16) -> bool;
    /// `func_800D5B24`: marks the next asset as the map's.
    fn mark_map_asset(&mut self);
    /// `func_800D674C`: the asset of the cache.
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800D6B0C`: the asset when it is cached, else none.
    fn asset_if_cached(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800D70F8`: holds or releases the asset.
    fn adjust_holds_of(&mut self, id: u16, hold: bool);
    /// `func_800D6CEC`: frees the asset's entry.
    fn free_entry(&mut self, id: u16);
    /// `func_800D62E4`: ends one use of the asset.
    fn end_asset_use(&mut self, id: u16);
    /// `func_800E4AF0`: whether the asset is streaming in.
    fn is_streaming(&mut self, id: u16) -> bool;
    /// `func_800E4BB8`: cancels the asset's stream.
    fn cancel_stream(&mut self, id: u16);
    /// `func_800E488C`: one step of the asset's stream; whether it is in.
    fn stream_step(&mut self, id: u16) -> bool;
    /// `func_800D731C`: the model's animated-texture slot.
    fn texture_slot_of(&mut self, id: u16) -> u8;
    /// `func_800B27FC`: whether the model has a texture section.
    fn has_texture_section(&mut self, model: AssetRef) -> bool;
    /// `_dbtex_entrypoint_0`: loads the model's textures.
    fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef>;
    /// `_dbtex_entrypoint_1`: frees textures.
    fn free_textures(&mut self, textures: TextureBlockRef);
    /// `func_800B274C`: whether the model has a mesh-group section.
    fn has_mesh_group_section(&mut self, model: AssetRef) -> bool;
    /// `_glidmake_entrypoint_5`: builds the mesh groups of a model at the
    /// origin of a section (the original passes the record's address).
    fn new_mesh_groups(&mut self, model_asset: u16, section: usize) -> Option<MeshGroupsRef>;
    /// `_glidmake_entrypoint_4`: frees mesh groups.
    fn free_mesh_groups(&mut self, groups: MeshGroupsRef);
    /// `_idworldmake_entrypoint_2`: removes the groups' mesh effects.
    fn remove_mesh_effects(&mut self, groups: MeshGroupsRef);
    /// `_idworldmake_entrypoint_0`: creates the groups' mesh effects.
    fn create_mesh_effects(&mut self, groups: MeshGroupsRef, host: MeshEffectHost);
    /// `func_800B2840`: the model's vertices.
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// `_glid_entrypoint_5`: binds the groups to a vertex set.
    fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: VertexBufferRef);
    /// `func_800BF774`: applies the map part selectors.
    fn apply_map_part_selectors(&mut self);
    /// `func_800DF830`: the draw's render mode.
    fn set_render_mode(&mut self, mode: i32);
    /// `func_800DF7E8`: the draw's animated-texture slot.
    fn set_anim_texture_slot(&mut self, slot: u8);
    /// `func_800DF7DC`: the draw's texture block.
    fn set_texture_block(&mut self, textures: Option<TextureBlockRef>);
    /// `func_800DF818`: the draw's vertex block.
    fn set_vertex_block(&mut self, vertices: VertexBufferRef);
    /// `func_800DF440`: the draw's frustum test.
    fn set_frustum_test(&mut self, on: bool);
    /// `func_800DF428`: the draw's distance.
    fn set_draw_distance(&mut self, distance: f32);
    /// `func_800DF4B0`: the draw's geometry table.
    fn select_geometry_table(&mut self, table: i32);
    /// `func_800DE448`: draws the model at the origin of a section (the
    /// original passes the record's address, no rotation, scale 1 and a
    /// fifth argument of none); whether it drew.
    fn draw_model(&mut self, list: &mut DisplayList, section: usize, model: AssetRef) -> bool;
    /// `func_800E3E8C`: whether the section's sphere (its centre and radius)
    /// is in the view.
    fn sphere_is_visible(&mut self, section: usize) -> bool;
    /// `func_800E3D0C`: whether the section's box is in the view.
    fn box_is_visible(&mut self, section: usize) -> bool;
    /// `func_8008FE68`: the main player's position.
    fn player_position(&mut self) -> Vec3;
    /// `func_80090128`: whether the main player is present.
    fn main_player_present(&mut self) -> bool;
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;
    /// `func_800F4CEC` of the main player: pushes a control mask.
    fn push_control_mask(&mut self, mask: ControlMask);
    /// `func_800F4CC0` of the main player: pops the control mask.
    fn pop_control_mask(&mut self);
    /// `func_800DB9B0`: whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> MapId;
    /// `func_800BFF4C`: loads the sky.
    fn load_sky(&mut self);
    /// `func_800BFF28`: frees the sky.
    fn free_sky(&mut self);
    /// `func_800BF4DC`: shows or hides a layer of the map.
    fn set_layer_visible(&mut self, layer: MapLayer, visible: i32);
}

/// The world the unit's functions need.
pub trait MapSectionsWorld: SceneState + MapSectionsServices + JollyRogersLagoonWorld {}

impl<W: SceneState + MapSectionsServices + JollyRogersLagoonWorld> MapSectionsWorld for W {}

fn state<W: SceneState>(world: &W) -> &MapSections {
    &world.scene().map.sections
}

fn state_mut<W: SceneState>(world: &mut W) -> &mut MapSections {
    &mut world.scene_mut().map.sections
}

fn count<W: SceneState>(world: &W) -> usize {
    state(world).records.len()
}

fn section<W: SceneState>(world: &W, index: usize) -> &MapSection {
    &state(world).records[index]
}

fn section_mut<W: SceneState>(world: &mut W, index: usize) -> &mut MapSection {
    &mut state_mut(world).records[index]
}

fn flag<W: SceneState>(world: &W, index: usize, bit: u32) -> bool {
    section(world, index).flags.has(bit)
}

fn set_flag<W: SceneState>(world: &mut W, index: usize, bit: u32, on: bool) {
    section_mut(world, index).flags.set(bit, on);
}

/// The model of a layer in the cache; the original reads through the null
/// asset when the cache gives none (G-L7-9).
fn cached_model<W: MapSectionsWorld>(world: &mut W, id: u16, index: usize) -> AssetRef {
    match world.cached_asset(id) {
        Some(model) => model,
        None => panic!("map sections: model {id} of section {index} not in the cache"),
    }
}

// ---------------------------------------------------------------- set-up (wave 5 calls these)

/// Appends a section: the box grows by the margin, the sphere is the grown
/// box's (centre and distance to its low corner), both models and the water
/// level are the arguments, the neighbours and links are free, the sky and
/// the translucent layer are wanted.
///
/// # Panics
///
/// "map sections: no room for section {count} (capacity {capacity})" when
/// the records are full (G-L7-8; the original writes beside the block).
#[doc(alias = "gcmapsects_entrypoint_0")]
pub fn add_section<W: SceneState>(
    world: &mut W,
    models: [i16; 2],
    origin: &Vec3,
    low: &Vec3,
    high: &Vec3,
    water_level: f32,
) {
    let sections = state_mut(world);
    assert!(
        sections.records.len() < usize::from(sections.capacity),
        "map sections: no room for section {} (capacity {})",
        sections.records.len(),
        sections.capacity
    );
    let mut record = MapSection::default();
    vec3::copy(&mut record.origin, origin);
    vec3::copy(&mut record.low, low);
    vec3::copy(&mut record.high, high);
    vec3::subtract_assign(&mut record.low, &SECTION_MARGIN);
    vec3::add_assign(&mut record.high, &SECTION_MARGIN);
    vec3::add(&mut record.centre, &record.low, &record.high);
    vec3::scale_assign(&mut record.centre, 0.5);
    record.radius = vec3::distance(&record.centre, &record.low);
    record.water_level = water_level;
    record.neighbours = [0xFF; 4];
    record.hidden_links = [0xFF; 4];
    record.models = [models[0] as u16, models[1] as u16];
    record.flags = SectionFlags(SectionFlags::WANTS_SKY | SectionFlags::SHOWS_TRANSLUCENT);
    sections.records.push(record);
}

/// Sets a section's `WANTS_SKY` from bit 0 of `on`.
#[doc(alias = "gcmapsects_entrypoint_1")]
pub fn set_section_wants_sky<W: SceneState>(world: &mut W, section: i16, on: i32) {
    set_flag(
        world,
        section as usize,
        SectionFlags::WANTS_SKY,
        on & 1 != 0,
    );
}

/// Sets a section's `SHOWS_TRANSLUCENT` from bit 0 of `on`.
#[doc(alias = "gcmapsects_entrypoint_2")]
pub fn set_section_shows_translucent<W: SceneState>(world: &mut W, section: i16, on: i32) {
    set_flag(
        world,
        section as usize,
        SectionFlags::SHOWS_TRANSLUCENT,
        on & 1 != 0,
    );
}

/// Links two sections as neighbours: each gets the other in its first free
/// slot (a full list is left).
#[doc(alias = "gcmapsects_entrypoint_3")]
pub fn link_sections<W: SceneState>(world: &mut W, a: i16, b: i16) {
    for (from, to) in [(a, b), (b, a)] {
        let neighbours = &mut section_mut(world, from as usize).neighbours;
        if let Some(slot) = neighbours.iter_mut().find(|slot| **slot == 0xFF) {
            *slot = to as u8;
        }
    }
}

/// Reserves room for `count` sections (0: nothing).
#[doc(alias = "gcmapsects_entrypoint_10")]
pub fn reserve_sections<W: SceneState>(world: &mut W, count: i32) {
    if count != 0 {
        let sections = state_mut(world);
        sections.capacity = count as u8;
        sections.records.reserve(usize::from(sections.capacity));
    }
}

/// Sets the next frame's sky and translucent-layer bytes. No caller in the game.
#[doc(alias = "gcmapsects_entrypoint_11")]
pub fn set_next_sky_and_translucent<W: SceneState>(world: &mut W, sky: i32, translucent: i32) {
    let sections = state_mut(world);
    sections.next_sky = sky as u8;
    sections.next_translucent = translucent as u8;
}

/// Sets the frame hook (wave 5's functions).
#[doc(alias = "gcmapsects_entrypoint_12")]
pub fn set_section_hook<W: SceneState>(world: &mut W, hook: Option<LagoonPart>) {
    state_mut(world).hook = hook;
}

/// Sets the point mode (0: points against the boxes). No caller in the game.
#[doc(alias = "gcmapsects_entrypoint_13")]
pub fn set_point_mode<W: SceneState>(world: &mut W, mode: i32) {
    state_mut(world).point_mode = mode as u8;
}

/// Sets the vertex-set mask (bit i lets layer i have a vertex set).
#[doc(alias = "gcmapsects_entrypoint_14")]
pub fn set_vertex_set_mask<W: SceneState>(world: &mut W, mask: i32) {
    state_mut(world).vertex_set_mask = mask as u8;
}

// ---------------------------------------------------------------- the root's calls

/// Starts the sections for the current map: the state is reset; the
/// lagoon's three maps set their sections up (and keep them all wanted).
#[doc(alias = "gcmapsects_entrypoint_15")]
pub fn init_sections<W: MapSectionsWorld>(world: &mut W) {
    {
        let sections = state_mut(world);
        sections.records = Vec::new();
        sections.capacity = 0;
        sections.loaded = 0;
        sections.sky_wanted = 1;
        sections.translucent_visible = 1;
        sections.sky_shown = 1;
        sections.mode = SectionMode::Off;
        sections.current = -1;
        sections.player_placed = 0;
        sections.hook = None;
        sections.next_sky = 0;
        sections.next_translucent = 0;
        sections.point_mode = 0;
        sections.vertex_set_mask = 0;
    }
    let part = match world.current_map().0 {
        maps::JRL_JOLLY_ROGERS_LAGOON => Some(LagoonPart::Top),
        maps::JRL_ATLANTIS => Some(LagoonPart::Mid),
        maps::JRL_SEA_BOTTOM => Some(LagoonPart::Bottom),
        _ => None,
    };
    if let Some(part) = part {
        world.set_up_lagoon_sections(part);
        state_mut(world).keep_all = 1;
    }
    if count(world) != 0 {
        set_section_mode(world, SectionMode::Play);
    }
    let keep_all = state(world).keep_all;
    for index in 0..count(world) {
        let wanted = flag(world, index, SectionFlags::WANTED);
        set_flag(world, index, SectionFlags::DRAWN, false);
        set_flag(world, index, SectionFlags::HOLDS_POINT, true);
        set_flag(world, index, SectionFlags::WAS_WANTED, wanted);
        set_flag(world, index, SectionFlags::WANTED, keep_all & 1 != 0);
    }
    load_sections(world, keep_all);
}

/// Frees the sections when any were reserved or added. The mode becomes
/// `Off` without `set_section_mode`: a map freed in `Cutscene` leaves the
/// main player's control mask pushed (G-L7-10, reproduced).
#[doc(alias = "gcmapsects_entrypoint_16")]
pub fn free_sections<W: MapSectionsWorld>(world: &mut W) {
    if count(world) != 0 || state(world).capacity != 0 {
        unload_all_sections(world);
        let sections = state_mut(world);
        sections.records = Vec::new();
        sections.capacity = 0;
        sections.loaded = 0;
        sections.sky_wanted = 1;
        sections.translucent_visible = 1;
        sections.mode = SectionMode::Off;
    }
}

/// Asks for the wanted models to be loaded again (the next update does it).
/// The decomp types the argument as an actor; it is the block.
#[doc(alias = "gcmapsects_entrypoint_8")]
pub fn refresh_sections<W: SceneState>(world: &mut W) {
    state_mut(world).loaded = 0;
}

/// The frame's update: the frame's flags are reset, the mode follows the
/// cutscene, the player and the camera are placed, the hook runs, the
/// unwanted sections are unloaded, the wanted models are loaded or streamed
/// and the vertex sets are kept bound.
#[doc(alias = "gcmapsects_entrypoint_9")]
pub fn update_sections<W: MapSectionsWorld>(world: &mut W) {
    {
        let sections = state_mut(world);
        sections.sky_wanted = sections.next_sky;
        sections.translucent_visible = sections.next_translucent;
    }
    let keep_all = state(world).keep_all;
    for index in 0..count(world) {
        let wanted = flag(world, index, SectionFlags::WANTED);
        set_flag(world, index, SectionFlags::DRAWN, false);
        set_flag(world, index, SectionFlags::HOLDS_POINT, false);
        set_flag(world, index, SectionFlags::WAS_WANTED, wanted);
        set_flag(world, index, SectionFlags::WANTED, keep_all & 1 != 0);
    }
    match state(world).mode {
        SectionMode::Play => {
            if world.in_cutscene() {
                set_section_mode(world, SectionMode::Cutscene);
            }
        }
        SectionMode::Cutscene => {
            if !world.in_cutscene() {
                set_section_mode(world, SectionMode::Play);
            }
        }
        SectionMode::Off => {}
    }
    match state(world).mode {
        SectionMode::Play => {
            place_player(world);
            place_camera(world);
        }
        SectionMode::Cutscene => state_mut(world).loaded = 0,
        SectionMode::Off => {}
    }
    if let Some(part) = state(world).hook {
        world.run_lagoon_section_hook(part);
    }
    let mut index = 0;
    while index < count(world) {
        if !flag(world, index, SectionFlags::WANTED) {
            unload_section(world, index);
        }
        index += 1;
    }
    if state(world).loaded == 0 {
        let keep_all = state(world).keep_all;
        load_sections(world, keep_all);
    } else {
        stream_sections(world);
    }
    let mut index = 0;
    while index < count(world) {
        if flag(world, index, SectionFlags::WANTED) {
            let opaque = section(world, index).models[0];
            let model = world.asset_if_cached(opaque);
            sync_vertex_sets(world, index, model);
        }
        index += 1;
    }
}

/// Before the draw: the camera places the sections again, the sky is loaded
/// or freed as the drawn sections want (only on a change) and the map's
/// translucent layer is shown or hidden. The original calls the camera's
/// placement without its argument; the port passes the world.
#[doc(alias = "gcmapsects_entrypoint_17")]
pub fn prepare_sections_for_draw<W: MapSectionsWorld>(world: &mut W) {
    place_camera(world);
    let sections = state(world);
    if sections.sky_shown != sections.sky_wanted {
        if sections.sky_wanted != 0 {
            world.load_sky();
        } else {
            world.free_sky();
        }
        let wanted = state(world).sky_wanted;
        state_mut(world).sky_shown = wanted;
    }
    let visible = i32::from(state(world).translucent_visible);
    world.set_layer_visible(MapLayer::Translucent, visible);
}

/// Draws the drawn sections' opaque models that are in the cache. The list
/// is the frame's (the original does not read it; the model draw takes it).
#[doc(alias = "gcmapsects_entrypoint_18")]
pub fn draw_opaque_sections<W: MapSectionsWorld>(world: &mut W, list: &mut DisplayList) {
    let mut index = 0;
    while index < count(world) {
        let current = index;
        index += 1;
        if !flag(world, current, SectionFlags::DRAWN) {
            continue;
        }
        let id = section(world, current).models[0];
        if id == 0 {
            continue;
        }
        let Some(model) = world.cached_asset(id) else {
            continue;
        };
        let vertices = world.model_vertices(model);
        world.apply_map_part_selectors();
        world.set_render_mode(1);
        let slot = world.texture_slot_of(id);
        if slot != 0 {
            world.set_anim_texture_slot(slot);
        }
        let textures = section(world, current).textures[0];
        world.set_texture_block(textures);
        world.set_vertex_block(vertices);
        world.set_frustum_test(false);
        world.set_draw_distance(FAR);
        world.select_geometry_table(2);
        if !world.draw_model(list, current, model) {
            world.end_asset_use(id);
        }
    }
}

/// Draws the drawn sections' translucent models that are in the cache (as
/// `draw_opaque_sections`; the call order differs).
#[doc(alias = "gcmapsects_entrypoint_19")]
pub fn draw_translucent_sections<W: MapSectionsWorld>(world: &mut W, list: &mut DisplayList) {
    let mut index = 0;
    while index < count(world) {
        let current = index;
        index += 1;
        if !flag(world, current, SectionFlags::DRAWN) {
            continue;
        }
        let id = section(world, current).models[1];
        if id == 0 {
            continue;
        }
        let Some(model) = world.cached_asset(id) else {
            continue;
        };
        let vertices = world.model_vertices(model);
        world.apply_map_part_selectors();
        world.set_render_mode(2);
        world.set_frustum_test(false);
        world.set_draw_distance(FAR);
        let textures = section(world, current).textures[1];
        world.set_texture_block(textures);
        world.set_vertex_block(vertices);
        world.select_geometry_table(2);
        if !world.draw_model(list, current, model) {
            world.end_asset_use(id);
        }
    }
}

/// Whether the player was placed once and no section held them. The
/// decomp's C has no return when the player was not placed; the original
/// returns the failed test's 0.
#[doc(alias = "gcmapsects_entrypoint_24")]
#[must_use]
pub fn sections_lost_player<W: SceneState>(world: &W) -> bool {
    let sections = state(world);
    sections.player_placed != 0 && sections.current == -1
}

/// Ends this frame's use of a drawn section's opaque model; whether it was
/// used. No caller in the game.
#[doc(alias = "gcmapsects_entrypoint_27")]
pub fn end_drawn_section_use<W: MapSectionsWorld>(world: &mut W, section_index: i32) -> bool {
    if count(world) == 0 {
        return false;
    }
    let index = section_index as usize;
    if flag(world, index, SectionFlags::DRAWN) {
        let id = section(world, index).models[0];
        if world.asset_if_cached(id).is_some() {
            world.end_asset_use(id);
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- helpers of the TU

/// Loads a section's missing textures, layer by layer: a layer with a model
/// and no textures gets them when the model has a texture section; the
/// model's cache entry is freed after each.
///
/// # Panics
///
/// "map sections: model {id} of section {index} not in the cache" when the
/// cache gives no model for a layer that needs textures (G-L7-9).
#[doc(alias = "func_80800250_gcmapsects")]
pub fn load_section_textures<W: MapSectionsWorld>(world: &mut W, index: usize) {
    for layer in 0..2 {
        if section(world, index).textures[layer].is_some() {
            continue;
        }
        let id = section(world, index).models[layer];
        if id == 0 {
            continue;
        }
        let model = cached_model(world, id, index);
        if world.has_texture_section(model) {
            let textures = world.load_model_textures(model);
            section_mut(world, index).textures[layer] = textures;
        }
        world.free_entry(id);
    }
}

/// Frees a section's textures.
#[doc(alias = "func_8080035C_gcmapsects")]
pub fn free_section_textures<W: MapSectionsWorld>(world: &mut W, index: usize) {
    for layer in 0..2 {
        if let Some(textures) = section_mut(world, index).textures[layer].take() {
            world.free_textures(textures);
        }
    }
}

/// Unloads a section: it is no longer wanted or drawn, its models are
/// released and freed, the opaque stream is cancelled and the vertex sets
/// are freed.
#[doc(alias = "func_808003F4_gcmapsects")]
pub fn unload_section<W: MapSectionsWorld>(world: &mut W, index: usize) {
    set_flag(world, index, SectionFlags::WANTED, false);
    set_flag(world, index, SectionFlags::DRAWN, false);
    let [opaque, translucent] = section(world, index).models;
    if flag(world, index, SectionFlags::MODEL_HELD) {
        world.adjust_holds_of(opaque, false);
        set_flag(world, index, SectionFlags::MODEL_HELD, false);
    }
    if world.asset_in_cache(opaque) {
        world.free_entry(opaque);
    }
    if translucent != 0 && world.asset_in_cache(translucent) {
        world.adjust_holds_of(translucent, false);
        world.free_entry(translucent);
    }
    if world.is_streaming(opaque) {
        world.cancel_stream(opaque);
    }
    for layer in 0..2 {
        if let Some(groups) = section_mut(world, index).vertex_sets[layer].take() {
            world.remove_mesh_effects(groups);
            world.free_mesh_groups(groups);
        }
    }
}

/// Frees a section's vertex sets when its opaque model is gone; else
/// creates the missing ones (for the layers with a model and a bit in the
/// mask; with mesh effects) and binds every set to its model's vertices.
/// Ported from the asm (the decomp is `NONMATCHING`).
///
/// # Panics
///
/// As `load_section_textures`, for the translucent model (G-L7-9).
#[doc(alias = "func_808005D0_gcmapsects")]
pub fn sync_vertex_sets<W: MapSectionsWorld>(world: &mut W, index: usize, model: Option<AssetRef>) {
    let Some(opaque_model) = model else {
        for layer in 0..2 {
            if let Some(groups) = section_mut(world, index).vertex_sets[layer].take() {
                world.remove_mesh_effects(groups);
                world.free_mesh_groups(groups);
            }
        }
        return;
    };
    for layer in 0..2 {
        let id = section(world, index).models[layer];
        let mask = state(world).vertex_set_mask;
        if id != 0 && mask & (1 << layer) != 0 && section(world, index).vertex_sets[layer].is_none()
        {
            let layer_model = if layer == 0 {
                opaque_model
            } else {
                cached_model(world, id, index)
            };
            let groups = if world.has_mesh_group_section(layer_model) {
                world.new_mesh_groups(id, index)
            } else {
                None
            };
            section_mut(world, index).vertex_sets[layer] = groups;
            if let Some(groups) = groups {
                world.create_mesh_effects(groups, SECTION_HOST);
            }
        }
    }
    for layer in 0..2 {
        if let Some(groups) = section(world, index).vertex_sets[layer] {
            let layer_model = if layer == 0 {
                opaque_model
            } else {
                let id = section(world, index).models[1];
                cached_model(world, id, index)
            };
            let vertices = world.model_vertices(layer_model);
            world.set_mesh_group_vertices(groups, vertices);
        }
    }
}

/// Loads and holds the wanted sections' models (all of them with
/// `load_all`) and makes every section's textures; outside a cutscene the
/// models count as loaded.
#[doc(alias = "func_80800A08_gcmapsects")]
pub fn load_sections<W: MapSectionsWorld>(world: &mut W, load_all: u8) {
    let mut index = 0;
    while index < count(world) {
        if flag(world, index, SectionFlags::WANTED) || load_all != 0 {
            let id = section(world, index).models[0];
            if id != 0 && !world.asset_in_cache(id) {
                world.mark_map_asset();
                let _ = world.cached_asset(id);
                world.adjust_holds_of(id, true);
                set_flag(world, index, SectionFlags::MODEL_HELD, true);
            }
            let id = section(world, index).models[1];
            if id != 0 && !world.asset_in_cache(id) {
                world.mark_map_asset();
                let _ = world.cached_asset(id);
                world.adjust_holds_of(id, true);
            }
        }
        load_section_textures(world, index);
        index += 1;
    }
    if !world.in_cutscene() {
        state_mut(world).loaded = 1;
    }
}

/// Streams the wanted sections' missing opaque models in: when a stream is
/// done the model is held; else the section is neither drawn nor holds the
/// point.
#[doc(alias = "func_80800B58_gcmapsects")]
pub fn stream_sections<W: MapSectionsWorld>(world: &mut W) {
    let mut index = 0;
    while index < count(world) {
        if flag(world, index, SectionFlags::WANTED) {
            let id = section(world, index).models[0];
            if !world.asset_in_cache(id) {
                if world.stream_step(id) {
                    let _ = world.cached_asset(id);
                    world.adjust_holds_of(id, true);
                    set_flag(world, index, SectionFlags::MODEL_HELD, true);
                } else {
                    set_flag(world, index, SectionFlags::DRAWN, false);
                    set_flag(world, index, SectionFlags::HOLDS_POINT, false);
                }
            }
        }
        index += 1;
    }
}

/// Unloads every section and frees its textures. The original's `int` has
/// no value.
#[doc(alias = "func_80800C54_gcmapsects")]
pub fn unload_all_sections<W: MapSectionsWorld>(world: &mut W) {
    let mut index = 0;
    while index < count(world) {
        unload_section(world, index);
        free_section_textures(world, index);
        index += 1;
    }
}

/// Marks a section drawn, wanted and holding the point, with its neighbours
/// drawn and wanted, when the point is in its sphere and box; the sky and
/// the translucent layer follow its wishes. The index when it holds the
/// point, else none.
#[doc(alias = "func_80800DC8_gcmapsects")]
pub fn enter_section_box<W: SceneState>(
    world: &mut W,
    index: usize,
    point: &Vec3,
) -> Option<usize> {
    let record = section(world, index);
    if is_point_in_sphere(&record.centre, record.radius, point)
        && is_point_in_box(&record.low, &record.high, point)
    {
        let mut flags = record.flags;
        flags.set(SectionFlags::DRAWN, true);
        flags.set(SectionFlags::WANTED, true);
        flags.set(SectionFlags::HOLDS_POINT, true);
        section_mut(world, index).flags = flags;
        wish_of(world, index);
        draw_neighbours(world, index);
        return Some(index);
    }
    None
}

/// The sky and the translucent layer a section wants.
fn wish_of<W: SceneState>(world: &mut W, index: usize) {
    if flag(world, index, SectionFlags::WANTS_SKY) {
        state_mut(world).sky_wanted = 1;
    }
    if flag(world, index, SectionFlags::SHOWS_TRANSLUCENT) {
        state_mut(world).translucent_visible = 1;
    }
}

/// Marks a section's neighbours (until the first free slot) drawn and wanted.
fn draw_neighbours<W: SceneState>(world: &mut W, index: usize) {
    let neighbours = section(world, index).neighbours;
    for neighbour in neighbours {
        if neighbour == 0xFF {
            break;
        }
        let neighbour = usize::from(neighbour);
        set_flag(world, neighbour, SectionFlags::DRAWN, true);
        set_flag(world, neighbour, SectionFlags::WANTED, true);
    }
}

/// Marks a section and its neighbours drawn and wanted when the view sees its
/// sphere and box (as `enter_section_box`, without holding the point); a
/// section already drawn stays.
#[doc(alias = "func_80801174_gcmapsects")]
pub fn show_section_if_visible<W: MapSectionsWorld>(world: &mut W, index: usize) -> bool {
    if flag(world, index, SectionFlags::DRAWN) {
        return true;
    }
    if world.sphere_is_visible(index) && world.box_is_visible(index) {
        set_flag(world, index, SectionFlags::DRAWN, true);
        set_flag(world, index, SectionFlags::WANTED, true);
        wish_of(world, index);
        draw_neighbours(world, index);
        return true;
    }
    false
}

/// Marks a section as holding the point (and wanted) when the point is in its
/// sphere; a section that already holds one stays. No caller reads the result.
#[doc(alias = "func_80801320_gcmapsects")]
pub fn enter_section_sphere<W: SceneState>(world: &mut W, index: usize, point: &Vec3) -> bool {
    if flag(world, index, SectionFlags::HOLDS_POINT) {
        return true;
    }
    let record = section(world, index);
    if is_point_in_sphere(&record.centre, record.radius, point) {
        set_flag(world, index, SectionFlags::WANTED, true);
        set_flag(world, index, SectionFlags::HOLDS_POINT, true);
        return true;
    }
    false
}

/// Hides the sections linked to a section that holds the point (the links
/// are never set in the game).
#[doc(alias = "func_808013C0_gcmapsects")]
pub fn hide_linked_sections<W: SceneState>(world: &mut W, index: usize) {
    if flag(world, index, SectionFlags::HOLDS_POINT) {
        let links = section(world, index).hidden_links;
        for link in links {
            if link == 0xFF {
                break;
            }
            set_flag(world, usize::from(link), SectionFlags::DRAWN, false);
        }
    }
}

/// Places the main player in the sections (when present): in the point mode
/// 0 against the boxes (the last section found is the current one, none
/// is -1), else against the spheres.
#[doc(alias = "func_80801554_gcmapsects")]
pub fn place_player<W: MapSectionsWorld>(world: &mut W) {
    let position = world.player_position();
    if world.main_player_present() {
        if state(world).point_mode == 0 {
            let mut found = -1;
            for index in 0..count(world) {
                if let Some(entered) = enter_section_box(world, index, &position) {
                    found = entered as i16;
                }
            }
            let sections = state_mut(world);
            sections.current = found;
            sections.player_placed = 1;
        } else {
            for index in 0..count(world) {
                enter_section_sphere(world, index, &position);
            }
        }
    }
}

/// Places the camera in the sections: in the point mode 0 against the boxes,
/// else the view's sections are shown, those holding the camera's point are
/// marked and their linked sections are hidden. The decomp is K&R; the
/// frame's update passes the block.
#[doc(alias = "func_80801640_gcmapsects")]
pub fn place_camera<W: MapSectionsWorld>(world: &mut W) {
    let position = world.camera_position();
    if state(world).point_mode == 0 {
        for index in 0..count(world) {
            enter_section_box(world, index, &position);
        }
    } else {
        for index in 0..count(world) {
            show_section_if_visible(world, index);
            enter_section_sphere(world, index, &position);
        }
        for index in 0..count(world) {
            hide_linked_sections(world, index);
        }
    }
}

/// Changes the mode: leaving `Cutscene` pops the main player's control mask,
/// entering it pushes `SECTIONS_CUTSCENE_MASK`.
#[doc(alias = "func_80801724_gcmapsects")]
pub fn set_section_mode<W: MapSectionsWorld>(world: &mut W, mode: SectionMode) {
    if state(world).mode == SectionMode::Cutscene {
        world.pop_control_mask();
    }
    state_mut(world).mode = mode;
    if state(world).mode == SectionMode::Cutscene {
        world.push_control_mask(SECTIONS_CUTSCENE_MASK);
    }
}

#[cfg(test)]
mod tests;
