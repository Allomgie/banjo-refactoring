# Plan: `actors::framework::{auto_spawn, snapshot, kit::store}` (from `su/autobaddies.c`, `su/baddie/store.c`, decomp `dd255b2`)

The group's progress note, vocabulary, assumed names of the other groups
and open questions (`Q-g2-n`) are in `spawn_respawn.md` (§8, §11); this
plan's own questions are `Q-g2-4x`.

## 1. Summary

Two services of a map's start and end. **Auto-spawn**: after the map's
props are set up, a fixed list of rules spawns the actors that are not
placed (the intro text, the lens flare, a few actors of game modes and
progress flags), most of them through the deferred queue; a second entry
point tells every actor which cutscene the map starts with.
**Snapshot**: when a map is left, the actors that ask for it are saved
(the whole actor, what its marker and animation controller hold, its path
follower, respawn record and extra data), others only by their placement
number; when the map is entered again, live actors are matched by
placement number, saved state is applied, actors the snapshot does not
know are deleted, and saved actors that no longer exist are spawned
again.

Shape: `auto_spawn.rs` is one function per rule under the entry point,
each a sequence of up-calls in the original's order. The snapshot is a
value, `Snapshot { records: Vec<ActorRecord>, placements: Vec<u32> }`,
instead of the original's byte blob; `kit/store.rs` holds the type, its
lookup and the taking, `snapshot.rs` the policy, the saving of one
record and the restoring (the mapping's two targets). The blob's size
bookkeeping and record walking disappear.

## 2. Contract (ids C…)

### 2.1 `su/autobaddies.c` (10)

Stop points, wraps: none in any row. Raw values: none (every value is a
literal or a stub's result). The functions read no state of their own.

| Id | Original | Calls, in order (short-circuit as written) | Writes | Argument domain | Not observable |
|---|---|---|---|---|---|
| C100 | `suautobaddies_0`, the population's start | C102 to C107, C109; `func_800EA05C`, `gcsectionDll_2`, `gcsectionDll_3` (flag 0x2000): *push* (the spawn hook, 4 words); `func_800A9CD0` (== 1): *push* (the jiggy game's hook, 0 words) | the queue | every stub result both ways | – |
| C101 | `suautobaddies_1`, after the automatic spawns (stage F) | `glcutDll_18`; per actor, last to first: `func_8010108C` (message 0x49, the cutscene's id) | – | 0 to 3 actors, accepting messages or not | – |
| C102 | `func_80800104` | until one is true: `glcutDll_1`, `func_800DA298` (0x647), `func_800A9C98`, `gcintrotext_1`, `glcutDll_19` (0x6F), `glcutDll_20`, `gclevel_4` (0x40); if none: `chintrotext_2(0)` | – | each condition alone | – |
| C103 | `func_80800194` | `func_800EA05C`; while all false: `func_800DB9B0`, `glcutDll_1`, `func_800DA298` (0x647), `func_800A9C98`; `gcsectionDll_4` (not level 0xD); then `func_800D3934`; in story mode or on the one map: `func_800DA544` (0x6A7), *push*; else `func_800DA524` (0x6A7) | the queue | the map equal to and beside the special map; level 0xC, 0xD, 0xE | – |
| C104 | `func_80800258` | `func_800DA298` (0x6B6), `func_800DB9B0`; both: `suquiz_27` | – | – | – |
| C105 | `func_80800298` | `func_800DA298` (0x650); `func_800EA05C`; outside the two maps: `func_800EFD24`, *spawn at the origin* | a new actor | the two maps and their neighbours | – |
| C106 | `func_8080036C` | `func_800EA05C`, `func_800DB9B0`; (one of two maps, or `func_800DA298` (0x6E7)): `func_800DA524` (0x6E7), `func_800C9DAC` (1.5, C108) | – | the two maps; the flag | – |
| C107 | `func_808003DC` | `chlensflare_0`: *push* | the queue | – | – |
| C108 | `suautobaddies_2`, a timed call | `func_800D1A04` (first item); with it: `func_800D1864`, `func_800D1A04` (second item), `func_800C9DAC` (1.5, itself); without: `func_800D1A04` (second), `func_800D1864` | – | counts 0 and 1 for both items | the timer's later call |
| C109 | `suautobaddies_3`, C100 and `ch/jigsaw.c` | `func_800D395C`; `func_800DB9B0`, `gcfrontend_3` (0x85), `func_800D035C` (category 1) equal to 90: *push* | the queue | counts 89, 90, 91 | – |

### 2.2 `su/baddie/store.c` (11)

| Id | Original | Reads / writes | Calls | Stop points | Raw values / wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C110 | `subaddiestore_0`, `co/sectionstor` at a map's end | the caller's blob grows by the snapshot | C113; `heap_realloc`; per actor, last to first: C114; again per actor: C115 | C114's | the two counts are stored as `s16` (**wrap** above 32767 actors: cannot occur) | 0 to 4 actors of every policy | serialises the `Snapshot` behind the caller's bytes (§9) | the blob's size |
| C111 | `subaddiestore_1`, `co/sectionstor` at a map's start | every live actor; the snapshot's records (staged in place, X21) | per live actor with a placement number, last to first: C118; a record: `glcutDll_1` (only for a cutscene-only record), C116; no entry: `func_80102F74` (flag 0x80000), `func_800FFAB0`. Then per record, in order: C112; missing: `func_80108474`, C116 | the saved yaw's truncation for a respawn, before the spawn; C116's | the actor id from the record's 12 bits | records matched, placement-only, unknown; records without a live actor; cutscene-only on both sides | decodes the blob into a `Snapshot` and encodes it again after the call | a failed respawn (the original applies the record to NULL: the port panics) |
| C112 | `func_80800330` | – | per actor: the cursor | none | a record with placement number 0 has no live actor, always | – | – | – |
| C113 | `func_808003AC` | – | per actor: C117 (and the sizes of the extra data blocks) | none | – | – | – | the byte count (dropped, D-20) |
| C114 | `func_808004FC` | one new record | C117; `func_8010A698`; with an animation: `func_80104248` and the controller's nine getters; with a follower: `func_80105494`; with a respawn record: `func_80106F30` | **X20:** four conversions of controller floats (times 32768, to unsigned), each stored before the next | the marker's class mask keeps six of its eight bits; the timers keep 16 bits (**wrap**); the playback type three bits; the index 14 | actors with and without each component | – | – |
| C115 | `func_80800AD8` | one new placement number | C117 | none | – | – | – | – |
| C116 | `func_80800B24` | the live actor (replaced by the staged record), its marker, its controller, its components | `func_80105634` (live follower), `func_80106EE0` (live record), `func_8010556C` (saved follower), `func_80106E88` (saved record), the extra data blocks; then with a controller or a saved animation: `func_80104248`, `func_801042B8` (if none), the controller's setters in the original's order, or `func_80104328`; `func_8010A654`, `func_80103014` | `record_home`'s (inside `func_80106E88`, on the staged actor: `spawn_respawn.md` X1); `func_80103014`'s | the saved timers as unsigned 16 bits scaled by 2^-15 and clamped into the range | every combination of live and saved components | X21 | – |
| C117 | `func_80800260` | – | cutscene-only: `func_800DB9B0`, then `glcutDll_8` and `func_800EA05C`; otherwise `func_80102F74` (flag 0x80) | none | – | no marker; not in the snapshot; marked for deletion; cutscene-only in and out of a cutscene of this and another map; placement-only kinds | – | – |
| C118 | `func_80801054` | – | – | none | the placement numbers as 11 bits; the counts as signed (a count of 0 or less: no entries) | found in the records, in the placements, in neither | – | – |
| C119 | `func_80800F98`, `func_80800FD0` | – | – | none | – | – | – | `FD0` (walking the blob) is dropped |

### 2.3 Exceptions and rules

- **X20 (O6, O9), the saved animation.** The original stores the
  controller's index, playback type, two flags and duration, then
  converts and stores the range's start, the range's end, the timer and
  the previous timer, one after the other; each conversion can stop (a
  value that does not fit an `i32` after the scaling). The port fills the
  record's `AnimationRecord` field by field in that order, in the record
  already pushed onto the snapshot, not in a local it pushes at the end.
  Stopping input: a controller whose range end is 1e9 (the record then
  holds the range's start and not its end). Q-g2-42 covers what the
  specification can compare of a stopped save.
- **X21 (O8), staging in place.** The original prepares a record for the
  live actor inside the blob: it writes the live marker and controller id
  into the record, gives the record a new path follower, respawn record
  and extra data blocks, and then copies the record's 0x9C bytes over the
  actor. The record's bytes are compared after the call. The port does
  the same on the `Snapshot`: `restore_snapshot` takes `&mut Snapshot`,
  `apply_record` stages on `record.actor` and assigns a clone of it to
  the live actor. The caller drops the snapshot afterwards, as the
  original frees the blob.
- **X22 (O2).** `StorePolicy` and `SnapshotEntry` are enums: the
  original's functions return only the listed values and the callers
  have no branch for others.
- **X23 (O4).** "Has an animation" has one test in the saved record (its
  own bit): `Option<AnimationRecord>`. The follower and the respawn
  record are present exactly when the saved actor's id bits are not 0:
  `Option`, with the id bits kept in the saved actor as they were (O10:
  they travel in the actor's bytes). **[A]** Both agree in every snapshot
  the game makes; `apply_record` tests the `Option`.
- **X24 (O13).** `cutscene_playing`, `cutscene_runs`,
  `ending_cutscene_runs`, `map_has_lens_flare`, `intro_text_seen`,
  `spawn_intro_text` return `bool`; `map_level`, `map_record`,
  `collected_count`, `item_count`, `special_sequence`, `cutscene_map`,
  `cutscene_id`, `level_feature` keep the integer.

## 3. State (ids T…)

| Id | Original | Class | Becomes |
|---|---|---|---|
| T50 | the blob the snapshot is appended to (the caller's heap block) | the caller's state (`world::manager::map_state_store`) | a `Snapshot` value the caller keeps |
| T51 | the write pointer, the size, the counts of `subaddiestore_0` | scratch | locals; the counts are the vectors' lengths |
| T52 | the address of `_chbaddiesetup_entrypoint_8`, `_chjiggygamenew_entrypoint_1`, `_suautobaddies_entrypoint_2` as data | function pointers | `spawn_at_words::<W>` (a `DeferredHook`), `MinigameWorld::jiggy_challenge_hook()`, `hand_over_items::<W>` |

Neither TU has globals or initialised data.

## 4. Types (ids T…)

Compiled in `workers/p4a/g2/src/snapshot.rs`.

```rust
pub struct Snapshot { pub records: Vec<ActorRecord>, pub placements: Vec<u32> }   // N27
pub struct ActorRecord {
    pub actor: Actor,                              // +0x00: the actor as saved, handles cleared (F136)
    pub marker: MarkerRecord,                      // packed into +0x9C, +0xAC, +0xAE
    pub animation: Option<AnimationRecord>,        // +0x9C to +0xAF; X23
    pub path_follower: Option<PathFollowerState>,  // 0x48 bytes behind the record
    pub respawn: Option<RespawnRecord>,            // 0x18 bytes behind that
}
pub struct MarkerRecord {
    pub kind: u16,              // the marker's ten bits
    pub number: u16,            // the stamp's 15 bits
    pub touches_triggers: bool,
    pub collidable: bool,
    pub prop_solid: bool,
    pub target_classes: u8,     // the low six bits of the marker's class mask (the original saves six of eight)
    pub outside_cubes: bool,
    pub slot_flag: bool,        // bit 0 of the marker's halfword at +0x1A (Q-g2-41)
}
pub struct AnimationRecord {
    pub index: u16,             // 14 bits
    pub playback: u8,           // 3 bits; 0 leaves the controller's type
    pub direction: bool,        // func_8008B28C / func_8008B188
    pub smooth: bool,           // func_8008B29C / anctrl_setSmoothTransition
    pub duration: f32,
    pub range_start: i16, pub range_end: i16,      // fractions scaled by 32768, as stored
    pub timer: i16, pub previous_timer: i16,
}
pub struct PathFollowerState(pub [u8; 0x48]);      // until `subsystems::paths` (4b) types it
pub enum StorePolicy { Skip, Full, PlacementOnly }
pub enum SnapshotEntry { Record(usize), PlacementOnly }
```

- The extra data blocks need no field: they are `record.actor.local_data`
  (owned buffers, stage F's A5); the blob's three sizes and bytes are
  their serialisation.
- Derives: `Clone, Debug, PartialEq` (`Default` for `Snapshot`,
  `MarkerRecord`, `AnimationRecord`); `Copy` for the two small records
  and the enums.
- The bools are single bits the original copies as bits (O1 holds: every
  writer stores 0 or 1 and no reader takes the byte as a number).
- `Marker` (C4's type) gets `slot_flag(&self) -> bool`,
  `set_slot_flag(&mut self, bool)`, and `MarkerPacked` the class mask's
  accessors are group 3's (interface plan §4.1: bits 8..1 of +0x28);
  this plan calls them `target_classes() -> u8` /
  `set_target_classes(u8)`.
- `Actor` gets `has_local_data(&self) -> bool` (F139).
- Catalogue entries: `Snapshot`, `ActorRecord` (origin
  `overlays/su/baddie/store.c`, the record of 0xB0 bytes; aliases the
  `SS…` and `SB…` views of the file), `StorePolicy`.

## 5. Functions (ids F…)

### 5.1 `auto_spawn.rs`

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F125 | `suautobaddies_0` | `spawn_system_actors<W>(world)` | ported | C100 | fixed |
| F126 | `suautobaddies_1` | `broadcast_cutscene<W: ActorWorld + CutsceneWorld>(world)`; replaces `PendingFramework::auto_spawn` (whose name described another function) | ported | C101 | fixed |
| F127 | `func_80800104` | private `spawn_intro_text<W>(world)` | ported | C102 | preferred |
| F128 | `func_80800194` | private `spawn_story_actor<W>(world)` | ported | C103 | preferred |
| F129 | `func_80800258` | private `resume_quiz<W>(world)` | ported | C104 | preferred |
| F130 | `func_80800298` | private `spawn_origin_actor<W>(world)` | ported | C105 | preferred |
| F131 | `func_8080036C` | private `schedule_item_hand_over<W>(world)` | ported | C106 | preferred |
| F132 | `func_808003DC` | private `spawn_lens_flare<W>(world)` | ported | C107 | preferred |
| F133 | `suautobaddies_2` | `hand_over_items<W: CollectiblesWorld + TimerWorld>(world)` | ported; schedules itself (compiled) | C108 | fixed |
| F134 | `suautobaddies_3` | `spawn_all_jiggies_actor<W>(world)` | ported | C109 | fixed |

Each rule is the original's condition, in its order, and one effect. The
bounds of F125 are the union of the rules' (the scratch crate's
`AutoSpawnWorld` lists them; the port names them on each function).
Constants, private to the file unless marked: the five actor ids as
`ActorId` constants (`STORY_ACTOR`, `ORIGIN_ACTOR`, `SECTION_ACTOR`,
`LENS_FLARE`, `ALL_JIGGIES_ACTOR`; Q-g2-43), the two items of the
hand-over, the jiggies' category and count, the delay of 1.5 seconds; the
progress flags as `GameFlag` constants and the five maps as `MapId`
constants, named after the header (`include/gameflags.h`,
`include/maps.h`; the five flags have no meaning in their names:
Q-g2-43).

### 5.2 `kit/store.rs`, `snapshot.rs`

| Id | Original | Rust item | File | Kind | Row | |
|---|---|---|---|---|---|---|
| F135 | `subaddiestore_0` | `take_snapshot<W>(world) -> Snapshot` | store | ported: three passes, as the original (count, records, placements) | C110 | fixed |
| F136 | `func_808004FC` | `save_record<W>(world, actor: ActorIndex, snapshot: &mut Snapshot)` | snapshot | ported | C114, X20 | fixed |
| F137 | `func_80800AD8` | `save_placement<W>(world, actor: ActorIndex, snapshot: &mut Snapshot)` | store | ported | C115 | fixed |
| F138 | `func_808003AC` | `count_entries<W>(world) -> (usize, usize)` (records, placements) | store | ported without the byte count; `take_snapshot` reserves the two vectors with it | C113 | fixed |
| F139 | `func_80800F98` | `Actor::has_local_data(&self) -> bool` | (`array.rs`) | ported | C119 | fixed |
| F140 | `func_80800FD0` | – | – | dropped: it walks the blob; the records are a `Vec` | C119 | fixed |
| F141 | `func_80801054` | `Snapshot::find(&self, placement: u32) -> Option<SnapshotEntry>` | store | ported (O6: the record is the entry's index) | C118 | fixed |
| F142 | `func_80800330` | `has_no_live_actor<W: ActorWorld>(world: &W, record: &Actor) -> bool` | store | ported | C112 | fixed |
| F143 | `func_80800260` | `store_policy<W>(world, actor: ActorIndex) -> StorePolicy` | snapshot | ported | C117 | fixed |
| F144 | `subaddiestore_1` | `restore_snapshot<W>(world, snapshot: &mut Snapshot)` | snapshot | ported; the original's first parameter is unused and not ported | C111, X21 | fixed |
| F145 | `func_80800B24` | `apply_record<W>(world, record: &mut ActorRecord, actor: ActorIndex)` | snapshot | ported, split (§6) | C116 | fixed |

Contracts:

- F143: `Skip` without a marker, for an actor not in the snapshot
  (`BehaviourFlags::in_snapshot`) or marked for deletion; a cutscene-only
  actor is `Full` while a cutscene runs whose map is not this map, else
  `Skip`; a kind with `KindFlag::PLACEMENT_ONLY_IN_SNAPSHOT` is
  `PlacementOnly`; every other actor `Full`.
- F136: does nothing unless the policy is `Full` (the policy is asked
  again, as the original does: the calls are logged). Saves a copy of
  the actor with these cleared: marker, partner, link, the loop sound,
  the vertex instance, the surface attachment, animation, floor, mesh
  effect, `resources_acquired`, `remove_hook_run`, behaviour bits 31 and
  18.
- F141: the first record with the placement number, else the first equal
  placement, else `None`.
- F144: first loop over the live actors with a placement number: a
  record is applied unless the record is cutscene-only and no cutscene
  plays; a placement-only entry leaves the actor; an actor without an
  entry is marked for deletion unless it is cutscene-only or its kind
  has `KindFlag::KEPT_BY_SNAPSHOT`. Second loop over the records, in
  order: a record without a live actor is spawned again at its saved
  position and yaw (`spawn_at_point`) and applied to the new actor.
  Panics if that spawn fails.

### 5.3 World traits: what the unit adds (R-up) — fixed

| Trait | Method | Original |
|---|---|---|
| `CutsceneWorld` | `cutscene_playing(&mut self) -> bool` | `glcutDll_1` |
| | `cutscene_map(&mut self) -> i32`, `cutscene_id(&mut self) -> i32` | `glcutDll_8`, `_18` |
| | `cutscene_runs(&mut self, cutscene: i32) -> bool`, `ending_cutscene_runs(&mut self) -> bool` | `glcutDll_19`, `_20` |
| `SessionWorld` | `in_special_sequence(&mut self) -> bool`, `special_sequence(&mut self) -> u8` | `func_800A9C98`, `func_800A9CD0` |
| | `in_story_mode`, `in_replay_mode` | `func_800D3934`, `func_800D395C` |
| | `replay_entry_unlocked(&mut self, entry: i32) -> bool` | `gcfrontend_3` |
| `UiWorld` | `intro_text_seen(&mut self) -> bool`, `spawn_intro_text(&mut self, always: bool) -> bool` | `gcintrotext_1`, `chintrotext_2` |
| `SceneWorld` | `level_feature(&mut self, mask: i32) -> i32`, `map_record(&mut self, map: MapId) -> Option<MapRecordRef>`, `map_level(&mut self, map: MapId) -> LevelId` (P2-13: 4b-1's forms), `map_has_lens_flare(&mut self) -> bool` | `gclevel_4`, `gcsectionDll_2`, `_4`, `chlensflare_0` |
| | `section_flag` | `gcsectionDll_3`: fixed by the interface plan (group 3) |
| `CollectiblesWorld` | `collected_count(category: i32) -> i32`, `item_count(item: i32) -> i32`, `set_item_count(item: i32, count: u32, show: bool)` | `func_800D035C`, `func_800D1A04`, `func_800D1864` |
| `MinigameWorld` (new) | `resume_quiz(&mut self)` | `suquiz_27` |
| | `jiggy_challenge_hook(&self) -> DeferredHook<Self>` | the address of `_chjiggygamenew_entrypoint_1` (R-kinds: a hook value, not a call) |
| `TimerWorld` | `call_after(&mut self, delay: f32, hook: fn(&mut Self))` | `func_800C9DAC` |
| `PathWorld` | `path_follower_state(&mut self, actor: ActorIndex) -> PathFollowerState` | `func_80105494` and the copy of its 0x48 bytes |
| | `restore_path_follower(&mut self, staged: &mut Actor, state: &PathFollowerState)` | `func_8010556C` on the staged actor (it stores the new id in it) and the copy into the follower |

`ProgressWorld` is in `spawn_respawn.md` §5.4. The current map is group
3's `WorldCore::map()` (a field read, not a call). `MapId` is declared by
group 3 with it (the catalogue has the type); if it is not, this unit
declares `MapId(pub u16)` in `world/manager.rs` as `GameFlag` is
(Q-g2-4).

## 6. The cut

- `auto_spawn.rs`, `kit/store.rs`, `snapshot.rs` as §5.
- `apply_record` (125 lines in the original) calls, in order:
  1. `stage_components<W>(world, record: &mut ActorRecord, actor:
     ActorIndex)`: the live marker and animation id into the staged
     actor; the live follower and respawn record released; the saved
     follower (`restore_path_follower`) and respawn record
     (`acquire` through `wants_respawn`, then the saved record's content)
     given to the staged actor;
  2. the assignment of the staged actor to the live one (the extra data
     blocks go with it);
  3. `restore_animation<W>(world, record: &ActorRecord, actor)`: with a
     saved animation the controller is acquired if missing and set in the
     original's order (playback type if not 0, index, direction, smooth,
     duration, the timers clamped into the range, timer, range, start,
     previous timer, timer again); without one a live controller is
     released;
  4. `restore_marker<W>(world, record: &ActorRecord, actor)`: the
     number, the prop's solid bit (set, never cleared: group 3's
     accessor), triggers and collidable, `activated` and the frame flag
     cleared in the actor, the class mask, `outside_cubes`, the slot
     flag, and the marker's sync.
- `save_record` (85 lines): the entry point saves the actor and the
  marker's part; `save_animation(controller: &AnimationController,
  record: &mut ActorRecord)` (X20) and the three optional parts follow.
- Repeated block: the loop over all actors appears six times (stage F's
  cursor loop, three lines); no helper, as in stage F's own code.

## 7. Idioms

- `take_snapshot` keeps the original's three passes; the policy runs in
  each (nine calls of the cutscene and kind stubs for three actors). A
  single pass would log a different sequence.
- `func_80801054`'s two `goto` loops are two `position` searches: over
  the records by `actor.ids.placement()`, then over the placements.
- `subaddiestore_1`'s `kind` variable is the lookup's result (a
  `match` on `Option<SnapshotEntry>`, exhaustive).
- The restore's loop over the live actors uses the cursor; the actors the
  second loop spawns are appended behind it and are not visited by the
  first, as in the original (the first loop is finished by then).
- C108: the first branch asks the second item's count only after it has
  handed over the first; the `else` branch asks it without the first.

## 8. Names (ids N…)

| Id | Concept | Word |
|---|---|---|
| N60 | an actor saved in full | **record** (`ActorRecord`); saved by number only: a **placement** entry |
| N61 | preparing a record for the live actor inside the snapshot | **stage**, the **staged** actor |
| N62 | what decides how an actor is saved | **store policy** |
| N63 | territory bit 17 | **cutscene-only** |
| N64 | behaviour bit 17 | **in snapshot** |
| N65 | the actors the auto-spawn makes | **system actors** |

Symbols: §5. `PendingFramework::auto_spawn` is renamed with its port
(F126).

## 9. For the specification and the adapter

- **Runner (P1-01):** the snapshot's blob and the staged objects are
  written with the runner's steps of VERIFICATION §3 (I20 to I27):
  served-heap blocks on the candidate side, scratch blocks allocated
  and freed in one call (`skip_scratch`), nullable `ptr` fields; where
  a row below said a path waits for the runner, the case uses them.

- **Auto-spawn:** every callee of §2.1 is a stub (`"random_bool"` or an
  integer with specials: the level 0xC, 0xD, 0xE; the count 89, 90, 91;
  `func_800A9CD0` 0, 1, 2; the map with the five special maps as
  specials). The queue is the state of `spawn_respawn.md` §9. The pushed
  hooks are compared as callbacks.
- **Snapshot, save:** the actor array with markers, an animation pool
  (group 1's layout), the respawn pool, extra data blocks on the served
  heap; the result is the reallocated block. The adapter serialises the
  `Snapshot`: the two counts; per record the actor's bytes (stage F's
  `model::actor_bytes`, with the extra data handles of the live actor it
  came from), the packed marker and animation bits, the follower's
  bytes, the respawn record, the three sizes and the blocks' bytes; then
  the placement numbers. Bits of +0x9C to +0xAF that the original does
  not write are zero (the served heap zeroes a new block).
- **Snapshot, restore:** the blob is an input object; the adapter decodes
  it (records by the same layout, presence by the saved actor's id bits)
  and encodes the staged snapshot after the call (X21).
- **Specials:** placement number 0 (never matched, always respawned); a
  record and a placement entry with the same number (the record wins);
  counts 0; the saved playback type 0; saved timers 0, 0x7FFF, 0x8000,
  0xFFFF (unsigned scaling) with ranges that clamp them; the class mask
  with bits 6 and 7 set (lost on the way).
- **Stopping inputs:** X20; a saved yaw of NaN in a record that is
  respawned.
- **Reported, not designed around:** an input object whose image after
  the call is derived by the adapter from a staged Rust value is costly
  (X21); a harness option "this object's image after the call is not
  compared" would let `restore_snapshot` take `&Snapshot` (Q-g2-40).
- **Unit tests only:** `Snapshot::find`; the policy's table; the timer's
  later call of `hand_over_items`.

## 10. Considered and rejected

- **Porting the blob** (a `Vec<u8>` with offsets): the layout is a
  serialisation, not game state; REVIEW_CRITERIA §4.7. The adapter owns
  the byte form.
- **`restore_snapshot(&Snapshot)`:** X21; the staged bytes are compared.
- **One pass over the actors in `take_snapshot`:** the policy's stub
  calls are logged per pass (§7).
- **A field for the extra data in `ActorRecord`:** the saved actor owns
  the buffers already.
- **`enum` for the respawned actor's id or a typed `MapId` enum:** O2;
  maps and actor ids are open sets with constants.
- **A table of rules `(condition, actor id)` for the auto-spawn** (the
  mapping's note): the seven rules have seven different effects and
  conditions with side effects (flags set and cleared, a timer); seven
  small functions read better than a table of closures.

## 11. Open questions

- **Q-g2-40 (author; harness).** The restore stages in the snapshot
  because the original stages in the blob and the blob is compared.
  Options: (a) as planned (`&mut Snapshot`, X21); (b) the harness learns
  to skip an object's image after the call, and `restore_snapshot` takes
  `&Snapshot` and stages in a local. Recommendation: (a) now; (b) is the
  better code if the runner change is cheap, since the caller frees the
  blob right after.
- **Q-g2-41 (author). The marker's bit 0 of +0x1A** is saved and
  restored and has no other user in 4a (`MarkerRecord::slot_flag`).
  Recommendation: accept the provisional name.
- **Q-g2-42 (author, O5). A save that stops** leaves the blob's header
  with the full counts and the records unfinished; the `Snapshot`'s
  lengths cannot say that. Options: (a) the specification keeps the
  controller's floats inside 0 to 1, where no conversion stops, and the
  stopping case of X20 is argued, not compared; (b) `take_snapshot`
  builds into a caller's `&mut Snapshot` whose lengths the count pass
  sets first. Recommendation: (a): the game's controllers hold fractions.
- **Q-g2-43 (author). Names without a meaning:** the actor ids 0x153,
  0x174, 0x374, 0x524 (named after their rule), the progress flags
  0x647, 0x650, 0x6A7, 0x6B6, 0x6E7 (the header calls them unknown), the
  items 0x4B and 0x4C. Recommendation: provisional constants named after
  the rule that uses them; wave 5 renames with the kinds.
- **Q-g2-44 (against the interface plan, §5.2).** The mapping splits
  `store.c` between `kit::store` and `snapshot`; its assembly review
  suggests one module (`snapshot`), since no kind uses the functions.
  Recommendation: one module `snapshot` (the type, the taking and the
  restoring belong together); the plan follows the mapping until the
  coordinator changes it (the cut is two files either way).

## 12. Checks

- [x] The C of all 21 functions was read in full; each appears once in
      §5 (dropped: 1, the blob walk; the byte count of one is dropped).
- [x] Stop points and wraps filled; "none" checked for the auto-spawn (no
      arithmetic) and the lookups.
- [x] Specials for the comparisons (§9).
- [x] O14: a record is found by index (`SnapshotEntry::Record`); the
      follower's bytes are opaque until 4b.
- [x] O1, O2, O4, O13 cited (X22 to X24, §4).
- [x] The `&mut` parameters cite O8 (X21) and O9 (X20).
- [x] Greps: `MapId`, `GameFlag` (catalogue only, no Rust type yet),
      `AnimationController`'s getters and setters (all ported in
      `bt_render::animation::controller`), `clamp` (`func_800F0D50`,
      `bt_core::math::scalar`), `TimedCall` (`bt_core::time`).
- [x] `apply_record` and `save_record` have their helpers.
- [ ] Names: provisional ones in Q-g2-41, Q-g2-43.
- [x] No initialised data in either TU.
- [x] No function body, no formula, no quoted C.
- [x] Compiled (`workers/p4a/g2/src/{snapshot, population, world}.rs`;
      the auto-spawn's signatures are in `population.rs`).
- [ ] Not checked: the assembly review's remark that an earlier
      decompilation of `subaddiestore_1` inverted a test (the plan
      follows the present C: a record is applied unless it is
      cutscene-only and no cutscene plays); the adapter's cost for the
      blob (§9).
