# Interface plan: wave 4a, `bt_game::actors::framework` (decomp `dd255b2`)

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** §16 (it overrides §4 and §5 where they
>   differ): P1-14 (`HitMatch`), P1-16, P1-17, P2-04 to P2-13, P2-36,
>   P2-117, P3-19, P4-01, P4-05, P4-08; the rows of §4.1, §4.2, §4.5 and
>   §5.4 they touch. Round 2: P4-08's marker bit (Q-4c6-20),
>   APPLY_DECISIONS #9 (`bt_game::session` is stage F's tail), #16 and
>   #21. Open: P2-115 (c) and the +0x50 write, which wait for the 4a plan
>   check (#21, #16).
> - **State (2026-11-15, second pass by the coordinator):** the plan is
>   brought up to stage F as committed (port `af49620`: C1 to C4 done, §2)
>   and the three `[thin]` parts of the first pass are closed: §4.2 (the bit
>   readers, surveyed by script over the type views of all 4a TUs), §5.4 (a
>   signature for every shared function, from its C), §5.1 (a method for
>   every up-call that two groups or a group and stage F share). New
>   questions Q-4a-10 to Q-4a-14. The snapshots `workers/p4a/port` and
>   `workers/p4a/runner` are refreshed to the mains (`af49620`, `f74b1fe`).
>   The scratch crate does not compile against the refreshed snapshot (it
>   declares its own `Actor` with the flag types of the old snapshot); the
>   committed code is now the reference for everything stage F fixed, and
>   the scratch crate's declarations are the reference only for the rest.
> - **Read in the second pass:** the committed framework (`array.rs`,
>   `flags.rs`, `components.rs`, `kind.rs`, `markers.rs`, `props.rs`,
>   `world.rs`); the C of the 81 shared functions not of stage F (their
>   full bodies, except `func_80108F08`, `func_80107C2C`,
>   `subaddievolume_entrypoint_0`, `func_800D89C8` and `func_800D8B80`,
>   whose heads and parameters were read: their owners plan them); the
>   type views of all 4a TUs over the flag words (`scratch/bits.py`); the
>   cross-group callees (`scratch/calls.py up`) and the port state of each
>   lower-crate callee (all ported).
> - **History, first pass (2026-11-14, Fable):** complete as a first version,
>   three parts thinner than the brief asked. The declarations of §4 and
>   §5 compiled in the scratch crate then.
> - **Read in full:** `porter/briefs/interface_4a.md`, `porter/planner_brief.md`,
>   `wave4/STAGE_F_RECORD.md`, `wave4/PLANNER_GROUPS_4A.md`; the snapshot's
>   `actors/framework/{array,kind,markers,world}.rs` (of `messages.rs` the
>   signatures); the mapping entries of the 4a parts (summary, rust_notes,
>   open_questions, cut at 600 characters each; the last eight overlay
>   entries, `routeDll` to `zone` and the three `su/express*`, not at all);
>   `mapping/types.toml` for `Actor`, `ActorInfo`, `Marker` (by script).
> - **Read of the C:** `include/common.h`; `core2/1EDC7B0.c` whole; of
>   `core2/1EE1510.c` the type views and the constructor `func_80107C2C`;
>   of `core2/1EDCA30.c` the two resource functions; the type views of
>   `1ED8C80`, `1EE06E0`, `1EC4CC0` (first half), `1EC2FD0`, `1EDDC40`,
>   `1EE5DF0`; and about 75 of the 89 shared functions (§5.4), most of them
>   only their first lines. **Not read:** every other function of the 58
>   parts; all overlay TUs except the few entry points of §5.4.
> - **Thin parts of the first pass (all three closed in the second pass;
>   the `[thin]` marks are gone):** §4.2 the bit tables (the readers were
>   not searched), §5.4 the shared functions (signatures only for some),
>   §5.1 the up-call methods (only those with evidence). What stays for
>   the group planners: the methods of up-calls only one group makes
>   (R-up), the bits only one group reads (R-bit), and the details each
>   §5.4 row leaves to its owner.
> - **Next:** the author's answers to Q-4a-10 to Q-4a-14; then the three
>   group planners (wave4/PLANNER_GROUPS_4A.md), each with this plan as
>   fixed input.
> - **Scripts left in the scratch directory** (reusable): `list.py`
>   (mapping entries of 4a), `ty.py <Type…>` (a type of `types.toml`),
>   `calls.py mods|shared|up|mod <prefix>` (who calls what across the
>   groups; `up`: callees outside 4a that two callers share),
>   `fn.py <maxlines> <path>:<function>…` (one function of the C; overlay
>   entry points without the leading underscore), `pt.sh <path> <lines>`
>   (the type views of a TU), `bits.py` (named bit fields over the actor's
>   flag words in all 4a type views), `status.py` (mapping status of the
>   callee TUs).

## 1. Summary

Wave 4a ports the actor framework outside stage F: 58 TU parts, 606
functions, planned by three groups (the actor's body, the population,
interaction). This plan fixes what more than one group touches, so that
three planners working in parallel produce one module:

- **One state struct.** Everything the framework owns that does not depend
  on the world's type is a public field of `Framework` (T13). A function
  borrows several parts at once by destructuring it; the combined
  accessors of stage F (`actors_and_markers`) are not needed any more.
- **`ActorWorld` gets `&self` accessors** (the author's question): yes.
  `framework()` / `framework_mut()` are the two required accessors; the
  per-part accessors (`actors()`, `actors_mut()`, ...) are provided
  methods. Up-calls stay `&mut self`.
- **Up-calls are split by the module they call** into service traits
  (`SpatialWorld`, `CollisionWorld`, `PlayerWorld`, ...), so that a unit's
  adapter implements only what the unit calls. A function names its
  bounds: `fn f<W: ActorWorld + CollisionWorld>(world: &mut W, ...)`.
- **One pattern** to reach the world, the actor, its kind and its
  components: copy the descriptor, read the actor into locals, make the
  up-call, write back through `framework_mut()` (§5.3, compiled).
- **The actor's 0x9C bytes** are divided between the groups in one table
  (§4.1): 29 fields are named here; 6 ranges stay placeholders, four of
  them assigned to a group and two to the first unit that touches them.
- **The vocabulary** (§8): one word each for kind, descriptor, marker,
  prop, placement, territory, delete, remove, acquire, release, id.

The shape in one paragraph: `Framework` holds the actor array, the marker
pool and the pools of records; an actor holds typed ids into those pools
and seven flag words as newtypes; a kind is the `'static` descriptor of
stage F, extended by the data fields the units read; framework and kit
functions are free functions over `&mut W`, methods on `Actor` and the
flag newtypes where the original's function is a field access, and methods
on a pool where it only touches the pool.

## 2. Stage F as committed (port `af49620`) — fixed

Stage F ported its four TUs (C1 array, C2 messages, C3 manager, C4
markers) against this plan's `ActorWorld` (Q-4a-1). What it fixed is
fixed for the groups; where it differs from the first pass of this plan,
the committed form wins and the sections below say so.

- **`ActorWorld`** as §5.1 (required `framework()`, `framework_mut()`,
  `kind_info`; provided noun/`_mut` pairs for `actors`, `markers`,
  `replies`). `Framework` has, beside the plan's fields, `pending_deletes`,
  `release_cursor: ActorCursor` and `honey_drops` (C3). Groups add their
  pools as fields (T13).
- **Flags:** the seven newtypes live in `flags.rs` (not `array.rs`); C3 and
  C4 named the bits of §4.2 marked F. **Component ids** live in
  `components.rs` (`AnimationId`, `FloorRecordId`, `MeshFxId`,
  `PathFollowerId`, `RespawnId`, ...): §4.3's form, `NonZeroU16` with
  `from_raw` / `to_raw`.
- **`Actor`** names, beyond the plan's F rows: `rotation` (+0x44, C3),
  `scale` (+0x38, C4c), `local_data: [Option<Vec<u8>>; 3]` (+0x82, C3:
  owned buffers, decision A5; Q-4a-9 is settled by it). Still placeholders:
  `unknown_14` (0x14..0x37, now around `scale`: the local block and the
  plan's `unknown_14`/`unknown_34`), `unknown_3c`, `unknown_50`
  (0x50..0x63: `target_pitch`, `target_yaw`, `unknown_58`, `health`,
  `unknown_5f`, `vertex_instance`, `model_radius` of §4.1), `unknown_68`,
  `unknown_80`, `unknown_88`, `unknown_92`, `unknown_98`. §4.1's owners
  stand for them.
- **`Marker`** (C4, complete for `core2/1EC4CC0.c`): `prop:
  Option<CubePropRef>` (+0x00), `handlers: Option<HandlersRef>` (+0x08),
  `custom_hits: u32` (+0x0C), `stamp: MarkerStamp` (+0x12), `model`,
  `animation` (+0x14, +0x16), `flags` (+0x18: bit 0 has-actor, bits 15..5
  the cached radius), `actor_slot` (+0x1A), `cube` (+0x1C), `centre:
  ShortVec3` (+0x1E), `packed: MarkerPacked` (+0x24..+0x2B: the kind, the
  rotation, bit 10 of +0x28 triggers, bit 9 of +0x28 `collidable`,
  provisional). Placeholders left: `unknown_04` (group 1, §4.1),
  `unknown_10` (group 1: the skeleton handle `func_801040A8` passes on),
  `unknown_2c` (first toucher).
- **Provisional handles** (record Q-F13, Q-F16): `CubePropRef(u16)` and
  `CubeProp` (`props.rs`, C4b, Q-F12: group 2 takes them over), `CubeRef`
  (4b), `HandlersRef` and `HandlersTable` (registry indices; group 3
  registers the getters and fills the tables), `AssetRef` (an asset of the
  cache, until `bt_assets` gives the cache handles).
- **Service traits** as committed (§5.1): `EngineWorld`
  (`actor_lighting`, `actor_lighting_mut`, `rng_mut`), `SceneWorld`,
  `CutsceneWorld`, `CameraWorld`, `MeshFxWorld`, `PathWorld`,
  `SpatialWorld`, `TriggerWorld`, `ModelWorld`.
- **`PendingFramework`** (record Q-F6): stage F's bridge to the 4a
  functions it calls before they are ported. Each method stands for one 4a
  function; the unit that ports the function removes the method, makes
  stage F's call sites call the port, and moves the function in stage F's
  specifications from `stubs` to `allow` (with its own callees as stubs).
  The table says which unit removes which method:

| Method | Original | Group (unit) |
|---|---|---|
| `init_animations`, `free_animations`, `update_animation`, `release_animation` | `func_80104170`, `func_801041A0`, `func_80104248` (+ `bt_render`'s update), `func_80104328` | 1 (animation) |
| `free_shared_animations`, `reset_shared_animations`, `update_shared_animations` | `func_8010DF98`, `func_8010DEFC`, `func_8010DF3C` | 1 (animation) |
| `init_floors`, `free_floors`, `update_floor_tint`, `release_floor` | `func_80104350`, `func_80104378`, `func_80104780`, `func_80104504` | 1 (rotation, flags, floor) |
| `sync_marker`, `kind_has` | `func_80103014`, `func_80102F74` | 1 (rotation, flags, floor) |
| `release_resources`, `model_cached`, `release_floor_record`, `actor_model` | `func_8010381C`, `func_80103AC0`, `func_80103938`, `func_801039E4` | 1 (model and draw) |
| `update_shadow` | `func_80103040` (`core2/1EDC7B0.c`) | 1 (rotation, flags, floor) |
| `update_fade`, `stop_loop_sound` | `subaddiefade_entrypoint_7`, `subaddieaudioloop_entrypoint_2` | 1 (blink, shadow, kit presentation) |
| `init_respawns`, `free_respawns`, `init_respawn_delay`, `update_respawn`, `release_respawn` | `func_80106DF0`, `func_80106E18`, `func_80107BB0`, `func_80106F70`, `func_80106EE0` | 2 (spawn and respawn) |
| `new_cube_prop`, `remove_cube_prop`, `cube_prop`, `cube_prop_mut` | `func_800E99E0`, `func_800E9AC0`, the array `D_80132DB4` | 2 (props) |
| `auto_spawn` | `suautobaddies_entrypoint_1` | 2 (auto-spawn and snapshot) |
| `refresh_player_sense`, `player_sense_position` | `func_8010D1E8`, `func_8010D254` | 3 (player sensing) |
| `refresh_environment_zone` | `subaddiezone_entrypoint_0` | 3 (search and links) |
| `update_bounce` | `chbounce_entrypoint_8` | not 4a: `subsystems::physics::bounce` (4b); the method moves to a `PhysicsWorld` up-call then |
| `marker_handlers` | the getter at marker +0x08 | 3 (damage and targets: the registry of handler tables) |
| `draw_actor` | `func_8010A79C` | 3 (damage and targets) |

  The trait goes when its last method goes (end of 4a, except
  `update_bounce`, which 4b's physics takes over as an up-call).

## 4. Types (ids T…)

All declarations of this section are in the scratch crate
(`workers/p4a/scratch/src/{ids,flags,actor,info,state}.rs`) and compile.
"Owner" is the group whose unit declares and ports the item; the others
use it and may not declare a second one. Groups: **F** stage F (C1/C2
done, C3/C4 after this plan), **1** the actor's body, **2** the
population, **3** interaction.

### 4.1 T1 `Actor`: the placeholder table (L1) — fixed

The actor keeps every byte (O10). The table replaces the five
placeholders of the snapshot. "Named here" means: name and type are
fixed; the owner ports the functions and adds the views. "Named by N"
means: group N replaces the placeholder in its unit plan; no other group
may name those bytes, and a group that needs them before N has planned
them raises a question against this plan.

| Offset | Field | Type | Owner | Evidence |
|---|---|---|---|---|
| 0x00 | `marker` | `Option<MarkerId>` | F | stage F |
| 0x04 | `position` | `Vec3` | F | stage F |
| 0x10 | `kind` | `Option<KindRef>` | F | stage F |
| 0x14..0x17 | `unknown_14` | named by **2** | 2 | the constructor stores a word there; read by group 1's floor probes (`func_80104E78`, `func_80104F2C`, `func_80105010`), which pass it as the fourth argument of the floor cast `func_800BEF00` (a filter of the collision query): group 2 names it after that use, group 1 plans against the name (second pass) |
| 0x18..0x33 | `local` | `[u8; 0x1C]` (Q-4a-3) | wave 5 | the kind's own state; the header's "cast this array to a struct"; about 40 kinds |
| 0x34..0x37 | `unknown_34` | named by **2** | 2 | the constructor stores a float there; the header counts it to the local block (Q-4a-3; group 2: the block is 0x20 bytes, no `unknown_34`). The local block's neutral views `velocity` (+0x28) and `gravity` (+0x34) for `move_actor` (P4-01, Q-4dT1-13; §16) |
| 0x38 | `scale` | `f32` | F (named, C4c); 1 ports the setter | header; `func_80102FDC` sets it; C4c reads it |
| 0x3C..0x3F | `unknown_3c` | first toucher | – | the header types it as a marker pointer; no 4a use found |
| 0x40 | `link` | `Option<MarkerId>` | F | the linked actor's marker; `func_800FFAB0`, the shadow |
| 0x44 | `rotation` | `Vec3` (pitch, yaw, roll) | F (named, C3); 1 ports `core2/1EDC070.c` | `core2/1EDC070.c`; the manager copies it |
| 0x50 | `target_pitch` | `f32` | 1 | `core2/1EDC070.c` |
| 0x54 | `target_yaw` | `f32` | 1 | `core2/1EDC070.c`; the constructor sets it with the yaw |
| 0x58..0x5B | `timer` | `f32` | 5-0 (T25) | no 4a use found; 5-0 names the neutral field, kinds wrap it (P3-19, P1-17; §16) |
| 0x5C | `health` | `[u8; 3]` | 3 | `func_80108F08`; the constructor fills it |
| 0x5F | `unknown_5f` | named by **1** | 1 | the loop sound of `kit::audio`; O4 decides the type (one test for "none"?) |
| 0x60 | `vertex_instance` | `Option<bt_render::model::vertex_instances::InstanceId>` | 1 | `func_80103508` / `func_8010381C`; 0 is "none" |
| 0x62 | `model_radius` | `i16` | 1 | `func_80103140` resets it; `core2/1EE5DF0.c` reads it |
| 0x64 | `lifecycle` | `LifecycleFlags` | F | stage F; bits §4.2 |
| 0x68..0x6B | `unknown_68` | named by **1** | 1 | two `u16` model metrics (`func_80103140`, `func_80103328`) |
| 0x6C | `ids` | `ActorIds` | F / 2 | actor id (F); placement number, low nine bits (2) |
| 0x70 | `territory` | `TerritoryFlags` | 3 | territory group and volume, the kind's state number, option bits |
| 0x74 | `behaviour` | `BehaviourFlags` | F | stage F; bits §4.2 |
| 0x78 | `presentation` | `PresentationFlags` | 1 | environment zone, fade, draw options |
| 0x7C | `activity` | `ActivityFlags` | F (C3) | radius, activation bits, path follower |
| 0x80 | `surface_attachment` | `Option<SurfaceAttachmentId>` | 1 | `core2/1EB2130.c`; the carry code of `1EC3810` (3) reads it |
| 0x82..0x87 | `local_data` | `[Option<Vec<u8>>; 3]` (C3, committed) | F (C3) | `func_80100074`; decision A5: owned buffers. `LocalDataId` of §4.3 is not used |
| 0x88 | `model_min_y` | `i16` | 1 | `func_80103DFC`, `core2/1EE5DF0.c` |
| 0x8A | `model_max_y` | `i16` | 1 | as 0x88 |
| 0x8C | `animation` | `Option<AnimationId>` | 1 | `core2/1EDDA60.c` |
| 0x8E | `floor` | `Option<FloorRecordId>` | 1 | `core2/1EDDC40.c` |
| 0x90 | `mesh_fx` | `Option<MeshFxId>` | 1 (the pool is 4b's) | `func_80105DFC`, `func_80106138` |
| 0x92 | `collision_scale` | `i16` (8.8 fixed point, raw: O1-like, the setter stores a converted float) | 3 | `func_8010A3E8`, `func_8010A40C` |
| 0x94 | `components` | `ComponentFlags` | 2 | respawn record, mirrored bit, expression slot, model options |
| 0x98 | `tint` | `bt_core::math::color::Rgb8` | 1 | `kit::fade`, the floor tint |
| 0x9B | `alpha` | `u8` | 1 | header; `kit::fade` |

Rules that go with the table (fixed):

- **R-field.** A placeholder is replaced once, by its owner, in the plan
  of the unit that first reads or writes it. The adapter's `model`
  (`actors_framework_array::model`) changes in the same unit.
- **R-order.** The fields stay in the original's order, so that the
  struct reads like the layout.
- **Stage F's renames.** `FloorTintId` of the record's A5 becomes
  `FloorRecordId` (the record holds the floor, the tint is one use of it;
  `bt_render::lighting::player::FloorTint` is another type). `ActorIds`
  gets the typed `ActorId`.
- **`Marker`** is C4's (stage F, committed, §2). For the bytes and bits C4
  left: +0x04 `unknown_04` (`func_80103508` stores a handle from
  `func_800DBFF8` there when the kind has flag 0x40: the collision object)
  and +0x10 `unknown_10` (the skeleton handle, `func_801040A8`) are group
  1's. Group 3 owns: the type of +0x0C (`custom_hits`, a `u32` until
  `kit::custom_hits` types the table its entry point 1 hands out, O14),
  the target-class mask (bits 8..1 of the word +0x28, inside
  `MarkerPacked`: `func_8010A800`), and the confirmation of
  `collidable` (bit 9 of +0x28, which `func_8010A570` / `func_8010A590`
  clear and set through `func_8010A5B0`). +0x2C is the first toucher's,
  as a question against this plan if two groups touch it.
- **The target-class mask and the draw layers.** `world::scene`'s seven
  draw lists of `core2/1EC4CC0.c` pick their layer from bits of the same
  word (+0x28, the mapping: "bits 0..6"), and group 3's seven target
  lists sort markers by the same seven classes. Group 3 checks whether the
  two are one field (one name, `TargetClass`, then used by 4b's scene) and
  says so in its plan (Q-4a-12).
- **`CubeProp`** (`props.rs`, provisional, Q-F12): group 2 owns it.
  Groups 1 and 3 touch its flag halfword through the marker: group 1's
  `func_80103140` stores a whole byte at +0x0B (the low byte of the flags,
  0 or 1 from the model test), group 3's `func_8010A63C`,
  `func_8010A654` and `func_8010A698` read and write its bit 3. Group 2
  names every bit of the halfword in `CubePropFlags` (R-bit decides who
  names a view; group 2 declares them), and group 1's byte store becomes
  a setter of group 2's type that keeps the original's effect on bits 7..0.

### 4.2 T2 The flag words — fixed (the form and the owners); the bit tables surveyed (second pass)

Seven newtypes over the original's word; every bit stays in the word
(O1, O3), views are methods named by meaning, setters keep the other
bits. `LifecycleFlags` (+0x64), `ActorIds` (+0x6C), `BehaviourFlags`
(+0x74) exist; `TerritoryFlags` (+0x70), `PresentationFlags` (+0x78),
`ActivityFlags` (+0x7C), `ComponentFlags` (+0x94) are new
(`scratch/src/flags.rs`). Bits are counted from the word's bit 0.

- **R-bit (who names a bit).** The group whose unit *decides* on the bit
  (reads it in a condition) names its view and its setter. A unit that
  only stores the bit (the constructor copies about thirty from the
  kind's flags) uses the owner's setter. If the only readers are kinds of
  wave 5, the group that stores it names it after what the kind's flag
  says, with a question. Two groups that both decide on a bit: a question
  against this plan.
- **R-flag-type.** A view returns `bool` for one bit (the bit can only be
  0 or 1), the original's integer for a field of several bits, a typed id
  where the field is a handle (`path_follower()`, `respawn_record()`).
  A closed set in a field (the fade's two bits, the draw mode's four) is
  an O2 decision of the owner.

Known bits. Sources: the first pass (the constructor, the update loop,
`types.toml`); stage F's committed views (marked "F, named"); the second
pass's survey of the named bit fields in the type views of all 4a TUs
(`scratch/bits.py`: 54 views over the flag words; 49 views it could not
follow, mostly unions, are left to the owners) and the shared functions'
bodies (§5.4). A reader in a view is a group that decides on the bit
(R-bit) unless it only saves and restores the word (`kit::store`, which
copies whole fields for the snapshot: it uses the owners' views or the
raw word, it names nothing).

| Word | Bits | View (name) | Owner | Readers found |
|---|---|---|---|---|
| lifecycle 0x64 | 17 | `pending_delete` (F, named) | F | the manager; the shadow tests it for the linked actor (`shad.c`, group 1, uses the view). The first pass's "bit 16 tested by the shadow" is not confirmed by the view: group 1 checks |
| | 26 | `remove_hook_run` (F, named) | F | the manager |
| | 29, 28..27 | the controller of a player-driven actor (`kit::joy`: one bit and a two-bit field) | 3 | `joy.c` |
| | 23, 22 | single bits read by `kit::item_exchange` (`item.c`); bit 22 is also the throw's `thrown()` / `set_thrown(bool)` (P2-11: group 1's setter, the position read in the assembly of `bsthrow_entrypoint_1`; §16) | 3 (22: 1) | `item.c`, `bs/throw.c`, `ch/pickups.c` |
| | 31, 30, 25, 24, 18 | set by the constructor from kind flags | R-bit | not decided on by a 4a view found |
| ids 0x6C | 31..21 | `placement()` (the placement number) | 2 | the constructor, `kit::store` |
| | 20..9 | `actor_id()` (F, named) | F | |
| | 8..0 | not read by 4a; 5-0's neutral accessor (P3-19, §E Q-5c6-7) | 5-0 | kinds (the glow's owner, the board) |
| territory 0x70 | 31..25 | `territory_group()` (stored plus one, 0 none; the views call it "route") | 3 | `Dll.c`, `routeDll.c`; `kit::zone` tests the top byte for "no territory" |
| | 15..10 | `kind_state()` | 2 | the constructor; kinds |
| | 9..4 | `territory_volume()` (stored plus one; the views call it "node") | 3 | `Dll.c`, `routeDll.c` |
| | 24 | `alternates` (F, named: the update flips bit 23 each frame) | F | group 1's resource set-up reads 24 and 23 as the vertex-instance mode (2 for bit 24, 1 for bit 23: double-buffered or single); group 1 names bit 23's view after that and documents that the update flips it (one concept: the instance buffer in use) |
| | 23 | flipped by the update (F) | 1 (view) | `1EDCA30.c` |
| | 3 | `resources_acquired` (F, named) | 1 (ports `func_80103508`) | `sect.c` (group 3) reads it: it uses the view; if it means something else, a question against this table |
| | 2 | the tint is replaced by a fixed colour (greyscale) | 1 | `fade.c` (`subaddiefade_entrypoint_11`) |
| | 0 | the actor's sounds are 3D | 1 | `audioquick.c` (`subaddieaudioquick_entrypoint_1`) |
| | 22..16 (single bits), 1 | constructor and resource options | R-bit | none found in a view |
| behaviour 0x74 | 31 | the model's hit set-up has run | 1 | `func_801039E4`, `subaddiecustomhits_entrypoint_0` (group 3 sets it too: group 1's setter) |
| | 30 | a constructor option read by the resource set-up | 1 | `1EDCA30.c` |
| | 28 | `accepts_messages` (F, named) | F | |
| | 27, 21, 5 | `animates`, `first_update_done`, `marker_fixed` (F, named) | F | |
| | 4 | `alternative_update` (F, named) | F | **three readers:** the update loop (F), `kit::fade` ("the fade runs over a duration"), the rotation code of `1EDC070.c` (a "snap" view): Q-4a-10 |
| | 20 | the actor has a blob shadow | 1 | |
| | 26, 23, 19, 17, 16 | set by the constructor | R-bit | |
| | 3..0 | the draw mode | 1 | the draw (group 1) decides; `func_8010A85C` (group 3) is a setter |
| presentation 0x78 | 31..24 | `environment_zone()` | 3 | `kit::zone` |
| | 17, 16 | `fading()` (F, named: whether the actor fades); the fade's state | 1 names the two-bit state | `kit::fade` (entry points 1, 2, 5 write the low two bits of byte +0x79) |
| | 15..14 | the shadow's mode | 1 | `shad.c` |
| | 7, 6 | set by `func_80108658` from kind flags and the placement; read by the resource set-up | 1 (view), 2 (the function) | |
| | 5 | overlay residency (F; not ported, R-3.6, the bit stays) | F | the manager |
| | 3 | `bounces` (F, named) | F | |
| | 2 | cleared on deletion (F) | F | |
| | 1 | drawn in colour (`kit::draw_2_5d`) | 1 | `draw25d.c` |
| | 19 | set by the constructor | R-bit | |
| activity 0x7C | 31..16 | `radius()` (F, named) | F | |
| | 15, 14 | `activated`, `active` (F, named); `func_80103110` (group 1) is the setter of 14 and uses `set_active` | F | the shadow reads 15 (`shad.c`): it uses the view |
| | 13, 12 | `active_while_flagged`, `frame_flag` (F, named) | F | the shadow and the stun effect read 12: they use the view |
| | 11..0 | `path_follower()` (F, named) | F | |
| components 0x94 | 31 | `is_mirrored()` | 1 | `func_801027F4` |
| | 29..20 | `respawn_record()` (F, named) | F (named); 2 ports the records | `1EE06E0.c` |
| | 19..18 | the expression slot | 1 | `expression.c`; the respawn TU's view covers 19..16 as one field: group 2 checks whether it decides on them (a question if it does) |
| | 30, 17, 16, 15, 14 | constructor options (15: the vertex instance is tinted) | R-bit | |

### 4.3 T3 Component ids — fixed

`AnimationId`, `FloorRecordId`, `MeshFxId`, `PathFollowerId`,
`SurfaceAttachmentId`, `RespawnId`, `LocalDataId`: each a newtype over
`NonZeroU16` with `from_raw(u16) -> Option<Self>` and
`to_raw(Option<Self>) -> u16` (one test for "none", `!= 0`: O4). The
vertex instance uses the existing `InstanceId` of
`bt_render::model::vertex_instances`. Also `ActorId(u16)` (the 12-bit
number of a kind in the game's tables) and `TargetClass(u8)` with
`TargetClass::COUNT`.

| Id | Pool | Pool's owner |
|---|---|---|
| `AnimationId` | `ActorAnimations<W>` (T14) | 1 |
| `FloorRecordId` | `Framework::floors` | 1 |
| `SurfaceAttachmentId` | group 1's pool of `core2/1EB2130.c` | 1 |
| `RespawnId` | `Framework::respawns` | 2 |
| `LocalDataId` | stage F (C3) | F |
| `MeshFxId`, `PathFollowerId` | 4b (`world::mesh_fx`, `subsystems::paths`); in 4a the ids are declared in the framework and the pools are reached by up-calls | 4b |

Pools are `bt_core::collections::FreeListPool` (it exists and keeps the
original's slot order), behind an `Option` where the original's pool
pointer can be NULL.

### 4.4 T4 The kind's descriptor: data fields — fixed (names), owner 2

`ActorInfo<W>` of stage F gets the data the units read
(`scratch/src/info.rs`). Group 2 owns the struct (the constructor reads
nearly all of it); groups 1 and 3 use the fields.

| Offset | Field | Type | Read by |
|---|---|---|---|
| 0x00 | `marker_kind` | `i16` | 2 (the marker's creation) |
| 0x02 | `actor_id` | `ActorId` | 2 |
| 0x04 | `model` | `u16`, all ones for none (O4: group 2 checks the tests and may plan `Option<AssetId>`) | 1, 2 |
| 0x06 | `initial_state` | `i16` | 2 |
| 0x08 | `animations` | `Option<AnimationTableRef>` (O14) | 1 |
| 0x14 | `unknown_14` (a hook) | named by **3** | 3 (`func_8010A764`) |
| 0x18 | `activity_radius` | `u16` | 2 |
| 0x1A | `unknown_1a` | named by **1** | 1 (`kit::draw_2_5d`) |
| 0x1C | `shadow_scale` | `f32` | 1 |
| 0x20 | `removal_flag` | `i16` | 2 (`func_80108C14`) |
| 0x22 | `unknown_22` | named by **2** | 2 |
| 0x24, 0x3C | `flags` | `KindFlags { first, second }` | all |
| 0x2C | `unknown_2c` | named by **2** | 2 (goes into the marker) |
| 0x30, 0x32 | `local_data_sizes` | `[u16; 2]` | 2, F |
| 0x38 | `spawn` | `Option<SpawnHook<W>>` | 2 |
| 0x44 | `respawn` | `Option<RespawnTableRef>` (O14) | 2 |
| 0x48, 0x4C | `unknown_48`, `unknown_4c` | first toucher | – |

- `KindFlag(u32)` is the selector the original passes to `func_80102FA0`:
  a mask, whose bit 31 selects the second word. `KindFlags::has(flag) ->
  bool` is the ported function (owner 1, `core2/1EDC7B0.c`). The named
  constants (`KindFlag::HAS_FLOOR_RECORD`, ...) are declared by the group
  that decides on the flag (R-bit applies); they live in one `impl
  KindFlag` block in `kind.rs`.
- The tables behind `animations` and `respawn` are ROM content
  (R-1.10): typed tables loaded at run time, the descriptor holds the
  reference (O14). Group 1 declares `AnimationEntry`, group 2 the respawn
  table's entry.

### 4.5 T5 to T12 Shared records — fixed (names and owners)

Declarations in `scratch/src/state.rs`. The owner completes the field
list; the fields declared here are the ones another group reads.

| Id | Type | Original | Owner | Used by |
|---|---|---|---|---|
| T5 | `FloorRecord` (0x2C bytes: packed normal, valid byte, three vertices, height, three vertex colours, collision flags, tinted byte), `FloorRecords` | `core2/1EDDC40.c`, pool of eight | 1 | 2 (the constructor and the respawn call the floor probes), the shadow |
| T6 | `RespawnRecord` (0x18 bytes), `RespawnState(i16)` (O2: a newtype, the switch has other paths), `RespawnRecords` with the delay factor `D_80136F10` | `core2/1EE06E0.c`, `D_80136F00` | 2 | 1 (`kit::fade` asks `func_80107070`), 3 |
| T7 | `NodeProp` (0x14 bytes, the header's `Prop`), `CubeProp` (0xC bytes, three packed words, O3), `PropRange`, `CubeProps` | `core2/1EC2FD0.c`, `D_80132DB0`, `D_80132DB4` | 2 | 3 (the area queries walk a cube's props), F (C4, `func_801013A8`) |
| T8 | `TargetClass`, `TargetLists` (seven lists of markers, sorted by distance to the player, rebuilt each frame) | `core2/1EE4020.c` | 3 | 1, 2 (the constructor sets the class) |
| T9 | `PlayerSense` (the main player's position and four words, the list of players in range with count and cursor) | `core2/1EE5DF0.c`, `D_80136F50` to `D_80136F8C` | 3 | 1, 2, F (the frame's refresh) |
| T10 | `HitMatch(i32)` (renamed from `HitKind`, P1-14: 4d's type, entry 4's result; O2: newtype with constants; the hit table of `subsystems::combat` is indexed with it) | third argument of `func_80108F08` | 3 | 2 |
| T11 | `SpawnArgument(u32)` (what a spawner hands to the kind's spawn hook; Q-4a-6) and `SpawnHook<W>` | `func_80108C90`, descriptor +0x38 | 2 | 1, 3, wave 5 |
| T12 | `DeferredCalls<W>` (the queue of calls made after the actor loop; 22 entries of a hook and up to six words, R-4.11: a full queue drops the call, as the original) | `ch/bad/diesetup.c`, the block of `core2/1E7F4D0.c` | 2 | 1, 3, wave 5 |
| T13 | `Framework` | all the framework's globals | this plan | all |
| T14 | `ActorAnimations<W>` | `core2/1EDDA60.c` | 1 | 2, F |

**T13 `Framework`** (fixed): one struct with public fields: `actors`,
`markers`, `replies`, `pending_deletes` (stage F), `floors` (1),
`respawns`, `props` (2), `targets`, `player_sense` (3). A group adds its
further global state as a field of its own struct inside it
(`Framework::kit: KitState` for the kit's globals: the stun effect's
shared sound, the one-entry cache of `kit::custom_hits`, the scratch list
of `kit::find`; `Framework::population` for the flags of
`core2/1E7F4D0.c`), never as a second top-level state behind its own
accessor. Exception, **R-generic:** state whose type depends on the
world (`ActorAnimations<W>`: a controller evaluates through the world;
`DeferredCalls<W>`: it holds hooks) cannot be a field of `Framework`
without making every adapter implement the bounds; it gets its own
accessor pair on its own trait (`AnimationWorld`, §5.1).

**Props and the cube grid.** The two prop arrays are the framework's (the
mapping puts `core2/1EC2FD0.c` here); the cubes that hold the ranges are
`world::spatial`'s (4b). In 4a a function gets the cube's `PropRange`
as a parameter or from an up-call of `SpatialWorld`; no 4a type holds a
reference to a cube. The marker's reference to its cube entry is C4's
(decision A7).

### 4.6 The kind's own state and the kit's state — fixed (the rule), Q-4a-3 (the storage)

What the original keeps where, and what it becomes:

| The original keeps it in | Examples | In Rust |
|---|---|---|
| fixed fields of the actor | the fade bits, tint and alpha, the loop sound, the territory, the environment zone | fields and flag views of `Actor` (§4.1); the kit's functions take the actor's index |
| the kind's local block (+0x18), in a sub-struct the kit gets a pointer to | the tracked actor of `kit::link` (a marker and its number), the bounce state, the item-exchange state, the blink's handle, the palette's handle | a plain struct declared by the kit unit (`TrackedActor`, `BounceState`, ...), embedded by the kind in its own state; the kit function takes `&mut` to it beside the world |
| heap blocks behind a handle in that sub-struct | the blink's two values, the palette buffer, the expression block | owned values inside the kit's struct (`Vec`, `Box`); the handle disappears (D-20, A5) |
| globals of the overlay | the stun effect's shared sound and its user count, the custom-hit cache | fields of `Framework::kit` |

The kind's state lives in the actor, the actor in the world, and a kit
function needs the world. So a kind **copies its state out, calls, and
stores it back** (`scratch/src/pattern.rs`, `kind_update`); kit state
structs are `Clone`, and `Copy` where they own no buffer. How the kind's
state is stored in the actor (`local`, 0x1C or 0x20 bytes that every kind
casts) is Q-4a-3; no unit of 4a interprets those bytes, except the two
writes the table gives to group 2.

## 5. Functions and world traits (ids F…)

### 5.1 The traits — fixed

Declared in `actors/framework/world.rs` (`scratch/src/world.rs`).

**F1 `ActorWorld`** (3 required, 6 provided methods):

```rust
pub trait ActorWorld: Sized {
    fn framework(&self) -> &Framework;
    fn framework_mut(&mut self) -> &mut Framework;
    /// Up-call: the registry of `bt_game`; the original calls the getter
    /// the actor holds.
    fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self>;

    fn actors(&self) -> &Actors { ... }             // provided
    fn actors_mut(&mut self) -> &mut Actors { ... }
    fn markers(&self) -> &Markers { ... }
    fn markers_mut(&mut self) -> &mut Markers { ... }
    fn replies(&self) -> &MessageReplies { ... }
    fn replies_mut(&mut self) -> &mut MessageReplies { ... }
}
```

**The `&self` decision.** State accessors come in pairs, the plain noun
for `&self`, `_mut` for `&mut self`; up-calls take `&mut self` always.
Reasons:

1. Two parts of the state can be read at once without a combined
   accessor (`world.actors()` and `world.markers()` are two shared
   borrows of one `&W`); with `&mut` accessors every pair needs its own
   method, and the pairs multiply with the pools of 4a.
2. A function that only reads state takes `&W` (or `&Framework`), and its
   signature says so; with `&mut` accessors every predicate of the
   player sensing (38 functions) would ask for `&mut W`.
3. Up-calls stay `&mut self` because the adapter logs each one (R-7.4)
   and the real callee may change the world; `kind_info` is an up-call
   (the adapter logs the getter).
4. Cost: stage F's `actors()`, `markers()` and `replies()` change from
   `&mut` to `&` and get `_mut` twins; `actors_and_markers` goes (use
   `let Framework { actors, markers, .. } = world.framework_mut();`).
   The read sites of C1/C2 compile unchanged; the adapter's `TestWorld`
   implements `framework()` / `framework_mut()` instead of four methods.
   C3 and C4 are written against the new form.

**F2 `AnimationWorld: ActorWorld + AnimationEvaluator`** (3 methods):
`animations()`, `animations_mut()`, `actors_and_animations_mut()` (the
one combined accessor: the pool is not in `Framework`, R-generic).
`DeferredCalls<W>` gets the same form from group 2 (`DeferredWorld`).

**F3 `EngineWorld`** (committed: `actor_lighting`, `actor_lighting_mut`,
`rng_mut`): state of the crates below the core that the world owns. A
group adds an accessor pair per further state object of a lower crate
(the frame time that `func_800D8FF8` reads, the vertex instances). Where
the lower module already has an environment trait
(`VertexInstanceEnvironment`, `FootstepEnvironment`,
`AnimationEvaluator`), the function names that trait as a bound instead;
no second trait for the same calls.

**R-lower (second pass; Q-4a-11): how a 4a function reaches a ported
function of a lower crate.** Every lower-crate callee that two groups
share is ported (`bt_core`, `bt_render`, `bt_assets`, `bt_audio`; checked
by `doc(alias)`). Two forms:

1. **Direct call** (the rule of F3): the function is called; its state
   comes from an `EngineWorld` accessor or the lower module's environment
   trait; the oracle runs it under `allow`. For pure functions and small
   state: `bt_core::math` (vectors, angles, the random numbers),
   `bt_core::time` (`func_800D8FF8`, `func_8001210C`, `func_8001211C`),
   `bt_core::collections::vector`, `bt_render::animation`'s controller
   (through the animation pool, F2), `bt_render::model::points`
   (`func_800DBEFC`).
2. **Service trait named for the lower module** (what stage F did for the
   asset cache, `ModelWorld`, and the camera, `CameraWorld`): an up-call
   with a stub in the oracle, for a lower service whose state the oracle
   would have to rebuild whole (a cache of ROM assets, the camera's view,
   the particle system, the sound channels, the display-list arena).
   `ModelWorld` (committed: `cached_asset`, `asset_in_cache`,
   `end_asset_use`, `free_asset`, `model_bounds`, `billboard_extent`)
   takes `bt_assets::cache` and `bt_assets::model`; group 1 adds
   `model_vertices` (`func_800B2840` alone, which groups 1 and 3 call) and
   `model_has_hit_volumes` (`func_800B2824`, groups 1 and 3). `CameraWorld`
   (committed: `camera_position`, `func_800E3980`) takes
   `bt_render::camera`; group 3 adds the method for `func_800E3A30`.
   `ParticleWorld` (`bt_render::particles`: `func_800B5BE4`,
   `func_800BABB8`, `func_800BA3FC`, shared by all three groups; group 1's
   `kit::fx` owns the methods), `SoundWorld` (`bt_audio::sfx`:
   `func_8010D930`, `func_800C4B7C`, groups 1 and 3, and the one-shot
   sounds of `kit::audio`; group 1 owns) and `GfxWorld`
   (`bt_render::gfx`: the arena allocation `func_800A7180`, groups 1 and
   3; group 1 owns) are new.

The choice is per lower module, not per function: one module is reached
one way.

**F4 The service traits** (up-calls into modules of the game core later
in the order), no supertrait, one per called module:

| Trait | Calls into | Callees of group 1 / 2 / 3 (distinct functions) | Methods fixed here |
|---|---|---|---|
| `SpatialWorld` | `world::spatial` (4b): zones, the cube grid, the prop search, the floor cast | 4 / 15 / 22 | `zone_volume_at` (`func_800CC338`), `floor_below` (`func_800BEF00`), stage F's five (below) |
| `CollisionWorld` | `subsystems::collision` | 3 / 0 / 3 | the shared one below |
| `SessionWorld` | `bt_game::session` | (from `SceneWorld`'s count) | the shared one below |
| `PlayerWorld` | `actors::player` (4c): `api`, `party`, `state_machine`, `vitals` | 1 / 0 / 50 | `player_position` (`func_8008FE68`), `player_position_of` (`func_800F5A00`) |
| `CameraWorld` | `subsystems::camera`, the view of `bt_render::camera` | 1 / 2 / 9 | – |
| `SceneWorld` | `world::scene`, `world::manager` | 3 / 15 / 28 (with `session`) | `map_has_zones` (committed), `section_flag` |
| `MeshFxWorld` | `world::mesh_fx` | 2 / 2 / 3 | – |
| `PathWorld` | `subsystems::paths` | 2 / 7 / 1 | – |
| `PhysicsWorld` | `subsystems::physics` | 2 / 10 / 6 | – |
| `CombatWorld` | `subsystems::combat` (the hit table, freeze) | 0 / 3 / 7 | – |
| `DialogWorld` | `subsystems::dialog` | 3 / 0 / 4 | – |
| `ProgressWorld` | `subsystems::progress` (the game's flags) | 0 / 3 / 3 | – |
| `EffectsWorld` | `subsystems::effects` | 1 / 12 / 2 | – |
| `CutsceneWorld`, `UiWorld`, `TimerWorld`, `CheatWorld` | the module of the name | few | – |

The counts are from `scratch/calls.py mods` (callee tokens in the C of
each group's TUs, assigned by the mapping's target of the callee's TU).

**Committed by stage F** (fixed): `SceneWorld::map_has_zones`
(`func_800BEC1C`), `CutsceneWorld::in_cutscene` (`func_800DB9B0`),
`CameraWorld::camera_position` (`func_800E3980`), `MeshFxWorld`
(`init_mesh_fx`, `free_mesh_fx`, `update_mesh_fx`), `PathWorld`
(`init_path_followers`, `free_path_followers`, `path_focus`
(`func_80105494` and the follower's focus bits), `release_path_focus`,
`release_path_follower` (`func_80105634`)), `SpatialWorld` (`cube_id`,
`cube_by_id`, `cube_at` (`func_800BDBC4`), `cube_id_at`, `outside_cube`),
`TriggerWorld::touch_triggers` (`func_800CDFD0`).

**Shared up-calls** (second pass): every game-core callee that two groups,
or a group and stage F, call gets its method here, so that the groups do
not name it twice. R-up gives the trait; `CollisionWorld::floor_below` of
the first pass is corrected: `func_800BEF00` is mapped to
`world::spatial`.

| Callee | Callers | Trait | Method (fixed) |
|---|---|---|---|
| `func_800DB9B0` | 1, 2, 3, F | `CutsceneWorld` | `in_cutscene` (committed) |
| `func_800BEC1C` | 2, 3, F | `SceneWorld` | `map_has_zones` (committed) |
| `func_800E3980` | 1, 3, F | `CameraWorld` | `camera_position` (committed) |
| `func_800BDBC4` | 2, F | `SpatialWorld` | `cube_at` (committed) |
| `func_800BEF00` | 1, 3 | `SpatialWorld` | `floor_below(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, filter: u32) -> Option<FloorHit>`: the cast from `from` to `to`; on a hit `to` holds the hit point; `FloorHit` carries the word the callers read at the hit's +0x08 (the collision flags). Group 1 declares `FloorHit` |
| `func_800CC338` | 1, 3 | `SpatialWorld` | `zone_volume_at` (first pass) |
| `func_800BE3F8` | 3, F | `SpatialWorld` | group 3 names it (stage F's caller, `func_801013A8`, is deferred to 4b) |
| `gccubesearch_entrypoint_9`, `_16` | 2, 3 | `SpatialWorld` | `nearest_prop` (9) and `props_near` (16); group 3 fixes the signatures (it has the area queries), group 2 plans against them |
| `func_800F5A00` | 3, F | `PlayerWorld` | `player_position_of(slot: PlayerSlot) -> Vec3` (first pass) |
| `func_800F54E4` | 3, F | `PlayerWorld` | `player_count` (the party's size); group 3 checks the name against its C |
| `func_8008FE68` | 3 (and stage F's bridge) | `PlayerWorld` | `player_position` (first pass) |
| `func_800D3948` | 1, 3 | `SessionWorld` (new; `bt_game::session`) | group 1 names it (the floor tint's caller); the first pass's `SceneWorld` row for `session` is replaced by `SessionWorld` (R-up) |
| `func_800C6A7C` | 1, 3 | `CollisionWorld` | group 3 names it (the hit path), group 1 plans against it |
| `func_80105494`, `func_80105634` | 1, 2, F | `PathWorld` | `path_focus`, `release_path_follower` (committed); group 2's snapshot uses them |
| `func_80105834` | 1, 2 | `PathWorld` | group 1 names it (the shadow) |
| `chbounce_entrypoint_2` | 2, 3 | `PhysicsWorld` | `set_bounce_angle(angle: f32)` (P2-09: the entry writes the bounce's spawn angle; was `set_bounce_speed`); `bounce_is_fresh() -> bool` (entry 10); group 2 (the deferred spawn wrapper) and group 3 plan against it |
| `func_800DA298`, `func_800DA544` | 2, 3 | `ProgressWorld` | `progress_flag(flag) -> bool` and `set_progress_flag(flag, on)`: group 2 checks the two against `autobaddies.c` and fixes the flag's type (O2: the game's flag index) |
| `gcsectionDll_entrypoint_3` | 2, 3 | `SceneWorld` (`world::manager` with `scene`, first pass) | `section_flag(section, flag) -> bool`; group 3 (`func_800EA068`) fixes it |
| `func_800819B4` | 2, F | – | overlay residency: not ported (R-3.6); the caller keeps the bit and calls nothing |

- **R-up (how a group adds an up-call).** The callee's mapping target
  decides the trait: `bt_game::<a>::<b>[::…]` → the trait of `<b>`
  (`world::spatial::prop_search` → `SpatialWorld`). The method is named
  for what the framework asks, in the framework's types, documented with
  the original's name, without `doc(alias)`. It takes `&mut self`. A
  callee that returns 0 or 1 returns `bool` (O13); "the value as it is"
  keeps the integer. Before adding a method, the planner greps the
  interface plan and the other groups' plans for the original's name; the
  same callee gets one method.
- **R-kinds.** Calls from the framework into kinds (group 2: the registry
  names about 400 of them; the deferred queue calls hooks) are not
  up-call methods: they go through the descriptor (`kind_info`) or a hook
  value.
- **Which modules get a trait now:** only `actors::framework`
  (`ActorWorld`, `AnimationWorld`, the service traits as its view of the
  rest). The traits of the other core modules are written with those
  modules (4b to 4d); a service trait of 4a does not become the callee
  module's own trait.
- About a hundred callee names of the 4a TUs (34, 43 and 19 in the
  three groups) have no definition the script found in the C (assembly
  only, K&R forms the pattern misses, or overlay entry points of
  undecompiled overlays); they are assigned when a group meets them.

### 5.2 Where functions live — fixed

| The original's function | In Rust |
|---|---|
| reads or writes fields of one actor, nothing else | a method on `Actor` or on the flag newtype, with the `doc(alias)`; a plain field access where the field is public and the function has no other effect keeps a method as its entry point (PORTING_GUIDE §6.8) |
| touches one pool only | a method on the pool (`FloorRecords::get`, `RespawnRecords::get`) |
| needs several parts of the framework's state, no up-call, no hook | a free function over `&Framework` / `&mut Framework`, or a method on `Framework` |
| makes an up-call, calls a hook or sends a message | a free function `fn name<W: ActorWorld + …>(world: &mut W, actor: ActorIndex, …)` |
| takes a marker in the original | takes `MarkerId` (`Option<MarkerId>` where the original tests for NULL) |
| takes an actor pointer | takes `ActorIndex`; never `&mut Actor` together with the world |

Modules (all in `crates/bt-game-core/src/actors/framework/`, as the
mapping's targets name them): `kit/` (`audio`, `fade`, `palette`,
`draw_2_5d`, `skeleton`, `volume`, `stun_fx`, `find`, `link`, `chase`,
`marker`, `zone`, `sect`, `probe`, `custom_hits`, `route`, `util`,
`bounce`, `multi`, `talk`, `item_exchange`, `joy`, `store`), `props`,
`expression/` (`joint`, `morph`), `eye_blink`, `shadow`, `prop_lighter`,
`registry`, `auto_spawn`, `snapshot`; the core TUs go into files the
groups cut by component (§5.4 of the planner brief).

**The kit as wave 5 sees it:** free functions of
`bt_game_core::actors::framework::kit::<unit>`, called with the world and
the actor's index (and the kit's state struct, §4.6); wave 5's kinds take
`&mut World`, which implements every trait, so the bounds cost them
nothing.

**Kinds that live in the framework** (the shadow `ch/bad/shad.c`, the
prop lighter): generic over the world; the unit exposes
`pub fn info<W: …>() -> ActorInfo<W>` and `bt_game` registers it
(compiled: `pattern.rs`, `shadow_info`).

**The registry** (`ge/markersDll.c`): the table of all kinds is
`bt_game`'s (D-27); it cannot be in `bt-game-core`, which does not know
the kinds. Q-4a-4.

### 5.3 The pattern: how a unit reaches the world, the actor, its kind and its components — fixed

Compiled in `scratch/src/pattern.rs` (`update_floor` is the case of the
brief: the actor, its kind's descriptor, a pool and a world service).

1. **The descriptor is a copy:** `let info = actor_info(world, index);`
   No borrow of the world is left.
2. **Read into locals:** `let actor = world.actors().get(index);` then
   copy what the step needs (`position`, the component's id). The shared
   borrow ends before step 3.
3. **Up-calls, hooks and sends take the whole world;** nothing borrowed
   from it is alive across them. After a hook or a send the actor is
   looked up again by index (decision A2); if the hook may delete or
   spawn, the loop's cursor does the rest.
4. **Write back** through `world.framework_mut()`, destructured when the
   step needs several parts:
   `let Framework { actors, floors, .. } = world.framework_mut();`
5. **Readers of state alone** take `&W` or `&Framework`
   (`marker_of_link`, `has_territory`).
6. **The animation pool** (generic) is reached with
   `world.actors_and_animations_mut()`.
7. **Stores before a stop point** (O6, O9): where the original stores
   into the actor before an operation that can stop, step 4 comes before
   that operation; the pattern's order "read, call, write" yields to the
   original's order of stores. The unit plan names each such place.

### 5.4 Shared functions — fixed (name, home, owner, signature)

Functions of 4a that a second group (or stage F) calls: the 89 of
`scratch/calls.py shared`, with a signature from the function's C
(second pass). The owner ports them; the callers plan against the row.
`W` stands for the world; the bounds name what the function reaches
(§5.1). A row marked **[D]** is an `int` function without a `return` or
a K&R function that passes an argument it does not declare: the owner
confirms against the assembly what the result register or the passed
register holds, and the signature then stands as written (the result
the callers use). A row marked "owner" leaves a detail to the owner's
plan, named in the row; the caller plans against the rest.

**Group 1, the actor's body**

| Original | Rust item | Contract |
|---|---|---|
| `func_80102FA0` | `KindFlags::has(self, flag: KindFlag) -> bool` | bit 31 of the flag picks the second word; whether any of the flag's other bits is set |
| `func_80102F74` **[D]** | `kind_has<W: ActorWorld>(world: &mut W, actor: ActorIndex, flag: KindFlag) -> bool` | looks the descriptor up (`kind::actor_info`, one `kind_info` call) and tests it; the original returns the test's result register. Replaces `PendingFramework::kind_has` |
| `func_80102FDC` | `Actor::set_scale(&mut self, scale: f32)` | stores the scale (+0x38) |
| `func_80103014` | `sync_marker_rotation<W>(world: &mut W, actor: ActorIndex)`, the bounds of `markers::place` | calls C4b's `place(world, marker, &position, &rotation)` with the actor's marker, position and rotation. Replaces `PendingFramework::sync_marker` |
| `func_80103110` | `Actor::set_active(&mut self, active: bool)` | sets or clears bit 14 of the activity word through stage F's `ActivityFlags::set_active`; the parameter is only tested (O1) |
| `func_801027F4` | `Actor::drawn_rotation(&self) -> Vec3` | the rotation; for a mirrored actor (components bit 31) the mirrored rotation of `func_80102780` with its first component negated. By value: the original's static buffer `D_80135AA0` is scratch (O6; group 1 checks no caller keeps the pointer across a second call) |
| `func_80102844` | `turn_towards_and_animate<W: ActorWorld + AnimationWorld + EngineWorld>(world: &mut W, actor: ActorIndex, max_step: f32, animation: Option<AnimationIndex>, target: &Vec3) -> bool` | sets the target yaw towards the point, turns by at most `max_step`, and when facing it (tolerance 10) starts the animation; `true` when facing. `AnimationIndex` (an index into the kind's animation table; -1 is none, O4) is group 1's |
| `func_80102BF8` | `turn_yaw<W: ActorWorld + EngineWorld>(world: &mut W, actor: ActorIndex, limit: f32, speed: f32, acceleration: f32)` | moves the yaw towards the target yaw with `bt_core`'s approach (`func_800F1FF0`), the last two scaled by the frame step (`func_800D8FF8`); owner names the three after the approach's parameters |
| `func_80102CF4` **[D]** | `Actor::facing_target(&self, tolerance: f32) -> bool` | whether the yaw is within the tolerance of the target yaw (`func_800F20BC`) |
| `func_80102D78` **[D]** | `yaw_towards(actor: &Actor, target: &Vec3) -> f32` | the yaw from the actor's position to the point (`func_800F1DF4`); the original declares one parameter and passes the caller's second register on unchanged |
| `func_80102D98` | `turn_randomly<W: ActorWorld + EngineWorld>(world: &mut W, actor: ActorIndex, mask: u32, value: u32, chance: f32, min_offset: f32, max_offset: f32) -> bool` | when the frame test (`func_8001210C`) of the marker's running number masked equals `value` and the random chance hits, picks a new target yaw offset from the current yaw (`func_8010297C`); `true` then |
| `func_80103140` | `set_model<W>(world: &mut W, actor: ActorIndex, model: u16, animation: u16) -> u16` | returns the old model id; a no-op when both ids are unchanged. Otherwise releases the resources, clears the behaviour word (+0x74), the marker's custom hits and its flags halfword (+0x18: the has-actor bit and the radius; owner confirms the view's width), the model metrics (+0x62, +0x68, +0x6A), the animation controller, stores the ids, writes the prop's flag byte (+0x0B of the `CubeProp`, §4.1) from the model test (`func_800D58FC`), and re-acquires as the original does |
| `func_80103508`, `func_8010381C` | `acquire_resources<W>(world, actor: ActorIndex)`, `release_resources<W>(world, actor: ActorIndex)` | idempotent by `resources_acquired` (territory bit 3); acquire loads the model (`model_of`), the vertex instance (the mode from territory bits 24 and 23, the tint from components bit 15), the animation's pose, the collision object at marker +0x04 (kind flag 0x40), the mesh effect (kind flag 0x1000), and ends with a message to the actor. Release replaces `PendingFramework::release_resources` |
| `func_80103930` | `resources_changed<W>(world, actor: ActorIndex)` | does nothing (kept as an entry point: `set_model` and group 2 call it) |
| `func_801039E4` | `model_of<W: ActorWorld + ModelWorld + …>(world: &mut W, marker: MarkerId) -> Option<AssetRef>` | the marker's model (through `func_80103964`); `None` without one. With a model: acquires the actor's resources and, the first time (behaviour bit 31 clear) and without custom hits, installs the custom hits of a model with hit volumes (`kit::custom_hits` 0 with its table, group 3); sets behaviour bit 31. Replaces `PendingFramework::actor_model` |
| `func_80103AA0` **[D]** | `cached_model_of<W>(world: &mut W, marker: MarkerId) -> Option<AssetRef>` | the model if the cache holds it (`func_801039A4`); the original declares no parameter and passes the caller's register on |
| `func_80103C94` **[D]**, `func_80103CDC` **[D]** | `vertices_of<W>(world, actor: ActorIndex) -> Option<VertexBufferRef>`, `vertices_for<W>(world, actor: ActorIndex, model: AssetRef) -> Option<VertexBufferRef>` | the actor's vertex buffer (through `func_80103BF0`, `func_80103B24`); `VertexBufferRef` is group 1's (owner) |
| `func_80103DFC` | `model_centre<W>(world: &mut W, actor: ActorIndex) -> Vec3` | the actor's position, raised by the scale times the middle of the model's height (+0x88, +0x8A) when the marker has a model (model id not 0xFFFF; the metrics are made first, `func_80103328`); returned by value (O6: no stop point between the stores) |
| `func_80103F38` **[D]** | `sphere_centre<W>(world: &mut W, actor: ActorIndex, centre: Option<&mut Vec3>) -> f32` | makes the metrics, and with an output writes the marker's centre (+0x1E) scaled by the actor's scale plus the position; the float result is what the original leaves in the result register (owner: from the assembly) |
| `func_801040A8` | `release_skeleton<W>(world, actor: ActorIndex)` | passes the marker's skeleton handle (+0x10) to `func_800AE080` (owner names the callee's trait or call) |
| `func_80104124`, `func_8010413C`, `func_801015B0`, `func_801015BC` | fields of group 1's state in `Framework` (`Framework::body`), read by group 3 through `&Framework` | the first returns a global's value, the second and third a static block's address, the fourth clears a global: no function survives, the callers read or clear the field (owner names them) |
| `func_80101870` | `set_standard_draw<W>(world, actor: ActorIndex)` | installs the standard actor draw; the original's second parameter is unused and is not ported (owner states it) |
| `func_80104248` **[D]** | `ActorAnimations::of_actor(&self, actor: &Actor) -> Option<&AnimationController>` | the controller of the actor's id (+0x8C) |
| `func_801042B8`, `func_80104328` | `acquire_animation<W: AnimationWorld>(world, actor: ActorIndex)`, `release_animation<W: AnimationWorld>(world, actor: ActorIndex)` | acquire stores the id in the actor, release frees it and clears the id. Release replaces `PendingFramework::release_animation` |
| `func_80104580` **[D]** | `invalidate_floor(framework: &mut Framework, actor: ActorIndex)` | marks the actor's floor record invalid (its valid byte); nothing without a record |
| `func_801045AC` | `store_floor_hit<W>(world: &mut W, actor: ActorIndex, normal: &Vec3, hit: &Vec3, collision_flags: u32)` | fills the actor's floor record from the hit (normal, height, flags, valid) and, once per record, tints the actor from the floor's colours (`kit::fade` 11) |
| `func_80104E78`, `func_80104F2C`, `func_80105010` | `probe_floor<W: ActorWorld + SpatialWorld + …>(world, actor) -> bool`, `probe_floor_if(world, actor, update_tint: bool, snap_to_floor: bool)`, `probe_floor_ahead(world, actor) -> bool` | cast down from 100 above to 300 below (the third: along the heading, 80 ahead to 80 behind) with the actor's +0x14 as the filter (`SpatialWorld::floor_below`); on a hit store it (`store_floor_hit`); the first tints white on a miss; the second may also snap the actor to the floor height and tilt its pitch and roll to the floor (`func_800F1B78`). Parameters only tested are `bool` (O1) |
| `func_800D89C8`, `func_800D8B80` | surface attachments; signature by owner | nine arguments each (a record, a slot, the carrier's position, rotation, scale, a further vector, the mesh or the triangle, two points): the owner plans a context struct (planner brief §5.3); group 3's carry code fills it from the actor's transform |
| `subaddiefade_entrypoint_0` | `Actor::alpha(&self) -> u8` | the alpha (+0x9B) |
| `subaddiefade_entrypoint_2`, `_5` | `Actor::start_fade_in(&mut self)`, `Actor::start_fade_out(&mut self)` | fade in: alpha 0 and fade state 1; fade out: fade state 3, the actor stays |
| `subaddiefade_entrypoint_9` **[D]** | `Actor::tint_as(&self, out: &mut …)` | converts the tint (+0x98) for the vertex instance (`func_800F2EE0`); owner fixes the output type |
| `subaddiefade_entrypoint_11` | `set_tint<W>(world, actor: ActorIndex, colour: &[f32; 3])` | stores the colour as the tint (`func_800F2F20`), or the overlay's fixed colour when territory bit 2 is set |
| `subaddieaudioquick_entrypoint_2` | `play_one_shot<W: ActorWorld + SoundWorld>(world, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (P2-10: the freeze and shatter sounds pass none) | makes a one-shot sound at the position (3D by territory bit 0) and plays it; `SoundDesc` (the original's descriptor word) is group 1's |
| `subaddievolume_entrypoint_0` | `surface_points<W>(world, actor: ActorIndex, points: &mut [Vec3], per_volume: i32, cursor: &mut i32) -> i32` | up to `points.len()` random points on the model's hit volumes, `per_volume` each; the cursor keeps the next volume between calls; returns the count (O6: the in-out cursor stays a `&mut`) |
| `chbadshad_entrypoint_0` | `shadow::info<W: …>() -> ActorInfo<W>` | the shadow kind's descriptor (the overlay's static), registered by `bt_game` (§5.2) |

**Group 2, the population**

| Original | Rust item | Contract |
|---|---|---|
| `func_80106F30` | `RespawnRecords::of_actor(&self, actor: &Actor) -> Option<&RespawnRecord>` | the record of the actor's respawn id (components bits 29..20); `None` for id 0 |
| `func_80107070` | `set_respawn_state<W>(world: &mut W, actor: ActorIndex, state: RespawnState) -> bool` | `false` without a record, `true` if the state is the record's already; otherwise the state's switch (activation, the respawn sound through `kit::audio`, the territory checks); owner fixes the results of the other paths |
| `func_80107C2C` | `construct_actor<W>(world: &mut W, position: &IntVec3, yaw: i32, kind: KindRef, placement: Option<&NodeProp>) -> ActorIndex` | appends an actor, creates its marker (C4b's `create`), copies the kind's options, acquires the animation, the respawn record and the floor record; the original's descriptor and getter arguments are the one `KindRef`; owner confirms the position's type |
| `func_801084B0` | `spawn_at_actor<W>(world: &mut W, actor_id: ActorId, actor: ActorIndex) -> Option<ActorIndex>` | spawns by actor id (`func_80108C90`, argument 0) at the actor's position (converted to whole units: it can stop, O9) and yaw (truncated). The original reads the caller's actor again through its marker afterwards, as the array may have moved; with `ActorIndex` the caller's index stays valid (an append) |
| `func_800E97C0` | `update_world_objects<W>(world: &mut W)` | unless the world state (`func_800EA09C`) is 1: the carry's record step, the actors' update (`func_800A5CFC`), the carry's move step (group 3's functions) |
| `func_800E9E88`, `func_800E9EB4` **[D]** | `CubeProps::in_range(&self, range: PropRange) -> impl Iterator<Item = CubePropRef>` | the begin/end pair becomes one range (planner brief §5.3); the props are reached by `CubePropRef`, as stage F reaches them (§2); owner fixes the iterator's item |
| `gsproplookup_entrypoint_0` | `prop_model(table: &PropModelTable, prop: &NodeProp) -> u16` | the model asset of the prop's type (its first halfword's high bits index a table of the overlay's data: R-1.10, a typed table loaded at run time) |
| `gspropmarker_entrypoint_3` | `NodeProp::scale(&self) -> f32` | the parameter word's low 23 bits times 0.01; 0 is 1.0 |
| `chbaddiesetup_entrypoint_0` to `_6` | `DeferredCalls::push(&mut self, hook: DeferredHook<W>, args: &[u32])` | queues a hook with up to six words; a full queue (22) drops the call (R-4.11); the original stores the count |
| `chbaddiesetup_entrypoint_10` | `spawn_bouncing<W: PhysicsWorld>(world, spawn: &SpawnAt, angle: f32)` | not deferred: sets the bounce's spawn angle (`PhysicsWorld::set_bounce_angle`, P2-09) and spawns through the bounce (`chbounce_entrypoint_6`); `SpawnAt` (actor id and a position of whole units) is group 2's |

**Group 3, interaction**

| Original | Rust item | Contract |
|---|---|---|
| `func_80108F08` | `apply_hit<W>(world: &mut W, victim: MarkerId, attacker: Option<MarkerId>, hit: HitMatch)` (P1-14) | damage to one of the three health counters, knock-back, reactions, the drop on death; 122 lines: owner cuts it |
| `func_8010A3E8`, `func_8010A40C` | `Actor::set_collision_scale(&mut self, scale: f32)`, `Actor::collision_scale(&self) -> f32` | 8.8 fixed point at +0x92; the setter's conversion can stop (O9: owner names the input) |
| `func_8010A570`, `func_8010A590` (through `func_8010A5B0`) | `set_collidable<W>(world: &mut W, actor: ActorIndex, on: bool) -> bool` | clears or sets bit 9 of the marker's word +0x28 (C4's `collidable`) and returns the old value; the two entry points are the two values |
| `func_8010A63C`, `func_8010A654`, `func_8010A698` | `set_prop_flag<W>(world, actor)`, `raise_prop_flag<W>(world, actor, set: bool) -> bool`, `prop_flag<W>(world, actor) -> bool` | bit 3 of the flags of the actor's marker's prop (`CubeProp`, group 2 names the bit's view; group 3 names these after it): set; return the old value and set it if `set` (never clears); read. Through `PendingFramework::cube_prop` until group 2's props are ported |
| `func_8010A800` | `set_target_class(framework: &mut Framework, actor: ActorIndex, class: TargetClass)` | replaces the target-class mask of the actor's marker (bits 8..1 of +0x28) by the one class. The original takes the actor (its first word is the marker), not the marker |
| `func_8010CAC0` | `PlayerSense::player_within(&self, centre: &Vec3, radius: u32) -> bool` | `false` while the sense is inactive; else the distance test (`func_800EFFB4`) |
| `func_8010D1E8` | `refresh_player_sense<W: ActorWorld + PlayerWorld>(world: &mut W)` | five up-calls in the original's order (the main player's position, two halfwords, two words). Replaces `PendingFramework::refresh_player_sense` |
| `func_8010D23C` | `PlayerSense::state(&self) -> i16` | the first cached halfword (owner names it) |
| `func_8010D640` **[D]** | `player_position_if_sensed<W: ActorWorld + PlayerWorld + CutsceneWorld>(world) -> Option<Vec3>` | the main player's position when sensed and no cutscene runs |
| `func_800EA05C`, `func_800EA09C` | `WorldCore::map(&self) -> MapId`, `WorldCore::state(&self) -> i16` | fields of group 3's `Framework::world_core`; the state stays an integer (O2: the callers compare with 1 and 2) |
| `func_800EA068` **[D]** | `section_flag<W: SceneWorld>(world, flag: i32) -> bool` | the section's flag (`gcsectionDll_entrypoint_3` with the current section) |
| `func_800EA370`, `func_800EA390`, `func_800EA398`, `func_800EA3A0` | `clear_carry_slots(framework: &mut Framework)`; the two empty functions are entry points that do nothing (group 2 calls them) | clears the eight carry slots |
| `func_800EA45C`, `func_800EA51C` | `record_carried_players<W>(world)`, `move_carried_players<W>(world)` | for each carry slot with a marker: record the player's transform relative to the carrier (surface attachments, group 1), then move the player with it (`PlayerWorld`) |
| `subaddieDll_entrypoint_1` **[D]** | `route_at_position<W>(world, actor: ActorIndex) -> i32` | entry point 2 with the actor's position; owner names the result |
| `subaddiezone_entrypoint_0` | `refresh_environment_zone<W: ActorWorld + SceneWorld>(world, actor: ActorIndex)` | without a territory (the territory word's top byte 0), the zone of the actor's position in the map's zone model (`func_800BEC28`, `glzone_entrypoint_5`). Replaces `PendingFramework::refresh_environment_zone` |
| `subaddiecustomhits_entrypoint_0`, `_1` | `use_custom_hits<W>(world, actor: ActorIndex, hits: CustomHitsRef)`, `custom_hits_table() -> CustomHitsRef` | stores the hits in the marker (C4a's `Marker::set_custom_hits`) and sets behaviour bit 31; the second hands out the overlay's table (O14: `CustomHitsRef`, group 3's; the marker's `custom_hits` word becomes `Option<CustomHitsRef>`) |

**Stage F's** (committed; the groups call them as they are): `func_800FFAB0`
`mark_for_deletion` (`manager.rs`), `func_80100074`
`Actor::resize_local_data`, `func_80100368` `kind::actor_info`,
`func_80101080` `MessageReplies::pointer`, `func_8010108C`
`send_message`, `func_8010114C` `send_to_marker`, `func_80106790`
`Actors::of_marker`, `func_801067C4` `Actors::last`, `func_8010682C`
`Actors::previous`, `func_800EC358` `Marker::set_custom_hits`,
`func_800EC124` `markers::place`. Group 2's `func_800E9DC4` and
`func_800E9DCC` (whether a cube has props), which C4's scene part calls,
are 4b's callers' concern: group 2 ports them with the props.

## 8. Names (ids N…) — fixed

One word per concept across the three groups, in identifiers and in
prose.

| Id | Concept | Word | Not |
|---|---|---|---|
| N1 | a live object of the actor array | **actor** | object, entity, baddie |
| N2 | what an actor is (its behaviour and data) | **kind**; the value is the **descriptor** (`ActorInfo`), a variable is `info`; the reference is `KindRef`, a variable `kind` | type, class, data, getter |
| N3 | the number of a kind in the game's tables | **actor id** (`ActorId`) | kind id, type id |
| N4 | the position record that identifies an actor or prop | **marker**; its pool position is the **slot** (`MarkerId`) | handle, prop (for the marker itself) |
| N5 | an actor's position in the array | **index** (`ActorIndex`) | slot, id |
| N6 | a typed reference into a pool | **id** (`AnimationId`, ...) | handle |
| N7 | an element of a component pool | **record** (floor record, respawn record); the animation pool holds **controllers** | entry, block, component (for the element) |
| N8 | a thing of the cube grid | **prop**: a **node prop** (placed by the map's set-up, 0x14 bytes) or a **cube prop** (actor, model or sprite, 0xC bytes) | object, node (alone), entry |
| N9 | the node prop an actor was created from | **placement**; its number is the **placement number** | node, unique id, instance id |
| N10 | make an actor from a descriptor | **construct** (`func_80107C2C`) | create, init, alloc |
| N11 | make an actor by actor id, through the kind's spawn hook | **spawn** | create, add |
| N12 | queue a call for after the actor loop | **defer** (`DeferredCalls`) | setup, queue (as a verb) |
| N13 | request an actor's end | **delete**: `mark_for_deletion` sets the flag | despawn, kill, destroy, free |
| N14 | take a marked actor out of the array | **remove** (`remove_marked`, `Actors::remove`, the `on_remove` hook) | delete, free, sweep (as a name) |
| N15 | bring a dead actor back at its home | **respawn** | revive, reset |
| N16 | get or give back a component of an actor | **acquire** / **release** | alloc, free, create, destroy |
| N17 | set up or tear down a pool | **init** / **free** (stage F's words) | new, clear, reset |
| N18 | everything `acquire_resources` gets for an actor | **resources** | assets, components |
| N19 | a function of a kind the framework calls | **hook** | callback, handler, method |
| N20 | the volumes an actor is confined to (`zone_bounds`, list 0; actor +0x70) | **territory** (group, volume) | zone, route, node, section |
| N21 | the map model's zone an actor stands in (actor +0x78, `gl/zone`) | **environment zone** | zone (alone), section |
| N22 | the actor linked at +0x40 | **link**, the **linked actor** | parent, owner, child |
| N23 | the kit's weak reference to another actor (`kit/link.c`) | **tracked actor** (`TrackedActor`); the module keeps the mapping's name `kit::link` | link, handle |
| N24 | an attack reaching an actor | **hit** (`HitMatch`, `apply_hit`); what it takes from **health** is **damage** | attack, collision |
| N25 | a group of markers that something can aim at | **target class** (`TargetClass`) | class (alone), category, layer |
| N26 | what the actors know of the players | **player sense** (`PlayerSense`); the player in slot 0 is the **main player** | cache, snapshot, perception |
| N27 | the saved state of a map's actors (`su/baddie/store.c`) | **snapshot** | store, save |
| N28 | the colour laid over an actor | **tint**; opacity is **alpha**; the change of alpha over time is the **fade** | colour (for the tint), transparency |
| N29 | the floor below an actor as recorded | **floor record**; its use for colour is the **floor tint** | floor info, floor tint (for the record) |
| N30 | the actor's playing animation | **animation** (the controller), the kind's **animation table**, a **shared animation** (`core2/1EE73D0.c`) | anim, anctrl, slot |
| N31 | a call into a module later in the order | **up-call** | callback, service call |
| N32 | the packed word of options | **flags**; one option is a **flag**; the selector of a kind's flag is `KindFlag` | bits, mask (for the word) |
| N33 | messages | `Message` with named constants in one `impl Message` block in `messages.rs`; each group adds the ids its units send or handle, after a grep for the value | per-unit constants |

Abbreviations of the original are written out (R-5.3): `anctrl` →
animation controller, `baddie` → actor, `glid` → mesh effect, `ch` / `su`
/ `gs` prefixes disappear.

## 10. Considered and rejected

- **`&mut`-only accessors** (stage F's form): every pair of states needs
  a combined accessor; read-only functions ask for `&mut W`. Replaced by
  the pairs of §5.1.
- **One wide `ActorWorld` with every up-call:** every unit's adapter
  would stub about 150 methods; the planner brief asks for a trait "not
  wider than its implementors can serve". Replaced by the service traits.
- **`Framework<W>` holding the animation pool and the deferred calls:**
  every adapter would have to implement `AnimationEvaluator`. Replaced by
  R-generic.
- **`&mut Actor` passed beside the world** (`fn f(world, actor: &mut
  Actor)`): the actor is inside the world; it does not borrow-check, and
  a taken-out actor breaks the array's order and the marker's index
  (R-4.10). The index is passed.
- **Components inline in the actor** (`Option<AnimationController>` as
  the mapping's notes suggest): the shared animations hold controllers of
  the same pool, the pool's slot order is behaviour (R-4.10), and the
  oracle compares the handle in the actor. Decision A5 stands.
- **Plain `bool` fields for the single bits** (the mapping's notes for
  `1EDC7B0`): the words travel as words, the constructor copies bits
  between them, and kinds of wave 5 view them through their own casts
  (O3). Views on newtypes.
- **`enum Prop { Actor, Model, Sprite }`** (the mapping's note for
  `1EC2FD0`): the three share packed words and the kind bit can change
  under the other bits (the prop lighter marks a prop as replaced). O3:
  the words stay, views by kind.
- **A generational `ActorLink`** (the mapping's note for `kit/link.c`):
  decision A1 has no generations; the tracked actor keeps the marker and
  its running number, as the original.
- **An enum for `RespawnState`, `HitMatch` (was `HitKind`), `Message`:** O2, the switches
  have other paths and the values pass through.
- **One trait per group** (`BodyWorld`, `PopulationWorld`,
  `InteractionWorld`): groups are a planning unit, not a boundary of the
  code; the callee's module is.

## 11. Open questions (ids Q-4a-…)

- **Q-4a-1. `ActorWorld` changes stage F's committed trait.** Blocks: F1.
  Options: (a) as §5.1: `framework()` / `framework_mut()` required, the
  plain nouns become `&self`, `actors_and_markers` goes; C1/C2's adapter
  (`TestWorld`) changes by a few lines. (b) keep stage F's four `&mut`
  methods and add `actors_ref()`-style readers beside them. Recommended:
  (a); the names follow Rust's convention and the combined accessors do
  not multiply. Assumed meanwhile: (a); C3 and C4 are written against it.
- **Q-4a-2. Service traits beside the module's trait.** D-27 says "each
  core module defines a world trait"; §5.1 splits the framework's
  up-calls by callee module. Options: (a) as planned; (b) one
  `ActorWorld` with all up-calls and a macro that stubs them in the
  adapters. Recommended: (a): bounds document what a function calls, and
  an adapter that forgets a stub does not compile instead of logging
  nothing. Assumed: (a).
- **Q-4a-3. The kind's own state (`Actor::local`, +0x18).** Blocks: the
  kinds of wave 5 and the kit's state rule (§4.6); in 4a only the type of
  one field. The bytes travel with the actor and the oracle compares
  them. Options: (a) raw bytes in the actor, each kind with a typed view
  that reads and writes them (the adapter needs nothing; every kind
  writes a codec in production code); (b) an owned, typed state per kind
  behind a trait object (`Box<dyn KindState>`, with `clone` and equality
  through the trait), `None` in a new actor; the adapter of each kind
  maps its fields, as for every other state; `Actor` then cannot derive
  `Clone` and `PartialEq` as it does; (c) a typed side table keyed by
  marker, outside the actor (breaks the swap-remove's "all bytes travel"
  only in the adapter). Recommended: (b), decided before wave 5 with one
  kind as a trial; 4a keeps the bytes and does not interpret them. Also
  open inside it: whether the block is 0x1C or 0x20 bytes (the header
  says eight words; the constructor stores a float into the eighth).
  Assumed: 0x1C plus `unknown_34`, named by group 2.
- **Q-4a-4. The registry (`ge/markersDll.c`, one function of about 1,000
  lines that maps an actor id to a kind's getter).** The table names
  every kind; `bt-game-core` cannot hold it. Options: (a) the core
  declares `KindRegistry` (the table's type, the range check, the lookup
  by `ActorId`, entry point 1) and an up-call
  `ActorWorld::kind_of(ActorId) -> Option<KindRef>`; `bt_game` fills the
  table in wave 5, where the function's body is compared; (b) the whole
  unit moves to wave 5. Recommended: (a); group 2 plans the type and the
  lookup, the table's content is wave 5's. Assumed: (a).
- **Q-4a-5. Props in the framework or in `world::spatial`** (the
  mapping's own open question for `1EC2FD0` and the `gs/prop*` overlays).
  Options: (a) as mapped: the prop arrays and their accessors in
  `actors::framework::props`, the cubes in 4b, connected by `PropRange`;
  (b) move the prop units to 4b. Recommended: (a) for 4a, since stage
  F's `func_801013A8` and group 3's area queries need the props now; 4b
  may take the module over without changing the types. Assumed: (a).
- **Q-4a-6. Arguments that are floats passed as words** (the spawn
  hook's argument, the deferred calls' six words: the callers pass float
  bit patterns and pointers). Options: (a) the word as it is
  (`SpawnArgument(u32)`, `[u32; 6]`) with typed constructors and views
  (`from_f32`), O5; (b) an enum of the argument shapes the callers use,
  which needs all callers (wave 5). Recommended: (a) now, (b) revisited
  when wave 5 has ported the callers. Assumed: (a).
- **Q-4a-7. The player's slot number.** Group 3 passes "which player" as
  an integer 0 to 7 to about 50 up-calls; the type belongs to
  `actors::player` (4c). Options: (a) group 3 declares
  `PlayerSlot(pub i32)` in `actors::player` now (the module exists,
  empty) and 4c adopts it; (b) bare `i32` until 4c. Recommended: (a).
  Assumed: (a).
- **Q-4a-8. Two views of the same bits.** The mapping calls the fields of
  actor +0x70 "route and node" (the kit's `routeDll`, `Dll`) and "zone
  and section" (`1EE5DF0`); both pass them to `func_800CC338`. This plan
  names them territory group and volume (N20). If group 3 finds that the
  route helpers mean something else by them, that is a question against
  N20, not a second name.
- **Q-4a-9. `local_data` (+0x82).** Decision A5 says the blocks become
  owned buffers on the actor; the table keeps ids until C3 fixes the
  type. A group that needs the blocks before C3 is planned (group 2's
  snapshot, `su/baddie/store.c`, saves them) plans against C3's accessor
  (`func_80100074`) only.

Second pass (2026-11-15), open for the author:

- **Q-4a-10. Behaviour bit 4 has three readers.** Stage F's update loop
  reads it as `alternative_update` (C3, committed); `kit::fade` reads it
  as "the fade runs over a duration"; the rotation code of `1EDC070.c`
  reads it as a snap of the yaw. Blocks: group 1's fade and rotation
  units. Options: (a) C3's name stays for the bit; group 1 adds two
  documented accessors under its own names on `BehaviourFlags` (one bit,
  three methods, each doc naming the other two), as R-bit allows a second
  view; (b) a neutral name for the bit (`bit_4`-style) and every reader
  names its use only in its accessor; C3's code is renamed. Recommended:
  (a): the committed name is the update loop's, which is the first
  reader; the other two are views of the kinds that set the bit for one
  purpose. Assumed: (a).
- **Q-4a-11. How 4a reaches ported lower crates (R-lower, §5.1).** Stage F
  used a direct call for `bt_core` and a service trait for the asset
  cache and the camera, without a rule. Options: (a) R-lower as written:
  per lower module, a direct call for pure functions and small state, a
  service trait named for the module (with stubs) for a module whose
  state the oracle would rebuild whole; new `ParticleWorld`, `SoundWorld`,
  `GfxWorld`; (b) all direct, the adapters build the lower states; (c) all
  through service traits. Recommended: (a); (b) makes the oracle rebuild
  the particle system and the sound channels for units that only start
  an effect, (c) hides calls the oracle could compare. Assumed: (a).
- **Q-4a-12. The target class and the scene's draw layers** (§4.1, the
  `Marker` bullet). Group 3's seven target lists and `world::scene`'s
  seven draw lists pick from the bits of the same marker word. Options:
  (a) one field, `TargetClass`, declared by group 3 and used by 4b's
  scene; (b) two views of the bits, one per module. Recommended: (a) if
  group 3's read confirms that both use the same bits for the same
  markers; group 3 states the finding in its plan. Assumed: (a), to be
  confirmed.
- **Q-4a-13. Group 1 writes into group 2's and C4's types**
  (`func_80103140`, `set_model`, §5.4): it stores the low byte of the
  `CubeProp` flags and clears the marker's halfword +0x18 (C4's radius and
  the has-actor bit). Blocks: group 1's model unit. Options: (a) group 1
  writes through the provisional `CubeProp` reached by
  `PendingFramework::cube_prop` (as group 3's bit-3 accessors do) with a
  byte setter on it, replaced by group 2's `CubePropFlags` setter when
  group 2's props are ported; the halfword is cleared through a new
  `Marker` method group 1 adds to C4's type (`clear_model_fields`), named
  after C4's fields; (b) group 1's model unit waits for group 2's props
  unit (an order of units across groups). Recommended: (a); the groups
  stay parallel and the bridge already exists. Assumed: (a).
- **Q-4a-14. Functions that return without a value** (the rows marked
  [D] in §5.4). Fourteen functions declare a result but the
  decompilation shows no `return` of it, or pass on an argument they do
  not declare. Options: (a) the port returns the value the callers use
  (as each row's signature says); the owner confirms it from the assembly
  and the oracle compares that value; a function whose callers use no
  result returns nothing; (b) the port reproduces the result register as
  the assembly leaves it, also where no caller reads it. Recommended: (a);
  a value no caller reads is not behaviour. Assumed: (a).

## 12. Checks

- [x] Stage F's record (with §8), the snapshot's framework files and the
      groups were read; the mapping entries of the 4a parts as far as the
      progress note says.
- [ ] The C of every function that declares, allocates or hands out a
      shared struct was read: **mostly** (second pass: the bodies of the
      81 shared functions not of stage F, except five whose heads were
      read and whose owners plan them, §5.4; the type views of all 4a TUs
      over the flag words). Not read: the pools' init functions, the
      respawn record's fields, the hit path's body, the prop insertion,
      the overlay bodies that are not shared entry points.
- [x] Every function a second group or stage F calls has a signature
      (§5.4, second pass); every up-call that two groups share has a
      trait and a method (§5.1); every bit with a reader outside its
      owner's group is in §4.2.
- [x] No type or constant duplicates one that exists: grepped
      `mapping/types.toml` (`Actor`, `ActorInfo`, `Marker`,
      `AnimationController`, `FloorTint`, `Skeleton`, `BonePose`) and the
      crates for `Vec3`, `Rgb8`, `AssetId`, `InstanceId`, `FreeListPool`,
      `FrameTime`, `Rng`, `SourceId`, `ActorRef`. Used: `Vec3`, `Rgb8`,
      `InstanceId`, `FreeListPool`, `FrameTime`, `Rng`,
      `AnimationController`, `AnimationEvaluator`. Not checked: whether
      `bt_audio::sfx::footsteps::ActorRef` should become `ActorIndex`
      (group 1, with the footsteps of `1EDDC40`).
- [x] One representation per concept: §8; the three spellings of the
      territory fields and the two of "link" are settled (N20 to N23).
- [x] Every pointer into a table cites O14 (`KindRef`,
      `AnimationTableRef`, `RespawnTableRef`); the prop arrays are
      reached by range.
- [x] Sentinels and flags cite O1, O2 or O4 (§4.2 R-flag-type, §4.3, T6,
      T10); where the writers were not read, the row says that the owner
      checks.
- [x] No function body, no formula, no quoted C, no value of initialised
      data.
- [x] Decisions have ids and are marked fixed; rejected forms are in §10.
- [x] Open questions have options and a recommendation.
- [x] The declarations compiled in the first pass (`workers/p4a/scratch`,
      `cargo check` clean against the snapshot of then). Second pass:
      stage F committed `ActorWorld`, `Framework`, the flag newtypes
      (`flags.rs`) and the component ids in the planned form, so those
      compile in the port itself; the scratch crate no longer compiles
      against the refreshed snapshot (its own `Actor` imports the flag
      types from `array.rs`, where they are private now) and is not
      maintained. The new signatures of §5.4 were not compiled; their
      types are stage F's or named as the owner's.
- [ ] Not checked: the up-call counts of §5.1 against asm-only callees;
      the bit numbers of §4.2 against the assembly (they are from the
      decompilation's views); the results of the [D] rows (Q-4a-14, the
      owners).

## 13. The author's answers (2026-11-14)

All nine accepted as the coordinator recommended:

- **Q-4a-1:** (a). `framework()` / `framework_mut()`, nouns `&self`, `_mut`
  for `&mut self`, `actors_and_markers` goes. C3 and C4 are written against
  this form; the C1/C2 adapter (`TestWorld`) is adapted with C3.
- **Q-4a-2:** (a), service traits per called module, recorded as a
  refinement of D-27.
- **Q-4a-3:** 4a keeps the bytes and does not interpret them; the storage
  is decided before wave 5 with one kind as a trial, (b) the favourite.
  Group 2 settles 0x1C or 0x20 from the C.
- **Q-4a-4:** (a), type and lookup in the core, `kind_of(ActorId)` as an
  up-call; the table's content and the function's comparison in wave 5.
- **Q-4a-5:** (a), props in the framework as mapped.
- **Q-4a-6:** (a), word newtypes with typed constructors (O5); an enum of
  the argument shapes revisited in wave 5.
- **Q-4a-7:** (a), `PlayerSlot` declared by group 3 in `actors::player`;
  the 4c planner checks its form.
- **Q-4a-8:** territory group / volume (N20) hold; group 3 confirms or
  raises a question against N20.
- **Q-4a-9:** the type of `local_data` is C3's; group 2 plans against C3's
  accessor.

## 14. The author's answers (2026-11-15, second pass)

Q-4a-10 to Q-4a-14 accepted as recommended, each option (a): C3's name
stays for behaviour bit 4 and group 1 adds two documented views; R-lower
as written in §5.1 (with `ParticleWorld`, `SoundWorld`, `GfxWorld`); one
`TargetClass` field if group 3 confirms the shared bits; group 1 writes
through the `PendingFramework::cube_prop` bridge and a new `Marker`
method; the [D] functions return the value their callers use, confirmed
by the owner against the assembly.

## 15. Corrections after the group plans (2026-11-15) — overrides §4 and §5 where they differ

The three group plans (`plans/4a/g1..g3/`) found rows of this plan that
the C contradicts. The coordinator's focused check before 4b's interface
plan settles here what 4b takes over; the rest of the groups' questions
(names, domains, bits inside 4a) go to the author's collected list and
are applied with the full plan check later. Where this section and §4 or
§5 differ, this section holds.

**Moved out of 4a (F1, the author 2026-11-15).** The mapping is the
authority; these were wrongly given to group 3 or group 1 in §5.4:

| Original | Module (mapping) | Sub-wave | 4a reaches it as |
|---|---|---|---|
| `func_80108F08` (and the actor's `health`, +0x5C) | `subsystems::combat` | 4d | an up-call `CombatWorld::apply_hit` with §5.4's signature |
| `func_800EA05C`, `func_800EA068`, `func_800EA09C` | `world::manager` | 4b | `SceneWorld` up-calls (current map, section flag, world state) |
| `func_800EA370`, `func_800EA390`, `func_800EA398`, `func_800EA3A0`, `func_800EA45C`, `func_800EA51C` | `subsystems::physics` | 4b | `PhysicsWorld` up-calls (clear the carry slots, record and move the carried players) |
| `func_800D89C8`, `func_800D8B80` and the rest of the surface-attachment pool | `subsystems::physics` | 4b | `PhysicsWorld` up-calls; group 1 keeps only the two table readers of `1EB2130` (Q-g1-3) |

4b's interface plan names the trait methods for these; 4a's plans call
them as up-calls until 4b is ported.

**Target class = draw layer (F2, Q-g3-1).** The marker's bits 8..1 of
+0x28 select one of the scene's seven draw lists (`core2/1EC4CC0.c`'s
`world::scene` part); nothing aims at them. The type is `DrawLayer`
(owned by 4b's `world::scene`; 4a uses it); N25 reads "the pass a
marker's prop is drawn in: draw layer"; T8's `TargetLists` and
`Framework::targets` are dropped. 4a reaches the lists through
`SceneWorld::clear_draw_lists` and `add_to_draw_list` (group 3, §0.2).

**Marker handlers (F3, Q-g3-7).** `HandlersTable(u16)` becomes a value
`MarkerHandlers<W>` (five optional hooks, `Copy`) handed out by
`HandlerWorld::marker_handlers(HandlersRef)`; `markers::default_handlers`
and `PendingFramework::marker_handlers` go; `Marker::custom_hits` becomes
`Option<CustomHitsRef>`. This changes committed C4 code; done at 4a's
porting as its own step with the coordinator's review.

**Rows of §5.1 and §5.4 the C contradicts** (each as the group found it;
the group's plan holds):

- Cube search (Q-g3-10, Q-g2-2): `_gccubesearch_entrypoint_9` collects
  the node props of an id over all cubes (`props_with_id`), entry point 7
  several ids (`props_with_ids`), 14 the first (`first_prop_with_id`), 16
  is the nearest-prop query (`nearest_prop`). §5.1's `nearest_prop` (9) /
  `props_near` (16) were swapped.
- `func_800F54E4` is the main player's slot, not a count:
  `PlayerWorld::main_player() -> PlayerSlot` (Q-g3-5).
- `func_8010D640` always gives a position (the camera's otherwise):
  `-> Vec3` (Q-g3-4).
- `func_800DA544` takes the flag alone: `set_progress_flag(flag)` (Q-g3-11).
- `kit::zone` tests territory bit 18, not the top byte (Q-g3-6).
- `func_8010A654` also clears: `replace_prop_flag(world, actor, on) ->
  bool` (Q-g3-3).
- `func_801040A8` hands out the skeleton, it releases nothing;
  `func_800B2824` hands out the hit-volume section (Q-g3-8, Q-g1-4).
- `func_80101870` draws and needs the display list; the tint colour is
  `IntRgb` and the "fixed colour" is the grey of the given one; `set_model`
  sets the prop's model bit and clears only the cached radius, so no new
  `Marker` method (Q-g1-4; supersedes Q-4a-13's method).
- `prop_model` takes the cube prop and returns a sign-extended `s16`
  (Q-g2-23); `SpawnAt` holds floats (Q-g2-9); `PropRange` is
  `bt_core::collections::RunHandle` (Q-g2-20).
- Model metrics +0x62, +0x6A are read unsigned (Q-g3-15).
- Bits of §4.2: territory bit 21 (not 23) is the one-buffer instance;
  activity bit 12 is "drawn this frame"; lifecycle 16 is the shadow's "on
  a floor" (Q-g1-5).
- Q-4a-3: the kind's block is 0x20 bytes (Q-g2, from the C); `kit::route`
  and `kit::bounce` read it (Q-g3-13), group 1 in three places (Q-g1-1).

**Up-call demand on 4b (F7).** What 4a's plans call in 4b's modules is
listed in the groups' trait sections: `g1/animation.md` §5.1 and §5.2,
`g2/spawn_respawn.md` §5.4, `g3/damage_targets.md` §0.2. Where two groups
name a method of a trait into a 4b module differently, 4b's interface
plan gives the one name, since the module is 4b's. `EngineWorld` (the
lower crates' state, Q-g3-16) is not a 4b trait; its names are settled in
the full plan check of 4a.

## 16. Answers applied (2026-11-18) — overrides §4, §5 and §15 where they differ

From the catalog `QUESTIONS_W4_OPUS.md` (the author accepted every
recommendation); the groups' plans carry the details.

- **P1-14 (Q-4dL9-1):** T10 is `HitMatch(i32)` (4d's type, entry 4's
  result); `HitHook<W>`, `dispatch_hit` and `apply_hit` take it;
  `HitKind` goes (`g3/damage_targets.md`).
- **P1-16 (Q-4dL8-16):** `_subaddieaudioloop_entrypoint_4` stays with its
  mapped owner, `kit::audio` (group 1); 4d calls it there, not through a
  gargoyle or `TransitUpcalls` trait.
- **P1-17, P3-19:** the actor's float at +0x58 is 5-0's `timer` (T25);
  the ids word's bits 8..0, presentation bits 23..20 and lifecycle bits 19
  and 20 are neutral fields with 5-0's accessors, each kind wraps them
  (§E Q-5c6-7 (a)); presentation bit 5 waits for the 4a plan check
  (Q-5b1-5). The kinds' items 5-0 declares move to
  `bt_game_core::actors::framework` (a stage-F code item, record §5.2).
- **P2-04 (Q-4c5-4):** `ModelRenderWorld::set_player_pre_draw_hook(hook:
  fn(&mut Self, PlayerSlot), player: PlayerSlot)` beside
  `set_pre_draw_hook` (`func_800DF47C` with a player).
- **P2-05 (Q-4c5-5):** `PoseAccess: PoseBuffers` with `bone_pose_mut(&mut
  self, pose: Self::Buffer) -> &mut BonePose`, implemented by the world
  that implements `PoseBuffers`.
- **P2-06 (Q-4dL5-3):** `ParticleWorld::run_particle_script(…) ->
  EmitterId`; the porter confirms the value in the assembly.
- **P2-07 (Q-4dL6-3):** `ModelRenderWorld::mesh_group_vertex_count`,
  `run_leaf_kernel`, `visit_mesh`, `run_bounce_kernel` (`_glid_entrypoint_0`
  to `_2` with L6's kernels).
- **P2-08 (Q-4dL8-12):** `ActorFade::set_fade(&mut self, state: u32,
  speed: f32)` (presentation bits 17..16, the fade's speed; progress 0).
- **P2-09 (Q-4dL9-4):** `PhysicsWorld::set_bounce_angle(angle)` and
  `bounce_is_fresh()`; `spawn_bouncing`'s parameter is `angle`.
- **P2-10 (Q-4dL9-15):** `play_one_shot`'s `position: Option<&Vec3>`.
- **P2-11 (Q-4dS2-13):** `LifecycleFlags::thrown()`, `set_thrown(bool)`
  (P), bit 22 (the assembly of `bsthrow_entrypoint_1` sets bit 6 of byte
  +0x65); `kit::item_exchange` reads the same bit.
- **P2-12 (Q-4c4-18):** `HandlersRef::PLAYER`, the player's handler
  table, registered by 4c-4 through `HandlerWorld` (a constant of stage
  F's committed `HandlersRef`: record §5.2).
- **P2-13 (Q-4dL7-10):** group 2's `map_record(map: MapId) ->
  Option<MapRecordRef>` and `map_level(map: MapId) -> LevelId`, 4b-1's
  forms.
- **P2-36 (Q-4dT3-6):** a model's bone overrides are reached by
  `BoneOverridesRef` through the existing `ModelRenderWorld::
  set_bone_override_weight` and `add_bone_override` (`func_800E0AF0`,
  `func_800E0AFC`); nothing new.
- **P2-117 (Q-4dL9-10):** the homing record holds group 3's
  `TrackedActor` (8 bytes) at +0x0C; no change to `TrackedActor`.
- **P4-01:** `CustomHits<W>` with the three optional hooks
  (`g3/search_links.md` T8); `follow_territory` and
  `follow_territory_sliding` keep their signatures; `BodyState::taxi_flight:
  TaxiFlight` (4c-6's type); `EngineWorld::screen_edges_mut()` and
  `screen_edge_factor()` (`bt_render::camera::screen_edges`); `CubeProp`'s
  frame, mirrored and offset views and `NodeLinks`' large, blocker, walls
  and zone-kind views (`g2/props.md`); the sprite header's animation
  reader `ModelWorld::sprite_animation(sprite) -> SpriteAnimation` (the
  parser in `bt_assets::texture`: record §5.2); `Combat { hit_table:
  HitTable }` as the state of `subsystems::combat`; the deferred queue
  runs in the frame it was filled (below); the local block's `velocity`
  and `gravity` views.
- **P4-01, the deferred queue's timing (Q-4dT1-10):** confirmed from the
  C. The frame's driver `func_800123BC` (`core1/1E29B60.c:175` to `:178`)
  calls `func_800A7D84`, then `func_800A7840` (the frame's draw), then
  `func_800A5D1C` (`end_frame`, group 2's F55), whose flush
  (`core2/1E7F4D0.c:68`) runs the queued calls. A call queued during the
  actors' updates runs at the end of the same frame, after the draw.
- **P4-05 (Q-4dL1-50):** L1's `prop_ends` is `_gspropctrl_entrypoint_13`,
  group 2's `NodeParameter::low()` (bits 22..0 of +0x0C); its
  `prop_selector` is `NodeProp::id` (+0x08). Both are read through
  `CubeProps::node` (F70).
- **P4-08:** 4c-6's prop frame bits are `CubePropFlags::frame()` above.
- **P4-08 (Q-4c6-20), round 2:** the marker's bit that 4c-6 reads at
  byte +0x2A, mask 0x04 (proposed `hidden`) is bit 10 of the word at
  +0x28: stage F's `MarkerPacked::touches_triggers()` (a move sets off
  the triggers it touches); its setter `set_touches_triggers(bool)` (P)
  is a stage-F code item (record §5.2). The collidable switch's off form
  `func_8010A590` is group 3's `set_collidable(world, actor, false)`
  (F16); the prop sweep `func_800CD820` is 4b-2's `first_marker_on_sweep`.
- **APPLY_DECISIONS #9 (P2-14):** `bt_game::session` (`SessionWorld`) is
  stage F's tail, a code item of the porting session; 4a declares none of
  it.
- **APPLY_DECISIONS #21 (P2-115 (c), Q-4dL8-18):** what the actor-index
  bits of a player's marker hold: the 4a plan check reads the player
  marker's constructor (4c-4's) and names the field here; until then L8's
  R2 compares the numbers as they are.
- **APPLY_DECISIONS #16 (Q-4dL8-23):** L8's player-control zone keeps its
  rule in the actor's word +0x50 (stage F's target pitch) as
  `ZoneLocal::rule`; the 4a plan check looks for a framework write of
  +0x50 on that kind (the alternative update `func_80105834`, the
  rotation); if it finds one, the word becomes a private view.

## 17. The port order (2026-11-18) — fixed

Added by the planning session after the porting session found that the
plans fix what is built but not in which order it can be built and tested.
Corrected the same evening to run 7 (see "How the core was found"): the
core is still 181 functions, but 86 of them are at level 0 and 95 above,
on levels 1 to 8; six functions joined the core and six left it.

**Why.** A unit is done when its oracle test is green, and the oracle runs
a unit's calls into other 4a units for real (the plans stub only the
world traits). A unit can therefore be ported only after the 4a functions
it calls are on main. At the level of units this has no start: 12 of the
14 plans call each other in one cycle (only `registry` and `talk_control`
are outside it). At the level of functions there is almost no cycle. The
functions another plan calls or names (109), with all their 4a callees,
make up a **core of 181 functions**. The core is free of cycles except one
pair in `model_draw`: `func_80103508` and `func_801039E4` call each other.
Once the core is on main, each plan's rest calls only its own functions,
the core, stage F and the world traits, so the 14 rests are independent
of each other.

**The steps.**
1. **K0, the foundation (one porter):**
   - the shared declarations that the core and more than one unit need:
     §4 (T1 to T12, the flag views, the component ids), the trait methods
     of §5.1, and the fields the groups add to `Framework` (T13), all as
     §15 and §16 correct them. A unit's own declarations stay with its
     rest;
   - the 86 core functions of level 0 (they call no other 4a function),
     table K0 below;
   - the stage-F bridge methods that these ports replace (see "The bridge"
     below).

   If K0 is too large for one porter, the porting session may split it:
   first a declarations step, then up to three leaf porters by group, in
   parallel (no leaf calls another).
2. **K1, the upper core (one porter, after K0 is on main):** the 95
   functions of levels 1 to 8, table K1 below. They go in level order: a
   function comes after all its callees in the core, and the number in
   brackets is its level. The pair `func_80103508` / `func_801039E4` is
   ported together.
3. **The rests (layers of up to 7 porters, after K1 is on main):** each
   plan's remaining functions, one plan to one porter (hand-off §6). The
   rests do not depend on each other. The porting session forms the layers
   by size and by the shared files the rests add to: two rests that add to
   the same shared file (a trait method in `world.rs`, a field of
   `Framework`) go into different layers, or the addition moves to K0.

**Rules for the steps.**
- **Reading:** a core porter reads the whole of each plan it ports from
  (the contract, types, idioms and adapter sections hold what the rows
  need) but ports only the listed functions. A rest porter ports its
  plan's remaining rows. Its plan's core functions are already on main
  and are not rewritten; a fault found in one goes into the report.
- **Finding a function:** the core functions are found in the plans by
  name, in the contract and function tables. A few appear only in the
  title's file list or in a short form such as `_1AC4` (an overlay
  offset) or `_3` (the previous entry point's number).
- **Adapters and specifications:** each step adds its functions to the
  plan's own adapter and specification file (the plan's §9), and the rest
  porter extends the same files. A core function's specification lists
  its 4a callees under `allow`, since they are on main.
- **The bridge (§2):** a `PendingFramework` method is removed in the step
  that ports its function.
  - K0: `sync_marker` (`func_80103014`), `release_floor`
    (`func_80104504`) and `release_respawn` (`func_80106EE0`); also the
    methods §5.4 retires with `refresh_player_sense` (`func_8010D1E8`)
    and `refresh_environment_zone` (`subaddiezone_entrypoint_0`).
  - K1: `update_animation` (`func_80104248`), `release_animation`
    (`func_80104328`), `kind_has` (`func_80102F74`), `release_resources`
    (`func_8010381C`), `release_floor_record` (`func_80103938`) and
    `actor_model` (`func_801039E4`).
  - Every other method goes with its plan's rest (§2's table).
- **Code items** (`APPLY_A.md` §5.2): of the 24, only P4-01 belongs to 4a
  (the sprite header's animation reader in `bt-assets`). It goes with the
  step that ports its first user.
- **Measures:** K0 and K1 each get a row of their own in
  `PORTING_MEASURES.md`. Each unit's row counts only its rest.

**How the core was found.** The run can be repeated with
`B/workers/w1/scripts/run7.sh` (it writes `B/workers/w1/order/run7.txt`;
the tables come from `order_table.py 4a`). It only reads the decomp, the
plans, the mapping and `oracle_build/us`, and prints names and counts.
- **Owner:** a function belongs to the plan whose contract or function
  table names it. Otherwise it belongs to the plan whose title names its
  file; for a file split between crates, that holds only for the
  functions the mapping gives to that plan's module.
- **Dependency:** every mention of an owned function in a function body,
  calls and function-pointer uses alike (a port that registers a handler
  needs the handler to exist), from the decomp's C and from the machine
  code of `oracle_build/us` (`asm_calls.py`: the calls and the function
  addresses loaded as constants). 4a's units call each other directly
  (see "Why"), so unlike 4b's §14 no call is left out by module.
- **The correction:** the first version of this section (88 and 93
  functions, levels up to 7) came from a C parse that ended a body at
  its first `}` in column 0, so it lost the calls after an unindented
  block (`func_80107448` calls `func_8010754C`, `func_8010A570`,
  `func_801073F8`, `func_80104580` and `func_80107A80` after one). The
  machine code shows every call. Joined the core: `func_80101BE0`,
  `func_80101F64`, `func_80101FDC`, `func_80102190`, `func_80104580`,
  `func_80107A80`. Left it: `chbaddiesetup_entrypoint_3`,
  `func_80108B04`, `func_80108B44`, `subaddieaudioquick_entrypoint_3`,
  `subaddiefind_entrypoint_2`, `subaddieskeleton_entrypoint_2`. The
  bridge methods land in the same steps as before.
- **Earlier count:** the porting session counted 142 core functions
  (`wave4/coord/core_4a.py`). That count used calls only. It also missed
  the entry points whose names contain capitals (`subaddieDll_…`,
  `gspropsDll_…`, `chbaddieDll_…`) and the definitions in K&R style. This
  section replaces it.

**Table K0** (86 functions, level 0):

| Plan | Originals |
|---|---|
| `g1/animation` (9) | `func_80102190`, `func_80102394`, `func_8010262C`, `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C`, `func_80104200`, `func_80104268` |
| `g1/expression` (2) | `func_80800CF4_suexpression`, `suexpression_entrypoint_20` |
| `g1/model_draw` (12) | `func_801015B0`, `func_801015BC`, `func_80101918`, `func_80101934`, `func_80103930`, `func_80103964`, `func_801039A4`, `func_80103AE4`, `func_80103B24`, `func_80103D48`, `func_80103D70`, `func_801040A8` |
| `g1/presentation` (7) | `func_80800450_subaddiefade`, `func_8080082C_chbadshad`, `subaddieaudioquick_entrypoint_0`, `subaddiefade_entrypoint_0`, `subaddiefade_entrypoint_2`, `subaddiefade_entrypoint_5`, `subaddiefade_entrypoint_9` |
| `g1/rotation_flags_floor` (21) | `func_80102780`, `func_8010279C`, `func_80102924`, `func_80102A04`, `func_80102BF8`, `func_80102CF4`, `func_80102D78`, `func_80102FA0`, `func_80102FDC`, `func_80103014`, `func_80103110`, `func_801043D8`, `func_80104410`, `func_80104460`, `func_80104504`, `func_8010486C`, `func_801048E4`, `func_80104958`, `func_80104D80`, `func_80104E24`, `func_80105390` |
| `g2/autospawn_snapshot` (3) | `func_80800104_suautobaddies`, `func_80800258_suautobaddies`, `suautobaddies_entrypoint_2` |
| `g2/props` (3) | `func_800E9E88`, `gspropctrl_entrypoint_9`, `gspropmarker_entrypoint_3` |
| `g2/registry` (1) | `gemarkersDll_entrypoint_0` |
| `g2/spawn_respawn` (8) | `func_800A5CFC`, `func_800A5D60`, `func_80106EE0`, `func_80106F30`, `func_80107388`, `func_80107A80`, `func_80108CF4`, `func_80800000_chbaddiesetup` |
| `g3/damage_targets` (8) | `func_8010A3E8`, `func_8010A40C`, `func_8010A610`, `func_8010A624`, `func_8010A63C`, `func_8010A654`, `func_8010A698`, `func_8010A800` |
| `g3/navigation` (1) | `subaddieDll_entrypoint_2` |
| `g3/player_sense` (5) | `func_8010CAC0`, `func_8010CB0C`, `func_8010D1E8`, `func_8010D23C`, `func_8010D254` |
| `g3/search_links` (6) | `subaddiecustomhits_entrypoint_0`, `subaddiecustomhits_entrypoint_1`, `subaddielink_entrypoint_0`, `subaddielink_entrypoint_2`, `subaddiezone_entrypoint_0`, `subaddiezone_entrypoint_1` |

**Table K1** (95 functions, levels 1 to 8):

| Plan | Originals (level) |
|---|---|
| `g1/animation` (9) | `func_80104248` (1), `func_801042B8` (1), `func_801042D8` (1), `func_80101E14` (2), `func_80101F64` (2), `func_80104328` (2), `func_80101BE0` (3), `func_80101FDC` (4), `func_80102424` (5) |
| `g1/expression` (5) | `suexpression_entrypoint_1` (1), `suexpressjoint_entrypoint_4` (1), `suexpression_entrypoint_19` (2), `suexpressmorph_entrypoint_2` (2), `suexpression_entrypoint_11` (3) |
| `g1/model_draw` (19) | `func_80103328` (1), `func_80103938` (1), `func_80103AA0` (1), `func_80103BF0` (1), `func_80103CDC` (1), `func_80103D00` (1), `func_80103D98` (1), `func_80103C94` (2), `func_80103D24` (2), `func_80103DFC` (2), `func_80103EAC` (2), `func_80103EF4` (2), `func_80103F38` (2), `func_8010381C` (3), `func_80103508` (6), `func_801039E4` (6), `func_801015D0` (7), `func_80103140` (7), `func_801032B0` (8) |
| `g1/presentation` (12) | `subaddieaudioquick_entrypoint_1` (1), `subaddiefade_entrypoint_11` (1), `func_8080078C_chbadshad` (2), `subaddieaudioquick_entrypoint_2` (2), `subaddiefade_entrypoint_12` (2), `subaddieskeleton_entrypoint_4` (2), `func_8080086C_chbadshad` (3), `subaddievolume_entrypoint_0` (3), `func_8080028C_chbadshad` (4), `chbadshad_entrypoint_4` (5), `func_80800664_chbadshad` (6), `chbadshad_entrypoint_1` (7) |
| `g1/rotation_flags_floor` (15) | `func_801027F4` (1), `func_8010297C` (1), `func_80102B2C` (1), `func_80102F74` (1), `func_80104544` (1), `func_80104580` (1), `func_801049B4` (1), `func_80102D98` (2), `func_801045AC` (2), `func_80104668` (2), `func_8010518C` (2), `func_80104E78` (3), `func_80104F2C` (3), `func_80105010` (3), `func_80102844` (6) |
| `g2/autospawn_snapshot` (6) | `func_8080036C_suautobaddies` (1), `func_80800298_suautobaddies` (3), `func_80800194_suautobaddies` (4), `func_808003DC_suautobaddies` (4), `suautobaddies_entrypoint_3` (4), `suautobaddies_entrypoint_0` (5) |
| `g2/props` (1) | `func_800E9EB4` (1) |
| `g2/spawn_respawn` (21) | `chbaddiesetup_entrypoint_0` (1), `chbaddiesetup_entrypoint_4` (1), `chbaddiesetup_entrypoint_5` (1), `func_80107200` (1), `func_801073F8` (1), `func_8010754C` (1), `func_80108C90` (1), `func_80107320` (2), `func_80108454` (2), `func_80108474` (2), `func_801084B0` (2), `func_80108DC0` (2), `chbaddiesetup_entrypoint_8` (3), `func_80106E88` (3), `func_80107448` (3), `func_801075E4` (3), `func_80107750` (3), `func_80108658` (4), `func_80108944` (5), `func_801073AC` (6), `func_80107070` (7) |
| `g3/damage_targets` (3) | `func_8010A5B0` (1), `func_8010A570` (2), `func_8010A590` (2) |
| `g3/navigation` (1) | `subaddieDll_entrypoint_1` (1) |
| `g3/player_sense` (1) | `func_8010D640` (1) |
| `g3/search_links` (2) | `subaddielink_entrypoint_1` (1), `subaddielink_entrypoint_4` (1) |
