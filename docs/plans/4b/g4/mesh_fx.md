# Plan: `bt_game::world::mesh_fx` (from `core2/1EC6180.c`, `core2/1EC7E20.c`, `core2/1EDED00.c`; decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The root of the mesh effects: an actor whose model has mesh groups gets
an instance (the mesh groups plus one effect per mesh id that names a
kind); each frame the instance is bound to the actor's vertex buffers
and every effect's update runs. Eleven kinds; ten are leaves (4d L6),
one, the **controller**, is here: a small animator of one mesh (a
translation, an offset, a rotation, a fade, a colour, with a sound whose
pitch and volume wander) that also serves the map registry (4d L6).
Two frame hooks run the bounce leaf while it is active.

The shape: the state `MeshFx` holds the pool of instances
(`FreeListPool`), the running instance and the marker being made for;
the kind table becomes `MeshEffectData` (an enum with each kind's data)
and three `match`es (init, update, release); the controller is a plain
struct with setter methods and three free hook functions.

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80105C20`, `05C48`, `05DFC`, `06138` (1 each: 4a's resources), `060E4`, `06320` (internal) | r/w `instances`, `making_for`; the actor's `mesh_fx` | `05DFC`: `take_slot`, `new_mesh_groups(model asset)`; none: `erase`, id 0, stop. Else `mesh_group_ids`, per id in a kind's range H5. `06320`: push, `making_for`, the kind's init. `06138`: the release hook per effect in order, H4, id to none. H4: drop the vector, `free_mesh_groups`, `erase`. `05C48`: H4 per live slot in slot order, the pool to `None` | an actor without an instance in `06138` (C3's panic) | the id ranges' bounds (code) | none | ids at every range's two ends and between ranges (0x64, 0x65, 0x3E8 to 0x4AF, 0x708 to 0x76B, 0x7D0); a model without groups | the pool and vectors as objects; the hooks as stubs | the vector's allocation |
| C2 | `061D8` (1: 4a) | r the actor's flags, `instances`; w `running` | `cached_model_of`; with a model: `touch_asset`, `set_mesh_group_vertices(vertices_for)`, with two buffers `set_mesh_group_other_vertices`; drawn and not blocked: `running`, the update hook per effect in order. Without a model and with resources: `release_resources` | C3's | – | none | each flag combination; no model with and without resources | – | – |
| C3 | `063EC`, `0647C` (1: wave 5's bouncy castle), `06314` (1: L6 bounce), `063C0` (5, internal), `0649C` (1: L3), `06520` (1: L6 flash), `065A4` (3: L7) | r | – | `063C0` with id 0 or a freed slot: panic (the original reads the pool's head slot; glitch candidate: an actor with the mesh-effect bit whose model has no groups) | `0649C`, `06520`: NULL for none (O4); `065A4`: 0 for none (O4) | none | the first match among two of the same id; ids absent | – | – |
| C4 | `ED964` (5), `ED9B4`, `EDBA0`, `EDC10` (2), `EDC64`, `EDCB8`, `EDCEC`, `EDD68`, `EDDDC` (wave 5's environments, on a controller the registry hands out), `EDE54` (1: L3), `EDF2C`, `EDF98`, `EDFBC`, `EE0F0`, `EE0F8`, `EE100`, `EDA24`, `EDA2C` (the last six and `ED9B4`, `EDBA0`, `EDD68`, `EDF98`, `EDFBC` without a caller in the decomp) | w the controller | `ED964` after each mode set-up: the callback (none in the game) | none | `target`, `current` raw halfwords; durations ≤ 0 become 0.001, a zero mode duration 1e-5 | `target` cut to 16 bits | durations 0.0, -1.0, 0.001; `EDA2C` positions at the bounds' four sides | – | – |
| C5 | `EDD20` (none), `EE010`, `EE040` (internal), `EDAF4` (release hook) | r/w `sound`, pitch range | `EE040`: `allocate_source` if none, `set_source_sound`, `set_source_release_policy(3)`, `set_source_pitch(mid)`, `set_source_volume`, `play_source`; `EDAF4`: `finish_source` if any | none | source 0: none (O4) | none | with and without a source | the source as a stub id | – |
| C6 | `EDB20` (init hook), `EE108` (update hook) | r/w the controller | `EDB20`: `mesh_group_bounds`. `EE108`: frame time; fade part: `run_mesh_kernel(FadeColors)`; colour part: the kernel by mode; then (modes 1 to 4, 6, 7): with a sound: `source_pitch`, `source_volume`, `next_float_in(-1, 1)`, `next_int_in(-15, 15)`, `set_source_pitch`, `set_source_volume`; the mode's kernel; at the end: mode 0, `current = target`, the callback, `finish_source` | the volume's float-to-`int` when the progress is ≥ 0.85 | `pending` 0, 2 and the decrement | none | fade and colour at, before and after their end; progress 0.84, 0.85, 1.0; pitch at both clamps; volume at 0x7918 and 0x7FFF | kernels as stubs logging the state they get | – |
| C7 | `EC898`, `EC9E0`, `EC890` (L6 registry) | r `MeshWaveTable`; w the wave | `current_map`, the table's search, `mesh_group_bounds` | none | the argument's tens as three mask bits | none | a row found and not (the end row); `second_period` 0 and not; the argument 0, 10, 70 | the table as `rom` | – |
| C8 | `EE718`, `EE748` (1 each: 4b-1 `world::manager`) | r `bounce_count` | the bounce leaf's step | none | `bounce_count` tested against 0 (a wrapping count, P4-07) | none | 0 and non-zero | – | `return` absent, not read |

Exceptions to O6, O7: none. The [D] notes: `func_801063C0` has no
`return` (its result is `freelist_at`'s); `func_80106320`, `06138` call
it without an argument (the actor passes through); `func_80106320` is
declared with four parameters and called with five (the fifth, 0, is not
read); `func_800ED964` calls the callback without an argument, `EE108`
with the controller. Stopping inputs (O9): C6's volume conversion is
reached only with a volume in range (no stopping input exists; the
conversion is still `truncate_to_i32`).

Dropped: `func_80105CD0` (the defrag, D-20; with it the bounce's defrag
hook). `func_801063EC` is called by the defrag and by `func_8010647C`;
the latter's caller (wave 5's bouncy castle) passes new mesh groups as
a second argument that `func_8010647C` does not declare [D]: both are
ported (F186, F187).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80135483` | game state | `MeshFx::bounce_count` (4b; renamed by P4-07: Q-4dL6-4) |
| `D_80135480` to `D_80135482` | game state | `MeshFx::bounce` (L6's `MeshBounce`, P3-11) |
| the map registry (`id/world.c`) | game state | `MeshFx::map_effects` (L6's `MapMeshEffects`, P3-11) |
| `D_80136ED0` (freelist of 8-byte records) | game state | `MeshFx::instances: Option<FreeListPool<MeshFxInstance>>` |
| `D_80136ED4` (the running entries' vector) | game state | `MeshFx::running: Option<MeshFxId>` (O14) |
| `D_80136ED8` (a marker) | game state | `MeshFx::making_for: Option<MarkerId>` |
| `D_80124440` (11 rows of four function pointers) | initialised data naming functions | `MeshEffectData`, `LeafKind` and three `match`es (R-hook) |
| `D_80123580` | initialised data | `MeshWaveTable` (T60, ROM) |
| actor +0x90 | stage F / 4a `Actor::mesh_fx` | read through `MeshFxActorQuery` |
| actor +0x70 bits (two buffers, resources), +0x74 (blocked), +0x7C (drawn) | 4a's actor fields | as above (named by 4a) |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/mesh_fx.rs`):

```rust
//! Unit 7: `bt_game::world::mesh_fx` (plan `mesh_fx.md`; from
//! `core2/1EC6180.c` (the controller), `core2/1EC7E20.c` (the bounce's
//! frame hooks), `core2/1EDED00.c` (the actors' mesh effects)). Declarations only.
#![allow(dead_code, unused_variables)]

use crate::standins::*;
use bt_core::collections::FreeListPool;
use bt_render::model::mesh_kernels::{Axis, ColorBlend, Easing, Offset, Rotation, Translation};

// =============================================================== T: state

/// T50 [fixed 4b S16; fields beyond `bounce_count` by this plan and L6]. The state
/// of `world::mesh_fx`.
#[derive(Default)]
pub struct MeshFx {
    /// `D_80135483` [fixed 4b; P4-07: Q-4dL6-4, renamed from `bounce_active`]:
    /// the number of bounce effects (the bounce leaf adds and removes one per
    /// effect, a wrapping `u8`); the frame hooks run while it is not 0.
    pub bounce_count: u8,
    /// NEW [P3-11: Q-4dL6-1; R-field]: the map's mesh effects, 4d L6's registry
    /// (`id/world.c`).
    pub map_effects: MapMeshEffects,
    /// NEW [P3-11, L6 `bounce.md` T2]: `D_80135480` to `D_80135482`, the main
    /// player's contact with a bouncy floor this frame.
    pub bounce: MeshBounce,
    /// `D_80136ED0` [O3 not: one view; R-3.6]: the actors' mesh-effect
    /// instances, made by `init_mesh_fx`, `None` after `free_mesh_fx` (the
    /// original's null pool).
    #[doc(alias = "func_80105CD0")] // dropped (D-20): the defrag of this record
    pub instances: Option<FreeListPool<MeshFxInstance>>,
    /// `D_80136ED4` [O14: the instance, not its vector]: the instance whose
    /// effects are running or ran last (set before the update loop, read by
    /// `running_flash_effect`). `None` before the first loop.
    pub running: Option<MeshFxId>,
    /// `D_80136ED8`: the marker of the actor whose effect is being made (set
    /// before each init hook, read by the bounce leaf). `None` before the first.
    pub making_for: Option<MarkerId>,
}

/// T51 [fixed]. One actor's mesh effects: the record of `D_80136ED0` (8 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshFxInstance {
    /// +0: the mesh groups of the actor's model (`_glidmake_entrypoint_5`);
    /// `None` only in a free slot.
    pub groups: Option<MeshGroupsRef>,
    /// +4: the effects, one per mesh id that names one (a vector of 0xA8-byte entries).
    pub effects: Vec<MeshEffect>,
}

/// T52 [fixed]. One mesh effect (an entry of 0xA8 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshEffect {
    /// +0: a copy of the instance's mesh groups, passed to the hooks.
    pub groups: MeshGroupsRef,
    /// +6: the mesh id.
    pub id: i16,
    /// +4 (the kind, O2) and +8 (the kind's 0xA0 bytes, O3: one view per kind).
    pub data: MeshEffectData,
}

/// T53 [fixed O2: the kind byte is written only by `func_80105DFC`'s eleven
/// arms; R-hook: `D_80124440`'s rows become this enum and `match`]. The kinds
/// and their data. Kind 2 is this module's controller; the others are 4d
/// L6's leaves, each declaring its data type (L6's names, P4-07; stand-ins here).
#[derive(Clone, Debug, PartialEq)]
pub enum MeshEffectData {
    /// 0: `id/light.c`.
    Light(LightEffect),
    /// 1: `id/scroll.c`.
    Scroll(ScrollEffect),
    /// 2: `core2/1EC6180.c`, this module.
    Controller(ControllerEffect),
    /// 3: `id/water.c`.
    Water(WaterEffect),
    /// 4: `id/glow.c`.
    Glow(GlowEffect),
    /// 5: `id/wave.c`.
    Wave(WaveEffect),
    /// 6: `id/glowa.c`.
    GlowA(GlowAlphaEffect),
    /// 7: `id/flasha.c`.
    FlashA(FlashAlphaEffect),
    /// 8: `id/wibble.c`.
    Wibble(WibbleEffect),
    /// 9: `id/flame.c`.
    Flame(FlameEffect),
    /// 10: `id/bounce.c` (the only kind with a defrag hook, dropped: D-20).
    Bounce(BounceEffect),
}

/// T54 [fixed O2]. The kind number (the entry's +4), for the tests by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshEffectKind { Light, Scroll, Controller, Water, Glow, Wave, GlowA, FlashA, Wibble, Flame, Bounce }

impl MeshEffectKind {
    /// H1 [fixed]. `func_80105DFC`'s ranges: the kind and the index in its
    /// range for a mesh id; `None` outside them.
    #[doc(alias = "func_80105DFC")]
    pub fn of_mesh_id(id: i16) -> Option<(Self, i32)> { todo!() }
}

impl MeshEffectData {
    pub fn kind(&self) -> MeshEffectKind { todo!() }
    /// A fresh entry's data for a kind (the vector's new element, before init).
    pub fn new(kind: MeshEffectKind) -> Self { todo!() }
}

/// T55 [fixed O14]. Where a mesh effect is: its instance and its index there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshEffectSlot {
    pub instance: MeshFxId,
    pub index: usize,
}

impl MeshFx {
    /// H2 [fixed C3]. `func_801063C0` (D: no `return`): the actor's
    /// instance. Panics for `None` (the original reads the pool's head
    /// slot, which holds no instance) and for a freed slot.
    #[doc(alias = "func_801063C0")]
    pub fn instance(&self, id: Option<MeshFxId>) -> &MeshFxInstance { todo!() }
    pub fn instance_mut(&mut self, id: Option<MeshFxId>) -> &mut MeshFxInstance { todo!() }
    pub fn effect_mut(&mut self, slot: MeshEffectSlot) -> &mut MeshEffect { todo!() }
    /// F182 [fixed]. `func_80106314`: the marker being made for.
    #[doc(alias = "func_80106314")]
    pub fn making_for(&self) -> Option<MarkerId> { todo!() }
    /// F183 [fixed O14, O4]. `func_8010649C`: the first controller of the
    /// actor's instance with mesh id `id`; `None` (NULL) if there is none.
    #[doc(alias = "func_8010649C")]
    pub fn find_controller(&self, instance: Option<MeshFxId>, id: i32) -> Option<MeshEffectSlot> { todo!() }
    /// F184 [fixed O14]. `func_80106520`: the first `FlashA` of the running instance with mesh id `id`.
    #[doc(alias = "func_80106520")]
    pub fn running_flash_effect(&self, id: i32) -> Option<MeshEffectSlot> { todo!() }
    /// F185 [fixed O4]. `func_801065A4`: the actor's mesh groups; `None` for an actor without effects.
    #[doc(alias = "func_801065A4")]
    pub fn groups_of(&self, instance: Option<MeshFxId>) -> Option<MeshGroupsRef> { todo!() }
    /// F186 [fixed C3]. `func_801063EC`: when `groups` differs from the
    /// instance's, writes it into every effect, then into the instance.
    #[doc(alias = "func_801063EC")]
    pub fn rebind(&mut self, instance: Option<MeshFxId>, groups: MeshGroupsRef) { todo!() }
}

/// F187 [fixed; D: declared with one parameter, the caller's second
/// argument passes through to `func_801063EC`; no `return` read].
/// `func_8010647C`: the actor's instance to new mesh groups (caller: the
/// bouncy castle, wave 5, which frees the old groups and makes the new).
#[doc(alias = "func_8010647C")]
pub fn rebind_mesh_fx<W: MeshFxState + MeshFxActorQuery>(world: &mut W, actor: ActorIndex, groups: MeshGroupsRef) { todo!() }

// =============================================================== T: the controller (1EC6180)

/// T56 [fixed O2: the mode byte +0x29 is written only with 0 to 7]. What the
/// controller animates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControllerMode {
    #[default]
    Idle,
    /// 1: a translation, quartic.
    TranslateQuartic,
    /// 2: a translation, linear.
    TranslateLinear,
    /// 3: an offset of y.
    OffsetY,
    /// 4: a rotation about the bounds' centre.
    Rotate,
    /// 5: an alpha (the colour part only).
    Alpha,
    /// 6: a fade with a colour scale.
    ScaleColors,
    /// 7: an offset of z.
    OffsetZ,
}

/// T57 [fixed R-hook, Q-4b4-16]. The functions the controller can call back:
/// no function stores one (`func_800EE0F0`, `func_800EE0F8` have no caller),
/// so the set is empty and the fields are always `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControllerCallback {}

/// T58 [fixed; O3: the kernels' views are `bt_render`'s state types, built by
/// the accessors below]. The controller's data (0xA0 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControllerEffect {
    /// +0 [O4: tested against 0]: the sound source; `None` for none.
    pub sound: Option<SourceId>,
    /// +4, +8: the offset's or the angle's range (modes 3, 4, 7).
    pub from: f32,
    pub to: f32,
    /// +0xC: called at the start and at the end of a mode.
    pub callback: Option<ControllerCallback>,
    /// +0x10: stored only.
    pub stored_callback: Option<ControllerCallback>,
    /// +0x14, +0x1A: the mesh's bounds.
    pub bounds: MeshBounds,
    /// +0x20, +0x24: the sound's pitch range.
    pub pitch_min: f32,
    pub pitch_max: f32,
    /// +0x28 [O1: 0, 2 and decrements]: frames until a finished fade or colour stops.
    pub pending: u8,
    /// +0x29.
    pub mode: ControllerMode,
    /// +0x2C, +0x38: the translation's ends.
    pub start: Vec3,
    pub end: Vec3,
    /// +0x44, +0x48.
    pub time: f32,
    pub duration: f32,
    /// +0x4C, +0x4E [O1: raw halfwords the callers store and read].
    pub current: i16,
    pub target: i16,
    /// +0x50, +0x60, +0x70, +0x74: the fade.
    pub fade_from: [f32; 4],
    pub fade_to: [f32; 4],
    pub fade_time: f32,
    pub fade_duration: f32,
    /// +0x78, +0x88, +0x98, +0x9C: the colour.
    pub color_from: [f32; 4],
    pub color_to: [f32; 4],
    pub color_time: f32,
    pub color_duration: f32,
}

impl ControllerEffect {
    /// F190 [fixed; O13 none]. `func_800ED9B4`, `func_800EDBA0`: a translation
    /// (mode 1 or 2) from `start` to `end`; then H3. Stores in the original's order.
    #[doc(alias = "func_800ED9B4")]
    #[doc(alias = "func_800EDBA0")]
    pub fn start_translation(&mut self, easing: Easing, start: &Vec3, end: &Vec3, duration: f32, target: i32) { todo!() }
    /// F191 [fixed]. `func_800EDC10`, `func_800EDC64`, `func_800EDFBC`: modes 3, 7, 4.
    #[doc(alias = "func_800EDC10")]
    #[doc(alias = "func_800EDC64")]
    #[doc(alias = "func_800EDFBC")]
    pub fn start_offset(&mut self, mode: ControllerMode, from: f32, to: f32, duration: f32, target: i32) { todo!() }
    /// F192 [fixed]. `func_800EDCB8`, `func_800EDCEC`: an offset held at `amount` (no time).
    #[doc(alias = "func_800EDCB8")]
    #[doc(alias = "func_800EDCEC")]
    pub fn hold_offset(&mut self, axis: Axis, amount: f32) { todo!() }
    /// H3 [fixed C4]. `func_800ED964`: a zero duration becomes 1e-5; the
    /// callback (none in the game).
    #[doc(alias = "func_800ED964")]
    fn begin(&mut self) { todo!() }
    /// F193 [fixed]. `func_800EDD68`, `func_800EDDDC`: a fade (the second also
    /// mode 6); a duration not above 0 becomes 0.001. No caller of the first.
    #[doc(alias = "func_800EDD68")]
    #[doc(alias = "func_800EDDDC")]
    pub fn start_fade(&mut self, from: &[f32; 4], to: &[f32; 4], duration: f32, scale_colors: bool) { todo!() }
    /// F194 [fixed C4]. `func_800EDE54`: a colour (the integers converted to float).
    #[doc(alias = "func_800EDE54")]
    pub fn start_color(&mut self, from: &[i32; 4], to: &[i32; 4], duration: f32) { todo!() }
    /// F195 [fixed C4]. `func_800EDF2C`, `func_800EDF98`: mode 5, alpha only.
    #[doc(alias = "func_800EDF2C")]
    #[doc(alias = "func_800EDF98")]
    pub fn start_alpha(&mut self, from: i32, to: i32, duration: f32) { todo!() }
    /// F196 [fixed]. `func_800EE0F0`, `func_800EE0F8`. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800EE0F0")]
    pub fn set_callback(&mut self, callback: Option<ControllerCallback>) { todo!() }
    #[doc(alias = "func_800EE0F8")]
    pub fn set_stored_callback(&mut self, callback: Option<ControllerCallback>) { todo!() }
    /// F197 [fixed]. `func_800EE100`, `func_800EDA24`: `current`'s setter and getter
    /// (the halfword at +0x4C). No caller in the game.
    #[doc(alias = "func_800EE100")]
    pub fn set_current(&mut self, value: i32) { todo!() }
    #[doc(alias = "func_800EDA24")]
    pub fn current(&self) -> i16 { todo!() }
    /// F198 [fixed; no caller]. `func_800EDA2C`: whether `position` is within
    /// the bounds in x and z (low inclusive, high exclusive).
    #[doc(alias = "func_800EDA2C")]
    pub fn contains_xz(&self, position: &Vec3) -> bool { todo!() }
    /// The kernels' views [fixed O3].
    pub fn fade_blend(&self) -> ColorBlend { todo!() }
    pub fn color_blend(&self) -> ColorBlend { todo!() }
    pub fn translation(&self) -> Translation { todo!() }
    pub fn offset(&self) -> Offset { todo!() }
    pub fn rotation(&self) -> Rotation { todo!() }
}

/// F199 [fixed C5]. `func_800EDD20`, `func_800EE010`, `func_800EE040`: the
/// sound of a moving mesh (allocated once, sound 1004 at pitch 0.7 to 0.9),
/// then an offset of y. The first has no caller.
#[doc(alias = "func_800EDD20")]
pub fn start_offset_with_sound<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect, from: f32, to: f32, duration: f32, target: i32) { todo!() }
#[doc(alias = "func_800EE010")]
pub fn start_moving_sound<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect) { todo!() }
#[doc(alias = "func_800EE040")]
pub fn start_sound<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect, sound: i32, pitch_min: f32, pitch_max: f32) { todo!() }

