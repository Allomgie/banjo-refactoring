## Findings: bt_game_core::actors::framework (damage and targets: `core2/1EE27C0.c`, `core2/1EE4020.c`; wave 4a, step K0-g3)

Step K0-g3 is one of the three leaf steps of the 4a core (INTERFACE §17,
table K0). Of the plan `g3/damage_targets.md` (32 originals) it ports the
level-0 core: 8 functions. The other 24 (the handlers and their senders, the
other accessors, the draw hook and the draw-list fill, the combat, effects and
collision targets of the TU) belong to K1, the plan's rest and other modules.
The functions call no other function; there is no stub.

Specification `verification/specs/bt_game_core/actors/framework/damage_targets.toml`,
adapter `port_tests/src/actors_framework_damage_targets.rs`, oracle test
`port_tests/tests/actors_framework_damage_targets.rs` (500 cases per function;
the harness helper `actors_framework_g3_support.rs` is shared with the other
three oracle tests of the step).

### Functions ported

| Original | Rust item (file) | Cases (traps) | Mismatches | Cases and traps |
|---|---|---|---|---|
| `func_8010A3E8` | `Actor::set_collision_scale` (`array.rs`) | 500 (6) | 0 | scales on multiples of 1/256 and one ulp off them, ±127.99, ±128.0, 129.0, ±8388608 (the stop), 8388607; **trap**: the float-to-integer conversion of `256 * scale` stops from 2^23 in magnitude (nothing is stored); **wrap**: the store keeps the low 16 bits (128.0 reads back as -128.0) |
| `func_8010A40C` | `Actor::collision_scale` (`array.rs`) | 500 | 0 | the halfword at +0x92 over its range |
| `func_8010A610` | `markers::is_collidable` | 500 | 0 | bit 9 of the marker's word +0x28 over random words and the specials around it |
| `func_8010A624` | `markers::clear_prop_flag` | 500 | 0 | bit 3 of the prop's flags (+0x0A): flags 0, 8, 0xFFF7, 0xFFFF and random |
| `func_8010A63C` | `markers::set_prop_flag` | 500 | 0 | as above |
| `func_8010A654` | `markers::replace_prop_flag` | 500 | 0 | sets for any non-zero word (1, -1, 2, 0x100, 0x7FFFFFFF, -2^31), **clears for 0**, returns the old bit |
| `func_8010A698` | `markers::prop_flag` | 500 | 0 | as above |
| `func_8010A800` | `markers::set_target_class` | 500 | 0 | classes 0 to 40 and 255; **wrap**: the shift count is the class modulo 32, a class from 8 to 31 (mod 32) stores an empty mask; only bits 8 to 1 of +0x28 change |

The adapter reads and writes exactly the bytes the functions touch (the actor's
halfword at +0x92, the marker's packed words at +0x24 and +0x28, the prop's flags
at +0x0A); the whole image of every object (actor, marker, prop) is compared after
the call. The prop is `CubePropRef(k)` for the prop's object `k`, as the shared model
of the framework's adapters maps a marker's +0x00.

Unit tests (`bt_game_core`): the collision scale (truncation toward zero, the wrap
at 128.0, the stop), the prop flag as bit 3, `replace_prop_flag` (old bit, set and
clear), `is_collidable` as bit 9, and the target class for all 256 values against
the original's arithmetic.

### Bridge, call sites and shared files

No `PendingFramework` method is replaced by this plan's functions. Shared files
touched: `array.rs` (the two `Actor` methods, F11 and F12, and the module doc) and
`markers.rs` (F15 to F20 and F25, `MarkerPacked::draw_layers` and `set_draw_layers`,
two private helpers, the module doc), as the step's rules allow. For the bridge of the
other plans of the step (the removal of three `PendingFramework` methods in
`world.rs`, `manager.rs`, the test world of `markers.rs`, `test_stubs.rs`): see
`actors_framework_player_sense.md` and `actors_framework_search_links.md`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| T5, C22 (`TargetClassMask::only` carries the wrap) | `set_target_class` computes the wrap inline and stores through `MarkerPacked::set_draw_layers(DrawLayerMask)`; it does not call `DrawLayerMask::only` | step K0-D renamed the plan's `TargetClass` and `TargetClassMask` to 4b's provisional `DrawLayer` and `DrawLayerMask` (`world/scene.rs`, not a file of this step), and its `only` asserts `layer < 8` | `world/scene.rs`: `DrawLayerMask::only` panics for layer 8 and above ("a draw layer is one of the marker's eight bits"), where the original stores an empty mask; the oracle's classes 8, 9, 15, 16, 31, 32, 33, 39, 40 and 255 need the wrap |

