# Plan: `abilities`, `abilities::ammo`, `abilities::deathmatch_ammo` (from `core2/1E68670.c`, 26 functions of `core2/1E6B900.c`, `overlays/su/inv.c`, `overlays/ba/deathmatch.c`; decomp `dd255b2`)

Unit U1 of group 4c-6. This file also holds the group's progress note
(§0), the group-wide decisions (§0.2 to §0.6) and every question that
concerns more than one unit of the group (§11).

## 0. Progress note and the group (planner 4c-6)

- **Answers applied (2026-11-18):** P2-01, P2-74 to P2-77, P2-95 to
  P2-101, P2-161, P2-164, P2-170, P2-171, P3-06, P4-01, P4-05, P4-08,
  P4-09, P4-11 (`wave4/APPLY_B.md` §1); the crate follows and carries the
  missing `doc(alias)` attributes (`APPLY_B.md` §5; `cargo check` clean);
  then part A's names for Q-4c6-20 (`eggs.md` C3, C7, C11) and P2-116's
  L9 names (`eggs.md` C11, C12). Open: none of the group's questions.
- **State (2026-11-17): done.** U1 to U6 written (§0.1); the
  declarations compile (`cargo check` clean, `scripts/check.sh`):
  `src/c4/` (the interface's copy, `scripts/mkc4.py`), `src/up.rs` (the
  lower crates' stand-ins and the bound traits), `src/blocks.rs` (every
  group-6 block), one file per unit (`abilities.rs`, `shoes.rs`,
  `first_person.rs`, `eggs.rs`, `egg_kinds.rs`, `taxi_pack.rs`; a cut
  module is an inline module there). Read in full (C): every TU part of
  the group (the 366 functions), the 1ECE0B0 facades of the group's
  functions, the callers outside the group as far as the argument values
  needed.
- **Next:** nothing in scope; the questions of §0.6 and the units' §11
  wait for the author.
