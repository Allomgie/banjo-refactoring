# Plan: `actors::framework::animation` (from `core2/1EDB4D0.c`, `1EDDA60.c`, `1EDD9C0.c`, `1EE73D0.c`, decomp `dd255b2`)

> **PROGRESS NOTE (group planner 4a-1; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P2-04, P2-05, P2-06, P2-07, P2-08,
>   P2-10, P2-11 (`thrown`, lifecycle bit 22), P4-01 (`taxi_flight`,
>   `screen_edges_mut`, `screen_edge_factor`, `sprite_animation`), P1-16
>   (the audio loop stays in `kit::audio`), P2-36 (nothing new); Q-g1-12
>   checked: unreachable, the port panics (`expression.md`). Round 2: the
>   `CubePropFlags` views for `kit::draw_2_5d` take group 2's names
>   (`frame`, `marker_mirrored`; P4-08). Open: none of the catalog's.
>   `cargo check` clean.
> - **State:** all five plans of group 1 are written; the declarations of
>   all five are in the scratch crate `workers/p4a/g1/src/` (`world.rs`,
>   `animation.rs`, `body.rs`, `model.rs`, `expression.rs`,
>   `presentation.rs`; `others.rs` holds stand-ins for the other groups)
>   and `cargo check` is clean (bodies `todo!()`; `with_controller` has its
>   body, as the borrow pattern).
> - **Read in full:** the briefs, the planner brief, the interface plan,
>   stage F's record; the committed framework (`flags.rs`, `components.rs`,
>   `kind.rs`, `props.rs`, `world.rs` whole; `array.rs`, `markers.rs`,
>   `messages.rs` by signature); the C of all 23 TUs of the group (every
>   function; the initialised data only as far as its structure, not its
>   values); the mapping entries of the 23 TUs.
> - **Checked against the assembly** (`oracle_build/us`): `func_80104248`,
>   `func_80101D4C`, `func_80101FDC`, `func_80102EC8`, `func_80102D78`,
>   `func_80102F74`, `func_80102CF4`, `func_80103AA0`, `func_80103C94`,
>   `func_80103CDC`, `func_80104580`, `func_80103AC0`, `func_80102CA4`,
>   `func_80103F38`. The other functions without a `return` are read from
>   the C's call shape (the callee's result or the register passed on);
>   each is marked \[D\] in its contract row for the porter to confirm.
> - **Not done:** the callers outside the group were counted by script
>   (`tools/callers.py`), their argument values read only where a row says
>   so; the lower crates' functions were read by signature and module
>   documentation, not by body.
> - **Tools (mine, `workers/p4a/g1/tools/`):** `map.py <TU…>` (mapping
>   entries in full), `alias.py <original…>` (where an original is ported),
>   `callees.py` (every callee of the group with its port state;
>   `callees.txt` is its output), `callers.py <TU…>`, `c.py <TU…>` (the C
>   without data), `dis.sh <maxlines> <symbol…>` (disassembly, slow).

## 1. Summary

The unit gives an actor its animation: a pool of controllers
(`bt_render::animation::AnimationController`) addressed by the id in the
actor (+0x8C), the playing of entries of the kind's animation table, thin
readers and setters of the actor's controller, two posing helpers, and
eleven shared animations that many actors of one kind draw from. It also
holds the framework's static blocks of `core2/1EDD9C0.c`.

Shape: `ActorAnimations<W>` (T5) is the pool, generic over the world and
reached through `AnimationWorld` (R-generic). Everything that only needs
the pool and the actor is a free function over the world and the actor's
index (wave 5 calls them hundreds of times: readers take `&W`, setters
`&mut W`). A controller call that needs the pose cache and the world as
its evaluator goes through one helper, `with_controller` (F10), which
takes the controller and the cache out of the world for the call. The
static blocks become fields of `Framework::body` and `Framework::kit`.

**Group-wide parts are in this plan:** the world traits and provisional
handles of group 1 (§5.1), the flag views group 1 adds (§4.2), the
lower-crate table (§5.2) and the open questions (§11). The other four
plans refer to them.

## 2. Contract (ids C…)

Columns: **Reads / writes** by original field; **Calls** are stubs or
up-calls in order (direct calls into `bt_core` and the controller are not
listed unless they can stop); **Stops** names every operation that can
stop the console and whether a store lies before it; **Raw / wraps**;
**Domain**; **Adapter / not observable**. "ctrl" is the actor's
controller; "no ctrl → X" is the result without one.

