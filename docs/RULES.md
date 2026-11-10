# Rules

Status: **draft**. All of these rules are open to change while the port is being
planned. Each rule has an ID so it can be cited in reviews, commit messages and
discussions, and so a changed rule can be traced. To change a rule, edit it here
and add a line to the [changelog](#changelog) at the bottom.

A rule marked *(proposed)* has been suggested but not yet confirmed by the
author. It applies as a working assumption until it is confirmed or dropped.

These rules are for the Rust port. The decompilation (the byte-matching C
project) keeps its own rules.

---

## 0. Principle: equivalent, not identical

- **R-0.1** The Rust code follows the original, fully decompiled C code. It
  says what that code does, in a natural and readable form.
- **R-0.2** The Rust code is **equivalent** to the original, not **identical**
  to it. It does not try to match byte for byte, and it does not reproduce the
  original instruction by instruction. Its structure, data types and control
  flow may differ wherever that makes the code clearer or easier to maintain.
- **R-0.3** Equivalence is judged by observable behaviour: for the same inputs
  and the same starting state, the Rust code produces the same outputs and the
  same state changes as the original. This is shown by tests, mainly by
  differential fuzzing against the original code as built by the decompilation
  project (R-7).
- **R-0.4** Byte accuracy is the job of the decompilation project. This port
  does not claim to match the original binary, and nothing in it is written to
  make that possible.
- **R-0.5** When readability and the original's form conflict, readability
  wins, as long as the behaviour stays equivalent. When readability and
  equivalence conflict, equivalence wins, unless the difference is an
  intended deviation (R-2.3).

## 1. Legal boundary: the ROM

- **R-1.1** The repository never contains data taken from the ROM. That
  includes assets (models, textures, audio, text), RSP microcode, compressed or
  decompressed segments, and tables copied out of the ROM. Offsets, sizes and
  hashes that describe the ROM are allowed.
- **R-1.2** The program needs a ROM supplied by the user. It checks the ROM's
  SHA-1 before it reads anything else from it, and it refuses to run on an
  unknown ROM.
- **R-1.3** Assets are read from the user's ROM at run time and decoded in
  memory only. The program writes no ROM content to disk in any form: no
  cache, no export, neither in the original format nor in standard formats.
  Mods are patches or own content applied at run time on top of the ROM data.
- **R-1.4** The supported version is Banjo-Tooie NTSC-U
  (SHA-1 `af1a89e12b638b8d82cc4c085c8e01d4cba03fb3`), the version the
  decompilation builds. No other ROM version is supported
  ([D-21](ARCHITECTURE.md#decision-log)); language versions may come later by
  other means, not as ROM versions. `bt_rom::verify` rejects any other ROM,
  and nothing version-specific is spread through the game code with
  `#[cfg]`.
- **R-1.5** The project ships no tool that converts ROM content into standard
  formats (images, models, audio files, text dumps). Debug viewers may display
  assets at run time, but never write them to disk.
- **R-1.6** Tests that need ROM content read it from the developer's own ROM
  at test time (path from an environment variable). Without a ROM these tests
  are skipped, never faked with committed data.
- **R-1.7** The MIPS runner (R-7.2) loads only the developer's local build of
  the matching project. Its inputs are never committed.
- **R-1.8** Values that depend on the ROM (checksums, anti-tamper results,
  version-specific constants) are computed from the ROM with the original
  algorithms, not hard-coded. Tests assert the expected values for the
  supported ROM (R-1.4). A value that is not yet understood may be a temporary
  constant marked `TODO(Q-10)` and listed in [`docs/DEVIATIONS.md`](DEVIATIONS.md).
- **R-1.9** The repository contains no assembly and no decompiled C from the
  decompilation, neither as files nor pasted into code, tests or documents.
  Short quotes in documents are allowed where they are needed to explain
  something; describing is preferred to copying. Work that needs this material
  reads it from a checkout outside the repository.
- **R-1.10** The C source decides what counts as ROM content. What it writes as
  a literal (numbers and constants in code, `switch` cases, float literals) is
  code and is ported as code, even where the compiler stores it in a data
  section. What it declares as initialised data (global variables, arrays and
  tables with initial values) is ROM content: it is read from the ROM at run
  time, however small it is (R-1.1, R-4.8). For hand-written assembly, which
  has no C source, the access decides: a value the code loads from a fixed
  address as a single operand is the counterpart of a C literal and is code;
  memory it indexes at run time (a table) is ROM content. A value at a fixed
  address that the code also writes is state, not a constant.
- **R-1.10a** Narrow exception to R-1.10, case by case. Initialised data may be
  written as code only if all of these hold:
  - its value follows completely from a public standard, such as an IEEE 754
    bit pattern or the mask of a field of a standard format, so it can be
    known without the ROM;
  - it carries no game content;
  - the author has approved this case.

  Tables, arrays, strings, coordinates, ids and tuning values never qualify,
  however small. In the code the value is derived from the standard (for
  example `1.0f32.to_bits()`), never copied from the decomp as a number, and
  the item carries `#[doc(alias)]` with the original symbol. Every case is
  listed in [`docs/ROM_CONTENT_EXCEPTIONS.md`](ROM_CONTENT_EXCEPTIONS.md) with
  its reason and the date of approval. Until it is approved, the data is ROM
  content.
- **R-1.10b** The one exception for tables: the constant tables of a published
  general data format. A table may be written as code if all of these hold:
  - a public specification of a data format in general use outside the game
    (not a format of Nintendo or Rare) defines every value of it, for
    example the DEFLATE constants of RFC 1951 (the order of the code-length
    codes, the base values and extra bits of the length and distance codes);
  - the game cannot have chosen any of its values: a different value would
    break the format, so the table carries no game content;
  - in the code each value is derived from the rule the specification
    gives (a formula), or, where the specification states the values as a
    list, written from the specification's text with a reference to its
    section; never copied from the decomp;
  - the item carries `#[doc(alias)]` with every original symbol of the
    table, and the case is listed in
    [`docs/ROM_CONTENT_EXCEPTIONS.md`](ROM_CONTENT_EXCEPTIONS.md) with the
    author's approval, like R-1.10a.

  Why: such a table is knowledge of the format, not of the game. Every
  implementation of the format contains it, and its values cannot differ
  between ROMs. Reading it from the ROM would make a decoder depend on the
  ROM for values that are fixed by the standard; for the DEFLATE tables only
  the uncompressed boot segment could even provide them. Values that only an
  implementation chooses (zlib's marker 99 for invalid codes, table sizes)
  are not covered: the port decides those itself.

## 2. Source of truth

- **R-2.1** The reference is the byte-matching C decompilation,
  [`Allomgie/banjo-tooie`](https://github.com/Allomgie/banjo-tooie). The
  original game's behaviour is whatever that C code does. Once the planned
  clean fork of the decompilation (readable, equivalent C that no longer aims
  for byte accuracy) exists, it may serve as the reading reference. The
  byte-matching version stays the reference for behaviour.
- **R-2.2** Each mapping and porting decision records the decomp commit it is
  based on. The current mapping is pinned in [`mapping/core.toml`](../mapping/core.toml).
- **R-2.3** Behaviour that differs from the original is allowed only when it is
  intended and written down: in the module's doc comment and in
  [`docs/DEVIATIONS.md`](DEVIATIONS.md). Bug fixes and glitch removals count as
  deviations; they are opt-in options, off by default.
- **R-2.4** Only verified functions count as the reference. A function that is
  still assembly, a `NONMATCHING` variant, or a repaired partial match is ported
  from the assembly (and from the matching C, once it exists). The mapping marks
  such functions (`asm_only`, `open_questions`).
- **R-2.5** Known speedrun glitches are kept as trace tests. A change that stops
  a glitch trace from reproducing is a regression, even if every other test
  passes.

## 3. Architecture

- **R-3.1** All crates carry the prefix `bt_` (directory `crates/bt-<name>`).
  No crate is called `core`, because that name collides with Rust's built-in
  `core` crate.
- **R-3.2** Crates depend on each other in one direction only. Arrows point
  from a crate to the crates it may use:

  ```
  bt_core
  bt_rom          → bt_core
  bt_assets       → bt_rom, bt_core
  bt_render       → bt_assets, bt_core
  bt_audio        → bt_assets, bt_core
  bt_input        → bt_core
  bt_game_core    → bt_render, bt_audio, bt_input, bt_assets, bt_rom, bt_core
  bt_game_content → bt_game_core (and the crates below it)
  bt_game         → bt_game_content, bt_game_core (and the crates below them)
  bt_platform     implements the traits defined by bt_rom, bt_render, bt_audio
                  and bt_input; only the executable links it
  ```

  Cycles are not allowed. A crate never names a crate above it. Inside
  `bt_game_core`, the module boundaries of `docs/ARCHITECTURE.md` §3 are checked
  by a script, because the compiler does not enforce them there.

  `bt_render` and `bt_audio` reach the ROM through `bt_assets`, which
  re-exports the reading interface `bt_rom::read::RomSource` as
  `bt_assets::RomSource`. They take a ROM source and pass it on to the
  functions of `bt_assets`; they never read the ROM themselves. The asset
  table, decompression and the DMA reads stay behind `bt_rom`
  ([D-26](ARCHITECTURE.md#decision-log)).
- **R-3.3** The game crates (`bt_game_core`, `bt_game_content`, `bt_game`) never
  call `bt_platform` directly. Hardware access (video, audio output,
  controllers, save storage, time, the ROM file) goes through traits defined in
  the lower crates. This keeps the game logic testable without a window, a GPU
  or a sound card.
- **R-3.4** The original segments (`boot`, `core1`, `core2`, overlays) mean
  nothing in the Rust tree. Code goes where its *function* belongs. The segments
  survive only as provenance (R-6.2).
- **R-3.5** Original TU boundaries are not binding. TUs may be merged when they
  form one logical unit, and split when they mix concerns. Each merge or split
  is recorded in the mapping (`mapping/*.toml`) in the same commit.
- **R-3.6** Overlays are not loaded dynamically. The overlay mechanism (loading,
  relocation, the syscall trampoline table, defragmentation) is not ported.
  What the overlay entrypoints *did* becomes ordinary Rust items: a trait
  implementation, an enum variant, or a registry entry.

## 4. Rust code

- **R-4.1** No `static mut`. Global state from the original becomes fields of
  explicit structs, for example `GameState` or `World`, passed by reference.
  Where a true global is unavoidable it is a single, documented item behind a
  safe interface. An immutable table from the ROM that code everywhere reads
  (the sine table, for example) is such an item: it is set once at start-up
  from the ROM, and reading it before is an error (D-18).
- **R-4.2** `unsafe` is allowed only in `bt_platform` and, where it is needed for
  speed, in `bt_rom` and `bt_assets` parsing. Every `unsafe` block has a
  `// SAFETY:` comment. `bt_core`, `bt_render` and the game crates use
  `#![forbid(unsafe_code)]`.
- **R-4.3** Function-pointer tables from the original become enums with `match`,
  or traits. Choose an enum when the set of variants is closed, and a trait when
  modding should be able to add variants.
- **R-4.4** Fixed-size pools, free lists and Rare's growable arrays become `Vec`,
  slot maps or arenas, as long as their order and capacity follow R-4.10 and
  R-4.11.
- **R-4.5** Integer arithmetic: where the original relies on wrap-around (`s16`
  angles, `u8` counters), Rust uses `wrapping_*` or the matching integer type
  explicitly. Tests run with `overflow-checks = true`, so every unintended
  overflow fails. Division by zero, `MIN / -1` and oversized shift amounts are
  reproduced where the original can reach them.
- **R-4.5a** Floating-point order is behaviour. In maths, collision, physics and
  any code whose float results feed game state, the order and grouping of
  floating-point operations follows the original exactly. No algebraic
  rewriting, no `mul_add`, no hidden widening to `f64`. Readability comes from
  names, types and comments, not from rearranged formulas.
- **R-4.5b** Float-to-int conversions reproduce the original's truncation and
  out-of-range behaviour where out-of-range inputs are possible.
- **R-4.6** Game logic runs at a fixed timestep matching the original's frame
  timing. Higher frame rates are a rendering concern (interpolation) and never
  change the logic.
- **R-4.7** Random number generators are ported exactly, including their seed
  handling, so behaviour stays deterministic and reproducible.
- **R-4.8** Data formats from the ROM are parsed into typed Rust structures at
  load time. Game code never reads raw byte offsets.
- **R-4.9** Formatting with `rustfmt`, linting with `clippy` (warnings are
  errors in CI). English identifiers and comments.
- **R-4.10** Iteration order is behaviour. Collections that replace original
  arrays keep the original order (slot order, insertion order) wherever the
  original iterates them. No `HashMap`/`HashSet` iteration in game logic.
- **R-4.11** Fixed capacities of the original (pools, queues, slot tables) are
  kept as named constants, together with what happens when they are full
  (drop, overwrite, fail). Raising a capacity is a deviation.

## 5. Naming

- **R-5.1** No `func_XXXXXXXX`, `D_XXXXXXXX` or `unkXX` names in ported Rust
  code. Name a function by its behaviour before you port it. If its meaning is
  still unclear, it is not ready to be `ported`. While a module is
  `in_progress`, a callee or field whose meaning is not known yet may carry a
  placeholder name of the form `unknown_<address or offset>` with a `TODO`; no
  placeholder remains once the module is `ported`.
- **R-5.2** The original symbol name stays searchable via
  `#[doc(alias = "func_8008B610")]` on the Rust item. That keeps `cargo doc`
  search and grep working in both directions.
- **R-5.3** Names follow Rust conventions (`snake_case` functions and modules,
  `CamelCase` types). Abbreviations from the original (`ml`, `ba`, `bs`, `ch`)
  are written out: `math`, `player`, `player_state`, `actor`.
- **R-5.4** Every Rust type that models original data has an entry in
  `mapping/types.toml`. TU-local partial views of a structure are recorded as
  aliases of the canonical type and never become types of their own.

## 6. Provenance and documentation

- **R-6.1** `mapping/core.toml` and `mapping/overlays.toml` are the single
  source for which original TU and which functions end up in which Rust module.
  `docs/TU_MAP.md`, `docs/TU_MAP_OVERLAYS.md` and `docs/tu_map/*` are generated
  from them (`python3 tools/gen_tu_map.py`) and are never edited by hand.
- **R-6.2** Each Rust module starts with a doc comment that says what it does
  and which original TUs or functions it ports.
- **R-6.3** A port that changes the target module of a TU updates the mapping
  (`mapping/*.toml`) in the same commit, and sets `status` on the entry:
  `planned` → `in_progress` → `ported` → `verified`, and optionally `legacy`.
- **R-6.4** `legacy` means: refactored and verified, but replaced in the port
  (for example by a new renderer). Legacy code stays in the repository, keeps
  building and keeps its tests. The entry names the replacing module
  (`replaced_by`) and states whether the replacement is tested against it.
- **R-6.5** Every TU has a `verification` kind (`pure`, `snapshot`, `trace`,
  `command_list`, `manual`, `none`; see
  [`docs/VERIFICATION.md`](VERIFICATION.md#5-verification-kinds-per-tu)). An
  automatically suggested kind (`verification_source = "auto"`) must be
  confirmed before the TU's status becomes `in_progress`. The porter confirms
  or changes it and gives the reason in the findings report; the author
  accepts it in the review of the port.
- **R-6.6** Architecture decisions that are hard to undo (crate split,
  rendering approach, actor model) are recorded as short entries in
  [`docs/ARCHITECTURE.md`](ARCHITECTURE.md#decision-log).

## 7. Verification

How verification works in detail is described in
[`docs/VERIFICATION.md`](VERIFICATION.md).

- **R-7.1** A module is `verified` only when tests show that it behaves like the
  original. "It compiles and looks right" is `ported`, not `verified`.
- **R-7.2** The oracle is the original code as built by the matching project:
  the IDO-compiled functions, executed in a MIPS runner (see
  docs/VERIFICATION.md). A host-native build of C code is never the oracle; it
  may serve as a quick pre-screen.
- **R-7.3** The decompiled C is the blueprint for every harness: input ranges,
  edge cases and the state a function reads and writes are taken from it.
- **R-7.4** Each function under test has a fixed callee boundary: callees
  either run for real on both sides or are replaced by the same stubs on both
  sides. By default they run for real. A stub replaces a call only where the
  original cannot run it in the MIPS runner (hardware, OS) or where it crosses
  an interface of the architecture (the platform, render and audio output,
  callbacks). The specification names every stub and its return values, and
  the log of the stub calls (callee, arguments, order) is compared like a
  result.
- **R-7.5** Harness specifications are independent of the fuzz engine
  (docs/VERIFICATION.md, "Harness specifications"). The engine (crossfuzz,
  cargo-fuzz, AFL++, or an own tool) is replaceable.
- **R-7.6** Floating-point results are compared bit-exactly by default. A
  tolerance needs a written reason next to the test.
- **R-7.7** Interesting inputs found by the fuzzer are kept as a regression
  corpus.
- **R-7.8** Every pull request builds and passes `cargo test`, `cargo clippy`
  and `cargo fmt --check`.

## 8. Way of working

- **R-8.1** Port bottom-up along the dependency order of R-3.2: a module is
  ported only after the modules it depends on.
- **R-8.2** AI-assisted work is held to the same standard as hand-written work:
  the same tests and the same review. Every commit has one author, the person
  responsible for it. That the project is built with AI tools is stated once in
  the repository ([README](../README.md)), not in every commit.
- **R-8.3** Small commits: one port unit (one target module, or one part of it)
  per commit, together with the matching mapping change.
- **R-8.4** Modding support comes later, but extension points are designed in
  from the start: the trait-or-enum choice in R-4.3, and data-driven tables
  rather than hard-coded ones where the original already used tables.

---

## Changelog

| Date | Change |
|---|---|
| 2026-10-20 | First draft. |
| 2026-10-20 | Added section 0 (equivalent, not identical); verification by differential fuzzing (R-7.2, R-7.2a). |
| 2026-10-20 | Added R-2.4 (only verified functions are the reference); R-6.1 covers the overlay mapping. |
| 2026-10-21 | Added the *(proposed)* marker for rules the author has not confirmed yet. |
| 2026-10-21 | R-1.3 rewritten (C-5, variant A): assets are read and decoded at run time in memory only; no cache, no export. Added R-1.5 (no conversion tools), R-1.6 (ROM tests read the developer's ROM), R-1.7 (MIPS runner inputs are never committed) and R-1.8 (ROM-dependent values are computed, Q-10). All accepted. |
| 2026-10-21 | Section 7 rewritten for D-12 (oracle = IDO-built original functions in a MIPS runner; the C is the blueprint). Where the old rules went: old R-7.1 → R-7.1 ("the original" instead of "the original C"); old R-7.2 → R-7.2 (oracle) and R-7.7 (regression corpus); old R-7.2a → R-7.6; old R-7.3 (stateful logic against traces) → verification kinds in R-6.5 and docs/VERIFICATION.md ("trace", "Traces"); old R-7.4 → R-7.8. New: R-7.3 (C as blueprint). Proposed: R-7.4 (callee boundary), R-7.5 (engine-independent harness specifications). R-0.3 now names the original code as built by the decompilation project instead of "the original C". |
| 2026-10-21 | R-6.3 extended with the status `legacy`; new R-6.4 defines `legacy` (C-3, accepted). Old R-6.4 (decision log) renumbered to R-6.6. New R-6.5 (`verification` kind per TU, C-2, proposed). |
| 2026-10-21 | Proposed (C-4): old R-4.5 split into R-4.5 (integer semantics, `overflow-checks` in tests, division and shifts), R-4.5a (floating-point order is behaviour; replaces "gameplay maths stays in `f32`") and R-4.5b (float-to-int conversions). |
| 2026-10-21 | Proposed (C-10): R-4.10 (iteration order is behaviour) and R-4.11 (fixed capacities and what happens when full). R-4.4 shortened accordingly; its part on fixed limits moved to R-4.11. |
| 2026-10-21 | Proposed (C-8): R-2.3 adds that bug fixes and glitch removals are opt-in deviations, off by default; new R-2.5 (glitch traces). R-2.3 now links docs/DEVIATIONS.md, which exists. |
| 2026-10-21 | Proposed (C-12): R-5.4 (every type that models original data has a catalogue entry in `mapping/types.toml`). |
| 2026-10-21 | R-3.2 rewritten for D-14 (three game crates); fixed the dependency of `bt_input`, which needs only `bt_core`. R-3.3 and R-4.2 name the three game crates instead of `bt_game`; R-3.3 lists the ROM file among the hardware accessed through traits. |
| 2026-10-21 | Proposed: R-1.9 (no assembly and no decompiled C in the repository; short quotes in documents only where needed). Until now this was only a working agreement and was wrongly cited as R-1.1, which covers ROM data. |
| 2026-10-22 | Accepted by the author (no longer marked *proposed*): R-1.9, the addition to R-2.3, R-2.5, R-4.5, R-4.5a, R-4.5b, R-4.10, R-4.11, R-5.4, R-6.5 and R-7.5. R-7.4 stays proposed. |
| 2026-10-22 | R-5.1: placeholder names (`unknown_<address or offset>` with a `TODO`) are allowed while a module is `in_progress`, never in `ported` code (porting guide O-1). New R-1.10: the C source decides what is code and what is ROM content (porting guide O-2). Both accepted. |
| 2026-11-04 | New R-1.10a: narrow, case-by-case exception for initialised data whose value follows from a public standard (IEEE 754 and the like); each case needs the author's approval and is listed in `docs/ROM_CONTENT_EXCEPTIONS.md`. R-6.5: the porter confirms or changes an automatic verification kind, with the reason in the findings report; the author accepts it in the review. Both decided by the author after the RNG port. |
| 2026-11-04 | R-8.2: every commit has one author, the person responsible for it; that the project is built with AI tools is stated once in the README instead of in every commit. Decided by the author. |
| 2026-11-04 | R-7.4 accepted and made precise: callees run for real by default; stubs only for hardware and OS, and where a call crosses an interface of the architecture; the specification names the stubs, and their call log is compared. |
| 2026-11-05 | R-1.10 extended to hand-written assembly: a value loaded from a fixed address as a single operand is code, memory indexed at run time is ROM content, a value the code also writes is state. Decided by the author in wave 1a (the angle helpers of core1/1E2B200). |
| 2026-11-06 | R-1.4: NTSC-U is the only supported ROM version, the one the decomp builds; language versions may come later by other means (D-21). R-1.8: the expected values are those of that ROM. Accepted. |
| 2026-11-09 | New R-1.10b: the constant tables of a published general data format (first case: the DEFLATE tables of RFC 1951 in `bt_rom::compression`) may be written as code, derived from the specification, with aliases and a register entry. Reason: they are knowledge of the format, cannot differ between ROMs, and reading them from the ROM would tie a standard decoder to the boot segment. Decided by the author at the start of wave 2. |
| 2026-11-10 | R-3.2: `bt_render` and `bt_audio` reach the ROM through the re-export `bt_assets::RomSource`, which they only pass on to `bt_assets`; they get no arrow to `bt_rom`. Replaces the trait `WaveSource` of `bt_audio::engine`. Decided by the author (D-26). |
