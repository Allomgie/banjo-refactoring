# Plan: `interactables::door` (from `ch/door.c`, `ch/doormake.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **PROGRESS NOTE of group 5a-1 (keep current; a resumed run starts here)**
>
> - **State (2026-11-16, first pass, Fable):** complete as a first version.
>   All seven plans are written; the declarations of all seven compile in
>   `workers/p5/g5a1` (`cargo check` clean against the snapshot and the
>   stand-ins). The run went to the end of the group's scope; what was not
>   checked is in each plan's §12.
> - **The cut into units** (7 units, 280 functions, 7,142 lines by the
>   mapping's shares; one plan per unit in this directory, named after the
>   unit's first module):
>
>   | Unit (plan file) | Modules (`interactables::…`) | Functions | Lines |
>   |---|---|---:|---:|
>   | `door.md` | `door` (the library) | 30 | 987 |
>   | `station_doors.md` | `station_doors` | 28 | 595 |
>   | `world_entry_doors.md` | `world_entry_doors` with its leaves (`barrier`, `witchyworld`, `grunty_industries`, `opening`), `cauldron_energy_bars` | 37 | 1,041 |
>   | `lobby_door.md` (Grunty Industries' doors and the two lobby doors) | `lobby_door`, `ggm_lobby_door`, `lift_doors`, `battery_door`, `roof_doors`, `main_entrance`, `washer_door`, `weldar_door` | 52 | 1,291 |
>   | `targitzan_temple.md` (Mayahem Temple and the two kickball lobbies) | `targitzan_temple::{internal_doors, statue_doors, broken_door_piece}`, `kickball_stadium_doors`, `colosseum_doors`, `jade_snake_grove_gate` | 32 | 855 |
>   | `arch_grill.md` (grills and gates that switches open) | `colosseum_portcullis`, `grill_door`, `waterfall_grill`, `slab_door`, `pine_grove_door`, `trash_can_lid`, `cauldron_keep_entry_door` | 66 | 1,330 |
>   | `ice_key_vault_door.md` (puzzle and character doors) | `ice_key_vault_door`, `van_door`, `small_trex_door`, `mermaid_statue_puzzle`, `davy_jones_locker_doors`, `old_king_coal_door`, `bottles_plant_grill`, `madame_grunty_tent_door` | 35 | 1,043 |
>
>   Porting order: `door` first (after 5-0's unit K0); every other unit
>   needs it; `colosseum_portcullis`, `station_doors`, `lobby_door` and
>   `world_entry_doors` also need 5a-2's switch library.
> - **Answers applied (2026-11-18):** P2-167 (the exploder's names are
>   4d L5's: `explode`, `set_exploder_impact_sound`, `set_exploder_dust`;
>   `world_entry_doors.md`), P2-163 (the shake's parameters `(axis,
>   amplitude, decay)`, `services.rs`), P1-15 and P1-17 (5-0's
>   `KindState::option_menu` and the kind items' home, in `local.rs` and
>   `kind.rs`). Round 2: Q-5a1-9's timers part (P3-21, APPLY_DECISIONS
>   #15: the grill's `TimerExpiry` id `WATERFALL_GRILL`, `arch_grill.md`).
>   Open: none of the catalog's. `cargo check` clean
>   (`workers/p5/g5a1`).
> - **Answers applied (2026-12-12; wave 5's catalog, only the entries
>   that name this group):** P1-03 with P1-01, P1-02 (0x07/0x08 module
>   constants, 0x0E `POD_NODE_REACHED`, 0x49 `MAP_LOADED`, 0x3F `STRUCK`,
>   0x40 `SHOT`, 0x1D/0x1E 4d T3's names, 0x77 `FIRST_PERSON_RAISED`),
>   P1-16 (the slab switch), P1-23 (Q-5d4-1), P2-12 (`floor_flag`),
>   P2-13 (option 0x8000), P4-01 (`enable_timer`), P1-07 (`TannoyWorld`),
>   P1-24 (`is_spawned`), P2-25 (`clear_activity_radius`); `cargo check`:
>   see `wave5/APPLY_A.md`. Open: none (this group's own questions are
>   out of the catalog's scope).
> - **Answers applied (2026-12-13, round 2; wave 4's `QUESTIONS_W4_W5.md`
>   §E and §E2):** Q-5a1-2, -11, -13, -14, -15 (Answered lines; Q-5a1-15's
>   panic in `targitzan_temple.md` C4, C14, §9, §10; Q-5a1-13's DEVIATIONS
>   row in `world_entry_doors.md` §9; Q-5a1-14's placement check in
>   `lobby_door.md`); `APPLY_ROUND2.md` D2 (0x90 `EXPLODED` in
>   `world_entry_doors.md`) and D6 (one name for the portcullis switches'
>   flags, `arch_grill.md`). §E leaves Q-5a1-1, -3 to -8, -10, -12, -16,
>   -17, -18 for the plan check (no Answered line); Q-5a1-9 was answered
>   2026-11-18.
> - **Read in full (C):** every TU of the group, 55 files: `ch/door.c`,
>   `ch/doormake.c` and the 53 member TUs the mapping lists (the three
>   shared TUs `ch/factory/battery.c`, `ch/factory/roofbits.c`,
>   `ch/madamegrunty.c` whole); `ch/swit.c` whole (5a-2's library, read
>   for the members' switches). Of the 24 TUs of other groups that call
>   the door library: the call sites with their arguments only
>   (`tools/callsof.py`). One function's assembly was read for Q-4a-14
>   (`chdoormake_entrypoint_0`, from the pinned ELF; `tools/dis.sh`).
> - **Read (documents):** both briefs, the planner brief, 5-0's interface
>   plan whole with its scratch crate, `QUESTIONS_W4_W5.md`, the mapping
>   entries of all 55 TU parts in full. **By grep only** (the rows that
>   name a callee of this group): the interface plans of 4a to 4d, the 4a
>   group plans, the planners' scratch crates (`tools/sigs.py`,
>   `tools/callees.py`), the snapshot's `kind.rs`, `array.rs`,
>   `messages.rs`. **Not read:** stage F's record beyond what 5-0 repeats;
>   ARCHITECTURE, PORTING_GUIDE, VERIFICATION, REVIEW_CRITERIA (the
>   planner brief's and 5-0's distillation was used); `mapping/types.toml`
>   (not grepped: every type of the group is new and 5-0 found none of its
>   own in the crates).
> - **Scripts** in `workers/p5/g5a1/tools/`: `mine.py [full]` (the group's
>   TU parts from the mapping), `callsof.py <regex…>` (call sites with
>   arguments, all TUs), `callees.py` (the group's callees with the ported
>   item and the plan row that names each; writes `out/callees.txt`),
>   `sigs.py <original…>` (the declaration a planner's scratch crate gives
>   an original), `rd.py`, `rdpart.sh` (a TU for reading), `dis.sh`.
> - **Next:** the author's answers to Q-5a1-1 to Q-5a1-18 (Q-5a1-1 to -11 in this file's
>   §11, -12 to -18 in the units' plans); then the reconciliation with
>   5a-2's plan (the switch library's names: Q-5a1-6) before the member
>   units are ported.

## 1. Summary

The library every door of the game is built on (50 TUs). A member's first
update calls one of five builders, which make the door's state in data
block 0 for one motion (turn about the yaw or the pitch, slide, slide and
roll, fade) and put a door whose flag says "open" into its open pose at
once; setters then fill times, sounds and the two event records. The
update hook runs the door's state machine on the actor's state number
(closed, delay, opening, open, delay, closing, and two states that wait
for a camera shot's cue), the message hook opens, closes and reacts to the
cutscene's, the pod's and the player's messages.

Shape: one state struct `Door` (T1) in data block 0, read into locals and
written in short borrows (5-0's K5); sixteen public functions (5-0's F1
rows, here with full signatures: F1 to F5, F9 to F17, F28) and fourteen
private ones; the sound presets are ROM rows in `DoorData`. No state
outside the actor.

## 2. Contract (ids C…)

Abbreviations: "block" is the door's state; "state" the actor's state
number; `flag(x)` is `ProgressWorld::progress_flag`. Every function reads
the block through `block::<W, Door>(world, actor, 0)`; the adapter gives
the case the block as an object behind the handle at actor +0x82 (5-0
§3.9 point 2). The call-site counts in the first column are approximate
(`tools/callsof.py` lists them all, with their arguments).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values, wraps | Argument domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chdoormake` (the five builders) | w block: motion, options, flag, move time (the default), both delays 0, both events' `armed` false and `cutscene` 0; every other byte of an existing block stays | *block made or kept* (R-zero); `set_active(true)` if `FOLLOWS_FLAG` | none | the flag's low 16 bits are stored: `None` is the stored -1 | motion: the five constants; flag: §9. A: the two spare bits of +0x08, the byte +0x09 and +0x06 pass through |
| C2 | `func_808000B8_chdoormake` (builders, twice each) | r state, options; w lifecycle bit 16 (`visible`, Q-5a1-3) | state `CLOSED`: `set_prop_flag` if `SOLID_PROP`, visible if `HIDDEN_WHEN_OPEN`; state `OPEN`: `clear_prop_flag`, not visible; other states nothing | none | – | states 0 to 63 |
| C3 | `chdoormake_entrypoint_0`, `chdoormake_entrypoint_1` (7 and 1 call sites) **[D]** | w block pose[0], pose[1]; yaw (or pitch) | C1; `normalize_degrees(angle + own angle)`; C8; then by C6a | **the conversions of the open and of the closed angle to whole degrees, each after C1's stores; the second after the first's store** (O9: §9) | the angles' low 16 bits (wrap named: `as i32 as i16`) | [D] confirmed from the assembly: the options and the flag reach C1 as the callers' third and fourth argument (Q-4a-14) |
| C4 | `chdoormake_entrypoint_3` (about 50 call sites), `chdoormake_entrypoint_2` (1) | w block pose[0..6] (`_2`: pose[6]); position (`_2`: roll) | C1; `float_to_short` (closed pose); `add_assign_direction`; `float_to_short` (open pose); `_2`: `distance`, `scaled_model_radius`; C8; C6a | **each of the six position conversions, after C1's and the earlier components' stores; `_2`: the roll's conversion (a model radius of 0 gives an infinite quotient), after both poses** (O9) | as C3; the roll is stored in 1/256 degree | yaw, pitch, distance: any float; the position inside ±32,767 for a run without a stop |
| C5 | `chdoormake_entrypoint_4` (3 call sites) | – | C1; C8; C6a with `set_alpha_and_stop_fade(0)` | none | – | – |
| C6a | (the builders' common end; helper F6a) | r state; w state, the open pose | if C8 or state `OPEN`: with `DELETE_WHEN_OPEN` `mark_for_deletion` → `Deleted`; else the open pose, `start_animation(OPEN)`, (slide, roll: `sync_marker_rotation`), C2 → `Open`; else C2 → `Closed` | none | – | the state before the call: 1 and 4 are what the members set; N: in `_0`/`_1` the open pose is written without `sync_marker_rotation`, as the original |
| C7 | `chdoormake_entrypoint_5`, `chdoormake_entrypoint_6`, `chdoormake_entrypoint_7` | w move time, open delay, close delay | – | **the conversion of 256 × seconds, before the one store** | the low 16 bits of the truncated product (wrap from 128 s) | seconds 0 to 9 at the call sites; `_5` also from the message hook (C28) |
| C8 | `func_808008C4_chdoormake` | r flag, options | none without a flag; `FLAG_MEANS_CLOSED`: `!flag(f)`; else `flag(f) && flag(DOORS_MAY_OPEN)` (the second only if the first is set) | none | – | stub results: both flags both ways |
| C9 | `chdoormake_entrypoint_8` (40 call sites) | w block's three sound records | – | none | the preset indexes the three tables as it comes | presets 1 to 16 at the call sites and two table-driven members (Klungo's doors): panic outside `sound_presets` (Q-5a1-2) |
| C10 | `chdoormake_entrypoint_9` (24) | w event: shot, shot options, `armed` true, shown flag 0 | – | none | shot: the low byte; options: the low 16 bits | index 0 or 1 at every call site: panic otherwise (Q-5a1-2) |
| C11 | `chdoormake_entrypoint_10` (6) | w event's shown flag | – | none | the low 15 bits | as C10 |
| C12 | `chdoormake_entrypoint_11` (2) | w event's mark (provisional, D-W5-16) | – | **the conversion, before the store** | as C7 | as C10 |
| C13 | `chdoormake_entrypoint_12` (5) | w event's cutscene | – | none | the low byte | as C10 |
| C14 | `chdoor_entrypoint_0` (a hook; 13 members call it) | – | C15, C17 | – | – | – |
| C15 | `func_80800028_chdoor` | r/w timer; r block | `CLOSED`: `FOLLOWS_FLAG`: `flag(f)` → C20; else event 0's cutscene ≠ 0 and `cutscene_runs` → C20. `OPEN_DELAY`: `step_timer` → C23(`OPENING`). `OPENING`: C15a. `OPEN` with `CLOSES`: `FOLLOWS_FLAG`: `!flag(f)` → C21; else event 1's cutscene as above → C21; then `CLOSES_AT_ONCE` → C21 (a second time is possible). `CLOSE_DELAY`, `CLOSING`: the mirror. Other states: nothing | none of its own | a door with `FOLLOWS_FLAG` and without a flag asks flag −1 in the original; no caller makes one: panic (Q-5a1-2) | states 0 to 63 |
| C15a | (the two motion states; helper F18a) | r/w timer | `step_timer`; `remap_cosine_eased(timer, 0, move time, …)`; C16; C19 when the timer crosses the lead time downwards; when the timer ran out: C23 (`OPEN` or `CLOSED`), `send_message` to itself (`DOOR_OPENED` or `DOOR_CLOSED`) | C16's | – | the band of the lead time: §9 |
| C16 | `func_8080032C_chdoor` | w yaw, pitch, position, roll or alpha by motion | by motion: `signed_angle_difference`; or `short_to_float` ×2, `lerp`; fade: `set_alpha_and_stop_fade`; then `sync_marker_rotation`; with `PUSHES_OUT`: `scaled_model_bounds`, `keep_out_of_turned_box(position, rotation, low, high, 2)` | **fade: the conversion of the alpha, before the alpha's store** (unreachable for an amount in 0 to 1) | the alpha as it converts | amount 0 to 1 from C15a; motions outside the five: only the sync and the push (O2) |
| C17 | `func_8080050C_chdoor` | r state, loop sound, the actor's loop source (+0x5F) | if the record has a sound and (the door moves or a source runs): `set_default_sound`, `set_default_volume`, `set_default_pitch`, `update_loop_sound(position, moving, script)` | none | pitch: the value / 256 | – |
| C18, C19 | `func_808005E4_chdoor`, `func_8080069C_chdoor` | r start / end sound | if the record has a sound and plays for the direction: the three defaults, `play_one_shot(position, script)` | none | – | – |
| C20 | `func_80800754_chdoor` | r block; w state, the closed pose | `flag(DOORS_MAY_OPEN)`: unset → nothing at all; state by the open delay; `WAITS_FOR_SHOT` and (no `SHOT_ONCE` or `!flag(event 0's shown flag)`) → `AWAITING_OPENING_SHOT`; C23; the closed pose by motion; `sync_marker_rotation` | none | the shown flag is asked as stored, also 0 | – |
| C21 | `func_808008A0_chdoor` | as C20 with the open pose, event 1 | as C20 without the first flag test | none | – | – |
| C22 | `func_808009F4_chdoor` | r state, timer; w timer | `CLOSED`, `OPEN_DELAY`, `AWAITING_OPENING_SHOT`: C20 without delay; `CLOSING`: C23(`OPENING`), timer = move time − old timer; `OPENING`: the mirror; `OPEN`, `CLOSE_DELAY`, `AWAITING_CLOSING_SHOT`: C21 without delay | none | – | N: the original zeroes the delay in the block around the call and restores it; no call in between can observe it (§10) |
| C23 | `func_80800B14_chdoor` | r block, old state; w state, timer, `reverse_pending`, lifecycle bit 16 | with `reverse_pending`: C23a and return. Else `start_animation(state)`, then by state (§7): `stop_loop_sound`, `set_active`, C25, the shake and the rumble, C24, the jingles, C18, the prop flag, `mark_for_deletion` | none | the timer is the stored time / 256 | states 1 to 8 from the callers; others: only `start_animation` (O2) |
| C23a | (helper F26a) | w state, timer, `reverse_pending` false | old state `OPENING`: `start_animation(CLOSING)`, C24(1), timer = move time; `CLOSING`: `start_animation(OPENING)`, C24(0) if no open delay, timer; any other old state: nothing but the cleared bit | none | – | N: the state asked for is dropped, as the original |
| C24 | `func_80800FC0_chdoor` | r event | if `armed`: with `SHOT_ONCE` and a shown flag ≠ 0: `replace_progress_flag(flag, true)`, the shot only if it was clear; else the shot: `main_enter_pod_with_node_camera(marker, none, shot, options)` | none | options zero-extended from 16 bits | A: the marker is the actor's own, an object of the case |
| C25 | `func_80801330_chdoor` | r flag, options | with a flag and without `KEEPS_FLAG`: `store_progress_flag(f, open)`, inverted by `FLAG_MEANS_CLOSED` | none | – | – |
| C26 | `func_808013C0_chdoor` | r position, yaw, block | `player_position_of`; `abs_f32`; `sin_cos_degrees`; `yaw_of`; `set_xz_direction`; `add_assign`; `segments_intersect_xz`; C22 | none | – | the bands of the height test and of the line: §9 |
| C28 | `chdoor_entrypoint_1` (a hook; 21 members call it) | r/w block | §7's table of messages | **`OPEN` with an argument and a move time of 0: C7's conversion, before its store** (O9) | the argument becomes the seconds as a float | messages: all; the argument of `OPEN`: 0 and the seconds the opening sequence sends |

Exceptions:

- **O6: none.** Every result is returned.
- **O7, O9 (C3, C4): the builders store field by field in the original's
  order.** The block is written by C1, then each pose component after its
  own conversion (5-0 K5 point 5). `Door` is therefore not built as a
  value and stored once; F1 to F4 write through `block_mut` in the order
  of the contract. Stopping inputs: C3: the actor's yaw (pitch) 3.0e9
  (the closed angle's conversion: C1's stores and pose[0] are in memory);
  `angle` NaN (the open angle's conversion: C1's stores only). C4: a
  position x of 3.0e9 (C1's stores only), a `distance` of 1.0e10 (the
  closed pose stored, the open pose's first component not); `_2`: a model
  radius of 0 from the stub (both poses stored, pose[6] not).
- **O9 (C7, C12, C28):** seconds 1.0e7 (the product leaves the range of a
  word): nothing is stored. For C28: message `OPEN` with argument
  9,000,000 on a door whose move time is 0.
- **O8 (T5 of `targitzan_temple.md`):** one member stores a byte of its
  own into the top byte of `options`; the library never writes `options`
  after C1 and tests none of the top eight bits.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the 0x48-byte block behind data block 0 (`DoorMakeState1527` and five more views of it in the two TUs) | game state | `Door` (T1), by R-block in data block 0 |
| the actor's state number, timer (+0x58), loop source (+0x5F), lifecycle bit 16, the `active` bit | game state | the actor's fields under their owners' names; bit 16: Q-5a1-3 |
| `D_808009A0`, `D_80800A0C`, `D_80800AC0` (`ch/doormake.c`) | initialised data | `DoorData::sound_presets` (T9): the loader zips the three tables row by row over the rows all three have; the third table's one extra row is not loaded (no preset reaches it without leaving the other two) |
| `D_808015B0_chdoor` | initialised data | `DoorData::sound_script` (a `SoundScriptRef`, O14) |

## 4. Types (ids T…)

Declared and compiled in `workers/p5/g5a1/src/door.rs` (the declarations
there are the plan's; not repeated here in full).

| Id | Type | Fields → original | Rules |
|---|---|---|---|
| T1 | `Door` (`Clone, Debug, Default, PartialEq`; all fields `pub`, O11) | `options` +0x00; `flag: Option<GameFlag>` +0x04 (`i16`, −1 none); `motion` +0x08 bits 7..2 of the byte; `reverse_pending: bool` +0x08 bit 1; `move_time`, `open_delay`, `close_delay: i16` +0x0A, +0x0C, +0x0E; `pose: [i16; 7]` +0x10; `events: [DoorEvent; 2]` +0x1E; `loop_sound` +0x2E; `start_sound` +0x34; `end_sound` +0x3E | O4 (`flag`: both tests are `== -1`); O1 (`reverse_pending`: stored 0 or 1, only tested); O3 (`pose`: the motions share the bytes; views `open_angle`, `closed_angle`, `closed_position`, `open_position`, `open_roll`); O10 (the spare bits are the adapter's); `Default` is the zeroed block (R-zero) |
| T2 | `DoorOptions(pub u32)` with sixteen constants, `has`, `with` | the word as the builder got it | O1/O2: a raw word, bits tested; bits no constant names are kept (0x8000 is passed by two members and tested by nobody: a raw value until its reader is known, P2-13; the top byte: `targitzan_temple.md`) |
| T3 | `DoorMotion(pub u8)`: `YAW` 1, `SLIDE` 2, `PITCH` 3, `ROLL` 4, `FADE` 5 | six bits | O2 as 5-0 fixes it (a newtype: the bits are stored as they come; other values move nothing) |
| T4 | `DoorStart { Deleted, Closed, Open }`, `exists()` | the builders' 0, 1, 2 | O2: produced by the builders alone |
| T5 | `DoorEvent` | `shot_options: u16` +0 (provisional, D-W5-15); `cutscene: u8` +2; `shot: u8` +3; `armed: bool` +4 bit 15; `shown_flag: GameFlag` +4 bits 14..0; `mark: i16` +6 (provisional, D-W5-16; was `delay`) | O1 (`armed`); O4 (`cutscene`: 0 is "none" in the update, asked as it is by the cutscene's message; `shown_flag`: 0 is "none" for the shot and flag 0 for the wait: neither is an `Option`) |
| T6, T7 | `DoorLoopSound { sound, volume, pitch: i16 }`, `DoorCueSound { on_opening, on_closing, sound, volume, pitch: i16 }`, `plays(opening)` | the block's three records, copied from the ROM rows | O1: `on_opening`, `on_closing` and `sound` are words of ROM rows, only tested: raw with predicates |
| T8, T9 | `DoorSounds`, `DoorData { sound_presets: Vec<DoorSounds>, sound_script: SoundScriptRef }` | §3 | R-rows, R-1.10; `Content::interactables.door` |
| T10 | eight `pub const … : AnimationIndex` (`CLOSED` … `AWAITING_CLOSING_SHOT`), `DEFAULT_MOVE_TIME: i16`, `END_SOUND_LEAD: f32` | literals of the code | K2's state numbers; the members use `door::OPEN` and `door::CLOSED` |
| T11 | `DoorWorld` (bundle) | – | K3; the members' bundles name it |

Catalogue entries (`types.toml` fragment): `Door` (aliases
`DoorMakeState1527`, `DoorState`, `DoorLocal`, `DoorData`,
`DoorFlagState`, `DoorMakeFlags60`, `DoorLoopSound` of the two TUs);
`DoorEvent` (`DoorMakeEventRecord`, `DoorEnt`, `DoorEntry`,
`DoorMakeChannel1527`); `DoorOptions`, `DoorMotion`, `DoorStart`,
`DoorLoopSound`, `DoorCueSound`, `DoorSounds`, `DoorData` (new).

Constants this unit adds to the id spaces (5-0 §4.3; names from the
headers where they have one): the module constants
`door::messages::{OPEN (7), CLOSE (8)}` (P1-01 rule 2, P1-03: 0x07/0x08
have other meanings; the switches' are 5a-2's `switch::messages`); the
global `POD_NODE_REACHED` (0xE, P1-03; was `SHOT_CUE`), 4a group 2's
`MAP_LOADED` (0x49, P1-02; was `CUTSCENE_STEP`; on main), `CALL_OUT`
(0x6F; on main: its doc names this hook as the receiver; was
`PLAYER_PASSES`), `DOOR_OPENED` (0x9D), `DOOR_CLOSED` (0x9E); `GameFlag::DOORS_MAY_OPEN`
(0x9CC); the two jingles' track numbers as constants of the type
`MusicWorld` has for a track.

## 5. Functions (ids F…)

`W: DoorWorld`; every function takes `world: &mut W, actor: ActorIndex`
first. Signatures: `src/door.rs`. "pub" are 5-0's F1 rows; all are fixed.

| Id | Original | Rust item | Kind | Contract |
|---|---|---|---|---|
| F1, F2 | `chdoormake_entrypoint_0`, `_1` | `pub fn make_yaw(…, angle: f32, options: DoorOptions, flag: Option<GameFlag>) -> DoorStart`, `make_pitch` (same) | ported; copies that differ in the axis; their shared end is F6a | C3 |
| F3, F4 | `chdoormake_entrypoint_2`, `_3` | `pub fn make_rolling(…, yaw: f32, pitch: f32, distance: f32, options, flag) -> DoorStart`, `make_sliding` (same) | ported; copies that differ (the roll) | C4 |
| F5 | `chdoormake_entrypoint_4` | `pub fn make_fading(…, options, flag) -> DoorStart` | ported | C5 |
| F6 | `func_80800000_chdoormake` | `fn make_block(…, motion: DoorMotion, options, flag)` | ported; the original's result (the block's address) is not returned: the callers reach the block again | C1 |
| F6a | – | `fn finish_build(…, options, open: fn(&mut W, ActorIndex)) -> DoorStart` | helper (the block the five builders repeat; `open` writes the motion's open pose; O7: the order of C6a) | C6a; preferred |
| F7 | `func_808000B8_chdoormake` | `fn apply_rest_state(…)` | ported | C2 |
| F8 | `func_808008C4_chdoormake` | `fn flag_says_open(…) -> bool` | ported | C8 |
| F9–F11 | `chdoormake_entrypoint_5`, `_6`, `_7` | `pub fn set_move_time(…, seconds: f32)`, `set_open_delay`, `set_close_delay` | ported; copies that differ in the field; shared: F11a `fn to_ticks(seconds: f32) -> i16` (the conversion and the wrap) | C7 |
| F12 | `chdoormake_entrypoint_8` | `pub fn use_sound_preset(…, preset: usize)` | ported | C9 |
| F13 | `chdoormake_entrypoint_9` | `pub fn set_event(…, index: usize, shot: u8, shot_options: u16)` | ported (Q-5a1-1; provisional, D-W5-15: `u16`, the call converts with `PodFlags(u32::from(options))`; 5-0's F1 row changes) | C10 |
| F14 | `chdoormake_entrypoint_10` | `pub fn set_event_flag(…, index: usize, flag: GameFlag)` | ported | C11 |
| F15 | `chdoormake_entrypoint_11` | `pub fn set_event_mark(…, index: usize, mark: f32)` (provisional, D-W5-16; was 5-0's `set_event_delay`) | ported | C12 |
| F16 | `chdoormake_entrypoint_12` | `pub fn set_event_cutscene(…, index: usize, cutscene: u8)` | ported | C13 |
| F17 | `chdoor_entrypoint_0` | `pub fn update(…)` | ported; a hook value | C14 |
| F18 | `func_80800028_chdoor` | `fn step_state(…)` with F18a `fn step_motion(…, opening: bool)` | ported; the two motion arms are one helper (O7: same order in both) | C15, C15a |
| F19 | `func_8080032C_chdoor` | `fn set_pose(…, open_amount: f32)` | ported | C16 |
| F20 | `func_8080050C_chdoor` | `fn update_loop_sound(…)` | ported | C17 |
| F21, F22 | `func_808005E4_chdoor`, `func_8080069C_chdoor` | `fn play_start_sound(…, opening: bool)`, `fn play_end_sound(…, opening: bool)` over F22a `fn play_cue_sound(…, cue: DoorCueSound, opening: bool)` | ported; copies that differ in the record | C18, C19 |
| F23, F24 | `func_80800754_chdoor`, `func_808008A0_chdoor` | `fn begin_opening(…, skip_delay: bool)`, `fn begin_closing(…, skip_delay: bool)` | ported; copies that differ (the first flag test, the event, the pose) | C20, C21; `skip_delay` preferred (§10) |
| F25 | `func_808009F4_chdoor` | `fn player_went_through(…)` | ported | C22 |
| F26 | `func_80800B14_chdoor` | `fn enter_state(…, state: AnimationIndex)` with F26a `fn turn_round(…, old_state: AnimationIndex)` | ported; cut at the early return | C23, C23a |
| F27 | `func_80800FC0_chdoor` | `fn start_event_shot(…, index: usize)` | ported | C24 |
| F28 | `chdoor_entrypoint_1` | `pub fn on_message(…, message: Message, argument: i32) -> i32` | ported; a hook value | C28 |
| F29 | `func_80801330_chdoor` | `fn store_flag(…, open: bool)` | ported | C25 |
| F30 | `func_808013C0_chdoor` | `fn player_crossed(…, player: PlayerSlot) -> bool` | ported | C26 |

30 originals: 30 ported (F9–F11, F21/F22 and F23/F24 over shared
helpers); none merged, deferred or dropped. Private items are
`pub(crate)` where a member's test needs them; no member calls them.

The bundle: `DoorWorld: ActorWorld + ContentWorld + ProgressWorld +
CutsceneWorld + CameraWorld + PlayerWorld + DeflectWorld + EngineWorld +
SoundWorld + FrameworkWorld` plus the bounds of the kit functions it
calls directly (`start_animation`, `set_active`, `sync_marker_rotation`,
`set_prop_flag`, `clear_prop_flag`, `set_alpha_and_stop_fade`,
`play_one_shot`, `update_loop_sound`, `stop_loop_sound`,
`scaled_model_radius`, `scaled_model_bounds`).

**Demand (R-up; the owner names the method; checked against main
2026-12-19):** on main: `ProgressWorld::store_progress_flag(flag, i32)`
(`func_800DA3B8`); `CameraWorld::start_shake_at` and `set_shake_range`
(`func_800E1610`, `func_800E148C`); `CameraWorld::main_enter_pod_with_node_camera(track:
Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool`
(`capod_entrypoint_13`: the door passes its own marker, none, the shot,
the shot's options as `PodFlags`) and `CameraWorld::main_node_camera_passed(mark:
f32) -> bool` (`capod_entrypoint_17`: the event's word / 256 as the
mark); `physics::deflect::keep_out_of_turned_box(world, position,
rotation, min, max, KeepOutMask) -> KeepOutMask` (`_sudeflect_entrypoint_3`,
bound `DeflectWorld`; the literal 2 is a `KeepOutMask`); `PlayerWorld`:
`player_position_of`, `yaw_of`. **Missing on main:** `SoundWorld`'s
default sound, volume and pitch (`func_800C4B7C`, `func_800C4B70`,
`func_800C4B64`: only `bt_audio`'s `Sfx::set_default_*` and local
service traits of 4d modules; the kit's `play_one_shot` path needs them
too): three `SoundWorld` methods.

## 6. The cut

One file, `interactables/door.rs`, in this order: types, the builders
with their helpers, the setters, the hooks, the state machine. About 700
lines; if the porter splits it, `door/build.rs` (F1 to F16) and
`door/run.rs` (F17 to F30) under `door/mod.rs` (preferred).

- **`enter_state` (100 lines of C):** the early part is `turn_round`;
  the rest is one `match` on the state with eight arms and a last arm
  that does nothing, each arm the original's calls in its order. No
  further helper: the arms share single calls, not blocks.
- **`step_state` (85 lines):** a `match` on the state; the two motion
  arms call `step_motion`.
- **The builders' common end** repeats five times: F6a. The two angle
  builders and the two slide builders stay separate functions (their
  stores before the end differ and their order decides the stop points).
- **Poses by motion** occur three times (`set_pose`, `begin_opening`,
  `begin_closing`) with different content each time: three `match`es on
  `DoorMotion`, no helper.

## 7. Idioms

- **The message hook** is a `match` on the message with these arms and
  results; every other message answers 0:

  | Message | What | Reply |
  |---|---|---|
  | `OPEN` | with a non-zero argument and a move time of 0: `set_move_time(argument as f32)`. Then `CLOSING`: `reverse_pending` set; `CLOSED`: `begin_opening` | 1 |
  | `CLOSE` | without `CLOSES`: 0. `OPENING`: `reverse_pending`; `OPEN`: `begin_closing` | 1 |
  | `MAP_LOADED` | `cutscene_runs(event 0's cutscene)` → `begin_opening`, 1; else the same for event 1 and `begin_closing`, 1; else 0. The ids are asked as stored, also 0 (the original's "not −1" test of a byte is always true) | 1 or 0 |
  | `CALL_OUT` | without the option 0; else `player_crossed(argument as the player's slot)` | its result |
  | `POD_NODE_REACHED` | without `WAITS_FOR_SHOT`: 2. The argument is event 0's shot: `main_node_camera_passed(mark)` (provisional, D-W5-16) non-zero → `enter_state(OPENING)`; else the argument is event 1's shot: the same → `enter_state(CLOSING)` | 3 |

- **`enter_state`'s arms**, in the original's order of calls: `CLOSED`:
  stop the loop, `set_active(FOLLOWS_FLAG or STAYS_ACTIVE)`,
  `store_flag(false)`, the shake and the rumble with `SHAKES_WHEN_SHUT`.
  `OPEN_DELAY`: shot 0, timer, active. `OPENING`: the jingle, shot 0 if
  there is no open delay, timer, start sound, active, `store_flag(true)`.
  `OPEN`: stop the loop, active as `CLOSED`, the prop flag cleared,
  hidden, `mark_for_deletion` with `DELETE_WHEN_OPEN`. `CLOSE_DELAY`,
  `CLOSING`: the mirror with shot 1 (the prop flag set and visible on
  entering `CLOSING`; no flag store). The two waiting states: the shot,
  `set_active(STAYS_ACTIVE)`.
- **The actor's state after a send:** C15a sends to its own actor after
  `enter_state`; a member's hook may run inside (the station doors delete
  themselves). Nothing is read from the block after the send.
- **`player_went_through`:** the remaining time of a reversed motion is
  the move time minus the timer, computed before `enter_state` and stored
  after it (`enter_state` sets the timer).
- **`flag(DOORS_MAY_OPEN)`** is asked first in `begin_opening` and decides
  everything: without it the function does nothing, also no pose.
- **The preset's copy** is three plain struct copies; the block's sound
  records hold values, not a reference to the row (the original copies).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the block | the door's **state** (`Door`); "block" only for the storage |
| `flags` (+0x00) | **options** (5-0 N11: "options is a flag word") |
| `flag_id` | the door's **flag** |
| the record at +0x1E | an **event** (5-0's word): its **shot**, its **cutscene**, its **shown flag**, its **mark** (Q-5a1-4; provisional, D-W5-16) |
| states 7, 8 | **awaiting the opening / closing shot** (the decompilation's "locked") |
| option 0x800 with `func_8010A624` / `func_8010A63C` | **solid prop**, with 4a group 3's names for the two setters |
| option 0x10000 with `_sudeflect_entrypoint_3` | **pushes out** |
| `open_amount` | the same (0 closed, 1 open) |
| kinds 1 to 5 | `DoorMotion::{YAW, SLIDE, PITCH, ROLL, FADE}` |
| messages 0x9D, 0x9E | `DOOR_OPENED`, `DOOR_CLOSED` |

Vocabulary: a door **opens**, **closes**, is **open**, **closed**
(never "shut" in an identifier of the library); a **motion** is one
opening or closing; a **pose** is where the door stands; a **preset** is
a row of sounds.

## 9. For the specification and the adapter

- **The model of `Door`** (shared with every member's adapter, 5-0 §9):
  the 0x48 bytes field by field as T1; `flag` ↔ the `i16` (−1 ↔ `None`;
  the specification draws the flag from −1 and the non-negative values:
  a negative value other than −1 is outside the domain, Q-5a1-2);
  `motion` and `reverse_pending` ↔ the byte +0x08 with its two low bits
  (bit 0 and the byte +0x09 kept from the input); `armed` and
  `shown_flag` ↔ the halfword. `Default` ↔ zeros (unit test).
- **Raw values to draw:** options over all 32 bits (specials: each named
  bit alone, the members' words of `callsof.py`'s list); motion 0 to 63
  (specials 0, 1 to 5, 6); states 0 to 63 (specials 0 to 9); the pose
  words over the whole `i16` range; `cutscene` 0, 1, 0xFF; `shown_flag`
  0 and a set and a clear flag; the cue sounds' two words 0, 1 and 2.
- **Thresholds:** the end sound's lead: timers of both sides at the
  previous and the current frame (previous at, just above; current just
  below, at); the timer's end (`step_timer`'s band of 5-0 §9); a move
  time of 0 (the remap's range is empty: the original's result for it
  stays, R-4.5a). `player_crossed`: the height difference at the limit,
  just below and above, on a sliding door (the closed pose's height) and
  another; the player's path touching the door's line at an end point.
  `OPEN`'s argument: 0, 1, 127, 128 (the wrap), 9,000,000 (the stop).
- **Stopping inputs:** the list under §2's exceptions, one case each.
- **Stubs, with results:** `progress_flag` (`"random_bool"`, the flag as
  an argument: `DOORS_MAY_OPEN` and the door's own must differ in at
  least one case), `replace_progress_flag` (bool), `cutscene_runs`
  (bool), `main_enter_pod_with_node_camera` (bool, unused), `main_node_camera_passed`
  (the integer as it is: 0 and non-zero), `player_position_of`, `yaw_of`,
  `scaled_model_radius` (specials 0), `scaled_model_bounds`,
  `keep_out_of_turned_box`, the three sound defaults, the shake's two calls,
  the rumble, `start_track`. The kit and `bt_core::math` run for real.
- **Messages to itself:** the two "motion ended" messages reach the
  member's hook: a callback stub of the kind (I19).
- **Unit tests only:** `DoorOptions::has` and `with`; the views of
  `pose`; `to_ticks` at the wrap; that `sound_presets` has the rows of
  the three tables (against the image, no values in the test).
- **Runner:** nothing beyond 5-0 §9's list (a data block as an object of
  the case).

## 10. Considered and rejected

- **`Door` built as a value and stored once at the builder's end:** the
  pose conversions stop between the stores (O7, O9).
- **An `enum DoorMotion` with the pose as payload** (`Slide { closed,
  open }`): O3; a member's cutscene test reads the closed pose's second
  word whatever the motion, and the adapter maps seven words.
- **`Option<GameFlag>` for an event's shown flag, `Option<u8>` for its
  cutscene:** O4, two tests that differ.
- **`bool` for the cue sounds' direction words:** O1, ROM rows.
- **Zeroing the delay in the block around `begin_opening` as the
  original does:** nothing between the two stores can stop or reads the
  block from outside the library, so a parameter gives the same states;
  if the oracle shows otherwise (a stub that reads the block), the porter
  returns to the original's three stores and reports it.
- **One `make(…, DoorMotionParams)` builder:** five entry points with
  different stores and stop points; the members read better with the
  five names (5-0 fixes them).
- **A `DoorConfig` struct that a member fills and hands over** (the
  mapping's rust_notes): the members call the setters conditionally and
  between other calls whose order the oracle compares (5-0 §10).
- **`reverse_pending` as a state of the state machine:** it is a bit of
  the block that survives until the next `enter_state`, whatever state
  asks.

## 11. Open questions (ids Q-5a1-…)

Group-wide questions are written here once.

- **Q-5d4-1 (5d-4's temple door, against this plan), answered
  (2026-12-12, P1-23):** 5a-1 agrees: `door::on_message` serves unchanged
  as a descriptor's message hook; 5d-4's temple door names it directly
  if the assembly shows no register change before the jump.

- **Q-5a1-1 (against 5-0 §5.2, F1's `set_event`).** 5-0 fixes
  `set_event(…, kind: u8, value: i16)`. The two are the camera shot and
  the flags the shot starts with; the flags are read back zero-extended.
  Options: (a) keep the types, name the parameters `shot` and
  `shot_options` (planned so); (b) `shot_options: u16` in the signature
  and the field. Recommended: (b) when 5-0 is next touched; assumed: (a).
- **Q-5a1-2 (O5, the library's domains).** Narrowed to what the callers
  produce, with a panic outside: the event's index to 0 and 1 (all 37
  call sites pass a literal); the sound preset to the loaded rows (38
  call sites pass 1 to 16; Klungo's doors take it from their table: 5b-5
  names the range); the door's flag to −1 and the non-negative flag
  numbers (the dino switches read it from a table as an unsigned
  halfword whose all-ones value is "none": 5a-2 converts); `FOLLOWS_FLAG`
  only with a flag (none of the 50 call sites combines the option with
  −1; the original would ask the flag −1). Recommended:
  accept.
  **Answered (2026-11-16, W4_W5 §E):** accepted after the explanation,
  as narrowed here (§9). By the author's O5 rule the narrowing names the
  data-driven arguments: the sound preset (Klungo's doors, from their
  table: 5b-5 names the range) and the door's flag (the dino switches,
  from their table: 5a-2 converts the all-ones value).
- **Q-5a1-3 (against 4a §4.2, lifecycle bit 16).** The door library
  (`HIDDEN_WHEN_OPEN`), the lock of GI's entrance and the ice key's door
  (around the key's draw) write bit 16 of the lifecycle word as "the
  actor is drawn"; 4a's table has it as unconfirmed. Options: (a) 4a
  group 1 names the view (`visible` / `set_visible`) with its draw code
  as the reader; (b) wave 5 names it. Recommended: (a). Assumed: a view
  `visible` of `LifecycleFlags`.
- **Q-5a1-4 (name; depends on 4d's reading of `_capod_entrypoint_17`).**
  An event's last word is handed to the running node camera on the
  shot's cue message, and the door starts moving when the answer is not
  zero. 4d calls the function `set_node_camera_value` (provisional).
  Assumed name of the field: `delay` (5-0's `set_event_delay`); renamed
  with 4d's final name.
- **Q-5a1-5 (against 4a §4.2 and 5-0 §4.2: actor bits the kinds use as
  their own).** Found in this group, each in two or more kinds: lifecycle
  bit 20 (a kind's own flag: "the creak started", "the washing-machine switch was
  touched"; the switch library's "pressed"); behaviour bits 30 and 29
  ("this line was said": the battery door, the washer door, Weldar's door;
  4a has bit 30 as a constructor option the resource set-up reads; one
  kind clears it when its gate opens); the low nine bits of the ids word
  (the two-switch pair of the grill door and the drawbridge; 4a: "not
  read, first toucher"); presentation bits 23..20 (the opening
  sequence's world; the battery's spark colour). Options: (a) 5-0 names
  each once by its storage, as it did for the timer (`kind_flag`,
  `kind_flag_b`, `kind_flag_c`, `ActorIds::kind_value`,
  `PresentationFlags::kind_index`), and each kind wraps it in a view
  named by meaning; (b) each first toucher names it by its own meaning.
  Recommended: (a). Assumed: (a), with the views each unit plan names.
- **Q-5a1-6 (the switch library's names; 5a-2 plans at the same time).**
  Thirteen TUs of this group are switches. They are planned against
  5-0's F2 rows; for the "owner" rows they use working names
  (`bind_timed`, `update_timed`, `bind_pounded`, `update_pounded`,
  `on_message_pounded`, `update_released_by_flag`, the three handler
  tables), listed in `src/switch.rs`. Two things to reconcile when
  5a-2's plan is there: those names; and 5-0's N-3 (the linked switches
  as parameters of one function in `interactables::switch`): this group
  plans each switch's two hooks as thin functions of its own module, and
  the ones N-3 covers become one-line calls if 5a-2 provides the shared
  function. Assumed: as planned here.
- **Q-5a1-7 (R-embed and the trial's `SlabSwitch`).** 5-0's rule says a
  host without state of its own uses the part itself; its trial declares
  a wrapper. None of this group's thirteen switches has words of its
  own. Recommended and assumed: `switch::update::<W, Switch>` (the part
  itself) everywhere; the trial's wrapper goes when unit K0 is ported.
- **Q-5a1-8 (a mapping correction, `ch/factory/battery.c`).** The
  mapping gives `chfactorybattery_entrypoint_1` to `battery_door`; it
  hands out the battery's descriptor (entry point 2 is the door's).
  Recommended: move it to `interactables::battery` (5a-4, with entry
  point 0, which hands out the battery's two taxi callbacks). Assumed:
  moved; `lobby_door.md` plans four functions of the TU.
- **Q-5a1-9 (R-hook for timed calls of the content).** Two kinds give a
  function of their overlay to a core module: the waterfall grill to
  `subsystems::timers` (the expiry of timer 0, and it compares the
  stored hook with its own), the drawbridge to `bt_core::time`'s
  scheduler with an argument. 5-0 §3.7 knows no such module. Options:
  (a) the core's state holds `fn(&mut W)` (R-generic, a state trait with
  `Self`); (b) the core keeps a small id (`TimerExpiry(u16)`,
  `DelayedCall`) and `bt_game` maps it to the content's function, as the
  kinds' registry does. Recommended: (b). Assumed: (b) for the
  scheduler (an enum of the calls the content schedules), (a)'s
  signature as a stand-in for the timers until 4b's owner decides.
  **Answered (2026-11-18, P3-21, APPLY_DECISIONS #15):** (b) for both
  (§E): the timers keep 4b-2's `TimerExpiry` id with its argument; the
  grill's id is `WATERFALL_GRILL` = `TimerExpiry(9)` (P) of 4b-2's table
  (`timers.md` §3), `bt_game` maps it to `waterfall_timer_expired`
  (`arch_grill.md` C14, C15; the stand-in `TimerWorld` in
  `workers/p5/g5a1/src/services.rs`).
- **Q-5a1-10 (messages as constants).** The group uses 24 message
  numbers; `messages.rs` has two of them. Each plan lists the constants
  it adds to `impl Message` (4a's N33). Names without a source in the
  headers are this group's reading. Recommended: accept the list;
  the coordinator checks it against 5a-2's and 5a-3's.
- **Q-5a1-11 (names the code does not give).** `weldar_door`'s second
  kind (`lobby_door.md`), the two leaves of `jade_snake_grove_gate` and the three
  portcullis switches (their plans): working names by role; the author
  may know the objects.
  **Answered (2026-11-16, W4_W5 §E2):** named by the author and applied:
  Weldar's door and the `washing_machine_switch` (`lobby_door.md`), the
  Jade Snake Grove gate's left and right leaf (`targitzan_temple.md`),
  the Colosseum portcullis with `portcullis_switch_far`, `_top`,
  `_middle` (`arch_grill.md`); the decompilation's identifiers stay as
  evidence.

## 12. Checks

- [x] The C of every function was read in full; the 30 functions of the
      mapping appear exactly once in §5.
- [x] The contract table is complete; stop points and wraps are filled.
- [x] Threshold comparisons have their bands (§9).
- [x] Pointers into tables: the presets are copied (no reference kept);
      `sound_script` cites O14.
- [x] Closed sets, flags, sentinels cite O1, O2, O4, O5 (T1 to T7).
- [x] No `&mut` output; the stop-point exceptions have stopping inputs.
- [x] No duplicate type: grepped the snapshot's crates and the planners'
      scratch crates for `Door`, `DoorOptions`, `DoorMotion`; 5-0's
      `door.rs` is the trial of these types and is replaced by them.
      `mapping/types.toml` not grepped.
- [x] One representation per concept (times in 1/256 s as `i16`
      everywhere; seconds as `f32` only in parameters).
- [x] Functions over 80 lines have their cut; no signature has more than
      seven parameters (`make_sliding`: seven, 5-0's).
- [x] Repeated blocks have a helper, O7 checked (F6a, F18a, F22a).
- [x] No positional name; the glossary covers the symbols.
- [x] Initialised data is named as ROM content; no values in the plan.
      (The option bits, the state numbers and the message numbers are
      literals of the code.)
- [x] No function body, no formula, no quoted C or assembly.
- [x] Decisions have ids; everything is fixed unless marked preferred.
- [x] Open questions have options and a recommendation.
- [x] The declarations compile (`workers/p5/g5a1/src/door.rs`, `cargo
      check` clean). Stand-ins, not compiled against their real types:
      everything in `src/services.rs`, `src/switch.rs`, `src/kind.rs`,
      `src/local.rs`.
- [ ] Not checked: the assembly of `chdoormake_entrypoint_1` (the C is
      the twin of entry point 0, whose assembly was read); the callers'
      argument domains in the 24 TUs of other groups beyond the literal
      call sites; which of `func_8010A570` / `func_8010A590` and of
      `func_8010A624` / `func_8010A63C` switches on (4a group 3's names
      are used as they stand); the meaning of option 0x8000.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0b, PS-2.
- **Q-PC-1 (D-W5-14).** The drawbridge's delayed call goes through `EngineWorld::timed_calls_mut().schedule(delay, TimedCall::OneArg(callee::<W>, word))` with a monomorphised `fn` item, as `subsystems::cutscene` does; no `DelayedCall` enum. Q-5a1-9's answer stands for the timers (`TimerExpiry` ids); the expiry calls are the free functions over `TimerState`.
- **Q-5a1-1 (D-W5-15).** `shot_options: u16` in `set_event` and in `DoorEvent`; the call converts with `PodFlags(u32::from(options))`. 5-0's F1 row changes.
- **Q-5a1-4 (D-W5-16).** The event's last word is `mark`, the setter `set_event_mark` (5-0's `set_event_delay`); it is passed to `main_node_camera_passed(mark: f32)` (the porter confirms the conversion at the call).
- **Q-5a1-10 (D-W5-10).** The list is accepted with the catalogue's names; 0x0B is `Message::SHOT_END` (PS-1).
- **Keep-out (D-W5-18).** The free function `physics::deflect::keep_out_of_turned_box` with `DeflectWorld` in the bundle; no `PhysicsWorld` method.
- **M1 (D-W5-19).** The default sound, volume and pitch are PS-2's `SoundWorld::set_default_sound`, `set_default_volume`, `set_default_pitch` (not K0b's).
- **K0's share (D-W5-4, D-W5-32).** K0b ports the 21 door-library functions of K0_SCOPE §2.2 (with the slab door); this unit keeps the other 9 (the yaw, pitch, rolling and fading builders, `set_close_delay`, the four event setters). §2 and the count are cut after K0b's commit.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