/// F200 [fixed]. `func_800EDB20`: the controller's init hook (`range_index`
/// unused): cleared, the mesh's bounds.
#[doc(alias = "func_800EDB20")]
pub fn init_controller<W: ModelRenderWorld>(world: &mut W, effect: &mut ControllerEffect, range_index: i32, groups: MeshGroupsRef, mesh: i16) { todo!() }
/// F201 [fixed C6]. `func_800EE108`: the controller's update hook: the fade,
/// the colour, then (modes other than 0 and 5) the time, the sound's jitter
/// (two draws), the mode's kernel, and at the end mode 0, `current` to
/// `target`, the callback, the sound finished.
#[doc(alias = "func_800EE108")]
pub fn update_controller<W: EngineWorld + SoundWorld + ModelRenderWorld>(world: &mut W, effect: &mut ControllerEffect, groups: MeshGroupsRef, mesh: i16) { todo!() }
/// F202 [fixed; no `return` read]. `func_800EDAF4`: the release hook: the sound finished.
#[doc(alias = "func_800EDAF4")]
pub fn release_controller<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect) { todo!() }

// =============================================================== T, F: the map registry's wave kind (1EC6180)

/// T59 [preferred; O3: the registry's data of this kind, Q-4b4-17]. The data
/// `func_800EC898` fills (4d L6 `registry` holds it in its entries).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapMeshWave {
    /// +0, +6.
    pub bounds: MeshBounds,
    /// +0xC: the table's fourth halfword times 64.
    pub amplitude: f32,
    /// +0x10: 50 over `second_period`.
    pub second_rate: f32,
    /// +0x14: 2048 over the table's period.
    pub rate: f32,
    /// +0x18: read, not written here [P].
    pub second_period: i16,
    /// +0x1A, +0x1B, +0x1C [O1: 0 or 1]: the axes not masked by the argument's tens.
    pub axes: [u8; 3],
}

