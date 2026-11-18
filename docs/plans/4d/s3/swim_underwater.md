# Plan: player::states::swim_underwater and 15 submodules (from bs/wim.c, decomp FORK)

## 1. Summary

Banjo and Kazooie under water: idle (DIVE_IDLE 0x2B), paddle (0x2C), fast (0x19),
glide (0x39), hurt (0x7F), spin (0xBF), bounce (DIVE_BOUNCE 0xA2), the dive from the
surface (0x30), drowning (DROWN 0x54), locked (0x78), the plunge from a fall
(0x4C), the drone (0x97), the split-up into Banjo and the torpedo partner (0x157),
the wait after it (0xED) and a pose (0x84). Fifteen states share the dive session
(class 11, `StateClass::DIVE`): the swim physics, the air bar, the swim first person.
Shape: the mapping's modules: the base module holds the session, the modes helper,
the merged exits, the helpers the strokes share and the thin hooks; each state's
submodule holds its hooks and its getter.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | session F2, F3; every hook | the state table (class 11); current state (the plunge keeps the air bar) | 4c-3 `previous_is`/`next_is`, `current`; 4c-4 `enter_swim`, `leave_swim`, `swim_first_person`; `swim_air(1 or 2)`, `party_mode`, expression, roll rate, gravity, terminal velocity, collision mode, offset height, approach rate, `reset_fall_limits` | none | the K&R words are floats (§7) | none | class literal | – | F3's pointer copy |
| C2 | strokes: idle, paddle, fast, glide (F6, F7) | +0x166 (fast) | 4c-4 `steer_swim`, `pitch_swim`, `swim_push(delta)`, `paddle` (T1), `raise_speed`, `set_decay`, `swimming_high`; `wants(TalonTorpedo)`, `button_held(A/B)`, `is_split_up`, breath `set_mode`, sounds, bubbles | none | none | none | the stroke: T1 [O2] | T2 bytes | – |
| C3 | hurt | – | `HitReaction::select(Interrupt::word)`, `horizontal_speed`, `yaw_towards_point`, eyes, marker collision, `make_invulnerable_briefly` | none (bt_core's not reachable) | none | none | – | – | – |
| C4 | spin, bounce | – | 4c-4 `start_spin_out`, `spin_out_step`, `end_spin_out`, `start_knockback`, `play_knockback_animation`, `knockback_done`, `end_knockback`; `bubble_trail_default` | none | the K&R words are floats | none | `spin_out_step` compared with 2 | – | – |
| C5 | dive | +0x164 (T4) | 4b progress `use_ability`, `near_surface`, `splash`, `squawk`, pitch rate | none | the `double` zero (§7) | none | T4 | T2 | – |
| C6 | drown | +0x15C (quick death); step timers 0, 1 | `previous_has(HIDDEN_FROM_ACTORS)`, `party_byte_f9`, S1 `announce_death`, `trigger_death`; `rotate_x_then_y`, `count_up`, `rose_through`, `is_above`, `set_state_camera(10)`, L1 `death::set_height` (80), `play_death_music` | none | none | none | – | T2 | – |
| C7 | locked | – | `face_control_lock_target`, `ControlLocks::top` | none | none | none | – | – | – |
| C8 | plunge | `Player` +0x178 (N3) | `height_above_water`, `previous`, `max_f32`, `remap_clamped`, `abs_f32`, controller, `set_physics_mode(6)` | none | none | none | – | the field +0x178 | – |
| C9 | drone | – | S1's drone hooks, `looks_on_land` | none | none | none | – | – | – |
| C10 | split-up, wait | +0x165, +0x167 | `launch_torpedo_partner`, `set_transformation(Kazooie's)`, `set_duo_state(3)`, `run_script` (T5), `request_regroup`, `swim_first_person_with`, `search_again`, breath `set_sounds_on` | none | the K&R float | none | interrupt codes: 4c-3's constants and N2 | T2 | – |
| C11 | pose; getters | – | `is_stopped`, `paddle` (only when not stopped) | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7).

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T2 | scratch bytes +0x164 to +0x167 (4c-3 T30 words[2]); word +0x15C (drown) | 4c-3 | views `scratch::*`, the bytes through 4c-3's `StateScratch::byte(8..=11)` / `set_byte` (Q-4dS3-5, P1-02) |
| N3 | `Player` +0x178 (an `f32`, only the plunge uses it) | 4c (the `Player` struct) | `plunge_speed` (L1 name, Q-4dS3-9) |
| – | no memory block, no `.bss` | – | – |

