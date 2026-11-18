# Plan: `actors::transformations::vehicle_swim` (from `bs/tntswim.c`, `bs/vanswim.c`, decomp `dd255b2`)

Group decisions G1 to G12, the calls table and the group's questions:
`detonator.md` §0 (G…), §5 "Calls", §11.

## 1. Summary

The water states of the detonator and the van: sink (entering water at
speed), tread water, swim, and the rest and drone states while
swimming. The two TUs are the same code with the other family's session,
interrupt and state ids (4d §6.1: 12 of 12 functions copied); the
detonator's tread and swim updates also test the detonation request.

Shape (G11, fixed by 4d §6.1, form preferred here): one module
`transformations::vehicle_swim` whose hooks are generic over a parameter
type `V: SwimVehicle<W>` (the session, the interrupts, the state ids, the
detonation test); two zero-sized types `DetonatorSwim` and `VanSwim`
implement it; each original getter stays a getter (`detonator_*_hook`,
`van_*_hook`) returning the hooks instantiated with its vehicle.

## 2. Contract (ids C…)

Every row covers the pair (tntswim / vanswim); "D/V" marks a difference.
No wrap. Random draws: C1 (one `next_unit`), C6 (two `next_unit` per
frame, the first only when the frame counter test passes: the `&&`
short-circuits). Stop points: none (no conversion; `remap_clamped`'s
division by a literal range).

