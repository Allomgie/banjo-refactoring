# Plan: `bt_game_core::collectibles` (from `core2/1EA9160.c`; the registry, decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5a-5), updated 2026-11-21.**
> Cut into 11 units (293 functions): this plan (46, the registry and the
> module's shared types), `collectibles_inventory.md` (21 + 4 dropped),
> `map_setup.md` (16), `jiggy.md` (39), `jinjo.md` (24), `nests.md` (47),
> `pickups.md` (21), `pickup_kinds.md` (34), `stop_n_swop.md` (11),
> `glowbo.md` (18), `honeycomb_energy.md` (16). Group-wide questions are
> in §11 of this plan. Read in full: all 22 TUs of the scope
> (`core2/1EA9160.c`, `core2/1EAAD80.c`, `gc/collectDll.c`, `ch/jigsaw.c`,
> `ch/jigsaw/collect.c`, `ch/jigsaw/dance.c`, `ch/jigsaw/bitcont.c`,
> `ch/dummyjigsaw.c`, `ch/jinjo.c`, `ch/jinjovillagecamera1.c`,
> `ch/nests.c`, `ch/pickups.c`, `ch/doubloon.c`, `ch/bigtopticket.c`,
> `ch/eatopage.c`, `ch/honeycarrier.c`, `ch/transparencypot.c`,
> `ch/beanstalkseed.c` (whole TU; the seed only planned), `ch/icekey.c`,
> `ch/secreteggs.c`, `ch/bkcart.c`, `ch/glowbo.c`, `ch/honey.c`).
> **Done: all 11 plans and their declarations** (`cargo check` clean in
> `workers/p5/g5a5`, without override: the snapshot's
> `bt-audio/src/engine/sndplayer.rs`, read as NUL bytes earlier the same
> day, reads correctly now). The group report is this plan's last section.
> Answers applied (2026-12-12): Q-5a5-1 to Q-5a5-13 (P1-24, P2-01,
> P2-31, P2-34, P2-26, P3-05, P2-02, P2-10, P3-09, P2-33), P1-03 (the
> message names), P2-17 (`glowbo::release_to_host`, the jiggy's
> `travel_step`), P2-25 (`clear_activity_radius`), P4-01
> (`enable_timer`); `cargo check` of `g5a5`: see `wave5/APPLY_A.md`.
> Round 2 (2026-12-13): P2-17 settled (APPLY_ROUND2 D6): the owner's
> name `spawn_collectible_now` (F9) stands; 5b-3 renames its call.
> Open: none.

## 1. Summary

The registry of the placed collectibles: nine categories (T10), each a
numbered range with a ROM record per item, two progress flags per item
(collected; spawned, from a per-item byte, 0 for "no flag"), the ten
movable jiggies of the current world (slot = index − first jiggy), the
Jinjo families' shuffle, the per-world counts, the spawn of a collectible
actor (directly or through the deferred calls), and the lights of nine
jiggies. The module's root also homes T10 to T13 (5-0 §4), the item ids
and the category constants. Its service trait `CollectiblesWorld` is what
every caller outside the core module reaches (R-reach); the inventory's
and the map set-up's methods are on the same trait (one service per
module, 4b §3.1).

## 2. Contract (ids C)

