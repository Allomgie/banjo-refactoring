# Plan: `interactables::targitzan_temple::{internal_doors, statue_doors, broken_door_piece}`, `interactables::kickball_stadium_doors`, `interactables::colosseum_doors`, `interactables::jade_snake_grove_gate` (from `ch/temple/internaldoor.c`, `ch/temple/bossdoor.c`, `ch/temple/lobbydoor.c`, `ch/temple/brokendoorpiece.c`, `ch/stadiumdoors.c`, `ch/colldoors.c`, `ch/gate1doors.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and the group-wide questions are in `door.md`.

## 1. Summary

Mayahem Temple's doors and the kickball lobbies' doors: eight kinds.

- `targitzan_temple::internal_doors`: one kind over a ROM table of
  thirteen rows (R-rows inside R-lib): the slide's distance and the model
  by variant.
- `targitzan_temple::statue_doors`: the doors that ask for broken jade
  statues (one kind, two variants) and the lobby's door to the boss,
  which also starts a dialog or the first-person view when its map's
  cutscene message arrives. Both on the door library.
- `targitzan_temple::broken_door_piece`: a breakable (5-0's N-16 form,
  alone here).
- `kickball_stadium_doors` (Mayahem Temple), `colosseum_doors` (Hailfire
  Peaks): one kind each, three variants: a round's door opens when the
  round is won. Copies that differ (one turns, one rises); own state
  machines; they share two types.
- `jade_snake_grove_gate`: two leaves that find each other and swing open after a
  hit; own state machines.

## 2. Contract (ids C…)

