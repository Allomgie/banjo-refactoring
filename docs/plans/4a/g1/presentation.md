# Plan: `actors::framework` blink, shadow, kit presentation (from `overlays/ch/blink.c`, `ch/bad/shad.c`, `su/baddie/{audioloop,audioquick,fx,fade,palette,draw25d,skeleton,volume}.c`, decomp `dd255b2`)

Group-wide parts (world traits, handles, flag views, the open questions
Q-g1-…) are in `animation.md`. Declarations:
`workers/p4a/g1/src/presentation.rs`, compiled.

## 1. Summary

Ten small modules that sit on the actor's body:

- `eye_blink`: a blink sequence for scripted characters, as an owned
  value of the kind.
- `shadow`: the blob-shadow **kind** (it lives in the framework): an
  actor linked to its owner, placed on the floor below, drawn flat.
- `kit::audio`: an actor's loop sound (+0x5F) and one-shot sounds.
- `kit::stun_fx`: two rings of particles and one shared loop sound.
- `kit::fade`: alpha, the fade's state and its update, the tint.
- `kit::palette`: a palette copied, cross-faded and uploaded.
- `kit::draw_2_5d`: an actor drawn as a sprite.
- `kit::skeleton`: bone and model-point positions of an actor.
- `kit::volume`: random points on an actor's hit volumes.