"cat" is the category, "idx" the item's number; "flag(c)" the collected
flag (`D_8011AF04[cat] + idx − 1`), "spawn flag" `D_8011AF28[cat] + byte − 1`.

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_800CF870`, `func_800CF87C` | w/r `first_jiggy` | – | none | -1 none | – |
| C2 | `func_800CF888`, `func_800CF8D0` | ROM pair tables | – | none | – | any (idx, cat); [D] the end test reads the next table's first halfword × 0 |
| C3 | `func_800CF918`, `func_800CFA70` | ROM light table (9 rows) | – | none | -1 none | `CFA70`: K&R, both arguments pass through [D] |
| C4 | `func_800CF9E4` | ROM light row | `CF918`; `LightServices::set_light_radii`, `set_light_colour`, `set_light_flags` (`subsystems::effects::lights`; `C8D4C`, `C8E84`, `C8F64`) | none | -1 row: reads the row before the table (O9 not: in-bounds bytes of the previous table [A]) | rows −1..8; A: lighting slot |
| C5 | `func_800CFA90` | r/w flags 0x6A0, 0x379, 0x37A; w `jinjo_families` | `progress_flag`, `set_progress_flag`, `replace_progress_flag` (`DA9E4`), `progress_counter(first, 5)` (`DA564`), `set_progress_counter` (`DA7A8`), `Rng::save_seeds`, `set_primary_seed`, `next_int_in`, `restore_seeds` (`DC330`, `DC324`, `DC128`, `DC354`; `EngineWorld::rng_mut`) | none | the 5-bit seed | first run vs later; A: `D_8011AB40` family bytes are state (O10 inverse: ROM-initialised) |
| C6 | `func_800CFBC8` | – | `send_message(0x13, idx)`; C2a → `kit::util::reset_activity_radius(world, actor, true)` (`subaddieDll_entrypoint_4`; P2-25's `clear_activity_radius` is main's `reset_activity_radius`); C2b → `send_message(0x12, 1)`; C3 ≠ -1 → `send_message(0x55, 1)` | none | – | 4th argument unused |
| C7 | `func_800CFC5C` | r `first_jiggy` | – | none | -1 | slot 0..9 |
| C8 | `func_800CFC8C`, `func_800D0018`, `func_800D035C` | r records, flags | `progress_flag`; cat 6: `nest_value` (`_chnests_entrypoint_13`, R-up to the content) | none | counts | per world 0..0x1F; cat 6 counts values, not items |
| C9 | `func_800CFFBC`, `func_800D0820`, `func_800D0894` | ROM ranges | – | none | -1 first of an unknown cat | cats 0..8 and other |
| C10 | `func_800D046C`, `func_800D04A0` | r a save image | `saved_flag` (4b F28) | none | -1 → `None` (O4) | [D] `D046C` returns the callee's v0 |
| C11 | `func_800D053C`, `func_800D0594`, `func_800D05E4`, `func_800D0634`, `func_800D0684`, `func_800D0778`, `func_800D07CC` | r/w `movable_jiggies[slot]` | `current_map` (`D053C`); vec3 copy | none | – | cat ≠ 1 or slot -1: nothing / 0; [D] `D0634`'s mask chain |
| C12 | `func_800D06D4`, `func_800D0CC8`, `func_800D129C`, `func_800D1338`, `func_800D13E8` | records, flags | `progress_flag` (`D1338`) | none | 0x10 cat 5; -1 cat 6/other | families 0..8 |
| C13 | `func_800D0908`, `func_800D0A80` | ROM flag bases, record bytes | – | none | 0 = none | – |
| C14 | `func_800D0A9C` | spawn flag | `progress_flag`; `CutsceneWorld::ending_cutscene_runs()` (`_glcutDll_entrypoint_20`; L2 C23's test of the two cutscenes); `SessionWorld::in_replay_mode` (`func_800D395C`) | none | 1 without flag | `is_spawned` (P1-24) |
| C15 | `func_800D0B08`, `func_800D0B38` | spawn flag | `set_progress_flag`, `clear_progress_flag` | none | – | `D0B08`: K&R without arguments [D] |
| C16 | `func_800D0B68` | collected flag | as C14 | none | -1, 0, 1 | value as it is (5-0); `collected_state` (P1-24) |
| C17 | `func_800D0BD4` | collected flag | `set_progress_flag`; cat 1: `ui::set_counter(HUD jiggies, D035C, 0)`; cat 6: `ui::set_counter(HUD notes, D035C, 0)` (`D24E8`); cat 0, 1: `FrameworkWorld::broadcast_message(0xB7, (idx<<16)|cat)` (`func_80101238`) | none | the packed word | – |
| C18 | `func_800D0C78` | – | cat 1: C15, C17, `!silent` → `start_track(5)` | none | – | other cats: nothing |
| C19 | `func_800D0CE0` | – | modes 0, 1, 4, 5, 6: `spawn_bounce_as(row 0x1C..0x20)`; 3: out flag, then 2: `spawn` (`func_80108474`) | none | – | other modes return 0 with the actor unset [D]: `None` |
| C20 | `func_800D0DAC` | `movable_jiggies` (cat 1) | unpack; C19 with the category's actor id; `send_message(0x14)` for cats 0..2, 4, 7; cat 1: C11 store; C6; parent with bit 0 of its +0x18: `MessageReplies::set_pointer` (`func_80101074`), `FrameworkWorld::send_message(parent, messages::RELEASE_HELD, packed)` (`func_8010114C`; 0xD; G5) | none | packed `(idx<<16)|cat` | – |
| C21 | `func_800D0F9C` | – | words → floats; C20 | none | integer coordinates | deferred hook |
| C22 | `func_800D1000`, `func_800D10D4` | spawn flag | C14, C16; C15; C11 `D053C`; with position: C20 / `DeferredCalls::push(C21)`; else stored slot position | none | – | `D10D4` returns the new actor's marker |
| C23 | `func_800D119C` | – | C16, C14; cat 1: `Framework::mark_marker_for_deletion` (`func_800FFA88`), C11 clear; C15 clear | none | – | – |
| C24 | `func_800D1218`, `func_800D1254` | the actor's position | `Actors::of_marker` (`func_80106790`); vec3 copy; `body::sync_marker_rotation` (`func_80103014`, `D1254`) | none | – | no actor: nothing (`None`) |

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_8011AE60` | game state | `Collectibles::first_jiggy: Option<u32>` (T30; -1 = `None`) |
| `D_8012B180`..`B193` (10 × 0x14) | game state | `Collectibles::movable_jiggies: [MovableJiggy; 10]` (T31) |
| the family bytes of `D_8011AB40` (written by C5) | game state, ROM initial value | `Collectibles::jinjo_families: [u8; 45]` (T32); the loader fills it from the ROM |
| the rest of `D_8011AB40`, the other categories' records, `D_8011AF04`, `D_8011AF28`, the ranges, `D_8011AE64`/`6C`/`74`/`84` | initialised data | `CollectiblesData` (T33), read at run time |
| the inventory's counts and capacities | game state | `collectibles_inventory.md` (T40) |
| `D_80127194` (the honey drops) | game state of the content | `honeycomb_energy.md` (5-0 §3.7) |

## 4. Types (ids T)

