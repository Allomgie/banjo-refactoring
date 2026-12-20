# Plan: `actors::npc::boggy_kids::{common, boy, girl, at_home}` (from `ch/boggy/kids.c`, `boy.c`, `girl.c`, `kidshome.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-2, unit 4 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0. Groggy (`fatboy.c`) is `groggy.md`; he
uses this unit's `common`.

## 0. The family (5-0 N-12)

Boggy's three lost kids in Witchyworld — the boy (actor id 0x140), the
girl (0x141) and Groggy (0x142) — are copies that differ over
`boggy_kids::common`. Compared function by function:

| Shared shape | boy | girl | groggy | kids at home | Planned in `common` | Kind |
|---|---|---|---|---|---|---|
| which hiding spot is this one | – | – | – | – | `is_chosen_spot` (`chboggykids_entrypoint_0`) | ported (the mapped function) |
| the home path from prop 0x3A1 into block +0, +6 | `8080082C` | `8080093C` | – | – | `find_home_path` | exact copies: merged |
| release the expression | `80800AD0` | `80800B28` | `80800FAC` | – | `release_expression` | exact copies: merged |
| acquire the expression (model 0x3B, 0x3C, 0x3D) | `80800A64` | `80800ABC` | `80800F40` | – | `acquire_expression(model)` | one shape (5-0 §6, shape 8e1f6f98): merged, R-param |
| the player is in form 0x201 and holds an item | – | `80800B5C` | `80800FE0` | – | `can_give(item)` | exact copies: merged |
| the walk sounds of animation 0x246 | – | – | `80800E80` | `80800300` | `play_walk_sounds(sounds)` | same code over ROM rows: merged, R-param |
| the thanks (0x1099 when all three are back, else 0x1098) and the "thanking" bit | `808009F4` (voice 0x3B, bit 0x20) | `80800A4C` (0x3C, bit 0x40) | – | – | `thank(voice, bit)` | one shape: merged, R-param |
| the path home (alternative update) | `8080086C` (plus a sound first; bit 0x20) | `8080097C` (bit 0x40) | – | – | `follow_home_path(thanking)` | girl = the shape; boy = his sound + the shape: split |
| the update's states 5 (walk to the home point) and 6 (walk home, then start the path) | inside `808000B8` | inside `808000A8` | inside `808000AC` | – | `step_to_home_point`, `step_home` (pub(crate)) | statement-identical blocks of three updates: private helpers (no original of their own) |
| the wandering states 1 to 4 | inside `808000B8` | inside `808000A8` | – | – | `step_wander(rules, texts, gate)` | identical but for the dialog records and the boy's extra flag gate: private helper, R-param |

Every merged original keeps a thin wrapper in its own module with its
alias (5c-5's form; the specification has one entry per original).

## 1. Summary

`common` (1 mapped function plus the shared helpers above), the boy
(12), the girl (12) and the three kids at home in Boggy's igloo (0x41D,
0x3E4, 0x34E; 10). The boy and the girl wander a route at one of three
hiding spots, are found (the boy by an egg shot, the girl by bringing
her the item she wants), report home to Mrs Boggy and leave on a path.
35 functions.

## 2. Contract (ids C)

