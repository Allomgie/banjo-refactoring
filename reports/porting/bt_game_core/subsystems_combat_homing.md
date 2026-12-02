# Findings report: `bt_game_core::subsystems::combat::homing` (wave 4d, unit l9/homing)

Port of `overlays/su/missilehome.c` (segment `sumissilehome`): a projectile's homing, the 0x14-byte record
the stinger, the torpedo and the eggs keep in their own state, and the two per-frame steps that use it.
Plan: `plans/4d/l9/homing.md`. File: `crates/bt-game-core/src/subsystems/combat/homing.rs`. Specification:
`verification/specs/bt_game_core/subsystems/combat_homing.toml`. Adapter and test:
`port_tests/src/subsystems_combat_homing.rs`, `port_tests/tests/subsystems_combat_homing.rs`.

## Functions (9 of 9, 800 bytes)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `sumissilehome_entrypoint_0` (76 B) | `Homing::reset` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_1` (20 B) | `Homing::track_actors` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_2` (24 B) | `Homing::limit_turn` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_3` (12 B) | `Homing::set_searcher` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_4` (12 B) | `Homing::set_track_player` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_5` (232 B) | `search_target` | 400 | 0 | 0 |
| `sumissilehome_entrypoint_6` (216 B) | `steer` | 400 | 0 | 0 (after the B-10 switch, below) |
| `func_80800178_sumissilehome` (80 B) | `turn_at_once` | 400 | 0 | 0 (as above) |
| `func_808001C8_sumissilehome` (128 B) | `turn_limited` | 400 | 0 | 0 (as above) |

Every item carries its `#[doc(alias)]`. The oracle test runs all nine entries (final run w2-o0006: 9 entry
lines, 0 mismatches). The actor link (`subaddielink_entrypoint_0`, `_1`, `_4`, `_2`) runs for real on both
sides over the actor array the test builds (a vector of four actors, the markers' actor indexes inside it,
the link's number the marker's running number in half of the cases); the services of the rest of the game
are stubs (the cone search for markers, the nearest target point, the cone search for players, the map
option test, the player's position, the frame's time step). The test makes the player stub answer -1 and 7
and draws the map option's answer (0 or 1) itself (the spec's `random_bool` came out as 0 in every case: the first mutation round showed it, the player search was never reached), puts the turns' target on the position in a sixth of the cases and zeroes the velocity in an
eighth.

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `HomingEnv` (the supertrait list `ActorWorld + CollisionWorld + ManagerWorld + PlayerWorld + EngineWorld`) | `HomingEnv: ActorWorld` with six methods of its own: `nearest_marker_in_cone`, `nearest_target_point`, `nearest_player_in_cone`, `players_hit_players`, `player_position`, `frame_delta`. The concrete World implements them by calling the functions of the other units. F6 and F7 keep their signatures. | On main the marker and target-point searches are free functions with large bounds (`GridWorld`, `CollisionState`, `FrameworkWorld`), the player search is a free function over `PlayerWorld + PartyWorld`, and `PlayerWorld` alone has about 200 methods: the plan's bound would make every adapter implement hundreds of methods it never calls (brief rule 12: prefer a narrow trait). | `subsystems/collision/area.rs`, `actors/framework/player_sense.rs`, `actors/player/api.rs` |
| §4 `Homing` | The field types are the plan's (`searcher: PlayerSlot`, `target_player: Option<PlayerSlot>`, `track_actor: bool`, `turn_mode: TurnMode`); the type is catalogued with size 0x14 (4d-0's entry said 0x10, the link being 8 bytes at +0x0C). | The plan's Q-4dL9-10 (answered). | types.toml fragment |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| all nine (the TU, 145 lines) | plan unclear (the order of the stub calls and the byte stores) | The plan was right; the lookup confirmed that `_5` writes the player byte (`-1` by default) whenever players are tracked, that the search passes `(s8) homing[0]` to the player search, and that the velocity is read at `projectile + 0x28` and the position at `projectile + 4`. |
| `_6` | glitch (G5), the assembly of `banjotooie_decompressed.elf` | The local `target_pos` is at sp+36 and is written only by `func_8010A2FC`; with no point within reach the original steers towards whatever the slot held. |

