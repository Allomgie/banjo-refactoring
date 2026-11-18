# Plan: the intro's camera and ticker (group 4d L2, unit 5)

From `ch/intro/cam.c` (5 functions, 237 lines) and `ch/intro/ticker.c`
(11, 259). Modules `subsystems::cutscene::intro::{camera, ticker}`
(crate `bt_game_core`). The group's section and the progress note:
`director.md`.

## 1. Summary

The **intro camera** is an actor placed in the story cutscene maps
(0xA1 to 0xAC, 0x17E, 0x18B to 0x199). Its first update stores the map
in its kind value and starts the pod's node camera; each frame it asks
the node camera whether it has reached each of the map's cue times (code
literals) and plays the matching sound cue without a position (unit 3).

The **ticker** is the story sequence's clock and chain: its first update
resets the intro's clock on one map, sorts the map into a group (plain,
attract, intro, two story groups, ending) stored in the actor, sets the
group's story flags, marks itself for a "keeping" chain in cutscene 0x68,
and starts the map's music and effect. Each frame it follows the chain
table when progress flag 0 is set (warps to the next map, or a cutscene
start that keeps the music), lets the player skip (a button held), and
advances the intro's clock by the frame time. At the chain's end it sets
the group's end flags and returns to the front end, ends the cutscene or
warps on by group.

