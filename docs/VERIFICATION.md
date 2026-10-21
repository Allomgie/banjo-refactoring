# Verification

Status: **draft**. This document describes how the port shows that it behaves
like the original ([R-0.3](RULES.md#0-principle-equivalent-not-identical)). The
rules are in [`RULES.md` §7](RULES.md#7-verification). The decision behind it is
[D-12](ARCHITECTURE.md#decision-log): the decompiled C is the blueprint, and the
IDO-built original functions are the oracle.

Parts marked *(proposed)* have been suggested but not yet confirmed by the
author. Open questions use the IDs B-1 to B-9 of
[`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions).

Nothing in this document, and nothing the tooling described here produces, is
taken from the ROM or the decompilation's build output
([R-1.1](RULES.md#1-legal-boundary-the-rom), [R-1.7](RULES.md#1-legal-boundary-the-rom),
[R-1.9](RULES.md#1-legal-boundary-the-rom)).

## Contents

1. [Purpose and the meaning of "verified"](#1-purpose-and-the-meaning-of-verified)
2. [The three levels: blueprint, oracle, candidate](#2-the-three-levels-blueprint-oracle-candidate)
3. [The MIPS runner](#3-the-mips-runner)
4. [Harness specifications](#4-harness-specifications)
5. [Verification kinds per TU](#5-verification-kinds-per-tu)
6. [Equivalence boundaries](#6-equivalence-boundaries)
7. [Traces](#7-traces)
8. [Tooling and the fuzz engine](#8-tooling-and-the-fuzz-engine)
9. [Open questions](#9-open-questions)

---

## 1. Purpose and the meaning of "verified"

The port is equivalent to the original, not identical to it
([R-0.2](RULES.md#0-principle-equivalent-not-identical)). Equivalence is a claim
about behaviour, so it has to be shown by running both sides on the same inputs
and comparing what they do.

A module is `verified` when such tests exist and pass
([R-7.1](RULES.md#7-verification)). Code that compiles and looks right is
`ported`. The status lives in the mapping
([R-6.3](RULES.md#6-provenance-and-documentation)).

"Behaves like the original" means: behaves like the code that is in the ROM.
That is the point of this whole set-up. A test against anything else, for
example the C code compiled for the PC, only shows that the port behaves like
*that* build.

## 2. The three levels: blueprint, oracle, candidate

| Level | What runs | What it is for |
|---|---|---|
| Blueprint | the decompiled C code (read, not executed) | input ranges, edge cases, the state a function reads and writes, sensible input generators |
| Oracle | **the IDO-compiled functions** of the matching build, executed in a **MIPS runner** | the reference behaviour, as in the ROM |
| Candidate | the Rust function | is compared against the oracle |

**Why the C code is not simply compiled for the PC.** The matching project
builds the C code with IDO, the original compiler, so the functions come out
exactly as in the ROM. A host build with GCC or Clang would test "C on x86-64",
not the N64's behaviour:

- **Endianness:** type punning, unions and byte access to a `u32` give other
  values on a little-endian machine.
- **Pointers:** 64-bit pointers shift struct layouts, and offset arithmetic on
  raw pointers breaks.
- **Floats:** K&R-style functions promote `float` to `double`. Rounding and
  conversions differ.
- **Undefined behaviour** that IDO happened to translate "right" may be
  translated differently by another compiler.

The compiler is therefore not changed: the oracle is IDO's output, run on an
emulated CPU ([R-7.2](RULES.md#7-verification)).

**The blueprint** decides what is worth testing. Every harness takes its input
ranges, edge cases and state from the C code
([R-7.3](RULES.md#7-verification)). The C code is read, never executed as the
reference.

**Optional fourth level:** a host-native build of the later, readable C fork
can serve as a fast pre-screen for simple, pure functions. It is never the
oracle.

## 3. The MIPS runner

*(proposed)* The design below is a proposal. The technology (Unicorn or an own
interpreter) is open ([B-1](ARCHITECTURE.md#6-open-questions)).

**Inputs.** The ELF build of the matching project, which the developer builds
locally from their own ROM (`build/us/*.elf` and the map file). The runner only
loads this local build. Nothing of it enters the repository
([R-1.7](RULES.md#1-legal-boundary-the-rom)).

**Memory.** A flat, big-endian image of RDRAM (4 MB; the heap ends at
`0x80400000`). Segments are placed at their link addresses, overlays at the
link address of the overlay in question (the `0x80800000` range).

**Calling convention.** Arguments follow the o32 ABI: integers in
`$a0`–`$a3`, further arguments on the stack, floats in `$f12`/`$f14`. `$ra`
points to a sentinel address, and the runner executes until it reaches it.
Results come back in `$v0`/`$v1`/`$f0`.

**State.** Globals are set and read through their symbol addresses from the
map file. Structs are serialised into and out of the big-endian memory image
using the type catalogue (`mapping/types.toml`,
[R-5.4](RULES.md#5-naming)). This is one of the main things the type catalogue
has to deliver.

**Callees.** For every function under test, it is fixed whether its callees
run for real or are replaced by stubs that record the calls or return given
values. The same boundary applies on the Rust side
([R-7.4](RULES.md#7-verification)). Otherwise the two sides are not comparable.
How the boundaries are chosen and who maintains the stubs is open
([B-3](ARCHITECTURE.md#6-open-questions)).

**libultra and hardware.** `os*` calls, caches, TLB, COP0 and RSP/RDP access
are stubbed. Functions that touch hardware directly are not candidates for the
runner; their verification kind is `manual` (§5).

**Coverage.** Hooks on basic blocks or edges (program counter → edge bitmap)
report coverage to the fuzzer. That makes the oracle coverage-guided fuzzable,
even though it is not instrumented by a compiler.

**Hardware details to measure.** What the original produces on float-to-int
overflow and on integer division by zero depends on the CPU and the FPU
settings. The runner measures it, and the Rust code reproduces it where the
original can reach it ([R-4.5, R-4.5b](RULES.md#4-rust-code),
[B-7](ARCHITECTURE.md#6-open-questions)).

## 4. Harness specifications

The test definitions are the real work, and they should outlive the fuzz
engine ([R-7.5](RULES.md#7-verification)). Each function or function
group gets one specification file, for example
`verification/specs/<module>/<function>.toml`:

```toml
function = "func_800EEFFC"          # original symbol
rust = "bt_core::math::vec3::normalize"
verification = "pure"
callees = "real"                     # real | stub
inputs = [
  { name = "v", type = "Vec3f", range = "any_finite", special = ["zero", "denormal", "huge"] },
]
outputs = ["return", "v"]
compare = "bit_exact"
notes = "K&R in the decomp; return value read from the assembly (ARCHITECTURE §4.10)."
```

- `inputs` describe what the generators produce. Ranges and special values
  come from the blueprint.
- `outputs` name everything that is compared: the return value, output
  parameters, touched structs and globals.
- `compare` is `bit_exact` unless a tolerance has a written reason
  ([R-7.6](RULES.md#7-verification)).

One adapter per engine translates these specifications into that engine's
format: a crossfuzz adapter, a cargo-fuzz adapter, and so on. Inputs the fuzzer
finds interesting are kept as a regression corpus
([R-7.7](RULES.md#7-verification)).

## 5. Verification kinds per TU

Not every function can be checked the same way. Each TU has a `verification`
kind in the mapping, which can be overridden per function
([R-6.5](RULES.md#6-provenance-and-documentation)):

| Kind | Meaning | Typical TUs |
|---|---|---|
| `pure` | Pure function: input → output, no global state. Fuzzed directly. | maths, decompression, checksums, parsers |
| `snapshot` | Reads and writes a defined state: build a state, load it into both sides, run, compare the state. Needs the type catalogue. | player components, actor components, camera components |
| `trace` | Only meaningful in the context of the running game: frame-by-frame comparison against recorded runs (§7). | main loop, boss fights, minigames, state machines over many frames |
| `command_list` | The output is a display list or an audio command list: compare the lists (§6). | game-side graphics and audio code |
| `manual` | Cannot be checked automatically; the entry gives the reason. | hardware-near parts, debugger |
| `none` | Not ported. | `none::*`, overlay loader, defrag |

**Mapping fields:** `verification` per `[[tu]]`, and per-function overrides
such as `[[tu.verify_override]] function = "…", verification = "…"`. The first
values were suggested automatically from the target module (`bt_core::math` →
`pure`, `bt_render::*` → `command_list`, `none` → `none`, everything else →
`snapshot`); a TU split across modules of different kinds got the kind of the
target with the most functions. These values carry
`verification_source = "auto"`, so it stays visible that nobody has checked
them yet. The generated TU maps show the kind in a "Verify" column, with a
summary per kind; TUs whose targets suggest different kinds are listed there,
because their smaller parts will need overrides.

How the starting state for `snapshot` tests is produced (random from the type
catalogue, from real memory dumps, or both) is open
([B-6](ARCHITECTURE.md#6-open-questions)).

## 6. Equivalence boundaries

"Equivalent" needs a checkable output per subsystem. For graphics
and audio in phase 1 ([ARCHITECTURE §2.1](ARCHITECTURE.md#21-phases)), that is
not the picture or the sound, but the **command list** the code produces.

| Subsystem | What is compared |
|---|---|
| Maths, decompression, checksums, parsers | return values and output buffers, bit-exact |
| Game logic (player, actors, camera, collision) | the state after the call: every field of the touched structs and globals, bit-exact (through the type catalogue) |
| Graphics, game side | the **display list**: the sequence of GBI commands with their parameters. Pointers in the list are normalised to what they reference (vertex data, matrices, textures) instead of addresses |
| Audio, game side | the **audio command list** or the calls into the synthesis, normalised in the same way |
| Audio engine (sequencer, sound player) | the sequence of events and the command list per frame |
| Platform (phase 2) | picture and audio comparison with tolerance: a set of rules of its own, not part of "verified" in the sense of R-7 |

**Addresses are never part of equivalence.** What counts is the content they
point to. That holds for display lists as much as for pointers in structs.

Some rendering tricks change gameplay (depth readback, render to texture,
frame pacing; [ARCHITECTURE §4.8](ARCHITECTURE.md#48-some-rendering-tricks-change-behaviour)).
Their game-side effects are part of the game-logic comparison, not of the
picture.

## 7. Traces

Some behaviour only shows in the running game: the main loop, boss fights,
minigames, and state machines over many frames. These are checked against
recordings of the original (`trace` kind).

**A recording** holds, per frame, the controller inputs, the number of VI
retraces, and RAM dumps or selected struct states. Recordings are input
sequences and states measured on the developer's machine; replaying them needs
the developer's ROM. Which tool records them is open
([B-5](ARCHITECTURE.md#6-open-questions)): an existing emulator with scripting
or savestates, the MIPS runner grown into a partial emulator, or a hybrid in
which an emulator records and the runner replays single functions from the
recorded states. This is to be decided in phase 1, once the first `snapshot`
tests run.

**Frame timing** *(open, [B-4](ARCHITECTURE.md#6-open-questions))*. The game
logic uses the VI retraces of the last frame as its timestep, and the game
changes the retraces per frame itself (map markers, cable car, cannon, bubble
elevator). Lag frames therefore change the logic. Suggested direction:

- The timestep is an input of the logic, not wall-clock time:
  `World::step(dt_retraces, input)`.
- Trace tests replay the recorded retraces per frame, so the Rust version runs
  deterministically the same, however fast the PC is.
- In the port (phase 2), the platform layer decides which retrace values it
  supplies: "as on the N64 without lag", "as on the N64 with measured lag", or
  interpolation for rendering. That is a port question, not a refactoring
  question.
- The Jiggywiggy puzzle's time limit runs on `osGetCount` (real time). It is a
  separate input, "real-time ticks".

**Glitch traces** ([R-2.5](RULES.md#2-source-of-truth)). Known
speedrun glitches and tricks are collected as trace tests
(`tests/traces/glitches/`). Each entry describes the glitch briefly, names the
functions and TUs involved, and has a recording. A glitch trace that stops
reproducing after a change is a regression, even if every other test passes.
See also [`DEVIATIONS.md`](DEVIATIONS.md).

## 8. Tooling and the fuzz engine

- **crossfuzz** will be tried when the first harnesses exist, as a **gate and
  diff**: it runs both sides and reports differences. According to its README,
  crossfuzz expects a C target built natively with
  `clang -fsanitize-coverage=trace-pc-guard`. The MIPS runner would be a target
  of its own that serves the same coverage interface. Whether crossfuzz accepts
  external targets with their own coverage reporting is open
  ([B-2](ARCHITECTURE.md#6-open-questions)). If it does not, that is exactly the
  place for an own variant.
- **Engine independence:** the harness specifications (§4) are the stable
  part. cargo-fuzz, AFL++ or an own tool can replace the engine through
  an adapter, without rewriting the tests ([R-7.5](RULES.md#7-verification)).
- **Every pull request** builds and passes `cargo test`, `cargo clippy` and
  `cargo fmt --check` ([R-7.8](RULES.md#7-verification)).
- **Integer overflow** is checked in tests (`overflow-checks = true`), so every
  unintended overflow fails ([R-4.5](RULES.md#4-rust-code)).

## 9. Open questions

The questions are kept in one place,
[`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions). Those that concern
verification:

| # | Question |
|---|---|
| B-1 | Technology of the MIPS runner: Unicorn (MIPS32 big-endian), an own VR4300 interpreter, or something else |
| B-2 | Can crossfuzz take an external target with its own coverage reporting? |
| B-3 | How are callee boundaries fixed per function, and who maintains the stubs? |
| B-4 | Frame timing: how does the timestep enter the logic, and how do traces replay lag? |
| B-5 | Tool for recording traces |
| B-6 | How is the state for `snapshot` tests produced: random from the type catalogue, or from real dumps? |
| B-7 | What the original does on float-to-int overflow and on integer division by zero on the target hardware (to be measured in the runner) |
