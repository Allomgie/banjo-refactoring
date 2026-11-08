## Findings: bt_input::controller (from core1/1E2D890.c and the rumble part of core1/1E2F380.c)

Ported: 26 of the 44 functions the mapping assigns to the module, as methods
of `InputState` (21 functions of `core1/1E2D890.c`) and `Rumble` (5 functions
of `core1/1E2F380.c`) in `crates/bt-input/src/controller.rs`. Every item
carries its `#[doc(alias)]`. The music part of `core1/1E2F380.c` belongs to
`bt_audio::music` and is not touched.

First round: status `ported`, compared in the MIPS runner (2026-11-05, decomp `dd255b2` as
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

Not ported, not in the first specification: the 18 functions that the first
round deferred. The second round, at the end of this report ("Second round"),
ports or accounts for all of them. The music part of `core1/1E2F380.c`
(`bt_audio::music`) and the SI lock functions (`bt_platform::os`) are not part
of the module.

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

## Second round: the rest of the module (wave 1b)

The 18 functions that the first round deferred: 11 are ported (10 compared
against the original in the runner, one checked by unit tests only) and 7 are
OS glue that the platform replaces. Together with the first round the module
accounts for all 44 functions: 37 ported, 7 replaced. Changes to the first
round: the new fields `raw_pads` (`InputState`), `motor_ready`, `motor_on`
(`RumbleChannel`) and `motor_ticks` (`Rumble`), the descriptions of
`game_pad` and its counters (see the first finding), and the specification
(two fields of `RumbleChannel`, one more special value of the combo counters,
the state words and layouts the new entries need). No existing function or
test of the first round changed; its 27 entries run as before (0 mismatches).

Files: `crates/bt-input/src/controller.rs` (module doc, code, unit tests),
`verification/specs/bt_input/controller.toml`, this report; in the runner repo
`port_tests/src/controller.rs`, the new `port_tests/src/controller/queue.rs`
and `port_tests/tests/controller.rs` (installs the trig tables).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_8001608C` | `InputState::update` | 500 | 0 | 0 |
| `func_800165F0` | `InputState::read_pads` | 500 | 0 | 0 |
| `func_80016A74` | `InputState::stick_direction` | 508 | 0 | 0 |
| `func_80016BDC` | `polled_pad_count` | 504 | 0 | 0 |
| `func_80018444` | `Rumble::advance_elapsed` | 500 | 0 | 0 |
| `func_80017FC0` | `Rumble::start_motor` | 502 | 0 | 0 |
| `func_80018028` | `Rumble::stop_motor` | 502 | 0 | 0 |
| `func_80018634` | `Rumble::stop_all` | 500 | 0 | 0 |
| `func_80018854` | `Rumble::schedule_envelope` | 45,500 | 6,982 | 0 |
| `func_800189A8` | `Rumble::schedule_curve` | 620 | 9 | 0 |
| `func_8001817C` | `Rumble::motor_tick` | unit tests only | | |

All 37 entries of the specification: 64,860 cases, 6,991 traps (the
original's float-to-int trap, reproduced as a panic), 0 mismatches. The traps
are the cases of the envelopes with the value 5000 (times 2^19 is beyond the
`i32` range); the stages queued before the trap are queued on both sides and
compared. With the B-10 values on, `Rumble::schedule_curve` differs in 21 of
2,000 cases (a product of a time just above the smallest normal float with a
scale below 1 is subnormal); they are off for that entry, with the reason in
the specification, and the row is in `deviations_sec5.md`.

The port repo's unit tests: 59 in `bt_input` (30 before): the readings and the
update (counters of every button, edges, combos, wrap, the real pad against
the demo pad, the random draw, the session), the motor decision (periods,
fades, gating, wrap, trap), and the envelopes with the real timed queue.

### What was decided per function (porting guide 6.6, ARCHITECTURE 5, D-19)

| Function | Decision | Reason |
|---|---|---|
| `func_8001608C` | ported, `InputState::update` | game logic; the OS calls (thread priority) are dropped, the demo, frame time, random draw and session queries are explicit |
| `func_800165F0` | ported, `InputState::read_pads` | the platform's snapshot enters here; it keeps libultra's rule (a pad that did not answer keeps its buttons and stick; nothing is read while controller 0 has an error). Compared with the original, which runs `osContGetReadData` for real on the PIF buffer |
| `func_8001662C`, `func_800166DC`, `func_80016734` | replaced by the platform | the joy thread's loop, its entry and the start-up (`osContInit`, queues, thread). `func_800166DC` also calls `func_80016864` (`reset_pads`, ported) and holds the EEPROM kill switch: the platform start-up calls `reset_pads` once |
| `func_80016810` | replaced by the platform | the scheduler's start of the next pad read (`osContStartReadData`) on its controller timer event. The platform reads once per frame |
| `func_80016A74` | ported, `InputState::stick_direction` | game logic on the normalised stick |
| `func_80016BDC` | ported, `polled_pad_count` | game code calls it (`overlays/ch/gameselect.c`, four calls); it keeps its name and returns the pad count the platform must poll |
| `func_80017FC0`, `func_80018028` | ported, `Rumble::start_motor`, `stop_motor` | they return the command (`MotorCommand`) for a motor that answers; the SI lock and `__osMotorAccess` are the platform's |
| `func_80018634` | ported, `Rumble::stop_all` | game code calls it (`overlays/gc/newpause.c`, `overlays/gc/sectionDll.c`, and the scheduler on the pre-NMI event); it returns a stop command per channel whose motor answers |
| `func_8001817C` | ported, `Rumble::motor_tick` | the loop body without the waiting; the decision of when a motor is on is game logic (the duty cycle of the effect). The thread, the message queue and the retries are the platform's |
| `func_80018090`, `func_80018108`, `func_800184E8` | replaced by the platform | pak and motor start-up, the retry every 60th tick, and the pak search every 16th tick: hardware detection. The platform sets `pak_present` and `motor_ready` |
| `func_80018444`, `func_80018854`, `func_800189A8` | ported | game logic |

### The rumble queue check (w2's request)

`bt_core::time` asked whether `TimedQueue::advance` with `pop_due` fits the
rumble envelope callers. It does, with one small addition on this side.

- The callers are `overlays/ba/motor.c` (`func_80018854`, four stages) and
  `overlays/ch/masterjiggy.c` (`func_800189A8`, curves of 7 and 2 points). Both
  only put calls into the queue; the main loop runs them. The envelopes queue
  `TimedCall::FourArgs` with the callback of `func_800183D4`, and the callback
  needs the rumble state.
- The run loop `if queue.advance(delta) { while let Some(call) = queue.pop_due()
  { call.run(&mut game) } }` works for these callbacks, because a callback does
  not touch the queue: `Game` owns the queue and the `Rumble`, `pop_due` has
  taken the call out before it runs, so the borrow of `&mut game` is free. The
  unit test `the_stages_of_an_envelope_play_one_after_the_other` runs it: with
  the effect clock (`advance_elapsed`) and the queue advancing by the same time
  step, each stage replaces the one before it (it has less than 0.1 s left when
  the next is due) and the release ends at intensity 0. `TimedQueue::run_due`
  would work as well for a context that does not contain the queue.
- The addition: the callback `run_scheduled_request::<C>` is generic over a
  context `C: HasRumble`, and the envelopes take the queue as `impl
  RequestQueue` (one method, `schedule_request(delay, [u32; 4])`), implemented
  here for `TimedQueue<C>`. The trait exists so that the oracle test can see
  each scheduling call in order (the adapter lays the queue out in the
  original's vector bytes after every call); production code passes its
  `TimedQueue`.
- No change to `bt_core::time` is needed. Two things the owner of the frame
  must keep: the order in the main loop of the effect clock
  (`Rumble::advance_elapsed`) and the queue run is the original's
  (`bt_game::session`), and `Rumble` and the queue must be fields of the same
  context (disjoint field borrows: `game.rumble.schedule_envelope(&mut
  game.queue, ..)`).
- A stub of `func_800C9EAC` could not be used for the oracle: the runner logs
  at most four arguments of a stub, and two of the four words are on the stack.
  The queue runs for real on both sides instead.

### Findings (second round)

- **[D/E] `game_pad` is the real pad 0.** `func_8001608C` copies
  `D_80079B40[0]` to `D_80079B58` before the demo playback overwrites
  `D_80079B40[0]`. The first round called `game_pad` "pad 0 as the game sees
  it, after demo playback" (module doc, field docs, `mapping/types.toml`),
  which is the opposite. The getters and their ports were right; the
  descriptions are corrected in the module doc and the docs of the fields and
  methods. `mapping/types.toml` still has the old text (a fragment cannot edit
  it): see the list in `integration/types.toml`. Row in `decomp_notes.md`.
- **[D] `func_80016810` has a caller**, which the dossier and the caller
  tables miss: the scheduler (`core1/1E2B840.c`) calls it under the macro name
  `pfsManager_getStartReadData`. (The "no caller" claims of the first round
  were searched again for macros: they hold.) Row in `decomp_notes.md`.
- **[D]** `func_80018108` calls `func_80016800()` without its argument; the
  channel is still in `$a0`. `D_8007B4E0` is a `static` counter inside
  `func_8001817C` and, elsewhere, the end pointer of the channel table (one
  address, two meanings). `func_8001817C` is declared `s32 (OSMesg)` but is a
  thread entry that never returns. `overlays/ba/motor.c` declares
  `func_80018854` with `s32` for float parameters. `func_80016BDC` has no
  `return`. Rows in `decomp_notes.md`.
- **[G, reachable, harmless]** `func_80018634` (stop all, on pause) leaves the
  motor-on flag set, and the motor thread only switches a motor when the flag
  changes: a steady effect stays silent after a pause until it ends. Found by
  reading, not observed. Reproduced. Row in `deviations.md`.
- **[G, unknown]** While a special sequence is active the motor thread updates
  the flag but never switches a motor; a motor that is on when the effect ends
  in the sequence stays on. Reproduced. Row in `deviations.md`.
- **[E] Anti-tamper kill switch dropped (D-21).** The joy thread's entry
  (`func_800166DC`) sets the error byte of controller 0 to 8 if
  `osEepromProbe` reports less than 16 Kbit, which stops every pad read. The
  check does not run in the port; `controller_error` is what the platform
  reports for port 1. Listed in the module doc and as a row for DEVIATIONS
  section 3 (`deviations_sec3.md`; the integration script has no target for
  it, apply it by hand). The first round's [Q] (who removes the kill switch) is
  answered by this.
- **[E] The platform interface.** `read_pads`, `polled_pad_count` and the
  `MotorCommand`s are the contract with `bt_platform` (module doc, "Platform
  interface"): readings in (a slice of `PadData` for the polled pads, with the
  error code `(status & 0xC0) >> 4` of libultra), commands out, `pak_present`
  and `motor_ready` set by the platform, `controller_error` set from the
  status of port 1, `reset_pads` called once at start-up.
- **[E] The session interface.** `func_800A9CAC` and `func_800A9CDC` are in
  `core2/1E831D0.c` (`bt_game::session`), above `bt_input`. They are the two
  methods of the trait `DemoSession`; the oracle test stubs them (R-7.4, an
  architecture interface). `bt_game::session` implements the trait; the
  earlier open question (an upward call from `bt_input`) is answered this way,
  and it follows the pattern of `DemoAssets` in `bt_input::playback`. Flagged
  for the author, see the decisions.
- **[E] The queue and the callbacks.** See the queue check above. The point
  list of `func_800189A8` is a slice of `RumblePoint` (the original's pointer
  and `s16` count): a count below 2 queues nothing in both; a count larger
  than the array is not representable. The conversions to fixed point are
  `truncate_to_i32`.
- **[E] No thread priority.** The update's `osGetThreadPri`/`osSetThreadPri`
  pair is dropped (no joy thread); the oracle test replays the two calls on
  the Rust side so the stub log matches.
- **[E] The random draw.** The update draws one number from the primary stream
  per frame and discards it (`func_800DC0C0`); the port does too, from the
  `Rng` it is given. Without it the stream would run one number behind per
  frame (R-4.7). A unit test and the oracle (the seed is a state word) check
  it.
- **[A]** `Rumble::motor_tick` is not compared with the original:
  `func_8001817C` is an endless loop on `osRecvMesg` and cannot be called in
  the runner. It is checked by unit tests against the decision as I read it in
  the C (period, fade, gating, wrap, trap). To close the gap, the runner would
  need a way to end a call at a stub (for example a stub that stops the run
  after n calls) so that one loop pass can be compared. `start_motor` and
  `stop_motor`, which it calls, are compared.
- **[A]** The motor and pak detection that the platform does
  (`func_80018090`, `func_80018108`, `func_800184E8`) happens, in the
  original, at fixed ticks inside the same loop, before the decision of a
  tick; in the port it happens whenever the platform likes. A start command can
  thus come one tick earlier or later than in the original. Not observable
  through the logic of the module; observable only in the rumble's timing on
  the hardware.
- **[A]** The adapter's model of `core2/vector.c` for the envelopes (create
  with room for 8, push back, shift up, write the entry) is a reduced copy of
  the adapter of `bt_core::time`; it assumes an empty queue at the start and
  at most five entries (no growth). The queue's own behaviour with entries and
  growth is compared in the `bt_core::time` oracle. The generator can only
  draw a NULL vector.
- **[A]** The adapter replays the platform's calls (SI lock, `osMotorInit`,
  `__osMotorAccess`, `osContSetCh`, the thread priority) with the arguments
  the original has; it checks which channels the port picks, the kind of the
  command (the access flag is taken from it) and the other writes, not the
  platform. `D_8007AF0C` (the message queue passed to `osMotorInit`) is NULL
  in the image, and the stub log shows it as 0.
- **[A]** `polled_pad_count`: the range is 0 to 4 (the callers pass 1, 2, 4 and
  the result of `_gcstatusDll_entrypoint_10`); whether IDO narrows a larger
  argument before the call is not tested.
- **[Q]** Mapping: the seven replaced functions should move to a platform
  target (`bt_platform::os`, or a `none::` module for "replaced by the
  platform"); a fragment cannot change targets. `deferred.toml` keeps two
  entries for them (transitional, see `integration/deferred.toml`) so that
  closing the wave does not pass over them.
- **[Q]** `mapping/types.toml`: the new fields and the corrected `game_pad`
  text (list in `integration/types.toml`).
- **[Q]** Whether `bt_platform` takes the `MotorCommand` array of `motor_tick`
  as it is or wants a callback per motor.
- **[B-10]** `func_800189A8`: row in `deviations_sec5.md` (unreachable).
  `func_80018854`: no divergence found with the values on (the sums of
  durations are not subnormal). `InputState::update` and `stick_direction`:
  none (the sticks come from 8-bit integers times a normal scale; the stick
  values of the state range are normal floats or zero).
- **[done]** Functions without a caller: none new.

### Mutation check (second round)

121 deliberate changes of the new code, one at a time (script
`scripts/mutate.py` of the worker directory; every comparison, constant,
sign, operand order, index, mask, write and order of the update, `read_pads`,
the stick direction, the effect clock, the motor commands, the motor tick and
both envelopes), each run against the unit tests and, when those passed, the
oracle test. 119 were caught, 2 survived, both equivalent:

- `motor_tick`: `period < 1` instead of `period < 2`: a period of 1 gives `tick % 1 == 0`,
  which is always on, the same as the short branch.
- `motor_tick`: `period != 1` instead of `period != 0` in the short branch: a period of 0
  needs an intensity above 1, where `0 < intensity` holds anyway.

The unit tests alone caught 84 (those runs did not need the oracle); the oracle
caught the 35 others, among them every mutation of the stick direction, the
read, the envelopes and the curve that the unit tests do not cover (the
stick direction needs the game's sine tables; the envelopes' words and delays
are compared byte for byte in the vector). Two gaps were real and are closed:
the first run of the check showed that the adapter chose the access flag of a
motor command itself, so a start/stop mix-up passed (now taken from the
command, and stop-all asserts a stop), and that the combo counters never met
`i32::MAX` in the random data (special value added; a unit test for the wrap).
`Rumble::motor_tick` (the only function without an oracle entry) was mutated 22
times and is covered by the unit tests alone.
Closed by this round: the first round's [Q] about the hold-counter masks
(`HOLD_MASKS` is compared with the original by the update entry and by a unit
test per button).

### Decisions to check

- The `DemoSession` trait for the two session queries (named
  `sequence_active`, `recorded_input_ended`), and where it lives
  (`bt_input::controller`).
- The seven replaced functions and the mapping move (see the table above): in
  particular `func_800165F0` as `read_pads` (kept because its rule is
  game-visible: stale buttons of a pad that did not answer, and the gate on
  controller 0), and `func_80016BDC` as `polled_pad_count`.
- `MotorCommand` and the platform contract; `motor_ready` and `pak_present`
  set by the platform.
- `Rumble::motor_tick` takes `sequence_active: bool` (the original's
  `func_800A9CAC` call) instead of the trait.
- The envelopes take `impl RequestQueue` (not `&mut TimedQueue<C>`), and the
  names `schedule_envelope` (attack, decay, sustain, release) and
  `schedule_curve` (`RumblePoint`).
- `InputState::update` takes the demo, session, frame time and random state as
  arguments (not owned by `InputState`).
- The correction of `game_pad`.

### Open questions

- When is the stick-scale key `stick_scale_key` set (first round, still open)?
- Which module owns the call order of the frame: `read_pads`, `update`,
  `advance_elapsed`, the queue run, `motor_tick` per retrace
  (`bt_game::session` and `bt_platform`)?
