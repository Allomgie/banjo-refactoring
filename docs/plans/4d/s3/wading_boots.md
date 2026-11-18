# Plan: states::wading_boots (from bs/blongleg.c, decomp FORK)

## 1. Summary

Banjo and Kazooie in the wading boots: the put-on (0x25, 4c-3's `WADING_BOOTS`), the
idle (0x26), the walk (0x27), the jump (0x28), the take-off (0x29), the slide (0x55),
the rest (0x62) and the drone (0x9B). The states share the boots' session (class 8:
the collision's height, the stick's zones, the poses, the rates, flag 3, the model's
facing and the alarm), kept between states of the class. The boots' state timer 2
runs the shoes out; the alarm beeps as it runs down; the take-off follows when it is
done, the plunge (0x4C) when the player reaches water. The put-on and the take-off
hold a sound source in a scratch byte from their enter to their exit.

This module also holds the helpers that Kazooie's boots (`kazooie_wading_boots`)
share: the interface's §6.3 measured the pair as "not near copies" (4 of 23 and 4 of
19 functions over six lines); the full read finds more shared code, which §6.3 leaves
to the group planner ("a shared helper inside a group is the group planner's
finding"). Four functions are the same code (merged, both aliases), the rest update
is the same code (merged), and the idle, walk, jump, slide and drone frames differ
only in the states they go to, the jump's animation and one slide test (helpers with
a profile, T6). The sessions, put-ons, take-offs and the enter hooks of the idle and
walk differ and stay apart. Shape: two session functions, thirteen helpers, Banjo's
hooks, eight getters.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | session F1, F2 (every hook of the class) | the state machine (class 8 of previous/next) | `previous_is`/`next_is`; collision `set_height`; `Stick::set_zone_max`/`reset_zones`; `set_expression`, `set_leg_pose`, `set_long_legs`; pitch and roll rates and ideals; flag 3 set/clear; `set_model_facing`; `new_alarm`/`free_alarm`; state timer 2 cleared; the music zone (4c-6's `set_zone_state`); step timer 4 counted up; W4 | none | F1's zone limits are float bit patterns in words (§7) | none | class a literal | – | – |
| C2 | W1 to W4 (all hooks; Kazooie's too) | state timer 2 (now and before) | `in_water`; `play_voice`; `Stick::zone`/`zone_position`, `lerp`, `set_target_speed`; `alarm_beep`, `StateTimers::is_at` | none | none | none | – | – | W2's `int` without `return` |
| C3 | W5, the put-on F3, F4, F6, the take-off F5, F10 | T1, T2 | the sound source (4c-5/`bt_audio` sfx: allocate, set the sound, the policy, the pitch sweep, play, finish); controller (reset, smooth transition off, direction, index, duration, playback, start); `state_has(previous, TALON_TROT)`; flag 0xE cleared; state timer 2 set from `boots_time`; music zone; `set_modes`; target speed; `play_squawk`; `align_to_floor`/`_scaled` | none | none | none | phase T2 [O5: own word] | T1 byte, T2 | – |
| C4 | W6, W7 (idle, walk) | – | W4, `align_to_floor_scaled`, `step_at_frame`, W2, W3, `wants(EnterFirstPerson)`, `request_drone(Look)`, keys B and A, `StateTimers::clear`/`is_done`, `sliding_on_steep`, `is_stable`, `slower_than`, `target_speed`, W1 | none | none | none | stick zone 0 and above | – | – |
| C5 | W8, W9 (jump) | T3, T4 | controller (reset, index, transition, duration, start, subrange, playback, start; per frame duration, subrange, timer), `set_modes`, `Stick::distance`, `stick_angle_in_view`, `Yaw::ideal`/`set_ideal`, `set_target_yaw`, W3, horizontal and vertical speed, gravity (set, reset), `play_voice`; per frame `Physics::velocity`, `Buttons::released`, `Position::y`, `floor_height`, `remap_clamped`, `refresh_footsteps`, `is_stable`, keys, timers, W1 | none | none | none | phase T3 [O5] | T3, T4 | – |
| C6 | W10, W11 (slide) | step timer 0 | controller, `set_modes`, yaw, speeds, poses, rates, `play_slide_loop`, `StepTimers::set`/`count_down`/`is_zero`; the profile's slide test (T5), `floor_normal`, `yaw_of_xz_vector`, `align_to_floor_scaled`, `Pitch::ideal`, `remap_clamped`, `puff_alternating` | none | none | none | T5 | – | – |
| C7 | rest F13, W12; drone F14, W13; getters F16; thin hooks F15 | – | S1 `enter_rest`, `update_rest`, `leave_rest`, `state_after_rest`, `drone_enter`/`_update`/`_exit`/`_interrupt`; `align_to_floor`; 4c-3 `answer_interrupt`, `answer_interrupt_carrying` | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7). W5 stores the source into T1 before configuring it, as
the originals do (O7: one order in all four callers).

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T1 | scratch byte +0x160 (4c-3 T30 words[1], first byte) | 4c-3 | `boots_sound` (Q-4dS3-5) |
| T2 | scratch word +0x15C in the put-on and the take-off | 4c-3 | `TwoStepPhase` |
| T3 | scratch word +0x15C in the jump | 4c-3 | `JumpPhase` |
| T4 | scratch floats[0], [1] (+0x16C, +0x170) in the jump | 4c-3 | `landing_time`, `landing_height` |

## 4. Types

- **T1 [fixed O3, O14]** `boots_sound` / `set_boots_sound`: the port's
  `bt_audio::sfx::SourceId` (a pool slot, 0 none) over the byte.
- **T2 [fixed O2]** `TwoStepPhase { First, Second }` with `of(u32) -> Option`: the
  put-on's lead-in and main animation, the take-off's two animations.
- **T3 [fixed O2]** `JumpPhase { Rising, Falling, Landing, Recovering }` with `of`.
- **T4 [fixed O3]** `landing_time` (the start 0.14 until the landing, then the
  animation's time then), `landing_height`.
- **T5 [fixed O2]** `SlideTest { Slipping, SlidingOnSteep }`: Banjo's slide goes on
  while 4c-2's C36 holds, Kazooie's while C31 holds.
- **T6 [preferred]** `BootsProfile { idle, walk, jump, take_off, slide, in_water,
  jump_animation, slide_test }`, consts `BANJO`, `KAZOOIE` (code literals).
- **T7 [preferred]** `BootsSound { from, to, rate }`, consts `PUT_ON`, `TAKE_OFF`:
  the pitch sweep's three values (code literals).
Looked for existing: 4c-3 `decl.rs` (state timer 2 `WADING_BOOTS`, class 8), 4c-6
shoes.md (the timer's length, the music zone), `bt_audio::sfx::SourceId` (used; the
4d interface's §12 names it).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/wading_boots.rs`. Hooks as fly.md §5.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| W1 | `func_80800000_bsblongleg`, `_bskazstilt` | `in_water -> bool` | helper; merged | C2 | fixed |
| W2 | `func_80800020_bsblongleg`, `_bskazstilt` | `play_footstep(high)` | helper; merged | C2 | fixed |
| W3 | `func_80800064_bsblongleg`, `_bskazstilt` | `set_walk_speed` | helper; merged | C2 | fixed |
| W4 | `func_808000C8_bsblongleg`, `_bskazstilt` | `tick_alarm` | helper; merged | C2 | fixed |
| W5 | (four enters' first lines) | `open_boots_sound(&BootsSound)` | helper | C3 | preferred |
| W6 | (bodies of `bsblongleg_entrypoint_5`, `bskazstilt_entrypoint_5`) | `idle_step(&BootsProfile)` | helper | C4 | preferred |
| W7 | (bodies of the two `_9`) | `walk_step(profile)` | helper | C4 | preferred |
| W8 | (bodies of the two `_16`) | `begin_jump(profile)` | helper | C5 | preferred |
| W9 | (bodies of the two `_17`) | `jump_step(profile)` | helper | C5 | preferred |
| W10 | (bodies of the two `_20` without the session) | `begin_slide(profile)` | helper | C6 | preferred |
| W11 | (bodies of the two `_21`) | `slide_step(profile)` | helper | C6 | preferred |
| W12 | `bsblongleg_entrypoint_26`, `bskazstilt_entrypoint_26` | `rest_update` | hook; merged (the same code) | C7 | fixed |
| W13 | (bodies of the two `_29`) | `drone_step(profile)` | helper | C7 | preferred |
| F1 | `func_8080013C_bsblongleg` | `enter_session` | session | C1 | fixed |
| F2 | `func_80800204_bsblongleg` | `leave_session` | session | C1 | fixed |
| F3 | `func_808002D8_bsblongleg` | `begin_put_on` | helper | C3 | fixed |
| F4 | `func_80800378_bsblongleg` | `begin_put_on_lead_in` | helper | C3 | fixed |
| F5 | `func_80800994`, `func_80800A18` | `begin_take_off`, `begin_take_off_end` | helpers | C3 | fixed |
| F6 | `_0`, `_1`, `_2` | `put_on_enter`, `put_on_update`, `put_on_exit` | hooks | C3 | fixed |
| F7 | `_6`, `_10`, `_22` | `boots_exit` | hook; merged (the same K&R wrapper of F2) | C1 | fixed |
| F8 | `_4`, `_5` | `idle_enter`, `idle_update` (W6) | hooks | C4 | fixed |
| F9 | `_8`, `_9` | `walk_enter`, `walk_update` (W7) | hooks | C4 | fixed |
| F10 | `_12`, `_13`, `_14` | `take_off_enter`, `take_off_update`, `take_off_exit` | hooks | C3 | fixed |
| F11 | `_16`, `_17`, `_18` | `jump_enter` (W8), `jump_update` (W9), `jump_exit` | hooks | C5 | fixed |
| F12 | `_20`, `_21` | `slide_enter` (W10, then F1), `slide_update` (W11) | hooks | C6 | fixed |
| F13 | `_24`, `_25` | `rest_exit`, `rest_enter` | hooks | C7 | fixed |
| F14 | `_28`, `_29`, `_30` | `drone_enter`, `drone_update` (W13), `drone_exit` | hooks | C7 | fixed |
| F15 | (table entries) | `answer_interrupt_carrying_hook`, `answer_interrupt_hook`, `drone_interrupt` | thin hooks | C7 | fixed |
| F16 | `_3`, `_7`, `_11`, `_15`, `_19`, `_23`, `_27`, `_31` | `put_on_hook`, `idle_hook`, `walk_hook`, `take_off_hook`, `jump_hook`, `slide_hook`, `rest_hook`, `drone_hook` | getters | C7 | fixed |

(`_N` is `bsblongleg_entrypoint_N`.)

Count: 42 originals of `bs/blongleg.c`: 2 merged inside the TU (F7), 40 planned
here; none split, deferred or dropped. Five of Kazooie's originals are merged into
W1 to W4 and W12 (counted in kazooie_wading_boots.md). New helpers: W5 to W11, W13.
Interrupt arms: the carrying answer for the put-on, idle, walk, take-off and slide;
the default answer for the jump and the rest; S1's for the drone.

One-line contracts:
- F6 enter, in order: W5 (`PUT_ON`), flag 0xE cleared, F3 when the previous state
  has `TALON_TROT`, else F4; the modes, target speed 0, F1, the squawk. Update: W4,
  the floor alignment; T2 `First` and stopped: F3; `Second` and stopped: the idle.
  Exit: F2, then the source finished.
- F3: the main animation, state timer 2 set to the boots' time, the music zone 2,
  the source played, T2 `Second`. F4: the lead-in, T2 `First`.
- F10 enter: F5's first animation (its direction set to 0), the update and turn modes,
  target speed 0, W5 (`TAKE_OFF`). Update: the floor alignment; `First`: the source
  played at its point, at the end F5's second animation; `Second`: at the end the
  pair's walk (state 1); in water the plunge. Exit: the source finished, then F2.
- W6, in order (the last that holds wins): W4, the alignment; first person (the
  drone's look); B clears state timer 2 (no state); a stick zone above 0 (walk);
  sliding on a steep floor (slide); A while stable (jump); the timer done (take-off);
  in water (the profile's water state).
- W7: as W6 with two footsteps' dust and two footsteps' sounds, W3, B only when the
  target speed is 0, the idle when zone 0 and slower than 1.
- W8: T4 set to the start, the jump's animation (subrange, transition), the modes,
  the yaw from the stick when it is out of the centre, W3, the speeds, gravity, the
  voice, T3 `Rising`.
- W9: W4, W3, the velocity; A released while rising resets the gravity; the height
  above the floor; T3: `Rising` shortens near the top and goes on at the end;
  `Falling` records T4 below a height; `Landing` drives the animation's timer from
  the height, then at stable the footsteps and `Recovering`; `Recovering` ends in
  the idle, A (jump), the timer (take-off); water last.
- W11: W4, the slide loop, step timer 0 down; while the profile's test holds the
  floor's direction, alignment, speed from the pitch, yaw, dust; else the idle; timer
  0 zero with A (jump); water last.
- W13: W4, S1's drone update; the take-off when the timer is done.

## 6. The cut

Two files: `actors/player/states/wading_boots.rs` (W1 to W13, T1 to T7, Banjo's
hooks F1 to F16) and Kazooie's (kazooie_wading_boots.md). The longest function is
W9 (about 65 lines in the original; its four phases stay in one function under 80
lines, the phases' bodies short).

## 7. Idioms

- K&R definitions: F1, F2, W4 and F5's first are defined with an untyped
  `player`; the hooks call F2, W4, F5, F1, `reset_gravity`, `leave_rest`,
  `drone_exit` and `baanim_getAnimCtrlPtr` without arguments as their first call, so
  the player is still in `$a0`. Rust passes the player [D].
- F1's two zone limits and the walk enter's speed-scale values are float bit
  patterns in words (the local prototype declares `int`); the callees read floats.
- W2, the idle enter, the take-off enter and exit, the drone update and the getters
  are declared `int` without `return`; no caller reads a result: `()`.
- The hooks' `player` is typed `u8 *`, `s32` or `Actor *` in places: the same
  pointer.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x26, 0x27, 0x28, 0x29, 0x55, 0x62, 0x9B | `WADING_BOOTS_IDLE`, `_WALK`, `_JUMP`, `_TAKE_OFF`, `_SLIDE`, `_REST`, `_DRONE` (`common.rs`); 0x25 is 4c-3's `WADING_BOOTS` |
| N2 | foreign 1, 0x4C | the pair's walk (S1), `DIVE_PLUNGE` (swim_underwater) |
| N3 | flags 3, 0xE | `HAZARD_FLOOR_SAFE` (P), `TOUCHING_WADING_BOOTS` (`common.rs`, to 4c-2; Q-4dS3-2) |
| N4 | trait 0x40; state timer 2; class 8 | 4c-3's `TALON_TROT`, `PlayerStateTimerId::WADING_BOOTS`, `StateClass::WADING_BOOTS` |
| N5 | `func_8008E148` | 4c's `Player::slip_requested` (Q-4dS3-11) |
| N6 | `unk15C`, `unk160` byte, `unk16C`, `unk170` | T2/T3, `boots_sound`, `landing_time`, `landing_height` |

## 9. For the specification and the adapter

- **Thresholds:** state timer 2 at 0.01 (the alarm's end sound); stick zone above 0
  and equal 0; `slower_than(1)`; target speed equal 0; the jump: vertical speed
  above 0 (gravity reset), below 100 or height below 10 (shortened), animation time
  above 0.4 with height below 70 (landing); animation points 0.2781, 0.7781
  (footsteps), 0.47, 0.97 (dust), 0.68 (the take-off's sound); the stick's distance
  not 0.
- **Random draws:** none of their own (the voices' pitch is 4c-5's).
- **Stop points:** none.
- **Adapter:** T1 (byte), T2/T3 (word), T4 (floats).
- **DEVIATIONS [D]:** the K&R calls of §7.

## 10. Considered and rejected

- **One parameterised module for both TUs**: the sessions differ (Kazooie's saves
  and sets the collision's bone, radius and height and pushes the stick's zones;
  Banjo's sets a flag and the model's facing), the put-on and take-off differ in
  phases, and the walk and idle enters in their animation calls. Rejected; the
  shared frames are helpers.
- **Following §6.3 literally (no shared helper)**: about 200 lines of the same
  code in two places would drift; §6.3 leaves helpers inside a group to the
  planner. Rejected.
- **Evaluating the slide test in the hook and passing a `bool`**: the test runs
  after the alarm, the slide sound and the timer's step in the original; T5 keeps it
  in place. Rejected.

## 11. Open questions

- **Q-4dS3-11 (demand on 4c, a name).** 4c's interface names `func_8008E148`
  `Player::slip_requested`; its contract (state timer 5 running, or the
  slip value at 1) is a slide test, and Banjo's boots slide goes on while it holds.
  Options: (a) rename it (proposed `slipping`) in 4c's interface; (b) keep the name.
  Recommendation: (a) (P). Assumption: the function as it is, under either name.
  **Answered (2026-11-18, P1-07):** renamed, but to `slip_requested` (S2's proposal),
  against this plan's `slipping`; S3 calls `Player::slip_requested` (N5).

Q-4dS3-2 also asks 4c-2 for the names of flags 3 and 0xE (N3; P1-05: 4c-2 declares them
with S3's (P) names). Q-4dS3-5 applies to T1 (P1-02: the byte through 4c-3's
`StateScratch::byte(4)` / `set_byte`).

## 12. Checks

- [x] The C of all 42 functions read in full; each once in §5 (alias check: every
  one of the group's 368 functions has exactly one `doc(alias)`).
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds §9; no draws.
- [x] No table pointer of its own.
- [x] Closed sets: T2, T3 (O2, O5), T5 (O2).
- [x] No `&mut` output.
- [x] No duplicate type (4c-3's timer and class names used).
- [x] One representation per concept.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: W1 to W13, F7; O7 checked (the shared frames' order is the
  same in both TUs; the slide's session placed by the hooks).
- [x] Glossary; no placeholder name.
- [x] No initialised data of its own besides the getters' tables.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions with options and a recommendation.
- [x] Declarations compile.
