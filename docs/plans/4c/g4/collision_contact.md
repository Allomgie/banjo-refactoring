# Plan: `actors::player::collision`, the contacts (the player's marker and its hits, the hit spheres, the hit spline, the ledge grab) (from `core2/1E67DA0.c`, `core2/1E77A20.c` (12 functions), `overlays/ba/hitspline.c`, `core2/1E700B0.c`; decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1).

## 1. Summary

Four small parts of the player's collision that touch other things:

- The player's marker (+0x0C): the framework's marker that stands for
  the player in the cube grid. It is made with the player's slot and the
  player's handler table, moved to the player each frame, and tested
  against the other markers with the three hit spheres; a hit on the
  player runs the hit handler (damage, a push or a hit state, a rumble).
- The hit spheres (+0x114): three spheres on bones (or on a hook's
  point), raised and orbiting, with a saved copy.
- The hit spline (collision mode 10): a push out of the geometry when
  the mode is left.
- The ledge grab (+0x98, collision mode 7): finds a wall edge ahead with
  two side probes, tests the room above and the floor below, and keeps
  the player on the hang point.

Shape: block methods for the stores and getters (level 1), player
methods where a timer or the physics is also touched (level 2), world
functions for everything that asks the framework, the collision or the
map (level 4). The module-wide scratch arrays become locals.

## 2. Contract (ids C…)

