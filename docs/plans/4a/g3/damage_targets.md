# Plan: `actors::framework` hit handlers, marker options, draw entry (from `core2/1EE27C0.c`, `core2/1EE4020.c`, `core2/1EC3810.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group planner 4a-3; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P1-14 (`HitMatch` for `HitKind`),
>   P2-12 (`HandlersRef::PLAYER`), P4-01 (`CustomHits<W>`'s three hooks in
>   `search_links.md`; `Combat { hit_table }`; `follow_territory`'s
>   signatures kept), P2-117 (nothing to change), P2-34
>   (`section_holds_point`; round 2: the plans' environment rows and
>   `search_links.md` C21 say so too). Open: none of the catalog's.
>   `cargo check` clean.
> - **State (2026-11-15):** all five plans of group 3 are written
>   (`damage_targets.md`, `player_sense.md`, `search_links.md`,
>   `navigation.md`, `talk_control.md`); the declarations of all five are in
>   the scratch crate `workers/p4a/g3/src` and `cargo check` is clean.
> - **Read in full:** the two briefs, `planner_brief.md`, `INTERFACE.md`,
>   `STAGE_F_RECORD.md`, `PLANNER_GROUPS_4A.md`; the mapping entries of all
>   group-3 TU parts (and of `core2/1EC4CC0.c`, `core2/1EAD060.c`); the
>   committed framework (`world.rs`, `flags.rs`, `components.rs`, `kind.rs`,
>   `props.rs` whole; `array.rs` to line 200; the signatures of
>   `markers.rs`, `messages.rs`, `manager.rs`); PORTING_GUIDE §3, §6.1 to
>   §6.8, §7, §8; VERIFICATION §3 (state, callees, outcomes, B-7) and the
>   head of §4; REVIEW_CRITERIA §4, §5; ARCHITECTURE §4.3, §4.12, D-27.
> - **C read in full:** `core2/1EE4020.c`; `core2/1EE5DF0.c`; the 20
>   framework functions of `core2/1EE27C0.c` with the type views and the
>   data's shape; the 3 of `core2/1EC3810.c`; the kit TUs `find.c`,
>   `link.c`, `su/chase.c`, `marker.c`, `zone.c`, `sect.c`, `3d.c`,
>   `customhits.c`, `routeDll.c`, `Dll.c`, `bounce.c`, `multi.c`,
>   `dialog.c` (with `include/su/baddiedialog.h`), `item.c`, `joy.c`. Of
>   callees: the scene's draw lists of `core2/1EC4CC0.c`, the party's API
>   wrappers of `core2/1ECE0B0.c` and `1E691A0.c` (heads), the territory
>   getters of `1EA5180.c`, `gc/cubesearch.c` 7, 9, 14, 16 (heads).
> - **Checked against the assembly of the pinned build** (`oracle_build/us`,
>   `scripts/dis.sh`): `func_8010A79C`, `func_800EB15C`, `func_800EB2DC`,
>   `func_8010A624`, `func_8010A654`, `func_80109FB8`, `func_8010A73C`,
>   `func_8010D600`, `func_8010C9B0`, `func_8010CD28`, `func_8010C754`,
>   `func_8010CEAC`, both of `zone.c`, `sect.c` 0 and 1, `Dll.c` 0, 5, 7, 8,
>   9, `link.c` 4, `find.c` 7, `routeDll`'s `func_808016F0`, `joy.c` 6 to 8,
>   `dialog.c` 10 and `func_80801394`, the head of `item.c` 3. Everything
>   else is from the decompilation's views.
> - **Not done:** nothing of the scope is left out. Not checked: see §12 of
>   each plan.
> - **Helper scripts** (`workers/p4a/g3/scripts`): `map.py` (mapping
>   entries), `idx.py` / `who.py` (call sites of a function over `src`),
>   `alias.py` (definition TU, mapping target and port state of callees),
>   `callees.py` (the callees of a TU), `fns.py` (functions of a TU),
>   `dis.sh` (disassembly from the pinned build; slow). Never pass `$` or
>   backticks through `wsl bash -lc '…'`: an outer shell expands them.

## 0. For the whole group (read with every plan of group 3)

**Units and files.** `B` is `crates/bt-game-core/src/actors`.

| Unit (plan) | Files |
|---|---|
| damage and targets (this plan) | `B/framework/handlers.rs`, `B/framework/draw.rs`, and methods in stage F's `flags.rs`, `array.rs`, `markers.rs` |
| player sensing (`player_sense.md`) | `B/framework/player_sense.rs`, `B/player.rs` (`PlayerSlot`) |
| search and links (`search_links.md`) | `B/framework/kit/{find,link,chase,marker,zone,section,probe,custom_hits}.rs` |
| navigation (`navigation.md`) | `B/framework/kit/{route,util,bounce,multi}.rs` |
| talk and control (`talk_control.md`) | `B/framework/kit/{talk,item_exchange,joy}.rs` |

**Shared by the units of the group** (declared once, in the plan named):
`PlayerSlot` and `PlayerSense` (`player_sense.md`); `HitMatch` (was `HitKind`, P1-14),
`ContactSlot`, `MarkerHandlers`, `TargetClass`, the flag views of the
table below (this plan); `TrackedActor`, `CustomHitsRef`,
`markers_in_cube`, `live_actors` (`search_links.md`); `InteractionKitState`
(below); the up-calls (§0.2).

**The scratch crate** `workers/p4a/g3` holds every declaration of the five
plans with `todo!()` bodies; `cargo check` is clean against the snapshot
(port `af49620`). Three things differ there from the port, since a foreign
crate cannot do them: methods planned as inherent methods of stage F's
types (`Actor`, the flag newtypes, `MarkerPacked`) are extension traits
(`marker_options.rs`); methods planned as additions to stage F's service
traits are separate traits `…G3` (`world_ext.rs`); the types of other
planners are stand-ins (`stand_ins.rs`).

