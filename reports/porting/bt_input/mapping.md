## Findings: bt_input::mapping (from core2/1E965B0.c)

Ported: 15 of the 16 functions of the TU (the mapping counts 18 with its two
`static` helpers) as methods of `ButtonHistory` in
`crates/bt-input/src/mapping.rs`, every item with its `#[doc(alias)]`. The two
helpers are the field accesses. `func_800BD0BC`, the wrapper that calls the
heap's `defrag` on the block and returns the new address, is not ported
(ARCHITECTURE §5, D-20): nothing moves a Rust value. Nothing is deferred.

Status `ported`, compared in the MIPS runner (decomp `dd255b2`, local build):
`verification/specs/bt_input/mapping.toml`, 7,569 cases, 0 traps, 0
mismatches. The kind `snapshot` is confirmed (a defined state: the history
object and the pad snapshot); the auto-suggested kind was the same.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800BCCF4` | `ButtonHistory::controller_index` | 500 | 0 | 0 |
| `func_800BCCFC` | `pressed_states_ago` | 516 | 0 | 0 |
| `func_800BCD78` | `state_duration` | 520 | 0 | 0 |
| `func_800BCE84` | `is_pressed` | 504 | 0 | 0 |
| `func_800BCEC0` | `frames_since_released` | 504 | 0 | 0 |
| `func_800BCF28` | `frames_since_pressed` | 504 | 0 | 0 |
| `func_800BCF90` | `stick` | 500 | 0 | 0 |
| `func_800BCFC4` | `just_released` | 504 | 0 | 0 |
| `func_800BD030` | `just_pressed` | 504 | 0 | 0 |
| `func_800BD09C` | `free` (heap free recorded) | 500 | 0 | 0 |
| `func_800BD0DC` | `new` (heap alloc recorded) | 507 | 0 | 0 |
| `func_800BD138` | `reset` | 500 | 0 | 0 |
| `func_800BD268` | `set_controller` | 503 | 0 | 0 |
| `func_800BD28C` | `set_mode` | 503 | 0 | 0 |
| `func_800BD2D0` | `update` (the five controller getters run for real) | 500 | 0 | 0 |

How the test is set up: the history is a struct input (header, a ring of up to
4 entries, the stick); the ring length is 2 (all callers) to 4, the ring words
are small so that "counter minus timestamp is 1" comes up, the counter has
specials around 2^31; the update reads hold counters and sticks of the four
pads from two state blocks (as in the controller spec). `new` and `free` use
the served heap. No float arithmetic exists in the module (the stick is
copied), so B-10 does not apply and no `deviations_sec5.md` is written.

### Mutation check

85 deliberate changes of the port (script `scripts/mutate.py`, log
`scripts/mutate_mapping.log`): constants (start counter, no-pad value, mask
width, bit positions), every comparison and boolean of the edge queries,
operand order and sign of the time differences, the ring index arithmetic, the
modulus, the order of the stores in the update, the button order of the hold
counters, each of the four getter ranges, the mode dispatch, the countdown,
the resets, the setters and the stick. 83 caught, 2 survive, both equivalent:
- `new` without its call of `reset`: the Rust constructor already builds the
  zeroed state, and the served heap is zero, so nothing differs (the game's
  heap holds stale bytes, which `reset` clears; Rust has none).
- `slot_back` with `rem_euclid` for `%` and the ring length not added: the
  same for every non-negative sum; the specification keeps `states_ago` where
  the sum cannot go negative, because a negative index is outside the ring.

One gap was closed on the way: the 31-bit mask of `ButtonState::new` was
invisible, because the word `timestamp << 1` drops the top bit by itself. The
adapter now asserts that the timestamp it stores fits 31 bits; the mutation
is caught.

### Findings

- **[Runner limit]** The build has no symbols for `static` functions, and the
  runner treats a TU's code as the functions that have a symbol with a size.
  The two helpers of this TU (the address of a ring entry, of the stick) are
  real functions in front of `func_800BCCF4`, called by most of the module, so
  every such function ended `LeftAllowedCode` at `0x800BCCC0` on the original
  side. The porter first loaded a copy of the build with one extra symbol over
  that range. **Fixed in the runner** (coordinator's review, 2026-11-08):
  `Allow::Tu` now covers the TU's whole `.text` input sections from the
  linker map, `static` functions included, so the test loads the build as it
  is (VERIFICATION §3). Other TUs with non-inlined statics are covered too.
- **[G, latent]** All queries index the ring unchecked (`unk8[button]`,
  and `(unk4 - frames_ago + unk8[button]) % unk4`, which is negative for
  `frames_ago > unk4 + unk8[button]` and then reads before the block); a ring
  of 0 divides by zero. Callers use a ring of 2 and ask for 0 and 1 back. The
  port panics. (DEVIATIONS row.)
- **[G, latent]** Live update with the controller index unset (0xFF) or above
  3 indexes the pad arrays out of range. A new history is idle, and the
  callers set the pad before the mode, so it is unreachable. The port panics.
- **[G, latent]** The timestamp has 31 bits, the counter 32: after 2^31 frames
  (two years at 30 frames per second) stored timestamps fall behind and the
  differences are wrong. Reproduced.
- **[D]** `frames_ago` / `idx` of `func_800BCCFC` and `func_800BCD78` count
  changes (ring entries), not frames. `unkfunc_800BCE84` has fields `unk4`
  (ring length), `unk5` (mode), `unk8` (newest entry per button), `unk16`
  (countdown per button). `func_800BD0DC` stores the `s32` count in a byte
  but allocates for all of it. (DECOMP_NOTES rows.)
- **[Q]** Mode 1 (countdown) is dead code: no caller passes 1 to
  `func_800BD28C` (they pass 2), and nothing writes a non-zero `unk16`.
  Ported and verified anyway. Open question in the TU entry.
- **[Q] Functions without a caller** (decomp `dd255b2`): `func_800BCCFC` (its
  wrapper `bakey_func_8009191C` is never called and discards the value),
  `func_800BCEC0` (wrapper `bakey_releaseCount` never called). `func_800BD138`
  is called only by `func_800BD0DC`. Marked in the doc comments.
- **[Q] Mapping target.** `func_800BD0BC` should move to
  `none::replaced_by_std`; the fragment mechanism cannot change targets, so
  the coordinator splits the `core2/1E965B0.c` target (17 names to
  `bt_input::mapping`, `func_800BD0BC` to `none::replaced_by_std`).
  Coverage passes either way.
- **[E]** The history is an owned value (no heap, D-20); `free` consumes it.
  Buttons are an enum (`ControllerButton`, the order of `ButtonId`), the mode
  an enum (`HistoryMode`, only the values 0, 1, 2 occur), the ring length a
  `u8` (the byte of the object). The queries return `bool` where the original
  returns the 0/1 bit as `s32`, and `u32` where it returns `counter -
  timestamp` as `s32` (same bits). `update` takes `&InputState` and calls the
  controller getters, in the original's order, instead of the global pad
  state. The timestamp mask is `ButtonState::new`.
- **[A]** The oracle draws `newest` as 0 or 1, the pad as 0 to 3, the mode as
  0 to 2 and the ring as 2 to 4 entries; states outside that (a ring index
  beyond the ring, a mode above 2) are not produced by the game and not
  compared. The stick floats are copied through FPU registers; any bit
  pattern is moved unchanged on both sides.
- **[A]** The bit layout of the ring word (timestamp in bits 31..1, pressed
  in bit 0) is confirmed by the oracle (the objects are compared byte for
  byte).
