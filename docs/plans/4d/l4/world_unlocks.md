# Plan: `progress::{fixups, world_unlocks}` (from `gc/gamefix.c` and 12 functions of `su/jiggy.c`; decomp FORK `banjo-tooie`)

## 1. Summary

- **Fix-ups** (`progress::fixups`, `gc/gamefix.c`): run when a game
  starts or a map starts: set follow-up progress flags that older saves
  may lack, award the Jinjo family jiggies whose Jinjos are all found and
  Dippy's jiggy when he was given water, and zero two items.
- **World unlocks** (`progress::world_unlocks`): the table of the eleven
  worlds that Jiggywiggy opens (jiggy cost, puzzle data, door data, and
  two values kept hidden in the ROM: the puzzle picture and the opening
  cutscene), the number of opened worlds (a 4-bit flag counter), the
  jiggies still needed, whether a world's entrance may open, and the
  world's opening cutscene. The challenge itself
  (`minigame::jiggywiggy_challenge`, the other 15 functions of
  `su/jiggy.c`) is wave 5's; it reads this table.

Shape: free functions over the world (they read flags and the table);
the table is ROM content (`WorldTable`, 11 rows). The two hidden values
are read from the ROM at run time, as the original does (ARCHITECTURE
§4.9: hidden ROM data stays a ROM read; no check is attached here).

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gcgamefix_entrypoint_0`, `func_808000D0`, `_8080011C`, `_80800164` | flags 0x507, 0x504, 0x4FD, 0x500; Dippy's jiggy; items 0x4B, 0x4C | flags, collectibles (`func_800D0A9C`, `_0B68`, `_0C78`, `_1864`) | none | – | – | – | – | – |
| C2 | `gcgamefix_entrypoint_1` | the nine Jinjo family jiggies | collectibles (`func_800D1338`, `_129C`, `_0B68`, `_0C78`) | none | – | – | – | – | the unused parameter |
| C3 | `func_80800000_sujiggy` | reads the ROM | ROM word reads (one or two) | none | the packed offsets | the halfword sum `+ 0xA0` as `i32` | offsets inside the ROM | ROM stub | – |
| C4 | `sujiggy_entrypoint_0`, `_1`, `_2`, `_6`, `_7`, `_22`, `_23` | reads | flag counter 0x35C (4 bits) | none | – | – | world 0..10 | the table is ROM content | – |
| C5 | `_15` | flag 0x58A | C3; L2 `start_cutscene`, `start_cutscene_keeping_music` | none | – | – | world 0..10 | – | – |
| C6 | `_16`, `_17`, `_20` | reads | C4; collectibles (`func_800D035C`), L2 `cutscene_runs`, flags `0x392 + world` | none | `_17`'s −1 | – | world 0..10 | – | – |

Exceptions:

- **O5:** the world index: callers pass literals (0..7, the entrance
  kinds), an actor's ROM placement field (`worlddoors`, `jiggy/post`,
  `jiggy/gamenew`: ROM data) or the opened count (`_16`, `_17`: only
  below 11; `jiggy/temple` passes `opened − 1` to `_15` after an opening).
  Outside 0..10 the table is read beside: panic "world beyond the world
  table" (§7).
- **O6:** `sujiggy_entrypoint_17` returns −1/0/1: `Option<bool>` (`None`:
  every world open).

## 3. State                            (ids T…)

- No state of its own. T1 `WorldTable` (ROM, I9) through
  `ProgressTablesWorld::world_table()`.

## 4. Types                            (ids T…)

```rust
/// The world (0..10: the order Jiggywiggy opens them).
pub struct WorldIndex(pub u8);
/// A value the ROM hides: one or two ROM offsets packed in a word; the
/// value is the sum of the halfwords there, plus 0xA0.
pub struct HiddenRomValue(pub u32);
/// T1. One row (0x18 bytes) of `D_808008E0`.
pub struct WorldRow {
    pub cost: u8,                       // +0x00, jiggies
    pub picture: HiddenRomValue,        // +0x04 (the challenge's puzzle picture; wave 5)
    pub challenge: u8,                  // +0x08 (wave 5)
    pub time_limit: u8,                 // +0x09 (wave 5; masked there)
    pub cutscene: HiddenRomValue,       // +0x0C (the opening cutscene)
    pub puzzle_counts: [u8; 2],         // +0x11, +0x12 (jigsaw: pieces given, extra pieces)
    pub door_style: u8,                 // +0x13 (`worlddoors`)
    pub door_target: u16,               // +0x14 (`worlddoors`)
}
pub struct WorldTable { pub rows: Vec<WorldRow> }   // 11 rows
```

## 5. Functions                        (ids F…)

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F1 | `gcgamefix_entrypoint_0` | `fixups::on_game_start(world)` | free | fixed |
| F2 | `func_808000D0_gcgamefix`, `_8080011C`, `_80800164` | `fixups::canary_mary_flags`, `fixups::follow_up_flags`, `fixups::dippy_jiggy` | free (private) | fixed |
| F3 | `gcgamefix_entrypoint_1` | `fixups::award_jinjo_family_jiggies(world)` | free | fixed |
| F4 | `func_80800000_sujiggy` | `HiddenRomValue::read(rom) -> i32` | method | fixed |
| F5 | `sujiggy_entrypoint_0` | `opened_worlds(world) -> i32` | free | fixed |
| F6 | `sujiggy_entrypoint_1` | `WorldTable::LEN` (const 11; the C returns the literal) | merged (const) | fixed |
| F7 | `_2`, `_6`, `_7`, `_22`, `_23` | `WorldTable::row(world) -> &WorldRow` and the pub fields | method + fields (O11) | fixed |
| F8 | `_15` | `play_opening_cutscene(world, index, short: bool)` | free | fixed |
| F9 | `_16`, `_17` | `jiggies_needed(world) -> i32`, `enough_jiggies(world) -> Option<bool>` | free | fixed |
| F10 | `_20` | `entrance_may_open(world, index) -> bool` | free | fixed |

Environment: `WorldUnlockWorld: ProgressWorld + CollectiblesWorld + CutsceneDirectorWorld (L2) + RomWorld + ProgressTablesWorld`.

## 6. The cut

- Files: `progress/fixups.rs` (F1 to F3), `progress/world_unlocks.rs`
  (T1, F4 to F10). All functions are short (F4 ~15 lines).
- F7: five accessors of table fields become one row lookup plus pub
  fields (O11); the aliases go on the fields.

## 7. Idioms

- **Hidden ROM values** (F4): the low halfword of the packed word is a
  ROM offset; bit 1 of the address chooses the halfword of the aligned
  word (high when set). A non-zero high halfword names a second offset
  whose halfword is added. The port reads with
  `RomSource::read_word(offset & !3)` and picks the halfword the same way.
  The value is not a check: no deviation (ARCHITECTURE §4.9).
- **The world beyond the table**: a crafted flag counter (0x35C, 4 bits,
  up to 15) or a world of −1 reads beside the 11 rows. `WorldTable::row`
  panics "world beyond the world table"; DEVIATIONS row (glitch
  candidate: a crafted save).
- **`gcgamefix_entrypoint_1` takes an unused argument** (its callers pass
  one): dropped.
- **`sujiggy_entrypoint_17` uses −1** as "all open": `Option<bool>`.
- **`_15`'s short form** (`arg1` non-zero) plays a fixed cutscene with
  the Mayahem entrance map; literals of the code.

## 8. Names                            (ids N…)

- N1 "opened worlds" (the counter 0x35C), "world" (an index of the
  table, not a map), "hidden ROM value", "opening cutscene".
- N2 The flags keep 4b's `GameFlag` constants; L4 names the ones it uses
  (`CANARY_MARY_FREED`, `CANARY_MARY_READY`, `CANARY_MARY_IN_CCL`,
  `DIPPY_WATERED`, `FIRST_OPENING_SEEN` (0x58A), `WORLD_OPEN_FIRST`
  (0x392), `OPENED_WORLDS` (0x35C); 0x4FC..0x500 by number: no meaning
  known).

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); the gap was
Q-4dL4-35 (§11), built by the runner step I27 (P1-01, 2026-11-18).

- Stubs (other groups, world methods on the Rust side): flags,
  collectibles, and L2's cutscene functions. The flag tests are
  `"random_bool"` (O13).
- ROM words: `rom_read_word(address, &word)` gets a cartridge bus
  address (KSEG1, the ROM offset plus the cartridge base) and a word in
  the caller's frame. A `serve = "rom_dma"` stub names the argument
  registers of destination, ROM offset and size, or a fixed size
  (`dma = { dst = 1, offset = 0, bytes = 4 }`), here with `base` the
  cartridge's KSEG1 base, subtracted before the copy (I27, Q-4dL4-35):
  the ROM's values are tested, each read with its own word.
- Model: none (no state); the table is `[[rom]]` content by symbol, and
  the packed words given to C3 are `u32` inputs whose offsets lie inside
  the ROM.
- Bands: `jiggies_needed` at 0; `enough_jiggies` at equality.

## 10. Considered and rejected

- Resolving the hidden values once at load into plain numbers: the
  original reads at each call; the oracle sees the ROM reads (VERIFICATION
  §3, ROM stubs). Kept as run-time reads.
- A `const` table in the code (the mapping's note): the table is
  initialised data, ROM content (I9).

## 11. Open questions                  (ids Q…)

- **Q-4dL4-21 (demand on wave 5, `minigame::jiggywiggy_challenge`).** The
  challenge reads `WorldTable::row(world).picture.read(rom)`,
  `.challenge` and `.time_limit` (its `sujiggy_entrypoint_3`, `_4`, `_5`);
  the table is L4's. Recommended: so.
  **Answered (2026-11-18, P4-15):** wave 5's plans take the table reads as written (R-up).
- **Q-4dL4-22 (demand on the collectibles owner).** L4 calls
  `jinjos_found(colour)`, `jinjo_count(colour)` (`func_800D1338`,
  `_129C`), `jiggy_collected(jiggy)`, `collect_jiggy(jiggy)`
  (`func_800D0B68`, `_0C78`), `cheato_page_spawned(level, page)`
  (`func_800D0A9C`), `collected_count(category)` (`func_800D035C`) and
  `set_item_count(item, count, show)` (`func_800D1864`, 4a g2's
  `CollectiblesWorld` name). Recommended: the owner's names win.
  **Answered (2026-11-18, P4-15):** wave 5's plans take the jinjo and jiggy calls as written (R-up).
- **Q-4dL4-35 (a ROM read by bus address).** `func_80800000_sujiggy` reads
  through `rom_read_word(address, &word)` with a KSEG1 cartridge address,
  not a ROM offset, and a fixed size of one word. The ROM stub
  (`serve = "rom_dma"`, I9) names the register of a ROM offset; whether
  it accepts a bus address is not stated. Options:
  - (a) runner: a `base` in `dma` (here the cartridge's KSEG1 base),
    subtracted before the copy;
  - (b) a plain stub with a random out-word (§9), so the ROM's values are
    not tested.

  Recommended (a).
  **Answered (2026-11-18, P1-01):** (a): `base` in the ROM-DMA stub's `dma` (I27); §9 uses it.

## 12. Checks

- [x] C read in full; 17 functions once each in §5.
- [x] O5 sources named; O6 for `_17`.
- [x] Grep: L2 director (`start_cutscene`, `start_cutscene_keeping_music`,
      `cutscene_runs`), `bt_rom::read::RomSource::read_word`,
      `bt_rom::verify::reflight_tamper_value` (the challenge's, wave 5).
- [x] No values of the table.
- Not checked: the meaning of `puzzle_counts` and `door_target` beyond
  their readers' loops (names preferred).
