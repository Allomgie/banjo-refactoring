# Plan: `subsystems::minigame::saucer_of_peril` with `saucer_of_peril::target` (from `ch/flysaucer.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-9 (2026-12-22):** §2 names every original in full (tool 58 = plan 58). Names, messages and flags are main's; the mini-game API is PC_5c-6 §8 (D-W5-83, -84). New §2.1: main's item and the reach (rule 19a) for every callee; where a row's word differs, §2.1 wins. Interrupts: 0x27 `InterruptId::MOUNT`, 0x5F `UNLIMITED_EGGS`; 0x28 and 0x4B stay module constants (`ride.rs` has them private). This unit makes `animation::pool::acquire_controller` `pub` and names the saucer in its doc (Q-PC9-3, D-W5-99). The gas fog's `save_view`, `rebuild_view`, `restore_view` names are the services methods of the draw (C41). Lands after 5c-6 U1 and U4. Details: `wave5/coord/plancheck/PC_5c-9.md`.

Group 5c-9; the group's shared sections are §0 of `balloon_burst.md`.

## 1. Summary

The Saucer of Peril in two kinds. The **saucer** (actor 0x2A2) waits on
its home map (0xD6) until the player boards it (the ride opens with flag
0xEB; four first-time and closed dialogs), walks the player in, and
takes off; the **stage** (0 to 6, kept in a 3-bit flag counter across the
warps) chooses the map: stages 1 to 5 fly one course each on maps 0x124,
0x13C and 0x13B, built from a chain of camera nodes into 4d L8's spline
follower (data block 1). Along the course the stage's **event table**
plays sounds and spawns rows of **targets** (actor 0x2A4) ahead of the
saucer, with node shots of the pod at marks; the player shoots from the
first-person view (the saucer's cabin and two riders are drawn around
it). Each target hit adds its tier plus one to the course score; after
stage 5 the score decides the rewards (a jiggy at 500, a cheato page at
400) or, in a replay or with both given, the record 0x8D. 58 functions:
saucer 47, target 11.

## 2. Contract (ids C)

