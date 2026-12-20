# Plan 5d-3 U9: `world::environments::hailfire_peaks::{rising_columns, ice_train_station, icicles, lava_fall}` (from `ch/lava/columns.c`, `ch/lava/columnswitch.c`, `ch/icestationbits.c`, `ch/iciclebits.c`, `ch/lava/fall.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

Four small modules of Hailfire Peaks. `rising_columns`: a switch (0x27E,
flag 0x390) whose cutscene (0x127, 0x4E) raises the stone columns (0x27F)
out of the lava, 400 units at 100 per second, each moving its map mesh
effect with it. `ice_train_station`: the ice side's station switch (0x41A,
flag `STATION_UNLOCKED` 0x1CF, cutscene 0x48) and its two sliding doors
(0x41B; the back door turned round with its own sounds and event).
`icicles` (0x41C): hit, an icicle shakes, falls with gravity, lands with a
rumble and stays down for good (its row's flag); the first to fall in a
visit gets a camera shot. `lava_fall` (0x502): hurts a player who touches
it.

## 2. Contract (ids C…)

No random draw, no float-to-int conversion, no wrap in the four modules.
Stop points: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chlavacolumns` (first update) | position | C4(−400); position cleared; y −400; `sync_marker_rotation` | none | – | none | – | – | – |
| C2 | `func_80800044` (message) | position, lifecycle bit 16, state | `ACTIVATED`: cutscene 0x4E runs → collidable, y −400, active, `set_yaw_speed(0)`, `keep_updating`, `start_animation(RISING)`, C4(−400), shot (0x1A, 0x910); else 0x390 → y 0, `start_animation(UP)`, C4(0); else y −400, C4(−400); then the rotation synced | none | – | none | – | – | – |
| C3 | `func_8080014C` (update) | position, state | RISING: loop sound; y += 100 × dt; above 0 → y 0, UP, one-shot, inactive | none | – | none | – | – | sound |
| C4 | `func_80800200` | – | `mesh_effect_model(0x190)` → `set_mesh_effect_offset` | none | – | none | −400, 0, the rising y | – | – |
| C5 | `chlavacolumns_entrypoint_0` | – | – | none | – | none | – | – | – |
| C6 | `func_80800000_chlavacolumnswitch` (message) | – | `SWITCH_PRESSED` → cutscene (0x127, 0x4E), reply 1; else the switch's | none | – | none | – | – | – |
| C7 | `func_8080003C` (first update) | the switch | `bind_flag(0x390)`, `deactivate_when_pressed` | none | – | none | – | – | – |
| C8 | `chlavacolumnswitch_entrypoint_0` | – | – | none | – | none | – | – | – |
| C9 | `chicestationbits_entrypoint_0`, `_1` | – | – | none | – | none | – | – | – |
| C10 | `func_80800018` (switch first update) | the switch | `bind_flag(0x1CF)`, `deactivate_when_pressed`, `set_pressers(2)` | none | – | none | – | – | – |
| C11 | `func_80800050` (switch message) | – | `SWITCH_PRESSED` → cutscene (0x12A, 0x48), reply 1; `PLAYER_ON`: `may_press(main)` false → 0, else the switch's; else the switch's | none | – | none | – | – | – |
| C12 | `func_808000D4` (door first update) | yaw, position | yaw (+180 for the back door); position cleared; rotation synced; `make_sliding(yaw, 0, 600, KEEPS_FLAG, Some(0x1CF))` → move time 3.5, open delay 0.5, `set_event_cutscene(0, 0x48)`; back door: sound preset 9, `set_event(0, 0, 0x900)`; then unlocked and cutscene 0x48 not running → delete | none | – | none | variants 0x32, other | – | – |
| C13 | `func_808001E0` (door message) | model | `ACTIVATED` → `set_model(back ? 0x872 : 0x873, the info's animation)`; `DOOR_OPENED` → delete; then always the door's | none | – | none | – | – | – |
| C14 | `func_8080000C_chiciclebits` (first update) | position, words 4, 5, 7; lifecycle bit 16; state | row = variant − 0x32; the row's position (× 100); row, ground y, speed 600; y + 2500; the row's flag set → y ground, not collidable, `start_animation(DOWN)` | none | – | none | variants 0x32.. | the row | – |
| C15 | `func_808000D0` (update) | position, words 5, 7, state | SHAKING: `shake(8)`, timer out → two particle scripts, FALLING; FALLING: y − speed × dt, speed + 2500 × dt; at the ground → y ground, speed 600, one-shot, DOWN, inactive, the row's flag, rumble (5, 0.4) | none | – | none | – | – | – |
| C16 | `func_80800240` (message) | state, timer, lifecycle bit 16 | `SHOT`: show = !`send_to_actor_id(0x41C, ASK_FALLEN, 0)`; two one-shots; not collidable; SHAKING; active; rumble (3, 0.5); timer 1.4; show → shot (0, 0, 0x11); `ASK_FALLEN`: hanging → reply 0; `ACTIVATED`: the row's model | none | – | none | – | – | – |
| C17 | `chiciclebits_entrypoint_0` | – | – | none | – | none | – | – | – |
| C18 | `func_8080000C_chlavafall` (first update) | presentation bits 15..14 := 2 | – | none | – | none | – | the field (Q-5d3-9) | – |
| C19 | `func_80800020` (message) | – | `TOUCHED`: the toucher is a player (marker id 0) and not `invulnerable(slot)` → `hit_player(slot, 4, own)` | none | the toucher's slot bits | none | toucher markers | the marker → slot | – |
| C20 | `chlavafall_entrypoint_0` | – | – | none | – | none | – | – | – |

## 3. State

Column: position (relative: cleared at set-up), state, lifecycle bit 16
(collidable). Switches: 5a-2's `Switch`. Doors: 5a-1's. Icicle: local
block (T2), timer, state. Lava fall: the presentation field. Flags 0x390,
0x1CF, the icicles' rows.

## 4. Types (ids T…)

- **T1** `ColumnSwitchState { switch }`, `StationSwitchState { switch }`;
  `rising_columns::{COLUMNS_UP, RAISE_CUTSCENE_MAP, RAISE_CUTSCENE, DEPTH,
  RISE_SPEED, COLUMN_EFFECT, states}`; `ice_train_station::{STATION_UNLOCKED,
  UNLOCK_CUTSCENE_MAP, UNLOCK_CUTSCENE, BACK_DOOR, FRONT_MODEL, BACK_MODEL,
  messages}`.
- **T2** `IciclesData { placements: Vec<IciclePlacement>, models }` (K6),
  `IciclePlacement { position: [i16;3], flag }`; `IcicleState { row,
  ground, speed }`; `states` 1..4; `messages::{SHOT, ASK_FALLEN, ACTIVATED}`.
- **T3** `lava_fall::BURN`; the view `set_draw_pass` over 4a's neutral
  accessor of presentation bits 15..14 (Q-5d3-9, P1-17).

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/rising_columns.rs`, `ice_train_station.rs`,
`icicles.rs`, `lava_fall.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chlavacolumns` | `column_first_update` | hook | C1 | fixed |
| F2 | `func_80800044` | `column_on_message` | hook | C2 | fixed |
| F3 | `func_8080014C` | `column_update` | hook | C3 | fixed |
| F4 | `func_80800200` | `set_mesh_offset(world, actor, offset)` | fn | C4 | fixed |
| F5 | `chlavacolumns_entrypoint_0` | `column_info` | pub fn | C5 | fixed |
| F6 | `func_80800000_chlavacolumnswitch` | `switch_on_message` | hook | C6 | fixed |
| F7 | `func_8080003C` | `switch_first_update` | hook | C7 | fixed |
| F8 | `chlavacolumnswitch_entrypoint_0` | `switch_info` | pub fn | C8 | fixed |
| F9, F10 | `chicestationbits_entrypoint_0`, `_1` | `ice_train_station::{switch_info, door_info}` | pub fn | C9 | fixed |
| F11 | `func_80800018` | `switch_first_update` | hook | C10 | fixed |
| F12 | `func_80800050` | `switch_on_message` | hook | C11 | fixed |
| F13 | `func_808000D4` | `door_first_update` | hook | C12 | fixed |
| F14 | `func_808001E0` | `door_on_message` | hook | C13 | fixed |
| F15 | `func_8080000C_chiciclebits` | `icicles::first_update` | hook | C14 | fixed |
| F16 | `func_808000D0` | `update` | hook | C15 | fixed |
| F17 | `func_80800240` | `on_message` | hook | C16 | fixed |
| F18 | `chiciclebits_entrypoint_0` | `info` | pub fn | C17 | fixed |
| F19 | `func_8080000C_chlavafall` | `lava_fall::first_update` | hook | C18 | fixed |
| F20 | `func_80800020` | `on_message` | hook | C19 | fixed |
| F21 | `chlavafall_entrypoint_0` | `info` | pub fn | C20 | fixed |

## 6. The cut

Four files, one per mapped module; the column switch lives with the
columns (one module in the mapping). No function over 40 lines.

## 7. Idioms

- **The column's position is relative to its mesh** (cleared at set-up);
  the mesh effect's offset follows the y.
- **The ice door's message hook falls through to the door's** after its
  own cases (also after `DOOR_OPENED`'s delete).
- **`ASK_FALLEN`**: the hit icicle asks all icicles; a hanging one replies
  0, so the shot is shown only while none has fallen this visit (the
  reply of `send_to_actor_id` as 4a gives it).

## 8. Names (ids N…)

- **N12** `COLUMNS_UP`, `RISING`, `UP`, `set_mesh_offset`;
  `STATION_UNLOCKED`, `BACK_DOOR`; `HANGING`, `SHAKING`, `FALLING`,
  `DOWN`, `ASK_FALLEN`, `ground`; `BURN`, `set_draw_pass`.

## 9. For the specification and the adapter

- C2: cutscene running / flag set / neither. C3: y at the band below and
  above 0.
- C11: may press / not. C12: back door / front; unlocked with / without
  the cutscene.
- C15: the landing band (y at and below the ground); C16: a fallen
  icicle present / none.
- C19: the toucher a player / not; invulnerable / not.

## 10. Considered and rejected

- 5a-2's `LinkedSwitch` for the three switches (Q-5d3-10).
- A `ColumnPosition` newtype: the position is the actor's field.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-9 (U1): presentation bits 15..14. Q-5d3-10 (U1): switch steps.
  Both answered in U1 (P1-17, P1-16).
- **Q-5d3-17 (against 4a, `send_to_actor_id`).** C16 uses the call's
  answer (whether any receiver replied non-zero) to decide the shot.
  Planned with 4a's `send_to_actor_id -> i32` (the replies combined as
  4a does). Recommended: 4a confirms the combination (or / last).
  **Answered (2026-12-12, P2-25):** as planned; 4a confirms how
  `send_to_actor_id` combines the replies (wave-4 change: work item
  W-7).

## 12. Checks

- [x] All 21 functions read; each once.
- [x] Contract complete; stop points and wraps "none" checked.
- [x] Declarations compile.
- [ ] Not checked: the shake helper `subaddieDll_entrypoint_7` (4a).