The boy's and the girl's data block 0 is `KidWalkState` (T1): the home
point (shorts), the path, the route state, the route node, a flag byte,
then the boy's stun effect and sound timer or the girl's item exchange.
Their local block's word 3 is the walking speed (the paths' and the
move steps' read). States per kind as T3.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chboggykids_entrypoint_0` | progress counters 0x59D, 0x59F, 0x5A1 (2 bits each) | counter 0x59D = 0 → for each kid: `set_progress_counter(c, next_int_in(0, 3) + 1, 2)` (**three draws**); spot := `placement_value()` − 0x32; kid := the marker's `kind_id()` (its word at +0x24 bits 31..22; 4a's neutral marker accessor, P1-17) − 0x192; → counter of kid = spot + 1 | the kid index from the marker's `kind_id()` (Q-5c2-8) | kid 0..2 (the three walkers) | – | – |
| C2 | `chboggyboy_entrypoint_0`, `chboggygirl_entrypoint_0`, `chboggykidshome_entrypoint_0` .. `_2` | – | – | the descriptors | – | registry rows | – |
| C3 | `8080000C_chboggyboy` (first update) | block, local speed | C1 false → delete, return; speed 300; flag 0xB8 clear → `set_collidable(false)`, else `following` := true; `route_at_position`; `start_route(route, position)`; node 0; C9 | K&R | – | – | – |
| C4 | `808000B8_chboggyboy` (update) | block, timer, target yaw | done := `step_timer_or_expire`; expression → `update_expression(None)`; **1** `approach_by_form(rules, texts, 3)` none and flag 0xB8 and done → `set_target_yaw(yaw + next_float_in(90, 270))`, state 3, node 0; **4** `turn_towards_and_animate(10, −1)`; **3** `turn_yaw(0.2, 60, 180)`; `facing_target(15)` → timer := `next_float_in(8, 12)`, state 2; approach; **2** `play_footsteps(0)`; approach none → `pick_route_node(route, node, 7, 0.7, 8, 12)`; `route_due` → `aim_route(route, yaw, target yaw, 200, 0x4000)`, node := the route's next; `turn_yaw(0.2, 30, 180)`; `move_actor(0x1305)` & `ROUTE_BLOCKED` → target yaw + 180, state 3, node 0; else done → state 1, timer := `next_float_in(4, 6)`; **5** C-W5; **6** C-W6; **14** `update_stun_fx(−1, block fx)`; stopped → `stop_stun_fx`, state 4. Tail: `following` and animation 0x243 → `count_down_repeating(sound timer, 3)` → `play_one_shot`; else `found` → (…, 2.5) → the other sound; `deflect_cylinder(position, 100, 50, 10)` | `int` without type (K&R default) | states listed | – | – |
| C-W5 | state 5 (boy, girl, groggy) | target yaw | home := `short_to_float(block home)`; `face_point_damped(home, 0.2, 30, 180)` < 40 → state 6 | the distance returned (4a g1 F41 returns it, P2-28, Q-5c2-7) | – | – | – |
| C-W6 | state 6 (boy, girl, groggy) | target yaw | home; target yaw := `yaw_towards(home)`; `turn_yaw(0.2, 30, 180)`; `move_actor(0x1005)`; `is_point_in_circle_xz(position, 100, home)` → `start_path(block path, local speed, 1)`, `set_snap_to_floor`, state 7 | – | – | – | – |
| C5 | `80800570_chboggyboy` (message) | – | `DIALOG_ENDED` → C6. `SHOT` → C8. `ACTIVATED` → `reset_route`. `RESOURCES_ACQUIRED` → C11(0x3B). `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)` [D bits]. `ITEM_RECEIVED` → `play_one_shot`, `play_delayed_sound(1.0, 0x525, 1.05, 22000, position, 200, 3000)` (4b g4 cutscene). `DIALOG_CHOICE` → 3 − `count_set_flags(0x8C, 3)`. `RESOURCES_RELEASED` → C12. Others 0; handled 1 | – | – | – | – |
| C6 | `808006C4_chboggyboy` (dialog ended) | flags, state | 0x108A → set 0x8C, `send_to_actor_id(MRS_BOGGY, KID_HOME, 0)`, state 5, reset true, C10. 0x1098, 0x1099 → `thanking` := false. Else `role_of_dialog(texts, 3)`: 1 → `set_collidable(true)`, `following` := true, then as 2; 2 → target yaw + 180, state 3, node 0; others → state 1 | – | – | – | – |
| C7 | `808007F4_chboggyboy` (on remove) | – | `stop_stun_fx(block fx)`; C12 | K&R `s32` | – | – | – |
| C8 | `80800978_chboggyboy` (found) | flags | `say(0x108A, 0xE, position, 0x3B)`; state 14; `set_collidable(false)`; `found` := true; `following` := false | – | – | – | – |
| C9 | `8080082C_chboggyboy`, `8080093C_chboggygirl` → `common::find_home_path` | block | block path := `find_path_at_node_prop(0x3A1, point)`; block home := `float_to_short(point)` | K&R; the point's buffer is the stack padding [D] | – | – | – |
| C10 | `808009F4_chboggyboy`, `80800A4C_chboggygirl` → `common::thank(voice, bit)` | flags | `say(count = 3 ? 0x1099 : 0x1098, 0xF, position, voice)`; the bit set | – | – | – | – |
| C11 | `80800A64_chboggyboy`, `80800ABC_chboggygirl` (and groggy's) → `common::acquire_expression(model)` | block 1 | none → `acquire_expression(1, model)`, `set_look_limits(60, 20)` [D bits], `set_range(1000)` | `s32` without `return` | – | – | – |
| C12 | `80800AD0_chboggyboy`, `80800B28_chboggygirl` (and groggy's) → `common::release_expression` | block 1 | present → `release_expression(1)` | K&R | – | – | – |
| C13 | `8080086C_chboggyboy` (alternative update) | flags | `found` → `count_down_repeating(sound timer, 1.6)` → `play_one_shot`; then C15 with `thanking` (bit 0x20) | – | – | – | – |
| C14 | `8080097C_chboggygirl` (alternative update) | – | C15 with `thanking` (bit 0x40) | – | – | – | – |
| C15 | `common::follow_home_path(thanking)` | state, `visible` | state 0x10: not thanking → delete. Else `follow_path`, `deflect_cylinder(100, 50, 10)` [D bits in the girl], `play_footsteps(0)`; `at_path_end` → thanking: state 0x10, `set_visible(false)`; else delete | – | – | – | – |
| C16 | `8080000C_chboggygirl` (first update) | block, speed | C1 false → delete; else speed 240, `route_at_position`, `start_route`, `item_exchange_set(block exchange, 0x3CB, 400, 1)`, node 0, C9 | K&R | – | – | – |
| C17 | `808000A8_chboggygirl` (update) | `kind_behaviour_bit` | flag 0xB9 and C21(0x3CB) and not `player_within(position, 800)` → behaviour bit 30 := false. Then as C4 states 1 (without the flag gate), 4, 3, 2, 5, 6; **15** `item_exchange_step(block exchange)` → `say(0x1090, 0xE, position, 0x3B)`, state 4. Tail `deflect_cylinder(100, 50, 10)` [D bits] | – | – | – | – |
| C18 | `80800508_chboggygirl` (message) | behaviour bit | `DIALOG_ENDED` → C19. `ACTIVATED` → `reset_route`, behaviour bit 30 := flag 0xB9. `RESOURCES_ACQUIRED` → C11(0x3C). `DIALOG_CAMERA`. `RESOLVE_DIALOG` low half 1: flag 0xB9 → (C21 ? 0x108E : 0x108C), else 0x108C; 2: C21 ? 0x108E : 0x108C; others → 1. `ITEM_RECEIVED`, `DIALOG_CHOICE`, `RESOURCES_RELEASED` as C5. Others 0 | K&R | – | – | – |
| C19 | `80800708_chboggygirl` (dialog ended) | state, flags | 0x1090 → state 5, reset true, set 0x8D, C10, `send_to_actor_id(MRS_BOGGY, KID_HOME, 0)`. 0x108F → turn around (target yaw + 180, state 3, node 0). 0x108E → `say(0x108B, 0x4E, position, 0x3C)`. 0x108B → answer > 0: state 0xF, `item_exchange_start`; else `say(0x108F, 0xE, …, 0x3C)`. 0x1098, 0x1099 → thanking := false. Else role 1 → set 0xB9; C21 → `say(0x108E, …)`, return; else `set_dialog_camera_shot(100, 0)`, 4b g4 F103 (clear the choices); then as 2 (turn around); others → state 1 | – | – | – | – |
| C20 | `8080091C_chboggygirl` (on remove) | – | C12 | – | – | – | – |
| C21 | `80800B5C_chboggygirl` (and groggy's) → `common::can_give(item)` | – | `has_transformation_in(main, 0x201)` false → false; → `item_count(main, item)` > 0 | – | – | – | – |
| C22 | `80800024_chboggykidshome` (first update) | – | flag 0x1CD clear and not ending → delete (its result unused) | K&R `int` | – | – | – |
| C23 | `80800068_chboggykidshome` (update) | – | state 1 → C26; `deflect_cylinder(100, 50, 0xA)` [D bits]; `update_expression(expression(), own, None)` (no check, as Mrs Boggy at home's C23); C28 | – | – | – | – |
| C24 | `808000DC_chboggykidshome` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C25 | `808000FC_chboggykidshome` (message) | – | `DIALOG_ENDED` → `play_animation(1)`; `ACTIVATED` → `acquire_expression(1, C27 as i16)`, limits 60/20, range 1000; `DIALOG_CAMERA` → by actor id the kid's framing (no match: nothing); → 1; others 0 | – | the three ids | – | – |
| C26 | `80800214_chboggykidshome` | – | by actor id: `approach_by_form(position, the kid's rules, texts, 5 / 4 / 3)` | K&R | the three ids; others nothing | – | – |
| C27 | `808002C0_chboggykidshome` | – | `actor_id()` 0x41D → 0x3B; 0x3E4 → 0x3C; else 0x3D | K&R; the id read from the word at +0x6C [D] | – | – | – |
| C28 | `80800300_chboggykidshome` (and groggy's `80800E80`) → `common::play_walk_sounds(sounds)` | – | animation 0x246: `has_passed(0)` → `set_default_sound(sounds.voices[next_int_in(0, 5)])` (**one draw**), `play_one_shot`; `has_passed(0.5)` → `play_one_shot`; `first_passed(times)` → `play_one_shot` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C1 (three
`next_int_in` once per save), C4 and C17 (`next_float_in` in states 1, 3,
2), C28 (one `next_int_in`).

## 3. State

None in `Content`. The hiding spots are progress counters (C1).

## 4. Types

```rust
// common.rs
/// T1. The walkers' data block 0 (boy, girl; groggy's differs: groggy.md T1).
pub struct KidWalkState {
    pub home: ShortVec3,          // +0x00
    pub path: i16,                // +0x06
    pub route: RouteState,        // +0x08 (g5a4; 12 bytes, the next node at +0x0E)
    pub node: i16,                // +0x14
    pub flags: KidFlags,          // +0x16: 0x80 found, 0x40 following / the girl's thanking, 0x20 the boy's thanking
    pub tail: [u32; 4],           // +0x18: the boy's `StunFx` and sound timer (+0x20), the girl's `ItemExchange`
}
pub struct KidFlags(pub u8);
/// T2. ROM.
pub struct BoggyKidsData { pub boy_texts: [FormDialog; 3], pub boy_rules: ApproachRules, pub girl_texts: [FormDialog; 3],
    pub girl_rules: ApproachRules, pub framings: [[f32; 4]; 5], pub home_rules: [ApproachRules; 3],
    pub home_texts: (/* 5, 4, 3 records */), pub walk_sounds: KidWalkSounds, pub sounds: BoggyKidSounds }
pub struct KidWalkSounds { pub voices: [u16; 5], pub times: [f32; 3], pub rows: [SoundDesc; 3] }
/// T3. States (boy and girl; groggy adds his own).
pub mod kid_states { /* IDLE 1, WANDER 2, TURN 3, FACE_PLAYER 4, TO_HOME_POINT 5, WALK_HOME 6, ON_PATH 7,
    STUNNED 14, GIVING 15, GONE 0x10 */ }
pub mod ids { /* BOY 0x140, GIRL 0x141, GROGGY 0x142, AT_HOME 0x41D, 0x3E4, 0x34E */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chboggykids_entrypoint_0` | `common::is_chosen_spot` | ported | C1 | fixed |
| F2 | `chboggyboy_entrypoint_0` | `boy::boy_info` | ported | C2 | fixed |
| F3 | `8080000C_chboggyboy` | `boy::first_update` | ported | C3 | fixed |
| F4 | `808000B8_chboggyboy` | `boy::update` (states via `common::step_wander`, `step_to_home_point`, `step_home`) | ported | C4 | fixed |
| F5 | `80800570_chboggyboy` | `boy::on_message` | ported | C5 | fixed |
| F6 | `808006C4_chboggyboy` | `boy::dialog_ended` | ported | C6 | fixed |
| F7 | `808007F4_chboggyboy` | `boy::on_remove` | ported | C7 | fixed |
| F8 | `8080082C_chboggyboy` | `boy::find_home_path` → `common::find_home_path` | merged | C9 | fixed |
| F9 | `8080086C_chboggyboy` | `boy::alternative_update` (sound, then `common::follow_home_path`) | split | C13 | fixed |
| F10 | `80800978_chboggyboy` | `boy::found` | ported | C8 | preferred |
| F11 | `808009F4_chboggyboy` | `boy::thank` → `common::thank(0x3B, BOY_THANKING)` | merged | C10 | fixed |
| F12 | `80800A64_chboggyboy` | `boy::acquire_expression` → `common::acquire_expression(0x3B)` | merged | C11 | fixed |
| F13 | `80800AD0_chboggyboy` | `boy::release_expression` → common | merged | C12 | fixed |
| F14 | `chboggygirl_entrypoint_0` | `girl::girl_info` | ported | C2 | fixed |
| F15 | `8080000C_chboggygirl` | `girl::first_update` | ported | C16 | fixed |
| F16 | `808000A8_chboggygirl` | `girl::update` | ported | C17 | fixed |
| F17 | `80800508_chboggygirl` | `girl::on_message` | ported | C18 | fixed |
| F18 | `80800708_chboggygirl` | `girl::dialog_ended` | ported | C19 | fixed |
| F19 | `8080091C_chboggygirl` | `girl::on_remove` | ported | C20 | fixed |
| F20 | `8080093C_chboggygirl` | `girl::find_home_path` → common | merged | C9 | fixed |
| F21 | `8080097C_chboggygirl` | `girl::alternative_update` → `common::follow_home_path` | merged | C14 | fixed |
| F22 | `80800A4C_chboggygirl` | `girl::thank` → `common::thank(0x3C, GIRL_THANKING)` | merged | C10 | fixed |
| F23 | `80800ABC_chboggygirl` | `girl::acquire_expression` → common (0x3C) | merged | C11 | fixed |
| F24 | `80800B28_chboggygirl` | `girl::release_expression` → common | merged | C12 | fixed |
| F25 | `80800B5C_chboggygirl` | `girl::can_give` → `common::can_give` | merged | C21 | fixed |
| F26..F28 | `chboggykidshome_entrypoint_0` .. `_2` | `at_home::{first,second,third}_kid_info` | ported | C2 | fixed |
| F29 | `80800024_chboggykidshome` | `at_home::first_update` | ported | C22 | fixed |
| F30 | `80800068_chboggykidshome` | `at_home::update` | ported | C23 | fixed |
| F31 | `808000DC_chboggykidshome` | `at_home::on_remove` | ported | C24 | fixed |
| F32 | `808000FC_chboggykidshome` | `at_home::on_message` | ported | C25 | fixed |
| F33 | `80800214_chboggykidshome` | `at_home::approach` | ported | C26 | preferred |
| F34 | `808002C0_chboggykidshome` | `at_home::expression_model -> i32` | ported | C27 | preferred |
| F35 | `80800300_chboggykidshome` | `at_home::play_walk_sounds` → `common::play_walk_sounds` | merged | C28 | fixed |

35 originals. `common` holds F1 and the shared items of §0 (no original
of their own besides F1; their aliases are on the wrappers).

## 6. The cut

`boggy_kids/common.rs`, `boy.rs`, `girl.rs`, `at_home.rs`; `groggy.rs`
is the next unit. `boggy_kids/mod.rs` holds `ids` and `BoggyKidsData`.

## 7. Idioms

- `step_wander(world, actor, rules, texts, gate: Option<GameFlag>)`:
  the boy passes his flag gate (0xB8), the girl none; the call order
  inside is the original's (the timer step and the expression stay in
  the updates).
- The flag byte as `KidFlags` with named bits per kind (`FOUND` 0x80,
  `FOLLOWING` 0x40, `BOY_THANKING` 0x20, `GIRL_THANKING` 0x40).

## 8. Names

N1 flags: `BOY_FOUND` (0xB8), `GIRL_FOUND` (0xB9), `GROGGY_FOUND` (0xBA),
the kids home 0x8C..0x8E (`KID_HOME_FLAGS`), `MRS_BOGGY_DONE` (0x1CD);
counters `HIDING_SPOTS` (0x59D, 0x59F, 0x5A1). N2 items: the girl's
0x3CB, Groggy's 0x3CA. N3 forms: `0x201`, `0x200` as
`TransformationMask` constants (4c's names). N4 the home path prop 0x3A1.
N5 messages: `KID_HOME` (0x23) and Groggy's `ARRIVED` (0x31) are
constants of `boggy_kids::messages` (P1-01; `alien_family.md` §0.4).

## 9. For the specification and the adapter

- C1: the three draws happen once per save (the counter guards); the
  specification fixes the RNG state.
- Merged functions: one entry per original; the boy's alternative
  update records his sound before the shared tail.
- C27, C25: actor ids outside the three give model 0x3D and no framing.

## 10. Considered and rejected

- One `update` for boy and girl over a kind table: their states 14 and
  15 and the girl's leading test differ; the shared part is the helper.
- Merging the kids at home's inline expression set-up into
  `common::acquire_expression`: it has no "already present" test.

## 11. Open questions

- **Q-5c2-8** (R-bit, 4a g2): C1 reads the kid index from the placement
  marker's word at +0x24, bits 31..22 (the marker's kind id, here
  0x192..0x194). (a) a marker view `kind_id()` (recommended; owner 4a
  g2 markers); (b) local bit arithmetic over a raw word. Assumed (a).
  **Answered (2026-12-12, P1-17):** (a): the marker's neutral accessor
  `kind_id()` (bits 31..22 of +0x24) in 4a's flag table, the one 5d-2 D9
  asks for too (wave-4 change: part A's work item).
- Q-5c2-7 (second part): `face_point_damped` returns the distance in
  the C (4a g1 F41 has no result).
  **Answered (2026-12-12, P2-28):** as planned: the callers read the
  distance, so 4a g1's F41 returns it (wave-4 change: part A's work item).

## 12. Checks

- [x] 35 functions, 35 entries
- [x] random draws named (C1, C4, C17, C28)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/boggy_kids.rs`); `cargo check` passes