## Glitch candidates and narrowed domains

- **G5** (`steer`): a tracked actor whose target points all lie out of reach. The port panics with
  "homing: no target point within reach"; DEVIATIONS row in `integration/deviations.md`. The oracle cannot
  see it (the stub always writes the point; it is an assumption \[A\], not verified); a unit test
  (`a_tracked_actor_out_of_reach_is_a_glitch_candidate`) covers the panic.
- No narrowed domain. The raw values of the record are those of the plan's §9 (`target_player` -1 to 7,
  `searcher` any byte, `track_player` 0, 1, 2, 0xFF, `turn_mode` 0 to 3); the marker's actor index lies
  inside the test's vector (the original reads beyond it, the port panics in the kit's link: the glitch
  candidate of `kit::link::validate`, not of this unit).

## Subnormal results (B-10)

The three entries that turn a velocity (`steer`, `turn_at_once`, `turn_limited`) have the `b10` switch on with
its reason: a target component just above the smallest normal float differs from the position by a subnormal,
which the console flushes and the PC keeps (the effect already listed for `func_800EFB24`, `func_800EF368` and
`func_800EF334` in DEVIATIONS §5). Without the switch the first run showed 3, 28 and 1 mismatches of 400
cases, all in the flush of a velocity component. Unreachable through the callers (world coordinates); row in
`integration/deviations_sec5.md`.

## Mutation check

First job w2-0001 (46 mutants, scripts/mutants.toml): 39 caught, 6 caught-unit, 1 survived. The survivor
`m29` (the cone's length and radius swapped in the player search) and the unit-only `m25`, `m27`, `m28`
showed that the player search was never reached (the map stub's `random_bool` is 0 in every case): the test
now draws the answers, and the second job (below) re-runs them. `m12`, `m13` (the searcher's byte truncation) and `m44` (`turn_limited` without its last `set_length`)
were caught by the unit tests (the tool lists the unit verdict when a unit test fails, whether or not the
oracle fails too). The result of the second job is in the final message.

## Declarations

None added beyond the plan's, except the narrow trait (above). Nothing found missing: the link
(`TrackedActor::clear`, `track`, `actor`) and the vector functions are on main.

## Deferred entries closed

None (the TU had no deferred entry).

## Names across groups

`HomingEnv` (now a narrow trait of six methods; the concrete World implements it), `TurnMode` (homing's, a
byte newtype: not the player's `actors::player::TurnMode`), `HomingTurnMode` (its catalogue name).

## Helpers

None: `subsystems_combat_homing` exposes `SPEC` and `candidate`.

## Files and fragments

- Port: `subsystems/combat/homing.rs` (code and 12 unit tests); `verification/specs/bt_game_core/subsystems/combat_homing.toml`.
- Runner: `port_tests/src/subsystems_combat_homing.rs`, `port_tests/tests/subsystems_combat_homing.rs`,
  `pub mod subsystems_combat_homing;` in `lib.rs` (and `integration/lib_rs.txt`).
- Fragments (`workers/w2/integration/`): `mapping.toml` (rust_notes plus one sentence, `status = "ported"`: all nine
  functions of the TU are on main), `types.toml` (`Homing` complete with its fields, `HomingTurnMode`),
  `deviations.md` (G5), `deviations_sec5.md` (B-10), `lib_rs.txt`.

## Runs

Oracle runs of `subsystems_combat_homing`: 6 (w2-o0001: a TOML syntax error in the spec; w2-o0002:
the vector helper `func_800EF334` missing from `allow`; w2-o0003: the subnormal mismatches above; w2-o0004
green; w2-o0005 green with a temporary count of the player path, which showed it was never taken; w2-o0006
green with the drawn answers, the final run). Gate runs: see the final message.
