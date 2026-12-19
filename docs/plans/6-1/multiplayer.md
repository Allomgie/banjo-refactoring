# Plan: bt_game::session::multiplayer (from overlays/gc/statusDll.c; decomp dd255b2)

Shared questions and the group report: `session.md`.

## 1. Summary

The multiplayer set-up (N7, 6-0 T11, `D_8012B400`): the map of the match,
the number of joined players, each player's character and team, the game
kind, the designated player, the time limit, the score limit and the
weapon set. Defaults at boot; setters for the game select (6-2); getters
for the first-person combat (4c), the minigames and score (5c), the
radar and the game select. One getter answers 1 outside the multiplayer
level; one answers whether the game kind needs the match mode of the
first-person combat. Shape: plain functions over `Session::multiplayer`;
the defaults' per-player rows are ROM content.

## 2. Contract (ids C-M…)

"MS" is `Session::multiplayer`. No stop points, no wraps (every row).
Every setter stores the low byte of its `s32` argument [O2]; every getter
widens a byte to `i32` without sign (the weapon set reads the byte as
signed and converts it back to unsigned: the same value).

| C | Original → callers | r / w | Calls | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-M0 | ep0 → `main_loop::boot` | w MS (joined players, the four characters and teams from the ROM rows, game kind, time limit, score limit, weapon set, map) | C-M3, C-M6 per player, in player order | – | – | the defaults are code literals and the ROM rows (T-M2); store order as the original (O7) |
| C-M1 | ep1 → 4b map load (`SessionWorld::set_status_map`) | w MS.map | – | the word | maps | – |
| C-M2 | ep2 → 6-2 | w MS.joined_players | – | low byte | 1..4 | – |
| C-M3 | ep3 → 6-2, 4c first person (`set_match_status`), C-M0 | w MS.characters[player] | – | low byte | player 0..3 | an index outside 0..3 writes the next field in the original (§9) |
| C-M4 | ep4 → 6-2 | w MS.game_kind | – | low byte | kinds | – |
| C-M5 | ep5 → 6-2 | w MS.designated_player | – | low byte | players | `int` without return: unit |
| C-M6 | ep6 → 6-2, C-M0 | w MS.teams[player] | – | low byte | player 0..3 | as C-M3 |
| C-M7 | ep7 → 6-2 | w MS.time_limit | – | low byte | minutes | `int` without return: unit |
| C-M8 | ep8 → 6-2 | w MS.score_limit | – | low byte | – | – |
| C-M9 | ep9 → 6-2 | w MS.weapon_set | – | low byte | – | `int` without return: unit |
| C-M10 | ep10 → 6-2 | r MS.joined_players | – | byte | – | – |
| C-M11 | ep11 → many (`player_count`) | r MS.joined_players; r level (4b) | – | – | – | 1 unless the level is the multiplayer level (a code literal, 4b's `LevelId`) |
| C-M12 | ep12 → none | r MS.map | – | the word | – | kept (§6.8) |
| C-M13 | ep13 → 6-2, 4c, 5c | r MS.characters[player] | – | byte | player 0..3 | – |
| C-M14 | ep14 → 6-2, 4c combat, C-M20 | r MS.game_kind | – | byte | – | – |
| C-M15 | ep15 → 6-2, 4c combat | r MS.designated_player | – | byte | – | – |
| C-M16 | ep16 → 6-2, 5c, radar | r MS.teams[player] | – | byte | player 0..3 | – |
| C-M17 | ep17 → 6-2, 5c | r MS.time_limit | – | byte | – | – |
| C-M18 | ep18 → 6-2, 5c | r MS.score_limit | – | byte | – | – |
| C-M19 | ep19 → 6-2, 5c | r MS.weapon_set | – | byte | – | – |
| C-M20 | ep20 → 4c combat (`match_mode`) | r play mode (C-S8), MS.game_kind | `in_multiplayer`, C-M14 | – | – | 1 for two game kinds in multiplayer, else 0 |

**Exceptions.** O6, O9: none. O7: C-M0's stores. [D]: none. Player
indices: the original indexes a byte array without a check; the port
indexes `[u8; 4]` and panics outside 0..3 (fixed, T-M1): no caller found
passes another index (the callers loop over the joined players or pass a
player slot).

## 3. State

| Original | Rust | Rule |
|---|---|---|
| `D_8012B400` +0x00 (word) | `MultiplayerSetup::map: MapId` | 6-0; the word's low halfword (maps fit) |
| +0x04 | `joined_players: u8` | O2 |
| +0x05..+0x08 | `characters: [u8; 4]` | O2, T-M1 |
| +0x09 | `game_kind: u8` | O2; Q-61-6 |
| +0x0A..+0x0D | `teams: [u8; 4]` | O2 |
| +0x0E | `designated_player: u8` | O2 |
| +0x0F, +0x10, +0x11 | `time_limit`, `score_limit`, `weapon_set: u8` | O2 |
| `D_80800230` (four rows of character and team) | `SessionData::multiplayer_defaults: [PlayerDefaults; 4]` | K6 (T-M2) |

## 4. Types

```rust
/// T11 [fixed, 6-0].
pub struct MultiplayerSetup {
    pub map: MapId,
    pub joined_players: u8,
    pub characters: [u8; 4],
    pub game_kind: u8,
    pub teams: [u8; 4],
    pub designated_player: u8,
    pub time_limit: u8,
    pub score_limit: u8,
    pub weapon_set: u8,
}

/// T-M2 [fixed: ROM rows, K6]. A player's default character and team.
pub struct PlayerDefaults { pub character: u8, pub team: u8 }
```

- **T-M1 [fixed].** Player indices are `usize` inside the module; the
  public functions take the original's `i32` and convert it (a negative
  or too large index panics: see §2).
