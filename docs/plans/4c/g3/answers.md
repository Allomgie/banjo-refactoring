# Plan: `state_machine`, the default answers to an interrupt (from `core2/1E72EA0.c`, 9 functions; decomp `dd255b2`)

Read `machine.md` §0 first; `interrupt.md` has the arguments and the queue.

## 1. Summary

The three functions most states name as their interrupt hook.
`answer_interrupt` (549 lines of C, a `switch` over 92 codes) does what a
code asks for (a hit costs health and sets where it came from; a request
stores a drone mode; a pick-up sets a flag) and ends with the reply and
the next state. `answer_interrupt_carrying` is the hook of the states
that can carry a thing: two codes of its own, else the thing is let go
and the default answers. `answer_interrupt_later` is the hook of the
states that take nothing now: five codes are queued, sixteen answered at
once, the rest ignored.

Shape: one entry that reads the code and asks thirteen **family
functions** in turn, each a `match` over its own codes that returns
`Option<Answer>` (`None`: not this family's code); the entry then stores
the reply and changes the state. Five small helpers carry what several
arms share (the hit's origin, "hurt or dead").

## 2. Contract (ids C…)

Common to C1's arms: `args` is the player's `Interrupt::args`; "accepted,
S" means the answer `Answer { reply: ACCEPTED, next: S }`; an arm without
"accepted" leaves the reply `IGNORED`. Calls are listed in the original's
order; a condition is evaluated left to right and stops at the first
false term (the terms that are up-calls are in the log). Stop points:
none in the unit. Wraps: C10's and C16's, named there. No random draw of
its own (`form_data::death_state` draws one).

| Id | Original, callers | What it does |
|---|---|---|
| C1 | `func_80099B94`; 48 state tables of 4d, C2, C3 | Reads the current state (kept for C13, C14), then the code. Code `FIRST_PERSON_EVENT`: `PlayerStatesWorld::answer_first_person_interrupt(player)` and **nothing else** (no reply, no change of state). Any other code: the family's arm (C6 to C18), `IGNORED` and `NONE` for a code no family has; then `StateMachine::set_reply(reply)`, then `set_state(next)`, in this order |
| C2 | `func_8009AB78`; about 20 state tables of 4d | Reads the transformation, then the code. `TALK`: accepted, `TALK` state. `DROP_CARRIED`: if flag `FALL_HANDLED` is clear, state timer `CARRY_COOLDOWN` is done and the transformation is the pair or Banjo alone: `AbilitiesWorld::hold_item(player, PlayerMarker::carried_item())` (`func_8008F6B8`; P2-74, group 4's N1 name), accepted. For both codes: `set_state(next)` **first, then** `set_reply` (the reverse of C1). Any other code: `AbilitiesWorld::release_held(player)`, then C1, and nothing more |
| C3 | `func_80099AA8`; 12 of 4d | Reads the code. The five queued codes (`TIME_UP`, `KILLED_FROM_AHEAD`, `KILLED`, `TIME_UP_AGAIN`, `TIME_UP_KILLED`): `Interrupt::queue(code)`. The sixteen forwarded codes (`MOUNT`, `HIT_UNGUARDED`, `CODE_32`, `HIT_FROM_MARKER_UNGUARDED`, `CLOCKWORK_RELEASED`, `CODE_62`, `CODE_63`, `FIRST_PERSON_FORBIDDEN`, `FIRST_PERSON_ALLOWED`, `BUBBLED_AGAIN`, `GIVE_ITEM`, `CODE_81`, `KNOCKBACK_ATTACKER`, `FALL_TO_DEATH`, `THROWN_HARD`, `SQUASH_ONLY`): C1, and nothing more. Every other path, also after queueing: `set_reply(IGNORED)`, `set_state(NONE)` |
| C4 | `func_800995B8`; C1's arms, C5, and 4d (3: with the literals 1 and 3, and a passed-on mode) | `CommonState::set_byte_2b(1)` first. `Marker`: `markers::prop_position_f32(args.marker)` (the original reads through a NULL marker: the port panics), `CommonState::set_hit_origin`. `Position` (the original's modes 1 and 3, the same computation): `set_hit_origin(args.position)`. `AheadOfMainPlayer`: the main player's position and yaw (the `api`'s `func_8008FE68`, `func_80090010`, level 3), `bt_core`'s `func_800EFCD8` with the code's literal length, its y cleared, the three components added, `set_hit_origin`, then `set_byte_2b(args.words[1])` (the low byte). Another mode of the original: only the first store |
| C5 | `func_800996E0`, `func_80099730`, `func_800997BC`, `func_80099840`, `func_80099B54` (C1's arms only) | `drop_to_last_health`: `VitalsWorld::health`; below 2: `change_health(-health)`, false; else `change_health(1 - health)`, true. `squashed_state(to_last_health)`: `args.words[0] :=` a literal, C4 `AheadOfMainPlayer`, `drop_to_last_health` or `change_health(-1)`, then `health`: not 0 → `form_data::hurt_state`, else `death_state` [D: the state is the result]. `hit_from_ahead`: the position, `bt_core`'s `func_800EEB9C` with the player's own yaw and the literal length, added, `set_hit_origin` (the byte +0x2B is **not** touched), `change_health(-1)`. `hurt_or_death_state(death)`: `health` first, always; `hurt_state` if `death` is false and the health is not 0, else `death_state` [D]. `mount_state`: the actor of `args.marker` (`Actors::of_marker`), its actor id into `PlayerHandover::set_word_7c`, `form_data::riding_state` [D] |

**The arms of C1** (codes by their constants, §8; "guarded": only if
`Invulnerability::state()` is not 3 **and** `Player::ignores_hits` is
false, in this order; "hurt" is `hurt_or_death_state(false)`, "dead"
`hurt_or_death_state(true)`):

| Id, family | Code: what the arm does |
|---|---|
| C6 view | `LOOK`: flags 0x25, 0x2E, 0x24 set; accepted, `request_drone(Look)`. `LOOK_FIXED`: flags 0x25, 0x3A, 0x24; `FirstPerson::set_options(6, true)`; accepted, `request_drone(Look)`. `CODE_69`: flag 0x24; if the state's class is `FLY`: flags 0x2F, 0x30, `set_options(0xE, true)`, accepted, `NONE`; else accepted, `request_drone(Look)`. `FIRST_PERSON_FORBIDDEN`: `AbilitiesWorld::allow_first_person(player, 0)`; `PlayerModel::set_shown_in_own_view(1)` (P2-72) if `CommonState::byte_3f()` is not 0; then, if `PartyWorld::is_controlled(player)` and the transformation is not the clockwork Kazooie and not `Player::in_first_person_class` and not `CameraWorld::view_is_bound(player)`: `Players::slot_of(CLOCKWORK_KAZOOIE)`, and `send_interrupt(that slot, CODE_94)` unless it is `NONE`; accepted. `FIRST_PERSON_ALLOWED`: `allow_first_person(player, 1)`; `set_shown_in_own_view(0)` if `byte_3f()` is not 0; if not `Player::is_locked`, the state has neither group 2's trait 0x10 nor `DRONE`, and `FirstPerson::mode()` is 3: `AbilitiesWorld::set_first_person` in its form `_bafpctrl_entrypoint_19`; accepted. `CODE_93`: that same call; accepted. `CODE_62`: `CommonState::set_byte_3f(1)`, `set_shown_in_own_view(0)`; accepted. `CODE_63`: `set_byte_3f(0)`, `set_shown_in_own_view(1)`; accepted. `CODE_5D`: flag 0x39 set if `args.words[0]` is not 0, else cleared; accepted |
| C7 drone | `TRANSFORM`, `BUBBLED_AGAIN`, `FALL_TO_DEATH`, `SUCKED_UNDER`, `VANISH`: accepted, `request_drone` of the same name. `BUBBLED`: `Bubbled { by: args.marker }`. `DRAGGED`: `Dragged { to: &args.position, kind: 1 }`; `DRAGGED_HURT`: `change_health(-1)` first, then the same. `FIRED`: C4 `Position`, then `FiredTo(&args.position)`. `MOUNT`: accepted, `mount_state`. `WALK_TO_ACTOR`: `AbilitiesWorld::walk_to_actor(player, &args.position, args.marker)`; accepted |
| C8 bite | `BITTEN_UNLESS_SHRUGGED`: nothing if `ignores_hits`; else `args.words[0] := 1` and on as `BITTEN`. `BITTEN`: `change_health(-args.words[0])` unless the word is 0; `health`: 0 → dead, else `request_drone(Bitten)`; accepted. `SWALLOWED`: the same with `Dragged { to: &args.position, kind: 2 }` |
| C9 knock | `PUSHED_FROM_MARKER`, `PUSHED_FROM_POINT`: nothing if `ignores_hits`; else C4 `Marker` / `Position`; accepted, `form_data::knocked_state`. `THROWN`, `THROWN_HARD`: C4 `Position`; accepted, `DIVE_BOUNCE` if `Player::in_water` is not 0 and the state's class is `DIVE`, else `knocked_state`. `KNOCKBACK_ATTACKER`: `Knockback::set_attacker(args.marker)`; accepted |
| C10 hit | `HIT_FROM_AHEAD`: `hit_from_ahead`; accepted, hurt. `KILLED_FROM_AHEAD`: `change_health` by the code's lethal literal first. `HIT_BY_EGG`: `AbilitiesWorld::egg_impact(args.marker)`, `args.words[0] := egg_hit_kind(kind) + 2`; then, guarded: C4 `Marker`, `change_health(-1)` unless `messages::send_to_marker(marker, EGG_HIT, slot)` answers 1; accepted, hurt. `HIT`: guarded and `PlayerCollisionWorld::marker_collidable`: on as `HIT_UNGUARDED`: C4 `AheadOfMainPlayer`, `change_health(-1)`; accepted, hurt. `HIT_FROM_MARKER`: guarded: on as `HIT_FROM_MARKER_UNGUARDED`: C4 `Marker`, `change_health(-1)` unless `send_to_marker(args.marker, EGG_HIT, slot)` answers 1; accepted, hurt. `HIT_FROM_POINT`: if the invulnerability's state is not 3: C4 `Position`, `change_health(-1)`; accepted, hurt. `HIT_FROM_POINT_UNGUARDED`: the same without the test. `SHOT`: if the invulnerability's state is not 3: C4 `Position`, `change_health(-args.words[0])` [**wrap:** `wrapping_neg`]; in a deathmatch (`Player::deathmatch` is some): if `health` is 0, `messages::send_to_actor_id` with the code's actor id, `PLAYER_SHOT_DEAD` and `slot * 16 \| args.words[2]` [**wrap:** `wrapping_mul`]; then `form_data::hurt_state` for the bee, else hurt; outside a deathmatch: hurt; accepted |
| C11 death | `CHOKE`: accepted; `CHOKE_DIE` if the transformation is the pair or Banjo alone (the code's mask, `TransformationId::mask`), else dead. `CRASH_OUT`: accepted, `CRASH_OUT`. `KILLED`: `change_health` by the lethal literal, `PlayerStatesWorld::announce_death`, `trigger_death`; accepted. `DROWN`: accepted, `DROWN` |
| C12 squash | `SQUASHED`, `SQUASHED_TO_LAST_HEALTH`: `AppearanceWorld::squash(player, 1)`, then `squashed_state(false)` / `(true)`. `SQUASHED_SIDEWAYS`, `SQUASHED_SIDEWAYS_TO_LAST_HEALTH`: `squash(player, 2)`, the same. All four: **`IGNORED`** with that state. `SQUASH_ONLY`: `squash(player, 1)` |
| C13 pair | `SPLIT_OFF_CLOCKWORK`, `SPLIT_OFF_PARTNER`, `SPLIT_OFF_MUMBO`: `PartyWorld::split_off` in the forms `_baduo_entrypoint_15`, `_17`, `_18` with `&args.position`; `SPLIT_OFF_GOLDEN_GOLIATH`: the form `_20` with `args.values[0]` as well; `REJOIN_AFTER_MUMBO`: `rejoin_after_mumbo`; all accepted. `REJOINED`: `PartyWorld::set_party_mode(1)`, `set_duo_state(player, 1)`, `Appearance::set_expression(1)`, `LifecycleWorld::set_transformation(player, BANJO_KAZOOIE)`, `CommonState::set_byte_3e(1)`; **not** accepted. `PAIR_PAD_LEFT`, `PAIR_PAD_LEFT_AGAIN`: `Duo::set_byte_1(0)`, `set_byte_2(0)`; accepted. `PAIR_PAD_ENTERED`: split up (`PartyWorld::is_split_up`): `set_byte_2(1)`; else `set_meeting_point(&args.position)`, `set_meeting_yaw(args.values[0] + 180)`, `set_byte_1(1)`; accepted. `PAIR_PAD_ENTERED_APART`: only split up: `set_byte_2(1)`, `set_meeting_point`; accepted. `REJOIN_OFFERED` / `REJOIN_WITHDRAWN`: `set_byte_2(1)` / `(0)`; accepted |
| C14 shoes | `WEAR_SHOES_A`, `_B`, `_C` (flags 0x10, 0x37, 0x38): the flag set, `Shoes::set_time(args.values[0])`; accepted, `fall_state` unless the state read at the top has `TALON_TROT` (then `NONE`). `WEAR_WADING_BOOTS`: flag 0xE set, `CommonState::set_float_24(args.values[0])`; accepted, `fall_state` |
| C15 movement | `FALL`: accepted, `fall_state`. `JIGGY_COLLECTED`: flag 0x1A set; `TIME_UP`: flag 6 set; `TIME_UP_KILLED`: `change_health` by the lethal literal, flag 6 set; each then accepted, `fall_state`. `TIME_UP_AGAIN`: `fall_state` **first**, then flag 0x14 set; accepted. `PLAIN_JUMP_NEXT`, `JUMP_KIND_ONE` (flags 2, 1): the flag set; accepted. `JUMP`: accepted, `JUMP`. `CLIMB`: the main player's transformation (the `api`'s `func_8008FD48`) is read first; accepted, `CLIMB` only if no control lock is on, that transformation is the pair or Banjo alone, flag `FALL_HANDLED` is clear and the player is not stable. `HALT`: accepted; `FLY` if the state's class is `FLY`; else by `LifecycleWorld::medium_class`: 1 `SWIM`, 2 `DIVE_IDLE`, 0 `form_data::resting_state` if stable, else `falling_state`, any other `NONE`; then `Physics::set_target_speed(0)`, `set_velocity(None)`. `STONY_KICKED`, `SILO_WAIT`: accepted, the state of the name. `RESET_FALL_HEIGHT`: `VitalsWorld::reset_fall_height`; not accepted |
| C16 control lock | `CONTROL_LOCKED`, `CONTROL_WAITING`, `CONTROL_LISTENING`: only if `Player::may_be_squashed` (group 2's name): accepted, the state of `form_data::state_animation(RestLocked / RestWaiting / RestListening)`. `CONTROL_FACING`: accepted, the state of `RestListening`, without the test |
| C17 item | `COUGH_OFF` / `COUGH_ON`: `PlayerEffectsWorld::set_cough(player, 1)` / `(2)`. `CLOCKWORK_RELEASED`: `ClockworkInput::unlock_clockwork_input` on the player (4d T2's player method, level 2; P2-85). `UNLIMITED_EGGS`: `AbilitiesWorld::set_unlimited_eggs(player, args.values[0])`. `SELECT_EGG`: `select_egg(player, EggKind(args.words[0] as u8))` [**wrap:** the truncation]. `TURN_INVISIBLE`: `AppearanceWorld::make_invisible(player, args.values[0])`. `GIVE_ITEM`: in a deathmatch `AbilitiesWorld::change_ammo(player, DeathmatchAmmo::egg_of_item(args.words[0]), args.words[1])`, else `CollectiblesWorld::add_to_counter(args.words[0], args.words[1])`. All accepted. `HURT_SOUND`: accepted only if `LifecycleWorld::hurt_sound(player, args.words[0])` answers true |
| C18 return point | `SET_RETURN_POINT`: `TransitWorld::return_point()`; the new point is `args.words[0]` and `[1]` as 16-bit values [**wrap:** the truncation]; `push_return_point` if it differs from the old one in either part; accepted. Without a return point the original compares with two halfwords of its stack that nothing wrote (category G): the port pushes \[A\]. `DROP_RETURN_POINT`: `pop_return_point`; accepted. `RETURN_TO_MAP`: `TransitWorld::return_to_map(player)` (4b-1's; Q-4c3-3); accepted |

Exceptions: none to O6 (the helpers return their state; the two results
of `egg_impact` come as its tuple) or O7 (§6 checks the helpers' order).
O8: `set_state`, `send_interrupt` (C6), `walk_to_actor`, `split_off` and
the health's change may change any block: every arm reads `args` into
locals before its first call that takes the world, and the entry reads
nothing of the player after the arm but stores the reply through a fresh
`player_mut`.

## 3. State (ids T…)

None of its own: the unit reads the interrupt block and the state block
and writes other blocks through their methods.

## 4. Types (ids T…)

```rust
/// T1. Where a hit came from (`func_800995B8`'s modes 0, 1 and 3, 2) [O2: closed;
/// the callers pass literals; 4d's one passed-on mode: Q-4c3-6].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOrigin { Marker, Position, AheadOfMainPlayer }

/// T2. What an arm leaves for the common end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer { pub reply: InterruptReply, pub next: PlayerStateId }
impl Answer {
    pub const IGNORED: Answer;                    // reply `IGNORED`, no state
    pub const ACCEPTED: Answer;                   // reply `ACCEPTED`, no state
    pub fn accepted(next: PlayerStateId) -> Answer;
    pub fn ignored_with(next: PlayerStateId) -> Answer; // C12
}
```

`Answer` has both fields free because the original's two locals are
independent (C12: a state without the reply; C13 `REJOINED`: neither).
`Message` gets `EGG_HIT` (28, P) and `PLAYER_SHOT_DEAD` (112, P) in 4a's
block. No catalogue entry (no original data).

## 5. Functions (ids F…)

`W: AnswerBounds`; every function starts `fn name<W: AnswerBounds>(world:
&mut W, player: PlayerSlot`. F1 to F4 are `pub` and fixed; the private
helpers' and families' names and cut are preferred.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80099B94` | `answer_interrupt(…)` | split into the entry and F10 to F22 | C1, C6 to C18 |
| F2 | `func_8009AB78` | `answer_interrupt_carrying(…)` | ported | C2 |
| F3 | `func_80099AA8` | `answer_interrupt_later(…)` | ported | C3 |
| F4 | `func_800995B8` | `set_hit_origin(…, origin: HitOrigin)` (new in `StateMachineWorld`, for 4d's three callers) | ported | C4 |
| F5 | `func_800996E0` | `fn drop_to_last_health(…) -> bool` | ported | C5 |
| F6 | `func_80099730` | `fn squashed_state(…, to_last_health: bool) -> PlayerStateId` | ported | C5 |
| F7 | `func_800997BC` | `fn hit_from_ahead(…)` | ported | C5 |
| F8 | `func_80099840` | `fn hurt_or_death_state(…, death: bool) -> PlayerStateId` | ported | C5 |
| F9 | `func_80099B54` | `fn mount_state(…) -> PlayerStateId` | ported | C5 |
| F10 to F22 | (arms of `func_80099B94`) | `fn answer_view`, `answer_drone`, `answer_bite`, `answer_knock`, `answer_hit`, `answer_death`, `answer_squash`, `answer_pair`, `answer_shoes`, `answer_movement`, `answer_control_lock`, `answer_item`, `answer_return_point`, each `(…, code: InterruptId) -> Option<Answer>` | helpers of F1 | C6 to C18 |

9 originals: 9 ported, one of them split into fourteen functions.

`AnswerBounds` (a blanket-implemented bundle in `answers.rs`) =
`ButtonBounds + ActorWorld + PendingFramework + EngineWorld + PlayerWorld
+ VitalsWorld + PlayerCollisionWorld + AppearanceWorld +
PlayerEffectsWorld + AbilitiesWorld + PlayerStatesWorld + CameraWorld +
CollectiblesWorld + TransitWorld` (`TransitWorld` also for
`return_to_map`, Q-4c3-3; `TransformationsWorld` left with P2-85's player
method). The
`api`'s three main-player readers of C4 and C15 are level 3 and called
directly (group 1 names them; in 4c §5.2.1 they are
`PlayerWorld::player_position`, `yaw_of` of the main slot and
`main_player_transformation`).

Parameters: `to_last_health` and `death` are `bool` (the originals test
them, and C1 passes literals) [O1]. `hurt_or_death_state(true)` still
asks the health first (C5), which is why it is not "just the death
state".

## 6. The cut

- `state_machine/answers.rs`: `Answer`, `HitOrigin`, the bundle, F1 to
  F9. F1's body: the code; the first-person arm; then the families in
  the order of §2, the first that answers `Some` wins (the code sets are
  disjoint, so the order is not observable); `unwrap_or(Answer::IGNORED)`;
  the reply; the state. About 30 lines.
- `state_machine/answers/`: one file per group of families, each family
  one `match` on the code with `_ => return None` documented as "not this
  family's code": `view.rs` (C6), `drone.rs` (C7), `hits.rs` (C8 to C12,
  with F5 to F9 beside their users if the porter prefers), `pair.rs`
  (C13), `movement.rs` (C14 to C16), `items.rs` (C17, C18).
- No family is over 80 lines except `answer_hit` and `answer_pair`,
  whose arms of more than four lines become private functions of the
  file (`shot`, `hit_by_egg`, `pair_pad_entered`; preferred).

**The original's three jumps into an arm** (`BITTEN_UNLESS_SHRUGGED` into
`BITTEN`, `HIT` into `HIT_UNGUARDED`, `HIT_FROM_MARKER` into
`HIT_FROM_MARKER_UNGUARDED`) and one fall-through (`KILLED_FROM_AHEAD`
into `HIT_FROM_AHEAD`) are each "a guard or a step, then the other arm's
body": the body is a private function both arms call (O7: nothing lies
between the guard and the body but the stores named in C8).

**Repeated blocks** and their helpers: "C4, `change_health(-1)`, hurt"
(five arms of C10) is `take_hit(world, player, origin) -> Answer`
(preferred), used where nothing lies between the three steps; the two
arms with the egg's message between them keep the steps inline (O7).
"flag set, then `fall_state`" (C15) stays inline: `TIME_UP_AGAIN` has the
other order.

## 7. Idioms

- An arm that needs arguments copies them first: `let args =
  world.player(player).interrupt.args;` (`InterruptArgs` is `Copy`).
- Conditions with up-calls are written as the original's `&&` chains
  (C6, C10, C15): Rust's `&&` evaluates left to right and stops like C's.
- C1's `cur_state` is read once, before the arms; C14 and `HALT` use that
  copy (an arm may have changed nothing before, but the copy is what the
  original tests).
- The flags are `PlayerFlags::set` / `clear` / `get` with the constants
  of §8; never a bare number.
- C18: `return_point().map_or(true, |old| old != new)`.

## 8. Names (ids N…)

**`InterruptId`** (one `impl` block in `state_machine.rs`; 4c §7: group 3
names what the default answers answer). (P): provisional, Q-4c3-7; a
`CODE_…` name is a placeholder of the kind of 4c's `interrupt_48`, for a
code whose answer shows no meaning. By P1-04 the interrupt names of 4d's
state groups join this block as (P), each group's list with its first
ported unit; the check of `state_hook` finds the codes still unnamed.

| Code | Constant | Code | Constant | Code | Constant |
|---|---|---|---|---|---|
| 0x04 | `PAIR_PAD_LEFT` (P) | 0x2A | `TIME_UP_AGAIN` (P) | 0x5A | `SQUASHED_TO_LAST_HEALTH` |
| 0x05 | `PAIR_PAD_LEFT_AGAIN` (P) | 0x2B | `WEAR_SHOES_C` (P) | 0x5B | `SQUASHED_SIDEWAYS` (P) |
| 0x08 | `TALK` | 0x2D | `THROWN` | 0x5C | `SQUASHED_SIDEWAYS_TO_LAST_HEALTH` (P) |
| 0x0A | `TRANSFORM` | 0x2E | `HIT_FROM_POINT_UNGUARDED` | 0x5D | `CODE_5D` |
| 0x0B | `HIT_FROM_AHEAD` | 0x2F | `DRAGGED` (P) | 0x5E | `LOOK_FIXED` (P) |
| 0x0C | `CLIMB` | 0x30 | `TIME_UP_KILLED` (P) | 0x5F | `UNLIMITED_EGGS` |
| 0x0F | `TIME_UP` (P) | 0x31 | `HIT_UNGUARDED` | 0x60 | `REJOINED` |
| 0x11 | `DROWN` | 0x32 | `CODE_32` | 0x61 | `FIRST_PERSON_EVENT` (P) |
| 0x12 | `DROP_CARRIED` | 0x33 | `HIT_FROM_MARKER_UNGUARDED` | 0x62, 0x63 | `CODE_62`, `CODE_63` |
| 0x13 | `KILLED_FROM_AHEAD` | 0x34 | `SUCKED_UNDER` | 0x66 | `WALK_TO_ACTOR` |
| 0x14 | `JUMP` | 0x35 | `JIGGY_COLLECTED` | 0x67 | `TURN_INVISIBLE` |
| 0x15 | `HALT` | 0x37 | `VANISH` | 0x68 | `FIRED` |
| 0x16 | `USE_CARRIED` (P) | 0x38 | `STONY_KICKED` (P) | 0x69 | `CODE_69` |
| 0x17 | `CUTSCENE_WORD` (P) | 0x39 | `LOOK` | 0x6A | `BITTEN` |
| 0x19 | `FALL` | 0x3A | `PAIR_PAD_ENTERED` (P) | 0x6B | `FIRST_PERSON_FORBIDDEN` |
| 0x1A | `WEAR_SHOES_A` (P) | 0x3B | `PAIR_PAD_ENTERED_APART` (P) | 0x6C | `FIRST_PERSON_ALLOWED` |
| 0x1B | `WEAR_WADING_BOOTS` | 0x3C | `SPLIT_OFF_MUMBO` | 0x6F | `BUBBLED` |
| 0x1C | `CONTROL_LISTENING` (P) | 0x3D | `REJOIN_AFTER_MUMBO` | 0x7C | `BUBBLED_AGAIN` (P) |
| 0x1D | `CONTROL_WAITING` (P) | 0x3E | `SPLIT_OFF_PARTNER` | 0x7D | `GIVE_ITEM` |
| 0x1E | `CONTROL_LOCKED` (P) | 0x3F | `SPLIT_OFF_GOLDEN_GOLIATH` | 0x81 | `CODE_81` |
| 0x1F | `HIT` | 0x40 | `REJOIN_OFFERED` (P) | 0x84 | `HURT_SOUND` |
| 0x20 | `HIT_FROM_POINT` | 0x41 | `REJOIN_WITHDRAWN` (P) | 0x89 | `KNOCKBACK_ATTACKER` |
| 0x21 | `HIT_FROM_MARKER` | 0x44 | `CRASH_OUT` | 0x8A | `SELECT_EGG` |
| 0x23 | `PUSHED_FROM_POINT` | 0x45 | `CHOKE` | 0x8B | `SILO_WAIT` |
| 0x24 | `PUSHED_FROM_MARKER` | 0x47 | `HIT_BY_EGG` | 0x8C | `RESET_FALL_HEIGHT` |
| 0x25 | `CONTROL_FACING` (P) | 0x48 | `CODE_48` | 0x91 | `FALL_TO_DEATH` |
| 0x26 | `KILLED` | 0x49 | `PLAIN_JUMP_NEXT` (P) | 0x92 | `DRAGGED_HURT` (P) |
| 0x27 | `MOUNT` | 0x4A | `JUMP_KIND_ONE` (P) | 0x93, 0x94 | `CODE_93`, `CODE_94` |
| 0x29 | `WEAR_SHOES_B` (P) | 0x4C | `SPLIT_OFF_CLOCKWORK` | 0x95 | `SET_RETURN_POINT` |
| | | 0x4D | `CLOCKWORK_RELEASED` | 0x96 | `DROP_RETURN_POINT` |
| | | 0x4E | `SHOT` | 0x97 | `RETURN_TO_MAP` |
| | | 0x51 | `BITTEN_UNLESS_SHRUGGED` | 0x98 | `THROWN_HARD` |
| | | 0x52 | `SWALLOWED` (P) | 0x9A | `SQUASH_ONLY` |
| | | 0x56, 0x57 | `COUGH_ON`, `COUGH_OFF` | | |
| | | 0x59 | `SQUASHED` | | |

**`PlayerFlagId`** (constants in group 2's block, 4c §7; decided by this
unit and `helpers`): 0x01 `JUMP_KIND_ONE` (P), 0x02 `PLAIN_JUMP` (P),
0x06 `TIME_UP_PENDING`, 0x07 `JIGGY_DANCE_HELD_PENDING`, 0x0E
`WADING_BOOTS_PENDING`, 0x0F `FALL_HANDLED`, 0x10 / 0x37 / 0x38
`SHOES_A_PENDING` / `_B_` / `_C_` (P), 0x14 `TIME_UP_AGAIN_PENDING` (P),
0x19 `TRANSFORM_PENDING`, 0x1A `JIGGY_DANCE_PENDING`, 0x24, 0x25, 0x2E,
0x2F, 0x30, 0x39, 0x3A: `LOOK_…` flags the first person reads (group 6
names them; until then `FLAG_24` and so on, placeholders), 0x41
`DEATH_MUSIC_STARTED`.

Other names: "guarded" (not invulnerable, and the state does not shrug
hits off); the **hit's origin** (the common block's first vector; group 2
confirms, `machine.md` §0.3); **hurt** / **dead** for the two outcomes of
C5.

## 9. For the specification and the adapter

- State: the roster with one player (C6's clockwork case: two); the
  interrupt block with the code's arguments; the state block with the
  code in `interrupt` (the entry reads it there); the blocks the arms
  write through other groups' methods (flags, common state, duo, shoes,
  first person, model, physics, knockback), each as far as the arm
  touches it; the state table; `form_data.md` §9's state for the arms
  that end in a look-up.
- One specification entry for `func_80099B94` with the code as an input
  restricted to the 92 codes and three others (0, `CODE_32`, 0x7FFF);
  the porter may split it into one file per family, each with its codes
  as specials, so that every arm is hit often. `func_8009AB78` and
  `func_80099AA8`: all codes of their rows and one other.
- Under `allow`: `bs_setState` (with the getter and hook stubs of
  `machine.md` §9), `func_8009E830`, the look-ups and `request_drone`,
  the helpers F5 to F9, the block and player methods of every group
  (levels 1 to 3). Stubs (level 4 of other modules), in the rows' order:
  `func_800A1718` (the health: specials 0, 1, 2, 5), `func_800A17A8`,
  `func_8008E974`, `func_800F40EC`, `func_800A3970` (`"random_bool"`),
  the duo's, shoes', first person's, squash's, cough's, eggs' and
  deathmatch's entry points named in §2, `func_8010114C` (results 0, 1,
  2), `func_80101180`, `func_800EC398` (an out-parameter), the three
  return-point functions (`func_8009EC08` with two out-parameters and a
  result), `func_800A05DC`, `_basudie_entrypoint_0` and `_1`,
  `_bsfirstp_entrypoint_26`, `func_800A9420`,
  `func_800D175C`, `func_800F911C`, `func_800956B8`.
- Thresholds: C5's "below 2" (health 1 and 2); C8's and C10's word 0 at
  0; C15's `medium_class` 0 to 3.
- Wraps: C10 `SHOT` with word 0 at `i32::MIN`; C17 `SELECT_EGG` with a
  word beyond a byte; C18 with words beyond 16 bits.
- C18 without a return point is outside the domain (the original reads
  its stack) \[A\].
- Unit tests: the code sets of the thirteen families are disjoint and
  cover the 92 codes (a table test over all `InterruptId` constants);
  `Answer::ignored_with`; C2's order (state, then reply) with a fake
  world that records calls.

## 10. Considered and rejected

- **One `match` of 92 arms in one function:** 549 lines in the original;
  the planner brief's limit.
- **A function per code:** 92 functions, most of two lines; the families
  keep an arm beside its neighbours.
- **The entry's `match` naming every code and the family** (two lists of
  codes): the families' own `match`es are the one place a code is
  written; the unit test checks that they are disjoint.
- **`Result`- or `Option<PlayerStateId>` as an arm's result:** C12 and
  `REJOINED` need the two fields independent.
- **An `enum Interrupt` with payload decoded at the top** (the mapping's
  note): 4c §10; the arguments are read where an arm needs them.
- **`set_hit_origin(mode: i32)`:** the callers pass literals [O2]; modes
  1 and 3 compute the same.
- **Returning the reply from the hook:** 4c §6.2.

## 11. Open questions

`machine.md` §11 (answered 2026-11-16 and 2026-11-18): Q-4c3-1, Q-4c3-3 (`return_to_map`), Q-4c3-6
(`HitOrigin`; C18's domain), Q-4c3-7 (every (P) and `CODE_…` of §8, the
flag names, `EGG_HIT`, `PLAYER_SHOT_DEAD`).

## 12. Checks

- [x] All nine functions read in full; each once in §5; the 92 codes
      counted against the `switch` (each in exactly one family).
- [x] Stop points: none (no float-to-integer conversion, no division).
      Wraps: C10, C17, C18, named.
- [x] Thresholds: §9.
- [x] Pointers: markers as `Option<MarkerId>`; no table but
      `form_data`'s.
- [x] Closed sets and flags: O1 (two `bool` parameters), O2 (`HitOrigin`;
      `InterruptId` is 4c's newtype with a stated "any other code").
- [x] No `&mut` output. The function over 80 lines has its helpers (§6);
      no signature over four parameters.
- [x] Repeated blocks: §6, with O7 checked.
- [x] Declarations compile (`workers/p4c/g3/src/decl.rs`).
- [ ] Not checked: the [D] results of C5 against the assembly (the
      callers use them as states); the meaning of the codes marked (P);
      the callees' contracts beyond their heads (`func_8008ED88`,
      `_suegg_entrypoint_6`, the duo's four split functions); whether a
      state table of 4d names C1 for a state that can receive a code
      whose arm reads through a NULL marker.
