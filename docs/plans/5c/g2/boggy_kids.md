# Plan: `actors::npc::boggy_kids::{common, boy, girl, at_home}` (from `ch/boggy/kids.c`, `ch/boggy/boy.c`, `ch/boggy/girl.c`, `ch/boggy/kidshome.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 35 of 35). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `keep_out_of_sphere`, `count_progress_flags`, `ItemExchange::init`/`update` (were `item_exchange_set`/`_step`), `play_positional_sound_later` (was `play_delayed_sound`), `set_dialog_camera` (was `set_dialog_camera_shot`), `start_dialog` (was `say`), `talk_latched` (behaviour bit 30), `MarkerPacked::kind()` (D12, on main), `DIALOG_AIM_YOURSELF`; the route calls are main's `kit::route` items (§2.1). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). The boy's and the girl's local blocks are main's `Motion` (`move_actor`); `impl KindState for Motion` is not on main (D14). C-W5's `face_point_damped` returns nothing on main (D15: the first lander adds the distance, Q-5c2-7 answered). `boggy_kids/mod.rs` declares modules only: `common` holds `BoggyKidsData` and `messages` (§6). Groggy's merged walk-sound function is named in C28 (`func_80800E80_chboggyfatboy`: ported by `groggy.md`, the tool lists it as another TU's).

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
| C1 | `chboggykids_entrypoint_0` | progress counters 0x59D, 0x59F, 0x5A1 (2 bits each) | counter 0x59D = 0 → for each kid: `set_progress_counter(c, next_int_in(0, 3) + 1, 2)` (**three draws**); spot := `placement_value()` − 0x32; kid := the marker's `MarkerPacked::kind()` (its word at +0x24 bits 31..22; 4a's neutral marker accessor, P1-17) − 0x192; → counter of kid = spot + 1 | the kid index from the marker's `MarkerPacked::kind()` (Q-5c2-8) | kid 0..2 (the three walkers) | – | – |
| C2 | `chboggyboy_entrypoint_0`, `chboggygirl_entrypoint_0`, `chboggykidshome_entrypoint_0`, `chboggykidshome_entrypoint_1`, `chboggykidshome_entrypoint_2` | – | – | the descriptors | – | registry rows | – |
| C3 | `func_8080000C_chboggyboy` (first update) | block, local speed | C1 false → delete, return; speed 300; flag 0xB8 clear → `set_collidable(false)`, else `following` := true; `route_at_position`; `start_route(route, position)`; node 0; C9 | K&R | – | – | – |
| C4 | `func_808000B8_chboggyboy` (update) | block, timer, target yaw | done := `step_timer_or_expire`; expression → `update_expression(None)`; **1** `approach_by_form(rules, texts, 3)` none and flag 0xB8 and done → `set_target_yaw(yaw + next_float_in(90, 270))`, state 3, node 0; **4** `turn_towards_and_animate(10, −1)`; **3** `turn_yaw(0.2, 60, 180)`; `facing_target(15)` → timer := `next_float_in(8, 12)`, state 2; approach; **2** `play_footsteps(0)`; approach none → `pick_route_node(route, node, 7, 0.7, 8, 12)`; `route_due` → `aim_route(route, yaw, target yaw, 200, 0x4000)`, node := the route's next; `turn_yaw(0.2, 30, 180)`; `move_actor(0x1305)` & `ROUTE_BLOCKED` → target yaw + 180, state 3, node 0; else done → state 1, timer := `next_float_in(4, 6)`; **5** C-W5; **6** C-W6; **14** `update_stun_fx(−1, block fx)`; stopped → `stop_stun_fx`, state 4. Tail: `following` and animation 0x243 → `count_down_repeating(sound timer, 3)` → `play_one_shot`; else `found` → (…, 2.5) → the other sound; `keep_out_of_sphere(position, 100, 50, 10)` | `int` without type (K&R default) | states listed | – | – |
| C-W5 | state 5 (boy, girl, groggy) | target yaw | home := `short_to_float(block home)`; `face_point_damped(home, 0.2, 30, 180)` < 40 → state 6 | the distance returned (4a g1 F41 returns it, P2-28, Q-5c2-7) | – | – | – |
| C-W6 | state 6 (boy, girl, groggy) | target yaw | home; target yaw := `yaw_towards(home)`; `turn_yaw(0.2, 30, 180)`; `move_actor(0x1005)`; `is_point_in_circle_xz(position, 100, home)` → `start_path(block path, local speed, 1)`, `set_snap_to_floor`, state 7 | – | – | – | – |
| C5 | `func_80800570_chboggyboy` (message) | – | `DIALOG_ENDED` → C6. `SHOT` → C8. `ACTIVATED` → `reset_route`. `RESOURCES_ACQUIRED` → C11(0x3B). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)` [D bits]. `ITEM_RECEIVED` → `play_one_shot`, `play_positional_sound_later(1.0, 0x525, 1.05, 22000, position, 200, 3000)` (4b g4 cutscene). `DIALOG_CHOICE` → 3 − `count_progress_flags(0x8C, 3)`. `RESOURCES_RELEASED` → C12. Others 0; handled 1 | – | – | – | – |
| C6 | `func_808006C4_chboggyboy` (dialog ended) | flags, state | 0x108A → set 0x8C, `send_to_actor_id(MRS_BOGGY, KID_HOME, 0)`, state 5, reset true, C10. 0x1098, 0x1099 → `thanking` := false. Else `role_of_dialog(texts, 3)`: 1 → `set_collidable(true)`, `following` := true, then as 2; 2 → target yaw + 180, state 3, node 0; others → state 1 | – | – | – | – |
| C7 | `func_808007F4_chboggyboy` (on remove) | – | `stop_stun_fx(block fx)`; C12 | K&R `s32` | – | – | – |
| C8 | `func_80800978_chboggyboy` (found) | flags | `start_dialog(0x108A, 0xE, position, 0x3B)`; state 14; `set_collidable(false)`; `found` := true; `following` := false | – | – | – | – |
| C9 | `func_8080082C_chboggyboy`, `func_8080093C_chboggygirl` → `common::find_home_path` | block | block path := `find_path_at_node_prop(0x3A1, point)`; block home := `float_to_short(point)` | K&R; the point's buffer is the stack padding [D] | – | – | – |
| C10 | `func_808009F4_chboggyboy`, `func_80800A4C_chboggygirl` → `common::thank(voice, bit)` | flags | `start_dialog(count = 3 ? 0x1099 : 0x1098, 0xF, position, voice)`; the bit set | – | – | – | – |
| C11 | `func_80800A64_chboggyboy`, `func_80800ABC_chboggygirl` (and groggy's) → `common::acquire_expression(model)` | block 1 | none → `acquire_expression(1, model)`, `set_look_limits(60, 20)` [D bits], `set_range(1000)` | `s32` without `return` | – | – | – |
| C12 | `func_80800AD0_chboggyboy`, `func_80800B28_chboggygirl` (and groggy's) → `common::release_expression` | block 1 | present → `release_expression(1)` | K&R | – | – | – |
| C13 | `func_8080086C_chboggyboy` (alternative update) | flags | `found` → `count_down_repeating(sound timer, 1.6)` → `play_one_shot`; then C15 with `thanking` (bit 0x20) | – | – | – | – |
| C14 | `func_8080097C_chboggygirl` (alternative update) | – | C15 with `thanking` (bit 0x40) | – | – | – | – |
| C15 | `common::follow_home_path(thanking)` | state, `visible` | state 0x10: not thanking → delete. Else `follow_path`, `keep_out_of_sphere(100, 50, 10)` [D bits in the girl], `play_footsteps(0)`; `at_path_end` → thanking: state 0x10, `set_visible(false)`; else delete | – | – | – | – |
| C16 | `func_8080000C_chboggygirl` (first update) | block, speed | C1 false → delete; else speed 240, `route_at_position`, `start_route`, `ItemExchange::init(block exchange, 0x3CB, 400, 1)`, node 0, C9 | K&R | – | – | – |
| C17 | `func_808000A8_chboggygirl` (update) | `talk_latched` | flag 0xB9 and C21(0x3CB) and not `player_within(position, 800)` → behaviour bit 30 := false. Then as C4 states 1 (without the flag gate), 4, 3, 2, 5, 6; **15** `ItemExchange::update(block exchange)` → `start_dialog(0x1090, 0xE, position, 0x3B)`, state 4. Tail `keep_out_of_sphere(100, 50, 10)` [D bits] | – | – | – | – |
| C18 | `func_80800508_chboggygirl` (message) | behaviour bit | `DIALOG_ENDED` → C19. `ACTIVATED` → `reset_route`, behaviour bit 30 := flag 0xB9. `RESOURCES_ACQUIRED` → C11(0x3C). `DIALOG_AIM_YOURSELF`. `RESOLVE_DIALOG` low half 1: flag 0xB9 → (C21 ? 0x108E : 0x108C), else 0x108C; 2: C21 ? 0x108E : 0x108C; others → 1. `ITEM_RECEIVED`, `DIALOG_CHOICE`, `RESOURCES_RELEASED` as C5. Others 0 | K&R | – | – | – |
| C19 | `func_80800708_chboggygirl` (dialog ended) | state, flags | 0x1090 → state 5, reset true, set 0x8D, C10, `send_to_actor_id(MRS_BOGGY, KID_HOME, 0)`. 0x108F → turn around (target yaw + 180, state 3, node 0). 0x108E → `start_dialog(0x108B, 0x4E, position, 0x3C)`. 0x108B → answer > 0: state 0xF, `item_exchange_start`; else `start_dialog(0x108F, 0xE, …, 0x3C)`. 0x1098, 0x1099 → thanking := false. Else role 1 → set 0xB9; C21 → `start_dialog(0x108E, …)`, return; else `set_dialog_camera(100, 0)`, 4b g4 F103 (clear the choices); then as 2 (turn around); others → state 1 | – | – | – | – |
| C20 | `func_8080091C_chboggygirl` (on remove) | – | C12 | – | – | – | – |
| C21 | `func_80800B5C_chboggygirl` (and groggy's) → `common::can_give(item)` | – | `has_transformation_in(main, 0x201)` false → false; → `item_count(main, item)` > 0 | – | – | – | – |
| C22 | `func_80800024_chboggykidshome` (first update) | – | flag 0x1CD clear and not ending → delete (its result unused) | K&R `int` | – | – | – |
| C23 | `func_80800068_chboggykidshome` (update) | – | state 1 → C26; `keep_out_of_sphere(100, 50, 0xA)` [D bits]; `update_expression(expression(), own, None)` (no check, as Mrs Boggy at home's C23); C28 | – | – | – | – |
| C24 | `func_808000DC_chboggykidshome` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C25 | `func_808000FC_chboggykidshome` (message) | – | `DIALOG_ENDED` → `play_animation(1)`; `ACTIVATED` → `acquire_expression(1, C27 as i16)`, limits 60/20, range 1000; `DIALOG_AIM_YOURSELF` → by actor id the kid's framing (no match: nothing); → 1; others 0 | – | the three ids | – | – |
| C26 | `func_80800214_chboggykidshome` | – | by actor id: `approach_by_form(position, the kid's rules, texts, 5 / 4 / 3)` | K&R | the three ids; others nothing | – | – |
| C27 | `func_808002C0_chboggykidshome` | – | `actor_id()` 0x41D → 0x3B; 0x3E4 → 0x3C; else 0x3D | K&R; the id read from the word at +0x6C [D] | – | – | – |
| C28 | `func_80800300_chboggykidshome` (and groggy's `func_80800E80_chboggyfatboy`) → `common::play_walk_sounds(sounds)` | – | animation 0x246: `has_passed(0)` → `set_default_sound(sounds.voices[next_int_in(0, 5)])` (**one draw**), `play_one_shot`; `has_passed(0.5)` → `play_one_shot`; `first_passed(times)` → `play_one_shot` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C1 (three
`next_int_in` once per save), C4 and C17 (`next_float_in` in states 1, 3,
2), C28 (one `next_int_in`).


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F0064` | `bt_core::math::geometry::is_point_in_circle_xz` | no world | direct |
| `func_800EE940` | `bt_core::math::vec3::float_to_short` | no world | direct |
| `func_800EE88C` | `bt_core::math::vec3::short_to_float` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `_subaddieitem_entrypoint_0` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::init` | method of `ItemExchange` | direct (a method of the `ItemExchange` the kind's block holds; no world) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A590` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `func_8010CAC0` | `bt_game_core::actors::framework::player_sense::PlayerSense::player_within` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_801028C4` | `bt_game_core::actors::framework::rotation::Actor::face_point_damped` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102CF4` | `bt_game_core::actors::framework::rotation::Actor::facing_target` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102924` | `bt_game_core::actors::framework::rotation::Actor::set_target_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102BF8` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102D78` | `bt_game_core::actors::framework::rotation::yaw_towards` | no world | direct (a pure function of the `Actor`) |
| `_glsplinefind_entrypoint_0` | `PathFindWorld::find_path_at_node_prop` | PathFindWorld (world trait) | services: `find_path_at_node_prop` (the port item's name) |
| `func_800C4B7C` | `bt_audio::sfx::SoundSources::set_default_sound` | method of `SoundSources` | services: `SoundWorld::set_default_sound(&mut self, sound: u32)` |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` | no world | services: `play_footsteps(&mut self, actor: ActorIndex)` (the name of 5d's `LunchServices`; `bt_audio::sfx::footsteps::play_footsteps` over the actor's footstep data) |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in` (the port item's name) |
| `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | method of `Rng` | services: `next_int_in` (the port item's name) |
| `func_800D9154` | `bt_core::time::FrameTime::count_down_repeating` | method of `FrameTime` | services: `count_down_repeating` (the port item's name) |
| `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | method of `FrameTime` | services: `step_timer_or_expire` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_20` | `bt_game_core::actors::framework::expression::Actor::expression` | method of `Actor` | services `has_expression(&mut self, actor: ActorIndex) -> bool` (D-W5-52: the block is the handle table's) |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiefx_entrypoint_1` | `bt_game_core::actors::framework::kit::audio::stop_stun_fx` | `ActorWorld + SoundWorld` | services: `stop_stun_fx` (the port item's name) |
| `_subaddieitem_entrypoint_2` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::begin` | method of `ItemExchange` | services: `item_exchange_begin(&mut self, exchange: &mut ItemExchange)` (bound `PlayerWorld`) |
| `_subaddieitem_entrypoint_3` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::update` | method of `ItemExchange` | services: `item_exchange_update(&mut self, exchange: &mut ItemExchange, receiver: ActorIndex, hand_over_point: Option<&Vec3>) -> bool` (bound `ExchangeWorld`) |
| `_subaddierouteDll_entrypoint_3` | `bt_game_core::actors::framework::kit::route::SteerResult::reset` | method of `SteerResult` | services: `reset` (the port item's name) |
| `_subaddierouteDll_entrypoint_1` | `bt_game_core::actors::framework::kit::route::acquire_route` | `ActorWorld + SpatialWorld` | services: `acquire_route` (the port item's name) |
| `_subaddierouteDll_entrypoint_4` | `bt_game_core::actors::framework::kit::route::is_turn_frame` | `ActorWorld + EngineWorld` | services: `is_turn_frame` (the port item's name) |
| `_subaddierouteDll_entrypoint_7` | `bt_game_core::actors::framework::kit::route::steer` | `SteerWorld` | services: `steer` (the port item's name) |
| `_subaddierouteDll_entrypoint_6` | `bt_game_core::actors::framework::kit::route::turn_randomly_unless_blocked` | `ActorWorld + EngineWorld` | services: `turn_randomly_unless_blocked` (the port item's name) |
| `_subaddiefx_entrypoint_0` | `bt_game_core::actors::framework::kit::stun_fx::update_stun_fx` | `ActorWorld + ModelWorld + EngineWorld + ParticleWorld + SoundWorld + ViewWorld` | services: `update_stun_fx` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `_subaddieDll_entrypoint_1` | `bt_game_core::actors::framework::kit::util::assign_territory_here` | `ActorWorld + SpatialWorld` | services: `assign_territory_here` (the port item's name) |
| `func_8010CE70` | `bt_game_core::actors::framework::player_sense::turn_to_player_and_animate` | `AnimationWorld + EngineWorld` | services: `turn_to_player_and_animate` (the port item's name) |
| `func_800F640C` | `bt_game_core::actors::player::abilities::item_count` | `AbilityActionsWorld` | services: `PlayerWorld::item_count(&mut self, player: PlayerSlot, item: i32) -> i32` (D9) |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `func_800C9C70` | `bt_game_core::subsystems::cutscene::play_positional_sound_later` | `EngineWorld + SoundWorld` | services: `CutsceneWorld::play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound)` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_800C0850` | `bt_game_core::subsystems::dialog::clear_dialog_choice` | `DialogState + DialogWorld` | services: `DialogWorld::clear_dialog_choice(&mut self)` |
| `func_800C01A8` | `bt_game_core::subsystems::dialog::set_dialog_camera` | `DialogWorld` | services: `DialogWorld::set_dialog_camera(&mut self, shot: i16, argument: i32)` |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `func_801058C4` | `bt_game_core::subsystems::paths::follower::start_path` | `ActorWorld + PathState + EngineWorld` | services: `start_path` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_8010B990` | `bt_game_core::subsystems::physics::steps::move_actor` | `StepsEnv` | services: `move_actor` (the port item's name) |
| `func_800DA980` | `bt_game_core::subsystems::progress::GameFlags::count_set` | method of `GameFlags` | services: `ProgressWorld::count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32` |
| `func_800DA564` | `bt_game_core::subsystems::progress::GameFlags::counter` | method of `GameFlags` | services: `ProgressWorld::progress_counter(&mut self, first: GameFlag, bits: i32) -> i32` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA7A8` | `bt_game_core::subsystems::progress::GameFlags::set_counter` | method of `GameFlags` | services: `ProgressWorld::set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32)` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |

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
| F3 | `func_8080000C_chboggyboy` | `boy::first_update` | ported | C3 | fixed |
| F4 | `func_808000B8_chboggyboy` | `boy::update` (states via `common::step_wander`, `step_to_home_point`, `step_home`) | ported | C4 | fixed |
| F5 | `func_80800570_chboggyboy` | `boy::on_message` | ported | C5 | fixed |
| F6 | `func_808006C4_chboggyboy` | `boy::dialog_ended` | ported | C6 | fixed |
| F7 | `func_808007F4_chboggyboy` | `boy::on_remove` | ported | C7 | fixed |
| F8 | `func_8080082C_chboggyboy` | `boy::find_home_path` → `common::find_home_path` | merged | C9 | fixed |
| F9 | `func_8080086C_chboggyboy` | `boy::alternative_update` (sound, then `common::follow_home_path`) | split | C13 | fixed |
| F10 | `func_80800978_chboggyboy` | `boy::found` | ported | C8 | preferred |
| F11 | `func_808009F4_chboggyboy` | `boy::thank` → `common::thank(0x3B, BOY_THANKING)` | merged | C10 | fixed |
| F12 | `func_80800A64_chboggyboy` | `boy::acquire_expression` → `common::acquire_expression(0x3B)` | merged | C11 | fixed |
| F13 | `func_80800AD0_chboggyboy` | `boy::release_expression` → common | merged | C12 | fixed |
| F14 | `chboggygirl_entrypoint_0` | `girl::girl_info` | ported | C2 | fixed |
| F15 | `func_8080000C_chboggygirl` | `girl::first_update` | ported | C16 | fixed |
| F16 | `func_808000A8_chboggygirl` | `girl::update` | ported | C17 | fixed |
| F17 | `func_80800508_chboggygirl` | `girl::on_message` | ported | C18 | fixed |
| F18 | `func_80800708_chboggygirl` | `girl::dialog_ended` | ported | C19 | fixed |
| F19 | `func_8080091C_chboggygirl` | `girl::on_remove` | ported | C20 | fixed |
| F20 | `func_8080093C_chboggygirl` | `girl::find_home_path` → common | merged | C9 | fixed |
| F21 | `func_8080097C_chboggygirl` | `girl::alternative_update` → `common::follow_home_path` | merged | C14 | fixed |
| F22 | `func_80800A4C_chboggygirl` | `girl::thank` → `common::thank(0x3C, GIRL_THANKING)` | merged | C10 | fixed |
| F23 | `func_80800ABC_chboggygirl` | `girl::acquire_expression` → common (0x3C) | merged | C11 | fixed |
| F24 | `func_80800B28_chboggygirl` | `girl::release_expression` → common | merged | C12 | fixed |
| F25 | `func_80800B5C_chboggygirl` | `girl::can_give` → `common::can_give` | merged | C21 | fixed |
| F26..F28 | `chboggykidshome_entrypoint_0`, `chboggykidshome_entrypoint_1`, `chboggykidshome_entrypoint_2` | `at_home::{first,second,third}_kid_info` | ported | C2 | fixed |
| F29 | `func_80800024_chboggykidshome` | `at_home::first_update` | ported | C22 | fixed |
| F30 | `func_80800068_chboggykidshome` | `at_home::update` | ported | C23 | fixed |
| F31 | `func_808000DC_chboggykidshome` | `at_home::on_remove` | ported | C24 | fixed |
| F32 | `func_808000FC_chboggykidshome` | `at_home::on_message` | ported | C25 | fixed |
| F33 | `func_80800214_chboggykidshome` | `at_home::approach` | ported | C26 | preferred |
| F34 | `func_808002C0_chboggykidshome` | `at_home::expression_model -> i32` | ported | C27 | preferred |
| F35 | `func_80800300_chboggykidshome` | `at_home::play_walk_sounds` → `common::play_walk_sounds` | merged | C28 | fixed |

35 originals. `common` holds F1 and the shared items of §0 (no original
of their own besides F1; their aliases are on the wrappers).

## 6. The cut

`boggy_kids/common.rs`, `boy.rs`, `girl.rs`, `at_home.rs`; `groggy.rs`
is the next unit. `boggy_kids/mod.rs` only declares the modules; `common.rs` holds `BoggyKidsData` and `messages`, the actor ids are `bt_game_content::actor_ids` constants (**Plan check 5c-2 (placement rule 2026-12-19, D-W5-88; T7):** was: `mod.rs` holds them).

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
constants of `boggy_kids::common::messages` (P1-01; `alien_family.md` §0.4).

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
