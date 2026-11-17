# Plan: `bt_game_core::world::scene`, the frame's draw (from `core2/1EC3810.c`, `core2/1EC4CC0.c`, `core2/1EAC810.c`, `core2/1E993C0.c`, `core2/1E995C0.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The module's state, its traits and the ids
(`Scene`, `SceneState`, `SceneWorld`, `DrawLayer`) are declared in
`scene_map.md`.

## 1. Summary

The unit draws the world into a pane: the fixed order of sky, map,
props, players, particles and effects (ARCHITECTURE §4.5). It owns the
seven draw lists that a frame's props are sorted into by distance, fills
them from the cubes the camera sees, draws each list, draws a model prop
and a sprite prop for the leaf `props`, and draws and advances the sky.

The shape: the draw pass is a driver (a list of up-calls, 4b §5.3 step
9); the draw lists are `Vec`s of `DrawEntry` in `Scene` with methods; the
culling is a free function that walks a span of cube coordinates; the sky
is a struct of two layers.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800E9F20` (1: the frame's draw in `bt_render::gfx`, once per pane) | r the world's draw switch (`ManagerWorld::draw_switch`, state) | if the switch is 0 only `load_perspective`; else §6.1 | none | – | none | the draw switch 0 and other; the translucent test; the flashes' word | the list for the frame's buffers | what the steps draw |
| C2 | `func_800EB3D0` (2: C4, the framework's fill) | r the prop's position; r/w `draw_lists[layer]` | – (the list's growth is the `Vec`'s) | none | – | the differences, squares and their sum in 32 bits | layer 0 to 6; distances smaller, equal and larger than the entries'; an absent list | the list as a vector object (header derived); the entry's prop as a reference | – |
| C3 | `func_800EB51C` (7: C1 five times, the frame's 2D pass twice) | r `draw_lists[layer]`, the props' flags; w `current_layer` | per entry, in order: a marker's prop `draw_actor(marker, list)`, another `draw_plain_prop(prop, list)` | none | the layer's low halfword is stored | none | list absent, empty, with both kinds of prop | – | – |
| C4 | `func_800EB5E0` (2: C11, per cube and for the outside cube) | r the cube's prop range, the props, the markers' draw-layer masks | `camera_grid_position`; per enabled prop: not a model `advance_sprite_prop(prop)`; then C2 per layer (a marker's prop only if `Marker::actor_has_model`) | none | – | none | props enabled or not, model or not, marker or not, solid or not; masks 0, one bit, all eight bits (bit 7 has no layer) | – | – |
| C5 | `func_800EB70C`, `func_800EB750`, `func_800EB800` (the framework's set-up, tear-down; C11 and the framework's fill) | w `draw_lists`, `current_layer` (init only) | – | none | – | none | lists absent and present | freed lists as heap frees (I11) | – |
| C6 | `func_800EB7A8` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |
| C7 | `func_800EB854` (9: wave 5) | r `current_layer` | – | none | the halfword, sign-extended | none | – | – | – |
| C8 | `func_800D2F20` (4: C12, C13, the framework: 2) | – | `cube_size()` | none | – | `<< 2` in 32 bits | – | – | – |
| C9 | `func_800D2F44` (1: C11) | – | `view_scale()`, then for a cube in range `box_is_visible(low, high)` | none (integers to floats) | – | `coordinate * size` in 32 bits | the squared distance just below, at and above the squared range | – | – |
| C10 | – (H4, a part of `func_800D3104`) | | | | | | | | |
| C11 | `func_800D3104` (1: `fill_draw_lists`) | – | C5c; `camera_position`, `camera_forward`; `clamped_cube_coordinates`; `grid_layout` (state); `is_reflecting`; `view_scale` (up to twelve times: twice per axis in the test, once more per clamp that applies); C4 for the outside cube; `cube_size`; per cube of the span: the prop count (state), C9, C4 | **the conversions of the two clamps per axis** (a float difference to an integer); nothing of the unit's state is stored before them but the cleared lists | – | the span's coordinate sums in 32 bits | the camera inside, at the edge of and outside the grid; each of the three dominant axes, both signs; reflecting or not | the grid's layout from the spatial state words | – |
| C12 | `func_800BFAD0` (1: the leaf `props`) | – | `asset_for_draw(model)`, C8, `set_draw_distance`, `set_distance_fade(true)`, `set_render_mode`, `clear_part_selectors`, `texture_slot_of(model)`, `set_anim_texture_slot`, `draw_model` | none | the scale's bits pass through | none | – | – | – |
| C13 | `func_800BFB58` (1: the leaf `props`) | – | `asset_for_draw(sprite)`, C8, `set_sprite_draw_distance`, `set_sprite_distance_fade(true)`, `set_sprite_colour`, `sprite_format_flags`, `set_sprite_combine_mode` (one of two literals), `draw_billboard` | none | the colour's three values are computed as `int`s | the low byte of each colour value | darkening 0, 15, 16 (wraps below 0) | – | – |
| C14 | `func_800BFD6C` (1: C1) | r the sky; w the layers' `vertex_set` | nothing without the first layer's model; else `clip_range`, `set_clip_range` (a literal near, the sky's far), `camera_position`, `load_perspective`; per layer with a model: the part selectors (`scene_map.md` F30), `set_point_buffer`, `set_texture_block`, `set_vertex_block`, `select_geometry_table`, `draw_model` at the camera with the yaw of H's doc; with a second set `update_enabled()` and the flip; at the end `set_clip_range` back | none | – | `vertex_set ^ 1` (a word) | first model absent; second layer with and without a model; second set; update on and off | – | – |
| C15 | `func_800BFF28`, `func_800BFF4C`, `func_800C0064` (lifecycle; `init_world`) | – | `free_sky_layers`; `load_sky_layers`; `load_sky_layer_textures(map)` | none | – | none | – | the block's address is the stub's argument | – |
| C16 | `func_800BFF70` (1: the world's update) | r/w `sky.time` | `FrameTime::delta` (runs) | none | – | none | – | – | – |
| C17 | `func_800BFFA0` (none) | r `layers[layer].mesh_groups` | – | none | – | none | layer 0 and 1 | – | – |
| C18 | `func_800BFFB4` (2: a spell, the lens flare) | r `layers[layer].points` | with a buffer `model_point(points, index)` | none | – | none | layer 0 and 1 (Q-4b1-6); buffer absent | the point goes to the caller's vector only with a buffer | – |
| C19 | `func_800BFFF4` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |

`func_800BFCD0` and `func_800BFD00` (the sky's part selectors) are
`scene_map.md`'s C21 and C22.

Exceptions to O6 and O7: none. The helper `flip_vertex_sets` (H5)
replaces the same block in `func_800BE7F8` and `func_800BFD6C` (O7): its
two stub calls and the store of the index keep their order (first call,
the index, second call); nothing can stop between them.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80132E80` (seven vectors of 8-byte entries) | game state | `Scene::draw_lists: [Option<Vec<DrawEntry>>; 7]`; a list is made with the first prop of its layer and has no bound (the original's vector grows on the heap, D-20) |
| `D_80132E9C` | game state | `Scene::current_layer` |
| `D_80128770` (0x140 bytes) | game state | `Scene::sky: Sky` (T4), two `SkyLayer`s (T3; the original keeps each field as an array of two inside the one block) |
| `D_80125B00` | a float literal of the code (Q-4b1-18) | a private constant of `culling.rs` |
| the font table and its string in `core2/1EAC810.c` | another module's (`bt_render::sprite`) | – |

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/scene_draw.rs`):

```rust
//! `world::scene`, unit "the frame's draw" (plan `scene_draw.md`): the draw
//! pass, the seven draw lists, the cubes' culling, the two prop draws, the
//! sky. Port files: `world/scene/draw_pass.rs` (F1), `world/scene/draw_lists.rs`
//! (T1, F2-F8), `world/scene/culling.rs` (F9-F11), `world/scene/prop_draw.rs`
//! (T2, F12, F13), `world/scene/sky_layers.rs` (T3, T4, F14-F20).

use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;

use crate::iface::traits::CameraWorld;
use crate::manager::{ManagerState, ManagerWorld, MapId};
use crate::scene_map::{DrawLayer, PartSelectors, Scene, SceneState, SceneWorld};
use crate::spatial_grid::GridWorld;
use crate::standins::*;

// ---------------------------------------------------------------- the draw pass

/// What the draw pass reaches.
pub trait WorldDraw:
    SceneState + SceneWorld + ManagerWorld + ViewWorld + ScreenEffectWorld + GridWorld + PartyWorld
    + ParticleWorld + CameraWorld + ModelRenderWorld
{
}

/// F1 [fixed]. Draws the world into a pane: with the draw switched off
/// only the perspective; else the steps of §6.1 in the original's order.
/// The original's second parameter is not used and not ported; its
/// display list comes from the frame's buffers (`func_800A7180`). [D]:
/// `int` without a result.
#[doc(alias = "func_800E9F20")]
pub fn draw_world<W: WorldDraw>(world: &mut W, list: &mut DisplayList, pane: i32) { todo!() }

/// H1 [preferred]. The steps before the players: sections' preparation, sky, perspective, fog, reflection set-up, opaque map, the lists' fill, the two solid layers.
fn draw_opaque_pass<W: WorldDraw>(world: &mut W, list: &mut DisplayList) { todo!() }

/// H2 [preferred]. From the players to the camera's effects and the players' overlays.
fn draw_translucent_pass<W: WorldDraw>(world: &mut W, list: &mut DisplayList, pane: i32) { todo!() }

// ---------------------------------------------------------------- the draw lists

/// T1 [fixed, 4b]. An entry of a draw list (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawEntry {
    /// +0x00 [O14].
    pub prop: CubePropRef,
    /// +0x04: the squared whole-unit distance to the reference, wrapped to 32 bits.
    pub distance_squared: i32,
}

