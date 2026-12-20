# Plan: `world::environments::witchyworld::bouncy_castle` (from `ch/bouncycastle.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

The Crazy Castle's bouncy castle (0x34C) inflates in a cutscene step,
sets its flag, rebuilds its collision mesh from the inflated model a few
frames later and, after its shot, spawns the jump pad (0x210) at a marked
prop. Its draw restores a model word and poses the model by its own
pre-draw hook. Three more kinds: the **jiggy spawner** (0x351) gives one
of two jiggies on two cutscenes and switches a sound region with the
flag; the two **form gates** (0x3C7, 0x3C8) hide a map part for one
transformation. 16 functions.

## 2. Contract (ids C)

Castle: data block 0 T1 `CastleBlock` (the model word at 0, the jump
pad's `FoundProp` at +4). The rebuild countdown is presentation bits
23..20 (5c-5 §0.3's `kind_presentation_field`, D3 of 5c-5). Views: the
state number; activity bit 12 (`frame_flag`, drawn this frame); territory
bit 24 (stage F's `alternates`), territory bit 21 and behaviour bit 22
(L1, D4 below); the animation slot
halfword +0x8C (4a g1's, read by `AnimationControllers::of_actor`).
Jiggy spawner: the timer (+0x58); local word 4 (+0x28) the sound region.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chbouncycastle_entrypoint_0` to `_3` | – | – | – | – | descriptors: castle (animation table, update C5, `follow_path`, draw C4, first update C7, spawn hook, message C6); spawner (C11, `follow_path`, standard draw, C10, spawn hook, C12); the two gates (`do_nothing`, `follow_path`, `draw_nothing_with_model`, C13, spawn hook, C14) | – | registry rows | – |
| C2 | `chbouncycastle_entrypoint_4` (the castle's pre-draw hook) | block word 0; the cached model's word +0x28; frame flag | model := `model_of(marker)`; `set_model_hold(true)` (`func_80103D48`); word 0 := the model's word; slot ≠ 0 and (state 2 or countdown ≠ 0) → `evaluate(of_actor(model))`, `set_bone_matrix_variant(current_pose)`; else the model's word := 0. Countdown ≠ 1 and (territory bit 24 or 21) → `set_vertex_block(vertices_for(actor, model))`. `set_render_mode(1)`; `set_model_hold(false)` (`func_80103D70`); frame flag := true | none | the model word as `i32` (a word of the model asset, 4a g1) | none | the slot, countdown, bits | – | – |
| C3 | `80800148` (`rebuild_collision`) | – | old := `groups_of(instance)` (K&R: the actor in the argument register); present → `free_mesh_groups(old)` (`_glidmake_entrypoint_4`, D5); `rebind_mesh_fx(actor, build(the marker's model id, 0))` | none | K&R; the marker's halfword +0x14 (D3 of `star_spinner.md`) | none | old present or not | – | – |
| C4 | `80800198` (castle: draw) | block word 0; countdown | `set_pre_draw_hook(C2, actor)`; model `draw(at the actor, scale, prepare_model_override(marker))`; frame flag → the cached model's word +0x28 := word 0; countdown ≠ 0 → −1, reaching 0 → C3 | none | the list parameter not read (passed on in registers) [D] | none | countdown 0, 1, more | – | – |
| C5 | `80800254` (castle: update) | state; countdown; behaviour bit 22 | state `INFLATING`: C9; `is_stopped` → `play_animation(INFLATED)`, set `CASTLE_INFLATED`, countdown 3; state re-read. State `INFLATING` or countdown ≠ 0 → bit 22 := 1, else 0 | none | K&R call of C9 without the actor [D: the actor stays in the register] | none | states | – | – |
| C6 | `80800308` (castle: message hook) | block | `SHOT_END`: argument 1 → `main_release_pod(false)`, `main_enter_pod_with_node_camera(own marker, None, 0xA, 0x2910)`, `defer_message(actor, JUMP_PAD as argument)`, 4; else 3. `MAP_LOADED` (0x49, P1-02): argument 0x20 → `play_animation(INFLATING)`, `set_timer(start time)`, countdown 0, `main_enter_pod_with_node_camera(…, 1, 0x2830)`, 1; else 0. `AFTER_LOOP`: pad := `spawn_at_point(JUMP_PAD, pad position, pad yaw as i32)` (look the castle up again, K5); pad's variant := the selector (9 bits); `appear_effect(pad, 0x22, 1, 1.0)`, 1. Others 0 | **O9**: `(i32)` of the pad's yaw (a prop's yaw: finite, inside the domain) | the spawn's fourth argument (the caller's actor slot) is 4a g2's re-lookup | none | messages; arguments | – | – |
| C7 | `8080045C` (castle: first update) | block; countdown | `props_of_id(0x154)`'s first into the block (position, selector, yaw, scale); flag clear → `play_animation(DEFLATED)`, `set_timer(start time)`; set → `queue_spawn(JUMP_PAD, position, yaw, selector)` (4a g2 C13; the yaw passed as its bits: the queue keeps words), `play_animation(INFLATED)`. Countdown 3; map ≠ `CRAZY_CASTLE` → `clear_prop_flag` | none | the two literal start times differ in the last digit (two `f32` literals, both kept) | none | flag; map | – | – |
| C8 | (none) | – | – | – | – | – | – | – | – |
| C9 | `8080051C` (`play_inflate_sounds`) | – | for the four times of the row: `has_passed(time)` → pitch := `remap_clamped(i, 0, 3, 0.3, 0.5)`; sound := `new_one_shot(actor, position)`; `set_pitch_curve(sound, 0.15, 0.25, pitch, pitch + 0.12)`; `run_script(sound, position, inflate)` | none | the row's times passed as words (the callee reads floats: one view, `f32`); the handle truncated to `u8` | none | – | – | – |
| C10 | `80800670` (spawner: first update) | local word 4 | region := `region_group_at(position, 0x64, 1)` into word 4; ≠ −1 → `set_region_group_enabled(region, progress_flag(CASTLE_INFLATED))` | none | the actor as a word array | none | −1 and others | – | – |
| C11 | `808006C4` (spawner: update) | timer | state `FIRST_JIGGY`: `step_timer` expired → `spawn_collectible(CollectibleRef(0x19, 1), None, 1, None)`, `start_animation(IDLE)`; `SECOND_JIGGY`: the same with 0x15 | none | declared `int` without a return [D] | none | states; timer band | – | – |
| C12 | `80800774` (spawner: message hook) | timer | `MAP_LOADED` (0x49, P1-02): `cutscene_runs(0x22)` → pod (0xF, 0x2910), `start_animation(FIRST_JIGGY)`, timer 0.15, 1; `cutscene_runs(0x21)` → pod (0xC, 0x2910), `SECOND_JIGGY`, timer 0.15, 1. Else 0 | none | the argument is not read | none | – | – | – |
| C13 | `80800828` (gates: first update) | – | nothing | none | – | none | – | – | – |
| C14 | `80800830` (gates: message hook) | lifecycle bit 16 | `ACTIVATED`: (form, part) := gate row of the kind; `transformation()` of the main player's sense = form → `set_map_part(part, 0)`, `clear_prop_flag`, `set_visible(false)`; else `set_map_part(part, 1)`; 1. Others 0 | none | the C passes the part to the getter (not read) [D]; the kind told apart by its actor id | none | the two ids | – | – |

O6/O7: none. O9: C6 (the yaw's conversion, outside the domain).

## 3. State (ids T)

ROM: `BouncyCastleData { animations, inflate_times: [f32; 4], inflate:
SoundScriptRef }`, the gate rows `GateRow { kind: ActorId, form:
TransformationId, part: i32 }` (code literals, a `const` table). No
content state.

## 4. Types (ids T)

```rust
/// T1. The castle's data block 0 (R-block, 0x1C bytes).
pub struct CastleBlock { pub model_word: i32, pub jump_pad: FoundProp }
pub mod castle::states { /* DEFLATED 1, INFLATING 2, INFLATED 3 */ }
pub mod jiggy_spawner::states { /* IDLE 1, FIRST_JIGGY 2, SECOND_JIGGY 3 */ }
/// T2. The spawner's local block: word 4 the sound region (`i32`, −1 none).
pub struct SpawnerLocal { pub unread_18: [u32; 4], pub region: i32, pub unread_2c: [u32; 3] }
```

`FoundProp` is 4a g3's (`kit::marker`).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chbouncycastle_entrypoint_0` | `castle_info` | kind | C1 | fixed |
| F2 | `_1` | `jiggy_spawner_info` | kind | C1 | fixed |
| F3 | `_2`, `_3` | `first_gate_info`, `second_gate_info` | kind | C1 | fixed |
| F4 | `chbouncycastle_entrypoint_4` | `castle_pre_draw` | pre-draw hook | C2 | fixed |
| F5 | `80800148` | `rebuild_collision` | private | C3 | preferred |
| F6 | `80800198` | `castle_draw` | draw hook | C4 | fixed |
| F7 | `80800254` | `castle_update` | hook | C5 | fixed |
| F8 | `80800308` | `castle_on_message` | hook | C6 | fixed |
| F9 | `8080045C` | `castle_first_update` | hook | C7 | fixed |
| F10 | `8080051C` | `play_inflate_sounds` | private | C9 | preferred |
| F11 | `80800670` | `spawner_first_update` | hook | C10 | fixed |
| F12 | `808006C4` | `spawner_update` | hook | C11 | fixed |
| F13 | `80800774` | `spawner_on_message` | hook | C12 | fixed |
| F14 | `80800828` | `gate_first_update` | hook | C13 | fixed |
| F15 | `80800830` | `gate_on_message` | hook | C14 | fixed |

16 originals, 15 items (F3 holds two). Bundle `BouncyCastleWorld`: 4a g1
(model, animation, draw), 4a g2 (spawn, defer), 4a g3 (marker kit,
player sense), 4b scene and regions, 4d L1, L2, L5 (appear), L6 mesh
groups, 5a-5 collectibles.

**Demand:** D4 the territory bits 24, 21 and behaviour bit 22: 4a's
neutral accessors, one per bit (P1-17's rule; bit 24 is in its list as
`alternates`), wrapped by the kind as private views (Q-5d2-6; wave-4
change: work item W-3). D5 `_glidmake_entrypoint_4` (free a
mesh group set) has no plan row: owner 4d L6, which names it (Q-5d2-6,
APPLY_ROUND2 D6; wave-4 change: work item W-4); the working name
`free_mesh_groups` until then.

## 6. The cut

One file `bouncy_castle.rs`; the gates' table as a `const` slice.

## 7. Idioms

- C2 is the model's pre-draw callback registered from the draw: the port
  passes it as a hook value (4a g1 `set_pre_draw_hook`).
- C6: after `spawn_at_point` the castle is looked up again (the C passes
  its own slot for the spawn to update).

## 8. Names (ids N)

N1 flag `CASTLE_INFLATED` 0xB2. N2: `JUMP_PAD` 0x210 (5a-2's kind),
`PAD_PROP` 0x154, `JIGGY_SPAWNER` 0x351, `FIRST_GATE` 0x3C7,
`SECOND_GATE` 0x3C8; map `CRAZY_CASTLE` 0xE1; cutscene steps 0x20, 0x21,
0x22 by use.

## 9. For the specification and the adapter

- C2, C4: the countdown 0, 1, 2, 3 and the bits; the slot 0.
- C11: the timer band.

## 10. Considered and rejected

- The block's yaw as an `i32` (the first update's view): the record is
  4a g3's `FoundProp` (yaw `f32`); the queue takes its bits.

## 11. Open questions

- **Q-5d2-6** (4a g1/g2, 4d L6): D4 and D5, and the group's other
  named-view demands: D6 (`cable_spark.md`: lifecycle bits 24, 29, the
  actor word +0x14), D8 (`saucer_delivery.md`: behaviour bit 30), D9
  (`stone_pillars.md`: the marker's id, bits 31..22 of marker word
  +0x24). Recommendation: named views of 4a's flag words (L1); L6 names
  the free function.
  **Answered (2026-12-12, P1-17):** the views as recommended: one neutral
  accessor per bit or field in 4a's flag table, each kind wrapping a
  private view (D4, D6, D8, D9). D5 (the free function) is not in P1-17:
  decided in round 2 (2026-12-13, APPLY_ROUND2 D6): L6 names the free
  function (wave-4 change: work item W-4); `free_mesh_groups` until then.

## 12. Checks

- [x] 16 functions; stop point C6 (outside the domain)
- [x] raw values named; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/bouncy_castle.rs`; compiled (group report)
