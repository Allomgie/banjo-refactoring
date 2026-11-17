# Plan: `state_machine::form_data` (from `overlays/ba/data.c`; decomp `dd255b2`)

Read `machine.md` §0 first.

## 1. Summary

What the shared states need to know about the player's transformation and
situation. A classifier turns the transformation, the running state's
class and traits, the water, two state timers, the party's mode and the
handover's arrival into one of 36 **profiles**; 23 tables with a row per
profile give the state to rest, fall, jump, be knocked, be hurt or die in,
the drone state of each mode with its animation, the step sounds, and
which function chooses the walk's animation. A second classifier does the
same from the handover's arrival, for a player that has just entered a
map.

Shape: `FormProfile` is an enum of the 36 profiles; `FormData` holds the
tables as typed arrays indexed by it (ROM content, loaded at run time);
each look-up is a function "classify, read the row". The look-ups by the
running state are world functions (the classifier makes two up-calls,
Q-4c3-1); the ones by the arrival are readers of the players' state.

## 2. Contract (ids C…)

No stop point and no wrap in any row; one random draw (C9).

| Id | Original, callers | Reads | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_80800000_badata`; the 33 look-ups | the current state; the common block's transformation; per branch the state's class and traits, `Player::in_water`, the party's mode, the state timer `WADING_BOOTS`, the handover's arrival | per branch, only where the original reaches it: `LifecycleWorld::medium_class` (Banjo in water unless the party's mode is 3; the pair in water, last), `LifecycleWorld::movement_class` (the pair, after the arrival's test) | a `switch` over the transformation whose `default:` is the pair's branch (every id without a case, also 0 and those beyond 0x13); the tests of a branch are an ordered chain and the first that holds decides; a medium class other than 2 gives the profile of class 1 | every transformation 0 to 0x14; per branch each test on and off in the chain's order; the stubs 0 to 3 for the medium, 2 to 4 for the movement class |
| C2 | `func_80800388_badata`; `_badata_entrypoint_35` | the handover's arrival; the transformation; `in_water`; the party's mode; `Position::y` and `PlayerCollision::water_height`; the state timers `TURBO_TRAINERS`, then `WADING_BOOTS` | none | the same `switch`; in water Banjo dives if his height is not above the water's height less a literal of the code, the pair with another literal (strict `<` for "at the surface") | the height on each bound and one ulp either side; arrivals 0 to 8 |
| C3 | `_badata_entrypoint_0` to `_5`, `_7`, `_9` to `_11` (drone modes and `bs/rest`, 1 to 4 callers each); the helper `func_808006AC_badata` | C1, one row of one of ten tables | C1's | the animation and the duration of the row | – |
| C4 | `_badata_entrypoint_21`, `_23`, `_29`, `_31`, `_32` (`drone`, `answers`, 4d) | C1, the same tables' state column (walk, bitten, and the three rest tables) | C1's | the halfword, sign-extended | – |
| C5 | `_badata_entrypoint_6`, `_22` (the fall-die mode; `drone`) | C1, a row of `D_80801718` | C1's | `_6`: the animation and three floats; `_22`: the state | – |
| C6 | `_badata_entrypoint_8`; `_12`, `_13` (the jump and the slide mode) | C1, a row of `D_80802648`; of `D_80802498` | C1's | `_8`: an animation and two floats; `_13` and `_12`: the row's first and second pair of an animation and a duration | – |
| C7 | `_badata_entrypoint_14`, `_15` (the `api`, the walk mode; `bs/rest`) | C1, a byte of `D_80801640`; of `D_80801664` | C1's | the byte as it is | – |
| C8 | `_badata_entrypoint_17`, `_19` (group 5's step sounds); `func_80800AA4_badata`; `_18` | C1; the profile's list of a table, its count and offset | C1's | an index not below the list's count reads entry 0 and answers "out of range"; the pitch is the entry's plus the list's offset (one addition); `_18`: the first table's offset | index -1, 0, count - 1, count; a count of 1 |
| C9 | `_badata_entrypoint_20` (3 callers) | C1, a row of `D_80801568` | **the random draw first** (`Rng`, through `EngineWorld::rng_mut`), then C1's | the first death state if the draw is above one half (strict), else the second | the draw on the bound |
| C10 | `_badata_entrypoint_26` (3) | C1, the same row's first halfword | C1's | – | – |
| C11 | `_badata_entrypoint_24`, `_25`, `_34` | C1, a halfword of `D_808014D8`, `D_80801520`, `D_80801490` | C1's | sign-extended | – |
| C12 | `_badata_entrypoint_27` (`answers`) | C1 **twice**, a halfword of `D_80801448` | C1's up-calls twice (the original classifies, drops the result and classifies again; the stub log shows both) | the entry passes through as it is, sign-extended, whether or not it is a state of the table \[A: which rows a caller can reach was not checked\] | a branch of C1 with an up-call |
| C13 | `_badata_entrypoint_35` (`interrupt`, group 2's spawn) | C2, a halfword of `D_80801490` | none | – | – |
| C14 | `_badata_entrypoint_28` (`helpers` C8) | C1, a word of `D_80801688` | C1's | NULL, or one of two functions of 4d | – |
| C15 | `_badata_entrypoint_30` (the talon trot) | the argument | none | the rest state of a control lock: a `switch` over 1 to 4 (2 and 4 share a state), 0 for anything else | 0 to 5 |
| C16 | `_badata_entrypoint_33` (`answers`, group 2's spawn) | `PlayerHandover::word_7c` | none | a `switch` over four actor ids of the code; `default:` and one of the cases give the same state | the four ids and another |
| C17 | `_badata_entrypoint_16` (2) | – | none | a literal of the code (a music track) | – |

Exceptions: none to O6 (every look-up returns its row or values; the
original's out-parameters are written after the classifier, with no stop
between) and none to O7.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_808010C8`, `D_80801298` and the eight lists they point to (`D_80801060` to `D_808010B0`, `D_80801278` to `D_80801288`) | initialised data | `FormData::step_sounds`, `step_sounds_alternate`, `step_sound_sets` [O14] |
| `D_80801448`, `D_80801490`, `D_808014D8`, `D_80801520` | initialised data | `knocked_states`, `resting_states`, `falling_states`, `jumping_states` |
| `D_80801568`; `D_80801640`, `D_80801664` | initialised data | `hurt_states`; `walks_on_ground`, `turns_in_rest` (P) |
| `D_80801718`; `D_80802498`, `D_80802648` | initialised data | `fall_die`; `slide`, `jump` |
| `D_80801958`, `D_80801A78`, `D_80801B98`, `D_80801CB8`, `D_80801DD8`, `D_80801EF8`, `D_80802018`, `D_80802138`, `D_80802258`, `D_80802378` | initialised data | `fired`, `walk`, `transform`, `transform_end`, `look`, `bubbled`, `bitten`, `rest_locked`, `rest_listening`, `rest_waiting` |
| `D_80801688` (a function or NULL per profile) | a table of functions | code: `SpeedAnimation` and its `match` (R-4.3, R-hook); the plan does not say which rows |
| `D_80800630_badrone` (`ba/drone`) | initialised data | `drone_mode_takes_hits` (`drone.md` C2) |

