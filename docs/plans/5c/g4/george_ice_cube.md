# Plan: `actors::npc::george_ice_cube` (from `ch/mricecube.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 8 functions; 298 lines.

## 1. Summary

George the ice cube in Hailfire Peaks (kind 0x3E7,
`chmricecube_entrypoint_0`): he talks on approach; shot (`SHOT`), he
slides away along his yaw, spins and falls off the edge; 8000 units
down the Lava Side cutscene (map 0x127, cutscene 0x49) starts, in which
he drops into the lava, steams, melts and sets flag 0x31B (the lava pool
cooled); he tells actor 0x439 (message 0x0A, 999). In the ending
cutscene he stands turned round in state 6.

## 2. Contract (ids C)

Local block (T1): the start point (words 0..2), the slide speed (3), the
steam timer (4), the fall speed (5), the spin speed (6). `kind_latch`
(§0.3) is "fall sound played", `kind_latch_2` the model part 3 (C5).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmricecube_entrypoint_0` | – | – | the descriptor (`george_info`): update C3, `follow_path`, draw C5, first update C2, message C4 | – | the registry's row | – |
| C2 | `8080000C` (first update) | local, target yaw, yaw | start := position; word 5 := 0; target yaw := yaw; `set_collidable_to(flag 0x1C9)` [`func_8010A5B0`]; `in_cutscene()` → yaw −= 180, `play_animation(6)`, return; flag 0x31B → `delete_actor(actor)` | – | – | – | – |
| C3 | `808000AC` (update) | state, local, position, yaw, timer, flags | 1: C6. 2: bit 19 := 1; C7; `is_stopped` → play 3. 4: stopped → bit 19 := 0, play 1. 5: dt := `frame_time()` [`func_800D8FF8`]; word 3 := `approach_value(word 3, 200, dt × 150)` [`func_800F15F8`, provisional]; `move_along_yaw(position, target yaw, −(word 3 × dt))` [`func_800EF1B8`]; bit 19 := 1; word 6 := approach(word 6, 100, dt × 120); yaw += word 6 × dt; `distance_squared(position, start)` [`func_800EFC7C`] > 160000 → latch clear → `play_quick(actor, position, fall sound)` [`_subaddieaudioquick_entrypoint_2`], latch := 1; word 5 += dt × 800; y −= dt × word 5; y < start.y − 8000 → `release_pod_camera()`, `start_cutscene(0x127, 0x49)` [`_glcutDll_entrypoint_6`]; else `play_loop(actor, position, 1, slide sound)` [`_subaddieaudioloop_entrypoint_4`]. 8: dt; word 6 toward 100 (dt × 120); word 5 += dt × 800; y −= dt × word 5; yaw += word 6 × dt; y < 600 → y := 600, `play_sound_script(position, sizzle)` [`func_800C4AF0`], play 9, timer 4, `send_to_actor_id(0x439, 0x0A, 999)` [`func_80101180`]. 9: done := `step_timer(timer)`; dt; y := `remap(timer, 0, 4, 400, 600)` [`func_800F12D4`]; `set_scale(remap(…, 0.5, 1))`; `kit::fade::set_alpha(actor, remap(…, 0, 255) as i32)` [`_subaddiefade_entrypoint_1`]; timer > 1 → word 6 toward 0 (dt × 40), C8; yaw += word 6 × dt; done → set flag 0x31B, `leave_cutscene()` [`_glcutDll_entrypoint_17`]. 6: C7; bit 19 := 1; stopped → play 7 | the alpha truncated to `i32` | states 1, 2, 4..6, 8, 9; 3, 7, other (nothing) | – | – |
| C4 | `8080050C` (message hook) | state | `DIALOG_ENDED`: `approach_dialog_ended(actor, text, texts, 5)` [`_subaddiedialog_entrypoint_9`, 5c-5] = 1 → `set_collidable(true)`; state 2 or 3 → play 4; 1. `SHOT` (the argument is the shooter's marker): `clear_prop_flag`; p := position + 300 along yaw (`move_along_yaw`); `put_player_at(player_of_marker(shooter), p)` [`func_800F77E8`; the view Q-5c4-3]; `start_node_camera(marker, 0, 0, 0x831)`; play 5; `clear_activity_radius(actor, true)`; `set_collidable(false)`; `start_music(14)` [`func_800FC660`, provisional]; 1. `MAP_LOADED`: `current_map()` [`func_800EA05C`] = 0x127 and `cutscene_runs(0x49)` → `say(marker, 0x13CC, 4, None, 0xA9)`, play 8, enable(true), word 6 := 100, word 5 := 1200, `start_node_camera(marker, 0, 0x13, 0x2831)`, 1; else 0. `DIALOG_CAMERA`: `set_shot_scaled(framing, scale)`; 1. `ACTIVATED`: map 0x127 and cutscene 0x49 not running → `delete_actor(actor)`; 1. Others 0 | the text as the argument's low-address half | each message | – | – |
| C5 | `80800734` (draw) | – | `set_model_part(3, kind_latch_2)` [`func_800DF744`]; `draw_standard(actor, argument)` [`func_80101870`] | – | – | – | – |
| C6 | `80800778` (approach) | – | `approach_by_form(actor, position, rules, texts, 5)` [`_subaddiedialog_entrypoint_8`, 5c-5] | K&R: the actor as a word; declared `int`, returns nothing (no caller reads it) | – | – | the returned register |
| C7 | `80800850` (timed sound) | – | `play_quick_at(actor, position, sound, 0.1)` [`_subaddieaudioquick_entrypoint_3`] | K&R: 0.1 as bits (§0.2); no return value | – | – | the returned register |
| C8 | `808007B0` (steam) | word 4 | `step_timer_or_expire(word 4)` → low := position at y 200, high := position at y 600; `particles_at(high, Some(low), scale, 5, steam script)` [`func_800BBCB8`]; word 4 := `random_float(0.1, 0.15)` | – | – | `random_float` | – |

G rows: none.

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T2 `GeorgeData`** (ROM): the animation table, the approach rules and
  texts (5c-5's `ApproachRules`, `FormDialog`), the framing, the three
  sound records (fall, slide, the timed one) and the sizzle script, the
  steam script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct GeorgeLocal { pub start: Vec3, pub slide_speed: f32, pub steam_timer: f32,
    pub fall_speed: f32, pub spin_speed: f32 }
pub mod states { /* IDLE 1, TALKING 2, AFTER_TALK 3, CALMING 4, SLIDING 5,
    ENDING 6, ENDING_DONE 7, FALLING 8, MELTING 9 */ }
pub const LAVA_SIDE_MAP: u16 = 0x127; pub const LAVA_CUTSCENE: i32 = 0x49;
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmricecube_entrypoint_0` | `george_entry`, `george_info` | ported | C1 | fixed |
| F2 | `8080000C` | `first_update` | ported | C2 | fixed |
| F3 | `808000AC` | `update` | ported | C3 | fixed |
| F4 | `8080050C` | `on_message` | ported | C4 | fixed |
| F5 | `80800734` | `draw` | ported | C5 | fixed |
| F6 | `80800778` | `approach` | ported | C6 | fixed |
| F7 | `808007B0` | `steam` | ported | C8 | fixed |
| F8 | `80800850` | `timed_sound` | ported | C7 | fixed |

8 originals, all ported. Bundle `GeorgeWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, ApproachWorld,
PodWorld, DialogCameraWorld, SpatialWorld, SoundWorld, MusicWorld,
RenderWorld, FrameworkWorld, EngineWorld.

## 6. The cut

`george_ice_cube.rs` (module by the character; the TU is
`mricecube.c`).

## 7. Idioms

- C4's `SHOT` argument as the shooter's `MarkerId` (the message's
  argument type, 4a g3).
- `kind_latch_2` read by the draw as the model part (no own field).

## 8. Names (ids N)

N1 flags 0x1C9 (collidable at spawn), 0x31B (melted). N2 text 0x13CC,
voice 0xA9. N3 map 0x127, cutscene 0x49; pod flags 0x831, 0x2831, node
0x13. N4 the receiver 0x439 and its message 0x0A (5b's name, §0.4).
N5 music 14.

## 9. For the specification and the adapter

- C3: the slide and fall integration order (frame time read once per
  state per frame).
- C4: the shooter's player (Q-5c4-3's view).

## 10. Considered and rejected

- Merging C6 and C7 into the update: separate originals.

## 11. Open questions

None of its own; Q-5c4-3 (the marker's player view) applies.