Stop points: C2's conversion of each radius to an integer
(`truncate_to_i32`; the radii are set by code literals and 4d's
callers: finite, small). C11's division by the ray's dot with the edge
normal only when that dot is below 0 (no stop). No other float
conversion. Wraps: none. No random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_8008E618` (init), `func_8008E6BC` (free) | `PlayerMarker` | `Position::get`; stage F `markers::create_in_grid(position, true, 0)`, `free`; the marker's `touches_triggers` bit, `handlers`, `actor_slot` (the player's slot in bits 15 to 5, 4c §5.5 row 14) | init: the marker, then its trigger bit, the handler table (C14), the slot; `PlayerFlags::clear(8)`; `hit_sphere` := none. Free: the marker freed, then cleared | – |
| C2 | `func_8008E4B8` (C3), `func_8008E9B8` (4c-2's `func_800F3B3C`, the api's `func_800F57C0`) | `sphere_radii` | `HitSpheres::radius` three times | each radius truncated to an integer and stored; `E9B8` returns 3 and the stored list (O6: both returned) | radius 0, fractional |
| C3 | `func_8008E6F0` (update) | `PlayerMarker`; module scratch (`D_80126CE0`, `D_80126D08`: locals) | `Position::get`, stage F `move_to_float`; `PlayerFlags::clear(8)`; the marker's collidable bit; 4c-3 `ControlMaskStack::allows(8)`; 4b-1 `ManagerWorld::map_has` (0x20; 8, 0x4000); `PartyWorld::is_controlled`, `main_player`, `transformation_of`, `is_locked`, `party_mode`; `PlayerFlags::is_set(0x3B)`; 4d `PlayerStatesWorld::touch_other_players` (the 4d interface's, Q-4c4-17, P2-88); 4b-2 `set_querier(1, slot)`, `markers_hit_by_spheres`, `marker_hit`, `clear_querier`; C4 per hit; C12's sphere position | nothing unless the marker is collidable and the mask allows 8. With the map option 0x20: the first-person step when 8, 0x4000 and the flag 0x3B are all set, then the test. Without it: the test when the player is not the controlled one, or the **main** player is the first person (9), the clockwork Kazooie (0x11) unlocked, or Kazooie (0xB) unlocked in party mode 3; any other transformation: no test. The test: spheres in order until the first radius 0; each hit with `hit_sphere` set to its sphere; `hit_sphere` := none at the end | each branch; radius 0 at sphere 0, 1, 2; party mode 3 vs other |
| C4 | `func_8008E530` (C3) | – | `Marker::has_actor`, `Actors::of_marker`, the actor's `pending_delete` and `bounces` bits; 4d `_chbounce_entrypoint_10`; L9's `CombatWorld` (P2-116): `match_hit` (`glhittableDll` 4), `HitMatch::is_cell` (2), `hit_player_damage` (8), `resolve_matched_hit` (3); `PlayerWorld::is_noticeable` (`func_800F424C`); 4a `dispatch_contact(other, player's marker, slot 0)` | an actor marker whose actor is to be deleted, or bounces and the bounce says so: nothing; the combat's hit of the pair; a player that is not noticeable, with a hit that `is_cell` and `hit_player_damage` both answer: nothing; else the contact unless `resolve_matched_hit` takes it | each exit |
| C5 | `func_8008E9E4` (the handler table's hit hook; 4a `dispatch_hit`) | – | `SessionWorld::in_multiplayer`, `PlayerWorld::can_interact(main)`, `Party::talk_allowed`; L9's `CombatWorld` (P2-116): `hit_player_response` (`glhittableDll` 5), `hit_health_counter` (6), `hit_player_damage` (8; twice), `hit_damage` (9; up to three times); `Actors::of_marker`; `Players::get(slot of the marker)`; `PlayerFlags::set(8)`; `Invulnerability::state`, `PlayerWorld::state_has_interrupt_hook` (`func_800F6C1C`, 4c-1's by-slot facade of the state's trait test; Q-4c4-17, P2-88); `VitalsWorld::change_health`, `health`; `Interrupt::set_marker`, `send_interrupt(0x72)`; `clamp_i32`; stage F `send_message(hitter, 0x50, …)`; `StateMachineWorld::push`, `hit`; `PlayerInputWorld::rumble` with `RumbleRequest::Constant` and `RumbleRequest::Fading` (Q-4c4-15, P1-09); `kind::actor_info` flags; 4b `spawn_hit_flash_only` | damage allowed only outside multiplayer or with the main player free, and talk not allowed; the response (`hit_player_response`) 1 to 5: a hit with one less damage; 7 to 11 with `hit_damage` below 2 or the hitter's health counter (`hit_health_counter`) not 0: a push; else an interrupt; the response 3 damage (`hit_player_damage`) is a fixed large loss; health 0 makes it a hit; the hitter's reply to message 0x50 (above 0) replaces the strength | each kind band edge (0, 1, 5, 6, 7, 11, 12); reply 0, 1, 5, 6; health 0 |
| C6 | `func_8008E92C` (6), `func_8008E938` (1, 2, `dialog`), `func_8008E9A0` (6), `func_8008E9AC` (3, 4d) | `PlayerMarker` | – | `hit_sphere` is −1 (none) or the sphere; `carried_item` as stored | – |
| C7 | `func_8008E944` (30, 4d), `func_8008E95C` (24, 4d), `func_8008E974` (3) | the marker's `collidable` bit (stage F `MarkerPacked`, bit 9) | – | clear, set, test | – |
| C8 | `func_8009E138`, `func_8009E390` (init), `func_8009E474`, `func_8009E4AC`, `func_8009E4E0`, `func_8009E4FC`, `func_8009E53C`, `func_8009E55C`, `func_8009E5A4` (4d: 120 calls) | `HitSpheres<W>` | – | init clears all three and sets the default bones and radii (code literals) through the setters; save copies the spheres and sets `has_saved`; restore copies back and clears it; a radius of exactly 0 also clears the anchor; the bone keeps its low 16 bits | sphere 0 to 2 (Q-4c4-1); radius 0.0 and −0.0 |
| C9 | `func_8009E154` (C3; 4c-2 `func_800F3B3C`; 4d) | the sphere; **writes the sphere's offset** | the anchor hook (R-hook), or `AppearanceWorld::bone_position`, `Position::get`, `PlayerModel::offset_44`, `is_zero`, `Pitch::get`, `Yaw::get`, `rotate_x`, `rotate_y`; `normalize_degrees`, `rotate_x_then_y`; `PlayerCollision::displacement` | with a hook: its point. Else a bone at the origin places the stored offset (pitched, turned) at the player; a bone elsewhere stores its offset (unturned, unpitched); then the height; an orbit when its radius is not 0; plus the collision's displacement | bone exactly at the origin; orbit radius 0.0; sphere index from 4d's `NULL` (0) |
| C10 | `bahitspline_entrypoint_0` (C5 of `collision.md`: **leaving** mode 10), `_1` (entering), `_2` (C3 of `collision.md`, mode 10) | the position | `PlayerCollision::size`, `skip`; `Position::get`, `set`, `shift_history`; 4b-2 `sphere_hit`, `segment_hit_with_margin` | the sphere at the player's centre; on a hit, a segment from just outside along the normal back to the centre; on its hit the player moves by the change. `_1`, `_2`: nothing [D: the stub order is the overlay's export table; the oracle checks] | no hit; hit without second hit |
| C11 | `func_800967C8`, `func_80096ACC`, `func_80096DD4` (C12) | module scratch (`D_80126D20`, `D_80126E30`: locals) | 4b-1 `gather_map_floor_triangles(box, …, 15, …)`, `map_path_is_clear`; bt_core `short_to_float`, `cross`, `normalize`, `dot`, `length`, `distance`, `remap_clamped` | the box of the segment raised by 100; every edge of every triangle against the ray; the nearest hits kept, ties appended; the first one's point, its height along the edge's longer horizontal axis | **the eleventh tied hit writes beside the scratch list: panic (G, glitch candidate; the list's length 10 is from the bss layout [A])**; distance exactly the initial 1e5 counts as none; vertical edge (zero flat edge) |
| C12 | `func_80096E30`, `func_8009700C`, `func_800970A4`, `func_80097104`, `func_800972BC` (C13, C15) | `LedgeGrab` | C11; 4b-2 `segment_hit`, `sphere_hit`; `Physics::velocity`; bt_core vector helpers, `lerp` (vector), `equal` | two probes 30 to each side; left miss 0, right miss 1, normals apart (dot ≤ 0.1) 4, else the midpoint with the direction turned to the walls, equal normals 2, else 3; the probe stores the state (2, 3, 3, then 4 or 5 by the floor's normal, or 1 with the hang point) | dot exactly 0.1; normal y exactly 0; the side test's dot exactly 0 (no test) |
| C13 | `func_800976DC` (4c-2 input, `can_grab_ledge`) | `LedgeGrab` | `StateTimers::is_active(7)`; `PlayerCollision::contact`, `contact_normal`, `contact_vertices`, `size`; `Position::get`; bt_core `closest_point_on_triangle_edges`; C12 twice | a contact normal with y strictly between 0.028 and 0.98 refuses; a zero horizontal direction refuses; the second probe from the hang point the first stored | normal y at both limits; direction (0, y, 0) |
| C14 | `func_8008ED70` (C1) | – | – | the handler table (ROM data naming C5 as the hit hook; the others empty) | – |
| C15 | `func_80097858` (C5 of `collision.md`, leaving mode 7), `func_8009788C` (entering 7), `func_800978A4` (C3 of `collision.md`, mode 7) | `LedgeGrab`; the position | `StateTimers::set(7, …)`; `Position::previous`, `get`, `set`; C12; `Physics::set_vertical_velocity` | leave: aligned, the cooldown timer; enter: aligned and "use the hang point"; update: from the hang point once after entering, else from the position; on success the hang point and a vertical speed of 1, else the previous position and the saved direction. `97858` is called without an argument [D: the player is still in the first argument register, checked in the oracle build's code] | – |
| C16 | `func_800974FC`, `func_80097524`, `func_80097530` (4d's ledge hang) | `LedgeGrab` | `yaw_of_xz_vector` (none ⇒ 0.0); 4b-2 `segment_hit`, `sphere_hit` (twice); `PlayerCollision::size` | the yaw of the direction; the state byte as a number; the room in front of the edge: one segment and two spheres | – |

Exceptions to O6: `func_8008E9B8` returns its count and the list;
`func_80096ACC`, `func_80096E30`, `func_8009700C` return what they wrote
through pointers; `func_8009E154` returns the position. O7: none. O8:
`func_800976DC`'s second probe reads the hang point that the probe
itself overwrites at its end: the probe copies its start first, so the
port passes a copy.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0x0C (0x1C) | game state | `PlayerMarker` (T1) |
| block +0x114 (0xF4) | game state | `HitSpheres<W>` (4c T29; Q-4c4-16) |
| block +0x98 (0x28) | game state | `LedgeGrab` (T2) |
| `D_80117CAC` (the handler table) | ROM data naming functions | `player_marker_handlers::<W>()` (F14); `D_80117CA0` (three empty words beside it, no reader) nothing |
| `D_80126CE0`, `D_80126D08` (sphere centres, radii), `D_80126D20` (15 triangles), `D_80126E30` (the ledge hits) | scratch | locals; the adapter leaves the addresses out |

## 4. Types (ids T…)

```rust
/// T1. The player's marker (+0x0C, 0x1C bytes).
pub struct PlayerMarker {
    pub marker: Option<MarkerId>,  // +0x00
    pub carried_item: i32,         // +0x04 (4c's `word_04`, N1)
    pub sphere_radii: [i32; 3],    // +0x0C, C2's integer copy
    pub hit_sphere: Option<u8>,    // +0x18 (4c's `word_18`, N2) [O4: −1 none]
}                                  // +0x08..+0x0B: no access found [O10]
/// T2. The ledge grab (+0x98, 0x28 bytes).
pub struct LedgeGrab {
    pub direction: Vec3,           // +0x00, towards the wall, horizontal
    pub edge: Vec3,                // +0x0C, the edge point
    pub hang_point: Vec3,          // +0x18
    pub aligned: bool,             // +0x24 [O1: 0/1 only, tested]
    pub state: LedgeProbe,         // +0x25 [O2: literals 1 to 5; never written before the first probe: Q-4c4-19]
    pub use_hang_point: bool,      // +0x26 [O1]
}                                  // +0x27 padding [O10]
#[repr(u8)]
pub enum LedgeProbe { Unset = 0, Found = 1, NoLeftWall = 2, NoRightWall = 3, FloorBelow = 4, WallBelow = 5 }
/// C12's side probes (local) [O2: 0 to 4].
pub enum EdgeProbe { LeftMissed, RightMissed, Straight(Vec3), Bent(Vec3), Apart }
/// C5's choice (local) [O2: 0 to 2].
enum HitResponse { Interrupt = 0, Push = 1, Hit = 2 }
```

Catalogue: `PlayerMarker` (`BaUnknownC`), `LedgeGrab` (the decomp's
`LocalState` of `1E700B0`), `HitSpheres` (`CollisionSpheres`).

## 5. Functions (ids F…)

All fixed unless P. `World` stands for the bound `ContactBounds` =
`PlayersState + MarkerWorld (stage F) + HandlerWorld (4a) +
CollisionWorld (4b-2) + MapQueryWorld (4b-1) + ManagerWorld (4b-1) +
PartyWorld + PlayerWorld + VitalsWorld + StateMachineWorld +
PlayerInputWorld + AppearanceWorld + SessionWorld + CombatWorld (4d,
R-up) + PlayerStatesWorld + EffectsWorld (4b)`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_8008E4B0`, `func_8009E130`, `func_800967C0`, `func_8009E388` | – | dropped (three sizes; an empty free) | – |
| F2 | `func_8008E4B8`, `func_8008E9B8` | `Player::hit_sphere_radii(&mut self) -> [i32; 3]`, `Player::hit_sphere_list(&mut self) -> (i32, [i32; 3])` (4c §5.4.3; the api's `hit_sphere_count` takes `.0` [D]) | ported | C2 |
| F3 | `func_8008E618`, `func_8008E6BC` | `create_player_marker<W>(world, player)`, `free_player_marker<W>(world, player)` (lifecycle steps) | ported | C1 |
| F4 | `func_8008E6F0` | `update_player_marker<W>(world, player)` with `hit_test_wanted<W>(world, player) -> bool` (P) and `test_sphere_hits<W>(world, player)` (P) | split | C3 |
| F5 | `func_8008E530` | `offer_contact<W>(world, player, other: MarkerId)` | ported | C4 |
| F6 | `func_8008E9E4` | `player_hit<W>(world, marker: MarkerId, other: Option<MarkerId>, kind: HitMatch)` (4a's `HitHook`; `HitKind` is gone, P1-14) with `hit_response<W>(…) -> (HitResponse, i32)` (P) | split | C5 |
| F7 | `func_8008E92C`, `func_8008E938`, `func_8008E9A0`, `func_8008E9AC` | `PlayerMarker::hit_sphere() -> Option<u8>`, `marker() -> Option<MarkerId>` (4c), `set_carried_item(&mut self, item: i32)`, `carried_item() -> i32` | ported | C6 |
| F8 | `func_8008E944`, `func_8008E95C`, `func_8008E974` | `disable_marker_collision<W>(world, player)`, `enable_marker_collision<W>(world, player)`, `marker_collidable<W>(world, player) -> bool` (4c) | ported | C7 |
| F9 | `func_8008ED70` | `player_marker_handlers<W: ContactBounds>() -> MarkerHandlers<W>` | ported (the table as a value) | C14 |
| F10 | `func_8009E138`, `func_8009E390`, `func_8009E474`, `func_8009E4AC`, `func_8009E4E0`, `func_8009E4FC`, `func_8009E53C`, `func_8009E55C`, `func_8009E5A4` | `HitSpheres::radius(&self, sphere: usize) -> f32` (4c), `reset`, `restore`, `save`, `set_anchor(sphere, Option<SphereAnchor<W>>)`, `set_orbit(sphere, pitch: f32, angle: f32, radius: f32)`, `set_height(sphere, height: f32)`, `set_radius(sphere, radius: f32)`, `set_bone(sphere, bone: i32)` | ported | C8 |
| F11 | `func_8009E154` | `hit_sphere_position<W>(world, player, sphere: usize) -> Vec3` (4c `PlayerCollisionWorld`) | ported | C9 |
| F12 | `bahitspline_entrypoint_0`, `_1`, `_2` | `push_out_of_spline<W>(world, player)`, `enter_hit_spline()`, `update_hit_spline()` (empty) | ported | C10 |
| F13 | `func_800967C8`, `func_80096ACC`, `func_80096DD4` | `test_wall_edge<W>(world, hits: &mut LedgeHits, start, end, origin, direction)`, `nearest_wall_edge<W>(world, from: &Vec3, to: &Vec3) -> Option<(Vec3, Vec3)>` | ported; `96DD4` merged into the second (it only copies its two inputs) | C11 |
| F14 | `func_80096E30`, `func_8009700C`, `func_800970A4`, `func_80097104`, `func_800972BC` | `probe_sides<W>(world, direction: &mut Vec3, origin, reach, back, skew) -> EdgeProbe`, `floor_below<W>(world, point, top, bottom) -> Option<Vec3>` (the normal), `side_blocked<W>(world, origin, direction, range) -> bool`, `headroom_clear<W>(world, player, point, radius) -> bool`, `probe_ledge<W>(world, player, from: &Vec3) -> bool` | ported | C12 |
| F15 | `func_800976DC` | `can_grab_ledge<W>(world, player) -> bool` (4c) | ported | C13 |
| F16 | `func_80097858`, `func_8009788C`, `func_800978A4` | `Player::leave_ledge_grab(&mut self)`, `LedgeGrab::enter(&mut self)`, `update_ledge_grab<W>(world, player)` | ported | C15 |
| F17 | `func_800974FC`, `func_80097524`, `func_80097530` | `LedgeGrab::yaw() -> f32`, `state() -> LedgeProbe`, `ledge_room_clear<W>(world, player) -> bool` | ported | C16 |

47 originals: 41 ported (two split: F4, F6), 1 merged (`96DD4`), 5
dropped (F1's four; the physics' ledge size `_bamoveledge_entrypoint_0`
is counted in `movement_physics`). Steps: init `create_player_marker`,
`HitSpheres::reset`; free `free_player_marker`; update
`update_player_marker`.

R-up (§0.3): `PlayerCollisionWorld::disable_marker_collision`,
`enable_marker_collision`, `ledge_room_clear`, `set_hit_sphere_anchor`
(4d's states, by R-outside at wave 5); L9's `CombatWorld` (the
`glhittableDll` entries by L9's names: `HitMatch::is_cell`, `resolve_matched_hit`,
`match_hit`, `hit_player_response`, `hit_health_counter`, `hit_player_damage`,
`hit_damage`; P2-116), 4d's `_chbounce_entrypoint_10`; 4d
`PlayerStatesWorld::touch_other_players` (`_bsfirstp_entrypoint_14`; it exists, P2-88).

## 6. The cut

`collision/marker.rs` (F2 to F9), `collision/hit_spheres.rs` (F10,
F11), `collision/hit_spline.rs` (F12), `collision/ledge_grab.rs` (F13 to
F17). No function over 80 lines (F4's three parts about 30 each; F6's
two about 35).

## 7. Idioms

- C11's hit list is a local `LedgeHits` of capacity 10 with a `push`
  that panics with "ledge hit list full" when full (C11's glitch row).
- F9 hands out the table as a `MarkerHandlers<W>` value with `hit:
  Some(player_hit::<W>)`; the marker's `handlers` holds the
  `HandlersRef::PLAYER`, registered by this group through 4a's `HandlerWorld` (Q-4c4-18, P2-12).
- F6's message argument packs the strength and the slot as the original
  does (a `u32` from two halves).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | +0x04 (`word_04`) | `carried_item` (stored by 6's pickup, compared with a held actor's kind) |
| N2 | +0x18 (`word_18`) | `hit_sphere` (the sphere of the hit being handled; 6 tests sphere 0) |
| N3 | sphere +0x1C, +0x20, +0x24 | `orbit_radius`, `orbit_pitch` (4c's `orbit_height`, renamed in the interface: P2-69), `orbit_angle` |
| N4 | ledge +0x24, +0x25, +0x26 | `aligned`, `state`, `use_hang_point` |
| N5 | `LedgeProbe`, `EdgeProbe`, `HitResponse` variants | P |

## 9. For the specification and the adapter

- The adapter maps T1, T2 and the spheres one to one; the anchor hooks
  and the handler table through the hook tables (R-hook).
- Raw values: `hit_sphere` −1, 0, 1, 2; `state` 0 to 5 and 6;
  `aligned`, `use_hang_point` 0, 1.
- Stubs: the combat entries (fixed answers per call), the bounce, the
  first-person step, the messages' reply, `bone_position`, the map
  triangles (at most 15) and the map's path test, the collision
  queries; `rumble`, `spawn_hit_flash_only`.
- Specials: the rows' last column; C11's eleventh tie (a scene of
  triangles sharing edges at one distance).

## 10. Considered and rejected

- Keeping `D_80126E30` as a world field: it is rewritten before every
  use within one call; a local is the same behaviour.
- One sphere array of six to cover an index from 3 to 5 (the saved
  copy): the callers pass 0 to 2 (Q-4c4-1); an index above 2 panics
  "hit sphere index" (glitch candidate, the api's index comes from its
  callers).

## 11. Open questions (ids Q…)

- **Q-4c4-15 (against 4c §5.2.1, `PlayerInputWorld::rumble_fading`).**
  `_bamotor_entrypoint_1` passes three floats to `bt_input`
  (`func_800187B4` takes three `f32`); C5 passes floats. Proposed:
  `rumble_fading(player, strength: f32, time: f32, fade: f32)`. Planned
  so.
  **Answered (2026-11-18, P1-09):** one `rumble(world, player, RumbleRequest)`; `_bamotor_entrypoint_1`'s three floats are `RumbleRequest::Fading { start, end, duration }` (4c-2 `input.md` F19); the door `rumble_fading` is gone.
- **Q-4c4-16 (against 4c T29).** `HitSphere::unknown_06` is never read
  or written (the bone setter stores a halfword at +0x04, the reset too):
  padding (O10), dropped. `orbit_height` (+0x20) is the orbit's pitch
  (`rotate_x_then_y`'s first angle; `set_orbit`'s first float): renamed
  `orbit_pitch`. Planned so.
  **Answered (2026-11-18, P2-69):** accepted: `unknown_06` dropped as padding, +0x20 named `orbit_pitch` (the interface's T29 now says so).
- **Q-4c4-17 (R-up, 4d; and 4c-2).** C3 calls `_bsfirstp_entrypoint_14`
  (proposed `PlayerStatesWorld::first_person_combat_step(player)`); C5
  calls `func_800F6C1C` (api, by slot: the current state's trait test
  `func_8009CB44`), which has no interface row: proposed
  `PlayerWorld::state_takes_damage(player) -> bool` (P). Planned so.
  **Answered (2026-11-18, P2-88):** C3 calls the 4d interface's `PlayerStatesWorld::touch_other_players`; C5 calls 4c-1's by-slot facade `PlayerWorld::state_has_interrupt_hook` (`api_by_slot.md` F17, `func_800F6C1C`).
- **Q-4c4-18 (against 4a group 3, `damage_targets.md`).** The player's
  marker needs its own `HandlersRef` (the table of F9). Proposed:
  `HandlersRef::PLAYER`, registered by group 4 through
  `HandlerWorld`. Planned so.
  **Answered (2026-11-18, P2-12):** `HandlersRef::PLAYER`, registered by this group through 4a's `HandlerWorld` (§7).
- **Q-4c4-19 (to 4c-2, lifecycle).** No function writes the ledge
  grab's `state` before its first probe, and 4d reads it; does the
  lifecycle's allocation clear the block? Planned with `Unset` (0).
  **Answered (2026-11-18, P4-10):** 4c-2's porter answers the clearing from the lifecycle's code: `Unset` (0) holds if the allocation clears the block; if not, P1-25's rule applies (0 with a DEVIATIONS row).
- **Names (R-bit, asks of 4b-1):** `MapOptions` 0x20, 0x8, 0x4000 (C3)
  and the player flags 8 and 0x3B (C1, C3, C5), `PartyMode` 3: the
  owners name them; this plan uses the raw values.
- **Q-4c4-1 rows (O5).** The sphere index as `usize` below 3: callers
  pass literals or loop indices below 3 (`argdist.py`), except 4c-2's
  `func_800F3B3C` (data-driven: its index comes from the api's caller)
  and 4d's torpedo's `NULL` (0). The bone as `i32` stored to 16 bits:
  literals only.
  **Answered (2026-11-18, P2-86):** accepted; the index's range is 0 to 2 (`movement_pose.md` §11), the bone literals only.

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`1E67DA0.c`, `1E77A20.c` (the 12), `hitspline.c`, `1E700B0.c`; the oracle build's code of `func_800961AC` for the register of the argumentless calls); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (the handler table (`HandlersRef`, Q-4c4-18); the anchors are R-hook).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (F4, F6); no signature
      over about seven parameters.
- [x] Repeated blocks: the two side probes of C12 call one helper twice.
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/contact.rs`, `cargo
      check`, 2026-11-17).

Not checked: the length of the ledge hit list beyond the bss layout ([A]); the overlay export order of `hitspline` (the oracle checks).
