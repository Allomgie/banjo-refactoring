# Plan: player::states::kazooie::glide (from bs/kaz/glide.c, decomp FORK)

## 1. Summary

Kazooie's glide when she is alone: the glide (0xBE), the knock-back while gliding
(0x15B), the feathery flap (0x15C), the locked glide (0x18D) and the drone (0x18E).
The glide states share a session keyed on the state trait `KAZOOIE_GLIDE` (4c-3,
Q-4c3-8) instead of a class; each session start and end also enters and leaves
"Kazooie alone" (S4's `enter_kazooie_state`/`leave_kazooie_state`). The flight
physics are 4c-4's. The feathery flap is outside the session. One module of hooks,
two session functions, five getters.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | session F1, F2; every session hook | the state table (trait of next/previous); flags `HAS_FLAPPED`, `HAS_PECKED` cleared | 4c-3 `next_has`/`previous_has`; S4 `enter_kazooie_state`/`leave_kazooie_state`; 4c-4 `start_flight`, `set_fast`, `stop_wing_sound`; pose rates, physics, collision, 4b `force_camera(0x17)`, `clear_forced_camera` | none | none | none | trait a literal | – | – |
| C2 | interrupts F3, F4 | reply; state | `StateMachine::interrupt`, 4c-3 `set_hit_origin(HitOrigin of 1)`, `set_state`, `set_reply`, `answer_interrupt` | none | none | none | code `PUSHED_FROM_POINT` (4c-3); the origin a literal [O5] | – | – |
| C3 | glide F6 | +0x15C, +0x15D (T1); step timer 0 | 4c-4 `steer_flight`, `pitch_by_stick`, `update_wing_sound`, `flight_physics`; `about_to_land(40)`, `wants(FeatheryFlap)`, `wants(WingWhack)`, `button_released(Z)`, `height_above_floor_or_water` | none | none | none | – | T1 bytes | – |
| C4 | knock-back F7 | – | `play_step_sound`, `player_own_position`, `CommonState::hit_origin`, bt_core `yaw_towards_point`, `normalize_degrees`, `Yaw::apply_ideal`, marker collision off/on, `reset_fall_limits`, `make_invulnerable_briefly` | none (bt_core's stops not reachable: §9) | none | none | – | – | – |
| C5 | feathery flap F8 | step timer 0; flag `HAS_FLAPPED` set | S4 `apply_kazooie_walk_speed`; remaps, two random draws, sounds | none | none | none | – | – | the timer read twice into one value (a `Matching` copy) |
| C6 | locked F9, drone F10, getters F12 | – | `Player::is_locked`; S1's drone hooks | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7). F3 keeps its order: origin, state, reply.

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T1 | scratch bytes +0x15C, +0x15D (bytes 0 and 1 of 4c-3 T30's first word) | 4c-3 | views T1 |
| – | no memory block, no `.bss` | – | – |

## 4. Types

- **T1 [fixed O1, O3]** views `flap_queued` (+0x15C), `wing_whack_queued` (+0x15D),
  `set_queued(flap, wing_whack)`; writers store 0 and 1, readers test non-zero. They
  read and write through 4c-3's `StateScratch::byte(0)`, `byte(1)` / `set_byte`
  (Q-4dS3-5, P1-02).
- Looked for existing types: 4c-3 `types.rs`, `decl.rs` (`StateTraits::KAZOOIE_GLIDE`,
  `InterruptId::PUSHED_FROM_POINT` exist and are used), 4c-4 flight.

## 5. Functions

Declarations: `workers/p4d/s3/src/states/kazooie/glide.rs`. Hooks as fly.md §5.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bskazglide` | `leave_glide_session` | session | C1 | fixed |
| F2 | `func_80800090_bskazglide` | `enter_glide_session` | session | C1 | fixed |
| F3 | `func_80800184_bskazglide` | `glide_interrupt` | hook | C2 | fixed |
| F4 | `func_808001E8_bskazglide` | `knockback_interrupt` | hook | C2 | fixed |
| F5 | `func_8080022C_bskazglide` + `func_80800944_bskazglide` | `glide_exit` | hook, merged (both only call F1) | C1 | fixed |
| F6 | `8080024C`, `80800364` | `glide_enter`, `glide_update` | hooks | C3 | fixed |
| F7 | `8080050C`, `80800544`, `80800650` | `knockback_exit`, `knockback_enter`, `knockback_update` | hooks | C4 | fixed |
| F8 | `808006BC`, `808006EC`, `80800780` | `feathery_flap_exit`, `_enter`, `_update` | hooks | C5 | fixed |
| F9 | `80800964`, `808009B4` | `glide_locked_enter`, `glide_locked_update` | hooks | C6 | fixed |
| F10 | `80800A00`, `80800A28`, `80800A50` | `glide_drone_exit`, `_enter`, `_update` | hooks | C6 | fixed |
| F11 | (table entries `_bsdrone_entrypoint_3`, `func_80099B94`) | `glide_drone_interrupt`, `answer_interrupt_hook` | thin hooks | C6 | fixed |
| F12 | `bskazglide_entrypoint_0` to `_4` | `glide_hook`, `knockback_hook`, `feathery_flap_hook`, `glide_locked_hook`, `glide_drone_hook` | getters | C6 | fixed |

Count: 24 originals: 23 planned, 1 merged (F5), none split, deferred or dropped.
Interrupt arms: glide and locked F3, knock-back F4, flap the default, drone S1's.

One-line contracts:
- F6 update: the timer counts down first; "done" is the timer at exactly 0. Landing
  soon or Z released when done → 0xDF. When done, a flap (asked or queued) → 0x15C,
  then a wing whack (asked or queued) → 0xC4 (it wins); before, each request queues
  itself and clears the other (flap first, then whack). Water → 0x160 last.
- F7 enter: the session first; the yaw from the hit origin to the player is turned
  by 180 for the ideal, while the motion's target yaw and velocity use the unturned
  yaw (pushed away from the origin, facing it).

## 6. The cut

One file, `actors/player/states/kazooie/glide.rs`. No function over 45 lines; no
repeated blocks beyond F5.

## 7. Idioms

- `func_80800184` sets the state before it replies; the reply is read by the sender
  after the hook, so the order stays (no reader in between).
- `yaw_towards_point` returns `None` where the original stores 0.0: the hook uses
  0.0 then (bt_core's documented reading).

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0xBE, 0x15B, 0x15C, 0x18D, 0x18E | `KAZOOIE_GLIDE`, `KAZOOIE_GLIDE_KNOCKBACK`, `KAZOOIE_FEATHERY_FLAP`, `KAZOOIE_GLIDE_LOCKED`, `KAZOOIE_GLIDE_DRONE` (`common.rs`, to 4c-3) |
| N2 | `unk15C.bytes[0]`, `[1]` | `flap_queued`, `wing_whack_queued` |
| N3 | foreign states 0xBB, 0xC4, 0xDF, 0x160 | S4's names (0xBB, 0xC4, 0xDF) and kazooie_swim's `KAZOOIE_SWIM_ENTRY` |

## 9. For the specification and the adapter

- **Thresholds:** glide enter: height above floor or water `< 100` (equal: not
  capped), vertical velocity `> 150` (equal: not capped), either caps it at 150.
  Timer "done" at exactly 0 after the step's clamp. `about_to_land(40)`. Flap: the
  remaining time `< 1.2` with A released; the remaps over 0 to 1.2 clamp (bands at
  0 and 1.2); animation points 0.65 and 0.72.
- **Random draws:** the flap update draws one float per sound, each only on the
  frame its animation point passes (0.65 first); the knock-back draws none.
- **Stop points:** none. bt_core's `atan2_degrees` (inside `yaw_towards_point`) and
  `normalize_degrees` stop only on inputs a position and a yaw cannot reach.
- **Adapter:** T1 at +0x15C byte 0 and +0x15D (big-endian bytes of the first word).
- **DEVIATIONS:** none.

## 10. Considered and rejected

- **The scratch bytes as a `u16`**: two independent flags; one value would hide
  that each is written alone. Rejected.
- **Putting the feathery flap into the session**: the original enters and leaves
  Kazooie's state itself, outside the trait test. Rejected.

## 11. Open questions

- **Q-4dS3-5 (demand on 4c-3, T30 `StateScratch`).** Byte access to the scratch
  words (glide +0x15C/+0x15D, swim_underwater +0x164 to +0x167, the wading boots'
  sound handle +0x160). Options: (a) `byte(index)`/`set_byte(index, value)` on
  `StateScratch` with the original's byte order; (b) each family converts the word
  itself. Recommendation: (a). Assumption: (a).
  **Answered (2026-11-18, P1-02):** this plan's (a); 4c-3 adds `StateScratch::byte(index)`
  and `set_byte(index, value)` with the original's byte order written once there, and S3's
  byte views (T1 here, `swim_underwater` T2, the wading boots' sound) name the bytes
  through them.

## 12. Checks

- [x] The C of all 24 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds and draws §9.
- [x] No table pointer of its own (the getters' tables are code).
- [x] Closed sets: T1 (O1), the interrupt code and trait (4c-3 constants).
- [x] No `&mut` output.
- [x] No duplicate type (4c-3 `decl.rs` looked at).
- [x] One representation of the queued requests.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: F5 merged.
- [x] Glossary; no placeholder name.
- [x] Initialised data: the tables named, no values.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions with options and a recommendation.
- [x] Declarations compile.
