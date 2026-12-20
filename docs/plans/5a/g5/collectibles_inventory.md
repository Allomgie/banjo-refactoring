# Plan: `bt_game_core::collectibles` file `inventory.rs` (from `core2/1EAAD80.c`, decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
| C1 | `func_800D1490` | w counts | – | none | – | A: each count := its key (plain 0) |
| C2 | `func_800D162C` | r counts, HUD ids | 21 × `UiWorld::set_counter_now(hud, count)` (`D2770`) | none | – | – |
| C3 | `func_800D16C4` | – | – | none | – | items 0x40..0x54; **outside: the original reads and writes past the array**: panic `"inventory: item outside 0x40..0x54"` (DEVIATIONS N-1 candidate) |
| C4 | `func_800D16CC` | r capacity; w count | – | none | -2 → 999 | values below 0, at and above the cap |
| C5 | `func_800D175C` | r/w count | C3, C4; `ui::set_counter(world, hud, count, 0)` (`D24E8`) | none | – | deltas ±, 0 (refresh only), 9999 (the refill) |
| C6 | `func_800D1804`, `func_800D1824`, `func_800D1844` | as C5 | `D175C(item, -1 / 0 / +1)` | none | – | merged into `add_items` (5-0) |
| C7 | `func_800D1864` | w count | C4; `show` → `UiWorld::show_counter(hud, count, cap)` (`D2498`); else `UiWorld::set_counter_now(hud, count)` | none | the cap as stored (-1, -2 shown raw) | – |
| C8 | `func_800D192C` | – | `D1A04`, C7 | none | – | – |
| C9 | `func_800D1960` | w capacity, count | ≤ 0 and not -2 → 1; `fill` → `D1A6C`, else the count; C4 | none | – | [D] `D16C4` called without its argument (the register passes it) |
| C10 | `func_800D1A04`, `func_800D1A6C`, `func_800D1ACC`, `func_800D1C38`, `func_800D1C5C` | r count, capacity, HUD id | – | none | 999, 50 | `D1C5C` indexes the capacity rows from 0x40 rows before (the item id × 4): the row's HUD id [A] |
| C11 | `func_800D1B34` | – | – | none | literals: code | actor ids of the pickups and items; others: the default arm |
| C12 | `func_800D1C70`, `func_800D1C78`, `func_800D1DFC` | r/w counts | C1 (read) | none | big-endian | sizes 0..0x2A+ (at most 21 read) |
| C13 | `func_800D1F34` | r a save image | `SaveDataWorld::save_section(save, 4)` (`glgamedata_3`) | none | -1 → `None` (O4) | no caller [A]; item 0x40 + size/2 reads one past the section (kept) |
| C14 | `func_800D1510`, `func_800D154C`, `func_800D15CC`, `func_800D1604` | heap | – | – | – | `none::replaced_by_std`: the block's allocation, side rotation, defragmentation and free. `D1510`'s reset (C1) runs where `gc/game.c` called it: the caller's port calls `reset_items` (F41) |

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
| F30 | `D1A04` | `item_count(item: i32) -> i32` | on main (`CollectiblesWorld`; was `item: ItemId`, Q-PC5-1) |
| F31 | `D175C`, `D1804`, `D1824`, `D1844` | `add_to_counter(counter: i32, amount: i32)` | on main (`CollectiblesWorld`; was `add_items(item, delta)`, P2-01; Q-PC5-2); the forms −1, 0, +1 are aliases |
| F32 | `D1864` | `set_item_count(item: i32, count: u32, show: bool)` | on main (`CollectiblesWorld`, `FixupServices`; was `count: i32`) |
| F33 | `D192C` | `refresh_item(item: i32, show: bool)` | renamed on `CollectiblesWorld` from main's `set_infinite(item, on: i32)` (the body reads the count and stores it again with the show flag); the caller in `subsystems::cheats` follows (Q-PC5-2; provisional, D-W5-23) |
| F34 | `D1960` | `set_capacity(item: i32, capacity: i32, on: i32)` | on main (`CollectiblesWorld`; was `fill: bool`) |
| F35 | `D1A6C` | `capacity(item) -> i32` | ported |
| F36 | `D1ACC` | `base_capacity(item: i32) -> i32` | on main (`CollectiblesWorld`) |
| F37 | `D1B34` | `item_for_actor(actor_id: i32) -> i32` | renamed on `CollectiblesWorld` from main's `item_counter` (the body maps an actor id to an item; main's other traits use `item_counter` for `D1C5C`: one name per function); its two callers follow; `i32` as D-W5-22 (Q-PC5-2; provisional, D-W5-23) |
| F38 | `D1C38` | `has_no_items(item) -> bool` | ported |
| F39 | `D1C5C` | `hud_item(item) -> HudItem` | ported |
| F40 | `D162C` | `refresh_all_items()` | ported |
| F41 | `D1490` | `reset_items()` | ported |
| F42 | `D1C70`, `D1C78`, `D1DFC` | `collectibles_save_len() -> usize`, `collectibles_save_read(data: &[u8])`, `collectibles_save_write(data: &mut [u8])` (P4-15) | on main as `SaveProviders` methods (`subsystems::progress::save_data`), same names and signatures; bt_game forwards |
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

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- F30–F37: main's `CollectiblesWorld` methods (names and i32 types of
  main; §5). F42: main's `SaveProviders` (`subsystems::progress::save_data`).
- Other wave-4 traits that reach this TU, forwarded by bt_game:
  `AbilityActionsWorld` (`actors::player::abilities`: `counter_of_item` =
  `D1B34`, `counter_is_empty` = `D1C38`, `counter_word` = `D1844`,
  `counter_count` = `D1A04`, `show_counter_of` = `D1824`, `use_counter` =
  `D1804`), `SpendWorld`, `EggItemsWorld`, `EggCycleWorld` (`item_counter` =
  `D1C5C` there), `PauseMenuServices` (`item_counter` = `D1C5C`,
  `item_total` = `D1A6C`), `FixupServices::set_item_count`, `AnswerWorld`
  (`add_to_counter` = `D175C`). Q-PC5-2 (one name per function).
- `HudItem` is `subsystems::ui::HudItem`. W-8 was not made: 4b-4's
  `subsystems::cheats` still declares `EGG_ITEMS`, `RED_FEATHERS`,
  `GOLD_FEATHERS` as `i32`; this unit moves them to `ItemId` (the type:
  Q-PC5-1).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: `collectibles`.
- **Q-PC5-1, Q-PC5-2 (D-W5-22, D-W5-23).** `refresh_item(item, show: bool)` and `item_for_actor` replace main's `set_infinite` and `item_counter` on `CollectiblesWorld` (this unit renames them with their callers); `add_to_counter` stays, `D1804`, `D1824`, `D1844` are its aliases. M-4's constants: this unit.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
