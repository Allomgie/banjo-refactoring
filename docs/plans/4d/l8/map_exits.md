# Plan: bt_game_core::world::transit::map_exits (from overlays/gc/sectionskip.c, decomp dd255b2)

Group L8, unit U7. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

A leaf of 4b-1's `transit` root (R-leaf). When a player touches a map
exit (4b-1's triggers) or Chuffy's train leaves (wave 5's `chuffy`), the
leaf decides whether the exit is taken. It refuses while the warp lock is
set, for another player's marker, while the player is busy and for
Kazooie alone in one party mode; then the exit's **condition** (a byte
of the exit node, 33 kinds) tests the transformation, abilities, flags
and counters, may change the map or the exit, may say a line and may
push the player back out of the exit's area; last come the replay and
multiplayer checks, the level check and a pending warp. A taken exit
warps through goto's `warp_from` (U6).

The push back moves the player's next step back along its velocity until
it leaves the exit's square or diamond area.

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_gcsectionskip` (C2) | – | bt_core `vec3::copy`, `equal`, `sqrtf` | none | – | none | a radius from the node (0 to 511) | O6: the point returned with the moved flag | – |
| C2 | `func_8080019C_gcsectionskip` (C3) | – | bt_core `geometry::lerp`; C1 | none | the shape as a float, truncated | none | – | O6 | – |
| C3 | `func_808002A0_gcsectionskip` (C4, C6) | r the node (`NodeProp`: position, `+0x06 >> 7` the radius, links bit 7 the diamond) | 4c `Player::next_position`, `Physics::velocity` (by slot), `EngineWorld::frame_time`; bt_core `scale_assign`, `subtract`, `short_to_float`; C2; 4c `move_to` | none | – | none | the node optional (none: nothing) | – | – |
| C4 | `func_80800374_gcsectionskip` (C6) | – | 4c `request_hurt_sound(player, 0)`; C3 | none | – | none | – | [D] no result | the reply of the remark |
| C5 | `_gcsectionskip_entrypoint_0` (no caller found; by its arguments a dialog-end callback) | – | 4b `clear_progress_flag(DIALOG_DAA_PENDING)` only when the second argument (the dialog) is 0xDAA | none | – | none | any dialog | [D] no result | the first and third arguments |
| C6 | `_gcsectionskip_entrypoint_1` (4b-1 triggers: `use_map_exit`; wave 5 `actors::npc::chuffy`, conditions 1 and 2 without node and marker) | r `Warps::lock` (goto F17), `MapExitTables`; w the warp (root), flags, the player | goto F2, F7; 4c `main_player`, `transformation_of`, `is_locked`, `input_frozen`, the api's `func_800F6CC8`, `in_state_6f` (`func_800F66F0`), `func_800F70BC`, `func_800F4BE4`, `party_mode`, `send_interrupt`, `send_interrupt_with_words`, `request_hurt_sound`, `has_transformation_in`, `ability_learned`; 4b progress flags and counters, `replace_progress_flag`, `store_progress_flag`; bt_core `chance(0.5)`; U5 `chuffy_cab_exit`, `chuffy_wagon_exit`; 4b-1 `current_map`, `current_level`, `warp_pending`; L7 `map_level`; session `in_replay_mode`, `in_multiplayer`; wave 5 `tannoy_remark`; C3, C4, C11, C12 | none | the marker's actor-index bits (`+0x1A >> 5`) compared with the main player's slot as numbers (R2); the condition as the byte; the four-bit counter as the table index | the exit `+ 1` in 32 bits | `condition` any byte (unnamed values pass); node and marker optional | node and marker as `Option`s (Q-4dL8-18) | – |
| C7 | `func_80800D3C_gcsectionskip` (C6) | – | 4c `main_player`, `transformation_of`; 4b-1 `current_map`; 4b `progress_flag` | none | – | none | – | O6: `None` for 0, the target as changed | – |
| C8 | `func_80800EF8_gcsectionskip` (C6) | – | 4b-4 `start_dialog_without_choice(text, 0, None, None, None, None, argument)` | none | the argument as a halfword | none | – | camera target `None` (Q-4dL8-19) | the dialog's result |

**Exceptions.** O6: C1, C2 return the point; C7 returns the changed
target or `None`; the conditions return their outcome (the original
writes map and exit through pointers). O7: the order of C6's steps, of
the refusals' line and push back (each condition's own order, §7) and of
the busy tests (`||` order) is the original's. O8: none.

**G rows:** none.

**Reproduced (R rows):**
- **R1** C1's diamond with the point on the centre: the sum of the
  offsets is 0 and the division gives infinities or NaN as the console's
  floats do (IEEE in the port); `equal` then decides the moved flag.
- **R2** C6's marker test compares the marker's actor-index bits with the
  main player's slot number; reproduced as numbers (the meaning of those
  bits for a player's marker is 4a's, Q-4dL8-18 (c)).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80801040_gcsectionskip` | initialised data | `MapExitTables::counter_exits` (T3), ROM content (R-1.10), a field of 4b-1's `Transit` (Q-4dL8-15) |

The leaf has no state of its own; it reads goto's lock.

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/map_exits.rs`:

- **T1 `ExitCondition(i32)`** [fixed newtype, O2; names preferred, §8]:
  the 33 tested values named; others pass.
- **T2 `ExitTarget { map: MapId, exit: i32 }`** [fixed]; also U5's
  results for conditions 1 and 2.
- **T3 `MapExitTables { counter_exits: [u8; 16] }`** [fixed; R-1.10].
- **T4 `ConditionOutcome`** [preferred, private]: `Pass { target,
  check_level }` or `Refused`.
- **Named literals** [preferred; REVIEW_CRITERIA §4.1, names after
  `maps.h` and `gameflags.h`, the header's `_UNK` flags by their use]:
  the maps of F9 and F11 (`CCL_CLOUD_CUCKOOLAND`, `CCL_MUMBO`,
  `CCL_MINGY_JONGO`, `SM_SPIRAL_MOUNTAIN`, `JV_JINJO_VILLAGE`,
  `IOH_WASTELAND`, `IOH_PINE_GROVE`, `CK_CAULDRON_KEEP`, `CK_QUIZ`,
  `CK_CAULDRON_KEEP_HAG_1`, `JV_ZOMBIE_THRONE`) as `MapId`; the flags
  (`CONDITION_3_OPEN`, `JRL_UFO_LEFT`, `CONDITION_8_COUNTER`,
  `JRL_DAVY_LOCKER_1`, `CONDITION_11_NEXT_EXIT`, `HAG_1_RETRY`,
  `HAG_1_DEFEATED`, `JINGALING_LIFE_SAPPED`, `TOWER_OF_TRAGEDY_FINISHED`,
  `CCL_SKULL_SET`, `CCL_SKULL_1`, `KLUNGO_1_DEFEATED` to `_3`,
  `CAULDRON_KEEP_REDIRECT`, `DIALOG_DAA_PENDING`) as `GameFlag`; the masks
  of conditions 22 and 23 as 4c's `TransformationMask`
  (`BANJO_KAZOOIE_FORMS` 0x601, `BANJO_KAZOOIE_OR_SUB` 0x801: the
  header's ALLOW bits, bit `id − 1`). §7's numbers are these.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_gcsectionskip` | `push_out` | ported (O6) | C1 | fixed |
| F2 | `func_8080019C_gcsectionskip` | `step_out` | ported (O6) | C2 | fixed |
| F3 | `func_808002A0_gcsectionskip` | `push_back` | ported | C3 | fixed |
| F4 | `func_80800374_gcsectionskip` | `refuse` | ported | C4 | fixed |
| F5 | `_gcsectionskip_entrypoint_0` | `clear_flag_after_dialog` | ported | C5 | fixed |
| F6 | `_gcsectionskip_entrypoint_1` | `use_map_exit` | ported, split into F7 to F10 (the case: one function of 270 lines; the parts are its steps) | C6 | fixed |
| F7 | – | `first_conditions` | helper (conditions 0 to 16 and 29) | C6 | preferred |
| F8 | – | `later_conditions` | helper (conditions 17 to 32 but 29) | C6 | preferred |
| F9 | – | `cloud_huts` | helper (condition 12) | C6 | preferred |
| F10 | – | `final_checks` | helper (the checks after the condition) | C6 | preferred |
| F11 | `func_80800D3C_gcsectionskip` | `redirect_by_progress` | ported (O6) | C7 | fixed |
| F12 | `func_80800EF8_gcsectionskip` | `exit_dialog` | ported | C8 | fixed |

Counts: 8 originals; planned 8, merged 0, split 1 (F6), deferred 0,
dropped 0; 4 helpers.

Forwarders (R-object): 4d F14's `use_map_exit` and 4b-1's
`TransitWorld::use_map_exit` forward to F6 (the signature of Q-4dL8-18).

## 6. The cut

File `world/transit/map_exits.rs`. F6 holds the steps before and after
the condition (about 40 lines); F7 and F8 match on the condition (each
under 80 lines), F9 the nested switch of condition 12, F10 the last checks.

## 7. Idioms

- **F6's steps.** (1) The warp lock set: 0. (2) The main player; a
  marker whose actor-index bits differ from the slot: 0. (3) The
  transformation. (4) goto's lagoon remap of the map. (5) Busy (locked,
  input frozen, `func_800F6CC8`, state 0x6F, the main player's state of
  class 0xE, tested in this order): push back, 0. (6) Party mode 3 and
  Kazooie: the interrupt 0x88 to the player, 0. (7) The condition
  (F7, F8). (8) F10. (9) goto's `warp_from(node, map, exit)`, 1.
