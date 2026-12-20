# Plan: `actors::npc::unga_bungas`, `::unga_bungas::door_guard` (from `ch/nastycavemen.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 2 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

The Unga Bungas (the nasty cavemen). The **sleeper** (kind 0x1DA,
`entrypoint_0`) sleeps in his cave; a player who wakes
him (C6's test) is shouted at and thrown out to a map chosen by the
entrance the player came in by (C4, C5); in the cutscene 0x34 he wakes,
walks off on a path and is gone. Before that he hides the relic (0x1D9)
at node prop 0x1C0 unless flag 0x5A ("relic returned") is set. The
**door guard** (0x1DB, `entrypoint_1`) talks to the player at a door
and steps aside after flag 0x184. 18 functions: `unga_bungas` 13,
`door_guard` 5.

## 2. Contract (ids C)

The sleeper's local block is `SleeperLocal` (T1, the relic's spawn
point); his data block 0 is `SleeperWalk` (T2, four vectors). The door
guard's data block 1 is the expression.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chnastycavemen_entrypoint_0`, `_1` | – | – | descriptors | – | registry rows | – |
| C2 | `8080000C` | – | `main_player_has_transformation_in(0x10000)` and `slot_of(1)` = −1 and `slot_of(0xB)` = −1 (short-circuit) | – | – | – | – |
| C3 | `80800060` | – | `held_item()` = 0x1D9 or `item_count(main, 0x1D9)` ≠ 0 | – | – | – | – |
| C4 | `808000AC` | – | entrance 2 → (0x112, 5); 5 → (0x112, 0xD); 1 and others → (0xC5, 3); the C writes two out-words and returns 1 (O6: the pair; the constant result dropped, its one caller ignores it) | O6 | maps `MT_TREASURE_CHAMBER`, `TDL_TERRYDACTYLAND` (`maps.h`) | – | – |
| C5 | `8080010C` (throw out) | T3 | C3 → `func_800900D0(0x1D9)` (4c, provisional `take_item`); main transformation 0xA, 0xB → `main_player_interrupt(0x97)`; 0x11 → nothing; others → `warp_to(C4(entered_by))`; → true | the unused argument (the actor) dropped [D] | – | – | – |
| C6 | `80800194` (wakes for) | – | the five queries **in this order**: not `has_transformation_in(p, 0x10000)`, `func_800F651C(p)`, `is_stable(p)`, `func_800F72DC(p)`, `func_800F56AC(p)` = 0x10; then `is_noticeable(p)` and the rest (`&&`, `||` as the C) | the unused first argument dropped | – | – | – |
| C7 | `80800268` (set state) | state, block 0, `kind_latch` | state unchanged → nothing. **2** cutscene → `start_node_camera(own, None, 5, 0x2830)`, else `(own, None, 1, 0x30)`. **4** `play_one_shot`; `say(0x17EE, 8, position, 0x96)`. **3** `say(transformation 0xB ? 0x1805 : C3 ? 0x17DB : 0x17DA, 0x6C, …)`. **5** start := position, rotation; walk := start. **6** `kind_latch` := true. Then `play_animation(state)` | K&R | – | – | – |
| C8 | `808003FC` (walk off) | block 0 | position, rotation := walk; `set_snap_to_floor`; `play_footsteps(None)`; the standard path step (`func_80105834`); walk := position, rotation; position, rotation := start; `at_path_end` → C7(6, true), `end_cutscene` | – | – | – | – |
| C9 | `808004C4` (pose the walking body) | block 0 | state < 5 or the marker has no bone matrices (+0x10) → nothing; overrides := `bone_overrides_of(marker, 6)`; bone 3: translation (walk − position) × 0.1, rotation the three `angle_diff(walk rotation, rotation)`; bones 0x56 and 0x5A: fixed translations and rotations (code literals) | the overrides `Option` unwrapped: the bone-matrix test makes `None` unreachable (§9) | – | – | – |
| C10 | `8080067C` (update) | state, behaviour bits 29, 30, latch, position | cutscene := `cutscene_runs(0x34)`; state ≠ 6 → `set_talk_cylinder(position, 150, 0, 100)`, floor flag 0x08000000 → `offers_item(position, −1, 0x1D9, own)` (result unused). **1** two one-shots at 0.6, 0.05; C6(main) → one-shot, C7(2, false). **2** one-shot at 0.01; stopped → C7(cutscene ? 4 : 3, cutscene). **3** one-shot at any mark; bits 30 and 29 → C5 false → `release_pod_camera` (dead: C5 is always true; kept); both bits cleared. **4** one-shot at any; `has_passed(0.0367)` → latch; stopped → C7(5, cutscene). **5** C8. **6** y := −5000. Then C9; shadow: state 5 → `place_shadow(walk position, 1)`, other states but 6 → at the position | `offers_item`'s receiver is the address of the caller's actor variable (as 5c-2's Q-5c2-7): the own marker (P2-28) [D] | – | – | – |
| C11 | `80800968` (note the entrance) | T3 | e := `map_entrance()`; T3 = 0 or (e ≠ 0 and not in form 0x10000) → T3 := e | the `s16` of 4d's block: `Content::npc` state T3 (P2-05, Q-5c3-4) | – | – | – |
| C12 | `808009BC` (message) | local, flags | `ACTIVATED`: cutscene := `cutscene_runs(0x34)`; C11; `set_path_speed(440)`; `set_shadow_at_spawn(true)`; no cutscene → flag 0x5A → `mark_marker_for_deletion(own)`; else relic not held → prop := `first_prop_with_id_near(0x1C0, position)`, relic point := `prop_position(prop)`, `defer_spawn(0x1D9, relic point, prop yaw, 0)` (the yaw is the prop's word +0xC bits 31..23 as a float: 4a g2's `prop_yaw`); cutscene → C7(2, cutscene). `SHOT_END` → behaviour bit 29 := true, → 3. `DIALOG_ENDED` → `kind_behaviour_bit` := true. Others 0; handled 1 | the prop `Option` unwrapped (the prop is placed with the kind) | – | – | – |
| C13 | `80800B10` (draw) | latch, state | `clear_part_selectors`; parts 5, 6 := 2; 8 := 1; 4 := latch ? 0 : 2; 7 := latch ? 2 : 0; state 5 → `set_frustum_test(false)`; `standard_draw` | – | – | – | – |
| C14 | `80800BE0` (door guard update) | state | `deflect_projectiles(position, scale × 300, 0, scale × 150, 14)`; `update_expression(block 1, own, None)`. **1** `noticeable_player_within_cylinder(position, 400, 400, −200)` and not form 0x10000 → `say(C3 ? 0x17EF : movement class 0xF ? 0x17F0 : 0x17F1, 10, position, 150)`, state 2. **3** speed := `curve(timer, speeds, 5)` × 150 × scale → `set_path_speed`; `set_snap_to_floor`; path step; `play_footsteps(None)`; yaw := `angle_diff(yaw, 180)`; `at_path_end` → `set_main_player_control_lock(0)`, state 4. **4** within (600, 400, −200) and not form 0x10000 → C3 ? 0x17EF : class 0xF ? 0x17F0 : `talk_button_facing(position, 400, 45, 0)` ? 0x1804 : none; some → say, state 2 | – | – | – | – |
| C15 | `80800E68` (door guard draw) | – | `draw_with_hook(message pre-draw)` (4a g1 F35 with F34) | – | – | – | – |
| C16 | `80800E90` (door guard message) | state, yaw | `ACTIVATED`: block 1 read (unused); C11; C2 → state 1; else flag 0x184 → `place_and_orient(1.0)`, yaw := `angle_diff(yaw, 180)`, state 4; else `map_entrance()` = 5 → state 1; `acquire_expression(1, 150)`, `set_look_limits(60, 15)`, `set_range(800)`. `DIALOG_ENDED`: 0x17EF, 0x17F0 → C5; others → `set_main_player_control_lock(2)`, state 3. `PRE_DRAW` → `standard_pre_draw`, `clear_part_selectors`, parts 5, 6, 8 := 2, 4 := 3. Others 0; handled 1 | – | – | – | – |
| C17 | `8080103C` (door guard on remove) | – | `release_expression(1)` | `s32` without `return` | – | – | – |

Exceptions: **O6** C4 (out-words). No O7. **O9**: none. Random: none.

## 3. State (ids T)

T3 `UngaBungaState { entered_by: i16 }` in `Content::npc`: the only
reader and writer of 4d's block at +0x436 (grep of the decomp's C:
`nastycavemen.c` alone); game lifetime. Decided (P2-05, **Q-5c3-4** (a)):
content state by K6's rule for written data outside an actor block.

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/unga_bungas.rs`: T1
`SleeperLocal`, T2 `SleeperWalk`, T3 (§3), T4 `UngaBungaData` (the
sounds and marks by symbol, the door guard's speed curve), `states`
(ASLEEP 1, WAKING 2, THROWS_OUT 3, CUTSCENE_WAKE 4, WALKS_OFF 5, GONE
6), `door_guard::states` (WATCHING 1, TALKING 2, STEPS_ASIDE 3, ASIDE
4), `RELIC`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chnastycavemen_entrypoint_0` | `sleeper_info` | ported | C1 | fixed |
| F2 | `8080000C` | `alone_in_form -> bool` | ported | C2 | fixed |
| F3 | `80800060` | `holds_relic -> bool` | ported | C3 | fixed |
| F4 | `808000AC` | `warp_target(entered_by) -> (MapId, i32)` | ported (O6) | C4 | fixed |
| F5 | `8080010C` | `throw_out -> bool` | ported | C5 | fixed |
| F6 | `80800194` | `wakes_for(player) -> bool` | ported | C6 | fixed |
| F7 | `80800268` | `set_state(state, cutscene)` | ported | C7 | fixed |
| F8 | `808003FC` | `walk_off` | ported | C8 | fixed |
| F9 | `808004C4` | `pose_walking_body` | ported | C9 | fixed |
| F10 | `8080067C` | `update` | ported | C10 | fixed |
| F11 | `80800968` | `note_entrance` | ported | C11 | fixed |
| F12 | `808009BC` | `on_message` | ported | C12 | fixed |
| F13 | `80800B10` | `draw` | ported | C13 | fixed |
| F14 | `chnastycavemen_entrypoint_1` | `door_guard::door_guard_info` | ported | C1 | fixed |
| F15 | `80800BE0` | `door_guard::update` | ported | C14 | fixed |
| F16 | `80800E68` | `door_guard::draw` | ported | C15 | fixed |
| F17 | `80800E90` | `door_guard::on_message` | ported | C16 | fixed |
| F18 | `8080103C` | `door_guard::on_remove` | ported | C17 | fixed |

