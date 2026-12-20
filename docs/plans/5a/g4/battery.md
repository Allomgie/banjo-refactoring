# Plan 5a-4 U1: `interactables::battery` (from `ch/factory/battery.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Q-5a4-5 is answered by 6-3 (Q-63-1): messages 1 and 2 to the battery are `Message::POSSESSED` and `Message::RELEASED`. Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name. Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group planner 5a-4; updated at clean points).**
> - **The cut (fixed):** U1 `battery.md` (battery, 22 with Q-5a1-8),
>   U2 `fire_torch.md` (34), U3 `bubble_elevator.md` (bubble elevator,
>   cannon, onion platform: 27), U4 `cable_car.md` (cable car, dumbwaiter:
>   35), U5 `beanstalk_patch.md` (beanstalk patch, coin box, link-pipe fan,
>   UFO generators: 33). 150 + 1 = 151 functions.
> - **Read in full:** all eleven TUs of the group (`beanstalkseed.c`,
>   `bubbleelevator.c` with its header, `cablecar.c`, `dumbwaiterlift.c`,
>   `factory/battery.c`, `fair/coinbox.c`, `fantasy/cannon.c`,
>   `fantasy/onion.c`, `fire/gen.c`, `lagoon/ufoint.c`, `linkpipefan.c`);
>   5-0 `INTERFACE.md`; 5a-1 `door.md`, `lobby_door.md` (the battery
>   door's demand); 5a-2 `switch.rs`; 4a `INTERFACE.md` §4.1 to §4.6; 4c-6
>   `taxi_pack.md` §2, §5; 4d L6 `registry.md` (G3, T9); the callees' rows
>   (`workers/p5/g5a4/out/callees.txt`, 311 callees).
> - **Done:** U1 (this plan, `src/battery.rs`), U2 (`fire_torch.md`,
>   `src/fire_torch.rs`; assembly of the glow getters read), U3
>   (`bubble_elevator.md`, `src/bubble_elevator.rs`, `src/cannon.rs`,
>   `src/onion_platform.rs`; the cannon's K&R helpers read in the
>   assembly), U4 (`cable_car.md`, `src/cable_car.rs`,
>   `src/dumbwaiter_lift.rs`; U3 corrected for Q-5a4-10), U5
>   (`beanstalk_patch.md` and four files), `cargo check` (no errors), the
>   group report (the last section of this file). Open questions
>   Q-5a4-1 to Q-5a4-15.
> - **State: done.** 151 functions in five plans.
> - **Answers applied (2026-12-12):** Q-5a4-1 to Q-5a4-15 (P2-31, P2-12,
>   P2-28, P1-18, P1-03, P1-10, P1-17, P2-26, P1-13, P2-25, P2-24, P1-21,
>   P3-06 with P2-23), P1-24 (`is_spawned`/`collected_state`), P1-07
>   (`TannoyWorld`), P4-08 (entry points 5 and 6 of `ufoint.c`), P4-09
>   (messages 1 and 2); `cargo check` of `g5a4`: see `wave5/APPLY_A.md`.
>   Round 2 (2026-12-13): Q-5a4-13's 4d L5 part answered (APPLY_ROUND2
>   D6, `beanstalk_patch.md` §11, W-12). Open: none.

## 1. Summary

The Grunty Industries battery: a carriable kind (0x28C) that wanders its
territory on a route, shocks the player who touches it, can be stunned
with an egg, driven by the player (`kit::joy`), picked up into the taxi
pack (4c-6, a passenger with its own slot 3 to 6 by placement) and
dropped at its floor's socket, where it sets the floor's flag that opens
5a-1's battery door. 22 functions: the TU's battery part (21) and the
battery's descriptor getter `chfactorybattery_entrypoint_1`, which the
mapping gave to 5a-1 by mistake (Q-5a1-8, answered: it moves here). The
door's three functions and `chfactorybattery_entrypoint_2` stay 5a-1's;
of the shared variables only `floor_flag` (F8) crosses: 5a-1 calls it.

