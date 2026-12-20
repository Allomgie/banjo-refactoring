# Plan: `collectibles::glowbo` (from `ch/glowbo.c`; decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.
The collection's steps use the N-15 helper of `pickups.md` (D1).

## 1. Summary

| Kind (actor id) | What |
|---|---|
| the Glowbo (0x21B) | normal, or the Mega Glowbo when placed at scale 2. Wanders its route with a pulsing red light, flees the player near, twinkles; or circles in place when not on a route. On `TOUCHED`: sparkle; the Mega: a line, flag 0x56, item `MEGA_GLOWBOS`; the normal: first-time dialog, category 3, item `GLOWBOS`; a sound; it fades its light and is deleted |
| the paid Glowbo (0x29F), the paid Mega Glowbo (0x523) | spawned by Humba and Mumbo when the player pays (the core maps them to `GLOWBOS` and `MEGA_GLOWBOS`): waits for its host's signal, flies in an arc to the host's point, sinks and fades, deleted |
| the reward Glowbo (0x2A0) | hops out 400 away from the player in an arc, lands, sways, and fades when the player is away or an animation event comes; deleted by message 0x4D (`Message::FELL_OUT`) |
| entry points 4, 5, 6 | spawn the reward Glowbo at a fixed point (Humba's deferred call) or at the player; **`queue_glowbo_reward`** (ep 6) pushes the second as a deferred call: 12 caller TUs in wave 5 and 4d T2 (P2-169) |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chglowbo` (pulse) | r/w block 0 `pulse`, `pulse_rising`; r `light` | ±0.02 between 0.6 and 1 (turning at the bounds); `set_light_colour(light, row × pulse as whole numbers)` (`func_800C8E84`) | none | the colour's float-to-integer conversions (0..255) | – |
| C2 | `func_8080013C_chglowbo` (first update) | w +0x74 bits 29 (`mega`), 17, scale, `timer`, inline words 3, 4..6, +0x64 bit 19, block 0 `section` | mega := scale == 2; mega: bit 17, scale 0.75, else 0.4; mega and `progress_flag(0x56)` → `mark_for_deletion`, return; not on a route (`kit::is_on_route`, `subaddieDll_1`) → timer 0, `start_animation(0xA)`, home := position; else timer := the speed row's entry (mega: 0, else the index); speed := 100; maps 0x1A7..0x1A9 → bit 19, `section := kit::sect::section_of` (`subaddiesect_1`); `kit::route::start(actor, block 1, position)` | none | – | [A] the index 0..17 (the row's length) |
| C3 | `func_808002F4_chglowbo` (update of 0x21B) | r/w as C2, yaw, `target_yaw`, position, block 0 `node`, `sound_cooldown`, `top_speed` | not bit 19 or `kit::sect::visible(section, 0xB)`: on screen and `random_chance(0.05)` → `twinkle(random point ±30, 25..55, ±30, RED)` (`_fxtwinkle_entrypoint_1`); target := `player_position` (`func_8010D254`). State 2: at a node (`kit::route::at_node`): the player targetable (`func_80090128`) and (sees it or within 800) → target_yaw := yaw to the player − 180; else `kit::route::pick_next(…, node, 0x3F, 0.4, 0x14, 0x28)`; `kit::route::steer(yaw, target_yaw, 75, 0x4803)`; node; `kit::route::step(node, 0.15, 8, 200)`; top speed := timer within 800 of the player, else 100; speed := `approach(speed, top, dt × 250)`; `move_forward(row, speed)` (`func_801026CC`); `set_animation_speed(remap_by_table(progress, row, 3))`; light: at +150, C1; cooldown ≤ 0 and `random_chance(0.1)` and within 1500 → 4, quick sound; else −= dt; quick sounds at marks 0.3, 0.8 (`subaddieaudioquick_3`). State 0xA: position := home, `move_along_yaw(position, yaw − 90, variant)` (`func_800EF1B8`), yaw += dt × 100 × the animation speed; light, C1; sounds at the marks. State 1: light → `free_light`; `mark_for_deletion` | none | – | random draws through the seed; the circle's radius is the variant |
| C4 | `func_80800880_chglowbo` (message hook of 0x21B) | w block 0 `index`, `light`, `pulse`, `pulse_rising` | `ACTIVATED`: `kit::route::reset`, `set_collidable(progress_flag(0x64E))`. `TOUCHED`: D1 [`Sparkle(6)`, then mega: `Talk(0xD03, 0, at, 0)`, `SetFlag(0x56)`, `AddItem(MEGA_GLOWBOS)`; else `FirstTimeDialog(0x2A, 0)`, `MarkCollected(GLOWBOS)`, `AddItem(GLOWBOS)`; `QuickSound(row)`]; `start_animation(1)`; light → radii (0, 0), colour 0. `COLLECTIBLE_NUMBER`: index. `COLLECTIBLE_LIGHT`: `new_light`, radii (100, 750), rising, 0.5. Reply 1; else 0 | none | – | – |
| C5 | `func_80800A48_chglowbo` (first update of the paid kinds) | w mega, scale, speed, block 0 light, pulse | map 0x157 (Wumba's wigwam) → mega, 0.75; else 0.25; speed 100; `new_light`, radii (100, 750); pulse 0.5, rising | none | – | – |
| C6 | `func_80800B10_chglowbo` (update of the paid kinds) | r/w state, `target_yaw`, inline words 0..7, ids bits 8..0 (a frame count), pitch, alpha, position | `emit_preset(position, none, 1.0, 1, row)`; 4: +0x74 bit 30 → state 3. 3: target_yaw := `yaw_to(position, target)` (`func_800F1DF4`); vertical speed := `distance(position, target)` / 25; gravity −80; C12; vertical speed := 50; count 0; `play_sound_at(0.25, 0x4DE, 1.0, 0x4650, position, 500, 2500)` (`func_800C9C70`); state 5. 5: C12; above the target or rising → vertical speed += gravity × dt, `velocity_along_yaw(target_yaw, speed)` (`func_800EFCD8`), position += velocity, count += 1; else bit 19 → state 1, else target.y −= 75, state 6; pitch += 18; C1. 6: light colour 0; alpha −= 15 while ≥ 15; above the target → y −= 6; else state 7 ([D] the same test twice). 7: state 1. 1: `free_light`, `mark_for_deletion` | none | – | [D] the velocity's y and the vertical speed share word 5 |
| C7 | `func_80800E28_chglowbo` (first update of 0x2A0) | w mega, scale, yaw, target, gravity, vertical speed | as C5's mega and scale; yaw := `player_yaw` (`func_80090010`) + `random_in(−110, 110)`; target := position + 400 along the yaw (`func_800EEB9C`, `func_800EF04C`); target.y := the player's y + 20; gravity −80; vertical speed 30; `play_sound_at(0.25, 0x4DE, 0.5, …)` | none | – | – |
| C8 | `func_80800F64_chglowbo` (update of 0x2A0) | r/w as C7, `timer`, pitch | 8: C12; pitch += 18; above or rising → vertical speed += gravity × dt, `move_along_yaw(position, yaw, speed)`, y += vertical speed; landed → quick sound, y := target.y, speed 100, `normalize_degrees(pitch)`, timer 6, state 9. 9: pitch += (360 − pitch) × 0.1; `animation_events(actor, mask) & 0x24` (`func_8010B990`) → `kit::fade::fade_out`; `!player_present_within(position, 300)` (`func_8010CAC0`) → `fade_out` | none | – | – |
| C9 | `func_80801118_chglowbo` (draw of 0x2A0) | – | `set_env_colour(0x80, 0x80, 0x80, kit::fade::alpha(actor))` (`func_800DF5D8`, `subaddiefade_0`), the standard draw | none | – | display list |
| C10 | `func_8080115C_chglowbo` (message hook of 0x2A0) | – | `Message::FELL_OUT` (0x4D) → `Framework::mark_marker_for_deletion` (`func_800FFA88`), 1; else 0 | none | – | – |
| C11 | `chglowbo_entrypoint_0`, `chglowbo_entrypoint_1`, `chglowbo_entrypoint_2`, `chglowbo_entrypoint_3` | – | – | – | – | unit tests (K2) |
| C12 | `func_80801258_chglowbo` (the arc's speed) | r position, target, vertical speed, gravity; w speed | count the steps of the arc from the position until below the target and not rising (vertical speed += gravity × dt each); speed := `distance(position, target)` / steps, 0 when no step | **the loop** ends while dt > 0 and gravity < 0 | – | O8: dt 0 with a rising start would not end [A: dt is never 0 in an update] |
| C13 | `chglowbo_entrypoint_4` | – | `spawn(0x2A0, the fixed point row, random_in(0, 359))` (`func_80108474`) | none | the yaw to a whole number | Humba's deferred call (`humba.c`) |
| C14 | `chglowbo_entrypoint_5` | – | `player_position_of(1)` (`func_8008FE94`), `spawn(0x2A0, it, random_in(0, 359) as whole)` | none | as C13 | – |
| C15 | `chglowbo_entrypoint_6` (`queue_glowbo_reward`) | – | `push_deferred(C14)` (`_chbaddiesetup_entrypoint_0`, 4a g2's `DeferredWorld`) | none | – | 12 caller TUs, in wave 5 (5a-2, 5c-1, 5c-2, 5c-4, 5d-1, 5d-2, 5d-4) and 4d T2 |

Exceptions: **O8:** C12. **O9:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| block 0 (`glowboStruct`: index, light, pulse, sound cooldown, top speed, node (u16), pulse rising (u8), section (u8)) | game state | `Glowbo { index: i32, light: Option<LightId>, pulse: f32, sound_cooldown: f32, top_speed: f32, node: u16, pulse_rising: bool, section: u8 }` (T1) |
| block 1 | the route | the kit's `Route` (R-other) |
| inline block +0x18 (`GlowboActorData`): target (words 0..2), speed (3), home or velocity (4..6; word 5 also the vertical speed), gravity (7) | game state | `GlowboMotion { target: Vec3, speed: f32, motion: Vec3, gravity: f32 }` (T2), accessors `home()`, `vertical_speed()` |
| +0x74 bits 29 (`mega`), 30 (`released`, set by the host), 17; +0x64 bit 19 (`in_section` / `ends_at_host`) | game state | 4a views (R-view) |
| ids bits 8..0 in C6 | game state | the frame count (4a's `ActorIds` low bits) |
| `D_808013B0` (speed curve), `D_808013C8` (animation table), `D_80801420`..`54` (sound rows), `D_80801460` (light colour), `D_8080146C` (speeds per index), `D_808014B4` (movement row), `D_80801508` (emitter row), `D_80801618` (the fixed point), four descriptors | initialised data | `GlowboData` (T3) |
| flags 0x56, 0x64E | game state in flags | `GameFlag` constants |

## 4. Types (ids T)

T1 `Glowbo`, T2 `GlowboMotion`, T3 `GlowboData { speed_curve, animations,
sounds: [SoundRowRef; 5], light_colour: [u32; 3], speeds: [f32; 18],
movement: [f32; 3], trail: ParticleScriptRef, reward_point: Vec3 }`.

The R-up trait (5-0 §5.2, P2-169), declared in `bt_game_core::collectibles`
beside `CollectiblesWorld` (4d T2 is core and calls it):

```rust
pub trait GlowboWorld {
    /// `_chglowbo_entrypoint_6`: queue the reward Glowbo's spawn at the
    /// player for the deferred calls of this frame.
    fn queue_glowbo_reward(&mut self);
}
```

`bt_game` implements it with C15's free function.

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | ep0..ep3 | `glowbo_entry`/`_info`, `paid_glowbo_entry`/`_info`, `paid_mega_glowbo_entry`/`_info`, `reward_glowbo_entry`/`_info` | ported |
| F2 | C1..C10, C12 | hooks; `pulse(world, actor)`, `arc_speed(motion: &GlowboMotion, position: &Vec3, dt: f32) -> f32` (pure, C12; the caller stores the speed: O6) | ported |
| F3 | C13 | `spawn_reward_at_point<W: GlowboKindWorld>(world: &mut W)` (a `DeferredHook<W>`) | ported |
| F4 | C14 | `spawn_reward_at_player<W: GlowboKindWorld>(world: &mut W)` (a `DeferredHook<W>`) | ported |
| F5 | C15 | `queue_reward<W: GlowboKindWorld>(world: &mut W)`; `GlowboWorld::queue_glowbo_reward(&mut self)` (fixed: 5-0, 4d T2) | ported |
| F6 | – (NEW, P2-17) | `pub fn release_to_host<W: GlowboKindWorld>(world: &mut W, glowbo: ActorIndex, point: &Vec3)`: the host's writes of a paid Glowbo: `GlowboMotion::target` := point, the `released` bit (+0x74 bit 30) and `ends_at_host` (+0x64 bit 19), in the order of the hosts' C (Mumbo, Humba: 5c-1 D10) | NEW; fixed (P2-17) |

`GlowboKindWorld`: K3 bundle (`ActorWorld + ContentWorld + CollectWorld +
ProgressWorld + PlayerWorld + LightServices + ParticleWorld + SoundWorld +
AnimationWorld + DeferredWorld + SessionWorld + EngineWorld`). Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `LightingWorld` → `LightServices` (`subsystems::effects::lights`, the point
lights); `KitAudioWorld` → `SoundWorld + AnimationWorld` (the bounds of
`kit::audio::play_one_shot` and `play_one_shot_at`); `RngWorld` →
`EngineWorld` (`rng_mut`, `frame_time`).
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit: the four kinds share the pulse, the arc and the tables.

## 7. Idioms

C12 is pure over the motion block (the frame delta passed in). The
paid kinds' two descriptors share hooks (as `pickups`).

## 8. Names (ids N)

N1 `paid_glowbo`, `paid_mega_glowbo` (the core's item mapping names
them), `reward_glowbo`. N2 message 0x4D: main's catalogue constant `Message::FELL_OUT` (plan check
2026-12-19; was the module constant `glowbo::messages::DISMISS`, P1-03:
the catalogue has 0x4D, and its only senders are the fall step of
`core2/1EE4270.c` and `ch/bounce`). N3 `queue_glowbo_reward` (5-0).

## 9. For the specification and the adapter

Adapter: block 0 (T1, with the two bytes after the node); the inline
block (T2); the bits; ep 6's deferred entry as the address of ep 5.

## 10. Considered and rejected

R1 `GlowboWorld` in the content crate — rejected: 4d T2 (core) calls it
(R-up places the trait where the caller can see it). R2 one kind for
the paid and the reward Glowbo — rejected: different hooks.

## 11. Open questions (ids Q)

- **Q-5a5-12 (to 4d T2 and the coordinator, P2-169).** `GlowboWorld`
  is declared in `bt_game_core::collectibles` (the caller 4d T2 is core;
  R-up), `fn queue_glowbo_reward(&mut self)` without result; the content
  callers call `glowbo::queue_reward(world)` directly. Recommended: so.
  **Answered (2026-12-12, P2-31):** as planned: `GlowboWorld` in
  `bt_game_core::collectibles` (wave-4 change: work item W-15).

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C12 for targets above, level and below; C1 at the bounds;
C4's two branches; C15 pushes one deferred call. Fuzz: C3's states.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- 0x4D is main's `Message::FELL_OUT` (N2, C10 corrected).
- `GlowboWorld::queue_glowbo_reward`: main's callers already have their
  own up-calls, `HealServices::queue_glowbo_reward()`
  (`actors::transformations::mumbo::spells::heal`) and
  `StatueServices::glowbo_appears()` (`_chglowbo_entrypoint_6`, the
  Golden Goliath statue); bt_game's impls call `glowbo::queue_reward`.
  Whether `GlowboWorld` is still needed: Q-PC5-4.
- `kit::is_on_route` → `kit::util::assign_territory_here`; the route's
  calls → `kit::route` by entry point (group table).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: `pickups`.
- **Q-PC5-4 (D-W5-24).** No `GlowboWorld`: F5's core trait is dropped; `bt_game`'s impls of the two 4d up-calls call `queue_reward`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
