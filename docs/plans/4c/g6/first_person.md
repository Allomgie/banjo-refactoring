# Plan: `abilities::first_person`, `eggs::aim`, `eggs::cursor`, `eggs::firing`, `eggs::spawn` (from `overlays/ba/fpctrl.c`, `ba/egg/aim.c`, `ba/egg/cursor.c`, `ba/egg/fire.c`, `ba/egg/setup.c`; decomp `dd255b2`)

Unit U3 of group 4c-6. Read `abilities.md` §0 first. `eggs::firing` is
the mapping's `eggs::fire` part from `ba/egg/fire.c` (Q-4c6-2).

## 0. The boundary with 4d's S5 (`player::states::first_person`, `bs/firstp.c`) — fixed

4d §3.5 holds it open for this plan. **This unit owns the first person's
control block (+0x90) and its mode (off, available, active), the look
sub-modes (look, egg aim), the field of view, the egg cursor (+0x68), the
firing (+0x6C) and the spawn (+0x70).** S5 owns the first-person states,
their memory (`FirstPersonMemory`, T14 of 4d), the movement, the combat
and the view model. Nothing of S5's state moves into group 6's blocks;
4d's T14 and methods stay as 4d declares them.

- **S5 calls in this unit (directly: S5 may name `PlayersState`):**
  `first_person::set_mode` (`_bafpctrl_entrypoint_14`, F17),
  `EggCursor::position`, `set_position`, `set_mode`, `is_active`,
  `pulse` (`_baeggcursor_entrypoint_3`, `_10`, `_7`, `_9`, `_8`),
  `spawn::spawn_now`, `defer_spawn_hook` (`_baeggsetup_entrypoint_3`,
  `_7`); in U1: `set_unlimited_eggs`, `EggSelection::selected`,
  `cycle_egg`, `egg_supply`, `spend_egg`, `EggSelection::set_option`, and
  the deathmatch's `cycle_deathmatch_egg`, `egg_of_item`, `change_ammo`,
  `shown_egg`, `set_deathmatch_unlimited`, `deathmatch_count`,
  `set_ammo`; in U4: `egg_kind_of_marker` (`sueggmisc_2`), `egg_impact`
  (`suegg_6`), `egg_hit_kind` (`gcegg_7`).
