# Plan: `player::states::walk` (from `bs/walk.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Callees: `CALLEES.md`. State names: `state_hook.md` §4.

## 1. Summary

The pair's five walking states: creep (0x1F), walk (0x02), fast walk (0x03), run (0x04) and the
walk on sticky ground (0x7A). Each enter starts the animation (picking up the previous walk's
phase), sets the speed range of the animation; each update sets the target speed from the
stick's zone, plays the steps and decides the next state. Other families call three of its
functions: the speed step (`apply_walk_speed`, eight TUs), the fastest walk (`walk_max_speed`,
the core) and the animation by speed (`choose_walk_animation`, through `ba/data`'s speed table).

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (6 in TU), `_1` (8 TUs: `bbilldrill`, `bbuster`, `bflap`, `bpeck`, `hock`, `jump`, `ow`, `rebound`) | target speed | zone position, zone; on sticky ground (`func_8008DE24`) and stable: 0 or `lerp(stick distance, 30, 150)`; else by zone 0 to 4 a `lerp` of the zone position into the zone's band | none | the zone `u32`; zones above 4: nothing (no default) | none | zones 0 to 4 from 4c-2; the spec adds 5 | – | – |
| C2 | `_0` (core2 `1ECE0B0`) | – | – | none | – | none | – | – | – |
| C3 | `_22` (`ba/data`'s speed table, a function pointer: 4c-3 `helpers.md` C8) | – | speed < 150: walk animation 3 with its range, else 12 (`start_walk_animation`) | none | – | none | any `f32` (pointer-reached: no narrowing, O5) | – | – |
| C4 | `func_8080016C` (5 updates) | animation's duration scale | `on_surface_kind` → `remap_clamped(speed_ratio, …)` else 1.0 | none | – | none | – | – | – |
| C5 | `func_808001D8`, `func_808001E4`, `func_80800220` (grace timer: set, count down, over) | scratch float 0 | `delta()`; `max_f32(0, t − delta)` | none | – | none | – | scratch | – |
| C6 | `func_80800248` (5 updates) | – | B pressed: target speed > 225 → `attack_state` (running) else `attack_state` | none | the state passed through as it is | none | – | – | – |
| C7 | enters `_3`, `_6`, `_10`, `_14`, `_19` | controller, modes, animation ranges, zones, footsteps, backpack pose, pitch/roll rates, grace timer | the previous state picks the start phase (`StateMachine::previous`); controller reset/index/duration/(transition)/start/loop/start; `set_modes(2,1,1,2)`, duration range, speed range, `reset_zones`; `_3` footsteps volume; `apart_and_backpack_free` → backpack pose 2; `_14` dust when coming from stand or walk below 200, no smooth start from the turn | none | – | none | previous states: every id (a `match` with `_` start 0) | – | – |
| C8 | updates `_4`, `_7`, `_11`, `_15`, `_20` | as C1, C5 | C4, idle yaw hold (`_4`, `_7`), two step frames, C5 (`_11`, `_15`), C1, the zone's state, then the shared tail (C9) | none | – | none | zones 0 to 4 | – | – |
| C9 | (the tail of every update) | – | falling far → 0x2F; Z held → 7; C6; A pressed → `jump_state`, and at target speed 0 the duo's meeting → 0xB8 or the duo's swap (`take_off_shoes_and_swap`) and **return without `set_state`** (`_20` has no duo test); slide request → `drone_state(SLIDE)`; in water → 0x2D; `set_state(state_from_flags(next))` | none | – | none | – | – | – |
| C10 | exits `_2`, `_8`, `_12`, `_16`, `_18`; getters `_5`, `_9`, `_13`, `_17`, `_21` | footsteps, backpack pose, pitch, roll | `_8`, `_12`: `apart_and_backpack_free` [D: called without arguments] → backpack pose 3 | none | getter index any `int` | none | scripts 0 to 3 | – | – |

## 3. State

No globals. Five getter tables: `match` (R-4.3); interrupt entries: 4c's `func_8009AB78` (four)
and `func_80099B94` (sticky). Scratch float 0 (+0x16C): `walk_grace` view (O3).

## 4. Types

```rust
/// The update's shared tail: the next state, or the duo's swap (no `set_state`).
enum WalkDecision { Next(PlayerStateId), Swapped }
```
Private constants: the five walk animations and the walk speed bands (code literals).

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000_bswalk`, `bswalk_entrypoint_1` | `apply_walk_speed(world, player)` | merged (`_1` is a call with the player passing through [D]); PSW forwards | C1 | fixed |
| F2 | `_0` | `walk_max_speed(world, player) -> f32` | ported; PSW forwards | C2 | fixed |
| F3 | `_22` | `choose_walk_animation(world, player, speed: f32)` | ported; PSW (T10) | C3 | fixed |
| F4 | `func_8080016C` | `scale_walk_animation` | ported | C4 | preferred |
| F5 | `func_808001D8`, `func_808001E4`, `func_80800220` | `start_walk_grace(scratch, f32)`, `count_down_walk_grace(scratch, delta)`, `walk_grace_over(scratch) -> bool` | ported (scratch views and their two operations) | C5 | preferred |
| F6 | `func_80800248` | `attack_from_walk(world, player, next) -> PlayerStateId` | ported | C6 | preferred |
| F7 | `_3`, `_6`, `_10`, `_14`, `_19` | `creep_enter`, `walk_enter`, `walk_fast_enter`, `run_enter`, `walk_sticky_enter` | ported | C7 | fixed |
| F8 | `_4`, `_7`, `_11`, `_15`, `_20` | `creep_update`, `walk_update`, `walk_fast_update`, `run_update`, `walk_sticky_update` | ported; each ends in `walk_tail` | C8 | fixed |
| F9 | – | `walk_tail(world, player, next, duo_test: bool) -> WalkDecision` | new helper (five call sites; reads only, then the caller's one `set_state`, O7) | C9 | preferred |
| F10 | `_2`, `_16`, `_18` | `creep_exit`, `run_exit`, `walk_sticky_exit` (empty) | ported | C10 | fixed |
| F11 | `_8`, `_12` | `walk_exit` | merged (identical) | C10 | preferred |
| F12 | `_5`, `_9`, `_13`, `_17`, `_21` | `creep_hook`, `walk_hook`, `walk_fast_hook`, `run_hook`, `walk_sticky_hook` | getters | C10 | fixed |

29 functions: 27 items (two merges), none deferred or dropped. `WalkBounds = PlayersState +
StateMachineWorld + PlayerInputWorld + PlayerWorld + AppearanceWorld + PlayerEffectsWorld`.

## 6. The cut

One file `states/walk.rs`. The updates are 36 to 69 lines in C; with F9 each is the zone `match`
and the state-specific tests (under 30 lines). The run's update tests the first person inside
each zone arm, the others after the zone: F9 starts after the first-person test for that reason.

## 7. Idioms

- C1: `match zone` with arms 0 to 4 and `_ => {}` named "zones the stick cannot report:
  nothing, as the original" (O2: the zone is 4c-2's raw value).
- C7: the start phase is the previous walk's animation timer when the previous state is a
  neighbour, else 0 — a `match` on the previous state per enter.
- F9 returns `Swapped` where the original returns from the update without `set_state`.

## 8. Names (N …)

N1 **creep**, **walk**, **fast walk**, **run**, **sticky walk** for the five states. N2 **grace**
for the 0.3 s scratch countdown before the next slower state may start. N3 **zone** and
**zone position** (4c-2's stick words). 4c's `func_8008E148` (`slip_requested`) is used
here, and in the drone's slide mode, as "a slide is requested" (Q-4dS1-6).

## 9. For the specification and the adapter

- Getters: `Call::address_of`, overlay `bswalk`; interrupt entries resident.
- Specials: zones 0 to 4 and 5, each with zone positions 0, 0.5, 1; sticky and stable both
  ways; C3 at 150 and next to it, NaN; C5 grace 0, 0.3, below delta; C6 target speed 225 and
  next to it; C8 `slower_than` both ways at each threshold; C9 each test alone, the duo's
  meeting and swap at target speed 0 and not 0; previous states 1, 2, 3, 4, 0xC and another.
- Stubs: `set_state`, `jump_state`, `attack_state`, `state_from_flags`, `drone_state`, the duo's
  swap; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).

## 10. Considered and rejected

- One parameterised walk state for the four speeds: the updates' zone tables and tests differ
  per state; the getters name separate functions.
- A tail helper that also does the first-person test: the run's order differs (O7).

## 11. Open questions

- **Q-4dS1-6 (against 4c-2's name):** `func_8008E148` reads as "a slide is requested" in its two
  S1 callers (they hand over to the drone's slide); 4c names it `slip_requested`.
  Options: (a) 4c-2 renames; (b) keep. Recommended (a); S1 uses 4c's name meanwhile.
  **Answered (2026-11-18, P1-07):** (a); 4c-2 renames `func_8008E148` to
  `Player::slip_requested`, and S1 calls it by that name.

## 12. Checks

Brief §10 ticked; 29 functions once; stop points and wraps: none, checked; bands in §9;
O2, O5, O7, O13 cited; declarations compile (`src/walk.rs`).
