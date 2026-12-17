# Follow-up N2: the drone seams (W4_P02, worker w2)

Base: main bd9bfb0, runner ed64b38. Behaviour is unchanged: every moved method keeps its original callee,
its signature (but one, below) and its doc; only the trait that declares it changed.

## What changed

1. **`DroneSharedServices`** (`drone.rs`): the 23 methods the drone family declared two to four times
   (`transformation`, `state_animation`, `play_loop_smooth`, `set_modes`, `set_state`, `resting_state`,
   `falling_state`, `frame_delta`, `set_keep_position`, `set_target_speed`, `set_ideal_yaw`, `interrupt_code`,
   `set_reply`, the six `goto_*`, `play_voice_with_volume`, `set_collision_mode`, `reload_model`). It is a
   supertrait of `DroneWalkServices`, `DroneModeServices` and `DroneTransformServices`; `DroneSparkleServices`
   lost its `frame_delta`. `DroneVanishBounds` no longer names `DroneTransformServices`: it bounds
   `DroneSharedServices` (the seven transform methods the vanish calls) plus its own traits.
2. **`StateAnswers`** (new module `actors/player/states/answers.rs`, `pub mod answers;` in `states.rs`): the narrow cut
   of `StateMachineWorld` the concrete world implements by forwarding: `answer_interrupt`,
   `answer_interrupt_later`, `answer_interrupt_carrying`, `drone_state`, `state_from_flags`, `attack_state`.
   `DroneInterruptServices`, `WalkServices` and `JumpServices` are subtraits (so their bounds are unchanged);
   the hook tables name `<W as StateAnswers>::...`. At the three call sites where `AttackServices` also
   applies (`climb.rs`, `rest.rs`, `fly.rs`) the call is written `<W as AttackServices>::answer_interrupt`.
3. **`FlightCalls`** (`feathery_flap.rs`): the six methods jump redeclared (`stick_angle_in_view`,
   `will_take_fall_damage`, `wants`, `can_grip_grab`, `play_sound`, `spawn_player_sparkle`); `FlightServices: FlightCalls`,
   `JumpServices: FlightCalls`. The flight code is unchanged apart from the UFCS paths (`<W as FlightCalls>`).
   `wants` documents the four intents the jump asks for; the flight adapter now answers all of them (flight itself
   still asks two/three).
4. **`DroneModeServices::set_collision_mode`** takes a `CollisionMode` (was `i32`); `fall_die`, `vanish`, `transform`
   pass named values (`NORMAL_COLLISION`/`FALL_COLLISION`, `CollisionMode::SWEEP`, `CollisionMode(6)`), the adapter
   hands over `mode.0`: same value.
5. Adapters and probes follow: the shared methods are one `impl DroneSharedServices` per world, the answers one
   `impl StateAnswers`, the six flight calls one `impl FlightCalls` (the `AtkWorld` of walk/jump/flight shares one
   of each: `StateAnswers` in the walk adapter, `FlightCalls` in the flight adapter).

Left as they are (coordinator's decisions): `DroneTransformBounds`/`DroneVanishBounds` (the real per-mode bounds of
`DroneModesBounds`), `DroneSparkleTablesWorld` (**leftover**: waits for N3's solo tables; the root `StateTables`
is not on main), the 8 restated big-world methods in `DroneTransformServices`, `player_position` (Walk/Mode with
a player argument, Transform without: the names clash, so it stays out of the shared trait), `set_backpack_pose`
(narrow redeclaration of `AppearanceWorld`), and `state_has_bits`: the original returns the raw word, while
`StateMachineWorld::state_has` takes `StateTraits` and answers a `bool`: a different contract, so it stays declared in `JumpServices`.
Cost accepted: the drone adapters and probes carry `unreachable!` stubs for the shared methods and answers they never reach.

## Files

banjo-refactoring (`crates/bt-game-core/src/actors/player/`): `states.rs` (one `pub mod answers;`),
`states/answers.rs` (new), `states/drone.rs`, `states/drone/{transform,vanish,fall_die}.rs`,
`states/drone/{mode_probe,other_probe,walk_probe}.rs` (cfg(test) probes), `states/walk.rs`, `states/jump.rs`,
`states/feathery_flap.rs`, `states/fly.rs`, `states/fly/test_world.rs`, `states/kazooie/fly.rs`; path swaps only:
`ow.rs`, `rebound.rs`, `splat.rs`, `twirl.rs`, `turn.rs`, `stand.rs`, `stand/tests.rs`, and the fully qualified
`AttackServices` call in `climb.rs` and `rest.rs`.