- **Tools** (`workers/p4c/g6/scripts/`): `dumpmany.sh <tu>` (the group's
  C of a TU), `who.py --tu <tu>` (callers), `rsname.py a,b` (names in the
  planners' crates), `demand.py` (other plans naming the group's
  functions), `permod.py` (the cut's numbers).

### 0.1 The cut into units

| Unit | Plan | Modules | Functions (mapping) | Lines of C |
|---|---|---|---|---|
| U1 | `abilities.md` | `abilities`, `abilities::ammo`, `abilities::deathmatch_ammo` | 58 | 779 |
| U2 | `shoes.md` | `abilities::shoes`, `::carry`, `::talon_torpedo`, `::flamethrower` | 68 | 895 |
| U3 | `first_person.md` | `abilities::first_person`, `eggs::aim`, `eggs::cursor`, `eggs::fire` (the `ba/egg/fire.c` part; renamed `eggs::firing`, Q-4c6-2), `eggs::spawn` | 82 | 1,110 |
| U4 | `eggs.md` | `abilities::eggs::common`, `eggs::motion`, `eggs::types` | 55 (one spurious, Q-4c6-1) | 638 |
| U5 | `egg_kinds.md` | `eggs::normal`, `eggs::fire` (the `ch/egg/fire.c` part), `eggs::ice`, `eggs::golden`, `eggs::grenade` (as one `eggs::plain`, Q-4c6-2), `eggs::clockwork`, `eggs::proximity`, `eggs::explosion` | 69 | 1,229 |
| U6 | `taxi_pack.md` | `abilities::taxi_pack` | 35 | 439 |

367 entries of the mapping, 366 real functions (P2-170: the mapping is
corrected to 366; P2-171: the group's fragment for `eggs::plain` and
`eggs::firing` is accepted). Lines are the source
lines of the functions' bodies (`scripts/permod.py`); the brief's 7,250
counts the TUs with their data and comments. Why these units: U1 is the
player's own ability state (no actor kind); U2 the moves 4d's states drive
through a block each; U3 everything that aims and fires (the first
person, the cursor, the shot, the spawn), which S5 calls as one surface;
U4 what every egg kind shares; U5 the egg kinds (stage F's kind pattern);
U6 the taxi pack (its own global and wave 5's passengers).

### 0.2 Group-wide decisions (fixed unless marked)

- **G1. R-player levels.** Block functions are methods on the block
  (level 1); several blocks or the header: `Player<W>` methods in the
  owner's file (level 2); everything that calls out: free functions
  `fn name<W: PlayersState + …>(world: &mut W, player: PlayerSlot, …)`
  (level 4). Callers outside the player reach them through
  `AbilitiesWorld` (R-outside names, §0.4).
- **G2. Actor kinds.** The egg kinds and the explosion are framework
  kinds in stage F's form (`ActorInfo<W>`, K2 `xxx_entry<W>()`), registered
  from the list the core exposes (5-0 §3.1); their state follows the 5-0
  rules (R-block, R-local, R-embed; the fact table's `timer`,
  `target_yaw`, `partner`). U4 §4 holds the shared egg state; U5 the
  kinds.
- **G3. Near copies (the eggs).** Five plain egg kinds become one
  parameterised module `eggs::plain` (U5 §6: which function is a
  duplicate, which a copy that differs, which stays separate); the three
  others stay kinds of their own. The two launch ways of `ba/egg/setup.c`
  are one function per way with the kind as parameter (U3). Pairs inside
  the player (`func_80094C88`/`func_80094D04`/`func_80094DA8`, the
  shoes' setters, the first person's guarded mode setters) are said per
  plan.
- **G4. The first-person boundary with S5** (4d §3.5): U3 §0 states it;
  S5's planner plans against it.
- **G5. ROM content** (D-11): the egg lists and the shot table
  (`D_80117E30`, `D_80117E3C`), the deathmatch's cycle
  (`D_80800550_badeathmatch`), the egg table of `gc/egg` (U4), the
  descriptors of the egg kinds (U5) and the first person's tables (U3)
  are read at run time into typed tables; no plan holds their values.
- **G6. Missing arguments** (PORTING_GUIDE §6.5): every call the C makes
  with fewer arguments than the callee reads is planned with the value
  the register holds, named per row, category D, the porter confirming
  from the assembly. Every K&R function without `return` is planned from
  its callers' use, marked [D].

### 0.3 Shared types of the group

Declared in `workers/p4c/g6/src/blocks.rs` (the player's blocks) and in
the unit files (the actor kinds' state, the taxi pack); each plan names
the ones it owns:
`AttackState`, `EggSelection`, `EggMode`, `EggOptions`, `EggHudPhase`,
`EggLists`, `EggShotRow`, `DeathmatchAmmo`, `DeathmatchLocks`,
`DeathmatchCycle` (U1, `blocks.rs`);
`Shoes<W>` (two hooks, Q-4c6-10), `Carry`, `TalonTorpedo`, `FlameBeam`,
`Flamethrower`, `FlameRaySource`, `FlameMode`, `ClamberTables` (U2);
`FirstPerson`, `FirstPersonOptions`, `FirstPersonView`, `EggAim`,
`EggCursor`, `EggCursorMode`, `EggFire`, `EggFireState`, `EggSpawn`,
`CursorCurves`, `CurvePoint`, `LaunchWay` (U3);
`EggState`, `EggSprite`, `HomingMode`, `EggFlags`, `EggTypes`,
`EggTypeRow` and `EggKind`'s constants (U4, `eggs.rs`; the local block is
4b's `Motion`, the homing 4d's `Homing`);
`PlainEgg`, `ProximityZones`, `Zone`, `ProximityState`,
`ExplosionState`, `ClockworkEnd` (U5, `egg_kinds.rs`);
`TaxiPack`, `TaxiSlot`, `TaxiPose`, `TaxiState`, `TaxiEvents`,
`PassengerRef`, `PassengerHandlers<W>`, `TaxiFlight`, `PassengerIds`
(U6, `taxi_pack.rs`). `EggKind` (T27), `AttackKind` (T18), `ShoesMode`
(T22), `FirstPersonMode` (T23), `OptionalComponent` (T26) are the
interface's; the group adds their constants. `Players` holds the two
group-wide tables `egg_types` and `taxi_pack` (Q-4c6-13, P2-77: the
interface's `Players` declares them beside `egg_lists`).

### 0.4 What the group adds to `AbilitiesWorld` (R-outside, R-up)

The interface's 20 methods stay as written (§11 lists where a finding
contradicts one). Added by R-outside for callers outside the player (4a,
4b, wave 5), names derived as 4c §5.1 says; each plan lists its own:
U1 `egg_selection_set_mode`, `deathmatch_set_current`,
`deathmatch_set_ammo`, `deathmatch_set_locks`, `selected_egg`,
`egg_count` (5c-6's names, Q-4c6-8); U4 `egg_previous_position`,
`egg_last_move` (for 5b-1's `egg_position`, `egg_velocity`, Q-4c6-18),
`egg_hit_marker`, `egg_surface`, `eggs_disable_homing`; U5 none (4d calls
`clockwork::explode` through `AbilitiesWorld`, below); U6 sixteen for the passengers and
`gc/game` (`taxi_slot_state` … `taxi_pack_map_end`, U6 §5). Declared
together as `AbilitiesWorldGroup6` in `src/abilities.rs`. 4d's states and
transformations call level-1 block methods directly (`TaxiPack::set_state`,
`TalonTorpedo`'s, the `Shoes` setters) and the group's level-4 functions
through `AbilitiesWorld` methods of the same name (4c §6.4; P2-100, R-up):
U2 the shoes' state and effect functions and the torpedo's enter, leave
and update, U5 `clockwork::explode`, U6 F5, F7, F9 and F14 (each plan's
§5).

### 0.5 Demands on the other groups of this round

Each is an open question of the plan that needs it (ids there):

- **4c-1** (`api`): names for the facades the group calls: U4
  `func_800F551C`, `func_800F6CC8`, `func_800F693C`, `func_800F690C`
  (Q-4c6-20); U5 `func_800F6DE0`, `func_800F8088` (Q-4c6-21); U6
  `func_8008FCC8`, `func_800905C4`, `func_80090010` (Q-4c6-23). No new
  signature: each is a facade of R-facade.
- **Earlier rounds (not of this round; listed for the coordinator):** 4a
  `BodyState::unknown_taxi_block` becomes `taxi_flight: TaxiFlight`
  (Q-4c6-22); 4a/4b the prop record's frame bits (`CubePropFlags::frame`),
  `MarkerPacked`'s bit (`touches_triggers`, not `hidden`), the prop sweep
  (`first_marker_on_sweep`) and the collidable switch (`set_collidable`)
  named (Q-4c6-20; applied in `eggs.md` C3, C7, C11, round 2),
  lifecycle bit 23 and behaviour bits 19, 16 (Q-4c6-14); 4b `Motion`'s
  doc line for the eggs' `anchor` (Q-4c6-19); the lower crates' handles
  (Q-4c6-15).
- **4c-2** (`input`, `lifecycle`): `PlayerHandover::egg`, `set_egg`,
  `egg_time`, `set_egg_time` as declared; `tapped_r` as declared; nothing
  new.
- **4c-3** (state machine): the step timer's decrement (`_batimer_decrement`,
  Q-4c6-5; P4-11): 4c-3's `timers.md` F14 already ports it, as
  `StepTimers::count_down(&mut self, timer, delta: f32) -> bool`; this
  group calls that item (its delta parameter waits for Q-4c3-13);
  `StepTimerId::EGGS` (13) named.
- **4c-4** (`movement`, `collision`): `Player::position` as declared;
  `Physics::on_path`, the path setters for the shoes (U2 Q-4c6-14).
- **4c-5** (`appearance`, `effects`): `model_mid_point` as declared; the
  view-model and hand points the first person and the carry read (U2,
  U3 questions).

### 0.6 Questions against the interface plan 4c (summary; full text in §11)

Q-4c6-3 (`release_item` as two methods), Q-4c6-6 (`walk_to_actor`'s
unused point), Q-4c6-10 (`Shoes<W>`'s second hook), Q-4c6-11 (the
flamethrower's ray: a `FlameRaySource` enum and a new 4d method
`flame_ray`), Q-4c6-12 (`FirstPerson::set_byte_11`, `set_vector_04`,
`is_zooming` renamed), Q-4c6-13 (`Players::egg_types` and
`Players::taxi_pack`), Q-4c6-18 (what `egg_impact` and `_18`/`_19`
return; 5b-1's names), Q-4c6-19 (the eggs' local block is 4b's `Motion`),
Q-4c6-22 (4a's `unknown_taxi_block` typed `TaxiFlight`), Q-4c6-2 (the
mapping fragment for `eggs::plain` and `eggs::firing`), Q-4c6-1 (366, not
367). Names only: Q-4c6-8, Q-4c6-9, Q-4c6-14, Q-4c6-15, Q-4c6-20,
Q-4c6-21, Q-4c6-23. The rest (Q-4c6-4, 5, 7, 16, 17) are the units' own.

## 1. Summary

The player's attack as others see it (`attack_on`, the touch attack, an
area hit around the player), the carried item's hand-over and release,
the egg selection (the list per mode, cycling on R, the HUD's counters,
the unlimited eggs' timer), spending an inventory item for an actor's
state machine, and the deathmatch's egg ammunition.

Shape: three blocks of the player (`AttackState` +0x18, `EggSelection`
+0x64, `DeathmatchAmmo` +0x158 behind `Option<Box<…>>`) with level-1
methods; the rest are level-4 world functions. Two ROM tables (the egg
lists, the shot table) live in `Players::egg_lists`; the deathmatch's
cycle is a ROM table of the overlay, loaded with it.

## 2. Contract (ids C…)

No stop point, no wrap, no random draw unless a row says so. "Item"
calls are `collectibles`' (`func_800D1B34` the item's counter id,
`func_800D1C38` empty, `func_800D1A04` count, `func_800D1804` use,
`func_800D1824` show, `func_800D1844`, `func_800D175C` add,
`func_800D1C5C`), through `CollectiblesWorld` (4a group 3, R-up).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_8008ED80`, `func_80094340` (the block table) | – | – | the block's size | dropped (size; 4c §3.2) |
| C2 | `func_8008ED88` (group 3's answer to interrupt 0x66) | the actor's position | 4a `Actors::of_marker`; the drone facades `func_800F497C`, `func_800F49A8` (1), `func_800F49D4` (the arrival hook `func_8010D5DC` with the actor's marker), `func_800F4A58` (the position, a speed of the code), in this order | the second argument is not read (Q-4c6-6) | – |
| C3 | `func_8008EE04` (C7 only) | – | – | the kind if the flag is set, else none; [D] K&R without a declared type | flag 0 and 1 |
| C4 | `func_8008EE1C` (through a pointer: 4b's `hit_markers_in_radius_as`, I19) | the actor's `behaviour` word (+0x74) | `Players::get`, `StateMachine::current` | `BBUSTER` (0xF): bit 19 clear; `BEAK_BARGE` (0x13): bit 0 of the halfword at +0x74 clear; else 1 | each state, each bit |
| C5 | `func_8008EE88` (4d: `bs/bbarge`, `bs/bbuster`) | the position | `Player::position`, then C6 with the hit kind of the code | [D] `int` without `return`: void (no caller reads it) | – |
| C6 | `func_8008EEC4` (C5, `ba/flameline`, `ba/wandglow`) | – | 4b `CollisionQuerier` := (1, slot); `hit_markers_in_radius_as(point, radius, slot 2, C4, the slot, the player's marker, kind)`; the querier cleared | [D] K&R: the radius travels as a word; the radius is `f32` throughout (`flameline` passes a float, 4b's callee takes `f32`; the bits pass through); the porter reads each site of C5's callers in `oracle_build/us` and ports what the assembly shows (Q-4c6-7, P2-01) | – |
| C7 | `func_8008EF3C` (`func_800F52B8`, group 2's `func_800A3148`, `func_800A355C`, C8) | the transformation, the state, flags 0x1C to 0x3E, `AttackState`'s byte, the vertical velocity, `is_stable`, `PlayerMarker::word_18` | per transformation first, then (for the pair and the others) the attack byte, then per state; `faces_away_from` (90, 60), `aims_at` (90), 4d `small_trex_roar_reaches`, `large_trex_roar_reaches` only with a target | the kind (T18); **the fall-through of the C** (state 5 and `FALL_TUMBLING` into `FALL`'s test, `FALL` into 0x124's) is reproduced (DEVIATIONS G-1) | every transformation arm; target `None` and `Some`; each flag on and off; vertical velocity 0 and the bound of the code ±1 ulp; stable or not |
| C8 | `func_8008F4F0` (`func_800F52E4`) | flags 0x26, 0x27 | C7 with no target | **[D]** C7 is called without arguments: the player stays in the register; the target is the caller's stale second register: `None` (Q-4c6-4, P2-95) | 0xB and 1 with their flags; others give none |
| C9 | `func_8008F568` (`func_800F7200`) | `Carry::held`, the held actor's id (+0x6C) | `Carry::held` (**[D]** called without arguments: the player is in the register), `Actors::of_marker`, `func_8008E9A0` (group 1: the item handed), item counter, empty, `func_800904C8` (a sound, group 5) | `false` if the held thing is another item or the counter is empty; the C's re-read of the receiver's actor after the hand-over is the heap's refresh and is not ported (D-20, §3) | held none, same, other; empty or not |
| C10 | `func_8008F62C` (deferred by C11) | the hand point | `Players::get`, `model_mid_point`, 4a `spawn_at_point` (the item's actor, the yaw), the spawned actor's local flag := 1, `Carry` hold (U2 F-hold), `StateMachine::current_has(CARRYING)`, `set_state(0x3A)` if not | – | carrying trait on and off |
| C11 | `func_8008F6B8` (group 3's `func_8009AB78`, 4d `bs/carry`, `bs/throw`) | `Carry::held`, the held id | hold again if it is the item; else 4a `DeferredCalls::push(C10, slot, PlayerMarker::word_04)` | – | held none, same, other |
| C12 | `func_8008F7B4` (`func_800F63B4`) | `Carry::held` (**[D]** without arguments) | release (U2) if it is the item; item use | – | as C11 |
| C13 | `func_8008F748` (`func_800F838C`) | – | 4d `first_prop_with_id_near_actor`, `prop_position`, `hand_over_to` | – | the prop `None`: the original reads through NULL: panic `"abilities: no prop for move_to_prop"` (DEVIATIONS N-1, glitch candidate) |
| C14 | `func_8008F788`, `func_8008F828`, `func_8008F854` (facades) | – | item `func_800D1844`, count, show | **[D]** `s32`/`int` without `return`: the callee's result is left in the register; planned as returned (`F828` the count, `F788` the callee's word, `F854` void: `show_item` has none) | – |
| C15 | `func_8008F880` (4d `ba/sub`, `ba/wandglow`, `bs/tnt`) | the actor's position | `Actors::of_marker`, `copy` | O6: the out-pointer becomes the result | – |
| C16 | `func_80094348`, `func_800947EC` | `EggSelection::options` | – | test: 0/1; set or clear the mask as it comes | each bit |
| C17 | `func_80094370`, `func_800946C4` (4 minigames: `coderoombits`, `twinklies`, `hoopswoop`, `trashcangame`; C18; C21) | options, mode, index | – | modes 0, 1, 2: their option bits, in the C's order; any other mode stores the mode and leaves the options; then mode, index := 0 | modes 0 to 2, and 3 (stores only) |
| C18 | `func_80094430` (C19, C21, group 3's 0x99B94, S5) | options, step timer 13 | C17 with 2 (time not 0) or 0; option `TIMED` set (time > 0) or cleared; `StepTimers::set` | time 0, negative, positive | 0, ±1 ulp |
| C19 | `func_80094390` (C27) | step timer 13 | `bt_render`'s `func_800C954C`, `can_interact`, the step timer's decrement (4c-3's `StepTimers::count_down`, Q-4c6-5, P4-11); when all three: `PlayerHandover::set_egg_time(0)`, C18(0), `func_80101180` (a sound); then unless `func_800C0638` (dialog): `func_800D2498` (the HUD's count) with the timer truncated (`truncate_to_i32`) | the decrement's test order as the C's `&&` | timer at 0 and one step above |
| C20 | `func_800944E0`, `func_800944F8` (4d's egg states, U3) | `EggLists::shots[kind]` | – | the two bytes of the kind | kind 0 to the table's end; beyond: panic `"egg shot table: kind out of range"` (N-2) |
| C21 | `func_80094510`, `func_80094C64` (15 and 4) | mode, index | – | the list's entry, 0 at the terminator | mode beyond the lists or index beyond the terminator: panic (N-3, N-4) |
| C22 | `func_80094538` (lifecycle free) | – | `PlayerHandover::set_egg(selected)`, `set_egg_time(timer 13)` | – | – |
| C23 | `func_80094574` (C24, group 3) | index | U4 `has_egg` (`_gcegg_entrypoint_6`) | first pass: the wanted kind if available; second: the first available; else index 0 | wanted available, not, absent |
| C24 | `func_80094644` (lifecycle init) | options, mode, index, HUD phase | options := 0; C17(0); C23(handover's egg); C18 with the handover's time if not 0 (the time truncated to an integer first: `(s32)`, then back to float) | this order | time 0, 0.5, 1 |
| C25 | `func_800949BC` (C26) | – | `current_has` (trait 0x80000), `FirstPerson::is_aiming_eggs` (P2-76), U3 `shot_pending` | `||`, `&&` short-circuit as the C | – |
| C26 | `func_80094A10` (C28, S5) | index | C25; C21; U4 `has_egg`; C33 when the kind changed | the next available kind, wrapping at the terminator; **no available kind: the loop does not end**, as the original | one, two, all available |
| C27 | `func_80094864` (lifecycle update) | options, HUD phase | `can_interact`; option `TIMED` → C19; option `SHOW_COUNT` → U4 item, show unless `FREE`; unless `NO_CYCLE`: the HUD phase machine (C28, C31, C32, C33) | phases 0 → 1 on R; 1 → 2 when C32; 2 → 0 when not C32 | each phase × R × C32 |
| C28 | `func_80094824` (C27) | – | `tapped_r(9)` → C26, C30; then C31 | **[D]** `int` without `return`: void | – |
| C29 | `func_80094AB4` (U3: `baeggaim_3`, `fpctrl` `func_80800970`) | options, index | C21, `has_egg`, item show | nothing if `NO_COUNT_POPUP`, kind 0 or not available | each |
| C30–C32 | `func_80094C88` (show every available kind's counter), `func_80094D04` (hide the others' counters: `func_800D27C8`, `func_800D1C5C`, `func_800FAA34` for a counter ≥ 0), `func_80094DA8` (whether every available kind's counter answers `func_800D27F4` non-zero) | the list | the item calls per available kind, in list order | C30 **[D]** `int` without `return`: void; C32 returns 0/1 | lists of 1, 2, 3 kinds |
| C33 | `func_80094E40` (C26, C27) | – | U4 `selection_sound` (`_gcegg_entrypoint_2`), `func_800FC660` | **[D]** called with the kind, declared without parameters; the callee reads the kind from the register: the kind is passed explicitly | – |
| C34 | `func_80094B14` (U3 aim; 4d egg and crouch states) | flag 0x34, options | U4 item; item empty; show; sound 0xF; `Players::slot_of(CLOCKWORK)` | `false` (show and sound) when flag 0x34 or (not `FREE` and empty); `false` for the clockwork kind while a clockwork Kazooie is in a slot; else `true` | each |
| C35 | `func_80094BC0` (4d egg states, S5) | options | U4 item, count | 1 if `FREE`, else the count | – |
| C36 | `func_80094C0C` (U3 spawn, S5) | options | `is_dragon_kazooie`, item use | nothing if `FREE`; the fire kind is not spent while Kazooie is a dragon. **[D]** `int` without `return`: void | each |
| C37 | `suinv_entrypoint_0` (4d `ba/fly`, `bs/bwhirl`, `bs/crouch`, group 2 `bainput`) | `*state` | item empty, count; show, `func_800FC63C` (the jingle), or item add (minus the amount, only if not 0) | the failure (success) state stored unless it is -1; O6: the interface's `&mut i32` (4c §5.2.1) | count − amount −1, 0; amount 0; -1 for each state |
| C38 | `func_80800000_badeathmatch` | the ammo block | – | current := 1, the three bytes := 0 | – |
| C39 | `badeathmatch_entrypoint_1`, `_2` (lifecycle init, free) | +0x158 | `func_800EA068(0x40)` (4b map option); alloc; C38. Free: `func_800C968C(func_800A4C68(player), 9)` | `Some` only in maps with option 0x40 | – |
| C40 | `badeathmatch_entrypoint_0` (C41, S5) | current, ammo, max | C46 per step; `func_800FC6B0(selection_sound)` | up to seven steps to a kind with ammo, then on until a kind with a maximum; **the second loop does not end if no kind has a maximum**, as the original | – |
| C41 | `badeathmatch_entrypoint_3` (lifecycle update) | unlimited, timed, locks, timer 13 | transformation (**[D]** called without arguments: the player in the register), state; `tapped_r(7)` → C40; timed and decrement → C43(0) | nothing for the clockwork Kazooie or state 0xD7 | each |
| C42 | `badeathmatch_entrypoint_5` (group 3, S5 ×3) | max, ammo, current | `bt_core` clamp (`func_800F0D90`: **[D]** an extra argument, the player, passed and ignored: 4c §5.2.1 marks it); when the delta is positive: current := egg if the current kind's ammo is 0, then `func_80101238` with the egg and the slot packed (egg × 16 + slot) | 1 for a kind whose maximum is negative; the new count | delta −, 0, +; count at 0 and the maximum |
| C43 | `badeathmatch_entrypoint_8` (C41, S5) | unlimited, timed, timer 13 | `StepTimers::set`; `func_80101180` (the end sound) when no longer unlimited | – | 0, ±1 |
| C44 | `_4`, `_6`, `_7`, `_9`, `_10`, `_11` (S5, `ch/fpsgame`, `su/multiscore`) | the block | – | `_4` the item's kind (0x40 to 0x45 → 1 to 6, else 0); `_6` 7 while unlimited, else current; `_9` the timer rounded (`+ 0.5`, `truncate_to_i32`) while unlimited, 1 for a negative maximum, else the count | items 0x3F to 0x46; timer .49 and .5 |
| C45 | `badeathmatch_entrypoint_5`'s neighbours read without a test | +0x158 | – | every function but `_1`, `_2` reads the block without testing for none: `None` panics `"deathmatch ammo: <function> without the block"` (N-5, glitch candidate: S5's states run in other maps) | – |
| C46 | `func_80800028_badeathmatch` (C40) | the cycle table | – | the next kind after a kind, indexed from 1: **kind 0 reads the byte before the table**: panic `"deathmatch cycle: kind 0"` (N-6, glitch candidate: `current` is 0 only after `_7(0)` or C42 with egg 0) | kinds 0, 1, the last |

**Exceptions.** O6: C37 keeps the interface's `&mut i32` (the state is
written in two of four paths, the caller's value kept otherwise: the
form 4c §5.2.1 fixed). O7: C17's option bits are set in the C's order;
C42's three stores (count, current, the HUD call) keep their order. No
stop point.

**DEVIATIONS rows** (the porter writes them): G-1 the fall-through of
C7; N-1 to N-6 the panics above, each with its message.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x18 (1 byte; the block holds a pointer to it) | game state; no writer in the group (a search of `src/` for the block's index found none besides the allocation's clearing) | `AttackState { pub active: u8 }` (T1) [O1 not proved: the byte stays `u8`; Q-4c6-9 for its name] |
| +0x64 (4 bytes) | game state | `EggSelection` (T2) |
| +0x158 (0x30 bytes, allocated in maps with option 0x40) | game state | `Option<Box<DeathmatchAmmo>>` (T5; 4c §3.2, O4); the last 0xC bytes are read by nothing (O10: not ported, `allow`ed) |
| `D_80117E30` (three lists, zero-terminated) | initialised data | `EggLists::per_mode` (T4), ROM content |
| `D_80117E3C`, `D_80117E3D` (two bytes per kind) | initialised data | `EggLists::shots` (T4) |
| `D_80800550_badeathmatch` | initialised data of the overlay | `DeathmatchCycle` (T6), ROM content, loaded with the module |
| the receiver's pointer refreshed by C9 | mechanism (the actor array may move, D-20) | nothing: the receiver is a `MarkerId` |

## 4. Types (ids T…)

```rust
/// T1. +0x18 (1 byte). Read by `attack_on` only.
pub struct AttackState { pub active: u8 }
/// T2. +0x64 (4 bytes).
pub struct EggSelection {
    pub mode: EggMode,          // +0x00 [O2: stored as the setter gets it]
    pub index: u8,              // +0x01: into the mode's list
    pub options: EggOptions,    // +0x02 [O3, R-bit]
    pub hud_phase: EggHudPhase, // +0x03 [O2: closed: every writer stores a literal]
}
/// T3.
pub struct EggMode(pub u8);
impl EggMode { pub const NORMAL: Self = Self(0); pub const MINIGAME: Self = Self(1); pub const UNLIMITED: Self = Self(2); }
pub struct EggOptions(pub u8);
impl EggOptions {
    pub const NO_CYCLE: Self = Self(0x1); pub const NO_COUNT_POPUP: Self = Self(0x2);
    pub const FREE: Self = Self(0x4); pub const SHOW_COUNT: Self = Self(0x8); pub const TIMED: Self = Self(0x10);
}
#[repr(u8)] pub enum EggHudPhase { Closed = 0, Opening = 1, Open = 2 }
/// T4. ROM content (`D_80117E30`, `D_80117E3C`); loaded by the player's module with the roster.
pub struct EggLists { pub per_mode: Vec<Vec<EggKind>>, pub shots: Vec<EggShotRow> }
/// The two bytes of a kind (`func_800944E0`, `func_800944F8`).
pub struct EggShotRow { pub burst: u8, pub rapid: u8 }
/// T5. +0x158 (0x30 bytes).
pub struct DeathmatchAmmo {
    pub max: [i16; 8],   // +0x00; negative: no limit
    pub ammo: [i16; 8],  // +0x10
    pub current: EggKind, // +0x20
    pub unlimited: bool, // +0x21 [O1: C38, C43 store 0/1; every reader tests]
    pub timed: bool,     // +0x22 [O1: as `unlimited`]
    pub locks: DeathmatchLocks, // +0x23 [O3: `ch/fpsgame` sets and clears masks; any bit blocks the cycling]
}
pub struct DeathmatchLocks(pub u8);
/// T6. ROM content of `ba/deathmatch` (the kind after a kind).
pub struct DeathmatchCycle(pub Vec<EggKind>);
```

Catalogue (`types.toml`): T1
(origin: the block +0x18), T2/T3 (+0x64), T4 (`D_80117E30`, alias
`D_80117E3C`), T5 (+0x158), T6 (`D_80800550_badeathmatch`).
`EggKind::NONE` (0) and `EggKind::FIRE` (2), `CLOCKWORK` (5),
`GOLDEN` (7: the kind C44's `_6` shows while unlimited) are U4's
constants (U4 §4). `StepTimerId::EGGS` (13) is
group 3's name (demand, §0.5). `AttackKind` constants: §8.

## 5. Functions (ids F…)

All fixed. Bounds: `AttackBounds = PlayersState + PlayerInputWorld +
TransformationsWorld + ActorWorld + VolumesWorld`, `EggBounds =
PlayersState + PlayerInputWorld + CollectiblesWorld + HudWorld + SfxWorld`
(stand-ins in `src/up.rs`).

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_8008ED80`, `func_80094340` | – | dropped (block size) | C1 |
| F2 | `func_8008ED88` | `walk_to_actor<W>(world, player, point: &Vec3, actor: MarkerId)` | ported (interface) | C2 |
| F3 | `func_8008EE04` | `fn if_flag(set: bool, kind: AttackKind) -> AttackKind` (private) | ported | C3 |
| F4 | `func_8008EE1C` | `area_hit_filter<W: PlayersState + ActorWorld>(world: &mut W, actor: ActorIndex, player: i32) -> i32` (4b's `AreaFilter<W>`) | ported | C4 |
| F5 | `func_8008EE88` | `area_hit_at_player<W>(world, player, radius: f32)` | ported [D] | C5 |
| F6 | `func_8008EEC4` | `area_hit<W>(world, player, point: &Vec3, radius: f32, kind: u16)` | ported [D] | C6 |
| F7 | `func_8008EF3C` | `attack_on<W: AttackBounds>(world, player, target: Option<MarkerId>) -> AttackKind` | ported (interface) | C7 |
| F8 | `func_8008F4F0` | `touch_attack<W>(world, player) -> AttackKind` | ported (interface) [D] | C8 |
| F9 | `func_8008F568` | `hand_item<W>(world, player, item: i32, receiver: MarkerId) -> bool` | ported (interface) [D] | C9 |
| F10 | `func_8008F62C` | `hold_spawned_item<W>(world: &mut W, args: &[u32])` (a `DeferredHook<W>`: `args[0]` the player slot, `args[1]` the item's actor, as the queue gives them) | ported | C10 |
| F11 | `func_8008F6B8` | `hold_item<W>(world, player, item: i32)` (the interface's `hold_item`, P2-74) | ported | C11 |
| F12 | `func_8008F7B4` | `use_held_item<W>(world, player, item: i32)` (the interface's `use_held_item`, P2-74) | ported [D] | C12 |
| F13 | `func_8008F748` | `move_to_prop<W>(world, player, prop_id: i32, actor: Option<ActorIndex>)` | ported | C13 |
| F14 | `func_8008F788` | `item_word<W>(world, player, item: i32) -> i32` | ported [D] | C14 |
| F15 | `func_8008F828` | `item_count<W>(world, player, item: i32) -> i32` | ported [D] | C14 |
| F16 | `func_8008F854` | `show_item<W>(world, player, item: i32)` | ported [D] | C14 |
| F17 | `func_8008F880` | `marker_position<W: ActorWorld>(world: &W, marker: MarkerId) -> Vec3` | ported [O6] | C15 |
| F18 | `func_80094348`, `func_800947EC` | `EggSelection::has(&self, EggOptions) -> bool`, `set_option(&mut self, EggOptions, on: bool)` | ported (level 1) | C16 |
| F19 | `func_800946C4`, `func_80094370` | `EggSelection::set_mode(&mut self, mode: EggMode)`; `reset_mode` = `set_mode(NORMAL)` (alias on the same item: a wrapper with a literal) | ported, merged | C17 |
| F20 | `func_80094430` | `set_unlimited_eggs<W>(world, player, time: f32)` | ported (interface) | C18 |
| F21 | `func_80094390` | `fn update_unlimited_timer<W: EggBounds>(…)` (private) | ported | C19 |
| F22 | `func_800944E0`, `func_800944F8` | `EggLists::burst(&self, EggKind) -> u8`, `rapid(&self, EggKind) -> u8` | ported (level 3) | C20 |
| F23 | `func_80094510` | `EggSelection::selected(&self, lists: &EggLists) -> EggKind` | ported (interface) | C21 |
| F24 | `func_80094C64` | `EggSelection::kind_at(&self, lists: &EggLists, index: u8) -> EggKind` | ported | C21 |
| F25 | `func_80094538` | `save_egg_selection<W>(world, player)` (lifecycle free step) | ported | C22 |
| F26 | `func_80094574` | `select_egg<W>(world, player, wanted: EggKind)` | ported (interface) | C23 |
| F27 | `func_80094644` | `init_egg_selection<W>(world, player)` (lifecycle init step) | ported | C24 |
| F28 | `func_800949BC` | `fn cycling_blocked<W>(…) -> bool` (private) | ported | C25 |
| F29 | `func_80094A10` | `cycle_egg<W>(world, player) -> EggKind` | ported | C26 |
| F30 | `func_80094864` | `update_egg_selection<W>(world, player)` (lifecycle update step) | ported | C27 |
| F31 | `func_80094824` | `fn update_egg_hud<W>(…)` (private) | ported [D] | C28 |
| F32 | `func_80094AB4` | `show_current_egg_count<W>(world, player)` | ported | C29 |
| F33 | `func_80094C88`, `func_80094D04`, `func_80094DA8` | `show_egg_counts`, `hide_other_egg_counts`, `egg_counts_settled -> bool` (private) | ported (copies that differ: one private iterator `available_eggs(&EggSelection, &EggLists, &W)` over (index, kind) in list order is their shared part) | C30–C32 |
| F34 | `func_80094E40` | `fn play_selection_sound<W>(world, egg: EggKind)` (private) | ported [D] | C33 |
| F35 | `func_80094B14` | `can_fire_egg<W>(world, player) -> bool` | ported | C34 |
| F36 | `func_80094BC0` | `egg_supply<W>(world, player) -> i32` | ported | C35 |
| F37 | `func_80094C0C` | `spend_egg<W>(world, player, egg: EggKind)` | ported [D] | C36 |
| F38 | `suinv_entrypoint_0` | `ammo::spend_item<W>(world, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32)` | ported (interface) | C37 |
| F39 | `func_80800000_badeathmatch` | `DeathmatchAmmo::new() -> Self` | ported | C38 |
| F40 | `badeathmatch_entrypoint_1`, `_2` | `init_deathmatch_ammo<W>(world, player)`, `free_deathmatch_ammo<W>(world, player)` | ported (lifecycle steps) | C39 |
| F41 | `badeathmatch_entrypoint_0` | `cycle_deathmatch_egg<W>(world, player) -> EggKind` | ported | C40 |
| F42 | `badeathmatch_entrypoint_3` | `update_deathmatch_ammo<W>(world, player)` (lifecycle update step) | ported [D] | C41 |
| F43 | `badeathmatch_entrypoint_5` | `change_ammo<W>(world, player, egg: EggKind, delta: i32) -> i16` | ported (interface) [D] | C42 |
| F44 | `badeathmatch_entrypoint_8` | `set_deathmatch_unlimited<W>(world, player, time: f32)` | ported | C43 |
| F45 | `badeathmatch_entrypoint_4` | `DeathmatchAmmo::egg_of_item(item: i32) -> EggKind` | ported (interface) | C44 |
| F46 | `badeathmatch_entrypoint_6` | `DeathmatchAmmo::shown_egg(&self) -> EggKind` | ported | C44 |
| F47 | `badeathmatch_entrypoint_7`, `_10`, `_11` | `DeathmatchAmmo::set_current(&mut self, EggKind)`, `set_ammo(&mut self, EggKind, ammo: i16, max: i16)`, `set_locks(&mut self, DeathmatchLocks, on: bool)` | ported (level 1) | C44 |
| F48 | `badeathmatch_entrypoint_9` | `Player::deathmatch_count(&self, egg: EggKind) -> i32` (level 2: the timer) | ported | C44 |
| F49 | `func_80800028_badeathmatch` | `DeathmatchCycle::next(&self, EggKind) -> EggKind` | ported | C46 |

58 entries: 2 dropped (F1), 2 merged into F19, 54 ported. `_10`'s
parameters `ammo`, `max` are `i32` in the C and stored as halfwords: the
truncation is the caller's (`as i16`, the C's store). The facades of
1ECE0B0 are R-facade's (aliases on F14 to F16, F12, F13, F7, F8, F9).

**`AbilitiesWorld`, added (R-outside):** `egg_selection_set_mode(player,
mode: EggMode)` (the minigames), `deathmatch_set_current(player, egg)`,
`deathmatch_set_ammo(player, egg, ammo: i32, max: i32)`,
`deathmatch_set_locks(player, locks: DeathmatchLocks, on: bool)`
(`ch/fpsgame`), `selected_egg(player) -> i32`, `egg_count(player, egg:
i32) -> i32` (5c-6's names for `_6`, `_9`, kept: Q-4c6-8).

## 6. The cut

- `abilities.rs` (the module root, with `AbilitiesWorld`): F2 to F17, the
  attack and the carried item.
- `abilities/egg_selection.rs` (new file inside `abilities`; the mapping
  target stays `abilities`, preferred): T2 to T4, F18 to F37.
- `abilities/ammo.rs`: F38. `abilities/deathmatch_ammo.rs`: T5, T6, F39
  to F49.
- No function is over 80 lines but F7 (116): it stays one `match` on the
  transformation and one on the state (§7); its arms call F3.

## 7. Idioms

- F7: two `match`es as the C: the transformation's (with the Kazooie and
  first-person arms nested), then the attack byte, then the state's. The
  fall-through of the C becomes explicit: the arm for `JUMP` and
  `FALL_TUMBLING` tests its condition and then **continues** into
  `FALL`'s test and then 0x124's (a helper `falling_attack(…, from_jump:
  bool)`), never three separate arms that return. Comment G-1.
- F26 and F29: the loops over the list stop at the terminator kind 0 and
  restart at index 0, as the C; F29's `loop` has no bound (the original
  hangs without an available kind; §9).
- F33: one iterator over the mode's list in ascending index, stopping at
  the terminator; `hide_other_egg_counts` skips the current index,
  `egg_counts_settled` returns at the first counter that is not settled.
- F41: the first loop takes up to seven steps (`for _ in 1..8`), the second
  is unbounded, as the C.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `func_8008EF3C` | `attack_on` (interface) |
| `func_8008EE1C`, `EE88`, `EEC4` | `area_hit_filter`, `area_hit_at_player`, `area_hit` |
| `func_8008F6B8`, `F7B4`, `F62C` | `hold_item`, `use_held_item`, `hold_spawned_item` |
| `func_8008F748`, `F788`, `F828`, `F854`, `F880` | `move_to_prop`, `item_word`, `item_count`, `show_item`, `marker_position` |
| `func_800946C4` | `EggSelection::set_mode`; options `NO_CYCLE`, `NO_COUNT_POPUP`, `FREE`, `SHOW_COUNT`, `TIMED` |
| `func_80094A10`, `B14`, `BC0`, `C0C` | `cycle_egg`, `can_fire_egg`, `egg_supply`, `spend_egg` |
| `badeathmatch_*` | `deathmatch_ammo::…` as §5 |

`AttackKind` constants (T18; group 6 names them, 4c §7): `NONE` 0,
`BEAK_BUSTER` 1, `BEAK_BARGE` 2, `CLAW_SWIPE` 4, `TWIRL` 7, `SNOWBALL` 9,
`FALLING` 0xA, `BILL_DRILL` 0xB, `PACK_WHACK` 0xC, `MUMBO` 0xF,
`DETONATOR` 0x11, `VAN` 0x12, `KAZOOIE_PECK` 0x14, `FIRST_PERSON_FORM`
0x16, `TREX_LARGE_ROAR` 0x17, `TREX_SMALL_ROAR` 0x18, `FLAMETHROWER` 0x19.
The nine the code does not name are provisional named constants (P2-96,
Q-4c6-9; named after the state or transformation that yields them, in
Q-4c6-9's order; the author confirms them in the list): `STATE_2A` (P) 3
(the states 0x2A or the attack byte), `STATE_11_A9` (P) 5, `ROLL` (P) 6,
`PLAIN_CLAW_SWIPE` (P) 8, `STATE_189` (P) 0xD, `GOLIATH_FIRST` (P) 0xE,
`GOLIATH_SECOND` (P) 0x10, `STATE_124` (P) 0x13, `KAZOOIE_C2_C4` (P)
0x15. The attack byte +0x18 is `AttackState::active` (P). Vocabulary: "egg kind"
(never type), "selection", "options", "ammo" (deathmatch), "item"
(collectibles).

## 9. For the specification and the adapter

- State: blocks +0x18, +0x64, +0x158 (the 0x24 bytes read), step timer 13,
  flags 0x1C to 0x3E, the state, the transformation; `Players::egg_lists`
  as ROM content (`rom`).
- Specials: F7 the vertical velocity at 0 and the code's bound ±1 ulp,
  stable and not; F18/C18 times 0, ±1 ulp; C24 times 0.5 and 1 (the
  integer round trip); C44 `_9` timer `n + 0.49`, `n + 0.5`; C42 counts
  at 0 and the maximum, deltas −1, 0, +1, maximum negative; C37 count −
  amount at −1 and 0, states −1.
- Not drawable: C26 and C40 with no available kind (the original does not
  return): the specification's `state` always holds an available kind
  (a fixed context in `egg_cycle.toml`).
- Stubs, in order: F7's callees (each returns what the specification
  draws, O13 for the `bool`s); F6's querier set and clear around 4b's
  call; F4 runs for real under `allow` (I19 callback, `callback = true`
  on 4b's stub).
- Panics N-1 to N-6: unit tests, one per message.

## 10. Considered and rejected

- `attack_on` as a table of (state, flag, kind) rows: the arms differ in
  their tests (targets, velocities, the fall-through); a table hides them.
- `AttackKind` as an enum: values the C does not name reach group 2 and
  4a as numbers (O2: the newtype is fixed by the interface).
- `EggMode` as an enum: the minigames' argument is stored as it comes and
  a value beyond the lists only panics on the next read (O2).
- One function for `func_80094C88`, `D04`, `DA8`: they differ in the
  skip and the result (§6.7: copies that differ).
- Dropping C9's pointer refresh silently: it is named in §3 as the
  mechanism D-20 removes.
- The nine unnamed attack kinds as the C's literals with a comment (the
  planner's choice): overturned by P2-96 (provisional named constants, §8).
- `release_item(.., second_way: bool)` as the interface's door forwarding
  to F11/F12: void, the interface has `hold_item` and `use_held_item`
  (P2-74).
- "4d's states and transformations call the group directly" (§0.4): the
  planner's text, corrected by P2-100 (4c §6.4).

## 11. Open questions (ids Q-4c6-…)

Group-wide questions (more than one unit) are here; each unit's own are
in its plan, numbered on from these.

- **Q-4c6-1. 366 functions, not 367** (the brief, the mapping). Blocks:
  U4 F-motion. The mapping's `func_800EE7F8` in `su/eggmove.c` is a call
  inside `sueggmove_entrypoint_9` that the index read as a definition; the
  real function is `core2/1EC8070.c`'s (`bt_core::math`, a vector copy).
  Options: (a) the porter's fragment drops it from `eggs::motion`; (b)
  keep it as an alias. Recommendation (a). The plans assume (a).
  **Answered (2026-11-18, P2-170):** 366 functions; the mapping is corrected (the coordinator's count confirms it).
- **Q-4c6-2. The mapping fragment for `eggs::plain` and `eggs::firing`.**
  Against the mapping (and 4c §8 where it names the modules). Blocks: U3,
  U5. `ba/egg/fire.c` and `ch/egg/fire.c` share the target
  `eggs::fire`; the five plain kinds are near copies. Options: (a)
  `eggs::firing` for the player's firing (`ba/egg/fire.c`), `eggs::plain`
  for normal, fire, ice, golden, grenade (one module); (b) the mapping as
  it is, with the shared parts in `eggs::common`. Recommendation (a).
  The plans assume (a).
  **Answered (2026-11-18, P2-171):** the group's fragment is accepted: `eggs::firing` and `eggs::plain`.
- **Q-4c6-3. `release_item` as two methods** (against 4c §5.2.1). The two
  originals do different things: `func_8008F6B8` puts the item into the
  hands (holds the carried one again or spawns it), `func_8008F7B4`
  lets go of it and uses the item. Options: (a) `hold_item(player, item)`
  and `use_held_item(player, item)`; (b) the interface's `release_item(..,
  second_way: bool)`. Recommendation (a).
  (The interim door is void: P2-74.)
  **Answered (2026-11-18, P2-74):** (a): `hold_item(player, item)` and `use_held_item(player, item)`; the interface's `release_item` is replaced and the interim door goes.
- **Q-4c6-4. The stale target of `touch_attack`** (C8). Options: (a)
  `None`; (b) the porter reads the caller's register from the assembly and
  passes what it holds. Recommendation (a): the two kinds the function
  keeps (0xB, 1) come from arms that do not read the target.
  **Answered (2026-11-18, P2-95):** (a): `None` (C8).
- **Q-4c6-5. `StepTimers::decrement`** (demand on 4c-3: `_batimer_decrement`,
  used by U1 C19, C41). Signature `decrement(&mut self, timer: StepTimerId)
  -> bool` (true when it ran out this step). Recommendation: 4c-3 adds it
  to the block (level 1).
  **Answered (2026-11-18, P4-11):** 4c-3 provides the item: its `timers.md` F14 ports `_batimer_decrement` as `StepTimers::count_down(timer, delta) -> bool`; this group calls it (C19, C41). Plan 4c/g3 is not changed by this pass (record APPLY_B, Not applied).
- **Q-4c6-6. `walk_to_actor`'s `point`** (against 4c §5.2.1): the original
  does not read its second argument. Options: (a) drop the parameter; (b)
  keep it. Recommendation (b) (group 3's caller passes it; no cost).
  **Answered (2026-11-18, P2-75):** (b): the parameter stays.
- **Q-4c6-7. The radius of the area hit** (C5, C6): the K&R function
  takes the radius as an `int`; the flame line passes a float. Options:
  (a) `f32` throughout (the bits pass through); (b) the porter confirms
  from the assembly of `bs/bbarge`, `bs/bbuster`. Recommendation (a) with
  (b) as the check.
  **Answered (2026-11-18, P2-01):** (a) with (b) as the check: `f32` throughout; the porter reads each site in `oracle_build/us` and ports what the assembly shows (C6).
- **Q-4c6-8. 5c-6's names for `_badeathmatch_entrypoint_6`, `_9`**:
  `selected_egg(player) -> i32`, `egg_count(player, egg: i32) -> i32`.
  R-outside would derive `deathmatch_shown_egg`, `deathmatch_count`. The
  written names hold (4c §5.1); recommendation: keep them.
  **Answered (2026-11-18, P2-164):** 5c-6's names `selected_egg`, `egg_count` are kept.
- **Q-4c6-9. Names the code does not give** (R-5.1): the attack byte +0x18
  (`active`?), the attack kinds 3, 5, 6, 8, 0xD, 0xE, 0x10, 0x13, 0x15 (the
  states 0x2A or the byte; 0x11, 0xA9; the roll's states; the plain claw
  swipe; 0x189; Golden Goliath's two; 0x124; Kazooie's 0xC2/0xC4).
  Recommendation: the author names them.
  (The interim literals are void: P2-96, §8.)
  **Answered (2026-11-18, P2-96):** against the planner: provisional named constants (P), confirmed by the author in the list (§8; the old choice is in §10).
- **Q-4c6-13. `Players::egg_types` and `Players::taxi_pack`** (against
  4c §3.1's `Players`, which holds `egg_lists` as the group's only
  group-wide field). Blocks: U4 (T4, the `gc/egg` table), U6 (T1, the
  pack `D_8012AB70`, kept across maps). Both are one per game, not per
  player, and only group 6 reads them. Options: (a) two fields of
  `Players` beside `egg_lists`; (b) fields of `World` with accessors in
  `AbilitiesWorld`. Recommendation (a): the same form as `egg_lists`, and
  the player's lifecycle (`free_taxi_pack`, `init_taxi_pack`) already
  reaches `Players`. Planned (a); the interface's `Players` and the
  crate's copy of it (`src/c4/`) now declare them (P2-77; the
  `PlayersGroup6` aside is gone).
  **Answered (2026-11-18, P2-77):** (a): two fields of `Players` beside `egg_lists` (the interface declares them).

## 12. Checks

- [x] The C of every function was read in full; every function of the
      mapping is in §5 exactly once (58).
- [x] Contract complete; stop points and wraps "none" by the table's head.
- [x] Thresholds with specials (§9); C26/C40's endless loops fixed out by a
      context file.
- [x] Pointers into tables: the lists and the cycle are indexed (O14 not
      needed: no reference is kept).
- [x] Closed sets and flags cite O1 to O3 (T2, T3, T5).
- [x] `&mut` output: C37 only, the interface's (O6 noted).
- [x] No duplicate type: `EggKind`, `AttackKind` are the interface's;
      grep of `workers/p4c/scratch`, `g3`, `p4a`, `p4b`, `p5` scratch.
- [x] No function over 80 lines without its cut (F7: §7).
- [x] No positional names; unnamed values are Q-4c6-9.
- [x] Declarations compiled: `workers/p4c/g6/src/abilities.rs`,
      `blocks.rs` (`cargo check` clean).
- Not checked: the assembly behind the [D] rows (the porter's); whether
  play reaches N-1, N-5, N-6.
