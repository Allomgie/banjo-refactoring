# Plan: bt_game::actors::player::party, the members and the swap (from core2/1ED2190.c, decomp dd255b2)

Progress note and the group's open questions: `party_roster.md`.

## 1. Summary

The party beside the roster: the members that are not played now (parked: the vector
`D_801354F0` of 0x3C-byte records), the places where Banjo and Kazooie were left, the party's
mode and three flag bytes, and the swap: a state machine (`D_80135520`) that hands control
between Banjo, Kazooie and the clockwork Kazooie, in this map or another, behind a screen
transition. `Party` (T12) is a field of `Players<W>`; its readers are `impl Party` (level 3),
everything that calls out is a world function (level 4).

## 2. Contract (C1…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800F88A0` (9 in TU), `func_800F8DA8` (many) | r members | – | none | – | none | any id | vector → `Vec` | – |
| C2 | `func_800F8914` (8EE4) | w a member | `player_position_of`, `rotation_of`, `_plcamera_entrypoint_14` (4b-3), F9214, `transformation_of`, `is_controlled`, `current_map`, entrance (`func_800EA090`), common bytes (A3354, A3360) | none | map: low halfword; entrance: low byte; bytes as they come | **map `as i16`, entrance `as u8`** | slots in use | – | +0x20 := 2 (O10) |
| C3 | `func_800F89BC`, `func_800F929C` (duplicates) | r mode | – | none | – | none | – | – | – |
| C4 | `func_800F89E4` | r left places, members | `vec3::copy` | **undefined local** for an id other than 0xA, 0xB: no panic (P1-22's exception for Q-4c1-7 (b)); the port takes the left place of the member the return to map chooses (Banjo's if `parked(BANJO)` is some, else Kazooie's: the game's own rule, core2/1E78BF0.c:582-586) and logs one unique line; the returned map is that member's (the one caller with such an id, ba/setup.c:222, ignores it, as in the original) | – | none | 0xA, 0xB from core2/1E78BF0.c:588; the set-up player's own transformation from ba/setup.c:222 (any id, split mode only holds the solo ids; the one path left: a Clockwork Kazooie swallowed by a sludge baddie in Grunty Industries, maps 0x100, 0x106, 0x10F) | – | – |
| C5 | `func_800F8A50`, `8B64`, `8B70`, `8B7C`, `8B88`, `9184` | bytes, yaw | – | none | the bytes as they are | none | – | – | – |
| C6 | `func_800F8A5C`, `8A80`, `8B0C`, `8B38` | r a member | `vec3::copy` | **read through NULL** without the member | – | none | parked ids | – | – |
| C7 | `func_800F8AA4` | r members | – | none | the transformation byte | none | – | – | – |
| C8 | `func_800F8B94` (73C4) | r members, left places, mode, F9 | per member of the current map: `spawn_player(0)`, `become_transformation`, `set_bytes_54`, `place`, `set_rotation`, `set_main`, `let_duo_rejoin`, `force_state(2)` for rest form 2, F12 for the controlled one | none | – | none | – | – | – |
| C9 | `func_800F8D50` (spawn, group 2), `func_800F8D80` | r member | `_plcamera_entrypoint_12` (4b-3) | **read through NULL** without the member | – | none | – | – | – |
| C10 | `func_800F8DD8`, `func_800F8E08` (game init) | all | 8DD8: F21 (reset), vector freed; 8E08: vector, bytes, `set_party_mode(1)`, places cleared, map 0, F22 | none | – | none | – | – | – |
| C11 | `func_800F8E78`, `8EBC`, `8EE4` | members | C1; 8EE4: C2 on the found or a new member | none | – | none | – | – | push order: appended (O10) |
| C12 | `func_800F8F3C` (1E78BF0) | r mode, places; w Banjo's and Kazooie's members | – | none | – | **left map `as i16`** | – | – | – |
| C13 | `func_800F9070` | w a member's +0x01 | C1 | **write through NULL** (+1) without the member | the argument's low byte | none | parked ids | – | – |
| C14 | `func_800F9098`, `90EC`, `90F8`, `9104`, `9110`, `9178` | places, bytes | 9098: `copy`, `current_map` | none | low bytes | none | 9098: 0xA, 0xB, (others: map only) | – | – |
| C15 | `func_800F911C` | w mode | `pause_air(0)` if the old mode is 3, store, `pause_air(1)` if the new is 3 | none | the mode as it comes | none | literals 1, 2, 3 and the data of 4c-3 | – | – |
| C16 | `func_800F9198` (84FC) | F9, FA, FC, FD | once per section: the three setters (0), FA := 1; then C20 | none | – | none | – | – | – |
| C17 | `func_800F91EC` | – | – | – | – | – | – | – | dropped |
| C18 | `func_800F9214`, `func_800F9240` | – | 9214: `in_first_person_family`; 9240: `player_position_of`, `vec3::set` | none | – | float adds, order as the original | slots in use | – | – |
| C19 | `func_800F92CC`, `9354`, `93C4` (9488) | – | `main_player`, `transformation_of`, `slot_of` | **undefined local**: the other id for a main that is not 0xA or 0xB | – | none | – | – | – |
| C20 | `func_800F9C6C`, `func_800F9488` and the swap's entry points | `swap`, hand-back bytes | §6 F23–F25 | as C19 | the hand-back slots: low bytes | none | states of T14 only | – | – |
| C21 | `func_800F9400`, `func_800F9444` | – | `start_listed_transition` (4b-1) with one of two entries | none | – | none | ids | – | – |

