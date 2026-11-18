# Plan: actors::transformations::stony (from bs/stonehead.c, decomp dd255b2)

> **PROGRESS NOTE (group T3; keep current; a resumed run starts here)**
>
> - **Cut into units (2026-11-17):** U1 `stony` (`bs/stonehead.c`, 53
>   functions; this plan also holds the group's shared decisions G1 to G8
>   and the questions that concern several units), U2 `trex`
>   (`bs/trexlarge.c` 72, `bs/trexsmall.c` 65), U3 `golden_goliath`
>   (`bs/statue.c` 50, `ch/gold/statue.c` 8), U4 `submarine_states`
>   (`bs/sub.c` 50), U5 `submarine_component` (`ba/sub.c` 24), U6
>   `submarine_torpedo` (`ch/torpedo.c` 9), U7 `submarine_sonar_ping`
>   (`ch/ping.c` 4). 335 functions.
> - **Done:** briefs read (planner brief below its rule, 4d common, S/T
>   common, T3); 4d interface plan, 4c interface plan (§5.1, §5.2.1, §6.4
>   read again for this run), QUESTIONS_W4_W5 read; the C of all nine TUs
>   read in full (all 335 functions); the mapping entries of all nine TU
>   parts; `states.py rows` (state ids and classes of every getter);
>   ARCHITECTURE §4.1, §4.2, §4.10 to §4.13 and the decision log;
>   PORTING_GUIDE §3, §6, §7, §8; VERIFICATION §3, §4; REVIEW_CRITERIA §4,
>   §5; 4c-3 `machine.md` in full, `answers.md` §8, `drone.md` §4/§5,
>   `timers.md` §5; the function tables of the 4c plans my callees live in
>   (`tools/callees.py` in the scratch crate lists every callee with the
>   plan row that names it: `tools/*_callees.txt`). U1 written and
>   compiled (`src/stony.rs`). Resumed 2026-11-17 after the usage stop;
>   the written 4d plans L1 to L9 and S1 to S4 are planned against.
>   U2 `trex.md` written (Q-4d-6: separate modules, shared helpers H1 to
>   H10) and compiled (`src/trex/{mod,large,small}.rs`, hooks generated
>   by `tools/gen_trex.py`). U3 `golden_goliath.md` written and compiled
>   (`src/golden_goliath/{mod,statue}.rs`; `TimerWorld` and
>   `TimerSlot::GOLIATH` stand-ins in `src/standins.rs`). U4 to U7
>   (`submarine_states.md`, `submarine_component.md`,
>   `submarine_torpedo.md`, `submarine_sonar_ping.md`) written and
>   compiled (`src/submarine/{mod,states,component,torpedo,sonar_ping}.rs`;
>   the interface copy's T7 now re-exports U5's `SubmarineForm`).
>   `tools/aliases.py`: all 335 originals appear exactly once as a literal
>   `#[doc(alias)]` (none missing, none twice).
> - **Status: the group's scope is done** (7 plans, 335 functions).
>   Open questions Q-4dT3-1 to -14 (group: §11 here; units: their §11).
>   Not done: nothing of the scope; see the final report for what could
>   not be checked.
> - **Answers applied (2026-11-18):** Q-4dT3-1 (P1-02, against the planner: G2's
>   views call `StateScratch::byte`/`set_byte`), -2 (P4-08), -3 and -11 (P1-04),
>   -4 (P1-05, against the planner for flag 0x20: `ATTACK_ACTIVE`), -5 (P2-156),
>   -6 (P2-36), -7 (P1-22, with the case check), -8 (P3-26), -9 (P4-05), -10
>   (P3-17), -12 (P2-124), -13 (P4-12), -14 (P2-18). Open: none.
> - **Round 2 (2026-11-18):** part A's requests: `MapOptions` bit 6 is T2's
>   `DEATHMATCH` (`submarine_states.md` C9, C13, N4, §10; crate `submarine/states.rs`),
>   the bone overrides through 4a's existing `ModelRenderWorld` methods (P2-36;
>   `trex.md` §5, §11, `submarine_component.md` C13, §5); part B's: the anchor 5 and
>   `PlayerModel::shown_in_own_view` (P4-12; `submarine_component.md` C9, §5, §11); the
>   crate's interface copies (`src/iface`) brought to the interface's new forms. Open: none.

## 1. Summary

The Stony (Mayahem Temple's kickball form, transformation 8, of the
class `StateClass::STONY`, 3): eleven player states (idle, walk, dash,
jump, fall, death, drone, spin-out, knockback, rest, and the "kicked"
spin), the family's session (the collision size, the shadow, the egg
option, the map's skip mask), the speed from the stick, and the four
phase setters of the dash, the death, the fall and the jump.

