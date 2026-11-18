# Plan: `player::states::{jump, splat, ow, rebound}` (from `bs/jump.c`, `bs/splat.c`, `bs/ow.c`, `bs/rebound.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Callees: `CALLEES.md`. State names: `state_hook.md` §4.

## 1. Summary

The pair in the air and back on the ground. `jump`: five states — the jump (0x05), the fall
(0x2F), the forced jump (0x51), the drop (0x3F) and the tumbling fall (0x3D) — each a phase
machine over the animation that ends on landing. `splat` (0x72): the hard landing; its
`land_hard` (fall damage, sound, dust, shake) is called by two other families. `ow` (0x0E) and
`rebound` (0x56): knockbacks run by 4c-4's bounce. Four families, four modules; one unit
because they share the landing's vocabulary and the walk's speed step.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | jump `_0` enter | scratch words 0 (phase), 1 (from the surface), 2 (plain jump); controller; physics | word 2 ← flag `PLAIN_JUMP` and not split up; previous state: class `CLIMB` → `release` (4c-4); previous 0x11: the animation picks up, phase 1 (words 1, 2 as left); else word 1 ← `state_has(previous, 1)` as it is, the jump animation, `set_modes(1,1,3,6)`, stick → ideal yaw, target yaw, `apply_walk_speed` (PSW), horizontal velocity, vertical velocity (lower from the surface), gravity, phase 0, the plain jump's voice or `play_hop_cycle` | none | word 1 as `state_has` returns it [O1: kept `u32`, read through `jumped_from_surface()`]; the hop's pitches passed as integer bits [D] | none | previous states: any id | scratch words | – |
| C2 | jump `_1` update | scratch, physics, animation | `spawn_player_air_bubbles` [D: no arguments] while word 2; flag `FALL_HANDLED` → `stop_horizontal` else `apply_walk_speed`; the velocity; A released going up (not plain) or the move not learned → `reset_gravity`; phase 0 → 1/2, 1 → fall (0x2F), the flap (0x21) clearing word 2, → 2; fall damage ahead → 0x3D; A released → word 2 cleared; the air moves by transformation (C11); grip → 0xA8; stable → `refresh_footsteps`, run (4) or landing (0x20); falling into water → 0x4C; one `set_state` | none | – | none | – | – | – |
| C3 | jump `_2` exit | – | ability 0xA learned → `use_ability(0x3C)`; next ≠ 0x11 → `reset_gravity` | none | – | none | – | – | – |
| C4 | jump `_4`, `_5`, `_6` (the fall) | phase | `_4`: flag `JIGGY_DANCE_HELD_PENDING` caps the vertical velocity at 700, the fall animation, modes, phase 0; `_5`: speed step as C2, phase 0 → 1 near the ground, with `FALL_HANDLED` clear: tumble, air moves (C11, the air flap gated by flag 0x05), grip, water; set: in water and (`cancel_held_jiggy_dance`, then flags `TIME_UP_PENDING` or `TIME_UP_AGAIN_PENDING`) → 0x0D; stable → landing; `_6` empty | none | – | none | – | – | – |
| C5 | jump `_8`, `_9`, `_10` (forced) | phase | `_8`: `release`, the animation, update mode, yaw mode, turn group 3, physics mode 3, the push 120 forward, vertical 710, gravity, collision mode 6, phase 0, hop sound; `_9`: falling → collision mode 1; phases; grip; stable → landing; `_10`: collision mode 1, `reset_gravity` | none | – | none | – | – | – |
| C6 | jump `_12`, `_13`, `_14` (the drop) | phase | `_12`: the animation (no smooth start after 0x12), yaw to the view, modes, physics mode 6, speed 0, velocity cleared, phase 0, marker collision off; `_13`: near the ground → the landing's subrange; stable → stand (1); `_14`: marker collision on [D: no arguments] | none | – | none | – | – | – |
| C7 | jump `_16` (`core2/1ECD170` through PSW) | – | – | none | returns word 1 as it is | none | – | – | – |
| C8 | jump `_17`, `_18`, `_19` (tumbling) | step timers 0, 1 (local); pitch | `_17`: the bounce loop, modes, offset height 60, fall-damage mode 1 → timers 0.5/0.41 and a voice, else 0/0.01; phase 0; `_18`: `count_down(1)` → voice, `count_down(0)`, `apply_walk_speed`, timer 1 zero → pitch ideal + 20, timer 0 running → air moves (C11 ungated), water → 0x4C, stable → splat (0x72); `_19`: next is an air move → fall mode 3; `level_out`, offset height 0, `stop_voice` | none | – | none | timers any `f32` | – | – |
| C9 | getters `_3`, `_7`, `_11`, `_15`, `_20` | – | – | none | index any `int` | none | scripts 0 to 3 | – | – |
| C10 | `func_80800000_bsjump` (`_0`, `_8`) | – | `play_hop_cycle` with two literals | none | the pitches as integer bits [D] | none | – | – | – |
| C11 | (the air moves, three sites) | animation (jump only) | transformation 1 (`BANJO_KAZOOIE`): `Intent::AirFlap` → 0x10 (the fall: only with flag 0x05 clear), `Intent::RatATatRap` → 0x11 (the jump: only when word 1 is clear or the height above the floor exceeds 2), `Intent::BeakBust` → 0x0F; 10 (`BANJO`): `Intent::PackWhack` → 0xE4 (the jump also restarts the animation at 2 s, once, and sets phase 1); other transformations: nothing | none | – | none | transformations: all | – | – |
| C12 | splat `_0` `land_hard` (`kaz/fly`, `mum/splat`, splat's enter) | health | `fall_damage` (out-parameter → returned), `change_health(−damage)`, the thud (the original tests the surface kind and plays the same sound either way), `puff_burst`, `impact_shake(3, 2)` | none | – | `−damage`: none [A: `fall_damage` returns the table's small non-negative values; 4c-2 `vitals.md`] | – | – | – |
| C13 | splat enter `func_8080009C`, update `func_80800114`, exit `func_80800274`, getter `_1` | phase, target speed | enter: the flop animation, modes, C12, voice, phase 0, marker collision off; update: target speed − 15 clamped at 0, phase 0: dust above 140, falling → 0x2F, stopped → the get-up, phase 1; 1: at 0.63 → landing, stopped → stand, falling → fall; not stable in water → 0x2D; no health → 0x41; exit: marker collision on [D], `make_invulnerable_briefly` | none | phase [O2] | none | – | – | – |
| C14 | ow `_0`, `_1`, `_2`, `_3`; rebound `func_80800000`, `_80800038`, `_808000EC`, `_0` | knockback | enter: `start_knockback(1 / 2)`, the animation; update: (ow: eyes open at 0.3), in the air → `apply_walk_speed`, done → stand, phase 2: fall damage ahead → 0x3D, ow: in water sinking → 0x4C, rebound: stopped and falling far → fall; exit: `end_knockback` | none | – | none | knockback phases from 4c-4 | – | – |

