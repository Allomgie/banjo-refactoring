# Follow-up A11, group 4: the transformations take `StateAnswers` as a supertrait (worker w4, W4_P04)

Brief `msg_fu-answers-g4.txt`, on main 56a7b84 / runner aefd1ac. Pattern: a trait takes `StateAnswers` as a supertrait (`trait X: StateAnswers`) and drops only its redeclared answer methods; the impls of the removed methods are deleted where the world already implements `StateAnswers`, else the body moves into a new `impl StateAnswers`.

## Traits

| trait (file) | removed | supertrait |
|---|---|---|
| `TrexServices` (trex/states.rs) | `answer_interrupt` | yes |
| `DetonatorStates` (detonator/states.rs) | `answer_interrupt`, `answer_interrupt_later` | yes |
| `TaxiPackServices` (states/taxi_pack.rs) | `state_from_flags` | yes |
| `SnowballServices`, `VanServices`, `WasherServices`, `BeeServices`, `StonyServices` | `state_from_flags` (stony's parameter was `next`) | yes |

43 impl methods deleted in 20 files (crate test worlds and port_tests adapters); the nine declarations in the traits.

## Calls and hook tables

- The seven qualified calls `DetonatorStates::answer_interrupt(world, player)` (washing_machine, stony, submarine, bee states and fly, snowball, van) are `StateAnswers::answer_interrupt(world, player)` now; unused `DetonatorStates` imports dropped (washing_machine, snowball, bee fly).
- taxi_pack.rs: four unqualified `world.answer_interrupt(player)` became ambiguous (`AttackServices` and `StateAnswers` both in the bound); they are written `<W as AttackServices>::answer_interrupt(world, player)` like the eight neighbours. Group 1 (W4_P03) rewrites them; its version wins at the integration (coordinator).
- Hook tables: unchanged (the hook functions' bodies only changed the path of the call).

## Worlds that got an `impl StateAnswers`

- Port_tests adapters on the shared `actors_transformations_rest_services.inc` (TntWorld, StonyWorld, SubWorld, WasherWorld, SnowballWorld, TrexWorld, BeeWorld, VanWorld, MumWorld, KazWorld) and HookWorld already implemented it; the removed methods are simply deleted.
- **`TaxiWorld` (port_tests `actors_player_states_taxi_pack.rs`): one new `impl StateAnswers`, marked "A11: StateAnswers impl, shared with group 1".** `answer_interrupt` has the body of the world's `AttackServices` method (`ask("func_80099B94")`), `state_from_flags` the body of the removed `TaxiPackServices` method (`ask_with("func_800A02DC", ...)`), the other four are `unreachable!()`. W4_P03 adds an impl for the same world in w3; the coordinator merges the two at integration, keeping this `state_from_flags` body.
- Crate test worlds with their own all-`unreachable!` impl: `mumbo::states::idle::tests::DecisionWorld`, `trex::states::tests::DecisionWorld`, `washing_machine::component::tests::AimWorld`.
- Marker worlds (`UnreachableRestWorld`: bee/stony hook_tests, submarine hook_tests, vehicle_swim tests, golden_goliath test_world, trex RowWorld) get their answers from the blanket impl; those that logged an answer override it, see below.

## Shared-file edits

- `states/kazooie/rest_stubs.rs` (owned by group 2, W4_P02): **the canonical text** of `claude-workspace/wave4/coord/4d/a11_rest_stubs_canonical.rs.txt` applied verbatim: `UnreachableRestWorld` has the six `StateAnswers` methods as provided methods (default `unreachable!`), the blanket `StateAnswers` impl forwards to them. Needed because the logging test worlds of this group cannot implement `StateAnswers` themselves (overlap with the blanket). The marker worlds override inside their existing `impl UnreachableRestWorld for TestWorld {}` with exactly the logging they had: bee hook_tests (`answered.push(player)`), stony hook_tests and vehicle_swim tests (`answered += 1`), golden_goliath test_world (`visit("answer_interrupt")`).
- `actors_player_states_state_hook_world.rs` (shared HookWorld): the removed methods deleted, local hunks.
- taxi_pack.rs unit test `the_idle_and_the_walk_end_with_the_ground_tail`: the probe (`AttackProbe`, walk.rs) logs `state_from_flags(PlayerStateId(n),)` since the answer lives in its `StateAnswers` impl; the two asserts follow that format (same assertion, other log text; the old wrapper logged `state_from_flags<n>`).

## Oracle runs

16 tickets, w4-o0001 .. w4-o0016, all green on the first run (no mismatch, no ORACLE STORE ALARM): detonator, stony, vehicle_swim, van, submarine_states, washing_machine, mumbo_states, mumbo_swim, snowball, trex, trex_large, golden_goliath, bee_states, clockwork_kazooie, taxi_pack (states), state_hook. The oracle tickets ran before the last edit; the last edits (`rest_stubs.rs`, the marker overrides, the taxi_pack test asserts) are all `#[cfg(test)]` code. Unit tests `actors::` 2512 passed.

## Mutation

None needed, per file:
- Pure removals of redeclared methods and impls: all 20 files with impls, the eight trait declarations.
- Path changes of calls (`DetonatorStates::` to `StateAnswers::` in seven hook/answer functions; four `world.answer_interrupt` to `<W as AttackServices>::` in taxi_pack.rs): no body logic changed, the oracle runs above cover each (they would fail on a wrong callee: the adapters answer each callee by its own stub address).
- New impls and test overrides are test code or adapter code covered by the oracle runs.

## Lints

`cargo fmt`, clippy `-D warnings`, `cargo doc` (`-D warnings`), `lint_port.py`, `check_mapping.py tree|coverage` clean in both repositories.