/// F2 [fixed, 4b]. Inserts a prop into a layer's list (made on first use)
/// by the squared distance of the prop's position to the reference,
/// before the entries at the same distance or nearer.
#[doc(alias = "func_800EB3D0")]
pub fn add_to_draw_list<W: SceneState + PropsAccess>(world: &mut W, prop: CubePropRef, layer: DrawLayer, reference: &ShortVec3) { todo!() }

impl Scene {
    /// H6 [preferred]. The list's part of F2: where an entry of a distance goes, and the insert.
    fn insert_draw_entry(&mut self, layer: DrawLayer, entry: DrawEntry) { todo!() }

    /// F5 [fixed, 4b]. All seven lists absent, the current layer -1.
    #[doc(alias = "func_800EB70C")]
    pub fn init_draw_lists(&mut self) { todo!() }

    /// F6 [fixed, 4b]. Frees every list that exists.
    #[doc(alias = "func_800EB750")]
    pub fn free_draw_lists(&mut self) { todo!() }

    /// F7 [fixed, 4b]. Empties every list that exists.
    #[doc(alias = "func_800EB800")]
    pub fn clear_draw_lists(&mut self) { todo!() }

    /// F8 [fixed]. The layer drawn last, the halfword sign-extended.
    #[doc(alias = "func_800EB854")]
    pub fn current_draw_layer(&self) -> i32 { todo!() }
}

