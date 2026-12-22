# Plan: `actors::bosses::dragon_brothers::{arena_pod, fireball, egg_shot, platform}` (from `ch/dragonbrothers.c`, decomp `dd255b2`; the dragon's parts)

> **Plan check 5b-6 (2026-12-22):** heading, the contract's callee names, §5's bound and §6.1's handlers aligned with main 7459abb; every change old → new in `wave5/coord/plancheck/PC_5b-6.md` §4.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Read with `dragon_brothers.md` §0 (the group's pattern, flag views,
messages, questions).

## 1. Summary

The four small kinds of `dragonbrothers.c`. **Pods** (0x378, four
around the arena at 2700 from the centre, one per 90 degrees, index =
variant − 50) rise and sink on the dragon's `pod_commands`; a player's
egg shot into a raised pod sets the pod's egg type and the pod throws
an **egg shot** (0x37A, a sprite) at the dragon, which reports
`EGG_HIT`. The **fireball** (0x379) flies from the dragon's mouth,
spins, and explodes on a wall or the floor. The **platform** (0x37B)
follows the dragon's `platform_command` between two heights.

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **A** | **arena_pod** | | | | |
| C1 | `chdragonbrothers_entrypoint_1` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80803574`; first update | `PodLocal.home`, partner, variant, position | home := position; map and flag (the brother beaten) → delete; the dragon (`kit::find::first_of_id` 0x377) as partner; the position on the circle (`set_xz_direction_keep_y`) | – | indexes 0..3; the beaten flag both ways |
| C3 | `func_808036E4`; on remove | – | – | – | empty (ported: the descriptor names it) |
| C4 | `func_808036EC`; C6, C7 | S, timer | `set_collidable` / `set_uncollidable` by S, `play_animation` | – | S 2, 4, 5, 8, 9 and others |
| C5 | `func_808037B0`; C7 | presentation 23..20, the dragon's `last_egg_type` | the dragon (partner); C5 of the dragon (`pods_open`); egg type := id − first egg id; the sound; C4 | – | egg ids of the six eggs; pods closed |
| C6 | `func_808038AC`; update | position y, `PodLocal.speed`, collision bits | §6.2 | – | each S 1..9 and command; `_ => {}` |
| C7 | `func_80803DC4`; message hook | – | `AFTER_LOOP`: the egg shot (0x37A) spawned ahead (`spawn_at_actor`; the C writes through the result unchecked: `None` panics "dragon pod: egg shot spawn failed", a guard never hit, P1-11 as for Q-5b2-12, §9), its variant = the pod's, egg type copied, the egg's speed (`add`); `TOUCHED`: an egg (`eggs::common::is_egg`) → its owner gets `send_to_marker`, C5 | – | replies as the C (1 handled, 0 else) |
| C8 | `func_80803EFC`; draw | – | mesh group by lifecycle bit 20, the standard draw | – | – |
| **B** | **fireball** | | | | |
| C9 | `chdragonbrothers_entrypoint_2` | – | – | – | the descriptor |
| C10 | `func_80803F4C`; first update | `Motion.velocity`, `spin`, bit 19, brother, partner | the dragon's block; aim at the player's position (`pitch_between_points`, `set_direction_from_angles`), the map's brother, model (ice: kept animation), three random spins | – | ice and fire |
| C11 | `func_808040A0`; on remove | – | – | – | empty |
| C12 | `func_808040A8`; update | position, rotation, `Motion` | S 1: frame time; the segment from the position to the next (`segment_hit`); hit → exploder at the point (`explode`, `_chexploder_entrypoint_3`, the point as `Option<&Vec3>`), shake, sound, fade, S 2; else position += velocity × dt, rotation += spin (**unscaled**: the C's quirk, O1); the trail (two scripts by brother) and the flight sound | – | S 1, 2; hit and no hit |
| C13 | `func_80804318`; draw | – | as C8 | – | – |
| C14 | `func_80804350`; message hook | – | `SKELETON_EXPLODED` and `EXPLODED`: the exploder of the reply pointer (`MessageReplies::pointer`; `set_exploder_section`, `set_exploder_impact_sound`, `set_exploder_dust`), the smoke; `TOUCHED` by a player → `send_interrupt(main, KNOCK_BACK)` | – | each message |
| **C** | **egg_shot** | | | | |
| C15 | `chdragonbrothers_entrypoint_3` | – | – | – | the descriptor |
| C16 | `func_8080449C`; first update | `Motion.velocity`, timer, marker bit 10, partner, brother, marker model, `spin`, `EggShot`, bit 20, scale; the dragon's `eggs_in_flight` | velocity from the rotation (2500); timer 0.5; uncollidable; marker +0x28 bit 10; the dragon (`kit::find::first_of_id`); the map's brother; the sprite model by egg type (ROM table) into `Marker::model`; three random spins; the frame count (`frame_count` of the sprite asset, `markers::model_asset`); bit 20; scale 1.5; `eggs_in_flight` + 1 (R-other) | – | – |
| C17 | `func_80804610`; C20 | `frame_position`, cube prop frame (`CubePropFlags::set_frame`) | `fmod(dt × 30 + position, count)`; the frame (5 bits) := truncation mod count | – | wrap at the count |
| C18 | `func_808046CC`; C20 | `trail_timer`, `age` | by egg type 1, 3, 5, 7, 4: the egg's effect (`fx/egg` 1, 2, 3, 5, 6: `spawn_egg_trail_slot12`, `spawn_egg_trail_slot11`, `spawn_fire_egg_flame`, `spawn_egg_smoke`, `spawn_golden_egg_trail`) with the age's remap and a random draw; the frame parity | – | each type and one other |
| C19 | `func_808048A4`; on remove | – | – | – | empty |
| C20 | `func_80804AA4`; update | position, `Motion`, timer, `spin` | S 1: frame time; C21 → C22, delete; else the segment test (`segment_hit`) → C22, delete; else gravity −25 on velocity y, position += velocity × dt, **`spin` := position, rotation += `spin`** (the C's quirk, O1), C17, C18, the loop sound; the timer ran out → the dragon's `eggs_at_pod` − 1 by variant (R-other), fade | – | hit, wall, flight, timeout |
| C21 | `func_808048AC`; C20 | – | `kit::custom_hits::sphere_hits_model` (`_subaddiecustomhits_entrypoint_2`, radius 90) on the dragon's marker (no new `CustomHitsRef`): hit in S 7..13 → sound, `send_to_marker(dragon, egg_shot::messages::EGG_HIT, own marker)`, delete, true | – | each S; [D] K&R `s32` |
| C22 | `func_808049D4`; C20 | – | particles (`run_particle_script`), the pooled sound, the egg burst (`spawn_egg_burst`, `fx/egg` 0) | – | – |
| C23 | `func_80804C6C`; message hook | – | – | – | reply 0 to all |
| C24 | `func_80804C90`; draw | – | the sprite draw (`kit::draw_2_5d::draw_billboard`, `_subaddiedraw25d_entrypoint_2`) after `set_keep_small` (`func_800E24D8`) | – | – |
| **D** | **platform** | | | | |
| C25 | `chdragonbrothers_entrypoint_4` | – | – | – | the descriptor |
| C26 | `func_80804CD0`; first update | position, brother, partner | the start height; the map's brother; the dragon (`kit::find::first_of_id`); active | – | – |
| C27 | `func_80804DB0`; on remove | – | – | – | empty |
| C28 | `func_80804DB8`; C29 | S | the sound at S 1, 2, 4; `start_animation` | – | each S |
| C29 | `func_80804E1C`; update | position y | the dragon's `platform_command`: raise / lower at 150 per second between −500 and −200, the loop sound, C28 at the ends; the command changed to its settled value (R-other) | – | each S 1..4 and command 0..3 |

No O6/O7 exception. The quirks of C12 and C20 are kept (O1).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| pod local words 0..3 | game state | `PodLocal` (R-local) |
| fireball, egg shot local words | game state | `Motion` with the O3 view `spin` (5b-3); `impl KindState for Motion` from 5b-1's walker unit (D-W5-60) |
| egg shot data block 0 (0x14) | game state | `EggShot` |
| the four descriptors, the egg models (`D_808058F0`), scripts, sounds | initialised data | the descriptors; `PodData`, `FireballData`, `EggShotData` |

## 4. Types

Declarations: `workers/p5/g5b6/src/dragon_brothers/{arena_pod, fireball,
egg_shot, platform}.rs` (compiled). `PodLocal { home, speed }`,
`EggShot` (+0x00 unused word kept, `frame_position`, `age`,
`frame_count`, `trail_timer`), the data structs, `pod_index()`.
Constants (p): `POD_ID` 0x378, `FIREBALL_ID` 0x379, `EGG_SHOT_ID` 0x37A,
`PLATFORM_ID` 0x37B, `FIRST_EGG_ID` 0x26B, the radius 2700, the heights.

## 5. Functions (ids F…)

`<W>` is `DragonPartsWorld` (`DragonPartsServices: DragonBrothersServices`, `dragon_brothers.md` §0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdragonbrothers_entrypoint_1` | `arena_pod::pod_info` | ported | C1 |
| F2 | `func_80803574` | `arena_pod::first_update` | ported | C2 |
| F3 | `func_808036E4` | `arena_pod::on_remove` | ported | C3 |
| F4 | `func_808036EC` | `arena_pod::set_state` | ported | C4 |
| F5 | `func_808037B0` | `arena_pod::egg_landed(world, actor, ActorId)` | ported | C5 |
| F6 | `func_808038AC` | `arena_pod::update` + `set_collision_by_height`, `rest_states`, `moving_states` | split (171) | C6 |
| F7 | `func_80803DC4` | `arena_pod::on_message` | ported | C7 |
| F8 | `func_80803EFC` | `arena_pod::draw` | ported | C8 |
| F9 | `chdragonbrothers_entrypoint_2` | `fireball::fireball_info` | ported | C9 |
| F10 | `func_80803F4C` | `fireball::first_update` | ported | C10 |
| F11 | `func_808040A0` | `fireball::on_remove` | ported | C11 |
| F12 | `func_808040A8` | `fireball::update` | ported | C12 |
| F13 | `func_80804318` | `fireball::draw` | ported | C13 |
| F14 | `func_80804350` | `fireball::on_message` | ported | C14 |
| F15 | `chdragonbrothers_entrypoint_3` | `egg_shot::egg_shot_info` | ported | C15 |
| F16 | `func_8080449C` | `egg_shot::first_update` | ported | C16 |
| F17 | `func_80804610` | `egg_shot::advance_frame` | ported | C17 |
| F18 | `func_808046CC` | `egg_shot::trail` | ported | C18 |
| F19 | `func_808048A4` | `egg_shot::on_remove` | ported | C19 |
| F20 | `func_80804AA4` | `egg_shot::update` | ported | C20 |
| F21 | `func_808048AC` | `egg_shot::hit_dragon -> bool` | ported | C21 |
| F22 | `func_808049D4` | `egg_shot::burst` | ported | C22 |
| F23 | `func_80804C6C` | `egg_shot::on_message` | ported | C23 |
| F24 | `func_80804C90` | `egg_shot::draw` | ported | C24 |
| F25 | `chdragonbrothers_entrypoint_4` | `platform::platform_info` | ported | C25 |
| F26 | `func_80804CD0` | `platform::first_update` | ported | C26 |
| F27 | `func_80804DB0` | `platform::on_remove` | ported | C27 |
| F28 | `func_80804DB8` | `platform::set_state` | ported | C28 |
| F29 | `func_80804E1C` | `platform::update` | ported | C29 |

