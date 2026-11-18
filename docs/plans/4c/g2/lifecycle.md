# Plan: `actors::player::lifecycle`, the driver, the player and its small blocks (from `core2/1E72180.c` (8), `core2/1ECD170.c` (12), `core2/baflag.c` (6), `core2/baphysics.c` (6); decomp `dd255b2`)

> **PROGRESS NOTE (group 4c-2; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P1-05, P1-07, P1-09, P1-22, P1-23,
>   P1-24, P2-39, P2-59, P2-62 to P2-65, P2-82, P2-83, P3-21, P4-10
>   (`wave4/APPLY_B.md` §1); the crate follows and carries the missing
>   `doc(alias)` attributes (`APPLY_B.md` §5; `cargo check` clean); then
>   APPLY_DECISIONS #3 (Q-4c3-2: `ignores_hits` takes `&FormData`,
>   `conditions.md` F24), #13 (`show_air_meter`, `air.md`), #15
>   (`AIR_RAN_OUT` = 1, `air.md` F13). Open: none.
> - **State (2026-11-17): all nine plans done**, §0 written; all
>   declarations in `workers/p4c/g2/src/g2/`, `cargo check` passes
>   (0 errors). Group questions Q-4c2-1 to -13 in §0.4.
> - **Cut into units** (356 functions; §0.1): `lifecycle` (this file),
>   `queries`, `common`, `handover`, `spawn`, `input`, `conditions`,
>   `vitals`, `air`.
> - **Read in full (C):** every function of the group's TU parts.
> - **Next:** the final report only.

## 0. The group

Group 4c-2, "input and life": `bt_game::actors::player::input`,
`vitals`, `lifecycle` and their submodules, 356 functions (3610 lines of
C by the group's function index, plus `func_800A34D8`, which the index
misses). Declarations: `workers/p4c/g2/src/g2/` (`cargo check`: 0 errors;
the 4c common stand-ins in `src/c4`, the other groups' traits as
stand-ins in `g2/up.rs`).

### 0.1 The cut

| Unit (plan) | Rust modules | C (functions) | Functions | Lines of C |
|---|---|---|---|---|
| [`lifecycle.md`](lifecycle.md) | `lifecycle` (driver, `Player`, flags, physics) | `1E72180` (8), `1ECD170` (12), `baflag` (6), `baphysics` (6) | 32 | 497 |
| [`queries.md`](queries.md) | `lifecycle::queries` | `1ECD170` (13, `func_800F38A8` to `func_800F424C`) | 13 | 174 |
| [`common.md`](common.md) | `lifecycle::common` | `1E7BFA0` (45) | 45 | 692 |
| [`handover.md`](handover.md) | `lifecycle::handover` | `1E78170` (35) | 35 | 164 |
| [`spawn.md`](spawn.md) | `lifecycle::spawn`, `lifecycle::attach` | `ba/setup` (15), `ba/attach` (7) | 22 | 380 |
| [`input.md`](input.md) | `input` with `buttons`, `stick`, `intents`, `rumble` | `bakey` (21), `bastick` (23), `bainput` (32), `ba/motor` (4) | 80 | 488 |
| [`conditions.md`](conditions.md) | `input::conditions` | `1E66990` (60) | 60 | 420 |
| [`vitals.md`](vitals.md) | `vitals` with `health`, `extra_health`, `fall_damage`, `invulnerability` | `1EAE6C0` (12), `1E7AB30` (8), `1ED37B0` (5), `gc/extra` (3), `1E6EC70` (11), `1E75620` (7) | 46 | 515 |
| [`air.md`](air.md) | `vitals::air` | `1EA78C0` (22), `ba/airr` (1) | 23 | 280 |
| | | | **356** | **3610** |

Order of work and of porting: `lifecycle` (the `Player` and the step
lists every other unit hangs on), `queries`, `common`, `handover`,
`spawn`, `input`, `conditions`, `vitals`, `air`.

### 0.2 Shared types (the interface's; group 2 owns them)

