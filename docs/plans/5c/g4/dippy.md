# Plan: `actors::npc::dippy` (from `ch/dippy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 13 functions of 20 (the
pool's seven, `chdippy_entrypoint_1`, `_2`, `_3`, `80800D84`, `80800D9C`,
`80801110`, `80801200`, are 5d-4's); 450 lines.

## 1. Summary

Dippy the thirsty Diplodocus in Terrydactyland (kind 0x42D,
`chdippy_entrypoint_0`): he talks when the player comes close in the
right form, asks for water (flag 0x328 after the first talk), drinks
once the pool is filled (flag 0x327; cutscene 0x36 is 5d-4's pool), sprays
water and gives the jiggy (0x2A). In the credits (shot 0x61) he only
drinks. His shots use the pod's node camera directly (no phase; §0.5).

**Shared TU** (5-0 §7.2): `dippy.c` also holds 5d-4's pool. Two
particle scripts are used by both parts (the splash, the falling water;
T1) and the spray's particles end in the pool's `chdippy_entrypoint_2`
(a callback, R-hook): **Q-5c4-6**.

## 2. Contract (ids C)

No local or data block (the descriptor gives none). The state is the
territory word's bits 15..10 (§0.3).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chdippy_entrypoint_0` | – | – | the descriptor (`dippy_info`) | – | the registry's row | – |
| C2 | `80800018` (first update) | territory word | credits := `in_cutscene()` [`_glcutDll_entrypoint_20`] and `credits_shot()` [`_chcredits_entrypoint_1`, 4d L2 C122] = 0x61; `prop_position(0x3AD, &mut point)` [`_gccubesearch_entrypoint_3`, 4b g1]; `territory_group` := `territory_group_at(point)` + 1; the volume view (bits 9..4, Q-5c4-3) := 1; flag 0x327 → set 0x328; C7(14 if credits else 1) | the group + 1 truncated to 7 bits | – | – | – |
| C3 | `808000D8` (update) | state | 1: C6. 3: `has_passed(0.6)` → `show_intro_text(0x18B9, 0xE, 1, 0)` [`_chintrotext_entrypoint_1`, 4d L4]; C8; `is_stopped` → `say(marker, 0x17E9, 6, position, 0xAC)`, C7(5). 4: C9; stopped → 0x327 → C7(10); else `say(0x17EA, 7)`, C7(5). 6, 9, 13: stopped → C13, C7(1). 7: C10; stopped → `say(0x17EB, 6)`, C7(8). 10: C11; stopped → `say(0x17EC, 6)`, C7(8). 11: stopped → `say(0x17ED, 7)`, C7(12). 14: C10; stopped → C7(15) | – | states 1, 3, 4, 6, 7, 9..11, 13, 14, other (nothing) | – | – |
| C4 | `80800374` (message hook) | – | `DIALOG_ENDED`: C5(the text half), 1. `SHOT_END`: 0x47 → C7(7), 4; 0x37 → C13, `cutscene_runs(0x36)` [`_glcutDll_entrypoint_19`] → `leave_cutscene()` [`_glcutDll_entrypoint_17`, 4d L2 C21], 4; other shots 3. `ACTIVATED`: cutscene 0x36 runs → `clear_activity_radius(actor, true)` [`_subaddieDll_entrypoint_4`], C7(2), C12(0x47, 0x2030); 1. Others 0 | the text as the argument's high half | each message | – | – |
| C5 | `8080047C` (dialog ended) | – | text − 0x17E9: 0, 1 → C7(6); 2 → C7(10); 3 → `collect_jiggy(0x2A, 1, 0)` [`func_800D0C78`, 5a-5], C7(9); 4 → C7(13); else nothing | K&R: the actor as a word, the text unsigned; no return value (the caller ignores it) | 0..4, other | – | the returned register |
| C6 | `80800530` (talk check) | – | player := `main_player`; `func_8010D23C()` (4a g3 `player_sense` C2, provisional `player_free`) and `is_stable(player)` and `has_transformation_in(player, 0x601)` and `func_8010C500(actor)` (4a g3, provisional `player_near`): not 0x328 → C7(3); else `button_pressed(0, 1)` [`func_80016B30`] = 1 and `can_talk_on_button(player, −1, 0)`: `player_position(&mut p)`; not `yaw_within(yaw_of(player), yaw_from_to(p, position), 60)` [`func_800F20BC`, `func_800F1DF4`] → `cancel_talk(player)`; else C7(11 if 0x327 else 4) | – | – | – | – |
| C7 | `80800654` (set state) | state, `visible` | `bone_point(marker, 5, &mut p)` [`_subaddieskeleton_entrypoint_3`; a fourth argument the callee does not read]; `play_animation(state)`; `visible := true`; 1, 2 → false; 3: set 0x328, C12(0x29, 0x30); 4, 7, 11: C12(0x2E, 0x30); 5, 8, 12: C12(0x31, 0x30); 6: C12(0x37, 0x30), `play_quick(actor, p, sound)` [`_subaddieaudioquick_entrypoint_2`]; 9, 13: C12(0x37, 0x30); 10: C12(0x34, 0x30) | – | states 1..15 | – | – |
| C8 | `80800800` (drink sounds) | – | t := `timer`; frame := `frame_counter()`; `bone_point(5)`; `play_quick_at_times(sound, times)` [`_4`] twice and `play_quick_at(sound, time)` [`_3`] three times (0.43, 0.9, 0.61) in the C's order; 0.61 < t < 0.66 and an even frame and `bone_point_if_drawn(marker, 4, &mut p)` [`_subaddieskeleton_entrypoint_2`] → `particles_at(p, None, 1.0, 1, drip script)` [`func_800BBCB8`] | – | – | – | – |
| C9 | `80800948` (gulp) | – | `bone_point(5)`; `play_quick_at(gulp, 0.4)` | declared `int`, returns nothing (no caller reads it) | – | – | – |
| C10 | `80800990` (loud gulp) | – | `bone_point(5)`; `play_quick_at(sound, 0.15)` | the sound record is typed as floats in the C (the bits are the record) | – | – | – |
| C11 | `808009D8` (spray) | – | t := `timer`; `bone_point(5)`; two `play_quick_at_times`; mouth := `bone_point_if_drawn(4)`: drawn and mouth.y < 1500 → bones 5 and 7 at y 1500: `particles_at(…, 1.5, 1, splash script)` each. t > 0.3 and `frame_flag` and mouth.y > 1500 [G1] → pair := `random_int(0, 3)`; bones 5..8; emitter := `new_emitter(1)`; `set_velocity_cone(emitter, −45, yaw − 25, 25, −25, yaw + 25, 75)`; `set_flags(0x1200)`; `emitter_preset(emitter, mouth, None, 1.0, water script)`; `func_800BA4D0(emitter, 1500)` (provisional `set_limit`); `func_800BA544(emitter, pool::particle_landed)` (provisional `on_particle_end`; the callback is 5d-4's, Q-5c4-6); `emit_between(emitter, bone a, bone b, 1)` [`func_800BA1D0`] | the yaws truncated to `i16` and `i32` | the pair rows 0..3 | `random_int` | – |
| C12 | `80800CBC` (start shot) | `kind_latch` | latch → `release_pod_camera()`, flags \| 0x2000; `cutscene_runs(0x36)` → flags \| 0x800; `start_node_camera(marker, 0, shot, flags)`; latch := true | – | – | – | – |
| C13 | `80800D44` (end shot) | `kind_latch` | latch → `release_pod_camera(actor)` (an argument the callee does not read), latch := false (the byte's bit 4) | – | – | – | – |

G rows: **G1** C11 the mouth's point is read when `bone_point_if_drawn`
gave none (the C reads an unset local): "dippy: spray without a mouth
point".

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T1 `DippyData`** (ROM): the animation table, the sound records (nine)
  and their time lists (four), the drip script, the splash and water
  scripts (also read by 5d-4's pool, Q-5c4-6), the bone pairs (four rows),
  the framing none.

## 4. Types (ids T)

```rust
pub mod states { /* IDLE 1, CUTSCENE 2, FIRST_TALK 3, ASKING 4, WAITING 5,
    DONE_ASKING 6, DRINKING 7, AFTER_DRINK 8, JIGGY_GIVEN 9, SPRAYING 10,
    TALK_AGAIN 11, AFTER_TALK 12, DONE 13, CREDITS_DRINK 14, CREDITS_END 15 */ }
pub const SHOT_FILLED: i32 = 0x47; pub const SHOT_END_TALK: i32 = 0x37;
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chdippy_entrypoint_0` | `dippy_entry`, `dippy_info` | ported | C1 | fixed |
| F2 | `80800018` | `first_update` | ported | C2 | fixed |
| F3 | `808000D8` | `update` | ported | C3 | fixed |
| F4 | `80800374` | `on_message` | ported | C4 | fixed |
| F5 | `8080047C` | `dialog_ended(world, actor, text)` | ported | C5 | fixed |
| F6 | `80800530` | `talk_check` | ported | C6 | fixed |
| F7 | `80800654` | `set_state` | ported | C7 | fixed |
| F8 | `80800800` | `drink_sounds` | ported | C8 | fixed |
| F9 | `80800948` | `gulp` | ported | C9 | fixed |
| F10 | `80800990` | `loud_gulp` | ported | C10 | fixed |
| F11 | `808009D8` | `spray` | ported | C11 | fixed |
| F12 | `80800CBC` | `start_shot(world, actor, shot, flags)` | ported | C12 | fixed |
| F13 | `80800D44` | `end_shot` | ported | C13 | fixed |

13 originals, all ported. Bundle `DippyWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, PodWorld,
SpatialWorld, CollectiblesWorld, SoundWorld, RenderWorld, FrameworkWorld,
EngineWorld.

## 6. The cut

`dippy.rs`; the pool's module is 5d-4's.

## 7. Idioms

- C5's K&R signature: a typed `(actor, text: u32)`; the unused third
  parameter dropped (the caller's second half; not read).
- C11's G1 as `Option` on the bone point with an `expect` of G1's
  message.

## 8. Names (ids N)

N1 texts 0x17E9..0x17ED, 0x18B9; voice 0xAC. N2 flags 0x327 (pool
filled), 0x328 (asked). N3 shots 0x29, 0x2E, 0x31, 0x34, 0x37, 0x47 and
pod flags 0x30, 0x800, 0x2000, 0x2030. N4 jiggy 0x2A. N5 prop 0x3AD.
N6 the form mask 0x601.

## 9. For the specification and the adapter

- C8 to C11: the sound and particle calls in order.
- C11: the random pair; the callback's identity (R-hook).
- G1: its input.

## 10. Considered and rejected

- 5c-5's `dialog_shot`: Dippy has no phase, only the latch (§0.5).

## 11. Open questions

- **Q-5c4-6**: `dippy.c`'s two particle scripts (splash, falling water)
  are read by Dippy and by 5d-4's pool, and Dippy's spray names the pool's
  `chdippy_entrypoint_2` as its particles' end callback. Planned: the
  scripts in `DippyData` (this unit), the pool reads them there; the
  callback is 5d-4's function, reached by path (`dippy_pool::particle_
  landed`, provisional) as a `fn` value (R-hook). Alternative: the scripts
  in 5d-4's data and Dippy reads them there. For 5d-4 and the coordinator;
  recommendation: as planned (the spray is the first user in the file).
  **Settled (2026-12-12, P3-04):** answered by 5d-4, which agrees with
  the plan (the scripts in `DippyData`, the pool's callback by path).
