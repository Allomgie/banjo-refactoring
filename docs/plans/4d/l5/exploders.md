# Plan: `subsystems::effects::exploder` with `::skeleton` (group 4d L5, unit 6)

From `ch/exploder.c` (31) and `ch/skeletonexplode.c` (20); decomp
`dd255b2`. Crate `bt_game_core`. The group's section (§0) and the
progress note: `water_presets.md`.

## 1. Summary

Two ways of blowing a model apart. The **exploder** spawns a helper
actor that takes over the source's model (or a model by id) as a posable
model instance, makes one piece per bone (from the source's animated
pose or the skeleton's rest pose), throws them away from a centre with
random speed, spin and gravity, lets them bounce on the map (a sphere
cast on alternate frames) with an impact sound and dust, poses the bones
from the pieces when the renderer asks (message 0x1F), and fades out
when no piece is left. Wave 5 tunes it through fourteen entry points
(ranges, sections, bones, radius, sound, bounces, dust, model) and starts
it through three (by actor, by integer position, by model id). The
**skeleton explosion** is a lighter variant: pieces with pivots and
spins, a ray cast per frame, a bounce sound set, sections and a light
group, a five-second fade.

Shape: two `ActorInfo<W>` entries; the exploder's header and pieces in
`KindBlock` slots 0 and 1, the skeleton's pieces in slot 0, its state in
slot 1 and its ranges in the actor's local (R-local); the starts are
deferred calls (`DeferredHook<W>`); the tuning entries are `EffectsWorld`
methods (NEW; 5-0 §5.3: 4d names them).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "Head" is
the exploder's slot 0, "pieces" its slot 1. "The instance calls" are the
model instance functions of `bt_render` (`func_800AE020` allocate,
`func_800ADFE0` free, `func_800AE080` its model, `func_800ADD80` the
skeleton, `func_800ADEC4` a bone's matrix, `func_800AE124` the bone
count, `func_800ADE50` a bone's rotation, `func_800AE630` a bone's
position; `func_800DF72C`, `func_800DF744`, `func_800DF758`,
`func_800DF6BC` the model's sections and light group), through
`ModelWorld` (R-lower).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chexploder_entrypoint_0`; the registry | – | – (the descriptor: update C3, the empty alternative update, the standard draw `func_801018A4`, on remove C29, first update C2, message C4) | none | – | none | – | the descriptor's data | – |
| C2 | `func_8080000C_chexploder`; first update | – | – (empty) | none | – | none | – | – | – |
| C3 | `func_80800014_chexploder`; update | state | state 1 and C6 answers 0: state 2 (`start_animation`), the fade (`subaddiefade_entrypoint_3`, kit), `func_8010A800(actor, 2)` (framework) | as C6 | – | none | state 1 with pieces and without; other states | – | – |
| C4 | `func_808000C0_chexploder`; message hook | head's models | 0xAB: the standard draw with the frame's list (`func_80101080`); 0x1F: C5 with the argument; 0x95: the models set again (`func_80103140`); `true`; others `false` | as C5 | `message` | none | the three and another | – | – |
| C5 | `func_80800154_chexploder`; C4 | head, pieces, scale | the skeleton of the model (`func_800B27E0`); the pre-draw hook (`func_801015D0`); the instance's skeleton; per piece the matrix: identity, + rest, + position / scale, pitch-yaw-roll, − rest (`bt_core` matrix stack), the bone's matrix; the sections: begin, then section `i` for 1 to the count | none (scale 0 gives an infinity, no stop) | – | none | pieces 0 and more; sections 0 and more | the matrices | – |
| C6 | `func_808002FC_chexploder`; C3 | head (sound timer, radius, max bounces), pieces | the frame time; the frame parity (`func_8001210C`); the sound timer + dt; per active piece: spins, gravity, the lookahead (2 dt) and step (dt), the world point (rest × scale + position + the actor's); beyond 3500 of the actor: inactive; colliding pieces on their parity frame: the sphere cast (`func_800BF340`, `world::spatial`, with the actor's +0x14 word and the radius); a hit with bounce allowed: speed, reflection, × 0.35, spins × 0.35, bounces + 1, over the max or too slow (2 dt speed < 10): inactive; else C7; no hit: bounce allowed from now; the step; C8; the count of the active | none | – | `bounces + 1` on a `u8` (`wrapping_add`; reachable only with a max of 255 or more) | the distance at 3500; parity; max bounces at the count; speed at 10 / (2 dt) | the frame parity | – |
| C7 | `func_8080067C_chexploder`; C6 | head (timer, impact sound, muted, options), the piece's bounces, the territory bit 0 | timer ≥ 0.1 (not less: a NaN passes): a sound and not muted: the ROM row `impact_sound − 1`: **random** pitch in the row's range; `set_default_sound`, the default pitch (− (bounces − 1) × step), the default volume (− bounces × 4000 + 4000), `play_pooled_sound(7, territory bit 0, position, the script)`; option 0x100: muted; the timer := 0 | **the row's index** past the ROM table (O5 panic "exploder impact sound outside the table") | `impact_sound` as it comes | none | timer at 0.1; sound 0, 1 and the last; bounces 1 and 2 | the row by index (O14) | – |
| C8 | `func_80800834_chexploder`; C6 | the piece's bounces and velocity, head's dust kind and scale | bounces < 3 and speed² ≥ 90000: by kind 1 to 4: slot 0x18, the common dust script and the kind's at the point with the dust scale | none | `dust_kind` (others: nothing) | none | bounces 2, 3; speed² at 90000; each kind and 0, 5 | – | – |
| C9 | `func_80800A18_chexploder`; C25, C26 | writes head's defaults | the ranges, radius (scale × 30), max bounces, sections 0, sound 0, dust 0 and 1; C21 (1, hidden), C21 (2, shown) | **the radius's conversion** (`truncate_to_i32`) | – | `as i16` | – | – | – |
| C10 | `func_80800AC8_chexploder`; C25, C26 | head's count, pieces | the skeleton; the source's animation (`func_80104248`) posed on the instance (`func_8008C238`, `func_8008AEDC`); the bone count; the pieces' block; per piece: its bone (`dbskeleton` 4), its rotation (`func_800F2C1C` of the bone's matrix); the pose applied again (`func_8008C200`); per piece: the rest point, turned by the actor's rotation, × scale + position, the angles to the centre, position 0, velocity 1000 along them; option 0x10: no collision; bone 3: active by option 0x20, others active; the sound timer := 1e10; the actor's rotation 0 | none | – | none | options 0x10, 0x20; bone 3 | the pieces' vector | – |
| C11 | `func_80800D7C_chexploder`; C25, C26 | as C10 | the skeleton; the bone count (`dbskeleton` 0); per piece: bone, rest point (`dbskeleton` 2), position 0, the angles from the world point to the centre, velocity 1000, rotation (0, yaw, 0); options and bone 3 as C10; timer 1e10; rotation 0 | none | – | none | as C10 | – | – |
| C12 | `func_80800F74_chexploder` [the second argument unread]; C25, C26 | head's ranges, pieces | per active piece **random**: speed, gravity, spin x, spin z (four draws, in this order); the velocity's length := speed (twice, the same result); gravity and spins stored | **three conversions** (`truncate_to_i32`) | – | `as i16` each | – | – | – |
| C13 | `func_808010E0_chexploder`; C25, C26 | the source, the actor's lifecycle bit 16 | option 2: the camera shake (`func_800E1610`, the code's values, at the actor); 1: the rumble (`func_80018820`); a source and 8: the source removed (`func_800FFAB0`); 0x40: the actor's lifecycle bit 16 cleared | none | – | none | each bit; no source | – | – |
| C14 | `func_80801188_chexploder` [the third argument unread]; C25, C26 | the territory word's bits 24 and 21 | the model's test (`func_800B26F0`): bit 24 set, bit 21 cleared | none | – | none | the test true and false | – | – |
| C15 | `chexploder_entrypoint_3` [D: K&R copy, the position in the second register]; wave 5 (44 TUs) | – | a position: copied; else the source's position (`func_80103DFC`); option 4: `func_8010A570(source)`; the deferred call of C25 with the source's marker, the position's three words and the options | none | the position's words as float bits | none | a position and none; option 4 | – | – |
| C16 | `chexploder_entrypoint_4`; wave 5 (7) | – | the integer vector to floats; C15 | none | – | none | – | – | – |
| C17 | `chexploder_entrypoint_5`; wave 5 (5) | – | the marker (or 0); the id and the position packed as halfwords; option 4: `func_8010A570` [D: the source in its register]; the deferred call of C26 with the marker, the two packed words, yaw, scale, options | **the position's three conversions** (`truncate_to_i32`) | yaw and scale as float bits [D: the C declares `s32`; the porter confirms the callers pass floats] | `as i16` | a source and none | – | – |
| C18 | `chexploder_entrypoint_6`, `_7`, `_8`; wave 5 | head's speed, gravity, spin ranges | – | **the conversions** (`truncate_to_i32`; `_8`'s minimum through `int` explicitly) | – | `as i16` | – | – | – |
| C19 | `chexploder_entrypoint_10`, `_11`; wave 5 (5, 1) | the pieces' active bits | per piece: `_10` active iff its bone is in the list; `_11` inactive if it is | none | the list ended by −1 (ROM) | none | an empty list; a bone listed twice | the list without its end mark | – |
| C20 | `chexploder_entrypoint_12` to `_16`; wave 5 | head's radius (× the actor's scale), impact sound (low byte), max bounces, dust kind and scale, model; `_16` sets the models again | **`_12`'s conversion** (`truncate_to_i32` of radius × scale) | `_13`'s sound: the low byte | `_12`: `as i16` | – | – | – |
| C21 | `chexploder_entrypoint_9`; C9, wave 5 (18) | head's sections | the byte `index` := value; the count := max(count, index) | **the index**: past the sections' bytes the original writes into the header (O5 panic "exploder section outside the list") | `value` the low byte | none | index 1, 2 and the last | – | – |
| C22 | `chexploder_entrypoint_1`; the deferred call of C15 | the source, the new actor, head | the source (`func_80106790`); the exploder spawned at it; the local := the centre (the three words as floats); rotation and scale from the source; the marker's instance allocated if none; the models from the source's marker; options; the source's lifecycle bit 16 cleared; `func_80108944`; C14; the behaviour bit 1 cleared; the models set; C9; animated: C10 else C11; `func_80101074`; message 0x90 with the model to the source; C12; C13 | as C9, C12 | the centre's words | none | animated and not | – | – |
| C23 | `chexploder_entrypoint_2`; the deferred call of C17 | as C22 | the exploder spawned at the position with the yaw; the source (or none); scale; the local := the position; a source: `func_80101074`, message 0x8D with the id: answered > 0: `func_80101038(local)`; head's models := (id, 0), options; a source: `func_80108944`, behaviour bit 25 cleared; the models set; C14; C9; a source with option 0x80 and animated: C10, else C11 without it; a source: `func_80101074`, message 0x90; C12; C13 | as C22 | – | none | a source and none; option 0x80 | – | – |
| C24 | `func_80800078_chexploder`, `func_80800034_chskeletonexplode`; on remove of both kinds | the marker's instance (+0x10) | an instance: freed, 0 | none | – | none | an instance and none | – | – |
| C25 | `chskeletonexplode_entrypoint_9`; the registry | – | – (the descriptor: update C27, `follow_path`, the standard draw, on remove C24, first update C26, message C33) | none | – | none | – | – | – |
| C26 | `func_80800000_chskeletonexplode`; first update | the actor's timer, the cooldown | both 0 | none | – | none | – | – | – |
| C27 | `func_808001BC_chskeletonexplode`; update | the timer, pieces (slot 0), the piece count (the low nine bits of +0x6C) | the timer below 5: + dt, else the fade; per piece in flight: step, world point, ray of two steps; fallen 2000 below the actor: landed; a map hit (`func_800BEF00`, the code's filter): the step shortened to the hit (× 0.9 of the ratio), reflected, × 0.35, spins × 0.35, below 250: landed; C28 at the hit; no hit: drag 0.95 flat, gravity from the local × the frame time (a second call), the spin added and × 0.99; the step added; none in flight: the fade | none | – | none | timer at 5; 2000; speed 250; dist at the reach | – | – |
| C28 | `func_8080007C_chskeletonexplode`; C27 | the cooldown, the sound set | the cooldown > 0: − dt; else by set 1 to 7 a one-shot sound (`audio::play_one_shot`, the set's ROM sound); the cooldown := 0.25 | none | the set (others: no sound) | none | cooldown at 0; each set and 8 | – | – |
| C29 | `func_808004DC_chskeletonexplode` [D: the models as `u16` from `int`]; C31 | the new actor from the source | rotation, scale; the models set; three presentation bit fields copied | none | – | the models' `as u16` | – | – | – |
| C30 | `func_80800594_chskeletonexplode`; C31 | the local's ranges and gravity | – (the code's defaults) | none | – | none | – | – | – |
| C31 | `chskeletonexplode_entrypoint_0`; the deferred call of C38 to C40 | the source, the new actor | the centre (integers to floats); the source; spawned at it; the source again; C29; the instance if none; the source's lifecycle bit 16 cleared; C30; animated: C32 else C33b; the section count, sound set, light group 0; the marker's flag (+0x18 bit 0): `func_80101074`, message 0xF to the marker (`func_8010114C`); per piece **random**: the speed (÷ 1000 as the velocity's factor), three spins — four draws | none | – | none | animated and not; the flag set and not | – | – |
| C32 | `func_808005CC_chskeletonexplode`; C31 | the piece count, pieces | the skeleton; the animation; the pose applied; the pose's points (`func_8008C27C`); the bone count into +0x6C's low nine bits; the pieces' block; per piece: bone, rotation, position, the yaw to the centre less the actor's, pivot, position − pivot, **random** the elevation offset then the yaw offset (two draws), velocity 1000, in flight; a second loop over pieces in state 4 (never: dead, kept) | none | – | none | – | the count's nine bits (a 9-bit field) | the second loop |
| C33b | `func_80800894_chskeletonexplode`; C31 | as C32 | the skeleton; the bone count; per piece: pivot, position 0, the yaw to the centre, rotation (0, yaw, 0), **random** two draws as C32, velocity, in flight; the actor's rotation 0 | none | – | none | – | – | – |
| C33 | `func_8080100C_chskeletonexplode`; message hook | – | 0x1F: C34; `true`; others `false` | none | `message` | none | – | – | – |
| C34 | `func_80800E88_chskeletonexplode`; C33 | pieces, slot 1's sections and light group, the actor's alpha (+0x9B) | the skeleton; pre-draw hook; the instance's skeleton; per piece the matrix (as C5 without the scale); begin; the section list; a light group: `func_800DF6BC(group, alpha)` | none | – | none | light group 0 and not | – | – |
| C35 | `chskeletonexplode_entrypoint_1`, `_2`; no caller | the local's speed and spin ranges | – | none | – | none | – | – | – |
| C36 | `chskeletonexplode_entrypoint_3`; wave 5 (5) | slot 1's sections | value := at `index`; count := max(count, index) | **the index** past the list writes into the sound set (O5 panic "skeleton explosion section outside the list") | – | none | – | – | – |
| C37 | `chskeletonexplode_entrypoint_4`, `_5`; wave 5 | slot 1's sound set, light group (low bytes) | – | none | the low bytes | `as u8` | – | – | – |
| C38 | `chskeletonexplode_entrypoint_6`; wave 5 (1) | – | the position to integers (`bt_core`); the deferred call of C31 with the marker, the position, the two models | the conversions (in `bt_core`) | – | none | – | – | – |
| C39 | `chskeletonexplode_entrypoint_7`; wave 5 (7) | the marker's models (+0x14, +0x16) | as C38 with the marker's models | as C38 | – | none | – | – | – |
| C40 | `chskeletonexplode_entrypoint_8`; wave 5 (1) | as C39 | the short position widened; the deferred call | none | – | none | – | – | – |

**Exceptions.** O6: none. O7: C24's two originals are identical (a
merge, one function with both aliases); C10 and C11's option and bone 3
tail is one helper (`activate_piece(piece, options)`); C5 and C34's
matrix per piece is one helper (`piece_matrix(rest, position, rotation)`,
the scale applied by C5's caller); C32 and C33b's velocity throw is one
helper (`throw_piece(rng, yaw) -> Vec3`, the two draws in order). O9:
C17's conversions lie before the deferred call (no store before them).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the exploder's slot 0 (0x60 bytes) | game state | `ExploderHead` (T1) |
| the exploder's slot 1 (0x3C × count) | game state | `Vec<ExploderPiece>` (T2) |
| the skeleton's slot 0 (0x40 × count), slot 1 (0xF6 bytes) | game state | `Vec<SkeletonPiece>` (T4), `SkeletonExplosion` (T5) |
| the skeleton's local (+0x18 to +0x37) | game state | `SkeletonLocal` (T6) (R-local) |
| the exploder's local (+0x18: the centre) | game state | `ExploderLocal { centre: Vec3 }` (R-local) |
| the impact sound rows, the dust scripts, the sound sets, the descriptors | ROM content | by symbol (O14) |
| the piece count in +0x6C's low nine bits (`unk6C_0`) | 4a's field | L1: 4a g2's `ActorIds` view `kind_value` (a demand, Q-4dL5-15); the skeleton's accessor `piece_count` |
| the marker's instance (+0x10) and models (+0x14, +0x16) | 4a's `Marker` | 4a's names |

## 4. Types (ids T…)

- **T1 `ExploderHead`** (fixed; `KindState`): `speed_range: [i16; 2]`,
  `spin_range: [i16; 2]`, `gravity_range: [i16; 2]`, `radius: i16`,
  `max_bounces: i16`, `impact_sound: u8` (1-based, 0 none) [O4 not
  applied: the setter stores a byte as it comes; `impact_row() ->
  Option<usize>`], `dust_kind: DustKind`, `models: [u16; 2]`, `sections:
  ExploderSections` (count and the bytes after it, +0x18 to +0x53),
  `options: ExploderOptions`, `muted: u8` [O1 → `bool`: 0 and 1],
  `dust_scale: f32`, `sound_timer: f32`. The piece count (+0x0E) is the
  pieces' vector's length (the adapter derives it).
- **T2 `ExploderPiece`** (0x3C; fixed): `position`, `rest`, `velocity`,
  `rotation: Vec3`, `spin: [i16; 2]` (x, z), `gravity: i16`, `active`,
  `no_collide`, `can_bounce` (the bits of +0x36/+0x37, O1: `bool`),
  `bounces: u8`, `bone: u8`.
- **T3 `ExploderOptions(pub i32)`** [O2, open]: `RUMBLE = 1`, `SHAKE =
  2`, `DETACH_SOURCE = 4`, `REMOVE_SOURCE = 8`, `NO_COLLIDE = 0x10`,
  `KEEP_BONE_3 = 0x20`, `CLEAR_SOURCE_BIT = 0x40`, `FROM_POSE = 0x80`,
  `ONE_IMPACT_SOUND = 0x100`. `DustKind(pub u8)` [O2]: `NONE`, 1 to 4.
- **T4 `SkeletonPiece`** (0x40): `position`, `pivot`, `rotation`,
  `velocity`, `spin: Vec3`, `state: PieceState` [O2 newtype: `IN_FLIGHT
  = 1`, `LANDED = 2`; the dead loop's 4 named `POSED`].
- **T5 `SkeletonExplosion`** (`KindState`): `cooldown: f32`, `sections:
  SkeletonSections` (count and up to 59 values), `sound_set: u8`,
  `light_group: u8`.
- **T6 `SkeletonLocal`**: `spin_max` (+0x18), `speed_min` (+0x28),
  `speed_max` (+0x2C), `spin_min` (+0x30), `gravity` (+0x34); the bytes
  between kept as `unknown_1c: [u8; 12]` (unread).
- Real: `DeferredHook<W>` (4a), `IntVec3`, `ShortVec3`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chexploder_entrypoint_0` | `exploder::exploder_entry<W>() -> ActorInfo<W>` | ported | C1 | fixed |
| F2 | `func_8080000C_chexploder` | private `exploder_first_update` (empty) | ported | C2 | fixed |
| F3 | `func_80800014_chexploder` | private `exploder_update` | ported | C3 | fixed |
| F4 | `func_808000C0_chexploder` | private `exploder_on_message` | ported | C4 | fixed |
| F5 | `func_80800154_chexploder` | private `pose_exploder(world, actor, model: i32)` | ported | C5 | fixed |
| F6 | `func_808002FC_chexploder` | private `move_pieces(world, actor) -> i32` (helpers: `bounce_piece`) | ported | C6 | fixed |
| F7 | `func_8080067C_chexploder` | private `impact_sound(world, actor, piece, point)` | ported | C7 | fixed |
| F8 | `func_80800834_chexploder` | private `impact_dust(world, actor, piece, point)` | ported | C8 | fixed |
| F9 | `func_80800A18_chexploder` | private `set_defaults(world, actor)` | ported | C9 | fixed |
| F10 | `func_80800AC8_chexploder` | private `pieces_from_pose(world, actor, source, centre, options)` | ported | C10 | fixed |
| F11 | `func_80800D7C_chexploder` | private `pieces_from_skeleton(world, actor, centre, options)` (the unread source dropped) | ported | C11 | fixed |
| F12 | `func_80800F74_chexploder` | private `throw_pieces(world, actor)` | ported | C12 | fixed |
| F13 | `func_808010E0_chexploder` | private `apply_options(world, actor, source: Option<ActorIndex>, options)` | ported | C13 | fixed |
| F14 | `func_80801188_chexploder` | private `mark_model_options(world, actor, model: i32)` | ported | C14 | fixed |
| F15 | `chexploder_entrypoint_3` | `EffectsWorld::explode(source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions)` (NEW) | ported | C15 | fixed |
| F16 | `chexploder_entrypoint_4` | `EffectsWorld::explode_at(source, position: &IntVec3, options)` (NEW) | ported | C16 | fixed |
| F17 | `chexploder_entrypoint_5` | `EffectsWorld::explode_model(source: Option<ActorIndex>, model: i32, position: &Vec3, yaw: f32, scale: f32, options)` (NEW) | ported | C17 | fixed |
| F18 | `chexploder_entrypoint_6`, `_7`, `_8` | `EffectsWorld::{set_exploder_speed, set_exploder_gravity, set_exploder_spin}(actor, min: f32, max: f32)` (NEW) | ported (3) | C18 | fixed |
| F19 | `chexploder_entrypoint_9` | `EffectsWorld::set_exploder_section(actor, index: i32, shown: i32)` (NEW) | ported | C21 | fixed |
| F20 | `chexploder_entrypoint_10`, `_11` | `EffectsWorld::{keep_exploder_bones, drop_exploder_bones}(actor, bones: &[i16])` (NEW) | ported (2) | C19 | fixed |
| F21 | `chexploder_entrypoint_12` to `_16` | `EffectsWorld::{set_exploder_radius(actor, i32), set_exploder_impact_sound(actor, i32), set_exploder_max_bounces(actor, i32), set_exploder_dust(actor, DustKind, f32), set_exploder_model(actor, i32)}` (NEW) | ported (5) | C20 | fixed |
| F22 | `chexploder_entrypoint_1` | `exploder::explode_later<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C22 | fixed |
| F23 | `chexploder_entrypoint_2` | `exploder::explode_model_later<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C23 | fixed |
| F24 | `func_80800078_chexploder`, `func_80800034_chskeletonexplode` | `exploder::release_model_instance<W>(world, actor)` (an `ActorHook<W>`, both descriptors) | merged (identical) | C24 | fixed |
| F25 | `chskeletonexplode_entrypoint_9` | `skeleton::skeleton_explosion_entry<W>() -> ActorInfo<W>` | ported | C25 | fixed |
| F26 | `func_80800000_chskeletonexplode` | private `skeleton_first_update` | ported | C26 | fixed |
| F27 | `func_808001BC_chskeletonexplode` | private `skeleton_update` (helper `move_skeleton_piece`) | ported | C27 | fixed |
| F28 | `func_8080007C_chskeletonexplode` | private `bounce_sound` | ported | C28 | fixed |
| F29 | `func_808004DC_chskeletonexplode` | private `inherit_from_source(world, actor, source, models: [u16; 2])` | ported | C29 | fixed |
| F30 | `func_80800594_chskeletonexplode` | private `SkeletonLocal::default_ranges` | ported | C30 | fixed |
| F31 | `chskeletonexplode_entrypoint_0` | `skeleton::explode_skeleton_later<W>(world, arguments: &[u32])` (a `DeferredHook<W>`) | ported | C31 | fixed |
| F32 | `func_808005CC_chskeletonexplode` | private `skeleton_pieces_from_pose` | ported | C32 | fixed |
| F33 | `func_80800894_chskeletonexplode` | private `skeleton_pieces_from_rest` (the unread source dropped) | ported | C33b | fixed |
| F34 | `func_8080100C_chskeletonexplode` | private `skeleton_on_message` | ported | C33 | fixed |
| F35 | `func_80800E88_chskeletonexplode` | private `pose_skeleton(world, actor)` | ported | C34 | fixed |
| F36 | `chskeletonexplode_entrypoint_1`, `_2` | `skeleton::{set_skeleton_speed, set_skeleton_spin}<W>(world, actor, min, max)` | ported (2, no caller) | C35 | fixed |
| F37 | `chskeletonexplode_entrypoint_3` | `EffectsWorld::set_skeleton_section(actor, index: i32, value: i32)` (NEW) | ported | C36 | fixed |
| F38 | `chskeletonexplode_entrypoint_4`, `_5` | `EffectsWorld::{set_skeleton_sound_set, set_skeleton_light_group}(actor, i32)` (NEW) | ported (2) | C37 | fixed |
| F39 | `chskeletonexplode_entrypoint_6` | `EffectsWorld::explode_skeleton(actor, position: &Vec3, models: [i32; 2])` (NEW) | ported | C38 | fixed |
| F40 | `chskeletonexplode_entrypoint_7` | `EffectsWorld::explode_skeleton_at(actor, position: &Vec3)` (NEW) | ported | C39 | fixed |
| F41 | `chskeletonexplode_entrypoint_8` | `EffectsWorld::explode_skeleton_at_short(actor, position: &ShortVec3)` (NEW) | ported | C40 | fixed |

51 originals: 51 planned (F18 three, F20 two, F21 five, F36 two, F38 two),
one pair merged (F24), none split, deferred or dropped. F36: "No caller
in the game (decomp dd255b2)". The fnindex rows `func_80103140` and a
second `func_80801188_chexploder` under `ch/exploder.c` are artefacts of
the index (the first is a framework function, the second the same
function); not counted.

Bounds: `ExploderBounds: KindStates + ActorsWorld + FrameworkWorld +
ModelWorld + AnimationWorld + SpatialWorld + CameraWorld + RumbleWorld +
ParticleWorld + SoundWorld + RngWorld + TimeWorld + DeferredWorld`.

## 6. The cut

`effects/exploder/{mod, kind, pieces, api}.rs` and
`effects/exploder/skeleton.rs`. C6 (73 lines) splits off
`bounce_piece`; C27 (66) `move_skeleton_piece`; C31 (52) the throw loop
(`throw_skeleton_pieces`). Helpers of §2's O7.

## 7. Idioms

- **Deferred words.** C15 to C17 and C38 to C40 pass floats as their bit
  patterns and halfword pairs packed in words; the deferred hooks read
  them back (`f32::from_bits`, the halfwords by shift). The packing is
  the original's and the adapter compares the words.
- **The double `set_length`** (C12) is one call in the port with a
  comment (the second gives the same vector).
- **The dead loop** (C32's state 4) is kept (REVIEW §5, faithful dead
  code; it also keeps `func_8008C27C`'s call in place).
- **`func_80800F74_chexploder`, `func_80800D7C`, `func_80801188`,
  `func_80800894_chskeletonexplode`** take a source they do not read;
  private functions, the port drops it.
- **The `−1`-ended bone lists** (C19) are ROM lists; the port takes a
  slice without the end mark (the adapter strips it).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| N1: head offsets | T1 (the ExploderInit struct's `sound_played` at +0x18 is the section count) |
| N2: option bits | T3 |
| N3: messages 0x1F, 0x8D, 0x90, 0xAB, 0xF | `POSE`, `ASK_MODEL`, `EXPLODED`, `DRAW_NOW`, `SKELETON_EXPLODED` (message constants) |
| N4: `unk6C_0` | `kind_value` on 4a's `ActorIds` (L1, Q-4dL5-15); here `piece_count` |
| N5: the exploder API | §5 F15 to F21, F37 to F41 (5-0 §5.3) |

## 9. For the specification and the adapter

- State: the headers and pieces with raw fields; sections at the last
  index; options with each bit; dust kinds 0 to 5; impact sound 0, 1 and
  the table's last.
- Stubs: the random generator (C7 one, C12 four per active piece, C31
  four per piece, C32/C33b two per piece), the frame time and parity, the
  sphere cast and ray cast (hit and miss, the hit point), the instance
  calls (logged), the animation and skeleton calls, the sounds, the
  shake and rumble, the messages, the deferred calls, the spawn.
- Thresholds: C6's 3500, 10 / (2 dt), max bounces; C7's timer 0.1; C8's
  bounces 3 and speed² 90000; C27's 5 s, 2000, 250 and the reach; C28's
  cooldown 0; the conversions at ±32768 and ±2^31; the section indexes
  past the lists (panic files).
- Adapter: the vectors' lengths into the counts; the deferred words; the
  piece count in +0x6C's low nine bits.
- Unit tests only: the two descriptors; the merged on-remove hook in both.

## 10. Considered and rejected

- **Pieces as one type for both kinds:** the layouts differ (0x3C with
  halfword spins, 0x40 with a pivot and float spins).
- **Dropping C32's dead loop:** it hides a call that stays in the
  original's order; kept.
- **`ExploderOptions` as bit flags of a crate:** the port has no such
  crate; a newtype with constants (as `FireFlags`).

## 11. Open questions

- **Q-4dL5-14 (against 5-0 §5.3). The exploder API's names** (F15 to
  F21, F37 to F41): 4d's to name; recommended as above. Wave 5 calls
  them through `EffectsWorld`.
  **Answered (2026-11-18, P2-167):** L5's names (F15 to F21, F37 to F41) in 5-0 §5.3, with the target as `ActorIndex`.
- **Q-4dL5-15 (against 4a g2, L1). The low nine bits of +0x6C**
  (`unk6C_0`; 4a's bit table: bits 8..0 of `ActorIds`, "not read, first
  toucher"). L5 uses them three ways: the skeleton's piece count (this
  unit), the floor bubbles' current point and the floor smoke's variant
  (unit 8). Recommended: one neutral view on `ActorIds`,
  `kind_value()` / `set_kind_value(u16)` (nine bits, the setter keeps
  the other bits), each kind naming its use in a local accessor.
  **Settled (2026-11-18, P3-19):** §E, Q-5c6-7 (a): the ids word's low nine bits are a neutral field of 4a (`kind_value()` / `set_kind_value(u16)`, the other bits kept), each kind wrapping it in a private view.

## 12. Checks

- [x] The C of all 51 functions read in full; each once in §5 (two in F24).
- [x] Stop points and wraps per row (conversions; the impact row; the
      section indexes; `bounces` wrap).
- [x] Thresholds with specials (§9); the random contexts listed.
- [x] Table pointers: the impact rows, scripts, sound sets by symbol or
      index (O14).
- [x] Flags and closed sets: T3, `DustKind`, `PieceState` (O2); the
      piece bits, `muted` (O1).
- [x] No `&mut` output.
- [x] Grep: no exploder or piece type in the crates (`bt_assets` has the
      skeleton; `bt_render` the model instances).
- [x] Declarations compile (`src/exploders.rs`).
- [ ] Not checked: the port names of the instance, animation and
      section functions (`bt_render`, `bt_game` animation); the callers
      of `chexploder_entrypoint_5` passing floats for yaw and scale.