- **This unit and U4 call in S5 (through 4d's traits):**
  `PlayerStatesWorld::clamp_look_pitch` (`_bsdronelook_entrypoint_2`, F5,
  F22) and `first_person_aim_values` (`_bsfirstp_entrypoint_7`, U4).
  4d's `CameraWorld` methods `_ncba1p_entrypoint_6/7/8/10/11/12` are the
  first-person camera's (4b-3 / 4d L1), called as declared.
- **Who drives what:** 4c-3's state machine runs `update_first_person`
  (F16) as the component 7 update (`_bafpctrl_entrypoint_15`) and the
  lifecycle steps; S5's states enter and leave the mode through F17 and
  the guarded forms F18 to F20.

## 1. Summary

The first-person control: the mode (off, available, active), entering
and leaving the view (camera, sounds, flags), looking with the stick or
following the body, the zoom of the field of view, and the switch into
egg aiming; the egg aim (the cursor follows the stick, the camera turns at
the screen's edges, B fires); the cursor's sprite and its animations; the
firing's state machine (bursts, cooldowns, the follow-up sounds) and the
shot's ray; and the egg spawn (laid from the rear, shot from the beak,
fired in the first person), deferred one frame.

Shape: four blocks with level-1 methods; level-4 functions for the rest.
The spawn hands a kind to U5's launch functions through one `match`
(F33).

## 2. Contract (ids C…)

No stop point, no wrap unless a row says so. Random: C30 only.

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | the five size functions (`bafpctrl_0`, `baeggaim_0`, `baeggcursor_0`, `baeggfire_0`, `baeggsetup_0`) | – | – | – | dropped |
| C2 | `func_80800008_bafpctrl` (C14) | options, allowed | button 12 pressed, allowed and option `NO_EXIT` clear → true; else in water: `func_8008FD48` = 1 and not `func_8008FF94` → true; else on land, when `func_8008DF8C(0x19)` is false: whether the mode is `OFF`; otherwise false | the C's `if` chain | each branch |
| C3 | `func_808000DC_bafpctrl`, `func_80800114_bafpctrl` (C11, C14) | field of view | `DC`: fov := the argument, the view's zoom (`func_800C51A4` of `func_800A4C68`). `114`: nothing with flag 0x3A, or flag 0x2E or ability 0x2B absent; buttons 10/13 widen/narrow by the code's step within the code's bounds; the zoom from the half angle's tangent | the bounds strict as the C | fov at 40 and 5.21 ±1 ulp |
| C4 | `func_8080022C_bafpctrl`, `func_808002A4_bafpctrl`, `func_808003BC_bafpctrl` (C14) | camera angles, yaw ideal | `22C` the body's rotation → the camera; `2A4` (camera state 2 only) stick look: rate = C9 × 90 × frame time, pitch through `clamp_look_pitch` unless flag 0x25; yaw ideal; `3BC` yaw ideal from the camera | the float order (R-4.5a) | camera state 2 and not |
| C5 | `func_80800424_bafpctrl` (C6, C7, C14) | sub-mode, aim armed, aim entered | leaving 0: entered := 0; leaving 2 (to 1: the aim's exit sound record); C21 leave; store; entering 2: the second and later times the enter sound, else entered += 1; C21 enter; entering 1: armed from the transformation's ability (0x1B Kazooie-alone?, 0x1F, 0x16 by `current_is` classes 9, 0xB, neither) when coming from 0 and option `NO_AIM` clear | the order as the C | each class × ability × previous |
| C6 | `func_8080064C_bafpctrl` (C17) | flags 0x24, 0x25, 0x2E, 0x17, 0x3A | the leave sound unless `func_8009CC68`; `func_80110C2C` (the camera's pop); the five flags cleared; C5(0); C3 `DC`(1, 40) | this order | – |
| C7 | `func_80800704_bafpctrl` (C17) | options, flag 0x25 | the enter sound unless option `QUIET`; `func_80110BF0`; the eye point (C8) to the camera; angles: towards the drone's point (flag 0x25: `func_80099A7C`, `Drone::set_point_24`, `func_800A516C`) or the body's yaw turned round; yaw ideal; with `QUIET` the yaw applied and the camera's float +0x48 := 0.01; flag 0x17; sub-mode := 0; C5(1) | this order | flag and option on/off |
| C8 | `func_808005FC_bafpctrl`, `func_808008CC_bafpctrl`, `func_80800880_bafpctrl` (C7, C14) | – | `5FC`: anchor 5 (`func_800F3BD0`) moved forward along the yaw; O6 → returns the point. `8CC`: C8 → camera position. `880`: option `FIXED_ANGLES` → the stored angles to the camera (**[D]** a third argument, the player, passed and ignored) | – | – |
| C9 | `bafpctrl_entrypoint_3` (8 callers: 4d, U3) | fov | `func_800F10B4` (fov from 10..40 to 0.2..1) | **[D]** K&R without `return`: the mapped value is left in `$f0` and the callers use it: returns it (4c §5.4.1 marks it) | fov 10, 40 ±1 ulp |
| C10 | `func_80800904_bafpctrl`, `func_80800E30_bafpctrl` (C14, C16) | allowed, options | `904`: button 11 pressed, ability 0x16, allowed, `NO_AIM` clear. `E30`: button 12 pressed, allowed, `can_interact`, camera state not 3 | `&&` short-circuit as the C | each |
| C11 | `func_80800970_bafpctrl` (C16, 55 lines) | sub-mode, armed, follows body, flag 0x24 | sub-mode 1: arm on C10 `904` or flag 0x24; armed and cursor mode 1 and camera float +0x48 below 0.25 → C5(2); else exit (C2 with camera state 2) → result 1; else (allowed) look (C4 by `follows_body`), C8 `880`, `8CC`. Sub-mode 2: U1 `show_current_egg_count`; C10 `904` and cursor mode 2 → exit (flag 0x24) or C5(1); else C2 → 1; else (allowed) C4, C8, C22. Then C3 `114` | `bool` (1: leave the view) | camera float 0.25 ±1 ulp; each branch |
| C12 | `bafpctrl_entrypoint_1`, `_2`, `_4`, `_5`, `_6` (U3 aim, 4c-2, 4c-3, 4d) | the bytes | – | as they are; `_5` sub-mode = 2 | – |
| C13 | `bafpctrl_entrypoint_9`, `_10`, `_11`, `_12`, `_13` (4c-2 `ba/fly`, `ba/swim`, 4d) | +0x11, +0x12, options, angles, allowed | `_12` **[D]**: the copy's source is the caller's second argument (4c §5.4.1's `set_vector_04`); `_13` then the cursor's `enabled` (C26) | `_12` **[D]** `int` without `return`: void | – |
| C14 | `bafpctrl_entrypoint_7`, `_8` (lifecycle free, init) | all | `_7` nothing. `_8`: mode := 0, C17(1), angles zeroed, options := 0, +0x11 := 0, +0x12 := 0, C13 `_13`(1), fov := 40 | this order | – |
| C15 | `bafpctrl_entrypoint_14` (`set_mode`; C14, C16 to C20, 4d) | mode | from 1 to 1: nothing; from 3: C6; store; 1: +0x11, +0x12, options := 0, component 7 off; 2: component 7 on; 3: on, C7 | other modes: stored only | each pair of 0..3 |
| C16 | `bafpctrl_entrypoint_15` (component 7's update) | mode | 2: C10 `E30` (**[D]** called without arguments: the player in the register) → C15(3); **falls through** to 1's `return` (as the C, no effect); 3: C11 (**[D]** likewise) → C15(2) | – | each |
| C17 | `_16`, `_17`, `_19` (the guarded forms; 4c-2, 4c-3, 4d) | allowed, mode | `_16`: allowed and mode not 3 → C15 with **no mode** (**[D]**: the second register is the caller's; the porter reads the two callers (`ba/swim`, `bs/drone/look`) in `oracle_build/us` and passes what they leave there as an explicit parameter; where no caller defines it, the port panics per §E: Q-4c6-16, P2-01); `_17`: allowed → C15(1); `_19`: mode 3 (`_4` **[D]** without arguments) → C15(1), `func_800A3544(0)`, `func_8009337C(1)`, `func_800A4EC8`, `reset_player_camera_from_view` | – | – |
| C18 | `bafpctrl_entrypoint_18` (4d `bs/beefly`, `bs/sub`) | – | on: C15(2), +0x11 := 1, +0x12 := 1, egg options `NO_CYCLE`, `NO_COUNT_POPUP` set; off: C15(1), the two options cleared | **[D]** `int` without `return`: void | on/off |
| C19 | `func_80800008_baeggaim`, `func_808000B4_baeggaim` (C22) | cursor x, y | `08`: `truncate_to_i32(frame steps × 5)` iterations of value += limited(difference × 0.04, speed) | the loop count truncated; the order as the C | steps 0.19, 0.2, 0.21 |
| C20 | `func_80800170_baeggaim`, `func_80800264_baeggaim` (C22) | camera angles | `170`: the edge distances (the code's four edges), mapped (`func_800F1344`); O6 → returns the pair. `264`: yaw += turn × frame time; pitch too unless flag 0x3A, clamped (`clamp_look_pitch`); roll 0 | edges strict as the C | cursor at each edge ±1 ulp |
| C21 | `baeggaim_entrypoint_1`, `_2` (C5) | – | cursor mode 4, C29 `_4`; cursor mode 3, C29 `_5` | – | – |
| C22 | `baeggaim_entrypoint_3` (C11) | +0x12, +0x11, flag 0x2E, the selection | `_2` (**[D]** without arguments) clear → U1 `show_current_egg_count`; C19; C20 unless flag 0x2E or `follows_body`; fire: the golden kind (7) while B is held, others on a press; fire and +0x12 clear and U1 `can_fire_egg` → C31 `_7`; C30 `_6` | – | kind 7 and others; held/pressed |
| C23 | `func_80800000_baeggcursor` (C27) | – | – | the curve of an index (ROM content, O14: `&[CurvePoint]`) | index beyond the table: panic (N-1) |
| C24 | `baeggcursor_entrypoint_1` (4c-2's draw list) | the block | the pane (`func_800A89F8`, `func_800A4C68`), `func_800A9C98`; sprite scale, alpha, two modes, the position ×4 (`truncate_to_i32`), the sprite of asset 0x64E | drawn only on the player's own pane, visible, enabled | each test |
| C25 | `_2`, `_3`, `_6`, `_10` (U3, S5) | mode, x, y, enabled | – | `_3` O6 → `(f32, f32)` | – |
| C26 | `baeggcursor_entrypoint_7` (`set_mode`; 4d, U3), `_4`, `_5` (lifecycle free, init) | all | leaving 0: visible 0, enabled 1; leaving 1: visible 1, alpha 0x78; leaving 3: alpha 0x78; store; entering 0/1: component 8 off, visible cleared if set; 2: on, scale 1, alpha 0x78; 3: on, timer 0.3, position the screen's centre, scale 16, alpha 0; 4: on, timer 0.2; 5: on, timer 0, curve 0. `_5` mode byte := 0 first | **[D]** `int` without `return`: void | each pair |
| C27 | `baeggcursor_entrypoint_11` (lifecycle update) | timer, scale, alpha, curve | 3: scale in two pieces, alpha; timer down (`func_800D9078`) → mode 2. 4: scale, alpha; → mode 1. 5: the curve walk (stops at the first point whose time is above the timer, or at a point of value 0 → mode 2), scale between the two points, timer up (`func_800D91B8`) | the walk reads the point **before** the one it stops at: the first point → beside the curve: panic `"egg cursor: curve before its first point"` (N-2, glitch candidate: only if the curve's first time is above 0) | timer at each point's time ±1 ulp |
| C28 | `_8`, `_9` (C31, 4d `ba/bee`, `ba/sub`, `ba/washer`, S5) | mode | `_9`: mode not 0, 1, 4; `_8`: then mode 5 | – | each mode |
| C29 | `baeggfire_entrypoint_4`, `_5`, `_8`, `_7`, `_3` (C21, C22, U1, 4c-2, 4d, S5) | the block | `_4` `PlayerSounds::set_positional(1)`; `_5` cooldown, request, state := 0, C30 state 1, positional 0, queues cleared; `_8` state ≥ 2; `_7` request := 1; `_3` (`shot_ray`): the cursor (or the screen's centre in cursor mode 1), unprojected (`func_800C5008`, `func_800C4E58`) at depth 100, the camera's position (`func_800A4CE8`), the direction normalised | `_3` O6 → `(origin, direction)` (interface) | cursor mode 1 and others |
| C30 | `func_80800008_baeggfire`, `func_80800040_baeggfire`, `func_808000B8_baeggfire`, `func_80800180_baeggfire`, `func_80800250_baeggfire` (C31) | queues, state, cooldown, burst | `08` (K&R; **[D]** called with a third argument, ignored): kind 1 → the launch-sound queue +1, else the kind-sound queue +1. `B8`: when no timer runs: the launch queue first (a 0.25 s timer to C32 `_1`, C34 `_10`), else the kind queue (0.17 s to `_2`, C34 `_8`). `180`: state and its cooldown (2: the shot table's rapid byte → the short or long value). `250`: kind (taken at the burst's start), burst size, queue, state 2 or 4; burst count; request := 0; C29 `_3`; the spawn point 100 along the ray; speed 5000 for the golden kind, else 3000; C33 `_6`; C28 `_8`; sound 0x43 | the C's order; the `u8` queues wrap at 256 (`wrapping_add`) | burst 1 and more; rapid on/off; burst count at size − 1 |
| C31 | `baeggfire_entrypoint_6` (C22) | state, cooldown, request | `B8`; 1: fire on request; 2: cooldown done → 3; 3: done → 1, then fire on request (the same frame); 4: done → 1 | – | cooldown at 0 |
| C32 | `baeggfire_entrypoint_1`, `_2` (timed callbacks, I19) | the timer flag, queue | `Players::get` (**[D]** called without arguments: the slot is the callback's argument in the register); `_1`: flag := 0, kind queue +1; `_2`: flag := 0 | – | – |
| C33 | `baeggsetup_entrypoint_1` to `_6` (S5, 4d egg states, C30) | the spawn block | `_2` (rear) and `_5` (beak): U1 `spend_egg` (**[D]**: the kind is the caller's second argument in the register), position + height, a point ahead (`_2`: behind, yaw turned round), velocity (`_2`: **random** yaw jitter then **random** vertical speed, in this order; `_5`: forward, vertical 0), stored, deferred (4a `DeferredCalls`) to `_1` (`_2`) or `_4` (`_5`). `_6`: spend (**[D]** without arguments: player and kind in the registers), store the given vectors, defer `_4`. `_1`: `Players::get` (**[D]**), the launch of the laid way per kind (no proximity: kind 6 spawns nothing); `_3`: the fired way per kind (proximity included); `_4`: `_3` from the block. The clockwork kind first calls `TransformationsWorld` `_bababykaz_entrypoint_13` and passes "not in a drone state" (`func_80800008_baeggsetup`) | kinds outside 1 to 7: nothing | each kind × way |
| C34 | `baeggsetup_entrypoint_7`, `_8`, `_9`, `_10` (S5; 4d egg states; C30) | – | `_7`: defers S5's hook with the slot (**[D]** `s32` without `return`: void). `_8`: the kind's sound id (code literals per kind; none for others), `func_8009DAAC` (the transformation's variant, in/out), the sound's volume, pitch, id, then the record `D_80800860` at the position (`func_8010D930`); `_9` the same with the laying sound; `_10` the launch sound | – | each kind |

**Exceptions.** O6: C8 `5FC`, C20 `170`, C25 `_3`, C29 `_3` return
their outputs; C19 `B4` returns the cursor pair. O7: C30 `250` keeps the
order of its stores; C26's leave/enter order. **DEVIATIONS:** N-1, N-2;
G-1: C16's fall-through from mode 2 into 1's `return` (no effect;
noted).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x90 (0x1C) | game state | `FirstPerson` (T1) |
| +0x60 (4 bytes) | read by nothing (`_baeggaim_entrypoint_0` gives the size; no function reads or writes it) | `EggAim` (T2), empty [O10: not ported; the adapter `allow`s the 4 bytes] |
| +0x68 (0x1C) | game state | `EggCursor` (T3) |
| +0x6C (0x14) | game state | `EggFire` (T4) |
| +0x70 (0x28) | game state (written by the launch, read by the deferred spawn one frame later) | `EggSpawn` (T5) |
| `D_80800690_baeggcursor` | initialised data | `CursorCurves` (T6), ROM content |
| `D_808010A0` to `D_808010D0` (`bafpctrl`), `D_80800860_baeggsetup` | initialised data (sound records) | ROM content, passed to the sound call as they are |

## 4. Types (ids T…)

```rust
/// T1. +0x90 (0x1C bytes).
pub struct FirstPerson {
    pub options: FirstPersonOptions, // +0x00 [O3, R-bit: callers set and clear masks]
    pub fixed_angles: Vec3,          // +0x04: the camera's angles while `FIXED_ANGLES`
    pub mode: FirstPersonMode,       // +0x10 (T23)
    pub follows_body: u8,            // +0x11 [O1 not proved: `_9` stores its argument]
    pub eggs_blocked: u8,            // +0x12 [likewise, `_10`]
    pub allowed: u8,                 // +0x13 [likewise, `_13`]
    pub view: FirstPersonView,       // +0x14 [O2: closed: literals 0, 1, 2]
    pub aim_armed: bool,             // +0x15 [O1: literals]
    pub aim_entered: u8,             // +0x16 (incremented once)
    pub field_of_view: f32,          // +0x18
}
pub struct FirstPersonOptions(pub u32);
impl FirstPersonOptions { pub const FIXED_ANGLES: Self = Self(1); pub const NO_EXIT: Self = Self(2); pub const NO_AIM: Self = Self(4); pub const QUIET: Self = Self(8); }
#[repr(u8)] pub enum FirstPersonView { None = 0, Look = 1, EggAim = 2 }
impl FirstPersonMode { pub const UNSET: Self = Self(0); pub const OFF: Self = Self(1); pub const AVAILABLE: Self = Self(2); pub const ACTIVE: Self = Self(3); }
/// T2. +0x60: nothing reads it.
pub struct EggAim;
/// T3. +0x68 (0x1C bytes).
pub struct EggCursor {
    pub x: f32, pub y: f32,     // +0x00, +0x04 (screen units of 320 × 240 / 4 as the C)
    pub visible: bool,          // +0x08 [O1]
    pub mode: EggCursorMode,    // +0x09 [O2: closed: every writer is `set_mode` with a literal]
    pub enabled: u8,            // +0x0A [O1 not proved: `_6` stores its argument]
    pub timer: f32,             // +0x0C
    pub curve: u8,              // +0x10: index into `CursorCurves`
    pub alpha: i32,             // +0x14
    pub scale: f32,             // +0x18
}
#[repr(u8)] pub enum EggCursorMode { Off = 0, Idle = 1, Aiming = 2, Opening = 3, Closing = 4, Pulse = 5 }
/// T4. +0x6C (0x14 bytes).
pub struct EggFire {
    pub cooldown: f32,           // +0x00
    pub burst_count: i32,        // +0x04
    pub state: EggFireState,     // +0x08 (an `s32` in the original)
    pub requested: bool,         // +0x0C [O1: literals; tested]
    pub kind: EggKind,           // +0x10: the burst's kind
    pub kind_sounds: u8,         // +0x11: queued kind sounds
    pub launch_sounds: u8,       // +0x12: queued launch sounds
    pub sound_timer_running: bool, // +0x13 [O1]
}
pub struct EggFireState(pub i32); // 0 reset, 1 ready, 2 between shots, 3 short wait, 4 long wait [O2: `_5` stores 0, the rest literals; kept a newtype for the word]
/// T5. +0x70 (0x28 bytes).
pub struct EggSpawn { pub origin: Vec3, pub position: Vec3, pub velocity: Vec3, pub kind: EggKind }
/// T6. ROM content.
pub struct CursorCurves(pub Vec<Vec<CurvePoint>>);
pub struct CurvePoint { pub time: f32, pub value: f32 }
/// The two ways an egg leaves the player (U5's launch functions).
pub enum LaunchWay { Laid, Fired }
```

Catalogue: T1 to T6 (origin the blocks and `D_80800690_baeggcursor`),
`FirstPersonMode` constants (T23's). The cursor's screen constants,
the edges and speeds are literals of the code (not data).

## 5. Functions (ids F…)

All fixed unless marked (P). `ViewBounds = PlayersState + PlayerInputWorld
+ CameraWorld + PlayerStatesWorld + SfxWorld + StateMachineWorld`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | the five size functions | – | dropped | C1 |
| F2 | `func_80800008_bafpctrl` | `fn wants_exit<W>(…) -> bool` (private) | ported | C2 |
| F3 | `func_808000DC_bafpctrl`, `func_80800114_bafpctrl` | `fn set_field_of_view<W>(…, zoom: f32, fov: f32)`, `fn update_zoom<W>(…)` | ported | C3 |
| F4 | `func_8080022C_bafpctrl` | `fn follow_body<W>(…)` | ported | C4 |
| F5 | `func_808002A4_bafpctrl`, `func_808003BC_bafpctrl` | `fn look_with_stick<W>(…)`, `fn face_camera<W>(…)` | ported | C4 |
| F6 | `func_80800424_bafpctrl` | `fn set_view<W>(…, view: FirstPersonView)` | ported | C5 |
| F7 | `func_8080064C_bafpctrl`, `func_80800704_bafpctrl` | `fn leave_view<W>(…)`, `fn enter_view<W>(…)` | ported | C6, C7 |
| F8 | `func_808005FC_bafpctrl`, `func_808008CC_bafpctrl`, `func_80800880_bafpctrl` | `fn eye_point<W>(…) -> Vec3`, `fn place_camera<W>(…)`, `fn apply_fixed_angles<W>(…)` | ported [O6, D] | C8 |
| F9 | `bafpctrl_entrypoint_3` | `FirstPerson::look_scale(&self) -> f32` (interface) | ported [D] | C9 |
| F10 | `func_80800904_bafpctrl`, `func_80800E30_bafpctrl` | `fn wants_aim<W>(…) -> bool`, `fn wants_view<W>(…) -> bool` | ported | C10 |
| F11 | `func_80800970_bafpctrl` | `fn update_view<W>(…) -> bool`; helpers `fn update_look<W>(…) -> bool`, `fn update_egg_aim<W>(…) -> bool` (one per sub-mode, then the zoom) | ported | C11 |
| F12 | `bafpctrl_entrypoint_1`, `_2`, `_4`, `_5`, `_6` | `FirstPerson::follows_body`, `eggs_blocked`, `mode` (interface), `is_aiming_eggs` (interface, renamed from `is_zooming`: Q-4c6-12, P2-76), `allowed` (field reads; the methods for 4c-2/4d) | ported (level 1) | C12 |
| F13 | `_9`, `_10`, `_11`, `_12` | `set_follows_body(u8)` (interface, renamed from `set_byte_11`: Q-4c6-12, P2-76), `set_eggs_blocked(u8)`, `set_options(mask: u32, on: bool)` (interface), `set_fixed_angles(&Vec3)` (interface, renamed from `set_vector_04`, P2-76) | ported (level 1) [D] | C13 |
| F14 | `_13` | `allow_first_person<W>(world, player, allowed: i32)` (interface) | ported | C13 |
| F15 | `_7`, `_8` | `free_first_person` (empty step), `init_first_person` | ported | C14 |
| F16 | `_15` | `update_first_person<W>(world, player)` (component 7) | ported [D] | C16 |
| F17 | `_14` | `set_first_person<W>(world, player, mode: FirstPersonMode)` (interface) | ported | C15 |
| F18 | `_16` | `first_person_on_if_allowed<W>(world, player, mode: FirstPersonMode)` (P; the mode the K&R call leaves in the register, explicit, P2-01) | ported [D] | C17 |
| F19 | `_17`, `_19` | `first_person_off_if_allowed<W>`, `first_person_off_if_active<W>` (P) | ported [D] | C17 |
| F20 | `_18` | `set_first_person_ride<W>(world, player, on: bool)` (P: the bee's flight and the sub) | ported [D] | C18 |
| F21 | `func_80800008_baeggaim`, `func_808000B4_baeggaim` | `fn ease<W: EngineWorld>(world: &W, value: f32, target: f32, speed: f32) -> f32`, `fn steer_cursor<W>(…) -> (f32, f32)` | ported [O6] | C19 |
| F22 | `func_80800170_baeggaim`, `func_80800264_baeggaim` | `fn edge_turn(x: f32, y: f32, scale: f32) -> (f32, f32)`, `fn turn_at_edges<W>(…, x: f32, y: f32)` | ported [O6] | C20 |
| F23 | `baeggaim_entrypoint_1`, `_2`, `_3` | `leave_egg_aim<W>`, `enter_egg_aim<W>`, `update_egg_aim<W>` (the module `eggs::aim`) | ported [D] | C21, C22 |
| F24 | `func_80800000_baeggcursor` | `CursorCurves::curve(&self, index: u8) -> &[CurvePoint]` | ported [O14] | C23 |
| F25 | `baeggcursor_entrypoint_1` | `draw_egg_cursor<W>(world, player)` (the draw list's step) | ported | C24 |
| F26 | `_2`, `_3`, `_6`, `_10` | `EggCursor::mode`, `position(&self) -> (f32, f32)`, `set_enabled(u8)`, `set_position(x: f32, y: f32)` | ported (level 1) [O6] | C25 |
| F27 | `_7`, `_4`, `_5` | `set_egg_cursor_mode<W>(world, player, mode: EggCursorMode)`, `free_egg_cursor`, `init_egg_cursor` | ported [D] | C26 |
| F28 | `_11` | `update_egg_cursor<W>(world, player)` | ported | C27 |
| F29 | `_8`, `_9` | `pulse_egg_cursor<W>`, `EggCursor::is_active(&self) -> bool` | ported | C28 |
| F30 | `baeggfire_entrypoint_3` | `shot_ray<W>(world, player) -> (Vec3, Vec3)` (interface) | ported [O6] | C29 |
| F31 | `_4`, `_5`, `_7`, `_8` | `leave_firing`, `enter_firing`, `EggFire::request(&mut self)`, `EggFire::shot_pending(&self) -> bool` | ported | C29 |
| F32 | `func_80800008_baeggfire`, `func_80800040_baeggfire` | `EggFire::queue_sound(&mut self, launch: bool)`, `EggFire::clear_queues(&mut self)` | ported (level 1) [D] | C30 |
| F33 | `func_808000B8_baeggfire`, `func_80800180_baeggfire`, `func_80800250_baeggfire` | `fn pump_sounds<W>(…)`, `fn set_fire_state<W>(…, state: EggFireState)`, `fn fire_egg<W>(…)` | ported | C30 |
| F34 | `baeggfire_entrypoint_6` | `update_firing<W>(world, player)` | ported | C31 |
| F35 | `baeggfire_entrypoint_1`, `_2` | `launch_sound_done<W>(world: &mut W, slot: i32)`, `kind_sound_done<W>(world: &mut W, slot: i32)` (timed-call hooks, `fn(&mut W, i32)`) | ported [D] | C32 |
| F36 | `func_80800008_baeggsetup` | `fn controls_clockwork<W>(…) -> bool` (private: not in a drone state) | ported | C33 |
| F37 | `baeggsetup_entrypoint_1`, `_3`, `_4` | `spawn_laid_egg<W>(world, slot: i32)` (deferred hook), `spawn_now<W>(world, slot: i32, kind: EggKind, origin: &Vec3, position: &Vec3, velocity: &Vec3)`, `spawn_fired_egg<W>(world, slot: i32)` (deferred hook); shared `fn spawn_egg<W>(…, way: LaunchWay, …)` (the one `match` over the kinds) | ported (copies that differ: the way and the proximity arm) | C33 |
| F38 | `baeggsetup_entrypoint_2`, `_5`, `_6` | `lay_egg<W>(world, player, kind: EggKind, height: f32, distance: f32)`, `shoot_egg<W>(…same)`, `fire_egg_from<W>(world, player, kind, origin: &Vec3, position: &Vec3, velocity: &Vec3)`; shared `fn store_and_defer<W>(…, hook: DeferredHook<W>)` | ported [D] (copies that differ: direction, random, speed) | C33 |
| F39 | `baeggsetup_entrypoint_7` | `defer_spawn_hook<W>(world, player, hook: DeferredHook<W>)` | ported [D] | C34 |
| F40 | `baeggsetup_entrypoint_8`, `_9`, `_10` | `play_kind_sound<W>(world, player, kind: EggKind)`, `play_laying_sound<W>`, `play_launch_sound<W>`; shared `fn play_egg_sound<W>(…, id: i32, volume: f32, pitch: i32)` | ported (copies that differ: id, volume, pitch) | C34 |

82 entries: 5 dropped, 77 ported (the accessors of F12, F13, F26 as
methods). R-outside (callers outside the player): 4c-2's draw list and
`ba/fly`, `ba/swim` are the player's own; none.

## 6. The cut

- `first_person.rs` (`abilities::first_person`): T1, F2 to F20.
- `eggs/aim.rs`: T2, F21 to F23. `eggs/cursor.rs`: T3, T6, F24 to F29.
  `eggs/firing.rs` (Q-4c6-2): T4, F30 to F35. `eggs/spawn.rs`: T5,
  `LaunchWay`, F36 to F40.
- F11 (55 lines) splits by sub-mode (§5). C33's six entry points share
  `store_and_defer` and `spawn_egg`; C34's three `play_egg_sound`.
- The kind `match` (F37's `spawn_egg`) is the only place that names the
  egg kinds' launch functions (U5's `plain::launch(kind, way, …)`,
  `clockwork::launch`, `proximity::launch`).

## 7. Idioms

- F21's loop: the bound (the frame steps × 5, truncated) is re-read in
  every test of the condition, as the C is written; the porter reads the
  site in `oracle_build/us` and ports what the assembly shows (Q-4c6-17, P2-01). `ease` therefore takes the world's frame
  time, not a precomputed count.
- F28's curve walk: an index loop that stops at the first point past the
  timer or at a zero value, then interpolates between `i - 1` and `i`:
  written with explicit indices, not an iterator (the "previous point"
  read is the oracle's N-2).
- F33: the `u8` queues use `wrapping_add` / `wrapping_sub` (the C's byte
  arithmetic; 256 queued sounds are not reachable in play).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| +0x90 bytes +0x11, +0x12, +0x13, +0x14, +0x15, +0x16 | `follows_body`, `eggs_blocked`, `allowed`, `view`, `aim_armed`, `aim_entered` |
| options 1, 2, 4, 8 | `FIXED_ANGLES`, `NO_EXIT`, `NO_AIM`, `QUIET` |
| +0x68 | `EggCursor`: `visible`, `mode`, `enabled`, `timer`, `curve`, `alpha`, `scale` |
| +0x6C bytes +0x11, +0x12, +0x13 | `kind_sounds`, `launch_sounds`, `sound_timer_running` |
| `baeggsetup_entrypoint_2`, `_5`, `_6` | `lay_egg` (from the rear), `shoot_egg` (from the beak), `fire_egg_from` (first person) |

Vocabulary: "view" (the first person's sub-mode), "mode" (off, available,
active), "cursor", "firing", "launch" (U5's), "laid"/"fired" (the two
ways).

## 9. For the specification and the adapter

- State: the four blocks; flags 0x17, 0x24, 0x25, 0x2E, 0x3A; components
  7, 8; abilities 0x16, 0x1B, 0x1F, 0x2B; the camera's first-person
  state (stubs return it); `Players::egg_lists`.
- Specials: C3 fov at the bounds; C9 at 10 and 40; C11 the camera float
  at 0.25; C19 frame steps around 0.2; C20 the four edges; C27 the
  curve's times; C30 burst count at size − 1, rapid on/off; C31 cooldown
  at 0.
- Random: C33's two draws (fixed contexts in `egg_lay.toml`).
- Stubs: the camera methods (4d's `CameraWorld`), the sound record calls,
  the timed calls (C30: `func_800C9DE4` with the hooks F35, I19
  `callback = true`), the deferred calls (4a's `DeferredCalls::push` with
  F37's hooks; I19).
- Adapter: `EggFire::state` from the word; `EggCursor::mode` from the
  byte (values 0 to 5 only: every writer is C26); `FirstPerson::view`
  likewise.

## 10. Considered and rejected

- Moving S5's memory into `FirstPerson` (4d §3.5's option): S5 keeps it;
  the two blocks meet only through the methods of §0.
- One `spawn(kind, way)` for `_1` and `_3` without the proximity arm's
  difference: the laid way has no proximity arm (a kind that spawns
  nothing); the shared `match` keeps that as an explicit empty arm.
- `FirstPerson::follows_body`, `eggs_blocked`, `allowed` as `bool`: their
  setters store the callers' arguments (O1 not proved).

## 11. Open questions (ids Q-4c6-…)

- **Q-4c6-12. Renames in 4c §5.4.1** (against the interface plan):
  `FirstPerson::set_byte_11` → `set_follows_body`, `set_vector_04` →
  `set_fixed_angles`, `is_zooming` → `is_aiming_eggs` (the byte +0x14 is
  the view, 2 the egg aim). Recommendation: rename (the callers are
  4c-2's and 4d's; the facade `func_800F81D4` forwards).
  **Answered (2026-11-18, P2-76):** accepted: `set_follows_body`, `set_fixed_angles`, `is_aiming_eggs` (the interface's rows renamed).
- **Q-4c6-16. `_bafpctrl_entrypoint_16` calls `set_mode` without a mode.**
  The second register holds the caller's second argument or garbage.
  Options: (a) the porter reads the assembly of the two callers
  (`ba/swim`, `bs/drone/look`) and passes what they leave there; (b)
  `AVAILABLE` (the name "on if allowed" suggests it). Recommendation (a),
  with (b) if the register is not determined.
  **Answered (2026-11-18, P2-01):** the porter reads the two callers in `oracle_build/us` and passes the register's value as an explicit parameter (F18); where no caller defines it, the port panics per §E.
- **Q-4c6-17. F21's loop bound** (C19): whether the frame steps are re-read
  per iteration (the C calls the time function in the condition).
  Recommendation: as the assembly shows; the plan assumes re-read (the C
  as written).
  **Answered (2026-11-18, P2-01):** as the assembly in `oracle_build/us` shows; the plan keeps the re-read until the porter's reading (§7).

## 12. Checks

- [x] The C of every function read in full; 82 entries once each.
- [x] Contract complete; random named (C33).
- [x] Thresholds with specials (§9).
- [x] The curve reference typed (O14, F24).
- [x] Closed sets: `FirstPersonView`, `EggCursorMode` enums (closed: one
      writer each with literals); the rest O1/O2/O3 per field.
- [x] No `&mut` out-parameter (O6 per row).
- [x] No duplicate type (grep of the scratch crates and 4d's T14: none).
- [x] F11 cut; no function over 80 lines.
- [x] Declarations compiled (`src/first_person.rs`: one inline module per
      cut module; the blocks in `src/blocks.rs`).
- Not checked: the [D] rows' assembly; N-1, N-2's reachability.
