# Plan: `actors::framework::expression` (from `overlays/su/expression.c`, `su/expressjoint.c`, `su/expressmorph.c`, decomp `dd255b2`)

Group-wide parts (world traits, handles, flag views, the open questions
Q-g1-…) are in `animation.md`. Declarations:
`workers/p4a/g1/src/expression.rs`, compiled.

## 1. Summary

The expression is an optional component of an actor with a face: a
**look-at** (the head turns towards the player or a given point, within
limits, and drifts back), a **joint part** (bone overrides of a
per-model preset, eased towards the pose the dialog box asks of its
speaker) and a **morph part** (vertex morph weights with hold timers,
driven the same way). A kind acquires it into one of the actor's
local-data blocks, updates it each frame, and the framework's pre-draw
hook applies it.

Shape: the component's state is the block's bytes (stage F: a local-data
block is a `Vec<u8>`), read and written through three **views**
(`ExpressionBlock`, `JointBlock`, `MorphBlock`) whose setters store at
once (Q-g1-1). The presets and the model table are ROM content in three
typed tables (`ExpressionTables`). Functions that only touch the block
are methods on a view; the update and the three draw-time functions
take the world and the actor's index and follow the pattern "read the
block's fields, make the up-calls, store".

## 2. Contract (ids C…)

Block offsets: header `+0x00` joint offset, `+0x02` morph offset,
`+0x04` look yaw, `+0x06` yaw limit, `+0x08` look pitch, `+0x0A` pitch
limit, `+0x0C` model (`s16`; its low byte at `+0x0D` indexes the model
table), `+0x0E` range, `+0x10`, `+0x11` the head's shares, `+0x12`
follows the dialog, `+0x13` look pause. Joint part: `+0x00` timer,
`+0x04` id, `+0x06` preset, `+0x08` intensity, `+0x0C` four weights,
`+0x1C` their sum, `+0x20` a value byte per weight. Morph part: `+0x00`
id, `+0x02` preset, `+0x05` row, `+0x06` enabled, `+0x08` the weights,
then the hold timers.

