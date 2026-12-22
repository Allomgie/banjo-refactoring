# Plan: `bt_game_core::subsystems::minigame::scoreboard` (from `su/multiscore.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97`; the controllers call `rank`, `set_up`, `add_card`, `show_popup`, `update` and `draw` directly over this unit's narrow `ScoreboardServices` (no `MinigameWorld` methods); main's items in §5. Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`.

## 1. Summary

The scoreboard of the multiplayer games and of three single-player score
games: per player up to nine **cards** (a picture, a number, a place in
the player's pane), added by kind at set-up, updated each frame (flashing,
the shooter's health and eggs, a popup that stands in for a card for a
while) and drawn in two passes; and the **ranking** of up to four scores
with ties, which also hands the round's scores to the tournament.

The shape: `Scoreboard` is a plain struct inside the controller's state
(Q-5c6-1), 0x51C bytes as the original, with one `ScoreCard` struct per
card and one `PlayerCards` per player. Five entry points touch only the
board and are methods; the five that need the world are free functions
over `W: ScoreboardServices` with the board as `&mut Scoreboard`, called
directly by the controllers (plan check 5c-6). The two sorts become one function over pairs.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `sumultiscore_entrypoint_0`, `sumultiscore_entrypoint_1` (C3; the board of U5) | the two arrays in place | – | none | – | none | 0 to 4 elements | two arrays zipped into pairs and back | a stable sort either way: equal keys keep their order |
| C2 | `func_80800140_sumultiscore` (C3) | three arrays | – | none | – | none | 2 to 4 sorted scores | – | – |
| C3 | `sumultiscore_entrypoint_2` (the two kickballs, the dodgems) | r the scores; w ranks and ties by player | C1; `func_800AA200(0 or 1)`; C2; `func_800D3948`; yes: `_gcstatusDll_entrypoint_11`, then `func_800AA20C(i, scores[i])` for each player | none | ascending is tested for 0 | none | count 2 to 4 (Q-5c6-8); scores any | the two out arrays from `Ranking::places`, the return from `winner` (`None` is 0, else the player plus one) | entries of the out arrays from `count` on stay as they were |
| C4 | `sumultiscore_entrypoint_3` (4 controllers) | w player count, anchors, card count, then C5's | `_gcstatusDll_entrypoint_11`; per player ascending: `func_800A940C(i)`, `func_800A8A04(pane, …)`; then C5 (popup, anchor 5, layer 0) | none | twelve halfword stores of sums | each sum is stored as its low 16 bits (`as u16`); the sums are 32-bit (`wrapping_add`) | 1 to 4 players; any pane rectangle | four out-parameters of the pane's stub | – |
| C5 | `sumultiscore_entrypoint_4` (C4, 4 controllers) | w one card per player, `card_of_kind`, card count | for the kinds 2, 5 and 8, per player: C6 | none | kind, anchor and layer are stored as their low bytes | the two offset bytes change by small constants (`wrapping_add` on `i8`) | kind 0 to 8, anchor 0 to 5, layer 0 to 2; at most nine cards (Q-5c6-8) | – | – |
| C6 | `func_80801340_sumultiscore` (C5) | w a card's picture, scale, two offsets | `_gcstatusDll_entrypoint_13(player)` | none | five characters have a case, every other value the default's | `i8` offsets (`wrapping_*`) | characters as the session hands out | – | – |
| C7 | `sumultiscore_entrypoint_5` (the shooter) | r/w the popup card, the kind's card, `popup_for` | only for kind 3: `func_800F53D0(player)`, `_badeathmatch_entrypoint_9(player, selection)` | none | – | the score is stored as 16 bits | player 0 to 3; kind 3 (the one caller); selection 0 to 7 (a row of the egg pictures) | – | – |
| C8 | `sumultiscore_entrypoint_6` (4 controllers) | every card: flash, alpha; then C9 to C12 by kind | per player, per card ascending: flash not 0: `func_800D8FF8`, the step, cosine; then the kind's update | the flash's phase is converted to an integer **after** the timer is stored: stops for a flash of 2^31 seconds or more | kinds without an update: nothing | the alpha is the low byte of the converted product | – | – | – |
| C9 | `func_80800BFC_sumultiscore` (C8, kind 0) | r/w the popup card; the card it stands in for; `popup_for` | layer not 0: for `popup_for` 3: `func_800F53D0`, `_badeathmatch_entrypoint_9`; `func_800D8FF8`, the step of `hold`; expired: the layer goes back to the kind's card, `popup_for` 0, the popup's layer 0; else the alpha from the sine of the phase | as C8, for `hold` | – | as C8 | – | – | with `popup_for` 0 the kind's card is the popup itself: the two layer stores hit one byte, the second wins [O8] |
| C10 | `func_80800D24_sumultiscore` (kind 1) | w score | `func_800F5578(player)` | none | – | 16 bits | – | – | – |
| C11 | `func_80800D64_sumultiscore` (kind 3) | w picture, score | `func_800F53D0`, `_badeathmatch_entrypoint_6`, `func_800F53D0`, `_badeathmatch_entrypoint_9` | none | the selection indexes the egg pictures without a test | 16 bits | selection 0 to 7 | – | – |
| C12 | `func_80800DD0_sumultiscore` (kind 4) | r/w hold, layer, alpha | hold not 0: `func_800D8FF8`, the step; then `func_800F1418` for the alpha | none | – | the alpha falls by 0x20 as a byte | alpha's band around 0x20 and 0xDF | – | – |
| C13 | `func_80800D54_sumultiscore`, `func_80800E84_sumultiscore` (kinds 2 and 5) | – | – | none | – | – | – | – | empty |
| C14 | `sumultiscore_entrypoint_7`, `sumultiscore_entrypoint_8`, `sumultiscore_entrypoint_9`, `sumultiscore_entrypoint_10`, `sumultiscore_entrypoint_11` | r/w one card found through `card_of_kind` | – | none | player and kind index without a test; `_9` stores the low 16 bits; `_9` also sets `hold` to 1.0 when the kind is 4; `_10` writes the result card's byte | `_7` adds in 32 bits, then stores 16 | player 0 to 3, kind 0 to 8 | – | – |
| C15 | `sumultiscore_entrypoint_12` (4 controllers; layers 1 and 2) | r every card | per player, per card of the layer: C16; then the font's reset, font 3, white, begin; per player, per card of the layer: C17; the font's end | C17's | the layer is compared with the card's byte as an integer | – | layer 0 to 2 | – | – |
| C16 | `func_80801160_sumultiscore` | r card, anchors | `_fxdialog_entrypoint_1(x, y)`, `_2(scale)`, `_4(gfx, picture, frame, 0.0, 0.0, alpha, 0)` | none | the anchor indexes without a test | the sums are 32-bit | anchor 0 to 5 | – | – |
| C17 | `func_808011E0_sumultiscore` | r card, anchors | for kind 5: `func_8001210C(8)` only when highlighted; `func_800B8C98(0)`, `func_800B8C8C(alpha)`, `func_800B80D0`, the label's string; then for every kind `func_800B8C98(3)`, `func_800B8C8C`, `func_800B80D0`, the score's string | the alpha times a constant is converted; cannot stop (a byte) | – | the label's alpha is halved by a shift when not highlighted or in the blink's off phase | – | the two strings as pointees | – |

