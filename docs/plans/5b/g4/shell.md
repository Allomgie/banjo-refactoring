# Plan: `actors::bosses::hag1::shell` — the mortar shell and its bomblets (from `ch/digger/bossshell.c`, decomp `dd255b2`; `hag1/shell.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

Two kinds of Grunty's shell volley (`attacks.md` C14):

- the **shell** (actor 0x4F3): Grunty spawns it at a machine bone with
  its anchor (the destination) and the bomblets' speed in its `Motion`;
  its first update aims a 45° ballistic arc at the anchor; it flies
  with an egg trail and gravity, and on reaching the anchor's height (or
  when shot) it explodes (particles, sound, camera shake, rumble, a
  light flash) and, on the animation's end, splits into four bomblets
  and is deleted;
- the **bomblet** (actor 0x4F4): runs along the ground for 1.75 s,
  explodes on hitting a wall or when shot, else fades out.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. The local block is `Motion`
(`anchor`, `speed`, `velocity`; R-motion).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdiggerbossshell_entrypoint_0`; the registry | – | the shell's descriptor `D_80800560` (§6.1) | – | – |
| C2 | `chdiggerbossshell_entrypoint_1`; the registry | – | the bomblet's descriptor `D_808005A8` (§6.1) | – | – |
| C3 | `func_80800018`; the shell's first-update slot | pitch, yaw, `velocity` | `dist` := the distance from the position to `anchor`; `height` := its height above the anchor; pitch 45; yaw := `yaw_towards(anchor)`; speed := the square root of dist² × 9800 / (dist + height); `velocity` from pitch, yaw, speed (order as the original, f32) | – | dist + height ≤ 0: the C's division and root give inf or NaN (kept, O1) |
| C4 | `func_808000B4`; the shell's update slot | position, `velocity`, rotation | state 1 → the egg trail (`_fxegg_entrypoint_5`, position, velocity, 1.0); position += velocity × frame time; below the anchor's height → the height clamped, C6 (and the frame goes on); `velocity.y` −= 9800 × frame time; pitch and yaw from the velocity (`func_800F1A88`); pitch += 90 | – | state 1 and other; the anchor's height crossed |
| C5 | `func_80800188`; the shell's message slot | – | `SHOT` → C6, 1; `AFTER_LOOP` (any event) → C8, then the shell deleted (`func_800FFAB0`), 1; others 0 | – | each message |
| C6 | `func_808001EC`; C4, C5 | – | the point 50 above; `create_from_script` (scale 1.4, count 1, the effects list's preset `generic_presets::explosion_script`); a quick sound there; `shakes::start_shake_at(world, ShakeAxis 0, 20, 0.9, position)`; the rumble (`rumble_mut().request_constant(0, 2.0, 0.25)`); 50 more up; C7(point); `set_collidable(false)`; `start_animation(2)`; `defer_message(0)` | – | [D] the shake's, rumble's and preset's floats are passed as their bit patterns from untyped calls (the values above) |
| C7 | `func_808002CC`; C6 | a light | a light (allocate), its position, colour (`ShellData::flash_colour`), range 600 to 1000, handed to the light fader (`_chlightfader_entrypoint_1`, 1.4, 5) | – | [D] declared `int`, returns nothing (unread); the floats as bit patterns |
| C8 | `func_80800330`; C5 | the bomblets | yaw := the yaw to the player (`func_8010CD28`; [D] called with no argument, the shell is in the first argument register) + the shell's `target_yaw` (+0x54, the `f32` field); the point := the position, its height at least 7500, then 60 up; four times: spawn `BOMBLET_ID` at the point with the yaw as `i32` (`spawn_at_point`; none → panic "shell: bomblet spawn failed", P1-11's guard as for Q-5b2-12, `digger/bossshell.c`:137), its scale := the shell's, its model 0x905 + i (`set_model`), its `Motion::speed` := the shell's; yaw := normalised (yaw + 90) | – | **O6:** the C returns its argument, which C5 deletes; the port returns nothing and C5 deletes its own actor |
| C9 | `func_8080044C`; the bomblet's first-update slot | `timer` | 1.75 | – | – |
| C10 | `func_8080045C`; the bomblet's update slot | – | state 1 → the move steps (`move_actor` with `MoveSteps` of the C's word 0x400005) report `MoveResult::HIT_WALL` (0x20) → C12; `step_timer(timer)` ran out → `start_fade_out_and_delete` | – | state 1 and other; a wall hit and the timer's end in the same frame (C12 deleted it: the fade then runs on a deleted actor; stage F's deferred delete decides, the specification avoids it) |
| C11 | `func_808004C8`; the bomblet's message slot | – | `SHOT` → C12, 1; others 0 | – | – |
| C12 | `func_80800504`; C10, C11 | – | `create_from_script` at the position (scale 1, count 3, `bomblet_particles`); `set_collidable(false)`; deleted | – | – |

Exceptions: O6 at C8. No O7 or O9 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the shell's and bomblet's local block | game state | `Motion` (`anchor` +0x18, `speed` +0x24, `velocity` +0x28) |
| actor +0x54, +0x58 | game state | `Actor::target_yaw: f32`, `timer` (5-0) |
| `D_80800560`, `D_808005A8` | initialised data | the two descriptors |
| `D_808005F0`, `D_80800600`, `D_8080060C` | initialised data | `ShellData` (T1) |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/shell.rs` (compiled).

