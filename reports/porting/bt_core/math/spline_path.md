## Findings: bt_core::math::spline_path (from core2/1EA1270.c), with bt_core::math::spline (from overlays/ml/spline.c)

Ported: the 14 functions of `core2/1EA1270.c` that the mapping gives to
`bt_core::math` (`func_800C7980`, `func_800C79EC`, `func_800C7A58`,
`func_800C7A60`, `func_800C7A68`, `func_800C7AE4`, `func_800C7B28`,
`func_800C7B7C`, `func_800C7BCC`, `func_800C7E28`, `func_800C810C`,
`func_800C8198`, `func_800C82CC`, `func_800C84A4`) as free functions in
`crates/bt-core/src/math/spline_path.rs`. The evaluators they call are the
module `spline` ([`spline.md`](spline.md), the overlay `mlspline`). The other two
functions of the TU, `func_800C7FD4` and `func_800C8070` (advance a parameter by
the frame time), go to `bt_game::subsystems::paths` and are not part of this
port. The specification is `verification/specs/bt_core/math/spline_path.toml`;
the adapter and the oracle test are `port_tests/src/spline_path.rs` with
`tests/spline_path.rs`.

Status of the TU `core2/1EA1270.c`: `in_progress`, for the two functions of the
path subsystem; the 14 functions of this module are compared against the
original in the MIPS runner (decomp `dd255b2` as pinned in the runner's
build) without a mismatch: 9,548 cases from the specification and 1,707
explicit cases. The kind `pure` is confirmed (the TU defines no global; every
function works through its arguments, and the one write, the loop parameter into
the path object, is compared) and `verification_source` is removed in the
mapping fragment.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800C7980`, `func_800C79EC` | `select_kind` | the evaluator of a path by the point count and the subtype; `None` below two points |
| `func_800C7A58` | `library_init` | empty; the world overlay calls it at the start |
| `func_800C7A60` | `library_free` | empty; the world overlay calls it at the end |
| `func_800C7A68` | `position` | position at `t` (clamped to 0..1) |
| `func_800C7AE4` | `arc_length_between` | length between two parameters |
| `func_800C7B28` | `arc_length_between_limited` | the same with a refinement limit of twice the parameter |
| `func_800C7B7C` | `parameter_after_distance` | the parameter a distance further along the path (wrapping) |
| `func_800C7BCC` | `parameter_of_control_point` | parameter of the first control point equal to a position, or `None` |
| `func_800C7E28` | `loop_parameter` | parameter where the path closes on itself, or 1.0 |
| `func_800C810C` | `tangent_and_angles` | unit tangent at `t` and its pitch and yaw |
| `func_800C8198` | `closest_parameter_in_range` | the sampled parameter nearest to a point |
| `func_800C82CC` | `nearest_parameter` | the parameter of the point nearest to a position |
| `func_800C84A4` | `set_subtype` | stores the subtype byte |

### Equivalence decisions [E]

- **The path as `(subtype, points)`.** The original passes the path object (a
  header with the count at +2, the subtype at +3, the loop parameter at +0xC and
  the control points from +0x14). The port takes the subtype byte and the control
  points as a slice of `Vec3`; the count is its length. The catalogue type
  `SplinePath` (owned by `bt_game::subsystems::paths`) is not needed in
  `bt_core`; the path subsystem parses the asset and passes the pieces.
  `func_800C7E28`, which stores the loop parameter into the path, returns it, and
  the caller stores it; `func_800C84A4` takes the byte.
- **One function for the two selectors.** `func_800C7980` and `func_800C79EC`
  make the same choice and return the two entry points of one kind. The port has
  `select_kind`, and the specification has an entry for each original, whose
  result the adapter compares with the address of the stub of the kind's
  derivative or position evaluator.
- **Function pointers become `SplineKind`.** The calls through the returned
  pointer become `SplineKind::position` and `SplineKind::derivative`; the
  integrator and the stepper get the derivative as a closure.
- **The null pointer.** For a path of fewer than two points the original calls
  address 0 (the call ends the game); the port panics ("a path of fewer than
  two points has no evaluator"). The specification keeps the count at 2 or
  more (the oracle compares the end of the call, and the address error has no
  counterpart there).
- **`func_800C7BCC`** returns -1.0 for no match; the port returns an `Option`,
  and `nearest_parameter` tests the `Option` where the C tests `0 <= t`.
- **`func_800C7B7C`** has a fourth parameter that the body never reads
  ([D] and [Q] below); the port omits it.
- **The empty functions** `func_800C7A58` and `func_800C7A60` are ported as empty
  functions with their doc aliases, so that nothing of the TU is lost; the world
  overlay's init and free calls (`overlays/gs/worldDll.c`) would call them. A later
  clean-up can remove them (ARCHITECTURE section 5).
- **The clamp** of `func_800C7A68` (`if t < 0 ... else if t > 1`) is
  `scalar::clamp_f32` (`func_800F0D50`), the same two tests in the same order.

### Verification

The specification has two struct layouts: `PathHeader` (the header, 0x14 bytes,
for the functions that read only the count and the subtype) and `SplinePath`
(0x8C bytes: header and ten control points within +-2000, a count of 2 to 10 and
a subtype of 0 to 2). No state, no ROM words.

**The overlay stubs.** The TU calls the overlay's evaluators through resident
stubs `_mlspline_entrypoint_N`, each a syscall of the overlay loader followed by
a load of the entry-point number; the game's loader loads the overlay, relocates
it and jumps. The runner has no loader. The porter first patched each stub in
the oracle test's image into a jump to the overlay's function; in the
coordinator's review this became runner step I14 (VERIFICATION §3): in an image
with the overlay loaded, a call of one of its stubs goes on in the overlay's
function. The original side runs the overlay's code for real, and the
specification names the overlay functions and the resident helpers in `allow`.
This is the overlay-entry interface of R-7.4 (overlay entry points become direct
calls); no behaviour of the original is replaced, and a fuzz target needs
nothing extra.

**The comparison covers the whole chain**: for `func_800C7A68` the original runs
the selector, the clamp, the evaluator and the helper it calls; for
`func_800C810C` also the arcsine and arctangent of the angle unit and the
normalisation. The sine table and the arcsine index (D-18) are installed from
the build before the first case, as for the other specifications.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800C7980` | `select_kind` | 500 | 0 | 0 |
| `func_800C79EC` | `select_kind` | 500 | 0 | 0 |
| `func_800C7A58` | `library_init` | 500 | 0 | 0 |
| `func_800C7A60` | `library_free` | 500 | 0 | 0 |
| `func_800C7A68` | `position` | 580 | 0 | 0 |
| `func_800C7AE4` | `arc_length_between` | 509 | 0 | 0 |
| `func_800C7B28` | `arc_length_between_limited` | 536 | 0 | 0 |
| `func_800C7B7C` | `parameter_after_distance` | 509 | 0 | 0 |
| `func_800C7BCC` | `parameter_of_control_point` | 508 (+450 explicit) | 0 | 0 |
| `func_800C7E28` | `loop_parameter` | 500 (+108 explicit) | 0 | 0 |
| `func_800C810C` | `tangent_and_angles` | 948 | 0 | 0 |
| `func_800C8198` | `closest_parameter_in_range` | 2,444 (+121 explicit) | 0 | 0 |
| `func_800C82CC` | `nearest_parameter` | 508 (+1,028 explicit) | 0 | 0 |
| `func_800C84A4` | `set_subtype` | 506 | 0 | 0 |