| C | Original (both TUs; callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (C6) | – | `water_found`; if so: `next_unit() > 0.5` → `model_point` else `model_point_2` (`func_80092C00` / `C24`), `air_bubble_emitter(pos, 0)`, `set_velocity_box(−60, −100, −60, 60, 0, 60)`, `spawn(1)` | none | – | – | emitter as `EmitterId` | – |
| C2 | `func_808000B0` (C8) | – | stick zone position, zone; `set_target_speed(0)` or `lerp(position, 30, 200)` | none | – | zone 0 / not | – | – |
| C3 | `func_80800114` (K&R; enter hooks C6, C8, C9, C10) | – | D/V session enter; `previous_has(IN_WATER)`; if not: gravity 100, terminal 133.33, `set_collision_mode(3)` | none | – | previous in / out of the trait | – | – |
| C4 | `func_80800174` (K&R; exit hooks) | – | `next_has(IN_WATER)`; if not: `reset_terminal_velocity`, `reset_gravity`, `set_collision_mode(1)`; then D/V session leave | none | – | – | – | `int` without `return` (G5) |
| C5 | `func_808001CC` exit, `func_80800200` enter, `func_808002D0` update, `bstntswim_entrypoint_0` / `bsvanswim_entrypoint_0` getter (sink: 0x111 / 0x11D) | float 0 (sink speed) | exit: `reset_fall_limits` [G4], `set_collision_mode(1)`, D/V session leave; enter: D/V session enter, gravity 0, terminal −399.99, collision mode 3, `set_approach_rate(2.0)`, `cancel_held_jiggy_dance`, `height_above_water`, animation loop smooth (0xE7, 6.5 G3), sink speed := `remap_clamped(height, 40, 1000, −300, −1200)`, vertical velocity, modes; update: position + 60 up, `air_bubble_emitter(pos, 20)`, velocity box ±30, spawn 1; sink speed < 0: += `max_f32(abs × 0.1, 50)`, vertical velocity; stable → tread; not in water → D/V land idle; vertical velocity ≥ 0 → tread; D/V session update; `set_state` | none | – | – | – | `01CC` declared `s32` without `return` (G5) |
| C6 | `func_8080042C` enter, `func_8080049C` update, `func_808005FC` / `_808005E8` exit, `_entrypoint_1` getter (tread: 0x10F / 0x11B) | – | enter: C3 [G4], animation loop smooth (0xE7, 6.5), modes, yaw velocity bounded (500, 5 G3), target speed 0; update: frame-counter test `frame_counter(7)` 0 and `next_unit < 0.5` → `ripples_at_player(1)`; again (a second draw) → C1; mark 0.01 → `play_voice_random(0x46F, 0.85, 1.15, 16000, 16000)`; zone 1 → swim; not in water → land idle; **D only:** `detonation_requested` → `DETONATOR_DETONATE`; `medium` water-surface and A → D/V jump-out; D/V session update; `set_state`. Exit: C4 [G4] | none | – | – | – | – |
| C7 | `func_80800630` / `_8080061C` enter, `func_808006E4` / `_808006D0` update, `func_80800830` / `_80800808` exit, `_entrypoint_2` getter (swim: 0x110 / 0x11C) | – | enter: C3, animation loop smooth (0xE8, 0.8 G3), `set_root_bone(2)`, duration range (0.3, 1.5), speed range (30, 200, 0.8, 0.45), yaw update type 3, yaw velocity bounded (500, 5), turn mode 1, physics type 2; update: animation controller [G4], marks 0.38 / 0.88 → `splash_at_feet(1 / 0)`, 0.2 / 0.7 → `play_voice_random_pitch(0x40C, 0.9, 1.1 G3)`, C2, zone 0 → tread, not in water → land idle, **D only** detonation, surface and A → jump-out, D/V session update, `set_state`. Exit: C4 [G4] | none | – | – | – | – |
| C8 | `func_80800864` / `_8080083C` exit, `func_8080088C` / `_80800864` enter, `func_808008B4` / `_8080088C` update, `_entrypoint_3` getter (rest while swimming: 0x64 / none) | – | `leave_rest` [G4], C4; C3 [G4], `enter_rest`; `update_rest` [G4 in tntswim; vanswim passes the player] → tread; D/V session update; `set_state` | none | – | – | – | `08B4`, `088C` declared `int`/`s32` without `return` (G5); **the van's getter has no row: no caller in the game** |
| C9 | `func_8080090C` / `_808008E4` enter, `func_80800934` / `_8080090C` update, `func_8080095C` / `_80800934` exit, `_entrypoint_4` getter (drone while swimming: 0x63 / none) | – | C3 [G4], `drone_enter`; `drone_update` [G4], D/V session update; `drone_exit` [G4], C4 | none | – | – | – | **the van's getter has no row: no caller in the game** |

Exceptions: O6, O7, O8 none. C5's update reads and writes the scratch
float before the decisions; no stop point between stores.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x16C (`unk16C`) | the state's scratch | view `sink_speed_mut` (T2) |
| the ten hook tables (`D_808009B0` … `D_808009F0`, `D_80800980` … `D_808009C0`) | tables of functions | the getters' `match` (R-hook) |
| trait bit 1 of the state table | 4c-3's `StateTraits` | `StateTraits::IN_WATER` (P; Q-4dT1-3) |

No global, no static, no state memory of its own (the van's memory is the
van session's, U3; these states only run inside it).

## 4. Types (ids T…)

Declared in `workers/p4d/t1/src/vehicle_swim.rs`.

```rust
/// T1 (fixed form, G11) [4d §6.1]. What differs between the two TUs.
pub trait SwimVehicle<W> {
    /// The states this vehicle hands over to (N1).
    const TREAD: PlayerStateId;
    const SWIM: PlayerStateId;
    const LAND_IDLE: PlayerStateId;
    const JUMP_OUT: PlayerStateId;
    /// The family's session (`bstnt_entrypoint_3/2/4`, `bsvan_entrypoint_1/0/3`).
    fn enter_session(world: &mut W, player: PlayerSlot);
    fn leave_session(world: &mut W, player: PlayerSlot);
    fn update_session(world: &mut W, player: PlayerSlot);
    /// The family's interrupt hook (`bstnt_entrypoint_10`, `bsvan_entrypoint_8`).
    fn interrupt(world: &mut W, player: PlayerSlot);
    /// The drone state's interrupt (`_bsdrone_entrypoint_3`, `bsvan_entrypoint_9`).
    fn drone_interrupt(world: &mut W, player: PlayerSlot);
    /// The detonator's extra test in tread and swim: `Some(DETONATOR_DETONATE)` when
    /// `detonation_requested`; the van: always `None` (no call).
    fn detonation(world: &mut W, player: PlayerSlot) -> Option<PlayerStateId>;
}
pub struct DetonatorSwim;   // impl<W: DetonatorBounds> SwimVehicle<W>
pub struct VanSwim;         // impl<W: VanBounds> SwimVehicle<W>

/// T2 (fixed) [O3]. +0x16C: the sink's vertical speed.
fn sink_speed_mut(scratch: &mut StateScratch) -> &mut f32;   // floats[0]

/// T3. `SwimBounds`: `PlayersState` and the 4c traits of C1 to C9 (the
/// vehicle's own bounds come with its `impl`).
```

## 5. Functions (ids F…)

Each generic hook carries both originals' aliases; the two updates that
differ (C6, C7) are one generic item whose difference is
`SwimVehicle::detonation` (4d §6.1: "copies that differ" — the
difference is a parameter, so both aliases stay on the generic item and
its doc names the difference).

| F | Originals (tntswim; vanswim) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `func_80800000`; `func_80800000` | `spawn_swim_bubbles` | merged (duplicates) | C1 | fixed |
| F2 | `func_808000B0`; `func_808000B0` | `apply_swim_stick_speed` | merged (duplicates) | C2 | fixed |
| F3 | `func_80800114`; `func_80800114` | `enter_water<W, V>` | merged (copies, V) | C3 | fixed |
| F4 | `func_80800174`; `func_80800174` | `leave_water<W, V>` | merged (copies, V) | C4 | fixed |
| F5 | `func_808001CC`, `_80800200`, `_808002D0`; the same three | `sink_exit`, `sink_enter`, `sink_update` `<W, V>` | merged (copies, V) | C5 | fixed |
| F6 | `func_8080042C`, `_8080049C`, `_808005FC`; `_8080042C`, `_8080049C`, `_808005E8` | `tread_enter`, `tread_update`, `tread_exit` `<W, V>` | merged (copies, V; the update differs by `detonation`) | C6 | fixed |
| F7 | `func_80800630`, `_808006E4`, `_80800830`; `_8080061C`, `_808006D0`, `_80800808` | `swim_enter`, `swim_update`, `swim_exit` `<W, V>` | merged (as F6) | C7 | fixed |
| F8 | `func_80800864`, `_8080088C`, `_808008B4`; `_8080083C`, `_80800864`, `_8080088C` | `rest_exit`, `rest_enter`, `rest_update` `<W, V>` | merged (copies, V) | C8 | fixed |
| F9 | `func_8080090C`, `_80800934`, `_8080095C`; `_808008E4`, `_8080090C`, `_80800934` | `drone_enter`, `drone_update`, `drone_exit` `<W, V>` | merged (copies, V) | C9 | fixed |
| F10 | `bstntswim_entrypoint_0` to `_4` | `detonator_sink_hook`, `detonator_tread_hook`, `detonator_swim_hook`, `detonator_swim_rest_hook`, `detonator_swim_drone_hook` | ported | C5 to C9 | fixed |
| F11 | `bsvanswim_entrypoint_0` to `_4` | `van_sink_hook`, `van_tread_hook`, `van_swim_hook`, `van_swim_rest_hook`, `van_swim_drone_hook` (the last two: "No caller in the game (decomp dd255b2)") | ported | C5 to C9 | fixed |
| F12 | – (the vehicles' `interrupt` and `drone_interrupt` in the getters) | `vehicle_interrupt_hook<W, V>`, `vehicle_drone_interrupt_hook<W, V>` | thin hooks (G6) | – | fixed |

48 originals: 48 planned as 29 items (19 merged pairs: F1 to F9 hold
the 38 hook and helper originals; the ten getters stay ten items), split
0, deferred 0, dropped 0.

Calls not in `detonator.md` §5:

| Original | Rust | Level |
|---|---|---|
| `func_80096544`, `func_80096500` | `PlayerCollision::water_found`, `medium()` water-surface test | 1 |
| `func_80092C00`, `func_80092C24` | `PlayerModel::model_point`, `model_point_2` (4c-5 F4) | 1 |
| `func_8009FBB0`, `func_8009FC34`, `func_8009FD24` | 4b `subsystems::effects`: `air_bubble_emitter(player, pos, depth)`, `ripples_at_player(player, kind)`, `splash_at_feet(player, on)` (R-up, 4b-4 F141 to F144) | 4 |
| `func_800961AC` | `PlayerCollisionWorld::set_collision_mode` (4c-4) | 4 |
| `func_800A046C`, `func_800A3298` | `cancel_held_jiggy_dance`, `height_above_water` (4c-3, 4c-2; R-up) | 4 |
| `func_8008CA4C`, `baanim_setDurationRange`, `func_8008C9F0`, `yaw_setUpdateType`, `baphysics_set_type` | `PlayerAnimation::set_root_bone`, `set_duration_range`, `set_speed_range`; `Yaw::set_update_type`; `Physics::set_type` | 1 |
| `mlAbsF` | `f32::abs` | lib |

## 6. The cut

One file `actors/transformations/vehicle_swim.rs` (about 200 lines): T1,
the two vehicle types and their `impl`s, T2, helpers F1 to F4, the five
states' generic hooks, the ten getters, F12. The mapping puts tntswim in
`detonator::states` and vanswim in `van::states`; 4d §6.1 moves both
here (the mapping's module paths of the 48 functions change: a row for
the mapping update, Q-4dT1-8).

## 7. Idioms

- **The getters instantiate:** `Some(tread_update::<W, DetonatorSwim>)`;
  the `match` is the R-hook form of 4d §4.1 with the vehicle chosen by
  the getter, not by a runtime value.
- **C6's two draws**: the frame-counter test and the draw are evaluated
  twice in sequence, each `&&` short-circuiting; keep two separate `if`s
  (the second draw happens even when the first succeeded).
- **The detonation test's place** in C6/C7: after "not in water", before
  "surface and A"; `if let Some(next) = V::detonation(world, player)`.

## 8. Names (ids N…)

| N | Original | Name |
|---|---|---|
| N1 | states (to 4c-3, Q-4dT1-3) | `DETONATOR_TREAD_WATER` 0x10F, `DETONATOR_SWIM` 0x110, `DETONATOR_SINK` 0x111, `DETONATOR_SWIM_DRONE` 0x63, `DETONATOR_SWIM_REST` 0x64; `VAN_TREAD_WATER` 0x11B, `VAN_SWIM` 0x11C, `VAN_SINK` 0x11D |
| N2 | vocabulary | **sink** (the first state in water, speed from the height of the fall), **tread water**, **swim**, **vehicle** (the parameter) |
| N3 | sounds 0x46F, 0x40C | `TREAD_SOUND`, `STROKE_SOUND` (P) |
| N4 | `func_80800114`, `func_80800174` | `enter_water`, `leave_water` |

## 9. For the specification and the adapter

- Two specification files (`tntswim.toml`, `vanswim.toml`), one per
  overlay; the same port items run under each with its vehicle.
- **Stubs:** the sessions (D: `bstnt_entrypoint_2/3/4`, V:
  `bsvan_entrypoint_0/1/3`) are calls into another overlay: stubs in this
  specification (the port's call through `V::…` is a stub at the
  original's address).
- **Bands:** C5 sink speed −50 and around (the `max` switches), 0; height
  40 and 1000; C6 `next_unit` 0.5 and neighbours; frame counter values
  with bit pattern 7 set / clear; zone 0, 1, 2.
- **Getters:** `Call::address_of` per script; the van's rest and drone
  getters' cases exist (the functions do), with a note that no row reaches
  them.

## 10. Considered and rejected

- **A struct of function pointers as the parameter:** a hook is a
  `fn(&mut W, PlayerSlot)` and cannot carry a value; the parameter must be
  a type (monomorphised), hence a trait with constants.
- **Two modules, the copies as helpers:** 4d §6.1 fixes one module.
- **Separate entry points for C6/C7 per vehicle:** the difference is one
  call guarded by the parameter; two items would repeat 20 lines each.
- **Dropping the van's dead getters:** they are original entry points
  with code; kept with the "no caller" note (as L6's flashbaddie).

## 11. Open questions

- **Q-4dT1-8 (to the mapping's owner).** The 48 functions of
  `bs/tntswim.c` and `bs/vanswim.c` move from `detonator::states` /
  `van::states` to `transformations::vehicle_swim` (4d §6.1). Recommended:
  update the mapping when the unit is ported.
  **Answered (2026-11-18, P4-17):** the mapping is edited when the unit is ported (`transformations::vehicle_swim`).

## 12. Checks

- [x] The C of all 48 functions read; each once in §5.
- [x] Contract complete; no stop point; draws named.
- [x] Bands (§9).
- [x] Pointers: none; the tables are code.
- [x] Closed sets: none new (state ids are constants).
- [x] No `&mut` output.
- [x] Types grepped (swim, vehicle: none in the crates or 4d scratch).
- [x] One representation (one module, one parameter trait).
- [x] No long function; ≤ 3 parameters.
- [x] Repeated blocks: the whole TU pair (merged).
- [x] Names §8.
- [x] No initialised data, bodies or quoted C.
- [x] Declarations compile: `workers/p4d/t1/src/vehicle_swim.rs`.
