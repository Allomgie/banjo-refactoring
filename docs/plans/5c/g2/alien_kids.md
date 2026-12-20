# Plan: `actors::npc::alien_family::kids` (from `ch/alienkids.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-2, unit 2 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0.

## 1. Summary

The alien dad's three kids in Hailfire Peaks (actor ids 0x456, 0x457,
0x458) and the ice block that holds the first two (0x459). Each kid is
frozen or trapped until the player frees it (blowing up the ice block,
Kazooie's egg hatching in the third kid's case), talks, walks or climbs
home, and is beamed up when the dad calls. Three kinds share one
message hook, one first update and the tails of their updates; the
ice block is a kind of its own. 32 functions.

## 2. Contract (ids C)

Each kid's data block 0 is `AlienKidState` (T2): the home point and yaw
from its placement prop, four ring angles, the life-force spell and the
ice block's marker. The local block: word 3 the walking speed read by
the move steps, word 4 a sound timer, word 7 the climbing speed. Kid
index `k` = actor id − 0x456 (0..2). Calls to a marker's actor read
through the result of `of_marker` without a check unless stated
(panic "alien kid: no ice block").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chalienkids_entrypoint_0` .. `_3` | – | – | the descriptors of kid 1, kid 2, kid 3, the ice block (the third kid's first word is a pointer-typed variable: same bytes) | – | the registry's rows | – |
| C2 | `80800030` (kid 1's first update) | – | C12(selector 0x32, flag 0x372, state 4) | K&R `int` without `return` [D] | – | – | – |
| C3 | `80800058` (kid 1's update) | state, position | C24; **2** C21; **3** C14(0x9E5) → `play_animation(4)`, `clear_activity_radius(actor, false)`; **5** `is_stopped` → `drawn_point(own, 4)` into the position, `play_animation(14)`, `say(0x1284, 6, position, voice 0xB7)`; **15** `move_actor(steps 0x1005)`; **16** C20(texts 1, 4). Then C19, C17, C18 | – | states listed; others only the tails | – | – |
| C4 | `8080017C` (kid 2's first update) | draw mode | C12(0x33, 0x373, 6); not flag 0x373 and not `ending_cutscene_runs` → `set_draw_mode(2)` | K&R `int` [D] | – | – | – |
| C5 | `808001D0` (kid 2's update) | state, `marker_fixed`, `kind_value` | C24; **2** C21; **3** C14(0x9E5) → `play_animation(6)`, reset false; **7** `step_timer` → `play_animation(8)`, `marker_fixed` := false; **8** `has_passed(0.4)` → `set_draw_mode(1)`; stopped → `drawn_point`, `say(0x1285, 4, …)`, state 14; **15** steps 5 while `kind_value` ≠ 0 (decremented), then 0x1005; `move_actor`; **16** C20(texts 2, 3). Then C19, C17, C18 | `kind_value` is the 9-bit field (5c-5 D2) | – | – | – |
| C6 | `80800370` (kid 2's draw) | block spell | spell → `tint_as` saved, `life_force::tint(spell)` set, C10, restored; else C10 | K&R | spell or none | – | – |
| C7 | `80800408` (kid 3's first update) | prop flag | C12(0x34, 0x374, 9); state 9 → `set_prop_flag` | – | – | – | – |
| C8 | `80800454` (kid 3's update) | state | C24; **2** C21; **3** C14(0x9E5) → `play_animation(9)`, reset false; **9** `approach_by_form(position, rules A, texts 4, 2)` none → `slot_standing_on(own marker)`; a slot and flag 0x371 → `main_player_interrupt_with_marker(slot, 0x53, own)`; **0xB** timer → `set_control_lock(main, 0)`, `play_animation(14)`, `say(0x1286, 6, …)`, `clear_prop_flag`; **0xC** C14(0x9E6) → C16(0x374); **0xD** C14(0x9E6) → `main_release_pod`, reset false, state 0x10, `send_to_actor_id(ALIEN_DAD, ARRIVED, actor id)`; **0x10** C20(texts 3, 3). Then C19, C17 (no shadow) | the slot −1 as none | – | – | – |
| C9 | `80800648` (the kids' message hook) | block, partner, state, timer, `marker_fixed` | **`AFTER_LOOP`** 0, 1: `spawn_at_actor(ICE_BLOCK)` → block ice := its marker; its partner := own marker; its yaw 0; its `target_yaw` word := flag 0x6B4 for 1, else 0 (T26); not flag 0x376 → its `set_collidable(false)`, else its `set_visible(false)`. 2: `life_force::spawn(own, position − 120 up, 100, 4.0, 0x12)` → block spell. 3: `spawn_at_point(BEAM, position, 0)` → partner. **`FREED`** kid 1: `throw_from(main, ROM point A)`, `play_animation(5)`, `marker_fixed` := false, `main_enter_pod_with_node_camera(own, 0, 0x60, 0x30)`; kid 2: `throw_from(main, ROM point B)`, `say(0x12CE, 6, …)`, node 0x5D; then block ice := none. **`HATCH`** point := position + xz(yaw + 40, 150); `throw_from(main, point)`; `set_control_lock_at(main, 2, position)`; node 0x65; state 0xB; timer 2. **`DIALOG_ENDED`** C11(halves). **`SHOT_END`** 0xC → `send_to_actor_id(KID_2, RESCUE_START, 0)` → 4; 0xF → `KID_3` → 4; 0x13, 0x16 → C15(0x372 / 0x373), reset false, state 0x10, release pod, `send_to_actor_id(ALIEN_DAD, ARRIVED, actor id)` → 4; others → **2**. **`RESCUE_START`** state 2, `set_active(true)`, reset true; kid 1: timer 4, node 0xC (0x2030); kid 2: timer 2.5, release, node 0xF (0x2030); kid 3: timer 2, `set_prop_flag`, release, node 0x12 (0x2010). **`MUMBO_SPELL`** `defer_message(2)`, node 0x31 (0x30), reset true, timer 6, state 7. **`SPELL_DONE`** spell := none. **`BEAM_UP`** in state 0x10: reset true, state 0x12, `defer_message(3)`, timer 1.2. **`RESOURCES_*`** C22, C23. **`ACTIVATED`** ice := none; kid 1: not 0x372, not ending → `defer_message(0)`; kid 2: not 0x373, not 0x6B4, not ending → `defer_message(1)`. **`DIALOG_CAMERA`** `set_shot_scaled(ROM framing, scale)` [D bits]. Others → 0; handled → 1 | the spawns are not checked (panic "alien kid: spawn failed") | each case | – | – |
| C10 | `80800D58` (kid draw) | – | `set_standard_draw`; `frame_flag` and block ice → `draw_with_kind(its actor, gfx)` | K&R | – | – | – |
| C11 | `80800DB8` (dialog ended) | local speed, state, `kind_value` | 0x1284: speed 200, state 15, reset true, release pod, node 0x13 (0x2010). 0x1285: `kind_value` 5, then as 0x1284 with node 0x16. 0x1286: `play_one_shot(position, ROM)`, state 12, `start_fade_out`, timer 2. 0x12CE: release pod. Else `role_of_dialog(texts 1, 4)` **and** `role_of_dialog(texts 2, 3)` (both called, in order) → state 16; else texts 3 (3) → 16; else texts 4 (2) → 9 | – | – | – | – |
| C12 | `80800FA4` (the kids' first update) | block, components, `visible`, state | flags 0x372..0x374 all set (short-circuit order) and not ending → delete, return. `set_shadow_at_spawn(true)`; `props_of_id_and_selector(0x154, selector, block home, 1)`; ending or the saved flag → `set_draw_mode(1)`, position := home, yaw := home yaw, state 0x10, `sync_marker`, return; not 0x376 → `set_visible(false)`, `set_active(false)`, return; else state := default | K&R | the three cases | – | – |
| C13 | `80801138` (on remove) | – | C23 | – | – | – | – |
| C14 | `80801158` (the beam's particle ring) | timer, block angles | done := `step_timer`; `bone_position(3)` or the position; `delta`; `particles.add(8)`; height := scaled height; radius := scaled radius × 1.25; target := centre + half height up; two heights and the radius by `remap_cosine_eased(timer, 0, 2, …)`; `set_asset(asset)`; 4 × (90° apart): two `run_particle_script(point, target, 1, ROM)` (point: xz by angle 0 / 1, height + 10 × `sin_degrees(angle 2 / 3)`); angles 0, 1 := `normalize_degrees(∓ 380 × delta)`; angles 2, 3 += 100, 150 × delta; music 0x1C volume (done: 0, else −1) over 500; → done | – | – | – | – |
| C15 | `808014B0` (at home) | position, yaw, `marker_fixed` | position := home; yaw := home yaw; `marker_fixed` := true; `sync_marker`; `probe_floor`; `set_progress_flag(flag)` | – | – | – | – |
| C16 | `80801520` (climbing done) | timer, state | timer 2; `start_fade_in` [D: no argument, the register holds the actor]; reset true; `set_collision_scale(0.6)` [D bits]; state 0xD; C15 | – | – | – | – |
| C17 | `8080158C` (keep the player out) | – | size := `scaled_radius × collision_scale`; `visible` and not `prop_flag` → `bone_position(3)` → `push_main_player_out_of_sphere(point, size / 2, size)` | – | – | – | – |
| C18 | `80801628` (shadow) | the ice block's prop flag | `frame_flag` → ice actor (none when no marker); saved := `raise_prop_flag(ice, false)`; `place_shadow_at_bone(3, scale × 1.4)`; restore | K&R | ice or none | – | – |
| C19 | `808016D4` (beam-up states) | state, timer, local | 0x12 timer → 0x13; 0x13 stopped → 0x14, timer := **the kid's climb delay (ROM, by `k`)**; 0x14 timer → 0x15, climb speed 50, timer 4, sound timer 0.5; 0x15 done := timer; speed += 100 × delta; y += delta × speed; sound timer → `play_one_shot`; done → `send_to_marker(partner, DISMISS)`, delete | the delay is read through a text address offset by the actor id [D] (Q-5c2-5) | `k` 0..2 | – | – |
| C20 | `8080184C` | – | `approach_by_form(position, rules B, texts, count)` | – | – | – | the result |
| C21 | `80801884` (appear) | state, `visible`, timer | timer → state 3, `play_one_shot`, `set_visible(true)`, timer 2, `start_fade_in`, `set_target_class(0)`; ice → its `set_visible(false)`, `set_collidable(true)` | – | – | – | – |
| C22 | `8080193C` | block 1 | none → `acquire_expression(1, 0xB7)`, `set_look_limits(60, 15)` [D bits], `set_range(1000)` | `s32` without `return` [D] | – | – | – |
| C23 | `80801994` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C24 | `808019C8` | – | `visible` and expression → animation not one of five ids → `set_look_pause(1)`; `update_expression(None)` | K&R; `visible` read as a halfword bit [D] | – | – | – |
| C25 | `80801A50` (ice first update) | shadow mode | `ignore_hit_sources(0x44)`; shadow mode := 2 | K&R `int` | – | – | – |
| C26 | `80801A88` (ice update) | – | state 2 and `shake_if_drilled(10)` → `set_collidable(false)`, `explode(own, position − 100 up, 0)` | – | – | – | – |
| C27 | `80801B08` (ice draw) | – | `set_model_part(3, 1)`; `set_standard_draw` | `s32` without `return` | – | – | – |
| C28 | `80801B40` (ice message) | – | `SHOT`: `is_drilled_by(source)` → `set_active(true)`, `start_animation(2)`; `EXPLODED` → C29; all → 0 | – | – | – | – |
| C29 | `80801BC4` (ice exploded) | – | `set_exploder_section(reply actor, 3, 2)`; `send_to_marker(partner, FREED)`; `play_one_shot`; `target_yaw` word ≠ 0 → `set_progress_flag`; delete | K&R | – | – | – |

Exceptions: none to O6/O7. **O9**: none (no conversion, no division).
Random: none. The particle ring (C14) calls the renderer per frame in a
fixed order (8 scripts).

## 3. State

None in `Content` (no initialised data written).

## 4. Types

```rust
/// T1. Local block (R-local).
pub struct AlienKidLocal { pub unread_18: [u32; 3], pub walk_speed: f32 /* +0x24 */, pub sound_timer: f32 /* +0x28 */,
    pub unread_2c: [u32; 2], pub climb_speed: f32 /* +0x34 */ }
