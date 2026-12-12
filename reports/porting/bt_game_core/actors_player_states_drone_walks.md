# Port report: `actors::player::states::drone` walking modes (goto, bitten and dragged, slide, bubbled)

## Wave 4d unit s1/drone_walks — the drone's goto, bitten, dragged, slide and bubbled modes (`bs/drone/{goto,bitten,slide,bubbled}.c`)

Worker w2, session W4_P02. Status: **36 of 36 functions ported and verified** (goto 12, bitten and dragged 11, slide 7,
bubbled 6; plus the five thin hooks `bitten _2`, `_8` and `bubbled _4`, `_6`, `_7`, which are the family's
`drone_answer_interrupt_later` and `drone_do_nothing` in `drone.rs`). Port in `crates/bt-game-core/src/actors/player/states/drone/{goto,bitten,slide,bubbled}.rs`;
the shared narrow trait and the scratch type in `states/drone.rs`; the test world in `drone/walk_probe.rs` (`#[cfg(test)]`).
Every function carries its `#[doc(alias)]`. The mode table is not built (the unit s1/drone does it).

### Findings and function table

Four oracle tests in one test file (`actors_player_states_drone_walks`, one test per mode: goto 1200 cases per entry, bitten
and dragged 1200, slide 1500, bubbled 800; 0 traps and 0 mismatches in every entry of the last run). The whole file runs
in about 15 s.