- `ShellServices: ActorWorld + ContentWorld` with its bundle `ShellWorld` (§0.1 of `hag1.md`): the light list, the light fader, particles, the shake and rumble, the move steps, `spawn_egg_smoke`.
- `SHELL_ID` (0x4F3), `BOMBLET_ID` (0x4F4).
- **T1 `ShellData`**: the landing sound, the flash's colour, the
  bomblets' particles. Constants (p): gravity 9800, the pitch 45, the
  floor 7500, the bomblet's life 1.75, the first bomblet model 0x905.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdiggerbossshell_entrypoint_0` | `shell::info::<W>()` | ported | C1 |
| F2 | `chdiggerbossshell_entrypoint_1` | `shell::bomblet_info::<W>()` | ported | C2 |
| F3 | `func_80800018` | `shell::first_update` | ported | C3 |
| F4 | `func_808000B4` | `shell::update` | ported | C4 |
| F5 | `func_80800188` | `shell::on_message` | ported | C5 |
| F6 | `func_808001EC` | `shell::explode` | ported | C6 |
| F7 | `func_808002CC` | `shell::flash(world, &position)` | ported | C7 |
| F8 | `func_80800330` | `shell::split(world, actor)` | ported | C8 |
| F9 | `func_8080044C` | `shell::bomblet_first_update` | ported | C9 |
| F10 | `func_8080045C` | `shell::bomblet_update` | ported | C10 |
| F11 | `func_808004C8` | `shell::bomblet_on_message` | ported | C11 |
| F12 | `func_80800504` | `shell::bomblet_explode` | ported | C12 |

12 originals, all ported.

## 6. The cut

### 6.1 The descriptors

Both: update C4 / C10, the empty hook `do_nothing`, draw
`set_standard_draw`, handlers `damageable_handlers`, first update C3 /
C9, spawn `construct_from_argument`, message C5 / C11; the other words
as the descriptors (5-0's slots). No data block.

## 7. Idioms

- C4 goes on after C6 in the same frame (the velocity and rotation are
  still updated): kept.
- The shell explodes once by state: C6 starts animation 2, so C4's
  state test stops the flight.

## 8. Names

| Original | Name |
|---|---|
| actor 0x4F3, 0x4F4 | the **shell**, the **bomblet** |

## 9. For the specification and the adapter

- **State:** `Motion`, position, rotation, scale, model, state; the
  lights and the fader (4a); the camera shake and rumble (recorded
  calls).
- **Cases:** the arc to anchors above and below; the anchor's height
  crossed; `SHOT` in flight; the split with the floor at 7500 both
  ways; the bomblet's wall hit and timeout.

- **DEVIATIONS rows (P1-11 as for Q-5b2-12):** C8 "shell: bomblet spawn failed" (`digger/bossshell.c`:137): the C writes through each spawn's result without a test; the spawn returns null only for a kind without the standard constructor (`P1-11_CHECKS.md` §1). Guards never hit.

## 10. Considered and rejected

- **Returning the shell from C8** (as the C): O6, the caller has it.

## 11. Open questions

None of its own.

## 12. Checks

- [x] All 12 functions read in full; each once in §5.
- [x] No draw, stop or wrap.
- [x] Declarations compile.
- [ ] Not checked: the owner's name of `_fxegg_entrypoint_5`,
      `_fxgenlist_entrypoint_2`, `_chlightfader_entrypoint_1`,
      `func_800F1A88`.