/// H3 [preferred]. The squared distance of two grid positions as the
/// original computes it: differences and products in 32 bits, wrapping.
fn grid_distance_squared(a: &ShortVec3, b: &ShortVec3) -> i32 { todo!() }

/// F3 [fixed]. Draws a layer's list from the first entry to the last: a
/// marker's prop through the framework's actor draw, another prop through
/// the leaf `props`. Nothing, and no change of the current layer, for an
/// absent or empty list.
#[doc(alias = "func_800EB51C")]
pub fn draw_layer<W: SceneState + SceneWorld + FrameworkWorld + PropsAccess>(world: &mut W, layer: DrawLayer, list: &mut DisplayList) { todo!() }

/// F4 [fixed]. Sorts the enabled props of a cube into the draw lists: a
/// prop that is no model first advances its sprite; a marker's prop whose
/// actor has a model goes into every layer of the marker's mask (layer 0
/// to 6, ascending), another prop into `SOLID` or `DEFAULT` by its solid
/// bit. The original's second parameter is overwritten before use and not ported.
#[doc(alias = "func_800EB5E0")]
pub fn collect_cube_props<W: SceneState + SceneWorld + ViewWorld + GridWorld + PropsAccess>(world: &mut W, cube: crate::spatial_grid::CubeRef) { todo!() }

