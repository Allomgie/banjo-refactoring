# Plan: the cutscene director, the intro's clock and the sequence tables (group 4d L2, unit 1)

> **Progress note (group L2; kept current for a resumed run).**
> Cut (fixed, 6 units, 143 functions): 1 `director.md` (39);
> 2 `anim_seq.md` (22); 3 `anim_cues.md` (14); 4 `character.md` (23);
> 5 `ticker.md` (16); 6 `credits.md` (29).
> Done: the three briefs; the section 3 documents as named (below); the C
> of all 13 TU parts in full, every one of the 143 functions; the
> assembly of the matching build for four functions declared `int`
> without a result (`glcutDll_entrypoint_19`, `glintrosyncDll_entrypoint_0`,
> `func_808000B4_chcredits`, `anseq_entrypoint_9`).
> Declarations: all six units in `workers/p4d/l2/src` (141 aliases; the
> two dropped functions have none); `cargo check` clean (no error, no
> warning).
> Plans written: 1 to 6 (all). Ids: C1 to C143, T1 to T42, F1 to F138
> (unit order). Next: the final report only.
> Questions: Q-4dL2-1 to Q-4dL2-16 (each plan's §11; the group's list in
> §0.4 below).
> Answers applied (2026-11-18): Q-4dL2-1 to Q-4dL2-16, all (catalog
> entries P2-102, P2-56, P2-21, P1-28, P1-05, P2-106, P1-01, P4-26, P2-01,
> P3-17, P3-19, P1-22, P2-127, P2-128, P2-129); declarations follow
> (`director.rs`, `standins.rs`, `ticker`). Open: none.
>
> **Read as section 3 names them:** the stage F record; the interface
> plans 4a, 4b, 4c, 4d (§3.2 row L2, §5.1, §5.2.1 F4, §5.2.3 row 12,
> §5.2.4, §5.5, §7, N17, N18) and 5-0 (`KindBlock`, `KindState`, R-block,
> R-zero, R-local); the root's plan `4b/g4/cutscene.md`; ARCHITECTURE
> §4.3, §4.6, §4.12, §4.14, §4.19 and the decision log D-1 to D-27;
> PORTING_GUIDE §3, §6.1 to §6.8, §7, §8; VERIFICATION §3, §4;
> REVIEW_CRITERIA §4.1 to §4.13, §5; RULES R-0.2, 0.3, 0.5, 1.1, 1.9,
> 1.10, 1.10a, 2.3, 3.6, 4.1 to 4.11, 5.1 to 5.3, 7.4, 8.4; the mapping
> entries of all 13 TU parts (`m4c.py`, saved in
> `workers/p4d/l2/notes/map1.txt`, `map2.txt`).

From `gl/cutDll.c` (28 functions, 289 lines), `gl/introsyncDll.c` (9,
112), `seq/dat.c` (1, 8), `seq/define.c` (1, 4); decomp of the FORK
checkout the helper scripts read. Modules `subsystems::cutscene::{director,
intro_sync, sequence_tables}` (crate `bt_game_core`). The group's section
(§0) and the progress note are in this file. The other units' plans:
`anim_seq.md`, `anim_cues.md`, `character.md`, `ticker.md`, `credits.md`.

## 0. The group (L2)

### 0.1 Shape of the group (R-leaf, R-object)

- The root is 4b-4's `subsystems::cutscene` (`Cutscenes`, `CutsceneState`,
  `CutsceneWorld`). Every L2 function is a free function
  `fn f<W: L2World>(world: &mut W, …)` in its module, a method of a
  leaf's struct where it touches only that struct, or a kind's hook.
- Leaf state in the root (R-field, demands on 4b-4): `director:
  CutsceneDirector` (unit 1), `intro_clock: IntroClock` (unit 1, the part
  +0x43C to +0x44B of `D_80127194`, interface §5.2.3 row 12), `anim_seq:
  AnimSeqState` (unit 2), `credits: CreditsProgress` and `credits_logo:
  LogoRotation` (unit 6). Nothing else of L2 is a global: the rest is kind
  state (`KindBlock` slots, R-local) or the event list (R-object).