All of `FormData` is ROM content (R-1.10): `Players::form_data` (4c §3.3),
filled by `bt_game`'s loader from the overlay's data (Q-4c3-11); the plan
holds no value of it. The unit has no state of its own.

## 4. Types (ids T…)

Declared in `workers/p4c/g3/src/blocks.rs` (compiled); in short:

```rust
/// T1 [O2: closed; the two classifiers produce only these, by literals of the code].
#[repr(u8)]
pub enum FormProfile {
    WashingMachine = 0x00, KazooieWadingBoots, Snowball, KazooieFlying, Swimming, Diving, Pair,
    PairFlying, PairTalonTrot, PairWadingBoots, BanjoSackPack, Bee, PairClimbing, PairWonderwing,
    Stony, Banjo, Kazooie, Mumbo, MumboSwimming, GoldenGoliath, Detonator, Van, Submarine,
    ClockworkKazooie, TRexSmall, TRexLarge, KazooieSwapping, KazooieSwimming, Carrying,
    FirstPerson, BeeFlying, BanjoShackPack, BanjoSnoozePack, BanjoSwappingInWater, KazooieGliding,
    PairLedgeHang, // = 0x23
}
impl FormProfile { pub const COUNT: usize = 0x24; }

pub struct StateAnimation { pub state: i16, pub animation: i16, pub duration: f32 }        // T2, 8 bytes
pub enum AnimationTable { Bubbled, Walk, Transform, Look, Bitten, TransformEnd, Fired,
                          RestLocked, RestWaiting, RestListening }                         // T3
pub struct HurtStates { pub hurt: i16, pub death: [i16; 2] }                               // T4
pub struct FallDieProfile { pub state: i16, pub animation: i16, pub values: [f32; 3] }     // T5
pub struct JumpProfile { pub animation: i16, pub values: [f32; 2] }                        // T6 (+0x02 unread)
pub struct AnimationPair { pub animations: [i16; 2], pub durations: [f32; 2] }             // T6
pub struct StepSound { pub sound: i16, pub volume: i16, pub pitch: f32 }                   // T7
pub struct StepSoundList { pub set: usize, pub count: i32, pub pitch_offset: f32 }         // T7 [O14]
pub struct StepSoundChoice { pub sound: i16, pub pitch: f32, pub volume: i16, pub in_range: bool }
pub enum StepSoundTable { Primary, Alternate }                                             // T8
pub enum SpeedAnimation { PairWalk, FirstPerson }                                          // T9 [R-4.3]
pub struct FormData { /* T10: one `[Row; FormProfile::COUNT]` per table of §3,
                         `step_sound_sets: Vec<Vec<StepSound>>`, `drone_mode_takes_hits: [u8; 16]` */ }
```

