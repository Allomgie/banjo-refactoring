# Plan: `interactables::world_entry_doors` with its leaves, and `interactables::cauldron_energy_bars` (from `ch/lagoon/entrygate.c`, `ch/mayaentrydoor.c`, `ch/witchy/entrygates.c`, `ch/factory/entrydoors.c`, `ch/lava/entrydoor.c`, `ch/mine/entrygrille.c`, `ch/terryteeth.c`, `ch/worlddoors.c`, `ch/cauldronenergybars.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and the group-wide questions are in `door.md`.

## 1. Summary

What stands in front of a world's entrance on the Isle o' Hags and the
sequence that opens it. Ten kinds in six modules:

- `world_entry_doors` (root): what the gates share, Jolly Roger's
  Lagoon's gate, Mayahem Temple's door;
- `::witchyworld`: the two gate leaves; `::grunty_industries`: the two
  door leaves and their lock;
- `::barrier` (5-0's N-5): the three barriers that are blown up (Hailfire
  Peaks, Glitter Gulch Mine, Terrydactyland), one parameterised module;
- `::opening`: the controller of the opening sequence (the jiggy's
  flight to the entrance, then "open" to the entrance's actor);
- `cauldron_energy_bars`: the two energy barriers of Cauldron Keep.

Shape: the four gates are members of the door library with library hooks
and small wrappers; three of them share their start (F1); the barriers
are R-param over `BarrierParams`; the lock, the bars and the sequence
have small state machines of their own with typed local state.

## 2. Contract (ids C…)

"L:" a call of the door library (run for real). `due(w)` is
`entrance_may_open` (`_sujiggy_entrypoint_20`), `cheat` is
`cheat_active(OPEN_ALL_WORLDS)`.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | (the start of C2, C4, C6; helper F1) | w state | `due(world)` → `set_progress_flag(opened)`; `cheat` and `!cutscene_runs(opening)` → `start_animation(door::OPEN)`, no flag; else the flag | none | – | the three stubs both ways |
| C2 | `func_80800000_chlagoonentrygate` (first update) | – | C1; L: `make_yaw(literal, none, flag)`, L: `set_move_time(0)` | the builder's (a yaw outside the word range) | – | – |
| C3 | `func_8080008C_chlagoonentrygate`, `func_808000B8_chwitchyentrygates` (update; the same statements) | r state, lifecycle bit 20; w it, `GateCreak::timer` | in `door::OPENING`: first time `play_packed(first creak)`, the bit, the timer; later `step_timer_or_expire(timer)` → `play_packed(second creak)`, the timer; always L: `update` | none | – | the timer's band at 0; states 0 to 8 |
| C4 | `func_80800000_chwitchyentrygates` (first update) | r variant | C1; L: `make_yaw(± literal by variant, none, flag)`, L: `set_move_time(0)` | as C2 | – | one variant and any other |
| C5 | `func_80800168_chwitchyentrygates`, `func_808000CC_chfactoryentrydoors` (message hooks; alike up to two models) | r variant, `Marker::animation` (+0x16) | `ACTIVATED`: `set_model(one of two, the halfword)`; always L: `on_message` | none | – | – |
| C6 | `func_80800000_chfactoryentrydoors` (first update) | r variant | C1; L: `make_yaw`, L: `use_sound_preset`, L: `set_move_time(0)` | as C2 | – | – |
| C7 | `func_80800000_chmayaentrydoor` (first update) | r scale | `!cutscene_runs(a)` then `due(world)` → `set_progress_flag`; `cheat` and `!cutscene_runs(b)` → `start_animation(door::OPEN)`, no flag; L: `make_sliding(0, quarter turn, scale × literal, DELETE_WHEN_OPEN, flag)`, L: `use_sound_preset`, L: `set_move_time(0)` | the builder's | – | N: the order of the first two tests differs from C1 (not F1) |
| C8 | `func_8080014C_chfactoryentrydoors` (the lock's first update) | – | `progress_flag(opened)`, else `cheat`; if either: `!cutscene_runs` → `mark_for_deletion` | none | – | – |
| C9 | `func_808001A0_chfactoryentrydoors` (the lock's update) | r/w timer; r `opening_time` | `step_timer_or_expire` → `send_to_actor_id(GI's entry doors, OPEN, opening_time as a whole number)`, `mark_for_deletion` | **the conversion of `opening_time`, before the send** (nothing stored before it but the timer) | truncation towards zero | `opening_time` 3.0e9 stops; the lock is not active before C10, so the timer starts from C10's value |
| C10 | `func_808001F0_chfactoryentrydoors` (the lock's message hook) | w lifecycle bit 16, timer, `opening_time` | `OPEN`: `run_particle_script`, `play_script_at`, not visible, the timer, `set_active(true)`, `opening_time` = the argument as a float; reply 1. Else 0 | none | – | – |
| C11 | `func_808000CC_chlavaentrydoor`, `func_808000C4_chmineentrygrille`, `func_80800000_chterryteeth` (first updates; alike up to three literals) | – | `due(world)` → `set_progress_flag(opened)`, `mark_for_deletion`, done; else `cheat` and `!cutscene_runs(opening)` → `mark_for_deletion` | none | – | – |
| C12 | `func_80800000_chlavaentrydoor`, `func_80800000_chmineentrygrille`, `func_8080006C_chterryteeth` (message hooks) | r position, scale, the reply register's pointer | `OPEN`: `explode(actor, Some(position), options)` (4d L5's F15, P2-167; the literal is the options word) (GGM: then `set_progress_flag`); `EXPLODED` (4d L5's, the exploder's report; APPLY_ROUND2 D2): the exploder is the actor of the marker the reply register names: `set_exploder_impact_sound`, `set_exploder_dust` (4d L5's F21 names of entry points 13 and 15, P2-167), `run_particle_script`, `play_script_at` (HFP, TDL: then `set_progress_flag`); reply 1. Else 0 | none | – | A: the reply register with the exploder's marker (stage F's `ReplyRef`); the exploder as an actor of the case |
| C13 | `func_80800000_chworlddoors` (the trail) | r `end`, pitch, yaw | `add_assign_direction`, `ParticleWorld::create_from_script(end, point, …, trail)` | none | – | – |
| C14 | `func_80800068_chworlddoors` | r the world (presentation bits 23..20); w `start`, `end`, roll, pitch, yaw, `target_yaw`, `target_pitch` | `world_entrance_prop`; `props_with_id(first id, 2)`, per prop `NodeProp::radius` (`_gspropctrl_entrypoint_8`: the door reads it as the prop's variant), on a match `prop_position`, `NodeParameter::low` (scale), `NodeParameter::high` (yaw); the same for the second id; `pitch_and_yaw_between_points`, `set_direction_from_angles`, `add_assign` | none (whole numbers to floats) | – | [D] without a matching first prop the shot it answers is undefined: 0 (Q-5a1-13); props: a callback of the stubs |
| C15 | `func_80800214_chworlddoors` (enter a state) | w timer, position, `hum`, `shake_word`, state | §7's table; last `start_animation(state)` | **`DOOR_OPENS`: the conversion of `target_pitch` for the send, before the timer's store** | – | states 1 to 6 from the callers; others: only `start_animation` |
| C16 | `func_80800388_chworlddoors` (update) | r/w timer, position, scale, `hum`, `shake_word` | §7 | **`APPROACH`: the conversion of the volume (a progress far outside 0 to 1), after the shake's stores** | the volume's truncation | states 0 to 63; the progress around its lower clamp |
| C17 | `func_808006A8_chworlddoors` (message hook) | w the world, state | `MAP_LOADED` with an argument in the ten worlds' range: the world, `set_draw_layer(0)`, C15(`APPROACH`), reply 1; outside: `mark_for_deletion`, 0. `SHOT_END`: in `APPROACH` C15(`FLIGHT`); reply 3. Else 0 | none | the world is the low four bits of the difference | the argument at both ends of the range and beside them |
| C18 | `func_80800750_chworlddoors` (remove hook) | r `shake_word`, the loop source | word ≠ 0: `stop_shake(word − 1)`; a loop source: `stop_loop_sound` | none | the word minus one, wrapping | [D] declared with a result |
| C19 | `func_80800798_chworlddoors` (draw) | r/w position (moved for the draw, restored) | `add_assign_direction(position, pitch, yaw, scaled_model_radius)`; `SHRINK`: two remaps, `set_render_mode`, the model's draw at `end`, the standard draw, the flash's tint; `FLIGHT`: the standard draw; `FLASH`: the tint | **the conversions of the two alphas** (unreachable inside the remaps' ranges) | – | O8: the standard draw reads the moved position from the actor |
| C20 | `func_80800000_chcauldronenergybars` (first update) | r variant | by variant three literals; `due(world)` → `set_progress_flag`; `progress_flag` → `mark_for_deletion`, done; `cheat` and `!cutscene_runs` → `mark_for_deletion` | none | – | – |
| C21 | `func_808000B8_chcauldronenergybars` (update) | r/w `shock_cooldown`, timer; w alpha | `BARS_IDLE`: `step_timer(shock_cooldown)` → `set_collidable` (on); `update_loop_sound`. `BARS_FADING`: `step_timer_or_expire(timer)` → `mark_for_deletion`; `update_loop_sound`; `set_loop_pitch(remap)`; alpha = remap | **the alpha's conversion, after the calls** (a `fade_time` that makes the remap leave 0 to 255 cannot occur: the remap clamps) | the alpha's low byte | a `fade_time` of 0 |
| C22 | `func_808001C4_chcauldronenergybars` (message hook) | w `fade_time`, timer, `shock_cooldown`, state | `OPEN`: both times = the argument as a float, `start_animation(BARS_FADING)`, the kit's `reset_activity_radius(true)`, `set_collidable` (off), `set_progress_flag(by variant)`; reply 1. `STRUCK`: `markers::bounds(the argument's marker)`, `electric_zap(actor, its point)`, the cooldown, `set_collidable` (off); reply 1. Else 0 | none | – | A: the argument as a marker (Q-g3-12's conversion) |
| C23 | the ten getters (`chlagoonentrygate_entrypoint_0`, `chmayaentrydoor_entrypoint_0`, `chwitchyentrygates_entrypoint_0`, `chfactoryentrydoors_entrypoint_0`, `chfactoryentrydoors_entrypoint_1`, `chlavaentrydoor_entrypoint_0`, `chmineentrygrille_entrypoint_0`, `chterryteeth_entrypoint_0`, `chworlddoors_entrypoint_0`, `chcauldronenergybars_entrypoint_0`) | – | – | – | – | unit tests |

(Ten kinds: `ch/factory/entrydoors.c` has two descriptors, the other
eight TUs one each; Witchyworld's and Grunty Industries' one door
descriptor serves both leaves, told apart by the variant.)

Exceptions: **O6/O7: none.** **O9:** C9 (`opening_time` 3.0e9: the timer
is stored, no message is sent, the lock is not marked), C15
(`target_pitch` 3.0e9 in `DOOR_OPENS`: no send, the timer not stored,
the state not entered), C16 (the pod's progress 1.0e6: the shake's
handle is stored, its strength set, the loop sound updated; the volume
is not set). **O8:** C19 (above).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the JRL and WW gates' local word 7; lifecycle bit 20 | game state | `GateCreak::timer` (T6); the bit as the view `creak_started` (Q-5a1-5) |
| the lock's local word 7 | game state | `GiEntryLock::opening_time` (T10) |
| the sequence's local words 0 to 2, 3, 4 to 6, the byte of word 7; its presentation bits 23..20; its `target_pitch`, `target_yaw`, roll | game state | `WorldOpening` (T11); the view `opening_world` (Q-5a1-5); the three actor fields under 4a's names, used as the door's opening time, the aftermath's time and the prop's yaw (said in the module's doc, 5-0 §3.2) |
| the bars' local words 4 and 7 | game state | `EnergyBars` (T13) |
| the three barriers' two scripts each; the lock's two; the sequence's four tables; the bars' one | initialised data | `WorldEntryDoorsData` (T14), `EnergyBarsData` (T15) |
| world numbers, flags, cutscenes, creak sounds, angles, times | code | `GateParams`, `BarrierParams` constants and module constants |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/world_entry_doors.rs` (T1 to T15 there).

- **T1 to T3** the bundles `EntryGateWorld` (= `DoorWorld +
  WorldUnlockServices + CheatWorld`), `EntryBarrierWorld`,
  `WorldOpeningWorld`.
- **T4** `OPEN_ALL_WORLDS: Cheat` (beside 4b's `Cheat`).
- **T5 `GateParams { world: u8, opened: GameFlag, opening_cutscene: i32 }`**
  with `JRL_GATE`, `WW_GATES`, `GI_DOORS` (R-param: literals of the code).
- **T6 `GateCreak { timer: f32 }`** local block +0x1C.
- **T7 `BarrierParams { which: Barrier, gate: GateParams,
  flag_on_open_message: bool }`**, **T8 `enum Barrier`** (O2: the three
  entries; it indexes `barriers`), **T9 `BurstScripts { debris:
  ParticleScriptRef, crash: SoundScriptRef }`** (O14).
- **T10 `GiEntryLock { opening_time: f32 }`** local block +0x1C.
- **T11 `WorldOpening { start: Vec3 (+0x00), shake_word: i32 (+0x0C),
  end: Vec3 (+0x10), hum: Option<SourceId> (+0x1C, one byte) }`.**
  `shake_word` stays raw (O4): the approach stores the shake's handle
  plus one, the aftermath stores the handle itself, the remove hook and
  the flash read "word minus one". `hum`: O4, one test for none (the
  kit's source functions take and return it); the adapter keeps the
  other three bytes of the word.
- **T12** the sequence's six states; **T13 `EnergyBars { shock_cooldown:
  f32 (+0x10), fade_time: f32 (+0x1C) }`** and its two states.
- **T14, T15** the data structs.

Constants for the id spaces: `GameFlag::PROGRESS_OPENED_WORLD_MT`,
`_GGM`, `_WW`, `_JRL`, `_TDL`, `_GI`, `_HFP`, `_CK`, `_HAG_1_BATTLE`
(`gameflags.h`); `actor_ids::GI_ENTRY_DOOR`; `Message::EXPLODED`
(0x90; 4d L5's, the exploder's report, APPLY_ROUND2 D2; was `DESTROYED`), `STRUCK` (0x3F, 4a group 3's; P1-03, was `TOUCHED`), `SHOT_END` (0xB); `OPEN`, `MAP_LOADED`,
`ACTIVATED` exist by `door.md`. Catalogue: all types new;
`EnergyBars` has the alias `CauldronEnergyBarsData`.

## 5. Functions (ids F…)

| Id | Original | Rust item (module) | Kind | Contract |
|---|---|---|---|---|
| F1 | – | `fn gate_flag(world, actor, gate: &GateParams) -> Option<GameFlag>` (root) | helper (three first updates; O7: it is their first block) | C1 |
| F2 | `func_8080008C_chlagoonentrygate`, `func_808000B8_chwitchyentrygates` | `pub fn creaking_gate_update` (root) | merged: one function, both aliases (PORTING_GUIDE §6.7) | C3 |
| F3 | – | `fn leaf_on_message(world, actor, message, argument, models: [u16; 2]) -> i32` (root) | helper of F8, F10 | C5 |
| F4, F5 | `func_80800000_chlagoonentrygate`, `func_80800000_chmayaentrydoor` | `fn jrl_gate_first_update`, `fn mt_door_first_update` (root) | ported | C2, C7 |
| F6 | `func_80800000_chwitchyentrygates` | `fn ww_gate_first_update` (`::witchyworld`) | ported | C4 |
| F7 | `func_80800168_chwitchyentrygates` | `fn ww_gate_on_message` | ported over F3 | C5 |
| F8 | `func_80800000_chfactoryentrydoors` | `fn gi_door_first_update` (`::grunty_industries`) | ported | C6 |
| F9 | `func_808000CC_chfactoryentrydoors` | `fn gi_door_on_message` | ported over F3 | C5 |
| F10–F12 | `func_8080014C`, `func_808001A0`, `func_808001F0` of `chfactoryentrydoors` | `fn gi_lock_first_update`, `gi_lock_update`, `gi_lock_on_message` | ported | C8–C10 |
| F13 | – | `fn barrier_first_update(world, actor, barrier: &BarrierParams)`, `fn barrier_on_message(world, actor, message, barrier: &BarrierParams) -> i32` (`::barrier`) | the shared functions of R-param | C11, C12 |
| F14–F19 | the three first updates and three message hooks of C11, C12 | `fn hfp_barrier_first_update`, `hfp_barrier_on_message`, `ggm_…`, `tdl_…` | ported: thin hooks that pass `&HFP_BARRIER`, `&GGM_BARRIER`, `&TDL_BARRIER`; each keeps its alias | C11, C12 |
| F20 | `func_80800000_chworlddoors` | `fn emit_trail` (`::opening`) | ported | C13 |
| F21 | `func_80800068_chworlddoors` | `fn find_flight_path(world, actor) -> i32` | ported; returned, not written out (O6) | C14 |
| F22 | `func_80800214_chworlddoors` | `fn opening_enter_state(world, actor, state: AnimationIndex)` | ported | C15 |
| F23 | `func_80800388_chworlddoors` | `fn opening_update` with F23a `fn rumble_loop(world, actor, volume: i32, strength: f32)` | ported; the loop sound, its volume and the rumble repeat in three states (O7: this order in each; `SHRINK` repeats the first two alone afterwards) | C16 |
| F24–F26 | `func_808006A8`, `func_80800750`, `func_80800798` of `chworlddoors` | `fn opening_on_message`, `opening_on_remove`, `opening_draw` | ported | C17–C19 |
| F27–F29 | `func_80800000`, `func_808000B8`, `func_808001C4` of `chcauldronenergybars` | `fn energy_bars_first_update`, `energy_bars_update`, `energy_bars_on_message` (`cauldron_energy_bars`) | ported | C20–C22 |
| F30–F39 | the ten getters (C23) | `jrl_gate_entry` / `_info`, `mt_door_`, `ww_gate_`, `gi_door_`, `gi_lock_`, `hfp_barrier_`, `ggm_barrier_`, `tdl_barrier_`, `opening_`, `energy_bars_` | K2's pair each | C23 |

37 originals: 36 ported and 1 pair merged (F2 carries two); two helpers
and two shared functions added. The mapping's target of
`ch/terryteeth.c` (`world_entry_doors::terrydactyland`) becomes
`world_entry_doors::barrier`, as 5-0's N-5 fixes; the root's two
barrier TUs move there too.

Descriptor slots (from the C): the four gates: update `door::update`
(JRL, WW: F2), message hook `door::on_message` (WW, GI: their own); the
barriers: no update, their two hooks; the lock, the bars: three hooks;
the sequence: update, draw, remove hook, message hook, no first update,
the standard handlers' getter.

**Demand (the owner names):** 4d `world_unlocks` (on main):
`entrance_may_open(world, WorldIndex) -> bool` (`_sujiggy_entrypoint_20`,
bound `WorldUnlockServices`), and the world table's row fields
`door_style` and `door_target` (`_sujiggy_entrypoint_22`, `_23`: the
entrance's prop variant and actor id; `WorldUnlockServices::world_table()`). 4d `effects::exploder`:
entry points 3, 13, 15 (L5's `explode`, `set_exploder_impact_sound`,
`set_exploder_dust`; P2-167). `_capod_entrypoint_18` (a float
of the running node camera, clamped from below by the caller; on main
only the free function `pod::main_node_camera_progress<W: PodWorld>`,
missing as a `CameraWorld` method),
`func_800E15CC`, `func_800E13F0`, `func_800E1720`. 4a group 2 / 4d:
`_gccubesearch_entrypoint_9` and the four prop readers
(`_gspropctrl_entrypoint_8`, `_11`, `_12`, `_13`). The kit:
`reset_activity_radius` (`subaddieDll_entrypoint_4`, P2-25), `update_source`, `stop_source`,
`set_loop_pitch`, `markers::bounds`, `set_collidable`, `set_draw_layer`
as 4a names them. `bt_render`: the model's draw, the render mode, the
tint (R-lower).

## 6. The cut

Six files as §1 lists the modules. `opening_update` is 95 lines of C: a
`match` on the six states; the three states that rumble call F23a first;
no other helper (each arm is short). `opening_enter_state` (45 lines)
and the rest are below the limit.

## 7. Idioms

- **`opening_enter_state`, by state** (then `start_animation`):
  `APPROACH`: C14, the position to `start`, the shot on its own marker
  with its own marker as the target, timer 0. `FLIGHT`: `hum` none, the
  timer. `SHRINK`: the timer, `hum` none, one packed sound. `FLASH`:
  `stop_shake(shake_to_stop)` **without a test for "none"**,
  `stop_loop_sound`, the timer, `set_draw_layer`. `DOOR_OPENS`: the
  send to the entrance's actor with `target_pitch` as a whole number,
  the timer = `target_pitch`. `AFTERMATH`: for world 0 a new shake whose
  handle is stored as it is, and the rumble; the timer = `target_yaw`.
- **`opening_update`:** `APPROACH` never ends by itself: the pod's
  `SHOT_END` message does (C17). In `FLIGHT` and `SHRINK` the position
  or scale is stepped only while the timer runs; on the expiry the next
  state is entered first and the position set to `end` after it.
- **The barriers' two message arms** differ per barrier only in which
  arm sets the flag (`flag_on_open_message`).
- **C8's test order:** the cheat is asked only when the flag is clear;
  the cutscene only when one of the two holds.
- **A step on a local float** (C3, C21): the frame time is read first,
  then the step function gets the field in a short borrow (5-0 K5
  point 7, with `local_mut`).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `entrygate`, `entrydoor`, `entrygrille`, `terryteeth` | a **gate** (on the door library) or a **barrier** (blown up) |
| the second kind of `ch/factory/entrydoors.c` | the **lock** (`gi_lock`) |
| `ch/worlddoors.c` | the **opening** sequence (`WorldOpening`; a controller, 5-0 N16) |
| its `actorData[0..3]`, `[4..7]`, `[3]`, byte of `[7]` | `start`, `end`, `shake_word`, `hum` |
| cheat 0xB | `OPEN_ALL_WORLDS` |
| message 0x90, 0x3F, 0xB | `EXPLODED` (4d L5's, D2), `STRUCK`, `SHOT_END` |
| the bars' `unk10`, `unk1C` | `shock_cooldown`, `fade_time` |

## 9. For the specification and the adapter

- **Gates:** the door's block by the library's model; `GateCreak` ↔ the
  float at actor +0x34; stubs `entrance_may_open`, `cheat_active`,
  `cutscene_runs`, `progress_flag` as `"random_bool"`; `play_packed`
  compared with its word.
- **Barriers:** one specification, run per entry; the reply register
  holds a marker of an actor of the case (the exploder); the exploder's
  three functions are stubs with the actor as an object argument.
- **The sequence:** `WorldOpening` ↔ the block's bytes as T11
  (`shake_word` over all words: 0, 1, a handle plus one, a handle);
  props as a list the stubs answer from (two ids, variants beside and
  at the world's); `main_node_camera_progress` below, at and above its
  clamp, and 1.0e6 for the stop; worlds 0 and 1 to 9; the argument of
  `MAP_LOADED` at the range's ends. The draw: display-list
  comparison in the three drawing states and one other.
- **The bars:** the two variants; `fade_time` 0, 1, 4; the timer at and
  around 0; the toucher's marker with bounds from the stub.
- **DEVIATIONS row (C14, Q-5a1-13):** without a matching first prop the
  original passes an undefined word as the shot; the port passes 0. The
  case is outside the specification (the maps have the props).
- **Unit tests only:** the descriptors' slots; `shake_to_stop` for 0.

## 10. Considered and rejected

- **One `WorldEntrance` kind with a per-world table** (the mapping's
  rust_notes): four of the eight differ in code, not in data; 5-0 fixes
  R-lib for the gates and R-param for the three barriers only.
- **`gate_flag` for Mayahem Temple's door too:** its first two calls are
  in the other order and a second cutscene is asked (the oracle compares
  the order).
- **`Option<ShakeRef>` for the sequence's shake:** the two stores
  disagree about the encoding (O4).
- **Writing the draw's moved position into a local copy of the actor:**
  the standard draw reads the actor (O8).
- **`flag_on_open_message` as an enum of the message:** two values, one
  test.

- **`set_exploder_pieces`, `set_exploder_option`** for the exploder's entry
  points 13 and 15: 4d L5's names `set_exploder_impact_sound`,
  `set_exploder_dust` (P2-167).

## 11. Open questions

- **Q-5a1-13 ([D], C14).** When no prop matches, the original passes an
  uninitialised word as the camera shot. Options: (a) 0 in the port, the
  case outside the specification (the game's map has the props); (b)
  model the stack word. Recommended: (a), a DEVIATIONS row.
  **Answered (2026-11-16, W4_W5 §E):** (a) as recommended (accepted after
  the explanation; the author's rule: defined but wrong behaviour is
  reproduced, an access beside a block panics): the port passes 0, with
  the DEVIATIONS row in §9.
- Q-5a1-5 (the two actor-bit views), Q-5a1-12 (the marker's halfword)
  apply.

## 12. Checks

- [x] All 37 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds and bands: §9 (timers, the clamp, the argument range).
- [x] Tables: scripts by O14; props by reference from the stubs.
- [x] Closed sets and sentinels: T8 (O2), T11 (O4), the states (K2).
- [x] No `&mut` output; O9's three cases named.
- [x] No duplicate type (grep for `Gate`, `Barrier`, `WorldOpening`,
      `EnergyBars`).
- [x] `opening_update`'s cut; no signature over seven parameters.
- [x] Repeated blocks: F1, F3, F13, F23a; O7 checked.
- [x] Names, data, no bodies, ids: as `door.md`.
- [x] The declarations compile (`src/world_entry_doors.rs`).
- [ ] Not checked: whether `_sujiggy_entrypoint_20` means "due" or "paid
      for" (4d's reading decides the method's name); which of the two
      `set_collidable` originals switches on; the range of worlds the
      opening sequence is sent (ten by the code's test).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, PS-1, PS-2.
- **M3.** This unit adds `CameraWorld::main_node_camera_progress` (capod entry 18) beside the other `main_*` pod methods (R-up; the free function exists in `pod.rs`).
- **M5 (D-W5-19).** The packed and script plays are PS-2's `play_packed_sound`, `play_packed_positional_sound`, `play_sound_script`.
- **0x0B (D-W5-10).** `Message::SHOT_END`, from PS-1. The cheat constant and the other module constants stay this unit's.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
