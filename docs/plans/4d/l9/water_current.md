# Plan: bt_game_core::subsystems::physics::water_current (from overlays/ch/banjocurrent.c, decomp dd255b2)

Group-wide questions: `combat.md` §11 (this unit: Q-4dL9-21, Q-4dL9-22).
Progress note: top of `combat.md`.

## 1. Summary

Two actor kinds that move the main player through water. Both act only
when 4c lets the player feel a current, the player is in a medium, and
the triangle of water under the player carries a current id (four bits
of its flags) that matches the actor's yaw (the placement's value; for
the first kind a yaw of 0 matches any id). Swimming deeper weakens the
push (to nothing at 1000 or 2000 units). The **flow** kind reads the
triangle's three vertices and texture coordinates from the map's model,
takes the direction in which the U coordinate grows, steepens it by the
slope, and moves the player along it by the actor's strength (4a g3's
instance number) per second. The **wave** kind advances a phase by the
strength and pushes the player radially from the map's origin with a
travelling sine wave. Shape: two core kinds in stage F's form with one
update hook each (no handlers, no messages); the triangle read and the
wave are free functions; no state of their own.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chbanjocurrent` [D: `int` without `return`; the result register is the callee's] (C4, C7) | – | 4c `main_player`, `can_use_current(slot)` | none | 0/1 | none | the argument (C4 passes the actor) is not read | – | – |
| C2 | `chbanjocurrent_entrypoint_0`, `_1` (the getters; `ge/markersDll`) | – | – | none | the descriptors' addresses | none | – | K2 | – |
| C3 | `func_80800034_chbanjocurrent` (C5, twice) | rw three words | – | none | – | none | – | – | – |
| C4 | `func_808001D0_chbanjocurrent` (flow descriptor: update +0x0C) | r the actor's yaw, behaviour bits 15..7 (strength); the player | C1; `main_player`; `main_player_medium_class`; with class 2: `surface_height_of`, `Position::y`; 4c-4 `water_triangle_of`; C5; `subtract`, `normalize`, `clear`, `subtract_assign` ×2, `cross`, `normalize`, `arccos_degrees`, `scale_assign`; `main_player_next_position`; `frame_time`; `add_assign_scaled`; `main_player_move_to` **only when the yaw is not 0** (G18) | none | the id as a float compared with the yaw | none | yaw: the placement's (0 or an id 1 to 15) | – | the move with yaw 0 |
| C5 | `func_80800050_chbanjocurrent` (C4) | r the triangle's three vertex indices; the map model's vertices (position, U, V) | 4b `layer_model(1)`, else `(0)`; the model's vertex list (bt_assets); `short_to_float`; C3 at most twice (the order by U) | none | – | none | indices inside the vertex list (O5, data-driven: G20) | the vertex section's address | – |
| C6 | `func_80800514_chbanjocurrent` (C7) | – | `length`; `normalize_radians`, `sin_cos_radians` (the sine and the cosine of one call) | none | the wave's height (no caller reads it) | none | – | – | – |
| C7 | `func_808005F4_chbanjocurrent` (wave descriptor: update +0x0C) | rw `timer` (+0x58: the phase); r yaw, strength | C1; `main_player`; `frame_time`; medium class and depth as C4 (bound 2000); `water_triangle_of`; `main_player_next_position`; C6; `main_player_move_to` | none | as C4 | none | yaw: an id 1 to 15 (0 never matches) | – | the unused double local |

**Exceptions.** O6: C6 returns the wave's height and writes the
horizontal push through an output (`[f32; 2]`): the port returns both
`(f32, [f32; 2])` (the original's output pointer is a local of the
caller).

**[D] forms.** C1's result is its callee's (the C has no `return`).

**G rows.**

- **G18.** The flow kind with a yaw of 0 (any current id) computes the
  move and never applies it (the store is guarded by a non-zero yaw).
  Reproduced (the computation's calls stay: the random state is not
  touched, but bt_core's sine state is, in C7 only).
- **G19.** C5 when the map has no model on layer 1 or 0: the original
  reads through null. Panic "water current: the map has no model"
  (DEVIATIONS row; not reachable on the known maps (P)).
- **G20.** C5 with a vertex index past the model's vertex list (the
  collision triangle's indices are map data): the original reads past
  the list. Panic "water current: a vertex past the map model's list"
  (O5, data-driven; DEVIATIONS row).

## 3. State (ids T)

None of the module. Per actor: the yaw (`rotation.y`, the current id),
the strength (behaviour bits 15..7, 4a g3's `instance_number`), the
wave's phase in `timer` (5-0's T25). The descriptors' data are the
registry's.

## 4. Types (ids T)

```rust
pub trait CurrentEnv: ActorWorld + PlayerWorld + SceneWorld + ResourceWorld + EngineWorld {}

