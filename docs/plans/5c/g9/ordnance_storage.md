# Plan: `subsystems::minigame::ordnance_storage` (from `ch/tnt/mineshoot.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-9; the group's shared sections are §0 of `balloon_burst.md`.

## 1. Summary

The ordnance storage's game in four kinds. The **entrance trigger**
(actor 0x2BD) checks the map's entrance once: entrance 3 gets a screen
transition, a blast and a camera shot, entrance 2 a camera shot,
entrance 1 the first-person hand-over (once, as clinker's trigger); after
the closing cutscene it gives the jiggy. The **controller** (0x2BC)
spawns a **walker** (0x2BE) per prop; the first walker struck starts the
timer and warns the others (they flash); striking a walker defuses it
(a count on a counter), shooting one makes it explode (the round fails:
a series of blasts around the player, then a dialog and a warp); in a
replay the time counts up and is a record; the music speeds up as the
time runs out. A walker turns to the player, hops away when noticed,
turns from walls, and leaves five **debris** pieces (0x2C3) when it is
defused or explodes; the debris bounce, spin, smoke and fade. 46
functions.

## 2. Contract (ids C)

Walker: data block 0 `WalkerBlock` (T3: route mode, warning, flash,
motion, the steering's `SteerResult`); local block `MoverLocal` (T4: the
fuse's spark point, the speed, the velocity, the gravity; the debris use
the same layout from +0x24); `target_yaw` the heading;
`target_pitch` the spark's frame (walker) or the spin (debris); the tint
(+0x98..+0x9B, 4a g1 `kit::fade`) the flash's colour; the loop sound's
source byte (+0x5F, 4a g1 `kit::audio`); activity bit 12
(`ActivityFlags::frame_flag`, 4a) gates the draw's flash and the debris.
Controller: data block 0 `OrdnanceGame` (T5); `placement_value` the
round's seconds (§0.3); timer slot 0. Trigger: behaviour bit 18 (§0.3,
Q-5c9-3; 4a's `behaviour_bit_18`, the view `entry_checked`, P1-17)
"entrance checked"; `timer` the reward's delay. `is_spawned` (P1-24)
as clinker (supports Q-5a5-1). Random draws are named per row; no row
has a stop point or a wrap unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtntmineshoot_entrypoint_0` to `_3` | – | – | the descriptors: walker (T1's animation table, update C8, `follow_path`, draw C12, handlers getter, first C7, spawn hook, message C11); controller (update C22, `follow_path`, `set_standard_draw`, on-remove C25, first C19, spawn hook, message C27); trigger (update C34, `follow_path`, `set_standard_draw`, on-remove and first C32's empties, spawn hook, message C35); debris (update C38, `follow_path`, draw C37, first C32's empty, spawn hook, no message) | – | the registry's rows | – |
| C2 | `80800000` (defuse sounds) | – | `play_script(position, defuse_sounds[0])`, then `[1]` | – | – | – | – |
| C3 | `8080003C` (explosion particles) | – | `create_from_script(position, None, 1.0, 4, explosion)` | – | – | – | – |
| C4 | `80800078` (a blast) | – | point := the given one, or `player_position_of(main_player)`; `play_script(point, blast sound)`; shake ≠ 0 → `start_shake_at(0, 50, shake, point)`; `rumble::request(0, 0.5, 2.0, 0.5)` | – | point or none; shake 0 and not | – | – |
| C5 | `80800150` (the fuse's sound) | the loop source | `update_loop_sound(actor, position, true, fuse sound)`; then the source byte := 0 (dropped, not finished) | – | – | – | – |
| C6 | `80800188` (the blast's particles) | – | centre := the point, or the main player's position + 200 along its `yaw_of` (`add_assign_xz_direction`); `create_from_script(centre, None, 1.0, 1, blast_particles[0])`, then `[1]` | – | point or none | – | – |
| C7 | `80800228` (walker's first update) | block | C16; C9(0); `SteerResult::reset(route)` | the C passes the actor and the position too (not read) | – | – | – |
| C8 | `80800280` (walker's update) | block, local, `target_yaw` | flags := C15; **1**: `noticeable()` ≠ 0 → C10(2); `target_yaw` := `yaw_to_player`; `turn_yaw(0.1, 4, 360)`. **2**: wall := flags & 4; wall → speed := 0; motion 4 → wall: `target_yaw` := `normalize_degrees(yaw + `**random** `next_float_in(140, 220))`, C10(3); else C10(1). **3**: `turn_yaw(0.75, 4, 360)`; `target_yaw` = yaw (exact) → C10(1). **4**: C2; `defer_message(actor, 4)`. **5**: C3; `defer_message(actor, 5)`. Then every state: main player `push_out_of_cylinder(position, scaled_model_height, 0.0, scaled_model_radius)` | the yaws compared as floats exactly; one draw only on a wall at a stop | states; wall and not; motion 4 and not | – | – |
| C9 | `80800440` (route mode) | block | mode byte ≠ 2: mode 0 → `reset_activity_radius(actor, false)`; 1 or 2 → `(actor, true)`; then byte := mode | K&R; once 2 it stays | 0, 1, 2, others; byte 2 | – | – |
| C10 | `808004BC` (walker's state change) | – | **2**: `play_animation(2)`, C13(1). **4**: `play_animation(4)`, C13(2), `set_collidable(false)`, C9(2). **5**: `play_animation(5)`, C13(2), `set_collidable(false)`, C9(2), `rumble::request(0, 0.5, 2.0, 0.75)`, then (fall-through) `play_animation(5)` again. Others: `play_animation(state)` | returns 1, read by no caller (dropped) | each state | – | – |
| C11 | `808005AC` (walker's message hook) | – | `ACTIVATED` → `acquire_route`, 1. `WARN` → C17(1), 1. `DETONATE` → C10(5), 1. `SHOT` → `send_to_actor_id(CONTROLLER, EXPLODED, 0)`, C10(5), C4(position, 0.95), 1. `STRUCK` → `send_to_actor_id(CONTROLLER, messages::WALKER_STRUCK, 0)` (0x4F, P1-01), C10(4), C17(2), 1. `AFTER_LOOP` → `frame_flag` → C36(actor, argument); `mark_for_deletion(actor)`; **0** (falls into the default). Others 0 | the C passes the actor by reference to C36 (re-read) | each message; frame flag set and not | – | – |
| C12 | `808006D0` (walker's draw) | block, local, `target_pitch` | `set_part_selector(3, warning ≠ 2)`; flash ≠ 0 → `set_env_color(tint r, g, b, a)`; `set_standard_draw`; `frame_flag` → C18; warning 1 → `target_pitch` += 1, ≥ 16 → 0; spark point := `shared_points().get(4)`; asset := `cached_asset(SPARK_SPRITE)`; colour (0.5, 0.5, 0.5); `set_combine_mode(1)`; `set_keep_small(1)`; `draw_billboard(list, asset, target_pitch as i32, 0, spark point, colour)` | the flash advances in the draw (C18 here, not in the update) | warning 0, 1, 2; flash 0 and not | – | – |
| C13 | `80800830` (motion) | block, local | **1**: d := `min_f32(distance(main player's position, position), 2000)` × 0.0005; speed := scale × (1 − d) × 500; duration := d × the C's 0.67 literal (a float just below it) + 0.33; jump := (d × 200 + 200) × scale; velocity := (0, jump, 0); gravity := (−jump − jump) / duration; duration += d × 0.5; `set_duration(actor, duration)`; `play_script(position, hop sound)`; C9(1). **2**: velocity y > 0 → 0. **3**: velocity cleared, gravity 0. **4**: the same and speed 0, C9(0). Then motion := the argument | K&R; the C's sums in order | d 0, 1; each motion | – | – |
| C14 | `80800A1C` (flee step; returns flags) | `target_yaw`, block | `target_yaw` := `normalize_degrees(yaw_to_player + 180)`; `steer(actor, route, Headings { wanted: yaw, goal: target_yaw }, 200, options 0x4000, None)`; `turn_yaw(0.1, 4, 100)`; flags := `move_actor(actor, 0x325)` \| `move_actor(actor, 0x4004)` | the C passes six arguments: the anchor (`None`) is read only with the option 0x1000 (4a Q-g3-13), not given here; `steer`'s result is not read | – | – | – |
| C15 | `80800AD0` (motion step; returns flags) | block, local | motion **1**: flags := C14; flags & 8 → C13(3). **2**: speed ×= 0.5; flags := C14; & 8 → C13(4). **3**: speed ×= 0.5; flags := C14; `is_stopped` → C13(4). **4**, others: flags 0 | – | each motion; bit 8 | – | – |
| C16 | `80800BCC` (clear the warning) | block | warning := 0; flash := 0 | declared `int` without a return [D] | – | – | – |
| C17 | `80800BF4` (set the warning) | block | warning := the argument; 0 → flash 0; 1 → **random** `next_u32() & 1` → flash 1, else 2; level := **random** `next_unit()`; 2 → flash 3 | K&R; two draws in state 1, in this order | 0, 1, 2 | – | – |
| C18 | `80800C90` (flash step) | block, the tint | dt := `delta`; flash **2**: level −= dt × 4, < 0 → 0 and flash 1; **1**: += dt × 4, > 1 → 1 and flash 2; **3**: += dt × 4, > 1 → 1 and flash 0; then v := level × 224; tint r := 255 − (v × 0.5) as i32; g, b := v as i32 + 31; a := 255 | the bytes keep the low 8 bits (in range here) | levels 0, 1, out of range | – | – |
| C19 | `80800E10` (controller's first update) | block | source := `allocate_source()`; `set_policy(source, 3)`; `set_distance_falloff(source, 0)`; `sub_game_hide_timer(0)` | – | – | – | – |
| C20 | `80800E64` (controller's state change; 76 lines) | block | only when the state differs: **2**: phase 0; `show_counter(WALKERS_COUNTER, walkers, 0)`. **3**: `unlock_replay_entry(0x63)`; `start_timer(0, placement_value as f32, placement_value)`; `enable_timer(0, true)` (P4-01); `send_to_actor_id(WALKER, WARN, 0)`. **4**: `set_theme_speed(1.0)`; phase 1; `sub_game_hide_timer(0)`; C28(0xFA2). **5**: phase 2; blast step 0; `sub_game_hide_timer(0)`. **7**: `sub_game_hide_timer(0)`; `hide_counter(TIME_COUNTER)`; `hide_counter(WALKERS_COUNTER)`. **8**: as clinker's 9 (`set_on_arrival(p, None, 0)`, interrupts 0x8F, 0x62, 0x61 with 0, C28(`record(RECORD)` ≠ 0 ? 0xFB3 : 0xCEC), `set_input_frozen_of(main, true)`). **9**: phase 0; time 0; `show_counter(TIME_COUNTER, 0, 0)`; `show_counter(WALKERS_COUNTER, walkers, 0)`; `send_to_actor_id(WALKER, WARN, 0)`. **11**: `submit_record(LOWER_IS_BETTER, RECORD, time as i32)` → 0xFB4 beaten, 0xFB5 equal, 0xFB6 worse; C28. **10**: blast step 0. **12**: C28(0xCEB). Then `start_animation(state)` | K&R; `placement_value` converted as unsigned | each state; the same state again | – | – |
| C21 | `80801128` (the music's speed) | – | t := `timer_time(0)`; t > 10 → `remap_clamped(t, placement_value, 0, 1.0, 1.4)`; else `remap_clamped(t, 10, 0, 1.4, 1.55)`; `set_theme_speed(that)` | – | t at 10; t above the round's seconds | – | – |
| C22 | `808011D4` (controller's update) | block | **2**: `set_counter_value(WALKERS_COUNTER, walkers, 0)`. **3**: the same; C21; `timer_expired(0)` → C20(5). **5**: C23. **9**: time := `min_f32(time + delta, 999)`; `show_counter(WALKERS_COUNTER, walkers, 0)`; `show_counter(TIME_COUNTER, time as i32, 0)`. **11**: `show_counter(TIME_COUNTER, time as i32, 0)`. **10**: C24. Others nothing | – | states | – | – |
| C23 | `80801318` (the failure's blasts) | block, `timer` | `player_position_of(main)` (read, not used); step **0**: source `set_position(position)`, `set_sound(BLAST_SOUND)`, `set_volume(0x7FFF)`, `play`; `timer` := 1.0; step 1. **1**: `step_timer(timer)` → `stop(source)`, `send_to_actor_id(WALKER, DETONATE, 0)`, C28(0xFA3), step 2. **2**: C4(None, 0.95); C6(None); `timer` := **random** `next_float_in(0.67, 1.0)`; step 3. **3**: `step_timer(timer)` → step 2 | K&R | each step | – | the unused position |
| C24 | `8080146C` (the replay's failure blasts) | block, `timer` | as C23 with: step 0 also delay := 5.0; step 1 without the dialog; step 3: `step_timer(delay)` → C4(None, 0.95), C5(actor), step 4, `timer` := 1.0; else `step_timer(timer)` → step 2; step **4**: `step_timer(timer)` → C20(12) | the second timer steps only when the first did not expire (the C's `else`); **random** in step 2 | each step | – | the unused position |
| C25 | `80801604` (controller's on remove) | block | `sub_game_hide_timer(0)`; `hide_counter(WALKERS_COUNTER)`; source ≠ 0 → `finish(source)`, source := 0 | declared `int` without a return [D] | – | – | – |
| C26 | `80801658` (spawn the walkers) | the new walkers | marker := the actor's; not given(JIGGY) **or** replay (the replay read only when given) → props := `props_with_id(WALKER_PROP, 20)`, else none; per prop: `spawn_at_short(WALKER, prop, the prop's yaw field)`; the caller's actor re-read through the marker; returns the count | **stop point** (O9, each spawn); the re-read as clinker's C9 | given and not; replay; 0 and 20 props | – | – |
| C27 | `80801714` (controller's message hook) | block | `MAP_LOADED` (0x49, P1-02): replay → walkers := C26, C20(8); else not given → walkers := C26, C20(2); else walkers := 0. `EXPLODED` → C20(replay ? 10 : 5); `set_input_frozen_of(main, true)`. `messages::WALKER_STRUCK` (0x4F, a walker struck; P1-01): walkers −= 1; ≠ 0 → not replay and state 2 → C20(3); then state 3 → `start_track(0xE)`; = 0 → `start_track(0x10)`, C20(replay ? 11 : 4). `DIALOG_CHOICE` → C29(high, low). `DIALOG_ENDED` → C30(high, low). `PARTY_DEFEATED` → C20(7). `PLAYER_DIED`: not replay → 0; else C20(12). Handled 1, others 0 | the state read again after a change (so the first strike also plays the track); the walkers written into the block read after the spawns | each message; 1 and 2 left; replay | – | – |
| C28 | `80801974` (say) | – | options 7; 0xCEC, 0xFB3 → 0x23; 0xCEB → 0x144; 0xFA4 → 7; 0xFA2, 0xFA3 and every other → 7 and `set_input_frozen_of(main, true)`; `say(marker, dialog, options, None, 0x3F)` | returns 1, read by no caller (dropped) | each dialog | – | – |
| C29 | `80801A18` (dialog number) | – | 0xFB3 → `record(RECORD)` widened; others 0 | K&R | – | – | – |
| C30 | `80801A54` (dialog ended) | – | 0xFA3 → C4(None, 0.95), C5(actor), `set_listed_warp_transition(1, 5)`, `go_to(MAP, 3)`. 0xFA2 → `start_cutscene(MAP, CUTSCENE)`. 0xFB3 → C28(0xCEC). 0xCEC → `set_input_frozen_of(main, false)`, C20(9). 0xFB4..0xFB6 → C20(12). 0xCEB → unfreeze; answer > 0 ? `restart_replay_entry` : `leave_replay_entry`. Others nothing | K&R | each dialog | – | – |
| C31 | `80801BA0` (the entrance's blast) | – | point := T1's entrance point (copied); `create_from_script(point, None, 1.0, 2, entrance particles)`; `start_shake_at(0, 20, 0.9, point)` | – | – | – | – |
| C32 | `80801C10`, `80801C18`, `80802140` (empty hooks) | – | nothing | – | – | `Some` of an empty function each (I19) | – |
| C33 | `80801C20` (check the entrance) | bit 18 | not `entry_checked` → set it; state ≠ 3 → by `map_entrance`: **3** → `start_main_listed(6)`, C31, C4(None, 0.25), `start_animation(4)`, `start_node_camera(marker, None, 7, 0x2000)`; **2** → `start_animation(4)`, `start_node_camera(marker, None, 2, 0x2000)`; **1** → `ability_learned(0x15)` and `transformation_of(slot 0)` = 1 and not `replace_progress_flag(FIRST_AIM, true)` (in this order) → `start_animation(2)`, `start_node_camera(marker, None, 5, 0x2020)`, `enter_first_person(main)` | – | bit set and not; state 3; entrances 1..3, others | – | – |
| C34 | `80801D6C` (trigger's update) | `timer` | C33; **3**: `step_timer(timer)` → `spawn_collectible(JIGGY, None, 1, None)`, `start_animation(1)`; others nothing | – | – | – | – |
| C35 | `80801DEC` (trigger's message hook) | `timer` | `SHOT_END`: state 4 → unfreeze, `send_interrupt(main, 0x73)`, `start_animation(1)`, not given → C28(`map_entrance` = 2 ? 0xFAB : 0xFA4); 3 in every state. `MAP_LOADED` (0x49, P1-02): `cutscene_runs(CUTSCENE)` → `start_node_camera(marker, None, 0, 0x900)`, `start_animation(3)`, `timer` := 0.15, 1; else 0. `DIALOG_ENDED` → unfreeze, 1. `FIRST_PERSON_RAISED`: state 2 → `send_interrupt(argument as a slot, 0x73)`, `start_animation(1)`, `release_pod_camera`, `send_interrupt(main, 0x99)`, 1; else 0. Others 0 | – | each message and state | – | – |
| C36 | `80801F90` (spawn the debris) | the new pieces | table := kind 4 ? the first : the second; entry := its first; angle := the walker's yaw; per piece (5): p := `spawn_at_actor(DEBRIS, walker)`; p's tint := the walker's tint (four bytes); `start_animation(p, entry.state)`; `set_model(p, entry.model, the marker's current animation)`; p's gravity := entry.gravity; p's `target_yaw` := entry.fall_limit; p's yaw := **random** `next_float_in(−30, 30)` + angle; angle += 72; offset := `set_xz_direction(p's yaw, entry.spread)`, y := entry.height; p's position += offset; offset y := 0; p's velocity := `set_length_into(offset, `**random** `next_float_in(speed))`; p's velocity y := **random** `next_float_in(rise)`; p's `target_pitch` := **random** `next_float_in(spin)`; entry := the table's second | **stop point** per spawn (O9); the walker re-read per spawn (the C's reference, 4a g2 F7 [D]); four draws per piece in this order | kinds 4 and 5 | – | – |
| C37 | `80802148` (debris' draw) | – | `set_env_color(tint r, g, b, a)`; `set_standard_draw`; C40 | – | – | – | – |
| C38 | `80802198` (debris' update) | – | hit := C39; C41(hit) | declared `int` without a return [D] | – | – | – |
| C39 | `808021C4` (debris' move; returns hit) | local, position | dt := `delta`; velocity y += gravity × dt; < `target_yaw` (the lowest) → `target_yaw`; step := `scale_into(velocity, dt)`; next := `add(position, step)`; hit := `segment_hit_with_margin(position, next, normal, 0x024200A1, 15.0)`; hit → velocity := `reflect(velocity, normal)`; position := next (also on a hit) | K&R | hit and not | – | – |
| C40 | `80802320` (debris' effects; from the draw) | – | state **5**: **random** `next_u32() & 3` = 0 and `bone_position(marker, 4)` → emitter := particles `run_script(None, bone, None, 1.0, smoke)`, `set_asset(emitter, frames() & 1 ? 0x9E3 : 0x9E2)`, `spawn(emitter, 1)`. **3**: **random** `next_u32() & 0xF` < 3 and bone 4 → emitter (sparks), `set_alpha(emitter, tint a)`, `spawn(emitter, 1)` | one draw per draw call in states 3 and 5; the bone read only after the draw passes | states; draw values | – | – |
| C41 | `808022A8` (debris' turn) | rotation, velocity | hit → `yaw_of_xz_vector(velocity)` → yaw := it; `scale_assign(velocity, 0.8)`; `start_fade_out_and_delete`; then pitch += `target_pitch` × `delta` | K&R | hit and not; a vertical velocity (no yaw) | – | – |

Exceptions to O6/O7: none. O9: C26, C36.

## 3. State (ids T)

- **T1 `OrdnanceStorageData`** (`Content::minigames.ordnance_storage`,
  ROM): the walker's animation table, its sounds (hop, two defuse sounds,
  the fuse's loop), the explosion's particles, the blast's sound and two
  particle records, the entrance's point and particles, the debris table
  (two tables of two 0x30-byte entries, T2), the debris' smoke and
  sparks. No variables.

## 4. Types (ids T)

```rust
pub struct DebrisEntry {                     // T2, 0x30 bytes
    pub state: i32, pub unread_04: i16, pub model: u16,
    pub gravity: f32, pub fall_limit: f32, pub spread: f32, pub height: f32,
    pub speed: [f32; 2], pub rise: [f32; 2], pub spin: [f32; 2],
}
pub struct WalkerBlock {                     // T3
    pub route_mode: u8, pub warning: u8, pub unread_02: [u8; 2], pub flash: u8, pub unread_05: [u8; 3],
    pub flash_level: f32, pub unread_0c: [u8; 8], pub motion: u8, pub unread_15: [u8; 3],
    pub route: SteerResult,                  // +0x18 (4a g3 T6)
}
pub struct MoverLocal { pub spark_point: Vec3, pub speed: f32, pub velocity: Vec3, pub gravity: f32 } // T4
pub struct OrdnanceGame {                    // T5
    pub walkers: i32, pub phase: i32, pub time: f32, pub source: u8, pub unread_0d: [u8; 3],
    pub blast_step: u32, pub blast_delay: f32,
}
pub mod messages { EXPLODED = 0x05 (walker → controller), DETONATE = 0x05 (controller → walker), WARN = 0x0A,
                   WALKER_STRUCK = 0x4F (walker → controller) }   // module constants (P), P1-01
// walker_states 1..5, states 1..5, 7..12 (6 unused), trigger_states 1..4
```

`warning`, `flash` and `motion` stay bytes: their writers store 0 to 3
or 1 to 4 (O1 does not apply); `phase` is written and not read (kept for
the block's layout).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `80800000` | `defuse_sounds` | ported | C2 | preferred |
| F2 | `8080003C` | `explosion_particles` | ported | C3 | preferred |
| F3 | `80800078` | `blast(world, point: Option<&Vec3>, shake)` | ported | C4 | preferred |
| F4 | `80800150` | `start_fuse_sound` | ported | C5 | preferred |
| F5 | `80800188` | `blast_particles(world, point: Option<&Vec3>)` | ported | C6 | preferred |
| F6 | `80800228` | `walker_first_update` | ported | C7 | fixed |
| F7 | `80800280` | `walker_update` | ported | C8 | fixed |
| F8 | `80800440` | `set_route_mode(world, actor, mode: u8)` | ported | C9 | preferred |
| F9 | `808004BC` | `walker_change_state` | ported | C10 | preferred |
| F10 | `808005AC` | `walker_on_message` | ported | C11 | fixed |
| F11 | `808006D0` | `walker_draw` | ported | C12 | fixed |
| F12 | `80800830` | `set_motion(world, actor, motion: u8)` | ported | C13 | preferred |
| F13 | `80800A1C` | `flee_step -> u32` | ported | C14 | preferred |
| F14 | `80800AD0` | `motion_step -> u32` | ported | C15 | preferred |
| F15 | `80800BCC` | `clear_warning` | ported | C16 | preferred |
| F16 | `80800BF4` | `set_warning(world, actor, warning: u8)` | ported | C17 | preferred |
| F17 | `80800C90` | `flash_step` | ported | C18 | preferred |
| F18 | `chtntmineshoot_entrypoint_0` | `walker_info` | ported | C1 | fixed |
| F19 | `80800E10` | `controller_first_update` | ported | C19 | fixed |
| F20 | `80800E64` | `change_state` | ported | C20 | fixed |
| F21 | `80801128` | `update_music_speed` | ported | C21 | preferred |
| F22 | `808011D4` | `controller_update` | ported | C22 | fixed |
| F23 | `80801318` | `failure_blasts` | ported | C23 | preferred |
| F24 | `8080146C` | `replay_failure_blasts` | ported | C24 | preferred |
| F25 | `80801604` | `controller_on_remove` | ported | C25 | fixed |
| F26 | `80801658` | `spawn_walkers -> i32` | ported | C26 | preferred |
| F27 | `80801714` | `controller_on_message` | ported | C27 | fixed |
| F28 | `80801974` | `say(world, actor, dialog: TextId)` | ported | C28 | preferred |
| F29 | `80801A18` | `dialog_number -> i32` | ported | C29 | fixed |
| F30 | `80801A54` | `dialog_ended` | ported | C30 | fixed |
| F31 | `chtntmineshoot_entrypoint_1` | `controller_info` | ported | C1 | fixed |
| F32 | `80801BA0` | `entrance_blast(world)` | ported | C31 | preferred |
| F33 | `80801C10` | `trigger_first_update` (empty) | ported | C32 | fixed |
| F34 | `80801C18` | `trigger_on_remove` (empty) | ported | C32 | fixed |
| F35 | `80801C20` | `check_entrance` | ported | C33 | preferred |
| F36 | `80801D6C` | `trigger_update` | ported | C34 | fixed |
| F37 | `80801DEC` | `trigger_on_message` | ported | C35 | fixed |
| F38 | `chtntmineshoot_entrypoint_2` | `trigger_info` | ported | C1 | fixed |
| F39 | `80801F90` | `spawn_debris(world, actor, kind)` | ported | C36 | preferred |
| F40 | `80802140` | `debris_first_update` (empty) | ported | C32 | fixed |
| F41 | `80802148` | `debris_draw` | ported | C37 | fixed |
| F42 | `80802198` | `debris_update` | ported | C38 | fixed |
| F43 | `808021C4` | `debris_move -> bool` | ported | C39 | preferred |
| F44 | `808022A8` | `debris_turn(world, actor, hit: bool)` | ported | C41 | preferred |
| F45 | `80802320` | `debris_effects` | ported | C40 | preferred |
| F46 | `chtntmineshoot_entrypoint_3` | `debris_info` | ported | C1 | fixed |

46 originals, 46 entry points. Bundle `OrdnanceStorageWorld` over the
same traits as clinker's plus `SpatialWorld` (steering, the moves, the
segment test).

## 6. The cut

One file `ordnance_storage.rs` (the mapping's one target), four kinds in
the TU's order. No function is over 80 lines. The walker's and the
debris' local blocks share one type (`MoverLocal`): the same offsets,
the debris use velocity and gravity only.

## 7. Idioms

- C10: state 5's fall-through as two `play_animation` calls in the arm.
- C11: `AFTER_LOOP` returns 0 after its work (the C's fall-through).
- C23/C24: the step as a `match` on `blast_step`; one helper is not
  formed (the two differ in four places: the dialog, the delay, the loop
  sound, the last step).
- C36: `entry` as an index (0 for the first piece, then 1).

## 8. Names (ids N)

N1 `WALKER` (0x2BE), `CONTROLLER` (0x2BC), `DEBRIS` (0x2C3),
`WALKER_PROP` (0x2BA), `MOST_WALKERS` (20), `DEBRIS_PIECES` (5), `JIGGY`
(`CollectibleRef(0xF, 1)`), `RECORD` (0x95), `WALKERS_COUNTER` (0x102),
`TIME_COUNTER` (0xCC), `CUTSCENE` (0x18), `MAP` (0x163, entrance 3 for
the warp), `SPARK_SPRITE` (0x9C6), `BLAST_SOUND` (0x414), replay entry
0x63. N2 flag `FIRST_AIM` (0x6B9). N3 texts: won 0xFA2, failed 0xFA3,
the trigger's 0xFA4 and 0xFAB, replay intro 0xFB3, results
0xFB4..0xFB6, `READY` 0xCEC, `PLAY_AGAIN` 0xCEB. N4 the moves 0x325 and
0x4004, the segment test's flags 0x024200A1, the smoke assets 0x9E2 and
0x9E3, interrupts and tracks raw as clinker's N4.

## 9. For the specification and the adapter

- Random draws: C8 (one, on a wall at a stop), C17 (two), C23 and C24
  (one per blast), C36 (four per piece, twenty per spawn), C40 (one per
  draw call).
- C12 and C40 work in the draw (the flash, the smoke): the order of draw
  and update is the framework's.
- C26, C36: the spawns' conversions (O9).

## 10. Considered and rejected

- A shared helper for C23 and C24 (see §7).
- `bool` for `warning` (three values).
- Splitting the TU into four modules: the mapping has one target.

## 11. Open questions

- The messages 0x05 (two meanings by direction) and 0x0A, and 0x4F as "a
  walker struck": Q-5c9-2. Answered by P1-01 (`balloon_burst.md` §0.4):
  module constants of this module, 0x4F's as `WALKER_STRUCK` (P).
- Behaviour bit 18 (`entry_checked`): Q-5c9-3. Answered by P1-17: the
  view `entry_checked` over 4a's `behaviour_bit_18`.
- `set_on_arrival` for a slot, `enter_first_person`: as clinker (no new
  question).

## 12. Checks

- [x] every function has a row and an F id (46)
- [x] stop points: C26, C36 (O9); random draws named in order
- [x] raw values named (K&R calls, the missing returns, the fall-throughs,
      the dropped loop source, the steer's anchor)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/ordnance_storage.rs`);
      `cargo check` passed