Shape: one file `actors/transformations/stony.rs` in the 4d family
pattern (4d §4.1): hooks `<state>_<script>`, getters `<state>_hook`, the
session `enter_stony_session` / `leave_stony_session`, a bound bundle
`StonyBounds`. Each state keeps its phase in the first scratch word and
a speed in the first scratch float, read through named views; the
phases are enums derived from the raw word at the point of use (G1).
Every call into another family, the core or a subsystem is a service
method or a block method of 4c; no state calls another's hook.

### Group-wide decisions (G…; fixed for U1 to U4, cited from the other plans)

- **G1 (fixed) [O2, O3].** A state's phase word stays raw in the scratch
  (`u32` view, 4d §4.1); the phase is an `enum` with `fn of(word: u32) ->
  Option<Self>`, `None` for any other value, which runs no arm (the
  original's `switch` has no `default`). The setter of a phase takes the
  enum and stores `phase as u32`. Rejected: an enum view (§10).
- **G2 (fixed form; Q-4dT3-1).** A scratch byte (+0x15C to +0x15F, +0x160
  of the trex, the golden goliath) has no `&mut` view: a byte inside the
  word `words[0]` cannot be borrowed. Planned as a pair `fn
  <state>_<byte>(scratch: &StateScratch) -> u8` and `fn
  set_<state>_<byte>(scratch: &mut StateScratch, value: u8)`, each one
  line over 4c-3's `StateScratch::byte(index)` / `set_byte(index, value)`,
  the index counted from +0x15C (+0x160 is index 4); the byte order lives
  in 4c-3 only (Q-4dT3-1, P1-02; the per-family form in §10).
- **G3 (fixed) [D].** A K&R call that passes a float as its bit pattern
  (`0x3F800000` as an `int`) passes the float the pattern stands for:
  under o32 the callee's float after a pointer argument is read from the
  same integer register. The port writes `f32::from_bits(<the
  literal>)` where the pattern is not an exact short decimal (it keeps
  the bits; `0x3F666600` is not `0.9`), and the plain float literal
  where it is. A DECOMP_NOTES row (category D) per TU.
- **G4 (fixed) [D].** A K&R call without its arguments (`func_80800060()`
  as the first statement of a hook, `_baspin_entrypoint_1()`) passes the
  player that is still in `$a0`; the port passes `player`. Where the call
  is not the first statement the plan says that the assembly was checked.
  A call with an argument too many (`func_80800060(player, state)`) drops
  it.
- **G5 (fixed).** A hook declared `int` without a `return` returns
  nothing in Rust (`StateHook<W>` has no result; the state machine
  ignores `$v0`).
- **G6 (fixed).** The table entries that are another module's function
  are thin hooks of the family (4d §4.1): `answer_interrupt_hook`
  (`func_80099B94`), `answer_interrupt_later_hook` (`func_80099AA8`),
  `answer_interrupt_carrying_hook` (`func_8009AB78`), `death_interrupt_hook`
  (`_basudie_entrypoint_11`), `drone_interrupt_hook`
  (`_bsdrone_entrypoint_3`); private to the family's module, one per
  target, shared by the family's getters, each documented as "the table's
  entry `<original>`".
- **G7 (fixed).** A level-1 to level-3 callee of 4c is called on the
  block (`world.player_mut(player).physics.set_target_speed(…)`); a
  level-4 callee through its module's service trait (4c §6.4). A method
  that the 4c group plan has but its trait lacks is an R-up method of
  that trait, listed in each plan's §5 "Calls" with "(R-up)"; each is a
  demand on the 4c group (Q-4dT3-2 collects them).
- **G8 (fixed).** The state ids are 4c-3's constants; this group proposes
  their names (N1 of each plan; Q-4dT3-3). The interrupt codes a family
  answers itself are named in the family's module as `InterruptId`
  constants in an `impl` block there (4d §7: "the interrupt codes your
  family answers are yours").

## 2. Contract (ids C…)

All functions: no stop point (no float-to-int conversion, no division),
no wrap, no random draw of their own (the callees draw; they are stubs).
"Raw" names a value passed on as it comes. Calls in order.

| Id | Original, callers | Reads / writes | Calls | Raw values; domain | Adapter |
|---|---|---|---|---|---|
| C1 | `func_80800000` (exit hooks of all states but dash (via C4), death, drone entry; [D] G4 at 4 callers) | – | `next_is(STONY)`; if not: egg option `NO_CYCLE` off, `reset_size`, shadow scale 1.0, `skip_in_map_b8(false)` | next state in / out of class 3 | the next state's row |
| C2 | `func_80800060` (enter hooks; [D] G4 at 7 callers, G3) | – | `previous_is(STONY)`; if not: `set_size(65, 35)`, shadow scale (G3 pattern), egg option on, `skip_in_map_b8(true)` | previous in / out | – |
| C3 | `func_808000CC` (8 callers in the TU) | – | stick zone position; `is_attached`; `on_material_e00` and `is_stable`; zone; `set_target_speed(0)` or `set_target_speed(lerp(position, 30, max))` | max 250 / 80 / 400 by the two tests; zone 0 and not 0 | – |
| C4 | `func_80800194` (dash hooks) | word 0 (phase), float 0 (speed); flag 0x20 | if word 0 is 0: C2 [D: called with an argument too many]; store the phase; per phase: 1 the speed (150 or 600), voice with volume, flag set, step timer 0, modes, dust 2, target yaw, target speed, velocity, the controller's six calls; 2 duration and end; 3 dust 1, flag clear, duration, end; 0 dust 1, flag clear, C1 | phase 0 to 3 (G1); the word's test before the store | – |
| C5 | `func_808003B8` | – | `pressed(A)`; only if pressed: `progress_flag(0x65A)` | – | the `&&` short-circuits: one stub call or two |
| C6 | `func_808003F4` (idle, walk, dash, fall, jump updates) | – | `wants(EnterFirstPerson)` → `drone_state(Look)`; zone > 0 → walk; C5 → jump | `next` in, raw state out | – |
| C7 | `bsstonehead_entrypoint_0`, `_1`, `_2` (dash exit, enter, update) | word 0, float 0 | C4; `_2`: per phase, step timer 0 count-down, `-80` speed and `< 200`, `countdown_step(speed, 0.8)`, `is_stopped`, `timer > 0.8`, C6; `set_state` | phase other than 1 to 3: `set_state(NONE)` only | phase word any value |
| C8 | `_4`, `_5`, `_6`, `func_808005F0` (death) | word 0, float 0 | `_4`: C2 [G4], word := 0, C9 phase 1; `_5`: `update_death`, target speed, per phase, `max_f32(0, speed - 10)` when speed > 0, `set_state(NONE)`; `_6`: `leave_death` [G4]. Phase setter: 1 speed 250, `start_death(250, 420, -1200)`, the controller (smooth off), `play_random_cry(1.8)`; 2 end 1.0, effect with volume, voice with volume; 3 nothing; word := phase **after** the calls | phase 1 to 3 | – |
| C9 | `_8`, `_9`, `_10` (drone) | – | C2 [G4] then `drone_enter`; `drone_update`; C1 [G4] then `drone_exit` | – | – |
| C10 | `_12`, `_13`, `_14`, `func_808008CC` (fall) | word 0 | setter: 1 the controller (start 0.6364 …), modes; 2 end and duration; 3 `refresh_footsteps`, target speed 0; word := phase after; `_13`: C2 [G4], word := 1, setter 1; `_14`: C3, `align_to_floor(false)`, phases (`about_to_land(0x82)`, `is_stable`, `is_stopped`), stable → C6 | phase 0 to 3 | – |
| C11 | `_16`, `_17`, `_18`, `func_80800B38` (jump) | word 0 | setter: 0 target speed 0, `reset_gravity`; 1 attach event 3, the controller, modes, stick angle → ideal yaw (only for a distance not 0), target yaw, C3, velocity, vertical velocity 576, gravity -1200, `play_hop_cycle(1.35, 1.45)`; 2, 3 end and duration; 4 `refresh_footsteps`; `_18`: C3, A released and vertical velocity > 0 → `reset_gravity`, phases, C6 | phase 0 to 4 | – |
| C12 | `_20`, `_21`, `_22` (walk) | – | `_20`: C2, `play_loop_smooth_from(0x62, 0.8, 0.4)`, modes, `set_speed_range(30, 400, 1.0, 0.45)`, blink sequence idle; `_21`: `align_to_floor`, C3, `step_at_frame(0.1, 4)`, `step_at_frame(0.6, 3)`, zone 0 and `slower_than(1.0)` → idle, `slip_requested` → `drone_state(Slide)`, `is_falling_far` → fall, C5 → jump, B pressed → dash, Z just released → attach event 1 with `state_frames(Z, 1)`; `_22`: C1 [G4], `stop_sequence` | – | – |
| C13 | `_24`, `_25`, `_26` (spin-out) | – | `end_spin_out` [G4] then C1; C2 [G4], attach event 3, `start_spin_out(99, 1.8 (G3), 2, 0)`; `spin_out_step == 2` → idle | the step's result raw | – |
| C14 | `_28`, `_29`, `_30` (knockback) | – | `end_knockback` [G4] then C1; C2 [G4], attach event 3, `start_knockback(2)`, `play_knockback_animation(0x122, G3)`; `knocked_into_air` → C3; `knockback_done` → idle | – | – |
| C15 | `_32`, `_33`, `_34` (rest) | – | `leave_rest` [G4] then C1; C2 [G4], `enter_rest`; `update_rest` → `state_after_rest` | – | – |
| C16 | `_36`, `_37`, `_38` (kicked) | – | C1 [G4]; C2, `play_loop_smooth(0x63, 6.1)`, modes, target speed 0, step timer 1 := 3.0 (G3); `remap_clamped(timer 1, 0, 3, 30, 800)`, `* frame_time`, ideal yaw += it, `apply_ideal`, `count_down(1)` → idle | timer 1 at 0, 3 and between | – |
| C17 | `_40`, `_41`, `_42` (idle) | – | `_40`: C1 [G4], `stop_sequence`; `_41`: C2, `play_loop_smooth(0x63, 6.1)`, modes, target speed 0, blink sequence idle; `_42`: `is_falling_far` → fall, C6, `slip_requested` → `drone_state(Slide)`, B pressed → dash, Z just released → attach event 1, `wants(EnterFirstPerson)` → `drone_state(Look)`, `set_state(state_from_flags(next))` | – | – |
| C18 | `_3`, `_7`, `_11`, `_15`, `_19`, `_23`, `_27`, `_31`, `_35`, `_39`, `_43` (getters; the state table through `state_hook`) | – | – | `script` 0 to 3 (4c T7, closed) | `Call::address_of` per script (Q-4d-3) |

Exceptions: none to O6, O7, O8. **O7 checked** for C3 as a helper of
eight call sites (it is the original's function). **C8's phase setter
stores the word after its calls** and C10's and C11's too: the port keeps
the store last (a callee stub cannot see the word, but the order is the
original's and costs nothing).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `player->unk15C.word` (+0x15C) | the state's scratch (4c T30) | views T2 |
| `player->unk16C` (+0x16C) | the state's scratch | view T3 |
| `D_80801630` … `D_808016D0` (eleven tables of four function addresses) | a table of functions | the getters' `match` (R-hook, 4d §4.1); no data |
| the player flag 0x20 | 4c-2's flag word | `PlayerFlagId::ATTACK_ACTIVE` (P), declared by 4c-2 (Q-4dT3-4, P1-05: the decomp's meaning; set by the beak barge and the stony's dash) |
| the game flag 0x65A | 4b's progress flags | `GameFlag::KICKBALL_NO_JUMP` (P), declared by 4b-4 (Q-4dT3-4, P1-05) |

No global, no static, no state memory (Q-4d-7: the family allocates none;
checked: no call of `_bastatemem_entrypoint_0` in the TU). For the whole group
(2026-11-18): the two pointers +0x188 and +0x18C are touched only by `bs/drone/xform.c`,
`bs/drone/vanish.c`, `bs/bfly.c`, `bs/kaz/fly.c`, `bs/van.c`, `bs/firstp.c` and the
allocation, free and clear in `ba/statemem.c`, `ba/dronemem.c`, `core2/1E72180.c`; no T3
TU among them, so no T3 unit reads a family memory (no glitch candidate).

## 4. Types (ids T…)

```rust
/// T1 (fixed). The family's class (4c-3's constant `StateClass::STONY`, 3) is used as it is.
/// T2 (fixed) [O3, G1]. The first scratch word: the phase of the dash, the death, the fall, the jump.
fn phase(scratch: &StateScratch) -> u32;                // words[0]
fn phase_mut(scratch: &mut StateScratch) -> &mut u32;
/// T3 (fixed) [O3]. The first scratch float: the dash's and the death's speed.
fn speed(scratch: &StateScratch) -> f32;                // floats[0]
fn speed_mut(scratch: &mut StateScratch) -> &mut f32;

/// T4 (fixed) [O2, G1]. The dash's phases (`func_80800194`'s argument and the word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum DashPhase { Ended = 0, Start = 1, Hold = 2, SlowDown = 3 }
/// T5 [G1]. The death's phases (`func_808005F0`): knocked away, landed, sliding out.
enum DeathPhase { KnockedAway = 1, Landed = 2, SlidingOut = 3 }
/// T6 [G1]. The fall's phases (`func_808008CC`); 0 is the exit's call.
enum FallPhase { Ended = 0, Falling = 1, Landing = 2, Landed = 3 }
/// T7 [G1]. The jump's phases (`func_80800B38`); 0 is the exit's call.
enum JumpPhase { Ended = 0, Rising = 1, Hanging = 2, Landing = 3, Landed = 4 }
// each with `fn of(word: u32) -> Option<Self>`.

/// T8 (fixed). The family's bounds (4d §4.1), private to the module.
pub trait StonyBounds:
    PlayersState + StateMachineWorld + PlayerStatesWorld + PlayerInputWorld
    + LifecycleWorld + PlayerCollisionWorld + AppearanceWorld + PlayerEffectsWorld
    + ProgressWorld + EngineWorld {}
```

The phase enums are private to the module. Catalogue (types.toml):
`DashPhase`, `DeathPhase`, `FallPhase`, `JumpPhase` (origin
`bs/stonehead.c`, the phase setters; the four `D_808016…` tables are
aliases of nothing: they are code). The names of the phases are the
planner's reading of the animations and calls (preferred).

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `leave_stony_session` | ported (session) | C1 | fixed |
| F2 | `func_80800060` | `enter_stony_session` | ported (session) | C2 | fixed |
| F3 | `func_808000CC` | `apply_stick_speed` (private) | ported | C3 | fixed |
| F4 | `func_80800194` | `set_dash_phase` (private) | ported | C4 | fixed |
| F5 | `func_808003B8` | `jump_requested` (private) | ported | C5 | fixed |
| F6 | `func_808003F4` | `ground_next_state` (private) | ported | C6 | fixed |
| F7 | `bsstonehead_entrypoint_0` to `_3` | `dash_exit`, `dash_enter`, `dash_update`, `dash_hook` | ported | C7, C18 | fixed |
| F8 | `func_808005F0`; `_4` to `_7` | `set_death_phase` (private); `death_enter`, `death_update`, `death_exit`, `death_hook` | ported | C8, C18 | fixed |
| F9 | `_8` to `_11` | `drone_enter`, `drone_update`, `drone_exit`, `drone_hook` | ported | C9, C18 | fixed |
| F10 | `func_808008CC`; `_12` to `_15` | `set_fall_phase` (private); `fall_exit`, `fall_enter`, `fall_update`, `fall_hook` | ported | C10, C18 | fixed |
| F11 | `func_80800B38`; `_16` to `_19` | `set_jump_phase` (private); `jump_exit`, `jump_enter`, `jump_update`, `jump_hook` | ported | C11, C18 | fixed |
| F12 | `_20` to `_23` | `walk_enter`, `walk_update`, `walk_exit`, `walk_hook` | ported | C12, C18 | fixed |
| F13 | `_24` to `_27` | `spin_out_exit`, `spin_out_enter`, `spin_out_update`, `spin_out_hook` | ported | C13, C18 | fixed |
| F14 | `_28` to `_31` | `knockback_exit`, `knockback_enter`, `knockback_update`, `knockback_hook` | ported | C14, C18 | fixed |
| F15 | `_32` to `_35` | `rest_exit`, `rest_enter`, `rest_update`, `rest_hook` | ported | C15, C18 | fixed |
| F16 | `_36` to `_39` | `kicked_exit`, `kicked_enter`, `kicked_update`, `kicked_hook` | ported | C16, C18 | fixed |
| F17 | `_40` to `_43` | `idle_exit`, `idle_enter`, `idle_update`, `idle_hook` | ported | C17, C18 | fixed |
| F18 | – (the table entries `func_80099B94`, `func_80099AA8`, `_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`) | `answer_interrupt_hook`, `answer_interrupt_later_hook`, `death_interrupt_hook`, `drone_interrupt_hook` | thin hooks (G6) | – | fixed |

53 originals: 53 ported, none merged, split, deferred or dropped. No
function is over 45 lines of C; none needs helpers of its own.

Signatures (every hook has the form of `StateHook<W>`; the getters the
form of 4d §4.1; compiled in `workers/p4d/t3/src/stony.rs`):

```rust
pub fn enter_stony_session<W: StonyBounds>(world: &mut W, player: PlayerSlot);
pub fn leave_stony_session<W: StonyBounds>(world: &mut W, player: PlayerSlot);
fn apply_stick_speed<W: StonyBounds>(world: &mut W, player: PlayerSlot);
fn set_dash_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, phase: DashPhase);
fn jump_requested<W: StonyBounds>(world: &mut W, player: PlayerSlot) -> bool;
/// The state the ground states go on to: first person, walk, jump; `next` if none asks.
fn ground_next_state<W: StonyBounds>(world: &mut W, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
fn set_death_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, phase: DeathPhase);
fn set_fall_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, phase: FallPhase);
fn set_jump_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, phase: JumpPhase);
pub fn dash_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot);   // and the other 32 hooks
pub fn dash_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>>; // and the other 10 getters
```

**Calls** (G7; "(R-up)": a method the 4c group plan names and its trait
does not list yet, a demand on that group, Q-4dT3-2):

| Original | Rust | Level |
|---|---|---|
| `func_8009E74C`, `func_8009E77C` | `StateMachine::next_is`, `previous_is(&table, StateClass::STONY)` | 1 |
| `func_800947EC` | `EggSelection::set_option(EggOptions::NO_CYCLE, on)` | 1 |
| `func_800959C8`, `func_80095A40` | `PlayerCollision::set_size(lift, radius)`, `reset_size()` | 1 |
| `func_80092864` | `PlayerModel::set_shadow_scale` (4c-5 `model.md` F2) | 1 |
| `func_80095A74` | `PlayerCollisionWorld::skip_in_map_b8(player, on: bool)` (R-up; 4c-4 F9) | 4 |
| `bastick_getZonePosition`, `bastick_getZone`, `bastick_distance` | `Stick::zone_position()`, `zone()`, `distance()` | 1 |
| `bastick_getAngleRelativeToBanjo` | `PlayerInputWorld::stick_angle_in_view` | 4 |
| `_baattach_entrypoint_1` | `PlayerAttach::is_attached()` | 1 |
| `_baattach_entrypoint_6` | `LifecycleWorld::send_attach_event(player, event, a, b)` (R-up; 4c-2 F17) | 4 |
| `func_8008DE24`, `player_isStable`, `func_8008DF8C`, `func_8008DD04`, `func_8008E148` | `Player::on_material_e00`, `is_stable`, `about_to_land(0x82)`, `is_falling_far`, `slip_requested` | 2 |
| `bakey_pressed`, `bakey_released`, `bakey_newlyReleased`, `bakey_func_80091940` | `Buttons::pressed`, `released`, `just_released`, `state_frames` (4c-2 F6, F7) | 1 |
| `bainput_should_enter_first_person` | `PlayerInputWorld::wants(player, Intent::EnterFirstPerson)` | 4 |
| `_badrone_entrypoint_24`, `_25` | `StateMachineWorld::drone_state(player, DroneRequest::Look / Slide)` | 4 |
| `func_800DA298` | `ProgressWorld::progress_flag(KICKBALL_NO_JUMP)` (4b) | 4 |
| `baphysics_*` (target speed, target yaw, velocity, vertical velocity, gravity) | `Physics::set_target_speed`, `target_speed`, `set_target_yaw`, `set_horizontal_velocity(yaw, speed)`, `set_vertical_velocity`, `vertical_velocity`, `set_gravity` | 1 |
| `baphysics_reset_gravity` | `reset_gravity` (4c-4 F5: a world function; R-up `MovementWorld::reset_gravity`) | 4 |
| `func_8009BCD4` | `Physics::slower_than(1.0)` (4c-4 F8) | 1 |
| `yaw_getIdeal`, `yaw_setIdeal`, `yaw_applyIdeal` | `Yaw::ideal`, `set_ideal`, `apply_ideal` | 1 |
| `func_8009D3A8` | `Player::align_to_floor(false)` | 2 |
| `func_8009FFD8` | `StateMachineWorld::set_modes` | 4 |
| `_batimer_set`, `_batimer_get`, `_batimer_decrement`, `_batimer_isZero` | `StepTimers::set`, `get`, `count_down(timer, frame_time)`, `is_zero` (4c-3 F13 to F22; Q-4c3-13: the delta is passed) | 1 |
| `func_800D8FF8` | `EngineWorld::frame_time` (4a) | 4 |
| `baanim_getAnimCtrlPtr` and `anctrl_*` | `PlayerAnimation::controller_mut()` → `AnimationController::{reset, set_animation_index, set_start, set_subrange, set_duration, set_playback_type(PlaybackType::Once), set_smooth_transition(false), start}` (`bt_render`) | 1 |
| `baanim_setEnd`, `_setEndAndDuration`, `_isStopped`, `_getTimer`, `_playForDuration_loopSmooth`, `_loopStartingAt`, `func_8008C9F0` | `PlayerAnimation::set_end`, `set_end_and_duration`, `is_stopped`, `timer`, `play_loop_smooth`, `play_loop_smooth_from`, `set_speed_range` (4c-5 `animation.md`) | 1 |
| `func_8009DF94`, `func_8009DF18`, `func_8009D820`, `func_8009D7A4` | `play_effect_with_volume`, `play_voice_with_volume`, `play_random_cry`, `play_hop_cycle` (4c-5 `sounds.md` F10 to F12; R-up `PlayerEffectsWorld`) | 4 |
| `func_800A2E18`, `func_800A2CE8` | `PlayerEffectsWorld::refresh_footsteps`; `step_at_frame` (R-up) | 4 |
| `func_800909CC`, `func_80090A2C` | `start_sequence(BlinkSequence::IDLE)`, `stop_sequence` (4c-5 `face.md`; R-up `AppearanceWorld`) | 4 |
| `_badust_entrypoint_12` | `Player::set_dust_mode(i32)` (4c-5 F6) | 2 |
| `_baspin_entrypoint_1` to `_3`; `_babounce_entrypoint_2` to `_5`, `_9` | `end_spin_out`, `start_spin_out`, `spin_out_step`; `knocked_into_air`, `end_knockback`, `start_knockback`, `play_knockback_animation`, `knockback_done` (4c-4 `collision_knockback.md`; R-up `PlayerCollisionWorld`) | 4 |
| `_basudie_entrypoint_2`, `_5`, `_6`; `_bsdrone_entrypoint_0` to `_3`; `_bsrest_entrypoint_13`, `_14`, `_16`, `_20` | `PlayerStatesWorld::start_death`, `update_death`, `leave_death`; `drone_enter` …; `state_after_rest`, `leave_rest`, `enter_rest`, `update_rest` (4d §5.2) | 4 |
| `func_800A02DC`, `bs_setState` | `StateMachineWorld::state_from_flags`, `set_state` | 4 |
| `func_800F1214`, `func_800F0E00`, `func_800F10B4`, `func_800F1574` | `bt_core::math::scalar::lerp`, `max_f32`, `remap_clamped`; `bt_core::time::countdown_step` | – |

## 6. The cut

One file, `actors/transformations/stony.rs`, in the order: constants
(T1, the game flag), views (T2, T3), phase enums (T4 to T7), bounds
(T8), session (F1, F2), helpers (F3 to F6), then the states in the
order of the state table (death 0xAB to kicked 0xB5), each state's
phase setter beside its hooks, getters last in each state's block,
thin hooks (F18) at the end. No long function; no interpreter; the
repeated block "C2, attach event 3" (spin-out and knockback enter)
is two lines and stays inline. The block "Z just released: attach
event 1 with `state_frames(Z, 1)`" appears in walk and idle: a private
helper `kick_ball_on_release(world, player)` (preferred; O7: one call,
no store between).

## 7. Idioms

- **The update's single `set_state`** (C7, C10, C11, C12, C17): a
  `let mut next = PlayerStateId::NONE`, overwritten in the original's
  order (a later test wins), one `set_state` at the end. Idle's order
  differs from walk's (falling first, then C6, then first person, B, the
  release, first person again): keep each as written.
- **Death's update ends with `set_state(NONE)`** (C8): keep the call; it
  is a stub call the log sees.
- **`func_80800194`'s test of the word before the store** (C4): the
  enter hook sets the word to 0 first, so the session starts there; keep
  the test in the setter, not in the enter hook.
- **Fall's setter phase 0 does nothing but the store; jump's phase 0
  resets** (C10, C11): two different `match` arms, not a shared helper.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | states 0xAB to 0xB5 (proposed to 4c-3, G8) | `STONY_DEATH` 0xAB, `STONY_DRONE` 0xAC, `STONY_FALL` 0xAD, `STONY_JUMP` 0xAE, `STONY_SPIN_OUT` 0xAF, `STONY_KNOCKBACK` 0xB0, `STONY_REST` 0xB1, `STONY_WALK` 0xB2, `STONY_IDLE` 0xB3, `STONY_DASH` 0xB4, `STONY_KICKED` 0xB5 (4c-3's (P) name kept) |
| N2 | the module's vocabulary | **dash** (the B charge, `func_80800194`), **kicked** (the 3-second spin of 0xB5), **kick the ball** (Z let go: the attach event 1), **phase** (the first scratch word) |
| N3 | `func_808000CC` | `apply_stick_speed` |
| N4 | `func_808003B8`, `func_808003F4` | `jump_requested`, `ground_next_state` |
| N5 | flag 0x20, game flag 0x65A | `PlayerFlagId::ATTACK_ACTIVE` (P, 4c-2), `GameFlag::KICKBALL_NO_JUMP` (P, 4b-4) (Q-4dT3-4, P1-05) |
| N6 | attach events 1, 3 | `ATTACH_KICK` 1, `ATTACH_RESET` 3 (P), declared by 4c-2 with its attach events (Q-4dT3-4, P1-05) |

## 9. For the specification and the adapter

- One specification file per TU (`stony.toml`), overlay `bsstonehead`;
  every hook with the roster and one player; the scratch's words and
  floats random at entry (4d §9, O3), the phase word with specials 0 to 4
  and 7 (no arm).
- **Stubs:** every level-4 call of §5 "Calls"; `set_state` logs the
  decision. Level 1 to 3 methods run for real under `allow` (their
  blocks are part of the case).
- **Bands and specials:** dash hold: speed 280 (one step to 200), 279.9,
  200 (`< 200` after the step: 280 gives 200, not below); dash slow-down:
  the animation timer 0.8 and its neighbours; death phase 3: speed 0,
  10, 9.99, 0.01; jump: vertical velocity 0 and ±0.01 with A released;
  `bastick_distance` 0 and not; zone 0, 1, 2; kicked: step timer 1 at 0,
  3, 1.5 and the frame time with it (fixed 1/30 in one file, random in
  the other).
- **Session (C1, C2):** the previous / next state inside class 3 and
  outside (rows of the table from the ROM, 4d §9).
- **The getters:** `Call::address_of` per script and state (Q-4d-3);
  every getter names functions of this overlay (no static function).
- **Unit tests:** the phase conversions (`of` for 0 to 4 and 7).

## 10. Considered and rejected

- **A phase enum as the view** (`&mut DashPhase` over the word): the
  word holds what the last state left [O3]; a view that cannot hold 7
  would hide the original's "no arm".
- **One phase type for the four states:** their values mean different
  things; the reader of a `match` must see which state.
- **A `StonyState` trait object per state:** 4d §4.1 fixes free hooks and
  a `match` getter.
- **Passing `0x3F666600` as `0.9`:** not the same float (G3).
- **`ground_next_state` merged with the S-groups' `stand_next_state`:**
  different tests (the stony's jump is blocked by a game flag).
- **G2's per-family byte views, big-endian in the word** (the planner's
  Q-4dT3-1 (a)): rejected by P1-02 (4c-3's `byte` / `set_byte`).
- **`BARGING` for flag 0x20** (the planner's Q-4dT3-4): rejected by P1-05
  (`ATTACK_ACTIVE`: two attacks write it).

## 11. Open questions (ids Q-4dT3-…)

Questions of the whole group are here; the other plans refer to them.

- **Q-4dT3-1 (against the interface plan 4d §4.1, "the state's own
  words").** The fixed form `fn <state>_<word>_mut(scratch) -> &mut T`
  cannot hand out a byte of a word (`StateScratch::words` is `[u32; 4]`;
  the trex, the golden goliath and others keep bytes at +0x15C to
  +0x160). Blocks: G2, U2 T…, U3 T…. Options: (a) a getter and a setter
  per byte, as G2; (b) `StateScratch` gets byte views of its own (4c-3:
  `fn byte(&self, offset: usize) -> u8`, `set_byte`), the family's views
  name them; (c) `StateScratch` as `[u8; 0x1C]` with typed accessors.
  Recommended: (a) for 4d now, (b) if a second group needs the same.
  Assumed: (a).
  **Answered (2026-11-18, P1-02):** against the planner: (b): 4c-3 adds `StateScratch::byte(index)` / `set_byte(index, value)` with the byte order written once; G2's views name the bytes through them (four groups need it).
- **Q-4dT3-2 (demands on 4c, R-up).** Methods the 4c group plans name
  and their services traits lack, needed by this group (each unit's §5
  "Calls" marks them): 4c-2 `LifecycleWorld::send_attach_event(player,
  event: i32, a: i32, b: i32)`; 4c-4 `PlayerCollisionWorld::{skip_in_map_b8,
  start_knockback, end_knockback, knocked_into_air, knockback_done,
  play_knockback_animation, start_spin_out, end_spin_out, spin_out_step}`
  and `MovementWorld::reset_gravity`; 4c-5 `PlayerEffectsWorld::{play_effect_with_volume,
  play_voice_with_volume, play_random_cry, play_hop_cycle, step_at_frame}`
  and `AppearanceWorld::{start_sequence, stop_sequence}`; the further ones
  of U2 to U5 are listed in their §11. Recommended: the owners add them
  as derived by 4c §5.1 (R-outside's naming). Assumed: as written.
  **Answered (2026-11-18, P4-08):** each 4c owner adds the R-up methods under the proposed names (4c §5.1).
- **Q-4dT3-3 (to 4c-3).** The state names N1 of each unit (G8).
  Recommended: accept; `STONY_KICKED` stays 4c-3's.
  **Answered (2026-11-18, P1-04):** the N1 names accepted as (P); into 4c-3's block with the group's first ported unit; `STONY_KICKED` stays 4c-3's.
- **Q-4dT3-4. Provisional names of flags and events** (N5, N6): the
  player flag 0x20 (written by the beak barge (S2) and the stony's dash,
  read by 4c-6's attack classifier as the barge's attack): `BARGING`;
  the game flag 0x65A (set and cleared by the kickball's ball controller,
  wave 5 `ch/collballcontrol.c`): `KICKBALL_NO_JUMP`; the attach events
  1 and 3: `ATTACH_KICK`, `ATTACH_RESET`. Options: the names here, or the
  owners' (S2 for 0x20, 4b/wave 5 for 0x65A, 4c-2 for the events).
  Recommended: these names as provisional, the owners confirm.
  **Answered (2026-11-18, P1-05):** the owners declare the constants with these names as (P), except flag 0x20, which is `ATTACK_ACTIVE` (the decomp's meaning; two attacks write it): 4c-2 the flag and the attach events, 4b-4 `GameFlag::KICKBALL_NO_JUMP`.
- **Q-4dT3-5 (domain, O5).** The getters' `script` is `StateScript`
  (closed, 4c T7); the phase setters take the enums (only this module
  calls them, with literals). No narrowing of a data-driven value.
  Recommended: accept.
  **Answered (2026-11-18, P2-156):** accepted.

## 12. Checks

- [x] The C of all 53 functions read in full; each once in §5.
- [x] Stop points and wraps: none (no conversion, no division, no
      integer arithmetic but the attach event's frame count, passed as
      it comes).
- [x] Threshold comparisons with bands: §9.
- [x] Pointers into tables: none (the getters' tables are code).
- [x] Closed sets: G1, T4 to T7 [O2]; flags: the player flag by its
      id; no sentinel.
- [x] No `&mut` output.
- [x] Grep for existing types: `mapping/types.toml` and the crates
      for Stony, stonehead, phase: none; `bt_core` scalar and time
      functions used (§5 "Calls"); `bt_render`'s `AnimationController`,
      `PlaybackType` used.
- [x] One representation per concept (the phase word raw, the enums at
      the point of use).
- [x] No function over 80 lines; no signature over four parameters.
- [x] Repeated blocks: one helper (§6).
- [x] No placeholder names in this unit (the flags are provisional, Q-4dT3-4).
- [x] No initialised data but the getters' tables (code).
- [x] No body, no formula, no quoted C.
- [x] Declarations compile: `workers/p4d/t3/src/stony.rs`, `cargo check`
      clean.
- [ ] Not checked: G4's register claims against the assembly for the
      calls that are not first statements (none in this TU: every
      argument-less call is a hook's first statement).
