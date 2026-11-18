# Plan: the talon torpedo — `actors::player::states::kazooie::talon_torpedo` (S4 unit 3; from `bs/kaz/torpedo.c`, decomp dd255b2)

The group's progress note, cut, state names and questions are in
[kazooie.md](kazooie.md). Callee names and reach: [CALLEES.md](CALLEES.md).

## 1. Summary

Kazooie as the talon torpedo (sent off by Banjo, steered by the stick
in water and in the air): eight states sharing one session — the start
(0x153), the swim (0x154), the boost above 48 % of the top speed (0x159),
the spin after a hit (0x15A), the hurt reaction (0x168), the rest and
drone wrappers (0x155, 0x156) and the return to Banjo (0x158, which
re-attaches her and restores the pair). Against 4c-6's `TalonTorpedo`
block (`shoes.md` F25 to F27: time, bends, mode, spin rate; its enter,
leave and update) as the brief says. Part of U1's family
(`KazooieBounds`); the session does **not** call U1's
`enter_kazooie_state` (the torpedo has its own). One random draw (the
bubble trail's size in water). No stop point. No family memory.

## 2. Contract (ids C)

Common rows as U1 §2.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bskaztorpedo` (C12, C14) | r speed | `speed × 100 / 1500` (the percentage of the top speed) | none | – | none | – | – | – |
| C2 | `func_80800034_bskaztorpedo` (C12, C14) | r word 0, B, the torpedo's time; w word 0 | word 0 set, or B pressed, or `TalonTorpedo::time_left` = 0.0 → word 0 := 1, `request_regroup` (4c-1, no arguments: asm checked, the callee takes none) | none | – | none | – | – | – |
| C3 | `func_8080009C`, `func_808000CC_bskaztorpedo` | r water | `set_modes(1, bounded, 3, 0xF)`; the pitch, roll and yaw rates (water: 220/3.5, 120/1.8, 290/5; air: 250/2.8, 250/2.8, 350/3.5) | none | – | none | – | – | – |
| C4 | `func_8080016C`, `func_8080024C_bskaztorpedo` | r stick x, y, frame time, water, yaw ideal | roll ideal := `remap_clamped(x, −1, 1, −45, 45)`; yaw ideal += `remap_clamped(x, −1, 1, turn, −turn) × delta` (turn 260 in water, 350 in air). Pitch ideal: y < 0 → `remap_clamped(y, −1, 0, 275, 360)`, else `(y, 0, 1, 0, 85)` | none | – | none | – | – | – |
| C5 | `func_808002E0_bskaztorpedo` (C12, C14, the drone) | r water, A, contact, speed, pitch, yaw; w float 0 (thrust), the torpedo's mode, spin rate, bends; gravity | water: gravity 0, terminal −4000, drag 0.85, thrust float 0; air: gravity −1800, terminal −4000, drag 0.93, thrust float 0 × 0.05. A held: mode 3, float 0 := 225, halved on `contact`; else mode 2, float 0 := 22.5. C3's rates; spin rate `remap_clamped(speed, 0, 1500, 300, 1200)`; bend targets: 0.75 × the signed pitch difference (ideal − pitch) and 0.75 × the signed yaw difference. In water a bubble trail of size `remap_clamped(float 0, 0, 225, rng(5, 10), 60)` | none | – | none | – | – | – |
| C6 | `func_80800508` (`leave_talon_torpedo_session`), `func_808005F0_bskaztorpedo` (`enter_…`) (every exit, every enter) | r next / previous state's trait 2; w the torpedo block, stick zones, collision, model, first person, eggs, words 0, 1, float 0 | leave (next state without trait 2): torpedo pose 0, root bone 3, collision mode 1, `reset_fall_limits`, pitch and roll ideals 0, pitch and roll rates reset, `pop_zones`, `reset_size`, offset 0, 4c-6 `leave_talon_torpedo`, breath mode 1, egg option 1 off, first-person options (4, off), `set_first_person(1)`, hit spheres reset. Enter (previous without trait 2): pose 1, 4c-6 `enter_talon_torpedo`, float 0 := 0, root bone 0x6A, gravity 0, terminal −399.99, collision mode 9, approach rate 2, `push_zones`, zone maxima 0.12 and 1, size (70, 40), hit spheres (sphere 0 radius 70, 1 and 2: 0), offset 50, breath mode 4, C3's rates, first person (mode 2, follows the body, eggs blocked, options (4, on)), `set_bytes_54(0, 0)`, egg option 1 on, words 0, 1 := 0. **This order** (O7) | none | trait 2 of the state table (name proposed to 4c-3: `TALON_TORPEDO`) | none | – | – | – |
| C7 | `func_8080078C_bskaztorpedo` (C12, C14, the rest) | r Banjo's slot and position, stable, water; w words 0, 1 | stable on land → word 0 := 1. With Banjo (`slot_of_transformation(0xA)` not −1): both positions 50 higher; word 1 set and squared distance below 14400 → word 0 := 1, word 1 := 0; word 1 clear and above 22500 → word 1 := 1 (hysteresis 120 / 150) | none | the slot −1 as `None` (O4) | none | – | – | – |
| C8 | `func_8080088C`, `func_808008D4`, `func_80800A34_bskaztorpedo` (the interrupt hooks: `8D4` of six tables, `A34` of the boost's) | r interrupt, its position, word; w reply, state, word 0 | `8D4`: 0x50 → interrupt 0x71 to Banjo's slot, `place(position)`, `set_state(0x158)`, reply 2; 0x6F → reply 1; 0x21 → `88C(0)`; 0x1F, 0x20, 0x24, 0x2D, 0x2E, 0x4E, 0x51, 0x52 → `88C(1)`; 0x88 → word 0 := 1, reply 2; others → `answer_interrupt`. `88C(kind)`: the hit's origin (`func_800995B8`, 4c-2), then not in 0x15A → `set_state(0x15A)`, reply 2. `A34`: flag 0x35 clear → `8D4` **first**; then the hit codes (the eight and 0x21) → reply 2, others → `8D4` (again) | none | interrupt codes; flag 0x35 is 4c's | none | – | – | `A34` runs `8D4` twice for a non-hit code when flag 0x35 is clear (the original's: kept) |
| C9 | `func_80800AF0`, `func_80800B34`, `func_80800BA0_bskaztorpedo`, `bskaztorpedo_entrypoint_0` (0x153, the start) | w root motion, float 0, thrust | exit: root motion 1, C6 leave, float 0 := 225, thrust 225 (4c-4 F19 `_2`). Enter: C6 enter, the start animation from 0.2308, C3's modes, target velocity none, velocity none, root motion 2. Update: at 0.9424 → 0x154 | none | – | none | – | getter | – |
| C10 | `func_80800BF8`, `func_80800C20`, `func_80800CAC_bskaztorpedo`, `bskaztorpedo_entrypoint_1` (0x154, the swim) | – | exit: `stop_sequence`, C6 leave. Enter: C6, C3's modes, the swim loop, duration and speed ranges, update mode 2, `start_sequence(IDLE)`. Update: `update_talon_torpedo`, C7, C4, C5, C2; C1 above 48 → 0x159 | none | – | none | – | – | – |
| C11 | `func_80800D48`, `D70`, `DA4`, `bskaztorpedo_entrypoint_2` (0x155, rest); `func_80800E04`, `E2C`, `E54`, `bskaztorpedo_entrypoint_3` (0x156, drone) | – | rest: `leave_rest` then C6 leave; C6 enter, `enter_rest`, velocity none; `update_rest` true → 0x154, then `update_talon_torpedo`, C7. Drone: `drone_exit` then C6 leave; C6 enter, `drone_enter`; `update_talon_torpedo`, C5, `drone_update` | none | – | none | – | – | – |
| C12 | `func_80800E98`, `EE8`, `F08`, `FB4_bskaztorpedo`, `bskaztorpedo_entrypoint_4` (0x158, the return; interrupt `func_80099AA8`) | r Banjo's slot, position; w goto target, float 2 (the spin angle); Banjo's state | `E98`: the goto target := Banjo's position 50 higher. Exit: C6 leave. Enter: C6, the return loop, modes (physics 0), collision 6, goto reset, a goto setter (0.6), `E98`, `start_goto`, `set_bytes_54(0, 0)`, `set_first_person(1)`, float 2 := 0. Update: `E98`; the model's bone overrides: weight 1, bone 0x6A turned by float 2; a voice at the loop's two marks; float 2 += 1200 × delta; a bubble trail (40); arrived (`_bamovegoto_entrypoint_4`): the splash (`run_script` on the air-bubble emitter at the position, ROM record), `mark_leaving(slot)`, `set_party_mode(1)`, Banjo: `set_duo_state(1)`, `set_transformation(1)`, `set_byte_3e(1)`; `set_word(0)`, `reset_health_display` (4b-4, argument 0), a sound; Banjo in 0xED → his state 0x84 and return; else his expression 1 | none | – | none | Banjo's slot: **−1 reaches `E98`'s position read: panic** `"talon torpedo return: no Banjo"` (glitch candidate) | the record by symbol (O14) | – |
| C13 | `func_808011A4_bskaztorpedo` (C14) | r hit sphere position | an emitter from slot 0x24, three `run_script` in a chain at the position (three ROM records) | none | – | none | – | records by symbol | – |
| C14 | `func_8080123C`, `1268`, `12DC_bskaztorpedo`, `bskaztorpedo_entrypoint_5` (0x159, the boost; interrupt `A34`) | w flag 0x35, float 1 | exit: flag 0x35 cleared, C6 leave. Enter: C6, the boost animation from 0.5 (playback 3), C3's modes, flag 0x35 set, float 1 := 0. Update: as C10's with C13 before C2; C1 below 43 → 0x154 | none | – | none | – | – | float 1 (stored 0, never read) |
| C15 | `func_80801380`, `13B4`, `1400_bskaztorpedo`, `bskaztorpedo_entrypoint_6` (0x15A, the spin) | r spin step, lock | exit: `end_spin_out` (no arguments: the player in a0, asm checked), torpedo mode 2, C6 leave. Enter: C6, mode 4, `start_spin_out(0x134, 1.8, 0, 1)`. Update: bubble trail (80, 1); `spin_out_step` = 2 → locked: 0x155, else 0x154 | none | – | none | – | – | – |
| C16 | `func_80801484`, `14F8`, `1614_bskaztorpedo`, `bskaztorpedo_entrypoint_7` (0x168, hurt) | r interrupt word, hit origin; w yaw, physics | exit: brief invulnerability, `enable_marker_collision`, `open_eyes`, yaw := the drawn yaw applied, facing 1, mode 2, C6 leave. Enter: C6, mode 4, `HitReaction::select(word)`, the hurt animation, a step sound, the yaw towards the hit origin applied, roll and pitch ideals 0, speed from `HitReaction`, velocity along it, modes, `disable_marker_collision`, `close_eyes`. Update: bubble trail (80, 1); `open_eyes` at 0.5; stopped → 0x154 | none | – | none | – | – | – |

Bugs and quirks: `func_808011A4_bskaztorpedo` declares the position
`f32[2]` (a matching artefact); the callee writes three floats and
`run_script` reads three: a `Vec3` in the port. `func_808014F8` declares
the two positions as scalars (`f32 self_pos`, `target_pos`) and passes
their addresses: the callees write vectors over the stack's pads
(artefact): `Vec3` in the port, the porter confirms with the assembly.
The yaw and the bone override's values as the C.

Exceptions: O6: none new. O7: C6's order. O8, O9: none. O13: C5's draw
is the core RNG (`Rng::next_float_in`, through `EngineWorld::rng_mut`):
the RNG's state is part of the case.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C word 0 | end requested | `torpedo_end_requested` (+ `_mut`) |
| +0x160 word 1 | far from Banjo (hysteresis) | `torpedo_far` |
| +0x16C float 0 | thrust | `torpedo_thrust_speed` |
| +0x170 float 1 | the boost's (stored 0 only) | `torpedo_boost_spare` |
| +0x174 float 2 | the return's spin angle | `torpedo_return_spin` |
| the four particle records | ROM content | `SoloStateTables::{torpedo_splash, torpedo_boost: [_; 3]}` (U1 T3) |

No memory; L1: no `unknown_<offset>` touched.

## 4. Types (ids T)

T1: U1's `SoloStateTables` gains the four records [fixed, Q-4dS4-3, P1-03: held in `StateTables::solo`].
No new type; the torpedo's mode bytes (2, 3, 4) are 4c-6's `set_mode(u8)`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bskaztorpedo` | `fn speed_percent<W>(world, player) -> f32` | ported | C1 | fixed |
| F2 | `func_80800034_bskaztorpedo` | `fn check_torpedo_end<W>(world, player)` | ported | C2 | fixed |
| F3 | `func_8080009C`, `func_808000CC_bskaztorpedo` | `fn set_torpedo_modes<W>`, `fn set_torpedo_rates<W>` | ported | C3 | fixed |
| F4 | `func_8080016C`, `func_8080024C_bskaztorpedo` | `fn steer_yaw_and_roll<W>`, `fn steer_pitch<W>` | ported | C4 | fixed |
| F5 | `func_808002E0_bskaztorpedo` | `fn torpedo_thrust<W>(world, player)` | ported | C5 | fixed |
| F6 | `func_80800508`, `func_808005F0_bskaztorpedo` | `leave_talon_torpedo_session`, `enter_talon_torpedo_session` (§4.1's session names) | ported | C6 | fixed |
| F7 | `func_8080076C_bskaztorpedo` | `fn update_torpedo_block<W>` (4c-6 `update_talon_torpedo`) | ported | C10 | fixed |
| F8 | `func_8080078C_bskaztorpedo` | `fn track_banjo<W>(world, player)` | ported | C7 | fixed |
| F9 | `func_8080088C`, `func_808008D4`, `func_80800A34_bskaztorpedo` | `fn torpedo_hit<W>(…, kind: i32)`, `torpedo_interrupt`, `torpedo_boost_interrupt` | ported | C8 | fixed |
| F10 | `func_80800AF0`, `B34`, `BA0`, `bskaztorpedo_entrypoint_0` | `talon_torpedo_start_exit`, `_enter`, `_update`, `talon_torpedo_start_hook` | ported | C9 | fixed |
| F11 | `func_80800BF8`, `C20`, `CAC`, `bskaztorpedo_entrypoint_1` | `talon_torpedo_exit`, `_enter`, `_update`, `talon_torpedo_hook` | ported | C10 | fixed |
| F12 | `func_80800D48`, `D70`, `DA4`, `bskaztorpedo_entrypoint_2` | `talon_torpedo_rest_exit`, `_enter`, `_update`, `_hook` | ported | C11 | fixed |
| F13 | `func_80800E04`, `E2C`, `E54`, `bskaztorpedo_entrypoint_3` | `talon_torpedo_drone_exit`, `_enter`, `_update`, `_hook` | ported | C11 | fixed |
| F14 | `func_80800E98_bskaztorpedo` | `fn aim_at_banjo<W>(world, player)` | ported | C12 | fixed |
| F15 | `func_80800EE8`, `F08`, `FB4`, `bskaztorpedo_entrypoint_4` | `talon_torpedo_return_exit`, `_enter`, `_update`, `_hook` (interrupt: U2's thin `kazooie_interrupt_later`) | ported | C12 | fixed |
| F16 | `func_808011A4_bskaztorpedo` | `fn boost_particles<W>(world, player)` | ported | C13 | fixed |
| F17 | `func_8080123C`, `1268`, `12DC`, `bskaztorpedo_entrypoint_5` | `talon_torpedo_boost_exit`, `_enter`, `_update`, `_hook` | ported | C14 | fixed |
| F18 | `func_80801380`, `13B4`, `1400`, `bskaztorpedo_entrypoint_6` | `talon_torpedo_spin_exit`, `_enter`, `_update`, `_hook` | ported | C15 | fixed |
| F19 | `func_80801484`, `14F8`, `1614`, `bskaztorpedo_entrypoint_7` | `talon_torpedo_hurt_exit`, `_enter`, `_update`, `_hook` | ported | C16 | fixed |

48 functions, all ported (no duplicates: every pair of near copies
differs in a call); none merged, split, deferred or dropped. The arrival
part of F15's update is a private `fn rejoin_banjo(…)` (split for
length, §6).

## 6. The cut

One file `states/kazooie/talon_torpedo.rs` (692 lines of C). The longest
functions are F5 (44 lines of C) and F15's update (38, the arrival in a
helper); no function passes 50.

## 7. Idioms

- Banjo's slot: `Option<PlayerSlot>` from 4c-1's `slot_of_transformation`
  (−1 → `None`); the readers of the position `expect` with the panic
  message of C12 (N-1).
- The calls on Banjo's player (his state, duo state, transformation) take
  his slot; `set_state` on another slot is 4c-3's (the same method).
- The hysteresis in C7 keeps the C's redundant inner test (the same
  value); written once.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/kaz/torpedo` | `states::kazooie::talon_torpedo` (the mapping's) | fixed |
| N2 states | 0x153 `KAZOOIE_TORPEDO_START`, 0x154 `KAZOOIE_TORPEDO`, 0x155 `KAZOOIE_TORPEDO_REST`, 0x156 `KAZOOIE_TORPEDO_DRONE`, 0x158 `KAZOOIE_TORPEDO_RETURN`, 0x159 `KAZOOIE_TORPEDO_BOOST`, 0x15A `KAZOOIE_TORPEDO_SPIN`, 0x168 `KAZOOIE_TORPEDO_HURT` | preferred (Q-4dS4-4) |
| N3 4c names | trait 2 `UNDERWATER` (S3's name, P1-06; `TALON_TORPEDO` yields: the trait marks every state under water), declared by 4c-3 in `StateTraits`; flag 0x35 `TORPEDO_BOOSTING` (P), declared by 4c-2 in `PlayerFlagId` (P1-05) | fixed |

## 9. For the specification and the adapter

- Stubs: 4c-6's torpedo functions and setters (`time_left`, `set_mode`,
  `set_spin_rate`, `set_bend_targets`, enter, leave, update),
  `request_regroup`, the party calls of C12 (4c-1), the knockback and
  spin calls, `drone_*`, `*_rest`, the RNG (state in the case), the
  particle calls, the camera-free first-person setters, the bubble trail.
- Thresholds: C1 at 48 and 43 (±1 ulp of the speed); C7's squared
  distances 14400 and 22500; the stick at −1, 0, 1; the marks 0.9424,
  0.5; `time_left` 0.0 and the smallest positive.
- Special values: Banjo's slot −1 (the panic) and present; Banjo in 0xED
  and not; flag 0x35 set and clear with each interrupt group (C8: the
  double dispatch); previous / next states with and without trait 2.

## 10. Considered and rejected

- **A `TorpedoMode` enum for 4c-6's byte:** 4c-6 declares `set_mode(u8)`;
  S4 passes its literals.
- **Folding `A34`'s double dispatch:** it changes the reply for a non-hit
  interrupt while flag 0x35 is clear (two answers); kept.

## 11. Open questions

U3's are the group's (kazooie.md §11): Q-4dS4-1 (4c-6's direct calls:
the torpedo's enter, leave and update reached through `AbilitiesWorld`),
Q-4dS4-4 (names). Checked, no question: the session's entry calls 4c-6's
`_4` and its exit `_2`, which 4c-6 F26 names `enter_talon_torpedo` and
`leave_talon_torpedo` (they agree, unlike the wall walk's, Q-4dS4-9).
Answered 2026-11-18: Q-4dS4-1 by P2-100 ((a)), Q-4dS4-4 by P1-04 ((P)
into 4c-3's block); trait 2 is `UNDERWATER` (P1-06).

Demands: on 4c-1 (`PartyWorld`): `request_regroup`, `mark_leaving`,
`set_party_mode`, `set_duo_state`, `slot_of_transformation` (exist in
4c-1's crate); on 4c-6: `enter_talon_torpedo`, `leave_talon_torpedo`,
`update_talon_torpedo` as `AbilitiesWorld` methods (Q-4dS4-1); on 4c-5:
`bubble_trail`, `set_torpedo_pose`, `set_root_bone`, the breath's
`set_mode` (its names); on 4b-4: `spawn_player_air_bubbles` (F141) and
`reset_health_display` (F43) as named.

## 12. Checks

- [x] All 48 functions read in full; each in one §5 row.
- [x] The two argument-less calls checked in the assembly (`func_800F9BC4`
      takes none; `_baspin_entrypoint_1` gets the player in a0).
- [x] One random draw stated (O13); no stop point.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/talon_torpedo.rs`).
- [ ] Not checked: the stack layout of `func_808014F8`'s two scalar
      "vectors" (the porter's assembly review).
