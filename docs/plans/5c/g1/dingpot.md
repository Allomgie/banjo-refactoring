# Plan: `actors::npc::dingpot` (from `ch/dingpot.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-1 (2026-12-22):** `reset_activity_radius` (main's `kit::util`); §2.1 the main item of every call.

Unit U8 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0.

## 1. Summary

Dingpot, the living cauldron: he bubbles (a pitched one-shot at listed
animation times), talks through the kit's form-dependent approach dialog,
and once flag 0x1AC is set he catches the player who stands on him in
the right form within reach, holds them, plays his launch animation,
refills seven egg and feather counters and throws the player out along
his facing.

Shape: one K2 module; the state number with constants; ROM time lists,
bubble notes, the dialog rules and texts, framing and sound rows as
`DingpotData` (K6); the loop-sound byte is 4a's field (+0x5F).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-D1 | `chdingpot_entrypoint_0` | – | – | – | the descriptor (ROM): update, 4a's alt update, standard draw, first update, constructor, message | – | – | `ActorInfo<W>` | – |
| C-D2 | `func_8080000C` (first update) | scale | 4a's scale setter (half the scale) | none | – | – | – | – | – |
| C-D3 | `func_80800040` (update) | state | 1: bubble (list A), C-D6 answers 0 → C-D7; 2: bubble (A); 3: bubble (list B), stopped → state 4; 4: at the first time a packed sound (`play_packed`), at the second: the point 400 along the yaw, `ControlMaskStack` pop (`func_800F4CC0`), `set_control_lock(main, 0)`, `throw_from(main, point, 1620, −4100)` (the `func_800F7844` form), `add_items` 9999 for items 0x40..0x44, 0x46, 0x47; stopped → state 1, `reset_activity_radius(actor, false)` (P2-25) | none | **[D]** the times, the yaw and the throw's floats travel as their bits in integer registers (the TU's prototypes say `int`): the callees read the floats | – | other states: nothing | – | – |
| C-D4 | `func_8080021C` (message) | – | 0x2E → `play_animation(1)`; 0x52 → `set_shot_scaled(row, scale)`; 0x0B → `set_input_frozen_of(main, false)`, reply 3 | none | answers 1 / 0 / 3 | – | – | – | – |
| C-D5 | `func_808002B4` (bubble) | 4a's loop-sound byte (+0x5F) | `first_passed(times)` → handle (none: acquire one, `_subaddieaudioquick_entrypoint_1`), `set_sound(handle, notes[random 0..1])`, position with the ROM row (`func_800C4350`), `play_source` | the random draw | – | – | – | – | the copied notes (a local) |
| C-D6 | `func_80800350` (talk) | – | `approach_by_form(actor, position, rules, texts, 5)` | none | **[D]** `int` without a return: the update reads the callee's reply in the register (Q-5c1-13 (a)) | – | – | `i32` | – |
| C-D7 | `func_80800388` (launch check) | state | flag 0x1AC; the player holding the marker (`player_holding`, plsu 3) is the main player and not none, has transformation in 0xB, within 100 (`distance_squared` < 10000): one-shot (row), `reset_activity_radius(actor, true)`, `play_animation(3)`, `set_control_lock(player, 2)`, `set_input_frozen_of(player, true)`, `main_enter_pod_with_node_camera(own marker, none, 2, 0x10)`, `ControlMaskStack` push 0x60 (`func_800F4CEC`), the audio queue's call (`func_800C9C04(0.5, 0x15, 22000)`) | none | – | – | – | – | the empty matching blocks |


### 2.1 Main items of the calls (plan check 5c-1, 2026-12-22)

