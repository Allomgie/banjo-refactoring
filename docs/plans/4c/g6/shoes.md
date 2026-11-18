# Plan: `abilities::shoes`, `abilities::carry`, `abilities::talon_torpedo`, `abilities::flamethrower` (from `overlays/ba/shoes.c`, `ba/shoessuck.c`, `ba/hold.c`, `ba/kaztorpedo.c`, `ba/flameline.c`, `ba/flamethrower.c`; decomp `dd255b2`)

Unit U2 of group 4c-6. Read `abilities.md` §0 first (the group's
decisions G1 to G6 and the shared questions).

## 1. Summary

Four of the player's equipment blocks that 4d's states drive: Kazooie's
shoes (three kinds worn on a timer; the claw clamber boots' wall walk),
carrying an actor in the hands, the talon torpedo's time and body bend,
and the flamethrower (its beam, the beam's light, sound and sprites, and
the area hit along it).

Shape: four blocks with level-1 methods; the lifecycle's steps and the
updates are level-4 functions. The shoes keep two function pointers set
by 4d (`Shoes<W>`, as the interface declares it generic); the
flamethrower's ray source becomes an enum of its two setters
(`FlameRaySource`), so its block stays non-generic as the interface
declares it.

## 2. Contract (ids C…)

No stop point, no wrap unless a row says so. Random draws: C26, C28 only.

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `bashoes_entrypoint_0`, `bahold_entrypoint_0`, `bakaztorpedo_entrypoint_0`, `baflameline_entrypoint_0`, `baflamethrower_entrypoint_0` | – | – | sizes | dropped (block sizes) |
| C2 | `bashoes_entrypoint_1`, `_2`, `_9` (18, 2, C12) | mode; clamber kind; grip | – | `_9`: grip > 0 | grip 0, ±1 ulp |
| C3 | `_5`, `_7`, `_8`, `_10`, `_11`, `_12` (4d) | muted; the two hooks; grip; clamber kind; time | – | stored as they come; `_8`, `_11` **[D]** K&R without `return`: void | – |
| C4 | `func_80800020_bashoes` (C6, C8) | time, mode | state timer 3 := time; map option 0x800 (4b) → sound 0x2B for mode 3 only; else the mode's music (`func_800C77DC`: 3, 6, 5 for modes 3, 4, 5) | – | option on/off × modes 3 to 5 |
| C5 | `func_808000D4_bashoes` (C8) | – | alarm free; feet model 1 (`func_800A0DB8`, group 5); if the new mode is not 0: music 1, state timer 3 := 0 | **[D]** `int` without `return`: void | new mode 0 and not |
| C6 | `func_80800128_bashoes` (C8) | – | alarm new; flag cleared; feet model; C4 if the old mode is not 0 | **[D]** void | old mode 0 and not |
| C7 | `func_80800180_bashoes` (C10) | muted, state timer 3 (now, before) | unless muted: `alarm_beep(previous, now)`, and the run-out sound once (time 0, before not 0, flag 0x14 clear: Kazooie's or the other's id) via `func_8009DE38`; the flag set again → cleared, C4, timer := time (a second store, O7); timer done and not muted → C8(2) | this order | time 0 and one step above; muted; flag 0x14 |
| C8 | `bashoes_entrypoint_6` (`set_shoes`; 10 callers in 4c-2, 4c-3, 4d) | mode, hooks | the old mode's end (C5) for 3 to 5; mode := new; component 13 off for 1, on for 2 to 5 (any other: unchanged); the new mode's start (C6 with flags 0x10, 0x37, 0x38 and feet models 2, 3, 4); then the change hook (old, new) if set | **[D]** `int` without `return`: void | each mode 0 to 5 as old and new; 6 (stores only) |
| C9 | `bashoes_entrypoint_3`, `_4` (lifecycle free, init) | every field but the update hook (+0xC) | `_3`: C8(0). `_4`: clamber, grip, muted, change hook, mode := 0; then `func_8008DAA8` (**[D]** without arguments: the player in the register) and the handover's transformation 2 (`func_8009EA4C`) → C8(the handed-over mode, `func_8009EA70`) or C8(1) | the update hook is **not** cleared (as the original) | handover 2 with mode 0 and 4 |
| C10 | `bashoes_entrypoint_13` (the shoes' component update, 4c §3.5) | mode, flags 0x10, 0x37, 0x38, grip | the update hook (player, mode) first; per mode: 2 → the first set flag's mode; 3, 4, 5 → C7 with the mode's flag, then the other two flags in order; mode 4 steps the grip down first (`func_800D9078`) | the C's order of flag tests | each mode × each flag |
| C11 | `_14`, `_15` (4d `bs/btrot`, `bs/kaz`) | hooks, mode | `_14`: next state without trait 0x80 and `Players::removing_all` 0 → C8(1). `_15`: previous state without trait 0x80 → both hooks cleared, then (mode 1) the first set flag's mode or 2 | the hooks are cleared only when the trait is absent | traits on/off; mode 1 and 2 |
| C12 | `_16`, `_17`, `_18`, `_19`, `_20` (4d) | position, feet, speed | particle emitters (`func_800B53A4` with the code's ids), `func_800BABB8` with the overlay's effect records (ROM content); `_18`/`_19` the left and the right foot (`func_80092E08`, `E2C`) lowered by the code's offset; `_20` the speed mapped (`func_800F10B4`), `func_80090010`, a ground offset, `func_800BBCB8` | – | – |
| C13 | `bashoessuck_entrypoint_0` (C16) | position | per probe of the table (eight, ROM content): `CollisionWorld::segment_hit` with the code's mask; the first normal steeper than the bound | `Some(normal)`; `None` (the C writes "up" into the caller's buffer, which C16 does not read) [O6, O4] | normal y at the bound ±1 ulp |
| C14 | `bashoessuck_entrypoint_1` (4d) | position | **[D]** `func_8009C128(player)` without its out-pointer: the position lands in the caller's buffer; then 4d's `first_prop_with_id_near…` for prop id 0x16D at it, and the prop's position | O6: the point is the result (the position, or the prop's); **[D]** `s32` without `return`: the callers ignore it | prop found or not |
| C15 | `bashoessuck_entrypoint_2`, `_3` (4d) | – | `func_800932CC(0)`, pitch ideal 0, roll ideal 0, collision mode 1; `_3`: collision mode 0xA (so `_3` enters the wall walk and `_2` leaves it, P2-99) | this order | – |
| C16 | `bashoessuck_entrypoint_4` (4d, 73 lines) | path, position, yaw, pitch, roll | `func_80092BC4`; `func_800932CC`; off the path: the yaw ideal from the yaw and return; on it: `path_tangent`, C13; with a wall: `func_800932CC(1)`, grip := 1, then the tilt, pitch and yaw from the normal (§6) and the ideals; the yaw applied unless `func_80092BC4` | the float order as the C (R-4.5a) | normal y at 0.99 ±1 ulp; offset y 0; rotated x 0; yaw at 180 |
| C17 | `bashoessuck_entrypoint_5` (4d) | grip, velocity, yaw | **[D]** `_9` without arguments (the player in the register); 4b cube search with the clamber ids (ROM content), prop position, `glsplinefind`, spline point at 1, the marker's id → clamber kind 1 or 2; the nearest spline point; near (squared distance below the bound): physics type 0x12, `set_path`, `enter_path_at`; else the yaw and height tests and `leave_path` | `false` at each failed test; the caller's point is not written back (§7) | grip >0; speed 1 ±; each test at its bound |
| C18 | `func_80800008_bahold` (C19 to C22) | held | component 14 on iff held | – | – |
| C19 | `bahold_entrypoint_1`, `_2` (lifecycle init, free) | all | held none, kept 0, offsets 0; `_2` does nothing | – | – |
| C20 | `func_80800088_bahold`, `func_808000E0_bahold` (C21, C22) | the carried actor's position and yaw | `func_8008FF40` (**the main player's** rotation, as the original), `model_mid_point`, `func_800136E4` (wrap 360); the actor moves only if its lifecycle bit 23 is set | **[D]** C21 calls `E0` without arguments (the player in the register) | bit 23 on/off |
| C21 | `bahold_entrypoint_3` (lifecycle update) | held, kept | held and not kept → let go; held and kept → C20, kept := 0 | – | each |
| C22 | `bahold_entrypoint_4`, `_5`, `_6`, `_7` (4c-1 facades, 4d `bs/carry`, `bs/throw`, U1) | held, offsets | `_4` let go; `_5` the held marker; `_6` hold (**[D]** `func_80800008_bahold()` without arguments: the held marker is the caller's second argument), C20, kept := 1; `_7` offsets | – | – |
| C23 | `bakaztorpedo_entrypoint_1`, `_3`, `_5`, `_6`, `_7` (4d `bs/kaz/torpedo`, 4c-2 `ba/duo`) | time, bends, mode, spin rate | – | `_3` time := 20; `_7` **[D]** `int` without `return`: void | – |
| C24 | `_2`, `_4` (4d: leave, enter) | all | `_2`: `PlayerHandover::set_float_70(time)` (group 2's name, §8), sound source freed. `_4`: bends 0, time := `float_70`, mode 1, spin 0, sound source from the overlay's record (ROM content) | – | – |
| C25 | `bakaztorpedo_entrypoint_8` (4d) | all | frame time; drain rate by mode (2, 3: 1; 4: 3; else 0); drained unless `func_8008E124`, `func_800C954C`, `func_800F8004` (`step_toward_zero`); the warning sound when crossing 0.1; the HUD counter (`truncate_to_i32` of the mapped time, 0 at 0); spin angle wrapped; bone overrides (two bones, three calls); in water the sound's position and pitch; the tail bend approaches its target | the order of the C | time crossing 0.1 (0.1 ±1 ulp before and after); time 0; mapped 20.99 at the top; spin rate at 300 and 1200 |
| C26 | `baflameline_entrypoint_1` (C29) | the beam | emitter; end point; seven sprites at the fractions of the code, each with a random roll (`func_800DC178`) | **random**: one draw per sprite, in order | – |
| C27 | `baflameline_entrypoint_2`, `_3` (C29: leave, enter) | sound, light, emitter | `_2`: sound freed, light freed and cleared if set, emitter freed. `_3` **[D]** (called without arguments by C29: the player in the register): origin and direction zeroed, length 1, emitter, light only if `func_800BF8E4` > 0 (else none), sound source | – | lights 0 and 1 |
| C28 | `baflameline_entrypoint_7`, `func_80800184_baflameline` (C30) | the beam | length 0: the light off (if any). Else: the end point; the sound's volume (`truncate_to_i32` of the mapped length) and position; the light (on, placed mid-beam, sized, coloured from the overlay's table by the frame's parity `func_8001210C(1)`); two pairs of sprites at random fractions (four draws, in order); three area hits (U1 F6) with radius 45 and the code's kind | **random**: four draws per frame | length 0, ±; light none |
| C29 | `baflameline_entrypoint_4`, `_5`, `_6` (C30) | origin, direction, length | `_4`, `_5` **[D]**: the vector copy's source is the caller's second argument; `_5` normalises | `_4` **[D]** returns the copy's result: void (no reader) | – |
| C30 | `func_80800008_baflamethrower`, `func_80800088_baflamethrower` (C31) | ray source, length, target, mode | `08`: the ray source (C32) → C29 (origin, direction, length **before** the step), then the length steps 20 towards the target. `88`: no change from 1 or 3 to 3; mode stored; 1: target, length 0, feed; 2: length 150, target 300, feed; 3: target 150, C26 | this order | the transitions 0..3 × 0..3 |
| C31 | `baflamethrower_entrypoint_1` to `_5` (4d: leave, enter, fire, stop, update) | – | `_1`: mode 0, C27 free. `_2`: C27 set-up, source := the argument, mode byte := 0, C30(1). `_3` C30(2), `_4` C30(3). `_5`: mode 2 → feed; mode 3 → feed, and length **equal** to target → C30(1); then C28 | – | length = target exactly, ±1 ulp |
| C32 | the ray source | – | `PlayerStatesWorld::flame_ray(player, source)` (new, 4d) | none: the original calls the pointer unchecked: panic `"flamethrower: no ray source"` (N-1, glitch candidate: only `_2` sets it, before any mode but 0) | – |

**Exceptions.** O6: C13 returns `Option<Vec3>`, C14 the point, C32 the
pair. O7: C7's second timer store, C30's length passed before its step,
C25's order. **DEVIATIONS:** N-1.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x10C (0x18) | game state | `Shoes<W>` (T1) |
| +0x9C (0x10) | game state | `Carry` (T2) |
| +0xB0 (0x20) | game state | `TalonTorpedo` (T3) |
| +0x84 (0x28) | game state | `FlameBeam` (T4) |
| +0x88 (0x10) | game state | `Flamethrower` (T5) |
| `D_80800740_bashoessuck` (eight probes), `D_80800800_bashoessuck` (clamber ids) | initialised data | `ClamberTables` (T6), ROM content of the overlay |
| `D_80800AD0`, `B4C`, `B90`, `BD4` (`bashoes`), `D_808006F0`, `738`, `784`, `798` (`baflameline`), `D_80800420_bakaztorpedo` | initialised data | effect, sound and light records: `ShoesEffects`, `FlameEffects`, `TorpedoSound` (T6), ROM content, passed to `bt_render`/`bt_audio` as they are |

## 4. Types (ids T…)

```rust
/// T1. +0x10C (0x18 bytes). Generic as 4c §3.2 declares it.
pub struct Shoes<W> {
    pub time: f32,                                            // +0x00: how long a worn pair lasts
    pub mode: ShoesMode,                                      // +0x04 (T22)
    pub alarm_muted: u8,                                      // +0x05 [O1 not proved: `_5` stores its argument]
    pub on_change: Option<fn(&mut W, PlayerSlot, ShoesMode, ShoesMode)>, // +0x08 [O4] (P2-98)
    pub on_update: Option<fn(&mut W, PlayerSlot, ShoesMode)>, // +0x0C (the mode typed, P2-98)
    pub clamber_kind: u8,                                     // +0x10 [O2: 1, 2 from C17; `_11` stores its argument]
    pub grip: f32,                                            // +0x14: the claw clamber boots' hold on a wall
}
impl ShoesMode { pub const UNSET: Self = Self(0); pub const NONE: Self = Self(1); pub const AVAILABLE: Self = Self(2);
    pub const TURBO_TRAINERS: Self = Self(3); pub const CLAW_CLAMBER_BOOTS: Self = Self(4); pub const SPRINGY_STEP_SHOES: Self = Self(5); }
/// T2. +0x9C (0x10 bytes).
pub struct Carry {
    pub height: f32,              // +0x00
    pub yaw_offset: f32,          // +0x04
    pub held: Option<MarkerId>,   // +0x08 [O4: one test, `!= 0`]
    pub kept: bool,               // +0x0C [O1: literals 0/1; tested only]
}
/// T3. +0xB0 (0x20 bytes).
pub struct TalonTorpedo {
    pub tail_bend: f32, pub tail_bend_target: f32, pub body_bend: f32, // +0x00, +0x04, +0x08
    pub mode: u8,                 // +0x0C [O2: `_6` stores its argument; 2 to 4 drain]
    pub time_left: f32,           // +0x10
    pub spin_angle: f32, pub spin_rate: f32, // +0x14, +0x18
    pub motor_sound: SourceId,    // +0x1C (`bt_audio::sfx::SourceId`, P2-97)
}
/// T4. +0x84 (0x28 bytes).
pub struct FlameBeam {
    pub origin: Vec3, pub direction: Vec3, pub length: f32, // +0x00, +0x0C, +0x18
    pub emitter: EmitterId,       // +0x1C (`bt_render::particles::manager::EmitterId`, P2-97)
    pub sound: SourceId,          // +0x20 (a byte; P2-97)
    pub light: Option<LightId>,   // +0x24 [O4: 0 is none] (`bt_render::lighting::light_list::LightId`, P2-97)
}
/// T5. +0x88 (0x10 bytes). Non-generic, as 4c §3.2.
pub struct Flamethrower {
    pub ray: Option<FlameRaySource>, // +0x00 [R-4.3: the two setters' functions; the adapter maps the addresses]
    pub length: f32, pub target: f32, // +0x04, +0x08
    pub mode: FlameMode,              // +0x0C [O2: closed: every writer stores a literal]
}
pub enum FlameRaySource { Pair, Kazooie } // `bs/bkflamethrower`'s, `bs/kaz/flamethrower`'s function
#[repr(u8)] pub enum FlameMode { Off = 0, Ready = 1, Firing = 2, Stopping = 3 }
```

T6: the ROM tables as named in §3 (`Vec` of records; the porter loads
them with the overlay's other content). `EmitterId`, `LightId`,
`SourceId` are the lower crates' existing handles (`bt_render::particles::manager::EmitterId`,
`bt_render::lighting::light_list::LightId`, `bt_audio::sfx::SourceId`; P2-97, against the planner's new names;
Q-4c6-15). Catalogue: T1 to T5 (origin: the block), `ShoesMode`
constants (T22's), `FlameRaySource`, `FlameMode`.

## 5. Functions (ids F…)

All fixed unless marked (P). `ShoesBounds = PlayersState + StateMachineWorld
+ AppearanceWorld + PlayerEffectsWorld + MusicWorld + SfxWorld +
WorldOptions`; `FlameBounds = PlayersState + PlayerStatesWorld + RenderWorld
+ SfxWorld + RngWorld + VolumesWorld`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | the five size functions | – | dropped | C1 |
| F2 | `bashoes_entrypoint_1`, `_2`, `_9` | `Shoes::mode(&self) -> ShoesMode` (interface), `clamber_kind(&self) -> u8`, `has_grip(&self) -> bool` | ported (level 1) | C2 |
| F3 | `_5`, `_7`, `_8`, `_10`, `_11`, `_12` | `set_alarm_muted(u8)`, `set_on_change(Option<fn…>)`, `set_on_update(Option<fn…>)`, `set_grip(f32)`, `set_clamber_kind(u8)`, `set_time(f32)` (interface) | ported (level 1) [D] | C3 |
| F4 | `func_80800020_bashoes` | `fn start_worn_music<W>(…)` (private) | ported | C4 |
| F5 | `func_808000D4_bashoes` | `fn take_off<W>(…, new_mode: ShoesMode)` (private) | ported [D] | C5 |
| F6 | `func_80800128_bashoes` | `fn put_on<W>(…, flag: PlayerFlagId, feet_model: i32, old_mode: ShoesMode)` (private) | ported [D] | C6 |
| F7 | `func_80800180_bashoes` | `fn update_worn<W>(…, flag: PlayerFlagId)` (private) | ported | C7 |
| F8 | `bashoes_entrypoint_6` | `set_shoes<W: ShoesBounds>(world, player, mode: ShoesMode)` (interface) | ported [D] | C8 |
| F9 | `_3`, `_4` | `free_shoes`, `init_shoes` (lifecycle steps) | ported [D] | C9 |
| F10 | `_13` | `update_shoes<W>(world, player)` (the component's update; 4c §3.5's hook) | ported | C10 |
| F11 | `_14`, `_15` | `leave_shoes_state<W>`, `enter_shoes_state<W>` | ported | C11 |
| F12 | `_16`, `_17` | `spring_puff_small<W>`, `spring_puff_large<W>`; helper `fn spring_puff(…, emitter: i32, effect: &EffectRecord)` | ported (copies that differ: the emitter and the record) | C12 |
| F13 | `_18`, `_19` | `left_foot_puff<W>`, `right_foot_puff<W>`; helper `fn foot_puff(…, foot: Vec3)` | ported (copies that differ: the foot) | C12 |
| F14 | `_20` | `turbo_dust<W>(world, player)` | ported | C12 |
| F15 | `bashoessuck_entrypoint_0` | `wall_normal<W>(world, player) -> Option<Vec3>` | ported [O6] | C13 |
| F16 | `bashoessuck_entrypoint_1` | `clamber_exit_point<W>(world, player) -> Vec3` | ported [O6, D] | C14 |
| F17 | `_3`, `_2` | `enter_wall_walk<W>` (`_3`), `leave_wall_walk<W>` (`_2`) (P2-99: swapped; the trot's clamber calls `_3` on enter, `_2` on exit) | ported | C15 |
| F18 | `_4` | `update_wall_walk<W>(world, player)`; helper `fn wall_angles(normal: &Vec3, offset: &Vec3) -> (f32, f32, f32)` (the tilt, pitch, yaw; private) | ported | C16 |
| F19 | `_5` | `attach_to_clamber<W>(world, player, from: &Vec3) -> bool` | ported [D] | C17 |
| F20 | `func_80800008_bahold` | `Carry::set_held(&mut self, …)` + component 14: `Player::set_carried(&mut self, held: Option<MarkerId>)` (level 2) | ported | C18 |
| F21 | `bahold_entrypoint_1`, `_2` | `init_carry`, `free_carry` (lifecycle steps; `free_carry` empty, kept as the step) | ported | C19 |
| F22 | `func_80800088_bahold`, `func_808000E0_bahold` | `fn place_carried<W>(world, player)` (private; `88` merged as its tail: one caller, `E0`) | merged | C20 |
| F23 | `bahold_entrypoint_3` | `update_carry<W>(world, player)` (lifecycle update) | ported [D] | C21 |
| F24 | `bahold_entrypoint_4`, `_5`, `_6`, `_7` | `release_held` (interface), `Carry::held` (interface), `hold<W>(world, player, held: MarkerId)`, `Carry::set_offsets(&mut self, height: f32, yaw_offset: f32)` (interface; the second parameter renamed) | ported [D] | C22 |
| F25 | `bakaztorpedo_entrypoint_1`, `_3`, `_5`, `_6`, `_7` | `TalonTorpedo::time_left`, `restart` (interface), `set_bend_targets(tail: f32, body: f32)`, `set_mode(u8)`, `set_spin_rate(f32)` | ported (level 1) [D] | C23 |
| F26 | `_2`, `_4` | `leave_talon_torpedo<W>`, `enter_talon_torpedo<W>` | ported | C24 |
| F27 | `_8` | `update_talon_torpedo<W>(world, player)`; helpers `fn drain(…)`, `fn update_hud(…)`, `fn pose_body(…)` (private, in this order) | ported | C25 |
| F28 | `baflameline_entrypoint_1` | `fn flame_burst<W>(…)` (private) | ported | C26 |
| F29 | `baflameline_entrypoint_2`, `_3` | `fn free_beam<W>`, `fn set_up_beam<W>` (private) | ported [D] | C27 |
| F30 | `baflameline_entrypoint_7`, `func_80800184_baflameline` | `fn update_beam<W>(…)`; `fn flame_sprite<W>(…, at: &Vec3)` | ported | C28 |
| F31 | `baflameline_entrypoint_4`, `_5`, `_6` | `FlameBeam::set_origin(&Vec3)`, `set_direction(&Vec3)` (normalises), `set_length(f32)` | ported (level 1) [D] | C29 |
| F32 | `func_80800008_baflamethrower`, `func_80800088_baflamethrower` | `fn feed_beam<W>(…)`, `fn set_flame_mode<W>(…, mode: FlameMode)` (private) | ported | C30 |
| F33 | `baflamethrower_entrypoint_1` to `_5` | `stop_flamethrower`, `start_flamethrower(…, source: FlameRaySource)`, `fire_flamethrower`, `end_flamethrower`, `update_flamethrower` | ported | C31 |

68 entries: 5 dropped, 1 merged (F22), 62 ported. **New in 4d's
`PlayerStatesWorld`** (R-up): `flame_ray(&mut self, player: PlayerSlot,
source: FlameRaySource) -> (Vec3, Vec3)` (the two states' ray functions,
`bsbkflamethrower_entrypoint_0` and `bskazflamethrower_entrypoint_0`, the functions whose address the phase setter hands to `start_flamethrower`, become its
arms; S2 ports them; `func_80800094_*` are the phase setters, which an earlier note named wrongly; Q-4c6-11, P3-06).

## 6. The cut

- `shoes.rs`: T1, F2 to F19 (the shoes and the claw clamber boots' wall
  walk: `shoessuck` is the boots' half). `carry.rs`: T2, F20 to F24.
  `talon_torpedo.rs`: T3, F25 to F27. `flamethrower.rs`: T4, T5, F28 to
  F33 (`flameline` is the beam the flamethrower feeds; nothing else uses
  it).
- F18 (73 lines): the entry point reads the path and the wall (C13) and
  writes the ideals; the private `wall_angles` computes the three angles
  from the normal and the offset, the float order as the C.
- F27 (61 lines): `drain` (rate, test, warning), `update_hud`, `pose_body`
  (spin, bones, sound, tail), in the C's order.
- F10: the three worn arms repeat "update, then test the two other flags";
  one helper `fn switch_if_flagged(…, flags: [(PlayerFlagId, ShoesMode); 2])`
  keeps the order of the tests (O7: the first set flag wins, as the C).

## 7. Idioms

- F19: the C reuses the caller's point as its scratch (the spline's end,
  then the marker search); the port copies it into a local; the callers
  never read it back (both callers checked).
- F8: the two `match`es (old mode's end, new mode's start) keep the C's
  arms; modes outside 1 to 5 fall through both (stored only).
- C11 `_15`: the hooks are cleared inside the condition (the C's comma
  expression): only when the previous state lacks the trait.
- F30: the four sprite draws are two iterations of a pair, in order (the
  random sequence is part of the oracle).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| shoes +0x05, +0x08, +0x0C, +0x10, +0x14 | `alarm_muted`, `on_change`, `on_update`, `clamber_kind`, `grip` |
| modes 3, 4, 5 | `TURBO_TRAINERS`, `CLAW_CLAMBER_BOOTS`, `SPRINGY_STEP_SHOES` (P: mode 4 is the one with a grip and the wall walk; 5 the one whose puffs `bs/kaz/shoesspringjump` calls; 3 the remaining pair, the turbo trainers' flag 0x10) |
| `bashoessuck_*` | the wall walk: `wall_normal`, `clamber_exit_point`, `attach_to_clamber` |
| `bahold_*` | `carry`: `held`, `kept`, `hold`, `place_carried` |
| torpedo +0x08 | `body_bend` (the second bone's angle; P) |
| `PlayerHandover::float_70` (group 2) | the talon torpedo's time handed over: group 2 names it `torpedo_time` (Q-4c6-14) |
| `baflameline_*`, `baflamethrower_*` | `beam`, `flamethrower`, `FlameMode`, `FlameRaySource` |

## 9. For the specification and the adapter

- State: the five blocks; state timer 3; flags 0x10, 0x14, 0x37, 0x38;
  component switches 13, 14; the carried actor's position, yaw and
  lifecycle bit 23 (`allow` the actor).
- Adapter: `Flamethrower::ray` from the word +0x00: the two states'
  function addresses → `Pair`, `Kazooie`, 0 → `None`; any other address
  is not drawable (only `_2` stores, from these two callers). The shoes'
  hooks: the addresses of 4d's functions → the stubs' fn items (I19).
- Specials: C2 grip 0 ±1 ulp; C7 time 0 and one step; C13 normal y at the
  bound; C16 normal y 0.99 ±1 ulp; C17 each bound (squared distance, 45
  degrees, height 20, the third test); C25 time 0.1 crossing; C31
  length = target.
- Random (C26, C28): the RNG's state is part of the case; fixed contexts
  in `flame_beam.toml` for the light colour's two parities.
- Stubs in order: C8's (switch, end, start, hook); C25's (time, three
  tests, sound, HUD, bones, water, sound calls); C28's.

## 10. Considered and rejected

- `Flamethrower<W>` with a function pointer: changes the interface's
  declaration and every `Player<W>` user's view of the block; the two
  setters are known (enum, R-4.3). Kept as Q-4c6-11's alternative.
- One `foot_puff(foot: Foot)` with an enum argument for `_18`/`_19`: the
  callers call two entry points; §6.8 keeps both, the shared part is the
  helper.
- `alarm_muted` as `bool`: `_5` stores its caller's argument (O1 not
  proved).
- Clearing the update hook in `init_shoes`: the original does not.
- `EmitterRef`, `LightRef`, `SfxSourceId` as new handle names asked of the
  owners (the planner's Q-4c6-15): overturned by P2-97 (the existing
  `EmitterId`, `LightId`, `SourceId`).
- `on_update`'s mode as a `u8` (4c's first declaration): typed `ShoesMode`
  (P2-98).
- `enter_wall_walk` for `_2`, `leave_wall_walk` for `_3` (the first pass's
  order): swapped (P2-99).

## 11. Open questions (ids Q-4c6-…)

- **Q-4c6-10. `Shoes<W>`'s second hook** (4c §3.2 declares `on_update`
  only, "the fields are group 6's"): `on_change: Option<fn(&mut W,
  PlayerSlot, ShoesMode, ShoesMode)>` at +0x08 is added here. Not a
  change of the interface's form; listed so the coordinator sees it.
  **Answered (2026-11-18, P2-98):** `on_change` is added and the mode is typed `ShoesMode` in both hooks (T1); S4 follows.
- **Q-4c6-11. The flamethrower's ray** (against 4c §3.2's non-generic
  `Flamethrower`, and a new 4d method). Options: (a) `FlameRaySource` enum
  and `PlayerStatesWorld::flame_ray` (4d ports its two functions as the
  arms); (b) `Flamethrower<W>` with `Option<fn(&mut W, PlayerSlot) ->
  (Vec3, Vec3)>`. Recommendation (a). Assumed (a).
  **Settled (2026-11-18, P3-06):** (a); S2 ports `flame_ray`'s two arms (`bsbkflamethrower_entrypoint_0`, `bskazflamethrower_entrypoint_0`) through `PlayerStatesWorld::flame_ray`; the §5 note is corrected.
- **Q-4c6-14. Demands:** on 4c-2: name `PlayerHandover::float_70` the
  talon torpedo's time (`torpedo_time`). On 4c-4: the path functions
  (`path_tangent`, `on_path`, `set_path`, `enter_path_at`, `leave_path`)
  and `func_800932CC`, `func_800961AC` (collision mode) as the interface
  names them; nothing new. On 4c-5: `func_80092E08`, `func_80092E2C` (the
  feet's points: `left_foot_point`, `right_foot_point` proposed),
  `func_800A0DB8` (the feet's model), `func_80092AD8` (bone overrides) as
  declared. On 4a: name lifecycle bit 23 (`follows_holder`) and behaviour
  bits 19 and 16 (U1 C4).
  **Answered (2026-11-18, P4-08):** the names asked of 4c-2 and 4c-4 stand: `PlayerHandover::torpedo_time` (4c-2's N1) and the path functions as the interface names them; 4c-5's foot points and 4a's bits are their owners' (4a: part A).
- **Q-4c6-15. The lower crates' handles** (`EmitterRef`, `LightRef`,
  `SfxSourceId`): the snapshot's `bt_render`/`bt_audio` have no public
  handle types for particle emitters, lights and sound sources yet.
  Recommendation: the owners name them; the plans use these names.
  **Answered (2026-11-18, P2-97):** against the planner: the existing `bt_render::particles::manager::EmitterId`, `bt_render::lighting::light_list::LightId` and `bt_audio::sfx::SourceId` (T1 to T5, `eggs`, `egg_kinds`; the old choice is in §10).

## 12. Checks

- [x] The C of every function read in full; 68 entries in §5 once each.
- [x] Contract complete; random draws named (C26, C28).
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: ROM records passed by reference to the lower
      crates (O14: typed `&EffectRecord`).
- [x] Closed sets: O1/O2 per field (T1 to T5).
- [x] No `&mut` out-parameter; O6 per C13, C14.
- [x] No duplicate type (grep of the scratch crates: none for these
      blocks).
- [x] Functions over ~80 lines: none; F18, F27 cut anyway (§6).
- [x] Declarations compiled (`src/blocks.rs`, `src/shoes.rs`).
- Not checked: the [D] rows' assembly; whether N-1 is reachable.
