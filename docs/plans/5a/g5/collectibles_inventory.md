# Plan: `bt_game_core::collectibles` file `inventory.rs` (from `core2/1EAAD80.c`, decomp `3b88d22`)

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

The inventory: 21 counters for the items 0x40 to 0x54 (`ItemId`), each
with a capacity (-2 infinite, shown and stored as 999; -1 the default
cap of 50; else the cap) and a HUD counter. Adding refreshes the HUD;
setting can show the counter with its cap. The counters are saved as 21
big-endian halfwords. The original keeps the counts XORed with words of
its own code and on a heap block that it moves between the heap's sides
every 512 frames; the port keeps plain values in the module's state.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `D1490` | w counts | – | none | – | A: each count := its key (plain 0) |
| C2 | `D162C` | r counts, HUD ids | 21 × `set_counter_now(hud, count)` (`D2770`) | none | – | – |
| C3 | `D16C4` | – | – | none | – | items 0x40..0x54; **outside: the original reads and writes past the array**: panic `"inventory: item outside 0x40..0x54"` (DEVIATIONS N-1 candidate) |
| C4 | `D16CC` | r capacity; w count | – | none | -2 → 999 | values below 0, at and above the cap |
| C5 | `D175C` | r/w count | C3, C4; `set_counter(hud, count, 0)` (`D24E8`) | none | – | deltas ±, 0 (refresh only), 9999 (the refill) |
| C6 | `D1804`, `D1824`, `D1844` | as C5 | `D175C(item, -1 / 0 / +1)` | none | – | merged into `add_items` (5-0) |
| C7 | `D1864` | w count | C4; `show` → `show_counter(hud, count, cap)` (`D2498`); else `set_counter_now(hud, count)` | none | the cap as stored (-1, -2 shown raw) | – |
| C8 | `D192C` | – | `D1A04`, C7 | none | – | – |
| C9 | `D1960` | w capacity, count | ≤ 0 and not -2 → 1; `fill` → `D1A6C`, else the count; C4 | none | – | [D] `D16C4` called without its argument (the register passes it) |
| C10 | `D1A04`, `D1A6C`, `D1ACC`, `D1C38`, `D1C5C` | r count, capacity, HUD id | – | none | 999, 50 | `D1C5C` indexes the capacity rows from 0x40 rows before (the item id × 4): the row's HUD id [A] |
| C11 | `D1B34` | – | – | none | literals: code | actor ids of the pickups and items; others: the default arm |
| C12 | `D1C70`, `D1C78`, `D1DFC` | r/w counts | C1 (read) | none | big-endian | sizes 0..0x2A+ (at most 21 read) |
| C13 | `D1F34` | r a save image | `section(save, 4)` (`glgamedata_3`) | none | -1 → `None` (O4) | no caller [A]; item 0x40 + size/2 reads one past the section (kept) |
| C14 | `D1510`, `D154C`, `D15CC`, `D1604` | heap | – | – | – | `none::replaced_by_std`: the block's allocation, side rotation, defragmentation and free. `D1510`'s reset (C1) runs where `gc/game.c` called it: the caller's port calls `reset_items` (F41) |

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_8012B250.counts` (21 × `s16`, XORed) | game state | `Inventory::counts: [i16; 21]`, plain (O10: the adapter XORs with the code words of `func_800D1A04`) |
| `D_8012B250.side` | heap bookkeeping | dropped (not game state) |
| `D_8011AF50` rows (HUD id, capacity) | ROM; the capacity is written by `D1960` | `Inventory::hud_items` (ROM) and `Inventory::capacities` (state, ROM initial value) |

## 4. Types (ids T)

T40 `Inventory` (above). T12 `ItemId(pub i32)` with the constants of the
items the code names (`BLUE_EGGS` … `CLOCKWORK_EGGS` 0x40..0x44 from 4b-4's
cheat grouping [preferred], `RED_FEATHERS`, `GOLD_FEATHERS`, `GLOWBOS`,
`EMPTY_HONEYCOMBS`, `CHEATO_PAGES`, `BURGERS`, `FRIES`,
`BIG_TOP_TICKETS`, `DOUBLOONS`, `BEANS`, `FISH`, `SECRET_EGGS`,
`ICE_KEY`, `MEGA_GLOWBOS`); 0x45 and 0x4F stay unnamed (no caller).

## 5. Functions (ids F)

`CollectiblesWorld` methods (declared in `collectibles.md`'s trait):

| Id | Original | Signature | Status |
|---|---|---|---|
| F30 | `D1A04` | `item_count(item: ItemId) -> i32` | ported; fixed (5-0) |
| F31 | `D175C`, `D1804`, `D1824`, `D1844` | `add_items(item, delta: i32)` | ported; fixed (5-0; P2-01) |
| F32 | `D1864` | `set_item_count(item, count: i32, show: bool)` | ported; fixed |
| F33 | `D192C` | `refresh_item(item, show: bool)` | ported; fixed (4b-4 cheats' `set_infinite` is this; Q-5a5-6) |
| F34 | `D1960` | `set_capacity(item, capacity: i32, fill: bool)` | ported; fixed |
| F35 | `D1A6C` | `capacity(item) -> i32` | ported |
| F36 | `D1ACC` | `base_capacity(item) -> i32` | ported |
| F37 | `D1B34` | `item_for_actor(actor_id: ActorId) -> ItemId` (4a g3's `item_counter`) | ported; fixed |
| F38 | `D1C38` | `has_no_items(item) -> bool` | ported |
| F39 | `D1C5C` | `hud_item(item) -> HudItem` | ported |
| F40 | `D162C` | `refresh_all_items()` | ported |
| F41 | `D1490` | `reset_items()` | ported |
| F42 | `D1C70`, `D1C78`, `D1DFC` | `collectibles_save_len() -> usize`, `collectibles_save_read(data: &[u8])`, `collectibles_save_write(data: &mut [u8])` (P4-15) | ported; fixed |
| F43 | `D1F34` | `saved_item_count(world, save: &[u8], item) -> Option<u16>` (free) | ported |
| F44 | `D16C4`, `D16CC` | `Inventory::slot(item) -> usize`, `Inventory::store(&mut self, slot, value: i32)` | ported |
| – | `D1510`, `D154C`, `D15CC`, `D1604` | – | `none::replaced_by_std` |

Pure reads are methods of `Inventory`; the functions that refresh the
HUD are free functions over `CollectiblesState + UiWorld`.

## 6. The cut

A file of the `collectibles` module (one state, one service trait).

## 7. Idioms

The XOR with the key is not in the port (C1, C4, C5, C12 read and write
plain values). The four fixed-delta forms are one function with aliases.

## 8. Names (ids N)

N1 `add_items` (5-0); N2 `refresh_item` for `D192C` (it stores the same
count again and shows it); N3 `item_for_actor`.

## 9. For the specification and the adapter

Adapter: the counts XOR the key words (the code bytes of `func_800D1A04`
at index × 8); the block's address moves (read `D_8012B250.counts` each
time); the capacities in `D_8011AF52`. Not observable: the heap side.

## 10. Considered and rejected

R1 storing the masked values (rejected: O10, the mask is not game
state). R2 `u16` counts (rejected: the clamp works on signed values and
callers subtract below 0).

## 11. Open questions (ids Q)

Group-wide: `collectibles.md` §11 (Q-5a5-2, Q-5a5-6), answered there
(2026-12-12): P2-01, P2-26.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: the clamp at -1, 0, the cap, the cap + 1; -2 and -1 caps;
the save round trip; sizes 0, 41, 42, 44 for `D1C78`.