- **The map word [fixed].** The setter stores an `s32`, the getter
  returns it; `MapId(u16)` (4b) holds every map. The adapter maps the
  word's value to `MapId`; a case with a value above 16 bits is outside
  the domain.

## 5. Functions

| F | Original | Rust item | Trait | C |
|---|---|---|---|---|
| F-M0 | ep0 | `set_defaults` | F3 `set_multiplayer_defaults` (R-up) | C-M0 |
| F-M1 | ep1 | `set_status_map` | F2 (committed) | C-M1 |
| F-M2..F-M9 | ep2..ep9 | `set_joined_player_count`, `set_character`, `set_game_kind`, `set_designated_player`, `set_team`, `set_time_limit`, `set_score_limit`, `set_weapon_set` | F3 (6-0) | C-M2..C-M9 |
| F-M10 | ep10 | `joined_player_count` | F2 | C-M10 |
| F-M11 | ep11 | `player_count` | F2 (committed) | C-M11 |
| F-M12 | ep12 | `status_map` | F3 (6-0; Q-61-7) | C-M12 |
| F-M13..F-M19 | ep13..ep19 | `character_of`, `game_kind`, `designated_player`, `team_of`, `time_limit`, `score_limit`, `weapon_set` | F2 | C-M13..C-M19 |
| F-M20 | ep20 | `match_mode` | F2 | C-M20 |

21 functions, all ported one to one; none merged, split, deferred or
dropped. All fixed.

```rust
pub fn set_defaults<W: SessionState>(world: &mut W);
pub fn set_status_map<W: SessionState>(world: &mut W, map: MapId);
pub fn set_joined_player_count<W: SessionState>(world: &mut W, count: i32);
pub fn set_character<W: SessionState>(world: &mut W, player: i32, character: i32);
pub fn set_game_kind<W: SessionState>(world: &mut W, kind: i32);
pub fn set_designated_player<W: SessionState>(world: &mut W, player: i32);
pub fn set_team<W: SessionState>(world: &mut W, player: i32, team: i32);
pub fn set_time_limit<W: SessionState>(world: &mut W, minutes: i32);
pub fn set_score_limit<W: SessionState>(world: &mut W, score: i32);
pub fn set_weapon_set<W: SessionState>(world: &mut W, set: i32);
pub fn joined_player_count<W: SessionState>(world: &W) -> i32;
pub fn player_count<W: SessionState + ManagerWorld>(world: &W) -> i32;
pub fn status_map<W: SessionState>(world: &W) -> MapId;
pub fn character_of<W: SessionState>(world: &W, player: i32) -> i32;
pub fn game_kind<W: SessionState>(world: &W) -> i32;
pub fn designated_player<W: SessionState>(world: &W) -> i32;
pub fn team_of<W: SessionState>(world: &W, player: i32) -> i32;
pub fn time_limit<W: SessionState>(world: &W) -> i32;
pub fn score_limit<W: SessionState>(world: &W) -> i32;
pub fn weapon_set<W: SessionState>(world: &W) -> i32;
pub fn match_mode<W: SessionState + SessionWorld>(world: &mut W) -> i32;
```

