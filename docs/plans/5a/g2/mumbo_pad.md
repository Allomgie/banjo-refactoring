# Unit plan 5a-2 U5: `interactables::mumbo_pad` with its statue and three spells (`interactables::mumbo_pad::{self, statue, spells::{enlarge_platform, life_force, oxygenate}}`) (from `ch/mumbo/pad.c`, `ch/mumbo/padstatue.c`, `ch/swampplatform.c`, `ch/lifeforcespell.c`, `ch/sunlightspell.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/mumbo_pad.rs`.

## 1. Summary

`ch/mumbo/pad.c` (476 lines, 11 functions) is one kind for all seventeen
Mumbo pads: the first update finds the pad's number (`MumboPad`, 5-0 T9)
from the map (and the placement order in four maps), takes its model and
place from ROM rows, and hides a pad whose job is done. Mumbo standing on
it (`STOOD_ON_TALK`) gets the tutorial texts; the cast button, when the pad's
conditions hold, walks him onto the pad; the arrival (`PLAYER_NOTICE`)
casts: the player's interrupt 0x43, the cast text, and a message to the
pad's target kind. Four pads stay busy (marker bit 13) until their target
answers `MUMBO_PAD_FREE`.

Its satellites: `ch/mumbo/padstatue.c` (3: a statue that explodes when
shot), and three spell targets on 4d L5's `mumbo_magic`:
`swampplatform.c` (6, Enlarge), `lifeforcespell.c` (6, Life Force: an
effect actor round-2 kinds spawn and a tint they ask for),
`sunlightspell.c` (8, Oxygenate).

