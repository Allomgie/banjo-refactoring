# Plan: `bt_game_content::subsystems::minigame::tournament` (from `ch/gameselect.c`, entry point 6 and its eleven functions; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97` (the zoombox's and the session's names in §5; `MinigameWorld` is main's trait, extended by U1). Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`.

## 1. Summary

The board the game select shows between the rounds of a multiplayer
tournament: a kind (actor id 0x4B6) that owns one dialog box ("panel")
per player, ranks the players by the round's scores, awards points,
shows the round's table and, on a button, the points' table, and tells
the game select's controller when it is done.

The shape: a kind module (5-0 K2 to K5) with its state in data block 0
(`Board`: the panels as owned `Zoombox` records by 4d's R-object, the
lines as owned buffers), six states on the actor's state number, and five
private functions under the hooks. What it needs of the game select (the
rest of the TU, `bt_game::session::game_select`) it reaches through an
up-call trait, `GameSelectWorld` (Q-5c6-6); the tournament's state is
U1's, the sort U3's.

## 2. Contract (ids C…)

"Panels": the actor's own count (the low nine bits of `ids`), ascending.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chgameselect_entrypoint_6` (the registry) | – | – | – | – | – | – | K7 | the hooks' slots |
| C2 | `func_80806C54_chgameselect` (first update) | w the count, the block | `func_80100094`, `_gcstatusDll_entrypoint_10`; per panel: `_gczoombox_entrypoint_5(x, 12, 2, 0, 0)` with x rising by a constant, `_26(box, 65, 0.8, 1.0, 0)`, `func_800C9F48(i × 0.1, marker, i)`, `heap_alloc(0x100)`; `heap_alloc(0x100)`; then C8 | none | the count is stored in nine bits | the count's low nine bits | 1 to 4 players | the served heap: nine allocations in this order; the boxes as stub objects | – |
| C3 | `func_80806D98_chgameselect` (update) | r/w timer, state number; lifecycle bit 20 | per panel `_gczoombox_entrypoint_4`; then by state: 1: C10(3) and, if so, `func_80803CA0`, C9(2). 2: C11; `func_800D9078(&timer)`, and if not expired `func_80016B30(0, 0)`; either: `func_800AA0D0`, C9(3 if two games or more, else 6). 3: C10(4) → C9(4). 4: C10(3) → C9(5 if bit 20, else 2). 5: C11; the timer, then `func_80016B30(0, 0)` equal to 1 → C9(6); else `func_80016B30(0, 1)` equal to 1 → C9(3). 6: C10(6) → `func_8010114C(partner, 0x23, 0)`, `func_800FFAB0` | none | other states: only the panels' update | none | states 0 to 7 | – | – |
| C4 | `func_80806FAC_chgameselect` (draw) | – | per panel `_gczoombox_entrypoint_2(box, gfx)` | none | – | – | – | – | – |
| C5 | `func_80807030_chgameselect` (on remove) | the block | for all four slots: a box → `_gczoombox_entrypoint_0`, a line → `heap_free`; the caption → `heap_free` | none | – | – | – | the frees in this order | – |
| C6 | `func_808070C0_chgameselect` (message) | – | message 0x22: on the panel of the argument: `_gczoombox_entrypoint_18`, `_16`, `_9`, `_11`; answers 1; else 0 | none | the argument indexes the panels without a test | – | argument 0 to 3 (C2 sends it) | – | – |
| C7 | `func_8080714C_chgameselect` (C8 twice, C9a) | r the tournament; w `leaders`, lifecycle bit 19, the lines, the tournament's points | per panel the getter (`func_800AA180` or `func_800AA16C`); unless the order is forced: `func_800AA194`; C1 of U3 (highest first when forced or when the answer is 0); per place ascending: `func_800AA220(player, award)` if awards are asked and bit 19 is clear; `func_80803E94(line, strings, text, 3, numbers)`; `_gczoombox_entrypoint_8(box, line)`; `_27(box, the plain tint)`; after the loop bit 19 is set if awards were asked | none | the award is 4 less the place, or the award of the place before for an equal score | none | – | the tint's pointee lies in the build's data | the three numbers' scratch block |
| C8 | `func_808073AC_chgameselect` (C2, C9) | – | `func_80106790(partner)` and its word (the info panel); `func_80100094`; `func_800AA0D0`; C7 (one game: keyed by the score, without awards; else keyed by the award, with awards); `func_800AA148`, `_gcfrontend_entrypoint_5(3)`; `func_80803F90(caption, 2, pairs)`; `func_80802730(panel, caption)`; clears lifecycle bit 20 | none | – | the entry's difference is stored as 16 bits | – | – | the pairs' scratch block |
| C9a | `func_808074C8_chgameselect` (C9) | – | the partner's word; C7 (the points, keyed by the score, highest first); `func_800AA240`: yes → `func_80802640(panel, strings, 0)`, `func_808026C8(panel, text)`; no → `func_80100094`, `func_800AA0C4`, `func_800AA0D0`, `func_80803E94(caption, strings, text, 2, numbers)`, `func_80802640(panel, 0, 0)`, `func_80802730(panel, caption)`; sets lifecycle bit 20 | none | – | – | – | – | – |
| C9 | `func_808075D0_chgameselect` (C3) | w timer, `fanfare_played`, state number | 5: `func_800AA240` and, in the last round the first time, `func_80803CA0`; then as 2: timer 7.5. 3: per panel `_gczoombox_entrypoint_17`, `_12`; from state 2: C9a; from state 5: C8. 4: per panel `_18`, `_11`. 6: per panel `_34`. Always `func_80101FDC(actor, state)` | none | other states: only the animation call | – | 2 to 6 | – | – |
| C10 | `func_80807790_chgameselect` (C3) | – | per panel `_gczoombox_entrypoint_3`; stops at the first that differs | none | – | – | panel states 3, 4, 6 | – | – |
| C11 | `func_80807824_chgameselect` (C3) | r `leaders` | `func_8001211C`; for the first `leaders` panels `_gczoombox_entrypoint_27(box, tint)` | none | – | the frame counter times 32, masked to nine bits | leaders 0 to 4 | the tint's three halfwords as a pointee in the build's bss | – |

