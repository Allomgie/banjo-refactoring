# Plan: `subsystems::minigame::balloon_burst` with `balloon_burst::balloon` (from `ch/balloonburst.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group planner 5c-9, updated 2026-11-22).**
> - Cut into 6 units (§0.1). All six written: `balloon_burst`,
>   `hoop_hurry`, `zubbas_nest`, `clinker`, `ordnance_storage`,
>   `saucer_of_peril`. The group report is the last section of this file.
>   **Done.**
> - TUs read in full: all six (`balloonburst`, `hoopswoop`, `flysaucer`,
>   `waspnestgame`, `tnt/mineshoot`, `clinker`).
> - Scratch crate `workers/p5/g5c9`: stand-ins, `group`, `shell_demand`
>   and all six units declared; `cargo check` passes.
> - Answers applied (2026-12-12): Q-5c9-1 (P1-05), -2 (P1-01), -3
>   (P1-17), -4 (P2-32) here; Q-5c9-5 (P2-05), -7 (P1-04, against the
>   planner: (a) not taken), -8 (P2-24), -9 (P2-06) in
>   `saucer_of_peril.md`; Q-5c9-6 (P1-09) in `hoop_hurry.md`. In the
>   bodies also P1-03 (§0.4), P1-07 (`TannoyWorld` in clinker), P1-24
>   (`is_spawned`, `collected_state`), P4-01 (`enable_timer` in all six
>   units). The scratch crate follows. Open: none.

## 0. The group (5c-9, shooting games)