18 originals, 18 entries. F2, F3, F5, F11 are used by both kinds (the
door guard calls them through `super`).

## 6. The cut

`unga_bungas.rs` with the inline module `door_guard` (the mapping's two
targets); `UngaBungaData` and T3 in `Content::npc`. 543 lines of C.

## 7. Idioms

- C6: the five queries are bound to locals first, then combined (the
  call order is observable through 4c's player).
- C10 state 3: `if !throw_out(world) { release_pod_camera }` kept (§6.6
  spirit: faithful dead branch, preferred over dropping it).
- Behaviour bits 29 and 30 as two private views of the sleeper
  (`shot_ended`, `dialog_ended`) over 4a's neutral accessors
  `kind_behaviour_bit_29` and `kind_behaviour_bit` (bit 30) (P1-17,
  Q-5c3-8).

## 8. Names (ids N)

N1 flags 0x5A (`MT_RELIC_RETURNED`, the save name "GoldRelicReturned"),
0x184 (`TDL_DOOR_GUARD_ASIDE`; kept, the author may rename: P2-22). N2 states (T). N3 the relic
0x1D9 (actor and item), node prop 0x1C0, cutscene 0x34. N4 the
interrupt 0x97 (`THROWN_OUT`, provisional; the player's state machine,
4c). N5 forms 0x10000, 0xA, 0xB, 0x11, movement class 0xF (4c's names).

## 9. For the specification and the adapter

- C9: `bone_overrides_of` returns `None` only without bone matrices,
  which C9 tests first; ported with `expect` and the reason (O3 note).
- C4: the adapter compares the pair with the two out-words.
- T3 lives at 4d's block +0x436; the adapter maps it there.

## 10. Considered and rejected

- Dropping C5's constant result and the dead branch: the C's caller
  tests it; kept as `bool` (always true) so the branch stays visible.
- A separate module for the shared helpers (C2, C3, C5, C11): both
  kinds are in one file; `super::` suffices.

## 11. Open questions

- **Q-5c3-4** (state owner): the `i16` at 4d's block `D_80127194`
  +0x436 (C5, C11) has no owner in 4d's plans (L8 owns +0x42C, L2
  +0x43C). (a) `Content::npc` state `UngaBungaState` (recommended: the
  only reader and writer); (b) a field of 4d L8's `Warps` (the
  neighbour in the block). Assumed (a).
  **Answered (2026-12-12, P2-05):** (a): `Content::npc` state
  `UngaBungaState`, the `i16` as content state (K6).
- **Q-5c3-8** (L1, with `oogle_boogles`): behaviour bit 29 (C10, C12)
  has no view; placeholder `kind_behaviour_bit_29()` / `set_…` beside
  5-0's bit 30.
  **Answered (2026-12-12, P1-17):** a neutral accessor named by position
  in 4a's flag table, `kind_behaviour_bit_29` with its setter (wave-4
  change: part A's work item); the sleeper's `shot_ended` is its private
  view (§7).
- Names of the 4c player queries `func_800F651C`, `func_800F72DC`,
  `func_800900D0` and the interrupt 0x97: provisional (§0.6 D-items).

## 12. Checks

- [x] 18 functions, 18 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/unga_bungas.rs`); `cargo check` passes