- **T1.** The names are read from the classifier's branches; the trait
  and class constants that decide them are `machine.md` §4's. (P):
  `KazooieSwapping`, `BanjoSwappingInWater` (the party's mode 3, which
  group 1 names; Q-4c3-7). The enum's order is the table's row order; the
  adapter maps the integer the original returns.
- **T3** maps to the entry points `_0`, `_1`, `_2`, `_3`, `_4`, `_5`,
  `_7`, `_9`, `_10`, `_11` in the enum's order; `RestLocked`,
  `RestWaiting`, `RestListening` are the tables whose state the answers
  to the control locks' interrupts take (`answers.md` C13).
- **T7 [O14].** A row points to one of eight lists; several rows share a
  list. `set` is the list's index in `step_sound_sets` (the loader numbers
  the lists in the order of their addresses). `count` is kept as stored:
  the original compares the index with the row's count, never with the
  list's length, and the two are separate data.
- **Stored state ids stay `i16`** in the tables (the bytes of the ROM);
  the look-ups return `PlayerStateId(i32::from(…))`.
- The fields' types that are ids of another module (an animation: 4a
  group 1's `AnimationIndex`; a sound) are `i16` here, as stored; the
  caller converts where it has the typed id \[one representation in the
  table, a conversion at the use\].

Catalogue: `FormProfile` (origin: the result of `func_80800000_badata`),
`FormData` (the tables of §3), `StateAnimation` (`BaData_1`),
`HurtStates` (`BaData_2`), `FallDieProfile` (`BaData_3`), `AnimationPair`
and `JumpProfile` (`BaData_4`), `StepSoundList` (`BaData_5`), `StepSound`
(`BaData_1` in the lists).

## 5. Functions (ids F…)

