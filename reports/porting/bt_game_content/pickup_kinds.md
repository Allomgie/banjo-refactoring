# Findings report: `bt_game_content::collectibles` pickup kinds (wave 5, unit `5a-5/pickup_kinds`)

Port of the six simple collectible kinds: the doubloon (`chdoubloon`), the big top ticket (`chbigtopticket`), the Cheato page (`chcheatopage`), the empty
honeycomb (`chhoneycarrier`), the invisibility pot (`chtransparencypot`) and the bean seed (`chbeanstalkseed`), plus D-W5-43 (the spin and the draw of the
thrown doubloon, which `pickups.rs` calls). 34 of 34 functions ported, none deferred. Plan: `plans/5a/g5/pickup_kinds.md` (+ `collectibles.md` §13 and its
"Decision round 5a"). Files: `crates/bt-game-content/src/collectibles/{doubloon,big_top_ticket,cheato_page,empty_honeycomb,invisibility_pot,bean_seed}.rs`,
`collectibles/pickups/shared.rs` (the service trait and `kind_entry`), `collectibles/pickups/kind_tests.rs` (28 unit tests, a recording world). Specifications
(`scratch/gen_specs.py`): `verification/specs/bt_game_content/collectibles/{doubloon,big_top_ticket,cheato_page,empty_honeycomb,invisibility_pot,bean_seed}.toml`
(38 entries) and the changed `pickups.toml` (21 entries, the spin now runs for real). Adapters and tests (`mips-runner/port_tests`):
`src/content_collectibles_<kind>.rs`, `tests/content_collectibles_<kind>.rs`, and the helper `src/content_collectibles_kinds_world.rs` (no `SPEC`).

## Functions