**Explicit cases.** A random path never has two equal points, and a random point
is never on it, so the specification's cases never reach the matches that
`func_800C7BCC`, `func_800C7E28` and `func_800C82CC` test for. `tests/spline_path.rs`
runs explicit cases through both sides with the harness's own functions
(`run_original`, `run_candidate`):
- `func_800C7BCC` (450): a position equal to every control point of paths of 2 to
  10 points (subtype 0 and 1, with a duplicate point and a zero component), one
  float away from it in each component, and a negative zero against a zero;
- `func_800C7E28` (108): the last point equal to each earlier one, one float away
  from it, no match, and a path of equal points;
- `func_800C82CC` (1,028): every control point (the exact match), the middle of
  two control points, points beside the path at 13 places, far points beyond both
  ends and on the sides (up to 10^6 units away: the best squared distance starts
  at 1e8, see the findings), flat paths, for the subtypes 0, 1 and 2;
- `func_800C8198` (121): windows against the clamps (a start below 0, an end above
  1, a start above the end, a zero-width window), steps larger than the window,
  far points, and a path of equal points (equal distances: the first sample wins).

**Ranges** (R-7.3). The path functions get paths of 2 to 10 points; the
parameter of `func_800C7A68` is -0.5 to 1.5 (the function clamps); the lengths
and parameters of `func_800C7AE4` and `func_800C7B28` are -0.25 to 1.25 (callers:
a progress and 1.0, 0 to 1), the limit parameter 0 to 20 (the caller passes 0xF),
the distance of `func_800C7B7C` -500 to 500 with the special values 0.005, 10 and
-10; `func_800C8198` has the window -0.25 to 1.25 and a step of 0.002 to 0.5 (the
caller passes 0.01 and then a fifth of the previous step; the step is positive).
`func_800C810C` has `t` in 0 to 1 (the callers pass a spline follower's
progress). The query points of the search functions are within +-2000.

**B-10.** The B-10 values are on by default; they are switched off, with a reason
in the specification, only for the three functions that differ:

| Function | Differ / cases with B-10 values on |
|---|---:|
| `func_800C7AE4` | 57 / 581 |
| `func_800C7B28` | 185 / 824 |
| `func_800C7B7C` | 5 / 716 |
| the other 11 entries | 0 |