## 3. State

No globals; nine getter tables → `match`. Scratch views (O3): jump `jump_phase` (word 0),
`jumped_from_surface` (word 1, raw `u32`), `plain_jump` (word 2, 0/1 [O1: written from a short-circuit "and",
read as a truth value, but the core reads word 1 only]); splat `splat_phase` (word 0). Step
timers 0 and 1 of the tumble: local constants `BOUNCE_TIME`, `BOUNCE_SOUND_TIME` (T9).

## 4. Types

```rust
/// Which of the three air-move tests (C11) a jump state runs.
enum AirMoveGate { Jump, Fall, Tumble }
```

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | jump `_0`, `_1`, `_2`, `_3` | `jump_enter`, `jump_update`, `jump_exit`, `jump_hook` | ported | C1 to C3, C9 | fixed |
| F2 | jump `_4`, `_5`, `_6`, `_7` | `fall_enter`, `fall_update`, `fall_exit`, `fall_hook` | ported | C4 | fixed |
| F3 | jump `_8`, `_9`, `_10`, `_11` | `forced_jump_enter`, `_update`, `_exit`, `forced_jump_hook` | ported | C5 | fixed |
| F4 | jump `_12`, `_13`, `_14`, `_15` | `drop_enter`, `_update`, `_exit`, `drop_hook` | ported | C6 | fixed |
| F5 | jump `_17`, `_18`, `_19`, `_20` | `tumble_enter`, `_update`, `_exit`, `tumble_hook` | ported | C8 | fixed |
| F6 | jump `_16` | `jump_scratch_word(world, player) -> i32` | ported; PSW forwards (signature of 4d §5.2 kept; it is word 1, "jumped from the surface") | C7 | fixed |
| F7 | `func_80800000_bsjump` | `play_hop_sound` | ported | C10 | preferred |
| F8 | – | `air_move_state(world, player, next, gate: AirMoveGate) -> PlayerStateId` | new helper (three sites; reads in the original's order per gate, O7) | C11 | preferred |
| F9 | splat `_0` | `land_hard(world, player)` | ported; PSW forwards | C12 | fixed |
| F10 | splat `func_8080009C`, `func_80800114`, `func_80800274`, `_1` | `splat_enter`, `splat_update`, `splat_exit`, `splat_hook` | ported | C13 | fixed |
| F11 | ow `_0`, `_1`, `_2`, `_3` | `ow_enter`, `ow_update`, `ow_exit`, `ow_hook` | ported | C14 | fixed |
| F12 | rebound `func_80800000`, `func_80800038`, `func_808000EC`, `_0` | `rebound_enter`, `rebound_update`, `rebound_exit`, `rebound_hook` | ported | C14 | fixed |

35 functions, all ported, none merged, deferred or dropped. Interrupt entries: thin hooks per
family (`func_80099B94` for four jump states, `func_80099AA8` for the drop, splat, ow, rebound).
Bounds: `JumpBounds` (`PlayersState + StateMachineWorld + PlayerStatesWorld + PlayerInputWorld +
PlayerWorld + AppearanceWorld + PlayerEffectsWorld + PlayerCollisionWorld`), and per family the
subset it calls.

## 6. The cut

`states/jump.rs` (22 functions; the 89-line update `jump_update` is cut into
`jump_phase_step(world, player) -> PlayerStateId` (the phase machine, C2's phases),
`air_move_state` and the landing tail, in that order), `states/splat.rs`, `states/ow.rs`,
`states/rebound.rs`. The jump's 69-line `fall_update` uses the same two helpers.

## 7. Idioms

- C2's phase switch: phase 1 falls through into phase 2's `break`; the arms test in the
  original's order and every later test overwrites `next` (last writer wins).
- C12: the surface-kind test with two identical branches is one call of the sound; the test
  is a read of 4c-4's block and has no effect (see §10).
- The comma expression in C4 (`cancel_held_jiggy_dance` before the flag test) is two
  statements in that order.

## 8. Names (N …)

N1 the five jump states **jump**, **fall**, **forced jump**, **drop**, **tumble** (state names
in `state_hook.md`); N2 **plain jump** (word 2; 4c's flag `PLAIN_JUMP`), **jumped from the
surface** (word 1: the previous state had trait 1); N3 **air move** (air flap, rat-a-tat rap, beak bust,
pack whack; 4c-2's `Intent` names); N4 `land_hard` (4d §5.2).

## 9. For the specification and the adapter

- Getters by `Call::address_of`, overlays `bsjump`, `bssplat`, `bsow`, `bsrebound`.
- Specials: previous states 0x11, a climb-class state, others; `state_has` 0, 1 and another
  value (word 1 raw); A released with vy at 0 and either side; phases 0 to 2 each with each
  test; transformation 1, 10, another; height − water at 2 and either side with word 1 set
  and clear; vertical velocity 700 (C4 cap) and either side; timers 0 and 1 at 0 and one
  delta; splat target speed 15 and 140 bands, the mark 0.63; health 0 and 1; knockback phases
  1, 2, done.
- Stubs: `set_state`, `jump_state` (none here), `apply_walk_speed` (PSW), `use_ability`,
  `ability_learned`, `change_health`, `spawn_player_air_bubbles`, `wants` per intent; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- Not observable: C12's surface-kind read (dropped, see §10).

## 10. Considered and rejected

- Keeping C12's surface-kind read: it is a level-1 read with no effect and no log; dropping it
  changes nothing the oracle sees. Preferred; if 4c-4 makes `surface_kind` a world method
  (a stub), the call stays (the log would see it).
- Merging ow's and rebound's identical exits: two families; the getter of one would name the
  other family's function.
- One helper for all three updates' phase machines: the controller calls differ per state.

## 11. Open questions

- **Q-4dS1-7 (withdrawn):** `bainput_func_80097EC8` and `bainput_func_80097F08` are 4c-2's
  `Intent::PackWhack` and `Intent::RatATatRap` (`input.md` F14, N6); CALLEES now names them. No
  demand.
  **Settled (2026-11-18, P3-01):** withdrawn by the group; the two input functions are 4c-2's
  intents.
- **Q-4dS1-8 (flag 0x05, owner S2):** the fall's air flap is gated by flag 0x05, set by
  `bs/bpeck.c` (S2). S2 names it; S1 writes `FLAG_05` (P) until then.
  **Answered (2026-11-18, P1-05):** the writer names the bit: S1 uses
  `PlayerFlagId::HAS_PECKED` (0x05, declared by 4c-2, S2's `attacks.md` N4); `FLAG_05` goes.

## 12. Checks

Brief §10 ticked; 35 functions once; no stop points (checked: no conversion, no division);
wraps: C12's negation [A]; O1, O2, O6 (`fall_damage` returns), O7 cited; declarations compile
(`src/jump.rs`).
