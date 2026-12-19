# Plan: bt_game::session — main loop, game modes, game start (from core1/1E29B60.c, core2/1E80A70.c (session part), overlays/gc/game.c, overlays/co/section.c; decomp dd255b2)

> **Answers applied (2026-12-19):** the author answered Q-61-1 to Q-61-11; each question of the group carries its answer line.

## Progress note (group 6-1)

- **Cut into units** (§6 below has the reasons): `session.md` (this: the
  session's root, main loop, game modes, `session::game_init`,
  `session::start_maps`; 26 functions), `session_special_sequence.md` (17),
  `session_setup.md` (31), `multiplayer.md` (21), `replay.md` (20),
  `attract.md` (15). Total 130.
- **Read in full:** the ten TUs of the group (`core1/1E29B60.c`,
  `core2/1E80A70.c` whole file, `core2/1E831D0.c`, `core2/1EAD060.c`,
  `gc/game.c`, `co/section.c`, `gc/statusDll.c`, `gc/frontend.c`,
  `gs/attract.c`, `ch/attract.c`); the hand-written `asm/core1/1E35920.s`
  (Q-6-9, read only); the documents listed in the group report.
- **Done:** all six unit plans; declarations in `workers/p6/g6_1/src/`
  (`cargo check` clean, CARGO_BUILD_JOBS=2); the group report (end of
  this file).
- **Next:** nothing in this group's scope; the coordinator's actions are
  in the group report.
- **Port used for committed names:** the live port `banjo-refactoring`
  (files only) and the live `mips-runner`; the snapshot `af49620` for the
  scratch crate's dependencies.

## 1. Summary

The session's root: the state `Session` (6-0 T1) and its traits; the main
loop of `core1` (boot, the per-frame step that B-4 drives, the main mode
and its pending switch, the start map); the game-mode machine of `core2`
(set the game mode with its transitions, start and shut down the game,
the per-frame game update with the warp handling, the pause delay and the
timer); the game's subsystem init and shutdown (`gc/game.c`, module
`session::game_init`); the two start maps (`co/section.c`,
`session::start_maps`). Shape: free functions generic over a bundle of
service traits (4b's pattern, 5-0 K3), state in `Session` (behind
`SessionState`) and in 4b's `GameCore` (behind `ManagerWorld::game()`),
platform calls behind `PlatformWorld` (6-0 F6), the frame draw behind a
hook (Q-6-13). This unit also does the three renames of Q-6-3, declares
`ReplayEntry` and `SequenceKind` in `bt_game_core::session` and adds the
26 methods of 6-0 F2 to `SessionWorld`.

## 2. Contract (ids C1…)

Columns: original → callers; reads (r) / writes (w); calls in order; stop
points; raw values; wraps; argument domain; adapter / not observable.
"GC" is `GameCore` (`D_80127630`), "ML" `Session::main` (T2).

