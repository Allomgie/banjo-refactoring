# Plan: `actors::npc::{conga, loggo, squits}` (from `ch/conga.c`, `ch/loggo.c`, `ch/squits.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0. Loggo's breakable
(`chloggo_entrypoint_1`, `func_808004F8_chloggo`, `func_80800528_chloggo`)
is 5a-3's; it shares no variable or table with Loggo.

## 1. Summary

Three small NPCs, each a module of its own. **Conga**: talks by approach
(two dialogs written by the code), takes four of item 0x4D through the
kit's item exchange, answers by the two egg abilities he checks (0x1B,
0x2D), and with both opens Mr. Patch's arena door (actor id 0x46E,
`door::messages::OPEN`) and sends Mr. Patch (actor id 0x13C, 5b-8) message 0x0A
(`conga::messages::WALK_IN`, P1-01), then walks his path. **Loggo**: talks by approach with two text tables
(before and after his jiggy), reacts to one attack by touch and to shots
by throwing the player off and talking, and hands out the jiggy
(`CollectibleRef(0x10, 4)`) at a prop's position. **Squits**: exists on
one spawn in five (`chance(0.2)`, with a map part switched to match),
chatters in random sound sequences and says each of ten lines once
before any repeats when the player comes near. 25 functions: Conga 10,
Loggo 6, Squits 9; nothing merged, split or dropped.

## 2. Contract (ids C)