/// T60 [fixed R-1.10]. `D_80123580`: rows (map, mesh id, period, amplitude),
/// ended by a row with map 0 (ROM content).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshWaveTable {
    pub rows: Vec<[i16; 4]>,
}

/// F203 [fixed C7]. `func_800EC898`: the wave's init hook: the row of the
/// current map and mesh (the end row if none), the rates, the bounds, the
/// axes; nothing more when `second_period` is 0.
#[doc(alias = "func_800EC898")]
pub fn init_map_mesh_wave<W: ManagerWorld + ModelRenderWorld + MeshWaveTableQuery>(world: &mut W, wave: &mut MapMeshWave, argument: i32, groups: MeshGroupsRef, mesh: i16) { todo!() }
/// The ROM table (state, not a call).
pub trait MeshWaveTableQuery {
    fn mesh_wave_table(&self) -> &MeshWaveTable;
}
/// F204 [fixed]. `func_800EC890`, `func_800EC9E0`: the wave's release and update hooks, empty.
#[doc(alias = "func_800EC890")]
pub fn release_map_mesh_wave(wave: &mut MapMeshWave) {}
#[doc(alias = "func_800EC9E0")]
pub fn update_map_mesh_wave(wave: &mut MapMeshWave, groups: MeshGroupsRef, mesh: i16) {}

