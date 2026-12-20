# Unit plan 5a-3 U4: crates and beehives, `interactables::{crates, beehive::{self, walking}}` (from `ch/crate.c`, `ch/beehive.c`, `ch/bad/beehive.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a3/src/crate_and_beehives.rs`.
Group questions: `breakables.md` §11 (Q-5a3-n).

## 1. Summary

The breakables that drop something (24 functions, 766 lines):

- `interactables::crates` (`crate.c`, 9; the mapping's
  `interactables::crate`, renamed: `crate` is a Rust keyword, N3): three
  kinds; shot, the crate sets off the exploder at the shooter's prop
  point; on `EXPLODED` it splinters, and its variant decides: an opened
  flag (variants below 0x32, then gone) or a content spawned by a
  deferred call (a pickup actor from the table, or the honeycomb
  collectible), after which the crate stays as broken.
- `interactables::beehive` (`beehive.c`, 6): the static hive buzzes with
  its animation; shot, it bursts, tells its partner (`HIVE_BROKEN`, NEW)
  and drops its honeycomb through the exploder.
- `interactables::beehive::walking` (`bad/beehive.c`, 9): the walking
  hive rests, walks after the player (or is steered by the stick in the
  joy mode) and returns along its route; it breaks like the static one
  and may respawn.

Both hives drop at the attacker's prop point at the hive's height
(`beehive::drop_point`, R-lib, N-16).

