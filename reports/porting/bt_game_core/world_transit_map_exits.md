## Findings: bt_game_core::world::transit::map_exits (from overlays/gc/sectionskip.c; wave 4d, unit l8/map_exits)

Specification `verification/specs/bt_game_core/world/transit/map_exits.toml` (26 entry lines, 600 cases each, 15,600 cases). The unit ports what happens when a player touches a map exit (`gcsectionskip`, 8 originals, 3,904 bytes): the exit's condition (33 values: which transformation, ability or progress opens it), the push back out of the exit's area when it stays shut, the redirect of six exits by the story's progress, and the warp through goto. 

### Functions ported and compared

Final oracle run (`w4-o0006`): 26 entry lines, 15,600 cases, 0 mismatches. `gcsectionskip_entrypoint_1` has fifteen lines (a node and a marker three times, a node alone, neither node nor marker twice, a marker alone, and eight focused lines: condition 12 three times with the exit leading to a hut, condition 20 three times, conditions 22 to 28, conditions 29 to 32); `push_out` and `step_out` have a second line each with the points on and beside the edges, `push_back` and `refuse` a second line without a node.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `func_80800000_gcsectionskip` | `push_out` | 600 + 600 | 0 | the square's and the diamond's push out; the second line puts the point on the centre and on the edges; a diamond's centre is a float trap on both sides (G1) |
| `func_8080019C_gcsectionskip` | `step_out` | 600 + 600 | 0 | the step from the position to the target in quarters, keeping the last pushed point |
| `func_808002A0_gcsectionskip` | `push_back` | 600 + 600 | 0 | the player's next move back out of the node's area; the second line has no node |
| `func_80800374_gcsectionskip` | `refuse` | 600 + 600 | 0 | the remark 0, then the push back (with a node and without) |
| `gcsectionskip_entrypoint_0` | `clear_flag_after_dialog` | 600 | 0 | the end of dialog 0xDAA clears the flag 0x6C9 |
| `gcsectionskip_entrypoint_1` | `use_map_exit` | 15 x 600 | 0 | the exit; split into helpers (see below) |
| `func_80800D3C_gcsectionskip` | `redirect_by_progress` | 600 | 0 | six maps send the exit elsewhere by their flags; only Banjo-Kazooie passes |
| `func_80800EF8_gcsectionskip` | `exit_dialog` | 600 | 0 | a dialog line with the portrait argument |

