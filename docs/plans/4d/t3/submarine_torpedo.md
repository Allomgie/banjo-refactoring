# Plan: actors::transformations::submarine::torpedo (from ch/torpedo.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions: `stony.md` §1, §11.
Spawned by `submarine_component.md` (U5) C9.

## 1. Summary

The submarine's torpedo, actor kind 0x168: a homing projectile (L9's
`Homing` in its data block) that leaves a bubble trail under water and
smoke above, and explodes on a wall, on a marker or a player it crosses,
after 3 seconds, or when told: a light flash, an area hit of 150 on the
markers, a shot (damage 7) at every player within 150, and the effects
(a camera shake, a flash behind it, bubbles in water) unless quiet. When
it is removed it calls its owner back (U5's `torpedo_gone`) with the
message 5. On the map 0x181 (Jolly Roger's sea-bottom cavern, the
minisub challenge) it homes on actors of kind 0x1C7; in versus maps on
players.

Shape: `submarine/torpedo.rs` in stage F's kind form (as T2's stinger):
`torpedo_entry<W>() -> ActorInfo<W>` with update, on_remove and
on_message hooks; the state in data block 0 (`TorpedoLife<W>`, R-block),
the phase in the kind state (`TorpedoPhase`), the velocity in the
actor's local motion (4b-2 `Motion`).

## 2. Contract (ids C…)

