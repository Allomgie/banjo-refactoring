# Plan: `actors::framework::{spawn, respawn, population, deferred}` (from `core2/1EE1510.c`, `core2/1EE06E0.c`, `core2/1E7F4D0.c`, `ch/bad/dieDll.c`, `ch/bad/diesetup.c`, decomp `dd255b2`)

> **PROGRESS NOTE (group 2; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P2-09 (`set_bounce_angle`,
>   `bounce_is_fresh`, `spawn_bouncing`'s `angle`), P2-13 (`map_record`,
>   `map_level` typed), P4-01 (the local block's `velocity` and `gravity`
>   views; the deferred queue's timing confirmed; `CubeProp`'s and
>   `NodeProp`'s views in `props.md`), P4-05 (L1's `prop_ends`,
>   `prop_selector` map onto `props.md`'s views), P4-08; Q-4dL7-10.
>   Open: none of the catalog's. `cargo check` clean.
> - **State (2026-11-15):** all four plans of the group are written:
>   this file, `props.md`, `registry.md`, `autospawn_snapshot.md`. The
>   declarations are in `workers/p4a/g2/src` and `cargo check` is clean.
> - **Read in full:** the two briefs, the planner brief,
>   `PLANNER_GROUPS_4A.md`, `INTERFACE.md`, `STAGE_F_RECORD.md`; the C of
>   every function of the 14 TU parts (of `ge/markersDll.c` the two
>   functions; the rest of the file is its table); the mapping entries of
>   the 14 parts; of the snapshot `framework/{array, kind, flags,
>   components, props, world}.rs` whole and `markers.rs` (types, the
>   cube-entry functions); `bt_core::collections` (`RunPool`, `RunHandle`,
>   `FreeListPool`); PORTING_GUIDE §3, §6.1 to §6.8, §7, §8; ARCHITECTURE
>   §4.3 and the decision log; VERIFICATION §3 from "State" to I19;
>   REVIEW_CRITERIA §4, §5.
> - **Read of callers and callees outside the group:** the heads or bodies
>   of about 60 callees (to place each on a trait, `g2/where.py`), the
>   readers of the cube props' bits (`1EC3810`, `1EA6B20`, `1EED8E0`,
>   `1EE27C0`, `gs/propprop.c`), the uses of actor +0x14, +0x34, +0x3C in
>   all TUs (grep), `gc/cubeDll.c` (the loader that calls the props).
> - **Not read / not checked:** VERIFICATION §4 beyond its headings; the
>   assembly of the [D] functions (their results are argued from the C's
>   form); the other groups' plans (they held only progress notes while
>   this was written), so every name of group 1 and 3 used here is an
>   assumption, listed in §8.3.
> - **Scripts left in `workers/p4a/g2`:** `mapent.py <TU…>` (whole mapping
>   entries), `where.py <maxlines> <symbol…>` (definition, mapping module,
>   status and port alias of a callee), `tydef.py <path:Type…>` (a typedef
>   of a TU).

Shared by the group's four plans, written once here: the vocabulary and
the assumed names (§8), the group's open questions (§11, ids `Q-g2-n`),
the additions to the world traits (§5.4).

## 1. Summary

The unit brings actors into the world and back: the constructor that
makes an actor from a kind's descriptor (`construct_actor`), the spawn by
actor id through the kind's spawn hook and its variants, the respawn
records with their five-state machine, the queue of calls deferred to
after the actor loop, and the hooks of a map's start, frame end and end.

Shape: four files. `spawn.rs` holds free functions over `&mut W` (every
one makes an up-call or calls a hook). `respawn.rs` holds the pool
`RespawnRecords` (a field of `Framework`) with the functions that only
touch the pool and an actor as methods, and the state machine as free
functions cut into one helper per transition. `deferred.rs` holds
`DeferredCalls<W>` behind `DeferredWorld` (R-generic). `population.rs`
holds the lifecycle functions, which are sequences of calls.

## 2. Contract (ids C…)

"Calls" names stubs and up-calls in order; functions of this crate that
run for real (`allow`) are in *italics*. "kind_info" is the logged getter
of the actor's kind (`kind::actor_info`). Where a column would say "none"
for every row of a block it is stated once above the block.

### 2.1 `core2/1EE1510.c` (22)

Wraps, unless a row says otherwise: none.

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `func_80107C20`, one user (the constructor stores its address) | – | – | none | – | – | maps the returned table `D_80124580` to `HandlersTable::ACTOR` | – |
| C2 | `func_80107C2C`, the spawn hook of about 440 kinds, called directly by a few | the new actor (every field of §3 T1), its marker, the cube prop's bit 3 | `func_80106668` *push*, `func_80100074` ×2, `func_800D738C` (only with a model), `func_800EBED4` *create* with its callees, `func_800EC340/360/368`, `subaddieDll_1` (flag 1), `func_8010A800` (1 to 3 times), `func_8010A63C`, `func_80108658` (C10), `func_800F31FC`, `func_80102424`, `func_80103930`, `func_8010A3E8`, `func_80106E88` (C24), `func_80104F2C`, `func_800BEC1C`, `subaddiezone_0` | none of its own (the position is integers); the callees' | `yaw` any `int`; the state and the actor id are stored into 6 and 12 bits (masked); the kind flags are tested by mask | all kinds; flags words fully random; with and without placement | the getter and descriptor as I19/I17 objects; the marker's handlers getter as `HandlersRef` | the stores of zero into the zeroed new actor (+0x34, the draw mode) |
| C3 | `func_80108454`, 3 callers | – | C19 | none | – | as C19 | – | the result [D]: the callee's |
| C4 | `func_80108474`, 37 callers; `func_80108528`, 58 callers | 474: –; 528: rewrites the caller's actor pointer from its marker | `func_800EE904`, C19 | the position's conversion, before anything | – | positions inside and outside the `i32` range | 528: writes the caller's reference back as the actor its marker names (unchanged) | 528's re-read of the caller's actor |
| C5 | `func_801084B0`, 41 callers | the caller's actor: position, yaw, marker | `func_800EE904`, C19 | the position's conversion, then the yaw's truncation; both before the spawn | – | as C4, yaw NaN and out of range | as C4 | as C4 |
| C6 | `func_8010856C`, 2 callers | the new actor's pitch | `func_800EE904`, C22 | the position's conversion, the yaw's truncation (`params[1]`) | – | – | reads the two floats behind `params` | a spawn that fails: the original stores through NULL |
| C7 | `func_801085CC`, 3 callers | – | C19 | none | – | – | – | – |
| C8 | `func_80108618`, no caller | the actor's delete mark | `func_800DA298`, `func_800FFAB0` | none | the flag as it comes | – | – | – |
| C9 | – | | | | | | | |
| C10 | `func_80108658`, the constructor, C11, C12 and 2 kinds | territory bits 21, 24, 3; behaviour bits 25, 6; presentation bits 7..6; components bit 15 | `func_8010381C` (when the mode is not 0 and the resources are acquired) | none | the two flag words as masks; the placement's bits | flags: the three mode bits in all combinations, with and without `0x80010000` / `0x80080000` (both bits of each needed) | – | – |
| C11 | `func_801088A8`, 3 kinds | as C10 | `func_800BF8E4`, then C10 | none | – | – | – | – |
| C12 | `func_80108944`, 10 kinds (often both arguments the same actor) | source: C10's fields, presentation bit 1; destination: bit 1, the tint, C10's | `subaddiefade_9`, `subaddiefade_11` (only with bit 1), C10 | none | – | same and different actors | – | – |
| C13 | `func_80108A30`, 6 kinds | the queue | *push* (six words) | none | the position and the yaw as words | Q-g2-5 | the hook as `func_80108A8C` | – |
| C14 | `func_80108A8C`, the hook of C13 | the new actor's yaw (+0x48), behaviour bits 15..7 | C4 | the yaw's truncation, before the spawn | the four words as floats; the last word's low nine bits | words of any bits | – | – |
| C15 | `func_80108B04`, 86 kinds; `func_80108BD4`, 3 kinds | the queue | *push* (three words: the actor's marker, the argument, the marker's number) | none | – | – | the hooks as `func_80108B44` / `func_80108B8C` | – |
| C16 | `func_80108B44`, `func_80108B8C`, the hooks of C15 | the marker's number, has-actor bit and index | `func_801069A4`, `func_8010114C` (message 0x3D / 0x59) | none | the number compared as an `int` | marker with the same and another number; with and without an actor | the marker word as a marker of the case | – |
| C17 | `func_80108C14`, the map's start (C40) | every actor's delete mark | per actor, last to first: kind_info, `func_800DA298` (only for a flag not 0), `func_800FFAB0`, `func_800819B4` (not ported, R-3.6) | none | the flag's 16 bits | descriptors with flag 0 and not 0; the stub true and false | – | – |
| C19 | `func_80108C90`, the spawn of everything | – | `gemarkersDll_0`, the getter, the descriptor's spawn hook | none | the argument word | ids with and without a kind | the getter the registry's stub hands out, as a `KindRef` | a kind without a spawn hook (the original calls through NULL: the port panics) |
| C20 | `func_80108CF4`, C22 only | node props | `gccubesearch_17` (NULL cube output) once per link | none | the placement numbers (11 bits) | chains of 0 to 3 links, with and without the pass-on bit, ending at 0 | the nodes the stub returns as `NodePropRef` | – |
| C22 | `func_80108DC0`, the props' loader and C6 | the new actor's behaviour bit 4; its path follower | C19, C20, `gspropctrl_9` or nothing, `glsplinefind_4` or `_2`, then for a path: `func_8010556C`, `func_800D7520`, `func_800C82CC` | none (integers to floats) | – | spawn fails / succeeds; node found or not; path -1, 0, positive | the follower object of the stub | – |

