## Findings: bt_game_core::world::transit, plan g1/transit (step rest_transit: core2/1E78170.c, core2/1E78BF0.c, core2/1E80A70.c)

Ported: the 26 functions of the plan, in two files. `world/transit.rs` holds the return points (`func_8009EB24`, `func_8009EB8C`, `func_8009EBD0`, `func_8009EC08`, `func_8009EC3C`, `func_8009EC60`, `func_8009EC7C`, `func_8009EC88` as `Transit::push_return_point`, `reset_to_return_point`, `pop_return_point`, `return_point`, `clear_return_points`, `set_newest_return_point`, `return_point_count`, `replace_return_point`) and the way back (`func_800A05DC` as `return_to_map` with `ReturnWorld`, and the helper `parked_return_point`, H1). `world/transit/warp_request.rs` holds the 17 functions of `core2/1E80A70.c` (`GameCore::queue_mode` for `func_800A7584` and `func_800A7FB4`, `GameCore::set_keep_level`, `clear_keep_level`, `keep_level`, `WarpRequest::reload_level_on_next_warp`, `set_target`, `set_kind`, `is_pending`, and the free functions `request_warp_with_reset`, `request_return_warp`, `request_warp`, `target_warp_with_reset`, `target_warp_with_level_reload`, `set_warp_transition`, `set_listed_warp_transition`, `warp_changes_level` with `WarpWorld`). Deferred entries: none. The three TUs hold the functions of other modules too (the player's session variables, the player's helpers, the game loop): their status stays `in_progress` (fragment `mapping.toml`).

Specifications (`verification/specs/bt_game_core/world/`), adapters (`port_tests/src/`), one oracle test file `port_tests/tests/world_transit.rs` with four tests:

| File | Adapter | TU | Functions |
|---|---|---|---|
| `transit.toml` | `world_transit` | `core2/1E78170.c` | the stack's functions but `func_8009EC88` |
| `transit_replace.toml` | `world_transit_replace` (the candidate of `world_transit`) | `core2/1E78170.c` | `func_8009EC88` (its own file: count 0 to 4) |
| `transit_return.toml` | `world_transit_return` | `core2/1E78BF0.c` | `func_800A05DC` |
| `transit_warp_request.toml` | `world_transit_warp_request` | `core2/1E80A70.c` | the 17 functions of the warp request |

