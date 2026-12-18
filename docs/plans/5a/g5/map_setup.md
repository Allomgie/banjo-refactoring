# Plan: `bt_game_core::collectibles::map_setup` (from `gc/collectDll.c`, decomp `3b88d22`)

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
| C3 | `_1`, `_2` | – | C2 for cats 0..8 | none | – | – |
| C4 | `_3` | – | – | – | – | empty; not ported (F62) |
| C5 | `_4` | w `first_jiggy`, the ten slots | C1; `set_first_jiggy`; a world: `shuffle_jinjo_families`, per slot: position (0,0,0), marker none, map 0; `!in_cutscene()` → `fix_save(value)` (`_gcgamefix_entrypoint_1`, 4d L4) | none | – | – |
| C6 | `_5` | flags | a world: per virtual reward `collected_state` 0 and `is_spawned` → `set_spawned(false)` | none | – | names per P1-24 |
| C7 | `func_808002C4_gccollectDll` | ROM pairs | – | none | – | [D] the loop's end test × 0 |
| C8 | `func_808003E0_gccollectDll`, `_6` | r slots, flags | `_6`: no world or the fixed map → nothing; per slot not collected with a spawn flag, on the current map, not virtual, flag set: count; then the count and per such slot its number and `float_to_int` position | none | float → whole (`func_800EE940`) | **the realloc's size is in words while the cursor is in bytes: a DEVIATIONS §1 row** (the port appends bytes, no overflow); A: the layout (count halfword, pad, records of number + 3 halfwords) |
| C9 | `func_80800660_gccollectDll`, `_7` | r the bytes | `_7`: as `_6`'s guard; per record: `is_spawned` and `collected_state` 0 → C10 | none | – | returns the bytes read (Q-5a5-4) |
| C10 | `func_808005BC_gccollectDll` | w slot | `spawn_at(0x21F, whole position)` (`func_80108C90`); `D053C`; `set_jiggy_marker`; `announce`; reflections not 0xFE (`_glreflight_entrypoint_0`) → `set_collidable(false)` (`func_8010A570`) | none | – | – |
| C11 | `func_808007D8_gccollectDll` | slot position | spawned, not collected, no marker in its slot → C10; else the prop's position (`int_to_float`) into the slot | none | – | – |
| C12 | `func_80800890_gccollectDll` | – | spawned and not collected → `spawn_at(category's actor, position, number, prop)`, C10's reflection test | none | – | `None` otherwise |
| C13 | `_8` | r the cube's props | world and cube with props: per prop of type 6 with a collectible actor id (seven ids → cats 0, 1, 2, 3, 4, 7, 8): in range and its world is the level or -1: cat 1 C11; 3 C12 and the variant from the prop; 0, 2, 4, 7, 8 C12; an actor → `announce` | none | – | other ids skipped |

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
| F52 | `_4` | `register_map_collectibles()` (4a g2's name) | ported; fixed |
| F53 | `_5` | `free_map_collectibles()` (4d L7's name) | ported; fixed |
| F54 | `_6`, `808003E0` | `store_map_collectibles(data: &mut Vec<u8>)` | ported; fixed (P2-31) |
| F55 | `_7`, `80800660` | `restore_map_collectibles(data: &[u8]) -> usize` | ported; fixed (P2-31) |
| F56 | `_8` | `set_up_cube_collectibles(cube: CubeRef)` | ported; fixed (P2-31) |
| F57 | `80800000` | `world_first_jiggy(world) -> Option<u32>` | ported |
| F58 | `808002C4` | `is_virtual_reward(data, c) -> bool` | ported |
| F59 | `808005BC` | `spawn_movable_jiggy(world, jiggy: u32, position: [i16; 3])` | ported |
| F60 | `808007D8` | `set_up_jiggy_prop(world, jiggy: u32, position: [i16; 3])` | ported |
| F61 | `80800890` | `spawn_prop_collectible(world, c, position: [i16; 3]) -> Option<ActorIndex>` | ported |
| F62 | `_3` | – | empty; its call in `gc/game.c` is dropped with it [preferred] |

`MapSetupWorld`: `RegistryWorld + ActorWorld + FrameworkWorld +
ManagerWorld + PropsWorld + PhysicsWorld + DeferredWorld`.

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