Shape: two kinds (5-0), hooks private; the ticker's group is a newtype
in the presentation bits; its two clocks are the local (R-local); the
camera's per-map cue lists are a code table.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
group" is presentation bits 23..20 (`unk79_4`); "the kind value" is ids
bits 8..0 (Q-4dL5-15). The ROM rows: the music rows (15), the group's
front-end values (6), the clock's reset map (1), the chain rows (28).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C99 | `func_80800000_chintrocam`; first update | w the kind value; r the actor's float +0x48 | `current_map` (low nine bits); `main_enter_pod_with_node_camera(the marker, None, the float as int, 0x6822)` (L1's G14, P3-17) | **one conversion** (`truncate_to_i32` of +0x48) | the map's nine bits | none | – | – | the result of the start |
| C100 | `func_80800054_chintrocam`; on remove | – | – (empty) | none | – | none | – | – | – |
| C101 | `func_8080005C_chintrocam`; update | r the kind value | by map: per check in order, `main_node_camera_passed(time)` (L1's G17, P3-17) true: `cue_audio(marker, cue, FLAT)` (unit 3); 0x196 runs its list, then 0x17E's (= 0x199's) | none | – | none | each map; other | – | – |
| C102 | `func_808008EC_chintrocam`; message hook | – | – (0) | none | – | none | – | – | – |
| C103 | `chintrocam_entrypoint_0`; registry | – | – (the descriptor) | none | – | none | – | the descriptor's data | – |
| C104 | `func_80800000_chintroticker`; C108 | the music rows | every row with the current map: music ≠ -1 and the theme's test (`func_800FCCD4`): the start (`func_800FCAE0(music, 0, 12000)`), `func_800FCA90`; effect ≠ -1: `func_800FC6B0` | none | – | none | each | rows by symbol | – |
| C105 | `func_808000B0_chintroticker` [D: K&R]; C108 | w the group | the group by map (literals: 0x167 and others 0; 0x18B 1; 0xA1 to 0xAC 2; 0x17E, 0x18C to 0x190 3; 0x192 to 0x195, 0x197 to 0x199 4; 0x191, 0x196 5); the group's ROM value ≠ 0: `gcfrontend` 9 with it; `true` | none | – | none | each group | – | – |
| C106 | `func_80800188_chintroticker` [D: K&R]; C108 | the group | map 0xA1, 0x18B, 0x18E, 0x194 or 0x196: group 1: the controller error (`controller_error`) → `chattract` 1(3); 2: set 0x578; 3: clear 0x360, 0x3B; 4: set 0x360, clear 0x3B, 0x578 | none | – | none | each | – | – |
| C107 | `func_80800254_chintroticker` [D: K&R, called without the actor; Q-4dL2-9]; C110 | the group | 2: clear 0x578; 3: set 0x360, clear 0x3B; 4: clear 0x360, set 0x3B, clear 0x1A5, set 0x578 | none | – | none | each | – | – |
| C108 | `func_808002DC_chintroticker`; first update | the local | the reset map: `set_intro_time(0)` (unit 1); C105 false: removed (never: C105 is `true`); C106; `cutscene_id` = 0x68: lifecycle bit 20 := 1; C104; both clocks 0 | none | – | none | each | – | – |
| C109 | `func_808003BC_chintroticker`; on remove | – | – (empty) | none | – | none | – | – | – |
| C110 | `func_808003C4_chintroticker` [D: K&R]; C111 | the group | C107; replay (`in_replay_mode`): `gcfrontend` 10, `set_update_enabled(1)`; `in_cutscene`: `suppress_theme_hold(true)` (Q-4dL2-2), `end_cutscene`; else 2: `request_warp(0xAF, 4, 1)`; 1: `gsattract` 5(0) (falls into 3: nothing); 4: `request_warp(0x160, 4, 1)`; 5: `gcfrontend` 13 | none | – | none | each | – | – |
| C111 | `func_808004A8_chintroticker`; C112, C113 | lifecycle bit 20 | not `warp_pending`: next ≥ 0: bit 20: `set_cutscene_transition(1)`, `start_cutscene_keeping_music(next, None, None)` (Q-4dL2-14); else `request_warp(next, 0, 1)`; next < 0: C110 | none | – | none | each | – | – |
| C112 | `func_80800530_chintroticker`; C113 | the chain rows | the map's first row; from it, the first row (itself or after) with a negative next: C111 with it | none | – | none | found, not; an ending row, none | – | – |
| C113 | `func_808005AC_chintroticker`; update | the local | `replace_progress_flag(0, false)`: every chain row with the map: C111(next); group 1: flag 0xD56, not `warp_pending`, `start_hold_frames_when_ready(0)` = 1: `gcfrontend` 10; other groups: `hold_frames(0, 1)` = 1: C112; `advance_intro_clock(unclamped_delta)` (unit 1); unclamped += `unclamped_delta`; clock += `delta` | none | – | none | each group; flag 0 set and not | – | – |
| C114 | `chintroticker_entrypoint_0`; registry | – | – (the descriptor: update C113, first update C108, on remove C109, `func_80105834`, `func_8010A730`, `func_80107C2C`) | none | – | none | – | the descriptor's data | – |

Exceptions to O6, O7: none. C112 is the decompiler's goto loop: one
`position` and one forward scan (O7: no stores).

## 3. State (ids T…)

No globals. The ticker's local (+0x28, +0x2C) is T30 (R-local). ROM rows
by symbol (D-18).

## 4. Types (ids T…)

- **T28 `CameraCue { time, cue }`** (fixed): code literals; per map a list
  of lists (the fall-through as concatenation).
- **T29 `TickerGroup(u8)`** (fixed): newtype with six constants (O2:
  stored into a kind bit field; any nibble could be read).
- **T30 `TickerLocal { elapsed_unclamped, elapsed }`** (preferred names).
- **T31 `TickerMusicRow`**, **T32 `ChainRow`** (fixed).

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/ticker.rs`. No NEW method; calls to unit
1 (`set_intro_time`, `advance_intro_clock`, the director's methods) and
unit 3 (`cue_audio`) through `CutsceneWorld`.

| F | Name | C |
|---|---|---|
| F94 to F98 | `intro_camera_first_update`, `intro_camera_on_remove`, `intro_camera_update` (+ F96a `run_camera_cues`, F96b `camera_cues`), `intro_camera_on_message`, `intro_camera_entry` | C99 to C103 |
| F99 to F109 | `start_ticker_music`, `set_ticker_group`, `set_start_flags`, `set_end_flags`, `ticker_first_update`, `ticker_on_remove`, `finish_chain`, `go_to_next`, `skip_chain`, `ticker_update`, `intro_ticker_entry` | C104 to C114 |

Counts: 16 planned; merged 0; split 1 (C101: about 210 lines into a
code table and a loop); deferred 0; dropped 0.

## 6. The cut

One unit: the two kinds of the intro's maps with the same callees.

## 7. Idioms

- C101's lists keep the original's order of checks (each check calls the
  pod's method; the call is observable).
- C105's `match` on map ranges with `|` and `..=`.
- C110's fall-through from group 1 into 3 is an arm that does the attract
  call and nothing else.

## 8. Names (ids N…)

- **N9** the groups (P): `PLAIN`, `ATTRACT`, `INTRO`, `STORY_A`,
  `STORY_B`, `ENDING`; "chain" for the map sequence.

## 9. For the specification and the adapter

- The adapter maps the group to the presentation bits and the local's
  two floats.
- Stubs: the pod, the music, progress, input, transit, front end,
  attract, session functions; units 1 and 3's methods.

## 10. Considered and rejected

- `TickerGroup` as an enum: rejected, the field is a kind's nibble
  (O2: a newtype with constants).
- C105's `bool` result dropped: rejected, C108 tests it (kept, always
  `true`).

## 11. Open questions

- **Q-4dL2-10 (to L1, `camera::pod`).** `start_node_camera(node, target,
  argument, flags)` (P) is called with (the actor's marker word, 0, a
  node from the actor's float, flags) here and by the credits; the
  credits call `start_fixed_camera` the same way. And
  `set_node_camera_value(f32) -> i32` [D] is tested as a condition with a
  camera time (52 times): asked whether it returns "the camera has
  reached the time" (recommended `node_camera_reached(time) -> bool`).
  **Settled (2026-11-18, P3-17):** L2 uses L1's names: `capod_entrypoint_13` is `main_enter_pod_with_node_camera`, `_17` is `main_node_camera_passed` (a `bool`), `_14` is `main_release_pod`, `_21` is `main_enter_pod_with_fixed_camera`; L1 owns the pod.

## 12. Checks

- C101: every map; 0x196's concatenation; other maps.
- C105: each group's maps and a map outside.
- C111: warp pending; next ≥ 0 with and without bit 20; next < 0.
- C112: the map not found; found with an ending row; without.
- C113: flag 0 set and not; group 1's conditions; the skip.
