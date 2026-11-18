# Plan: the intro's cutscene character (group 4d L2, unit 4)

From `ch/intro/char.c` (23 functions, 1,343 lines). Module
`subsystems::cutscene::intro::character` (crate `bt_game_core`). The
group's section and the progress note: `director.md`.

## 1. Summary

One data-driven actor kind plays the characters of the story cutscenes
(intro, drill, Jingaling, Bottles and others). A ROM table of 32-byte
rows, chosen by the actor's instance number, gives the model and its
animation, the cue character (unit 3), the expression set, three flag
words (the kit's, the draw's, the character's options), a fade colour, a
draw value and the shadow's size. The set-up applies the row: the kit,
the fade, the collision classes, the lighting options, the expression
(a face with eyes and mouth, optionally a second face), captions from a
text bank, the tread state, flag 0xD.

Each frame the character follows its path, runs the treads (a texture
scroll of two vertex groups by the distance moved, and two tread props
placed at bone points), registers its own cues when the animation
changes (88 animations: sound cues, step messages, delays, from code
literals and ROM time arrays), runs its event list and the slots' list
(unit 2), blinks, updates the expression (looking at the camera if the
row says so), keeps the fade's visibility bit and draws a shadow. Its
messages handle the model points, the wheels' mesh offsets, the draw's
preparation, the footsteps and the spawn of the tread props. The draw is
either a billboard sprite or the model, with captions on top.

Shape: the kind's getter and hooks (5-0); block 2 is T26
`IntroCharacterState`; the cue switch is a `CueScript` table (unit 3's
T17), run by unit 3's interpreter through `CutsceneWorld::run_cue_script`
(NEW, unit 3).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The row"
is the character row of the instance number (behaviour bits 15..7, 4a
g3's `instance_number()`): **a G panic outside 50 to 136**
("intro character row outside the table"; the number is placement data;
Q-4dL2-12). "Block 2" is T26 (R-block slot 2; 0x10C bytes). "The
marker" is the actor's marker (+0).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C76 | `func_80800000_chintrochar`; C80 | the row's expression, options; w block 2's expression | `suexpression` 7 (actor, 1, expression); option 0x40000: `suexpression` 12 (block 1, 160, 120); option 0x2000: `suexpression` 3 (0x7B → three counts), a movable handle of their sum, its object, `suexpression` 6, 5 | none | – | none | each option | the handle ↔ `Some` | the handle's number |
| C77 | `func_808000FC_chintrochar` [D: K&R, called without the actor; it passes through, Q-4dL2-9]; C80 | the row's kit and draw flags (bits 29..0); the actor's bits | kit 0x400: the kit's init (`subaddieDll` 0); draw 0x800000: the actor bit `BitS148.b6`; kit 0x800000: `BitS113.b5`; kit 8: `BitS112.b0`; draw 0x10: `BitS123.b1`, the fade colour (`subaddiefade` 11); kit 0x20000, 0x400000: `set_target_class(2, 3)`; kit 0x100: byte +0x77's low nibble 1; `set_lighting_options(kit, draw, none)`; the target class again (2, 3 or 0); kit 0x800: `set_prop_flag` | none | – | none | each bit | – | the bits 31, 30 (masked before the tests: the tests of 0x80800000 and 0x80000010 see only 0x800000 and 0x10) |
| C78 | `func_808002FC_chintrochar`; C91 (message 0x29) | the row's kit flags; w the marker's point buffer, sound handle | kit 0x40: the point buffer (`func_800DBFF8`); 0x1000: the follower (`func_80105DFC`); 0x20: the marker's sound handle (`func_800AE020`) | none | the handle `as u16` | none | each | – | – |
| C79 | `func_80800398_chintrochar`; C80 | w block 2's captions | text bank 0x186C opened; instance 62: lines 0, 1; 53: lines 2, 4, 5 (copied with `strcpy`'s port); closed | none | – | none | 62, 53, other | the strings by id | – |
| C80 | `func_80800484_chintrochar`; C81 | the row | C77; `set_model(model, animation)`; option 0x40: C76; 0x1000: C79; 0x10000: C93; 0x80000: `set_progress_flag(0xD)` | none | – | none | each | – | – |
| C81 | `func_80800540_chintrochar`; first update | w lifecycle bit 19, block 2 | bit 19 := 1; `init_anim_sequence(the row's cue character)` (unit 2, NEW); block 2 allocated; its list new (unit 2's `AnimSequence::new`); last 0; C80; `set_delete_at_end(1)` (4b paths); blink A: option 1 → `chblink` 1(0) else none; blink B: 0x400 → 1(1), 0x4000 → 1(2), else none; `func_80108B04(0)` | none | – | none | each | – | – |
| C82 | `func_80800648_chintrochar`; on remove | block 2, the marker's sound handle | kit 0x20 and a handle: freed (`func_800ADFE0`), 0; `free_anim_sequence` (unit 2); the list freed if set; the blinks freed if set (`chblink` 3); the expression freed if set | none | – | none | each | – | – |
| C83 | `func_8080071C_chintrochar`; C86 | block 2's list | the list cleared; the animation's script (88 cases; none for others) run in order: pushes of step messages (unit 3's C64), sound cues (C72), delays (`set_anim_event_delay`) | none | – | none | each case; other | ROM arrays by symbol | – |
| C84 | `func_80803388_chintrochar`; C85 | w block 2's step surface | a ray from 100 above to 100 below the position (`func_800C6A7C`); hit: the surface's kind (`func_800C84B0`) | none | – | none | hit and not | – | – |
| C85 | `func_80803418_chintrochar`; C91 (0x5A) | block 2 | C84; `step_sound_for(surface, foot ≠ 0)` (L5); found: the sound settings (pitch, volume, sound), the positional play (`func_8010D930(2, ids bit 0, position, ROM settings)`) | none | – | none | found and not | – | – |
| C86 | `func_808034C4_chintrochar`; update | block 2, the row | the path's follow (`func_8010588C`); option 0x100: rotation x := 0; 0x10000: C95; 0x20000: C94 for both treads with their actor; the animation changed: last := it, C83; `run_anim_sequence(list, actor)` (unit 2: **no controller test**, the G panic of unit 2's C50); blinks updated; `update_anim_sequence` (unit 2); 0x80000: `set_anim_slot(marker, 0xD, progress_flag(0xD))`; 0x40: the expression's update (looking at the main player's camera with 0x40000); the second expression's update; lifecycle bit 16 := bit 19 if the fade is visible, else 0; shadow size > 0: the shadow | **the tread actor** of a `None` marker (G panic "intro character tread before its spawn", Q-4dL2-12) | – | none | each option; changed and not; fade both | – | – |
| C87 | `func_8080374C_chintrochar`; C91 (0x9C) | block 2's wheel angles | the second expression's message; option 0x20000 and the model's section 6: three mesh offsets per wheel (`func_800E0AFC`, ROM index pairs) | none | – | none | each | – | – |
| C88 | `func_80803888_chintrochar` [D: K&R]; C91 (0x1F) | the row | `func_80103D48`; `apply_anim_slots` (unit 2); blinks' draw; `func_801015D0`; the second expression's draw; the light mode (0x10 → 2, 8 → 0, 0x20 → 3); `func_80103D70` | none | – | none | each | – | – |
| C89 | `func_80803990_chintrochar`; C90 | block 2's captions | the sprite text's set-up (fade alpha from the kit's fade); instance 62: two lines, 53: three lines, at fixed heights | none | – | none | 62, 53, other | – | – |
| C90 | `func_80803A78_chintrochar`; draw | the row, the actor | option 2: with 0x8000 the billboard (offset −20 for instances 53, 54; the yaw unless 0x4); else the model at a point 1000 ahead of the camera; not 2: the light override or the actor's lights; 0x200: the draw value; the model at the actor; 0x1000: C89 | none | – | none | each | – | – |
| C91 | `func_80803D0C_chintrochar`; message hook | – | 0x29: C78; 0x9C: C87; 0x1F: C88; 0x5A with 0 or 1: C85; 0x3D with 0x20000: two tread props (0x50A) spawned at the position, their markers into block 2, active, scale 1.5; others `false` | none | – | none | each message; 0x5A with 2 | – | – |
| C92 | `chintrochar_entrypoint_0`; the registry | – | – (the descriptor: update C86, draw C90, on remove C82, first update C81, alternative update `func_80107C2C`, message C91) | none | – | none | – | the descriptor's data | – |
| C93 | `func_80803E98_chintrochar` [D: K&R]; C80 | w block 2's wheel angles, both poses | angles 0; both poses := position and yaw | none | – | none | – | – | – |
| C94 | `func_80803F24_chintrochar` [D: K&R]; C86 | the character's valid points | valid: the tread actor's position := the bone point (ROM bone of the index); the tread's prop position updated (`func_80103014`) | none | – | none | valid and not | – | – |
| C95 | `func_80803F7C_chintrochar` [D: K&R]; C86 | block 2's poses | valid points: the pose := bone points 7 and 8, the yaw between them and the previous point; C96 twice (index 0 with -1.0 and the first axis, index 1 with 1.0 and the second); C97; previous := current | none | – | none | valid and not | – | – |
| C96 | `func_80804054_chintrochar`; C95 | block 2's scroll | the distance between the two poses' axis points; the sign by the facing (the position's side, the yaw difference); scroll += distance × 12 × sign × 64 × `delta`; **conversion** of the scroll to an int (after the store); ≥ 8192: −8192; < 0: +8192; offset := the scroll as int `as i16`; angle += distance × the code's constants × sign | **two** (`truncate_to_i32` of the scroll: once for the wrap test, once for the offset) | the offset `as i16` | the 8192 wrap | the band at 0 and 8192; both signs | – | – |
| C97 | `func_80804238_chintrochar` [D: K&R]; C95 | the actor's model | the model (`func_801065A4`) set: `glid` 0 with groups 1 and 2, C98, the marker | none | – | none | model and not | the callback by name (I19) | – |
| C98 | `chintrochar_entrypoint_1`; `glid` (callback) | block 2's offsets | group 1: each target vertex's texture t := the source's + offset 0; group 2: offset 1; others nothing | none | `as i16` sums | the i16 wrap | 1, 2, other | the vertices | – |

Exceptions to O6, O7: none. Instance numbers 53 and 62 are code
literals (row −50 = 3 and 12).

## 3. State (ids T…)

| Original | Port |
|---|---|
| block 2 (0x10C) | T26 `IntroCharacterState` (R-block slot 2) |
| block 0 | unit 2's `AnimSlots` |
| block 1 | the expression's (owner `suexpression`; not this unit's type) |
| the character rows (2,784 bytes from `D_80804790` − 0x640) | T23 rows, read from the ROM (D-18) |
| the cue times, the bones, the axes, the step settings, the draw pair | ROM by symbol |

## 4. Types (ids T…)

- **T23 `CharacterRow`** (fixed): the 32 bytes as named fields; the three
  flag words as read (bits 29..0).
- **T24 `CharacterOptions(u32)`** (fixed): the option bits the code tests
  as constants (O2). The kit's and the draw's words stay `u32` passed to
  the framework's functions (`set_lighting_options` takes them).
- **T25 `TreadPose`**, **T26 `IntroCharacterState`** (fixed): captions
  `[[u8; 0x40]; 3]`, `sequence: Option<AnimSequence>`, `blink_a`,
  `blink_b: Option<BlinkRef>`, `expression: Option<ExpressionRef>`,
  `last_animation`, `step_surface`, `wheel_angles`, `tread_scroll`,
  `tread_offsets`, `pose`, `previous_pose`, `treads: [Option<MarkerId>;
  2]` (O14: the marker pointers become ids).
- **T27 `TreadAxis`** (fixed): a ROM vector by symbol.

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/character.rs`. No NEW method; calls to
units 2 and 3 through `CutsceneWorld` (`init_anim_sequence`,
`free_anim_sequence`, `update_anim_sequence`, `apply_anim_slots`,
`set_anim_slot`, `run_anim_sequence`, `run_cue_script`).

| F | Name | C |
|---|---|---|
| F71 to F77 | `set_up_expression`, `apply_row_flags`, `attach_model_points`, `load_captions`, `set_up_character`, `character_first_update`, `character_on_remove` | C76 to C82 |
| F78 | `register_character_cues` + F78a `character_cue_script(animation) -> Option<CueScript>` | C83 (split: the switch is a script table, §5.4) |
| F79, F80 | `probe_step_surface`, `play_footstep` | C84, C85 |
| F81 | `character_update` + F81a `update_face` | C86 (split: about 60 lines with the face part) |
| F82 to F86 | `turn_wheels`, `prepare_character_draw`, `draw_captions`, `draw_character`, `character_on_message` | C87 to C91 |
| F87 | `intro_character_entry` + F87a `intro_character_draw` | C92 |
| F88 to F93 | `init_treads`, `place_tread`, `update_treads`, `scroll_tread`, `register_tread_shift`, `shift_tread_vertices` | C93 to C98 |

`character_row(world, actor)` is a new helper (the row's lookup with the
G panic). Counts: 23 planned; merged 0; split 2 (C83, C86); deferred 0;
dropped 0.

## 6. The cut

One unit: one kind, 1,343 lines (the cue switch about 800).

## 7. Idioms

- R-object: the character's list is taken out of block 2 for C83 and
  C86 and stored back.
- C96: the scroll is stored, then converted twice, as the original does
  (O7); `truncate_to_i32` each time.
- C98: a slice pair of the same length; the original's pointer walk.
- C79: `strcpy` is `copy_from_slice` up to the zero (the `none::
  replaced_by_std` mapping).

## 8. Names (ids N…)

- **N8** "character row", "options", "treads" (P: the vertex groups 1
  and 2 scroll like tank treads or wheels), "tread props" (the 0x50A
  actors), "captions".

## 9. For the specification and the adapter

- The adapter maps block 2's bytes to T26 (handles ↔ `Some`, marker
  pointers ↔ ids) and back.
- Stubs: the framework, kit, expression, blink, shadow, paths, model,
  sprite, collision, sound functions (logged), unit 2's and 3's methods.
- Kind bits: lifecycle 19 (set at the first update; "visible when
  faded"), 16 (written each frame), activity 12 (valid points), the
  byte +0x77's low nibble (Q-4dL2-11); each through D1's neutral
  accessor of its storage field, wrapped in this kind's private views
  (P3-19).
- **DEVIATIONS** (glitch candidates, P1-22; case check Q-4dL2-12):
  - the character row's G panic "intro character row outside the table";
    walked domain: the kind is placed 241 times on 32 maps with placement
    values 50 to 136, none outside, so not reached (a spawn through a
    spline event with a data-driven id is not walked) (a);
  - C86's G panic "intro character tread before its spawn"; traced: the
    first update's message 0x3D spawns the treads before the update, so
    not reached unless the actor's own marker fails the message's test
    at that moment (not checked) (c).

## 10. Considered and rejected

- One `match` arm per animation with pushes: rejected for the script
  table (Q-4dL2-15, unit 3).
- The row by `get()` with `None`: rejected; an instance number outside
  the table reads other data in the original: a G panic (glitch
  candidate).

## 11. Open questions

- **Q-4dL2-12 (G panics, the group's list).** Glitch candidates with
  unknown reachability, each a unique panic and a DEVIATIONS row: the
  sequence tables' indices (unit 1, C38, C39: path data); the character
  row (C76 to C98: placement data); the cue character's list (unit 3,
  C66: the row's data); the tread props before message 0x3D (C86); the
  event list without a controller (unit 2, C50 from C86); the sound cue's
  camera without a main player (unit 3, C70). The porter checks each
  against the callers.
  **Answered (2026-11-18, P1-22):** each a unique panic and a DEVIATIONS row marked as a glitch candidate with the case check's domain ((a) rows 50 to 136 walked, (b) cue characters inside the table, (c) traced, (d) unsettled, (e) data-driven, not walked); C70 without a main player follows P1-21 and does not panic.
- **Q-4dL2-11 (kind bits, to 5-0 and 4a; aligned with Q-4dL5-19).**
  This group writes kind-owned bits: lifecycle 16, 19, 20 (`unk64_16`,
  `_19`, `_20`), presentation bits 23..20 (`unk79_4`, the ticker's
  group), the kind value (ids bits 8..0: the credits' alpha, the lunch's
  variant, the camera's map), byte +0x77's low nibble. Asked: neutral
  views (`kind_bit_16()`, ...) as L5 asked, or named views per kind.
  **Settled (2026-11-18, P3-19):** covered by §E, Q-5c6-7 (a): D1's neutral accessor per storage field, wrapped by each kind in private views; bit 20 is `kind_latch`.

## 12. Checks

- The row at instances 50 and 136; 49 and 137 panic.
- C77: every flag bit; bits 31 and 30 set in the ROM do not change the
  tests.
- C86: each option; the tread props spawned and not.
- C96: the scroll at 0 and 8192 from both sides; a negative distance.
- C91: each message; 0x5A with 2 does nothing.
