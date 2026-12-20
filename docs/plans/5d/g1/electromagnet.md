# Plan: world::environments::grunty_industries::electromagnet (from ch/factory/magnet.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
| C1 | `80800000` first update | w wd4..6, block 1, `partner` none | `props_with_id(0x299, 3)`, `first_prop_with_id_near_actor(0x3FC)`; none found → `mark_marker_for_deletion`; sort of three distances; 30× C14; C17 | none | – | none | prop counts 0..3 | the three props as stub objects | the sort's order of equal distances [A: as the C's compare chain] |
| C2 | `80800224` update | state, timer, wd0, wd1, wd7, `kind_value` | per state (T7); every frame: timer ≠ wd7 and `partner` → C8; C18; wd7 := timer | none | – | `kind_value` −1 in DISCHARGING (9-bit store; entered at 60, left at 0: the wrap is unreachable) | – | `partner` as a marker | – |
| C3 | `8080083C` (C2, 2 calls) | – | `first_actor_with_id(0x3FC)`, `push_out_of_cylinder(main, target, 500, 0, 200)` | none | – | none | – | – | [D] the find's `None` is not tested: a missing target is a crash in the C (port: panic) |
| C4 | `80800898` set state (C2, C5, C10: 15 calls) | timer, wd0, wd1, wd7, `kind_value`, prop flag, block 0 | by state (T7): sends to 0x50F (`SET_POWER` 0 / `POWER_DOWN`), pod shots, flags 0x19E, 0xA06, 0x57E, `MUMBO_PAD_FREE` to 0x2B0 (pad 10), the effect's modes, `queue_glowbo_reward`, `free_magic_effect` + `set_target_class(0)`; last `start_animation(state)` | none | – | none | cases for 1, 2, 4, 5, 6, 8, 9, 11 to 15, 17; every state ends in `start_animation` | – | – |
| C5 | `80800B20` message | state, timer, `partner`, the field's local (R-other, same module) | `MUMBO_SPELL` → C4(AWAITING_SPELL); `DIALOG_CHOICE` 0x1337 → 0x5A; `SHOT_END` 2 → `start_timer(0, 90, 90)`, `set_timer_expiry(0, (FACTORY_MAGNET, marker))`, `enable_timer`; `AFTER_LOOP` 0 → spawn the plate at the ROM point, partners both ways, spawn the spark at its scale; `AFTER_LOOP` 1 → spawn the field at a **random** point of two, write its rotation, timer and duration; `ACTIVATED` → find the plate, loop handles 0, C17, plate none → `defer_message(0)` else partner := plate; flags 0xA06 / 0x1B8 → DISABLED / BROKEN / IDLE | none | the dialog id is the argument's high half-word (the C's union) | none | messages as listed; others 0 | the union's halves | – |
| C6 | `80800E40` (C4 at SPELL_RISING) | block 0 | `create_magic_effect(actor, 0, 40, spell_target(MumboPad(10)))`, reset, tint, scale 0.65, `set_target_class(2)`, `fade_with_distance(position, 2000, 4000)` | none | the pad's sprite as a half-word (sign-extended) | none | – | – | [D] returns the block, which C4 reads |
| C7 | `80800EF0` draw | block 0 | `standard_draw`; effect present → tint, draw; C15 | none | – | none | effect or none | – | – |
| C8 | `80800FE8` (C2) | wd3 byte, `target_yaw` top byte, timer, wd7, block 1 | two `update_loop` calls (handles kept), threshold crossings of wd7 → timer: sparks across the plate (ROM scripts), `rumble` | none | the handles as bytes | none | timer, wd7 in [0, 1] and outside | `target_yaw`'s other 24 bits kept (T26) | – |
| C9 | `808012E4` (C2, 9 calls) | – | `main_player_has_transformation_in(0x40)`, `first_actor_with_id(0x3FC)`'s distance to the player < `distance` | none | – | none | the thresholds (wd4..6) | – | as C3 [D] |
| C10 | `80801368` (C2) | wd1, timer | `step_timer(wd1)` → **random** target, timer approaches it | none | – | none | – | – | – |
| C11 | `chfactorymagnet_entrypoint_0` (timer expiry) | flags | clear 0xA06; map ≠ 0x107 → clear 0x9DE; 0x1B8 clear → `announce`, `say(None, 0x1338, …)` | none | – | none | the two maps; the flag both ways | – | the hook's argument (the marker) is not read |
| C12 | `80801460` (C2) | block 0 | `update_magic_sphere(effect, …)` | none | – | none | – | – | – |
| C13 | `80801508` respawn (C1, C15) | block 1 particle i | **random**: frame, size, lifetime = time left, anchor; near the player or in the ROM box | none | – | none | i in 0..30 | – | – |
| C14 | `808016A4` draw the swarm (C7) | block 1 (**writes**: the time left, respawns) | per spark: `step_timer`, alpha := `511 · t`, `draw_sprite`; per glow likewise | **conversion of the alpha** (t in [0, 1]: cannot stop) | – | none | – | – | the draw writes state (kept: the order of respawns is the random stream's) |
| C15 | `808019F4` (C14) | – | the anchors by the scale | none | – | none | – | – | – |
| C16 | `80801A9C` (C8, C13) | – | the ROM anchors, each output optional | none | – | none | – | – | – |
| C17 | `80801AE8` (C5) | block 1 lights | two `new_light`, layer, radii, colours (ROM) | none | – | none | – | – | – |
| C18 | `80801B74` (C2) | block 1 lights | PULLING → **random** colours, enable; else disable | none | – | none | – | – | – |
| C19 | `80801CD8` (C4, DISCHARGING from PULLING) | – | particle burst (ROM script), sound | none | – | none | – | – | – |
| C20 | `80801E84` on remove | block 0 | block present → `free_magic_effect(0)` | none | – | none | – | – | – |
| C21 | `80801EBC` plate update | rotation.x | 0xA06 → `push_out_of_volume`; rotation.x := remap of the partner's timer | none | – | none | partner present [A: set by C5 before the first update] | – | – |
| C22 | `80801FB8` spark update | state, timer, alpha, local bytes | STARTING / BUZZING / STOPPING: alpha := remap, `rumble`, the two loops, pitch | **conversions of the alpha** (remap of the timer: cannot stop) | – | none | – | – | – |
| C23 | `808022D8` spark message | state, visible | `PRE_DRAW` → pre-draw; `SET_POWER` → visible, STARTING; `POWER_DOWN` → STOPPING | none | – | none | – | – | – |
| C24 | `80802390` field update | state, local, light | WAITING until the magnet (0x3F5) is in BROKEN; then particles between start and target, the light | none | – | none | – | – | – |
| C25 | `808025B4` field message | local, rotation, alpha | `PRE_DRAW` → alpha (conversion), pre-draw; `ACTIVATED` → `props_with_id(0x511)` the one whose variant is the actor's: target, start, rotation, duration; none → `mark_for_deletion`, 0 | **conversion of the alpha** | the variant compared as it is | none | variants of the placements | – | – |
| C26 | `8080281C` field on remove | light | `free_light` | none | – | none | – | – | – |
| C27 | `chfactorymagnet_entrypoint_1` to `_4` | – | the four descriptors (getters) | – | – | – | – | – | – |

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
pub struct MagnetSwarm { pub particles: [MagnetParticle; 30], pub lights: [Option<LightRef>; 2] }
pub struct SparkLocal { pub unused: [f32; 4], pub crackle_loop: LoopHandle, pub buzz_loop: LoopHandle }
pub struct FieldLocal { pub target: Vec3, pub light: Option<LightRef>, pub start: Vec3, pub duration: f32 }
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
- `ElectromagnetWorld` (K3 bundle): the services of §5's table.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorymagnet_entrypoint_1`..`_4` | `magnet_entry`/`_info`, `plate_…`, `spark_…`, `field_…` | pub (kind!) | C27 | fixed |
| F2 | `80800000` | `magnet_first_update` | hook | C1 | fixed |
| F3 | `80800224` | `magnet_update` | hook | C2 | fixed |
| F4 | `80800898` | `fn enter_state(world, actor, state: AnimationIndex)` | private | C4 | fixed |
| F5 | `80800B20` | `magnet_on_message` | message hook | C5 | fixed |
| F6 | `8080083C` | `fn keep_player_off_target(world)` | private | C3 | preferred |
| F7 | `80800E40` | `fn make_spell_effect(world, actor)` (no result: the caller takes the block, K5) | private | C6 | preferred |
| F8 | `80800EF0` | `magnet_draw` | draw hook | C7 | fixed |
| F9 | `80800FE8` | `fn charge_sounds_and_sparks(world, actor)` | private | C8 | preferred |
| F10 | `chfactorymagnet_entrypoint_0` | `pub fn magnet_timer_expired(world)` | pub (the expiry 6) | C11 | fixed |
| F11 | `808012E4` | `fn washer_within(world, distance: f32) -> bool` | private | C9 | preferred |
| F12 | `80801368` | `fn flicker_towards_random(world, actor)` | private | C10 | preferred |
| F13 | `80801460` | `fn update_spell_sphere(world, actor, effect: &mut MagicEffect)` | private | C12 | preferred |
| F14 | `80801508` | `fn respawn_particle(world, actor, swarm: &mut MagnetSwarm, index: usize)` | private | C13 | preferred |
| F15 | `808016A4` | `fn draw_swarm(world, actor, list)` | private | C14 | preferred |
| F16 | `808019F4` | `fn scaled_anchors(world, actor) -> (Vec3, Vec3)` | private | C15 | preferred [O6] |
| F17 | `80801A9C` | `fn rom_anchors(world) -> (Vec3, Vec3)` (the callers take what they need) | private | C16 | preferred [O6] |
| F18 | `80801AE8` | `fn make_lights(world, actor)` | private | C17 | preferred |
| F19 | `80801B74` | `fn update_lights(world, actor)` | private | C18 | preferred |
| F20 | `80801CD8` | `fn discharge_burst(world, actor)` | private | C19 | preferred |
| F21 | `80801E84` | `magnet_on_remove` | hook | C20 | fixed |
| F22 | `80801EBC` | `plate_update` | hook | C21 | fixed |
| F23 | `80801FB8` | `spark_update` | hook | C22 | fixed |
| F24 | `808022D8` | `spark_on_message` | message hook | C23 | fixed |
| F25 | `80802390` | `field_update` | hook | C24 | fixed |
| F26 | `808025B4` | `field_on_message` | message hook | C25 | fixed |
| F27 | `8080281C` | `field_on_remove` | hook | C26 | fixed |
| F28 | – | `fn hiss_loop(world, actor) -> LoopHandle`, `fn set_hiss_loop(…)` | private views (T26) | C5, C8 | fixed (Q-5-4) |

30 functions: F1 (4), F2–F27 (26 entries). Services: kit, framework,
`PlayerWorld` (4c: `main_player_has_transformation_in`,
`push_out_of_cylinder`, `move_to`, `push_out_of_volume` DEMAND),
`TimersWorld` (4b), `MumboMagicWorld` (4d L5), `MumboPadWorld`,
`GlowboWorld`, `LightingWorld` (+ `free_light`, layer, enable),
`SoundWorld` and the audio kit, `TalkWorld::say`, `tannoy::announce`.

## 6. The cut

One file. C2 (155 lines) is cut by states: the arms call F4 and the
helpers; no helper beyond the C's own (each arm is short). C14 (two
loops over the swarm, sparks then glows) stays one function with two
loops over `particles[..20]` and `[20..]`, in that order.

## 7. Idioms

- C2's states SPELL_RISING to SPELL_FADING repeat "take the effect,
  sphere, update"; a closure-free helper `with_effect(world, actor, f)`
  (take block 0 out, run, store back) is the R-object form of 4d L5, used
  by every arm.
- C5's union argument: the dialog id is the high half-word (two names).
- C13: the respawn draws in the order frame, size, lifetime, anchor, then
  the point: the random stream's order (R-4.7).

## 8. Names

N1 `washer` (the transformation 0x40, 5a-4's word); N2 `swarm` (block 1's
particles); N3 `hiss_loop`, `hum_loop` (the two loops of C8; by their
scripts); N4 the states as T7. Glossary of the descriptors: magnet,
plate, spark, field (the mapping's words).

## 9. For the specification and the adapter

- Thresholds: C9's distance against each of wd4..6: specials at the
  three values ±1 ulp; C8's crossings: wd7 and timer at 0, 0.25, 0.5,
  0.75, 1 (the plate's scripts by quarter, as the C's compare chain).
- C12's DISABLED exit: `timer_display` 4, 5, 6 with the timer running
  and not.
- C2 DISCHARGING: `kind_value` 1 and 2 (the last frame).
- Random: C13, C10, C18, C5's field point draw from the stream; fix the
  seed per case.
- Stubs: the kit's finds return stub objects (I17); `say` logs; the timer
  calls log the expiry number and the marker.

## 10. Considered and rejected

- **The swarm as `Vec`** (R-4.11): the block's size is fixed: an array.
- **`anchor` as `u8`**: three values, one "none" test [O2, O4].
- **A `MumboSpellTarget` trait shared with U3** (the mapping's note):
  the two kinds share only 4d L5's calls, not their order or states
  (copies that differ).

## 11. Open questions

None of its own; uses Q-5d1-1, Q-5d1-2 (`SET_POWER`, `POWER_DOWN`),
answered in `tannoy.md` §11 (P1-07, P1-03).

## 12. Checks

- [x] 30 functions, each once; stop points (C14, C22, C25) and wraps (C2) filled.
- [x] No type duplicated (grep: `LoopHandle`, `LightRef`, `MagicEffect`, `TimerExpiry` from the stand-ins).
- [x] Declarations compile.
- [ ] Not checked: the ROM tables' row counts (the porter counts them from the C's symbols).