29 originals: 28 ported, 1 split.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| pod 0x378 | F6 | `follow_path` | F8 | F3 | `Some(HandlersRef::DAMAGEABLE)` | F2 | std | F7 | – |
| fireball 0x379 | F12 | `follow_path` | F13 | F11 | `Some(HandlersRef::CONTACT_ONLY)` | F10 | std | F14 | – |
| egg shot 0x37A | F20 | `follow_path` | F24 | F19 | – | F16 | std | F23 | block 0 `EggShot` |
| platform 0x37B | F29 | `follow_path` | `set_standard_draw` | F27 | – | F26 | std | – | – |

The empty on-remove hooks are the TU's own functions (kept: the
descriptors name them; main's `do_nothing` (`fn(ActorIndex)`) behaves
the same, the porter may merge them, `merged` then).

### 6.2 The pod's update (F6, 171 lines: split)

`update`: frame time; the dragon (partner); `set_collision_by_height`
(the two height tests against home − 450 and home − 310 set and clear
the marker's two collision bits); the state's step by the dragon's
command: `rest_states` (S 1 lowered, 3 raised, 4 hidden, 5, 6, 7: the
command switches, the animation's end, `AFTER_LOOP` at half of S 5)
and `moving_states` (S 2 rising at `speed`, S 8 to the middle, S 9 to
the bottom: position y ± speed × dt clamped at the target, the loop
sound, the next S by command). Each `match` ends `_ => {}`.

## 7. Idioms

- The dragon's block through the partner (`Actors::of_marker`), short
  borrows (K5).
- Random draws in the original's order (`rng_mut`).

## 8. Names

- N4 **egg shot**: the pod's throw back at the dragon (not the
  player's egg).

## 9. For the specification and the adapter

- C12, C20: the quirks are observable (rotation); the adapter compares
  the rotation after each frame.
- C21: the custom-hit test's stub answers hit and miss.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C7's egg shot spawn
  (`dragonbrothers.c`:1926) panics on `None` where the console writes
  through null; unreachable while 0x37A's descriptor has the standard
  constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **`Motion` for the pod**: rejected; the pod moves itself and never
  through the move steps (R-local), as the platform.

## 11. Open questions

- **Q-5b6-7 (the mapping's `asm_review` on `func_808038AC`).** The
  order of the float constants in S 9 (home − 450 kept in its own
  local) is to be checked against the assembly; planned as the C reads.
  **Answered (2026-12-12, P2-10):** as planned, [D]: the porter reads
  the assembly in `oracle_build/us` for the order; float bit patterns
  become `f32`.

## 12. Checks

- [x] 29 functions declared (`cover.sh`); `cargo check` passes.
- [ ] Not checked: the assembly of S 9 (Q-5b6-7) and of C21 ([D]).
