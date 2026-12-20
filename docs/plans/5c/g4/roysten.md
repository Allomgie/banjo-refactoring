# Plan: `actors::npc::roysten` (from `ch/gold/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 9 functions; 395 lines.

## 1. Summary

Roysten, Banjo's goldfish, stranded on the Isle o' Hags (kind 0x3EF,
`chgoldfish_entrypoint_0`): he hops about in his territory, talks on
approach, is picked up by Banjo-Kazooie (form 1) and carried above the
player, is thrown into water when the player is ready (a ray search for
water ahead), splashes in, turns to the player and teaches an ability
(0x30), then fades out. Flags: 0x51E (met), 0x1DA (first text said),
0x1BF (rescued: he is deleted at the first update).

## 2. Contract (ids C)

Local block (T1): the target point (words 0..2), the base scale (word 3),
the start point (words 4..6), the water's height (word 7). The target
pitch (+0x50) is the roll's target and the target yaw (+0x54) the yaw's
(§0.3); the roll is `rotation.z`.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chgoldfish_entrypoint_0` | – | – | the descriptor (`roysten_info`) | – | the registry's row | – |
| C2 | `80800000` (first update) | state, local, roll, position | flag 0x1BF → `mark_for_deletion(marker)`, return; 0x1DA → C5(6); else 0x51E → C5(3); word 3 := scale; roll := 90; C9(position) (the result unread) | – | – | – | – |
| C3 | `8080009C` (update) | state, timer, local, position, scale, rotation, targets | states 2, 6..10 first: `func_8010C964(actor)` (4a g3, provisional, as `floaty.md`). 1: 0x51E → C5(2), return; else `talk_on_approach(actor, position, rules)` [`_subaddiedialog_entrypoint_7`, 5c-5]. 2: 0x1DA clear → set, `say(marker, 0x15BF, 0xE, position, 0x67)`. 3: `step_timer_or_expire(timer)` → target yaw := `random_float(0, 360)`; target pitch := 270 if roll = 90 else 90; start := position; `random_point_in_territory(group − 1, &mut target)` [`func_800CD08C`, 4b]; C9(target) → C5(4). 4: C8(start, target, position, 0.5, 50) = 1.0 → C5(3). 5: `main_player_point(1, &mut target)` [`func_8008FE94`]; t := C8(…, 1.0, 150); 1 − t = 0 → `set_main_player_control_lock(0)`, C5(6); scale := word 3 × (1 − t × 0.5); C6. 6: `main_player_position(&mut position)` [`func_8008FE68`]; y += 200; `step_timer_or_expire` → timer := 40, `say(random_int(0x15C2, 0x15C5), …)`; `func_800F71D4(main)` (4c, provisional `ready_to_throw`) → C5(7). 7: y0 := y; p := C8(…, 1.0, 200); roll := sin(`lerp(p, 270, 540)` [`func_800F1214`]) × 70; timer expired → C5(8); y ≤ word 7 and word 7 < y0 → C7(position); scale := word 3 × p. 8: `turn_to_player_and_animate(6, −1)` → C5(9) | – | states 1..10, other (nothing) | `random_float`, `random_int` | – |
| C4 | `808004AC` (message hook) | state | `DIALOG_ENDED` (text half): 0x15BF → C5(3); 0x15C0 → `learn_ability(0x30, not flag 0x648)` [`func_800C7074`], C5(10); 1. `DIALOG_STEP`: text 0x15C0, answer 1 and flag 0x649 → `func_800CF700()` (4b, provisional; §0.6 D11); 1. `DIALOG_CAMERA`: `set_shot_scaled(framing, scale)`; 1. `TOUCHED`: state 3 or 4 and `has_transformation_in(main, 1)` → C5(5); 1. Others 0 | the halves as 5c-5 §0.4 | each message | – | – |
| C5 | `808005F0` (set state) | state, timer, targets, local, `visible`, roll | 3: timer 1, play 3. 4: timer 0.5, play 4. 5: `play_jingle(0xE)` [`func_800FC6B0`, provisional]; `main_player_point(1, &mut target)`; start := position; timer 1; target yaw := `main_player_yaw()` [`func_80090010`]; target pitch := 0; `set_main_player_control_lock(1)`; play 5. 6: `visible := false`; timer 40; play 6. 7: timer 1; `main_player_point(1, &mut start)`; target yaw := main yaw; up to four tries: target := start + `xz_vector(target yaw, 300)` [`func_800EFCD8`]; ray from target at start.y + 500; roll := 0; target pitch := 0; target.y := start.y − 500; hit := `raycast(from, &mut target, &mut normal, 0)` [`func_800BEF00`]; hit and `surface_kind(hit)` [`func_800C84B0`] = 4 (water) → word 7 := target.y; from := target; target.y −= 3 × `height(actor)` [`func_80103EF4`]; no second hit → `visible := true`, play 7, return; a hit → target yaw += 90. Four tries without water: no state change (the state stays 6; timer and targets as written). 8: `play_jingle(0xE)`; target yaw := `yaw_to_player`; `func_800F8300(main, 1, position)` (4c, provisional `face_point`); play 8. 9: `say(0x15C0, 0x4E, position, 0x67)`; play 9. 10: `func_800F82D4(main, 0)` (4c, provisional); `kit::fade::start(actor)` [`_subaddiefade_entrypoint_3`]; play 10. Other: play | – | states 1..10 | – | – |
| C6 | `80800924` (trail) | – | `particles_at(position, None, scale, 1, trail script)` [`func_800BBCB8`] | K&R: the scale's bits as a word (§0.2: the float) | – | – | – |
| C7 | `80800964` (splash) | – | w := `water_height()` [`func_800BED50`]; p := (x, w, z); `play_packed_at(sound word, position, range word)`; fx := `splash(p, 35)` [`_fxsplash_entrypoint_2`]; `ripple(3, p)` [`_fxripple_entrypoint_0`]; `set_velocity_box(fx, …)` [`func_800BA930`], `emit(fx, 10)` twice with two boxes; `splash_25d(p)` [`_fxsplash25d_entrypoint_0`]; p.y −= 30; fx := `air_bubbles(p, 20, w, 1.0)` [`_fxairbub_entrypoint_1`]; box; `emit(fx, 8)` | the boxes are code literals | – | – | – |
| C8 | `80800AB4` (hop) → `f32` | timer, position (out), yaw, roll | `step_timer_or_expire(timer)` (unread); t := `remap_clamped(timer, duration, 0, 0, 1)`; out := `lerp(start, end, t)`; out.y += sin(t × 180) × height; yaw := `approach_angle(yaw, target yaw, 0.5, 0.1, 10)` [`func_800F1FF0`]; roll := approach(roll, target pitch, …); t | – | – | – | – |
| C9 | `80800BA8` (snap to floor) → `bool` | the point | from := point + 300 up; point.y −= 300; `raycast(from, &mut point, &mut normal, 0)` → point.y += 20, true; else false (the point stays 300 lower) | – | hit, no hit | – | – |

G rows: none (the C has no unchecked lookup in this file; the raycast's
result is tested).

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T2 `RoystenData`** (ROM): the animation table, the approach rules
  (5c-5's `ApproachRules`), the framing, the trail script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct RoystenLocal { pub target: Vec3, pub base_scale: f32, pub start: Vec3, pub water_y: f32 }
pub mod states { /* WAITING 1, MET 2, RESTING 3, HOPPING 4, PICKED_UP 5,
    CARRIED 6, THROWN 7, LANDED 8, REWARD 9, FADING 10 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chgoldfish_entrypoint_0` | `roysten_entry`, `roysten_info` | ported | C1 | fixed |
