# Plan: `bt_game_core::subsystems::minigame` (from `core2/1EAB8B0.c`, part of `core2/1E837B0.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6). Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used. `tournament::start_next_round` (F-M23) has a caller after all: the game select (6-2) hands it to the timed-call queue (Q-62-4). It is `pub` and of the timed-call hook's type; if the type does not fit, 6-2 wraps it.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** the nine plans are aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`; §4 there lists each change old → new). For the group as a whole: (1) **the sub game and the scoreboard are libraries the users call directly** (the users' state holds `SubGame` and `Scoreboard`; Klungo, Weldar's head and the cable car plan direct calls, D-W5-29, -66, -74): their free functions are bounded by the narrow `SubGameServices` and `ScoreboardServices` (U2, U3), which a user's own services trait takes as a supertrait; `MinigameWorld` keeps no `sub_game_*`, `scoreboard_*` or `rank_scores` method. (2) **`MinigameWorld` exists on main** (`actors::framework::world::MinigameWorld`, the core's up-calls `resume_quiz`, `jiggy_challenge_hook`, `pot_o_gold_lamp_touched`): U1 moves it to `subsystems::minigame` and re-exports it from `framework::world` (as `CollectiblesWorld`), and adds its methods there; `mole_training_option_event` is main's `OptionMenuServices` method (4d L4), not this trait's. (3) The bundles of wave-4 traits are read as narrow services traits (`MinigameServices`, `RoundServices`, `SubGameServices`, `ScoreboardServices`, and one per kind family of U4 to U9). (4) The callees' main items are listed in each plan's "Main's names (plan check 5c-6)" paragraph. The check's questions Q-PC6-1 to Q-PC6-9 are in §11, answered provisionally (D-W5-83 to D-W5-86).