T2 `TransformationId`, T3 `TransformationMask`, T11 `PlayerFlagId` and
`PlayerFlags`, T14 `PlayerIntentId`, T16 `MovementClass` and
`MediumClass`, T17 `AnchorId`, T26 `OptionalComponent`, T28 `AbilityId`,
T32 `HealthEntry` and `HealthTable` (vitals.md: 21 entries, the init
writes 0 to 0x13; the fields `shared`, `damage_blocked`, Q-4c2-5), T33
`PlayerExtent`, T34 `PlayerHandover` (Q-4c2-11), T36 `LifecycleStep`
(61 init, 34 free, 46 update steps after the drops; lifecycle.md), T40
`Player<W>` (the struct; `held` renamed `in_transition`). Declared once,
in `g2/types.rs`, `g2/player.rs`, `g2/handover.rs`, `g2/vitals.rs`,
`g2/traits.rs`. New group types are per unit (each plan's §4); no type of
another group is duplicated (`TimerSlot`, `TimerExpiry`, `TimerState` are
4b-2's, stand-ins in `up.rs`).

Questions against the interface: Q-4c2-1, -2, -3, -4, -11 (§0.4).

### 0.3 Demands on other groups

- **4c-1:** the aliases of `api_by_slot.md` §5.1: `hit_sphere` (and
  `first_hit_sphere`) belong to `lifecycle::queries` (interface F7), not
  to 4c-4; `hand_over_to` renamed `set_throw_target` (common.md N1); the
  names `pushable`, `pushes_others`, `casts_shadow` for the common
  block's bytes (common.md N2, N3); `func_800F8D50` in the form
  `restore_member_camera(world, player, who)` (`party_members.md` F9;
  spawn.md); the attach entry `_2` is `attach`, not `detach` (spawn.md
  N2); api 548 (`func_800A3148`) and 1879 (`func_800A1870`) hand values
  in registers (category D, Q-4c1-9).
- **4b-4:** `damage_blocked` is byte 2 of the ui's `D_80127090` (Q-4c2-5);
  the health display's names (`health_changed`, `show_health_display`,
  `health_display_state`); `func_800CF7F4` is `show_air_meter` (the
  answer to its Q-4b4-14).
- **4b-2:** the timer functions for slot 1 and the expiry hook
  (`TimerExpiry`, Q-4b2-29; Q-4c2-8).
- **4c-5:** the model draw `func_80092444`, the anchor point names (T17),
  `reload_model`.
- **4c-6:** the egg cursor's entry 1; `torpedo_time` accepted for
  `D_80127070` (Q-4c6-14).
- **4c-4:** `slip` accepted (the common block's +0x58 group); `size_factor`
  is common.md F3.
- **4d:** `_bsfirstp_entrypoint_6` (the first person's extent through
  three pointers), `_bsfirstp_entrypoint_37`, `_bsjump_entrypoint_16`
  (stand-ins `PlayerStatesWorldG2`).
- **Callers' category-D notes** (for their owners): `ba/swim`'s
  `bastick_resetZones()` K&R call; `1E6B900`'s `func_80097C7C()` K&R;
  `1E72EA0`'s `func_800A1718()` K&R; `1E76500` passes an int's bits to
  `func_8009BDAC`; `crashout` calls `func_8009BD88()`.

### 0.4 Questions (Q-4c2-…)

Each with the options, the recommendation (R) and what the plans assume
meanwhile (A). **[I]** marks a finding against the interface: the
affected part is planned as the interface says, at a door.

- **Q-4c2-1 [I]** `tapped_r`: the interface says "while the intent 6 is
  on"; the C answers only while it is **off**. Options: correct the
  interface's text; keep it. R: correct it. A: the behaviour of the C;
  `tapped_r(world, player, RTap)` with the door's `frames` 9 and 7 mapped
  (input.md F18).
  **Answered (2026-11-18, P2-62):** the interface's text is corrected: `tapped_r` answers while the intent 6 is off, as the C does.
- **Q-4c2-2 [I]** rumble: the interface has two methods with `f32`
  arguments and `fade: i32`; the C's four motor entries take `s32`
  parameters that carry float bits. Options: one `rumble(world, player,
  RumbleRequest)` with four variants and `f32` fields; the interface's two
  methods plus two more. R: the enum. A: both doors call `rumble`, `fade`
  converted with `f32::from_bits` (input.md F19).
  **Answered (2026-11-18, P1-09):** one `rumble(world, player, RumbleRequest)` with one variant per motor entry and `f32` fields; the door `rumble_fading` goes; `_1`'s three floats are `Fading`'s (confirmed, `input.md` F19).
- **Q-4c2-3 [I]** `aims_at(.., tolerance: i32)`: the value is a float's
  bits (the caller passes 90.0, the callee reads a2 as a float). Options:
  `tolerance: f32`; keep `i32` with `from_bits`. R: `f32`. A: the door
  keeps `i32` and converts (conditions.md F13).
  **Answered (2026-11-18, P2-63):** `tolerance: f32` (`conditions.md` F13, the interface).
- **Q-4c2-4 [I]** the deathmatch healths `D_80135530` (8 × two `s16`)
  have no place in `Players` (interface §3.3). Options: a field
  `slot_health: [SlotHealth; 8]` in `Players`; a world field. R: the
  `Players` field. A: that field (vitals.md F17).
  **Answered (2026-11-18, P2-64):** `Players::slot_health: [SlotHealth; 8]` (the interface's `Players` now has it).
- **Q-4c2-5** `damage_blocked`: the byte is inside the ui's `D_80127090`
  (4b-4) but only group 2 writes and reads it. Options: a field of
  `HealthTable`; 4b-4's record with a setter. R: `HealthTable`. A: that
  field; 4b-4's plan not checked.
  **Answered (2026-11-18, P2-59):** a field of `HealthTable`; the coordinator confirms that 4b-4's UI record does not plan the byte.
- **Q-4c2-6** the size factors `D_801194D0` hold 16 values; transformation
  ids 0x10 to 0x13 read past them (the next object). Options: load the
  table with 20 values from the ROM (the bytes beyond, as the original
  reads them); panic past 16 (DEVIATIONS row, glitch candidate). R: load
  20 values if the ids are reachable (the snowball and the others are
  0x10 and up), else the panic. A: read length to be fixed by the
  adapter; `CommonTables` in `Players` (common.md T3).
  **Answered (2026-11-18, P1-24):** reproduced: 20 size values from the ROM, with a DEVIATIONS G row (`common.md` C3, T3, §9); the exception to §E's rule is confirmed.
- **Q-4c2-7** the air table `D_8011AA80` has 8 full rows; water 8 (fog)
  reads its interval from the next object. Options: read nine rows from
  the ROM as the original; panic. R: read as the original (the fog is
  reachable). A: nine rows (air.md C14).
  **Answered (2026-11-18, P1-24):** reproduced: nine air rows from the ROM, with a DEVIATIONS G row (`air.md` C14, §9).
- **Q-4c2-8** the air's timer slot uses 4b-2's free functions and the
  expiry `TimerExpiry<W>` (fn identity open in Q-4b2-29). Options: as
  4b-2 decides. A: `air_ran_out(world, slot, argument)` as the hook
  (air.md F13).
  **Settled (2026-11-18, P3-21):** covered by §E (Q-5a1-9 (b)): the expiry is a `TimerExpiry` id, not a `fn`; `air_ran_out` is reached through it (`air.md` F13).
- **Q-4c2-9** the stick zones' push and pop (`bastick`): a fourth push
  writes past the block, a pop at count 0 reads past it. A: both panic
  (unique messages, DEVIATIONS rows, glitch candidates; reachability
  unknown). R: keep the panics unless a speedrun route uses them.
  **Answered (2026-11-18, P1-22):** both panic with unique messages and DEVIATIONS rows marked as glitch candidates; the rows state the traced pairing of the pushes and pops (`input.md` K6).
- **Q-4c2-10** the air "stack" is indexed by "the timer runs" (0 or 1),
  not a depth: a nested water writes place 1 and is never current.
  Category G, reproduced, DEVIATIONS row (air.md §7). R: reproduce.
  **Answered (2026-11-18, P1-23):** reproduced, with its G row (`air.md` §7, §9).
- **Q-4c2-11 [I]** `PlayerHandover::transformation() -> i32` and
  `arrival() -> u8` / `set_arrival(i32)`: the storage is a byte and the
  arrival a closed set. Options: `TransformationId` and `Arrival` in the
  signatures; keep the interface's. R: the typed forms. A: the
  interface's signatures at the door, the fields typed (handover.md T34,
  T1).
  **Answered (2026-11-18, P2-65):** `TransformationId` and `Arrival` in the signatures (`handover.md` T34, T1; the interface).
- **Q-4c2-12** provisional names (P) in every plan's §8 (`Arrival`
  constants, `FallMode` constants, `swim_air`, `air_ran_out`, the common
  block's bytes, the attach names). R: accept or rename at review.
  **Answered (2026-11-18, P2-82):** accepted as (P).
- **Q-4c2-13** `BaKey`'s +0x04 (the mask of the locked buttons) is kept in
  step with the locks by the C. Options: no field, `all_locked` computes
  it; a field kept in step. R: no field. A: no field (input.md §3).
  **Answered (2026-11-18, P2-83):** no field; `all_locked` computes the mask (as planned).

### 0.5 Documents read in full

PORTING_GUIDE §3, §6, §7, §8; ARCHITECTURE §4.1 and the decision log;
VERIFICATION §3, §4; REVIEW_CRITERIA §4, §5; the 4c `INTERFACE.md`;
`planner_brief.md`; both briefs; 4b-2's `timers.md` (the timer names);
4c-1's `api_main_player.md`, `api_by_slot.md`, `party_members.md` (the
rows group 2 uses); the C of every function of §0.1.

### 0.6 Not done

- Nothing of the scope is left unplanned. Not checked: the ROM bytes
  beyond `D_801194D0` and `D_8011AA80` (Q-4c2-6, -7); 4b-4's plan for
  `D_80127090` (Q-4c2-5); the final names of 4b-2's timer functions
  (Q-4c2-8).

## 1. Summary

The driver of a player: its birth in a slot (`new_player`), the init, free
and update lists of its 86 blocks (interface §3.4, R-lifecycle), the call
deferred to the end of an update, the draw entry points, placing and
turning a player, and two small blocks every other module reads: the 0x42
player flags and the 15 component switches.

Shape: free functions over the world (`fn f<W: DriverBounds>(world, player)`)
for everything that crosses blocks; block methods for the flags and the
switches; `Player<W>` methods for the header's words (T40). The three lists
are sequences of `LifecycleWorld::run_step(player, LifecycleStep)` (Q-4c-4),
in the original's order, with the driver's own stores between them where
the original has them (O7).

## 2. Contract (ids C…)

No stop point in any row except the reads through an empty slot (the
roster's `player()` panics, interface F1) and C13's hook (a null hook with
a set word: unreachable, the setter always stores both). No wrap. No random
draw.

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_80098C48` (init; `new_player`) | lifecycle `alive` 1; `deferred` cleared | steps `SwitchesInit` (`func_8009AD90`, K&R: the player passes through a0), `DroneMemoryInit`, `StateMemoryInit`, `CommonInit`; then the store `deferred := None`; then the 57 other init steps of §3.4 | `alive` is stored **first**, before any step; `deferred` after the fourth step | – |
| C2 | `func_80098E64` (free; `free_player`) | lifecycle `alive` 0 (last); the hand-over (T34) | `CommonState::transformation`, `PlayerFlags::get(GOLIATH_EXPIRED)`; for the golden goliath with the flag: `set_transformation(MUMBO)`, party `unpark(GOLDEN_GOLIATH)` (`func_800F8EBC`); then `current_state`, its class; `is_controlled` (conditions C-row); if controlled: `PlayerHandover::reset_for_free`, `map_change_pending` / `map_has(0x800)` → shoes off (`_bashoes_entrypoint_6(player, 1)`), the shoes' mode and the state timer 3 or the trait 0x40 → `Arrival::TURNED`, the trainers' time, the shoes' mode, the transformation, the boots' time 0, then by the class (8: the boots' time from timer 2; 9 with the bee: arrival 4; 0x12: 3; 0x13: 6; 0x14: 7); then the first-person mark (class 5 and `map_has(8)`) stored through `set_first_person_mark`; `force_state(0x5A)`; the 34 free steps; `alive := false` | every store of the hand-over is made through its setter in the original's order; the arrival byte is read back (`arrival()`) between two of them | the classes 8, 9, 0x12, 0x13, 0x14 and one other; controlled and not; the flag 0x40 with 0xE and with another transformation |
| C3 | `func_800991B0` (update; `update_player`) | – | the two values computed first (`map_has(8)` negated, the game flag 0x6B5), then every update step behind the control mask's bit 0x20 in §3.4's order (the steps that the original guards with the two values or with the mask take them as the original does); then the deferred call (C4); then `WorldBoundsUpdate` | the deferred call is read once, cleared, then called with its argument only (the slot is not passed) | mask 0x20 set and clear; deferred set and empty |
| C4 | `func_8009919C` (2 callers: `bs/jig`, `ba/snowll`) | `deferred := Some((hook, argument))` | – | the argument as it comes (both callers pass the slot) | – |
| C5 | `func_80098BA8` (2 callers in `api`) | – | 4c-5's model draw (`func_80092444`) if switch 1 is on (`ComponentSwitches::get`) | – | switch on and off |
| C6 | `func_80098BE0` (registered by `api` through `func_800F47C0`) | – | `func_800A9420(slot)` (the view is bound), then switch 8 → `_baeggcursor_entrypoint_1` (4c-6), switch 0xB → `_bsfirstp_entrypoint_37` (4d) | – | each switch on and off |
| C7 | `func_800F43A8` (3 callers in `api`) | a new `Player` in the slot, every block zeroed (`Default`); `in_transition` 0; `slot` | C1, then C9 with 1 | – | – |
| C8 | `func_800F3880` (2 callers in `api`) | – | C2 (K&R: the player passes through a0), then the player is dropped (the heap free) | – | – |
| C9 | `func_800F44DC` (C7, `ba/setup`) | `active := active` | the pane: shown (2) for not 0, hidden (1) for 0 (`CameraWorldG2::show_player_pane`) | the word as it comes [O1] | 0, 1, another value |
| C10 | `func_800F4524` (api) | `in_transition := value` | – | as it comes [O1] | – |
| C11 | `func_800F452C` (api ×3, torpedo, setup) | – | in order: the position's place (`func_8009C0BC`), the collision's (`func_80095C94`), the water's (`func_800A10A0`), the two camera blocks (`func_800A4030`, `func_800A4B08`), the slip reset (`func_800A380C`) | – | – |
| C12 | `func_800F457C`, `func_800F45B0` (api, setup, splitup, duo) | the control locks (group 3) | 0: pop (`func_8009CCA4`); else push (`func_8009CCFC`); `45B0`: push, then the target (`func_8009CD70`) | the lock as the interface's `ControlLock` | 0 and 2 |
| C13 | `func_800F45E0`, `func_800F4648` (api; `1E78BF0`) | pitch, yaw, roll ideal then applied; the displacement | `45E0`: the three ideals, then the three applies, in this order; `4648`: the position, the difference (`func_800EFB24`), the displacement's setter | – | – |
| C14 | `func_800F468C` (api's roster update) | – | C3 if `active != 0`, `in_transition == 0` and the world plays (state 2) | – | each of the three false |
| C15 | `baflag_clearAll`, `_isTrue`, `_isFalse`, `_set`, `_clear` | the flag bytes | – | `clear_all` clears 1 to 0x41 (byte 0 kept); `get` returns the byte as it is | flag id 0 and 0x41; an id ≥ 0x42 panics (the original reads beside the block; no caller) |
| C16 | `func_8009AD78`, `func_8009AD90`, `func_8009ADF0` | the 15 switch bytes | – | `set` stores the low byte of the argument | – |
| C17 | `func_8009AD88` (no caller, no table entry; empty) | – | – | – | – |

Exceptions: none to O6 or O7. The deferred call (C3) keeps the original's
read-clear-call order. The free's golden-goliath branch calls a party
function between two of the block's stores; the order is kept.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the header (`PlayerState` +0x158 to +0x19B) and the 86 block pointers | game state; the pointers are the heap's | `Player<W>` (T40, interface): fields, no pointers (D-20) |
| block +0xB8 (lifecycle, 0xC bytes) | game state | `Lifecycle<W>` (T1) |
| block +0x80 (`BaFlag`, 0x42 bytes) | game state | `PlayerFlags` (T2) |
| block +0xC4 (switches, 0xF bytes) | game state | `ComponentSwitches` (T3) |
| `D_801235D0` (the block table: cached sizes and size functions) | heap layout | dropped (D-20) |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/lifecycle.rs`, `player.rs`, `traits.rs`.

- **T1 [fixed]** `Lifecycle<W> { deferred: Option<(fn(&mut W, i32), i32)>, alive: bool }`
  (interface §3.2). `deferred` [O4: one test, the word not 0]; the argument
  word +0x04 is left behind when the update clears +0x00: not state (O10),
  `None` drops it. `alive` [O1 does not apply: both writers store literals].
- **T2 [fixed]** `PlayerFlags { bytes: [u8; PlayerFlagId::COUNT] }` [O1: the
  setters store 1 and 0, `get` hands the byte out]. `PlayerFlagId` (T11)
  gains the constants of `types.rs` (names from the callers; §8).
- **T3 [fixed]** `ComponentSwitches { bytes: [u8; OptionalComponent::SLOTS] }`
  [O1: `set` stores the low byte of a `u32`].
- **T40 [fixed]** `Player<W>` as the interface's, with the word +0x180 named
  `in_transition` (N1).
- **T36 [fixed]** `LifecycleStep`: 61 init, 34 free and 46 update variants
  in the lists' order (§3.4); `original()` names the original each step
  calls (for the stub log; preferred).
- **T4 [preferred]** `DriverBounds`: the bounds trait of the free functions.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_80098C48` | `init_player(world, player)` | ported | C1 | fixed |
| F2 | `func_80098E64` | `free_player_blocks(world, player)` | ported, helpers F2a, F2b | C2 | fixed |
| F2a | (part of `98E64`) | `hand_over(world, player, class)` (private: the controlled player's hand-over) | helper | C2 | preferred |
| F2b | (part of `98E64`) | `expire_golden_goliath(world, player)` (private) | helper | C2 | preferred |
| F3 | `func_800991B0` | `update_player_blocks(world, player)` | ported | C3 | fixed |
| F4 | `func_8009919C` | `defer_call(world, player, hook, argument)` | ported | C4 | fixed |
| F5 | `func_80098BA8` | `draw_player(world, player, list)` | ported | C5 | fixed |
| F6 | `func_80098BE0` | `draw_overlays(world, player)` | ported (a hook: `fn(&mut W, PlayerSlot)`) | C6 | fixed |
| F7 | `func_800F43A8` | `new_player(world, slot)` | ported | C7 | fixed |
| F8 | `func_800F3880` | `free_player(world, player)` | ported | C8 | fixed |
| F9 | `func_800F44DC` | `set_active(world, player, active: i32)` | ported | C9 | fixed |
| F10 | `func_800F4524` | `Player::set_in_transition(i32)` | ported | C10 | fixed |
| F11 | `func_800F452C` | `place(world, player, position)` | ported | C11 | fixed |
| F12 | `func_800F457C`, `func_800F45B0` | `Player::set_control_lock`, `set_control_lock_at` (interface §5.4.1) | ported | C12 | fixed |
| F13 | `func_800F45E0`, `func_800F4648` | `Player::set_rotation`, `move_to` | ported | C13 | fixed |
| F14 | `func_800F468C` | `update_player(world, player)` | ported | C14 | fixed |
| F15 | `baflag_clearAll`, `_isTrue`, `_isFalse`, `_set`, `_clear` | `PlayerFlags::{clear_all, get, is_clear, set, clear}` | ported | C15 | fixed |
| F16 | `func_8009AD78`, `func_8009AD90`, `func_8009ADF0` | `ComponentSwitches::{get, clear, set}` | ported | C16 | fixed |
| F17 | `func_8009AD88` | – | dropped: empty and never called (a block's unused defragmentation slot by its place in the TU; nothing observes it) | C17 | fixed |
| F18 | `func_80098BA0`, `baflag_getStuctSize`, `func_8009AD70`, `func_8009AE00`, `func_800F4354` | – | dropped: block sizes and their cache (D-20: the blocks are fields) | – | fixed |
| F19 | `func_80099544`, `func_800F46D8` | – | dropped: defragmentation (D-20; interface §3.4 "defrag 6") | – | fixed |

Signatures: `lifecycle.rs`. `set_control_lock_at` and the interface's
`LifecycleWorld` methods are as the interface declares them.
`LifecycleWorld::run_step` dispatches a `LifecycleStep` to the owner's item;
the steps of the other groups are their items, named in their plans.

## 6. The cut

- Files: `lifecycle.rs` (F1–F9, F11, F14, T1), `lifecycle/flags.rs` (T2,
  F15) and `lifecycle/switches.rs` (T3, F16) as private submodules
  (preferred: the interface lists `lifecycle::{queries, common, handover,
  spawn, attach}`; the two blocks are small enough to sit in
  `lifecycle.rs` if the porter prefers).
- F2 (96 lines of C) has two helpers (F2a, F2b); the list after them is the
  step loop.
- The three lists: one `const` slice per list of `LifecycleStep` and a loop
  of `run_step` (preferred); the init's store after the fourth step splits
  the init into two slices.

## 7. Idioms

- C2: the free reads the arrival back between two stores (`arrival()` after
  `set_arrival`), so the hand-over's setters cannot be folded into one
  struct literal.
- C3: the deferred hook takes `(world, argument)`; the slot is not passed
  (both callers pass it as the argument).

## 8. Names (ids N…)

- **N1** +0x180 `in_transition` (the interface's `held`, "group 2 names
  it"); `set_held` → `set_in_transition`. The api's wrapper (`func_800F8200`)
  is 4c-1's alias.
- **N2** `alive` (+0x08 of the lifecycle block): set by the init, cleared by
  the free.
- **N3** `deferred`: the call after the update.
- The flag constants (`PlayerFlagId`, T11): `types.rs`, each from the
  callers' meaning (provisional (P) where the readers alone give it:
  `CLOCKWORK_LAUNCH` 0x34, `BEAK_BOMB_BLOCKED` 0x39, `NO_TALK` 0x3F,
  `GOLIATH_EXPIRED` 0x40). By P1-05 this group declares the flag constants
  the state groups use (and the attach events): the proposing group's names
  go in as (P); a bit one group writes and another reads takes the writer's
  name; the flag both the beak barge and the stony's dash set is
  `ATTACK_ACTIVE` 0x20 (P) (the decomp's meaning, not T3's `BARGING`). The
  4d groups' names (P), as part D lists them (`APPLY_D.md` §4):
  `HAS_PECKED` 0x05, `PACK_WHACK_SWINGING` 0x28, `DETONATING` 0x32,
  `TAXI_MOUTH_OPEN` 0x33, `TORPEDO_BOOSTING` 0x35, `WING_WHACK_HITS` 0x36,
  `SNOWBALL_BOOST` 0x3C, `CLAMBER_ATTACHED` 0x3D, and S2's flags; the
  attach events `ATTACH_KICK` 1, `ATTACH_RESET` 3. The porter of
  `types.rs` takes any further (P) name from the 4d group's plan.

## 9. For the specification and the adapter

- Adapter: the player's blocks are fields; the adapter maps each block
  pointer of the header to its field (interface §3.2). `Lifecycle`'s word
  +0x04 is not compared (O10).
- Stubs (the steps of other groups): one per step, in the list's order;
  each step's stub is the original that `LifecycleStep::original` names.
- C2 specials: the five classes, controlled and not, shoes on and off, the
  map change pending, `map_has(0x800)` true and false.
- C3: the control mask's bit 0x20 set and clear; the deferred call set and
  empty; the two values computed first with both answers.
- C14: each of the three conditions false once.
- Unit tests: `PlayerFlags::clear_all` keeps byte 0.

## 10. Considered and rejected

- A `Vec<Box<dyn Block>>` of the 86 blocks driven by trait methods: the
  blocks are typed fields (ARCHITECTURE §4.1); the lists are explicit.
- Folding the hand-over's stores of C2 into one assignment: the read-back
  between them (§7).
- `PlayerFlags` as `[bool; 0x42]`: the readers hand the byte out (O1).

## 11. Open questions (ids Q…)

Group questions (all units): §0.4. This unit: Q-4c2-12 (names, P).

## 12. Checks

- [x] C of every function read in full; each of the 32 appears once in §5.
- [x] Stop points and wraps filled (none but the empty-slot reads).
- [x] Specials in §9; no random context.
- [x] No table pointer (O14 n/a).
- [x] O1/O4/O10 cited at T1–T3.
- [x] No duplicate type: grep in `workers/p4c/g{1,3,4,6}/src`, the interface's `c4`.
- [x] The free (96 lines) has its helpers.
- [x] Names: §8; no placeholder left in the touched blocks.
- [x] No values of data; no body; no quoted C.
- [x] Declarations compile (`workers/p4c/g2`, `cargo check`, 0 errors).
- [ ] Not checked: the order of the steps against the porter's stub log
  (the interface's §3.4 list is the source).
