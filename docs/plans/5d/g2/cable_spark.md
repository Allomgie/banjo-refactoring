# Plan: `bt_game_content::world::environments::witchyworld::cable_spark` (from `ch/cablespark.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `POINT_QUERY` → `Message::ATTACH_POINT` (0x97). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name. Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 13 = plan 13, names in full; §2.1 gives main's items (the
> group's map is `power_huts.md` §0.4; where a row's word differs, they
> win); D6 and D7 are on main; row C2: an unpowered spark does nothing
> in its update; depends on `power_huts::flags`; record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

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
Views: the timer; the state; lifecycle bit 24 ("powered",
`lifecycle_bit_24`, D6), bit 29 ("button spark", `player_driven`, D6), bit 20 `kind_latch` (flips every draw); activity
bit 12 `drawn_this_frame`; the variant; the actor word +0x14
(`Actor::collision_filter`, D6).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chcablespark_entrypoint_0` | – | – | – | – | descriptor: update C2, `follow_path`, draw C6, on-remove C4, first update C3, spawn hook, message C5 | – | registry row | – |
| C2 | `func_8080000C_chcablespark` (update) | bit 24; timer; state; light | bit 24 := false; not C10 → nothing more (no sound, no timer, no state step). C10 → bit 24 := true; `update_loop_sound(position, state == SPARKING, buzz)`; expired := `step_timer_or_expire(timer)`. `IDLE`: bit 29 → expired and `button_frames(actor, 1) == 1` (services; `kit::joy`) → `start_animation(CHARGING)`, timer 0.25; else expired and not C9 → `SPARKING`, timer `next_float_in(0.8, 1.2)`, C8, `set_light_lit(1)`. `CHARGING`: expired → `SPARKING`, timer 1.0, C8, lit. `SPARKING`: far := bit 29 ? false : C9; shocked := C12; `set_light_colour(colours[chance(0.35)])`; expired or far or shocked → `IDLE`, timer := bit 29 ? `next_float_in(1.2, 1.4)` : 2.0, `set_light_lit(0)` | none | the colour row indexed by the chance's result (0 or 1) | none | states 1..3; the zone | RNG stubs | – |
| C3 | `func_8080024C_chcablespark` (first update) | probe; timer | probe := 0; timer := `next_float_in(0, 2)`; variant `BUTTON_SPARK` and C10 → `reset_activity_radius(true)`; C11 | none | – | none | – | – | – |
| C4 | `func_808002BC_chcablespark` (on-remove) | probe | probe ≠ 0 → `unregister_probe(probe)` | none | the redundant masks of the C | none | – | – | – |
| C5 | `func_808002E8_chcablespark` (message hook) | bit 24 | `MUMBO_CAST`: bit 24 := C10; variant `BUTTON_SPARK` → bit 24 := false, C10 → `reset_activity_radius(true)`. `ACTIVATED` → C13. `Message::ATTACH_POINT` (0x97): offset := `set_xz_direction(yaw, 150 / scale)`, y += 175 / scale; `replies.set_vector(offset)` (the reply vector). 1; others 0 | none | – | none | messages | – | – |
| C6 | `func_8080040C_chcablespark` (draw) | latch; frame flag | latch flipped; `set_render_mode(1)`; `set_part_selector(4, C10 ? 1 : 2)`; `draw(position, rotation, scale, model 0x6BC)`; frame flag := the last draw's result (`DrawSettings::visible`); `SPARKING` → aim := C7; `set_part_selector(1, next_int_in(0, 4))`; `set_pre_draw_hook(standard_pre_draw)`; draw the marker's model at aim; `probe_visibility_on_current_view(probe) == Visibility::Visible` and latch and frame flag → aim := `current_view_rotation()`, `set_render_mode(0)`, `draw(…, model 0x6BB)` | none | the list parameter in registers [D] | none | states; the probe's visibility | RNG in the draw: stub | – |
| C7 | `func_80800590_chcablespark` (`aim_rotation`) | aim | camera := `camera_position()`; to := position − camera; dir := `set_direction(aim pitch, aim yaw, 100)`; cross in the order the actor's height against the camera's gives; yaw := `pitch_of_vector(cross)`; (aim pitch, aim yaw, `normalize_degrees(yaw − 90)`) | none | result in an out array (O6: returned) | none | above / below the camera | – | – |
| C8 | `func_80800668_chcablespark` (`pick_aim`) | aim | camera; `pitch_and_yaw_between_points(position, camera)`; yaw := `signed_angle_difference(own yaw, yaw)`; pitch negated; the offsets 0 or ±15 by the ±45 limits; aim yaw := `normalize_degrees(own yaw + offset)`; aim pitch := `normalize_degrees(offset)` | none | – | none | the bands at 45 and 0 | – | – |
| C9 | `func_808007B8_chcablespark` (`player_far`) | – | variant `BUTTON_SPARK` → false; `distance_squared(position, sensed player) > 1e6` | none | – | none | the band | – | – |
| C10 | `func_80800828_chcablespark` (`zone_powered`) | – | zone := variant − 0x32: 1 `SAUCER_POWERED`, 2 `DOME_POWERED`, 3 `ZONE_THREE_POWERED`; other zones true | none | K&R | none | zones 1..3, others | – | – |
| C11 | `func_808008BC_chcablespark` (`snap_to_surface`) | position | start := position + 100 along the yaw; end := position − 50; `map_segment_hit(start, end, hit, SurfaceFlags(collision_filter))` hit → position := end (as the probe leaves it), + scale × 5 along the yaw; `sync_marker_rotation` | none | the actor word +0x14 (`collision_filter`) as the filter (D6) | none | hit or not | – | – |
| C12 | `func_80800970_chcablespark` (`shock_player`) | – | main player; not `is_noticeable` → false; (centre, radius) := `hit_sphere(player, 0)`; spark := position + scale × 40 along the yaw; `spheres_overlap(spark, scale × 50, centre, radius)` and `send_interrupt(player, InterruptId(0x51)) == InterruptReply(2)` → `electric_zap(actor, centre)`, true; else false | none | the interrupt's reply (D7) | none | overlap; replies | – | – |
| C13 | `func_80800A48_chcablespark` (`make_light`) | light; probe; bit 24 | radii := the ROM pair × scale; light := `allocate_light()`; colour row 0; position; flags 11; radii; lit := state == `SPARKING`; probe := `register_probe(ProbeMode of 1)`; `set_probe_position(probe, position)`; bit 24 := C10; variant `BUTTON_SPARK` → false | none | the probe id kept as `u8` | none | – | – | – |

O6: C7 (an out array returned as `Vec3`). O7, O9: none.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Trait `CableSparkServices: ActorWorld + LightServices`. The rest is
`power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the light (C2, C13) | `func_800C8A98`, `func_800C8E84`, `func_800C8FE0`, `func_800C8CB8`, `func_800C8D4C`, `func_800C8F64` | `LightServices` methods (`set_light_colour`, `set_light_lit(light, i32)`); the plan's `i32` word holds `LightId.0` | existing trait |
| the probe (C4, C6, C13) | `func_800E8714`, `func_800E87E0`, `func_800E8830`, `func_800E88E4` | `OcclusionWorld::{register_probe(ProbeMode) -> u8, unregister_probe, set_probe_position}`; the visibility as `OnionPlatformServices::probe_visibility_on_current_view(handle) -> Visibility` | S |
| the camera (C6 to C8) | `func_800E3980`, `func_800E3A58` | `ViewWorld::{camera_position, current_view_rotation}` | S |
| the draw's result (C6) | `func_800DF350` | `DrawSettings::visible`; `ModelRenderWorld::draw_model` returns the same answer | S |
| the player's sphere (C12) | `func_800F57F0`, `func_800F6478`, `func_800F7B9C` | `lifecycle::queries::{hit_sphere(player, 0) -> (Vec3, f32), is_noticeable(player)}`, `send_interrupt(player, InterruptId) -> InterruptReply` | S |
| the zap (C12) | `_chelectricfence_entrypoint_1` | `subsystems::effects::electric_sparks::electric_zap(world, actor, &Vec3)` | S |
| the point query (C5) | `func_80101010` | `Message::ATTACH_POINT` (0x97, D-W5-70); `world.replies_mut().set_vector(&Vec3)` | D |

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
| F2 | `func_8080000C_chcablespark` | `update` | hook | C2 | fixed |
| F3 | `func_8080024C_chcablespark` | `first_update` | hook | C3 | fixed |
| F4 | `func_808002BC_chcablespark` | `on_remove` | hook | C4 | fixed |
| F5 | `func_808002E8_chcablespark` | `on_message` | hook | C5 | fixed |
| F6 | `func_8080040C_chcablespark` | `draw` | draw hook | C6 | fixed |
| F7 | `func_80800590_chcablespark` | `aim_rotation(world, actor) -> Vec3` | private | C7 | preferred |
| F8 | `func_80800668_chcablespark` | `pick_aim` | private | C8 | preferred |
| F9 | `func_808007B8_chcablespark` | `player_far -> bool` | private | C9 | preferred |
| F10 | `func_80800828_chcablespark` | `zone_powered -> bool` | private | C10 | preferred |
| F11 | `func_808008BC_chcablespark` | `snap_to_surface` | private | C11 | preferred |
| F12 | `func_80800970_chcablespark` | `shock_player -> bool` | private | C12 | preferred |
| F13 | `func_80800A48_chcablespark` | `make_light` | private | C13 | preferred |

Trait `CableSparkServices` (§2.1), over: 4a g1 (model draw, presentation), 4a g3 (joy,
player sense), 4b lighting, occlusion (bt_render), camera view, floor
probe, 4c player hit spheres, 4d L5 electric zap.

**Demand:** all on main. D6: `LifecycleFlags::lifecycle_bit_24` (6-3
renames it, erratum), `LifecycleFlags::player_driven` (bit 29) and
`Actor::collision_filter` (+0x14); the kind wraps the two bits as private
views ("powered", "button spark"). D7: `send_interrupt(player,
InterruptId) -> InterruptReply`.

## 6. The cut

One file `cable_spark.rs`.

## 7. Idioms

- The latch flips in every draw (the glow is drawn every other frame).

## 8. Names (ids N)

N1 flags: `SAUCER_POWERED`, `DOME_POWERED` (`power_huts::flags`),
`ZONE_THREE_POWERED` 0x18C. N2 `BUTTON_SPARK` (variant 0x35),
`BOX_MODEL` 0x6BC, `GLOW_MODEL` 0x6BB. N3 message 0x97 the global
`Message::ATTACH_POINT` (erratum; not on main yet, the first unit that
needs it adds it, D-W5-70); 0x0A from the huts and from 5b-7's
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