mips-runner (`port_tests/src/`, no change in `runner/`): `actors_player_states_{drone,drone_modes,drone_walks,jump,walk,flight_and_carry,stand}.rs`,
`actors_player_states_state_hook_world.rs` (hand-edited hunks for these traits only, 82 lines; not regenerated, not reordered).

No `integration/` fragment: no new shared type, no new `pub mod` line for port_tests.

## Checks

- Unit tests: `cargo test -p bt_game_core --lib actors::player::states`: 1162 passed.
- rustfmt, clippy `-D warnings` (lib, tests; port_tests lib), `cargo doc`, `cargo fmt --check` in both repos: clean.
- Oracle (`oracle.sh run`, `--test` only), all `with mismatches: 0`: `drone` (w2-o0001), `drone_modes` (w2-o0002), then in one
  ticket w2-o0003 `drone_walks`, `jump`, `walk`, `flight_and_carry`, `kazooie_fly`, `stand`, `state_hook`, `climb`, `rest`,
  and `fly` (w2-o0004): 12 tests, all passed.

## Mutation

Job file `w2/scripts/mutants.toml` (generated once by `scripts/gen_mutants.py`, then only appended): 179 mutants on every changed
body: the delegations of `drone_answer_interrupt{,_later}`, every hook-table entry that moved to `<W as StateAnswers>`,
the `AttackServices::answer_interrupt` calls in fly/kazooie fly/climb/rest, the `FlightCalls` calls in fly (intent, sound, angle),
the `CollisionMode` values and consts of fall_die/vanish/transform, and the argument routing (callees, `int`/`float` arguments,
answers) of the moved adapter impls (`DroneSharedServices` in drone/drone_modes/drone_walks, `StateAnswers`, `FlightCalls`).
Three tickets, all with "source hash of the result = source hash of the final tree: yes" (hash `0b8409d1c8f4`, reports excluded):

| ticket | mutants | result |
|---|---|---|
| w2-0001 (n2-000..099) | 100 | 92 caught, 1 caught-unit, 1 build-error, 6 survived (all resolved below) |
| w2-0002 (n2-100..174) | 75 | 69 caught, 4 survived (resolved below), 2 expected-equivalent |
| w2-0003 (n2-175..178) | 4 | 1 caught, 3 expected-equivalent |

Resolution of everything that was not `caught` (each by an appended id; no mutant was edited):
- n2-005 build-error (`AttackServices` not imported in splat.rs): compiling copy n2-168, caught.
- n2-026/027/033/034 survived: wrong target (the Banjo fly.rs belongs to the `fly` test, which I had not run);
  `fly` oracle run (w2-o0004, green) and retargeted copies n2-169..172: n2-170/171/172 caught, n2-169 see below.
- n2-169 (fly.rs:1225, `answer_interrupt_hook` body): no oracle entry reaches it; it is the state-table entry `func_80099B94`
  that the fly test compares by identity. Marked equivalent-by-unreachability (n2-178, `expect = "equivalent"`).
  It is a gap of the oracle, not of this follow-up: the body is a one-line delegation.
- n2-041/042 (vanish:250, transform:395): `CollisionMode::SWEEP` is `CollisionMode(1)`: equivalent (n2-173/174).
- n2-142/143 (adapter `StateAnswers::answer_interrupt_later` / `_carrying`): only hook tables name these answers; no oracle entry
  calls them: unreachable (n2-175/176). n2-144 (`drone_state`'s `JumpTo` arm) was aimed at the wrong test; the climb test
  catches it (n2-177).
- n2-030 (rest.rs:366) is `caught-unit` (`rest::tests::the_interrupt_is_the_resident_answer`): `rest_answer_interrupt` is a table
  entry, not an oracle entry; the unit test covers it.

Final tally: the first-round survivors, build error and wrong-target runs are superseded by the appended ids above. What stands is 1 caught-unit (n2-030), 5 expected-equivalent (n2-173..176 and n2-178: two same-value, three unreachable) and the rest caught; build-error 0, not-applied 0, nothing unexplained.