C-M20 reaches the play mode through `SessionWorld::in_multiplayer` (a
module boundary: the root's function) and the game kind directly (its
own module).

## 6. The cut

One file `session/multiplayer.rs`. No long function; C-M0's loop over
the four players is a loop over the ROM rows in player order.

## 7. Idioms

- C-M20's switch has arms for kinds that answer 0 and two that answer 1;
  the port is one comparison with the two kinds (the other arms do the
  same as no arm). [preferred]
- C-M14's odd index arithmetic in the C computes the game kind's offset;
  it is a plain field read.

## 8. Names

| Original | Name |
|---|---|
| `D_8012B400` | `MultiplayerSetup` (N7) |
| `D_80800230` | `SessionData::multiplayer_defaults`, `PlayerDefaults` |
| ep0..ep20 | §5 (6-0's names; ep0 `set_defaults`) |

## 9. For the specification and the adapter

- **Layout:** MS ↔ `D_8012B400` (the TU addresses it as `D_8012B3FC` + 4,
  6-0 T11); the ROM rows read by the adapter.
- **Raw values:** every byte 0..255 (the setters truncate: give values
  above 255 and negative ones); player index 0..3 only (T-M1); C-M11's
  level: the multiplayer level, one other, and 0; C-M20: game kinds 0..7
  with play mode multiplayer and not.
- **Stubs:** C-M20's `in_multiplayer` (bool), `ManagerWorld::current_
  level` for C-M11 (or the level byte `D_8012762C` as case state).
- **Unit tests only:** `status_map` (no caller).

## 10. Considered and rejected

- `game_kind` as an enum: the meaning of the values is not in this TU
  (Q-61-6), and the field stores what it gets (O2).
- `match_mode() -> bool` (it answers 0 or 1): 6-0 F2 and the committed
  `CombatServices::match_mode` use `i32`.
- Checking the player index and ignoring bad ones: the original writes
  beyond the array; no caller does, a panic is the port's guard.
- `time_limit` in seconds or as an `Option` (0 = none): the readers take
  the byte as it is.

## 11. Open questions

- **Q-61-6 (game kinds).** The game kinds are bytes that the game select
  sets from its menu; two of them switch the first-person combat's match
  mode. The C of this TU gives no meaning. Options: (a) leave `u8` raw
  and let 6-2 name the kinds as constants from its menu; (b) a newtype
  `GameKind(u8)` now with constants named by 6-2. Recommendation: (b),
  declared by 6-2 with the names, this module and 4c's `CombatServices`
  keep their `i32` getters. Meanwhile (a).
  **Answered (2026-12-19):** (b): `GameKind(u8)`, declared by 6-2 with the names (Q-62-2); 4c's `CombatServices` keeps its `i32` getters.
- **Q-61-7 (against 6-0 F3: `status_map`).** `_gcstatusDll_entrypoint_12`
  has no caller. Options: (a) keep it as an F3 method (6-0); (b) a free
  function only (§6.8). Recommendation: (b). Meanwhile (a).
  **Answered (2026-12-19):** (b), a free function only (checked: the stub has no caller in the decomp).

## 12. Checks

- [x] 21 functions read, each once.
- [x] Stops/wraps none.
- [x] Bands: C-M11's level, C-M20's kinds (§9).
- [x] O14: the defaults are rows.
- [x] O2 for every byte.
- [x] No `&mut` output.
- [x] No duplicate type (`MapId`, `LevelId` from 4b).
- [x] No values, bodies or quoted C.
- [x] Declarations compiled (group report).
- Not checked: the 5c callers' argument ranges beyond the scripts' list
  of caller files.
