# Plan: world::environments::grunty_industries::{wall_crushers, conveyor_belt} (from ch/factory/empspell.c, ch/factory/trashbelt.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group sections: `tannoy.md` §0, §11 (Q-5d1-1 to Q-5d1-4).

## 1. Summary

**Wall crushers' EMP controller** (0x3EE, `empspell.c`): runs the
corridor's belt (15 drawn segments, the player pushed along it) and
Mumbo's EMP spell from pad 0xB: the column effect, the player lit, the
two wall crushers (5a-2's kind 0x3BA) slowed and stopped, lightning bolts
for 45 s (timer expiry 7), then everything restored. **Trash belt**
(`trashbelt.c`): a belt that carries the player along x, 7 drawn
segments. Both belts hold one vertex instance per segment and answer the
same three messages with the same code but one literal: F-B1
`BeltSegments<N>` (R-param). The belts' motion differs (axis, box,
storage, speed source): copies that differ (REVIEW §5).

## 2. Contract (ids C…)

Stop points: float-to-int conversions; none of these functions has one
in its own code (checked: no cast, no float stored into an integer),
except as rows say.

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `80800000` EMP update | state, timer, block 0 (effect), block 1, the crushers' `blend` and states (through 5a-2's `crusher_blend`, `set_crusher_blend`, `set_crusher_state`, P2-16), flags | C3 first; then per state (§7): AWAITING_SPELL on 0x9DE → C15, fade in, pod shot, set 0xA05, 0x57F, `MUMBO_PAD_FREE` (pad 11) to 0x2B0; the effect states (C8, C13, held, progress); CRUSHERS_STOPPING: blend := 1 on both, both to 5 when the first is in 3; DISCHARGING: blend := 1 − progress on both; its end: `announce`, `say(0x1339)`, set 0x9DF, `queue_glowbo_reward`, C10; POWERED_DOWN until 0xA05 clear or `timer_display(0)` < 2; SPELL_FADING's end: 0x329 clear → C9(1, 1); C12, C14; RESTORING: `free_magic_effect`, crushers to state 1 with timer 1.2, `set_kit_paused(false)`, clear 0x9DE | none | – | none | states 1..11; the crushers found by the kit's cursor (first, next) | the two crushers as objects of the case | [D] the second crusher is not tested for none (a crash in the C; port: panic) |
| C2 | `80800630` EMP message | state, local words 5, 6, lifecycle bit 20, block 1, `unk5F` (the loop byte) | `DIALOG_ENDED` 0x1339 → C5; `DIALOG_CHOICE` 0x1339 → 0x2D, **falls into** `SHOT_END`; `SHOT_END` 0xA → C5, 3; `MUMBO_SPELL` → AWAITING_SPELL; `ACTIVATED` → `store_progress_flag(0x9DE, 0xA06 or 0xA05)`, loop byte 0, 0xA05 → POWERED_DOWN; `RESOURCES_ACQUIRED` / `RESOURCES_RELEASED` / `PRE_DRAW` → F-B1 (bias −1); `CRUSHER_CAUGHT` → speed 0, stopped; `CRUSHER_RELEASED` → not stopped | none | the dialog id is the argument's high half-word | none | as listed; others 0 | – | the fall-through kept as a shared arm (§7) |
| C3 | `80800A08` belt (C1) | local words 3..6, lifecycle bit 19 (the direction) | speed approaches ±2 (not when stopped); phase += speed · dt, wrapped by subtracting / adding one segment; player in the z box and stable → `place`; `update_loop`, pitch | none | – | the phase wraps by one subtraction per frame (a float, no integer wrap) | speeds ±2, phase at 0 and one segment ± ulp | – | – |
| C4 | `80800C7C` EMP draw | block 1's `selected` | the player in the box → 15 segments: `selected` := i, model draw (PRE_DRAW reaches C2); the effect's tint and draw; POWERED_DOWN → the 3 bolts' models | none | – | none | – | – | – |
| C5 | `80801038` (C2, 2 calls) | lifecycle bit 20 (`kind_latch`) | first call: set the latch; second: `start_timer(0, 45, 45)`, `set_timer_expiry(0, (FACTORY_EMP_SPELL, marker))`, `enable_timer(0, true)` | none | – | none | latch set or clear | – | – |
| C6 | `chfactoryempspell_entrypoint_0` (timer expiry) | flags | 0x329 clear → `announce`, `say(None, 0x133A)`; map ≠ 0x10B → clear 0x9DE; clear 0xA05 | none | – | none | both maps; the flag both ways | – | the hook's argument is not read |
| C7 | `80801130` columns (C1) | block 0 | the camera's side → 4 `update_magic_column` calls with the side's rows; `update_magic_effect` | none | – | none | – | – | [D] the first parameter is the actor, reused as the side (two names, §7) |
| C8 | `808012C0` corner sparks (C1) | – | `viewer_position` → side; 4× C8a | none | – | none | the chances as the callers' literals | – | – |
| C8a | – (the four blocks of C8) | – | one **random** roll; < first chance → particles (ROM corner, script 1); < second → offset (+100, −30, ±50) and script 2 | none | – | none | – | – | – |
| C9 | `808016AC` start bolts (C1) | block 1 bolts | per bolt: **random** period = countdown, flipped; a light (layer, radii, colour); loop handle 0 | none | – | none | – | – | – |
| C10 | `80801844` step bolts (C1) | block 1 bolts, **T5 content state** | per bolt: countdown−− (7-bit, post-test) at 0 → **random** period, `stop_loop`, **random** x and y written into the bolt and the four end points, particles between the ends, the light point's z := 4000, light position; else the light point from x, y, the loop | none | – | countdown 0 → 127 before the overwrite (7-bit store) | – | T5 as overlay data of the case (`[[state]]` globals) | – |
| C11 | `80801AB4` stop bolts (C1) | block 1 | per bolt: `stop_loop`, `free_light` | none | – | none | – | – | – |
| C12 | `80801B2C` player lights (C1) | block 1 lights | 4 `new_light`, layer, radii | none | – | none | – | – | – |
| C13 | `80801C00` light levels (C1) | block 1 lights | by state and `level`: positions at the player's bones, colours | none | – | none | level in [0, 1] | – | – |
| C14 | `80801E48` (C1, C17) | block 1 lights | 4 `free_light` | none | – | none | – | – | – |
| C15 | `80801E9C` hum (C1) | local byte +0x28 | `update_loop`, pitch by `level` | none | – | none | – | – | – |
| C16 | `80801F30` effect set-up (C1) | block 0 | `create_magic_effect(actor, 0, 40, spell_target(MumboPad(11)))`, reset, tint, scale, class, distance fade | none | sprite sign-extended | none | – | – | – |
| C17 | `80801FE0` on remove | blocks 0, 1 | effect present → free; C14; C11 | none | – | none | – | – | – |
| C18 | `chfactoryempspell_entrypoint_1` | – | the descriptor | – | – | – | – | – | – |
| C19 | `80800000_chfactorytrashbelt` update | timer, the player | the box test, `is_stable`; push along x with a sine wobble (speed := variant / 70); `update_loop`; timer −= speed while beyond one segment | none | the variant as an integer, converted | none | variants of the placements; the box's edges | – | – |
| C20 | `808001EC_…trashbelt` draw | block 0 `current` | 7 segments: `current` := i; model draw with the pre-draw hook `pre_draw_by_message` (4a g1 F34) | none | – | none | – | – | – |
| C21 | `8080041C_…trashbelt` message | block 0 | `ACTIVATED` → F-B1 `clear`; `RESOURCES_ACQUIRED` → `acquire`; `RESOURCES_RELEASED` → `release`; `PRE_DRAW` → `bind(current, −2, alpha)`; 1 for these, 0 else | none | `current` as stored (an `i32` index) | none | `current` in 0..7 | – | – |
| C22 | `chfactorytrashbelt_entrypoint_0` | – | the descriptor | – | – | – | – | – | – |

