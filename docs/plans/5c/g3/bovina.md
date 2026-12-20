# Plan: `actors::npc::bovina`, `::bovina::flies` (from `ch/mayafarmer.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 6 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Bovina (Mayahem Temple) asks Banjo-Kazooie (form 1) to shoot the flies
(0x2F8) that bother her cow; she spawns up to eight of them in a
territory group, each shot fly reports to her, and when none is left
she thanks the player and jiggy 4 appears (flag 0x4D marks the first
talk). The flies wander between territory points above a floor height
and fall when shot. 19 functions: `bovina` 10, `flies` 9.

## 2. Contract (ids C)

Bovina keeps her dialog-shot phase in `kind_value` (ids 8..0) and the
number of flies left in `placement_value()` (behaviour bits 15..7). A
fly's local block is `FlyLocal` (T3: target point, speed, velocity at
+0x28); its timer (+0x58) is the floor height; its territory keys are
`territory_group()` (bits 31..25) and `territory_volume()` (bits 9..4),
both stored plus one; `partner` is Bovina.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmayafarmer_entrypoint_0`, `_1` | – | – | descriptors: Bovina (update C9, on remove C8, first update C10, message C7); fly (update C12, alternative update the path step, first update C13, message C11, the standard `func_80108ED0` slot) | – | registry rows | – |
| C2 | `80800000` (focus) | phase | 5c-5's F-S2: owner 8, framing, scale, position, rotation; no arm for 3 | – | – | – | – |
| C3 | `808000B0` (node shot) | phase | 5c-5's F-S3 **with a speaker** (the fourth argument, a marker; `speaker: Option<MarkerId>`, P1-04); `main_enter_pod(own, 8, flags)`; no arm for 3 | – | – | – | – |
| C4 | `80800138` (end the shot) | phase | 5c-5's F-S1 (leave call with an unread second argument [D]) | `int` without `return` | – | – | – |
| C5 | `80800180` (say) | `kind_behaviour_bit` | `say(own, dialog, options \| 4, position, 0x2A)`; behaviour bit 30 := true | – | – | – | – |
| C6 | `808001CC` (set state) | state, timer | `play_animation(state)` (called without arguments: the registers still hold the actor and the state [D]); the state is now 4 → `start_track(0x10)`, C5(0xF07, 0xB), timer := 0 | K&R; callers pass a state the declaration lacks [D] | – | – | – |
| C7 | `80800228` (message) | flags, count, Content T2 | `ACTIVATED` → `acquire_expression(1, 0x2A)`, `set_look_limits(80, 30)`, `defer_message(actor, 0)`. `FLY_NEAR` → state 1 → C6(3). `DIALOG_ENDED` → bit 30 := false; 0xF07 → `set_dialog_camera_shot(100, 0)`, C3(4, 0x2010, own), `spawn_collectible(jiggy 4, None, 1, None)`; 0xF06 → C4. `DIALOG_STEP` 0xF06 and not `func_800C07F4()` → set flag 5. `SHOT_END` 0xF → C2(2, 1), 4; 4 → C4, 4; others 3. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`. `SHOT` (a fly's, forwarded) → count −= 1; ≤ 0 → C6(4). `AFTER_LOOP` → group := `territory_group_at(T2)`; count ≥ 9 → 8; count times: `random_point_in_group(group, &mut T2)`, `spawn_at_point(0x2F8, T2, truncate_to_i32(random_f32_in(0, 360)))` (**one draw** each; §6.1 stop point), its partner := own marker (re-read [O8]). Others 0; handled 1 | the count as `placement_value()` / `set_placement_value` | – | – | – |
| C8 | `80800520` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C9 | `80800540` (update) | visible, flags, state, target yaw, timer | `sensed_player_position()`: not `kind_latch_2` and y < 2000 → `visible` := false, return. `visible` := true; expression update; `deflect_projectiles(position, 140, 0, 110, 14)`. Not bit 30 and `main_player_has_transformation_in(1)` and not `is_spawned(jiggy 4)` → `can_talk_face_to_face(position, yaw as i32, 350, 70, 6)` and not `replace_progress_flag(0x4D, true)` → C2(2, 0), C5(0xF06, 11); else `talk_button_face_to_face(…)` → C5(0xF08, 11). **1** count ≤ 0 → C6(4); return. **3** target yaw × 0.9; `has_passed(0.06)` or `(0.8)` → one-shot; `has_passed(0.999)` → `set_look_limits(80, 30)`; count ≤ 0 → C6(4), return; C6(1). **4** timer += 1; > 120 → C6(5); `has_passed(0.75)` → one-shot. **5** the same one-shot | the yaw truncated to `i32` for d3/d6 (§6.1 stop point) | – | – | – |
| C10 | `8080085C` (first update) | scale, count, flag 19 | scale := 0.375; jiggy 4 collected → count 0, C6(5); ending → count 0, C6(5), `kind_latch_2` := true | – | – | – | – |
| C11 | `808008F8` (fly message) | local velocity, state | `SHOT` → hit := `marker_position(hitter)`; `set_velocity_from_yaw(velocity, yaw_towards_point(hit, position), 25)` (`func_800EFCD8`); one-shot; `play_animation(3)`; collidable off; `send_to_marker(partner, SHOT, hitter)`; 1. Others 0 | – | – | – | – |
| C12 | `808009A0` (fly update) | visible, state, position, timer | `sensed_player_position()` y < 2000 → states 1, 2 → C18; `visible` := false. Else `visible` := true; Bovina := `actor_of_marker(partner)`; within 500 of her (`point_within(position, 500, her position)`) → `send_to_marker(partner, FLY_NEAR, 0)`. **1, 2** `replace_progress_flag(5, false)` → C3(Bovina, 0xF, 0x418, own); C16(Bovina); position += velocity; C18. **3** timer < y → C17, C18; else velocity y := 0, position += velocity, one-shot, `play_animation(4)`. **4** `has_passed(0.75)` → `start_fade_out_and_delete`. Then the shadow at (x, 2608, z), scale × 1.4 | – | – | – | – |
| C13 | `80800B9C` (fly first update) | position, timer, scale | node := `territory_node(group − 1, volume − 1)` (`func_800CC63C`); position := node's point; angle := `random_f32_in(0, 360)`, distance := `random_f32_in(radius × 0.3, radius)` (**two draws**); position += along angle, distance; timer := 2605; scale := 0.5 | – | – | – | – |
| C14 | `80800C58` (pick the next point) | volume key | target := position + (pitch, yaw) × 200 (`func_800EEC30`); target y < timer + 250 → false; i := `territory_point_at(target, group − 1, volume − 1)` (`func_800CC338`); ≠ −1 → volume := i + 1, true; else false | – | – | – | – |
| C15 | `80800D18` (aim at the point) | local target | target := node(group − 1, volume − 1)'s point | the keys read as one word (R-bit: through the two views) | – | – | – |
| C16 | `80800D60` (wander) | local, target pitch/yaw, rotation | **1** speed < 8 → + 1; C14 false → C15, `play_animation(2)`; `random_f32()` < 0.05 → target pitch := `random_f32_in(−25, 25)`; `random_f32()` < 0.05 → target yaw += `random_f32_in(−90, 90)` (**two draws, plus one per hit**). **2** C14 → `play_animation(1)`; speed > 6 → − 2; target yaw := `yaw_towards_point(position, target)`; target pitch := − `pitch_towards_point(…)`. Then not `facing_target(16)` → roll ± 1 towards ± 15 (by yaw < target yaw); else roll × 0.75. `bovina::shot_phase(Bovina)` = `SHOT` → speed 2, yaw += roll × 0.02, pitch 0; else not `pitch_facing_target(2)` → `turn_pitch_by(2)`; yaw += roll × 0.2. velocity := `rotate_x_then_y((0, 0, speed), pitch, yaw)` | K&R | – | – | – |
| C17 | `80801040` (fall) | local velocity, position | `func_80102EC8(actor, position)` false → velocity x, z := 0; position += velocity; velocity y −= 5; y < timer → y := timer; not `facing_target(6)` → `turn_yaw_by(4)` | – | – | – | – |
| C18 | `808010DC` (buzz) | – | `update_loop_sound(position, true, buzz)` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random:
C7 (one per fly), C13 (two), C16 (two per frame in state 1, plus one
per hit).

## 3. State (ids T)

T2 `BovinaState { fly_spawn_point: Vec3 }` in `Content::npc`: the ROM
vector C7 overwrites with each fly's spawn point (K6; initial value the
ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/bovina.rs`: T1 `BovinaData`, T2
(§3), T3 `flies::FlyLocal`, T4 `states` (WAITING 1, SWATS 3, THANKS 4,
CONTENT 5), T5 `flies::states` (CRUISING 1, TURNING 2, FALLING 3, DOWN
4), `BOVINA_SHOT` (owner 8), `messages::FLY_NEAR` (P1-01), `shot_phase`
(pub(crate)).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `80800000` | `frame_for_dialog` → F-S2 | merged | C2 | fixed |
| F2 | `808000B0` | `start_node_shot(…, speaker)` → F-S3(…, Some(speaker)) | merged | C3 | fixed |
| F3 | `80800138` | `end_shot` → F-S1 | merged | C4 | fixed |
| F4 | `80800180` | `say(dialog, options)` | ported | C5 | fixed |
| F5 | `808001CC` | `set_state` | ported | C6 | fixed |
| F6 | `80800228` | `on_message` | ported | C7 | fixed |
| F7 | `80800520` | `on_remove` | ported | C8 | fixed |
| F8 | `80800540` | `update` | ported | C9 | fixed |
| F9 | `8080085C` | `first_update` | ported | C10 | fixed |
| F10 | `chmayafarmer_entrypoint_0` | `bovina_info` | ported | C1 | fixed |
| F11 | `808008F8` | `flies::on_message` | ported | C11 | fixed |
| F12 | `808009A0` | `flies::update` | ported | C12 | fixed |
| F13 | `80800B9C` | `flies::first_update` | ported | C13 | fixed |
| F14 | `80800C58` | `flies::pick_next_point -> bool` | ported | C14 | fixed |
| F15 | `80800D18` | `flies::aim_at_point` | ported | C15 | fixed |
| F16 | `80800D60` | `flies::wander(bovina)` | ported | C16 | fixed |
| F17 | `80801040` | `flies::fall` | ported | C17 | fixed |
| F18 | `808010DC` | `flies::buzz` | ported | C18 | fixed |
| F19 | `chmayafarmer_entrypoint_1` | `flies::fly_info` | ported | C1 | fixed |

19 originals, 19 entries. F1..F3 read the phase from Bovina's
`kind_value` and write it back (K5); the flies call F2 on Bovina.

## 6. The cut

`bovina.rs` with the inline module `flies` (the mapping's two targets);
`BovinaData` and T2 in `Content::npc`. 560 lines of C.

## 7. Idioms

- The flies read Bovina's phase through `bovina::shot_phase` (one
  reader of another kind's bits, in the same file; no raw read).
- Flag 5 is a one-shot trigger between Bovina's dialog step (set) and
  the first fly that reads it (`replace_progress_flag(5, false)`).

## 8. Names (ids N)

N1 flags 0x4D (`MT_BOVINA_TALKED`, the save name "FTT_MT_Bovina"), 5
(`MT_BOVINA_SHOT_FLY`; kept, the author may rename: P2-22). N2 jiggy 4.
N3 the fly 0x2F8, voice 0x2A, track 0x10. N4 `bovina::messages::FLY_NEAR`
0x11 (a module constant of the defining module: the flies are Bovina's;
P1-01).

## 9. For the specification and the adapter

- C7's yaw and C9's yaw for the talk tests are float-to-int stop points.
- C12 reads Bovina through `partner` each frame; a fly whose Bovina is
  gone reads a stale marker in the C (O3 note: `expect`, the flies are
  spawned by her and leave with the map).

## 10. Considered and rejected

- A private copy of F-S3 for Bovina: F-S3's `speaker` (P1-04) covers
  it.
- The fly's keys as one raw word (C15): through `territory_group()` and
  `territory_volume()` (4a g3 views).

## 11. Open questions

- Q-5c3-7 (message ids): 0x11 `FLY_NEAR` per receiver.
  **Answered (2026-12-12, P1-01):** `bovina::messages::FLY_NEAR`, a
  module constant (`skivvy.md` §11).
- Provisional names (§0.6): `func_800EFCD8`, `func_800CC63C`,
  `func_800CC338`, `func_800CD08C`, `func_80102EC8`, `func_80102D4C`,
  `func_80102B6C`, `func_800C07F4`.

## 12. Checks

- [x] 19 functions, 19 entries
- [x] random draws named (C7, C13, C16)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/bovina.rs`); `cargo check` passes
