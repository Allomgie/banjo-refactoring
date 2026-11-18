# Plan: `actors::player::collision::knockback`, being knocked back (from `overlays/ba/bounce.c`, `overlays/ba/react.c`, `overlays/ba/spin.c`; decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1).

## 1. Summary

What the hurt states of 4d use when the player is hit:

- The hit reaction (+0xEC): which entry of the overlay's reaction table
  (ROM data: a kind, a class, a vertical speed, a gravity, a horizontal
  speed) the current hit uses.
- The knockback (+0x28): saves gravity and terminal speed, then either
  throws the player on an arc to a point (reaction kinds 0xE and 0x10)
  or pushes it away from the attacker; a phase tells the states when the
  flight is over; leaving restores the physics and tells the attacker.
- The spin-out (+0x118): turns to the attacker and spins the model a
  number of turns over a fixed time.

Shape: block methods for stores and the table lookup (level 1), world
functions for the rest (they reach the interrupt's words, the
animation, the camera and the attacker).

## 2. Contract (ids C…)

Stop points: C3's `delta_x / flight_time` and `delta_z / flight_time`:
a flight time of 0 gives infinity (no stop) or, with the point straight
above or below, 0/0: the console stops, the port yields NaN (category A
note, DEVIATIONS row; the specification keeps the flight time above 0).
C5's `1 / range_end` (a 4d literal; no stop). C7's integer turns to a
float (no stop). Wraps: none. No random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `bareact_entrypoint_1` (C3, C7, 4d), `_2` (C2, C3, 4d), `_3`, `_4`, `_5` (C3, C7) | `HitReaction` | the table (ROM data, `HitReactionTable`) | the first entry whose kind matches; none matching: the reference stays; the getters read the entry: class, vertical speed, horizontal speed, gravity | kind 0 (the terminator: never matches); **a getter before any match reads through a null reference: panic "no hit reaction" (G, glitch candidate)** |
| C2 | `func_80800008_babounce`, `babounce_entrypoint_1`, `_2`, `_7` (4d) | `Knockback` | `enable_marker_collision` | phase 1 also re-enables the marker's collision; `_2`: class 2 | – |
| C3 | `babounce_entrypoint_4` (4d, 23) | `Knockback`, physics, yaw | `Physics::gravity`, `terminal_velocity`; 4c-2 `CommonState::hit_kind` (Q-4c4-21, P4-10: the owner's name), `play_step_sound` (first or second list), `EyeBlink::close_eyes`; `Interrupt::word(0)`, `value(0)`, `value(1)`; C1; 4c-2 `CommonState::hit_origin`; `Position::get`; `yaw_towards_point` (the yaw and a pitch slot: `None` ⇒ 0); `fall_time`; `subtract`; the physics setters; `StepTimers::set(6, …)`; `set_modes`; `set_physics_mode(WALK_BY_STICK)`; `reset_terminal_velocity`; `Yaw::set_ideal`, `apply_ideal`; `disable_marker_collision` | mode 1 (sound unless the source kind is 3, eyes closed), 2 (the second sound), other (nothing); arc: velocity to reach the point in the fall time; push: away from the attacker at the reaction's speeds, class 2 also the stick's physics | reaction kind 0xE, 0x10, other; mode 0, 1, 2, other (every caller passes a literal, 1 or 2, the van's included: bs/van.c:585, :625; P2-86) |
| C4 | `babounce_entrypoint_3` (4d) | `Knockback` | `set_velocity(None)` (phase 3), `EyeBlink::open_eyes`, `make_invulnerable_briefly` (mode 1), `set_gravity`, `set_terminal_velocity`, `enable_marker_collision`, `send_to_marker(attacker, 0xA1, 0)` | the attacker told and forgotten | attacker none |
| C5 | `babounce_entrypoint_5`, `_6` (4d) | `Knockback` | the animation controller (4c-5's block; `bt_render::animation`'s methods) | the duration from the flight time in phase 3, else the stored one | phase 3 vs other |
| C6 | `babounce_entrypoint_8`, `_9`, `_10` (4d) | `Knockback`, physics | `StepTimers::decrement(6)`, `Physics::velocity`, `set_velocity`, `set_target_speed`, `Player::is_stable`; animation `set_end_and_duration`, `is_stopped`; `Stick::distance` | arc: when the timer runs out, the horizontal motion stops, phase 1, "landed" (1); push: when stable, the same; phase 1 answers 2; other phases 0. `_9`: on landing the landing animation; at 2 done when the animation stopped or the stick moves | phase 0, 1, 2, 3 |
| C7 | `baspin_entrypoint_1`, `_2`, `_3` (4d's vehicle forms) | `SpinOut`; yaw, roll, pitch; the model's yaw | `FirstPerson::mode`; camera `_ncba1p_entrypoint_4`; `make_invulnerable_briefly`; `enable_`/`disable_marker_collision`; `EyeBlink`; `PlayerModel::drawn_yaw`, `set_drawn_yaw`; 4c-5 `Player::set_model_facing` (Q-4c4-21, P4-10: the owner's name); `Interrupt::word(0)`; C1; animation; `play_step_sound`; `hit_origin`; `yaw_towards_point`; physics setters; `set_modes`; `StepTimers::set(11, …)`, `get`, `decrement`; `remap_clamped`, `sin_degrees`; animation `is_at(0.5)` | the model turns by the sine of the eased time over the start yaw, the turns and a half turn; in first person mode 3 the player's yaw follows; done (2) when the timer is 0 and the animation stopped, else 1 | timer exactly 0; turns 0, 255 |

Exceptions to O6: none. O7: none. O8: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0xEC (4 bytes, a pointer into the table) | game state | `HitReaction` (T1) [O14] |
| `D_808000B0_bareact` (react's .data) | initialised data | `HitReactionTable` (ROM content, R-1.10: `MovementData::hit_reactions`) |
| +0x28 (`BaBounce`, 0x20) | game state | `Knockback` (T2) |
| +0x118 (8) | game state | `SpinOut` (T3) |

## 4. Types (ids T…)

```rust
/// T1. +0xEC [O14: an index into the table].
pub struct HitReaction { pub entry: Option<HitReactionRef> }
pub struct HitReactionRef(pub u16);
pub struct HitReactionEntry { pub kind: u8, pub class: u8, pub vertical_speed: f32, pub gravity: f32, pub horizontal_speed: f32 }
/// T2. +0x28.
pub struct Knockback {
    pub duration: f32,             // +0x00
    pub landing_duration: f32,     // +0x04
    pub flight_time: f32,          // +0x08
    pub phase: KnockbackPhase,     // +0x0C [O2 newtype: literals 1 to 3]
    pub mode: u8,                  // +0x0D [O1/O2: 4d's van passes data]
    pub attacker: Option<MarkerId>,// +0x10
    pub saved_gravity: f32,        // +0x14
    pub saved_terminal: f32,       // +0x18
    pub gravity: f32,              // +0x1C
}                                  // +0x0E..+0x0F padding [O10]
pub struct KnockbackPhase(pub u8); // DONE 1, PUSHED 2, THROWN 3
/// T3. +0x118.
pub struct SpinOut { pub turns: u8, pub first_person: u8, pub start_yaw: f32 } // +0x00, +0x01 [O1], +0x04
```

## 5. Functions (ids F…)

All fixed unless P. `KnockbackBounds` = `PlayersState + StateMachineWorld
+ AppearanceWorld + CameraWorld (4b) + ActorCalls + MovementData_ +
FrameClock`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `babounce_entrypoint_0`, `bareact_entrypoint_0`, `baspin_entrypoint_0` | – | dropped (sizes) | – |
| F2 | `bareact_entrypoint_1` to `_5` | `HitReaction::select(&mut self, table: &HitReactionTable, kind: i32)`, `class(&self, table) -> u8`, `vertical_speed`, `horizontal_speed`, `gravity` | ported | C1 |
| F3 | `func_80800008_babounce`, `babounce_entrypoint_1`, `_2`, `_7` | `set_knockback_phase<W>(world, player, phase)`, `Knockback::phase() -> KnockbackPhase`, `knocked_into_air<W>(world, player) -> bool`, `Knockback::set_attacker(&mut self, attacker: Option<MarkerId>)` (4c §5.4.1) | ported | C2 |
| F4 | `babounce_entrypoint_4`, `_3` | `start_knockback<W>(world, player, mode: u8)` with `throw_to_point<W>` and `push_away<W>` (P), `end_knockback<W>(world, player)` | `_4` split; `_3` ported | C3, C4 |
| F5 | `babounce_entrypoint_5`, `_6` | `play_knockback_animation<W>(world, player, animation: AssetId, range_end: f32)`, `play_knockback_animation_with<W>(…, duration: f32, landing: f32)` | ported | C5 |
| F6 | `babounce_entrypoint_8`, `_9`, `_10` | `knockback_step<W>(world, player) -> i32`, `knockback_done<W>(world, player) -> bool`, `knockback_landed<W>(world, player) -> bool` | ported | C6 |
| F7 | `baspin_entrypoint_1`, `_2`, `_3` | `end_spin_out<W>`, `start_spin_out<W>(world, player, animation: AssetId, duration: f32, turns: i32, first_person: i32)`, `spin_out_step<W>(world, player) -> i32` | ported | C7 |

22 originals: 19 ported (one split), 3 dropped. No lifecycle step
(the blocks are only written by 4d's states; Q-4c4-19 applies to
`HitReaction`'s first read).

R-up (§0.3): the F3 to F7 world functions on a `KnockbackWorld` part of
`MovementWorld` for 4d (R-outside, wave 5).

## 6. The cut

`collision/knockback/reaction.rs` (F2), `knockback.rs` (F3 to F6),
`spin_out.rs` (F7). F4's start is about 55 lines with two helpers.

## 7. Idioms

- C3's `yaw_towards_point` returns `Option<f32>`; the arc reads a
  second slot (`aim[1]`) that the original fills with the interrupt's
  value before the fall time: a local pair, no undefined read.
- C6's three answers stay an `i32` (0, 1, 2) as 4d tests them.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | bounce `unk0` … `unk1C` | `duration`, `landing_duration`, `flight_time`, `phase`, `mode`, `attacker`, `saved_gravity`, `saved_terminal`, `gravity` |
| N2 | react entry +0x01, +0x04, +0x08, +0x0C | `class`, `vertical_speed`, `gravity`, `horizontal_speed` |
| N3 | `KnockbackPhase` constants | P |

## 9. For the specification and the adapter

- The adapter maps `HitReaction`'s pointer to the table index (O14).
- Raw values: `phase` 0 to 3; `mode` 0 to 3; `turns` 0, 1, 255.
- Stubs: the interrupt's words, the animation, the camera, the fall
  time (with a value of 0 for the special).
- Specials: the rows' last column.

## 10. Considered and rejected

- An enum for `Knockback::mode`: 4d's van passes its own argument
  (`argdist.py _babounce_entrypoint_4`: literals 1, 2 and one variable).

## 11. Open questions (ids Q…)

- `Knockback::set_attacker` (4c §5.4.1) is confirmed as written: the
  attacker is the marker C4 sends 0xA1 to.
- **Q-4c4-1 rows (O5).** `start_knockback`'s mode as `u8`: literals 1,
  2 and the van's argument (data-driven, 4d `bs/van.c`); stored as its
  low byte. `start_spin_out`'s turns and first-person flag stored as
  their low bytes (literals).
  **Answered (2026-11-18, P2-86):** accepted; the mode is a literal at every call (1, 2; the van passes 2 through a local, bs/van.c:625), not data-driven.

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`bounce.c`, `react.c`, `spin.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (`HitReactionRef` into the reaction table).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (`babounce_entrypoint_4`); no signature
      over about seven parameters.
- [x] Repeated blocks: the launch towards and away share the physics setter sequence with `movement_flight` C5; kept per function (different order).
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/flight.rs`, `cargo
      check`, 2026-11-17).

Not checked: the reaction table's length and which kinds reach the null reference (glitch candidate).
