# Plan: `world::environments::witchyworld::cable_spark` (from `ch/cablespark.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `POINT_QUERY` → `Message::ATTACH_POINT` (0x97). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name. Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

Sparks on Witchyworld's power cables (0x33D), the receiver of the power
huts' `MUMBO_CAST`. A spark's zone (its variant − 0x32) is powered by a
hut's flag; a powered spark idles, then sparks for a random time with a
flickering point light, aimed at the camera, and shocks a player who
touches it (4d's electric zap). Variant 0x35 waits for a button press
instead of the player's distance. 13 functions.

## 2. Contract (ids C)

Local block T1 `CableSparkLocal`: the occlusion probe (byte +0x18), the
aim yaw (+0x28), aim pitch (+0x2C), the light (+0x30, `i32` handle).
Views: the timer; the state; lifecycle bit 24 ("powered", D6), bit 29
("button spark", D6), bit 20 `kind_latch` (flips every draw); activity
bit 12 `frame_flag`; the variant; the actor word +0x14 (D6).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chcablespark_entrypoint_0` | – | – | – | – | descriptor: update C2, `follow_path`, draw C6, on-remove C4, first update C3, spawn hook, message C5 | – | registry row | – |
| C2 | `8080000C` (update) | bit 24; timer; state; light | bit 24 := false; C10 → bit 24 := true; `update_loop_sound(position, state == SPARKING, buzz)`; expired := `step_timer_or_expire(timer)`. `IDLE`: bit 29 → expired and `button_frames(actor, 1) == 1` → `start_animation(CHARGING)`, timer 0.25; else expired and not C9 → `SPARKING`, timer `next_float_in(0.8, 1.2)`, C8, `set_light_lit(true)`. `CHARGING`: expired → `SPARKING`, timer 1.0, C8, lit. `SPARKING`: far := bit 29 ? false : C9; shocked := C12; `set_light_color(colours[chance(0.35)])`; expired or far or shocked → `IDLE`, timer := bit 29 ? `next_float_in(1.2, 1.4)` : 2.0, `set_light_lit(false)` | none | the colour row indexed by the chance's result (0 or 1) | none | states 1..3; the zone | RNG stubs | – |
| C3 | `8080024C` (first update) | probe; timer | probe := 0; timer := `next_float_in(0, 2)`; variant `BUTTON_SPARK` and C10 → `clear_activity_radius(true)`; C11 | none | – | none | – | – | – |
| C4 | `808002BC` (on-remove) | probe | probe ≠ 0 → `unregister(probe)` | none | the redundant masks of the C | none | – | – | – |
| C5 | `808002E8` (message hook) | bit 24 | `MUMBO_CAST`: bit 24 := C10; variant `BUTTON_SPARK` → bit 24 := false, C10 → `clear_activity_radius(true)`. `ACTIVATED` → C13. `POINT_QUERY` (0x97): offset := `set_xz_direction(yaw, 150 / scale)`, y += 175 / scale; `set_vector(offset)` (the reply vector). 1; others 0 | none | – | none | messages | – | – |
| C6 | `8080040C` (draw) | latch; frame flag | latch flipped; `set_render_mode(1)`; `set_part_selector(4, C10 ? 1 : 2)`; `draw(position, rotation, scale, model 0x6BC)`; frame flag := `visible()`; `SPARKING` → aim := C7; `set_part_selector(1, next_int_in(0, 4))`; `set_pre_draw_hook(standard_pre_draw)`; draw the marker's model at aim; `visibility_on_current_slot(probe) == 1` and latch and frame flag → aim := the view's rotation, `set_render_mode(0)`, `draw(…, model 0x6BB)` | none | the list parameter in registers [D] | none | states; the probe's visibility | RNG in the draw: stub | – |
| C7 | `80800590` (`aim_rotation`) | aim | camera := `view::position`; to := position − camera; dir := `set_direction(aim pitch, aim yaw, 100)`; cross in the order the actor's height against the camera's gives; yaw := `pitch_of_vector(cross)`; (aim pitch, aim yaw, `normalize_degrees(yaw − 90)`) | none | result in an out array (O6: returned) | none | above / below the camera | – | – |
| C8 | `80800668` (`pick_aim`) | aim | camera; `pitch_and_yaw_between_points(position, camera)`; yaw := `signed_angle_difference(own yaw, yaw)`; pitch negated; the offsets 0 or ±15 by the ±45 limits; aim yaw := `normalize_degrees(own yaw + offset)`; aim pitch := `normalize_degrees(offset)` | none | – | none | the bands at 45 and 0 | – | – |
| C9 | `808007B8` (`player_far`) | – | variant `BUTTON_SPARK` → false; `distance_squared(position, sensed player) > 1e6` | none | – | none | the band | – | – |
| C10 | `80800828` (`zone_powered`) | – | zone := variant − 0x32: 1 `SAUCER_POWERED`, 2 `DOME_POWERED`, 3 `ZONE_THREE_POWERED`; other zones true | none | K&R | none | zones 1..3, others | – | – |
| C11 | `808008BC` (`snap_to_surface`) | position | start := position + 100 along the yaw; end := position − 50; `floor_below(start, end, hit, word +0x14)` hit → position := end (as the probe leaves it), + scale × 5 along the yaw; `sync_marker_rotation` | none | the actor word +0x14 as the filter (D6) | none | hit or not | – | – |
| C12 | `80800970` (`shock_player`) | – | main player; not `is_noticeable` → false; (centre, radius) := `first_hit_sphere`; spark := position + scale × 40 along the yaw; `spheres_overlap(spark, scale × 50, centre, radius)` and `interrupt_player(player, 0x51) == 2` → `electric_zap(actor, centre)`, true; else false | none | the interrupt's reply (D7) | none | overlap; replies | – | – |
| C13 | `80800A48` (`make_light`) | light; probe; bit 24 | radii := the ROM pair × scale; light := `allocate_light`; colour row 0; position; flags 11; radii; lit := state == `SPARKING`; probe := `new(1)`; `set_position(probe, position)`; bit 24 := C10; variant `BUTTON_SPARK` → false | none | the probe id kept as `u8` | none | – | – | – |

O6: C7 (an out array returned as `Vec3`). O7, O9: none.

## 3. State (ids T)

ROM: `CableSparkData { colours: [[i32; 3]; 2], radii: [f32; 2], buzz:
SoundScriptRef }`. No content state.

## 4. Types (ids T)

```rust
/// T1. The local block (R-local).
pub struct CableSparkLocal { pub probe: u8, pub unread_19: [u8; 15], pub aim_yaw: f32,
    pub aim_pitch: f32, pub light: i32, pub unread_34: u32 }
pub mod states { /* IDLE 1, CHARGING 2, SPARKING 3 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chcablespark_entrypoint_0` | `cable_spark_info` | kind | C1 | fixed |
| F2 | `8080000C` | `update` | hook | C2 | fixed |
| F3 | `8080024C` | `first_update` | hook | C3 | fixed |
| F4 | `808002BC` | `on_remove` | hook | C4 | fixed |
| F5 | `808002E8` | `on_message` | hook | C5 | fixed |
| F6 | `8080040C` | `draw` | draw hook | C6 | fixed |
| F7 | `80800590` | `aim_rotation(world, actor) -> Vec3` | private | C7 | preferred |
| F8 | `80800668` | `pick_aim` | private | C8 | preferred |
| F9 | `808007B8` | `player_far -> bool` | private | C9 | preferred |
| F10 | `80800828` | `zone_powered -> bool` | private | C10 | preferred |
| F11 | `808008BC` | `snap_to_surface` | private | C11 | preferred |
| F12 | `80800970` | `shock_player -> bool` | private | C12 | preferred |
| F13 | `80800A48` | `make_light` | private | C13 | preferred |

Bundle `CableSparkWorld`: 4a g1 (model draw, presentation), 4a g3 (joy,
player sense), 4b lighting, occlusion (bt_render), camera view, floor
probe, 4c player hit spheres, 4d L5 electric zap.

**Demand:** D6 lifecycle bits 24 and 29 and the actor word +0x14: 4a's
neutral accessors (P1-17's list), which the kind wraps as private views
("powered", "button spark"; Q-5d2-6; wave-4 change: work item W-3). D7
`interrupt_player` (`func_800F7B9C`) returns the state machine's reply
(`i32`; 4c's interface names it `send_interrupt`; P2-28, Q-5d2-7;
wave-4 change: work item W-10).

## 6. The cut

One file `cable_spark.rs`.

## 7. Idioms

- The latch flips in every draw (the glow is drawn every other frame).

## 8. Names (ids N)

N1 flags: `SAUCER_POWERED`, `DOME_POWERED` (`power_huts::flags`),
`ZONE_THREE_POWERED` 0x18C. N2 `BUTTON_SPARK` (variant 0x35),
`BOX_MODEL` 0x6BC, `GLOW_MODEL` 0x6BB. N3 message 0x97
`messages::POINT_QUERY` (P), this module's constant (P1-03: one per
module until one sender is shown); 0x0A from the huts and from 5b-7's
fuse box A (`weldarboss/fusebox.c`): 5a-2's
`mumbo_pad::messages::MUMBO_CAST` (P1-01).

## 9. For the specification and the adapter

- C2: the timer and the chance as stubs; C8, C9 the bands.

## 10. Considered and rejected

- The light as `Option<LightId>` in the block: kept as the C's `i32`
  word (the block is compared).

## 11. Open questions

- **Q-5d2-7** (4c): D7. Recommendation: `interrupt_player` returns the
  state machine's reply (`i32`).
  **Answered (2026-12-12, P2-28):** as recommended: it returns the reply
  (§5 D7).

## 12. Checks

- [x] 13 functions; no stop points; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/cable_spark.rs`; compiled (group report)
