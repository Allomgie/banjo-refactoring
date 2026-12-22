# Plan: `bt_game_content::world::environments::mayahem_temple::prison_compound`, `bt_game_content::world::environments::mayahem_temple::jade_statues`, `bt_game_content::world::environments::mayahem_temple::targitzan_temple` (from `ch/prisonbits.c` (its first 14 functions), `ch/jadestatue.c`, `su/templeboss.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 24 = plan 24 (`chprisonbits_entrypoint_4` leaves with 5c-5's
> Dilberta, P3-03: then 23), names in full; §2.1 gives main's items (the
> group's map is `power_huts.md` §0.4; where a row's word differs, they
> win); row C10: after a wrong press the index only restarts when the
> first digit's switch is down; actor 0x2B4 is main's `STATUE_DOOR`;
> flag 0 is `GameFlag::FLAG_0` (D-W5-82); record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

Group 5d-2; shared sections in `power_huts.md` §0. The rest of
`prisonbits.c` (from `8080044C` and `chprisonbits_entrypoint_5`) is the
prison Dilberta, planned by 5c-5 (`bill_and_dilberta.md`, `in_prison`).

## 1. Summary

- **Prison compound** (14 functions): the cell door (0x11E, 5a-1's yaw
  door bound to flag 0xD5) and its **code lock**, three switches (0x11F,
  0x120, 0x121; 5a-2's switch library) bound to the scratch flags 0, 1,
  2. The left switch (0x11F) holds the code (data block 1): on its first
  update it picks one of three five-press orders (the 2-bit counter
  0x32B, chosen at random once) and places itself 0xAF left of the
  middle switch; the right one places itself 0xAF to the right. Every
  press sends `messages::SWITCH_REPORTED` to the left switch, which checks the press
  against the code: a right press advances, a wrong one resets, the
  last one sets flag 0xD5 and opens the door. Also Dilberta's descriptor
  getter (Q-5c5-8).
- **Jade statues** (9): twenty statues (0x2B3, collectibles of category
  5 by variant − 0x32) spin; touched, each breaks with a sparkle, counts
  on the UI counter 0xEE and tells the temple's statue door (0x2B4) at 10 and at 20. A
  **counter** kind (0x53C) keeps the UI counter and removes the
  statues once all twenty are broken.
- **Targitzan's temple** (1): the warp router between the temple's
  chambers (maps 0x177, 0x178, 0x17A) with flag 0x9D2 swapping the two
  doors.

## 2. Contract (ids C)

Code lock: data block 1 of the left switch T1 `CodeLock`. Switches:
5a-2's `Switch` part; bit 19 `kind_latch_2` (the door is open: presses
ignored). Statue: bit 20 `kind_latch` (touched); activity bit 12
`drawn_this_frame`; the variant.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chprisonbits_entrypoint_0`, `chprisonbits_entrypoint_1`, `chprisonbits_entrypoint_2`, `chprisonbits_entrypoint_3`, `chjadestatue_entrypoint_0`, `chjadestatue_entrypoint_1` | – | – | – | – | descriptors: door (`door::update`, C7, `door::on_message`); switches (animation table `D_8011A270` of the switch library, `switch::update`, first updates C4, C5, C6, message C9); statue (update C12, `follow_path`, draw C13, handlers `func_80108ED0`, C11, spawn hook, C14); counter (C17, `follow_path`, standard draw, C16) | – | registry rows | – |
| C2 | `chprisonbits_entrypoint_4` | – | returns 5c-5's `dilberta::in_prison::in_prison_info()` (the Q-5c5-8 answer, §11) | – | – | – | – | registry row | – |
| C3 | `func_8080003C_chprisonbits` (`bind`), `func_80800280_chprisonbits` (`switch_flag_set`) | – | `bind_flag(actor, flag)`; `progress_flag(flag)` | none | K&R passthroughs: called without the arguments the callee reads (they stay in the registers) [D] | none | – | – | the results |
| C4 | `func_808000C0_chprisonbits` (left switch: first update) | block 1; bit 19 | index := 0; `progress_counter(CODE_ROW, 2)` 0 → set it to `next_int_in(0, 3) + 1`; code[0..5] := the ROM order row (counter − 1); code[5] := 0; C8(0, −0xAF); bit 19 := `progress_flag(DOOR_OPEN)` | none | the order table copied whole to the stack before indexing | none | rows 1..3 | RNG stub | – |
| C5 | `func_808001E0_chprisonbits` (middle switch: first update) | switch part | C3 `bind(1)` | none | K&R | none | – | – | – |
| C6 | `func_80800200_chprisonbits` (right switch: first update) | position | C8(2, 0xAF) | none | K&R | none | – | – | – |
| C7 | `func_80800224_chprisonbits` (door: first update) | – | `make_yaw(90, 0x60, DOOR_OPEN)` → `use_sound_preset(5)`, `set_move_time(3.0)`, `set_event(0, 0, 0x10)` | none | the floats passed as words (K&R) [D]; untyped return | none | door made or not | – | – |
| C8 | `func_8080005C_chprisonbits` (`place_beside_middle`) | position | middle := `first_of_id(MIDDLE_SWITCH)` (panics when missing, as the C reads through it); x := middle x + offset; z := middle z; C3 `bind(flag)` | none | the offset an integer converted to float | none | – | – | – |
| C9 | `func_808002A0_chprisonbits` (switches: message hook) | – | `switch::messages::SWITCH_PRESSED` → `send_to_actor_id(LEFT_SWITCH, messages::SWITCH_REPORTED, 0)`, 1. `messages::SWITCH_REPORTED` → C10, 1. `STOOD_ON_TALK`: `DOOR_OPEN` → 0, else as default. Default → `switch::on_message` | none | – | none | – | – | – |
| C10 | `func_80800344_chprisonbits` (`check_press`) | block 1 | code[index] ≠ 0: pressed := C3(code[index] − 1); not → pressed := C3(code[0] − 1), and only when that is pressed index := 0. Pressed: `DOOR_OPEN` → index 0; else index + 1, code[index] = 0 → set `DOOR_OPEN`, `send_to_actor_id(DOOR, door::messages::OPEN, 0)`. Not pressed and any of the flags 0, 1, 2 → index 0 | none | K&R | none | the index 0..5 | – | – |
| C11 | `func_8080000C_chjadestatue` (statue: first update) | latch | `set_scale(0.75)`; `collected_state(variant − 0x32, 5)` or `collected_count(5) ≥ 20` → `mark_marker_for_deletion(own)`; latch := false; `set_collidable(not STATUES_INTANGIBLE)` | none | – | none | – | – | – |
| C12 | `func_80800098_chjadestatue` (statue: update) | yaw; latch | yaw −= dt × 120; `set_active(false)`; latch → C15, `mark_marker_for_deletion(own)` | none | – | none | – | dt stub | – |
| C13 | `func_80800104_chjadestatue` (statue: draw) | – | standard draw (K&R passthrough); `drawn_this_frame` → `set_active(true)` | none | – | none | – | – | – |
| C14 | `func_80800140_chjadestatue` (statue: message hook) | latch | `ACTIVATED` → `set_ignored_hit_sources(0x44)`. `TOUCHED` → latch := true, `reset_activity_radius(true)`. `OWNER_GONE` (0x2C) → `mark_for_deletion`. 1; others 0 | none | – | none | – | – | – |
| C15 | `func_808001C0_chjadestatue` (`break_statue`) | – | `spawn_sparkle(position, 0xC)`; `mark_collected(variant − 0x32, 5)`; count := `collected_count(5)`; `set_counter(HudItem(0xEE), count, 0)`; `start_track_at(0xE, 0x3E80)`; count 10 → `send_to_actor_id(STATUE_DOOR, door::messages::OPEN, 0)`; 20 → `(…, 1)` | none | K&R | none | counts 10, 20, others | – | – |
| C16 | `func_8080026C_chjadestatue` (counter: first update) | – | `collected_count(5) ≥ 20` → `mark_for_deletion` | none | untyped return | none | – | – | – |
| C17 | `func_808002A4_chjadestatue` (counter: update) | – | count; `set_counter(HudItem(0xEE), count, 0)`; ≥ 20 → `send_to_actor_id(STATUE, OWNER_GONE, 0)`, `mark_for_deletion` | none | untyped return | none | – | – | – |
| C18 | `sutempleboss_entrypoint_0` (`warp_target`) | flag 0x9D2 | not `state_lacks_trait_20000(main)` → (0, 0). Map 0x177 → (0x178, `DOORS_SWAPPED` ? 2 : 1). 0x17A → (0x178, swapped ? 1 : 2). 0x178: pos := the node prop's position as floats (`prop_position(node)`); the distances to the props (1, 0) and (2, 0) near pos (`prop_with_id_and_value_nearby`); exit := 0 when the first is nearer, else 1; `collected_state(2, 1)` → boss := swapped ? exit ^ 1 : exit; else boss := 0, `store_progress_flag(DOORS_SWAPPED, exit)`; (boss ? 0x17A : 0x177, 1). Other maps: the outputs unwritten | none | the outputs through pointers (O6: returned as `Option<(MapId, i32)>`; `None` for other maps, the caller's values stay); `collected_state` called with a third argument it does not read [D] | none | maps; distances equal | – | – |

O6: C18. O7, O9: none.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Traits: `PrisonCompoundServices: ActorWorld` with `DoorWorld` and
`SwitchWorld`; `JadeStatuesServices: ActorWorld`;
`TargitzanTempleServices: ActorWorld` (main's `TempleDoorsServices`
belongs to the statue doors). The rest is `power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the cell door (C7) | `_chdoormake_entrypoint_0`, `_5`, `_8`, `_9` | `door::build::{make_yaw(90, DoorOptions 0x60 = KEEPS_FLAG and OPENING_JINGLE, Some(DOOR_OPEN)), use_sound_preset(5), set_move_time(3.0), set_event(0, 0, 0x10)}` | `DoorWorld` |
| the scratch flags (C3 to C6, C10) | – | `GameFlag::FLAG_0` (not on main: the first unit that needs it adds it, D-W5-82), `GameFlag(1)`, `GameFlag(2)` as module constants | – |
| the statues (C11, C15 to C17) | `func_800D0B68`, `func_800D035C`, `func_800D0BD4` | `collected_state(CollectibleRef)`, `collected_count(CollectibleCategory::JADE_STATUES)`, `mark_collected(CollectibleRef)` | S |
| the reward (C15) | `func_80101180` | `send_to_actor_id(world, statue_doors::STATUE_DOOR, door::messages::OPEN, 0 or 1)` | D |
| the counter (C15, C17) | `func_800D24E8` | `subsystems::ui::set_counter(world, HudItem(0xEE), count, 0) -> bool` | S |
| the track (C15) | `func_800FC63C` | `MusicWorld::start_track_at(0xE, 0x3E80)` | S |
| the draw (C13) | `func_80101870` | `model_draw::set_standard_draw(world, actor, list)` | S |
| the warp (C18) | `func_800F4BE4`, `_gccubesearch_entrypoint_15` | `api::state::state_lacks_trait_20000(player)`, `prop_search::prop_with_id_and_value_nearby` | S |
| the caller (C18) | `_sutempleboss_entrypoint_0` | core's `world::transit::goto::GotoServices::temple_boss_exit(node: NodePropRef) -> Option<(MapId, i32)>`; `None` where the C writes neither output. The unit replaces the `not_ported!` answer in `bt_game`'s `world/forward/world_transit.rs` with its function; the position through `prop_position(node)` | S |
| the switches' descriptors (C1) | – | the library's animation table and `switch::update`; no handler entry | – |

