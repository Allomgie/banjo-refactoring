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


## Step R-w3 (wave 4a): the rest of damage and targets (worker w3)

The plan's rest as assigned to this worker: 21 originals (10 of `core2/1EE27C0.c`, 8 of `core2/1EE4020.c` and 3 of `core2/1EC3810.c`; F1, F11, F12, F15 to F20 and F25 are on main or another part's), ported into two files of the step: `handlers.rs` (the dispatch of `core2/1EC3810.c`, the senders and options of `core2/1EE27C0.c`) and `draw.rs` (the draw functions and the target classes of `core2/1EE4020.c`). **No shared file is touched** (the step's rule): the plan's methods on `LifecycleFlags` and `BehaviourFlags` and its free functions over the actor's marker are `impl` blocks and functions of those two files (R-D's report asks for exactly that). No `PendingFramework` method is removed.

Specifications (one per TU, the same candidate; `damage_targets.toml` is K0's and K1's and is unchanged):
`verification/specs/bt_game_core/actors/framework/damage_targets_senders.toml` (`core2/1EE27C0.c`), `damage_targets_handlers.toml` (`core2/1EC3810.c`), `damage_targets_draw.toml` (`core2/1EE4020.c`, with the overlay `subaddiezone` loaded). Adapter: `port_tests/src/actors_framework_damage_targets.rs` (the dispatch to the helper), `port_tests/src/actors_framework_damage_targets_rest.rs` (a helper, no registry entry: the world of the rest), test `port_tests/tests/actors_framework_damage_targets.rs` (all four specifications; it prints, per function, the stub calls the original made, so a function whose hooks the cases never reach shows).

### Functions ported

| Original | Rust item | Cases | Traps | Mismatches | What the cases reach, and the traps |
|---|---|---|---|---|---|
| `func_80109EE0` | `LifecycleFlags::ignored_hit_sources_among` (`handlers.rs`) | 500 | 0 | 0 | halfword random; masks 0, 1, 0x7FFF, 0x8000, 0xFFFF, 0x10000, 0xFFFF0000, all ones: the mask's bits above 15 never count |
| `func_80109EEC` | `LifecycleFlags::set_ignored_hit_sources` | 500 | 0 | 0 | as above; the 16-bit store drops the high bits of the argument and keeps the word's upper half |
| `func_80109EF4` | `LifecycleFlags::heed_hit_sources` | 500 | 0 | 0 | as above; clears only low-half bits |
| `func_80109F08` | `LifecycleFlags::ignore_hit_sources` | 500 | 0 | 0 | as above; sets only low-half bits |
| `func_80109F18`, `func_80109F40`, `func_80109F68`, `func_80109F90` | `report_touch`, `report_strike`, `report_shot`, `ask_accepts_hit` (`handlers.rs`) | 500 each | 0 | 0 | the marker's actor is one of one to ten, of kind a or b (the descriptors are I19 getters, the message hook an I19 callback), the message flag half of the time (115 to 141 hook calls of 500 per sender; the others return -1); the argument NULL in a quarter, else a marker of the case; the reply is compared; **trap**: the other marker travels as the port's slot plus one and the hook's log gets the pointer, so a wrong message, a dropped argument or the marker passed as the argument shows in the log |
| `func_80109FB8` | `set_target_of` (`handlers.rs`) | 500 | 0 | 0 | the actor of the marker is one of one to ten; the whole vector (partner, link and all other words of every actor) is compared |
| `func_80109FE8` | `set_handlers_enabled` (`handlers.rs`) | 500 | 0 | 0 | clear flag 0, 1, -1, 2, 0x100, i32 extremes; only bit 0 of the marker's `actor_slot` halfword changes; **trap**: the parameter's sense is inverted against the port's `enabled` |
| `func_800EB15C` | `handlers_enabled` | 1000 | 0 | 0 | muted (a sixth), kind 0 (a sixth), the two game stubs in the original's order (multiplayer, then the main player's interaction only on 0), the marker without an actor (a third), the kind's flag through the real `func_80102F74` and the descriptors' random flag words (specials 0x08000000, bit 31); 60 and 48 kind lookups of 1000 |
| `func_800EB210` | `dispatch_contact` | 1000 | 0 | 0 | slots -2 to 4 and the extremes (a hook in two thirds of the cases); the getter is the framework's own (a third; the empty table) or the callback that hands out a table of five nullable callbacks (101, 108, 102 calls of the three hooks) |
| `func_800EB2DC` | `dispatch_hit` | 1000 | 0 | 0 | collidable bit half of the cases (`func_800EB15C` is asked first, the getter only for a collidable marker: the log shows the order); 208 hit-hook calls |
| `func_8010A730` | `draw_nothing` | 500 | 0 | 0 | no call, no write |
| `func_8010A73C` | `draw_nothing_with_model` | 500 | 0 | 0 | the input is one of the vector's actors; the real `func_801039E4` with its resource and cache callees, the actors with their resources acquired and hits set up (as K1-B's marker oracle); a marker with no model (0, 0xFFFF) in a quarter; 382 asset lookups |
| `func_8010A764` | `draw_with_kind` | 500 | 0 | 0 | the actor is one of three (its place from the list word), so a hook called for another actor shows; kind a or b; 241 and 259 hook calls |
| `func_8010A79C` | `draw_actor` | 500 | 0 | 0 | the three conditions in every combination (specials of the lifecycle and activity words and a drawn combination of the bits); 36 draws |
| `func_8010A828` | `set_target_classes` (`draw.rs`) | 500 | 0 | 0 | masks 0, 1, 0x7F, 0x80, 0xFF, 0x100, 0x1FF, -1, i32 extremes: only the low eight bits count; the halfword's other bits stay; the marker is one of 199 and the actor one of three |
| `func_8010A848` | `target_classes` | 500 | 0 | 0 | the eight bits, among random other bits |
| `func_8010A85C` | `BehaviourFlags::set_draw_mode` (`draw.rs`) | 500 | 0 | 0 | modes 0 to 0x1F, 0x10000, -1, i32 extremes: only the low nibble changes |
| `func_8010A874` | `collect_actors_for_draw` | 500 | 0 | 0 | zero to ten actors (no array in a tenth), model 0 in a fifth, visible in two thirds, a zone in two thirds with the flag stub answering 0 in half, masks with bit 7 (stored, never read) and none; 765 zone-flag calls, 1791 list insertions; the order of the calls (clear, camera, actors last to first, layers ascending) is compared |