/// T2. Data block 0 (R-block).
pub struct AlienKidState { pub home: Vec3, pub home_yaw: f32 /* +0x10 */, pub unread_14: [u32; 2],
    pub ring: [f32; 4] /* +0x1C */, pub spell: Option<MarkerId> /* +0x2C */, pub ice: Option<MarkerId> /* +0x30 */ }
/// T3. ROM (`Content::npc.alien_kids_data`).
pub struct AlienKidsData { pub texts_1: [FormDialog; 4], pub texts_2: [FormDialog; 3], pub texts_3: [FormDialog; 3],
    pub climb_delays: [f32; 3], pub texts_4: [FormDialog; 2], pub rules_a: ApproachRules, pub rules_b: ApproachRules,
    pub freed_points: [Vec3; 2], pub framing: [f32; 4], pub sounds: AlienKidSounds, pub ring_script: ParticleScriptRef }
pub mod kid_states { /* HIDDEN 2, APPEARING 3, TRAPPED_1 4, THROWN 5, TRAPPED_2 6, SPELL 7, UNFREEZING 8,
    TRAPPED_3 9, HATCHED 0xB, FADING 0xC, CLIMBING 0xD, TALKING 0xE, WALKING 0xF, HOME 0x10,
    BEAM_WAIT 0x12, BEAM_RISE 0x13, BEAM_HOLD 0x14, BEAM_UP 0x15 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F4 | `chalienkids_entrypoint_0` .. `_3` | `kid_1_info`, `kid_2_info`, `kid_3_info`, `ice_block_info` (with `_entry`) | ported | C1 | fixed |
| F5 | `80800030` | `kid_1_first_update` | ported | C2 | fixed |
| F6 | `80800058` | `kid_1_update` | ported | C3 | fixed |
| F7 | `8080017C` | `kid_2_first_update` | ported | C4 | fixed |
| F8 | `808001D0` | `kid_2_update` | ported | C5 | fixed |
| F9 | `80800370` | `kid_2_draw` | ported | C6 | fixed |
| F10 | `80800408` | `kid_3_first_update` | ported | C7 | fixed |
| F11 | `80800454` | `kid_3_update` | ported | C8 | fixed |
| F12 | `80800648` | `on_message` (all three kids) | ported | C9 | fixed |
| F13 | `80800D58` | `draw` | ported | C10 | fixed |
| F14 | `80800DB8` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C11 | fixed |
| F15 | `80800FA4` | `first_update(world, actor, selector: i32, saved: GameFlag, state: AnimationIndex)` | ported | C12 | fixed |
| F16 | `80801138` | `on_remove` | ported | C13 | fixed |
| F17 | `80801158` | `update_beam_ring(world, actor, asset: i32) -> bool` | ported | C14 | preferred |
| F18 | `808014B0` | `place_at_home(world, actor, saved: GameFlag)` | ported | C15 | preferred |
| F19 | `80801520` | `finish_climb` | ported | C16 | preferred |
| F20 | `8080158C` | `keep_player_out` | ported | C17 | preferred |
| F21 | `80801628` | `place_shadow` | ported | C18 | preferred |
| F22 | `808016D4` | `update_beam_up` | ported | C19 | preferred |
| F23 | `8080184C` | `approach(world, actor, texts: &[FormDialog])` | ported | C20 | preferred |
| F24 | `80801884` | `appear` | ported | C21 | preferred |
| F25 | `8080193C` | `acquire_expression` | ported | C22 | preferred |
| F26 | `80801994` | `release_expression` | ported | C23 | preferred |
| F27 | `808019C8` | `update_expression` | ported | C24 | preferred |
| F28 | `80801A50` | `ice_first_update` | ported | C25 | fixed |
| F29 | `80801A88` | `ice_update` | ported | C26 | fixed |
| F30 | `80801B08` | `ice_draw` | ported | C27 | fixed |
| F31 | `80801B40` | `ice_on_message` | ported | C28 | fixed |
| F32 | `80801BC4` | `ice_exploded` | ported | C29 | preferred |

32 originals, 32 items. Bundle `AlienKidsWorld` over the dad's set plus
`PhysicsWorld` (`move_actor`), `PlayerWorld` (`throw_from`,
`slot_standing_on`, `main_player_interrupt_with_marker`,
`push_main_player_out_of_sphere`, control locks), `ExploderWorld`,
`ParticleWorld`, `MusicWorld`, `DllWorld` (drill checks).

## 6. The cut

One file `alien_family/kids.rs` (about 1,000 lines of C; F1 to F32). The
ice block stays here: it exists only for the kids (its message goes to
the kid's marker, its flag is the kid's).

## 7. Idioms

- The three updates keep their own `match` (the states differ per kid);
  the tails are the shared private functions C17 to C19 in the
  original's order.
- C11's two `role_of_dialog` calls run both before the test (the C's
  `||` is over two stored results): keep both calls (the talk kit's
  call has effects on the dialog record).
- `kid index` = `actor_id() - ALIEN_KIDS[0]` as `usize`; out of range
  panics (only the three kids reach C19).

## 8. Names

N1 actor ids and flags shared with `alien_family.md` N1, N2;
`KID_SAVED` (0x372..0x374), `KID_2_FREED` (0x6B4, the ice block's
flag), `KID_3_READY` (0x371). N2 the marker prop 0x154 and its
selectors 0x32..0x34 (`KID_PLACEMENTS`). N3 move steps `WALK` (5),
`WALK_HOME` (0x1005) as `MoveSteps` constants. N4 the player interrupt
0x53: one name in 4c's interrupt table, provisional `INTERRUPT_LIFT`
(P2-29). N5 messages: `FREED`, `ARRIVED`, `RESCUE_START`, `BEAM_UP` are
`alien_family::messages` constants (`alien_family.md` §0.4, P1-01).

## 9. For the specification and the adapter

- C9's `SHOT_END` default returns 2 (not 3 as the other kinds of this
  group): keep.
- C19: the climb delays are three floats at the end of the third kid's
  dialog record, read as `[actor id]` through an address in the text
  section; the adapter must give the floats, not the text words.
- C14: 8 particle scripts per frame; the specification records each
  `run_particle_script` call's arguments.

## 10. Considered and rejected

- Three kid modules: the kids share a message hook, a first update and
  three tails; one module with three thin update functions.
- Planning the climb delays as their own ROM table: they are the tail
  of a dialog record in the ROM; one struct with the record (T3).

## 11. Open questions

- **Q-5c2-5** (O9-like ROM read, for the coordinator): C19 reads a float
  table through `func_80800D68[actor id]`, a text address that lands on
  the last three floats of the third kid's dialog record. Planned as
  the field `climb_delays` indexed by `k`; (a) as planned (recommended);
  (b) a typed adapter row that reads by the computed address. Assumed
  (a).
  **Answered (2026-12-12, P2-07):** (a): the floats extracted from the
  address range the code reads, typed by their rows (`climb_delays`), with
  a module-doc note; the decomp's symbols are aliases only.

## 12. Checks

- [x] 32 functions, 32 rows' entries
- [x] no stop points; the bits passed as integers named [D]
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/alien_family.rs`, module `kids`); `cargo check` passes
