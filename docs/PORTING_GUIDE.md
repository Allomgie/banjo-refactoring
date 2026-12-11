# Porting guide

Status: **draft**. Work instructions for porting one Rust module, by a person
or by an AI agent. This guide does not make rules: the rules are in
[`RULES.md`](RULES.md), and this guide applies them, citing their IDs. Where
the two disagree, `RULES.md` wins and this guide is fixed. Some of the cited
rules are still marked *(proposed)* in `RULES.md`; they apply as working
assumptions and may still change.

The guide also does not decide *where* code goes or *what shape* it takes.
That is [`ARCHITECTURE.md`](ARCHITECTURE.md): the module tree (§3) and the
patterns found in the code (§4). This guide says how to translate within that
frame.

Besides Claude, open-weight models run locally (or on a rented GPU) may write
the first port of each function. That variant is optional and set aside for
now, to be tested again with a newer model (O-9). Its instructions are in
[`PORTING_GUIDE_LOCAL_MODELS.md`](PORTING_GUIDE_LOCAL_MODELS.md); everything
in this guide applies to it as well.

**Scope of this draft.** The guide is complete enough for modules without
actor-framework dependencies (for example `bt_core::math`, the RNG,
decompression, checksums). What depends on decisions not yet made is marked
**GAP** and listed in [section 12](#12-open-points). Do not port
framework-dependent code until those gaps are closed.

## Contents

1. [The unit of work: one Rust module](#1-the-unit-of-work-one-rust-module)
2. [Before you start](#2-before-you-start)
3. [The shape: patterns from the architecture](#3-the-shape-patterns-from-the-architecture)
4. [Inputs](#4-inputs)
5. [Outputs](#5-outputs)
6. [Translating](#6-translating)
7. [Names and types](#7-names-and-types)
8. [Data from the ROM](#8-data-from-the-rom)
9. [The findings report](#9-the-findings-report)
10. [When to stop and ask](#10-when-to-stop-and-ask)
11. [Boundaries](#11-boundaries)
12. [Open points](#12-open-points)

---

## 1. The unit of work: one Rust module

A port unit is **one module of the architecture**, or one coherent part of it
([R-8.3](RULES.md#8-way-of-working)). It is not a TU of the decompilation. The
segments and TU boundaries of the original do not shape the Rust tree
([R-3.4, R-3.5](RULES.md#3-architecture)).

- **Collect the module's functions.** Every `[[tu.target]]` in the mapping whose
  `module` is the module belongs to it, with its `functions` list (`"all"`
  means every function of that TU). One module often draws on several TUs, and
  one TU often feeds several modules (69 overlay TUs are split). `merge_with`
  names TUs that form one unit. The generated TU maps list the targets per
  module ("By target module").
- **The TU is provenance, nothing more.** It appears in the module's doc comment
  and in `#[doc(alias)]` ([R-6.2](RULES.md#6-provenance-and-documentation),
  [R-5.2](RULES.md#5-naming)), not in the module's structure.
- **Parts of a large module** are coherent sets of functions (one component, one
  state family), not "the functions from TU X".
- **Not every target is a module of its own.** Actor kinds that are only a
  configuration of a generic kind become rows of a typed table
  ([ARCHITECTURE §4.14](ARCHITECTURE.md#414-many-actor-tus-are-data)). Near
  copies become one parameterised module
  ([§4.13](ARCHITECTURE.md#413-player-states-come-in-families)). Several actor
  kinds in one TU become several trait implementations in one module. Check
  this before you create a file.
- **Order.** Modules are ported bottom-up ([R-8.1](RULES.md#8-way-of-working)).
  Within the game, the shared base libraries of a family come before its
  members ([§4.12](ARCHITECTURE.md#412-the-real-base-classes-are-overlay-libraries)).
- **Status** is recorded per TU entry
  ([R-6.3](RULES.md#6-provenance-and-documentation)). A TU whose functions go
  to several modules is `in_progress` until the last of those modules is
  ported, and `ported` only then (see O-8).
- **Functions that cannot be ported yet.** A function whose callee has no
  Rust counterpart yet (porting goes bottom-up, and callees run for real,
  [R-7.4](RULES.md#7-verification)), or that needs an infrastructure step or
  a decision that does not exist yet, is left out. It gets an entry in
  `mapping/deferred.toml` in the same commit: the functions, what they wait
  for, where that is, the wave that ports them at the latest, and why.
  `python3 tools/check_mapping.py deferred` lists the entries that are
  ready; with `--wave <n>` it fails while one of that wave is left, so a
  wave cannot close over a forgotten function. Do not stub a callee to get
  around this: stubs are for hardware, OS and architecture interfaces only.

## 2. Before you start

A module is ready to port when:

- every TU part that feeds it has a *confirmed* `verification` kind. A kind
  with `verification_source = "auto"` is confirmed or changed by you, the
  porter: remove `verification_source`, and give the reason in the findings
  report; the author accepts it in the review
  ([R-6.5](RULES.md#6-provenance-and-documentation)). A TU with global state
  is never `pure`, whatever its module suggests;
- the modules it depends on, and the base libraries of its family, are ported
  ([R-8.1](RULES.md#8-way-of-working));
- the meaning of its functions is clear enough to name them. Unknown callees
  and fields may carry placeholder names while the module is `in_progress`,
  never once it is `ported` ([R-5.1](RULES.md#5-naming));
- every type it touches has an entry in `mapping/types.toml`
  ([R-5.4](RULES.md#5-naming));
- you have read the pattern for its family ([section 3](#3-the-shape-patterns-from-the-architecture));
- **GAP (O-3):** for code that uses actors, the world or callbacks, the
  framework conventions exist.

Set the TU entries that feed the module to `in_progress` when you start
([R-6.3](RULES.md#6-provenance-and-documentation)).

## 3. The shape: patterns from the architecture

`ARCHITECTURE.md` §4 records how the original is built and what shape each
family of modules takes in Rust. Read the section for your module's family
before you start. If the pattern does not fit the code in front of you, stop
and report it ([section 10](#10-when-to-stop-and-ask)); do not invent a
different shape.

| Module family | ARCHITECTURE | What the pattern fixes |
|---|---|---|
| `actors::player::*` (subsystems) | [§4.1](ARCHITECTURE.md#41-the-player-is-a-component-system) | The `get_size / init / free / update / defrag` blocks become typed fields of `Player`; one explicit `update` keeps the original order; subsystems from overlays are `Option` fields |
| `actors::player::states`, `actors::transformations` | [§4.2](ARCHITECTURE.md#42-the-players-state-machine-runs-on-interrupts), [§4.13](ARCHITECTURE.md#413-player-states-come-in-families) | A `PlayerState` trait (enter, update, exit, interrupt) and an `Interrupt` enum; one state struct per family; shared states (drone, rest, bounce) are generic over a hooks trait; near copies are one parameterised module; the index-based `player::api` wrappers become methods |
| `actors::framework`, actor kinds | [§4.3](ARCHITECTURE.md#43-the-actor-framework-is-driven-by-one-descriptor), [§4.12](ARCHITECTURE.md#412-the-real-base-classes-are-overlay-libraries), [§4.14](ARCHITECTURE.md#414-many-actor-tus-are-data) | `ActorInfo` becomes an actor-kind trait or registry; flag words become typed bitflags; components are `Option` or handles; return values replace the global mailboxes. The kit, enemy AI, door and switch kit, exploder, minigame shell, dialog camera and deferred spawns come first; configuration actors are table rows |
| `subsystems::camera` | [§4.4](ARCHITECTURE.md#44-the-camera-is-one-big-system-and-its-modes-live-in-the-overlays), [§4.15](ARCHITECTURE.md#415-camera-modes-and-scripted-cameras) | Typed components instead of the pointer header; `CameraMode` enum plus trait; the "rotate towards a goal" copies become one `AngleRotator` in `bt_core::math` |
| Interpreters and provider tables (particles, sound sources, collision, triggers) | [§4.6](ARCHITECTURE.md#46-several-systems-are-small-interpreters) | One enum per opcode set; traits (such as `CollisionProvider`) for function-pointer tables |
| `bt_audio` | [§4.7](ARCHITECTURE.md#47-audio-is-rares-own-engine-and-has-to-be-ported-not-replaced) | Rare's engine is ported faithfully; synthesis goes to `bt_platform::audio_backend` |
| Rendering with gameplay effects | [§4.8](ARCHITECTURE.md#48-some-rendering-tricks-change-behaviour) | Depth readback, render to texture, game-controlled frame pacing and post-frame hooks stay |
| `bt_render` functions that write display lists (`command_list`) | [§6.9](#69-display-lists) | The cursor becomes `&mut DisplayList`; every GBI macro becomes a typed `Command`; addresses become `Address` values; the bit layout stays in `bt_render::gfx::gbi` |
| Anti-tamper, ROM-hidden data | [§4.9](ARCHITECTURE.md#49-anti-tamper-code-its-values-are-game-data) | Results are computed from the ROM ([R-1.8](RULES.md#1-legal-boundary-the-rom)); hidden tables are read at run time; storage is plain |
| `bt_core::math` | [§4.11](ARCHITECTURE.md#411-port-the-maths-first) | Ported first; pure, the first target for the oracle tests |
| `world::mesh_fx` | [§4.16](ARCHITECTURE.md#416-map-mesh-effects-are-one-registry-q-5) | One registry, updated in one pass in the registry's order; traits for world queries and the player; generic vertex-group iteration stays in `bt_render::model::mesh_groups` |
| `subsystems::progress` (save data) | [§4.17](ARCHITECTURE.md#417-save-data-and-the-eeprom-layout) | Fixed EEPROM layout; the save checksum is bit-exact |
| `session`, minigames | [§4.18](ARCHITECTURE.md#418-game-modes-replay-multiplayer-and-the-cut-bottles-revenge) | A `MinigameMode::{Normal, Replay, Multiplayer}` parameter and a shared ammo and health provider instead of copied branches |
| Global state of any module | [§4.19](ARCHITECTURE.md#419-hidden-global-state) | Raw global blocks become fields of `World`, `Session` or `Progress`; flag ranges become typed counters; set-up and tear-down order is one explicit sequence |
| Code that is not ported | [§5](ARCHITECTURE.md#5-what-is-not-ported) | Overlay loading, defragmentation, memory-pressure handling, decompression copies and similar disappear |
| Which crate | [§3](ARCHITECTURE.md#3-module-tree), D-14, D-15 | The crate follows from the module path; module paths in the mapping stay `bt_game::…` |

## 4. Inputs

| Input | Where | Notes |
|---|---|---|
| Mapping entries | `mapping/core.toml`, `mapping/overlays.toml` | Every TU that feeds the module: `summary`, `evidence`, `rust_notes`, `open_questions`, `asm_review`. Read all of it; it often answers what the code alone does not |
| Architecture | [`ARCHITECTURE.md`](ARCHITECTURE.md) | The pattern of the module's family ([section 3](#3-the-shape-patterns-from-the-architecture)); many fields, flags and codes are explained in §4 |
| Decompiled C | the decomp at the commit pinned in the mapping ([R-2.2](RULES.md#2-source-of-truth)) | Read-only, from a checkout or download **outside** this repository ([R-1.9](RULES.md#1-legal-boundary-the-rom)). It is also the blueprint for the tests ([R-7.3](RULES.md#7-verification)) |
| Assembly | the decomp's `asm` | The decomp is complete, so this is needed only for the hand-written assembly units (`non_c` in the mapping) and to settle doubts about a function ([R-2.4](RULES.md#2-source-of-truth)); likewise only outside this repository ([R-1.9](RULES.md#1-legal-boundary-the-rom)) |
| Type catalogue | `mapping/types.toml` | The canonical types; local struct views of the decomp are aliases of them |
| Neighbour modules | the Rust tree | Callees and callers that are already ported |

`python3 tools/dossier.py <module> <checkout> <out dir>` gathers the first
rows of this table into one file: the mapping entries of every TU part that
feeds the module, its functions with signatures, line ranges and callers, the
globals it uses, and the struct types in its signatures with their catalogue
entries. The dossier quotes the decomp, so the tool writes it only outside
this repository ([R-1.9](RULES.md#1-legal-boundary-the-rom)). It is where a
porter starts reading, not a replacement for the C.

## 5. Outputs

1. **The Rust module.** It starts with a doc comment saying what it does and
   which original TUs and functions it ports
   ([R-6.2](RULES.md#6-provenance-and-documentation)). Every item that ports an
   original function carries `#[doc(alias = "func_…")]`; one item that replaces
   several functions carries all their names
   ([R-5.2](RULES.md#5-naming)).

   An *environment trait*, through which the module asks the rest of the
   game for something (`bt_render::gfx::frame::FrameEnvironment`,
   `bt_input::controller::DemoSession`), stands for functions of other
   modules. Its methods carry **no** `#[doc(alias)]`:
   `tools/check_mapping.py` counts every alias in `crates/` as ported, so an
   alias there would mark the other module's function as done, and could
   close a `deferred.toml` entry that waits for it. The method's doc names
   the original function instead ("The original's `func_8001A0A8`."), and,
   once that function is ported, the Rust item that ports it. Aliases stay
   on every item that ports an original itself, a trait method included
   (`bt_rom::read::RomSource::read` is `rom_dma_read`).
2. **The mapping change** in the same commit: target module if it changed,
   status of the TU entries ([R-6.3](RULES.md#6-provenance-and-documentation),
   [R-8.3](RULES.md#8-way-of-working)). If TUs were merged or split, that is
   recorded in the same commit too ([R-3.5](RULES.md#3-architecture)).
3. **The findings report** ([section 9](#9-the-findings-report)).
4. **The harness specification**, `verification/specs/<crate>/<module path>.toml`
   ([VERIFICATION §4](VERIFICATION.md#4-harness-specifications)): the state
   words, the ROM words by symbol, every ported function with its inputs,
   ranges and special values from the blueprint, and the traps it may end
   in. The first one, `bt_core/math/rng.toml`, shows the format.
   `python3 tools/spec_skeleton.py <module> <checkout> --adapter <file>`
   writes a skeleton of it from the C signatures, with a TODO for everything
   the signatures cannot tell; `python3 tools/spec_skeleton.py --check <spec>`
   passes once none is left.
5. **The adapter** in the runner repository (`mips-runner/port_tests`,
   outside this repository; [D-16](ARCHITECTURE.md#decision-log)), which maps
   the state words to the Rust state and calls the Rust functions; and the
   oracle test that runs the specification. The skeleton tool writes its
   frame, one arm per function. With them the module can become `verified`.
   An oracle test with its own loop over the cases (instead of
   `harness::check`, which does this itself) takes the original through the
   oracle store: `let store = OracleStore::open(&file);` before the loop, and
   `store.run_original(&mut machine, function, &case, &*candidate)` with the
   candidate it runs next, in place of `run_original`. The candidate must not
   keep state between its calls that the test looks at; a test that counts
   what its candidate sees runs under `harness::without_store`.

The code itself:

- **Where it goes.** The module tree exists down to the depth that
  [ARCHITECTURE §3](ARCHITECTURE.md#3-module-tree) fixes, one file per module,
  each saying what it is for. Deeper modules, such as a single enemy or
  interactable, you create yourself at the path the mapping names, once you
  have checked that the target really is a module of its own
  ([section 1](#1-the-unit-of-work-one-rust-module)). A module that gets too
  large is split into submodules of its own. Files follow the 2018 layout
  (`player.rs` next to the directory `player/`), without `mod.rs`.
  `python3 tools/check_mapping.py tree` checks the tree against the mapping;
- every function of the module is ported or has an entry in
  `mapping/deferred.toml`, and `python3 tools/check_mapping.py deferred`
  passes ([section 1](#1-the-unit-of-work-one-rust-module));
- `python3 tools/gen_tu_map.py --check` passes after the status changes,
  and `python3 tools/types_classify.py <checkout> --check` after the
  catalogue entries;
- the findings are carried to where [section 9](#9-the-findings-report)
  sends them: bugs of the game (G) into `DEVIATIONS.md`, decomp artefacts
  (D) into `DECOMP_NOTES.md`, open questions (Q) into the TU's
  `open_questions`;
- `python3 tools/lint_port.py` passes: it flags placeholder names, long literal
  runs that look like copied data, `unsafe`, `f64`, `mul_add`, `HashMap`
  iteration and bare float-to-int casts. A line may opt out of one check with
  `// lint: allow(<check>) <reason>`;
- replace the "nothing is ported here yet" note of the module's doc comment
  with what it does and what it ports ([R-6.2](RULES.md#6-provenance-and-documentation));
- no `unsafe` in `bt_core`, `bt_render` and the game crates
  ([R-4.2](RULES.md#4-rust-code));
- English identifiers and comments, formatted with `rustfmt`, no `clippy`
  warnings ([R-4.9](RULES.md#4-rust-code)); `cargo test`, `cargo clippy` and
  `cargo fmt --check` pass ([R-7.8](RULES.md#7-verification)).

A port is `ported`, never `verified`, until the tests against the oracle pass
([R-7.1](RULES.md#7-verification)). Do not claim equivalence you have only
argued.

## 6. Translating

The goal is the same behaviour in readable form
([R-0.2, R-0.5](RULES.md#0-principle-equivalent-not-identical)). Readability
comes from names, types, structure and comments. It never comes from changing
what the code computes.

### 6.1 Arithmetic

- **Integers:** where the original can overflow, write the wrap explicitly
  (`wrapping_*`) or use the matching type. Stores into narrower fields
  truncate (an `s16` store keeps the low 16 bits; `as i16` does that). Division
  by zero, `MIN / -1` and oversized shifts are reproduced where reachable
  ([R-4.5](RULES.md#4-rust-code)).
- **Floats:** keep the order and grouping of operations
  ([R-4.5a](RULES.md#4-rust-code)). Swapping the two operands of a single
  multiplication or addition gives the same result in IEEE 754 and is allowed
  (which NaN comes out when both operands are NaN is the one difference; note
  it if NaNs can occur). Regrouping three or more terms is not allowed. No
  `mul_add`, no hidden `f64`.
- **Float to int:** Rust's `as` saturates and maps NaN to 0; on the console
  a conversion of a value outside the `i32` range, of infinity, NaN or a
  subnormal stops the game ([VERIFICATION §3](VERIFICATION.md#3-the-mips-runner),
  B-7). Use `bt_core::math::float::truncate_to_i32`, which panics there
  ([R-4.5b](RULES.md#4-rust-code)). A cast to `unsigned` stops at the same
  inputs, because IDO converts it through the same instruction. Below zero
  it does not wrap: IDO's sequence truncates, tests the converted integer
  and loads -1 for a negative result, so -0.5 gives 0 and -1.0 gives
  0xFFFFFFFF. Use `bt_core::math::float::truncate_to_u32`, which does that
  and panics where the console stops; a cast to a narrower unsigned type
  (`(u8) f`) is that conversion followed by `as u8`. Where the input cannot
  get there, say why in a comment. A float stored into a bitfield is
  converted *and* masked.
- **NaN and subnormals** never arise from arithmetic in the running original
  (invalid operations trap, subnormal results are flushed). Do not add code
  for them; where the Rust code could produce one where the original traps,
  note it (category A). Values that decay towards zero over many frames are
  affected by B-10 (flush to zero on the host): report them (category Q).
- **B-10 cases** (author, 2026-11-06; B-10 is decided per module, with
  exceptions where they make sense, 2026-11-08). A function
  whose result differs from the console only where a subnormal result
  arises (the harness finds it with its B-10 special values) is a
  deviation, listed in [DEVIATIONS §5](DEVIATIONS.md#5-subnormal-results-b-10)
  with its reachability. For the reachability "unreachable", "latent" or
  "unknown" the author's standing decision applies: the deviation is
  accepted, with the tendency to emulate the flush once a module shows a
  reachable case (as in pilot P1); an "unknown" also goes into the TU's
  open questions. Only a case judged "reachable" is put to the author on
  its own.
- **Bit tricks** (for example building a float from mantissa bits) are kept and
  explained with named constants.
- **Random numbers:** generators and their seed handling are ported exactly,
  and callers draw from the same stream in the same order
  ([R-4.7](RULES.md#4-rust-code)).

### 6.2 State

- Globals become fields of explicit structs ([R-4.1](RULES.md#4-rust-code),
  [ARCHITECTURE §4.19](ARCHITECTURE.md#419-hidden-global-state)).
  Function-local `static` variables are state too; do not miss them.
- **Initial values are behaviour.** A global that starts at zero in the
  original starts at zero in Rust. Do not turn it into `None` or an
  uninitialised state if the original can read it before it is set.
- One-shot flags ("has run once") stay explicit.

**Bytes that nothing reads** (padding, unused bits, reserved fields). The
domain struct holds what the game reads, so such bytes stay out of it
where the adapter can derive them: `bt_render::occlusion`'s `Probe` has no
field for the two bytes after its mode, because only the creation writes
them (it zeroes the whole probe), and the adapter writes zeros for a probe
the call created. A byte that travels with its element when the original
moves or copies the element (a removal that moves the last element into the
hole, a `copy_within` of a slot vector, a copy from a table) stays in the
struct, documented as such: nothing reads it, it travels with the element.
Without it the adapter would have to replay the moves to know where the
bytes went. Examples: `Particle::padding` and `flags_low`, `Leaf::padding`,
`TransitionDescriptor::padding`.

**Fixed capacities** ([R-4.11](RULES.md#4-rust-code)). A pool, queue, slot
table or buffer of fixed size keeps its size as a named constant, counted in
elements of the Rust type. What happens when it is full is behaviour too,
and the original decides it:

- **The original checks.** It drops the new element, overwrites an old one,
  or fails (returns 0 or NULL, reports an error): reproduce exactly that.
- **The original does not check.** A full buffer is written past its end,
  into whatever lies behind it. The port panics at the first element that
  does not fit. That is a bug of the game (category G, with its
  reachability) and a deviation: a row in
  [DEVIATIONS §1](DEVIATIONS.md#1-bugs-in-the-original) through the
  fragment, with the status "deviation (the port panics when full)".

Never let the Rust container grow past the constant: a `Vec` that grows
silently raises the capacity, which is a deviation of its own (R-4.11,
[DEVIATIONS §4](DEVIATIONS.md#4-other-deviations)) and is put to the
author ([section 10](#10-when-to-stop-and-ask)). The example is
`bt_render::gfx`: `arena.rs` keeps the sizes of the frame's buffers as
constants (`DISPLAY_LIST_CAPACITY`, `MATRIX_CAPACITY`, `VERTEX_CAPACITY`
and the map's), `Arena::push` and `DisplayList::push` panic when the buffer
is full, and DEVIATIONS §1 has the row for `func_8001A4B8` (nothing checks
the size of the frame's buffers). A `DisplayList::new()` has no bound and
serves the tests; the frame's lists are made with
`DisplayList::with_capacity`.

### 6.3 Order

- **Call order and initialisation order** follow the original. They are
  behaviour ([R-0.3](RULES.md#0-principle-equivalent-not-identical)); the
  player's update order and the per-map set-up order are examples
  ([ARCHITECTURE §4.1](ARCHITECTURE.md#41-the-player-is-a-component-system),
  [§4.19](ARCHITECTURE.md#419-hidden-global-state)).
- **Iteration order** follows the original ([R-4.10](RULES.md#4-rust-code)).

### 6.4 Callbacks and the world

**GAP (O-3).** The baseline is
[ARCHITECTURE §4.3](ARCHITECTURE.md#43-the-actor-framework-is-driven-by-one-descriptor).
Provisional convention, to be confirmed by the framework spike: code that calls
into actors or other callbacks passes an id and `&mut World`, never a reference
into a collection. After every call that may change the world (callbacks,
messages, spawns, deletions), look the object up again. Never hold a reference
across such a call.

This changes behaviour only where the original kept a stale pointer across a
reallocation. If you see such a case, report it (category G or Q).

Function-pointer tables of the original (actor callbacks, state handlers,
camera modes) become an enum with `match` when the set is closed, or a trait
when mods should be able to add variants
([R-4.3](RULES.md#4-rust-code), [R-8.4](RULES.md#8-way-of-working)).

### 6.5 Quirks of the original

| Quirk | What to do |
|---|---|
| K&R function without `return` | Find out from the callers or the assembly whether the value is used ([ARCHITECTURE §4.10](ARCHITECTURE.md#410-do-not-port-from-the-matching-c-blindly)). If not, return nothing |
| Call with missing arguments that works because the register still holds the value | Pass the value explicitly; report as category D |
| Header type differs from the definition (for example `u8` vs. `int` return) | Keep the definition's behaviour; document what callers see |
| Call through a function pointer without a null check | Keep it unconditional; a missing target is a bug, not a silent no-op |
| Out-of-bounds or uninitialised reads | Reproduce or report; never fix silently ([R-2.3](RULES.md#2-source-of-truth)) |
| Bounds checks that let one index too many through | Keep the check; report it as category G with its reachability |

### 6.6 What may be dropped

Only mechanisms that nothing in the port can observe: anti-tamper obfuscation
of storage, heap side-hopping, defragmentation, overlay residency
([R-3.6](RULES.md#3-architecture),
[ARCHITECTURE §5](ARCHITECTURE.md#5-what-is-not-ported)). The heap allocator
itself is replaced by Rust ownership
([D-20](ARCHITECTURE.md#decision-log)): a caller of `heap_alloc` holds a
`Box` or a `Vec`, a handle of the movable-handle table becomes a plain
reference or index, and a heap query whose answer the game reads gets a
fixed answer, listed in DEVIATIONS.md. The OS glue around the pads and the
rumble motors is replaced by the platform layer
([D-19](ARCHITECTURE.md#decision-log)). The module doc states
the argument, for example "no other TU reads the raw storage", and the report
lists it as an assumption (category A) until it is checked.

Anti-tamper *results* the game uses are never dropped; they are computed
([R-1.8](RULES.md#1-legal-boundary-the-rom)). The *checks* that run during
play and their penalty effects are dropped, without dead code
([D-21](ARCHITECTURE.md#decision-log)). Each one is a deviation: list it in
the module doc under the equivalence decisions (which check, what the
original does when it fails), and add a row to
[DEVIATIONS §3](DEVIATIONS.md#3-rom-dependent-values-and-anti-tamper-results)
through the fragment.

**Functions without a caller** are not dropped either. They are ported and
verified like the others, and their doc comment ends with "No caller in the
game (decomp `<commit>`)", so a later clean-up can find them. The findings
report lists them. The one exception is a TU that the port replaces as a
whole by the standard library, such as `core2/vector.c` by `Vec<T>`: its
functions go with it, and the module doc gives the equivalence table
instead.

### 6.7 Merging and simplifying

The aim of these rules is natural, readable code (author, 2026-11-08). Merge,
split or simplify where that makes the code read more naturally, not by the
rule alone. Example: the colour copies and the colour comparison of
`core2/1ECBCC0.c` compute what `copy_int` and `equal_int` of
`bt_core::math::vec3` compute, but they stay functions of
`bt_core::math::color` on the colour types, because the values are colours.

- **Duplicates are merged** (author, 2026-11-06). Two or more original
  functions with the same computation, in one TU or in several, become one
  Rust function, in the module where the computation belongs (usually the
  library one). It carries every original name as a doc alias, and its doc
  names the copies. Each original stays in the specification of its own TU
  and is compared against that one function, which is the equivalence
  argument. Examples: the same code per RNG stream; `func_800F059C` of the
  geometry unit, a copy of the reflection `func_800EFDE8`, is
  `bt_core::math::vec3::reflect`.
- **A function is split where its uses behave differently** (author,
  2026-11-06). When some callers use an original function in a way that
  takes it out of its own logic, so that the console gives other results
  for them (two output pointers to one array, an argument that turns a
  hardware effect on), the port has one Rust function per behaviour, each
  named and documented for it. Each is compared against the original under
  that use, as its own entry of the specification with the same `original`.
  Example: `func_800F0734`, a segment against a cylinder, is
  `segment_cylinder_intersection` for two output arrays and
  `segment_cylinder_intersection_shared_output` for the three callers that
  pass one array.
- Thin wrappers (`add(-1)`, `add(0)`, `add(+1)`) become calls with parameters;
  their names survive as doc aliases.
- Never merge where the copies differ, however slightly, unless the difference
  is shown to be unobservable.

### 6.8 Keep it testable

The port is compared against the original function by function
([R-7.3](RULES.md#7-verification), [R-7.4](RULES.md#7-verification)). When you
merge, split or restructure, make sure a common entry point remains: a function
or method whose inputs and outputs correspond to an original function. Where
none remains, say in the report which original function the tests should use
instead, and which callees they should stub
([VERIFICATION.md §3](VERIFICATION.md#3-the-mips-runner)).

### 6.9 Display lists

A function with the verification kind `command_list` writes commands for the
RSP and RDP. The original builds each with a macro of libultra's `gbi.h` at a
cursor (`Gfx **gfx`, in places declared `s32` or `void *`) and moves the
cursor on. The port writes **typed commands** into a list
([D-25](ARCHITECTURE.md#decision-log)). The reference is the foundation unit:
`bt_render::gfx::render_state`, `::frame` and `::fill` on top of
`bt_render::gfx::display_list`, with the specifications under
`verification/specs/bt_render/gfx/` and the adapter
`port_tests/src/render_gfx.rs`.

**The parts.**

| Module | What it holds |
|---|---|
| `bt_render::gfx::display_list` | `DisplayList` (the list, `push`) and `Command` (one variant per command) |
| `bt_render::gfx::address` | `Address`: what a command points to (`Static`, `Segmented`, `Image`, `Frame`) |
| `bt_render::gfx::modes`, `::combine` | the enums and value types of the commands' fields |
| `bt_render::gfx::gbi` | the encoding into the two words of `gbi.h`; nothing else knows a bit position |
| `port_tests::display_list` (runner) | turns a `DisplayList` into the harness's commands; names the symbols of static data |

**Porting a function.**

1. The cursor argument becomes `list: &mut DisplayList`. The function never
   sees a buffer, an address or a word. A cursor in a struct becomes a
   `&mut DisplayList` argument too.
2. Each macro call becomes one `list.push(Command::…)`, in the original's
   order. Expand nothing by hand: `gSPDisplayList` is `Command::CallList`,
   not a word `0xDE000000`. Look the macro up in `gbi.h` (the build defines
   `F3DEX_GBI_2`; take that branch of every `#ifdef`).
3. Arguments of the macro become typed values: a mode or format is an enum
   of `modes`, never a number. Where the original passes a constant of
   `gbi.h` written as a number (`0x100000` for `G_CYC_2CYCLE`), find the
   constant and use its variant.
4. What the macro *computes* is behaviour of the function and is ported:
   `gDPSetScissor` multiplies by 4.0 and truncates
   (`ScreenCoord::from_pixels`, which panics where the console stops,
   R-4.5b); `gDPFillRectangle` keeps 10 bits of whole pixels
   (`ScreenCoord::from_whole_pixels`); `_SHIFTL(v, s, w)` keeps the low `w`
   bits, so a value that does not fit wraps and is not an error. The value
   type of the field does this; the function calls its constructor.
5. An address becomes an `Address` (next paragraph). `OS_K0_TO_PHYSICAL`,
   `osVirtualToPhysical` and `- 0x80000000` disappear.
6. Global state (a cache of the last setting, the active scissor) becomes
   fields of an owned struct, as everywhere (§6.2). **Filters stay**: "write
   only if it changed" and lazy pipe syncs decide which commands are written,
   and the commands are what is compared.
7. A call into `bt_platform`, `bt_game` or a `bt_render` module that is not
   ported goes through a trait the function receives (the model is
   `frame::FrameEnvironment`; its methods name the originals in their doc,
   without an alias, [section 5](#5-outputs)). Call its methods where the original calls,
   in the original's order and only on the paths where it calls: the
   stubs' call log is compared. A callee that *writes into the list* cannot
   be a stub; defer the caller (§1).

**Addresses.**

| The original writes | The port writes |
|---|---|
| the address of initialised data of the build (a static `Gfx[]`, `Vtx[]`, a table) | `Address::Static(StaticData::Name)`: add a variant to `StaticData` with `#[doc(alias = "D_…")]` and a doc that says what the data is for, and add its symbol to `static_symbol` in `port_tests/src/display_list.rs`. The contents are ROM content and stay out of the repository (R-1.10) |
| a segmented address (`segment << 24`, or a word from an asset) | `Address::Segmented(SegmentAddress::new(Segment::…, offset))`; a segment with a role gets a named constant on `Segment` |
| the address of an image the platform owns (frame buffer, depth buffer) | `Address::Image(handle)` with the `ImageHandle` the environment trait returned (`None` for NULL) |
| a pointer into a buffer of the frame (a matrix or vertices the function just wrote, the list itself) | `Address::Frame { buffer, offset }` with the offset in bytes of the original's layout |
| a pointer to anything else (asset data, a heap block) | a new variant of `Address`, in the same style, with its arm in `port_tests::display_list::operand`; say so in the report |

**Adding a command.** When the function uses a macro that `Command` does not
have:

1. Add a variant to `Command`, named after what the command does, with the
   macro's name in its doc. One variant per macro, or one per family when
   `gbi.h` builds several macros on one command that differ in one field
   of one type. Fields are typed; add enums and value types to `modes` (or
   `combine`) *without numbers*. A raw word is allowed only where the
   original writes a word it does not interpret, and the doc says why.
2. Add its encoding to `gbi.rs`: one `const fn` with a doc table of words,
   bits and fields taken from the macro, an arm in `encode`, and a `…_code`
   function for every new enum with the numbers of `gbi.h`.
3. Add a unit test next to it that checks the bit layout by words worked
   out by hand from `gbi.h`: every field alone at its largest value (and
   at a value that wraps, where the macro masks), and every variant of every
   new enum. The oracle only sees the values the game's functions write;
   the unit test is what covers the rest.

Example, the scissor (`gDPSetScissor`):

```rust
// display_list.rs
/// Sets the scissor rectangle (`gDPSetScissor`).
SetScissor { mode: ScissorMode, left: ScreenCoord, top: ScreenCoord,
             right: ScreenCoord, bottom: ScreenCoord },

// gbi.rs, with the doc table of the fields
const fn set_scissor(mode: ScissorMode, left: ScreenCoord, /* … */) -> Encoded {
    Encoded::data(
        opcode(G_SETSCISSOR) | field(left.quarters() as u32, 12, 12)
            | field(top.quarters() as u32, 0, 12),
        field(scissor_mode_code(mode), 24, 2) | /* right, bottom */,
    )
}

// frame.rs: func_800E7A90
if x != i32::from(active.x) || /* … */ {
    list.push(Command::SetScissor {
        mode: ScissorMode::NonInterlace,
        left: ScreenCoord::from_pixels(x as f32),
        top: ScreenCoord::from_pixels(y as f32),
        right: ScreenCoord::from_pixels(x.wrapping_add(width) as f32),
        bottom: ScreenCoord::from_pixels(y.wrapping_add(height) as f32),
    });
    self.active_scissor = ScreenRect { x: x as i16, /* … */ };
}
```

**The specification** ([VERIFICATION §4](VERIFICATION.md#4-harness-specifications),
"Display lists"):

- `verification = "command_list"`. The cursor is an input of type
  `display_list` with a `size` that holds the longest list the function can
  write (8 bytes per command; count the callees' commands too).
- State that holds *one of a few values* (a cached mode, an enum) cannot be
  drawn from a range. Give the word a range of one valid value and the other
  valid values as `special`: `{ type = "u32", range = [0.0, 0.0], special =
  [0x100000, 0xFFFFFFFF] }`. Inputs likewise; every combination of the
  inputs' special values runs first. The adapter returns
  `harness::undefined` for a word the port has no value for, and the test
  fails if any case is undefined, so a range that leaves the domain shows.
- A filter ("write only on a change") needs cases where nothing changes.
  With any values that almost never happens: add entries or a second file
  whose state and inputs are 0 or 1 (`frame_filter.toml`).
- Stubs take their values from the specification. A stub that returns a
  pointer the function puts into a command gets a fixed address outside the
  build's sections (`0x80300000` in `frame.toml`), which is compared as a
  word; a branch on a stub's value (NULL, a mode) gets one entry per
  branch, with the same `original`.
- Callees of other TUs that are ported run for real (`allow`), also
  `osVirtualToPhysical`.

**The adapter** builds the Rust state from the state words, calls the
function with an empty `DisplayList`, writes the state back and hands the
list over:

```rust
use crate::display_list::{emit, NoCaseAddresses, PointerImages};

let mut list = DisplayList::new();
catch(AssertUnwindSafe(|| match original {
    "func_800E7FF8" => state.set_face_culling(&mut list, GeometryMode::from_bits(mode)),
    // …
}))?;
// … write the state words back …
emit(call, Cursor::input(&call.inputs[0]), &list, &NoCaseAddresses);
```

`emit` encodes each command with `gbi::encode` and turns its `Address` into
the harness's operand: a `Static` name into the build's symbol, a
`Segmented` address into its word. `Frame` and `Image` addresses depend on
the case; the adapter says what they are by implementing `CaseAddresses`
(`PointerImages` for images that a stub returns as a pointer; for a frame
buffer, `Operand::token(object_ref(buffer_object, offset))`). The module
`port_tests::display_list` is a helper: it has no specification and no entry
in the fuzz registry.

**Pitfalls found in the first unit.**

- A stop of the original in the middle of a macro (the float conversion of
  `gDPSetScissor`) leaves the cursor moved and the command half written. The
  port panics before it appends. Keep such inputs in an entry of their own
  (`traps = "float_to_int"`), and rebuild the residue in the adapter from the
  port's own conversion, with a comment; see `stopped_scissor`.
- The combiner's inputs have the same number for different things in
  different places (`G_CCMUX_*`); use the enum of the place (`ColorA` to
  `ColorD`, `AlphaTerm`, `AlphaFactor`).
- `gDPSetRenderMode(c0, c1)` joins its two arguments into one field; the
  port has one `RenderMode` with the flags and the blender of each cycle.
- `tools/check_mapping.py tree` allows files one level below a mapped
  module: new files go directly under `gfx/` (or under the directory of the
  module you port), not into a deeper directory.
- Initial values: a state struct starts as zeroed memory (`new()`), which is
  not the same as "after the reset" (§6.2).

## 7. Names and types

- Names describe behaviour ([R-5.1](RULES.md#5-naming),
  [R-5.3](RULES.md#5-naming)). While the module is `in_progress`, an unknown
  callee or field may be called `unknown_<address or offset>` with a `TODO`;
  none of these remain when it is `ported`.
- **Names in the decomp are hints, not facts.** Some are wrong (examples in
  [ARCHITECTURE §4.10](ARCHITECTURE.md#410-do-not-port-from-the-matching-c-blindly)
  and [`DECOMP_NOTES.md`](DECOMP_NOTES.md)). Names do not produce bytes, so
  matching code can still carry a wrong name. Check a name against what the
  code does; report wrong ones as category D.
- **Local struct views** (`pad` arrays, `local_N` bitfields) map to the
  canonical type in `mapping/types.toml`. If two views of the same memory
  disagree, report it; do not pick one silently.

## 8. Data from the ROM

The C source decides ([R-1.10](RULES.md#1-legal-boundary-the-rom)):

- What it writes as a **literal** (numbers in code, `switch` cases, float
  literals) is code and is ported as code, even where the compiler put it in a
  data section.
- What it declares as **initialised data** (global variables, arrays and tables
  with initial values) is ROM content. It is read from the ROM at run time into
  typed structures, however small it is
  ([R-1.1](RULES.md#1-legal-boundary-the-rom), [R-4.8](RULES.md#4-rust-code)).
- Where the original used a table, the port keeps a table (data-driven, not
  hard-coded logic; [R-8.4](RULES.md#8-way-of-working)).
- **The one exception** ([R-1.10a](RULES.md#1-legal-boundary-the-rom)):
  initialised data whose value follows completely from a public standard
  (an IEEE 754 bit pattern, the mask of a standard field) and carries no game
  content. You do not decide this yourself. Propose the case in the findings
  report (category Q) and add it to
  [`ROM_CONTENT_EXCEPTIONS.md`](ROM_CONTENT_EXCEPTIONS.md) as *proposed*;
  port it as ROM content until the author has approved it. Once it is
  approved, derive the value from the standard in code, with
  `#[doc(alias)]` of the original symbol.
- Never copy data values from the decomp's data files into Rust code or tests.
  Tests that need ROM content read the developer's ROM
  ([R-1.6](RULES.md#1-legal-boundary-the-rom)). Allowed are offsets, sizes and
  hashes that describe the ROM ([R-1.1](RULES.md#1-legal-boundary-the-rom)),
  and the expected anti-tamper and checksum values of the supported ROM in tests
  ([R-1.8](RULES.md#1-legal-boundary-the-rom)).

**Testing a parser on ROM content (I9).** A function that parses an asset
gets real assets in its oracle test, not random bytes
([VERIFICATION §4](VERIFICATION.md#4-harness-specifications), "ROM content";
the reference is `verification/specs/bt_rom/compression.toml` with its
adapter `port_tests/src/compression.rs`):

- The asset is an `asset` input with `form = "inflated"` (what the game's
  parsers see) and a `select` of the asset types the function parses; output
  areas are `buffer` inputs. Every selected asset runs by default; a sweep
  that takes minutes may `sample`, with a comment why.
- The adapter gets the asset's bytes in `call.objects[k].bytes` and writes a
  buffer's contents back the same way. Code that loads the asset itself gets
  the id (`form = "id"`) and reads the ROM through a stub with `serve =
  "rom_dma"`; the adapter reads the same range from `call.cartridge`.
- `mutate` only where the original has an error path (a magic number, a
  version, the inflate's error codes); say in the spec which. Where the
  original then reads memory the case does not fix, the port may stop with
  an error and the adapter returns `harness::undefined(reason)`; the case is
  counted, not compared. On a real asset that is a mismatch: the port must
  handle every asset of the ROM as the game does. Report each such stop as a
  deviation (category G, `DEVIATIONS.md`).
- The test prints `harness::describe` for a mismatch: asset ids, offsets,
  lengths and hashes. Never print, store or quote asset bytes, also not in the
  report ([R-1.1](RULES.md#1-legal-boundary-the-rom),
  [R-1.3](RULES.md#1-legal-boundary-the-rom)).
- Without the developer's ROM the test skips; in the gates
  (`BT_REQUIRE_ROM=1`) it fails.

## 9. The findings report

Every port produces a short report, stored as
`reports/porting/<crate>/<module path>.md` (for example
`reports/porting/bt_core/math/rng.md`). Each finding has one category:

| Category | Meaning | Goes to |
|---|---|---|
| **G** | Bug in the game: the original code does something wrong. State whether it is **reachable**, **latent** (only with corrupt data, cheats or impossible inputs) or **unknown** | [`DEVIATIONS.md`](DEVIATIONS.md) |
| **D** | Decomp artefact: the C matches but misleads (wrong name, missing argument, wrong type, conflicting struct views) | [`DECOMP_NOTES.md`](DECOMP_NOTES.md), for the decomp author; the decomp itself is never changed from here |
| **Q** | Open question: something that needs a decision | the TU's `open_questions`, or [`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions) |
| **A** | Assumption that the MIPS runner has to confirm (an inferred constant, "nothing else reads this") | the harness specification |
| **E** | Equivalence decision: where the Rust code differs from a literal translation, and why it is equivalent | the module doc comment |

Template:

```markdown
## Findings: <rust module> (from core2/<TU>.c, …)

- **[G, latent]** `func_…`: <what> — reachable only if <condition>.
- **[D]** `func_…`: <what the C says> vs. <what the code does>.
- **[Q]** <question>.
- **[A]** <assumption> — check in the runner by <how>.
- **[E]** <change> — equivalent because <reason>.
```

The port's final answer (not the report) carries the mutation check: the
ticket of the last job, the count per verdict of the tool (`caught`,
`caught-panic`, `timeout`, `caught-unit`, `survived`, `build-error`,
`not-applied`, `expected-equivalent`, `equivalent-caught`), and for every
`survived` and `caught-unit` mutant one line: equivalent (why), unreachable
(why), or a gap (and how it was closed). `build-error` and `not-applied`
are zero in the final round. The last result must not be stale (its source
hash is the hash of the final tree).

## 10. When to stop and ask

Stop and report instead of deciding when:

- the pattern of the module's family does not fit the code
  ([section 3](#3-the-shape-patterns-from-the-architecture));
- an equivalence question is open (iteration while the collection changes,
  out-of-range conversions, reads of uninitialised memory);
- a needed type has no catalogue entry ([R-5.4](RULES.md#5-naming));
- the port would need ROM data in the repository;
- two rules conflict, or a rule does not fit the case;
- the module could only be finished with placeholder names
  ([R-5.1](RULES.md#5-naming)): it stays `in_progress`, and the report names
  what is unknown.

A stop is a normal result. It goes into the report as category Q.

## 11. Boundaries

- No ROM data in this repository ([R-1.1](RULES.md#1-legal-boundary-the-rom)).
- No assembly and no decompiled C in this repository; quotes from the decomp in
  documents stay short and only where needed; describe rather than copy
  ([R-1.9](RULES.md#1-legal-boundary-the-rom)).
- The decomp repository is read-only: no commits, no branches, no pushes. This
  is a working agreement with the author, not a rule of this repository.
- Nothing produced from the developer's ROM or build is committed
  ([R-1.7](RULES.md#1-legal-boundary-the-rom)).
- AI-assisted ports get the same review as hand-written ones
  ([R-8.2](RULES.md#8-way-of-working)).

## 12. Open points

| # | Point | State |
|---|---|---|
| O-1 | Unknown callees vs. R-5.1 | **Decided:** placeholders while `in_progress`, none in `ported` code (R-5.1) |
| O-2 | Code constants vs. data tables | **Decided:** the C source decides (R-1.10); narrow exceptions for values from a public standard, each approved by the author (R-1.10a, 2026-11-04) |
| O-3 | Framework conventions: actor ids, access to `World` from callbacks, the actor-kind trait, iteration while actors spawn or are deleted | **Open.** Baseline: ARCHITECTURE §4.3. Decided by a small framework spike once the type catalogue covers `Actor`; the result goes into the decision log |
| O-4 | Shared skeleton: a crate skeleton with the shared types (`Vec3`, ids, `World` stub), so that ports do not invent their own | **Partly done (2026-11-04):** the Cargo workspace with the ten crates of R-3.2 exists; the shared types follow with S5 (framework spike) |
| O-5 | Agent pipeline: prompts, batching, the review step | **Decided (2026-11-05, D-17):** one Sonnet porter per module from a fixed brief that points into this guide, a mutation check without a limit on the number of mutants, run through the shared mutation tool (one job at a time on the machine; `claude-workspace/workers/MUTATION_TOOL.md`), the coordinator's review before the author's, several porters in parallel in their own worktrees, with fragments for the shared registers. No separate draft model (in the RNG port, writing the Rust code was the smallest cost) |
| O-6 | Collecting reports | **Decided:** one report per module under `reports/porting/`; category D findings are collected in `DECOMP_NOTES.md` |
| O-7 | `verification` field in the mapping | **Done:** every TU has a `verification` kind, first suggested automatically (`verification_source = "auto"`) |
| O-8 | Status per TU vs. per module | **Open.** Status lives on the TU entry, but the unit of work is the module. For now a split TU is `ported` only when all its modules are; a status per `[[tu.target]]` would be more precise |
| O-9 | Local models as an addition to D-17: an open-weight model writes the first port of each function, and the review stays as it is | **Tested, set aside for now (author, 2026-11-08):** the porters stay Sonnet; the test is to be repeated with a newer Qwen model. The 31 drafts of the test () are assembled, verified and reviewed like any port (wave 1, package 3). Earlier state (2026-11-07): Instructions in [`PORTING_GUIDE_LOCAL_MODELS.md`](PORTING_GUIDE_LOCAL_MODELS.md). A local test of Qwen3.8-27B (4-bit quantised) brought 12 ported functions to green against the oracle, in an unlimited repair loop that kept the model's earlier thinking. The code was at the project's level; the docs needed review. The test is not yet a fair comparison with a porter (less context, drafts without the oracle). Decided after a fair test on one module: the specification and adapter first (not by the model), then the model with the oracle in the loop and the same context as a porter, compared with the porter's result |