Every callee outside the group, with the item main holds for it (checkout
`29b3c97`). Reach by rule 19a (5-0 §3.5, amendment 2026-12-20): **direct**
where the item's bound fits inside `ActorWorld` (or it is a pure function
or a method of a block reached through `ActorWorld`); otherwise a
**services** method of the unit's narrow `<Family>Services` trait, with the
name and signature given: an existing world trait's where main has one,
else the port item's name and signature without the world parameter. The
host's impl calls the item. Where §2's rows above name a callee
differently, this table wins.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EEB40` | `bt_core::math::vec3::distance_squared` | no world | direct |
| `func_80102FDC` | `bt_game_core::actors::framework::body::Actor::set_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct |
| `func_800C3F48` | `bt_audio::sfx::SoundSources::play_packed` | method of `SoundSources` | services: `SoundWorld::play_packed_sound(&mut self, packed: u32)` |
| `func_800C3BDC` | `bt_audio::sfx::SoundSources::play` | method of `SoundSources` | services: `SoundWorld::play_source(&mut self, source: Option<SourceId>)` |
| `func_800C301C` | `bt_audio::sfx::SoundSources::set_sound` | method of `SoundSources` | services: `SoundWorld::set_source_sound(&mut self, source: SourceId, sound: i32)` |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | method of `Rng` | services: `next_int_in` (the port item's name) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `_subaddieaudioquick_entrypoint_1` | `bt_game_core::actors::framework::kit::audio::KitScripts::new_one_shot` | method of `KitScripts` | services: `new_one_shot` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `func_800F7F98` | `bt_game_core::actors::player::api::actions::set_input_frozen_of` | `PlayersState` | services: `PlayerWorld::set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool)` |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F5A00` | `bt_game_core::actors::player::lifecycle::queries::Player::position` | method of `Player` | services: `PlayerWorld::player_position_of(&mut self, player: PlayerSlot) -> Vec3` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_plsu_entrypoint_3` | `bt_game_core::actors::player::party::roster::Players::slot_standing_on` | method of `Players` | services: `PartyWorld::player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot` |
| `func_800F4CC0` | `bt_game_core::actors::player::state_machine::control_mask::ControlMaskStack::pop` | method of `ControlMaskStack` | services: `pop` (the port item's name) |
| `func_800F4CEC` | `bt_game_core::actors::player::state_machine::control_mask::ControlMaskStack::push` | method of `ControlMaskStack` | services: `push` (the port item's name) |
| `func_800F7844` | `bt_game_core::actors::player::state_machine::requests::throw_from` | `SendBounds` | services: `throw_from` (the port item's name) |
| `func_800D175C` | `bt_game_core::collectibles::inventory::add_items` | `InventoryServices` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera` (the port item's name) |
| `func_800C9C04` | `bt_game_core::subsystems::cutscene::start_music_later` | `EngineWorld + MusicWorld` | services: `CutsceneWorld::start_music_later(&mut self, delay: f32, track: i32, volume: i32)` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |

## 3. State

State number; scale; 4a's loop-sound byte. Flag 0x1AC (read); items
0x40..0x47 but 0x45. Static: `DingpotData`.

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-D1 | `dingpot::state` constants 1..4 | `IDLE`, `TALKING`, `CATCHING`, `LAUNCHING` (provisional) |
| T-D2 | `DingpotData { idle_times: Vec<f32>, catch_times: Vec<f32>, notes: [i16; 2], sound_row: SoundScriptRef, catch_sound: SoundScriptRef, framing: [f32; 4], dialog_rules: ApproachRules, dialog_texts: Vec<FormDialog> }` | ROM; the time lists without their end mark |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-D1 | `chdingpot_entrypoint_0` | `dingpot_entry`, `dingpot_info` | K2 | C-D1 | fixed |
| F-D2 | `func_8080000C`, `func_80800040`, `func_8080021C` | `first_update`, `update`, `on_message` (hooks) | ported | C-D2 to C-D4 | fixed |
| F-D3 | `func_808002B4`, `func_80800350`, `func_80800388` | private `bubble`, `talk`, `try_launch` | ported | C-D5 to C-D7 | preferred |

7 functions.

## 6. The cut

One module `npc::dingpot`; no caller outside its TU.

## 7. Idioms

- The update's `match` keeps state 1's early return (C-D6 then C-D7).
- The seven `add_items` calls stay seven calls in the C's order.

## 8. Names

`LAUNCH_UNLOCKED` (0x1AC), `CATCH_FORMS` (0xB), `CATCH_REACH_SQUARED`
(10000), `REFILL` (9999), the item ids by 5a-5's names, the dialog count
5 as the length of the texts.

## 9. Spec & adapter

Equivalence on the state, scale, the loop-sound byte, the items, the
player's locks and the calls in order. Adapter: none beyond the ROM rows
(the float literals are values in the port).

## 10. Considered and rejected

- A loop over a refill item list: rejected for now (seven calls with
  literals; a list is a porter's choice with the same order, preferred).

## 11. Open questions

None new. `_subaddieDll_entrypoint_4` is `reset_activity_radius(actor,
clear)` (main's `kit::util::reset_activity_radius(world, actor, everywhere: bool)`; plan check 2026-12-22, P2-25's `clear_activity_radius`), the one name P2-25 settles (Q-5a4-10's; U1 calls it too); Q-5c1-23
is unused.

- **Q-5c1-23** (listed as unused in `jamjars.md` §0.6).
  **Settled (2026-12-12, P3-01):** not a question; the id is unused.

## 12. Checks

- Each state; state 4 at both times and at the end.
- C-D7 per condition (flag, holder, form, the reach at 100 exactly).
- C-D5 with and without a handle; both notes.
- C-D4's three messages and another.
