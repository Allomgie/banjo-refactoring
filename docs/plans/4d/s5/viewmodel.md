# Plan: `player::states::first_person::viewmodel` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

Group S5, unit 6 of 6. Progress note, group decisions and group questions:
`first_person.md`. Declarations: `workers/p4d/s5/src/first_person/viewmodel.rs`.

## 1. Summary

The blaster as the player sees it: the second animation controller of the
player (4c-5's `secondary`) plays the view model's animations and its
scripts (steps with hold and timed flags); the arms and the view model get
bone tweaks per character from the cursor's angles, the pitch, the sway
and the bob; a fade and a floor-light tint colour the model; the form's
models are swapped in on raising and restored on leaving; the overlay
draws the arms in the player's own pane. Three interface methods (E0, E1,
E37). 56 functions, 855 lines of C (plus 0 asm-only).

## 2. Contract (ids C) [fixed]

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | E0 (appearance), E1 (appearance), E37 (lifecycle), `func_80809C30` | r `view_offset[0..2]`, view data; E1 `posing` | view data, F37 (tint), `controller`, `secondary`, `evaluate`, `current_pose`, `set_bone_matrix_variant`, split-screen `current`, `player_pane`, `draw_mode_is(2)`, `secondary_shown`, `view_mode`, `draw_first_person_arms` | none | – | none | E1 `which`: 0 or 1 (appearance's two literals; others do nothing) | E0: O6, two vectors returned | – |
| C2 | `_0190`, `_01D0`, `_01FC`, `_0228`, `_0264`, `_0290`, `_02CC`, `_0340`, `_03B4`, `_0424`, `_0488` | w `posing`, `expected_velocity`, `follow_pitch`; the secondary controller | AnimationController `reset`, `set_animation_id`, `set_duration`, `set_start`, `set_playback`, `set_smooth`, `start`, `playback`; `play_loop` with `timer` | none | `_0290`: the duration word in `$a2` as the float's bits [D] | none | playback: 1, 2, 3 (literals) | `_01FC`, `_0228` call `secondary` without an argument: `$a0` the player [D] | – |
| C3 | `_04F8`, `_053C`, `_056C`, `_06DC`, `_0830` | rw `expected_velocity`, `smoothed_velocity`, `sway`, `bob` | `unclamped_delta`, 4c-4 `func_8009B4D0`, vec3 ops, `set_horizontal_direction`, `speed_fraction`, `turn_ratio`, the cosine of the angle, `sqrtf`, `clamp`, angle wrap, sine | `sqrtf(1 - c²)` when the cosine leaves [-1, 1] by rounding (invalid operation) [D]; `1 / delta` with delta 0 (division by zero: ∞, VERIFICATION §3) | – | none | – | `_056C`'s second parameter is dead (overwritten first): dropped | – |
| C4 | `_0858`, `_0864`, `_0888`, `_08B0`, `_0900` | rw `posing`, `fade_kind`, `fade_strength`, `view_offset[0..4]` | fade rows (ROM) | none | – | none | fade kind 0, 1 (two literals; the table has two rows) | – | – |
| C5 | `_0978`, `_0A18`, `_0B44`, `_0C88`, `_0D18`, `_0F14` | r `cursor_angles`, `sway`, `bob`; w `view_offset[0..2]` | `secondary_bone_overrides`, bone overrides `reset`, `set_weight`, `add` (bone ids: code literals and view-data bytes) | none | – | none | character 1 to 6 (dispatch; others: no tweak) | – | – |
| C6 | `_1000` (over 80 lines) | rw `follow_pitch`; r `pitch`, `cursor_angles`, `character` | `model_bone_overrides`, bone overrides, `relative_angle`, `relative_speed`, `remap`, `approach_angle`, angle wrap | none | – | none | memory `character` 0 to 5 (switch; others none) | – | – |
| C7 | `_2AA8`, `_24DC`, `_2508`, `_5380` | ROM rows | `vi_frames` (read by the caller, O7), angle wrap, `clamp_range`, `move_toward` | none | `_2AA8`: a table word stored into a halfword (low half) | none | `_2AA8` character 0 reads before both tables: G-2 (panic) | – | – |
| C8 | `_78F4`, `_7A70`, `_7DD4`, `_7EEC`, `_7F24` | rw `character` (-1: restored) | `in_multiplayer`, `is_dragon_kazooie`, `pane(slot)`, model setters (`set_model`, `set_tint_asset`, `set_scale`, `add_secondary`, `set_draw_mode`, `set_secondary_model`, `set_secondary_tint_asset`, `set_secondary_scale`, `set_secondary_shown`, `set_shown`, `set_shown_in_own_view`, `remove_secondary`), `HitSpheres` radius, `form_model`, `set_casts_shadow`, `first_person_by_interrupt`, `set_first_person_by_interrupt`, 4c-4 `func_8009B4FC`, C2, `reset_view_state`, `reset_velocity_smoothing` | none | `_7DD4`: the scale word passed as float bits [D] | none | – | `_7DD4` calls `first_person_by_interrupt` without an argument [D] | – |
| C9 | `_7F9C`, `_7FBC`, `_800C`, `_8084`, `_80A4`, `_80B4`, `_8100`, `_8148`, `_84AC`, `_853C`, `_85A8` | rw `tint`, `tint_alpha` | `set_tint_enabled`, `set_tint`, `position`, `floor_flags`, `floor_vertices`, `floor_colours`, `int_rgb_equal`, `int_to_float`, vec3 ops, `length` | `_85A8`: float → integer of a NaN channel (invalid operation) [D] | `_800C`: `(3c + t) >> 2` on `i16`, inputs 0..255: no wrap | none | colour channels clamped to 0..255 before the conversion | `_7F9C` calls `_7FBC` without an argument [D] | – |
| C10 | `_8B8C`, `_8C48`, `_8CAC`, `_8D80` | scratch +0x15C, +0x160, +0x16C (views below) | script rows, C2, `cursor_aim`, `play_loop_smooth`, `evaluate` | none | – | `_8CAC`: the index `+= 1` (`u32`, wrapping) | script steps: ROM (a step 0 ends) | – | – |

## 3. State

Memory: `character`, `view_offset`, `posing`, `expected_velocity`,
`smoothed_velocity`, `sway`, `bob`, `tint`, `tint_alpha`, `fade_kind`,
`fade_strength`, `cursor_angles` (read), `pitch` (read), `follow_pitch`.
Scratch views [fixed, 4d §4.1]: `script_phase_mut` (+0x15C: 0 hold, 1
timed, 2 playing), `script_index_mut` (+0x160), `script_timer_mut`
(+0x16C). The idle state (0xCA) and the walk state own them while the
script runs.

## 4. Types (ids T)

- **T1 `ViewModelTables`** [fixed ROM content, D-11]: fade rows,
  scripts (`Option`: character 0's entry is null), idle loops, models.
- **T2 `ScriptStep`**, **T3 `IdleLoop`**, **T4 `ModelPair`** [preferred]:
  the rows, O14 for the references.
- `playback` is `bt_render`'s existing `PlaybackType` (the controller's
  byte at +0x1A; the literals 1, 2, 3 are `Once`, `Loop`, `Stopped`)
  [fixed, existing type].

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `bsfirstp_entrypoint_0` | `view_model_placement` | ported, O6 | C1 | fixed |
| F2 | `bsfirstp_entrypoint_1` | `evaluate_animation` | ported | C1 | fixed |
| F3 | `bsfirstp_entrypoint_37` | `draw_first_person_overlay` | ported | C1 | fixed |
| F4 | `func_80809C30_bsfirstp` | `draw_arms` | ported | C1 | preferred |
| F5 | `func_80800190_bsfirstp` | `reset_view_model_motion` | ported | C2 | preferred |
| F6 | `func_808001D0_bsfirstp` | `stop_view_model_script` | ported | C2 | preferred |
| F7 | `func_808001FC_bsfirstp` | `hold_view_model_animation` | ported | C2 | preferred |
| F8 | `func_80800228_bsfirstp` | `view_model_animation_held -> bool` | ported (O13) | C2 | preferred |
| F9 | `func_80800264_bsfirstp` | `set_view_model_timer` | ported | C2 | preferred |
| F10 | `func_80800290_bsfirstp` | `play_loop_at_current_time` | ported | C2 | preferred |
| F11 | `func_808002CC`, `_0340`, `_03B4`, `_0424`, `_0488` | `play_view_model_animation(animation, duration, start, smooth_off, playback)` | merged (5 → 1: same setter order, steps optional) | C2 | preferred |
| F12 | `func_808004F8_bsfirstp` | `update_expected_velocity` | ported | C3 | preferred |
| F13 | `func_8080053C_bsfirstp` | `reset_velocity_smoothing` | ported | C3 | preferred |
| F14 | `func_8080056C_bsfirstp` | `update_sway` | ported (dead parameter dropped) | C3 | preferred |
| F15 | `func_808006DC_bsfirstp` | `update_bob` | ported | C3 | preferred |
| F16 | `func_80800830_bsfirstp` | `update_view_model_motion` | ported | C3 | preferred |
| F17 | `func_80800858_bsfirstp` | `set_posing(bool)` | ported | C4 | preferred |
| F18 | `func_80800864_bsfirstp` | `is_posing -> bool` | ported | C4 | preferred |
| F19 | `func_80800888_bsfirstp` | `start_fade(kind)` | ported | C4 | preferred |
| F20 | `func_808008B0_bsfirstp` | `step_fade -> bool` | ported | C4 | preferred |
| F21 | `func_80800900_bsfirstp` | `set_fade_strength -> bool` | ported | C4 | preferred |
| F22 | `func_80800978_bsfirstp` | `aim_split -> ([f32;2], [f32;2])` | ported, O6 | C5 | preferred |
| F23 to F26 | `func_80800A18`, `_0B44`, `_0C88`, `_0D18` | `pose_view_model_1_6`, `_4`, `_5`, `_2_3` | ported (by character) | C5 | preferred |
| F27 | `func_80800F14_bsfirstp` | `pose_view_model` | ported | C5 | preferred |
| F28 | `func_80801000_bsfirstp` | `pose_arms` + helpers `arms_angles`, `pose_arms_1_5`, `_4`, `_2_3`, `_0` | split (89 lines: by character branch) | C6 | preferred |
| F29 | `func_80805380_bsfirstp` | `approach_angle(…, steps) -> f32` | ported, O6 | C7 | preferred |
| F30 | `func_808024DC_bsfirstp` | `FirstPersonTables::script` | ported (O14) | C7 | preferred |
| F31 | `func_80802508_bsfirstp` | `FirstPersonTables::idle_loop` | ported | C7 | preferred |
| F32 | `func_80802AA8_bsfirstp` | `FirstPersonTables::form_models` | ported, O6 | C7 | preferred |
| F33 | `func_808078F4_bsfirstp` | `raise_view_model` | ported | C8 | preferred |
| F34 | `func_80807A70_bsfirstp` | `restore_player_model` | ported | C8 | preferred |
| F35 | `func_80807DD4_bsfirstp` | `switch_view_model` | ported | C8 | preferred |
| F36 | `func_80807EEC_bsfirstp`, `_7F24` | `enter_view_by_interrupt`, `leave_view_by_interrupt` | ported | C8 | preferred |
| F37 | `func_8080800C_bsfirstp` | `update_tint` | ported | C9 | preferred |
| F38 | `func_80807F9C`, `_7FBC` | `init_tint` | merged (wrapper) | C9 | preferred |
| F39 | `func_80808084`, `_80A4`, `_80B4` | `disable_tint`, `set_tint_alpha`, `apply_tint` | ported | C9 | preferred |
| F40 | `func_80808100`, `_8148` | `floor_tint -> [i16;3]`, `floor_light -> [f32;3]` | ported, O6 | C9 | preferred |
| F41 | `func_808084AC`, `_853C`, `_85A8` | `desaturate`, `brighten`, `to_tint` | ported, O6 (values in, values out) | C9 | preferred |
| F42 | `func_80808B8C`, `_8C48`, `_8CAC`, `_8D80` | `update_view_model_script`, `start_…`, `step_…(smooth)`, `play_idle_loop` | ported | C10 | preferred |

56 originals: 56 planned; merged 7 into 2 (F11, F38); split 1 (F28);
deferred 0; dropped 0.

## 6. The cut

One file `viewmodel.rs`. Over 80 lines only `func_80801000` (F28).
`func_80808148` (77 lines) stays one function: one floor triangle, one
interpolation.

## 7. Idioms

- The play helpers' merge keeps each original's setter sequence: the
  optional steps are the smooth-off call and the start; F11's order is
  the one all five share (O7).
- Two writers of `view_offset` (F27 writes [0] and [1] from the bob;
  F21 writes all four from the fade row): one field, written in place,
  no mode (Q-4dS5-10).
- The floor colour reads the floor triangle's three vertex colours as
  `IntRgb` (bt_core) and the vertices; the integer equality short-cut
  comes first (O7).

## 8. Names (ids N)

N1 view model (the blaster's model, the secondary model); N2 arms (the
player's model in first person); N3 script (the step list per
character); N4 sway, bob; N5 fade (the hit flash); N6 tint (the floor
light).

## 9. For the specification and the adapter

The tables are ROM content: tests read them from the developer's ROM.
The [D] items: C2's and C8's argumentless calls (`$a0` the player),
`_0290`'s and `_7DD4`'s float words, C9's NaN conversion.

## 10. Considered and rejected

- Five play helpers kept apart: the merge reads naturally and keeps the
  order (rejected: duplication).
- A struct per character's bone tweak table: the bone ids are code
  literals (R-1.10); only the view data's two bytes are ROM.
- `playback: i32`: the controller already has `PlaybackType` (rejected:
  a raw value where a type exists).

## 11. Open questions

- **Q-4dS5-10** (group, `first_person.md`).
  **Answered (2026-11-18, P2-151):** one field.

## 12. Checks

- [x] Every original planned once (group alias check).
- [x] O6 results returned; no O6/O7 exception.
- [x] Bone ids and literals are code; the rows are ROM (no values here).
- [x] Declarations compile.
- [ ] Not checked: the [D] items in the assembly (porter).