Helper (no specification, no entry in the fuzz registry): `world_transit_world` (the test world over a `Stubs` backend: the harness's call in the oracle test, a script in the adapter's unit tests of the panic).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8009EB24` | `Transit::push_return_point` | 625 | 0 | 0 |
| `func_8009EB8C` | `Transit::reset_to_return_point` | 625 | 0 | 0 |
| `func_8009EBD0` | `Transit::pop_return_point` | 600 | 0 | 0 |
| `func_8009EC08` | `Transit::return_point` | 600 | 0 | 0 |
| `func_8009EC3C` | `Transit::clear_return_points` | 600 | 0 | 0 |
| `func_8009EC60` | `Transit::set_newest_return_point` | 625 | 0 | 0 |
| `func_8009EC7C` | `Transit::return_point_count` | 600 | 0 | 0 |
| `func_8009EC88` | `Transit::replace_return_point` | 2100 | 0 | 0 |
| `func_800A05DC` (5 entries, see below) | `return_to_map` | 5 x 603 | 0 | 0 |
| `func_800A7584` | `GameCore::queue_mode` | 660 | 0 | 0 |
| `func_800A7FB4` | `GameCore::queue_mode` | 660 | 0 | 0 |
| `func_800A791C` | `request_warp_with_reset` | 810 | 0 | 0 |
| `func_800A794C` | `request_return_warp` | 810 | 0 | 0 |
| `func_800A7990` | `request_warp` | 810 | 0 | 0 |
| `func_800A79D4` | `target_warp_with_reset` | 642 | 0 | 0 |
| `func_800A7A18` | `target_warp_with_level_reload` | 642 | 0 | 0 |
| `func_800A7A5C` | `WarpRequest::reload_level_on_next_warp` | 600 | 0 | 0 |
| `func_800A7A6C` | `WarpRequest::set_target` | 642 | 0 | 0 |
| `func_800A7A90` | `set_warp_transition` | 605 | 0 | 0 |
| `func_800A7AD4` | `set_listed_warp_transition` | 630 | 0 | 0 |
| `func_800A7B18` | `WarpRequest::set_kind` | 607 | 0 | 0 |
| `func_800A81C4` | `warp_changes_level` | 600 | 0 | 0 |
| `func_800A8230` | `GameCore::set_keep_level` | 600 | 0 | 0 |
| `func_800A8240` | `GameCore::clear_keep_level` | 600 | 0 | 0 |
| `func_800A824C` | `GameCore::keep_level` | 600 | 0 | 0 |
| `func_800A8264` | `WarpRequest::is_pending` | 600 | 0 | 0 |

No traps and no float: B-10 does not apply (no `b10` switch, no row in `deviations_sec5.md`).

Cases (the plan's section 9 and the contract's "argument domain" column):

- **C1, C3** (push, pop): the count is a state word with the specials 0, 1, 2, 3, 4, 5 and 255 (a quarter of the cases draw one: the wrap 255 to 0 of a push and 0 to 255 of a pop are both reached); the four entries are random halfwords (distinct), so a wrong shift shows; `func_8009EB8C` (reset) runs over every state.
- **C4**: the two out-parameters are `i16[1]` inputs; the newest map is 0 in a quarter of the cases (the specials), and the arrays are compared, so "written only when there is a point" is compared.
- **C7** (`func_8009EC88`): count 0 to 4 (Q-4b1-6); maps and entrances of the entries and of the old pair drawn from 0 to 2 (and -1 for the entrances), so a match in the map alone, in the entrance alone, in both and in neither, at each place, is common; the specials add the halfword extremes (0x7FFF, 0x8000, 0xFFFF as unsigned entries; the arguments are `i16`, which the original sign-extends). Arguments beyond a halfword never match in the original and are not expressible in the typed `ReturnPoint`: left out, as the plan says.
- **C9** (`func_800A05DC`, five entries of one function): every callee of another module a stub; `in_special_sequence`, `is_split_up`, `character_is_parked` draw `random_bool`; the party's left map and the current map are fixed per entry: both 0 or 1 (drawn), 0x10005 against 5 (equal through the low halfword), 0x1FF against 0x1FE (unequal), 0x7FFF against 0x7FFF, 0x20000 (low halfword 0: nothing is pushed). The newest return point has a map in every case (1 to 0x7FFF); the game's block is a state word, so the warp the port writes through `request_return_warp` is compared. The panic without a return point is a unit test of the adapter.
- **C10 to C23**: the transitions 0, 1, 255, 256, -1 (the test sees the whole int, the byte is stored: 256 is stored as 0 and still asks the screen); the modes -1, 0 to 5, 254, 255, 256, `i32::MAX`, `i32::MIN`; the kinds 0, 1, 2, 3, 255, 256 and 0xFFFFFFFF; the one-shot byte 0, 1, 2, 255; `keep_level` 0, 1, -1, 0x100, 0x7FFF, -0x8000; `warp_changes_level` with the level stub drawn per call (`per_call = 2`, I23: the two levels are equal and different in about half of the cases each) and the target map 0 (no target) in the specials.

Traps: none of the 26 functions stops the machine. The two panics of the port (no return point in `return_to_map`, a count above 4 without a match in `replace_return_point`) are not compared: the original does not trap there, it reads memory the case does not fix; unit tests assert them.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F11, `ReturnWorld` [fixed] | `ReturnWorld: TransitState + ManagerWorld + PartyWorld + PlayerWorld + SessionWorld + MusicWorld + ScreenEffectWorld`, with a blanket `impl`; "is Banjo parked" is `PlayerWorld::character_is_parked(0xA)`, not a `PartyWorld::member_is_parked` | the callee `func_800F8DA8` is already declared on main in `PlayerWorld` (K0-D F38: "4c names `member_is_parked`, 4c may rename"); a second declaration of one callee in `PartyWorld` would be a duplicate | `actors/framework/world.rs` (`PlayerWorld::character_is_parked`); `reports/porting/bt_game_core/world_k0d_4b.md`, F38 |
| F11, `PartyWorld` (4c's names) | the members are `i32` (`left_at(who: i32)`, `parked_entrance(who: i32)`), not `TransformationId` | 4c's `TransformationId` is not on main; main's `PlayerWorld` takes the same number as an `i32` (`character_is_parked(character: i32)`, `player_transformation -> i32`) | no `TransformationId` in `crates/` |
| F11 | `return_to_map(world, _player)` does not pass the player's slot to `is_split_up` | 4c's `PartyWorld::is_split_up` takes none; the original passes the slot (`lw a0,48(sp)` before the call), and the callee does not read it | the C and the plan's interface rows (4c INTERFACE 5.2.1); the stub is logged without an argument |
| 5.1/5.2 new methods | `PartyWorld` (five methods), `ScreenEffectWorld` (three), `SessionWorld::end_special_sequence`, `MusicWorld::stop_theme` and `switch_level_theme`: declared here (D-4b-5), see below | the plan's calls (C9, C12 to C19) need them; they are not on main | – |

All other fixed items (F3 to F10, F12 to F27, T1, S4, F1, F2) are as the plan declares them; the doc aliases are all kept.

### C lookups

The plan's section 12 says the C of all 26 functions was read in full; I read the C of all of them once more, each for the "confirm" of a signature or a width (the oracle does not see the callees' types), and the assembly of `func_800A05DC` (`mips-linux-gnu-objdump` of the oracle build) for the one thing the C leaves open:

- `func_800A05DC` (unverifiable: uninitialised locals, the [D] out-parameter): the plan says `left_at` "returns the map through its out-parameter". It returns it as its value (`int`); the out-parameter is the left *position* (a `Vec3`), written into a local the C declares as one `s32` (`unk_4`); the build's frame has room for the three words (the local is at `sp+28`, the next one at `sp+40`). The map is stored in an `s16` local (`sh`), the current map is read as `u16` (`lhu` inside `func_800EA05C`) and compared with the sign-extended local (`beq v0,t6`): the comparison is between an unsigned map and a signed halfword; the port compares `i32::from(current.0)` with `i32::from(left as i16)`. The first call is `func_8008E23C(player)`: the slot goes in `a0`, which the callee does not read. `func_800F8A80` is called without an argument (the id is still in `a0`), as is `func_800EA090`. Kind: unverifiable/confirm; showed: the comparison's signedness, the argument of `func_8008E23C`, and that the out-parameter is a position, not the map.
- `func_800A794C`, `func_800A7990`, `func_800A7A18` (plan: "[D: K&R, the map stays in its register]"): confirmed. `func_800A794C` is declared `int` and returns nothing. The map that reaches `func_800FE8EC` is the `s32` the caller passed (in `func_800A05DC` a sign-extended `s16`).
- `func_800A81C4` (confirm): the target's map is the `s16` `mapValue`, passed sign-extended to `_gcsectionDll_entrypoint_4`; the current map is `u16` (zero-extended). Kind: confirm; showed the same signedness difference as above.
- `func_8009EC88` (plan unclear on the loop's end): the loop runs `i = 1..=count` over the entries at +0x10 + 4 * (i - 1); for a count above 4 without a match it reads the words behind `D_80127050`, which are the count's own bytes. Showed: the panic's condition (the first four entries are looked at first; a match among them returns before anything is read past the entries).

Nothing else was opened.

### Findings

- **[G, glitch candidate]** `func_800A05DC` (`return_to_map`): with no return point (the stack's newest map is 0, and the split pair left no map to push) it warps to two halfwords that nothing wrote (Q-4b1-13). The port panics ("return_to_map: no return point"). Unit test (adapter): `without_a_return_point_the_port_panics`. DEVIATIONS row in the fragment.
- **[G, glitch candidate]** `func_8009EC88` (`Transit::replace_return_point`): a count above 4 with no match among the four entries reads past them (into the count's own bytes `D_80127060`). The port panics ("... passes the four return points without a match"). Unit test: `a_replace_past_the_four_entries_panics`. DEVIATIONS row in the fragment.
- **[G, defined, reproduced]** `func_8009EB24`, `func_8009EBD0`: the count is not tied to the four entries: a fifth push without a pop loses the oldest point and the count goes on to 5; a pop at count 0 wraps the count to 255 and holds the oldest entry twice. Defined, reproduced, compared in the oracle (the count specials 0, 4, 5, 255). DEVIATIONS row in the fragment (reachability unknown: the callers push and pop; whether they always pair is 4d's and 4c's to show).
- **[G, defined, reproduced]** `func_800A7584`: the queued mode is the low byte of mode + 1, so the mode 255 queues the byte 0, which reads as "no change". Latent: the modes are 2 to 5. DEVIATIONS row in the fragment.
- **[D]** `func_800A05DC`: the local `unk_4` is an `s32` and receives a `Vec3` through `func_800F89E4`; `func_800F89E4` returns an uninitialised local for an id other than 0xA and 0xB (this caller passes only those). `func_8008E23C(player)`: the argument is not read. `func_800A794C` is declared `int` and returns nothing; it and `func_800A7990` and `func_800A7A18` call `func_800FE8EC()` with no argument (the map arrives through `a0`); `func_800A7FB4` is declared without parameters and calls `func_800A7584()` the same way. Rows in the fragment.
- **[E]** the K&R functions with `s16` parameters (`func_8009EB24`, `func_8009EB8C`, `func_8009EC60`) keep the low halfword; the adapters pass `u16` and `i16` inputs, which the original reads the same way.
- **[E]** `MapId` is unsigned (T1 fixed), the original's target and left maps are signed halfwords in three places (the theme's switch in `func_800A05DC`, the level table's argument in `func_800A81C4`, the comparison in `func_800A05DC`). They differ only from the map 0x8000 on, which no map has (the maps are below 0x200). The specifications keep the maps of the state below 0x8000 where the difference would show (the game's block's map, the newest return point's map, the party's left map); everywhere else (the inputs of the setters, the stack's other entries) the full 16 bits run. Assumption \[A\]: the lookups by the concrete `World` (`map_level`) take the map as the unsigned halfword.
- **[A]** the stub of `func_800F89E4` writes nothing into its out-parameter (the position is not read by `return_to_map`), and the adapter logs the pointer as the stack. `func_8008E23C` is logged without its argument.
- **[A]** the adapter's `Stubs` script (unit tests of the panic) stands for the original's callees only where the port panics; the oracle test runs over the harness's call.
- **[Q]** the plan's Q-4b1-13 (whether the game can reach `return_to_map` without a return point) stays open; the callers are the state machine, a timeout state and the world-bounds check (wave 4c).
- **[Q]** `TransformationId` (4c T2) is not on main: see "missing declarations".

### Changes to code on main and declarations added (D-4b-5)

Code on main changed (needed by the new required methods; each a test world that does not reach them gets an unreachable body):

- `crates/bt-game-core/src/actors/framework/world.rs`: `MusicWorld::stop_theme` (`func_800FE4E4`), `MusicWorld::switch_level_theme(new_map: i32)` (`func_800FE8EC`); the new trait `ScreenEffectWorld` (R-lower, `bt_render::effects`; INTERFACE 5.2.2) with `transition_covers_screen` (`func_800C9510`), `start_exit_transition` (`func_800C9610`), `start_listed_transition(entry: i32)` (`func_800C964C`).
- `crates/bt-game-core/src/session.rs`: `SessionWorld::end_special_sequence` (`func_800A9CDC`).
- `crates/bt-game-core/src/actors/player/party.rs`: the new trait `PartyWorld` (4c's root file for it; Q-4b-2) with `is_split_up` (`func_8008E23C`), `set_party_byte_fd` (`func_800F9110`), `place_parked_pair` (`func_800F8F3C`), `left_at(who: i32) -> (Vec3, i32)` (`func_800F89E4`), `parked_entrance(who: i32) -> u8` (`func_800F8A80`).
- Test worlds that implement the extended traits (an unreachable body each): `SessionWorld` in `actors/framework/population.rs` (unit-test world), `world/transit.rs` (unit-test world), and the runner's `actors_framework_damage_targets_rest.rs`, `actors_framework_spawn_respawn.rs`, `subsystems_progress.rs`, `actors_framework_autospawn_snapshot_entrance.rs`; `MusicWorld` in `subsystems/progress.rs` (unit-test world) and the runner's `subsystems_progress.rs`, `actors_framework_talk_control_item_joy.rs`. No `k0d_*` macro covers `SessionWorld`, `MusicWorld` or the two new traits, so no macro changed.

Missing declarations (for the coordinator): `TransformationId` (4c's T2, `actors/player`): used by 4c's `PartyWorld` methods `left_at`, `parked_entrance` (and `member_is_parked`, which is `PlayerWorld::character_is_parked` on main); this unit uses `i32` as the committed `PlayerWorld` does. When 4c adds the type, the three methods change their `who`.

Where the same trait or method may also be added by another unit of the band (`ScreenEffectWorld::transition_covers_screen`, `start_exit_transition`, `start_listed_transition`; `SessionWorld::end_special_sequence`; `MusicWorld::stop_theme`, `switch_level_theme`; `PartyWorld::is_split_up` and the others): the plans of `g1/manager.md` (`end_special_sequence`, `stop_theme`, `switch_level_theme`, `ScreenEffectWorld`) and 4c name the same callees; the names here are theirs, so the merge is a union.

### Notes for reviewers

- The oracle runs `func_800A794C` and its callees for real inside `func_800A05DC` (`allow`): the port's `return_to_map` calls `request_return_warp` directly (same module), so the original must run it too; the game's block is a state word of that specification.
- `ReturnWorld` and `WarpWorld` have blanket impls: a world that has the supertraits has them.
- Spec and adapter limits: none of the runner's limits was met (no SIGSEGV, no function address as case data).

Runs: 3 oracle runs until green (the first stopped at an adapter compile error of the helper world, the second at a signed hex literal of the specification; no mismatch was ever reported).
