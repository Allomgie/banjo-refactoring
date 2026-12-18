# Plan: `collectibles::jinjo`, `jinjo::family_cutscene` (from `ch/jinjo.c`, `ch/jinjovillagecamera1.c`; decomp `3b88d22`)

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

| Module | Kinds (actor id) | What |
|---|---|---|
| `jinjo` | the Jinjo (0x1F4), the village Jinjo (0x48F) | 45 Jinjos in 9 families (category 0). Idles, waves, turns to the player; on `TOUCHED` it dances, is marked collected, shows the family counter and, once its family is complete, starts the family's return (a cutscene in Jinjo Village, or the family's dialog). The village variant stands in a family house, one per Jinjo found, and talks. Also: the family ↔ map tables and the family's jiggy (index family + 0x51) |
| `jinjo::family_cutscene` | the cutscene's controller (0x48E) | in the village: frames the family's house; in a house: the thank-you dialog, the returning Jinjos' sparkle, the house's map parts |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chjinjo` (first update) | w the turn count (+0x79 bits 7..4) := 1; r ids, yaw (the village Jinjo's place) | `progress_flag(0x653)` → delete; village: `family_of_map(None)`, else `jinjo_family(number)`; village and `jinjos_found(family) as f32 ≤ yaw` → delete; bit 20 → `start_track(0x10)` | none | the yaw holds a whole number | – |
| C2 | `func_808000DC_chjinjo` | r number | `jinjo_family`, C3 | none | – | – |
| C3 | `chjinjo_entrypoint_0` | ROM row | – | none | – | families 0..9 (row 9 the table's pad) |
| C4 | `func_80800120_chjinjo` (on remove) | r/w the loop flag (local word 5) | flag → `stop_track(0x1C)`; C14(1); `expression::end` (`suexpression_8`) | none | – | – |
| C5 | `chjinjo_entrypoint_1` | – | `collect_jiggy(family + 0x51, silent)` | none | – | [D] `s32` without a result |
| C6 | `chjinjo_entrypoint_2` | ROM map table | `current_map` for -1 | none | -1 | maps of the nine houses and other |
| C7 | `chjinjo_entrypoint_3` | ROM map table | – | none | -1 | families 0..8 and other |
| C8 | `func_808002E0_chjinjo` (update) | r/w state, yaw, position, turn count, the loop flag, bits 16, 19, 20 of +0x64/+0x74, alpha | not resources acquired → return; `expression::update`; the target: camera (bit 29) or the player's sense position; village: `stand_on_floor`; the yaw to it. 1: `random < 0.015` → C13 near (55) wave (3), else (2); 2, 3, 4: sounds C11, C12, C10, back to 1 at the animation's end; 4 and 6 turn (80 / 120 per second); 6: at the end, count down → 7, `set_draw_layer(0)`, `duck_track(2)`. 7, 8: `expression::look(0, 0)`; the dance's drift to the player and 4 twinkle draws (0.3); 7: turning early, the marks 0.1 (loop sound, loop flag, track 0x1C, `play_at(0x4A2)`), 0.434, 0.811; 8: the marks 0.214, 0.55, 0.75 (fade track 2), 0.85 (loop off, `play(0x411)`, stop 0x1C); from 0.75 the alpha fades by 7, from 0.9 by 21; at the end → 9, not visible; 7 at 0.96 or the end → 8. 9: pending (+0x74 bit 30): family cutscene (bit 19) → `request_player_cutscene(player, 0)`, `store_flag_value(0x6D0, family, 4)`, `start_cutscene(0x142, 0x84)`; else C14(0); clear both; delete. Below 4 and the yaw off by more than 45 → 4 | none | – | the marks of the animation's progress; twinkle draws through the seed |
| C9 | `chjinjo_entrypoint_4` | – | `start_cutscene(0x142, 0x84)` (`glcutDll_6`) | none | – | the dialog's callback; [D] no result |
| C10 | `func_80800C10_chjinjo` (message hook) | r/w number, bits | `RESOURCES_ACQUIRED` (0x29): `expression::start(1, C2)`, `look(65, 30)`; `RESOURCES_RELEASED` (0x2A): `expression::end`; `TOUCHED` below state 5 and `may_collect`: quick sound, state 6, `clear_activity_radius(true)` (P2-25), `set_collidable(false)`, first-time (`replace_progress_flag(0x35, 1)` clear) → `start_dialog(0xCDA, …, C9's callback, C2)`, `mark_collected(number, JINJOS)`, `set_counter(0xE1 + family, found, count)`, C15(toucher); `COLLECTIBLE_NUMBER`: number, 0x1E → bit 29; 0x7E: yaw 0 → `spawn_sparkle(0x4D6, position, 0x32)` (`func_80108A30`); `COLLECTIBLE_SPARKLES`: bit 20; 0x95: `set_text(0x643, 0xC31 + family)`. Reply 1; else 0 | none | – | the toucher from the record (as `jiggy.md` C1) |
| C11 | `func_80800EE4_chjinjo`, `func_80800F14_chjinjo`, `func_80800F80_chjinjo` | – | the kit's quick sounds at animation marks (the village variant's own row in F14; F80 not for it) | none | – | [D] `int` without a result |
| C12 | `func_80800FC4_chjinjo` | – | `start_dialog(the family's line, 0x44, …, C2)` | none | – | – |
| C13 | `func_8080102C_chjinjo` | r/w +0x74 bit 30 | pending → C5(`jinjo_family`, value), clear; 1 / 0 | none | – | K&R |
| C14 | `func_80801098_chjinjo` | w bits 19, 30, local word 4 (the toucher) | `jinjo_family`; complete = `jinjos_found == jinjo_count`; `collected_count(JINJOS) == 1` → `store_flag_value(0x6D0, family, 4)`; else complete: pending; `!progress_flag(0x43D)` → bit 19, `request_player_cutscene(toucher, 2)`; else C12 | none | – | returns the pending bit |
| C15 | `chjinjo_entrypoint_5`, `_6`; `chjinjovillagecamera1_entrypoint_0` | – | – | – | – | unit tests |
| C16 | `func_80800000_chjinjovillagecamera1` (dialog reply) | w state, `timer` | 0x1522: `end_cutscene` (`glcutDll_17`); 0x1523, 0x1524, 0x1565: `start_animation(2)`, timer 1.5 | none | – | – |
| C17 | `func_80800078_chjinjovillagecamera1` (message hook) | – | 0xB: `flag_value(0x6D0, 4)`; the village: `cutscene_to_map(map_of_family, current cutscene, 0x84)`; else the argument is the family's row (all rows 0 [A]) → `set_progress_flag(0x39E)`; reply 3. 0x49: `cutscene_step_reached(0x84)` false → 0; village: `start_shot(marker, row, 0x810)`; else `start_shot(…, 0x2830)`, first visit (`replace_progress_flag(0x43C, 1)` clear): complete → `set_progress_flag(0x43D)`, `say(0x1524)`, else `say(0x1522)`; else first thanks (0x43D): `say(0x1565 for family 0, else 0x1523)`. 0x2E: C16 with the halves of the argument | none | – | the dialog replies' ids |
| C18 | `func_808002BC_chjinjovillagecamera1` | – | the current family: `set_map_part(9, 0)`, `set_map_part(row, 1)` | none | – | K&R, no argument |
| C19 | `func_80800310_chjinjovillagecamera1` (first update) | – | C18; not the village: the family, complete; cutscene step reached: incomplete or one found → `send_to_actor_id(village Jinjo, 0x7E, 0)`; else complete → `start_fanfare(0x12)` | none | – | [D] `int` without a result |
| C20 | `func_808003C0_chjinjovillagecamera1` (update) | r/w `timer` | 2: `step_timer_or_expire` → C5(current family, 0), state 3, timer 2.5; 3: expire → `end_cutscene` | none | – | – |

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the Jinjo's local words 4 (the toucher), 5 (the loop flag) | game state | `Jinjo { toucher: i32, loop_running: bool }` (T1) |
| +0x74 bits 29, 30; +0x64 bits 16, 19, 20; +0x79 bits 7..4; +0x70 bit 3 | game state | views `faces_camera`, `award_pending`, `plays_family_cutscene`, `sparkles`, `turns_left` (R-view); bit 3 is 4a's `resources_acquired` |
| block 1 | the kit's expression | 4a's / the kit's `Expression` block (R-other) |
| `D_808012B0` (animation table), `D_80801300`/`04` (map ↔ family), `D_80801324`..`58` (sound rows), `D_80801368` (the family's character), `D_8080137C` (loop sound), `D_80801390` (the families' lines), the two descriptors; the camera's three byte tables | initialised data | `JinjoData` (T2), `FamilyCutsceneData` (T3) |
| the flags 0x653, 0x6D0 (4 bits), 0x43C, 0x43D, 0x35, 0x39E | game state in flags | stay there (`GameFlag` constants) |