Exceptions: none of O6, O7, O9. O7 checked for F-B1 (the three loops
keep the C's ascending order and per-index store) and for C8a (one draw,
then the two tests, in each of the four blocks).

## 3. State

| Original | What | Rust |
|---|---|---|
| EMP local words 3..6 (byte +0x28 in word 4) | belt, hum | T1 `EmpLocal` |
| EMP data block 0 | the Mumbo effect | 4d L5 `MagicEffect` |
| EMP data block 1 (0x70) | bolts, lights, segment, instances | T4 `EmpBlock` (T2, T3) |
| `D_80802384`..`D_808023B4` | bolt points the code writes | T5 `BoltPoints` (K6 content state; start values from the ROM) |
| lifecycle bits 19, 20 | belt direction, timer latch | `kind_latch_2`, `kind_latch` |
| `unk5F` | the actor's loop byte (written 0) | 4a's field (`loop_sound`) |
| trash belt block 0 | `current`, 7 instances | T7 `TrashBelt` |
| the crushers' local word 7, state, timer | 5a-2's kind, through its access functions (P2-16) | `wall_crusher::crusher_blend`, `set_crusher_blend`, `set_crusher_state` (5a-2 F29; `CrusherWalls` stays private) |
| initialised data | corners, scripts, colours, sounds | T6 `WallCrushersData`, `ConveyorBeltData` |

