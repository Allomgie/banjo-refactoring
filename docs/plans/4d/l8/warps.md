# Plan: bt_game_core::world::transit::{goto, entrances, restart} (from overlays/gc/goto.c, ge/markersDll.c, su/restart.c, decomp dd255b2)

Group L8, unit U6. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

Three leaves of 4b-1's `transit` root (R-leaf). **goto** asks for warps:
every request goes through one gate that does nothing while the warp lock
is set, remaps the old lagoon map to its four new maps, asks the root for
the warp, suspends the world's update as told and sets the lock. A warp
from a node (a map exit, a trigger) first looks for a warp marker near
the node: the marker places the camera and makes the player walk before
the warp. The leaf also holds the soft reset from the controller and the
enter hooks of three warp triggers. **entrances** turns an entrance
number into its marker's id. **restart** sets the place a transformation
goes back to when it ends (a return point of the root).

The leaves' state is one byte (the warp lock) and three ROM tables.

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_gcgoto` (C2) | r a lagoon exit list | – | none (the lists end at -1; ROM content) | the list's bytes sign-extended, the value a halfword | none | – | the list as a slice | – |
| C2 | `_gcgoto_entrypoint_0` (C3; map_exits' `use_map_exit`) | r `GotoTables::lagoon_exits` | C1 | none | the exit's low halfword, signed | none | – | O6: the map returned | – |
| C3 | `func_8080011C_gcgoto` (C4, C5, C6, C8) | r/w `Warps::lock` | 4b `set_progress_flag` (0x503); C2; 4b-1 `request_warp`, `set_update_enabled` | none | – | none | – | – | – |
| C4 | `_gcgoto_entrypoint_1` (eleven modules of wave 5, the credits), `_6` (no caller found) | as C3 | C3 (`suspend` 0, transition 1) | none | – | none | – | – | – |
| C5 | `_gcgoto_entrypoint_2` (`hag1`) | as C3 | C3 (`suspend` 0) | none | – | none | – | [D] no result | – |
| C6 | `func_808001E0_gcgoto` (C7) | r `Warps::lock`, `GotoTables::warp_marker_ids`; the marker's node prop | L7 `nearest_prop_with_ids` (Q-4dL8-17); 4c `player_position`; 4a `gspropctrl` position (`_gspropctrl_entrypoint_11`); bt_core `vec3::distance`; 4d `look_from_player_at`, 4c `main_player`; C3; 4c `set_damage_blocked`, `drone_walk_sequence`; C8 | none | the marker's id (`NodeProp::id`); its parameter: bits 31..23 the yaw (whole degrees, as a float), bits 22..0 the distance | none | O5: the reach is 1000 (the 500-unit branch needs the dropped parameter non-zero with a position; the one caller C7 passes 0 whenever it has one) | – | the player's position read before the marker test (no effect) |
| C7 | `func_808003D0_gcgoto`, `_gcgoto_entrypoint_3` (map_exits; C12 to C14) | r `Warps::lock`; the node's position | bt_core `vec3::short_to_float`; C6 | none | map and exit packed as `map * 256 + exit` and unpacked (`>> 8` arithmetic, `& 0xFF`): an exit outside 0..=255 changes the map (reproduced, R1) | the packing in 32 bits | the node optional (the chuffy actor's exits pass none) | `_3`'s pointer is the node's position (+0x00) | – |
| C8 | `_gcgoto_entrypoint_4` (C6, C9) | – | `player_position`; bt_core `remap_clamped`, `vec3::set_xz_direction`; `look_from_player_at`; C3 (`suspend` 1, transition 1); `set_damage_blocked(1)`; `drone_walk_sequence(camera, 1.0, 0, 0)` | none | the distance an `int` converted to float | none | – | – | – |
| C9 | `_gcgoto_entrypoint_5` (wave 5: `big_fish`, `wumba_wigwam`) | – | `player_position`; C8 (distance 0x25) | none | – | none | – | – | – |
| C10 | `_gcgoto_entrypoint_7` (4b-1 triggers' enter table; C11) | – | – | none | – | – | – | – | – |
| C11 | `_gcgoto_entrypoint_8` (4b-1 manager: `soft_reset`) | – | bt_input `start_hold_frames_when_ready(0)`; 4b-1 `set_listed_warp_transition(1, 2)`; bt_audio `fade_all_but_dedicated(0, 0x320)`, `stop_theme_main_track`; C10 | none | the hold result compared with 1 | none | – | [D] no result | the two arguments (reach only C10) |
| C12, C13 | `_gcgoto_entrypoint_9`, `_10` (4b-1 triggers' enter table) | – | 4c `main_player_transformation`; C7 | none | – | none | – | [D] no result; the node passed to the query without parameters | – |
| C14 | `_gcgoto_entrypoint_11` (4b-1 triggers' enter table) | – | wave 5 `temple_boss_exit` (Q-4dL8-16); C7 | **G1** | – | none | – | – | – |
| C15 | `_gcgoto_entrypoint_13` (4b-1 lifecycle) | w `Warps::lock` | – | none | – | none | – | – | the word +0x430 beside the lock (no reader: O10) |
| C16 | `_gcgoto_entrypoint_14` (4c drone `goto` ×2, `session`, C3) | w `Warps::lock` | – | none | the word's low byte | none | – | – | – |
| C17 | `_gcgoto_entrypoint_15` (map_exits) | r `Warps::lock` | – | none | `!= 0` | none | – | – | – |
| C18 | `_gcgoto_entrypoint_12` (4b-1 lifecycle) | – | – | none | – | – | – | – | – |
| C19 | `_gemarkersDll_entrypoint_1` (4c `lifecycle::spawn`) | – | session `in_special_sequence` | none | – | the sum in 32 bits | – | – | – |
| C20 | `_surestart_entrypoint_0` (4c `duo`, `state_machine`) | r `RestartTable` | 4b-1 `current_map`, `pop_return_point`, `push_return_point`; 4b `progress_flag(0x40A)` | none | the row's halfword maps and bytes compared with the `int`s | none | – | the twenty rows from the ROM | – |

**Exceptions.** O6: C2 returns the map (the original writes it through
its first argument; the exit is read only). O7: C3's order (the flag,
the remap, the request, the update switch, the lock) and C6's and C8's
(camera, request, damage block, walk) are the original's. O8: none.

**G rows** (Q-4dL8-5):
- **G1** C14: the temple boss's function writes neither the map nor the
  exit outside its three maps; the original then reads the uninitialised
  map. The port panics with a unique message (DEVIATIONS row); the
  up-call returns `None` there (Q-4dL8-16). Reachability: only if a
  trigger with this hook stands in another map (the maps' trigger props,
  ROM data); a glitch candidate. Domain (the case checks, Q-4dL8-5,
  P1-22): unsettled; a check of the maps that hold the temple boss
  trigger's props would settle it.

**Reproduced (R rows, no deviation):**
- **R1** C7: the packing `map * 256 + exit`. The callers' exits are
  small (map exits' bytes, `+ 1` in one condition); a value of 256 or
  more would move to another map in the original and does in the port.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80127194` +0x42C (`D_801275C0`), a byte | global of the block the interface's §7 row 12 splits | `Warps { lock: u8 }` (T1), a field of 4b-1's `Transit` (R-field; Q-4dL8-15) |
