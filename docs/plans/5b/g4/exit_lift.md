# Plan: `actors::bosses::hag1::{exit_lift, interior, battery, follower}` — the arena's small kinds (from `ch/digger/bossdoor.c`, `ch/digger/bossinterior.c`, `ch/digger/bossbattery.c`, `ch/digger/bossdeflect.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

Four small kinds of the Hag 1 arena, one Rust file each:

- the **exit lift** (`bossdoor.c`): a part of the map's mesh (group 1 of
  scene layer 0) shifted down by its height. Grunty's defeat sends it
  `RAISE_LIFT`; it rises in 6 s, carrying the main player; standing on
  it with the button warps to Cauldron Keep (map 0x15D, exit 5) after
  sinking again (the direction corrected by the port, D-W5-113). The pod
  camera runs while it moves;
- the **interior** (`bossinterior.c`): the controller inside the digger.
  It shows the targets left (HUD 0x10B), plays the ambience, spawns one
  or two ground minions (5b-1's 0x131) at markers on `MAP_LOADED` and
  then sets them chasing the main player;
- the **battery** (`bossbattery.c`): zaps beside itself every 1.5 to
  3 s; when shot it explodes, sets its game flag (the portcullis
  switches' flag, P2-27; Q-5b4-3) and makes its linked actor
  uncollidable;
- the **follower** (`bossdeflect.c`, actor 0x4FF; module `follower`, not
  the mapping's `deflector`: P2-34 (b), a mapping move at the porting,
  P4-05; Q-5b4-6): sets its three size halfwords and does nothing else;
  the machine keeps it 300 above itself.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. States are `AnimationIndex`
constants (`state::…`), set with `start_animation`.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdiggerbossdoor_entrypoint_0`; registry | – | the descriptor `D_80800430` (§6.1) | – | – |
| C2 | `func_8080000C` (door); first-update slot | `height`; ids bits 8..0 | `height` 0; the entrance (`func_800EA090`) 6 → `height` −500; and the progress flag 0x43 (Grunty beaten) → C6, `RAISE_LIFT` sent to itself, the main player placed at its position (4c `place`), the pod shot (`_capod_entrypoint_21`, its marker, 0, 0x55, 0x2010), `pod_running` := true | – | entrance 6 and other; the flag both ways |
| C3 | `func_808000B0` (door); update slot | `height`, state, `timer`, `pod_running` | §6.2 | – | **states 1 to 4 and one other**; the timer's end |
| C4 | `func_808002A8` (door); on-remove slot | `pod_running` | running → the pod's end (`_capod_entrypoint_22`), false | – | – |
| C5 | `func_808002E8` (door); message slot | state, `timer` | `RAISE_LIFT` → in IDLE: RISING, `timer` 6; 1 (in any state); `ACTIVATED` → C6, 1; others 0 | – | `RAISE_LIFT` in each state |
| C6 | `func_80800370` (door); C2, C3, C5 | the map mesh | the scene's mesh groups for layer 0 (`SceneWorld::map_layer_mesh_groups`, `func_800BEA88`); present → `run_mesh_kernel(groups, 1, MeshKernel::AddPositionY(height as i16))` (D-W5-27, D-W5-72; this unit adds the variant; `hag1.md` §0.3 G2; Q-5b4-7) | – | no handle; [D] the C passes its marker as the callback's owner |
| C7 | `chdiggerbossdoor_entrypoint_1`; `_glid_entrypoint_0` from C6 | the vertices | **merged** into C6 as `MeshKernel::AddPositionY` (`hag1.md` §0.3 G2; Q-5b4-7): each vertex's y += the owner's height as `i16` (truncated) | – | – |
| C8 | `chdiggerbossinterior_entrypoint_0`; registry | – | the descriptor `D_80800230` | – | – |
| C9 | `func_8080000C` (interior); first-update slot | – | the theme's phase kept across the next map change (`Music::keep_theme_phase`, `func_800FE850`; the plan's former "the music stopped" was wrong) | – | – |
| C10 | `func_8080002C` (interior); update slot | `countdown` | HUD item 0x10B := 2 − the flags set of 0xA4F (`GameFlags::count_set(0xA4F, 2)`, `func_800DA980`; `ui::show_counter`); the ambience loop (no position); RELEASING and `countdown` 0 before its decrement → every 0x131 (`kit::find`) gets `ai::walker::target_main_player::<W, Walker>` (5b-1 U1); the countdown decremented in any case while RELEASING | **Wrap:** the countdown (four bits) goes from 0 to 15 (Q-5b4-13) | WAITING and RELEASING; the countdown at 0, 1, 15 |
| C11 | `func_808000F4` (interior); message slot | state, `countdown` | `MAP_LOADED` (0x49, P1-02) → C12(marker 0x32); flags set of 0xA4F > 0 → C12(0x33); `start_animation(RELEASING)`; `countdown` 1; 1; others 0 | – | the count 0 and more |
| C12 | `func_80800178` (interior); C11 | the minion | the marker's pose (`kit::marker`, 0x154, the marker id) found → spawn `actor_ids::GROUND_MINION` (5b-1's) at its position with its yaw as `i32` (`spawn_at_point`; none → panic "interior: minion spawn failed", P1-11's guard as for Q-5b2-12, `digger/bossinterior.c`:78); the minion's `landed` (5b-1's view, `pub(in crate::actors::bosses::hag1)`, P2-18; Q-5b4-4), behaviour bit 17 cleared (`set_in_snapshot(false)`; Q-5b4-8), variant 100, scale := the pose's, `spawn::set_lighting_options(world, minion, KindFlags(0x20002000), None)` | – | **O6:** the C returns its first argument (the interior), and C11 uses it as "the minion": the port returns nothing and C11 uses its own actor; marker not found |
| C13 | `chdiggerbossbattery_entrypoint_0`; registry | – | the descriptor `D_808002F0` | – | – |
| C14 | `func_8080000C` (battery); first-update slot | `home`, `timer` | `home` := the position; the position cleared to zero (`bt_core::math::vec3::clear`, `func_800EFD24`; the plan's former "dropped to the floor" was wrong); scale 0.25; `timer` := `next_float_in(1.5, 3.0)`; the flag `FIRST_FLAG` + variant set → deleted | **Draw:** one | [D] the scale is passed as its bit pattern from an untyped call (0.25); the flag both ways |
| C15 | `func_80800090` (battery); update slot | `timer` | the hum loop at `home`; `step_timer` out → the point := `home` moved 80 along the yaw ±90 (`chance(0.5)`; an absolute yaw, not the battery's), 300 up; `electric_zap(actor, &point)`; `timer` := `next_float_in(1.5, 3.0)` | **Draws:** two when the timer runs out | – |
| C16 | `func_80800170` (battery); message slot | the flag; the linked actor | §6.3 | **O9:** `EXPLODED` with a reply pointer whose actor is gone: the C passes NULL to the exploder (panic) | each message |
| C17 | `chdiggerbossdeflect_entrypoint_0`; registry | – | the descriptor `D_80800040` (draw `draw_nothing`) | – | – |
| C18 | `func_8080000C` (follower); first-update slot | actor +0x62, +0x68, +0x6A | `model_radius`, `vertex_radius`, `vertex_draw_radius` := 500 (main's named fields; Q-5b4-8) | – | – |
| C19 | `func_80800020` (follower); update slot | – | – | – | **dropped**: empty; the slot is `None` (main's pattern) |
| C20 | `func_80800028` (follower); message slot | – | replies 0 | – | **dropped**: the slot gets 5-0's "no message hook" (replies 0) |

Exceptions: O6 at C12; O9 at C16. No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the exit lift's local word 4 (+0x28) | game state | `ExitLiftLocal::height` (R-local) |
| ids +0x6C bits 8..0 | game state | `pod_running` (`ActorIds::kind_value`, as a flag) |
| presentation +0x78 bits 23..20 | game state | the interior's `countdown` (`PresentationFlags::kind_index`) |
| the battery's local words 0..2 | game state | `BatteryLocal::home` (R-local) |
| actor +0x62, +0x68, +0x6A | game state | the follower's sizes: `Actor::model_radius`, `vertex_radius`, `vertex_draw_radius` (Q-5b4-8) |
| `D_80800430`, `D_80800230`, `D_808002F0`, `D_80800040` | initialised data | the four descriptors |
| `D_80800478`, `D_80800278`, `D_80800338` | initialised data | `ExitLiftData::motor`, `InteriorData::ambience`, `BatteryData::hum` |
| the halfwords before `D_808002F0` | initialised data | `BatteryData::models` (each variant's model) |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/{exit_lift, interior, battery,
follower}.rs` (compiled).

- Services (`hag1.md` §0.1): `ExitLiftServices` (the mesh kernel, the
  pod camera, progress, warps) with `ExitLiftWorld`;
  `InteriorServices` (music, progress, the HUD counter, `kit::marker`)
  with `InteriorWorld: InteriorServices + WalkerWorld` (5b-1's walker
  library; the plan's former `ai::AiWorld` is 5b-1's
  `AiServices`/`WalkerWorld`); `Hag1BatteryServices` (music, the
  exploder, the fence's `electric_zap`) with its bundle `Hag1BatteryWorld`
  (D-W5-72); the follower
  none.
- **T1 `ExitLiftLocal { height }`**; states `IDLE` 1, `RISING` 2,
  `READY` 3, `SINKING` 4; `ExitLiftData`.
- Interior: 5b-1's `actor_ids::GROUND_MINION` (0x131; `hag1.md` §0.1); states `WAITING` 1, `RELEASING`
  2; `InteriorData`.
- **T4 `BatteryLocal { home }`**, `FIRST_FLAG` (0xA1D): a re-export of
  5a-1's `PORTCULLIS_SWITCH_FLAGS` (P) (`arch_grill.md`, the constant
  beside `GameFlag`, T8, that names the portcullis switches' flags:
  the switches' storage, P2-27; Q-5b4-3; round 2's D6, W-9); the
  battery adds its variant. `BatteryData { models, hum }`.
- Helpers without an original (p): `exit_lift::pod_running(world,
  actor) -> bool` (and its setter), `interior::countdown(world, actor)
  -> u8` (and its decrement).
- Constants (p): the lift's travel −500 and time 6, map 0x15D and exit
  5, the pod shots' words, the HUD items, flag 0xA4F, the markers 0x32
  and 0x33, the minions' variant 100, the battery's zap offsets.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdiggerbossdoor_entrypoint_0` | `exit_lift::info::<W>()` | ported | C1 |
| F2 | `func_8080000C_chdiggerbossdoor` | `exit_lift::first_update` | ported | C2 |
| F3 | `func_808000B0_chdiggerbossdoor` | `exit_lift::update` | ported | C3 |
| F4 | `func_808002A8_chdiggerbossdoor` | `exit_lift::on_remove` | ported | C4 |
| F5 | `func_808002E8_chdiggerbossdoor` | `exit_lift::on_message` | ported | C5 |
| F6 | `func_80800370_chdiggerbossdoor` | `exit_lift::shift_map` | ported | C6 |
| F7 | `chdiggerbossdoor_entrypoint_1` | the alias on the new kernel's function in `bt_render::model::mesh_kernels` (or on `exit_lift::shift_map`) | **merged** into F6 (`MeshKernel::AddPositionY`, `hag1.md` §0.3 G2; Q-5b4-7) | C7 |
| F8 | `chdiggerbossinterior_entrypoint_0` | `interior::info::<W>()` | ported | C8 |
| F9 | `func_8080000C_chdiggerbossinterior` | `interior::first_update` | ported | C9 |
| F10 | `func_8080002C_chdiggerbossinterior` | `interior::update` | ported | C10 |
| F11 | `func_808000F4_chdiggerbossinterior` | `interior::on_message` | ported | C11 |
| F12 | `func_80800178_chdiggerbossinterior` | `interior::spawn_minion(world, actor, marker)` | ported | C12 |
| F13 | `chdiggerbossbattery_entrypoint_0` | `battery::info::<W>()` | ported | C13 |
| F14 | `func_8080000C_chdiggerbossbattery` | `battery::first_update` | ported | C14 |
| F15 | `func_80800090_chdiggerbossbattery` | `battery::update` | ported | C15 |
| F16 | `func_80800170_chdiggerbossbattery` | `battery::on_message` | ported | C16 |
| F17 | `chdiggerbossdeflect_entrypoint_0` | `follower::info::<W>()` | ported | C17 |
| F18 | `func_8080000C_chdiggerbossdeflect` | `follower::first_update` | ported | C18 |
| F19 | `func_80800020_chdiggerbossdeflect` | an empty `fn` with its alias | **dropped**: empty update; the descriptor's slot is `None` (main's pattern, `talon_torpedo_wall`) (the alias rule of 2026-12-20: an empty `fn` carries `#[doc(alias)]`) | C19 |
| F20 | `func_80800028_chdiggerbossdeflect` | an empty `fn` with its alias | **dropped**: a message hook that replies 0; the slot is `None` (the alias rule of 2026-12-20: an empty `fn` carries `#[doc(alias)]`) | C20 |

20 originals: 17 ported, 1 merged, 2 dropped.

## 6. The cut

### 6.1 The descriptors

Each: its update, the empty hook `do_nothing`, the draw
(`set_standard_draw` for the lift and the interior, `draw_with_message_setup`
for the battery, `draw_nothing` for the follower), first update, spawn
`construct_from_argument`, message hook (none for the follower), the
lift's on-remove C4, the battery's handlers `damageable_handlers`; the
other words as the descriptors (5-0's slots). No data block.

### 6.2 The lift's update (C3)

`moving` false; the main player. RISING: `step_timer` out → the flag
0x43 set → the pod's end, `pod_running` false; `start_animation(READY)`;
else `moving`. `height` := `remap_cosine_eased` (`func_800F12D4`; eased, not linear) of the timer
over 0..6 onto 0..−500; the main player placed at the position plus
`height`. SINKING: out → the warp (`gcgoto`, 0x15D, exit 5),
`start_animation(IDLE)`; else `moving`; `height` := the remap onto
−500..0. READY: the player's status bit 28 (4c `func_800F55FC`), the
button (`EngineWorld`'s input, `func_80016B30(0, 1)` equal to 1) and
`func_800F4BB8(player, -1, 0)` (4c) → the pod shot (0x54, 0x10),
`start_animation(SINKING)`, `pod_running`, `timer` 6. Then the motor
loop with `moving`, C6.

### 6.3 The battery's message hook (C16)

`SHOT` → the point := `home` moved 400 back along the yaw, 80 down; the
flag `FIRST_FLAG` + variant set (`ProgressWorld`); the prop flag
(`func_8010A624`); the exploder at the point (`_chexploder_entrypoint_3`,
12); the jingle 14 (`func_800FC660`); the linked actor (`kit::find` by
the ids' link bits) found → `set_collidable(false)` on it; 1.
`EXPLODED` → the reply pointer's actor (`MessageReplies` pointer): the
exploder's settings 9 (1, 2), 15 (2, 1.0), 13 (1); 1. `ACTIVATED` →
`set_model(BatteryData::models[variant])`; 1. `PRE_DRAW` →
`standard_pre_draw`, mesh group 1 shown; 1. Others 0.

## 7. Idioms

- The lift's height is a float; the kernel adds it as `i16` (the C's
  conversion in the callback, C7).
- C12's O6: the C's "minion" variable in C11 is the interior itself
  (`start_animation` and the countdown are the interior's).

## 8. Names

| Original | Name |
|---|---|
| `bossdoor.c` | the **exit lift** |
| `bossinterior.c` | the **interior** (controller) |
| `bossbattery.c` | the **battery** |
| `bossdeflect.c` (actor 0x4FF) | the **follower**, module `hag1::follower` (P2-34 (b); Q-5b4-6) |
| ids +0x6C bits 8..0 | **pod running** |
| presentation bits 23..20 | the interior's **countdown** |

## 9. For the specification and the adapter

- **State:** the lift's height, state, timer, the pod flag; the map
  mesh's group (4b-4's adapter); the main player's position; the
  minions' fields; the battery's home, flag, linked actor's collision.
- **Cases:** each lift state with the timer before and at its end; the
  first update at entrance 6 with the flag both ways; the READY test's
  three conditions; the interior's countdown through 0 and the wrap
  (Q-5b4-13), with one and two minions; the battery's messages, with
  and without a linked actor.
- **Random:** C14, C15.
- **Panics (O9):** C16 `EXPLODED` without a live reply actor.

- **DEVIATIONS rows (P1-11 as for Q-5b2-12):** C12 "interior: minion spawn failed" (`digger/bossinterior.c`:78): the C writes through each spawn's result without a test; the spawn returns null only for a kind without the standard constructor (`P1-11_CHECKS.md` §1). Guards never hit.

## 10. Considered and rejected

- **Callbacks in the port** (C7): one kernel with an amount,
  `MeshKernel::AddPositionY(i16)` run by `ModelRenderWorld::run_mesh_kernel`
  (D-W5-27, D-W5-72; `hag1.md` §0.3 G2; Q-5b4-7).
- **The mapping's module name `deflector`** for 0x4FF: it is not one of
  the four 0x50A deflectors; renamed `follower` (P2-34 (b), P4-05).
- **Stubs for the follower's empty hooks** (C19, C20): the descriptor
  takes 5-0's `do_nothing` and no message hook.

## 11. Open questions

- **Q-5b4-13 (porter check, no owner). The interior's countdown
  wraps.** The C tests the four-bit countdown for 0 and decrements it
  in one expression; at 0 it becomes 15, so the minions get
  `target_main_player` every sixteenth frame after the first (the C's
  behaviour). Recommendation: keep (O1), a wrapping decrement of the
  four bits; the porter confirms the test-before-decrement order
  against the assembly.
  **Answered (2026-12-12, P2-11):** keep (O1): a wrapping decrement of
  the four bits, tested before the decrement; the porter confirms the
  order in the assembly.
- **PC-5b4-7 (plan check; D-W5-27). The form of the two mesh kernels**
  (this plan's exit lift and `machine.md`'s treads). Each callback adds
  one amount read before the call (the height to the vertices' y, the
  shift to their texture t); main's kernels are closed `MeshKernel`
  variants. Recommendation: `MeshKernel::AddPositionY(i16)` and
  `MeshKernel::AddTextureT(i16)`, each with a kernel function in
  `bt_render::model::mesh_kernels` that carries the callback's alias.
  **Answered (provisional, D-W5-72, 2026-12-22):** as applied; this unit
  adds `AddPositionY` (C6, C7), the machine unit `AddTextureT`
  (`machine.md` C31, C33).

## 12. Checks

- [x] All 20 functions read in full; each once in §5.
- [x] Draws C14, C15; wrap C10; stop (panic) C16.
- [x] Declarations compile.
- [ ] Not checked: 4d's names of the pod camera's entries 21 and 22 and
      of the exploder's entries; 4c's `func_800F55FC`, `func_800F4BB8`.
