# Plan: `actors::bosses::hag1` — the machine (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/machine.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

The Hag 1 digger (actor 0x203), Grunty's partner. Its update runs its
parts in a fixed order: the animation's sounds, the engine and the drill
(`engine.md`), the lamps (`lamps.md`), the exhaust, the deflector ring,
the treads; then it keeps the players out of its box, carries Grunty
along (her position and yaw) and keeps its follower (actor 0x4FF,
`exit_lift.md`'s `deflector`) 300 above itself. Its draw has three
scene passes (shadow model, body, lamp halos); its pre-draw shows the
parts Grunty's script switched on; its bone hook poses the engine's
bob, the drill, the wheels and two unfolding bones. On `AFTER_LOOP` it
spawns the exhaust's companion (actor 0x178), the four deflectors
(actor 0x50A, outside the group) or the follower.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. "Grunty" is `grunty_of` (C12).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdiggerboss_entrypoint_1`; the registry | – | the descriptor `D_80809E8C` (§6.1) | – | – |
| C2 | `func_80800200`; C9 | `animation_sound`, `parts`, `lift_on`, `tilt_on` | by `animation_id` (§6.2) | – | the four animations and one other |
| C3 | `func_8080041C`; C2, C13, Grunty's acts | **Grunty's `ShellVolley::both_sides`** (R-other); `parts` | Grunty (C12, see the domain), `play_animation`, by the new `animation_id`: 0x429 → parts 3 and 1 shown; 0x42B → `both_sides` on, parts 4 and 2; 0x42D → `both_sides` off | – | [D] the C calls C12 with no argument: its first argument register still holds the machine, so the port passes the machine; the partner is set by Grunty right after the spawn, before the first update |
| C4 | `func_80800650`; the draw slot | – | the scene pass (`SceneWorld`): 1 → the shadow model (0x959) at alpha 0xC0 at the machine's position, rotation, scale; 0 → `draw_with_hook(pre_draw_by_message)`; 2 → `lamps::draw_halos`; others nothing | – | the three passes and one other |
| C5 | `func_808006F8`; C11 (`PRE_DRAW`) | – | `standard_pre_draw`; `animation_id` 0 → the skeleton's pose to the model (4a); the six parts' mesh groups shown by `parts[0..6]`; mesh groups 1 to 4 hidden | – | animation 0 and other |
| C6 | `func_808007E0`; C11 (`POSE`) | – | `bone_overrides_of(marker, 12)`; `engine::pose_bob`, `engine::pose_drill`, C32; `tilt_on` → bone 0x52's rotation override; `lift_on` → bone 0x50's translation override | – | – |
| C7 | `func_808008C0`; C2, C3, C8, Grunty | `parts[i]` | – | – | parts 0 to 7 (O2: the C writes any index; the port's array bounds it: 0..8) |
| C8 | `func_8080233C`; the first-update slot | the block | scale 0.25, `set_target_classes(3)`, C13(mode 1, animation 1), C7(5, shown), `engine::init`, `engine::drill_init`, `lamps::init`, C14, C16, C22, C28, `defer_message(7)` | – | – |
| C9 | `func_808023D8`; the update slot | the follower's and Grunty's positions; Grunty's yaw | C2, `engine::update`, `engine::drill_update`, `lamps::update`, C18, C23, C29; the engine loop (`kit::audio`) with `whir`; `whir` → `_subaddieDll_entrypoint_7(machine, 8)`; each player slot in use → the player's push out of the machine's box (4c `func_800F4E5C` with the two box corners); a partner → Grunty := its position and yaw; a follower → its position := the machine's, 300 up | **O9:** a follower handle whose actor is gone: the C writes through NULL (panic) | with and without partner and follower |
| C10 | `func_80802550`; the on-remove slot | `follower` | `engine::release`, `engine::drill_release`, `lamps::release`, C15, C17, C24; the follower exists (`func_801069A4`) → deleted, handle none | – | follower present, gone, none |
| C11 | `func_808025D4`; the message slot | `follower` | `PRE_DRAW` → C5, 1; `POSE` → C6, 1; `AFTER_LOOP`: 3 → C20, 1; 6 → C25, 1; 7 → the follower spawned (`spawn_at_actor(FOLLOWER_ID)`), its handle stored, 1; other events 1; `STRUCK` → `lamps::struck`, 1; `ACTIVATED` → 1; others 0 | – | each message and event; `STRUCK` falls into `ACTIVATED`'s reply |
| C12 | `func_808026F8`; C3, C9, `lamps`, `engine` | – | the partner's actor | – | [D] declared without a result; the C passes the lookup's result on |
| C13 | `func_80803DC8`; C8, Grunty | `mode` | `mode`; an animation (O4: −1 none) → C3 | – | with and without an animation; [D] a result declared, none returned (unread) |
| C14 | `func_80807640`; C8 | `animation_sound` | 0 | – | – |
| C15 | `func_80807664`; C10 | `animation_sound` | `kit::audio`'s release | – | – |
| C16 | `func_80807FD8`; C8 | `exhaust` | companion none, sound 0 | – | – |
| C17 | `func_80808000`; C10 | `exhaust.sound` | `kit::audio`'s release | – | – |
| C18 | `func_80808034`; C9 | `exhaust.sound` | mode 1 → on, and on odd frames (`func_8001210C(1)`) C21; the exhaust loop (`kit::audio`) with on | – | modes 0 to 2; odd and even frames |
| C19 | `func_808080C0`; Grunty's acts | `exhaust` | mode; 0 → a companion: `DISMISS` to it, handle none; 2 → no companion: `defer_message(3)`; 1 → nothing | – | modes 0 to 2 and one other |
| C20 | `func_8080815C`; C11 (`AFTER_LOOP` 3) | `exhaust.companion` | event 3 → spawn `COMPANION_ID` at the machine (none → panic "machine: companion spawn failed", P1-11's guard as for Q-5b2-12, `digger/boss.c`:4474), its handle stored | – | [D] the event is tested again (always 3 here) |
| C21 | `func_808081AC`; C18 | – | the point 80 behind, 80 up, 200 to the side (yaw + 90); `create_from_script` (`func_800BBCB8`) from it towards the machine's position, scale 1, count 1, the exhaust's particles | – | – |
| C22 | `func_808088AC`; C8 | – | C26(true) | – | – |
| C23 | `func_808088CC`; C9 | – | each deflector handle set → C27 with its actor | **O9:** a handle whose actor is gone: C27 gets NULL (panic) | – |
| C24 | `func_80808948`; C10 | `ring.deflectors` | each handle set: its actor exists → deleted; the handle none | – | each of the four present, gone, none |
| C25 | `func_808089BC`; C11 (`AFTER_LOOP` 6) | `ring.deflectors` | event 6 → two large deflectors: spawn `DEFLECTOR_ID` at the machine (`spawn_at_point`, yaw 10), active (`func_80103110`, 5-0), scale 1.5, behaviour bit 17 cleared (`set_in_snapshot(false)`, §0.2; Q-5b4-8), variant 0x43, C27, handle; then two small: the same with scale 0.8, the fade kit's alpha 0xFF (`_subaddiefade_entrypoint_12`), variant 0x3E | – | [D] the event tested again |
| C26 | `func_80808B40`; C22, Grunty | `ring` | on a change only: enabled; on and no first deflector → `defer_message(6)`; off → each handle set: deleted (no existence test, as the C), none | – | on/off from each; [D] the off branch deletes by a handle whose actor may be gone (stage F's delete decides; the specification keeps them present) |
| C27 | `func_80808BE4`; C23, C25 | the deflector's position | the point from the ring's pitch, the machine's yaw plus the ring's angle, and the ring's distance (`MachineData::ring[i]`), plus the machine's position; `sync_marker_rotation(deflector)` | – | deflectors 0 to 3 |
| C28 | `func_80808C64`; C8 | `treads` | the wheel angles 0; last position and yaw := the machine's | – | – |
| C29 | `func_80808CD0`; C9 | `treads` | C30(0, −1, point 1), C30(1, +1, point 0), C31; last position and yaw := the machine's | – | – |
| C30 | `func_80808D54`; C29 | `treads.scroll[i]`, `shift[i]`, `wheel_angle[i]` | §6.3 | – | moved and not; the yaw difference's sign both ways and 0; the scroll at 0 and 8192 |
| C31 | `func_80808F44`; C29 | the machine's model | the machine's mesh groups (`MeshFx::groups_of`, `func_801065A4`); present → `run_mesh_kernel` on groups 1 and 2 with `MeshKernel::AddTextureT(amount)`, by `shift[0]` and `shift[1]` (D-W5-27, D-W5-72; this unit adds the variant; `hag1.md` §0.3 G2; Q-5b4-7) | – | no handle |
| C32 | `func_80809078`; C6 | – | the three bones of wheel set 0 with `wheel_angle[0]`, of set 1 with `wheel_angle[1]` (rotation overrides) | – | – |
| C33 | `chdiggerboss_entrypoint_3`; `_glid_entrypoint_0` from C31 | the vertices | **merged** into C31 as `MeshKernel::AddTextureT` (`hag1.md` §0.3 G2; Q-5b4-7): modes 1 and 2 add `shift[0]` or `shift[1]` to each vertex's texture t | – | the owner's block read through the marker (the kernel takes the amount instead) |

Exceptions: O9 at C9 and C23 (stale handles). No O6 or O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| machine block 0 (0xEC) | game state | `Hag1` (T1) with `Exhaust` (T2), `DeflectorRing` (T3), `Treads` (T4) and the other units' `engine::{Engine, Drill}`, `lamps::Lamps` |
| machine local block | game state | `Motion` (§0.1; moved by Grunty's acts, `moves.md`) |
| `D_80809E8C` | initialised data | the descriptor (C1, §6.1) |
| `D_80809ED4` | initialised data | `MachineData::part_meshes` |
| `D_80809DB8` … `D_80809E38`, `D_80809F04`, `D_8080A160`, `D_8080A16C` | initialised data | `MachineData`'s sounds and the exhaust's particles |
| `D_80809F10`, `D_80809F1C` | initialised data | `MachineData`'s box corners (the push out of C9) |
| `D_8080A1AC`, `D_8080A1BC`, `D_8080A1CC` | initialised data | `MachineData::ring` |
| `D_8080A1DC`, `D_8080A1E8`, `D_8080A1F4`, `D_8080A1FC` | initialised data | `MachineData::{tread_points, wheel_bones}` |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/machine.rs` (compiled).

- **T1 `Hag1`** (block 0): `follower` +0x00, `mode: u8` +0x04 (only
  written, O1 kept), `tilt_on` +0x05, `lift_on` +0x06, `whir` +0x07
  (written by Grunty's animation sounds, R-other), `engine` +0x08,
  `drill` +0x18, `lamps` +0x24, `animation_sound` +0xA0, `exhaust`
  +0xA4, `ring` +0xAC, `treads` +0xC0, `parts: [bool; 8]` +0xE4.
  `impl KindState` without an override.
- **T2 `Exhaust`**: `mode: i16` (O2: 0 to 2), `sound`, `companion`.
- **T3 `DeflectorRing`**: `enabled` (the C's `s32`, 0/1), `deflectors`.
- **T4 `Treads`**: `wheel_angle`, `scroll` (8192 a turn), `shift: [i16;
  2]` (the kernel's amount), `last_position`, `last_yaw`.
- **T5 `MachineData`** (with `push_box`, the two corners of C9).
  Constants (p): `HAG1_ID`, `FOLLOWER_ID`,
  `DEFLECTOR_ID`, `COMPANION_ID`; the shadow model 0x959; the animation
  ids 0x429, 0x42B, 0x42D, 0x42E, 0x42F (`animation::…`); the bones
  0x50, 0x52; the follower's height 300; the ring's variants 0x43, 0x3E
  and scales; the scroll's turn 8192.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdiggerboss_entrypoint_1` | `machine::info::<W>() -> ActorInfo<W>`, `machine::entry` | ported | C1 |
| F2 | `func_80800200` | `machine::animation_sounds` | ported | C2 |
| F3 | `func_8080041C` | `machine::play_animation(world, machine, AnimationIndex)` | ported | C3 |
| F4 | `func_80800650` | `machine::draw(world, machine, &mut DisplayList)` | ported | C4 |
| F5 | `func_808006F8` | `machine::pre_draw(world, machine, model)` | ported | C5 |
| F6 | `func_808007E0` | `machine::pose_bones(world, machine, model)` | ported | C6 |
| F7 | `func_808008C0` | `machine::show_part(world, machine, part, shown)` | ported | C7 |
| F8 | `func_8080233C` | `machine::first_update` | ported | C8 |
| F9 | `func_808023D8` | `machine::update` | ported | C9 |
| F10 | `func_80802550` | `machine::on_remove` | ported | C10 |
| F11 | `func_808025D4` | `machine::on_message(world, machine, Message, argument) -> i32` | ported | C11 |
| F12 | `func_808026F8` | `machine::grunty_of(world, machine) -> ActorIndex` | ported | C12 |
| F13 | `func_80803DC8` | `machine::set_mode(world, machine, mode, Option<AnimationIndex>)` | ported | C13 |
| F14 | `func_80807640` | `machine::clear_animation_sound` | ported | C14 |
| F15 | `func_80807664` | `machine::release_animation_sound` | ported | C15 |
| F16 | `func_80807FD8` | `machine::exhaust_init` | ported | C16 |
| F17 | `func_80808000` | `machine::exhaust_release` | ported | C17 |
| F18 | `func_80808034` | `machine::exhaust_update` | ported | C18 |
| F19 | `func_808080C0` | `machine::set_exhaust_mode(world, machine, mode: i16)` | ported | C19 |
| F20 | `func_8080815C` | `machine::spawn_companion` | ported | C20 |
| F21 | `func_808081AC` | `machine::exhaust_puff` | ported | C21 |
| F22 | `func_808088AC` | `machine::ring_init` | ported | C22 |
| F23 | `func_808088CC` | `machine::ring_follow` | ported | C23 |
| F24 | `func_80808948` | `machine::ring_release` | ported | C24 |
| F25 | `func_808089BC` | `machine::spawn_deflectors` | ported | C25 |
| F26 | `func_80808B40` | `machine::set_ring(world, machine, enabled)` | ported | C26 |
| F27 | `func_80808BE4` | `machine::place_deflector(world, machine, deflector, index)` | ported | C27 |
| F28 | `func_80808C64` | `machine::treads_init` | ported | C28 |
| F29 | `func_80808CD0` | `machine::treads_update` | ported | C29 |
| F30 | `func_80808D54` | `machine::roll_tread(world, machine, index, direction, &point)` | ported | C30 |
| F31 | `func_80808F44` | `machine::treads_scroll_meshes` | ported | C31 |
| F32 | `func_80809078` | `machine::pose_wheels(world, machine, BoneOverridesRef)` | ported | C32 |
| F33 | `chdiggerboss_entrypoint_3` | the alias on the new kernel's function in `bt_render::model::mesh_kernels` (or on F31's item) | **merged** into F31 (`MeshKernel::AddTextureT`, `hag1.md` §0.3 G2; Q-5b4-7) | C33 |

33 originals: 32 ported, 1 merged. C20 and C25 take the event only in
the C (the message hook passes it); the port drops the parameter (O5:
always the hook's event).

## 6. The cut

### 6.1 The descriptor

`hag1.md` §6.1's row: update C9, the empty hook `do_nothing`, draw C4,
first update C8, spawn `construct_from_argument`, message C11,
on-remove C10, handlers `damageable_handlers`, block 0 `Hag1` (0xEC),
the other slots as the descriptor's words (5-0's slots).

### 6.2 The animation sounds (C2)

0x42D (unfolding): the animation sound (`kit::audio`'s loop at +0xA0,
on while `timer_within(0.2, 0.9)`), a quick sound at 0.85; stopped →
parts 1 and 2 hidden, C3(0x13). 0x42E (rising): stopped → `lift_on`,
C3(1), `engine::set_mode(STARTING)`. 0x429 and 0x42B (the hatches): the
same loop while `timer_within(0.0, 0.6)`, a quick sound at 0.65. 0x42F
(tilting): two quick sounds (0.3, 0.8); stopped → `tilt_on`, C3(1),
`attacks::allow_jumps(Grunty, 1)`.

### 6.3 A tread (C30)

The tread's point (the given offset turned by the machine's yaw, plus
its position) now and last frame (turned by `last_yaw`, plus
`last_position`); `delta` their distance. Moved (`func_800EECE0`, the
positions differ) → direction := (the signed yaw difference from
`last_yaw` to the yaw ≤ 0 ? 1 : −1) × the given direction; not moved →
1. `scroll[i]` += delta × 12 × direction × 64 × frame time; its integer
part ≥ 8192 → −8192; < 0 → +8192 (once, as the C); `shift[i]` := the
scroll as an integer (`i16`); `wheel_angle[i]` += delta × (1/75) ×
direction × (180/π). Order as the original (f32).

## 7. Idioms

- The machine reaches Grunty through its partner and writes one of her
  fields (C3): R-other, documented in §3 of `attacks.md`.
- Handles of the follower, companion and deflectors are
  `Option<MarkerId>`; the C keeps the bare pointer (§0.1).

## 8. Names

| Original | Name |
|---|---|
| actor 0x203 | the **machine** (the Hag 1 digger) |
| actor 0x4FF | the **follower**, module `hag1::follower` (P2-34 (b); Q-5b4-6) |
| actor 0x178 | the exhaust's **companion**, `COMPANION_ID` (P2-34, P4-05; Q-5b4-6) |
| +0xE4 .. +0xEB | the **parts** (mesh groups shown) |
| +0x05, +0x06 | **tilt on**, **lift on** |

## 9. For the specification and the adapter

- **State:** the block by offset; Grunty's `both_sides`; the follower's,
  companion's and deflectors' positions; the mesh groups shown (the
  adapter reads the model's group state); the bone overrides.
- **Cases:** each animation in C2 at its stop and before; each scene
  pass; each message and event; the treads standing, moving straight,
  turning both ways; the scroll's wrap at both ends.
- **Thresholds:** the scroll at 8192 and 0 (integer part), the
  `timer_within` windows.
- **Panics (O9):** stale follower and deflector handles (the
  specification keeps them alive).

- **DEVIATIONS rows (P1-11 as for Q-5b2-12):** C20 "machine: companion spawn failed" (`digger/boss.c`:4474): the C writes through each spawn's result without a test; the spawn returns null only for a kind without the standard constructor (`P1-11_CHECKS.md` §1). Guards never hit.

## 10. Considered and rejected

- **A vertex callback in the port** (C33 as a function the kernel
  calls): rejected for one kernel with an amount,
  `MeshKernel::AddTextureT(i16)` (D-W5-27, D-W5-72; `hag1.md` §0.3 G2; Q-5b4-7).
- **Reading Grunty in C3 through an argument:** the C reads her through
  the partner; kept (one source).

## 11. Open questions

None of its own (uses Q-5b4-6, -7, -8; answered in `hag1.md` §0.5:
P2-34, P1-21, P1-17). The plan check's PC-5b4-7 (the kernels' form) is
in `exit_lift.md` §11: **Answered (provisional, D-W5-72, 2026-12-22):**
`MeshKernel::AddTextureT(i16)` for the treads, added by this unit (C31,
C33).

## 12. Checks

- [x] All 33 functions read in full; each once in §5.
- [x] No draw; stops (panics) C9, C23; the scroll's wrap is the C's own
      comparison (§6.3).
- [x] Declarations compile.
- [ ] Not checked: 4c's name of `func_800F4E5C` (the push out of a box)
      and of `_subaddieDll_entrypoint_7`; 5-0's name of `func_80103110`
      and `func_801065A4`.
