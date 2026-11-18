# Plan: bt_game_core::subsystems::combat::homing (from overlays/su/missilehome.c, decomp dd255b2)

Group-wide questions: `combat.md` §11. Progress note: top of `combat.md`.

## 1. Summary

A projectile's homing: a record of 0x14 bytes that the stinger, the
torpedo and the eggs keep inside their own state (T22, R-object). Each
frame the holder asks for a target (an actor of a kind in a cone, through
the actor's link; or, on maps with option 0x4000, a player in the cone)
and then steers: the velocity turns towards the target at once, keeping
its speed, or by a steering vector of the turn rate per second. Shape: `Homing` is a
plain struct with its four setters as methods; the search and the steer
need the world (actor positions, markers, the players) and are free
functions taking the record and the projectile's velocity beside the
world, reached from the holders through `CombatWorld`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_sumissilehome_entrypoint_0` (stinger, torpedo, egg: once at the spawn) | w all fields but the pad | `TrackedActor::clear` (kit, 4a g3) with an extra argument (the record) | none | – | none | the projectile is not read | – | the pad byte +0x0B |
| C2 | `_1` (torpedo 0x1C7; stinger and egg −1) | w `track_actor`, `tracked_kind` | – | none | the kind's low halfword | none | literals: 0x1C7, −1 | – | – |
| C3 | `_2` (torpedo, egg: a literal float, the egg's passed as its bits) | w `turn_mode`, `turn_rate` | – | none | – | none | literals | – | – |
| C4 | `_3` [D: `int` without a result, no caller reads it] (stinger: the bee's slot; torpedo: the spawn's argument; egg: the owner) | w `searcher` (the low byte) | – | none | the byte as it comes | the truncation to a byte (`as i8`) | a player slot (4c g6 `owner`; `ba/bee`'s slot; `ba/sub`'s argument) | – | – |
| C5 | `_4` (stinger, torpedo: literal 1, under map option 0x20) | w `track_player` (the low byte) | – | none | the byte as it comes [O1] | the truncation | literal 1 | – | – |
| C6 | `_5` (stinger, torpedo: at the spawn; egg: each frame while homing) | r position, velocity, switches, `tracked_kind`, `searcher`; w `link`, `track_actor`, `target_player` | 4b-2 `nearest_marker_in_cone`; `TrackedActor::track`, `actor`; 4b-1 `map_has(0x4000)` (only when tracking players and not actors); 4a g3 `nearest_player_in_cone` | none | the two floats (passed as `int` registers, the bits arrive unchanged) | none | length, radius: literals | velocity: the projectile's local block +0x10 (`Motion::velocity`) | – |
| C7 | `_6` (stinger, torpedo, egg: each frame) | r switches, `link`, `target_player`, `turn_mode`, `turn_rate`, position; rw velocity; w `track_actor` | `TrackedActor::actor`; 4b-2 `nearest_target_point` or 4c `player_position_of`; then C8 or C9 | none (bt_core's `set_length` leaves a zero vector alone) | – | none | – | as C6 | – |
| C8 | `func_80800178` (C7) | rw velocity | `length`, `subtract`, `set_length` | none | – | none | – | – | – |
| C9 | `func_808001C8` (C7) | rw velocity | `length`, `subtract`, `frame_time`, `set_length`, `add_assign`, `set_length` | none | – | none | – | – | – |

**Exceptions.** O6: none. The velocity is the holder's (the
projectile's local block), passed `&mut` as 4b's move steps take
`Motion` (Q-5b1-2): it is state, not a result.

**[D] forms.** C4 has no `return`; nothing reads the register, so the
port returns nothing. C1 passes the record as a second argument to the
link's clear, which takes one: dropped.

**G rows.** G5: C7 with a tracked actor whose target points all lie
10,000 or more away (`nearest_target_point` returns `None`) steers
towards an uninitialised local of the original: panic "homing: no target
point within reach" (DEVIATIONS row; glitch candidate: a homing egg
locked on an actor that far; the porter checks the assembly first for
what the stack slot holds).

## 3. State (ids T)

None of its own: the record lives in the holders' state (T22). No
global, no initialised data (the turn rate's default is a literal).

## 4. Types (ids T)

```rust
/// T22 [fixed: interface; fields refined by the owner, Q-4dL9-10]. A
/// projectile's homing, 0x14 bytes embedded in the holder's state (4a §4.6).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Homing {
    /// +0x00 (a byte): whose targets are searched; `NONE` after `reset`.
    pub searcher: PlayerSlot,
    /// +0x01 (a byte): the player found [O4: one test, `< 0`; −1 ↔ `None`].
    pub target_player: Option<PlayerSlot>,
    /// +0x02: the marker kind to track; −1 any.
    pub tracked_kind: i16,
    /// +0x04: the length of the steering added to the velocity per second while `LIMITED`.
    pub turn_rate: f32,
    /// +0x08 [O1: every writer stores 0 or 1, readers only test it].
    pub track_actor: bool,
    /// +0x09 [O1: the setter stores the caller's byte as it comes].
    pub track_player: u8,
    /// +0x0A.
    pub turn_mode: TurnMode,
    /// +0x0C: the tracked actor (4a g3's record, 8 bytes).
    pub link: TrackedActor,
}