// =============================================================== the service trait

/// The state trait [fixed 4b F16].
pub trait MeshFxState {
    fn mesh_fx(&self) -> &MeshFx;
    fn mesh_fx_mut(&mut self) -> &mut MeshFx;
}

/// The actor's fields `update_mesh_fx` reads (4a, actor +0x70, +0x74, +0x7C;
/// +0x90 `mesh_fx`): state, not a call.
pub trait MeshFxActorQuery {
    fn actor_mesh_fx(&self, actor: ActorIndex) -> Option<MeshFxId>;
    fn set_actor_mesh_fx(&mut self, actor: ActorIndex, id: Option<MeshFxId>);
    fn actor_marker(&self, actor: ActorIndex) -> MarkerId;
    /// The marker's model asset (+0x14).
    fn marker_model_asset(&self, marker: MarkerId) -> u16;
    fn actor_has_two_buffers(&self, actor: ActorIndex) -> bool;
    fn actor_resources_acquired(&self, actor: ActorIndex) -> bool;
    fn actor_blocked(&self, actor: ActorIndex) -> bool;
    fn actor_drawn(&self, actor: ActorIndex) -> bool;
}

/// F180 [fixed 4b F37 for the first seven; 4d F9 (not repeated); NEW by R-up after them].
pub trait MeshFxWorld: Sized {
    /// `func_80105C20`, `func_80105C48`, `func_801061D8`, `func_80105DFC`,
    /// `func_80106138`, `func_800EE718`, `func_800EE748` [fixed 4b].
    fn init_mesh_fx(&mut self);
    fn free_mesh_fx(&mut self);
    fn update_mesh_fx(&mut self, actor: ActorIndex);
    fn acquire_mesh_fx(&mut self, actor: ActorIndex);
    fn release_mesh_fx(&mut self, actor: ActorIndex);
    fn update_mesh_bounce_before_actors(&mut self);
    fn update_mesh_bounce_after_actors(&mut self);
    // -- NEW: the root's functions with callers outside the unit
    /// `func_8010649C` (4d L3 `jiggywiggy_challenge`), `func_80106520` (4d L6
    /// `flash`), `func_801065A4` (4d L7 three environments), `func_80106314` (L6 `bounce`).
    fn find_mesh_controller(&mut self, actor: ActorIndex, id: i32) -> Option<MeshEffectSlot>;
    fn running_flash_effect(&mut self, id: i32) -> Option<MeshEffectSlot>;
    fn mesh_fx_groups(&mut self, actor: ActorIndex) -> Option<MeshGroupsRef>;
    fn mesh_fx_making_for(&mut self) -> Option<MarkerId>;
    /// `func_8010647C` (wave 5: the bouncy castle).
    fn rebind_mesh_fx(&mut self, actor: ActorIndex, groups: MeshGroupsRef);
    /// `func_800EDB20`, `func_800EE108`, `func_800EDAF4`, `func_800EC898`,
    /// `func_800EC9E0`, `func_800EC890`: the hooks 4d L6's registry calls.
    fn init_controller(&mut self, effect: &mut ControllerEffect, range_index: i32, groups: MeshGroupsRef, mesh: i16);
    fn update_controller(&mut self, effect: &mut ControllerEffect, groups: MeshGroupsRef, mesh: i16);
    fn release_controller(&mut self, effect: &mut ControllerEffect);
    fn init_map_mesh_wave(&mut self, wave: &mut MapMeshWave, argument: i32, groups: MeshGroupsRef, mesh: i16);
    // -- NEW: the root's calls into its leaves (R-leaf; the hook signatures this plan fixes)
    /// The kinds' hooks (`D_80124440`): init (slot, the index in the kind's
    /// range, the groups, the mesh id, the host: the root passes
    /// `MeshEffectHost::ACTOR`, the original's constant 4; P3-10, L6 reads
    /// it in wibble and bounce), update (slot, groups, mesh id), release (slot).
    fn init_mesh_effect(&mut self, kind: LeafKind, slot: MeshEffectSlot, range_index: i32, groups: MeshGroupsRef, mesh: i16, host: MeshEffectHost);
    fn update_mesh_effect(&mut self, kind: LeafKind, slot: MeshEffectSlot, groups: MeshGroupsRef, mesh: i16);
    fn release_mesh_effect(&mut self, kind: LeafKind, slot: MeshEffectSlot);
    /// `_idbounce_entrypoint_6`, `_7`.
    fn mesh_bounce_before_actors(&mut self);
    fn mesh_bounce_after_actors(&mut self);
}