### 0.1 Flag bits group 3 names (R-bit; additions to §4.2 of the interface plan) — fixed

| Word | Bits | View | Decided on by |
|---|---|---|---|
| lifecycle 0x64 | 31 | `blocks_routes()` | `kit::route` (the obstacle search counts an actor only with it) |
| | 30 | `chases()` | `kit::chase` |
| | 29 | `player_driven()` | `kit::chase` (not a chaser), `kit::joy` (rumbles only then) |
| | 28..27 | `controller() -> usize` | `kit::joy` |
| | 23, 22 | `hand_over_pending()`, `hand_over_started()` (Q-g3-20: the names) | `kit::item_exchange` |
| | 16 | `visible()`, `set_visible(bool)` | the draw (`func_8010A79C`, `func_8010A874`), `kit::section` |
| | 15..0 | `ignored_hit_sources_among(u32) -> u32` and three setters (F5 to F8) | the area queries of `subsystems::collision` (not ported here), `core2/1EE5DF0.c`'s push-out (physics) |
| territory 0x70 | 31..25 | `territory_group() -> i32` (the stored field less one; -1 none), `set_territory_group(i32)` (stores the low seven bits of the value plus one), `has_territory()` | `player_sense`, `kit::route`, `kit::util` |
| | 9..4 | `territory_volume() -> i32`, `set_territory_volume(i32)` (six bits) | as above |
| | 18 | `keeps_environment_zone()` | `kit::zone` (Q-g3-6) |
| behaviour 0x74 | 30 | `talk_latched()`, `set_talk_latched(bool)` | `kit::talk` |
| | 15..7 | `instance_number() -> u32` | `kit::find` |
| | 3..0 | `set_draw_mode(i32)` (the setter only; group 1 names the view) | – |
| presentation 0x78 | 31..24 | `environment_zone() -> u8`, `set_environment_zone(u8)` | `kit::zone`, the draw-list fill |
| activity 0x7C | 31..16 | `set_radius(u16)` beside stage F's `radius()` | `kit::util` (F of `navigation.md`) |

The territory views return the index (`- 1`), not an `Option` [O4, O5]:
the original has one test for "none" (`== 0` on the stored field), but
half of the readers subtract one and pass the result on untested (into
`world::spatial`'s getters and the graph's slots); an `Option` would turn
each of those into an `expect` the original does not have. `has_territory`
is the test.

Bits read through group 1's or 2's views: `resources_acquired` (territory
bit 3, `kit::section`: confirmed, it is the same bit), `pending_delete`,
`activated`, `kind_state()` (territory 15..10, group 2), `placement()`
(ids 31..21, group 2), the model metrics +0x62 and +0x6A (group 1; both
are read **unsigned**, Q-g3-15).

### 0.2 Up-calls of the group (R-up) — fixed

The methods are declared in `workers/p4a/g3/src/world_ext.rs` with their
originals; the table lists the traits and what is new. No method has a
`doc(alias)`.

| Trait | Methods group 3 adds |
|---|---|
| `PlayerWorld` (new; `actors::player::*`) | 38 methods: `main_player`, `slot_count`, `is_present`, `player_position`, `player_position_of`, `main_player_present`, `main_player_noticeable`, `main_player_transformation`, `main_player_movement_class`, `hit_sphere_count`, `hit_sphere`, `main_player_hit_sphere`, `anchor_position`, `has_transformation_in`, `add_aim_offset`, `can_interact`, `can_talk`, `can_talk_on_button`, `yaw_of`, `cancel_talk`, `attack_on`, `standing_on`, `set_control_lock`, `set_control_lock_with`, `force_state`, `place`, `set_rotation`, `move_to`, `camera_of`, `eggs_have_owners`, `egg_owner`, `offers_item`, `held_item`, `held_item_marker`, `held_item_ready`, `hand_over_to`, `set_input_frozen` |
| `SpatialWorld` | `zone_volume_at`, `territory_group_at`, the six territory getters, `cubes_around`, `cubes_around_and_outside`, `props_with_id`, `props_with_ids`, `first_prop_with_id`, `section_holds_point` (was `section_loaded`, P2-34), `section_at`, `section_floor_below` |
| `SceneWorld` | `environment_zone_at`, `environment_zone_flag`, `clear_draw_lists`, `add_to_draw_list` |
| `CameraWorld` | `camera_grid_position` (`func_800E3A30`), `camera_yaw`, `snap_player_camera`, `fix_camera` |
| `EngineWorld` | `frame_time`, `frame_counter`, `input`, `rumble_mut` (F3: state of lower crates, called directly; Q-g3-16) |
| `CollisionWorld` | `sphere_hits_model`, `segment_hits_geometry` (`func_800C6A7C`, named here for group 1 as §5.1 asks) |
| `PhysicsWorld` | `slide_out_of_circle` |
| `DialogWorld` | `start_dialog`, `dialog_active` |
| `CollectiblesWorld` (new) | `item_counter`, `add_to_counter` |
| `MusicWorld` (new; `bt_audio::music`, R-lower form 2) | `start_track` |
| `HandlerWorld: ActorWorld` (new; registries of `bt_game`, as `kind_info`) | `marker_handlers`, `custom_hits` |

Where one method stands for two original calls (`environment_zone_at`,
`environment_zone_flag`, `section_floor_below`), the first call only
fetches the object the second works on; the precedent is stage F's
`PathWorld::path_focus`. The adapter logs both stubs.

`PlayerSlot` values travel as the original's `int` [O5]:
`main_player()` hands out -1 before a player is controlled, and most
callers pass the result on without a test. `PlayerSlot::NONE` and
`is_none()` are the one test.

