# Plan: `interactables::ice_key_vault_door`, `van_door`, `small_trex_door`, `mermaid_statue_puzzle`, `davy_jones_locker_doors`, `old_king_coal_door`, `bottles_plant_grill`, `madame_grunty_tent_door` (from `ch/icekeydoor.c`, `ch/vandoor.c`, `ch/smalltrexdoor.c`, `ch/mermaidstatue.c`, `ch/lagoon/lockerdoorhits.c`, `ch/boiler/bossdoor.c`, `ch/bottles/plantgrill.c`, `ch/madamegrunty.c` (part); decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and the group-wide questions are in `door.md`.
This unit: the doors a character or a puzzle opens, and three plain
members of the door library.

## 1. Summary

Eight modules, nine kinds:

| Module | Kinds | On |
|---|---|---|
| `ice_key_vault_door` | the vault's door: a sequence of eight states in which the player walks up, a key actor flies along a path into the lock and turns, and the door swings open | own state machine |
| `van_door` | a door per variant that slides open on the van's horn and closes when the van has left; the nearest door of a variant decides | own state machine |
| `small_trex_door` | a rolling door that opens for the small T. rex and holds after a roar | door library |
| `mermaid_statue_puzzle` | the statue (six placed) and the door the solved puzzle opens | the door: door library |
| `davy_jones_locker_doors` | a locker's door: the right one is drawn once per save and breaks on a hit | – |
| `old_king_coal_door`, `bottles_plant_grill`, `madame_grunty_tent_door` | a first update each on the door library's hooks | door library |

**Shared TU (5-0 §7.2).** `ch/madamegrunty.c`: 5c-5 has the larger part
(15 functions); the tent door is two functions and shares no variable
and no table with it. Madame Grunty sends `OPEN` and `CLOSE` to the
door's actor id and reads the door's flag in her first update: the flag
and the actor id are constants of their id spaces (below).

## 2. Contract (ids C…)