| F2 | `80800000` | `first_update` | ported | C2 | fixed |
| F3 | `8080009C` | `update` | ported | C3 | fixed |
| F4 | `808004AC` | `on_message` | ported | C4 | fixed |
| F5 | `808005F0` | `set_state` | ported | C5 | fixed |
| F6 | `80800924` | `trail` | ported | C6 | fixed |
| F7 | `80800964` | `splash(world, position)` | ported | C7 | fixed |
| F8 | `80800AB4` | `hop(world, actor, start, end, out, duration, height) -> f32` | ported | C8 | fixed |
| F9 | `80800BA8` | `snap_to_floor(world, point: &mut Vec3) -> bool` | ported | C9 | fixed |

9 originals, all ported. Bundle `RoystenWorld`: ActorWorld,
ContentWorld, ProgressWorld, PlayerWorld, TalkWorld, ApproachWorld,
DialogCameraWorld, SpatialWorld, PhysicsWorld, SoundWorld, MusicWorld,
RenderWorld, WaterFxWorld, FrameworkWorld, EngineWorld.

## 6. The cut

`roysten.rs` (module name by the character; the TU is `gold/fish.c`).

## 7. Idioms

- C8 takes the local block's points by value and writes the position
  through the world (no aliasing of the block and the actor, O8).
- C9's lowered point on a miss is kept (observable at the first update).

## 8. Names (ids N)

N1 flags 0x1BF, 0x1DA, 0x51E, 0x648, 0x649. N2 texts 0x15BF, 0x15C0,
0x15C2..0x15C5; voice 0x67. N3 ability 0x30. N4 jingle 0xE. N5 surface
kind 4 (water). N6 form 1.

## 9. For the specification and the adapter

- C5(7): the four tries and their order; the no-water outcome.
- C3: the random draws.
- C9: the miss's lowered point.

## 10. Considered and rejected

- Dropping C8's unread timer result: kept (the step is the effect).

## 11. Open questions

None of its own.