- Calls between units go through `CutsceneWorld` (R-leaf: "another leaf
  of the same root that is another unit"); calls inside a unit are direct.
  The methods L2 adds are marked NEW in each unit's §5 and listed in
  `workers/p4d/l2/src/standins.rs`.
- The event list `AnimSequence` (unit 2) is an R-object record: its two
  holders (unit 2's `AnimSlots`, unit 4's `IntroCharacterState`) keep
  `Option<AnimSequence>`; `None` is the original's handle 0 (D-20).
- Five actor kinds (the intro character, the intro camera, the ticker,
  the credits, Chompa's lunch) follow 5-0 and L5's pattern: a getter
  `<kind>_entry<W>() -> ActorInfo<W>` with the original's alias, private
  hooks `(world, actor)`, state in `KindBlock` (R-block) or the local
  (R-local).
- Tables of initialised data stay in the ROM (R-1.10) and are read once at
  boot into one global each (D-18): the intro's start and speed rows, the
  sequence tables, the cue lists, the shake presets, the sound cue rows,
  the character rows, the ticker's rows, the shot records. The cue
  scripts' literals are code (T17 of unit 3).

### 0.2 Shared types

| Type | Unit | What |
|---|---|---|
| `CutsceneDirector`, `DirectorStep` | 1 | the director's record and step (the root's field) |
| `IntroClock` | 1 | the intro's clock (the root's field) |
| `AnimSequence`, `AnimEvent`, `CueAction`, `AnimSeqState` | 2 | the event list (R-object) and its global |
| `AnimSlots` | 2 | the slots' block 0 of a cutscene character |
| `CueCharacter`, `CueSet`, `ShakePreset`, `CueStep`, `CueTemplate`, `RomTimes`, `CueScript` | 3 | the cue scripts (unit 4 uses them for its own cues) |
| `AudioTarget`, `FxCue`, `LightCommand`, `LightOp` | 3 | the cue drivers' arguments |
| `CreditsProgress`, `CreditsMode`, `CreditsStart`, `LogoRotation` | 6 | the credits' progress (the root's fields) |
| real: `ActorInfo<W>`, `ActorHook<W>`, `MessageHook<W>`, `ActorIndex`, `MarkerId`, `Message`, `DisplayList`, `LightId`, `SourceId`, `Rng`, `Vec3` | – | the port's own (`bt_game_core`, `bt_render`, `bt_audio`, `bt_core`) |

### 0.3 Demands of the group

- **On 4b-4 (the root):** the five fields of §0.1 (R-field); the
  forwarding of every NEW method of `CutsceneWorld` to its leaf function
  (units 1 to 6, §5); Q-4dL2-2 (the name and type of ep12, the root's
  `set_cutscene_return_mode`).
