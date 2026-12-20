# Plan 5a-4 U2: `interactables::fire_torch` (from `ch/fire/gen.c`, decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

## 1. Summary

Three families of six kinds each, one per torch: the **torch** (0x1AA to
0x1B4 even) burns for (variant − 50) seconds once a fire egg hits it,
flickers, flares, smokes, plays its fire loop and morphs its flame; its
scratch flag (0 to 5) says it burns, and the first lighting of the game
starts a camera shot (flag 0x678). The **light** (0x1AB to 0x1B5 odd)
takes the nearest map light, saves its colour and fades it with the
torch's flag. The **mesh glow** (0x2A7 to 0x2AC) fades two map mesh
groups with the flag. 34 functions: 18 descriptor getters (R-param: one
builder per family) and 16 hooks and helpers.

## 2. Contract (ids C…)

Random draws: C3 (one to three `next_unit`, in the C's order, each
behind the one before only where the C's `&&` says so), C8 (two
`next_float_in`, one `chance`), C9 (`chance(0.7)`), C13, C18 (one
`next_float_in` each).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Argument domain |
|---|---|---|---|---|---|---|
| C1 | `func_80800000` | flame frame | `PRE_DRAW`: the model's texture slot, standard pre-draw, the frame (slot 0: none); `SHOT`: C7 with the argument's marker | none | – | other messages: 0 |
| C2 | `chfiregen_entrypoint_0`, `chfiregen_entrypoint_1`, `chfiregen_entrypoint_2`, `chfiregen_entrypoint_3`, `chfiregen_entrypoint_4`, `chfiregen_entrypoint_5` (the torch getters; C10 holds the other twelve) | – | – | none | – | – |
| C3 | `func_808000EC` | `TorchState`, lifecycle bit 19, flame frame, timer, ids bits 8..0, state, `target_yaw` (the loop's pitch), +0x5F, rotation (pitch := 1.0 on a flare; roll), `target_pitch` (read) | `unclamped_delta`; `physics::deflect::keep_out_of_cylinder(world, &position, 80, 0, 75, KeepOutMask(10))` (`sudeflect_entrypoint_1`; the mask is `EGGS | PLAYERS`); the flicker; `remap_clamped` → frame; timer step; counter + 1; by state (§7); the roll update; the morph when weight > 0.02 | **the frame's float→int (finite, 0..4.49)**; **`(s32) target_pitch`** (the torch stores −1.0 only) | the 9-bit counter wraps (as the field); the frame's low four bits | states 1, 2, 3; flare draws |
| C4, C5 | `func_80800824`, `func_80800890` | r actor id | – | none | 0 / −1 for other ids | the six torch ids |
| C6 | `func_808008F4` | – | `store_progress_flag(torch flag, lit)`; lit and 0x678 clear: F5, `store_progress_flag(0x678, true)`, `CameraWorld::main_enter_pod_with_node_camera(Some(marker), None, row, PodFlags(0x10)) -> bool` (`capod_entrypoint_13`) | none | – | the sixth torch: no shot |
| C7 | `func_80800978` | `TorchState::hits`, ids bits 8..0, timer | the attacker's marker kind; `MusicWorld::start_track_at(14, …)` (`func_800FC63C`) | **`(s32) hits` three times (0 to 3)** | the timer from the variant as an integer, then float | the marker kind 0x26D and others; hits 0, 1, 2, 3 |
| C8 | `func_80800A78` | scale, `target_pitch` := −1.0, lifecycle bit 20 (`kind_latch` (provisional, D-W5-8)) := 0, words 3 and 0, bit 19 (`kind_latch_2`), timer, state | two `next_float_in`, `chance(0.5)`, `progress_flag(torch flag)` | none | the state's six bits := 2 directly | flag set and not |
| C9 | `func_80800B4C` | – | `ActivityFlags::drawn_this_frame` (activity bit 12); `bt_render` model points `get(bone 4)` (`func_800DBEFC`); emitter, asset by `chance(0.7)`, script, spawn | none | – | count 1 and 3 |
| C10 | `chfiregen_entrypoint_6`, `chfiregen_entrypoint_7`, `chfiregen_entrypoint_8`, `chfiregen_entrypoint_9`, `chfiregen_entrypoint_10`, `chfiregen_entrypoint_11`, `chfiregen_entrypoint_12`, `chfiregen_entrypoint_13`, `chfiregen_entrypoint_14`, `chfiregen_entrypoint_15`, `chfiregen_entrypoint_16`, `chfiregen_entrypoint_17` (light getters 6 to 11, glow getters 12 to 17) | – | – | none | – | – |
| C11 | `func_80800C44` | `GlowState`, state, rotation roll, `target_pitch` | `frame_delta`; `progress_flag(flag index)`; level step; `LightServices::set_light_colour` | **three float→int of colour × level; `(s32) target_pitch`** | – | the level 0 to 1 |
| C12 | `func_80800E54` | base colour | `float_to_int`, `LightServices::set_light_colour` | **the conversions (finite colour)** | – | light −1.0: nothing |
| C13 | `func_80800EB8` | word 3, `target_pitch` (the index as a float value), ids bits 8..0, base colour | `next_float_in`; `nearest_map_light` (`func_800C9128`: on main only `bt_render::lighting::map_lights::nearest_light -> Option<LightId>`, no `LightServices` method yet); `LightServices::light_position`(!); `LightServices::light_colour` (`func_800C8900`, black for a free light); `int_to_float`; black | none | the index converted int→float | Q-5a4-8: no map light |
| C14–C17 | `func_8080105C`, `func_808010B4`, `func_8080110C`, `func_808012F8` | `GlowState`, state, roll | `world::mesh_fx::registry` `find_controller(group)` (`idworld_entrypoint_3`, `-> Option<MapEffectIndex>`); `MeshFx::start_fade(from, to, 5.0, true)` (`func_800EDDDC`) | none | – | **ids other than 0x2AA, 0x2AB: the group id is an undefined stack word** (asm checked, Q-5a4-6) |
| C18 | `func_80801300` | word 3, ids bits 8..0 | `next_float_in`; both controllers, each faded to word 6's level (0) | none | – | the six glow ids |

C13: the light's position goes into the local block and is then
overwritten by the colour (`light_position` then `int_to_float` into the
same words: the position is dead, kept as a call).

## 3. State

- Torch local block: `TorchState` (T3, the eight words named by use;
  words 1, 2, 4 untouched).
- Light and glow local block: `GlowState` (T4).
- Actor fields (L1): `timer` (burn time), `target_yaw` (the loop's
  pitch), `target_pitch` (−1.0 for the torch; the light's map-light index
  as a float value: Q-5-4 (a) covers integers in floats by word; here the
  C converts the value, so the field stays an `f32` read with `as`),
  `rotation` pitch and roll (the roll caches the last level), `scale`,
  +0x5F (the loop source, 4a g1's field), ids bits 8..0 (`kind_value`, K0c:
  the torch's frame counter; the light's and glow's flag index),
  lifecycle bits 19 (the flicker's direction, Q-5a4-7; the view
  `LifecycleFlags::kind_latch_2` (PS-1; provisional, D-W5-8)) and 20 (cleared; PS-1's
  `kind_latch`), presentation bits 23..20 (`kind_index`: the flame
  frame; not on main, W-3), activity bit 12
  (`ActivityFlags::drawn_this_frame`), the variant (the burn time + 50), the
  state (bits 15..10, written directly).
- ROM: `FireTorchData` (T1).

## 4. Types (ids T…)

- **T1** `FireTorchData` [fixed K6]. **T2** `Torch(u8)` [fixed O2: the
  six indices; the id tables are code constants]. **T3** `TorchState`,
  **T4** `GlowState` [fixed]. **T5** `states` [fixed]: written with a
  raw setter of the state number (`TerritoryFlags::set_kind_state`, on
  main), not `start_animation`.

## 5. Functions (ids F…)

Declarations: `workers/p5/g5a4/src/fire_torch.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `torch_on_message` | hook | C1 | fixed |
| F2 | `chfiregen_entrypoint_0`, `chfiregen_entrypoint_1`, `chfiregen_entrypoint_2`, `chfiregen_entrypoint_3`, `chfiregen_entrypoint_4`, `chfiregen_entrypoint_5` | `torch_info(Torch)` + six aliased getters | builder (R-param), merged | C2 | fixed |
| F3 | `func_808000EC` | `torch_update` | hook | C3 | fixed |
| F4, F5 | `func_80800824`, `func_80800890` | `torch_of`, `first_light_shot -> Option<i32>` | fn | C4, C5 | fixed |
| F6 | `func_808008F4` | `store_torch_flag(…, lit: bool)` | fn | C6 | fixed |
| F7 | `func_80800978` | `on_shot(…, attacker: MarkerId)` | fn | C7 | fixed |
| F8 | `func_80800A78` | `torch_first_update` | hook | C8 | fixed |
| F9 | `func_80800B4C` | `emit_smoke(…, count)` | fn | C9 | fixed |
| F10 | `chfiregen_entrypoint_6`, `chfiregen_entrypoint_7`, `chfiregen_entrypoint_8`, `chfiregen_entrypoint_9`, `chfiregen_entrypoint_10`, `chfiregen_entrypoint_11` | `light_info(Torch)` + six getters | builder, merged | C10 | fixed |
| F11–F13 | `func_80800C44`, `func_80800E54`, `func_80800EB8` | `light_update`, `light_on_remove`, `light_first_update` | hooks | C11–C13 | fixed |
| F14 | `chfiregen_entrypoint_12`, `chfiregen_entrypoint_13`, `chfiregen_entrypoint_14`, `chfiregen_entrypoint_15`, `chfiregen_entrypoint_16`, `chfiregen_entrypoint_17` | `glow_info(Torch)` + six getters | builder, merged | C10 | fixed |
| F15 | `func_8080105C`, `func_808010B4` | `glow_controller(…, second: bool)` | fn, merged (two copies that differ in two ids) | C14 | preferred (Q-5a4-6) |
| F16–F18 | `func_8080110C`, `func_808012F8`, `func_80801300` | `glow_update`, `glow_on_remove` (empty), `glow_first_update` | hooks | C16–C18 | fixed |

34 planned: 18 getters merged into three builders (each getter kept as
an aliased one-line function, K2), F15 merges two; none deferred or
dropped. O6: none. O7: C3's helpers in the C's order.

## 6. The cut

One file (about 420 lines). The three families share `Torch` and the
level step (C11 and C16 are the same step on `GlowState::level`:
`step_level(state, flag_set) -> bool` (changed), a private helper both
use, fixed).

## 7. Idioms

- **The torch's states (C3):** 2 (burning): level and morph up, pitch up
  to 1.0 and at least 0.6, the loop sound (start when +0x5F is 0, pitch,
  continue), out of time → stop the loop, flag cleared, state 1; a 0.5 %
  draw → state 3 with pitch := 1.0, flag cleared, the flare animation;
  an 8 % draw with the animation past 0.1 → smoke 3 and the flare sound;
  a 25 % draw → smoke 1. 1 (out): level and morph down, a lit timer →
  flag set, state 2; the flare timer (the animation's) climbs to 4, then
  smoke and sound, the loop stops. 3: down, a 3 % draw, the loop's pitch
  − 0.2, then state 2 and the flag set again.
- **Dead code kept:** the torch's roll update tests `target_pitch`
  against −1 and the torch only stores −1.0: never runs (a test, no
  panic).
- The state number is written directly (six bits, no animation start):
  `set_kind_state` (4a group 2's setter).
- F2, F10, F14: R-param inside one module: the six descriptors of a
  family are equal but for the actor id (K2: one getter each, aliased).

## 8. Names (ids N…)

- **N1** `Torch::flag` returns `GameFlag(0..5)`: the scratch flags
  (`func_800DA3B8` stores them) — the light's and glow's ids bits 8..0
  hold the same index.
- **N2** private views: `flicker_falling` (lifecycle bit 19, Q-5a4-7;
  wraps `LifecycleFlags::kind_latch_2` (PS-1; provisional, D-W5-8), P1-17's
  `kind_latch_2`), `flame_frame` (`kind_index`, W-3, not on main),
  `kind_value` (K0c), `light_index`.
- **N3** `FIRE_EGG_MARKER` (0x26D, a marker kind of `MarkerPacked`),
  `FIRST_LIGHT_SEEN` (0x678) [fixed].

## 9. For the specification and the adapter

- Spec: burn time, relight bonus (1.5× inside 40 frames, the jingle),
  flare and smoke draws, the light's and glow's fades with the flags.
- Adapter: the three local blocks; `target_pitch` as −1.0 or the light
  index (a float value).
- **C14 [D]:** for the glow ids 0x2A7, 0x2A8, 0x2A9, 0x2AC the original
  passes an uninitialised stack word to `find_controller` (P1-10): the
  porter runs the placement walk of the ROM first (as Q-5a1-14). Not
  placed: a panic `"fire torch glow: no mesh group for this id"` with a
  DEVIATIONS row marked as a glitch candidate (P1-22). Placed: `None`
  (no mesh group) with a DEVIATIONS row.

## 10. Considered and rejected

- One `Fire` enum over the three families: their blocks and hooks share
  nothing but `Torch`.
- `light_index` as `Option<LightId>`: the C stores and tests the float
  value (`(s32)` conversions); the stop-point conversion stays visible.

## 11. Open questions

- **Q-5a4-6 (coordinator; DEVIATIONS).** Are the glow kinds 0x2A7, 0x2A8,
  0x2A9, 0x2AC placed on any map? If yes, the original's lookup reads a
  stack word (asm checked) and the effect depends on earlier calls.
  Options: (a) panic (Q-5a1-15 precedent); (b) `None` (no mesh group) with
  a DEVIATIONS row. Recommend (a) if never placed, else (b).
  **Answered (2026-12-12, P1-10):** as planned: the placement walk
  first; never placed → (a), a panic with a DEVIATIONS row marked as a
  glitch candidate; placed → (b) with a DEVIATIONS row (§9).
- **Q-5a4-7 (against 5-0 Q-5a1-5, the D1 bundle).** The torch decides on
  lifecycle bit 19 (the flicker's direction); D1 gives a neutral
  accessor only for bit 20. Recommend adding `kind_latch_2` (bit 19) to
  the bundle, wrapped in a private view.
  **Answered (2026-12-12, P1-17):** lifecycle bit 19 is `kind_latch_2`
  in 4a's flag table (stage F's words), each kind wrapping a private
  view (wave-4 change: work item W-3).
- **Q-5a4-8 (demand on 4b `bt_render::lighting::map_lights`).** What
  `func_800C9128` returns without a map light near: the light kind
  stores it and colours it unchecked.
  **Answered (2026-12-12, P2-26):** 4b reads what it returns without a
  light and names it in its block (P) (wave-4 change: work item W-8);
  `nearest_map_light -> Option<LightRef>` stands until then.

## 12. Checks

- [x] 34 functions; the shared helper of C11/C16 named.
- [x] Stop points: C3, C7, C11, C12 (all finite by domain; listed).
- [x] Assembly of `func_8080105C`, `func_808010B4` read (the stack slot).
- [x] No data values quoted (the descriptors' words are 5-0's form).
- [x] Compiled: `cargo check` of `workers/p5/g5a4` (`src/fire_torch.rs`), no errors.
- [ ] Not checked: whether 4b-4's F193 takes the colour as four floats
  (planned as the C passes them).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-1.
- **M7.** This unit adds `LightServices::nearest_light` (bt_render's `map_lights::nearest_light`, `None` for no light).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