// ---------------------------------------------------------------- culling

/// F9 [fixed, 4b]. Four times the cube's edge.
#[doc(alias = "func_800D2F20")]
pub fn far_distance<W: GridWorld>(world: &mut W) -> i32 { todo!() }

/// F10 [fixed]. Whether a cube is drawn: its centre within the view's
/// range (the view's scale times four cube diagonals), then the view's
/// test of the cube's box grown by 150 on each side. The original's first
/// parameter (the cube) is not used and not ported.
#[doc(alias = "func_800D2F44")]
pub fn cube_is_visible<W: ViewWorld>(world: &mut W, coordinates: &IntVec3, cube_size: i32, camera: &Vec3) -> bool { todo!() }

/// The range of grid-relative cube coordinates the culling walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CubeSpan { pub low: IntVec3, pub high: IntVec3 }

/// H4 [preferred]. The span around the camera's cube: the whole grid,
/// trimmed behind the camera along the view's dominant axis (not while a
/// reflection is drawn), then limited to the draw distance per axis.
fn visible_span<W: ViewWorld + ScreenEffectWorld + GridWorld>(world: &mut W, camera: &Vec3) -> CubeSpan { todo!() }

/// F11 [fixed]. Fills the draw lists from the cubes: clears the lists,
/// takes the span, collects the outside cube, then every cube of the span
/// that has props and is visible (x outermost, then y, then z).
#[doc(alias = "func_800D3104")]
pub fn collect_visible_cubes<W: SceneState + SceneWorld + ViewWorld + ScreenEffectWorld + GridWorld + PropsAccess>(world: &mut W) { todo!() }

// ---------------------------------------------------------------- prop draws

/// F12 [fixed]. Draws a model prop: the asset for this frame, the far
/// distance as the draw distance, distance fade on, render mode 1, no part
/// selectors, the asset's animated-texture slot, the draw.
#[doc(alias = "func_800BFAD0")]
pub fn draw_model_prop<W: ModelWorld + ModelRenderWorld + GridWorld>(world: &mut W, list: &mut DisplayList, position: &Vec3, rotation: &Vec3, scale: f32, model: u16) { todo!() }

/// T2 [fixed]. What a sprite prop is drawn with (the original's nine parameters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePropDraw {
    pub position: Vec3,
    pub scale: f32,
    /// The sprite's asset id.
    pub sprite: u16,
    /// Per channel, how many sixteenths the colour lies below white [raw: any `int`; the low byte of the result is used].
    pub darkening: [i32; 3],
    pub flip: bool,
    pub frame: u32,
}

/// F13 [fixed]. Draws a sprite prop: the asset, the far distance as the
/// draw distance, distance fade on, the colour, the combine mode by the
/// sprite's format flags, the billboard.
#[doc(alias = "func_800BFB58")]
pub fn draw_sprite_prop<W: ModelWorld + SpriteWorld + GridWorld>(world: &mut W, list: &mut DisplayList, sprite: &SpritePropDraw) { todo!() }

// ---------------------------------------------------------------- the sky