/// T61 [preferred; Q-4b4-15]. The leaf kinds (all but `Controller`), for the
/// three hook methods: one `match` arm per kind in the implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LeafKind { Light, Scroll, Water, Glow, Wave, GlowA, FlashA, Wibble, Flame, Bounce }

// =============================================================== F: the actors' mesh effects (1EDED00)

/// F171 [fixed 4b, committed]. `func_80105C20`: the pool of instances.
#[doc(alias = "func_80105C20")]
pub fn init_mesh_fx<W: MeshFxState>(world: &mut W) { todo!() }
/// F172 [fixed 4b, committed]. `func_80105C48`: frees every live instance in
/// slot order (H4), then the pool.
#[doc(alias = "func_80105C48")]
pub fn free_mesh_fx<W: MeshFxState + ModelRenderWorld>(world: &mut W) { todo!() }
/// F173 [fixed 4b]. `func_80105DFC`: for an actor without an instance: one
/// for its model's mesh groups (none, and the id 0, without groups), then one
/// effect per mesh id in a kind's range, in the list's order.
pub fn acquire_mesh_fx<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld>(world: &mut W, actor: ActorIndex) { todo!() }
/// H4 [fixed]. `func_801060E4`: frees the instance's vector, its groups, its slot.
#[doc(alias = "func_801060E4")]
fn free_instance<W: MeshFxState + ModelRenderWorld>(world: &mut W, id: MeshFxId) { todo!() }
/// F174 [fixed 4b; C1]. `func_80106138`: every effect's release hook in
/// order, then H4; the actor's id to none.
#[doc(alias = "func_80106138")]
pub fn release_mesh_fx<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld + SoundWorld>(world: &mut W, actor: ActorIndex) { todo!() }
/// F175 [fixed 4b, committed; C2]. `func_801061D8`: with the model cached:
/// touched, the groups bound to the vertex buffers (the second with two
/// buffers), and, drawn and not blocked, the running instance set and each
/// effect's update hook; without it and with resources: the actor's release.
#[doc(alias = "func_801061D8")]
pub fn update_mesh_fx<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + FrameworkWorld + ModelWorld + ModelRenderWorld + EngineWorld + SoundWorld>(world: &mut W, actor: ActorIndex) { todo!() }
/// H5 [fixed C1]. `func_80106320`: appends an effect of a kind, sets
/// `making_for`, runs its init hook; the slot.
#[doc(alias = "func_80106320")]
fn make_effect<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld>(world: &mut W, actor: ActorIndex, id: i16, kind: MeshEffectKind, range_index: i32) -> MeshEffectSlot { todo!() }