| Id | Original (callers) | Reads / writes | Calls | Stops | Raw / wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|
| C1 | `func_80104170` (manager) | w `D_80136E70` | – | none | none | – | pool header from the `Vec`'s length; `func_8008B4F4` is not called |
| C2 | `func_801041A0` (manager) | w `D_80136E70` | – | none | none | – | the controllers of live slots are dropped without giving their pose slots back, as the original |
| C3 | `func_801041C8` (manager) | – | – | – | – | – | dropped (D-20) |
| C4 | `func_80104200` (flysaucer 11, shared 2) | r pool | – | index beyond the pool: panic (the original reads behind the block) | the handle is an `s16`: one test `!= 0` (O4) | ids of the pool | – |
| C5 | `func_80104248` (107) \[D, asm\] | r actor +0x8C | – | as C4 | – | – | returns C4's result |
| C6 | `func_80104268` (3) | w pool, pose cache | pose allocation of `AnimationController::new` (its own stubs) | none | – | – | a free slot's element bytes are not compared (every word is rewritten by the next acquire) |
| C7 | `func_801042B8` (BE0, store, spline) \[D\] | w actor +0x8C | as C6 | none | – | – | the controller it returns is reached by C5 |
| C8 | `func_801042D8` (3) | w pool | `release_pose` of the controller's slots (`func_8008B5E8`) | none | – | id `None`: nothing | the caller clears its id |
| C9 | `func_80104328` (6) | w actor +0x8C | as C8 | none | – | – | – |
| C10 | `func_80102394` (6, TU) | r actor +0x78 bit 19, descriptor +0x08, `D_80135A80` | `send_message(actor, 0x99, 0)` when bit 19 | none | the reply pointer as it is: a reply that is no table is a panic \[A\] | – | the table is an object of the case; not observable: a stale reply of another kind |
| C11 | `func_80101BE0` (FDC) | w actor +0x70 bits 15..10 (before the table test); ctrl | C10, C7; `anctrl_reset` | index beyond the table: panic | the index's low six bits are stored; the entry is read with the whole index | index 0 to the table's length; specials 63, 64 (the stored bits wrap) | – |
| C12 | `func_80101F64` (FDC) | r ctrl, table | C10 | as C11 | – | – | the table is fetched before the controller |
| C13 | `func_80101FDC` (595) | as C11 | C12, C11 | as C11 | – | – | \[asm\] C12 gets both arguments |
| C14 | `func_80102424` (TU, 1EDC070, 1EDCA30, kinds) | w ctrl, actor +0x74 bit 27, rng | C10, C13; `chance(0.5)` for flag 0x800, `next_unit` for 0x400 | a controller without a table: panic (the original reads through NULL); index beyond the table | flags tested in the original's order: 1, 2, 4, 8, 0x10, 0x800, 0x40, 0x80, 0x400, then 0x20 | every flag alone and all together; rng draws in order | the smooth-transition store (flag 0x200) happens before C13 and only with a controller and a table |
| C15 | `func_80102128` (prisonbits 2) | – | `chance(chance)`, C14 | none | frame counter masked (`FrameCounter::masked`) | index -1 is `None` (O4) | the chance is drawn only when the frame test passes |
| C16 | `func_8010203C` (3) | r table | C10 | index beyond the table | – | – | no table → 0.0 |
| C17 | `func_801021BC` (6) | r table | C10 | as C16 | – | – | – |
| C18 | `func_801023E4` (0) | r table | C10 | as C16 | the flags as they are | – | no table → 0 |
| C19 | `func_80101CDC` (38) | w ctrl +0x0C | – | none | – | any float | no ctrl → nothing |
| C20 | `func_80101D4C` (3), `func_80101D7C` (3) \[D, asm\] | w ctrl +0x1A | – | none | – | `Once`, `Loop` | – |
| C21 | `func_80101DAC` (poolkids 1) | w ctrl looping bit | – | none | the original keeps the lowest bit of the `s32` | O5: `bool`; the one caller passes 0 | – |
| C22 | `func_80101EE4` (28) | w ctrl +0x00 and the animation timer | – | as `set_animation_timer` | – | – | two calls: the animation timer, then the timer |
| C23 | `func_80102078` (1), `func_801020A8` (0) | w ctrl +0x10 | – | none | – | – | the second passes 0.2 |
| C24 | `func_801020DC` (6) | w ctrl smooth bit | – | none | the original tests `== 1` | O5: `bool`; all callers pass 0 | – |
| C25 | `func_801026CC` (7) | w ctrl +0x0C | `cheat_active(8)` | none | – | speed around 100 (specials 99.99, 100, 100.01); duration around the minimum | – |
| C26 | `func_80101D0C` (1) \[D\] | r ctrl | – | none | – | – | no ctrl → 0.0 |
| C27 | `func_80101DDC` (318) | r ctrl | – | none | – | – | no ctrl → false |
| C28 | `func_80101E14` (414) | r ctrl | – | none | – | – | no ctrl → false |
| C29 | `func_80101E4C` (68) | r ctrl | – | none | the original returns the place plus one, 0 for none | the list ends at -1.0: the slice is the part before it | adapter: `None` → 0, `Some(i)` → i + 1; an empty list |
| C30 | `func_80101F24` (130) | r ctrl | – | none | – | – | no ctrl → 0.0 |
| C31 | `func_801022E4` (60) | r ctrl | – | none | – | – | no ctrl → 0 |
| C32 | `func_80102320` (23) | r ctrl | – | none | – | timer at `start` and `end` exactly (both inclusive) | no ctrl → false |
| C33 | `func_80102190` (7) | w actor +0x74 bit 27 | – | none | the parameter is only tested | – | – |
| C34 | `func_80102204` (2) | w draw settings | C5; `model_of`; pose of ctrl; `update_settings_matrices`; `vertices_for`; `model_section(AtOffset28)`; `model_section(Skeleton)`; `pose_vertices`; with territory bit 24 `other_vertices_for` and `pose_vertices` again; `set_bone_matrix_variant` (0), `set_bone_matrices(None)` | none | – | – | the original's call order of the two section calls: skinning first, skeleton second (argument evaluation), kept |
| C35 | `func_8010262C` (16) | r marker +0x10 | `bone_overrides`; `new_bone_overrides`; `reset_bone_overrides`; `set_bone_override_weight(1.0)` | none | – | capacity 0 or no matrices → `None`, no call | – |
| C36 | `func_8010410C`, `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C` | – | – | – | – | – | merged into fields (T11, T12) |
| C37 | `func_80104148` (6, TU) | – | – | index beyond eleven: panic | – | 0 to 10 | merged into `BodyState::shared_animations[i]` |
| C38 | `func_8010DAE0` (TU) | w ctrl, rng | – | none | flags as C14 without 0x20 and 0x200; ends with `start` | – | `anctrl_reset` first |
| C39 | `func_8010DC50` (8) | w slot +0, +2, +4 | C6, C38, `new_bone_matrices` | none | `users` is a `u8` and wraps at 256 (`wrapping_add`) | users 0, 1, 255 | – |
| C40 | `func_8010DCB4` (10) \[D\] | w slot +0, +2, +4, +8 | C8, `free_bone_matrices`, `release_vertex_instance` | none | nothing at 0 users | users 0, 1, 2 | \[D\] the slot number comes in the first register |
| C41 | `func_8010DD20` (7) | w slot +5, +8, +0xC, +0x10; the model's skinning word; actor +0x7C bit 12 (through the pre-draw) | `standard_pre_draw`; evaluate; `model_section(Skeleton)`; `build_bone_matrices_with_overrides`; mode 2: `matrix_cursor`, `copy_bone_matrices_to_pool`; `set_bone_matrices`; mode 1: `create_vertex_instance`, `instance_buffer`, `set_vertex_block`; mode 2: `set_skin_matrices` | none | – | modes 0 to 3; applied 0 and 1; with and without an instance | O8: the write into the model asset (§2.1) |
| C42 | `func_8010DEFC` (manager 2) | w slots +5 | – | none | – | – | – |
| C43 | `func_8010DF3C` (manager) | w controllers | the timing of `update` | none | – | – | – |
| C44 | `func_8010DF98` (manager) | w slots | `free_bone_matrices` | none | – | – | the controller ids are cleared without releasing the controllers (the pool is freed by the manager) |

### 2.1 Exceptions

