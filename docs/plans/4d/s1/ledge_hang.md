# Plan: `player::states::ledge_hang` (from `bs/ledge.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0 (T10 the rest additions, T11 the tables, T13
the class). Callees: `CALLEES.md`. State names: `state_hook.md` §4.

## 1. Summary

The pair (and Banjo alone) hanging from a ledge: six states of one session (class 2) —
**grab** (0xA8), **hang** (0xA6, with random fidgets from two ROM tables), **shimmy** (0xA7,
sideways along the ledge by the stick), **pull up** (0xAA), Kazooie's **attack** from the ledge
(0xA9) and the **rest** while hanging (0x18F, which wraps the rest family's shared functions
through `PlayerStatesWorld`). The session's start and end switch the collision to the ledge
mode, the hit spheres, the camera, the floor tint and the shadow.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000`, `func_808003D0`, `func_80800410`, `func_80800450` (the tests) | – | attack: not split up and B pressed; pull up: A pressed and `ledge_room_clear`; still hanging: collision mode 7 and `LedgeGrab::state()` ≠ 4; shimmying: `horizontal_speed() > 0` | none | the probe state compared with 4 | none | – | – | – |
| C2 | `func_80800040` (`func_808004A8`, attack update) | word 0 | stick distance 0 → zero vector; else angle in view, `LedgeGrab::yaw`, `signed_angle_difference`, `abs_f32`, folded above 90, below 10 → zero vector (word 0 kept); else word 0 ← 1 if the difference is negative else −1; vector y 0, `set_xz_direction_keep_y(ledge yaw − direction × 90, lerp(distance, 40, 200))` | none | word 0 signed | none | – | – | – |
| C3 | `func_80800238` (every enter), `func_80800324` (static), `func_808001A8` (every exit) | words 0, bytes +0x168, +0x169 | enter, unless `previous_is(class 2)`: hit spheres `save`, sphere 0 radius 32 height 30, sphere 1 radius 28 height 30, collision mode 7, ideal yaw ← ledge yaw, `apply_ideal`, word 0 ← 0, sound countdown 2 and index 0, backpack pose 4 when apart and free, `set_state_camera(0x15)`, floor tint mode 3, shadow off; exit, unless `next_is(class 2)`: spheres `restore`, collision mode 7 → 1, backpack pose 3 when apart and free, `clear_forced_camera`, floor tint −1, shadow on | none | – | none | – | – | – |
| C4 | `func_80800334` (shimmy update, twice) | bytes | countdown − 1 (wrapping; the old value tested); was 0 → countdown ← `Rng::next_int_in(1, 3)`, the sound at the index (`LedgeTables::fidget_sounds`), index + 1 wrapping at 3, `play_voice_with_volume(sound, Rng::next_float_in(0.8, 1.0), 10000)` | none | the bytes as `u8`; the countdown's 255 is overwritten at once | `u8` decrement | – | the table | – |
| C5 | `func_80800488`, `func_808004A8`, `func_808004D8` | – | `set_velocity(None)` [D: the integer 0 as the vector]; `set_velocity(Some(C2))`; ideal yaw ← ledge yaw | none | – | none | – | – | – |
| C6 | attack (0xA9): `func_80800504`, `func_80800540`, `func_808005E0`; getter `_0` | – | enter: C3, animation by word 0's sign (left / right), once smooth 1.3 s, modes, C5 none, expression 1, sphere 2 radius 30 height 10; update: face the ledge; stopped → 0xA6; two effect marks; after 0.6329 the timer: a shimmy vector non-zero → 0xA7, pull up → 0xAA, attack → 0xA9, Z → fall; not still hanging → fall; exit: C3, expression 0, sphere 2 radius 0 | none | – | none | – | – | – |
| C7 | pull up (0xAA): `func_8080072C`, `func_80800764`, `func_808007F4`; getter `_1` | – | enter: C3, animation once smooth 1.7 s, modes (physics frozen), collision mode 8, root motion 2, C5 none, the dynamic camera's target mode 6; update: two voice marks, face, stopped → stand (1); exit: C3, collision mode 1, root motion 1 | enter: a player without a dynamic camera reads through NULL in 4b's `set_target_mode` [bug rule: panic "ledge: pull-up without a dynamic camera"; A: not reached, every player in play has one] | – | none | – | – | – |
| C8 | grab (0xA8): `func_808008F4`, `func_808009C8`, exit `func_808008D4`; getter `_2` | – | enter: C3, animation once smooth 0.8 s, modes, C5 none, the voice by the previous state (fall 0x2F or other); update: C5 shimmy, face; after 0.3: pull up, shimmying → 0xA7, attack, Z; stopped → 0xA6 | none | – | none | – | – | – |
| C9 | shimmy (0xA7): `func_80800AA0`, `func_80800AE0`, `func_80800B70`, exit `func_80800AC0`; getter `_3` | word 0 | enter: C3, loop by direction (1.0 s), modes (update mode 2), duration range 0.2 to 2, speed range (40, 200, 1.5, 0.65); update: C5 shimmy, face, the animation for the direction when another runs, effect marks 0.15, 0.65, C4 at 0.22, 0.72; not shimmying → 0xA6; pull up; attack; Z; not still hanging → fall | none | – | none | – | – | – |
| C10 | hang (0xA6): `func_80800CF4`, `func_80800D24`, `func_80800D78`, `func_80800EE0`, `func_80800F0C`, `func_80800F70`; getter `_4` | words 1, 2 | next from table: position ≥ length → 0, the byte at the position, + 1; Banjo (10) → Banjo's table (5) else the pair's (8); set fidget: leave the old (1: backpack pose 1 unless apart; 3, 4: `set_expression_after(0, 0.2)`), store, start the new (1: expression 0, animation 0x52 1.8 s, backpack pose 5 unless apart; 2: 0x55 4.5 s; 3: expression 1, 0x56 5 s; 4: expression 1, 0x52 2 s); enter: C3, modes, C5 none, words 2, 1 ← 0, fidget 1; update: C5 shimmy, face; fidgets 1, 2, 4: stopped → next fidget; 3: squawk at 0.007, effect + rumble at 0.1983 or 0.2302, effects at 0.2502, 0.376, 0.4095, 0.4495, 0.5395, stopped → next; shimmying → 0xA7; pull up; attack; Z; not still hanging → fall; exit: fidget 0, C3 | none | the table bytes as fidgets (O2) | none | ROM bytes (the tables' own values) | the tables | – |
| C11 | rest (0x18F): `_5`, `_6`, `_7`; getter `_8` | – | enter: C3, C5 none, `enter_rest_with(false)` (PSW, T10); update: `update_rest_with(false)` → 0xA6; `set_state`; exit: `leave_rest` (PSW), C3 | none | `_bsrest_entrypoint_19`'s NULL is `false` | none | – | – | – |
| C12 | getters `_0` to `_4`, `_8` | – | – | none | `_8`'s table has two NULL rows beyond the scripts | none | scripts 0 to 3 | – | the NULL rows |

## 3. State

| Original | Kind | Rust |
|---|---|---|
| `D_80801340` (s16 × 4), `D_80801388` (u8 × 8), `D_80801390` (u8 × 8) | initialised data | `LedgeTables` (T2) in `StateTables` (drone.md T11), read from the ROM; read lengths 3, 8, 5 (the code's) |
| `D_80801348` to `D_808013A8` | function pointers | getters as `match` |
| scratch words 0, 1, 2; bytes +0x168, +0x169 | state | views (O3): `shimmy_direction` (signed), `fidget` (T1), `fidget_position`, `sound_countdown`, `sound_index` |

## 4. Types

```rust
/// T1. Scratch word 1 and the tables' bytes [O2: the switch's cases 0 to 4; other values stored only].
pub struct LedgeFidget(pub u32); // NONE 0, SWING 1, LOOK 2, SQUAWK 3, SWING_TALKING 4 (P)
/// T2. The overlay's tables (ROM).
pub struct LedgeTables { pub fidget_sounds: Vec<i16>, pub pair_fidgets: Vec<u8>, pub banjo_fidgets: Vec<u8> }
```
`StateClass` constant `LEDGE_CLASS` (2): drone.md T13.

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000`, `func_808003D0`, `func_80800410`, `func_80800450` | `wants_ledge_attack`, `wants_pull_up`, `still_hanging`, `shimmying` | ported | C1 | preferred |
| F2 | `func_80800040` | `shimmy_vector(world, player) -> Vec3` (the out-parameter returned) | ported | C2 | preferred |
| F3 | `func_80800238`, `func_808001A8`, `func_80800324` (static) | `enter_ledge_session`, `leave_ledge_session`, `reset_fidget_sound` | ported | C3 | preferred |
| F4 | `func_80800334` | `play_fidget_sound` | ported | C4 | preferred |
| F5 | `func_80800488`, `func_808004A8`, `func_808004D8` | `set_hang_velocity(Option<&Vec3>)`, `apply_shimmy`, `face_ledge` | ported | C5 | preferred |
| F6 | `func_80800504`, `func_80800540`, `func_808005E0`, `_0` | `ledge_attack_exit`, `_enter`, `_update`, `ledge_attack_hook` | ported | C6 | fixed |
| F7 | `func_8080072C`, `func_80800764`, `func_808007F4`, `_1` | `pull_up_exit`, `_enter`, `_update`, `pull_up_hook` | ported | C7 | fixed |
| F8 | `func_808008F4`, `func_808009C8`, `_2` | `ledge_grab_enter`, `_update`, `ledge_grab_hook` | ported | C8 | fixed |
| F9 | `func_808008D4`, `func_80800AC0` | `ledge_exit` | merged (identical bodies) | C8, C9 | preferred |
| F10 | `func_80800AA0`, `func_80800AE0`, `func_80800B70`, `_3` | `shimmy_animation`, `shimmy_enter`, `_update`, `shimmy_hook` | ported | C9 | fixed (hooks) |
| F11 | `func_80800CF4`, `func_80800D24`, `func_80800D78`, `func_80800EE0`, `func_80800F0C`, `func_80800F70`, `_4` | `next_fidget_from`, `next_fidget`, `set_fidget`, `ledge_hang_exit`, `_enter`, `_update`, `ledge_hang_hook` | ported | C10 | fixed (hooks) |
| F12 | `_5`, `_6`, `_7`, `_8` | `ledge_rest_exit`, `_enter`, `_update`, `ledge_rest_hook` | ported | C11 | fixed |
| F13 | – | `ledge_tail(world, player, next, hanging_test) -> PlayerStateId`; `play_squawk_cues` | new helpers (the four updates' shared tail: pull up, attack, Z, the grip; the squawk's cue list as in `stand.md` §7) | C6, C8 to C10 | preferred |

