# Plan: `actors::npc::king_jingaling` with `king_jingaling::throne_room_prop` (from `ch/kingjinjo.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0.

## 1. Summary

**King Jingaling** in his throne room in Jinjo Village: greets the
player (who is walked to him), gives the first jiggy, sends the player to
Bottles' house; after the sapping cutscene (flag 0x360) he wanders as a
zombie, groans, attacks when struck or faced. His **throne-room prop**
(second kind) plays ambient sounds and picks a model variant by the
flags. 17 functions; four are entries of `dialog_shot` (§0.5).

## 2. Contract (ids C)

Data block 0 is T1 (`KingJingalingBlock`: 4a g3's `SteerResult` and the
king's groan timer at +0x0C). Data block 1 is the expression (4a g1
`expression()`). Views: `kind_value` the shot phase (nine bits, as
Cheato's); `partner` the throne prop's marker; `timer` (+0x58); the
sound source byte +0x5F (4a g1's one-shot source of the actor);
behaviour bit 20 "has a blob shadow" and presentation bit 1 "drawn in
colour" (4a g1 views, §4.2 of 4a's interface); local word 3 (+0x24)
written with `60 × scale` and read by nothing of the kind. The
prop: `kind_value` its model part, lifecycle bit 19 (`kind_latch_2`)
"sounds on". The zombie flag is 0x360 (code literal). The king's
`DIALOG_FRAME_SHOT` answer shifts the high half **arithmetically** (as
maggie's).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chkingjinjo_entrypoint_0`, `chkingjinjo_entrypoint_1` | – | – | descriptors: the king (update C3, alternative update `follow_path`, draw `draw_with_message_setup`, on-remove C5, handlers `damageable_handlers`, first update C2, spawn hook, message C4); the prop (update C14, alternative update `follow_path`, draw C16, first update C13, spawn hook, message C15) | – | registry rows | – |
| C2 | `func_80800018_chkingjinjo` (first update) | block 0, state, the two views, `timer` | `ending_cutscene_runs` → `play_animation(11)`, shadow bit := false. Zombie flag → `props_of_id_and_selector(0x154, 0x32)`'s first point → position; yaw := `next_float_in(0, 360)`; `assign_territory_here`; block 0's steering `reset(position)`; `play_animation(6)`; `set_collidable(true)`; `probe_floor`; shadow bit := true; `timer` := `next_float_in(8, 12)`; groan timer := `next_float_in(4, 6)`; colour bit := true. Else flag 0x3B: flag 0x43 clear → `mark_for_deletion`; else `play_animation(9)`, shadow bit false. Else shadow bit false | K&R; no prop found: the original reads an unset point [port: panic, outside the domain] | the flag combinations | the draws are stubs | – |
| C3 | `func_80800194_chkingjinjo` (update) | state, block 0, `timer`, `target_yaw`, source byte, local word 3 | State 3: C6(greeting). 5: `step_timer(timer)` → the main player's position + (0, 200, 0); `spawn_collectible(JIGGY, point, 1, None)`; `play_animation(4)`. 6: `step_timer(groan timer)` → source 0 → `new_one_shot(position)`; source := `run_sound_script(source, position, groan)`; groan timer := `next_float_in(4, 6)`. Then `Conversation::active()` false and `player_within(position, 1000)` and `step_timer_or_expire(timer)` → `start_dialog(marker, next_int_in(0, 6) + 0x152F, 0x44, position, 0xA5)`, `timer` := `next_float_in(8, 12)`. `noticeable` and `player_in_territory` → `target_yaw` := `yaw_to_player`. Local word 3 := `60 × scale`; `steer(block, yaw, target_yaw, 400, SWAP_HEADINGS)`; `turn_randomly_unless_blocked(block's block, 0x7F, 0.2, 20, 40)`; `turn_after_step(block, 0.1, 4.0, 80)`; `move_actor` (`func_8010B990`, `subsystems::physics::steps`) with 0x1405; `noticeable_player_within(position, 200)` and `faces_player(180, 60)` → `play_animation(8)`. 7: `has_passed(0.3)` → source ≠ 0 and `is_playing` → `stop`; `play_one_shot(position, struck sound)`; stopped → 6. 8: as 6's turn (`turn_yaw(0.1, 4, 80)`) and 7's sound with the attack sound; stopped → 6. 9: C6(after sapping). Last: zombie → `push_out_of_cylinder(main, position, 300 × scale, 0, 90 × scale)`; else animation 0x3A9 and `timer_within(0.55, 0.95)` → `set_look_pause(1)`. `update_expression(None)` | the source byte is a raw 8-bit id (0 none) | states 3, 5..9, others | draws are stubs | – |
| C4 | `func_80800634_chkingjinjo` (message hook) | partner, state | `DIALOG_ENDED` → C9(the dialog high half, the answer low half). `STRUCK` → state ≠ 7 → `play_animation(7)`. `DIALOG_AIM_YOURSELF` → C7. `ACTIVATED`: partner := `first_of_id(THRONE_PROP)`'s marker or none; zombie → `set_model_keeping_animation(0x897, the marker's halfword +0x16)`, `acquire_route`; else: flags 0x1A5, 0x3B clear and no ending cutscene → walk: the point of `props_of_id_and_selector(0x154, 0x33)`, `Drone::reset_walk(main)`, `Drone::set_pass_through(1)`, `Drone::set_on_arrival(forward_player_notice, marker)`, walk to it at 300; C12(5, 0x20); `play_animation(1)`; then `set_model_keeping_animation(0x896, …)`. State 2 → the same walk to selector 0x34, C12(0x17, 0x2020). `acquire_expression(1, zombie ? 0xA5 : 0xAE)`, look limits (60, 20), range 1500. `DIALOG_FRAME_SHOT` → C8(low half, high half arithmetic). `SHOT_END`: argument 1 → C11(3, 1), `start_dialog(marker, 0x1535, 6, position, 0xAE)`, reply 4; else 3. `PLAYER_NOTICE`: state 1 → `start_dialog(0x14FD, 14, position, 0xAE)`; state 2 → `warp_to(0x142, 1)`. `PRE_DRAW` → `standard_pre_draw`, `set_part_selector(3, 0)`. Handled 1, others 0 | K&R; the marker's +0x16 is read as a raw half-word (O1: 4a g2's marker field) | messages, states | – | – |
| C5 | `func_808009D0_chkingjinjo` (on remove) | phase | C10 (called without arguments: the actor passes through the first register [D]); `release_expression(1)` | declared `s32` without a return [D] | – | – | the result |
| C9 | `func_808009FC_chkingjinjo` (dialog ended) | state, `timer` | 0x14FD → set flag 0x1A5, C12(1, 0x30), `play_animation(5)`, `timer` := 0.4. 0x1535 → C10, `play_animation(2)`, `start_cutscene(0x143, 0x65)`. Others: not zombie → phase ≠ 0 → C10; `play_animation(0x3B ? 9 : 3)` | K&R | dialogs, the flags | – | – |
| C6 | `func_80800AE4_chkingjinjo` (approach) | – | `approach(actor, position, record)`; a dialog not 0x1208 → C11(3, 0) | K&R; declared `int` without a return [D] | dialog none, 0x1208, other | – | the result |
| C7 | `func_80800B28_chkingjinjo` (frame the dialog camera) | – | animation 0x3A9 → point := position moved by −50 along yaw, `set_shot_scaled(talk framing, scale)`, `set_shot_position(point)`, `set_shot_direction(rotation)`; else the throne framing and the position | K&R: the animation call passes no actor (the first register carries it [D]); the yaw and scale passed as bits (the callees read the floats) | animation 0x3A9 and not | – | – |
| C8 | `func_80800BBC_chkingjinjo` | phase | F-S5 | – | phase 2 and not | – | – |
| C10 | `func_80800C18_chkingjinjo` | phase | F-S1 | – | – | – | – |
| C11 | `func_80800C60_chkingjinjo` | phase | F-S2 with C7's choice (`dialog_framing`) as framing and position (§0.5²) | no arm for phase 3; the pod's extra fourth argument is not read [D] | phases 0..2 | phase 3 excluded | phase 3 |
| C12 | `func_80800CFC_chkingjinjo` | phase | F-S3 with `speaker: None` (P1-04) | no arm for phase 3; the switch masks the phase to 16 bits (no effect on 0..511) | phases 0..2 | as C11 | as C11 |
| C13 | `func_80800D80_chkingjinjo` (prop's first update) | bit 19, `kind_value`, state | ending cutscene → bit 19 := true, value 1. Flags 0x3B set and 0x43 clear → value 1. Zombie → `play_animation(2)`, bit 19 false, value 2. Else bit 19 true, value 1 | – | the flag combinations | – | – |
| C14 | `func_80800E58_chkingjinjo` (prop's update) | – | state 1 and bit 19 → three `play_one_shot_at_any(position, sound i, times i)`; box (−280, 0, −250)..(170, 400, 80) scaled and moved to the position; `keep_out_of_box(min, max, 10)` | – | – | – | the results |
| C15 | `func_80800F60_chkingjinjo` (prop's message hook) | – | reply 0 | – | – | – | – |
| C16 | `func_80800F74_chkingjinjo` (prop's draw) | – | `set_part_selector(3, kind_value)`, `set_part_selector(4, bit 19)`, `set_standard_draw` | – | – | – | – |

(The rows follow the originals' order in the file; C9 is the dialog
handler, listed after C5.)

Exceptions to O6/O7: none. O9: no stop points.

## 3. State (ids T)

No written ROM variables. Tables (`KingJingalingData`, read-only): the
two approach records (`ApproachDialog`), the groan, struck and attack
sounds, the two framings, the prop's three sounds and times rows.

## 4. Types (ids T)

```rust
/// T1. Data block 0 (R-block).
pub struct KingJingalingBlock { pub steer: SteerResult, pub groan_timer: f32 }
impl KindState for KingJingalingBlock {}
pub const KING_JINGALING_SHOT: ShotParams = ShotParams { owner: PodOwner(0x17) };
pub enum KingApproach { Greeting, AfterSapping }
pub mod states { /* WALKED_TO 1, AFTER_SAPPING_CUTSCENE 2, THRONE 3, GIVING_JIGGY 4,
                    JIGGY_DUE 5, ZOMBIE 6, STRUCK 7, ATTACKING 8, SAPPED 9, ENDING 11 */ }
pub mod throne_room_prop::states { /* IDLE 1, ZOMBIE 2 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chkingjinjo_entrypoint_0` | `king_jingaling_info` | ported | C1 | fixed |
| F2 | `80800018` | `first_update` | ported | C2 | fixed |
| F3 | `80800194` | `update` | ported | C3 | fixed |
| F4 | `80800634` | `on_message` | ported | C4 | fixed |
| F5 | `808009D0` | `on_remove` | ported | C5 | fixed |
| F6 | `808009FC` | `dialog_ended(world, actor, dialog, answer)` | ported | C9 | fixed |
| F7 | `80800AE4` | `approach(world, actor, record: KingApproach)` | ported | C6 | preferred |
| F8 | `80800B28` | `frame_dialog_camera` (with the helper `dialog_framing`) | ported | C7 | preferred |
| F9 | `80800BBC` | `answer_dialog_shot` → F-S5 | merged (§0.5) | C8 | fixed |
| F10 | `80800C18` | `end_shot` → F-S1 | merged | C10 | fixed |
| F11 | `80800C60` | `frame_for_dialog` → F-S2 | merged (phase 3 unobservable; framing by `dialog_framing`) | C11 | fixed |
| F12 | `80800CFC` | `start_node_shot` → F-S3 | merged | C12 | fixed |
| F13 | `chkingjinjo_entrypoint_1` | `throne_room_prop::throne_room_prop_info` | ported | C1 | fixed |
| F14 | `80800D80` | `throne_room_prop::first_update` | ported | C13 | fixed |
| F15 | `80800E58` | `throne_room_prop::update` | ported | C14 | fixed |
| F16 | `80800F60` | `throne_room_prop::on_message` | ported | C15 | fixed |
| F17 | `80800F74` | `throne_room_prop::draw` | ported | C16 | fixed |

17 originals, 17 entry points. Bundle `KingJingalingWorld` over the
traits the rows name (with 4a g3's route kit and player sense, 4c's
drone, 4d L8's `warp_to`, L9's `keep_out_of_box`).

## 6. The cut

`king_jingaling.rs` (F1 to F12), `king_jingaling/throne_room_prop.rs`
(F13 to F17): the mapping's two targets.

## 7. Idioms

- C11's wrapper: `let (framing, point) = dialog_framing(world, actor);`
  then F-S2. `frame_dialog_camera` (C7) is `dialog_framing` plus the
  three setters, so `DIALOG_AIM_YOURSELF` and the wrapper share the choice.
- C4's two walks as one private helper `walk_player_to(world, actor,
  selector)` (the same five calls with a different selector).
- The source byte as `Option<SourceId>` through 4a g1's view.

## 8. Names (ids N)

N1 flags: `KING_SAPPED` (0x360), `BOTTLES_DEAD` (0x3B), `BOTTLES_RAISED`
(0x43), `MET_KING` (0x1A5). N2 `JIGGY` (`CollectibleRef(0x5A, 1)`),
`THRONE_PROP` (actor 0x147), `TALK_ANIMATION` (0x3A9), models
`ZOMBIE_MODEL` (0x897), `KING_MODEL` (0x896). N3 texts: `GREETING`
0x14FD, `GO_TO_BOTTLES` 0x1535, `GROANS` 0x152F (to 0x1535 by the random
range).

## 9. For the specification and the adapter

- C4: `DIALOG_FRAME_SHOT` arguments with bit 31 set (the arithmetic shift).
- C11, C12: phase 3 outside the domain.
- C3: the random draws (`next_int_in(0, 6)` and the float draws) as
  stubs; `func_8010B990` as `subsystems::physics::steps::move_actor`.
- C2: no prop found: outside the domain.

## 10. Considered and rejected

- Keeping C11 as an own copy because of its camera call: the call is the
  same three setters after reads (§0.5²); the copy merges.
- Naming behaviour bit 20 and presentation bit 1 in this module: 4a g1
  owns the views (the blob shadow, the colour draw).

## 11. Open questions

None new. (The marker's half-word +0x16 passed to
`set_model_keeping_animation` is 4a g2's marker field; the porter takes
its view.)

## 12. Checks

- [x] every function has a row and an F id (17)
- [x] stop points: none
- [x] raw values named (arithmetic shift, K&R calls, the source byte)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/king_jingaling.rs`); `cargo check` passed