"L:" a call of the door library, run for real.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chicekeydoor` (update) | r/w timer, yaw, partner's actor | §7's table | **`VAULT_KEY_FLIES`: C5's** | – | states 0 to 63; the timer's band in each timed state; A: the key as a second actor with its marker |
| C2 | `func_80800318_chicekeydoor` (message hook) | w `IceKeyVault`, state, timer, yaw, both partners, the key's position, scale, lifecycle bit 16 | `PLAYER_NOTICE`: `main_player`, `player_position_of`, a point in front of the lock, `set_control_lock_at`, `start_animation(VAULT_KEY_APPEARS)`, the timer, the kit's `reset_activity_radius(true)`; **reply 0**. `ACTIVATED`: `progress_flag(vault open)` → the open yaw, `defer_message(1)`, `start_animation(VAULT_OPEN)`; else `item_count(ice key)` ≠ 0 → the lock's prop (`first_prop_with_id_near_actor`, `prop_position`, `NodeParameter::high` (yaw)), the path's prop, `paths::find::find_path_at_point` (`_glsplinefind_entrypoint_3`), `start_animation(VAULT_AWAITING_PLAYER)`; else `set_active(false)`, `start_animation(VAULT_SHUT)`; **reply 0**. The deferred message: C2a; reply 1. Else 0 | none (whole numbers to floats) | `key_path` is the path's id as a float | the three messages and one other; a missing prop is outside the domain (the original reads through null) |
| C2a | (the deferred message's arm; helper F2a) | – | `spawn_at_point(the key, position, 0)`; the two partners; argument 0: `path_position(path, 0)`, the start scale; 1: the full scale; `set_collidable` (off) on the key; the key not visible | **the conversion of `key_path` to the id** (a stored float outside the word range), before the key's position is stored, after the partners | – | arguments 0, 1 and another (only the common part) |
| C3 | `func_8080057C_chicekeydoor` (draw) | r partner, frame flag, state; w the key's lifecycle bit 16, position, yaw | the standard draw; with a partner and the frame flag: the key visible; from `VAULT_KEY_TURNS` on: `model_point(door, lock)` as the key's position, `normalize_degrees`; the standard draw of the key; the key not visible | `normalize_degrees`'s (4a) | – | display list: two standard draws |
| C4 | `chicekeydoor_entrypoint_0` and the eight other getters of the unit (`chvandoor_entrypoint_0`, `chsmalltrexdoor_entrypoint_0`, `chmermaidstatue_entrypoint_0`, `chmermaidstatue_entrypoint_1`, `chlagoonlockerdoorhits_entrypoint_0`, `chboilerbossdoor_entrypoint_0`, `chbottlesplantgrill_entrypoint_0`, `chmadamegrunty_entrypoint_1`) | – | – | – | – | unit tests |
| C5 | `func_80800640_chicekeydoor` | r/w the door's timer; w the key's position, pitch, yaw, scale | `step_timer_or_expire`; `remap_clamped`; `path_position`; early in the flight `ParticleWorld::create_from_script` and the spin (`remap_cosine_eased`, `normalize_degrees`); the scale's ramp; when the yaw passes one of two marks upwards: `sin_degrees`, `play_packed_at(a word built from it)` | **the conversion of `key_path`; the conversion in the sound's word** (bounded by the sine: unreachable) | the sound word's shift | the flight's parameter at the two marks of the spin and the scale; the yaw around both marks |
| C6 | `func_8080000C_chvandoor` (first update) | w `VanDoor`, the flag in `target_pitch`, position | the flag = the variant plus a literal; both positions; `main_player`, `!has_transformation_in(van)` → `clear_progress_flag`; `progress_flag` → C9(`VAN_DOOR_OPEN`), the open position; else C9(`VAN_DOOR_SHUT`); `set_draw_layer(0)`; `current_map` is one map → the kit's `subaddieDll_entrypoint_0` | none | the flag is stored as a word in a float field (5-0 T26) | variants 0 to 511 |
| C7 | `func_80800104_chvandoor` (update) | r/w timer, position | opening / closing: `step_timer`, `remap_clamped`, `lerp`, at the end C9(next); open: C10 → `send_to_actor_id(the van doors, CLOSE, variant)`; always `update_loop_sound(position, a slide is running, loop)` | none | – | states 0 to 63 |
| C8 | `func_80800280_chvandoor` (message hook) | r state, variant | the horn's message, in `VAN_DOOR_SHUT`: `player_position_of(argument's player)`, `distance_squared` below a literal → `send_to_actor_id(the van doors, OPEN, variant)`; reply 1. `OPEN` / `CLOSE`: the argument is not the variant → 0; else C9(opening / closing); 1. Else 0 | none | – | the distance at the literal; A: the sends reach every van door, this one included |
| C9 | `func_80800388_chvandoor` | w state, timer; r the flag | `start_animation(state)`; shut: `set_active(false)`, `clear_progress_flag`; opening: `set_active(true)`, the timer, `set_progress_flag`; open: `set_active(true)`; closing: the timer | none | the flag from the float field's bits | [D] `start_animation` is written without arguments (they pass through) |
| C10 | `func_8080044C_chvandoor` | r every van door's variant and position | `first_player_outside_transformations(mask)`: none → false; `player_position_of`; all actors of the kind in the kit's search order; among those of this variant the nearest to the van (the first on a tie) is this door, and it is farther than a literal | none | – | scratch `B_80800690` is not state (§3); at most `VAN_DOOR_GROUP_CAPACITY` doors of a variant |
| C11 | `func_80800000_chsmalltrexdoor` (first update) | w position, lifecycle bit 20, state | `main_player`, `transformation_of` is the small T. rex: `player_position_of`, `distance` below a literal → the bit, `start_animation(door::OPEN)`. A probe from above to below the door: `map_segment_hit` **into the door's position**; the height plus `scaled_model_radius`; L: `make_rolling(yaw + quarter turn, 0, scale × literal, CLOSES + STAYS_ACTIVE, none)`, `set_move_time`, `set_open_delay`, `use_sound_preset` | the builder's (C4 of `door.md`: the radius of 0) | – | O8: the probe's end point is the actor's position (copied out, passed, stored back before the next call); a miss leaves the lowered height |
| C12 | `func_80800150_chsmalltrexdoor` (update) | r state; r/w `hold_timer` | in `door::OPEN` and when `step_timer_or_expire(hold_timer)`: `main_player`, `player_position_of`, `yaw_between_points`, `distance`: near and at an angle above a literal, or far → `send_message(self, CLOSE, 0)`; L: `update` | none | – | the distance and the angle at their literals; the timer is stepped only in `door::OPEN` |
| C13 | `func_80800244_chsmalltrexdoor` (message hook) | w `hold_timer` | one of two attack messages and `attack_on(main_player, marker)` is the roar: the hold time, L: `on_message(OPEN, 0)`; else L: `on_message(message, argument)` | none | – | [D] declared without a result: the library's reply |
| C14 | `func_80800018_chmermaidstatue` (first update) | w `MermaidStatue::section`, state | `kit::section::section_of`, `kit::section::probe_section_floor` (the statue onto the section's floor); `set_progress_counter(input, 0, 3 bits)`; `set_ignored_hit_sources`; `progress_flag(complete)` → `set_collidable` (off), `start_animation(STATUE_SOLVED)` | none | – | [D] the first callee gets the actor through the register |
| C15 | `func_80800094_chmermaidstatue` (update), `func_8080009C_chmermaidstatue` (draw) | r variant | the update is empty; the draw: `ModelRenderWorld::set_part_selector(selector, the statue's number)`, the standard draw | none | – | – |
| C16 | `func_808000E0_chmermaidstatue` (message hook) | – | `SHOT`: C18; `ACTIVATED`: C17, `set_map_part(the hint's part, order + 1)`; reply 1; else 0 | none | – | – |
| C17 | `func_80800150_chmermaidstatue` | – | `progress_flag(order chosen)` clear: `Rng::next_int_in(0, 3)`, `set_progress_counter(order, 2 bits)`, `set_progress_flag`; else `progress_counter(order, 2)` | none | – | Q-5a1-17 (the rows of the order table) |
| C18 | `func_808001B0_chmermaidstatue` | r variant, the order's row | `progress_counter(input, 3)`; at the row's length: nothing; C17; the statue is the row's next: the counter plus one; the last: `!progress_flag(complete)` → `start_track`, `main_enter_pod_with_node_camera`, `send_to_actor_id(the puzzle's door, OPEN, 0)`, `set_progress_flag`; not the last: `start_track`; a wrong statue: the counter 0, `start_track` | none | – | inputs 0 to 7 from the stub |
| C19 | `func_808002C8_chmermaidstatue` (door, first update) | – | L: `make_sliding(…, DELETE_WHEN_OPEN, complete)`; exists: L: `use_sound_preset`, `set_move_time`, `set_open_delay` | none | – | – |
| C20 | `func_80800000_chlagoonlockerdoorhits` (first update) | r variant, the places; w position | `progress_flag(hide)`, then `progress_counter(right locker, 4)`: it is this door → `mark_for_deletion`, done; the place's row times a literal plus the room's corner; `sync_marker_rotation` | none (whole numbers) | – | variants: the nine lockers (Q-5-9) |
| C21 | `func_8080010C_chlagoonlockerdoorhits` (message hook) | – | `SHOT`: `store_progress_flag(hide, true)`, `mark_for_deletion`, `play_script_at`, `run_particle_script`, C22; 1. `ACTIVATED`: C23; 1. Else 0 | none | – | – |
| C22 | `func_808001B0_chlagoonlockerdoorhits` | – | `progress_counter(right, 4)`; `progress_flag(hide)`, `set_map_part`; `progress_flag(hide)` again, `set_map_part` | none | – | the flag is asked twice |
| C23 | `func_8080022C_chlagoonlockerdoorhits` | r variant, the nameplates, the models | `progress_counter(right, 4)`; 0: until the number is 1 to 9: `Rng::next_u32`, `Rng::next_u32`, `set_progress_counter(nameplates, 5 bits)`; then `set_progress_counter(right)`; `progress_counter(nameplates, 5)`; nine times two `set_map_part`; C22; `progress_counter(right)`: this door → `set_collidable` (on); `set_model(the variant's model, 0)` | none | the random words' low four and five bits | the draws' count is random-dependent: compared through the seed |
| C24 | `func_8080000C_chboilerbossdoor` (first update) | r scale; w state | `progress_flag(retry)`, else `ending_cutscene_runs()`: either → `start_animation(door::CLOSED)`; `set_scale`; L: `make_sliding(…, SOLID_PROP + CLOSES, none)`; exists: L: `set_move_time`, `use_sound_preset`; neither → `send_message(self, CLOSE, 0)` | none | – | the kind starts in `door::OPEN`: without the retry the door closes in front of the player |
| C25 | `func_8080000C_chbottlesplantgrill` (first update) | r scale | L: `make_sliding(0, quarter turn, scale × literal, none, none)`; exists: L: `set_open_delay`, `set_move_time`, `use_sound_preset`, `set_event_cutscene`, `set_event`; `set_draw_layer(0)`; `!cutscene_runs` and (`progress_flag(a)` or `progress_flag(b)`) → `mark_for_deletion` | the builder's | – | – |
| C26 | `func_80800A30_chmadamegrunty` (first update) | r scale | L: `make_sliding(0, quarter turn, literal × scale, four options, tent flag)`; exists: L: `set_move_time`, `set_close_delay` | the builder's | – | – |

Exceptions: **O6:** none (C11's probe writes a position the kind owns:
O8 above). **O9:** C2a and C5: `key_path` 3.0e9 (C2a: the key exists
and the partners are linked, its position is the spawn's; C5: the timer
is stepped, nothing else). **O8:** C11; C3 (the key's fields are written
for the draw and stay).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the vault door's local words 0 to 2, 3, 7 | game state | `IceKeyVault { lock_point, lock_yaw, key_path }` (T2) |
| the key actor's local words 4 to 6, written by the door | game state of another kind | `KeyInLock::offset_from_door` (T3; R-other: the key kind is another group's, Q-5a1-18) |
| the van door's local words 0 to 2, 4 to 6; its `target_pitch` as a word | game state | `VanDoor { closed_position, open_position }` (T6); the view `van_door_flag` over `word_of(target_pitch)` (5-0 T26) |
| `B_80800690_chvandoor` and the two objects behind it (`.bss`) | scratch | a local of C10. Written before every read inside one call; no other function of the TU names it [A]; the adapter does not map it |
| the T. rex door's local word 7; lifecycle bit 20 (written, never read) | game state | `SmallTrexDoor::hold_timer` (T9); the bit's view `was_open_for_rex` (Q-5a1-5; the store stays) |
| the statue's local word 6 | game state | `MermaidStatue::section` (T11a) |
| `D_80800330_chmermaidstatue`; the lockers' five tables; the vault's and the van door's scripts | initialised data | `MermaidPuzzleData`, `LockerDoorsData`, `IceKeyVaultData`, `VanDoorData` |
| the puzzle's and the lockers' progress (which order, how many hits, the right locker, the nameplates, "hide") | game state in game flags | stays there (`ProgressWorld`'s counters) |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/puzzle_doors.rs` (T1 to T14 there).

- **T2 `IceKeyVault { lock_point: Vec3 (+0x00), lock_yaw: f32 (+0x0C),
  key_path: f32 (+0x1C) }`** with `key_path_id() -> PathId`. `key_path`
  stays a float (O3): the original stores the id converted to a float
  and converts back at each use; the conversion can stop (O9).
- **T3 `KeyInLock { offset_from_door: Vec3 }`** (+0x10 of the key's
  block): a stand-in for the key kind's state.
- The vault's eight states (`VAULT_*`).
- **T6 `VanDoor`**, its four states, `VAN_DOOR_GROUP_CAPACITY: usize`
  (R-4.11: the original's buffer holds that many doors of one variant
  and overflows beyond; the port asserts the bound in debug builds and
  has no buffer).
- **T9 `SmallTrexDoor { hold_timer: f32 }`** (+0x1C); the door's block
  is the library's.
- **T11 `MermaidPuzzleData { orders: Vec<[i16; 6]> }`**,
  `STATUES_IN_ORDER`; **T11a `MermaidStatue { section }`**; two states.
- **T13 `LockerDoorsData { burst, crash, models: Vec<u16>, places:
  Vec<[i16; 3]>, nameplates: Vec<u8> }`**, `LOCKER_COUNT`. The
  nameplates are one byte string; a row of nine starts at the offset the
  flags hold (0 to 31): O14, a table and an index.
- Bundles T1, T5, T8, T10, T12, T14.

Constants for the id spaces: `ItemId::ICE_KEY` (5a-5's home);
`GameFlag`: vault open; the van doors' base; the retry flag of Old King
Coal; the grill's two; the tent's; `PROGRESS_JRL_MERMAID_PUZZLE_COMPLETE`
and the three puzzle flags; the lockers' three (`gameflags.h` names
them); `actor_ids::ICE_KEY_IN_LOCK`, `VAN_DOOR`, `MERMAID_PUZZLE_DOOR`,
`MADAME_GRUNTY_TENT_DOOR`; `MapId` of the Inferno; 4c's masks of the van
(two different masks: "is the van" in C6 and the search's in C10),
`TransformationId::SMALL_T_REX`, `AttackKind::ROAR`, two `ControlLock`s;
`Message::PLAYER_NOTICE` (0x32, 4a group 3's), `AFTER_LOOP` (0x3D), the
horn's message (0x19, 4c's name) and the two attack messages (0x1D,
0x1E) under 4d T3's names `SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG`
(P1-03), `SHOT` (0x40, 4a group 3's; P1-03, was `HIT`).

## 5. Functions (ids F…)

| Id | Original | Rust item (module) | Kind | Contract |
|---|---|---|---|---|
| F1 | `func_80800000_chicekeydoor` | `fn vault_door_update` (`ice_key_vault_door`) | ported; 80 lines of C: a `match` of seven arms, each short; the item's display call that five arms end with stays in each arm (it is one call) | C1 |
| F2 | `func_80800318_chicekeydoor` | `fn vault_door_on_message` with F2a `fn make_key(world, door, appears_on_path: bool)` | ported; the deferred message's arm is the helper | C2, C2a |
| F3 | `func_8080057C_chicekeydoor` | `fn vault_door_draw` | ported | C3 |
| F4 | `func_80800640_chicekeydoor` | `fn fly_key(world, door, key) -> bool` | ported | C5 |
| F5–F9 | `func_8080000C`, `func_80800104`, `func_80800280`, `func_80800388`, `func_8080044C` of `chvandoor` | `fn van_door_first_update`, `van_door_update` with F6a `fn van_door_step_slide(world, actor, opening: bool) -> bool`, `van_door_on_message`, `van_door_enter_state(world, actor, state)`, `van_left_nearest_door(world, actor) -> bool` (`van_door`) | ported; F6a is the block the two sliding states share (O7: step, remap, lerp, then the caller enters the next state) | C6–C10 |
| F10–F12 | `func_80800000`, `func_80800150`, `func_80800244` of `chsmalltrexdoor` | `fn small_trex_door_first_update`, `…_update`, `…_on_message` (`small_trex_door`) | ported | C11–C13 |
| F13–F18 | `func_80800018`, `func_80800094`, `func_8080009C`, `func_808000E0`, `func_80800150`, `func_808001B0` of `chmermaidstatue` | `fn mermaid_statue_first_update`, `…_update`, `…_draw`, `…_on_message`, `fn puzzle_order(world) -> i32`, `fn statue_hit` (`mermaid_statue_puzzle`) | ported | C14–C18 |
| F19 | `func_808002C8_chmermaidstatue` | `fn mermaid_door_first_update` | ported | C19 |
| F20–F23 | `func_80800000`, `func_8080010C`, `func_808001B0`, `func_8080022C` of `chlagoonlockerdoorhits` | `fn locker_door_first_update`, `locker_door_on_message`, `fn show_right_locker(world)`, `fn set_lockers_up` (`davy_jones_locker_doors`), with `fn right_locker(world) -> i32` (the counter's read, four uses) | ported | C20–C23 |
| F24 | `func_8080000C_chboilerbossdoor` | `fn old_king_coal_door_first_update` (`old_king_coal_door`) | ported | C24 |
| F25 | `func_8080000C_chbottlesplantgrill` | `fn plant_grill_first_update` (`bottles_plant_grill`) | ported | C25 |
| F26 | `func_80800A30_chmadamegrunty` | `fn tent_door_first_update` (`madame_grunty_tent_door`) | ported | C26 |
| F27–F35 | the nine getters (C4) | K2's pair per kind: `vault_door_`, `van_door_`, `small_trex_door_`, `mermaid_statue_`, `mermaid_door_`, `locker_door_`, `old_king_coal_door_`, `plant_grill_`, `tent_door_` | ported | C4 |

35 originals: 35 ported.

Descriptor slots, from the C: the vault: update, draw, message hook, no
first update, the standard handlers; the van door: first update, update,
message hook; the T. rex door: three hooks; the statue: four hooks and
the standard handlers; the puzzle's door, Old King Coal's door, the
plant grill, the tent door: their first update and the library's two
hooks; the locker door: first update, message hook, `do_nothing` as
update, 4a group 3's `draw_nothing_with_model` as draw.

**Demand:** 4c: the five calls with which a kind makes the main player
walk to a point and report to a marker (`func_8008F8B0`, `_F8D8`,
`_F904` with `forward_player_notice` as the hook, `_F938`, `_F990`: 4c
maps them to its drone's entry points; one method or five, 4c decides),
`set_control_lock`, `set_control_lock_at`, `attack_on`,
`transformation_of`, `has_transformation_in` (all on main: the drone
calls are `main_player_reset_drone_walk`, `main_player_set_drone_byte_04`,
`main_player_set_drone_on_arrival`, `main_player_set_drone_byte_05`,
`main_player_walk_to`). `CollectiblesWorld::item_count` (on main);
`func_800D1824` (shows the item), `func_800D1804` (uses the item up):
the 0 and −1 forms of `CollectiblesWorld::add_to_counter`
(`func_800D175C`, on main; provisional, D-W5-23: 5-0's `add_items` is
this method, not missing). 4d/4b:
`_gccubesearch_entrypoint_0`, `_gspropctrl_entrypoint_11`, `_12`,
`_glsplinefind_entrypoint_3`, `func_800D7520` (the path of an id; with
`bt_core::math::spline_path::position` direct), `func_800BF744` (a map
part's mode), `func_800BEF00` (`map_segment_hit`, 4b's signature),
`current_map`, `ending_cutscene_runs`, `cutscene_runs`. `ProgressWorld`:
the counters in flags, the store by value. The kit and the framework as
4a names them: `player_in_territory`, `first_player_outside_transformations`,
`kit::find`'s first / next as an iterator, `kit::section::section_of` and
`probe_section_floor`, `subaddieDll_entrypoint_0`, `_4`, `model_point`, `spawn_at_point`,
`defer_message`, `set_scale`, `set_model`, `set_ignored_hit_sources`,
`set_draw_layer`. `bt_render`: the part selector (R-lower).

## 6. The cut

Eight files, one per module. No helper beyond §5's; `vault_door_update`
and `set_lockers_up` are the longest (80 and 25 lines of C).

## 7. Idioms

- **The vault's states** (C1): `VAULT_SHUT`, `VAULT_OPEN`: nothing.
  `VAULT_AWAITING_PLAYER`: `player_in_territory` → the main player is
  sent to `lock_point` and reports to the door's marker;
  `VAULT_PLAYER_WALKS`. That state only shows the item.
  `VAULT_KEY_APPEARS` (entered by the player's report, C2): the timer →
  `defer_message(0)` (which makes the key, C2a), the flight's time, the
  shot, a jingle, the item used up, `VAULT_KEY_FLIES`. There: with a
  partner, `fly_key` until its time is over → a sound, the turn's time,
  `VAULT_KEY_TURNS`. There: the timer → the key's offset from the door,
  the door's time, the key's pitch, a sound, `VAULT_OPENING`; else the
  pitch follows the timer. `VAULT_OPENING`: the timer → the open yaw,
  the player's lock released, the flag, the loop stopped, a sound, the
  kit call, `VAULT_OPEN`; else the loop sound and the yaw. The five
  states from `VAULT_PLAYER_WALKS` to `VAULT_OPENING` each end with the
  item's display call.
- **The key is another actor** (R-other): the door looks it up by the
  partner's marker at every use (after the spawn, after a draw) and
  writes its fields in short borrows; the door holds no index across a
  call.
- **`van_left_nearest_door`** needs no sort: the original sorts the
  variant's doors by distance (insertion sort, strict comparison, so the
  first found stays first among equals) and asks whether this door is
  the first. The port keeps the first minimum in the search's order.
  The order claim: the kit's search order, as the original.
- **`set_lockers_up`'s draw** repeats while the number is 0 or above 9,
  and draws the nameplates' offset inside the same loop (it is stored
  every round); the offset of the last round stays.
- **C22 asks the "hide" flag twice** (two stub calls).
- **C24:** the local is true when the door must already be closed; then
  the state is set to `door::CLOSED` before the builder. Otherwise the
  builder finds the kind's first state (open), and the door is told to
  close.
- **C11** lowers the position by a literal before the probe; the probe
  writes the hit point into it; the radius is added whether or not the
  probe hit.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `icekeydoor` | the **vault door**; actor 0x513 the **key in the lock** |
| its `actorData[0..3]`, `[3]`, `[7]` | `lock_point`, `lock_yaw`, `key_path` |
| `vandoor`'s `actorData[0..3]`, +0x28 | `closed_position`, `open_position` |
| `func_8080044C_chvandoor` | `van_left_nearest_door` |
| `lockerdoorhits` | a **locker door**; flag counters: the **right locker**, the **nameplates' offset** |
| `mermaidstatue`'s counters | the **order**, the **input** count |
| `boiler/bossdoor` | Old King Coal's door |
| message 0x32, 0x19, 0x1D / 0x1E | `PLAYER_NOTICE`, the horn (4c's name), the two attack messages (4d T3's `SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG`, P1-03) |

## 9. For the specification and the adapter

- **Vault door:** `IceKeyVault` ↔ floats at actor +0x18 to +0x24 and
  +0x34; the key as a second actor of the case whose marker is the
  door's partner (and the reverse); `KeyInLock` ↔ three floats at the
  key's +0x28; states 0 to 9; the timers at 0; `key_path` 0, 1, 3.0e9;
  `path_position` and the props from stubs; the spawn's stub hands out
  the key.
- **Van door:** `VanDoor` ↔ six floats; `target_pitch`'s bits as the
  flag (flag numbers, and a pattern that is not a small number: 5-0
  §9); several van doors in the case for C10 (one, two of a variant at
  equal distance, one of another variant); the van's distance at the
  literal.
- **T. rex door:** the probe's stub answers hit and miss and writes the
  end point; the door's block by the library's model.
- **Statue:** the order table from the image; the counter's stub 0 to
  7; `random_int_in` drawn through the seed.
- **Lockers:** the tables from the image; the right locker's counter 0
  (the loop: the seed decides the rounds), 1, 9, 10, 15; the nameplates'
  offset 0 and 31.
- **Unit tests only:** the descriptors' slots; `key_path_id`;
  `van_left_nearest_door`'s tie rule.

## 10. Considered and rejected

- **The key as an owned sub-entity of the door** (the mapping's note):
  it is an actor with a kind of its own that the framework draws and
  removes; the door links to it by marker (R-other).
- **`key_path: PathId`:** the stored bits are a float (O3, O9).
- **A sorted `Vec` of doors in C10:** only the first element is used.
- **Keeping the puzzle's progress in the statue's state:** the original
  keeps it in game flags, shared by the six statues and saved.
- **One "arena door" function for Old King Coal's door and the other
  bosses' doors** (5b's): the first updates differ in conditions and
  order; each is a member (5-0 N-1).

## 11. Open questions

- **Q-5a1-17 (data against code, `mermaid_statue_puzzle`).** The order
  is drawn from four values and stored in two bits; the decompilation
  declares the table with three rows, and the bytes after it are the
  statue's descriptor. Options: (a) the loader reads the rows up to the
  descriptor and the port panics for an order beyond them; (b) the
  drawing function's range is checked first (`next_int_in`'s upper
  bound may be exclusive: then three rows are all). Recommended: (b),
  then (a) if four values are possible, reported as a bug of the
  original (category G). Assumed: the rows the image has before the
  descriptor; panic beyond.
- **Q-5a1-18 (R-other).** The key in the lock (actor id 0x513) gets its
  position, scale, pitch, yaw, its visibility bit and three floats of
  its local block from the vault door. Its kind's module is not in this
  group. Recommended: 5a-5 (the ice key's group) declares the key's
  state with `offset_from_door`; this plan's `KeyInLock` is the stand-in
  and moves there.
- Q-5a1-3 (the visibility bit), Q-5a1-5, Q-5-4 (the van door's flag in
  `target_pitch`) apply.

## 12. Checks

- [x] All 35 functions read in full (and the rest of
      `ch/madamegrunty.c`); each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: §9.
- [x] Tables by O14 (rows and offsets); the key by marker.
- [x] Closed sets, flags, sentinels: the states; `key_path` (O3);
      partners (`Option<MarkerId>`, one test).
- [x] No `&mut` output of the unit's own; O8 and O9 named with inputs.
- [x] No duplicate type (grep for `Vault`, `VanDoor`, `Locker`,
      `Mermaid`).
- [x] Long function: `vault_door_update` (arms); no signature over seven
      parameters.
- [x] Repeated blocks: F6a; `right_locker`.
- [x] Names: no positional name.
- [x] Data as ROM content, no values; no bodies; ids.
- [x] The declarations compile (`src/puzzle_doors.rs`).
- [ ] Not checked: the kit's search order for C10 against the actor
      array's order; `next_int_in`'s bounds (Q-5a1-17); the key kind's
      own TU (which reads `offset_from_door`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, PS-2, 5a-5 `stop_n_swop` (`IceKey`).
- **M8 (D-W5-23).** Not missing: the item calls are `CollectiblesWorld::add_to_counter` (its 0 and −1 forms).
- **M5 (D-W5-19).** The packed and script plays are PS-2's.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