40 functions: 39 items (one merge) plus two new helpers; none deferred or dropped. The
interrupt entry is `ledge_answer_interrupt` (`func_80099B94`). `LedgeBounds = PlayersState +
StateMachineWorld + PlayerStatesWorld (+ S1's T10) + PlayerInputWorld + PlayerWorld +
AppearanceWorld + PlayerEffectsWorld + PlayerCollisionWorld + CameraWorld + StateTablesWorld`.

## 6. The cut

One file `states/ledge_hang.rs` (40 functions, ~430 lines in Rust estimated). The 70-line hang
update becomes the fidget `match` (arms `1 | 2 | 4` and `3`) and `ledge_tail`. The grab's update
tests pull up, shimmying, attack, Z in that order and has no grip test: `ledge_tail` takes the
shimmy result as `next` first (O7: each test overwrites `next`, the order is the original's per
state; the grab's "stopped → hang" comes after the tail, kept in the caller).

## 7. Idioms

- C2's two early returns with the zero vector: `return Vec3::ZERO` (word 0 untouched on those
  paths).
- C4: `let old = countdown; countdown = old.wrapping_sub(1); if old == 0 { … }`.
- C10's leave/start `match`es: the fall-through from 1 into 2's `break` is nothing.
- The session tests: `previous_is(table, LEDGE_CLASS)` / `next_is(…)`.