## 4. Types

- **T1 [fixed O2]** `SwimStroke { None 0, Glide 1, Paddle 2, Fast 3 }`, the result
  of 4c-4's `paddle` (Q-4dS3-8, P2-90): 4c-4 declares it beside `paddle` and returns
  it; S3 uses it as it comes (no `of`, no decoding).
- **T2 [fixed O1, O3]** scratch views: `dive_phase` +0x164, `partner_launched`
  +0x165, `stroke_ready` +0x166, `hold_split_up` +0x167 (writers store 0 and 1),
  `quick_death` +0x15C (word, 0 or 1 from a `||`).
- **T3 [preferred]** `BubbleBox { low, high }`, consts `RISING` (fast, hurt, drown)
  and `SMALL` (plunge): code literals.
- **T4 [fixed O2]** `dive::DivePhase { Descending 0, Swimming 1 }`.
- **T6 [preferred]** `SurfaceDive { descend_until, raise_speed, decay, swim_until }`:
  the literals of the two dives from the surface (F25).
- **T5 [fixed O14]** `split_up::SPLIT_UP_BUBBLES: ParticleScriptRef`
  (`D_80801F20_bsbswim`), ROM content.
Looked for existing: 4c-3 `decl.rs`, 4c-4 `movement_flight.md` (no stroke type),
4c-5 breath (`set_mode` takes its own type).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/swim_underwater.rs` (submodules inline).

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsbswim` + `func_80800000_bsbanswim` | `set_swim_modes` | helper, merged (identical) | C1 | fixed |
| F2 | `func_80800030_bsbswim` + `_bsbanswim` | `enter_dive_session` | session, merged (identical) | C1 | fixed |
| F3 | `func_80800104_bsbswim` + `_bsbanswim` | `leave_dive_session` | session, merged (identical) | C1 | fixed |
| F4 | `808001A8`, `80801084`, `808017F8`, `80801D30`; `func_808001A8_bsbanswim` | `session_exit` | merged (identical wrappers of F3; idle, dive, plunge, pose; Banjo alone's dive) | C1 | fixed |
| F5 | `808005F4`, `808008CC`, `80800AD0` | `stroke_exit` | merged (identical; paddle, fast, glide) | C2 | fixed |
| F6 | (the first three calls of the stroke updates) | `steer_swim` | helper | C2 | preferred |
| F7 | (the last three tests of the stroke updates) | `stroke_ends(next)` | helper | C2 | preferred |
| F8 | (the bubble block of fast, hurt, drown, plunge) | `spawn_bubbles_above(half_size, box)` | helper | C2, C3, C6, C8 | preferred |
| F25 | (body of `80800F64` and of `func_8080025C_bsbanswim`) | `surface_dive_step(dive: &SurfaceDive)`; T6 `SurfaceDive` with `PAIR` (here) and `BANJO` (banjo_swim) | helper | C5 | preferred |
| F9 | (table entries) | `answer_interrupt_hook`, `answer_interrupt_later_hook`, `drone::interrupt` | thin hooks | – | fixed |
| F10 | `808001C8`, `80800288`, ep 0 | `idle::enter`, `update`, `hook` | hooks, getter | C2 | fixed |
| F11 | `8080039C`, `80800440`, ep 1 | `paddle::…` | | C2 | fixed |
| F12 | `80800634`, `808006DC`, ep 2 | `fast::…` | | C2 | fixed |
| F13 | `8080090C`, `8080097C`, ep 3 | `glide::…` | | C2 | fixed |
| F14 | `80800B10`, `80800C0C`, `80800CE4`, ep 4 | `hurt::enter`, `update`, `exit`, `hook` | | C3 | fixed |
| F15 | `80800D30`, `80800D58`, `80800D98`, ep 5 | `spin::exit`, `enter`, `update`, `hook` | | C4 | fixed |
| F16 | `80800DFC`, `80800E30`, `80800E7C`, ep 6 | `bounce::…` | | C4 | fixed |
| F17 | `80800EC8`, `80800F64`, ep 7 | `dive::enter`, `update`, `hook` | | C5 | fixed |
| F18 | `808010B8`, `808011C0`, `808013C4`, ep 8 | `drown::…` | | C6 | fixed |
| F19 | `80801428`, `808014A0`, `808014F8`, ep 9 | `locked::…` | | C7 | fixed |
| F20 | `80801538`, `808016B8`, ep 10 | `plunge::…` | | C8 | fixed |
| F21 | `8080182C`, `8080186C`, `808018B0`, ep 11 | `drone::…` | | C9 | fixed |
| F22 | `808018EC`, `80801930`, `8080196C`, `808019E0`, ep 12 | `split_up::interrupt`, `exit`, `enter`, `update`, `hook` | | C10 | fixed |
| F23 | `80801ACC`, `80801B84`, `80801C04`, `80801C0C`, ep 13 | `wait::interrupt`, `enter`, `update` (empty), `exit`, `hook` | | C10 | fixed |
| F24 | `80801C64`, `80801CE4`, ep 14 | `pose::enter`, `update`, `hook` | | C11 | fixed |

(ep n = `bsbswim_entrypoint_n`.) Count: 65 originals: 60 planned as their own item,
5 merged inside the TU; F1 to F4 also carry banjo_swim's four identical originals (F4 four into one, F5 three into one), none split, deferred or dropped; F6
to F8 are new helpers. Interrupt arms: hurt, spin, bounce, drown answer later;
split-up and wait their own; drone S1's; the rest the default.

One-line contracts:
- Stroke updates (F10 to F13): F6 first; the stroke and the animation points decide
  the next stroke (idle: when split up, A or B held → `BANJO_DIVE_PADDLE`, no stroke
  test); then F7. Paddle: at its point 0.4625 a released B ends the stroke (A held →
  glide, else idle) after the stroke switch. Fast: glide and paddle only once
  `stroke_ready`.
- Drown update, in order: the downward velocity, timer 1 up, the gasps at 0.2, 0.8,
  1.4, bubbles on even frames, sinking after 1.55, at 1.9 the death camera and timer
  0 (0.5 when `quick_death`, else the death music and 3.5), timer 0 down → the death
  trigger; the state stays.
- Plunge enter: the speed from the height above water (at least 600 after a beak
  bust, previous state 0xF), its animation by `> 80`, the clamped remap to the
  sinking speed stored in N3 and set. Update: while N3 is below 0 it rises by a
  tenth of its size, at least 50.
- Wait interrupt: 0x71 → `hold_split_up`, accepted; the hit codes (4c-3's `HIT`,
  `HIT_FROM_POINT`, `HIT_FROM_MARKER`, `PUSHED_FROM_MARKER`, `THROWN`,
  `HIT_FROM_POINT_UNGUARDED`, `HIT_UNGUARDED`, `HIT_FROM_MARKER_UNGUARDED`, `SHOT`,
  `BITTEN_UNLESS_SHRUGGED`, `SWALLOWED`, `FIRED`, `BUBBLED`) → unless held: the
  regroup request and the default answer; held: nothing; others the default.

## 6. The cut

Files: `actors/player/states/swim_underwater/mod.rs` (F1 to F9) and one file per
submodule (the mapping's fifteen). Repeated blocks → F4, F5 (merged), F6, F7, F8
(O7: each keeps the original order; F8's two boxes are the literals). No function
over 60 lines.

## 7. Idioms

- K&R calls without arguments as the hook's first call (`baanim_getAnimCtrlPtr()`,
  F2(), F3(), `func_8009BD88()`, `_baspin_entrypoint_1()`, `_babounce_entrypoint_3()`,
  `_babounce_entrypoint_9()`, `func_800A0024()`, `_badrone_entrypoint_30()`,
  `_bsdrone_entrypoint_2()`, `func_8009E6EC()`, `baanim_isStopped()`): the player
  stays in `$a0`. Rust passes it [D].
- Float bit patterns passed as words to K&R callees (F2's roll rate and terminal
  velocity, the decay 300/600, the dive's yaw and pitch rates, the spin's and the
  bounce's durations, the bubble trail's size, the transition 0.5): floats in Rust.
- The dive's `raise_speed` gets a `double` zero; its high word lands in the float
  argument's register: zero either way.
- `swim_push` reads the frame delta in the callee; 4c-4 makes it a parameter: the
  hooks pass `time::delta()`.
- The pose update calls `paddle` only when the animation has not stopped (`||`).

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x19, 0x2C, 0x30, 0x39, 0x4C, 0x78, 0x7F, 0x84, 0x97, 0xBF, 0xED, 0x157 | `common.rs` `DIVE_FAST` … `DIVE_SPLIT_UP` (to 4c-3); 0x2B, 0x54, 0xA2 are 4c-3's |
| N2 | interrupt 0x71; trait 4 | `InterruptId::HOLD_SPLIT_UP`, `StateTraits::HIDDEN_FROM_ACTORS` (P, to 4c-3) |
| N3 | `Player` +0x178 | `plunge_speed` (to 4c) |
| N4 | `unk164.bytes[0..3]`, `unk15C` | T2 |
| N5 | foreign states 1, 0x2D, 0x74, 0x81, 0xBB, 0xF | owners' names (S1/S2; 4c-3 `SWIM`, `REST_LISTENING`; S3 `BANJO_DIVE_PADDLE`) |

## 9. For the specification and the adapter

- **Thresholds:** frame masks equal 0; animation points as in §5 (idle none;
  paddle 0.1, 0.2766, 0.4625, 0.4626; fast 0.08, 0.3, 0.4791; glide 0.17, 0.4791,
  0.67; dive 0.2916, 0.58, 0.6; hurt 0.3; split-up 0.21); plunge `> 80` (equal: the
  slow animation), N3 `< 0`, vertical velocity `>= 0`; the remap clamps at 40 and
  1000; drown timer points rising through 0.2, 0.8, 1.4, 1.9, `> 1.55`.
- **Random draws:** none in the module (the sounds' pitch draws are 4c-5's).
- **Stop points:** none.
- **Adapter:** T2 at +0x15C and +0x164 to +0x167 (bytes of the third word);
  N3 at `Player` +0x178.
- **DEVIATIONS [D]:** §7's K&R calls.

## 10. Considered and rejected

- **One module for the TU**: the mapping names fifteen submodules; the base module
  keeps what they share. Rejected.
- **Keeping F4's and F5's wrappers apart** per state: identical bodies (O7 trivially
  kept). Rejected.
- **The bubble block once per box as two helpers**: one helper with the box
  parameter is plainer. Rejected.
- **Decoding 4c-4's `i32` stroke with `SwimStroke::of`** (Q-4dS3-8 (b), the planner's
  assumption): void by P2-90 (4c-4 returns the enum).

## 11. Open questions

- **Q-4dS3-8 (demand on 4c-4, F9 `paddle`).** Return `SwimStroke` (T1) instead of
  `i32`. Options: (a) 4c-4 returns the enum; (b) S3 decodes with `of`.
  Recommendation: (a). Assumption: (b) until 4c-4 answers.
  **Answered (2026-11-18, P2-90):** (a); 4c-4's `paddle` returns `SwimStroke` (a closed
  set, O14), and the (b) decoding with `of` goes (T1, §10).
- **Q-4dS3-9 (demand on 4c, the `Player` struct).** Name +0x178 `plunge_speed`
  (an `f32`; only the plunge reads and writes it). Recommendation: as proposed.
  **Answered (2026-11-18, P4-08):** 4c adds `Player::plunge_speed` under the proposed
  name.
- **Q-4dS3-6** (traits) applies; trait 4 added there.
  **Answered (2026-11-18, P1-06):** trait 2 is `UNDERWATER`; trait 4 stays S3's (P)
  `HIDDEN_FROM_ACTORS` (`swim.md` §11).

## 12. Checks

- [x] The C of all 65 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds §9; no random draw of its own.
- [x] Table pointer: T5 (O14).
- [x] Closed sets: T1, T4 (O2); T2 (O1).
- [x] No `&mut` output.
- [x] No duplicate type (looked in 4c-3, 4c-4, 4c-5).
- [x] One representation per concept.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: F4 to F8; O7 checked.
- [x] Glossary; no placeholder left (L1: +0x164 to +0x167, +0x178 named).
- [x] Initialised data: T5 and the tables named, no values.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions with options and a recommendation.
- [x] Declarations compile.