`W: FormBounds` (= `PlayersState + LifecycleWorld`) and the head
`fn name<W: FormBounds>(world: &mut W, player: PlayerSlot` unless shown.
All fixed.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80800000_badata` | `form_profile(…) -> FormProfile` | ported | C1 |
| F2 | `func_80800388_badata` | `arrival_form_profile<W: PlayersState>(world: &W, player: PlayerSlot) -> FormProfile` | ported (level 3) | C2 |
| F3 | `func_808006AC_badata`; `_badata_entrypoint_0`, `_1`, `_2`, `_3`, `_4`, `_5`, `_7`, `_9`, `_10`, `_11`; `_21`, `_23`, `_29`, `_31`, `_32` | `state_animation(…, table: AnimationTable) -> StateAnimation`, over `FormData::state_animation(&self, table: AnimationTable, profile: FormProfile) -> StateAnimation` | merged: sixteen originals read a row of one of ten tables (ten its animation and duration, five its state, one is their helper) | C3, C4 |
| F4 | `_badata_entrypoint_6`, `_22` | `fall_die_profile(…) -> FallDieProfile` | merged (one row) | C5 |
| F5 | `_badata_entrypoint_8` | `jump_profile(…) -> JumpProfile` | ported | C6 |
| F6 | `_badata_entrypoint_12`, `_13` | `slide_animations(…) -> AnimationPair` | merged (one row: `_13` reads the first pair, `_12` the second) | C6 |
| F7, F8 | `_badata_entrypoint_14`; `_15` | `walks_on_ground(…) -> u8`; `turns_in_rest(…) -> u8` (P) | ported | C7 |
| F9 | `_badata_entrypoint_16` | `death_track() -> i32` | ported | C17 |
| F10 | `func_80800AA4_badata`; `_badata_entrypoint_17`, `_19` | `step_sound(…, table: StepSoundTable, index: i32) -> StepSoundChoice` | merged (two tables, one helper) | C8 |
| F11 | `_badata_entrypoint_18` | `step_pitch_offset(…) -> f32` | ported | C8 |
| F12 | `_badata_entrypoint_20` | `death_state<W: FormBounds + EngineWorld>(…) -> PlayerStateId` | ported | C9 |
| F13 | `_badata_entrypoint_26` | `hurt_state(…) -> PlayerStateId` | ported | C10 |
| F14 to F16 | `_badata_entrypoint_24`; `_25`; `_34` | `falling_state`; `jumping_state`; `resting_state(…) -> PlayerStateId` | ported | C11 |
| F17 | `_badata_entrypoint_27` | `knocked_state(…) -> PlayerStateId` | ported | C12 |
| F18 | `_badata_entrypoint_35` | `arrival_resting_state<W: PlayersState>(world: &W, player: PlayerSlot) -> PlayerStateId` | ported (level 3) | C13 |
| F19 | `_badata_entrypoint_28` | `speed_animation(…) -> Option<SpeedAnimation>` | ported | C14 |
| F20 | `_badata_entrypoint_30` | `locked_rest_state(lock: ControlLock) -> PlayerStateId` | ported (the player is not read) | C15 |
| F21 | `_badata_entrypoint_33` | `riding_state<W: PlayersState>(world: &W) -> PlayerStateId` | ported (level 3; the player is not read) | C16 |

40 originals: 21 Rust items; 19 merged into F3, F4, F6 and F10 (each
original stays an entry of the specification with the table or the field
it reads). 4c §5.2.1's `StateMachineWorld::death_state` and `hurt_state`
are F12 and F13; a caller of another module reaches the rest by R-up
(Q-4c3-1), each with the function's name.

Results: every look-up returns its values [O6]. F3's callers take the
field they need (`.state`, or `.animation` and `.duration`). F10 returns
the choice with `in_range` in it: the original writes the three values
also when it answers "out of range", and its two callers use them.

## 6. The cut

One file, `state_machine/form_data.rs`: the types; F1 and F2; the
look-ups in the order of §5. `func_80800000_badata` has 120 lines, most of
them the `switch`; it is cut by branch (private, each
`fn(world: &mut W, player: PlayerSlot) -> FormProfile` with the bound
`FormBounds`):

- `form_profile`: reads the current state and the transformation, and
  `match`es the transformation; the eleven transformations with one
  profile are one arm each;
- `bee_profile`, `mumbo_profile` (two profiles each) stay inline arms
  (one test);
- `banjo_profile` (seven tests), `kazooie_profile` (five),
  `pair_profile` (nine): one function each;
- `swimming_profile(world, player) -> FormProfile`: "the medium class 2
  dives, any other swims", used by `banjo_profile` and `pair_profile`.

`arrival_form_profile` (128 lines) is cut the same way:
`arrival_banjo_profile`, `arrival_kazooie_profile`,
`arrival_pair_profile`, and `at_surface(player: &Player<W>, depth: f32)
-> bool` for the two height tests (the literal differs; the comparison is
the same). The eleven one-profile arms are **one** shared private
function `plain_profile(transformation) -> Option<FormProfile>` that both
classifiers ask first (the arms are equal in both; O7: no call and no
store in them).

## 7. Idioms

- The transformation is `TransformationId` with a `match` on its
  constants and `_ =>` for the pair's branch: the original's `default:`
  falls into the pair's case, so "any other id is treated as the pair" is
  the arm's doc [O2].
- C1's chains are `if … else if` in the original's order; do not reorder
  tests "by cost": two of them are up-calls, and the log is compared.
- A row is read as `data.table[profile as usize]`; no `get` with a
  fallback (the enum cannot leave the table).
- C8: `index >= count` compares signed; a negative index is "in range" in
  the original and reads before the list: the port panics (Q-4c3-6).
- C12: call `form_profile` twice and say why in a comment.
- C16: the four actor ids are constants of the kinds' catalogue where it
  has them, else private named constants of this file (P): the porter
  greps `mapping/` and the crates for the four values.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the profile index 0 to 0x23 | **profile** (`FormProfile`; 4c N22) |
| `BaData_1::unk0`, `unk2`, `unk4` | `state`, `animation`, `duration` |
| `BaData_5::unk0`, `count`, `unk8` | `set`, `count`, `pitch_offset` |
| `D_80801448` / `D_808014D8` / `D_80801520` / `D_80801490` | the **knocked** / **falling** / **jumping** / **resting** state of a profile |
| `D_80801568` | the **hurt** state and the two **death** states |
| `_badata_entrypoint_28`'s result | the **speed animation**: who chooses the animation from the speed |
| `func_80800388_badata` | the **arrival** profile (by the handover's arrival) |

## 9. For the specification and the adapter

- State: the roster with one player (the common block, the state block,
  the state timers, the water state, the position, the collision block);
  the party's mode, the handover's arrival and `word_7c`; the state table
  (three rows: the current state's class and traits are inputs); the
  tables of `ba/data` as they are in the build (the adapter builds
  `FormData` from the original's memory, the step-sound lists by their
  addresses).
- C1: stubs `func_800F40EC` and `func_800F3ED0` (integers; the domain of
  the row); everything else under `allow`. Each look-up's specification
  reuses C1's inputs; the result is compared as the returned value or the
  out-parameters' words (the adapter writes the fields of the returned
  struct to the pointers the entry point got, I16 as plain outputs).
- C14: `D_80801688`'s three entries are callback fields; the adapter
  maps the callback's name to the enum's variant.
- C2: the two height bounds; C9: the seed is state, the draw on the
  bound; C8: the specials of the row.
- O2: transformations beyond the named ones (0, 3, 4, 5, 0x14) take the
  pair's branch.
- Unit tests: `plain_profile` for every transformation; the merged
  look-ups against a hand-built `FormData` (each table, each field).

## 10. Considered and rejected

- **Thirty-six functions, one per entry point:** sixteen read a row of
  one of ten tables through the original's own helper; the table is a
  parameter (PORTING_GUIDE §6.7, thin wrappers).
- **`FormProfile(u8)`:** the classifiers return literals, and the tables
  have exactly 36 rows [O2].
- **The tables as `const` arrays or `match` arms** (the mapping's note):
  initialised data (R-1.10).
- **A function pointer for the speed animation:** two functions of
  another module, a closed set (R-4.3); `helpers` calls them through
  `PlayerStatesWorld`.
- **The look-ups as methods of `FormData` taking the player** (4c §6.3's
  level 2): the classifier needs the world (Q-4c3-1).
- **`Option<PlayerStateId>` for a table entry that is no state:** the
  value passes through to `set_state` as the original passes it; whether
  a caller can reach such a row is not shown.

## 11. Open questions

`machine.md` §11: Q-4c3-1 (the level), Q-4c3-6 (domains), Q-4c3-7 (the
(P) names), Q-4c3-8 (the two traits), Q-4c3-11 (the loader; the hook
table as code).

## 12. Checks

- [x] All 40 functions read in full; each once in §5.
- [x] Stop points: none (two float subtractions and comparisons, one
      addition). Wraps: none. Random: C9.
- [x] Thresholds: C2 (two heights), C8 (the count), C9 (one half).
- [x] Pointers into tables: the step-sound lists [O14]; rows by
      `FormProfile`.
- [x] Closed sets: O2 (`FormProfile`, `AnimationTable`, `StepSoundTable`,
      `SpeedAnimation`; the transformation's `default:`).
- [x] No `&mut` output. The two functions over 80 lines have their
      helpers (§6).
- [x] No value of initialised data in the plan (the profile numbers and
      state ids named are literals of the code).
- [x] Grep: `FormProfile`, `FormData`, `StepSound` in the crates and
      `types.toml` (none; `FormData` is 4c's field).
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`).
- [ ] Not checked: the tables' layouts against the assembly (taken from
      `ba/data.h`); which rows of C12's table a caller can reach; the names of the three floats of T5 and the two of
      `JumpProfile` (4d's modes read them).