- **"Refuse"** is F4 (the remark 0, then the push back); **"push back"**
  F3 alone; **"remark n"** `request_hurt_sound(player, n)`; **"line n,
  a"** F12. A refusal returns 0 after its actions.
- **The conditions.** 0: the current state has the trait 0x20000: refuse.
  1, 2: U5's cab or wagon exit gives the target, none: 0 (2 skips the
  level check). 3: flag 0xB2 clear: 0. 4: not Banjo-Kazooie: refuse. 29:
  not Banjo-Kazooie: push back, remark 0x1228, 0. 5: not Kazooie:
  refuse. 6: not Banjo: refuse (skips the level check). 7: flag 0xB6
  set: 0. 8: the three-bit counter 0xA34 non-zero: 0. 14: the exit from
  the table by the four-bit counter 0x3A4, then as 10. 10, 15: pass. 11:
  flag 0x327 set: the next exit. 12: F9. 13: F11, none: refuse. 9: not
  Banjo-Kazooie: push back, 0; ability 0x1B not learned: push back, line
  0x10FB (0x22), 0. 16: neither Banjo-Kazooie nor Stony: refuse (skips
  the level check). 17: not the sub: line 0x1219 (0x22), 0. 18: Banjo:
  line 0x1545, Kazooie: line 0x1544 (0xCB), 0. 19: not Stony: line 0xF56
  (0xCB), push back, 0. 20: not Banjo-Kazooie: push back, line 0x1221;
  ability 0x15 not learned: push back, line 0x1227; ability 0x2E: push
  back, line 0x122A (each 0x22, then 0); flag 0x44 set and 0x43 clear:
  the target becomes map 0x19A, exit 1. 21: flag 0x360: map 0x19B. 22:
  not in the mask 0x601: line 0x1211 (0x6F), push back, 0. 23: not in
  the mask 0x801: line 0x1223, push back, 0; ability 0x1F or 0x2D not
  learned: line 0x1226, push back, 0 (0x6F). 24: the clockwork: refuse.
  25: the clockwork: refuse; else the interrupt 0x95 with the current map
  and 2 to the main player. 26: as 25, then the interrupt 0x96. 27: the
  clockwork: refuse; not Banjo-Kazooie: remark 0x1224 and, if it was
  taken, the tannoy's remark (wave 5), push back, 0; ability 0x2D not
  learned: the same with 0x122B. 28: Stony: refuse, then push back again,
  0. 30: Mumbo: remark 0x1215, push back, 0. 31: flags 0x360 and 0x3B
  both clear: remark 0x1566, push back, 0. 32: ability 0x2F not learned:
  remark 0x122C, push back, 0. Any other value: pass.
