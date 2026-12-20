# Plan: `interactables::colosseum_portcullis`, `grill_door`, `waterfall_grill`, `slab_door`, `pine_grove_door`, `trash_can_lid`, `cauldron_keep_entry_door` (from `ch/lava/archgrill.c`, `ch/lava/archgrill3switches.c`, `ch/lava/archgrillswitch.c`, `ch/mine/grilldoor.c`, `ch/mine/grill2switches.c`, `ch/waterfall/grill.c`, `ch/waterfall/grillswitch.c`, `ch/lava/slab.c`, `ch/lava/slabswitch.c`, `ch/platuegrill.c`, `ch/fantasy/trashcanbits.c`, `ch/cauldronentrydoor.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and the group-wide questions are in `door.md`.
This unit: the grills, slabs and gates that switches (or a hit) open,
each with its switches.

## 1. Summary

Seven modules, eighteen kinds:

| Module | Kinds | On |
|---|---|---|
| `colosseum_portcullis` | the Colosseum facade's portcullis that rises in stages (own state machine over a ROM table of rules), its three switches, an inert switch | switch library |
| `grill_door` | a door two switches open together, its two switches | door and switch library |
| `waterfall_grill` | a grill that closes again when a timer runs out, its switch | door and switch library, `subsystems::timers` |
| `slab_door` | 5-0's trial kinds: the slab and its switch | door and switch library |
| `pine_grove_door` | the door and the grill whose breaking opens it | door library |
| `trash_can_lid` | the lid that closes when the player is far, its switch | door and switch library |
| `cauldron_keep_entry_door` | the electrified door and the drawbridge two switches lower | door library |

