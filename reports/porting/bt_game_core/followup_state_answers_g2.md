# Follow-up A11, group 2: the Kazooie group takes `StateAnswers` as a supertrait

Worker w2 (W4_P02), author's go 2026-12-17, brief `claude-workspace/wave4/coord/4d/msg_fu-answers-g2.txt`, on main 56a7b84 / runner aefd1ac.

## What changed

- `KazooieServices` (`kazooie.rs`: `answer_interrupt`, `answer_interrupt_carrying`, `state_from_flags`, `drone_state`), `KazooieMovesServices` (`kazooie/die.rs`), `FlightStateServices` (`fly.rs`), `DieServices` (`die.rs`), `TimeoutServices` (`timeout.rs`) and `SiloWaitServices` (`silo_wait.rs`) (all `answer_interrupt_later`): the redeclared methods are gone, each trait is `: StateAnswers`. 9 methods in 6 traits.
- Qualified calls and hook-table paths (`<W as KazooieMovesServices>::answer_interrupt_later`, `KazooieServices::drone_state(..)` and so on) now name `StateAnswers`: 14 crate files (flamethrower, fly, egg_fire, crouch, swim, wading_boots, crash_out, banjo/sack_pack, kazooie/{glide, egg_fire, hook_tests, crouch, swim, talon_torpedo}) and 4 port_tests files (state_hook_world, kazooie_talon_torpedo, die, kazooie_moves), plus the `use ...answers::StateAnswers;` lines. `crouch.rs`: `world.attack_state(..)` became `CrouchServices::attack_state(world, player, next)` (the name now also comes from `StateAnswers`; the callee is unchanged, `func_800A055C`).
- Impls: where a world already implemented `StateAnswers` (also through the shared `rest_services.inc`, `KzWorld`; the walk/talon-trot adapters, `AtkWorld`, `TrotWorld`; `beak_barge::probe::AttackProbe` in walk.rs; the one `HookWorld` impl) the method is deleted; the stub callees are the same ones. Where it did not, the world got one `impl StateAnswers` with the moved methods and `unreachable!("StateAnswers")` for the rest: `GlideWorld`, `DiveWorld`, `ClusterWorld`, `BanjoSwimWorld`, `ride/test_world.rs` `TestWorld`, `fly/test_world.rs` `TestWorld` (marked "A11: StateAnswers impl, shared with group 1", the coordinator merges it with group 1's copy), each as one hunk marked "A11: StateAnswers impl".
- No behaviour changes: every moved method keeps its body; no function body of the ported code changed.

## Shared file: `kazooie/rest_stubs.rs` (with the coordinator's go)

Five worlds with a marker impl have logging answers (`SackWorld`, `ShackWorld`, `SwimWorld`, wading_boots `TestWorld`, kazooie `hook_tests` `TestWorld`). The blanket `impl<W: UnreachableRestWorld> StateAnswers for W` excluded an own impl, so `UnreachableRestWorld` got six provided methods (default `unreachable!("StateAnswers")`); the blanket impl forwards to them; the five worlds override the answers inside their existing `impl UnreachableRestWorld for X`. Final hunk: the trait `UnreachableRestWorld { fn answer_interrupt, answer_interrupt_later, answer_interrupt_carrying, drone_state, state_from_flags, attack_state }` with the canonical doc text of the coordinator (a11_rest_stubs_canonical.rs.txt), and `impl<W: UnreachableRestWorld> StateAnswers for W { fn m(..) { UnreachableRestWorld::m(self, ..) } }` for the same six. Other marker worlds are unchanged.

## Overlaps with other groups (coordinator's notes)

- `fly/test_world.rs` `TestWorld` (AttackServices + `FlightStateServices`): one marked hunk "A11: StateAnswers impl, shared with group 1" (six methods `unreachable!`); group 1 adds an identical one; to merge at integration.
- `die.rs` `answer_death_interrupt`: not touched by me (its `world.answer_interrupt_later(player)` call stays as it is, group 1 rewrites it to `<W as StateAnswers>::answer_interrupt_later(world, player, ..)`).
- The die.rs test world `AttackProbe` and the port_tests `AtkWorld` (die, fly), `TrotWorld` already had a `StateAnswers` impl in the walk/talon-trot adapters: nothing added there.

## Checks

- Unit tests `cargo test -p bt_game_core --lib`: 5203 passed. `cargo fmt --check` both repositories, clippy `-D warnings` (`bt_game_core --lib --tests`, `port_tests --lib`), `cargo doc -p bt_game_core --no-deps`: 0 warnings.
- Oracle: 2 tickets, 19 tests, 0 mismatches, store 100 % proven: `w2-o0001` die, fly, kazooie_moves, kazooie_talon_torpedo, scenes, state_hook, banjo_swim, crouch_cluster, kazooie, kazooie_fly, kazooie_glide, kazooie_swim; `w2-o0002` kazooie_wading_boots, sack_pack, shack_pack, snooze_pack, swim, swim_underwater, wading_boots. No ORACLE STORE ALARM.
- Mutants: none. Per file the change is a pure removal of redeclared methods, a path change of a call or hook table, or (rest_stubs.rs and the new impls) test-only forwarding/`unreachable!` code; no body of the ported functions changed.
