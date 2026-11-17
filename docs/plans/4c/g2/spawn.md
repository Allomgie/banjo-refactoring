# Plan: `actors::player::lifecycle::spawn` and `lifecycle::attach` (from `overlays/ba/setup.c` (15) and `overlays/ba/attach.c` (7); decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

**spawn**: a player entering a map. It picks the transformation (forced
forms on some maps, the first person carried over), finds the entrance's
marker (or a multiplayer spawn point), places and turns the player, and
starts its first state from what was handed over; a pair that was split
up, a running swap or a cutscene settle the spawn their own way; a few
entrances get fixes. A player arriving at an entrance prop walks to it,
and a hook (`arrive`) starts its state at the end of the walk.

**attach**: a player's link to an actor that drives it (an id and an
event hook): set, cleared, and events forwarded.

Shape: free functions over the world; `PlayerAttach<W>` methods; the
walk's end is a hook (`fn(&mut W, i32, i32)`) handed to the drone.

## 2. Contract (ids C…)

No stop point except S8 (the hook called without a test). No wrap. No
random draw.

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| S1 | `basetup_entrypoint_2` (the lifecycle's `enter_map`) | the spawn word -1; the yaw | the transformation (K&R: the player passes through) = 4 or `level_flag(1)` → `set_active(0)`, return; S2 settled → return; else the entrance, S11 (the marker), S12 (the prop) when there is a marker, else the spawn point (`_sudeathmatch_entrypoint_0`; none → `set_active(0)`, return); S13; the first person (9): shoes off (`_bashoes_entrypoint_6(player, 1)`), trainers' time 0, then the hand-over's transformation (a prop and no first-person mark) or `set_first_person_by_interrupt(level == 0x1B)`; `set_transformation`, 4c-5's `reload_model`, `set_active(0)`, the marker's place and yaw, `set_active(1)`, the spawn word; arrival `TURNED`: the clockwork switch (`map_has(8)` and ability 0x15 → `set_arrival(1)`) or the yaw turned by 180; yaw ideal and applied; with a prop: the walk's factor (`map_has(4)`: the prop's value × 0.1), the prop's place, S9, `place(prop point)`, S4, the drone's three calls (reset the walk, the hook S10 with the slot, walk to the point with the factor); else `place(point)`, S4 | O7 throughout; the spawn word is stored after `set_active(1)` | no marker with and without a spawn point; prop and no prop; each forced map; arrival 2 with and without the switch |
| S2 | `func_80800534_basetup` (S1) | – | cutscene or the director → S3, true; not controlled → S3, then (no swap at its end, none running, party byte FD, apart) the camera's turn to the left yaw, true; swap at its end → Banjo (0xA) gets S4, true; a swap running → S3, true; party byte FD and apart → the left place (`left_at`), `place`, the left yaw set and applied, the camera turned, S3, true; a ride actor handed over → S3, true; else false | the place is a local `Vec3` (the C addresses it below another local) | each branch |
| S3 | `func_80800394_basetup` | – | swapping (party mode 3), controlled, transformation, state; state 0 → S4 (both branches); not controlled: the main player is the clockwork Kazooie (`has_transformation_in(main, 0x10000)`) → apart and Banjo: control lock 2, else the drone's state (`badrone_entrypoint_29`, group 3); not clockwork: swapping → state 0xED, else lock 2; then a parked member of the transformation → 4c-1's `restore_member_camera(slot, transformation)`; controlled: Kazooie while swapping, the golden goliath or the clockwork Kazooie → `set_main_player(slot)` | – | each branch |
| S4 | `func_808002D4_basetup` | – | state timer 2 := boots' time, 3 := trainers' time; a ride actor → `form_data`'s state (`badata_entrypoint_33`); Mumbo casting → state 0x11E; else S5, then `badata_entrypoint_35`'s state; then S6 | – | each branch |
| S5 | `func_80800008_basetup` | – | the map and the entrance; outside a cutscene, at map 0x13A entrance 0xE or map 0x136 entrance 0x1B with the game flag 0x327: 4c-4's water reset (`func_800A0FF0`) | **D**: `int` without `return` (no reader) | the two entrances, flag on and off |
| S6 | `func_80800080_basetup` | – | the shoes' mode, the medium class; under water (class ≠ 0): Banjo-Kazooie in shoes 2 to 5 → shoes off (1); Kazooie in 3 to 5 → shoes 2 | – | each pair |
| S7 | `func_80800140_basetup` (S9) | the point (y lowered by 1000, then the hit) | a copy (`func_800EE7F8`), the ray (`cast_ray`, mask 0x420025) | the ray writes the point | – |
| S8 | `baattach_entrypoint_6` (S8's callers: `_3`, `chstonehead`) | – | the hook with (id, event, a, b) when the id is not 0 | **stop**: the hook is called without a test; `None` with an id set panics (unreachable: `_2` stores both) | id 0 and not 0 |
| S9 | `func_80800194_basetup` (S1) | both points | outside a cutscene, at map 0x112 entrance 0xF or 0x116 entrance 2, the small T-rex (0x12): S7 on both | **D**: `int` without `return` (no reader) | – |
| S10 | `basetup_entrypoint_1` (the drone's arrival hook) | – | the player of the slot; the state of `form_data` (`badata_entrypoint_35`); `map_has(8)`; the hand-over's transformation: 1 with the flag and ability 0x15 → 0xC8; 9 → 0xCB with the flag, else 0xC9; `set_first_person_by_interrupt(0)`; the state | the first argument is unused | each case |
| S11 | `func_808006F0_basetup` | – | the marker kind (`_gemarkersDll_entrypoint_1`), the search (`_gccubesearch_entrypoint_14(kind, 0)`) | **D**: `int` without `return`; hands the search's v0 through (assembly checked); the entrance argument is unused | – |
| S12 | `func_8080071C_basetup` | – | `in_special_sequence` → none; else the search for 0x52, plus the entrance when it is 1 to 0x28 | – | entrance 0, 1, 0x28, 0x29 |
| S13 | `func_80800778_basetup` | – | the hand-over's transformation; 9 on map 0x116 → 1 and the first-person mark 0; 1 with `map_has(8)` and ability 0x15 → 9; `map_has(0x40)`: by the map 0x182 → 0xC, 0x188 → 6, else 9, stored in the hand-over | – | each case |
| A1 | `baattach_entrypoint_1` | `id` | – | – | – |
| A2 | `baattach_entrypoint_2` (api `func_800F4950`) | `id`, `on_event` | – | returns 1 (O13: no result) | – |
| A3 | `baattach_entrypoint_3` (the free step) | – | S8 with event 3, 0, 0 | – | – |
| A4 | `baattach_entrypoint_4` (the init step), `_5` (api `func_800F4F98`) | `id := 0` (`_5` only when not 0; the argument unused) | – | the hook is left | – |

Exceptions: none to O6 (no output pointer survives: S7 returns the point;
S11, S12 return `Option<PropRef>`). O7: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0x100 (4 bytes) | game state (written -1, no reader) | `SpawnState { word }` (T1) |
| block +0x08 (`BaAttach`, 8 bytes) | game state | `PlayerAttach<W>` (T2, interface) |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/spawn.rs`.

- **T1 [fixed]** `SpawnState { word: i32 }`: the spawn's store is O7; no
  reader (the field stays: it is block state the adapter compares).
- **T2 [fixed]** `PlayerAttach<W> { id: i32, on_event: Option<fn(&mut W,
  i32, i32, i32, i32)> }` (interface §3.2) [O4: the hook]. `id` [O1: the
  callers' actor ids].
- **T3 [fixed]** `ATTACH_EVENT_RELEASE` = 3.
- **T4 [preferred]** `SpawnBounds`. `PropRef` is a stand-in for 4a's prop
  handle; the porter uses the framework's.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `basetup_entrypoint_2` | `enter_map(world, player)` (LifecycleWorld::enter_map) | ported | S1 | fixed |
| F2 | `func_80800534_basetup` | `spawn_settled(world, player) -> bool` | ported | S2 | fixed |
| F3 | `func_80800394_basetup` | `finish_spawn(world, player)` | ported | S3 | fixed |
| F4 | `func_808002D4_basetup` | `start_state(world, player)` | ported | S4 | fixed |
| F5 | `func_80800008_basetup` | `fix_cloud_cuckooland(world, player)` | ported | S5 | fixed |
| F6 | `func_80800080_basetup` | `take_off_shoes_in_water(world, player)` | ported | S6 | fixed |
| F7 | `func_80800140_basetup` | `drop_to_floor(world, point)` | ported | S7 | fixed |
| F8 | `func_80800194_basetup` | `fix_small_trex(world, player, a, b)` | ported | S9 | fixed |
| F9 | `basetup_entrypoint_1` | `arrive(world, unused, slot)` | ported (a hook) | S10 | fixed |
| F10 | `func_808006F0_basetup` | `find_entrance_marker(world) -> Option<PropRef>` | ported | S11 | fixed |
| F11 | `func_8080071C_basetup` | `find_entrance_prop(world, entrance) -> Option<PropRef>` | ported | S12 | fixed |
| F12 | `func_80800778_basetup` | `choose_transformation(world, player) -> TransformationId` | ported | S13 | fixed |
| F13 | `basetup_entrypoint_3`, `_4` | the steps `SpawnFree`, `SpawnInit` with empty bodies | ported (empty; the lists call them) | – | fixed |
| F14 | `basetup_entrypoint_0`, `baattach_entrypoint_0` | – | dropped: block sizes (D-20) | – | fixed |
| F15 | `baattach_entrypoint_1`, `_2`, `_4`, `_5` | `PlayerAttach::{is_attached, attach, clear, detach}` | ported | A1, A2, A4 | fixed |
| F16 | `baattach_entrypoint_3` | `release_attach(world, player)` | ported | A3 | fixed |
| F17 | `baattach_entrypoint_6` | `send_attach_event(world, player, event, a, b)` | ported | S8 | fixed |

Setup 15 (F1–F12 = 12, F13 = 2, F14 = 1) + attach 7 (F14 = 1, F15 = 4,
F16, F17) = 22.

## 6. The cut

Files `lifecycle/spawn.rs` and `lifecycle/attach.rs`. F1 (79 lines) has
its helpers already in the original (F2 to F12); one more, preferred:
`place_at_entrance_prop(world, player, prop, point)` for the prop branch.

## 7. Idioms

- S2: the original passes a pointer 8 bytes below a local as the output
  of `left_at` and to `place`; it is one `Vec3` local (the interface's
  `Party::left_at` returns it, with the map, which this caller drops).
- S1: `func_800A3274()` is called without the player; the player is still
  in a0 (K&R). The yaw comes from the marker, or from the spawn point when
  there is no marker; one of the two always sets it before it is read.
- S10 is called by the drone at the walk's end with (unused, slot).

## 8. Names (ids N…)

- **N1** `enter_map`, `spawn_settled`, `finish_spawn`, `start_state`,
  `arrive` (the walk's end), `choose_transformation`, `drop_to_floor`,
  `fix_cloud_cuckooland`, `fix_small_trex`, `take_off_shoes_in_water`.
- **N2** attach: `attach` (4c-1 proposed `detach_player` for `_2`; `_2`
  links, `_5` unlinks: `detach`), `clear` (the init's), `release_attach`
  (event 3), `send_attach_event`.

## 9. For the specification and the adapter

- S1: the cases of §2 one by one; the maps 0x116, 0x182, 0x188, another;
  the entrances 0, 1, 0x28, 0x29; level 0x1B and another.
- S2, S3: each branch with the stubs' answers fixed per case (party mode,
  swap state, controlled).
- S8: id 0; id set with a hook (the hook stub logs its four arguments,
  I19 `callback = true`).
- Adapter: the hook S10 is a function address in the original (the drone
  stores it); the stub at the address is logged (VERIFICATION I19).

## 10. Considered and rejected

- Folding S2's and S3's branches into a match on a computed "spawn kind":
  the tests call stubs in a fixed order.
- `PlayerAttach` as `Option<(i32, fn)>`: the id and the hook are cleared
  separately (`_4`, `_5` leave the hook).

## 11. Open questions (ids Q…)

- Q-4c2-12: names N1, N2 (P: `detach` against 4c-1's proposal).
- Demand on 4c-1: `func_800F8D50` (`restore_member_camera`) as
  `party_members.md` F9 with `(world, player, who)`; planned against it.

## 12. Checks

- [x] C read in full; the 22 functions appear once.
- [x] Stop points (S8), wraps filled.
- [x] O4, O6, O13 cited.
- [x] No duplicate type (`PropRef` is a stand-in only).
- [x] Declarations compile.
- [ ] Not checked: the drone's hook form (`Drone::set_on_arrival`, 4c-3);
  planned as a `fn(&mut W, i32, i32)`.