The 8 originals of the TU are all ported: 8 originals, 8 public items (`push_out`, `step_out`, `push_back`, `refuse`, `clear_flag_after_dialog`, `use_map_exit`, `redirect_by_progress`, `exit_dialog`; the plan's F7 to F10 are the private helpers of `use_map_exit`: `is_busy`, `final_checks`, `first_conditions`, `later_conditions`, `cloud_huts`, `hag_condition`, `mask_conditions`, `clockwork_conditions`, `factory_condition`, `saying_conditions`, `remark_conditions`, `open_if`, `refuse_unless`, `skip_level_check`, `pair_with_ability`).

### Helpers

None. The adapter `world_transit_map_exits.rs` has a `pub const SPEC: ` and `candidate`; its `populate` is the test's, in the same file; it uses `Rng` of `subsystems_collision_volumes`. There is no test-world module (the world of the adapter is `ExitBed`, in the adapter).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `MapExitEnv` (a list of supertraits) | one narrow trait `MapExitWorld: TransitState` with a method per original callee (45 methods) | the callees are other units' functions on a world that has no one trait for them; one method per callee keeps the oracle's stubs one to one | the adapter's `ExitBed` |
| Q-4dL8-18 (the seam's optional node and marker) | the seam `TransitWorld::use_map_exit(prop, map, exit, condition, marker)` keeps its signature (non-optional node and marker, `condition: i32`); the free function `use_map_exit` takes `Option<NodePropRef>`, `Option<MarkerId>` and an `ExitCondition`; the concrete world binds the seam as `use_map_exit(self, Some(prop), map, exit, ExitCondition(condition), Some(marker))` and wave 5's Chuffy calls the free function with `None` and `None` | the form deviates from Q-4dL8-18 only in where the optional form lives; no root edit of the seam is needed | `world/transit.rs`, `world/triggers.rs` |
| F10 `final_checks(world, player, node, target, check_level)` | has the extra parameter `form` | the original keeps the transformation in a local across the condition and the checks; asking again would add a call that the original does not make | the oracle's stub order |
| §4 constants of 4c (interrupts 0x88, 0x95, 0x96, abilities 0x15, 0x1B, 0x1F, 0x2D, 0x2E, 0x2F, the party mode, the maps and flags) | local constants in the leaf | they are not on main (4c did not add them) | `map_exits.rs` |
| F1 to F4, F11, F12 private helpers | `pub` | the oracle calls them as entries of their own (they are originals with callers elsewhere in the TU only, but the harness compares each) | the spec |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gcsectionskip_entrypoint_1` (busy test) | [D] site | the last of the busy tests asks for the main player a second time and gives it to `func_800F70BC`; the port calls `main_player` again |
| conditions 25 and 26 | order | the main player is asked before the clockwork Kazooie is refused, so the call happens also on a refusal |
| conditions 28 and 29 | order | 28 refuses Stony twice (the remark and the push back, then the push back again); 29 pushes back first and makes the remark after |
| condition 14 | table | the exit is the ROM table's byte at the counter's value (`D_80801040`, 16 bytes), read through `[[rom]]`, not written anywhere |
| the level check | order | the current level is read (state `D_8012762C`) before the target map's level is asked |
| `func_800DA9E4` | result | it returns the old value of the flag (the cloud huts use it for the first-visit test) |
| `func_80800000_gcsectionskip` | float | a point exactly on a diamond's centre divides 0 by 0 (see Glitch candidates; the plan expected a NaN) |

### Glitch candidates

- **G1** `func_80800000_gcsectionskip` (`push_out`, diamond): the push divides by the sum of the point's offsets from the centre, which is 0 on the centre. The console stops (0 / 0 is an invalid operation); the oracle's original traps and the port panics with a floating-point exception (`float_trap`). Latent: the point is the player's position along the step back. Row in the fragment `deviations.md`.

### Declarations

`ExitCondition` (a newtype of the node's byte, 33 named values), `ExitTarget` (the map and the exit), `MapExitTables` (completes the provisional declaration of 4b's step K0-D; the root now has `pub use map_exits::MapExitTables;` in its place, which is the one edit outside the leaf), the trait `MapExitWorld`, and the constants named in the plan (maps, flags, interrupts, abilities, the special level, portraits) with the ones that main lacks.

### Deferred entries

None added, none closed.

### Unit tests

`world/transit/map_exits/tests.rs` (10 tests, a recording test world): the open exit warps and a locked warp does not; another player's marker stops the exit; swapping Kazooie rejoins; replay pushes the player back and a pending warp stops without a push back; the level check's refusal and the special level's Mumbo exception; the push back to the edge of a square (and none without a node); the push out to the nearer edge; the diamond's centre stops the console; the dialog callback clears the flag only for 0xDAA; the progress redirects serve only Banjo-Kazooie.

### Runs

Oracle runs: 6 (`w4-o0001` a spec key the loader does not know (`cases`), `w4-o0002` mismatches of the first draft (the original traps on a diamond's centre; B-10 values in the move's argument), `w4-o0003` the trap of the port was not caught by the adapter, `w4-o0004` green, `w4-o0005` green after the draws of the deep conditions were steered, `w4-o0006` green with the focused lines for conditions 12, 20, 22 to 28 and 29 to 32). Gate runs: 2 (`gate_full.sh 4 --no-stamp`: the first RED, from a `HashSet` in the unit tests (lint_port) and three clippy lints of the adapter; the second GREEN in 686 s, after the last edit).

### Findings

- The plan expected the diamond's centre to give a NaN; it is a 0 / 0 trap (G1).
- Condition 12's huts, condition 20's Hag and the clockwork conditions are only reached with the right form, map and answers together: the oracle's draws had to be steered (the form, the player's map, mostly-yes or mostly-no flags and abilities) before the mutants of those paths were caught.
- 4c did not add the constants the exits name; they are local to the leaf until another unit needs them.

### Decisions

- The narrow trait (see Deviations) instead of the plan's list of supertraits.
- The seam keeps its signature; the optional form lives in the free function (see Deviations).

### Open questions

- Which in-game exits use conditions 10, 15 (`PLAIN`, `PLAIN_TOO`: they pass without a test; the plan's open question stays open).
- Whether the diamond's centre can occur in play (G1).

### Notes

- The spec's `allow` lists the vector helpers the push's geometry calls (the TU's own `func_800EE7F8` family run for real on both sides, `callees = "tu"`).
- The cross-overlay entrypoints (`_gcgoto_entrypoint_0`, `_3`, `_15`, `_chchuffycont_entrypoint_0`, `_1`, `_gcsectionDll_entrypoint_4`, `_chmrtannoy_entrypoint_0`) are stubs: overlays share the address range 0x80800000.
- The adapter's `populate` agrees the main player with the marker's player bits in seven cases of eight, picks the transformation and the maps, and in two cases of three steers the form (conditions 17 to 32), the player's map (condition 12) and the answers of the flag, ability and chance stubs towards mostly yes, mostly no or mixed.
- The spec's `b10` text switches the B-10 values off for the push entries and `use_map_exit`; the row is in the fragment `deviations_sec5.md`.

### Mutation testing

376 mutants (`scripts/mutants.toml`, targets one per original, unit `unit-exits`): 370 from the first generation (operators, literals, negated boolean services, deleted statements of every function and constant of `map_exits.rs`, hand-written ones for the match ranges and the world's argument routing; 50 are the adapter world's stubs: two neighbouring arguments swapped, one argument off by one) and 6 appended replacements (`ar-*`). Every aliased function has at least one: `push_out` 29, `step_out` 4, `push_back` 5, `refuse` 4, `exit_dialog` 1, `clear_flag_after_dialog` 2, `use_map_exit` 25 and its helpers, `redirect_by_progress` 19.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | me-0001 to 100 | 97 caught, 3 survived (me-0011, me-0016, me-0044) |
| `w4-0002` | the next 200 | 183 caught, 7 build errors, 10 survived |
| `w4-0003` | the last 70 | 64 caught, 6 build errors (adapter arguments written as `x + 1.into()`) |
| `w4-0004` | 19: the survivors, the replacements, the equivalents | 9 caught, 5 expected-equivalent, 5 survived (me-0044, me-0205, me-0235, me-0237, me-0238) |
| `w4-0005` | 5 | 5 caught (after the oracle's focused lines) |
| `w4-0006` | 16: the five that were closed, the six replacements, the five equivalents | the last round, submitted after the report was final |

First-round survivors and what happened:

- Gaps in the oracle's draws, closed in the spec and the adapter (not equivalences): the cloud huts' skull test and map swap (me-0044, me-0203 to me-0205: condition 12, in the cloud level, with a hut as the target), the Hag's exit (me-0235, me-0237, me-0238: condition 20 with Banjo-Kazooie, both abilities, the retry flag set and the defeat flag clear) and the clockwork conditions' push back (me-0258). They need the form, the map and the answers to agree; the fix is the focused entry lines and the steering of the adapter's `populate`.
- Equivalent (marked `expect = "equivalent"` on the original entries): me-0011 and me-0016 (`PLAIN`, `PLAIN_TOO`: names that nothing reads, every unnamed condition passes through the default arm) and me-0117, me-0175, me-0294 (the answer of the remark request is discarded by the statement: negating it changes no call, argument or state; the real callee `func_800F7E3C` is asked with the same player and sound).
- Build errors (13, zero in the last round): seven of the generator (a literal `0` in `.0` of a newtype turned into `.1`, `||` in a let chain, a `||` of a closure: me-0112, me-0126, me-0135, me-0262, me-0263, me-0265, me-0269; their meaningful neighbours exist: me-0125 for the marker test, me-0261 for the clockwork test's `||`) and six adapter mutants written as `x + 1.into()` (aw-0004, aw-0031, aw-0034, aw-0037, aw-0039, aw-0040), replaced by `ar-0004`, `ar-0031`, `ar-0034`, `ar-0037`, `ar-0039`, `ar-0040`, all caught.