Shape (interface plan §4.6, §5.2): state in fixed fields of the actor is
reached by `Actor` methods (fade, alpha, tint) or by free functions over
the world and the actor's index; state a kind keeps for a helper is a
plain struct the kind owns and passes by `&mut` (`EyeBlink`, `StunFx`,
`ActorPalette`); the shadow kind's own state is a view of its actor's
local block (Q-g1-1); the one global (the stun sound) is
`Framework::kit.stun_sound`.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stops | Raw / wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|
| **eye_blink** | | | | | | | |
| C1 | `chblink_entrypoint_0` (TU 2), `_1` (8) | w the blink; rng | `next_float_in(0, 5)`, `next_int_in(0, 0x14)` | none | the mode as it comes | eye set 0 to 3 | the handle's block becomes the value (D-20); +0x20 of the block is never touched |
| C2 | `func_808000CC` | w target, then speed or value | – | none (the ramp is tested against 0 before the division) | – | ramp 0: the value jumps | – |
| C3 | `func_80800118`, `_2` (kinds) | w the blink; rng on a sequence's end | – | a step beyond the sequence: panic (the random first step can be up to 0x13) | – | a frame step longer than several steps (the loop runs them all); `repeat` false: the sequence ends with C1 (mode 1) | the frame step is read twice (in `_2` and in the helper) |
| C4 | `_3` | – | – | none | – | – | drops the value |
| C5 | `_4` (kinds) | r value 0, the eye set | `set_part_selector(part, frame)` per eye with a part | the lerp's float-to-int | – | part -1: skipped | both eyes use value 0 |
| **shadow** | | | | | | | |
| C6 | `chbadshad_entrypoint_0` (the registry) | – | – | – | – | – | the descriptor: hooks here, data from the ROM (Q-g1-9) |
| C7 | `func_8080000C` (the first update) | w +0x78 bits 15..14 | `set_target_class(5)`; the owner's kind getter | none | – | no link: only the class | render mode 3 for an owner with `UNLIT_SHADOW`, else 2 |
| C8 | `func_80800090` (the update) | r local +0 (the frame placed) | C17 | none | – | placed at frame − 1 (kept: `<`) and frame − 2 (removed) | – |
| C9 | `func_808000E0` (the draw hook) | w +0x7C bit 12 | `set_env_alpha(owner's alpha)` with an owner; `set_distance_fade(true)`; `set_draw_distance(4000)`; `set_render_mode`; `model_of`; `draw_model` (offset unless the mode is 3) | none | – | marked for deletion: nothing; no owner; owner with `shadow_keeps_size` (half scale) or the scale by the height (0 to 800) | the bit is the draw's result |
| C10 | `func_8080028C` | w shadow +0x04.., rotation, local +4, +0x64 bit 16 | `floor_placement` (owner has a floor record and no path follower), else C18 | the two float-to-int of the "same place" test | – | the "same place" shortcut: owner not bouncing, floor flags without 0x8000_8000, shadow activated, whole x and z equal; `shadow_stays_put`: the position is taken, height 0 | returns the height above the floor |
| C11 | `_1` (15), `func_80800664` | w shadow local +0, +0xC, +0x38, +0x04, +0x0C; the deferred calls | owner marked: C17 of its shadow; no shadow: `defer(spawn, 5 words)`; else C16's test, C10 or the x and z only | none | the scale is stored twice (in the helper and in `_1`) | owner marked; no link; shadow marked | – |
| C12 | `_2` (7), `_3` (1) | – | `skeleton::bone_position`; C11 | none | the state list ends at -1 (a slice) | no bone: `None`, no shadow; with a link the result is the linked actor's position | – |
| C13 | `_4` (the deferred hook) | w both actors' +0x40, the shadow's +0x14, +0x38, local +0, +0xC | `spawn_at_actor(0x243, owner)`; C10 | none | the scale and the position travel as words | owner marked: nothing; no spawn: nothing; shadow marked after the spawn: no link | the owner is found again by its marker after the spawn |
| C16 | `func_8080078C` | r +0x7C bit 15, +0x78 bits 15..14 | `in_cutscene` | none | – | not activated; owner with a valid floor record; cutscene; mode 3; else every fourth frame by the actor's index (`(frame ^ index) & 3 == 0`) | the index is the marker's 11 bits |
| C17 | `func_8080082C` | w owner +0x40 | `mark_for_deletion` | none | – | no link | – |
| C18 | `func_8080086C` | w shadow +0x04.., rotation, local +4; the owner's floor record | `raise_prop_flag(owner, false)`; `cast_ray` (80 above to 100 below; on a miss again to 2000 below); `raise_prop_flag(owner, saved)`; `store_floor_hit` when the owner has a floor record | none | – | hit, second hit, miss (height 0, flags 0) | `set_rotation` stores yaw and tilt of the normal, roll 0 |
| **kit::audio** | | | | | | | |
| C19 | `subaddieaudioloop_entrypoint_0` (23), `_1` (10) \[D\] | r +0x5F | `set_source_pitch` / `set_source_volume` | none | – | no source: nothing | \[D\] `_1`'s volume is the caller's second register |
| C20 | `_2` (52), `_3` (46) | w +0x5F | `finish_source` | none | – | `None` | returns `None` always |
| C21 | `_7` (38), `_4` (131) | w +0x5F | enabled and no source: `run_sound_script(None, position, LOOP_DEFAULTS)`, then `(source, position, sound)`; with a source: C24, `run_sound_script(source, position, None)`, `play_source`; disabled with a source: `finish_source` | none | – | the first script's result `None` (the second call still runs with `None`) | `_4` returns whether the actor has a source |
| C22 | `_5` (14), `_6` (2) | – | `player_position_if_sensed`'s calls; C21 | the float conversion of the squared range cannot stop | the range squared in `i32` wraps (`wrapping_mul`) | range `None` (-1) is 3000; distance squared at the squared range (`>`: farther disables) | Q-g1-6: without a sensed player |
| C23 | `_8` (2) | w +0x5F | no source: `run_sound_script(None, actor's position, FADING_LOOP)`; else when the countdown of 0.7 runs out `play_source`; disabled: `finish_source` | none | – | – | returns the timer (0.7 at the start); the second parameter is unused |
| C24 | `subaddieaudioquick_entrypoint_0` | – | positional: `set_listener_mode(1)`, `set_source_reverb(0x40)`; else `set_listener_mode(2)` | none | – | – | – |
| C25 | `_1` (14), `_2` (437) | – | `run_sound_script(None, position, ONE_SHOT_DEFAULTS)`; C24; `run_sound_script(source, position, sound)`; `play_source` | none | – | – | \[D\] `_2` passes its position on |
| C26 | `_3` (208), `_4` (93) | – | `has_passed`; C25 | none | – | the list ends at -1.0 (a slice); only the first time that has passed plays | – |
| C27 | `subaddiefx_entrypoint_1` (7) | w state, `stun_sound` | `finish_source` when the last user leaves | none | `users` wraps as `i16` | state not counted: nothing | – |
| **kit::stun_fx** | | | | | | | |
| C28 | `subaddiefx_entrypoint_0` (5) | w state, `stun_sound`; rng | `scaled_model_radius`; the bone's point or the position and `scaled_model_height`; drawn in this frame: `slot_emitter(0x15)`, `(0x16)`, `set_emitter_asset` twice, eight `run_particle_script`; `camera_position` (only when the sound is placed and has users); C21's calls | the float-to-int of the angles and phases | the angles are 15-bit fields, the phases 8.8 fixed point (`as i16`) | bone `None` (-1); not drawn: no particles but the sound | the second phase is never stored (§7) |
| **kit::fade** | | | | | | | |
| C29 | `subaddiefade_entrypoint_0` (many), `_1` (51), `_2` (23), `_3` (69), `_4` (2), `_5` (11) | w +0x9B, +0x78 bits 17..16 | – | none | `_1` stores the low byte of its argument | – | `_5` ORs 3 into the two bits: the state is `Out` whatever it was |
| C30 | `_6` (4), `_8` (7) | w +0x9B | – | none | `_6`: the sum in `i32` (`wrapping_add`), clamped to 0..255 | sums -1, 0, 255, 256 | – |
| C31 | `_7` (manager) | w +0x9B, +0x78 bits 17..16, local +4 (timed) | untimed `OutAndDelete` at alpha 0: `set_respawn_state(3)`, and if it answers `false` `mark_for_deletion` | timed: the float-to-int of the alpha (a duration of 0 is tested first) | – | alpha steps of 7 with the ends 255 and 0; timed: elapsed at the duration; states 0 to 3 in both modes (timed `Out`: nothing) | Q-g1-1: the timed mode reads the local block |
| C32 | `_9` (14) \[D\], `_10` (0) | r +0x98..0x9B | – | none | – | – | by value |
| C33 | `_11` (22), `_12` (10) \[D\], `_13` (0), `_14` (13), `func_80800450` | w +0x98..0x9A (`_13`: also +0x9B when not grey) | `_14`: `ambient_colour` | grey: the float-to-int of the average | the bytes keep the low 8 bits of each component | grey tint set and clear | \[D\] `_12` gets its three components from the caller's registers; grey is the average of the given colour |
| **kit::palette** | | | | | | | |
| C34 | `subaddiepalette_entrypoint_0` (8) | w the palette, marker +0x16 | `cached_asset(id)`, `free_asset(id)`; C37; `set_model_keeping_animation(marker's model, id)` | none | – | – | 0x800 bytes copied |
| C35 | `_1` (3) | w the palette | fading: `cached_asset(from)`, `cached_asset(to)`; C37 | none | – | idle: nothing; the timer's last step ends the fade | 512 colours, each unpacked, blended and packed (`bt_render::model::palette`, direct) |
| C36 | `_2` (3) | w the palette, marker +0x16 | – | none | – | the same id: `false`, nothing | – |
| C37 | `_3` (3), `_4` | w uploads left | uploads left: an instance with a variant: `regenerate_variant`, `set_packed_vertices_of`; else `vertices_of`, `model_vertices`, `recolour_vertices` | none | – | one upload, or two for two buffers without a variant | the count goes down by one per call |
| **kit::draw_2_5d** | | | | | | | |
| C38 | `subaddiedraw25d_entrypoint_0` (the sprite hook) | w +0x7C bit 12 | – | none | – | – | – |
| C39 | `_1` (1), `_2` (10) | – | C9 of model_draw (`model_asset_of`); fading: `set_sprite_alpha`, combine mode 1; else `sprite_format_flags` and mode 1 or 3; tinted: `set_sprite_colour`; C40; `set_sprite_hook`; the draw with the prop's frame and flip | none | – | format flags with and without 0xB00 | the rotated draw passes pitch and yaw, roll 0 |
| C40 | `_3` | – | `set_sprite_distance_fade`; the kind's getter; `set_sprite_draw_distance(descriptor's)` or, inside the grid, `far_distance()` | none | – | as model_draw C29 without the section flag | – |
| **kit::skeleton** | | | | | | | |
| C41 | `subaddieskeleton_entrypoint_0` (55) | – | `bone_matrix_count`; `model_of`; `model_section(Skeleton)`; `bone_position` or `joint_position` | none | – | no bone: `None` | scaled, rotated by the actor's rotation, moved to its position |
| C42 | `_1` (5) \[D\], `_2` (60), `_3` (23), `_4` (4) | r marker +0x04, +0x7C bit 12 | `_4`: the kind's getter when the marker has no buffer | a point beyond the buffer: panic (`ModelPoints`) | – | not drawn: `None`; `_3` falls back to the position | \[D\] `_1` passes its point and output on |
| **kit::volume** | | | | | | | |
| C43 | `subaddievolume_entrypoint_0` (4) | w points, cursor; rng; matrix stack | `hit_volumes_of`; `bone_matrices_of`; fallback: `sphere_centre`; else per point `bone_matrix` | none | – | not drawn: -1; no volumes: the sphere; cursor beyond the volumes: 0; count reached inside a volume | the matrix stack is left one deeper when the count is reached inside a volume, as the original |

### 2.1 Exceptions

- **C22 (O5, Q-g1-6):** the range test without a sensed player.
- **C28, O7:** the two rings share one loop; the particle calls
  alternate ring by ring, and the second ring's extra radius is 0 for
  the first pair only. No helper may emit one ring after the other.
- **C31:** the alpha is stored before the state is cleared; no stop
  lies between. The timed mode's elapsed time is stored (clamped)
  before the alpha's conversion: stopping input (O9) none reachable (the
  ratio is at most 1).
- **C43 (O6):** `cursor` stays `&mut i32` (the interface plan's row); a
  caller without a cursor passes a throwaway 0, which is what the
  original's NULL does.
- **O8:** C34 and C36 write the marker's animation id (the palette's id
  is kept there): through C4's `Marker::set_animation`.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the blink's heap block (0x2C) | the kind's | `EyeBlink` (owned by the kind) |
| `D_80800430_chblink`, `D_80800580_chblink` | initialised data | ROM content: `BlinkTables { steps, eye_sets }` |
| `D_80800A10_chbadshad` (the descriptor) | initialised data and hooks | `shadow::info()`; the data is ROM content (Q-g1-9) |
| the shadow actor's local block | the kind's (Q-g1-1) | `ShadowLocal` view |
| actor +0x5F | game state | `Actor::loop_sound` |
| `D_808003C0`, `D_808003CC`, `D_808001D0`, `D_80800500` (sound scripts), `D_808004E0` (a particle script) | initialised data | ROM content: scripts in the tables the world loads; the kit names their places (`KitScripts`) |
| `D_80136BE8` | game state | `Framework::kit.stun_sound` (animation.md T10) |
| the stun state in the kind's block (8 bytes) | the kind's | `StunFx` |
| actor +0x98..0x9B, +0x78 bits 17..16 | game state | `Actor::tint`, `alpha`, `PresentationFlags::fade_state` |
| the palette's heap block (0x810) | the kind's | `ActorPalette` |

## 4. Types (ids T…)

- **T1 `BlinkStep { delay: f32, value: u8, target: f32, ramp: f32 }`**
  (`END = 2` closes the sequence); **T2 `EyeSet { parts: [i32; 2],
  frames: i32 }`**; **T3 `BlinkTables`**.
- **T4 `EyeBlink`** (`Copy`): `values`, `targets`, `speeds: [f32; 2]`,
  `timer: f32`, `step: i32`, `eye_set: i32`, `mode: i32` (raw, with
  `ENDED = 1`, `RUNNING = 2`: the unit only stores it, O2).
- **T5 `ShadowWorld`** (bound bundle: `DrawWorld + CollisionWorld +
  CutsceneWorld + PathWorld + DeferredWorld`). **T6 `ShadowLocal<'a>`**:
  a view of the shadow's `Actor::local` with `placed_frame: i32` (word
  0), `floor_flags: u32` (word 1), `height_above: f32` (word 3).
  `shadow::ACTOR_ID = ActorId(0x243)` (stage F's manager knows the
  number already).
