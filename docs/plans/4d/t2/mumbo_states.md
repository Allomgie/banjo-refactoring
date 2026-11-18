# Plan: `actors::transformations::mumbo::states::*` (from `bs/mum.c`, `bs/mum/{cast,still,splat,move,attack}.c`, decomp `dd255b2`)

Group decisions G1 to G7 and the questions Q-4dT2-…: `clockwork_kazooie.md` §0, §11.

## 1. Summary

Mumbo's fifteen land states: idle, land, walk, run, jump, fall, somersault, splat, two
knock-backs, die, rest, drone, the wand attack and the spell cast; his session and his
interrupt answer, which S3's swim reaches through `TransformationsWorld`
(`enter_mumbo_session`, `leave_mumbo_session`, `answer_mumbo_interrupt`: Q-4dT2-5). One
unit with the mapping's modules as inline modules (G1).

## 2. Contract (ids C)

Stop points: C12 (the light's brightness conversion). Draws: C4 (the death voice), C6
(the jump voice's pitch), C12 (the release voice). Wraps: none.

| C | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bsmum` ep2 / ep1 (session) | – | unless previous / next of class 6: hit spheres (sizes 38, 15, 32, 5, …), stick zones, wand shown (U2 `show_wand`); leave: modes, spheres reset, zones, scale 1.0, wand hidden | – | – | – | – | – |
| C2 | `bsmum` ep0 (interrupt of all states but die, drone, knock-backs, splat, cast) | – | `CAST_SPELL` in idle, walk, run or the wand attack → `MUMBO_CAST_SPELL`, `ACCEPTED`; elsewhere `IGNORED`; other codes → 4c-3 `answer_interrupt` | – | – | the code | – | – |
| C3 | `bsmum` ep13, `bsmummove` ep0–2 | target speed | `func_8008DE24` and stable: zone 0 → 0, else lerp(distance, 30, 150); else by zone with the move speeds 80 / 120 / 600 | – | – | zones 0–2 | – | – |
| C4 | die: `80800040`, `808002B8`, exit / enter / update, ep3 | phase, +0x16C | voice by one draw (< 0.5); phases 0 `leave_death`, 1 `start_death(250, 520, −1200)` and animation, 2, 3; update: `update_death`, speed, stable → next phase, 3: speed −10 down to 0; interrupt S1's `answer_death_interrupt` | – | – | phases 0–3 | – | – |
| C5 | drone 0xF5, rest 0xF6 | – | session around S1's drone / rest hooks; drone interrupt `80800130`: 0x3F → 4c-3 answer, then S1's | – | – | – | – | – |
| C6 | jump: `80800000`, `808007A0`, exit / enter / update, ep6 | phase | voice with a random pitch (0.8, 1.1); phases 1–4 with animation and speed; update: flag `FALL_HANDLED` → 4c, else C3; A released while rising or `func_8008D544` false → gravity reset; phases by the animation and the fall distance; exit: next is `MUMBO_LAND` → speed 0 | – | – | phases 0–4 | – | – |
| C7 | fall: exit / enter / update, ep5 | phase | enter: animation, modes, phase 0; update: flag 15 → 4c, else C3; far fall → phase 1; not handled: somersault test, water → swim entry (S3 0xF4); handled and water → `cancel_held_jiggy_dance`; stable → landing / splat | – | – | – | – | – |
| C8 | ow 0xEA, bump 0xEC (`80800BC4` ≡ ep8, `80800BEC`, ep9, `80800C2C`, ep10, ep7, ep11) | – | knock-back modes 1 / 2, animation 0xB7; update: (0xEA) the hurt step at 0.5; done → idle; water and not rising → swim entry; interrupt 4c-3 `answer_interrupt_later` | – | – | – | – | – |
| C9 | somersault 0xEE | – | exit: 4c resets; enter: animation, modes, pitch; update: C3, pitch 180 after far fall else +20, water → swim entry, stable → splat | – | – | – | – | – |
| C10 | idle `still.c` | phase, +0x160 | `idle_next_state` (zone 1/2, A, first person, drone, B, fall, water: the last that holds); fidget table (counter reset at 2, post-increment); land 0xEF: stopped → idle | – | – | phases 0–2 | the table: ROM | – |
| C11 | walk / run `move.c` | – | enter continues the other's animation time; run dust below 200; updates: step sounds at 0.47 / 0.97, C3, zone → idle / walk / run, fall, B, A, … | – | – | – | – | – |
| C12 | wand attack `attack.c` | phase, +0x160 b0, +0x164, +0x168, +0x16C | phases 0–3 (swing, charge up to 3 s, release); sound slot and light (4c-5 `start_source`, 4a lights); light colour from brightness (white or yellow by `func_8001210C(1)`), range; flag 0x2C on during the swing; wand glow U2 ep4 / ep7 / ep5 / ep6 / ep3(60); `set_intensity` | brightness × 255 or × 100 to `i32` | – | phases 0–3 | – | +0x168 has no reader |
| C13 | splat 0xFF | – | enter: session, animation, `land_hard`, sound, speed 0; update: dust above 140, fall, sound at 0.48, done → land, water → swim idle, health 0 → die; interrupt 4c-3 later-answer | – | – | – | – | – |
| C14 | cast 0x11E `cast.c` | phase | phases 1 raise, 2 wait (flag 0x9DE set for the pad), 3 lower (0x9DF cleared), 4 resume; update: 2 waits for 0x9DF; 3 ends to idle or 4c's form state; interrupt: six codes ignored, else 4c-3 answer | – | – | phases 0–4 | – | – |

## 3. State

| Original | Becomes |
|---|---|
| +0x15C | the phase word of die, jump, fall, idle, cast, attack (views, G7) |
| +0x160 | idle loops (idle); the charge sound's slot in byte 0 (attack) [O3] |
| +0x164, +0x168, +0x16C | the wand light; the attack's mark; brightness (attack), slide speed (die) |
| the fifteen getter tables | the getters' `match` |
| the fidget table (ROM) | `IdleFidgets` (typed reference) |

## 4. Types

Declared in `mumbo/states.rs`.

- **T1 [fixed O2]** `MumboDiePhase`, `MumboJumpPhase`, `MumboIdlePhase`, `CastPhase`
  (newtypes, P names); `WandAttackPhase` (enum, a closed set of four).
- **T2 [fixed O3]** scratch views: `mumbo_phase_mut`, `slide_speed_mut`, `idle_loops_mut`,
  `charge_sound`/`set_charge_sound` (O4: 0 none), `wand_light`/`set_wand_light` (O4),
  `attack_mark_mut`, `brightness_mut`.
- **T3** `MumboBounds`; `MUMBO_CLASS`; `IdleFidgets`.

## 5. Functions

| F | Originals | Rust | Kind | C |
|---|---|---|---|---|
| F1 | `bsmum_entrypoint_0` | `mumbo_interrupt` (`TransformationsWorld::answer_mumbo_interrupt`) | interrupt hook | C2 |
| F2 | `bsmum_entrypoint_2`, `_1` | `enter_mumbo_session`, `leave_mumbo_session` | session | C1 |
| F3 | `bsmum_entrypoint_13`; `bsmummove_entrypoint_0`, `_1`, `_2` | `apply_mumbo_stick_speed`; `mumbo_run_speed`, `mumbo_walk_speed`, `mumbo_creep_speed` | helpers | C3 |
| F4 | `func_80800130_bsmum` | `mumbo_drone_interrupt` | interrupt hook | C5 |
| F5 | `func_80800040`, `_808002B8`, `_80800428`, `_80800454`, `_80800484`, `bsmum_entrypoint_3` | `play_die_voice`, `set_die_phase`, `die_exit/enter/update`, `die_hook` (+ thin `die_interrupt`, G6) | state 0xEB | C4 |
| F6 | `func_80800560`, `_588`, `_5B0`, `_entrypoint_4` | `drone_exit/enter/update`, `drone_hook` | state 0xF5 | C5 |
| F7 | `func_808005E4`, `_604`, `_65C`, `_entrypoint_5` | `fall_*`, `fall_hook` | state 0xE9 | C7 |
| F8 | `func_80800000`, `_808007A0`, `_980`, `_9C8`, `_9F8`, `_entrypoint_6` | `play_jump_voice`, `set_jump_phase`, `jump_*`, `jump_hook` | state 0xE8 | C6 |
| F9 | `bsmum_entrypoint_8` + `func_80800BC4` | `ow_exit` | merged (identical, G4) | C8 |
| F10 | `func_80800BEC`, `bsmum_entrypoint_9` | `ow_enter`, `bump_enter` over `ow_enter_with(mode)` | copies with a helper (G4) | C8 |
| F11 | `func_80800C2C`, `bsmum_entrypoint_10` | `ow_update`, `bump_update` over `knockback_next_state` | copies with a helper (G4) | C8 |
| F12 | `bsmum_entrypoint_7`, `_11` | `ow_hook`, `bump_hook` (+ thin `ow_interrupt`) | getters | C8 |
| F13 | `func_80800DC0`, `_DE8`, `_E10`, `_entrypoint_12` | `rest_*`, `rest_hook` | state 0xF6 | C5 |
| F14 | `func_80800FA4`, `_FE0`, `_80801058`, `_entrypoint_14` | `somersault_*`, `somersault_hook` | state 0xEE | C9 |
| F15 | `func_80800000_bsmumstill`, `_808000EC`, `_8080011C` | `idle_next_state`, `next_fidget`, `set_idle_phase` | private | C10 |
| F16 | `func_808001F0`, `_210`, `_24C`, `bsmumstill_entrypoint_0` | `land_*`, `land_hook` | state 0xEF | C10 |
| F17 | `func_808002A4`, `_2D0`, `_300`, `bsmumstill_entrypoint_1` | `idle_*`, `idle_hook` | state 0xE5 | C10 |
| F18 | `func_80800030`, `_068`, `_1D8`, `bsmummove_entrypoint_3` | `run_*`, `run_hook` | state 0xE7 | C11 |
| F19 | `func_80800318`, `_338`, `_444`, `bsmummove_entrypoint_4` | `walk_*`, `walk_hook` | state 0xE6 | C11 |
| F20 | `func_80800000_bsmumsplat`, `_0A0`, `_19C`, `bsmumsplat_entrypoint_0` | `splat_enter/update/exit`, `splat_hook` | state 0xFF | C13 |
| F21 | `func_80800000_bsmumcast`, `bsmumcast_entrypoint_0`–`_4` | `set_cast_phase`, `cast_exit`, `cast_enter`, `cast_interrupt`, `cast_update`, `cast_hook` | state 0x11E | C14 |
| F22 | `func_80800000`, `_054`, `_060`, `_0AC`, `_0E0`, `_1B4` (attack) | `release_charge_effects`, `forget_charge_effects`, `start_charge_effects`, `set_charge_pitch`, `update_wand_light`, `set_attack_phase` | private | C12 |
| F23 | `func_808002E8`, `_344`, `_3DC`, `bsmumattack_entrypoint_0` | `attack_exit/enter/update`, `attack_hook` | state 0xF7 | C12 |

83 originals: 82 planned items (+ helpers `ow_enter_with`, `knockback_next_state` and
the thin hooks), merged 1 pair (F9), split 0, deferred 0, dropped 0. O6/O7: the phase
setters store the phase before its start (kept); none excepted.

## 6. The cut

`mumbo/states.rs` (one file, about 700 lines: 13 inline modules). Option for the
porter: one file per module under `mumbo/states/` if a module exceeds 200 lines
(attack, jump).

## 7. Idioms

- Getters per state; interrupt entries: `mumbo_interrupt` (fall, jump, rest, somersault,
  land, idle, walk, run, attack), `die_interrupt`, `mumbo_drone_interrupt`,
  `ow_interrupt` (both knock-backs, splat), `cast_interrupt`.
- `idle_next_state(world, player, next) -> PlayerStateId`: each later test overrides
  (the original's order), no early return.
- C12's colour: `(brightness * 255.0)` through `truncate_to_i32` (the stop point).

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | 0xE5–0xE9, 0xEA, 0xEB, 0xEC, 0xEE, 0xEF, 0xF5–0xF7, 0xFF, 0x11E | `MUMBO_IDLE`, `_WALK`, `_RUN`, `_JUMP`, `_FALL`, `_OW`, `_DIE`, `_BUMP`, `_SOMERSAULT`, `_LAND`, `_DRONE`, `_REST`, `_WAND_ATTACK`, `_SPLAT`, `_CAST_SPELL` |
| N2 | 0x43 | `InterruptId::CAST_SPELL` (P) |
| N3 | move constants | `mumbo_run_speed` 600, `mumbo_walk_speed` 120, `mumbo_creep_speed` 80 |

## 9. For the specification and the adapter

- Six specs (one per overlay). The session is called across overlays (`bsmum` from the
  five sub-TUs and S3's `bsmumswim`): stubs there.
- Bands: brightness 0..1 and the conversion's large values; the attack timer around 0.4,
  0.2, 0; stick zones 0–2; jump fall distances around 0x82; die speed 10 and 0.
- Draws: C4 one, C6 one, C12 one (each `< 0.5` or a range).

## 10. Considered and rejected

- One module per state file: the mapping's 13 modules hold 2 to 11 functions each;
  inline modules keep the paths without 13 files.
- `ow_update` calling `bump_update`: the original copies the decisions; the helper keeps
  each hook's own call list.

## 11. Open questions

Q-4dT2-5, -13, -16 (in `clockwork_kazooie.md` §11); all answered 2026-11-18 there.

## 12. Checks

- [x] The C of all 83 functions read; each once in §5; alias check passes.
- [x] Stop point C12; draws C4, C6, C12.
- [x] Closed sets: the phases (O2); handles O4.
- [x] No `&mut` output; tables typed.
- [x] Names: S3's N3 calls 0xE5 "Mumbo's walk"; the table's row 0xE5 is his idle
  (`bsmumstill_entrypoint_1`): S3 uses `MUMBO_IDLE` 0xE5 and `MUMBO_JUMP` 0xE8 (a note
  for S3's plan check, no question).