(C9, C18, C21: unused numbers.)

### 2.2 `core2/1EE06E0.c` (27)

| Id | Original | Reads / writes | Calls | Stop points | Raw values / wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C23 | `func_80106DF0`, `func_80106E18`, the manager | the pool | `freelist_new` / `freelist_free` (heap) | none | – | pool present and absent for the free | the pool as the served heap's block | – |
| C24 | `func_80106E88`, the constructor and the snapshot | the actor's record id | kind_info; C31 | C29's | – | descriptor with and without a table; placement number 0 and not 0 | – | – |
| C25 | `func_80106EE0`, the manager and the snapshot | the pool's slot, components bits 29..20 | `freelist_erase` | none | – | id 0 and not 0 | – | – |
| C26 | `func_80106F30`, 3 groups | – | – | none | the ten bits | – | the record as a reference into the pool | – |
| C27 | `func_80106F70`, the manager, per frame | the record | by state: C36 / fade 0 / C38 then `func_8010CAC0` / C37; then C28 | C28's | the state as stored (other values: nothing) | states -1 to 5 | – | an actor without a record: the original reads through NULL, the port panics |
| C28 | `func_80107070`, C27, `kit::fade`, kinds | the record's state; by state the fields of C33 to C35 | state 0: `func_80103110`; 1: `audioquick_2`, C32b, `func_80103110` (if not set), C35; 2: C32b, …, C35; 3: C32b, …, C33; 4: C32b, …, C34a, C34; then C32a | C33's and C34's | the state: compared with the stored `s16`, stored as its low 16 bits | states 0 to 4, each from each; O5: Q-g2-6 | – | a state above 4 (C32a reads past the table: the port panics) |
| C29 | `func_80107200`, C31 and 3 kinds | the record: home, territory, yaw, state, timer | `func_800EE940` | **O9:** the home's three conversions store one by one; then the territory; then the yaw's truncation; state and timer are stored last | the yaw: truncated, then its low 16 bits | position components at ±32767.x, yaw 32767.x and out of range | – | – |
| C30 | `func_801072A8` (10 users), `func_801072E4` (3), `func_80107B70` (1), `func_80107C00` (3 kinds) | – | `func_800EE88C` (B70) | none | – | with and without a record | – | – |
| C31 | `func_80107320`, C24 | the pool, the actor's id | `freelist_next`, `bzero`, C29 | C29's | **wrap:** the slot is stored into ten bits | – | – | a slot of 1024 or more |
| C32a | `func_801073AC` (with `func_80107388`) | – | kind_info, `func_80102424`, `func_8010108C` (message 0x8F) | none | the state indexes the table as it comes | – | the table as an object of the descriptor | – |
| C32b | `func_801073F8` (with `func_80107388`) | – | kind_info | none | the mask as it comes | masks 1, 2, 4 | – | – |
| C33 | `func_80107448`, C28 (state 3) | lifecycle 31, 30, 24, 16; territory 16; behaviour 24, 20; presentation 17..16; activity 12; health; the record's timer | C32b (3, 4), `func_8010A570`, `func_8010A624`, `func_80104580`, C34a | none | – | option 4 set and clear | – | – |
| C34a | `func_8010754C`, C33, C34, C28 | the actor's position, territory group and volume, yaw | `func_800EE88C`, `func_80103014` | `func_80103014`'s (the marker's place, Q-F14) | – | – | – | – |
| C34 | `func_801075E4`, C28 (state 4) | lifecycle 31, 30, 16; territory 16; behaviour 20; the collision filter; the record's timer and cursor | kind_info, C34a, C32b (3, 4), `subaddiefade_2`, C32b (4, 2), `audioquick_2` | none | – | options 4 and 2 set and clear; shadow scale 0 and not 0 | – | – |
| C35 | `func_80107750`, C28 (states 1, 2) | – | `subaddiefade_5`, `func_8010A570`, `func_8010A624` | none | – | – | – | – |
| C36 | `func_80107858`, C27 (state 1) | the record's cursor | C32b (state, 2), C39, `subaddiefade_0` | C39's | – | alpha 0, 1, 0xFF | – | – |
| C37 | `func_80107784`, C27 (state 4) | lifecycle 24; the record's timer | C32b, C39, `subaddiefade_0`, `func_800D90A4`, `func_80102F74` ×3, `func_8010A590`, `func_8010A63C` | C39's | – | alpha 0xFE, 0xFF; timer 0, one step, more | – | – |
| C38 | `func_801078AC`, C27 (state 3) | the record's timer | `func_800D90A4` | none | – | as C37 | – | – |
| C39 | `func_801078DC`, C36, C37 | the cursor (in and out) | `subaddievolume_0`, then with points: `func_80103F38`, `func_800B5BE4`, `func_800BABB8`, and per point the vector functions and `func_800BABB8` | the volume's and the script's | **wrap:** the cursor comes back as an `int` and is stored as `s16` | 0, 1 and 20 points | the two scripts and the emitter | – |
| C40a | `func_80107A80`, C33 | `D_8012762C` | – | none | the level byte minus 15 as an `int` | every level 0 to 0x20 | – | – |
| C41 | `func_80107BB0`, the manager | the factor | `gccubesearch_9`, `gspropmarker_3` | none | – | 0 and 1 props found | the node the stub hands out | – |
| C42 | `func_80106E50` | – | defragmentation | – | – | – | – | dropped (§6.6) |

### 2.3 `core2/1E7F4D0.c`, `ch/bad/dieDll.c`, `ch/bad/diesetup.c` (26)

Stop points and wraps: none in any row, except the hooks' own.

| Id | Original | Reads / writes | Calls | Raw values | Adapter | Not observable |
|---|---|---|---|---|---|---|
| C43 | `func_800A5BE0` with `chbaddieDll_0` | count 0, the spawn flag 1 | – | – | the block of `D_80127110` as the queue | – |
| C44 | `func_800A5C04` | the queue's storage | `heap_alloc` | – | the 0x2C0 bytes as 22 calls | the new block's bytes (zero in the port and in the served heap) |
| C45 | `func_800A5C28`, the world's set-up | – | `gccollectDll_4`, C46, `subaddietaxi_4`, `func_800EA05C`, `cosectionstor_4`, C17, `func_800FFB74`, `func_8001E204`, `func_800BDCDC` | – | – | – |
| C46 | `chbaddieDll_1` | count 0 | `func_800CB9B4`, `func_800BDD00`, `func_800FF390`, `func_8001E204`, then `func_800BDCB8`, `suautobaddies_0` | – | – | – |
| C47 | `func_800A5C94` | the spawn flag | `func_801002C0` | the flag byte, tested for zero | – | – |
| C48 | `func_800A5CC4` with `chbaddieDll_2` | storage, count | `subaddietaxi_3`, `func_800FF564`, `func_800CB9D8`, `heap_free` | – | – | – |
| C49 | `func_800A5CF0` | the spawn flag | – | stores the argument's low byte (O1) | – | – |
| C50 | `func_800A5CFC` | – | `func_800FF62C` | – | – | – |
| C51 | `func_800A5D1C`, every frame | – | with a count not 0: `func_8010D1E8`, C52; then `func_800FFB74` | – | – | – |
| C52 | `chbaddieDll_3` | count 0 afterwards | each queued hook, in order, with its words | a count outside 0 to 6: no call (O2) | the hooks as callbacks (I19) | calls queued by a hook during the flush run in the same flush |
| C53 | `func_80800000_chbaddiesetup`, `chbaddiesetup_0` to `_6` | the call at `count`, the count | `func_800A5D60` (the accessor, not ported as a call) | only the words passed are stored; the others keep their bytes (O10) | – | – |
| C54 | `chbaddiesetup_7`, `_8` | – | C4 / C3 | 8: the three words as integers | 7: the struct by value | – |
| C55 | `chbaddiesetup_9`, `_10` | – | `chbounce_2` (10 only), `chbounce_6` | – | – | – |
| C56 | `func_800A5D60`, `func_800A5D6C` | – | – | – | – | the accessor is `DeferredWorld`; the defragmentation is dropped |

### 2.4 Exceptions and rules

- **X1 (O7, O9), `record_home` (C29).** The original converts and stores
  the home position one component at a time, then the territory, then
  truncates the yaw, and only then clears the state and the timer. The
  port keeps that order: `bt_core::math::vec3::float_to_short` into the
  record (not into a local), the territory, the yaw's conversion
  (`truncate_to_i32`), its store, state, timer. Stopping inputs: a
  position whose `y` does not fit an `i32` (the record then holds the new
  `x`); a yaw of NaN (the record holds the new home and territory, the old
  state and timer).
- **X2 (O6), `emit_burst` (C39).** The burst's cursor is read from the
  record into a local `i32`, passed as `&mut` to group 1's
  `surface_points` (interface plan §5.4: the in-out cursor) and stored
  back before the first particle call. No other `&mut` output in the unit:
  `home_of` returns `Option<Vec3>`, `position_and_radius` a pair.
- **X3 (O4).** A respawn record's absence has one test (the id's ten bits
  are 0): `Option`. A descriptor's removal flag has one test (0):
  `Option<GameFlag>`. A path index keeps its integer: the original tests
  `>= 0` and the up-call returns the value as it is.