Shape: R-lib members; the nine switches are thin modules over the switch
library (Q-5a1-6 for 5-0's N-3); two kinds keep "which of two switches
is pressed" in the actor's ids word (`SwitchPair`, shared); the
portcullis' rules are R-rows.

## 2. Contract (ids C…)

"L:" a library call run for real (door or switch library).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chlavaarchgrill` (first update) | w `lowered_height` | the height; `set_progress_counter(stage, 0, 3 bits)`; `set_draw_layer` | none | – | N: the stage counter is reset whenever a grill is made |
| C2 | `func_80800044_chlavaarchgrill` (message hook) | r variant, state, the rules; w `delay`, state | `progress_counter(stage, 3)`; the **first** rule whose variant, message, state, argument and stage all match: `start_animation(next)`; with a shot: for a rule with an argument `main_release_pod` and the shot with a second flag (reply 4), else the shot (reply 1); the action (§7); no rule: 0 | none | the message is compared as 16 bits, the argument as 8 | the image's rules; messages and arguments of the rules and beside them; A: the sends of two actions reach every grill, also this one (a callback) |
| C3 | `func_80800288_chlavaarchgrill` | r/w `delay`; w state, timer | `step_timer(delay)` → `start_animation(next)`, the slide's time | none | – | the delay's band at 0 |
| C4 | `func_808002D0_chlavaarchgrill` (update) | r/w timer, `delay`; w height | three waiting states: C3; four sliding states: `step_timer`, `remap_cosine_eased`, the height, `update_loop_sound`, at the end `start_animation(next)` and for two of them `play_one_shot(stop)`; one state waits on `delay` and then starts the long slide; other states nothing | none | – | states 0 to 63; the timer's band |
| C5 | `func_80800000_chlavaarchgrill3switches`; `func_808000C0`, `func_80800124`, `func_80800188` (first updates) | – | L: `bind_flag(flag)`, L: `set_pressers(mask)` | none | – | [D] the binder passes its caller's two arguments on undeclared; [D] the three are declared with a result |
| C6 | `func_80800020_chlavaarchgrill3switches`; `func_808000F0`, `func_80800154`, `func_808001B8` (message hooks) | – | `OPEN`: `send_to_actor_id(the arch grills, pressed message, 0)`; `CLOSE`: the same with the released message; always L: `switch::on_message` | none | – | [D] no result declared: the library's reply |
| C7 | `func_80800000_chlavaarchgrillswitch`, `func_80800014_chlavaarchgrillswitch` | – | the message hook answers 0; the first update is empty | – | – | – |
| C8 | `func_80800000_chminegrilldoor` (first update) | w the pair (0) | L: `make_sliding(0, quarter turn, scale × literal, FOLLOWS_FLAG, grill open)`; exists: L: `use_sound_preset` | the builder's | – | – |
| C9 | `func_80800068_chminegrilldoor` (message hook) | r/w the pair | `progress_flag(grill open)` clear and the message one of the four: the pair's new value (T2); both set: `set_progress_flag`, `main_enter_pod_with_node_camera`; reply 1. Else L: `on_message` | none | the pair is two bits of nine | the four messages with the pair at 0, 1, 2, 3 and at 7 (bits above the two stay out: the store masks) |
| C10 | `func_80800144_chminegrilldoor` (update) | r the pair | the nine bits equal 3 → L: `update` | – | – | [D] declared with a result; the library's hook gets the actor through the register |
| C11 | `func_80800000_chminegrill2switches`; `func_80800094`, `func_808000EC` (first updates) | – | L: `bind_flag`, L: `set_pressers` | none | – | – |
| C12 | `func_80800030_chminegrill2switches`; `func_808000B8`, `func_80800110` (message hooks) | – | `OPEN`: `send_to_actor_id(the grill door, pressed message, 0)`; always L: `switch::on_message` | none | – | [D] the callers pass a fifth argument (the released message) the function does not take: never sent |
| C13 | `func_80800000_chwaterfallgrill` (update) | r state, `home` | L: `update`; in `door::OPEN`: `player_within_cylinder(home, three literals)` → `set_progress_flag(reached)`, `set_timer_expiry(none)`, `enable_timer(false)`, `start_track`, `set_active(false)` | none | – | [D] as C10 |
| C14 | `func_8080008C_chwaterfallgrill` (first update) | w `home` | `progress_flag(reached)` → `set_progress_flag(open)`; else `!timer_running` or `timer_expiry` is not `WATERFALL_GRILL` → `clear_progress_flag(open)`. `home`; L: `make_sliding(…, four options, open)`; exists: L: `use_sound_preset`, `set_move_time`, then for each event `set_event`, `set_event_flag`, `set_event_mark` (provisional, D-W5-16). Then `progress_flag(reached)` or `!progress_flag(open)` → `set_active(false)` | the builder's; `set_event_mark`'s (literals: none) | – | the expiry hook's identity is compared (Q-5a1-9) |
| C15 | `func_808001E0_chwaterfallgrill` (message hook) | – | `OPEN`: `progress_flag(reached)` → 0 (no library); `timer_running` → `start_timer`, `set_timer_expiry((WATERFALL_GRILL, 0))`; `set_active(true)`. `DOOR_OPENED`: `start_timer`, `set_timer_expiry`, `enable_timer(true)`. `DOOR_CLOSED`: `set_active(false)`. Then always L: `on_message` | none | – | – |
| C16 | `chwaterfallgrill_entrypoint_0` (the timer's expiry) | – | `current_map` is the mine: `send_to_actor_id(the waterfall grill, CLOSE, 0)`; else `clear_progress_flag(open)` | none | – | [D] declared with two parameters it does not use and a result |
| C17 | `func_80800054_chwaterfallgrillswitch`, `func_80800000_chwaterfallgrillswitch` | – | L: `bind_flag(flag 0)`, L: `set_pressers`. Message hook: `OPEN`: `send_to_actor_id(the waterfall grill, OPEN, 0)`; always L: `switch::on_message` | none | – | N: the switch's flag is flag number 0, as the original |
| C18 | `func_80800000_chlavaslab` (first update) | r yaw, scale, variant | L: `make_sliding(yaw + quarter turn, 0, scale × literal, none, slab open)`; exists: one variant L: `set_open_delay`; L: `use_sound_preset` | the builder's | – | – |
| C19 | `func_8080005C_chlavaslabswitch`, `func_80800000_chlavaslabswitch` | – | a `LinkedSwitch` member with `library_on_press: false` (5a-2 F22, F23; P1-16): L: `bind_flag`, L: `deactivate_when_pressed`. Message hook: `SWITCH_PRESSED` (0x07, 5a-2's `switch::messages`): `send_to_actor_id(the slab, door::messages::OPEN, 0)`, `main_enter_pod_with_node_camera`; 1. Else L: `switch::on_message` | none | – | [D] the library's hook gets two of three arguments |
| C20 | `func_80800000_chplatuegrill` (door, first update) | r yaw | `scaled_model_height`; L: `make_sliding(yaw, quarter turn, height × literal, DELETE_WHEN_OPEN, door open)`; **whatever it answers**: L: `set_move_time`, `set_open_delay`, `use_sound_preset`, `set_event` | the builder's | – | the setters also run on a door marked for deletion (its block exists) |
| C21 | `func_808000A0_chplatuegrill`, `func_808000DC_chplatuegrill`, `func_80800148_chplatuegrill` (the grill) | r/w state, timer | first update: `progress_flag(door open)` → timer 0, `play_animation(PINE_GRILL_GONE)`. Update: gone: `set_active(false)`; breaking: `is_stopped` → `play_animation(PINE_GRILL_GONE)`, `send_to_actor_id(the door, OPEN, 0)`. Message hook: `SHOT`: whole → `set_active(true)`, `play_animation(PINE_GRILL_BREAKING)`, `start_track`; reply 1 for every `SHOT`; else 0 | none | – | – |
| C22 | `func_80800000_chfantasytrashcanbits` (lid, first update) | r yaw, scale; w state | `map_entrance()` is the can's exit → `start_animation(door::OPEN)` else `(door::CLOSED)`; L: `make_sliding(yaw, quarter turn, scale × literal, three options, flag 0)`; L: `use_sound_preset`, `set_move_time`, `set_event`; `main_player`, `!has_transformation_in(mask)` and state `door::OPEN` → `send_message(self, CLOSE, 0)` | the builder's | – | N: the door's flag is flag number 0 and is written (no `KEEPS_FLAG`) |
| C23 | `func_808000EC_chfantasytrashcanbits` (lid, update) | r state, position | `door::OPEN`: `main_player`, `player_position_of`, the kit's `reset_activity_radius(true)`, `distance_squared_xz` above a literal → `send_message(self, CLOSE, 0)`; `door::CLOSED`: `reset_activity_radius(false)`; L: `update` | none | – | the distance at the literal and beside |
| C24 | `func_808001A8_chfantasytrashcanbits`, `func_808001D8_chfantasytrashcanbits` (the lid's switch) | – | L: `bind_flag`, L: `set_pressers`. Message hook: `OPEN`: `send_to_actor_id(the lid, message, argument)`; always L: `switch::on_message` | none | – | [D] the send is written with one argument: the message and the argument are this hook's own, still in their registers |
| C25 | `func_80800000_chcauldronentrydoor` (door, first update) | w `SparkBox` | L: `make_fading(DELETE_WHEN_OPEN, bridge flag's neighbour)`; exists: L: `set_move_time`, `set_open_delay`, `use_sound_preset`, `set_event`; `set_draw_layer(0)`; `scaled_model_bounds` → the box, its high corner's depth from the low one's plus a literal; `cutscene_runs` → `mark_for_deletion` | none | – | A: data block 1 exists (the constructor makes it from the descriptor's size) |
| C26 | `func_808000C8_chcauldronentrydoor` (door, update) | r/w `shock_cooldown`; r the box, the frame flag | `update_loop_sound`; `step_timer(cooldown)` → `set_collidable` (on); frame flag and `progress_flag(bridge open)` and `chance(literal)` (each only after the one before) → `electric_arc(actor, low, high)`; L: `update` | none | – | the random draw only behind the two tests |
| C27 | `func_80800168_chcauldronentrydoor` (door, message hook) | w `shock_cooldown` | `OPEN`: `start_track_if_free`, L: `on_message`'s reply. `STRUCK` (0x3F): `markers::bounds`, `electric_zap`, `set_collidable` (off), the cooldown; 1. Else **0** (not forwarded) | none | – | – |
| C28 | `func_808001FC_chcauldronentrydoor` (bridge, first update) | w the pair (0), `Drawbridge`, pitch | `progress_flag(bridge open)` → the angle down or up; the speed's start; the pitch | none | – | – |
| C29 | `func_80800274_chcauldronentrydoor` (bridge, message hook) | r/w the pair; w pitch | `ACTIVATED`: the pitch from `angle`; 1. `progress_flag(bridge open)` → 0. One of the four messages: the pair; both: `set_progress_flag`, `main_enter_pod_with_node_camera`, `start_track_if_free`; reply 1. Else 0 | none | – | as C9 |
| C30 | `func_80800398_chcauldronentrydoor` (bridge, update) | r the pair; r/w `Drawbridge`, pitch | only with both bits: `BRIDGE_WAITING`: one more frame; past a literal → `start_animation(BRIDGE_LOWERING)`. `BRIDGE_LOWERING`: below the full angle: the angle plus the speed, the speed times a literal, the clamp, `update_loop_sound`; at it: `start_animation(BRIDGE_DOWN)`, `play_one_shot`, `start_shake`, `schedule(literal, stop that shake)`. Always: the pitch from `angle` | none | – | per frame, not per second (frame-rate dependent as the original); the angle at the full angle and beside |
| C31 | `chcauldronentrydoor_entrypoint_0` (the delayed call) | – | `stop_shake(the scheduled argument)` | none | – | [D] written without parameters: the argument passes through |
| C32 | `func_80800370_chcauldronentrydoor` (remove hook of both kinds) | – | empty | – | – | – |
| C33 | the eighteen getters: `chlavaarchgrill_entrypoint_0`; `chlavaarchgrill3switches_entrypoint_0`, `chlavaarchgrill3switches_entrypoint_1`, `chlavaarchgrill3switches_entrypoint_2`; `chlavaarchgrillswitch_entrypoint_0`; `chminegrilldoor_entrypoint_0`; `chminegrill2switches_entrypoint_0`, `chminegrill2switches_entrypoint_1`; `chwaterfallgrill_entrypoint_1`; `chwaterfallgrillswitch_entrypoint_0`; `chlavaslab_entrypoint_0`; `chlavaslabswitch_entrypoint_0`; `chplatuegrill_entrypoint_0`, `chplatuegrill_entrypoint_1`; `chfantasytrashcanbits_entrypoint_0`, `chfantasytrashcanbits_entrypoint_1`; `chcauldronentrydoor_entrypoint_1`, `chcauldronentrydoor_entrypoint_2` (eighteen symbols) | – | – | – | – | unit tests |

No exception to O6, O7; no stop point of the unit's own.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the portcullis' local words 0 and 5 | game state | `Portcullis { delay, lowered_height }` (T4) |
| `D_80800610_chlavaarchgrill` | initialised data | `PortcullisData::rules: Vec<PortcullisRule>` (T5), in the table's order (the first match wins) |
| the low nine bits of the ids word of the grill door and of the drawbridge | game state | `SwitchPair` (T2) through `switch_pair` / `set_switch_pair` (Q-5a1-5) |
| the waterfall grill's local words 0 to 2 | game state | `WaterfallGrill::home` (T12) |
| timer slot 0's expiry hook (a function of the waterfall TU kept by `subsystems::timers`) | a function pointer in a core module's state | Q-5a1-9 (b), P3-21: the id `WATERFALL_GRILL` (`TimerExpiry(9)`, P; 4b-2's table, APPLY_DECISIONS #15), which `bt_game` maps to `waterfall_timer_expired` |
| the keep door's local word 4; its data block 1 (0x18 bytes) | game state | `KeepEntryDoor::shock_cooldown` (T18); `SparkBox { low, high }` (T19), made by the descriptor's `data_blocks` (R-zero) |
| the drawbridge's local words 0 to 2 | game state | `Drawbridge { waited_frames, angle, speed }` (T20) |
| the scripts of the portcullis (2) and the keep's two kinds (3) | initialised data | `PortcullisData`, `CauldronKeepEntryData` |
| flags, messages, actor ids, masks, shots, times, levels | code | constants; `PortcullisSlide` and `PortcullisSwitchParams` values |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/grills.rs` (T1 to T21 there).

- **T2 `SwitchPair(pub u16)`** with `BOTH` and `after(offset: i32) ->
  SwitchPair`: O1/O3: two bits in a nine-bit field that the original
  reads whole (`== 3`) and writes masked; a newtype over the field's
  value, not two `bool`s (a value with a higher bit set must compare
  unequal to `BOTH` in C10 and equal after the next store in C9). Home:
  `interactables::grill_door`; the drawbridge uses it.
- **T4 `Portcullis { delay: f32 (+0x00), lowered_height: f32 (+0x14) }`.**
- **T5 `PortcullisRule`** (10 bytes: `variant: u8` +0, `message: u16` +2,
  `argument: u8` +4, `state: u8` +5, `next_state: u8` +6, `shot: u8` +7,
  `action: PortcullisAction` +8, `stage: u8` +9); **T6
  `PortcullisAction(pub u8)`** with five constants (O2: a `switch`
  without a default; ROM content: a newtype).
- **T7 `PortcullisSlide { timer_range: [f32; 2], levels: [f32; 2], next:
  AnimationIndex, stop_sound: bool }`**: four `const`s for the four
  sliding states (the levels in halves of the portcullis' travel; the
  travel's length is a literal times the scale).
- **T9 `PortcullisSwitchParams { flag, pressers: TransformationMask, pressed:
  Message, released: Message }`**, three `const`s (R-param inside the
  module; the original has the shared function itself).
- The portcullis' eleven states are constants of `colosseum_portcullis`, named by
  the porter from §7's table (`LOWERED`, `WAITING_FIRST_HALF`,
  `RISING_FIRST_HALF`, `HALF_UP`, `WAITING_SECOND_HALF`,
  `RISING_SECOND_HALF`, `UP`, `WAITING_TO_DROP`, `DROPPING`,
  `WAITING_FULL_RISE`, `RISING_FULLY`, `UP_FOR_GOOD`: fixed names).
- **T12, T18 to T20** as §3; the pine grove grill's and the bridge's
  states.
- Switch hosts: `Switch` itself (Q-5a1-7): `slab_switch` included.

Constants for the id spaces: `GameFlag`: the portcullis' stage counter
and its three switches' flags (one name for their storage, P2-27,
APPLY_ROUND2 D6: `PORTCULLIS_SWITCH_FLAGS` (P), the first of the three
consecutive flags of the far, top and middle switch; T9's three `const`s
use it plus 0, 1, 2; 5b-4's battery re-exports it and adds its variant;
wave-4 change: work item W-9), grill open and its two switches', the
waterfall's three (open, reached, and the two events' shown flags),
`slab open`, `PHYSICAL_IOH_PINE_GROVE_DOOR_OPEN`, the lid's switch's,
`PHYSICAL_CK_DRAWBRIDGE_OPEN` and the keep door's; `actor_ids::COLOSSEUM_PORTCULLIS`,
`GRILL_DOOR`, `WATERFALL_GRILL`, `SLAB_DOOR` (5-0's trial has it),
`PINE_GROVE_DOOR`, `TRASH_CAN_LID`; `MapId` of the mine; the six
messages between the portcullis and its switches, the four of the grill
door, the four of the drawbridge (5a-2's `drawbridge_switches` sends the
latter: one home, `impl Message`, names by the pair "switch n pressed /
released").

## 5. Functions (ids F…)

| Id | Original | Rust item (module) | Kind | Contract |
|---|---|---|---|---|
| F1 | `func_80800000_chlavaarchgrill` | `fn portcullis_first_update` (`colosseum_portcullis`) | ported | C1 |
| F2 | `func_80800044_chlavaarchgrill` | `fn portcullis_on_message` with F2a `fn apply_rule_action(world, actor, action: PortcullisAction)` | ported; the action's `match` is a helper | C2 |
| F3 | `func_80800288_chlavaarchgrill` | `fn start_slide_after_delay(world, actor, next: AnimationIndex)` | ported | C3 |
| F4 | `func_808002D0_chlavaarchgrill` | `fn portcullis_update` with F4a `fn step_slide(world, actor, slide: &PortcullisSlide)` | ported; 115 lines of C: the four sliding states are F4a (O7: timer, height, loop sound, end) | C4 |
| F5 | `func_80800000_chlavaarchgrill3switches` | `fn bind_portcullis_switch(world, actor, flag: GameFlag)` | ported with its two parameters declared | C5 |
| F6 | `func_80800020_chlavaarchgrill3switches` | `fn portcullis_switch_on_message(world, actor, message, argument, params: &PortcullisSwitchParams) -> i32` | ported; the two messages come from the parameters | C6 |
| F7–F12 | `func_808000C0`, `func_808000F0`, `func_80800124`, `func_80800154`, `func_80800188`, `func_808001B8` | `fn portcullis_switch_far_first_update`, `portcullis_switch_far_on_message`, `…_b_…`, `…_c_…` | ported: thin over F5, F6 (Q-5a1-11 for a, b, c) | C5, C6 |
| F13, F14 | `func_80800014`, `func_80800000` of `chlavaarchgrillswitch` | `fn inert_switch_first_update`, `inert_switch_on_message` | ported | C7 |
| F15–F17 | `func_80800000`, `func_80800068`, `func_80800144` of `chminegrilldoor` | `fn grill_door_first_update`, `grill_door_on_message`, `grill_door_update` (`grill_door`) | ported | C8–C10 |
| F18, F19 | `func_80800000`, `func_80800030` of `chminegrill2switches` | `fn bind_door_switch(world, actor, flag, pressers)`, `fn door_switch_on_message(world, actor, message, argument, pressed: Message) -> i32` | ported | C11, C12 |
| F20–F23 | `func_80800094`, `func_808000B8`, `func_808000EC`, `func_80800110` | `fn door_switch_a_first_update`, `door_switch_a_on_message`, `…_b_…` | ported, thin | C11, C12 |
| F24–F27 | `func_80800000`, `func_8080008C`, `func_808001E0` of `chwaterfallgrill`, `chwaterfallgrill_entrypoint_0` | `fn waterfall_grill_update`, `waterfall_grill_first_update`, `waterfall_grill_on_message` with F26a `fn start_countdown(world)`, `pub fn waterfall_timer_expired(world)` (`waterfall_grill`) | ported; F26a is the two calls two arms share (the third arm's `enable_timer` stays in its arm) | C13–C16 |
| F28, F29 | `func_80800054`, `func_80800000` of `chwaterfallgrillswitch` | `fn waterfall_switch_first_update`, `waterfall_switch_on_message` | ported | C17 |
| F30–F32 | `func_80800000_chlavaslab`, `func_8080005C_chlavaslabswitch`, `func_80800000_chlavaslabswitch` | `fn slab_door_first_update`, `slab_switch_first_update` (5a-2's `bind_linked`), `slab_switch_on_message` (5a-2's `on_message_linked` with `library_on_press: false`, P1-16) (`slab_door`) | ported (5-0's trial names) | C18, C19 |
| F33–F36 | `func_80800000`, `func_808000A0`, `func_808000DC`, `func_80800148` of `chplatuegrill` | `fn pine_grove_door_first_update`, `pine_grove_grill_first_update`, `…_update`, `…_on_message` (`pine_grove_door`) | ported | C20, C21 |
| F37–F40 | `func_80800000`, `func_808000EC`, `func_808001A8`, `func_808001D8` of `chfantasytrashcanbits` | `fn trash_can_lid_first_update`, `trash_can_lid_update`, `trash_can_switch_first_update`, `trash_can_switch_on_message` (`trash_can_lid`) | ported | C22–C24 |
| F41–F48 | `func_80800000`, `func_808000C8`, `func_80800168`, `func_808001FC`, `func_80800274`, `func_80800370`, `chcauldronentrydoor_entrypoint_0`, `func_80800398` | `fn keep_entry_door_first_update`, `…_update`, `…_on_message`, `fn drawbridge_first_update`, `drawbridge_on_message`, `fn keep_entry_on_remove`, `pub fn stop_landing_shake(world, shake: ShakeRef)`, `fn drawbridge_update` (`cauldron_keep_entry_door`) | ported | C25–C32 |
| F49–F66 | the eighteen getters (C33) | K2's pair per kind: `portcullis_`, `portcullis_switch_far_`, `_b_`, `_c_`, `inert_switch_`, `grill_door_`, `door_switch_a_`, `_b_`, `waterfall_grill_`, `waterfall_switch_`, `slab_door_`, `slab_switch_`, `pine_grove_door_`, `pine_grove_grill_`, `trash_can_lid_`, `trash_can_switch_`, `keep_entry_door_`, `drawbridge_` | ported | C33 |

66 originals: 66 ported (48 functions and 18 getters).

Descriptor slots, from the C: the nine linked switches: update
`switch::update::<W, Switch>` and their two hooks (the two grill-door
switches also name the switch library's third handler table,
`chswitch_entrypoint_2`); the inert switch: update
`switch::update_released_by_flag`, the same handler table, its two
hooks; the slab, the pine grove door: the library's two hooks; the
grill door, the waterfall grill, the lid: their update, their or the
library's message hook; the keep door: its three hooks, the remove
hook, the standard handlers, **one data block of the descriptor's
size**; the bridge: three hooks and the remove hook.

**Demand:** 4b `ProgressWorld`: the counters in flags
(`func_800DA564`, `func_800DA7A8`). 4b `TimerWorld`: `func_800CEAA8`
(whether a timer runs, by its two uses here), `func_800CE8D8` (slot,
seconds, a word), `func_800CE928` (the expiry hook and its argument),
`func_800CE95C` (the stored hook), `func_800CE88C` (the display on or
off): Q-5a1-9. On main (2026-12-19): `TimerWorld::timer_running`,
`start_timer`, `enable_timer`; `set_timer_expiry` and `timer_expiry` (provisional, D-W5-14: called as these free functions, the bundle names `TimerState`, as `vitals::air`)
exist only as free functions over `TimerState`
(`subsystems::timers`; missing as `TimerWorld` methods);
`ProgressWorld::progress_counter`, `set_progress_counter`. 4d:
`CameraWorld::main_enter_pod_with_node_camera`, `main_release_pod`,
`effects::electric_sparks::electric_zap`, `electric_arc`
(`_chelectricfence_entrypoint_1`, `_2`; bound `ElectricSparkBounds`),
`CameraWorld::start_shake`, `stop_shake` (`func_800E15CC`,
`func_800E1720`). `bt_core::time`'s
scheduler through `EngineWorld::timed_calls_mut().schedule` with `TimedCall::OneArg(callee::<W>, word)` (provisional, D-W5-14; no `DelayedCall` enum). 4c:
`has_transformation_in`, `player_position_of`. The kit and the
framework as 4a names them: `player_within_cylinder`,
`reset_activity_radius` (`subaddieDll_entrypoint_4`, P2-25), `set_draw_layer`, `set_collidable`,
`markers::bounds`, `scaled_model_bounds`, `scaled_model_height`,
`play_animation`, `is_stopped`, the frame flag's view. `MusicWorld`:
`start_track`, `start_track_if_free`.

## 6. The cut

Seven files, one per module; `SwitchPair` in `grill_door.rs`. Long
function: `portcullis_update` (F4a). `portcullis_on_message` is 55
lines: the rule search (an iterator's `find` over the rows in order),
then the shot, then F2a.

## 7. Idioms

- **The portcullis' states** (the update's arms; the rules' `state`
  and `next_state` columns hold these numbers): 1 lowered; 2 waits, 3
  rises to half; 4 half up; 5 waits, 6 rises from half to the top, with
  the stop sound; 7 up; 8 waits, 9 drops to the bottom, with the stop
  sound, and ends in 1; 10 waits on `delay` itself (not through C3) and
  starts 11 with the long time; 11 rises from the bottom to the top and
  ends in 12; 12 stays. States 3 and 11 end without the stop sound.
- **The actions** (F2a): `DELAY` sets `delay`; `STAGE_1_AND_TELL_HALF`
  stores stage 1 and sends one message to every portcullis;
  `DELAY_AND_STAGE_2`; `STAGE_3_AND_TELL_FULL` stores stage 3 and sends
  another; `DELAY_AND_STAGE_4`; any other value: nothing.
- **The rule search** compares in the original's order and takes the
  first match; a row that matches variant and message but not the rest
  does not end the search.
- **`SwitchPair::after`**: the offset's second bit chooses the switch,
  its first bit the new value of that switch's bit; the other bit stays.
- **The message hooks of the switches whose original has no `return`**
  answer the library's reply.
- **C24's send** is written with the hook's own message and argument
  (what the registers hold): `send_to_actor_id(TRASH_CAN_LID, message,
  argument)`.
- **C27 does not forward** unknown messages to the door library (the
  keep door answers 0), unlike the other members.
- **C30** counts frames in a float and multiplies the speed per frame;
  no frame time is read.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `lavaarchgrill` | the **Colosseum portcullis** (`colosseum_portcullis`; the author's name, Q-5a1-11: the portcullises of the Colosseum facade on Hailfire Peaks' lava side; the decompilation says "arch grill") |
| `archgrill3switches`' three kinds | `portcullis_switch_far` (0x492, the switch away from the facade; it holds the top portcullis half open), `portcullis_switch_top` (0x493, beside the top portcullis), `portcullis_switch_middle` (0x494, beside the middle one); named by place, the author's choice of "portcullis", Q-5a1-11 |
| `archgrillswitch` | the **inert switch** (an actor of the switch library whose own hooks do nothing) |
| the portcullis' `actorData[0]`, actor word 11 | `delay`, `lowered_height` |
| `unk6C_0` as a two-bit mask | the **switch pair** |
| `platuegrill`'s two kinds | the **pine grove door**, its **grill** |
| `trashcanbits`' two kinds | the **lid**, its **switch** |
| the keep's block 1 | the **spark box** |
| the bridge's three floats | `waited_frames`, `angle`, `speed` |
| `chwaterfallgrill_entrypoint_0` | `waterfall_timer_expired` |

## 9. For the specification and the adapter

- **Portcullis:** the rules from the image; `Portcullis` ↔ the floats at
  actor +0x18 and +0x2C; the stage counter's stub (0 to 7); every rule
  hit at least once (one case per row, by the row's own columns) and
  near misses per column; states 0 to 13 and 63 for the update; the
  sends' targets as callback stubs.
- **`SwitchPair`:** the ids word's low nine bits 0, 1, 2, 3, 4, 7,
  0x1FF with each of the four messages.
- **Waterfall grill:** `home` ↔ three floats at +0x18; `timer_running`
  and `progress_flag` as `"random_bool"`; the expiry hook's identity:
  the stub answers `WATERFALL_GRILL` or another `TimerExpiry` id
  (Q-5a1-9 (b); the adapter maps the hook's address to the id).
- **Drawbridge:** `Drawbridge` ↔ three floats; the angle at the full
  angle, one step below, above; `waited_frames` at the literal.
- **Keep door:** block 1 as an object of the case (`SparkBox` ↔ six
  floats); the frame flag both ways; `chance` as `"random_bool"` with
  the draw compared through the seed.
- **Unit tests only:** the descriptors' slots (and the keep door's data
  block); `SwitchPair::after` over all inputs; the four `PortcullisSlide`s
  cover the four sliding states.

## 10. Considered and rejected

- **The portcullis' rules as a `const` array in code** (the mapping's
  porting note): initialised data (R-1.10): ROM rows.
- **An `enum` of the portcullis' states with `match` exhaustiveness:** the
  rules name states by number and the state is the actor's (K2):
  constants.
- **Two `bool`s for the switch pair** (the mapping's note): T2's reason.
- **One "linked switch" function for all nine switches of the unit in
  this group:** it is 5a-2's to offer (5-0 N-3); the hooks here are two
  to eight lines and differ in whether they return early, what they
  send, and whether a shot starts.
- **`KeepEntryDoor` and `SparkBox` in one state:** two blocks in the
  original (R-block).

## 11. Open questions

- Q-5a1-5 (the ids word's low bits), Q-5a1-6, Q-5a1-7, Q-5a1-9 (the
  timer's hook and the delayed call), Q-5a1-11 apply.
- Wave 5's catalog (2026-12-12): P1-16 makes the slab switch a
  `LinkedSwitch` with `library_on_press: false` (C19); P4-01 renames
  `show_timer` (`func_800CE88C`) to `enable_timer` (C13 to C16).
- **Q-5a1-16 (5-0's trial and this plan).** `slab_door` is planned here
  as 5-0's trial has it, with two differences: the switch's host state
  is `Switch` itself (Q-5a1-7), and the door's bundle is `DoorWorld`
  under the trial's name `SlabDoorWorld`. If unit K0 ports the trial
  kinds first, this module is K0's and leaves this unit (5 functions).

## 12. Checks

- [x] All 66 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: §9.
- [x] Tables: the rules by O14 (rows, in order); scripts O14.
- [x] Closed sets and flags: T2, T6 (O2), the states.
- [x] No `&mut` output.
- [x] No duplicate type (grep for `Portcullis`, `SwitchPair`,
      `Drawbridge`, `Waterfall`).
- [x] `portcullis_update` cut; no signature over seven parameters.
- [x] Repeated blocks: F4a, F5/F6, F18/F19, F26a.
- [x] Names: three working names (the switches a, b, c).
- [x] Data as ROM content, no values; no bodies; ids.
- [x] The declarations compile (`src/grills.rs`).
- [ ] Not checked: the levels and times of the four slides against each
      other for a shared formula (they are literals per state in the C
      and stay per state); 5a-2's `drawbridge_switches` (it sends the
      bridge's four messages).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, 5a-2 U1 (`update_released_by_flag`), PS-0 (mapping), PS-1.
- **C31 (D-W5-14).** The delayed call is a `TimedCall::OneArg(callee::<W>, the shake's word)` through `EngineWorld::timed_calls_mut().schedule`; no `DelayedCall`.
- **M4 (D-W5-14).** Not missing: the grill calls the free `timers::set_timer_expiry` and `timer_expiry` with `TimerState` in its bundle (as `vitals::air`); `WATERFALL_GRILL` stays this unit's `TimerExpiry` constant.
- **Q-5a1-4 (D-W5-16).** `set_event_mark` in place of `set_event_delay`.
- **Slab door (D-W5-32, Q-5a1-16).** Its 5 functions go to K0b (the door) and K0c (the switch); §2 and the count are cut after K0c's commit.
- **Mapping (D-W5-31).** PS-0 renames the mapping's `arch_grill` target to `colosseum_portcullis`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
