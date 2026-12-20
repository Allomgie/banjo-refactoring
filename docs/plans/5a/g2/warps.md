# Unit plan 5a-2 U7: the warp pads and the warp silos (`interactables::{warp_pad, warp_silo}`) (from `ch/warppad.c`, `ch/silo.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/warps.rs`.

## 1. Summary

Two TUs (1118 lines, 39 functions), the two warp networks of the game:

- `ch/warppad.c` (21): a world's warp pads. Stepping on a pad the first
  time activates it (its flag); on an active pad the talk button opens an
  option menu of the world's other active pads; the chosen pad's row warps
  the player (4d L8 `warp_to`) and the arrival places the player on the
  target pad. The first activation of the game holds the player for the
  explanation text (flag 0x3EE).
- `ch/silo.c` (18): Jamjars' silos of the hub. A silo opens when shot
  with Kazooie's egg (its flag); standing in the open silo lowers the
  player into it and opens a menu of the other open silos; the choice
  warps (state 10) or the cancel lifts the player out again (state 11).

Planned 39 of 39: merged 1 (the silo's copy of the hidden-map decoder
into the pad's, Q-5a2-9); split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800064_chwarppad` (pad available), `func_808000B4` (count), `func_80800380` (active), `func_808002F4` (item → pad) | r variant, local words 4, 5 | `progress_flag(0x3AB + 5·world + i)`; active: `progress_flag(0x379 + 5·world + variant − 0x32)`; count over pads 1..word 1; item → the item-th available pad, else −1 | none | – | – | pad 1..count | – | – |
| C2 | `func_808003B8_chwarppad` (enable) | – | `set_progress_flag(0x379 + …)`, `resume_fade_in`, `appear_effect(2, 3, 0.8)` | none | – | – | – | – | – |
| C3 | `func_80800124_chwarppad` (title), `func_808001F4` (options) | r local word 4 | `set_title_portrait(0x6F)`; per available pad: `set_option_text(pad + 9)`, `set_option_portrait(row.portrait)`; main player has the row's mask → `set_unselectable`, `set_option_colour` (ROM) | none | – | – | – | – | – |
| C4 | `func_80800418_chwarppad` (set state) | r/w state; r flag 0x3EE | exit 2: flag clear → `set_main_player_control_lock(0)`, count > 0 → set 0x3EE; exit 3: `destroy_option_menu`, lock 0, `set_target_classes(2)`; enter 2: flag clear → lock 1, else C2; enter 3: `create_option_menu(strings 0x185A + world)`, `suspend_or_resume_zone_music(true)`, visible `min(count, 4)` (count ≥ 5 → 4), option count, mode 0, C3's title, title cycle zero, box layout, open delay 0.1, start, lock 2, C11 (5, 1), classes 0xA; enter 4: set 0x9FE, `warp_to(hidden_map(row.map), row.exit)` | none | – | – | a state number 1..4 | – | – |
| C5 | `func_808006C0_chwarppad` (no-pad text), `func_80800ADC` (unselectable text) | r `current_level`, the main transformation | the first row matching (level, transformation), else the end row's text; ADC: the pair's text or 0 | none | – | – | – | – | the unused parameter |
| C6 | `func_80800748_chwarppad` (update) | r/w state, behaviour bit 30, lifecycle bit 19 (cleared at the end) | `clear_progress_flag(0x9FE)` first; 1: `player_sense::noticeable_player_within_cylinder(0xFA, 0xC8, −0x32)` → not active → 2; count > 0, mask not held, `talk_button(position, 0x64, 4)` → 3; else `hold_frames(0, 1) == 1`, not frozen, `can_talk_on_button(main, −1, 4)` → text (0xCF0 / 0xCEF / C5) and C11 (5, 1), `say(…, 0xF, none, 0)`; 2: flag 0x3EE clear and bit 30 clear → `say(0xCED / 0xCEE, 0xA)` → bit 30, C2, main not T-rex / Goliath → C11 (4, 1); alpha 0xFF → 1; 3: `update_option_menu` | none | – | – | – | – | – |
| C7 | `func_80800A1C_chwarppad` (message), `func_80800AB8` | w lifecycle bit 19 | `STOOD_ON_TALK`: bit 19, falls into `ACTIVATED` → 1; `DIALOG_ENDED`: C12 → 1; 0x20: C8 with (high half = item, low half = event) → 1; others 0 | none | the halves of the argument (big-endian: the first halfword is the high one) | – | – | – | AB8's two halves |
| C8 | `func_80800B34_chwarppad` (option event) | w local word 6 | `Chosen` (3): item → pad; `is_unselectable` → C5's ADC text ≠ 0 → `set_title`; else word 6 = pad, state 4; `Opened` (0): C3's options; `Cancelled` (2): `suspend_or_resume_zone_music(false)`, state 1, C12; others nothing | none | an event outside 0, 2, 3 | – | – | the event as 4d's `OptionEvent` | – |
| C9 | `func_80800C00_chwarppad` (first update) | w local words 1, 2, 4, 5 | the walk over the rows (header map −1, end −2; word 5 counts headers before the level's); `section_of`, state 1, `set_alpha_clamped(0xFF / 0x87)`, `probe_section_floor(section, true)` unless −1, classes 2; flag 0x9FE and `map_entrance() == row(variant − 0x32).exit` → `force_state(main, 1)`, `place(position + 15·scale up)`, `PartyWorld::reset_drone_walk` (`func_800F497C`; formerly begin_walk), `suspend_or_resume_zone_music(false)`, clear 0x9FE | none | the arrival row read through the pairs table's negative offset | – | – | the row as an index (§7) | – |
| C10 | `func_80800E10_chwarppad`, `func_80800000_chsilo` (hidden map) | – | two `rom_halfword` reads (the low and high half of the code each name a ROM offset; 0 high = none), the sum + 0xA0 | none | – | the u32 sum | codes of the tables | `MapId` | the word read around the halfword |
| C11 | `func_80800F34_chwarppad` (camera on), `func_80801018` (camera off) | r/w lifecycle bit 20 | on, bit clear: `yaw_to_player`, `main_enter_pod(marker, 0x1A, 0)`, `main_set_pod_camera_kind(1)`, participant box (ROM), position, rotation (the offset for shot 4, else the actor's), `place_dialog_camera_at_player`, bit 20, `reset_activity_radius(true)`; then `main_set_dialog_shot(shot, variant)`; off: bit set → `main_leave_pod(false)`, bit clear, `reset_activity_radius(false)` | none | – | – | – | – | – |
| C12 | `func_80800EF8_chwarppad` (removal) | – | `option_menu` of block 0 → `destroy_option_menu`; C11 off | none | – | – | – | – | – |
| C13 | `func_8080000C_chwarppad` (draw), `func_808011C8_chsilo` | – | `SceneWorld::current_draw_layer() == 3` → block 0's menu → `draw_option_menu`; else 4a's draw | none | – | – | – | – | – |
| C14 | `func_8080015C_chsilo` (open, not this), `func_808001A8` (count), `func_80800210` (title), `func_80800238` (options), `func_808002E8` (choice) | r ids bits 8..0; w `timer` | open: index ≠ own and `progress_flag(0x32C + i)`; count over 1..7; title portrait 0x6F; options `(i + 9, destination(i).portrait)`; choice → `timer = silo as f32` (a choice of no option leaves the timer) | none | – | – | silo 1..7 | – | – |
| C15 | `func_80800104_chsilo` (say once), `func_80800378` (throw), `func_80800398` (control mask), `func_80800420` (hold) | r/w behaviour bits 29, 30, lifecycle bit 19 | say: bit 30 clear → `say(text, flags \| 6, voice 0x6F)` → bit 30; throw: `main_player_throw_default(words 0..2)`; mask: `push_control_mask(main, 0x33)` / `pop`; hold: `send_interrupt(main, 0x8B) == 2` → bit 19, else 0; release `send_interrupt(main, 0x90)` | none | – | – | – | – | – |
| C16 | `func_808004C0_chsilo` (set state) | r/w state, words 3..6, lifecycle bit 20 | exits: 1 `reset_activity_radius(true)`; 2 set 0x32C + i, bit 20, word 3 = 5.0; 6 word 3 = 0.5; 5 destroy the menu, lock 0, classes 2; 8 C15 release; 11 `set_player_dynamic_active(main, 1)`; `play_animation(state)`; entries: 1 reset(false); 2, 6 one-shot (ROM); 4 `func_800F82D4(main, 1)`, dynamic 0, mask on, words 4..6 = player position; 5 the menu (strings 0x184F, visible ≤ 5, layout, box, delay, start, classes 0xA); 10 lock 2, one-shot; 8 `start_listed_transition(0x10)`, hold, mask, target y − 150, `PlayerWorld::main_player_move_to` (`func_800907C0`), one-shot; 11 the same without transition and sound; 9 mask off, word 5 = y − 25, move, C15 throw | none | – | – | 1..11 | – | – |
| C17 | `func_8080087C_chsilo` (activation) | w ids bits 8..0, scale, words 0..2, lifecycle bit 20 | ids = variant − 0x32, scale 1; `first_prop_with_id_near(0x309, position)` → `prop_position`, else position + 200 along yaw − 90; classes 2; open → bit 20, `replace_progress_flag(0x6BF, false)` and `player_within_cylinder(55, 500, −50)·scale` → state 8, else 1; closed → 1 | **the three scaled extents' truncations** (O9) | – | – | – | – | – |
| C18 | `func_808009E8_chsilo` (removal) | – | destroy the menu; state 10 → mask off | none | – | – | – | – | – |
| C19 | `func_80800A40_chsilo` (approach) | r/w word 3, state | `main_player_has_transformation_in(1)`, `player_within(500)`, word 3 ≤ 0: states other than 2, 3, 7: `replace_progress_flag(0x334, true)` clear → say once 0xDA6 (8); index ≠ 0 → 2; else word 3 ≤ 0 or no Banjo-Kazooie → states other than 1, 6 → 6; else word 3 −= delta | none | – | – | – | – | – |
| C20 | `func_80800B80_chsilo` (update) | r/w state, words 4..6, the timer | silo 0 nothing; 1, 6: `PlayerWorld::push_main_player_out_of_sphere(30, 60)·scale`, C19, 6: stopped → 1; 2: push, stopped → 3; 3: cylinder (55, 45, −50)·scale and `main_player_can_talk(1, 0)` → count > 0 → hold → 4; else say once 0xDA8, throw, 7; otherwise C19; 4: words 4, 6 approach the position (0.2); word 5 below y − 150 → one-shot, 5; else word 5 −= 300·delta, move, loop sound; 5: `update_option_menu`; 11: rise to y, then mask off, release, one-shot, throw, 7; 10: stopped → set 0x6BF, `set_listed_warp_transition(1, 0x11)`, `warp_to(destination(timer).map, destination(timer).exit)`; 8: `has_passed(0.4)` → 9; 9: not within 150·scale → 3; 7: not in the cylinder (55, 500, −50)·scale → 3; then transformation 0x10000 within 60·scale → `PlayerWorld::main_player_send_interrupt(0x1F)` (`func_800904C8`) | **the scaled extents' truncations; the timer's truncation** (O9) | – | – | – | – | – |
| C21 | `func_80801080_chsilo` (message) | w behaviour bit 30 | `SHOT`: index ≠ 0 → 2; `PRE_DRAW`: `standard_pre_draw`, `set_part_selector(3, bit 20 ? 2 : 1)` (`func_800DF744`; formerly set_model_part) → 1; `ACTIVATED`: C17 → 1; 0x20: event 3 → C14 choice, 10; 0 → options; 2 → 11; `DIALOG_ENDED`: clear bit 30; others 0 | none | as C7 | – | – | as C8 | – |
| C22 | `chwarppad_entrypoint_0`, `chsilo_entrypoint_0` | – | – | none | – | – | – | descriptors | – |

## 3. State

- **T1 `WarpPad`** (local block): word 1 `pad_count`, word 2 `section`
  (−1 none), word 4 `first_row` (the level's header row), word 5 `world`
  (the header's number), word 6 `chosen` (a pad); words 0, 3 unused.
- **T2 `WarpSilo`** (local block): words 0..2 `jump_target`, word 3
  `cooldown`, words 4..6 `player_target`.
- **Views (R-view):** `pad_number` (variant − 0x32); `silo_index` (ids
  bits 8..0, P3-19's neutral accessor); `chosen_silo` (stage F `timer`,
  as the original keeps it, a float); behaviour bits 29 `mask_pushed`, 30
  `said`; lifecycle bits 19 `holding` / `player_on`, 20 `camera_on`
  (pad) / `open` (silo). L1: every bit and word above is named; words 0
  and 3 of T1 are `unused_*`.

## 4. Types

- **T3 `WarpPadRow { map_code: i32, exit: u8, portrait: u8, mask:
  TransformationMask }`** and **`WarpPadData { rows, no_pad_texts:
  Vec<NoPadText>, unselectable_texts: Vec<(TransformationId, u8)>,
  participant_box: [f32; 3], colour: OptionColourRef }`** (K6, O14: a
  header row has `map_code` −1 and the level in `exit`, the end row −2).
- **T4 `NoPadText { text: i16, level: u8, transformation: u8 }`**.
- **T5 `SiloDestination { exit: i16, portrait: i16, map_code: u32 }`** and
  **`WarpSiloData { destinations: Vec<SiloDestination>, sounds }`**
  (indexed by silo; §7).
- **T6 `OptionCall { item: i16, event: OptionEvent }`**: the decode of
  message 0x20's argument (shared by both kinds).
- Bundles: `WarpsWorld` (K3) over main's `ActorWorld + ProgressWorld + PlayerWorld + PartyWorld + StateMachineWorld + UiWorld + PodWorld + TransitWorld + ManagerWorld + SceneWorld + CameraWorld + MusicWorld + TalkWorld` and the option menu's free functions of `subsystems::ui::option_menu` (`OptionMenuBounds`).
- Messages: `STOOD_ON_TALK`, `ACTIVATED`, `DIALOG_ENDED`, `SHOT`, `PRE_DRAW`;
  0x20 `OPTION_EVENT` (4d L4's; argument: item in the high half, event
  in the low half; 4d L4 `message_option_owner` sends it; P1-03).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chwarppad_entrypoint_0` | `warp_pad::entry`/`info` | pub | C22 | fixed |
| F2 | `func_8080000C_chwarppad` | `warp_pad::draw` | draw hook | C13 | fixed |
| F3 | `func_80800064_chwarppad` | `pad_available(world, actor, pad)` | private | C1 | preferred |
| F4 | `func_808000B4_chwarppad` | `available_count(world, actor) -> i32` | private | C1 | preferred |
| F5 | `func_80800124_chwarppad` | `set_menu_title(world, actor)` | private | C3 | preferred |
| F6 | `func_808001F4_chwarppad` | `fill_options(world, actor)` | private | C3 | preferred |
| F7 | `func_808002F4_chwarppad` | `pad_of_item(world, actor, item) -> Option<u8>` | private | C1 | preferred |
| F8 | `func_80800380_chwarppad` | `is_active(world, actor) -> bool` | private | C1 | preferred |
| F9 | `func_808003B8_chwarppad` | `activate(world, actor)` | private | C2 | preferred |
| F10 | `func_80800418_chwarppad` | `set_state(world, actor, state: u32)` | private | C4 | preferred |
| F11 | `func_808006C0_chwarppad` | `no_pad_text(world) -> i16` | private | C5 | preferred |
| F12 | `func_80800748_chwarppad` | `warp_pad::update` | hook | C6 | fixed |
| F13 | `func_80800A1C_chwarppad` | `warp_pad::on_message` | message hook | C7 | fixed |
| F14 | `func_80800AB8_chwarppad` | `on_dialog_ended(world, actor)` | private | C7 | preferred |
| F15 | `func_80800ADC_chwarppad` | `unselectable_text(world) -> u8` | private | C5 | preferred |
| F16 | `func_80800B34_chwarppad` | `on_option(world, actor, call: OptionCall)` | private | C8 | preferred |
| F17 | `func_80800C00_chwarppad` | `warp_pad::first_update` | hook | C9 | fixed |
| F18 | `func_80800E10_chwarppad` | merged: 4d L8's `world::transit::hidden_map(world, code) -> MapId` (P2-31; wave-4 change: work item W-14) | – | C10 | fixed |
| F19 | `func_80800EF8_chwarppad` | `warp_pad::on_removal` | hook | C12 | fixed |
| F20 | `func_80800F34_chwarppad` | `camera_on(world, actor, shot, variant)` | private | C11 | preferred |
| F21 | `func_80801018_chwarppad` | `camera_off(world, actor)` | private | C11 | preferred |
| F22 | `func_80800000_chsilo` | merged: `world::transit::hidden_map` (the same body as F18) | – | C10 | fixed |
| F23 | `func_80800104_chsilo` | `say_once(world, actor, text, flags)` | private | C15 | preferred |
| F24 | `func_8080015C_chsilo` | `is_open_elsewhere(world, actor, silo) -> bool` | private | C14 | preferred |
| F25 | `func_808001A8_chsilo` | `open_count(world, actor) -> i32` | private | C14 | preferred |
| F26 | `func_80800210_chsilo` | `set_menu_title(world, actor)` | private | C14 | preferred |
| F27 | `func_80800238_chsilo` | `fill_options(world, actor)` | private | C14 | preferred |
| F28 | `func_808002E8_chsilo` | `choose(world, actor, item)` | private | C14 | preferred |
| F29 | `func_80800378_chsilo` | `throw_out(world, actor)` | private | C15 | preferred |
| F30 | `func_80800398_chsilo` | `set_control_mask(world, actor, on)` | private | C15 | preferred |
| F31 | `func_80800420_chsilo` | `hold_player(world, actor, on) -> bool` | private | C15 | preferred |
| F32 | `func_808004C0_chsilo` | `set_state(world, actor, state: u32)` | private | C16 | preferred |
| F33 | `func_8080087C_chsilo` | `on_activated(world, actor)` | private | C17 | preferred |
| F34 | `func_808009E8_chsilo` | `warp_silo::on_removal` | hook | C18 | fixed |
| F35 | `func_80800A40_chsilo` | `approach(world, actor)` | private | C19 | preferred |
| F36 | `func_80800B80_chsilo` | `warp_silo::update` | hook | C20 | fixed |
| F37 | `func_80801080_chsilo` | `warp_silo::on_message` | message hook | C21 | fixed |
| F38 | `func_808011C8_chsilo` | `warp_silo::draw` | draw hook | C13 | fixed |
| F39 | `chsilo_entrypoint_0` | `warp_silo::entry`/`info` | pub | C22 | fixed |

Shared: `OptionCall::of(argument)` (T6, NEW, both C7 and C21). F18 and
F22 are one function with 4d L8's `chuffy::station_map` (O7: the same
body), `world::transit::hidden_map` (P2-31). Counting: 21 + 18 = 39.

## 6. The cut

| Module (mapping) | Functions | C lines |
|---|---|---|
| `interactables::warp_pad` | 21 (with `hidden_map`, which lives in `world::transit`) | 530 |
| `interactables::warp_silo` | 18 | 588 |

`OptionCall` lives in the parent `interactables::warps` file
(`warps.rs`), both kinds use it; `hidden_map` is `world::transit::hidden_map` (P2-31, work item W-14). **Not on main** (plan check 5a-2): main has only `world::transit::chuffy::station_map<W: StationServices>` with a private ROM-halfword helper over `StationServices::rom_word`; W-14 factors the decode out into `world::transit::hidden_map(world, code) -> MapId` (about 20 lines) before this unit, and `station_map` calls it.

## 7. Idioms

- **The tables as rows:** the warp pad reads its arrival row through a
  negative offset from the pairs table; the port indexes `rows[first_row
  + pad_number]`. The silo's two views of one table (the map code of the
  row before, the exit and portrait of the silo's own row) become one
  `SiloDestination` per silo; the adapter builds it from the original
  layout (silo i: the exit and portrait of row i, the map code of row
  i − 1; silo 7's exit comes from the word after the declared rows). The
  behaviour is unchanged; the index mismatch is gone from the code.
- **The option event** is decoded once (`OptionCall::of`); the event is
  4d L4's `OptionEvent` (0 `Opened`, 2 `Cancelled`, 3 `Chosen`); other
  values fall through as in the C.
- **The chosen silo stays in the timer** (a float, truncated at the
  warp) so the save-state shape matches; the view `chosen_silo` names it.
- **Set-state functions** keep their exit-then-entry switch (5-0 K5's
  state pattern).
- **`set_main_player_control_lock(0, 1, 2)`** (`func_80090708`) as
  in the other units.

## 8. Names

`warp_pad` (`WarpPad`: `pad_count`, `section`, `first_row`, `world`,
`chosen`; `pad_available`, `available_count`, `pad_of_item`, `is_active`,
`activate`, `no_pad_text`, `unselectable_text`, `on_option`,
`camera_on`, `camera_off`); `warp_silo` (`WarpSilo`: `jump_target`,
`cooldown`, `player_target`; `is_open_elsewhere`, `open_count`, `choose`,
`throw_out`, `set_control_mask`, `hold_player`, `on_activated`,
`approach`); `hidden_map`, `OptionCall`, `SiloDestination`,
`WarpPadRow`, `NoPadText`; message `OPTION_EVENT`.

## 9. For spec and adapter

- **Assembly checks:** the halves of message 0x20's argument (C7, C21:
  the first halfword is the high one); C17's and C20's truncations; C9's
  arrival row.
- **Oracle trials:** a first warp pad of the game (flag 0x3EE clear);
  warping between two pads with an unselectable target (the main player
  lacks the mask); a silo opened by an egg, entered, a silo chosen; the
  cancel; the arrival at the target silo (state 8 → 9 → 3).
- **Adapter:** T1 / T2 words; the timer as `chosen_silo`; `WarpSiloData`
  from the table's layout (§7); the warp pad rows as they are.

## 10. Considered and rejected

- **The silo's tables as the original two overlapping views:** the code
  then keeps a `−1` and a word-after-the-table read; one row per silo
  states the same data.
- **The chosen silo in the local block:** the C keeps it in the timer;
  the adapter and save shape stay simpler with the view.
- **One option-menu helper for both kinds:** the pad's options carry
  masks and colours, the silo's none; only the decode is shared.

## 11. Open questions

- **Q-5a2-9** (`hidden_map`): the two TUs here and 4d L8's
  `chuffy::station_map` (`func_8080000C_chuffy`) decode the same way.
  Options: (a) one function in a lower crate (`world::transit` next to
  `warp_to`), all three call it; (b) one copy per group (here and 4d's).
  Recommendation (a); provisional: `warps::hidden_map` here, `pub(crate)`.
  **Answered (2026-12-12, P2-31):** (a): one function
  `world::transit::hidden_map` in 4d L8, called by both kinds here and by
  4d's Chuffy (wave-4 change: work item W-14).
- Q-5a2-5 (0x20 `OPTION_EVENT`): in `switch_sets.md`.
  **Answered (2026-12-12, P1-03):** 0x20 is 4d L4's `OPTION_EVENT`.

## 12. Checks

Read in full: both TUs; 4d L4's `option_menu.rs` declarations (the
event order); 4d L8 `chuffy.rs` F1 and `goto.rs`. L1: named (T1, T2
words, behaviour bits 29, 30, lifecycle bits 19, 20, ids bits 8..0, the
timer). O7: F18/F22. O9: C17, C20. Compiled (`cargo check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-1.
- **W-14 (D-W5-30).** This unit factors `world::transit::hidden_map` out of `chuffy::station_map` as its first task.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