### 0.3 The kit's state — fixed

```rust
/// A field of `Framework::kit` (T13).
pub struct InteractionKitState {
    pub chase: chase::ChaseCache,            // D_808001D0_suchase
    pub custom_hit: custom_hits::CustomHitCache, // D_80124400 (func_80104124)
    pub routes: route::RouteGraphs,          // D_80135A90 (func_801015B0) and its blocks
}
```

`Framework` also gets `player_sense: PlayerSense` (T9). There is no
`Framework::targets` (Q-g3-1).

### 0.4 Questions against the interface plan and stage F (for the coordinator's list)

Each is written once here; the unit plans refer to the id. "Assumed" is
what the plans do meanwhile.

- **Q-g3-1 (Q-4a-12, T8, N25). The target class is the draw layer.**
  Finding: `func_8010A874` (this unit) and `func_800EB5E0`
  (`world::scene`) read the same eight bits (8..1 of marker +0x28) and
  push the marker's prop into the **same** seven lists (`D_80132E80`,
  `core2/1EC4CC0.c`: `func_800EB3D0` inserts by distance to the camera's
  grid position, `func_800EB800` clears, `func_800EB51C` draws a list).
  `func_8010A874` is the fill for a map section with flag 0x200 (every
  actor, no cube walk; its one caller is `func_800BD594`). Nothing aims at
  these lists. So (1) one field, as Q-4a-12 (a) assumes: confirmed; (2)
  the lists are the scene's, not `core2/1EE4020.c`'s: T8's `TargetLists`
  and `Framework::targets` have no function in group 3 that owns them.
  Options: (a) the type is named `DrawLayer`, N25 becomes "the pass a
  marker's prop is drawn in: draw layer", T8's lists go to 4b's scene;
  (b) keep `TargetClass`. Recommended: (a). Assumed: the type keeps the
  interface plan's name `TargetClass` (a rename by search and replace);
  no `TargetLists`; the lists are reached by `SceneWorld::clear_draw_lists`
  and `add_to_draw_list`.
- **Q-g3-2. §5.4 gives group 3 functions that the mapping gives to other
  modules:** `func_80108F08` (`subsystems::combat`), `func_800EA05C`,
  `func_800EA068`, `func_800EA09C` (`world::manager`), `func_800EA370`,
  `func_800EA390`, `func_800EA398`, `func_800EA3A0`, `func_800EA45C`,
  `func_800EA51C` (`subsystems::physics`); and §4.1 gives group 3 the
  actor's `health` (+0x5C), which only `func_80108F08` touches. None is
  among the 197 functions of the group (the mapping is the authority).
  Options: (a) they stay with their modules (4b, 4d); until then the
  other groups reach them as up-calls with §5.4's signatures
  (`CombatWorld::apply_hit`, `SceneWorld::current_map` / `world_state`,
  `PhysicsWorld::record_carried_players` / `move_carried_players` /
  `clear_carry_slots`), and `health` is named with combat; (b) a further
  unit of group 3. Recommended: (a). Assumed: (a); not planned here.
- **Q-g3-3. `func_8010A654` clears.** §5.4 says "set it if `set` (never
  clears)"; the function stores 0 for a zero argument (assembly). Planned
  as `replace_prop_flag(world, actor, on) -> bool` (F23).
- **Q-g3-4. `func_8010D640` always gives a position** (the camera's when
  the player is not present or a cutscene runs), so §5.4's
  `player_position_if_sensed -> Option<Vec3>` cannot carry it. Planned as
  `player_or_camera_position_in_play(world) -> Vec3` (`player_sense.md`
  F38); group 1's two callers are affected.
- **Q-g3-5. `func_800F54E4` is the main player's slot** (`D_801354DC`),
  not the party's size: `PlayerWorld::main_player() -> PlayerSlot`
  instead of §5.1's `player_count`.
- **Q-g3-6. `kit::zone` tests territory bit 18,** not the word's top byte
  (assembly), contrary to §4.2 and §5.4's row. Named
  `keeps_environment_zone`; the constructor (group 2) sets it.
- **Q-g3-7 (stage F, C4). `HandlersTable` becomes a value.** Stage F left
  the handlers' form to group 3 (Q-F16). Planned: `MarkerHandlers<W>`
  (five `Option<fn>`, `Copy`) handed out by
  `HandlerWorld::marker_handlers(HandlersRef)`; `HandlersTable(u16)`,
  `markers::default_handlers` and `PendingFramework::marker_handlers` go;
  `markers::handlers` moves to `handlers.rs` with the new result;
  `Marker::custom_hits` becomes `Option<CustomHitsRef>`. This changes
  committed code of C4 (three items and their tests).
- **Q-g3-8. `func_801040A8` hands out the actor's skeleton** (the block
  behind marker +0x10, NULL for handle 0); it releases nothing (§5.4 calls
  it `release_skeleton`). And `func_800B2824` hands out the model's
  hit-volume section, which `kit::custom_hits` passes on to the collision
  (§5.1 plans it as `model_has_hit_volumes -> bool`). Group 1 owns both;
  `search_links.md` says what it needs of them.
