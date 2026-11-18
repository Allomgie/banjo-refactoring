# Plan: `actors::framework` model and draw (from `core2/1EDCA30.c`, `1EDAEA0.c`, `1EB2130.c`, decomp `dd255b2`)

Group-wide parts (world traits, handles, flag views, the lower-crate
table, the open questions Q-g1-…) are in `animation.md` (§4.1, §4.2,
§5.1, §5.2, §11). Declarations: `workers/p4a/g1/src/model.rs`, compiled.

## 1. Summary

The unit owns what an actor needs to be seen: its **model and resources**
(the model and animation ids in the marker, the model's metrics cached in
the actor, and the resources an actor acquires by its kind's flags: a
vertex instance, a point buffer, bone matrices, a mesh effect, a surface
attachment, an animation, a floor record), the accessors of the vertex
buffer the actor is drawn or posed from, and the **draw**: the standard
pre-draw hook that hands the actor's state to the model renderer, the two
draw entries, the draw modes (eye blink). Of `core2/1EB2130.c` only the
two readers of a ROM table are the framework's (Q-g1-3).

Shape: free functions over the world and the actor's index or its
marker. The renderer, the asset cache and the models are reached by
up-calls (`ModelRenderWorld`, `ModelWorld`), so the unit holds handles
only. Two bound bundles keep the signatures short: `ResourceWorld` (what
acquiring resources can reach) and `DrawWorld` (what the draw can reach).

## 2. Contract (ids C…)

"measure" is C3 (it runs first in many functions and makes up to six
up-calls once per model).

