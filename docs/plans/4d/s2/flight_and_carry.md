# Plan: the flap, the flip, the shock jump, carrying and throwing — `actors::player::states::{feathery_flap, flap_flip, shock_jump, carry, throw}` (S2 unit 5; from `bs/bflap.c`, `bs/bflip.c`, `bs/hock.c`, `bs/carry.c`, `bs/throw.c`; decomp dd255b2)

The group's progress note, cut and questions are in `crouch_cluster.md`
(U1). Byte views: Q-4dS2-1 as answered (P1-02: 4c-3's
`StateScratch::byte` / `set_byte`); handles: Q-4dS2-2 (a) (P2-146); sessions
over a trait: Q-4dS2-10 (U2, P2-119).

## 1. Summary

Five TUs, one module each (the mapping's): the feathery flap (0x10:
the enter animation, then flaps that slow down with each beat, the A
release), the flap flip (0x12: crouch, launch, hold, landing), the shock
jump (charge 0x21 with a looping sound source kept in a scratch byte,
jump 0x22), carrying (five states: idle 0x3A, walk 0x9F, run 0x3B, drone
0x40, rest 0xA0, with a session over the trait `CARRYING` that pushes
and pops the stick zones) and the throw (0x5B: hold, turn to the target,
release at 35 %). No family memory.

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state`
at the end of each update (C14's interrupt sets the state itself, as the
original: one call per path); **no stop point**; random draws: C3 (one,
under its condition); no wrap.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `bsbflap_init`, `bsbflap_end` (row 0x10) | init: `play_once(0x18, 0.3)`, `set_modes(1, 1, 1, 2)`, stick distance not 0 → yaw ideal := `stick_angle_in_view`; target yaw; `apply_walk_speed` (S1); horizontal velocity; vertical 0; gravity −1100; expression 1; flag `HAS_FLAPPED` set; step timer 0 := 2.5; `play_squawk`; word 1 := 0, word 0 := 0, float 1 := 0. End: `use_ability(0x3D)`, `reset_gravity`, `reset_terminal_velocity`, `set_expression_after(0, 0.2)` | as listed | none | – | none | – | – | – |
| C2 | `func_80800120`, `_168`, `_1D8`, `_210`, `_248` (bflap, C4) | r, w word 1 (beats), floats 0 (previous time), 1 (time) | `_120`: at 0.9 → beats += 1. `_168`: the flap duration by beats: 0 → 0.15, 1 → 0.2, 2 → 0.27, 3 → 0.38, 4 → 0.4, else 0.7. `_1D8`: controller duration := `_168`. `_210`: previous := time; time += delta. `_248`: previous ≤ t and t < time | none | – | none | – | – | – |
| C3 | `func_80800294_bsbflap` (C4) | r times, the controller | crossed 0.08 → `play_sound(0x4435, 1.24, 0x4E20)`; time > 0.7 and at 0.5698 → `play_voice_with_volume(0x4431, 1.0, 22000)`; animation 0x17 and at 0.02 → `play_effect_with_volume(0x3FF, next_float_in(0.92, 1.02), 16000)` (**the random draw**, only when both hold, in the original's short-circuit order) | none | – | none | – | – | – |
| C4 | `bsbflap_update` (row 0x10) | r word 0, beats, time, A, timers | `apply_walk_speed`. 0: `reset_fall_height`, `_210`, C3; at 0.9 → smooth off, animation 0x17, duration `_168`, playback 2, start 0, start, vertical 280, gravity −1100, terminal −399.9, word 0 := 1. 1 to 3 (the shared frame: `reset_fall_height`, `_210`, `_120`, `_1D8`, C3): 1: time ≥ 0.67 → 2; 2: beats 4 → 3; A released → `reset_gravity`, `reset_terminal_velocity`, duration 1.0, word 0 := 4; 3: A released → the same and `set_fall_mode(2)`, else target × 0.35. 4: fall damage → 0x3D. Then `count_down(0)`; timer 0 zero → FALL 0x2F; `wants(BeakBuster)` → 0x0F; `can_grip_grab` → 0xA8; stable → `refresh_footsteps`, 1; water → 0x4C. Last wins | none | – | none | word 0: 0 to 4 | – | – |
| C5 | `func_80800000_bsbflip` (C7) | r zone, zone position; w target speed | zone 0: 0; else `lerp(position, 80, 200)` | none | – | none | – | – | – |
| C6 | `func_80800064_bsbflip` (C7), `bsbflip_end` (phase 0), `bsbflip_init` (word 0 := 0, phase 1) | w word 0 := phase **last** | 0: `use_ability(0x3E)`, `reset_gravity`, `reset_terminal_velocity`, `set_expression_soon(0)`, `reset_zones`. 1: reset, smooth off, animation 0x4B, 2.3, subrange 0..0.7866, start 0, playback 1, start; `set_modes(1, 1, 2, 3)`; zones max 0.03, 1.0; expression 1; `play_squawk`. 2: stick distance not 0: yaw update mode 2, turn mode 3, yaw ideal := `stick_angle_in_view`, `Yaw::turn_within(1.0)`, physics mode 6, target yaw, target 200, horizontal velocity; else physics mode 6, target 0; then vertical 920, gravity −1200, terminal −533.3, duration 1.9, `play_voice(0x5A6, 1.0)`. 3: reset, smooth off, animation 0x4C, 0.13, playback 2, start. 4: reset, 0x4B, 2.2, start 0.8566, playback 1, start; physics mode 3; target 0; `set_velocity(Some(zero))`; `refresh_footsteps`; expression 0 | none | – | none | phase 0 to 4 | – | – |
| C7 | `bsbflip_update` (row 0x12) | r the controller, word 0, A | at 0.2394 and playback type not 2 and animation 0x4B → `play_effect_with_volume(0x3FF, 0.558, 22000)`. 1: at 0.1837 → C6(2). 2: C5; stopped → C6(3); `wants(BeakBuster)` → 0x0F; grip → 0xA8. 3: fall damage → 0x3D; A released → FALL; stable → next := `state_from_buttons(next)`, C6(4) and **leave the arm** (the original's `break`); `wants(BeakBuster)` → 0x0F; grip → 0xA8. 4: stopped → 1; next := `state_from_buttons(next)`. Then water → 0x4C | none | – | none | – | – | – |
| C8 | `bsbshock_entrypoint_0` (row 0x21 `SHOCK_JUMP_CHARGE` enter) | w the controller, physics, face, the source byte, pivot, position, words 0 and 1 | reset, animation 0x48, transition 0.4, 4.2, subrange 0..0.1061, playback 1, start; `set_modes(1, 1, 3, 6)`; stick → yaw ideal; target yaw; `apply_walk_speed`; horizontal velocity; leg pose 1; expression 1; `play_squawk`; source := `allocate_source`; byte := source; `set_listener_mode(source, 0)`; `reinitialize_source`; `set_policy(3)`; `set_sound(0x41D)`; `set_pitch_sweep(1.4, 0.4, −1.2)`; `set_pivot_height(−87)`; position `add_y(−87)`; word 0 := 1 (charged), word 1 := 0 | none | – | none | – | – | – |
| C9 | `bsbshock_entrypoint_1`, `_2` (row 0x21 update, exit) | update: stable → on odd frames (`frames() % 2` not 0) `spawn_player_sparkle`, not stable → every frame; `apply_walk_speed`; A released and velocity y > 0 → `reset_gravity`; word 1 = 0: fall damage → 0x3D, `about_to_land(0x82)` → subrange 0..1, 2.8, playback 1, word 1 := 1; = 1: at 0.11 → `play(source)`, at 0.4036 → duration 1.4, stopped → 1. `about_to_land(0x3C)`: timer < 0.3637 and A released → word 0 := 0; stable → target 0; else `wants(AirFlap)` → 0x10, `wants(BeakBuster)` → 0x0F. At 0.3637 and word 0 → `SHOCK_JUMP` (0x22); at 0.4653 → vertical 180, pivot 0, `add_y(87)`; velocity y < 0 and water → 0x4C. Exit: `finish(source)`; leg pose 0; expression 0; pivot not 0 → pivot 0, `add_y(87)` | none | the frame counter's parity (`bt_core::time`) | none | – | – | – |
| C10 | `bsbshock_entrypoint_4` to `_6` (row 0x22 `SHOCK_JUMP`) | enter: reset, smooth off, 0x49, 0.8, start 0.6739, subrange 0..1, playback 1, start; `set_modes(1, 1, 3, 6)`; stick → yaw ideal; target yaw; walk speed; horizontal velocity; vertical 1250; gravity −1200; `play_sound_plain(0x408, 1.0)`; leg pose 1; expression 1; `use_ability(0x45)`; pivot −87; `add_y(−87)`; `play_effect(0x43A, 1.0)`; word 1 := 0. Update [D: the controller without the player]: walk speed; at 0.7618 duration 3.0; A released and y > 0 → `reset_gravity`; word 1 = 0 (always: nothing sets it) → `spawn_player_sparkle`, y < 0 → FALL; not stable: fall damage → 0x3D, `wants(AirFlap)` → 0x10, `wants(BeakBuster)` → 0x0F, grip → 0xA8. Exit: next state not `RAT_A_TAT_RAP` (0x11) [D: `next` without the player] → `reset_gravity`; leg 0; expression 0; pivot 0; `add_y(87)` | – | none | – | none | – | – | – |
| C11 | `func_80800208_bscarry` = `enter_carry_session`, `func_808001D4_bscarry` = `leave_carry_session` (every carry enter / exit) | r previous / next state's trait `CARRYING` (0x400: `previous_has`, `next_has`) | enter, unless the previous has the trait: `push_zones`, zone max 0 := 0.03, 1 := 0.2, 2 := 1.0. Leave, unless the next has it: `pop_zones` | none | – | none | – | – | `_1D4`'s `int` result: none |
| C12 | `func_80800128_bscarry` (C13) | r zone, position | zone 0: target 0; 1: `lerp(position, 30, 60)`; 2: `lerp(position, 60, 300)`; other zones: nothing | none | – | none | – | – | – |
| C13 | the five rows' hooks: walk 0x9F (`_29C` enter, `_310` update), idle 0x3A (`_3F8`, `_47C`), run 0x3B (`_520`, `_594`), drone 0x40 (`_684`, `_6AC`, exit `_65C`), rest 0xA0 (`_708`, `_730`, exit `_6E0`); the exits `_27C`, `_3D8`, `_500` (walk, idle, run) | walk enter: C11, `play_loop_smooth(0x28, 0.8)`, `set_modes(2, 1, 1, 2)`, `set_speed_range(30, 60, 1.8, 1.2)`. Walk update: `step_at_frame(0.4, 4)`, `(0.9, 3)` [D: frames as float bits], C12; zone 0 and `slower_than(1.0)` [D: bits] → 0x3A; zone 2 → 0x3B; nothing held → 1. Idle enter: C11 [D], `play_loop_smooth(0x72, 1.2)`, `set_modes(1, 1, 1, 2)`, target 0, pitch and roll `set_rate(1000, 12)` [D: bits]. Idle update: zone [D: without the player] 1 → 0x9F, 2 → 0x3B; nothing held [D: an extra argument] → 1. Run: as walk with 0x73, 0.8, `(60, 300, 0.84, 0.4)`; update zone 0 → 0x3A, 1 → 0x9F. Drone: C11 [D] + `drone_enter`; `drone_update`; `drone_exit` [D] + C11 leave. Rest: C11 [D] + `enter_rest`; `update_rest` [D] true → 0x3A, nothing held [D] → 0x73; `leave_rest` [D] + C11 leave. The three exits: C11 leave [D] | – | none | the run update's `next` is a `u8` local (values below 256: no effect) | none | – | – | – |
| C14 | `func_80800000_bscarry` (interrupt entry of walk, idle, run, rest; C15) | r interrupt id, state timer 1 | 8 (`TALK`): `set_reply(2)`, `set_state(TALK)`. 18: `release_item(carried_item)` (4c-6 `hold_item` form). 22: state timer 1 done → `set_state(THROW)`, `set_reply(2)`; else `set_reply(1)`. Others: `answer_interrupt` | none | – | none | any id | – | – |
| C15 | `func_808000D0_bscarry` (the drone's interrupt entry) | r interrupt id | 8, 0x12, 0x16: C14; else `drone_interrupt` [D: without the player] | none | – | none | – | – | `int` result: none |
| C16 | `bsthrow_entrypoint_0` (row 0x5B enter) | [D: the controller without the player] reset, animation 0x11B, 1.0, playback 1, start; animation update mode 1; yaw update mode 1; turn mode 3; physics mode 3; target 0; `set_velocity(None)`; word 0 := 0 (released) | – | none | – | none | – | – | – |
| C17 | `bsthrow_entrypoint_1`, `_2` (update, exit) | r `Carry::held`, word 0, position, the throw target (`CommonState::throw_target`, `func_800A33CC`); w yaw ideal, word 0, the held actor's bit | update: held := `Carry::held`; not released and held → `hold(held)`; yaw := `yaw_towards_point(position, throw_target)`, `None` → 0.0 → yaw ideal; at 0.35 and held → word 0 := 1 and the held actor's lifecycle bit set through 4a's `LifecycleFlags::set_thrown(true)` (P) (`unk64_22` of +0x64: bit 22, byte +0x65 bit 6 in the assembly, 4a `g1/animation.md`; Q-4dS2-13, P2-11); stopped → 1. Exit: word 0 := 0; next state 1 → state timers 0 := 0.14, 1 := 0.28 [D: float bits] | – | none | – | none | – | – | – |
| C18 | `bsthrow_entrypoint_4` (row 0x5B's interrupt entry) | r interrupt id, word 0 | 18: not released → `release_item(carried_item)`, else `set_reply(1)`; 21, 28, 29, 30, 37 → `set_reply(1)`; others `answer_interrupt` | none | – | none | – | – | – |
| C19 | getters: `bsbflap_entrypoint_3`, `bsbflip_entrypoint_3`, `bsbshock_entrypoint_3`, `_7`, `bscarry_entrypoint_0` to `_4`, `bsthrow_entrypoint_3` | – | – | none | interrupt entries: flap, flip, shock `func_80099B94`; carry C14 (drone C15); throw C18 | none | script 0..3 | `Call::address_of` | – |

Bugs and quirks (category D unless said): the K&R calls without the
player (C10, C13, C15, C16); the float bits through K&R (C13's frames,
speed, rates; C17's timers); the extra argument to `Carry::held` in
C13 (dropped). In `bsbflip`, the inner test of the stick-distance
function's address (always true) sits inside a branch that already requires a
distance: no test in the port (unobservable). C17: `yaw_towards_point`
gives `None` when the throw target has the player's x and z; the
original stores a yaw of 0.0 then (bt_core's documentation), so the port
takes `unwrap_or(0.0)` (not a deviation).

Exceptions: O6: none. O7: the shock jump's source set-up order; C6 writes
the word last. O8, O9: none.

## 3. State (ids T)

| TU | Original | Becomes |
|---|---|---|
| bflap | +0x15C word 0 (phase), +0x160 word 1 (beats), +0x16C float 0 (previous time), +0x170 float 1 (time) | `flap_phase`, `flap_beats`, `flap_previous_time`, `flap_time` (+ `_mut`) |
| bflip | +0x15C word 0 (phase) | `flip_phase(_mut)` |
| hock | +0x15C word 0 (charged), +0x160 word 1 (phase), +0x164 byte 0 (the charge sound's source) | `shock_charged`, `shock_phase` (+ `_mut`); `shock_source(scratch) -> SourceId`, `set_shock_source` (Q-4dS2-2 (a)) |
| carry | none (the stick zones' stack is 4c-2's) | – |
| throw | +0x15C word 0 (released) | `throw_released(_mut)` |

No `StateMemory` variant; no word read by another family.

## 4. Types (ids T)

No new type. The sound calls take `bt_audio::sfx`'s `SourceId`,
`ListenerMode`, `ReleasePolicy` (the original's 0 and 3 as their
constants).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `bsbflap_init`, `bsbflap_end` | `feathery_flap_enter`, `feathery_flap_exit` | ported | C1 | fixed |
| F2 | `func_80800120_bsbflap` | `fn count_flap_beat<W>(world, player)` | ported | C2 | preferred |
| F3 | `func_80800168_bsbflap` | `fn flap_duration(beats: u32) -> f32` | ported | C2 | preferred |
| F4 | `func_808001D8_bsbflap` | `fn set_flap_duration<W>(world, player)` | ported | C2 | preferred |
| F5 | `func_80800210_bsbflap` | `fn advance_flap_time<W>(world, player)` | ported | C2 | preferred |
| F6 | `func_80800248_bsbflap` | `fn flap_time_crossed(scratch, time: f32) -> bool` | ported | C2 | preferred |
| F7 | `func_80800294_bsbflap` | `fn play_flap_sounds<W>(world, player)` | ported (random draw) | C3 | preferred |
| F8 | `bsbflap_update` | `feathery_flap_update` over `fn flap_frame<W>(world, player)` (arms 1 to 3's shared five calls) | ported | C4 | fixed |
| F9 | `bsbflap_entrypoint_3` | `feathery_flap_hook` | ported (getter) | C19 | fixed |
| F10 | `func_80800000_bsbflip` | `fn apply_flip_speed<W>(world, player)` | ported | C5 | preferred |
| F11 | `func_80800064_bsbflip` | `fn set_flip_phase<W>(world, player, phase: u32)` | ported | C6 | preferred |
| F12 | `bsbflip_end`, `bsbflip_init`, `bsbflip_update` | `flap_flip_exit`, `_enter`, `_update` | ported | C6, C7 | fixed |
| F13 | `bsbflip_entrypoint_3` | `flap_flip_hook` | ported (getter) | C19 | fixed |
| F14 | `bsbshock_entrypoint_0`, `_1`, `_2` | `shock_jump_charge_enter`, `_update`, `_exit` | ported | C8, C9 | fixed |
| F15 | `bsbshock_entrypoint_3` | `shock_jump_charge_hook` | ported (getter) | C19 | fixed |
| F16 | `bsbshock_entrypoint_4`, `_5`, `_6` | `shock_jump_enter`, `_update`, `_exit` | ported | C10 | fixed |
| F17 | `bsbshock_entrypoint_7` | `shock_jump_hook` | ported (getter) | C19 | fixed |
| F18 | `func_80800000_bscarry` | `pub fn carry_interrupt<W>(world, player)` | ported | C14 | fixed |
| F19 | `func_808000D0_bscarry` | `carry_drone_interrupt` | ported | C15 | fixed |
| F20 | `func_80800128_bscarry` | `fn apply_carry_speed<W>(world, player)` | ported | C12 | preferred |
| F21 | `func_808001D4_bscarry` | `pub fn leave_carry_session<W>(world, player)` | ported (session; K&R definition) | C11 | fixed |
| F22 | `func_80800208_bscarry` | `pub fn enter_carry_session<W>(world, player)` | ported (session) | C11 | fixed |
| F23 | `func_8080027C_bscarry`, `func_808003D8_bscarry`, `func_80800500_bscarry` | `carry_exit` (the three getters name it; three aliases) | merged: duplicates (each only C11's leave [D]) | C13 | fixed |
| F24 | `func_8080029C_bscarry`, `func_80800310_bscarry` | `carry_walk_enter`, `carry_walk_update` | ported | C13 | fixed |
| F25 | `bscarry_entrypoint_0` | `carry_walk_hook` | ported (getter) | C19 | fixed |
| F26 | `func_808003F8_bscarry`, `func_8080047C_bscarry` | `carry_idle_enter`, `carry_idle_update` | ported | C13 | fixed |
| F27 | `bscarry_entrypoint_1` | `carry_idle_hook` | ported (getter) | C19 | fixed |
| F28 | `func_80800520_bscarry`, `func_80800594_bscarry` | `carry_run_enter`, `carry_run_update` | ported | C13 | fixed |
| F29 | `bscarry_entrypoint_2` | `carry_run_hook` | ported (getter) | C19 | fixed |
| F30 | `func_8080065C_bscarry`, `func_80800684_bscarry`, `func_808006AC_bscarry` | `carry_drone_exit`, `_enter`, `_update` | ported | C13 | fixed |
| F31 | `bscarry_entrypoint_3` | `carry_drone_hook` | ported (getter) | C19 | fixed |
| F32 | `func_808006E0_bscarry`, `func_80800708_bscarry`, `func_80800730_bscarry` | `carry_rest_exit`, `_enter`, `_update` | ported | C13 | fixed |
| F33 | `bscarry_entrypoint_4` | `carry_rest_hook` | ported (getter) | C19 | fixed |
| F34 | `bsthrow_entrypoint_0`, `_1`, `_2` | `throw_enter`, `throw_update`, `throw_exit` | ported | C16, C17 | fixed |
| F35 | `bsthrow_entrypoint_3` | `throw_hook` | ported (getter) | C19 | fixed |
| F36 | `bsthrow_entrypoint_4` | `throw_interrupt` | ported | C18 | fixed |

54 functions: 51 ported, 3 merged into one (F23); none split, deferred or
dropped. Planned helper without an original: `flap_frame`. The walk's
and the run's updates are copies that differ (the zone arms): kept as
two hooks (12 lines each). No caller in the game: none.

Thin hooks: `feathery_flap_interrupt`, `flap_flip_interrupt`,
`shock_jump_charge_interrupt`, `shock_jump_interrupt` (`func_80099B94`).

World: one bundle per module: `PlayersState` + `StateMachineWorld` +
`PlayerInputWorld` + `PlayerStatesWorld` (`apply_walk_speed`, the drone
and rest wrappers, S1's §5.2 rows) + 4c's movement, appearance, effects
(sounds, footsteps, `spawn_player_sparkle` of 4b-4), vitals
(`reset_fall_height`, `set_fall_mode`, fall damage), shoes and carry
(4c-6: `Carry::held`, `hold`, `release_item`) and the input stack of
zones + `ProgressWorld` (`use_ability`) + `SoundWorld` (bt_audio's
sources: `allocate_source`, `set_listener_mode`, `reinitialize_source`,
`set_policy`, `set_sound`, `set_pitch_sweep`, `play`, `finish`, R-lower)
+ `EngineWorld` (the frame counter, the random generator) + the
framework's actor array (C17's bit, `of_marker`).

## 6. The cut

Five files: `states/feathery_flap.rs` (F1 to F9), `flap_flip.rs` (F10 to
F13), `shock_jump.rs` (F14 to F17), `carry.rs` (F18 to F33), `throw.rs`
(F34 to F36). Longest: `bsbflap_update` (100 lines of C) becomes
`feathery_flap_update` (about 45) over `flap_frame`; `func_80800064_bsbflip`
(81) keeps its `match` (five arms, about 70 lines in Rust); the shock
charge's update (72) stays whole.

## 7. Idioms

- The last-wins chains as U2 §7; C7's arm 3 leaves the `match` with
  `break` semantics (`return`-free: the arm's later tests are skipped by
  an `else`).
- `frames() % 2 != 0` on `i32` (a negative counter gives −1: true, as
  the original's `%`).
- Sources: `let source = world.allocate_source(); set_shock_source(s,
  source);` then the setters on `source`, in the original's order.
- `flap_time_crossed` reads the scratch only (no world).

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 the TUs | the mapping's modules (`feathery_flap`, `flap_flip`, `shock_jump`, `carry`, `throw`) | fixed |
| N2 the states | `FEATHERY_FLAP` 0x10, `FLAP_FLIP` 0x12, `SHOCK_JUMP_CHARGE` 0x21, `SHOCK_JUMP` 0x22, `CARRY_IDLE` 0x3A, `CARRY_RUN` 0x3B, `CARRY_DRONE` 0x40, `CARRY_WALK` 0x9F, `CARRY_REST` 0xA0, `THROW` 0x5B (U1 §8) | preferred |
| N3 the carry session | `enter_carry_session`, `leave_carry_session` (trait `StateTraits::CARRYING`, 4c-3) | fixed (§5.3) |
| N4 interrupt codes 18, 21, 22, 28, 29, 30, 37 | 4c-3's `InterruptId` constants (Q-4dS2-7) | preferred |

## 9. For the specification and the adapter

- Stubs: the drone and rest wrappers, `apply_walk_speed`,
  `state_from_buttons`, `release_item`, `hold`, `Carry::held`, the sound
  sources (the adapter maps the source byte), `spawn_player_sparkle`.
- Random: C3's draw only when the animation is 0x17 at 0.02.
- Threshold bands: C2's crossing (previous = t, time = t), 0.67, 0.7;
  every animation mark; velocity y 0.0; the frame parity; state timer 1
  done or not.
- Special values: beats 0 to 5; the stick zones 0, 1, 2 and 3 (C12: no
  arm); the next state 1 and another into C17's exit, 0x11 and another
  into C10's exit; the interrupt codes of C14, C15, C18 and one other;
  held none and some.
- Getters: `Call::address_of`.

## 10. Considered and rejected

- **One `carry` hook per exit:** three identical bodies; one hook named
  by three getters.
- **Merging the walk's and the run's updates:** they differ in two arms;
  a parameter would hide the zone table that the original writes out.
- **The shock source as a word:** the original stores a byte (Q-4dS2-1,
  P1-02: read through `StateScratch::byte`; Q-4dS2-2 (a), P2-146).

## 11. Open questions

- **Q-4dS2-13. The held actor's bit set by the throw** (`unk64_22` of the
  actor's word +0x64, `LifecycleFlags`): 4a's `LifecycleFlags` names
  bits 17 and 26 only. Options: (a) a demand on 4a (group 1) for a
  setter (`set_thrown(bool)` (P), the bit's position from the
  assembly); (b) S2 writes the raw bit. Recommendation (a). Assumed (a).
  4c-6's carry contract reads a lifecycle bit too (bit 23, `shoes.md`
  C20): the owner checks whether they are the same field.
  **Answered (2026-11-18, P2-11):** (a); 4a group 1 adds `set_thrown(bool)`
  (P) to `LifecycleFlags`, with the bit's position taken from the assembly,
  and C17 calls it.
  4a's row (part A, round 2): bit 22 (byte +0x65 bit 6 in `bsthrow_entrypoint_1`'s assembly); C17 says so.

Demands of this unit: on 4a Q-4dS2-13; on 4c-3 the interrupt codes'
names (Q-4dS2-7); on S1 none; on 4b-4 none (`spawn_player_sparkle`).

## 12. Checks

- [x] All 54 functions read in full; each in one §5 row.
- [x] Callee names from their owners' plans and the lower crates'
      aliases (bt_audio sources, bt_core time and rng, bt_core vectors).
- [x] Random draws and the frame parity listed.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s2/src/flight_and_carry.rs`).
- [ ] Not checked: the position of C17's bit (the porter's assembly
      review).
