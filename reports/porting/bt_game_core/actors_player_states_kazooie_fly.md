## Findings: bt_game_core::actors::player::states::kazooie::fly (wave 4d, s3/kazooie_fly, TU `overlays/bs/kaz/fly.c`)

All 51 functions of `overlays/bs/kaz/fly.c` (Kazooie's solo flight: take-off, free flight, beak bomb, recovery, crash, bonk, hit, bounce, locked and drone flight, the interrupt answers and the ten state-hook rows with their getters) in `actors/player/states/kazooie/fly.rs`, with the unit tests in `kazooie/fly/tests.rs`. Many of them are the shared helpers of `states::fly` (called with `FlightProfile::KAZOOIE`) or the shared hooks the two TUs have byte for byte; they carry the `_bskazfly` aliases beside the `_bsbfly` ones. Oracle: `oracle.sh run actors_player_states_kazooie_fly actors_player_states_fly actors_player_states_flight_and_carry` (w2-o0003): all three passed, 5 tests each, 0 mismatches (Kazooie 91 s, each test under 400 s).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8080198C_bskazfly` | `flight_bounce_exit` | 3000 | 0 | 0 |
| `func_80801ABC_bskazfly` | `flight_locked_exit` | 3000 | 0 | 0 |
| `func_80801B50_bskazfly` | `flight_drone_enter` | 3000 | 0 | 0 |
| `func_80801B94_bskazfly` | `flight_drone_update` | 3000 | 0 | 0 |
| `func_80801BB4_bskazfly` | `flight_drone_exit` | 3000 | 0 | 0 |
| `func_80800CF4_bskazfly` | `beak_bomb_enter` | 3000 | 0 | 0 |
| `func_80801930_bskazfly` | `flight_bounce_enter` | 3000 | 0 | 0 |
| `func_80801964_bskazfly` | `flight_bounce_update` | 3000 | 0 | 0 |
| `func_808019C8_bskazfly` | `flight_locked_enter` | 3000 | 0 | 0 |
| `func_80801A38_bskazfly` | `flight_locked_update` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_7` | `flight_bounce_hook` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_8` | `flight_locked_hook` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_9` | `flight_drone_hook` | 3000 | 0 | 0 |
| `func_808017B0_bskazfly` | `crash_exit` | 3000 | 0 | 0 |
| `func_80800EB4_bskazfly` | `beak_bomb_update` | 3000 | 0 | 0 |
| `func_80801448_bskazfly` | `crash_enter` | 3000 | 0 | 0 |
| `func_80801640_bskazfly` | `crash_update` | 3000 | 0 | 0 |
| `func_808010DC_bskazfly` | `beak_bomb_exit` | 3000 | 0 | 0 |
| `func_8080111C_bskazfly` | `recovery_enter` | 3000 | 0 | 0 |
| `func_80801800_bskazfly` | `bonk_enter` | 3000 | 0 | 0 |
| `func_80801248_bskazfly` | `recovery_update` | 3000 | 0 | 0 |
| `func_80801320_bskazfly` | `recovery_exit` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_2` | `beak_bomb_hook` | 3000 | 0 | 0 |
| `func_80801898_bskazfly` | `flight_hit_enter` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_3` | `recovery_hook` | 3000 | 0 | 0 |
| `func_80801838_bskazfly` | `knocked_update` | 3000 | 0 | 0 |
| `func_808018D0_bskazfly` | `knocked_update` | 3000 | 0 | 0 |
| `func_80800000_bskazfly` | `spawn_flight_sparkle` | 3000 | 0 | 0 |
| `func_808000AC_bskazfly` | `set_up_flight_movement` | 3000 | 0 | 0 |
| `func_8080185C_bskazfly` | `knocked_exit` | 3000 | 0 | 0 |
| `func_80800128_bskazfly` | `enter_flight_session` | 3000 | 0 | 0 |
| `func_80800188_bskazfly` | `leave_flight_session` | 3000 | 0 | 0 |
| `func_808018F4_bskazfly` | `knocked_exit` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_4` | `crash_hook` | 3000 | 0 | 0 |
| `func_80800974_bskazfly` | `mark_dive_impact` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_5` | `bonk_hook` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_6` | `flight_hit_hook` | 3000 | 0 | 0 |
| `func_808003E0_bskazfly` | `take_off_exit` | 3000 | 0 | 0 |
| `func_808009C8_bskazfly` | `set_dive_phase` | 3000 | 0 | 0 |
| `func_80800248_bskazfly` | `take_off_enter` | 3000 | 0 | 0 |
| `func_80800BDC_bskazfly` | `steer_dive` | 3000 | 0 | 0 |
| `func_80800320_bskazfly` | `take_off_update` | 3000 | 0 | 0 |
| `func_80800D24_bskazfly` | `dive_contact_state` | 3000 | 0 | 0 |
| `func_808013BC_bskazfly` | `crash_dust_ring` | 3000 | 0 | 0 |
| `func_80801550_bskazfly` | `crash_sounds` | 3000 | 0 | 0 |
| `func_8080042C_bskazfly` | `fly_enter` | 3000 | 0 | 0 |
| `func_80801AF0_bskazfly` | `kazooie_flight_interrupt` | 3000 | 0 | 0 |
| `func_80800540_bskazfly` | `fly_update` | 3000 | 0 | 0 |
| `func_808008A8_bskazfly` | `fly_exit` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_0` | `take_off_hook` | 3000 | 0 | 0 |
| `bskazfly_entrypoint_1` | `fly_hook` | 3000 | 0 | 0 |

### Design

The module is thin on purpose: Kazooie's flight and Banjo-Kazooie's are the same code with other literals, and the shared part in `states/fly.rs` already takes a `FlightProfile`. `kazooie::fly` holds `FlightProfile::KAZOOIE` (animations, durations, sounds, speeds, the states of the aim, the recovery's exit states, the dive's ends), the ten hook rows built with `hook_of`, and the functions that differ in structure (the fly update with its single wing sound and the beak-bomb request, the interrupt, the recovery's glide and floor decisions, the crash with the hard-landing call, the bonk and hit, the locked state). The one service the family adds is `land_hard` (`_bssplat_entrypoint_0`, the splat of the crash when the previous state was the tumble) as the narrow trait `KazooieFlightServices`; `KazooieFlightBounds` joins it with `FlightBounds`. The flight's memory (`FlightMemory`) is the one of Banjo-Kazooie's flight; the state ids 0x162 to 0x179 are named in `flight_ids`.

The adapter `port_tests/src/actors_player_states_kazooie_fly.rs` reuses the Banjo-Kazooie adapter (`World`, `Env`, `with_world`, `HookTable`, now `pub(crate)`): `Env::of(file)` names the spec, the lock stack the `is_locked` test needs is loaded through the pointer at +0xF0 of the player's record, and `burst_from_script` tells the two sparkle scripts apart.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `KazooieFlightState` (provisional, `types.toml`) | not a type: the block is `FlightMemory` (`states::memory`), shared with `bs/bfly.c` | both TUs allocate the same 0x20 bytes (`_bastatemem_entrypoint_0(self, 0x20)`) with the same four fields | `types.toml` fragment: the coordinator removes the provisional entry |
| `states/fly.rs` private helpers | `memory`, `phase_of`, `set_phase`, `animation_at`, `set_state`, `set_modes` and the constant `JIGGY_DANCE_REQUEST` widened to `pub(super)` | `kazooie::fly` is a sibling module and calls them; no logic changed | `cargo check` |
| adapters `actors_player_states_fly.rs`, `actors_player_states_flight_and_carry.rs` (other units') | made the Banjo adapter's items `pub(crate)`, `Env::of`, answer of `bakey_held` for `func_80800540_bskazfly`, lock stack loader, sparkle table per script; `Intent::Glide` in `wants` of the flight_and_carry adapter | reuse instead of a copy; the Kazooie recovery asks the glide input | the Banjo and flight_and_carry oracle tests rerun green (w2-o0003) |
| `FlightProfile::KAZOOIE.sparkle` | `ParticleScriptRef(1)` (`KAZOOIE_FLIGHT_SPARKLE`, alias `D_80801C10_bskazfly`), Banjo-Kazooie's is 0 | ROM content: the registry's number is a placeholder; the two scripts must stay distinguishable | `[A]` in the module docs |
| `FlightProfile::KAZOOIE.recovery_exit_states` | the third entry repeats the fly state | Kazooie's flight has no third state to leave the recovery for; the original tests two | module docs |

### C lookups

`bs/kaz/fly.c` was read in full against `bs/bfly.c`: the same K&R calls without arguments (`func_80800128`/`func_80800188` family: the port passes the player, category D), the recovery asks `bainput_func_80097E74` (glide) where Banjo-Kazooie's asks the beak buster, the crash calls the splat when `bs_getPreviousState` is 0xE0, and the locked update calls `func_8009CC68`.

### Glitch candidates and narrowed domains

- Glitch candidates: none beyond those of the shared code (the crash's death test, the doubled read of the squared distance in the beak bomb).
- Narrowed domain 1 (memory): as in `states::fly`: a function that allocates the memory meets none when the previous state is not of class 9.
- Narrowed domain 2 (B-10): `func_80800974_bskazfly` (`mark_dive_impact`) carries `b10` in its spec entry (the stored dive direction just above the smallest normal float, added to the position); DEVIATIONS §5 row in the fragment `deviations_sec5.md`. The other entries pass with the B-10 values (the shared helpers' rows already carry the Banjo-Kazooie verdicts).

### Declarations

`integration/types.toml`: `FlightMemory` (origins `bs/kaz/fly.h:BsKazFly` and `bs/bfly.c:FlyState561`, the latter a `typedef struct {...} FlyState561;` of bfly.c for the same block, size 0x1D; module `bt_game::actors::player::states::memory`; the provisional `KazooieFlightState` is removed). `integration/mapping.toml` sets `overlays/bs/kaz/fly.c` to ported. `integration/lib_rs.txt`: the adapter's module line.

### Deferred closed

None (no entry of `mapping/deferred.toml` for this TU).

### Helpers

Called from other modules: `states::fly` (the shared part, see its report), `actors::player::movement::flight` (`crash_launch`, `flight_next_state`, `landing_next_state`, `leave_flight`, `steer_flight`, `take_off`, `update_wing_sound`), `AttackServices`, `FlightServices`.

### Oracle and gate runs

See the first paragraph. Gate: `gate_full.sh 2 --no-stamp`: GREEN in 1241 s on 24 cores (fmt, clippy -D warnings, cargo test, cargo doc, check_mapping tree/coverage/deferred, lint_port, spec_skeleton --check, types_classify --check, gen_tu_map --check, runner fmt/clippy, runner suite 731 of 731). The fragments and this report were written while it ran, hence no stamp.

### Unit tests

13 tests in `kazooie/fly/tests.rs`: the ten rows name their four functions, the profile's sparkle differs from Banjo-Kazooie's, the state ids equal the table's, and the decisions the oracle's stubs answer alike: a hard hit bonks with health left and knocks out without, leaving the fly state keeps the egg-aim flags for the three states of the aim (Kazooie's ids) and no other, and the recovery's hover runs out only below zero (`<` against `<=`).

### Mutation check

Generated once (`scripts/make_mutants.py`, frozen as `scripts/mutants.toml`): 375 mutants (374 generated, A374 appended) over the 37 targets (comparison, literal, condition, `&&`/`||`, negation, removed-statement, state-id, profile and match-arm mutants of every line of `kazooie/fly.rs`, the swapped and replaced function pointers of the ten rows, the constants).

| Round | Ticket | Mutants | Result |
|---|---|---|---|
| 1 | w2-0001 | 374 | 354 caught by the oracle, 19 survived, 1 build error (kfly-A122: `-1` as a `u32` phase; it stays a build error, unchanged) |
| 2 | w2-0002 (`--only` the 19 survivors and the rewritten one) | 20 | 14 caught by the new unit tests, 5 expected equivalent, 1 survived (kfly-A122, which had been rewritten in place to `u32::MAX` for this round; restored afterwards, see round 4) |
| 3 | w2-0003 (`--only` the same 20 on the tree before the last edit of `mutants.toml`) | 20 | 14 caught by unit tests, 5 expected equivalent, 1 survived (kfly-A122 in its rewritten `u32::MAX` form, equivalent) |
| 4 | w2-0006 (`--only kfly-A374`, on the final tree) | 1 | expected equivalent: kfly-A374 is kfly-A122's compiling form (`u32::MAX`), appended with a new id because a mutant is never rewritten |

The spec's inputs do not reach 14 of the survivors (they are `caught-unit`: stubs that answer alike: the first person's mode, the health after a hit, an exact countdown of zero), so unit tests pin them: the dive's ends (`a_hard_hit_bonks_with_health_left_and_knocks_out_without`), the states of the aim (`leaving_the_fly_state_for_an_aim_keeps_the_egg_aim_flags`, with Kazooie's ids and the Banjo-Kazooie profile as the wrong answer) and the hover boundary (`the_recovery_hover_runs_out_when_the_countdown_goes_below_zero`). Every aliased function has mutants; both knocked pairs (`knocked_update`, `knocked_exit`) are reached by the hook rows of the bonk and of the hit, each with swapped-pointer mutants.

Equivalent mutants (6: A015, A121, A123, A128, A207 and A374, which stands for A122; each with its reason in `mutants.toml`): the sparkle script's placeholder number (kfly-A015); the phase 0 stored in `beak_bomb_enter` (A121, A123 and A374, the compiling form of A122), overwritten by `set_dive_phase(Aiming)`'s phase 1 with no read between; `beak_bomb_exit` with the Banjo-Kazooie profile (A128: the Ending phase reads no profile); `crash_launch` mode 2 against 1 (A207: only mode 0 differs).

Source hash of the result = source hash of the final tree: yes (round 4 runs after this report; nothing is edited after its submit). Equivalents 6, survivors 0, build errors 1 (kfly-A122, kept as it was; its compiling form is A374).