## 2. Contract (ids C…)

No float wrap. Random draws: F15 (`Rng::next_int_in(1, 4)`), F14 (one
`next_float_in`), F18 states 8 and 10 (F15's draw) — the number and order
of draws are behaviour.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Argument domain |
|---|---|---|---|---|---|---|
| C1 | `chfactorybattery_entrypoint_0` | – | – | none | – | – |
| C2 | `func_8080000C` | w position | `world::spatial::prop_search::nearest_prop_position_by_id(world, 0x28C, &position) -> Option<Vec3>` (`gccubesearch_entrypoint_12`; W-13 is on main: the search answers `Option`); copy | none | – | nothing found: `None` → panic (§9; P2-31) |
| C3 | `func_80800050` (0x44) | w ids bits 8..0, scale, rotation y, lifecycle bit 24 | `TaxiPack::state(slot)` (`func_800CB3E0`, the pack in `players().taxi_pack`); by state: 1 → scale 0.45, C20(6), bit 24; 3 → scale, `taxi_pack::start_drop(world, actor, &mut Motion, 4)` (`subaddietaxi_entrypoint_10`); 4 → F11, rotation y, scale, `taxi_pack::start_flight(…, point, 3)` (`subaddietaxi_entrypoint_0`); 6 and others → nothing; then a placed actor (placement 0) stores the slot | none | the slot's low nine bits stored | slot from 4c-6's event (3 to 6); state 4 off the four maps: F11 `None` (panic, §9) |
| C4 | `func_8080019C` | – | queue `taxi_pack::spawn_passenger::<W>` (`subaddietaxi_entrypoint_16`) through `DeferredWorld::deferred_mut().push(hook, &words)` (`chbaddiesetup_entrypoint_6`) with the slot, the point's three words, the yaw's bits, the extra (main's `spawn_passenger` reads the six words in this order) | none | the point and yaw as words (O8) | as 4c-6 hands them |
| C5 | `func_808001F8` (0x95) | w scale, collision scale, lifecycle bits 24, 28..27; state | presentation bit 5 decides (`PresentationFlags::overlay_resident`, the neutral view on main, P1-18, W-2); F12, F10, `taxi_pack::claim(world, actor, slot, …)` (`subaddietaxi_entrypoint_13`) with `BATTERY` and 3, F7, `mark_for_deletion`; F13; C20(own state); off states 3, 4, 5, 13: no territory → C2, `kit::util::assign_territory_here` (`subaddieDll_entrypoint_1`); `kit::route::acquire_route` (`subaddierouteDll_entrypoint_1`) | none | – | the bit's two arms; slot 0 and not; flags set and not |
| C6 | `func_808003C0` | w socket | F7, F9, F11, `distance` | none | the point written only on the floor arm | inside 1000 and not |
| C7–C9 | `func_80800444`, `func_80800480`, `func_808004E8` | – | `current_map` (F9 calls it up to four times, in order), `progress_flag` | none | 0 for another map (F8) | the four maps and others |
| C10 | `func_80800558` [D] | – | F12 (the caller's actor passes through), `progress_flag(0x1B1 + slot)` | none | the flag test is the result (asm: `v0` passes) | slot 0 to 6 |
| C11 | `func_80800580` [K&R] | out point | `current_map`; `set` with the map's literal point | none | – | others: point unwritten, yaw 0 → `None` |
| C12 | `func_80800678` | r ids word | – | none | placement 0x51, 0x5C, 0x63, 0x65 → 3 to 6; placement 0 → bits 8..0; else 0 | every placement |
| C13 | `func_808006E4` | w light (`target_pitch` bits) | `scaled_model_radius` twice; `LightServices::allocate_light` (`subsystems::effects::lights`, `func_800C8A98`); then `set_light_flags(3)`, `set_light_radii`, `set_light_lit(0)` | none | the `LightId`'s number in the float's bits (Q-5-4 (a)) | main's allocation always gives a light (the list grows): no `None` arm |
| C14 | `func_80800760` | r light, state, spark part | `kit::skeleton::drawn_point(…, 4)` (`subaddieskeleton_entrypoint_2`); light set: by state `set_light_colour`, `set_light_position`, `set_light_lit` (`LightServices`); F14's random lerp (`next_float_in`, `bt_core::math::color::lerp_int_rgb`) | none | – | no bone or no light: nothing |
| C15–C17 | `func_808008C8`, `func_80800948`, `func_808009C8` | spark part; sounds; push-out | `Rng::next_int_in(1, 4)`; `play_one_shot_at(…, 0.5)`, `update_loop_sound`; `PlayerWorld::push_out_of_cylinder(main, position, height, 0, radius/4)` | none | – | each state |
| C18 | `func_80800AB8` | state, timer, local `Motion`, blocks 0 and 1, yaw targets, bit 20, spark part, variant (route node) | by state (§7); then C17, C16, C15, C14, `taxi_pack::store_position(world, actor, slot)` (`subaddietaxi_entrypoint_9`) | none | the variant field holds the route node (`unk74_7`, N22) | each state; `case 10` runs into 8 |
| C19 | `func_80801040` | state | §7's message table | **0x29:** the float→int of collision scale × 120, before the store to the marker's `centre.y` (O9) | the low 16 bits stored | collision scale from 4a g3 (finite) |
| C20 | `func_8080130C` | spark part, timer, `Motion::speed`, blocks 0 and 1, bit 20 | by state: 1, 9 timer 6; 6 speed 800, blocks made (R-zero), `SteerResult::reset` on block 1 (`subaddierouteDll_entrypoint_3`), `stop_stun_fx`; 7, 10 `StateMachineWorld::hit(main, 5, …)` from the position (4c's `hit_from_point`, `func_800F7A2C`), timer 1; 8 bit 20 off, part 0, timer 0, `stop_stun_fx`; 5 F8, set the floor flag and `0x1B1 + slot`, then 13: `set_collidable(false)`; `play_animation` | none | – | 1 to 13 |
| C21 | `func_808014C0` [D: no result] | block 0 | `stop_stun_fx` when present | none | – | – |
| C22 | `chfactorybattery_entrypoint_1` | – | – | none | – | – |

## 3. State

- Local block (+0x18, 0x20 bytes): `Motion` (R-motion; word 3 is the
  speed the route and the drive set).
- Data block 0: `StunFx` (`kit::stun_fx`, 8 bytes); data block 1:
  `kit::route::SteerResult` (the steer's result, 12 bytes; was `RouteState`). The descriptor's sizes are 0: C20 makes both
  (R-zero, `or_default`), in that order.
- Actor fields (L1): `target_pitch` (the light, a word), `target_yaw`
  (the route's aim, f32), `timer`, `scale`, `rotation`, variant (the route
  node: `BehaviourFlags::placement_value`), ids bits 8..0 (`kind_value`: not on
  main, K0c adds it), lifecycle bits 20 (`LifecycleFlags::kind_latch`, PS-1; the
  presentation word's own `kind_latch` is its bit 18; provisional, D-W5-8), 24 and 28..27 (written only,
  §8; no setters on main), presentation bits 23..20 (`kind_index`: not on
  main, W-3) and bit 5 (`PresentationFlags::overlay_resident`, P1-18),
  territory group and volume,
  the marker's `centre.y` (stage F, C4).
- ROM: `BatteryData` (T1). No global of its own.

## 4. Types (ids T…)

- **T1** `BatteryData` [fixed K6]: two light colours, the stun and spark
  sound descriptors (`SoundDesc`, O14), the speed curve.
- **T2, T3** the data blocks are the kits' types (aliases, fixed).
- **T4** `states` [fixed O2: constants of `AnimationIndex`; the number
  feeds `play_animation`].
- **T5** 0x44 is the catalogue's `Message::PASSENGER_ID` (sender
  `taxi_pack::spawn_passenger`, the argument the passenger's number, here
  the slot; was the module constant `TAXI_EVENT`); the others are 5-0's
  names (`TOUCHED`, `SHOT`, `PRE_DRAW`, `RESOURCES_ACQUIRED`, `ACTIVATED`,
  `FELL_OUT`). Messages 1 and 2 (the drive starts; respawn record 1)
  are the battery's module constants `messages::MESSAGE_1`, `MESSAGE_2`
  (P) (P1-03: each receiver's own until the sender's plan names them).
  Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names
  settled with 6-3 (P4-09).
- `PassengerRef::BATTERY` [preferred]: the registry's number (Q-5-7).

## 5. Functions (ids F…)

Declarations: `workers/p5/g5a4/src/battery.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorybattery_entrypoint_0` | `passenger_handlers<W>() -> PassengerHandlers<W>` | pub fn | C1 | fixed |
| F2 | `func_8080000C` | `snap_to_placement` (the unused result dropped, O6 exception) | fn | C2 | preferred |
| F3 | `func_80800050` | `on_taxi_event(world, actor, slot)` | fn | C3 | fixed |
| F4 | `func_8080019C` | `place_passenger` (handler `place`) | pub fn | C4 | fixed |
| F5 | `func_808001F8` | `activate -> bool` | fn | C5 | fixed |
| F6 | `func_808003C0` | `pick_passenger(world, slot, target, socket: &mut Vec3) -> i32` | pub fn | C6 | fixed (P2-28: 4c-6's `pick` takes `&mut Vec3`; not on main: `PassengerHandlers::pick` and `taxi_pack::pick_passenger` still take `&Vec3`: missing on main, see the plan check's record) |
| F7 | `func_80800444` | `floor_done` | fn | C7 | fixed |
| F8 | `func_80800480` | `floor_flag<W: ManagerWorld>(world) -> Option<GameFlag>` (`None` off the four maps, O4; 5a-1's signature changes) | pub fn | C8 | fixed (P2-12) |
| F9 | `func_808004E8` | `on_battery_floor` | fn | C9 | fixed |
| F10 | `func_80800558` | `slot_delivered -> bool` | fn | C10 | fixed |
| F11 | `func_80800580` | `socket(world) -> Option<(Vec3, f32)>` [O6] | fn | C11 | fixed |
| F12 | `func_80800678` | `taxi_slot(world, actor) -> i32` | fn | C12 | fixed |
| F13–F17 | `func_808006E4`, `func_80800760`, `func_808008C8`, `func_80800948`, `func_808009C8` | `make_light`, `update_light`, `update_spark_part`, `update_sounds`, `push_player_out` | fn | C13–C17 | fixed |
| F18 | `func_80800AB8` | `update` | hook | C18 | fixed |
| F19 | `func_80801040` | `on_message` | hook | C19 | fixed |
| F20 | `func_8080130C` | `enter_state(world, actor, AnimationIndex)` | fn | C20 | fixed |
| F21 | `func_808014C0` | `on_remove` | hook | C21 | fixed |
| F22 | `chfactorybattery_entrypoint_1` | `battery_entry`, `battery_info` | kind | C22 | fixed |

22 planned, none merged, split, deferred or dropped. O6 exceptions: F2
drops a result no caller reads; F11 returns the out-point. O7: F18 calls
F17, F16, F15, F14 in the C's order (kept).

## 6. The cut

One file `battery.rs` (about 450 lines of Rust): the kind's own
functions and the two handlers of the taxi pack. The door part is 5a-1's
file; the shared function F8 is `pub`.

## 7. Idioms

- **The update (C18), by state:** 1 and 9 run the stun effect on block 0
  and count the timer (→ 6, → 8); 3 `taxi_pack::fly` → 5; 4 `taxi_pack::drop` then
  `taxi_pack::restore` → 6; 6 wanders: the speed from the curve at the
  animation's time, on a due route either the yaw towards the player
  clamped to ±90 around the territory volume's centre (inside the
  territory) or a new node, then the aim, the variant := the route node,
  the steer and the scaled move (the route kit's calls, in the C's order:
  `kit::route::is_turn_frame`, `turn_randomly_unless_blocked`, `steer`,
  `turn_after_step`); 7 timer → 6; 10 timer → 8, then **runs
  into 8**: the drive (bit 20 the burst, `kit::joy::button_frames`, the
  stick's speed (`kit::joy::steer_by_stick`),
  the hop at the animation's second half as `Motion::speed` and a move);
  5 and 13 send `TOUCHED` to itself when the player stands in the
  cylinder.
- **The message table (C19):** `TOUCHED` by state (1, 4, 9: `taxi_pack::can_pick_up`
  → 2; 6, 7 → 7; 8, 10 with a spark part → 10; 5, 13 hit the player), every
  arm answers 1; `SHOT` (1, 6 → 1; 8, 9, 10 → 9); 1 (1, 6, 7 → 8); 2
  `set_respawn_state(1)`; `PRE_DRAW` standard pre-draw, then model part 3
  := the spark part (`ModelRenderWorld::set_part_selector`); `PASSENGER_ID` → F3; `RESOURCES_ACQUIRED` the marker's
  `centre.y`; `ACTIVATED` → F5; `FELL_OUT` → C2 and, off states 3, 4, 5,
  13, `kit::util::assign_territory_here` and `kit::route::acquire_route`
  (the same pair as C5); others 0.
- K5: F18 reads the state, calls with the world, writes back in short
  borrows; `Motion` is copied out around the moves (R-motion).
- C3's last test reads the placement after the switch (any arm), as the
  C.

## 8. Names (ids N…)

- **N1** private views (R-view) over the neutral accessors (Q-5a1-5):
  `bursting` (lifecycle bit 20), `spark_part` (presentation bits 23..20),
  `stored_slot` (ids bits 8..0), `light` (`target_pitch`'s word).
- **N2** lifecycle bits 24 and 28..27: the battery only stores them (C3,
  C5); bit 24 through 4a's R-bit setter (the constructor's bit), 28..27
  through `kit::joy`'s owner (group 3; `JoyWorld::clear_joy_control`, demand).
  Main has neither (only the reader `LifecycleFlags::controller` of
  28..27): two setters to add with this unit (plan check 2026-12-19).
- **N3** flags `0x1B0` to `0x1B3` (`floor_flag`) and `0x1B1 + slot`
  [fixed: `GameFlag` constants beside the type; the sum stays a sum].

## 9. For the specification and the adapter

- Spec: the passenger cycle (wander, shock, stun, pick-up, fly, drop,
  socket), the four floors' flags, the two handlers.
- Adapter: `Motion` of the local block; blocks 0 and 1 by type;
  `target_pitch` as the light's word; `PassengerRef` ↔ the getter's
  address.
- **Panic (Q-5a1-15 precedent, DEVIATIONS row):** C3's state 4 off the
  four maps copies an unwritten stack point: `"battery: delivered off a
  battery floor"`.
- **Panic (P2-31):** F2 when 4d L7's `prop_search` answers `None` (the
  original copies a point the search did not write): `"battery: no node
  prop to snap to"`, a DEVIATIONS row; dropped if 4d L7 shows the point
  is always written (W-13 is on main: `nearest_prop_position_by_id`
  answers `None` when no prop is found, so the panic stays).
- Leak kept: no hook frees the light (C21 stops only the stun); the list
  is cleared with the map (as the original).

## 10. Considered and rejected

- `taxi_slot` as `Option<i32>`: the slot 0 reaches 4c-6's calls as a
  number in states 3 and 4 only when the slot exists; kept raw (O4: one
  test, `!= 0`, in C5).
- Merging F7 and F8: F8 is 5a-1's entry point.

## 11. Open questions (ids Q-5a4-…)

- **Q-5a4-1 (demand on 4d `world::spatial::prop_search`).**
  `_gccubesearch_entrypoint_12` writes the point only when it finds a
  prop? The battery copies it either way. Options: (a) `Option<Vec3>` and
  a panic on `None` (DEVIATIONS); (b) the original's point unchanged.
  Recommend (a) unless 4d shows the point is always written.
  **Answered (2026-12-12, P2-31):** (a): `prop_search` answers
  `Option<Vec3>`, the battery panics on `None` (§9) unless 4d L7 shows
  the point is always written (wave-4 change: work item W-13).
- **Q-5a4-2 (against 5a-1 `lobby_door.md`).** `floor_flag` is 0 off the
  four maps (O4: an absence); 5a-1 fixed `-> GameFlag`. Recommend
  `Option<GameFlag>`; planned as 5a-1's signature until answered.
  **Answered (2026-12-12, P2-12):** `-> Option<GameFlag>` (O4); 5a-1's
  signature and its caller in `lobby_door.md` change (F8).
- **Q-5a4-3 (against 4c-6 `taxi_pack.md` T2).** `PassengerHandlers::pick`
  takes its second point as `&Vec3`; the battery writes it (the socket).
  Recommend `&mut Vec3`.
  **Answered (2026-12-12, P2-28):** `pick` takes `&mut Vec3` (wave-4
  change: work item W-10).
- **Q-5a4-4 (against 4a §4.2).** C5 decides on presentation bit 5, which
  4a gives stage F as "overlay residency, not ported". Recommend: stage F
  keeps the bit's value (a kind reads it) and names a view; the battery
  uses it.
  **Answered (2026-12-12, P1-18):** stage F keeps the bit's value and
  names a neutral view, decided in the 4a plan check with Q-5b1-5; the
  battery wraps it (wave-4 change: work item W-2).
- **Q-5a4-5 (5-0 §8).** Messages 1 and 2 to the battery (drive starts;
  respawn record 1): 5-0's existing names (`WOKEN`, `LEFT_BEHIND`) are
  another sender's. Recommend one name per number in stage F's list,
  chosen by 5-0.
  **Answered (2026-12-12, P1-03):** not settled globally: until the
  sender's plan names them, each receiver keeps module constants (here
  `battery::messages::MESSAGE_1`, `MESSAGE_2` (P)). Sender: Bottles'
  revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3
  (P4-09).

## 12. Checks

- [x] Every function of the part: 22 (21 + Q-5a1-8).
- [x] Shared TU: the door part left to 5a-1; F8 public.
- [x] No quoted C, no data values (the colours, curve and sounds are T1).
- [x] Placeholder bytes named (L1): §3.
- [x] Compiled: `cargo check` of the scratch crate (see the group report).
- [x] `spawn_passenger`'s word order against main's `taxi_pack::spawn_passenger`
  (passenger, x, y, z, yaw bits, nine-bit field): the same (plan check
  2026-12-19).

## Group report

Group 5a-4 (machines, lifts and vehicles), planner of 2026-11-21. Done:
151 functions (150 of the brief + 1 by Q-5a1-8) in five plans. Scratch
crate `workers/p5/g5a4`: `cargo check` without errors (all bodies
`todo!()`; stand-ins in `src/ext.rs`, copies of 5a-2's in `local.rs`,
`services.rs`, `demand.rs`, `switch.rs`).

### Per unit

| Unit | Plan | Planned | Merged | Split | Deferred | Dropped |
|---|---|---|---|---|---|---|
| U1 | `5a-4/battery.md` | 22 | 0 | 0 | 0 | 0 |
| U2 | `5a-4/fire_torch.md` | 34 | 18 getters into 3 builders (each kept as an aliased fn), 2 into 1 | 0 | 0 | 0 |
| U3 | `5a-4/bubble_elevator.md` (bubble elevator, cannon, onion platform) | 27 | 0 | 0 | 0 | 0 |
| U4 | `5a-4/cable_car.md` (cable car with its switch, dumbwaiter lift) | 35 | 0 | 0 | 0 | 0 |
| U5 | `5a-4/beanstalk_patch.md` (beanstalk patch, coin box, link-pipe fan, UFO generators) | 33 | 0 | 0 | 0 | 0 |

- **U1.** O6: F2 drops a result no caller reads; F11 returns the
  out-point. O7: F18 calls F17 to F14 in the C's order. Questions
  Q-5a4-1 to Q-5a4-5. Compiled. Not checked: the deferred spawn's word
  order against 4c-6 F20.
- **U2.** O6: none. O7: C3's helpers in the C's order. Questions Q-5a4-6
  to Q-5a4-8. Compiled. Not checked: 4b-4 F193's colour form.
- **U3.** O6: F9, F16 return nothing (the C's missing results). O7: the
  C's order. Question Q-5a4-9 (the cannon camera's 0/0). Compiled. Not
  checked: the bubble's prop point when the prop is missing.
- **U4.** O6: car F12, F16 and lift F3, F15 return nothing where the C
  declares a result it never sets; the lift's floor lookups return
  `Option<usize>` for −1. O7: the C's order. Questions Q-5a4-10 to
  Q-5a4-12. Compiled. Not checked: whether the lift stands on a map that
  is no floor (the panics' reach).
- **U5.** O6: the box's first update returns nothing; the van's target
  `(i32, Vec3)` as P2-169. O7: the C's order. Questions Q-5a4-13 to
  Q-5a4-15. Compiled. Not checked: a fan placed in state 1; whether flag
  0 is ever set; `new_light` failing in the UFO.
- **All units:** the contract tables fold the brief's "Wraps" column into
  "Raw values" (each wrap and truncation is named there) and give
  "Adapter" and "Not observable" in §9 and §12.

### Open questions (one line each)

All answered 2026-12-12; the decisions stand under each question in the
units' §11.

- Q-5a4-1 (4d `prop_search`): does `_gccubesearch_entrypoint_12` write the point when nothing is found?
- Q-5a4-2 (against 5a-1): `floor_flag` should be `Option<GameFlag>`; planned as 5a-1's `GameFlag`.
- Q-5a4-3 (against 4c-6 T2): `PassengerHandlers::pick` needs `&mut Vec3`.
- Q-5a4-4 (against 4a §4.2): the battery reads presentation bit 5 ("overlay residency").
- Q-5a4-5 (5-0 §8): names for messages 1 and 2 to the battery.
- Q-5a4-6 (coordinator, DEVIATIONS): are glow kinds 0x2A7/2A8/2A9/2AC placed (an uninitialised stack read)?
- Q-5a4-7 (against 5-0 D1): a neutral accessor for lifecycle bit 19 (torch, cannon, onion, cable car).
- Q-5a4-8 (4b): what `func_800C9128` returns without a map light.
- Q-5a4-9 (coordinator, DEVIATIONS candidate): the cannon camera's 0/0 when the aim equals the position; keep IEEE.
- Q-5a4-10 (against 4a / 5-0 `kit::util`, and 5a-5): `subaddieDll_entrypoint_4` clears or restores the activity radius; one name for all.
- Q-5a4-11 (against Q-5a2-8, stage F): accessors for marker +0x28 bit 12 and +0x18 bits 20..17.
- Q-5a4-12 (DEMAND on 4c): names for `func_800F8444`, `_6B40`, `_6C88`, `_6720`, `_66F0`, `_7F50`, `func_8008FB10`, `func_800904F4`, `func_800FC63C`.
- Q-5a4-13 (DEMAND on 4a group 3, 4d L5): `subaddiedialog_entrypoint_7`, `subaddieitem` 0/2/3, `chskeletonexplode` 3/4/5/7.
- Q-5a4-14 (against 4d L6 G3, P2-07): three new `MeshVisitor` variants; `visit_mesh` on a map layer's groups.
- Q-5a4-15 (DEMAND on 5d-3): make the controller's `func_8080078C` and `func_808004D8` public and name them.

### For the group

- **Main's items for the stand-ins** (plan check 2026-12-19; each plan's
  tables name them): `KitActivityWorld` → `kit::util::reset_activity_radius`;
  `PacingWorld` → `EngineWorld::frame_pacing_mut` (`bt_core::time::FramePacing`);
  `LightingWorld`, `LightRef` → `LightServices`, `LightId`; `RouteWorld`,
  `TaxiWorld` → `kit::route`, `taxi_pack`; `OptionMenuFull` →
  `option_menu::create_option_menu`. `MeshVisitor`, `visit_mesh`,
  `SubGameWorld`, `UfoInteriorWorld` have no item on main yet.
- **Shared types (stand-ins in `src/ext.rs`):** `KitActivityWorld`
  (U3, U4, U5; Q-5a4-10); `PacingWorld` (4d L1; U3, U4); `LightingWorld`,
  `LightRef` (U1, U2, U5); `MeshVisitor`, `ModelRenderWorld::visit_mesh`
  (U2, U5; Q-5a4-14); `OcclusionWorld` (U3); `RouteWorld`,
  `TaxiWorld`, `PassengerHandlers` (U1); `CoinBoxWorld` (4d T1's trait,
  P2-169; U5); `OptionMenuFull` (4d L4 F6's full form; U4); `SubGameWorld`
  (5c-6's free functions; U4); `UfoInteriorWorld` (U5: the stand-in of
  5d-3's `generator_powered` and `power_level` and 5c-3's
  `controller_marker`, called directly, P2-23).
- **`Content::interactables` fields (K6):** `battery`, `beanstalk_patch`,
  `fire_torch`, `bubble_elevator`, `cable_car`, `dumbwaiter_lift`,
  `coin_box`, `link_pipe_fan`, `ufo_power_generator`.
- **Message names used** (main's catalogue, plan check 2026-12-19):
  `TOUCHED`, `SHOT`, `PRE_DRAW`, `ACTIVATED`, `AFTER_LOOP`,
  `STOOD_ON_TALK` (0x91; was `PLAYER_ON`), `DIALOG_ENDED`,
  `DIALOG_AIM_YOURSELF` (0x52; was `DIALOG_CAMERA`), `SHOT_END` (0x0B,
  not on main), `OPTION_EVENT` (0x20), `PASSENGER_ID` (0x44; was
  `TAXI_EVENT`), `MUMBO_SPELL` (0x4B) and
  `SPELL_DONE` (0x4C) (5a-2's; the sender is 5d-1's rainbow),
  `SKELETON_EXPLODED` (0xF, 4d L5's), `STRUCK` (0x3F, 4a group 3's; was
  `HIT`) (P1-03); module constants: 7 `bubble_elevator::messages::APPEAR`,
  messages 1 and 2 `battery::messages::MESSAGE_1`, `MESSAGE_2` (P4-09).
- **Questions against interface plans:** Q-5a4-2 (5a-1), Q-5a4-3 (4c-6),
  Q-5a4-4 (4a), Q-5a4-5 and Q-5a4-7 (5-0), Q-5a4-10 (4a/5-0, 5a-5),
  Q-5a4-11 (5a-2 / stage F), Q-5a4-14 (4d L6); demands: Q-5a4-1 (4d),
  Q-5a4-8 (4b), Q-5a4-12 (4c), Q-5a4-13 (4a, 4d L5), Q-5a4-15 (5d-3).
- **Correction inside the group:** U3 first named `subaddieDll_entrypoint_4`
  "hold the player"; read in the decomp during U4, it sets the activity
  radius; U3's plan and files were corrected (Q-5a4-10).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-0 (M13), PS-1.
- **PC-5a4-3 (D-W5-28).** This unit does W-10's leftover: `PassengerHandlers::pick` and `taxi_pack::pick_passenger` take the socket as `&mut Vec3` (taxi pack, its adapter, the crouch's caller). M2's setters (lifecycle 24, bits 28..27) come with PS-1.
- **Mapping (D-W5-31).** PS-0 moves the battery's getter from `battery_door` to `battery` (then the tool counts 22).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