| Original | Rust |
|---|---|
| `func_80800000_bsdronegoto` | `goto::set_goto_stage` |
| `func_8080009C_bsdronegoto` | `goto::lands_in_water` |
| `func_808000C0_bsdronegoto`, `func_808000E0_bsdronegoto`, `func_80800148_bsdronegoto` | `start_landing`, `update_landing`, `leave_landing` |
| `func_80800150_bsdronegoto`, `func_8080026C_bsdronegoto`, `func_8080032C_bsdronegoto` | `start_walking`, `update_walking`, `leave_walking` |
| `bsdronegoto_entrypoint_0` to `_3` | `drone_goto_enter`, `drone_goto_update`, `drone_goto_exit`, `drone_goto_interrupt` |
| `func_80800000_bsdronebitten` | `bitten::steer_while_bitten` |
| `bsdronebitten_entrypoint_0`, `_1`, `_3` | `drone_bitten_exit`, `drone_bitten_enter`, `drone_bitten_update` |
| `bsdronebitten_entrypoint_4`, `_5` | `drag_easing`, `drag_arc` (the goto movement's hooks, passed as functions) |
| `bsdronebitten_entrypoint_6`, `_7`, `_9` | `drone_dragged_exit`, `drone_dragged_enter`, `drone_dragged_update` |
| `func_80800478_bsdronebitten`, `func_808004C4_bsdronebitten` | `rest_after_drag`, `start_get_up` |
| `func_80800000_bsdroneslide`, `func_80800080_bsdroneslide`, `func_80800110_bsdroneslide` | `slide::start_slide_animation`, `start_slide`, `slope_under` |
| `bsdroneslide_entrypoint_0`, `func_808001F4_bsdroneslide`, `bsdroneslide_entrypoint_1`, `_2` | `drone_slide_enter`, `steer_slide`, `drone_slide_update`, `drone_slide_exit` |
| `func_80800000_bsdronebubbled` | `bubbled::release_captor` |
| `bsdronebubbled_entrypoint_0`, `_1`, `_2`, `_3`, `_5` | `drone_bubbled_exit`, `drone_bubbled_enter`, `drone_bubbled_interrupt`, `drone_bubbled_update`, `drone_bubbled_again_enter` |

Mismatches the oracle found, all fixed in the specifications or the adapter (none in the port's logic): the original ran
only with the overlays of its own mode loaded (`overlays = [...]`); the library helpers the modes call are named in `allow`
by their holders (`func_800136D0`, `func_8001395C`, ...), entry labels are not accepted; vectors a stub hands out get the
B-10 near-subnormal values, so the functions that take them declare `traps = "float_to_int"` and a `b10` reason (the
sine/angle wrap, as in `bt_core::math::angle`); the floor normal the slide reads must be a unit vector (the original
reads its arcsine from a table and runs past it), so the populate step draws it from nine unit normals; the original
passes the address of the drone block's destination to the movement in the dragged enter (the adapter does the same for
the case where the vector is that field); the player layouts without a drone block (slide) must not be read through
the pointer at +0x54.

### Deviations from the plan

- **One shared narrow trait `DroneWalkServices: PlayersState`** (with the bound alias `DroneWalkBounds` =
  `DroneWalkServices + DroneInterruptServices`) in `states/drone.rs` instead of the plan's `DroneModesBounds`. One method per
  callee of the four TUs. The coordinator accepted it; **s1/drone folds it into `DroneModesBounds` later** (follow-up).
- **Message 0x2C is the existing `Message::OWNER_GONE`**, not a new `LEFT_BUBBLE`; a doc line says the bubbled mode sends it to
  the captor on release. Accepted by the coordinator.
- **`drone_do_nothing`** is added to `drone.rs` (the plan's thin hook of the family); the unit s1/drone finds it on main.
- **Field and type changes:** `Player::unknown_190` → `Player::drone_scratch: DroneScratch` (the twelve bytes at +0x190, big-endian
  words and bytes); `Drone::unknown_40` → `Drone::bubble_struggle` (+0x40) and `Drone::bubble_duration` (+0x44); new
  `InterruptId` constants `BUBBLE_POPPED` (0x70), `BUBBLE_STRUGGLE` (0x7B), `END_WALK` (0x8F). The adapter of
  `actors_player_drone` was adjusted for the two fields.
- **Step timer 10** is `SLIDE_JUMP_LOCK`; the frame delta is read only while the timer runs (as the original).
- `release_captor` requires a captor (the original reads the handle and sends); the exit hook tests it first.

### C lookups

- `func_8080009C_bsdronegoto`: "the player does not land in water" is `transformation != 0x12` (small T. rex).
- `bsdroneslide`: `func_8009BF5C(this, 0)` passes an int 0; the stub's second argument is declared float (the stub
  reads the same register pair on both sides), no difference observed.
- `bsdronebitten_entrypoint_5`: the arc is `left * (sin(progress * 180) * 1.0) * 0.5`; the multiplication by 1.0 stays as in the C.

### Glitch candidates and narrowed domains

None found. Narrowed domains of the oracle: the floor normal is a unit vector (nine fixed normals); the drone block's
duration is zero in a third of the cases (to reach the walk-by-speed branch); vectors handed out by stubs have no values
just above the smallest normal float (B-10, with the reasons in the specifications); the interrupt codes, transformations
and states are drawn from lists of the codes the modes branch on.

### Declarations added or missing

`DroneScratch`, `DroneGotoStage`, `DragStage`, `SlideFacing` in `integration/types.toml` (modules `states::drone`,
`::goto`, `::bitten`, `::slide`); the field changes are listed there as a comment. Trait `DroneWalkServices` is not
catalogued (the catalogue holds no trait kind). Missing: none.

### Deferred entries closed

None.

### Oracle, unit tests, gates

- Specifications `verification/specs/bt_game_core/actors/player/states/drone_{goto,bitten,slide,bubbled}.toml` (generated
  by `scratch/gen_walks.py`, not in the repository); cases per entry as above.
- Oracle runs until green: 11 (w2-o0001 to w2-o0011; the mismatch classes are listed above).
- Unit tests: 86 in the filter `drone::` (goto 16, bitten 16, slide 12, bubbled 8, `drone.rs` 5, and the state-machine
  tests of the drone block), with a logging test world (`walk_probe.rs`). Each hook that is a function pointer
  (`goto_set_hooks` with `drag_easing`/`drag_arc`) has an `fn_addr_eq` test.
- Gate runs: 3 (the first two RED on lints in test code, fixed: clippy `cloned_ref_to_slice_refs` in the adapter, `lint_port` data-literal in a `drone.rs` test and clippy `approx_constant` in the oracle test; the third GREEN, 895 tests passed).

### Mutation check

`scripts/mutants.toml` was generated once by `scratch/gen_mutants.py` (723 mutants: literals +1, operator swaps, `if` negations,
deletions of single-line statements, and in the test regions `assert_eq` to `assert_ne` and `assert!` negated) plus the
hand-written `h001`, `h002` (the goto hooks `drag_easing` and `drag_arc` not passed), `c001` to `c003` (the three new interrupt
codes), and the appended copies `r001` to `r006` for the two lines clippy made me rewrite (the dragged update's guard and the
slide's range test): 743 entries, one target `walks` (the whole oracle test file, about 15 s) and one unit `walks-unit`
(`drone::`). Hooks: the only function-pointer rows of the unit are the two goto hooks `drag_easing` and `drag_arc`;
`h001`/`h002` are the swapped-pointer mutants, and `the_dragged_enter_by_speed_sets_the_speed_and_the_hooks` is the
`fn_addr_eq` unit test (the adapter asserts the same through `fn_addr_eq` on both hooks). The mode table, and so its rows, is the unit s1/drone.

| Ticket | Mutants | Result |
|---|---|---|
| w2-0002 | m0001 to m0040 | 34 caught, 4 caught-unit, 2 build-error |
| w2-0003 | m0041 to m0340 | 188 caught, 105 caught-unit, 4 survived, 3 build-error |
| w2-0004 | m0341 to m0723 and others | cancelled by me after 43 (memory: adapter mutants rebuild all of `port_tests`); no result |
| w2-0006 | 60 (slide, bubbled, three probe mutants) | 29 caught, 28 caught-unit, 3 stale-build (probe, see below); the job ended `failed` |
| w2-0007 | 19 (drone.rs, h, c) | 5 caught, 14 caught-unit |
| w2-0008 | m0477 to m0536 (adapter stub routing) | 52 caught, 3 survived, 5 build-error ("build over 600 s": the machine was loaded) |
| w2-0009 | 26: m0537 to m0547, the five timed-out m0484, m0489, m0490, m0509, m0510, m0019, m0025 to m0027 (caught-unit before the oracle reached the walk-by-speed branch), r001 to r006 | 25 caught, 1 caught-unit (`r002`: an unknown drag stage byte, which the oracle's layout does not draw; the unit test `an_unknown_stage_does_nothing_but_the_state_change` sees it) |
| w2-0010 (final) | the seven equivalents (`m0055`, `m0274`, `m0286`, `m0298`, `m0502`, `m0513`, `m0515`: they were flagged `expect = "equivalent"` after the round that found them, so this round gives each its expected-equivalent verdict) and the hand mutants `k001` to `k009` | verdicts in `mut/w2-0010/result.md` (the last round; its hash line is quoted in the final message) |

Classification of what is not `caught`:

- **caught-unit (151 over the tickets):** the test-region mutants of the four modules and `drone.rs` (`assert_eq` negated and
  the like: only the unit tests can see a changed test); `m0019`, `m0025` to `m0027` were caught-unit because the oracle never
  drew a walk request without duration; **the oracle was strengthened** (`poke_request` zeroes the duration in a third of the
  cases) and these four run again in w2-0009.
- **build-error, zero mutants:** `m0005`, `m0006`, `m0141`, `m0270`, `m0271` (an enum discriminant literal changed:
  "discriminant value assigned more than once" at compile time); `m0484`, `m0489`, `m0490`, `m0509`, `m0510` timed out in the build
  (over 600 s under load) and run again in w2-0009.
- **Equivalent (7, each carries `expect = "equivalent"` and an exact-site reason in `mutants.toml`):** `m0055` (the goto enter's
  stage word: overwritten by `set_goto_stage` right after, and `leave_landing` does nothing); `m0274` (the slide's facing arm
  `2 => Downhill`: the only reader compares with `Uphill`); `m0286` (the default tilt of a level floor: the enter reads the yaw only);
  `m0298` (the jump lock's delta of a timer that does not run: `count_down` returns before reading it); `m0502`, `m0513`, `m0515`
  (adapter: the destination-by-address test and the `None` arms of the hook mapping, which the port never reaches).
- **Hand mutants `k001` to `k009`** (added after the coverage check found functions without a mutant): `k001` swaps the arms of `drone_goto_update`; `k002`, `k003`, `k004`, `k005` are `set_goto_stage`'s leave arms, start arms, the stored stage and the unread old stage; `k006`, `k007` swap the animation choice of `start_slide`; `k008` makes `slope_under` find nothing; `k009` gives `leave_landing` (empty in the original) a stop call, so the empty body has a mutant too.
- **Replaced after clippy (not applied):** `m0214`, `m0288` to `m0291` were mutants of lines I rewrote after the first rounds
  (`if` in the dragged update's second arm, the slide enter's range test); `r001` to `r006` are their replacements.
- **Not needed (decision of the coordinator, 2026-12-12), not run:** the 45 mutants of `walk_probe.rs` (m0398 to m0442; a
  `cfg(test)` test world: the tool cannot build them, which is why `m0398` to `m0400` are `stale-build`), the 116 mutants of the
  oracle test file (the populate and draw helpers), the adapter plumbing (offsets, object reads and writes: m0457 to m0476, m0548 to
  m0607), and the mutants of the `cfg(test)` assertion lines I edited after the first rounds (`m0446`, `m0719` to `m0721`).


### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_drone_walks` exposes `SPEC` (and `SPEC_GOTO`, `SPEC_BITTEN`, `SPEC_SLIDE`, `SPEC_BUBBLED`) and `candidate`.
The test world of the port's unit tests, `states/drone/walk_probe.rs`, is `#[cfg(test)]` inside the port.

### Files and fragments

Port: `drone/{goto,bitten,slide,bubbled}.rs`, `drone/walk_probe.rs`, `drone.rs` (trait, scratch, `drone_do_nothing`),
`player.rs`, `state_machine/{drone,answers}.rs`, `framework/messages.rs` (one doc line). Specifications: the four files above.
Adapter and test: `port_tests/src/actors_player_states_drone_walks.rs`, `port_tests/tests/actors_player_states_drone_walks.rs`;
`port_tests/src/actors_player_drone.rs` (the two renamed fields). Fragments (`integration/`): `mapping.toml` (the four TUs
`ported`, one sentence of rust_notes each), `types.toml`, `lib_rs.txt`.