// =============================================================== F: the bounce's frame hooks (1EC7E20)

/// F176 [fixed 4b; no `return` read]. `func_800EE718`, `func_800EE748`: the
/// bounce leaf's two frame steps while `bounce_count` is not 0.
#[doc(alias = "func_800EE718")]
pub fn update_mesh_bounce_before_actors<W: MeshFxWorld + MeshFxState>(world: &mut W) { todo!() }
#[doc(alias = "func_800EE748")]
pub fn update_mesh_bounce_after_actors<W: MeshFxWorld + MeshFxState>(world: &mut W) { todo!() }

const _: Option<Offset> = None;
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F171, F172 | `func_80105C20`, `05C48` | `init_mesh_fx`, `free_mesh_fx` | ported | C1 | fixed |
| F173 | `05DFC` | `acquire_mesh_fx` (H1 `of_mesh_id` for the ranges) | ported | C1 | fixed |
| H4, H5 | `060E4`, `06320` | `free_instance`, `make_effect` | ported | C1 | fixed |
| F174 | `06138` | `release_mesh_fx` | ported | C1 | fixed |
| F175 | `061D8` | `update_mesh_fx` | ported | C2 | fixed |
| F182 to F185, H2 | `06314`, `0649C`, `06520`, `065A4`, `063C0` | `making_for`, `find_controller`, `running_flash_effect`, `groups_of`, `instance` | ported | C3 | fixed |
| F190 | `ED9B4`, `EDBA0` | `start_translation` | merged (the easing) | C4 | fixed |
| F191 | `EDC10`, `EDC64`, `EDFBC` | `start_offset` | merged (the mode) | C4 | fixed |
| F192 | `EDCB8`, `EDCEC` | `hold_offset` | merged | C4 | fixed |
| H3 | `ED964` | `begin` | ported | C4 | fixed |
| F193 | `EDD68`, `EDDDC` | `start_fade` | merged (`scale_colors`) | C4 | fixed |
| F194, F195 | `EDE54`; `EDF2C`, `EDF98` | `start_color`; `start_alpha` | ported; merged | C4 | fixed |
| F196, F197, F198 | `EE0F0`, `EE0F8`; `EE100`, `EDA24`; `EDA2C` | `set_callback`, `set_stored_callback`; `set_current`, `current`; `contains_xz` | ported | C4 | fixed |
| F199 | `EDD20`, `EE010`, `EE040` | `start_offset_with_sound`, `start_moving_sound`, `start_sound` | ported | C5 | fixed |
| F200 to F202 | `EDB20`, `EE108`, `EDAF4` | `init_controller`, `update_controller`, `release_controller` | ported | C5, C6 | fixed |
| F203, F204 | `EC898`; `EC890`, `EC9E0` | `init_map_mesh_wave`; `release_map_mesh_wave`, `update_map_mesh_wave` | ported | C7 | fixed |
| F176 | `EE718`, `EE748` | `update_mesh_bounce_before_actors`, `_after_actors` | ported | C8 | fixed |
| F186, F187 | `063EC`, `0647C` | `MeshFx::rebind`, `rebind_mesh_fx` | ported | C3 | fixed |
| – | `05CD0` | – | dropped (D-20) | – | fixed |