No exception to O6 or O7. O9's inputs for the two orders that matter:
C8 with a flash of 3.0e9 (the timer's store is visible, then the stop),
C9 with a hold of 3.0e9 and layer 1.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| the board of 0x51C bytes inside the controller's block | game state of the controller | `Scoreboard` (T-B5) |
| `D_808014B0_sumultiscore` (eight words) | initialised data | `ScoreboardData::egg_pictures`, in `Minigames::data.scoreboard` |
| the format strings of C17 | literals of the code | code |

## 4. Types (ids T-B…)

Compiled in `workers/p5/g5c6/src/scoreboard.rs` (the declaration of
record, with every field's offset and rule). In brief:

```rust
pub const MAX_PLAYERS: usize = 4;  pub const MAX_CARDS: usize = 9;  pub const ANCHOR_COUNT: usize = 6;
pub struct CardKind(pub u8);       // T-B1 [O2]: POPUP 0, HEALTH 1 (P), CHARACTER_SCORE 2, EGGS 3, TIMED_PICTURE 4 (P),
                                   //            RESULT 5, BALLOONS 6, HOOPS 7, CHARACTER_POINTS 8
pub struct ScreenPoint { pub x: u16, pub y: u16 }                       // T-B2
pub struct ScoreCard {             // T-B3, 0x20 bytes
    pub kind: CardKind, pub anchor: u8, pub picture: i16, pub frame: u8, pub alpha: u8,
    pub layer: u8,                 // +0x06: the draw pass; 0 hides the card
    pub highlighted: u8,           // +0x07 [O1: the byte is written 1 and tested]
    pub score: i16, pub text_offset: [i8; 2], pub picture_offset: [i8; 2],
    pub picture_scale: f32, pub hold: f32, pub flash: f32, pub selection: i32,
}
pub struct PlayerCards { pub anchors: [ScreenPoint; 6], pub cards: [ScoreCard; 9], pub popup_for: i32 }  // T-B4, 0x13C
pub struct Scoreboard { pub card_count: i32, pub card_of_kind: [i32; 9],
                        pub players: [PlayerCards; 4], pub player_count: i32 }                         // T-B5, 0x51C
pub struct Scored { pub score: i32, pub who: i32 }                      // T-B6
pub enum ScoreOrder { HighestFirst, LowestFirst }                       // T-B7
pub struct Place { pub rank: i32, pub tied: bool }                      // T-B8
pub struct Ranking { pub places: [Place; 4], pub winner: Option<usize> } // T-B9 [O4, O6]
pub struct ScoreboardData { pub egg_pictures: [i32; 8] }                // T-B10
```

- `popup_for` is the kind as a word, 0 for none (the popup's own kind is
  0, so the original's one test serves both) [O4]: it stays the integer,
  read through `Scoreboard`'s helpers.
- `highlighted` stays a byte [O1 would allow `bool`: one writer stores 1,
  the reader tests it; it is a byte of a block the controllers' adapters
  map, and nothing else needs it typed]: **decided as `u8`**, preferred.
- The two bytes at +0x0E of a card and the board's bytes no field names
  are not fields (the adapter keeps them).
- `Scoreboard` is `Copy` (plain data); `Default` is the zeroed block.
- Catalogue: `Scoreboard`, `PlayerCards`, `ScoreCard` (origin
  `su/multiscore.c`; aliases `MultiScore`, `MultiScoreCardRow`,
  `MultiScoreCard`, `MultiScoreDrawItem`, `MultiScoreState1436`,
  `ScorePlayer`, `ScoreEntry`: the TU's nine views of the same block),
  `CardKind`, `Ranking`, `Place`, `Scored`, `ScoreOrder`.

## 5. Functions (ids F-B…)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-B1 | `sumultiscore_entrypoint_0`, `_1` | `sort_scores(entries: &mut [Scored], order: ScoreOrder)` | merged: the two differ in the comparison's direction | C1 | fixed |
| F-B2 | `func_80800140_sumultiscore` | `places_of_sorted(sorted: &[i32]) -> [Place; MAX_PLAYERS]` (private) | ported [O6] | C2 | fixed |
| F-B3 | `sumultiscore_entrypoint_2` | `rank<W: ScoreboardServices>(world, scores: &[i32; MAX_PLAYERS], count: usize, ascending: bool) -> Ranking` | ported [O6: the two out arrays and the return in one value] | C3 | fixed |
| F-B4 | `sumultiscore_entrypoint_3` | `set_up<W>(world, board: &mut Scoreboard)` | ported | C4 | fixed |
| F-B5 | `sumultiscore_entrypoint_4` | `add_card<W>(world, board, kind: CardKind, anchor: u8, layer: u8)` | ported | C5 | fixed |
| F-B6 | `func_80801340_sumultiscore` | `use_character_picture<W>(world, card: &mut ScoreCard, player: i32)` (private) | ported | C6 | fixed |
| F-B7 | `sumultiscore_entrypoint_5` | `show_popup<W>(world, board, player: i32, kind: CardKind, selection: i32)` | ported | C7 | fixed |
| F-B8 | `sumultiscore_entrypoint_6` | `update<W>(world, board)` | ported | C8 | fixed |
| F-B9 | `func_80800BFC_sumultiscore` | `update_popup<W>(world, board, player: i32, card: usize)` (private) | ported | C9 | fixed |
| F-B10 | `func_80800D24_sumultiscore` | `update_health<W>(…)` (private) | ported | C10 | fixed (the name: P) |
| F-B11 | `func_80800D54_sumultiscore`, `func_80800E84_sumultiscore` | – | dropped: empty; the update's `match` has an arm for each kind that does nothing, with the alias in a comment. Proposed mapping target `none::matching_artifact` (stage F's precedent) | C13 | fixed |
| F-B12 | `func_80800D64_sumultiscore` | `update_eggs<W>(…)` (private) | ported | C11 | fixed |
| F-B13 | `func_80800DD0_sumultiscore` | `update_timed_picture<W>(…)` (private) | ported | C12 | fixed (the name: P) |
| F-B14 | `sumultiscore_entrypoint_7` | `Scoreboard::add_score(&mut self, player: i32, kind: CardKind, points: i32)` | ported | C14 | fixed |
| F-B15 | `sumultiscore_entrypoint_8` | `Scoreboard::score(&self, player, kind) -> i16` | ported | C14 | fixed |
| F-B16 | `sumultiscore_entrypoint_9` | `Scoreboard::set_score(&mut self, player, kind, score: u32)` | ported | C14 | fixed |
| F-B17 | `sumultiscore_entrypoint_10` | `Scoreboard::highlight_result(&mut self, player)` | ported | C14 | fixed |
| F-B18 | `sumultiscore_entrypoint_11` | `Scoreboard::flash(&mut self, player, kind, seconds: f32)` | ported | C14 | fixed |
| F-B19 | `sumultiscore_entrypoint_12` | `draw<W>(world, board, gfx: &mut DisplayList, layer: i32)` | ported | C15 | fixed |
| F-B20 | `func_80801160_sumultiscore` | `draw_picture<W>(world, anchors, card: &ScoreCard, gfx)` (private) | ported | C16 | fixed |
| F-B21 | `func_808011E0_sumultiscore` | `draw_text<W>(world, anchors, card, player: i32, gfx)` (private) | ported | C17 | fixed |
| F-B22 | – | `Scoreboard::card(&self, player, kind) -> &ScoreCard`, `card_mut` | helper of C14, C7, C9 (the lookup through `card_of_kind`, six times) | – | preferred |
| F-B23 | – (the shooter's raw store, `multiplayer_fps.md` C11) | `Scoreboard::set_card_layer(&mut self, player: i32, kind: CardKind, layer: u8)`: the player's card of the kind gets the layer (through `card_of_kind`, as F-B22) | helper for 5c-11 (P1-05, Q-5c11-11 (a)) | – | fixed |

23 originals: 19 ported, 2 merged into one (F-B1), 2 dropped (F-B11).
Contracts: `rank` panics for a count outside 2 to 4; `add_card` panics
when the player's nine cards are used (R-4.11: the original writes beyond
the cards; a G finding, unreachable with the game's set-ups of at most
six) and for a kind above 8; `Scoreboard`'s methods panic for a player or
kind outside the board. `set_score` also starts the timed picture's hold
(1.0) when the kind is 4.

F-B23 panics as the other methods for a player or kind outside the
board (P1-05: the board's owner writes its fields).

**How a controller calls them (plan check 5c-6).** Directly, as
`scoreboard::rank(world, &scores, count, ascending)`, `set_up`, `add_card`,
`show_popup`, `update`, `draw`: the controller's services trait takes
`ScoreboardServices` as a supertrait (as the sub game, U2 §5); R-local:
the controller copies `Scoreboard` out of its block and stores it back.
There are no `MinigameWorld` methods `rank_scores` or `scoreboard_*`.
A controller calls `Scoreboard`'s methods and `sort_scores` directly
(they touch no world).

**Bundle → narrow trait:** `ScoreboardServices: MinigameState` (the egg
pictures are `Minigames::data.scoreboard`; `rank` calls U1's
`set_tournament_ascending` and `set_tournament_score` directly), one
method per callee below whose bound lies outside it. The list it
replaces: `MinigameState + SessionWorld + CameraWorld + GfxWorld +
PlayerWorld + VitalsWorld + UiWorld + SpriteWorld + EngineWorld`.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Every
callee is on main (paths below `bt_game_core` unless a crate is named):

- `func_800D3948` `multiplayer_active` → `session::SessionWorld::in_multiplayer`; `_gcstatusDll_entrypoint_11` → `SessionWorld::player_count(&mut self) -> i32`; `_gcstatusDll_entrypoint_13` → `SessionWorld::character_of(&mut self, player: i32) -> i32`.
- `func_800A940C` `CameraWorld::pane_of_player` → `subsystems::camera::views::ViewSlots::pane(&self, slot: usize) -> i32`.
- `func_800A8A04` `GfxWorld::pane_rect` → `bt_render::gfx::split_screen`'s `pane_rect(&self, pool: &ViewportPool, pane: usize) -> ScreenRect` (the four out-parameters are the rectangle's fields).
- `_badeathmatch_entrypoint_6` → `actors::player::abilities::deathmatch_ammo`'s `shown_egg(&self) -> EggKind`; `_badeathmatch_entrypoint_9` → `deathmatch_count(world, …)` (`W: DeathmatchBounds`); `func_800F53D0` → `actors::player::party::roster`'s `Players::get(slot) -> Option<&Player<W>>`.
- `func_800F5578` → `actors::player::vitals::health(world, player: PlayerSlot) -> i32`.
- `_fxdialog_entrypoint_1`, `_2`, `_4` → `subsystems::ui::screen_draw`: `DialogPictures::set_origin(x, y)`, `DialogPictures::set_scale(scale)`, `draw_dialog_sprite(world, …)` (`W: DialogPictureBounds`).
- `func_800D8FF8` → `bt_core::time`'s `delta(&self) -> f32`; `func_8001210C` → `bt_core::time`'s `masked(&self, mask: i32) -> i32`; `func_800F1418` → `bt_core::math::scalar::min_i32`.
- The bitmap font (`func_800B8C98`, `func_800B8C8C`, `func_800B80D0` and the rest of C15/C17) → `bt_render::sprite::bitmap_font`: `set_font`, `set_alpha`, `set_color_command(&self, list: &mut DisplayList)`, and the reset, begin, end and print of the same module.

## 6. The cut

One file, `subsystems/minigame/scoreboard.rs`, in this order: the types;
the board's methods (F-B14 to F-B18, F-B22, F-B23); ranking (F-B1 to F-B3);
set-up (F-B4 to F-B7); update (F-B8 to F-B13); draw (F-B19 to F-B21).

- **`add_card` (64 lines of C):** the common fields first, then a `match`
  on the kind that sets picture, scale and offsets; no helper beyond
  F-B6. The pictures' ids and scales are literals of the code: named
  constants of the file (`BALLOON_PICTURE`, …).
- **`update` (50 lines):** the two loops, the flash, then `match
  card.kind` with one arm per kind that has an update and the arms of
  F-B11; a kind without a case does nothing.
- **Repeated blocks:** "the phase of a timer as an alpha" occurs in C8
  (cosine) and C9 (sine): two different functions, no helper [O7: the
  conversion follows the timer's store in both]. The lookup of a card by
  kind is F-B22.

## 7. Idioms

- C1 is a stable sort: `sort_by` with the comparison of the scores alone
  (equal scores keep their order, as the insertion sort's strict
  comparison does). The order claim is in the function's doc.
- C2: "a score equal to the one before shares its rank and marks both as
  tied; otherwise the rank is the position plus one".
- C3's `winner`: `None` when the first two sorted ranks are equal.
- C4's anchors are six points computed from the pane's rectangle; build
  the six as an array literal in the original's order of stores.
- C8 and C9 walk cards by index and look the card up again after the
  kind's update (the popup's update writes another card of the same
  player).
- C9's hand-back goes through `card_of_kind[popup_for]`, which for 0 is
  the popup itself.
- C12 is two exclusive branches: the hold runs (fade in, 0x20 a frame up
  to 0xFF) or it does not (fade out by 0x20 down to at most 0x20, then
  the layer is cleared).
- C17: the label and the number are formatted with `format!` (the
  original's two `sprintf` calls); the texts are code.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| board +0x000, +0x004, +0x028, +0x518 | `card_count`, `card_of_kind`, `players`, `player_count` |
| row +0x00, +0x18, +0x138 (`owner`) | `anchors`, `cards`, `popup_for` |
| card: `type`/`pos_index`, `icon`/`sprite`/`sound`, `visible`/`unk_4`, `finished`/`unk_5`, `value`/`unk6`, +7, `score`, `offset`, `adjustment`, `amount`/`duration`/`unk_10`, `progress`, +0x18/`unk1C`, `selection` | `anchor`, `picture`, `frame`, `alpha`, `layer`, `highlighted`, `score`, `text_offset`, `picture_offset`, `picture_scale`, `hold`, `flash`, `selection` |
| the entry points | §5 |

Vocabulary: the **scoreboard**, a **card** (5-0 N19), a card's **kind**,
its **anchor** (one of six places of a pane), the **popup**, a draw
**layer**, a **ranking** and a player's **place**.

## 9. For the specification and the adapter

- The board is a struct input of 0x51C bytes: `card_count` 0 to 9,
  `card_of_kind` entries 0 to 8, `player_count` 0 to 4, `popup_for` 0 to
  8; per card the kind's specials 0 to 9 and 0xFF, `layer` 0, 1, 2,
  `highlighted` 0, 1, 2, the three floats with the bands below.
- Timers: `flash` and `hold` at 0, just above 0, at the frame's delta,
  just above it, 3.0e9 (O9); the phase's fraction at 0, 0.25, 0.5 (the
  cosine's and the sine's zeros).
- C12: alpha 0x20, 0x21, 0xDE, 0xDF, 0xFF with the hold running and not.
- C3: all orders of two to four scores with ties in every position
  (specials: equal first two, equal last two, all equal), both
  directions; the session's player count 0 to 4 against a count of 2
  to 4.
- C4: pane rectangles through the stub's four out-parameters, with sums
  beyond 16 bits.
- Stubs as §2; the egg's count and the health as drawn values; the
  character as a value of 0 to 6 (the five cases and two defaults).
- Draw: the font's and the dialog pictures' functions are stubs with
  their arguments logged (the strings as pointees `u8[16]`).
- Unit tests: `sort_scores` against a hand-written insertion sort over
  all inputs of four small values; `add_card` on a full player.
- Nothing the runner cannot express.

## 10. Considered and rejected

- **The board as module state:** Q-5c6-1.
- **`Vec<ScoreCard>` per player:** the cards are a fixed array inside a
  block the adapter maps byte for byte; `card_count` is shared by all
  players.
- **An enum with payload per card kind:** the kinds share every field,
  the popup copies fields from another kind's card, and the update has
  no case for some kinds [O2, O3].
- **Two sort functions:** they differ in one comparison; one function
  with `ScoreOrder` and both aliases (PORTING_GUIDE §6.7's thin wrappers).
- **`rank` writing through two `&mut` arrays:** no stop point lies
  between the stores [O6].
- **`highlighted: bool`:** see §4 (preferred `u8`).
- **`update` and `draw` as methods of `Scoreboard` taking the world:**
  the world functions follow the module's free-function pattern;
  methods are kept for what touches only the board.

## 11. Open questions

Q-5c6-1 (the board's home), Q-5c6-8 (the narrowed domains), Q-5c6-9
(`HEALTH`, `TIMED_PICTURE`) of `minigame.md`. The plan check's Q-PC6-7
(the direct API; in `minigame.md` §11): **Answered (provisional,
D-W5-83, 2026-12-22):** confirmed as applied: the controllers call §5's
functions directly over `ScoreboardServices`.

## 12. Checks

- [x] All 23 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled; O9's inputs named.
- [x] Thresholds: the timers' bands, C12's alpha bands (§9).
- [x] Tables: the egg pictures are read by value; no pointer kept.
- [x] Sets, flags, sentinels cite O1, O2, O4.
- [x] No `&mut` output; `rank` returns [O6].
- [x] No duplicate type (grep as U1; `ScreenPoint` is two `u16`: the
      crates' screen rectangles are `i32` and are not this pair).
- [x] No function over 80 lines; at most five parameters.
- [x] Repeated blocks: F-B22; the two phase-to-alpha blocks differ.
- [x] Names, ROM content, no values, bodies or C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: what kinds 1 and 4 show on screen (their only user is
      the shooter, 5c-11); the session's range of characters.
