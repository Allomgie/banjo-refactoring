# Plan: `bt_game_content::subsystems::minigame::canary_mary_race` (from `ch/handcart.c`, part 1 of 2; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** §2 names in full (tool 47 = plan
> 47; the 26 CCL twins of the merged rows are still mapped to
> `cloud_cuckooland`; this unit moves them in its commit, Q-PC8-1); §2.1 gives main's items of the calls
> (where a row's word differs, §2.1 wins); words aligned in place are in
> the record; Q-PC8-1 to -3 (§11) are answered provisionally by
> D-W5-97 (the twins' mapping rows move with U1 and U2; 0x0D is
> `RELEASE_HELD`; U1 + U2 and U4 + U5 land together), see the record `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

> **PROGRESS NOTE of group 5c-8 (keep current; a resumed run starts here)**
>
> - **State (2026-11-22): done.** U1 to U6 written, the questions
>   Q-5c8-1 to Q-5c8-12 in §11 here, the group report at the end of this
>   plan. The declarations of all six units compile in `workers/p5/g5c8`
>   (`cargo check` clean).
> - **Answers applied (2026-12-12):** Q-5c8-1 (P1-15), -2 (P1-04), -3
>   (P1-03: Canary Mary's module constant `DIALOG_CUE`), -4 (P2-06), -5
>   (P2-34), -6 (P2-31), -7 (P1-17: `set_lifecycle_bit_24`), -8 (P2-25:
>   `stick_heading_and_strength`), -9 (P1-01: 5a-4's `PAID` imported), -10
>   (P1-02: `MAP_LOADED`), -11 (P1-13), -12 (P2-09); in the bodies also
>   P1-03 (0x0E `POD_NODE_REACHED`), P1-17 (`kind_latch_2`), P1-24
>   (`is_spawned`), P4-01 (`enable_timer`). The scratch crate follows
>   (`workers/p5/g5c8`). Open: none.
> - **Cut into units** (188 functions, about 5,977 lines of C; one plan per
>   unit in this directory):
>
>   | Unit | Plan | Modules | TUs | Functions | Lines of C |
>   |---|---|---|---|---:|---:|
>   | U1 | `canary_mary_race.md` | `subsystems::minigame::canary_mary_race` (the shared race code, the hand cart) | `ch/handcart.c` (47) | 47 | 1,170 |
>   | U2 | `canary_mary.md` | `actors::npc::canary_mary` (Glitter Gulch Mine's Canary Mary, the shared Canary Mary code) | `ch/handcart.c` (17) | 17 | 770 |
>   | U3 | `cloud_cuckooland.md` | `canary_mary_race::cloud_cuckooland` (the clockwork mouse, Cloud Cuckooland's Canary Mary) | `ch/clockworkmouse.c` | 55 (19 own rows; 36 merged into U1 and U2's rows) | 1,590 |
>   | U4 | `dodgems.md` | `subsystems::minigame::dodgems` (the controller) | `ch/dodgemcontrol.c` (28) | 28 | 1,000 |
>   | U5 | `dodgem_car.md` | `dodgems::car` | `ch/dodgemcontrol.c` (28) | 28 | 1,150 |
>   | U6 | `dodgem_lights_and_doors.md` | `dodgems::{target_light, lobby_doors, dome_doors}` | `ch/dodgemcontrol.c` (6), `ch/dodgemdoors.c`, `ch/powerhutwity.c` (3) | 13 | 300 |
>
>   Porting order: U1, U2 (the shared code lives in their rows), U3; U4,
>   U6, U5 (the car calls the controller's and the light's functions).
>   **Plan check 5c-8 (D-W5-97, Q-PC8-3):** U1 and U2 land in one
>   integration, then U3; U4 and U5 in one, then U6.
> - **Read in full (C):** `ch/handcart.c` and `ch/clockworkmouse.c` (each
>   twice), `ch/dodgemcontrol.c` (twice), `ch/dodgemdoors.c`,
>   `ch/powerhutwity.c` (the shared TU, whole). The group's five entries
>   in `mapping/overlays.toml`. **Callees' C read where a plan was thin:**
>   `su/baddie/joy.c` (entry points 0 to 2), `core1`'s `func_80016A74`,
>   `su/multiscore.c`'s rank (its return), `ch/fair/coinbox.c` (the sender
>   of 0x0A).
> - **Read in full (documents):** the three briefs, 5-0's §6 (merge rules)
>   and N-13, PORTING_GUIDE §6.1 to §6.8, REVIEW_CRITERIA §4 and §5,
>   5c-6's `minigame.md` (the format), 5c-5's group report and its
>   `dialog_shot` helper, 5c-1's `jamjars.md` and scratch stand-ins, 5a-1's
>   `door.md` declarations. For the dodgems by section: 5c-6's
>   `minigame.rs` and `scoreboard.md` (records, rank), 5c-5's message
>   table (§0.4), 4b-2 `timers.md` (F18 to F25, §9), 4a's actor flag
>   table, 4a g3 `damage_targets.md` (the lifecycle views) and
>   `talk_control.md` (F29), 4a g1 `kit::fade`, bt_render's light list
>   and animation controller, 5a-1 `station_doors.md`, 5a-4
>   `beanstalk_patch.md` (the coin box). **By grep only:** the rows of 4a to 4d that
>   name each callee (`tools/callees.py`, output `tools/callees.txt`), 4d
>   L8 `loader.md` C5, 4d S2 `scenes.md` C8, 4d L2 C22. **Not read:**
>   VERIFICATION §3 and §4 beyond the planner brief's O-rules.
> - **Scripts in `workers/p5/g5c8/tools/`:** `callees.py` (callees with the
>   plan row that names each), `t1.sh` (the runner, rewritten per use).

## 1. Summary

Canary Mary races the player twice in Glitter Gulch Mine (the player
pumps a hand cart) and twice in Cloud Cuckooland (the player winds a
clockwork mouse). Each race is a vehicle kind and a Canary Mary kind that
are each other's partner; a 3-bit progress counter (not started, racing,
finished) and a 2-bit result counter carry the race across the warp to
the race map and back; the vehicle drives a scripted pod camera (node
shots, fixed shots, a spline track that follows one racer, the dialog
camera).

The two overlays are copies: 36 of the Cloud Cuckooland functions are the
Glitter Gulch Mine ones up to literals and the race's own data. They
become **one generic function each** (R-param, 5-0 §6, PORTING_GUIDE
§6.7) over a trait `Race` that holds what the races differ in: the flags,
actor ids, pod owner, speed cap, push sphere, finish line, rubber band,
the look-point and shot-to-dialog lists, the data tables, and the copies
that stay separate (warp, set-state, pre-draw). Each generic function
carries both aliases and sits where the Glitter Gulch Mine original is
mapped (race and vehicle code here, Canary Mary's in U2). This widens
N-13's "five small functions": Q-5c8-1.

This unit also holds the hand cart's own code: rails, wobble, wheel
sparks, wheels and loop sound, its first update, update and draw, and
4d S2's up-call `hand_cart_pump_time` (main: `RideServices`, `actors::player::states::ride`).

## 2. Contract (ids C…)

Common to every row: "vehicle" is the actor of the vehicle kind; its
partner is Canary Mary (`partner` +0x3C); `of_marker(partner)` without a
partner reads a null actor in the C: the port panics (G11). The frame
time is bt_core's (`func_800D8FF8`). CCL aliases are named in §5.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (C40, U2, U3) | – | `func_800DA564(R::PROGRESS_FLAG, 3)` | none | a save can hold 3 to 7 | none | – | – | – |
| C2 | `func_80800024` (C7, U2, U3) | – | `func_800DA7A8(R::RESULT_FLAG, result, 2)`, `func_800FDC28(0)`, then lost: `func_800FC660(0x17)`, won: `func_800FC660(0x16)` | none | other results: no track | none | 0, 1, 2 | – | – |
| C3 | `func_80800090` (C4, C39, U2) | – | `func_800DA564(R::RESULT_FLAG, 2)` | none | 3 from a save | none | – | – | – |
| C4 | `func_808000B4` (C7, U2's message) [GGM only: `Race::warp`] | r Mary's progress, Mary's lifecycle bit 19 | progress 1: `gcgoto_1(rematch ? 0x170 : 0x16F, 1)`; 0 or 2: C3, then `gcgoto_1(0xC7, exit)`, exit 0x15/0x16 by result won and rematch (swapped when not won) | none | progress 3 to 7: nothing | none | – | – | – |
| C5 | `func_80800194` (U2) | w Mary's progress (u8) | C1 | none | the counter's value as stored | the store keeps the low byte | – | – | – |
| C6 | `func_808001D0` (C7, U2) | w Mary's progress | `func_800DA7A8(R::PROGRESS_FLAG, p, 3)` | none | – | the counter keeps 3 bits, the block 8 | 0 to 2 | – | – |
| C7 | `func_80800214` (C36, U2) | r Mary's progress | 0: C6(1), `R::warp`; 1: C6(2), `gcintrotext_0`, `R::warp`; 2: C6(0), C2(0) | none | 3 to 7: nothing | none | – | – | – |
| C8 | `func_808002B8` (C16) | w block 1 (a new `TimedSpline`), track, settled := false | `func_80100074` with `susplinet_18`'s size, `susplinet_19(count, 1, 1)`, `_14`, `_15`, `_12`, `_13`, per knot: `func_800EE7F8`, `susplinet_0` twice (flags 2 then 4); `_14`, `_15`, `func_800F0EF0(count, rotations)` | none | a knot's flag bit 0 is CUT, bit 1 HOLD; the speed key is -1 | none | tracks 1 to 4 (index without a test) | – | the pointer re-reads of `_14`/`_15` |
| C9 | `func_80800528` (C36, U2) | r block 1, track, settled, pitch, yaw; w settled, pitch, yaw | only in phase Track: (track 2/4: `func_80106790`), `susplinet_9`, `_11`, `func_80105AE8(followed)`, `_10`, `_17`, `_7`, `_8`, `func_800EF5A0`, `func_800EFA4C`, `_6`; settled: `func_800F1DCC` twice; `func_800EF4E4` twice, `func_800EF04C` twice, `func_800A516C`, `capod_1` | none | follower parameter × 1000 as the time | none | tracks 1 to 4; another track in phase Track reads a null actor: panic | `R::camera_distance(track)`: the only literal that differs | – |
| C10 | `func_808007BC` (C13 to C16) | – | `capod_2(marker, R::POD_OWNER, flags \| 0x800)` | none | – | none | – | – | the result |
| C11 | `func_808007F0` (C13 to C17) | r phase; w block 1 := none in phase Track | `func_80100074(actor, 1, 0)` | none | – | none | – | – | – |
| C12 | `func_80800830` (C36) | – | `func_8008FB58(position, R::PUSH_SPHERE)` | none | – | none | – | – | – |
| C13 | `func_80800858` (C21, U2) | r/w phase | C11; by phase with fall-through: idle: C10(0); idle, node, track, fixed: `capod_8(1)`, phase := Dialog, `gcdialogcamera_6(speaker)`, `_8`; all: `capod_7(shot, variant)` | none | – | none | speaker none → the vehicle | – | – |
| C14 | `func_8080090C` (C18, U2) | r/w phase | C11; idle: C10(flags); idle, dialog, track, fixed: phase := NodeShot; all: `capod_6(track, node, flags)` | none | – | none | – | – | the camera's result |
| C15 | `func_80800998` (C18, U2) | r/w phase | C11; idle: C10(flags); idle, node, dialog, track: phase := FixedShot; all: `capod_20(track, node, flags)` | none | – | none | – | – | as C14 |
| C16 | `func_80800A24` (C18, U2) | r/w phase | C11; idle: C10(flags); not track: phase := Track; all: `capod_8(0)`, C8 | none | – | none | – | – | – |
| C17 | `func_80800AB0` (U2) | r/w phase | C11; not idle: `capod_3(0)`, phase := Idle | none | – | none | – | – | the result |
| C18 | `func_80800B00` (C36, U2) | r track, armed; w last event, event values | none without the track's events or without a path follower; per event in order: `func_80105998(at)`; passed and armed: kind 1 C16(track, 4), kind 2 C15(node, 5, own marker), kind 3 values := row, C14(node, 4, own marker); passed: last event := kind | none | kind as stored (u8 of an i16) | none | tracks 1 to 4 | – | – |
| C19 | `func_80800CD0` (C29, C33) | r speed; r/w wheel angle, loop source | `func_8010262C(marker, 2)`, `func_800136E4`; overrides: `func_800E0AFC` bones 0x2B, 0x2C; speed > 10: `func_800F10B4`, `func_80101CDC`, no source: `func_800C4350(data)` and stop; else `func_800F10B4`, `func_800C31DC`, `func_800C4350(none)`; else `func_80101CDC(1e7)` | none | – | none | – | – | – |
| C20 | `func_80800E58` (C22) | r throw point | `func_800904C8(0x28)`; throw: `func_800903D0(throw point)` | none | – | none | – | – | – |
| C21 | `func_80800EA0` (C36, U2) | – | `subaddieaudioquick_2` twice (the two finish rows) | none | – | none | – | – | – |
| C22 | `func_80800EE4` (C24, U2) | r/w aboard; w speed | `func_8009EA64`; the cart's id and aboard: C20, C19 | none | – | none | – | – | – |
| C23 | `func_80800F4C` (C24, U2, U3) | r state | `subaddieDll_4(actor, state > 2)` | none | – | none | – | – | – |
| C24 | `func_80800FA0` (C25, U2) [GGM: `Race::set_vehicle_state`] | r/w state; w aboard | leaving 4: `func_800F4CC0(func_800F54E4())`; leaving 23: `func_80103140(0x67C, …)`; `func_80102424`; entering 3: `func_800903D0(position)`; 4: aboard, `func_800904F4(0x27, marker)`, `func_800F4CEC(…, 0x3B)`; 5: aboard, `func_800904F4`; 7: C22(throw); then C23 | none | – | none | the shared states | – | – |
| C25 | `func_808010D8` (C36) | – | `func_80106790(partner)`, `R::set_vehicle_state`, `R::set_mary_state` | none | – | none | – | – | – |
| C26 | `func_8080111C` (C36) | – | `func_8009EA64`; equal to `R::VEHICLE`: `func_800907C0(position)`, `func_800906DC(rotation)` | none | – | none | – | – | – |
| C27 | `func_8080115C` (C36) | – | `func_800D8FF8`, `func_80016B30(0, 0)`; on a change of the button: `func_800F10B4` | none | – | none | timer any, speed any | the C's pointer: timer in, `PumpStep` out | – |
| C28 | `func_80801290` (C33, C36) | r/w sparks | `func_800D8FF8`, `func_800EF5A0` ×4, `func_800EF04C` ×4; per live spark: `func_800EE7B4`; above ground: `func_800DC128(8, 15)`, `func_800EE7F8`, `func_800EF4E4`, `func_800EF04C` | none | alpha keeps its value when the draw is not below it | alpha subtracts only below (no wrap) | – | – | – |
| C29 | `func_808014D8` (C30) | r/w sparks | per free slot (up to four): `func_800EFD24`, `func_800DC178` ×3 [D: the draws' order is the assembly's], `func_800EFA4C` | none | the corner byte as given | none | corners 0 to 3 | – | – |
| C30 | `func_80801638` (C32) | r frame flag | C29 twice | none | – | none | – | – | – |
| C31 | `func_8080169C` (C32) | – | `func_800EF4E4`, `func_800EF04C`, `func_800EE7F8`, `func_800BEF00(mask 0x20020)` | none | a miss takes the cart's height | none | – | the C's out-parameter as the result | the returned height (callers drop it) |
| C32 | `func_8080176C` (C33) | r tilt; w position y, roll | C31 left, C31 right, `func_800F1828`, `func_80013970` | none | – | none | – | – | – |
| C33 | `func_80801850` (C34) | r speed, target tilt, tilt sound; r/w tilt, previous tilt, spark timers | (tilt sound set and |tilt| > 5: `func_800C4350`); crossings: `subaddieaudioquick_2(clack)`, `func_800DC0C0`; `func_800DC0C0` (always), then per timer ≥ 0: C30; C32 | none | – | none | – | – | – |
| C34 | `func_80801BA4` (C36, C40) | r speed, target pitch/yaw; r/w previous yaw, turned in, target tilt | `func_80105A9C(speed × 10)`, `func_80105834`, `func_800F10B4`, `func_800F1DCC` ×3, C33, C19, C28 | none | – | none | – | – | – |
| C35 | `func_80801CBC` (C36) | r/w speed, pitch, tilt | `func_800F1DCC` twice | none | – | none | – | – | – |
| C36 | `func_80801D50` (kind: update and alternative update) | r state, partner | no partner: C12 only. By state: 2: C12, BK and `func_8010C9B0(100)`: flag 0x508, C7(Mary); 3: `func_8010CB0C`: flag 0x508, C25(4); 4: player to the cart, turn the player by 5·dt while outside ±35°, else C7(Mary); 5: C26; 6: C27, C34, C26, at path end: C21, C25(7); 9 to 11: C27, C34, C26; 7, 8, 12, 13: C35, C28; 14, 15: C12, C35. Then tracks 1/3: C18, C9 | none | – | none | – | – | – |
| C37 | `func_80801FF4` (kind: on remove) | – | – | none | – | – | – | – | – |
| C38 | `func_80801FFC` (C44's AFTER_LOOP) | w both partners | `gccubesearch_1(MARY_START_PROP)`, `gspropctrl_11`, `func_80108528(R::MARY, point, 0)`, `func_80100120` | none | a missing prop or spawn panics (null in the C) | none | – | the actor-pointer re-read of `func_80108528` [D, 4a F7] | – |
| C39 | `func_80802068` (C40) | w position, yaw | C3; `gccubesearch_1(0x314 or 0x313)`, `func_800EE88C` | none | a lost result flips the side | none | – | – | – |
| C40 | `func_80802120` (kind: first update) | w scale, lifecycle 19, phase, pump timer, path, throw point, reward point, model | see §5 F40 | none | a missing prop panics | none | – | – | – |
| C41 | `func_80802394` (C44) [GGM: `Race::vehicle_pre_draw`] | – | `func_801015D0` | none | – | – | – | – | – |
| C42 | `func_808023B4` (C44, U2, U3) | w behaviour bit 30 | `subaddiedialog_11(marker, dialog, options \| 4, position, MARY_VOICE)` | none | – | none | – | – | the dialog's answer |
| C43 | `func_80802400` (C44, U2, U3) | – | `func_800EE7F8`; step in `R::LOOK_POINT_STEPS`: `capod_19(point)` | none | – | none | – | – | – |
| C44 | `func_80802468` (kind: message) | – | PRE_DRAW: `R::vehicle_pre_draw` → 1; POD_NODE_REACHED (0x0E): C43(partner) → 3; SHOT_END: partner, the step's dialog: C13(2, 1), C42(0xB); → 4; AFTER_LOOP: C38 → 1; else 0 | none | – | none | – | – | – |
| C45 | `func_8080256C` (kind: draw) | r sparks, frame flag | `func_801018A4`; flag: `func_800D674C(0x9E2)`, `func_800E2588(2)`, `func_800E2594`, `func_800EFA4C`, per live spark `func_800E2720`, `func_800E2A14` | none | – | none | – | – | – |
| C46 | `chhandcart_entrypoint_0` (4a's kind table) | – | – | none | – | – | – | the descriptor (5-0 K2) | – |
| C47 | `chhandcart_entrypoint_1` (`bs/ride.c`, 4d S2 C8) [D: declared void; the float of `func_80101F24` is handed on in the register] | – | `func_80106790`, `func_80101F24` | none | – | none | a marker with an actor | the result as `f32` | – |

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach by rule 19a: **direct** for pure functions, `Actor`/`Framework`
methods and items bound by `ActorWorld`; else a method of `RaceServices`
(T24; U2 and U3 use the same trait) with the name and signature given;
where an existing trait has the callee, that trait's method. U2's and
U3's §2.1 list only the calls this table does not have.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the race counters (C1 to C3, C6) | `func_800DA564`, `func_800DA7A8` | `subsystems::progress::GameFlags::{counter, set_counter}` | services `progress_counter(&mut self, first: GameFlag, bits: i32) -> i32`, `set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32)` (the landed names) |
| flags (C36, C40) | `func_800DA298`, `func_800DA544` | `GameFlags::{get, set}` | services `progress_flag(&mut self, flag: GameFlag) -> bool`, `set_progress_flag(&mut self, flag: GameFlag)` |
| theme phase, tracks (C2) | `func_800FDC28`, `func_800FC660` | `bt_audio::music::Theme::set_theme_phase`; `Music::start_track_at` (the wrapper with the track's own volume) | services `set_theme_phase(&mut self, phase: u32)` (5a-5 Jinjo's form); `MusicWorld::start_track(track)` |
| `gcgoto_1` (C4) | `_gcgoto_entrypoint_1` | `world::transit::goto::warp_to(world, map: MapId, exit: i32)` (`GotoServices`) | services `warp_to(&mut self, map: MapId, entrance: i32)` (the landed name) |
| `gcintrotext_0` (C7) | `_gcintrotext_entrypoint_0` | `subsystems::ui::intro_text::disable_intro_texts(world)` (`IntroTextBounds`) | services `disable_intro_texts(&mut self)` |
| blocks 0 and 1 (C8, C11, all) | `func_80100074`, `func_80100094` | `Actor::{resize_local_data(slot, size), local_data(slot)}` | direct |
| the camera track (C8, C9) | `_susplinet_entrypoint_0`, `_6` to `_15`, `_17` to `_19` | `subsystems::paths::timed_spline::{TimedSpline::new(count, vector_channels, scalar_channels), new_timed_spline(world, …)}`; `TimedSpline::{set_key_flags(key, KeyFlags, on), cut_crossed, vector_sample, scalar, time, set_time, set_previous_time, key_times_mut, key_speeds_mut, vector_channel, scalar_channel, sample}` | the methods direct; `new_timed_spline` services (bound `ProgressWorld`) |
| vector and angle arithmetic (C8, C9, C19, C28 to C35) | `func_800EE7F8`, `func_800EF5A0`, `func_800EFA4C`, `func_800EF4E4`, `func_800EF04C`, `func_800EE7B4`, `func_800EFD24`, `func_800A516C`, `func_800F0EF0`, `func_800F1DCC`, `func_800F10B4`, `func_800136E4`, `func_800F1828`, `func_80013970` | `bt_core::math::vec3::{copy, rotate_xyz, set, rotate_x_then_y, add_assign, add_scaled, clear}`, `spatial::look_rotation`, `scalar::{unwrap_keyframe_angles, remap_clamped}`, `angle::{signed_angle_difference, pitch_between_points}`, `trig::{normalize_degrees, sin_degrees}` | direct |
| frame time (C9, C27, C28, C33) | `func_800D8FF8` | `bt_core::time::FrameTime::delta` | services `frame_delta(&mut self) -> f32` (5a's form) |
| random draws (C28, C29, C33) | `func_800DC0C0`, `func_800DC128`, `func_800DC178` | `bt_core::math::rng::Rng::{next_unit, next_int_in, next_float_in}` | services `next_unit(&mut self) -> f32`, `next_int_in(&mut self, low: i32, high: i32) -> i32`, `next_float_in(&mut self, low: f32, high: f32) -> f32` (5a's form; order and count as §7) |
| `of_marker` (C9, C25, C47, …) | `func_80106790` | `Actors::of_marker(markers, marker) -> ActorIndex` | direct |
| path following (C9, C18, C34, C40) | `func_80105AE8`, `func_80105998`, `func_80105A9C`, `func_80105834`, `func_801058C4` | `subsystems::paths::follower::{follower_parameter, parameter_passed(actor, t), set_path_speed, follow_path (bound `PathsEnv`), start_path(actor, path, speed, to_start)}` | services of those names and signatures |
| the pod (C9, C10, C13 to C17, C43) | `_capod_entrypoint_1`, `_2`, `_3`, `_6`, `_7`, `_8`, `_19`, `_20` | `subsystems::camera::pod::{main_set_pod_pose(&Vec3, &Vec3), main_enter_pod(target: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool, main_leave_pod(keep_view: bool) -> i32, main_start_node_camera(track: Option<MarkerId>, node, flags) -> i32, main_set_dialog_shot(shot, variant), main_set_pod_camera_kind(PodCameraKind), main_set_node_camera_look_point(&Vec3), main_start_fixed_camera(track, node, flags) -> i32}` (`PodWorld`) | services of those names and signatures |
| the dialog camera (C13) | `_gcdialogcamera_entrypoint_6`, `_8` | `subsystems::dialog::camera::{aim_at(world, MarkerId), place_at_player(world)}` (`DialogCameraBounds`) | services `aim_at(&mut self, actor: MarkerId)`, `place_at_player(&mut self)` |
| push sphere (C12) | `func_8008FB58` | `actors::player::api::main_player::push_main_player_out_of_sphere(world, centre, height, radius) -> bool` | services (that signature) |
| wheels (C19) | `func_8010262C`, `func_800E0AFC` | `animation::posing::bone_overrides_of(world, marker, capacity) -> Option<BoneOverridesRef>`; `bt_render::model::bone_overrides::BoneOverrides::add(kind, bone, weight, value)` | services `bone_overrides_of` (the landed form), the overrides through it |
| animation (C19, C24, C47) | `func_80101CDC`, `func_80102424`, `func_80101F24` | `animation::playback::{set_duration, play_animation, timer}` (`AnimationWorld`) | services of those names |
| loop sound, pitch (C19, C33) | `func_800C4350`, `func_800C31DC` | `bt_audio::sfx` script, pitch | `SoundWorld::{run_sound_script, set_source_pitch}` |
| quick sounds (C21, C33) | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot(world, actor, position: Option<&Vec3>, sound: SoundDesc)` | services `play_one_shot` |
| interrupts, throw (C20, C24) | `func_800904C8`, `func_800904F4`, `func_800903D0` | `main_player::{main_player_send_interrupt(InterruptId) -> InterruptReply, main_player_send_interrupt_from(InterruptId, Option<MarkerId>) -> InterruptReply, main_player_throw_default(&Vec3) -> bool}` | services of those names; 0x27 is main's `InterruptId::MOUNT`; 0x28 has no public constant (ride.rs keeps it private): a module constant |
| the ridden actor (C22, C26) | `func_8009EA64` | `actors::player::lifecycle::handover::PlayerHandover::ride_actor() -> i32` | services `ride_actor(&mut self) -> i32` |
| `subaddieDll_4` (C23) | `_subaddieDll_entrypoint_4` | `kit::util::reset_activity_radius(world, actor, everywhere: bool)` | direct (D-W5-52) |
| control mask, main player (C24) | `func_800F4CC0`, `func_800F4CEC`, `func_800F54E4` | `ControlMaskStack::{pop, push(ControlMask)}`, `Players::main()` | services `pop_control_mask(&mut self, player: PlayerSlot)`, `push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask)`, `main_player(&mut self) -> PlayerSlot` (the landed names) |
| models (C24, C40) | `func_80103140` | `actors::framework::model::set_model(world, actor, model, animation) -> u16` (`ResourceWorld`) | services `set_model` |
| hold the player (C26, C36) | `func_800907C0`, `func_800906DC`, `func_80090010`, `func_80090178` | `main_player::{main_player_move_to(&Vec3), main_player_set_rotation(&Vec3), main_player_yaw() -> f32, main_player_has_transformation_in(TransformationMask) -> bool}` | services of those names |
| the pump button (C27) | `func_80016B30` | `bt_input::controller` `hold_frames(pad, Button)` | services `hold_frames(&mut self, pad: usize, button: Button) -> i32` (the landed name) |
| wheel contact (C31) | `func_800BEF00` | `world::spatial::map_query::map_segment_hit(world, from, to, normal, skip: SurfaceFlags) -> Option<TriangleHit>` (`MapQueryWorld`) | services (that signature) |
| the player near (C36) | `func_8010C9B0`, `func_8010CB0C` | `PlayerSense::{noticeable_player_within(centre, radius), player_within_cylinder(centre, radius, top, bottom)}` | services `noticeable_player_within`, `player_within_cylinder` (the landed names) |
| Mary's spawn (C38, C39) | `_gccubesearch_entrypoint_1`, `_gspropctrl_entrypoint_11`, `func_800EE88C`, `func_80108528`, `func_80100120` | `world::spatial::prop_search::first_prop_with_id_near(world, id, &Vec3) -> Option<NodePropRef>`; `vec3::short_to_float`; `actors::framework::spawn::spawn_at_point(world, actor_id, …) -> Option<ActorIndex>`; `manager::run_first_update` (`ResourceWorld`) | `first_prop_with_id_near`, `run_first_update` services; `short_to_float`, `spawn_at_point` direct |
| first update (C40) | `func_800D0A9C`, `_glcutDll_entrypoint_20`, `func_800EA05C`, `func_80108B04`, `_glsplinefind_entrypoint_0`, `_gccubesearch_entrypoint_0` | `collectibles::registry::is_spawned(world, CollectibleRef)`; `cutscene::director::ending_cutscene_runs`; `WorldManager::current_map`; `spawn::defer_message(world, actor, argument: u32)` (`DeferredWorld`); `paths::find::find_path_at_node_prop(world, id) -> (PathId, Option<Vec3>)`; `prop_search::first_prop_with_id_near_actor(world, id, Option<ActorIndex>)` | services `is_spawned`, `ending_cutscene_runs`, `current_map(&mut self) -> MapId`, `defer_message(&mut self, actor: ActorIndex, argument: u32)`, `find_path_at_node_prop`, `first_prop_with_id_near_actor` |
| pre-draw, draw (C41, C45) | `func_801015D0`, `func_801018A4` | `model_draw::{standard_pre_draw (bound DrawWorld), draw_with_message_setup (DrawWorld + ManagerWorld)}` | services of those names |
| the sparks' sprites (C45) | `func_800D674C`, `func_800E2588`, `func_800E2594`, `func_800E2720`, `func_800E2A14` | `bt_render::sprite::renderer` batch | services `sprite_asset(&mut self, sprite: i32) -> Option<AssetRef>`, `set_sprite_combine_mode`, `begin_sprite_batch`, `draw_sprite_billboard`, `end_sprite_batch` (the names of `mumbo_magic::effect`'s services; the porter checks the billboard's frame and flip against C45) |
| says (C42) | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog(world, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` (`DialogWorld`) | services `start_dialog` (that signature); dialog numbers are `DialogId` (D-W5-84), passed as `.0` |
| C47 | `chhandcart_entrypoint_1` | the up-call `RideServices::hand_cart_pump_time(&mut self, vehicle: MarkerId) -> f32` (`bt_game_core::actors::player::states::ride`; bt_game forwards it as a stand-in today) | this unit's function is what bt_game's forward calls |
| messages (C44) | – | `Message::{SHOT_END, POD_NODE_REACHED, PRE_DRAW, AFTER_LOOP}` (main's catalogue) | direct |
| flag views (§3) | – | `LifecycleFlags::kind_latch_2` (rematch), `BehaviourFlags::talk_latched` (bit 30), `ActivityFlags::drawn_this_frame` (bit 12) | direct |

## 3. State (ids T…)

- **The vehicle's block 0** (`HandcartMemory`, T15): path +0, pump timer
  +4, previous yaw +8, sparks (offsets, positions, velocities: three
  `Vec3[60]` from +0xC; alpha and corner `u8[60]` from +0x87C), the race
  part `RaceVehicleState` +0x8F4 (T7), reward point +0x90C, wheel angle
  +0x918, previous tilt +0x91C, target tilt +0x920, tilt sound +0x924,
  throw point +0x928, spark timers +0x934 and tilt +0x93C.
- **Block 1:** the camera track's `TimedSpline` (4d L8), only in phase
  Track (C8 creates, C11 frees).
- **The local block** `RaceLocal`: the speed is word 3 (+0xC), for both
  vehicles and both Canary Marys.
- **Actor fields:** partner +0x3C, target pitch +0x50 and yaw +0x54, the
  loop sound's source +0x5F, scale; lifecycle bit 19 = rematch (4a's
  neutral `kind_latch_2`, P1-17, W-3; a private view `rematch`); behaviour bit 30 = talking
  (`BehaviourFlags::talk_latched`, main's name); activity bit 12
  (`ActivityFlags::drawn_this_frame`, main's name) gates the sparks; the path follower (+0x7C bits 11..0).
- **Progress:** the counters of T1 and T2 (Glitter Gulch Mine: 0xA4C,
  three bits; 0x9DC, two bits); flags 0x066, 0x507, 0x508.
- **Content:** `Content::minigames.canary_mary_race` (`RaceContent`, T19; a field this unit adds to main's empty `Minigames`) with each race's
  `RaceData` (T14: the knot and event rows per track, the vehicle's loop
  sound, Canary Mary's sound rows and marks, the dialog framings) and the
  hand cart's `HandcartData` (T20). All ROM rows (R-rows).

## 4. Types (ids T…)

| Id | Type | Notes |
|---|---|---|
| T1 | `RaceProgress(u8)`: `NOT_STARTED`, `RACING`, `FINISHED` | newtype: a save can hold 3 to 7 (REVIEW §5) |
| T2 | `RaceResult(i32)`: `NONE`, `LOST`, `WON` | newtype for the same reason |
| T3 | `enum CameraPhase { Idle, NodeShot, Dialog, Track, FixedShot }` | the phase is only ever written by C13 to C17 |
| T4 | `CameraTrack(u8)`: `NONE`, `VEHICLE`, `MARY`, `VEHICLE_REMATCH`, `MARY_REMATCH`; `follows_mary()`, `of(follow_mary, rematch)` | the event rows index by it |
| T5 | `TrackKnot { rotation: Vec3, distance, time: i16, cut, hold }` | ROM row 0x14 bytes; the vector channel holds the eye's direction |
| T6 | `TrackEvent { at, values: [f32; 2], kind: i16, node: i16 }`, `action() -> Option<TrackEventKind>`; `enum TrackEventKind { Track, FixedShot, NodeShot }` | ROM row 0x10 bytes; the raw kind is stored as `last_event` |
| T7 | `RaceVehicleState { camera_phase, camera_track, camera_settled, turned_in, events_armed, last_event: u8, player_aboard, event_values: [f32; 2], camera_pitch, camera_yaw }` | the same order in both vehicles; the hand cart and the mouse `impl Embeds<RaceVehicleState>` |
| T8 | `CanaryMaryState { sound_cooldown, previous_yaw, roll, path: PathId, turned_in, progress: RaceProgress }` | Canary Mary's block 0 in both races (U2) |
| T9 | `RubberBand { give_up_lead, slow_lead, slow_slack, catch_up_gap, catch_up_headroom, cruise_speed, acceleration }` | `Race::RUBBER_BAND[rematch]` (U2) |
| T10 | `PushSphere { height, radius }` | – |
| T11 | `FinishShot { at, node }` | U2's finish shots |
| T12 | `PumpStep { speed, timer }` | C27's result (no out-parameter) |
| T13 | `MarySounds` | U2 |
| T14 | `RaceData` | per race |
| T15 | `HandcartState` with `[Spark; 60]` | the four arrays as one array of `Spark` (T16) |
| T16 | `Spark { offset, position, velocity, alpha: u8, corner: Corner }`, `Corner(u8)` | – |
| T18 | `enum Side { Right, Left }` | the spark timers' index; right is +x in the cart's frame |
| T19 | `RaceContent` | `Content::minigames.canary_mary_race` |
| T20 | `HandcartData` | the clack and the two finish sound rows |
| T21 | `mod state` (shared numbers, §8 N2) | the pair setters give both kinds the same number |
| T22 | `RaceLocal { words: [f32; 3], speed }` | – |
| T23 | `trait Race` with `type Vehicle: Embeds<RaceVehicleState>`, consts and the separate copies; `GlitterGulchRace`, `CloudCuckoolandRace` (U3) | R-param |
| T24 | `trait RaceServices: ActorWorld + ContentWorld` (narrow, erratum 2026-12-20; was the bundle `RaceWorld`) | its methods are §2.1's; U2 and U3 use it |

## 5. Functions (ids F…)

Every row's function is generic over `W: RaceServices`; `R` is `R: Race`.
A row with two originals is a merged function; its CCL original is listed
here and not in U3.

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chhandcart`, `func_80800000_chclockworkmouse` | `race_progress::<R>(world) -> RaceProgress` | fn | C1 | fixed |
| F2 | `func_80800024_chhandcart`, `func_80800024_chclockworkmouse` | `store_race_result::<R>(world, RaceResult)` | fn | C2 | fixed |
| F3 | `func_80800090_chhandcart`, `func_80800090_chclockworkmouse` | `race_result::<R>(world) -> RaceResult` | fn | C3 | fixed |
| F4 | `func_808000B4_chhandcart` | `<GlitterGulchRace as Race>::warp(world, mary)` | trait fn | C4 | fixed |
| F5 | `func_80800194_chhandcart`, `func_8080011C_chclockworkmouse` | `load_race_progress::<R>(world, mary) -> RaceProgress` | fn | C5 | fixed |
| F6 | `func_808001D0_chhandcart`, `func_80800158_chclockworkmouse` | `set_race_progress::<R>(world, mary, RaceProgress)` | fn | C6 | fixed |
| F7 | `func_80800214_chhandcart`, `func_8080019C_chclockworkmouse` | `advance_race::<R>(world, mary)` | fn | C7 | fixed |
| F8 | `func_808002B8_chhandcart`, `func_80800240_chclockworkmouse` | `build_camera_track::<R>(world, vehicle, CameraTrack)` | fn | C8 | fixed (merge subject to check K2) |
| F9 | `func_80800528_chhandcart`, `func_808004B0_chclockworkmouse` | `move_race_camera::<R>(world, vehicle)` | fn | C9 | fixed |
| F10 | `func_808007BC_chhandcart`, `func_80800700_chclockworkmouse` | `enter_race_pod::<R>(world, vehicle, PodFlags)` | fn | C10 | fixed |
| F11 | `func_808007F0_chhandcart`, `func_80800734_chclockworkmouse` | `drop_camera_track::<R>(world, vehicle)` | fn | C11 | fixed |
| F12 | `func_80800830_chhandcart`, `func_80800774_chclockworkmouse` | `push_player_off::<R>(world, vehicle)` | fn | C12 | fixed |
| F13 | `func_80800858_chhandcart`, `func_8080079C_chclockworkmouse` | `frame_dialog::<R>(world, vehicle, speaker: Option<ActorIndex>, shot, variant)` | fn | C13 | fixed |
| F14 | `func_8080090C_chhandcart`, `func_80800850_chclockworkmouse` | `start_node_shot::<R>(world, vehicle, node, PodFlags, track: Option<MarkerId>)` | fn | C14 | fixed |
| F15 | `func_80800998_chhandcart`, `func_808008DC_chclockworkmouse` | `start_fixed_shot::<R>(…)` (as F14) | fn | C15 | fixed |
| F16 | `func_80800A24_chhandcart`, `func_80800968_chclockworkmouse` | `start_track_camera::<R>(world, vehicle, CameraTrack, PodFlags)` | fn | C16 | fixed |
| F17 | `func_80800AB0_chhandcart`, `func_808009F4_chclockworkmouse` | `end_race_camera::<R>(world, vehicle)` | fn | C17 | fixed |
| F18 | `func_80800B00_chhandcart`, `func_80800A44_chclockworkmouse` | `run_track_events::<R>(world, vehicle)` | fn | C18 | fixed |
| F19 | `func_80800CD0_chhandcart` | `turn_wheels(world, cart)` | fn | C19 | preferred |
| F20 | `func_80800E58_chhandcart` | `release_rider(world, cart, throw: bool)` | fn | C20 | preferred |
| F21 | `func_80800EA0_chhandcart` | `play_finish_sounds(world, cart)` | fn | C21 | preferred |
| F22 | `func_80800EE4_chhandcart` | `let_rider_off(world, cart, throw: bool)` | fn | C22 | preferred |
| F23 | `func_80800F4C_chhandcart`, `func_80800CC0_chclockworkmouse` | `reset_activity_by_state(world, actor)` | fn | C23 | fixed |
| F24 | `func_80800FA0_chhandcart` | `<GlitterGulchRace as Race>::set_vehicle_state(world, cart, AnimationIndex)` | trait fn | C24 | fixed |
| F25 | `func_808010D8_chhandcart`, `func_80800E8C_chclockworkmouse` | `set_vehicle_and_mary_state::<R>(world, vehicle, AnimationIndex)` | fn | C25 | fixed |
| F26 | `func_8080111C_chhandcart`, `func_80800ED0_chclockworkmouse` | `hold_player_on_vehicle::<R>(world, vehicle)` | fn | C26 | fixed |
| F27 | `func_8080115C_chhandcart`, `func_80800F10_chclockworkmouse` | `pump::<R>(world, timer, speed) -> PumpStep` | fn | C27 | fixed |
| F28 | `func_80801290_chhandcart` | `update_sparks(world, cart)` | fn | C28 | preferred |
| F29 | `func_808014D8_chhandcart` | `emit_sparks(world, cart, Corner)` | fn | C29 | preferred |
| F30 | `func_80801638_chhandcart` | `emit_side_sparks(world, cart, Side)` | fn | C30 | preferred |
| F31 | `func_8080169C_chhandcart` | `wheel_contact(world, cart, Side) -> Vec3` | fn | C31 | preferred |
| F32 | `func_8080176C_chhandcart` | `settle_on_rails(world, cart)` | fn | C32 | preferred |
| F33 | `func_80801850_chhandcart` | `wobble(world, cart)` | fn | C33 | preferred |
| F34 | `func_80801BA4_chhandcart` | `ride_rails(world, cart)` | fn | C34 | preferred |
| F35 | `func_80801CBC_chhandcart` | `coast(world, cart)` | fn | C35 | preferred |
| F36 | `func_80801D50_chhandcart` | `handcart_update` (hook); helpers `update_by_state`, `turn_player_to_cart` | hook | C36 | fixed signature |
| F37 | `func_80801FF4_chhandcart`, `func_80801848_chclockworkmouse` | `vehicle_on_remove(world, vehicle)` | hook | C37 | fixed |
| F38 | `func_80801FFC_chhandcart`, `func_80801850_chclockworkmouse` | `spawn_mary::<R>(world, vehicle)` | fn | C38 | fixed |
| F39 | `func_80802068_chhandcart` | `place_at_start(world, cart, near_side: bool)` | fn | C39 | preferred |
| F40 | `func_80802120_chhandcart` | `handcart_first_update` (hook); helper `place_for_race(world, cart, rematch)` | hook | C40 | fixed signature |
| F41 | `func_80802394_chhandcart` | `<GlitterGulchRace as Race>::vehicle_pre_draw(world, cart)` | trait fn | C41 | fixed |
| F42 | `func_808023B4_chhandcart`, `func_80801B44_chclockworkmouse` | `mary_says::<R>(world, mary, dialog: u32, options: u32)` | fn | C42 | fixed |
| F43 | `func_80802400_chhandcart`, `func_80801B90_chclockworkmouse` | `look_at_mary_on_step::<R>(world, mary, step: i32)` | fn | C43 | fixed |
| F44 | `func_80802468_chhandcart`, `func_80801BF0_chclockworkmouse` | `vehicle_message::<R>(world, vehicle, Message, argument) -> i32` | hook | C44 | fixed |
| F45 | `func_8080256C_chhandcart` | `handcart_draw` (draw hook) | hook | C45 | fixed signature |
| F46 | `chhandcart_entrypoint_0` | `handcart_entry()`, `handcart_info()` | kind | C46 | fixed |
| F47 | `chhandcart_entrypoint_1` | `hand_cart_pump_time(world, vehicle: MarkerId) -> f32` (4d S2's up-call, R-up: main's `RideServices::hand_cart_pump_time(&mut self, vehicle: MarkerId) -> f32` in `bt_game_core::actors::player::states::ride`, not `MinigameWorld`; 4d's name kept; P2-31's doc line "the ridden vehicle's animation timer" is not on main yet: a local hunk of this unit, W-15) | fn | C47 | fixed |

**F40 in words** (the C has the order): scale 0.425; rematch := the first
reward collected; phase Idle; pump timer 0. While the ending cutscene
runs: on map 0xC7 `defer_message`, else nothing. Otherwise: without flag
0x066 or with collectible (4, 4): the hidden model (0x68B) and stop (no
deferred message). By progress: 0: without flag 0x507 the hidden model;
F39(not rematch). 1: the path at node prop 0x314 (rematch) or 0x313, the
throw point from prop 0x15 or 0x16, `start_path(speed)`, F34. 2: the
reward point from the prop 0x201 (rematch) or 0x1F6 near the actor, F39
(rematch), the hidden model when rematch and won. Then
`defer_message(0)`; the deferred `AFTER_LOOP` spawns Canary Mary (F38).

## 6. The cut

- The shared functions take `R: Race` and reach the vehicle's race part
  through `Embeds<RaceVehicleState>` (T7) of `R::Vehicle`; the literals
  are `R`'s consts; F9's only differing literal is
  `R::camera_distance(track)`.
- The mapping (Q-PC8-1, D-W5-97): this unit's commit moves the 26 CCL
  twin rows of `ch/clockworkmouse.c` to `canary_mary_race` and adds that
  TU to the heading.
- The separate copies are trait functions of `Race` (F4, F24, F41 here;
  `set_mary_state` in U2; U3's own), so that the shared functions call
  them without knowing the race.
- F36 (about 80 lines of C) splits into the hook, `update_by_state` and
  `turn_player_to_cart` (state 4). F40 (60 lines) keeps one helper.
- The spark arrays become one array of `Spark` (the oracle compares the
  four arrays: §9).

## 7. Idioms

- Callees by main's items (§2.1, plan check 5c-8; was 4a to 4d's names
  by `tools/callees.txt`); the services methods are §2.1's. The unit
  implements one up-call: F47 (`RideServices::hand_cart_pump_time`).
- `of_marker(partner)` where the C has no null test: `expect`-style panic
  (G11); where it tests, `Option`.
- A missing node prop or failed spawn panics where the C reads through
  null (C38, C40).
- `truncate_to_i32` nowhere: no float→int conversion in the unit.
- Random draws keep their order and count (§6.1): C28 one draw per live
  spark above ground; C29 three per new spark (order: check K3); C33 up
  to three `next_unit`.

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | the module | `canary_mary_race` (mapping) |
| N2 | the shared state numbers (T21) | `IDLE` 2, `APPROACH` 3, `BOARDING` 4, `COUNTDOWN` 5, `RACING` 6, `PLAYER_WON` 7, `PLAYER_WON_SETTLED` 8, `MARY_WON` 9, `MARY_WON_LANDING` 10, `MARY_WON_WAITING` 11, `MARY_ARRIVING` 12, `MARY_ARRIVED` 13, `LEAVING_RACE` 14, `REPORT` 15, `LEFT_BEHIND` 16, `CUTSCENE` 17, `DEPARTING` 18, `HIDDEN` 19, `WALK_TO_START` 20, `LANDING` 21, `LANDED` 22, `SETTLE` 23, `CAGED` 24, `FREED` 25, `FLY_OUT` 26 |
| N3 | messages (P1-03's table) | `SHOT_END` 0x0B, `POD_NODE_REACHED` 0x0E (P, global; not 5c-5's `SHOT_STEP`), `PRE_DRAW` 0x1F, `AFTER_LOOP` 0x3D; replies 1, 3, 4 as 5c-5 |
| N4 | the race types | `GlitterGulchRace`, `CloudCuckoolandRace` |

## 9. For the specification and the adapter

- The oracle compares the hand cart's block byte for byte: the adapter
  maps `[Spark; 60]` to the three `Vec3[60]` arrays and two `u8[60]`
  arrays, `RaceVehicleState` to +0x8F4..+0x90B (the pad byte +0x8FB
  stays 0), `tilt_sound` none to 0.
- C27 (`pump`): the two early returns skip the speed cap (a fast change
  of the button can exceed the cap for a frame). The specification keeps
  it.
- C9: followed actor = the vehicle for tracks 1/3, Canary Mary for 2/4.
- C47: the oracle's stub of `func_80101F24` returns in f0; the adapter
  reads f0 after the call.

## 10. Considered and rejected

- **Keeping the two overlays as copies (N-13 as written):** 36 functions
  identical up to literals would stay twice (REVIEW 4.x "no copies");
  rejected, Q-5c8-1.
- **5c-5's `dialog_shot` for the race camera:** the race camera has a
  fifth phase (the spline track), owns block 1 in that phase and enters
  the pod with its own owner and flags; its phases do not map onto
  `ShotPhase`. Rejected; Q-5c8-2 names the difference.
- **An enum for the shared state numbers:** values out of the set come
  from the animation table's index (5-0 Q-5-9 (a)); constants of
  `AnimationIndex` with a do-nothing last arm.
- **Mary's code in the race module:** the mapping puts Glitter Gulch
  Mine's Canary Mary in `actors::npc`; the shared Canary Mary functions
  follow her there (U2), the vehicle's here.

## 11. Open questions (ids Q-5c8-…; the group's questions are all here)

- **Q-5c8-1 (against 5-0 N-13).** N-13 says the two races share "five
  small functions" and stay separate otherwise. Reading both TUs in full
  found 36 functions of `ch/clockworkmouse.c` that are the
  `ch/handcart.c` ones up to literals and the race's data (§5 rows with
  two originals; U2's). Options: (a) R-param merge over `trait Race`
  (5-0 §6, PORTING_GUIDE §6.7, 5c-5's precedent), the 19 differing CCL
  functions and the 28 differing GGM ones stay per race; (b) merge only the
  five; (c) no merge. Recommendation (a).
  **Answered (2026-12-12, P1-15):** (a) the R-param merge over `trait
  Race`, the differing functions per race; 5-0 N-13 is updated (part A).
- **Q-5c8-2 (against 5c-5's `dialog_shot`, Q-5c5-1).** The race camera
  is its own helper (§10). Options: (a) separate, as planned; (b) extend
  `dialog_shot` by a track phase and a pod owner. Recommendation (a).
  **Answered (2026-12-12, P1-04):** (a) the race camera stays a copy of
  its own; 5c-5's `dialog_shot` widens only by `speaker` and `after`.
- **Q-5c8-3 (against 5c-5's Q-5c5-4).** Message 0x0D: 5c-5 names it
  provisionally `RELEASE_HELD`. Both Canary Marys receive it from a
  dialog as a camera cue: the argument's low half (1 or 4) picks a node
  shot whose track is the reply pointer's marker. Options: (a) one name
  for the cue, `DIALOG_CUE` (argument: cue in the low half); (b) keep
  5c-5's name. Recommendation (a), if 5c-5's use is the same cue; plans
  use `DIALOG_CUE`.
  **Answered (2026-12-12, P1-03):** 0x0D has no global name: `DIALOG_CUE`
  is Canary Mary's module constant (`canary_mary::messages::DIALOG_CUE`,
  declared in `canary_mary.md`; Ssslumber's 0x0D comes from the jiggy,
  not a dialog), 5c-5's `RELEASE_HELD` stays its own.
- **Q-5c8-4.** The hand cart's tilt sound (+0x924) is read (C33) and
  never written by any function; with a zeroed block the sound never
  plays. Last event (+0x8F9) and the event values (+0x8FC, +0x900) are
  written and never read (both races). Options: (a) keep the fields (the
  oracle compares the block), `tilt_sound: Option<SourceId>` that stays
  none; (b) drop them. Recommendation (a).
  **Answered (2026-12-12, P2-06):** (a) the fields stay (the oracle
  compares the block); `tilt_sound: Option<SourceId>` stays none.
- **Q-5c8-5 (against the mapping).** Glitter Gulch Mine's Canary Mary is
  `actors::npc::canary_mary`, Cloud Cuckooland's is in
  `canary_mary_race::cloud_cuckooland`. Options: (a) as mapped, the
  shared Canary Mary code in `npc::canary_mary` called from both; (b)
  move CCL's Canary Mary to `npc::canary_mary::cloud_cuckooland`.
  Recommendation (a).
  **Answered (2026-12-12, P2-34):** (a) as mapped, no move; the mapping's
  rows stay (wave-4 change: work item W-18 records the no-move).
- **Q-5c8-6 (against 4d S2's name).** `hand_cart_pump_time` answers the
  ridden vehicle's animation timer, not the pump timer. Options: (a)
  keep 4d's name with a doc line; (b) rename `ridden_vehicle_animation_time`.
  Recommendation (a).
  **Answered (2026-12-12, P2-31):** (a) 4d's `hand_cart_pump_time` stays
  with a doc line "the ridden vehicle's animation timer" (wave-4 change:
  work item W-15).

U2 and U3 raise no further questions. The dodgems (U4 to U6):

- **Q-5c8-7 (against 4a's actor table, lifecycle bit 24; as Q-5c6-7).**
  In a dome the controller sets lifecycle bit 24 on car 1 (U4 C22); no
  function of the TU reads it, and 4a's table has bit 24 as "set by the
  constructor from kind flags". Options: (a) keep the store through a
  neutral setter (5-0 or 4a names it; DEMAND `set_lifecycle_bit_24`);
  (b) drop it as unread (a change if the framework reads the bit).
  Recommendation (a).
  **Answered (2026-12-12, P1-17):** (a) the store stays, through 4a's
  neutral accessor by position `set_lifecycle_bit_24` (wave-4 change:
  work item W-3); the controller's view wraps it.
- **Q-5c8-8 (against 4a g3 F29, `stick_heading_with`).** 4a declares the
  third parameter as a mode passed on to the stick query. The callee
  (`func_80016A74`) takes it as an out-place for the stick's strength
  (at most 1), and the dodgem car (U5 C14) passes a place and reads the
  strength. Options: (a) 4a g3 changes F29 to answer the strength too
  (`-> (i32, f32)`, or `strength: Option<&mut f32>`; this plan assumes
  `stick_heading_and_strength(actor, fallback) -> (i32, f32)` as DEMAND);
  (b) a second function beside F29. Recommendation (a).
  **Answered (2026-12-12, P2-25):** (a) F29 answers the strength:
  `stick_heading_and_strength(actor, fallback) -> (i32, f32)` (wave-4
  change: work item W-7).
- **Q-5c8-9 (message 0x0A; Q-5c5-4, Q-5b2-1).** 5a-4's coin box sends
  0x0A to the lobby doors (raw, unnamed) when the Van pays: door 0
  opens. 5b-2 names 0x0A provisionally `PROJECTILE_LANDED` for its
  own receivers. Options: (a) message names per sender and receiver pair
  (here `PAID`, the coin box's), as the replies differ by receiver; (b)
  one global name per id. Recommendation (a); planned as `PAID`.
  **Answered (2026-12-12, P1-01):** 0x0A has no global name; the lobby
  doors import the sender's module constant, 5a-4's
  `interactables::coin_box::messages::PAID` (5a-4 declares it).
- **Q-5c8-10 (0x49; evidence for Q-5c1-18).** The dodgem controller
  spawns its cars and starts the intro on 0x49, and the lobby doors open
  by their flags on it: the map's set-up, as 4a g2's `MAP_LOADED`, not a
  cutscene's step. Recommendation: `MAP_LOADED`.
  **Answered (2026-12-12, P1-02):** `Message::MAP_LOADED` (4a g2 N47);
  every 0x49 row of this group uses it.
- **Q-5c8-11.** The car's word 7 (`target`) holds an index converted to
  a float: in multiplayer a light slot (U5 C27), in a dome never written
  (0, the player's car). Two places compare it with a **car** index
  (U5 C16 skips avoiding the car whose index equals it, C19 resets the
  retarget timer on a bump with that car): in multiplayer the light slot
  and the car index mix. Options: (a) keep as the original (`target:
  f32`, the float comparisons), documented; (b) split into two fields
  (changes multiplayer behaviour). Recommendation (a).
  **Answered (2026-12-12, P1-13):** (a) reproduced as the original
  (`target: f32`, the float comparisons), documented.
- **Q-5c8-12 (O5).** Domains narrowed to what the callers produce, where
  the original reads beside its tables otherwise (the port panics): the
  dodgem mode 0 to 3 (U4 C28's count), car index 0 to 3 (the start
  tables, the part selectors), the light slot below the capacity 3 (U6
  C5's timer), the lobby door's variant 0x32 to 0x34 (U6 C7; a lower one
  wraps in nine bits and picks another model and other flags).
  Recommendation: accept, as Q-5-9 and Q-5c6-8.
  **Answered (2026-12-12, P2-09):** accepted, each with the O5 statement:
  the lobby door's variant by the placement evidence (ROM walk, Q-5-9),
  the others by the callers listed.

The plan check 5c-8 (2026-12-22, record `PC_5c-8.md` §6) adds three:

- **Q-PC8-1 (against the mapping).** The 36 CCL twins of the merged rows
  (U1 26, U2 10) are ported in `canary_mary_race` and
  `actors::npc::canary_mary`, but the mapping targets all 55 functions of
  `ch/clockworkmouse.c` at `canary_mary_race::cloud_cuckooland` (P2-34
  settled only Canary Mary's module). Recommendation: as D-W5-93, U1 and
  U2 each move their twin rows in their own commit.
  **Answered (provisional, D-W5-97, 2026-12-22):** U1 moves its 26 twin
  rows of `ch/clockworkmouse.c` to `canary_mary_race`, U2 its 10 to
  `actors::npc::canary_mary`, each in its own commit, and adds
  `ch/clockworkmouse.c` to its heading in that commit; U3's count is then
  19. A mapping edit, for the author.
- **Q-PC8-2 (against P1-03, Q-5c8-3).** 0x0D is main's
  `Message::RELEASE_HELD`: the collectible registry sends it to a spawned
  reward's parent (Canary Mary) with the packed item as the argument and
  the new marker as the reply pointer. Recommendation: the catalogue's
  name, as applied in U2 and U3 (D-W5-12, D-W5-75).
  **Answered (provisional, D-W5-97, 2026-12-22):** `Message::RELEASE_HELD`
  in U2 and U3 as applied; no module constant `DIALOG_CUE`. It overrides
  P1-03's answer, for the author.
- **Q-PC8-3 (order).** U1's `impl Race for GlitterGulchRace` needs U2's
  `set_mary_state` and `set_mary_and_vehicle_state`; U4 C27 calls U5's
  `car::command` while U5 uses U4's types. Recommendation: each pair lands
  in one integration step.
  **Answered (provisional, D-W5-97, 2026-12-22):** U1 and U2 land in one
  integration, then U3; U4 and U5 in one, then U6. U6's
  `interactables::coin_box::messages::PAID` (5a-4 U5): the first of the
  two units to land adds it (D-W5-78), the other imports it.

## 12. Checks

- K1: every original of `ch/handcart.c` (64) in exactly one §5 row of
  U1 or U2; every original of `ch/clockworkmouse.c` (55) in one row of
  U1, U2 or U3; `ch/dodgemcontrol.c` (62) in U4 (28), U5 (28), U6 (6);
  `ch/dodgemdoors.c` (4) and the three of `ch/powerhutwity.c` in U6.
- K2: F8's merge: the GGM C copies the knot into an index past a
  one-element local (a decomp artefact); confirm in the assembly that it
  writes the vector channel as the CCL one does, else split F8 (§6.7).
- K3: C29's three `func_800DC178` draws: the order of the calls in the
  assembly (the arguments' evaluation order) fixes which component draws
  first.
- K4: the merged pairs' bodies once more against each other at porting
  (the operand swap of F-U2's roll is §6.1's single multiplication).
- `cargo check` of the declarations (`workers/p5/g5c8`).

## Group report

**Status: done.** All 188 functions of group 5c-8 are planned, each in
exactly one function row of one of six units; the declarations of all
six compile with `todo!()` bodies (`cargo check` clean in
`workers/p5/g5c8`; stand-ins in `race_standin.rs`, `minigame_standin.rs`).

**The cut and the plans** (all in `claude-workspace/wave5/plans/5c-8/`;
modules, TUs and lines of C in the progress note's table):

| Unit | Plan | Rows | Merged | Split into helpers | Deferred, dropped | Questions raised |
|---|---|---:|---|---|---|---|
| U1 | `canary_mary_race.md` | 47 | 26 rows carry a CCL twin (R-param over `Race`) | F36, F40 | none | Q-5c8-1, -2, -4, -6 |
| U2 | `canary_mary.md` | 17 | 10 rows carry a CCL twin | F6, F14, F15 | none | Q-5c8-3, -5 |
| U3 | `cloud_cuckooland.md` | 19 (+36 merged into U1, U2) | – | the long Mary originals (§6) | none | – (concerns -1, -3, -5) |
| U4 | `dodgems.md` | 28 | none | F3, F12 | none | Q-5c8-7, -10, -12 |
| U5 | `dodgem_car.md` | 28 | none | F6, F13, F14, F19 | none | Q-5c8-8, -11 |
| U6 | `dodgem_lights_and_doors.md` | 13 | none | – | none | Q-5c8-9 (with -10, -12) |

**O6 and O7:** no exception in the group. Results are returned (U1 C27
`PumpStep`; U5 F3 the two moved points; the stick's strength as a
tuple, Q-5c8-8). No helper reorders stores; each split keeps the
original's call order (O7).

**Open questions (12, all in §11 above):** Q-5c8-1 N-13's five functions
widened to the 36-function R-param merge (against 5-0); -2 the race
camera is not 5c-5's `dialog_shot`; -3 0x0D as `DIALOG_CUE` (against
5c-5's provisional name); -4 the hand cart's never-written tilt sound and
unread event fields; -5 the two Canary Marys' modules (mapping); -6 4d
S2's name `hand_cart_pump_time`; -7 lifecycle bit 24 on a dodgem (against
4a's table, as Q-5c6-7); -8 4a g3 F29's third parameter is the stick
strength's out-place; -9 message 0x0A's name (coin box → lobby doors;
5b-2's `PROJECTILE_LANDED`); -10 0x49 is the map's set-up (evidence for
Q-5c1-18's `MAP_LOADED`); -11 the dodgem AI's float target mixes light
slots and car indices (kept); -12 O5 domains narrowed (mode, car index,
slot, door variant). **Against the interface plan (5-0):** Q-5c8-1, -7,
-12; against sister plans: -2, -3 (5c-5); against wave 4: -6 (4d S2), -8
(4a g3).

**For the coordinator to act on (demand, R-up):**
- 4a g3: F29's form (Q-5c8-8; planned as `stick_heading_and_strength`);
  the setters `set_player_driven`, `set_controller` beside its
  `LifecycleViews`; `multi_start` (`_subaddiemulti_entrypoint_4`, 5b-6's
  provisional name).
- 5-0 / 4a: `set_lifecycle_bit_24` (Q-5c8-7); 5-0 N22's `set_variant`
  (the lobby door rewrites its variant); 5c-1's `set_kind_state` used for
  the direct state stores.
- 5d-2 (not written): the power hut sends `door::OPEN` to
  `dodgems::dome_doors::FIRST_DOOR` and `SECOND_DOOR`; `POWERED` (0xEC)
  is the hut's flag. 5a-4: its coin box's raw 0x0A is U6's `PAID`.
- 4d S2: U1 F47 implements its up-call `hand_cart_pump_time`.
- The callees of 4a to 4d, 5c-6 and bt_render are used by their planned
  names (`tools/callees.txt`); the light colour is bt_render's integer
  form (5a-4 declares a float form).

**Types the units share:** U1's `Race` (T23), `RaceVehicleState`,
`CanaryMaryState`, `RaceLocal`, `RaceData`, `RaceContent`, `mod state`
(U2, U3); U4's `DodgemsWorld`, `DodgemsMode`, `DodgemsData`,
`LightSlot`, `LightColour`, `CarCommand` (U5, U6); two fields of 5-0's
`Content` (`races`, `dodgems`). Duplicates looked for in the scratch
crates of 5a-1, 5a-4, 5c-1, 5c-5, 5c-6, 4a g1/g3, 4b g2/g4 and the
snapshot (bt_core, bt_render); the stand-ins are the owners' types.

**Not checked (assembly at porting):** K2, K3 (U1), K5 (U3), K6 (U4), K7,
K8 (U5), K9 (U6). VERIFICATION §3 and §4 not read beyond the planner
brief's O-rules. The plans are about a quarter of the C lines (1,460
lines for about 6,270), above the guide's tenth: the race camera's
phases and the dodgem physics are written out as contracts.

**Effort:** one context compaction (after U3) and one pause for the
weekly limit; the group's C (6,271 lines) read in full, the dodgem TU
twice; no agents started.