- **T7 `SoundDesc`** (the interface plan's name) is `SoundScriptRef`
  (O14). **T8 `KitScripts`**: the places of the kit's five scripts as
  associated constants. `DEFAULT_LOOP_RANGE = 3000`.
- **T9 `StunFx { first_angle: i16, second_angle: i16, counted: u8,
  first_phase: i16, second_phase: i16 }`** (`Copy`, `Default`; the
  original packs the first three into one word: 15, 15 and 2 bits; the
  kind's adapter maps them). `counted` is a `u8` of two bits (O1: the
  stop tests either bit and clears both).
- **T10 `ActorPalette`**: `to: u16`, `from: u16`, `fading: bool` (O1:
  only 0 and 1 are stored, only compared), `uploads_left: i16`, `timer`,
  `duration: f32`, `colours: Box<[u32; 512]>`.
- **T11 `SpriteDrawWorld`** (bound bundle).
- **T12 to T15 `HitBox`, `HitCylinder`, `HitSphere`, `HitVolumes`**: a
  model's hit volumes (the section `AtOffset14`), ROM content decoded by
  `ModelWorld::hit_volumes`; rotations in half degrees (`u8`), the bone
  as `i8`.
- `FadeState { None, In, OutAndDelete, Out }` (declared with the flags;
  O2: the field has two bits and every value has its branch).
- `Actor::loop_sound: Option<SourceId>`, `Actor::tint: Rgb8`,
  `Actor::alpha: u8`, `Actor::local: [u8; 0x1C]` (animation.md §4.1).

## 5. Functions (ids F…)

All fixed unless (p). Modules as the mapping names them.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chblink_entrypoint_0` | `EyeBlink::restart(&mut self, rng: &mut Rng, mode: i32)` | P | C1 |
| F2 | `_1` | `EyeBlink::new(rng: &mut Rng, eye_set: i32) -> EyeBlink` | P | C1 |
| F3 | `func_808000CC_chblink` | `EyeBlink::set_target(&mut self, value: usize, target: f32, ramp: f32)` | P | C2 |
| F4 | `func_80800118_chblink` | `EyeBlink::advance(&mut self, rng, steps: &[BlinkStep], repeat: bool, delta: f32)` | P | C3 |
| F5 | `_2` | `EyeBlink::update(&mut self, rng, tables: &BlinkTables, time: &FrameTime)` | P | C3 |
| F6 | `_3` | `EyeBlink::free(self)` | P | C4 |
| F7 | `_4` | `apply_eye_blink<W: ModelRenderWorld>(world, blink: &EyeBlink, tables: &BlinkTables)` | P | C5 |
| F8 | `chbadshad_entrypoint_0` | `shadow::info<W: ShadowWorld>() -> ActorInfo<W>` | P | C6 |
| F9 | `func_8080000C` | `shadow::first_update<W>(world, shadow: ActorIndex)` | P | C7 |
| F10 | `func_80800090` | `shadow::update<W>(world, shadow)` | P | C8 |
| F11 | `func_808000E0` | `shadow::draw<W>(world, shadow, list: &mut DisplayList)` | P | C9 |
| F12 | `func_8080028C` | `shadow::settle_on_floor<W>(world, owner: ActorIndex, shadow: ActorIndex, target: &Vec3) -> f32` | P | C10 |
| F13 | `_1` | `shadow::place_shadow<W>(world, owner, position: &Vec3, scale: f32)` | P | C11 |
| F14 | `_2` | `shadow::place_shadow_at_bone<W>(world, owner, bone: i32, scale: f32) -> Option<Vec3>` | P | C12 |
| F15 | `_3` | `shadow::place_shadow_by_state<W>(world, owner, position: &Vec3, bone: i32, scale: f32, bone_states: &[i16])` | P | C12 |
| F16 | `_4` | `shadow::spawn_deferred<W>(world, args: &[u32])` (the hook, decoding) and `shadow::spawn<W>(world, owner: MarkerId, scale: f32, position: &Vec3)` | P | C13 |
| F17 | `func_80800664` | `shadow::refresh<W>(world, owner, position: &Vec3, scale: f32) -> Option<ActorIndex>` | P | C11 |
| F18 | `func_8080078C` | `shadow::settles_this_frame<W>(world, shadow, owner) -> bool` | P | C16 |
| F19 | `func_8080082C` | `shadow::remove<W>(world, shadow)` | P | C17 |
| F20 | `func_8080086C` | `shadow::cast_to_floor<W>(world, shadow, owner, position: &Vec3) -> Option<f32>` | P | C18 |
| F21 | `subaddieaudioloop_entrypoint_0` | `audio::set_loop_pitch<W: ActorWorld + SoundWorld>(world, actor, pitch: f32)` | P | C19 |
| F22 | `_1` | `audio::set_loop_volume<W>(world, actor, volume: u32)` | P | C19 |
| F23 | `_2` | `audio::stop_loop_sound<W>(world, actor)` | P | C20 |
| F24 | `_3` | `audio::stop_source<W: SoundWorld>(world, source: Option<SourceId>) -> Option<SourceId>` | P | C20 |
| F25 | `_4` | `audio::update_loop_sound<W>(world, actor, position: &Vec3, enable: bool, sound: SoundDesc) -> bool` | P | C21 |
| F26 | `_5` | `audio::update_loop_sound_in_range<W>(world, actor, position, enable: bool, range: Option<i32>, sound)` | P | C22 |
| F27 | `_6` | `audio::update_source_in_range<W>(world, source: Option<SourceId>, position, enable, range: Option<i32>, sound, positional: bool) -> Option<SourceId>` | P | C22 |
| F28 | `_7` | `audio::update_source<W: SoundWorld>(world, source, position, enable: bool, sound, positional: bool) -> Option<SourceId>` | P | C21 |
| F29 | `_8` | `audio::fade_in_loop_sound<W>(world, actor, enable: bool, timer: f32) -> f32` | P | C23 |
| F30 | `subaddieaudioquick_entrypoint_0` | `audio::set_source_mode<W: SoundWorld>(world, source: Option<SourceId>, positional: bool)` | P | C24 |
| F31 | `_1` | `audio::new_one_shot<W>(world, actor, position: &Vec3) -> Option<SourceId>` | P | C25 |
| F32 | `_2` | `audio::play_one_shot<W: ActorWorld + SoundWorld>(world, actor, position: Option<&Vec3>, sound: SoundDesc)` (P2-10: L9's freeze and shatter sounds pass none) | P | C25 |
| F33 | `_3` | `audio::play_one_shot_at<W: AnimationWorld + SoundWorld>(world, actor, position, sound, time: f32) -> bool` | P | C26 |
| F34 | `_4` | `audio::play_one_shot_at_any<W>(world, actor, position, sound, times: &[f32]) -> bool` | P | C26 |
| F35 | `subaddiefx_entrypoint_0` | `update_stun_fx<W: ResourceWorld + ParticleWorld + SoundWorld + CameraWorld>(world, actor, bone: Option<i32>, state: &mut StunFx)`; helper `emit_stun_rings(world, centre, radius, state)` | P | C28 |
| F36 | `subaddiefx_entrypoint_1` | `audio::stop_stun_fx<W: ActorWorld + SoundWorld>(world, state: &mut StunFx)` (the mapping's module) | P | C27 |
| F37 | `subaddiefade_entrypoint_0` | `Actor::alpha(&self) -> u8` | P | C29 |
| F38 | `_1` | `Actor::set_alpha_and_stop_fade(&mut self, alpha: u32)` | P | C29 |
| F39 | `_2` | `Actor::start_fade_in(&mut self)` | P | C29 |
| F40 | `_3` | `Actor::start_fade_out_and_delete(&mut self)` | P | C29 |
| F41 | `_4` | `Actor::resume_fade_in(&mut self)` | P | C29 |
| F42 | `_5` | `Actor::start_fade_out(&mut self)` | P | C29 |
| F43 | `_6` | `Actor::add_alpha(&mut self, delta: i32)` | P | C30 |
| F44 | `_7` | `fade::update_fade<W: ActorWorld + EngineWorld>(world, actor)` (and group 2's bounds of `set_respawn_state`) | P | C31 |
| F45 | `_8` | `Actor::set_alpha_clamped(&mut self, alpha: i32)` | P | C30 |
| F46 | `_9` | `Actor::tint_as(&self) -> IntRgb` | P | C32 |
| F47 | `_10` | `Actor::tint_and_alpha(&self) -> IntRgba` | P | C32 |
| F48 | `_11` | `fade::set_tint<W: ActorWorld>(world, actor, colour: &IntRgb)` | P | C33 |
| F49 | `_12` | `fade::set_tint_components<W>(world, actor, r: i32, g: i32, b: i32)` | P | C33 |
| F50 | `_13` | `fade::set_tint_and_alpha<W>(world, actor, colour: &IntRgba)` | P | C33 |
| F51 | `func_80800450_subaddiefade` | merged: `grey` (rotation_flags_floor F21) | M | C33 |
| F52 | `_14` | `fade::set_tint_from_ambient<W: ActorWorld + LightingWorld>(world, actor)` | P | C33 |
| F53 | `subaddiepalette_entrypoint_0` | `palette::load_palette<W: ResourceWorld>(world, actor, palette: &mut ActorPalette, id: u16)` | P | C34 |
| F54 | `_1` | `palette::update_palette<W>(world, actor, palette: &mut ActorPalette)` | P | C35 |
| F55 | `_2` | `palette::start_palette_fade(framework: &mut Framework, actor, palette: &mut ActorPalette, id: u16, duration: f32) -> bool` | P | C36 |
| F56 | `_3` | `palette::upload_palette<W>(world, actor, palette: &mut ActorPalette, model: AssetRef)` | P | C37 |
| F57 | `_4` | `ActorPalette::request_upload(&mut self, actor: &Actor)` | P | C37 |
| F58 | `subaddiedraw25d_entrypoint_0` | `draw_2_5d::mark_drawn<W: ActorWorld>(world, actor)` (an `ActorHook<W>`) | P | C38 |
| F59 | `_1` | `draw_2_5d::draw_rotated<W: SpriteDrawWorld>(world, actor, list: &mut DisplayList)` | P | C39 |
| F60 | `_2` | `draw_2_5d::draw_billboard<W>(world, actor, list)` | P | C39 |
| F61 | `_3` | `draw_2_5d::set_sprite_distance<W>(world, actor)` | P | C40 |
| F62 | `subaddieskeleton_entrypoint_0` | `skeleton::bone_position<W: ResourceWorld>(world, actor, bone: i32) -> Option<Vec3>` | P | C41 |
| F63 | `_1` | `skeleton::model_point<W: ActorWorld + EngineWorld>(world: &W, actor, point: i32) -> Vec3` | P | C42 |
| F64 | `_2` | `skeleton::drawn_point<W>(world: &mut W, marker: MarkerId, point: i32) -> Option<Vec3>` | P | C42 |
| F65 | `_3` | `skeleton::drawn_point_or_position<W>(world: &mut W, marker, point: i32) -> (Vec3, bool)` | P | C42 |
| F66 | `_4` | `skeleton::point_buffer_of<W: ActorWorld>(world: &mut W, actor) -> Option<ModelPointsHandle>` | P | C42 |
| F67 | `subaddievolume_entrypoint_0` | `surface_points<W: ResourceWorld>(world, actor, points: &mut [Vec3], per_volume: i32, cursor: &mut i32) -> i32`; helpers below | P | C43 |

67 originals: 66 ported, 1 merged (F51).

Helpers (fixed): `audio::listener_in_range(world, position, range:
Option<i32>) -> bool` (the block `_5` and `_6` repeat; O7: no store in
it); `draw_2_5d::set_up_sprite(world, actor, sprite)` (the block `_1`
and `_2` repeat: blend, colour, distance, hook; O7: only up-calls, same
order); volume: `sphere_fallback_points`, `box_point(rng, &HitBox) ->
Vec3`, `cylinder_point`, `sphere_point`.

The fade's free functions F48 to F50, F52 keep the interface plan's
form (the world and the index) although they touch one actor; each is
one line over a private `Actor` method (p).

Stage F's bridge: F23 replaces `stop_loop_sound`, F44 `update_fade`; F13
is what `update_shadow` calls.

## 6. The cut

One file per module: `eye_blink.rs`, `shadow.rs`, `kit/audio.rs` (F21
to F34, F36, T7, T8), `kit/stun_fx.rs` (T9, F35), `kit/fade.rs`,
`kit/palette.rs`, `kit/draw_2_5d.rs`, `kit/skeleton.rs`,
`kit/volume.rs`.

- **`subaddievolume_entrypoint_0` (132 lines):** the entry point (the
  drawn test, the volumes, the fallback, the cursor's wrap, the actor's
  matrix, the loop over volumes) and four helpers: `sphere_fallback_points`
  (the random points on the bounding sphere), and one pure function per
  shape that draws a point in the volume's own space (`box_point`,
  `cylinder_point`, `sphere_point`); the entry point pushes the bone's
  matrix, places the volume, transforms the point, pops. The rng's order
  is the original's: box: three ranges, the axis, the side; cylinder:
  the angle, the height; sphere: two angles. The matrix calls stay in
  the entry point in the original's order (push, place, then the
  point's draws).
- **`subaddiefade_entrypoint_7` (63 lines):** under the limit; cut
  (preferred) into `fade_timed(actor, delta)` and `fade_stepped`.
- **`subaddiefx_entrypoint_0` (73 lines):** `emit_stun_rings` (the
  particle part with the angle and phase updates), the entry point (the
  centre, the shared sound, the count).
- **`func_8080028C` (49), `func_808000E0` (39):** not cut.

## 7. Idioms

- **C28: the second phase is never stored.** The original writes both
  new phases into the **first** phase field; the second keeps its value.
  The port does the same (two stores to `first_phase`, the second wins)
  and says so in a comment; it is a finding for the report.
- **C3:** a `while` over the frame's step; each pass consumes one step
  of the sequence; "the next step is the end marker" restarts at 0 or
  ends the blink.
- **C10's "same place"** compares whole units (truncated), and then
  stores the exact x and z.
- **C11 returns the shadow only on the refresh path;** the three other
  paths answer `None` (the mapping's note).
- **C13:** `spawn_at_actor` may move the array; the owner is looked up
  by its marker again after it (the original passes the owner's pointer
  by reference for that).
- **C21:** "enabled and silent: start; enabled: keep playing; disabled
  and sounding: stop". The start runs two scripts on one new source: the
  kit's defaults, then the actor's.
- **C29:** `start_fade_out` cannot clear bits; `resume_fade_in` keeps
  the alpha.
- **C31's `OutAndDelete`** asks the respawn first: an actor with a
  respawn record is put to its dead state instead of being deleted.
- **C43:** the volumes are visited from the last box to the first, then
  the cylinders, then the spheres, each list backwards (the index counts
  up, the element is `count - index - 1`).
- **C16** is "every fourth frame, staggered by the actor's index".

## 8. Names (ids N…)

| Original | Name |
|---|---|
| badshad | the shadow (kind); its owner is the linked actor (N22) |
| shadow local +0x18, +0x1C, +0x24 | the frame it was placed in, the floor's flags, the height above the floor |
| `func_8080028C` | settle on the floor |
| +0x5F | the loop sound |
| audioloop `_7` | update a source (start, keep, stop) |
| audioquick | one-shot sound |
| "mode_3d" | positional |
| fx | the stun effect; its shared sound; `users` |
| fade bits | fade state: none, in, out and delete, out |
| draw25d | the sprite draw (2.5D); `mark_drawn` |
| skeleton `_4` "bone cache" | the point buffer |
| volume | surface points on the hit volumes |

## 9. For the specification and the adapter

- **State:** the actor (+0x04, +0x14, +0x18 to +0x33, +0x38, +0x40,
  +0x44.., +0x5F, +0x60, +0x64, +0x70 to +0x7F, +0x8E, +0x98 to +0x9B),
  its marker and prop, the linked actor and its marker, `D_80136BE8`,
  the rng, the frame counter and time, the matrix stack (C43), the
  kinds' structs as input objects (`EyeBlink` 0x2C, `StunFx` 8,
  `ActorPalette` 0x810).
- **Values:** the fade state 0 to 3 with both views of behaviour bit 4;
  alpha 0, 6, 7, 248, 249, 255; `StunFx::counted` 0 to 3; the palette's
  state word 0 and 1; `EyeBlink::step` 0 to 0x13; territory bit 0, bit
  2, bit 19; presentation bit 1; range -1, 0, 3000.
- **Stopping inputs:** none keeps a C-shaped form here.
- **Thresholds:** C8 (the frame stamp at frame − 1 and − 2), C9 (height
  0 and 800), C16 (the four residues), C22 (the squared distance at the
  squared range), C30 and C31 (the alpha's ends), C35 (the timer's last
  step), C28 (the camera's distances equal: the position is kept).
- **Stubs:** the sound, particle, sprite, model and render services
  (animation.md §5.1), `cast_ray`, `in_cutscene` (`random_bool`),
  `camera_position`, `ambient_colour`, `player_position_if_sensed`'s
  callees, `set_respawn_state` (`random_bool`), `spawn_at_actor`
  (returns an actor of the case or NULL), the deferred queue's push
  (the hook's address as a callback), `raise_prop_flag`,
  `set_target_class`, `mark_for_deletion` (real, under `allow`).
- **Adapter derives:** the packed first word of `StunFx`; the palette's
  bytes from the 512 colours; the blink's unused word; `SourceId` from
  the byte; the script addresses from `KitScripts`' places.
- **Unit tests only:** C4; C28's second phase; C43's matrix depth; the
  shadow's four paths of C11 with a recording world.
- **Runner:** the deferred hook is passed as a function's address
  (`_chbadshad_entrypoint_4`): the case writes the stub argument as a
  `fn` word (P1-01, the runner's step for a function address as case
  data, VERIFICATION §3), which the runner resolves to the build's
  symbol.

## 10. Considered and rejected

- **The shadow as `Option<Shadow>` of its owner** (the mapping's note):
  it is an actor of the array (id 0x243, stage F's manager skips it by
  that id), with its own marker, update order and deletion.
- **An enum for the palette's state or a `FadeState` field in the
  actor:** the fade's bits stay in the presentation word (interface
  plan §10); the palette's state is a `bool` (O1).
- **`Rc` for the shared stun sound** (the mapping's note): one counter
  in `Framework::kit`, as the original.
- **A `Drop` that stops the loop sound:** the manager calls
  `stop_loop_sound` at its place in the removal's order.
- **`surface_points` returning `Vec<Vec3>`:** the row of the interface
  plan fixes the slice; and the count can be -1.
- **`drawn_point_or_position` as `Option` with the caller's fallback:**
  the entry point must exist; the pair says which of the two it is.
- **One function for audioloop `_5` and `_6`:** `_5` works on the
  actor's source and returns nothing, `_6` on a given source; they share
  `listener_in_range`.

## 11. Open questions

The group's list is in `animation.md` §11. This unit's: Q-g1-1 (the
shadow's local block, the fade's timed mode), Q-g1-4 items 3 and 6,
Q-g1-6 (the range test), Q-g1-7 (`EyeBlink::mode`, the shadow's bits),
Q-g1-9 (the descriptor's data), Q-g1-10 (the deferred hook's form).

## 12. Checks

- [x] Every function read in full; 67 in §5.
- [x] Contract complete; stops and wraps filled.
- [x] Thresholds with specials.
- [x] Scripts and tables are ROM content with their types (O14); no
      values.
- [x] O1 (`counted`, `fading`, the `bool` parameters), O2 (`FadeState`,
      the blink's mode), O4 (`Option<SourceId>`, the bone's and range's
      -1), O5 (Q-g1-6).
- [x] `&mut` outputs: `cursor` (C43, the interface plan), the kinds'
      structs (state the kind owns, §4.6 of the interface plan).
- [x] No duplicate type: grepped `SourceId`, `ListenerMode`, `EmitterId`,
      `IntRgb`, `IntRgba`, `Rgb8`, `ModelPoints`, `FrameTime`; the
      player's blink (`player::appearance`) is not ported yet, so no
      shared `Blink` type exists to reuse.
- [x] The function over 80 lines is cut; no signature over seven
      parameters.
- [x] Repeated blocks have helpers with O7 checked.
- [x] No placeholder names; no bodies; no quoted C.
- [x] Compiled in `workers/p4a/g1` (`presentation.rs`; the `Actor`
      methods as the trait `ActorFade`; P2-08 adds `set_fade(&mut self,
      state: u32, speed: f32)` for L8's node kind 7 and command 40).
- [ ] Not checked: the callers' arguments (`mode` values of the blink,
      NULL cursors of `surface_points`); `bt_audio`'s and
      `bt_render::particles`' bodies; whether the runner can pass a
      function's address as a stub argument.
