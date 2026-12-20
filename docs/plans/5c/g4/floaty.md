# Plan: `actors::npc::floaty` (from `ch/floaty.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 12 functions; 405 lines.

## 1. Summary

Floaty (kind 0x486, `chfloaty_entrypoint_1`): an egg (model 0x923) the
player carries; when it hatches (`HATCH`) a second actor of the same kind
spawns as the hatchling (model 0x924), grows with a wobble, comments
(texts 0x1431..0x1433) and becomes a taxi-pack passenger (4c g6; the
passenger slot is the variant − 0x25, its flag the variant + 0x320). Near
the player a music layer (track 0x1C) fades in. The C's own comment says
the kind is not fully understood; the plan follows the code.

## 2. Contract (ids C)

Local block: the landing point (words 0..2), the landing timer (word 3),
the start point (words 4..6) (T1). The variant (`placement_value`,
§0.3) is 50..52 in the rows the C indexes (G1).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfloaty_entrypoint_0` | – | – | the passenger handlers (`floaty_passenger_handlers`: C2, C3; §0.5) | – | the taxi pack's table | – |
| C2 | `8080000C` (pick a point) → 1 | – | – | – | – | – | the arguments |
| C3 | `80800020` (place) | – | `defer_call(spawn_passenger, point, the three words, a, b)` [`_chbaddiesetup_entrypoint_6`, 4a g2; 4c g6's `spawn_passenger`] | the words passed as the C reads them | – | – | – |
| C4 | `8080007C` (taxi event) | scale, state | `set_scale(1.0)` (K&R bits, §0.2); `TaxiPack::state(argument)` (F1; Q-5c4-1): `STORED` → C7(4 if flag variant + 0x320 else 1); `DROPPED`, `DELIVERED`, `FLYING` → C7(6); else nothing | – | the taxi states | – | – |
| C5 | `80800118` (update) | state, timer, scale, target yaw, pitch, local, alpha | 1: player := `player_holding(marker)`; some → `send_interrupt_from(player, 0x53, marker)`. 2: `has_passed(0.47)` → `defer_message(0)`, `play_packed_at(sound word, position, range word)` [`func_800C4140`]; `is_stopped` → `mark_for_deletion(marker)`. 3: `step_timer_or_expire(target_pitch)` (the pitch as a timer, T25) → flag 0x340 clear → set it, `say(marker, 0x1431, 0xE, position, 0x6F)`; C7(4); else: s := `remap_clamped(pitch, 1.5, 0, 0.01, 1)`, a := remap(1.5, 0.75 → 0, 1), b := remap(0.75, 0 → 0, 1); s += \|sin(s × 720)\| × 0.25, a, b += \|sin(× 180)\| × 2; bones := `bone_transforms(marker, 8)` [`func_8010262C`, provisional]: some → `set_bone_scale(bones, id, −1, v, v, v)` [`func_800E0B8C`] for bones 0x2A (a), 0x2D (b), 0x30 (a), 0x33 (b), 0x39 (a), 0x3C (b), 0x3F (a), 0x36 (b) in this order; scale := s. Then C9(1), `func_8010C964(actor)` (4a g3, provisional `face_draw_update`). 4: `has_transformation_in(main, 10)` → flag 0x6DD else 0x6DE: clear and `player_in_range(position, 500, 0)` [`_subaddiedialog_entrypoint_4`] → set it, `say(0x1432 / 0x1433)`; `target_yaw := yaw_to_player`; `turn_yaw_damped(0.1, 0.5, 8)`; `func_8010C964`; C9(1). 6: `step_timer_or_expire(word 3)` → `clear_activity_radius(actor, false)`, `restore(actor, slot)` (`_subaddietaxi_entrypoint_5`), C7(4); else word 3 ≥ 7 → u := `remap(word 3, 8, 7, 0, 1)` [`func_800F12D4`]; scale := u / 2 + 0.5; position := `lerp(start, landing, u)`; y += sin(u × 180) × 100. Word 3 < 1 → alpha := remap(word 3, 1, 0, 255, 0) as a byte; `func_8010C964`; C9(1) | the alpha truncated to `i32`, stored as a byte | states 1..4, 6, other (nothing; 5) | – | – |
| C6 | `80800B68` (pick-up distance) → `f32` | – | variant − 0x32: 0, 1, 2 → 15; else 1000 | – | the variants | – | – |
| C7 | `808006AC` (set state) | state, flags, model, local | 1: `set_prop_flag` twice (the C calls it twice), `set_model(0x923, the marker's animation word)` [`func_80103140`], `set_scale(1.0)`. 2: set flag variant + 0x320; `clear_prop_flag`; `set_collidable(false)`; `put_player_at(main, row (variant − 50))` [`func_800F77E8`; G1]. 3: `invalidate_floor`; target pitch := 1.5; model 0x924; yaw := `yaw_to_player`; C9(10); y := `floor_height(position, 1000, −1000, 0)` [`func_800C6920`] + 100. 4: `invalidate_floor`; `clear_prop_flag`; model 0x924; scale 1; y := floor + 100. 5: `send_interrupt(main, 0x6E, C6)` [`func_800F7C0C`]. 6: `TaxiPack::set_state(slot, LANDING)` (F7); landing := `point_along_yaw(yaw, 300)` + position; landing.y := floor(landing) + 100; start := position; word 3 := 8; `clear_activity_radius(actor, true)`. Then `play_animation(state)` | – | states 1..6 | – | – |
| C8 | `8080090C` (message hook) | state | `HATCH`: state ≠ 2 → C7(2); 1. `TAXI_EVENT`: C4; 1. `TOUCHED`: flag variant + 0x320 and `can_pick_up(actor, slot)` → C7(5); 1. `PRE_DRAW`: `standard_pre_draw`; state 1 → `set_model_part(3, 1)` [`func_800DF744`]; 2 → (3, 2); 1. `AFTER_LOOP`: spawned := `spawn_at_point(0x486, position, yaw as i32)` with the re-read (§0.2; G2); C7(spawned, 3); its variant := ours; 1. `ACTIVATED`: `claim(actor, slot, floaty_passenger_handlers, 1)` → `set_scale(1.0)`, C7(4 if the flag else 1); else presentation bit 5 (§0.3) → `mark_for_deletion(marker)`, 1; then the marker's model 0x924 → `set_collision_scale(0.5)` (K&R bits), the marker's `i16` at +0x20 := −80 (Q-5c4-3); 1. Others 0 | the yaw truncated to `i32` | each message | – | – |
| C9 | `80800BD8` (sparkle) | – | `frame_tick(1)` [`func_8001210C`, provisional] → emitter := `new_emitter_of(0x1C)` [`func_800B5BE4`]; `emitter_preset(emitter, position, position, 1.0, sparkle script)`; `emit(emitter, count)`; always C11 | K&R: the actor as a word, its position as the word + 4; 1.0 as bits | – | – | – |
| C10 | `80800C4C` (on remove) | `kind_latch_2` | bit 19 → `fade_track(0x1C, 0, 2000)` [`func_800FCAE0`], `stop_track(0x1C)` [`func_800FCA90`], bit := 0 | – | – | – | – |
| C11 | `80800CA0` (music) | `kind_latch_2` | d := `squared_distance_to_player`; d > 250000: bit 19 → fade to 0 over 2000, stop, bit := 0. Else v := `remap_clamped(d, 0, 250000, 22000, 0)` as `i32`: bit 19 → `fade_track(0x1C, v, 2000)`; else `start_track(0x1C, v)` [`func_800FC618`], bit := 1 | the volumes truncated to `i32` | – | – | – |
| C12 | `chfloaty_entrypoint_1` | – | – | the descriptor (`floaty_info`): update C5, `follow_path`, `draw_with_message_setup` [`func_801018A4`], on-remove C10, message C8 | – | the registry's row | – |

G rows: **G1** C7(2) a variant outside 50..52 indexes past the three
player rows: "floaty: no player row for the variant". **G2** C8 the spawn
fails (the C uses the result unchecked): "floaty: hatchling not spawned".

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T2 `FloatyData`** (ROM): the animation table, the three player rows
  (`[Vec3; 3]`), the sparkle script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct FloatyLocal { pub landing: Vec3, pub timer: f32, pub start: Vec3 }
pub mod states { /* EGG 1, HATCHING 2, GROWING 3, WAITING 4, PICKED_UP 5, LANDING 6 */ }
pub const MUSIC_TRACK: u16 = 0x1C; // MusicWorld's track id type where bt_audio names one
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfloaty_entrypoint_0` | `floaty_passenger_handlers()` | ported | C1 | fixed |
| F2 | `8080000C` | `pick_passenger_point` | ported | C2 | fixed |
| F3 | `80800020` | `place_passenger` | ported | C3 | fixed |
| F4 | `8080007C` | `taxi_event(world, actor, argument)` | ported | C4 | fixed |
| F5 | `80800118` | `update` | ported | C5 | fixed |
| F6 | `80800B68` | `pick_up_distance(world, actor) -> f32` | ported | C6 | fixed |
| F7 | `808006AC` | `set_state` | ported | C7 | fixed |
| F8 | `8080090C` | `on_message` | ported | C8 | fixed |
| F9 | `80800BD8` | `sparkle(world, actor, count)` | ported | C9 | fixed |
| F10 | `80800C4C` | `on_remove` | ported | C10 | fixed |
| F11 | `80800CA0` | `proximity_music` | ported | C11 | fixed |
| F12 | `chfloaty_entrypoint_1` | `floaty_entry`, `floaty_info` | ported | C12 | fixed |

12 originals, all ported. Bundle `FloatyWorld`: ActorWorld, ContentWorld,
ProgressWorld, PlayerWorld, TalkWorld, SpatialWorld, SoundWorld,
MusicWorld, RenderWorld, FrameworkWorld, EngineWorld, TaxiWorld.

## 6. The cut

`floaty.rs`.

## 7. Idioms

- C5 state 3: the target pitch is a timer (T25/T26); a view
  `growth_timer()` over the field (O3).
- C9: K&R's word actor as `ActorIndex` (§0.2).

## 8. Names (ids N)

N1 models 0x923 (egg), 0x924 (hatchling). N2 flags 0x340, 0x6DD, 0x6DE,
the variant + 0x320. N3 texts 0x1431..0x1433, voice 0x6F. N4 interrupts
0x53 (hold), 0x6E (pick up). N5 track 0x1C. N6 form 10.

## 9. For the specification and the adapter

- C5: the wobble's bone order; C11's volume formula's inputs.
- C8: the spawn's re-read and the copied variant.
- G1, G2: their inputs.

## 10. Considered and rejected

- Merging C10 into C11: two originals, two hooks (on-remove and update).

## 11. Open questions

None of its own; Q-5c4-1 (the taxi state) and Q-5c4-3 (the marker's
+0x20) apply.
