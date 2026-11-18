# Plan: Banjo's flip and the pack whack — `actors::player::states::banjo::{banjo_flip, pack_whack}` (S4 unit 7; from `bs/ban/bflip.c`, `bs/ban/packwhack.c`, decomp dd255b2)

The group's progress note, cut, state names and questions are in
[kazooie.md](kazooie.md). Callee names and reach: [CALLEES.md](CALLEES.md).

## 1. Summary

Two single states of Banjo alone: the flip (0x6C: crouch, the high jump
with the stick's steering, an unreachable landing step) and the pack
whack (0xE4: the backpack swung as a weapon, a hit sphere on the
backpack, impact particles along the swing). Each is its own family
(`BanjoFlipBounds`, `PackWhackBounds`) without a session. One stop
point (the particles' yaw conversion, unreachable in play). No random
draw. No family memory.

## 2. Contract (ids C)

Common rows as U1 §2.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bsbanbflip` (C3) | r stick | zone 0 → target speed 0, else `lerp(position, 80, 200)` | none | – | none | – | – | – |
| C2 | `__bsbanbflip_set_substate` (C3) | w word 0 (the step, the whole word) | 0: `use_ability(0x3E)`, reset gravity and terminal velocity, `set_expression_soon(0)`, `reset_zones`. 1: the flip animation (no smooth transition, 2.3, subrange 0 to 0.7866, start 0, once), modes, zone maxima 0.03 and 1, `set_expression(1)`. 2: stick out → yaw update mode 2, turn mode 3, yaw ideal from the stick (the C's test of the function's address is always true: unconditional), `turn_within(1)`, physics mode 6, target yaw, target speed 200, velocity along the ideal; else physics mode 6, speed 0; then vertical 800, gravity −1200, terminal −533.3, duration 1.9, a voice. 3: the landing animation (2.2, start 0.8566, once), physics mode 3, speed 0, velocity cleared (`set_velocity` of a zeroed vector), `refresh_footsteps`, `set_expression(0)`. Word 0 := the step | none | the step as a word | none | steps 0 to 3 | – | – |
| C3 | `bsbanbflip_end`, `bsbanbflip_init`, `bsbanbflip_update`, `bsbanbflip_entrypoint_3` (0x6C; interrupt `answer_interrupt`) | r animation, word 0 | exit: C2(0). Enter: word 0 := 0, C2(1). Update: at 0.2394 with the landing animation playing once → `play_effect(0x3FF, 0.558, 22000)`; 1: at 0.1837 → C2(2); 2: C1; stopped → 0x2F; `can_grip_grab` → 0xA8; 3: stopped → 1, then `state_from_buttons(next)`; in water → 0x4C | none | – | none | – | – | – |
| C4 | `func_80800000_bsbanpackwhack`, `func_80800074_bsbanpackwhack` (C6) | r yaw | `074(at)`: `000(at, yaw)` then the emitter's `spawn(1)`. `000` → the emitter: `slot_emitter(10)`; `set_initial_rotation(emitter, 0, yaw as a 16-bit angle, 0)`; `run_script(emitter, at, 0, 1, record)` (the record: ROM, `SoloStateTables::pack_whack_particles`, by symbol O14) | **the yaw's conversion** (`trunc.w.s` to `i32`, then the low 16 bits: `truncate_to_i32(yaw) as i16`; O9) | – | the low 16 bits (`as i16`) | the yaw in [0, 360) in play | record by symbol | – |
| C5 | `bsbanpackwhack_entrypoint_0`, `_1` (exit, enter) | r/w float 0 (speed), float 1 (sphere pending), flags 0x28, 5 | exit: flag 0x28 clear, backpack 1, shown, reset terminal velocity, `HitSpheres::reset`. Enter: the whack animation (1.7, once), modes, float 0 := target speed (× 0.7 when stable), as target speed; target yaw := ideal; terminal −100; flag 5 set; `HitSpheres::set_*` (`func_8009E4AC`); float 1 := 0 | none | – | none | – | – | – |
| C6 | `bsbanpackwhack_entrypoint_2`, `_3` (0xE4; interrupt `answer_interrupt`) | r animation, backpack; r/w floats 0, 1 | float 0 counted down by `max(float 0 × 0.08 (stable) or × 0.04, 3)` (`countdown_step`), as target speed; a voice at 0.23, effects at 0.25 and 0.5; backpack state 2 and the time in (0.23, 0.695): the backpack's anchor → C4 (every frame); float 1 set → float 1 := 0, sphere 2 radius 50, anchored to `backpack_point`, kind 4; at 0.1649: flag 0x28 set, backpack 2, hidden, float 1 := 1 (the sphere armed next frame); at 0.8247: flag 0x28 clear, sphere 2's anchor none, backpack 1, shown; at 0.695 reset terminal velocity; stopped → 1; in water → 0x4C; A pressed → `jump_state()` | none | – | none | – | – | – |

Bugs and quirks: no call without arguments. C2's step 3 is never set:
no caller in the original passes 3 (only C3's 0, 1, 2), so C2's step 3
and C3's step-3 arm are unreachable; ported as the C has them (P1-23: reproduced, a note in `banjo_flip`'s module doc; they are
the original's code), noted for the reviewer. C3's sound test at 0.2394
asks for the landing animation, which only step 3 plays: unreachable
too. C2's whole-word store (`BanjoStateId` parameter) is a matching
form.

Exceptions: O6: none. O7: C2's and C6's orders. O8: none. **O9: C4's
conversion** — a yaw at or beyond 2³¹ or a NaN stops the console; the
yaw is normalised in [0, 360) by 4c-4, so play never reaches it; the
port's `truncate_to_i32` panics; the specification's case sends such a
value through the stub. O13: none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| flip +0x15C word 0 | the step | `flip_step` (`word_view`) |
| whack +0x16C float 0 | the swing's speed | `whack_speed` |
| whack +0x170 float 1 | the sphere to arm next frame | `whack_sphere_pending` (0 or 1) |
| the particle record | ROM content | `SoloStateTables::pack_whack_particles` (U1 T3) |

No memory; L1: none.

## 4. Types (ids T)

- **T1 `FlipStep { Leave = 0, Crouch = 1, Air = 2, Land = 3 }`** [preferred].

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsbanbflip` | `fn flip_steer<W>` | ported | C1 | fixed |
| F2 | `__bsbanbflip_set_substate` | `fn set_flip_step<W>(…, step: FlipStep)` | ported | C2 | fixed |
| F3 | `bsbanbflip_end`, `_init`, `_update`, `bsbanbflip_entrypoint_3` | `banjo_flip_exit`, `_enter`, `_update`, `banjo_flip_hook` | ported | C3 | fixed |
| F4 | `func_80800000`, `func_80800074_bsbanpackwhack` | `fn whack_emitter<W>(…, at, yaw) -> EmitterId` (bt-render's `particles::manager::EmitterId`, exists), `fn whack_particles<W>(…, at)` | ported | C4 | fixed |
| F5 | `bsbanpackwhack_entrypoint_0` to `_3` | `pack_whack_exit`, `_enter`, `_update`, `pack_whack_hook` | ported | C5, C6 | fixed |

12 functions: 12 ported; none merged, split, deferred or dropped.

## 6. The cut

Two files: `states/banjo/banjo_flip.rs` (159 lines of C),
`states/banjo/pack_whack.rs` (153). The mapping's note for `bflip`
(share with `bs/bflip.c`, another group's flap flip) is not taken: the
flap flip is not S4's; a shared flip would cross groups (§10).

## 7. Idioms

- C4: `truncate_to_i32(yaw) as i16` (bt_core), never `yaw as i16`.
- C6's window: `0.23 < t && t < 0.695`, the C's order.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/ban/bflip`, `bs/ban/packwhack` | `states::banjo::banjo_flip`, `::pack_whack` (the mapping's) | fixed |
| N2 states | 0x6C `BANJO_FLIP`, 0xE4 `PACK_WHACK` | preferred (Q-4dS4-4) |
| N3 4c flag 0x28 | `PACK_WHACK_SWINGING` (set while the backpack swings) | preferred |

## 9. For the specification and the adapter

- Stubs: the animation controller, physics, yaw, `use_ability`, the
  expressions, `can_grip_grab`, `state_from_buttons`, `jump_state`, the
  hit spheres, the particle calls (emitter id returned), the backpack.
- **Stop point (O9):** C4 with a yaw of 2³¹ and a NaN from the yaw stub
  (the console stops, the port panics); and the yaw's wrap at 2¹⁵ and
  at 360.
- Thresholds: the marks; C6's window edges 0.23 and 0.695; float 0 at
  the step 3 edge (`× 0.08` against 3).
- C3's step 3: driven by the adapter writing word 0 = 3 (the
  unreachable arm still compared).

## 10. Considered and rejected

- **One flip for Banjo's and the flap flip** (the mapping's note):
  another group's state with another form; S4 plans only its own.
- **Dropping C2's step 3** (unreachable): the original's code; kept
  (P1-23: reproduced, with the module-doc note).

## 11. Open questions

The group's (kazooie.md §11): Q-4dS4-4, Q-4dS4-10 (C4's stop point); **Q-4dS4-12 (new): the
unreachable step 3 of the flip** — ported (a), or dropped as dead code
with a DEVIATIONS row (b). Recommendation (a). Answered 2026-11-18:
Q-4dS4-12 by P1-23 (reproduced; nothing is observable, so a note in
`banjo_flip`'s module doc names the dead step 3 and its two arms),
Q-4dS4-10 by P2-149 (C4's panic with O9's stopping case), Q-4dS4-4 by
P1-04.

Demands: on 4c-5: `set_expression`, `set_expression_soon`,
`play_effect`, `backpack_point` as a `SphereAnchor<W>`; on 4c-4:
`turn_within`, `set_update_mode`, `set_physics_mode`, the hit-sphere
setters; on 4c-2: `reset_zones`, `can_grip_grab`; on 4c-3:
`state_from_buttons`, `jump_state`; on 4b: `use_ability`
(`ProgressWorld`), the particle calls (`ParticleWorld`).

## 12. Checks

- [x] All 12 functions read in full; each in one §5 row.
- [x] The yaw conversion checked in the assembly (`trunc.w.s`, then
      the 16-bit shift pair).
- [x] The stop point and its O9 case stated; no random draw.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/banjo_flip_pack_whack.rs`).
- [ ] Not checked: whether any other module writes the flip's word 0
      while 0x6C runs (the scratch is the current state's own).
