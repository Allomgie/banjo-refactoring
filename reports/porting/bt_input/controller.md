## Findings: bt_input::controller (from core1/1E2D890.c and the rumble part of core1/1E2F380.c)

Ported: 26 of the 44 functions the mapping assigns to the module, as methods
of `InputState` (21 functions of `core1/1E2D890.c`) and `Rumble` (5 functions
of `core1/1E2F380.c`) in `crates/bt-input/src/controller.rs`. Every item
carries its `#[doc(alias)]`. The music part of `core1/1E2F380.c` belongs to
`bt_audio::music` and is not touched.

Status `ported`, compared in the MIPS runner (2026-11-05, decomp `dd255b2` as
pinned in the runner's build): every function against the original, driven by
`verification/specs/bt_input/controller.toml`. 14,724 cases (27 specification
entries for 26 functions), 0 traps, 0 mismatches. Both TU entries in the
mapping are `in_progress`: the TUs' other functions are deferred or belong to
other modules (porting guide §1, O-8).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_80015D60` | `InputState::normalise_stick_axis` | 568 | 0 | 0 |
| `func_80015D60` (wide integers) | `InputState::normalise_stick_axis` | 527 | 0 | 0 |
| `func_80015E80` | `face_and_c_hold_frames` | 502 | 0 | 0 |
| `func_80015ECC` | `game_pad_face_and_c_hold_frames` | 501 | 0 | 0 |
| `func_80015F0C` | `combo_hold_frames` | 504 | 0 | 0 |
| `func_80015F28` | `shoulder_hold_frames` | 502 | 0 | 0 |
| `func_80015F5C` | `game_pad_shoulder_hold_frames` | 501 | 0 | 0 |
| `func_80015F84` | `start_hold_frames` | 504 | 0 | 0 |
| `func_80015FA0` | `start_hold_frames_when_ready` | 504 | 0 | 0 |
| `func_80015FFC` | `dpad_hold_frames` | 502 | 0 | 0 |
| `func_80016038` | `game_pad_dpad_hold_frames` | 501 | 0 | 0 |
| `func_80016068` | `stick` | 502 | 0 | 0 |
| `func_800167F4` | `controller_error` | 500 | 0 | 0 |
| `func_80016800` | `pad_responding` | 502 | 0 | 0 |
| `func_80016864` | `reset_pads` | 500 | 0 | 0 |
| `func_8001690C` | `set_z_hold_frames` | 504 | 0 | 0 |
| `func_800169A8` | `game_pad` | 500 | 0 | 0 |
| `func_80016B30` | `hold_frames` | 504 | 0 | 0 |
| `func_80016B54` | `shoulder_button_hold_frames` | 506 | 0 | 0 |
| `func_80016B78` | `dpad_button_hold_frames` | 504 | 0 | 0 |
| `func_80016B9C` | `held_buttons` | 506 | 0 | 0 |
| `func_80016BBC` | `pressed_buttons` | 506 | 0 | 0 |
| `func_800183D4` | `Rumble::request_fixed_point` | 524 | 0 | 0 |
| `func_80018704` | `Rumble::start` | 1,000 | 0 | 0 |
| `func_800187B4` | `Rumble::request` | 750 | 0 | 0 |
| `func_800187E8` | `Rumble::force` | 750 | 0 | 0 |
| `func_80018820` | `Rumble::request_constant` | 550 | 0 | 0 |

The oracle test has teeth: 17 deliberate changes of the port (a comparison
turned into `<=`, a swapped source array, a wrong scale, a wrong offset, a
reset that forgets one array, a saturating instead of a wrapping multiply, and
so on; script `claude-workspace/p2/agent/mutate.sh`) were each caught, except
one that is equivalent (`-dead_zone < stick` as `<=` returns the same value at
equality). The narrow stick entry does not catch the saturating multiply
(its products do not overflow); the "wide" entry does. The boundary case
"exactly 0.1 s left" of the rumble replace rule is rare in random data; the
specification repeats its special values so that it comes up (one mismatch
caught by the `<=` change in 1,000 cases).

Not ported, not in the specification:
- **Deferred** (`mapping/deferred.toml`, 18 functions in six entries):
  `func_8001608C` (the per-frame update: waits for the frame timer, the demo
  playback overlay and the two session queries); `func_80016A74` (the stick
  angle: waits for the assembly angle helper `func_80013B70`); `func_80018444`
  (frame time); `func_80018854`, `func_800189A8` (the timed-callback queue);
  `func_800165F0`, `func_8001662C`, `func_800166DC`, `func_80016734`,
  `func_80016810`, `func_80016BDC` (joy thread and SI glue: platform interface
  for pads); `func_80017FC0`, `func_80018028`, `func_80018090`,
  `func_80018108`, `func_8001817C`, `func_800184E8`, `func_80018634` (motor
  access and thread: platform interface for rumble).
- The music part of `core1/1E2F380.c` (`bt_audio::music`) and the SI lock
  functions (`bt_platform::os`).

### Anti-tamper (R-1.8, D-11)

`func_80015D60` builds its stick scale as the float with the bit pattern
`0xE955CCDD - D_8007DB54`. The key is 0xAD090010 on a clean ROM, which gives
`0x3C4CCCCD`, 0.0125 = 1/80.

- **[E]** The Rust `InputState` has the key as a field, `stick_scale_key`,
  and `normalise_stick_axis` computes the scale from it with the original's
  subtraction (wrapping) and `f32::from_bits`. The key is not hard-coded. The
  default is 0, as the BSS starts. A unit test asserts the expected value for
  the supported ROM version (0xAD090010 gives 1/80, R-1.8).
- **[Q] Conflict with the mapping's `rust_notes`**, which say "the stick
  scale must be the constant 1/80". That would drop an anti-tamper result the
  game uses, which R-1.8 and D-11 forbid; the port computes it and the
  constant is what the computation gives for the clean key. The rust_notes
  should be corrected. The same note says the EEPROM-probe kill switch
  (`func_800166DC`: no 16K EEPROM sets the error byte of controller 0 to 8)
  "must be removed". That function is deferred; whoever ports it decides.
  `controller_error` is a field that the port honours (the START query
  returns 0 while it is non-zero).
- **[Q]** Who sets the key. `D_8007DB54` is a 0x1C-byte BSS area
  (`core1bss1_2`); no C or assembly source of the decomp writes it by that
  name (`overlays/gl/reflight.c` reads it, with `^ 0xACC903EE`, 0x01C003FE on a
  clean ROM). It is computed by an anti-tamper routine that reaches it
  otherwise. Until the owner of that routine ports it and sets
  `InputState::stick_scale_key`, the sticks of a fresh state scale with
  `0xE955CCDD`, a huge float, exactly as the original does before the key
  exists. `docs/DEVIATIONS.md` §3 is not changed (no temporary constant).
- **[A/E] Specification.** The key is a scalar `u32` state word with the
  range 1,775,619,294 to 3,906,325,725, which keeps the derived scale a
  positive normal float. The runner would otherwise compare cases the console
  stops on (NaN or subnormal scale: unimplemented operation) and cases whose
  product the console flushes, which the Rust side does not model (B-10). No
  key of the game is outside the range. Special values: the clean key, a
  scale of 1.0 and the two ends. Negative scales only flip the sign and are
  not drawn.

### Findings

- **[G, latent]** `func_80015D60`: `upper == dead_zone` divides by zero
  (IDO's `break 7`; `MIN / -1` would hit `break 6`). The port panics like
  the original stops. The callers pass fixed pairs (7 with 59, 7 with 61;
  `lim` in `overlays/ch/jiggy/gamenew.c` is 7), so unreachable. The runner
  does not compare integer-division traps, so the specification keeps
  `upper` above `dead_zone` (dead zone 0 to 20, upper 21 to 200); the "wide"
  entry uses full-range integers (to reach the wrapping of
  `(stick - dead_zone) * 80`), where a zero divisor needs two equal random
  values and did not occur.
- **[G, unknown]** All getters index their arrays unchecked with `s32`
  arguments: `func_80015E80`, `func_80015F28`, `func_80015F84`,
  `func_80015FA0`, `func_80015FFC`, `func_80016068`, `func_80016800`,
  `func_8001690C`, `func_80016B30`, `func_80016B54`, `func_80016B78`,
  `func_80016B9C`, `func_80016BBC`, `func_80015F0C` (pad), and the rumble
  functions (channel). A pad or channel outside 0 to 3, a button past the
  14th (`func_80016B30`), an index past the second combo counter
  (`func_80015F0C`), and `func_80016B54`/`func_80016B78` past the end of the
  counters read the neighbouring array in the original (the next pad's
  counters, the next array of the BSS) or write it (`func_8001690C`,
  `func_80018704`: a channel past 3 would write into the next object). The
  port panics on every such index (`usize` and bounds-checked arrays). The
  callers pass the controller index (2-bit fields of an actor word,
  `bakey_getControllerIndex`, constants), so in range; `overlays/ch/
  fpsgame.c` passes `func_800F54F0(i)` to `func_80016BBC`, whose range I did
  not trace. The specification keeps every index in range.
- **[D]** `func_80015ECC`: declared `int`, no `return`. The value in `v0` is
  whatever the last copy left; the three callers (`overlays/ch/credits.c`,
  `overlays/gc/zoombox.c`, `overlays/gc/dialog/exec.c`) ignore it. The port
  returns the six counters; the specification does not compare `v0`.
- **[D]** `func_80015ECC`, `func_80015F5C`, `func_80016038`: the pad argument
  (for `func_80016038` an `s32 pad[4]`) is never read; they always answer for
  pad 0 as the game sees it (`D_80079AC0`). The port has no such parameter.
- **[D]** `overlays/su/baddie/joy.c`, `subaddiejoy_entrypoint_6`, `_7`, `_8`
  call `func_80016B30`, `func_80016B54` and `func_80016068` with the pad only:
  the button index (or the `out` pointer of `func_80016068`) and the result
  are carried by the registers of the actor entry point (they are declared
  `void`; the decomp marks them "needed for the match"). The real calls pass
  the entry point's second argument on and return the result. Belongs to the
  port of that overlay.
- **[D]** Aliased views of one array. The hold counters are
  `D_800799E0` (14 words per pad), `D_800799F8` (from the 7th word, stride
  0x38), `D_80079A04` (from the 10th) and `D_80079A14` (a `long long` array
  used with stride 7 to reach the 14th, read as a word through a pointer
  chain); `D_80079AC0` (pad 0 as the game sees it) is reached as a 13-word
  array and as `s32 *` for 14 words, and `D_80079AF4` is its 14th word;
  `D_80079AF8` is a two-field struct and a 16-byte `PadState1608C`, with
  `D_80079AFC` the pressed mask. The two views of `D_800799C0` disagree
  (`[256][2]` in the declaration, four rows used). `D_80079B90[0].errno` and
  `D_80079B93` are one byte. The port has one field per array; the
  specification has one block per array and none for the aliases.
- **[D]** Names: the decomp's rumble fields `unk0`, `unkC`, `unk10`,
  `unk14`, `unk18` are, from `func_8001817C` (which interpolates with
  `remap_clamped(elapsed, 0, duration, start, end)`) and `func_80018704`: pak
  present, duration, elapsed time, start intensity and end intensity. The
  mapping's `open_questions` ("inferred from usage") can be closed for these
  five. `D_80079B93` is the error byte of controller 0 and `D_80079D69` is
  set once the pads have been updated (the START query returns 0 before
  that and while the error byte is set): the other open question of the
  controller TU.
- **[D]** `func_80016B9C`, `func_80016BBC`: K&R definitions whose `u16 mask`
  arrives as a promoted `int`; the function uses the low 16 bits. Ported as
  `u16`.
- **[settled]** The rumble replace threshold `D_80041730` (0.1 s) is ROM
  content (R-1.10): the C declares it as initialised data. R-1.10a covers only
  values that follow from a public standard, and a tuning value is not one, so
  there is no exception to propose. The port reads it from the ROM: it is the
  field `Rumble::replace_threshold`, set by the owner of the ROM data. The
  specification names it as a `[[rom]]` word and the adapter feeds the build's
  value into the Rust state.
- **[done]** R-5.4: `mapping/types.toml` has entries for `InputState`,
  `PadState`, `PadData`, `HoldFrames` (alias), `RumbleChannel` and `Rumble`
  (section "bt_input::controller (ported, P2)"); `types_classify.py --check`
  passes. `PadData` has no `origin`: its original, libultra's `OSContPad`
  (`lib/ultralib/include/PR/os_cont.h`), is outside the `include/` and `src/`
  trees that `types_collect.py` reads, so the check cannot validate an origin
  there; the header path is named in the summary. `mapping/types_local.toml`
  was regenerated by the tool (12 lines changed).
- **[Q]** Hold-counter button names (`button::C_LEFT` and so on) follow the
  standard N64 button bits that the deferred update tests, which I read in the
  C but did not port. They should be checked when `func_8001608C` is ported.
- **[A]** Nothing outside the 26 functions reads or writes the fields in a way
  the model misses: the module doc lists each global; the aliases are in the
  same blocks. The deferred functions (update, joy thread, motor start-up)
  will write the fields; they are not in the model of this port. Check: the
  specification covers exactly the bytes of the blocks, and the runner
  compares every byte of every block after each call, so an unintended write
  by either side shows.
- **[A]** Float traps cannot occur in the ported rumble functions with the
  ranges used (positive normal floats and zero); the default B-10 values (just
  above the smallest normal float) are on for all float inputs of the rumble
  functions and agree: only additions and comparisons of positive floats, no
  intermediate is subnormal.
- **[E]** B-10: no divergence. `func_80016068` switches the B-10 values off
  (`b10 = ...`) because it is a plain copy through FPU registers.
- **[E]** Getters return arrays instead of filling an `out` pointer; unused
  pad arguments are dropped; indices are `usize`; flags that are only tested
  and only written 0 or 1 (`D_80079D69`, `D_80079D6C`, the pak flag
  `D_8007B2D0[n].unk0`) are `bool`. The specification draws them as 0 or 1
  (`PadFlag`, and a pak flag range of 0 to 1), so the round trip through the
  adapter is lossless.
- **[E]** `func_80015D60` and the fixed-point conversion keep the original's
  operation order: the integer arithmetic wraps (`wrapping_*`), the division
  is Rust's `/` (panics where the original stops), the float result is one
  multiplication of the scale by the converted integer; the three
  `value / 524288.0` are computed before the call as in the original.
  `func_80018704` keeps the original's order of tests, short-circuiting
  included (a clippy allow for the negated comparisons, which differ from
  `>=` only for NaN); the dead subtraction after the reset of the elapsed time
  is not ported (no effect).
- **[E]** Verification kind `snapshot` confirmed (R-6.5) for both TU entries,
  and `verification_source = "auto"` removed from both mapping entries.
  Reason: every ported function reads or writes defined global state (hold
  counters, button masks, sticks, the pad flags, the rumble channel table),
  none is pure, and none needs frame-by-frame traces (the per-frame update
  that would is deferred). `callees = "tu"` confirmed: the rumble requests
  call each other inside `core1/1E2F380.c` (`func_800183D4` to `func_800187B4`
  to `func_80018704`, `func_80018820` to `func_800187B4`) and run for real on
  both sides; nothing is stubbed because the ported functions touch no
  hardware.
- **[Q] Functions without a caller** (search of the decomp at `dd255b2`,
  source, headers and assembly): `func_80016038`, `func_8001690C`,
  `func_80016B78`, `func_80016B9C`. Ported and verified, with "No caller in the
  game" in the doc comments (guide §6.6). `func_800183D4` has no direct caller
  but is the callback that the deferred `func_80018854` and `func_800189A8`
  schedule through a function pointer.

### Runner notes

The first run met four runner limits (absolute symbols, 32-bit scalar words,
no range on a scalar word, a lost panic hook after an error). They are fixed
in the runner (commit a818cb0); the specification now uses scalar words for
the byte globals (`bool`, `u8`) and the stick key (`u32` with a range), and a
block of four `RumbleChannel` layouts at `D_8007B2D0` for the rumble table.
The oracle test prints the error of a failing `check` as well; that is now
redundant but harmless.

### Choices to check in the review

- The state design: `InputState` and `Rumble` as plain owned structs with
  `pub` fields, one field per original array; the demo-aware pad 0 copy as
  `game_pad` and `game_pad_hold_frames`.
- The names (all mine; R-5.1): in particular `game_pad` for `D_80079B58`
  ("pad 0 as the game sees it"), `combo_hold_frames` for the L+R+B counters,
  `pad_responding` for the "no response" bit test, and `Rumble::start` /
  `request` / `force` / `request_constant` / `request_fixed_point`.
- The block layouts of the specification (covering the array each global
  starts, no state word for an alias).
- The key range and the repeated special values in the rumble layout.
- Pads and channels are `usize` and panic out of range (the original reads or
  writes the neighbour).
