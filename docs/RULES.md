# Rules

Status: **draft**. All of these rules are open to change while the port is being
planned. Each rule has an ID so it can be cited in reviews, commit messages and
discussions, and so a changed rule can be traced. To change a rule, edit it here
and add a line to the [changelog](#changelog) at the bottom.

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
  differential fuzzing against the original C (R-7).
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
- **R-1.3** Assets are read from the user's ROM at run time, or extracted from
  it into a cache on the user's machine. A cache like that is never committed
  or distributed.
- **R-1.4** The first supported version is Banjo-Tooie NTSC-U
  (SHA-1 `af1a89e12b638b8d82cc4c085c8e01d4cba03fb3`). Other versions are added
  through `bt_rom::verify` and version tables, never with `#[cfg]` scattered
  through the game code.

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
  [`docs/DEVIATIONS.md`](DEVIATIONS.md), once that file exists. Bug fixes count
  as deviations, so they are switchable or at least recorded.

- **R-2.4** Only verified functions count as the reference. A function that is
  still assembly, a `NONMATCHING` variant, or a repaired partial match is ported
  from the assembly (and from the matching C, once it exists). The mapping marks
  such functions (`asm_only`, `open_questions`).

## 3. Architecture

- **R-3.1** All crates carry the prefix `bt_` (directory `crates/bt-<name>`).
  No crate is called `core`, because that name collides with Rust's built-in
  `core` crate.
- **R-3.2** Crates depend on each other in one direction only, from the bottom
  of the list to the top:

  ```
  bt_core
    └─ bt_rom
         └─ bt_assets
              ├─ bt_render
              ├─ bt_audio
              └─ bt_input
                   └─ bt_game
  bt_platform  (implements the traits defined above; only the executable links it)
  ```

  Cycles are not allowed. A crate never names a crate above it.
- **R-3.3** `bt_game` never calls `bt_platform` directly. Hardware access (video,
  audio output, controllers, save storage, time) goes through traits defined in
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
  safe interface.
- **R-4.2** `unsafe` is allowed only in `bt_platform` and, where it is needed for
  speed, in `bt_rom` and `bt_assets` parsing. Every `unsafe` block has a
  `// SAFETY:` comment. `bt_core`, `bt_game` and `bt_render` use
  `#![forbid(unsafe_code)]`.
- **R-4.3** Function-pointer tables from the original become enums with `match`,
  or traits. Choose an enum when the set of variants is closed, and a trait when
  modding should be able to add variants.
- **R-4.4** Fixed-size pools, free lists and Rare's growable arrays become `Vec`,
  slot maps or arenas. Fixed upper limits that change behaviour (for example
  "at most N particles") are kept as named constants, with a comment saying
  where the limit comes from.
- **R-4.5** Arithmetic: where the C code relies on integer wrap-around (`s16`
  angles, `u8` counters), the Rust code uses `wrapping_*` or the matching
  integer type explicitly. Gameplay maths stays in `f32`, as on the N64, so the
  numbers come out the same.
- **R-4.6** Game logic runs at a fixed timestep matching the original's frame
  timing. Higher frame rates are a rendering concern (interpolation) and never
  change the logic.
- **R-4.7** Random number generators are ported exactly, including their seed
  handling, so behaviour stays deterministic and reproducible.
- **R-4.8** Data formats from the ROM are parsed into typed Rust structures at
  load time. Game code never reads raw byte offsets.
- **R-4.9** Formatting with `rustfmt`, linting with `clippy` (warnings are
  errors in CI). English identifiers and comments.

## 5. Naming

- **R-5.1** No `func_XXXXXXXX`, `D_XXXXXXXX` or `unkXX` names in Rust code. Name
  a function by its behaviour before you port it. If the meaning is still
  unclear, the function is not ready to port.
- **R-5.2** The original symbol name stays searchable via
  `#[doc(alias = "func_8008B610")]` on the Rust item. That keeps `cargo doc`
  search and grep working in both directions.
- **R-5.3** Names follow Rust conventions (`snake_case` functions and modules,
  `CamelCase` types). Abbreviations from the original (`ml`, `ba`, `bs`, `ch`)
  are written out: `math`, `player`, `player_state`, `actor`.

## 6. Provenance and documentation

- **R-6.1** `mapping/core.toml` and `mapping/overlays.toml` are the single
  source for which original TU and which functions end up in which Rust module.
  `docs/TU_MAP.md`, `docs/TU_MAP_OVERLAYS.md` and `docs/tu_map/*` are generated
  from them (`python3 tools/gen_tu_map.py`) and are never edited by hand.
- **R-6.2** Each Rust module starts with a doc comment that says what it does
  and which original TUs or functions it ports.
- **R-6.3** A port that changes the target module of a TU updates
  the mapping (`mapping/*.toml`) in the same commit, and sets `status` on the entry
  (`planned` → `in_progress` → `ported` → `verified`).
- **R-6.4** Architecture decisions that are hard to undo (crate split,
  rendering approach, actor model) are recorded as short entries in
  [`docs/ARCHITECTURE.md`](ARCHITECTURE.md#decision-log).

## 7. Verification

- **R-7.1** A module is `verified` only when tests show that it behaves like the
  original C. "It compiles and looks right" is `ported`, not `verified`.
- **R-7.2** Pure functions (maths, parsing, decompression, checksums) are
  checked by differential fuzzing: the original C function is built for the
  host and run on the same inputs as the Rust version, and the outputs are
  compared. The inputs come from a fuzzer (coverage-guided, for example
  `cargo fuzz`) and from property tests. Inputs the fuzzer finds interesting
  are kept as a regression corpus.
- **R-7.2a** Floating-point results are compared exactly by default. A tolerance
  is allowed only where the original's result depends on the N64's FPU
  behaviour, and the reason is written next to the test.
- **R-7.3** Stateful game logic is checked against recorded traces from the
  original (emulator recordings of inputs and state per frame), once that
  tooling exists. Until then, the reason a module counts as correct is written
  in its tests.
- **R-7.4** Every pull request builds, passes `cargo test`, `cargo clippy` and
  `cargo fmt --check`.

## 8. Way of working

- **R-8.1** Port bottom-up along the dependency order of R-3.2: a module is
  ported only after the modules it depends on.
- **R-8.2** AI-assisted work is held to the same standard as hand-written work:
  the same tests and the same review. The commit history says which tools were
  used, as in the decomp project.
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
