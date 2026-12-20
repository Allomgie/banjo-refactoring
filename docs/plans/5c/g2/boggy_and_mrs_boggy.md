# Plan: `actors::npc::{boggy, boggy::prop, mrs_boggy, mrs_boggy::home}` (from `ch/boggy.c`, `ch/mrsboggy.c`, `ch/mrsboggyhome.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-2, unit 3 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0.

## 1. Summary

The Boggy parents. **Boggy** (actor id 0x4A5) in Hailfire Peaks takes
the fish the player brings, eats it and spits out the jiggy; his
**prop** (0x530) is a placed object with an init only. **Mrs Boggy**
(0x13F) in Witchyworld walks a path, talks and waits for her three
children (the `boggy_kids` unit); when all three are back she gives the
jiggy and walks off. **Mrs Boggy at home** (0x430) is her talking copy
once the quest is done. 31 functions.

## 2. Contract (ids C)

Boggy's local block: a point at +0x18 (his model's point 4, the hand-
over and spawn point) and a sound point at +0x28 that no function of
the TU writes (Q-5c2-6). Mrs Boggy's local block: a point at word 0
(the path's), the shot phase at word 4 (+0x28), the path at word 5.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chboggy_entrypoint_0`, `_1`, `chmrsboggy_entrypoint_0`, `chmrsboggyhome_entrypoint_0` | – | – | the descriptors (Boggy, the prop, Mrs Boggy, at home) | – | the registry's rows | – |
| C2 | `80800000_chboggy` (first update) | scale | scale := 0.18; flag 0x439 or `ending_cutscene_runs` → `start_animation(3)` | – | – | – | – |
| C3 | `80800054_chboggy` (dialog ended) | – | a := `role_of_dialog(dialog, texts A, 7)`, b := `role_of_dialog(dialog, texts B, 7)` (both called); a = 1 → `start_animation(1)`, `set_progress_flag(0x447)`; else b = 1 → `set_control_lock(main, 0)` | – | – | – | – |
| C4 | `808000EC_chboggy` (message) | local points | `DIALOG_ENDED` → C3 (halves). `PRE_DRAW` → `clear_part_selectors`, `standard_pre_draw`, `set_model_part(3, state 1 ? 1 : 2)`. `FISH_GIVEN` (0x7D) → `start_animation(2)`. `AFTER_LOOP` 0x22B → `play_one_shot(sound point, ROM)`; the local point's y −= 60; `spawn_collectible_now(JIGGY 0x40, the local point, 1, None)` → its actor's bounce velocity y := 0. Others → 0; handled → 1 | the spawn's marker read without a check (panic "Boggy: jiggy not spawned") | – | – | – |
| C5 | `80800220_chboggy` (update) | state, local | `deflect_cylinder(position, 175, 175, 0xE)`; C7; **1** `play_one_shot_at` ×3 and `play_one_shot_at_any` ×2 (ROM sounds, times in the ROM's order: at, any, at, at, any) at the sound point; flag 0x447 and (`offers_item(position, 400, FISH 0x4D7, own)` **then** `item_count(main, 0x4D7)` ≠ 0, or `held_item` = 0x4D7) and `held_item_ready` → `hand_over_to(local point)`, `add_items(0x51, 0)` (the show form, P2-01), `set_control_lock_at(main, 2, position)`; flag 0x439 → `set_progress_flag(0x437)`; `approach_by_form(position, rules A, texts A, 7)`. **2** one sound at, two any; `has_passed(0.6)` and not `collected_state(0x40, 1)` and not `is_spawned(0x40, 1)` → `defer_message(0x22B)`; `has_passed(0.99)` → `start_animation(3)`. **3** one at, one any; `approach_by_form(position, rules B, texts B, 7)` | the comma expression: `offers_item`'s result is not used (its effect is) [D]; `&actor` passed as the receiver: the actor's own marker (P2-28, Q-5c2-7) | states 1..3 | – | – |
| C6 | `80800504_chboggy` (draw) | local point | the standard draw (`func_801018A4`); `frame_flag` → `model_point(4)` into the local point | – | – | – | – |
| C7 | `80800554_chboggy` (the glow's sound) | – | `find_map_glow(0x35C)` found → step := **`(s32)(glow alpha × 32)`** (O9); 0x13 → `set_progress_flag(0xA2E)`; 0x12 and flag 0xA2E → id := `run_script(0, None, ROM)`, `set_countdown(id, 1)`, `start_envelope(id, 1, 1.4, 1)`, `play(id)`, `clear_progress_flag(0xA2E)` | K&R | – | – | – |
| C8 | `80800634_chboggy` (the prop's first update) | rotation, scale | pitch := `placement_value()` as `f32`; roll := scale × 100; scale := 2 | – | – | – | – |
| C9 | `8080000C_chmrsboggy` (first update) | state | `count_set_flags(0x8C, 3)` = 3: flag 0x1CD → delete, return; `clear_progress_flag(0x8B)`, state 6. `set_path_speed(350)` [D float]; `set_snap_to_floor` | K&R | – | – | – |
| C10 | `80800088_chmrsboggy` (alternative update) | state | `deflect_projectiles(position, 200, 0, 100, 10)`; expression → `update_expression(None)`; **1** C13; **6** `approach_by_form(rules A, texts A, 5)` → a dialog and `role_of_dialog` ≠ 3 → C19(3, 0); **3** stopped → 4; **5** stopped → `set_control_lock(main, 0)`; count 3 → C20(0x4B, 0x10), `say(0x109E, 0x4E, position, voice 0x3E)`, state 7, return; else C18(0xE, 0x31, speaker: Groggy's marker), state 1. **8** `follow_path`, `play_footsteps(0)`, `at_path_end` → C17, delete | `first_of_id(GROGGY)` unchecked (panic) | – | – | – |
| C11 | `80800290_chmrsboggy` (on remove) | – | C12b | – | – | – | – |
| C12 | `808002B0_chmrsboggy` (message) | state, local | `DIALOG_ENDED` → C14 → 1. `DIALOG_CHOICE` → C15. `ARRIVED`: state 2 → 0; `set_progress_flag(0x8B)`, state 3, C19(3, 1), `say(0x109D, 6, position, 0x3E)`, `set_control_lock(main, 2)` → 1. `RESOURCES_*` → C12a, C12b. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`. `DIALOG_SHOT` → C16. `DISMISS` → C17. `RESOLVE_DIALOG` → C21 ≠ 0 ? 0x109C : 0x109B. `ACTIVATED` → local path := `find_path_at_node_prop(0x357, local point)`. `KID_HOME` → count 3 → clear 0x8B, state 6. Others 0 | `DIALOG_SHOT`'s high half unsigned | – | – | – |
| C12a | `808004F4_chmrsboggy` | block 1 | expression none [D: `_suexpression_entrypoint_20` called without its argument; the register holds the actor] → `acquire_expression(1, 0x3E)`, `set_look_limits(60, 20)` [D bits], `set_range(1000)` | `s32` without `return` | – | – | – |
| C12b | `80800548_chmrsboggy` | block 1 | `release_expression(1)` (no check) | – | – | – | – |
| C13 | `80800568_chmrsboggy` (talk while walking) | – | `approach_by_form(rules B, texts B, 7)` → a dialog and `role_of_dialog` ≠ 3 → C19(3, 0) | – | – | – | – |
| C14 | `808005D8_chmrsboggy` (dialog ended) | state, `marker_fixed` | 0x109D → Groggy `play_animation(0xE)`, state 5, C18(0x99, 0x30, None), return. r := `role_of_dialog(texts A, 5)`; r ≠ 3 and ≠ 0 → `set_marker_fixed(false)`, state 8, `clear_activity_radius(actor, true)`, `spawn_collectible(JIGGY 0x1B, position)`, set 0x1CD, clear 0xB8, 0xB9, 0xBA, 0x8B, C18(0xE, 0x31, None), return. Phase ≠ 0 → C17; state 1 | – | – | – | – |
| C15 | `8080070C_chmrsboggy` | – | 3 − C21 | K&R | – | – | – |
| C16 | `80800738_chmrsboggy` | phase | F-S5 (frame: C19(2, 1)) | – | – | – | – |
| C17 | `80800790_chmrsboggy` | phase | F-S1 (`main_leave_pod(0)`) | K&R | – | – | – |
| C18 | `80800878_chmrsboggy` | phase | F-S3 with the speaker (none: own marker) | the K&R calls' unset fourth arguments [D] | – | – | – |
| C19 | `808007CC_chmrsboggy` | phase | F-S2 (owner 0x12, her framing, position, rotation) | – | – | – | – |
| C20 | `80800910_chmrsboggy` | phase | F-S4 | – | – | – | – |
| C21 | `80800990_chmrsboggy` | – | `count_set_flags(0x8C, 3)` | **[D]** no `return`: the callers read the count left in the result register; ported as returning it | – | – | – |
| C22 | `8080000C_chmrsboggyhome` (first update) | state | `ending_cutscene_runs` → `play_animation(3)`; else not flag 0x1CD → delete | `s32` without `return` | – | – | – |
| C23 | `8080005C_chmrsboggyhome` (update) | – | `deflect_projectiles(position, 200, 0, 100, 0xA)` [D bits]; `update_expression(expression(), own, None)`; state 1 → C26 | the expression is read without a check (4a g1 `update_expression` with none: check) | – | – | – |
| C24 | `808000D0_chmrsboggyhome` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C25 | `808000F0_chmrsboggyhome` (message) | state | `DIALOG_ENDED` → `play_animation(1)`; `ACTIVATED` → `acquire_expression(1, 0x3E)`, limits 60/20, range 1000; → 1; others 0 | – | – | – | – |
| C26 | `80800174_chmrsboggyhome` | – | `approach_by_form(position, rules, texts, 4)` | K&R `int` | – | – | the result |

Exceptions: none to O6/O7. **O9**: C7 (the glow's alpha × 32 to `s32`).
Random: none.

## 3. State

None in `Content`.

## 4. Types

```rust
// boggy.rs
/// T1. Boggy's local block.
pub struct BoggyLocal { pub point: Vec3 /* +0x18 */, pub unread_24: u32, pub sound_point: Vec3 /* +0x28, unwritten: Q-5c2-6 */, pub unread_34: u32 }
pub struct BoggyData { pub texts_a: [FormDialog; 7], pub texts_b: [FormDialog; 7], pub rules_a: ApproachRules,
    pub rules_b: ApproachRules, pub sounds: BoggySounds /* the TU's rows and time lists */, pub glow_script: SoundScriptRef }
pub mod boggy_states { /* WAITING 1, EATING 2, FULL 3 */ }
// mrs_boggy.rs
/// T2. Mrs Boggy's local block.
pub struct MrsBoggyLocal { pub point: Vec3, pub unread_24: u32, pub shot: ShotPhase /* +0x28 */, pub path: Option<PathRef> /* +0x2C */, pub unread_30: [u32; 2] }
pub struct MrsBoggyData { pub texts_a: [FormDialog; 5], pub texts_b: [FormDialog; 7], pub rules_a: ApproachRules,
    pub rules_b: ApproachRules, pub framing: [f32; 4], pub home_texts: [FormDialog; 4], pub home_rules: ApproachRules }
pub mod mrs_boggy_states { /* WALKING 1, CALLED 2, GREETING 3, LISTENING 4, KID_BACK 5, WAITING 6, THANKING 7, LEAVING 8 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chboggy_entrypoint_0` | `boggy::boggy_info` | ported | C1 | fixed |
| F2 | `80800000_chboggy` | `boggy::first_update` | ported | C2 | fixed |
| F3 | `80800054_chboggy` | `boggy::dialog_ended` | ported | C3 | fixed |
| F4 | `808000EC_chboggy` | `boggy::on_message` | ported | C4 | fixed |
| F5 | `80800220_chboggy` | `boggy::update` | ported | C5 | fixed |
| F6 | `80800504_chboggy` | `boggy::draw` | ported | C6 | fixed |
| F7 | `80800554_chboggy` | `boggy::glow_sound` | ported | C7 | preferred |
| F8 | `chboggy_entrypoint_1` | `boggy::prop::prop_info` | ported | C1 | fixed |
| F9 | `80800634_chboggy` | `boggy::prop::first_update` | ported | C8 | fixed |
| F10 | `chmrsboggy_entrypoint_0` | `mrs_boggy::mrs_boggy_info` | ported | C1 | fixed |
| F11 | `8080000C_chmrsboggy` | `mrs_boggy::first_update` | ported | C9 | fixed |
| F12 | `80800088_chmrsboggy` | `mrs_boggy::alternative_update` | ported | C10 | fixed |
| F13 | `80800290_chmrsboggy` | `mrs_boggy::on_remove` | ported | C11 | fixed |
| F14 | `808002B0_chmrsboggy` | `mrs_boggy::on_message` | ported | C12 | fixed |
| F15 | `808004F4_chmrsboggy` | `mrs_boggy::acquire_expression` | ported | C12a | preferred |
| F16 | `80800548_chmrsboggy` | `mrs_boggy::release_expression` | ported | C12b | preferred |
| F17 | `80800568_chmrsboggy` | `mrs_boggy::talk_while_walking` | ported | C13 | preferred |
| F18 | `808005D8_chmrsboggy` | `mrs_boggy::dialog_ended` | ported | C14 | fixed |
| F19 | `8080070C_chmrsboggy` | `mrs_boggy::kids_missing -> i32` | ported | C15 | preferred |
| F20 | `80800738_chmrsboggy` | `mrs_boggy::answer_dialog_shot` → F-S5 | merged | C16 | fixed |
| F21 | `80800790_chmrsboggy` | `mrs_boggy::end_shot` → F-S1 | merged | C17 | fixed |
| F22 | `808007CC_chmrsboggy` | `mrs_boggy::frame_for_dialog` → F-S2 | merged | C19 | fixed |
| F23 | `80800878_chmrsboggy` | `mrs_boggy::start_node_shot(…, speaker)` → F-S3 | merged (Q-5c2-1) | C18 | fixed |
| F24 | `80800910_chmrsboggy` | `mrs_boggy::start_fixed_shot` → F-S4 | merged | C20 | fixed |
| F25 | `80800990_chmrsboggy` | `mrs_boggy::kids_home -> i32` | ported | C21 | preferred |
| F26 | `chmrsboggyhome_entrypoint_0` | `mrs_boggy::home::home_info` | ported | C1 | fixed |
| F27 | `8080000C_chmrsboggyhome` | `home::first_update` | ported | C22 | fixed |
| F28 | `8080005C_chmrsboggyhome` | `home::update` | ported | C23 | fixed |
| F29 | `808000D0_chmrsboggyhome` | `home::on_remove` | ported | C24 | fixed |
| F30 | `808000F0_chmrsboggyhome` | `home::on_message` | ported | C25 | fixed |
| F31 | `80800174_chmrsboggyhome` | `home::approach` | ported | C26 | preferred |

31 originals, 31 items; F20 to F24 are thin wrappers over 5c-5's
`dialog_shot` (phase at word 4).

## 6. The cut

`npc/boggy.rs` with `boggy/prop.rs`; `npc/mrs_boggy.rs` with
`mrs_boggy/home.rs`. Mrs Boggy and her children (`boggy_kids.md`,
`groggy.md`) talk through messages (`KID_HOME`, `ARRIVED`, `DISMISS`) and
two direct state writes on Groggy (C10's speaker, C14's
`play_animation(0xE)` on Groggy): the actor ids live in
`boggy_kids::ids`, used by both units.

## 7. Idioms

- C5's sound rows: one `play_one_shot_at` per ROM row in the original's
  order (the rows are `SoundDesc` plus a time or a time list).
- C21's missing `return`: the Rust returns the count (the callers'
  reading).

## 8. Names

N1 `BOGGY` (0x4A5), `BOGGY_PROP` (0x530), `MRS_BOGGY` (0x13F),
`MRS_BOGGY_HOME` (0x430). N2 flags: `FISH_ASKED` (0x447), `BOGGY_FED`
(0x439), 0x437 (`BOGGY_FED_SEEN`), `GLOW_SOUND_ARMED` (0xA2E),
`KIDS_HOME` (0x8C..0x8E, counted), `MRS_BOGGY_GREETED` (0x8B),
`MRS_BOGGY_DONE` (0x1CD), the kids' 0xB8..0xBA. N3 collectibles: the
jiggies 0x40 and 0x1B; the fish 0x4D7; the item shown 0x51. N4 the path
prop 0x357.

## 9. For the specification and the adapter

- C4: the bounce velocity's y written through the spawned jiggy's
  actor (4d bounce entry 9; D8 of the group report).
- C5: `offers_item` takes `&actor` in the original: the receiver is the
  actor pointer's address, read by the player code as a marker slot; the
  port passes the own marker (P2-28, Q-5c2-7).
- C21: the specification records the count returned.

## 10. Considered and rejected

- Merging Boggy's two `role_of_dialog` calls into one lookup: both run
  (the talk kit records the role).

## 11. Open questions

- **Q-5c2-6** (Boggy's local +0x28): the sound point of C4 and C5 is
  read but never written by `boggy.c`; the block is zeroed at spawn, so
  the sounds play at the origin unless another TU writes it. (a) keep
  the read of a zero point (recommended: the oracle's behaviour); (b)
  use the local point. Assumed (a); the oracle run on Boggy decides.
  **Answered (2026-12-12, P1-13):** (a): the read of the zero sound point
  is reproduced (defined behaviour).
- **Q-5c2-7** (against 4c `offers_item(…, receiver: MarkerId)`): Boggy
  passes `&actor` (the address of his actor pointer). (a) the receiver
  is the own marker (recommended, if 4c's reading takes a marker);
  (b) 4c's signature takes an `ActorIndex`. Assumed (a).
  **Answered (2026-12-12, P2-28):** (a): `offers_item`'s receiver is the
  own marker (4c's block, as (P); wave-4 side: part A's work item).
- Demand (group report D8, D9): 4d's bounce entry 9 has no planned name
  (`bounce_velocity(actor) -> &mut Vec3`, provisional); `func_800F640C`
  has no planned name in 4c (`item_count(slot, item) -> i32`, provisional;
  the girl and Groggy compare it with 0 too).

## 12. Checks

- [x] 31 functions, 31 items
- [x] stop point C7
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/boggy.rs`, `src/npc/mrs_boggy.rs`); `cargo check` passes