- **Q-g3-9. Who holds the three core blocks only the kit uses.** §5.4
  (group 1's rows) makes `func_801015B0`, `func_801015BC`, `func_80104124`,
  `func_8010413C` fields of group 1's `Framework::body`; §4.5 puts the
  custom-hit cache and the scratch list into `Framework::kit`. Their only
  users are `kit::route`, `kit::custom_hits` and `kit::find`. Planned:
  `InteractionKitState` (§0.3) holds the route graphs and the cache; the
  scratch list is a returned `Vec` (`search_links.md`); the halfword
  `func_801015BC` clears (`D_80135A94`) has no reader and is not state.
  Group 1 declares nothing for the four.
- **Q-g3-10. `_gccubesearch_entrypoint_9` collects the node props of an
  id over all cubes** (it wraps entry point 7); it is not a nearest-prop
  search, and entry point 16 is the nearest-prop query. §5.1's names
  `nearest_prop` (9) and `props_near` (16) are swapped in meaning. Planned
  (the signatures §5.1 leaves to group 3): `props_with_id(id, limit) ->
  Vec<NodeProp>` (9), `props_with_ids(ids, limit)` (7),
  `first_prop_with_id(id, near)` (14); for 16, which no function of group
  3 calls: `nearest_prop(position: &Vec3, kind: i32, radius: u32) ->
  Option<(CubeRef, CubePropRef)>`.
- **Q-g3-11. `func_800DA544` takes the flag alone** and sets it; §5.1's
  `set_progress_flag(flag, on)` has a parameter the callee lacks (group 2
  fixes the method; `navigation.md` and `talk_control.md` call it with
  the flag).
- **Q-g3-12 (stage F, messages). Message arguments that are references.**
  The handlers' senders pass the other marker as the message's `i32`
  argument, the dialog's messages two halfwords, `kit::item_exchange` an
  actor id. Options: (a) `messages.rs` gets a pair `marker_argument(
  Option<MarkerId>) -> i32` (the slot plus one, 0 for none) and
  `argument_marker(i32) -> Option<MarkerId>`, used by every sender and
  handler; the adapters map the original's pointer to it; (b) a typed
  `MessageArgument` enum in the hook's signature (changes stage F's
  `MessageHook`). Recommended: (a) now. Assumed: (a).