## 4. Types

In `src/environments/grunty_industries/{wall_crushers,conveyor_belt}.rs`
(compiled):

```rust
pub struct BeltSegments<const N: usize> { pub instances: [Option<InstanceId>; N] } // F-B1, [O4]
impl<const N: usize> BeltSegments<N> { fn clear(&mut self); fn acquire(&mut self, world, source, model, variant);
    fn release(&mut self, world); fn bind(&self, world, selected: usize, depth_bias: i32, alpha: u8) }
pub struct TrashBelt { pub current: i32, pub segments: BeltSegments<7> }
pub struct EmpLocal { pub unused: [f32; 3], pub belt_phase: f32, pub hum_loop: LoopHandle,
    pub belt_speed: f32, pub belt_stopped: bool, pub unused_7: f32 }
pub struct BoltTiming(pub u32);     // [O3] countdown 7 bits, period 7 bits, flipped 1 bit
pub struct Bolt { pub x: f32, pub y: f32, pub crackle_loop: LoopHandle, pub light: Option<LightRef>, pub timing: BoltTiming }
pub struct EmpBlock { pub bolts: [Bolt; 3], pub player_lights: [Option<LightRef>; 4], pub selected: i32,
    pub segments: BeltSegments<15> }
pub struct BoltPoints { pub ends: [Vec3; 4], pub light_point: Vec3 }
pub const FACTORY_EMP_SPELL: TimerExpiry = TimerExpiry(7);
pub enum CameraSide { Near, Far }
pub mod emp_state { IDLE 1, AWAITING_SPELL 2, SPELL_RISING 3, SPELL_HELD 4, CRUSHERS_STOPPING 5,
    CHARGING 6, DISCHARGING 7, BOLTS_STARTING 8, POWERED_DOWN 9, SPELL_FADING 10, RESTORING 11 }
```

- `belt_stopped` [O1]: the writers store 0.0 and 1.0 (C2); the adapter
  maps the word; the specification draws only these two.
- `BoltTiming` keeps the word (the 17 bits above are not read; the
  adapter writes them back as read). **Two views** in the C: one reads
  the first byte as countdown plus the period's top bit (the porter
  checks against the assembly which view the code of C10 uses; [D]).
