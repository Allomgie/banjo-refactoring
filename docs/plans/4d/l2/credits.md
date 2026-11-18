# Plan: the credits and Chompa's lunch (group 4d L2, unit 6)

From `ch/credits.c` (22 functions, 417 lines) and `ch/ompaslun.c` (7,
85). Modules `subsystems::cutscene::credits` and
`subsystems::cutscene::credits::chompas_lunch` (crate `bt_game_core`).
The group's section and the progress note: `director.md`.

## 1. Summary

The **credits** are an actor kind that walks a list of shots: each shot
is a map, a camera node and text (two title lines from a name bank, up
to three role lines). The progress (the shot, the list: credits or the
parade of characters, and how the run was started) is a global that
survives the warps. The start sets the progress, sets flag 0x650 and
starts the director's cutscene 0x8C into the first shot's map. In each
map the actor fades the screen fill, fades the text in, shows it, fades
it out and moves to the next shot: in the same map by releasing the pod
camera, else by a cutscene start that keeps the music. The first shot
shows a rotating logo. After the last shot the next list starts or the
cutscene ends; in the two end maps the actor waits, then returns to the
front end (replay) or warps to the game's map, or starts the next run.
The player can skip a shot's fade with a button.

**Chompa's lunch** is a small kind of the ending: it is removed unless
the ending cutscene runs; it picks one of three colour variants (part
selectors), plays bite sounds at animation frames, then a chewing sound,
then stops its sound.

