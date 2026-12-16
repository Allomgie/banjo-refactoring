# Follow-up: Mumbo's breath bubble as a direct call (wave 4d)

Worker w3 (W4_P03), author's go 2026-12-16. Brief: `claude-workspace/wave4/coord/4d/msg_w4d-fu-mumbo-breath.txt`.

## What changed

`s3/swim` (445) ported the breath bubble once as `actors::player::states::swim::spawn_breath_bubble`, with both aliases (`func_80800030_bsswim`, `func_80800000_bsmumswim`). Mumbo's swim states still reached it through their own seam, the trait `MumboBreathServices`, and Mumbo's oracle adapter re-coded the bubble by hand. Now:

- Mumbo's `idle_update` (`func_8080056C_bsmumswim`) calls `swim::spawn_breath_bubble(world, player)` directly. `MumboBreathServices` is gone (trait, bound, adapter impl, doc lines that named it).
- The bubble has its own narrow bound, exactly what it calls:
  - `BreathWaterServices` (new, one method `surface_water_found`, callee `func_80096544`; moved out of `SwimSurfaceServices`, which now has one method fewer),
  - `BreathBubbleBounds: KazooieSwimServices + BreathWaterServices` (blanket impl), the bubble's other calls (`swim_rng_mut`, `model_point`, `spawn_player_air_bubbles`, `set_emitter_velocity_box`, `start_emitter`) being methods of `KazooieSwimServices` already.
  - `spawn_breath_bubble<W: BreathBubbleBounds>` (the body is unchanged).
  - `SwimBounds` now also requires `BreathBubbleBounds`; `MumboSwimBounds: MumboBounds + KazooieSwimServices + BreathBubbleBounds`.
- No method was added to a widely implemented trait. The implementors of `SwimSurfaceServices` were two (grepped): the swim unit's test world `SwimWorld` and the swim adapter's `KzWorld`; both moved the one method into an `impl BreathWaterServices`.
- Mumbo's adapter drops the hand-coded bubble; `MumWorld` implements `BreathWaterServices` by `plain_int("func_80096544") != 0` (the stub it answered before), so the oracle compares the real bubble inside `idle_update`.

## Files

- `crates/bt-game-core/src/actors/player/states/swim.rs`: the two new traits and `SwimBounds`; `SwimSurfaceServices` loses `surface_water_found`; `spawn_breath_bubble`'s bound; module doc.
- `crates/bt-game-core/src/actors/player/states/swim/world.rs`: the test world implements `BreathWaterServices`.
- `crates/bt-game-core/src/actors/transformations/mumbo/states/swim.rs`: the direct call, the new bound, the trait removed, docs.
- `port_tests/src/actors_player_states_swim.rs`: the swim adapter's `impl BreathWaterServices for KzWorld`.
- `port_tests/src/actors_transformations_mumbo_states/swim.rs`: the hand-coded bubble replaced by `impl BreathWaterServices for MumWorld`; docs.
- Fragment `workers/w3/integration/mapping.toml`: the `rust_notes` of `overlays/bs/mum/swim.c` name the direct call and the bound (no status change; no deferred entry existed).
- Old reports that name `MumboBreathServices` (`actors_player_states_kazooie_swim.md`) stay as history.

## Oracle runs

2 runs: `w3-o0001` (`actors_transformations_mumbo_swim`: 23 entries, 0 mismatches, 69000 cases) and `w3-o0002` (`actors_player_states_swim`: 22 entries, 0 mismatches, 66000 cases). No oracle store alarm.

## Gate

`gate_full.sh 3 --no-stamp`, two runs. The first was red only for a `rustdoc::redundant_explicit_links` in the module doc of Mumbo's swim module (fixed: a doc-only change after the oracle runs); fmt, clippy (debug and release), tests, mapping checks, `lint_port.py`, types and the runner suite (1024 of 1024) were green. The second run on the final tree is reported to the coordinator with the final message.

## Mutation

`scripts/mutants.toml` (4 mutants, frozen, one ticket): in Mumbo's `idle_update` the new call removed (`call-removed`), called twice (`call-twice`) and replaced by the ripple (`call-replaced-by-ripple`), and the adapter's water answer inverted (`adapter-water-found-inverted`, `runner:` file). No mutants on trait-bound lines or cfg(test) files (the narrowed `spawn_breath_bubble` signature has no body change). Ticket: `w3-0001` (the result's last line is quoted in the message to the coordinator).