44 functions: 43 planned (five merges of two or three originals into one
item with a parameter: 37 Rust items), 1 dropped, none deferred. The
merged originals differ only in the mode byte they store (and, for
`func_800ED9B4` and `EDBA0`, in the order of two plain stores between
which nothing can stop); the parameter selects the mode.

## 6. The cut

One file `world/mesh_fx.rs` (about 740 lines of C) with two parts: the
actors' instances and the kinds' dispatch (1EDED00, 1EC7E20); the
controller and the wave (1EC6180). The leaves' files beside it (4d L6).
`update_controller` (100 lines of C) gets two private helpers
(preferred): `advance_blend` (the fade's and the colour's identical
time-and-pending step, O7 holds: the same stores in the same order) and
`jitter_sound` (the pitch and volume step).

## 7. Idioms

- **The kind dispatch:** `MeshEffectData`'s variant is the kind. The
  root calls its own kind's hooks with the controller taken out of the
  entry for the call and put back (no hook reads its own entry through
  the state); the leaves' hooks get the slot (O14) and reach their data
  through `MeshFxState`, because the flash leaf looks up entries of the
  running instance during the loop.
- **The controller's callback runs twice per mode:** at the set-up (via
  `begin`) and at the end. No function stores one in the game.
- **`pending`:** a finished fade or colour keeps running its kernel for
  one more frame (2, then 1) before its duration is zeroed; the fade and
  the colour share the counter.
