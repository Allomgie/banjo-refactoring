# Plan: the sack pack — `actors::player::states::banjo::sack_pack` (S4 unit 5; from `bs/ban/sack.c`, decomp dd255b2)

The group's progress note, cut, state names and questions are in
[kazooie.md](kazooie.md). Callee names and reach: [CALLEES.md](CALLEES.md).

## 1. Summary

Banjo alone inside his backpack (state class 18, `SACK_PACK`): getting
in (0x163), standing (0x165), hopping (0x166), floating in water
(0x167), the jump (0x169), getting out (0x164), the two knockbacks with
the model's spin (0x7D, 0x7E) and the sack's wrappers of S1's drone
(0x6E) and rest (0x80). The session pushes the stick's zones and the
water depths and hides the pack; the interrupts 0x7F and 0x80 lock and
unlock getting out (Z), 0xC is ignored. Its own family
(`SackPackBounds`). Two random draws (the hop's and the jump's sound
pitch, O13). No stop point. No family memory.

## 2. Contract (ids C)

Common rows as U1 §2. Buttons and intents by 4c-2's names.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bsbansack`, `func_80800084_bsbansack` (C7 to C12) | r A, Z, byte 3 (the lock) | `jump_allowed` and A pressed → 0x169; `slip_requested` → 1; byte 3 clear and Z released → 0x164; the last wins; `next` otherwise. `084` is `000` with `jump_allowed` true | none | – | none | `next` any state | – | – |
| C2 | `func_80800100_bsbansack`, `_168`, `_18C`, `_1B0` (the getters' interrupt hooks) | r interrupt (`func_8009E6EC` without arguments: the player in a0); w byte 3 | 0x7F: byte 3 := 1; 0x80: byte 3 := 0; 0xC: nothing; others: the hook's fallback (`answer_interrupt`, `drone_interrupt`, `answer_interrupt_later`) then nothing (the C's fall-through into 0xC's `return`) | none | – | none | every code | – | – |
| C3 | `func_808001D4_bsbansack` | r stick | zone 0 → target speed 0, else `lerp(position, 100, 500)` | none | – | none | – | – | – |
| C4 | `func_80800238_bsbansack` (`leave_sack_pack_session`), `func_808002D4_bsbansack` (`enter_sack_pack_session`) | r next / previous class; w byte 3 | leave ([D] `int` without `return`; `arg | 0` a matching artefact): next of class 18 → backpack not 4: pack hidden, backpack 4; else backpack not 1: backpack 1; pack shown; `pop_zones`; `pop_depths`. Enter: previous not of class 18 → pack hidden, backpack 4, `push_zones`, zone maxima 0.12 and 1, `push_depths(−10, 10)`, target speed 0, byte 3 := 0 | none | class 18 | none | – | – | – |
| C5 | `func_80800368_bsbansack` (C10, C11) | r landing | `about_to_land(30)` → `align_to_floor_scaled(0, 0.5)`; else pitch and roll ideals 0 | none | – | none | – | – | – |
| C6 | `func_808003C0`, `func_80800400`, `func_80800A14`, `func_80800A78`, `func_80800AA4_bsbansack` | r/w byte 1 (floating), vertical velocity | `3C0`: gravity +100, terminal velocity (≈133.33: a bit pattern in an integer register, the O32 slot of a float), collision mode 3. `400` ([D] `int` without `return`; `reset_terminal_velocity` called without arguments: the player in a0, asm): reset terminal velocity, gravity, collision mode 1. `A14`: byte 1 clear → set; falling → vertical velocity 0; `3C0`. `A78`: byte 1 set → clear, `400` (without arguments: the player in a0, asm). `AA4`: in water and falling | none | – | none | – | – | – |
| C7 | `func_80800434`, `_45C`, `_4B0`, `bsbansack_entrypoint_0` (0x167, floating) | r stick | exit: `400` (without arguments, asm), C4 leave. Enter: C4 enter, the float loop, modes, `3C0`. Update ([D] `s32` without `return`): zone above 0 → 0x166; C1 with the jump (`084`); `set_state` | none | – | none | – | – | – |
| C8 | `func_80800508`, `_540`, `_5BC`, `bsbansack_entrypoint_1` (0x163, getting in) | r animation; w byte 2 (inside) | exit ([D] `int` without `return`): byte 2 clear → C4 enter (without arguments: the player in a0, asm), then C4 leave. Enter: byte 2 := 0, the animation, modes, speed 0, a voice, intent 2 off. Update: intent 2 on; sounds at 0.19, 0.2, 0.52; `refresh_footsteps` at 0.48; at 0.123 pack hidden, backpack 2; **at 0.5145 byte 2 := 1 and C4 enter** (the session starts here, not on entering); stopped → 0x165 | none | – | none | – | – | – |
| C9 | `func_80800710`, `_77C`, `_7A4`, `_810`, `bsbansack_entrypoint_2` (0x164, getting out; own interrupt) | r animation, water, heights | interrupt: 0xC and the animation past 0.42 → `answer_interrupt`; else C2 with `answer_interrupt`. Exit: `reset_gravity` (without arguments: the player in a0, asm), C4 leave. Enter: C4 enter, the animation, modes, gravity −800, vertical 300. Update: sounds at 0.2 (two), 0.77; `refresh_footsteps` at 0.73; before 0.515 C3, else speed 0; at 0.7307 backpack 1, shown; stopped → 1; past 0.8 with the stick → 4; past 0.95 in water deeper than 80 (`water_height − floor_height`) → 0x4C | none | – | none | – | – | – |
| C10 | `func_80800AF4`, `_D4C`, `_D78`, `_DAC`, `bsbansack_entrypoint_3` (0x169, the jump) | r/w byte 0 (step), bytes 0 and 1 cleared on entering | `AF4(s)`: byte 0 := s. 1: `A78`, a sound with **a random pitch in [0.96, 1.04)** (one draw), modes, gravity −1350, yaw from the stick, the speed kept (`horizontal_speed`) as target and velocity, the jump animation (index, subrange 0 to 0.35, 0.7), vertical 710. 2: end 0.65 over 3. 3: in water → `A14`; end 0.98 over 0.7. 4: in water → `A14`; turn mode 3, `step_variant(0)`; end 0.98 over 0.7. 0: `A78`, reset gravity, pitch and roll ideals 0. Exit: `AF4(0)`, C4 leave. Enter: C4 enter (without arguments, asm), bytes 0 and 1 := 0 (the C's pointer step is a matching artefact), `AF4(1)`. Update: A released while rising → reset gravity; C3; 1: at 0.1 `play_hop_cycle(0.95, 1.05)`; `about_to_land(130)` or `AA4` → 3, else stopped → 2; C1 without the jump. 2: `about_to_land(90)` or `AA4` → 3; C1 without. 3: C5; stable or in water → 4; C1 without. 4: C5; stopped → target speed above 0 → 0x166, in water → 0x167, else 0x165; not stopped → speed 0; C1 (`084`). Fall damage ahead → 0x3D | none | step as a byte | none | steps 0 to 4 | – | – |
| C11 | `func_80801680`, `_A04`, `_A30`, `_A64`, `bsbansack_entrypoint_8` (0x166, hopping) | r/w byte 0, float 0 (the landing speed) | `1680(s)`: byte 0 := s. 1: grounded = stable or in water; `A78`; a sound with **a random pitch in [0.96, 1.04)** (one draw); `step(4)`; modes; yaw from the stick; C3; the target speed → duration `remap_clamped(speed, 100, 500, 0.35, 0.7)` and vertical `remap_clamped(…, 346.75, 693.5)` (in water both upper ends × 0.6); target yaw, velocity, the hop animation (0 to 0.6466, the duration); grounded → the vertical velocity. 2: end 0.7965 over 3. 3: in water → `A14`; end 0.98 over 0.7. 4: float 0 := `horizontal_speed` × 0.25, turn mode 3, target float 0, `step_variant(0)`, in water → `A14` and scale 0.4; end 0.98 over 0.7 × scale. 0: `A78`, pitch and roll ideals 0. Exit: `1680(0)`, C4 leave. Enter: C4 enter (asm), bytes 0, 1 := 0, `1680(1)`. Update: C3; 1: at 0.05 `play_voice_random`; `about_to_land(130)` or `AA4` → 3, else stopped → 2; C1 with the jump. 2: the same test → 3; C1 with. 3: C5; stable or water → 4; C1 with. 4: C5; stopped → target speed above 0 → `1680(1)` (the next hop), water → 0x167, else 0x165; not stopped → target float 0; C1 (`084`). Fall damage → 0x3D | none | step as a byte | none | steps 0 to 4 | – | – |
| C12 | `func_8080101C`, `_1158`, `_1178`, `_119C_bsbansack` (the spin of the knockbacks), `_1318`/`_143C`, `_1348`/`_146C`, `_1390`/`_14B4`, `bsbansack_entrypoint_4`, `_5` (0x7D, 0x7E; interrupt C2 with `answer_interrupt_later`) | r/w byte 0, float 0 (the spin rate at landing), floats 1, 2 (spin from, spin to), timer 0, the model's drawn yaw | `101C(s)` ([D] `int` without `return`): 0: yaw ideal := float 2, applied, model facing 1. 1: float 2 := yaw, drawn yaw := yaw, facing 3, timer 0 := 1.2. 2: float 1 := drawn yaw; the angle from float 1 to float 2 wrapped into [180, 540); float 2 := float 1 + it; timer 0 := 0.5. Byte 0 := s (the timers' values as bit patterns in a2: the O32 slot of a float). `1178` ([D]): byte 0 := 0 (overwritten), `101C(1)`. `119C` → bool: count timer 0 down; 1: rate `remap_clamped(timer, 0, 1.2, 700, 1400)`, the drawn yaw turns by rate × frame time; landed (`about_to_land(1)`) → float 0 := rate, `101C(2)`; false. 2: the drawn yaw := `sin_degrees(remap_clamped(timer, 0, 0.5, 1, 0) × 90)` × (float 2 − float 1) + float 1; true when timer 0 is 0. Exit (equal pair): `101C(0)`, `end_knockback`, C4 leave. Enter (equal but the mode): C4 enter (asm), the animation, `start_knockback(1 or 2)`, `1178`. Update (equal pair): `knocked_into_air` → C3; `knockback_landed` (result unused); `119C` → 0x165; landed → stick → 0x166, C1 (`084`) | none | – | none | timer 0 exactly 0 | – | – |
| C13 | `func_80801560`, `_1588`, `_15B0`, `bsbansack_entrypoint_6` (0x6E); `func_808015E4`, `_160C`, `_1634`, `bsbansack_entrypoint_7` (0x80) | – | the drone: exit `drone_exit` (without arguments: the player in a0, asm), C4 leave; enter C4 (asm), `drone_enter`; update `drone_update`; interrupt C2 with `drone_interrupt`. The rest: exit `leave_rest` (asm), C4 leave; enter C4 (asm), `enter_rest`; update ([D] `int` without `return`): `update_rest` → 0x165 | none | – | none | – | – | – |
| C14 | `func_80801CB4`, `_1CD4`, `_1D20`, `bsbansack_entrypoint_9` (0x165, standing) | r stick, water | exit: C4 leave (`CB4` has no parameter: the player passes through a0, asm). Enter: C4 enter (asm), the idle loop, modes. Update: zone above 0 → 0x166; in water → 0x167; C1 (`084`); fall damage → 0x3D | none | – | none | – | – | – |

Bugs and quirks: thirteen calls without arguments (C6 `400`, `A78`; C7;
C8; C9's exit; C10, C11, C12 enters; C13 four; C14 two): each leaves
the player in a0 (asm checked): passed explicitly (category D). The C's
matching artefacts (`arg | 0`, the `locals` pointer step, `1178`'s
first store) carry no behaviour. Getting in (C8) starts the session at
0.5145; its exit starts it first when it was not started, so the leave
always pairs.

Exceptions: O6: none. O7: C4's, C6's and `101C`'s orders. O8: none.
O9: none. O13: C10's and C11's draws, one each, at step 1.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C byte 0 | the jump's, hop's, spin's step | `sack_step` / `set_sack_step` |
| +0x15D byte 1 | floating (C6) | `sack_floating` / `set_sack_floating` |
| +0x15E byte 2 | inside (C8) | `sack_inside` / `set_sack_inside` |
| +0x15F byte 3 | getting out locked (interrupt 0x7F) | `sack_exit_locked` / `set_sack_exit_locked` |
| +0x16C float 0 | the hop's landing speed (C11); the spin's last rate (C12) | `sack_landing_speed`, `sack_spin_rate` (two views of one slot, in different states) |
| +0x170, +0x174 floats 1, 2 | the spin's start and end yaw | `sack_spin_from`, `sack_spin_to` |
| timer 0 | the spin | 4c-3 `StepTimers` |

No memory; no ROM table; L1: none (the `BansackStruct` and
`ActorLocal_BSBansack` overlays are the views above).

## 4. Types (ids T)

- **T1 `SackJumpStep`, `SackHopStep { Leave = 0, Lift = 1, Rise = 2, Fall = 3, Land = 4 }`**
  (one enum for both, `SackAirStep`) and **`SackSpinStep { Leave = 0, Spin = 1, Settle = 2 }`**
  [preferred]: the setters' parameters; the byte stays raw.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000`, `func_80800084_bsbansack` | `fn sack_button_state<W>(world, player, next, jump_allowed: bool) -> PlayerStateId` | merged (`084` = `000` with `true`) | C1 | fixed |
| F2 | `func_80800100`, `_168`, `_18C`, `_1B0_bsbansack` | `fn sack_dispatch<W>(world, player, otherwise: StateHook<W>)`, `sack_interrupt`, `sack_drone_interrupt`, `sack_interrupt_later` | ported | C2 | fixed |
| F3 | `func_808001D4_bsbansack` | `fn sack_walk_speed<W>` | ported | C3 | fixed |
| F4 | `func_80800238`, `func_808002D4_bsbansack` | `leave_sack_pack_session<W>`, `enter_sack_pack_session<W>` | ported | C4 | fixed |
| F5 | `func_80800368_bsbansack` | `fn settle_on_landing<W>` | ported | C5 | fixed |
| F6 | `func_808003C0`, `_400`, `_A14`, `_A78`, `_AA4` | `fn set_float_physics<W>`, `reset_float_physics`, `start_floating`, `stop_floating`, `sinking_in_water -> bool` | ported | C6 | fixed |
| F7 | `func_80800434`, `_45C`, `_4B0`, `bsbansack_entrypoint_0` | `sack_pack_float_exit`, `_enter`, `_update`, `sack_pack_float_hook` | ported | C7 | fixed |
| F8 | `func_80800508`, `_540`, `_5BC`, `bsbansack_entrypoint_1` | `sack_pack_enter_exit`, `_enter`, `_update`, `sack_pack_enter_hook` | ported | C8 | fixed |
| F9 | `func_80800710`, `_77C`, `_7A4`, `_810`, `bsbansack_entrypoint_2` | `sack_pack_leave_interrupt`, `_exit`, `_enter`, `_update`, `sack_pack_leave_hook` | ported | C9 | fixed |
| F10 | `func_80800AF4`, `_D4C`, `_D78`, `_DAC`, `bsbansack_entrypoint_3` | `fn set_sack_jump_step<W>`, `sack_pack_jump_exit`, `_enter`, `_update`, `sack_pack_jump_hook` | ported | C10 | fixed |
| F11 | `func_8080101C`, `_1158`, `_1178`, `_119C` | `fn set_spin_step<W>`, `end_spin`, `start_spin`, `update_spin -> bool` | ported | C12 | fixed |
| F12 | `func_80801318`/`_143C`, `_1348`, `_146C`, `_1390`/`_14B4`, `bsbansack_entrypoint_4`, `_5` | `sack_pack_ow_exit` (both), `sack_pack_ow_enter`, `sack_pack_ow_heavy_enter` (thin, over `fn start_sack_ow<W>(…, mode: u8)`), `sack_pack_ow_update` (both), `sack_pack_ow_hook`, `sack_pack_ow_heavy_hook` | `143C`, `14B4` merged (equal); the rest ported | C12 | fixed |
| F13 | `func_80801560`, `_1588`, `_15B0`, `bsbansack_entrypoint_6` | `sack_pack_drone_exit`, `_enter`, `_update`, `sack_pack_drone_hook` | ported | C13 | fixed |
| F14 | `func_808015E4`, `_160C`, `_1634`, `bsbansack_entrypoint_7` | `sack_pack_rest_exit`, `_enter`, `_update`, `sack_pack_rest_hook` | ported | C13 | fixed |
| F15 | `func_80801680`, `_A04`, `_A30`, `_A64`, `bsbansack_entrypoint_8` | `fn set_sack_hop_step<W>`, `sack_pack_hop_exit`, `_enter`, `_update`, `sack_pack_hop_hook` | ported | C11 | fixed |
| F16 | `func_80801CB4`, `_1CD4`, `_1D20`, `bsbansack_entrypoint_9` | `sack_pack_idle_exit`, `_enter`, `_update`, `sack_pack_idle_hook` | ported | C14 | fixed |

62 functions: 59 ported, 3 merged into others (F1's `084`, F12's
`143C`, `14B4`); none split, deferred or dropped. Helper without an
original: `start_sack_ow` (F12's two enters differ only in the mode).

## 6. The cut

One file `states/banjo/sack_pack.rs` (944 lines of C). The longest are
C10's update (53 lines of C) and C11's (45) and step setter (71: its
step 1 becomes a private `fn start_hop`); none passes 50 in Rust.

## 7. Idioms

- C2: `match` on `InterruptId` with 0x7F, 0x80, 0xC and the fallback;
  the fallback is a `StateHook<W>` argument (the C's callback).
- The jump's and hop's tests "C1 without / with the jump" are
  `sack_button_state(…, false / true)`.
- C12's wrap: `angle_difference` (bt_core) then the two adds, in the C's
  order (no `rem_euclid`).
- Random draws by `Rng::next_float_in(0.96, 1.04)` (U3's form).

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/ban/sack` | `states::banjo::sack_pack` (the mapping's) | fixed |
| N2 states | 0x163 `SACK_PACK_ENTER`, 0x164 `SACK_PACK_LEAVE`, 0x165 `SACK_PACK_IDLE`, 0x166 `SACK_PACK_HOP`, 0x167 `SACK_PACK_FLOAT`, 0x169 `SACK_PACK_JUMP`, 0x6E `SACK_PACK_DRONE`, 0x7D `SACK_PACK_OW`, 0x7E `SACK_PACK_OW_HEAVY`, 0x80 `SACK_PACK_REST` | preferred (Q-4dS4-4) |
| N3 interrupts (4c-3's constants) | 0x7F `LOCK_SACK_EXIT`, 0x80 `UNLOCK_SACK_EXIT` | preferred |

## 9. For the specification and the adapter

- Stubs: the backpack and pack calls, zones and depths, the sounds,
  footsteps, physics setters, the knockback functions, `drone_*`,
  `*_rest`, `about_to_land`, `slip_requested`,
  `will_take_fall_damage`, the random source (O13: its draws counted).
- Thresholds: the marks (±1 ulp); 0.42, 0.515, 0.8, 0.95 as their
  tests; depth exactly 80; target speed 0 and the smallest positive;
  timer 0 exactly 0; the wrap's 0, 180 and 360 edges.
- Interrupts 0x7F, 0x80, 0xC and one other into each of the four hooks.
- C8's exit before and after 0.5145 (byte 2 clear and set).

## 10. Considered and rejected

- **One hook for the jump and the hop:** their steps differ in five
  places; two setters and two updates.
- **A parameterised getter for 0x7D and 0x7E:** a getter takes only the
  script; two thin enters over `start_sack_ow`.

## 11. Open questions

The group's (kazooie.md §11): Q-4dS4-4 (the names; §8 there corrected:
0x6E is the drone, 0x7D and 0x7E the knockbacks, 0x80 the rest).
Answered 2026-11-18 by P1-04 (the names (P) into 4c-3's block).

Demands: on 4c-4: `push_depths`, `pop_depths` (`WaterState`, as
planned), `knockback_landed` (planned), `reset_terminal_velocity`
(planned); on 4c-5: `set_backpack_state`, `backpack_state`,
`set_pack_shown`, `play_hop_cycle`, `step`, `step_variant`,
`play_voice_random`; on 4c-3: the interrupt constants (N3).

## 12. Checks

- [x] All 62 functions read in full; each in one §5 row (59 + 3 = 62).
- [x] The thirteen argument-less calls checked in the assembly.
- [x] Two random draws stated; no stop point.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/sack_pack.rs`).
- [ ] Not checked: whether interrupt 0xC has a sender while Banjo is in
      the sack (4c-3's table of senders).