- **On the 4d interface (F4):** Q-4dL2-1 (`start_intro_sync` takes a
  map), Q-4dL2-6 (the step methods' names and `sequence_animation`'s
  `set`), Q-4dL2-14 (`start_cutscene_keeping_music`'s keep values).
- **On the port (bt_assets, through the coordinator):** Q-4dL2-3 (a
  setter for `AnimationSettings`' byte, which the intro's clock writes).
- **On L1 (`camera::pod`):** Q-4dL2-10 (the parameters of
  `start_node_camera`, `start_fixed_camera`, and what `set_node_camera_value`
  returns: the intro camera tests it).
- **On L5:** none; unit 4 uses `EffectsWorld::step_sound_for`
  (`_fxstep_entrypoint_15`) as L5 declared it.
- **On L7 and L8:** none beyond the names of Q-4dL2-6; L7's world manager
  calls `start_intro_sync` with the warp's map (Q-4dL2-1).
- **On 4a, 4b (other modules), 4c, the session and wave 5 (R-up):** the
  callees each unit's §2 names by original; where their plans name them
  the plans use that name. `PlayerWorld::set_main_player_control_lock`
  (4c, `func_80090708`) for step 4.
- **On the kind-bit owners (5-0, 4a):** Q-4dL2-11 (neutral views for the
  lifecycle bits 16, 19, 20, the presentation bits 23..20 and the kind
  value; aligned with Q-4dL5-19).

### 0.4 The group's questions

Q-4dL2-1 (interface), 2 (4b-4), 3 (port), 4 (anim seq mark), 5 (flag
name), 6 (interface names), 7 (harness: the busy-wait), 8 ([D] results),
9 ([D] K&R pass-throughs), 10 (L1), 11 (kind bits), 12 (G panics), 13
(the credits' start 2), 14 (interface: keep values), 15 (the cue scripts'
form), 16 (the lights' colour word). Each is written in the §11 of the
unit it arises in; 1 to 3, 5 to 9 and 14 here.

## 1. Summary

The **director** holds the cutscene's record: the cutscene's map, the
map to return to, the cutscene's id, and flags for the music, the
players and the warps. Its six steps start a cutscene (ask for the
change into its map, hold the level's theme, suspend the zone music, set
the "cutscene storage active" flag), park the players while it plays,
end it in place or by a change back to the return map, and give the
players back. Some 150 actors start cutscenes (`start_cutscene`,
`start_cutscene_keeping_music`) and ask whether one runs.

The **intro's clock** keeps the intro in step with its music: the start
stores the CPU's cycle count and the row of the map in a start table;
the wait spins until real time has caught up with the row's scripted
time; the clock's time advances by the ticker's frame time and slows to
a fixed speed from a fixed time on; the scaled frame time (the speed
times the frame time) drives the animation controllers, the paths and
the pod camera; the speed is looked up per map inside the intro's level.

The **sequence tables** map a cutscene script's index to an animation
and a sequence number to a game flag (two ROM tables).

Shape: the record and the clock are fields of the root; the step machine
is one function with one helper per step and two shared helpers; the
entry points are free functions; the root and the F4 trait forward.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "The
record" is `D_801275E8` (T2); "the clock" is `D_801275D0` =
`D_80127194` +0x43C (T3).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_glcutDll`; internal | w `players_parked` | – | none | the word `as u8` (0 or 1) | none | 0, 1 | – | – |
| C2 | `func_8080000C_glcutDll`; internal | w `playing` | – | none | as C1 | none | 0, 1 | – | – |
| C3 | `func_80800018_glcutDll`; C5, C7 to C9, C20, C21 | rw the record | by the step (no default): **1**: playing 0, parked 0, `map_requested` 0, `set_theme_suspended(false)`. **2**: if C3i (the maps differ or `FORCE_CUTSCENE_WARP`): C3g with the cutscene's map; then `set_progress_flag(CUTSCENE_STORAGE_ACTIVE)`; if not `keep_zone_music` and not suspended: `suspend_or_resume_zone_music(1)`, suspended 1; `map_requested` 1. **3**: if the step is 2 and C3i and `parks_players`: parked 1, playing 0, `park_all_players`, `interrupt_all_players(1)`. **4**: parked: `unpark_controlled_member`; clear the storage flag; C3h; `unlock_player` ≠ 0: `set_main_player_control_lock(0)`; playing 0; id 0; clear the force flag. **5**: C3g with the return map; clear the storage flag; C3h; parked: playing 1; id 0; `return_requested` 1; clear the force flag. **6**: playing: `unpark_controlled_member`, parked 0, playing 0, `set_theme_suspended(false)`; `map_requested` and `return_requested` cleared if set. Then the step stored | none | the step stored as a byte | none | steps 1 to 6; each branch | – | – |
| C3g | (helper of C3: steps 2 and 5) | r `hold_theme`, `transition` | `hold_theme`: `set_theme_hold(2)`, `set_theme_suspended(true)`; `map_level(map)` ≠ the current level (`D_8012762C`): `set_keep_level`; `request_warp(map, 0, transition)` | none | – | none | hold and not; level same and not | – | – |
| C3h | (helper: steps 4, 5) | rw suspended | not `keep_zone_music` and suspended: `suspend_or_resume_zone_music(0)`, suspended 0 | none | – | none | – | – | – |
| C4 | `glcutDll_entrypoint_1`; the root (`cutscene_playing`), 4c, framework | r `playing` | – | none | – | none | – | the byte | – |
| C5 | `glcutDll_entrypoint_0`; credits, chuffy, wave 5 | w the record | C3(1); return map := `current_map`; C15(1); parked 0; hold 1; keep 0; suspended 0; transition 0; id 0; unlock 0 | none | the map `as i16` | none | – | – | – |
| C6 | `glcutDll_entrypoint_2`; the session | – | – (empty) | none | – | none | – | – | – |
| C7 | `glcutDll_entrypoint_3`; the session | w the record | `cutscene_hook`; playing 0, parked 0; hold 1; keep, suspended, transition, `map_requested`, `return_requested`, id, unlock 0; step 0; C3(1) | none | – | none | – | – | – |
| C8 | `glcutDll_entrypoint_4`; L7 | r the step | step ≠ 1: C3(6) | none | – | none | idle and not | – | – |
| C9 | `glcutDll_entrypoint_5`; L7 | r the step | step ≠ 1: C3(3) | none | – | none | idle and not | – | – |
| C10 | `glcutDll_entrypoint_6`; ~45 (pod, mumbo, world unlocks, wave 5) | – | C5; C13(map); C26(id); C20 | none | – | none | – | – | – |
| C11, C12 | `glcutDll_entrypoint_8`, `_9`; snapshot, wave 5 | r the maps | – | none | – | none | – | – | – |
| C13, C14 | `glcutDll_entrypoint_7`, `_10`; C10, C28, credits, chuffy, the root | w the map | – | none | the word `as i16` | none | – | the halfword | – |
| C15 | `glcutDll_entrypoint_11`; internal (C5 with 1, C28 with 0) | w `parks_players` | – | none | `as u8` | none | 0, 1 | – | – |
| C16 | `glcutDll_entrypoint_12`; the ticker, the root, wave 5 | w `hold_theme` := the word is 0 | – | none | – | none | 0, not 0 | – | – |
| C17 | `glcutDll_entrypoint_13`; none | w `keep_zone_music` := the word is 0 | – | none | – | none | 0, not 0 | – | – |
| C18 | `glcutDll_entrypoint_14`; the ticker | w `transition` | – | none | `as u8` | none | – | – | – |
| C19 | `glcutDll_entrypoint_15`; wave 5 | w `unlock_player` | – | none | `as u8` | none | – | – | – |
| C20 | `glcutDll_entrypoint_16`; C10, C28, credits, chuffy, wave 5 | – | C3(2) | none | – | none | – | – | – |
| C21 | `glcutDll_entrypoint_17`; ~many (pod, credits, intro, wave 5) | r the return map | `current_map` = return: C3(4), C3(1); else C3(5) | none | – | none | both | – | – |
| C22 | `glcutDll_entrypoint_19`; ~50 (world unlocks, wave 5) | r the id | ids equal: `in_cutscene`; else **false** (no return path in the C; the matching build's assembly returns the comparison, Q-4dL2-8) | none | – | none | equal and not | – | – |
| C23 | `glcutDll_entrypoint_20`; ~100 (credits' lunch, golden goliath, wave 5) | r the id | `in_cutscene`; id 0x8C or 0x8A | none | – | none | each | – | – |
| C24 | `glcutDll_entrypoint_21`; chuffy | – | `set_progress_flag(FORCE_CUTSCENE_WARP)` | none | – | none | – | – | – |
| C25 | `glcutDll_entrypoint_18`; the ticker, auto spawn, door | r the id | – | none | – | none | – | – | – |
| C26 | `glcutDll_entrypoint_22`; C10, C28, credits, chuffy | w the id | – | none | `as i16` | none | – | – | – |
| C27 | `glcutDll_entrypoint_23`; wave 5 (2) | r the maps | the maps differ and `current_map` = the cutscene's | none | – | none | each | – | – |
| C28 | `glcutDll_entrypoint_24`; credits, ticker, world unlocks, wave 5 | rw the record | saves the return map, id, hold, keep, transition, suspended; C5; C15(0); restores the four flags; id := the saved if the argument is -1, else the argument; C13(map); return map := the saved if -1, else the argument; C20; parked 1 | none | the -1 tests on the unsigned word; stores `as i16` | none | -1 and not, each | – | – |
| C29 | `func_80800000_glintrosyncDll`; C31 | r the start rows (ROM, 11) | – (the decompiler's unrolled search is one loop) | none | – | none | found, not | the rows by symbol | – |
| C30 | `func_808000BC_glintrosyncDll`; C32 | r the counter | `cycle_count`; the difference with the wrap handled, in microseconds (× the cycle's constant) | **one conversion** (float to unsigned, `truncate_to_u32`) | – | the counter's wrap | wrapped and not | – | – |
| C31 | `glintrosyncDll_entrypoint_0`; L7 (the world manager's warp, with the warp's map) | w the clock's start count, step | `cycle_count`; C29(map) | none | – | none | found, not | the result register holds the step; the caller ignores it (Q-4dL2-8) | – |
| C32 | `glintrosyncDll_entrypoint_1`; L7 | rw the clock's time | step set: target = (the row's time − time) × 1e6, 0 if negative; spins while C30 < target; time += C30 / 1e6 | **one conversion** (`truncate_to_u32` of the target) | – | none | no step; negative; positive | – | the spin's count of reads (Q-4dL2-7) |
| C33, C34 | `glintrosyncDll_entrypoint_2`, `_3`; the ticker; none | rw the clock's time | – | none | – | none | – | – | – |
| C35 | `glintrosyncDll_entrypoint_4`; the ticker | rw time, speed | time < 364.5 and time + delta ≥ 364.5: speed := 0.86; time += delta | none | – | none | the band at 364.5 (below, at, crossing, above) | – | – |
| C36 | `glintrosyncDll_entrypoint_5`; bt_render's animation (`intro_sync_delta`), 4b paths, pod, zoombox, transition | r speed | `main_transition_active` ? `delta` : `unclamped_delta`; × speed | none | – | none | both | – | – |
| C37 | `glintrosyncDll_entrypoint_6`; L7 (`gs/worldDll`) | w the intro byte (+0x44C), speed | `map_level` [D: called without its argument; the map passes through, Q-4dL2-9] = 0xD → the byte 1 else 0 (`set_intro_level_flag`); speed 1.0; byte set: the first speed row with the map | none | – | none | in the level and not; found and not | the byte in bt_assets (Q-4dL2-3); rows by symbol | – |
| C38 | `seqdat_entrypoint_0`; L8 (spline node, cs) | r the table (ROM, 256) | not `suppress` (the C's `set` = 0): the entry; else 0 (Q-4dL2-6) | **the row** past the table (G panic "sequence animation index outside the table", Q-4dL2-12) | – | none | set and not; 0, 255, 256 | the table by symbol | – |
| C39 | `seqdefine_entrypoint_0`; L8 (1EAF950, cs) | r the table (ROM, 72) | the entry | **the row** (G panic "sequence flag index outside the table") | – | none | 0, 71, 72 | the table by symbol | – |

Exceptions to O6, O7: none. The [D] notes: C22, C31 (Q-4dL2-8); C37
(Q-4dL2-9).

## 3. State (ids T…)

| Original | Fields | Port |
|---|---|---|
| `D_801275E8` (0x11 bytes) | maps, id, eleven bytes | T2 `CutsceneDirector`, root field `Cutscenes::director` |
| `D_80127194` +0x43C..+0x44B | start count, step, time, speed | T3 `IntroClock`, root field `Cutscenes::intro_clock` |
| `D_80127194` +0x44C (`D_801275E0`) | the intro byte | bt_assets' `AnimationSettings` (Q-4dL2-3); not in T3 |
| the start rows, speed rows, the two sequence tables | ROM | one global each (D-18), read by symbol |

## 4. Types (ids T…)

- **T1 `DirectorStep`** (fixed): an enum of seven (0 to 6): every writer
  stores a literal (O2). Names (N1): `Cleared`, `Idle`, `EnterMap`,
  `Play`, `EndHere`, `ReturnMap`, `CleanUp`.
- **T2 `CutsceneDirector`** (fixed): pub fields (O11). Booleans (O1:
  every writer stores 0 or 1): `players_parked` (+6), `parks_players`
  (+7), `playing` (+9), `hold_theme` (+0xA), `keep_zone_music` (+0xB),
  `map_requested` (+0xC), `return_requested` (+0xD),
  `zone_music_suspended` (+0xF). Bytes as stored: `unlock_player` (+0xE,
  wave 5 stores any value; step 4 tests it), `transition` (+0x10, passed
  on as the warp's transition; preferred `u8` over `bool` since it is a
  value, not a test). Maps `MapId`, the id `i16`.
- **T3 `IntroClock`** (fixed): `start_count: u32`, `step: Option<u8>`
  (O4: one test, `>= 0`), `time: f32`, `speed: f32`.
- **T4, T5** `IntroStartRow`, `IntroSpeedRow` (fixed): the ROM rows.

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/director.rs` with the original's alias.

| F | Name | C | Note |
|---|---|---|---|
| F1, F2 | `CutsceneDirector::set_players_parked`, `set_playing` | C1, C2 | methods (touch only the record) |
| F3 | `set_step(world, DirectorStep)` | C3 | split (§5.4: about 90 lines): `match` calling F3a to F3f; shared helpers F3g `warp_for_cutscene`, F3h `resume_zone_music`, F3i `warp_needed` |
| F4 | `CutsceneDirector::playing` | C4 | the root's `cutscene_playing` forwards |
| F5 to F9 | `reset_cutscene_director`, `prepare_cutscene_director` (NEW), `clear_cutscene_director` (NEW), `clean_up_cutscene`, `begin_cutscene_play` (the interface's `cutscene_step_6`, `cutscene_step_3`, renamed: Q-4dL2-6) | C5 to C9 | |
| F10 | `start_cutscene` | C10 | |
| F11, F12 | `CutsceneDirector::cutscene_map`, `return_map` | C11, C12 | `cutscene_return_map` NEW in `CutsceneWorld` |
| F13 to F21 | `set_cutscene_map`, `set_cutscene_return_map`, `set_cutscene_parks_players` (NEW), `suppress_theme_hold(suppress: bool)` (the root's `set_cutscene_return_mode`, renamed: Q-4dL2-2), `set_keep_zone_music` (NEW), `set_cutscene_transition` (NEW), `set_cutscene_unlock` (NEW), `request_cutscene_map`, `end_cutscene` | C13 to C21 | |
| F22, F23 | `cutscene_runs`, `ending_cutscene_runs` | C22, C23 | the root's |
| F24 | `force_cutscene_warp` (NEW) | C24 | |
| F25 | `CutsceneDirector::cutscene_id` | C25 | |
| F26 to F28 | `set_cutscene_id`, `in_cutscene_map` (NEW), `start_cutscene_keeping_music(cutscene_map: MapId, return_map: Option<MapId>, cutscene: Option<i32>)` (Q-4dL2-14) | C26 to C28 | |
| F29, F30 | `intro_row_of`, `micros_since` | C29, C30 | private |
| F31 to F37 | `start_intro_sync(map: MapId)` (Q-4dL2-1), `wait_for_intro_step`, `set_intro_time` (NEW), `intro_time` (NEW), `advance_intro_clock` (NEW), `scaled_frame_time`, `set_intro_speed_for` | C31 to C37 | |
| F38, F39 | `sequence_animation(index: i32, suppress: bool)` (Q-4dL2-6), `sequence_flag` | C38, C39 | |

Counts: 39 planned; merged 0; split 1 (F3); deferred 0; dropped 0.

## 6. The cut

| Unit | Modules (functions) | Lines of C |
|---|---|---|
| 1 `director.md` | director (28), intro_sync (9), sequence_tables (2) | 413 |
| 2 `anim_seq.md` | anim_seq (12), anim_sequence (10) | 200 |
| 3 `anim_cues.md` | anim_cues (8), cue_drivers (6) | 1316 |
| 4 `character.md` | intro::character (23) | 1343 |
| 5 `ticker.md` | intro::camera (5), intro::ticker (11) | 496 |
| 6 `credits.md` | credits (22), credits::chompas_lunch (7) | 502 |

Units follow the call graph: the director and the clock are called by
the same callers; the event list and its holder's slots are one object;
the cue scripts and the drivers they push are one unit; each actor kind
group stands alone.

## 7. Idioms

- The step machine is a `match` on `DirectorStep` (§5.4); the order of
  the stores inside each arm is the original's (O7).
- C28's save and restore keeps the original's order: the saved values are
  locals; the -1 tests become `if let Some(map) = return_map` and the
  same for `cutscene` on the `Option` arguments (Q-4dL2-14).
- C30's microseconds: the wrap of the counter by `wrapping_sub`; the
  float conversion through `truncate_to_u32` (PORTING_GUIDE §6).
- C32's spin stays a loop over `CpuClockWorld::cycle_count` (Q-4dL2-7).
- Tables: `fn intro_start_rows() -> &'static [IntroStartRow]` over a
  `OnceLock` filled from the ROM (D-18).

## 8. Names (ids N…)

- **N1** the steps (T1); "director" and "step" per the interface's N17.
- **N2** "intro's clock" for the block, `scaled_frame_time` per N18.
- **N3** `FORCE_CUTSCENE_WARP` for flag A52 (P, Q-4dL2-5).
- **N4** the NEW methods: `prepare_cutscene_director` (P: empty, the
  session calls it), `clear_cutscene_director`, `cutscene_return_map`,
  `set_cutscene_parks_players`, `set_keep_zone_music`,
  `set_cutscene_transition`, `set_cutscene_unlock` (P: what step 4's
  unlock means is the player's), `force_cutscene_warp`, `in_cutscene_map`,
  `set_intro_time`, `intro_time`, `advance_intro_clock`.
- **N5** `clean_up_cutscene` (F8) and `begin_cutscene_play` (F9), the
  interface's `cutscene_step_6` and `cutscene_step_3` renamed (Q-4dL2-6);
  `suppress_theme_hold` (F16), the root's `set_cutscene_return_mode`
  renamed (Q-4dL2-2).

## 9. For the specification and the adapter

- The adapter maps `D_801275E8` to T2 byte by byte and back; T1 from the
  byte (a byte above 6 does not occur: every writer is a literal).
- The clock: the adapter maps +0x43C to +0x44B to T3; −1 ↔ `None`; the
  byte +0x44C to bt_assets' `AnimationSettings`.
- Stubs: the world functions of §2 (music, progress, transit, the
  player's lock, the root's park functions, `cycle_count`).
  `cycle_count` is a counter stub (VERIFICATION §3, I23: `value` with
  `per_call` and `step = [low, high]`), so C32's spin with a target above
  0 ends and is built, with the target 0 cases (Q-4dL2-7).
- DEVIATIONS: the G panics of C38 and C39 (the sequence tables'
  indices), each a row marked as a glitch candidate (P1-22); domain
  unsettled: the indices come from path and spline node data (ROM), data
  driven, not walked (case check Q-4dL2-12 (e)).

## 10. Considered and rejected

- Steps as a newtype with constants: rejected, the set is closed (O2).
- `transition: bool`: rejected (preferred `u8`): it is passed on as a
  number.
- The spin replaced by a sleep or the frame pacer: rejected as the
  default; the clock trait keeps the original's semantics (Q-4dL2-7).
- The intro byte in T3: rejected, bt_assets already owns it (one
  representation; Q-4dL2-3).

## 11. Open questions

- **Q-4dL2-1 (against the 4d interface F4).** `start_intro_sync`'s
  argument is the map the world manager warps to (`D_80127630`'s
  `field10`), and C29 looks the map up in the start rows. Recommended:
  `start_intro_sync(&mut self, map: MapId)`. Not data-driven beyond the
  warp's map.
  **Answered (2026-11-18, P2-102):** `start_intro_sync(map: MapId)`, L2's signature; 4b-1 and 4b-4 follow.
- **Q-4dL2-2 (against 4b-4).** The root's `set_cutscene_return_mode(mode:
  i32)` is ep12: it stores the theme's hold as "the word is 0". The root
  (`D9240`) and the ticker pass 1, wave 5 a literal. Recommended:
  `suppress_theme_hold(&mut self, suppress: bool)` (O1: only tested).
  **Answered (2026-11-18, P2-56):** renamed to `suppress_theme_hold(bool)`; the callers pass a flag.
- **Q-4dL2-3 (against the port, bt_assets, through the coordinator).**
  `D_801275E0` (+0x44C of the block) is `AnimationSettings::
  default_mode_flag`; its doc says nothing writes it, but ep6 (C37)
  writes it with "the map is in the intro's level". Recommended: a setter
  on `AnimationSettings` (`set_default_mode_flag(u8)`) reached through a
  world trait (`AnimationSettingsWorld::set_intro_level_flag` in the
  stand-ins), and the doc corrected; L8's loader already copies the byte.
  **Answered (2026-11-18, P2-21):** a setter is added in `bt_assets` and its doc fixed; L2 reaches it through `AnimationSettingsWorld::set_intro_level_flag`.
- **Q-4dL2-5 (to 4b's flag list).** Flag A52 is unnamed; it forces the
  warp of steps 2 and 3 when the maps are equal. Proposed
  `FORCE_CUTSCENE_WARP` (P).
  **Answered (2026-11-18, P1-05):** 4b-4 declares the constant in `GameFlag` under L2's name, kept as (P) until the owner confirms it.
- **Q-4dL2-6 (against the 4d interface F4).** The interface's
  `cutscene_step_6` and `cutscene_step_3` (P) could be `clean_up_cutscene`
  and `begin_cutscene_play`; `sequence_animation`'s `set` is only tested
  (O1), recommended `suppress: bool`.
  **Answered (2026-11-18, P2-106):** accepted: F8 and F9 are `clean_up_cutscene` and `begin_cutscene_play`, and `sequence_animation` takes `suppress: bool`.
- **Q-4dL2-7 (harness).** C32 spins on the cycle counter; a stub whose
  value changes from call to call is "Not built" (VERIFICATION §4). Asked:
  whether the runner gets a counter stub that advances per call; else the
  spin's positive targets stay unverified. The port keeps the spin over
  `CpuClockWorld::cycle_count` (R-4.6: the pacer can supply it).
  **Answered (2026-11-18, P1-01):** the runner's counter stub (I23, `step = [low, high]`) is built; C32's positive targets are verified (§9).
- **Q-4dL2-8 ([D] results).** C22: no return path when the ids differ;
  the matching build returns the comparison (false). C31: declared `int`
  without a return; the register holds C29's result; the caller ignores
  it, the port returns nothing. The porter confirms both from
  `oracle_build/us`.
  **Answered (2026-11-18, P4-26):** the porter confirms C22, C31 and the other "no return value" cases against `oracle_build/us` before porting (the planner read the decomp build).
- **Q-4dL2-9 ([D] K&R pass-throughs, the whole group).** C37 calls
  `map_level` without its argument: the map passes through the first
  argument register. The same in unit 2 (`chanim_entrypoint_0` to `_2`:
  the marker), unit 3 (`inantab_entrypoint_0`: both words to
  `set_map_part`), unit 4 (`func_808000FC_chintrochar`: the actor), unit
  5 (`func_80800254_chintroticker`: the actor). The plans take the
  pass-through as the argument; the porter confirms from the assembly.
  **Answered (2026-11-18, P2-01):** the porter reads each site in `oracle_build/us`; a register that passes through becomes an explicit parameter with the caller's value, as the plans take it.
- **Q-4dL2-14 (against the 4d interface F4).** `start_cutscene_keeping_music`
  tests `return_map` and `cutscene` once each for -1 (O4). Recommended:
  `Option<MapId>` and `Option<i32>`.
  **Answered (2026-11-18, P2-106):** accepted: `return_map: Option<MapId>` and `cutscene: Option<i32>`.

## 12. Checks

- Each step's branches (C3) with the maps equal and different, the force
  flag set and not, the suspend flags both ways.
- C28 with -1 and not for each argument; the restore of the four flags
  after C5's reset.
- C35 at the band 364.5: time below with the sum below, equal, above;
  time at and above.
- C36 with the transition active and not.
- C37 inside the intro's level (found and not) and outside.
- C38, C39 at the table's last row; the row after is a G panic.
- C22 with the ids equal and different.