The B-10 special values are on where a float input exists; none of these functions has one (integers, bits and pointers). Unit tests (`bt_game_core`, 12 new): the four hit-source accessors, the slot-to-hook index (-1 to 3, the extremes), the message argument, the target and the mute, the draw mode, the draw conditions of `draw_actor`, the hook of `draw_with_kind` and its panic, the draw layers' bits, and the fill's order, layers, skips and zone queries.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §6, F5 to F8, F28 (`flags.rs`) | the `impl` blocks of `LifecycleFlags` are in `handlers.rs`, `BehaviourFlags::set_draw_mode` is in `draw.rs` | the step may not edit shared files; R-D's report asks for it | `actors_framework_rd.md`, "Original-function ports that plans put into shared files" |
| §6, F26, F27 (`markers.rs`) | `draw::set_target_classes` and `draw::target_classes` (same signatures, over `DrawLayerMask`) | `markers.rs` is shared; the types are K0-D's `DrawLayer` and `DrawLayerMask` (K0's deviation) | `world/scene.rs` |
| Q-g3-12 (`messages.rs`: `marker_argument`) | `handlers::marker_argument` (public) and `argument_marker` is not needed: the senders pass the slot plus one | `messages.rs` is shared and the helper is not on main; assumption (a) of the plan | the oracle: the adapter maps it back for the log |
| F13 (`target`) | the store is the field `Actor::partner` (the name on main) | R-D/K0: both plans name the same word | `array.rs` |
| F29 (`CameraWorld`) | the bounds are `ActorWorld + SceneWorld + ViewWorld` | R-D put `camera_grid_position` in the new `ViewWorld` | `world.rs` |
| F22 (no bound named) | `W: ResourceWorld` (what `model_of` asks) | the group-1 function that runs for real | `model.rs` |
| §4, T5, C22 (`TargetClassMask::only`) | not used (K0's deviation stays) | `DrawLayerMask::only` panics for a layer of 8 or more | `world/scene.rs` |

Not deviations, for the reader: F1 (the move of `markers::handlers` to `handlers.rs`), F11, F12, F15 to F20 and F25 are not this step's. `markers::handlers` is used where it is.

### Narrowed domains and glitch candidates

None new. The panics below are where the original reads or calls through NULL (the plan's A4, and stage F's precedent); none is a glitch candidate, no DEVIATIONS row:

- `draw_with_kind` and `draw_actor` (for an actor that is drawn): "draw_with_kind: the kind has a draw hook" (A4: the original calls the hook without a NULL test).
- `collect_actors_for_draw`: "collect_actors_for_draw: a drawn marker has its prop" \[A\]: the original passes the marker's prop field on to the list's insertion; a marker of an actor in the grid has its prop.
- `set_target_classes`, `target_classes`, `draw_nothing_with_model`, `collect_actors_for_draw`: "the draw functions need an actor with a marker" (the original reads through the actor's first word).
- `set_handlers_enabled`: "set_handlers_enabled: the actor has a marker".
- `handlers_enabled` for a marker with an actor whose kind is `None`: stage F's "the actor has a kind" (the original calls through the NULL descriptor).
- `dispatch_contact` and `dispatch_hit` for a marker without a getter: stage F's "a marker in use has a getter of its handlers".

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80109F18` | plan unclear (the argument) | the argument is passed through a local whose address is taken (`*arg_ptr`), the message through a chain of masks: both only keep the build matching; the call is `func_8010114C(marker, 0x3E, arg)` like its three siblings. Nothing new |
| `func_80109FB8` | plan unclear (the offset) | the local struct's `pad[58]` then an `s32` puts the field at +0x3C (aligned), not +0x3A; the plan's +0x3C stands |
| `func_800EB15C` | unverifiable-adjacent (the bit tests) | the first test is the **word** at +0x18 (bit 0 of the halfword at +0x1A); the later test reads the **halfword** at +0x18 (bit 0, "has an actor"). The plan's C1 says so; the two tests are different bits |
| `func_8010A874` | [D] site | the model test is `!= 0` on the halfword at +0x14 (not "has a model": 0xFFFF counts as a model); the zone test is the byte at +0x78 being 0 and, else, the zone overlay's flag; the plan's order (model, visible, zone) is the C's. Nothing new |

### Findings

- **[D]** The decompilation declares the four senders, `func_80109EF4`, `func_80109F08`, `func_8010A73C` and `func_8010A85C` as `int` without a `return`: for the senders the reply stays in the result register and the oracle compares it; for the others the register holds a leftover and nothing is compared. `func_800EB2DC` tests `marker == 0` after the dereference. `func_8010A874` reuses its parameter as the loop variable. DECOMP_NOTES rows (`integration/decomp_notes.md`).
- **[A]** The oracle's world has the kind's flags, hook and message hook in the same descriptor layout for every function; a different layout in the real game's descriptors is the registry's (wave 5). The oracle cannot see a difference in the *index* of the actor when the world has one actor: the draw and target-class cases use three actors (and 199 markers) for that reason.
- **[A]** `draw_actor`'s three conditions are pure reads: their order cannot be seen by the oracle (the original and the port evaluate them in the same order; a swap is equivalent).
- **[E]** The reference point of `collect_actors_for_draw` is one value for all insertions of a pass (the original passes the address of one local); the stub logs the pointee.
- **[E]** `ContactSlot::hook_index` is the one place that says "other values do nothing" (O2).
- **[Q]** Q-g3-12 stays open for the coordinator: `handlers::marker_argument` is the slot plus one; it belongs in `messages.rs` with its inverse once a hook that reads the argument is ported (the dialog kit's `argument` helpers).
- **[Q]** The catalogue: the plan lists `HandlerEA_*` and `local_info` as aliases of `MarkerHandlers`; they view the **custom-hits** table (`CustomHits`), not the handlers table. The types fragment gives `Handler1099D0` and `O_EB2DC` (the two views of `func_800EC3C4`'s result), fields in offset order, and `ContactSlot`.

### Bridge, call sites and shared files

- Bridge methods replaced: `PendingFramework::draw_actor` by `draw::draw_actor` (`markers::draw_actor` is the call site; the coordinator switches it at integration, the method stays). The senders, the dispatch and the options replace no method; their call sites in other units (`func_8010D6E0`, the collision, 190 kinds) are not on main yet.
- Changes to code on main: `handlers.rs` and `draw.rs` (the declarations of step K0-D: the module docs now say what the step ported; the types and aliases are unchanged). Nothing else.
- Fragments (`workers/w3/integration/`): `mapping.toml` (the `rust_notes` of the three TUs), `types.toml` (`ContactSlot`, `MarkerHandlers` with its fields and two aliases), `decomp_notes.md`, `lib_rs.txt` (the helper's `pub mod` line; **the adapter's own line is already in `lib.rs`; the helper `actors_framework_damage_targets_rest` has no registry entry**). No `deviations.md` (no G finding), no `deferred.toml`, no `cargo_deps.txt`. Deferred entries closed: none (the plan names none).

### Mutation check (rest of the plan)

Job file `workers/w3/scripts/mutants.toml` (114 mutants in `handlers.rs` and `draw.rs`: every comparison, negation, boundary, mask, order of stub calls, which marker or actor a function takes, which message it sends, which layer it reads). Targets: the oracle test per group of functions; units: the unit tests of the two modules.

| Ticket | Mutants | Result |
|---|---|---|
| `w3-0002` (the full job) | 114 | 104 caught, 5 build-error, 4 survived, 1 caught-unit |
| `w3-0004` (`--only` the 10 that were not `caught`, after the fixes below) | 10 | 8 caught, 2 expected-equivalent |
| `w3-0005` (`--only m076,m112`, the two equivalent ones, submitted after the report was final so that the result's source hash is the final tree's; the last job: `workers/w3/mut/w3-0005/result.md`) | 2 | 2 expected-equivalent |

Together: **112 caught, 2 equivalent, 0 survived, 0 build-error, 0 not-applied, no `caught-panic`, `timeout` or `caught-unit` left.**

- `m015`, `m025`, `m026`, `m027`, `m109` (build-error): my mutant text (a double borrow, the slot filter written without its receiver, a type not in scope). Rewritten; caught.
- `m018` (survived; the kind of marker 0's actor asked): **a gap in the test.** The marker input was the decoded object, which has the id 0 in the case, so asking about marker 0 was the same marker. The test now takes the marker of one of the array's actors (ids from 1) and leaves the decoded one as a decoy; `set_handlers_enabled` gets its marker from three decoys. Caught.
- `m092` (survived; model 1 counts as none) and `m093` (caught by a unit test only; model 0xFFFF counts as none): **a gap in the test.** The specification's special values for a marker's model apply to decoded markers, and the fill's markers are built by hand. The built markers now draw 0, 1, 0xFFFF and random models. Caught by the oracle.
- `m076` (survived): equivalent. `LifecycleFlags::shadow_on_floor` and `visible` are two names of bit 16 (stage F and group 1 say so in `flags.rs`); the mutant reads the other name.
- `m112` (survived): equivalent. Bit 7 of the draw layers is stored and never read; the fill goes through layers 0 to 6 (the plan's C26, "stored, never read").

The condition order of `draw_actor` is not mutated: its three tests are pure reads, so a swap is equivalent and no mutant can tell (listed as an assumption above).

### Runs

Oracle runs until green: 10 (one red first: the senders' specification left the marker's handler word and table pointer random, which the model's `load` rejects; the others after each improvement of the cases: the stub-call counts, the actor index made visible, the decoy markers). Port gate runs: 4 (one red, `clippy::field_reassign_with_default` in a unit test, and one red, a rustdoc link). Runner gate: 3. `gate_full.sh 3 --no-stamp`: 1 run, green (392 tests passed, 229 s).