/// T33 [preferred]. C5's result: the three vertices and their U and V, and the order by U.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlowTriangle {
    pub positions: [Vec3; 3],
    pub uvs: [[f32; 2]; 3],
    pub order: [usize; 3],
}

pub const FLOW_DEPTH: f32 = 1000.0;
pub const WAVE_DEPTH: f32 = 2000.0;
/// C6's factor (π / 200).
pub const WAVE_STEP: f32 = 0.015707964;
```

`CollisionTriangle::current_id()` (bits 30..27 of the flags word) is a
view L9 needs on 4b's triangle (Q-4dL9-21). Catalogue: `FlowTriangle`,
`CurrentEnv`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chbanjocurrent` | `fn feels_current<W: CurrentEnv>(world) -> bool` | ported [D] | C1 | fixed |
| F2 | `chbanjocurrent_entrypoint_0` + `D_808007D0` | `flow_info<W>() -> ActorInfo<W>`, `flow_entry<W>()` | ported (K2) | C2 | fixed |
| F3 | `func_80800034_chbanjocurrent` | `order.rotate_left(1)` at C5's two places | merged (replaced by std: a left rotation of three words) | C3 | fixed |
| F4 | `func_80800050_chbanjocurrent` | `fn read_flow_triangle<W>(world, vertices: [u16; 3]) -> FlowTriangle` | ported (O6: the three outputs as one value) | C5 | fixed |
| F5 | `func_808001D0_chbanjocurrent` | `fn flow_update<W>(world, actor: ActorIndex)` (private hook); helper `fn flow_direction(triangle: &FlowTriangle) -> Vec3` | ported, split (the direction from the triangle is pure) | C4 | fixed |
| F6 | `chbanjocurrent_entrypoint_1` + `D_80800818` | `wave_info<W>() -> ActorInfo<W>`, `wave_entry<W>()` | ported (K2) | C2 | fixed |
| F7 | `func_80800514_chbanjocurrent` | `fn radial_push(offset: &Vec3, phase: f32) -> (f32, [f32; 2])` | ported (O6) | C6 | fixed |
| F8 | `func_808005F4_chbanjocurrent` | `fn wave_update<W>(world, actor: ActorIndex)` (private hook) | ported | C7 | fixed |
| F9 | – | `fn depth_fade<W>(world, player: PlayerSlot, depth_limit: f32) -> Option<f32>` | helper (the medium and depth test both updates repeat: `None` returns) | C4, C7 | preferred |

Counts: 8 originals; 7 items plus the helper F9; merged 1 (F3, by std);
split 1 (F5); deferred 0; dropped 0.

```rust
/// F7. The wave's height and the horizontal push at an offset from the map's origin.
#[doc(alias = "func_80800514_chbanjocurrent")]
pub fn radial_push(offset: &Vec3, phase: f32) -> (f32, [f32; 2]);
```

## 6. The cut

One file `subsystems/physics/water_current.rs`; the kinds' list
`current_kinds<W>()` for the core's list (Q-4dL9-12). F9 keeps the
original's order (the class first, then the depth's bound, then the
clamp at 0). F8 advances the phase before the medium test (the original
does: the phase runs whenever the player can feel a current).

## 7. Idioms

- The yaw compared with the id as floats, as the original converts the
  id.
- The strength: `instance_number()` (4a g3) converted to `f32` as an
  unsigned value (C4 multiplies after the time, C7 before the factor 4:
  the porter keeps each order).
