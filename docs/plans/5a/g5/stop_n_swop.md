# Plan: `collectibles::stop_n_swop::{ice_key, eggs, bk_cart}` (from `ch/icekey.c`, `ch/secreteggs.c`, `ch/bkcart.c`; decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.
The collection's steps use the N-15 helper of `pickups.md` (D1).

## 1. Summary

| Module | Kind (actor id) | What |
|---|---|---|
| `ice_key` | the ice key (0x513) | on `TOUCHED`: a particle burst, item `ICE_KEY`, a line, a jingle, deleted. In the vault door's sequence (5a-1) the key's block holds its offset from the door (Q-5a1-18: declared here) |
| `eggs` | the egg (0x517) | one kind, three eggs by the marker's model (pink 0x974, blue 0x975, yellow 0x976): sparkles of the egg's colour, idle sounds; pink and blue set their flag (0x3E5, 0x3E3) and a line on `TOUCHED`, all give `SECRET_EGGS`; the yellow egg hatches (flag 0x3E7, a message to 0x514) |
| `bk_cart` | the cart (0x51A) | holds the ice key or the blue or pink egg (variant 50..52); deleted when its item is had; introduces itself once (flag 0x342), runs from the player along its route, staggers when hit, and on `AFTER_LOOP` (0x3D, D-W5-25) drops its item through `ch/bounce` |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chicekey` (message hook) | r position, marker | `TOUCHED` → D1 [`Burst(row)` (`func_800BBCB8`: from the position to the position, 1.0, 0x14), `AddItem(ICE_KEY)`, `Talk(0x1550, 4, at the actor, 0x6F)`, `Track(0xE)`, `DeleteByMarker`], 1; else 0 | none | – | the burst's scale passes as float bits [D] |
| C2 | `chicekey_entrypoint_0`, `chsecreteggs_entrypoint_0`, `chbkcart_entrypoint_0` | – | – | – | – | unit tests (K2) |
| C3 | `func_80800000_chsecreteggs` (sparkle) | r the marker's model | `new_emitter(0x14)` (`func_800B53A4`), `emitter_preset(…, position, position, 1.0, row)` (`func_800BABB8`), sprite by model (0x974 → 0x9DF, 0x975 → 0x9E0, 0x976 → 0x9E2; others none) (`func_800BA3FC`), `emit(0x14)` (`func_800BA22C`) | none | – | – |
| C4 | `func_808000C0_chsecreteggs` (first update) | r +0x7A bit 5 (`hatches`) | `hatches`: `progress_flag(0x3E7)` → `delete_by_marker`; else `set_collidable(false)` | none | – | – |
| C5 | `func_80800118_chsecreteggs` (update) | r state, `hatches` | 1: footstep-like windows (5 and 3 marks) → `play_sound(id, position, limits)` (`func_800C4140`); `hatches` → `player_holding(marker)` (`_plsu_entrypoint_3`) ≠ -1 → `send_interrupt_from(player, 0x53, marker)` (`func_800F7BC8`). 2: mark 0.32 → sound; mark 0.4 → C3, `hatches` → `push_player(main_player, 9, position)` (`func_800F7700`); else at the animation's end: `hatches` and flag 0x3E7 clear → set it, `send_to_actor_id(0x514, 0x18, 1)`; `kit::fade::fade_out` (`subaddiefade_3`) | none | – | – |
| C6 | `func_80800328_chsecreteggs` (message hook) | r state, model | 0x18 (`DONE_WITH_EGG`, D-W5-26): state ≠ 2 → `play_animation(2)`; 1. `PRE_DRAW` (0x1F): `standard_pre_draw` (`func_801015D0`), the state's animation row id 0x1D4 → `set_part_selector(1, 1)`, 0x1D5 → (1, 2); 1. `TOUCHED`: model 0x974 → `SetFlag(0x3E5)`, line 0x1552; 0x975 → `SetFlag(0x3E3)`, line 0x1551; then D1 [`Talk(line, 4, at, 0x6F)` if any, `AddItem(SECRET_EGGS)`], C3, D1 [`Track(0xE)`, `DeleteByMarker`]; 1. Else 0 | none | – | the yellow egg gives the item without flag or line |
| C7 | `func_80800000_chbkcart` (first update) | r variant (+0x74 bits 15..7) | variant − 50: 0 → `item_count(ICE_KEY) ≠ 0` or flag 0x3E2; 1 → 0x3E3 or 0x3E4; 2 → 0x3E5 or 0x3E6: → `delete_by_marker`, return; `kit::route::start(actor, block 0, position)` (`_subaddierouteDll_entrypoint_3`); `play_animation(flag 0x342 ? 2 : 1)` | none | – | variants 50..52, others (no check) |
| C8 | `func_80800130_chbkcart` (update) | r/w +0x74 bit 30 (`introduced`), +0x78 bit 2 (`halted`), `target_yaw`, block +0x18 words 3 (speed), 4 (route node), 5 (top speed) | 1: `player_within(position, 600)` (`func_8010CA74`) and not introduced → `talk(0x154B, 0xF, at, 0x6F)`, introduced; `face_player` (`func_8010CEAC`); flag 0x342 → `play_animation(2)`. 2, not halted: `kit::route::at_node` → (the player sees it or is within 1000 squared) → target_yaw := yaw to the player − 180, else `kit::route::pick_next(…, node, 0x3F, 0.4, 0x14, 0x28)`; `kit::route::steer(yaw, target_yaw, 200, 0x4803)`; node := the route's; `kit::route::step(node, 0.15, 8, 200)`; top speed := 400 within 1500 of the player, else 150; speed := `approach(speed, top, dt × 300)`; `move_forward(row, speed)` (`func_801026CC`); `set_animation_speed(remap_by_table(progress, row, 6))` (`func_8010C3A8`, `func_800F3780`); a window → sound. 3: mark 0.58 → sound; end → `play_animation(2)`. 4: mark 0.58 → sound; end → `kit::fade::fade_out` | **the float-to-integer conversion of the node** (word 4 as a float) | the node and the route's halfword as a float | O9: written from a halfword, always in range |
| C9 | `func_808004DC_chbkcart` (message hook) | r halted, variant | `SHOT` (0x40, 4a group 3's; P1-03): not halted → `play_animation(4)`, `bounce::set_yaw(yaw to the player + 210)` (`chbounce_3`), the bounce's spawn (`chbounce_5(0x13, actor)`), and on **the spawned actor**: `queue_message(0)` (`func_80108B04`), `set_collidable(false)`, sound; 1. `STRUCK` (0x3F): not halted → `play_animation(3)`, sound; 1. `ACTIVATED`: `kit::route::reset` (`_1`); 1. `AFTER_LOOP` (0x3D, D-W5-25): bounce yaw + 150; variant 0: `bounce::spawn_at(0x14, position, 0x513)`, its pitch 90, scale 0.5; 1, 2: `bounce::spawn_at(0x12, position, 0x517)`, `set_model(item, 0x975 / 0x974, the marker's animation)`, `play_animation(item, 1)`; `set_collidable(item, true)`; 1. `DIALOG_ENDED` (0x2E): `set_progress_flag(0x342)`, `play_animation(2)`; 1. `DIALOG_AIM_YOURSELF` (0x52): `dialog_camera::focus(position)` (`gcdialogcamera_4`), `frame(row, scale's word)` (`_3`); 3. Else 0 | none | – | [D] 0x40 reuses the actor's variable for the spawned one; [A] `COLLECT` with another variant reads an unset item: variants 0..2 |

Exceptions: **O9:** C8. **O8:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the key's block at +0x18, words 4..6, written by the vault door (5a-1) | game state | `IceKey { offset_from_door: Vec3 }` (T1), replacing 5a-1's stand-in `KeyInLock` (Q-5a1-18); words 0..3, 7 not touched (`unused_0_3`, `unused_7`: L1) |
| the egg's +0x7A bit 5 | game state | `hatches` (R-view) [A: set on the yellow egg by its placement] |
| the cart's block at +0x18 words 3, 4, 5; block 0 (the route) | game state | `BkCart { speed: f32, node: f32, top_speed: f32 }` (T2; words 0..2, 6, 7 not touched: `unused_0_2`, `unused_6_7`, L1); the route is the kit's `Route` (R-other) |
| the cart's +0x74 bit 30, +0x78 bit 2 | game state | `introduced`, `halted` (R-view) |
| `D_808000A0_chicekey` (burst row); `D_80800490`.. `D_80800500_chsecreteggs` (animation table, emitter row, windows); `D_80800800`.. `D_80800870_chbkcart` (animation table, speed curve, window, movement row, camera row); the three descriptors | initialised data | `IceKeyData`, `EggsData`, `BkCartData` (T3..T5) |
| flags 0x342, 0x3E2..0x3E7 | game state in flags | `GameFlag` constants |

## 4. Types (ids T)

T1 `IceKey { offset_from_door: Vec3 }` (`impl KindState`); T2 `BkCart`;
T3 `IceKeyData { burst: ParticleScriptRef }`; T4 `EggsData { animations,
sparkle: ParticleScriptRef, idle_windows: ([f32; 5], [f32; 3]) }`; T5
`BkCartData { animations, speed_curve: [f32; 12], step_window: [f32; 3],
movement: [f32; 3], camera: [f32; 4] }`. `EggColour` (pink, blue,
yellow) from the marker's model.

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | the three getters | `ice_key_entry`/`_info`, `egg_entry`/`_info`, `bk_cart_entry`/`_info` | ported |
| F2 | C1 | `ice_key::on_message` | ported |
| F3 | C3..C6 | `eggs::sparkle(world, actor)`, hooks; `EggColour::of_model(model) -> Option<EggColour>` | ported |
| F4 | C7..C9 | `bk_cart` hooks; `drop_item(world, actor) -> ActorIndex` (the `AFTER_LOOP` branch, D-W5-25) | ported |

Bundle `StopNSwopWorld`: `ActorWorld + ContentWorld + CollectWorld +
ProgressWorld + PlayerWorld + PartyWorld + StateMachineWorld +
ParticleWorld + SoundWorld + AnimationWorld + CameraWorld (the dialog
camera) + BounceEnv + EngineWorld`. Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `KitAudioWorld` → `SoundWorld + AnimationWorld`; `RngWorld` →
`EngineWorld`; `PartyWorld` (`player_standing_on`, `_plsu_entrypoint_3`),
`StateMachineWorld` (`send_interrupt_from`) and `BounceEnv`
(`subsystems::physics::bounce`) added.
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit: the three are the Stop 'n' Swop items and the cart that
carries two of them (the cart spawns 0x513 and 0x517).

## 7. Idioms

The egg's colour as an enum from the model (three `match`es on the
model become one function). The cart's variant − 50 as `cart_item()`.

## 8. Names (ids N)

N1 messages (P1-03): 0x18 `Message::DONE_WITH_EGG` (added to the
catalogue by this unit under the wave-4 sender's name; `hatch.rs`'s
private constant uses it; was `HATCH`; provisional, D-W5-26), 0x3F `STRUCK` and 0x40 `SHOT` (4a group 3's;
was `HIT`, `HIT_HARD`), 0x52 `Message::DIALOG_AIM_YOURSELF` (on main; was `DIALOG_CAMERA`),
0x2E `Message::DIALOG_ENDED` (on main; 4d L2's name). N2 `bk_cart` for the cartridge
creature (its TU's name).

## 9. For the specification and the adapter

Adapter: the key's block words 4..6 (shared with 5a-1's vault door);
the cart's words 3..5 as floats; the bits as listed; the egg's model
from the marker.

## 10. Considered and rejected

R1 three egg kinds — rejected: one descriptor, the colour from the
placement's model. R2 `IceKey` left in 5a-1 — rejected by Q-5a1-18's
recommendation (the kind owns its block).

## 11. Open questions (ids Q)

- **Q-5a5-11 (to 5a-1, Q-5a1-18).** `IceKey { offset_from_door }` is
  declared here (T1); 5a-1's vault door writes it through
  `LocalsWorld::local_mut::<IceKey>(key)` and drops `KeyInLock`.
  Recommended: so.
  **Settled (2026-12-12, P3-09):** covered by W4 Q-5a1-18: 5a-5
  declares the ice key's state; 5a-1's `KeyInLock` is the stand-in.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C7 per variant and flag; C6 per colour; `EggColour::of_model`.
Fuzz: C8's states with random player positions.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- Messages corrected to main: 0x3F `STRUCK`, 0x40 `SHOT`, 0x52
  `DIALOG_AIM_YOURSELF`, 0x2E `DIALOG_ENDED`. 0x18: main's player
  sends 0x18 as the private `DONE_WITH_EGG` of
  `actors::player::states::kazooie::hatch`: the catalogue's
  `Message::DONE_WITH_EGG` (Q-PC5-7; provisional, D-W5-26). 0x3D:
  `Message::AFTER_LOOP` (Q-PC5-5; provisional, D-W5-25).
- Q-5a5-11's `LocalsWorld::local_mut::<IceKey>(key)` is K0's free
  `actors::framework::local::local_mut::<IceKey>(world, key)`.
- `unused_0_3`, `unused_7`, `unused_0_2`, `unused_6_7`: Q-PC5-6 (L1).
- The dialog camera: `subsystems::dialog::camera::set_shot_position`,
  `set_shot_scaled`; the bounce: `subsystems::physics::bounce::set_yaw`,
  `start_bounce` (`BounceEnv`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: `pickups`.
- **Q-PC5-7 (D-W5-26).** This unit adds `Message::DONE_WITH_EGG` (0x18) to the catalogue and points `kazooie::hatch`'s private constant at it.
- **Q-PC5-5 (D-W5-25).** 0x3D is `Message::AFTER_LOOP`.
- **Q-PC5-6.** Settled by L1: no `unused_*` fields.
- 5a-1's `ice_key_vault_door` waits for this unit's `IceKey`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