- **`func_800EE100`** stores into `current` through pointer arithmetic
  from +0x4A; it is `current`'s setter.
- **The wave's search** stops at the end row and uses it when no row
  matches (its period and amplitude are then the end row's halfwords).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80136ED0` record | **instance** (`MeshFxInstance`, 4a's `MeshFxId`) |
| an entry of 0xA8 bytes | **mesh effect**; its +4 the **kind**, +8 the kind's **data** |
| the 1EC6180 state | the **controller** (`ControllerEffect`); +0x29 its **mode** |
| `func_800EC898`'s data | the **map mesh wave** (Q-4b4-3, Q-4b4-17) |
| `D_80136ED4`, `D_80136ED8` | `running`, `making_for` |
| `func_80105C20` … `065A4` | as F171 to F185 (4b's names for the seven committed) |
| `func_800ED9B4` … `EE108` | as F190 to F202 |

## 9. For the specification and the adapter

- **State:** the pool as a freelist object of 8-byte records (handle,
  vector of 0xA8-byte entries); `D_80136ED4` mapped to the instance that
  owns the vector; `D_80136ED8` as the marker; the controller as its
  0xA0 bytes (the adapter maps each field at the offsets of T58).
- **Stubs:** the hooks of the ten leaf kinds (log kind, slot, mesh id),
  the mesh-group calls, the kernels (log the state they get), the sound
  calls (source ids from a counter; pitch and volume as returned
  values), the rng, `current_map`.
- **Specials:** C1's id ranges; C6 the times exactly at the duration and
  one step before; progress 0.85; pitch at `pitch_min` and `pitch_max`;
  volume 0x7918 and 0x7FFF; C7 the argument's tens 0 to 7 and a zero
  `second_period`.
- **Unit tests only:** `instance(None)` and a freed slot (panic).

## 10. Considered and rejected

- **`fn` pointers for the kinds:** R-hook; the set is closed.
- **One method per leaf and hook (30):** Q-4b4-15.
- **Leaving out the init's constant fifth argument (4):** rejected by
  P3-10 (L6 reads the host); the init takes `MeshEffectHost`.
- **`ControllerEffect` split into a mode enum with data per mode:** the
  fade and colour parts run beside any mode, and the setters write the
  fields of modes they do not set (O3: one layout).
- **`running` as a reference to the vector:** O14; the vector moves.
- **`Option<fn(&mut ControllerEffect)>` callbacks:** Q-4b4-16.

## 11. Open questions

Q-4b4-3, Q-4b4-5, Q-4b4-15, Q-4b4-16, Q-4b4-17, Q-4b4-18 (§0.3). None of
its own.

## 12. Checks

- [x] The C of all 44 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: durations, progress 0.85, the clamps, the id ranges (§9).
- [x] Pointers into tables: entries by slot (O14); the running vector by
      instance (O14).
- [x] Sets and flags: O2 (kind, mode), O1 (`bounce_count` as a count, `pending`,
      the axes), O4 (sound, instances, the lookups).
- [x] No `&mut` output.
- [x] No duplicate type: `FreeListPool`, `MeshGroups`, the kernel state
      types used from the snapshot; `MeshFxId` is 4a's (stand-in).
- [x] `update_controller` has its helpers (§6).
- [x] Initialised data as ROM content; no values.
- [x] The declarations compile.
- [ ] Not checked: the leaves' data layouts (4d L6); whether any leaf's
      init reads the fifth argument (Q-4b4-15).