| Id | Original (callers) | Reads / writes | Calls (in order) | Stops | Raw / wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|
| C1 | `func_80103140` (88) | marker +0x0C, +0x14, +0x16, +0x18 bits 15..5; prop +0x0A bit 1; actor +0x62, +0x68, +0x6A, +0x74 bit 31, +0x8C, +0x8E | C6, floor release, animation release (when the actor has one), `asset_type(model)`, C3 (when the type is 0), C7; then, if the actor had resources, has none now and the type is 0: C11 and `end_asset_use` | none | the old model id is returned as a `u16` | both ids equal: nothing at all; only the animation id differs; type 0 and not 0 | Q-4a-13: the prop through `PendingFramework::cube_prop_mut`; the has-actor bit of +0x18 stays |
| C2 | `func_801032B0` (26) | actor +0x8C around C1 | C1; animation release if C1 left a controller | none | – | – | the saved id is put back although its controller may be a new one's slot: as the original (the id is saved, zeroed, restored) |
| C3 | `func_80103328` (TU 9) | w actor +0x62, +0x68, +0x6A, +0x88, +0x8A; marker +0x18 bits 15..5, +0x1E | only when +0x68 is 0 and the marker has a model: `cached_asset`, `end_asset_use`, `model_vertices`, `max_horizontal_extent`, `vertex_bounds`, `vertex_centre_and_radius` | the centre's float-to-short (three stores), then the radius's float-to-int into the 11 bits; the stores of +0x62 to +0x8A lie before them | the radius keeps its low 11 bits; the extent its low 16 | a model whose first radius is 0 is measured at every call | §2.1 |
| C4 | `func_8010347C` (17) | – | actor of the marker; C3; `set_model_override(model, +0x68, +0x6A)` | as C3 | the two radii as floats | – | returns 0: the callers pass it as the draw's model, which is `None` |
| C5 | `func_80103508` (5) | actor +0x60, +0x70 bit 3, +0x80, +0x8C, +0x8E, +0x90; marker +0x04, +0x10 | only without `resources_acquired`: the kind's getter; C10 (cached) or else C11's load; C3; `cached_asset(animation)` when the marker has one; the instance (tint first when tinted); recolour of the other buffer (two buffers) and of the drawn buffer, then `free_asset(animation)`; point buffer (flag `HAS_POINT_BUFFER`), mesh effect (`HAS_MESH_FX`), bone matrices (`HAS_BONE_MATRICES`), surface attachment (`HAS_SURFACE_ATTACHMENT`), `play_animation(kind state)` (bit 23 and no controller), floor record (`HAS_FLOOR_RECORD`); set the bit; `send_message(RESOURCES_ACQUIRED, model)` | as C3 | each resource is acquired only if its field is empty | every kind flag alone; one and two buffers; with and without variant; tinted | the message's argument is the model (an object reference); the recursion C5 → C11 → C5: §2.1 |
| C6 | `func_8010381C` (TU, manager) | the fields of C5 | only with `resources_acquired`: `release_vertex_instance`, `remove_model_points`, `release_mesh_fx`, `free_bone_matrices`, `release_surface_attachment`, animation release (bit 23 and a controller), floor release; clear the bit; `send_message(RESOURCES_RELEASED, 0)` | none | – | each field empty and not | – |
| C7 | `func_80103930` (2) | – | – | none | – | – | empty |
| C8 | `func_80103938` | – | – | – | – | – | merged: `release_floor` (rotation_flags_floor F12) |
| C9 | `func_80103964` (3), `func_80103AE4` (draw25d 2) | r marker +0x14 | `cached_asset` | none | ids 0 and 0xFFFF are "no model": two values, one meaning (O4: `Marker::has_model`-style predicate, stated once) | 0, 0xFFFF, other | – |
| C10 | `func_801039A4` (4), `func_80103AA0` (8) \[D, asm\] | r marker +0x14 | `asset_if_cached` | none | as C9 | – | – |
| C11 | `func_801039E4` (45) | actor +0x74 bit 31; marker +0x0C; prop bit 1 | C9; `hold_asset(true)`; C5; first time and no custom hits: when the prop is a model and the model has hit volumes, `use_custom_hits(custom_hits_table())`; set bit 31; `hold_asset(false)` | as C5 | – | no model: `None` and no call | – |
| C12 | `func_80103AC0` (manager) \[D, asm\] | r marker +0x14 | `asset_cached` | none | – | – | the callee's result |
| C13 | `func_80103B24` (3) | r actor +0x60, +0x70 bits 24, 23, 21 | `instance_buffer` or `model_vertices` | none | – | no model: `None`; two buffers and an instance: buffer (bit 23 xor other); one buffer and an instance: buffer 0; else the model's | – |
| C14 | `func_80103BF0` (3) | as C13 | C9 when no model is given; as C13 | none | – | differs from C13: it loads the model, and it does not test the instance for 0 | – |
| C15 | `func_80103BBC` (0), `func_80103C94` (5) \[D, asm\], `func_80103CB8` (7), `func_80103CDC` (10) \[D, asm\], `func_80103D00` (2) \[D\], `func_80103D24` (1) \[D\] | – | C10 and C13; C14 (other false, no model); C14 (given model); C13; C13 (other true); C14 (other true) | none | – | – | – |
| C16 | `func_80103D48`, `func_80103D70` | r marker +0x14 | `hold_asset(id, true / false)` | none | – | – | – |
| C17 | `func_80103D98` (4) | r marker +0x10, +0x14 | `bone_matrix_count`; C10; `end_asset_use`; `model_section(AtOffset14)` | none | – | no matrices or count 0: `None` before any other call | – |
| C18 | `func_80103DFC` (50) | r actor +0x04, +0x38, +0x88, +0x8A; marker +0x14 | C3 unless the id is 0xFFFF (only that value is tested here, not 0) | as C3 | – | id 0xFFFF; id 0 (C3 runs and finds no model) | by value (O6: no stop after C3) |
| C19 | `func_80103EAC` (56), `func_80103EF4` (49), `func_80103FB8` (1), `func_80103F38` (16) \[asm\] | r +0x38, +0x62 / +0x88, +0x8A / +0x6A / +0x68 | C3 | as C3 | +0x62 is read as an unsigned 16-bit number in C19a although it is stored signed (`as u16`) | – | C19d: with an output, the marker's centre times the scale plus the position |
| C20 | `func_80104004` (6) | – | C11; `end_asset_use`; `model_vertices`; `vertex_bounds` | none | – | no model: `None` | by value: the two corners scaled |
| C21 | `func_801040A8` (14) | r marker +0x10 | – | none | – | – | `func_800AE080` is not a call (animation.md §5.2) |
| C22 | `func_801015B0`, `func_801015BC` | – | – | – | – | – | merged into group 3's field of `KitState` (the route block `D_80135A90`; the second clears its halfword at +4) |
| C23 | `func_801015C8` (the defragmentation pass) | – | – | – | – | – | dropped (D-20): empty, called only by `core2/1E80A70.c`'s pass over the pools |
| C24 | `func_801015D0` (100; the pre-draw hook) | w actor +0x7C bit 12; draw settings | C11; `hold_asset(true)`; controller: evaluate unless drawn already, `set_bone_matrix_variant(current pose)`; expression: `apply_look_at`; with bone matrices: `model_section(Skeleton)`, `send_message(POSE, model)`, then with a controller and a skeleton `build_bone_matrices_with_overrides` (unless drawn already) and `set_bone_matrices`, without a controller and with a skeleton `resize_bone_matrices`; expression: `apply_morph`; `set_env_alpha(alpha)`; `set_render_mode`; `set_point_buffer(point_buffer_of)`; with one or two buffers `set_vertex_block(vertices_for)`; `light_actor`; C28; `texture_slot_of` and, if not 0, `set_anim_texture_slot`; `hold_asset(false)`; set bit 12 | none | – | with and without controller, matrices, expression, skeleton; drawn already | the order of this row is the contract |
| C25 | `func_801017D0` (16) | – | C11; `send_message(PRE_DRAW, model)` | none | – | – | – |
| C26 | `func_80101808` (14) | `D_801243E0` | `set_pre_draw_hook(hook, actor)` (a player's draw uses P2-04's `set_player_pre_draw_hook(hook, player)`, 4c-5); C27; C4; `draw_model(position, drawn rotation, scale, offset, None)` | none | – | hooks of kinds | the hook is a callback of the specification (I19) |
| C27 | `func_801018D8` (5), `func_80101918` (2) | w `D_801243E0[1]` | – | none (a scale of 0 gives infinity) | – | bit 16 of +0x94 clear: no offset, nothing written | the static pair is state |
| C28 | `func_80101934` | r +0x74 bits 3..0 | C30 or C31 | modes 3 to 15: panic (the original calls through an empty or missing entry) | – | 0, 1, 2 | – |
| C29 | `func_80101970` | r +0x70 bit 20, +0x94 bit 30, descriptor +0x1A, marker +0x12 bit 0 | `set_distance_fade`; the kind's getter; `set_draw_distance(descriptor's)` or, for a marker inside the grid, `section_flag(0x200)` then 29999 or `far_distance()`; `set_frustum_test(false)` with bit 30 | none | – | descriptor distance 0 and not; marker outside the grid (no distance set) | – |
| C30 | `func_80101A50` | w +0x78 bits 13..9; rng | `next_unit` (only in state 0 and when not drawn yet); `set_part_selector(1, step + 1)`, `(2, step + 1)` | none | the step is three bits: it counts 0 to 3 and back | random below 0.03 | the state changes only for an actor not drawn in this frame |
| C31 | `func_80101BA0` | – | `set_part_selector(1, 4)`, `(2, 4)` | none | – | – | – |
| C32 | `func_80101870` (480), `func_801018A4` (97) | – | C29; C26 with C24 or C25 as the hook | none | – | – | the second parameter is unused in both |
| C33 | `func_800D8840` (4), `func_800D8854` (0) | r `D_8011B960` | – | an index beyond the table: panic | bit 0 of the flag byte | – | – |

### 2.1 Exceptions

- **C3 keeps the original's order of stores (O6/O7).** The metrics are
  stored one by one between up-calls and conversions: the two radii, the
  extent, the bounds' two heights, then the centre (three conversions to
  `i16`, each stored), then the radius. A stop at the centre leaves the
  actor's five fields stored. Stopping input (O9): a model centre of
  1e10 from the `vertex_centre_and_radius` stub.
- **C5/C11 (recursion).** `acquire_resources` calls `model_of` when the
  model is not cached, and `model_of` calls `acquire_resources`. The
  inner call runs the whole acquisition (the bit is still clear) and
  sets the bit; the outer call then goes on with every field filled, so
  each "only if empty" test fails, but the steps without such a test run
  **again**: the metrics' test, the animation asset's load, the
  recolourings, the asset's free, the bit and the message. The port keeps the recursion as it is; the two
  messages are behaviour (the stub log shows them).
- **C19d (`sphere_centre`)** keeps its optional output (`Option<&mut
  Vec3>`), fixed by the interface plan's row; no stop lies between its
  stores.
- **O8:** C1 writes the prop's bit through the marker (group 2's type)
  and the marker's cached radius (C4's field): both named, both through
  the owner's setter.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| actor +0x60, +0x62, +0x68, +0x6A, +0x80, +0x88, +0x8A | game state | fields of `Actor` (animation.md §4.1) |
| marker +0x04, +0x10 | game state | `Marker::points`, `Marker::bone_matrices` |
| `D_801243E0` (two floats; the second is written per draw) | game state (initialised: the first is the ROM's value) | `BodyState::draw_offset: [f32; 2]`; the initial pair is ROM content the world loads |
| `D_801243E8` (six hooks: none, blink, eyes shut, three empty) | table of function pointers | `DrawMode` and a `match` (R-4.3); the set is closed (the table is the framework's own) |
| `D_80135A90`, `D_80135A94` | group 3's (`kit::route`) | a field of `KitState` group 3 declares |
| `D_8011B960` (11 × 8 bytes) | initialised data | ROM content: `PropertyDefaults`, loaded by `bt_game`, held in `BodyState::property_defaults` |
| `_subaddiecustomhits_entrypoint_1` used as an address | a table of group 3 | `custom_hits_table()` (interface plan) |

## 4. Types (ids T…)

- **T1 `ResourceWorld`**, **T2 `DrawWorld`**: bound bundles, traits with
  a blanket implementation (fixed): `ResourceWorld = AnimationWorld +
  EngineWorld + ModelWorld + ModelRenderWorld + MeshFxWorld +
  PhysicsWorld + PendingFramework` (the last for the prop bridge and
  until groups 2 and 3 are ported); `DrawWorld = ResourceWorld +
  PosedModelDrawing<Skeleton = ModelSectionRef> + SpatialWorld +
  SceneWorld + DialogWorld`.
- **T3 `DrawMode { Plain, Blinking, EyesShut, Invalid(u32) }`** with
  `DrawMode::of(bits: u32)` (O2: the field is four raw bits that group 3
  sets through `func_8010A85C`; the enum is derived at the point of use;
  `Invalid` panics in `run_draw_mode` with the reason).
- **T4** `Marker::points: Option<ModelPointsHandle>` (+0x04, replaces
  `unknown_04`), `Marker::bone_matrices: Option<BoneMatricesId>` (+0x10,
  replaces `unknown_10`); one test for "none" each (O4). The adapter's
  marker model changes with them (L1).
- **T5 `PropertyDefault { flags: u8, value: f32 }`**, **T6
  `PropertyDefaults(pub Vec<PropertyDefault>)`** (`D_8011B960`; what the
  index means is open, Q-g1-7).
- The blink's state and step are views of the presentation word
  (animation.md §4.2): states 0 waiting, 1 closing, 2 opening as
  constants `BLINK_WAITING`, `BLINK_CLOSING`, `BLINK_OPENING` of
  `PresentationFlags` (O2: two raw bits; value 3 has no branch and does
  nothing).

## 5. Functions (ids F…)

All fixed unless (p).

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80103140` | `set_model<W: ResourceWorld>(world, actor: ActorIndex, model: u16, animation: u16) -> u16` | P | C1 |
| F2 | `func_801032B0` | `set_model_keeping_animation<W: ResourceWorld>(world, actor, model: u16, animation: u16) -> u16` | P | C2 |
| F3 | `func_80103328` | `measure_model<W: ActorWorld + ModelWorld>(world, actor)` | P | C3 |
| F4 | `func_8010347C` | `prepare_model_override<W: ActorWorld + ModelWorld + ModelRenderWorld>(world, marker: MarkerId)` | P | C4 |
| F5 | `func_80103508` | `acquire_resources<W: ResourceWorld>(world, actor)`; helpers `acquire_vertex_instance(world, actor, model, animation)`, `acquire_components(world, actor)` | P | C5 |
| F6 | `func_8010381C` | `release_resources<W: ResourceWorld>(world, actor)` | P | C6 |
| F7 | `func_80103930` | `resources_changed(_actor: ActorIndex)` | P | C7 |
| F8 | `func_80103938` | – (`release_floor`) | M | C8 |
| F9 | `func_80103964`, `func_80103AE4` | `model_asset_of<W: ActorWorld + ModelWorld>(world, marker) -> Option<AssetRef>` | M (identical bodies) | C9 |
| F10 | `func_801039A4`, `func_80103AA0` | `cached_model_of<W: ActorWorld + ModelWorld>(world, marker) -> Option<AssetRef>` | M (the second only calls the first) | C10 |
| F11 | `func_801039E4` | `model_of<W: ResourceWorld>(world, marker) -> Option<AssetRef>` | P | C11 |
| F12 | `func_80103AC0` | `model_cached<W: ActorWorld + ModelWorld>(world, actor) -> bool` | P | C12 |
| F13 | `func_80103B24` | `instance_or_model_vertices<W>(world, actor, other_buffer: bool, model: Option<AssetRef>) -> Option<VertexBufferRef>` (private) | P | C13 |
| F14 | `func_80103BF0` | `loaded_vertices<W>(world, actor, other_buffer: bool, model: Option<AssetRef>) -> Option<VertexBufferRef>` (private) | P | C14 |
| F15 | `func_80103BBC` | `cached_vertices_of<W>(world, actor) -> Option<VertexBufferRef>` | P | C15 |
| F16 | `func_80103C94` | `vertices_of<W>(world, actor) -> Option<VertexBufferRef>` | P | C15 |
| F17 | `func_80103CB8` | `vertices_with<W>(world, actor, model: Option<AssetRef>) -> Option<VertexBufferRef>` | P | C15 |
| F18 | `func_80103CDC` | `vertices_for<W>(world, actor, model: Option<AssetRef>) -> Option<VertexBufferRef>` | P | C15 |
| F19 | `func_80103D00` | `other_vertices_for<W>(world, actor, model: Option<AssetRef>) -> Option<VertexBufferRef>` | P | C15 |
| F20 | `func_80103D24` | `other_vertices_of<W>(world, actor) -> Option<VertexBufferRef>` | P | C15 |
| F21 | `func_80103D48`, `func_80103D70` | `set_model_hold<W: ActorWorld + ModelWorld>(world, actor, hold: bool)` | M (they differ in the constant) | C16 |
| F22 | `func_80103D98` | `hit_volumes_of<W>(world, marker) -> Option<ModelSectionRef>` | P | C17 |
| F23 | `func_80103DFC` | `model_centre<W: ActorWorld + ModelWorld>(world, actor) -> Vec3` | P | C18 |
| F24 | `func_80103EAC` | `scaled_model_radius<W>(world, actor) -> f32` | P | C19 |
| F25 | `func_80103EF4` | `scaled_model_height<W>(world, actor) -> f32` | P | C19 |
| F26 | `func_80103F38` | `sphere_centre<W>(world, actor, centre: Option<&mut Vec3>) -> f32` | P | C19 |
| F27 | `func_80103FB8` | `scaled_draw_radius<W>(world, actor) -> f32` | P | C19 |
| F28 | `func_80104004` | `scaled_model_bounds<W: ResourceWorld>(world, actor) -> Option<(Vec3, Vec3)>` | P | C20 |
| F29 | `func_801040A8` | `bone_matrices_of(framework: &Framework, actor) -> Option<BoneMatricesId>` (Q-g1-4) | P | C21 |
| F30, F31 | `func_801015B0`, `func_801015BC` | group 3's field of `KitState`, with the two as `doc(alias)` on the field and on its clearing method | M | C22 |
| F32 | `func_801015C8` | – | D (D-20) | C23 |
| F33 | `func_801015D0` | `standard_pre_draw<W: DrawWorld>(world, actor)`; helpers `pose_for_draw(world, actor, model)`, `apply_draw_settings(world, actor, model)` | P | C24 |
| F34 | `func_801017D0` | `pre_draw_by_message<W: ResourceWorld>(world, actor)` | P | C25 |
| F35 | `func_80101808` | `draw_with_hook<W: DrawWorld>(world, actor, list: &mut DisplayList, hook: ActorHook<W>)` | P | C26 |
| F36 | `func_80101870` | `set_standard_draw<W: DrawWorld>(world, actor, list: &mut DisplayList)` (the interface plan's name; Q-g1-4: it draws) | P | C32 |
| F37 | `func_801018A4` | `draw_with_message_setup<W: DrawWorld>(world, actor, list: &mut DisplayList)` | P | C32 |
| F38 | `func_801018D8` | `draw_offset_of(framework: &mut Framework, actor) -> Option<[f32; 2]>` | P | C27 |
| F39 | `func_80101918` | `draw_offset(framework: &mut Framework, scale: f32) -> [f32; 2]` | P | C27 |
| F40 | `func_80101934` | `run_draw_mode<W: ActorWorld + EngineWorld + ModelRenderWorld>(world, actor)` | P | C28 |
| F41 | `func_80101970` | `set_draw_distance_of<W: DrawWorld>(world, actor)` | P | C29 |
| F42 | `func_80101A50` | `blink_eyes<W: ActorWorld + EngineWorld + ModelRenderWorld>(world, actor)` | P | C30 |
| F43 | `func_80101BA0` | `shut_eyes<W: ModelRenderWorld>(world)` | P | C31 |
| F44 | `func_800D8840` | `PropertyDefaults::value(&self, index: i32) -> f32` | P | C33 |
| F45 | `func_800D8854` | `PropertyDefaults::flag(&self, index: i32) -> bool` | P | C33 |

48 originals: 41 ported, 6 merged (F8; the second of F9, F10 and F21;
F30, F31), 1 dropped.

Stage F's bridge: F6 replaces `release_resources`, F12 `model_cached`,
F11 `actor_model`. F36 and F37 are what a kind's draw hook calls.

## 6. The cut

- `model.rs`: F1, F2, F9 to F12, F21 (the ids, the asset, the hold).
- `resources.rs`: F5 to F7 with their helpers (the lifecycle by kind
  flags).
- `metrics.rs`: F3, F4, F22 to F29 (what is measured once per model and
  the scaled sizes).
- `vertices.rs`: F13 to F20.
- `draw.rs`: T1 to T3, F33 to F43.
- `state.rs`: T5, T6, F44, F45 with `BodyState`.
- **Long functions.** `func_80103508` (57 lines) is under the limit but
  has three parts; cut (fixed): the entry point (the test, the model, the
  metrics, the animation asset), `acquire_vertex_instance` (the instance
  and the two recolourings; ends with the animation asset's free),
  `acquire_components` (the six components by flag, in the original's
  order), then the bit and the message in the entry point.
  `func_801015D0` (49 lines): `pose_for_draw` (from the controller to
  the second expression call), `apply_draw_settings` (from the alpha to
  the texture slot); the entry point holds the model, the two holds and
  the bit.
- **Repeated blocks:** "no model for ids 0 and 0xFFFF" (C9, C10, twice
  more in duplicates) is one predicate, C4's `Marker::has_model` (it
  exists; the porter checks that it tests both values, else adds the
  test there). `func_80103EAC` to `func_80103FB8` share "measure, then
  scale a metric": no helper (one line each).

## 7. Idioms

- **C5's order is the contract;** each component is "if the field is
  empty and the kind has the flag". The flags come from one descriptor
  copy taken before the first up-call.
- **C5 → C11 → C5** is real recursion (§2.1); do not guard it.
- **C1's early return** compares both ids; everything after it runs even
  when only the animation id changes.
- **C13 and C14 are two functions** (they differ in the load and in the
  instance test); `vertices_for` and `vertices_with` take the same
  arguments and differ by exactly that.
- **C24: "drawn already"** is `activity.drawn_this_frame()`: the
  evaluation and the matrix building run once per frame, the settings
  every time.
- **C26's draw gets no model** (`None`): the override of C4 names it.
- **C30** is a three-state machine: waiting (a draw of the rng each
  frame), closing (the step counts up to 3), opening (down to 0).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| model instance (+0x60) | vertex instance; one buffer or two; a variant (palette) |
| marker +0x04 | the point buffer (the points the model's draw stores) |
| marker +0x10 | the bone matrices |
| +0x62 / +0x68 / +0x6A | model radius (the largest horizontal extent) / vertex radius / vertex draw radius (`bt_assets`' names of the list's two header radii) |
| `func_80103328` | measure the model |
| `func_80103D48` / `D70` | hold / release the hold on the model (the cache keeps a held asset) |
| `func_801015D0` | the standard pre-draw (a hook the model draw calls) |
| `D_801243E0` | the draw offset |
| draw-mode table | draw mode: plain, blinking, eyes shut |
| `D_8011B960` | property defaults (Q-g1-7) |

## 9. For the specification and the adapter

- **State:** the actor and its marker with the prop (I17 objects), the
  descriptor (flags, +0x1A), `D_801243E0`, the animation pool and the
  floor pool for C5 and C6, the rng for C30.
- **Values:** the kind's flags as random words plus each of the five
  resource flags as specials; territory bits 24, 23, 21 in all eight
  combinations; presentation bits 7..6 with 0 and not 0; model ids 0,
  0xFFFF and a real one; draw modes 0, 1, 2 (3 to 15 by a unit test:
  panic); blink state 0 to 3 and step 0 to 7.
- **Stopping input:** C3 (§2.1).
- **Thresholds:** C30 (random 0.03: the rng's seed special that gives a
  value just below), C29 (descriptor distance 0), C18 (id 0xFFFF).
- **Stubs:** every method of `ModelWorld` and `ModelRenderWorld` this
  unit calls (animation.md §5.1), `acquire_mesh_fx`, `release_mesh_fx`,
  `acquire_surface_attachment`, `release_surface_attachment`,
  `section_flag`'s callee, `far_distance`; the kind's getter and the
  message hooks as callbacks; the pre-draw hook of C26 as a callback.
  O13: `asset_cached`, `asset_type` (the value as it is, `u32`),
  `texture_slot_of` (`u8`).
- **Adapter derives:** handles from ids (`BoneMatricesId`, the point
  buffer); the prop's bit; C4's returned 0.
- **Unit tests only:** the recursion's second message (it is in the stub
  log too, if the cache stub answers "not cached" then "cached"); the
  panic of C28; C2's restore.
- **Runner:** nothing new is needed.

## 10. Considered and rejected

- **Resources as `Option<Component>` values in the actor** (the
  mapping's note): the handles are compared and the pools keep their
  slot order (decision A5).
- **Declared component requirements per kind instead of flag tests:**
  the kind flags are the original's declaration; C5 reads them.
- **A guard against C5's recursion:** it changes the number of messages.
- **One `vertices(world, actor, VertexChoice)`:** six entry points with
  callers each; they stay, over the two private functions.
- **Returning the model from `prepare_model_override`:** the original
  returns the constant 0.
- **`DrawMode` as the stored type:** group 3's setter stores four raw
  bits (O2).
- **A new `Marker::clear_model_fields`** (Q-4a-13): not needed, the C
  clears only the cached radius.

## 11. Open questions

The group's list is in `animation.md` §11. This unit's: Q-g1-2 (the
service trait), Q-g1-3 (the surface attachments), Q-g1-4 items 1, 2, 4,
Q-g1-5 (the bits), Q-g1-7 (`PropertyDefaults`).

## 12. Checks

- [x] Every function read in full; 48 in §5.
- [x] Contract complete; stops and wraps filled.
- [x] Thresholds with specials.
- [x] Pointers: the model is `AssetRef` (stage F's), the vertices
      `VertexBufferRef`, sections `ModelSectionRef` (provisional
      handles, as record Q-F13); the custom-hit table is O14 (group 3's).
- [x] O2 (`DrawMode`, blink state), O4 (ids, the two "no model" values),
      O1 (`hold`, `other_buffer`).
- [x] `&mut` output: F26 only (the interface plan's row); the stop-point
      exception has its input.
- [x] No duplicate type: grepped for `InstanceId`, `ModelPointsHandle`,
      `BoneMatricesHandle`, `ModelAddress`, `AssetRef`, `Section`,
      `DrawHook` (the settings' `DrawHook` is a number of `bt_render`;
      the framework passes a function, `ActorHook<W>`).
- [x] Long functions cut; no signature over seven parameters.
- [x] No placeholder names; no data values; no bodies; no quoted C.
- [x] Compiled in `workers/p4a/g1` (`model.rs`).
- [ ] Not checked: whether `Marker::has_model` (C4) tests both "no
      model" values; the callers of `func_80101808` with their own hooks
      (14, wave 5); the lower crates' bodies.
