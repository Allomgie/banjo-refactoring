# Plan: `abilities::taxi_pack` (from `core2/1EA4CD0.c`, `overlays/su/baddie/taxi.c`; decomp `dd255b2`)

Unit U6 of group 4c-6. Read `abilities.md` §0 first (G1 to G6, the
shared questions).

## 1. Summary

Kazooie's taxi pack: up to fifteen passengers (slot 0 is never re-placed)
that the player carries from one map to another. A slot keeps the
passenger's handler tables, its state, its event bits and two poses (the
current one and the committed one: position, yaw, map, a nine-bit field
of the passenger). At a map's start the passengers whose committed map is
this one are put back through their own handler. The passengers' library
(`su/baddie/taxi`) flies a passenger into the pack (an arc with a scale
change), drops it out (a fall with a fade-in) and restores it.

Shape: the slot table `TaxiPack` (T1) in `Players::taxi_pack`
(Q-4c6-13) with level-1 methods; the shared flight scratch block
`TaxiFlight` (T3), which 4a's framework holds as
`BodyState::unknown_taxi_block` (L1: this unit types it, Q-4c6-22); the
passengers' functions are level-4 functions, reached by wave 5 through
`AbilitiesWorld` (§5).

## 2. Contract (ids C…)

No stop point, no wrap. Random draws only inside 4b's shake (C12, C23).
"Flight" is T3. A passenger's handler table is reached through its
`PassengerRef` (Q-5a1-9 (b), answered: the core keeps the id, `bt_game`
maps it to the content's table).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_800CB3E0`, `func_800CB518` (passengers, C12, C14, C16, C23, C25) | state; events | – | – | slot 0 to 15 [O5: the passengers' slots are their own constants; 4d's from the player's byte]; beyond: N-1 |
| C2 | `func_800CB3FC` (C19), `func_800CB45C` (C20) | committed pose; current pose | – | O6: (position, yaw, map) and (position, yaw, map, extra); the halfwords sign-extended as the C | – |
| C3 | `func_800CB4D0` (C28) | state, passenger, events | – | state not 0 → `false`; else state 1, the passenger, the events; `true` | each |
| C4 | `func_800CB534` (C5, C16) | passenger, current extra | `passenger_handlers(ref).place(slot, at, yaw, extra)` | the C passes the yaw as the float's bits in an integer register (checked: `mfc1` in C16's calls) | passenger none: the original calls through NULL: panic `"taxi pack: slot without passenger"` (N-2, glitch candidate) |
| C5 | `func_800CB598`, `func_800CB5D4` (4d `bs/taxi`) | state | state := 4 (`598`) or 3 (`5D4`); C4 | **[D]** `int` without `return`: void | – |
| C6 | `func_800CB610` (`gc/game`) | – | – | empty | – |
| C7 | `func_800CB618` (`gc/game`) | each slot's state, passenger, current yaw and position | for the 16 slots in order: state 0, passenger none, yaw 0, position zeroed | the slot's byte +0x00 := its number is not ported (O10: read nowhere); events, map, extra and the committed pose are left | – |
| C8 | `func_800CB698` (C5, C12, C16, C17, C23; passengers; 4d) | state | – | **[D]** K&R `volatile char` without `return`: void; one passenger calls it without arguments (its own registers: its plan's [D]) | – |
| C9 | `func_800CB6B4` (C21), `func_800CB70C` (C16, C17, C25), `func_800CB764` (C25) | the poses | `6B4`: committed position, yaw, map (not its extra); `70C`: committed := current (all four); `764`: current := the four given | – | – |
| C10 | `func_800CB7C4` (4d `bs/crouch`) | passenger | `passenger_handlers(ref).pick(slot, a, b)`; result 2 → bt-audio `start_track_at` (the code's track and volume) | the result | none: N-2; result 2 and other |
| C11 | `subaddietaxi_entrypoint_0` (5 passengers) | flight, scale | animation ≥ 0 → 4a `play_animation`; start := position; target := the given point; saved scale := scale; scale := the code's small scale; timer := the code's half second | the second argument is not read | animation −1 and 0 |
| C12 | `subaddietaxi_entrypoint_1` (5 passengers) | flight, position, scale, slot | events (C1); state := 6; timer 0 → `true`; events bit 1 → sparkle (bt-render `fxsparkle_entrypoint_1`, the code's colour); `step_timer(timer)`; t := `remap_clamped(timer, …)`; scale := `lerp(t, saved, small)`; position := `lerp(target, start, t)` + up by `sin_radians(t × π)` × 200; 4a `invalidate_floor`; timer now 0 → saved scale := 0, start and target zeroed; bit 4 → 4b `start_shake_at` (random); bit 2 → C27; `true`; else `false` | this order | timer 0 on entry; reaching 0 this frame |
| C13 | `func_80800220_subaddietaxi` (C17) | – | 4a `player_sense_position`; bt-core `yaw_between_points(player, actor)`; the main player's yaw (`main_player_yaw`, `func_80090010`, 4c-1 facade; P4-09); `signed_angle_difference` | its absolute value strictly below the bound | the bound ±1 ulp |
| C14 | `subaddietaxi_entrypoint_2` (6 passengers) | – | slot state 1 or 5; C13 with 90; `subaddiefade_entrypoint_0` alpha not below 0x78; `main_player_attack_on` (`func_8008FCC8(marker)`, 4c-1 facade) is 0x13 and `main_player_interrupt_48` (`func_800905C4(marker, slot)`, 4c-1 facade; P4-09) | each test only after the one before | states 0 to 6; alpha 0x77, 0x78 |
| C15 | `subaddietaxi_entrypoint_3` (interface `free_taxi_pack`) | – | – | empty | – |
| C16 | `subaddietaxi_entrypoint_4` (interface `init_taxi_pack`) | slots 1 to 15 | `current_map` (4b); per state: 1, 6 → committed pose (C2), committed map = the map → C4; 5 → C9 commit, C8(1), then as 1; 0, 2, 3, 4 and others → nothing | slot 0 is skipped (the loop starts at 1, as the C) | each state; map equal and not |
| C17 | `subaddietaxi_entrypoint_5` (6 passengers) | rotation y, position, behaviour field (9 bits, 15..7 of +0x74) | current pose (C2); its map is the current one → yaw, position, the field := extra, `subaddiefade_entrypoint_2`, `subaddieaudioquick_entrypoint_2` (the overlay's record); else `mark_for_deletion`; then C8(1), C9 commit | the placed flag | map equal and not |
| C18 | `subaddietaxi_entrypoint_6` (the pose callback, set by C19) | bone scale | the scale vector (s, s, s) from the argument's bits; bt-render `set_scale` of bone 0x12 | – | – |
| C19 | `subaddietaxi_entrypoint_7` (4d `bs/taxi`) | flight, the controller | `of_marker`; start := position; saved scale := scale; the controller (4a `AnimationController` of the actor) → `set_pose_callback(C18)`, `set_pose_callback_argument(1.0's bits)`; fade alpha 0xFF | – | no controller: the original writes through NULL: panic `"taxi pack: passenger without animation"` (N-3, glitch candidate) |
| C20 | `subaddietaxi_entrypoint_8` (4d `bs/taxi`) | flight, position, scale, the controller's argument | events bit 1 → sparkle; position := `lerp(target, start, t)`; scale := `remap_clamped(progress, 0, 1, the code's minimum, saved)`; the argument: progress above 0.45 → 1/progress, else `remap_clamped(progress, 0, 0.45, minimum, 1/progress)` | the reciprocal is computed in both arms (the C's order) | progress 0 (the reciprocal is infinite; the clamp answers the minimum), 0.45 ±1 ulp; N-3 |
| C21 | `subaddietaxi_entrypoint_9` (5 passengers) | lifecycle bit 17 | unless set: C9 `6B4` (position, the rotation y word as the yaw's bits, `current_map`) | – | bit on/off |
| C22 | `subaddietaxi_entrypoint_10` (5 passengers) | `Motion`, scale, flight cursor | animation ≥ 0 → `play_animation`; `vertical` := the code's gravity; velocity := `set_xz_direction(yaw, the code's speed)`, velocity.y := the code's lift; `anchor.x` := the drop's time, `anchor.y` := scale; scale := small; `subaddieDll_entrypoint_4(true)`; cursor := 0 | **[D]** `int` without `return`: void | – |
| C23 | `subaddietaxi_entrypoint_11` (67 lines; 5 passengers) | as C22, alpha, position | C8(5); `step_timer(anchor.x)`; while `vertical` is not 0: events; bit 1 sparkle; 4b `move_actor(steps of the code)`; landed or wall: a wall counts as landed when its normal's angle (bt-core `func_800F1884`, then the difference to 90) is below 45, or (no angle) when the normal points up; landed → velocity zeroed, `vertical` := 0, `floor_height_between(position, 50, −50, the actor's floor mask, …)` below → y := the floor; bit 4 shake; bit 2 C27. Then the fade from `anchor.x` (alpha, `truncate_to_i32`), the scale from `anchor.x`; alpha was 0xFF and is not → sound record; alpha not 0xFF → 4a's fade-in burst (`func_801078DC`, the cursor); time 0 or y below the code's floor → `subaddieDll_entrypoint_4(false)`, `true` | the C's order (O7: the alpha read before and after its store) | landed and wall each way; the 45 bound; time 0; y at the floor bound |
| C24 | `subaddietaxi_entrypoint_12` (3 passengers) | `vertical` | – | equal to 0 | – |
| C25 | `subaddietaxi_entrypoint_13` (6 passengers) | slot, the actor's floor mask word (+0x14) | C3 with the passenger and events; claimed → C9 `764` (position, the rotation y word, `current_map`, the 9-bit field of +0x76 shifted down 7), C9 `70C`; always the mask := the code's word | the claim's result; the C reads `764`'s missing result into a dead local (not ported) | claimed or not |
| C26 | `subaddietaxi_entrypoint_14`, `_15` (3 passengers) | cursor, alpha | `_14`: cursor := 0, `subaddieDll_entrypoint_4(true)`. `_15`: the burst (cursor); alpha 0xFF → `subaddieDll_entrypoint_4(false)`, `true` | – | alpha 0xFF and 0xFE |
| C27 | `func_80800C00_subaddietaxi` (C12, C23) | – | bt-render `create_from_script` at the position (the overlay's record, the code's count); `subaddieaudioquick_entrypoint_2` (the record) | – | – |
| C28 | `subaddietaxi_entrypoint_16` (deferred, 6 passengers), `func_80800CF0_subaddietaxi` | the field, the new actor | the actor id of the passenger (`0CF0`: the overlay's table, ROM content); `spawn_at_point(id, the point from three words, the yaw word's float truncated to i32)`; the field := the extra; `send_message(actor, 0x44, passenger)` | spawn `None`: the original reads through NULL: panic `"taxi pack: no actor for the passenger"` (N-4, glitch candidate); a passenger beyond the table: panic `"taxi pack: passenger beyond the table"` (N-5) | – |

**Exceptions.** O6: C2. O7: C23 (the alpha's two reads). O10: the slot's
byte +0x00; C25's dead local. **DEVIATIONS:** N-1 to N-5 (N-1: a slot
beyond 15, the original reads beside the table).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8012AB70` (16 slots of 0x30) | game state (kept across maps) | `TaxiPack` (T1), `Players::taxi_pack` (Q-4c6-13) |
| `D_80136BC0` (0x28, 4a's `unknown_taxi_block`) | game state (scratch of one flight at a time) | `TaxiFlight` (T3), in 4a's `BodyState` (Q-4c6-22) |
| `D_80800DB4_subaddietaxi`, the effect and sound records | initialised data | `PassengerIds` (T4) and records, ROM content |
| the slots' handler-getter words | game state (function pointers) | `PassengerRef` (T2), Q-5a1-9 (b) |

## 4. Types (ids T…)

```rust
/// T1. The taxi pack.
pub struct TaxiPack { pub slots: [TaxiSlot; 16] }
pub struct TaxiSlot {
    // +0x00: O10 (the slot's number, written by the reset only)
    pub state: TaxiState,               // +0x01
    pub events: TaxiEvents,             // +0x02 (an s16)
    pub passenger: Option<PassengerRef>, // +0x04 [O4; R-4.3 by Q-5a1-9 (b)]
    pub current: TaxiPose,              // +0x08
    pub committed: TaxiPose,            // +0x1C
}
pub struct TaxiPose { pub position: Vec3, pub yaw: f32, pub map: i16, pub extra: i16 } // 0x14 bytes
/// [O2 not closed: the passengers store their own values; one call has none]
pub struct TaxiState(pub u8); // FREE 0, STORED 1, CARRIED 2, DROPPED 3 (let out anywhere), DELIVERED 4 (dropped where asked), LANDING 5, FLYING 6 (P2-101)
/// [O3] SPARKLE 1, POP 2, SHAKE 4.
pub struct TaxiEvents(pub i16);
/// T2. A passenger's handler table, by id (`bt_game` maps it).
pub struct PassengerRef(pub u16);
pub struct PassengerHandlers<W> {
    pub pick: fn(&mut W, i32, &Vec3, &Vec3) -> i32,  // word 0 (C10)
    pub place: fn(&mut W, i32, &Vec3, f32, i16),     // word 1 (C4)
}
/// T3. The flight scratch block (0x28 bytes; one flight at a time).
pub struct TaxiFlight {
    pub start: Vec3, pub target: Vec3,  // +0x00, +0x0C
    pub saved_scale: f32, pub timer: f32, // +0x18, +0x1C
    pub burst_cursor: u16,              // +0x20 (4a's fade-in burst)
}
/// T4. `D_80800DB4`: the passengers' actor ids.
pub struct PassengerIds { pub ids: Vec<ActorId> }
```

Catalogue: T1, `TaxiPose`, `TaxiState`, `TaxiEvents`, T2,
`PassengerHandlers<W>`, T3, T4.

## 5. Functions (ids F…)

All fixed unless marked (P). `TaxiBounds = PlayersState + ActorsWorld +
KindStates + PhysicsWorld + CameraWorld + RenderWorld + SfxWorld +
MusicWorld + PassengersWorld` (the last: `passenger_handlers(ref) ->
PassengerHandlers<Self>`, R-up stand-in in `src/up.rs`).

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_800CB3E0`, `func_800CB518` | `TaxiPack::state(&self, slot: usize) -> TaxiState`, `events(&self, slot) -> TaxiEvents` | ported (level 1) | C1 |
| F2 | `func_800CB3FC`, `func_800CB45C` | `TaxiPack::committed(&self, slot) -> &TaxiPose`, `current(&self, slot) -> &TaxiPose` | ported (level 1) [O6] | C2 |
| F3 | `func_800CB4D0` | `TaxiPack::claim(&mut self, slot, passenger: PassengerRef, events: TaxiEvents) -> bool` | ported | C3 |
| F4 | `func_800CB534` | `fn place_passenger<W>(world, slot, at: &Vec3, yaw: f32)` | ported | C4 |
| F5 | `func_800CB598`, `func_800CB5D4` | `drop_off<W>(…)`, `drop_off_carried<W>(…)` (P: states 4 and 3) | ported [D] | C5 |
| F6 | `func_800CB610`, `func_800CB618` | `taxi_pack_map_end<W>(world)` (empty), `TaxiPack::reset(&mut self)` | ported | C6, C7 |
| F7 | `func_800CB698` | `TaxiPack::set_state(&mut self, slot, state: TaxiState)` | ported [D] | C8 |
| F8 | `func_800CB6B4`, `func_800CB70C`, `func_800CB764` | `TaxiPack::store_committed(…, position, yaw, map)`, `commit(…)`, `store_current(…, pose: TaxiPose)` | ported (level 1) | C9 |
| F9 | `func_800CB7C4` | `pick_passenger<W>(world, slot, a: &Vec3, b: &Vec3) -> i32` | ported | C10 |
| F10 | `subaddietaxi_entrypoint_0`, `_1` | `start_flight<W>(world, actor, target: &Vec3, animation: i32)`, `fly<W>(world, actor, slot) -> bool` | ported | C11, C12 |
| F11 | `func_80800220_subaddietaxi`, `_2` | `fn player_faces<W>(…, bound: f32) -> bool` (private), `can_pick_up<W>(world, actor, slot) -> bool` | ported | C13, C14 |
| F12 | `_3`, `_4` | `free_taxi_pack<W>`, `init_taxi_pack<W>` (interface) | ported | C15, C16 |
| F13 | `_5` | `restore<W>(world, actor, slot) -> bool` | ported | C17 |
| F14 | `_6`, `_7`, `_8` | `fn pack_scale_pose<W>` (the pose callback), `enter_pack<W>(world, marker)`, `fly_into_pack<W>(world, marker, target: &Vec3, t: f32, progress: f32, slot)` | ported | C18–C20 |
| F15 | `_9` | `store_position<W>(world, actor, slot)` | ported | C21 |
| F16 | `_10`, `_11`, `_12` | `start_drop<W>(world, actor, animation: i32)`, `drop<W>(world, actor, slot) -> bool`, `landed<W>(world, actor) -> bool` | ported [D] | C22–C24 |
| F17 | `_13` | `claim<W>(world, actor, slot, passenger: PassengerRef, events: TaxiEvents) -> bool` | ported | C25 |
| F18 | `_14`, `_15` | `start_fade_in<W>`, `fade_in<W>(…) -> bool` | ported | C26 |
| F19 | `func_80800C00_subaddietaxi` | `fn pop<W>(world, actor)` (private) | ported | C27 |
| F20 | `_16`, `func_80800CF0_subaddietaxi` | `spawn_passenger<W>(world, args: &[u32])` (a `DeferredHook<W>`); `PassengerIds::actor_of(&self, passenger: i32) -> ActorId` | ported | C28 |

35 entries, all ported. **Added to `AbilitiesWorld`** (R-outside, for
the six passengers of wave 5 and for `gc/game`): `taxi_slot_state`,
`taxi_set_slot_state`, `taxi_start_flight`, `taxi_fly`,
`taxi_can_pick_up`, `taxi_restore`, `taxi_store_position`,
`taxi_start_drop`, `taxi_drop`, `taxi_landed`, `taxi_claim`,
`taxi_start_fade_in`, `taxi_fade_in`, `taxi_spawn_passenger(args:
&[u32])` (the passengers' deferred hooks call it), `taxi_pack_reset`,
`taxi_pack_map_end`. 4d calls the level-1 methods (`TaxiPack::set_state`) directly and F5, F7, F9, F14 (level 4) through `AbilitiesWorld` methods of the same name (4c §6.4; P2-100, R-up).

## 6. The cut

- `taxi_pack.rs`: T1 to T4, F1 to F9 (the slot table and its handler
  calls) and F10 to F20 (the passengers' library) in one file of about
  the C's 439 lines' worth of Rust; `su/baddie/taxi` and the slot table
  share every type.
- F16 `drop` (67 lines): two private helpers in the C's order: `fn
  fall(…)` (the move, the landing test, the floor) and `fn fade(…)`
  (alpha, scale, sound, burst).

## 7. Idioms

- C2: the C writes halfwords through `f32*` out-parameters as words
  (`*(s32 *)`); the port returns the pose (O6) with the same values.
- C16: the C's case 6 runs into `default` without a `break` (`default`
  is empty: no effect).
- C16, C21, C25: the yaw travels as a word (the rotation's bits); the
  port passes the `f32`.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| slot +0x01, +0x02, +0x04 | `state`, `events`, `passenger` |
| slot +0x08 … +0x1A, +0x1C … +0x2E | `current`, `committed` (`TaxiPose`) |
| states 1, 5, 6 | `STORED`, `LANDING`, `FLYING`; 2, 3, 4 from 4d's uses: `CARRIED`, `DROPPED` (let out anywhere), `DELIVERED` (dropped where asked) (P2-101) |
| `D_80136BC0` | `TaxiFlight` (`start`, `target`, `saved_scale`, `timer`, `burst_cursor`) |
| local +0x18, +0x1C in the drop | `Motion::anchor.x` = the drop's time, `anchor.y` = the saved scale (§10) |

## 9. For the specification and the adapter

- State: `TaxiPack`, `TaxiFlight`, the passenger's position, rotation,
  scale, alpha, `Motion`, behaviour field, lifecycle bit 17, floor mask,
  the controller's callback and argument; messages and deferred calls.
- Adapter: `PassengerRef` from the getter's address (the content's table
  of `bt_game`, Q-5a1-9 (b)); 0 → `None`. The pose callback: C18's
  address → `pack_scale_pose`.
- Specials: C13's bound; C14 alpha 0x78; C20 progress 0 and 0.45; C23
  the 45 bound and the floor; N-1 to N-5 (panic tests).
- Random: C12, C23 (4b's shake only).

## 10. Considered and rejected

- A drop state type of its own for `anchor.x`/`anchor.y`: the block is
  4b's `Motion` (`move_actor` takes it); the two uses are named in §8.
- `TaxiState` as an enum: a passenger stores its own value and one call
  passes none (O2 not closed).
- `TaxiFlight` per actor: the original keeps one block; two flights at
  once share it (as the original).

## 11. Open questions (ids Q-4c6-…)

- **Q-4c6-22. 4a's `BodyState::unknown_taxi_block`** (L1): this unit
  types it as `TaxiFlight` (T3). Demand on 4a (earlier round): the field
  becomes `taxi_flight: TaxiFlight` with the type from
  `abilities::taxi_pack`, or 4a declares the type and this unit uses it.
  Recommendation: 4a's field, this unit's type. Planned so.
  **Answered (2026-11-18, P4-01):** 4a's `BodyState::unknown_taxi_block` becomes `taxi_flight: TaxiFlight` with this unit's type (part A's plan).
- **Q-4c6-23. Facades of 4c-1 the passengers need** (names):
  `func_8008FCC8`, `func_800905C4` (the main player's taxi checks),
  `func_80090010` (the main player's yaw: 4c-1's `main_player_yaw` if so
  named).
  **Answered (2026-11-18, P4-09):** 4c-1's names: `func_8008FCC8` `main_player_attack_on`, `func_800905C4` `main_player_interrupt_48`, `func_80090010` `main_player_yaw`.

## 12. Checks

- [x] The C of every function read in full; 35 entries in §5 once each.
- [x] Contract complete; random draws only through 4b (C12, C23).
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: `PassengerIds` (N-5); the handler tables by
      `PassengerRef` (O14).
- [x] Closed sets: O2 not closed for `TaxiState` (stated); O3 events.
- [x] No `&mut` out-parameter; O6 per C2.
- [x] No duplicate type (`Motion` 4b's; the flight block typed once).
- [x] Functions over ~80 lines: none; F16 cut anyway (§6).
- [x] Declarations compiled (`src/taxi_pack.rs`).
- Not checked: the [D] rows' assembly beyond the two checked (C16's,
  C21's and C25's yaw words); whether N-1 to N-5 are reachable; the
  passengers' handler signatures (their plans, wave 5).