224 functions in six TUs, about 6,940 lines: the minigames the player
shoots in (eggs or the saucer's cannon). Every TU is read in full. This
section holds what all units share; each unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TU | Functions | Lines (C) |
|---|---|---|---|---|
| `balloon_burst.md` (this) | `balloon_burst` (21), `balloon_burst::balloon` (10) | `ch/balloonburst.c` | 31 | 936 |
| `hoop_hurry.md` | `hoop_hurry` (31: controllers and hoop) | `ch/hoopswoop.c` | 31 | 959 |
| `zubbas_nest.md` | `zubbas_nest` (16), `zubbas_nest::zubba` (15) | `ch/waspnestgame.c` | 31 | 968 |
| `clinker.md` | `clinker` (27: targets, controller, trigger) | `ch/clinker.c` | 27 | 704 |
| `ordnance_storage.md` | `ordnance_storage` (46: walker, controller, trigger, debris) | `ch/tnt/mineshoot.c` | 46 | 1,283 |
| `saucer_of_peril.md` | `saucer_of_peril` (47), `saucer_of_peril::target` (11) | `ch/flysaucer.c` | 58 | 2,091 |

Sum: 224 functions. One unit per TU: each TU is one minigame and the
mapping's targets follow the TUs. All modules are
`bt_game_content::subsystems::minigame::<module>` (D-14: content).
ARCHITECTURE §4.12 (the minigame shell) and §4.14 (several kinds per TU,
each its own kind; Hoop Hurry is named there) are the pattern; 5-0 N-14
says balloon burst and Hoop Hurry are **copies that differ** whose shared
functions are helpers of the shell (owner 5c-6): §0.5.

### 0.2 Conventions (5-0 §3; as 5c-5 §0.2 in `5c-5/jolly_roger.md`)

- **Kinds** (K2): `<kind>_entry()` and `<kind>_info()` per kind (doc alias
  the overlay's getter); standard hooks by 5-0 §3.3's names: spawn
  `construct_from_argument` (`func_80107C2C`), draws `set_standard_draw`
  (`func_80101870`) and `draw_with_message_setup` (`func_801018A4`), the
  controllers' empty draw (`func_8010A730`), alternative update
  `follow_path` (`func_80105834`), empty update (`func_80102EC0`),
  handlers getter `func_80108ED0`. An empty hook of the overlay (clinker,
  ordnance storage, saucer target) is a `Some` of an empty function of the
  module: the framework tests the slot for NULL (VERIFICATION I19).
- **Hooks** (K3, K5): `fn name<W: <Bundle>>(world: &mut W, actor:
  ActorIndex, …)`; one bundle per module with a blanket impl (K4). Block
  fields are read into Rust locals, the calls made, the stores written
  back; a store before a stop point stays before it. `SubGame` and
  `Scoreboard` (5c-6, `Copy`) are copied out of the block, passed `&mut`
  to the shell and written back after the call.
- **State number** (Q-5-9 (a)): territory bits 15..10 as `AnimationIndex`
  constants of the module (`states::…`); a `match` ends with a do-nothing
  arm.
- **Blocks** (K1): the local block (+0x18, 0x20 bytes) as a `KindState`
  struct (R-local); data block 0 (`func_80100094(actor, 0)`) as a struct
  of the module (R-block) embedding the shell's `SubGame` and `Scoreboard`
  (Q-5c6-1 (a)).
- **Data** (K6): ROM tables as `<Module>Data` in `Content::minigames`
  (field per module); no values in the plans. State the code writes in a
  core block is named per unit (the saucer's score, Q-5c9-5).
- **The shell** (5c-6, fixed input): `MinigameWorld` (`submit_record`,
  `record`, `set_tournament_score`, `show_score`, the sub game's
  `sub_game_*`, the scoreboard's `scoreboard_*`), `Scoreboard`'s methods
  (`add_score`, `score`, `flash`), `finish_round` with `RoundRules`
  (balloon burst and Hoop Hurry; run under `allow`, Q-5c6-5). A result
  function that returns the dialog and writes its options through a
  pointer returns `ResultDialog { dialog, options }` (O6).
- **Integers in floats** (T26): `word_of` / `float_of_word`; a float the
  kind keeps in `target_pitch`, `target_yaw` or `timer` as a float is read
  as the field (no conversion).
- **Literals**: dialog ids, flags, actor ids, maps, records as named
  constants of the module (`names::…`) in their owners' types.
- **Randomness** (4c: `Rng`, `next_float_in`, `next_unit`, `chance`):
  every draw is behaviour; each row names the draws and their order.

### 0.3 Flag views and fields the group touches (R-bit, L1)

| Where | Bits | View | Owner | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 20 | `kind_latch()` (5-0, P3-19) | 5-0 | balloon ("single player": shared animation), hoop (passed), saucer (the ride is open) |
| | 19 | `kind_latch_2()` (4a's neutral accessor, P1-17, W-3) | 4a | balloon (multiplayer; stored, not read in the TU), saucer (leaving by a warp) |
| ids +0x6C | 8..0 | `kind_value()` (P3-19) | 5-0 | the controllers' timer slot (balloon, hoop) copied into their targets; the zubba's type |
| territory +0x70 | 15..10 | the state number | 5-0 | every kind |
| | 0 | `positional_sounds` (5b-8's reading) | 4a g1 | balloon, hoop (passed to the pooled sound) |
| behaviour +0x74 | 30 | `kind_behaviour_bit()` (4a's accessor, P1-17) | 4a | zubba (bounce side), saucer (a dialog runs) |
| | 29 | `behaviour_bit_29()` (4a's neutral accessor, P1-17, W-3; 5c-3's Q-5c3-8 the same); the saucer's private view | 4a | saucer (the course point's smoothing has started) |
| | 20 | `behaviour_bit_20()` (4a's neutral accessor, P1-17, W-3); views per kind | 4a | zubbas' demonstration zubba (cleared); saucer (set outside the first-person view) |
| | 18 | `behaviour_bit_18()` (4a's neutral accessor, P1-17, W-3); `entry_checked` is the ordnance trigger's view | 4a | ordnance storage's trigger |
| | 15..7 | `placement_value()` (the variant) | 4a g2 | balloon and hoop (round seconds, the target shown) |
| presentation +0x78 | 23..20 | `kind_presentation_field()` (D3 placeholder) | 5-0 | saucer target (tier) |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | every controller and its targets |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw` as floats | 5-0 | balloon (spin, rise speed), hoop (spin) |
| actor +0x58 | – | `timer` (T25) | 5-0 | controllers (spawn period), balloon (pop), saucer (the finish's wait), saucer target (lifetime) |
| actor +0x5F | – | the loop sound's source | 4a g1 | ordnance walker, saucer (engine) |
| activity +0x7C | 12 | `frame_flag` | 4a | saucer (riders and the cabin point in the draw) |
| marker +0x18 | 0 | `has_actor` | 4a C4 | the shooting egg (balloon, hoop, saucer target: `QUIET`) |
| marker +0x28 | 9 | `set_collidable(bool)` | 4a g3 | every target |

### 0.4 Messages the group reads or sends (P1-03's table, P1-01's rule)

"mod" marks a module constant (P1-01 rule 2: the sending module declares
it, its receivers import it); the rest are global names of stage F's
`Message`.

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x05 | mod: `ordnance_storage::messages::EXPLODED` (walker to controller), `…::DETONATE` (controller to walker) (P) | this group | **Q-5c9-2**; the global 0x05 is 4d T1's `TARGET_DETONATE`, a different sender |
| 0x0A | mod: `ordnance_storage::messages::WARN` (P) (the walker's flash) | this group | **Q-5c9-2**; 0x0A has no global name |
| 0x0B | `SHOT_END` | 5a-1 | zubbas, clinker and ordnance triggers, saucer (replies 3 or 4) |
| 0x0D | mod: the saucer's own constant `saucer_of_peril::messages::DIALOG_CUE` (P) (a dialog's node-shot cue, the meaning of Canary Mary's constant of that name; not 5c-5's `RELEASE_HELD` or 5b-6's `FRAME_SUBJECT`) | this group | saucer; **Q-5c9-2** |
| 0x0E | `POD_NODE_REACHED` (P), global (P1-03; not 5c-5's `SHOT_STEP`) | 4d L1 (the pod) | balloon (replies 3) |
| 0x1F | `PRE_DRAW` | 4a g1 | balloon, zubba |
| 0x29, 0x2A | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` | 4a | balloon (shared animation) |
| 0x2E, 0x2F, 0x30 | `DIALOG_ENDED`, `DIALOG_STEP`, `DIALOG_CHOICE` | 4a g3 | the dialog in the high half, the answer in the low half (both `i16`) |
| 0x32 | `PLAYER_NOTICE` | 4a g3 | balloon, hoop |
| 0x3D | `AFTER_LOOP` | 4a g2 | the spawners; the argument is the kind's own (colour, tier, wave) |
| 0x3E, 0x3F, 0x40 | `TOUCHED`, `STRUCK`, `SHOT` | 4a g3 | targets; `SHOT`'s argument is the egg's marker |
| 0x45 | mod: `zubbas_nest::zubba::messages::GAME_OVER` (P) | this group | the nest to its zubbas; **Q-5c9-2** |
| 0x49 | `MAP_LOADED` (P1-02) | 4a g2 (N47) | clinker, ordnance storage |
| 0x4F | `DISMISS` (4d L9, W4) where the receiver fades or ends: hoop (fade out), the controllers to their partner ("go away"); mod elsewhere: `clinker::messages::TARGET_HIT` (P) (clinker target to controller), `ordnance_storage::messages::WALKER_STRUCK` (P) (walker to controller) | 4d L9; this group | **Q-5c9-2** |
| 0x52 | `DIALOG_CAMERA` | 5a-5 | saucer |
| 0x56 | mod: `saucer_of_peril::messages::SHOT_MESSAGE_56` (P) (from the pod, the argument the shot's node as for `SHOT_END`) | this group | **Q-5c9-2** |
| 0x59 | `AFTER_LOOP_ALTERNATE` (4a g2, W4; the saucer's own `defer_alternate_message` sends it; replies 3 or 4) | 4a g2 | **Q-5c9-2** (P1-03) |
| 0x57 | `DIALOG_SHOT` (5c-5, provisional) | 5c-5 | balloon, hoop, zubbas: the shell's `show_intro` (low half the text, high half unsigned) |
| 0x77 | `FIRST_PERSON_RAISED` (4d S5, P2-18) | 4d S5 | clinker and ordnance triggers |
| 0x95 | `ACTIVATED` | 4a | every controller |
| 0x96 | `PLAYER_DIED` (4d S5, W4; P1-03) | 4d S5 | zubbas, clinker, ordnance storage |
| 0x98 | `QUIET` (4c g6) | 4c | to the egg that hit (balloon, hoop, saucer target) when its marker has an actor |
| 0x9F | `PARTY_DEFEATED` (global; confirmed by round 2's D4: `ba/sudie.c` broadcasts it on game over when no other party member is left) | `ba/sudie.c` | clinker, ordnance storage |

### 0.5 Shared helpers of the shell (5-0 N-14; Q-5c9-1)

Balloon burst and Hoop Hurry were compared function by function (the
coarse near-copy list, then by reading both):

| Pair (balloon / hoop) | Finding | Form |
|---|---|---|
| `80800704` / `80800C9C` (demonstration step) | the same statements and literals | **F-H1** `demonstration_step`, one function, both aliases |
| `808008F0` / `80800620` (on remove) | the same statements; the sub game sits at another offset | **F-H2** `end_round_on_remove(world, actor, game: &mut SubGame)`, both aliases; per kind a thin hook without alias passes its block's game |
| `80801338` / `808015A4` (multiplayer results) | the same up to the winner search (card 6 / 7); then dialogs, the delay (hoop) | **F-H3** `rank_multiplayer_round(world, board, card) -> Option<i32>` (helper, no original); each kind keeps its function |
| `80800A7C` / `808007A4` (round result) | 5c-6's `finish_round` plus the line's dialog | per kind: `round_result` over `finish_round` |
| `8080066C` / `80800C04`, `80801254` / `80801500`, `8080110C` / `808013F8`, `80800970` / `808006A0`, the activations, the dialog-ended hooks | differ in literals and in calls | copies that differ: per kind |

F-H1 and F-H2 belong to the shell by N-14 ("shared functions are
helpers of the shell"); 5c-6 adds F-H1..F-H3 (P1-05: `5c-6/minigame.md`
F-M31..F-M33, with Chompa's third alias on F-H2); the scratch crate's
`shell_demand.rs` re-exports 5c-6's declarations:

```rust
// subsystems::minigame (5c-6 F-M31..F-M33; Q-5c9-1, P1-05)
/// T-H1. A round result's dialog and its options (the C's out-param, O6).
pub struct ResultDialog { pub dialog: TextId, pub options: i32 }
bundle! { ShellHelperWorld: ActorWorld, ProgressWorld, CoreWorldPlus, TimerWorld, MinigameWorld, SoundWorld, … }
#[doc(alias = "func_80800704_chballoonburst")] #[doc(alias = "func_80800C9C_chhoopswoop")]
pub fn demonstration_step<W: ShellHelperWorld>(world: &mut W, actor: ActorIndex, dialog: i32, answer: i32);
#[doc(alias = "func_808008F0_chballoonburst")] #[doc(alias = "func_80800620_chhoopswoop")]
pub fn end_round_on_remove<W: ShellHelperWorld>(world: &mut W, actor: ActorIndex, game: &mut SubGame);
pub fn rank_multiplayer_round<W: ShellHelperWorld>(world: &mut W, board: &mut Scoreboard, card: CardKind) -> Option<i32>;
```

| Id | Contract |
|---|---|
| F-H1 | answer 1: `defer_message(actor, 1)`, set flag 3; 2: `defer_message(actor, 2)`, set flag 2; 3: set flag 1, `partner` := none; others: nothing. The dialog is not read. |
| F-H2 | the kind's timer (`kind_value`) running → `enable_timer(slot, false)` (`func_800CE88C`, P4-01); the game open (`SubGame::step` ≠ `CLOSED`) → `sub_game_close`. |
| F-H3 | per player (`player_count` read each pass): score := `board.score(i, card)`, the best so far, `set_tournament_score(i, score)`; per player with the best: `board.flash(i, card, 3.0)`; insertion sort descending (the C's order); the jingle 0x16 (`start_track`); the two first equal → `None`; else the first player whose `board.score(k, card)` equals the first (the board re-read per step, no bound) → `Some(k)`. **Domain**: two to four players; with one player the C compares an uninitialised second score [port: outside the domain]. |

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | F-H1, F-H2, F-H3 | 5c-6 | §0.5; 5c-6 adds them (P1-05) | balloon, hoop |
| D2 | `_capod_entrypoint_19` | 4d L1 (`ca/pod`; not in 4d's F3 list) | `main_pod_look_at(&mut self, point: &Vec3)` (**Q-5c9-4**, P2-32: L1 names it so; wave-4 change: work item W-16) | balloon |
| D3 | `_capod_entrypoint_6`, `_gcdialogcamera_entrypoint_6` | 4d L1, L3 (in no owner's plan) | the siblings' names: `main_start_node_camera(track, node, flags)` (5c-5, 5c-1 stand-ins), `focus_on_marker(marker)` (5c-4 heggy C7) (**Q-5c9-4**, P2-32; wave-4 change: work item W-16) | saucer |
| D4 | behaviour bits 18, 20 and 29 | 4a's flag table (P1-17) | neutral `behaviour_bit_18()` / `set_…` with the ordnance trigger's view `entry_checked`, `behaviour_bit_20()`, `behaviour_bit_29()` (**Q-5c9-3**; wave-4 change: work item W-3) | ordnance, zubbas, saucer |
| D5 | the core block's +0x434 (`D_801275C8`) | 4d (interface row 12) | the saucer's score as T3 `score`, a fourth part in `Content::minigames` (**Q-5c9-5**, P2-05, `saucer_of_peril.md`) | saucer |
| D6 | `func_800F49D4` for a player slot with `None`, `enter_first_person` | 4c `Drone::set_on_arrival`, 5a-1's demand | as 5a-1 plans them (no new question) | clinker, ordnance |
| D7 | `_subaddieDll_entrypoint_0` | 4a g3 `kit::util` (in no plan) | neutral `kit_util_entry_0(actor)` (P) in 4a's block; 4a's name wins (**Q-5c9-8**, P2-24; wave-4 change: work item W-6) | saucer |

The other callees are named in their owners' plans: 4a g1 (`set_model`,
`set_model_keeping_animation`, `acquire_shared`, `release_shared`,
`apply_shared`, `standard_pre_draw`, `Actor::set_scale`, `alpha`,
`start_fade_in`, `start_fade_out`, `start_fade_out_and_delete`,
`add_alpha`), 4a g2 (`spawn_at_point`, `spawn_at_actor`,
`spawn_at_short`, `defer_message`, `mark_for_deletion`), 4a g3
(`set_collidable`, `set_target_class`, `count_of_id`, `first_of_id`,
`owner_of`, `lock_players_with`, `release_players`,
`place_players_at_props`, `reset_activity_radius`, `steer`,
`props_of_id`, `props_of_id_and_selector`), 4b (`show_counter`,
`set_counter_value`, `reset_counter`, timers, `snap_player_camera`,
`spawn_intro_text`, `set_map_part`), 4c (`send_interrupt`,
`send_interrupt_with_value`, `_with_word`, `set_control_lock`,
`push_control_mask`, `pop_control_mask`, `set_main_player_control_lock`),
4d (pods, `go_to`, the spline follower `new_spline_follower_block` and
its methods, cutscenes), bt-core (`time::count_down_repeating`,
`step_timer`, `step_timer_or_expire`, the vector and angle functions,
`Rng`), 5a-5 (`is_spawned` for `func_800D0A9C` and `collected_state`
for `func_800D0B68`, P1-24; `spawn_collectible`), 5c-6 (the shell).
The scratch crate's `group::OwnerStandins` stands for the ones its copied
stand-ins lack (not demand).

### 0.7 The group's questions

Q-5c9-1 to Q-5c9-4 are in §11 of this plan; the units continue the
numbers in their plans: Q-5c9-6 (`hoop_hurry.md`), Q-5c9-5, Q-5c9-7 to
Q-5c9-9 (`saucer_of_peril.md`). The group report lists them all.

## 1. Summary

Balloon burst (single player and multiplayer): the **single-player controller** explains the game (with a
demonstration on request), runs a timed round in which balloons of
three colours (one, two or three points) rise and are shot with eggs,
then says the result; the **multiplayer controller** runs the same round
with a scoreboard and names the winner; the **balloon** (third kind)
spins, rises, scores when shot and pops. 31 functions; two of them are
the shell helpers F-H1 and F-H2 (§0.5).

## 2. Contract (ids C)

Data block 0 of both controllers is `BalloonBurstGame` (0x54C bytes,
T2). The controller's `kind_value` is the round's timer slot (0 single
player, 5 multiplayer); `placement_value` the round's seconds and the
target shown; `timer` the spawn period. Flags 0 to 3 are the
demonstration's (flag 0 "a demonstration runs", 1 to 3 "burst the
demonstration balloon of one to three points"): this answers 5c-5's
Q-5c5-5 (flag 0 is set here, in Hoop Hurry and in the Zubbas' nest). The
balloon's local word 4 is its points less one; `kind_latch` is "single
player" (the shared animation, the burst effects), `kind_latch_2`
(P1-17) "multiplayer" (stored, not read in the TU); `kind_value` the controller's
timer slot; `partner` the controller; `target_pitch` the spin speed,
`target_yaw` the rise speed, `timer` the pop. No row has a stop point, a
wrap or a random draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chballoonburst_entrypoint_0`, `_1`, `_2` | – | – | the descriptors: single player (update C3, `follow_path`, empty draw, on-remove C9, first update C2, spawn hook, message C4); multiplayer (C14, `follow_path`, draw C15, on-remove C9, first C13, spawn hook, message C16); balloon (C21, `follow_path`, `draw_with_message_setup`, handlers getter, first C20, spawn hook, message C22) | – | the registry's rows | – |
| C2 | `80800024` (first update) | `kind_value`, block | clear flags 0, 3, 2, 1; `kind_value` := 0; `multiplayer` := false; `sub_game_start(game, NONE)`; `sub_game_hide_timer(0)` | – | – | – | – |
| C3 | `80800098` (update) | state, block, `timer` | **3**: `set_counter_value(0xC1, score, 0)`; `count_down_repeating(timer, next_float_in(0.5, 1.0))` → `defer_message(actor, −1)`; `timer_expired(kind_value)` → result := C11, `set_control_lock_at(main, 2, None)`, `send_interrupt_with_value(main, 0x5F, 0.0)`, state 4. **4**: `sub_game_players_ready` → `sub_game_frame_players(game, 5, 1, 0)`, state 5, `say(marker, result.dialog, result.options, None, 0x22)`. 1, 2, 5, 6, others: nothing | **random**: one draw per frame in state 3 (the argument is drawn before the test) | states 1..6, others; timer expired or not | – | – |
| C4 | `808001FC` (message hook) | block | `DIALOG_ENDED` → C5(high, low); `DIALOG_STEP` → F-H1(high, low); `DIALOG_CHOICE` → C6(high, low), its result; `AFTER_LOOP` → C12(argument); `POD_NODE_REACHED` (0x0E): argument 4 and a partner → `main_pod_look_at(partner's position)`; reply 3 (any argument); `PLAYER_NOTICE` → `say(marker, replay ? 0x1118 : 0x10BE, 0x46, None, 0x22)`, `set_control_lock(main, 2)`; `DIALOG_SHOT` → `sub_game_show_intro(game, low half, high half unsigned)`, its result; `ACTIVATED` → C7. Handled 1, others 0 | the halves as `i16`; the high half of `DIALOG_SHOT` unsigned | each message; argument 4 or not | – | – |
| C5 | `808003C4` (dialog ended) | block, state | 0x10BE / 0x1118: answer > 0 → set flag 0, `say(0x10BF, 0x44)`, `defer_message(actor, 0)`; else `snap_player_camera(main)`, `frame_players(5, 1, 0)`, `say(0xCEC, 7)`; then `unlock_replay_entry(0x68)`. 0x10BF: `frame_players`, `say(0xCEC, 7)`. 0x10C0, 0x10F8, 0x10F9, 0x10FA: `say(0xCEB, 0x46)`. 0xCEB: `set_control_lock(main, 0)`, state 6; replay → answer > 0 `restart_replay_entry` else `leave_replay_entry`, return; else answer > 0 → `go_to(0xE4, 1)`, else `pop_control_mask(main)`, `sub_game_close`; then `send_interrupt_with_word(main, 0x5D, 0)`. 0xCEC: `sub_game_close`, C10. 0x10D2: `sub_game_close`, `set_control_lock(main, 0)`, `start_cutscene(0xE1, 0x22)`. Others: nothing | every `say` with no position and voice 0x22 | the dialogs listed, others; answers ≤ 0, > 0; replay or not | – | – |
| C6 | `8080066C` (dialog number) | `placement_value` | 0x10BE: answer 0 → `placement_value`, else 50; 0x10C0, 0x10F9 → `record(0x80)`; 0x1118: answer 0 → `placement_value`, else `record(0x80)`; others 0 | the record's `i16` widened to `u32` sign-extended (the C) | dialogs, answers 0 and not | – | – |
| C7 | `80800790` (activated) | state, block | `set_map_part(1, 1)`, `(2, 0)`; `push_control_mask(main, 0x77)`. State 1: `sub_game_place_player(actor, 2, 0x320, flag 0x1AE)` → `spawn_intro_text(1)`, `sub_game_run_shot(game, 0, 0x20, None)`; else `frame_players(5, 1, 0)`, `say(0xCEC, 5)`, `set_control_lock(main, 2)`; then `send_interrupt_with_word(main, 0x5D, 1)`, state 2. Other states: `set_control_lock_at(main, 2, None)`, `frame_players(5, 1, 0)`, `say(0xCEB, 0x46)` | `actor` taken as `void *` in the C [D: the same pointer] | state 1, others; placed or not | – | – |
| C8 | `80800704` | – | F-H1 (§0.5) | the first argument K&R-typed as a word [D] | answers 1..3, others | – | the dialog half |
| C9 | `808008F0` (on remove, both controllers) | block | F-H2 with the block's `sub_game` (thin hook `on_remove`, no alias) | – | – | – | – |
| C10 | `80800970` (start the round) | state, flags | `release_players`; state 3; `reset_counter(0xC1, 0)`; `start_timer(kind_value, placement_value as f32, placement_value)`; `enable_timer(kind_value, true)` (P4-01); clear flags 0, 3, 2, 1; `set_music(0xC)`; per player (count read per pass): `send_interrupt(i, 0x69)`, `send_interrupt_with_value(i, 0x5F, −1.0)` | K&R: the second argument (0 or 1, see C18) is not read [D] | – | – | – |
| C11 | `80800A7C` (round result) | score | `finish_round(&ROUND, score)` (jiggy `(0x19, 1)`, record 0x80, target 50); the line's dialog: `Jiggy` 0x10D2, `Record` 0x10C0, `EqualsRecord` 0x10FA, `BelowRecord` 0x10F9, `TargetMissed` 0x10F8, `Replay` 0xCEB; options `line.dialog_options()` | the options through a pointer in the C: returned (O6) | each line | – | – |
| C12 | `80800BE8` (spawn a balloon; 69 lines) | block, partner, the new balloon | point (helper `spawn_point`): flag 0 → the partner's position, or the fixed point (1400, 350, −1400) without one; else **random** x, y, z in that order (±1800, 100..200, ±1800); `spawn_at_point(BALLOON, point, yaw)` with **random** yaw 0..360 truncated; **random** colour roll: < 0.1666 → 0, < 0.5 → 1, else 2; the argument ≠ −1 → that colour; the balloon's points less one := 2 − colour; `kind_latch` := not multiplayer; by colour: `play_animation(4, 3, 2)`, `set_model_keeping_animation(model, 0)`, rise speed 350, 300, 250; partner := the controller; `kind_value` := the controller's; `kind_latch_2` := multiplayer. Flag 0: rise speed 50; `sub_game_run_shot(game, 4, 0xA0, None)`; a forced colour and a partner → C29 on the partner's balloon; partner := the new balloon | **stop point**: the spawn converts the point (4a g2 C4); everything after it stays after it (O9). The spawn re-reads the caller's actor (4a g2 F7 [D]): the port keeps `actor` (an index). A colour outside 0..2 leaves the animation and model unset | demonstration or not; forced −1, 0, 1, 2; roll bands at 0.1666, 0.5; partner or not | – | – |
| C13 | `80800EDC` (multiplayer first update) | block | `kind_value` := 5; `multiplayer` := true; `place_players_at_props(0xA)`; `scoreboard_set_up(board)`; `scoreboard_add_card(board, BALLOONS, 0, 1)` | – | – | – | – |
| C14 | `80800F4C` (multiplayer update) | block, state, `timer` | `scoreboard_update(board)`; **1**: no screen effect and flag 0x6AD clear → `say(0xCEC, 7)`, state 2, return; **3**: `count_of_id(BALLOON)` < 8 → `count_down_repeating(timer, next_float_in(0.5, 1.0) / player_count)` → `defer_message(actor, −1)`; `timer_expired(kind_value)` → C20; **4**: players ready → `frame_players(5, 1, 0)`, `say(result.dialog, result.options)`, state 5 | **random**: one draw per frame while fewer than 8 balloons; the division by the player count as `f32` | states; counts 7, 8 | – | – |
| C15 | `808010D8` (multiplayer draw) | block | `scoreboard_draw(board, list, 1)` | declared `s32` without a return [D: a hook, void] | – | – | – |
| C16 | `8080110C` (multiplayer message hook) | – | `DIALOG_ENDED` → C17(high, low); `DIALOG_CHOICE` → C18, its result; `AFTER_LOOP` → C12(−1) (the argument is not read); `ACTIVATED` → C19. Handled 1, others 0 | – | each message | – | – |
| C17 | `808011A8` (multiplayer dialog ended) | state | 0xCEC → C10 (with the unread second argument 1); 0x10CF, 0x10D0 → per player `send_interrupt_with_word(i, 0x5D, 1)`, `release_players`, state 6, `leave_replay_entry`; others nothing | K&R | – | – | – |
| C18 | `80801254` (multiplayer dialog number) | winner | 0x10CF → winner + 1; others 0 | – | – | – | – |
| C19 | `80801290` (multiplayer activated) | state | `set_map_part(1, 1)`, `(2, 0)`; `set_mesh_effects_enabled_except(0, 0, 0)`; state 1 → `lock_players_with(2, 0)`; per player `send_interrupt_with_word(i, 0x5D, 1)`, `push_control_mask(i, 0x77)` | declared `int` without a return; no caller reads it [D] | state 1, others | – | – |
| C20 | `80801338` (multiplayer results) | block, state | F-H3(board, `BALLOONS`) → `Some(k)`: winner := k, dialog 0x10CF; `None`: 0x10D0; `lock_players_with(0, 0)`; result := (dialog, 6); state 4 | as F-H3 | as F-H3 | – | – |
| C21 | `808015D4` (balloon's update) | rotation, position, state, `timer`, scale | `timer_expired(kind_value)` → `set_collidable(false)`; yaw := `normalize_degrees(yaw + spin × dt)`; y < 2800 → y += dt × rise; else at the top; `alpha` = 255 → `set_target_class(0)`; state 4, 3, 2: flag 3, 2, 1 read; 5: scale := `remap_clamped(timer, 0, 1.4, 0.2, 1.0)`, `set_scale`, `step_timer_or_expire(timer)` → `set_collidable(false)`, `mark_for_deletion`, return. Not popping and (not flag 0 and at the top, or flag 0 and its flag) → C29 | flag 0 is read once at the start | states 2..5, others; y below, at 2800 | – | – |
| C22 | `808017A4` (balloon's message hook) | the controller's block | `SHOT` in states 2..5: the shooter := `owner_of(egg marker)`; points := local + 1; the controller (partner's actor): multiplayer → `board.add_score(shooter, BALLOONS, points)`, else score += points; `show_score(points, shooter, position, 1)`; C23; `set_collidable(false)`; `mark_for_deletion`; the egg's marker has an actor → `send_message(egg, QUIET, 0)`. `RESOURCES_ACQUIRED` / `RELEASED`: latch → `acquire_shared(4)` / `release_shared(4)`. `PRE_DRAW`: latch → `apply_shared(actor, 4, argument)`, else `standard_pre_draw`. Handled 1 (`SHOT` in other states too), others 0 | the argument is a pointer in the C (the egg's marker; the draw's model) | states 1..6 for `SHOT`; latch or not | – | – |
| C23 | `80801948` (burst effects) | latch | `play_pooled_sound(1, positional_sounds, position, burst sound)`; latch → C25(0x771, 2), C25(0x772, 3), C25(0x773, 4), C26, C24; else C25 three times with 2 | – | latch or not | – | – |
| C24 | `80801A10` | – | `run_particle_script(position, position, scale, 8, burst sparkle)` | K&R with the actor as a word | – | – | – |
| C25 | `80801A50` (pieces) | – | `new_emitter(count)` (`func_800B53A4`), `set_asset_type_from(emitter, sprite)`, `func_800BABB8(emitter, position, position, scale, burst pieces)`, `spawn(emitter, count)` | the scale passed as a word read from +0x38 (the same bits) | – | – | – |
| C26 | `80801ABC` | – | `run_particle_script(position, None, scale, 1, burst puff)` | – | – | – | – |
| C27 | `80801AFC` (appear) | latch | latch → `run_particle_script(position, None, scale, 0xE, appear puff)`; `play_pooled_sound(4, positional_sounds, position, rise sound)` | declared `int`, no caller reads [D] | – | – | – |
| C28 | `8080154C` (balloon's first update) | `target_pitch` | **random** `chance(0.5)` → sign, then **random** spin `next_float_in(100, 200) × sign`; `start_fade_in`; `set_target_class(2)`; C27 | two draws, the chance first | sign ±1 | – | – |
| C29 | `80801B6C` (start the pop) | state, `timer` | state ≠ 5 → `timer` := 1.4, `play_animation(5)`, `play_pooled_sound(5, positional_sounds, position, pop sound)` | – | state 5 or not | – | – |

Exceptions to O6/O7: none. O9: C12.

## 3. State (ids T)

- **T1 `BalloonBurstData`** (`Content::minigames.balloon_burst`, ROM,
  read-only): the three pooled-sound records (burst, rise, pop), the
  burst's particle scripts (sparkle, pieces settings, puff) and the
  appear puff. No variables.

## 4. Types (ids T)

```rust
/// T2. Data block 0 of both controllers (R-block).
pub struct BalloonBurstGame {
    pub unread_00: i32, pub score: i32, pub winner: i32,
    pub multiplayer: bool,          // [O1: 0 and 1]
    pub result: ResultDialog,       // +0x10, +0x14
    pub sub_game: SubGame,          // +0x18 (5c-6)
    pub board: Scoreboard,          // +0x30 (5c-6, Q-5c6-1 (a))
}
/// T3. C11's result (O6): the shell's `ResultDialog` (§0.5 T-H1, Q-5c9-1).
pub struct ResultDialog { pub dialog: TextId, pub options: i32 }
/// T4. The controllers' states: WAITING 1, INTRO 2, PLAYING 3, TIME_UP 4, RESULT 5, DONE 6.
/// T5. The balloon's local block (R-local).
pub struct BalloonLocal { pub unread: [u32; 4], pub points_less_one: i32 }
/// T6. The balloon's states: ONE_POINT 2, TWO_POINTS 3, THREE_POINTS 4, POPPING 5.
```

Catalogue: `BalloonBurstData`, `BalloonBurstGame`, `ResultDialog`,
`BalloonLocal`, `states`, `balloon::states`, `names`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chballoonburst_entrypoint_0` | `single_player_info` (with `single_player_entry`) | ported | C1 | fixed |
| F2 | `chballoonburst_entrypoint_1` | `multiplayer_info` (with `multiplayer_entry`) | ported | C1 | fixed |
| F3 | `80800024` | `first_update` | ported | C2 | fixed |
| F4 | `80800098` | `update` | ported | C3 | fixed |
| F5 | `808001FC` | `on_message` | ported | C4 | fixed |
| F6 | `808003C4` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C5 | fixed |
| F7 | `8080066C` | `dialog_number(world, actor, dialog: i32, answer: i32) -> u32` | ported | C6 | fixed |
| F8 | `80800704` | `minigame::demonstration_step` (F-H1) | merged (§0.5) | C8 | fixed |
| F9 | `80800790` | `activated` | ported | C7 | fixed |
| F10 | `808008F0` | `minigame::end_round_on_remove` (F-H2); the hook `on_remove` (no alias) | merged (§0.5) | C9 | fixed |
| F11 | `80800970` | `start_round` | ported | C10 | fixed |
| F12 | `80800A7C` | `round_result(world, actor) -> ResultDialog` | ported (over `finish_round`) | C11 | fixed |
| F13 | `80800BE8` | `spawn_balloon(world, actor, colour: i32)`; helper `spawn_point(world, actor, demonstration: bool) -> Vec3` | ported, helper | C12 | fixed / preferred |
| F14 | `80800EDC` | `multiplayer_first_update` | ported | C13 | fixed |
| F15 | `80800F4C` | `multiplayer_update` | ported | C14 | fixed |
| F16 | `808010D8` | `multiplayer_draw` | ported | C15 | fixed |
| F17 | `8080110C` | `multiplayer_on_message` | ported | C16 | fixed |
| F18 | `808011A8` | `multiplayer_dialog_ended` | ported | C17 | fixed |
| F19 | `80801254` | `multiplayer_dialog_number -> i32` | ported | C18 | fixed |
| F20 | `80801290` | `multiplayer_activated` | ported | C19 | fixed |
| F21 | `80801338` | `multiplayer_results` (over F-H3) | ported | C20 | fixed |
| F22 | `chballoonburst_entrypoint_2` | `balloon::balloon_info` (with `balloon_entry`) | ported | C1 | fixed |
| F23 | `8080154C` | `balloon::first_update` | ported | C28 | fixed |
| F24 | `808015D4` | `balloon::update` | ported | C21 | fixed |
| F25 | `808017A4` | `balloon::on_message` | ported | C22 | fixed |
| F26 | `80801948` | `balloon::burst_effects` | ported | C23 | preferred |
| F27 | `80801A10` | `balloon::burst_sparkle` | ported | C24 | preferred |
| F28 | `80801A50` | `balloon::burst_pieces(world, actor, sprite: i32, count: i32)` | ported | C25 | preferred |
| F29 | `80801ABC` | `balloon::burst_puff` | ported | C26 | preferred |
| F30 | `80801AFC` | `balloon::appear` | ported | C27 | preferred |
| F31 | `80801B6C` | `balloon::start_pop` | ported | C29 | preferred |

31 originals, 31 entry points (F8 and F10 on the shell's helpers, which
carry Hoop Hurry's aliases too). Bundle `BalloonBurstWorld` over
`ActorWorld`, `LocalsWorld`, `ContentWorld`, `ProgressWorld`,
`PlayerWorld`, `TalkWorld`, `TimerWorld`, `SceneWorld`, `SessionWorld`,
`CollectiblesWorld`, `SoundWorld`, `RenderWorld`, `FrameworkWorld`,
`MinigameWorld`, the UI (counters) and the pod (D2).

## 6. The cut

`balloon_burst.rs` (F1 to F21), `balloon_burst/balloon.rs` (F22 to
F31). No function over 80 lines; F13 (69 lines) gets the point helper
(O7: the draws stay in the C's order).

## 7. Idioms

- C4, C16: one `match message` with the C's arms; the halves by 5c-5's
  reading (`(argument >> 16) as i16`, `argument as i16`).
- C5: one `match dialog`; the 0xCEB arm returns early in the replay
  (the interrupt after it is not sent there), as the C.
- C12: `let colour = if forced != -1 { forced } else { roll }` after the
  roll (the roll is drawn either way).
- C21: `can_burst` and `at_top` as Rust locals; the flag read per state
  in a `match` that ends with the do-nothing arm.

## 8. Names (ids N)

N1 `BALLOON` (actor 0x350), `JIGGY` (`CollectibleRef(0x19, 1)`),
`RECORD` (0x80), `TARGET` (50), `ROUND` (`RoundRules`). N2 flags:
`DEMONSTRATION` (0) and its steps 1 to 3, `FIRST_VISIT` (0x1AE),
`RULES_SEEN` (0x6AD). N3 `EXIT_MAP` (map 0xE4, entrance 1), the cutscene
(0xE1, 0x22), replay entry 0x68. N4 texts: `INTRO` 0x10BE,
`INTRO_REPLAY` 0x1118, `DEMONSTRATION` 0x10BF, `READY` 0xCEC, `PLAY_AGAIN`
0xCEB, `JIGGY_WON` 0x10D2, `NEW_RECORD` 0x10C0, `MISSED` 0x10F8,
`BELOW_RECORD` 0x10F9, `EQUALS_RECORD` 0x10FA, `WINNER` 0x10CF, `DRAW`
0x10D0. N5 `MULTIPLAYER_BALLOONS` (8), `TOP` (2800), the controller's
counter 0xC1, the interrupts 0x5D, 0x5F, 0x69, the control mask 0x77.

## 9. For the specification and the adapter

- `BalloonBurstGame` as a `[[state]]` block of 0x54C bytes (fields at
  +0x04 to +0x30; the sub game and the board by 5c-6's layouts).
- C3, C12, C14, C28: the random draws in order (`EngineWorld::rng_mut`).
- C6: records with bit 15 set (the sign extension).
- C12: spawn points outside the `i32` range (O9), colours outside 0..2.
- F-H3: one player is outside the domain.

## 10. Considered and rejected

- Merging balloon burst and Hoop Hurry into one module over a parameter
  record (5c-7's form for its twins): 5-0 N-14 says copies that differ;
  the pairs differ in calls (the hoop's slots, its abilities mode, its
  health display), not only in literals. Only the exact pairs are
  shared (§0.5).
- `Option<Colour>` for C12's argument: the value comes from the message
  argument (O5) and is tested twice; `−1` stays as the module's
  constant `RANDOM_COLOUR`.
- C20 without F-H3: the hoop's copy is the same up to the card; one
  helper keeps the sort and the search in one place.

## 11. Open questions

- **Q-5c9-1 (against 5c-6; 5-0 N-14).** Balloon burst and Hoop Hurry
  share two functions exactly (F-H1, F-H2) and a third up to the card
  (F-H3); 5c-6's plan lists only `finish_round`. Options: (a) the three
  as helpers of `subsystems::minigame` (5c-6 adds them; the aliases of
  both TUs on F-H1 and F-H2); (b) in `balloon_burst`, Hoop Hurry calls
  them there; (c) four copies. Recommended (a) (N-14's words).
  **Answered (2026-12-12, P1-05):** (a) 5c-6 adds F-H1, F-H2 (three
  aliases with Chompa's on-remove) and F-H3 to `subsystems::minigame`
  (its F-M31..F-M33); `shell_demand.rs` re-exports them.
- **Q-5c9-2 (messages; with Q-5c5-4).** The group adds provisional
  per-receiver names for 0x05 (`EXPLODED`, `DETONATE`), 0x0A (`WARN`),
  0x45 (`GAME_OVER`), 0x56 and 0x59 (the saucer's), and uses 0x4F
  (`DISMISS`, 4d L9) for four meanings (hoop fade-out, clinker target
  hit, walker defused, the controllers' partner). 0x0D and 0x0E carry
  two provisional names each (5c-5 / 5b-6, 5c-5 / 5b-2). Recommended:
  per-receiver constants (5c-5's recommendation), 0x4F kept as `DISMISS`
  where the receiver ends a shot or fades, and own names elsewhere.
  **Answered (2026-12-12, P1-01):** module constants by P1-01's rule
  (0x05, 0x0A, 0x0D, 0x45, 0x56 and 0x4F's two non-fading meanings as
  `TARGET_HIT`, `WALKER_STRUCK`), `DISMISS` where the receiver fades,
  0x0E `POD_NODE_REACHED`, 0x59 4a g2's `AFTER_LOOP_ALTERNATE` (§0.4).
- **Q-5c9-3 (against 5-0, P3-19).** Behaviour bit 18 (the ordnance
  storage's trigger: checked once), bit 20 (the Zubbas' demonstration
  zubba; the saucer sets it outside the first-person view) and bit 29
  (the saucer's smoothing latch; 5c-3's Q-5c3-8 asks for it too) have no
  view. Options: (a) neutral accessors (`behaviour_bit_18`,
  `behaviour_bit_20`, `behaviour_bit_29`) in 4a's flag table; (b)
  private views of the modules. Recommended (a) with the planned names
  `entry_checked` (bit 18), `behaviour_bit_20` and `behaviour_bit_29`.
  **Answered (2026-12-12, P1-17):** (a) 4a's neutral accessors by
  position `behaviour_bit_18`, `behaviour_bit_20`, `behaviour_bit_29`
  (wave-4 change: work item W-3); `entry_checked` is the ordnance
  trigger's private view of bit 18.
- **Q-5c9-4 (demand on 4d).** `_capod_entrypoint_19` (balloon burst: the
  pod looks at a point), `_capod_entrypoint_6` and
  `_gcdialogcamera_entrypoint_6` (saucer) are in no owner's plan.
  Planned as `main_pod_look_at(point)` and, for the saucer, the
  siblings' names `main_start_node_camera(track, node, flags)` (5c-5,
  5c-1) and `focus_on_marker(marker)` (5c-4); the owner names them.
  **Answered (2026-12-12, P2-32):** as planned: 4d L1 names the pod's
  entries `main_pod_look_at(point)` and takes the siblings' names for
  `_capod_6` and `_gcdialogcamera_6` (wave-4 change: work item W-16).

## 12. Checks

- [x] every function has a row and an F id (31)
- [x] stop points: C12 (O9)
- [x] random draws named in order (C3, C12, C14, C28)
- [x] raw values named (halves, the unsigned high half, the sign
      extension, the K&R arguments, the missing returns)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/balloon_burst.rs`,
      `src/balloon_burst/balloon.rs`, `src/shell_demand.rs`); `cargo
      check` passed

## Group report (5c-9, 2026-11-22)

**Done.** Six units, 224 functions, all planned; every TU read in full;
declarations compiled (`workers/p5/g5c9`, `cargo check` passes).

### Per unit

| Unit (plan) | Planned | Merged | Split (helpers) | Deferred | Dropped | O6/O7 exceptions | Stop points (O9) | Random draws |
|---|---|---|---|---|---|---|---|---|
| [`balloon_burst.md`](balloon_burst.md) | 31 | 2 (F8 → F-H1, F10 → F-H2) | F13 (`spawn_point`) | 0 | 0 | none | C12 | C3, C12, C14, C28 |
| [`hoop_hurry.md`](hoop_hurry.md) | 31 | 2 (F14 → F-H1, F9 → F-H2) | F15 (three helpers) | 0 | 0 | none | C13 | C4, C13, C15, C22 |
| [`zubbas_nest.md`](zubbas_nest.md) | 31 | 0 | F2, F14 (one helper each) | 0 | 0 | none | C7 | C5, C9, C10 |
| [`clinker.md`](clinker.md) | 27 | 0 | 0 | 0 | 0 | none | C9, C20 | none |
| [`ordnance_storage.md`](ordnance_storage.md) | 46 | 0 | 0 | 0 | 0 | none | C26, C36 | C8, C17, C23, C24, C36, C40 |
| [`saucer_of_peril.md`](saucer_of_peril.md) | 58 | 0 | F32, F39 (four helpers each) | 0 | 0 | none | C6, C43 | C37, C42 |

Merged: F-H1 and F-H2 are one function each for balloon burst and Hoop
Hurry, planned as helpers of the shell (5c-6; §0.5, Q-5c9-1); F-H3 is a
helper without an original that both use. No original is deferred or
dropped; dropped are only results and arguments no one reads (each
row's "Raw values").

Questions by unit (one line each; full text in the plan named):

- balloon burst (§11 here): **Q-5c9-1** the shell helpers F-H1..F-H3
  (against 5c-6, N-14); **Q-5c9-2** per-receiver message names (with
  Q-5c5-4); **Q-5c9-3** views of behaviour bits 18, 20, 29 (against 5-0
  P3-19); **Q-5c9-4** pod and dialog-camera entries in no owner's plan
  (`_capod_entrypoint_19`, `_6`, `_gcdialogcamera_entrypoint_6`).
- Hoop Hurry: **Q-5c9-6** the pass test's stale side (the stack slot);
  Q-5c9-1.
- Zubbas' nest, clinker, ordnance storage: Q-5c9-2, Q-5c9-3 only (no new
  ids).
- saucer: **Q-5c9-5** the course score in the core block +0x434 (against
  4d row 12); **Q-5c9-7** the shot helpers in heggy's shape, not 5c-5's
  `dialog_shot` (against 5c-5 §0.5, with 5c-4); **Q-5c9-8**
  `_subaddieDll_entrypoint_0` in no plan (demand on 4a g3); **Q-5c9-9**
  the target's local words 3..6 written and never read (against 5-0
  §3.2); Q-5c9-2..4.

Not checked (each unit's §9): the [D] cases were checked in the compiled
original where they decide a value (clinker C18, hoop's calls without
arguments, saucer C10 and C39); the others (K&R calls whose extra
arguments are not read, `int` functions whose result no caller reads)
are from the C and the callers only. The saucer's event tables were
checked for their domains by a script (ranges only). The stand-ins are
copies of the owners' plans, not their code: a signature the owner
changes after its plan is not seen.

### For the group

- **Shared types:** `group::messages` (the owners' ids and the group's
  provisional ones, §0.4), `group::bits` (behaviour bits 18, 20, 29,
  territory bit 0), `ResultDialog` (balloon, hoop; the shell's T-H1),
  the stand-ins `SteerResult` (4a g3, ordnance), `AnimationId` (4a g1,
  saucer), `SplineFollower` (4d L8, saucer). No unit declares a type
  another unit uses beyond these.
- **Questions against the interface plan (5-0):** Q-5c9-3 (behaviour
  bits without a view), Q-5c9-9 (the target's local words); against
  5c-6 (round 1): Q-5c9-1; against wave 4: Q-5c9-4 (4d L1, L3), Q-5c9-5
  (4d row 12), Q-5c9-8 (4a g3); against siblings: Q-5c9-2 (with
  Q-5c5-4), Q-5c9-7 (5c-5 §0.5, 5c-4 heggy).
- **Consistency with 5c-5's `dialog_shot` and 5c-2's extension:** no
  unit of this group has the traders' shape; only the saucer has shot
  helpers, and they are heggy's (Q-5c9-7). Balloon burst, Hoop Hurry and
  the Zubbas' nest answer 5c-5's `DIALOG_SHOT` through the shell's
  `show_intro`.
- **Notes for other groups:** the Zubbas' nest, clinker and the saucer
  read `func_800D0A9C` (`is_spawned`, P1-24) as "given" (support for Q-5a5-1); balloon burst,
  Hoop Hurry and the Zubbas' nest set and clear progress flag 0 ("a
  demonstration runs"), which answers 5c-5's Q-5c5-5 (flag 0 is set).

### The cut

| Unit | Modules (`bt_game_content::subsystems::minigame::…`) | TU | Functions | Lines (C) |
|---|---|---|---|---|
| balloon burst | `balloon_burst` (21), `balloon_burst::balloon` (10) | `ch/balloonburst.c` | 31 | 936 |
| Hoop Hurry | `hoop_hurry` (31) | `ch/hoopswoop.c` | 31 | 959 |
| Zubbas' nest | `zubbas_nest` (16), `zubbas_nest::zubba` (15) | `ch/waspnestgame.c` | 31 | 968 |
| clinker | `clinker` (27) | `ch/clinker.c` | 27 | 704 |
| ordnance storage | `ordnance_storage` (46) | `ch/tnt/mineshoot.c` | 46 | 1,283 |
| Saucer of Peril | `saucer_of_peril` (47), `saucer_of_peril::target` (11) | `ch/flysaucer.c` | 58 | 2,091 |

Plan paths: `claude-workspace/wave5/plans/5c-9/` `balloon_burst.md`
(with §0 and this report), `hoop_hurry.md`, `zubbas_nest.md`,
`clinker.md`, `ordnance_storage.md`, `saucer_of_peril.md`. Scratch
crate: `workers/p5/g5c9/src` (one file per unit, `group.rs`,
`shell_demand.rs`, the copied stand-ins).

### §3 documents read

- Stage F's record (`wave4/STAGE_F_RECORD.md`) and 5-0's interface plan
  (`wave5/plans/INTERFACE.md`) in full, with the author's answers; 5c-6's
  four plans (`minigame`, `sub_game`, `scoreboard`, `score_popup`) in
  full; 5c-5's §0.5 and the rows of its helpers, 5c-2's Q-5c2-1, 5c-4's
  heggy rows (C5 to C8).
- Per unit: wave 5 has no per-unit dossiers; the survey rows and the
  mapping's entries of the six TUs (`summary`, `evidence`, `rust_notes`,
  `open_questions`, `asm_review`, via `tools/tus.py full`); the C of
  every function in full; callers outside the group where an argument's
  domain needed it.
- `ARCHITECTURE.md`: the minigame shell's and several-kinds-per-TU
  patterns (§4.12, §4.14) and the decision log, as named.
- `PORTING_GUIDE.md` §3 and §6 to §8; the rules they cite in `RULES.md`
  (looked up by id, `tools/rules.sh`).
- `VERIFICATION.md` §3 and §4; `REVIEW_CRITERIA.md` §4 and §5.
- The existing Rust: the snapshot's crates and `mapping/types.toml` by
  grep (`tools/alias.sh`, `lk.sh`, `lk2.sh`); wave 4's plans by grep of
  the callees, read in their rows.

### Not done

Nothing of the scope. Open for the coordinator: the nine questions
above (Q-5c9-1 to Q-5c9-9); each is planned on its recommended or stated
assumption.
