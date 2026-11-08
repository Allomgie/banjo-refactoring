## Findings: bt_core::math::motion (from core2/1ED68A0.c, 1EE9AB0.c, 1EEC090.c, 1EEEF00.c, 1EEF790.c)

Ported: seven functions of five TUs as free functions in
`crates/bt-core/src/math/motion.rs`, each with its `#[doc(alias)]`. They are
the part of the mapping's `bt_core::math` target that moves a value towards a
goal over time. The specification is
`verification/specs/bt_core/math/motion.toml` (renamed from the skeleton
`helpers.toml`, split in two by content: this module and `spatial`); the
adapter and tests are `port_tests/src/motion.rs` and
`port_tests/tests/motion.rs` in the runner repository.

Status `in_progress` for the nine TUs (each also has functions of other
modules); this module is compared in the MIPS runner (decomp `dd255b2` as
pinned in the runner's build) and has no mismatch. Verification kind of this
part: `snapshot` (six functions read the frame-time global through the
getter `func_800D8FF8`), confirmed by me; the TU-level kinds in the mapping are
not changed.

Dependencies: only ported code (`angle::signed_angle_difference`,
`scalar::{abs_f32, remap_clamped_mirrored}`, `trig::normalize_degrees`,
`vec2::{subtract, length}`). Nothing is deferred.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800FF060` | `motion_profile_step` | one step of a trapezoidal motion profile: accelerate, cruise, brake; returns the distance moved, updates the speed |
| `func_80111E88` | `damped_spring_step` | one-value damped spring that never passes its target |
| `func_801127C8` | `approach_yaw_by_profile` | yaw towards a target with the profile 1000/-560/75 |
| `func_801128D4`, `func_801158EC` | `approach_angle` | angle towards a target at an acceleration, eased out inside a slow range (duplicates, merged) |
| `func_80115EA8` | `approach_value_by_profile` | scalar towards a target with the profile, snapping within 0.001 |
| `func_80116120` | `approach_point_by_profile` | 2D point along the line to a target with the profile |

The frame time getter becomes the argument `dt`; the spec has the state word
`frame_delta` (`D_8012C760`), the adapter passes it. No new types (R-5.4).

### Verification

Callees run for real on both sides (`allow` names them per function: `sqrtf`,
`func_800FF060`, the wraps `func_80013728` and `func_800136D0`, `func_800F1DCC`,
`mlAbsF`, `func_800F1344` with `func_800F10B4`, `func_800F22EC`,
`func_800F2388`, `func_800D8FF8`). The sine table and arcsine index are
installed from the build (D-18).

| Original | Rust | Cases | Traps | Mismatches | B-10 values on |
|---|---|---:|---:|---:|---|
| `func_800FF060` | `motion_profile_step` | 2,672 | 0 | 0 | switched off, 1,793 of 8,240 differ |
| `func_80111E88` | `damped_spring_step` | 2,004 | 0 | 0 | off, 4,808 of 9,168 |
| `func_801127C8` | `approach_yaw_by_profile` | 2,072 | 97 | 0 | off, 1,846 of 11,072 |
| `func_801128D4` | `approach_angle` | 2,040 | 127 | 0 | off, 2,744 of 9,168 |
| `func_801158EC` | `approach_angle` | 2,040 | 96 | 0 | off, 2,729 of 9,168 |
| `func_80115EA8` | `approach_value_by_profile` | 2,648 | 0 | 0 | on, 0 of 2,648 differ |
| `func_80116120` | `approach_point_by_profile` | 2,012 | 0 | 0 | off, 132 of 2,576 |

The traps are the float-to-int stops of the angle wrap (target 1e12 degrees);
the port panics there, and the arrays after the trap agree.

Explicit cases (`tests/motion.rs`, `explicit_cases_match_the_original`), added
after the first mutation pass: 5,760 cases of the profile (four sets of limits
including the callers', 15 distances, 12 speeds, 8 time steps), the spring
(a value of -0.0 on its target, steps that land exactly on the target), the
snap and stop distances (0.1, 0.001, 0.01) on both sides and on them, the slow
range 100 on both sides and on it, and limits of zero or negative. 0
mismatches. A second test (`the_b10_values_alone_explain_the_differences`)
runs the specification without the `b10` switches, counts the differing cases
(last column) and checks that every one holds a B-10 value among its inputs.

**B-10.** `func_80115EA8` agrees with the values on; the other six have the
switch with a reason in the spec and rows in `deviations_sec5.md`. Reachability:
unreachable for the yaw, the sway and the camera position (the callers snap or
stop at 0.1, 0.001 and 0.01) and for the angular approach (it ends exactly on
the target); latent for the game-selection cursor; **unknown** for
`func_800FF060` called from `overlays/bs/firstp.c` (the first-person spring: it
passes the difference of a spring value and its target without a snap, and a
target of exactly zero lets the difference shrink by a factor of the
rounding error each frame) and for `func_80111E88` (a player height of exactly
0). Both unknowns are in the open questions of their TUs.

### Mutation check

387 single changes to the code of `motion.rs` and `spatial.rs` (the script
`scripts/mutate.py` of the worker, not part of the repository: every
`+ - * /`, comparison, `&& ||`, assignment operator, unary minus, float
literal, component and array index, and every store deleted), each built and run
against the oracle tests of both modules. 268 of them are in `motion.rs` (207 caught, 22 did not build, 39 survived in run 1) and 119 in `spatial.rs` (105 caught, 14 survived).

- Run 1: 312 caught, 22 did not build (a deleted store leaves a variable
  unassigned), 53 survived. It ran in two parts: the first was stopped by an
  outside `pkill` at mutant 68 and left mutant 68 in `motion.rs`; I restored
  both files from a backup copy taken before the run, compared them against it,
  and ran the rest (`--from 67`) from that clean baseline; the baseline was
  compared against the backup again after every part and after each later pass
  (identical).
- The survivors showed real gaps: no case on either side of the snap distances
  or on the slow range, no negative-zero spring value, no case where a step
  lands on the target, no case for a zero slow range or tiny limits, and for
  `spatial` the midpoint bound. The explicit cases above close them
  (passes 2 to 4: 29 more caught).
- Final: 341 caught, 22 did not build, 24 survive, all of the 24 in
  `motion.rs` except two in `spatial.rs`. They are:
  - Equivalent changes (the results are equal for every input): `x * direction`
    to `x / direction` (the direction is +1 or -1; three places, and the same for the sign test `speed * difference > 0`), the test of a
    sign against `<=` where equal operands give equal results (the speed
    against 0, the larger of two rates, a time against `dt`, the speed limit,
    the stopping distance against the distance, two clamps, the target against
    the value after the early return), the `0.0` of a dead store
    (`cruise_time` when `dt <= 0`), and `best < projection` in `spatial`.
  - Exact ties of two computed floats that no input of the callers' kind makes
    and that I could not construct: `distance < |step|` in the yaw snap, the
    overshoot test of the angular approach and the scalar and 2D approaches
    (a step equal to the distance with a nonzero speed left), `new_speed < 0`
    at exactly 0, `acceleration_time > 0` at exactly 0 with a nonzero speed,
    and the threshold `0.01` of the yaw snap's sign test; plus the squared
    length of exactly 0.01 in `spatial` (no float has it).
  These are listed rather than closed; they are not gaps in the cases the game
  produces.

### Findings

- **[D]** `func_801128D4` / `func_801158EC`: the remap's output minimum is
  passed as the `u32` constant `0x41200000` (the bits of 10.0). The port passes
  `10.0`. The two functions are copies of each other.
- **[D]** `func_801127C8`: `unk_0` and `unk_1` are never read (the caller passes
  50 and 3); the limits it hands to the profile are literals. The Rust function
  leaves the arguments out; the specification keeps them as inputs.
- **[D]** `func_80115EA8`, `func_80116120`: `unk_3`, `unk_4`, `unk_5` are the
  speed limit, the acceleration and the deceleration, handed to
  `func_800FF060` in the order 4, 5, 3.
- **[E]** The two subtractions of the remaining distance at the end of
  `func_800FF060` (after the cruise and the final braking) are dead; the port
  leaves them out. They could only stop the console on infinity minus infinity.
- **[E]** `func_801128D4` and `func_801158EC` are one Rust function; each
  original stays in the specification and is compared against it (the oracle
  proves the two copies equal on 2,040 and 2,040 cases plus 164 explicit each).
- **[A]** The profile divides by `decel - accel`, `accel`, `decel` and a speed
  and takes a square root; with `accel > 0` and `decel < 0` (every caller) none
  is a 0/0 or a negative root, which stop the console where the port computes a
  NaN. The ranges keep accel above zero and decel below it; the slow range of
  the angular approach starts at 1 (the remap divides by it).
- **[A]** `sqrtf` is libultra's `sqrt.s` and `f32::sqrt` is the same correctly
  rounded root; the oracle runs `sqrtf` for real.
- **[Q]** B-10 for `func_800FF060` from `overlays/bs/firstp.c` and for
  `func_80111E88`: reachability unknown (see above).