### Narrowed domains and glitch candidates

- `set_target_class` takes the plan's `DrawLayer(u8)` (fixed signature, F25, Q-g3-1);
  the original takes an `int`. A class below 0 or above 255 cannot be passed; the
  callers pass constants up to 6 and the constructor's classes 0 to 4. The
  specification draws `u8`. No panic: the type is the narrowing (accepted by the plan).
- A NULL marker or prop (the original reads through the pointer) panics with
  "the damage accessors need an actor with a marker" and "the prop accessors need a
  marker with a prop": \[A\] every actor given to these functions has a marker and
  every marker in use has a prop. Not a glitch candidate (stage F's precedent for the
  same reads).
- The stop of `Actor::set_collision_scale` (scale of 2^23 or more) is the console's
  stop, reproduced by `truncate_to_i32`; DEVIATIONS §1 row.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8010A3E8`, `func_8010A40C` | plan unclear (only the field's type) | the field is an `s16` at +0x92, read through `(f32)(s16) * 0.00390625f` (`func_8010A40C`); nothing new |
| `func_8010A610`, `func_8010A624`, `func_8010A63C`, `func_8010A654`, `func_8010A698` | plan unclear (what the handle is) | the handle is a pointer to the actor, whose first word is the marker, whose first word is the prop; bit 3 of the byte at prop +0x0B is bit 3 of the halfword at +0x0A. Nothing new |
| `func_8010A800` | plan unclear (the arithmetic) | `class_bit` is an `unsigned short`: `1 << class_idx` is cut to 16 bits, doubled and masked with 0x1FE, and `(old & 0xFE01) | field` is stored in the halfword at +0x2A. This is the wrap of the plan's C22; nothing new |

### Findings

- **[G, unknown]** `func_8010A3E8`: a scale of 128.0 or more (or below -128.0) wraps in the 16-bit field; from 2^23 the conversion stops the console. Reproduced. DEVIATIONS §1 row.
- **[G, latent]** `func_8010A800`: a class from 8 to 31 (mod 32) stores an empty mask, so the marker is in no draw layer. Reproduced. DEVIATIONS §1 row.
- **[E]** `Actor::collision_scale` (the method) and the field of the same name coexist; the field is the halfword (O1), the method the float.
- **[A]** `MarkerPacked::draw_layers` has no original function behind it (K1's `func_8010A848` will use it): only a unit test sees it; the oracle sees `set_draw_layers` through the marker's bytes.
- **[A]** The prop functions run over the port's `PendingFramework::cube_prop` until group 2's props are ported; the oracle's world hands out the case's prop object.
- **[Q]** 4b's provisional `DrawLayerMask::only` (see the deviation) should follow the original's wrap or K1's `set_target_classes` will meet the same question. For the 4b planner.


## Step K1 (wave 4a)

Ported (no oracle entry yet): `func_8010A5B0`, `func_8010A570`, `func_8010A590` as `markers::set_collidable(world, actor, on) -> bool` (merged: the two wrappers are the two values). No deviation.


## Step K1-c3 (wave 4a)

`markers::set_collidable` (`func_8010A5B0`, with `func_8010A570` and `func_8010A590` as the values 0 and 1) is compared in `damage_targets.toml` (entries `set_collidable`, `set_collidable_off`, `set_collidable_on`; 500 cases each, 0 mismatches). The actor is the K0 `Actor` layout (marker, prop); `func_8010A610` runs for real in the original (same TU, `callees = "tu"`). Cases: the marker's word +0x28 with bit 9 set and clear (specials 0, 0x200, 0xFFFFFDFF, 0xFFFFFFFF), the set value 0, 1, -1, 2 and the extremes (a non-zero value sets). No mismatch, no change to K1's code. The old bit is the result; only bit 9 of the word changes (the whole marker image is compared).
