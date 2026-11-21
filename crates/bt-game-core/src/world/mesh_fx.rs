//! Map mesh effects: one registry with a two-phase update (ARCHITECTURE section 4.16).
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the state [`MeshFx`] (S16) with the
//! actors' instances ([`MeshFxInstance`], [`MeshEffect`], [`MeshEffectData`]),
//! the controller ([`ControllerEffect`]) and the map's wave ([`MapMeshWave`]),
//! the state trait [`MeshFxState`] (F16) and the service trait [`MeshFxWorld`]
//! (F37 and the methods `g4/mesh_fx.md` adds). The module is one file
//! (`g4/mesh_fx.md` section 6), which the functions of `core2/1EC6180.c`,
//! `core2/1EC7E20.c` and `core2/1EDED00.c` fill.
//!
//! Original globals: `D_80135483` is [`MeshFx::bounce_count`], `D_80136ED0` and
//! `D_80136ED4` are [`MeshFx::instances`] and [`MeshFx::running`]. The records
//! of 4d L6's leaves are provisional.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::MeshFxId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::MeshGroupsRef;
use bt_audio::sfx::SourceId;
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::Vec3;

/// The effect data of a mesh effect of the kind `LightEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightEffect {}

/// The effect data of a mesh effect of the kind `ScrollEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollEffect {}

/// The effect data of a mesh effect of the kind `WaterEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterEffect {}

/// The effect data of a mesh effect of the kind `GlowEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlowEffect {}

/// The effect data of a mesh effect of the kind `WaveEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaveEffect {}

/// The effect data of a mesh effect of the kind `GlowAlphaEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlowAlphaEffect {}

/// The effect data of a mesh effect of the kind `FlashAlphaEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlashAlphaEffect {}

/// The effect data of a mesh effect of the kind `WibbleEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WibbleEffect {}

/// The effect data of a mesh effect of the kind `FlameEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlameEffect {}

/// The effect data of a mesh effect of the kind `BounceEffect`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceEffect {}

/// The effect data of a mesh effect of the kind `MapMeshEffects`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapMeshEffects {}

/// The effect data of a mesh effect of the kind `MeshBounce`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshBounce {}

/// The effect data of a mesh effect of the kind `MeshBounds`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L6 (`world::mesh_fx` leaves);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshBounds {}

/// Who holds a mesh effect (4d L6 `registry` T1, P3-10). **Provisional
/// declaration of wave 4b's step K0-D**.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MeshEffectHost(pub i32);

// =============================================================== T: state

/// T50 [fixed 4b S16; fields beyond `bounce_count` by this plan and L6]. The state
/// of `world::mesh_fx`.
#[derive(Default)]
pub struct MeshFx {
    /// `D_80135483` [fixed 4b; P4-07: Q-4dL6-4, renamed from `bounce_active`]:
    /// the number of bounce effects (the bounce leaf adds and removes one per
    /// effect, a wrapping `u8`); the frame hooks run while it is not 0.
    pub bounce_count: u8,
    /// NEW \[P3-11: Q-4dL6-1; R-field\]: the map's mesh effects, 4d L6's registry
    /// (`id/world.c`).
    pub map_effects: MapMeshEffects,
    /// NEW [P3-11, L6 `bounce.md` T2]: `D_80135480` to `D_80135482`, the main
    /// player's contact with a bouncy floor this frame.
    pub bounce: MeshBounce,
    /// `D_80136ED0` \[O3 not: one view; R-3.6\]: the actors' mesh-effect
    /// instances, made by `init_mesh_fx`, `None` after `free_mesh_fx` (the
    /// original's null pool).
    pub instances: Option<FreeListPool<MeshFxInstance>>,
    /// `D_80136ED4` \[O14: the instance, not its vector\]: the instance whose
    /// effects are running or ran last (set before the update loop, read by
    /// `running_flash_effect`). `None` before the first loop.
    pub running: Option<MeshFxId>,
    /// `D_80136ED8`: the marker of the actor whose effect is being made (set
    /// before each init hook, read by the bounce leaf). `None` before the first.
    pub making_for: Option<MarkerId>,
}

/// T51 \[fixed\]. One actor's mesh effects: the record of `D_80136ED0` (8 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshFxInstance {
    /// +0: the mesh groups of the actor's model (`_glidmake_entrypoint_5`);
    /// `None` only in a free slot.
    pub groups: Option<MeshGroupsRef>,
    /// +4: the effects, one per mesh id that names one (a vector of 0xA8-byte entries).
    pub effects: Vec<MeshEffect>,
}

/// T52 \[fixed\]. One mesh effect (an entry of 0xA8 bytes).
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

/// T54 \[fixed O2\]. The kind number (the entry's +4), for the tests by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshEffectKind {
    Light,
    Scroll,
    Controller,
    Water,
    Glow,
    Wave,
    GlowA,
    FlashA,
    Wibble,
    Flame,
    Bounce,
}

