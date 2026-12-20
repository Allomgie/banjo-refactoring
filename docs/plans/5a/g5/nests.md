# Plan: `collectibles::nests` (from `ch/nests.c`, decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

The nests: 13 kinds over one table of 14 nest types (5-0 R-rows: typed
ROM rows). The egg nests (seven kinds), the feather nests (two), the note
nests (two, registry category 6: a note and a treble clef, counted by
their value) and the cycling nests (two) that change type over time to a
type whose ability the player has. A touched nest gives its row's reward
(sparkle, sound, the player's ammo or notes), shows a first-time dialog,
then vanishes for good or, by its variant, for a random time. One nest
type gives through another call with the actor's yaw word. The nests
also share one animation per family (eggs, feathers) through 4a's
shared animations (three messages).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chnests` (first update) | w local words 1 (type), 3 (section) | the marker's id (`+0x24 >> 22`) in the 14 rows; none → delete; `kit::sect::section_of` (`subaddiesect_1`); found → `place_in_section(…, 0)` (`_2`) | none | – | K&R |
| C2 | `func_80800098_chnests` (first update of one kind) | – | C1 [D: no argument]; not in a cutscene (`func_800D3948`) and the player may collect (`func_800F7150(main_player)`) → C6 | none | – | – |
| C3 | `func_808000E8_chnests` | r the row's dialog flag | flag ≠ 0 and clear → `first_time_dialog(flag, 0)` (`sudialog_0`) | none | – | – |
| C4 | `func_80800144_chnests` (the reward) | r the row | sparkle ≠ 0 → `sparkle(position, kind)`; sound ≠ 0 → `start_fanfare(sound)`; reward ≠ 0 → `give_ammo(toucher, reward, amount)` (`func_800F7664`) | none | – | **the EEPROM check (`gleeprom_0 >> 24 == 16`) is dropped: the reward is unconditional (DEVIATIONS §3 row)**; K&R: two callers pass no toucher (it passes through) [D] |
| C5 | `func_808001F0_chnests` | w `timer`, bit 16, local word 0 | C4, C3; variants 1..3: `random_in(row of the respawn ranges)`, bit 16 clear, `set_collidable(false)`, `set_active(true)`, `clear_activity_radius(true)` (P2-25), the state into word 0, state 4, C25; else `delete_by_marker` | none | – | variants 0..3 and others |
| C6 | `func_808002E0_chnests` | w +0x65 bit 0, word 0 | `set_collidable(false)` [D: no argument]; the state into word 0; state 4 | none | – | – |
| C7 | `func_80800324_chnests` | – | C4 [D], C6 | none | – | – |
| C8 | `func_8080034C_chnests` (reappear) | w +0x65 bit 0 | `kit::fade::fade_in` (`subaddiefade_2`) [D: no argument], `set_active(false)`, `clear_activity_radius(false)`, `set_collidable(true)` (`func_8010A590`), the bit; state := word 0 | none | – | – |
| C9 | `func_808003AC_chnests` (update) | r state, `timer` | state 4 and `step_timer_or_expire` → C8 | none | – | – |
| C10 | `func_808003F4_chnests` (message hook) | – | `TOUCHED`: `may_collect(toucher)` (`func_800F4B4C`) false → 0; the note types → C11; the yaw type → `send_interrupt(toucher, 0x5F, yaw)` (`func_800F7C0C`; the C reads the yaw through the local words' array, the same bits), variant 0 → C5, else C7; others C5. `PRE_DRAW` (0x1F): egg kinds → C16 (`apply_shared(actor, 0, model)`), feather kinds → (1, model); 0x95: not the two cycling ids → `set_active(false)`; `set_target_class(0x44)` (`func_80109EEC`); `RESOURCES_ACQUIRED` / `RESOURCES_RELEASED` (0x29 / 0x2A): `acquire_shared(0 / 1)` / `release_shared(0 / 1)` (4a F41, F42; 0 the egg kinds, 1 the feather kinds); 0x76: C8, state 1. Reply 1 (0x1F, 0x29, 0x2A fall to 1 too); else 0 | none | – | the yaw passes as the interrupt's float argument (as `ch/transparencypot.c` passes it) |
| C11 | `func_80800670_chnests` | – | C4 [D], C3; `mark_collected(local word 2, NOTES)` (EEPROM check dropped as C4); delete | none | – | [D] `int` without a result |
| C12 | `func_808006C4_chnests` (note nest, first update) | w words 2, 4, 5, yaw | variant − 50 outside 1..17 → delete; word 2 := `notes_before_world(NOTES, level)` + variant − 50; `collected_state` (P1-24) → delete; C1; word 4 := yaw; `random_bool(0.5)` sign × `random_in(540, 630)` into word 5; yaw := `random_in(0, 360)` | none | – | – |
| C13 | `func_808007C8_chnests` (note update) | r/w yaw | state 2 and +0x74 bit 4 → yaw += word 5 × dt; `set_active(false)` | none | – | – |
| C14 | `func_8080082C_chnests`, `func_80800968`, `func_80800A00`, `func_80800D8C` (draws) | r words 1, 4, 6, `timer`, +0x7A bits 7..6, `unk6C` | C15 → the standard draw (note: + `set_active(true)` on screen in state 2); 968, A00: `reset_map_parts`, `set_map_part(row part, 1)`, the lit draw (`func_801018A4`); D8C: phase 1 → two draws cross-faded by `timer / 0.25 × 255` (old row then new row, the alpha mode bits) | none | the alpha byte | display list |
| C15 | `func_80800898_chnests` | – | `model(0x85C)`, the distance fade, `set_model_override`, `set_draw_mode(1)`, `set_alpha(kit fade)`, `draw_model(position, (0, yaw, 0), scale, model_point_list, model)` | none | – | returns the draw's result (a pointer: `bool` drawn) |
| C16 | `func_8080093C_chnests`, `func_808009D4_chnests` | – | `apply_shared(actor, 0 / 1, model: argument)` (4a F43, `func_8010DD20`) | none | – | [D] no result |
| C17 | `func_80800960`, `func_808009F8`, `func_80800A6C` (on remove) | – | – | – | – | empty: `None` hooks (the descriptors' slots stay empty) [preferred] |
| C18 | `func_80800A74_chnests` | rows | from the next row on: at a group's end (id -1) back to its start; stop at the start id or a row whose flag is 0 or `has_ability(flag)` (`func_800C6E38`) | none | – | loops while no row qualifies until it reaches the start |
| C19 | `func_80800B4C_chnests` | w `timer`, word 6 | `random_in(word 4, word 5)`; phase 0 | none | – | – |
| C20 | `func_80800B80_chnests` | r +0x64 bit 20; w word 6 | bit set → phase 2 | none | – | [D] the shift chain |
| C21 | `func_80800BA0_chnests` | w word 1, the marker's id bits | – | none | – | – |
| C22 | `func_80800BD8_chnests`, `func_80800ED8`, `func_80800F08` (cycling, first update) | w the marker's id, words 4, 5, bit 20 | C1, C19 | none | – | the two start types |
| C23 | `func_80800C3C_chnests` (cycling update) | r/w word 6, `timer`, `unk6C` (the next row) | 0: not hidden (+0x78 bits 1..0) and expired → C18; same → C19; else timer 0.25, phase 1. 1: expired → C21, C19, `set_hidden(1)` (`func_8010A828`). 2: expired → `kit::fade::fade_in`, not collidable, `clear_activity_radius(false)`, bit 16, state := word 0, C19 | none | – | – |
| C24 | `chnests_entrypoint_0`, `chnests_entrypoint_1`, `chnests_entrypoint_2`, `chnests_entrypoint_3`, `chnests_entrypoint_4`, `chnests_entrypoint_5`, `chnests_entrypoint_6`, `chnests_entrypoint_7`, `chnests_entrypoint_8`, `chnests_entrypoint_9`, `chnests_entrypoint_10`, `chnests_entrypoint_11`, `chnests_entrypoint_12` | – | – | – | – | unit tests (13 descriptors) |
| C25 | `chnests_entrypoint_13` | rows | – | none | 0 for an unknown id | the registry's `nest_value` (R-up through the root) |
| C26 | `func_80801014_chnests`, `func_808010A0_chnests` | r the actor id | – | none | – | egg kinds / feather kinds |

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| local words 0 (saved state), 1 (row), 2 (registry index), 3 (section), 4, 5 (spin or the cycle's bounds), 6 (phase) | game state | `Nest { saved_state: i32, row: u32, note: u32, section: i32, a: f32, b: f32, phase: i32 }` (T1); the cycle's bounds and the note's spin share words 4 and 5 (two views of one field pair, R-local) |
| `unk6C` bits 8..0 (the cycle's next row) | game state | view `next_row` |
| +0x65 bit 0, +0x64 bits 16, 20, +0x74 bit 4, +0x78 bits 1..0, +0x7A bits 7..6 | game state | views `hidden_flag`, `sparkles`, `cycles_to_fade`, `spins`, 4a's alpha mode |
| `D_80801118` (14 rows of 0xE), `D_808011DC` (3 ranges), `D_808010F0` (animations), 13 descriptors | initialised data | `NestsData { rows: [NestRow; 14], respawn: [(i16, i16); 3] }` (T2) |

## 4. Types (ids T)

T2 `NestRow { marker_id: i16, ability_flag: i16, sparkle: i16, sound: i16,
dialog_flag: Option<GameFlag>, reward: u8, amount: u8, map_part: u8 }`
(the row's bytes by their readers; the separators -1 and -2 stay
`marker_id` values). T3 `NestKind` is not made: the descriptors share the
hooks (one `ActorInfo` per kind, 13 `nests_<n>_entry`).

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | `chnests_entrypoint_0`..`_12` | 13 pairs `<kind>_entry<W>() -> KindEntry<W>` / `<kind>_info<W>() -> ActorInfo<W>` (K2, one per descriptor; N2's names) | ported |
| F2 | `chnests_entrypoint_13` | `nest_value(data: &NestsData, marker_id: u32) -> u8` | ported; root's `CollectiblesWorld::nest_value` |
| F3 | C1 to C13, C19 to C23, C26 | hooks and helpers (private): `set_up`, `set_up_checked`, `first_time_dialog`, `give_reward(world, actor, toucher: u32)`, `take`, `hide`, `take_and_hide`, `reappear`, `update`, `on_message`, `take_note`, `note_first_update`, `note_update`, `restart_cycle`, `cycle_if_flagged`, `set_row`, `cycle_first_update`, `cycle_update`, `is_egg_kind`, `is_feather_kind` | ported |
| F4 | C14 to C16 | `draw_note`, `draw_egg`, `draw_feather`, `draw_cycling`, `draw_nest(world, actor, yaw) -> bool`, `apply_egg_animation`, `apply_feather_animation` | ported (968 and A00 are copies: one function, two aliases) |
| F5 | C17 | – | empty; not ported (no hook) |
| F6 | C18 | `next_learned_row(world, row: usize) -> usize` | ported |

`NestsWorld`: K3 bundle (`ActorWorld + ContentWorld + CollectiblesWorld +
ProgressWorld + PlayerWorld + StateMachineWorld + ParticleWorld +
MusicWorld + DialogWorld + SoundWorld + AnimationWorld + ManagerWorld +
EngineWorld`). Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `MovesWorld` → `ProgressWorld::ability_learned` (`func_800C6E38`);
`StateMachineWorld` added for `give_item` (`func_800F7664`, the plan's
`give_ammo`); `KitAudioWorld` → `SoundWorld + AnimationWorld`;
`EngineWorld` added (random).
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit: one table, shared hooks.

## 7. Idioms

The EEPROM check goes (C4, C11). `give_reward` takes the toucher; the
two callers that pass none in the C pass theirs on (Q-5a5-10).

## 8. Names (ids N)

N1 messages: 0x1F, 0x29, 0x2A are 4a's `PRE_DRAW`, `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`; 0x76 `REAPPEAR` (demand on `impl
Message`); N2 the kinds, by the row their model selects [preferred: the
egg order as `ItemId`'s]: `blue_egg_nest`, `fire_egg_nest`,
`grenade_egg_nest`, `ice_egg_nest`, `clockwork_egg_nest`,
`special_nest` (the yaw type, C2's first update), `item_45_nest` (its
reward is the unnamed item 0x45), `red_feather_nest`,
`gold_feather_nest`, `note_nest`, `treble_clef_nest`,
`cycling_egg_nest`, `cycling_feather_nest`.

## 9. For the specification and the adapter

DEVIATIONS §3: the EEPROM check. Adapter: the marker's id bits (+0x24 of
the marker); local words as T1. Not observable: the draws.

## 10. Considered and rejected

R1 an enum of the 14 types (rejected: the rows are ROM and the cycle
walks them by index). R2 keeping the EEPROM check (rejected: the mapping
note; the port has no EEPROM-tamper state).

## 11. Open questions (ids Q)

- **Q-5a5-10 (the toucher passed through).** `func_80800324` and
  `func_80800670` call the reward without the toucher; the register then
  holds the message's argument (the touch record), so the original gives
  to the toucher as well [D]. Planned: the callers pass the toucher on.
  Recommended: so.
  **Answered (2026-12-12, P2-10):** as planned [D]: the porter reads
  the assembly in `oracle_build/us`; the callers pass the toucher on.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C1 over the 14 ids and one unknown; C18 over each group with
every ability set and none; C25. Fuzz: the cycle's phases with the timer.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- `MovesWorld::has_ability` → `ProgressWorld::ability_learned`;
  `give_ammo` → `StateMachineWorld::give_item`; `set_target_class(0x44)` →
  `LifecycleFlags::set_ignored_hit_sources`; `set_hidden` →
  `framework::draw::set_target_classes`; the interrupt with the yaw →
  `StateMachineWorld::send_interrupt_with_value`.
- 0x76 `REAPPEAR` is new (this unit adds it to `impl Message`); 0x1F,
  0x29, 0x2A are main's `PRE_DRAW`, `RESOURCES_ACQUIRED`,
  `RESOURCES_RELEASED`.
- `nest_value` (the registry's up-call for category 6) is declared by
  `collectibles.md`; this unit implements it in the content.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, `collectibles`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