Distance band (C20, state 16): Banjo's and Kazooie's distance squared against 220² (48400):
specials at 48400 and the floats beside it (the original compares with `<`).

## 3. State (T…)

`D_801354F0` (vector) → `Party::members: Option<Vec<ParkedMember>>`; `D_801354F8`..`D_80135522`
→ the fields of T12 (game state, all start at zero). The vector's defragmentation (`func_800F91EC`)
is a mechanism the port drops (PORTING_GUIDE §6.6). The swap's state is game state.

## 4. Types (T…)

Declarations: `workers/p4c/g1/src/blocks.rs`.

- **T10 [fixed]** `ParkedMember`: 4c T31 with `unknown_02` replaced (L1): `rest: RestForm`
  (+0x02), `padding_03`, `camera: [Vec3; 2]` (+0x04, +0x10), `pushes_others` (+0x1C),
  `pushable` (+0x1D), `padding_1e`, `parked_mark` (+0x20: written 2, never read; O10),
  `entrance`, `map`, `position`, `rotation`. Q against 4c §4 T31 (the replacement): none, 4c
  left the bytes to group 1.
- **T11 [preferred]** `RestForm(u8)` with `PLAIN` (1), `RESTING` (2) [O2: a newtype; the respawn
  switch has no default].
- **T12 [fixed]** `Party` (fields with globals in the declaration). `flags_reset: bool` [O1:
  0 and 1 only, read as a test]; `member_died`, `death_handled`, `entered_where_left`: `u8`
  [O1: setters store their argument]; `hand_back_from`, `hand_back_to`: `i8` (the low bytes
  as stored; the porter takes the load's extension from the assembly).
- **T13 [fixed]** `PartyByte { MemberDied, DeathHandled, EnteredWhereLeft }` (4c's
  `{F9, DeathHandled, FD}` named; Q-4c-7 gave the names to group 1).
- **T14 [fixed]** `SwapState`, 20 variants [O2: only F23 and `func_800F9A44` store it, with
  literals of this TU]: `Reset` 0, `Idle` 1, `CoverHere` 2, `RevealHere` 3, `CoverAway` 4,
  `TravelAway` 5, `RevealAway` 6, `CoverToFollower` 7, `TravelToFollower` 8,
  `RevealFollower` 9, `ClockworkBack` 10, `HandBack` 11, `ClockworkEnds` 12, `CoverRegroup`
  13, `TravelRegroup` 14, `RevealRegroup` 15, `RegroupHere` 16, `RejoinHere` 17,
  `RegroupRequested` 18, `RejoinRequested` 19.
- **T15 [preferred]** `PartyMode::{TOGETHER, SWAPPING}` (1, 3; 2 is 4c's `SPLIT_UP`); 3 is (P).
- Catalogue entries: `ParkedMember` (`D_801354F0` element, 0x3C), `RestForm`, `Party`,
  `PartyByte`, `SwapState` (`D_80135520`).

## 5. Functions (F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800F88A0`, `func_800F8DA8` | `Party::parked(who)`; `member_is_parked` (`is_some`) | ported | C1 | fixed |
| F2 | `func_800F8914` | private `record_member(world, index, player)` | ported | C2 | preferred |
| F3 | `func_800F89BC` + `func_800F929C` | `Party::follower_transformation` (duplicates merged, both aliases) | ported | C3 | fixed |
| F4 | `func_800F89E4` | `Party::left_at(who) -> (Vec3, i32)`, for other ids the chosen member's left place with a log line (C4; O6: returned) | ported | C4 | fixed |
| F5 | `func_800F8A50`, `8B64`, `8B70`, `8B7C`, `8B88`, `9184` | `Party::left_yaw`, `byte(MemberDied)`, `byte(DeathHandled)`, `byte(EnteredWhereLeft)`, `mode`, `talk_allowed` | ported | C5 | fixed |
| F6 | `func_800F8A5C`, `8A80`, `8B0C`, `8B38` | `Party::parked_map`, `parked_entrance`, `parked_position`, `parked_rotation` (the last two: no caller in the game, decomp dd255b2) | ported | C6 | fixed |
| F7 | `func_800F8AA4` | `Party::controlled_member` | ported | C7 | fixed |
| F8 | `func_800F8B94` | `respawn_parked_members(world)` with private `respawn_member(world, index)` | ported | C8 | fixed |
| F9 | `func_800F8D50`, `func_800F8D80` | `restore_member_camera(world, player, who)`; private `restore_camera` | ported | C9 | fixed |
| F10 | `func_800F8DD8`, `func_800F8E08` | `free_party(world)`, `init_party(world)` | ported | C10 | fixed |
| F11 | `func_800F8E78`, `8EBC`, `8EE4` | `Party::unpark`; `unpark_player(world, player)`; `park_member(world, player)` | ported | C11 | fixed |
| F12 | `func_800F8F3C` | `Party::place_parked_pair` | ported | C12 | fixed |
| F13 | `func_800F9070` | `Party::set_controlled(who, u8)` (trait: `i32`, low byte) | ported | C13 | fixed |
| F14 | `func_800F9098`, `90EC`, `90F8`, `9104`, `9110`, `9178` | `leave_at(world, who, &point)` (+ `Party::set_left_at`), `Party::set_left_yaw`, `set_byte` ×3, `section_started` | ported | C14 | fixed |
| F15 | `func_800F911C` | `set_party_mode(world, mode)` | ported | C15 | fixed |
| F16 | `func_800F9198` | `update_party(world)` | ported | C16 | fixed |
| F17 | `func_800F91EC` | – | dropped (§6.6) | C17 | fixed |
| F18 | `func_800F9214`, `func_800F9240` | private `rest_form_of`; `place_beside(world, player) -> Vec3` (O6: returned) | ported | C18 | preferred |
| F19 | `func_800F92CC`, `9354`, `93C4` | private `main_pair`, `main_and_other`, `main_and_transformation` (O6: returned tuples; the other id is `Option`, unwrapped where used with a panic) | ported | C19 | preferred |
| F20 | `func_800F9400`, `func_800F9444` | private `reveal_screen(who)`, `cover_screen(who)` | ported | C21 | preferred |
| F21 | `func_800F9A24`, `func_800F9A44` | `reset_swap` (enters `Reset`), `restart_swap` (state := `Reset`, then enters `Idle`) | ported | C20 | fixed |
| F22 | `func_800F99E8`, `func_800F99FC` | `Party::swap_running`, `swap_at_end` | ported | C20 | fixed |
| F23 | `func_800F9488` | `enter_swap_state(world, state)` | ported, cut (§6) | C20 | fixed |
| F24 | `func_800F9C6C` | `poll_swap(world)` | ported | C20 | fixed |
| F25 | `func_800F9A6C`, `9AAC`, `9ADC`, `9AFC`, `9B54`, `9BA4`, `9BC4`, `9C38` | `start_swap`, `hand_back(from, to)`, `end_clockwork_kazooie`, `return_from_clockwork_kazooie`, `hand_back_from_clockwork_kazooie`, `leave_clockwork_kazooie_cutscene`, `request_regroup`, `request_rejoin` | ported | C20 | fixed |

Trait methods: `PartyWorld` (4c's and group 1's additions, `decl.rs`): `member_is_parked`,
`park_member`, `unpark_member`, `unpark_player`, `set_member_controlled`, `place_parked_pair`,
`parked_map`, `parked_entrance`, `controlled_member`, `left_at`, `follower_transformation`,
`member_died`, `set_entered_where_left`, `swap_running`, `init_party`, `free_party`,
`party_section_started`, `leave_at`, the eight of F25, `restore_member_camera`. 4c-3's demand
`set_party_mode(mode: PartyMode)` (machine.md) is F15, a world function; it gets the method
`PartyWorld::set_party_mode` if 4c-3 calls it through the trait (it is level 4).

## 6. The cut

- **Files:** `party/parked.rs` (F1–F14, F18: the records and the places), `party/swap.rs`
  (F15, F16, F19–F25: the mode and the swap).
- **F23, `func_800F9488` (165 lines):** `leave_swap_state(old)` (the exit actions of 3, 6, 9,
  15, only when the new state is `Idle`), the store, then one handler per family:
  `enter_swap_here` (2, 3), `enter_swap_away` (4, 5, 6), `enter_swap_to_follower` (7, 8, 9),
  `enter_swap_back` (10, 11), `enter_swap_regroup` (13–17). 0, 1, 12, 18, 19 have no entry
  action. The repeated "give control" block (`set_main_player`, `unpark_player`,
  `set_bytes_54(1, 1)`: states 3, 16, 17 and `func_800F9AFC`, in that order) is the helper
  `give_control(player)`; O7: same order at every site (10 and 11 differ: no unpark — they
  stay inline).
- **F8:** `respawn_member(index)` per member of the current map, the member read by index each
  time (a spawn does not change the vector).

## 7. Idioms

- C1, C7, C11: the first member with the id, in the vector's order; removal keeps the order
  (`Vec::remove`, the original's erase moves the tail).
- C20: `poll_swap` is a `match` on `SwapState`; `Reset`, `Idle` do nothing.

## 8. Names (N…)

N1 parked member (not "record"), left place, follower (`func_800F89BC`'s 0xB/1), swap, cover /
reveal (the screen transition's two halves), hand back (the clockwork Kazooie's end),
regroup / rejoin (Banjo and Kazooie together again), flags reset (`D_801354FA`).

## 9. For the specification and the adapter

- State: `D_801354F0` (a vector object: the adapter maps the records to `Vec` in order),
  `D_801354F8`..`D_80135522` bytes and words.
- O2 specials: `mode` 0..4; `swap` every T14 value; `rest` 1, 2; `controlled` 0, 1, 2, 0xFF.
- C20 state 16: the 220² band (§2); C15: old/new mode 3 and not 3.
- Stops: C6/C9/C13 (no member), C19 (main is Mumbo) are the panic cases, each with a unique
  message and a DEVIATIONS row marked as a glitch candidate (P1-22; the rows state the case
  check's finding: (c) C19 and (d) C6/C9/C13 not shown reachable, C only, not walked).
- C4 with another id (the clockwork Kazooie, 0x11, is the one left in play): no stop; the
  case expects the fallback of C4 (Banjo's
  left place with a parked Banjo entry, else Kazooie's). DEVIATIONS row (the wording of
  `CASE_CHECK_4C1_7B.md`): "set-up after a split return to map with a set-up player that is
  neither Banjo nor Kazooie: the original places it at stale stack contents (most likely near
  the map origin); the port places it at the chosen left place". The only path left is a
  Clockwork Kazooie swallowed by a sludge baddie in Grunty Industries (maps 0x100, 0x106,
  0x10F). The oracle's own output there is stale stack, so the case for another id checks the
  returned left place against the fallback, not against the oracle (a deviation case under
  that DEVIATIONS row).

## 10. Considered and rejected

- `bool` for `member_died`, `death_handled`, `entered_where_left`: the setters store their argument (O1).
- `HashMap` by transformation for the members: the original keeps order and duplicates are
  possible through `func_800F8EE4`'s append (none in practice, not shown) — `Vec`.
- One function per swap state as the entry: the original's single entry with a switch is
  what the callers and the poll call (§6.8); the handlers are private.

## 11. Open questions

Q-4c1-4 (mode 3's name), Q-4c1-7 (C4, C6, C9, C13, C19). Group's list in `party_roster.md`.

**Answered (2026-11-18, P1-22):** C6, C9, C13, C19 panic as planned (glitch candidates); C4
for another id takes the chosen member's left place with a DEVIATIONS row, no panic.
**Answered (2026-11-18, P2-78):** the provisional names stay (P).

## 12. Checks

- [x] All 57 functions read in full and listed once. [x] Stop points, wraps filled.
- [x] Threshold band named (C20). [x] O1/O2/O4/O6 cited. [x] Declarations compile, with
  aliases on all 56 ported originals (`impl Party`, `mod party_members`; the private
  `restore_camera` declared too).
- [ ] Not checked: the sign of the hand-back bytes' load (assembly); 4b-1's and 4b-3's final
  method names for the transition, the entrance and the camera snapshot.
