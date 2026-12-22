# Plan: `actors::bosses::lord_woo_fak_fak::{lure_light, bubble, door, flare}` (from `ch/anglerboss.c` (the lure light), `ch/anglerboss/bubble.c`, `ch/anglerboss/door.c`, `ch/anglerboss/flare.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

Read with `mr_patch.md` §0 and `lord_woo_fak_fak.md`.

## 1. Summary

Four kinds of Lord Woo Fak Fak's fight. **§A the lure light** (0x45E):
spawned on message 0x49 (`MAP_LOADED`, P1-02), a point light at his lure bone that fades
in (unseen in state 1, fading in state 2, lit in state 3) and hands its
light to a fader when he is beaten. **§B the bubble** (0x460): blown in
threes, floats until a wall pops it; touching a player who can be
trapped holds them (state 2): ten presses free them, else the trap runs
out and the bubble tells him every frame. **§C the door** (0x46C): a
sliding door of 5a-1's library along its tilted up axis. **§D the
flare** (0x45F): a light with a ring of particles; homes on its player
(eye phase) until within 1200, explodes on a wall or a shot.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **§A** | | | | | |
| C1 | `changlerboss_entrypoint_1` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80802844`; first update | timer, presentation 15..14, +0x54 | timer 0.4; `set_shadow_mode(2)`; a new light's handle into +0x54 (`kind::float_of_word`, T26, Q-5-4) | – | – |
| C3 | `func_80802888`; update | `visible`, alpha | S 1: not visible; the light's radii (scale × 0.3 × 400, × 1000) and the colour scaled 0.3; S 2: timer; fade (eased 0.4 s from 0.3 to 1); visible; radii and colour by the fade; alpha := fade × 255; done → S 3; S 3: visible, full radii and colour; `_ => {}`; with a light its position | – | **trap point** (fade × 255 to int); each S; light none / some |
| C4 | `func_80802A90`; message hook | +0x54 | `OWNER_GONE` (global, P1-03): with a light, `fade_out_light(light, 1.0, 3)` (the services method with `EffectsWorld::fade_out_light`'s signature, flags an `i32`; the port item takes `FadeFlags`; the C's further argument, the actor, is no parameter on main) and its answer into +0x54; fade out and delete; S 4 | – | reply 1, else 0; [D] the duration's float passed as int bits |
| **§B** | | | | | |
| C5 | `changlerbossbubble_entrypoint_0` | – | – | – | the descriptor |
| C6 | `func_8080000C`; first update | marker +0x1E, local word 7 | the marker's bounds (`markers::bounds`, `func_800EC75C`, answer unused); `Marker::centre` cleared (marker +0x1E, §0.2); `wobble_period` 0.75 | – | – |
| C7 | `func_80800054`; update | timer (age), local | age += dt; `Marker::centre` cleared; S 1: `move_actor` (0x400007), `HIT_WALL` → C10; S 2: the slot's controller; C11; the buttons (`InputState::face_and_c_hold_frames`, `func_80015E80`): A or B pressed → `presses` + 1 ≥ 10 → `send_interrupt` (`InterruptId::BUBBLE_POPPED`), return; else (`InterruptId::BUBBLE_STRUGGLE`); `trap_time` expired → the partner gets `lord_woo_fak_fak::messages::BUBBLE_TIMED_OUT` (P1-01, P1-03) | – | presses 9 / 10; the timer before / at / after expiry (sent each frame after) |
| C8 | `func_80800194`; C9 | – | the player in a trappable form (`has_transformation_in` with the mask 0xA01: `TransformationId::{BANJO_KAZOOIE, BANJO, SUBMARINE}`'s masks); not `is_locked` → true; locked and `party_mode` 3 → true; else false | – | each case |
| C9 | `func_80800200`; message hook | collidable, state, local, kind value, scale | `OWNER_GONE` → C10; `TOUCHED`: the toucher's marker kind 0 (a player), C8, `send_interrupt_from` (slot, `InterruptId::BUBBLED`, the bubble) answers `InterruptReply::ACCEPTED` → not collidable, S 2, `trap_time` 3, kind value := slot, scale := the player's size × 0.015; else C10 | – | reply 1 for both, else 0; marker kind 0 / other; answer 2 / other |
| C10 | `func_80800334`; C7, C9 | – | sound; slot 3..4's emitter; a particle with the scale bands and the height y + 1000; the marker deleted | – | **trap point** (y + 1000 to s16) |
| C11 | `func_80800450`; C7 | position | the player's centre (`add_aim_offset`, `func_800F5BF0`) as the position | – | – |
| C12 | `func_80800480`; draw | `drawn_this_frame` | the point 75 towards the camera; the wobble (sin and cos of the age mod the period over the period × 360; × 0.1, × 0.15 + 1); `draw_bubble`'s answer into `drawn_this_frame` | **Draws** the bubble | period 0.75; age 0, 0.375 |
| **§C** | | | | | |
| C13 | `changlerbossdoor_entrypoint_0` | – | – | – | the descriptor |
| C14 | `func_8080000C_changlerbossdoor`; first update | state, scale, territory bit 0 | flag `RETRY` or the parade → animation 1; scale × 1.75; `set_sounds_are_positional(true)`; the up offset (0, 500, 0) rotated by the actor's rotation, its angles (`func_800F1A88`); `make_sliding` (yaw = angle 1, pitch = angle 0, 500, `CLOSES \| SOLID_PROP`, no flag) → move time 3, open delay 0.8, sound preset 5 | – | each branch; built / deleted |
| **§D** | | | | | |
| C15 | `changlerbossflare_entrypoint_0` | – | – | – | the descriptor |
| C16 | `func_8080000C_changlerbossflare`; first update | +0x54, territory bit 0 | sound; collision scale 0.3; a new light into +0x54; `set_sounds_are_positional(true)` | – | – |
| C17 | `func_80800068_changlerbossflare`; update | local word 0 | the loop sound; `ring_angle` += 300 · dt; S 1: the light's radii (scale × 400, × 1000), colour (ROM), position; C20; C21; `move_actor` (0x400007) `HIT_WALL` → C19 | – | S 1 / other; wall both ways |
| C18 | `func_80800154_changlerbossflare`; message hook | – | `SHOT` → C19 | – | reply 1, else 0 |
| C19 | `func_80800190_changlerbossflare`; C17, C18 | +0x54 | with a light, `fade_out_light(light, 1.4, 2)` into +0x54; 12 particles; sound; not collidable; delete | – | light none / some |
| C20 | `func_8080021C_changlerbossflare`; C17 | – | the velocity's angles + 90 pitch; every other frame (frame counter masked): slot 4's emitter, asset 0x9E2, four particles on a ring (radius × 0.35, `ring_angle` + 0, 90, 180, 270) | – | [D] no result; frame parity both ways |
| C21 | `func_808003A4_changlerbossflare`; C17 | `kind_latch`, velocity | latched and its player present: within 1200 → latch off; else the velocity turned towards the player, its length kept | – | distance 1199 / 1201 (squared 1440000); present / not |

Exceptions: none of O6 or O7. O5: none.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| lure: +0x54 | game state | the light handle (Q-5-4 word view, `lure_light::light`) |
| bubble local: word 0, word 1 (int), words 4..6, word 7 | game state | `Motion` with private views `trap_time` (`anchor.x`), `presses` (`anchor.y` as `i32` bits: `f32::to_bits` / `from_bits`, D-W5-67), `wobble_period` (`vertical`); `velocity` |
| bubble timer +0x58 | game state | the age (T25 `timer`, counting up) |
| door: the door library's block | game state | 5a-1's |
| flare local: word 0, words 4..6 | game state | `Motion` with the private view `ring_angle` (`anchor.x`); `velocity` |
| flare +0x54 | game state | the light handle (Q-5-4) |
| the four descriptors, colours, radii, sounds, particle scripts | initialised data | descriptors; `LureLightData`, `BubbleData`, `FlareData` |

## 4. Types

Declarations: `workers/p5/g5b8/src/lord_woo_fak_fak/{lure_light, bubble,
door, flare}.rs` (compiled).

- `lure_light::states` (1..4), `LureLightData`, `light()`.
- `bubble::states` (1, 2); the interrupts are main's
  `InterruptId::BUBBLED` (0x6F), `BUBBLE_POPPED` (0x70),
  `BUBBLE_STRUGGLE` (0x7B) (plan check 5b-8; P2-28's (P) names and
  `bubble::interrupts` go),
  `PRESSES_TO_ESCAPE` 10, `BubbleLocal` = `Motion` and its views,
  `BubbleData`; `TRAPPABLE: TransformationMask`, a module constant
  built from `TransformationId::{BANJO_KAZOOIE, BANJO, SUBMARINE}`'s
  masks (main has no name for the union; P2-28).
- `flare::FlareLocal` = `Motion`, `ring_angle`, `FlareData`,
  `HOMING_STOP` 1200.
- Services (rule 19a, `mr_patch.md` §0.1): `LureLightServices`,
  `WooFakFakBubbleServices`, `WooFakFakDoorServices: DoorWorld`,
  `WooFakFakFlareServices` (main's core has a `FlareServices` of its
  own, the lens flare; D-W5-76), each `: ActorWorld + ContentWorld`
  unless said, with its bundle and blanket impl.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `changlerboss_entrypoint_1` | `lure_light::lure_light_info`, `_entry` | ported | C1 |
| F2 | `func_80802844_changlerboss` | `lure_light::first_update` | ported | C2 |
| F3 | `func_80802888_changlerboss` | `lure_light::update` | ported | C3 |
| F4 | `func_80802A90_changlerboss` | `lure_light::on_message` | ported | C4 |
| F5 | `changlerbossbubble_entrypoint_0` | `bubble::bubble_info`, `_entry` | ported | C5 |
| F6 | `func_8080000C_changlerbossbubble` | `first_update` | ported | C6 |
| F7 | `func_80800054_changlerbossbubble` | `update` | ported | C7 |
| F8 | `func_80800194_changlerbossbubble` | `can_trap(world, PlayerSlot) -> bool` | ported | C8 |
| F9 | `func_80800200_changlerbossbubble` | `on_message` | ported | C9 |
| F10 | `func_80800334_changlerbossbubble` | `pop` | ported | C10 |
| F11 | `func_80800450_changlerbossbubble` | `follow_player` | ported | C11 |
| F12 | `func_80800480_changlerbossbubble` | `draw` | ported | C12 |
| F13 | `changlerbossdoor_entrypoint_0` | `door::door_info`, `_entry` | ported | C13 |
| F14 | `func_8080000C_changlerbossdoor` | `door::first_update` | ported | C14 |
| F15 | `changlerbossflare_entrypoint_0` | `flare::flare_info`, `_entry` | ported | C15 |
| F16 | `func_8080000C_changlerbossflare` | `first_update` | ported | C16 |
| F17 | `func_80800068_changlerbossflare` | `update` | ported | C17 |
| F18 | `func_80800154_changlerbossflare` | `on_message` | ported | C18 |
| F19 | `func_80800190_changlerbossflare` | `explode` | ported | C19 |
| F20 | `func_8080021C_changlerbossflare` | `ring_particles` | ported | C20 |
| F21 | `func_808003A4_changlerbossflare` | `home` | ported | C21 |

21 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| lure 0x45E | F3 | `follow_path` (hook) | std (hook) | `None` | `None` | F2 | std | F4 | none |
| bubble 0x460 | F7 | `follow_path` (hook) | F12 | `None` | `Some(HandlersRef::DAMAGEABLE)` | F6 | std | F9 | none |
| door 0x46C | `door::update` | `follow_path` (hook) | std (hook) | `None` | `None` | F14 | std | `door::on_message` | the door's |
| flare 0x45F | F17 | `follow_path` (hook) | std (hook) | `None` | `Some(HandlersRef::DAMAGEABLE)` | F16 | std | F18 | none |

### 6.2 Files

One file per mapping module; the lure light's four functions leave
`anglerboss.c` for `lure_light.rs` (the mapping's module).

## 7. Idioms

- The light handles live in +0x54 as `i32` (Q-5-4); `None` is the C's
  0, and the C tests it before each light call (C3, C4, C19).
- C4 [D]: the fader's duration is passed as a float's bits in an int
  argument (K&R); the flare's call passes the float. The port passes
  `f32` both times; the porter confirms from the assembly.
- C7: the presses are an `i32` in a float word; the view reads the
  word's bits (`f32::to_bits`, D-W5-67), never a conversion.
- C9: the toucher's marker kind and slot come from the argument's
  marker (stage F's marker fields).

## 8. Names

- N1 **trap**: a bubble holding a player (state 2); **presses**: A or
  B presses in the trap.
- N2 **age**: the bubble's timer counting up, the wobble's clock.
- N3 **homing**: the flare's `kind_latch`.

## 9. For the specification and the adapter

- Stub results: `send_interrupt_from` 2 and another; `can_trap`'s three
  4c answers; the buttons pressed / not; `draw_bubble` true / false; the
  frame counter parity; the player present / not.
- Bands: presses 9 / 10, the homing distance 1200, the fade's 0.4 s.

## 10. Considered and rejected

- **An own local struct for the bubble**: rejected; `move_actor` moves
  it (R-motion), 5b-3's views for the other words.
- **`f32` for the presses**: rejected; the C counts an `i32` in the word.

## 11. Open questions

- **Q-5b8-14 (this unit, against 4c).** The bubble uses 4c's
  interrupts 0x6F, 0x70, 0x7B and the transformation mask 0xA01 by
  number; the plans read do not name them. Options: (a) 4c's names; (b)
  local constants by use. Recommendation: (a); planned as (b)
  (`bubble::interrupts`) until 4c names them.
  **Answered (2026-12-12, P2-28):** (a): the names go into 4c's blocks
  as (P) (wave-4 change, part A's work item); 4c's names win at port
  time; until then `bubble::interrupts` and the mask's constant.
  *Plan check 5b-8:* main names the three interrupts
  (`InterruptId::BUBBLED`, `BUBBLE_POPPED`, `BUBBLE_STRUGGLE`, named by
  the drone's bubbled mode); the mask has no name, so `bubble::TRAPPABLE`
  is built from the three transformations' masks (§4).

## 12. Checks

- [x] The C of every function read in full; all 21 in §5 once.
- [x] Contract complete; stops and wraps "none" unless said.
- [x] Bands in §9; trap points marked (C3, C10).
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of C4 and C20 ([D]).
