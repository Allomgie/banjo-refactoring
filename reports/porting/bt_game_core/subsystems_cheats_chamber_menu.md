# Port report: `subsystems::cheats::code_chamber` and `subsystems::cheats::menu` (L4)

## Wave 4d unit l4/cheats — the code chamber and Cheato's podium menu

Worker w5, session W4_P03. Status: **31 of 31 functions ported and verified**, with one exception by plan: the empty
first update `func_8080000C_chcheatomenu` is dropped (no Rust item carries its alias; the descriptor's slot is `None`).
So 30 originals carry an alias and the 31st is dropped by the plan. Port in
`crates/bt-game-core/src/subsystems/cheats/code_chamber.rs` (17 originals of `overlays/ch/coderoombits.c`, kind
0x3CE) and `cheats/menu.rs` (14 originals of `overlays/ch/eatomenu.c`, kind 0x18A); unit tests in the two files
(`mod tests`: 10 and 8). Every ported function carries its `#[doc(alias)]`.

Size of the code, by the method the coordinator asked for (end of the last `jr ra` plus its delay slot, not the start
of rodata): `coderoombits.c` 4148 B (0x80800000 to 0x8080102C+8), `eatomenu.c` 2156 B (to 0x80800864+8): 6304 B
(the plan's 6336 B includes 32 B of padding behind the last return).

### Function table

| Original | Rust item |
|---|---|
| `chcoderoombits_entrypoint_0` | `code_chamber::kind_entry` |
| `func_8080000C_chcoderoombits` | `code_chamber::first_update` |
| `func_80800058_chcoderoombits` | `code_chamber::update` (with `wait_for_player`, `wait_for_aim`) |
| `func_8080033C_chcoderoombits` | `code_chamber::on_message` |
| `func_8080040C_chcoderoombits` | `code_chamber::dialog_done` |
| `chcoderoombits_entrypoint_1` | `code_chamber::code_chamber_hit` |
| `func_808004B8_chcoderoombits` / `_8080091C_` / `_80800998_` | `CodeChamber::reset_codes` / `reset_reversed` / `reset_plain` |
| `func_8080052C_chcoderoombits` | `code_chamber::enter_letter` (with `light_letter`) |
| `func_8080077C_chcoderoombits` | `code_chamber::finish_code` |
| `func_80800B40_chcoderoombits` | `code_chamber::code_unavailable` |
| `func_80800BF4_chcoderoombits` | `code_chamber::update_glows` |
| `func_80800D90_chcoderoombits` / `_80800E28_` | `CodeChamberGlow::light` / `CodeChamber::fade_glows` |
| `func_80800FDC_chcoderoombits` | `code_chamber::unlocked_cheat_count` |
| `chcoderoombits_entrypoint_2` | `code_chamber::tint_letter` |
| `chcheatomenu_entrypoint_0` | `menu::kind_entry` |
| `func_8080000C_chcheatomenu` | **dropped** (empty first update, per the plan) |
| `func_80800014_chcheatomenu` | `menu::update` |
| `func_80800150_chcheatomenu` | `menu::draw` |
| `func_808000D4_chcheatomenu` | `menu::on_message` |
| `func_80800194_chcheatomenu` | `menu::toggle_row` |
| `func_80800364_chcheatomenu` | `menu::place_menu` |
| `func_80800428_chcheatomenu` | `menu::fill_rows` |
| `func_8080052C_chcheatomenu` | `menu::on_menu_event` |
| `func_8080058C_chcheatomenu` | `menu::wait_for_talk` |
| `func_80800668_chcheatomenu` | `menu::open_menu` |
| `func_80800720_chcheatomenu` / `_808007B8_` | `menu::start_pod_camera` / `stop_pod_camera` |
| `func_80800800_chcheatomenu` | `menu::known_cheat_count` |

Design. Both are kinds in wave 5's pattern (`ActorInfo<W>` with free-function hooks, typed blocks). Each module has its
own narrow service trait, one method per original callee (`ChamberServices`, `MenuServices`), and a `*Bounds`
supertrait with a blanket impl; only `CheatWorld` (4b-4) is reused. The code table (`D_808011F4_chcoderoombits`), the
6 by 5 letter grid (`D_808011B8_chcoderoombits`) and the glow colour are ROM content: the world hands them out as
`ChamberTables` and the oracle declares them as the case's state or `[[rom]]` by symbol; no value of them is written
into the Rust code, a unit test or this report. The same goes for the menu's three colours and the pod camera's rows
(`CheatMenuTables`). The option menu is U1's record: its setters and readers (`gcnewoption_entrypoint_8..40`) are called
directly (and run for real in the oracle); the entry points that need the world (update, draw, make, destroy, the
title's portrait: 0, 1, 4, 6, 32) are service methods and stubs.

Findings of the unit:

- **The glow bug.** `func_80800E28_chcoderoombits` (`fade_glows`) stores the remaining fraction of a *rising* glow times
  0.6 into the glow's integer **state** instead of its timer, so a rising glow goes out at once (state 0) or becomes -1.
  The port reproduces it (`CodeChamberGlowState` is an `i32` newtype so that the stored number is kept); a unit test
  pins it and the oracle compares the state word. DEVIATIONS row in `integration/deviations.md`.
- **`func_8080052C_chcheatomenu` calls `func_80800428_chcheatomenu()` without arguments** (event 0). The registers still
  hold actor and menu (assembly read), so the port passes both (category D, `integration/decomp_notes.md`).
- **`func_8080052C_chcoderoombits` returns the value of `func_8080077C_chcoderoombits`** after a finished code, and the
  hit node reads it as the answer of the code; the port returns it as a `bool`.
- **The oracle needs the overlay's real function names.** A stub or an `allow` on the loader name
  (`_gcnewoption_entrypoint_N`) is not used: with `callees = "function"` the loader stub runs for real and leaves the
  allowed code; the stubs and the `allow` rows name the overlay's own functions (`gcnewoption_entrypoint_N`). The
  sibling functions of the TU that a function calls (`toggle_row` from `fill_rows`, and so on) must be listed in
  `allow`, as the specification runs one function for real. This cost four of the seven oracle runs (together with the table's end row and the state indices).
- **The code table has 22 rows plus the terminating zero row**, which the image holds behind the table; the case's state
  holds the 22 rows (a `[[state]]` cannot name a symbol plus offset), the ROM image supplies the terminator.
- **Hooks.** The descriptors' hook pointers are checked by unit tests (`fn_addr_eq`) and the mutation check.

### Deviations from the plan

- **Own narrow service traits** (`ChamberServices`, `MenuServices`) instead of the plan's `KindBounds`, `DialogKitWorld`
  and `SubgameWorld`, which do not exist on main (standing note 12). Accepted by the coordinator.
- **Glow types are named `CodeChamberGlow`, `CodeChamberGlowState`, `CodeChamberCell`** (plan: `Glow`, `GlowState`,
  `GridCell`): `Glow` and `GlowState` are in `mapping/types.toml`. Accepted.
- **`menu: OptionMenuAt` on `place_menu`, `fill_rows`, `toggle_row` and `on_menu_event`** (the plan omitted it; the C
  takes the menu), and `on_message` gets the menu from `reply_menu()` (`func_80101080`). Where C and plan differ, the C
  wins (coordinator, 2026-12-09).
- **`CodeChamberSubGameBlock`** is a provisional opaque 0x18-byte stand-in for the subgame state at the start of the
  chamber's block; unit 5c-6 owns the subgame and the block is to be replaced by its `SubGame`. No `types.toml` entry
  (listed under "Shared or provisional" below).
- **`update` has two spec variants (A and B)** for the oracle: A draws a player who aims, with a non-blocking attack
  and no running dialog; B a player who does not aim, a blocking attack and a running dialog (the player calls are
  stubs with fixed answers per variant, so the two branch families need two stub sets).
- **`func_8080000C_chcheatomenu` is dropped** as the plan says and the coordinator confirmed; it needs no mutant. It is
  named in the TU's `rust_notes`.

### Shared or provisional

- `CodeChamberSubGameBlock` (provisional, see above).
- `CheatWorld` (`subsystems/cheats.rs`, 4b-4) is reused unchanged.

### C lookups

- `func_8080052C_chcheatomenu` (event 0): the call without arguments, see Findings; assembly read.
- `func_8080052C_chcoderoombits`: the return value of a finished code; assembly read.
- `func_80800E28_chcoderoombits` (`fade_glows`): the glow bug; assembly read.
- `func_80800058_chcoderoombits`, `func_80800668_chcheatomenu`: the order of the camera and lock calls (compared by the
  oracle as the stub order).

### Glitch candidates

Rows in `integration/deviations.md` (the glow bug and the following panics, none reachable in the game):

- `code_chamber_hit`: **"code chamber hit without a chamber"**.
- `enter_letter`: **"code chamber: a code's progress is outside its letters"** and **"code chamber: a letter's glow number
  is outside 1 to 26"** (also in `tint_letter`).
- `marker_of` in both modules: **"code chamber: the actor has no marker"**, **"cheat menu: the actor has no marker"**.
- `option_index` (menu): **"cheat menu: a row outside the menu's options"**.

### Oracle

Two oracle tests, each under 20 s of test time. `subsystems_cheats_menu`: 13 originals, 300 to 391 cases each, 0 traps, 0 undefined,
0 mismatches. `subsystems_cheats_code_chamber`: 17 originals plus the second `update` variant, 400 to 463 cases each,
0 traps, 0 undefined, 0 mismatches. Oracle runs: **7** (menu `w5-o0001` to `-o0004`, chamber `w5-o0005` to `-o0007`);
the passing ones are `w5-o0004` and `w5-o0007`.

Specifications are generated by `workers/w5/scripts/gen_menu_spec.py` and `gen_chamber_spec.py` (edit the scripts).

### Helpers

No new `port_tests` module without `pub const SPEC:`: both adapters
(`subsystems_cheats_menu.rs`, `subsystems_cheats_code_chamber.rs`) carry their `SPEC`.

### Deferred entries

None closed, none opened.

### Mutation check

Tool: `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/make_mutants.py`, frozen after the first
generation; later mutants appended with new ids by `scripts/make_append.py` and a second append, letters B and C).
591 mutants in the file: 483 of the first generation (menu `cm-A000..`, chamber `cc-A000..`), 29 appended (B), 74 appended
(C) and 5 appended after the review (D: `cm-D001..D005`). Every aliased function has at least one mutant (the empty first update of the menu is dropped and needs none);
the descriptors' hooks have swapped-pointer mutants (`cc-A062` was not applied, its fixed version is `cc-B010`) and
a `fn_addr_eq` unit test each. Five tickets ran (`w5-0001` to `w5-0003` the three chunks of the first full round, `w5-0004` and `w5-0005` the rounds of fixes); the last verdict of every mutant (585 applied, one not applied):

| verdict | mutants |
|---|---|
| caught by the oracle | 474 |
| caught by a unit test only | 24 |
| expected-equivalent (survived, with reason) | 15 |
| survived, superseded (see below) | 21 |
| build-error (frozen, never rerun) | 51 |
| not-applied | 1 (`cc-A062`, superseded by `cc-B010`) |

What the rounds changed (every gap closed in the spec, a unit test or a mutant's targets):

- **Wrong targets, not oracle gaps.** A mutant sits in a function that several originals run. `CodeAction::from_number` (read
  by the adapter for every function that uses a row) and the chamber's helpers `finish_code`, `code_unavailable`,
  `unlocked_cheat_count`, `light`, `light_letter`, `reset_*`, `fade_glows` were first tied to their own original only.
  The same mutants again with every original that runs them as targets are `cc-B001..B009` and `cc-C001..C074`: caught.
  The 21 `survived` rows above are the old ids of those and of the equivalents below (superseded by the copies).
- **Draws that rarely reached a branch** (found by the first full round): the pod camera of the menu's `update` (state 3 with the pod
  bits zero) and the chamber's lock-in in state 1 (`wait_for_player`, a dozen conditions at once). Fixed in the specs:
  the menu's `update` has a variant with the opening state (`ActorOpening`), the chamber's `update` two variants (`ActorWaiting`: C
  has spoken, D has not), and the progress of the codes is drawn from 2 to 3 so that codes finish often. All caught afterwards.
- **Unit tests only** (the oracle cannot see them, and why): `CodeChamber::new` (the oracle's world takes the block from the
  case; `a_fresh_block_is_all_zero`), the hook pointers (`fn_addr_eq`, `the_descriptor_names_its_id_and_hooks` in both
  files), the first-cheat dialog of `finish_code` (it needs exactly one of twelve `random_bool` answers of the same
  stub to be yes, which a stub that answers every call alike cannot draw; `a_code_advances_on_its_letters_and_finishes` records
  text, options and voice), and the exact aim distance
  (`the_player_exactly_at_the_aim_distance_is_locked_in`: the oracle's float draws never hit 100.0 exactly).
- **Equivalent mutants** (each with a reason true for its site; the originals are in `mutants.toml` as `cc-B015..B029`
  with `expect = "equivalent"` and the reason):
  - `cc-A188`, `cc-A189` (`enter_letter`, the `reset_reversed` branch): `plain_match` needs a row with `reversed ==
    chamber.reversed == false`, and the loop changes `chamber.reversed` only in `finish_code`, which returns at once, so
    `was_reversed` is false whenever `plain_match` holds. The condition is never true in the original either (dead code kept).
  - `cc-A190` (`&&` to `||` before `reset_plain`): the two matches cannot both hold, so only "neither matched" differs, and
    there `reset_codes` follows at once, zeroes every progress and fades the glows; `fade_glows` leaves its own result alone.
  - `cc-A158` (`code_chamber_hit`, the second `reset_codes`): `enter_letter` called `reset_codes` just before `finish_code`, and
    `finish_code` touches neither progress, glows nor `reversed` on the path that answers true.
  - `cc-A210..A213`, `cc-A279..A282`: only the number in the text of an `expect` message changes.
  - `cc-A283`, `cc-A285`, `cc-A287` (`tint_letter`, the start colour): `lerp_rgb8` writes all three channels of its first argument
    before anything reads them.
- **Build errors** (51): arm-emptied mutants of enum matches and negative literals of unsigned types, and hook swaps between
  different function types; none is rerun. `cc-B003`, `cc-B006`, `cc-B009`, `cc-C037` and others are the same kinds.

- **The talk decision of the menu** (`wait_for_talk`): the two calls that decide whether the player talked
  (`talk_button_facing`, `can_talk_facing`) cannot be removed (their bool is used: `cm-A138`, `cm-A139` are build errors) and
  nothing else mutated `if world.progress_flag(TALKED_BEFORE)`. Appended after the review: the flag negated and each call
  replaced by `true` and by `false` (`cm-D001..D005`, ticket `w5-0007`). The oracle compares which stub is called, so all five
  are caught by it (see the ticket's result).

The final rounds on the final tree are `w5-0006` (the equivalents and the hook swaps again) and `w5-0007` (the five talk mutants).

