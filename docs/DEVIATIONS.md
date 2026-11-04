# Deviations

Status: **draft**. This document lists every place where the port behaves
differently from the original, or might be expected to and does not. It is
required by [R-2.3](RULES.md#2-source-of-truth): behaviour that differs from the
original is allowed only when it is intended and written down, here and in the
doc comment of the module concerned.

**Default:** all behaviour of the original is kept, including glitches and
bugs. A bug fix or a glitch removal is a deviation and is implemented, if at
all, as an opt-in option that is off by default. Known
speedrun glitches are protected by trace tests
([R-2.5](RULES.md#2-source-of-truth),
[VERIFICATION.md §7](VERIFICATION.md#7-traces)).

## How to read the tables

| Status | Meaning |
|---|---|
| `not yet ported` | The affected code has not been ported yet. Nothing is decided beyond the default above. |
| `reproduced` | Ported, and the port behaves like the original, including the bug. |
| `fixed (option)` | Ported with an option that fixes the bug. The option is off by default; with the option off, the port behaves like the original. |
| `hidden (as original)` | Present in the port and hidden in the same way as in the original. |
| `deviation` | The port behaves differently by design. The entry gives the reason. |

Each entry names where the behaviour comes from, so it can be checked against
the decompilation.

Bugs also carry their **reachability**: `reachable` (normal play can trigger
it), `latent` (only with corrupt data, cheat devices, glitches or inputs the
game never produces itself) or `unknown` (not assessed yet).

## 1. Bugs in the original

The starting list comes from the assembly review
([ARCHITECTURE §4.20](ARCHITECTURE.md#420-bugs-in-the-original)).

| Where | Bug | Reachability | Status |
|---|---|---|---|
| `gl/splinenode` ep1 + `func_800D7E38` | The function returns only 0 or 2, but the caller stops the node walk only on 1, so a teleport to another node never ends the walk | unknown | not yet ported |
| `gl/splinenode` ep1 | In the teleport branch, path, t and position are written before the target node is checked; an unknown event id writes uninitialised stack values | unknown | not yet ported |
| `id/flame` ep3 | Loops one band past its 8-slot arrays; with 8 band breaks, `freq[0]` is overwritten with 0 | unknown | not yet ported |
| `gc/collectDll` `func_808003E0` | Passes a word count as a byte count to `heap_realloc`, so the buffer is too small | unknown | not yet ported |
| `gc/dialog/camera` ep7 | Uses an uninitialised table index when `func_800F5D18` returns something other than 0–2 | unknown | not yet ported |
| `gc/sectionDll` ep2/ep4 | No NULL check; an unknown map gives a garbage index or a read from address 4 | unknown | not yet ported |
| `su/expressmorph` `func_808002BC` | Reads `rows[-1]` when no row matches | unknown | not yet ported |
| `core2/vector.c` `func_800B2C1C` | Use after realloc. The function has no caller; it is ported like every function without a caller (porting guide §6.6) | latent (no caller) | not yet ported |
| `ch/factory/robot` `func_80801278` | Always returns 1, so its callers' checks never fail (harmless, but surprising) | reachable (harmless) | not yet ported |
| `core2/1EAAD80.c` `func_800D1F34` | Reading one item counter straight from a save image, the bound check lets an index equal to half the section size through, so it reads the two bytes after the section (and before it for ids below 0x40). Found in a trial translation, not yet checked against the assembly | latent (assumed: a regular section holds all 21 counters, so the last valid index is 20) | not yet ported |

## 2. Cut content

| What | Where | Status |
|---|---|---|
| "Bottles' Revenge" (game mode 1): two-player mode in which player 2 plays the evil spirit of Bottles and takes over enemies near player 1 ([ARCHITECTURE §4.18](ARCHITECTURE.md#418-game-modes-replay-multiplayer-and-the-cut-bottles-revenge)) | `session::bottles_revenge`, a "possessable" interface in `actors::framework::kit` | hidden (as original); planned as playable, low priority (Q-15) |

Cut content is refactored and verified like all other code. Making it reachable
is a deviation and is listed here.

## 3. ROM-dependent values and anti-tamper results

The anti-tamper results the game uses are computed from the ROM with the
original algorithms ([D-11](ARCHITECTURE.md#decision-log),
[R-1.8](RULES.md#1-legal-boundary-the-rom)). A value that is not yet understood
may stay a temporary constant marked `TODO(Q-10)`; each one is listed here until
it is computed.

| Value | Where it is used | Status |
|---|---|---|
| *(none yet)* | | |

## 4. Other deviations

Deviations that do not fit the sections above, for example a raised capacity
([R-4.11](RULES.md#4-rust-code)) or a heap-pressure path of the original that
can no longer be reached on the PC.

| What | Where | Reason | Status |
|---|---|---|---|
| *(none yet)* | | | |

## 5. Subnormal results (B-10)

The console flushes a subnormal float result to zero (FCSR.FS); the PC keeps
it ([VERIFICATION §3](VERIFICATION.md#3-the-mips-runner), B-7). Where a
function's result then differs, the harness finds it with the special values
just above the smallest normal float, and the author decides per module
(ARCHITECTURE B-10). Each such function is listed here until the global
B-10 question is closed.

| Functions | Where | Effect | Reachability | Status |
|---|---|---|---|---|
| `func_800F10B4` (`remap_clamped`), `func_800F1198` (`remap`), `func_800F11E4` (`remap_unchecked`), `func_800F1344` (`remap_clamped_mirrored`) | `bt_core::math::scalar` | With an operand just above 1.2·10⁻³⁸, a difference, quotient or product is subnormal: the console returns 0 (or divides by a flushed zero range and may stop on 0/0), the PC returns a value of about 10⁻³⁸. A caller that tests the result against 0 can branch differently | unknown: `remap_clamped` has more than 200 callers, and a value that decays towards zero can sit just above the smallest normal float | deviation, accepted by the author 2026-11-04 (pilot P1). Tendency: emulate the flush in these functions (or decide B-10 globally) as soon as a module shows a reachable case |
| `func_800F0F9C` (`fraction_of_period`), `func_800F13C4` (`fmod`), `func_800F1214` (`lerp`), `func_800F15F8` (`approach`), `func_800F14FC` (`smoothstep`) | `bt_core::math::scalar` | The same effect for operands just above the smallest normal float; in `fmod` the PC's truncation then traps on a subnormal quotient where the console continues | latent: the callers pass timers, phases, angles, speeds and constants; `smoothstep` has no caller | deviation (pilot P1) |
| `func_800DC178`, `func_800DC264` (`Rng::next_float_in`, `Rng::next_secondary_float_in`) | `bt_core::math::rng` | `lo` just above the smallest normal float with `hi = 0`: the console returns `lo`, the PC another value | latent: the callers pass small constants and 16-bit fields | deviation (RNG port) |
