# Plan: bt_game_core::subsystems::physics::deflect (from overlays/su/deflect.c, decomp dd255b2)

Group-wide questions: `combat.md` §11 (this unit: Q-4dL9-19, Q-4dL9-20).
Progress note: top of `combat.md`.

## 1. Summary

The keep-out volume around an actor (61 callers: guards, doors, the
freeze's ice, bosses): a sphere, a cylinder or a box, and a mask that
says what is kept out. Players in play inside it are pushed out (4c's
pushes) and remembered; the main camera is deflected (sphere and
cylinder only); eggs and the actors of marker kind 0x27A inside it (by
the props of the 27 cubes around the centre) get message 5 (eggs with
argument 0, the others with −1). The result is the mask of the parts that
hit something. A fourth entry keeps players out of a turned box; a fifth
pushes the players the last call caught, unless they may not be pushed.
Shape: the caught players are a leaf state of `subsystems::physics`
(R-leaf: `Physics::deflect`); the volume is an enum with its containment
test; the three volume entries share one body; the six cube walks of the
original are one helper.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `sudeflect_entrypoint_0` [D: `func_800BE3F8` called without an argument; the first register is the centre] (29 TUs: U3, U4, …) | w `caught`, `caught_count`; the cube list's word (set, then 0) | `cubes_around(centre)` when the mask has 0x8 or 0x10; per slot 0 to 7: `is_present`, `push_out_of_sphere(slot, centre, y_offset, radius)`; 4b-3 `deflect_main_camera_briefly(centre, y_offset, radius)`; C7 (eggs, sphere); C7 (0x27A, sphere) | none | the result mask (bits 2, 8, 0x10) | none | masks: literals (§9) | the cube list's word written 0 at the end | – |
| C2 | `_1` [D: as C1] (32 TUs; the interface's `keep_out_of_cylinder`) | as C1 | as C1 with `push_out_of_cylinder(slot, centre, y_max, y_min, radius)`, `deflect_main_camera(centre, y_max, y_min, radius)`, C7 (cylinder) | none | as C1 | none | literals | as C1 | – |
| C3 | `_2` (2 TUs) | as C1 | the box's centre (per axis `min + (max − min) × 0.5`); `cubes_around(centre)`; `push_out_of_box(slot, min, max)`; no camera; C7 (box) | none | as C1 | none | literals | as C1 | – |
| C4 | `_3` (`door`, `biggafoot`, `nicecavemenguard`, `amazonstadiumguard`; mask 2) | w `caught`, `caught_count` | per slot: `is_present`, 4c `push_out_of_turned_box(slot, position, rotation, min, max)` | none | the mask (bit 2 only) | none | only bit 2 is read | – | the cube list's word is not touched |
| C5 | `_4` (`biggafoot`, `nicecavemenguard`, `amazonstadiumguard`; kind 9) | r `caught`, `caught_count` | per caught slot: C6; when it holds: 4c `push(slot, kind, from: the point)` | none | – | none | `kind` literal 9; the point a position | – | – |
| C6 | `func_80800630_sudeflect` [K&R] (C5) | – | `in_first_person_family`; `transformation_of` (0x11); `attack_on(slot, none)` (1 or 0xB) | none | – | none | a caught slot | – | – |
| C7 | `func_808006A4`, `_808007F4`, `_80800940`, `_80800A98`, `_80800BEC`, `_80800D14` (C1 to C3: eggs and kind 0x27A for each shape) | r the cubes' props (bit 0 of the flags: a marker), the markers' kind, the actors' lifecycle bit 17 and position | `CubeProps::in_range`; eggs: 4c `is_egg(marker)`; others: the marker's kind 0x27A; `actor_of_marker`; the shape's test with the margin (eggs 38, others 40); `send_message(actor, FINISH, 0 / −1)` | none | the count (the callers test it for non-zero) | none | – | – | – |
| C8 | `func_80800E44_sudeflect` (C7, cylinder) | – | `is_point_in_circle_xz(centre, radius + margin, position)` after the height band | none | – | none | – | – | – |
| C9 | `func_80800ECC_sudeflect` [K&R] (C7, box) | – | – | none | – | none | – | – | – |

**Exceptions.** O6: none. O7: the caught list is reset before any push
(C1 to C4) and filled in slot order.

**[D] forms.** C1 and C2 call the cube search without an argument: the
assembly shows the centre in the first register (C3 passes its centre
explicitly). The port passes the centre.

**G rows.** None: the caught list has room for the eight slots; the
walks read only what the cube search returns.

## 3. State (ids T)

`Physics::deflect: KeepOut` (R-leaf, demand on 4b-2, Q-4dL9-19): the
caught players and their count (`B_80801020` words 1 to 9). The word 0
(the cube list) lives only during a call and is 0 after every call of
C1 to C3: not state (O10); the port keeps the list local, the adapter
writes 0 after C1 to C3 and leaves it after C4 and C5. The bytes after
word 9 have no reader (O10).

## 4. Types (ids T)

```rust
/// T30 [fixed; R-leaf: `Physics::deflect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepOut {
    /// Words 1 to 8: the players the last keep-out pushed, in slot order.
    pub caught: [PlayerSlot; 8],
    /// Word 9.
    pub caught_count: i32,
}

/// T31 [fixed; the interface makes "the keep-out mask" L9's to name]. O2 second form: bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepOutMask(pub u32);
impl KeepOutMask {
    pub const PLAYERS: KeepOutMask = KeepOutMask(0x2);
    pub const CAMERA: KeepOutMask = KeepOutMask(0x4);
    pub const EGGS: KeepOutMask = KeepOutMask(0x8);
    /// The actors of marker kind 0x27A (P: the name of the kind).
    pub const PROJECTILES: KeepOutMask = KeepOutMask(0x10);
    pub fn has(self, part: KeepOutMask) -> bool;
}

/// T32 [preferred]. The three volumes of C1 to C3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Volume {
    Sphere { centre: Vec3, y_offset: f32, radius: f32 },
    Cylinder { centre: Vec3, y_max: f32, y_min: f32, radius: f32 },
    Box { min: Vec3, max: Vec3 },
}
impl Volume {
    /// C7's test with a margin (sphere: the raised centre's overlap; C8; C9).
    pub fn holds(&self, position: &Vec3, margin: f32) -> bool;
}

pub const PROJECTILE_MARKER_KIND: i32 = 0x27A;
pub const EGG_MARGIN: f32 = 38.0;
pub const PROJECTILE_MARGIN: f32 = 40.0;
```

Catalogue: `KeepOut`, `KeepOutMask`, `Volume`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `sudeflect_entrypoint_0` | `keep_out_of_sphere<W: DeflectEnv>(world, centre: &Vec3, y_offset: f32, radius: f32, mask: KeepOutMask) -> KeepOutMask` | ported [D] (body: F4) | C1 | fixed |
| F2 | `_1` | `keep_out_of_cylinder<W>(world, centre, y_max, y_min, radius, mask) -> KeepOutMask`; `PhysicsWorld::keep_out_of_cylinder` (the interface's, with the mask typed) | ported [D] (body: F4) | C2 | fixed |
| F3 | `_2` | `keep_out_of_box<W>(world, min: &Vec3, max: &Vec3, mask) -> KeepOutMask` | ported (body: F4) | C3 | fixed |
| F4 | – | `fn keep_out<W>(world, volume: &Volume, cube_centre: &Vec3, mask) -> KeepOutMask` | the shared body of F1 to F3 (near copies: they differ in the push, the camera call and the walk's test) | C1 to C3 | preferred |
| F5 | `_3` | `keep_out_of_turned_box<W>(world, position: &Vec3, rotation: &Vec3, min: &Vec3, max: &Vec3, mask) -> KeepOutMask` | ported | C4 | fixed |
| F6 | `_4` | `push_caught_players<W>(world, kind: i32, from: &Vec3)` | ported | C5 | fixed |
| F7 | `func_80800630_sudeflect` | `fn may_push<W>(world, player: PlayerSlot) -> bool` | ported | C6 | fixed |
| F8 | the six walks | `fn deflect_in_cubes<W>(world, cubes: &[CubeRef], volume: &Volume, eggs: bool) -> i32` | merged (near copies: six walks differing in the marker test, the margin, the message's argument and the shape's test) | C7 | fixed |
| F9 | `func_80800E44_sudeflect` | `Volume::holds` (cylinder arm) | merged into the method (pure) | C8 | fixed |
| F10 | `func_80800ECC_sudeflect` | `Volume::holds` (box arm) | merged into the method (pure) | C9 | fixed |

Counts: 14 originals; 9 items (F1 to F8 and `Volume::holds`); merged 7
(the six walks into F8; C8 and C9 into `holds`, which also holds the
sphere test); split 0; deferred 0; dropped 0.

```rust
pub trait DeflectEnv: ActorWorld + PhysicsState + PlayerWorld + CameraWorld + GridWorld
    + AbilitiesWorld + PendingFramework {}
/// F2. Pushes what the mask selects out of a cylinder; the parts that hit something.
#[doc(alias = "sudeflect_entrypoint_1")]
pub fn keep_out_of_cylinder<W: DeflectEnv>(world: &mut W, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask) -> KeepOutMask;
```

R-up on `PhysicsWorld`: `keep_out_of_sphere`, `keep_out_of_box`,
`keep_out_of_turned_box`, `push_caught_players` beside the interface's
`keep_out_of_cylinder` (U3, U4 call the sphere; 5-0's kinds all five).

## 6. The cut

One file `subsystems/physics/deflect.rs`. F4 in the original's order:
the count reset, the cube list (when the mask has 8 or 0x10), the
players, the camera, the eggs, the 0x27A actors. F8 walks the cubes in
the search's order, each cube's props from first to last; the egg test
before the actor lookup (4c's `is_egg` takes the marker).

## 7. Idioms

- `caught` holds the slots of the last call; `caught_count` says how many
  are valid (the original leaves the older entries in place).
- The sphere's test raises the centre by `y_offset` once per walk (a copy).
- The mask is returned typed; the callers test bits.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N42 | `B_80801020` words 1 to 9 | `KeepOut::caught`, `caught_count` |
| N43 | mask bits 2, 4, 8, 0x10 | `PLAYERS`, `CAMERA`, `EGGS`, `PROJECTILES` (P) |
| N44 | entry points 0 to 4 | `keep_out_of_sphere`, `keep_out_of_cylinder`, `keep_out_of_box`, `keep_out_of_turned_box`, `push_caught_players` |
| N45 | `func_80800630` | `may_push` (P: the three tests let the push happen) |

## 9. For the specification and the adapter

- **State:** `B_80801020` (words 0 to 9); the players' slots; the cubes
  and their props; markers (kind, flags), actors (lifecycle bit 17,
  position).
- **Raw values:** the masks the callers pass (2, 4, 0xA, 0xE, 0x1C, 0x1E
  and their decimal forms), and every bit alone; a prop without the
  marker bit; lifecycle bit 17 set.
- **Thresholds:** the margins exactly (38, 40); the cylinder's band
  edges (`y_max` exactly at `dy − margin`, `y_min` at `dy + margin`);
  the box's faces (equality excludes).
- **Stubs:** `cubes_around` (`returns = "ptr"`, `object = "CubeList*"`:
  a layout of cube pointers, each `points_to = "Cube"`, the last NULL;
  the cube's prop range as fields the real `func_800E9E88` /
  `func_800E9EB4` read), the props' range (real, `allow`), the marker to
  actor lookup (real), `is_egg` (`random_bool`), the pushes
  (`random_bool`: hit or not; arguments logged with the volume's
  vectors as `"f32[3]"`), the camera calls (logged), `send_message`
  (logged), `is_present` (`random_bool`) and the player queries of C6
  (`random_bool`).
- **Objects:** the props' markers and actors as objects reached through
  the cubes' layouts (marker kind 0x27A and egg kinds as `special`
  values of the kind field; lifecycle bit 17 set and clear).
- **Callbacks:** none.

## 10. Considered and rejected

- **Six walk functions as in the original:** they differ in four
  parameters only; one walk with the volume and the target keeps the
  order and the tests.
- **The cube list as state:** it is 0 between calls.
- **`caught` as a `Vec`:** the original's stale entries after the count
  are part of the state the adapter compares.
- **The caught list as a returned struct that F6 takes (the rust
  note):** the kinds call entry 4 separately from the keep-out (often
  in another branch or frame), and the list survives between the calls
  as a global; the port keeps it as state (`Physics::deflect`, T30), so
  the callers stay as they are.

The mapping's entry of `su/deflect.c` (read in full 2026-11-17),
answered: "which actor is 0x27A" — not settled (N43's `PROJECTILES`
stays provisional; §12); "who uses entry 2" — two TUs (C3); the asm
review's box variant with no camera push — C3 and F4 keep the
asymmetry (the camera bit is not tested for the box); `func_80800940`'s
range test with the margin 40 and message 5 — F8's walk
(`PROJECTILE_MARGIN`).

## 11. Open questions

- **Q-4dL9-19 (demand on 4b-2: `Physics::deflect`).** The leaf state
  `KeepOut` (T30) as a field of `Physics`.
  **Answered (2026-11-18, P4-05):** demand accepted; 4b-2 adds `Physics::deflect: KeepOut`.
- **Q-4dL9-20 (against 4b-3's F30 and 4c g1's F4).** The camera's two
  deflections take the volume (`centre: &Vec3, y_offset: f32, radius:
  f32` and `centre: &Vec3, y_max: f32, y_min: f32, radius: f32`), 4b-3
  declares them with three `i32` and a float; 4c's
  `push_out_of_box_from` (`func_800F4E5C`, P) takes four references
  (position, rotation, min, max) that it passes to 4b's
  `push_player_out_of_turned_box`. Proposed: the owners correct the
  parameters; L9 uses the forms given here, and names 4c's function
  `push_out_of_turned_box` (as 4b's callee).
  **Answered (2026-11-18, P2-47):** accepted: the forms of `deflect.md`; 4c's `push_out_of_box_from` becomes `push_out_of_turned_box`.

## 12. Checks

- [x] The C of the 14 functions read in full; each once in §5.
- [x] The [D] forms checked in the assembly (C1, C2's cube search).
- [x] Stop points: none.
- [x] Wraps: none.
- [x] Thresholds with specials.
- [x] No table pointers.
- [x] Closed sets: O2 `KeepOutMask`; `Volume` (code).
- [x] No duplicate type (grep `KeepOut`, `Volume`).
- [x] One representation.
- [x] No long function.
- [x] Repeated blocks merged (F4, F8).
- [x] Names.
- [x] No initialised data (none in the TU).
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/physics/deflect.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: what marker kind 0x27A is (the name `PROJECTILES` is
  provisional).