Stop points: none. Wraps: none. Draws: none. Panics: none of its own.
G4: F3's call of `func_80101FDC` without arguments passes the actor and
the phase (checked in the assembly of `oracle_build/us`: `$a0` and `$a1`
are the incoming arguments at the call; 4a's `start_animation(actor,
index)`).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `func_80800000` (C6) | – | `position.y < water_height` → `run_script(spawn_air_bubbles(position, 5, y + 200, 1), position, None, 1, BUBBLE_TRAIL)`; else `run_script(spawn_smoke_puff(position), position, None, 1, SMOKE_TRAIL)` | – | – | `D_808008F4`, `D_80800918` by symbol |
| C2 | `func_808000B8` (C3) | `quiet` | not quiet: `start_shake_at(ShakeAxis(0), 20, 0.6, position)`; `p := set_length_into(velocity, −70) + position`; `run_script(None, p, None, 1, FLASH)`; `p := set_length_into(velocity, −50) + position`; under water: `run_script(spawn_air_bubbles(p, 100, p.y + 200, 1), p, Some(position), 1, BLAST_BUBBLES)` | – | – | `D_808008B4`, `D_80800840` by symbol |
| C3 | `func_808001E0` (C6, C7, C8) | kind state | the same phase → nothing; `start_animation(actor, phase)` [G4]; the kind state now `EXPLODED`: `light := allocate()`, `set_color(LIGHT_COLOUR)`, `set_position(position)`, `set_radii_pair(300, 750)`; querier `(6, actor)`; `hit_markers_in_radius(position, 150, 2, 0, 0, marker)`; `collect_players_within(position, 150) ≠ 0` → `k := set_length_into(velocity, −200) + position`, `rewind`, each `next_player` → `shoot(player, homing.searcher as i8 as i32, 1, 7, &k)`; `fade_out_light(light, 1, 1)` (L5 F10); querier cleared; C2 | – | the phase: literals 2, 3 | `D_80800950` by symbol |
| C4 | `func_80800350` (C6, C7) | rotation | `(a, b) := pitch_and_yaw_of_vector(velocity)`; rotation x := −a, y := b. [D] `int` without `return` | – | – | – |
| C5 | `func_80800394` (on_remove) | `owner` | `Some(hook)` → `hook(marker, DETONATE, argument)` | – | – | – |
| C6 | `func_808003DC` (update) | life, kind state, motion, rotation | `t := age`, `dt`; `FLYING`: `steer_homing(actor, homing, velocity)` (L9 F7), `r := move_actor(actor, 0x100004)` (4b-2), `r == 0x20` → `last_step_end(&mut position)`; C4; rotation z += dt × 1200 (no normalisation); C1; `set_collidable(false)`, querier `(6, actor)`, `hit := first_marker_on_sweep(marker, last_position, position, 40)`, querier cleared, `set_collidable(true)`; `done := hit is some`; `player_crossed_by(last_position, position, 40, searcher) ≠ None` → done; `r == 0x20` or done or `3 < t` → C3(`EXPLODED`). `EXPLODED`: `mark_for_deletion`. Then `age := t + dt`, `last_position := position` (every phase) | – | the phase any (others: only the last two stores) | – |
| C7 | `chtorpedo_entrypoint_0` (U5 C9) | life, motion | `segment_hit(aim, muzzle, mask 0x20020)` → `d := set_length(subtract(aim, muzzle), 1)`, `muzzle += d` (the caller's copy: the port takes `&Vec3` and copies; the caller does not read it after); `actor := spawn_at(0x168, muzzle, 0)`; `vertical := 0`; velocity := `velocity`; C4; `last_position := muzzle`; `age := 0`; owner, argument, `water_height`; `quiet := false`; `set_collidable(true)`; `init_homing`, `set_searcher(argument)`; `current_map() == 0x181` → `track_actors(0x1C7)`, else `map_has(SPLIT_SCREEN)` (0x20) → `set_track_player(1)`; `limit_turn(4000)`; `search_homing_target(4000, 1200)`; C3(`FLYING`); its marker | – | `argument`: U5's slot word | the result kept by U5 |
| C8 | `func_80800720` (on_message) | life | `OWNER_GONE` (0x2C): `owner := None`, `mark_for_deletion`, 1. `DETONATE` (5): C3(`EXPLODED`), 1. `Message::ACTIVATED` (0x95): `set_ignored_hit_sources(0x10)` (4a), 1. `RECALLED` (0x78): `Some(hook)` → `hook(marker, RECALLED, argument)`, `owner := None`; `mark_for_deletion`; 1. `QUIET_BLAST` (0x98): `quiet := true`, 1. Else 0 | – | message any | – |
| C9 | `chtorpedo_entrypoint_1` | – | the kind's entry: update C6, alternative update the framework's `func_80105834`, draw `set_standard_draw` (`func_80101870`), on_remove C5, the handlers' `func_80108ED0`, `func_80107C2C`, on_message C8; the rest of `D_8080095C` by symbol | – | – | – |

**Exceptions.** O6: none (C4's angles are a returned pair of
`bt_core`). O7: none. O8: none.

## 3. State (ids T…)

| Original | Becomes |
|---|---|
| data block 0 (`ActorLocal_Torpedo`, `TorpedoEvents`: +0x00 to +0x33) | T2 `TorpedoLife<W>` |
| actor +0x28 (velocity), +0x34 (vertical) | 4b-2 `Motion` (as the stinger) |
| actor +0x44, +0x48, rotation z | 4a `rotation` (pitch, yaw, roll) |
| kind state `unk70_10` | T1 `TorpedoPhase` |
| `D_80800840`, `D_808008B4`, `D_808008F4`, `D_80800918`, `D_80800950` | ROM: the scripts, the light's colour; by symbol (O14) |
| `D_8080095C` | the kind's descriptor (C9) |

## 4. Types (ids T…)

```rust
/// T1 [O2, second form: written 2 and 3; the update handles 2 and 3].
pub struct TorpedoPhase(pub u8);  // FLYING 2, EXPLODED 3
/// T2. Data block 0 (0x34 bytes).
pub struct TorpedoLife<W> {
    pub homing: Homing,                      // +0x00 (L9 T22, 0x14 bytes)
    pub last_position: Vec3,                 // +0x14
    pub age: f32,                            // +0x20
    pub water_height: f32,                   // +0x24
    pub quiet: bool,                         // +0x28 [O1: 0 at the spawn, 1 on QUIET_BLAST]
    pub owner: Option<TorpedoOwnerHook<W>>,  // +0x2C [O4: both callers test it]
    pub argument: i32,                       // +0x30
}
pub trait TorpedoBounds: ActorWorld (4a) + PhysicsWorld (4b-2) + CollisionWorld (4b-2)
    + CombatWorld (L9) + EffectsWorld (L5) + CameraWorld (4b) + ManagerWorld (4b)
    + PlayerWorld (4c) + EngineWorld {}
```

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80800000` | `spawn_trail` | private | C1 |
| F2 | `func_808000B8` | `spawn_blast_effects` | private | C2 |
| F3 | `func_808001E0` | `set_torpedo_phase` | private | C3 |
| F4 | `func_80800350` | `face_velocity` [D] | private | C4 |
| F5 | `func_80800394` | `torpedo_on_remove` | kind hook | C5 |
| F6 | `func_808003DC` | `torpedo_update` | kind hook | C6 |
| F7 | `chtorpedo_entrypoint_0` | `spawn_torpedo -> MarkerId` | kind API | C7 |
| F8 | `func_80800720` | `torpedo_on_message` | kind hook | C8 |
| F9 | `chtorpedo_entrypoint_1` | `torpedo_entry` | descriptor | C9 |

9 originals: 9 planned; none merged, split, deferred or dropped.

**Calls:**

