# Plan: `actors::enemies::ai::{walker, walker::params, walker::common}` (from `su/coaster.c`, `su/coaster/data.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

> **PROGRESS NOTE (group planner 5b-1; a resumed run starts here)**
>
> - **State (2026-11-16):** all six plans of the group are written; the
>   declarations of all six are in `workers/p5/g5b1/src` and `cargo check`
>   is clean against the snapshot (`af49620`). Nothing of the scope is left
>   out; what was read thinner than the planner brief asks is in §12 of
>   each plan and under "Not read" below.
> - **The cut into units** (169 functions, 5,845 lines by the mapping's sums):
>
> | Unit (plan) | Rust modules | From | Functions | Lines of C |
> |---|---|---|---:|---:|
> | `walker.md` (this plan) | `ai::walker`, `ai::walker::params`, `ai::walker::common` | `su/coaster.c`, `su/coaster/data.c` | 46 | 1,633 |
> | `walker_hit.md` | `ai::walker::hit`, `ai::walker::input_control` | `su/coaster/hit.c`, `player.c` | 15 | 633 |
> | `flyer.md` | `ai::flyer` | `su/coaster/fly.c`, `flydata.c` | 32 | 1,426 |
> | `walkers.md` | `enemies::{bigfoot, pirate, warrior}` (D-W5-58), `enemies::goblin`, `enemies::fairground_worker`, `enemies::tdl_dinosaur` | `ch/bigfoot.c`, `ch/lagoon/pirate.c`, `ch/warriorbaddy.c`, `ch/factory/goblin.c`, `ch/fair/groundworker.c`, `ch/dino/coaster.c` | 23 | 611 |
> | `hillbilly.md` | `enemies::hillbilly`, `enemies::baddy_2d`, `enemies::hillbilly::burrowing` | `ch/hillbilly.c`, `ch/2dbaddy.c` | 28 | 923 |
> | `flyers_minions.md` | `enemies::{lil_terry, zubba, fire_imp}` (D-W5-58), `bosses::hag1::minions::{fly, ground, spawner}` | `ch/lilterry.c`, `ch/zubba.c`, `ch/fire/imp.c`, `ch/digger/{fly,ground,groundgen}.c` | 25 | 619 |
>
>   Order of porting: this unit, then `walker_hit.md` (the two call each
>   other: the porter of this unit declares the three entry points of the
>   hit module it calls as `todo!()` and the second unit fills them), then
>   `flyer.md`, then the three member units in any order.
> - **Answers applied (2026-11-18):** P2-157 (`MoveResult`'s bits:
>   `BUMPED_ACTOR` 0x2, `ROUTE_BLOCKED` 0x4; C10's test of 0x4 and the
>   flyer's C13 read so), P2-158 (the 0x4D handlers checked: they do not
>   write `Motion`), P2-159 (`Motion::vertical`), P2-160 (5-0's R-motion),
>   P2-161 (`eggs::common::previous_position`, `eggs::common::last_move`), P2-163
>   (`start_shake_at(axis, amplitude, decay, position)`), P2-116
>   (`hit_player_damage`), P2-09 (`set_bounce_angle`), P1-17 (the
>   accessors' home). The porter confirms in `oracle_build/us` that the
>   walker's and the flyer's masks test bit 0x4 (the planner's reading;
>   APPLY_DECISIONS #22). Open: none of
>   the catalog's. `cargo check` clean (`workers/p5/g5b1`).
> - **Answers applied (2026-12-12):** wave 5's catalog
>   (`wave5/QUESTIONS_W5.md`): P2-18 (Q-5b4-4, `flyers_minions.md` T3);
>   P1-03's rows for this group's messages (0x01, 0x02 and 0x4D module
>   constants `ai::walker::messages::{WOKEN, LEFT_BEHIND, FELL_OUT}`, as
>   5b-2..5b-4 already import them; the others as this plan names them);
>   P4-09's line at each place of messages 1 and 2. Open: the names of
>   messages 1 and 2 (settled with 6-3, P4-09).
> - **Wave-4 answers applied (2026-12-13, round 2):** §E and §E2 of
>   `wave4/QUESTIONS_W4_W5.md` and the 2026-11-18 entries (P1-17,
>   P2-158, P2-160, P3-19, P3-20) under Q-5b1-1, -2, -4, -6, -8, -9,
>   -14, -17..-21; T14 names L9's `IceChunksRef`. §E leaves Q-5b1-3,
>   -5, -7, -10..-13, -15, -16 to the plan check (unanswered).
> - **Block type by actor id (2026-12-13, round 2's D7):** kind 0x112
>   is the warrior; its block type is `Walker` (`walkers.md` §3).
> - **Read in full:** the two briefs, `planner_brief.md`, 5-0's
>   `INTERFACE.md`, `QUESTIONS_W4_W5.md`; the mapping entries of the 20 TU
>   parts; the C of all 169 functions (the 20 TUs whole, the data
>   initialisers skipped: `scripts/rd.py` hides them); of the callees
>   `core2/1EE4270.c` lines 545 to 960 (the move steps), eleven single
>   functions of `core2/1EE27C0.c`, `1EE5DF0.c`, `1EDDC40.c`, `1EE7080.c`,
>   and `chnewfreezy_entrypoint_0` (the reader of message 0x38); of 4a:
>   `INTERFACE.md` §2 and §4, `g3/navigation.md` whole,
>   `g3/damage_targets.md` §0, and the function tables (§5) of all
>   fourteen group plans; the snapshot's `kind.rs`, `messages.rs`
>   (heads), `flags.rs` (the views), `world.rs` (the traits).
> - **Not read:** `STAGE_F_RECORD.md` beyond three greps; the interface
>   plans of 4b, 4c and 4d beyond greps for this group's callees and 4d's
>   §5.2.1 (the trait declarations); ARCHITECTURE, PORTING_GUIDE,
>   VERIFICATION, REVIEW_CRITERIA (the planner brief's rules O1 to O14 and
>   5-0's §3 were taken as their distillate); `mapping/types.toml` was not
>   grepped (the crates were, through `scripts/ported.py`). No function was
>   checked against the assembly; the places where the decompilation is
>   unsure are marked [D] and listed in §12.
> - **Scripts** (`workers/p5/g5b1/scripts`): `mygroup.py [full [substr]]`
>   (the group's mapping entries), `rd.py <path[:from[-to]]>…` (C with the
>   data initialisers hidden), `callees.py` (the group's callees with the
>   first plan row that names each; output `callees.out`), `rows.py <plan>
>   <regex>` (table rows of a 4a plan), `ported.py <original>…` (the
>   snapshot's item with that alias). Shell lines go into a file and run
>   as `wsl bash <file>`: quotes do not survive `wsl bash -lc` from
>   PowerShell.

## 0. For the whole group (read with every plan of 5b-1)

### 0.1 The pattern

The group is 5-0's family N-8, form **R-lib with R-embed**: the library
is `actors::enemies::ai` (the **walker** and the **flyer**, N25); every
kind built on it is a **member** with a descriptor of its own whose slots
hold the library's hooks or the member's hooks that call them.

- **The library's part** of an actor is the first 0x1C bytes of **data
  block 0**: `Walker` (T21) or `Flyer` (T23). A member with data of its
  own behind the part declares a state that holds the part and implements
  `Embeds<Walker>` (`Hillbilly`, `Baddy2d`) or `Embeds<Flyer>`
  (`FireImp`); the other members use the part itself.
- **Every library function is generic over the world and the host's
  state** (R-embed): `fn f<W: WalkerWorld, S: WalkerHost>(world: &mut W,
  actor: ActorIndex, …)` with `WalkerHost: Embeds<Walker> + Default`
  (a blanket trait). `S` is in no argument, so every call names it:
  `walker::update::<W, Hillbilly>(world, actor)`; inside the library
  `request_state::<W, S>(…)`. Functions that do not touch the part have
  `W` only. Q-5b1-1 asks for a form without `S`.
- **The local block** (+0x18, 0x20 bytes) of every walker and flyer is
  `Motion` (§0.3): the eight floats the move steps of
  `subsystems::physics` read and write. The library and the members reach
  it with `local_mut::<W, Motion>`; around a move it is copied out, passed
  and stored back (R-local's exception, 4a §4.6).
- **The expression** is in data block 1 (4a group 1's slot;
  `common::EXPRESSION_SLOT`).
- **States** are constants of `AnimationIndex` in `walker::state` and
  `flyer::state`; a member's own states start at
  `walker::state::FIRST_OF_MEMBER`. A `match` on the state number ends
  with `_ => {}` (the original's `switch` without a case does nothing;
  Q-5-9: the specification runs all 64 values).
- **A state change of the walker is asked for by a message to itself**
  (`request_state`, `Message::STATE_REQUEST`): the member's message hook
  decides, the library's default accepts. That message's argument is
  `StateRequest` (state and `ChangeReason`), packed by `to_argument` and
  unpacked by `from_argument` in exactly these two places.
- **Hooks in the descriptors** (the association is read from the C that
  defines each descriptor, 4b's R-hook): update +0x0C, alternative update
  +0x10 (the standard path hook), draw +0x14, remove +0x28, the handlers
  +0x2C, first update +0x34, spawn +0x38 (the standard value), message
  +0x40, the respawn table +0x44 (data).
- **The handlers** (Q-5-6 (a)): `walker::hit::hit_handlers::<W, S>()` and
  `flyer::hit_handlers::<W, S>()` return `MarkerHandlers<W>`; each member
  kind lists the table of its host state with its entry. The hook's third
  parameter is 4d's `HitMatch` (4d §5.2.3 row 4), not 4a's `HitKind`.
  On main (plan check 2026-12-22) a descriptor's +0x2C is
  `handlers: Option<HandlersRef>`, a place in `bt_game_content::handlers`
  that `bt_game` fills with the table (the switch library's
  `SWITCH_TOGGLE` … are the pattern). A table generic over `S` is one
  table per host state, so each pair (table, host state) needs a place
  of its own. Allocated (D-W5-59): 9 `WALKER_HIT` (`Walker`; also 5b-4's
  ground minion and 5b-8's warrior), 10 `HILLBILLY_HIT`, 11
  `BADDY_2D_HIT`, 12 `FLYER_HIT` (`Flyer`), 13 `FIRE_IMP_HIT`; each
  member unit adds its constant to `bt_game_content::handlers`.

### 0.2 Flag views and fields this group names or needs (R-bit, L1)

Aligned with main at the plan check (2026-12-22, `PC_5b-1.md` §4). Main
names a bit of a kind's own meaning by its storage (D-W5-9, D-W5-8): the
walker's module wraps such an accessor in a **private** view named by
its meaning (the names in the C rows below, `alert`, `suspended`,
`notice_delay`, `leash_from_placement`, `contact_shape`, `part_dropped`,
are those private views). "Missing" items are listed in `PC_5b-1.md` §5
and are added by this unit (the first user) in the core's `flags.rs`.

| Where | Bits | Main's accessor (the private view over it) | Owner | Decided on by |
|---|---|---|---|---|
| lifecycle +0x64 | 24 | `LifecycleFlags::lifecycle_bit_24`, `set_lifecycle_bit_24` (private view `alert`) | on main (PS-1) | the flyer (after a swoop: patrol or return); written by the walker's messages 3, 4, 0x2B, its death, the ground minion |
| | 25 | **missing**: a view of bit 25 (the flyer's `flying`; `flyer.md` §4) | this unit adds it (`PC_5b-1.md` M5) | the flyer |
| | 20 | `kind_latch()`, `set_kind_latch(bool)`: a bit each kind uses for one purpose of its own; a kind wraps it in a private named view | on main (D-W5-8) | the ground minion ("has landed"), the 2D baddy ("was collidable"), the dinosaur ("slope taken") |
| | 30, 29, 31, 16 | `chases`, `player_driven`, `blocks_routes`, `visible` | on main | used |
| | 28..27 | `controller()`, `set_controller(usize)` | on main | input control |
| ids +0x6C | 8..0 | `ActorIds::kind_value`, `set_kind_value` (nine bits) (private view `notice_delay`: frames until the walker may notice the target again; the setter keeps nine bits, **wrap**) | on main (PS-1) | `look_for_target`, the hit handlers, two members |
| | 31..21, 20..9 | `placement()`, `actor_id()` | on main | used |
| territory +0x70 | 15..10, 31..25, 9..4 | `kind_state`, the territory group and volume | on main | used |
| behaviour +0x74 | 24 | **missing**: `BehaviourFlags::burning()`, `set_burning(bool)` (D-W5-61: a meaning, since the fire code sets, tests and clears it as burning; `clear_deletion_bit` clears it) | this unit adds it in the core | the walker's update, states 6, 11, 18; the hillbilly |
| | 15..7 | `placement_value()` | on main | `set_leash` |
| | 3..0 | `draw_mode()` on main; **missing**: its setter `set_draw_mode` | this unit adds it (`PC_5b-1.md` M6) | used (values 1 and 2) |
| presentation +0x78 | 2 | `PresentationFlags::presentation_bit_2`, setter (private view `suspended`): the walker, the flyer, their handlers and two members do nothing while it is set; deletion clears it (`clear_deletion_bit`) | on main (PS-1); Q-5b1-7 | `walker::update`, `flyer::update`, the three handlers of the walker |
| | 5 | `PresentationFlags::overlay_resident` (private view `leash_from_placement`; main's props loader sets it with `placement_value` for every actor placed from a node prop) | on main; Q-5b1-5 | `set_leash`, the warrior |
| | 3 | `bounces()` | on main | the flyer's `look_for_target` |
| activity +0x7C | 12 | `drawn_this_frame()` | on main | the hillbilly, the fairground worker |
| components +0x94 | 16 | `set_shadow_at_spawn(bool)` | on main | the fairground worker (setter only) |
| actor +0x14 | bit 19 | `collision_filter: u32` (field); constant `AI_DRIVEN` (provisional, private to `ai::walker::common`) | this unit | set and cleared by the walker and the flyer; read by the casts |
| actor +0x58 | – | `timer` | on main | used |
| actor +0x5C | – | `health: [u8; 3]` | on main | the two hit handlers |
| actor +0x5F | – | `loop_sound: Option<SourceId>` | on main | `walker::hit` |
| marker +0x18 | 4..1 of the flags | `Marker::contact_kind() -> u32`, `set_contact_kind` (private view `contact_shape`) | on main (PS-1) | `walker::hit::on_hit` |
| marker +0x28 | 13 | `MarkerPacked::marker_bit_13`, `set_marker_bit_13` (private view `part_dropped`) | on main (PS-1) | the hillbilly |

### 0.3 Demand on the earlier plans (R-up), as main has it

Aligned with main at the plan check (2026-12-22). The left column is
what this group calls; the right column is main's item (name, owner,
signature). Under rule 19a a callee whose item is bound inside
`ActorWorld` is called directly; any other is a method of the unit's
narrow services trait with the item's exact name and signature, and
where an existing trait (`HitWorld`, `SoundWorld`, `PlayerWorld`,
`EffectsWorld` …) already has the callee, the method keeps that trait's
name and signature.

| Original | Main's item | Used by |
|---|---|---|
| the local block | `bt_game_core::subsystems::physics::steps::Motion` (`anchor`, `speed`, `velocity`, `vertical`); **missing**: `impl KindState for Motion {}`, which this unit adds in the core (`steps.rs`; D-W5-60: no kind-local copy type) | all units |
| `func_8010B990` | `PhysicsWorld::move_actor(actor, &mut Motion, MoveSteps) -> MoveResult` (`steps.rs`), `MoveResult::{BUMPED_ACTOR, ROUTE_BLOCKED, LANDED, HIT_WALL}` | walker, flyer, input control |
| `func_8010BA80` | `move_actor_or_stay(actor, &mut Motion, MoveSteps, undo_on: MoveResult) -> MoveResult` | walker |
| `func_8010AA54` | `last_wall_normal() -> Vec3` | walker |
| `func_8010D6E0`, `func_8010D690` | `physics::push_out::push_players_out_of_sphere(world, actor, centre, lift, radius)`, `push_players_out_of_actor_sphere(world, actor)` | walker, flyer |
| `_chbounce_entrypoint_3`, `_2`, `_5` | `HitWorld::set_bounce_yaw(f32)`, `set_bounce_angle(f32)`, `start_bounce(row: usize, actor)` | walker hit |
| `_glhittableDll_entrypoint_7`, `_10` and the others | `CombatWorld::hit_knock_back`, `hit_reward`, `hit_health_counter`, `hit_player_damage`, `hit_damage` (each over `HitMatch`) | both hit handlers |
| `func_8010A430` | `CombatWorld::drops_reward(actor) -> bool` | both hit handlers |
| `_chfreezy_entrypoint_1` | `HitWorld::freeze_actor(actor, point: &ShortVec3)` | both libraries, three members |
| message 0x38's reply | `subsystems::combat::freeze::chunks::{IceChunks, IceChunkRow, IceChunksRef}`, `ReplyRef::IceChunks(IceChunksRef)`; `IceChunksWorld::ice_chunks(list)` resolves a list (`bt_game` numbers the lists) | both libraries, three members |
| `func_80109600`, `func_8010965C`, `_chflamer_entrypoint_1`, `func_800B4470` | `HitWorld::spawn_hit_sparks(actor, Option<MarkerId>)`, `effects::spawn_custom_hit_sparks` (free function), `HitWorld::set_on_fire(victim, Option<MarkerId>)` (also `EffectsWorld`), `EffectsWorld::spawn_debris(DebrisBurst)` | hit handlers, the spawner |
| `func_800EB860`, `func_800EB874` | `HitWorld::set_prop_filter(filter, argument)`, `clear_prop_filter()` | both hit handlers |
| `_chbaddiesetup_entrypoint_5` with the bouncing hook | `HitWorld::queue_reward_spawn(words: [u32; 5])` | both hit handlers |
| `func_800EC708`, `func_800EC398`, `func_800EC370`, `func_80106790` | `HitWorld::marker_radius`, `marker_position`, `marker_short_position`, `actor_of_marker` | hit handlers |
| `func_800F5D70` | `PartyWorld::velocity_of(player) -> Vec3` | hits, flyer |
| `func_800F70EC`, `func_800F6C1C` | `HitWorld::can_attack(player)`, `attack_counts(player)` | hits |
| `func_800F6478`, `func_800F5C94` | `PlayerWorld::is_noticeable(player)`, `LifecycleWorld::movement_class(player) -> MovementClass` | walker |
| `func_8009032C` | `PlayerWorld::main_player_learn_ability(AbilityId)` | dinosaur |
| `func_8008FB10` | `player::api::main_player::main_player_push_out_of_cylinder(world, centre, top, bottom, radius) -> bool` (main's reading; the plan's "carried shadow" was a guess) | ground minion |
| `func_800F5BF0` | `PlayerWorld::add_aim_offset(player, &mut Vec3) -> f32` | flyer (Q-5b1-15) |
| `_suegg_entrypoint_18`, `_19` | `abilities::eggs::common::previous_position`, `last_move` (free functions over `EggActorBounds`) | hit handlers, flyer |
| `func_800E1610` | `camera::shakes::start_shake_at(world, axis, amplitude, decay, &Vec3) -> ShakeRef` (as `TntServices::start_shake_at`) | `walker::hit::stomp` |
| `_gcdialogcamera_entrypoint_3`, `_5` | `dialog::camera::set_shot_scaled(world, &[f32; 4], scale)`, `set_shot_direction(world, &Vec3)` (as `SignpostServices::set_shot_scaled`) | the dinosaur |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` (lower crate; a services method of the unit) | walker |
| `func_800C4104`, `func_800C4350` | `SoundWorld::play_positional_sound_muffled_underwater(sound, pitch, volume, &Vec3, near, far)`, `SoundWorld::run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId>` | walker, hit, minions |
| `func_800BEF00`, `func_800CC338` | `map_segment_hit` (spatial map query), `territory_volume_at` (zones) | flyer, spawner, walker |
| – | **missing**: `block_part::<W, S, P>(world, actor, slot) -> &P`, `block_part_mut` in `bt_game_core::actors::framework`, re-exported by `bt_game_content::kind` (Q-5b1-4, answered; `PC_5b-1.md` M1) | both libraries |
| – | `kit::route::SteerOptions` has `AVOID_PLAYER` 0x1, `AVOID_ACTORS` 0x2, `IGNORE_VOLUMES` 0x100, `FIND_OBSTACLE` 0x800, `SWAP_HEADINGS` 0x4000; no bit for 0x1000: the walker passes `Some(&anchor)` instead (Q-g3-13); the callers' words 0x2, 0x102, 0x802, 0x4000, 0x4802, 0x5802 are expressions of these | walker |
| messages | the catalogue (`messages.rs`): `POSSESSED` 1, `RELEASED` 2, `STAND_DOWN` 3, `STAND_TO` 4, `RESOURCES_ACQUIRED` 0x29, `RESOURCES_RELEASED` 0x2A, `BURNING` 0x2B, `DIALOG_ENDED` 0x2E, `ICE_CHUNKS` 0x38, `AFTER_LOOP` 0x3D, `FELL_OUT` 0x4D, `HIT_REPLY` 0x50, `DIALOG_AIM_YOURSELF` 0x52, `RESPAWN_STATE` 0x8F, `LOOK_ANGLES` 0x94, `ACTIVATED` 0x95; **missing**: 0x42 `STATE_REQUEST`, 0x9A `BEAT`, 0xB6 `STOMPED` (added to the catalogue in numeric order by this unit, D-W5-35; `PC_5b-1.md` M3) | all units |
| the handler tables | `HandlersRef` places 9 to 13 in `bt_game_content::handlers` (D-W5-59, §0.1); each member unit adds its constant | every member |

### 0.4 Open questions of the group

- **Q-5b1-1 (against 5-0, R-embed). The library's functions are generic
  over the host's state.** About 90 functions of `ai` carry `S` only to
  find their part in block 0, and every call inside the library and in
  the members needs a turbofish. Options: (a) as 5-0 fixes it (planned);
  (b) a provided method of `KindState`, `fn part_mut(&mut self, part:
  TypeId) -> Option<&mut dyn Any> { None }`, which a host overrides for
  the parts it holds, and accessors `block_part_mut::<W, P>(world, actor,
  slot)`; the library's functions are then generic over the world only
  and its hooks stand in a descriptor as `walker::update::<W>`. (b) is a
  new method of 5-0's T1, so it is 5-0's to decide. Recommended: (b); it
  serves the switch and the door library alike. Assumed: (a).
  **Answered (2026-11-16, W4 §E):** the static form (a) stays; if unit K0
  shows the turbofish as a real burden, the way out is a small typed
  handle (`Walker::<S>::of(actor)`), not `dyn Any`.
- **Q-5b1-2 (against 5-0's R-view and 4b's `subsystems::physics`). The
  move steps read the local block of whatever kind.** `func_8010B990`
  (42 TUs of wave 5) runs up to six steps that read the speed at +0x24
  and read and write the velocity at +0x28 and the float at +0x34 of the
  actor it is given. Options: (a) `Motion` is a type of
  `subsystems::physics`; `move_actor` takes `&mut Motion` beside the
  actor (4a §4.6: copied out, passed, stored back); a kind the steps move
  keeps `Motion` as its local-block state or embeds it; (b) a view
  `KindState::motion()` (R-view) and `move_actor(actor)`. Recommended:
  (a): no new view, and the steps this group uses call nothing that
  reaches the local block meanwhile. Assumed: (a). The dinosaur keeps two
  values of its own in the velocity's first two floats (O3 views,
  `walkers.md`), which (a) carries.
  **Applied (2026-11-18, P2-158, P2-159, P2-160):** (a) holds: 4b-2 keeps
  the copy (the fall test's message 0x4D sees the block as before the
  move; this group's 0x4D handlers do not write it: §6.4, `flyer.md`
  §6), names +0x34 `vertical`, and 5-0's R-motion makes `Motion` the
  local block of every kind that snaps to the floor.
  **Answered (2026-11-18, P2-158, P2-160):** (a), as the line above
  applies it (§E left it to the plan check; the 2026-11-18 answer
  settled it).
- **Q-5b1-3 (against 5-0 §5.2, F3's row). `walker::start` and
  `flyer::start` always answer 1** ("`true` the first time" is not what
  the C does); four members test the result. Options: (a) `-> bool`,
  always `true`, the members keep their test (planned, as 5-0); (b) no
  result, the members lose a dead branch, the adapter supplies the 1.
  Recommended: (b). Assumed: (a).
  **Answered (provisional, D-W5-55, 2026-12-22):** (a): `walker::start` and `flyer::start` keep `-> bool` (always `true`), as 5-0's F3 row fixes it; the members keep their test.
- **Q-5b1-4 (against 5-0 §3.6).** `block_part` and `block_part_mut` as
  further fixed accessors of `kind` (the walker's part is in a data
  block; 5-0 has the accessor for the local block only). Recommended:
  add. Assumed: added.
  **Applied (2026-11-18, P1-17):** 5-0's accessors live in
  `bt_game_core::actors::framework` (re-exported by
  `bt_game_content::kind`); `block_part` and `block_part_mut` go there
  with them.
  **Answered (2026-11-18, P1-17):** added, in
  `bt_game_core::actors::framework` as the line above says (§E's D1
  recommendation "add").
- **Q-5b1-5 (against 4a §4.2 and stage F). Presentation bit 5** is
  "overlay residency" in 4a's table; `set_leash` and the warrior decide
  on it together with the placement value (set: the leash is the
  placement's value). Two readers with two meanings of one bit: the 4a
  plan check or the author says which holds. Assumed:
  `leash_from_placement()`, read as it is.
  **Answered (provisional, D-W5-56, 2026-12-22):** the walker reads main's `PresentationFlags::overlay_resident` through its private view `leash_from_placement`; no core rename now (a neutral `presentation_bit_5` is a later PS step if a second kind needs it).
- **Q-5b1-6 (against 5-0 §4.2). Lifecycle bit 20 is a kind's own bit**
  with three meanings in three members of this group alone. Recommended:
  one neutral view of the framework (`kind_latch`) and a named private
  view per kind, stated in 5-0's table for all groups. Assumed: so.
  **Answered (2026-11-18, P3-19):** as recommended (§E, Q-5c6-7 (a)): one
  neutral accessor per storage field, lifecycle bit 20 is `kind_latch`;
  each kind wraps it in a private view named by meaning.
- **Q-5b1-7. Provisional names** (the author or the owner renames):
  `alert`, `burning`, `suspended` (probably "frozen in an ice block":
  the freeze is the one caller that would hold an enemy), `AI_DRIVEN`,
  `contact_shape`, `part_dropped`; the marker kinds `STUNNING_KIND`
  (0x27D), `FIRE_EGG_KIND` (0x26D), `ICE_EGG_KIND` (0x26E); the messages
  of §8; the states `AWAY` (16) and `FROZEN` (17), which no code of the
  group enters (16 is a row of two members' respawn tables; 17 has no
  writer found); the flyer's `VANISH` (14) and `AWAY` (16) likewise.
  **Answered (provisional, D-W5-57, 2026-12-22):** the remaining names are accepted as this plan names them (`AI_DRIVEN`, `STUNNING_KIND`, `FIRE_EGG_KIND`, `ICE_EGG_KIND`, the states `AWAY`, `FROZEN`, the flyer's `VANISH`, `AWAY`, the messages `STATE_REQUEST`, `BEAT`, `STOMPED`); `alert`, `suspended`, `notice_delay`, `contact_shape`, `part_dropped` are private views over main's neutral accessors (D-W5-9, §0.2); `burning` is the core's `BehaviourFlags::burning` (D-W5-61).
- **Q-5b1-8 (against stage F's `ReplyRef`). Message 0x38 answers with a
  list of the content's ROM rows** in the pointer register and its count
  as the result; `ReplyRef` has only `Marker`. Options: (a)
  `ReplyRef::IceChunks(IceChunksRef)` with the type in
  `subsystems::combat::freeze` (4d L9, the reader), the lists loaded into
  that module's state by a loader call of the content; (b) a neutral
  `ReplyRef::Rows { table: u32, count: i32 }` with the tables' numbers as
  constants of the content. Recommended: (a) if 4d's freeze can own the
  rows, else (b). Assumed: `IceChunksRef { list, count }` declared in
  `walker::params` and carried by a variant of `ReplyRef`; the adapter
  maps the list to the address of the original's table.
  **Answered (2026-11-18, P3-20):** (a): stage F adds
  `ReplyRef::IceChunks(IceChunksRef)`; the type is 4d L9's
  (`subsystems::combat::freeze`, `freeze_chunks.md`); this group's
  `IceChunksRef` is a stand-in until L9 is ported (T14).
- **Q-5b1-9 (O5, with Q-5-9). Narrowed domains:** `WalkerCue` and
  `FlyerCue` as enums (every caller in the game passes a literal 0 to 6,
  or 0 to 3); `WalkerKind` 0 to 8 and `FlyerKind` 0 to 4 (the only
  writers are the two `kind_of`); the kind's rows read past the table
  otherwise. Recommended: accept. Assumed: so.
  **Answered (2026-11-16, W4 §E):** accepted after the explanation
  (narrowed domains). §E's rule for every narrowing applies: the plan
  check states whether the cue or the kind can be data-driven or reach
  the function through a pointer.
- **Q-5b1-10 (the mapping). Three targets change:** `bigfoot`, `pirate`,
  `warrior` become kinds of `actors::enemies::walkers`, and `lil_terry`,
  `zubba`, `fire_imp` kinds of `actors::enemies::flyers` (5-0's N-8);
  `actors::enemies::burrowing` is new (the two functions the hillbilly
  and the 2D baddy share word for word); `ai::common` is new. Recommended:
  accept. Assumed: so.
  **Answered (provisional, D-W5-58, 2026-12-22):** (a): one file per kind as main's mapping has them (`enemies::{bigfoot, pirate, warrior}`, `enemies::{lil_terry, zubba, fire_imp}`), no mapping edit; the shared code is `ai::walker::common` and `enemies::hillbilly::burrowing` (the standing placement rule; PC-5b1-1).

## 1. Summary

The walker is the state machine of the ground enemies: it idles, strolls
and walks inside its territory, notices a player its kind does not
ignore, chases and attacks, flees from what it fears, is hurt, stunned,
set on fire and beaten, and a controller can drive it instead. Its
parameters are a row per **walker kind** (found by the actor id), three
speeds per kind and a list of ice chunks per kind.

Shape: `Walker` (0x1C bytes, block 0) with a flag word of named views;
`update` runs the steps every state shares and then `update_state`, a
`match` on the state number with one private function per state;
`enter_state` is the one place that sets a state up; `request_state` asks
the actor's own message hook first. The tables are `WalkerData` in
`Content::enemies.walker`. What the walker and the flyer have word for
word alike is `ai::walker::common`.

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap, no draw. "Part" is
`Walker`; "row" the kind's `WalkerKindRow`; `rN` is
`_subaddierouteDll_entrypoint_N`. Callees are named by their Rust items
where an earlier plan has one. Every function that reads the part reads
it again after a call that can reach the actor (a send, `request_state`,
`enter_state`, a kit function): R-local.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, wraps, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `sucoaster_entrypoint_0`; 9 members, 5b-4, 5b-8 | makes block 0 (the host's size); part: kind, section, steer, leash, two flags, scale | `or_default::<S>` on block 0, `WalkerData::kind_of`, `section_of`, `SteerResult::reset`, C29 (length 400), then `steers_next_step` and `sight_limited` set, then the scale, then `record_home` | **Stop:** the scale times 256 is converted after the leash and the two flags are stored (and C29's own stop lies before it). **Wrap:** the result is stored as 16 bits. O9: scale 1e7 with a fixed leash (stops at the scale), without (stops in C29) | the original's second argument is the member's size: `S`; result always 1 (Q-5b1-3) |
| C2 | `sucoaster_entrypoint_1`, `sucoasterfly_entrypoint_2`; the remove hook of all members | – | C39 | – | [D] the walker's passes a second argument on that C39 does not read; merged |
| C3 | `sucoaster_entrypoint_2`; the update hook; 5 members call it from their own | part: section, the two counters; actor: timer, `presentation.suspended`, `behaviour.burning`, state; `Motion::anchor` | nothing unless the section is -1 or `follow_section(section, 1)`; then C26; unless suspended: `step_timer(&mut timer)`; `chase_pause` down to 0; while burning and not in FLINCH, DIE, DEAD: `cry_delay` down, at 0 C21 (`Cry`) and `seconds_to_frames` (1.8 s); C40 and, with a target, `player_position_of` into the anchor; `walker::input_control::update` when `player_driven`, else C4; then `update_expression(actor, None)` when block 1 exists | **Wrap:** the frames are stored in a byte | section -1 and other; counters 0, 1, 2 |
| C4 | `func_8080027C_sucoaster`; C3 | by state (§6.2) | per state, §6.2 | **Draws:** every `chance` and `next_float_in` of the C at its place, behind the same short-circuits | all 64 states; the thresholds of §9 |
| C5 | `sucoaster_entrypoint_3`; hillbilly, 2D baddy | – | – | – | the original's pointer behind the part is the member's fields of `S`; the adapter adds 0x1C |
| C6 | `sucoaster_entrypoint_4`; no caller in 5b-1 | `sight_limited` cleared; nothing without block 0 | – | – | the original stores `byte & 0xFFBF`: the one bit |
| C7 | `sucoaster_entrypoint_5`; no caller in 5b-1 | `targets_main_player` set; nothing without block 0 | – | – | – |
| C8 | `func_80800C68_sucoaster`; C10 | `Motion::speed`; part: target speed; yaw, target yaw | `is_angle_within(yaw, target_yaw, 60)` only when the speed is above 0.6 of the target; `delay_factor`, `approach` | – | the band at 0.6 of the target speed; the angle at 60 |
| C9 | `sucoaster_entrypoint_6`; C13, input control, hillbilly, 2D baddy | part: scale; writes target speed | `delay_factor` | **Stop:** the product is converted, then stored (no store before it in the function; the callers' stores before the call are in their rows). **Wrap:** 16 bits. O9: `delay_factor` 1e9 | speed 0, the kind's speeds, 200 |
| C10 | `sucoaster_entrypoint_7`; C4 (six states), hillbilly, 2D baddy | part: flags, steer, block; row; yaw, target yaw; `Motion` | C40 and `has_transformation_in(target, row.ignored)` unless `targets_main_player`: adds `AVOID_PLAYER`; when `steers_next_step` or `is_turn_frame`: `steer(result, {yaw, target_yaw}, C30, options, anchor)`, on failure unless `turned_back`: C12 (TURN_BACK, BLOCKED) and then C33 (yaw + 180); block byte, `steers_next_step` cleared; `turn_after_step` with the row's turn; C8; `play_footsteps`; `move_actor_or_stay(WALK_STEPS, HIT_WALL)`; on `HIT_WALL`: `last_wall_normal`, `yaw_of_xz_vector`, C12, C33; else on `ROUTE_BLOCKED` (bit 0x4; P2-157, read before as the actor bump; applied by name, the porter confirms the mask in `oracle_build/us`: APPLY_DECISIONS #22): C12, then the target yaw becomes `normalize_degrees(yaw + next_float_in(140, 220))` (a plain store) | **Draw:** one, only on `ROUTE_BLOCKED` after an accepted request | returns the result masked to the two bits, as it is; option words 0x802, 0x4000, 0x4802, 0x5802 (bit 0x1000 is the anchor's presence) |
| C11 | `sucoaster_entrypoint_8`; C4 | `Motion` | `move_actor_or_stay(STAND_STEPS, HIT_WALL)` | – | – |
| C12 | `sucoaster_entrypoint_9`; everywhere | – | `send_message(actor, STATE_REQUEST, request.to_argument())`; C13 when the reply is above 0 | – | reply -1, 0, 1; state 0 to 63, reason 0 to 9 and 255 |
| C13 | `sucoaster_entrypoint_10`; C12, members, input control | by state (§6.3): timer, target yaw, `Motion::speed`, part flags and block, `ids.notice_delay`, `lifecycle` | `play_animation(state)`, `steers_next_step` set, then per state | **Draws:** STROLL and WALK one `next_float_in`; BURNING one `chance`. **Stop:** C9's (the timer of IDLE, the flag of TURN_BACK and BURNING are stored before it; the timer of STROLL and WALK after it) | every state 0 to 63; result always 1 (not returned; the adapter supplies it) |
| C14 | `sucoaster_entrypoint_11` [asm_review]; C4, C13, input control | part: scale, target speed | `entry_duration(state)`; only with a target speed other than 0: `set_duration` | – | the factor's floor (the band below and above it); target speed 0: `entry_duration` is still called |
| C15 | `sucoaster_entrypoint_12`; no caller in 5b-1 | part: steer, leash | `is_turn_frame` unless `steers_next_step`; `steer(result, {yaw, yaw}, leash, 0x102, None)` | – | result as `bool` (O13) |
| C16 | `func_808015F8_sucoaster`; C17, C18 | part: `target_volume` (in and out); territory group and volume | C40, `player_position_of`, `territory_volume_at(point, group, volume or the remembered one)` | **Wrap:** the result plus one into a byte | remembered volume 0 (the actor's own is used) and set; [D] the target is not tested for none here |
| C17 | `sucoaster_entrypoint_13`; C4, hillbilly, 2D baddy | `ids.notice_delay` down to 0 first | `in_cutscene`, `in_cycle`, C40, C27, C36 (→ C12 FLEE: `Fled`); stops at 0 while the delay runs; C16, `may_chase`: C12 (CHASE if the state is ATTACK, else or on refusal NOTICE): `Noticed` | – | each early exit |
| C18 | `sucoaster_entrypoint_14`; C4 | part: `chase_pause` | C36; else C27, C16, `may_chase` (all true: the chase goes on, `false`); otherwise `chase_pause = seconds_to_frames(next_float_in(5, 8))` and `true` | **Draw:** one when the chase is over. **Wrap:** byte | – |
| C19 | `sucoaster_entrypoint_15`; C4 | timer, `chase_pause`, `ids.notice_delay` | C36 → C12 FLEE; else from CHASE: C12 WALK and the timer from `next_float_in(2, 4)`; else C12 STROLL; then the pause as C18, the delay (2 s), `turn_randomly_unless_blocked` | **Draws:** in this order | – |
| C20 | `sucoaster_entrypoint_16`; C4, input control | row | nothing for a cue without a sound; `has_passed(cue.time / 256)`, then C21 | – | `true` when the time was passed, also when C21 played nothing |
| C21 | `sucoaster_entrypoint_17` [asm_review]; C3, C20; exported | row | `player_or_camera_position_in_play`, `distance_squared`; `next_float_in(-0.05, 0.05)`; `play_positional_sound_muffled_underwater` | **Draw:** one, only inside the range | the range's square on both sides; the pitch is the row's plus the draw, in this order |
| C22 | `sucoaster_entrypoint_18`; C10, input control | – | `play_footsteps(actor, None)` | – | – |
| C23 | `sucoaster_entrypoint_19`, `func_8080215C_sucoasterfly`; many | block 1 | `set_look_pause(1)` when the expression exists | – | merged |
| C24 | `sucoaster_entrypoint_20`, `sucoasterfly_entrypoint_6`; the draw hook | – | `set_standard_draw` | – | [D] no parameters declared; merged |
| C25 | `sucoaster_entrypoint_21` [asm_review]; the message hook; 6 members forward | §6.4 | §6.4 | **Wrap:** 0x2B's frames into a byte | every message of §6.4 and one other (0) |
| C26 | `sucoaster_entrypoint_22`; C3, stunned, dinosaur | part: scale; row: push radius and height | `in_cycle`, `is_returning` (pushes unless in the cycle and not returning), `push_players_out_of_sphere` | – | – |
| C27 | `func_8080202C_sucoaster` | `sight_limited` | C40, `is_noticeable`, `player_position_of`, `is_point_in_sphere` | – | the sight range on both sides |
| C28 | `func_808020B8_sucoaster` | row: turn | `turn_yaw` with the three numbers times the scale | – | – |
| C29 | `func_80802130_sucoaster`; C1 | `presentation.leash_from_placement`, `placement_value`; writes leash, `leash_fixed` | – | **Stop:** scale times length is converted before the leash is stored. **Wrap:** 16 bits | placement value at its "unset" value and beside it |
| C30 | `func_808021A8_sucoaster`; C10 | part | the leash as it is with the anchor option or a fixed leash; else `scaled_model_radius`, `max_f32` | – | the kind's run speed is 0 for a kind above 8: a float division by zero, no stop |
| C31 | `func_80802260_sucoaster`; C13 (DIE) | lifecycle `alert`, `chases`, `blocks_routes`; territory group and volume cleared; `collision_filter`; draw mode 2 | `set_collidable(false)` first | – | [D] the second parameter is unused |
| C32 | `func_8080230C_sucoaster` | yaw, anchor | `yaw_towards`, `signed_angle_difference`, `normalize_degrees` | – | difference exactly 0 (the negative side) |
| C33 | `func_80802384_sucoaster` | part | `next_float_in(-20, 20)`; `steer(result, {y, y}, leash, AVOID_ACTORS, None)` | **Draw:** one | – |
| C34 | `func_80802400_sucoaster`; C4 (CHASE) | row: attack range; part: scale; `Motion::speed` | C40, `first_hit_sphere`, `delta`, then a loop of `approach` and `delay_factor` until the speed is 0, `distance_squared_xz` | the loop does not end for a `delay_factor` of 0 or less (as the original; the specification keeps it positive) | the range on both sides |
| C35 | `func_80802550_sucoaster` | – | C27; C36 | – | – |
| C36 | `func_80802594_sucoaster` | row: feared | C40; `has_transformation_in`; `movement_class`; `attack_on(target, marker)` | – | class 3; attacks 0xF and 0x19 (4c's `AttackKind` constants) |
| C37 | `func_8080264C_sucoaster` | yaw | C40; `yaw_to_player_of`; the actor's yaw without a target | – | – |
| C38 | `func_80802690_sucoaster`; message 0x29 | row: expression model | only without block 1 and with `override_capacity(model's low byte) != 0`: C41 with the walker's three numbers | – | – |
| C39 | `func_80802728_sucoaster`, `func_80802128_sucoasterfly` | block 1 | `release_expression(EXPRESSION_SLOT)` when it exists | – | merged |
| C40 | `func_80802760_sucoaster` | `targets_main_player`; row: ignored | `main_player`, or `first_player_outside_transformations(row.ignored)` | – | `PlayerSlot` as it comes (O5) |
| C41 | – (helper) | – | `acquire_expression`, `set_look_limits`, `set_range` | – | – |
| C42 | `sucoasterdata_entrypoint_0`; C1 | `WalkerData::kinds` | – | – | an id equal to row 0's and an unknown id both give kind 0 |
| C43 | `sucoasterdata_entrypoint_1`; many | – | – | – | kind 0 to 8 (Q-5b1-9); the port panics beyond |
| C44 | `sucoasterdata_entrypoint_2`, `sucoasterdata_entrypoint_3`, `sucoasterdata_entrypoint_4` | – | – | – | 0 for a kind above 8 |
| C45 | `sucoasterdata_entrypoint_5`; C25 (0x38) | – | – | – | `None` and count 0 for the kinds without a list and for kind 3 with another actor id |

Exceptions:

- **O6, C10.** The result is the masked `MoveResult`, not a `bool`: two
  bits of it are returned as they are and the oracle compares them.
- **O6 / O7, C13.** `enter_state` stores in the original's order around
  C9's stop point: the helpers `start_wandering` and `start_running`
  hold only the calls that follow each other without a store between
  them at every site (§6.3). Stopping input [O9]: C9's.
- **O5, C12 and C13.** The state is `AnimationIndex` and the reason
  `ChangeReason`: both carry any value the original takes.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the 0x1C bytes at the start of data block 0 | game state | `Walker` (T1) |
| `D_808003C0`, `D_8080041C_sucoasterdata` (nine rows of 0x5C bytes) | initialised data | `WalkerData::kinds: Vec<WalkerKindRow>`, loaded by `bt_game`'s loader (R-1.10) |
| `D_808006FC` to `D_80800990_sucoasterdata` (nine lists of 12-byte rows) | initialised data | the rows go to `bt_game`'s loader, which numbers the lists (Q-5b1-8's answer; main's `IceChunksWorld::ice_chunks` resolves a reference); `WalkerData::ice_chunks: Vec<IceChunksRef>` holds the nine references in the original's order (as main's walking beehive holds its `IceChunksRef`) |
| the literals of `sucoasterdata_entrypoint_2` to `_4` (27 speeds in three `switch`es) | literals of the code | three private `const` arrays of `[i32; 9]` in `params.rs` |
| `D_exp_sucoaster_entrypoint_2`, `_11`, `_17` (the overlay's export table) | mechanism (overlay linkage) | nothing |

The module has no variables.

## 4. Types (ids T…)

Declarations: `workers/p5/g5b1/src/ai/{walker,params,common}.rs`
(compiled). Fields are `pub` [O11].

- **T1 `Walker`** (5-0 T21; fixed): `steer: SteerResult` (+0x00, 4a group
  3's), `scale: i16` (+0x0C, 8.8, raw: a converted float is stored),
  `target_speed: i16` (+0x0E), `leash: i16` (+0x10), `chase_pause: u8`
  (+0x12), `cry_delay: u8` (+0x13), `stun_cursor: u8` (+0x14),
  `target_volume: u8` (+0x15, the volume plus one; 0 none [O4: one
  test]), `block: u8` (+0x16, the low byte of `steer.block`: kept as the
  original keeps the copy, since the two can differ between steps),
  `section: i8` (+0x17, -1 none, passed on as it is [O5]), `flags:
  WalkerFlags` (+0x18). `Default` is the zeroed block (R-zero).
- **T2 `WalkerFlags(u32)`** [O1, O3: the word stays; views]: `kind()`
  bits 31..28; `stun_renewed` 27; `leaving` 26 (written, no reader in
  the group); `turned_back` 25; `panic_turns_positive` 24;
  `steers_next_step` 23; `sight_limited` 22; `stomp_cancelled` 21;
  `leash_fixed` 20; `targets_main_player` 19. Each a `bool` view with a
  setter that keeps the other bits.
- **T3 `WalkerHost`**: `Embeds<Walker> + Default`, blanket (fixed).
- **T4 `walker::state`**: the constants of §8 (fixed numbers, names
  preferred).
- **T5 `ChangeReason(u8)`** [O2: newtype; the members' handlers have a
  path for other values] with the ten constants of §8. **T6
  `StateRequest { state, reason }`** with `to_argument` (the state's low
  16 bits in the upper halfword, the reason in bits 15..8, the low byte
  0) and `from_argument` (fixed).
- **T7 `Sighting`** [O2: enum; the function produces the three values,
  the callers compare with 1 or with 0]: `Nothing = 0`, `Noticed = 1`,
  `Fled = 2`.
- **T8 `WalkerKind(u8)`** (5-0 T22) [O2] with `COUNT`; **T9 `WalkerCue`**
  [O2: enum of seven, Q-5b1-9]; **T10 `CueSound { sound, volume, pitch,
  time: i16 }`** (8 bytes; pitch and time 8.8); **T11
  `WalkerKindOptions(u32)`** with `stomps()` (bit 1) [O1]; **T12
  `TurnRate { factor: f32, max_step: i16, dead_zone: i16 }`**; **T13
  `WalkerKindRow`**: `actor_id: u16` (+0x00), `expression_model: i16`
  (+0x02), `cues: [CueSound; 7]` (+0x04), `ignored_transformations`,
  `feared_transformations: TransformationMask` (+0x3C, +0x40), `options`
  (+0x44), `attack_range: u16` (+0x4A), `turn` (+0x4C), `push_radius`,
  `push_height: i16` (+0x54, +0x56), `attack_query_base: i16` (+0x58).
  The halfwords +0x48 and +0x5A have no reader and are not fields (O10).
- **T14 `IceChunks { rows }`, `IceChunksRef { list: usize, count: i32 }`**
  [O14]; both are on main (`bt_game_core::subsystems::combat::freeze::chunks`,
  with the row type `IceChunkRow`); this unit declares neither;
  message 0x38 answers with `ReplyRef::IceChunks(IceChunksRef)`
  (Q-5b1-8, P3-20). **T15 `WalkerData { kinds,
  ice_chunks }`**.
- **`common`**: `EXPRESSION_SLOT`, `FIRE_EGG_KIND`, `ICE_EGG_KIND`,
  `REFILLED_COUNTER`, `HitFacts` (see `walker_hit.md`).
- **Constants of the code** (named in `walker.rs`; the values are the
  C's literals): `WALK_STEPS`, `STAND_STEPS: MoveSteps`, `SIGHT_RANGE`,
  `CUE_RANGE` and its near bound, the expression's two limits and range,
  the option words as `SteerOptions` expressions of group 3's constants.

Catalogue (`types.toml` fragment): `Walker` (origin: data block 0 of
`su/coaster.c`; aliases `CoasterInit1493`, `CoasterRide`,
`CoasterStateFlags`, `CoasterRouteFlags`, `CoasterUpdateFlags`,
`CoasterPropSize`, `CoasterRadius1548` and the other views of the TU),
`WalkerKindRow` (`CoasterSpeedRecord`, `D_808003C0_sucoasterdata`),
`CueSound` (`CoasterHitSoundEntry`), `StateRequest`
(`CoasterMessage1482`, `BaddyMessage29`), `WalkerData`.

## 5. Functions (ids F…)

All fixed unless marked (p). Signatures: the scratch crate; `<W, S>`
stands for `<W: WalkerWorld, S: WalkerHost>`, every function takes
`world: &mut W, actor: ActorIndex` first unless shown.

| Id | Original | Rust item (`walker::`) | Kind | Row |
|---|---|---|---|---|
| F1 | `sucoaster_entrypoint_0` | `start::<W, S>(…) -> bool` | ported | C1 |
| F2 | `sucoaster_entrypoint_1` | `common::on_remove::<W>(…)` | merged with the flyer's (two aliases) | C2 |
| F3 | `sucoaster_entrypoint_2` | `update::<W, S>(…)` | ported | C3 |
| F4 | `func_8080027C_sucoaster` | `update_state::<W, S>(…)` (private) over eleven `update_<state>` (p) | split | C4 |
| F5 | `sucoaster_entrypoint_3` | `member::<W, S>(world: &W, actor) -> &S`, `member_mut` | ported | C5 |
| F6 | `sucoaster_entrypoint_4` | `lift_sight_limit::<W, S>(…)` | ported | C6 |
| F7 | `sucoaster_entrypoint_5` | `target_main_player::<W, S>(…)` | ported | C7 |
| F8 | `func_80800C68_sucoaster` | `adjust_speed::<W, S>(…, acceleration: f32)` (private) | ported | C8 |
| F9 | `sucoaster_entrypoint_6` | `set_target_speed::<W, S>(…, speed: f32)` | ported | C9 |
| F10 | `sucoaster_entrypoint_7` | `step::<W, S>(…, options: SteerOptions, acceleration: f32) -> MoveResult` | ported | C10 |
| F11 | `sucoaster_entrypoint_8` | `stand::<W>(…)` | ported | C11 |
| F12 | `sucoaster_entrypoint_9` | `request_state::<W, S>(…, state: AnimationIndex, reason: ChangeReason) -> bool` | ported | C12 |
| F13 | `sucoaster_entrypoint_10` | `enter_state::<W, S>(…, state: AnimationIndex)` | ported | C13 |
| F14 | `sucoaster_entrypoint_11` | `match_animation_to_speed::<W, S>(…, speed: f32)` | ported | C14 |
| F15 | `sucoaster_entrypoint_12` | `steer_ahead::<W, S>(…) -> bool` | ported | C15 |
| F16 | `func_808015F8_sucoaster` | `target_in_territory::<W, S>(…) -> bool` (private) | ported | C16 |
| F17 | `sucoaster_entrypoint_13` | `look_for_target::<W, S>(…) -> Sighting` | ported | C17 |
| F18 | `sucoaster_entrypoint_14` | `chase_is_over::<W, S>(…) -> bool` | ported | C18 |
| F19 | `sucoaster_entrypoint_15` | `give_up_chase::<W, S>(…)` | ported | C19 |
| F20 | `sucoaster_entrypoint_16` | `play_cue_on_time::<W, S>(…, cue: WalkerCue) -> bool` | ported | C20 |
| F21 | `sucoaster_entrypoint_17` | `play_cue::<W, S>(…, cue: WalkerCue) -> bool` | ported | C21 |
| F22 | `sucoaster_entrypoint_18` | `play_footsteps::<W>(…)` | ported | C22 |
| F23 | `sucoaster_entrypoint_19` | `common::hold_gaze::<W>(…)` | merged with the flyer's | C23 |
| F24 | `sucoaster_entrypoint_20` | `common::draw::<W>(…, list: &mut DisplayList)` | merged with the flyer's | C24 |
| F25 | `sucoaster_entrypoint_21` | `on_message::<W, S>(…, message: Message, argument: i32) -> i32` | ported | C25 |
| F26 | `sucoaster_entrypoint_22` | `keep_players_out::<W, S>(…)` | ported | C26 |
| F27 | `func_8080202C_sucoaster` | `target_in_sight::<W, S>(…) -> bool` (private) | ported | C27 |
| F28 | `func_808020B8_sucoaster` | `turn_at_rate::<W, S>(…, scale: f32)` (private) | ported | C28 |
| F29 | `func_80802130_sucoaster` | `set_leash::<W, S>(…, length: i16)` (private) | ported | C29 |
| F30 | `func_808021A8_sucoaster` | `step_length::<W, S>(…, options: SteerOptions) -> f32` (private) | ported | C30 |
| F31 | `func_80802260_sucoaster` | `become_corpse::<W>(…)` (private) | ported | C31 |
| F32 | `func_8080230C_sucoaster` | `flee_yaw::<W>(world: &W, actor) -> f32` (private) | ported | C32 |
| F33 | `func_80802384_sucoaster` | `steer_about::<W, S>(…, yaw: f32) -> bool` (private) | ported | C33 |
| F34 | `func_80802400_sucoaster` | `target_in_attack_range::<W, S>(…) -> bool` (private) | ported | C34 |
| F35 | `func_80802550_sucoaster` | `flight_is_over::<W, S>(…) -> bool` (private) | ported | C35 |
| F36 | `func_80802594_sucoaster` | `fears_target::<W, S>(…) -> bool` (private) | ported | C36 |
| F37 | `func_8080264C_sucoaster` | `yaw_to_target::<W, S>(…) -> f32` (private) | ported | C37 |
| F38 | `func_80802690_sucoaster` | `acquire_expression::<W, S>(…)` (private) over `common::acquire_expression_with` | ported | C38, C41 |
| F39 | `func_80802728_sucoaster` | `common::release_expression::<W>(…)` | merged with the flyer's | C39 |
| F40 | `func_80802760_sucoaster` | `target::<W, S>(…) -> PlayerSlot` (private) | ported | C40 |
| F41 | `sucoasterdata_entrypoint_0` | `WalkerData::kind_of(&self, actor_id: ActorId) -> WalkerKind` | ported | C42 |
| F42 | `sucoasterdata_entrypoint_1` | `WalkerData::row(&self, kind: WalkerKind) -> &WalkerKindRow` | ported | C43 |
| F43 | `sucoasterdata_entrypoint_2` | `WalkerKind::stroll_speed(self) -> i32` | ported | C44 |
| F44 | `sucoasterdata_entrypoint_3` | `WalkerKind::walk_speed(self) -> i32` | ported | C44 |
| F45 | `sucoasterdata_entrypoint_4` | `WalkerKind::run_speed(self) -> i32` | ported | C44 |
| F46 | `sucoasterdata_entrypoint_5` | `WalkerData::ice_chunks_of(&self, kind: WalkerKind, actor_id: ActorId) -> Option<IceChunksRef>` | ported (O6: the count is in the reference) | C45 |

46 originals: 42 ported (one split), 4 merged into `common` with the
flyer's twins. Helpers (all (p)): `track_target_on_turn_frame`,
`start_wandering(…, low: i32, high: i32)`, `start_running(…, factor:
f32)`, `answer_hit_reply(…, argument: i32) -> i32`,
`answer_ice_chunks(…) -> i32`, `common::answer_look_angles(…) -> i32`,
`WalkerKindRow::cue(&self, cue: WalkerCue) -> &CueSound`.

**The bound (rule 19a; plan check 2026-12-22).** The list below is what
the code reaches, not a bound. `ai::walker::common` declares
`AiServices: ActorWorld + ContentWorld` (one method per callee that the
shared functions of walker and flyer reach outside `ActorWorld`, each
with the exact name and signature of main's item in §0.3, or of the
existing trait that has it); `ai::walker` declares `WalkerServices:
AiServices` with the walker's and the hit's further callees, and the
bundle `WalkerWorld: WalkerServices` with a blanket impl. Members extend
`WalkerServices` with a narrow trait of their own. Reached: `ActorWorld
+ EngineWorld + ContentWorld + PhysicsWorld + PlayerWorld + CombatWorld
+ HitWorld + EffectsWorld + CameraWorld + SoundWorld + SpatialWorld +
CutsceneWorld + FrameworkWorld`, 4a group 3's `SteerWorld` and
`JoyWorld`, group 1's `AnimationWorld` and `ResourceWorld`, and 4c's
egg bounds. One services trait for the three modules of the walker
(they call each other).

## 6. The cut

### 6.1 Files

`ai.rs` (only the two `pub mod` lines: `ai` is no mapped module, so it
holds no code, standing rule of 2026-12-19), `ai/walker/common.rs`
(`AiServices` and what walker and flyer share:
F2, F23, F24, F39, the expression helper, the look-angles answer, the
health core of `walker_hit.md`, the ground ring of `walkers.md`),
`ai/walker.rs` in four parts (the part and its flags; the hooks `start`,
`update`, `on_message`; the state machine `request_state`, `enter_state`,
`update_state` and its states in the states' order; the senses and
movement helpers), `ai/walker/params.rs`.

### 6.2 `update_state` (290 lines in the C)

`match` on the state number; one private function per state with more
than two statements, in this order of names: START (inline: one draw,
C12 with IDLE or STROLL, on refusal C12 STROLL), `update_idle`,
`update_stroll`, `update_walk`, `update_notice`, `update_turn_back`,
`update_alert`, `update_chase`, `update_attack`, `update_flee`, FLINCH
(inline), `update_die`, DEAD, LEAVE, FROZEN (each `hold_gaze`), STUNNED
(`hit::update_stunned`), `update_burning`, `_ => {}`.

- STROLL and WALK are **copies that differ** (WALK has no test of the
  block byte, another chance, another next state): two functions.
- The block "on a turn frame or with `steers_next_step`, the target yaw
  becomes the yaw to the target" stands four times (CHASE, ATTACK, FLEE
  with `flee_yaw`, and inside `enter_state`'s CHASE without the turn
  test): `track_target_on_turn_frame` replaces the two that are the same
  statements (CHASE, ATTACK); FLEE and `enter_state` keep theirs (O7:
  FLEE's is the `else` of another test).
- **Idioms.** BURNING tests `!block & 0x1B` as the C writes it: the
  logical not binds first, so the test is on 0 or 1 and holds only for a
  block byte of 0 (kept; reported as category G). The frame test there
  is `FrameCounter::masked(7) == 0`. In IDLE the draw comes only when
  the timer is at or below 0.

### 6.3 `enter_state` (95 lines)

One `match` after `play_animation` and the `steers_next_step` store;
arms of one to four statements; `start_wandering` for STROLL (stroll to
walk speed) and WALK (walk to run speed): draw between the two speeds,
C9, the timer, C14 with the lower speed. `start_running` for CHASE,
FLEE (factor 1) and BURNING (the larger factor): C9 with the run speed
times the factor, C14 with the walk speed. CHASE then sets the target
yaw unless `player_driven`; FLEE the flee yaw. LEAVE: `set_collidable
(false)`, C9 (0), `leaving`, `alert` cleared, speed 0, the timer,
`start_fade_out`. DIE: C31.

### 6.4 `on_message` (97 lines)

A `match` on the message; result 1 unless said. 1 and 2:
`input_control::on_activity_message` unless suspended (sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)).
0x4D is the catalogue's `Message::FELL_OUT`. 3 / 4: `chases`
and `alert` cleared / set. `BURNING` (0x2B): both set when the argument
is 0, cleared otherwise, and then the cry delay. `HIT_REPLY` (0x50, the catalogue's `Message::HIT_REPLY`: "coasters answer it"):
`answer_hit_reply` (0 unless in ATTACK with `stomp_cancelled`).
0x4D: 0 when `set_respawn_state(WAITING)` fails (P2-158, checked: the
call writes the respawn record, the actor's bits, health, position and
yaw and the floor record (4a g2 C33, C34a), not the `Motion` block).
`RESPAWN_STATE` (0x8F):
argument 0: `set_collidable(true)`, C12 (IDLE, RESPAWNED), then draw
mode 1; argument 4: draw mode 1; else nothing. 0x29 / 0x2A: C38 / C39.
`LOOK_ANGLES`: 0 without an expression, else the reply vector.
`ACTIVATED`: `acquire_route`. `ICE_CHUNKS`: the pointer reply and the
count. 0x9A: unless in DIE: C13 (DIE) and `reset_activity_radius(true)`.
`STATE_REQUEST`: 1. Any other: 0.

## 7. Idioms

- The original reads the part through nine struct views and byte
  offsets; the port has one struct and the views of T2.
- `kind_of` is a search over the rows after the first, in order, with
  "row 0's id or none: kind 0" (the C's unrolled loop of four).
- The three speeds are `match`-free: an index into a `[i32; 9]` with
  `get` and 0 for the rest.
- A countdown byte is `if x > 0 { x -= 1 }`; no `saturating_sub`
  disguise is needed, but it is the same thing and may be written so.
- `step` composes its option word with group 3's constants; the anchor
  is passed when the caller's word has 0x1000 (Q-g3-13): `step` takes
  the walker's options as `SteerOptions` plus that bit as the constant
  `LIMIT_TO_ANCHOR` of `walker.rs`, stripped before the kit sees it.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| "coaster", the block | the **walker**; its **part** |
| kind (0 to 8) | **walker kind**; its **row** |
| the three `switch` tables ("attack / notice / give-up range" in the mapping) | **stroll**, **walk**, **run speed** (they are speeds: every use passes them to `set_target_speed`) |
| events 0 to 6 | **cues**: `Alert`, `Attack`, `Cry`, `Death`, `Dizzy`, `Stomp`, `AttackEnd` |
| +0x10 ("route radius", "prop size") | the **leash** |
| +0x12, +0x13 | **chase pause**, **cry delay** |
| node / target | the **target** (a player's slot) |
| states 1 to 18 | `START`, `IDLE`, `STROLL`, `WALK`, `NOTICE`, `TURN_BACK`, `ALERT`, `CHASE`, `ATTACK`, `FLEE`, `FLINCH`, `DIE`, `DEAD`, `LEAVE`, `STUNNED`, `AWAY`, `FROZEN`, `BURNING` |
| the request's third argument 0 to 9 | `ChangeReason::{OWN, BLOCKED, TURNED_BACK, TOUCHED, STRUCK, BEATEN, DRIVEN, WOKEN, RESPAWNED, RECOVERED}` |
| messages (the catalogue's constants in `impl Message`, `messages.rs`, aligned at the plan check 2026-12-22; the three missing ones are added there in numeric order by this unit, D-W5-35) | 1 `POSSESSED`, 2 `RELEASED` (sender: Bottles' revenge, 6-3), 3 `STAND_DOWN`, 4 `STAND_TO`, 0x29 `RESOURCES_ACQUIRED`, 0x2A `RESOURCES_RELEASED`, 0x2B `BURNING`, 0x38 `ICE_CHUNKS`, 0x3D `AFTER_LOOP`, 0x4D `FELL_OUT`, 0x50 `HIT_REPLY`, 0x8F `RESPAWN_STATE`, 0x94 `LOOK_ANGLES`, 0x95 `ACTIVATED` (all on main); new: 0x42 `STATE_REQUEST`, 0x9A `BEAT`, 0xB6 `STOMPED` |
| `func_80107C00` | group 2's `delay_factor` (used here as a speed factor: the name is theirs) |

## 9. For the specification and the adapter

- **State:** the actor with marker, `Motion` in the local block, block 0
  as an object of the case (5-0 §3.9 point 2) holding the part (and for
  the members' cases the member's bytes, which the library's functions
  must leave: a case with both filled), block 1 present or absent; the
  walker's table from the overlay's data (`WalkerData`, mapped by the
  adapter; no values in a test).
- **The part's model** is shared by all units of the group
  (`walker::model` in the tests): every field of T1 at its offset; the
  flag word whole (bits no view names pass through).
- **Values:** `flags` with every named bit alone and with the unnamed
  bits set; `kind` 0 to 8; `section` -1, 0, 5; the counters 0, 1, 2,
  255; `target_volume` 0 and set; state numbers 0 to 63 for C4, C13,
  C25.
- **Thresholds** (specials on both sides and on the value): the timer at
  0 (C4's states test `<= 0`); C8's 0.6 and 60; C14's floor; C21's and
  C27's ranges; `facing_target` 15, 20 and 80 in C4; C32's 0; C34's
  range, with `Motion::speed` 0 and positive and `delay_factor` fixed to
  1 in a file of its own (`attack_range.toml`), since the loop's length
  depends on it.
- **Stops (O9):** C1 (two cases), C9, C29 as their rows say; they need
  the respawn records' `delay_factor` and the actor's scale as inputs
  the specification can set.
- **Stubs:** every service method and every kit function that another
  unit ports runs under `allow` or as a stub as its own specification
  says; the send of C12 is a callback stub of the actor's message hook
  whose reply the specification draws (-1, 0, 1); `chance` and the
  floats come from the seed (state). `follow_section`, `may_chase`,
  `is_turn_frame`: `"random_bool"`.
- **Adapter derives:** the block's size from the host's type (C1); the
  1 of C1 and C13; C5's pointer; the list's address for the pointer
  reply (C45); `Sighting as i32`.
- **Unit tests:** `StateRequest` round trip and the packing; `kind_of`
  on a table of three rows (first row's id, a later row's, none); the
  descriptor's slots are the members' tests.
- **Not expressible today, to report:** an entry whose case needs an
  overlay's data table and a data block at once (5-0 §9).

## 10. Considered and rejected

- **`enum WalkerState`** with a field in the part: the state is the
  actor's state number, which the animation code, the respawn and the
  members write (5-0 §3.3).
- **A trait `WalkerMember` with hook methods** (the mapping's notes): the
  members differ in what they do around the library's calls; stage F
  fixed the descriptor; the request message is the original's hook.
- **`request_state` calling a member's function directly:** the oracle
  logs the send, and the reply -1 of an actor that takes no messages is
  a path.
- **`bool` fields for the flags:** O1, O3; the word has bits no code of
  the group names.
- **`Option<u8>` for `target_volume`, `Option<i8>` for `section`:** the
  values are passed on untested (O5).
- **`step` returning `bool`:** O6 above.
- **Merging STROLL and WALK, or the walker's and the flyer's
  `enter_state`:** copies that differ.
- **The speeds as three fields of `WalkerKindRow`:** they are literals
  of the code, not ROM rows; a field would make them data without a
  source.
- **`ReplyRef::Marker` misuse for message 0x38:** Q-5b1-8.

## 11. Open questions

Q-5b1-1 to Q-5b1-10 (§0.4). For this unit also:

- **Q-5b1-11. `update_burning`'s test `!block & 0x1B`** (§6.2): ported as
  written (true only for a block byte of 0), reported as category G.
  Blocks nothing.
  **Answered (provisional, 2026-12-22):** as planned; the porter reports.
- **Q-5b1-12. The asm-reviewed functions** (`sucoaster_entrypoint_11`,
  `_17`, `_21`) are planned from the present C, which now decompiles
  them; the mapping's notes describe an older partial. If the porter's
  oracle run shows the C wrong, the assembly decides and the deviation is
  reported with the case.
  **Answered (provisional, 2026-12-22):** as planned; the porter reports.

## 12. Checks

- [x] The C of all 46 functions read in full; each once in §5.
- [x] Contract complete; stops C1, C9, C29 (and C13 through C9); wraps
      C1, C3, C9, C16, C18, C25, C29; draws C4, C10, C13, C18, C19, C21,
      C33; the rest checked "none".
- [x] Thresholds in §9; the loop of C34 has its fixed context.
- [x] Tables: `WalkerData` rows by kind (O14), `IceChunksRef` (O14); no
      raw pointer.
- [x] O1 to O5 cited at T1, T2, T5, T7, T8, T9; `&mut` outputs: none
      (the kit's `SteerResult` is the part's field, group 3's O6).
- [x] Grep for existing types: the snapshot's crates through
      `ported.py` for every lower callee (all ported but the six of
      §0.3); `Walker`, `Flyer`, `Motion`, `Cue` not in the crates. Not
      grepped: `types.toml`.
- [x] Long functions cut (§6.2 to §6.4); no signature above six
      parameters.
- [x] No positional name; provisional names listed (Q-5b1-7).
- [x] No body, no formula, no quoted C, no data value (the state and
      message numbers and the option words are literals of the code).
- [x] Declarations compile (`cargo check` in `workers/p5/g5b1`, clean).
      Stand-ins: §0.3's items, `AnimationIndex`, `ActorId`,
      `MarkerHandlers`, `SteerResult`, the accessors of `kind`.
- [ ] Not checked: any function against the assembly ([D] at C2, C16,
      C24, C31 and the three asm-reviewed ones); the callers in 5b-4 and
      5b-8 (their argument values for F6, F7, F15, F20, F21: Q-5b1-9);
      the senders of messages 3, 4, 0x2B, 0x9A (the names of §8;
      messages 1 and 2: sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09));
      whether `follow_section`'s second argument 1 is a named option of
      group 3; the documents listed under "Not read".