- **Q-g3-13 (Q-4a-3). Two kit modules read the kind's own block.**
  `kit::route` reads its first three floats as a point when option 0x1000
  is set (`func_8080183C`); `kit::bounce` reads and writes its first eight
  floats (so the block is at least 0x20 bytes for that kind: for group
  2's question). Planned without interpreting `Actor::local`: the point
  is a parameter (`anchor: Option<&Vec3>`), the eight floats a kit struct
  (`Hop`) the kind embeds (§4.6).
- **Q-g3-14. Names of §5.4 that N20 forbids or the C contradicts:**
  `route_at_position` is planned as `assign_territory` (N20: not "route");
  `raise_prop_flag` as `replace_prop_flag` (Q-g3-3); `PlayerSense::state`
  as `present` (the halfword is the main player's presence);
  `player_within(centre, radius: u32)` is kept as fixed, though its five
  siblings take `i32` (the C converts through `s32`; recommended: `i32`
  for all six).
- **Q-g3-15. The model metrics are unsigned.** `kit::route`
  (`func_8080183C`), `kit::custom_hits` (3 and 5) and the push-out read
  +0x62 and +0x6A as `u16`; §4.1 types `model_radius` as `i16`. Group 1's
  field; group 3 converts through `u16`.
- **Q-g3-16. `EngineWorld`'s new accessors** (`frame_time`,
  `frame_counter`, `input`, `rumble_mut`) are needed by more than one
  group; the names are group 3's proposal, to be made one with groups 1
  and 2.

---

## 1. Summary

The unit ports three small parts of the framework's core: how a marker's
collision handlers are reached and called (`core2/1EC3810.c`'s three
functions, the four message senders that stand in the standard handler
tables), the accessors over an actor, its marker and the marker's prop
that 190 kinds call (`collidable`, the prop's flag, the collision scale,
the ignored hit sources, the draw classes and mode), and the actor's side
of drawing (the kind's draw hook, its two empty forms, the fill of the
scene's draw lists).

Shape: `handlers.rs` (the table type, the dispatch, the senders),
`draw.rs` (the draw hook and the fill), and one-line methods on stage F's
types in their own files. No state of its own.

## 2. Contract (ids C…)

Stop points and wraps are "none" unless a row says otherwise: the unit has
one float conversion (C19) and one shift (C25). No function draws random
numbers or writes a display list (the draw hooks pass the list on).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values; argument domain | Adapter; not observable |
|---|---|---|---|---|---|
| C1 | `func_800EB15C`, 2 callers in the TU | marker +0x18 (word bit 0 = `actor_slot` bit 0, the mute), +0x24 kind, `flags` bit 0 | `SessionWorld` (`func_800D3948`), then `main_player`, `can_interact` only if it answered 0; then `Actors::of_marker`, `kind_has(actor, KindFlag::CONTACTS_WHILE_BUSY)` only if both answered 0 and the marker has an actor | result 0/1 | – |
| C2 | `func_800EB210`; `1E67DA0`, `1EE27C0` (3), `su/freezy` | C1's | C1, then `handlers` (the getter), then the hook of the slot if present, with (marker, other) | `slot` any `int`: 0, 1, 2 call, others nothing [O2]; the hook's result is dropped | hooks are I19 callbacks |
| C3 | `func_800EB2DC`; `gl/hittableDll`, `su/freezy` | C1's, `packed.collidable` | C1; if collidable: `handlers`, the hit hook if present with (marker, attacker, hit) | the original's test `marker == 0` after the getter never holds | – |
| C4 | `func_80109F18`, `func_80109F40`, `func_80109F68`: entries of the standard tables (`D_801245D0`, `D_801245E4`, `D_801245F8`) | – | `send_to_marker(marker, TOUCHED / STRUCK / SHOT, argument)` | the reply is returned as it is; the argument is the other marker (Q-g3-12) | the original's argument is a pointer |
| C5 | `func_80109F90`: the fifth entry of `D_801245E4` | – | `send_to_marker(marker, HIT_QUERY, argument)` | the reply is the answer: 0 refuses the hit; -1 (an actor that takes no messages) accepts it | – |
| C6 | `func_80109FB8`; registered by `ch/statuebossbits` as the collision's on-hit callback | the hit marker's actor +0x3C | `Actors::of_marker` | the stored word is a marker (the caller's data) | – |
| C7 | `func_80109FE8`, 42 calls in 8 kinds, constants 0 and 1 | marker +0x1B bit 0 | – | the parameter is only tested [O1]; **a non-zero argument clears the bit** | – |
| C8 | `func_80109EE0`; one caller (`func_8010D6E0`, mask 1) | actor +0x66 | – | returns the masked halfword | – |
| C9 | `func_80109EEC`, 17 kinds, constants | writes +0x66 | – | stores the low 16 bits of any `int` | – |
| C10 | `func_80109EF4`, `func_80109F08`, 2 and 5 kinds | +0x66 | – | masks: low 16 bits | – |
| C11 | `func_8010A3E8`, 23 kinds and the constructor (1.0) | writes +0x92 | – | **Stop:** the conversion of `256 · scale` to an integer, before the store (nothing is stored on a stop). **Wrap:** the store keeps the low 16 bits | spec: `scale` in ±100, specials ±127.99, 128.0 (wraps), ±8388608 (2^31 / 256, stops) |
| C12 | `func_8010A40C`; 4 TUs | +0x92 | – | `i16` to float times 1/256 | – |
| C13 | `func_8010A610`; `ch/eel` | marker +0x28 bit 9 | – | 0/1 | – |
| C14 | `func_8010A5B0` (19 refs), `func_8010A570` (192), `func_8010A590` (88) | reads then writes bit 9 | C13 | returns the old bit; `set` only tested | – |
| C15 | `func_8010A624` (40), `func_8010A63C` (35) | the prop's flags bit 3 (marker +0x00 → prop +0x0A) | `cube_prop_mut` | – | the prop is an object of the case (stage F's pattern) |
| C16 | `func_8010A654` (19) | bit 3 | `cube_prop_mut` | returns the old bit; sets **or clears** (Q-g3-3) | – |
| C17 | `func_8010A698` (7) | bit 3 | `cube_prop` | 0/1 | – |
| C18 | `func_8010A730`, 89 refs: the draw hook of kinds that draw nothing | – | – | – | – |
| C19 | `func_8010A73C`, draw hook of 7 kinds, one direct call | – | group 1's `model_of(marker)`; its result is dropped | [D]: no result is used | – |
| C20 | `func_8010A764`; 3 kinds draw a linked actor from their own draw | – | `actor_info`, the draw hook (no NULL test: panics on `None`, A4) | – | the hook is an I19 callback |
| C21 | `func_8010A79C`; `func_800EC7D4` (stage F's `markers::draw_actor`) | activity bit 15, lifecycle bits 17 and 16 | C20's two, only if activated, not marked for deletion and visible (tested in this order) | – | – |
| C22 | `func_8010A800`, 66 refs: the constructor (classes 0 to 3) and kinds (constants up to 6) | marker +0x2A (bits 8..1 of +0x28) | – | **Wrap:** `1 << class` in 16 bits, then doubled and masked: a class of 8 to 15 stores an empty mask; the shift count is taken modulo 32 | spec: class 0..7, specials 8, 15, 16, 32, 255 |
| C23 | `func_8010A828`, 29 refs, constants and a saved mask | as C22 | – | keeps the low eight bits of the argument | – |
| C24 | `func_8010A848`; `ch/freezy` | bits 8..1 | – | the eight bits | – |
| C25 | `func_8010A85C`, 22 refs in 6 kinds, constants 0 to 2 | actor +0x77 low nibble (behaviour bits 3..0) | – | keeps the low four bits of the argument; [D] no result | – |
| C26 | `func_8010A874`; `func_800BD594` (the cube grid's draw collection, for a section with flag 0x200) | each actor's marker (+0x14 model, +0x28, +0x00 prop), lifecycle bit 16, presentation 31..24 | `clear_draw_lists`, `camera_grid_position`; then per actor from the last to the first (`Actors::last` / `previous`): `kit::zone`'s `environment_zone_flag` only for an actor with a zone; `add_to_draw_list(prop, layer, &reference)` per set bit, layers ascending 0..6 | the parameter is unused (the decompilation reuses it as the loop's variable) | the reference point is passed to the stub by pointer: one object for all calls of a case |

Exceptions: none to O6 or O7. C11 is the only stop point; its store lies
after the conversion, so the natural form (convert, then store) is the
original's order.

## 3. State (ids T…)

None of its own. Initialised data of the TUs' framework part: the three
standard handler tables `D_801245D0`, `D_801245E4`, `D_801245F8` are
tables of function pointers (R-4.3), not ROM content; they and their
three getters (`func_80108ED0`, `func_80108EDC`, `func_80108EE8`) belong to
`subsystems::combat` by the mapping. Their entries are this unit's four
senders (C4, C5) and `func_80108F08`; the unit that ports the getters
writes them as three `MarkerHandlers` constants.

## 4. Types (ids T…)

```rust
// handlers.rs
/// T10 of the interface plan, renamed (P1-14, Q-4dL9-1): 4d's `HitMatch`,
/// entry 4's result [O2: newtype; the value indexes combat's hit table].
pub struct HitMatch(pub i32);

/// T1. Which contact hook a contact goes to [O2: any int arrives, 0..2 act].
pub struct ContactSlot(pub i32);
impl ContactSlot { pub const TOUCH: Self = Self(0); pub const STRIKE: Self = Self(1); pub const SHOT: Self = Self(2); }

pub type ContactHook<W> = fn(&mut W, MarkerId, Option<MarkerId>) -> i32;
pub type HitHook<W> = fn(&mut W, MarkerId, Option<MarkerId>, HitMatch);

/// T2. A handler table, 0x14 bytes: five hooks. `Copy`; `Default` is the
/// framework's empty table (`D_80123540`).
pub struct MarkerHandlers<W> {
    pub contact: [Option<ContactHook<W>>; 3], // +0x00, +0x04, +0x08
    pub hit: Option<HitHook<W>>,              // +0x0C
    pub accepts_hit: Option<ContactHook<W>>,  // +0x10
}

/// T3 (`world.rs`).
pub trait HandlerWorld: ActorWorld {
    fn marker_handlers(&mut self, getter: HandlersRef) -> MarkerHandlers<Self>;
    fn custom_hits(&mut self, table: CustomHitsRef) -> CustomHits<Self>; // search_links.md
}
// P2-12 (Q-4c4-18): `HandlersRef::PLAYER`, the player's table, a constant of
// stage F's `HandlersRef` beside `DEFAULT`; 4c-4 registers it through the
// registry `marker_handlers` reads.

// subsystems/combat.rs (P4-01, Q-4dL9-2): the subsystem's state, a field of
// the concrete `World`; `HitTable` is 4d L9's.
pub struct Combat { pub hit_table: HitTable }

// markers.rs (beside MarkerPacked)
/// T4 (T8's class of the interface plan; Q-g3-1).
pub struct TargetClass(pub u8);
impl TargetClass { pub const COUNT: usize = 7; }
/// T5. Bits 8..1 of the marker's word +0x28: eight bits stored, seven read.
pub struct TargetClassMask(pub u8);
impl TargetClassMask {
    pub fn only(class: TargetClass) -> Self;           // C22's wrap
    pub fn contains(self, class: TargetClass) -> bool;
    pub fn classes(self) -> impl Iterator<Item = TargetClass>; // ascending, 0..6
}

// draw.rs; the field is `ActorInfo::draw: Option<DrawHook<W>>` (+0x14, §4.4's `unknown_14`)
pub type DrawHook<W> = fn(&mut W, ActorIndex, &mut DisplayList);
```

Fields and placeholders this unit names (L1), each with the adapter's
`model` in the same step:

| Where | Field | Type | Rule |
|---|---|---|---|
| `Actor` +0x3C (`unknown_3c`) | `target` | `Option<MarkerId>` | O4: one test (non-NULL, `kit::find`); the marker another actor made this actor's target (C6, `kit::find` 7 and 10) |
| `Actor` +0x92 (`unknown_92`) | `collision_scale` | `i16` | O1-like: 8.8 fixed point, read and written through F11, F12 |
| `Marker` +0x1A bit 0 | `Marker::handlers_muted()`, `set_handlers_muted(bool)` | view of `actor_slot` | the bit stays in the halfword [O3] |
| `Marker` +0x0C | `custom_hits` | `Option<CustomHitsRef>` | `search_links.md` |
| `MarkerPacked` bits 8..1 | `target_classes()`, `set_target_classes(TargetClassMask)` | view | – |
| `MarkerPacked` bit 9 | `collidable` (stage F's provisional name) | – | **confirmed**: the hit dispatch (C3) asks for it, `func_8010A570` / `590` are its setters |
| `CubePropFlags` bit 3 | group 2's view; this plan writes `solid()` / `set_solid(bool)` | – | Q-g3-17 |
| `ActorInfo` +0x14 | `draw` | `Option<DrawHook<W>>` | A4 |
| `KindFlag` | `CONTACTS_WHILE_BUSY` (the selector C1 passes: bit 27 of the second word) | const | R-bit |
| `Message` | `TOUCHED`, `STRUCK`, `SHOT`, `HIT_QUERY` (the four ids C4 and C5 send) | consts in `impl Message` | N33; Q-g3-18 |

Catalogue entries (`mapping/types.toml`): `MarkerHandlers` (origin
`D_80123540` and the tables of `core2/1EE27C0.c`; aliases `local_info`,
`Handler1099D0`, `O_EB2DC`, `HandlerEA_*`), `ContactSlot`, `HitMatch`,
`TargetClass`, `TargetClassMask` (alias `ObjectEB5E0.layer_mask`),
`DrawHook` (alias `ActorData.unk14_func`).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800EC3C4` (stage F's, re-signed) | `handlers::handlers<W: HandlerWorld>(world, marker: MarkerId) -> MarkerHandlers<W>` | moved | – | fixed |
| F2 | `func_800EB15C` | `handlers_enabled<W>(world, marker: MarkerId) -> bool` | ported | C1 | fixed |
| F3 | `func_800EB210` | `dispatch_contact<W>(world, marker: MarkerId, other: Option<MarkerId>, slot: ContactSlot)` | ported | C2 | fixed |
| F4 | `func_800EB2DC` | `dispatch_hit<W>(world, marker: MarkerId, attacker: Option<MarkerId>, hit: HitMatch)` | ported | C3 | fixed |
| F5 | `func_80109EE0` | `LifecycleFlags::ignored_hit_sources_among(self, sources: u32) -> u32` | ported | C8 | fixed |
| F6 | `func_80109EEC` | `LifecycleFlags::set_ignored_hit_sources(&mut self, sources: u32)` | ported | C9 | fixed |
| F7 | `func_80109EF4` | `LifecycleFlags::heed_hit_sources(&mut self, sources: u32)` | ported | C10 | fixed |
| F8 | `func_80109F08` | `LifecycleFlags::ignore_hit_sources(&mut self, sources: u32)` | ported | C10 | fixed |
| F9 | `func_80109F18`, `func_80109F40`, `func_80109F68` | `report_touch`, `report_strike`, `report_shot`: each `fn<W: ActorWorld>(world, marker: MarkerId, other: Option<MarkerId>) -> i32` | ported (copies that differ in the message; three items, since each is a hook value) | C4 | fixed |
| F10 | `func_80109F90` | `ask_accepts_hit<W: ActorWorld>(world, marker: MarkerId, other: Option<MarkerId>) -> i32` | ported | C5 | fixed |
| F11 | `func_8010A3E8` | `Actor::set_collision_scale(&mut self, scale: f32)` | ported | C11 | fixed (§5.4) |
| F12 | `func_8010A40C` | `Actor::collision_scale(&self) -> f32` | ported | C12 | fixed (§5.4) |
| F13 | `func_80109FB8` | `set_target_of(framework: &mut Framework, target: Option<MarkerId>, marker: MarkerId)` | ported | C6 | fixed |
| F14 | `func_80109FE8` | `set_handlers_enabled(framework: &mut Framework, actor: ActorIndex, enabled: bool)` | ported | C7 | fixed |
| F15 | `func_8010A610` | `is_collidable(framework: &Framework, actor: ActorIndex) -> bool` | ported | C13 | fixed |
| F16 | `func_8010A5B0`, `func_8010A570`, `func_8010A590` | `set_collidable<W: ActorWorld>(world, actor: ActorIndex, on: bool) -> bool` | merged (the two wrappers are the two values; three aliases) | C14 | fixed (§5.4) |
| F17 | `func_8010A63C` | `set_prop_flag<W>(world, actor: ActorIndex)` | ported | C15 | fixed (§5.4) |
| F18 | `func_8010A624` | `clear_prop_flag<W>(world, actor: ActorIndex)` | ported | C15 | fixed |
| F19 | `func_8010A654` | `replace_prop_flag<W>(world, actor: ActorIndex, on: bool) -> bool` | ported | C16 | fixed (Q-g3-3) |
| F20 | `func_8010A698` | `prop_flag<W>(world: &W, actor: ActorIndex) -> bool` | ported | C17 | fixed (§5.4) |
| F21 | `func_8010A730` | `draw_nothing<W>(world, actor: ActorIndex, list: &mut DisplayList)` | ported (empty) | C18 | fixed |
| F22 | `func_8010A73C` | `draw_nothing_with_model<W>(world, actor: ActorIndex, list: &mut DisplayList)` | ported | C19 | fixed |
| F23 | `func_8010A764` | `draw_with_kind<W: ActorWorld>(world, actor: ActorIndex, list: &mut DisplayList)` | ported | C20 | fixed |
| F24 | `func_8010A79C` | `draw_actor<W: ActorWorld>(world, actor: ActorIndex, list: &mut DisplayList)`; replaces `PendingFramework::draw_actor` | ported | C21 | fixed |
| F25 | `func_8010A800` | `set_target_class(framework: &mut Framework, actor: ActorIndex, class: TargetClass)` | ported | C22 | fixed (§5.4) |
| F26 | `func_8010A828` | `set_target_classes(framework: &mut Framework, actor: ActorIndex, classes: TargetClassMask)` | ported | C23 | fixed |
| F27 | `func_8010A848` | `target_classes(framework: &Framework, actor: ActorIndex) -> TargetClassMask` | ported | C24 | fixed |
| F28 | `func_8010A85C` | `BehaviourFlags::set_draw_mode(&mut self, mode: i32)` | ported | C25 | fixed |
| F29 | `func_8010A874` | `collect_actors_for_draw<W: ActorWorld + SceneWorld + CameraWorld>(world)` | ported | C26 | fixed |

32 originals: 29 ported items (F9 is three, F16 merges three), none
deferred or dropped. One-line contracts are the rows of §2. The
prop-flag functions take `W: ActorWorld + PendingFramework` until group
2's props are ported (`cube_prop`, `cube_prop_mut`), then `ActorWorld`.
F2's bounds: `ActorWorld + PlayerWorld + SessionWorld` and what group 1's
`kind_has` asks for.

Parameters that keep the original's integer [O5]: the hit sources (F5 to
F8: a mask whose bits the callers combine; no caller is shown to stay in
a named set), `mode` of F28 (group 1 owns the draw mode's type and may
narrow it).

## 6. The cut

- `handlers.rs`: T1 to T3, F1 to F4, F9, F10, F13, F14: everything about
  a marker's handlers; F13 is there because its one use is the
  collision's on-hit callback.
- `draw.rs`: `DrawHook`, F21 to F24, F29.
- `flags.rs`: F5 to F8, F28 and the views of §0.1. `array.rs`: F11, F12,
  `target`. `markers.rs`: T4, T5, the views, F15, F16, F25 to F27 (free
  functions over the actor's marker, beside stage F's). `props.rs`
  (group 2's file): F17 to F20 live in `markers.rs` until group 2 takes
  the prop over, since they go through the marker.
- No function is over 40 lines. The three senders share a private
  `send_contact(world, marker, message, other) -> i32` (preferred).
- F17 to F20 share "the prop of the actor's marker"; one private helper
  `prop_of(world, actor) -> CubePropRef` (preferred; panics without a
  marker or prop, where the original reads through NULL).

## 7. Idioms

- F29's loop is the original's reverse cursor (`Actors::last`, `previous`)
  with the index looked up again after each up-call; the inner loop is
  `mask.classes()`, ascending, seven at most.
- F3: a `match` on `slot.0` with the three arms and `_ => {}` is the
  original's switch without a default; write it as
  `ContactSlot::hook_index(self) -> Option<usize>` so that the "other
  values do nothing" is said once [O2].
- F14: the parameter's sense is inverted against the original's
  (`enabled = clear_flag != 0`); the adapter passes it through.

## 8. Names (ids N…)

| Original | Name | |
|---|---|---|
| marker +0x1A bit 0 | handlers **muted** | what C1 tests first |
| actor +0x66 | **ignored hit sources** (bit n-1 for the collision's source n, `func_800CB854`) | Q-g3-19 |
| marker +0x28 bit 9 | **collidable** | confirmed |
| prop bit 3 | **solid** (provisional, group 2) | Q-g3-17 |
| table slots 0, 1, 2 | **touch**, **strike**, **shot** | Q-g3-18 |
| table +0x0C, +0x10 | **hit**, **accepts hit** | N24 |
| actor +0x3C | **target** | – |
| actor +0x92 | **collision scale** | §4.1 |
| descriptor +0x14 | **draw** hook | N19 |
| `func_8010A874` | collect actors for draw | Q-g3-1 |

## 9. For the specification and the adapter

- State: none. Objects: the actor array and markers as stage F's specs
  build them; each marker with a prop for C15 to C17 and C26.
- C1: the stubs `func_800D3948` (`random_bool`), `func_800F54E4` (a slot 0
  to 7), `func_800F6774` (`random_bool`), `func_80102F74` (`random_bool`
  with the selector compared); cases with the mute bit set, kind 0, and
  a marker without an actor.
- C2, C3: the getter a callback that hands out a table object whose five
  fields are nullable callbacks; `slot` specials -1, 3; C3 with
  collidable clear.
- C11: the values of its row. C22: the values of its row.
- C26: actors with model id 0, bit 16 clear, zone 0 and non-zero (the
  zone stub `_glzone_entrypoint_4` returning 0 and non-zero), masks 0,
  0xFF, 0x80 (stored, never read).
- F5 to F8: the halfword with all 16 bits random; masks above 0xFFFF.
- Unit tests: `TargetClassMask::only` for 0 to 40; `MarkerHandlers`
  default is all `None`.
- Stage F's specifications change with F1 and F24: `markers.toml`'s
  entries of `func_800EC3C4` and `func_800EC7D4` run the ports (`allow`),
  the getter's table becomes an object with hook fields.

## 10. Considered and rejected

- **`enum ContactSlot { Touch, Strike, Shot }`:** the slot comes from the
  hit table's data in `func_80108F08` and the switch ignores other
  values [O2].
- **A trait `CollisionHandler` instead of the table** (the mapping's
  note): the hooks are tested for NULL one by one, and the standard
  tables differ only in which are present; `Option<fn>` says that (A4).
- **`bool` fields for collidable, the mute and the prop flag:** they are
  bits of packed words other modules own [O3].
- **`f32` for the collision scale** (the mapping's note): the store
  truncates to 8.8 and wraps; the oracle compares the halfword [O1].
- **`Option<TargetClass>` or a `bitflags` type for the mask:** eight bits
  are stored and returned as a number (`ch/freezy` saves and restores
  it) [O1].
- **A `TargetLists` state in the framework:** Q-g3-1.

- **`HitKind(i32)`** beside 4d's `HitMatch(i32)` for the same word: one
  type, `HitMatch` (P1-14, Q-4dL9-1).

## 11. Open questions

Against the interface plan and stage F: Q-g3-1, 2, 3, 7, 12 (§0.4).

- **Q-g3-17. The prop's bit 3.** Group 2 names it. The section helper
  clears it for an unloaded section and sets it for a loaded one, beside
  `collidable`; the freeze saves and restores it. Assumed: `solid`.
  Blocks only the names of F17 to F20's doc.
- **Q-g3-18. What the three contact slots and their messages mean.**
  Kinds comment message 0x3E as "collected", 0x3F as "Bill Drill hit",
  0x40 as "egg hit" or "hit by egg or attack"; `func_80108F08` uses the
  index of the health counter it lowered as the slot. Options: (a)
  touch / strike / shot, as planned; (b) names from the three health
  counters once combat is planned. Recommended: (a) now, checked when
  `subsystems::combat` is planned.
- **Q-g3-19. The halfword +0x66.** The area queries skip an actor whose
  halfword has the bit of the collision's current source
  (`func_800CB854`); the push-out reads bit 0 for a player that
  `func_800F682C` accepts. Assumed: "ignored hit sources". The meaning of
  the single bits (kinds store 0x40, 0x44, 0x10, 1) is wave 5's.
- **Q-g3-20. Lifecycle bits 23 and 22** (`kit::item_exchange` waits while
  either is set on the carried item): the names `hand_over_pending` and
  `hand_over_started` are from that one use; their writers are not in 4a.

## 12. Checks

- [x] The C of every function read in full; each of the 32 appears once
      in §5.
- [x] Contract complete; stop points and wraps named (C11, C22), the
      rest "none" (checked: no other conversion, division or shift by a
      variable).
- [x] Thresholds: none in this unit (C11's and C22's values are in §2).
- [x] Pointers into tables: `HandlersRef`, `CustomHitsRef` [O14]; the
      draw lists by up-call.
- [x] Closed sets, flags, sentinels cite O1, O2, O4, O5.
- [x] No `&mut` output.
- [x] No duplicate type: grepped the crates for `Handlers`, `HitKind`,
      `TargetClass`, `DrawHook`, `Layer`; `types.toml` for `Marker`
      (through `scratch/ty.py`): none exists but stage F's provisional
      `HandlersTable`, which T2 replaces.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] No positional name; §8 covers the symbols. Names with a question:
      Q-g3-17 to 20.
- [x] No values of initialised data, no body, no quoted C. Message ids
      and masks are literals of the code.
- [x] Declarations compile (`workers/p4a/g3`, `handlers.rs`,
      `marker_options.rs`, `draw_layers.rs`).
- [ ] Not checked: the bit numbers of `func_8010A800`, `func_8010A828`,
      `func_8010A848`, `func_8010A85C`, `func_8010A874` and of the +0x66
      accessors against the assembly (from the decompilation's
      arithmetic, which is explicit there); the callers' argument values
      beyond the first few call sites of each function.