Planned 34 of 34: 33 as items; merged 0; split 0; deferred 0; dropped 1
(the statue's empty first update: its slot names 4a group 1's empty
hook). The life force spell's `entrypoint_2` returns its out-parameter
(O7 exception: the C writes through a pointer; the result is the tint).

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chmumbopad_entrypoint_0` | r the pad rows | – | none | the row's second halfword as `i16` | – | pads 0..16 (callers pass 0..3, 6..0xB, 0xD, 0x10; out of range is a panic) | rows ↔ `MumboPadRow` | – |
| C2 | `func_80800014` (place at the prop) | w local words 0..2 | 4d L7 `first_prop_with_id_near(the pad's search id, words 0..2)`, `prop_position` | the search's truncation (L7 F7) | – | – | the prop exists | – | **[D]** the C passes one argument to the search: the position is the register as received (the block's words 0..2, zero at the first update; §9) |
| C3 | `func_80800048` (own flag), `func_80800098` (job done) | r ids bits 8..0 | `progress_flag` of the row (−1: false); pad 12: flags 0x358 and 0x359; pad 13: `progress_counter(0x1CA, 2) ≠ 0`; others the done row | none | – | – | – | – | C3's extra argument |
| C4 | `func_80800140` (first update) | w ids bits 8..0 (the pad) | `current_map`; ids bits 31..21 in maps 0xD6, 0x112, 0x128; flag 0x376; `set_model(row.model, marker animation)`, `markers::replace_prop_flag(progress_flag(0x64D))`, C3; done → `player_within_circle(position, radius)` → `start_animation(2)`, else delete; C2; main player not Mumbo (13) → `set_alpha_and_stop_fade(0x87)` | **the scaled radius's truncation to a whole number** (O9) | – | – | maps without a pad leave the bits as they were | – | – |
| C5 | `func_8080044C` (update) | r/w behaviour bit 29 (`player_on_pad`), state | state 1: not on → `set_active(false)`, done → `start_fade_out_and_delete`, `start_animation(3)`; state 2: not on → the same two; bit 29 cleared | none | – | – | – | – | – |
| C6 | `func_80800514` (message) | r lifecycle bit 19, bit 29, marker bit 13; w marker bit 13, bit 19 | `STOOD_ON_TALK`: none set → C9; `set_active(true)` → 1; `PLAYER_NOTICE`: C8 → 1; `MUMBO_PAD_FREE` with this pad → marker bit 13 clear → 1; `DIALOG_ENDED` with text 0x11DE → `show_intro_text(0x18BD, pad, 0, 1)`, bit 19 clear → 0; others 0 | none | `DIALOG_ENDED`'s text is the argument's high halfword (the C's union) | – | – | – | – |
| C7 | `func_8080063C` (walk the player on) | – | 4c `call_to_actor(player, own marker, position, actor)` (main: the free function `state_machine::requests::call_to_actor`, no `StateMachineWorld` method; plan check 5a-2 missing item), `take_talk_button(player)` | none | – | – | – | **[D]** the fourth argument (the actor) against 4c's three (§9) | the C's result |
| C8 | `func_80800674` (cast) | w lifecycle bits 19, 20, behaviour bit 30, marker bit 13 | `send_interrupt_at(player, 0x43, words 0..2)`, `end_dialog_if(0x11DD)` twice, own flag clear → `say(own, 0x11DE, 6, position, 0)` with bit 19; bit 20 set, bit 30 clear; by pad: `send_to_actor_id(target, MUMBO_CAST or MUMBO_SPELL, argument)` and for pads 2, 9, 10, 11, 12 bit 20 clear; marker bit 13 = not bit 20 | after the sends (K5: no field read after them but the store of the marker bit, re-looked-up) | targets and arguments of the code | – | – | – | the C's result |
| C9 | `func_808008CC` (Mumbo on the pad) | w behaviour bits 29, 30 | `main_player`, `transformation_of` (13), `face_and_c_hold_frames(0)`, flags 0x9B / 0x9A with `say` (0x11DD / 0x11DC, 6), the cast button's count 1, bit 20, flag 0x9DE, the pad's conditions (flags, counters, `dialog_active`, warning texts 0x11E9, 0x11EC, 0x150C..0x150F once, flags 0x6DB, 0x6DC) → C7 | none | – | – | `player` a slot | – | – |
| C10 | `chmumbopad_entrypoint_1` | – | – | none | – | – | – | descriptor | – |
| C11 | `func_80800008_chmumbopadstatue` (message), `_entrypoint_0` | – | `SHOT`: 4d `explode(own, position, 0xC)`, `run_emitter_script(0, position, position, scale, ROM)`, `sfx::script::play_script(position, ROM)` (`bt_audio`, `func_800C4AF0`; formerly play_sound_script) → 1; others 0 | none | – | – | – | – | – |
| C12 | `func_80800000_chswampplatform` (first update) | w scale, words 0..2 (home), 4..6 (extra scale 1), word 7, lifecycle bits 19, 20 | flag 0x160 → scale 7; else `count_props_with_id_below(0x28E, ids bits 31..21) == 0` → `start_animation(0)`, scale 2 | none | – | – | – | – | – |
| C13 | `func_808000BC_chswampplatform` (update, states 0..7) | r/w timer, scale, words 4..7, bits 19, 20 | 0: inactive; 1: flag 0x9DE → `create_magic_effect(1, 0x32, spell_target(8))`, reset, tint (0x7D, zero), scale 0.65, fade in 3, `CameraWorld::main_enter_pod_with_node_camera(own, none, 10, 0x210)`, state 2, `set_target_class(2)`; 2..5: C15, `update_magic_effect`, `MagicEffect::is_finished` → held 4 / steady 4 / fade out 3, `queue_glowbo_reward` (state 4); 4: the growth from `magic_time_left` (`cos_degrees` eases), two one-shots (ROM) once each (bits 20, 19); 6: `free_magic_effect`, flags 0x9DE clear, 0x9DF, 0x160 set, `set_target_class(0)`; 7: inactive | none | – | – | – | – | – |
| C14 | `func_8080061C_chswampplatform` (draw), `func_808007A4_…` (message) | w the platforms' y and scale (all five) | flag 0x9DE and block 1 → `actors_of_id(0x28E, 5)`, `apply_magic_tint`, per platform: y = home y − height / 2, words 4..6 all ≠ 0 → `set_extra_scale` (`func_800DF500`; formerly set_model_extra_scale), scale = own, `standard_draw`; `draw_magic_effect`; else own y and draw. `MUMBO_SPELL` with 8 in state 0 → state 1, active → 1; else 1 for the message, 0 otherwise | none | – | – | – | – | – |
| C15 | `func_80800804_chswampplatform` (feed the effect) | r/w word 7 (the largest size so far) | `scaled_model_radius`, `actors_of_id(0x28E, 5)`, `model_centre`, `update_magic_sphere(size, i × step, (i + 1) × step, centre, none, none)` | **50 / count: an integer division by zero with no platform** (O9) | – | – | – | – | – |
| C16 | `chlifeforcespell_entrypoint_1` (spawn), `_0`, `func_8080000C` (first update), `func_8080028C` (draw) | w the spell's word 3 (radius, from an integer), word 4 (hold), ids bits 8..0 (the target's bone), timer 1.85, partner | `spawn_at_point(0x45C, position, 0)`; first update: `create_magic_effect(1, 0x14, spell_target(0xD))`, reset, tint (150, zero), scale 0.7, fade in 2, duration 3; draw: tint, draw | none | – | – | the spawn succeeds | the result is the spell's marker | – |
| C17 | `func_808000C8_chlifeforcespell` (update) | r partner, words 3, 4, timer, state | flag 0x9DE: `bone_position(target, bone)` → own position, `update_magic_sphere(word 3, 0, 20, origin, position, ROM rotation)`; 1: `magic_time_left == 0` → `step_timer`, `fade_in_magic_effect(1.85)` → steady (word 4), state 2, timer; 2: expired → `queue_glowbo_reward`, fade out 1.5, state 3; 3: `MagicEffect::intensity() < 0.05` → `free_magic_effect`, `send_to_marker(partner, SPELL_DONE, 0)`, `mark_marker_for_deletion(own)`, flags 0x9DF set, 0x9DE clear, return; `update_magic_effect` | none | – | – | the partner exists | – | – |
| C18 | `chlifeforcespell_entrypoint_2` (the tint) | r the spell's state, timer, block 1 | `of_marker(spell)`, flag 0x9DE and the effect → `tint_as(actor)`, `lerp_int_rgb(…, ROM colour, remap_clamped(timer, 0, 1.85, 1, 0))` in state 1, else by `MagicEffect::intensity()` → (tint, true); else `(tint_as(actor), false)` | none | – | – | the spell's marker is live | out-parameter ↔ result | – |
| C19 | `func_80800000_chsunlightspell` (first update), `func_80800048` (update, states 1..9), `func_80800404` (enter a state) | r/w scale, alpha, presentation bits 15..14, lifecycle bits 16, 19 | flag 0xE9 → delete the marker; states as the code (effect created in 3 with `spell_target(6)`, shot 0x12; held 6, steady 2 / 6 / 1.5, fade out 3; 9: free, flags 0x9DE clear, 0x9DF, 0xE9 set, `say(0x1035, 7, position, 0x10)`, `stop_loop_sound`, delete); `remap_cosine_eased`; loop sound (ROM) and its volume; `play_animation(state)` last | **the alpha's conversion (fade × 255) and the volume's (× 20000)** (O9) | – | – | – | – | – |
| C20 | `func_80800668`, `func_80800704`, `func_80800768` (draw), `func_808007CC` (message), `_entrypoint_0` | w position, rotation x, y | `sky_point(0, 4)` → `camera_position`, `pitch_and_yaw_between_points`, `set_direction_from_angles(1000)`, position = camera + that, the angles to a ROM point; `update_magic_sphere(amount, 0, 0x2E, position, none, none)`, `update_magic_effect`; draw: the effect, bit 19 → standard draw; `MUMBO_SPELL`: `leave_cube_grid`, state 2 → 1; `DIALOG_ENDED`: delete → 1 | none | – | – | – | – | – |

## 3. State

- **T1 `MumboPadSpot`** (local block): words 0..2 `cast_point: Vec3` (the
  prop's position, where the interrupt goes).
- **Pad fields (R-view):** ids bits 8..0 view `pad` (`MumboPad`);
  behaviour bit 29 `player_on_pad`, bit 30 `warned`; lifecycle bit 19
  `intro_pending`, bit 20 `cast_done`; the marker's word +0x28 bit 13 **L1 demand** (main's `MarkerPacked` has no accessor for it: plan check 5a-2 missing item): view `awaiting_target`; ids bits 31..21: main's `ActorIds::placement()`. Behaviour bit 29 has no accessor on main (missing item); bit 30 is main's `BehaviourFlags::talk_latched` (view `warned`); lifecycle bits 19, 20 are `LifecycleFlags::kind_latch_2`, `kind_latch` (PS-1's neutral accessors; provisional, D-W5-8) (views as named). Ids bits 8..0 have no accessor on main (missing item, see U1).
- **T2 `SwampPlatform`**: words 0..2 `home: Vec3`, words 4..6
  `extra_scale: Vec3`, word 7 `largest_size: f32`; bits 19, 20 views
  `shrink_sound_played`, `grow_sound_played`.
- **T3 `LifeForceSpell`**: word 3 `radius: f32`, word 4 `hold: f32`; ids
  bits 8..0 view `bone`; `partner` the target.
- **T4 `SunlightSpell`**: no block words; lifecycle bit 19 view `visible`, bit 16 (cleared in state 9; main's `LifecycleFlags::visible`), presentation bits 15..14 (main's `PresentationFlags::render_mode` / `shadow_mode`; the L1 demand is met).
- **ROM (K6):** `Content.interactables.mumbo_pad: MumboPadData {
  search_ids, rows: Vec<MumboPadRow>, own_flags, done_flags }` and the
  spells' sound, colour and point descriptors (O14 places).

## 4. Types

- **T5 `MumboPad(pub u8)`** (5-0 T9, owner here) with `MumboPadRow {
  model: u16, sprite: i16 }`.
- **T6 `MumboPadWorld`** [fixed, P2-169]: `fn spell_target(&self, pad: MumboPad) -> i16`, blanket over `ContentWorld`. Main's 4d callers already reach this function through their own service traits: `HealServices::spell_target(&mut self, pad: i32) -> i32` (`mumbo/spells/heal.rs`) and `StatueServices::spell_target` (`golden_goliath/statue.rs`), both documented as `_chmumbopad_entrypoint_0`; `bt_game` implements those two by calling this one (widening the result). The value is the magic
  effect's sprite every caller passes to `create_magic_effect` (Q-5a2-7).
- **T7 `IntRgb`** is `bt_core::math::color`'s (C18's result with the
  `bool`).
- Bundles: `MumboPadKindWorld`, `SpellWorld` (+ main's `MagicBounds` / `MagicBlocks` of `subsystems::effects::mumbo_magic`; there is no `MumboMagicWorld` on main).
- Messages (P1-01, P1-03): **module constants**
  `mumbo_pad::messages::MUMBO_CAST` (0x0A, which has no global name;
  5d-2's power huts import it, the pad being their sender) and
  `mumbo_pad::messages::MUMBO_PAD_FREE` (0xBB, argument: the pad; 5d-4's
  0xBB is its own `WIGWAM_SPELL`); **added** to stage F's `Message`: 0x4B `MUMBO_SPELL` (argument: the pad for three targets), 0x4C `SPELL_DONE` (neither is in main's catalogue yet; `heal.rs` holds 0x4B as its local `ASK_TO_CAST`: the unit adds both to `Message` and points `ASK_TO_CAST` at `MUMBO_SPELL`; `golden_goliath/statue.rs`'s private `SPELL_DONE` is the flag 0x9DF, not this message, see the flags below; names provisional, D-W5-13). Used: `STOOD_ON_TALK`, `PLAYER_NOTICE`, `DIALOG_ENDED`,
  `SHOT`.
- Flags 0x9DE and 0x9DF: `GameFlag::MUMBO_SPELL_ASKED` / `MUMBO_SPELL_DONE` (provisional, D-W5-13). On main they are `GameFlag::HEAL_SPELL_ASKED` / `HEAL_SPELL_DONE` in `mumbo/spells/heal.rs` (the Mumbo cast state sets them for every spell); this unit renames them, moves them beside the cast state (`mumbo/states/cast_spell.rs`), and points `golden_goliath/statue.rs`'s private `SPELL_CAST` / `SPELL_DONE` flags and `heal.rs` at them (formerly the working names MUMBO_SPELL_CAST / MUMBO_SPELL_DONE).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmumbopad_entrypoint_0` | `MumboPadWorld::spell_target` | pub (P2-169) | C1 | fixed |
| F2 | `func_80800014_chmumbopad` | `place_at_prop(world, actor, search_id: i32)` | private | C2 | preferred |
| F3 | `func_80800048_chmumbopad` | `own_flag_set(world, actor) -> bool` | private | C3 | preferred |
| F4 | `func_80800098_chmumbopad` | `job_done(world, actor) -> bool` | private | C3 | preferred |
| F5 | `func_80800140_chmumbopad` | `first_update` (with `pad_of_map(world, actor) -> Option<MumboPad>`) | hook | C4 | fixed |
| F6 | `func_8080044C_chmumbopad` | `update` | hook | C5 | fixed |
| F7 | `func_80800514_chmumbopad` | `on_message` | hook | C6 | fixed |
| F8 | `func_8080063C_chmumbopad` | `walk_player_on(world, actor, player)` | private | C7 | preferred |
| F9 | `func_80800674_chmumbopad` | `cast(world, actor, player)` | private | C8 | preferred |
| F10 | `func_808008CC_chmumbopad` | `on_player(world, actor, player)` | private | C9 | preferred |
| F11 | `chmumbopad_entrypoint_1` | `entry`/`info` | pub | C10 | fixed |
| F12 | `func_80800000_chmumbopadstatue` | dropped: the slot names 4a group 1's empty hook | – | – | preferred |
| F13 | `func_80800008_chmumbopadstatue`, `_entrypoint_0` | `statue::on_message`; `statue::entry`/`info` | hook; pub | C11 | fixed |
| F14 | `func_80800000_chswampplatform` | `enlarge_platform::first_update` | hook | C12 | fixed |
| F15 | `func_808000BC_chswampplatform` | `enlarge_platform::update` | hook | C13 | fixed |
| F16 | `func_8080061C_…`, `func_808007A4_…`, `_entrypoint_0` | `draw`, `on_message`; `entry`/`info` | hooks; pub | C14 | fixed |
| F17 | `func_80800804_chswampplatform` | `feed_effect(world, actor)` | private | C15 | preferred |
| F18 | `chlifeforcespell_entrypoint_1` | `life_force::spawn(world, owner: ActorIndex, position: &Vec3, radius: i32, hold: f32, bone: u16) -> MarkerId` | pub (round 2: 5c-2, 5c-4) | C16 | fixed |
| F19 | `chlifeforcespell_entrypoint_2` | `life_force::tint(world, actor: ActorIndex, spell: MarkerId) -> (IntRgb, bool)` | pub (O7 exception: out-parameter → result) | C18 | fixed |
| F20 | `chlifeforcespell_entrypoint_0`, `func_8080000C`, `func_8080028C` | `entry`/`info`, `first_update`, `draw` | pub; hooks | C16 | fixed |
| F21 | `func_808000C8_chlifeforcespell` | `update` | hook | C17 | fixed |
| F22 | `func_80800000_chsunlightspell`, `func_80800048` | `oxygenate::first_update`, `update` | hooks | C19 | fixed |
| F23 | `func_80800404_chsunlightspell` | `enter_state(world, actor, state: u32)` | private | C19 | preferred |
| F24 | `func_80800668_chsunlightspell` | `aim_from_sun(world, actor)` | private | C20 | preferred |
| F25 | `func_80800704_chsunlightspell` | `feed_effect(world, actor, size: f32)` | private | C20 | preferred |
| F26 | `func_80800768_…`, `func_808007CC_…`, `_entrypoint_0` | `draw`, `on_message`; `entry`/`info` | hooks; pub | C20 | fixed |

Counting: pad 11 (F1..F11), statue 3 (F12, F13 ×2), Enlarge 6 (F14,
F15, F16 ×3, F17), Life Force 6 (F18, F19, F20 ×3, F21), Oxygenate 8
(F22 ×2, F23, F24, F25, F26 ×3): 34.

## 6. The cut

| Module (mapping) | Functions | C lines |
|---|---|---|
| `interactables::mumbo_pad` | 11 | 477 |
| `interactables::mumbo_pad::statue` | 3 | 72 |
| `interactables::mumbo_pad::spells::enlarge_platform` | 6 | 280 |
| `interactables::mumbo_pad::spells::life_force` | 6 | 161 |
| `interactables::mumbo_pad::spells::oxygenate` | 8 | 255 |

## 7. Idioms

- **The pad's conditions (C9)** stay one `match pad` of the code's flags
  and texts (R-bodies); C8's targets are one `match` too (code literals,
  not data).
- **K5:** C8 sends to other actors; the marker bit's store after the
  sends looks the marker up again.
- **The swamp platforms' draw** writes the other platforms' y and scale
  (a draw hook with stores: kept, the order of the C).
- The spells hold the effect in data block 1 (4d L5's `mumbo_magic`):
  main's `MagicBlocks::magic_effect_mut(actor, block).is_some()` for the C's block-pointer tests (formerly the demand has_magic_effect).

## 8. Names

`MumboPad`, `MumboPadRow` (`model`, `sprite`), `MumboPadData`
(`search_ids`, `own_flags`, `done_flags`), views `pad`, `player_on_pad`,
`warned`, `intro_pending`, `cast_done`, `awaiting_target`; `place_at_prop`,
`job_done`, `walk_player_on`, `cast`, `on_player`; spells
`enlarge_platform`, `life_force`, `oxygenate` (the mapping's names).

## 9. For spec and adapter

- **Assembly checks:** C2's one-argument search (the position register),
  C7's fourth argument.
- **Oracle trials:** each pad's first update in its map (17 runs); a cast
  on pads 2 and 12 (busy until `MUMBO_PAD_FREE`); the Enlarge spell over
  its states with two platforms; Oxygenate's nine states; the life force
  tint in state 1 and 2.
- **Adapter:** block words ↔ T1..T4; the ROM rows ↔ `MumboPadData`; the
  marker's bit 13 by its word.

## 10. Considered and rejected

- **`spell_target` returning an actor id** (P2-169's wording): every
  caller passes the value as the effect's sprite.
- **C9's conditions as ROM rows:** they are code (flags, texts, counters,
  a dialog test).

## 11. Open questions

- **Q-5a2-7 (P2-169's result).** `spell_target(pad) -> i16`: the value is
  the magic effect's sprite. Options: (a) keep the name P2-169 fixed with
  this result; (b) rename to `spell_sprite`. Recommendation (a),
  provisional (round-2 callers named the method already).
  **Answered (2026-12-12, P2-15):** (a): `spell_target` keeps P2-169's
  name, with a doc line that the value is the effect's sprite.
- **Q-5a2-8 (L1 demands on stage F).** Accessors for the marker word
  +0x28 bit 13, lifecycle bit 16 (also U8's footwear), presentation bits
  15..14, ids bits 31..21 and activity bits 31..16 (U8's climb base).
  Recommendation: neutral accessors as P3-19 added the others.
  **Answered (2026-12-12, P1-17):** one neutral accessor per field, named
  by position in 4a's flag table (stage F's words); this group's kinds
  keep their private views (`awaiting_target`, `available`, the
  sunlight spell's bits, the grille's and climb base's views) over them
  (wave-4 change: work item W-3).

## 12. Checks

Read in full: the five TUs; the callers of `chmumbopad_entrypoint_0` and
of the life force's entry points 1 and 2 (aliendad, alienkids, sabreman).
L1: named, with the demands of Q-5a2-8. O7: F19. O9: C4, C15, C19.
Compiled (`cargo check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0c (`call_to_actor`), PS-1, PS-2.
- **A4 (D-W5-13).** This unit adds `Message::MUMBO_SPELL` (0x4B) and `Message::SPELL_DONE` (0x4C), renames the flags to `GameFlag::MUMBO_SPELL_ASKED` / `MUMBO_SPELL_DONE`, moves them beside the cast state and points `heal.rs` and `statue.rs` at them.
- **Extra scale (D-W5-19).** `set_extra_scale` is PS-2's `ModelRenderWorld` method (not on main before PS-2).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
