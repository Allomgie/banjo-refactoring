# Deviations

Status: **draft**. This document lists every place where the port behaves
differently from the original, or might be expected to and does not. It is
required by [R-2.3](RULES.md#2-source-of-truth): behaviour that differs from the
original is allowed only when it is intended and written down, here and in the
doc comment of the module concerned.

**Default:** all behaviour of the original is kept, including glitches and
bugs. A bug fix or a glitch removal is a deviation and is implemented, if at
all, as an opt-in option that is off by default. Known
speedrun glitches are protected by trace tests
([R-2.5](RULES.md#2-source-of-truth),
[VERIFICATION.md §7](VERIFICATION.md#7-traces)).

## How to read the tables

| Status | Meaning |
|---|---|
| `not yet ported` | The affected code has not been ported yet. Nothing is decided beyond the default above. |
| `reproduced` | Ported, and the port behaves like the original, including the bug. |
| `fixed (option)` | Ported with an option that fixes the bug. The option is off by default; with the option off, the port behaves like the original. |
| `hidden (as original)` | Present in the port and hidden in the same way as in the original. |
| `deviation` | The port behaves differently by design. The entry gives the reason. |

Each entry names where the behaviour comes from, so it can be checked against
the decompilation.

Bugs also carry their **reachability**: `reachable` (normal play can trigger
it), `latent` (only with corrupt data, cheat devices, glitches or inputs the
game never produces itself) or `unknown` (not assessed yet).

## 1. Bugs in the original

The starting list comes from the assembly review
([ARCHITECTURE §4.20](ARCHITECTURE.md#420-bugs-in-the-original)).

| Where | Bug | Reachability | Status |
|---|---|---|---|
| `gl/splinenode` ep1 + `func_800D7E38` | The function returns only 0 or 2, but the caller stops the node walk only on 1, so a teleport to another node never ends the walk | unknown | not yet ported |
| `gl/splinenode` ep1 | In the teleport branch, path, t and position are written before the target node is checked; an unknown event id writes uninitialised stack values | unknown | not yet ported |
| `id/flame` ep3 | Loops one band past its 8-slot arrays; with 8 band breaks, `freq[0]` is overwritten with 0 | unknown | not yet ported |
| `gc/collectDll` `func_808003E0` | Passes a word count as a byte count to `heap_realloc`, so the buffer is too small | unknown | not yet ported |
| `gc/dialog/camera` ep7 | Uses an uninitialised table index when `func_800F5D18` returns something other than 0–2 | unknown | not yet ported |
| `gc/sectionDll` ep2/ep4 | No NULL check; an unknown map gives a garbage index or a read from address 4 | unknown | not yet ported |
| `su/expressmorph` `func_808002BC` | Reads `rows[-1]` when no row matches | unknown | not yet ported |
| `core2/vector.c` `func_800B2C1C` | Use after realloc. The function has no caller, and `vector.c` as a whole is replaced by `Vec<T>` (author, 2026-11-05), so the bug cannot occur in the port | latent (no caller) | not ported (replaced by `Vec<T>`) |
| `ch/factory/robot` `func_80801278` | Always returns 1, so its callers' checks never fail (harmless, but surprising) | reachable (harmless) | not yet ported |
| `core2/1EAAD80.c` `func_800D1F34` | Reading one item counter straight from a save image, the bound check lets an index equal to half the section size through, so it reads the two bytes after the section (and before it for ids below 0x40). Found in a trial translation, not yet checked against the assembly | latent (assumed: a regular section holds all 21 counters, so the last valid index is 20) | not yet ported |
| `core2/1E8D2C0.c` `func_800B4134` | The search loop stops when a run has no successor, before testing that run, so the last free run is never used to compact a handle that follows it (a missed compaction, no corruption). Source: `reports/porting/bt_core/collections.md` | unknown | reproduced |
| `core2/1E8D2C0.c` `func_800B4134` | A handle that starts where the head link ends (start 0, the empty handle) matches in the first iteration, while the previous link is still a null pointer, and the original stores through it (TLB exception). Source: `reports/porting/bt_core/collections.md` | latent (the caller passes the run of a found record) | reproduced (the port panics where the original stops) |
| `core2/freelist.c` `freelist_erase` | Does not check that the slot is in use; a slot erased twice is chained twice, which closes a cycle, and `freelist_is_element_alive` and `freelist_used_count` then never end. Source: `reports/porting/bt_core/collections.md` | latent (callers erase what they allocated; double erases not checked) | reproduced (the port loops too) |
| `core2/freelist.c`, `core2/1E8D2C0.c` (all index arguments) | Indices and handles are used as `base + index * element_size` without a check; one past the capacity reads or writes the next heap block. Source: `reports/porting/bt_core/collections.md` | latent | deviation: the port panics (slice index) instead of touching a neighbour |
| `core2/1E8D2C0.c` `func_800B39E8` | Links element 1 as the first free run whenever the capacity is not 0, so a pool created for 0 elements (capacity 1) is written past its block. Source: `reports/porting/bt_core/collections.md` | latent (the only caller creates pools for 10) | deviation: the port panics |
| `core2/1E8D2C0.c` `func_800B4134` | Copies with `aligned4_memcpy`, which rounds the length up to whole words and takes an address error on an unaligned pointer; the pool is only sound for element sizes that are multiples of four. Source: `reports/porting/bt_core/collections.md` | latent (callers use 0xC, 0x14, 0x18) | reproduced (rounding kept; the port panics where the console takes the address error) |
| `core2/1EB3750.c` `bitfield_get_bit`, `bitfield_get_n_bits`, `bitfield_set_bit`, `bitfield_set_n_bits` | The signed `index / 8` truncates towards zero, so an index from -1 to -7 reads or writes byte 0 instead of failing; below -7 it reaches before the array. Source: `reports/porting/bt_core/collections.md` | latent (flag numbers below their block base; not checked) | reproduced for -1 to -7; deviation below: the port panics |
| `core2/1EB3750.c` `bitfield_get_n_bits`, `bitfield_set_n_bits` | A length above 32 shifts by the loop counter modulo 32 (`sllv`), so bit 32 aliases bit 0. Source: `reports/porting/bt_core/collections.md` | latent (callers pass at most 32; not checked) | reproduced (`wrapping_shl`) |
| `core2/1ECA640.c` `func_800F15C4` (`pow_u32`) | The exponent is shifted with an arithmetic shift, so an exponent with the top bit set never reaches zero and the loop never ends. Source: `reports/porting/bt_core/math/scalar.md` | latent (no caller) | deviation: the port panics for `power >= 2^31` instead of hanging |
| `core2/1ECA640.c` `func_800F13C4` (`fmod`), `func_800F0F9C` | A zero divisor, or a quotient of 2^31 or more in magnitude, makes the float-to-int conversion stop the game. Source: `reports/porting/bt_core/math/scalar.md` | unknown (whether game data can make a period zero) | reproduced (`truncate_to_i32` panics where the console stops) |
| `core2/1ECA640.c` `func_800F11E4` (`remap_unchecked`) | No zero-range check; a zero-width input range divides by zero, and the console stops on `0/0` or goes on with an infinity. Source: `reports/porting/bt_core/math/scalar.md` | unknown (one caller may coincide) | deviation: Rust yields NaN or infinity without a trap; the specification keeps such inputs out |
| `core2/1ECA640.c` `func_800F0E7C`, `func_800F0EF0`, `func_800F0E44` | The angle loops add or subtract 360 once per turn; for very large angles they are slow, and beyond about 2^33 degrees they never end. Source: `reports/porting/bt_core/math/scalar.md` | latent | reproduced |
| `core2/1ECA640.c` `func_800F0EF0` | The array length is not checked; a `count` larger than the array reads and writes past it. Source: `reports/porting/bt_core/math/scalar.md` | unknown | deviation: the port panics |
| `core2/1E8D2C0.c` `func_800B3C40` (called by `func_800B3CDC`) | Growing the pool links the new tail run behind the last free run but does not merge the two when the last run ends at the old capacity, so the pool holds two adjacent free runs. A later search for a run of a given length does not see their sum, so it may grow the pool again; `func_800B3EDC` gives back only the new tail. Source: `reports/porting/bt_core/collections.md` | unknown (every growth behind a last run that touches the end; not measured) | reproduced (the oracle compares the pool after such a growth) |
| `core2/freelist.c` `freelist_new`, `core2/1E8D2C0.c` `func_800B42FC`, `core2/1EB3750.c` `func_800DAA34` | The size arguments are not checked. A negative capacity (`freelist_new(_, -1)`), a count of 0 or below (`func_800B42FC`, whose reset links element 1) or a negative bit count (`func_800DAA34`) gives a block too small for what the function writes into it first. Source: `reports/porting/bt_core/collections.md` | latent (the callers pass constants: capacities 0 to 0x20, 10 elements, 7 bits) | deviation: the port panics (`usize::try_from`, slice index) |
| `core2/freelist.c` `freelist_next` | The capacity and the chain links are `s16`; a list that grows past 32,767 slots wraps them. The growth loop starts at the truncated capacity, the port at the length of the `Vec`. Source: `reports/porting/bt_core/collections.md` | latent (the users create lists of 1 to 33 slots and grow them 10 at a time; slots that are never erased would take thousands of allocations) | deviation (the port truncates the same way in `capacity()` and the links, but not the start of the growth loop) |
| `core1/1E2D890.c` `func_80015D60` | `upper == dead_zone` divides by zero (IDO's `break 7`). Source: `reports/porting/bt_input/controller.md` | latent (callers pass 7 with 59 or 61) | reproduced (the port panics where the original stops) |
| `core1/1E2D890.c`, `core1/1E2F380.c` (pad, channel and button getters) | Arrays are indexed with unchecked `s32` arguments; a pad or channel outside 0 to 3, or a button past the 14th, reads (or, for `func_8001690C` and `func_80018704`, writes) the neighbouring array. Source: `reports/porting/bt_input/controller.md` | unknown (`overlays/ch/fpsgame.c` passes a computed pad to `func_80016BBC`, not traced) | deviation: the port panics |
| `core1/1E2B200.s` `func_80013ABC` (called by `func_80013A5C`, `func_80013A7C`, `func_80013AA0`, `func_80013AAC`, `func_80013B70`, `func_80013B7C`) | The arcsine takes the branch for negative arguments when the argument scaled by 2^18 is 0 as well as when it is below 0 (the test is "greater than 0" where "not below 0" would give the right sign). An argument of magnitude below 2^-18 therefore gives about minus its magnitude, whatever its sign, and -0.0 for zero; `func_80013B7C` and `func_80013B70` then return just under 360 for a tiny positive `y` instead of just over 0. Source: `reports/porting/bt_core/math/trig.md` | reachable (any tiny argument; the error is below 0.0003 degrees or 0.000007 radians, and for the angle of a vector the result is the same direction written as 360 minus a tiny angle) | reproduced (the oracle compares it bit for bit) |
| `core1/1E2B200.s` `func_80013ABC` (the arcsine and arccosine functions, `func_80013B70`, `func_80013B7C`, `func_80013C48`) | The argument is not checked against 1. Scaled by 2^18 it indexes tables of 65 steps (1/64 each) and of 774 cells; an argument beyond the table's end reads memory past it: from 1.0000038 (scaled 262,145) the last cell is a padding cell that gives a wrong angle (about 57 degrees where 90 is right), and from about 1.0000076 the reads go past the index table into the sine table. Callers pass matrix elements and dot products, which can exceed 1 by a few ulps (an ulp near 1 is 2^-23, so 1.0000038 is 32 ulps away). Source: `reports/porting/bt_core/math/trig.md` | unknown (the callers `core2/1ECBCC0.c`, `core2/1ECB0F0.c`, `core2/1EEEF00.c` pass computed values; not traced) | deviation: the port panics beyond scaled magnitude 262,145 and reproduces the padding cell inside |
| `core2/1ECA640.c` `func_800F0FC4` (`sine_wave_unit`), `func_800F101C` (`cosine_wave_unit`), `func_800F1074` (`sine_wave`) | A zero period, or a quotient of 2^31 or more in magnitude, makes the float-to-int conversion in `func_800F13C4` stop the game, as for `func_800F0F9C`. Source: `reports/porting/bt_core/math/scalar.md` | latent (the only callers pass the constant periods 0.2 and 0.5) | reproduced (`truncate_to_i32` panics where the console stops) |
| `core2/1ECA640.c` `func_800F1434` (`cosine_ease`), `func_800F1480` (`sine_ease_quarter`), `func_800F14AC` (`cosine_ease_twice`) | The argument is not limited to 0..1. A value far outside it (about 4.3e9 for the cosine ease, 8.6e9 for the quarter sine) puts the angle out of the range of the sine's float-to-int conversion, which stops the game. Source: `reports/porting/bt_core/math/scalar.md` | latent (the callers pass a progress in 0..1: the remaps clamp it, `overlays/gc/transitionDll.c` divides a counter by a duration) | reproduced (the port panics where the console stops) |
| `core2/1EC8070.c` `func_800EE940` (`float_to_short`), `func_800EF0B4` (`add_assign_float_to_short`) | A float is truncated to an `int` and then stored in 16 bits, so a value beyond the `s16` range wraps instead of saturating (a world coordinate of 32768 becomes -32768); beyond the `int` range the conversion stops the game (R-4.5b). Source: `reports/porting/bt_core/math/vec3.md` | unknown (the callers convert positions and offsets for fields of 16 bits; whether any exceeds 32,767 was not checked) | reproduced (`truncate_to_i32`, then the low 16 bits) |
| `core2/1EC8070.c` the functions with a sine of an angle in degrees (`func_800EEB9C`, `func_800EF1B8`, `func_800EF214`, `func_800EF4E4`, `func_800EF8BC` and the like) | An angle of 7.7·10¹¹ degrees or more (2³¹ turns) makes the float-to-int conversion in the sine stop the game. Source: `reports/porting/bt_core/math/vec3.md` | latent (callers pass rotations, normally wrapped to 0..360 by `func_800136E4`) | reproduced (`truncate_to_i32` panics where the console stops) |

## 2. Cut content

| What | Where | Status |
|---|---|---|
| "Bottles' Revenge" (game mode 1): two-player mode in which player 2 plays the evil spirit of Bottles and takes over enemies near player 1 ([ARCHITECTURE §4.18](ARCHITECTURE.md#418-game-modes-replay-multiplayer-and-the-cut-bottles-revenge)) | `session::bottles_revenge`, a "possessable" interface in `actors::framework::kit` | hidden (as original); planned as playable, low priority (Q-15) |

Cut content is refactored and verified like all other code. Making it reachable
is a deviation and is listed here.

## 3. ROM-dependent values and anti-tamper results

The anti-tamper results the game uses are computed from the ROM with the
original algorithms ([D-11](ARCHITECTURE.md#decision-log),
[R-1.8](RULES.md#1-legal-boundary-the-rom)). A value that is not yet understood
may stay a temporary constant marked `TODO(Q-10)`; each one is listed here until
it is computed.

| Value | Where it is used | Status |
|---|---|---|
| *(none yet)* | | |

## 4. Other deviations

Deviations that do not fit the sections above, for example a raised capacity
([R-4.11](RULES.md#4-rust-code)) or a heap-pressure path of the original that
can no longer be reached on the PC.

| What | Where | Reason | Status |
|---|---|---|---|
| *(none yet)* | | | |

## 5. Subnormal results (B-10)

The console flushes a subnormal float result to zero (FCSR.FS); the PC keeps
it ([VERIFICATION §3](VERIFICATION.md#3-the-mips-runner), B-7). Where a
function's result then differs, the harness finds it with the special values
just above the smallest normal float, and the author decides per module
(ARCHITECTURE B-10). Each such function is listed here until the global
B-10 question is closed.

| Functions | Where | Effect | Reachability | Status |
|---|---|---|---|---|
| `func_800F10B4` (`remap_clamped`), `func_800F1198` (`remap`), `func_800F11E4` (`remap_unchecked`), `func_800F1344` (`remap_clamped_mirrored`) | `bt_core::math::scalar` | With an operand just above 1.2·10⁻³⁸, a difference, quotient or product is subnormal: the console returns 0 (or divides by a flushed zero range and may stop on 0/0), the PC returns a value of about 10⁻³⁸. A caller that tests the result against 0 can branch differently | unknown: `remap_clamped` has more than 200 callers, and a value that decays towards zero can sit just above the smallest normal float | deviation, accepted by the author 2026-11-04 (pilot P1). Tendency: emulate the flush in these functions (or decide B-10 globally) as soon as a module shows a reachable case |
| `func_800F0F9C` (`fraction_of_period`), `func_800F13C4` (`fmod`), `func_800F1214` (`lerp`), `func_800F15F8` (`approach`), `func_800F14FC` (`smoothstep`) | `bt_core::math::scalar` | The same effect for operands just above the smallest normal float; in `fmod` the PC's truncation then traps on a subnormal quotient where the console continues | latent: the callers pass timers, phases, angles, speeds and constants; `smoothstep` has no caller | deviation (pilot P1) |
| `func_800DC178`, `func_800DC264` (`Rng::next_float_in`, `Rng::next_secondary_float_in`) | `bt_core::math::rng` | `lo` just above the smallest normal float with `hi = 0`: the console returns `lo`, the PC another value | latent: the callers pass small constants and 16-bit fields | deviation (RNG port) |
| `func_800F122C` (`lerp_mirrored`) | `bt_core::math::scalar` | With `min` or `max` just above 1.2·10⁻³⁸, `(max - min) * abs(t)` or its sum with `min` is subnormal: the console returns 0 (or the other addend), the PC keeps the subnormal value | unreachable through the callers (`overlays/bs/firstp.c`: `min` is 0.0, 5.0 or a configured minimum, `max` a configured limit; none decays) | deviation (proposed: the same treatment as the other B-10 cases of the module; the author decides) |
| `func_800136D0` (`normalize_radians`), `func_800136E4` (`normalize_degrees`), `func_80013728` (`normalize_degrees_signed`), `func_80013798`, `func_800137D4` (`sin_cos_radians`), `func_800137AC`, `func_800137F4` (`sin_cos_degrees`), `func_800138BC`, `func_800138D0`, `func_8001395C`, `func_80013970` (`cos_*`, `sin_*`), `func_800139F8` (`tan_degrees`) | `bt_core::math::trig` | With an angle just above the smallest normal float (about 1.2e-38), the product of the angle and 1/period is subnormal: the console flushes it to zero and goes on, the port's `truncate_to_i32` panics on the subnormal. Without the switch, 6 to 127 of about 1,500 cases per function differ | latent: the callers pass rotations, phases and field-of-view angles, none a value that decays towards 1e-38 | deviation (wave 1a) |
| `func_80013AA0` (`arcsin_radians`), `func_80013B70` (`atan2_degrees_with_hypot`), `func_80013B7C` (`atan2_degrees`), `func_80013C48` (`atan2_radians_times_ten`) | `bt_core::math::trig` | The arcsine of an argument near 1e-36 or smaller has a subnormal result: the console flushes it to -0.0, the port keeps it. In the angle of a vector the result is then -0.0 on the console where the port adds 360 to the tiny negative number and returns 360 (15 of 1,541 cases for `arcsin_radians`, 83 of 2,410 for `func_80013B70`, 12 of 1,824 for `func_80013B7C`, 92 of 1,696 for `func_80013C48`) | latent: the callers pass stick values, direction components and a filter cutoff | deviation (wave 1a) |
| `func_800F12D4` (`remap_cosine_eased`), `func_800F130C` (`remap_cosine_eased_twice`), `func_800F1274` (`remap_eased`, compared through them) | `bt_core::math::scalar` | The same effect as `func_800F10B4`, which they call twice: with an operand just above 1.2·10⁻³⁸ a difference, quotient or product is subnormal, the console flushes it to zero (or divides by a flushed zero range and may stop on 0/0), the PC keeps it. With the values on, 8,266 of 58,820 cases differ for `func_800F12D4` and 8,175 of 58,820 for `func_800F130C`; with them off, none. The cosine ease in between adds no divergence of its own (its argument is in 0..1) | unknown, as for `func_800F10B4`: more than 40 callers pass actor timers, progress values, durations and constants, none evidently a value that decays towards zero | deviation (proposed: the same treatment as the other remaps of the module; the author decides) |
| `func_800F0FC4` (`sine_wave_unit`), `func_800F101C` (`cosine_wave_unit`), `func_800F1074` (`sine_wave`) | `bt_core::math::scalar` | With a period just above the smallest normal float, the remainder `(q - trunc(q)) * period` is subnormal: the console flushes it to zero, the PC keeps it, so the phase and the wave differ (62, 42 and 44 of 695 cases). With a time just above it and a period above 1, the quotient is subnormal and the port's truncation panics where the console goes on | latent: the callers pass a running time and the constant periods 0.2 and 0.5 | deviation (proposed, wave 1a) |
| `func_800F1480` (`sine_ease_quarter`) | `bt_core::math::scalar` | With an argument just above the smallest normal float, the sine in degrees multiplies `t * 90` by 1/360, which is subnormal: the console flushes it to zero and goes on, the port's truncation panics (46 of 516 cases) | latent: the one caller (`overlays/gc/transitionDll.c`) passes a counter divided by a duration, which is zero or a whole step above it | deviation (proposed, as for `func_80013970`) |
| `func_800EE780` (`add`), `func_800EE7B4` (`add_scaled`), `func_800EF04C` (`add_assign`), `func_800EF174` (`add_assign_scaled`), `func_800EF3DC` (`subtract_assign`), `func_800EFB24` (`subtract`), `func_800EFA20` (`scale_into`), `func_800EF334` (`scale_assign`), `func_800EF2A0` (`normalize`), `func_800EF368` (`set_length`), `func_800EF410` (`normalize_into`), `func_800EFA98` (`set_length_into`), `func_800EFBFC` (`distance_xz_octagon`) | `bt_core::math::vec3` | With operands just above 1.2·10⁻³⁸, a sum, difference or product is subnormal (or, for the normalising functions, the squared length is a flushed zero or a subnormal that the host keeps and takes the root of): the console flushes it to zero, the PC keeps it. Without the switch 87 of 1,500 cases differ for `add`, 660 of 11,500 for `add_scaled`, 12 of 600 for `add_assign`, 67 of 1,600 for `add_assign_scaled`, 15 of 600 for `subtract_assign`, 85 of 1,500 for `subtract`, 44 of 1,600 for `scale_into`, 5 of 610 for `scale_assign`, 204 of 510 for `normalize`, 231 of 610 for `set_length`, 189 of 600 for `normalize_into`, 310 of 1,600 for `set_length_into` and 42 of 600 for `distance_xz_octagon`; with the values off, none | unknown: a velocity or an acceleration that decays geometrically passes through this range, and the camera spring (`core2/1EE9AB0.c`) damps one with `func_800EF334` and `func_800EF174` every step. A position or offset added to such a value is not affected (the sum is far above the range). Whether any caller tests a decayed vector against zero or normalises one is not checked | deviation (proposed; the author decides, as for the remaps of `bt_core::math::scalar`) |
| `func_800EEB9C` (`set_xz_direction`), `func_800EFCD8` (`set_xz_direction_keep_y`), `func_800EF1B8` (`add_assign_xz_direction`), `func_800EF214` (`add_assign_direction`), `func_800EEC30` (`set_direction`), `func_800EEBF0` (`set_direction_from_angles`), `func_800EEC70` (`set_horizontal_direction`), `func_800EF4E4` (`rotate_x_then_y`), `func_800EF5A0` (`rotate_xyz`), `func_800EF6A8` (`rotate_zxy`), `func_800EF7B0` (`rotate_yxz`), `func_800EF8BC` (`rotate_x`), `func_800EF934` (`rotate_y`), `func_800EF9A8` (`rotate_z`), `func_800EFD60` (`rotated_box_half_extents`), `func_800EF49C` (`normalize_angles`) | `bt_core::math::vec3` | The same effect as in `bt_core::math::trig`, which these call: with an angle just above the smallest normal float the product with 1/360 is subnormal, the console flushes it and goes on, the port's `truncate_to_i32` panics; and a product of a sine with a length or a coordinate near 10⁻³⁸ is subnormal. Without the switch about a third of the cases differ (772 of 2,300 for `rotate_x`, 106 of 517 for `normalize_angles`) | latent: the callers pass actor rotations, camera angles, stick-derived headings and speeds or distances; none decays towards 10⁻³⁸ | deviation (as for the trig functions) |
