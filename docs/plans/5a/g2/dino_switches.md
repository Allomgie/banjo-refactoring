# Unit plan 5a-2 U3: `interactables::dino_switches` (TDL's switches and their doors) (from `ch/dino/switches.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/dino_switches.rs`.

## 1. Summary

`ch/dino/switches.c` (470 lines, 16 functions): four kinds and a timer's
expiry hook over one ROM table of twelve 20-byte rows. A kind finds its
row by the current map and its variant (row 0 when none matches) and
reads its flag, presser mask, models, the door's options, shot and flag
from it.

- **switch** (kind of `entrypoint_0`) and **timed switch** (`_1`): U1
  flag switches; on `SWITCH_PRESSED` they message their partner door.
  The timed switch starts the 35-second timer of slot 0 with expiry
  `TimerExpiry` 2 (APPLY_DECISIONS #15); the expiry closes the door again
  (or plays cutscene 0x37 of map 0x112 the first time).
- **hit switch** (`_2`): pressed by a shot (`SHOT`), sets its flag 0.3 s
  later and messages its partner.
- **door** (`_3`): 5a-1's sliding door built from the row (5-0 N-1: R-rows
  inside R-lib).

Planned 16 of 16; merged 0; split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800108` (find the row) | r the ROM rows | `current_map`, `variant` | none | rows 1..11 by (map, variant); 0 when none | – | – | the rows ↔ `DinoSwitchRow` (O14) | **[D]** every caller passes no argument: the actor is in the argument register (§9); the C's unrolled compare of rows 1, 2, 3 and four rows per turn is one loop |
| C2 | `func_80800030` (both switches' first update) | w local word 0 (row) | C1; row 4: `progress_flag(0x676)`, `collected_state(collectible 0x18 of category 0)` (P1-24: `func_800D0B68`) → `set_progress_flag(0xA10)`; U1 `bind_flag(row.flag)`, `set_pressers(row.pressers)`; row 4: flag set → `set_active(false)`; else `deactivate_when_pressed` | none | – | – | – | – | – |
| C3 | `func_80800270` (switch model) | r word 0 | `set_model_keeping_animation(row.switch_model, the marker's animation)` | none | – | – | – | the marker's `animation` (+0x16) | – |
| C4 | `func_808002B0` (switch message) | r word 0, behaviour bit 21 (`first_update_done`) | 7: partner → `send_to_marker(partner, 7, 0)` → 1; `ACTIVATED`: `target_instance(0x364, variant)`, C3, U1's reply; 0x99: the row (word 0 after the first update, else C1) → switch models 0x7B8, 0x7B9, 0x942: the reply's animation table A, else B → 1; others U1 | none | – | – | – | the two tables are core's (`D_8011A270`, `D_8011A248`): `AnimationTableRef` (Q-5c6-10) | – |
| C5 | `func_808003E8` (timed switch message) | r word 0 | 7: `collected_state(…) == 0` → `set_active(false)`, `send_to_marker(partner, 7)`, `start_timer(0, 35.0, 0x23)`, `enable_timer(0, true)` (4b group 2's F11, P4-01), `timers::set_timer_expiry(0, (DINO_SWITCHES, 0))`; `STOOD_ON_TALK`: argument has 0x40000 and the timer runs with this expiry → restart (35 s, expiry again); U1's reply; 8: `set_active(true)`; 0x99: table B; `COLLECTIBLE_COLLECTED` (0xB7) of index 0x18 category 0: the timer runs with this expiry → expiry none, `enable_timer(0, false)`; partner → send 7; `ACTIVATED`: `target_instance`, U1 (reply dropped), `progress_flag(row.flag)` → `set_active(false)`; replies 1, U1's for the rest | none | the argument of 0xB7 packs (index << 16) \| category | – | 7 with a partner (the C sends through it without a test) | – | – |
| C6 | `chdinoswitches_entrypoint_4` (the expiry) | – | map 0x112: `actor_by_instance(0x364, 0x35)`, `(0x433, 0x35)`, `send_to_actor_id(0x433, 8)`, `send_message(door, 8)`, `set_active(switch, true)`; else flag 0xA3A clear → `start_cutscene(0x112, 0x37)`; else `clear_progress_flag(0xA10)`, `(0x676)` | none | – | – | both instances exist in map 0x112 | the expiry's argument is not read | the C's result |
| C7 | `func_80800714` (hit switch first update) | w word 0 | C1; `progress_flag(row.flag)` → `play_animation(3)`, `animation::playback::set_timer(0.3)`, `set_collidable(false)`; row 3: `set_ignored_hit_sources(0x44)` | none | – | – | – | – | – |
| C8 | `func_808007A0` (hit switch update) | r state, word 0 | state 2 and `has_passed(0.3)`: `set_progress_flag(row.flag)`, `play_animation(3)`, `animation::playback::set_timer(0.3)`, `set_active(false)`, partner → send 7 | none | – | – | – | – | – |
| C9 | `func_80800848` (hit switch message) | – | `SHOT`: `play_sound_list(0)`, `play_animation(2)`, `set_collidable(false)`, `set_active(true)` → 1; `ACTIVATED`: `target_instance(0x364, variant)`, C3 → 1; others 0 | none | – | – | – | – | – |
| C10 | `func_808008F0` (door first update) | w word 0 | C1; row 4 and the collectible spawned → `set_progress_flag(row.door_flag)`; 5a-1 `make_sliding(0.0, 90.0, scale × 350, row.door_options, row.door_flag)` exists → `set_move_time(2.75)`, `use_sound_preset(14)`, row.door_shot ≠ -1 → `set_event(0, shot, 0x10)`; row 3: `set_target_class(0)`; row 4: `set_event(1, 0x23, 0x810)`, `set_event_cutscene(1, 0x37)`, `set_event_flag(1, 0xA3A)`, `set_event_flag(0, 0xA23)` | as 5a-1's C4 | – | the door flag's 0xFFFF is `None` (5a-1 door.md: "5a-2 converts") | – | – | – |
| C11 | `func_80800A48` (door model), `func_80800A88` (door message) | r word 0 | `set_model(row.door_model, the marker's animation)`; `SHOT_END`: row 4, argument 0x23 and `cutscene_runs(0x37)` → `end_cutscene` → 3; `ACTIVATED`: the model, then 5a-1 `door::on_message`; others `door::on_message` | none | – | – | – | – | **[D]** C11's model call passes no argument (§9) |
| C12 | the four getters | – | – | none | – | – | – | descriptors ↔ `ActorInfo`; the hit switch's word 15 is a text symbol (Q-5a2-4) | – |

## 3. State

- **T1 `DinoSwitch`** (local block of both switches): `row: u32` (word 0),
  words 1..3 unused, `switch: Switch` (words 4..7); `Embeds<Switch>`.
- **T2 `DinoRowOnly`** (local block of the hit switch and the door): `row:
  u32` (word 0); the door's own state is 5a-1's `Door` in data block 0.
- **Actor fields:** `partner` (+0x3C, Q-5-5), set by `target_instance`;
  behaviour bit 21 (`first_update_done`, stage F); `variant`; `scale`;
  the state number.
- **ROM (K6):** `Content.interactables.dino_switches: DinoSwitchesData {
  rows: Vec<DinoSwitchRow> }`, twelve rows read from the overlay's data
  at load (O14); no value in code.

## 4. Types

- **T3 `DinoSwitchRow`** (20 bytes): `variant: u16` (+0x00), `flag:
  GameFlag` (+0x02), `pressers: TransformationMask` (+0x04),
  `switch_model: u16` (+0x08), `door_shot: i16` (+0x0A, -1 none),
  `door_model: u16` (+0x0C), `door_options: DoorOptions` (+0x0E, a
  halfword widened), `map: MapId` (+0x10), `door_flag: Option<GameFlag>`
  (+0x12, 0xFFFF none).
- **T4 `DinoSwitchesWorld`**: U1's `SwitchWorld` + `TimerWorld + TimerState + CutsceneWorld + ManagerWorld` + K0's `ContentWorld` + 5a-1's `DoorWorld` + 5a-5's `CollectiblesWorld` method for `collected_state` (`func_800D0B68`, not on main).
- `TimerExpiry::DINO_SWITCHES` (2) is not on main: main declares expiry ids at their owners (`vitals::air::AIR_RAN_OUT` = 1), so this module declares `DINO_SWITCHES: TimerExpiry = TimerExpiry(2)` (APPLY_DECISIONS #15); `bt_game`'s `run_timer_expiry` maps it to C6. The expiry is set and read with `timers::set_timer_expiry` / `timers::timer_expiry` (free functions over `TimerState`; `TimerWorld` has no such methods).
- Messages: used `COLLECTIBLE_COLLECTED` (0xB7, 5a-5), `SHOT`, `SHOT_END`,
  `STOOD_ON_TALK`, `ACTIVATED`, U1's module constants
  `switch::messages::{SWITCH_PRESSED, SWITCH_RELEASED}` (7, 8; P1-01);
  **added** to stage F's `Message` (P1-03) 0x99 is on main as `Message::ANIMATION_TABLE` (formerly ANIMATION_TABLE_QUERY; the reply is `ReplyRef::AnimationTable(AnimationTableRef)`; Q-5a2-5). `SHOT_END` (0xB) is not in main's catalogue (plan check 5a-2 missing item, see U2).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chdinoswitches_entrypoint_0` to `_3` | `switch_entry`/`_info`, `timed_switch_…`, `hit_switch_…`, `door_…` | pub | C12 | fixed |
| F2 | `chdinoswitches_entrypoint_4` | `pub fn timer_expired<W>(world, argument: i32)` | pub (expiry hook) | C6 | fixed |
| F3 | `func_80800030` | `switch_first_update` | hook (both switches) | C2 | fixed |
| F4 | `func_80800108` | `find_row(world, actor) -> usize` | private | C1 | preferred |
| F5 | `func_80800270` | `set_switch_model(world, actor)` | private | C3 | preferred |
| F6 | `func_808002B0` | `switch_on_message` | hook | C4 | fixed |
| F7 | `func_808003E8` | `timed_switch_on_message` | hook | C5 | fixed |
| F8 | `func_80800714` | `hit_switch_first_update` | hook | C7 | fixed |
| F9 | `func_808007A0` | `hit_switch_update` | hook | C8 | fixed |
| F10 | `func_80800848` | `hit_switch_on_message` | hook | C9 | fixed |
| F11 | `func_808008F0` | `door_first_update` | hook | C10 | fixed |
| F12 | `func_80800A48` | `set_door_model(world, actor)` | private | C11 | preferred |
| F13 | `func_80800A88` | `door_on_message` | hook | C11 | fixed |

Both switch kinds use U1's `update` as their update; the door uses 5a-1's
`door::update`.

## 6. The cut

One module, one file (`interactables::dino_switches`, 16 functions, 471
lines); the row type and `DinoSwitchesData` in the same file.

## 7. Idioms

- **R-rows (O14):** `row(world, actor) -> &DinoSwitchRow` reads word 0
  and the content; F4 walks `rows[1..]`.
- **K5:** C5's 7 sends to the partner and then sets the timer: no actor
  field is read after the send. C6 looks up both instances before the
  sends and does not use the switch's index after `send_message(door)`
  other than `set_active` (stage F keeps the index valid unless deleted;
  the original does the same).
- The timer's restart in C5 repeats C5's three calls: one private
  helper `start_close_timer` (O7: same order).

## 8. Names

`DinoSwitch`, `DinoSwitchRow` (`switch_model`, `door_model`,
`door_options`, `door_shot`, `door_flag`), `find_row`, `timer_expired`,
`start_close_timer`; kinds `switch`, `timed_switch`, `hit_switch`,
`door`.

## 9. For spec and adapter

- **Assembly checks:** C1's four calls without an argument (the actor in
  `a0`) and C11's model call (`func_80800A48` called with none): confirm
  the register holds the actor.
- **Oracle trials:** in map 0x112: the timed switch pressed, the
  collectible collected before 35 s and after; the expiry with and
  without flag 0xA3A; a hit switch shot.
- **Adapter:** the twelve ROM rows ↔ `DinoSwitchRow`; block word 0 ↔ `row`.

## 10. Considered and rejected

- **The row's fields as `const` tables:** initialised data (R-1.10): ROM.
- **Storing the row index as `Option`:** row 0 is a real row (the
  fallback) and every reader indexes it.

## 11. Open questions

- Q-5a2-4 (the hit switch's descriptor word 15) and Q-5a2-5 (0x99's name):
  in `switch_sets.md`.
  **Settled (2026-12-12, P3-10):** Q-5a2-4: the descriptor owners decide
  the slot (W4 P2-168); the word is a value.
  **Answered (2026-12-12, P1-03):** Q-5a2-5: 0x99 `ANIMATION_TABLE_QUERY`
  goes into stage F's `Message` as named here.

## 12. Checks

Read in full: `ch/dino/switches.c`; U1; 5a-1's `door.md` (the builders).
L1: the bytes touched are named (word 0, the row's ten fields, partner,
behaviour bit 21, the marker's `animation`). O6: C6's result. O7: §7.
O9: none. O13: none. Compiled (`cargo check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, 5a-5 `collectibles` (`collected_state`, `COLLECTIBLE_COLLECTED`), PS-1.
- **0x0B (D-W5-10).** `Message::SHOT_END` from PS-1.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