- **The cloud huts (F9).** Unless `replace_progress_flag(0x409, 1)`
  returns non-zero, the flag 0x40A is stored as 0 when `chance(0.5)`, else
  1. Then by the current map: in 0x136 the target map 0x13E becomes 0x13F
  and 0x13F becomes 0x13E while 0x40A is clear, any other target map
  refuses silently (0); in 0x13E the exit becomes 9 and in 0x13F 0x16
  while 0x40A is clear; elsewhere the target stays.
- **The redirect (F11).** Not Banjo-Kazooie: `None`. By the current map
  (0xAF, 0x142, 0x15A, 0x154, 0x15D, 0x15F) and the flags 0x318, 0x319,
  0x31A (0x441 for the exit of 0x15D): the map and exit change as the
  original's six cases; other maps keep the target.
- **F10.** Replay or multiplayer: push back, 0. With the level check and
  not Banjo-Kazooie: the current level against the target map's level;
  different, or both in level 0x1A unless the player is Mumbo: refuse.
  A pending warp: 0 (no push back).
- **The push back (F3).** Radius: the node's halfword +0x06 shifted
  right by 7; diamond: the links' bit 7. The start is the player's next
  position; the target that position minus the velocity times the frame
  time. F2 tries the quarters from the start (0, 1/4, 2/4, 3/4) towards
  the target; each point F1 still has to move replaces the result; the
  first it does not move ends the steps. The player's next move leads to
  the result (`move_to`).