/// T12 [fixed, O2 second form: the reader tests for 1, anything else turns at once].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TurnMode(pub u8);
impl TurnMode {
    pub const LIMITED: TurnMode = TurnMode(1);
    pub const INSTANT: TurnMode = TurnMode(2);
}

impl Homing {
    /// F1. Nothing tracked, no searcher, no player, the default turn rate, `INSTANT`, the link cleared.
    #[doc(alias = "sumissilehome_entrypoint_0")]
    pub fn reset(&mut self);
    /// F2. Tracks markers of `kind` (the low halfword).
    #[doc(alias = "sumissilehome_entrypoint_1")]
    pub fn track_actors(&mut self, kind: i32);
    /// F3. `LIMITED` at `turn_rate`.
    #[doc(alias = "sumissilehome_entrypoint_2")]
    pub fn limit_turn(&mut self, turn_rate: f32);
    /// F4. The searcher (the slot's low byte).
    #[doc(alias = "sumissilehome_entrypoint_3")]
    pub fn set_searcher(&mut self, player: PlayerSlot);
    /// F5. Whether players are tracked (the low byte as it comes).
    #[doc(alias = "sumissilehome_entrypoint_4")]
    pub fn set_track_player(&mut self, on: i32);
    /// O1's predicate.
    pub fn tracks_player(&self) -> bool;
}
```

The pad byte +0x0B is not a field (O10: no writer, no reader; the
adapter writes what the case gave). Catalogue: `Homing` (origin
`su/missilehome.c` `MissileS`; aliases `MissileHomeTarget`), `TurnMode`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_0` | `Homing::reset` (no world method: P2-117) | ported | C1 | fixed (Q-4dL9-10) |
| F2 | `_1` | `Homing::track_actors` | ported | C2 | fixed |
| F3 | `_2` | `Homing::limit_turn` | ported | C3 | fixed |
| F4 | `_3` | `Homing::set_searcher` | ported [D] | C4 | fixed |
| F5 | `_4` | `Homing::set_track_player` | ported | C5 | fixed |
| F6 | `_5` | `search_target<W: HomingEnv>(world, projectile: ActorIndex, homing: &mut Homing, velocity: &Vec3, length: f32, radius: f32)` | ported | C6 | fixed |
| F7 | `_6` | `steer<W: HomingEnv>(world, projectile: ActorIndex, homing: &mut Homing, velocity: &mut Vec3)` | ported | C7 | fixed |
| F8 | `func_80800178` | `turn_at_once(position: &Vec3, velocity: &mut Vec3, target: &Vec3)` | ported | C8 | fixed |
| F9 | `func_808001C8` | `turn_limited(position: &Vec3, velocity: &mut Vec3, target: &Vec3, step: f32)` (the caller passes `frame_time × turn_rate`, computed as the original: time first) | ported | C9 | preferred |

Counts: 9 originals, 9 planned, merged 0, split 0, deferred 0, dropped 0.

```rust
pub trait HomingEnv: ActorWorld + CollisionWorld + ManagerWorld + PlayerWorld + EngineWorld {}
/// F6. With actors tracked: the nearest marker of the kind in the cone
/// becomes the link, and tracking stops if the link has no actor; with
/// players tracked: the nearest other player in the cone (none unless
/// actors are not tracked and the map has option 0x4000).
pub fn search_target<W: HomingEnv>(world: &mut W, projectile: ActorIndex, homing: &mut Homing, velocity: &Vec3, length: f32, radius: f32);
/// F7. Turns the velocity towards the linked actor's nearest target point,
/// or 60 above the found player; stops tracking a link without an actor.
pub fn steer<W: HomingEnv>(world: &mut W, projectile: ActorIndex, homing: &mut Homing, velocity: &mut Vec3);
```

`CombatWorld` (Q-4dL9-10, P2-117): `search_homing_target(projectile,
homing, velocity: &Vec3, length, radius)`, `steer_homing(projectile,
homing, velocity: &mut Vec3)`; `init_homing` goes (the holders call
`Homing::reset`).

## 6. The cut

One file `subsystems/combat/homing.rs`. F8 and F9 are pure: the position
and the target by value, the velocity `&mut`. F9's step is computed in
F7 (`frame_time()` then the multiplication, as the original orders it).

## 7. Idioms

