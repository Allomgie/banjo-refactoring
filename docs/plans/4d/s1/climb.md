# Plan: `player::states::climb` (from `bs/climb.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0 (T11 the tables, T13 `CLIMB_CLASS`). Callees:
`CALLEES.md`. State names: `state_hook.md` §4.

## 1. Summary

Climbing poles, vines and ladders: three states of one session (class 0xA). **Climb idle**
(0x4F) holds on and now and then looks around; **climb move** (0x50) goes up or down by the
stick with a step sound per climb surface (a ROM table of three rows); **climb locked** (0x9E)
holds while a control lock is in force. The climbable keeps the state alive by sending
interrupt `CLIMB` every frame; without it the pair lets go (stand). At the top the player jumps
off, or the drone's jump takes it to the climbable's exit point.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (move update, twice) | `ClimbSounds` (ROM) | `ClimbTarget::surface()` [D: without arguments]; the row `surface − 1`; `play_effect_with_volume(sound, pitch, volume)` of step 0 or 1 [D: the pitch travels as integer bits through a callee declared with `s32`] | surface 0 or above 3: the original reads 20 bytes outside the table (before it for 0) [O5: narrowed to 1 to 3; the port panics "climb: no step sound for surface N"; Q-4dS1-12, P2-145. The surface is data-driven: besides three literal offers (1 to 3), the climb base (`ch/climbbase.c:92`, `:96`) offers its style, which its set-up derives from the placement's scale (the 23-bit placement parameter times 0.01) against a preset table; the ROM walk of all 66 placed climb bases (ids 0x16E, 0x1F9; `CASE_CHECKS_W4.md`, Q-4dS1-12) finds every one at 1 to 3, none at the presets' end row, and no code spawns a climb base with a set scale] | the surface as `u8` (the offer's low byte) | none | 1 to 3 | the table | – |
| C2 | `func_8080005C` (both updates) | – | `Stick::y`; `abs_f32(y) < 0.03` → 0, else `remap_clamped_mirrored(y, 0.03, 1, 100, 300)`; `set_target_velocity(Some((0, speed, 0)))` | none | – | none | – | – | – |
| C3 | `func_808000E8` (the three enters), `func_808001D0` = exits `_2`, `_6`, `_10` | – | set-up: `ClimbTarget::kind()` [D: without arguments] 2 → group 3 else 6; yaw mode 3; bounded yaw speed (500, 15), zone max 0 → 0.03, 1 → 1, approach rate 10, collision size (80, 10) [D: all as integer bits]; physics mode 0xA; collision mode 5; `force_camera(0xC)`; backpack pose 4 when apart and free; exit, unless `next_is(CLIMB_CLASS)`: `clear_forced_camera`, `reset_zones`, update mode 1, physics mode 2, collision mode 1, `reset_size`, backpack pose 3 when apart and free [D: `int` without `return`; the exits call it without arguments] | none | – | none | – | – | – |
| C4 | `func_80800258`, `func_80800298` | float 0 | countdown ← `Rng::next_unit() × range + base`; moving: `abs_f32(target_velocity_y) > 0` or yaw ≠ ideal yaw | none | – | none | – | – | – |
| C5 | idle (0x4F): `_0` enter, `_1` update; getter `_3` | words 0, 1, float 0 | enter: the **main** player's position, `ClimbTarget::bottom`; unless `previous_is(CLIMB_CLASS)`: ideal yaw ← `yaw_towards_point(main position, bottom)` (`None` as 0.0) [D: the yaw travels as integer bits through an `s32`], `apply_ideal`; `use_ability(0x40)`; loop 0xB2 (2.64 s); update mode 1; C3; word 1 ← 1; C4(1, 0.5); word 0 ← 0; update: `reset_fall_height`; phase 0: countdown − `delta()`, ≤ 0 → once smooth 0xB1 (2.96 s), phase 1; 1: stopped → loop 0xB2, C4(3, 4), phase 0; C2; moving → 0x50; tail | none | – | none | – | – | – |
| C6 | move (0x50): `_4` enter, `_5` update; getter `_7` | word 1 | enter: loop 10 (0.9 s), update mode 3, duration range (0.3, 1.5), speed range (100, 300, 0.6, 0.4), C3; update: `reset_fall_height`; C2; C1 step 0 at 0.25, step 1 at 0.75; not moving and vy < 30 → 0x4F; position; going down and `bottom_y == y` → stand (1); `top_exit() == 2`, going up and `top_y == y` → `climb_exit_point` `Some(p)` → `drone_state(JumpTo(p))`, `None` → forced jump (0x51); tail | none | `bottom_y`, `top_y` compared exactly with y (the collision holds the player on them) | none | – | – | – |
| C7 | locked (0x9E): `_8` enter, `_9` update; getter `_11` | – | enter: loop 0xB2, update mode 1, C3, physics mode 7 [D: `int` without `return`]; update: no control lock (`ControlLocks::top()` 0) [D: without arguments] → 0x4F; `set_state` [D: `int` without `return`] | none | – | none | – | – | – |
| C8 | (the updates' tail, C5, C6) | word 1 | A pressed → jump (5); word 1 = 0 → stand (1); word 1 ← 0; `set_state` | none | – | none | – | – | – |
| C9 | `_12` interrupt (all three tables) | word 1 | `CLIMB` → word 1 ← 1, `set_reply(1)`, `set_state(NONE)`; other → `answer_interrupt` | none | – | none | – | – | – |

## 3. State

| Original | Kind | Rust |
|---|---|---|
| `D_808008C0` (3 rows of 20 bytes) | initialised data | `ClimbSounds { rows }` (T1) in `StateTables` (drone.md T11), read from the ROM (D-11); the rows' first halfword is not read (O10) |
| `D_808008FC`, `D_8080090C`, `D_8080091C` | function pointers | getters as `match` (the last table's fifth entry is NULL: not a script) |
| scratch word 0, word 1, float 0 | state | `ClimbIdlePhase` (T2), `climbable_held` [O1: 0/1], `idle_countdown` |

## 4. Types

```rust
/// T1. A row of the climb sounds (ROM).
pub struct ClimbSoundRow { pub sound: i16, pub steps: [(f32, i32); 2] }
pub struct ClimbSounds { pub rows: Vec<ClimbSoundRow> }
/// T2. Scratch word 0 [O2: literals 0, 1].
#[repr(u32)] pub enum ClimbIdlePhase { Holding = 0, LookingAround = 1 }
```

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `play_climb_step(world, player, step: usize)` | ported (pointer arithmetic → row index, O14) | C1 | preferred |
| F2 | `func_8080005C` | `climb_by_stick` | ported | C2 | preferred |
| F3 | `func_808000E8` | `set_up_climb` | ported | C3 | preferred |
| F4 | `func_808001D0`, `_2`, `_6`, `_10` | `climb_exit` | merged (the three exits are the call with the player passing [D]) | C3 | preferred |
| F5 | `func_80800258`, `func_80800298` | `start_idle_countdown`, `climbing_moves -> bool` | ported | C4 | preferred |
| F6 | `_0`, `_1`, `_3` | `climb_idle_enter`, `_update`, `climb_idle_hook` | ported | C5 | fixed |
| F7 | `_4`, `_5`, `_7` | `climb_move_enter`, `_update`, `climb_move_hook` | ported | C6 | fixed |
| F8 | `_8`, `_9`, `_11` | `climb_locked_enter`, `_update`, `climb_locked_hook` | ported | C7 | fixed |
| F9 | `_12` | `climb_interrupt` | ported | C9 | fixed |
| F10 | – | `climb_tail(world, player, next) -> PlayerStateId` | new helper (two sites; the flag's clear stays in it, after the tests, O7) | C8 | preferred |

19 functions: 16 items (one merge of four) plus one helper; none deferred or dropped.
`ClimbBounds = PlayersState + StateMachineWorld + PlayerInputWorld + PlayerWorld +
AppearanceWorld + PlayerEffectsWorld + PlayerCollisionWorld + MovementWorld + AbilitiesWorld +
CameraWorld + StateTablesWorld`.

## 6. The cut

One file `states/climb.rs` (19 functions, all under 40 lines).

## 7. Idioms

- C1: `let row = sounds.rows.get(surface.wrapping_sub(1) as usize).unwrap_or_else(|| panic!(…))`.
- C5: `yaw_towards_point(..).unwrap_or(0.0)` as the original (the callee stores 0.0).
- C6: the exact float comparisons as written (`==`), with a comment that the collision holds the
  player at the ends.

## 8. Names (N …)

N1 **climb idle**, **climb move**, **climb locked** (`state_hook.md` §4); N2 **climbable held**
(word 1), **look around** (the idle's animation 0xB1); N3 **climb session** (class 0xA, T13).

## 9. For the specification and the adapter

- Getters by `Call::address_of`, overlay `bsclimb`.
- Specials: surfaces 1 to 3 (and 0, 4 as the panic cases, port side only); stick y 0.03 and
  next to it, ±1; kinds 2 and other; previous / next state of class 0xA and not; countdown 0
  and one delta; target velocity y 0 and both signs; vy 30 and next to it; y equal to the bottom
  and top and next to them; top exit 2 and other; exit point `Some` / `None`; control lock 0 and
  not; interrupt `CLIMB` and another; word 1 set and clear.
- Stubs: `set_state`, `drone_state`, `climb_exit_point`, the camera calls, `Rng::next_unit`,
  `use_ability`; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays in `overlays`, runner
  I20, allowed by `"<overlay>:*"`).
- Adapter: `ClimbSounds` from the overlay data.

## 10. Considered and rejected

- Reading the out-of-table row for surface 0 as the original: it reads another object's bytes
  (the overlay's preceding data), which the port does not hold; narrowed with a panic (O5;
  P2-145: the placed data never offers another surface).
- A silent default for surface 0 and above 3 with a DEVIATIONS row (Q-4dS1-12 (b)): rejected
  by P2-145.
- One update for idle and move: the states differ in the tests and the sounds.

## 11. Open questions

- **Q-4dS1-12 (O5; to 4c-4 and wave 5, the offering actors):** which surfaces does
  `ClimbTarget::offer` receive? The step sound has rows for 1 to 3 only; 0 or above 3 reads
  outside the table. Options: (a) narrow to 1..3 and panic with a message (the actors pass
  1 to 3; the wave-5 actors that offer confirm); (b) give 0 and the rest a silent default (a
  DEVIATIONS row). Recommended (a); assumed (a).
  **Answered (2026-11-18, P2-145):** (a), narrowed to 1..3 with the panic message of C1; the
  O5 statement (C1) names the climb base's placement scale as the data-driven source, and the
  ROM walk (66 placements, all 1 to 3) closes it.

## 12. Checks

Brief §10 ticked; 19 functions once; stop points none; O5 narrowing (C1, Q-4dS1-12); wraps
none; O1, O2, O5, O7, O10, O14 cited; declarations compile (`src/climb.rs`).