The mechanism and the reachability are those of the integrator in `spline.md`;
the test `the_b10_values_alone_explain_the_differences` checks that every
differing case holds a B-10 value. The rows for `DEVIATIONS.md` section 5 are in
the fragment `deviations_sec5.md` (shared with `spline.md`).

### Findings

- **[D]** `func_800C7AE4`, `func_800C7B28`, `func_800C7B7C`: call `func_800C7980()`
  without its `path` argument. It works because `$a0` still holds the path; the
  port passes the path and agrees with the original on all cases.
- **[D]** `func_800C7AE4` and `func_800C7B28` are declared `void` and `int` with no
  `return`, but their callers declare `f32` and use the length: the value is the
  `$f0` of the overlay function. Their float parameters are declared `s32` (and the
  path of `func_800C7B28` too), the callers pass `f32` in the same registers. The
  specification gives them the callers' types and the result `f32`.
- **[D]** The header declares `func_800C79EC` as returning `void (*)(f32, u8, s32 *,
  s32)`, the evaluators take `(f32, s32, f32 *, f32 *)`.
- **[D]** `func_800C7B7C` has a fourth parameter that is never read.
- **[Q]** `func_800C7B7C`: its only caller (`overlays/ch/clockworkmouse.c`) passes
  1.0 as the fourth argument, and the function passes a loop parameter of 0.0 to
  the stepper whatever it is. The stepper treats 1.0 as "do not loop" (the other
  callers, `overlays/su/spline.c` and `nc/pod/dialog.c`, pass it), 0.0 makes the
  path continue at its start when it runs past its end. Is the fourth parameter
  meant to be the loop parameter? The port keeps the behaviour; the question is in
  `open_questions` of the TU.
- **[G, latent]** `func_800C8198` ends only when the sampled parameter equals the
  end of the window; with a step of zero or less (or NaN) it loops forever. Its
  only caller passes positive steps. The port loops too.
- **[G, unknown]** `func_800C8198` starts its best squared distance at 1e8, so a
  point more than 10,000 units from every sampled position never replaces the start
  of the window: the result is the start of the window (and `func_800C82CC` then
  compares that with the path end). The mutation check found it (a change of
  the initial value survived the random cases, whose points are within +-2000);
  the explicit cases now hold points up to 10^6 units away. Whether a player or
  camera position can be that far from the path in a map was not checked. The port
  reproduces it.
- **[G, latent]** A path of fewer than two points: the selectors return NULL and
  the functions call it (the console jumps to address 0); `func_800C7BCC` divides by
  `count - 1`, zero for one point. Every path of the game has two or more points
  (not checked against all assets). The port panics.
- **[A]** The runner resolves the stubs of the overlay loader to the overlay's
  functions (I14, see Verification). The behaviour of the loader itself is not
  compared; nothing else of it is used.
- **[A]** The path object's other header bytes (the s16 at +0, the flag at +4, the
  word at +0x10) are not read by any of the 14 functions: the oracle compares the
  whole object image after the call, with those bytes random, and finds no change.
  `func_800C7FD4` (the flag at +4) is not part of this port.
- **[A]** The count is a byte; a slice of more than 255 points has no original.
- **[Q]** The first `[[tu.target]]` of the TU names the module `bt_core::math`; the
  port is `bt_core::math::spline_path`. The fragment mechanism does not change
  targets; the mapping target should be updated at the merge (the note is in
  `rust_notes`).

### Functions without a caller

None; the callers of the 14 functions are listed in the dossier (13 TUs call
`func_800C7A68`; `func_800C7BCC` and `func_800C8198` are called only inside the
TU, by `func_800C82CC`).

### Mutation check

The mutation pass is described in `spline.md` (934 single changes, 819 to
`spline.rs` and 115 to `spline_path.rs`, each built and run against the oracle
tests). **Result for `spline_path.rs`: 111 caught, 4 survive** (of 115). 110 were
caught by the first pass. One survivor was a real gap and is closed:
`best_dist = 1e+9` for `1e+08` in `closest_parameter_in_range`, which matters only
for a point more than 10,000 units from every sample (random points are within
+-2000); the explicit cases with far points catch it, and the finding above came
from it.

The 4 survivors are equivalent:
- `points[..len - 0]` in `loop_parameter`: comparing the last point with itself
  gives the index `(n - 1) / (n - 1)`, which is the 1.0 that the function returns
  for no match;
- `t >= to` for `t > to` in `closest_parameter_in_range`: with `t == to` the
  assignment `t = to` changes nothing;
- `1.5` for `1.0` as the end of the first search window in `nearest_parameter`, and
  `1.5` for `1.0` as the parameter of the path end: the window end is clamped to 1
  (`min_f32(1.0, to)`) and `position` clamps its parameter.

All 115 changes of this file built (the 14 that did not build are in `spline.rs`).
