## Findings: bt_game_core::subsystems::progress (from `core2/1EB3750.c`, `core2/1EA0690.c`, `core2/1EB45C0.c`; wave 4b, rest `rest_progress_a`, worker w8)

Of the plan `g4/progress.md` (45 functions, 43 ported in all, 2 dropped, none of them core) this part ports
**21 of its 23 assigned functions** into `crates/bt-game-core/src/subsystems/progress.rs` (the plan's one file,
section 6). Two are not ported because a service method they call is not declared on main (see "Missing
declarations"). The rest of the plan (the counters, the block allocation and free, the zeroing functions, the
word accessors, the save image's readers, `saved_total_time`, `saved_level_time`) is the next part's.

Specifications (one per TU, and one per behaviour that needs its own state) in
`verification/specs/bt_game_core/subsystems/`: `progress.toml` (the flag accessors and the reset list,
`core2/1EB3750.c`), `progress_blocks.toml` (the reset of block 0, the served heap, nullable block pointers),
`progress_abilities.toml` (`core2/1EA0690.c`), `progress_play_time.toml` (`core2/1EB45C0.c`). Adapter
`port_tests/src/subsystems_progress.rs` (the candidate and the world of `update_play_time`) with three thin
modules that expose their own `SPEC` and the same `candidate` (`subsystems_progress_blocks`,
`_abilities`, `_play_time`); one oracle test `port_tests/tests/subsystems_progress.rs` that runs the four files.

### Functions ported

All entries: **0 mismatches** (the oracle test, 22 entries, 21 originals; `func_800DAE9C` has two entries).

| Original | Rust item | Cases | Traps | What the cases hold |
|---|---|---|---|---|
| `func_800DA298` | `GameFlags::get` | 1526 | 0 | every range's two ends and the flag on each side (0x1F/0x20, 0x28/0x29, 0x5A4/0x5A5, 0x640/0x641, 0x6EC/0x6ED, 0x9C4/0x9C5, 0xAC3/0xAC4, 0xBB8/0xBB9, 0xC15/0xC16, 0xD48/0xD49, 0xD74/0xD75), 0xD54, 0xFFFF and flags 0 to 3456 (three of five fall in a store); every block's bytes random, all zero or all ones in a quarter each |
| `func_800DA3B8` | `GameFlags::store` | 1656 | 0 | the same flags with `value` 0, 1, 2, -1, `i32::MAX`, `i32::MIN` in every combination, then random; the global range's change test with the changed flag (0xD54) set and clear in the state |
| `func_800DA524`, `func_800DA544` | `GameFlags::clear`, `set` | 1519 each | 0 | as `get` (the ends of the ranges, the outside flags); `func_800DA544` is the store the global range calls itself |
| `func_800DA9E4` | `GameFlags::replace` | 1572 | 0 | as `store` with `value` 0, 1, 2, -1; the old value is compared |
| `func_800D9FFC` | `Progress::clear_reset_flags` | 1500 | 0 | the ROM word `D_8011B994` (0x6C9, block 1) read from the build; block 1 random |
| `func_800DA0B4` | `Progress::reset_first_block` | 400 | 0 | block 0 NULL in about a quarter (the served heap's allocation, 176 bytes, compared as a heap record) and present with random bytes (zeroed by `rare_memset`, which runs for real); blocks 1 and 2 present or NULL and untouched |
| `func_800C6E58` | `abilities_hook` | 600 | 0 | empty: the state words stay |
| `func_800C6E18`, `func_800C6E38` | `Progress::ability_used`, `ability_learned` | 607 each | 0 | abilities 0 to 80 with 0, 1, 0x3B, 0x3C, 0x42, 0x4F, 0x50; the returned word is compared (the K&R function without `return`, see "C lookups") |
| `func_800C70B0`, `func_800C70D0` | `Progress::set_ability_learned`, `set_ability_used` | 628 each | 0 | the same abilities with `value` 0, 1, 2, -1 and random |
| `func_800C6E60`, `func_800C7010` | `Progress::grant_starting_abilities`, `grant_all_abilities` | 600 each | 0 | random flag state (word, three blocks, global and extra bytes); every list's two ends are covered by the random bits |
| `func_800DACD0` | `PlayTime::reset` | 800 | 0 | 14 random times |
| `func_800DAD10` | `PlayTime::total` | 800 | 208 | the plan's times (0, 0.999, 1.0, 65534.5, 65535.0, 65536.0, 2.0e8, 1.6e8, 3.0e9, -1.0, -70000.0) in a quarter of the elements, random 0 to 70000 otherwise; a sum outside `i32` stops (both sides) |
| `func_800DADEC` | `PlayTime::level_seconds` | 805 | 15 | levels 14, 15, 17, 26, 27 and 14 to 27; the unsigned conversion, including the negative times |
| `func_800DAFC4` | `PlayTime::SAVE_LEN` | 800 | 0 | the constant 0x1C |
| `func_800DAFCC` | `PlayTime::write_save` | 802 | 222 | the 28-byte target random, all zero or all ones in a quarter; a stop leaves the levels before it written (compared) |
| `func_800DB67C` | `PlayTime::read_save` | 818 | 0 | `size` 0 to 70 with 0, 1, 2, 27, 28, 29, 30, 63, 64 (more than the 28 bytes the function reads; the buffer is 64 bytes), data random |
| `func_800DAE9C` | `update_play_time` | 800 + 800 | 0 | mode 3 with the player present or not (two stubs, `random_bool` for the player), and mode 4; levels 0, 0xD to 0x12, 0x1A to 0x1C, 0xFF and 0 to 32; the frame's retraces 0 to 15 (`func_800D9004` runs for real over `D_8012C764`); times around the one-second and the 65535 caps |

Unit tests (`subsystems::progress::tests`, 22 added to the 3 of K0-D): every range's ends and the flag outside it,
the bit numbering from 1, the word's bit n, any non-zero value sets, `replace`, the global change flag
(0 over 0, 1 over 0, 1 over 1, 2 over a set flag, only in the global range), the missing-block panics (a read and
a store) and that a missing block matters only in its range, the two ability ranges and their overlap, the flag sum's
wrap, the starting and all-abilities lists, the reset list, the first-block reset (allocation and zeroing),
the total's float rounding (2^24 plus 1.0) and its stop, `level_seconds` (the halfword, both panics), the save
section (big-endian, the cut to 16 bits, a short save, a long save).

What runs for real in the oracle: the TU's own functions and the bit helpers (`bitfield_get_bit`,
`bitfield_set_bit`) wherever a function of another TU of the plan calls the flag store (`allow` in
`progress_abilities.toml`), `func_800D9004` (the frame's unclamped time), `rare_memset` and the served heap. Stubbed:
the game mode (`func_800A8184`) and the main player's presence (`func_80090128`) of `update_play_time`.

### Missing declarations (the two functions not ported)

| Function | What is missing | Where |
|---|---|---|
| `func_800C6DA0` (F1 `use_ability`) | `MusicWorld::start_track_if_free(&mut self, track: i32)` (`func_800FC6B0`, `g4/progress.md` stand-ins, "4a g3 `MusicWorld` with this group's additions"); `MusicWorld` on main has `start_track` (`func_800FC660`) only | `actors/framework/world.rs` (a shared file) |
| `func_800C7074` (F7 `learn_ability_announced`) | `FrameworkWorld::broadcast_message(&mut self, message: Message, argument: i32)` (`func_80101238`); `FrameworkWorld` on main has five methods. The 4a function `messages::broadcast<W: ActorWorld>` exists, but a direct call is not an oracle-visible stub (the plan fixes the service method, `FrameworkWorld`; INTERFACE 5.1: a function with only the `ActorWorld` bound is called directly, which makes the original's call to `func_80101238` unloggable in the adapter) | `actors/framework/world.rs` |

Their bodies are two lines each (the plan's contract C5): `use_ability` returns when `Progress::ability_used` is set;
otherwise it calls `start_track_if_free(0xE)` unless the ability is 0x42, then `set_ability_used(ability, 1)`;
`learn_ability_announced` calls `set_ability_learned(ability, learned)` and, if `learned != 0`, `broadcast_message(0x1A, ability)`.
A `deferred.toml` fragment lists both (waits_for_step); the specification `progress_abilities.toml` says where their
entries go (the stubs `func_800FC6B0` and `func_80101238`, with the flag store under `allow`).

### Deviations from the plan

| Plan id | What I did | Why | Evidence |
|---|---|---|---|
| F33 `update_play_time` (bound `LevelWorld`) | the bound is `ManagerWorld` (K0-D's trait); the plan's `LevelWorld` is not declared | `ManagerWorld::current_level(&self) -> LevelId` is the state accessor the plan's `LevelWorld` describes ("the current level, 4b-1 `ManagerWorld`, `D_8012762C`: state, not a call"); INTERFACE 5.2.3 row 5 changed it to `&self` for exactly this use; a second trait would declare a copy of the owner's item | K0-D's report ("rows 5"), `world/manager.rs` |
| F19 `GameFlags::reset_block` (fixed, part b) | a **private** `reset_block(block)`, without `#[doc(alias)]` and without an entry of its own, written in this part | `func_800DA0B4` (F9, this part) calls `func_800DA054`; the oracle compares block 0's allocation and zeroing through F9. The entry point of `func_800DA054` (a block and a length as inputs) and the resets of blocks 1 and 2 are the next part's: it gives the function its alias, makes it `pub` and adds the entry | `progress_blocks.toml` header; the unit test `the_first_block_reset_allocates_or_zeroes` |
| F2 to F4 (`ability: AbilityId`) | the flag sum is cut to 16 bits through `GameFlag::offset` (plan C5, column "wraps"); the specification keeps the ability in 0..0x50 | the plan's domain; an ability whose sum leaves 0..0xFFFF would add into a wrong flag where the original's `int` reaches no store. The game passes constants and table values below 0x50 (not traced beyond the plan's statement) | plan C5, `a_flag_sum_keeps_the_low_16_bits` |
| F8 (`D_8011B994`) | the specification reads the ROM word by symbol (`[[rom]] reset_flag`); the port's `ProgressTables::reset_flags[0]` is `GameFlag(word as u16)` | the table is initialised data (R-1.10): `bt_game`'s loader fills it at run time | `progress.toml` |

No other deviation. The signatures of the plan's other ported items are as declared (names, aliases, `&self`/`&mut self`,
`i32` raw values O1). Private helpers added below the planned ones: `GameFlags::place`, `block`, `block_mut`,
`reset_block`, the enum `Store`, `capped_sum`, `PLAY_TIME_CAP`.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| all three TUs, read before the specification | spec design (state words, stubs, inputs) | nothing the plan misses. Two details the plan states only in outline: `func_800DAE9C`'s `MIN(65535.0f, sum)` is `65535 < sum ? 65535 : sum` (so the frame time is read once when the sum is over the cap, twice below it; the port reads it at the same places, which only a logged stub could show, and the frame time is state here), and `func_800DAFCC`'s expression `(s16)(u32)f >> 8` casts first, so the high byte is bits 8 to 15 of the unsigned conversion (the plan: "low 16 bits") |
| `func_800C6E18` | confirm (D-row of the plan: K&R without `return`) | the assembly of `oracle_build/us` (`mips-linux-gnu-objdump`, one function): it calls `func_800DA298(a0 + 0xEE)` and returns, `$v0` untouched. The oracle compares the returned word in every case of the entry |

### Narrowed domains and glitch candidates

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `GameFlags::get`, `store` (and the siblings of the next part): a flag in the range of a missing block | "progress: flag of a missing block" | fragment `deviations.md`, row 1 (glitch candidate; latent: the game resets the blocks at start-up, not traced) |
| `PlayTime::level_seconds`: a level outside 0xE to 0x1B | "play time of a level outside the fourteen" | fragment `deviations.md`, row 2 (glitch candidate; P2-50 closed the domain: the pause menu's totals page) |
| the float conversions of `total`, `level_seconds`, `write_save` | the float trap of `bt_core::math::float` ("floating-point exception: ...") | none: the console stops the same way (R-4.5b); both sides are compared (`traps = "float_to_int"`, 208, 15 and 222 cases) |

### Assumptions

- **\[A\]** A flag handed to the accessors is a halfword (T7, `GameFlag(u16)`): the original's `int` is never outside 0..0xFFFF for a caller that passes a header constant or a table entry (the plan's O5 narrowing; not traced through every caller of the 215 call sites of `func_800DA298`). The specification keeps its flag input in 0..3456 with 0xFFFF.
- **\[A\]** The game's start-up resets the three blocks before any flag is read (the plan's O4); the oracle keeps every block present except in `progress_blocks.toml`.
- **\[A\]** The oracle cannot see which of the frame time's reads the original takes (the stub of `func_800D9004` would be logged, but it runs for real here); the port reads at the places of the C.

### Findings

- **\[D\]** `func_800C6E18`: K&R definition declared `s32`, no `return`; the result is `func_800DA298`'s left in `$v0` (assembly read; fragment `decomp_notes.md`).
- **\[G, latent\]** `func_800DA298`, `func_800DA3B8`: a flag in the range of a missing block reads or writes through a NULL pointer (fragment `deviations.md`).
- **\[G, latent\]** `func_800DADEC`: the level is not range-checked (fragment `deviations.md`).
- **\[E\]** The six range tests of the accessors are one private `place` (plan section 6, preferred): equivalent because the function stores nothing and the oracle compares each range's ends.
- **\[E\]** `func_800DAD10`'s `int +=` of a float is `sum = truncate(sum as f32 + seconds)` (plan C6): the oracle meets sums above 2^24 (where the float sum rounds) through the specials 1.6e8 and 2.0e8; the unit test `the_total_rounds_the_float_sum_before_each_truncation` holds the rounding case.
- **\[Q\]** None open for this part. `GameFlag::offset` is declared in the plan's type block but not on main; it is added here (a method of this file's type).

### Changes to code on main and shared files

None outside `crates/bt-game-core/src/subsystems/progress.rs` (this unit's own file) and its new spec and report
files. The runner repository: the adapter, its three thin modules, the oracle test, and the `pub mod` lines of
`port_tests/src/lib.rs` (fragment `lib_rs.txt`; all four modules expose `SPEC` and `candidate`, so each gets a fuzz
registry entry; no helper module). Fragments: `mapping.toml` (the verification kind of two TUs confirmed),
`deferred.toml` (the two functions above), `deviations.md` (two rows), `decomp_notes.md` (one row). No
`types.toml` fragment: the part adds no type (`Store` is private; the catalogue entries `Progress`, `PlayTime`,
`GameFlags`, `ProgressTables` are K0-D's). No `cargo_deps.txt`.

### The mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`): every range boundary and base,
every arm of `get` and `store`, the change test, `set`, `clear`, `replace`, the reset of block 0, the block lengths,
the ability bases and lists, the play time's sums, conversions, shifts, byte order, caps, levels and index. The
ticket, the result path and the counts are in the final answer (the report is in the hashed tree).

---

## Part b: `rest_progress_b` (worker w8)

The second and last part of `g4/progress.md`. It ports **22 of its 24 assigned functions** into
`crates/bt-game-core/src/subsystems/progress.rs` and drops two as the plan decides (`func_800DA1E0`, D-20;
`func_800DA130`, D-21, Q-4b4-4); both live on as doc aliases (`GameFlags::blocks`, `reset_second_block`), so the
mapping's coverage sees them. With part a, **every function of the plan is ported or dropped; none is deferred.**

The specifications of part a were extended, none rewritten: `progress.toml` (the counters, the word, the zeroing
functions, the copies of block 0, the save image's flag reader), `progress_blocks.toml` (the reset of every block, the
two anti-tamper fills, the free), `progress_abilities.toml` (`use_ability`, `learn_ability_announced`) and
`progress_play_time.toml` (the two readers of the saved times). The adapter `port_tests/src/subsystems_progress.rs` got
the arms of the new entries and the new traits' stubs in its world.
The undefined counts below were read from a run of the harness report (`Report::undefined`); the oracle test's own
line is unchanged, because the mutation tool parses it.

### Functions ported

All entries: **0 mismatches** (oracle test `subsystems_progress`, 4 specification files, 46 entries).

| Original | Rust item | Cases | Traps | Undefined | What the cases hold |
|---|---|---|---|---|---|
| `func_800C6DA0` | `use_ability` | 609 | 0 | 0 | abilities 0 to 80 with 0, 1, 0x3B, 0x3C, 0x41, 0x42, 0x43, 0x4F, 0x50 over random flag words (the used flag is set in about half the cases); stubs `func_800FC6B0` (track, compared) and the flag store for real |
| `func_800C7074` | `learn_ability_announced` | 628 | 0 | 0 | the same abilities, `set` 0, 1, 2, -1 and random; stub `func_80101238` (message 0x1A, the ability) |
| `func_800DA564` | `GameFlags::counter` | 1656 | 0 | 108 | every range's two ends and the flag on each side, 0xD54 and 0xFFFF, flags 0 to 3456; `bits` -1, 0, 1, 31, 32, 33 and 0 to 40 (the word's shifts wrap at 32); a field that leaves its block, the global or the extra bytes is undefined in the port (see the glitch candidates) |
| `func_800DA7A8` | `GameFlags::set_counter` | 2956 | 0 | 322 | the same flags and bits, plus 3002 bits (the word range's field through every range up to the global one); `value` 0, 1, 2, -1, 5, both ends of an `int` and 0x55555555 (the global range's raw change test) |
| `func_800DA944` | `GameFlags::increment_counter` | 1656 | 0 | 93 | as `counter` |
| `func_800DA980` | `GameFlags::count_set` | 1682 | 0 | 0 | as `counter` with 3500 flags (every range once) |
| `func_800DAA1C`, `func_800DAA28` | `GameFlags::word`, `set_word` | 1500, 1505 | 0 | 0 | the word's special values; `set_word` 0, 1, -1 and both ends of an `int` |
| `func_800DA048`, `func_800DA238`, `func_800DA268` | `clear_word`, `clear_global`, `clear_extra` | 1500 each | 0 | 0 | random flag words: only the one store changes |
| `func_800DABF0` | `GameFlags::global_bytes` | 1504 | 0 | 0 | the two out-parameters: the length 12 and the address of `D_8012C780` (the adapter checks that the returned slice is the port's own array) |
| `func_800DAC08` | `GameFlags::first_block_len` | 1500 | 0 | 0 | the constant 176 |
| `func_800DAC10` | `GameFlags::load_first_block` | 1512 | 0 | 0 | a 200-byte source, `length` 0, 1, 175, 176, 177, 200 and 0 to 200; `rare_memcpy` runs for real |
| `func_800DAC50` | `GameFlags::store_first_block` | 1502 | 0 | 0 | a 180-byte target: the four bytes behind the block stay |
| `func_800DAC78` | `saved_flag` | 1509 | 0 | 0 | a 128-byte image; the section lookup answers yes or no with an offset of 32 to 64 and a length of 0 to 40 (stub `_glgamedata_entrypoint_3`: its section number, 6, is compared); flags 0 to 400 with 0x20 to 0x2A (bit indices -8 to 2: the truncating division, the reads before the section) |
| `func_800DA054` | `GameFlags::reset_block` | 3 x 401 | 0 | 0 | one entry per block with the block and its own length as the inputs (the original's length argument is the block's in every caller); a block missing or present, zeroed by `rare_memset` |
| `func_800DA0D8`, `func_800DA104` | `reset_second_block`, `reset_third_block` | 400 each | 0 | 0 | the block's reset and the logged anti-tamper fill (`_gldbDll_entrypoint_2`, `_1`); the other blocks stay |
| `func_800DA188` | `GameFlags::free_blocks` | 400 | 0 | 0 | each block missing in about a quarter of the cases; a free is logged as the reference the pointer held, in the order 0, 1, 2, and the pointer is NULL after |
| `func_800DB7C0` | `saved_total_time` | 800 | 0 | 0 | section 3 at offset 32 to 64, length 0 to 40 (odd lengths included), or no section; the sum of the halfwords |
| `func_800DB83C` | `saved_level_time` | 812 | 0 | 0 | levels 0 to 40 with 0xD (reads before the section), 0xE, 0xF, 0x10, 0x11, 0x12, 0x1B, 0x1C, 0x22, 0x23; the section's length 0 to 40 with 20 and 21 so that the level `count + 0xE` (one past) is reached |
| `func_800DA130`, `func_800DA1E0` | (dropped) | - | - | - | Q-4b4-4 and D-20; aliases only |

Unit tests: 35 added to the module's tests (60 in all): the counters in the word (bit n, the shift wrap, a field past
flag 0x1F into block 0 and into the global range), in a block, in the extra bytes, the global range's whole-field change
test (0 over 0, 5 over 0, 5 over 5, 0xD over 5, a length of 0), the length of 0 or below on a missing block, the missing
block's panic, the field past the end of a block and of the global bytes (panics) and up to the last bit (fits), the
increment's cut, `count_set` across the ranges and past 0xFFFF, the three block resets, the free, the zeroing, the
word, the global bytes, the copies of block 0 (shorter source, longer buffer, exact buffer, missing block, short
buffer), `use_ability` and `learn_ability_announced` over a logging world, the two fills, the three readers of a save
image (before the section, one past, outside the image).

### Deviations from the plan

| Plan id | What I did | Why | Evidence |
|---|---|---|---|
| F15, F16 (C2: "a field crossing a range's end") | a field that leaves its block, the global or the extra bytes panics with "progress: counter field past the end of its store"; a length of 0 or below touches no store | the original reads or writes the memory behind the store (the next heap object, or the globals that follow); by the wave's rule an access beside a block panics with a unique message and gets a glitch-candidate row; the plan names the case but not the outcome | the C of `func_800DA564`, `func_800DA7A8`; oracle: 108, 322 and 93 undefined cases, the rest equal; DEVIATIONS fragment row 1 |
| F24, F25 | a missing block 0 panics with "progress: the first flag block is missing"; a target shorter than block 0 panics with "progress: save buffer shorter than the first flag block" | C4 says "a missing block 0: panic"; the message is unique to these two (the flag accessors' message says "flag"), and the short buffer is the original's overrun of the caller's buffer | DEVIATIONS fragment rows 2 and 3; unit tests |
| F28, F38, F39 (C8) | a byte outside the save image panics with "progress: saved_flag / saved_total_time / saved_level_time reads outside the save image" | C8 says "an index outside `save`: panic"; one message per function | DEVIATIONS fragment row 4; unit tests |
| F19 `reset_block` | the block argument is asserted below 3 ("progress: flag block above 2") | the original indexes beside its three pointers; every caller passes a literal 0 to 2 | DEVIATIONS fragment row 5; unit test |
| F37 / §0.2 stand-ins `VerifyWorld`, `SaveDataWorld` | declared in `subsystems/progress.rs`, beside the functions that use them; not in a shared file | K0-D did not declare them (INTERFACE and main have neither); they are traits only this plan calls (the brief: a query trait only the plan uses goes into the plan's own file) | `crates/bt-game-core/src/subsystems/progress.rs` |

No other deviation: the signatures, names, aliases, and receivers are as the plan declares them (`use_ability<W: ProgressState + MusicWorld>`,
`learn_ability_announced<W: ProgressState + FrameworkWorld>`, `reset_second_block<W: ProgressState + VerifyWorld>`,
`saved_flag<W: SaveDataWorld>`, ...). `GameFlags::reset_block` is now `pub` with its alias (part a had it private).
Private helpers below the planned items: `GameFlags::flag_after`, `read_field`, `write_field`, `field_fits`, `save_byte`,
`save_halfword`, the constants of the sections and of the jingle.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800DA564`, `func_800DA7A8`, `func_800DA980` (read with the whole of `core2/1EB3750.c`) | plan unclear | (1) the helpers' loops do not run for a length of 0 or below, so a missing block's pointer is never read then (the port must not panic there); (2) in the global range `func_800DA7A8` still compares the (empty) field with the raw value and sets flag 0xD54 when `set` is not 0; (3) the word range's loops shift by `start + i` and by `i`: MIPS takes the amount modulo 32, so a field over bit 31 wraps (the plan's "shifts take the amount modulo 32" says it for the word range only); (4) the word range's stores call `func_800DA3B8` with the masked bit as the raw value, so a field reaching 0xBB9 meets the global change test with values such as 2 and 4 |
| `func_800DAC78` | plan unclear | the bit index `flag - 0x28` goes through the truncating division and `& 7` of the byte helper: flags 0x21 to 0x28 read byte 0 of the section, lower ones read before it (the plan says only "bit indices 0 and below") |
| `func_800DB7C0`, `func_800DB83C` | confirm | the count is `length / 2` of an unsigned length; the test is a signed `count < level - 0xE`; nothing else bounds the read |
| `func_800C7074`, `func_800C6DA0` | confirm | the announcement condition is the argument `set != 0` (not the stored flag); the jingle's switch has the one silent case, ability 0x42 (0x3C + 6) |

### Narrowed domains and glitch candidates

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `GameFlags::counter`, `set_counter` (and `increment_counter`): a field past the end of its store | "progress: counter field past the end of its store" | fragment `deviations.md`, row 1 (glitch candidate, reachability unknown) |
| the same two and `load_first_block`, `store_first_block` on a missing block | "progress: flag of a missing block" (counters), "progress: the first flag block is missing" (the copies) | row 2 (glitch candidate, latent) |
| `GameFlags::store_first_block`: a target shorter than block 0 | "progress: save buffer shorter than the first flag block" | row 3 |
| `saved_flag`, `saved_total_time`, `saved_level_time`: a byte outside the image | "progress: saved_flag reads outside the save image", "progress: saved_total_time reads outside the save image", "progress: saved_level_time reads outside the save image" | row 4 (the reads before the section and one past it are reproduced, not panics) |
| `GameFlags::reset_block`: a block above 2 | "progress: flag block above 2" | row 5 (unreachable) |

### Assumptions

- **\[A\]** The oracle cannot compare a field that leaves its store (the original's result depends on the memory behind
  the object): the specification draws such fields and the adapter reports them as undefined in the port (322 of 2956
  cases of `set_counter` at most; counted, not compared). The unit tests hold the port's panic.
- **\[A\]** The anti-tamper fills are stubs that only log (the plan's section 9); what they write into the flags is
  `bt_rom::verify`'s, compared there. The real world's `VerifyWorld` has to run them after the reset, in this order.
- **\[A\]** A flag handed to `saved_flag` and the counters is a halfword (T7), as in part a.
- **\[A\]** `func_800DABF0`'s out-parameters: the oracle compares the length and the address of `D_8012C780`; that the
  port's slice is the global array is an assertion of the adapter (pointer equality), not of the harness.

### Findings

- **\[G, unknown\]** `func_800DA564`, `func_800DA7A8`: no test of the field against the end of its store (fragment `deviations.md`).
- **\[G, latent\]** `func_800DAC10`, `func_800DAC50`: through the null pointer of a freed block 0; `func_800DAC50` also overruns a short caller buffer (fragment).
- **\[G, latent\]** `func_800DAC78`, `func_800DB7C0`, `func_800DB83C`: no test against the save image; the level `count + 0xE` reads one halfword past the section, a level below 0xE before it (fragment; reproduced).
- **\[G, unreachable\]** `func_800DA054`: the block index is not checked (fragment).
- **\[E\]** `func_800DA054` takes only the block: the length is the block's own in all three callers (the specification fixes both inputs, one entry per block).
- **\[E\]** `func_800DA0D8`, `func_800DA104`: the two overlay fills go through `VerifyWorld` (Q-4b4-4, a); `func_800DA130` (the same two calls every 1024 frames, no caller) is dropped (D-21): its alias is on `reset_second_block`.
- **\[E\]** `func_800DA1E0` (defrag) is dropped (D-20); its alias is on `GameFlags::blocks`.
- **\[D\]** `func_800DA130` (comment of the C, not mine): its second branch is unreachable (a failed 0x3FF test fails the 0x7FF test as well); no fragment row (the function is dropped).
- **\[Q\]** `VerifyWorld` and `SaveDataWorld` are declared in `subsystems/progress.rs` because no K0-D declaration exists; if 4d's save reader (`_glgamedata_entrypoint_3`) is declared as a trait of its own, `SaveDataWorld` moves there (the coordinator decides; no behaviour changes).

### Changes to code on main and shared files

- `crates/bt-game-core/src/actors/framework/world.rs` (the brief's exception, no default body): `FrameworkWorld::broadcast_message(&mut self, message: Message, argument: i32)` (`func_80101238`) and `MusicWorld::start_track_if_free(&mut self, track: i32)` (`func_800FC6B0`); the `use` of `Message`. **No generated stub macro covers either trait** (`test_stubs.rs` has none for them) and `FrameworkWorld` has no implementor in either repository, so no macro was touched. `MusicWorld` has one test world, `ItemWorld` of `port_tests/src/actors_framework_talk_control_item_joy.rs`: it got an unreached `start_track_if_free` (that adapter does not reach it).
- `crates/bt-game-core/src/subsystems/progress.rs`: the plan's own file.
- The runner repository: `port_tests/src/subsystems_progress.rs` (the adapter), `port_tests/tests/subsystems_progress.rs` (unchanged), the item world above. No new adapter module and no `pub mod` line (part a's four modules stay): `lib_rs.txt` is not needed.
- Fragments (in `integration/`): `deferred.toml` (removes the two entries of part a), `deviations.md` (five rows), `mapping.toml` (the status and notes of `core2/1EA0690.c` and `core2/1EB3750.c`; `core2/1EB45C0.c` stays in progress: its cutscene functions belong to another module). No `types.toml` (no new struct; the traits are not catalogue types), no `decomp_notes.md`, no `cargo_deps.txt`.

### Deferred entries closed

`core2/1EA0690.c`: `func_800C6DA0`, `func_800C7074` (the fragment `deferred.toml` removes the entry; checked on a scratch copy of the register with `check_mapping.py deferred`: 0 problems).

### How many runs

Oracle test (`subsystems_progress`): 3 runs until green (the first run was green; the second after the `reset_block` assert, the third after the two extra special values). Port gate: 1 full run, all commands pass.

### The mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`) over the functions of this part: every branch, comparison, bound, constant, index, base, order and range of the counters and their helpers, the resets, the free, the zeroing and the copies, the ability functions and the three readers of a save image. The ticket, the result path and the counts are in the final answer (the report is in the hashed tree).