"L:" a call of the door library, run for real.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_8080000C_chtempleinternaldoor` (first update) | r variant, the row, the level (`ManagerWorld::current_level`, `D_8012762C`) | by variant: the first: no options; three listed variants: unless the byte equals a literal `start_animation(door::OPEN)`, no options; every other: five options. L: `make_sliding(0, quarter turn, row's distance, options, none)`; exists: L: `set_move_time`, `set_close_delay`, `use_sound_preset` | the builder's (the distance is ROM content) | – | variants: the table's rows (Q-5-9); A: the byte (demand) |
| C2 | `func_808000F8_chtempleinternaldoor` (update) | r state | L: `update`; in `door::CLOSED`: L: `set_close_delay(literal)` | none (a literal) | – | [D] the library's hook gets the actor through the unchanged register |
| C3 | `func_80800138_chtempleinternaldoor` (message hook), `func_80800178_chtempleinternaldoor` | r variant, the row, `Marker::animation` (+0x16) | `ACTIVATED`: `set_model(row's model, halfword)`; always L: `on_message` | none | – | [D] no `return`: the library's reply |
| C4 | `func_8080000C_chtemplebossdoor` (first update) | r variant, marker | `collected_count(jade statues)` below the variant's number: L: `make_sliding(0, quarter turn, literal, OPENING_JINGLE, none)`; exists: L: `set_move_time`, `use_sound_preset`, `set_event(0, variant's shot, …)`; else `mark_marker_for_deletion` | none | – | variants: the two (for another the original compares with an undefined number: a panic with a unique message and a DEVIATIONS row, Q-5a1-15) |
| C5 | `func_808000E8_chtemplebossdoor` (message hook) | r variant | `OPEN`: the argument is not the variant's index → 0; else `start_dialog(one of two texts)` and on to the library (the door opens). `DIALOG_ENDED`: `defer_alternate_message(0)`; 1. The alternate deferred message: `main_release_pod`, `mark_marker_for_deletion`; 1. Else and after `OPEN`: L: `on_message` | none | – | arguments 0, 1, 2 |
| C6 | `func_8080000C_chtemplelobbydoor` (first update) | w state | `map_entrance() == 1`: `collected_count`, `transformation_of(player 0)` (both always); too few or not Banjo-Kazooie → `start_animation(door::CLOSED)`. L: `make_sliding(…, STAYS_ACTIVE, none)`; exists: L: `set_move_time`, `use_sound_preset` | none | – | the kind starts in `door::OPEN` (its descriptor) |
| C7 | `func_808000BC_chtemplelobbydoor` (update), `func_808000E4_chtemplelobbydoor` | r/w the hint's record | `ability_learned(first-person move)` → both texts replaced; `approach`; L: `update` | none | – | O8: as `lobby_door.md`'s C4 |
| C8 | `func_80800134_chtemplelobbydoor` | w the top byte of the door's options | the byte 0; `map_entrance()`: 1: `ability_learned`, `starting_transformation() == 1`, `!replace_progress_flag(seen, true)` (each only after the one before) → the byte 1, `main_enter_pod_with_node_camera`, `enter_first_person(main_player)`; 2: `!progress_flag(Targitzan beaten)` → `say_later`, `main_enter_pod_with_node_camera` | none | the byte is stored whole (0 or 1): bits 31..24 of `options` | O8: an alias of `Door::options` (T5) |
| C9 | `func_80800248_chtemplelobbydoor` (message hook) | r/w the same byte | `MAP_LOADED`: C8; 1. `DIALOG_ENDED`, by the text in the argument's high half: the hint's → `send_message(self, OPEN, 0)`, 1; the boss dialog's → `main_player`, `send_interrupt`, `set_input_frozen_of(false)`, `main_release_pod`, `send_interrupt`, 1; another text: **on to the next arm**. The "first-person view ended" message (and that fall-through): the byte is 1 → the byte 0, `send_interrupt(the argument's player)`, `main_release_pod`, `main_player`, `send_interrupt`, 1. Everything else: L: `on_message` | none | the text: the high 16 bits, signed | the byte both ways for both arms |
| C10 | `func_808000B4_chtemplelobbydoor` (remove hook), `func_80800000_chtemplebrokendoorpiece` (first update) | – | empty | – | – | – |
| C11 | `func_80800008_chtemplebrokendoorpiece`, `func_80800068_chtemplebrokendoorpiece` (message hook) | r position, yaw, scale | `SHOT`: a point ahead and below (literals), `explode(actor, point, literal)`, then `run_particle_script`, `play_one_shot`, `set_progress_flag`; 1. Else 0 | none | – | – |
| C12 | `func_80800000_chstadiumdoors` (first update) | r variant; w state, yaw | the variant's round: `progress_flag(won)` → **the state number stored directly** (`ROUND_DOOR_OPEN`), the open yaw, `unlock_frontend_entry` (PS-2; provisional, D-W5-19) | none | – | variants: the three; others nothing |
| C13 | `func_808000FC_chstadiumdoors` (update) | r/w state, `target_yaw`, yaw | `ROUND_DOOR_SHUT`: the round's `progress_flag` → state `ROUND_DOOR_OPENING` (stored directly), `target_yaw`. `ROUND_DOOR_OPENING`: `update_loop_sound`; `facing_target(literal)`: no → `turn_yaw_by(literal)`; yes → `play_packed_at`, state `ROUND_DOOR_OPEN` | `turn_yaw_by`'s (4a group 1's C10: a literal step, none) | – | states 0 to 63 |
| C14 | `func_80800000_chcolldoors` (first update) | r variant; w state, height | the round's `progress_flag` → state `ROUND_DOOR_OPEN` directly, the height raised by a literal | none | – | [D] for a variant outside the three the original tests an undefined word: a panic with a unique message and a DEVIATIONS row (Q-5a1-15) |
| C15 | `func_808000B8_chcolldoors` (update) | r/w timer, height, `open_height`, state | `ROUND_DOOR_SHUT`: the round's `progress_flag`, then the timer's start value, then `unlock_frontend_entry` (**every frame**; PS-2, provisional, D-W5-19); won → state `ROUND_DOOR_OPENING`, `open_height`. `ROUND_DOOR_OPENING`: timer above 0: the timer minus `frame_delta`; else `update_loop_sound`, below `open_height`: the height plus a literal × `frame_delta`, else state `ROUND_DOOR_OPEN` | none | – | the timer at 0 and beside; the height at `open_height` and beside |
| C16 | `func_80800000_chgate1doors` (both leaves' message hook) | r partner, both states | `SHOT`: the partner's actor; `set_active(true)` for each leaf not yet swinging; `set_collidable` (off) ×2; `set_progress_flag`; 1. Else 0 | none | – | the partner must be set (the original reads through a null marker): panic; A: two actors and their markers |
| C17 | `func_808000A4_chgate1doors`, `func_808002B0_chgate1doors` (first updates; alike up to the yaw and the other leaf's id) | w yaw, partner (both leaves') | `progress_flag(gate open)`: the open yaw, `set_collidable` (off), `start_animation(LEAF_OPEN)`; else `kit::find`'s nearest of the other id; found: each leaf's partner is the other's marker | none | – | A: the found actor from the stub |
| C18 | `func_80800128_chgate1doors` (left leaf, update) | r/w state, timer, `target_yaw`, behaviour bit 30 | `LEAF_SHUT`: `progress_flag` → a point behind the leaf, `spawn_debris_column`, `play_one_shot` ×2, `start_animation(LEAF_SWINGING)`, the kit's `reset_activity_radius(true)`, the bit cleared, timer 0. `LEAF_SWINGING`: `target_yaw`, `update_loop_sound`, `facing_target` → `start_animation(LEAF_OPEN)`, `set_active(false)`, `stop_loop_sound`; else `turn_yaw_by` | none | – | – |
| C19 | `func_80800334_chgate1doors` (right leaf, update) | as C18 without the sounds, the kit call, the bit and the timer; `set_active(true)` when it starts | – | none | – | – |
| C20 | the eight getters: `chtempleinternaldoor_entrypoint_0`, `chtemplebossdoor_entrypoint_0`, `chtemplelobbydoor_entrypoint_0`, `chtemplebrokendoorpiece_entrypoint_0`, `chstadiumdoors_entrypoint_0`, `chcolldoors_entrypoint_0`, `chgate1doors_entrypoint_0`, `chgate1doors_entrypoint_1` | – | – | – | – | unit tests |

No exception to O6, O7; no stop point of the unit's own. **O8:** C8, C9
(the byte in `options`), C7 (the record).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80800208_chtempleinternaldoor` (with `D_8080020C` as its second column) | initialised data | `TempleDoorsContent::internal_doors: Vec<InternalDoorRow>` (T2), by variant |
| the static `D_808003E8_chtemplelobbydoor` | initialised data the code writes | `TempleDoorsContent::boss_lobby_hint` (as `lobby_door.md` T2) |
| the first byte of the lobby door's data block 0 | game state | the top byte of `Door::options`; the view `FIRST_PERSON_HANDOVER` (T5) |
| the piece's two scripts; the two doors' loop scripts; the gate's three | initialised data | `TempleDoorsContent`, `KickballDoorsData`, `JadeSnakeGroveGateData` |
| the colosseum door's local word 1 | game state | `ColosseumDoor::open_height` (T11) |
| the gate leaves' +0x3C; behaviour bit 30 of the left leaf | game state | the actor's `partner` (Q-5-5); the bit by Q-5a1-5 (cleared once; no reader in the unit) |
| the rounds' flags and replay entries, the statues' numbers, texts, shots | code | `RoundDoor` and `StatueDoorParams` constants |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/temple.rs` (T1 to T15 there).

- **T2 `InternalDoorRow { model: u16 (+0), distance: f32 (+4) }`**, rows
  of 8 bytes; the row is found by `variant − FIRST_DOOR_VARIANT`;
  outside the table: panic (Q-5-9: the variant narrowed to the rows).
- **T4 `StatueDoorParams { statues: i32, shot: u8 }`**, a `const` per
  variant.
- **T5 `FIRST_PERSON_HANDOVER: DoorOptions`** (the bit 24): declared in
  `statue_doors`, documented at `DoorOptions` as "the top byte belongs
  to the member". The two stores write the whole byte (bits 31..25
  become 0); the test is "the byte equals 1".
- **T9 `RoundDoor { won: GameFlag, replay_entry: i32 }`** with
  `stadium_round(variant)` and `colosseum_round(variant) ->
  Option<RoundDoor>` (three literals each; `None` for another variant);
  **T10** the three states both kinds use; **T11 `ColosseumDoor {
  open_height: f32 }`** (+0x04). T9 and T10 live in
  `kickball_stadium_doors`; `colosseum_doors` uses them.
- **T14** the leaves' three states.
- Bundles T1, T3, T6, T8, T13.

Constants for the id spaces: `CollectibleCategory::JADE_STATUES` (5a-5's
home); `GameFlag`s: the temple's "seen" flag, Targitzan beaten, the
piece's, the six round flags, the gate's; `actor_ids::JADE_SNAKE_GROVE_GATE_LEFT_LEAF`,
`_RIGHT_LEAF`; 4c's `TransformationId::BANJO_KAZOOIE`, two
`InterruptId`s, the first-person move's `AbilityId`; `Message::SHOT`
(0x40; P1-03, was `HIT`), the "first-person view ended" message 0x77
as 4d S5's `FIRST_PERSON_RAISED` (P1-03), `MAP_LOADED` (0x49, P1-02),
`AFTER_LOOP_ALTERNATE` (4a group 2's second deferred message).

## 5. Functions (ids F…)

| Id | Original | Rust item (module) | Kind | Contract |
|---|---|---|---|---|
| F1–F4 | `func_8080000C`, `func_808000F8`, `func_80800138`, `func_80800178` of `chtempleinternaldoor` | `fn internal_door_first_update`, `…_update`, `…_on_message`, `…_set_model` (`internal_doors`), with `fn internal_door_row(world, actor) -> InternalDoorRow` | ported; the row's lookup is a helper | C1–C3 |
| F5, F6 | `func_8080000C`, `func_808000E8` of `chtemplebossdoor` | `fn statue_door_first_update`, `statue_door_on_message` (`statue_doors`) | ported | C4, C5 |
| F7–F12 | `func_8080000C`, `func_808000B4`, `func_808000BC`, `func_808000E4`, `func_80800134`, `func_80800248` of `chtemplelobbydoor` | `fn boss_lobby_door_first_update`, `…_on_remove`, `…_update`, `…_hint`, `…_introduce`, `…_on_message` with F12a `fn end_handover(world, actor, argument: i32) -> Option<i32>` | ported; F12a is the arm two paths reach (it answers the reply, or `None` when the byte is not 1) | C6–C10 |
| F13–F15 | `func_80800000`, `func_80800008`, `func_80800068` of `chtemplebrokendoorpiece` | `fn broken_piece_first_update`, `broken_piece_burst`, `broken_piece_on_message` (`broken_door_piece`) | ported | C10, C11 |
| F16, F17 | `func_80800000`, `func_808000FC` of `chstadiumdoors` | `fn stadium_door_first_update`, `stadium_door_update` (`kickball_stadium_doors`) | ported | C12, C13 |
| F18, F19 | `func_80800000`, `func_808000B8` of `chcolldoors` | `fn colosseum_door_first_update`, `colosseum_door_update` (`colosseum_doors`) | ported | C14, C15 |
| F20 | `func_80800000_chgate1doors` | `fn leaf_on_message` (`jade_snake_grove_gate`) | ported; one function in both descriptors | C16 |
| F21–F24 | `func_808000A4`, `func_80800128`, `func_808002B0`, `func_80800334` | `fn left_leaf_first_update`, `left_leaf_update`, `right_leaf_first_update`, `right_leaf_update` over `fn leaf_first_update(world, actor, open_yaw: f32, other: ActorId)` and `fn throw_debris(world, actor, yaw_offset: f32)` | ported; the two first updates are thin over the shared function (R-param); the updates are copies that differ and share the debris block | C17–C19 |
| F25–F32 | the eight getters (C20) | K2's pair per kind: `internal_door_`, `statue_door_`, `boss_lobby_door_`, `broken_piece_`, `stadium_door_`, `colosseum_door_`, `left_leaf_`, `right_leaf_` | ported | C20 |

32 originals: 32 ported. (The leaves are `left_leaf_` and `right_leaf_`:
Q-5a1-11, answered.)

Descriptor slots, from the C: internal doors, the boss lobby door: their
update and message hook (the lobby door also its empty remove hook);
statue doors: `door::update`, their message hook; the piece:
`do_nothing` as update, the standard handlers; the kickball doors:
update and first update only, no message hook; the leaves: their three
hooks and the standard handlers.

**Demand:** 4b: `ManagerWorld::current_level() -> LevelId` (on main;
`D_8012762C`: the three variants' doors compare it with one literal),
`map_entrance`. `CollectiblesWorld::collected_count` (on main;
`func_800D035C`). 4c:
`transformation_of`, `send_interrupt`, `PlayerWorld::set_input_frozen_of`
(on main: takes the player slot; the door passes the main
player), the hand-over to the first-person view (`func_800F49D4` with
`_bsfirstp_entrypoint_18` as the callee: one method by R-outside),
`LifecycleWorld::starting_transformation` (on main). 4b/4d:
`CutsceneWorld::say_later` (on main; `func_800C9CD0`). 4d: `explode`,
`CameraWorld::main_release_pod`, `main_enter_pod_with_node_camera`.
`SessionWorld::unlock_frontend_entry` (`_gcfrontend_entrypoint_9`;
formerly `unlock_replay_entry`; on main only in local service traits of
4d modules; PS-2 adds the shared method: provisional, D-W5-19). 4a: `kit::find`'s
entry point 0. 4d: `EffectsWorld::spawn_debris_column(base, DebrisColumn)`
(on main; `func_80109748`, the eight literals are a `DebrisColumn`). 4a: `facing_target`,
`turn_yaw_by`, `TerritoryFlags::set_kind_state` (on main; the direct store C12 to C15 use),
`defer_alternate_message`, `mark_marker_for_deletion`.

## 6. The cut

Six files: `targitzan_temple/{internal_doors, statue_doors,
broken_door_piece}.rs`, `kickball_stadium_doors.rs`,
`colosseum_doors.rs`, `jade_snake_grove_gate.rs`. No function over 60 lines of C.

## 7. Idioms

- **The kickball doors store the state number without
  `start_animation`** (a bit-field store in the C): `set_kind_state`,
  not the animation call (the oracle would see the animation's writes).
- **C5's `OPEN` arm** does not return after the dialog: the message goes
  on to the library, which opens the door; the door is deleted later by
  the deferred message.
- **C9's fall-through** from "another text ended" into the first-person
  arm is planned as a call of F12a from both places; when F12a answers
  `None` the library's hook runs.
- **C15's timer** is counted down with a plain subtraction and tested
  with "at most 0" before the frame's step, not with the step functions.
- **C16** switches both leaves on whatever their distance; a leaf that
  is already swinging or open is left alone.
- **The round of a variant** is a `match` with three arms and `None`;
  the stadium's and the colosseum's literals differ and stay in their
  modules.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `temple/bossdoor`, `temple/lobbydoor` | the **statue doors**, the **boss lobby door** (both in `statue_doors`, as mapped) |
| the lobby door's byte | `FIRST_PERSON_HANDOVER` |
| `stadiumdoors`, `colldoors` | a **round door** (`RoundDoor`); `ROUND_DOOR_*` |
| `gate1doors`' two kinds | the **Jade Snake Grove gate**'s **left** (0x128) and **right leaf** (0x129) (the author's names, Q-5a1-11: the gate to Jade Snake Grove, opened by the golem; left and right as seen from the main area, which lies at the larger x, taking the game's axes as right-handed with y up; a play test confirms the sides) |
| message 0x40, 0x59, 0x77 | `SHOT`, `AFTER_LOOP_ALTERNATE`, `FIRST_PERSON_RAISED` (4d S5's, P1-03) |
| `D_80800208` | the **internal doors' rows** |

## 9. For the specification and the adapter

- **Library members:** the door's block; for the boss lobby door the
  `options` word with its top byte 0, 1 and 2 before the call (2: the
  "equals 1" test fails; the stores make it 0 or 1).
- **Internal doors:** the table from the image (`TempleDoorsContent`);
  variants over the rows; the core's byte at the literal and beside it.
- **Statue doors:** `collected_count` at each variant's number and one
  below; arguments 0, 1, 2 of `OPEN`.
- **Kickball doors:** `ColosseumDoor` ↔ the float at actor +0x1C; the
  three variants and one other; `frame_delta` fixed for the bands of
  C15; the yaw around the tolerance of `facing_target` for C13.
- **Gate:** two actors with markers, each the other's partner; states
  1, 2, 3 for both; the flag both ways.
- **DEVIATIONS rows (Q-5a1-15):** C4 and C14 panic for a variant
  outside the placed ones (two for the boss door, three for the round
  doors), each with a unique message; the original reads an undefined
  local there.
- **Unit tests only:** the descriptors' slots; `stadium_round`,
  `colosseum_round` (three rounds, `None` beside them).

## 10. Considered and rejected

- **One `KickballDoor` kind with a per-world table** (the mapping's
  note): the two updates differ in motion, in when the replay entry is
  unlocked and in the timer's handling.
- **A field of its own for the lobby door's byte** (a state in the local
  block): the original keeps it in the door's block; R-block and the
  adapter's model of `Door` (O8).
- **`start_animation` for the kickball doors' state changes:** the
  original stores the bits only.
- **C14 doing nothing outside its three variants** (the planner's first
  choice): a panic instead, as for C4 (Q-5a1-15, W4_W5 §E2).
- **Moving the statue doors to the jade statues' module** (the mapping's
  open question): 5-0's cut keeps them here; the statues send the
  message.

## 11. Open questions

- **Q-5a1-15 ([D], O5).** Two first updates read an undefined local for
  a variant outside the kind's own (C4: the number of statues; C14: the
  flag's value). Recommended: narrow the domain to the placed variants
  (two and three); outside it the port does nothing (C14) or panics
  (C4), with a DEVIATIONS row each.
  **Answered (2026-11-16, W4_W5 §E and §E2):** the domain is narrowed to
  the placed variants (the evidence: the placement check of Q-5a1-14,
  `lobby_door.md`); outside it a panic in both cases (C4 and C14), each
  with a DEVIATIONS row and a unique message: the original reads an
  undefined local, which the port cannot reproduce (§9; the planner's
  "nothing" for C14 in §10).
- Q-5a1-5, Q-5a1-11, Q-5a1-12 apply; Q-5-5 (`partner`).

## 12. Checks

- [x] All 32 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: §9.
- [x] Tables: `internal_doors` by index (O14); scripts O14.
- [x] Closed sets, sentinels: the states; `Option<RoundDoor>`; T5 (O8).
- [x] No `&mut` output.
- [x] No duplicate type (grep for `Temple`, `RoundDoor`, `JadeSnakeGroveGate`,
      `Colosseum`).
- [x] No long function; no signature over seven parameters.
- [x] Repeated blocks: F12a, `leaf_first_update`, `throw_debris`.
- [x] Data as ROM content, no values; no bodies; ids.
- [x] The declarations compile (`src/temple.rs`).
- [ ] Not checked: the mapping's assembly review of
      `func_80800248_chtemplelobbydoor` describes the cutscene arm
      differently from the matching C (the C was planned); which message
      number 4a's `AFTER_LOOP_ALTERNATE` has (the arm of C5 is the
      message `func_80108BD4`'s queue sends).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, PS-0 (mapping), PS-2.
- **Placement test (D-W5-17).** This unit (the first user) writes the ROM placement test of Q-5a1-14/-15: a test in `bt-assets` (ignored without `BT_ROM`) over every map's set-up asset through `bt_assets::level::stream` and `world::spatial::cube_grid`'s readers, printing for the battery door, the temple's boss door and the round doors only the maps and variants found (counts, no bytes), plus a grep of the C for code spawns of the three ids. Run only through the gate. `lobby_door` uses the result.
- **Front-end unlock (D-W5-19).** `SessionWorld::unlock_frontend_entry` (PS-2), formerly `unlock_replay_entry`.
- **M5 (D-W5-19).** The packed play is PS-2's `play_packed_sound`.
- **Mapping (D-W5-31).** PS-0 renames `gate1_doors` to `jade_snake_grove_gate`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