No exception to O6 or O7.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| data block 0 (0x28 bytes: four box pointers, four buffer pointers, a buffer pointer, two halfwords) | game state | `Board` (T-T1) |
| the low nine bits of `ids`; lifecycle bits 19 and 20; +0x3C; +0x58 | game state | the views `panel_count`, `awards_given`, `points_shown` (Q-5c6-7); `Actor::partner` (the game select's controller, Q-5-5); `Actor::timer` |
| `B_80808560_chgameselect` (three words), `B_80808570` (four halfwords), `B_80808588` (two words), `B_80808590` (three halfwords) | scratch: each is written in full by the function that reads it, before the read; a grep of the TU finds no other reader \[A\] | locals; the tint of C11 is passed by value |
| `D_808084FC_chgameselect` (three halfwords) | initialised data | `BoardData::plain_tint`, in `Content::minigames.tournament` |
| `D_808084B4_chgameselect` | the descriptor | `KindData` (K2); block 0's size is the descriptor's: the constructor makes `Board` (`ActorInfo::data_blocks`, R-zero) |

## 4. Types (ids T-T…)

Compiled in `workers/p5/g5c6/src/tournament.rs`.

```rust
pub const TOURNAMENT_BOARD: ActorId = ActorId(0x4B6);
pub const MAX_PANELS: usize = 4;
pub const TABLE_SECONDS: f32 = 7.5;
// the six states (K2): OPENING 1, ROUND_SCORES 2, CLOSING 3, REOPENING 4, POINTS 5, LEAVING 6
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {                                   // T-T1
    pub panels: [Option<Box<Zoombox>>; MAX_PANELS],  // +0x00 [O4; 4d R-object]
    pub lines: [Option<Vec<u8>>; MAX_PANELS],        // +0x10 (D-20: the 0x100-byte buffers)
    pub caption: Option<Vec<u8>>,                    // +0x20
    pub leaders: i16,                                // +0x24
    pub fanfare_played: i16,                         // +0x26 [O1: written 0 and 1, tested; a halfword]
}
impl KindState for Board {}
pub enum BoardTable { RoundScores, Points }                              // T-T2: the getter argument
pub enum LineKey { Player = 0, Score = 1, Award = 2 }                    // T-T3
pub struct LineStyle { pub key: LineKey, pub text_for_one: i16, pub text: i16, pub awards_points: bool } // T-T4
pub struct BoardData { pub plain_tint: [i16; 3] }                        // T-T5
pub trait GameSelectWorld { /* §5 */ }
```

- `BoardTable` replaces the original's function-pointer parameter
  (R-4.3: two values, both plain reads of the tournament).
- `LineStyle` gathers four of C7's seven parameters.
- `fanfare_played` could be a `bool` by O1; it stays `i16`
  (preferred: the first update copies it into `leaders`' neighbour as a
  halfword).
- Catalogue: `Board` (origin `ch/gameselect.c`, aliases `RankData`,
  `GameSelectResources1358`), `BoardData`, `LineStyle`.

## 5. Functions (ids F-T…)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-T1 | `chgameselect_entrypoint_6` | `board_entry<W: BoardWorld>()`, `board_info<W>()` | ported (K2) | C1 | fixed |
| F-T2 | `func_80806C54_chgameselect` | `first_update<W>(world, actor)` | ported | C2 | fixed |
| F-T3 | `func_80806D98_chgameselect` | `update<W>(world, actor)` | ported | C3 | fixed |
| F-T4 | `func_80806FAC_chgameselect` | `draw<W>(world, actor, gfx)` | ported | C4 | fixed |
| F-T5 | `func_80807030_chgameselect` | `on_remove<W>(world, actor)` | ported | C5 | fixed |
| F-T6 | `func_808070C0_chgameselect` | `on_message<W>(world, actor, message, argument) -> i32` | ported | C6 | fixed |
| F-T7 | `func_8080714C_chgameselect` | `rank_panels<W>(world, actor, table: BoardTable, style: &LineStyle, order: Option<ScoreOrder>)` (private) | ported | C7 | fixed |
| F-T8 | `func_808073AC_chgameselect` | `show_round_scores<W>(world, actor)` (private) | ported | C8 | fixed |
| F-T9 | `func_808074C8_chgameselect` | `show_points<W>(world, actor)` (private) | ported | C9a | fixed |
| F-T10 | `func_808075D0_chgameselect` | `enter<W>(world, actor, state: AnimationIndex)` (private) | ported | C9 | fixed |
| F-T11 | `func_80807790_chgameselect` | `all_panels_in<W>(world: &W, actor, panel_state: u8) -> bool` (private) | ported | C10 | fixed |
| F-T12 | `func_80807824_chgameselect` | `pulse_leaders<W>(world, actor)` (private) | ported | C11 | fixed |
| F-T13 | – | `panel_count`, `awards_given`, `points_shown` (views) | – | – | fixed (the names; Q-5c6-7 for what lies under them) |

12 originals, 12 ported. `rank_panels`' `order` is `Some(HighestFirst)` for the points' table
and `None` for the round's; for `None` the function asks
`tournament_ascending` (0: highest first, else lowest first). That is
the original's two-part condition: the tournament is asked only when the
order is not forced, and the stub log shows it.

The descriptor: update F-T3, alternative update 4a's empty hook
(`func_80102EC0`), draw F-T4, on remove F-T5, first update F-T2, spawn
the standard value, message F-T6; data block 0 of 0x28 bytes.

**The up-call trait** (declared in this module; `bt_game`'s `World`
implements it with the game select's functions; a stub each):

```rust
pub trait GameSelectWorld {
    fn info_panel(&mut self, controller: ActorIndex) -> Option<MarkerId>;       // the partner's word +0x2C
    fn play_fanfare(&mut self);                                                 // func_80803CA0_chgameselect
    fn format_text(&mut self, text: i16, numbers: &[i32]) -> Vec<u8>;           // func_80803E94_chgameselect
    fn join_texts(&mut self, texts: &[(i16, i16)]) -> Vec<u8>;                  // func_80803F90_chgameselect
    fn set_panel_strings(&mut self, panel: Option<MarkerId>, strings: i32);     // func_80802640_chgameselect
    fn set_panel_text(&mut self, panel: Option<MarkerId>, text: i32);           // func_808026C8_chgameselect
    fn set_panel_string(&mut self, panel: Option<MarkerId>, text: &[u8]);       // func_80802730_chgameselect
}
```

The two formatters fill the board's buffers: they return the text and
the board stores it [O6]. The partner's word is the game select's own
state (R-other needs its type, which lies in `bt_game`): hence
`info_panel`.

**Bundle → narrow trait (erratum above; plan check 5c-6):**
`BoardServices: ActorWorld + ContentWorld + MinigameWorld +
GameSelectWorld`, bundle `BoardWorld`, one method per callee below
whose bound lies outside these (the list it replaces: `ActorWorld +
ContentWorld + MinigameWorld + GameSelectWorld + DialogWorld +
SessionWorld + CutsceneWorld + EngineWorld + FrameworkWorld`;
`MinigameWorld` is main's trait, extended by U1). The tournament is the core's
(`subsystems::minigame`, U1) and is reached through its service trait
(5-0 §3.5): the board calls eight of the tournament's functions, and
`MinigameWorld` has a method for each (declared in U1's trait, compiled):
`tournament_round` (`func_800AA0C4`), `tournament_selected_count`
(`func_800AA0D0`), `tournament_current_entry` (`func_800AA148`),
`tournament_points` (`func_800AA16C`), `tournament_round_score`
(`func_800AA180`), `tournament_ascending` (`func_800AA194`, the byte as
it is), `add_tournament_points` (`func_800AA220`),
`tournament_in_last_round` (`func_800AA240`). `sort_scores` of U3 touches
no world and is called directly.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** The
zoombox is on main whole (`bt_game_core::subsystems::dialog::zoombox`;
Q-5c6-9's provisional names give way to main's, old → new):

- entry 5 `new_zoombox(world, y, portrait, voice_mode, right_side, listener) -> Box<Zoombox>`, 0 `free_zoombox(world, Option<Box<Zoombox>>)`, 2 `draw_zoombox`, 4 `update_zoombox` (`W: ZoomboxWorld + ZoomboxListenerWorld`; the board's box has no listener), 34 `entry_34` → `dismiss_zoombox(world, &mut Zoombox) -> bool`.
- The record's methods: 3 `byte_170` → `Zoombox::status() -> ZoomboxStatus` (the byte at +0x170 is main's field `status`), 8 `set_string(Option<TextRef>) -> bool`, 9 `set_option_01` → `request_slide_in`, 11 `set_option_02` → `request_open`, 12 `entry_12` → `request_close`, 16 `entry_16` → `withdraw_slide_out`, 17 → `withdraw_open`, 18 → `withdraw_close`, 26 `place(x, scale, open_extent, medium_font)`, 27 `set_tint` → `set_color(rgb: [i16; 3])`.
- `_gcstatusDll_entrypoint_10` → `session::SessionWorld::joined_player_count(&mut self) -> i32`; `_gcfrontend_entrypoint_5` → `SessionWorld::first_replay_entry(&mut self, group: i32) -> ReplayEntry`.
- `func_800C9F48` → `subsystems::cutscene::send_message_later(world, …)` (`W: EngineWorld + FrameworkWorld + MarkerQuery`); it sends `cutscene.rs`'s private message 0x22 (`DELAYED_MESSAGE`), which is the board's 0x22: U5 makes it the public catalogue constant `Message::DELAYED_MESSAGE` (`actors::framework::messages`) and `cutscene.rs` uses it (Q-PC6-5, D-W5-84).
- `func_80016B30` → `bt_input::controller`'s `hold_frames(&self, pad: usize, button: Button) -> i32`; the frame counter → `bt_core::time`.
- Not on main: the game select (`ch/gameselect.c`'s other 194 functions, `bt_game::session::game_select`, wave 6): `GameSelectWorld` stays the up-call trait of this module, implemented by `bt_game` with `not_ported!` until wave 6 (missing item, PC_5c-6 §5).

## 6. The cut

One file, `subsystems/minigame/tournament.rs`: the state, the hooks,
then F-T7 to F-T12.

- `update` (48 lines) is one `match` on the state number with the six
  arms of C3; each arm is a condition and an `enter`.
- `rank_panels` (40 lines) keeps its three phases in one function: read
  and sort; per place the award, the line, the box; the flag.
- Repeated blocks: "for every panel, a box call" occurs seven times with
  different calls: a private `for_each_panel(world, actor, impl
  FnMut(&mut W, &mut Zoombox))` (preferred) that takes each box out of
  the block, calls, and puts it back (R-object's rule for a world
  function; for `Zoombox`'s own methods a plain loop over the block).

## 7. Idioms

- R-local and R-object together: a box is taken out of `Board` for a
  world function (`update_zoombox`, `draw_zoombox`) and put back after
  it; `Zoombox`'s own methods are called on the block's box in a short
  borrow.
- C7's award: "4 less the place; a score equal to the one before keeps
  that one's award"; `leaders` is the last place whose score equals the
  first's, plus one.
- C7's numbers for a line are `[player, score, award]`; `LineKey` says
  which of them chooses `text_for_one` (when it is 1).
- C3, state 2: the button is asked only when the timer has not expired
  (`||`); state 5 asks the second button only when the first is not at
  1.
- C11's wave: the frame counter's low bits as a triangle between two
  brightness values; all three halfwords of the tint get the same value.
- C5 frees all four slots whatever the count.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `RankData.zoom`, `.slot`, +0x20, `.unk24`, +0x26 | `panels`, `lines`, `caption`, `leaders`, `fanfare_played` |
| `unk6C_0`, `unk64_19`, `unk64_20` | `panel_count`, `awards_given`, `points_shown` (private views over `kind_value`, `kind_latch_2`, `kind_latch`; Q-5c6-7) |
| `RankEntry.id`, `.score`, `.rank` | the line's numbers: player, score, award (`LineKey`) |
| messages 0x22, 0x23 | 0x22: the catalogue's `Message::DELAYED_MESSAGE` (sent to the board through `cutscene::send_message_later` with a panel's index; was `OPEN_PANEL`); 0x23: the module constant `tournament::messages::BOARD_DONE` (to the game select) (Q-PC6-5, D-W5-84) |
| states 1 to 6 | `OPENING`, `ROUND_SCORES`, `CLOSING`, `REOPENING`, `POINTS`, `LEAVING` |
| the functions | §5 |

Vocabulary: the **board**, a **panel** (a player's box), a **line**, the
**caption** (the info panel's text), the round's **scores** and the
tournament's **points**, an **award** (the points a place earns).

## 9. For the specification and the adapter

- The hooks as entries; the actor with data block 0 (the `Board`'s
  model: four box references, four buffer references, a buffer
  reference, two halfwords), its partner (an actor of the game select's
  kind with the word +0x2C a marker reference), the count 0 to 4 in
  `ids`, lifecycle bits 19 and 20 both ways, the timer's bands (0, the
  frame's delta, 7.5).
- No state word of the tournament: its eight functions are stubs (the
  service trait). The two bss blocks whose address a stub gets
  (`B_80808560`, `B_80808590`) are named in the stubs' pointees, not
  compared as state.
- Scores through the getters' stubs: a stub answers the same for every
  player of a case, so generated cases have all scores equal; ties and
  orders in every position, and `leaders` from 1 to 4, are **unit tests**
  (and hand-built cases are no help: the runner has no stub value per
  argument, VERIFICATION §3). The order's stub 0, 1, 2.
  With the runner's I23 (P1-01): the getters' stubs take `per_call = n`
  (one drawn score per call, `n` the calls of the case), so the cases
  reach unequal scores, ties and orders where the board asks for one
  player's score per call; the unit tests stay for all tie patterns.
- Stubs: the zoombox's functions with the box as an object; the game
  select's seven by the original's names (the formatters write the
  buffer: an out-parameter `u8[256]`); the pad (values 0, 1, 2);
  `func_800AA0D0` with the values 0 to 3 (the decisions at 1 and at 2);
  `func_800AA240` as `"random_bool"`.
- Unit tests: the awards for all tie patterns of four; the descriptor's
  slots.
- Runner: stub answers that differ per argument value within one case
  are not built (VERIFICATION §3, "values that change from call to
  call"); reported, not designed around. Since I23 (P1-01) the per-call
  values cover the getters' calls in their order (above).

## 10. Considered and rejected

- **The board in `bt_game` beside the game select:** Q-5c6-6.
- **A function pointer or closure for the score's getter:** two fixed
  getters; an enum [R-4.3].
- **The scratch blocks as fields of `Content`:** written before every
  read, no other reader \[A\].
- **`Vec` of panels with the count as its length:** the block has four
  slots, the count lives in the actor's word, and the on-remove hook
  walks all four.
- **Reading the game select's state type from the content (R-other):**
  the type lies in `bt_game`; an up-call instead.

## 11. Open questions

Q-5c6-6 (the board and the game select), Q-5c6-7 (the actor's own
bits), Q-5c6-9 (the zoombox's provisional names), Q-5c6-11 (the two
messages) of `minigame.md`. The plan check's Q-PC6-5 (0x22, 0x23; in
`minigame.md` §11): **Answered (provisional, D-W5-84, 2026-12-22):**
0x22 is the public catalogue constant `Message::DELAYED_MESSAGE`, used
by U5; 0x23 is a module constant of `tournament`.

## 12. Checks

- [x] All 12 functions and their six callees in the game select's part
      read in full; each of the 12 once in §5.
- [x] Contract complete; no stop point (no float conversion; the two
      float products are of small integers); wraps named.
- [x] Thresholds: the timer's end; the "two games or more" decision
      (unit test, §9).
- [x] Pointers: the boxes and buffers are owned values (O4, D-20); the
      partner's word through an up-call.
- [x] Flags and sets cite O1, R-4.3.
- [x] No `&mut` output; the formatters return [O6].
- [x] No duplicate type (`Zoombox` is 4d's).
- [x] No function over 80 lines; `rank_panels` has five parameters.
- [x] Repeated block: `for_each_panel`.
- [x] Names; ROM content (`plain_tint`, the descriptor); no values.
- [x] Compiled in the scratch crate (with stand-ins for 4d's records).
- [ ] Not checked: what `func_800C9F48` does beyond its three arguments
      (its module's plan does not name it); the meaning of the zoombox's
      five unnamed entry points.