- F6's player result is written whenever players are tracked: `None`
  when the search did not run (the original's `-1` default).
- `searcher` passes to the cone search as `Option<PlayerSlot>`: `None`
  for `NONE`; any other byte is a slot that no index equals, as in the
  original.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N11 | `MissileS`, `MissileHomeTarget` | `Homing` |
| N12 | +0x00 `player_index` | `searcher` |
| N13 | +0x0A, 1 and 2 | `turn_mode`, `TurnMode::LIMITED`, `INSTANT` |
| N14 | `func_80800178`, `func_808001C8` | `turn_at_once`, `turn_limited` |
| N15 | entry points 5, 6 | `search_target`, `steer` |

## 9. For the specification and the adapter

- **Layout:** the record as 0x14 bytes inside an object of the case (the
  pad byte random); the projectile actor with its local block (velocity
  at actor +0x28).
- **Raw values:** `target_player` −1 to 7; `searcher` any byte (−1, 0 to
  7, others); `track_player` 0, 1, 2, 0xFF; `turn_mode` 0, 1, 2, 3.
- **Thresholds:** `target_player` exactly −1 and 0; the zero vector
  (target at the position) in F8 and F9.
- **Stubs:** `nearest_marker_in_cone` returns a pointer to a `Marker*`
  object (`nullable = true`), the link's methods run for real (kit,
  `allow`) with the marker pool as state, `map_has` `random_bool`,
  `nearest_player_in_cone` as `random_bool` (players 0 and 1; a stub's
  return takes no range in §4) plus hand-built cases that set its value
  to −1 and 7, `nearest_target_point` with `{ out = "f32[3]" }`,
  `player_position_of` with `{ out = "f32[3]" }`, `frame_time` a number
  per case (`random`).
- **Inputs:** the record as a `Homing*` layout (0x14 bytes, the fields
  of T22), the velocity as `"f32[3]"`, the projectile as an `Actor*`
  object; F8 and F9 have only float arrays and a float.
- **G5 case:** `nearest_target_point` writing nothing; the port panics,
  the original reads the stack: the case is `harness::undefined`.

## 10. Considered and rejected

- **`init_homing` as a world method (the interface's F17):** it needs
  no world; `Homing::reset` is the item, and the trait method goes
  (P2-117).
- **`searcher: Option<PlayerSlot>`:** the setter stores any byte; the
  only reader passes it on.
- **`track_player: bool`:** O1 (the setter stores its argument).
- **The velocity read through the world:** the local block is the
  holder's state (Q-5b1-2's form).
- **`target: Option<Target>` with `Target = Actor | Player` (the
  mapping's rust note):** the record keeps both the link and the found
  player at once (the steer prefers the link, the search can fill
  either), and its bytes are the holder's state the adapter compares;
  one enum would lose a field the original keeps.

The mapping's entry of `su/missilehome.c` (read in full 2026-11-17) has
no open question and no asm review; the rust note is answered above.

## 11. Open questions

- **Q-4dL9-10 (against the interface's T22 and F17).** (1) The record is
  0x14 bytes: the link is 4a g3's `TrackedActor` (8 bytes) at +0x0C; the
  interface's "0x10" and 4c g6's "+0x24 unused" are the link's number.
  (2) The search and the steer read and write the projectile's velocity
  (local block +0x10), which is the holder's state: proposed
  `search_homing_target(projectile, homing, velocity: &Vec3, length,
  radius)` and `steer_homing(projectile, homing, velocity: &mut Vec3)`.
  (3) `init_homing` needs no world: `Homing::reset`. Options: (a) as
  proposed; (b) the interface's signatures, with the velocity reached
  through a core accessor of the local block (none exists). Recommended
  (a). 4c g6 and the stinger's and torpedo's planners (T2, T3) adjust
  at their plan checks.
  **Answered (2026-11-18, P2-117):** (a), accepted: the 0x14-byte record with 4a's `TrackedActor` at +0x0C, the velocity as a parameter, `Homing::reset`.
- **Q-4dL9-11 (O5).** `set_searcher` takes `PlayerSlot` (the interface's
  form): the callers pass a slot (the bee's player, the sub's argument,
  the egg's owner: not data-driven, no pointer). Recommended: accept.
  **Answered (2026-11-18, P2-117):** accepted: `set_searcher(PlayerSlot)`.

## 12. Checks

- [x] The C of the nine functions read in full; each once in §5.
- [x] Stop points and wraps: none, the byte truncations (C4, C5).
- [x] Thresholds with specials.
- [x] No table pointers.
- [x] Closed sets and flags: O1 (two switches), O2 (`TurnMode`), O4.
- [x] `&mut` velocity: state of the holder (not an output).
- [x] No duplicate type (grep `Homing`, `TurnMode`, `TrackedActor`).
- [x] One representation (the link is 4a's record).
- [x] No long function.
- [x] No repeated block.
- [x] Names.
- [x] No initialised data.
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/combat/homing.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: the G5 stack slot (porter, the assembly).