- C6's cosine comes from the same `sin_cos_radians` call as the sine
  (the original reads bt_core's stored cosine; the port's call returns
  both).

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N46 | the two kinds | **flow** current (`flow_info`), **wave** current (`wave_info`) |
| N47 | actor yaw; behaviour bits 15..7; +0x58 | the **current id**; the **strength** (4a g3's `instance_number`); the **phase** (`timer`, 5-0 T25) |
| N48 | triangle flags bits 30..27 | `current_id` |
| N49 | `func_80800000` | `feels_current` |

## 9. For the specification and the adapter

- **State:** the actor (yaw, behaviour word, `timer`); the main player
  (slot, medium class, heights, the next position, the water triangle);
  the map model's vertex list; bt_core's sine state.
- **Raw values:** the yaw 0, an id, a non-integer; the strength 0 to
  511; the triangle's id 0 to 15; medium class 0, 1, 2, others.
- **Thresholds:** depth exactly 1000 and 2000, exactly 0 and just below;
  `du` exactly 0; the distance from the origin exactly 0.
- **Stubs:** the player queries (`main_player` `random_bool`, the
  medium class `random` with hand-built cases for 0, 1, 2 and 3, the
  heights `random`), `main_player_next_position` (`{ out = "f32[3]" }`),
  `main_player_move_to` (logged with `"f32[3]"`), `can_use_current`
  (`random_bool`), `water_triangle_of` (`returns = "ptr"`, `object =
  "CollisionTriangle*"`, never NULL: the original reads it without a
  test, and 4c answers a triangle while the player is in water; the
  three vertex
  indices with `range` inside the vertex object, the flags word with
  `special` values for each current id), `layer_model` (`object = {
  type = "MapModel*", nullable = true }`, per layer with `per_arg = 0`,
  `count = 2`: NULL for G19), the model's vertex list as an object the
  model layout points to (16-byte vertices: position and the two
  texture coordinates), `frame_time` (`random`).
- **Actors:** the current as an `Actor*` object (the yaw, the behaviour
  word, `timer`).
- **G cases:** G19 (a NULL model) and G20 (an index past the vertex
  object, a hand-built case) as `harness::undefined`; G18 ordinary.

## 10. Considered and rejected

- **A force through the player API (the mapping's rust note):** the
  original writes the next position; the port calls 4c's
  `main_player_move_to` the same way.
- **One kind with a mode:** two descriptors with different hooks; the
  registry keeps two.

The mapping's entry of `ch/banjocurrent.c` (read in full 2026-11-17),
answered: "which maps place these actors" — not settled (§12: placement
is ROM content); the rust note's force — rejected above; the asm review
(both updates: the current id at the yaw, 0 any for the flow kind; the
strength `+0x76 >> 7`; the depth fades 0.001 and 0.0005; the position
written directly; the radial wave about the origin) — C4, C7 and F7 as
planned; the review's "keep the constants exact" — §7 (each product in
the original's order).

## 11. Open questions

- **Q-4dL9-21 (against 4b's collision triangle and 4c's names).** The
  current reads the water triangle under the player (`func_800F5E50`:
  4c-1 calls it `water_height`, 4c-4's callee `water_triangle()`),
  its vertex indices and bits 30..27 of its flags. Proposed: 4c's
  `water_triangle_of(slot) -> CollisionTriangle` (4c-1 renames), and a
  view `CollisionTriangle::current_id()` on 4b's type.
  **Answered (2026-11-18, P2-81):** 4c's `water_triangle_of(slot) -> CollisionTriangle` (4c-1's `water_height` renamed) and the view `CollisionTriangle::current_id()` in 4b-1.
- **Q-4dL9-22 (core kinds).** The two current kinds are core kinds
  (the mapping) and join Q-4dL9-12's list.
  **Answered (2026-11-18, P1-17):** core kinds; they join the core's kind lists (`current_kinds<W>()`).

## 12. Checks

- [x] The C of the 8 functions read in full; each once in §5.
- [x] Stop points: none.
- [x] Wraps: none.
- [x] Thresholds with specials.
- [x] No table pointers.
- [x] Closed sets: none (the medium class is 4c's).
- [x] No duplicate type.
- [x] One representation.
- [x] No long function (F5 split).
- [x] Repeated blocks: the depth test (F9).
- [x] Names.
- [x] No initialised data (the descriptors are K2's).
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/physics/water_current.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: which maps place the currents (G19's reachability).
