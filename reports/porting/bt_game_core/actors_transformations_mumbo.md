# Findings report: `bt_game_core::actors::transformations::mumbo` (wave 4d, unit `t2/mumbo`)

Port of Mumbo's wand form and its three small actors: 29 of the 31 functions of `ba/mum.c`, `ba/wandglow.c`,
`ch/wandglow.c` and `ch/mumbo/healspell.c`. The two dropped functions are `bamum_entrypoint_0` and
`bawandglow_entrypoint_0` (the types carry their aliases). All four TUs are `status = "ported"`. Plan:
`plans/4d/t2/mumbo.md`. Files (`crates/bt-game-core/src/actors/transformations/`):
`mumbo.rs` (the form: `MumboForm`, F2, F4, F5; 5 unit tests), `mumbo/wand_glow.rs` (the player's glow block F7/F8,
the glow actor F10/F11, the types and traits; 21 unit tests) and `mumbo/spells/heal.rs` (the heal spell F12 to F14,
`HealEffects`/`HealServices`; 10 unit tests with a recording world). Specifications
(`verification/specs/bt_game_core/actors/transformations/`): `mumbo.toml` (7 entries), `mumbo/wand_glow_block.toml`
(7), `mumbo/wand_glow_actor.toml` (8), `mumbo/heal.toml` (9 entry lines for 7 functions). Adapters and tests
(`mips-runner/port_tests`): `src/actors_transformations_mumbo{,_wand_glow,_heal}.rs` and the three tests in `tests/`.

## Functions (29 originals, 31 oracle entries)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800008_bamum` | `MumboForm::clear` | 300 | 0 | 0 |
| `bamum_entrypoint_5` | `MumboForm::set_intensity` | 309 | 0 | 0 |
| `bamum_entrypoint_1` | `free_mumbo_form` | 300 | 0 | 0 |
| `bamum_entrypoint_2` | `init_mumbo_form` | 300 | 0 | 0 |
| `bamum_entrypoint_4` | `show_wand` | 302 | 0 | 0 |
| `func_80800018_bamum` | `emit_wand_sparkles` (B-10 key) | 300 | 0 | 0 |
| `bamum_entrypoint_3` | `update_mumbo_form` (B-10 key) | 300 | 0 | 0 |
| `bawandglow_entrypoint_1` | `forget_glow` | 315 | 0 | 0 |
| `bawandglow_entrypoint_2` | `spawn_glow_later` | 301 | 0 | 0 |
| `bawandglow_entrypoint_3` | `strike_with_wand` | 306 | 0 | 0 |
| `bawandglow_entrypoint_4` | `want_glow` | 300 | 0 | 0 |
| `bawandglow_entrypoint_5` | `drop_glow` | 300 | 0 | 0 |
| `bawandglow_entrypoint_6` | `WandGlow::reset` | 300 | 0 | 0 |
| `bawandglow_entrypoint_7` | `fade_glow` | 300 | 0 | 0 |
| `func_80800000_chwandglow` | `glow_draw` | 301 | 0 | 0 |
| `func_808000E8_chwandglow` | `glow_on_remove` | 300 | 0 | 0 |
| `func_8080011C_chwandglow` | `set_glow_phase` | 308 | 0 | 0 |
| `func_80800218_chwandglow` | `glow_update` | 300 | 0 | 0 |
| `chwandglow_entrypoint_0` | `spawn_glow` | 302 | 0 | 0 |
| `chwandglow_entrypoint_1` | `delete_glow` | 300 | 0 | 0 |
| `chwandglow_entrypoint_2` | `start_glow_fade` | 300 | 0 | 0 |
| `chwandglow_entrypoint_3` + `D_80800410_chwandglow` | `wand_glow_entry`, `glow_info` | 300 | 0 | 0 |
| `func_80800000_chmumbohealspell` | `heal_first_update` | 300 | 0 | 0 |
| `func_80800074_chmumbohealspell` | `heal_update` | 300 | 0 | 0 |
| `func_808003A8_chmumbohealspell` | `heal_on_message` | 325 | 0 | 0 |
| `func_80800450_chmumbohealspell` | `set_heal_phase` | 313 | 0 | 0 |
| `func_80800740_chmumbohealspell` | `move_gathering_column` | 300 | 0 | 0 |
| `func_80800800_chmumbohealspell` | `heal_draw` | 303 | 0 | 0 |
| `chmumbohealspell_entrypoint_0` + `D_80800900_chmumbohealspell` | `heal_spell_entry`, `heal_info` | 300 | 0 | 0 |