## 8. Names (N …)

N1 **grab**, **hang**, **shimmy**, **pull up**, **ledge attack**, **ledge rest** (`state_hook.md`
§4); N2 **ledge session** (class 2); N3 the fidgets (T1, P: from their animations' cues); N4
**shimmy direction** (word 0: 1 right, −1 left, as the stick's side, P).

## 9. For the specification and the adapter

- Getters by `Call::address_of`, overlay `bsledge`; `func_80800324` is static (no symbol):
  observed through C3.
- Specials: previous / next state of class 2 and not; apart with the backpack free or not;
  stick distance 0, angle differences at 10, 90, 170 and next to them, both signs; probe states
  4 and others; collision modes 7 and others; countdown 0, 1, 255; sound index 0 to 2; fidgets
  0 to 4 and 5 (O2: stored without animation); table positions at the lengths; Banjo and the
  pair; every cue mark; timers 0.3, 0.6329; the rest's result both ways.
- Stubs: `set_state`, `Rng` (`next_int_in`, `next_float_in`), the camera calls, PSW's rest
  methods, `ledge_room_clear`; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- Adapter: `LedgeTables` from the overlay data.

## 10. Considered and rejected

- Merging `func_808008D4` and `func_80800AC0` into `leave_ledge_session`: they are separate
  addresses in the getter tables and the session end is called by four other exits; one exit
  wrapper keeps the getters' items distinct from the helper.
- A shared cue list with `stand.md`'s long fidget: the marks and sounds differ (other family).

## 11. Open questions

None new. The rest calls use T10 (drone.md); the tables Q-4dS1-9.

## 12. Checks

Brief §10 ticked; 40 functions once; stop point none; bug rule: C7's camera (panic message);
wraps: C4's `u8` decrement; O2, O3, O7, R-states (rest via PSW) cited; declarations compile
(`src/ledge_hang.rs`).
