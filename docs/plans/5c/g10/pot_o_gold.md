# Plan: `bt_game_content::subsystems::minigame::pot_o_gold` and `bt_game_content::subsystems::minigame::pot_o_gold::entrance` (from `ch/potogoldgame.c`, `ch/potogoldbits.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-10 (2026-12-22):** aligned to main `ecbb66a` and to the
> checked 5c-6 API (PC_5c-6 §8, D-W5-83). `chompas_belly.md` §0.8 maps every
> callee to its main item and its reach (rule 19a); where a row here says
> another word, §0.8 wins. Two narrow traits: `PotOGoldServices:
> ActorWorld + ContentWorld + MinigameWorld` (the sub game is not used) and
> `entrance::EntranceServices: ActorWorld + ContentWorld + SwitchWorld +
> DoorWorld`, each plus a method per S row it reaches. C26 starts its track
> with `start_track_if_free` (C12 with `start_track`). F18 is main's up-call
> `MinigameWorld::pot_o_gold_lamp_touched(node, marker)` (called by
> `world::triggers`, a stand-in in `bt_game`): it takes that signature and
> this unit writes the forward (as D-W5-84's `resume_quiz`; Q-PC10-3).
> `ActorLink` is main's `kit::link::TrackedActor`; the camera phase is a
> private type (as D-W5-91, D-W5-95; Q-PC10-4). C2's flag 0x6B6 is
> `GameFlag::HEALTH_DISPLAY_SUPPRESSED` on main and `QUIZ_RUNNING` once 5c-6
> U6 lands (D-W5-84): take the live name. The door's self-sent 0x08 is the
> door library's `CLOSE`; the lid keeps `entrance::messages` (Q-PC10-2). Missing items and questions:
> `claude-workspace/wave5/coord/plancheck/PC_5c-10.md` §5, §6.

Group 5c-10; the group's conventions, flag views, messages and questions
are in `chompas_belly.md` §0.

## 1. Summary

The Pot o' Gold: the player, as a transformation, carries eggs into a
pot drawn as a 5 × 4 × 5 grid of cells (sector, layer, slot); each egg
that lands lights a cell; 45 seconds to light 100. The **controller**
(0x405) runs the intro, the round, the result ladder (two records: cells
and time; not `finish_round`), five room lights and the pot's tint and
vertex colours. The **entrance** module holds the **switch** (0x407),
the **lid** (0x408) that slides open over the entrance and closes when
its own timer runs out, and the **door** (0x409). 35 functions (25 + 10).
Its timers are the two `TimerExpiry` constants of APPLY_DECISIONS #15.

## 2. Contract (ids C)

The controller's data blocks: 0 `PotCells` (T2), 1 `EggLinks` (T3);
locals: five light levels (words 0, 1, 4, 5, 6), the time (word 2), the
camera phase (word 7). `kind_latch` "an egg supply is out". The lid's
locals: start (word 4) and end (word 0) points, the slide time
(word 3), the shake (word 7); `target_yaw` the slide duration,
`target_pitch` the fade duration; behaviour bit 30 "the start sound
played" (a private view over main's `BehaviourFlags::talk_latched`, Q-5c10-8, P1-17). No row has a stop point, a wrap or a draw unless it
says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chpotogoldgame_entrypoint_0` (`time_up`) | – | the expiry of `POT_O_GOLD_GAME` (argument: the controller's marker): replay → C5(14), else C5(8) on the marker's actor | – | replay or not | `TimerExpiry(4)` | – |
| C2 | `func_80800000_chpotogoldgame` (first update) | blocks, locals, latch | C14 (links clear); latch := 0; flag 0x6B6 → state 0xF; else (`is_spawned((0x49, 1))` or `(0x17, 4)` or flag 0x1DB or replay) → five lights 2.0, state replay ? 0xD : 4; else lights 0; then C19 (lights step); C13(1) (all cells); C18 (tint); camera phase 0; `disable_homing_eggs` (`_sueggmisc_entrypoint_3`, Q-5c10-9) | – | each arm | – | – |
| C3 | `func_80800124_chpotogoldgame` (update) | state, blocks | **1**: C19; the four flags 0x9F6..0x9F9 set → state 2. **2**: C19 done → C12(cursor, unlit); layer, slot, sector advance (4, 5, 5); past the last sector → state 4. **4**: latch and no 0x1CD actor → latch 0; `has_transformation_in(main, 0x10220)` → 12 else 5. **5**: cursor sector < 5 → C14; four layers unlit at (sector, layer, slot); advance slot, sector. **7**: C15 (eggs land); count := C20; `show_counter(0xEB, count, 0)`; count 100 → time := `(45 − timer_display(0)) as i32`, state replay ? 14 : 8, `enable_timer(0, false)`. **12**: not `player_within_circle(position, 500)` and no transformation → `defer_message(0)`, state 4. Always C18 | **stop point**: the time's conversion (O9) | states; count 99, 100 | – | the cursor's `u8` wraps are unreachable |
| C5 | `func_80800434_chpotogoldgame` (set state; 220 lines) | state, blocks, flags, records | **2**: set 0x1DB; `defer_message(0)`; cursor 0; C21(0, 0x10). **5**: intro: record 0x84 = 100 → 0x1425; `(0x49, 1)` collected → 0x13D1; `(0x17, 4)` → 0x13D0; else flag 0x1E2 ? 0x13CF : 0x13CD; `place(main, position)`; C22(intro, 0x4E); cursor 0; latch 0. **6**: C22(0xCEC, 0xE); `start_timer(0, 45, 45)`; `set_timer_expiry(0, Some((POT_O_GOLD_GAME, marker)))`; `unlock_frontend_entry(0x71)`. **7**: pos := the ROM point; all cells unlit; C14; C23; `send_interrupt_with_value(main, 0x5F, −1.0)`; `send_interrupt_at(main, 0x5E, pos)`; `enable_timer(0, true)`; `set_theme_phase(0xC)`; set 0x1E2. **8**: the result ladder: C10 (records); dialogs 0x141E..0x1425 and 0x13D2..0x13D9 by the count's thresholds 75, 90, 100, the jiggy and the record results; track 0x16 or 0x17 by `start_track_if_free`; C22(end, 0xE); `send_interrupt_with_value(main, 0x5F, 0.0)`; `set_theme_phase(0)`. **9, 11**: C17. **10**: C16. **12**: no transformation → C22(0x141D, 0xE). **4**: C23; `defer_message(1)`. **13**: `place`; C22(record 0x84 = 100 ? 0x1439 : 0x1438). **14**: the replay ladder 0x143A..0x1441; `set_theme_phase(0)`. Then `start_animation(state)` | the K&R function returns nothing (no caller reads it) | each state and ladder arm | – | – |
| C6 | `func_80800A94_chpotogoldgame` (message hook) | latch, state | `AFTER_LOOP`: latch clear → `spawn_at_point(0x1CD, pos)`, its `placement_value` := 50, latch := 1, argument 0 → `appear_effect(spawned, 0x20, 0, 1.0)` (`_chappearfx_entrypoint_1`); 1; else 0. `DIALOG_CHOICE`: the dialogs' numbers. `DIALOG_ENDED`: the transitions (0x1442: answer → state 6, or C23, `clear_dialog_choice` (`func_800C0850`), `leave_replay_entry`; 0x141D → C23, `send_interrupt(main, 0x93)`). `SHOT_END`: 5 in state 11 → C16, reply 4; 0 → state 4; else state 5; reply 4. `ACTIVATED` in state 4 → `defer_message(1)`, latch 0; 1 | **stop point** (spawn); `placement_value`'s 9 bits | each message | – | – |
| C10 | `func_808010A0_chpotogoldgame` (records) | time, count | record 0x84 = 100 → `submit_record(RecordOrder::LOWER_IS_BETTER, RecordId(0x89), time)`; else count 100 → the same; `submit_record(RecordOrder::HIGHER_IS_BETTER, RecordId(0x84), count)` | the results are not read | – | – | – |
| C12 | `func_808013BC_chpotogoldgame` (light a cell) | cells | lit and was unlit → an egg → `create_from_script(egg's position, …)`; `start_track(14)`; store; C25(layer, sector, slot, lit) | the C passes sector and layer swapped to C25 (§7) | lit, unlit; with and without an egg | – | – |
| C13 | `func_80801494_chpotogoldgame` (set all cells) | cells | each cell := value; C25 for each | – | – | – | – |
| C14 | `func_808011DC_chpotogoldgame` (links clear) | links | the ten links cleared, in-use 0 | – | – | – | – |
| C15 | `func_80801244_chpotogoldgame` (eggs land) | links, cells | each used link (until in-use 0, offset < 0xF0): `TrackedActor::actor(link)` and C24(position) → C12(the cell found, lit, link); then `actors_of_id(0x15F, 10)` → positions, `TrackedActor::track`, in-use 1; the rest in-use 0 | C24's out-values passed in the swapped order (§7) | – | the links | – |
| C16 | `func_8080111C_chpotogoldgame` | – | prop 0x1F6 near → `spawn_collectible((0x49, 1), pos, 1, 0)`; C21(3, 0x10) | – | – | – | – |
| C17 | `func_8080117C_chpotogoldgame` | – | prop 0x201 near → `spawn_collectible((0x17, 4), pos, 1, 0)` (a Cheato page); C21(5, 0x10) | – | – | – | – |
| C18 | `func_80801558_chpotogoldgame` (tint) | lights, cells | blend := count / 100 with the five lights; colour := lerp of two ROM colours; `tint(…)`; `set_map_ambient_color(…)` (`func_800C8C90`, Q-5c10-9) | – | – | – | – |
| C19 | `func_80801A7C_chpotogoldgame`, `chpotogoldgame_entrypoint_3` (lights step) | lights | each of the five levels `count_up_to_limit(level, target, 2.0)` (`func_800D91EC`); five `for_each_vertex(mesh, light id, callback 3)` (`_glid_entrypoint_0`); the callback: a vertex's brightness by its light id | – | done or not | the callback reference | – |
| C20 | `func_8080206C_chpotogoldgame` (count) | cells | the lit cells | – | – | – | – |
| C21 | `func_80802124_chpotogoldgame` (node shot) | camera phase | heggy's shape (Q-5c10-10): phase 0 → `main_enter_pod(marker, 0x29, 0x10)`; phases 0, 1 → phase := 2; then `main_start_node_camera(marker, node, flags)` | – | – | – | – |
| C22 | `func_8080219C_chpotogoldgame` (frame and say) | camera phase | phase 1 → nothing; phase 0 → `main_enter_pod(marker, 0x29, 0x10)`, then as any other phase: `main_set_pod_camera_kind(DIALOG)`, phase 1, `aim_at(marker)`, `place_at_player`, `main_set_dialog_shot(5, 1)`; then point := the main player's position + 300 along its yaw (`set_xz_direction`, `vec3::add_assign`); `start_dialog(dialog, options, point, 0x22)` | – | phases | – | – |
| C23 | `func_8080227C_chpotogoldgame` (end shot) | camera phase | F-S1's statements: phase ≠ 0 → `main_leave_pod(false)`, phase 0 | – | – | – | – |
| C24 | `func_808016E8_chpotogoldgame` (the cell under a point) | – | the polar map: sector by angle, layer by height, slot by radius; `Option<(layer, sector, slot)>` | out-values returned (O6) | inside, outside | – | – |
| C25 | `func_80801870_chpotogoldgame`, `chpotogoldgame_entrypoint_1`, `func_80801998_chpotogoldgame` (draw a cell) | – | `for_each_vertex(mesh, (layer × 5 − slot) + 5, callback 1, (lit << 4) \| sector)`; the callback colours a vertex whose sector (by its angle / 72, C26) matches | the packed argument | – | – | – |
| C26 | `chpotogoldgame_entrypoint_2` (a supply landed) | flags | actor ids 0x15A..0x15D → flags 0x9F6..0x9F9; not set → `start_track_if_free(0xE)`, set | – | ids | – | – |
| C27 | `chpotogoldgame_entrypoint_4` | – | the descriptor | – | – | registry row | – |
| C28 | `func_80800000_chpotogoldbits` (switch first) | – | `switch::bind_flag(0xA2D)`; `switch::set_pressers(TransformationMask(0x601))` (5a-2 T6) | – | – | – | – |
| C29 | `func_80800030_chpotogoldbits` (switch state) | – | state 7 → `send_to_all(LID, OPEN)`, 1; else `switch::on_message(…)` (`_chswitch_entrypoint_10`) | – | – | – | – |
| C30 | `func_8080007C_chpotogoldbits` (lid first) | lid locals | map 0x136 → end y −= 500, slide 0, duration 3.0, return; else entrance 1 and its y ≤ the player's → end y −= 2000, slide 0, duration 3, state 9, `enable_timer(0, false)`, return; else `mark_for_deletion` | – | each arm | – | – |
| C31 | `func_80800188_chpotogoldbits` (lid update; 11 states) | lid | the start sound once (behaviour bit 30); the shake timer; the slide `count_up_to_limit(slide, duration, …)`; loop and quick sounds; state 11 fades the alpha over `target_pitch` then deletes; then `timer` := `remap(slide, 0, duration, 0, 1)`; position := lerp(start, end, timer); shake → y += `sin_degrees(remap(shake, 0.3, 0, 0, 1) × 180) × 20` | – | states | – | – |
| C32 | `func_80800618_chpotogoldbits` (lid message hook) | lid | `OPEN` (state ≠ 4) → clear bit 30, `main_enter_pod_with_node_camera(marker, 0, 3, 0x810)`, `set_active(true)`, shake 0.3, state 2; `CLOSE` (state 4) → the same to state 5; `STOOD_ON_TALK` (state 7) → `set_active(true)`, clear bit 30, shake 0.3, state 8; `SHOT_END` 3 → `start_timer(0, placement_value as f32, placement_value)`, `set_timer_expiry(0, Some((POT_O_GOLD_BITS, 0)))`, `enable_timer(0, true)`, reply 3; default 0 | – | states | – | – |
| C33 | `chpotogoldbits_entrypoint_1` (`close_lid`) | – | the expiry of `POT_O_GOLD_BITS`: `send_to_all(LID, CLOSE)` | – | – | `TimerExpiry(5)` | – |
| C34 | `func_80800810_chpotogoldbits` (door first) | door | entrance 0xD → state 4; `door::make_sliding(0, 90, scale × 212, 2, −1)`; `door::set_move_time(1.0)`; `door::set_close_delay(0.5)`; `door::use_sound_preset(2)`; state 4 → `send_message(actor, door::messages::CLOSE, 0)` (`func_8010108C`) | – | – | – | – |
| C35 | `chpotogoldbits_entrypoint_0`, `chpotogoldbits_entrypoint_2`, `chpotogoldbits_entrypoint_3` | – | descriptors (switch, lid, door) | – | – | registry rows | – |

(C4, C7, C8, C9, C11 are not used.) Exceptions to O6/O7: none. O9: C3
(the time), C6 (spawn).

## 3. State (ids T)

- **T1 `PotOGoldData`** (`Content::minigames.pot_o_gold`, ROM): the
  round's start point, the two tint colours, the cell map's bands, the
  sounds and particle records, the descriptors' tables.

## 4. Types (ids T)

```rust
/// T2. Data block 0: the cells and the fill cursor.
pub struct PotCells { pub lit: [[[bool; 5]; 4]; 5], pub cursor: CellIndex }  // [sector][layer][slot]; cursor at +0x64
pub struct CellIndex { pub sector: u8, pub layer: u8, pub slot: u8 }
/// T3. Data block 1: ten egg links (position, link, in use).
pub struct EggLink { pub position: Vec3, pub link: TrackedActor, pub in_use: bool }
pub struct EggLinks(pub [EggLink; 10]);
/// T4. The controller's locals; T5 the lid's locals.
pub struct PotLocal { pub lights: [f32; 5], pub time: i32, pub camera_phase: PotShot } // PotShot: private, the heggy shape (OUT 0, FRAMED 1, NODE_SHOT 2)
pub struct LidLocal { pub end: Vec3, pub slide: f32, pub start: Vec3, pub shake: f32 }
/// T6. The timer expiries (APPLY_DECISIONS #15).
pub const POT_O_GOLD_GAME: TimerExpiry = TimerExpiry(4);
pub const POT_O_GOLD_BITS: TimerExpiry = TimerExpiry(5);
```

`lit` is stored 0/1 only (O1). The lights' storage is five local words
in the order 0, 1, 4, 5, 6 (R-local: the port's array keeps the words'
offsets in the adapter).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpotogoldgame_entrypoint_0` | `time_up(world, marker: MarkerId)` | ported | C1 | fixed |
| F2 | `func_80800000_chpotogoldgame` | `first_update` | ported | C2 | fixed |
| F3 | `func_80800124_chpotogoldgame` | `update` | ported | C3 | fixed |
| F4 | `func_80800434_chpotogoldgame` | `set_state(world, actor, state)`; helpers `result_ladder`, `replay_ladder` | ported, helpers | C5 | fixed / preferred |
| F5 | `func_80800A94_chpotogoldgame` | `on_message`; helpers `dialog_ended`, `dialog_number` | ported, helpers | C6 | fixed / preferred |
| F6 | `func_808010A0_chpotogoldgame` | `submit_records` | ported | C10 | fixed |
| F7 | `func_8080111C_chpotogoldgame` | `hand_out_jiggy` | ported | C16 | fixed |
| F8 | `func_8080117C_chpotogoldgame` | `hand_out_page` | ported | C17 | fixed |
| F9 | `func_808011DC_chpotogoldgame` | `clear_links` | ported | C14 | fixed |
| F10 | `func_80801244_chpotogoldgame` | `land_eggs` | ported | C15 | fixed |
| F11 | `func_808013BC_chpotogoldgame` | `light_cell(world, actor, sector, layer, slot, lit: bool, egg: Option<usize>)` | ported | C12 | fixed |
| F12 | `func_80801494_chpotogoldgame` | `set_all_cells(world, actor, lit: bool)` | ported | C13 | fixed |
| F13 | `func_80801558_chpotogoldgame` | `tint` | ported | C18 | fixed |
| F14 | `func_808016E8_chpotogoldgame` | `cell_at(world, point) -> Option<CellIndex>` | ported | C24 | fixed |
| F15 | `func_80801870_chpotogoldgame` | `draw_cell(world, layer, sector, slot, lit)` | ported | C25 | fixed |
| F16 | `chpotogoldgame_entrypoint_1` | `cell_vertex(…)` (vertex callback) | ported | C25 | fixed |
| F17 | `func_80801998_chpotogoldgame` | `vertex_sector(vertex) -> u8` | ported | C25 | fixed |
| F18 | `chpotogoldgame_entrypoint_2` | `supply_landed(world, node: NodePropRef, marker: MarkerId)` (main's up-call `pot_o_gold_lamp_touched` forwards here) | ported | C26 | fixed |
| F19 | `func_80801A7C_chpotogoldgame` | `step_lights(world, actor) -> bool` | ported | C19 | fixed |
| F20 | `chpotogoldgame_entrypoint_3` | `light_vertex(…)` (vertex callback) | ported | C19 | fixed |
| F21 | `func_8080206C_chpotogoldgame` | `lit_count(world, actor) -> i32` | ported | C20 | fixed |
| F22 | `func_80802124_chpotogoldgame` | `node_shot(world, actor, node, flags)` | ported (copy, Q-5c10-10) | C21 | preferred |
| F23 | `func_8080219C_chpotogoldgame` | `frame_and_say(world, actor, dialog, options)` | ported (copy) | C22 | preferred |
| F24 | `func_8080227C_chpotogoldgame` | `end_shot(world, actor)` | ported (copy of F-S1) | C23 | preferred |
| F25 | `chpotogoldgame_entrypoint_4` | `controller_info` | ported | C27 | fixed |
| F26 | `chpotogoldbits_entrypoint_0` | `entrance::switch_info` | ported | C35 | fixed |
| F27 | `func_80800000_chpotogoldbits` | `entrance::switch_first_update` | ported | C28 | fixed |
| F28 | `func_80800030_chpotogoldbits` | `entrance::switch_set_state(world, actor, state) -> i32` | ported | C29 | fixed |
| F29 | `chpotogoldbits_entrypoint_1` | `entrance::close_lid(world)` | ported | C33 | fixed |
| F30 | `func_8080007C_chpotogoldbits` | `entrance::lid_first_update` | ported | C30 | fixed |
| F31 | `func_80800188_chpotogoldbits` | `entrance::lid_update` | ported | C31 | fixed |
| F32 | `func_80800618_chpotogoldbits` | `entrance::lid_on_message` | ported | C32 | fixed |
| F33 | `chpotogoldbits_entrypoint_2` | `entrance::lid_info` | ported | C35 | fixed |
| F34 | `func_80800810_chpotogoldbits` | `entrance::door_first_update` | ported | C34 | fixed |
| F35 | `chpotogoldbits_entrypoint_3` | `entrance::door_info` | ported | C35 | fixed |

## 6. The cut

`pot_o_gold.rs` (F1 to F25, about 900 lines of Rust expected) and
`pot_o_gold/entrance.rs` (F26 to F35). F4 (220 lines) moves the two
ladders into helpers (preferred); F5 moves the dialog arms into
`dialog_ended` and `dialog_number`.

## 7. Idioms

- C12, C15: the C passes the cell's indices in a swapped order between
  `land_eggs`, `light_cell` and `draw_cell` (sector and layer). The port
  passes a `CellIndex` and keeps the C's effective order at each call
  (the cell the C writes is the cell the port writes); a comment at
  each call names the swap.
- C3: the cursor's three counters as one `CellIndex::advance`.
- C31: the eleven states as one `match`; the trailing position update
  after it.

## 8. Names (ids N)

N1 `CONTROLLER` 0x405, `SWITCH` 0x407, `LID` 0x408, `DOOR` 0x409,
`EGG_SUPPLY` 0x1CD, `EGG` 0x15F, `SUPPLY_FIRST` 0x15A, `JIGGY_PROP`
0x1F6, `PAGE_PROP` 0x201. N2 `JIGGY` `(0x49, 1)`, `PAGE` `(0x17, 4)`,
records `CELLS` 0x84, `TIME` 0x89; `ALL_CELLS` 100, `ROUND_SECONDS` 45.
N3 flags 0x1DB, 0x1E2, 0x6B6, 0x9F6..0x9F9, 0xA2D. N4 texts as the
ladders name them; replay entry 0x71; the transformation mask 0x10220;
the counter 0xEB; the lights 0x15..0x19; the camera owner 0x29.

## 9. For the specification and the adapter

- C3: count 99 and 100; the time's conversion out of range (O9).
- C5: every ladder arm (thresholds 74/75, 89/90, 99/100; jiggy and page
  collected or not; replay).
- C12, C15: an egg in each sector, layer and slot (the swap's effect).
- C24: points on the bands' borders.
- C31: each state; the shake's sine near 0 and 0.3.

## 10. Considered and rejected

- The bits TU as its own unit: its lid answers the game's timer
  expiry; one plan keeps the two `TimerExpiry` constants together.
- `finish_round` for C5's state 8: two records and three thresholds.

## 11. Open questions

- **Q-5c10-8 (against 4a §4.2).** The lid keeps "the start sound played"
  in behaviour bit 30, which has no view. Recommended: a neutral
  `behaviour_bit_30` beside Q-5c9-3's `behaviour_bit_20`.
  **Answered (2026-12-12, P1-17):** bit 30 is 4a's accessor
  `kind_behaviour_bit` (5c-5 D3's; one accessor for every plan that asks
  for bit 30; wave-4 change: work item W-3); the lid wraps it in a
  private view.
- **Q-5c10-9 (callees in no plan).** `_sueggmisc_entrypoint_3`,
  `_chappearfx_entrypoint_1`, `func_800C8C90`, `func_800C0850` have no
  owner's name. Planned as stand-ins `egg_supply_reset`, `appear_effect`,
  `set_light_tint`, `exit_prep` (the scratch crate's `GroupStandins`).
  Recommended: the coordinator routes them to their owners (5c-? for
  `sueggmisc`, 5d for `chappearfx`, 4a g1 for the light).
  **Answered (2026-12-12, P4-04):** the coordinator names the owner of
  each; the owner's name wins at port time, the porter renames (wave-4
  change: work item W-20).
- **Q-PC10-2 (plan check 5c-10; also trash_can).** Whose 0x07 / 0x08 the
  door 0x409 (C34) receives: P1-01 gives both ids to this group's lid, but
  the door runs the 5a-1 door library.
  **Answered (provisional, D-W5-98, 2026-12-22):** the doors 0x533 and 0x409 take
  `interactables::door::messages::{OPEN, CLOSE}`; the Pot o' Gold's lid keeps
  `entrance::messages` (narrows P1-01: for the author).
- **Q-PC10-3 (plan check 5c-10).** The name and signature of F18, which main
  calls as `MinigameWorld::pot_o_gold_lamp_touched(node, marker)`.
  **Answered (provisional, D-W5-98, 2026-12-22):** the up-call keeps main's name, the
  content function is `supply_landed(world, node, marker)` (as D-W5-84).
- **Q-PC10-4 (plan check 5c-10; also trash_can).** The type of the camera
  phase (T4): 5c-5's `ShotPhase` or a private one.
  **Answered (provisional, D-W5-98, 2026-12-22):** one private shot-phase type per
  kind (as D-W5-91, D-W5-95).

## 12. Checks

- [x] 35 functions, 35 F ids; `TimerExpiry` 4 and 5 declared
- [x] stop points C3, C6; no draw
- [x] declarations in `src/pot_o_gold.rs`, `src/pot_o_gold/entrance.rs`