| C | Original → callers | r / w | Calls (in order) | Stops | Raw | Wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `func_8001207C` → C2, C7 | – | `SlotTable::flush_deferred` | none | – | none | – | – |
| C2 | `func_8001209C(mode)` → C5, C7 | r/w ML.main_mode | `wait_for_graphics` (F6), `clear_framebuffers` (F6), [if old mode GAME] C13, C1, [if new mode GAME] C14 with ML.start_map | none | main mode stored as given | none | {0, 1} | ML as `D_80043380`, `D_800459CC` |
| C3 | `func_80012134` → none | w ML.start_map, ML.pending | C26, C11, C9(GAME) | none | – | none | – | K&R `int` without return: unit |
| C4 | `func_80012164` → none | as C3 | C25, C11, C9(GAME) | none | – | none | – | as C3 |
| C5 | `func_80012214` → C8 (boot) | w ML.main_mode, frame counter | F6 boot calls (§5.3, in order), `FrameArenas::start`, `AgedCache::reset`, cache `init`, `set_multiplayer_defaults` (F3), `TransitionPool::forget_all`, `init_population`, `clear_step_again`, C26, C11, C2(GAME) | none | – | none | – | dropped calls: §5.4; the two marker words written at boot: none (T1-x) |
| C6 | `func_800123BC` → C7 | – | C16; [if it answered true] the frame draw hook (Q-6-13); `end_frame` | none | – | none | – | K&R `s32` without return: unit |
| C7 | `func_800123F4` → C8 (B-4's step) | r ML.main_mode, ML.pending; r GC.mode; w frame counter, ML.pending | C1; frame counter advance unless (main mode GAME and game mode paused); [main mode GAME] C15; `InputState::update`; rumble `advance_elapsed`; [main mode GAME] C6; `service_copy_protection` (F6); [pending] C2(pending − 1), clear | none | – | frame counter: as `FrameCounter::advance` | – | the overlay ageing call and the code check are dropped (§5.4); the order of the remaining calls is the original's |
| C8 | `func_800124EC` → thread entry | – | C5, then C7 forever | the endless loop | – | none | – | dropped: B-4's driver is the loop (F8) |
| C9 | `func_80012520(mode)` → C3, C4 | w ML.pending | – | none | mode + 1 stored | none | {GAME} | K&R `int` without return: unit |
| C10 | `func_80012530` → C7, `core1/tidy.c` (dropped) | r ML.main_mode | – | none | – | none | – | – |
| C11 | `func_8001253C(map)` → C3, C4, C5 | w ML.start_map | – | none | – | none | the two start maps | K&R `s32` argument |
| C12 | `func_800A759C(mode, fade_in)` → C14, C16, 4b transit, `SessionWorld` | r/w GC.mode; r GC.warp's transition entry (T4-b); w GC.pause_delay | [leaving playing not to paused, or paused not to playing] `TimedCalls::clear`; [leaving paused for not playing] `close_pause_menu`; [leaving special sequence] `special_sequence::end`; store; by new mode: loading → `set_world_state(LOADING)`; special sequence → `special_sequence::start`, then as playing; playing → [old not paused] `set_world_state(PLAYING)`, [fade_in and transition entry 0] `TransitionPool::start_main_entry`, pause delay := 0; paused → `set_update_enabled(0)`, `InputState::update`, `open_pause_menu` | none | mode stored as given (halfword) | none | {2, 3, 4, 5}; fade_in {0, 1, a queued byte, a warp's transition} | GC as 4b; the fall-through of special sequence into playing is one arm calling the other (§7) |
| C13 | `func_800A7B24` → C2 | – | C12(LOADING, 0), (tidy: dropped), `PrintState::initialise`, `TimedCalls::clear`, settings `release`, `unload_map(false)`, `release_map(false)`, `leave_level`, C24, `PoseCache::free_all`, `Music::shut_down_tracks`, sfx `shut_down`, `SplitScreen::shutdown`, `ViewContext::clear` (second), `clear_cutscene_director` | none | – | none | – | K&R `int` without return: unit |
| C14 | `func_800A7BB8(map)` → C2 | w GC (warp request fields, queued mode, its fade, memory purged, carried over, mode, timer) | `set_spawn_after_load(1)`, the stores, `clear_keep_level`, progress `clear_global`, `clear_extra`, `settings_image_len`, `load_settings`, `image_len`, `reset_setup`, `ViewContext::clear` (first), `SplitScreen::init`, sfx `init`, `Music::start_tracks`, `prepare_cutscene_director`, `reset_elapsed`, `FontTable::build_glyph_map`, `fill_default_gradient`, (tidy: dropped), settings `start`, `PoseCache::initialise`, `Rng::reset_primary`, `release_frame_sync` (F6), FrameTime `reset`, `clear_attract_playlist` (F3), `Markers::reset_numbers`, C23(false), mode := LOADING, timer := 0, FrameTime `update(0)`, `enter_level(map, 0)`, `prepare_map(map)`, (defrag: dropped, keeps `SlotTable::flush_deferred`), `load_map(map, 0, false, false)`, carried over := 0, C12(PLAYING, 1) | none | – | none | the start maps | the store order of the GC fields is the original's (O7, T4-c) |
| C15 | `func_800A7D30` → C7 | r GC.timer | FrameTime `update(0)` if the timer is zero, else `update(retraces_last_frame)` | none | – | none | – | K&R `int` without return: unit; the float test is against zero exactly |
| C16 | `func_800A7D84` → C6 | r/w GC.timer, GC.warp's kind, GC.queued mode, GC.pause_delay; r GC.mode | timer += `delta`; [transition not covering the screen] take the warp kind and clear it: play → `change_map(PLAYING)`, keep mode → `change_map(GC.mode)`, special sequence → `special_sequence::begin_warp(map, entrance)` then `change_map(SPECIAL_SEQUENCE)`, each answers false; [queued mode] C12(queued − 1, fade), clear; `update_world`; [crash debugger pending (F6)] `step_crash_debugger` (F6); `Music::restart_zone_track`; sfx `update`; music frame; by mode: special sequence → `special_sequence::update`; playing → pause delay += `delta`, [past the threshold and `pause_pressed`] C12(PAUSED, 0), else [world update answered false] C12(PLAYING, 1); paused → [`update_pause_menu`] `set_update_enabled(1)`, `set_draw_enabled(1)`, C12(PLAYING, 0), `finish_frame`, `interrupt_all_players`; [C21] `run_due`; `TransitionPool::update_all`; true | none | warp kind other than 1..3: falls through as no warp | none | – | `delta` is read twice (two stubs, same answer in a case); the threshold band (§9) |
| C17 | `func_800A8168` → OOM handler (dropped, D-20) | w GC.memory_purged := 1 | – | none | – | none | – | kept as entry point (PORTING_GUIDE §6.8) |
| C18 | `func_800A8178` → 4d pause screen (`ui.rs`) | r GC.memory_purged | – | none | the halfword | none | – | always 0 in the port (6-0 §9) |
| C19 | `func_800A8184` → many | r GC.mode | – | none | the halfword | none | – | – |
| C20 | `func_800A8190` → none | r GC.mode_after_load | – | none | the byte | none | – | kept (§6.8) |
| C21 | `func_800A819C` → C16, 4d, content | r GC.mode | – | none | – | none | – | playing or special sequence |
| C22 | `func_800A8258` → animation (`baanim`) | r GC.timer | – | none | – | none | – | – |
| C23 | `_gcgame_entrypoint_0(arg)` → C14, 4b map change | – | `reset_pads`, `Rng::reset_primary`, `Markers::reset_numbers`, FrameCounter `reset`, `reset_first_block`, `reset_second_block`, `init_party`, `reset_for_game`, Counters `reset`, collectibles `reset_items`, progress `reset`, `clear_all_collectible_flags`, `TaxiPack::reset`, `records::reset`, `forget_air`, time `reset`; [with fix-ups] `apply_saved_setup` (F3), `fixups::on_game_start`; `reset_health_display`, `apply_cheat_capacities(0)`, `refresh_all_items` | none | – | none | {0, 1} | committed `init_game(with_fixups: bool)` |
| C24 | `_gcgame_entrypoint_1` → C13, 4b map change | – | `Music::stop_theme`, `taxi_pack_map_end`, (collectDll ep3: empty, dropped), (`func_800D1604`: dropped), `reset_for_session`, `free_party`, `GameFlags::free_blocks` | none | – | none | – | – |
| C25 | `_cosection_entrypoint_0` → C4 | – | – | none | – | none | – | a code constant |
| C26 | `_cosection_entrypoint_1` → C3, C5 | – | – | none | – | none | – | a code constant |

**Exceptions.**
- **O6:** none in this unit (every result is returned).
- **O7 (C14):** the stores into `GameCore` keep the original's order
  (warp request fields, queued mode and its fade, memory purged), and the
  calls between them stay in place; no helper reorders them.