/// T55 \[fixed O14\]. Where a mesh effect is: its instance and its index there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshEffectSlot {
    pub instance: MeshFxId,
    pub index: usize,
}

// =============================================================== T: the controller (1EC6180)

/// T56 \[fixed O2: the mode byte +0x29 is written only with 0 to 7\]. What the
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

/// T57 \[fixed R-hook, Q-4b4-16\]. The functions the controller can call back:
/// no function stores one (`func_800EE0F0`, `func_800EE0F8` have no caller),
/// so the set is empty and the fields are always `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControllerCallback {}

/// T58 [fixed; O3: the kernels' views are `bt_render`'s state types, built by
/// the accessors below]. The controller's data (0xA0 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControllerEffect {
    /// +0 \[O4: tested against 0\]: the sound source; `None` for none.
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
    /// +0x28 \[O1: 0, 2 and decrements\]: frames until a finished fade or colour stops.
    pub pending: u8,
    /// +0x29.
    pub mode: ControllerMode,
    /// +0x2C, +0x38: the translation's ends.
    pub start: Vec3,
    pub end: Vec3,
    /// +0x44, +0x48.
    pub time: f32,
    pub duration: f32,
    /// +0x4C, +0x4E \[O1: raw halfwords the callers store and read\].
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

// =============================================================== T, F: the map registry's wave kind (1EC6180)

/// T59 \[preferred; O3: the registry's data of this kind, Q-4b4-17\]. The data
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
    /// +0x18: read, not written here \[P\].
    pub second_period: i16,
    /// +0x1A, +0x1B, +0x1C \[O1: 0 or 1\]: the axes not masked by the argument's tens.
    pub axes: [u8; 3],
}

// =============================================================== the service trait

/// The state trait \[fixed 4b F16\].
pub trait MeshFxState {
    fn mesh_fx(&self) -> &MeshFx;
    fn mesh_fx_mut(&mut self) -> &mut MeshFx;
}

/// T61 \[preferred; Q-4b4-15\]. The leaf kinds (all but `Controller`), for the
/// three hook methods: one `match` arm per kind in the implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LeafKind {
    Light,
    Scroll,
    Water,
    Glow,
    Wave,
    GlowA,
    FlashA,
    Wibble,
    Flame,
    Bounce,
}

/// Up-calls into `world::mesh_fx` and its leaves (4b's F37 with the methods
/// the plans add by R-up and R-leaf). The first five methods are 4a's
/// committed ones, the next two the interface plan's, the rest `g4/mesh_fx.md`'s
/// additions and the root's calls into its leaves.
pub trait MeshFxWorld: Sized {
    /// Makes the pool of mesh effects. The original's `func_80105C20`.
    fn init_mesh_fx(&mut self);
    /// Frees the pool of mesh effects. The original's `func_80105C48`.
    fn free_mesh_fx(&mut self);
    /// Runs the actor's mesh effect for a frame. The original's
    /// `func_801061D8`.
    fn update_mesh_fx(&mut self, actor: ActorIndex);
    /// Makes the actor's mesh effect (`func_80105DFC`).
    fn acquire_mesh_fx(&mut self, actor: ActorIndex);
    /// Releases the actor's mesh effect (`func_80106138`).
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
    fn init_controller(
        &mut self,
        effect: &mut ControllerEffect,
        range_index: i32,
        groups: MeshGroupsRef,
        mesh: i16,
    );
    fn update_controller(
        &mut self,
        effect: &mut ControllerEffect,
        groups: MeshGroupsRef,
        mesh: i16,
    );
    fn release_controller(&mut self, effect: &mut ControllerEffect);
    fn init_map_mesh_wave(
        &mut self,
        wave: &mut MapMeshWave,
        argument: i32,
        groups: MeshGroupsRef,
        mesh: i16,
    );
    // -- NEW: the root's calls into its leaves (R-leaf; the hook signatures this plan fixes)
    /// The kinds' hooks (`D_80124440`): init (slot, the index in the kind's
    /// range, the groups, the mesh id, the host: the root passes
    /// `MeshEffectHost::ACTOR`, the original's constant 4; P3-10, L6 reads
    /// it in wibble and bounce), update (slot, groups, mesh id), release (slot).
    fn init_mesh_effect(
        &mut self,
        kind: LeafKind,
        slot: MeshEffectSlot,
        range_index: i32,
        groups: MeshGroupsRef,
        mesh: i16,
        host: MeshEffectHost,
    );
    fn update_mesh_effect(
        &mut self,
        kind: LeafKind,
        slot: MeshEffectSlot,
        groups: MeshGroupsRef,
        mesh: i16,
    );
    fn release_mesh_effect(&mut self, kind: LeafKind, slot: MeshEffectSlot);
    /// `_idbounce_entrypoint_6`, `_7`.
    fn mesh_bounce_before_actors(&mut self);
    fn mesh_bounce_after_actors(&mut self);
}
