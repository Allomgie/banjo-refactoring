# Plan: `actors::bosses::grunty::fireball` (from `ch/grunty/fireball.c`, `ch/grunty/fireballbig.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-5 (2026-12-22):** names aligned to main at `3c78a01` (record `claude-workspace/wave5/coord/plancheck/PC_5b-5.md` §4): `PlayerWorld::{player_position_of, is_present}`, the light calls as services methods (`LightServices`' names), the flag views (`kind_value`, `kind_latch`), the narrow services (§5), the two ids into `bt_game_content::actor_ids`. `DROP_TO` (0x9B) is not yet in the catalogue on main (M5); `impl KindState for Motion` comes with 5b-1 U1 (M1). Ported with or after 5b-4's `hag1` unit, which declares `hag1::messages::CAST` (Q-PC5-5, D-W5-68); PC_5b-5 §7.

Read with `klungo.md` §0. Grunty herself is 5b-4's (`hag1`); her
messages are 5b-4's names (Q-5b4-1, P1-03): 0x0A is the module constant
`hag1::messages::CAST` (0x0A has no global name, P1-01), 0x9B the global
`DROP_TO` (not yet in the catalogue on main: the first ported user, this
unit or 5b-4's `hag1`, adds `Message::DROP_TO`; PC_5b-5 M5). The bare
`CAST` below means `hag1::messages::CAST`, declared by 5b-4's `hag1`
unit; this unit is ported with or after it (Q-PC5-5, D-W5-68).

## 1. Summary

Grunty's two fireballs, one module with two kinds (the mapping's
`merge_with` and its note "one implementation with size/homing
parameter"):

- **small** (0x4F2): held (state 1) until `CAST` launches it at a
  player's position (the argument: slot and speed); it flies straight
  with a fire trail and a flickering light and bursts into a ring of ten
  particles on a wall hit or a shot.
- **big** (0x4F6): the same, but it keeps the target slot, homes in on
  the player until within a radius sent with `CAST`, and `DROP_TO` makes
  it fall to a height and vanish (state 3); its trail scales with it and
  its hit shakes harder.

The two first updates are the same, the bursts differ only in the ROM
rows, the trails in the particle sizes and rows: three merged functions
with both aliases. The updates and the message hooks differ in kind and
stay separate.

## 2. Contract (ids C…)

`s` small, `b` big.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | s `chgruntyfireball_entrypoint_0`, b `chgruntyfireballbig_entrypoint_0` | – | – | – | the two descriptors (update, alt. nothing `func_80102EC0`, draw `draw_nothing_with_model`, handlers, first update, spawn, message) |
| C2 | s, b `func_8080000C`; first update | light word | light := none; `set_ignored_hit_sources(0x40)` | – | **merged** (two aliases) |
| C3 | s `func_80800030`; update | – | `update_loop_sound(true)`; 1 → C7; 2 → `move_actor(0x400007)` hit wall → rumble (1.0, 0.18), shake (22, 0.8), C6; else C7; **`update_light`** | – | – |
| C4 | b `func_80800030`; update | position, fall speed | `update_loop_sound(true)`; 1 → C7; 2 → C8, then as C3 with rumble (1.2, 0.22), shake (24, 0.84); 3 → C7, height −= fall speed·dt, fall speed += 800·dt, at or below `drop_to` → delete; **`update_light`** | – | – |
| C5 | s `func_80800130`; message | velocity, state | `CAST` → collidable on, `start_animation(2)`, target := `predicted_position(slot, 0)` + 50 up, velocity := target − position at the speed's length, the launch cue; `SHOT` → C6; `ACTIVATED` → **`create_light`**; reply 1; others 0 | – | the slot is the argument's high half (`(u16)`) |
| C6 | s `func_80800260`, b `func_8080034C`; C3–C5, C9 | light word | collidable off; the burst cue; `add(10)`; ten particles at 36° steps, each at a random 60..80 (`next_float_in` in order); light → `fade_out_light(1.5, 2)`; delete | – | **merged** (the rows a parameter); **[D]** no return (small) |
| C7 | s `func_808003D8`, b `func_808004C4` | – | a fire particle at the position (size a); the velocity set to length 100, negated, added to the position: a second particle (size b) | – | **merged**: sizes (1.0, 0.8) small, (scale·1.2, scale·0.8) big; **[D]** the small passes the sizes as bit patterns and the actor as an integer |
| C8 | b `func_80800590`; C4 | ids 8..0, bit 20, velocity | not `kind_latch` and the slot `is_present`: target := `player_position_of(slot)` + 50 up; within `homing_radius` (squared) → latch; else the angles to the target, velocity := those angles at its length | – | **[D]**: the angles are written into a two-float array (the third lands beyond it, unread) |
| C9 | b `func_808001B4`; message | ids 8..0, motion, state, light | `CAST` → slot := bits 24..16 (nine bits), `homing_radius` := the message's float value, collidable on, state 2, target := `player_position_of(slot)` + 50 up, velocity at the speed, the cue, reply 1; `SHOT` → C6, reply 1; `ACTIVATED` → **`create_light`**, reply 1; `DROP_TO` → state 3, `drop_to` := argument (as float), fall speed −150, light → fade out (1.5, 2), reply 1; others 0 | – | – |

`update_light` (p; C3, C4, O7: the same two calls): a light → position,
colour by the frame's parity (`masked(1)`). `create_light` (p; C5, C9,
O7): `allocate`, position, radii (the kind's pair).

Exceptions: O7 merges on C2, C6, C7; [D] on C6, C7, C8 (Q-5b5-5).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| local block (both) | game state | `Motion` (R-motion; moved by the steps) with the views of T1 |
| `speed`'s word (+0x24) | game state | the light id: an O3 view by bit pattern (P2-08; Q-5b5-17); main has no named view of the word, so the module keeps a private one over `Motion::speed` (`f32::to_bits` / `from_bits`; Q-PC5-4, D-W5-67) |
| big: anchor words (+0x18..+0x20) | game state | `homing_radius`, `drop_to`, `fall_speed` (O3) |
| big: ids 8..0, lifecycle bit 20 | game state | the target slot (main's `ActorIds::kind_value`), "stopped homing" (main's `LifecycleFlags::kind_latch`) |
| the sounds, scripts, colours, radii | initialised data | `FireballData` per kind (K6) |

## 4. Types

Declarations: `workers/p5/g5b5/src/grunty_fireball.rs` (compiled):
`FireballMotion` (T1, O3 views; the light by bit pattern), `Launch`
(T2: the `CAST` argument; documented for 5b-4's sender),
`FireballData` (T3), `state::{HELD, FLYING, FALLING}`.

## 5. Functions (ids F…)

`<W>` is the narrow `FireballServices: ActorWorld + ContentWorld` (5-0
§3.5, amendment 2026-12-20; rule 19a for direct calls); what it reaches
is the stand-ins' list `BossWorld` + `LightingWorld` + `PhysicsWorld` +
`KindValue` + 5-0's `kind_latch` (the last two are main's flag
accessors, not world traits; the light calls are services methods named
as `subsystems::effects::lights::LightServices` names them). The ids
0x4F2 and 0x4F6 (spawned by Grunty) are constants in
`bt_game_content::actor_ids` (5-0 §4.3), added by whichever of this unit
and 5b-4's `hag1` unit comes first (D-W5-68).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chgruntyfireball_entrypoint_0`, `chgruntyfireballbig_entrypoint_0` | `small_info`, `big_info` | ported (2) | C1 |
| F2 | `func_8080000C_chgruntyfireball`, `_chgruntyfireballbig` | `first_update` | **merged** (2 aliases) | C2 |
| F3 | `func_80800030_chgruntyfireball` | `small_update` | ported | C3 |
| F4 | `func_80800030_chgruntyfireballbig` | `big_update` | ported | C4 |
| F5 | `func_80800130_chgruntyfireball` | `small_on_message` | ported | C5 |
| F6 | `func_80800260_chgruntyfireball`, `func_8080034C_chgruntyfireballbig` | `burst(world, actor, &FireballData)` | **merged** | C6 |
| F7 | `func_808003D8_chgruntyfireball`, `func_808004C4_chgruntyfireballbig` | `trail(world, actor, sizes, &FireballData)` | **merged** | C7 |
| F8 | `func_80800590_chgruntyfireballbig` | `home_in` | ported | C8 |
| F9 | `func_808001B4_chgruntyfireballbig` | `big_on_message` | ported | C9 |

13 originals: 7 ported as they are (two entry points, two updates, two
message hooks, the homing), 6 merged into 3; none deferred or dropped.

## 6. The cut

One file `actors/bosses/grunty/fireball.rs`; helpers `update_light`,
`create_light` (p). The kinds pass their `FireballData` (the ROM rows)
to the merged functions.

## 7. Idioms

- **The light id lives in the float word the move steps call speed**
  (Q-5b5-17): store it by bit pattern; never as a float value.
- **The big fireball's fall speed starts negative**: it rises first.
- **`DROP_TO`'s height is the integer argument converted to a float.**

## 8. Names

`small`, `big`; `Launch`; `FireballMotion::{homing_radius, drop_to,
fall_speed}`; `state::{HELD, FLYING, FALLING}` (all p).

## 9. For the specification and the adapter

The adapter maps the local block as `Motion` with the light word as an
integer, the big one's ids bits and lifecycle bit 20. Each kind's tests
cover both aliases of the merged functions.

## 10. Considered and rejected

- **One update and one message hook with a kind parameter**: the big
  one's arms (homing, falling, the slot in nine bits, the float radius)
  are not in the small one; parameters would hide two behaviours.
- **The light in a field of its own**: the oracle compares the word.

## 11. Open questions (ids Q…)

- **Q-5b5-17 (against 4b's move steps, Q-5b1-2's `Motion`). Both
  fireballs keep their light id in `Motion::speed`'s word.** If the
  steps 0x400007 read the speed, they read the id's bits as a float.
  Recommendation: an O3 view by bit pattern (`f32::from_bits`), faithful
  either way; 4b states whether the steps read the word. Planned so.
  **Answered (2026-12-12, P2-08):** O3 view by bit pattern, as planned;
  4b names the view of `Motion::speed`'s word (part A's work item).
