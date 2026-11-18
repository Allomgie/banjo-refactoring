# Plan: bt_game::world::mesh_fx::{furnace_fire, gold_hoard} (from overlays/ch/boiler/id.c, overlays/ch/idgoldhorde.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

Two actor kinds that drive map mesh groups. The furnace fire (the boiler
boss's furnace, and the same on two other maps) keeps three waves and a
heat: off, heating, hot, cooling. Each frame it advances the waves and
runs four kernels over the map model's mesh groups 0x3C to 0x3F (glow,
glow and ripple, ripple, all three with the heights); while hot, a main
player standing on the hot floor gets a burn interrupt, particles and a
sound. The boiler boss heats and cools it (wave 5). The gold hoard picks
a random vertex of its mesh group now and then and spawns a sparkle off
its normal.

Shape: stage F's kinds (`ActorInfo<W>` from an `…_entry<W>()`, the
block 0 state through the K5 accessors, Q-4dL6-12); the kernels call
back into the game with the world, so they are `MeshVisitor` variants
the world runs (G3), not `LeafKernel`s.

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chboilerid_entrypoint_0`, `chidgoldhorde_entrypoint_0` (the actor table) | the descriptors `D_80800D5C_chboilerid`, `D_808001F0_chidgoldhorde` | none | none | – | none | – | stage F's descriptor form | – |
| C2 | `func_8080000C_chboilerid` (first update) | block 0: map, link, heat, three waves, three halfwords | `func_80100094`, `current_map`, `_subaddielink_entrypoint_0`, C14, C15, `Wave::new` ×3, `clear_progress_flag` | none (the waves' own, run for real) | the map id stored as s16 | the map id's low half (`as i16`) | – | block 0 ↔ `FurnaceFire` | – |
| C3 | `func_80800128_chboilerid` (update) | heat, kind state (through `start_animation`), the actor's +0x58 countdown | `func_80100094`, frame time, `player_sense_position`, `_subaddieaudioloop_entrypoint_4` (state ≠ 1 or a loop sound), by state: 2 `start_animation`; 3 `main_player`, `step_timer`, C10 when it runs out, H2's chain, `create_from_script`, `play_script`; 4 `step_timer`, `start_animation`, `store_progress_flag`, `leave_water`; then C5 ×3, C9, and four `_glid_entrypoint_0` runs each after `map_layer_mesh_groups(0)` | none | kind state compared with literals 2, 3, 4 (other values: no branch) | none | the kind state from stage F's actor (6 bits); the boss sets 2 and 4 through C10/C11 | – | H2's chain stops at the first false call (the stub log) |
| C4 | `func_808003AC_chboilerid` (on message) | reads the link | `_subaddielink_entrypoint_3` on message 0x95, `func_80100094` | none | message id compared with a literal | none | any message of stage F's dispatch | – | – |
| C4b | `func_808003EC_chboilerid` (on remove) | – | `clear_progress_flag`, `leave_water` | none | – | none | – | – | [D] no `return` |
| C5 | `func_80800418_chboilerid`, `func_80800440_chboilerid`, `func_80800468_chboilerid` (C3) | one wave of the block | `func_80100094`, `Wave::update` | the wave's own | – | none | – | – | three wrappers of one call |
| C6 | `chboilerid_entrypoint_1` to `_4` (kernels through `_glid_entrypoint_0`, with the actor's marker) | the marker's actor's block; dst RGB, tc, y | `func_80106790`, `func_80100094`, per vertex C7/C8/C12 by kernel | the helpers' | – | – | the marker of the running furnace | – | – |
| C7 | `func_80800700_chboilerid` (K&R, per vertex) | dst RGB | `short_to_float`, `Wave::sample_at`, `length`, `lerp_rgb8` with the fire colour (ROM), `scale_rgb8` | the colour functions' conversions (run for real) | – | byte stores | – | – | [D] no `return` |
| C8 | `func_8080079C_chboilerid` (K&R) | dst tc | C12 | the tc conversions after the first store | – | tc sums in s16 | – | – | – |
| C12 | `func_8080084C_chboilerid` (K&R) | none (two results) | `short_to_float`, `length`, `normalize_radians`, `cos_radians` | none | – | none | – | O6: the shift returned | – |
| C13 | `func_80800918_chboilerid` (K&R) | dst y | `short_to_float`, `length`, `Wave::sample_at` | the y's conversion | – | y in s16 | – | – | – |
| C9 | `func_80800998_chboilerid` | nothing | none | none | – | none | – | – | empty |
| C10 | `chboilerid_entrypoint_5` (C3; `ch/boiler/boss.c`) | three waves' targets, kind state | `func_80100094`, C15, `Wave::set_target` ×3, `start_animation(4)` | none | – | none | not off, not cooling (the test inside) | – | – |
| C11 | `chboilerid_entrypoint_6` (`ch/boiler/boss.c`) | the actor's countdown (the duration), targets, kind state, flag | `func_80100094`, C15, `Wave::set_target` ×3, `start_animation(2)`, `store_progress_flag`, `enter_water` | none | the duration as it comes | none | the boss's literals | – | – |
| C14 | `func_80800C48_chboilerid` | the link | `func_80100094`, `_subaddiefind_entrypoint_0` (actor 0x118), then `_subaddielink_entrypoint_1` or `_0` | none | – | none | – | – | returns found (O13) |
| C15 | `func_80800CB0_chboilerid` | reads the block's map | none | none | the map read as the low half of the word at +0x5C (O10: the same bytes as the s16 at +0x5E) | none | three outcomes | – | – |
| C16 | `func_8080000C_chidgoldhorde` (first update) | block 0; the actor's visible bit cleared | `func_80100094`, `map_layer_mesh_groups(0)`, `_glidmake_entrypoint_3` | none | the instance number as the mesh id (s16) | `as i16` | – | – | – |
| C17 | `chidgoldhorde_entrypoint_1` (K&R; per vertex with its normal through `_glid_entrypoint_3`) | counter; on the target a sparkle | `func_80106790`, `func_80100094`, at the target `short_to_float`, `add_assign`, `spawn_sparkle(kind 9)` | none | – | counter s16 +1 (`wrapping_add`) | – | the normal as three s8 | – |
| C18 | `func_8080015C_chidgoldhorde` (update) | counter, target | `func_80100094`, `next_unit`, when below the chance `map_layer_mesh_groups(0)`, `next_int_in`, the walk | none | – | none | – | – | – |

No exception by stop point needs a C-shaped form in this unit: the
conversions lie in the shared colour functions (run for real) or after
every store of their vertex (C8, C13: the per-vertex order is kept, O7,
stopping input a ripple amplitude of 1.0e10 for C8 and a height
amplitude of 1.0e10 for C13).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| block 0 of the furnace (0x64 bytes with the link) | game state | `FurnaceFire` (T4) through the K5 accessors |
| block 0 of the gold hoard (0xC) | game state | `GoldHoard` (T8) |
| `D_80800D00_chboilerid` (3 rows × 15 s16) | initialised data | `FurnaceTables::settings` (T3) |
| `D_80800DFC_chboilerid` (the fire colour) | initialised data | `FurnaceTables::fire_color` |
| `D_80800DA4_chboilerid`, `D_80800DE8_chboilerid` (sound scripts), `D_80800DB0_chboilerid` (particle script) | initialised data | `SoundScriptRef`, `ParticleScriptRef` (O14: references into the ROM's script data, R-1.10) |
| `D_80800D5C_chboilerid`, `D_808001F0_chidgoldhorde` (descriptors) | function pointers and data | stage F's `ActorInfo<W>` (the form A4 fixed) |
| the four kernel pointers, the gold hoard's callback | function pointers | `MeshVisitor` (G3) |

## 4. Types

Declared in `workers/p4d/l6/src/furnace_fire.rs`:

- **T1** `FurnaceState(pub AnimationIndex)` with `OFF`, `HEATING`, `HOT`,
  `COOLING` [fixed O2 newtype: the kind state is 4a's six-bit field; the
  update has no branch for other values, which the raw value keeps].
- **T2** `FurnaceSettings { glow_wave: [i16; 4], height_wave, ripple_wave,
  ripple_amplitude, texture_shift, height_amplitude }` [fixed R-1.10: a
  ROM row; the field split follows the C's indices].
- **T3** `FurnaceTables { settings, fire_color: Rgb8 }` [fixed D-11].
- **T4** `FurnaceFire { glow_wave: Wave, heat, ripple_wave: Wave,
  height_wave: Wave, texture_shift, ripple_amplitude, height_amplitude:
  i16, map: MapId, link: ActorLink }` [fixed; `bt_core::math::wave::Wave`
  reused; no `Default` (the first update builds it)].
- **T5** `FurnaceKernel { Glow, GlowAndRipple, Ripple,
  GlowRippleAndHeight }` [fixed R-hook].
- **T6** `FurnaceWave { Glow, Ripple, Height }` [fixed: F6's parameter].
- **T7** `FurnacePhase { Start, Heating, Cooling }` [preferred: which
  columns of a row H3 takes].
- **T8** `GoldHoard { mesh: i16, vertex_count: i16, counter: i16, target:
  i16, chance: f32 }` [fixed].

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chboilerid_entrypoint_0` | `furnace_fire_entry<W>() -> ActorInfo<W>` | fn | C1 | fixed (stage F A4) |
| F2 | `func_8080000C_chboilerid` | `furnace_first_update(world, actor)` | fn | C2 | fixed |
| F3 | `func_80800128_chboilerid` | `furnace_update(world, actor)` | fn | C3 | fixed |
| H1 | (the update's `switch`) | `step_state(world, actor, position)` | private fn | C3 | preferred |
| H2 | (the hot floor's five tests) | `player_burns(world) -> bool` | private fn | C3 | fixed O7 |
| F4 | `func_808003AC_chboilerid` | `furnace_on_message(world, actor, message, argument) -> i32` | fn | C4 | fixed |
| F5 | `func_808003EC_chboilerid` | `furnace_on_remove(world, actor)` | fn | C4b | fixed |
| F6 | `func_80800418_chboilerid`, `func_80800440_chboilerid`, `func_80800468_chboilerid` (copies that differ: the wave) | `advance_wave(world, actor, FurnaceWave)` | fn | C5 | fixed |
| F7 | `chboilerid_entrypoint_1`, `_2`, `_3`, `_4` (copies that differ: the steps) | `furnace_run(world, kernel, marker, src, dst)` | fn | C6 | fixed G3 |
| F8 | `func_80800700_chboilerid` | `glow_vertex(fire, color, src, dst)` | private fn | C7 | fixed |
| F9 | `func_8080079C_chboilerid` | `ripple_vertex(fire, src, dst)` | private fn | C8 | fixed |
| F10 | `func_8080084C_chboilerid` | `ripple_at(fire, position) -> [f32; 2]` | private fn | C12 | fixed O6 |
| F11 | `func_80800918_chboilerid` | `height_vertex(fire, src, dst)` | private fn | C13 | fixed |
| F12 | `func_80800998_chboilerid` | `furnace_idle(actor)` | fn | C9 | fixed |
| F13 | `chboilerid_entrypoint_5` | `cool_furnace(world, actor)` | fn | C10 | fixed |
| F14 | `chboilerid_entrypoint_6` | `heat_furnace(world, actor, duration)` | fn | C11 | fixed |
| H3 | (repeated in F2, F13, F14) | `apply_row(fire, row, FurnacePhase)` | private fn | C2, C10, C11 | fixed O7 |
| F15 | `func_80800C48_chboilerid` | `link_boss(world, actor) -> bool` | private fn | C14 | fixed O13 |
| F16 | `func_80800CB0_chboilerid` | `settings_row(map) -> usize` | fn | C15 | fixed O14 |
| F17 | `chidgoldhorde_entrypoint_0` | `gold_hoard_entry<W>()` | fn | C1 | fixed |
| F18 | `func_8080000C_chidgoldhorde` | `gold_hoard_first_update(world, actor)` | fn | C16 | fixed |
| F19 | `chidgoldhorde_entrypoint_1` | `gold_hoard_vertex(world, marker, vertex, normal)` | fn | C17 | fixed G3 |
| F20 | `func_8080015C_chidgoldhorde` | `gold_hoard_update(world, actor)` | fn | C18 | fixed |

25 originals (furnace 21, gold hoard 4): 25 planned; merged: F6 (3,
copies that differ by the wave), F7 (4, copies that differ by which
helpers run); split: F3 into H1, H2 (preferred, fixed); deferred 0;
dropped 0.

Environment: `FurnaceWorld: ActorKindWorld + PlayerWorld + EngineWorld +
ManagerWorld + SceneWorld + EffectsWorld + ModelRenderWorld` with the
block accessors (`furnace`, `furnace_mut`, `gold_hoard`,
`gold_hoard_mut`; Q-4dL6-12), `furnace_tables`, and the actor's fields
by 4a's names: `kind_state` (`unk70_10`), `kind_countdown_mut` (+0x58,
Q-4dL6-12), `has_loop_sound` (+0x5F, `Actor::loop_sound`),
`actor_marker`, `actor_yaw`, `instance_number` (`unk74_7`), `hide_actor`
(`unk64_16`, `set_visible(false)`). The callees of other owners are the
4c player API (`main_player`, `is_stable`, `is_noticeable`,
`has_transformation_in`, `floor_flags`, `send_interrupt`, `enter_water`,
`leave_water`), 4a's `start_animation`, 4b's progress flags, the kit's
link, find and audio-loop (4a), `create_from_script`, `play_script`, L5's
`spawn_sparkle`.

R-up for wave 5: `cool_furnace` and `heat_furnace` are the boiler boss's
(`ch/boiler/boss.c`) calls; the boss reaches the furnace through its link.

## 6. The cut

Files by the mapping (G8): `furnace_fire.rs` (T1–T7, F1–F16, H1–H3),
`gold_hoard.rs` (T8, F17–F20). The update (about 60 lines) is cut into
the state step (H1) and the hot floor's test (H2); the three uses of a
row (first update, cool, heat) share H3 (three waves first, then the
three halfwords, in the C's order in each).

## 7. Idioms

- H2: five calls joined by "and": each call happens only if the ones
  before were true (the stub log); the interrupt last.
- F3: the four kernel runs each call `map_layer_mesh_groups(0)` again
  (four stub calls), not once.
- F7: the kernel finds its actor by the marker passed through the
  iteration, not by the running actor.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | furnace block +0, +0x1C, +0x20, +0x3C, +0x58, +0x5A, +0x5C, +0x5E, +0x60 | `glow_wave`, `heat`, `ripple_wave`, `height_wave`, `texture_shift`, `ripple_amplitude`, `height_amplitude`, `map`, `link` |
| N2 | `func_80800418/440/468_chboilerid` | `advance_wave` |
| N3 | `func_80800700`, `_079C`, `_084C`, `_0918`, `_0998` | `glow_vertex`, `ripple_vertex`, `ripple_at`, `height_vertex`, `furnace_idle` |
| N4 | `chboilerid_entrypoint_5`, `_6` | `cool_furnace`, `heat_furnace` |
| N5 | `func_80800C48`, `_0CB0` | `link_boss`, `settings_row` |
| N6 | gold hoard +0, +2, +4, +6, +8 | `mesh`, `vertex_count`, `counter`, `target`, `chance` |
| N7 | `D_80800D00_chboilerid`, `D_80800DFC_chboilerid` | `FurnaceTables::{settings, fire_color}` |

## 9. For the specification and the adapter

- Layouts: the actor (stage F's layout) with block 0 as an object; the
  tables and scripts as `[[rom]]`.
- Stubs: every cross-TU callee of §2 (the player API with `random_bool`
  for the tests and `random` for `floor_flags` with the bit set and
  clear, `send_interrupt` with 2 and others), `func_80100094` and
  `func_80106790` as objects, `func_800BEA88` as an object, the kernels
  as I19 callbacks with `then` into the real kernels; `Wave` and the
  vector and colour functions run for real.
- Specials: heat around 1.5; kind state 1 to 4 and one other; the
  countdown at 0 and just above; maps 0xD1, 0xE7, another; message 0x95
  and another; chance around a drawn value (fixed draw context: a file
  `gold_hoard_draw.toml` with the rng seed fixed so the first draw lies
  below and above the chance).

## 10. Considered and rejected

- `LeafKernel` variants for the furnace kernels: they need the world
  (the marker's actor), so they are callbacks (G3).
- One wave-advance per wave as three functions: they differ only in the
  wave (merged, F6).
- Storing `map` as `MapId` read from the word: O10, the adapter keeps
  the word's high half.

## 11. Open questions

- **Q-4dL6-12 (demand on 4a, stage F's `Actor`; against 5-0's K5).**
  (1) The actor's +0x58 is used by the furnace as a float countdown
  (`step_timer`), and 4a lists it as `unknown_58` with no use. Name and
  type: propose `Actor::kind_countdown: f32` (or a view on the kind's
  word). (2) The K5 block accessors (`block`/`block_mut::<W, T>`) live in
  `bt_game_content::kind` (Q-5-1), but the mapping puts these two kinds
  in `bt_game_core` (`world::mesh_fx`), which cannot depend on the
  content crate. Options: (a) move the accessors to
  `bt_game_core::actors::framework`; (b) the world implements the two
  pairs of block methods of `FurnaceWorld` (as declared); (c) move the
  two kinds to `bt_game_content`. Recommend (a), with (b) meanwhile.
  Blocks T4, T8, F2–F20.
  **Answered (2026-11-18, P1-17):** (a): `KindEntry`, `KindDataRef` and the block accessors move to `bt_game_core::actors::framework` (beside `KindBlock`) and `bt_game_content::kind` re-exports them; the core exposes a list of its kinds for the registry (5-0 §3.8); `FurnaceWorld`'s block methods (b) are the stand-in until then; +0x58 gets 4a's neutral accessor (P3-19), which the furnace names `kind_countdown` locally.
- **Q-4dL6-13 (demand on the owner of `SurfaceFlags`, 4c).** Two floor
  bits have no name: the bouncy floor (0x8000, `bounce.md` F4) and the
  hot floor (0x08000000, H2). Propose `SurfaceFlags::BOUNCY` and
  `SurfaceFlags::HOT`. Blocks bounce F4, H2.
  **Answered (2026-11-18, P2-29):** 4b-1, which declares `SurfaceFlags` (interface T11), names all the bits, with `BOUNCY` (P) and `HOT` (P) as proposed here; bounce F4 and H2 use the names.

## 12. Checks

- [x] C read in full; all 25 once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands; a fixed context for the chance.
- [x] Tables and scripts by O14 (references by index or symbol).
- [x] T1 O2; F15 O13.
- [x] O6 for F10; O9 inputs for the per-vertex conversions.
- [x] Types grepped: `bt_core::math::wave::Wave` (reused), `Rgb8`,
  stage F's `ActorInfo`, `Message`; 4a's actor field names.
- [x] One representation: the waves are `Wave` everywhere.
- [x] F3 cut; ≤ 7 parameters.
- [x] Repeated block H3 (O7).
- [x] Names §8.
- [x] Initialised data as ROM content; no values.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] Q-4dL6-12, Q-4dL6-13 with options.
- [x] Declarations compile.