| `D_801275C0` +4, a word | global; written by C15 only | dropped (O10: no reader in the mapping's TUs: grep of `D_801275C0`, `D_80127194` and the offset 0x430) |
| `D_80800710`, `D_80800720`, `D_8080072C`, `D_8080073C` | initialised data | `GotoTables::lagoon_exits` (T2), ROM content (R-1.10) |
| `D_80800740` | initialised data | `GotoTables::warp_marker_ids` (T2), ROM content |
| `D_808000D0_surestart` | initialised data | `RestartTable` (T5) of `RestartRow` (T4), ROM content |
| `D_80800148_surestart` | initialised data, no reader | not loaded |

The tables are read-only state of the leaves, fields of the root's
`Transit` beside `Warps` (Q-4dL8-15), filled by `bt_game`'s loader.

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/goto.rs` and `src/entrances.rs`:

- **T1 `Warps { lock: u8 }`** [fixed], methods `set_lock` (F16),
  `clear_lock` (F15), `locked` (F17).
- **T2 `GotoTables { lagoon_exits: [Vec<i8>; 4], warp_marker_ids: Vec<i32> }`** [fixed; R-1.10].
- **T3 `WarpMarkerId(u16)`** [fixed; O2] with `AT_MARKER` (0x24D),
  `MARKER_HEIGHT` (0x24E), `PLAYER_HEIGHT` (0x24F), compared with
  `NodeProp::id`.
- **T4 `RestartRow { respawn_map: MapId, home_map: MapId, transformation: TransformationId, entrance: u8 }`** [fixed; R-1.10].
- **T5 `RestartTable { rows: Vec<RestartRow> }`** [fixed].
- **Named literals** [preferred; REVIEW_CRITERIA §4.1, names after
  `maps.h` and `gameflags.h`]: `MT_KICKBALL_3`, `MT_CODE_CHAMBER`,
  `MT_JADE_SNAKE_GROVE`, `JRL_SMUGGLERS_CAVERN`, `JRL_JOLLY_ROGERS_LAGOON`,
  `JRL_ATLANTIS`, `JRL_SEA_BOTTOM`, `OLD_LAGOON` (0xFB, not in `maps.h`:
  the lagoon's id the remap replaces) as `MapId`; `KICKBALL_EXIT_4_TAKEN`
  (`FLAG_503_UNK`, named by its one use) as `GameFlag` (`src/goto.rs`);
  `CCL_MUMBO`, `CCL_MINGY_JONGO` (`MapId`), `CCL_SKULL_1` (`GameFlag`) in
  `src/entrances.rs` for F20. §7's numbers are these.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_gcgoto` | `list_contains` | ported [D: halfword lists read as bytes] | C1 | fixed |
| F2 | `_gcgoto_entrypoint_0` | `remap_lagoon_map` | ported (O6) | C2 | fixed |
| F3 | `func_8080011C_gcgoto` | `request_unless_locked` | ported | C3 | fixed |
| F4 | `_gcgoto_entrypoint_1`, `_6` | `warp_to` | merged (the same body; `_6` has no caller in the decomp: grep of the sources and the data) | C4 | fixed |
| F5 | `_gcgoto_entrypoint_2` | `warp_with_transition` | ported | C5 | fixed |
| F6 | `func_808001E0_gcgoto` | `warp_near_marker` | ported (O5: one parameter dropped) | C6 | fixed |
| F7 | `func_808003D0_gcgoto`, `_gcgoto_entrypoint_3` | `warp_from` | merged (`_3` only packs map and exit for the other) | C7 | fixed |
| F8 | `_gcgoto_entrypoint_4` | `warp_with_camera` | ported | C8 | fixed |
| F9 | `_gcgoto_entrypoint_5` | `warp_with_camera_at_player_height` | ported | C9 | fixed |
| F10 | `_gcgoto_entrypoint_7` | `empty_warp_trigger` | ported (empty) | C10 | fixed |
| F11 | `_gcgoto_entrypoint_8` | `soft_reset` | ported | C11 | fixed |
| F12 | `_gcgoto_entrypoint_9` | `warp_to_code_chamber` | ported | C12 | fixed |
| F13 | `_gcgoto_entrypoint_10` | `warp_to_jade_snake_grove` | ported | C13 | fixed |
| F14 | `_gcgoto_entrypoint_11` | `warp_from_temple` | ported | C14 | fixed |
| F15 | `_gcgoto_entrypoint_13` | `Warps::clear_lock` | ported (the second store dropped) | C15 | fixed |
| F16 | `_gcgoto_entrypoint_14` | `Warps::set_lock` | ported | C16 | fixed |
| F17 | `_gcgoto_entrypoint_15` | `Warps::locked` | ported | C17 | fixed |
| F18 | `_gcgoto_entrypoint_12` | `init_warps` | ported (empty) | C18 | fixed |
| F19 | `_gemarkersDll_entrypoint_1` | `entrance_marker` | ported | C19 | fixed |
| F20 | `_surestart_entrypoint_0` | `restart_as` | ported | C20 | fixed |

Counts: 22 originals (goto 20, entrances 1, restart 1); planned 22,
merged 2 (`_6` into F4, `_3` into F7), split 0, deferred 0, dropped 0.

Forwarders (R-object): 4d F14's `warp_to`, `set_warp_lock`,
`clear_warp_lock`, `soft_reset`, `init_warps`, `entrance_marker`,
`restart_as` and 4b-1's `warp_to_code_chamber`, `warp_to_jade_snake_grove`,
`warp_from_temple`, `empty_warp_trigger` forward to F4, F16, F15, F11,
F18, F19, F20, F12, F13, F14, F10. The callers in wave 5 of `_2`, `_4`,
`_5` and map_exits (U7) of `_0`, `_3`, `_15` call F5, F8, F9, F2, F7, F17
(R-up for wave 5: three methods on F14, named as here).

## 6. The cut

Files `world/transit/goto.rs` (F1 to F18), `world/transit/entrances.rs`
(F19), `world/transit/restart.rs` (F20). No function over 80 lines.

## 7. Idioms

- **The gate (F3).** Nothing while the lock is set. Map 0xCE with exit 4
  first sets the flag 0x503; then the remap (F2); the root's
  `request_warp(map, exit, transition)`; `set_update_enabled(suspend)`;
  the lock to 1.
- **The lagoon remap (F2).** Only map 0xFB: the exit's low halfword is
  looked up in the four lists in order; the first list that holds it
  gives the map (0x1A7, 0x1A8, 0x1A9, 0x1A6); none: the map stays. The
  list bytes are sign-extended and compared with the signed halfword.
- **The warp marker (F6).** With a position: the warp marker (an id of
  `warp_marker_ids`, enabled node props of kind 6) nearest to it by the
  squared distance of the truncated position (L7's search). With a marker
  closer than 1000 (strict, `vec3::distance` of the floats): `AT_MARKER`:
  the camera looks from the main player at the marker's position, F3
  (`suspend` 1), the damage block, the player walks to the marker;
  `MARKER_HEIGHT` and any other id: F8 with the marker's or the player's
  height, the yaw and the distance from the marker's parameter. Without a
  marker in reach: F3 (`suspend` 0).
- **The camera's point (F8).** The XZ offset of length `remap_clamped(distance,
  0, 200, 10, 800)` towards the yaw added to the player's position; the
  camera there at `camera_height`. The player walks to the camera's point.
- **The soft reset (F11).** Only when the hold reports 1.
- **The restart (F20).** The current map is read first. Banjo-Kazooie
  (1): `pop_return_point`. Others: the rows in order; the first with the
  transformation whose home map is 0 or the current map: the respawn map
  and the entrance, entrance 9 instead when the home map is 0x13E or
  0x13F and the flag 0x40A is clear; `push_return_point`. No row: nothing.
- **The entrance marker (F19).** In the special sequence: 1 to 8 give the
  entrance plus 0x7F; else 1 to 0x28 give the entrance; otherwise 0.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | `D_80127194` +0x42C | `Warps::lock` |
| N2 | `D_80800710` to `D_8080073C`, `D_80800740` | `GotoTables::lagoon_exits`, `warp_marker_ids` |
| N3 | 0x24D, 0x24E, 0x24F | `WarpMarkerId::AT_MARKER`, `MARKER_HEIGHT`, `PLAYER_HEIGHT` |
| N4 | `func_8080011C` | `request_unless_locked`; its arguments `suspend_update`, `transition` |
| N5 | `_gcgoto_entrypoint_0` to `_15` | as §5 |
| N6 | `D_808000D0_surestart` | `RestartTable`, `RestartRow` |

## 9. For the specification and the adapter

- **ROM content:** the four lists, the id list and the restart table come
  from the build's data through the loader's adapter (never from the
  decomp's data files).
- **Cases:** each lagoon list hit and a miss, map 0xFB and another; the
  lock set and clear on every entry; the marker at 999.9, 1000 and beyond,
  each id, no marker, no position; parameters with the yaw's top bit and
  the distance at 0, 200 and above; exits 255 and 256 through F7 (R1);
  the hold at 0, 1, 2; Stony and another transformation; every restart
  row's transformation with its home map, the current map elsewhere, the
  cloud huts with the flag set and clear; entrance 0, 1, 8, 9, 0x28, 0x29
  in and out of the special sequence.
- **Stubs and allowed callees:** the root's warp request and return
  points, the session's queries, the player's position and
  transformation, the camera, the walk, the audio and the input are stubs
  recording their arguments; the search is a stub with props as state;
  the temple boss's exit a stub (G1 by `None`).

## 10. Considered and rejected

- **Passing map and exit unpacked in F7:** equal for exits in 0..=255,
  but the original's packing moves the map for larger exits (R1); kept.
- **Keeping the 500-unit reach:** only reachable with a parameter the one
  caller never passes with a position (O5).
- **The lock as `bool`:** the setter stores the caller's byte; the state
  compares as the byte (`u8`), the readers as `bool`.
- **Porting the word beside the lock:** written once, read nowhere (O10).
- **The mapping's `rust_notes` for `gc/goto.c`:** (a) `goto` returning a
  `Result` when a warp is pending: no caller reads a result and the
  original returns nothing; the lock is `Warps::locked` (F17), which the
  callers that care read. (b) `enum WarpMarker` for 0x24D to 0x24F: the
  ids F6 compares come from the ROM's list (T2) and any other id acts as
  `MARKER_HEIGHT`, so the set is open: a newtype with constants (T3, O2).
  (c) Dropping the empty ep7 and ep12: the interface (F14 `init_warps`)
  and 4b-1's trigger table name them as hooks; kept as empty functions
  (F10, F18).
- **The mapping's `rust_notes` for `su/restart.c`: a `const` table of
  twenty rows:** ROM content (R-1.10); the loader fills T5.

## 11. Open questions (ids Q)

- **Q-4dL8-14 (against the interface, F14's docs).** (a) `clear_warp_lock`
  clears the lock and a **word** beside it that nothing reads (dropped).
  (b) `soft_reset` does not warp itself: it sets the listed warp
  transition (1, 2) and fades the music; its two arguments are unused.
  (c) `restart_as` does not warp: it pops or pushes a return point.
  (d) `entrance_marker`'s doc is right.
  **Answered (2026-11-18, P4-13):** the interface corrects F14's docs (`clear_warp_lock` drops an unread word, `soft_reset`), no signature changes.
- **Q-4dL8-15 (demand on 4b-1, the transit root).** Fields of `Transit`
  for its leaves: `warps: Warps` (T1); the ROM tables `goto_tables:
  GotoTables` (T2), `restart_table: RestartTable` (T5) and those of U5
  and U7 (`ChuffyTables`, `MapExitTables`), filled by `bt_game`'s loader.
  **Answered (2026-11-18, P4-04):** demand accepted; 4b-1 adds `Transit`'s fields (`warps`, the goto and restart tables).
- **Q-4dL8-16 (up-calls into wave 5).** `_sutempleboss_entrypoint_0`
  (`environments::mayahem_temple::targitzan_temple`): R-up on the temple
  boss's own environment trait, `TargitzanTempleWorld::temple_boss_exit(
  &mut self, node: NodePropRef) -> Option<(MapId, i32)>` (the trait's name
  (P) until wave 5 names it), `None` where the original writes nothing
  (G1). U5's audio loop goes to 4a's `kit::audio`, U7's tannoy and U8's
  hot pool to their own traits.
  **Answered (2026-11-18, P1-16):** per callee module (R-up, 5-0 §5), against the planner's `TransitUpcalls` (moved to `map_exits.md` §10): the temple boss and the tannoy get their own environment traits, `HotPoolWorld::steam_burst(actor, scale)` is the hot pool's one name, the audio loop goes to 4a's `kit::audio`.
- **Q-4dL8-17 (against L7, `GridWorld`).** `_gccubesearch_entrypoint_5`
  and `_6` take a **list** of ids ending at -1, not an id: proposed
  `nearest_prop_with_ids(&mut self, ids: &[i32], position: &Vec3) ->
  Option<NodePropRef>` (and `_nearby`).
  **Answered (2026-11-18, P2-112):** `ids: &[i32]` in the interface's F12, `nearest_prop_with_ids` and `nearest_prop_with_ids_nearby`.
- Shared: Q-4dL8-5 (G1), Q-4dL8-6 (the O5 of F6).
- **The mapping entries (`gc/goto.c`, `ge/markersDll.c` ep1,
  `su/restart.c`), answered here:** map 0xFB is not in `maps.h`
  (`OLD_LAGOON`, the id the remap replaces; the four lists are T2);
  `FLAG_503` is set by the warp to kickball 3's exit 4 (and by the
  waterfall grill, `ch/waterfall/grill.c`, which reads it: the grill stays
  open once the player reached the area behind it), named by this
  unit's use; ep8's test is bt_input's
  `start_hold_frames_when_ready(0)` compared with 1 (C11). `markersDll`
  ep1 is F19 (the descriptor table itself is 4a's); its special-sequence
  range 1 to 8 gives the entrances 0x80 to 0x87, whose maps are ROM data
  (not checked, §12). `su/restart.c` has no open question.

## 12. Checks

- [x] The C of all 22 functions read in full; each appears once in §5.
- [x] Contract complete; G1 and R1 named, reachability of G1 named.
- [x] Thresholds: the reach (strict `<`), the remap's ends, the entrance ranges in §9.
- [x] Pointers into tables: the node props as `NodePropRef`; the restart rows by index.
- [x] Flags and closed sets: `WarpMarkerId`; the transformations 4c's.
- [x] No `&mut` output (F2 returns the map).
- [x] O9: no stop inside a store sequence.
- [x] No duplicate type (`Warps`, `GotoTables`, `RestartRow`,
      `WarpMarkerId` grepped in `types.toml` and the crates); maps and
      flags as the existing `MapId`, `GameFlag`.
- [x] No function over 80 lines.
- [x] No placeholder name.
- [x] Initialised data: five tables, ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/goto.rs`, `src/entrances.rs`, `TransitCalls` in `src/iface4d.rs`).
- [ ] Not checked: G1's reachability (the maps' trigger props, ROM data);
      which maps use the entrances 0x80 to 0x87 (ROM data).
