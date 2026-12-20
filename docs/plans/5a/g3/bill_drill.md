# Unit plan 5a-3 U3: what Bill Drill breaks, `interactables::{bill_drill_boulder, bill_drill_plate, dirt_pile, heggy_split_up_cover}` (from `ch/billdrillboulder.c`, `ch/billdrillplate.c`, `ch/fantasy/drillfield.c`, `ch/heggy.c` (part); decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a3/src/bill_drill.rs`.
Group questions: `breakables.md` §11 (Q-5a3-n).

## 1. Summary

Four modules whose actors Bill Drill breaks (38 functions, 1,328 lines):

- `bill_drill_boulder` (`billdrillboulder.c`, 8): three kinds (small,
  big, reward); drilled (`STRUCK` 0x3F) or shot, they shake, set off the
  exploder and on `EXPLODED` scatter rubble, set their flag, and the
  reward boulder gives a collectible or defers a bounced spawn. The first
  boulder (flag 0x514) also throws the player back and starts a pod shot.
- `bill_drill_plate` (`billdrillplate.c`, 19): Grunty Industries' bolts,
  the plate they hold and the cover. Each drilled bolt spins out; at three
  and at no bolts left a cutscene runs; on its step the plate lifts
  (spawning and later detonating U1's chain links on two maps), waits or
  falls to the floor and carries an actor with it. One table row per map
  (two keys).
- `dirt_pile` (`fantasy/drillfield.c`, 8): Cloud Cuckooland's eight piles;
  a per-save seed shuffles which pile hides which item (module state in
  the overlay's `.bss`).
- `heggy_split_up_cover` (`heggy.c`'s second kind, 3 of the TU's 16).

The dirt pile and the cover break through 4d L5's skeleton exploder and
share the dust of `SKELETON_EXPLODED` (`skeleton_dust`, R-lib, N-16).

Planned 38 of 38: merged 0; split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_808004D4_chbilldrillboulder` | r id, variant | id 0x3CF → none; variant − 0x33 in 0..29 → 0x514 + it; else none | none | – | – | – | – | – |
| C2 | `func_808002C4_chbilldrillboulder` | r variant; w ids 8..0 (Q-5a3-10) | flag some and set → `mark_for_deletion`, return; reward: variant 0x33 → index := the found prop's `NodeParameter::high()` (`gspropctrl_entrypoint_12`; P2-31's `prop_value` is this name on main) of `first_prop_with_id_near_actor(0x201)`, `is_spawned(index, 4)` (P1-24: `func_800D0A9C`; not on main: 5a-5's collectibles, missing item) → delete; 0x38 → the same with 0x1F7 and 2 | none | – | – | – | – | [D] C1 called without the actor; a prop not found reads through null: **panic**, D1 |
| C3 | `func_8080026C_chbilldrillboulder` | r state | state 2: `shake_if_drilled(11)` → `set_collidable`, `explode(position, 2)` | none | – | – | – | – | the redundant masks |
| C4 | `func_808003F0_chbilldrillboulder` | w lifecycle 20 (drilled) | `STRUCK`: state ≠ 2 and `is_drilled_by(argument)` → drilled := 1, `set_active(true)`, `start_animation(2)`; `SHOT`: `set_collidable`, `explode(position, 2)`; `EXPLODED`: C5, `mark_for_deletion` | none | – | – | – | – | – |
| C5 | `func_80800024_chbilldrillboulder` | r id, variant, ids 8..0, drilled | rubble (big for id 0x322) by `ParticleWorld::run_particle_script(none, position, position, scale)`; one-shot; flag some → store; flag 0x514: drilled → point along yaw − 70 at 450 → `StateMachineWorld::throw_from(main, point, …)` (`func_800F77E8`: main's one form with its default speed and fall); `PlayerWorld::set_input_frozen_of(main, true)`; `CameraWorld::main_enter_pod_with_fixed_camera` (`capod_entrypoint_21`; marker of `first_of_id(0x117)`, none, 0x1D, 0); store 0x5B. Reward: variant 0x33 → `spawn_collectible(index, 4, position)` (`func_800D1000`; not on main: missing item); 0x38 → (index, 2); 0x34..0x37 → ids 2, 0x15, 0x16, 0x17: point y + half the scaled model height, `deferred_mut().push(spawn_bounced hook, id and the point's bits)` (4a's `DeferredCalls::push`; P2-25's words-form `spawn_bounced` (W-7) is not on main: main has `deferred::spawn_bounced(world, &SpawnAt)`, missing item) | none | the point passed as float bits | – | reward variants 0x33..0x38 (others: nothing) | – | actor 0x117 missing: **panic**, D1 |
| C6 | `func_80800024_chbilldrillplate` (bolt first) | w word 4 | row (bolts key, C17) flag set → delete; else tint, word 4 := ±200 by `chance(0.5)` | none | – | – | – | – | – |
| C7 | `func_808000B0_chbilldrillplate` (bolt update) | rw yaw, y, pitch, words 4..6 | state 2: tick (`step_timer_or_expire`) → one-shot, tick := 0.4; yaw wraps up by 600/s; y up by 50/s; `shake_if_drilled(11)` → the bounce's `set_yaw(yaw)` (`chbounce_entrypoint_3`), `start_bounce(0x1B, actor)`, `start_animation(3)`, `clear_prop_flag`, `set_collidable`, one-shot, fall := 1.2; state 3: pitch wraps up by word 4 per s; fall (`step_timer`) → C9; presentation 3 clear (Q-5a3-4) → `start_fade_out_and_delete`, `start_animation(4)`, `set_active(false)` | none | – | yaw and pitch through the angle wrap | – | – | the fall-through into state 1 |
| C8 | `func_80800240_chbilldrillplate` (bolt message) | – | `STRUCK`: `is_drilled_by(argument)` → `set_active(true)`, `start_animation(2)` → 1 | none | – | – | – | – | – |
| C9 | `func_808002A0_chbilldrillplate` | r bolts' state | `actors_of_id(0x3DC, 4)`; remaining = those below state 3; 3 or 0 → row; 0 → store row flag; `start_cutscene(row plate map, row cutscene)` | none | – | – | – | – | the unused actor argument |
| C10 | `func_80800358_chbilldrillplate` (plate first) | w words 4, 7; y; `Carried` | row (plate key, C18); fall speed := 600; rest := y; y += lift; link reset; tint; row carries → height := 25 | none | the lift a halfword made float | – | – | – | the comma expression, `^ 0` |
| C11 | `func_80800408_chbilldrillplate` (plate update) | rw y, words 5..7, timer, lifecycle 20 (started) | states 2, 3: start sound once; 3 also the creak timer → creak; `shake(8)` on the plate and the carried actor; the timer → 2: `detonate_chain_links`, `start_animation(4)`; 3: `start_animation(1)`, `set_active(false)`. State 4: falls (speed grows 2500/s); C16 with the step; below the floor → y := floor, speed 600, landing sound, emitter of 8 (`ParticleWorld::add_emitter`), eight dust bursts around (45° apart, `next_float_in` 100..120), `CameraWorld::start_shake(0, 30, 0.9)`, `EngineWorld::rumble_mut().request_constant(0, 2, 0.3)`, `start_animation(5)`, `set_active(false)`; then the carried actor's y follows, `sync_marker_rotation` | none | – | – | – | – | no floor hit: no landing that frame, DEVIATIONS row (P1-09, Q-5a3-8) |
| C12 | `func_80800738_chbilldrillplate` (plate message) | w word 5, 6, timer, y | `MAP_LOADED` (0x49, P1-02) = row cutscene: `set_active(true)`; flag set → `start_animation(2)`, timer 1, `start_track_at(16)`, C14, part 0, `main_enter_pod_with_node_camera`(own, none, row open shot, 0x900) → 1; else part 1, creak 0.5, `start_animation(3)`, timer 1, `main_enter_pod_with_node_camera`(row waiting shot) → 1. `ACTIVATED`: row leaves the grid → `leave_cube_grid`; `set_model(row model, the marker's animation)` (`func_80103140`); link reset; row carries → `nearest_to_point(position, it)` → link; cutscene not running → flag set: part 0, y := rest; else part 1; the carried follows → **0** | none | – | – | – | – | – |
| C13 | `func_80800924_chbilldrillplate` (plate draw) | r word 5 | row fixed part → 0, else word 5; `set_part_selector(1, it)`; standard draw | none | – | – | – | – | the missing `return` |
| C14 | `func_80800978_chbilldrillplate` | – | map 0x101: four `spawn_at_point(0x473, offset + position, 0)` at (±180, 480, ±180) in the order ++, −+, +−, −−; 0x107: (±130, 20, ±130); other maps nothing | none | – | – | – | – | the re-based actor pointer (the port returns nothing: the plate's index is stable) |
| C15 | `func_80800B9C_chbilldrillplate` | – | map 0x101: point (180, 680, 180) + position; 0x107: (130, 220, 130) + position; `set_vector(point)`, `send_to_actor_id(0x473, TARGET_DETONATE, 0)`, one-shot at the point | none | – | – | – | – | – |
| C16 | `func_80800C98_chbilldrillplate` | – | segment from 20 + extra above to 20 below; `clear_prop_flag`; `segment_hit(…, 0x20020)`; `set_prop_flag`; hit → its y | none | – | – | – | – | – |
| C17 | `func_80800FCC_chbilldrillplate` | – | the row whose bolts map is the current map; none: **panic** (every caller reads through it) | none | – | – | – | – | – |
| C18 | `func_80801020_chbilldrillplate` | – | the row whose plate map is the current map; none: **panic** | none | – | – | – | – | – |
| C19 | `func_80800D5C`, `func_80800DA4`, `func_80800F24_chbilldrillplate` (cover) | r state, timer | first: row flag set → delete; else tint. Update: state 2 and `step_timer` → origin 150 below; one-shot; emitter of 5; five bursts 72° apart (random 100..120, scale 1.4); `explode(origin, 8)`. Message: `ACTIVATED`: row flag set → `start_animation(2)`, timer 0.16, `set_active(true)`; `EXPLODED`: `set_exploder_speed(F1, 500, 600)` | none | – | – | – | – | the first update's missing value |
| C20 | `func_80800000_chfantasydrillfield` | w position, yaw | rank = piles (`actors_of_id(0x40A, 8)`) with a lower placement; position, yaw := `places[rank]`; `sync_marker` | none | – | – | – | – | – |
| C21 | `func_808000C4_chfantasydrillfield` | w records | the records' placements from `props_with_id(0x40A, 8)`, items −1; the exchange pass (as the C); seed: 0x1DC set → four bits from 0x1DD; else `next_int_in(0, 16)`, its bits stored, 0x1DC set; `next_u32` kept, `set_primary_seed(seed)`; draw rows with `next_int_in(0, 8)` until C22; `set_primary_seed(kept)` | none | – | – | – | – | the unused argument |
| C22 | `func_80800360_chfantasydrillfield` | r records | all eight items ≠ −1 | none | – | – | – | – | – |
| C23 | `func_808003C8_chfantasydrillfield` | rw records | the record with the placement: its item, placement := 0; all taken → clear 0xA0F. The C tests a ninth record past the eight (past the overlay's `.bss`): the port counts it as "not taken" without the read, DEVIATIONS row (P1-08, Q-5a3-2) | none | – | – | – | – | – |
| C24 | `func_8080048C`, `func_808004E8_chfantasydrillfield` | w word 7 | first: C20; 0xA0F clear → set, C21; item row := C23(placement). Update: state 1 → `set_active(false)`; 2 → `shake_if_drilled(11)` → `defer_message(1)` | none | – | – | – | – | [D] C20 without the actor |
| C25 | `func_8080054C_chfantasydrillfield` | r word 7; w lifecycle 16 | `SHOT`: drilled → active, `start_animation(2)`. `AFTER_LOOP`: point 200 below (`map_segment_hit` from 200 above, `func_800BEF00`); item 0 → marker deleted; 0x1F7 → `spawn_collectible_now(0x16, 2, point, 3)` (`func_800D10D4`; not on main: missing item); else `spawn_at_point(item, point, 0)`: id 0x3DB → yaw 20, 0x40D → its variant := the row; argument ≠ 0 → store 0x335 + row, `explode_skeleton_at(position)`, `set_collidable`, `clear_prop_flag`, marker deleted. `SKELETON_EXPLODED`: `skeleton_dust`. `ACTIVATED`: flag set → lifecycle 16 := 0, collidable, prop flag clear; 0 → deleted; 0x1F7 → spawned → deleted, else `defer_message(0)`; else no such actor within the scaled radius → `defer_message(0)`; always clear 0xA0F. All → 1 | none | – | – | item rows 0..7 (Q-5a3-9) | – | a spawn that fails: **panic**, D1; the unused read of the collectible's actor |
| C26 | `func_808019CC_chheggy`, `func_80801A00_chheggy` | – | update: `shake_if_drilled(11)` → `defer_message(1)`. `SHOT`: `set_active(true)`, `is_drilled_by` (result unused), `start_animation(2)`. `AFTER_LOOP`: store 0x581, `explode_skeleton_at`, collidable, prop flag clear. `SKELETON_EXPLODED`: F1, `skeleton_dust`, `set_skeleton_section` (1, 0), (2, 1) (`chskeletonexplode_entrypoint_3`), marker deleted. `PRE_DRAW`: `standard_pre_draw`, `set_part_selector` (1, 1), (2, 0) | none | – | – | – | – | – |
| C27 | `skeleton_dust` (NEW) | – | `play_packed_positional` at the position (`func_800C4140`; not on `SoundWorld` yet: missing item); dust bursts of 6 and 3 | none | the packed words are code literals | – | – | – | – |
| C28 | the 8 getters: `chbilldrillboulder_entrypoint_0`, `chbilldrillboulder_entrypoint_1`, `chbilldrillboulder_entrypoint_2`, `chbilldrillplate_entrypoint_0`, `chbilldrillplate_entrypoint_1`, `chbilldrillplate_entrypoint_2`, `chfantasydrillfield_entrypoint_0`, `chheggy_entrypoint_1` | – | – | none | – | – | – | descriptors; word 15 of the boulders (Q-5a3-7) | – |

## 3. State

- **T6 `Bolt`** (local words 4..6: `spin`, `tick`, `fall_time`), **T7
  `Plate`** (words 4..7: `rest_height`, `part` (an integer), `creak`,
  `fall_speed`), **T8 `Carried`** (data block 0: `TrackedActor` link,
  `height`), **T11 `DirtPile`** (word 7 `item_row`).
- **T9 `PileRecord { placement, item }`** ×8 and the module's
  `DirtPiles { records, data }` (K6: the variables and the ROM content
  in one field of `Content.interactables`, `dirt_pile`). `Default` is
  the `.bss` zero.
- **Views:** state (`kind_state`), timer (`Actor::timer`), drilled/started
  (lifecycle 20: `LifecycleFlags::kind_latch`, PS-1; provisional,
  D-W5-8), lifecycle 16 (`visible`), presentation 3 (`bounces`; Q-5a3-4),
  ids 8..0 (no accessor on main; K0c adds it; Q-5a3-10), the placement (ids
  31..21, 5-0 N22).

## 4. Types

- **T5 `PlateRow`** (fixed, R-rows, ROM): `bolts_map`, `plate_map`,
  `lift`, `model`, `shot_open`, `shot_waiting`, `flag`, `cutscene`,
  `carried`, `leaves_grid`, `fixed_part`. Two lookups (C17, C18) by
  different keys, as the C.
- **T10 `PilePlace { position, yaw }`** (ROM).
- Data: `BoulderData`, `BillDrillPlateData` (rows, sounds, dusts),
  `DirtPileData` (items, places, dust), `CoverData` (dust).
- Constants (code literals, K6): `REWARD_BOULDER` 0x3CF, `BIG_BOULDER`
  0x322, `FIRST_BOULDER` 0x514, `FIRST_BOULDER_SEEN` 0x5B,
  `FIRST_BOULDER_CAMERA` 0x117, `BOLT` 0x3DC, `CHAIN_LINKS` 0x473,
  `HALL_MAP` 0x101, `CHAMBER_MAP` 0x107, `DIRT_PILE` 0x40A, `SHUFFLED`
  0xA0F, `SEED_STORED` 0x1DC, `SEED_BITS` 0x1DD, `FIRST_PILE_BROKEN`
  0x335, `heggy_split_up_cover::BROKEN` 0x581.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | – (NEW, R-lib) | `skeleton_dust(world, actor, dust)` | pub (crate) helper | C27 | preferred |
| F2 | `chbilldrillboulder_entrypoint_0`, `_1`, `_2` | `bill_drill_boulder::entry`/`big_entry`/`reward_entry` (+ infos) | pub | C28 | fixed |
| F3 | `func_80800024_chbilldrillboulder` | `broken(world, actor)` | private | C5 | preferred |
| F4 | `func_8080026C_chbilldrillboulder` | `bill_drill_boulder::update` | hook | C3 | fixed |
| F5 | `func_808002C4_chbilldrillboulder` | `bill_drill_boulder::first_update` | hook | C2 | fixed |
| F6 | `func_808003F0_chbilldrillboulder` | `bill_drill_boulder::on_message` | message hook | C4 | fixed |
| F7 | `func_808004D4_chbilldrillboulder` | `boulder_flag(world, actor) -> Option<GameFlag>` | private | C1 | preferred |
| F8 | `chbilldrillplate_entrypoint_0`, `_1`, `_2` | `bill_drill_plate::bolt_entry`/`plate_entry`/`cover_entry` (+ infos) | pub | C28 | fixed |
| F9 | `func_80800024_chbilldrillplate` | `bolt_first_update` | hook | C6 | fixed |
| F10 | `func_808000B0_chbilldrillplate` | `bolt_update` | hook | C7 | fixed |
| F11 | `func_80800240_chbilldrillplate` | `bolt_on_message` | message hook | C8 | fixed |
| F12 | `func_808002A0_chbilldrillplate` | `count_bolts(world)` | private | C9 | preferred |
| F13 | `func_80800358_chbilldrillplate` | `plate_first_update` | hook | C10 | fixed |
| F14 | `func_80800408_chbilldrillplate` | `plate_update` | hook | C11 | fixed |
| F15 | `func_80800738_chbilldrillplate` | `plate_on_message` | message hook | C12 | fixed |
| F16 | `func_80800924_chbilldrillplate` | `plate_draw` | draw hook | C13 | fixed |
| F17 | `func_80800978_chbilldrillplate` | `spawn_chain_links(world, plate)` | private | C14 | preferred |
| F18 | `func_80800B9C_chbilldrillplate` | `detonate_chain_links(world, plate)` | private | C15 | preferred |
| F19 | `func_80800C98_chbilldrillplate` | `floor_below(world, plate, extra_height) -> Option<f32>` | private | C16 | preferred |
| F20 | `func_80800D5C_chbilldrillplate` | `cover_first_update` | hook | C19 | fixed |
| F21 | `func_80800DA4_chbilldrillplate` | `cover_update` | hook | C19 | fixed |
| F22 | `func_80800F24_chbilldrillplate` | `cover_on_message` | message hook | C19 | fixed |
| F23 | `func_80800FCC_chbilldrillplate` | `row_of_bolts(world) -> PlateRow` | private | C17 | preferred |
| F24 | `func_80801020_chbilldrillplate` | `row_of_plate(world) -> PlateRow` | private | C18 | preferred |
| F25 | `func_80800000_chfantasydrillfield` | `place(world, pile)` | private | C20 | preferred |
| F26 | `func_808000C4_chfantasydrillfield` | `shuffle(world)` | private | C21 | preferred |
| F27 | `func_80800360_chfantasydrillfield` | `all_assigned(world) -> bool` | private | C22 | preferred |
| F28 | `func_808003C8_chfantasydrillfield` | `take_item(world, placement) -> i32` | private | C23 | preferred |
| F29 | `func_8080048C_chfantasydrillfield` | `dirt_pile::first_update` | hook | C24 | fixed |
| F30 | `func_808004E8_chfantasydrillfield` | `dirt_pile::update` | hook | C24 | fixed |
| F31 | `func_8080054C_chfantasydrillfield` | `dirt_pile::on_message` | message hook | C25 | fixed |
| F32 | `chfantasydrillfield_entrypoint_0` | `dirt_pile::entry`/`info` | pub | C28 | fixed |
| F33 | `func_808019CC_chheggy` | `heggy_split_up_cover::update` | hook | C26 | fixed |
| F34 | `func_80801A00_chheggy` | `heggy_split_up_cover::on_message` | message hook | C26 | fixed |
| F35 | `chheggy_entrypoint_1` | `heggy_split_up_cover::entry`/`info` | pub | C28 | fixed |

38 originals: 32 rows of one original, F2 and F8 with three each.

## 6. The cut

| Module | File | Functions | C lines |
|---|---|---|---|
| `interactables::bill_drill_boulder` | `bill_drill_boulder.rs` | 8 | 277 |
| `interactables::bill_drill_plate` | `bill_drill_plate.rs` | 19 | 595 |
| `interactables::dirt_pile` | `dirt_pile.rs` | 8 | 321 |
| `interactables::heggy_split_up_cover` | `heggy_split_up_cover.rs` | 3 | 135 (of 720) |

`skeleton_dust` lives in `interactables::breakables` (the library, N-16)
beside F1..F3 of U1; the scratch has it in this unit's file only for the
check.

## 7. Idioms

- **Rows (R-rows):** `PlateRow` keyed twice; a missing row panics (every
  caller reads a field through the C's null).
- **Timers:** `step_timer` / `step_timer_or_expire` (bt-core, ported) on
  the named fields; no hand-written countdown.
- **The spawn's out-pointer (C14):** the C passes the plate's pointer to
  be re-based after each spawn; the port's `ActorIndex` is stable, so
  F17 returns nothing and C12 goes on with the plate (T, fixed).
- **Deferred calls (P2-25, Q-5a3-6):** the reward's bounced spawn is
  `deferred_mut().push(spawn_bounced_hook, words)` with 4a group 2's
  words-form `spawn_bounced` (wave-4 change: work item W-7; not on main:
  main's `deferred::spawn_bounced` takes a `SpawnAt`, see PC_5a-3 §5);
  the words are the id and the point's bits, as the C (the hook decodes
  them).
- **The shuffle (C21)** keeps the C's exchange pass and draw loop as they
  are (the result is per-save state; O7 for the RNG calls: `next_u32`
  before `set_primary_seed`, restored after).
- **R-lib, not R-param:** the dirt pile and the cover share only the dust
  (F1); their `AFTER_LOOP` and `SKELETON_EXPLODED` differ (the cover
  reads the exploder, sets sections, ignores the argument).

## 8. Names

`bill_drill_boulder` (`broken`, `boulder_flag`, `REWARD_BOULDER`, …);
`bill_drill_plate` (`bolt_…`, `plate_…`, `cover_…`, `count_bolts`,
`spawn_chain_links`, `detonate_chain_links`, `floor_below`,
`row_of_bolts`, `row_of_plate`, `PlateRow`, `Bolt`, `Plate`, `Carried`);
`dirt_pile` (`place`, `shuffle`, `all_assigned`, `take_item`,
`PileRecord`, `PilePlace`, `DirtPiles`, `DirtPile`); `heggy_split_up_cover`
(`BROKEN`). Messages: `STRUCK`, `SHOT`, `AFTER_LOOP`,
`SKELETON_EXPLODED`, `MAP_LOADED` (P1-02), `PRE_DRAW`, `ACTIVATED`,
`EXPLODED`, `TARGET_DETONATE` (P1-03).

## 9. For the specification and the adapter

- **Oracle trials:** each boulder kind drilled and shot; the first
  boulder drilled (throw) and shot (no throw); each reward variant;
  the bolts drilled one by one (cutscenes at three and none); the
  plate's two cutscene branches on maps 0x101, 0x107 and the third row's
  map; the plate's fall with and without a floor (Q-5a3-8); the cover;
  the dirt piles: a new save (seed drawn), a saved seed, all eight broken
  (Q-5a3-2), a broken pile with its item collected and not.
- **Assembly checks:** the missing `return`s (C13, C19); C2's and C24's
  calls without the actor.
- **Adapter:** the records (`.bss`) and `DirtPile`'s word 7; the plate's
  `Carried` block (the `TrackedActor` link, as 4a g3's adapter does).
- **DEVIATIONS rows this unit adds:**
  - *G, the dirt pile's ninth record (C23, P1-08).* The original tests a
    ninth record that lies past the overlay's `.bss` end and reaches it
    in normal play once all eight piles took their item; the port treats
    it as "not taken" (0xA0F is then cleared only by `ACTIVATED`) and does
    not read it. Reason: the neighbour is runtime memory past the
    overlay's `.bss`, which the port cannot reproduce (W4 OPUS P1-24
    reproduced only reads into constant ROM content), and a panic would
    stop a run the original survives; so P1-25's form: a fixed answer and
    this row. Checked by the oracle trial with all eight piles broken.
  - *The plate's fall without a floor hit (C11, P1-09).* The original
    compares the height with a stack value nothing set; the port lands
    nowhere that frame. Reason: the path is reachable and the value
    cannot be derived, so it is fixed and recorded (a panic would be
    wrong); the trial of §9 covers it.

## 10. Considered and rejected

- **One "drillable" kind for the boulder, the bolts, the pile, the
  cover:** the drilled step is one kit call each (`shake_if_drilled`,
  `is_drilled_by`), the rest differs.
- **Eight written-out spawn calls for the chain links (C14):** rejected
  for a const array of the four offsets per map (code literals), walked
  in the C's order; the same call per element, so O7 holds (preferred).
- **`Option<PlateRow>`:** no caller tests for none.
- **Reading the ninth record as a panic (Q-5a3-2 (a)):** it would panic
  in normal play.

## 11. Open questions

Q-5a3-2 (the ninth record), Q-5a3-6 (the deferred bounced spawn), Q-5a3-7
(the boulders' word 15), Q-5a3-8 (the plate's fall), Q-5a3-9 (the pile's
item rows, the reward variants), Q-5a3-10 (the prop's value as an index),
Q-5a3-4 (lifecycle 16, 20; presentation 3). All in `breakables.md` §11,
answered there (2026-12-12): P1-08, P2-25, P3-11, P1-09, P2-09, P2-31,
P1-17.

## 12. Checks

- [x] All 38 functions read in full; each listed once.
- [x] Contract complete; no stop point; the panics (D1) listed.
- [x] Thresholds: the bolts' state ≥ 3, remaining 3 and 0, the floor's
      strict test, the fuse-like timers (§9).
- [x] Tables as ROM references; code literals as constants.
- [x] O4: the boulder's flag `Option` (one test); the plate's floor
      `Option` (Q-5a3-8).
- [x] No `&mut` output (F19 returns the height); no stop-point exception.
- [x] No duplicate type (grepped for `PlateRow`, `PileRecord`, `Bolt`).
- [x] One representation per concept; names without positions.
- [x] Originals over 80 lines: none (the plate's update is 77); no
      signature over seven parameters.
- [x] No bodies, formulas, quoted C, initialised values.
- [x] Declarations compile (`cargo check`, 0 errors, 0 warnings).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, PS-1, PS-2, 5a-5 `collectibles`.
- **Q-PC3-3 (D-W5-21).** (a): a private deferred hook of this module decodes the four words into a `SpawnAt` and calls `deferred::spawn_bounced`; no public words form (M11 is not added).
- **M3 (D-W5-19).** The packed positional sound is PS-2's `play_packed_positional_sound`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