/// T3 [fixed]. One of the two sky layers (the original keeps each field as an array of two).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLayer {
    /// +0x00.
    pub points: Option<ModelPointsHandle>,
    /// +0x08.
    pub mesh_groups: Option<MeshGroupsRef>,
    /// +0x10.
    pub model: Option<AssetRef>,
    /// +0x18.
    pub textures: Option<TextureBlockRef>,
    /// +0x20.
    pub vertex_sets: [Option<VertexBufferRef>; 2],
    /// +0x120: degrees of yaw per unit of the sky's time.
    pub turn_rate: f32,
    /// +0x128.
    pub scale: f32,
    /// +0x138: which vertex set is drawn, 0 or 1 (a word).
    pub vertex_set: i32,
}

/// T4 [fixed]. The sky (`D_80128770`, 0x140 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub layers: [SkyLayer; 2],
    /// +0x30.
    pub part_selectors: PartSelectors,
    /// +0x130: the far clip distance of the sky's draw.
    pub far: f32,
    /// +0x134.
    pub time: f32,
}

impl Sky {
    /// F18 [fixed]. A layer's mesh groups. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BFFA0")]
    pub fn layer_mesh_groups(&self, layer: usize) -> Option<MeshGroupsRef> { todo!() }
}

/// F14 [fixed]. Draws the sky around the camera, if the first layer has a
/// model: the clip range widened to the sky's and restored at the end, the
/// perspective, then each layer with a model. The original's second
/// parameter is not used and not ported.
#[doc(alias = "func_800BFD6C")]
pub fn draw_sky<W: SceneState + ViewWorld + ModelRenderWorld + ManagerWorld>(world: &mut W, list: &mut DisplayList) { todo!() }

/// H5 [preferred; the block the map layer and the sky layer share]. With a
/// second vertex set and the world's update enabled: the mesh groups get
/// the shown set as their other list, the other set becomes the shown one
/// and their list. Returns the index shown from now on.
pub fn flip_vertex_sets<W: ModelRenderWorld + ManagerWorld>(world: &mut W, groups: Option<MeshGroupsRef>, sets: [Option<VertexBufferRef>; 2], shown: usize) -> usize { todo!() }

/// F15 [fixed]. Frees the sky (the leaf's step).
#[doc(alias = "func_800BFF28")]
pub fn free_sky<W: SceneWorld>(world: &mut W) { todo!() }

/// F16 [fixed]. Loads the sky of the current map (the leaf's step).
#[doc(alias = "func_800BFF4C")]
pub fn load_sky<W: SceneWorld>(world: &mut W) { todo!() }

/// F17 [fixed]. Adds the frame's time to the sky's time.
#[doc(alias = "func_800BFF70")]
pub fn advance_sky<W: SceneState + EngineWorldAdditions>(world: &mut W) { todo!() }

/// F19 [fixed; O6: returned]. Point `index` of a layer's point buffer;
/// `None` for a layer without one.
#[doc(alias = "func_800BFFB4")]
pub fn sky_point<W: SceneState + ModelRenderWorld>(world: &mut W, layer: usize, index: i32) -> Option<Vec3> { todo!() }

/// F20 [fixed]. Loads the layers' textures for a map (the leaf's step).
#[doc(alias = "func_800C0064")]
pub fn load_sky_textures<W: SceneWorld>(world: &mut W, map: MapId) { todo!() }