## 3. State (ids T)

ROM: `PrisonCompoundData { orders: [[u8; 5]; 3] }`, `JadeStatuesData`
(none beyond the descriptors). No content state.

## 4. Types (ids T)

```rust
/// T1. The left switch's data block 1.
pub struct CodeLock { pub code: [u8; 6], pub index: u8 }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chprisonbits_entrypoint_0`, `chprisonbits_entrypoint_1`, `chprisonbits_entrypoint_2`, `chprisonbits_entrypoint_3` | `prison_compound::{cell_door_info, left_switch_info, middle_switch_info, right_switch_info}` | kind | C1 | fixed |
| F2 | `chprisonbits_entrypoint_4` | (5c-5's `dilberta::in_prison::in_prison_info`; the mapping row moves, P3-03, P4-05) | kind | C2 | fixed |
| F3 | `func_8080003C_chprisonbits`, `func_80800280_chprisonbits` | `bind`, `switch_flag_set` (thin; the K&R passthroughs) | private | C3 | preferred |
| F4 | `func_808000C0_chprisonbits` | `left_switch_first_update` | hook | C4 | fixed |
| F5 | `func_808001E0_chprisonbits` | `middle_switch_first_update` | hook | C5 | fixed |
| F6 | `func_80800200_chprisonbits` | `right_switch_first_update` | hook | C6 | fixed |
| F7 | `func_80800224_chprisonbits` | `cell_door_first_update` | hook | C7 | fixed |
| F8 | `func_8080005C_chprisonbits` | `place_beside_middle(world, actor, flag, offset)` | private | C8 | preferred |
| F9 | `func_808002A0_chprisonbits` | `switch_on_message` | hook | C9 | fixed |
| F10 | `func_80800344_chprisonbits` | `check_press` | private | C10 | preferred |
| F11 | `chjadestatue_entrypoint_0`, `chjadestatue_entrypoint_1` | `jade_statues::{statue_info, counter_info}` | kind | C1 | fixed |
| F12 | `func_8080000C_chjadestatue` | `statue_first_update` | hook | C11 | fixed |
| F13 | `func_80800098_chjadestatue` | `statue_update` | hook | C12 | fixed |
| F14 | `func_80800104_chjadestatue` | `statue_draw` | draw hook | C13 | fixed |
| F15 | `func_80800140_chjadestatue` | `statue_on_message` | hook | C14 | fixed |
| F16 | `func_808001C0_chjadestatue` | `break_statue` | private | C15 | preferred |
| F17 | `func_8080026C_chjadestatue` | `counter_first_update` | hook | C16 | fixed |
| F18 | `func_808002A4_chjadestatue` | `counter_update` | hook | C17 | fixed |
| F19 | `sutempleboss_entrypoint_0` | `targitzan_temple::warp_target(world, node: NodePropRef) -> Option<(MapId, i32)>` (main's call: `GotoServices::temple_boss_exit`) | pub | C18 | fixed |

24 originals (prison 14, statues 9, temple 1); F2 is planned by 5c-5.
Traits (§2.1): `PrisonCompoundServices` (over 4a g2, g3 find, 4b progress and
counters, RNG, 5a-1 door, 5a-2 switch), `JadeStatuesServices` (4a g1, g2,
g3 marker options, 4d L5 sparkle, 5a-5 collectibles, the UI counter,
music), `TargitzanTempleServices` (4c player state, prop search, 5a-5,
progress).

## 6. The cut

`mayahem_temple/prison_compound.rs`, `jade_statues.rs`,
`targitzan_temple.rs`.

## 7. Idioms

- The code is checked by the left switch for all three (each press is
  forwarded to it as `messages::SWITCH_REPORTED`).
- The switches bind the progress flags 0, 1, 2 as scratch flags.

## 8. Names (ids N)

N1 kinds `CELL_DOOR` 0x11E, `LEFT_SWITCH` 0x11F, `MIDDLE_SWITCH` 0x120,
`RIGHT_SWITCH` 0x121, `STATUE` 0x2B3, `STATUE_COUNTER` 0x53C,
0x2B4 is main's `interactables::targitzan_temple::statue_doors::
STATUE_DOOR` (was `STATUE_REWARD`). N2 flags `DOOR_OPEN` 0xD5, counter `CODE_ROW` 0x32B (2
bits), `STATUES_INTANGIBLE` 0x680 (provisional), `DOORS_SWAPPED` 0x9D2.
N3 maps 0x177 `TARGITZAN_ENTRY`, 0x178 `TARGITZAN_HALL`, 0x17A
`TARGITZAN_BOSS` (provisional, from the router's use). N4 message 0x2C
`OWNER_GONE` (global, P1-03); 0x0A from the code lock's switches:
`messages::SWITCH_REPORTED` (P), this module's constant (P1-01 rule 2;
D-W5-100). C11 and
C18 call `collected_state` (`func_800D0B68`, P1-24; the meaning as
read).

## 9. For the specification and the adapter

- C10: the code sequences against the three scratch flags.
- C18: the distances' tie (equal → exit 1).

## 10. Considered and rejected

- Dilberta's getter kept here with its own hooks' alias: her hooks are
  5c-5's; a getter with its hooks (Q-5c5-8's recommendation).

## 11. Open questions

- **Q-5c5-8, answered:** agree with 5c-5's recommendation: the mapping
  moves `chprisonbits_entrypoint_4` to `dilberta` (`in_prison`, with
  its alias there). Coordinator action (mapping row).
  **Settled (2026-12-12, P3-03):** answered by this plan; the getter
  moves to `dilberta::in_prison` (P4-05); no re-export here.

- **Q-PC5d2-2** (plan check): this module's 0x0A constant had the name of
  the switch library's `switch::messages::SWITCH_PRESSED` (0x07), and the
  switch's hook uses both.
  **Answered (provisional, D-W5-100, 2026-12-22):** the 0x0A constant is
  `messages::SWITCH_REPORTED` (replaces the name of APPLY_ROUND2 D5; for
  the author); the value and P1-01 rule 2 stay.

## 12. Checks

- [x] 24 functions (plus the getter's row); no stop points; no data values; no quoted C
- [x] declarations: `prison_compound.rs`, `jade_statues.rs`, `targitzan_temple.rs`; compiled (group report)
