# Plan: `actors::player::state_machine`, the state block and the table (from `core2/1E77A20.c` (16 functions), `core2/1E76360.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group 4c-3; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** APPLY_DECISIONS #3 to #7 (Q-4c3-2,
>   -4, -7, -9, -10) and §E's answers to Q-4c3-6, -11, -12 (§11); the
>   catalog's entries against the group: P1-02 (`StateScratch::byte` /
>   `set_byte`, T5, F24), P1-04 (4d's state, interrupt and `IdleMode`
>   names, T4), P1-05 (`StateTraits`, T3), P2-85
>   (`ClockworkInput::unlock_clockwork_input`, §0.3, `answers.md` C17),
>   P4-11 (`timers.md` F14); 4c's renames P1-07, P2-72, P2-74 in the rows
>   that call them (`wave4/APPLY_B.md` §1, §5). Open: the names of the
>   traits 0x1 and 0x800 (T3; `APPLY_B.md` §3).
> - **State (2026-11-16):** all eight unit plans written; the declarations
>   compile (`workers/p4c/g3`, `cargo check` clean against the snapshot
>   `af49620`). Nothing of the scope is open.
> - **Cut into units** (234 functions; §0.1): `machine` (this file),
>   `interrupt`, `control`, `timers`, `helpers`, `answers`, `drone`,
>   `form_data`.
> - **Read in full:** the planner brief, both group briefs, 4c's
>   `INTERFACE.md` (§5.4.1 for the blocks of groups 1 to 6 by the copied
>   declarations, §5.4.2 by grep), 4d's §3.5, §4.1, §4.3, §5.2.1
>   (`PlayerStatesWorld`), Q-4d-3 and Q-4d-5, `QUESTIONS_W4_W5.md`, 4b §5.1,
>   `PORTING_GUIDE` §1, §3, §6.1 to §6.8, `REVIEW_CRITERIA` §4 and §5,
>   `VERIFICATION` §3 (callees, stubs, I15 to I19), the rules R-1.x, R-4.x,
>   R-5.x by their ids; one 4a group plan as the model
>   (`4a/g3/player_sense.md`).
> - **Not read, or only by grep for the group's symbols:** stage F's
>   decision record, `ARCHITECTURE.md` (its patterns and D-20 / D-27 are
>   taken as 4c's interface plan restates them), `VERIFICATION` §4, the
>   4a, 4b and 5-0 interface plans beyond 4b §5.1, `PORTING_GUIDE` §7 and
>   §8, `mapping/types.toml` beyond 4c §4.1's list of catalogue names. A
>   plan check should weigh §9 of each plan (the specification's needs)
>   against `VERIFICATION` §4 for that reason.
> - **C read in full:** every function of the mapping's parts of the group:
>   `bastatetimer.c`, `1E6B700.c`, `1E72EA0.c`, `1E76360.c` (the code; the
>   table through `states.py`), `1E76500.c`, `1E77A20.c` (the 16),
>   `1E78BF0.c` (whole), `1ECE0B0.c` (the 32), `ba/data.c`, `ba/drone.c`,
>   `ba/dronemem.c`, `ba/statemem.c`, `ba/timer.c`. Of the callers and
>   callees outside the group: the short ones in full (about 45; the lists
>   are `workers/p4c/g3/tools/ext.txt` and `callers.txt`), the long ones
>   (`func_800F40EC`, `func_800F3ED0`, `func_800F424C`) by their heads.
> - **Scripts** (`workers/p4c/g3/tools/`): `calls.py list|callees|ext|callers`
>   (the group's call graph against the interface plan's names),
>   `fns.py <n> <name>…` (functions by name), `dumpmap.py`, `rows.py`,
>   `bits.py` (the state table's families per id and trait), `check.sh`.
> - **Next:** the author's answers to Q-4c3-1 to Q-4c3-13 (§11); then the
>   porters, in the order of §0.1.

## 0. The group

### 0.1 The cut

| Unit, plan | Rust files (`actors/player/…`) | Originals | Functions | Lines of C |
|---|---|---|---|---|
| `machine` (this file) | `state_machine.rs` (root: the block, the table's readers, `set_state`, `send_interrupt`, the constants) | `1E77A20.c` (16), `1E76360.c` (7) | 23 | 200 (and the table) |
| `timers` (`timers.md`) | `state_machine/state_timers.rs`, `state_machine/timers.rs` | `bastatetimer.c`, `ba/timer.c` | 23 | 180 |
| `control` (`control.md`) | `state_machine/control_mask.rs`, `death_trigger.rs`, `control_locks.rs` | `1E6B700.c`, `1E76500.c` | 23 | 307 |
| `interrupt` (`interrupt.md`) | `state_machine/interrupt.rs` (the arguments, the queue), `state_machine/requests.rs` (the senders) | `1E72EA0.c` (18), `1ECE0B0.c` (32) | 50 | 480 |
| `form_data` (`form_data.md`) | `state_machine/form_data.rs` | `ba/data.c` | 40 | 513 (and the tables) |
| `drone` (`drone.md`) | `state_machine/drone.rs`, `state_machine/state_memory.rs`, `states/memory.rs` (declarations) | `ba/drone.c`, `ba/dronemem.c`, `ba/statemem.c` | 43 | 333 |
| `helpers` (`helpers.md`) | `state_machine/helpers.rs` | `1E78BF0.c` (23) | 23 | 300 |
| `answers` (`answers.md`) | `state_machine/answers.rs`, `state_machine/answers/*.rs` | `1E72EA0.c` (9) | 9 | 640 |

Order (a unit calls the ones above it directly): `machine`, `timers`,
`control` and `interrupt` (they need only `machine`), `form_data`, `drone`,
`helpers`, `answers`. The files are leaves of the mapping's module
`state_machine` (private submodules re-exported by the root) except
`form_data`, `drone`, `state_memory` and `timers`, which are the mapping's
own modules.

### 0.2 How the group's functions are reached — fixed (4c §5.1)

- **Inside `state_machine` and its leaves a call is direct** (4b §5.1,
  "in the same module"): `answer_interrupt` calls `set_state`,
  `request_drone` and `form_data`'s look-ups as functions; a unit's
  specification lists them under `allow`, and the only stubs of the
  state machine's own that such a test sees are the state table's getters
  (`StateTableWorld::state_hook`).
- **Levels 1 to 3** (block methods, `impl<W> Player<W>` methods in the
  group's files, readers with the bound `PlayersState` alone) are called
  directly by every module of the player.
- **Level 4 from another module:** `StateMachineWorld` (4c §5.2.1). The
  methods this group adds to it by R-up are listed per unit in §5 of each
  plan; the name is the function's.
- **Bound bundles** (blanket-implemented, in `state_machine.rs`):
  `SendBounds` = `PlayersState + StateTableWorld`; `FormBounds` =
  `PlayersState + LifecycleWorld`; `DroneBounds` = `FormBounds +
  StateTableWorld`; `ButtonBounds` = `DroneBounds + PlayerInputWorld +
  PartyWorld`; `DeathBounds`, `AnswerBounds`: `control.md`, `answers.md`.
- **The group's lifecycle steps** (4c §3.4; group 2's `LifecycleStep`
  forwards to these): init `Player::release_drone_memory`,
  `release_state_memory`, `StateHelpers::reset`, `Drone::reset`,
  `StateMachine::reset`, `ControlMaskStack::reset`, `reset_death_trigger`,
  `Interrupt::reset`, `ControlLocks::reset`, `StateTimers::reset`
  (`func_8009CBFC` is empty: no item); free `release_death_trigger` (the
  four other free functions of the group are empty); update
  `replay_queued_interrupt`, `update_control_locks`, `update_state_timers`,
  `update_state`, `update_death_trigger`.

### 0.3 What the group asks of others by R-up

New methods (each named by the callee's module; the owner confirms):

| Callee | Asked of | Method |
|---|---|---|
| `func_800A34AC`, `func_800A34CC`, `func_800A3538`, `func_800A3544`, `func_800A3404` (`1E7BFA0.c`) | group 2, `CommonState` (block methods) | `set_hit_origin(&mut self, point: &Vec3)`, `set_byte_2b(&mut self, value: u8)`, `set_wanted_transformation(&mut self, value: u8)`, `set_byte_3f(&mut self, value: u8)`, `byte_3f(&self) -> u8` (the two `byte_` names are placeholders of Q-4c-7's kind) |
| `func_8009EAE8` (`1E78170.c`) | group 2, `PlayerHandover` | `set_word_7c(&mut self, value: u32)` |
| `func_800956B8` | group 2, `VitalsWorld` | `reset_fall_height(player)` (or a player method, if it needs no world: it copies the position into the fall-damage block) |
| `func_800F911C` | group 1, `PartyWorld` | `set_party_mode(mode: PartyMode)` (it pauses the air's timer around mode 3) |
| `func_8008E23C`, `func_8008DAA8` | groups 2 and 1 | as §5.2.1: `PartyWorld::is_split_up`, `is_controlled` |
| `func_8009337C` | group 5, `PlayerModel` | `set_shown_in_own_view(&mut self, value: u8)` (the setter of `shown_in_own_view`, 4c-5's name, P2-72) |
| `func_8008CA4C`, `baanim_setDurationRange`, `func_8008C9F0`, `baanim_getAnimCtrlPtr` | group 5, `PlayerAnimation` | `set_update_mode(mode: PlayerAnimUpdateMode)`, `set_duration_range(min, max)`, `set_speed_range(…)` (four floats), `controller_mut()` (4c §5.2.2) |
| `func_8009D2D8` | group 4, `TurnControl` | `set_mode(&mut self, mode: TurnMode)` |
| `func_8009EC08`, `func_8009EB24`, `func_8009EBD0` (`world::transit`) | 4b, `TransitWorld` | `return_point() -> Option<(i16, i16)>`, `push_return_point(map, entrance)`, `pop_return_point()` |
| `func_800A9420`; `func_800A4C48` with `func_800CA7E4` | 4b group 3, `CameraWorld` | `view_is_bound(player) -> bool`; `player_view_position(player) -> Vec3` (one method for the two calls, 4b's rule) |
| `func_800FC240`, `func_800FCCD4`, `func_800FE4E4` | 4a group 3, `MusicWorld` | `fade_other_tracks(volume, time)`, `track_is_playing(track) -> bool`, `stop_theme()` |
| `_bsjig_entrypoint_4`, `_bswalk_entrypoint_22`, `_bsfirstp_entrypoint_25` | 4d, `PlayerStatesWorld` | `jiggy_dance_cancel(player)`, `choose_walk_animation(player, speed)`, `move_first_person(player, speed)` |
| `_bababykaz_entrypoint_14` | 4d T2, `ClockworkInput` on `Player<W>` (level 2) | `unlock_clockwork_input(&mut self)`, called on the answering player (P2-85; no world method) |

Existing names used: 4d's `trigger_death`, `announce_death`,
`answer_first_person_interrupt`; 4a's `send_to_marker`, `send_to_actor_id`,
`broadcast`, `Actors::of_marker`, `markers::prop_position_f32` (stage F,
direct); `CollectiblesWorld::add_to_counter`; `TransitWorld::restart_as`;
`SessionWorld::in_replay_mode` (`func_800D395C`), `CutsceneWorld::in_cutscene`.

## 1. Summary

The state block of a player (previous, current and next state, the
interrupt being delivered and its reply), the readers of the state table's
two ROM columns, and the three functions that run a state's hooks:
`set_state`, `send_interrupt`, `update_state`. The root file also declares
the constants of the id spaces group 3 names (§4).

Shape: `StateMachine` is a block with eleven accessors; `state_has` and
`state_class` are free functions over the table; the three drivers are
world functions with the bound `PlayersState + StateTableWorld` that ask
the getter for a hook, copy it out and call it (4c §5.3 cases 1 and 2).

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `bs_setState`; 364 callers | writes `next`, `previous`, `current` | for a state other than 0: the getter of the **current** state with script 0, twice if the first answer is not NULL (test, then the call's operand), the exit hook; the getter of the **new** state with script 1, once or twice, the enter hook | `next := state` lies before the exit hook; `previous := current; current := next; next := 0` lie between the hooks. A hook may call `set_state` again: the stores of the inner call happen inside the outer one, and the outer one then goes on with what the block holds (it copies `next`, which the inner call has cleared) | state 0: nothing at all (no store, no call). States: rows with and without a getter, hooks NULL or not, each independently |
| C2 | `func_8009E7C8`; 24 senders of the group, 5 others | writes `interrupt`, `reply` | the getter of the current state with script 3, once or twice; the interrupt hook | `interrupt` keeps the low 16 bits of the code [wrap: `as i16`]; `reply := 1` before the hook; the result is the reply after the hook, sign-extended | codes beyond 0x7FFF (specials 0x8000, 0x12345); the hook's stub writes the reply (a callback with `then`, or the reply left at 1) |
| C3 | `func_8009E83C`; the lifecycle's update | reads `current` | the getter of the current state with script 2, **once**; the update hook | – | getter NULL / not |
| C4 | `func_8009E674`, `E69C`, `E6C4` (30, 10, 11 callers) | `current`, `next`, `previous`; the row's traits | – | [D] the three have no `return`: the result is `state_has`'s (0 or 1), as the callers use it | – |
| C5 | `func_8009E71C`, `E74C`, `E77C` (9, 26, 24) | the same; the row's class | – | the class is compared as a 16-bit value with the argument as a word: an argument outside -0x8000..0x7FFF never matches | classes of the table and one beside |
| C6 | `bs_getCurrentState`, `bs_getNextState`, `bs_getPreviousState`, `func_8009E6EC` | one field | – | `func_8009E6EC` returns the halfword sign-extended | – |
| C7 | `func_8009E830`; 44 callers, all with a literal 1 or 2 | writes `reply` | – | the low 16 bits of the argument [O5: narrowed to `InterruptReply`, Q-4c3-6] | 1, 2 and one other value |
| C8 | `func_8009E7AC`; the lifecycle's init | clears the three ids | – | `interrupt`, `reply` and +0x10 keep their bytes | – |
| C9 | `func_8009CA70` (24 callers) | the row's traits | – | 1 if any bit of the mask is set; the row is read without a range test | a state beyond the table panics (the original reads beside it) [Q-4c3-6] |
| C10 | `func_8009CBDC` (15) | the row's class | – | the halfword, sign-extended | as C9 |
| C11 | `func_8009CAAC`, `CAF8`, `CB44`, `CB90`; only C1 to C3 and `func_800F6C1C` (the `api`) | the row's getter | the getter with the script 0, 1, 3, 2 | NULL for a row without a getter, else what the getter hands out | – |

Exceptions: none to O6 or O7. O8: the hooks of C1 and C2 reach the block
they are called from through the world; the three drivers hold no borrow
of the player across a hook (4c §5.3 step 3), read `current` again after
the exit hook, and C2 reads `reply` after the hook.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x120 (0x14 bytes) | game state | `StateMachine` (T1) |
| `D_80117F30`: id, class, traits per row | initialised data | `Players::state_table: Vec<StateRow>` (4c T8), loaded by `bt_game`'s loader |
| `D_80117F30`: the getter per row | a table of functions | `StateTableWorld::state_hook` (4c §6.1); 4d's `match` |
| +0x10 of the block | unknown | `unknown_10: u32`: no function of the group reads or writes it, and a search of `src/` for the block's struct field and for the offset behind the block's pointer found no use \[A: the search covers the two spellings the group's TUs use, not every cast\]; it stays a placeholder that no unit touches (L1 does not apply) |

## 4. Types (ids T…)

```rust
/// T1. +0x120, 0x14 bytes. All fields `pub` [O11].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateMachine {
    pub previous: PlayerStateId, // +0x00
    pub current: PlayerStateId,  // +0x04
    pub next: PlayerStateId,     // +0x08
    pub interrupt: i16,          // +0x0C: the code's low 16 bits, as stored [O5]
    pub reply: InterruptReply,   // +0x0E
    pub unknown_10: u32,         // +0x10
}
```

Constants (one `impl` block per type, in `state_machine.rs`; fixed unless
marked (P), a provisional name of Q-4c3-7):

- **T2 `StateClass`**, all 22 values of the table, named by the families
  that carry them (`states.py classes`): `PAIR` 0, `BEE` 1, `LEDGE_HANG` 2,
  `STONY` 3, `FIRST_PERSON` 5, `MUMBO` 6, `GOLDEN_GOLIATH` 7,
  `WADING_BOOTS` 8, `FLY` 9, `CLIMB` 10, `DIVE` 11, `DETONATOR` 12,
  `VAN` 13, `TAXI_PACK` 14, `SUBMARINE` 15, `TREX_SMALL` 16,
  `TREX_LARGE` 17, `SACK_PACK` 18, `SHACK_PACK` 19, `SNOOZE_PACK` 20,
  `WASHING_MACHINE` 21, `SNOWBALL` 22. (The class numbers are literals of
  the code in `ba/data`, `1E72EA0.c`, `1ECD170.c` and the states; which
  family carries a class is read from the table and not written here.)
- **T3 `StateTraits`**, the bits group 3 decides on: `DRONE` 0x8,
  `TALON_TROT` 0x40 (4c §7's "the shoes do not interrupt it": the fourteen
  talon-trot states carry it), `CARRYING` 0x400; and, by Q-4c3-8,
  `KAZOOIE_GLIDE` 0x200 and `BEE_FLYING` 0x4000. By P1-05 the group also
  declares, as (P), the names 4d's state groups gave the bits that 4c §7
  leaves to group 2's readers: `UNDERWATER` 0x2 (4d S3, P1-06),
  `HIDDEN_FROM_ACTORS` 0x4 (S3), `NO_MELT` 0x10 (T1), `CLOCKWORK_KAZOOIE`
  0x20 (T2), `IN_WATER` 0x1 (S3; T1 had `SWIMMING`; both read the mask 1)
  and `WALL_WALK` 0x800 (S4; S2 had `CLAW_CLAMBER`), the last two by
  `wave4/APPLY_DECISIONS.md` #27.
- **T4 `PlayerStateId`**, the states the group's code names by a literal:
  `JUMP` 0x05, `CLAW_SWIPE` 0x06, `FLAP_FLIP` 0x12, `BEAK_BARGE` 0x13,
  `TALON_TROT` 0x14, `TAKE_OFF` 0x23 (P; a state of the fly family), `FLY` 0x24, `WADING_BOOTS` 0x25,
  `DIVE_IDLE` 0x2B, `SWIM` 0x2D, `TWIRL` 0x31, `JIGGY_DANCE` 0x34,
  `TALK` 0x3C, `SILO_WAIT` 0x42, `JIGGY_DANCE_HELD` 0x44 (P),
  `KAZOOIE_WADING_BOOTS` 0x47, `CLIMB` 0x4F, `TIMEOUT` 0x53, `DROWN` 0x54,
  `REBOUND` 0x56, `REMOVED` 0x5A (the lifecycle's free sets it; a row
  without a getter), `REST_LOCKED` 0x73, `REST_LISTENING` 0x74,
  `REST_WAITING` 0x75, `RIDE_CHUFFY` 0x7C (P), `DIVE_BOUNCE` 0xA2,
  `STONY_KICKED` 0xB5 (P), `RIDE` 0xB7, `PACK_WHACK` 0xE4,
  `CRASH_OUT` 0x11F, `CHOKE_DIE` 0x120, `RIDE_THIRD` 0x12A (P),
  `RIDE_FOURTH` 0x12B (P), `FLAMETHROWER` 0x18A. A state another group
  names by a literal is added to the same block by that group (R-bit).
  By P1-04 the state, interrupt and `IdleMode` names of 4d's state groups
  (S1 to S5, T1 to T3) go into this block (and `InterruptId`'s,
  `IdleMode`'s) as (P), each group's list with its first ported unit;
  the check of `state_hook` finds the rows still unnamed. `STONY_KICKED`
  stays the group's (P3-03).
- **T5 `StateScratch`'s byte access** (4c T30, P1-02): `byte(index)` and
  `set_byte(index, value)`, the index in bytes from +0x15C (0 to 15, the
  four words), big-endian as the original: byte 0 is the high byte of
  `words[0]`. The byte order is written once here; 4d's families name
  their bytes through it (S2, S3, T1, T3). An index beyond the words
  panics.
- **`InterruptId`:** `answers.md` §8. **`DroneMode`:** `drone.md`.
  **`ControlLock`, `ControlMask::ALL`:** `control.md`.
  **`PlayerStateTimerId`:** `timers.md`.

Catalogue: `StateMachine` (origin `struct bs_state_s`; aliases
`F8009E7C8`, `Struct8009E74C`); `StateRow` is 4c T8's.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_8009E5C0` | – | dropped: a size function (D-20, 4c §3.4) | – | fixed |
| F2 | `bs_setState` | `set_state<W: PlayersState + StateTableWorld>(world: &mut W, player: PlayerSlot, state: PlayerStateId)` | ported | C1 | fixed |
| F3 | `func_8009E7C8` | `send_interrupt<W: PlayersState + StateTableWorld>(world, player, interrupt: InterruptId) -> InterruptReply` | ported; `func_800F7B9C` merges into it (`interrupt.md` F19) | C2 | fixed |
| F4 | `func_8009E83C` | `update_state<W: PlayersState + StateTableWorld>(world, player)` | ported (a lifecycle step) | C3 | fixed |
| F5 to F7 | `func_8009E674`, `E69C`, `E6C4` | `StateMachine::current_has`, `next_has`, `previous_has(&self, table: &[StateRow], traits: StateTraits) -> bool` | ported | C4 | fixed (4c §5.4.1) |
| F8 to F10 | `func_8009E71C`, `E74C`, `E77C` | `StateMachine::current_is`, `next_is`, `previous_is(&self, table: &[StateRow], class: StateClass) -> bool` | ported | C5 | fixed |
| F11 to F13 | `bs_getCurrentState`, `bs_getNextState`, `bs_getPreviousState` | `StateMachine::current`, `next`, `previous(&self) -> PlayerStateId` | ported | C6 | fixed |
| F14 | `func_8009E6EC` | `StateMachine::interrupt(&self) -> InterruptId` | ported | C6 | fixed |
| F15 | `func_8009E830` | `StateMachine::set_reply(&mut self, reply: InterruptReply)` | ported | C7 | fixed |
| F16 | `func_8009E7AC` | `StateMachine::reset(&mut self)` | ported (a lifecycle step) | C8 | fixed |
| F17 | `func_8009CA70` | `state_has(table: &[StateRow], state: PlayerStateId, traits: StateTraits) -> bool` | ported | C9 | fixed |
| F18 | `func_8009CBDC` | `state_class(table: &[StateRow], state: PlayerStateId) -> StateClass` | ported | C10 | fixed |
| F19 to F22 | `func_8009CAAC`, `CAF8`, `CB44`, `CB90` | the up-call `StateTableWorld::state_hook(state, StateScript::Exit / Enter / Interrupt / Update)` | merged into the up-call: no body in 4c; the row's getter and its `match` are 4d's `player::states::state_hook`, which carries the four aliases (Q-4c3-10) | C11 | fixed |
| F23 | `func_8009CBFC` | – | dropped: an empty function (the lifecycle's init step has an empty arm) | – | fixed |
| F24 | – (new, P1-02) | `StateScratch::byte(&self, index: usize) -> u8`, `set_byte(&mut self, index: usize, value: u8)` | new: T5's byte access | – | fixed (4c §4.2 T30) |

23 originals: 17 ported, 4 merged into an up-call, 2 dropped; F24 is new. C5's
parameter is `StateClass` (the callers pass literals of the table's
classes; the wide-word case of C5 is outside the typed domain, Q-4c3-6).

## 6. The cut

One file, `state_machine.rs`: the constants, `StateMachine` and its
accessors, the two table readers, the three drivers, the bound bundles
(§0.2), and `StateMachineWorld` (4c: the trait lives in the root file). No
function is over 25 lines. A private helper (preferred):
`call_hook(world, player, state, script)`: asks the getter, and if it
hands out a hook asks it **again** and calls what the second answer gives
(C1, C2); `update_state` asks once and does not use it.

## 7. Idioms

- C1: the original evaluates the getter twice per hook, and the second
  answer is the one called. Write it as two up-calls; do not cache the
  first answer (the call log would lose a call).
- C1: after the exit hook, read the block again (`world.player_mut(…)`)
  for the three stores; never keep `next` in a local across the hook.
- C4, C5: the table comes from `world.players().state_table`; a level-4
  caller reads the flag into a local before its next call that takes the
  world.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `state->unkC`, `->unkE` (`F8009E7C8::interrupt`, `result`) | `interrupt`, `reply` (4c N11) |
| script 0 to 3 | `StateScript::Exit`, `Enter`, `Update`, `Interrupt` (4c T7) |
| state 0x5A | `REMOVED`: the state a player is put in when it is freed |

## 9. For the specification and the adapter

- State: the roster with one player; the block `StateMachine` (five
  fields and `unknown_10` as four bytes); the state table as a global
  block of rows (id, class, traits, and the getter as a callback field,
  I19, `nullable`).
- C1 to C3: `allow` the four accessors of F19 to F22; the getter is a
  callback stub with the script as its argument whose result is a second
  callback (the hook), `nullable`. If the harness cannot let a callback
  stub hand out a callback's address, that is the missing feature to
  report (4c §9 assumes it; Q-4c3-10: the runner's I21 and I23 now exist,
  and the coordinator checks it in this group's plan check). The hook's stub for C2 goes on in
  `func_8009E830` (`then`, with a fixed reply) in a second specification
  file, so that a reply other than 1 is compared.
- C1 nested: a specification file whose exit hook goes on in
  `bs_setState` itself (`then`, a fixed second state): the outer call's
  stores after the inner one are the case.
- C2: specials for the code as in the row.
- O2 newtypes: states 0, a row with and without getter, the last row;
  the candidate panics beyond the table (C9), so the domain ends at the
  table's last row.
- Unit tests: `state_has` for a mask of several bits (any bit counts);
  the panic beyond the table.

## 10. Considered and rejected

- **A cached hook in `set_state`** (one up-call per hook): the original
  asks twice, and the stub log is compared [R-7.4].
- **`interrupt: InterruptId` in the block:** the block holds 16 bits; the
  getter widens [O5].
- **`set_state` returning whether a hook ran, an `enum` for the reply:**
  the reply is a field senders and hooks share (4c §6.2).
- **`Option<PlayerStateId>` for "no state":** 4c T4 keeps the word; 0 is
  `PlayerStateId::NONE`.
- **Empty Rust functions for `func_8009CBFC` and the size function:**
  nothing to compare; the lifecycle's step list is group 2's.

## 11. Open questions (the group's; ids Q-4c3-…)

Against the interface plan 4c (each planned as that plan says, unless the
question states an assumption):

- **Q-4c3-1. `form_data`'s look-ups are level 4, not level 2 (4c §6.3).**
  The classifier calls `LifecycleWorld::medium_class` and
  `movement_class`, which §5.2.1 fixes as world functions. Blocks:
  `form_data` F1 to F40, the bounds of `drone`, `helpers`, `answers` and
  of 4d's drone modes and rest states (their 60 calls). Options: (a) every
  look-up a world function of `form_data` (bound `FormBounds`), reached
  from 4d through `StateMachineWorld` methods added by R-up; the row
  readers are methods of `FormData` by profile; (b) 4d calls
  `StateMachineWorld::form_profile(player)` once (a stub that draws a
  profile) and reads `FormData`'s rows directly. Recommended: (a) as the
  group's own shape, with (b) open to 4d's planner per call (both exist).
  Assumed: (a).
  **Settled (2026-11-18, by `4d/s1/CALLEES.md` and `4d/s4/CALLEES.md`):** (a): 4d calls the look-ups (`state_animation`, `jump_profile`, `walks_on_ground`, …) at the level `form_data.md` gives them, as service methods; no 4d plan reads `FormData`'s rows directly.
- **Q-4c3-2. `Player::ignores_hits(&self, table)` (4c §5.4.1, group 2)
  cannot reach the drone's mode table**, which `Drone::mode_property`
  takes as `&FormData`. Recommended: group 2 adds the parameter. Assumed:
  `mode_property` as §5.4.1 has it.
  **Answered (2026-11-18, APPLY_DECISIONS #3):** accepted: group 2 adds the parameter, `Player::ignores_hits(&self, table: &[StateRow], data: &FormData)`; the drone's answer is `Drone::mode_property` read through `data` (4c §5.4.1; `drone.md` C2).
- **Q-4c3-3. `return_to_map` (`func_800A05DC`) is a method of
  `StateMachineWorld` in §5.2.1, and the mapping gives the function to
  `world::transit`.** No unit of group 3 ports it. Options: (a)
  `TransitWorld::return_to_map(player)`, ported with 4b's `transit`; (b)
  the mapping moves it to `state_machine` and `helpers` ports it.
  Recommended: (a). Assumed: the group calls
  `StateMachineWorld::return_to_map` (the interface plan's place) from
  `control` and `answers`.
  **Settled (2026-11-18, by `4b/g1/transit.md`):** (a): `TransitWorld::return_to_map(player)`, ported with 4b-1's `transit`; `4d/s2/scenes.md` and `4d/t3/golden_goliath.md` call it there.
- **Q-4c3-4. `HitSource` for `hit` and `push` (§5.2.1).** `hit` has a
  form without a source that carries a word (`func_800F798C`); `push` has
  none. Recommended: `HitSource::{Unlocated { side: i32 }, Marker(Option<MarkerId>),
  Point(&Vec3)}`, `push` documented to take the last two (the concrete
  `World` panics on the first). Assumed: that; the group's own items are
  five functions (`interrupt.md` F25 to F29).
  **Answered (2026-11-18, APPLY_DECISIONS #4):** accepted: `HitSource::{Unlocated { side: i32 }, Marker(Option<MarkerId>), Point(&Vec3)}` in 4c §5.2.1; `push` takes the last two, the concrete `World` panics on `Unlocated` (`interrupt.md` F27 to F29).
- **Q-4c3-9. `Drone::on_arrival` as `Option<(fn, i32)>` (4c §3.5) loses
  the argument's bytes when the hook is NULL:** `_badrone_entrypoint_5`
  clears the hook and leaves the argument, `_11` stores a NULL hook with
  an argument. Options: (a) two fields, `on_arrival:
  Option<fn(&mut W, i32, PlayerSlot)>` and `on_arrival_argument: i32`; (b)
  the tuple, the specifications narrowed to "hook not NULL" for `_11` and
  the argument's bytes left out of `_5`'s comparison. Recommended: (a).
  Assumed: (b), as the interface plan declares it (`drone.md` T1).
  **Answered (2026-11-18, APPLY_DECISIONS #6):** (a): two fields, `on_arrival: Option<fn(&mut W, i32, PlayerSlot)>` and `on_arrival_argument: i32`; 4c §3.5 and `drone.md` T1, C4, C6 and §9 changed, the assumed (b) moves to `drone.md` §10.
- **Q-4c3-10. The four getter accessors (F19 to F22) have no Rust body in
  4c.** They follow from §5.2.1's row for `state_hook`; with Q-4d-3 (a)
  the aliases sit on 4d's `state_hook`. Two details for §5.3 step 5:
  `func_8009E83C` asks the getter once, and the hook called is the second
  answer. To confirm by the coordinator with Q-4d-3: a callback stub that
  hands out a callback's address.
  **Answered (2026-11-18, APPLY_DECISIONS #7):** the runner's I21 and I23 now exist; the coordinator checks the callback stub in 4c-3's plan check (the porting session, §5 point 6).
- **Q-4c3-8. Two deciders for the traits 0x200 and 0x4000 (4c §7).**
  `form_data`'s classifier decides on both (a profile each); §7 gives
  0x200 to the `api`'s caller and 0x4000 to group 2. Recommended: group 3
  declares `KAZOOIE_GLIDE` and `BEE_FLYING` (the table shows which states
  carry them), `in_trait_4000_state` becomes `is_bee_flying`. Assumed:
  the two constants in group 3's block.
  **Settled (2026-11-18, by `4d/s3/kazooie_glide.md`, `4d/t2/clockwork_kazooie.md`, `4d/s2/trot_shoes_wonderwing.md`; P1-05):** group 3 declares `StateTraits::KAZOOIE_GLIDE` 0x200 and `BEE_FLYING` 0x4000; the 4d plans use them as 4c-3's.

For the author:

- **Q-4c3-5. `ba/statemem` and `ba/dronemem` (4d §3.5, Q-4d-5 (c)).** The
  allocation takes the variant, not a size (`Player::hold_state_memory(memory:
  StateMemory)`), and `drone` declares `StateMemory` and `DroneMemory` in
  `actors/player/states/memory.rs` as 4d §4.3 has them. Recommended:
  accept; the ten blocks of the transformations are then group 2's to
  declare with `Player<W>`.
  **Settled (2026-11-18, by `4d/INTERFACE.md` §3.4, Q-4d-5 (c), accepted):** 4c's porting declares the blocks and the two memories as 4d §4.3 has them; the variant replaces the size, as `drone.md` F18 plans.
- **Q-4c3-6. Narrowed domains [O5].** State ids within the table (C9);
  `InterruptReply` 1 and 2 for `set_reply` and `StateClass` as a halfword
  (C5, C7); timer ids 0 to 9 and 0 to 14; the control mask's count 0 to 3
  (1 to 3 for `allows`), the control locks' count 0 to 8 (1 to 8 for
  `target` and `set_target`); the death trigger's byte 0 to 3; drone modes
  0 to 15 for the mode table; `FormProfile` as produced by the classifier;
  `AnimationTable`, `StepSoundTable`, `HitOrigin` (the callers pass
  literals). Recommended: accept all, with Q-4c-9 for the slot.
  **Answered (2026-11-16, §E):** accepted after the explanation (O5), with Q-4c-9's exception for the slot: where `PlayerSlot::NONE` arrives unchecked the original's behaviour is kept (P1-21).
- **Q-4c3-7. Provisional names (P).** Named from the answer or the table
  alone, to be renamed when the sender or the family is planned: the
  `InterruptId` constants marked (P) in `answers.md` §8 and the `CODE_…`
  ones; `ControlLock::{LOCKED, LISTENING, WAITING, FACING}` and the three
  rest tables named after them; `FormProfile::{KazooieSwapping,
  BanjoSwappingInWater}` (the party's mode 3, group 1's to name);
  `FormData::{walks_on_ground, turns_in_rest}`; `Drone::{look_point,
  drag_kind, pass_through}`; the states marked (P) in §4;
  `PlayerStateTimerId::CARRY_COOLDOWN` (timer 0; its setter is not in the
  group); `interrupt_48`, `knock_from`, `fire_to`'s two values; the
  `CommonState` setters of §0.3. Recommended: accept as provisional.
  **Answered (2026-11-18, APPLY_DECISIONS #5):** accepted as provisional (P); 4d's state groups' names join by P1-04 (§4 T4).
- **Q-4c3-11. `FormData` and the hooks of `ba/data`.** The 23 tables are
  typed fields loaded by `bt_game`'s loader (R-1.10; the unit declares the
  types, not a parser); the table of three function addresses
  (`D_80801688`) is code (`SpeedAnimation`, R-4.3). Recommended: accept;
  alternative: `FormData::parse` in the unit.
  **Answered (2026-11-16, §E):** accepted (code or ROM): the tables as typed fields loaded by `bt_game`'s loader, the three addresses as code.
- **Q-4c3-12. Fixed capacities the original does not check (R-4.11):** a
  fourth control mask, a ninth control lock. The port panics; two rows for
  DEVIATIONS §1 (bugs of the original, reachability unknown: the pushes
  are paired with pops in every caller read). Recommended: accept.
  **Answered (2026-11-16, §E):** accepted (bugs of the original): the port panics, two DEVIATIONS rows.
- **Q-4c3-13. `StepTimers::count_down` and `count_up` take the frame's
  delta as a parameter** (level 1) instead of reading it (level 4): 56
  callers in 4d step a timer, and a stubbed timer would test nothing.
  `batimer_decrement` does not read the frame time when the timer is 0;
  reading it is not observable (`FrameTime::delta` is a getter).
  Recommended: accept. Assumed: as planned (`timers.md` F13, F14).
  **Settled (2026-11-18, by `4d/s1/CALLEES.md`, `4d/s3/CALLEES.md`, `4c/g6/abilities.md` C19):** every caller of `_batimer_decrement` is planned against `StepTimers::count_down(timer, delta) -> bool`.

## 12. Checks

- [x] The C of all 23 functions read in full; each once in §5. The
      twelve hit-sphere functions of `1E77A20.c` are group 4's.
- [x] Stop points and wraps: none but C2's truncation; checked per row.
- [x] No threshold comparison.
- [x] Pointers into tables: the row by `PlayerStateId` [O14]; the getter
      behind `state_hook`.
- [x] Sentinels and closed sets: O2 (the newtypes are 4c's), O5 (C2, C7).
- [x] No `&mut` output.
- [x] Grep for existing types: `StateMachine`, `PlayerStateId`,
      `StateClass`, `InterruptReply` in the crates (none) and
      `mapping/types.toml` (the catalogue's `StateMachine`,
      `PlayerStateId`: used).
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`).
- [ ] Not checked: the [D] results of C4 against the assembly; whether
      the harness can express C1's nested case and a callback handed out
      by a callback (§9).