- **F1.** Square: the offset to the far edge on each axis (minus the
  width when beyond the radius); the axis with the smaller absolute
  offset moves. Diamond: the offset from the centre scaled to `2r/√2`
  divided by the sum of the absolute offsets. Moved: the point differs
  from the start (`equal`).

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | the node's byte +0x0B | `ExitCondition` (4b-1's `exit_condition`); constants as in `src/map_exits.rs` [preferred] |
| N2 | `D_80801040` | `MapExitTables::counter_exits` |
| N3 | `func_80800000`, `8080019C`, `808002A0`, `80800374` | `push_out`, `step_out`, `push_back`, `refuse` |
| N4 | `func_80800D3C`, `80800EF8`, `_entrypoint_0` | `redirect_by_progress`, `exit_dialog`, `clear_flag_after_dialog` |

## 9. For the specification and the adapter

- **Cases:** every condition with each of its branches (the
  transformations, abilities and flags as stubs' answers); unnamed
  conditions; the lock; a marker of the main player and of another; each
  busy test; party mode 3 with Kazooie and another; replay and
  multiplayer; the level check with the levels equal, different, 0x1A
  with Mumbo and without; a pending warp; the chance both ways with the
  flag 0x409 set and clear; node and marker absent (conditions 1, 2).
- **F1, F2:** points inside and outside the square and the diamond, on
  the centre (R1), on an edge; velocities zero and large; radius 0.
- **ROM content:** `counter_exits` from the build's data.
- **Stubs and allowed callees:** the player's, the session's, the
  progress', the dialog's and U5's calls are stubs; goto's F2, F7, F17
  run (same unit family) or are stubs with the lock as state; bt_core's
  math runs (allowed).

## 10. Considered and rejected

- **One `TransitUpcalls` trait for the wave-5 up-calls** (the planner's
  first form): rejected by P1-16 (Q-4dL8-16): R-up puts each on its
  callee module's trait.
- **One enum of 33 variants with data:** the byte comes from the ROM's
  nodes and unnamed values pass; a newtype with constants keeps the raw
  value (O2).
- **A table of condition rules:** the conditions differ in order of
  actions (line before or after the push back, two push backs in 28); a
  `match` keeps each as written.
- **Returning `bool` from `use_map_exit`:** the callers ignore the
  result, but the interface's `i32` is kept (no reason to change it).
- **The mapping's `rust_notes`: `enum ExitCondition` and arms returning
  `Allow(target, entrance)` or `Deny { text, push_back }`:** the enum is
  the first rejection above; a `Deny` with data cannot hold the refusals'
  differing orders (line before or after the push back, the tannoy's
  remark only when the first was taken, condition 28's two push backs),
  so the arms act and return `Refused` (T4).
- **The mapping's "generated `MapId`/`GameFlag` enums":** the crates have
  the newtypes `MapId` (4a g2) and `GameFlag` (4b); the leaf uses them
  with named constants (§4).

## 11. Open questions (ids Q)

- **Q-4dL8-18 (against the interface F14 and 4b-1 Q-4b1-12).** (a)
  `use_map_exit(node: Option<NodePropRef>, map: MapId, exit: i32,
  condition: ExitCondition, marker: Option<MarkerId>) -> i32`: wave 5's
  Chuffy calls it with neither node nor marker (conditions 1 and 2); the
  interface has a non-optional node and `Option<ActorIndex>`, 4b-1 a
  non-optional `MarkerId`. (b) `condition` as `ExitCondition` (T1), the
  byte 4b-1 names `exit_condition`. (c) For 4a: what the actor-index
  bits of a player's marker hold (R2).
  **Answered (2026-11-18, P2-115):** accepted: `use_map_exit` with an optional node and marker and `condition: ExitCondition`, in line with §E's answer to Q-4b1-12; part (c) goes to 4a.
- **Q-4dL8-19 (against 4b-4 `DialogWorld` and 4a's talk kit).**
  `start_dialog_without_choice` and `start_dialog` take `camera_target:
  &Vec3`; the map exits (and U5's Chuffy controls through 4a's
  `talk::start_dialog`) pass none, which the dialog's start tests.
  Proposed `camera_target: Option<&Vec3>` in both.
  **Answered (2026-11-18, P2-57):** `camera_target: Option<&Vec3>` in both; the original tests it for null (O4).
- **Q-4dL8-16 (up-calls, continued).** `_chmrtannoy_entrypoint_0`
  (`environments::grunty_industries::tannoy`): R-up on the tannoy's own
  environment trait, `TannoyWorld::tannoy_remark(&mut self)` (the
  trait's name (P) until wave 5 names it).
  **Answered (2026-11-18, P1-16):** one trait per callee module: the tannoy gets its own environment trait; no `TransitUpcalls` (§10).
- **Q-4dL8-20 (names for 4c; narrowed).** The values C6 uses raw until
  4c names them: `PartyMode(3)`, the interrupts 0x88, 0x95, 0x96, the
  abilities 0x15, 0x1B, 0x1F, 0x2D, 0x2E, 0x2F, the state 0x6F, the state
  class 0xE, the trait 0x20000. The transformation masks are no longer
  raw: 4c's `TransformationMask` with this leaf's two constants (§4);
  4c may prefer to own them beside its ALLOW bits. 4c's by-slot names
  are used for the busy tests: `func_800F66F0` is `in_state_6f`;
  `func_800F6CC8`, `func_800F70BC`, `func_800F4BE4` have none yet.
  **Answered (2026-11-18, P4-08):** 4c adds them under the proposed names, derived by 4c §5.1 (the party mode, interrupts and abilities L8 uses raw).
- Shared: Q-4dL8-15 (`MapExitTables`); Q-4dL8-26 (b) (the mapping's
  "set" for F5 is a clear).
- **The mapping entry (`gc/sectionskip.c`), answered here:** F5 clears
  (not sets) the flag 0x6C9, and only for dialog 0xDAA; no caller in the
  sources or data (a dialog-end callback by its arguments, §12). The
  conditions 10, 14, 15 and 24 to 28 are ported by their code; which
  exits use them is ROM data (§12). `D_80801040` is T3, ROM content.

## 12. Checks

- [x] The C of all 8 functions read in full; each appears once in §5.
- [x] Contract complete; R1, R2 named; no G row.
- [x] Thresholds: the level and form tests, the counter's range, the radius in §9.
- [x] Pointers into tables: the counter index is four bits (in range).
- [x] Flags and closed sets: `ExitCondition` (open: unnamed values pass).
- [x] No `&mut` output (O6 in F1, F2, F11, the conditions).
- [x] O9: no stop inside a store sequence.
- [x] No duplicate type (`ExitCondition`, `ExitTarget`, `MapExitTables` grepped).
- [x] No function over 80 lines (F6 split).
- [x] No placeholder name.
- [x] Initialised data: one table, ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/map_exits.rs`, `MapExitCalls` in `src/iface4d.rs`).
- [x] No raw map, flag or mask where `MapId`, `GameFlag`,
      `TransformationMask` exist (grepped `types.toml` and the crates).
- [ ] Not checked: who calls `_gcsectionskip_entrypoint_0` (no caller in
      the decomp's sources or data); R2 against the markers of players;
      which exits carry the conditions 10, 14, 15, 24 to 28 (ROM data).
