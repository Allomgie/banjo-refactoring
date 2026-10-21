# Porting guide

Status: **draft**. Work instructions for porting one TU (or one part of a TU)
to Rust, by a person or by an AI agent. This guide does not make rules: the
rules are in [`RULES.md`](RULES.md), and this guide applies them, citing their
IDs. Where the two disagree, `RULES.md` wins and this guide is fixed. Some of
the cited rules are still marked *(proposed)* in `RULES.md`; they apply as
working assumptions and may still change.

**Scope of this draft.** The guide is complete enough for modules without
actor-framework dependencies (for example `bt_core::math`, the RNG,
decompression, checksums). Everything that depends on decisions not yet made is
marked **GAP** and listed in [section 10](#10-open-points). Do not port
framework-dependent code until those gaps are closed.

## Contents

1. [Before you start](#1-before-you-start)
2. [Inputs](#2-inputs)
3. [Outputs](#3-outputs)
4. [Translating](#4-translating)
5. [Names and types](#5-names-and-types)
6. [Data from the ROM](#6-data-from-the-rom)
7. [The findings report](#7-the-findings-report)
8. [When to stop and ask](#8-when-to-stop-and-ask)
9. [Boundaries](#9-boundaries)
10. [Open points](#10-open-points)

---

## 1. Before you start

A TU is ready to port when:

- its mapping entry has `status = "planned"` and a *confirmed* `verification`
  kind; an automatically suggested kind does not count
  ([R-6.5](RULES.md#6-provenance-and-documentation)). **GAP (O-7):** the
  mapping has no `verification` field yet;
- the modules it depends on are ported ([R-8.1](RULES.md#8-way-of-working));
- the meaning of its functions is clear enough to name them
  ([R-5.1](RULES.md#5-naming); see O-1 for unknown callees);
- every type it touches has an entry in `mapping/types.toml`
  ([R-5.4](RULES.md#5-naming));
- **GAP (O-3):** for code that uses actors, the world or callbacks, the
  framework conventions exist.

Set the entry to `in_progress` when you start
([R-6.3](RULES.md#6-provenance-and-documentation)).

## 2. Inputs

| Input | Where | Notes |
|---|---|---|
| Mapping entry | `mapping/core.toml`, `mapping/overlays.toml` | `summary`, `evidence`, `rust_notes`, `open_questions`, `asm_review`. Read all of it; it often answers what the code alone does not. |
| Decompiled C | the decomp at the commit pinned in the mapping ([R-2.2](RULES.md#2-source-of-truth)) | Read-only, from a checkout or download **outside** this repository ([R-1.9](RULES.md#1-legal-boundary-the-rom)). It is also the blueprint for the tests ([R-7.3](RULES.md#7-verification)) |
| Assembly | the decomp's `asm` | For functions marked `asm_only`, `NONMATCHING` variants and repaired partial matches ([R-2.4](RULES.md#2-source-of-truth)); likewise only outside this repository ([R-1.9](RULES.md#1-legal-boundary-the-rom)) |
| Type catalogue | `mapping/types.toml` | The canonical types; local struct views of the decomp are aliases of them |
| Findings | [`ARCHITECTURE.md` §4](ARCHITECTURE.md#4-what-the-code-analysis-found) | Many fields, flags and codes are already explained there |
| Neighbour modules | the Rust tree | Callees and callers that are already ported |

## 3. Outputs

1. **The Rust module.** It starts with a doc comment saying what it does and
   which original TUs and functions it ports
   ([R-6.2](RULES.md#6-provenance-and-documentation)). Every item that ports an
   original function carries `#[doc(alias = "func_…")]`; one item that replaces
   several functions carries all their names
   ([R-5.2](RULES.md#5-naming)).
2. **The mapping change** in the same commit: target module if it changed,
   and `status = "ported"` ([R-6.3](RULES.md#6-provenance-and-documentation),
   [R-8.3](RULES.md#8-way-of-working)). If TUs were merged or split, that is
   recorded in the same commit too ([R-3.5](RULES.md#3-architecture)).
3. **The findings report** ([section 7](#7-the-findings-report)).

The code itself:

- no `unsafe` in `bt_core`, `bt_render` and the game crates
  ([R-4.2](RULES.md#4-rust-code));
- English identifiers and comments, formatted with `rustfmt`, no `clippy`
  warnings ([R-4.9](RULES.md#4-rust-code)); `cargo test`, `cargo clippy` and
  `cargo fmt --check` pass ([R-7.8](RULES.md#7-verification)).

A port is `ported`, never `verified`, until the tests against the oracle pass
([R-7.1](RULES.md#7-verification)). Do not claim equivalence you have only
argued.

## 4. Translating

The goal is the same behaviour in readable form
([R-0.2, R-0.5](RULES.md#0-principle-equivalent-not-identical)). Readability
comes from names, types, structure and comments. It never comes from changing
what the code computes.

### 4.1 Arithmetic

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
- **Float to int:** Rust's `as` saturates and maps NaN to 0; the original
  truncates with `trunc.w.s`. Where the input can be out of range, reproduce
  the original ([R-4.5b](RULES.md#4-rust-code)). Where it cannot, say why in a
  comment.
- **Bit tricks** (for example building a float from mantissa bits) are kept and
  explained with named constants.
- **Random numbers:** generators and their seed handling are ported exactly,
  and callers draw from the same stream in the same order
  ([R-4.7](RULES.md#4-rust-code)).

### 4.2 State

- Globals become fields of explicit structs ([R-4.1](RULES.md#4-rust-code)).
  Function-local `static` variables are state too; do not miss them.
- **Initial values are behaviour.** A global that starts at zero in the
  original starts at zero in Rust. Do not turn it into `None` or an
  uninitialised state if the original can read it before it is set.
- One-shot flags ("has run once") stay explicit.

### 4.3 Order

- **Call order and initialisation order** follow the original. They are
  behaviour ([R-0.3](RULES.md#0-principle-equivalent-not-identical)); the
  player's update order and the per-map set-up order are examples
  ([ARCHITECTURE §4.1](ARCHITECTURE.md#41-the-player-is-a-component-system),
  [§4.19](ARCHITECTURE.md#419-hidden-global-state)).
- **Iteration order** follows the original ([R-4.10](RULES.md#4-rust-code)).
- **Fixed capacities** stay named constants, together with what happens when
  they are full ([R-4.11](RULES.md#4-rust-code)).

### 4.4 Callbacks and the world

**GAP (O-3).** Provisional convention, to be confirmed: code that calls into
actors or other callbacks passes an id and `&mut World`, never a reference into
a collection. After every call that may change the world (callbacks, messages,
spawns, deletions), look the object up again. Never hold a reference across
such a call.

This changes behaviour only where the original kept a stale pointer across a
reallocation. If you see such a case, report it (category G or Q).

Function-pointer tables of the original (actor callbacks, state handlers,
camera modes) become an enum with `match` when the set is closed, or a trait
when mods should be able to add variants
([R-4.3](RULES.md#4-rust-code), [R-8.4](RULES.md#8-way-of-working)).

### 4.5 Quirks of the original

| Quirk | What to do |
|---|---|
| K&R function without `return` | Find out from the callers or the assembly whether the value is used ([ARCHITECTURE §4.10](ARCHITECTURE.md#410-do-not-port-from-the-matching-c-blindly)). If not, return nothing |
| Call with missing arguments that works because the register still holds the value | Pass the value explicitly; report as category D |
| Header type differs from the definition (for example `u8` vs. `int` return) | Keep the definition's behaviour; document what callers see |
| Call through a function pointer without a null check | Keep it unconditional; a missing target is a bug, not a silent no-op |
| Out-of-bounds or uninitialised reads | Reproduce or report; never fix silently ([R-2.3](RULES.md#2-source-of-truth)) |
| Bounds checks that let one index too many through | Keep the check; report reachability as category G |

### 4.6 What may be dropped

Only mechanisms that nothing in the port can observe: anti-tamper obfuscation
of storage, heap side-hopping, defragmentation, overlay residency
([R-3.6](RULES.md#3-architecture)). The module doc states the argument, for
example "no other TU reads the raw storage", and the report lists it as an
assumption (category A) until it is checked.

Anti-tamper *results* the game uses are never dropped; they are computed
([R-1.8](RULES.md#1-legal-boundary-the-rom)).

### 4.7 Merging and simplifying

- Duplicated functions (for example the same code per RNG stream) become one
  implementation only with a written equivalence argument.
- Thin wrappers (`add(-1)`, `add(0)`, `add(+1)`) become calls with parameters;
  their names survive as doc aliases.
- Never merge where the copies differ, however slightly, unless the difference
  is shown to be unobservable.

### 4.8 Keep it testable

The port is compared against the original function by function
([R-7.3](RULES.md#7-verification), [R-7.4](RULES.md#7-verification)). When you
merge, split or restructure, make sure a common entry point remains: a function
or method whose inputs and outputs correspond to an original function. Where
none remains, say in the report which original function the tests should use
instead, and which callees they should stub
([VERIFICATION.md §3](VERIFICATION.md#3-the-mips-runner)).

## 5. Names and types

- Names describe behaviour ([R-5.1](RULES.md#5-naming),
  [R-5.3](RULES.md#5-naming)).
- **Names in the decomp are hints, not facts.** Some are wrong (examples in
  [ARCHITECTURE §4.10](ARCHITECTURE.md#410-do-not-port-from-the-matching-c-blindly)).
  Names do not produce bytes, so matching code can still carry a wrong name.
  Check a name against what the code does; report wrong ones as category D.
- **Local struct views** (`pad` arrays, `local_N` bitfields) map to the
  canonical type in `mapping/types.toml`. If two views of the same memory
  disagree, report it; do not pick one silently.
- **GAP (O-1):** what to do when a callee's meaning is unknown.

## 6. Data from the ROM

- Constants that are part of the **code** (literals, `switch` tables) are ported
  as code.
- **Data-segment tables** (initial values of global arrays, lookup tables) are
  ROM content. They are read from the ROM at run time into typed structures
  ([R-1.1](RULES.md#1-legal-boundary-the-rom), [R-4.8](RULES.md#4-rust-code)).
- Where the original used a table, the port keeps a table (data-driven, not
  hard-coded logic; [R-8.4](RULES.md#8-way-of-working)).
- **GAP (O-2):** where exactly the line between code constants and data tables
  runs.
- Never copy data values from the decomp's data files into Rust code or tests.
  Tests that need ROM content read the developer's ROM
  ([R-1.6](RULES.md#1-legal-boundary-the-rom)). Allowed are offsets, sizes and
  hashes that describe the ROM ([R-1.1](RULES.md#1-legal-boundary-the-rom)),
  and the expected anti-tamper and checksum values per ROM version in tests
  ([R-1.8](RULES.md#1-legal-boundary-the-rom)).

## 7. The findings report

Every port produces a short report. Each finding has one category:

| Category | Meaning | Goes to |
|---|---|---|
| **G** | Bug in the game: the original code does something wrong. State whether it is **reachable** or **latent** (only with corrupt data, cheats or impossible inputs) | [`DEVIATIONS.md`](DEVIATIONS.md) |
| **D** | Decomp artefact: the C matches but misleads (wrong name, missing argument, wrong type, conflicting struct views) | a list for the decomp author; the decomp itself is never changed from here |
| **Q** | Open question: something that needs a decision | the TU's `open_questions`, or [`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions) |
| **A** | Assumption that the MIPS runner has to confirm (an inferred constant, "nothing else reads this") | the harness specification |
| **E** | Equivalence decision: where the Rust code differs from a literal translation, and why it is equivalent | the module doc comment |

Template:

```markdown
## Findings: core2/<TU>.c → <rust module>

- **[G, latent]** `func_…`: <what> — reachable only if <condition>.
- **[D]** `func_…`: <what the C says> vs. <what the code does>.
- **[Q]** <question>.
- **[A]** <assumption> — check in the runner by <how>.
- **[E]** <change> — equivalent because <reason>.
```

## 8. When to stop and ask

Stop and report instead of deciding when:

- an equivalence question is open (iteration while the collection changes,
  out-of-range conversions, reads of uninitialised memory);
- a needed type has no catalogue entry ([R-5.4](RULES.md#5-naming));
- the port would need ROM data in the repository;
- two rules conflict, or a rule does not fit the case;
- **GAP (O-1):** a callee's meaning is unknown and the name depends on it.

A stop is a normal result. It goes into the report as category Q.

## 9. Boundaries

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

## 10. Open points

To be settled before agents port anything beyond pure modules.

| # | Point | Notes |
|---|---|---|
| O-1 | Unknown callees vs. R-5.1 | R-5.1 says an unclear function is not ready to port. Hub functions call many callees whose meaning is unknown. Options: placeholders such as `unknown_8010381c` with a `TODO` and a doc alias, allowed in `in_progress` but not in `ported`; or port bottom-up strictly and stop at every unknown callee |
| O-2 | Code constants vs. data tables | `switch` tables in code are ported; data-segment tables are read from the ROM. Small tables of plain numbers (capacities, ids) sit in between |
| O-3 | Framework conventions | Actor ids, access to `World` from callbacks, the actor-kind trait, iteration while actors spawn or are deleted. Needs a decision (and a decision log entry) before the first actor is ported |
| O-4 | Shared skeleton | A crate skeleton with the shared types (`Vec3`, ids, `World` stub) so that agents do not invent their own |
| O-5 | Agent pipeline | Prompts and scripts in `tools/porting_pipeline/` (as for the mapping), batch size, the review step |
| O-6 | Collecting reports | Where the findings reports live (one file per TU, a log), and how category D findings reach the decomp author |
| O-7 | `verification` field in the mapping | R-6.5 needs a confirmed verification kind per TU, but the field and its automatic first values (VERIFICATION.md §5) are not in the mapping yet |
