# Plan: `interactables::station_doors` (from `ch/dino/traindoor.c`, `ch/dino/traindoorswitch.c`, `ch/lava/traindoor.c`, `ch/lava/traindoorswitch.c`, `ch/hagstraindoor.c`, `ch/hagstraindoorswit.c`, `ch/ghostdoor.c`, `ch/factory/stationdoors.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note, the shared types and the group-wide questions
(Q-5a1-1 to Q-5a1-11) are in `door.md`.

## 1. Summary

The doors of five train stations and the switches that unlock them: nine
kinds. Four doors (Terrydactyland, Hailfire Peaks' lava side, Isle o'
Hags, Witchyworld) are members of the door library: a first update that
calls a builder and setters, and for three of them a message hook that
changes the leaf's model and forwards to the library. Four switches are
members of the switch library with a message hook that reacts to the
press. The fifth door (Grunty Industries) has a small state machine of
its own: it rises over a fixed time when its cutscene sends its message.

Shape: one module, items prefixed by the station (`tdl_`, `hfp_`, `ioh_`,
`ww_`, `gi_`). The library doors keep no state of their own (the door's
state is the library's); the GI door has one float in its local block.
Three small helpers serve the two-leaf doors and the switches.

## 2. Contract (ids C…)

"L:" marks a library call (`door::…`, `switch::…`), run for real. The
variant is the actor's placement value (5-0 N22).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chdinotraindoor` (first update) | r yaw, scale, variant; w position (the origin) | `clear` position, `sync_marker_rotation`; L: `make_sliding(yaw [+ half turn for the mirrored leaf], 0, scale × literal, KEEPS_FLAG, TDL's flag)`; if it exists: L: `set_move_time`, `set_open_delay`, `set_event_cutscene(0, …)`; mirrored: L: `use_sound_preset`, `set_event(0, …)`; then `progress_flag(flag)` and `!cutscene_runs(cutscene)` → `mark_for_deletion` | the builder's (C4 of `door.md`), with a scale that makes the distance leave the `i16` range of a word conversion | – | variants: the mirrored one and any other |
| C2 | `func_80800120_chdinotraindoor` (message hook) | r variant | `ACTIVATED`: `set_model(one of two, 0)`; `DOOR_OPENED`: `mark_for_deletion`; always L: `on_message`, whose reply is the reply | none | – | all messages |
| C3 | `func_80800000_chlavatraindoor` (first update) | r scale, variant | L: `make_sliding(0, quarter turn, scale × literal, KEEPS_FLAG, HFP's flag)`; if it exists: L: `set_event_cutscene`, `use_sound_preset`, `set_open_delay(by variant)`; one variant: L: `set_event` | as C1 | – | – |
| C4 | `func_80800000_chhagstraindoor` (first update) | r variant; w position | `clear`, `sync_marker_rotation`; L: `make_sliding(0 or half turn, 0, literal, KEEPS_FLAG + DELETE_WHEN_OPEN, IoH's flag)`; if it exists: L: `set_open_delay`, `set_move_time`; mirrored: L: `use_sound_preset`, `set_event` | none (the position is the origin, the distance a literal) | – | the builder can answer `Deleted` here |
| C5 | `func_808000D4_chhagstraindoor` (message hook) | r variant | `ACTIVATED`: `set_model(one of two, 0)`; always L: `on_message` | none | – | – |
| C6 | `func_80800018_chghostdoor` (first update) | r yaw, variant; w position | as C1 without the scale, the cutscene and the event; at the end `progress_flag(WW's flag)` → `mark_for_deletion` | none | – | – |
| C7 | `func_808000F4_chghostdoor` (message hook) | r variant, `Marker::animation` (+0x16) | `ACTIVATED`: `set_model(one of two, the marker's halfword)`, then L: `on_message`; `DOOR_OPENED`: `mark_for_deletion`, reply 1 **without** the library; else L: `on_message` | none | – | A: the marker with its halfword (4a group 2 names the field) |
| C8 | `func_8080003C_chdinotraindoorswitch`, `func_8080003C_chlavatraindoorswitch`, `func_80800040_chhagstraindoorswitch`, `func_80800190_chghostdoor` (first updates) | – | L: `bind_flag(flag)`, L: `deactivate_when_pressed`; TDL only: `probe_floor` | none | – | – |
| C9 | `func_80800000_chdinotraindoorswitch`, `func_80800000_chlavatraindoorswitch` (message hooks) | – | `OPEN`: `start_cutscene(the station's map, cutscene)`, reply 1; else L: `on_message` | none | – | [D] both pass two of the three arguments on; the library's hook gets the third as it came |
| C10 | `func_80800000_chhagstraindoorswitch` | – | `OPEN`: `send_to_actor_id(IoH's door, OPEN, 0)`, reply 1; else L: `on_message` | none | – | [D] no `return` on the second path: the reply is the library's (it is the last call) |
| C11 | `func_808001BC_chghostdoor` | r marker | `OPEN`: `main_enter_pod_with_node_camera(marker, none, shot, flags)`, `send_to_actor_id(WW's door, OPEN, 0)`, reply 1; else L: `on_message` | none | – | – |
| C12 | `func_80800000_chfactorystationdoors` (first update) | – | `cutscene_runs(GI's cutscene)`: if not: `progress_flag(GI's flag)` → `mark_for_deletion`, else `start_animation(GI_CLOSED)` | none | – | [D] declared with a result, returns none |
| C13 | `func_80800054_chfactorystationdoors` (update) | r/w timer; r `closed_height`; w height | `GI_CLOSED`, `GI_OPEN`: `set_active(false)`. `GI_RISING`: `step_timer_or_expire`; ran out: `stop_loop_sound`, `play_one_shot(stop)`, `start_animation(GI_OPEN)`; else `update_loop_sound(rise loop)`; then in both cases `scaled_model_height`, `remap_clamped`, the height's store | none | – | states 0 to 63; the timer's band at 0 |
| C14 | `func_80800158_chfactorystationdoors` (draw) | – | `set_model_extra_scale(three literals)`, the standard draw | none | – | display list: the standard draw's |
| C15 | `func_8080019C_chfactorystationdoors` (message hook) | r height, yaw; w `closed_height`, timer | `MAP_LOADED` and `cutscene_runs`: store the height, `start_animation(GI_RISING)`, the timer, and for the leaf whose yaw **equals** a quarter turn `main_enter_pod_with_node_camera`; reply 1. Else 0 | none | – | yaw: the literal, its two neighbours, 0 |
| C16 | the nine getters (`chdinotraindoor_entrypoint_0`, `chdinotraindoorswitch_entrypoint_0`, `chlavatraindoor_entrypoint_0`, `chlavatraindoorswitch_entrypoint_0`, `chhagstraindoor_entrypoint_0`, `chhagstraindoorswitch_entrypoint_0`, `chghostdoor_entrypoint_0`, `chghostdoor_entrypoint_1`, `chfactorystationdoors_entrypoint_0`) | – | – | – | – | unit tests (the hooks in their slots, 5-0 §9) |

No exception to O6 or O7. The order of the library's setters is each
door's own (C3 and C4 differ from C1) and stays.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the GI door's local word 7 (actor +0x34) | game state | `GiStationDoor::closed_height` (T5) |
| the nine descriptors | initialised data | `KindData` at each kind's `KindDataRef` (5-0 K2) |
| `D_80800250`, `D_8080025C` (`ch/factory/stationdoors.c`) | initialised data | `StationDoorsData` (T7), `Content::interactables.station_doors` |
| the literals of the calls (flags, cutscenes, maps, actor ids, models, shots, distances, times) | code | named constants of the module, or of the id space's home (below) |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/station_doors.rs`.

- **T1 `StationDoorWorld`** = `DoorWorld`; **T2 `StationSwitchWorld`** =
  `SwitchWorld + CutsceneWorld + CameraWorld` + the bound of
  `probe_floor`; **T3 `GiStationDoorWorld`** (its own list: no library).
- **T4 `LeafModels { models: [u16; 2], … }`**: the two models of a
  two-leaf door, a `const` per station (TDL, IoH, WW); the first is the
  mirrored leaf's. `MIRRORED_LEAF: u16` is the variant the three doors
  test (the same literal in all).
- **T5 `GiStationDoor { closed_height: f32 }`**, `impl KindState`; local
  block +0x1C. `Default` zero (R-zero).
- **T6** `GI_CLOSED`, `GI_RISING`, `GI_OPEN: AnimationIndex`.
- **T7 `StationDoorsData { gi_rise_loop, gi_stop: SoundScriptRef }`**
  (O14).
- The switches' host state is `Switch` itself (Q-5a1-7).

Constants for the id spaces (5-0 §4.3): `GameFlag::STATION_UNLOCKED_TDL`,
`_HFPL`, `_IOH`, `_WW`, `_GI` (the names of `gameflags.h`);
`actor_ids::IOH_STATION_DOOR`, `WW_STATION_DOOR`; the two station maps
of C9 as `MapId` constants; `Message::ACTIVATED` exists; `OPEN`,
`DOOR_OPENED`, `MAP_LOADED` are `door.md`'s. Cutscene and shot
numbers, models and sound presets stay literals behind module constants
(no type in the earlier plans: demand, 5-0 §4.3's last row).

Catalogue: `GiStationDoor`, `LeafModels`, `StationDoorsData` (new, no
aliases; the C has no named struct).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Contract |
|---|---|---|---|---|
| F1–F9 | the nine getters (C16) | `tdl_door_entry` / `tdl_door_info`, and the same pair for `tdl_switch`, `hfp_door`, `hfp_switch`, `ioh_door`, `ioh_switch`, `ww_door`, `ww_switch`, `gi_door` | ported as K2's pair; the alias on `…_info` | C16 |
| F10 | `func_80800000_chdinotraindoor` | `fn tdl_door_first_update` | ported | C1 |
| F11 | `func_80800120_chdinotraindoor` | `fn tdl_door_on_message` | ported | C2 |
| F12 | `func_80800000_chlavatraindoor` | `fn hfp_door_first_update` | ported | C3 |
| F13 | `func_80800000_chhagstraindoor` | `fn ioh_door_first_update` | ported | C4 |
| F14 | `func_808000D4_chhagstraindoor` | `fn ioh_door_on_message` | ported | C5 |
| F15 | `func_80800018_chghostdoor` | `fn ww_door_first_update` | ported | C6 |
| F16 | `func_808000F4_chghostdoor` | `fn ww_door_on_message` | ported | C7 |
| F17–F20 | the four switch first updates (C8) | `fn tdl_switch_first_update`, `hfp_…`, `ioh_…`, `ww_…` | ported; the two calls they share are F-h3 | C8 |
| F21, F22 | `func_80800000_chdinotraindoorswitch`, `func_80800000_chlavatraindoorswitch` | `fn tdl_switch_on_message`, `fn hfp_switch_on_message` | ported; copies up to two literals (5-0 N-3: Q-5a1-6) | C9 |
| F23 | `func_80800000_chhagstraindoorswitch` | `fn ioh_switch_on_message` | ported | C10 |
| F24 | `func_808001BC_chghostdoor` | `fn ww_switch_on_message` | ported | C11 |
| F25–F28 | `func_80800000`, `func_80800054`, `func_80800158`, `func_8080019C` of `chfactorystationdoors` | `fn gi_door_first_update`, `gi_door_update`, `gi_door_draw`, `gi_door_on_message` | ported | C12–C15 |
| F-h1 | – | `fn place_leaf(world, actor, base_yaw: f32) -> f32` | helper: origin, sync, the mirrored leaf's half turn (three first updates; O7: the two calls come first in all three) | preferred |
| F-h2 | – | `fn set_leaf_model(world, actor, leaf: &LeafModels)` | helper (three message hooks) | preferred |
| F-h3 | – | `fn bind_station_switch(world, actor, unlocked: GameFlag)` | helper (four first updates) | preferred |

28 originals: 28 ported. Signatures of the hooks: `fn(&mut W,
ActorIndex)`, `fn(&mut W, ActorIndex, Message, i32) -> i32`, the draw
hook as 4a's `DrawHook<W>`.

The descriptors' slots, from the C that defines them: the four library
doors: update `door::update`, message hook the kind's own (HFP:
`door::on_message`); the four switches: update `switch::update::<W,
Switch>`; the GI door: its own four hooks. All nine: the standard spawn
hook, the path hook as alternative update, the standard draw except the
GI door (5-0 K2's table).

**Demand:** `CutsceneWorld::start_cutscene` (4d's F4) and `cutscene_runs`
(4b's F34) are used as named (both on main); `set_model`, `probe_floor`,
`sync_marker_rotation` as 4a group 1 names them (through
`FrameworkWorld` where 5-0 §3.5 says so); the extra scale
(`func_800DF500`, ported in `bt_render` as `ModelSettings::set_extra_scale`):
by R-lower; **missing on main** as a method of `ModelRenderWorld` (which
has the part selector, render mode and colours, not the extra scale).

## 6. The cut

One file, `interactables/station_doors.rs`, grouped by station in the
order TDL, HFP, IoH, WW, GI; the helpers and the constants first. No
function is over 40 lines.

## 7. Idioms

- C2 and C7 differ in what follows the deletion (C2 forwards the message
  to the library, C7 answers 1 itself): they are not one function.
- C10's reply on the forwarded path is the library's reply (a missing
  `return` whose register holds the callee's result): written as a
  normal return.
- C15 compares the yaw with a literal by `==` on floats: kept; no
  tolerance.
- C13's `match` has arms for the three states and a last arm that does
  nothing; the height's store belongs to the rising arm only.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `dino`, `lava`, `hags`, `ghost`, `factory` prefixes | `tdl_`, `hfp_`, `ioh_`, `ww_`, `gi_` (the level's usual short form, as the game flags' names) |
| variant 50 / 0x32 | `MIRRORED_LEAF` |
| actorData[7] of the GI door | `closed_height` |
| messages 0x95, 0x9D, 7, 0x49 | `ACTIVATED`, `DOOR_OPENED`, `OPEN`, `MAP_LOADED` |

## 9. For the specification and the adapter

- **Library doors:** inputs are the actor with its marker; the result is
  the door's block (the library's model, `door.md` §9) and the actor's
  fields. Stubs: `progress_flag`, `cutscene_runs` (`"random_bool"`),
  `set_model`; the library's own stubs as in its specification.
- **Variants:** the mirrored one, its two neighbours, 0.
- **Switches:** the `Switch` part's model is 5a-2's; `start_cutscene`,
  `main_enter_pod_with_node_camera` and the send's target (a callback stub of the
  door's kind) are compared as stub calls.
- **GI door:** `closed_height` ↔ the float at actor +0x34; the timer
  around 0 and at the literal start; the yaw specials of C15; states 0
  to 4 and 63.
- **Unit tests only:** the nine descriptors' slots; `LeafModels` picks.

## 10. Considered and rejected

- **One `StationDoorParams` row per station with one first update:** the
  five first updates differ in the order of the setters, in what they
  test afterwards and in the builder's options (5-0 §10, the options
  struct).
- **The GI door as a member of the door library:** its code calls
  neither builder nor hook; the motion (a rise by the model's height
  with an extra scale) is its own.
- **Merging C2, C5 and C7 into one message hook with flags:** three
  different tails.

## 11. Open questions

- **Q-5a1-12 (name).** The marker's halfword at +0x16 that three kinds
  of the group pass as `set_model`'s second argument (here C7; also the
  world-entry gates and the main entrance's switch). Assumed: the field
  4a group 2 names; the plans call it "the marker's halfword +0x16"
  until then.
- Q-5a1-6 (the four switches against 5a-2's plan; N-3 covers C9) and
  Q-5a1-7 apply.

## 12. Checks

- [x] All 28 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: C13's timer, C15's yaw (§9).
- [x] No pointer into a table; the scripts cite O14.
- [x] Closed sets: the state constants (K2); no flag byte, no sentinel.
- [x] No `&mut` output.
- [x] No duplicate type (grep of the snapshot and the scratch crates for
      `Station`, `Leaf`).
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: F-h1 to F-h3, O7 checked.
- [x] Names: no positional name.
- [x] Data named as ROM content; no values.
- [x] No body, no formula, no quoted C.
- [x] Ids and fixed/preferred marks (everything fixed but the helpers).
- [x] The declarations compile (`src/station_doors.rs`).
- [ ] Not checked: the placements' variants in the maps (the variant
      tests are planned as the code has them); 5a-2's signatures.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, K0c (switch update, `LinkedSwitch`), PS-2.
- **M2 (D-W5-19).** The extra scale is PS-2's `ModelRenderWorld::set_extra_scale`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