| Original | Rust | Level |
|---|---|---|
| `func_80100094`, `func_80108474`, `func_800FFAB0`, `func_80101FDC`, `func_8010A590`, `func_8010A570`, `func_80109EEC` | 4a: `local_data` (block 0), `spawn_at`, `mark_for_deletion`, `start_animation`, `set_collidable(false / true)`, `LifecycleFlags::set_ignored_hit_sources` | 4 |
| `func_8010B990`, `func_8010AA78`, `func_800C6A7C`, `func_800CD820`, `func_800CB840`, `func_800CB870` | 4b-2: `move_actor`, `last_step_end`, `segment_hit`, `first_marker_on_sweep`, the querier's set and clear | 4 |
| `func_80109BEC`, `func_8010CC10`, `func_8010CCE0`, `func_8010CCEC`, `func_8010D350` | 4a g3 `player_sense`: `hit_markers_in_radius`, `collect_players_within`, `PlayersInRange::rewind`, `next_player`, `player_crossed_by` | 4 |
| `func_800F7A7C` | 4c `shoot(player, shooter, kind, damage, from)` | 4 |
| `_sumissilehome_entrypoint_0` to `_6` | L9 `homing.md`: `init_homing` (`Homing::reset`), `track_actors`, `limit_turn`, `set_searcher`, `set_track_player`, `search_homing_target`, `steer_homing` (`CombatWorld`) | L9 |
| `_fxairbub_entrypoint_1`, `_fxdlsmoke_entrypoint_0`, `_chlightfader_entrypoint_1` | L5: `spawn_air_bubbles -> EmitterId`, `spawn_smoke_puff`, `fade_out_light` | L5 |
| `func_800E1610` | `CameraWorld::start_shake_at` (4b g3) | 4 |
| `func_800C8A98`, `func_800C8E84`, `func_800C8CB8`, `func_800C8E54` | `bt_render::lighting::light_list`: `allocate`, `set_color`, `set_position`, `set_radii_pair` (through 4a) | 4 |
| `func_800BABB8` | `bt_render::particles::run_script` | 4 |
| `func_800EA05C`, `func_800EA068` | `ManagerWorld::current_map`, `map_has(SPLIT_SCREEN)` (4b) | 4 |
| `func_800D8FF8`, `func_800EFA98`, `func_800EF04C`, `func_800EFB24`, `func_800EF368`, `func_800EE7F8`, `func_800F1A88` | `frame_time`; `bt_core`: `set_length_into`, `add_assign`, `subtract`, `set_length`, `copy`, `pitch_and_yaw_of_vector` | 4 / – |

## 6. The cut

One file `submarine/torpedo.rs`: constants and names (N1 to N3), T1,
T2, the bounds, F1 to F4, the hooks F5, F6, F8, the API F7, the entry
F9. Longest function: C6 (45 lines of C).

## 7. Idioms

- R-local as the stinger's: `let mut life = *world.block_mut::<TorpedoLife<W>>(actor, 0)`
  is not possible with the hook field unless `Copy`: `TorpedoLife<W>`
  derives `Clone, Copy` by hand (a `fn` pointer is `Copy`), read at the
  start of C6, written back before C3 (which reads `quiet` through C2).
- C3's player loop: `while let Some(player) = range.next_player()`.
- C7's muzzle: `let mut muzzle = *muzzle;`.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | actor 0x168 | `TORPEDO_ACTOR` |
| N2 | map 0x181, actor kind 0x1C7 | 4b's `MapId` for `MAP_181_JRL_SEA_BOTTOM_CAVERN` (the decomp's name), `MINISUB_TARGET` (P) |
| N3 | messages 5, 0x2C, 0x78, 0x98 | `DETONATE`, `OWNER_GONE`, `RECALLED`, `QUIET_BLAST` (P, to the framework's `Message` block; 0x95 is its `ACTIVATED`) |
| N4 | life fields | §4 |

## 9. For the specification and the adapter

- `chtorpedo.toml`; `[[layout]]` of `TorpedoLife` (the hook word as the
  adapter's callback id).
- Specials: age 3 and 3 ± 1 ulp; `move_actor` 0x20 and others; a sweep
  hit and a crossed player; water height above and below; each message;
  `quiet` both ways; the map 0x181 and option 0x20.
- The owner callback as a stub the log sees.

## 10. Considered and rejected

- **Merging the trail and the blast bubbles:** different scripts and
  sizes; one call each.
- **`owner: TorpedoOwnerHook` without `Option`:** O4 holds (both readers
  test; the clears store 0).

## 11. Open questions (ids Q-4dT3-…)

- **Q-4dT3-14 (to stage F's owner, 4a).** The message names N3 and
  N2's actor kind. Recommended: accept as (P).
  **Answered (2026-11-18, P2-18):** (a): the message names go into stage F's `Message` as (P), and the wave-5 receivers use them.

## 12. Checks

- [x] The C of all 9 functions read; each once in §5.
- [x] G4: F3's call (assembly).
- [x] No initialised data in the source (ROM by symbol).
- [x] Declarations compile (`src/submarine/torpedo.rs`).