- **Q-5b5-18 (with 5b-4). `CAST`'s argument layout** (slot in the high
  half, speed in the low; the big one keeps nine bits of the slot) and
  `DROP_TO`'s (an integer height) are stated here for 5b-4's sender;
  `CAST` also carries a float value (the homing radius) read through
  the framework's `value()`. Recommendation: 5b-4 checks its sender
  against T2; no change planned here.
  **Answered (2026-12-12, P4-03):** no change here; 5b-4 checked its
  sender against T2 and the layouts agree (`hag1/attacks.md` §6.4).

Questions of the plan check 5b-5 (`PC_5b-5.md` §6):

- **Q-PC5-4. The bit-pattern view of `Motion::speed`'s word** (the
  light id, §3): Q-5b5-17's answer said 4b names it; main has none.
  Recommendation: a private O3 view in this module.
  **Answered (provisional, D-W5-67, 2026-12-22):** a private view over
  `Motion::speed` (`f32::to_bits` / `from_bits`); no core item.
- **Q-PC5-5. Names shared with 5b-4**: the fireballs import
  `hag1::messages::CAST` (0x0A, declared by the sender's module, P1-01)
  and share `DROP_TO`, `PARTY_DEFEATED` and the ids 0x4F2/0x4F6 (5b-4's
  `attacks.md` names the ids as module constants). Recommendation: port
  this unit with or after 5b-4's `hag1` unit; the ids go to
  `actor_ids` in whichever unit comes first.
  **Answered (provisional, D-W5-68, 2026-12-22):** this unit is ported
  with or after 5b-4's `hag1` unit; the ids 0x4F2/0x4F6 go to
  `bt_game_content::actor_ids` in whichever unit comes first (5-0 §4.3).

## 12. Checks

- [x] 13 functions; merges justified (O7: the same calls in the same
  order, only data or sizes differ).
- [x] Declarations compiled.
- [x] Names against 5b-4's `CAST`, `DROP_TO`.
- [ ] Not checked: the [D] items' assembly; whether 4b's steps read the
  speed word (Q-5b5-17; P2-08 keeps the bit-pattern view either way).
