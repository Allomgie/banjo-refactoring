# Plan: world::environments::grunty_industries::electromagnet (from ch/factory/magnet.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** §2 compared with the C and with main;
> rows C1, C4 to C15, C17 to C25 corrected where they misread a callee, a
> caller or an order. §2 and §5 name the originals in full. Main's item and
> the reach (rule 19a) of every callee: `tannoy.md` §0.4; where a row's
> word differs, §0.4 wins. The bundle is the narrow `ElectromagnetServices`.
> Record: `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

Group sections (conventions, messages, questions shared): `tannoy.md` §0, §11.

## 1. Summary

The Electromagnetic Chamber: the **magnet** (0x3F5) charges when the
washing-machine player comes near, pulls him in, discharges with sparks
and a swarm of particles, and can be switched off for 90 s by Mumbo's
spell from pad 0xA (flag 0x57E), or for good (0x1B8); the **plate**
(0x3F6) swings with the magnet's timer; the **spark** (0x50F) buzzes while
charged; the **field** (0x52F) runs a spark along a wire prop (0x511) to
the magnet. One module, four kinds, the timer's expiry hook. Shape: one
state machine with an `enter_state` (F4), the swarm and the lights as
helpers over data block 1, the Mumbo effect in data block 0 (4d L5).

## 2. Contract (ids C…)

"wd" = the magnet's local words (T1). Stop points: float-to-int
conversions only; no store of the function lies between two of them
unless the row says so.

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chfactorymagnet` first update | w wd4..6, block 1 | `props_with_id(0x299, 3)` and `props_with_id(0x3FC, 1)`; not exactly three of the first → `mark_marker_for_deletion`; the squared distances on x and z, sorted by exchanges, into wd4..6; 30× C13 | none | – | none | prop counts 0..3 | the three props as stub objects | the sort's order of equal distances [A: as the C's compare chain] |
| C2 | `func_80800224_chfactorymagnet` update | state, timer, wd0, wd1, wd7, `kind_value` | per state (T7); every frame: timer ≠ wd7 and `partner` → C8; C18; wd7 := timer | none | – | `kind_value` −1 in DISCHARGING (9-bit store; entered at 60, left at 0: the wrap is unreachable) | – | `partner` as a marker | – |
| C3 | `func_8080083C_chfactorymagnet` (C2, 2 calls) | – | `first_actor_with_id(0x3FC)`, `push_out_of_cylinder(main_player, target, 500, 0, 200)` (the port's order: top, bottom, radius) | none | – | none | – | – | [D] the find's `None` is not tested: a missing target is a crash in the C (port: panic) |
| C4 | `func_80800898_chfactorymagnet` set state (C2, C5: 15 calls) | timer, wd0, wd1, wd7, `kind_value`, prop flag, block 0 | by state (T7): sends to 0x50F (`SET_POWER` 0 / `DISMISS`), pod shots, flags 0x19E, 0xA06, 0x57E, `MUMBO_PAD_FREE` to 0x2B0 (pad 10), the effect's modes, `glowbo::queue_reward`, `free_magic_effect` + `set_draw_layer(0)`; last `start_animation(state)` | none | – | none | cases for 1, 2, 4, 5, 6, 8, 9, 11 to 15, 17; every state ends in `start_animation` | – | – |
| C5 | `func_80800B20_chfactorymagnet` message | state, timer, `partner`, the field's local (R-other, same module) | `MUMBO_SPELL` → C4(AWAITING_SPELL); `DIALOG_CHOICE` 0x1337 → 0x5A; `SHOT_END` 2 → `start_timer(0, 90, 90)`, `set_timer_expiry(0, (FACTORY_MAGNET, marker))`, `enable_timer`; `AFTER_LOOP` 0 → spawn the plate at the ROM point, partners both ways, spawn the spark at C16's second anchor; `AFTER_LOOP` 1 → spawn the field at C16's second anchor moved in a **random** direction by `scaled_model_radius`, write its **random** rotation, timer and duration; `ACTIVATED` → find the plate, loop handles 0, C17, plate none → `defer_message(0)` else partner := plate; 0xA06 set → C6, the effect's `fill`, `randomise`, DISABLED, and 0x1B8 set too → clear 0xA06; else 0x1B8 set → BROKEN; else IDLE; 1 | none | the dialog id is the argument's high half-word (the C's union) | none | messages as listed; others 0 | the union's halves | – |
| C6 | `func_80800E40_chfactorymagnet` (C4 at SPELL_RISING, C5 on `ACTIVATED`) | block 0 | `create_magic_effect(actor, 0, 40, spell_target(MumboPad(10)))`, reset, tint, scale 0.65, `set_draw_layer(2)`, `fade_with_distance(position, 2000, 4000)` | none | the pad's sprite as a half-word (sign-extended) | none | – | – | [D] returns the block, which C4 reads |
| C7 | `func_80800EF0_chfactorymagnet` draw | block 0; w position | position := the eased `lerp` between C16's two anchors; effect present → `apply_magic_tint`; **PULLING only** → C14; `set_standard_draw`; effect present → `draw_magic_effect` | none | – | none | effect or none | – | the draw writes the position (kept) |
| C8 | `func_80800FE8_chfactorymagnet` (C2) | wd3 byte, `target_yaw` top byte, timer, wd7, block 1 | two `update_source` calls (handles kept); per threshold that wd7 → timer crosses: a four-particle emitter across the plate (`add_emitter`, `run_particle_script`, `spawn_in_box`) and `play_one_shot`; no rumble | none | the handles as bytes | none | timer, wd7 in [0, 1] and outside | `target_yaw`'s other 24 bits kept (T26) | – |
| C9 | `func_808012E4_chfactorymagnet` (C2, 9 calls) | – | `main_player_has_transformation_in(0x40)`, `first_of_id(0x3FC)`'s **squared** distance to the player on x and z < `distance` | none | – | none | the thresholds (wd4..6) | – | as C3 [D] |
| C10 | `func_80801368_chfactorymagnet` (C2) | wd1, timer | timer towards wd1 by `count_down_to_limit` or `count_up_to_limit`; reached → a new **random** target in wd1 | none | – | none | – | – | – |
| C11 | `chfactorymagnet_entrypoint_0` (timer expiry) | flags | clear 0xA06; map ≠ 0x107 → clear 0x9DE; 0x1B8 clear → `announce`, `start_dialog_without_choice(0x1338, …)` (`subsystems::dialog`, `func_800C05B8`) | none | – | none | the two maps; the flag both ways | – | the hook's argument (the marker) is not read |
| C12 | `func_80801460_chfactorymagnet` (C2) | block 0 | `update_magic_sphere(effect, …)` between C16's anchors, the radius from `scaled_model_radius` | none | – | none | – | – | – |
| C13 | `func_80801508_chfactorymagnet` respawn (C1, C14) | block 1 particle i | **random**, in this order: a gate roll (`next_unit`; it may leave the particle resting), frame, size, lifetime (= time left), anchor, the near-player roll, then the point near the player or in the ROM box | none | – | none | i in 0..30 | – | – |
| C14 | `func_808016A4_chfactorymagnet` draw the swarm (C7) | block 1 (**writes**: the time left, respawns) | two sprite batches: `begin_batch`, per spark `step_timer`, alpha := `511 · t`, `draw_batched_billboard`, `end_batch`; per glow likewise; a particle that ran out loses its anchor and rests until the next draw, where one without an anchor → C13; the points from C15 | **conversion of the alpha** (t in [0, 1]: cannot stop) | – | none | – | – | the draw writes state (kept: the order of respawns is the random stream's) |
| C15 | `func_808019F4_chfactorymagnet` (C14, C19) | – | the anchors by the scale | none | – | none | – | – | – |
| C16 | `func_80801A9C_chfactorymagnet` (C5, C7, C12) | – | the ROM anchors, each output optional | none | – | none | – | – | – |
| C17 | `func_80801AE8_chfactorymagnet` (C5) | block 1 lights | two `allocate_light`, `set_light_flags`, `set_light_radii_pair` | none | – | none | – | – | – |
| C18 | `func_80801B74_chfactorymagnet` (C2) | block 1 lights | PULLING → **random** `set_light_channels`, `set_light_lit(1)`; else `set_light_lit(0)` | none | – | none | – | – | – |
| C19 | `func_80801CD8_chfactorymagnet` (C4, DISCHARGING from PULLING) | – | for each running particle of the swarm an emitter of its own at the particle (size, frame range, ROM script), the points from C15; **no sound** | none | – | none | – | – | – |
| C20 | `func_80801E84_chfactorymagnet` on remove | block 0 | block present → `free_magic_effect(0)` | none | – | none | – | – | – |
| C21 | `func_80801EBC_chfactorymagnet` plate update | rotation.x | 0xA06 set → `push_out_of_centred_box(main_player, …)` with `scaled_model_height`; rotation.x := `remap_cosine_eased` of the partner's timer | none | – | none | partner present [A: set by C5 before the first update] | – | – |
| C22 | `func_80801FB8_chfactorymagnet` spark update | state, timer, alpha, local bytes | STARTING / BUZZING / STOPPING: alpha := remap, visible; BUZZING: the constant rumble (`request_constant`, `func_80018820`); two `update_source` loops, `set_source_pitch` | **conversions of the alpha** (remap of the timer: cannot stop) | – | none | – | – | – |
| C23 | `func_808022D8_chfactorymagnet` spark message | state, visible | `PRE_DRAW` → `standard_pre_draw`, `set_render_mode`; `SET_POWER` → visible, STARTING, a rumble (`request`, `func_800187B4`); `DISMISS` (0x4F) → STOPPING, a rumble | none | – | none | – | – | – |
| C24 | `func_80802390_chfactorymagnet` field update | state, local, light | WAITING until the magnet (0x3F5) is in BROKEN; then particles between start and target, the light (also flickering by `FrameCounter::masked`), the loop sound; done → `free_light`, a **random** timer | none | – | none | – | – | – |
| C25 | `func_808025B4_chfactorymagnet` field message | local, rotation, alpha | `PRE_DRAW` → alpha (conversion), a **random** `set_part_selector`, the scale, `standard_pre_draw`; `ACTIVATED` → `props_with_id(0x511, 20)`, the one whose `NodeProp::radius` is the actor's `placement_value`: target, start, rotation, duration; none → `mark_for_deletion`, 0 | **conversion of the alpha** | the radius compared as an integer | none | variants of the placements | – | – |
| C26 | `func_8080281C_chfactorymagnet` field on remove | light | `free_light` | none | – | none | – | – | – |
| C27 | `chfactorymagnet_entrypoint_1`, `chfactorymagnet_entrypoint_2`, `chfactorymagnet_entrypoint_3`, `chfactorymagnet_entrypoint_4` | – | the four descriptors (getters) | – | – | – | – | – | – |

Exceptions: none of O6, O7, O9 (no `&mut` result; C14's state writes
in a draw are the original's order, O8 does not apply: no alias).

## 3. State

| Original | What | Rust |
|---|---|---|
| magnet local words 0..7 | game state | T1 `MagnetLocal` (R-local) |
| magnet `target_yaw`'s top byte | the hiss loop's handle | view F28 (T26, Q-5-4) |
| magnet data block 0 | the Mumbo effect | 4d L5 `MagicEffect` (R-object) |
| magnet data block 1 (0x350) | swarm and lights | T3 `MagnetSwarm` |
| `kind_value` (magnet) | the discharge countdown (frames) | the neutral view, an integer |
| spark local words 4, 5 (first bytes) | two loop handles | T4 `SparkLocal` |
| field local block | target, light, start, duration | T5 `FieldLocal` |
| initialised data | points, scripts, colours | T6 `ElectromagnetData` (K6) |

## 4. Types

Declarations in `src/environments/grunty_industries/electromagnet.rs`
(compiled):

```rust
pub struct MagnetLocal { pub pull_timer: f32, pub flicker_timer: f32, pub unused: f32,
    pub hum_loop: LoopHandle, pub thresholds: [f32; 3], pub previous_timer: f32 }
pub struct MagnetParticle { pub start: Vec3, pub time_left: f32, pub lifetime: f32,
    pub size: f32, pub anchor: Option<ParticleAnchor>, pub frame: u8 }
pub enum ParticleAnchor { Upper, Lower }                  // [O2] writers 1, 2; 0 is None [O4]
pub struct MagnetSwarm { pub particles: [MagnetParticle; 30], pub lights: [Option<LightId>; 2] }
pub struct SparkLocal { pub unused: [f32; 4], pub crackle_loop: LoopHandle, pub buzz_loop: LoopHandle }
pub struct FieldLocal { pub target: Vec3, pub light: Option<LightId>, pub start: Vec3, pub duration: f32 }
pub struct ElectromagnetData { /* ROM: plate point, field points, anchors, scripts, sounds, colours */ }
pub const FACTORY_MAGNET: TimerExpiry = TimerExpiry(6);
pub mod magnet_state { IDLE 1, CHARGING 2, HOLDING_OFF 3, PULLING 4, DISCHARGING 5, COOLING 6,
    AWAITING_SPELL 7, SPELL_RISING 8, SPELL_HELD 9, SPELL_SETTLING 11, DISABLED 12,
    SPELL_FADING 13, WINDING_DOWN 14, FLICKERING 15, RESTARTING 16, BROKEN 17 }
```

- T1 word 3: the handle is the word's first byte; the other bytes are not
  read (O10: not fields; the adapter writes the word from the byte and
  zeros). T4 likewise for words 4 and 5.
- T2: the two pad bytes are derived by the adapter (O10).
- `MagnetParticle::anchor`: 0, 1, 2 are all the writers store (C13 and
  C14's end) [O2, O4].
- T7 is the state table of C2 / C4 (in the module doc, not data).
- `ElectromagnetServices: ActorWorld` (rule 19): the callees of §2 that
  `tannoy.md` §0.4 marks S; the libraries marked L are supertraits.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorymagnet_entrypoint_1`, `chfactorymagnet_entrypoint_2`, `chfactorymagnet_entrypoint_3`, `chfactorymagnet_entrypoint_4` | `magnet_entry`/`_info`, `plate_…`, `spark_…`, `field_…` | pub (kind!) | C27 | fixed |
| F2 | `func_80800000_chfactorymagnet` | `magnet_first_update` | hook | C1 | fixed |
| F3 | `func_80800224_chfactorymagnet` | `magnet_update` | hook | C2 | fixed |
| F4 | `func_80800898_chfactorymagnet` | `fn enter_state(world, actor, state: AnimationIndex)` | private | C4 | fixed |
| F5 | `func_80800B20_chfactorymagnet` | `magnet_on_message` | message hook | C5 | fixed |
| F6 | `func_8080083C_chfactorymagnet` | `fn keep_player_off_target(world)` | private | C3 | preferred |
| F7 | `func_80800E40_chfactorymagnet` | `fn make_spell_effect(world, actor)` (no result: the caller takes the block, K5) | private | C6 | preferred |
| F8 | `func_80800EF0_chfactorymagnet` | `magnet_draw` | draw hook | C7 | fixed |
| F9 | `func_80800FE8_chfactorymagnet` | `fn charge_sounds_and_sparks(world, actor)` | private | C8 | preferred |
| F10 | `chfactorymagnet_entrypoint_0` | `pub fn magnet_timer_expired(world)` | pub (the expiry 6) | C11 | fixed |
| F11 | `func_808012E4_chfactorymagnet` | `fn washer_within(world, distance: f32) -> bool` | private | C9 | preferred |
| F12 | `func_80801368_chfactorymagnet` | `fn flicker_towards_random(world, actor)` | private | C10 | preferred |
| F13 | `func_80801460_chfactorymagnet` | `fn update_spell_sphere(world, actor, effect: &mut MagicEffect)` | private | C12 | preferred |
| F14 | `func_80801508_chfactorymagnet` | `fn respawn_particle(world, actor, swarm: &mut MagnetSwarm, index: usize)` | private | C13 | preferred |
| F15 | `func_808016A4_chfactorymagnet` | `fn draw_swarm(world, actor, list)` | private | C14 | preferred |
| F16 | `func_808019F4_chfactorymagnet` | `fn scaled_anchors(world, actor) -> (Vec3, Vec3)` | private | C15 | preferred [O6] |
| F17 | `func_80801A9C_chfactorymagnet` | `fn rom_anchors(world) -> (Vec3, Vec3)` (the callers take what they need) | private | C16 | preferred [O6] |
| F18 | `func_80801AE8_chfactorymagnet` | `fn make_lights(world, actor)` | private | C17 | preferred |
| F19 | `func_80801B74_chfactorymagnet` | `fn update_lights(world, actor)` | private | C18 | preferred |
| F20 | `func_80801CD8_chfactorymagnet` | `fn discharge_burst(world, actor)` | private | C19 | preferred |
| F21 | `func_80801E84_chfactorymagnet` | `magnet_on_remove` | hook | C20 | fixed |
| F22 | `func_80801EBC_chfactorymagnet` | `plate_update` | hook | C21 | fixed |
| F23 | `func_80801FB8_chfactorymagnet` | `spark_update` | hook | C22 | fixed |
| F24 | `func_808022D8_chfactorymagnet` | `spark_on_message` | message hook | C23 | fixed |
| F25 | `func_80802390_chfactorymagnet` | `field_update` | hook | C24 | fixed |
| F26 | `func_808025B4_chfactorymagnet` | `field_on_message` | message hook | C25 | fixed |
| F27 | `func_8080281C_chfactorymagnet` | `field_on_remove` | hook | C26 | fixed |
| F28 | – | `fn hiss_loop(world, actor) -> LoopHandle`, `fn set_hiss_loop(…)` | private views (T26) | C5, C8 | fixed (Q-5-4) |

30 functions: F1 (4), F2–F27 (26 entries). Services: the narrow
`ElectromagnetServices` (`tannoy.md` §0.4), with the supertraits
`MagicServices` and `MumboPadWorld` for the effect and the pad's target,
`GlowboServices` for the reward and `TannoyWorld` for the chime.

## 6. The cut

One file. C2 (155 lines) is cut by states: the arms call F4 and the
helpers; no helper beyond the C's own (each arm is short). C14 (two
loops over the swarm, sparks then glows) stays one function with two
loops over `particles[..20]` and `[20..]`, in that order.

## 7. Idioms

- C2's states SPELL_RISING to SPELL_FADING repeat "take the effect,
  sphere, update"; a closure-free helper `with_effect(world, actor, f)`
  (take block 0 out, run, store back) is the R-object form of 4d L5, used
  by every arm; main has it: `mumbo_magic::effect::with_magic_effect`.
- C5's union argument: the dialog id is the high half-word (two names).
- C13: the respawn draws in the order gate, frame, size, lifetime, anchor,
  near-player roll, then the point: the random stream's order (R-4.7).

## 8. Names

N1 `washer` (the transformation 0x40, 5a-4's word); N2 `swarm` (block 1's
particles); N3 `hiss_loop`, `hum_loop` (the two loops of C8; by their
scripts); N4 the states as T7. Glossary of the descriptors: magnet,
plate, spark, field (the mapping's words).

## 9. For the specification and the adapter

- Thresholds: C9's squared distance against each of wd4..6: specials at the
  three values ±1 ulp; C8's crossings: wd7 and timer at 0, 0.25, 0.5,
  0.75, 1 (the plate's scripts by quarter, as the C's compare chain).
- C12's DISABLED exit: `timer_display` 4, 5, 6 with the timer running
  and not.
- C2 DISCHARGING: `kind_value` 1 and 2 (the last frame).
- Random: C13, C10, C18, C24, C25, C5's field draw from the stream; fix the
  seed per case.
- Stubs: the kit's finds return stub objects (I17); the dialog calls log; the timer
  calls log the expiry number and the marker.

## 10. Considered and rejected

- **The swarm as `Vec`** (R-4.11): the block's size is fixed: an array.
- **`anchor` as `u8`**: three values, one "none" test [O2, O4].
- **A `MumboSpellTarget` trait shared with U3** (the mapping's note):
  the two kinds share only 4d L5's calls, not their order or states
  (copies that differ).

## 11. Open questions

Uses Q-5d1-1, Q-5d1-2 (`SET_POWER`), answered in `tannoy.md` §11
(P1-07, P1-03).

- **Q-PC5d1-2 (plan check).** 0x4F from the magnet to its spark (C4, C23).
  **Answered (provisional, D-W5-101, 2026-12-22):** `Message::DISMISS`, no
  module constant (replaces P1-03's `POWER_DOWN`; for the author).

## 12. Checks

- [x] 30 functions, each once; stop points (C14, C22, C25) and wraps (C2) filled.
- [x] No type duplicated (grep: `LoopHandle`, `LightId`, `MagicEffect`, `TimerExpiry` from the stand-ins).
- [x] Declarations compile.
- [ ] Not checked: the ROM tables' row counts (the porter counts them from the C's symbols).
