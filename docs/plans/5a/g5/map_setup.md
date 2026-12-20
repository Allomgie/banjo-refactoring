# Plan: `bt_game_core::collectibles::map_setup` (from `gc/collectDll.c`, decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

The registry's glue at a map's start and end: the current world's first
jiggy (one map has a fixed one), clearing a category's flags (all nine at
a new game), registering the world's ten movable jiggies at a map's
start (with the Jinjo shuffle and the save fix), clearing the spawn flag
of the eleven virtual rewards that were spawned but not collected, the
spawn of a cube's collectible props, and the store and restore of the
movable jiggies that were spawned by a flag and not collected across a
map change. Placed in the core (Q-5a5-5): every caller is core.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_gccollectDll` | r the level byte `D_8012762C` | the fixed map → its jiggy; else the jiggy range: `world_of` = level | none | -1 → `None` | levels 0..0x1F |
| C2 | `gccollectDll_entrypoint_0` | flags | per index from first to last (exclusive): `clear_progress_flag(collected)`, `clear_progress_flag(spawn)` where ≠ 0 | none | – | cats 0..8 |
| C3 | `gccollectDll_entrypoint_1`, `gccollectDll_entrypoint_2` | – | C2 for cats 0..8 | none | – | – |
| C4 | `gccollectDll_entrypoint_3` | – | – | – | – | empty; not ported (F62) |
| C5 | `gccollectDll_entrypoint_4` | w `first_jiggy`, the ten slots | C1; `set_first_jiggy`; a world: `shuffle_jinjo_families`, per slot: position (0,0,0), marker none, map 0; `!CutsceneWorld::in_cutscene()` (`func_800DB9B0`) → `subsystems::progress::fixups::award_jinjo_family_jiggies(world)` (`_gcgamefix_entrypoint_1`, 4d L4, on main; it drops the unused argument, so the shuffle's result is not passed) | none | – | – |
| C6 | `gccollectDll_entrypoint_5` | flags | a world: per virtual reward `collected_state` 0 and `is_spawned` → `set_spawned(false)` | none | – | names per P1-24 |
| C7 | `func_808002C4_gccollectDll` | ROM pairs | – | none | – | [D] the loop's end test × 0 |
| C8 | `func_808003E0_gccollectDll`, `gccollectDll_entrypoint_6` | r slots, flags | `_6`: no world or the fixed map → nothing; per slot not collected with a spawn flag, on the current map, not virtual, flag set: count; then the count and per such slot its number and `float_to_int` position | none | float → whole (`func_800EE940`) | **the realloc's size is in words while the cursor is in bytes: a DEVIATIONS §1 row** (the port appends bytes, no overflow); A: the layout (count halfword, pad, records of number + 3 halfwords) |
| C9 | `func_80800660_gccollectDll`, `gccollectDll_entrypoint_7` | r the bytes | `_7`: as `_6`'s guard; per record: `is_spawned` and `collected_state` 0 → C10 | none | – | returns the bytes read (Q-5a5-4) |
| C10 | `func_808005BC_gccollectDll` | w slot | `framework::spawn::spawn(world, 0x21F, whole position, 0, …)` (`func_80108C90`); `D053C`; `set_jiggy_marker`; `announce`; reflections not 0xFE (`_glreflight_entrypoint_0`: `bt_rom::verify::reflight_tamper_value`, no up-call on main: §13) → `markers::set_collidable(false)` (`func_8010A570`) | none | – | – |
| C11 | `func_808007D8_gccollectDll` | slot position | spawned, not collected, no marker in its slot → C10; else the prop's position (`int_to_float`) into the slot | none | – | – |
| C12 | `func_80800890_gccollectDll` | – | spawned and not collected → `framework::spawn::spawn(category's actor, position, …)` (`func_80108C90`), C10's reflection test | none | – | `None` otherwise |
| C13 | `gccollectDll_entrypoint_8` | r the cube's props | world and cube with props: per prop of type 6 with a collectible actor id (seven ids → cats 0, 1, 2, 3, 4, 7, 8): in range and its world is the level or -1: cat 1 C11; 3 C12 and the variant from the prop; 0, 2, 4, 7, 8 C12; an actor → `announce` | none | – | other ids skipped |

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80800BE0`..`D_80800C0B` (eleven pairs), `D_80800C18` (ten actor ids) | initialised data | `MapSetupData { virtual_rewards, category_actors }` (T50), a field of `CollectiblesData` |
| `D_80800C0C` (three zero words) | initialised data, never written | the origin `Vec3::ZERO` (a constant of the code) |
| `D_8012762C` | the level (4b-1's) | `ManagerWorld::current_level()` (4b-1's reader) |

## 4. Types (ids T)

T50 above. No other.

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F50 | `_0` | `clear_category_flags(category)` (trait; free fn over `MapSetupWorld`) | ported |
| F51 | `_1`, `_2` | `clear_all_collectible_flags()` | ported (one fn, two aliases) |
| F52 | `_4` | `register_map_collectibles()` (4a g2's name) | on main (`CollectiblesWorld`) |
| F53 | `_5` | `free_map_collectibles()` (4d L7's name) | ported; fixed |
| F54 | `_6`, `808003E0` | `store_map_collectibles(data: &mut Vec<u8>)` | fixed (P2-31). Main's caller has `MapStoreServices::store_map_collectibles(map: MapId, data)` (`world::manager::map_state_store`); bt_game's forwarding drops the map (W-15's change of the 4d L7 row was not made) |
| F55 | `_7`, `80800660` | `restore_map_collectibles(data: &[u8]) -> usize` | fixed (P2-31); main: `MapStoreServices::restore_map_collectibles(map: MapId, data) -> usize`, forwarded as F54 |
| F56 | `_8` | `set_up_cube_collectibles(cube: CubeRef)` | on main as `CubeGridWorld::set_up_cube_collectibles(cube: CubeRef)` (`world::spatial::cube_grid`), same signature |
| F57 | `80800000` | `world_first_jiggy(world) -> Option<u32>` | ported |
| F58 | `808002C4` | `is_virtual_reward(data, c) -> bool` | ported |
| F59 | `808005BC` | `spawn_movable_jiggy(world, jiggy: u32, position: [i16; 3])` | ported |
| F60 | `808007D8` | `set_up_jiggy_prop(world, jiggy: u32, position: [i16; 3])` | ported |
| F61 | `80800890` | `spawn_prop_collectible(world, c, position: [i16; 3]) -> Option<ActorIndex>` | ported |
| F62 | `_3` | – | empty; its call in `gc/game.c` is dropped with it [preferred] |

`MapSetupWorld`: `CollectiblesState + ActorWorld + FrameworkWorld +
ManagerWorld + PropsWorld + PhysicsWorld + DeferredWorld + ProgressWorld +
CutsceneWorld + FixupServices` (plan check 2026-12-19: was `RegistryWorld`,
which on main is `world::mesh_fx::registry`'s trait; the registry's state is
`CollectiblesState`; `ProgressWorld`, `CutsceneWorld` and `FixupServices`
for C2, C5; the reflection value is a missing item, §13).

## 6. The cut

One unit with the registry's module (core): no actor kind, no content
type; 4a g2 and 4d L7 call it through `CollectiblesWorld`.

## 7. Idioms

The guard "no world or the fixed map" of `_6` and `_7` is one helper; the
store writes into the caller's `Vec<u8>` (D-20: no realloc).

## 8. Names (ids N)

N1 "virtual reward" for the eleven pairs (collectibles that no prop
places); N2 `register_map_collectibles`, `free_map_collectibles` keep the
callers' names (owner's choice).

## 9. For the specification and the adapter

Adapter: the snapshot bytes in the caller's block (`D_80127198[map]`)
at the word cursor; the stored record layout. DEVIATIONS §1: C8's
realloc size. Stop points: none.

## 10. Considered and rejected

R1 a content module (rejected: Q-5a5-5). R2 serialising with serde
(rejected: the bytes are the original's layout, compared by the adapter).

## 11. Open questions (ids Q)

Group-wide: `collectibles.md` §11 (Q-5a5-4, Q-5a5-5), answered there
(2026-12-12): P2-31, P2-34.

- **Q-5a5-8 (against 4d L4, `gc/gamefix.c`).** C5 calls
  `_gcgamefix_entrypoint_1(value)` with the shuffle's result: demand on
  4d L4's `world_unlocks` (`fix_save(value: i32)` through its trait,
  R-up). Recommended: so.
  **Answered (2026-12-12, P2-31):** as planned: `fix_save(value)` (4d
  L4; wave-4 change: work item W-15).

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C1 per level; the store / restore round trip with 0, 1, 10
records; C13 over a cube with each prop id. Fuzz: the flags of the ten
slots.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- F52 and F56 are on main with this signature (`CollectiblesWorld`,
  `CubeGridWorld`); F54, F55 are reached through `MapStoreServices` (with a
  map, which the forwarding drops); C5's call is main's
  `fixups::award_jinjo_family_jiggies(world)` (it takes no value).
- Missing on main: an up-call for the reflection value of C10 and C12
  (`_glreflight_entrypoint_0`; main has only `bt_rom::verify`'s
  `reflight_tamper_value` and `TamperInputs::reflight_value`, no game
  trait): one method in `MapSetupWorld` (record M-3).
- The mapping rows of `gc/collectDll.c`, `core2/1EA9160.c`,
  `core2/1EAAD80.c` read `bt_game::collectibles…`, the convention of the
  core modules (as `gc/gamefix.c` → `bt_game::subsystems::progress::fixups`
  in `bt-game-core`): W-18 needs no row change.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: `collectibles`.
- **M-3.** This unit adds the reflection value's up-call to `MapSetupWorld`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