The saucer's data block 0 `SaucerBlock` (T9): the two animation ids,
the stick's rest point (written by no function: zero), the cabin point,
the speed, the riders' lean, the view, the phase, the stage, the
stick's direction, the dialog shot's phase, the next event, the wind
sound's source and mode, the counter latch. Data block 1: 4d L8's
`SplineFollower` (`new_spline_follower_block`, L8 F28). The local block
words 4..6: the course point (T12). The actor's `timer` (5-0 T25) is the
finish's wait; the loop sound's source byte (+0x5F, 4a g1) the engine's;
lifecycle bit 20 `kind_latch` "the ride is open", bit 19 `kind_latch_2`
(P1-17) "leaving by a warp"; behaviour bit 30 `talk_latched` "a dialog
runs", bit 29 (`kind_behaviour_bit_29`, P1-17) the course point's smoothing (**Q-5c9-3**), bit 20 (`has_blob_shadow`) set
outside the first-person view (**Q-5c9-3**); activity bit 12
`drawn_this_frame`. The course score is the core block's half-word +0x434
(T3 `score` in `Content::minigames`, **Q-5c9-5**, P2-05). The target: `partner` the saucer's marker
(written only), the tier in the presentation field (§0.3), `timer` its
lifetime, local word 3 and words 4..6 written only (**Q-5c9-9**). Stop
points: C6, C43 (O9). Random draws: C37 (one, stage 1 on map 0x124),
C42 (one per target of mode 1, drawn before the flag test).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chflysaucer_entrypoint_1`, `chflysaucer_entrypoint_2` | – | – | the descriptors: saucer (T3's animation table, update C35, `follow_path`, draw C41, on-remove C38, first C37, spawn hook, message C29); target (update C48, `follow_path`, `set_standard_draw`, on-remove C46's empty, handlers getter, first C46, message C50) | – | the registry's rows | – |
| C2 | `func_80800000_chflysaucer` | stage | `progress_counter(STAGE_COUNTER, 3)` → stage; returns it | the counter's low byte | 0..6 | – | – |
| C3 | `func_8080003C_chflysaucer` | stage | `set_progress_counter(STAGE_COUNTER, stage, 3)`; stage := stage | K&R | 0..6 | – | – |
| C4 | `func_80800080_chflysaucer` | – | the stage's table: stages 1..5 → `Some(stage − 1)`, others `None` | O6: the C returns the count (10, 19, 23, 20, 18) and the table by pointer; the port's count is the table's length | stages 0..6 | – | – |
| C5 | `func_8080013C_chflysaucer` | next event | a table, next < its length and the next row's time < `time` (strict) → `defer_message(actor, time)` | – | next at the end; times equal | – | – |
| C6 | `func_808001B4_chflysaucer` (`AFTER_LOOP`) | next event | while next < length and row.time < `time`: flag bit 0 → `play_packed_positional(packed row, position, 0x09C404E2)`; else C45(actor, row.id as the mode, row.lifetime); next += 1 | the packing: sound's low 11 bits + (second >> 5 & 0x3FF) << 11 + (volume × 1023 → `u16`) << 21, in `u32` (the C's conversions); **stop point** (C45 spawns): the C keeps the actor's pointer, re-read by the spawn (4a g2 F7 [D]): the port keeps `actor` (O9) | 0, 1, several rows per call | – | – |
| C7 | `func_80800388_chflysaucer` (frame for dialog) | camera phase | 0 → `main_enter_pod(marker, POD_OWNER, 0)`; 0, 2 → `main_set_pod_camera_kind(DIALOG)`, phase := 1, `dialog::camera::aim_at(marker)` (D3), `place_at_player`; 0, 1, 2 → `main_set_dialog_shot(shot, variant)` | – | phases 0..2, other (nothing) | – | – |
| C8 | `func_80800424_chflysaucer` (node shot) | camera phase | 0 → `main_enter_pod(marker, POD_OWNER, flags)`; 0, 1 → phase := 2; 0..2 → `main_start_node_camera(track, node, flags)` | `track` 0 is no marker (not the saucer's) | phases 0..2, other; track none or a marker | – | – |
| C9 | `func_808004B0_chflysaucer` (end the shot) | camera phase | phase ≠ 0 → `main_leave_pod(false)`, phase := 0 | – | – | – | – |
| C10 | `func_808004F0_chflysaucer` | T3 score | score := 0; C28(actor) | the C declares no parameter and passes its caller's actor on in the register [D: compiled original checked]; `int` without a return, not read | – | – | – |
| C11 | `func_80800514_chflysaucer` (warp) | bit 19 | bit 19 := 1; `keep_theme_phase`; by stage: 1, 3 → `warp_to(0x124, 8)`; 2 → (0x13C, 1); 4 → (0x13B, 1); 5 → (0x124, 1); 6 → (0xD6, 8), bit 19 := 0; others nothing | – | stages 0..6 | – | – |
| C12 | `func_808005FC_chflysaucer` (advance) | stage | 0 → C24(SHOT), C15(BOARDED), C3(1), not `in_replay_mode` → C11; 1..5 → C3(stage + 1), C11; 6 → C3(0); others nothing | K&R | stages 0..6; replay or not | – | – |
| C13 | `func_80800728_chflysaucer`, `func_80800758_chflysaucer` | – | `start_nodes[stage]`; count: n := 0; while id ≠ −1: `select_node(id)`, id := `next_node()`, n += 1 | the C reads the start nodes as a second symbol inside the animation table's ROM range (§9); `next_node`'s `None` leaves `id` (as the C) | chains of 1 and more nodes | the loader takes both from the one range | – |
| C14 | `func_808007C4_chflysaucer` (build the course) | data block 1 | count := C13; at the saucer := stage = 1; `new_spline_follower_block(actor, count, 2, 3, 0, 0)`; per node i: `select_node`; i = 0 and at the saucer → path point := position + 175 up, else `node_position`; rotation point := `node_rotation`; scalars := `node_speed`, `node_field_of_view`, `node_zoom`; `set_cut_key(i, node_has_flags(8))`; id := `next_node`; then `unwrap_keyframe_angles(count, vector_channel(1))` | the getters' `None` leaves the record's value (the selected node exists: not reached); the cut's word uninitialised for `None` [outside the domain] | stage 1 or not | – | – |
| C15 | `func_808009DC_chflysaucer` (set the view) | view, animations, bit 20 | only when it changes; from **OFF** to RIDING or BOARDED: `send_interrupt_from(BOARDED_INTERRUPT, marker)`, acquire the body animation (4a g1 `ActorAnimations::acquire` into +0), C25 body start, `push_control_mask(main, 0x71)`, C36. From **FIRST_PERSON** to RIDING or BOARDED: `main_player_send_interrupt(FIRST_PERSON_INTERRUPT)`, `pop_control_mask(main)`, scene collision 0 and 1 on, bit 20 := 1, `set_near_override(main_player_camera, 0)`, body: index 0x486, duration 1, playback 3, start. From **RIDING/BOARDED** to FIRST_PERSON: `push_control_mask(main, 0x60)`, collision off, bit 20 := 0, `main_player_send_interrupt(FIRST_PERSON_INTERRUPT)`, C36, near 75; cabin 0x484, body 0x489, playback 3, start both; to OFF: `main_player_send_interrupt(LEFT_INTERRUPT)`, `pop_control_mask`, C25 body release. Then view := new | the C passes the view as a third argument `send_interrupt_from` does not read [D]; `int` without a return, not read | each pair; the same view | – | – |
| C16 | `func_80800C3C_chflysaucer` (follow) | course point, rotation, position, bit 29 | `advance`, `sample`; course point := `vector_sample(0)`; rotation := `vector_sample(1)`, y + 180, x negated; `set_position(course point)`; `is_finished` → stage 5: C24(FINISHED), C15(RIDING); else C15(RIDING), C24(NEXT_STAGE), C12; result true. `correct_speed`; bit 29 → position += (course point − position) × 0.3; else position := course point, bit 29 := 1 | – | finished or not; stage 5 or not | – | – |
| C17 | `func_80800DAC_chflysaucer` (ahead) | data block 1 | p := `progress`; `advance_by(distance)`; `sample`; position, rotation := samples 0, 1; rotation y + 180; `set_progress(p)` | O6: returned (the C's constant 1 is not read); the samples stay as `sample` left them (as the C) | – | – | – |
| C18 | `func_80800E48_chflysaucer` (result) | T3 score | replay → `record(RECORD)` < score ? RECORD_BEATEN : NO_RECORD. Neither given (`is_spawned` JIGGY, PAGE; `func_800D0A9C`, P1-24) → score ≥ 500 and ≥ 400 → BOTH; ≥ 400 → PAGE; else NO_REWARD. Only the jiggy open → ≥ 500 ? JIGGY : NO_REWARD. Only the page → ≥ 400 ? PAGE : NO_REWARD. Both given → as the replay | the C's arm "≥ 500 only" under "neither" is unreachable (kept); `is_spawned` is called again per test (a read) | scores 399, 400, 499, 500; each given pair | – | the repeated reads |
| C19 | `func_80800F98_chflysaucer` | – | C18: NO_REWARD, NO_RECORD → `start_track_if_free(0x17)`; others → (0x16) | `int` without a return, not read | each result | – | – |
| C20 | `func_80800FF0_chflysaucer` (riding) | view | view 1..3 | – | – | – | – |
| C21 | `func_80801034_chflysaucer` | position | position := (−7800, 1700, −2900) | the C takes the actor as a float array and writes elements 1..3 (the position's words); `int` without a return | – | – | – |
| C22 | `func_8080105C_chflysaucer` (say) | bit 30 | options |= 6; not C20 → |= 8; texts 0x10C6..0x10C9, 0x10E2..0x10E8, 0x10DC, 0x10DE → C7(2, 1); 0x10DB, 0x10DD → C7(4, 0); `say(marker, text, options, Some(position), VOICE)`; bit 30 := 1 | K&R | each group of texts | – | – |
| C23 | `func_80801130_chflysaucer` (announce) | – | C18: NO_REWARD → `replace_progress_flag(0x415, true)` ? 0x10C7 : 0x10C6 (C22, 1); JIGGY, PAGE, BOTH → C24(7, 8, 9), then `submit_record(RecordOrder::HIGHER_IS_BETTER, RECORD, score)`; RECORD_BEATEN → submit, C22(0x10E4); NO_RECORD → flag 0x416 ? 0x10E3 : 0x10E2 | the score read as the block's half-word (sign-extended); submit's result not read | each result; first time or not | – | – |
| C24 | `func_808012A4_chflysaucer` (phase) | phase, `timer` | leaving 5 or 6 → `set_input_frozen(false)`; phase := new; 5, 6 → `set_input_frozen(true)`; 3 → `timer` := 2.0, `set_theme_phase(0)`, C19; 7, 8, 9 → C22(0x10C8, 0x10C9, 0x10E5; options 1) | K&R | each phase; 5 to 6 | – | – |
| C25 | `func_808013B4_chflysaucer`, `func_80801428_chflysaucer`, `func_8080149C_chflysaucer`, `func_80801534_chflysaucer` | animations | start (cabin, body): `get(id)`; `reset`, playback 3, index (0x481, 0x486), duration 1.0, `set_direction(1)`, `start`. Release: id ≠ 0 → `release_controller(id)` (the C passes the block's field by address; the callee clears it) | K&R | id none or not | – | – |
| C26 | `chflysaucer_entrypoint_0` | – | a := `Actors::of_marker(marker)`; body id ≠ 0 and its index = 0x486 → `set_animation_timer(timer)` | a marker without an actor: the C reads through null [outside the domain] | – | – | – |
| C27 | `func_80801568_chflysaucer` (state; 61 lines) | state, block, bit 20 of +0x64 | **loop**: leaving 5 → `send_interrupt_with_value(main, HOLD_INTERRUPT, 0.0)`, C25 cabin release; leaving 4 → C9. `play_animation(state)`. Entering **6** → `kind_latch` := 1. **2** → C8(0x9C, 0x4020, None), speed := 0.3, C24(SHOT), C15(BOARDED). **4**: not replay and (jiggy or page open) → flag 0x417 first time ? C22(0x10C5) and `unlock_frontend_entry(0x69)` : C22(0x1102); else flag 0x418 first time → C22(0x10E1); else C10, then **the loop again with 5** (C10 already passed through 5). **5** → next event := 0, speed := 0.8, `reset_activity_radius(actor, true)`, `kit::util::leave_cube_grid` (D-G4), `set_theme_phase(MUSIC)`, C14(C13's node), C24(SHOT), C15(RIDING), C16, `send_interrupt_with_value(main, HOLD_INTERRUPT, −1.0)`, acquire the cabin animation (+2), C25 cabin start | K&R; the second pass is the C's (kept: it builds the course again) | each state; replay; first times | – | – |
| C28 | `func_808017D0_chflysaucer` (start the ride) | – | s := stage; C27(5); node := `start_shot_nodes[s]` ≠ −1 → `main_enter_pod_with_node_camera(marker, None, node, 0x2C21)`; else C24(AIMING), C15(FIRST_PERSON) | K&R; the stage read before C27 | stages 1..6 | – | – |
| C29 | `func_8080185C_chflysaucer` (message hook; 222 lines) | block, bit 30 | **`DIALOG_AIM_YOURSELF`** → `set_shot_scaled(framings[view = OFF ? 0 : 1], scale)`, 1. **`DIALOG_ENDED`** → H1(high, low), 1. **`DIALOG_CHOICE`** → H2, its number or 1. **`DIALOG_STEP`** → H3, 1. **0x56** (nodes 0x1B, 0x1D, 0x66, 0x68, 0x6A, 0x6C) → C15(RIDING), C24(SHOT); 1. **`SHOT_END`** → H4's reply. **`AFTER_LOOP_ALTERNATE`** (0x59, 4a g2, P1-03): nodes 0x19, 0x1B, 0x64, 0x6A, 0x6E → `main_release_pod`, C24(AIMING), C15(FIRST_PERSON), 4; else 3. **`AFTER_LOOP`** → C6(argument), 1. **`messages::RELEASE_HELD`** (0x0D, the catalogue's `Message::RELEASE_HELD`: the registry's send to the parent of a spawned collectible; plan check 5c-9, Q-PC9-1, as D-W5-97): high half 0x18 → C8(0x72, 0x418, the sender's marker), 9 → C8(0x70, 0x418, sender); 1. Others 0 | the halves as `(i16, i16)`; 0x0D's high half unsigned; the sender is `MessageReplies::pointer`'s marker; `main_release_pod` gets no argument (5c-4 chuffy: not read) → `false` | each message | – | – |
| C29a | H1 (dialog ended) | stage, phase, bit 30 | texts 0x10E2..0x10E4 in a replay, 0xCEB, 0x10C5, 0x10C8, 0x10C9, 0x10E5, 0x10E6, 0x1102: nothing; others → C9. **Stage 6**: 0xCEB → answer 1 ? C3(0), `warp_to(0x124, 8)` : `leave_replay_entry`; 0x10E2..0x10E4 in a replay → C22(0xCEB, 0x40); 0x10C8, 0x10C9, 0x10E5, 0x10E6 → nothing; others → C12, C24(IDLE). **Else, state 4**: 0x10C5, 0x1102 → C22(page given ? 0x1104 : 0x1103, 1); 0x1103, 0x1104, 0x10E1 → C10. Then bit 30 := 0 | – | stage 6 or not; each text; answers 0, 1 | – | – |
| C29b | H2 (number) | – | 0x10C5, 0x1103: answer 0 → 500, 1 → 400, others `None`; 0x1104 → 500; 0x10E2..0x10E4 → `record(RECORD)`; others `None` | the record widened | – | – | – |
| C29c | H3 (step) | – | 0x10C8, 0x10E6 → `spawn_collectible(JIGGY, None, 1, Some(marker))`; 0x10C9, 0x10E5 → (PAGE, Some(reward_point), 1, Some(marker)) | – | – | – | – |
| C29d | H4 (shot ended) | – | nodes 0x19, 0x1B, 0x64, 0x6A, 0x6E → `defer_alternate_message(actor, node)`, 3. 0x70: phase 9 → C22(0x10E6), 4; phase 8 → C22(jiggy given ? 0x10E8 : 0x10E7), 4. 0x72: phase 7 → C22(page given ? 0x10E8 : 0x10E7), 4; phase 9 → C22(0x10E8), 4. Else 3 | – | each node and phase | – | – |
| C30 | `func_80801E98_chflysaucer` (boarding) | – | bit 30 clear, `player_within(position, 250)`, not `in_cutscene`: **open**: flag 0x414 clear → `main_player_can_talk(1, 0)` → `set_progress_flag(0x414)`, C22(0x10DB); return. Else `has_transformation_in(main, 1)`: point := position + 150 up; `player_within(point, 120)` → C24(BOARDING); else `main_player_can_talk_on_button(1, 0)` and `hold_frames(0, 1)` = 1 → C22(0x10DC). **Closed**: flag 0x413 first time → C22(0x10DD); else `hold_frames(0, 1)` = 1 → C22(0x10DE) | the conditions' order (each a call) | open or not; each condition | – | – |
| C31 | `func_80802014_chflysaucer` | – | `push_out_of_cylinder(position, 65, 0, 90)` (main player) | the C passes the position's address as a word (K&R); `int` without a return, not read | – | – | – |
| C32 | `func_80802044_chflysaucer` (end shot) | – | mark := `end_marks[stage]`, node := `end_nodes[stage]`; either −1 → nothing; `passed(mark)` → `main_enter_pod_with_node_camera(marker, None, node, 0x4C21)`, C24(SHOT), C15(RIDING) | – | stages 0..6 | – | – |
| C33 | `func_80802114_chflysaucer`, `func_808021C0_chflysaucer` (sounds) | +0x5F, wind source and mode | engine: no source → source := `run_script(None, position, engine_sound)`, return; else speed clamped to 0.5..1.5, `set_pitch(source, speed)`, `run_script(source, position, None)`. Wind: mode unchanged → mode ≠ 3: `run_script(wind, position, None)`; changed: 3 → `finish(wind)`, wind := none; 0..2 → `set_default_pitch(wind_pitches[mode])`, wind := `run_script(wind, position, wind_sound)`; mode := new | the source byte 0 is none | modes 0..3, the same mode; speeds 0.5, 1.5 | – | – |
| C34 | `func_80802290_chflysaucer` (stick) | stick direction | view FIRST_PERSON only: cabin, body := `get`; `stick(0)` − rest; the larger axis (strict) beyond ±0.25: x → 4 or 3; else y → 2 or 1; else 0; changed → indices (cabin, body): 3 (0x484, 0x489), 4 (0x485, 0x48A), 1 (0x482, 0x487), 2 (0x483, 0x488); ≠ 0 → playback 1 and start, both; store; `update(cabin)`, `update(body)` | – | the five directions; equal axes; ±0.25 | – | – |
| C35 | `func_808024E0_chflysaucer` (update; 203 lines) | bit 20 of +0x64, block | not open and `progress_flag(RIDE_OPEN)` → open. **1** → H5. **2** → H7. **3**: speed ≤ 0.99 → += 0.01; else C27(4); C36; C33 engine(speed). **4**: C36, engine. **5** → H8. Then C34 | the state as it is after each branch | each state | – | – |
| C35a | H5 (waiting) | – | stage 0: phase IDLE → C30, C31; BOARDING → C24(WALKING_IN), `send_interrupt_from(BOARDED_INTERRUPT, marker)`; WALKING_IN → H6. Stage 6 → C31. Others nothing | – | stages; phases | – | – |
| C35b | H6 (walk in) | – | angles := main camera angles; d := `signed_angle_difference(yaw, angles.y)`; angles.y += d × 0.45; `main_player_set_rotation`; p := player position; goal := position + 90 up; p += (goal − p) × 0.45; `main_player_place(p)`; `distance_squared(p, goal)` < 2500 and −5 < d < 5 → `main_player_send_interrupt(LEFT_INTERRUPT)`, C12 | – | at 2500 and ±5 (strict) | – | – |
| C35c | H7 (take-off) | speed, wind | t := animation timer; `is_stopped` → C27(3); eight windows of t (strict bounds) raise the speed by 0.02 to a cap or lower it by 0.03 to a floor (code literals); C36; engine(speed); `has_passed(0.62)` → quick sound (`take_off_sound`, 4a g1), wind STOPPED; else t < 0.21 → wind 0; 0.3..0.44 → 1; 0.5..0.62 → 2 | the windows test `t` read before the state change (as the C) | window bounds | – | – |
| C35d | H8 (flying) | `timer`, block | phase FINISHED: `timer` −= `frame_time`; ≤ 0 → C12. NEXT_STAGE: nothing. Others: `sample_speed`; p := `progress`, `set_previous_progress(p)`; C16 not finished → C5((65535 × `progress`) as `i32`). Then C36; engine; latch clear and C2 = 1 → `set_counter_now(SCORE_COUNTER, 0)`, latch := true; else `set_counter(SCORE_COUNTER, score, 0)`; C32 | the progress' conversion truncates; C2 re-reads the stage from flags each frame until the latch | phases | – | – |
| C36 | `func_80802CF0_chflysaucer` (place the player) | – | rot := rotation, z − lean; FIRST_PERSON: pos := position − 100 up, the angles' x negated and y + 180 for the first-person facade's rotation (main), then back; RIDING: pos := `rotate_zxy(rotation with z negated, (0, −70, 0))` + position; OFF: `rotate_x_then_y(x, y, (0, 90, 0))` + position; BOARDED: the same with the cabin point's height + 40; z negated (all but FIRST_PERSON); `main_player_place(pos)`, `main_player_set_rotation(rot)` | – | four views | – | – |
| C37 | `func_80802ED8_chflysaucer` (first update) | block | map := `current_map`; wind mode := STOPPED; `record(RECORD)` < 0x226 → `submit_record(RecordOrder::HIGHER_IS_BETTER, RECORD, 0x226)`; cabin point := (0, 110, 0). By C2: **0**: credits (`in_cutscene`, 4d L2 C23) → C27(6); replay and map 0x124 → C21, C12, C27(2); map 0xD6 and `progress_flag(RETURN_FLAG)` → C21; else `mark_for_deletion`. **6**: map 0xD6 → C21, C23; else delete. **2..5**: map 0x13C, 0x124, 0x13B, 0x124 → C28; else delete. **1**: map 0x124 → `store_progress_flag(TOP_TIER, chance(0.001))`, C27(2); else nothing | **random draw** (stage 1) | each stage and map | – | – |
| C38 | `func_80803150_chflysaucer` (on remove) | – | C25 body and cabin release; bit 19 clear → C15(OFF); C24(IDLE); wind STOPPED | – | – | – | – |
| C39 | `func_808031C8_chflysaucer`, `func_80803224_chflysaucer` | – | frames: slot := `texture_slot_of(marker's word +0x14 as u16)`; ≠ 0 → `set_frame(slot, 0, 0)`, `(1, 4)`, `(2, 8)`. Lean: skeleton of `model_of(marker)`; handle := the marker's skeleton handle; bones 42 and 43 (`bone_position`); `pitch_between_points` | the lean: no `return`, the callee's float passes through [D: compiled original checked] | – | – | – |
| C40 | `func_8080329C_chflysaucer` (riders) | lean | assets A, B := `cached_asset(0x829, 0x82A)`; `adjust_holds_of` both on; lean := C39; angles := rotation, z + lean. FIRST_PERSON with B: body at `rotate_zxy(rotation, (0, 105, 8))` + position; RIDING/BOARDED with B: (0, cabin height + 35, 15); each: `evaluate`, `set_bone_matrix_variant(current_pose)`, `set_frustum_test(0)`, `set_render_mode(+0x7A >> 14)`, `draw(point, angles, scale × 0.95, None, B)`. FIRST_PERSON with A: cabin at (0, 105, 11). Holds off | the fourth argument is not read (dropped) | each view; assets loaded or not | – | – |
| C41 | `func_808035C4_chflysaucer` (draw) | cabin point | `set_part_selector(1, 0)`; FIRST_PERSON: save the view, camera at (0, 0, 300) with zero rotation, apply, load; the model at fixed camera-space angles and point; RIDING: as C36's with (0, −180, 0); OFF: `set_part_selector(1, 1)`, then as BOARDED: position and rotation, z negated. Closed → C39 frames; `set_draw_distance_of`; `set_pre_draw_hook(standard, actor)`; `draw(pos, rot, scale, draw_offset_of, prepare_model_override(marker))`; rot.x −= 5; `drawn_this_frame` → C40, `bone_position(handle, skeleton, 3)` into the cabin point; FIRST_PERSON → restore and load the view | the C passes the display list's bits as C40's float (not read) | four views; frame flag | – | – |
| C42 | `func_80803844_chflysaucer` (tier) | – | u := `next_unit`; `progress_flag(TOP_TIER)` → TOP; u < 0.5 → 0; < 0.8333333 → 1; else 2 | **random draw** before the flag test | the bounds | – | – |
| C43 | `func_808038C4_chflysaucer` (one target) | the target | t := `spawn_at_point(TARGET, origin, (rot.y + 180) as i32)`; dir := (rot.x, rot.y, offset as f32 − rot.z); t.partner := owner; t.rotation.x := −rot.x; tier; t.position := `rotate_zxy(dir, (0, 150, 1000))` + origin; t's local words 4..6 := origin; t.timer := lifetime | **stop point** (O9); the yaw truncated; no new actor: the C writes through null [panic] | – | – | – |
| C44 | `func_808039B8_chflysaucer` (a row) | – | per offset until −1 (`row_offsets`): tier by mode: 1 → C42; 2, 3, 4 → 0, 1, 2; 5 → `row_tiers[i]`; C43 | another mode keeps the last tier (the first uninitialised): no ROM event has one (checked over the tables) [outside the domain: panic] | modes 1..5 | – | – |
| C45 | `func_80803AF0_chflysaucer` | – | owner := marker; (pos, rot) := C17(1000.0); rot.x negated; C44 | the event's flags are passed and not read (dropped); 1000.0 passed as its bits (K&R; the callee reads a float) | – | – | – |
| C46 | `func_80803B60_chflysaucer`, `func_80803BE8_chflysaucer` | model, scale, local word 3 | tier 1, 2 → `set_model(actor, TIER_MODELS[tier − 1], marker +0x16)`; scale := 0.3; word 3 := 1.0e8. On remove: nothing (I19) | – | tiers 0..2 | – | – |
| C47 | `func_80803BF0_chflysaucer` (state) | – | `play_animation(state)`; the state now 2 → `start_fade_out_and_delete`, `set_draw_layer(actor, 2)` | K&R | – | – | – |
| C48 | `func_80803C3C_chflysaucer` (update) | `timer` | **1**: `timer` > 0 → −= `frame_time`; else C47(2). **2**: `add_alpha(−60)` | – | `timer` at 0 | – | – |
| C49 | `func_80803CC4_chflysaucer` (burst) | – | e := particles `add(6)`; `run_script(e, position, position, 1.4, burst_particles)`; `set_asset(e, asset)`; `spawn(e, 6)` | 1.4 passed as its bits (K&R); `int` without a return, not read | – | – | – |
| C50 | `func_80803D30_chflysaucer` (message hook) | T3 score | `SHOT`: `alpha` ≥ 0x61 → C49(`burst_assets[tier]`), `score_popup::queue(tier + 1, 0, position, 1)`, score += tier + 1, C47(2), `set_collidable(false)`; the egg's marker `has_actor` → `send_to_marker(egg, QUIET, 0)`; 1. Others 0 | the score's add wraps in `i16` (the C's half-word) | alpha 0x60, 0x61; egg with or without an actor | – | – |

Exceptions to O6/O7: none (C4, C17 return what the C writes through
pointers). O9: C6, C43.

### 2.1 Main's items for the callees (plan check 5c-9)

Paths are below `bt_game_core` (`kit`, `animation`, `spawn`, `messages`
and the like below `actors::framework`; `main_player` below
`actors::player::api`) unless a crate is named. "direct": called as it
is, if the unit's bound carries the callee's; "services": one method of
`SaucerOfPerilServices`, the doc line naming the port item. The trait's supertraits from
5c-6: `MinigameServices`, `MinigameWorld`; what they
declare (`set_theme_phase`) is not declared again. Rows are the calling
C rows (C29's and C35's calls also stand in their helper rows a to d); the original's own functions are left out.

| Callee | Main's item | Reach | Rows |
|---|---|---|---|
| `_cadbfunc_entrypoint_0` | `camera::node_db::node_position` | direct | C14 |
| `_cadbfunc_entrypoint_10` | `camera::node_db::node_speed` | direct | C14 |
| `_cadbfunc_entrypoint_12` | `camera::node_db::node_field_of_view` | direct | C14 |
| `_cadbfunc_entrypoint_14` | `camera::node_db::node_zoom` | direct | C14 |
| `_cadbfunc_entrypoint_16` | `camera::node_db::next_node` | direct | C13, C14 |
| `_cadbfunc_entrypoint_2` | `camera::node_db::node_rotation` | direct | C14 |
| `_cadbfunc_entrypoint_29` | `camera::node_db::node_has_flags` | direct | C14 |
| `_capod_entrypoint_13` | `camera::pod::main_enter_pod_with_node_camera(world, track, target, node, flags) -> bool` | direct | C28, C32 |
| `_capod_entrypoint_14` | `camera::pod::main_release_pod(world, keep_view) -> i32` | direct | C29 |
| `_capod_entrypoint_2` | `camera::pod::main_enter_pod(world, target, owner: PodOwner, flags: PodFlags) -> bool` | direct | C7, C8 |
| `_capod_entrypoint_3` | `camera::pod::main_leave_pod(world, keep_view) -> i32` | direct | C9 |
| `_capod_entrypoint_6` | `camera::pod::main_start_node_camera(world, track: Option<MarkerId>, node, flags: PodFlags) -> i32` | direct | C8 |
| `_capod_entrypoint_7` | `camera::pod::main_set_dialog_shot` | direct | C7 |
| `_capod_entrypoint_8` | `camera::pod::main_set_pod_camera_kind(world, PodCameraKind)` | direct | C7 |
| `_chscorepoints_entrypoint_2` | content `subsystems::minigame::score_popup::queue(world, points, viewer, &position, options)` (5c-6 U4) | direct | C50 |
| `_gcdialogcamera_entrypoint_3` | `dialog::camera::set_shot_scaled(world, &[f32; 4], scale)` | direct | C29 |
| `_gcdialogcamera_entrypoint_6` | `dialog::camera::aim_at(world, MarkerId)` | direct | C7 |
| `_gcdialogcamera_entrypoint_8` | `dialog::camera::place_at_player` | direct | C7 |
| `_gcfrontend_entrypoint_10` | `SessionWorld::leave_replay_entry()` | direct | C29 |
| `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry(entry)` | direct | C27 |
| `_gcgoto_entrypoint_1` | `transit::goto::warp_to(world, MapId, exit)` | direct | C11, C29 |
| `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs` | direct | C37 |
| `_subaddieDll_entrypoint_0` | `kit::util::leave_cube_grid(world, actor)` | direct | C27 |
| `_subaddieDll_entrypoint_4` | `kit::util::reset_activity_radius` | direct | C27 |
| `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot(world, actor, Option<&Vec3>, SoundDesc)` | direct | C35 |
| `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog(world, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` | direct | C22 |
| `_subaddiefade_entrypoint_0` | `Actor::alpha` (`kit::fade`) | direct | C50 |
| `_subaddiefade_entrypoint_3` | `Actor::start_fade_out_and_delete` (`kit::fade`) | direct | C47 |
| `_subaddiefade_entrypoint_6` | `Actor::add_alpha` (`kit::fade`) | direct | C48 |
| `_suspline_entrypoint_0` | `SplineFollower::set_cut_key` | direct | C14 |
| `_suspline_entrypoint_1` | `SplineFollower::is_finished` | direct | C16 |
| `_suspline_entrypoint_10` | `SplineFollower::vector_channel` | direct | C14 |
| `_suspline_entrypoint_11` | `SplineFollower::scalar_channel` | direct | C14 |
| `_suspline_entrypoint_13` | `SplineFollower::sample_speed` | direct | C35 |
| `_suspline_entrypoint_14` | `SplineFollower::advance` | direct | C16 |
| `_suspline_entrypoint_15` | `SplineFollower::advance_by` | direct | C17 |
| `_suspline_entrypoint_16` | `SplineFollower::correct_speed` | direct | C16 |
| `_suspline_entrypoint_17` | `SplineFollower::sample` | direct | C16, C17 |
| `_suspline_entrypoint_2` | `SplineFollower::passed` | direct | C32 |
| `_suspline_entrypoint_20` | `SplineFollower::new_spline_follower_block` | direct | C14 |
| `_suspline_entrypoint_3` | `SplineFollower::vector_sample` | direct | C16, C17 |
| `_suspline_entrypoint_5` | `SplineFollower::set_position` | direct | C16 |
| `_suspline_entrypoint_6` | `SplineFollower::progress` | direct | C17, C35 |
| `_suspline_entrypoint_8` | `SplineFollower::set_progress` | direct | C17 |
| `_suspline_entrypoint_9` | `SplineFollower::set_previous_progress` | direct | C35 |
| `anctrl_getIndex` | `AnimationController::animation_id` | direct | C26 |
| `anctrl_reset` | `AnimationController::reset` | direct | C25 |
| `anctrl_setDuration` | `AnimationController::set_duration` | direct | C15, C25 |
| `anctrl_setIndex` | `AnimationController::set_animation_index` | direct | C15, C25, C34 |
| `anctrl_setPlaybackType` | `AnimationController::set_playback_type` | direct | C15, C25, C34 |
| `anctrl_start` | `AnimationController::start` | direct | C15, C25, C34 |
| `func_80016068` | `EngineWorld::input()`, `InputState::stick(pad)` | direct | C34 |
| `func_80016B30` | `EngineWorld::input()`, `InputState::hold_frames(pad, Button)` | direct | C30 |
| `func_8008ADE4` | `AnimationController::update` | direct | C34 |
| `func_8008AEDC` | `AnimationController::animation` | direct | C40 |
| `func_8008B10C` | `AnimationController::set_animation_timer` | direct | C26 |
| `func_8008B188` | `AnimationController::set_direction` | direct | C25 |
| `func_8008B304` | `AnimationController::evaluate` | direct | C40 |
| `func_8008C27C` | `AnimationInstance::current_pose` | direct | C40 |
| `func_8008FA2C` | `main_player::main_player_can_talk` | direct | C30 |
| `func_8008FA60` | `main_player::main_player_can_talk_on_button` | direct | C30 |
| `func_8008FB10` | `main_player::main_player_push_out_of_cylinder(world, centre, top, bottom, radius)` | direct | C31 |
| `func_8008FF40` | `main_player::main_player_rotation` | direct | C35 |
| `func_8008FFE8` | `main_player::main_player_camera` | direct | C15 |
| `func_80090178` | `main_player::main_player_has_transformation_in(world, TransformationMask)` | direct | C30 |
| `func_800904C8` | `main_player::main_player_send_interrupt` | direct | C15, C35 |
| `func_800904F4` | `main_player::main_player_send_interrupt_from(world, InterruptId, Option<MarkerId>)` | direct | C15, C35 |
| `func_80090658` | `main_player::set_input_frozen` | direct | C24 |
| `func_800906B0` | `main_player::main_player_place` | direct | C35, C36 |
| `func_800906DC` | `main_player::main_player_set_rotation` | direct | C35, C36 |
| `func_800A5800` | `CameraWorld::select_node` | direct | C13, C14 |
| `func_800AE080` | no world path; `instance_bones(id: BoneMatricesId) -> BoneListRef` (the exploder's services name) | services (rule 19a) | C39, C41 |
| `func_800AE630` | `ModelRenderWorld::bone_position` | direct | C39, C41 |
| `func_800B27E0` | `ModelWorld::model_section(model, Section)` | direct | C39, C41 |
| `func_800B53A4` | `ParticleWorld::add_emitter(capacity)` | direct | C49 |
| `func_800BA22C` | `ParticleWorld::spawn_particles(emitter, count)` | direct | C49 |
| `func_800BA3FC` | `ParticleWorld::set_emitter_asset(emitter, u16)` | direct | C49 |
| `func_800BABB8` | `ParticleWorld::run_particle_script` | direct | C49 |
| `func_800BF4A4` | `MapModel::set_layer_collision_enabled(layer, u32)`; no world path | services (rule 19a) | C15 |
| `func_800C2FDC` | `SoundWorld::finish_source` | direct | C33 |
| `func_800C31DC` | `SoundWorld::set_source_pitch` | direct | C33 |
| `func_800C4140` | `SoundWorld::play_packed_positional_sound` | direct | C6 |
| `func_800C4350` | `SoundWorld::run_sound_script` | direct | C33 |
| `func_800C4B64` | `SoundWorld::set_default_pitch` | direct | C33 |
| `func_800D0A9C` | `collectibles::registry::is_spawned` | direct | C18, C27, C29 |
| `func_800D1000` | `collectibles::registry::spawn_collectible(world, item, Option<&Vec3>, mode: u32, parent)` | direct | C29 |
| `func_800D2054` | `MinigameWorld::submit_record(RecordOrder, RecordId, i32) -> RecordResult` (5c-6 U1) | direct | C23, C37 |
| `func_800D211C` | `MinigameWorld::record(RecordId) -> i16` (5c-6 U1) | direct | C18, C29, C37 |
| `func_800D24E8` | `UiWorld::set_counter(item, value: i32, extra: i32) -> bool` | direct | C35 |
| `func_800D2770` | `UiWorld::set_counter_now(item, value)` | direct | C35 |
| `func_800D395C` | `SessionWorld::in_replay_mode` | direct | C12, C18, C27, C29, C37 |
| `func_800D674C` | `ModelWorld::cached_asset(u16)` | direct | C40 |
| `func_800D70F8` | `ModelWorld::hold_asset(id, hold)` | direct | C40 |
| `func_800D731C` | `ModelWorld::texture_slot_of(id)` | direct | C39 |
| `func_800D8FF8` | `EngineWorld::frame_time().delta()` | direct | C35, C48 |
| `func_800DA298` | `ProgressWorld::progress_flag` | direct | C30, C35, C37, C42 |
| `func_800DA3B8` | `ProgressWorld::store_progress_flag(flag, i32)` | direct | C37 |
| `func_800DA544` | `ProgressWorld::set_progress_flag` | direct | C30 |
| `func_800DA564` | `ProgressWorld::progress_counter` | direct | C2 |
| `func_800DA7A8` | `ProgressWorld::set_progress_counter` | direct | C3 |
| `func_800DA9E4` | `ProgressWorld::replace_progress_flag(flag, on) -> bool` | direct | C23, C27, C30 |
| `func_800DB9B0` | `CutsceneWorld::in_cutscene` | direct | C30 |
| `func_800DBE60` | no world path; `set_texture_frame(slot, entry, frame)` (the fire torch's services name) | services (rule 19a) | C39 |
| `func_800DC0C0` | `Rng::next_unit` | direct | C42 |
| `func_800DC298` | `Rng::chance` | direct | C37 |
| `func_800DE448` | `ModelRenderWorld::draw_model` | direct | C40, C41 |
| `func_800DF41C` | `ModelRenderWorld::set_bone_matrix_variant` | direct | C40 |
| `func_800DF440` | `ModelRenderWorld::set_frustum_test(bool)` | direct | C40 |
| `func_800DF47C` | `ModelRenderWorld::set_pre_draw_hook` | direct | C41 |
| `func_800DF744` | `ModelRenderWorld::set_part_selector(part, value)` | direct | C41 |
| `func_800DF830` | `ModelRenderWorld::set_render_mode(u32)` | direct | C40 |
| `func_800E3BAC` | no world path; `set_view_position` (gas fog's services name) | services (rule 19a) | C41 |
| `func_800E3C30` | no world path; `set_view_rotation` (gas fog's services name) | services (rule 19a) | C41 |
| `func_800E3CE8` | no world path; `rebuild_view` (gas fog's services name) | services (rule 19a) | C41 |
| `func_800E41CC` | no world path; `save_view` (gas fog's services name) | services (rule 19a) | C41 |
| `func_800E4208` | no world path; `restore_view` (gas fog's services name) | services (rule 19a) | C41 |
| `func_800E44FC` | `ViewWorld::load_perspective` | direct | C41 |
| `func_800EA05C` | `ManagerWorld::current_map() -> MapId` | direct | C37 |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | direct | C14, C16, C30, C35, C36, C40, C41, C43 |
| `func_800EEB40` | `bt_core::math::vec3::distance_squared` | direct | C35 |
| `func_800EF04C` | `bt_core::math::vec3::add_assign` | direct | C16, C35, C36, C40, C41, C43 |
| `func_800EF334` | `bt_core::math::vec3::scale_assign` | direct | C16, C35 |
| `func_800EF4E4` | `bt_core::math::vec3::rotate_x_then_y` | direct | C36 |
| `func_800EF6A8` | `bt_core::math::vec3::rotate_zxy` | direct | C36, C40, C41, C43 |
| `func_800EFA4C` | `bt_core::math::vec3::set` | direct | C37, C41 |
| `func_800EFB24` | `bt_core::math::vec3::subtract` | direct | C16, C35 |
| `func_800EFD24` | `bt_core::math::vec3::clear` | direct | C41 |
| `func_800F0EF0` | `bt_core::math::scalar::unwrap_keyframe_angles` | direct | C14 |
| `func_800F1828` | `bt_core::math::angle::pitch_between_points` | direct | C39 |
| `func_800F1DCC` | `bt_core::math::angle::signed_angle_difference` | direct | C35 |
| `func_800F4CC0` | `PartyWorld::pop_control_mask(player)` | direct | C15 |
| `func_800F4CEC` | `PartyWorld::push_control_mask(player, ControlMask)` | direct | C15 |
| `func_800F54E4` | `PartyWorld::main_player()` | direct | C15, C27, C36 |
| `func_800F7C0C` | `StateMachineWorld::send_interrupt_with_value` | direct | C27 |
| `func_800F81D4` | `PlayerWorld::set_fixed_angles_of(player, &Vec3)` | direct | C36 |
| `func_800FC6B0` | `MusicWorld::start_track_if_free` | direct | C19 |
| `func_800FDC28` | `set_theme_phase(phase: u32)` (5c-6's `MinigameServices` method) | services (rule 19a) | C24, C27 |
| `func_800FE850` | no world path; `keep_theme_phase` (new) | services (rule 19a) | C11 |
| `func_800FFAB0` | `Framework::mark_for_deletion(actor)` | direct | C37 |
| `func_80100094` | the kind's local block (`KindState`, 5-0) | direct | C2, C3, C4, C5, C6, C7, C8, C9, C11, C12, C13, C14, C15, C16, C17, C20, C24, C25, C26, C27, C28, C29, C32, C34, C35, C36, C37, C38, C40, C41 |
| `func_80101080` | `MessageReplies::pointer()` (the sender's reply) | direct | C29 |
| `func_8010114C` | `messages::send_to_marker` | direct | C50 |
| `func_801018D8` | `model_draw::draw_offset_of` | direct | C41 |
| `func_80101970` | `model_draw::set_draw_distance_of` | direct | C41 |
| `func_80101DDC` | `animation::playback::is_stopped` | direct | C35 |
| `func_80101E14` | `animation::playback::has_passed` | direct | C35 |
| `func_80101F24` | `animation::playback::timer` | direct | C35 |
| `func_80102424` | `animation::playback::play_animation` | direct | C27, C47 |
| `func_80103140` | `model::set_model` | direct | C46 |
| `func_8010347C` | `metrics::prepare_model_override` | direct | C41 |
| `func_801039E4` | `model::model_of` | direct | C39, C41 |
| `func_80104200` | `ActorAnimations::get` | direct | C15, C25, C26, C34, C40 |
| `func_80104268` | `animation::pool::acquire_controller(world) -> AnimationId`: `pub(crate)` on main; this unit makes it `pub` and names the saucer in its doc (Q-PC9-3, D-W5-99) | direct, once `pub` | C15, C27 |
| `func_801042D8` | `animation::pool::release_controller(world, Option<AnimationId>)` | direct | C25 |
| `func_80106790` | `Actors::of_marker` | direct | C26 |
| `func_80108474` | `spawn::spawn_at_point` | direct | C43 |
| `func_80108B04` | `spawn::defer_message` | direct | C5 |
| `func_80108BD4` | `spawn::defer_alternate_message` | direct | C29 |
| `func_8010A570` | `markers::set_collidable(world, actor, on)` | direct | C50 |
| `func_8010A800` | `markers::set_draw_layer(framework, actor, DrawLayer)` | direct | C47 |
| `func_8010CAC0` | `PlayerSense::player_within` | direct | C30 |
| `func_8010D254` | `PlayerSense::position` | direct | C35 |
| `func_8010FD38` | no world path; `set_near_override(camera: CameraRef, near: f32)` (the first-person camera's services name) | services (rule 19a) | C15 |

## 3. State (ids T)

- **T3 `SaucerOfPerilContent`** (`Content::minigames.saucer_of_peril`):
  ROM: the animation table and the start nodes (one ROM range), the
  five event tables (T1), the eight event sounds (T2), the end marks and
  nodes, the start shots' nodes, two framings, the reward point, the
  engine's and the wind's scripts, three wind pitches, the take-off's
  quick sound, the row's offsets and tiers, the burst's particles and
  assets. State: `score` (the core block's +0x434; **Q-5c9-5**).

## 4. Types (ids T)

```rust
pub struct CourseEvent { pub time: u16, pub id: u8, pub flags: u8, pub lifetime: f32 }          // T1
pub struct EventSound { pub sound: i16, pub second: i16, pub volume: f32 }                      // T2
pub struct View(pub u8);        // T4: OFF 0, RIDING 1, FIRST_PERSON 2, BOARDED 3 [O5]
pub struct Phase(pub u8);       // T5: IDLE 0, SHOT 1, AIMING 2, FINISHED 3, NEXT_STAGE 4, BOARDING 5,
                                //     WALKING_IN 6, REWARD_JIGGY 7, REWARD_PAGE 8, REWARD_BOTH 9 [O5]
pub struct CameraPhase(pub u8); // T6: IDLE 0, FRAMED 1, NODE_SHOT 2 (heggy's numbers; Q-5c9-7)
pub struct WindMode(pub u8);    // T7: 0..2 play, STOPPED 3
pub struct RideResult(pub u8);  // T8: NO_REWARD, JIGGY, PAGE, BOTH, RECORD_BEATEN, NO_RECORD (0..5)
pub struct SaucerBlock {        // T9, data block 0 (0x30 bytes)
    pub body_animation: Option<AnimationId>, pub cabin_animation: Option<AnimationId>,
    pub stick_rest: [f32; 2], pub cabin_point: Vec3, pub speed: f32, pub rider_lean: f32,
    pub view: View, pub phase: Phase, pub stage: u8, pub stick_direction: u8,
    pub camera_phase: CameraPhase, pub next_event: i16,
    pub wind_source: Option<SourceId>, pub wind_mode: WindMode, pub counter_reset: bool, // [O1: 1 only]
}
// T10 target::Tier(u8) (TOP 2); T11 target::RowMode(u8): RANDOM 1, LOW 2, MIDDLE 3, HIGH 4, PATTERN 5
// T12 the saucer's local block: words 4..6 `course_point: Vec3`; the target's: word 3 (f32), words 4..6 `origin: Vec3`
// states: WAITING 1, TAKE_OFF 2, SPEEDING_UP 3, HOVERING 4, FLYING 5, CREDITS 6; target: SHOWN 1, FADING 2
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `80800000` | `load_stage -> u8` | ported | C2 | preferred |
| F2 | `8080003C` | `set_stage` | ported | C3 | preferred |
| F3 | `80800080` | `course_events -> Option<usize>` | ported, O6 | C4 | preferred |
| F4 | `8080013C` | `defer_next_event` | ported | C5 | preferred |
| F5 | `808001B4` | `run_events` | ported | C6 | preferred |
| F6 | `80800388` | `frame_for_dialog(world, actor, shot: Shot)` | ported (Q-5c9-7) | C7 | preferred |
| F7 | `80800424` | `node_shot(…, node, flags, track: Option<MarkerId>)` | ported (Q-5c9-7) | C8 | preferred |
| F8 | `808004B0` | `end_shot` | ported (Q-5c9-7) | C9 | preferred |
| F9 | `808004F0` | `restart_ride(world, actor)` | ported | C10 | preferred |
| F10 | `80800514` | `warp_to_stage` | ported | C11 | preferred |
| F11 | `808005FC` | `advance_stage` | ported | C12 | preferred |
| F12 | `80800728` | `course_start_node -> i16` | ported | C13 | preferred |
| F13 | `80800758` | `count_nodes -> i32` | ported | C13 | preferred |
| F14 | `808007C4` | `build_course` | ported | C14 | preferred |
| F15 | `808009DC` | `set_view` | ported | C15 | preferred |
| F16 | `80800C3C` | `follow_course -> bool` | ported | C16 | preferred |
| F17 | `80800DAC` | `point_ahead -> (Vec3, Vec3)` | ported, O6 | C17 | preferred |
| F18 | `80800E48` | `result -> RideResult` | ported | C18 | preferred |
| F19 | `80800F98` | `play_result_jingle` | ported | C19 | preferred |
| F20 | `80800FF0` | `riding -> bool` | ported | C20 | preferred |
| F21 | `80801034` | `place_at_start_point` | ported | C21 | preferred |
| F22 | `8080105C` | `say(world, actor, text, options: u32)` | ported | C22 | preferred |
| F23 | `80801130` | `announce_result` | ported | C23 | preferred |
| F24 | `808012A4` | `set_phase` | ported | C24 | preferred |
| F25, F26 | `808013B4`, `80801428` | `start_cabin_animation`, `start_body_animation` | ported | C25 | preferred |
| F27, F29 | `8080149C`, `80801534` | `release_body_animation`, `release_cabin_animation` | ported | C25 | preferred |
| F28 | `chflysaucer_entrypoint_0` | `set_body_animation_timer(world, marker, timer)` | ported | C26 | fixed |
| F30 | `80801568` | `change_state` | ported | C27 | fixed |
| F31 | `808017D0` | `start_ride` | ported | C28 | preferred |
| F32 | `8080185C` | `on_message`; helpers H1 `dialog_ended`, H2 `dialog_number -> Option<i32>`, H3 `dialog_step`, H4 `shot_ended -> i32` (no originals) | ported, split (over 80 lines) | C29 | fixed (hook), preferred (helpers) |
| F33 | `80801E98` | `check_boarding` | ported | C30 | preferred |
| F34 | `80802014` | `push_player_out` | ported | C31 | preferred |
| F35 | `80802044` | `check_end_shot` | ported | C32 | preferred |
| F36 | `80802114` | `update_engine_sound` | ported | C33 | preferred |
| F37 | `808021C0` | `update_wind_sound(world, actor, mode)` | ported | C33 | preferred |
| F38 | `80802290` | `steer_animations` | ported | C34 | preferred |
| F39 | `808024E0` | `update`; helpers H5 `update_waiting`, H6 `walk_in`, H7 `update_take_off`, H8 `update_flying` | ported, split | C35 | fixed (hook), preferred (helpers) |
| F40 | `80802CF0` | `place_player` | ported | C36 | preferred |
| F41 | `80802ED8` | `first_update` | ported | C37 | fixed |
| F42 | `80803150` | `on_remove` | ported | C38 | fixed |
| F43 | `808031C8` | `set_texture_frames` | ported | C39 | preferred |
| F44 | `80803224` | `rider_lean -> f32` | ported | C39 | preferred |
| F45 | `8080329C` | `draw_riders(world, actor, position, rotation)` | ported | C40 | preferred |
| F46 | `808035C4` | `draw` | ported | C41 | fixed |
| F47 | `chflysaucer_entrypoint_1` | `saucer_info` (with `saucer_entry`) | ported | C1 | fixed |
| F48 | `80803844` | `target::roll_tier -> Tier` | ported | C42 | preferred |
| F49 | `808038C4` | `target::spawn_target` | ported | C43 | preferred |
| F50 | `808039B8` | `target::spawn_row(…, mode, lifetime)` (the offsets from T3) | ported | C44 | preferred |
| F51 | `80803AF0` | `target::spawn_targets(world, saucer, mode, lifetime)` | ported | C45 | preferred |
| F52 | `80803B60` | `target::first_update` | ported | C46 | fixed |
| F53 | `80803BE8` | `target::on_remove` (empty) | ported | C46 | fixed |
| F54 | `80803BF0` | `target::change_state` | ported | C47 | preferred |
| F55 | `80803C3C` | `target::update` | ported | C48 | fixed |
| F56 | `80803CC4` | `target::burst(world, actor, asset)` | ported | C49 | preferred |
| F57 | `80803D30` | `target::on_message` | ported | C50 | fixed |
| F58 | `chflysaucer_entrypoint_2` | `target::target_info` | ported | C1 | fixed |

58 originals, 58 entry points, 8 helpers. Bundle `SaucerOfPerilWorld` (now the narrow trait `SaucerOfPerilServices`, §2.1; the list is what the code reaches)
(the clinker's set plus `PodWorld`, `DialogCameraWorld`, D-G3, D-G4).
4d L8's spline methods (`advance`, `advance_by`, `sample`,
`vector_sample`, `set_position`, `is_finished`, `passed`, `progress`,
`set_progress`, `set_previous_progress`, `sample_speed`,
`correct_speed`, `set_cut_key`, `vector_channel`, `scalar_channel`)
and the node database's getters (4d L1 unit 5) are their owners' names.

## 6. The cut

Two files, the mapping's two targets: `saucer_of_peril.rs` (F1 to F47 in
the TU's order) and `saucer_of_peril/target.rs` (F48 to F58). F32 and F39
are split into helpers (O7): the hook keeps the message or state
dispatch, each helper one message or state.

## 7. Idioms

- C7, C8: the C's fall-through switches as `if` chains on the camera
  phase, as heggy's (5c-4 §7).
- C27: the C's endless loop as a `loop` with the state as a variable; the
  second pass after C10 is kept.
- C29: the argument's halves as `(i16, i16)`; H2's `None` → the hook's 1.
- C35c: the eight speed windows as one `const` table of (from, to,
  step, limit) rows (code literals), tested in the C's order.
- C6: `while let` over the stage's table; the row copied out before C45.

## 8. Names (ids N)

N1 `SAUCER` (0x2A2), `TARGET` (0x2A4), `RECORD` (0x8D), `RECORD_FLOOR`
(0x226), `JIGGY` (`CollectibleRef(0x18, 1)`), `PAGE` (`(9, 4)`),
`JIGGY_SCORE` (500), `PAGE_SCORE` (400), `STAGE_COUNTER` (flag 0xA34, 3
bits), `RIDE_OPEN` (0xEB), `TOP_TIER` (0x6E9) with its chance 0.001,
`RETURN_FLAG` (0x94), `HOME_MAP` (0xD6), `COURSE_MAP` (0x124),
`SCORE_COUNTER` (0xC0), `REPLAY_ENTRY` (0x69), `MUSIC` (0x11), `VOICE`
(0x41), `POD_OWNER` (5), the interrupts 0x27, 0x28, 0x4B, 0x5F. N2 the
target's `TIER_MODELS` (0x826, 0x827), `SCALE`, `ROW_DISTANCE`,
`FADE_STEP`, `HIT_ALPHA`. N3 flags 0x413..0x418 (first-time dialogs) by
their dialogs; texts raw (0x10C5..0x10E8, 0x1102..0x1104, 0xCEB). N4
the riders' assets 0x829, 0x82A and the animations 0x481..0x48A raw
until 4a's tables name them.

## 9. For the specification and the adapter

- Random draws: C37 (one, stage 1 on map 0x124), C42 (one per target of
  mode 1, before the flag test).
- C6, C43: the spawn's conversion (O9).
- C10: the actor passed in the register; C39: the lean's pass-through
  (both checked in the compiled original).
- C13: the start nodes are read from inside the animation table's ROM
  range; the loader fills `start_nodes` from there.
- C27: the second pass through state 5 after C10.
- T9's `camera_phase` holds the C's numbers (1 framed, 2 node shot).
- The score: the adapter maps T3's `score` to the core block's +0x434
  (Q-5c9-5).

## 10. Considered and rejected

- Merging C7 to C9 into 5c-5's `dialog_shot` (F-S1 to F-S3): other phase
  numbers, `focus_on_marker` instead of the three setters, and a node
  shot whose track may be none (F-S3's `None` is the kind's own marker,
  Q-5c2-1). Kept as heggy does (Q-5c9-7).
- A second shape of `dialog_shot` for heggy and the saucer (the
  planner's recommended (a) of Q-5c9-7): not taken by P1-04.
- One module for both kinds: the mapping has two targets.
- `bool` for the view or the phase: four and ten values.
- Dropping the stick's rest point: the block's layout keeps it (zero).

## 11. Open questions

- **Q-5c9-5 (against 4d, interface §5.2.3 row 12).** The course score is
  the half-word +0x434 of the core block `D_80127194` (the target adds to
  it as `D_801275C8`, the saucer reads it as element 0x21A; the same
  address). 4d maps three parts of that block (L7 store, L8 warp lock,
  L2 clock); none is the score. It must outlive the warps between the
  stages. Options: (a) a fourth part, the saucer's, as T3's `score` in
  `Content::minigames` (state; the adapter maps it from the one global);
  (b) a field of 4d's part beside the warp lock. Recommended (a).
  **Answered (2026-12-12, P2-05):** (a) the saucer's course score is a
  fourth part in `Content::minigames` (T3 `score`), the adapter maps it
  from the one global.
- **Q-5c9-7 (against 5c-5 §0.5, with 5c-4's heggy).** The saucer's
  shot helpers (C7 to C9) follow heggy's shape, not 5c-5's: phase 1
  framed and 2 node shot, the framing by `focus_on_marker` and
  `place_at_player`, a node shot whose track may be no marker (the state
  2 shot) or the sender's (0x0D). Options: (a) a second shape of
  `dialog_shot` for heggy and the saucer (F-S1 fits both as it is; the
  framing as a variant of F-S2; F-S3's track as `Own | None |
  Marker`); (b) each kind keeps its copies. Recommended (a) when 5c-5's
  helper is widened anyway (Q-5c2-1).
  **Answered (2026-12-12, P1-04):** against the planner's conditional
  (a): (b) stands, the saucer keeps its copies in heggy's shape (5c-5's
  helper widens only by `speaker` and `after`; §10).
- **Q-5c9-8 (demand on 4a g3 `kit::util`).** `_subaddieDll_entrypoint_0`
  (C27) is in no plan (5b-6's G3 lists it). Read in the decomp: once per
  marker it sets bit 0 of the marker's word +0x10, keeps the prop flag
  and syncs the rotation. Planned as `kit_util_entry_0(actor)` (neutral);
  the owner names it.
  **Answered (2026-12-12, P2-24):** `kit_util_entry_0` goes into 4a's
  block as (P); 4a's name wins where its plan has one (wave-4 change:
  work item W-6).
- **Q-5c9-9 (against 5-0 §3.2, local block).** The target's local word
  3 (a float, 1.0e8) and words 4..6 (the spawn's origin) are written
  and read by no function of the TU; none of 5-0's fixed framework reads
  covers them. Kept (the block's layout), not dropped by O10, until 4a
  says whether a framework reader exists.
  **Answered (2026-12-12, P2-06):** kept as planned (the oracle compares
  the block's image) until 4a names a reader.
- Q-5c9-2 (0x0D, 0x56, 0x59), Q-5c9-3 (behaviour bits 20 and 29),
  Q-5c9-4 (D3: `_capod_entrypoint_6` and `_gcdialogcamera_entrypoint_6`
  with the siblings' names): §11 of `balloon_burst.md`.
- 5a-5's Q-5a5-1 (`func_800D0A9C`, now `is_spawned` by P1-24, as
  "given"): this TU's reading supports it (no new question).
- **Q-PC9-1 (plan check 5c-9; against P1-03).** 0x0D was the module
  constant `DIALOG_CUE`; the catalogue has `Message::RELEASE_HELD`, the
  registry's send to the parent of a spawned collectible (H3 spawns the
  jiggy with the saucer as parent).
  **Answered (provisional, D-W5-99, 2026-12-22):** `Message::RELEASE_HELD` (as
  D-W5-97; for the author: overrides P1-03).
- **Q-PC9-3 (plan check 5c-9).** C15 and C27 take controllers from the
  animation pool that belong to no actor's handle;
  `animation::pool::acquire_controller` is `pub(crate)` on main.
  **Answered (provisional, D-W5-99, 2026-12-22):** this unit makes it `pub` and
  names the saucer in its doc (its siblings are public already).

## 12. Checks

- [x] every function has a row and an F id (58; 8 helpers for F32, F39)
- [x] stop points: C6, C43 (O9); random draws C37, C42
- [x] raw values named (K&R calls, the missing returns, C10 and C39
      checked in the compiled original, the words passed as floats, the
      packing's conversions, the score's `i16` wrap)
- [x] no values of initialised data, no quoted C (the event tables'
      domains checked by a script that prints ranges only)
- [x] declarations in the scratch crate (`src/saucer_of_peril.rs`,
      `src/saucer_of_peril/target.rs`, `src/group.rs` D-G3, D-G4 and two
      stand-ins); `cargo check` passed
