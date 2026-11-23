## Findings: bt_game_core::subsystems::effects (step `rest_effects`, wave 4b; plan `g4/effects.md`; from `core2/1E78BF0.c`, `core2/1E8DCD0.c`, `core2/1EE27C0.c`)

Ported and compared: all **15 functions** of the brief, in `crates/bt-game-core/src/subsystems/effects.rs`
(below K0-D's declarations, which are unchanged): `func_8009FBB0`, `func_8009FC34`, `func_8009FC80`,
`func_8009FD24` (`spawn_player_air_bubbles`, `_ripple`, `_sparkle`, `_splash`), `func_800B4470`
(`spawn_debris`), `func_801094E0`, `func_80109518`, `func_80109524` (`spawn_hit_flash`, `hit_spark_script`,
`hit_spark_sprite`), `func_80109538` (`spawn_hit_effect`), `func_80109600`, `func_8010963C`, `func_801096C8`
(`spawn_hit_sparks`, `_at`, `spawn_hit_flash_only`), `func_8010965C` (`spawn_custom_hit_sparks`),
`func_80109704`, `func_80109748` (`spawn_debris_column_at`, `spawn_debris_column`). Nothing is deferred.
The plan had no core functions.

Verification: three specifications, one per TU (the specification format has one `tu`):
`verification/specs/bt_game_core/subsystems/effects.toml` (4 entries), `effects_debris.toml` (4 entries: the
direction and the colour present or NULL, a `ptr` input standing for NULL), `effects_hit_sparks.toml` (16
entries, with and without an attacker); adapter `port_tests/src/subsystems_effects.rs` with the helper
`subsystems_effects_world.rs` (the world `FxWorld`); test `port_tests/tests/subsystems_effects.rs`. 500 cases
per entry (12 000 in all), **0 mismatches**. Verification kind: snapshot, confirmed (the state is the random
generator's seed and the log of the stubs). Unit tests: 4 (kind 0 against kinds 1 and 2, kind 3 and variant 3
panic, the rows by index). Runs until green: oracle test 4 (first: the pass-through pointers of the inputs and
the random generator's inner function `func_800DC0C0` that must be `allow`ed; second: the debris sprites'
ROM words missing from the hit-spark specification; third: a wrong guess about `func_800DC128`, below); the
gate: see the answer.

### Functions

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| `func_8009FBB0` | 500; water height random (finite and not) | – | none (first run: the test passed the input pointer as a local, test fault) |
| `func_8009FC34` | 500 | – | none |
| `func_8009FC80` | 500, the generator's seeds special (0, 1, all ones, the seeds of the extreme unit floats) | – | none (first run: `func_800DC0C0` not allowed) |
| `func_8009FD24` | 500; in water and not, `from_feet` 0, 1, 2, -1; the yaw near the edges of an `s16` (`yaw ± 35` crossing 32767), whole and with fractions, random bits in a fifth | float traps of the four conversions | none |
| `func_800B4470` | 4 x 500; kinds 0 to 2, direction none, unit and large (the scaled velocity leaves an `s16` and an `i32`), colour none and present, flag 0, 1, -1, lift 0.0, 1.0, 50.0 and random, lifetime 0.0 | 30 to 39 per entry (the velocity's conversions) | none |
| `func_801094E0` | 500 | – | none |
| `func_80109518`, `func_80109524` | 500; variants 0 to 2 | – | none |
| `func_80109538` | 2 x 500; attacker none, kind 0 (the word's top ten bits), kinds 1, 256, 512, 1023; sparks on, off, -1; the kit's hit point with and without | – | none |
| `func_80109600`, `func_8010963C`, `func_801096C8` | 2 x 500 each | – | none |
| `func_8010965C` | 500, with and without a hit point | – | none |
| `func_80109704` | 500; counts 0, 1, 3; growth ranges up to 1000 | 34 | none |
| `func_80109748` | 500; as above | 38 | first run: see `func_800DC128` below |

### Deviations from the plan

- **T37/T38 query traits (`MarkerKindQuery::marker_kind`)**: answers a `u32` (the ten-bit field at +0x24,
  bits 31 to 22), the plan says `u8`. Evidence: the C (`u32 kind : 10` of `LocalMarker_80109538`); a byte would
  make the kinds 256, 512 and 768 look like kind 0. The oracle covers kinds 256, 512, 1023.
- **Declarations K0-D did not make** (the plan's file lists them; they are in `effects.rs`, the plan's own
  file): `EffectTables`, `EffectTablesQuery`, `LeafEffects`, `ActorPositionQuery`, `MarkerKindQuery`,
  `CustomHitsWorld` (the plan's stand-in declares it as 4a's kit trait; no home on main, so it is the effects'
  own file's).
- **Service methods added under D-4b-5** (`actors/framework/world.rs`; stubs in `test_stubs.rs` and in the
  runner's `framework_stubs.rs`, the macros `unreached_player_effects` and `k0d_particle_world_stubs`; an
  explicit body in the adapter's world):
  - `PlayerWorld`: `water_height` (`func_800964DC`), `water_found` (`func_80096544`), `water_flags`
    (`func_800966E0`), `model_point(slot, point)` (`func_80092C00` is point 1, `func_80092C24` point 2 of
    `func_800921E0`), `player_own_yaw` (`yaw_get`). The owners' names (4c's `INTERFACE.md`). The plan's `yaw`
    and `player_position` are 4c's `player_own_yaw` and the existing `player_own_position`.
  - `ParticleWorld`: `add_emitter` (`func_800B53A4`, one argument), `debris_emitter(kind)` (`func_800B56D0`
    of `D_80127F00[kind]`; the plan's `shared_emitter(kind)`, renamed so that it cannot collide with another
    unit's general `shared_emitter(slot)` of the same original), `create_from_script` (`func_800BBCB8`),
    `spawn_particles` (`func_800BA22C`), `configure_emitter(emitter, EmitterSetting)` with the new enum
    `EmitterSetting` (11 setters) as the plan's stand-ins have it.
  - Existing methods used: `ParticleWorld::set_emitter_asset`, `run_particle_script`, `PlayerWorld::
    player_own_position`, `FrameworkWorld::model_centre`, `EngineWorld::rng_mut`.
  Callers of other units that add the same callees (4d L3, 4c) have declared them with the same names in their
  stand-ins; the coordinator merges.
- **`D_801245A0`'s rows are 16 bytes**, not 32 (the plan's `EffectTables` doc says 32): `[index << 4]` on a
  `u8` array.
- **`spawn_player_air_bubbles`'s third argument** of `LeafEffects::spawn_air_bubbles` is the water's height (the
  plan names it `count`).
- **Names in the specifications**: entries of one original with a NULL input have a suffix in `rust`
  (`spawn_debris (no direction)`), as `collections.toml` does.

### C lookups

- `func_800DC128`'s return type (`func_80109748`; plan unclear, mismatch): the TU declares `u8`; my first port
  kept the low byte, the oracle (growth ranges above 255, the end size of the burst) showed the whole word. The
  plan says nothing. Fixed; DECOMP_NOTES row.
- All 15 functions' C was read at the start of the port (the plan marks none unverifiable; the particle
  setters' argument types were checked in the headers of the TUs).

### Glitch candidates and narrowed domains

- `spawn_debris` with a kind of 3 or more: panics with "debris kind outside the three slots" (DEVIATIONS row;
  plan T37; unit test).
- `hit_spark_sprite` with a variant of 3 or more: panics with "hit spark variant outside the sprite table"
  (DEVIATIONS row; unit test). The callers pass 0 to 2.
- Domains of the specifications: kinds 0 to 2, variants 0 to 2; the column's count 0 to 3.

### Equivalences and assumptions

- The oracle compares the stub log (callee, arguments, order). `\[A\]` The writes of the original through the
  pointer a stub receives (the velocity locals) are not visible; the setters get the values, which are.
- `\[A\]` Division by zero (the lift over a lifetime of 0.0, 15 over a lifetime of 0.0) gives infinity in the
  port; the oracle's cases with a lifetime of 0.0 compare equal (the conversion of the infinity traps on both
  sides, the frame rate's infinity is passed to the stub on both).
- B-10 is on for every entry except the four of `func_800B4470`: a lift just above the smallest normal float
  over a lifetime above 1 is a subnormal quotient that the console flushes to 0 and the port keeps, so the port's
  float-to-int conversion stops where the console goes on. Unreachable (the lift is a literal of every caller:
  0.0, or 50.0 in `func_80109748`), so `b10 = "..."` is set on those four entries, with a DEVIATIONS section 5
  row (`deviations_sec5.md`). The other entries, among them the column's, which calls `func_800B4470`, compare
  equal with the specials on.

### Deferred entries closed

None (no entry of `mapping/deferred.toml` names these functions).

### Fragments

`integration/`: `mapping.toml` (the three TUs' notes), `types.toml` (`EffectTables`, `EmitterSetting`),
`deviations.md` (two glitch candidates), `deviations_sec5.md` (one B-10 row), `decomp_notes.md` (four rows), `lib_rs.txt`
(`pub mod subsystems_effects;`; the helper `subsystems_effects_world` gets a `pub mod` line and no registry
entry). No `deferred.toml`, no `cargo_deps.txt`.

### Mutation check

The first job (ticket `w8-0003`, 123 mutants: every comparison, boundary, constant, write and order of the 15
functions, in four groups of oracle entries and the unit tests): 96 caught, 1 caught-unit, 26 survived. The 26
were a gap of the test, not of the specification: `populate` did not draw the stubs' answers, so every stub
answered 0 (never in water, no hit point, no flags, positions 0). With `harness::stub_outputs` in `populate` the
survivors are re-run in the last job (ticket `w8-0004`; `workers/w8/mut/w8-0004/result.md`, only the 26
survivors of the first job, `--only`).

- `m037` (`kind < COUNT` to `<=`): caught by the unit test `a_fourth_debris_kind_panics` only. The kinds of the
  specification are 0 to 2 (the callers' literals); kind 3 is a panic of the port (glitch candidate) that the
  oracle cannot compare (the original reads beside the table), so only a unit test can see it.
- The survivors, by cause: the ripple's flags and the sparkle's x (m004, m006, m007), the splash (m017 to
  m034) and the custom hit sparks and the centre of the hit sparks (m084, m087, m088, m091, m096): all
  needed the stubs' answers (in water, a hit point, a model centre different from 0).