- `selected` / `current`: the index the draw writes and the pre-draw
  reads (`i32`, as stored).

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactoryempspell_entrypoint_1` | `emp_entry` / `emp_info` | pub | C18 | fixed |
| F2 | `80800000` | `emp_update` | hook | C1 | fixed |
| F3 | `80800630` | `emp_on_message` | message hook | C2 | fixed |
| F4 | `80800A08` | `fn run_belt(world, actor)` | private | C3 | preferred |
| F5 | `80800C7C` | `emp_draw` | draw hook | C4 | fixed |
| F6 | `80801038` | `fn arm_timer_on_second_event(world, actor)` | private | C5 | preferred |
| F7 | `chfactoryempspell_entrypoint_0` | `pub fn emp_timer_expired(world)` | pub (expiry 7) | C6 | fixed |
| F8 | `80801130` | `fn update_columns(world, actor, effect: &mut MagicEffect, level: f32)` (the side computed inside) | private | C7 | preferred |
| F9 | `808012C0` | `fn corner_sparks(world, chance_near: f32, chance_far: f32)` | private | C8 | preferred |
| F9a | – | `fn corner_spark(world, corner: usize, side: CameraSide, z_offset: f32, chances: (f32, f32))` | private (the repeated block) | C8a | preferred (O7) |
| F10 | `808016AC` | `fn start_bolts(world, actor)` | private | C9 | preferred |
| F11 | `80801844` | `fn step_bolts(world, actor)` | private | C10 | preferred |
| F12 | `80801AB4` | `fn stop_bolts(world, actor)` | private | C11 | preferred |
| F13 | `80801B2C` | `fn make_player_lights(world, actor)` | private | C12 | preferred |
| F14 | `80801C00` | `fn update_player_lights(world, actor, level: f32)` | private | C13 | preferred |
| F15 | `80801E48` | `fn free_player_lights(world, actor)` | private | C14 | preferred |
| F16 | `80801E9C` | `fn update_hum(world, actor, level: f32)` | private | C15 | preferred |
| F17 | `80801F30` | `fn make_spell_effect(world, actor)` | private | C16 | preferred |
| F18 | `80801FE0` | `emp_on_remove` | hook | C17 | fixed |
| F19 | `chfactorytrashbelt_entrypoint_0` | `trash_belt_entry` / `_info` | pub | C22 | fixed |
| F20 | `80800000_…trashbelt` | `trash_belt_update` | hook | C19 | fixed |
| F21 | `808001EC_…trashbelt` | `trash_belt_draw` | draw hook | C20 | fixed |
| F22 | `8080041C_…trashbelt` | `trash_belt_on_message` (its three arms call F-B1) | message hook | C21 | fixed |
| F-B1 | the segment arms of `8080041C_…trashbelt` and of `80800630_…empspell` | `BeltSegments<N>::{clear, acquire, release, bind}` | pub (R-param; aliases on the methods) | C2, C21 | preferred |

22 functions: F1 to F22 (F9a and F-B1 are new helpers, no originals of
their own). Services as `electromagnet.md`, plus `VertexInstanceWorld`
(DEMAND, the content's path to `bt_render::model::vertex_instances`'s
`create_instance`, `start_release`, `instance_buffer`, `packed_buffer`).

## 6. The cut

Two files: `wall_crushers.rs` (EMP controller), `conveyor_belt.rs`
(the trash belt and F-B1, which `wall_crushers` imports). C1 (about 185
lines) is a `match` over T-states whose arms call F8, F9, F11, F14, F16
and the crushers' pair helper `fn crushers(world) -> (ActorIndex,
ActorIndex)` (the kit's cursor, preferred); no arm is longer than about
15 lines.

## 7. Idioms

- C2's fall-through (`DIALOG_CHOICE` into `SHOT_END`): one private
  `fn arm_after_dialog(world, actor) -> i32` both arms call; the choice
  arm first stores its reply 0x2D.
- C7: the C reuses its first parameter (the actor) as the camera side:
  `actor` and `side` are two names.
- C10: `countdown` is tested, then decremented as a 7-bit field: the
  `wrapping_sub` masked to 7 bits; the store is overwritten in the
  restart arm.
- The crushers' level is written to both in the C's order (first, then
  second), each a short borrow (K5).

## 8. Names

N1 `belt_phase`, `belt_speed`, `belt_stopped`; N2 `bolt` (the three
lightning records), `crackle_loop`; N3 `BeltSegments` (the per-segment
vertex instances); N4 `CameraSide`; N5 the states (T-list above).

## 9. For the specification and the adapter

- C3: speeds −2, 0, 2 and ± one step; the phase at the segment's length
  ± ulp; the box's z edges (the player's position stub).
- C1 POWERED_DOWN: `timer_display` 1, 2, 3; 0xA05 both ways.
- C10: countdown 0, 1, 127; the five point globals as `[[state]]`
  (compared after each case).
- C19: variants 0, 70, 0x1FF (the 9-bit field); the timer at one
  segment ± ulp.
- F-B1: handles 0 and not (the release's test); `current`/`selected`
  0..N−1 only (an index beyond is a C read past the array: [A] not
  produced by the draw).
- Random: C8a, C9, C10 (each draws in the C's order).

## 10. Considered and rejected

- **One `ConveyorBelt` type for both belts** (the mapping's note): the
  motion differs in axis, box, speed source and storage; only the
  segment set is the same code (F-B1).
- **`BoltTiming` as three fields**: one word with masks; the 7-bit
  stores truncate [O3].
- **`belt_stopped: f32`**: the writers store two values [O1].
- **R-other on 5a-2's `CrusherWalls`** (Q-5d1-4 (a)): against P2-16;
  5a-2 gives access functions.

## 11. Open questions

Q-5d1-4 (the crushers' `blend` and states; answered: P2-16) and Q-5d1-2 (`RESOURCES_RELEASED`; P1-03)
in `tannoy.md`. No others.

## 12. Checks

- [x] 22 functions, each once; stop points and wraps filled (C10's 7-bit wrap).
- [x] Repeated blocks: F9a (4×), F-B1 (2 TUs); O7 checked.
- [x] No type duplicated (grep: `InstanceId` in `bt_render::model::vertex_instances`).
- [x] Declarations compile.
- [ ] Not checked: which view of the bolt word C10's code uses (assembly; the porter).