Every item carries its `#[doc(alias)]`. The heal test prints `heal_first_update` and `heal_update` twice (two
phase-domain entries each, 300 cases each). What runs for real on both sides: the vector functions, the angle
function `pitch_and_yaw_of_vector`, `remap_clamped`, the timer's countdown step, the player roster, the
territory flags. What is a stub: the shared emitter and the particle script (`bamum`), the glow's actor spawn,
position, delete and fade services, the render calls (alpha, mode, model, draw), the L5 effect functions of the
heal spell (`_sumumbofx_entrypoint_N`), the game flags, map, cutscene, pod camera, node camera and the finder.
The stubs' call log (order, count, arguments) is part of the comparison.

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C3 (random offset: three draws) | `emit_wand_sparkles` draws nothing: the offset is cleared. | `func_800EFD24` is `vec3::clear` (the assembly's `jal 0x800EFD24`); the module doc says so. | `mumbo.rs`, oracle |
| C5 (the removal hook compares its argument with the block's glow) | `forget_glow` compares nothing: it clears the glow of a present player and ignores the marker. | The C has no compare. | `wand_glow.rs`, unit test |
| §5 bounds with `EngineWorld` for the glow actor | `WandGlowBounds = ActorWorld + GlowStates + WandGlowActorServices`; the time step is `frame_delta()` plus `bt_core::time::countdown_step`. | One stub per callee: `func_800D8FF8` is a stub in the spec. | `wand_glow.rs` |
| Hooks as plain functions | The removal hook and the deferred spawn are service methods (`spawn_glow_actor`, `defer_call`), handed `forget_glow::<W>` / `spawn_glow_later::<W>`. | The adapter compares the hook by address. | adapter |
| `func_80102424` read as a phase store | It is `play_animation` and stores `kind_state`; the heal phase setter ends with `play_heal_animation`, the glow's setter stores `kind_state` directly. | The assembly. | `heal.rs`, `wand_glow.rs` |
| Heal: the effect fetch order in the dinosaur steps | `surround_dinosaur` fetches the effect (`func_80100094`) before the radius (`func_80103EAC`). | The original's argument order; the stub log compares it. | oracle |
| Narrow traits per file | `WandGlowBlockServices` (ba), `WandGlowActorServices` (ch), `HealEffects` + `HealServices`, `MumboFormServices`. | Rule 12. | compile |
| `bawandglow_entrypoint_6` (reset) | `WandGlow::reset`. | The block's own function. | oracle |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `ba/mum.c` `func_80800018_bamum` | callee `func_800EFD24` | `vec3::clear`: no random draws (plan C3 wrong). |
| `ba/wandglow.c` `bawandglow_entrypoint_1` | compare | No compare with the glow argument (plan C5 wrong). |
| `ch/mumbo/healspell.c` `func_80800450_chmumbohealspell` | callee `func_80102424` | `play_animation`: stores the number as `kind_state`. |
| `ch/wandglow.c` `func_8080011C_chwandglow` | state bits at +0x72 | `territory.kind_state` (6 bits at bit 10 of the word at +0x70). |
| `ch/wandglow.c` owner | ids word | low 9 bits of the word at +0x6C (`ActorIds` accessors added). |

## Glitch candidates and narrowed domains

- **Q-4dT2-10** (`spawn_glow_later`): the deferred spawn finds no player in the slot. Panic "wand glow: the deferred
  spawn finds no player in the slot N"; DEVIATIONS row.
- (`spawn_glow`): the spawn made no actor. Panic "wand glow: the spawn made no actor"; DEVIATIONS row.
- (`glow_on_remove`): the actor has no removed hook (the original calls through NULL). Panic "wand glow: no
  removed hook"; DEVIATIONS row.
- (`heal_update`, phase 10): no sick dinosaur (the original reads its position through NULL). Panic "heal spell: no
  sick dinosaur". Narrowed domain: the ScatteredActor special draws the phase 9 (0x2400), where the dinosaur may be
  missing and the port skips it, never the phase 10 (0x2800). DEVIATIONS row.
- (`with_effect`): the actor has no effect in its block (the original hands NULL to L5). Panic; DEVIATIONS row.
  The adapter's effect block is always present except in `heal_draw`, which tests the missing case.
- B-10 (`docs/DEVIATIONS.md` §5): `emit_wand_sparkles` and `update_mumbo_form` carry `b10 = "..."`. The console
  flushes a subnormal `y`/hypot of the line between the two bones, so its arcsine gives -0.0 where the port
  returns 360; the first oracle runs hit it with the value just above the smallest normal float. The bone
  coordinates are game values, none near that size. §5 already lists `pitch_and_yaw_of_vector`; no new row.
- Narrowed domains: the beam's tint argument is the ROM pointer (`D_808008D0_chmumbohealspell`), compared by the
  pointee's words; the column's vectors are ROM too (`D_808008DC_chmumbohealspell`). Their values are never
  written here (symbol and size only).

## Helpers

None. The three new `port_tests` modules each have a `pub const SPEC`.

## Deferred entries closed

None.

## Fragments

`integration/mapping.toml` (4 TUs `ported`), `lib_rs.txt` (3 `pub mod` lines), `deviations.md` (5 rows: the spawn
made no actor, no removed hook, the deferred spawn finds no player, phase 10 without the dinosaur, the effect
block missing), `types.toml` (6 types: `MumboForm`, `GlowPhase`, `GlowState`, `HealPhase`, `HealTint`,
`HealColumn`).

## Gate and oracle runs

Oracle: 11 runs (w2-o0001 to w2-o0011): o0001 a build failure, o0002 to o0006 and o0009/o0010 fix iterations
(a stub the harness cannot find, `StubArg::Word(0)` for a scalar 0, the B-10 keys, the phase-10 domain, the
beam's tint pointer), the green runs o0007 (bamum), o0008 (wand glow) and o0011 (heal). Gate: see the final report.
Unit tests: 36 (`cargo test -p bt_game_core --lib actors::transformations::mumbo`).

## Mutation round

Job file `scripts/mutants.toml`: 179 mutants over the comparisons, constants, call order, argument swaps, removed
calls and descriptor hooks of the three files; three oracle targets, one unit command. 

Survivors and gaps (first round: 171 caught, 5 caught-unit, 3 survived; the second round, after two unit tests were
added for m097 and m175, is on the final tree):

| id | Mutant | Verdict | Why |
|---|---|---|---|
| m058 | `timer += FADE_FLOOR` to `=` | equivalent | the branch runs only when the timer is exactly 0.0, so both give the same value |
| m097 | hold's `<= 0.0` to `< 0.0` | closed by a unit test | the oracle's stub never draws a time left of exactly 0.0; the unit test `the_gathering_phases_...` now ends the held phase at exactly 0.0 and not at a hair above |
| m175 | heal descriptor's actor id 0x4D8 to 0x4D9 | closed by a unit test | `the_descriptor_names_the_spell_and_its_hooks` asserts the literal id (as the glow's test does for m078) |
| m070, m078 | hook not stored in `spawn_glow`; glow descriptor's id | caught-unit | the oracle reads neither; unit tests catch both |
| m096, m132, m152 | `<` at the mode boundary; the cast's tint ignored; the beam's tint | caught-unit | the oracle's cases do not separate the cast's tint from the default, and the stub's time left never is exactly 0.0; the unit tests catch them |

Tickets: w2-0001 (all 179) and the last `--only` round on the final tree: see the final message; result files in
`workers/w2/mut/`.

## Declarations added

`ActorIds::wand_glow_owner` / `set_wand_glow_owner` (in `wand_glow.rs`), the types `MumboForm`, `GlowPhase`,
`GlowState`, `HealPhase`, `HealTint`, `HealColumn`; the aliases of the dropped entry points on the types.