## 4. Types (ids T)

T1 `Jinjo`, T2 `JinjoData { maps: Vec<(MapId, i16)>, characters: [i16;
10], lines: [TextId; 10], … }`, T3 `FamilyCutsceneData { village_shots,
house_shots, map_parts: [u8; 12] }`. `JinjoFamily(pub u8)` is not made:
families come as numbers from the registry (O2 newtype would differ from
`CollectiblesWorld`'s `u32`).

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | `chjinjo_entrypoint_5`, `_6` | `jinjo_entry`, `jinjo_info`, `village_jinjo_entry`, `village_jinjo_info` | ported |
| F2 | `chjinjo_entrypoint_0` | `family_character(data: &JinjoData, family: u32) -> i16` | ported |
| F3 | `chjinjo_entrypoint_1` | `award_family_jiggy<W: JinjoWorld>(world, family: u32, silent: bool)` | ported |
| F4 | `chjinjo_entrypoint_2` | `family_of_map<W>(world, map: Option<MapId>) -> i16` | ported |
| F5 | `chjinjo_entrypoint_3` | `map_of_family(data, family: u32) -> i32` | ported |
| F6 | `chjinjo_entrypoint_4` | `start_family_cutscene<W>(world)` (the dialog callback, 4b-4's callback type) | ported |
| F7 | C1, C4, C8, C10 | hooks `first_update`, `on_remove`, `update`, `on_message` | ported |
| F8 | C2, C11 to C14 | `character(world, actor) -> i16`, `idle_sound`, `wave_sound`, `turn_sound`, `family_dialog`, `award_if_pending(world, actor, silent) -> bool`, `after_collect(world, actor, toucher) -> bool` | ported |
| F9 | camera C16 to C20, getter | `family_cutscene::entry`, `_info`, hooks `first_update`, `update`, `on_message`; `on_dialog_reply`, `show_family_house` | ported |

`JinjoWorld`: the K3 bundle (`ActorWorld + LocalsWorld + ContentWorld +
CollectiblesWorld + ProgressWorld + CutsceneWorld + DialogWorld +
MusicWorld + UiWorld + PlayerWorld + ParticleWorld + KitAudioWorld +
ManagerWorld`).

## 6. The cut

One unit: the camera calls four of the Jinjo TU's entry points and
nothing else; both TUs are the family's return.

## 7. Idioms

`family_of_map(None)` for the original's -1 (the current map). The three
quick-sound helpers stay separate functions (each a different row and
condition).

## 8. Names (ids N)

N1 messages: 0x29 and 0x2A are 4a's `RESOURCES_ACQUIRED` and
`RESOURCES_RELEASED` (the expression starts and ends with the model);
demand on `impl Message`: 0x7E `JINJO_APPEAR` (0x95 is 4a's
`ACTIVATED`, on which the Jinjo sets its text); 0x0B `SHOT_END`, 0x49
4a group 2's `MAP_LOADED` (P1-02), 0x2E `DIALOG_ENDED`. N2
`award_family_jiggy`.

## 9. For the specification and the adapter

Adapter: local words 4 and 5; bits as listed; the dialog callback by its
address (`_chjinjo_entrypoint_4`). The village Jinjo's place in its yaw
(a whole number as a float).

## 10. Considered and rejected

R1 one kind with the village as a variant (rejected: two descriptors;
they share hooks: one set of hooks, two `ActorInfo`s, as the original).

## 11. Open questions (ids Q)

- **Q-5a5-9 (against 5-0's dialog callbacks).** `start_dialog` takes a
  function of the content as its callback (`chjinjo_entrypoint_4`); planned
  as 4b-4's callback type over the world (`fn(&mut W, …)`). Recommended: so.
  **Answered (2026-12-12, P2-02):** as planned: 4b-4's callback type
  over the world.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C6 and C7 over the nine maps and -1; C14 with 1, some and all
found. Fuzz: the update's states 1..9 and the animation marks.