Planned 24 of 24: merged 0; split 0; deferred 0; dropped 1 (the walking
hive's empty removal hook `func_808008F0_chbadbeehive`: `do_nothing`).

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800380_chcrate` | r variant | variant < 0x32 → 0xA40 + 0x31 − variant; else none | none | – | – | – | – | – |
| C2 | `func_808003AC_chcrate` | – | content − 0x32 > 0 → `contents[it]`; else 0 | none | – | – | contents 0x33..0x3B (Q-5a3-9); past the table: **panic** | – | – |
| C3 | `func_80800024_chcrate` | – | C1 some and set → `mark_for_deletion` | none | – | – | – | – | [D] C1 without the actor; the missing `return` |
| C4 | `func_80800064_chcrate` | w `hit_point` | `SHOT` with the attacker marker: hit point := its position, y += its radius; `explode_at(actor, the marker's prop position as `&ShortVec3`, 4)` (P2-31); `EXPLODED`: C5 | none | – | – | – | – | – |
| C5 | `func_80800104_chcrate` | r variant; w lifecycle 16 | F1; C1; radius 0x32; `create_from_script(position, hit point, scale, 10, splinters)`; `spawn_hit_flash_only(actor, none)`; two one-shots; variant ≥ 0x33 → `deferred_mut().push(spawn_content, [x, y, z, yaw as integers, variant])` (4a's `DeferredCalls::push`, the hook-and-words form, P2-25); else flag some → store. Flag some → `mark_for_deletion`, return; else `start_animation(2)`, `set_active(false)`, `set_collidable`, `clear_prop_flag`, lifecycle 16 := 0 | none | position and yaw truncated to integers (assembly check: the conversion) | – | – | – | – |
| C6 | `chcrate_entrypoint_3` | w the spawned actor's variant, territory 17 | point from the words; content 0x33..0x38, 0x3A, 0x3B → `spawn_at_point(C2(content), point, yaw)` (`func_80108474`), its variant := 0x32, territory 17 := 1 (Q-5a3-4); 0x39 → `collected_state(6, 2)` (P1-24: `func_800D0B68`) 0 → `spawn_collectible(6, 2, point, 3)` (`func_800D1000`; neither is on main: 5a-5's collectibles, missing item) | none | – | – | content as the C's cases; others: nothing | – | a failed spawn: **panic**, D1 |
| C7 | `func_80800000_chbeehive` | w home, +0x50, section, variant | home := position; +0x50 := yaw; section := `section_of`; variant −= 0x32; section ≠ −1 → `probe_section_floor(section, false)` | none | – | variant 9 bits (the subtraction wraps in the field) | – | – | – |
| C8 | `func_80800078_chbeehive`, `func_80800180` | r presentation 2 (Q-5a3-4), section, sound source, territory 0 | not paused, section −1 or `kit::section::follow_section(section, 11)` → buzz: in a buzz window → no source: `allocate_source`, `set_source_sound` 0x447, `set_source_volume` 12000, position, range 300..1500; a source: stop, `set_source_pitch` = animation time + 0.5, `set_source_release_policy` 3, `kit::audio::set_source_mode(source, territory 0)`, `play_source` (the source's position, range and stop are not on `SoundWorld` yet: missing item) | none | – | – | – | – | – |
| C9 | `func_808000CC_chbeehive`, `func_80800268` | r partner | `SHOT` with the attacker: two one-shots; `create_from_script(position, none, scale, 1, burst)`; partner some → `send_to_marker(partner, Message::HIVE_BROKEN, 0)`; `explode(drop_point, 0x2C)`. `PRE_DRAW`: `standard_pre_draw`, `set_part_selector(3, 1)`. `EXPLODED`: nothing → 1 | none | – | – | – | – | the `PRE_DRAW` fall-through into `EXPLODED` |
| C10 | `drop_point` (NEW, R-lib) | – | the attacker's prop position (short to float) with the hive's y | none | – | – | – | – | – |
| C11 | `func_8080000C_chbadbeehive` | r level | levels 15, 16, 18..26 → a code literal; else 0 | none | – | – | – | – | – |
| C12 | `func_808000EC_chbadbeehive` | w route, words 3, 5, 6 | `SteerResult::reset()` (`subaddierouteDll_entrypoint_3`; main's form takes neither the actor nor the position); speed, target 0; route home := position; level speed := C11 | none | – | – | – | – | the empty removal hook `func_808008F0_chbadbeehive` (dropped) |
| C13 | `func_80800158_chbadbeehive` | r animation, sound source | animation 0x1C7: passed 0.48 or 0.98 → step one-shot; walk window → restart; 0x54: rest window → restart; restart: stop, sound 0x447, volume 12000, pitch, position, range 300..1500, policy 3, play | none | – | – | – | – | – |
| C14 | `func_80800298_chbadbeehive` | r presentation 2, lifecycle 29 (joy, Q-5a3-4); rw words 0..5, +0x54, timer; route +0xC (Q-5a3-11) | paused → return; `step_timer`; state 1: joy → stick > 0.1 → 2; else C17 → 2. State 2: animation speed (range, speed); goal := `PlayerSense::position()`; joy → stick (yaw into +0x54), speed := target, `turn_yaw(0.2, 8, 500)`, `move_actor_scaled(0x205015, stick · curve)`, stick 0 → 1; else turn frame → yaw to goal (`yaw_towards`), `steer(…, 200, 0x5800)` (`subaddierouteDll_entrypoint_7`), the route word +0xC := halfword +6 (`SteerResult::block`); `turn_after_step(obstacle position, route word +0xC as the block, 0.15, 8, 200)` (`subaddierouteDll_entrypoint_5`); speed approaches target at 400/s; `move_actor_scaled(0x305115, curve)`; turn frame, `chance(0.2)` and (no noticeable player within 1000 or none in the territory) → 3. State 3: as 2's route branch, C17 → 2, home within 100 → 1. Below state 4: `push_players_out_of_actor_scaled(actor, position)`; C13 | none | the route word is `turn_after_step`'s block (main: `SteerBlock`; the decomp declares that parameter a float) | – | – | – | – |
| C15 | `func_8080070C_chbadbeehive` | w sound source | `ACTIVATED`: source := `SoundWorld::allocate_source`, `acquire_route`. `SHOT`: `explode(drop_point, 0x20)`. `EXPLODED`: F1; two one-shots; burst; `set_respawn_state(3)` false → `mark_for_deletion`; `set_exploder_dust(2, 1.0)`; `set_exploder_section(3, 2)`. `WOKEN` (1): C16(2). `LEFT_BEHIND` (2): `refresh_territory_volume` false → `set_respawn_state(1)` false → `start_fade_out_and_delete`; true → C16(3). `PRE_DRAW`: `standard_pre_draw`, `set_part_selector(3, 2)`. `ICE_CHUNKS`: `MessageReplies::set_pointer(ice_chunks)` → **4** | none | – | – | – | – | – |
| C16 | `func_808008F8_chbadbeehive` | w words 0..2, 5 | `play_animation(state)`; 2: target := level speed; 3: goal := route home, target halves | none | – | – | states 1..3 | – | the fall-through of 3 into 1 |
| C17 | `func_80800990_chbadbeehive` | r timer | timer > 0 → false; turn frame, noticeable player within 1000, `may_chase`, player in the territory → true | none | – | – | – | – | – |
| C18 | the 5 getters: `chcrate_entrypoint_0`, `chcrate_entrypoint_1`, `chcrate_entrypoint_2`, `chbeehive_entrypoint_0`, `chbadbeehive_entrypoint_0` | – | – | none | – | – | – | descriptors; the crates' word 15 (Q-5a3-7); the walking hive's last word (its respawn rows, ROM) | – |

## 3. State

- **T1 `Crate`** (local words 0..2 `hit_point`).
- **T2 `Beehive`** (local word 0 `section` (−1: none), words 4..6 `home`).
- **T3 `WalkingBeehive`** (local words 0..2 `goal`, 3 `speed`, 5
  `target_speed`, 6 `level_speed`); the route is 4a g3's data block 0
  (on main `kit::route::SteerResult`: +0x00 `obstacle_position`, +0x06
  `block`, +0x08 `obstacle`; the word +0xC after it is the hive's own
  copy of `block`, Q-5a3-11).
- **Views:** variant (the static hive writes it once), partner
  (`Actor::partner`), sound source (`Actor::loop_sound`), presentation 2
  (no accessor on main: missing item), lifecycle 16 (`visible`) and 29
  (`player_driven`), territory 0 (`sounds_are_positional`) and 17
  (`cutscene_only`; Q-5a3-4); the floats +0x50 (`Actor::target_pitch`)
  and +0x54 (`Actor::target_yaw`).
- **Content (K6):** `CrateData { sounds, splinters, contents }`,
  `BeehiveData { break_sounds, burst, buzz_windows }`,
  `WalkingBeehiveData { step_sound, break_sounds, burst, rest_windows,
  walk_windows, speed_curve, speed_range, ice_chunks }`.

## 4. Types

- No enum for the crate's content (O2: the content is a variant number
  read in two switches with different case sets; a `CrateContent` enum
  would need the variant's whole domain). Constants: `OPENED_BASE`
  (0xA40), `HONEYCOMB_CONTENT` (0x39).
- The walking hive's states as named `AnimationIndex` constants
  (`RESTING` 1, `WALKING` 2, `RETURNING` 3, N12).
- `BUZZ` (0x447), the sound id both hives' code names.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chcrate_entrypoint_0`, `_1`, `_2` | `crates::entry`/`big_entry`/`tall_entry` (+ infos) | pub | C18 | fixed |
| F2 | `func_80800024_chcrate` | `crates::first_update` | hook | C3 | fixed |
| F3 | `func_80800064_chcrate` | `crates::on_message` | message hook | C4 | fixed |
| F4 | `func_80800104_chcrate` | `broken(world, actor)` | private | C5 | preferred |
| F5 | `chcrate_entrypoint_3` | `crates::spawn_content(world, words: &[u32])` | pub (deferred hook) | C6 | fixed |
| F6 | `func_80800380_chcrate` | `opened_flag(world, actor) -> Option<GameFlag>` | private | C1 | preferred |
| F7 | `func_808003AC_chcrate` | `content_actor(world, content) -> ActorId` | private | C2 | preferred |
| F8 | – (NEW, R-lib) | `beehive::drop_point(world, hive, attacker) -> Vec3` | pub (both hives) | C10 | preferred |
| F9 | `func_80800000_chbeehive` | `beehive::first_update` | hook | C7 | fixed |
| F10 | `func_80800078_chbeehive` | `beehive::update` | hook | C8 | fixed |
| F11 | `func_808000CC_chbeehive` | `hit(world, actor, attacker)` | private | C9 | preferred |
| F12 | `func_80800180_chbeehive` | `buzz(world, actor)` | private | C8 | preferred |
| F13 | `func_80800268_chbeehive` | `beehive::on_message` | message hook | C9 | fixed |
| F14 | `chbeehive_entrypoint_0` | `beehive::entry`/`info` | pub | C18 | fixed |
| F15 | `chbadbeehive_entrypoint_0` | `walking::entry`/`info` | pub | C18 | fixed |
| F16 | `func_8080000C_chbadbeehive` | `level_speed(world) -> f32` | private | C11 | preferred |
| F17 | `func_808000EC_chbadbeehive` | `walking::first_update` | hook | C12 | fixed |
| F18 | `func_80800158_chbadbeehive` | `walking::buzz` | private | C13 | preferred |
| F19 | `func_80800298_chbadbeehive` | `walking::update` | hook | C14 | fixed |
| F20 | `func_8080070C_chbadbeehive` | `walking::on_message` | message hook | C15 | fixed |
| – | `func_808008F0_chbadbeehive` | dropped (empty removal hook; `do_nothing`) | – | – | – |
| F21 | `func_808008F8_chbadbeehive` | `set_state(world, actor, state)` | private | C16 | preferred |
| F22 | `func_80800990_chbadbeehive` | `wakes(world, actor) -> bool` | private | C17 | preferred |

24 originals: 20 rows of one, F1 with three, one dropped.

## 6. The cut

| Module | File | Functions | C lines |
|---|---|---|---|
| `interactables::crates` | `crates.rs` | 9 | 253 |
| `interactables::beehive` | `beehive/mod.rs` | 6 | 149 |
| `interactables::beehive::walking` | `beehive/walking.rs` | 9 | 364 |

## 7. Idioms

- **C11 as a `match`** on the level with code literals (no table: the
  literals are the code's, not ROM data).
- **The deferred spawn (Q-5a3-6):** `spawn_content` takes the words the
  crate pushed; it decodes them in the C's order (x, y, z, yaw, content).
- **The buzz (C8, C13):** the sound source's calls stay one call each in
  the original's order (the two hives differ in the order: the static
  hive sets the position before the range and the listener after the
  policy; the walking hive has no listener call).
- **Route words (Q-5a3-11):** the walking hive copies the route's block
  halfword (+6) into a word (+0xC) and passes it as `turn_after_step`'s
  block; main's signature takes a `SteerBlock`, so no float is read
  (the decomp's float declaration of that parameter is not the routine's).
- **The joy mode** is a view of lifecycle 29 (Q-5a3-4); the stick call
  writes the yaw into +0x54 through `Option<&mut f32>` (4a's signature).

## 8. Names

`crates` (`Crate`, `hit_point`, `broken`, `spawn_content`,
`opened_flag`, `content_actor`); `beehive` (`Beehive`, `drop_point`,
`hit`, `buzz`, `BUZZ`); `beehive::walking` (`WalkingBeehive`, `goal`,
`speed`, `target_speed`, `level_speed`, `set_state`, `wakes`). Messages:
`SHOT`, `EXPLODED`, `PRE_DRAW`, `ACTIVATED`, `ICE_CHUNKS` (0x38), NEW
`HIVE_BROKEN` (0x53, a new constant of the catalogue `Message`, which
this unit adds) (P1-03). Messages 1 and 2:
module constants `beehive::walking::messages::{WOKEN, LEFT_BEHIND}`
(5b-1's provisional names; P1-03's row: until the sender is known, each
receiver keeps its own constants). Sender: Bottles' revenge
(`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09).

## 9. For the specification and the adapter

- **Oracle trials:** a crate of each kind with variants below 0x32 (flag
  set and clear), 0x33..0x3B (each content), 0x39 with the honeycomb
  spawned and not; the static hive with and without a partner and a
  section; the walking hive on each level of C11 and another; its three
  states with the player near and far; the joy mode; `LEFT_BEHIND` both
  ways; `ICE_CHUNKS` (the reply 4).
- **Assembly checks:** C3's missing `return`; C5's float-to-integer
  conversions.
- **Adapter:** `Crate`, `Beehive`, `WalkingBeehive`, the route block
  (4a g3's adapter); the data references.

## 10. Considered and rejected

- **One hive kind with a "walks" parameter:** the two TUs share only the
  drop point and the buzz's sound id; the walking hive's machine has no
  counterpart.
- **A `CrateContent` enum:** see §4 (O2).
- **The level speeds as a ROM table:** they are code literals of a
  switch.

## 11. Open questions

Q-5a3-1 (the prop point of `explode_at`), Q-5a3-3 (`HIVE_BROKEN`),
Q-5a3-4 (presentation 2, lifecycle 16 and 29, territory 0 and 17),
Q-5a3-6 (the crate's deferred call), Q-5a3-7 (the crates' word 15),
Q-5a3-9 (the crate's contents), Q-5a3-11 (the route block). All in
`breakables.md` §11, answered there (2026-12-12): P2-31, P1-03, P1-17,
P2-25, P3-11, P2-09, P2-24.

## 12. Checks

- [x] All 24 functions read in full; each listed once.
- [x] Contract complete; no stop point; the panics (D1) listed.
- [x] Thresholds: 0x32 / 0x33 of the crate, the stick's 0.1, the
      distances 1000 and 100, the chance 0.2 (§9).
- [x] Tables as ROM references (contents, windows, curve, range).
- [x] O4: the opened flag `Option` with one test.
- [x] No `&mut` output beyond 4a's stick signature; no stop-point
      exception.
- [x] No duplicate type (grepped for `Beehive`, `Crate`, `drop_point`).
- [x] One representation per concept; names without positions.
- [x] Originals over 80 lines: the walking hive's update (78): none
      over; no signature over seven parameters.
- [x] No bodies, formulas, quoted C, initialised values.
- [x] Declarations compile (`cargo check`, 0 errors, 0 warnings).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, PS-0 (`crates` mapping), PS-1, PS-2, 5a-5 `collectibles`.
- **M4 (D-W5-19).** The source's position, audible range and stop are PS-2's `set_source_position`, `set_source_audible_range`, `stop_source`.
- **Territory 17 (D-W5-8).** Keeps main's `cutscene_only` (the snapshot decides on it); the crate's "spawned from a crate" is a private view over it. `HIVE_BROKEN` stays this unit's addition.
- **Mapping (D-W5-31).** PS-0 renames the target `interactables::crate` to `interactables::crates`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