- **X4 (O13).** `progress_flag`, `population_suppressed`,
  `in_special_sequence` return `bool`; `map_light_state` and
  `special_sequence` keep the integer (compared with 1 and with 0).
- **X5 (O2).** `RespawnState(i16)`; `DeferredCall::count` stays the `i32`
  (a flush ignores other values).
- **X6 (O1).** `Population::spawn_after_load` is the byte the setter
  stores, read through `spawns_after_load()`.

## 3. State (ids T…)

| Id | Original | Class | Becomes |
|---|---|---|---|
| T20 | `D_80136F00` (the pool; NULL before init and after free) | game state | `RespawnRecords::pool: Option<FreeListPool<RespawnRecord>>` |
| T21 | `D_80136F10` | game state, starts 0.0 | `RespawnRecords::delay_factor` |
| T22 | `D_801244F0`, `D_801244FC` (sound descriptors), `D_80124508`, `D_80124538` (particle scripts) | initialised data | `RespawnData`, loaded at start-up by the loader of `bt_game` into `Framework::respawns.data` |
| T23 | the respawn table behind a descriptor's +0x44 | initialised data of each kind | `RespawnTable`, one entry of `RespawnRecords::tables` per kind that has one; the descriptor holds the `RespawnTableRef` (O14) |
| T24 | `D_80124580` (the actors' collision handlers: one hook, `func_80108F08`) | table of function pointers | the registry entry `HandlersTable::ACTOR`, which group 3 fills (Q-g2-3) |
| T25 | `D_80127110` (pointer to 0x2C0 bytes), `D_80127114` (count) | game state | `DeferredCalls<W>` behind `DeferredWorld` |
| T26 | `D_80127115` | game state, starts 0; the init sets 1 | `Framework::population.spawn_after_load` |
| T27 | `D_8012762C` (the level; `gc/level.c` owns it) | another module's state | up-call `SceneWorld::current_level` |
| T28 | the points, centre and vectors of `func_801078DC` | scratch (locals of the function) | locals; the points are `[Vec3; BURST_POINTS]` |

Dropped mechanisms: `func_80106E50`, `func_800A5D6C` (defragmentation,
D-20, PORTING_GUIDE §6.6); `func_800819B4` in C17 (overlay residency,
R-3.6).

## 4. Types (ids T…)

All compiled in `workers/p4a/g2/src/{kind, respawn, spawn, population}.rs`.

### T1 `Actor`: the fields this group names (L1) — fixed

| Offset | Field | Type | Replaces | Evidence |
|---|---|---|---|---|
| 0x14 | `collision_filter` | `u32` | `unknown_14[0..4]` | the constructor stores a constant; the respawn sets one bit; every reader passes the word as the filter of a collision cast (`func_800BEF00`, `func_800C6A7C`, `func_800BF340`: group 1's floor probes and 11 kinds). The filter's bits are `world::spatial`'s: the word stays a `u32` until 4b types it |
| 0x18 | `local` | `[u8; 0x20]` | `unknown_14[4..0x24]` | **Q-4a-3 settled from the C: 0x20 bytes.** Kinds use +0x34 as their own state (`ch/quiz.c` a state number, `ch/klungo.c` a speed, `ch/linkpipefan.c` through `actorData[7]`, 12 more), and `core2/1EE4270.c` reads +0x2C and +0x34 as one sub-struct. The constructor's float zero at +0x34 clears the block's last four bytes. There is no `unknown_34`. Neutral views of the block for `move_actor` (P4-01, Q-4dT1-13): `velocity()` / `set_velocity` (+0x28, block +0x10, `Vec3`) and `gravity()` / `set_gravity` (+0x34, block +0x1C, `f32`); a kind with other uses of the bytes reads them through its own view |
| 0x3C | `partner` | `Option<MarkerId>` | `unknown_3c` | a second actor's marker that a kind keeps (`ch/boxingglove.c`, `ch/dino/switches.c`, `ch/gobi/hailfire.c`; tested for NULL: O4). The snapshot clears it (first toucher) |

`Actor::LOCAL_SIZE: usize = 0x20`. The adapter's `model` changes with the
three fields.

**Flag views this group adds** (R-bit: this group decides on the bit, or
it is stage F's bit and gets the missing setter):

| Word | Bits | View / setter | Why here |
|---|---|---|---|
| ids 0x6C | 31..21 | `ActorIds::placement() -> u32`, `set_placement(u32)` | interface plan §4.2 |
| ids 0x6C | 20..9 | `ActorIds::set_actor_id(ActorId)`; `actor_id()` returns `ActorId` | the constructor stores it ("Stage F's renames") |
| territory 0x70 | 15..10 | `TerritoryFlags::kind_state() -> u32`, `set_kind_state(u32)` (six bits) | interface plan §4.2 |
| territory 0x70 | 17 | `cutscene_only()`, `set_cutscene_only(bool)` | the snapshot decides on it (`autospawn_snapshot.md`) |
| behaviour 0x74 | 17 | `in_snapshot()`, `set_in_snapshot(bool)` | the snapshot decides on it |
| behaviour 0x74 | 15..7 | `placement_value() -> u32`, `set_placement_value(u32)` (nine bits) | stored by the props' loader (the node's radius field) and by `spawn_deferred`; read by kinds only (Q-g2-8) |
| behaviour 0x74 | 28, 27, 5, 4 | `set_accepts_messages`, `set_animates`, `set_marker_fixed`, `set_alternative_update` | stage F's views, setters missing |
| presentation 0x78 | 5 | `set_overlay_resident(bool)` | stage F's bit (R-3.6: only stored) |
| activity 0x7C | 31..16, 13, 11..0 | `set_radius(u16)`, `set_active_while_flagged(bool)`, `set_path_follower(Option<PathFollowerId>)` | stage F's views, setters missing |
| components 0x94 | 29..20 | `set_respawn_record(Option<RespawnId>)` | stage F's view, setter missing |
| components 0x94 | 16 | `shadow_at_spawn()`, `set_shadow_at_spawn(bool)` | the constructor copies behaviour bit 20 into it and one kind flag clears it; no reader found (Q-g2-8) |

`Marker` (C4's type) gets `set_has_actor(bool)` (bit 0 of `flags`).

### T4 `ActorInfo<W>`: the data fields — fixed (names of the interface plan; types here)

`ActorId(pub u16)` and `KindFlags { first: u32, second: u32 }` are declared
in `kind.rs`. Beside the hooks of stage F:

| Offset | Field | Type | Rule |
|---|---|---|---|
| 0x00 | `marker_kind` | `i16` | stored into the marker's ten bits |
| 0x02 | `actor_id` | `ActorId` | |
| 0x04 | `model` | `u16`, `ActorInfo::NO_MODEL` (all ones) for none | O4: two tests exist (the constructor compares with all ones; the marker treats 0 and all ones as none), so the integer stays and the constant names the constructor's test |
| 0x06 | `initial_state` | `i16` | |
| 0x18 | `activity_radius` | `u16` | |
| 0x1C | `shadow_scale` | `f32` | tested against 0.0 |
| 0x20 | `removal_flag` | `Option<GameFlag>` | O4 (one test, 0) |
| 0x22 | `animation_asset` | `u16` | was `unknown_22`: the constructor passes it to `Marker::set_animation` (+0x16) |
| 0x24, 0x3C | `flags` | `KindFlags` | |
| 0x2C | `handlers` | `Option<HandlersRef>` | was `unknown_2c`: the getter of the kind's own collision handlers; `None` gives the marker `HandlersRef::ACTOR` (O14) |
| 0x30, 0x32 | `local_data_sizes` | `[u16; 2]` | |
| 0x38 | `spawn` | `Option<SpawnHook<W>>` | called without a test |
| 0x44 | `respawn` | `Option<RespawnTableRef>` | O14 |

```rust
pub struct SpawnArgument(pub u32);              // T11, Q-4a-6
impl SpawnArgument {
    pub const NONE: SpawnArgument;
    pub fn from_placement(placement: NodePropRef) -> SpawnArgument; // the node's index plus one
    pub fn placement(self) -> Option<NodePropRef>;                  // None for 0
}
pub type SpawnHook<W> = fn(&mut W, &IntVec3, i32, KindRef, SpawnArgument) -> Option<ActorIndex>;
pub struct GameFlag(pub u16);                   // in subsystems::progress, Q-g2-4
```

Kind flags this group names (constants in the one `impl KindFlag` block;
the others the constructor copies have no name yet, §6.2):
`KindFlag::NOT_IN_SNAPSHOT` (first word, bit 2), `CUTSCENE_ONLY` (second,
bit 10), `PLACEMENT_ONLY_IN_SNAPSHOT` (first, bit 7), `KEPT_BY_SNAPSHOT`
(first, bit 19; the last two are read by the snapshot through `kind_has`).

### T6 Respawn — fixed

```rust
pub const RESPAWN_POOL_INITIAL: i32 = 12;   // the pool grows (FreeListPool)
pub const RESPAWN_STATES: usize = 5;
pub const BURST_POINTS: usize = 20;         // R-4.11: the volume helper takes the limit

pub struct RespawnState(pub i16);           // ALIVE 0, RELOCATING 1, VANISHING 2, WAITING 3, RETURNING 4
pub struct HomeTerritory(pub u32);          // +0x0C: group() bits 31..20, volume() bits 19..8; bits 7..0 stay (O3)
pub struct RespawnRecord {                  // 0x18 bytes
    pub timer: f32,                         // +0x00 seconds: the wait, then the return's delay
    pub home: ShortVec3,                    // +0x04
    pub state: RespawnState,                // +0x0A
    pub home_territory: HomeTerritory,      // +0x0C
    pub padding: [u8; 2],                   // +0x10 travels with the record (the snapshot copies it), O10
    pub home_yaw: i16,                      // +0x12
    pub burst_cursor: i16,                  // +0x14 the next volume of the particle burst
    pub tail_padding: [u8; 2],              // +0x16 as `padding`
}
pub struct RespawnOptions(pub i16);         // STAYS_ACTIVE 1, NO_BURST 2, KEEPS_PRESENCE 4; has(option)
pub struct RespawnEntry { pub animation: i16, pub options: RespawnOptions }
pub type RespawnTable = [RespawnEntry; RESPAWN_STATES];
pub struct RespawnTableRef(pub u16);
pub struct RespawnData { pub vanish_sound: SoundDesc, pub return_sound: SoundDesc,
                         pub burst_setup: Vec<i16>, pub burst_particle: Vec<i16> }
pub struct RespawnRecords { pub pool: Option<FreeListPool<RespawnRecord>>, pub delay_factor: f32,
                            pub tables: Vec<RespawnTable>, pub data: RespawnData }
```

`SoundDesc` is group 1's (interface plan §5.4); the scratch crate holds 12
bytes in its place. `RespawnEntry::animation` is what the original passes
to `func_80102424` (group 1's animation index, §8.3).

### T12 The deferred calls — fixed

```rust
pub const DEFERRED_CAPACITY: usize = 22;
pub const DEFERRED_WORDS: usize = 6;
pub type DeferredHook<W> = fn(&mut W, &[u32]);
pub struct DeferredCall<W> { pub hook: Option<DeferredHook<W>>, pub words: [u32; DEFERRED_WORDS], pub count: i32 }
pub struct DeferredCalls<W> { pub calls: Option<Box<[DeferredCall<W>; DEFERRED_CAPACITY]>>, pub count: u8 }
pub struct Population { pub spawn_after_load: u8 }      // Framework::population
pub struct SpawnAt { pub actor_id: ActorId, pub position: Vec3 }
pub trait DeferredWorld: ActorWorld {
    fn deferred(&self) -> &DeferredCalls<Self>;
    fn deferred_mut(&mut self) -> &mut DeferredCalls<Self>;
}
```

- **When the queue runs (P4-01, Q-4dT1-10, confirmed from the C):**
  `func_800123BC` (`core1/1E29B60.c:175` to `:178`) calls
  `func_800A7D84`, the frame's draw `func_800A7840`, then `end_frame`
  (F55), whose flush (`core2/1E7F4D0.c:68`) runs the calls: a call
  queued during the actors' updates runs in the same frame, after the
  draw.
- The storage is the original's block: 22 calls that keep their bytes
  after a flush, and words a push does not write keep theirs (O10: the
  oracle compares the block, and the bytes do not follow from other
  state). `calls` is `None` before `allocate` and after `free_population`;
  a push then drops the call, as the original.
- `Clone`, `Copy`, `Default` for the two generic structs are written by
  hand (no bound on `W`), as `ActorInfo` does.
- Word conversions (Q-4a-6, typed constructors): `float_word(f32) -> u32`,
  `word_float(u32) -> f32`, `marker_word(MarkerId) -> u32` (the slot plus
  one), `word_marker(u32) -> Option<MarkerId>`, in `deferred.rs`.

Catalogue entries (`mapping/types.toml`, fragment): `RespawnRecord`
(origin `core2/1EE06E0.c`, the record at `D_80136F00`; aliases
`LocalProp`, `LocalState`), `RespawnEntry`, `DeferredCall` (origin
`ch/bad/dieDll.c:BaddieQueuedCall`; aliases `BaddieSetupRecord`,
`BaddieSetupEntry`, `BaddieSetupEntry27`), `DeferredCalls`
(`BaddieCallQueue`), `SpawnAt` (`ch/bad/diesetup.c:ArgS`), `ActorId`,
`KindFlags`, `SpawnArgument`; `Actor` and `ActorInfo` get the rows of T1
and T4 (views `CtorActor`, `CtorInfo`, `ObjE1510`).

## 5. Functions (ids F…)

`W` stands for the world; "+ callees" means the bounds of the group-1 and
group-3 functions the row calls (their plans fix them).

### 5.1 `spawn.rs`

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80107C20` | `actor_handlers() -> HandlersTable` | ported | C1 | fixed |
| F2 | `func_80107C2C` | `construct_actor<W>(world, position: &IntVec3, yaw: i32, kind: KindRef, placement: Option<&NodeProp>) -> ActorIndex` | ported, split (§6.2) | C2 | fixed (interface plan) |
| F3 | – | `construct_from_argument<W>(world, position, yaw, kind, argument: SpawnArgument) -> Option<ActorIndex>` | new: `construct_actor` in the shape of `SpawnHook<W>`; copies the placement's node out of `Framework::props` | C2 | fixed |
| F4 | `func_80108C90` | `spawn<W>(world, actor_id: ActorId, position: &IntVec3, yaw: i32, argument: SpawnArgument) -> Option<ActorIndex>` | ported | C19 | fixed |
| F5 | `func_80108454` | `spawn_at<W>(world, actor_id, position: &IntVec3, yaw: i32) -> Option<ActorIndex>` | ported [D] | C3 | fixed |
| F6 | `func_801085CC` | `spawn_at_short<W>(world, actor_id, position: &ShortVec3, yaw: i32) -> Option<ActorIndex>` | ported | C7 | fixed |
| F7 | `func_80108474`, `func_80108528` | `spawn_at_point<W>(world, actor_id, position: &Vec3, yaw: i32) -> Option<ActorIndex>` | merged [D]: the second also re-reads the caller's actor pointer, which an index does not need | C4 | fixed |
| F8 | `func_801084B0` | `spawn_at_actor<W>(world, actor_id, actor: ActorIndex) -> Option<ActorIndex>` | ported | C5 | fixed (interface plan) |
| F9 | `func_8010856C` | `spawn_pitched<W>(world, actor_id, position: &Vec3, pitch: f32, yaw: f32) -> ActorIndex` | ported; panics when the spawn fails | C6 | fixed |
| F10 | `func_80108DC0` | `spawn_on_path<W>(world, actor_id, position: &IntVec3, yaw: i32, placement: u32, argument: SpawnArgument) -> Option<ActorIndex>` | ported; the original's fifth parameter is unused and not ported | C22 | fixed |
| F11 | `func_80108CF4` | `linked_end_node<W>(world, placement: u32) -> Option<NodePropRef>` | ported | C20 | fixed |
| F12 | `func_80108618` | `delete_if_flag<W>(world, actor: ActorIndex, flag: GameFlag) -> bool` | ported; no caller in the game | C8 | fixed |
| F13 | `func_80108C14` | `delete_flagged_kinds<W>(world)` | ported | C17 | fixed |
| F14 | `func_80108658` | `set_lighting_options<W>(world, actor: ActorIndex, flags: KindFlags, placement: Option<&NodeProp>)` | ported | C10 | fixed (name: Q-g2-8) |
| F15 | `func_801088A8` | `reset_lighting_options<W>(world, actor, flags: KindFlags, placement: Option<&NodeProp>)` | ported | C11 | fixed |
| F16 | `func_80108944` | `copy_lighting_options<W>(world, to: ActorIndex, from: ActorIndex)` | ported | C12 | fixed |
| F17 | `func_80108A30` | `defer_spawn<W: DeferredWorld>(world, actor_id, position: &Vec3, yaw: f32, placement_value: u32)` | ported | C13 | fixed (Q-g2-5) |
| F18 | `func_80108A8C` | `spawn_deferred<W>(world, words: &[u32])` | ported (a `DeferredHook`) | C14 | fixed |
| F19 | `func_80108B04`, `func_80108BD4` | `defer_message<W>(world, actor: ActorIndex, argument: u32)`, `defer_alternate_message<W>(…)` | ported; copies that differ in the hook they queue | C15 | fixed (names: Q-g2-7) |
| F20 | `func_80108B44`, `func_80108B8C` | `deliver_message<W>(world, words: &[u32])`, `deliver_alternate_message<W>(…)` over the private `send_if_same_marker<W>(world, words, message: Message)` | ported; the shared part is the helper | C16 | fixed |

One-line contracts beyond the tables:

- F4 asks `world.kind_of(actor_id)` (the registry's up-call); `None`
  returns `None`. Otherwise one `kind_info` and the hook's call with the
  kind. Panics if the kind has no spawn hook.
- F8, F7 (second alias): the index of the caller's actor is not changed;
  **[A]** the caller's marker names the caller's actor.
- F11: follows the nodes' `next` links from the node of the placement
  number: goes on while the node is the first or passes on
  (`NodeShape::passes_on`) and has a next link; returns the node reached
  if it is not the first and does not pass on.
- F14: clears the four fields, adds the modes of the two mode flags, the
  third flag gives at least mode 1 and the floor bit, the two second-word
  flags (each tested with both of its bits) set their bits; a placement
  gives mode and floor bit only when none of the three flags is set; a
  mode not 0 with acquired resources releases the resources. The stores
  come before the release (pattern §5.3, step 7).
- F18: reads the id and the four float words, truncates the yaw, spawns
  (F7), and on success stores the yaw as a float and the last word's low
  nine bits as the placement value.
- F20: sends only if the marker still has the number queued and
  `Actors::holds_marker` (`func_801069A4`, stage F's) holds.

### 5.2 `respawn.rs`

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F21 | `func_80106DF0` | `RespawnRecords::init(&mut self)` | ported; replaces `PendingFramework::init_respawns` | C23 | fixed |
| F22 | `func_80106E18` | `RespawnRecords::free(&mut self)` | ported; replaces `free_respawns` | C23 | fixed |
| F23 | `func_80106E50` | – | dropped (defragmentation) | C42 | fixed |
| F24 | `func_80106E88` | `acquire_respawn<W>(world, actor: ActorIndex) -> Option<RespawnId>` | ported | C24 | fixed |
| F25 | `func_80107320` | `RespawnRecords::acquire(&mut self, actor: &mut Actor) -> RespawnId` | ported | C31 | fixed |
| F26 | `func_80106EE0` | `RespawnRecords::release(&mut self, actor: &mut Actor)`; `release_respawn(framework: &mut Framework, actor: ActorIndex)` for the manager | ported; replaces `PendingFramework::release_respawn` | C25 | fixed |
| F27 | `func_80106F30` | `RespawnRecords::of_actor(&self, actor: &Actor) -> Option<&RespawnRecord>`, with `of_actor_mut` | ported | C26 | fixed (interface plan) |
| F28 | `func_80106F70` | `update_respawn<W>(world, actor: ActorIndex)` | ported; replaces `PendingFramework::update_respawn` | C27 | fixed |
| F29 | `func_80107070` | `set_respawn_state<W>(world, actor: ActorIndex, state: RespawnState) -> bool` | ported | C28 | fixed (interface plan) |
| F30 | `func_80107200` | `RespawnRecords::record_home(&mut self, actor: &Actor)`; `record_home(framework, actor: ActorIndex)` for kinds | ported | C29, X1 | fixed |
| F31 | `func_801072A8` | `RespawnRecords::in_cycle(&self, actor: &Actor) -> bool` | ported | C30 | fixed |
| F32 | `func_801072E4` | `RespawnRecords::is_returning(&self, actor: &Actor) -> bool` | ported | C30 | fixed |
| F33 | `func_80107B70` | `RespawnRecords::home_of(&self, actor: &Actor) -> Option<Vec3>` | ported (O6: returned) | C30 | fixed |
| F34 | `func_80107C00` | `RespawnRecords::delay_factor(&self) -> f32` | ported | C30 | fixed |
| F35 | `func_80107388`, `func_801073F8` | private `respawn_entry<W>(world, actor, state: i32) -> RespawnEntry`, `has_respawn_option<W>(world, actor, state: RespawnState, option: RespawnOptions) -> bool` | ported; the getter is merged into its two users (one `kind_info` per use, as the original) | C32b | fixed |
| F36 | `func_801073AC` | private `announce_state<W>(world, actor, state: RespawnState)` | ported | C32a | fixed |
| F37 | `func_80107448` | private `begin_wait<W>(world, actor)` | ported | C33 | preferred |
| F38 | `func_8010754C` | private `restore_home<W>(world, actor)` | ported | C34a | preferred |
| F39 | `func_801075E4` | private `begin_return<W>(world, actor)` | ported | C34 | preferred |
| F40 | `func_80107750` | private `begin_vanish<W>(world, actor)` | ported | C35 | preferred |
| F41 | `func_80107858` | private `update_relocation<W>(world, actor) -> bool` | ported | C36 | preferred |
| F42 | `func_80107784` | private `update_return<W>(world, actor) -> bool` | ported | C37 | preferred |
| F43 | `func_801078AC` | private `wait_elapsed<W>(world, actor) -> bool` | ported | C38 | preferred |
| F44 | `func_801078DC` | private `emit_burst<W>(world, actor) -> bool` | ported | C39, X2 | preferred |
| F45 | `func_80107A80` | `respawn_delay(level: u8) -> f32` | ported (the level from `SceneWorld::current_level` at the call site) | C40a | fixed |
| F46 | `func_80107BB0` | `init_respawn_delay_factor<W>(world)` | ported; replaces `PendingFramework::init_respawn_delay` | C41 | fixed |

- F24: `Some` only for a kind with a respawn table and an actor with a
  placement number; the test is the `pub(super)` helper
  `wants_respawn<W>(info: &ActorInfo<W>, actor: &Actor) -> bool`, which
  the snapshot uses for its staged actor.
- F29: `false` without a record; `true` when the state is the record's
  already, and after every change. Panics for a state without a table
  entry.
- The private helpers take the actor's index and reach the record through
  `Framework::respawns` (they are testable through F28 and F29; each
  original is an entry of the specification, compared through a
  `pub(crate)` path the porter chooses).

### 5.3 `population.rs`, `deferred.rs`

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F47 | `func_800A5BE0`, `chbaddieDll_entrypoint_0` | `init_population<W: DeferredWorld>(world)` | merged (a thin wrapper) | C43 | fixed |
| F48 | `func_800A5C04` | `DeferredCalls::allocate(&mut self)` | ported | C44 | fixed |
| F49 | `func_800A5C28` | `start_map<W>(world)` | ported | C45 | fixed |
| F50 | `chbaddieDll_entrypoint_1` | `start_population<W>(world)` | ported | C46 | fixed |
| F51 | `func_800A5C94` | `spawn_after_load<W>(world)` | ported | C47 | fixed |
| F52 | `func_800A5CC4`, `chbaddieDll_entrypoint_2` | `end_map<W>(world)` over `free_population<W>(world)` | ported (two functions: the DLL's is called through the wrapper only, but frees state of its own) | C48 | fixed |
| F53 | `func_800A5CF0` | `Population::set_spawn_after_load(&mut self, value: i32)`, with `spawns_after_load(&self) -> bool` | ported | C49 | fixed |
| F54 | `func_800A5CFC` | `manager::update` (stage F's `func_800FF62C`) gets the alias | merged (a thin wrapper) | C50 | fixed |
| F55 | `func_800A5D1C` | `end_frame<W>(world)` | ported | C51 | fixed |
| F56 | `func_800A5D60` | `DeferredWorld::deferred_mut` | merged into the accessor | C56 | fixed |
| F57 | `func_800A5D6C` | – | dropped (defragmentation) | C56 | fixed |
| F58 | `chbaddieDll_entrypoint_3` | `flush_deferred<W: DeferredWorld>(world)` | ported | C52 | fixed |
| F59 | `func_80800000_chbaddiesetup` | `DeferredCalls::has_room(&self) -> bool` | ported | C53 | fixed |
| F60 | `chbaddiesetup_entrypoint_0` to `_6` | `DeferredCalls::push(&mut self, hook: DeferredHook<W>, words: &[u32])` | merged: seven copies that differ in the number of words | C53 | fixed (interface plan) |
| F61 | `chbaddiesetup_entrypoint_7` | `spawn_here<W>(world, spawn: &SpawnAt)` | ported | C54 | fixed |
| F62 | `chbaddiesetup_entrypoint_8` | `spawn_at_words<W>(world, words: &[u32])` (a `DeferredHook`: id, x, y, z as integers) | ported | C54 | fixed (Q-g2-9) |
| F63 | `chbaddiesetup_entrypoint_9` | `spawn_bounced<W: PhysicsWorld>(world, spawn: &SpawnAt)` | ported | C55 | fixed |
| F64 | `chbaddiesetup_entrypoint_10` | `spawn_bouncing<W: PhysicsWorld>(world, spawn: &SpawnAt, angle: f32)` (P2-09: the bounce's spawn angle) | ported | C55 | fixed (interface plan) |

- F60 panics for more than six words. It stores the hook, the words given
  and the count, and leaves the call's other words alone.

### 5.4 World traits: what the group adds (R-up) — fixed

Compiled in `g2/src/world.rs` (as `…Additions` traits there).
`Framework` gets the fields `respawns: RespawnRecords`, `props:
CubeProps`, `population: Population`; `ActorWorld` gets
`kind_of(&mut self, actor_id: ActorId) -> Option<KindRef>` (Q-4a-4).

| Trait | Method | Original |
|---|---|---|
| `EngineWorld` | `frame_time(&self) -> &FrameTime` | the state `func_800D90A4` and `func_800D8FF8` read (`bt_core::time`, direct call: R-lower) |
| `ModelWorld` | `asset_type(&mut self, id: u16) -> i32` | `func_800D738C` (Q-g2-10) |
| `SpatialWorld` | `node_range`, `node_range_mut`, `prop_range`, `prop_range_mut`, `plain_node_count_mut` | the cube's two ranges and `func_800BE5C4` (`props.md` §5.3) |
| | `node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>` | `gccubesearch_17` with a NULL cube output |
| | `node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>` | `gccubesearch_17` with the output |
| | `nearest_prop`, `props_near` | `gccubesearch_9`, `_16`: group 3 fixes the signatures (Q-g2-2); 4b-1's `GridWorld` now declares them as `props_with_id` (9) and `nearest_prop(origin, kind, radius)` (16) (P2-141, the 4a interface plan §15) |
| | `init_zone_bounds`, `free_zone_bounds`, `register_cube_zones`, `spawn_placed_actors`, `finish_cube_setup` | `func_800CB9B4`, `func_800CB9D8`, `func_800BDD00`, `func_800BDCB8`, `func_800BDCDC` |
| `PathWorld` | `find_path_through(&IntVec3, &IntVec3) -> i32`, `find_path_at(&IntVec3) -> i32` | `glsplinefind_4`, `_2` |
| | `acquire_path_follower(&mut self, actor: ActorIndex)` | `func_8010556C` |
| | `set_follower_path(&mut self, actor: ActorIndex, path: i32, parameter: f32)` | the two stores of `func_80108DC0` into the follower (not logged: no call in the original) |
| | `path_parameter(&mut self, path: i32, point: &Vec3) -> f32` | `func_800D7520`, then `func_800C82CC` on its result |
| | `path_follower_state`, `restore_path_follower` | `autospawn_snapshot.md` |
| `ProgressWorld` | `progress_flag(&mut self, flag: GameFlag) -> bool`, `set_progress_flag(&mut self, flag: GameFlag, on: bool)` | `func_800DA298`; `func_800DA544` (on) and `func_800DA524` (off) |
| `PhysicsWorld` | `set_bounce_angle(angle: f32)` (P2-09, was `set_bounce_speed`), `bounce_is_fresh() -> bool`, `spawn_with_bounce(actor_id: ActorId, position: &Vec3)` | `chbounce_2`, `chbounce_10`, `chbounce_6` |
| `SceneWorld` | `map_light_state(&mut self) -> i32`, `current_level(&mut self) -> u8`, `restore_map_state(map: MapId)`, `init_draw_lists`, `free_draw_lists` | `func_800BF8E4`, `D_8012762C`, `cosectionstor_4`, `func_800EB70C`, `func_800EB750` |
| `SessionWorld` | `population_suppressed(&mut self) -> bool` | `func_8001E204` (Q-g2-11) |
| `CollectiblesWorld` (new) | `register_map_collectibles(&mut self)` | `gccollectDll_4` |
| `PlayerWorld` | `init_taxi_pack`, `free_taxi_pack` | `subaddietaxi_4`, `_3` |

The methods of the auto-spawn and the snapshot are in
`autospawn_snapshot.md` §5.3.

## 6. The cut

### 6.1 Files

- `spawn.rs`: the constructor and every spawn; the lighting options (they
  are a step of the constructor that kinds also call); the deferred
  spawn and messages (their hooks call the spawn).
- `respawn.rs`: the records and the state machine.
- `deferred.rs`: `DeferredCalls`, the word conversions, `flush_deferred`,
  the by-value spawn wrappers (they are what callers defer).
- `population.rs`: `Population` and the eight lifecycle functions.

### 6.2 `construct_actor` (190 lines) — fixed order, preferred names

The entry point calls, in this order (the order of stores between two
calls is free; no operation can stop):

1. `Actors::push`, then `init_actor_fields(actor: &mut Actor, position,
   yaw, kind, info: &ActorInfo<W>)`: kind, state, position, yaw and target
   yaw, lifecycle bits 16 and 18, scale 1, actor id, the local block's
   last word, draw mode 0, shadow mode 1, the radius, behaviour bit 20
   from the shadow scale, components bit 16 from it.
2. `Actor::resize_local_data` for slots 0 and 1.
3. `create_actor_marker<W>(world, actor, position, info) -> MarkerId`:
   the model's kind (`asset_type`, only with a model; a model of asset
   type 7 gives a marker that is not a model), `markers::create`,
   has-actor, the handlers, the actor's index, model and animation asset.
4. Behaviour bits 16 and 19 (19 copies 16).
5. Group 3's `route_at_position` for the first kind flag.
6. `apply_kind_options(actor: &mut Actor, marker: &mut Marker, flags:
   KindFlags)`: the 27 copies of the table below.
7. `assign_target_class<W>(world, actor, flags)`: class 0; class 1 and
   the prop's solid bit; then the first of classes 2, 3, 4 whose flag is
   set.
8. Activity bit 14 and lifecycle bit 16 from their flags (inverted).
9. `apply_placement(actor: &mut Actor, placement: &NodeProp)`: the
   placement number and territory bit 0.
10. `set_lighting_options`, the collision filter, the three health
    counters, tint and alpha, `accepts_messages` from the message hook,
    `animates`.
11. The animation of the kind's state, `resources_changed`,
    `set_collision_scale(1.0)`, `acquire_respawn`, `probe_floor_if` with
    its two flags, and with `map_has_zones` the environment zone.

**The option table** (`KIND_OPTIONS`, a private `const` array of
`(KindFlag, FlagWord, bit, OptionEffect)` with `FlagWord` an enum of the
actor's flag words and `OptionEffect::{SetIfPresent, SetIfAbsent}`):
selectors and bits are literals of the C. Bits with a named view use the
view's setter in step 6 instead of a row; the rest stay rows, because
neither the kind flag nor the bit has a known meaning (R-bit, Q-g2-8):

| Kind flag | Target | Named setter (owner) |
|---|---|---|
| first 0x800000 | territory 21 | group 1 (the lighting's bit, F14 sets it too) |
| first 0x8 | territory 24 | `alternates` (F) |
| first 0x100 | draw mode = 1 | group 1 |
| first 0x200000 | lifecycle 25 | – |
| first 0x04000000 | territory 22 | – |
| first 0x4 absent | behaviour 17 | `set_in_snapshot` (2) |
| first 0x100000 absent | territory 20 | – |
| first 0x08000000 | territory 18 | – |
| second 0x2 | marker: not collidable | `MarkerPacked::set_collidable(false)` |
| second 0x4, 0x8 | lifecycle 31, 30 | – (the respawn rewrites both) |
| second 0x400 | territory 17 | `set_cutscene_only` (2) |
| second 0x1000 | territory 16 | – (the respawn rewrites it) |
| second 0x2000 | behaviour 5 | `set_marker_fixed` (F) |
| second 0x4000 | activity 13 | `set_active_while_flagged` (F) |
| second 0x100 | behaviour 26 | – |
| second 0x100000 | behaviour 23 | – |
| second 0x1 | lifecycle 24 | – (the respawn rewrites it) |
| second 0x10 | presentation 1 | group 1 (drawn in colour) |
| second 0x400000 | components 31 | group 1 (`is_mirrored`) |
| second 0x800000 | components 30 | – |
| second 0x40 | territory 2 | group 1 (fixed tint) |
| second 0x40000 | presentation 19 | – |
| second 0x200000 | components 17 | – |
| second 0x04000000 | components 14 | – |
| second 0x80 | territory 19 | – |
| second 0x02000000 | components 16 cleared | `set_shadow_at_spawn(false)` |

### 6.3 The respawn's state machine

`set_respawn_state` is a `match` over the five constants with one arm per
state and `_ => {}` for the others (the original has no default branch;
the arm says so), each arm calling the transition's helper (F37 to F40);
the option test and `set_active(false)` that four arms share is the
helper `deactivate_unless_staying<W>(world, actor, state)` (three or more
repeats; O7 holds: it is the arm's first step everywhere).
`update_respawn` is a `match` on the record's state with the four
`update_…` / `wait_elapsed` helpers.

### 6.4 Repeated blocks

- "truncate a float position, then spawn" (F7, F8, F9): the call of
  `float_to_int` followed by F4; no helper beyond F7 itself (F8 and F9
  call F4 and F10 with other arguments).
- The two deferred messages: `send_if_same_marker` (F20).

## 7. Idioms

- C17, C52 and the auto-spawn's broadcast use stage F's loop
  (`Actors::last` / `previous` with an `ActorCursor`), looking the actor up
  again after each call.
- `flush_deferred` is an index loop that reads `count` again in every
  step and copies the call out before it runs the hook (a hook may push);
  not a `for` over a slice. Compiled in the scratch crate.
- `linked_end_node`: the C's `first` flag is "no link followed yet".
- `emit_burst`: the emitter is fetched only when there are points; with
  none the loop does not run (the C leaves the variable unset).
- C28's K&R `unsigned` state is compared with a sign-extended `s16`; with
  `RespawnState(i16)` both sides are `i16`.
- `respawn_delay`: a `match` on the level with the default arm for every
  other value, levels below 15 included (the C subtracts first).

## 8. Names (ids N…)

### 8.1 The group's vocabulary (beside the interface plan's §8)

| Id | Concept | Word |
|---|---|---|
| N40 | the place an actor returns to (record +0x04, +0x0C, +0x12) | **home** |
| N41 | the particles of a respawn | **burst** |
| N42 | respawn states 1 to 4 | **relocating** (vanish, then return at once), **vanishing**, **waiting**, **returning** |
| N43 | the word of a deferred call | **word** |
| N44 | the node an actor was made from, as a spawn's argument | **placement** (N9); its nine-bit value in the actor is the **placement value** |
| N45 | presentation bits 7..6, behaviour bits 25 and 6, components bit 15 | the actor's **lighting options** (Q-g2-8) |
| N46 | `D_80127115` | **spawn after load** |
| N47 | messages 0x8F, 0x49, 0x3D, 0x59 | `Message::RESPAWN_STATE`, `Message::MAP_LOADED`, `Message::AFTER_LOOP`, `Message::AFTER_LOOP_ALTERNATE` (Q-g2-7) |

### 8.2 Symbols

Every function is in §5. Globals: §3. `D_80124580` → `HandlersTable::ACTOR`;
`func_80107C20`'s address in a marker → `HandlersRef::ACTOR` (both
constants declared in `markers.rs`, index 1).

### 8.3 Names of the other groups this group's plans assume

To be reconciled by the coordinator; a different name changes nothing in
the design.

| Original | Assumed item | Owner |
|---|---|---|
| `func_80102424` | `play_animation<W>(world, actor: ActorIndex, animation: i32)` | 1, **no row in §5.4** (Q-g2-1) |
| `func_8010A624` | `clear_prop_flag<W>(world, actor: ActorIndex)` | 3, **no row in §5.4** (Q-g2-1) |
| `func_800B5BE4`, `func_800BABB8` | `ParticleWorld::move_slot_emitter(index) -> EmitterId`, `ParticleWorld::run_script(target, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: &[i16])` | 1 |
| presentation 7..6; behaviour 6, 25; components 15; territory 21 | `PresentationFlags::light_mode()` / `set_light_mode(u32)`; `BehaviourFlags::set_lit_by_floor`, `set_lit_alternative`; `ComponentFlags::set_instance_tinted`; `TerritoryFlags::set_single_buffered` | 1 (R-bit: its resource set-up reads them) |
| behaviour 20, 3..0; presentation 15..14, 17..16, 1 | `set_has_shadow`, `set_draw_mode`, `set_shadow_mode`, `set_fade_state`, `drawn_in_colour` / `set_drawn_in_colour` | 1 |
| lifecycle 31, 30, 24, 16; territory 16; behaviour 24 | no view: written through the word with a named private constant in `respawn.rs` (`PRESENCE_BITS`) until a reader names them (Q-g2-8) | – |
| actor +0x5C | `Actor::health: [u8; 3]`; the full value is this plan's `spawn::FULL_HEALTH` | 3 |

The rest are rows of the interface plan's §5.4 and are used by the names
there.

## 9. For the specification and the adapter

- **State words:** `D_80136F00` (a free list of 0x18-byte records on the
  served heap), `D_80136F10`, `D_80127110` (pointer, count, flag; the
  block of 22 calls), the actor array and the marker pool as stage F's
  specifications build them, `D_80132DB0` / `D_80132DB4` for the functions
  that reach props.
- **Field values (O1 to O3):** `spawn_after_load` 0, 1, 2, 0xFF;
  `DeferredCall::count` -1, 0 to 6, 7; `RespawnState` -1 to 5; the
  respawn's options 0 to 7; the placement number 0, 1, 0x7FF; the record
  id 0, 1, 0x3FF.
- **Bands and specials:** the queue's count 21, 22, 23 (full is exactly
  22); the fade's alpha 0, 1, 0xFE, 0xFF (C36, C37); the record's timer 0,
  below one frame step, above it; the player's distance to the home 199,
  200, 201 with the player sense active (C27, state 3: the test is group
  3's `player_within` and runs for real); the level 14, 15, 26, 27 and
  every level between; the lighting flags in all eight combinations and
  the two second-word flags with one and with both bits; a chain of nodes
  whose last link is 0; `asset_type` 6, 7, 8.
- **Stopping inputs (O9):** X1's two; for C4, C5, C6, C14 a position
  component of 3e9 and a yaw of NaN.
- **Stubs, in order:** the "Calls" column. `gemarkersDll_0` hands out a
  getter callback or NULL; the getter hands out the descriptor (I17 on
  I19); the spawn hook is a callback of five arguments. The kind's hooks
  `info.spawn`, `info.on_message` as in stage F's specifications.
- **The adapter derives:** the address of a hook from the function item
  (`spawn_deferred` ↔ `func_80108A8C`, `deliver_message` ↔
  `func_80108B44`, `deliver_alternate_message` ↔ `func_80108B8C`,
  `spawn_at_words` ↔ `chbaddiesetup_entrypoint_8`); a marker word from the
  slot; the placement pointer of a spawn argument from the node's index.
- **Not expressible today (to report, not to design around):** a callback
  that goes on in a real function and itself pushes onto the queue is
  expressible (`then`); values that change from call to call of one stub
  are not (I16), so C20's chain of nodes needs an object per argument
  value (I18, `per_arg` on the placement number).
- **Unit tests only:** the flush with a hook that pushes; a full queue; a
  push without storage; `respawn_delay` for every level; F11's chain;
  the option table (each row sets its bit and no other).

## 10. Considered and rejected

- **`Vec<Box<dyn FnOnce(&mut World)>>` for the queue** (the mapping's
  note): the oracle compares the block's 22 records, hooks as callback
  addresses and words as words; a closure has neither. O10, Q-4a-6.
- **`Option<RespawnState>` on the actor instead of the pool** (the
  mapping's note): the id in the actor is compared, the pool's slot order
  is behaviour (R-4.10), and the snapshot copies the record. A5.
- **An `enum` for the respawn state:** O2 (interface plan).
- **`construct_actor` taking a `NodePropRef`:** fixed by the interface
  plan as `Option<&NodeProp>`; the hook form F3 does the lookup.
- **Named constants for all 27 kind flags and bits:** their meaning is
  not known (R-5.1); a table of literals with the named ones taken out is
  the honest form until wave 5 reads them (Q-g2-8).
- **One `spawn_at` generic over the position's type:** three entry points
  of the original with three types; the float one can stop, the others
  cannot (PORTING_GUIDE §6.7: the copies differ).
- **A lookup table for the level's delay** (the mapping's note): the C
  writes a `switch` of literals; code stays code (PORTING_GUIDE §8).
- **Returning the caller's new index from `spawn_at_actor`:** an append
  does not move the caller (interface plan).

## 11. Open questions (the group's, ids Q-g2-…)

Against the interface plan:

- **Q-g2-1. Two shared functions have no row in §5.4:** `func_80102424`
  (group 1; the constructor and the respawn call it) and `func_8010A624`
  (group 3; the respawn calls it). Recommendation: add the rows with the
  names of §8.3. Assumed: §8.3.
- **Q-g2-2. `nearest_prop` and `props_near` look swapped.** By the C,
  `gccubesearch_9` collects the node props of one id over all cubes
  (count, at most `max`) and `_16` finds the nearest cube prop of a kind
  within a radius. Options: (a) swap the names; (b) keep them.
  Recommendation: (a), with `nodes_with_id(id, found: &mut [Option<NodePropRef>]) -> i32`
  and `nearest_prop(position: &IntVec3, kind: i32, radius: i32) ->
  Option<(CubeRef, CubePropRef)>`. Assumed: the fixed names, with those
  two signatures.
- **Q-g2-3. The actors' default handlers.** `func_80107C20` (this group)
  hands out `D_80124580`, whose one hook is group 3's `apply_hit`.
  Recommendation: this group declares `HandlersRef::ACTOR` and
  `HandlersTable::ACTOR` (index 1) and stores the reference; group 3
  fills the table's entry. Assumed: that.
- **Q-g2-4. `GameFlag`.** §5.1 leaves the flag's type to this group.
  Options: (a) `GameFlag(pub u16)` declared now in
  `subsystems::progress` (the module exists, empty), as `PlayerSlot` is
  (Q-4a-7); (b) `u16` until the module is ported. Recommendation: (a);
  O2 gives the newtype (the accessors answer 0 for values outside the
  flag blocks). The constants this group uses are named after the
  header's names where it has one. Assumed: (a).
- **Q-g2-9. `SpawnAt` holds floats.** §5.4 calls it "a position of whole
  units"; entry points 7, 9 and 10 take three floats, only 8 takes
  integers (and is used as a deferred hook with four words).
  Recommendation: `SpawnAt { actor_id, position: Vec3 }` for 7, 9, 10 and
  the hook form for 8. Assumed: that.
- **Q-g2-10. One callee, two names?** `func_800D738C` (the constructor)
  only calls `func_800D58FC`, which group 1's `set_model` calls directly.
  Recommendation: one `ModelWorld::asset_type` for both. Assumed: this
  group's name.
- **Q-g2-11. `func_8001E204`** has no definition in the C and no mapping
  entry (assembly only); it guards the cubes' set-up and the auto-spawn.
  Options: (a) `SessionWorld::population_suppressed`; (b) wait for the
  function's analysis. Recommendation: (b) before the unit is ported;
  assumed: (a).

For the author:

- **Q-g2-5. `defer_spawn` narrows the specification (O5).** The original
  takes six words; the callers pass a float position and a float yaw as
  words. Options: (a) typed parameters (`&Vec3`, `f32`), the words made
  with `float_word`; the specification draws floats, not arbitrary bits;
  (b) six `u32`. Recommendation: (a). Assumed: (a).
- **Q-g2-6. `set_respawn_state` takes `RespawnState(i16)`,** the original
  an `unsigned`. Values above 4 read past the kind's table. Recommended:
  accept the narrowing to -1..5 in the specification, with a panic for a
  state without an entry.
- **Q-g2-7. Messages 0x3D and 0x59** (the two deferred messages, 89
  kinds) and **0x49** have no known meaning beyond how they are sent.
  Assumed names: N47. Recommendation: rename when wave 5 ports the first
  handlers.
- **Q-g2-8. Bits and flags without a meaning.** (1) the 14 option rows of
  §6.2 without a setter; (2) the six bits the respawn clears while an
  actor waits and restores on its return (§8.3, `PRESENCE_BITS`); (3) the
  lighting options (N45): the name rests on the prop lighter's use and on
  components bit 15 ("the vertex instance is tinted"); group 1 reads them
  and may know better; (4) `placement_value`, `shadow_at_spawn`.
  Recommendation: accept the provisional forms; each is one place to
  rename.

## 12. Checks

- [x] The C of every function was read in full; the 75 functions of the
      five TU parts appear once in §5 (22 + 27 + 10 + 4 + 12; merged: 4
      wrappers and the seven pushes; dropped: 2 defragmentations).
- [x] Stop points and wraps are filled for every row ("none" checked: the
      constructor converts integers to floats only).
- [x] Thresholds have their specials (§9).
- [x] Pointers into tables cite O14 (`RespawnTableRef`, `HandlersRef`,
      `KindRef`, `NodePropRef`).
- [x] Flags and sentinels cite O1, O2, O4, O5 (§2.4, T4).
- [x] The one `&mut` output cites O6 (X2); the stop-point exception has
      its inputs (X1).
- [x] Greps for existing types: `mapping/types.toml` (`Actor`,
      `ActorInfo`, `GameFlag`, `MapId`, `RunHandle`, `CubeProp`), the
      crates (`FrameTime`, `FreeListPool`, `Rgb8`, `IntVec3`, `ShortVec3`,
      `Rng`, `run_script`, the conversions of `vec3`). Used as they are.
- [x] One representation per concept: positions are `IntVec3`, `Vec3` or
      `ShortVec3` as the original's entry point takes them, converted
      with `bt_core`'s functions.
- [x] `construct_actor` has its helpers; no signature has more than six
      parameters.
- [ ] Names: provisional ones remain (Q-g2-7, Q-g2-8); no positional
      name is an identifier.
- [x] Initialised data is named as ROM content (T22, T23, T24); no values.
- [x] No function body, no formula, no quoted C.
- [x] The declarations compile (`workers/p4a/g2`, `cargo check` clean).
      The scratch crate declares its own `ActorInfo` and stands in for the
      other groups' bounds with marker traits.
- [ ] Not checked: the [D] results against the assembly (F5, F7: the
      spawn's result passes through as the last call's); whether a kind
      defers entry points 7, 9 or 10 (they would need the hook form too).