- **O9:** none; C8's endless loop is not ported (F8).
- **[D] calls with dropped callees:** the tidy thread (`func_80013430`,
  `func_800133A0`), the defrag `func_800A71E0` (keeps its
  `func_800D58CC` as `SlotTable::flush_deferred` per the mapping's note),
  `func_800D1604`, `gccollectDll_entrypoint_3`, the overlay ageing
  `func_8008160C`, the code check `do_crc_check` (D-21) and its restart
  `init_crc_check` (bt_rom's doc: nothing calls it during play), the
  boot's heap calls (`func_8001E7E8`, `heap_setup`, `func_800E692C`), the
  overlay loader `func_80019EC0` (static linking), the compression's boot
  set-up (`func_8001C1C0`, `func_801168F0`: bt_rom builds its tables per
  call). Each is a line in the module doc ("dropped calls").

## 3. State (ids T…)

| Original | Owner | Rust | Rule |
|---|---|---|---|
| `D_80043380` | this unit | `Session::main.main_mode: MainMode` | O2 (T2) |
| `D_80043384` | this unit | `Session::main.pending_main_mode: u8` | 6-0 T2 (raw, 0 none) |
| `D_800459CC` | this unit | `Session::main.start_map: MapId` | 6-0 T2 |
| `D_800459C8` | `bt_core::time` | `FrameCounter` (4a `EngineWorld`) | committed |
| `D_80127630` +0x02, +0x04, +0x08, +0x0C, +0x10..+0x1C | 4b | `GameCore` (`mode`, `memory_purged`, `timer`, `pause_delay`, `warp`, `queued_mode`, `queued_mode_fade_in`, `mode_after_load`) | T4 |
| `D_80127647` | 4b | `GameCore::warp.transition_entry` (+0x17) | T4-b |
| `D_800459D0` | platform | none here (`PlatformWorld::record_memory_size`) | 6-0 T1 |
| `D_80045788`, `D_80045938` (the main thread and its stack) | platform | none (the host owns the thread) | T1-x |
| `D_80043388` (+0x400, +0x404), `D_800459D8` (marker words written once at boot, never read by C) | none | not ported (`none::matching_artifact`-like; a line in the module doc) | T1-x |
| `D_800459D4` | none | never used | T1-x |
| `D_8003C9D0` (a table of numbers, a text and function addresses beside the main loop) | none | not session state: read only by the anti-tamper code (bt_rom verify, D-21) | T1-x |
| `D_8011A3F0`, `D_8011A3F4` (the crash debugger's countdown and switch) | `bt_platform::debug` | behind `PlatformWorld::crash_debugger_pending` | F6 |

## 4. Types (ids T…)

Declared and compiled in `workers/p6/g6_1/src/session/mod.rs`,
`main_loop.rs`, `game.rs`, `core_session.rs`.

```rust
// bt_game::session::main_loop (re-exported by session)
/// T2 [fixed, 6-0; field names preferred]. `MainMode` gains `NONE`.
pub struct MainMode(pub u8);
impl MainMode {
    /// T2-a [fixed]: the mode the boot stores before the first switch.
    pub const NONE: Self = Self(0);
    pub const GAME: Self = Self(1);
}

// bt_game_core::world::manager (4b's GameCore, live code), T4-a [fixed]
impl GameCore {
    pub const MODE_LOADING: i16 = 2;          // committed
    pub const MODE_PLAYING: i16 = 3;          // added
    pub const MODE_PAUSED: i16 = 4;           // committed
    pub const MODE_SPECIAL_SEQUENCE: i16 = 5; // added
}
// GameCore: `unknown_04` → `memory_purged: i16`; `unknown_08: [u8; 8]` →
// `timer: f32` (+0x08: seconds since the game started, stepped by every
// update), `pause_delay: f32` (+0x0C: seconds in the playing mode since it
// was entered; pausing is refused below the threshold). The adapter's
// model of GameCore changes with them (L1).

// bt_game_core::session
pub struct ReplayEntry(pub i32);   // T10, moved here (6-0)
pub struct SequenceKind(pub u8);   // T6 (NONE, JIGGYWIGGY_CHALLENGE, ATTRACT_DEMO)
```

- **T4-b [fixed].** `D_80127647`, read by C12, is `GameCore` +0x17, which
  4b's live `WarpRequest` names `transition_entry` (written by transit's
  `func_800A7A90`/`func_800A7AD4`). C12 reads it through
  `world.game().warp.transition_entry`; no new field.
- **T4-c [fixed].** C14 writes the warp request's fields and the queued
  mode under their 4b names; `unknown_19` and `unknown_1d` stay
  placeholders (no function of the group touches them).
- **T1 [fixed, 6-0].** `Session` as 6-0 declares it; the other units add
  their fields (`session_setup.md` T-S5: the saved game data;
  `attract.md` T-A1: the word at +0).
- **T1-x [fixed].** The boot's marker words, the main thread and
  `D_8003C9D0` are not state of the port (table above).

## 5. Functions (ids F…)

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `func_8001207C` | `main_loop::flush_assets` (private) | ported | C1 | preferred |
| F2 | `func_8001209C` | `main_loop::switch_main_mode` | ported | C2 | fixed |
| F3 | `func_80012134` | `main_loop::request_intro` | ported, no caller (§6.8) | C3 | fixed |
| F4 | `func_80012164` | `main_loop::request_new_game` | ported, no caller (§6.8) | C4 | fixed |
| F5 | `func_80012214` | `main_loop::boot` | ported | C5 | fixed |
| F6 | `func_800123BC` | `main_loop::game_frame` (private) | ported | C6 | preferred |
| F7 | `func_800123F4` | `main_loop::run_frame` | ported (B-4's step body, 6-0 F8) | C7 | fixed |
| F8 | `func_800124EC` | – | dropped: the endless loop is B-4's driver (`boot` once, then `run_frame` per frame) | C8 | fixed |
| F9 | `func_80012520` | `main_loop::request_main_mode` | ported | C9 | fixed |
| F10 | `func_80012530` | `main_loop::main_mode` | ported | C10 | fixed |
| F11 | `func_8001253C` | `main_loop::set_start_map` | ported | C11 | fixed |
| F12 | `func_800A759C` | `game::set_game_mode` | ported (`SessionWorld::set_game_mode`) | C12 | fixed |
| F13 | `func_800A7B24` | `game::shut_down_game` | ported | C13 | fixed |
| F14 | `func_800A7BB8` | `game::start_game` | ported | C14 | fixed |
| F15 | `func_800A7D30` | `game::step_frame_time` | ported | C15 | fixed |
| F16 | `func_800A7D84` | `game::update_game` | ported, split (§6) | C16 | fixed |
| F17 | `func_800A8168` | `game::mark_memory_purged` | ported, no caller in the port | C17 | fixed |
| F18 | `func_800A8178` | `game::memory_purged` | ported (`SessionWorld::memory_purged`, renamed) | C18 | fixed |
| F19 | `func_800A8184` | `game::game_mode` | ported | C19 | fixed |
| F20 | `func_800A8190` | `game::mode_after_load` | ported, no caller | C20 | fixed |
| F21 | `func_800A819C` | `game::game_running` | ported | C21 | fixed |
| F22 | `func_800A8258` | `game::game_timer` | ported | C22 | fixed |
| F23 | `_gcgame_entrypoint_0` | `game_init::init_game` | ported | C23 | fixed |
| F24 | `_gcgame_entrypoint_1` | `game_init::free_game` | ported | C24 | fixed |
| F25 | `_cosection_entrypoint_0` | `start_maps::new_game_map` (+ const `NEW_GAME_MAP`) | ported | C25 | fixed |
| F26 | `_cosection_entrypoint_1` | `start_maps::intro_map` (+ const `INTRO_MAP`) | ported | C26 | fixed |

26 planned, 0 merged, 1 split (F16), 1 dropped (F8), 0 deferred.

### 5.1 Signatures

```rust
// main_loop.rs
pub fn switch_main_mode<W: MainLoopWorld>(world: &mut W, mode: MainMode);
pub fn request_intro<W: MainLoopWorld>(world: &mut W);
pub fn request_new_game<W: MainLoopWorld>(world: &mut W);
pub fn boot<W: MainLoopWorld>(world: &mut W);
/// One frame of the main loop (6-0 F8: `World::step` sets B-4's inputs,
/// then calls this).
pub fn run_frame<W: MainLoopWorld>(world: &mut W);
pub fn request_main_mode<W: SessionState>(world: &mut W, mode: MainMode);
pub fn main_mode<W: SessionState>(world: &W) -> MainMode;
pub fn set_start_map<W: SessionState>(world: &mut W, map: MapId);

// game.rs
pub fn set_game_mode<W: GameWorld>(world: &mut W, mode: i16, fade_in: i32);
pub fn shut_down_game<W: GameWorld>(world: &mut W);
pub fn start_game<W: GameWorld>(world: &mut W, map: MapId);
pub fn step_frame_time<W: GameWorld>(world: &mut W);
/// False when a warp was taken this frame (the frame is not drawn).
pub fn update_game<W: GameWorld>(world: &mut W) -> bool;
pub fn mark_memory_purged<W: ManagerWorld>(world: &mut W);
pub fn memory_purged<W: ManagerWorld>(world: &W) -> i16;
pub fn game_mode<W: ManagerWorld>(world: &W) -> i16;
pub fn mode_after_load<W: ManagerWorld>(world: &W) -> u8;
pub fn game_running<W: ManagerWorld>(world: &W) -> bool;
pub fn game_timer<W: ManagerWorld>(world: &W) -> f32;

// game_init.rs
pub fn init_game<W: GameInitWorld>(world: &mut W, with_fixups: bool);
pub fn free_game<W: GameInitWorld>(world: &mut W);

// start_maps.rs
pub const NEW_GAME_MAP: MapId;  // value from the C (a code literal)
pub const INTRO_MAP: MapId;
pub fn new_game_map() -> MapId;
pub fn intro_map() -> MapId;
```

`MainMode` argument of `switch_main_mode` [O2]: the K&R `s32` carries
only the values the callers pass (0 at boot is a store, 1 and pending − 1
are switches); `MainMode(u8)` is 6-0's fixed type.

### 5.2 Environment traits (bundles)

The bundles are traits without methods with a blanket impl (5-0 K3). Each
names the owners' service traits; the stand-in in the scratch crate is
`session::services::*` (one method per callee, the owner's name).

- **`MainLoopWorld`** = `SessionState + GameWorld + PlatformWorld +
  SessionDraw +` 4a `EngineWorld` (frame counter), the asset cache's
  `SlotTable` access, `bt_input` controller update, 4a population
  (`init_population`, `end_frame`), paths (`clear_step_again`),
  `bt_render` (`FrameArenas`, `TransitionPool`), `FrontEndWorld`
  (`set_multiplayer_defaults`).
- **`GameWorld`** = `SessionState + ManagerWorld + PlatformWorld +
  SessionWorld + FrontEndWorld +` the services of C12–C16 (ui pause
  menu, transit, time, audio, music, sfx, split screen, view, cutscene
  director, progress, settings, fonts, print, pose cache, rng, markers,
  frame time, population) + `SpecialSequenceWorld` + `SetupWorld`.
- **`GameInitWorld`** = `FrontEndWorld` (`apply_saved_setup`) + the
  services of C23/C24 (pads, rng, markers, frame counter, progress
  blocks, party, counters, collectibles, `MapSetupWorld`, taxi pack,
  records, air, time, fix-ups, health display, cheat capacities, music).

**F-RE (reach inside the session) [fixed].** The root's files
(`main_loop`, `game`, `special_sequence`, `setup`) call each other
directly. A call that crosses into or out of a leaf module
(`game_init`, `multiplayer`, `replay`, `attract`) goes through
`SessionWorld` (if code below `bt_game` also calls the method) or
`FrontEndWorld` (otherwise), as 4b's R-reach makes a module boundary a
trait boundary, so each leaf's oracle cases stub the root and the root's
stub the leaves. Exception: the pure `start_maps` functions (no state)
are called directly. The F3 methods this adds (R-up) are listed in the
plan of the unit that ports each callee.

### 5.3 `PlatformWorld` (6-0 F6) [fixed: the list; names preferred]

One method per original platform function the group calls (1:1, so the
adapter stubs each at its address). The host (B-4's driver) answers them;
for the oracle each is a stub.

| Method | Original | Called by | Host's answer |
|---|---|---|---|
| `record_memory_size(&mut self)` | `osGetMemSize` into `D_800459D0` | C5 | stores the size |
| `start_copy_protection(&mut self)` | `func_8001DDF0` | C5 | nothing |
| `start_video(&mut self)` | `func_80014FE8` | C5 | its window |
| `allocate_framebuffers(&mut self)` | `func_80014E6C` | C5 | its buffers |
| `allocate_depth_buffer(&mut self)` | `func_8001A080` | C5 | its buffer |
| `start_scheduler(&mut self)` | `func_8001A2D0` | C5 | nothing |
| `place_code_end(&mut self)` | `func_800121D0` | C5 | nothing |
| `start_controllers(&mut self)` | `func_80016734` | C5 | its input |
| `start_controller_paks(&mut self)` | `func_800184E8` | C5 | nothing |
| `start_audio(&mut self)` | `func_800125B0` | C5 | its output |
| `wait_for_graphics(&mut self)` | `func_8001A2B0` | C2 | waits for its frame |
| `clear_framebuffers(&mut self)` | `func_800155BC` | C2 | clears |
| `release_frame_sync(&mut self)` | `func_8001A290` | C14 | nothing |
| `service_copy_protection(&mut self)` | `func_8001E010` | C7 | nothing |
| `crash_debugger_pending(&mut self) -> bool` | the test of `D_8011A3F4`, `D_8011A3F0` | C16 | false |
| `step_crash_debugger(&mut self)` | `func_800A8278` | C16 | nothing |
| `copy_protection_byte(&mut self) -> u8` | `func_8001E204` | `SessionWorld::population_suppressed` | 0 (genuine cartridge) |
| `real_time_count(&mut self) -> u32` | `osGetCount` | `setup` (`ReseedRandom`), 5c-11 (`cpu_count`) | B-4's per-frame input (Q-6-15) |

**Q-6-9 confirmed (fixed).** The hand-written unit `core1/1E35920` holds
a thread (created by `func_8001DDF0`) whose entry reads two words of RAM
far above the linked code, compares each with an expected instruction
word and keeps the combined difference in one byte; it then runs the
CIC challenge-response loop (`cic_send_challenge`, `cic_read_response`)
on request (`func_8001E010` sends the request when a counter byte is
set). `func_8001E204` only returns that byte: nonzero means the code at
those addresses was altered. It is copy protection, as bt_rom's
`verify` doc describes for the same thread. Its two callers (the spawn
code) only test the byte against zero, so `SessionWorld::
population_suppressed() -> bool` forwards `copy_protection_byte() != 0`
[O1: the byte is a difference, not 0/1, so the platform method keeps
`u8`]. The host answers 0.

### 5.4 SessionWorld, FrontEndWorld, renames

- **F-SW [fixed].** This unit adds the 26 methods of 6-0 F2 to
  `bt_game_core::session::SessionWorld` (declared:
  `workers/p6/g6_1/src/core_session.rs`) and moves `ReplayEntry` (T10) and
  `SequenceKind` (T6) there. Every implementor gets them: the test worlds
  below add `unreachable!` stubs as they do for the committed ones.
- **F-R (Q-6-3) [fixed].** Renames in committed code, with every caller
  (live port and live runner, checked by script; no caller in
  `bt-game-content` or other crates):
  - `in_story_mode` → `in_bottles_revenge`, `game_sub_mode` →
    `memory_purged`, `replay_entry_unlocked(entry: i32)` →
    `replay_entry_unlocked(entry: ReplayEntry)`.
  - `bt-game-core`: `session.rs` (the trait), `actors/framework/
    auto_spawn.rs` (doc lines, the two calls, and its constant
    `JIGGY_REPLAY_ENTRY` becomes a `ReplayEntry`),
    `subsystems/ui.rs` (doc and the call), `subsystems/dialog.rs` and
    `actors/player/abilities/eggs/common.rs` (stub lists),
    `actors/framework/population.rs`, `world/transit.rs` (test worlds).
  - `mips-runner/port_tests/src/`: `world_spatial_map/bounds_world.rs`,
    `actors_player_egg_support.rs`, `world_transit_world.rs`,
    `actors_framework_autospawn_snapshot_entrance.rs`,
    `world_manager/traits.rs`, `actors_framework_damage_targets_rest.rs`,
    `subsystems_progress.rs`, `subsystems_camera_k1a_world.rs`,
    `actors_player_spawn_worlds.rs`, `actors_player_air_traits.rs`,
    `actors_player_effect_actors_impls.rs`,
    `actors_player_queries_world.rs`,
    `actors_framework_spawn_respawn.rs`, `subsystems_ui_world.rs`,
    `actors_player_k1a_worlds.rs`, `subsystems_dialog.rs` (trait impls
    and stub lists only; no runner code calls the methods).
- **F-A (Q-6-4) [fixed].** ARCHITECTURE §4.18: the four values of the
  byte `D_8012B3F2` are "play modes" (N4), not "game modes"; "game mode"
  stays `GameCore::mode` (N3). The porter of this unit edits the section.
- **F-FE [fixed, 6-0 F3; see Q-61-1].** `FrontEndWorld::start_map()`
  answers `Session::main.start_map`; the setter and the two section maps
  are free functions here (no caller outside this unit).
- **F-H (Q-6-13) [fixed].** `SessionDraw::draw_frame(&mut self,
  mode: i32)` (trait in `bt_game::session`): the frame draw
  `func_800A7840`; 6-W answers it with nothing until the `bt_render::gfx`
  follow-up ports `func_800A7840`/`func_800A73F4`. That follow-up calls
  `special_sequence::draw(world, list)` (C-Q5) from its frame draw.
- **F-SY (committed synonyms) [fixed, for 6-W].** Beyond 6-0 §5.3, the
  live code has these synonyms of the group's functions; 6-W forwards
  each to the one session function (F-R3): `func_800A819C`
  `IntroTextServices::game_view_shown`; `func_800A9C98`
  `IntroTextServices::special_sequence_active`,
  `StartServices::in_special_sequence`; `func_800D389C`
  `PauseMenuServices::begin_save_write`; `func_800D3948`
  `MapExitWorld::in_multiplayer`, `PauseMenuServices::in_multiplayer`;
  `func_800D395C` `CreditsServices::credits_replay`,
  `LevelServices::in_replay_mode`, `MapExitWorld::in_replay_mode`,
  `PauseMenuServices::in_replay_mode`, `TickerServices::in_replay_mode`;
  `_gcstatusDll_entrypoint_3` `FirstPersonStateServices::set_match_status`;
  `_13` `FirstPersonStateServices::match_character`; `_11`
  `PauseMenuServices::player_count`; `_gcfrontend_entrypoint_9`
  `ChamberServices::unlock_frontend_entry`,
  `CreditsServices::unlock_in_frontend`,
  `TickerServices::unlock_in_frontend`; `_10`
  `CreditsServices::return_to_frontend`,
  `TickerServices::return_to_frontend`; `_11`
  `PauseMenuServices::quit_to_menu`; `_12`
  `PauseMenuServices::restart_game`; `_13`
  `PauseMenuServices::game_over_done`, `TickerServices::finish_ending`;
  `_gsattract_entrypoint_5` `TickerServices::leave_attract`;
  `_chattract_entrypoint_1` `TickerServices::start_attract`. (Found by
  script over the live crates' doc aliases; test worlds left out.)
- **F-K (the banner's registration) [fixed, for 6-W].** The banner kind
  (`attract.md`) is a kind of `bt_game`; 6-W's registry walk lists it
  with 6-2's and 6-3's kinds (a list function `session_kinds<W>()` in
  `bt_game::session`, 5-0 K7).

## 6. The cut

- **Files** [preferred]: `session/mod.rs` (`Session`, `SessionState`,
  `FrontEndWorld`, `PlatformWorld`, `SessionDraw`, `SessionData`, the
  bundles, re-exports: every public item keeps the path
  `bt_game::session::…`, as the mapping's target); `session/main_loop.rs`
  (F1–F11: the core1 loop); `session/game.rs` (F12–F22: the game-mode
  machine over `GameCore`); `session/game_init.rs` and
  `session/start_maps.rs` (public modules, the mapping's targets);
  `session/special_sequence.rs` and `session/setup.rs` (private files of
  `bt_game::session`, units 2 and 3).
- **Why six units:** the root's four TUs are 70 functions (about 1,000
  lines of C); they share one state but three components (the loop and
  game modes, the special sequence, the set-up and command queue). The
  leaf modules follow the mapping. Porting order: this unit, then
  `session_setup`, `session_special_sequence`, `multiplayer`, `replay`,
  `attract` (each needs the ones before).
- **F16 split** [preferred]: `take_warp(world) -> bool` (the warp switch;
  true when it changed the map), `apply_queued_mode(world)`,
  `update_by_mode(world, world_updated: bool)` (the mode switch). The
  entry point calls them in the C's order with the other calls between.
- **C12** [preferred]: `set_game_mode` with private `leave_mode(world,
  old, new)` and `enter_playing(world, old, fade_in)`, which the special
  sequence arm calls after its own start (the C's fall-through).

## 7. Idioms

- C12's fall-through from "special sequence" into "playing" is a call of
  the playing arm's helper from the special sequence arm; the `match` on
  the new mode has a last arm that does nothing (O2).
- C16's warp switch: a kind outside 1..3 is treated as no warp (the
  original's switch has no default), and the kind is cleared before the
  switch in any case.
- C7's frame counter: `FrameCounter::advance` (committed), skipped only
  when main mode is GAME and the game mode is paused.
- C2: the "old mode" is read before the store; the shutdown runs before
  the asset flush, the init after the store (order as the original).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80043380`, `D_80043384`, `D_800459CC` | `main_mode`, `pending_main_mode`, `start_map` (6-0) |
| `func_8001207C` | `flush_assets` |
| `func_8001209C` / `80012520` / `80012530` / `8001253C` | `switch_main_mode` / `request_main_mode` / `main_mode` / `set_start_map` |
| `func_80012134`, `func_80012164` | `request_intro`, `request_new_game` |
| `func_80012214`, `func_800123F4`, `func_800123BC` | `boot`, `run_frame`, `game_frame` |
| `func_800A759C`, `A7B24`, `A7BB8`, `A7D30`, `A7D84` | `set_game_mode`, `shut_down_game`, `start_game`, `step_frame_time`, `update_game` |
| `func_800A8168`, `A8178`, `A8184`, `A8190`, `A819C`, `A8258` | `mark_memory_purged`, `memory_purged`, `game_mode`, `mode_after_load`, `game_running`, `game_timer` |
| `_gcgame_entrypoint_0`, `_1` | `init_game`, `free_game` (committed) |
| `_cosection_entrypoint_0`, `_1` | `new_game_map`, `intro_map` (N13) |
| GameCore +0x08, +0x0C | `timer`, `pause_delay` (6-0 T4) |

Vocabulary: main mode (N2), game mode (N3), play mode (N4), start map
(N13), warp (4b), pause delay, frame draw.

## 9. For the specification and the adapter

- **State words:** ML ↔ `D_80043380`, `D_80043384`, `D_800459CC` (words);
  `GameCore` ↔ `D_80127630` as 4b's model with T4's names (+0x04 halfword,
  +0x08 and +0x0C floats).
- **Raw values (O2):** game mode 0 to 6 in the cases of C12, C16, C19,
  C21 (the switch arms and one value outside them); main mode 0, 1, 2;
  pending 0, 1, 2; warp kind 0 to 4 (C16); queued mode 0 and 1 to 6.
- **Bands:** C16's pause delay against its threshold: the delay just
  below, equal to and just above the threshold after the add (the add of
  `delta` first: fix `delta` and the old delay); `pause_pressed` true and
  false on each side. C7's frame-time gate (in the dropped code check:
  no band needed, the call is dropped). C15: timer exactly 0 and the
  smallest positive.
- **Stubs (order, answers):** every callee of the contract table at its
  original's address, in the table's order; `TransitionPool::
  main_covers_screen` bool (C16), `update_world` bool, `pause_pressed`
  bool, `update_pause_menu` i32 (0 and nonzero), `delta` f32,
  `retraces_last_frame` i32, the `PlatformWorld` methods (§5.3).
- **Not expressible today:** C7 and C5 run dozens of stubs; a case of C5
  is a pure call-order test (no state but ML and the frame counter).
- **Unit tests only:** `request_intro`/`request_new_game` (no callers;
  one oracle case each is enough), `mark_memory_purged`.

## 10. Considered and rejected

- `MainMode` as `bool` (only 0 and 1 seen): 6-0 fixed `MainMode(u8)`, and
  the pending store is mode + 1.
- `pending_main_mode: Option<MainMode>` [O4 would allow it]: 6-0 T2 keeps
  the raw byte; the adapter maps one global.
- The game mode as an enum: 4b keeps `mode: i16` (O2, committed).
- Moving the crash-debugger test into `step_crash_debugger`: the oracle's
  stub of `func_800A8278` would then be called when the original does not
  call it.
- Porting C8's loop: not testable, and the host owns the thread (F8).
- A second trait for the 26 added methods (to spare the implementors):
  6-0 F2 fixes them in `SessionWorld`.

## 11. Open questions (ids Q-61-…)

- **Q-61-1 (against 6-0 F3: `start_map`).** 6-0 lists `func_8001253C`,
  `_cosection_entrypoint_0` and `_1` as `FrontEndWorld::start_map() ->
  MapId`. `func_8001253C` is a setter, and all three are called only by
  the main loop of this unit (script over all C). Options: (a) drop the
  row from F3 (free functions only); (b) keep `start_map()` as a getter
  of the field. Recommendation: (a). Meanwhile: (b), as 6-0 says.
  **Answered (2026-12-19):** (a): the F3 row is dropped; the three stay free functions of this unit.
- **Q-61-2 (`main_mode` values).** The setter's K&R `s32` reaches the
  frame only as 0 and 1; is `MainMode(u8)` with `NONE` and `GAME` the
  form (6-0), or a `bool` "in game" (O1)? Recommendation: keep 6-0's form
  (the pending store adds one). Meanwhile: `MainMode`.
  **Answered (2026-12-19):** 6-0's `MainMode(u8)` with `NONE` and `GAME` stays.

Questions of the other units are in their plans; the group report lists
all.

## 12. Checks

- [x] C of every function read in full; each function once in §5.
- [x] Contract complete; "Stops" and "Wraps" filled.
- [x] Threshold bands (§9).
- [x] No table pointer in this unit.
- [x] Closed sets: `MainMode` (O2), game mode (O2, 4b), fade_in i32
  (committed).
- [x] No `&mut` output.
- [x] No duplicate type: `MapId`, `GameCore`, `WarpRequest`, `LevelId`
  from the live 4b code; `FrameCounter`, `FrameTime` from `bt_core`.
- [x] No function over 80 lines (C16 is about 70; split anyway).
- [x] Glossary covers every symbol.
- [x] No initialised data; the two start maps are code literals (named,
  no values here).
- [x] No body, no formula, no quoted C.
- [x] Every decision has an id; rejected forms listed.
- [x] Declarations compiled (`cargo check`, see the group report).
- Not checked: the exact service-trait names of every callee in its
  owner's committed code (the stand-in bundle names them by function);
  4b's `FrameworkWorld` may already have `wait_for_graphics` (the asset
  cache's doc names it as a closure).

## Group report (6-1)

### Per unit

| Unit plan | Module(s) | C (TUs, file lines) | Read | Items | Merged | Split | Deferred | Dropped |
|---|---|---|---|---|---|---|---|---|
| `wave6/plans/6-1/session.md` | `session` (root: `main_loop`, `game`), `session::game_init`, `session::start_maps` | `core1/1E29B60.c` 277, `core2/1E80A70.c` session part ≈215, `gc/game.c` 45, `co/section.c` 16 | 26 | 25 | 0 | 1 (F16 in three) | 0 | 1 (F8, the endless loop: B-4's driver) |
| `wave6/plans/6-1/session_special_sequence.md` | `session` (`special_sequence`) | `core2/1E831D0.c` 243 | 17 | 15 | 1 (F-Q12: two getters → one) | 0 | 0 | 1 (F-Q16, empty; its callers' defrag dropped too) |
| `wave6/plans/6-1/session_setup.md` | `session` (`setup`) | `core2/1EAD060.c` 339 | 31 | 30 | 1 (F-S19, the queue's push) | 0 | 0 | 0 |
| `wave6/plans/6-1/multiplayer.md` | `session::multiplayer` | `gc/statusDll.c` 190 | 21 | 21 | 0 | 0 | 0 | 0 |
| `wave6/plans/6-1/replay.md` | `session::replay` | `gc/frontend.c` 449 | 20 | 20 | 0 | 0 | 0 | 0 |
| `wave6/plans/6-1/attract.md` | `session::attract` (+ `attract::banner`) | `gs/attract.c` 194, `ch/attract.c` 178 | 15 | 14 | 1 (F-A9 into 4a's empty hook) | 0 | 0 | 0 |
| **Group** | | ≈2,150 file lines (≈1,560 lines of function bodies, the brief's count) | **130** | 125 | 3 | 1 | 0 | 2 |

Porting order: `session.md`, `session_setup.md`,
`session_special_sequence.md`, `multiplayer.md`, `replay.md`, `attract.md`
(each later unit stubs the earlier ones through the traits, F-RE).

**O6/O7/[D] exceptions** (each plan's §2 "Exceptions"): O6 only in
`replay.md` C-R18 (two out-pointers → a returned `Destination`). O7:
session C14 (GameCore store order), setup C-S5/C-S6 (restore/snapshot
order), special sequence C-Q6/C-Q17, multiplayer C-M0, replay
C-R17/C-R18, attract C-A10/C-A12. O9: none in the group. [D]: setup
C-S28 (register pass-through) and C-S2 (6-2's argumentless call), special
sequence C-Q2 (unused K&R arguments) and C-Q15 (missing return), replay
ep3/ep6/ep7/ep9/ep14 (group lookup without its argument), attract C-A2.
Multiplayer: player indices panic outside 0..3 (T-M1).

**Declarations:** all six units declared in
`workers/p6/g6_1/src/` (`session/{mod,main_loop,game,game_init,
start_maps,setup,special_sequence,multiplayer,replay,attract,
attract/banner,services}.rs`, `core_session.rs`, `stand_ins.rs`,
`world.rs`); `cargo check` (CARGO_BUILD_JOBS=2,
`scripts/check.sh`) passes with no error and no warning. `world.rs`
checks that the sketch `World` satisfies every unit's bundle and that
every `SessionWorld`/`FrontEndWorld` method forwards to a session
function. Bodies are `unimplemented!`; the two start maps' constants carry
placeholder values (the porter takes the code literals).

**Not checked:** the exact committed service-trait names of every callee
in the bundles (the `*Services` stand-ins name them by function); the
snapshot lacks 4a's `DrawHook`, `DeferredHook`, `KindEntry` (stand-ins
in the crate); the order of the banner's deferred call against other
deferred calls (trace test); whether 4b's `FrameworkWorld` already has
`wait_for_graphics`.

### Open questions (one line each; recommendation, meanwhile)

- Q-61-1 (6-0 F3 `start_map`): drop the row, free functions only; meanwhile the getter (6-0).
- Q-61-2 (`MainMode` form): keep `MainMode(u8)` with `NONE`, `GAME`; meanwhile that.
- Q-61-3 (`replay_option` type): `u8` raw; meanwhile `u8`.
- Q-61-4 (6-0 T8 names): accept `snapshot` (+0x06) and `snapshot_state` (+0x09); meanwhile the new names.
- Q-61-5 (6-0 T5 `end_requested`): `bool` (O1); meanwhile `u8` (6-0).
- Q-61-6 (game kinds): a `GameKind(u8)` newtype declared by 6-2 with its menu's names; meanwhile raw `u8`.
- Q-61-7 (6-0 F3 `status_map`, no caller): a free function only; meanwhile the F3 method.
- Q-61-8 (replay entries outside every group): panic; meanwhile panic.
- Q-61-9 (6-0 F3 names): accept `replay_entry_kind` and `start_front_end_item(entry, bottles_revenge)`; meanwhile the new names.
- Q-61-10 (actor +0x78 bits 23..20, `unk79_4`): a generic 4a view `kind_phase`/`set_kind_phase` (R-up by `attract`); meanwhile that.
- Q-61-11 (banner steps 0..3): raw `i32` now, names when the banner's models are seen; meanwhile raw.

Against the interface plans: Q-61-1, Q-61-4, Q-61-5, Q-61-7, Q-61-9
(6-0); Q-61-10 touches 4a's flag view (R-up).

### For the group

**Shared types** (all in `bt_game::session` unless noted): `Session` and
its parts `MainLoop`/`MainMode`, `SpecialSequence`, `GameSetup` with
`PlayMode`, `SnapshotState`, `SessionCommand`, `MultiplayerSetup`,
`Attract`, `GameSelect` (6-2's); `SessionData` with `ReplayData`,
`SpecialSequenceData`, `PlayerDefaults` rows and `AttractData`;
`ReplayEntry`, `SequenceKind` and `SessionWorld` in
`bt_game_core::session`; `FrontEndWorld`, `PlatformWorld`, `SessionDraw`
in `bt_game::session`. `GameCore` gains `MODE_PLAYING` and
`MODE_SPECIAL_SEQUENCE` and the renamed fields (`memory_purged`, `timer`,
`pause_delay`).

**6-W must forward** (its `World`): F2 (`SessionWorld`, 43 methods incl.
the renames of Q-6-3), F3 (`FrontEndWorld`: 6-0's list with Q-61-9's two
renames, plus `set_multiplayer_defaults`, `apply_saved_setup`,
`reset_setup`, `new_command_queue`, `queue_play_mode`, `queue_flag`,
`queue_ability`, `queue_all_abilities`, `queue_full_item_count`,
`queue_reseed`, `set_replay_entry`, `set_replay_option`, `replay_option`,
`start_attract_demo`, `update_attract_demo`, `draw_attract_demo`,
`next_attract_demo`, `clear_attract_playlist`); F6 `PlatformWorld` (18
methods, §5.3, the host's answers there); `SessionDraw::draw_frame`
(nothing until the `bt_render::gfx` follow-up); F7 hooks (`DemoSession`,
`game_is_paused`); `population_suppressed` = `copy_protection_byte() != 0`;
every committed synonym of F-SY (beyond 6-0 §5.3); the banner kind in the
registry walk (F-K, `session_kinds`). The shape is in
`workers/p6/g6_1/src/world.rs`.

**6-2 must know:** the FrontEndWorld additions above (the game select
calls the setup and replay ones); Q-61-6 (6-2 declares `GameKind` and the
names of the replay item `kind` byte, `ReplayItem::kind`); the
argumentless `select_file` call is [D] on 6-2's side; the renamed
`replay_entry_kind` and `start_front_end_item(entry, bottles_revenge)`;
`replay_entry_value` returns the group's value row as `i32`;
`status_map` per Q-61-7.

**6-3 must know:** `in_story_mode` is now `in_bottles_revenge` (Q-6-3,
F-R lists every committed caller; 6-3's callers use the new name);
`memory_purged` replaces `game_sub_mode`; `replay_entry_unlocked` takes a
`ReplayEntry`.

**Tests.** 6-0 §6.1's snapshot tests are planned in each unit's §9
(bands, raw values, stubs; the queue compared by contents; C-Q5 and
C-A11 need a frame list). Waiting for B-4/B-5 (6-0 §6.2): the main
loop's frame order and pending mode; the game update over frames (pause
delay, timer); the attract sequencing over frames (cues, banner, next
demo) and the demos' recorded input; the real-time count of
`ReseedRandom` (Q-6-15); the banner's deferred call order.

### Documents read in full (planner brief §3)

The brief (`porter/briefs/group_6_common.md`, `porter/planner_brief.md`
below its first rule, `porter/briefs/group_6_1.md`); 6-0's
`wave6/plans/INTERFACE.md`; wave 5's `INTERFACE.md` §1–§3; the stage-F
record §2, §4, §8–§11; ARCHITECTURE §2–§4.19 and the decision log;
PORTING_GUIDE §3, §6–§8; VERIFICATION §3, §4; REVIEW_CRITERIA §4, §5;
the mapping entries of the ten TUs; the ten TUs and `asm/core1/1E35920.s`
(Q-6-9). The live port and live runner for committed names (searches
inside WSL, not over `target/`).

### Not done

Nothing in the group's scope is open beyond the questions above. Edits
outside the plans and the scratch crate (the F-R renames, ARCHITECTURE
§4.18, 4a's flag view for Q-61-10) are the porters' work, as the plans
say.