**Conga.** Local block T2 (`CongaLocal`): word 4 (+0x28), the dialog
after the hand-over. Data block 0: the kit's `ItemExchange`; data block
1: the expression. Views: the state. State T1: the approach record
`D_808006F8` (`D_808006FC`, `D_808006FE` are labels of its
`first_dialog` and `repeat_dialog`, 4a g3's offsets).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chconga_entrypoint_0` | – | – | descriptor: animation table (ROM), update C3, alternative update C3 (the same function), draw `set_standard_draw`, on-remove C4, first update C2, spawn hook, message C5; no handlers | – | registry row | – |
| C2 | `func_8080000C_chconga` (first update) | state, block 0 | retry := flag `RETRY_BOSS_MR_PATCH` (0x17F); bk := `has_transformation_in(main, BK)`; replay := `in_replay_mode()` (all three first, in this order). `ending_cutscene_runs()` → `play_animation(5)`, to the end. Else flag 0x9C → `mark_for_deletion`, return. Else replay and not retry → `play_animation(4)`, `set_path_speed(400)` (4b g2), to the end. Else retry and bk → `mark_for_deletion`, return. End: `ItemExchange::init(0x4E2, −1, 3)`, `set_count(4)` (block 0) | the C's `goto` to the shared end | the four branches | – | – |
| C3 | `func_80800118_chconga` (update) | state, block 0, local word 4 | `update_expression(None)` (block 1). State 1: `add_items(ITEM, 0)` (the show form, P2-01), C9, C10. 2: `add_items(ITEM, 0)`, C10. 3: `add_items(ITEM, 0)`; p := `model_centre(actor)`; `ItemExchange::update(actor, Some(p))` true → set flag `HANDED_OVER` (0x4A), `play_animation(2)`, `start_dialog(marker, local word 4, 0xE, position, 0x52)`; `ability_learned(0x1B)` and `ability_learned(0x2D)` → `send_to_actor_id(MR_PATCH_ARENA_DOOR, door::messages::OPEN, 0)`. 4: `follow_path_to_end` (4b g2). 5: C10. Others nothing. Then always `keep_out_of_sphere(position, 150, 175, 0xA)` (5c-6's `_sudeflect_entrypoint_0`) | the word read as the dialog id | states 1..5, others | – | `start_dialog`'s result |
| C4 | `func_80800280_chconga` (on remove) | – | `release_expression(actor, 1)` | – | – | – | – |
| C5 | `func_808002A0_chconga` (message hook) | – | `DIALOG_ENDED` → C6(dialog high, answer low). `DIALOG_CHOICE` (0x30) → returns C7(dialog high, answer low). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `ACTIVATED` → `acquire_expression(1, 0x52)`, `set_look_limits(45, 15)` (block 1). Handled 1, others 0 | – | – | – | – |
| C6 | `func_80800374_chconga` (dialog ended) | state, local word 4, block 0 | 0x10B1 → word 4 := C8(0x10F2); `ItemExchange::begin`; `play_animation(3)`. 0x10B3 → word 4 := C8(0x10F3); `begin`; `play_animation(3)`. 0x10F2, 0x10F3, 0x1101 → `play_animation(4)`, `set_path_speed(400)`, `send_to_actor_id(MR_PATCH, messages::WALK_IN, 0)` (0x0A; Conga's module constant, which 5b-8's Mr. Patch imports: P1-01, P1-03). Others → `play_animation(1)` | K&R; the answer is not read | the dialogs | – | – |
| C7 | `func_80800478_chconga` (`DIALOG_CHOICE`) | – | dialog 0x10B0 or 0x10B1 → `item_count(ITEM)`; else 0 | K&R; the first and third parameters are not read | – | – | – |
| C8 | `func_808004BC_chconga` (the dialog by the abilities) | – | `ability_learned(0x1B)` and (only if true) `ability_learned(0x2D)` → `both`; else `ability_learned(0x1B)` → 0x1112; else `ability_learned(0x2D)` → 0x10FF; else 0x1113 (the C's calls in this order, each test called anew) | K&R; the first parameter is not read | four outcomes | – | – |
| C9 | `func_80800538_chconga` (approach) | **state** T1 | flag 0x4A and `has_transformation_in(main, BK)` → record.`repeat_dialog` := C8(0x1101). Else record.`first_dialog` := `item_count(ITEM) >= 4` ? 0x10B1 : 0x10B0; record.`repeat_dialog` := `item_count(ITEM) >= 4` ? 0x10B3 : 0x10B2 (`item_count` called twice). Then `approach(actor, position, record)` = `Some(0x1101)` → `send_to_actor_id(MR_PATCH_ARENA_DOOR, door::messages::OPEN, 0)` | the dialog id stored as `u16` (4a's field; the values fit); the approach's result compared as an integer (none: 0) | the flag and the form; the count | the record is state | – |
| C10 | `func_80800618_chconga` (idle sounds) | – | `play_one_shot_at_any(actor, position, idle sound, idle times)` | the actor as a word; declared `int` without a return [D] | – | stub | the results |

**Loggo.** Local block T3 (`LoggoLocal`): words 0..2, where the jiggy
appears. Views: the state; components bit 30 (+0x94, byte bit 6; 4a's
accessor `ComponentFlags::skips_frustum_test()` / `set_skips_frustum_test(bool)` (main's framework name, D-W5-8; P1-17's `components_bit_30()`, plan check 5c-5) behind Loggo's private
view, P1-17, Q-5c5-2); `set_collidable` (4a g3: `func_8010A570` is `false`,
`func_8010A590` is `true`, `func_8010A5B0` takes the value).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C11 | `chloggo_entrypoint_0` | – | – | descriptor: animation table (ROM), update C13, alternative update `follow_path`, draw `set_standard_draw`, handlers `func_80108ED0`, first update C12, spawn hook, message C14 | – | registry row | – |
| C12 | `func_80800018_chloggo` (first update) | local, state | local jiggy point := `short_to_float(first_prop_with_id_near_actor(0x201, actor))`. `ending_cutscene_runs()` → `play_animation(4)`. Else `is_spawned(LOGGO_JIGGY)` → `set_collidable(actor, false)`. Else `set_collidable(actor, flag 0x169)` | no prop 0x201: the C reads through null [port: panic]; `is_spawned` is 5a-5's name (P1-24) | prop found; three branches | – | `set_collidable`'s result |
| C13 | `func_808000AC_chloggo` (update) | state, components bit 30 | state := the territory's halfword `>> 10` (the state field, read unsigned). 1: C16; `is_spawned(LOGGO_JIGGY)` → `approach_by_form(actor, position, rules, after-jiggy texts (2))`; else `approach_by_form(…, before-jiggy texts (6))`. 2, 4: C16. 3: `attack_on(main, Some(marker)) ≠ 0xB` → C15. Others nothing. Then always components bit 30 := false | `case 2` falls into `case 4` (no effect) | states 1..4, others | – | the approach's result |
| C14 | `func_808001B8_chloggo` (message hook) | state, components bit 30 | `DIALOG_ENDED` (dialog: high half as `i16`): 0x1343, 0x1380 → `spawn_collectible(LOGGO_JIGGY, Some(local jiggy point), 1, None)`, `play_one_shot(actor, position, jiggy sound)`, `main_release_pod(false)`, `main_enter_pod_with_node_camera(marker, None, 6, 0x2030)`. 0x1367 → `main_release_pod(false)`, `play_animation(1)`. Others: `role_of_dialog(actor, dialog, before-jiggy texts (6)) == FIRST` → `set_collidable(actor, true)`; `play_animation(1)`. Returns 1. `TOUCHED` (0x3E; the argument is the toucher's marker): its `flags` bit 0 (has-actor, 4a C4) set → returns 0. Else `attack_on(the toucher's `actor_slot` >> 5 as the player, marker) == 0xB` and state ≠ 3 → `play_animation(3)`; 1. `SHOT` (0x40) → C15; 1. `SHOT_END` (0x0B): argument 6 → `start_dialog(marker, 0x1367, 6, position, 0xAD)`; returns 3. `STOOD_ON_TALK` (0x91) → components bit 30 := true; 1. Others 0 | the argument read as a word, a half and a pointer (a union); a player's marker keeps the player's slot in `actor_slot` bits 15..5 (4a's fragment notes) | messages; the toucher with or without an actor | – | – |
| C15 | `func_80800398_chloggo` (throw off and talk) | state | p := main; point := position + `add_assign_xz_direction(yaw − 40, 200)`; `throw_from(p, point, …)` (4c, the entry `func_800F77E8` with its own speeds); `has_transformation_in(p, BK | BANJO)` → 0x1343 else 0x1380; `start_dialog(marker, it, 6, position, 0xAD)`; `play_animation(2)`; `set_collidable(actor, false)`; `main_enter_pod_with_node_camera(marker, None, 3, 0x30)` | K&R; the distance passed as the bits of 200.0 in an integer register (the callee reads the same register: no effect) | the form | – | the throw's result |
| C16 | `func_80800460_chloggo` (idle sounds) | – | four `play_one_shot_at(actor, position, sound k, time k)` with the times 0.09, 0.16, 0.22, 0.6 (code literals) | the times passed as float bits in integer registers (the callee reads them so: no effect); the actor copied through `| 0` (no effect); declared `int` without a return [D] | – | stubs | the results |

**Squits.** Local block T4 (`SquitsLocal`): word 4 the sequence, word 5
the clock, word 6 the said lines. Views: the state; `kind_value` (ids
bits 8..0: 1 pausing, 0 chattering); `timer` (+0x58).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C17 | `chsquits_entrypoint_0` | – | – | descriptor: update C19, alternative update `follow_path`, draw `set_standard_draw`, first update C18, spawn hook, message C20 | – | registry row | – |
| C18 | `func_8080000C_chsquits` (first update) | `kind_value`, local clock | `kind_value` := 1; clock := `next_float_in(5, 8)` | the actor as a struct with the clock at +0x2C and the nine bits at +0x6E | – | stub | – |
| C19 | `func_80800054_chsquits` (update) | state, `timer` | State 1: `step_timer_or_expire(&timer)` and `player_within(position, 400)` (only if the first held) → line := C21; `start_dialog(marker, line, 0, position, 0x8F)` started → `start_animation(2)`; then (started or not) `timer` := `next_float_in(5, 8)`. Then always C22 | C21 runs (and marks its line) before the dialog's start is known | state 1 or not; near or not; started or not | stub | – |
| C20 | `func_80800108_chsquits` (message hook) | state | `DIALOG_ENDED` → `start_animation(1)`. `ACTIVATED` → `chance(0.2)` false → `PartSelectors::set(1, 0)` (4b g1), `mark_for_deletion`; true → `PartSelectors::set(1, 1)`. Handled 1, others 0 | the argument is not read | chance | stub | – |
| C21 | `func_808001A4_chsquits` (next line) | local said | n := the clear bits among 0..9 of said; n = 0 → said := 0, n := 10. k := `next_int_in(0, n)`; the k-th clear bit i (in order): said |= 1 << i, returns lines[i]. Not found → lines[0] | K&R; **the C declares the line table with two entries and reads ten**: the ten halfwords follow in ROM (the next symbol; the TU's notes say the linker places them so); the port's table has ten | k < n | stub | – |
| C22 | `func_80800358_chsquits` (chatter) | `kind_value`, local | `kind_value` 1: `step_timer_or_expire(&clock)` → `kind_value` := 0, C25. 0: C23. Others nothing | – | 0, 1, others | – | – |
| C23 | `func_808003C4_chsquits` (run the sequence) | local, `kind_value` | seq := sequences[local sequence]; prev := clock; done := `count_up_to_limit(&clock, seq.duration)`; for each cue in order: C24(clock, prev, cue.time) → `set_default_sound(cue.sound)`, `set_default_volume(cue.volume)`, `set_default_pitch(next_float_in(−0.05, 0.05) + cue.pitch)`, `play_one_shot(actor, position, chatter sound)`. done → `kind_value` := 1, clock := `next_float_in(5, 8)` | the cue's first word as two halves | sequence 0..3 (C25 writes it before the first run) | stubs | – |
| C24 | `func_80800528_chsquits` | – | returns `prev <= time && time < now` | – | – | – | – |
| C25 | `func_80800564_chsquits` (pick a sequence) | local | sequence := `next_int_in(0, 4)`; clock := 0 | K&R | – | stub | – |

Exceptions to O6/O7: none. O9: no stop points (no float-to-integer
conversion in the three TUs).

## 3. State (ids T)

T1 `CongaContent { approach: ApproachDialog }` in `Content::npc` (two
dialogs written by C9; initial values from ROM). Tables (read-only):
`CongaData` (the framing, the idle sound and its times), `LoggoData`
(the rules, the two text tables, the jiggy sound, the four idle sounds),
`SquitsData` (four sequences of cues, ten lines, the chatter sound). The
three animation tables are the descriptors' (ROM).

## 4. Types (ids T)

```rust
/// T2. Conga's local block: word 4, the dialog after the hand-over.
pub struct CongaLocal { pub unread_00: [u32; 4], pub after_hand_over: i32, pub unread_2c: [u32; 3] }
/// T3. Loggo's local block: where the jiggy appears.
pub struct LoggoLocal { pub jiggy_point: Vec3, pub unread_24: [u32; 5] }
/// T4. Squits' local block.
pub struct SquitsLocal { pub unread_00: [u32; 4], pub sequence: i32, pub clock: f32, pub said: u32, pub unread_34: u32 }
/// T5, T6. Squits' cues and sequences (ROM).
pub struct ChatterCue { pub sound: i16, pub volume: i16, pub pitch: f32, pub time: f32 }
pub struct ChatterSequence { pub cues: Vec<ChatterCue>, pub duration: f32 }
pub mod conga::states { /* WAITING 1, HOLDING_OUT 2, TAKING 3, WALKING 4, ENDING 5 */ }
/// Conga to Mr. Patch: walk the player into the arena (0x0A; the sender's
/// module constant, P1-01, P1-03); 5b-8's `mr_patch` imports it.
pub mod conga::messages { pub const WALK_IN: Message = Message(0x0A); }
pub mod loggo::states { /* IDLE 1, TALKING 2, ATTACKED 3, ENDING 4 */ }
pub mod squits::states { /* IDLE 1, TALKING 2 */ }
/// Squits' `kind_value`: 1 pausing, 0 chattering.
```

The state names are by use.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chconga_entrypoint_0` | `conga_info` | ported | C1 | fixed |
| F2 | `8080000C_chconga` | `conga::first_update` | ported | C2 | fixed |
| F3 | `80800118` | `conga::update` | ported | C3 | fixed |
| F4 | `80800280` | `conga::on_remove` | ported | C4 | fixed |
| F5 | `808002A0` | `conga::on_message` | ported | C5 | fixed |
| F6 | `80800374` | `dialog_ended(dialog, answer)` | ported | C6 | fixed |
| F7 | `80800478` | `dialog_choice(dialog, answer) -> i32` | ported | C7 | preferred |
| F8 | `808004BC` | `dialog_by_abilities(both) -> i32` | ported | C8 | preferred |
| F9 | `80800538` | `approach_player` | ported | C9 | preferred |
| F10 | `80800618` | `conga::idle_sounds` | ported | C10 | preferred |
| F11 | `chloggo_entrypoint_0` | `loggo_info` | ported | C11 | fixed |
| F12 | `80800018_chloggo` | `loggo::first_update` | ported | C12 | fixed |
| F13 | `808000AC` | `loggo::update` | ported | C13 | fixed |
| F14 | `808001B8` | `loggo::on_message` | ported | C14 | fixed |
| F15 | `80800398` | `throw_and_talk` | ported | C15 | preferred |
| F16 | `80800460` | `loggo::idle_sounds` | ported | C16 | preferred |
| F17 | `chsquits_entrypoint_0` | `squits_info` | ported | C17 | fixed |
| F18 | `8080000C_chsquits` | `squits::first_update` | ported | C18 | fixed |
| F19 | `80800054` | `squits::update` | ported | C19 | fixed |
| F20 | `80800108` | `squits::on_message` | ported | C20 | fixed |
| F21 | `808001A4` | `next_line -> i32` | ported | C21 | preferred |
| F22 | `80800358` | `chatter` | ported | C22 | preferred |
| F23 | `808003C4` | `run_sequence` | ported | C23 | preferred |
| F24 | `80800528` | `cue_due(now, prev, time) -> bool` | ported | C24 | preferred |
| F25 | `80800564` | `pick_sequence` | ported | C25 | preferred |

25 originals, 25 items.

## 6. The cut

`conga.rs` (F1 to F10), `loggo.rs` (F11 to F16), `squits.rs` (F17 to
F25): the mapping's three targets. One plan file for the three because
they share nothing but size; no shared helper.

## 7. Idioms

- C2: the C's `goto` as an early return to a private helper for the
  shared end (`init_exchange`), called from the two branches and the
  fall-through.
- C9: the record's two stores, then the approach, in the C's order (the
  record is state, K6), as Stony's C11.
- C21: two passes over the ten bits as the C has them; the `said` word
  read into a local and written back (K5).
- C23: the clock read into a local, stepped, written back; the cue
  comparisons read the new clock (the C reads the stored word after the
  step).

## 8. Names (ids N)

N1 flags: `RETRY_BOSS_MR_PATCH` (0x17F, the header's name); by use:
`CONGA_GONE` (0x9C: an alias of the one shared constant
`MR_PATCH_BEATEN` beside `GameFlag`, P2-27; not on main yet: whichever of 5b-8's U1 and this unit lands first adds it, PC_5b-8 M3; PC-5c5-5, D-W5-82; `PC_5c-5.md` §5 M8), `HANDED_OVER` (0x4A), `LOGGO_COLLIDABLE_AT_START`
(0x169). N2 items and collectibles: Conga's `ITEM` (0x4D, item; four are
taken), the exchange model 0x4E2; `LOGGO_JIGGY` (`CollectibleRef(0x10,
4)`). N3 actor ids: `MR_PATCH` (0x13C), `MR_PATCH_ARENA_DOOR` (0x46E),
both 5b-8's kinds (`mr_patch`, `mr_patch::arena_door`). N4 messages:
`door::messages::OPEN` (5a-1); 0x0A to Mr. Patch (his handler walks the player into
the arena): `conga::messages::WALK_IN` (D-W5-78: if 5b-8's Mr. Patch lands first, it adds `actors/npc/conga.rs` with only this constant, and this unit fills the module around it), declared here as the sender's
module constant (0x0A has no global name; 5b-2's `PROJECTILE_LANDED` is
another meaning; P1-01, P1-03). N5
transformation masks (4c T3, bit `id − 1`): `BK` (1), `BK | BANJO`
(0x201). N6 attack kind 0xB (4c's `AttackKind`, no constant there; by
use `LOGGO_TRIGGER`). N7 abilities 0x1B, 0x2D (4c T28; the decomp's
comment calls them the two egg abilities, unverified). N8 texts as the
rows list them.

## 9. For the specification and the adapter

- C12: prop 0x201 exists near Loggo (else panic).
- C13, C14: `is_spawned` (P1-24).
- C21: the line table has ten entries (the loader reads ten).
- C23: the sequence index 0..3.
- Sounds, `chance`, `next_float_in`, `next_int_in` as stubs.

## 10. Considered and rejected

- One module for the three: the mapping gives three targets and the
  kinds share nothing; one plan, three modules.
- Squits' line table as two entries plus a separate eight: the C reads
  one table of ten; the port's data is one array (the decomp's split is
  a linker artefact, its notes).

## 11. Open questions

No new question. Q-5c5-2 (components bit 30, Loggo) and Q-5c5-4 (now
also 0x0A, Conga to Mr. Patch) are in `jolly_roger.md` §11.
**Answered (2026-12-12, P1-17, P1-01):** Loggo's components bit 30 is
4a's neutral accessor `components_bit_30()` / `set_…` behind Loggo's
private view; 0x0A is `conga::messages::WALK_IN`, declared by Conga (the
sender) and imported by 5b-8's Mr. Patch. Flag 0x9C: `CONGA_GONE` is an
alias of `MR_PATCH_BEATEN` (P2-27).

## 12. Checks

- [x] every function has a row and an F id (25)
- [x] stop points: none
- [x] raw values named (the record's labels, the ten-line read, the float bits, the union argument)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/conga.rs`, `loggo.rs`, `squits.rs`); `cargo check` passed