T10 to T13 as 5-0 §4 names them, completed here (fixed):
`CollectibleCategory(pub u32)` with the nine constants `JINJOS`,
`JIGGIES`, `EMPTY_HONEYCOMBS`, `GLOWBOS`, `CHEATO_PAGES`, `JADE_STATUES`,
`NOTES`, `DOUBLOONS`, `BIG_TOP_TICKETS` (O2: the switches have other
paths); `CollectibleRef { index: u32, category }` with `packed()` and
`unpack(u32)` (C20's word); `ItemId(pub i32)` with the named items
(`inventory`); `Collectibles` (state, T30 to T32 plus `inventory`),
`CollectiblesState` (`collectibles()`, `collectibles_mut()`),
`CollectiblesWorld` (§5). T31 `MovableJiggy { position: Vec3, marker:
Option<MarkerId>, map: i16 }` (raw: `D0594` writes the caller's halfword
into the map field: O3). T33 `CollectiblesData` (ROM rows). T34
`LightRow(pub i8)` is not made: `light_row` returns `Option<u8>` (O4).

## 5. Functions (ids F)

`CollectiblesWorld` methods (R-up rows of 4a, 4b, 4d and wave 5; `&mut
self`). The registry's (this unit):

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | `D0A9C` | `is_spawned(c: CollectibleRef) -> bool` | fixed (P1-24; 5-0's `is_collected` renamed) |
| F2 | `D0B68` | `collected_state(c) -> i32` | fixed (P1-24; 5-0's `spawned_state` renamed) |
| F3 | `D0BD4` | `mark_collected(c)` | fixed |
| F4 | `D0C78` | `collect_jiggy(jiggy: CollectibleRef, silent: bool)` | fixed (P2-31). Main keeps 4d L4's `FixupServices::collect_jiggy(jiggy: i32)` without `silent` (W-15's L4 change was not made): bt_game's forwarding calls this with the jiggy category and `silent = true` |
| F5 | `D035C` | `collected_count(category: i32) -> i32` | on main (`actors::framework::world::CollectiblesWorld`, i32 as main; Q-PC5-1) |
| F6 | `D0018` | `collected_in_world(category, world: i32) -> i32` | fixed (4d S2) |
| F7 | `CFC8C` | `located_in_world(category, world: i32) -> i32` | fixed |
| F8 | `D1000` | `spawn_collectible(c, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>)` | fixed (5-0) |
| F9 | `D10D4` | `spawn_collectible_now(c, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>) -> Option<MarkerId>` | fixed |
| F10 | `D119C` | `despawn_collectible(c)` | fixed |
| F11 | `D0634` | `collectible_marker(c) -> Option<MarkerId>` | fixed |
| F12 | `D1218`, `D1254` | `collectible_position(c) -> Option<Vec3>`, `move_collectible(c, position: &Vec3)` | fixed |
| F13 | `D0CC8`, `D129C`, `D1338` | `jinjo_family(jinjo: u32) -> u32`, `jinjos_total(family: u32) -> i32`, `jinjos_found(family: u32) -> i32` | fixed (4d L4's names as on main: `FixupServices::jinjos_total`, `jinjos_found`) |
| F14 | `D13E8` | `notes_before_world(category, world: i32) -> i32` | fixed |
| F15 | `D05E4`, `D0778` | `set_jiggy_marker(jiggy: u32, marker: Option<MarkerId>)`, `set_jiggy_position(jiggy: u32, position: &Vec3)` | fixed |
| F16 | `CFA70`, `CF9E4` | `light_row(c) -> Option<u8>`, `set_up_light(c, light: LightId)` (`bt_render::lighting::light_list::LightId`; the bound takes `LightServices`) | fixed |
| F17 | `D046C`, `D04A0` | `collected_in_save(save: &[u8], c) -> Option<bool>`, `count_in_save(save: &[u8], category) -> i32` | fixed |

**Main at `bc2b2fe` (plan check 2026-12-19).** `CollectiblesWorld` already
exists on main, in `actors::framework::world` ("Up-calls into
`collectibles`"), with nine methods and i32 arguments:
`register_map_collectibles()` (F52), `collected_count(category: i32) -> i32`
(F5), `item_count(item: i32) -> i32` (F30), `set_item_count(item: i32,
count: u32, show: bool)` (F32), `item_counter(item: i32) -> i32` (F37),
`add_to_counter(counter: i32, amount: i32)` (F31), `set_infinite(item: i32,
on: i32)` (F33), `set_capacity(item: i32, capacity: i32, on: i32)` (F34),
`base_capacity(item: i32) -> i32` (F36). Its users: `framework::population`,
`framework::auto_spawn`, `kit::item_exchange`, `subsystems::cheats`. This
unit moves the trait to `collectibles` (`framework::world` re-exports it, as
it does with the player's traits), keeps those nine methods as they are and
adds the others of F1–F17 and of the inventory and the map set-up (Q-PC5-1:
main's names and types against the plans'). Other wave-4 modules reach the
same functions through their own up-call traits, which bt_game forwards:
`FixupServices` (`subsystems::progress::fixups`), `PauseMenuServices`,
`WorldUnlockServices`, `PathScriptServices`, `JiggyDanceServices`,
`MapStoreServices`, `CubeGridWorld`, `SaveProviders`, `AbilityActionsWorld`,
`SpendWorld`, `EggItemsWorld`, `EggCycleWorld`, `AnswerWorld`
(the table in §13).

Free functions of the module (state or core callers only; `W:
CollectiblesState + …`): F20 `CF870`/`CF87C` (methods of `Collectibles`:
`set_first_jiggy`, `first_jiggy`), F21 `CF888`, `CF8D0`, `CF918`,
`CFFBC`, `D0820`, `D0894`, `D0908`, `D0A80`, `D06D4`, `CFC5C`, `D0684`,
`D07CC`, `D053C`, `D0594` (methods of `CollectiblesData` or
`Collectibles`), F22 `CFA90` `shuffle_jinjo_families(world) -> i32`, F23
`CFBC8` `announce(world, actor, c)`, F24 `D0B08`/`D0B38`
`set_spawned(world, c, bool)`, F25 `D0CE0` `spawn_actor(world, actor_id,
position, mode) -> Option<ActorIndex>`, F26 `D0DAC` `spawn_packed(world,
c, position, mode, parent) -> Option<MarkerId>`, F27 `D0F9C`
`spawn_deferred(world, words: &[u32])` (a `DeferredHook<W>`). All ported.

## 6. The cut

One unit with the module root: the registry's functions call each other
in one direction only (counts → flags → records); the inventory and the
map set-up are files of the same module with their own plans.

## 7. Idioms

The per-category `switch`es over `(idx, cat)` become `match` on the
constants with a default arm (O2). The packed word of C20 is
`CollectibleRef::packed()`; the movable-jiggy guard (cat 1 and a slot) is
one helper `movable_slot(c) -> Option<usize>`.

## 8. Names (ids N)

N1 F1 `is_spawned`, F2 `collected_state`, as the bodies read (P1-24;
5-0 §5.2 and every plan citing the old names change). N2 categories
plural (5a-1's `JADE_STATUES`). N3 `notes_before_world` (the index before
a world's first note nest). N4 `MovableJiggy` (the ten slots). N5 the
content's family struct is `CollectibleKinds` (`Content::collectibles`),
so it does not clash with the core's state `Collectibles`.

## 9. For the specification and the adapter

Adapter: `D_8011AE60`, `D_8012B180` (positions, markers by pointer, map
halfwords), the family bytes of `D_8011AB40` (written back into RDRAM),
flags through `subsystems::progress`. Stop points: none of the unit's.
Verification hooks: none beyond the trait.

## 10. Considered and rejected

R1 an enum for the category (rejected: O2, the switches have default
paths and callers pass computed values). R2 splitting `CollectiblesWorld`
into registry and inventory traits (rejected: 4b §3.1, one service per
module; 4a g3 and 4c g6 already bound one trait). R3 the movable jiggies
as a map by index (rejected: the slot order is the save layout of
`map_setup`).

## 11. Open questions (ids Q)

Group-wide list (the unit plans add theirs below their own §11).

- **Q-5a5-1 (against 5-0 §5.2, the names).** `D0A9C` reads the *spawned*
  flag (1 without a flag, or in the two cutscenes or a replay) and
  `D0B68` the *collected* flag (-1 without one); `D10D4` spawns only if
  `D0A9C` is 0, `gccollectDll_5` clears the spawn flag of the items with
  `D0B68` 0 and `D0A9C` 1. 5-0's `is_collected` (`D0A9C`) and
  `spawned_state` (`D0B68`) are swapped. Planned as 5-0 names them.
  Recommended: `is_spawned` (`D0A9C`) and `collected_state` (`D0B68`),
  applied in the callers' plans (5a-1, 5c-6 stand-ins).
  **Answered (2026-12-12, P1-24):** renamed `is_spawned` and
  `collected_state` as this plan reads them; every plan citing the old
  names changes (F1, F2).
- **Q-5a5-2 (against 5-0 §5.2, `add_items`).** 5a-1 and 4c g6 call
  `show_item` (`D1824`) and `use_item` (`D1804`). Planned as 5-0 says:
  one `add_items(item, delta)`; the two forms are `add_items(item, 0)`
  and `add_items(item, -1)` (aliases on the method). Recommended: so.
  **Answered (2026-12-12, P2-01):** one `add_items(item, delta)` with
  the two forms `add_items(item, 0)` and `add_items(item, -1)` (aliases);
  the delta stays signed.
- **Q-5a5-3 (against 4d L4's P4-15 row).** `collect_jiggy` needs the
  third argument (`silent`: no jingle; `gamefix` passes 1, the kinds 0).
  Planned with it. Recommended: so.
  **Answered (2026-12-12, P2-31):** `collect_jiggy` with `silent` (4d
  L4's row changes; wave-4 change: work item W-15).
- **Q-5a5-4 (against 4d L7).** `store_map_collectibles(data: &mut
  Vec<u8>)` and `restore_map_collectibles(data: &[u8]) -> usize` (no map:
  the original reads the current map; the restore returns the bytes it
  read, so the actors' snapshot starts after them). `collect_cube`
  becomes `set_up_cube_collectibles(cube: CubeRef)`. Recommended: so.
  **Answered (2026-12-12, P2-31):** the store, restore and cube
  signatures without a map, as planned (wave-4 change: work item W-15).
- **Q-5a5-5 (to the coordinator, the cut).** `gc/collectDll.c` is planned
  in `bt_game_core::collectibles::map_setup` (its callers are core: 4a g2,
  4d L7; it spawns by actor id, no content type). Recommended: so.
  **Answered (2026-12-12, P2-34):** accepted: `gc/collectDll.c` in the
  core (`map_setup`); the mapping row moves (P4-05; work item W-18).
- **Q-5a5-6 (against 4b-4 cheats).** The item constants (`EGG_ITEMS`,
  `RED_FEATHERS`, `GOLD_FEATHERS`) move to `ItemId`'s home (5-0 §4.3);
  4b-4 names them from there. Recommended: so.
  **Answered (2026-12-12, P2-26):** as planned: the egg and feather
  items go to `ItemId`; 4b-4 names them from there (wave-4 change: work
  item W-8).

In the unit plans: Q-5a5-7 (`jiggy.md`, to 5d-3), Q-5a5-8
(`map_setup.md`, demand on 4d L4), Q-5a5-9 (`jinjo.md`, dialog
callbacks), Q-5a5-10 (`nests.md`, the toucher), Q-5a5-11
(`stop_n_swop.md`, to 5a-1: `IceKey`), Q-5a5-12 (`glowbo.md`,
`GlowboWorld`'s home), Q-5a5-13 (`honeycomb_energy.md`, the stage F
edit); all answered there (2026-12-12). The N-15 helper is `pickups.md`
D1.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: the ranges and flag numbers per category; `CFC5C` at the slot
bounds; `D0B68` at flag 0; `CFA90` first run vs repeat (seed restored).
The registry's fuzz domain: (idx, cat) over the ranges ±1 and cats 0..9.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The contract rows of this group name many callees by a descriptive name.
Where main has the item under another name, main's name holds; the
porter uses this table (the unit plans' §13 add their own rows). Paths
below `bt_game_core` unless a crate is named.

| The plans' name | Original | Main's item |
|---|---|---|
| `may_collect` (jiggy, pickup_kinds: the area test) | `func_8010A6B0` | `subsystems::collision::area::player_sees_actor(world, actor, player)` |
| `may_collect` (honeycomb_energy, nests, pickup_kinds: the player's state) | `func_800F4B4C` | `PlayerWorld::state_lacks_trait_200000(player)` |
| `delete_by_marker` | `func_800FFA88` | `Framework::mark_marker_for_deletion(marker)` (`actors::framework::manager`) |
| `clear_activity_radius(everywhere)` (P2-25) | `subaddieDll_entrypoint_4` | `actors::framework::kit::util::reset_activity_radius(world, actor, everywhere: bool)` |
| `kit::is_on_route` | `subaddieDll_entrypoint_1` | `kit::util::assign_territory_here` |
| `kit::route::reset`, `at_node`, `pick_next` and the other route calls | `subaddierouteDll_entrypoint_1` to `_7` | `actors::framework::kit::route`: `acquire_route` (`_1`), `release_route` (`_2`), `SteerResult::reset` (`_3`), `is_turn_frame` (`_4`), `turn_after_step` (`_5`), `turn_randomly_unless_blocked` (`_6`), `steer` (`_7`); the porter takes the item of the entry point the C calls |
| `play_fanfare`, `start_fanfare` | `func_800FC6B0` | `MusicWorld::start_track_if_free` |
| `start_track` | `func_800FC660` | `MusicWorld::start_track` |
| `fade_track`, `restore_track`, `set_track_volume` | `func_800FCAE0` and kin | `MusicWorld::fade_track(track, volume, step)` and the other `MusicWorld` methods |
| `new_light`, `set_light_position`, `set_light_colour`, `set_light_radius`, `free_light` | `func_800C8A98`, `C8CB8`, `C8E84`, `C8D4C`, `C8B84` | `subsystems::effects::lights::LightServices::allocate_light`, `set_light_position`, `set_light_colour(&IntRgb)`, `set_light_radii([f32; 2])`, `free_light`; `LightId` is `bt_render::lighting::light_list::LightId` |
| light fades (`chlightfader_1`) | `_chlightfader_entrypoint_1` | `EffectsWorld::fade_out_light` |
| `emit_preset` | `func_800BBCB8` | `ParticleWorld::create_from_script` |
| sparkle, twinkle | `_fxsparkle_entrypoint_1`, `_fxtwinkle_entrypoint_1`, `_0` | `EffectsWorld::spawn_sparkle(position, kind)`, `spawn_twinkle(position, sprite)`; `subsystems::effects::sparkle::spawn_gold_twinkle` |
| `update_animation` | `func_80105834` | `subsystems::paths::follower::follow_path` |
| `autobaddies_notice` | `_suautobaddies_entrypoint_3` | `actors::framework::auto_spawn::spawn_all_jiggies_actor` |
| `spawn_at`, `spawn_at_actor` | `func_80108C90`, `func_80108474`, `func_80108528` | `actors::framework::spawn::spawn`, `spawn_at_point` (both of the latter) |
| `defer_message`, `queue_message` | `func_80108B04` | `spawn::defer_message(world, actor, argument: u32)` |
| `push_deferred` | `_chbaddiesetup_entrypoint_0` | `actors::framework::deferred::push` |
| `set_collidable(on)` | `func_8010A570`, `590`, `5B0` | `actors::framework::markers::set_collidable` |
| `set_target_class` | `func_80109EEC` | `LifecycleFlags::set_ignored_hit_sources(sources)` (`actors::framework::handlers`) |
| `set_hidden` | `func_8010A828` | `actors::framework::draw::set_target_classes` |
| `move_forward` | `func_801026CC` | `animation::playback::set_duration_by_speed` |
| `start_animation`, `play_animation` | `func_80102424` | `animation::playback::play_animation` |
| `set_animation_speed` | `func_8010C3A8` | `PhysicsWorld::move_actor_scaled` |
| `face_player` | `func_8010CEAC` | `actors::framework::player_sense::turn_yaw_to_player_or_camera` |
| `player_within` | `func_8010C9B0`, `CA74`, `CAC0` | `player_sense::noticeable_player_within`, `noticeable_player_within_circle`, `player_within` |
| `player_sense_position` | `func_8010D254` | `player_sense::position` |
| the first update run | `func_80100120` | `actors::framework::manager::run_first_update` |
| the standard pre-draw | `func_801015D0`, `func_80101870` | `actors::framework::model_draw::standard_pre_draw`, `set_standard_draw` |
| `yaw_to` | `func_800F1DF4` | `actors::framework::rotation::yaw_towards` (and `bt_core::math::angle::yaw_between_points`) |
| `angles_to` | `func_800F18FC` | `bt_core::math::angle::pitch_and_yaw_between_points` |
| `move_along_yaw`, `velocity_along_yaw` | `func_800EF1B8`, `func_800EFCD8` | `bt_core::math::vec3::add_assign_xz_direction`, `set_xz_direction_keep_y` |
| `random`, `random_in`, `random_bool`, rng save and restore | `func_800DC128` and kin | `bt_core::math::rng::Rng` (`next_int_in`, `next_float_in`, `chance`, `save_seeds`, `restore_seeds`, `set_primary_seed`) through `EngineWorld::rng_mut` |
| `flag_value`, `store_flag_value` | `func_800DA564`, `func_800DA7A8` | `ProgressWorld::progress_counter(first, bits)`, `set_progress_counter(first, value, bits)` |
| `has_ability` | `func_800C6E38` | `ProgressWorld::ability_learned` |
| `map_flag` | `func_800EA068` | `ManagerWorld::map_has(options)` |
| `in_cutscene` | `func_800DB9B0` | `CutsceneWorld::in_cutscene()` |
| the two cutscenes of C14 | `_glcutDll_entrypoint_20` | `CutsceneWorld::ending_cutscene_runs()` |
| `cutscene_to_map`, the cutscene's end | `_glcutDll_entrypoint_6`, `_17` | `CutsceneWorld::start_cutscene(map, cutscene)`, `end_cutscene()` |
| `in_replay_mode` | `func_800D395C` | `SessionWorld::in_replay_mode` |
| `dialog_free` | `subaddiedialog_entrypoint_16` | `actors::framework::kit::talk::dialog_may_start` |
| `talk`, `start_dialog` | `subaddiedialog_entrypoint_11` | `kit::talk::start_dialog` |
| `first_time_dialog` | `_sudialog_entrypoint_0` | `DialogWorld::show_first_time_text` |
| `show_text` / `unlock_replay` | `_gcfrontend_entrypoint_9` | `TickerServices::unlock_in_frontend` is the only main item with this alias (`subsystems::cutscene::intro::ticker`); the jiggy's unlock notice needs its own up-call (M-8) |
| fade in, fade out and delete, alpha | `subaddiefade_entrypoint_2`, `_3`, `_0` | `kit::fade::start_fade_in`, `start_fade_out_and_delete`, `alpha` |
| `section` (the kit's) | `subaddiesect_entrypoint_1`, `_2` | `kit::section::section_of`, `probe_section_floor` |
| `find_all`, `find_markers` | `subaddiefind_entrypoint_6` | `kit::find::actors_of_ids` |
| the bone's position | `subaddieskeleton_entrypoint_0` | `kit::skeleton::bone_position` |
| quick sound, at a point | `subaddieaudioquick_entrypoint_2`, `_3` | `kit::audio::play_one_shot` (`ActorWorld + SoundWorld`), `play_one_shot_at` (`AnimationWorld + SoundWorld`) |
| `expression::start`, `end`, `look` | `suexpression_entrypoint_7`, `_8`, `_10`, `_12` | `actors::framework::expression` (`acquire_expression`, `release_expression`, `update_expression`, `set_look_limits`) |
| `give_ammo` | `func_800F7664` | `StateMachineWorld::give_item(player, item, amount)` |
| `send_interrupt` with a value, from a marker | `func_800F7C0C`, `func_800F7BC8` | `StateMachineWorld::send_interrupt_with_value`, `send_interrupt_from` |
| `give_carried`, `lose_carried` | `func_800F6388`, `func_800F63E0` | `actors::player::abilities::item_word` and `show_item` (4c's names; Q-PC5-2) |
| `note_thrown` | `func_800900D0` | `PlayerWorld::main_player_use_held_item(item)` |
| `request_player`, `release_player` | `func_800F82D4` | `PlayerWorld::set_control_lock` |
| `player_holding` | `_plsu_entrypoint_3` | `PartyWorld::player_standing_on` |
| `player_yaw` | `func_80090010` | `PlayerWorld::main_player_yaw` |
| `shown_health`, `set_shown_health`, `show_health_hud`, `refill_health` | `func_8008FC00`, `FC70`, `FBE0`, `FC50` | `actors::player::api::main_player`: `main_player_health`, `set_main_player_health`, `show_health_display`, `main_player_gain_health` |
| `set_hud_extra` | `func_800FA9F4` | `UiWorld::set_slot_option` (the alias block of `UiWorld::reset_counter_slots`) |
| `set_counter`, `set_counter_now`, `show_counter` | `func_800D24E8`, `D2770`, `D2498` | `subsystems::ui::set_counter`, `UiWorld::set_counter_now`, `UiWorld::show_counter` |
| the dialog camera's focus and frame | `_gcdialogcamera_entrypoint_4`, `_3` | `subsystems::dialog::camera::set_shot_position`, `set_shot_scaled` |
| the bounce's yaw, start, spawn | `_chbounce_entrypoint_3`, `_5`, `_7` | `subsystems::physics::bounce` (`set_yaw`, `start_bounce`, `spawn_bounce_as`) |
| the floor probe | `func_800BEF00` | `world::spatial::map_query::map_segment_hit` |
| the actor of a marker | `func_80106790` | `Actors::of_marker` (as `Framework::mark_marker_for_deletion` uses it) |
| `word_of`, `float_of_word` | – | K0's `bt_game_content::kind::word_of`, `float_of_word` (5-0 T26), not `Actor::word_of` |
| `LocalsWorld::local_mut` | – | K0's free accessors in `actors::framework::local` (`local`, `local_mut`, `local_part_mut`, `block`, `block_mut`, `set_block`), bounded by `ActorWorld` |
| `RngWorld`, `KitAudioWorld`, `MovesWorld`, `LightingWorld` (point lights) | – | `EngineWorld`, `SoundWorld` (+ `AnimationWorld`), `ProgressWorld`, `LightServices` |

**Missing on main** (ids M-n of the plan check record
`wave5/coord/plancheck/PC_5a-5.md` §5; none is invented here):
K0 (5-0's step: `KindEntry`, `KindState`, `Embeds`, `RawLocal`, the
accessors, `ContentWorld`, `word_of`); `Message::SHOT_END` (0x0B, the
jinjo); an up-call for the reflection value (`_glreflight_entrypoint_0`,
the map set-up); the `ItemId` constants of W-8 (4b-4's cheats still have
them as `i32`); `GlowboWorld` (Q-PC5-4); the jiggy's unlock notice
up-call (`_gcfrontend_entrypoint_9`).

## Group report

Planner brief §12, group 5a-5 (collectibles), wave 5, round 1; decomp
`3b88d22`, port snapshot `af49620`, scratch crate `B/workers/p5/g5a5`;
2026-11-21. **Done:** 11 unit plans, declarations compiled, nothing of
the scope left.

### G1. The cut

| Unit plan | Rust modules | TUs (lines of C) | Functions |
|---|---|---|---:|
| `collectibles.md` | `bt_game_core::collectibles` (registry, T10–T13, `CollectiblesWorld`, `GlowboWorld`) | `core2/1EA9160.c` (1111) | 46 |
| `collectibles_inventory.md` | `…::inventory` (`ItemId`, `Inventory`) | `core2/1EAAD80.c` (386) | 21 (+4 heap functions dropped, `replaced_by_std`, C14) |
| `map_setup.md` | `…::map_setup` | `gc/collectDll.c` (397) | 16 (ep3 empty, not ported) |
| `jiggy.md` | `collectibles::jiggy` (+`collect`, `dance`, `bits`, `unlock_notice`), `dummy_jiggy` | `ch/jigsaw.c`, `ch/jigsaw/collect.c`, `dance.c`, `bitcont.c`, `ch/dummyjigsaw.c` (1102) | 39 |
| `jinjo.md` | `collectibles::jinjo`, `jinjo::family_cutscene` | `ch/jinjo.c`, `ch/jinjovillagecamera1.c` (740) | 24 |
| `nests.md` | `collectibles::nests` | `ch/nests.c` (936) | 47 (one empty, not ported) |
| `pickups.md` | `collectibles::pickups`, `pickups::collect` (N-15) | `ch/pickups.c` (479) | 21 |
| `pickup_kinds.md` | `doubloon`, `big_top_ticket`, `cheato_page`, `empty_honeycomb`, `invisibility_pot`, `bean_seed` | five TUs (561) and the seed's part of `ch/beanstalkseed.c` (about 100 of 324) | 34 |
| `stop_n_swop.md` | `stop_n_swop::{ice_key, eggs, bk_cart}` | `ch/icekey.c`, `secreteggs.c`, `bkcart.c` (459) | 11 |
| `glowbo.md` | `collectibles::glowbo` | `ch/glowbo.c` (542) | 18 |
| `honeycomb_energy.md` | `collectibles::honeycomb_energy` | `ch/honey.c` (567) | 16 |
| total | | about 7,370 | 293 |

None split or deferred. Merged: the three add forms into `add_items`
(5-0, Q-5a5-2); shared hooks for the 11 thrown pickups, the 13 nest kinds
and the two paid Glowbos. Dropped: the four heap functions, `gccollectDll`
ep3 and one empty nest function. The plans total about 1,420 lines, about
a fifth of the C (more than the brief's tenth: one contract row per
function or small group).

### G2. Per unit: exceptions and questions

Exceptions to O6: only the buffers 4d L4/L7 hand in
(`collectibles_save_write(&mut [u8])`, `store_map_collectibles(&mut
Vec<u8>)`, Q-5a5-4). O7: none. O8: `pickups` C3, `glowbo` C12,
`honeycomb_energy` C10. O9: `jiggy` C2/C16, `pickup_kinds` C17,
`stop_n_swop` C8. DEVIATIONS rows: `map_setup` C8 (§1), `nests` C4/C11
(§3). The N-15 helper is `pickups.md` D1 (a `CollectStep` list run in the
original's order).

All answered 2026-12-12 (this plan's §11 and the units' §11).

- Q-5a5-1 (5-0 §5.2): `D0A9C` reads *spawned*, `D0B68` *collected*: 5-0's names swapped; renamed `is_spawned`, `collected_state` (P1-24).
- Q-5a5-2 (5-0 §5.2): `show_item`/`use_item` are `add_items(item, 0 / -1)`.
- Q-5a5-3 (4d L4, P4-15): `collect_jiggy` needs `silent`.
- Q-5a5-4 (4d L7): store, restore and cube signatures without a map argument.
- Q-5a5-5 (coordinator): `gc/collectDll.c` in the core (`map_setup`).
- Q-5a5-6 (4b-4 cheats): the egg and feather item constants move to `ItemId`.
- Q-5a5-7 (5d-3): the oil drill calls `collect::start` with itself as spawner.
- Q-5a5-8 (4d L4): `fix_save(value)` demand (R-up).
- Q-5a5-9 (5-0): dialog callbacks as 4b-4's callback type.
- Q-5a5-10 (`nests`): the reward's callers pass the toucher on.
- Q-5a5-11 (5a-1, Q-5a1-18): `IceKey { offset_from_door }` declared here, replaces `KeyInLock`.
- Q-5a5-12 (4d T2, P2-169): `GlowboWorld` in `bt_game_core::collectibles`, `fn queue_glowbo_reward(&mut self)`.
- Q-5a5-13 (coordinator, stage F Q-F9): the honey unit's port edits `framework::manager::free` and removes `Framework::honey_drops`.

### G3. The brief's §10 list (every unit)

- [x] Every function's C read in full (all 22 TUs whole, `ch/beanstalkseed.c` whole); every mapped function once in a function table.
- [x] Stop points and wraps filled in every contract row ("none" where nothing).
- [~] Threshold bands: in the domain column for ranges, variants, levels and animation marks; the random draws go through the seed without fixed-context specials for every comparison. **Not fully done.**
- [x] Table references are typed ROM rows (R-rows, O14).
- [x] Closed sets and sentinels: O2 for categories, enums (egg colour, honey variant), `Option` for none and -1.
- [x] `&mut` outputs: see G2 (`glowbo::arc_speed` returns its value).
- [x] No duplicated type. Grepped the port, the 4a–4d plans and 5-0: messages (4a's `ACTIVATED`, `PRE_DRAW`, `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`), 4a F16 `set_collidable(on)`, F41–F43 shared animations, 4a g2 deferred calls, music, lights, timers. `mapping/types.toml` only through the group's mapping entries.
- [x] One representation per concept: indexes kept as floats or words go through local accessors (K5, O9).
- [x] No function over about 80 lines without helpers; no signature over seven parameters.
- [x] Repeated blocks have one helper each (D1, shared hooks).
- [x] No placeholder names: `unused_*` names untouched words (L1); some kinds are named by actor id where the decomp does not name the model.
- [x] Initialised data named as ROM tables, no values. No bodies, no quoted C.
- [x] Every decision has an id; rejected forms are in §10 of each plan; questions have recommendations.
- [x] The declarations compile (`cargo check`, `todo!()` bodies).

Not checked:
- The registry rows (Q-5-7, `bt_game`'s).
- The callers outside the group, beyond the argument values their C passes.
- The exact 4b/4d method names for several player and HUD calls; they carry the original's name.

### G4. The §3 documents read

- **In full:** stage F's decision record; 5-0's interface plan; the group's mapping entries.
- **The named sections:**
  - ARCHITECTURE: the family patterns and the decision log.
  - PORTING_GUIDE §3 and §6–§8, and the RULES ids they cite (R-0.2 … R-8.4) plus R-1.9.
  - VERIFICATION §3 and §4.
  - REVIEW_CRITERIA §4 and §5.
- **Where the group touches them:** the 4a, 4b and 4d interface plans; 4d T2 `clockwork_kazooie.md`; 5a-1 `ice_key_vault_door.md`; the port's framework.

### G5. For the group

**Shared types**
- **Core:**
  - `CollectibleCategory`, `CollectibleRef`, `ItemId`, `Inventory`, `MovableJiggy`.
  - `CollectiblesWorld`, with the up-calls `nest_value` and `reset_honey_drops`.
  - `GlowboWorld`.
- **Content:**
  - `CollectibleKinds`, the field `Content::collectibles`, which holds the live honey drops.
  - `pickups::collect::{CollectStep, run, CollectWorld}`.

**Round-1 signatures (5-0 §5.2)**
- `jiggy::collect::start(world, spawner: ActorIndex, jiggy: CollectibleRef, territory_bit0: bool)`.
- `GlowboWorld::queue_glowbo_reward(&mut self)`.
- `glowbo::release_to_host(world, glowbo, point)` (P2-17; Mumbo and
  Humba, 5c-1).
- The types T10–T13.

**New `impl Message` names (4a N33).** Wanted where 4a has none:

| Id | Name |
|---|---|
| 0x12 | `COLLECTIBLE_FALLS` |
| 0x13 | `COLLECTIBLE_NUMBER` |
| 0x14 | `COLLECTIBLE_SPARKLES` |
| 0x3D | `Message::AFTER_LOOP` (no module alias `COLLECT`; a doc line names the collectibles' reading; provisional, D-W5-25) |
| 0x55 | `COLLECTIBLE_LIGHT` |
| 0xB7 | `COLLECTIBLE_COLLECTED` |
| 0x7E | `JINJO_APPEAR` |
| 0x76 | `REAPPEAR` |
| 0x18 | `Message::DONE_WITH_EGG` (the catalogue constant under the wave-4 sender's name, `kazooie::hatch`; `stop_n_swop` adds it; was `HATCH`; provisional, D-W5-26) |
| 0x0D | `collectibles::messages::RELEASE_HELD` (P): C20's send to the jiggy's parent; the registry is the sender, so this module declares it (P1-01 rule 2, P1-03 "mod each"); the name is its one receiver's (5c-5's Ssslumber, which imports it) |
| 0x3F | 4a group 3's `STRUCK` (was `HIT`, P1-03) |
| 0x40 | 4a group 3's `SHOT` (was `HIT_HARD`, P1-03) |
| 0x52 | `Message::DIALOG_AIM_YOURSELF` (on main; was `DIALOG_CAMERA`, plan check 2026-12-19) |
| 0x4D | `Message::FELL_OUT` (on main; its only senders are the fall step and `ch/bounce`, so the glowbo's delete on 0x4D is the fall-out; was `glowbo::messages::DISMISS`, plan check 2026-12-19) |

**Fixed during this run**
- `jinjo.md` and `nests.md` now use 4a's existing message names for 0x29, 0x2A, 0x95 and 0x1F. They had asked for new names.
- The two collision wrappers are now written as 4a F16's `set_collidable(on)`. They had been named the wrong way round.

### G6. For the coordinator

- **The snapshot file `bt-audio/src/engine/sndplayer.rs`:**
  - Earlier today it read as NUL bytes; it now reads correctly.
  - The temporary override to the mutation base is removed. That base is gone.
  - The check now passes against the snapshot.
- **A slip against the rules:** one `sed -i` was run from Git Bash on the scratch crate's `src/standin/services.rs`. It matched nothing, and the file is intact.
- **A separate `REPORT.md` was refused by the tools**, so this section is the report.
- **To act on:**
  - Q-5a5-5, Q-5a5-12 and Q-5a5-13.
  - Route Q-5a5-11 to 5a-1 and Q-5a5-7 to 5d-3.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: none of K0 (core); first unit of its lane.
- **Q-PC5-1 (D-W5-22).** `i32` stays in the nine existing `CollectiblesWorld` methods and the wave-4 traits; the newtypes are used in the methods new to the trait and as the constants' home.
- **Q-PC5-4 (D-W5-24).** `GlowboWorld` is dropped: `bt_game`'s impls of `HealServices::queue_glowbo_reward` and `StatueServices::glowbo_appears` call `glowbo::queue_reward`.
- **G5 (D-W5-25, D-W5-26).** 0x3D is `Message::AFTER_LOOP`, 0x18 `Message::DONE_WITH_EGG` (added by `stop_n_swop`).
- **Q-PC5-3.** Settled: the forwarding passes index and category and tests "not zero" as the C does.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
