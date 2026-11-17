# Plan: `actors::framework::player_sense` (from `core2/1EE5DF0.c`, the framework's 38 functions; decomp `dd255b2`)

Read `damage_targets.md` §0 first: the group's files, flag views (§0.1),
up-calls (§0.2) and the questions against the interface plan (§0.4).

## 1. Summary

What the actors know of the players. Once a frame the main player's
position and four words are copied (`refresh_player_sense`); most
questions of the kinds are answered from that copy without an up-call
(is the player within a sphere, cylinder or circle; yaw and pitch to the
player; is the player inside my territory). A second family asks the
party directly, for every slot (players within a radius, the nearest
player in a cone, the player a segment crosses, where a player will be).

Shape: one state struct `PlayerSense` in `Framework`; the range tests
are methods on it; questions about one actor are free functions over
`&Framework` and the actor's index; questions that reach the party take
the world with `PlayerWorld`. The eight functions of the TU that push
players out of an actor (`func_8010C788` to `func_8010C964`,
`func_8010D690`, `func_8010D6E0`) are `subsystems::physics` by the
mapping and not planned here.

## 2. Contract (ids C…)

"Sense" is `Framework::player_sense`. Unless a row says otherwise: no
stop point, no wrap, no random draw. Float comparisons are the
original's (R-4.5a); the ported `bt_core` functions run under `allow`.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values | Domain, specials; adapter |
|---|---|---|---|---|---|
| C1 | `func_8010D1E8`; the manager (2), `1E7F4D0` | writes the sense's first five fields | `player_position`, `main_player_present`, `main_player_noticeable`, `main_player_transformation`, `main_player_movement_class` | the two words are stored as their low 16 bits [O1] | stubs return any word, specials 0, 1, 0x10000 (low half 0) |
| C2 | `func_8010D23C`, `func_8010D248`, `func_8010D278`, `func_8010D284` | one field each | – | the halfwords are returned sign-extended | – |
| C3 | `func_8010D254`, 87 refs | position | – | – | by value [O6: a plain copy] |
| C4 | `func_8010CAC0`, `func_8010CB0C`, `func_8010CB84` (35, 14, 7 refs) | `present`, position | `is_point_in_sphere` / `_cylinder` / `_circle_xz` | false while `present == 0`; integer arguments are converted to float (no stop) | radius band: the distance equal to the radius, one ulp either side |
| C5 | `func_8010C9B0`, `func_8010C9FC`, `func_8010CA74` (44, 13, 8) | `noticeable`, position | as C4 | false while `noticeable == 0`; [D] C9B0 and CA74 return the callee's result (assembly: confirmed for C9B0) | as C4 |
| C6 | `func_8010C500`, 54 refs | actor +0x70, position | `zone_volume_at(position, group, volume)` only with a territory | true without a territory; the volume index is passed as it is (-1 when the field is 0) | groups 0 (none), 1, 127; volume field 0 |
| C7 | `func_8010C550`; `ch/newshovel` | actor +0x70 | with a territory: `player_position_of(slot)`, `zone_volume_at` | the original passes a fourth argument the callee does not read | – |
| C8 | `func_8010C5C0` (no caller in the game), `func_8010C668` (5) | actor +0x70, +0x08 (C5C0: the actor's height; C668: a point's), position | `zone_volume_at` only when both height tests hold | strict comparisons | heights equal to each bound |
| C9 | `func_8010C710` (8) | actor position, sense position | `subtract`, `dot` | **Stop:** the squared distance is converted to an integer (stops from 2^31, a distance of about 46341) | specials: the actor 46340 and 46342 from the player |
| C10 | `func_8010C754` (7) | as C9 | C9, `sqrtf` | C9's stop; the root of the integer is truncated (no stop) | [D] the actor is passed through to C9 (assembly) |
| C11 | `func_8010CD28` (56) | positions | `yaw_between_points(actor, player)` | [D] the float result is the callee's (assembly) | – |
| C12 | `func_8010CD50` (19) | actor position | `player_position_of(slot)`, `yaw_between_points` | as C11 | – |
| C13 | `func_8010CE28` (7) | positions | `pitch_and_yaw_between_points` | the pitch is replaced by 360 minus itself; two floats are written | by value: (pitch, yaw) [O6] |
| C14 | `func_8010CD88` (4) | actor rotation (pitch, yaw) | C13, `normalize_degrees_signed`, `abs_f32` twice | the yaw test is evaluated first, then the pitch | tolerances equal to the differences |
| C15 | `func_8010CE70` (8) | sense position | group 1's `turn_towards_and_animate(actor, max_step as f32, animation, &position)` | `max_step` is an integer; the result is dropped | – |
| C16 | `func_8010CEAC` (8) | writes actor +0x54 (`target_yaw`, group 1's) | C22, group 1's `yaw_towards`, the store, group 1's `turn_yaw` with the three constants of the code | the store lies before `turn_yaw` | – |
| C17 | `func_8010CBD0` (the TU only) | – | `player_position_of(slot)` | the body sphere: the position raised by a constant, a constant radius | – |
| C18 | `func_8010CC10` (6) | writes `in_range` (count, cursor, slots) | per index: `slot_count` (asked before every step), `is_present`, C17, `is_point_in_sphere` | count and cursor are cleared before the first up-call; more than eight hits write past the slots (R-4.11: the port panics; the roster has eight) | stub `slot_count` 8, special 0; all eight present |
| C19 | `func_8010CCE0`, `func_8010CCEC` (4, 7) | `in_range.cursor` | – | -1 when the cursor has reached the count [O4] | – |
| C20 | `func_8010CEF8` (4), `func_8010CFBC` (3) | actor position (CEF8) | `main_player`, `hit_sphere_count`, then per sphere `hit_sphere`, `spheres_overlap` | integers to float | count 0; the first and the last sphere hit |
| C21 | `func_8010D09C` (12), `func_8010D12C` (4) | – | the frame's delta (direct), `player_position_of`, `anchor_position(slot, PREVIOUS_POSITION)`, D12C: `anchor_position(slot, anchor)`; then `bt_core` vector steps | **Stop** (both): a frame delta of 0 makes the factor infinite, and a zero component of the move then stops in the scaling of a local (0 · ∞), before anything is stored | delta > 0 in the spec (the frame time never is 0 in play); [A] the port yields NaN where the console stops |
| C22 | `func_8010D600` (9) | `present` | `player_position` if present, else `camera_position` | [D] no result is used; the output is written by the callee | by value |
| C23 | `func_8010D640` (10, group 1 among them) | `present` | `in_cutscene` only if present; then `player_position` (present and no cutscene) or `camera_position` | as C22 | Q-g3-4 |
| C24 | `func_8010D290` (10) | – | `main_player`; if not -1: `is_present`, `has_transformation_in`; then slots 0 to 7 except the main one: `is_present`, `has_transformation_in` | -1 for none | main player -1, present / absent |
| C25 | `func_8010D350`; `ch/torpedo` | – | per index: `slot_count`, `is_present`, `player_position_of`, `segment_cylinder_intersection_shared_output` | the cylinder's height grows with every present player tested (the original adds to it in the loop) | skip -1 and 0..7 |
| C26 | `func_8010D490` (4) | – | `normalize_axis_and_cone_cosine`; per index: `slot_count`, `is_present`, `add_aim_offset(slot, &mut point)`, `subtract`, `length_squared`, `is_in_cone` only for a nearer player | the point handed to `add_aim_offset` is not initialised in the original (G: reported); the port hands in zero | the stub writes the point |
| C27 | `func_8010D5DC` (41: a hook the player's code is given) | – | `send_to_marker(marker, PLAYER_NOTICE, argument)` | the reply passes through | – |

Exceptions: none to O6 (every output is a plain copy or written after
the last operation that can stop). O7: the two helpers of §6 keep the
original's order of up-calls; nothing is stored between them.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80136F50` (position, two halfwords), `D_80136F60`, `D_80136F64` | game state, zero at the start | `PlayerSense`'s first five fields |
| `D_80136F68` (ten words), `D_80136F8C` (its tenth word, by another name) | game state | `PlayerSense::in_range` |

## 4. Types (ids T…)

```rust
// actors/player.rs (Q-4a-7; the 4c planner checks its form)
/// T1. A slot of the party's roster: the original's `int` [O5].
pub struct PlayerSlot(pub i32);
impl PlayerSlot {
    pub const NONE: PlayerSlot = PlayerSlot(-1);
    pub const COUNT: i32 = 8;              // the loops with a literal 8
    pub fn is_none(self) -> bool;
    pub fn all() -> impl Iterator<Item = PlayerSlot>; // 0..8, ascending
}

// actors/framework/player_sense.rs
/// T2 (T9 of the interface plan). All fields `pub` [O11].
pub struct PlayerSense {
    pub position: Vec3,          // D_80136F50
    pub present: i16,            // D_80136F5C [O1: the low half of a word]
    pub noticeable: i16,         // D_80136F5E [O1]
    pub transformation: i32,     // D_80136F60
    pub movement_class: i32,     // D_80136F64
    pub in_range: PlayersInRange,
}

/// T3. `D_80136F68`.
pub struct PlayersInRange {
    pub slots: [i32; PlayersInRange::ROOM], // the found slots, ascending
    pub count: i32,                         // word 8
    pub cursor: i32,                        // word 9 (`D_80136F8C`)
}
impl PlayersInRange {
    pub const ROOM: usize = 8;
    pub fn found(&self) -> impl Iterator<Item = PlayerSlot> + '_;
}

/// The anchor `predicted_position` reads as last frame's position.
pub const PREVIOUS_POSITION: i32 = 8;
```

`transformation` and `movement_class` stay words [O2]: the kinds compare
them with their own constants, and their types are 4c's. `Message` gets
`PLAYER_NOTICE` (C27's id; Q-g3-21). Catalogue: `PlayerSense` (origin
`D_80136F50`, alias `Bounds_80136F50`), `PlayersInRange` (`D_80136F68`),
`PlayerSlot`.

## 5. Functions (ids F…)

Methods on `PlayerSense` (`&self`) unless a signature shows otherwise;
`W` bounds are in the scratch crate (`player_sense.rs`).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_8010D1E8` | `refresh_player_sense<W: ActorWorld + PlayerWorld>(world)`; replaces `PendingFramework::refresh_player_sense` | ported | C1 |
| F2 | `func_8010D23C` | `present(&self) -> i16` | ported | C2 |
| F3 | `func_8010D248` | `noticeable(&self) -> i16` | ported | C2 |
| F4 | `func_8010D254` | `position(&self) -> Vec3`; replaces `PendingFramework::player_sense_position` | ported | C3 |
| F5 | `func_8010D278` | `transformation(&self) -> i32` | ported | C2 |
| F6 | `func_8010D284` | `movement_class(&self) -> i32` | ported | C2 |
| F7 | `func_8010CAC0` | `player_within(&self, centre: &Vec3, radius: u32) -> bool` (§5.4) | ported | C4 |
| F8 | `func_8010CB0C` | `player_within_cylinder(&self, centre: &Vec3, radius: i32, top: i32, bottom: i32) -> bool` | ported | C4 |
| F9 | `func_8010CB84` | `player_within_circle(&self, centre: &Vec3, radius: i32) -> bool` | ported | C4 |
| F10 | `func_8010C9B0` | `noticeable_player_within(&self, centre: &Vec3, radius: i32) -> bool` | ported | C5 |
| F11 | `func_8010C9FC` | `noticeable_player_within_cylinder(&self, centre: &Vec3, radius: i32, top: i32, bottom: i32) -> bool` | ported | C5 |
| F12 | `func_8010CA74` | `noticeable_player_within_circle(&self, centre: &Vec3, radius: i32) -> bool` | ported | C5 |
| F13 | `func_8010C500` | `player_in_territory<W>(world, actor: ActorIndex) -> bool` | ported | C6 |
| F14 | `func_8010C550` | `player_of_slot_in_territory<W>(world, actor: ActorIndex, slot: PlayerSlot) -> bool` | ported | C7 |
| F15 | `func_8010C5C0` | `player_in_territory_near_height<W>(world, actor: ActorIndex, range: f32) -> bool`; no caller in the game | ported | C8 |
| F16 | `func_8010C668` | `player_in_territory_between<W>(world, actor: ActorIndex, reference: &Vec3, above: f32, below: f32) -> bool` | ported | C8 |
| F17 | `func_8010C710` | `squared_distance_to_player(framework: &Framework, actor: ActorIndex) -> i32` | ported | C9 |
| F18 | `func_8010C754` | `distance_to_player(framework: &Framework, actor: ActorIndex) -> i32` | ported | C10 |
| F19 | `func_8010CD28` | `yaw_to_player(framework: &Framework, actor: ActorIndex) -> f32` | ported | C11 |
| F20 | `func_8010CD50` | `yaw_to_player_of<W>(world, actor: ActorIndex, slot: PlayerSlot) -> f32` | ported | C12 |
| F21 | `func_8010CE28` | `pitch_and_yaw_to_player(framework: &Framework, actor: ActorIndex) -> (f32, f32)` | ported | C13 |
| F22 | `func_8010CD88` | `faces_player(framework: &Framework, actor: ActorIndex, pitch_tolerance: f32, yaw_tolerance: f32) -> bool` | ported | C14 |
| F23 | `func_8010CE70` | `turn_to_player_and_animate<W>(world, actor: ActorIndex, max_step: i32, animation: Option<AnimationIndex>)` | ported | C15 |
| F24 | `func_8010CEAC` | `turn_yaw_to_player_or_camera<W>(world, actor: ActorIndex)` | ported | C16 |
| F25 | `func_8010CBD0` | `player_body_sphere<W: PlayerWorld>(world, slot: PlayerSlot) -> (Vec3, f32)` | ported | C17 |
| F26 | `func_8010CC10` | `collect_players_within<W: ActorWorld + PlayerWorld>(world, centre: &Vec3, radius: f32) -> i32` | ported | C18 |
| F27 | `func_8010CCE0` | `PlayersInRange::rewind(&mut self)` | ported | C19 |
| F28 | `func_8010CCEC` | `PlayersInRange::next_player(&mut self) -> Option<PlayerSlot>` | ported | C19 |
| F29 | `func_8010CEF8` | `player_touches_actor<W>(world, actor: ActorIndex, radius: i32) -> bool` | ported | C20 |
| F30 | `func_8010CFBC` | `player_touches_sphere<W: PlayerWorld>(world, centre: &Vec3, height_offset: i32, radius: i32) -> bool` | ported | C20 |
| F31 | `func_8010D09C` | `predicted_position<W>(world, slot: PlayerSlot, seconds: f32) -> Vec3` | ported | C21 |
| F32 | `func_8010D12C` | `predicted_anchor_position<W>(world, slot: PlayerSlot, seconds: f32, anchor: i32) -> Vec3` | ported | C21 |
| F33 | `func_8010D290` | `first_player_outside_transformations<W: PlayerWorld>(world, transformations: u32) -> Option<PlayerSlot>` | ported | C24 |
| F34 | `func_8010D350` | `player_crossed_by<W: PlayerWorld>(world, start: &Vec3, end: &Vec3, margin: f32, skip: Option<PlayerSlot>) -> Option<PlayerSlot>` | ported | C25 |
| F35 | `func_8010D490` | `nearest_player_in_cone<W: PlayerWorld>(world, origin: &Vec3, direction: &Vec3, length: f32, radius: f32, skip: Option<PlayerSlot>) -> Option<PlayerSlot>` | ported | C26 |
| F36 | `func_8010D5DC` | `forward_player_notice<W: ActorWorld>(world, marker: MarkerId, argument: i32) -> i32` | ported | C27 |
| F37 | `func_8010D600` | `player_or_camera_position<W>(world) -> Vec3` | ported | C22 |
| F38 | `func_8010D640` | `player_or_camera_position_in_play<W>(world) -> Vec3` | ported | C23 |

38 originals, 38 ported, all fixed. Private helpers (preferred):
`territory_holds(world, actor, point) -> bool` (the up-call with the
actor's group and volume; F13 to F16), `main_player_touches(world,
centre, radius) -> bool` (F29, F30), `position_and_lead(world, slot,
seconds) -> (Vec3, Vec3)` (F31, F32).

Results and parameters:

- F33 to F35 return `Option<PlayerSlot>` [O4]: -1 is their one "none",
  and the callers test it; `ch/newshovel` passes F33's result on without
  a test (it reads the roster at -1 in the original: reported with the
  kind in wave 5). `skip` is `Option<PlayerSlot>`: the original compares
  the loop's index with it, so every value outside the roster skips
  nobody [O5: the specification's domain is -1 and 0 to 7; a narrowing,
  Q-g3-22].
- F14, F20, F25 take the slot as it comes [O5].
- The six range tests keep integer radii [O5]: the kinds pass integer
  constants, also negative ones for a cylinder's lower bound; F7's `u32`
  is §5.4's (Q-g3-14).
- F23's `animation` is group 1's `Option<AnimationIndex>`; -1 is its
  "none".

## 6. The cut

One file, in the order of §1: the state and its refresh; the range
tests; territory; distances and angles; the party's slots; the position
the actors look at; F36. No function is over 40 lines. The six range
tests are six methods (copies that differ in the guard and the shape);
no helper hides the guard.

## 7. Idioms

- F26, F34, F35: the loops ask `slot_count` before every step, as the
  original's loop condition does; a `while` over an index, not a range
  taken once.
- F24: the up-calls of F37 come first, then group 1's `yaw_towards`, then
  the store of `target_yaw`, then `turn_yaw`.
- F34's `height` is one variable that grows in the loop; keep it outside
  the loop's body and say so.
- F33: `PlayerSlot::all()` for the second loop, skipping the main slot.
- F28 advances the cursor only when it hands out a slot.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80136F5C` ("active" in the decompilation) | `present`: the main player is in play (`func_800F6438` of the main slot) |
| `D_80136F5E` ("ok") | `noticeable`: `func_800F6478`: present and none of the conditions that hide a player from the actors |
| `D_80136F64` | `movement_class` (`func_800F3ED0`: a class 0 to 0x10 of the player's movement state) |
| `D_80136F68` | `in_range` |
| `func_800F5A2C`'s second argument | an **anchor** of the player (8: the last frame's position) |
| the mapping's "zone / section" of actor +0x70 | **territory group / volume** (N20: confirmed, Q-4a-8) |

Q-4a-8: `core2/1EE5DF0.c` and the route helpers pass the same two
fields to the same list of `world::spatial` (list 0 of the zone bounds:
groups of upright cylinders); N20's names hold.

## 9. For the specification and the adapter

- State words: the five globals of §3 as one block or five words;
  `D_80136F68` as `i32[10]`.
- O1 fields: `present`, `noticeable` with 0, 1, -1, 0x7FFF.
- Stubs per row of §2, in that order; `random_bool` for `is_present`,
  `has_transformation_in`, `in_cutscene`; `hit_sphere` and
  `add_aim_offset` write an out-parameter (I16).
- Thresholds: C4 / C5 (the radius, the cylinder's two heights), C8 (the
  two height bounds), C14 (the two tolerances), C18 (radius plus the
  body's radius), C20 (the sum of the radii), C26 (the cone's length and
  cosine; "nearer than the best"): the value on the bound and one ulp
  either side.
- Stops: C9 (specials of its row), C21 (excluded by the domain, [A]).
- Unit tests: `PlayersInRange::found` after a query; F28 at the end; the
  panic of C18 beyond eight.
- The manager's specifications (stage F) move `func_8010D1E8` and
  `func_8010D254` from `stubs` to `allow`.

## 10. Considered and rejected

- **`bool` for `present` and `noticeable`:** the refresh stores the low
  half of a word, and two getters return it as a number [O1].
- **An iterator instead of `rewind` / `next_player`:** the cursor is a
  global the oracle compares, and kinds keep it across calls;
  `found()` is the iterator for new code.
- **One range test with a shape enum:** six entry points with two guards
  and three shapes; the kinds call them by name about 120 times, and a
  parameter would hide the guard (REVIEW_CRITERIA §5, copies that
  differ).
- **`Option<Vec3>` for F38** (the interface plan's row): Q-g3-4.
- **A `PlayerSnapshot` passed to actor updates** (the mapping's note):
  the kinds reach it through `Framework`, as every other state (T13).

## 11. Open questions

Against the interface plan: Q-g3-4, 5, 14 (§0.4 of `damage_targets.md`).

- **Q-g3-21. Message 0x32** (F36 sends it; the player's code calls F36
  as a hook it was given with a marker). Kinds handle it beside the
  dialog's messages. Assumed name: `PLAYER_NOTICE`; the meaning comes
  with 4c.
- **Q-g3-22. Narrowed domains [O5]:** `skip` of F34 and F35 to -1 and
  the eight slots; the stub of `slot_count` to at most 8 (C18's room).
  Recommended: accept.
- **Q-g3-23. The names of the `PlayerWorld` methods** are from the
  wrappers' bodies, not from the party's code; the 4c planner checks
  them (in particular `main_player_noticeable`, `standing_on`,
  `add_aim_offset`, `can_interact`).

## 12. Checks

- [x] All 38 functions read in full; each once in §5. The eight physics
      functions of the TU are named as out of scope.
- [x] Stop points and wraps: C9, C10, C21; the rest checked "none".
- [x] Thresholds listed (§9).
- [x] No pointer into a table.
- [x] Flags, sentinels: O1 (two halfwords), O4 (F28, F33 to F35), O5.
- [x] No `&mut` output.
- [x] Grep for existing types: `PlayerSlot`, `PlayerSense`, `Slot`,
      `Transformation` in the crates and `types.toml`: none.
- [x] One representation: slots are `PlayerSlot` in every signature; the
      stored words of `in_range.slots` are `i32` (the adapter's bytes),
      read through `found()`.
- [x] Declarations compile (`workers/p4a/g3/src/player_sense.rs`,
      `player.rs`).
- [ ] Not checked: the [D] results of `func_8010CA74`, `func_8010CD50`
      against the assembly (their twins C9B0 and CD28 were); whether a
      kind keeps F21's two floats in a larger buffer.