| Id | Original (callers) | Reads / writes | Calls | Stops | Raw / wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|
| C1 | `suexpression_entrypoint_0` (1), `_1` (3), `func_80800CF4` | r model table | – | none | the model is a `u8` (K&R): only the low byte of an id is looked up | models below 0xC and from 0xD2 on: no row (0.0, 0) | – |
| C2 | `_2` (TU) | r actor, marker +0x04 | no row: `model_centre`; a row with a head point and an actor drawn in this frame: the point buffer's point; else the position raised by the head height times the scale | a drawn actor with a head point and no point buffer: panic (the original reads through NULL) | – | the three paths | by value (O6) |
| C3 | `_3` (2), joint `_0`, morph `_0`, the two `func_80800000` | r presets | – | none | sizes rounded up to four | an id without a preset: size 0 | the port keeps the sizes: they lay out the block |
| C4 | `_4` (1) | w joint +4, +6; morph +0, +2 | – | none | – | – | the morph part first; the parts are not re-initialised, a preset of another size is the caller's risk |
| C5 | `_5` (1) \[D\], morph `_4` | w morph +6 | – | none | the byte as it comes (O1: stays `u8`; it is passed on to the morph renderer) | – | \[D\] the value is the caller's second register |
| C6 | `_6` (2), joint `_2`, `_1`, morph `_5`, `_3` | w the whole block | – | none | – | – | padding bytes are not written |
| C7 | `_7` (55) | w actor's local data, +0x94 bits 19..18 | `Actor::resize_local_data` | none | the slot is stored plus one in two bits | slots 0 to 2 | – |
| C8 | `_8` (56) \[D\] | as C7 | – | none | – | a slot without a block | the bits are cleared also without a block |
| C9 | `_9` (4), `_17` (23), `_18` (17) | w +0x12 / +0x0E / +0x13 | – | none | `_17` keeps the low 16 bits, `_18` the low 8 (`as`) | – | – |
| C10 | `_10` (56) | w joint, morph, +0x04, +0x08, +0x12, +0x13 | joint: `dialog_speaker` (only when +0x12 is set), then `dialog_expression`, `dialog_line_started`; morph: `dialog_speaker`, then the other two; look: `player_point(5)` when no target is given, the player sense is active and +0x13 is 0; C2's calls | C12's | – | range 0 (no limit) and the squared distance at the squared range (`<`); +0x13 values 0, 1 (cleared after the frame), 2 (stays); all four look fields 0: no look step at all | +0x12 is set to 1 at the end |
| C11 | `_12` (0), `_14` (3) | w +0x06 then +0x0A / +0x10 then +0x11 | – | **each value is converted and stored before the next is converted**; the conversion stops outside the `s32` range (`_12`) or the `u32` range (`_14`) | `_12` keeps the low 16 bits; `_14` the low 8 of 100 times the share | second argument 1e10 (the first is stored) | §2.1 |
| C12 | `_15` (TU), `_16` (TU) | w +0x04, +0x08 | – (C2's calls come first) | each float-to-int before its store; the stores of +0x04 lie before the pitch's part | the facing angles are the marker's packed rotation (9 bits each) | the angle at the limit (`<`, both sides), at 1.5 times the limit (`<=`), offsets at their limit; limit 0 (no easing) | §2.1 |
| C13 | `_13` (3) \[D\] | r +0x04, +0x08 | – | none | – | – | by value |
| C14 | `_19` (3) | r block | `bone_overrides_of(marker, the model row's capacity)`; then C17; then two `add_bone_override` (rotation; bones 0x12 and 1) when a look field is not 0 | none | the shares are percent: the head bone gets the share, the other bone 100 minus it | no override list: nothing | the first override's angles: minus pitch and plus yaw |
| C15 | `_20` (21), `_11` (2) | r +0x94 bits 19..18 | – | none | – | slot bits 0: `None` | – |
| C16 | joint `_3` | w joint +0, +8, +0xC.., +0x1C, +0x20.. | (the dialog's three, C10) | the float-to-`u32` of the intensity and of each value, each before its store | the intensity and the values are bytes | the timer at 0 (above: counts down; below: the default row; at: stays); the step's floor of 2; expression 0 (row -1: the default row) | §2.1 |
| C17 | joint `_4` (TU) | r joint | `bone_overrides(bone_matrices_of(actor))`; per bone: `add_bone_override` rotation, translation, scale in this order | none | the sign flags pick `intensity` or its negative per kind | every sign flag | the sums are per pose row in ascending order (float order as the original) |
| C18 | morph `func_808000EC`, `func_808002BC`, `_1` | w morph weights and timers | (the dialog's three) | none | – | a hold at 0 (`<=` takes the row's target); weights clamped to 0 and 1; a target of -1.0 leaves the weight; no row with the key: unreachable, panic (Q-g1-12 checked, §2.1) | targets start from the block's row |
| C19 | morph `_2` (via C15) | the vertex buffer's flag byte | `cached_model_of`; `vertices_for`; `model_vertices`; `model_section(AtOffset40)`; `apply_morph_weights`; when the preset transforms: `transform_morphed_vertices` (it sets bit 0 of the buffer's byte +0x17 first) | none | – | no cached model, no vertices: nothing | O8: the flag byte is the vertex buffer's (the renderer's), written by the up-call |

### 2.1 Exceptions

- **The morph row before the table (Q-g1-12, checked 2026-11-18).**
  `MorphBlock::choose_targets` (F32) with a line started and no row of
  the key panics with the message "expression morph: no row for the
  speaker's voice key" (the original reads the row before the table).
  DEVIATIONS row: "unreachable: every portrait's voice keys have a morph
  row, checked over the 17 presets (animation.md §11 Q-g1-12)".

