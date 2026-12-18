# Follow-up A11, group 3: Ride, Talk, SplitUp, JiggyDance take StateAnswers; the answer calls are plain

Worker w3 (W4_P03), author's go 2026-12-17; brief `claude-workspace/wave4/coord/4d/msg_fu-answers-g3.txt`. On main 847cf6f / runner 4417724 (groups 1, 4, 2 are 473 to 475). No git was used; nothing is committed.

## Group 3

- `ride.rs` `RideServices`, `talk.rs` `TalkServices`, `split_up.rs` `SplitUpServices` (`answer_interrupt`, `answer_interrupt_later` dropped), `jiggy_dance.rs` `JiggyDanceServices` (both dropped): each is now `trait X: StateAnswers` and declares none of the redeclared answers. Their calls were already plain `world.answer_interrupt(player)`.
- Impls: `ride/test_world.rs`: the five duplicate bodies in the Ride/Talk/SplitUp/JiggyDance impls are gone; its existing `impl StateAnswers for TestWorld` now logs `answer_interrupt` (it was `unreachable!`). port_tests `actors_player_states_state_hook_world.rs`: the five `unimplemented!` methods deleted (the world's `StateAnswers` impl is the existing one); `actors_player_states_scenes.rs`: the six methods of `TrotWorld` deleted (its `StateAnswers` impl is the talon-trot world macro's, which asks `func_80099B94`, `func_80099AA8` itself).

## Cleanup of the qualified calls

All 29 direct qualified calls `<W as StateAnswers>::answer_interrupt(world, player)` (also `_later`, `state_from_flags`; 13 crate files: rest, talon_trot (+movement, situations, shoes), taxi_pack, first_person, climb, carry, fly, wonderwing, die, kazooie/fly) are plain `world.answer_interrupt(player)` etc., including the two through `DieServices` / `TaxiPackServices` that group 1 had left (those traits no longer declare them). Unused `StateAnswers` imports are removed; files that only linked it in docs have it as `#[cfg(doc)]`. port_tests had no qualified direct calls left.

Qualified forms that stay: the 76 hook-table / function-pointer paths `<P as StateAnswers>::answer_interrupt[_later|_carrying]` (a path is the only way to name the function as a value; same form as before), nothing else. No direct qualified call is needed any more: no world has two methods of these names through its bounds.

Grep check (declarations in traits, multi-line included): the six answers (`answer_interrupt`, `answer_interrupt_later`, `answer_interrupt_carrying`, `state_from_flags`, `drone_state`, `attack_state`) are declared only by `StateMachineWorld` (state_machine.rs, the origin), `StateAnswers` (states/answers.rs) and `CrouchServices::attack_state` (crouch.rs:174, same name, ground half only, another signature: stays).

## Mutants

None, by the brief: removals of redeclared methods and path / call-syntax changes (`<W as StateAnswers>::f(world, ..)` to `world.f(..)` resolve to the same method), test worlds and adapters only. Per file: ride.rs, talk.rs, split_up.rs, jiggy_dance.rs: trait declaration; ride/test_world.rs, state_hook_world.rs, scenes.rs: test worlds / adapters; the 13 cleanup files: call syntax.

## Tests

- `cargo test -p bt_game_core --lib actors::` 2512 passed. Lints: rustfmt, clippy `-D warnings` (crate all targets, port_tests lib), doc `-D warnings`, `cargo fmt --check` both repos, lint_port, check_mapping, gen_tu_map clean.
- Oracle: 2 tickets (w3-o0001, w3-o0002), 16 binaries PASSED: scenes, state_hook, rest, talon_trot, talon_trot_shoes, talon_trot_situations, taxi_pack, first_person_states, climb, flight_and_carry, fly, kazooie_fly; wonderwing, die, jump, walk.

## A11 in short

`StateAnswers` (actors/player/states/answers.rs) now owns the interrupt answers (`answer_interrupt`, `_later`, `_carrying`) and the three state answers (`drone_state`, `state_from_flags`, `attack_state`); every service trait that needed them takes it as a supertrait (`trait X: StateAnswers`) and declares none. `StateMachineWorld` keeps its own declarations (the origin; the concrete world implements `StateAnswers` by forwarding), and `CrouchServices::attack_state` stays (another callee signature). Calls are plain method calls; only hook tables name the path `<P as StateAnswers>::...`. Four groups: 1 (AttackServices, 473), 4 (transformations, 474), 2 (Kazooie group, 475), 3 (this).
