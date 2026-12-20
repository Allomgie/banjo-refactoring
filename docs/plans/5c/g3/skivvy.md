# Plan: `actors::npc::skivvy` (from `ch/factory/workerdirty.c`, `ch/factory/workerwear.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 4 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

The six Skivvies of Grunty Industries (kind 0x170, placement variants
0x32..0x37 give the worker index) and their clothing (0x239). Washer
Banjo (form 0x40) talks a dirty Skivvy into the washing machine (4d T1
`washing_machine.md`), which drives the Skivvy through `SkivvyWorld`
(P2-169: entry points 1 to 3); the Skivvy passes the commands on to its
clothing by message 0x21. Washed Skivvies sparkle; when all six are
washed (flag 0x433) the last one's dialog 0x1350 gives jiggy 0x36. 39
functions: the Skivvy 30, the clothing 9.

## 2. Contract (ids C)

The Skivvy's data block 0 is `SkivvyBlock` (T2): the clothing's link
(word 0, the marker), the sparkle time (+8) and carry (+0xC), the stage
byte (+0x10, T1). Block 1 is the expression. The clothing's block 0 is
`ClothingBlock` (T5).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfactoryworkerdirty_entrypoint_0`, `chfactoryworkerwear_entrypoint_0` | – | – | descriptors (the Skivvy: update C9, first update C6, on remove C7, message C14; the clothing: update C33, first update C31, on remove C32, message C37) | – | registry rows | – |
| C2 | `8080000C` (request clothing) | – | `defer_message(actor, 1)` (→ `AFTER_LOOP`) | – | – | – | – |
| C3 | `8080002C` (release clothing) | block link | `send_to_marker(link, OWNER_GONE, 0)`; link := none | the link sent without a test (a zero marker: the framework's own test) | – | – | – |
| C4 | `80800068` (command clothing) | – | link some → `send_to_marker(link, CLOTHING_COMMAND, command << 16 \| value as u16)` | the argument is two `s16` read as one word (big-endian: the command high; checked in the assembly) | – | – | – |
| C5 | `808000AC` (set stage) | block, behaviour bit 30 | **3** C2; `set_model_keeping_animation(0x83B, marker's)`; `play_animation(2)`; `play_one_shot`. **4, 5, 6** C4(1, 1 / 2 / 3). **7, 8** `play_animation(4)`; `set_model_keeping_animation(0x803)`; by the old stage: **6** C3, sparkle time := 8, carry := 0, C23, bit 30 := false; **1** ending → time 8, carry 0, else time 0; bit 30 := true; model 0x803 again. Then stage := the new one | K&R | stages of T1 | – | – |
| C6 | `8080025C` (first update) | block, target yaw | stage := 1; link := none; C18 and C20 and not ending and `collected_state(jiggy 0x36)` = 0 → point := position + 100 along the yaw (`func_800EEB9C`; the yaw and 100 passed as bits [D]), `spawn_collectible(jiggy 0x36, point, 3, None)`; ending → C5(8); else C22 → C5(7); target yaw := yaw | – | – | – | – |
| C7 | `80800340` (on remove) | – | block 0 read (unused); C30 | – | – | – | – |
| C8 | `8080036C` | – | `play_one_shot` | – | – | – | – |
| C9 | `80800394` (update) | block, state | C28; state 2 → `play_one_shot` at 0.5 [D: bits]; stopped → `play_animation(3)`. Stage **1** no dialog active → at 0.13, 0.215, 0.27 or 0.34 C8; one-shot at 0.4 [D]; `deflect_projectiles(position, 120, 0, 70, 0xA)`; C10. **2** deflect. **3** C5(4). **7, 8** no dialog and `has_passed(0.46)` → one-shot; time > 0 → carry += `remap_clamped(time, 0, 8, 0, 5)`; n := `truncate_to_i32(carry)` (§6.1 stop point); `emit_particles(position, None, 1, n, sparkle)`; carry −= n; `countdown(time)`; deflect; C16; C11 | – | – | – | – |
| C10 | `8080061C` (talk, dirty) | Content T4, behaviour bit 30 | form 0x40 → record washer; C17 ≠ 0 → T4 washer's first dialog := its second; bit 30 := false. Else the plain record. `approach(position, record)`: 0x134C, 0x134D → `set_main_player_control_lock_at(1, position)`, C5(2); other some → lock at (1, position); none → nothing | the bit cleared as a byte mask on +0x74 (bit 30 of the word) | – | – | – |
| C11 | `80800700` (talk, clean) | Content T4 | T4 clean's first dialog := C18 ? 0x1350 : C21 = 1 ? 0x134F : 0x134E; `approach(position, record)` some → lock at (1, position) | – | – | – | – |
| C12 | `80800788` (dialog ended) | – | 0x134C, 0x134D → `set_main_player_control_lock(0)`, `main_player_interrupt_with_marker(WASH_WORKER, own)`. 0x1350 → C24, lock 0, `spawn_collectible(jiggy 0x36, position, 0, None)`. Others lock 0 | – | – | – | – |
| C13 | `80800828` (dialog choice) | – | 0x134E → C21; else 0 | – | – | – | – |
| C15 | `80800864` (spawn clothing) | block link | `spawn_at_actor(0x239, actor)` (re-read [O8]); link := its marker (`kit::link`) | – | – | – | – |
| C14 | `808008A4` (message) | – | `AFTER_LOOP` → C15, → 0. `DIALOG_CAMERA` → animation 0x35E ? framing 0 : 1 → `set_shot_scaled(framing, scale)`, 1. `DIALOG_ENDED` → C12, 1. `DIALOG_CHOICE` → C13. `RESOURCES_ACQUIRED` → C29, 1; `RELEASED` → C30, 1. Others 0 | – | – | – | – |
| C16 | `80800994` | – | `turn_yaw(0.3, 3, 300)` [D: bits] | `int` without `return` | – | – | – |
| C17 | `808009C0` | – | `progress_counter(0x42D, 6)` | no `return` in the C; the assembly returns the counter (checked) | – | – | – |
| C18 | `808009E4` | – | `progress_flag(0x433)` | – | – | – | – |
| C19 | `80800A04` | – | `placement_value()` − 0x32 | – | 0..5 | – | – |
| C20 | `80800A14` | – | `progress_counter(0x42D, 6)` = C19 + 1 | – | – | – | – |
| C21 | `80800A54` | – | the flags 0x42D..0x432 clear, counted (six reads in order) | – | – | – | – |
| C22 | `80800AB4` | – | C18 or flag 0x42D + C19 | – | – | – | – |
| C23 | `80800AF8` (mark washed) | – | set 0x42D + C19 (called without the actor [D]); counter (0x42D, 6) = 0x3F → set 0x433 | `int` without `return` | – | – | – |
| C24 | `80800B40` | – | `set_progress_counter(0x42D, C19 + 1, 6)` (the actor missing [D]) | overwrites the six flags with the reward worker's number (as the C; 0x433 stays set) | – | – | – |
| C25 | `chfactoryworkerdirty_entrypoint_1` (`set_wash_phase`) | – | `actor_of_marker(worker)`; phase 1 → C5(3); 2 → C5(5); 3 → C5(6); 4 → C5(7); others nothing | worker `None`: the C reads through a null marker (O3: `expect`, the machine always passes its worker) | – | – | – |
| C26 | `…_2` (`pull_worker`) | – | `MessageReplies::set_vector(origin)`; `set_float(amount)` (D); C4(3, 0) | – | – | – | – |
| C27 | `…_3` (`spin_worker`) | – | `set_float(speed)`; C4(2, 0) | – | – | – | – |
| C28 | `80800C98` (expression) | block 1 | present → animation 0x35D: `timer_within(0.4, 0.75)` [D: bits] → `expression_entrypoint_18(1)`; other animations → the same call; `update_expression(own, None)` | – | – | – | – |
| C29 | `80800D48` | block 1 | none → `acquire_expression(1, 0x8F)`, `set_look_limits(60, 15)`, `set_range(1200)` [D: bits] | `s32` without `return` | – | – | – |
| C30 | `80800DB4` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C31 | `80800100_chfactoryworkerwear` (first update) | block stage | stage := 0 | the C's comment calls it the despawn hook; the descriptor's slot is the first update | – | – | – |
| C32 | `80800124_chfactoryworkerwear` (on remove) | – | – (empty) | – | – | – | – |
| C33 | `8080012C_chfactoryworkerwear` (update) | block | mode **2** position := `lerp(start, target, progress)`; scale := `lerp(progress, start scale, 0.4)`. **3** roll += spin × frame. **4** `emit_particles(position, None, 1, 5, sparkle)`; as 2, y += `sin_degrees(progress × 180)` × 30 | – | modes of T6 | – | – |
| C34 | `8080000C_chfactoryworkerwear` (set mode) | block | **2** start scale := scale; start := position; `set_target_class(1)`. **3** position := target; yaw := `normalize_degrees(yaw + 180)`; scale := 1. **4** roll := 0; scale := 0.4; `set_model_keeping_animation(0x83C)`. Then `play_animation(mode)` | K&R | – | – | – |
| C35 | `80800260_chfactoryworkerwear` (stage command) | block stage | stage := value; 1 → C34(2); 2 → C34(3); 3 → C34(4) | `int` without `return` | – | – | – |
| C36 | `808002E4_chfactoryworkerwear`, `80800320_chfactoryworkerwear` | block | target := `MessageReplies::vector()`; progress := `MessageReplies::float()` (D) / spin := float | – | – | – | – |
| C37 | `80800350_chfactoryworkerwear` (message) | – | `CLOTHING_COMMAND`: high half 1 → C35(low); 2 → C36 spin; 3 → C36 path. `OWNER_GONE` → `mark_marker_for_deletion(own)`. → 0 always | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random:
none.

## 3. State (ids T)

T4 `SkivvyState { washer_talk, clean_talk }` in `Content::npc`: the two
approach records whose first dialog C10 and C11 write (K6; initial value
the ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/skivvy.rs`: T1 `SkivvyStage`
(DIRTY 1, IN_WASHER 2, UNDRESSING 3, CLOTHES_OFF 4, CLOTHES_PULLED 5,
CLOTHES_SPUN 6, WASHED 7, CREDITS 8), T2 `SkivvyBlock`, T3 `SkivvyData`,
T4 (§3), T5 `clothing::ClothingBlock`, T6 `clothing::modes` (HANGING 1,
FLYING 2, SPINNING 3, CLEAN 4), `messages::CLOTHING_COMMAND` (P1-01);
`OWNER_GONE` and `WASH_WORKER` are 4d's.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfactoryworkerdirty_entrypoint_0` | `skivvy_info` | ported | C1 | fixed |
| F2 | `8080000C` | `request_clothing` | ported | C2 | fixed |
| F3 | `8080002C` | `release_clothing` | ported | C3 | fixed |
| F4 | `80800068` | `command_clothing(link, command, value)` | ported | C4 | fixed |
| F5 | `808000AC` | `set_stage` | ported | C5 | fixed |
| F6 | `8080025C` | `first_update` | ported | C6 | fixed |
| F7 | `80800340` | `on_remove` | ported | C7 | fixed |
| F8 | `8080036C` | `step_sound` | ported | C8 | fixed |
| F9 | `80800394` | `update` | ported | C9 | fixed |
| F10 | `8080061C` | `talk_dirty` | ported | C10 | fixed |
| F11 | `80800700` | `talk_clean` | ported | C11 | fixed |
| F12 | `80800788` | `dialog_ended` | ported | C12 | fixed |
| F13 | `80800828` | `dialog_choice -> i32` | ported | C13 | fixed |
| F14 | `80800864` | `spawn_clothing` | ported | C15 | fixed |
| F15 | `808008A4` | `on_message` | ported | C14 | fixed |
| F16 | `80800994` | `turn_to_target` | ported | C16 | fixed |
| F17 | `808009C0` | `washed_mask -> i32` | ported | C17 | fixed |
| F18 | `808009E4` | `all_washed -> bool` | ported | C18 | fixed |
| F19 | `80800A04` | `worker_index -> i32` | ported | C19 | fixed |
| F20 | `80800A14` | `is_reward_worker -> bool` | ported | C20 | fixed |
| F21 | `80800A54` | `unwashed_count -> i32` | ported | C21 | fixed |
| F22 | `80800AB4` | `is_washed -> bool` | ported | C22 | fixed |
| F23 | `80800AF8` | `mark_washed` | ported | C23 | fixed |
| F24 | `80800B40` | `mark_reward_worker` | ported | C24 | fixed |
| F25 | `chfactoryworkerdirty_entrypoint_1` | `set_wash_phase(worker, phase)` | ported | C25 | fixed |
| F26 | `chfactoryworkerdirty_entrypoint_2` | `pull_worker(worker, origin, amount)` | ported | C26 | fixed |
| F27 | `chfactoryworkerdirty_entrypoint_3` | `spin_worker(worker, speed)` | ported | C27 | fixed |
| F28 | `80800C98` | `update_expression` | ported | C28 | fixed |
| F29 | `80800D48` | `acquire_expression` | ported | C29 | fixed |
| F30 | `80800DB4` | `release_expression` | ported | C30 | fixed |
| F31 | `chfactoryworkerwear_entrypoint_0` | `clothing::clothing_info` | ported | C1 | fixed |
| F32 | `8080000C_chfactoryworkerwear` | `clothing::set_mode` | ported | C34 | fixed |
| F33 | `80800100_chfactoryworkerwear` | `clothing::first_update` | ported | C31 | fixed |
| F34 | `80800124_chfactoryworkerwear` | `clothing::on_remove` (empty) | ported | C32 | fixed |
| F35 | `8080012C_chfactoryworkerwear` | `clothing::update` | ported | C33 | fixed |
| F36 | `80800260_chfactoryworkerwear` | `clothing::on_stage` | ported | C35 | fixed |
| F37 | `808002E4_chfactoryworkerwear` | `clothing::take_path` | ported | C36 | fixed |
| F38 | `80800320_chfactoryworkerwear` | `clothing::take_spin` | ported | C36 | fixed |
| F39 | `80800350_chfactoryworkerwear` | `clothing::on_message` | ported | C37 | fixed |

39 originals, 39 entries. 4d T1's `SkivvyWorld` is implemented by the
world with F25..F27 (signatures as T5 of `washing_machine.md`:
`Option<MarkerId>`, `&Vec3`, `f32`).

## 6. The cut

`skivvy.rs` (the mapping's one target for both TUs) with the clothing
in an inline module `skivvy::clothing` (its own kind; the mapping puts
both TUs on `skivvy`: the inner module keeps the two kinds' hooks
apart, no other change). `SkivvyData` and T4 in `Content::npc`. 696
lines of C.

## 7. Idioms

- C4's packed argument as `(command as i32) << 16 | (value as u16) as
  i32` in one place; C37 splits it the same way (the adapter checks the
  word).
- The worker flags as `GameFlag(0x42D + index)` with the index from
  C19; the six-bit counter over the same flags is 4b's
  `progress_counter` (C17, C20, C23, C24).

## 8. Names (ids N)

N1 flags 0x42D..0x432 (`GI_SKIVVY_WASHED`), 0x433 (`GI_ALL_SKIVVIES_WASHED`).
N2 jiggy 0x36. N3 models 0x803 (clean), 0x83B (undressed), 0x83C (the
clean clothing). N4 messages `skivvy::messages::CLOTHING_COMMAND` 0x21
(a module constant of the sending module, P1-01; 5c-1's
`jamjars::messages::MOVE_TABLE` is its own), `OWNER_GONE` 0x2C (4d T3's
global name, P1-03). N5 `WASH_WORKER` (4d T1).
Form 0x40 (Washer) as 4c's constant.

## 9. For the specification and the adapter

- C9: the sparkle count is a stop point (float to int); the adapter
  records n per frame.
- C24 overwrites the six flags with a number (the C's behaviour); the
  specification keeps it, the save shows it.
- C31/C32: the descriptor slots decide (first update clears the stage).

## 10. Considered and rejected

- Merging C29/C30 with the guard's and 5c-2's `boggy_kids::common` (N-12
  across groups): the release is an exact copy, the acquire differs by
  literals (model 0x8F, range 1200); kept per kind (group report).
- A separate `skivvy_clothing` module path outside `skivvy`: the
  mapping names one target.

## 11. Open questions

- **Q-5c3-7** (message ids, with 5c-1, 5c-2, 5c-5): 0x21 and 0x2C named per
  receiver.
  **Answered (2026-12-12, P1-01):** module constants per meaning,
  declared by the defining module: 0x21 is
  `skivvy::messages::CLOTHING_COMMAND` (the sender's), 0x11
  `bovina::messages::FLY_NEAR` (the flies' module is Bovina's), 0x0C
  `piglets::messages::LINE_REQUEST` (the receiver's: the sender is
  outside the group); 0x2C keeps the global `OWNER_GONE` (P1-03).
- **Q-5c3-10** (D-items): `MessageReplies` float pair `func_8010105C` /
  `func_80101068` and `_suexpression_entrypoint_18` have no plan name;
  provisional `set_float`, `float`, `hold_look`.
  **Answered (2026-12-12, P2-24):** the names go into 4a's blocks as (P)
  (wave-4 change: part A's work item); 4a's names win where its plans
  have them.

## 12. Checks

- [x] 39 functions, 39 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/skivvy.rs`); `cargo check` passes