- **C41, O8 (alias).** The shared animation writes the word `+0x28` of the
  **model asset** (the cache's block): the saved word when the slot was
  not applied yet in this frame, 0 when it was. The port writes it through
  `SharedAnimationTable::set_model_skinning_word` (an accessor of the
  world over the asset, not a logged call); the adapter maps it to the
  asset object's word. No stop point is involved.
- **C10 \[A\].** `ReplyRef` gets the variant `AnimationTable(AnimationTableRef)`
  (the record's Q-F3: the porting unit adds its variant). Any other
  variant after message 0x99 panics; the original would read the pointer
  as a table.
- **O6:** no `&mut` output in this unit. `func_80104268`'s out-handle
  becomes the returned id (C6); `func_801042D8`'s in-out handle becomes an
  `Option<AnimationId>` by value and the caller clears its field (the id
  lives in the actor or in a shared slot, inside the world).
- **O7:** `apply_entry_flags` (helper of C14 and C38) replaces the flag
  cascade that both functions repeat. The order of the tests and of the
  two random draws is the same in both; C14's extra steps (flag 0x200
  before, flag 0x20 after) and C38's `start` stay in the callers.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80136E70` (pool pointer) | game state | `ActorAnimations::pool` (T5); `None` is the NULL pointer |
| `D_80136D88` (11 × 0x14) | game state | `BodyState::shared_animations` (T8, T11) |
| `D_80136BE8` (0x10) | game state | `KitState::stun_sound` (T10; presentation.md ports its users) |
| `D_80136BF8` (0x118) | game state: a point buffer | `BodyState::shared_points: ModelPointsHandle` (the world registers the buffer; the adapter derives the handle from the block's address) |
| `D_80136BC0` (0x28) | game state: `kit::taxi` and 4c-6's taxi pack | `BodyState::taxi_flight: TaxiFlight` (4c-6's type, `abilities::taxi_pack`; P4-01, Q-4c6-22) |
| `D_80124400` (8 words, initialised), `D_80136D10` (0x78) | group 3's (`kit::custom_hits`, `kit::find`) | fields of `KitState` that group 3 declares; this unit only merges the accessor functions into them |
| `D_80124740` (shared table, 12 × 8) | initialised data | ROM content: `SharedAnimationEntry` (T7), loaded by `bt_game`, read through `SharedAnimationTable` |
| a kind's animation table | initialised data | ROM content: `&[AnimationEntry]` (T4), read through `AnimationWorld::animation_table` |
| `D_80135AB0`, `D_80135AB8` | `bt_render`'s (`func_801040D0`, ported) | – |
| freelist defragmentation | mechanism | nothing (D-20) |

## 4. Types (ids T…)

Declarations: `workers/p4a/g1/src/animation.rs` and `world.rs`, compiled.

- **T1 `AnimationTableRef(pub u16)`** (O14; declared beside `ActorInfo`,
  group 2's file). **T2 `AnimationIndex(pub u32)`**: an entry of a table;
  the "none" of the two callers that have one (-1) is `Option` (O4).
- **T3 `AnimationEntryFlags(pub u16)`**, a mask with named constants
  (O2: the cascade tests bits, values pass through): `LOOP` 0x1, `ONCE`
  0x2, `STOPPED` 0x4, `FORWARD` 0x8, `BACKWARD` 0x10, `FROZEN` 0x20,
  `FROM_START` 0x40, `FROM_END` 0x80, `NO_RESTART` 0x100,
  `NO_TRANSITION` 0x200, `RANDOM_START` 0x400, `RANDOM_DIRECTION` 0x800;
  `has(flag)`.
- **T4 `AnimationEntry { duration: f32, animation: u16, flags }`**
  (8 bytes; `animation == 0` is "no animation": the controller is
  released).
- **T5 `ActorAnimations<W: AnimationEvaluator> { pub pool:
  Option<FreeListPool<Option<AnimationController<W>>>> }`** (T14 of the
  interface plan). The element is an `Option` because `FreeListPool`
  needs `Default` and a controller has none; a free slot holds `None`.
  Initial room `0x20`. Catalogue: origin `D_80136E70`.
- **T6 `SharedVertexMode { None, OwnInstance, SharedMatrices, Unused }`**
  (two bits; O2: all four values exist in the type, value 3 runs neither
  branch). **T7 `SharedAnimationEntry { duration, animation: u16 (14
  bits), vertex_mode, flags: AnimationEntryFlags }`.**
- **T8 `SharedAnimationSlot`** (0x14 bytes): `matrices:
  Option<BoneMatricesId>` +0x00, `controller: Option<AnimationId>` +0x02,
  `users: u8` +0x04, `applied: bool` +0x05 (O1: 0 and 1 stored, only
  tested), `instance_buffer: u8` +0x06 (never written here; raw),
  `instance: Option<InstanceId>` +0x08, `saved_skinning: u32` +0x0C,
  `skin_matrices: Option<MatrixSlot>` +0x10. `SHARED_ANIMATION_COUNT = 11`
  (R-4.11: a fixed table; an index beyond it panics). **T9
  `SharedAnimation(pub u8)`.**
- **T10 `StunSound { position: Vec3, source: Option<SourceId>, placed:
  bool, users: i16 }`** (`D_80136BE8`).
- **T11 `BodyState`** (`Framework::body`): `shared_animations`,
  `shared_points`, `taxi_flight` (P4-01), `draw_offset: [f32; 2]`
  (model_draw.md), `property_defaults` (model_draw.md). **T12
  `KitState`** (`Framework::kit`): `stun_sound`; group 3 adds its three
  blocks. The floor pool's spare record is in `FloorRecords`
  (rotation_flags_floor.md).
- **T13 `SpeedDuration { base, per_unit, minimum }`**: the three floats
  `func_801026CC` gets as one vector by value.

### 4.1 Fields of `Actor` and `Marker` named by group 1 (L1)

| Offset | Field | Type | Unit |
|---|---|---|---|
| actor 0x18..0x33 | `local` | `[u8; 0x1C]` (the interface plan's name; group 1 is the first to read it: Q-g1-1) | presentation |
| 0x50, 0x54 | `target_pitch`, `target_yaw` | `f32` | rotation |
| 0x5F | `loop_sound` | `Option<bt_audio::sfx::SourceId>` (O4: every test is `!= 0`; `SourceId(0)` is the crate's "none") | presentation |
| 0x60 | `vertex_instance` | `Option<InstanceId>` | model |
| 0x62 | `model_radius` | `i16` | model |
| 0x68, 0x6A | `vertex_radius`, `vertex_draw_radius` | `u16` (the vertex list's two header radii, `bt_assets`' names) | model |
| 0x80 | `surface_attachment` | `Option<SurfaceAttachmentId>` | model |
| 0x88, 0x8A | `model_min_y`, `model_max_y` | `i16` | model |
| 0x98, 0x9B | `tint`, `alpha` | `Rgb8`, `u8` | presentation |
| marker 0x04 | `points` | `Option<ModelPointsHandle>` | model |
| marker 0x10 | `bone_matrices` | `Option<BoneMatricesId>` | model |

### 4.2 Flag views group 1 adds (R-bit) — fixed names

| Word | Bits | View / setter | Meaning (evidence) |
|---|---|---|---|
| lifecycle | 22 | `thrown()`, `set_thrown(bool)` (P) | P2-11 (Q-4dS2-13): the throw sets it on the held actor (`bs/throw.c:65`, in the assembly bit 6 of byte +0x65 of `bsthrow_entrypoint_1`); `ch/pickups.c` reads and clears it; `kit::item_exchange` reads it (§4.2 of the interface plan) |
| lifecycle | 16 | `shadow_on_floor()`, `set_shadow_on_floor(bool)` | the shadow kind sets it on itself when its floor is known and carries shadows; `update_shadow` reads it of the linked actor |
| territory | 24 | stage F's `alternates()` | also: the vertex instance has two buffers |
| | 23 | `current_buffer() -> u32` | which buffer is drawn (stage F flips it) |
| | 21 | `has_single_buffer()` | the vertex instance has one buffer (§11 Q-g1-5: not bit 23) |
| | 20 | `fades_with_distance()` | passed to the draw's distance fade |
| | 19 | `shadow_stays_put()` | the shadow takes the given position without a floor search (`shad.c`) |
| | 15..10 | group 2's `kind_state()`; this unit stores it with group 2's setter | it is the index of the playing animation entry (C11) |
| | 3 | `set_resources_acquired(bool)` | setter of stage F's view |
| | 2 | `grey_tint()` | `kit::fade`, the floor tint |
| | 0 | `sounds_are_positional()` | `kit::audio` |
| behaviour | 31 | `hits_set_up()`, `set_hits_set_up(bool)` | `model_of` |
| | 27 | `set_animates(bool)` | setter of stage F's view (C33) |
| | 26 | `shadow_keeps_size()` | the shadow is drawn at half scale instead of by height |
| | 23 | `starts_animated()` | the resources' set-up plays the entry of the kind's state |
| | 20 | `has_blob_shadow()` | `update_shadow` |
| | 18 | `kind_latch()`, `set_kind_latch()` | `func_80102F14`: meaning open (Q-g1-7) |
| | 5 | `set_marker_fixed(bool)` | setter of stage F's view; the floor tint also skips such actors |
| | 4 | `snaps_turn()`, `fade_is_timed()` | Q-4a-10: two views beside `alternative_update`, each documented with the other two |
| | 3..0 | `draw_mode() -> u32` | `DrawMode::of` (model_draw.md) |
| presentation | 19 | `animation_table_by_message()` | C10 |
| | 18 | `kind_latch()`, `set_kind_latch()` | `func_80102F44` (Q-g1-7) |
| | 17..16 | `fade_state() -> FadeState`, `set_fade_state` | O2: an enum, two bits, four values, each with a reaction |
| | 15..14 | `render_mode() -> u32`, `set_render_mode(u32)` | passed to the draw's render mode by the actor draw and the shadow |
| | 13..12, 11..9 | `blink_state() -> u32`, `blink_step() -> u32` and setters | the eye-blink draw mode |
| | 7..6 | `has_instance_variant()` | the instance is made with a variant (palette) |
| | 1 | `is_tinted()` | the floor tint updates; the sprite draw colours by the tint |
| activity | 12 | **renamed** `drawn_this_frame()`, `set_drawn_this_frame(bool)`, `clear_drawn_this_frame()` | stage F's `frame_flag` (Q-F8: the unit that sets it renames it): the pre-draw hooks set it |
| components | 31 | `is_mirrored()` | `drawn_rotation` |
| | 30 | `skips_frustum_test()` | the draw |
| | 19..18 | `expression_slot() -> Option<usize>`, `set_expression_slot` | stored plus one |
| | 16 | `has_draw_offset()` | the draw |
| | 15 | `instance_is_tinted()` | the resources' set-up |

`CubePropFlags` (group 2 declares, group 1 decides): `set_is_model(bool)`
(bit 1, `set_model`), `frame() -> u16` (bits 15..11) and
`marker_mirrored()` (bit 5), both for `kit::draw_2_5d` (the names group 2
decided, `g2/props.md`; P4-01, P4-08, 2026-11-18).

`KindFlag` constants of group 1 (in `impl KindFlag`): `SHARED_POINTS`
(0x2), `HAS_BONE_MATRICES` (0x20), `HAS_POINT_BUFFER` (0x40),
`HAS_MESH_FX` (0x1000), `HAS_SURFACE_ATTACHMENT` (0x4000),
`HAS_FLOOR_RECORD` (0x40000), `UNLIT_SHADOW` (second word, bit 25).
`ActorInfo`: +0x14 is the draw hook (group 3 names it), +0x1A is
`draw_distance: u16`.

`Message` constants group 1 adds (N33; grepped: only 0x93 and 0x95
exist): `ANIMATION_TABLE` 0x99, `RESOURCES_ACQUIRED` 0x29,
`RESOURCES_RELEASED` 0x2A, `PRE_DRAW` 0x1F, `POSE` 0x9C.

## 5. Functions (ids F…)

### 5.1 World traits and handles of group 1 — fixed

In `world.rs` of the scratch crate, compiled. "Added to X" means the
methods join the committed trait X.

- **Handles:** `BoneMatricesId` (component-id form), `SurfaceAttachmentId`
  (T3 of the interface plan), `VertexBufferRef(u32)` (the interface plan's
  name), `ModelSectionRef(u32)`, `BoneOverridesRef(u32)`,
  `SoundScriptRef(u16)` (= the interface plan's `SoundDesc`, O14),
  `ParticleScriptRef(u16)` (O14), `FloorHit { collision_flags: u32 }`,
  `RecolourSource`. The `…Ref(u32)` handles are provisional in the way of
  `AssetRef` (record Q-F13).
- **Added to `EngineWorld`** (F3): `frame_time()`, `frame_counter()`,
  `matrix_stack_mut()`, `pose_cache_mut()`, `animation_settings()`,
  `model_points(handle)`, `add_model_points`, `remove_model_points`;
  `screen_edges_mut() -> &mut ScreenEdgeDirections` and
  `screen_edge_factor() -> f32` (P4-01, Q-4dL7-4: L7's lifecycle stores
  `bt_render::camera::screen_edges`' five directions there).
- **Added to `ModelWorld`:** `asset_if_cached`, `asset_cached`,
  `hold_asset`, `texture_slot_of`, `asset_type`, `sprite_format_flags`,
  `model_section(model, Section)`, `model_vertices`,
  `model_has_hit_volumes` (provided, over `model_section`),
  `vertex_radii`, `max_horizontal_extent`, `vertex_bounds`,
  `vertex_centre_and_radius`, `hit_volumes`, `joint_position`,
  `palette_colours`; `sprite_animation(sprite) -> SpriteAnimation` (P4-01,
  Q-4dL7-45: the sprite header's animation word and frame count, L7's T1;
  the parser is `bt_assets::texture`'s).
- **`AnimationWorld: ActorWorld + AnimationEvaluator`** (F2): the three
  accessors of the interface plan and `animation_table(&self, table) ->
  &[AnimationEntry]`.
- **New service traits:** `ModelRenderWorld: PoseBuffers` (all of
  `bt_render::model` but `points`; with P2-04's
  `set_player_pre_draw_hook(hook: fn(&mut Self, PlayerSlot), player)`,
  P2-07's `mesh_group_vertex_count`, `run_leaf_kernel`, `visit_mesh`,
  `run_bounce_kernel` for `_glid_entrypoint_0` to `_2`; a model's bone
  overrides by `BoneOverridesRef` are `set_bone_override_weight` and
  `add_bone_override`, P2-36), `PoseAccess: PoseBuffers` (P2-05:
  `bone_pose_mut(pose) -> &mut BonePose`), `SpriteWorld`, `SoundWorld`,
  `ParticleWorld`, `GfxWorld`, `CheatWorld`, `DialogWorld`,
  `LightingWorld`. **Added to** `SpatialWorld` (`zone_volume_at`,
  `floor_below`, `last_hit_vertices`, `last_hit_colours`,
  `far_distance`), `CollisionWorld` (`cast_ray`, `floor_height_between`),
  `MeshFxWorld` (`acquire_mesh_fx`, `release_mesh_fx`), `PhysicsWorld`
  (`acquire_surface_attachment`, `release_surface_attachment`),
  `PlayerWorld` (`player_point`), `PathWorld` (`follow_path`, the
  original's `func_80105834`, used as the shadow kind's alternative
  update).
- **Bound bundles** (blanket-implemented traits, so that signatures stay
  short): `ResourceWorld`, `DrawWorld` (model_draw.md), `ShadowWorld`,
  `SpriteDrawWorld` (presentation.md).

### 5.2 How group 1 reaches the lower crates (R-lower) — fixed

| Lower module | Way |
|---|---|
| `bt_core::math` (vectors, scalars, angles, colours, trigonometry), `bt_core::collections` | direct |
| `bt_core::math::rng`, `matrix_stack`, `bt_core::time` | direct; the state through `EngineWorld` |
| `bt_render::animation` (controller, instance, pose cache) | direct through the pool and `with_controller`; its own traits `AnimationEvaluator`, `PosedModelDrawing<Skeleton = ModelSectionRef>`, `ControllerTiming` as bounds |
| `bt_render::model::points` | direct (`ModelPoints::get`); the buffers are the world's (`EngineWorld::model_points`) |
| the rest of `bt_render::model`; `bt_render::sprite`; `bt_render::particles`; `bt_render::gfx`; `bt_render::lighting`; `bt_audio::sfx`; `bt_assets`; `bt_rom::tables` | service traits (§5.1): the models, vertex lists and sound sources are not objects the framework holds |

`func_800AE080` and `func_800E0A28` (a handle's block address;
`none::replaced_by_std`) have no method: the up-calls take the id, and the
adapter passes the block the id stands for.

### 5.3 Function table

"Kind": P ported, M merged, D dropped, H helper (planned, no original).
All fixed unless marked (p) preferred. Signatures: `animation.rs` of the
scratch crate; `W` bounds are `AnimationWorld` plus what the row names.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80104170` | `ActorAnimations::init(&mut self)` | P | C1 |
| F2 | `func_801041A0` | `ActorAnimations::free(&mut self)` | P | C2 |
| F3 | `func_801041C8` | – | D (D-20) | C3 |
| F4 | `func_80104200` | `ActorAnimations::get(&self, id: Option<AnimationId>) -> Option<&AnimationController<W>>`, `get_mut` | P | C4 |
| F5 | `func_80104248` | `ActorAnimations::of_actor(&self, actor: &Actor) -> Option<&AnimationController<W>>`, `of_actor_mut` | P | C5 |
| F6 | `func_80104268` | `ActorAnimations::acquire(&mut self, cache: &mut PoseCache, settings: &AnimationSettings) -> AnimationId` | P | C6 |
| F7 | `func_801042B8` | `acquire_animation<W: AnimationWorld + EngineWorld>(world, actor: ActorIndex)` | P | C7 |
| F8 | `func_801042D8` | `release_controller<W: … + EngineWorld>(world, id: Option<AnimationId>)`; helper `ActorAnimations::take(&mut self, id) -> Option<AnimationController<W>>` | P | C8 |
| F9 | `func_80104328` | `release_animation<W: … + EngineWorld>(world, actor)` | P | C9 |
| F10 | – | `with_controller<W, R>(world, id: AnimationId, call: impl FnOnce(&mut AnimationController<W>, &mut PoseCache, &mut W) -> R) -> R` | H | – |
| F11 | – (the manager's inline call, `PendingFramework::update_animation`) | `update_animation<W: … + EngineWorld + ControllerTiming>(world, actor)` | H | – |
| F12 | `func_80102394` | `animation_table_of<W>(world: &mut W, actor) -> Option<AnimationTableRef>` | P | C10 |
| F13 | `func_80101BE0` | `load_animation<W: … + EngineWorld>(world, actor, index: AnimationIndex) -> bool` | P | C11 |
| F14 | `func_80101F64` | `animation_differs<W>(world: &mut W, actor, index) -> bool` | P | C12 |
| F15 | `func_80101FDC` | `start_animation<W: … + EngineWorld>(world, actor, index)` | P | C13 |
| F16 | `func_80102424` | `play_animation<W: … + EngineWorld>(world, actor, index)`; helper `apply_entry_flags<E>(controller: &mut AnimationController<E>, flags, rng: &mut Rng)` | P | C14 |
| F17 | `func_80102128` | `play_animation_randomly<W>(world, actor, frame_mask: i32, frame_value: i32, chance: f32, animation: Option<AnimationIndex>) -> bool` | P | C15 |
| F18 | `func_8010203C` | `entry_duration<W>(world: &mut W, actor, index) -> f32` | P | C16 |
| F19 | `func_801021BC` | `has_animation_entry<W>(world: &mut W, actor, index) -> bool` | P | C17 |
| F20 | `func_801023E4` | `entry_flags<W>(world: &mut W, actor, index) -> AnimationEntryFlags` | P | C18 |
| F21 | `func_80101CDC` | `set_duration<W>(world: &mut W, actor, duration: f32)` | P | C19 |
| F22 | `func_80101D4C`, `func_80101D7C` | `set_playback_type<W>(world: &mut W, actor, playback: PlaybackType)` | M (they differ in the constant: `Once`, `Loop`) | C20 |
| F23 | `func_80101DAC` | `set_looping<W>(world: &mut W, actor, looping: bool)` | P | C21 |
| F24 | `func_80101EE4` | `set_timer<W>(world: &mut W, actor, timer: f32)` | P | C22 |
| F25 | `func_80102078`, `func_801020A8` | `set_transition_duration<W>(world: &mut W, actor, seconds: f32)`, `set_default_transition_duration<W>(world: &mut W, actor)` (with `DEFAULT_TRANSITION_SECONDS` of `bt_render`) | P, P | C23 |
| F26 | `func_801020DC` | `set_smooth_transition<W>(world: &mut W, actor, smooth: bool)` | P | C24 |
| F27 | `func_801026CC` | `set_duration_by_speed<W: … + CheatWorld>(world, actor, duration: SpeedDuration, speed: f32)` | P | C25 |
| F28 | `func_80101D0C` | `duration<W>(world: &W, actor) -> f32` | P | C26 |
| F29 | `func_80101DDC` | `is_stopped<W>(world: &W, actor) -> bool` | P | C27 |
| F30 | `func_80101E14` | `has_passed<W>(world: &W, actor, time: f32) -> bool` | P | C28 |
| F31 | `func_80101E4C` | `first_passed<W>(world: &W, actor, times: &[f32]) -> Option<usize>` | P | C29 |
| F32 | `func_80101F24` | `timer<W>(world: &W, actor) -> f32` | P | C30 |
| F33 | `func_801022E4` | `animation_id<W>(world: &W, actor) -> i32` | P | C31 |
| F34 | `func_80102320` | `timer_within<W>(world: &W, actor, start: f32, end: f32) -> bool` | P | C32 |
| F35 | `func_80102190` | `Actor::freeze_animation(&mut self, freeze: bool)` (`set_animates(!freeze)`) | P | C33 |
| F36 | `func_80102204` | `pose_vertices_now<W: ResourceWorld>(world, actor)` | P | C34 |
| F37 | `func_8010262C` | `bone_overrides_of<W: ActorWorld + ModelRenderWorld>(world, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>` | P | C35 |
| F38 | `func_8010410C`, `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C` | fields `BodyState::taxi_flight`, `KitState::stun_sound`, group 3's two fields, `BodyState::shared_points`, each with the function as `doc(alias)` | M (interface plan §5.4: no function survives) | C36 |
| F39 | `func_80104148` | indexing `BodyState::shared_animations` (alias on the field) | M | C37 |
| F40 | `func_8010DAE0` | `configure_shared<E>(controller, entry: &SharedAnimationEntry, settings: &AnimationSettings, rng)` | P | C38 |
| F41 | `func_8010DC50` | `acquire_shared<W>(world, animation: SharedAnimation)` | P | C39 |
| F42 | `func_8010DCB4` | `release_shared<W>(world, animation: SharedAnimation)` | P | C40 |
| F43 | `func_8010DD20` | `apply_shared<W>(world, actor, animation: SharedAnimation, model: AssetRef)` | P | C41 |
| F44 | `func_8010DEFC` | `reset_shared_applied(framework: &mut Framework)` | P | C42 |
| F45 | `func_8010DF3C` | `update_shared<W: … + EngineWorld + ControllerTiming>(world)` | P | C43 |
| F46 | `func_8010DF98` | `free_shared<W: ActorWorld + ModelRenderWorld>(world)` | P | C44 |

50 originals: 41 ported, 8 merged into 3 items (F22: 2; F38: 5; F39: 1),
1 dropped. (The scratch file numbers the helpers and the 1EDB4D0 items in
its own order; the ids of this table are the plan's.)

`SharedAnimationTable` (a world trait of this unit): `shared_animation_entry`,
`model_skinning_word`, `set_model_skinning_word`.

Stage F's bridge: F1, F2, F9, F11 replace `init_animations`,
`free_animations`, `release_animation`, `update_animation`; F44 to F46
replace `reset_shared_animations`, `update_shared_animations`,
`free_shared_animations`.

## 6. The cut

- `animation/pool.rs`: T5, F1 to F11. A component: the pool and the
  actor's handle.
- `animation/playback.rs`: T1 to T4, T13, F12 to F35. The table-driven
  start (F12 to F20) and the actor's controller (F21 to F35).
- `animation/posing.rs`: F36, F37 (the two helpers that pose vertices or
  bones outside the draw).
- `animation/shared.rs`: T6 to T9, F39 to F46.
- `state.rs` (the framework's): T10 to T12 with the merged accessors
  (F38).
- No original function of the unit is over 80 lines. `func_8010DD20` (55
  lines) is cut once (preferred): `fn draw_shared_vertices<W>(world,
  animation, actor, model)` for the `switch` on the vertex mode.
- Repeated block: the flag cascade of `func_80102424` and
  `func_8010DAE0` → `apply_entry_flags` (O7 checked, §2.1).

## 7. Idioms

- **"The controller if the actor has one, else a default"** is the shape
  of F21 to F34: `world.animations().of_actor(world.actors().get(actor))`
  and `map_or`. Readers take `&W`: two shared borrows of one world.
- **F10 is the only place a controller leaves the pool.** F8, F11, F36,
  F43 and F45 use it for `free`, `update`, `evaluate`, `current_pose` and
  the animation instance's matrix building, which take the pose cache
  and the world at once. Nothing else may `take` a controller.
- **F16's two controller lookups are two lookups:** the first before
  `start_animation` (which may acquire or release the controller), the
  second after it.
- **F31:** an iterator over the slice, `position` of the first time that
  has passed; the original's count from one is the adapter's.
- **F45, F46:** slots 0 to 10 in ascending order, as the original.
- **F42:** the original reads the count, decrements, and acts when the
  stored byte is zero; with `users == 0` nothing happens (no underflow).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| anctrl, AnimCtrl | animation controller (N30); the actor's is "the controller" |
| entry of the kind's table | animation entry; its number is the animation index |
| `func_80102424` / `func_80101FDC` / `func_80101BE0` | play / start / load an animation (play applies the entry's flags, start starts the controller when the animation differs, load sets index and duration) |
| shared anim slot | shared animation (N30), its record is a slot; `users`, `applied` |
| playback flags 0x1 to 0x800 | T3's constants |
| `func_80102190` | freeze the animation (the update does not run it) |
| the block at +0x28 of a model | the model's skinning word (the section the skinning reads) |

## 9. For the specification and the adapter

- **State:** `D_80136E70` (the pool: header and controllers of 0x3C
  bytes; the controller's animation object as `bt_render`'s adapter maps
  it), the actor (+0x70, +0x74, +0x78, +0x8C), the descriptor (+0x08) with
  its table as an object, `D_80135A80`, `D_80136D88`, the rng's words, the
  frame counter.
- **Values:** entry flags: each constant alone, `LOOP | NO_RESTART`,
  all; playback type 3 before C11 (it becomes 2); `users` 0, 1, 255;
  vertex mode 0 to 3; the six index bits 63 and 64.
- **Stopping inputs (O9):** none in this unit keeps a C-shaped form.
  Panics to cover by unit tests: index beyond the table (C11), a
  controller without a table (C14), a reply that is no table (C10).
- **Thresholds:** C25: speed 100 (below: the base; at and above: the
  slope), the duration against the minimum; C32: both ends inclusive;
  C15: the masked frame equal to the value.
- **Stubs:** the hooks of `send_message` (0x99), the pose buffers of the
  controller (`allocate_pose`, `release_pose`, …: `bt_render`'s own),
  `cheat_active` (`random_bool`, O13), the model services of §5.1 for
  C34, C35, C41.
- **Adapter derives:** the pool's free chain from the `FreeListPool`; the
  reply pointer from `ReplyRef::AnimationTable`; C29's result; the block
  address of a `BoneMatricesId` and of `shared_points`.
- **Unit tests only:** C2 (controllers dropped), the `None` paths of F21
  to F34, F10 putting the controller and the cache back.

## 10. Considered and rejected

- **`Option<AnimationController>` inline in the actor:** rejected by the
  interface plan (§10); the shared animations use the same pool.
- **`ActorAnimations::release(&mut self, …, env: &mut W)`:** does not
  borrow-check (the pool is inside the world that is the evaluator). F8
  is a free function over the world.
- **Methods on `Actor` for F21 to F34:** the controller is not in the
  actor; a method would need the pool as a parameter at every call of
  wave 5.
- **`bool` for the entry flags, an enum for the playback flags 1/2/4:**
  the table can set several; the cascade applies them in order (O2).
- **A `Vec<Vec3>`-free `SpeedDuration` as `Vec3`:** the three numbers are
  not a vector; a struct with names (preferred).
- **Returning the controller from `acquire`:** the borrow would keep the
  pool; the id is returned (O6).

- **`BodyState::unknown_taxi_block: [u8; 0x28]`** (the placeholder): 4c-6's
  `TaxiFlight` (P4-01, Q-4c6-22).

## 11. Open questions (ids Q-g1-…) — the group's list

Questions against the interface plan are marked **\[IP\]**. The plans
assume the recommendation.

- **Q-g1-1 \[IP §4.6, Q-4a-3\]. Group 1 interprets bytes the kinds own**
  in three places: the shadow kind's local block (frame stamp, floor
  flags, height), the fade's timed mode (local words 0 and 1 as duration
  and elapsed time), and the expression block (a local-data block, C3's
  `Vec<u8>`). Blocks: presentation F8 to F20, F44; all of expression.
  Options: (a) typed views over the bytes (`ShadowLocal`,
  `Actor::local_f32`, `ExpressionBlock`), which store at once and need
  nothing from the adapter; (b) decide Q-4a-3 now and give the three a
  typed state. Recommended: (a) for 4a; the views are the codec option
  (a) of Q-4a-3 and convert to (b) without changing a signature of the
  kit. Assumed: (a).
- **Q-g1-2 \[IP §5.1 R-lower\]. The lower crates group 1 reaches** (§5.2):
  `bt_render::model` except `points` through one service trait
  (`ModelRenderWorld`, 36 methods), `bt_render::sprite` through
  `SpriteWorld`, `bt_render::lighting` through `LightingWorld`; the
  point buffers through `EngineWorld` accessors. Stage F's
  `ModelWorld::model_bounds` stands for two callees (`func_800B2840`,
  `func_800B237C`); this group needs them apart (`model_vertices`,
  `vertex_centre_and_radius`), since `func_80103328` calls the first
  once and four readers after it. Options: (a) as planned, and stage F's
  method is re-expressed by the two when the model unit lands; (b) owned
  `bt_render` objects in the marker and the actor (the marker loses
  `Eq`, the oracle rebuilds models). Recommended: (a).
- **Q-g1-3 \[IP §5.4, §4.3\]. The surface attachments are not the
  framework's.** The mapping gives `func_800D8870` to `func_800D8F40`
  (the pool, `func_800D89C8`, `func_800D8B80`) to
  `bt_game::subsystems::physics`; only `func_800D8840` and
  `func_800D8854` of `core2/1EB2130.c` are group 1's. The plan follows
  the mapping: group 1 declares `SurfaceAttachmentId` and two
  `PhysicsWorld` up-calls; the two nine-argument functions are not
  planned here, and group 3's carry code reaches them through
  `PhysicsWorld` until 4b ports them. Recommended: accept.
- **Q-g1-4 \[IP §5.4\]. Rows the C contradicts** (planned as the C says,
  the row's name kept where it can stand):
  1. `func_801040A8` does not release anything: it returns the marker's
     bone matrices (its three callers use the result). Planned:
     `bone_matrices_of(framework, actor) -> Option<BoneMatricesId>`.
  2. `func_80101870` draws (draw distance, then the model with the
     standard pre-draw hook); it needs the display list. Planned with the
     row's name and a `list` parameter; recommended name: `draw_standard`.
  3. `subaddiefade_entrypoint_11`: the colour is three integers
     (`IntRgb`), and with territory bit 2 the tint is the grey of that
     colour, not a fixed colour. `subaddiefade_entrypoint_9` returns the
     tint as `IntRgb` (O6).
  4. `func_80103140` sets the prop's bit 1 (`is_model`), not a byte, and
     clears only the marker's cached radius (C4's `set_cached_radius(0)`
     exists): no new `Marker` method; group 2 adds
     `CubePropFlags::set_is_model` (Q-4a-13 gets simpler).
  5. `func_801042B8`, `func_80104328`, `func_80102844`: the bounds need
     `EngineWorld` (pose cache, settings) beside the row's.
  6. `subaddievolume_entrypoint_0` returns -1 for an actor not drawn in
     this frame; its NULL-actor path has no counterpart (`ActorIndex`).
- **Q-g1-5 \[IP §4.2\]. Corrections to the bit table:** territory bit 21
  (not 23) is the one-buffer instance, 23 the buffer in use; bits 15..10
  are also the playing animation entry; activity bit 12 is "drawn in this
  frame" (set by the pre-draw hooks and the sprite hook): renamed, Q-F8;
  lifecycle bit 16 is the shadow's "on a floor"; presentation bit 1 is
  "tinted" for the floor tint and the sprite draw alike. Also:
  `func_800D3948` is not called by a function of group 1 (the footsteps
  are `bt_audio`'s), so no `SessionWorld` method comes from here;
  `func_80105834` is the shadow descriptor's alternative update (named
  `PathWorld::follow_path`); descriptor +0x14 is the draw hook.
  Recommended: accept.
- **Q-g1-6. The loop sound's range test without a sensed player.**
  `subaddieaudioloop_entrypoint_5` and `_6` measure from a stack vector
  that `func_8010D640` fills only when the player is sensed and no
  cutscene runs; otherwise the original reads the stack as it is.
  Options: (a) without a position the range test is skipped (the sound
  stays as asked); (b) it counts as out of range. The specification's
  stub always fills the vector either way (a narrowed domain, O5).
  Recommended: (a), with a row in DEVIATIONS; a cutscene is the sure
  case and wants its sounds.
- **Q-g1-7. Names the code does not give:** the two latch bits
  (behaviour 18, presentation 18: `kind_latch`), territory bit 19
  (`shadow_stays_put`), behaviour bit 26 (`shadow_keeps_size`), the kind
  flag `UNLIT_SHADOW`, the table `D_8011B960` (`PropertyDefaults`),
  `EyeBlink::mode`, the block `D_80136BC0`. Recommended: the planned
  names, renamed by wave 5 when a kind shows the meaning.
- **Q-g1-8. Narrowed domains (O5):** `set_looping` and
  `set_smooth_transition` take `bool` (every caller passes the constant
  0); `first_passed` returns `Option<usize>`; `play_animation_randomly`
  and `turn_towards_and_animate` take `Option<AnimationIndex>` for -1.
  Recommended: accept.
- **Q-g1-9 \[IP §5.2, Q-4a-4\]. The shadow kind's descriptor data.**
  `shadow::info()` can set the hooks; the descriptor's data (ids, flags,
  radius) is ROM content. Options: (a) `info()` returns the hooks with
  default data and `bt_game`'s registration fills the data from the ROM;
  (b) `info(data: &KindData)`, with group 2's type for a descriptor's
  data. Recommended: (b) if group 2 has such a type, else (a). Assumed:
  (a).
- **Q-g1-10 \[IP §5.4, group 2\]. The deferred hook's form.**
  `shadow::spawn_deferred` is written against `fn(&mut W, &[u32])`; it
  decodes its five words (a marker, a float's bits, three floats' bits)
  and calls the typed `shadow::spawn`. If group 2's `DeferredHook<W>`
  differs, only the decoder changes.
- **Q-g1-11. `ActorRef` of `bt_audio::sfx::footsteps`** stays a
  `usize` newtype of the lower crate; the concrete world converts it to
  `ActorIndex` when it implements `FootstepEnvironment` with this group's
  functions (`has_passed`, `floor_collision_flags`, the actor's position
  and `sounds_are_positional`). Recommended: no change to `bt_audio`.
- **Q-g1-12. The morph's row for an expression without a row.**
  `func_808002BC_suexpressmorph` reads the row before the table when no
  key matches. Options: (a) no match leaves the targets alone (the
  mapping's note), with a row in DEVIATIONS; (b) panic. Recommended: (a)
  after a check of the ROM tables that every expression a speaker can
  get has a row.
  **Checked (2026-11-18, §E's condition): unreachable; the port panics.**
  The only writer of the expression is `func_800D527C`, called once
  (`gc/zoombox.c:832`) with the zoombox's voice blip, chosen below the
  box's count of voice points with a volume (`gc/zoombox.c:788` to
  `:793`, the points loaded at `:1516` to `:1535`); a jingle portrait
  sets none (`:777` to `:781`). The speaker is the box's portrait
  (`:831`, `:1551`) and must equal the morph block's id
  (`su/expressmorph.c:173`, set at `:275`), so the preset is the
  portrait's; the key is the blip plus two (`core2/1EAEB40.c:33`, `:46`;
  `su/expressmorph.c:174`). A script over the overlay data of the pinned
  build (`workers/apply/A/qg112_check.py`) finds, for all 17 presets, a
  row for every key their portrait's blips give. So the row before the
  table is never read in play: the port panics (an access beside the
  table) with the message in `expression.md` §2.1 and a DEVIATIONS
  row ("unreachable: every portrait's voice keys have a morph row,
  checked over the 17 presets").

- **Q-g1-13. Who decodes the expression's three ROM tables:** in
  `expression.md` §11 (recommended: a decoder in the expression module,
  called by `bt_game`'s loader).

## 12. Checks

- [x] The C of every function was read in full; every function of the
      mapping appears once in §5.3 (50).
- [x] The contract table is complete; stop points and wraps are filled.
- [x] Thresholds have their specials (§9).
- [x] Pointers into tables cite O14 (T1, the sound and particle scripts)
      or their alias (C41, O8).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] No `&mut` output (§2.1).
- [x] No duplicate type: grepped the crates for `AnimationController`,
      `PlaybackType`, `Direction`, `PoseCache`, `AnimationSettings`,
      `FreeListPool`, `InstanceId`, `MatrixSlot`, `ModelPointsHandle`,
      `SourceId`, `BoneMatricesHandle` (used where they fit;
      `BoneMatricesId` is new because the marker holds the `s16` handle,
      not the block's address).
- [x] One representation per concept (the animation index; the bone
      matrices' id).
- [x] No function over 80 lines; no signature over seven parameters.
- [x] The repeated block has its helper (O7).
- [x] Names: no placeholder left (`taxi_flight` since P4-01).
- [x] Initialised data is ROM content with its table type; no values.
- [x] No body, no formula, no quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Open questions with options and a recommendation.
- [x] The declarations compile in `workers/p4a/g1` (`cargo check`).
- [ ] Not checked: the bodies of the lower crates' functions; the
      \[D\] rows not listed in the progress note; whether a kind answers
      message 0x99 with anything but a table.