fn _bounds<W: ManagerState>() {}
```

Catalogue entries: new `DrawEntry` (alias `EntryEB`), `Sky` (origin
`D_80128770`, alias `D_80128770_unk`), `SkyLayer`, `SpritePropDraw`,
`CubeSpan`.

Every function of the mapping, once: F1 to F20 (20 items); merged into
`scene_map.md` F29 and F30: `func_800BFCD0`, `func_800BFD00`; dropped:
`func_800EB7A8`, `func_800BFFF4` (defragmentation, D-20).

## 6. The cut

- `world/scene.rs` holds F1 with H1 and H2 beside the module's state.
- `world/scene/draw_lists.rs`: T1, F2 to F8: the lists and what fills and
  draws them.
- `world/scene/culling.rs`: F9 to F11, H4.
- `world/scene/prop_draw.rs`: T2, F12, F13.
- `world/scene/sky_layers.rs`: T3, T4, F14 to F20, H5 (the leaf `sky` is
  4d's module `world::scene::sky`).

`func_800D3104` (68 lines) is cut into F11 and H4; no other function
comes near 80 lines.

### 6.1 The steps of `draw_world` (F1), fixed

H1: `prepare_map_sections` (direct, `scene_map.md` F4); `draw_sky`
(F14); `load_perspective`; `emit_fog`; `set_up_reflection`;
`draw_opaque_map` (direct); `fill_draw_lists` (`GridWorld`);
`draw_layer(SOLID)`; `draw_layer(SOLID_LATE)`.

H2: `draw_players`; `draw_layer(DEFAULT)`; `draw_emitters_second_pass`;
with a translucent pass (`MapModel::has_translucent_pass`)
`draw_translucent_map`; `draw_weather`; `draw_players_last`;
`draw_layer(AFTER_TRANSLUCENT_MAP)`; `draw_emitters_first_pass`;
`draw_reflection`; `draw_layer(AFTER_REFLECTION)`; with screen flashes
`draw_screen_flashes`; `draw_camera_effects(list, pane)`;
`draw_player_overlays`.

The two overlay layers are drawn by the frame's 2D pass
(`bt_render::gfx`), which calls `SceneWorld::draw_layer`.

## 7. Idioms

- **F2:** the original appends an empty entry, walks back from the old
  last entry while the new distance is not smaller, and moves the tail
  up by one. In the problem's terms: the new entry goes right after the
  last entry that is farther; `Vec::insert` at that place. The lists are
  sorted from the farthest to the nearest.
- **F3:** the bounds are read once, as the original reads begin and end;
  the loop keeps an index and reads the entry again each step (a draw
  hook takes the world).
- **F4:** the marker's mask has eight bits, the loop looks at seven
  (layer 0 to 6, ascending).
- **F11:** the span is in grid-relative cube coordinates; the cube's id
  is `x + y * strides[0] + z * strides[1]` (from `grid_layout`, state),
  its world coordinates the span's plus the grid's lowest. The loops run
  x outermost, then y, then z: that is the order the lists are filled in,
  and it decides the order of props at equal distances. The outside cube
  is collected first.
- **H4:** the dominant axis is found with two strict comparisons (y
  takes over only if larger than x, z only if larger than the larger of
  the two); for a forward component below 0 the high end of that axis is
  the camera's cube, otherwise the low end (one cube lower on the y
  axis, not below 0). The distance clamp compares the view's scale times
  4 (a float) with the integer distance and stores the truncated float
  difference: `truncate_to_i32`.
- **F10:** the first parameter of the original is unused; the range uses
  the code's own literal (Q-4b1-18).
- **F13:** nine parameters become `SpritePropDraw`; the colour is
  `0xFF - step * 0x10` per channel as an `int`, of which the callee takes
  the low byte.
- **F14:** the clip range is read before and written back after, also
  when the second layer has no model; the perspective is loaded once.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `func_800E9F20` | `draw_world` |
| `D_80132E80`, its vectors | the **draw lists**; one per **draw layer** (4b N20) |
| `func_800EB3D0`, `EB51C`, `EB5E0` | `add_to_draw_list`, `draw_layer`, `collect_cube_props` |
| `func_800D3104`, `D2F44`, `D2F20` | `collect_visible_cubes`, `cube_is_visible`, `far_distance` (4b) |
| the range `func_800D3104` walks | the **span** (`CubeSpan`) |
| `D_80128770`'s arrays | a **sky layer**: `points`, `mesh_groups`, `model`, `textures`, `vertex_sets`, `turn_rate`, `scale`, `vertex_set`; the sky's `far`, `time` |
| `func_800BFAD0`, `func_800BFB58` | `draw_model_prop`, `draw_sprite_prop`; the tint steps are the **darkening** |

## 9. For the specification and the adapter

- **C1:** every callee of another module a stub; `func_800A7180` (the
  frame's buffers) runs, and the adapter maps its result to the list.
  The scene's own functions that the pass calls directly
  (`func_800BE9B0`, `func_800BFD6C`, `func_800BE9E4`, `func_800BEA24`,
  `func_800BF3E4`, `func_800EB51C`) run for real (`allow`), with their
  up-calls as stubs, so the state holds what they read: keep it small
  (no layer model, no sky model, empty lists) in the main entry, and
  give one further entry each a layer model, a sky model and a list with
  a prop. Specials: the draw switch (the state word `D_80132DCC`) 0 and 1,
  the three inputs of `func_800BF3E4`, `D_80127EF4` 0 and non-zero.
- **C2:** lists of 0, 1 and 5 entries (the vector's first room is five:
  a sixth entry grows it, compared through the served heap); distances
  equal to an entry's; positions at the halfword's ends for the wrap.
- **C3:** props with the marker bit and without, mixed; the stubs log
  the prop as a reference.
- **C9:** fix the view's scale (the stub's value) and place the cube's
  centre on both sides of the range: a specification file of its own
  with the scale 1 and cube sizes 500 and 1000 (random scales do not
  reach the band).
- **C11:** a grid of 3 x 3 x 3 cubes in the state, one or two props; the
  camera's position from the stub's out vector; `view_scale` fixed per
  case; the stopping input (O9 does not apply: no exception rests on it)
  is a scale near 1e9.
- **C13:** `sprite_format_flags` with and without the tested bits.
- **C14:** the first model NULL; `func_800EA340` 0 and 1; `vertex_set`
  0 and 1 as a word.
- **Unit tests only:** the order of entries at equal distances (C2);
  `DrawLayer`'s constants against the draw pass's order.

## 10. Considered and rejected

- **The lists as `BinaryHeap` or sorted at draw time:** the insertion
  order at equal distances is behaviour (R-4.10).
- **`add_to_draw_list` taking the prop's position:** 4b fixes the
  signature; the position is read through `CubeProps`.
- **`DrawLayer` as an enum:** a marker's mask has a bit without a layer,
  and `current_layer` is -1 before the first draw (O2: 4b's newtype).
- **`current_draw_layer` as `Option<DrawLayer>`:** the halfword is handed
  out as it is; the content compares it with numbers.
- **A fixed capacity for a draw list:** the original's vector grows.
- **The sky's layers as two parallel arrays per field** (the original's
  layout): one struct per element; the adapter maps field by field.
- **`sky_point` with an out-parameter:** nothing can stop between the
  stores (O6).
- **The culling inside `world::spatial`:** the mapping gives it to the
  scene; it reads the grid through `GridWorld`'s state methods.

## 11. Open questions

Q-4b1-6 (the sky's layer index), Q-4b1-9 (the layers' constants,
`set_up_reflection`, `draw_reflection`), Q-4b1-17, Q-4b1-18 of
`manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 24 functions was read in full; each appears once
      (two of them in `scene_map.md`).
- [x] The contract table is complete (C10 is H4).
- [x] Thresholds: C9's range (a file of its own, §9); C2's equal
      distances; H4's strict comparisons.
- [x] Pointers into tables: the entries' props (O14).
- [x] Sets and flags: `DrawLayer` (O2), the sky's `vertex_set` (a word,
      flipped).
- [x] No `&mut` output but the display list.
- [x] No duplicate type (grepped `DrawEntry`, `DrawList`, `Sky`).
- [x] Long functions and parameter counts: H4; `SpritePropDraw`.
- [x] Repeated blocks: the vertex-set flip (H5, O7 checked above).
- [x] No value of initialised data; the font table is not this unit's.
- [x] The declarations compile.
- [ ] Not checked: whether `func_800A7180`'s result is one list per
      frame in every caller (the frame's draw passes its own); the
      callers of `func_800EB854` in wave 5; the numbers of
      `GeometryTable`'s variants against `func_800DF4B0`'s arguments
      (the porter takes them from `bt_render`).