> **PROGRESS NOTE of group 5c-6 (keep current; a resumed run starts here)**
>
> - **State (2026-11-16):** all nine plans are written; the declarations of
>   all nine compile in `workers/p5/g5c6` (`cargo check` clean). The run went
>   to the end of the group's scope.
> - **Answers applied (2026-11-18):** P2-162 (`view_is_bound(player)`),
>   P2-165 (4d L1's pod names, `demand.rs`'s `pod`), P1-15 with P2-109 and
>   P3-16 (4d L4's option menu: `OptionMenuAt`, L4's names, `Host`'s
>   `option_menu()`), P2-166 (`MinigameWorld::mole_training_option_event`,
>   `Embeds<SubGame>`), P2-164 (names kept), P2-163 and P2-167 (the shared
>   stand-ins), P1-01 (the §9 notes of `sub_game.md`, `tournament.md`,
>   `tower_of_tragedy_host.md`: I23's per-call values). Open: none of the
>   catalog's. `cargo check` clean (`workers/p5/g5c6`).
> - **Answers applied (2026-12-12; wave-5 catalog `QUESTIONS_W5.md`,
>   the Part 2/4 entries that name 5c-6's plans):** P1-05 (F-M30 to F-M35
>   here: `MinigameWorld::set_tournament_ascending` and the shell helpers
>   of 5c-9 and 5c-10; `scoreboard.md` F-B23 `set_card_layer`), P1-24
>   (C18's `is_spawned`), P4-01 (`sub_game.md`'s `enable_timer`), P4-06
>   (`tower_of_tragedy_show.md`'s 0x2F as `DIALOG_STEP`). Open: none.
> - **Answers applied (2026-12-13, round 2; wave-4 catalog
>   `QUESTIONS_W4_W5.md` §E of 2026-11-16):** Q-5c6-1 to Q-5c6-12, each
>   with its `Answered` line in §11; the views of Q-5c6-7 name their
>   accessors (`tournament.md`, `tower_of_tragedy_parts.md`,
>   `tower_of_tragedy_show.md`); Q-5c6-12 resolved to (a). Open: none.
> - **Plan check 5c-6 (2026-12-22, against main `29b3c97`):** tool fixes
>   (full original names in the contract tables; the headings of U7 and
>   U8 name the module path), alignment to main (the note above; each
>   plan's "Main's names (plan check 5c-6)"), missing items and the
>   check's questions Q-PC6-1 to Q-PC6-9 (answered provisionally,
>   D-W5-83 to -86, in §11 here) in
>   `claude-workspace/wave5/coord/plancheck/PC_5c-6.md` (§5, §6); the
>   library API the other groups call is that record's §8. The porting
>   order below holds; U2 (the sub game) is the one 5a-4's cable car, 5b-5's
>   Klungo and 5b-7's Weldar head wait for.
> - **Cut into units** (222 functions, 6,099 lines by `groups.py`; one plan
>   per unit in this directory):
>
>   | Unit | Plan | Modules | TUs | Functions | Lines of C |
>   |---|---|---|---|---:|---:|
>   | U1 | `minigame.md` | `subsystems::minigame` (records, the tournament's state, the service trait, the round's result) | `core2/1EAB8B0.c`, `core2/1E837B0.c` (part 2) | 28 | 240 |
>   | U2 | `sub_game.md` | `subsystems::minigame::sub_game` | `su/bgame.c` | 16 | 330 |
>   | U3 | `scoreboard.md` | `subsystems::minigame::scoreboard` | `su/multiscore.c` | 23 | 634 |
>   | U4 | `score_popup.md` | `subsystems::minigame::score_popup` | `ch/scorepoints.c` | 6 | 150 |
>   | U5 | `tournament.md` | `subsystems::minigame::tournament` (the board) | `ch/gameselect.c` (entry point 6's part) | 12 | 320 |
>   | U6 | `tower_of_tragedy.md` | `tower_of_tragedy` (the quiz's state) | `su/quiz.c` | 33 | 527 |
>   | U7 | `tower_of_tragedy_host.md` | `tower_of_tragedy` (the host's parts: rows, answer menu, questions, camera, clock, scores) | `ch/quiz.c` (52 functions) | 52 | 1,050 |
>   | U8 | `tower_of_tragedy_show.md` | `tower_of_tragedy` (the host kind: the show's state machine, the answer menu's events) | `ch/quiz.c` (15 functions) | 15 | 1,420 |
>   | U9 | `tower_of_tragedy_parts.md` | `tower_of_tragedy::{contestant, podium, drop, light, exit_door, remote_display}` | `ch/quiz.c` (23 functions), `ch/quizexitdoor.c`, `ch/quizremotectrl.c` | 37 | 1,430 |
>
>   Porting order: U1, then U2 and U3 (they need U1's state), U4, U5 (needs
>   U1, U3's sort), U6, U7, U9, U8 (the show calls the parts' three public
>   functions).
> - **Read in full (C):** every function of the group: `core2/1E837B0.c`,
>   `core2/1EAB8B0.c`, `su/bgame.c`, `su/multiscore.c`, `ch/scorepoints.c`,
>   `ch/gameselect.c` lines 3672 to 3988 with its six callees in the game
>   select's part, `su/quiz.c`, `ch/quiz.c` (3,592 lines), `ch/quizexitdoor.c`,
>   `ch/quizremotectrl.c`. Callers outside the group: every call line of the
>   sub game's, the scoreboard's, the records', the tournament's and the
>   popup's entry points (`scripts/callers.py`), and the four result
>   functions of N-14 in full.
> - **Read in full (documents):** the two group briefs, the planner brief,
>   5-0's interface plan, stage F's record, `QUESTIONS_W4_W5.md`,
>   VERIFICATION §3 and §4, PORTING_GUIDE §3 and §6.1 to §6.8, §7, §8,
>   REVIEW_CRITERIA §4 and §5, ARCHITECTURE §2's crate table, §4.12, §4.14,
>   §4.18, §4.19 and the decision log. **In part:** 4d's interface plan
>   (§4.4, §5.1's R-object, §5.2 for the camera, cutscene, dialog and ui
>   traits), 4a's interface plan (§4.1's actor table, §4.2's bit table),
>   5a-1's scratch stand-ins. **By grep only:** the other rows of 4a to 4d
>   and the 4a group plans (the row of each callee: `scripts/callees.py`,
>   `scripts/rows.sh`), RULES (the cited ids), PORTING_GUIDE §6.9 (not read:
>   no function of the group writes a display list itself), `types.toml`
>   (grepped for the group's concepts: nothing there).
> - **Scripts in `workers/p5/g5c6/scripts/`:** `mymap.py` (the group's
>   mapping entries), `callers.py <regex>` (call lines), `callees.py`
>   (callees by module with the plan row that names each; output in
>   `out/callees.txt`), `ported.py <original…>` (the ported item of an
>   alias), `rows.sh`, `check.sh` (`cargo check`).

## 1. Summary

The part of the minigames that lies in the game core and has no camera or
picture: the **records** (a table of 23 best scores and times, a second
table for the replay mode), the **tournament's state** (which games are
selected, the round, the players' scores and points), the **round's
result** that four single-player controllers decide with the same code,
and the module's state, state trait and service trait.

The shape: one state struct `Minigames` behind `MinigameState` (4b's
pattern); the records' and the tournament's functions are free functions
over `W: MinigameBounds` or methods of `Tournament` where they touch only
it; `MinigameWorld` is the service trait the content calls for the
module's global state (records, tournament, the popup). The sub game's
and the scoreboard's blocks are plain structs the controllers own (U2,
U3), and their functions are called directly (plan check 5c-6).

**What the group's units share** (declared once, used by the others):

- U1: `Minigames`, `MinigameState`, `MinigameWorld` (main's trait, moved
  here and extended: the core methods the content calls for the global
  state; not U2's and U3's, plan check 5c-6), `MinigameServices`,
  `RoundServices`, `RecordId`, `RecordOrder`,
  `RecordResult`, `Tournament`, `RoundRules`, `RoundOutcome`, `RoundLine`,
  `ResultDialog` (D-W5-98).
- U2: `SubGame`, `SubGameStep`, `SubGameOptions`. U3: `Scoreboard`,
  `ScoreCard`, `CardKind`, `Ranking`, `Scored`, `ScoreOrder` (U5 sorts
  with it).
- U6: `Contestant`, `QuizPhase`, `Round`, `Resume`, `Voice`, `Quiz`,
  `QuizData`, `TowerOfTragedy`, `QuizWorld`, the kinds' actor ids. U7:
  `Host`, `HostLocal`, `QuizCamera`, `HostWorld`, the contestants' rows.
  U8: `ShowState`, the quiz's `Message` constants. U9: `PartsData`,
  `LightRow`.
- The demand on the earlier plans and on `bt_game` (R-up), one method
  per original callee with a provisional name, is collected in
  `workers/p5/g5c6/src/demand.rs`; each plan's §5 lists its part. The
  scratch crate's `…Plus` traits stand for "added to the trait of that
  name"; `LowerWorld`, `DialogUiWorld` and `CoreWorldPlus` there fold
  several real traits (`EngineWorld`, `GfxWorld`, `SpriteWorld`,
  `LightingWorld`, `ViewWorld`, `MusicWorld`; `DialogWorld`, `UiWorld`;
  `TimerWorld`, `PhysicsWorld`, `TransitWorld`, `SceneWorld`,
  `DeferredWorld`): the bundles in the plans name the real ones.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800D1FC0` (C3, C4) | – | `func_800D395C` | none | the id less 0x80 indexes without a test | none | ids 0x80 to 0x96 (every caller passes a literal in it, or 0x8E/0x91 plus a round of 0 to 2) | the address from `RecordSlot` (table, index × 2) | – |
| C2 | `func_800D2014` (`gc/game.c`) | w `D_8012B260` | – | none | – | none | – | – | – |
| C3 | `func_800D2054` (31 calls in 16 TUs, 5-0) | r/w one record | C1's; if the result is 1: `func_800D395C` again, then `func_800DA544(0xD54)` when it answers yes; the store comes after | none | the value is stored as its low 16 bits | the two differences wrap (`wrapping_sub`); the store truncates | order 0 or 1 (all literals); other orders read an uninitialised local: Q-5c6-3 | – | the order of the store and the flag (no stop between) |
| C4 | `func_800D211C` (40 calls) [D: K&R, the id comes in the register] | r one record | C1's | none | – | none | as C1 | – | – |
| C5 | `func_800D2140`, `func_800D2148`, `func_800D2188` (the save, 4d) | r/w `D_8012B260` | `rare_memcpy` (replaced: D-20) | none | a saved size of 0x30 bytes or more loads 23 records | the count is the size shifted right by one | sizes 0 to 0x40 | the buffer as an input and an output array | – |
| C6 | `func_800D21B0` (the snapshot of `co/sectionstor`, 4b) | – | – | none | – | none | – | the pointer as a reference to the state block `D_8012B290`, the size 0x2E | – |
| C7 | `func_800A9F60` (C10, C11) [D: declared with one parameter; the value is the caller's second argument left in the register] | – | `func_800DA3B8(entry + 0xD1B, value)` | none | – | the flag's number is a sum (`wrapping_add`) | entries 0x40 to 0x4D; value 0 or 1 | – | – |
| C8 | `func_800A9F80` (C9, C13), `func_800AA274` (the game select) [D: `AA274` passes its own argument on in the register] | – | `func_800DA298(entry + 0xD1B)` | none | – | as C7 | as C7 | – | – |
| C9 | `func_800A9FA0` (C14, C15) | – | C8 for 0x40 upward until the n-th yes | none | answers 0x4E when fewer are selected | none | n from -1 to 14 | – | – |
| C10 | `func_800AA054` (the game select) | – | C7 with 1 | none | – | – | as C7 | – | – |
| C11 | `func_800AA074` (the game select, `gc/frontend.c`) | – | C7 with 0, for 0x40 to 0x4D ascending | none | – | – | – | – | – |
| C12 | `func_800AA00C`, `func_800AA0B8`, `func_800AA0C4`, `func_800AA16C`, `func_800AA180`, `func_800AA194`, `func_800AA200`, `func_800AA20C`, `func_800AA220` | r/w `D_80127780` | – | none | `AA200` and `AA20C` store their argument's low bits; `AA0B8` and `AA194` answer the byte as it is; the player indexes without a test | `AA220` adds in 16 bits (`wrapping_add` on `i16`) | player 0 to 3 (Q-5c6-8); values any | the block's bytes one to one | – |
| C13 | `func_800AA0D0` (the board, the game select, C16) | – | C8 for 0x40 to 0x4D ascending, all fourteen | none | – | none | – | – | – |
| C14 | `func_800AA120` (the game select) | r round | C9 with the round plus one | none | – | the sum is 32-bit | – | – | – |
| C15 | `func_800AA148` (the board, C17) | r round | C9 with the round | none | – | – | – | – | – |
| C16 | `func_800AA240` (the board, the game select) | r round | C13 | none | – | none | – | – | – |
| C17 | `func_800AA1A0` (no caller found in the decompiled C) | w started, round, order, round scores | C15, then `_gcfrontend_entrypoint_7(entry, 1)` | none | – | the round wraps as `i16` | – | – | – |
| C18 | `finish_round` (no original of its own: the bodies of `func_80800A7C_chballoonburst`, `func_808007A4_chhoopswoop`, `func_80800C38_chmonsterinterior`, `func_80800B80_chfactorytwinklies` after the score is read) | – | `is_spawned(jiggy)` (`func_800D0A9C`; 5a-5's name, P1-24), `func_800D395C`, C3 (order 0), `func_800FDC28(0)`, `func_800FC6B0` (one of two tracks), and only when neither the jiggy nor a record: `func_800D395C` once more | none | – | none | scores any | the users' specifications compare it (run under `allow`) | – |

No exception to O6 or O7. The stores of C3 and C17 have no stop point
behind or before them.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| `D_8012B260` (23 × `s16`) | game state, saved | `Minigames::records` |
| `D_8012B290` (0x2E bytes, used while `func_800D395C` says yes) | game state | `Minigames::replay_records` |
| `D_80127780` (0x14 bytes) | game state | `Minigames::tournament` |
| `D_80800970_susubgame`, `D_808014B0_sumultiscore` | initialised data of the two leaves | `Minigames::data` (U2's `SubGameData`, U3's `ScoreboardData`), loaded by `bt_game`'s loader |
| the game flags 0xD5B to 0xD68 (0xD1B plus the entry) | state of `subsystems::progress` | reached through `ProgressWorld`; the base is the constant `tournament::SELECTION_FLAG_BASE` (a literal of the code) |

`D_8011A480`, `D_8011A498`, `D_80127770` and the TU's first three
functions are `bt_assets::cache`'s part of `core2/1E837B0.c`, not this
unit's.

## 4. Types (ids T-M…)

Declared and compiled in `workers/p5/g5c6/src/minigame.rs`; that file is
the declaration of record (docs and derives as there). In brief:

```rust
pub struct RecordId(pub i32);            // T-M1 (5-0 T14) [O2]; RecordId::FIRST = 0x80; index()
pub struct RecordOrder(pub i32);         // T-M2 (5-0 T15) [O2]; HIGHER_IS_BETTER = 0, LOWER_IS_BETTER = 1
#[repr(i32)] pub enum RecordResult { Worse = -1, Equal = 0, Beaten = 1 }   // T-M3 [O2]
pub const RECORD_COUNT: usize = 23;
pub struct Records(pub [i16; RECORD_COUNT]);                // T-M4; 0 is "no record yet"
pub struct RecordSlot { pub replay: bool, pub index: i32 }  // T-M5 [O14]
pub const TOURNAMENT_PLAYERS: usize = 4;
pub struct Tournament {                  // T-M6 (5-0 T18), 0x14 bytes
    pub round: i16,                      // +0x00; -1 before the first round
    pub ascending: u8,                   // +0x02 [O1: the setter stores its argument; a getter answers the byte]
    pub started: u8,                     // +0x03 [O1: a getter answers the byte]
    pub points: [i16; 4],                // +0x04
    pub round_scores: [i16; 4],          // +0x0C
}
pub struct MinigameData { pub sub_game: SubGameData, pub scoreboard: ScoreboardData }   // T-M7
pub struct Minigames { pub records: Records, pub replay_records: Records,
                       pub tournament: Tournament, pub data: MinigameData }             // T-M8 (5-0 T19) [O11]
pub trait MinigameState { fn minigames(&self) -> &Minigames; fn minigames_mut(&mut self) -> &mut Minigames; }
pub enum RoundLine { Jiggy, Record, EqualsRecord, BelowRecord, TargetMissed, Replay }   // T-M9 (5-0 T20)
pub struct RoundOutcome { pub earns_jiggy: bool, pub is_record: bool, pub line: RoundLine } // T-M10
pub struct RoundRules { pub jiggy: CollectibleRef, pub record: RecordId, pub target: i32 }  // T-M11
pub struct ResultDialog { pub dialog: DialogId, pub options: i32 }                      // T-M13 (D-W5-98); derives Clone, Copy, Default (D-W5-99)
pub trait MinigameWorld { /* §5 */ }                                                    // T-M12 (5-0 T19)
```

- `Tournament::ascending` and `started` stay bytes with the predicates
  `lower_score_wins()` and `is_started()` [O1]; `round` keeps the
  original's -1 (the two "entry of the round" functions pass it on to the
  search as a number, so it is no `Option`).
- An entry of the tournament is a `ReplayEntry` (the session's number of a
  replay entry, 0x40 to 0x4D here): **main's
  `bt_game_core::session::ReplayEntry(pub i32)`** (plan check 5c-6; the
  plan's stand-in is not declared).
  `FIRST_TOURNAMENT_ENTRY` and `END_TOURNAMENT_ENTRY` are this module's.
- `RoundLine`'s variants are this plan's (5-0's stand-in guessed three of
  them otherwise; the type's name and users are 5-0's).
- `ResultDialog` (**D-W5-98**, 2026-12-22; Q-PC10-1): the dialog a round's
  result says and its options, the answer of the kinds' `round_result`
  (5c-9's T-H1, moved here). Users: Chompa's belly and Twinkly packing
  (5c-10), `balloon_burst` and `hoop_hurry` (5c-9), which import it. If a
  user lands before U1, that user adds it (D-W5-78).
- Catalogue entries (`types.toml`, fragment): `Records` (origin
  `D_8012B260`), `Tournament` (origin and alias `Struct_80127780`), `RecordId`,
  `RecordOrder`, `RecordResult`, `RecordSlot`, `Minigames`, `RoundRules`,
  `RoundOutcome`, `RoundLine`, `ResultDialog` (no origin: N-14's four functions).

## 5. Functions (ids F-M…)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-M1 | `func_800D1FC0` | `records::slot<W: MinigameBounds>(world, record: RecordId) -> RecordSlot` | ported | C1 | fixed |
| F-M2 | `func_800D2014` | `records::reset(records: &mut Records)` | ported | C2 | fixed |
| F-M3 | `func_800D2054` | `records::submit<W>(world, order: RecordOrder, record: RecordId, value: i32) -> RecordResult` | ported | C3 | fixed |
| F-M4 | `func_800D211C` | `records::get<W>(world, record: RecordId) -> i16` | ported | C4 | fixed |
| F-M5 | `func_800D2140` | `records::SAVE_SIZE: usize` (a constant with the alias) | ported | C5 | fixed |
| F-M6 | `func_800D2148` | `records::load(records: &mut Records, saved: &[u8])` | ported | C5 | fixed |
| F-M7 | `func_800D2188` | `records::save(records: &Records) -> [u8; SAVE_SIZE]` | ported [O6] | C5 | fixed |
| F-M8 | `func_800D21B0` | `records::replay_table(minigames: &mut Minigames) -> &mut Records`, with `Records::bytes_mut(&mut self) -> &mut [u8]` for the save's provider (Q-PC6-9, D-W5-84) | ported [O6: the two out-parameters are the table and its constant size] | C6 | fixed |
| F-M9 | `func_800A9F60` | `tournament::set_selected<W>(world, entry: ReplayEntry, selected: bool)` | ported | C7 | fixed |
| F-M10 | `func_800A9F80`, `func_800AA274` | `tournament::is_selected<W>(world, entry) -> bool` | merged (the second is a call of the first) | C8 | fixed |
| F-M11 | `func_800A9FA0` | `tournament::nth_selected<W>(world, n: i32) -> ReplayEntry` | ported | C9 | fixed |
| F-M12 | `func_800AA00C` | `Tournament::reset(&mut self)` | ported | C12 | fixed |
| F-M13 | `func_800AA054` | `tournament::select<W>(world, entry)` | ported | C10 | fixed |
| F-M14 | `func_800AA074` | `tournament::clear_selection<W>(world)` | ported | C11 | fixed |
| F-M15 | `func_800AA0B8` | `Tournament::started(&self) -> u8` (with `is_started`) | ported | C12 | fixed |
| F-M16 | `func_800AA0C4` | `Tournament::round(&self) -> i32` | ported | C12 | fixed |
| F-M17 | `func_800AA0D0` | `tournament::selected_count<W>(world) -> i32` | ported | C13 | fixed |
| F-M18 | `func_800AA120` | `tournament::next_entry<W>(world) -> ReplayEntry` | ported | C14 | fixed |
| F-M19 | `func_800AA148` | `tournament::current_entry<W>(world) -> ReplayEntry` | ported | C15 | fixed |
| F-M20 | `func_800AA16C` | `Tournament::points(&self, player: i32) -> i32` | ported | C12 | fixed |
| F-M21 | `func_800AA180` | `Tournament::round_score(&self, player: i32) -> i32` | ported | C12 | fixed |
| F-M22 | `func_800AA194` | `Tournament::ascending(&self) -> i32` (with `lower_score_wins`) | ported | C12 | fixed |
| F-M23 | `func_800AA1A0` | `tournament::start_next_round<W>(world)` | ported; no caller in the game (`dd255b2`) | C17 | fixed |
| F-M24 | `func_800AA200` | `Tournament::set_ascending(&mut self, value: u32)` | ported | C12 | fixed |
| F-M25 | `func_800AA20C` | `Tournament::set_round_score(&mut self, player: i32, score: i32)` | ported | C12 | fixed |
| F-M26 | `func_800AA220` | `Tournament::add_points(&mut self, player: i32, points: i32)` | ported | C12 | fixed |
| F-M27 | `func_800AA240` | `tournament::in_last_round<W>(world) -> bool` | ported | C16 | fixed |
| F-M28 | – | `tournament::selection_flag(entry: ReplayEntry) -> GameFlag` | helper of C7 and C8 | – | preferred |
| F-M29 | – (N-14) | `finish_round<W: RoundBounds>(world, rules: &RoundRules, score: i32) -> RoundOutcome`, `RoundLine::dialog_options(self) -> i32` | helper for 5c-9 and 5c-10 | C18 | fixed (the name and the result; Q-5c6-5 for how it is reached) |
| F-M30 | `func_800AA200` (as F-M24) | `MinigameWorld::set_tournament_ascending(&mut self, value: u32)`: F-M24 on the service trait, for the kickball Colosseum's match end (5c-7 C26) | trait method (P1-05) | C12 | fixed |
| F-M31 | `func_80800704_chballoonburst`, `func_80800C9C_chhoopswoop` | `demonstration_step<W>(world, actor, dialog: i32, answer: i32)` (5c-9's F-H1; contract in `5c-9/balloon_burst.md` §0.5) | merged, helper of the shell (P1-05) | 5c-9 C8 | fixed |
| F-M32 | `func_808008F0_chballoonburst`, `func_80800620_chhoopswoop`, `func_8080060C_chmonsterinterior` | `end_round_on_remove<W>(world, actor, game: &mut SubGame)` (5c-9's F-H2, three aliases; the timer call is `enable_timer(slot, false)`, P4-01) | merged, helper of the shell (P1-05) | 5c-9 C9 | fixed |
| F-M33 | – (the bodies of `func_80801338_chballoonburst`, `func_808015A4_chhoopswoop`, `func_808011BC_chmonsterinterior` up to the winner search) | `rank_multiplayer_round<W>(world, board: &mut Scoreboard, card: CardKind) -> Option<i32>` (5c-9's F-H3) | helper of the shell (P1-05) | 5c-9 §0.5 | fixed |
| F-M34 | `func_80801C1C_chmonsterinterior`, `func_80802020_chfactorytwinklies` | `rise_from_tube<W>(world, actor) -> bool` (5c-10's F-H4; contract in `5c-10/chompas_belly.md` §0.5) | merged, helper of the shell (P1-05) | 5c-10 C29 | fixed |
| F-M35 | `func_80801C78_chmonsterinterior`, `func_8080207C_chfactorytwinklies` | `sink_into_tube<W>(world, actor) -> bool` (5c-10's F-H5) | merged, helper of the shell (P1-05) | 5c-10 C30 | fixed |

28 originals: 27 ported, 1 merged (F-M10). F-M30 to F-M35 (P1-05) add
the shell's shared helpers whose originals are the users' (their rows
and contracts stay in the 5c-9 and 5c-10 plans that read them; the
functions live here, with every alias). **Mapping (Q-PC6-8, D-W5-86):**
U1 retargets the nine originals of F-M31 to F-M35 in the mapping to
`subsystems::minigame`, so `check_mapping` accepts their aliases here
and the tool stops counting them for 5c-9 and 5c-10 (a mapping edit,
for the author). One-line contracts:
`records::submit` stores the value when the record is 0 or the value is
better by the order, sets the flag "a record in the replay" then, and says
which of the three it was; it panics on an order that is neither constant
and on a record outside the table. `nth_selected` answers
`END_TOURNAMENT_ENTRY` when fewer games are selected. `Tournament`'s
methods panic on a player outside 0 to 3. `finish_round`: the jingle is
the winner's when the jiggy is earned or a record is set; `line` is
`Replay` only when neither holds and the replay runs.

**The service trait** (the content's door into the module's global state;
no `doc(alias)`, each method one stub). **Plan check 5c-6:** main already
has `MinigameWorld: Sized` in `actors::framework::world` (the core's
up-calls of 4a/4b: `resume_quiz` = `_suquiz_entrypoint_27`,
`jiggy_challenge_hook`, `pot_o_gold_lamp_touched`; `bt_game` forwards it).
U1 moves the trait to `subsystems/minigame.rs` with those three methods
unchanged and re-exports it from `framework::world`
(`pub use crate::subsystems::minigame::MinigameWorld;`, as
`CollectiblesWorld`), then adds the methods below; it runs
`gen_world_forwarding.py` and its `--check` (rule 18). The sub game's and
the scoreboard's functions are **not** methods here: they act on the
caller's own block and are called directly (U2, U3 §5);
`mole_training_option_event` is main's `OptionMenuServices` method
(`subsystems::ui::option_menu`, 4d L4) and is not declared again.

```rust
pub trait MinigameWorld: Sized {
    // main's three (unchanged): resume_quiz, jiggy_challenge_hook, pot_o_gold_lamp_touched
    fn submit_record(&mut self, order: RecordOrder, record: RecordId, value: i32) -> RecordResult; // func_800D2054
    fn record(&mut self, record: RecordId) -> i16;                                                 // func_800D211C
    fn set_tournament_score(&mut self, player: i32, score: i32);                                   // func_800AA20C
    // the tournament's readers for the board (U5): tournament_round, _selected_count, _current_entry,
    //   _points, _round_score, _ascending, _in_last_round, add_tournament_points
    fn set_tournament_ascending(&mut self, value: u32);                                            // func_800AA200 (F-M30, P1-05)
    fn show_score(&mut self, points: i32, viewer: i32, position: &Vec3, options: i32);             // _chscorepoints_entrypoint_2 (U4)
}
```

The full list with signatures is in `minigame.rs` of the scratch crate.
The session's calls (the game select, the save, the snapshot) reach the
records' and the tournament's other functions directly: `bt_game` lies
above the core. **The save's callers on main (plan check 5c-6):**
`subsystems::progress::save_data::SaveProviders` (`minigames_save_len`,
`minigames_save_read(&[u8])`, `minigames_save_write(&mut [u8])`,
`minigames_global_bytes() -> &mut [u8]`) and
`bt_game::session::game_init`'s `reset_records`: F-M2, F-M5 to F-M8 are
what `bt_game` forwards these to; `Records` keeps a byte view
`Records::bytes_mut(&mut self) -> &mut [u8]` (its 16-bit words in the
save's order), which `minigames_global_bytes` answers (Q-PC6-9, D-W5-84).

**Bundles** (read as narrow services traits, erratum above):
`MinigameServices: MinigameState` (the module's own callees, the form of
main's `collectibles::CollectibleServices`) for `MinigameBounds`
(`SessionWorld` + `ProgressWorld` methods it reaches), and
`RoundServices: MinigameServices` for `RoundBounds` (adds
`CollectiblesWorld::is_spawned`, `MusicWorld::start_track_if_free` and
the theme's phase).

**Demand (R-up).** On main since the plan (plan check 5c-6):
`SessionWorld::in_replay_mode` (`func_800D395C`),
`SessionWorld::start_replay_entry(entry: ReplayEntry, mode: i32)`
(`_gcfrontend_entrypoint_7`), `ProgressWorld::store_progress_flag(flag,
value: i32)` (`func_800DA3B8`), `progress_flag`, `set_progress_flag`
(`func_800DA298`, `func_800DA544`), `MusicWorld::start_track_if_free`
(`func_800FC6B0`), `CollectiblesWorld::is_spawned(CollectibleRef)`
(`func_800D0A9C`), the type `session::ReplayEntry`. Not a method on main:
`func_800FDC28` is `bt_audio::music::theme`'s `set_theme_phase`; it is a
method of `RoundServices` (`set_theme_phase(phase: i32)`, its doc naming
the item).

## 6. The cut

- `subsystems/minigame.rs`: the module's doc, `Minigames`, `MinigameState`,
  `MinigameBounds`, `MinigameWorld`, the re-exports (`RecordId`,
  `Tournament`, `RoundOutcome` at the module's root, where 5-0's table
  places them).
- `minigame/records.rs`: T-M1 to T-M5, F-M1 to F-M8 (a table and what is
  done with it).
- `minigame/tournament.rs`: T-M6, F-M9 to F-M28 (the tournament's block
  and the selection in the progress flags).
- `minigame/round.rs`: T-M9 to T-M11, T-M13, F-M29, and the shell helpers
  F-M31 to F-M35 (P1-05; re-exported at the module's root, where the
  users call them as `minigame::demonstration_step` and so on).
- No function is longer than 30 lines. The loop over the fourteen entries
  occurs three times (C9, C11, C13) with different bodies: no helper; each
  is a `for` over `FIRST_TOURNAMENT_ENTRY.0..END_TOURNAMENT_ENTRY.0`.

## 7. Idioms

- C3's result: the original computes a difference and reduces it to its
  sign; write the `match` on the order that yields the difference, then
  `RecordResult` from the sign (`cmp` against 0), not three nested
  conditions. The first-record case (the record is 0) comes before the
  order is looked at, so an invalid order with an empty record does not
  panic.
- C9: "the n-th entry whose flag is set, counting from 0, or the end":
  the flag of an entry is asked only while the search runs (the stub log
  shows where it stopped); `seen` is compared before it is raised.
- C13 asks all fourteen flags, also after the count is known.
- C18: `is_record` and `earns_jiggy` are computed before the two music
  calls; the replay is asked a second time only on the path that reaches
  the third test (do not reuse the first answer: the stub is called twice).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_8012B260`, `D_8012B290` | `Minigames::records`, `replay_records` |
| `D_80127780`, `Struct_80127780`: `round`, `unk_2`, `unk_3`, `score`, `round_score` | `Tournament`: `round`, `ascending`, `started`, `points`, `round_scores` |
| "mode" of `func_800D2054` | the record's **order** |
| "minigame" 0x40 to 0x4D | an **entry** of the tournament (a replay entry) |
| flag 0xD54 | main's `GameFlag::GLOBAL_FLAGS_CHANGED` (`FLAG5_D54_IF_GLOBALFLAGS_CHANGED`; plan check 5c-6: was the new name `REPLAY_RECORD_SET`) |
| the functions | §5 |

Vocabulary (5-0 N19, N20): a **record**, the **tournament**, a **round**,
its **outcome**; a player's **round score** and **points** (never "score"
for both).

## 9. For the specification and the adapter

- State words: `D_8012B260` (`i16[23]`), `D_8012B290` (`i16[23]`),
  `D_80127780` as a block of the layout above.
- Records: specials for a record 0 (first value), equal, one above, one
  below, for both orders; values beyond 16 bits (the store truncates:
  0x18000 against a record of -0x8000); the id's specials 0x80 and 0x96.
  Stubs: `func_800D395C` `"random_bool"` (the same answer in both calls of
  a case, which the harness gives), `func_800DA544` logged.
- `records::load`: sizes 0, 1, 0x2C, 0x2E, 0x2F, 0x30, 0x40 (the band
  around the clamp at 23 records).
- Tournament: the round's specials -1, 0, 13, 0x7FFF (C17 wraps); the
  bytes `ascending` and `started` with 0, 1, 2, 0xFF (they are answered as
  they are); `add_points` with a sum beyond 16 bits.
- The selection: `func_800DA298` drawn per case answers the same for all
  fourteen entries (a stub's value does not change within a case), so
  cases see none or all selected; the mixed selections (the n-th of some)
  are **unit tests** over a small world.
- `finish_round`: a unit test per `RoundLine` and for the second question
  to the replay; the oracle sees it through its four users.
- Nothing the runner cannot express.

## 10. Considered and rejected

- **`RecordOrder` as an enum:** 5-0 fixes the newtype (T15); see
  Q-5c6-3.
- **`submit_record` answering `i32` or `bool`:** the original computes
  three values and the callers distinguish all three (`== 1`, a `switch`,
  `== 0` in N-14) [O2].
- **`Tournament::started: bool`, `ascending: bool`:** blocked by O1 (a
  getter answers the byte; the setter stores its argument).
- **`round: Option<u16>`:** the entry of "round plus one" is computed from
  -1.
- **The selection as a field of `Tournament`:** it is fourteen game flags
  of `subsystems::progress`, which the save holds.
- **The tournament's functions as `MinigameWorld` methods for the game
  select:** `bt_game` calls the core directly; only what the content calls
  is a service method.
- **`RoundOutcome` carrying the text:** the five texts are the user's
  literals; the helper answers which line.

## 11. Open questions (ids Q-5c6-…; the group's questions are all here)

- **Q-5c6-1 (against 5-0, T17).** 5-0 calls the scoreboard "state of
  `subsystems::minigame`". The C keeps the 0x51C bytes inside the
  controller's block (balloon burst at +0x30, the shooter at +0x14, Hoop
  Hurry at +0x4DC, Chompa's belly at +0x28) and passes its address, as the
  sub game's block. Options: (a) `Scoreboard` is a plain struct the
  controller's state embeds and hands to the shell (R-block; U3 plans
  this); (b) module state with a copy in and out of the controller's
  block by the adapter. Recommended: (a).
  **Answered (2026-11-16, W4 §E: D1 "Round 1 corrects 5-0's §5.2 rows"):** (a) `Scoreboard` is a plain struct the controller's
  state embeds and hands to the shell (U3); 5-0's §5.2 row takes the
  owner's form.
- **Q-5c6-2 (against 5-0, §5.2 and `shared.rs`).** The full signatures
  differ from 5-0's stand-ins in three places: `submit_record` answers
  `RecordResult` (the C answers -1, 0 or 1; the stand-in's comment says 1
  or 0); `show_score` takes the original's order and the options word
  (`points, viewer, position, options`); `sub_game_start` takes the
  options and no host (the original does not read its first argument).
  The names are 5-0's. Recommended: accept as the owner's signatures.
  **Answered (2026-11-16, W4 §E: D1 "Round 1 corrects 5-0's §5.2 rows"):** the owner's signatures
  stand (`submit_record -> RecordResult`, `show_score`'s order and
  options, `sub_game_start` without a host); 5-0 takes them.
- **Q-5c6-3 (O5; blocks C1, C3).** (i) An order other than 0 or 1 makes
  the original compare an uninitialised local; (ii) a record id outside
  0x80 to 0x96 reads and writes beside the table. Every caller passes
  literals inside both. Options: (a) the port panics, the specification
  covers the order's two constants and the 23 ids; (b) `RecordOrder`
  becomes an enum (a question against 5-0's T15: the original has no
  defined reaction to other values, which is O2's case for an enum).
  Recommended: (a) now, (b) if 5-0 is revised. Also noted: order 0 is
  "higher is better" (the mapping's summary of the TU says the opposite;
  the fragment corrects it).
  **Answered (2026-11-16, W4 §E: D2 "Narrowed domains", accepted after the explanation):** (a)
  the port panics outside the order's two constants and the 23 ids;
  the specification covers them.
- **Q-5c6-4. Where the shell's two kinds live.** The score popup and the
  tournament's board are actor kinds; D-15 names only `sub_game` and
  `scoreboard` as the core's leaves. Options: (a) both kinds in
  `bt_game_content` (their mapped paths), `MinigameWorld::show_score`
  stays the core's service method and `bt_game`'s `World` implements it
  with `score_popup::queue`; (b) the popup in the core, registered from a
  list the core exposes (as the shadow kind). Recommended: (a).
  **Answered (2026-11-16, W4 §E: D1 "Round 1 corrects 5-0's §5.2 rows"):** (a) both kinds in
  `bt_game_content`; `show_score` stays the core's service method,
  `bt_game`'s `World` implements it with `score_popup::queue`.
- **Q-5c6-5 (against 5-0, §3.5).** `finish_round` (T20) has no original of
  its own. As a `MinigameWorld` method it would be a stub in its four
  users' tests and only unit-tested itself. Options: (a) a free function
  of the core that the users call directly and run under `allow` (as the
  kit); (b) a service method. Recommended: (a).
  **Answered (2026-11-16, W4 §E: D1 "Round 1 corrects 5-0's §5.2 rows"):** (a) `finish_round` is a
  free function of the core, called directly, run under `allow`.
- **Q-5c6-6. The tournament's board and the game select** (U5). The board
  calls six functions of `session::game_select` and reads a word of its
  controller's state. Options: (a) as mapped, with an up-call trait
  `GameSelectWorld` declared with the board; (b) the mapping's target of
  the twelve functions moves to `session::game_select` (`bt_game`).
  Recommended: (a).
  **Answered (2026-11-16, W4 §E: D2 "The mapping"):** (a) the board stays mapped to
  `tournament`, with the up-call trait `GameSelectWorld` declared with
  it.
- **Q-5c6-7 (against 4a's actor table and 5-0 §4.2).** Kinds of this group
  keep own values in bits of the actor's flag words that 4a's table has as
  "not read" or does not list: the low nine bits of `ids` (the board's
  panel count, the host's picked contestant), lifecycle bits 19 and 20
  (the board, the host, the podium), lifecycle bit 16 (set on the drop,
  tested and cleared on the host: possibly the framework's, 4a's row for
  bit 16 is unconfirmed), presentation bits 23 to 20 (the remote display).
  The decompilation's views show the same fields in many kinds
  (`unk6C_0`, `unk64_19`, `unk64_20`, `unk79_4`). Options: (a) 5-0 fixes
  one accessor per field for all groups (as T26 for the floats), each kind
  wraps it in a view named by meaning; (b) each first toucher names the
  field. Recommended: (a).
  **Answered (2026-11-16, W4 §E: D1 "The actor's flag bits that kinds use as their own"):** (a)
  one neutral accessor per storage field, each kind wraps it in a
  private view named by meaning: the ids' low nine bits `kind_value`,
  lifecycle bit 20 `kind_latch` (5-0), lifecycle bit 19 `kind_latch_2`
  and bit 24 `lifecycle_bit_24` (4a's flag table, P1-17), presentation
  bits 23..20 `kind_presentation_field` (5-0); lifecycle bit 16 is the
  framework's "drawn" bit, 4a group 1's view `visible` (Q-5a1-3 (a)).
  The views of the unit plans name the accessor they wrap.
- **Q-5c6-8 (O5).** Domains narrowed to what the callers produce, where
  the original reads or writes beside its tables otherwise (the port
  panics): the tournament's player 0 to 3; the scoreboard's player 0 to 3,
  card kind 0 to 8, at most nine cards, a ranking of 2 to 4 scores (with
  one score the original compares with an uninitialised local); a
  contestant 0 to 6; a camera preset inside the table. Recommended:
  accept, as Q-5-9.
  **Answered (2026-11-16, W4 §E: D2 "Narrowed domains", accepted after the explanation):** accepted;
  the port panics outside these domains (an access beside a block
  panics).
- **Q-5c6-9. Provisional names (P)** until the owner or a user shows the
  meaning: the scoreboard's card kinds 1 and 4 (`HEALTH`,
  `TIMED_PICTURE`: used only by the multiplayer shooter, 5c-11); the
  zoombox's entry points 12, 16, 17, 18, 34 and the option menu's 25, 26,
  28, 29, 44, 47 (4d's L3 and L4 name them); the pod's entry points (4d's
  L1); the two sisters of the quiz (`FIRST_SISTER`, `SECOND_SISTER`).
  Recommended: accept as provisional.
  **Applied in part (2026-11-18):** the pod's names are 4d L1's (P2-165,
  by entry point: `demand.rs`'s `pod`), the option menu's are 4d L4's
  (P1-15, P2-109, P3-16: `OptionMenu`, `option_menu`); the zoombox's
  entry points, the card kinds and the sisters stay provisional.
  **Answered (2026-11-16, W4 §E: D2 "Provisional names"):** accepted as provisional.
- **Q-5c6-10 (Q-F3).** The contestant and the podium answer message 0x99
  by putting their animation table into the pointer register.
  Recommended: `ReplyRef::AnimationTable(AnimationTableRef)` (O14),
  added by U9.
  **Answered (2026-11-16, W4 §E: D1 "New `ReplyRef` variants"):** typed variants, one per
  reference type: `ReplyRef::AnimationTable(AnimationTableRef)`, changed
  together with F3's committed C4 code at 4a's porting.
- **Q-5c6-11. The messages' names.** The quiz's own messages (0x82 to
  0x8C, 0x6C) get constants in `impl Message` named by U8 and U9; the
  messages other modules own (0x0B, 0x1F, 0x20, 0x22, 0x23, 0x29, 0x2A,
  0x2E, 0x2F, 0x30, 0x32, 0x3B, 0x3D, 0x97, 0x99) are used under their
  owners' names; where no plan names one, this group's plans give a name
  and list it. Recommended: accept; the coordinator merges the lists.
  **Answered (2026-11-16, W4 §E: D2 "Messages as constants"):** accepted; the coordinator
  merges the lists into one before `messages.rs` is ported.
- **Q-5c6-12. Reading a question's text asset.** `ch/quiz.c` walks the
  text asset's commands by offsets (U7). Options: (a) a private typed
  helper of the questions' file; (b) a command walker of
  `bt_assets::text` (if `dialog.rs` has one, it is used). Recommended:
  (b) if it exists, else (a).
  **Answered (2026-11-16, W4 §E: D2 "Other"):** (b) if `bt_assets::text` has a command
  walker, else (a). The port's `bt_assets::text` (`dialog.rs`,
  `strings.rs`) has no command walker (checked 2026-12-13), so (a): the
  private helper `questions::text_command` (`tower_of_tragedy_host.md`
  F-H54).

The plan check's questions (PC_5c-6 §6, 2026-12-22), each answered
provisionally by the coordinator; the plans follow the answers:

- **Q-PC6-1 (U6). Flag 0x6B6's name.** Main names it
  `GameFlag::HEALTH_DISPLAY_SUPPRESSED` (one reader's meaning) and has
  three private constants for it (`ui.rs` two, `auto_spawn.rs`
  `QUIZ_FLAG`); the quiz is its only setter. Recommended: U6 renames it.
  **Answered (provisional, D-W5-84, 2026-12-22):** U6 renames 0x6B6 to `GameFlag::QUIZ_RUNNING` (the only setter's
  meaning) and replaces the three private constants by it (local hunks
  in `progress.rs`, `ui.rs`, `auto_spawn.rs`).
- **Q-PC6-2 (U6). Flag 0x441's name.** Main has it as
  `world::transit::map_exits::CAULDRON_KEEP_REDIRECT`; the quiz sets it
  when won. Recommended: one public constant in `progress`.
  **Answered (provisional, D-W5-84, 2026-12-22):** U6 moves 0x441 to `GameFlag::QUIZ_WON`; `map_exits` uses it.
- **Q-PC6-3 (U6). `_suquiz_entrypoint_27`'s name.** Main's up-call is
  `MinigameWorld::resume_quiz`; the function spawns the remote display.
  Recommended: keep main's name.
  **Answered (provisional, D-W5-84, 2026-12-22):** keep `MinigameWorld::resume_quiz`; the content function is
  `spawn_remote_display`, which `bt_game`'s forwarding calls.
- **Q-PC6-4 (U7). The heap menu's address (PC_5c-6 M2).** Main's menu
  functions reach a menu only through `OptionMenuAt` (`Block`,
  `PauseMenu`); `KindState` has no `option_menu()`. Recommended: P1-15's
  form. **Answered (provisional, D-W5-85, 2026-12-22):** `OptionMenuAt::KindState { owner }` and
  `KindState::option_menu(&mut self) -> Option<&mut OptionMenu>`,
  resolved by `bt_game`'s `option_menu(at)`; U7 adds both.
- **Q-PC6-5 (U5). Messages 0x22 and 0x23.** 0x22 is sent by
  `cutscene::send_message_later` (private `DELAYED_MESSAGE`); 0x23 has
  no constant. **Answered (provisional, D-W5-84, 2026-12-22):** 0x22 becomes the public catalogue constant
  `Message::DELAYED_MESSAGE` (U5 makes `cutscene.rs`'s private one
  public in the catalogue and uses it); 0x23 is a module constant of
  `tournament` (`tournament::messages::BOARD_DONE`).
- **Q-PC6-6 (U8). `TextId`.** Not on main; a dialog's number is
  `subsystems::dialog::DialogId(pub u32)`. **Answered (provisional, D-W5-84, 2026-12-22):** `DialogId` for dialog
  numbers, no `TextId` (the other groups' plans follow).
- **Q-PC6-7 (all). The library API.** The sub game and the scoreboard
  called directly over narrow `SubGameServices` / `ScoreboardServices`;
  `MinigameWorld` keeps only the global-state methods and moves to
  `subsystems::minigame`. **Answered (provisional, D-W5-83, 2026-12-22):** confirmed as applied; the checkers of
  5c-7 to 5c-10 align their calls to PC_5c-6 §8.
- **Q-PC6-8 (U1). The mapping of F-M31 to F-M35.** Nine originals of
  5c-9's and 5c-10's TUs are ported here with their aliases but mapped
  to those groups' modules. **Answered (provisional, D-W5-86, 2026-12-22):** U1 retargets the nine in the mapping
  to `subsystems::minigame`; 5c-9 and 5c-10 stop counting them (a
  mapping edit, for the author as D-W5-69).
- **Q-PC6-9 (U1). The records' byte view.** Main's
  `SaveProviders::minigames_global_bytes()` answers `&mut [u8]`; F-M8
  answers `&mut Records`. **Answered (provisional, D-W5-84, 2026-12-22):** `Records` keeps a `bytes_mut()` byte
  view for the save (F-M8).

## 12. Checks

- [x] The C of every function was read in full; the 28 originals appear
      once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: the record's comparison and the load's clamp (§9).
- [x] Pointers into tables: `RecordSlot` and `replay_table` cite O14 / O6.
- [x] Integer fields and parameters that are flags, sets or sentinels cite
      O1, O2, O5.
- [x] No `&mut` output.
- [x] No duplicate type: grepped the crates and `types.toml` for
      `Record`, `Tournament`, `Minigame`, `Scoreboard`, `SubGame` (only
      the empty `subsystems/minigame.rs`); 5-0's `shared.rs` stand-ins are
      replaced by these.
- [x] One representation per concept (`ReplayEntry` for the entries).
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: none merged (§6).
- [x] No positional name; glossary complete.
- [x] Initialised data named as ROM content; no values.
- [x] No body, no formula, no quoted C.
- [x] Ids and fixed/preferred; rejected forms listed.
- [x] Open questions with options and a recommendation.
- [x] The declarations compile (`workers/p5/g5c6`, `cargo check` clean).
- [ ] Not checked: the assembly of the K&R functions marked [D] (C4, C7,
      C8: the register hand-over is read from the C and the callers);
      whether `func_800AA1A0` is called from assembly or a table.