- **C11, C12, C16: stores before stops (O7).** The setters and the two
  easing functions convert and store one value after the other. They are
  written through the views' single-field setters, in the original's
  order; no function gathers the new values first. Stopping inputs (O9):
  C11 a second argument of 1e10 (the first value is stored). C12: the
  angles are wrapped, so only a NaN reaches a conversion: a target with
  a NaN x (the yaw's conversion stops, nothing is stored) and a target
  with a finite x and z and a NaN y (the yaw offset is stored, the
  pitch's conversion stops). C16: the targets are bytes and the weights
  finite, so no input stops there; a unit test asserts the order of the
  stores instead.
- **C19, O8:** the write into the vertex buffer belongs to
  `ModelRenderWorld::transform_morphed_vertices` (documented there).
- **No `&mut` output.** `_2`, `_13` return values; `_3`'s three outputs
  are `ExpressionLayout`.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block in the actor's local data | game state (the kind's; Q-g1-1) | bytes, behind the views T10 to T12 |
| `D_80800D60_suexpression` (200 × 6) | initialised data | ROM content: `ExpressionModels` |
| `D_80801818_suexpressjoint` and the tables it points to | initialised data | ROM content: `Vec<JointPreset>` |
| `D_80801320_suexpressmorph` and its rows | initialised data | ROM content: `Vec<MorphPreset>` |
| the dialog's request (`D_8012B430` to `D_8012B432`, `core2/1EAEB40.c`) | another module's | `DialogWorld` (three up-calls) |

`bt_game` loads the three tables into `ExpressionTables`; the world
hands them out (`ExpressionWorld::expression_tables`).

## 4. Types (ids T…)

- **T1 `ExpressionModel { head_height: i16, head_point: i16,
  override_capacity: u8 }`**; **T2 `ExpressionModels(Vec<…>)`** with
  `FIRST_MODEL = 0xC`, `MODEL_COUNT = 0xC6` (the code's constants).
- **T3 `JointBone { bone: u8, signs: JointSigns, poses: Vec<[Vec3; 3]>
  }`** (per weight: rotation, translation, scale offsets, in the order
  of the nine floats); **T4 `JointSigns(u8)`** with three constants
  (bits 0, 1, 2: the sign of the first, second and third override the
  bone gets).
- **T5 `JointPreset { bones, rows: Vec<[u8; 4]>, id: i16, default_row:
  u8, weight_count: u8 }`**; `MAX_WEIGHTS = 4` (the block holds four
  weights).
- **T6 `MorphRow { key: i16, targets: [f32; 4], holds: [f32; 4] }`**,
  **T7 `MorphPreset { rows, id: i16, weight_count: u8,
  transforms_vertices: bool }`** (+0x08 is only tested: O1).
- **T8 `ExpressionTables { models, joints, morphs }`**; **T9
  `ExpressionLayout { header, morph, joint: usize }`**.
- **T10 `ExpressionBlock<'a>`**, **T11 `JointBlock<'a>`**, **T12
  `MorphBlock<'a>`**: views over `&'a mut [u8]`, with one getter and one
  setter per field of §2's layout (big-endian, as the original's
  memory); private fields. The look pause (+0x13) is a `u8` (O1: `_18`
  stores its argument as it comes and the code compares with 0 and 1);
  "follows the dialog" (+0x12) is a `bool` view (only 0 and 1 are
  stored).
- **T13 `DialogRequest { expression: i32, line_started: bool }`**: what
  a part gets from the dialog when its actor's model is the speaker.

Catalogue: `ExpressionBlock` (origin `ExpressionState1536`,
`Expression1864`, `SXH`), `JointBlock`
(`ExpressionJoint_suexpressjoint_entrypoint_2`, `_3`), `MorphBlock`
(`MorphParameters1358`), the presets (`SejEnt`, `SejItem`,
`Broad51MorphPreset`, `Broad51MorphRow`).

## 5. Functions (ids F…)

All fixed unless (p).

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `suexpression_entrypoint_0` | `ExpressionModels::head_height(&self, model: u8) -> f32` | P | C1 |
| F2 | `_1` | `ExpressionModels::override_capacity(&self, model: u8) -> u32` | P | C1 |
| F3 | `_2` | `head_position<W>(world, model: u8, marker: MarkerId) -> Vec3` | P | C2 |
| F4 | `_3` | `ExpressionTables::layout(&self, model: i16) -> ExpressionLayout` | P | C3 |
| F5 | `_4` | `ExpressionBlock::set_presets(&mut self, tables, id: i16)` | P | C4 |
| F6 | `_5` | `ExpressionBlock::set_morph_enabled(&mut self, enabled: u8)` | P | C5 |
| F7 | `_6` | `ExpressionBlock::init(&mut self, tables, model: i16, layout: ExpressionLayout)` | P | C6 |
| F8 | `_7` | `Actor::acquire_expression(&mut self, tables: &ExpressionTables, slot: usize, model: i16)` | P | C7 |
| F9 | `_8` | `Actor::release_expression(&mut self, slot: usize)` | P | C8 |
| F10 | `_9` | `ExpressionBlock::ignore_dialog_once(&mut self)` | P | C9 |
| F11 | `_10` | `update_expression<W>(world, actor: ActorIndex, target: Option<&Vec3>)`; helpers `update_joint`, `update_morph`, `look_at` | P | C10 |
| F12 | `_11` | merged with F34: `apply_morph<W>(world, actor)` | M (it only forwards the morph part) | C15, C19 |
| F13 | `_12` | `ExpressionBlock::set_look_limits(&mut self, yaw_limit: f32, pitch_limit: f32)` | P | C11 |
| F14 | `_13` | `ExpressionBlock::look_angles(&self) -> (f32, f32)` | P | C13 |
| F15 | `_14` | `ExpressionBlock::set_head_shares(&mut self, yaw_share: f32, pitch_share: f32)` | P | C11 |
| F16 | `_15` | `ExpressionBlock::look_towards(&mut self, head: &Vec3, target: &Vec3, facing_yaw: f32, facing_pitch: f32)`; the world's part (the head position, the marker's rotation) is the helper `look_at<W>(world, actor, target: &Vec3)` | P (split in two) | C12 |
| F17 | `_16` | `ExpressionBlock::decay_look(&mut self)` | P | C12 |
| F18 | `_17` | `ExpressionBlock::set_range(&mut self, range: u32)` | P | C9 |
| F19 | `_18` | `ExpressionBlock::set_look_pause(&mut self, pause: u32)` | P | C9 |
| F20 | `_19` | `apply_look_at<W>(world, actor)` | P | C14 |
| F21 | `_20` | `Actor::expression(&mut self) -> Option<ExpressionBlock<'_>>` | P | C15 |
| F22 | `func_80800CF4_suexpression` | `ExpressionModels::get(&self, model: i32) -> Option<&ExpressionModel>` | P | C1 |
| F23 | `func_80800000_suexpressjoint` | `ExpressionTables::joint_preset_of(&self, id: i32) -> Option<usize>` | P | C3 |
| F24 | joint `_0` | `ExpressionTables::joint_size(&self, id: i16) -> usize` | P | C3 |
| F25 | joint `_1` | `JointBlock::set_preset(&mut self, tables, id: i16)` | P | C6 |
| F26 | joint `_2` | `JointBlock::init(&mut self, tables, id: i16)` | P | C6 |
| F27 | joint `_3` | `JointBlock::ease(&mut self, preset: &JointPreset, request: Option<DialogRequest>, delta: f32)`; the up-calls are `update_joint`'s | P (split in two) | C16 |
| F28 | joint `_4` | `apply_joint_pose<W>(world, actor)` | P | C17 |
| F29 | `func_80800000_suexpressmorph` | `ExpressionTables::morph_preset_of(&self, id: i32) -> Option<usize>` | P | C3 |
| F30 | morph `_0` | `ExpressionTables::morph_size(&self, id: i16) -> usize` | P | C3 |
| F31 | `func_808000EC_suexpressmorph` | `MorphBlock::blend(&mut self, preset, targets: &mut [f32; 4], delta: f32)` | P | C18 |
| F32 | `func_808002BC_suexpressmorph` | `MorphBlock::choose_targets(&mut self, preset, targets: &mut [f32; 4], request: DialogRequest)`; the up-calls are `update_morph`'s | P (split in two) | C18 |
| F33 | morph `_1` | `MorphBlock::update(&mut self, preset, request: Option<DialogRequest>, delta: f32)` | P | C18 |
| F34 | morph `_2` | `apply_morph<W>(world, actor)` | P | C19 |
| F35 | morph `_3` | `MorphBlock::set_preset(&mut self, tables, id: i16)` | P | C6 |
| F36 | morph `_4` | `MorphBlock::set_enabled(&mut self, enabled: u8)` | P | C5 |
| F37 | morph `_5` | `MorphBlock::init(&mut self, tables, id: i16)` | P | C6 |