Shape: two kinds (5-0); the progress and the logo's rotation are the
root's fields; the phase is the kind state (a newtype, T37); the text is
block 0; the timers are the actor's `timer` (+0x58) and the local.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
progress" is `D_80127610` (T35); "the phase" is the kind state (4a's
`kind_state`, set with `play_animation`); "the alpha" is the kind value
(ids bits 8..0); "the timer" is `timer` (+0x58); "the hold" is the local
+0x34 (T38). The shot records are ROM (T36).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C115 | `func_80800000_chcredits` [D: K&R]; C121, C124 | the mode | the parade's or the credits' map of the shot (-1: the halfword before the first record) | none | – | none | -1, 0, the last | the region by symbol | – |
| C116 | `func_8080003C_chcredits`; C122 | as C115 | the camera node | none | – | none | – | – | – |
| C117 | `func_80800078_chcredits`; C124 | the progress | parade: shot ≥ 0x51; else shot ≥ 0x16 | none | – | none | the bands at 0x16 and 0x51 | – | – |
| C118 | `func_808000B4_chcredits`; C120 | w the progress | mode := the argument; shot := 0 | none | – | none | – | the result register holds the progress' address; the callers ignore it [D] | – |
| C119 | `func_808000C8_chcredits`; C120, C129 | – | `end_cutscene` (unit 1) | none | – | none | – | – | – |
| C120 | `func_808000E8_chcredits`; C121, C124 | the progress | by start: 0: mode 0 → C118(1); mode 1 → C119. 1: `gcfrontend` 9(0x85); mode 0 → C118(2); mode 2 → C119. 2: mode 0 → C118(1); 1 → C118(2); 2 → C119; other combinations nothing | none | – | none | each pair | – | – |
| C121 | `chcredits_entrypoint_0`; C129 (with 0, 1) | w the progress | mode 0, start := the argument (`as u8`); C120; `set_progress_flag(0x650)`; `reset_cutscene_director`; `set_cutscene_map(C115(-1))`; `set_cutscene_id(0x8C)`; `request_cutscene_map` (unit 1) | none | the start `as u8` | none | 0, 1, 2 | – | – |
| C122 | `chcredits_entrypoint_1`; wave 5 (mr_patch, dippy) | the progress | parade: C116(shot); else -1 | none | – | none | both | – | – |
| C123 | `func_808002A4_chcredits`; C124, C131 | the shot | C128 with 2 at shot 0, else 3 | none | – | none | both | – | – |
| C124 | `func_80800300_chcredits`; C129 | rw the shot | C117: C120; else map = C115(shot); shot + 1; not the current map: `start_cutscene_keeping_music(map, None, None)` (Q-4dL2-14); else `main_release_pod` (L1's G15, P3-17), C123 | none | – | none | each | – | – |
| C125 | `func_8080038C_chcredits`; C128, C129 | – | map 0x19C or 0x19D: replay: `gcfrontend` 10; else `warp_to(0x194, 0)` (L8) | none | – | none | each | – | – |
| C126 | `func_808003E8_chcredits` [D: K&R]; C131 | – | `node_kind(node)`: 2: `main_enter_pod_with_fixed_camera(the marker word, None, node, 0x814)`; 5, 6, 8: `main_enter_pod_with_node_camera(…, 0x834)` (L1's G21 and G14; Q-4dL2-10, P3-17) | none | – | none | each kind | – | – |
| C127 | `func_80800464_chcredits`; C128 | w block 0 (five lines) | parade: title ≥ 0: bank 0x1B86 + title, lines 0 and 1 (empty for a missing string); else both empty; line 2 := bank 0x1B88 + name bank, entry name entry. Credits: title ≥ 0: bank 0x1B68 + title, lines 0 and 1; else empty; lines 2 to 4 := bank 0x1B6F + shot, entries 0 to 2 | none | – | none | each mode; title < 0 | the strings by id | lines 3, 4 in the parade (left as they were) |
| C128 | `func_80800710_chcredits` [D: K&R]; C123, C129, C131 | the phase | `play_animation(phase)`; by the new phase: 2: lifecycle 19 := 1, hold 1.0; 3: C127, timer 0.75; 4: bit 19 := 0, timer 10 on map 0x116 else 7; 5: timer 0.75; 8: C125; 6: hold 1.0 | none | – | none | each phase; 0x116 and not | – | – |
| C129 | `func_80800800_chcredits`; update | the phase, timer, hold, alpha | `delta`; phases 3 to 5: the pad's buttons (`func_80015ECC(0)`), the second word 1: C119; by phase: 2: hold ≤ 0: C128(3), done; else hold −= dt. 3: timer ≤ 0: C128(4), alpha 0xFF; else timer −= dt, alpha := remap(timer, 0.75, 0, 0, 255). 4: timer ≤ 0: C128(5); else −= dt. 5: timer ≤ 0: C124, alpha 0; else −= dt, alpha := remap(timer, 0.75, 0, 255, 0). 7: `main_transition_active`: done; map 0x19C, 0x19D: `replace_progress_flag(0x650, false)`: C125; else C121(0) or C121(1). 6: hold ≤ 0: C128(8); else −= dt (falls into 8: nothing) | **two conversions** (`truncate_to_u32` of the remaps into the alpha) | the alpha's nine bits | none | each phase; timers at 0 and the band below | – | – |
| C130 | `func_80800BCC_chcredits`; on remove | – | – (empty) | none | – | none | – | – | – |
| C131 | `func_80800BD4_chcredits` [D: K&R]; first update | – | byte +0x7A bits 7, 6 cleared; position 0; map 0x19C, 0x19D: `replace_progress_flag(0x650, false)` → C128(6) else C128(7); C126(node 0); else C123 | none | – | none | each | – | – |
| C132 | `func_80800C84_chcredits`; C135 | the phase, the hold; w the logo's rotation (z) | `widescreen_enabled` (L4); the camera's set-up (near 50, far 2000, the viewport of the ROM rows by the setting); phase 2: scale = remap(hold, 1, 0, 1, 0), rotation z := scale × 360; 6: the other direction; 7, 8: 1; scale > 0: light mode 1, the logo model (asset 0x9A1) at the ROM position with the rotation and scale; `func_80101870`; the camera restored | none | – | none | each phase; scale 0 | the rotation (O8: `D_8080155C` is `D_80801554`'s z) | – |
| C133 | `func_80800E4C_chcredits` [D: K&R]; C134 | – | scale 0.95 with widescreen else 1; x = (304 − width × scale) / 2; the shadow (black) at (x + 1, y + 1), the text (white) at (x, y + 1) | **one conversion** (`truncate_to_i32` of x) | – | none | widescreen both | – | – |
| C134 | `func_80800F50_chcredits`; C135 | block 0, the alpha | sprite text's set-up; parade: name 0xA0, role 0xAF (name 0x91 when line 1 is not empty); credits: 0x55, 0x78; line 0 not empty: with line 1, both at name ∓ 7.5; else line 0 at name; roles 2 to 4 not empty at role + 15k; all with the alpha | **two conversions** (`truncate_to_i32` of name ∓ 7.5) | – | none | each | – | – |
| C135 | `func_80801108_chcredits` [D: K&R]; draw | lifecycle 19, the alpha | bit 19 clear: fill alpha = 255 − alpha (≥ 0xF6 → 255; < 10 → 0), the screen fill (ROM colour); C134; C132 | none | – | none | the bands at 10 and 0xF6 | – | – |
| C136 | `chcredits_entrypoint_2`; registry | – | – (the descriptor) | none | – | none | – | the descriptor's data | – |
| C137 | `chchompaslunch_entrypoint_0`; registry | – | – (the descriptor) | none | – | none | – | – | – |
| C138 | `func_8080000C_chchompaslunch`; first update | w the timer, the kind value | not `ending_cutscene_runs`: removed (the stores below still run); timer 8.0; kind value := **random** `next_int_in(0, 3)` | none | – | none | ending and not | – | – |
| C139 | `func_80800070_chchompaslunch`; update | the kind state | 1: C142; `step_timer` done: `play_animation(2)`, done. 2: C143; the animation done: `play_animation(3)`. 3: the actor's sound stopped (`func_80105230(0)`) | none | – | none | each state | – | – |
| C140 | `func_80800118_chchompaslunch`; message hook | – | 0x1F: C141; 0xBC: removed; others `false` | none | – | none | each | – | – |
| C141 | `func_8080017C_chchompaslunch` [D: K&R]; C140 | the variant's row (ROM, 3 rows) | `func_801015D0`; part selectors 4, 5, 6 := the row's, 7 := 0, 8 := the row's fourth | none | – | none | variants 0 to 2 | rows by symbol | – |
| C142 | `func_80800250_chchompaslunch` [D: K&R]; C139 | rw the actor's sound source (+0x5F) | none: a new source (`run_script(0, position, ROM script)`); the first of four ROM frames the animation is at: sound, pitch + **random** (−0.02, 0.02), volume, `play`; variant 0: the kit's quick sound 4 | none | the source `as u8` | none | each frame; variant 0 and not | – | – |
| C143 | `func_8080037C_chchompaslunch` [D: K&R]; C139 | – | the kit's quick sound 3 (position, ROM script, 0.0) | none | – | none | – | – | – |

Exceptions to O6, O7: none. The text banks and offsets are code
literals; the records and strings ROM data.

## 3. State (ids T…)

| Original | Port |
|---|---|
| `D_80127610` (3 bytes) | T35 `CreditsProgress`, root field `Cutscenes::credits` |
| `D_80801554` (three floats, ROM-initialised; z written by C132) | T40 `LogoRotation`, root field `Cutscenes::credits_logo` (initialised from the ROM at boot) |
| block 0 (0x280) | T39 `CreditsText` (R-block) |
| the hold (+0x34) | T38 `CreditsLocal` (R-local) |
| the shot records, the camera rows, the fill colour, the logo position, the lunch's rows and sounds | ROM by symbol (D-18) |

## 4. Types (ids T…)

- **T33 `CreditsMode(u8)`**, **T34 `CreditsStart(u8)`** (fixed):
  newtypes with constants (the bytes are a global the adapter maps; C121
  stores any word's low byte).
- **T35 `CreditsProgress`** (fixed): `shot: u8`, `mode`, `start`.
- **T36 `ShotRecord`** (fixed): camera node, title, name bank, name
  entry, map (+6); the region's two lists by symbol; the map of shot -1
  read alone (it is defined data: the halfword before each list).
- **T37 `CreditsPhase(u8)`** (fixed): constants 2 to 8 (the kind state's
  nibble, O2).
- **T38 to T40** as §3.
- **T41 `LunchVariantRow`**, **T42 `BiteSound`** (fixed): ROM rows.

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/credits.rs`. NEW: `CutsceneWorld::
parade_camera_node` (wave 5). Calls to unit 1 through `CutsceneWorld`.

| F | Name | C |
|---|---|---|
| F110 to F117 | `shot_map`, `shot_camera_node`, `last_shot_done`, `set_credits_mode`, `end_credits_cutscene`, `next_credits_mode`, `start_credits`, `parade_camera_node` | C115 to C122 |
| F118 to F124 | `begin_shot`, `next_shot`, `exit_credits`, `start_shot_camera`, `load_shot_text`, `set_credits_phase`, `credits_update` (+ F124a `chain_credits`) | C123 to C129 |
| F125 to F131 | `credits_on_remove`, `credits_first_update`, `draw_logo`, `draw_centred_text`, `draw_shot_text`, `credits_draw`, `credits_entry` | C130 to C136 |
| F132 to F138 | `chompas_lunch_entry`, `lunch_first_update`, `lunch_update`, `lunch_on_message`, `apply_variant`, `play_bite_sounds`, `play_chew_sound` | C137 to C143 |

`shot_record` is a new helper. Counts: 29 planned; merged 0; split 1
(C129's phase 7); deferred 0; dropped 0.

## 6. The cut

One unit: the lunch is a kind of the credits' ending (its only callee in
the group is `ending_cutscene_runs`).

## 7. Idioms

- C129's phase 6 falls into 8 (nothing): the arm ends.
- C133's two draws at y + 1 are the original's (the text over its shadow
  shifted only in x): reproduced.
- C138: removal is the framework's deferred mark; the stores after it
  are kept in order (O7).

## 8. Names (ids N…)

- **N10** "shot", "parade", "hold", "fill"; the phases (P): `LOGO`,
  `FADE_IN`, `SHOW`, `FADE_OUT`, `END_WAIT`, `CHAIN`, `EXIT`.

## 9. For the specification and the adapter

- The adapter maps the three bytes and the logo's floats (root fields),
  block 0, the local, the kind value and lifecycle bit 19.
- Stubs: unit 1's methods, the pod, the front end, transit, progress,
  input, the sprite text, camera and model draw functions, the kit.

## 10. Considered and rejected

- `CreditsPhase` as an enum: rejected, the kind state is a 4a field any
  value of which can be read (O2: newtype).
- The shot -1 read as a panic: rejected; the halfword is defined data
  of the same region.

## 11. Open questions

- **Q-4dL2-13 (the start 2).** C120 handles a start of 2 (credits, then
  the parade), but the only callers of C121 pass 0 or 1 (C129). Asked
  whether a caller outside the mapping (the save's ending or wave 5)
  passes 2; the plan keeps the branch.
  **Answered (2026-11-18, P2-127):** keep the branch: it is defined code, and a caller outside the mapping may exist.

## 12. Checks

- C117 at 0x15, 0x16 and 0x50, 0x51.
- C120: every (start, mode) pair.
- C129: each phase at the timer's zero and above; the skip in phases 3
  to 5; phase 7 in both end maps with the flag set and not.
- C134: each layout; lines empty and not.
- C135: the fill's bands at 10 and 0xF6.
- C138 to C143: the ending running and not; each state; each variant.