| Original | Rust item |
|---|---|
| `func_80800000/0C_chdoubloon`, `chdoubloon_entrypoint_0/1/2` | `doubloon::first_update`, `update`, `draw`, `spin` (the thrown doubloon's spin, D-W5-43), `doubloon_entry` |
| `func_808001D4_chdoubloon` | `doubloon::on_message` |
| `func_8080000C/14/58/8C_chbigtopticket`, `entrypoint_0` | `big_top_ticket::{first_update, update, draw, on_message}`, `big_top_ticket_entry` |
| `func_8080000C/70/124/194/2A0/2F0_chcheatopage`, `entrypoint_0` | `cheato_page::{first_update, update, on_message, collect, draw, excluded}`, `cheato_page_entry` |
| `func_80800000/C4/210/260/380_chhoneycarrier`, `entrypoint_0` | `empty_honeycomb::{collect, on_message, first_update, update, draw}`, `attach_light` (the light message's body), `empty_honeycomb_entry` |
| `func_8080000C/1C/B8/104/148_chtransparencypot`, `entrypoint_0` | `invisibility_pot::{first_update, set_state, update, on_message, touched}`, `invisibility_pot_entry` |
| `func_80800000/3C/26C_chbeanstalkseed`, `entrypoint_0` | `bean_seed::{first_update, update, on_message}`, `bean_seed_entry` (+ private `packed_footstep`, `seed_flag`, `before_terminator`) |

`collectibles::collectible_kinds()` lists the family: the eleven thrown pickups, then the six kinds (a unit test checks every entry's actor id).

## Services: `PickupKindsServices` (`pickups/shared.rs`)

One narrow trait `PickupKindsServices: CollectServices + ContentWorld`, one method per original callee that leaves the content and is not reached directly
(rule 19): `frame_delta`, `main_player`, `flag_is_set`, `start_state`, `set_standard_draw`, `camera_position`, `next_unit`, `next_float_in`, `chance`,
`spawn_twinkle`, `spawn_gold_twinkle`, `model_centre`, `step_timer`, `first_passed`, `player_sees_actor`, `state_lacks_trait_200000`, `player_form`,
`set_control_lock`, `send_interrupt_with_value`, `collected_count`, `replace_progress_flag`, `start_cutscene`, `play_sound_script`,
`play_packed_positional_sound`, `set_collidable`. `PickupsServices: PickupKindsServices` (the thrown pickups use the same methods, the old
`spin_doubloon` service method is gone: `update_spinning` calls `doubloon::spin` directly). `EmptyHoneycombServices: PickupKindsServices + LightServices`
(blanket impl) for the light messages. The collection's steps stay `CollectServices` (the helper's own callees).

## Deviations from the plan and decisions

- **One narrow trait instead of the plan's per-kind bundles** (rule 19, "Decision round 5a"): the adapter implements one trait for six kinds.
- **`SoundRowRef`/`AnimationTableRef` of the plan are `SoundScriptRef`** (the type the sound owner has): the pot's and the doubloon's sound scripts are
  `Option<SoundScriptRef>` in the `<Module>Data` types; the seed's footstep tables are plain `[f32; N]` rows with their terminator kept.
- **`set_collidable` stands for three originals** (`func_8010A570` off, `func_8010A590` on, `func_8010A5B0` flag-set, which the page's first update calls):
  the port has one method with a `bool`; the adapter picks the original by its `Collidable` enum (the spec lists all three in `allow`/stubs).
- **`first_passed` returns `Option<usize>`** instead of the original's bool plus index word (the seed's footstep windows); the adapter converts.
- **`func_800D9078`** is the doubloon's "frame time" (calls `func_800F1574` and `func_800D8FF8`): `allow`ed in the specs, the port uses `frame_delta`.
- **`_glcutDll_entrypoint_6`** (the Cheato page's cutscene start) is stubbed in the oracle: the DLL has no state in the test (rule 21 exception). The other
  trampolines (`_chdoubloon_entrypoint_1`, `_fxtwinkle`, ...) run for real via `overlays`/`allow`.
- **Names on main**: the doubloon's spin is `doubloon::spin` (`chdoubloon_entrypoint_1`), its draw `doubloon::draw`; the page's excluded list is
  `CheatoPageData::excluded`.
- **The registry index** is kept as a word in a float field, as in the original (`target_yaw` for the doubloon and the ticket, `target_pitch` for the page,
  a real float for the honeycomb); `word_of`/`float_of_word` read and write it.
- **A bug in the port found by the oracle, fixed:** the empty honeycomb's light id is the nine bits stored into the ids word (`kind_value`), not the full
  id the allocator returned. The first port used the allocator's id for the later light calls; the oracle (honeycomb `update`, light stubs with 32-bit
  random ids) showed 314 against the random id. `attach_light` now stores the id and uses what it stored.

## Original behaviour worth knowing

- `func_800136E4` is a label inside `func_800136D0` (the oracle needs the latter in `allow`); the trig functions read ROM tables, so every test calls
  `port_tests::trig::install_tables` (D-18).
- The doubloon's `update` and `spin`, the honeycomb's `collect`/`on_message`/`update` and the seed's `update` convert floats to integers: entries carry
  `traps = "float_to_int"` (a NaN or huge value stops the original; the port panics). The adapters write the actor back also when the candidate traps, so
  the compared state is the one the original had written.
- The Cheato page's `on_message` and `collect` and the honeycomb's `on_message` have **two entries with the same `original`** in the spec (the touch
  message takes a `Marker*`, the others an integer; the page's `collect` once with the page count 5): the oracle store accepts duplicates (checked, green).

## Glitch candidates and narrowed domains

- Domains: message numbers outside the kind's own range are drawn in `[0, 61]` ("other messages"), the touch message 62 with a marker argument;
  coordinates and timers are random floats in the spec's ranges; the seed's variant (placement value) covers all values the flags can hold.
- Uncovered by the oracle, pinned by unit tests (rule 20): the direct kit calls (`pitch_and_yaw_between_points`, `set_direction`, `add_assign`,
  `normalize_degrees`) are inside the entries (the original runs them for real, so they are compared); the exact boundary of the twinkle chance
  (`next_unit() < 0.015`, a random float never hits it) and the footstep window boundaries are pinned in `kind_tests.rs`.

## Declarations added

`integration/types.toml` (five `[[type]]`, module `bt_game::collectibles::<kind>`, `origin = []`, fields in offset order), the `<Module>Data` types of the
`Collectibles` struct for the W2b ROM-data work:

| Type | Decomp symbols |
|---|---|
| `DoubloonData` (0x10) | `D_80800290_chdoubloon` |
| `CheatoPageData` (0x1) | `D_80800378_chcheatopage` |
| `EmptyHoneycombData` (0x14) | `D_808003E0_chhoneycarrier`, `D_808003EC_chhoneycarrier` |
| `InvisibilityPotData` (size unknown) | `D_808001F8_chtransparencypot` |
| `BeanSeedData` (0x20) | `D_80800BE0_chbeanstalkseed`, `D_80800BF4_chbeanstalkseed` |

`integration/lib_rs.txt`: `pub mod` lines for the six adapters and `content_collectibles_kinds_world`. **`MODULES` entries for the integration**:
`content_collectibles_doubloon::SPEC`, `content_collectibles_big_top_ticket::SPEC`, `content_collectibles_cheato_page::SPEC`,
`content_collectibles_empty_honeycomb::SPEC`, `content_collectibles_invisibility_pot::SPEC`, `content_collectibles_bean_seed::SPEC`
(`content_collectibles_kinds_world` has no `SPEC`; `content_collectibles_pickups::SPEC` exists already).

## World forwarding

`tools/gen_world_forwarding.py` ran after the last body edit: 46 files, 0 changed on the last run; the earlier run (after the trait was added) changed
`crates/bt-game/src/world/forward/content_collectibles.rs` (the `PickupKindsServices` stand-ins; the old `spin_doubloon` stand-in is gone), `--check` passes.
All stand-ins are `not_ported!` calls naming the original function.

## Tests and checks

- Unit tests: 28 in `kind_tests.rs` (per kind: the collection's order, the messages, the updates, the draw, the boundaries) + the family's table test in
  `pickups/tests.rs`; 47 unit tests in `collectibles` all green.
- Oracle: 14 runs (13 until the specs were green, plus the pickups run with the spin). Final: doubloon 6 entries / 2432 cases, big_top_ticket 5 / 2032,
  cheato_page 9 / 3636, empty_honeycomb 7 / 2843, invisibility_pot 6 / 2416, bean_seed 5 / 2030, pickups 21 / 8430: 0 traps, 0 undefined, 0 mismatches.
  No `ORACLE STORE ALARM`.
- Mutants: 254 generated on every ported body (`scratch/gen_mutants.py` -> `scripts/mutants.toml`: operators, literals, booleans, removed
  statements and collect steps, swapped steps, dropped hooks; plus ten on the descriptor offset, the overlay base and the family's list), frozen.
  w5-0001 (99: doubloon, big_top_ticket, invisibility_pot): 97 caught, 2 survived (`doubloon-005`/`-022`: the twinkle chance 0.015 and its `<`).
  w5-0002 (155: cheato_page, empty_honeycomb, bean_seed, pickups spin, the rest): 147 caught, 6 caught-unit (the family's registration list, `extra-005..010`),
  2 survived (`bean_seed-017`/`-019`: the list terminator -1; the oracle's stub answers `first_passed` whatever list it gets).
  Closed by unit tests (`the_thrown_doubloons_spin_twinkles_only_below_the_chance`, `the_seed_asks_only_about_the_times_before_the_terminator`, which record the
  lists): final round w5-0003 (the 4 ids), 4 caught-unit, "source hash of the result = source hash of the final tree: yes" (`4e8a852d7f6e`).
  No build-error, no timeout, no equivalent mutant. Caught by the oracle: 244 of 254; only the unit tests kill the 10 above (the twinkle chance's exact
  boundary and the terminator are invisible to random floats and a stub; the list is the family's own).
- `cargo fmt --check` (both repos), clippy `-D warnings` (`bt_game_content --lib --tests`, `bt_game --lib`, `port_tests --lib`), `cargo doc` with
  `-D warnings` (both repos), `check_mapping.py tree` (84 modules, 0 problems), `types_classify --check`, `lint_port.py` (0 findings),
  `gen_world_forwarding.py --check`: clean.