37 originals: 36 ported (three of them split into a block method and a
world helper), 1 merged (F12 into F34).

The original's functions take the block's address; the port's world
functions take the actor's index and find the block by the actor's
expression slot (F21), since a kind always passes its own actor's block
\[A: the 55 acquiring kinds keep the pointer `_7` returns or ask `_20`\].
`_10` and `_15` take the marker; the port takes the actor's index (the
actor of that marker).

World bounds: `ExpressionWorld` (the tables), `DialogWorld`,
`PlayerWorld` (`player_point`), `ModelWorld`, `ModelRenderWorld`,
`EngineWorld` (the frame time, the point buffers).

The framework's pre-draw (`model_draw.md` C24) calls F21, F20, F12, in
that order with the pose between them.

## 6. The cut

- `expression.rs`: T1, T2, T8 to T10, T13, F1 to F22 (the header, the
  look-at, the component's acquire and release, the update).
- `expression/joint.rs`: T3 to T5, T11, F23 to F28.
- `expression/morph.rs`: T6, T7, T12, F29 to F37.
- Long functions: `func_808002BC_suexpressmorph` (66 lines of mostly
  repeated table lookups) and `suexpression_entrypoint_15` (57) are under
  the limit. `_10` is cut by part (fixed): `update_joint`,
  `update_morph`, then the look step (`look_at` or `decay_look`).
- **The up-call split (fixed).** Where an original function mixes
  up-calls and stores into the block (`_10`, `_15`, joint `_3`,
  `func_808002BC`), the world helper makes the up-calls in the
  original's order, gathers their results (`DialogRequest`, the head
  position, the frame's step) and then calls the block's method. This is
  allowed by O7 because no store of the block lies between the up-calls
  of one part, and the up-calls depend on the block only through fields
  read before them (the part's id, +0x12, +0x13).
- Repeated blocks: the yaw and the pitch halves of `_15` are the same
  easing with different fields; one private `fn eased(offset: i16,
  limit: i16, angle: f32, facing: f32) -> i16`-style helper is
  **rejected** (§10): the yaw's store lies between them and the halves
  nest.

## 7. Idioms

- **The preset searches** (`func_80800000` twice, unrolled by four) are
  "the first preset whose id matches": `position`. The counts (22 and
  17) are the tables' lengths.
- **`_10`'s look condition** in the problem's terms: with a given target,
  look at it; else, if a player is sensed and the look is not paused,
  look at the player's head when in range (or without a range), else
  decay; a pause of exactly 1 ends with this frame.
- **`_15`**: the offsets are whole degrees; each easing step truncates
  (the dead zone is behaviour). The two "beyond 1.5 times the limit"
  decays are separate: the pitch's inside the yaw's branch, the yaw's
  outside.
- **Joint `_3`'s intensity** is a byte eased in float and truncated each
  frame.
- **Morph rows:** the targets start from the block's own row, are
  overridden by the speaker's row, then held.
- **F8** computes the layout, resizes the block (which zeroes it),
  initialises, then stores the slot.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| +0x04, +0x08 | look yaw, look pitch (offsets of the head, whole degrees) |
| +0x06, +0x0A | yaw limit, pitch limit |
| +0x0E | range (of the look-at; 0: unlimited) |
| +0x10, +0x11 ("split") | the head's share of the yaw and of the pitch, in percent; the rest goes to the neck bone |
| +0x12 | follows the dialog (cleared for one frame by `_9`) |
| +0x13 | look pause |
| joint "values" / "w" / "sum" | values (bytes, 0 to 100), weights, their sum |
| morph "unk_6" | enabled |
| model table +2, +4 | head point, override capacity |
| `func_800D52F4` / `52A4` / `5298` | the dialog's speaker, its expression (plus one), "a line started" |

## 9. For the specification and the adapter

- **State:** the actor with a local-data block as an object (the header
  and both parts as the layout says), the marker (+0x04, +0x10, the
  packed rotation), the three tables as objects of the case (their
  values come from the ROM image the runner loads, not from the
  specification), the player sense's state word, the frame time.
- **Values:** look pause 0, 1, 2; follows-the-dialog 0, 1; the enabled
  byte 0, 1, 2 (raw); weight counts 1 to 4; a block without a joint
  part, without a morph part, with neither.
- **Stopping inputs:** §2.1.
- **Thresholds:** C10 (the squared distance at the squared range), C12
  (the angle at the limit and at 1.5 times it, both signs; offsets at
  the limits), C16 (timer 0, step 2), C18 (hold 0, weight at 0 and 1,
  target -1.0).
- **Stubs:** `dialog_speaker` (special: the block's id),
  `dialog_expression` (0, and the values whose key has a row: a key
  without a row panics, Q-g1-12),
  `dialog_line_started` (`random_bool`), `player_point`, the model and
  render services of C2, C14, C17, C19.
- **Adapter derives:** nothing for the block (bytes). The tables are
  decoded from the image by the adapter with the same decoder `bt_game`
  uses, or by a test decoder: the porter reports which.
- **Unit tests only:** the views' field offsets (one test per view
  against a hand-built block); C16's store order; the split functions'
  call order against a recording world.

## 10. Considered and rejected

- **A typed `Expression` struct that is decoded, changed and encoded:**
  a stop between two stores would lose the first (C11, C12, C16); and
  the block is a `Vec<u8>` by stage F's decision. Views store at once.
- **`Option<Expression>` as a field of the actor** (the mapping's note):
  the slot bits and the local-data block are compared; Q-4a-3 decides
  the kinds' storage.
- **A helper for the two halves of `_15`:** the halves nest and the
  yaw's store lies before the pitch's computation (O7).
- **Taking the block out of the actor during the update:** a stop would
  leave the actor without its block; the pattern "read, up-call, store"
  needs no take.
- **`DialogRequest` read by the block's methods through a trait:** a
  view has no world; the helper passes the three answers in.
- **An enum for the look pause:** `_18` stores any byte (O1).

## 11. Open questions

The group's list is in `animation.md` §11. This unit's: Q-g1-1 (the
block as bytes behind views), Q-g1-12 (the morph row without a match;
checked 2026-11-18: unreachable, the port panics).
One more, local:

- **Q-g1-13. Who decodes the three ROM tables.** They are overlay data
  with pointers between them (a preset points to its bones, a bone to
  its poses). Options: (a) `bt_game`'s loader of ROM tables decodes them
  into `ExpressionTables` at start-up (the form the port uses for other
  overlay data); (b) the expression module exposes `fn
  decode(overlay_data: &[u8]) -> ExpressionTables`, so that the decoder
  is tested with the unit. Recommended: (b), called by (a).

## 12. Checks

- [x] Every function read in full; 37 in §5.
- [x] Contract complete; stops and wraps filled.
- [x] Thresholds with specials.
- [x] Tables are ROM content with their types; no values.
- [x] O1 (the look pause, the morph's enabled byte stay bytes; `bool`
      views where only 0 and 1 are stored), O4 (the slot's `Option`,
      the presets' `Option<usize>` for -1).
- [x] No `&mut` output except `targets` of F31/F32 (a scratch array the
      original threads through two functions of one update: it stays an
      in-out array, private to the morph part; no caller outside).
- [x] No duplicate type (grepped `bt_render::model::morph`,
      `bone_overrides` for the override kinds: `OverrideKind` is used).
- [x] Long functions cut; no signature over seven parameters.
- [x] Names by meaning; the "split" bytes are named after their use in
      `_19`.
- [x] No bodies, no formulas, no quoted C.
- [x] Compiled in `workers/p4a/g1` (`expression.rs`; the `Actor`
      methods as the trait `ActorExpression`).
- [ ] Not checked: which rotation component of the marker's packed word
      is the yaw and which the pitch in `MarkerPacked::rotation()` (the
      porter maps the two fields of `_15`); the ROM tables against
      Q-g1-12.
