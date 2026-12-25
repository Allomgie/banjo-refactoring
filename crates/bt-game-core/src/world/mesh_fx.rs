//! Map mesh effects: one registry with a two-phase update (ARCHITECTURE section 4.16).
//!
//! The root of the mesh effects (`g4/mesh_fx.md`; from `core2/1EDED00.c`, the
//! actors' effects, `core2/1EC6180.c`, the controller and the map's wave, and
//! `core2/1EC7E20.c`, the bounce's frame hooks). K0-D declared the shared items
//! (the state [`MeshFx`], the instances, the effect kinds, the controller, the
//! state trait [`MeshFxState`] and the service trait [`MeshFxWorld`]); the
//! steps `rest_mesh_fx_a` and `rest_mesh_fx_b` of wave 4b are the two parts that
//! fill the module with the plan's functions. **Part a ports** (22 originals):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80105C20`, `func_80105C48` | [`init_mesh_fx`], [`free_mesh_fx`] |
//! | `func_80105DFC` | [`acquire_mesh_fx`] with [`MeshEffectKind::of_mesh_id`] and the private `make_effect` (`func_80106320`) |
//! | `func_80106138`, `func_801060E4` | [`release_mesh_fx`], the private `free_instance` |
//! | `func_801061D8` | [`update_mesh_fx`] |
//! | `func_801063C0` | [`MeshFx::instance`], [`MeshFx::instance_mut`] |
//! | `func_80106314`, `func_8010649C`, `func_80106520`, `func_801065A4` | [`MeshFx::making_for`], [`MeshFx::find_controller`], [`MeshFx::running_flash_effect`], [`MeshFx::groups_of`] |
//! | `func_801063EC`, `func_8010647C` | [`MeshFx::rebind`], [`rebind_mesh_fx`] |
//! | `func_800ED964`, `func_800ED9B4` | the private `ControllerEffect::begin`, [`ControllerEffect::start_translation`] |
//! | `func_800EDA24`, `func_800EDA2C` | [`ControllerEffect::current`], [`ControllerEffect::contains_xz`] |
//! | `func_800EC898`, `func_800EC890`, `func_800EC9E0` | [`init_map_mesh_wave`], [`release_map_mesh_wave`], [`update_map_mesh_wave`] |
//!
//! **Part b ports** (22 originals, the rest of the controller and the bounce's
//! frame hooks):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800EDB20`, `func_800EE108`, `func_800EDAF4` | [`init_controller`], [`update_controller`], [`release_controller`] |
//! | `func_800EDBA0` | [`ControllerEffect::start_translation`] with [`Easing::Linear`] |
//! | `func_800EDC10`, `func_800EDC64`, `func_800EDFBC` | [`ControllerEffect::start_offset`] (modes 3, 7, 4) |
//! | `func_800EDCB8`, `func_800EDCEC` | [`ControllerEffect::hold_offset`] |
//! | `func_800EDD68`, `func_800EDDDC` | [`ControllerEffect::start_fade`] |
//! | `func_800EDE54` | [`ControllerEffect::start_color`] |
//! | `func_800EDF2C`, `func_800EDF98` | [`ControllerEffect::start_alpha`] |
//! | `func_800EE0F0`, `func_800EE0F8` | [`ControllerEffect::set_callback`], [`ControllerEffect::set_stored_callback`] |
//! | `func_800EE100` | [`ControllerEffect::set_current`] |
//! | `func_800EDD20`, `func_800EE010`, `func_800EE040` | [`start_offset_with_sound`], [`start_moving_sound`], [`start_sound`] |
//! | `func_800EE718`, `func_800EE748` | [`update_mesh_bounce_before_actors`], [`update_mesh_bounce_after_actors`] |
//!
//! **Dropped:** `func_80105CD0`, the defragmentation of the instances (D-20:
//! nothing moves under its owner).
//!
//! Original globals: `D_80135483` is [`MeshFx::bounce_count`], `D_80136ED0`,
//! `D_80136ED4` and `D_80136ED8` are [`MeshFx::instances`], [`MeshFx::running`]
//! and [`MeshFx::making_for`], and the table `D_80123580` is the ROM content
//! [`MeshWaveTable`]. The records of 4d L6's leaves are provisional.
//!
//! # Equivalence decisions
//!
//! - **The vectors are `Vec`s, the pool is a [`FreeListPool`]** (D-20): an
//!   instance owns its effects, which are pushed in order; the original's
//!   pointer to the running vector (`D_80136ED4`) is the instance's id (O14).
//! - **The kinds' hooks** (`D_80124440`) are a `match` over [`MeshEffectData`]:
//!   the ten leaves are reached through [`MeshFxWorld::init_mesh_effect`],
//!   `update_mesh_effect` and `release_mesh_effect`. The controller's own three
//!   hooks (`func_800EDB20`, `func_800EE108`, `func_800EDAF4`) are
//!   [`init_controller`], [`update_controller`] and [`release_controller`]; the
//!   root reaches them through the same service trait
//!   ([`MeshFxWorld::init_controller`], `update_controller`,
//!   `release_controller`) with the controller taken out of its entry for the
//!   call and put back, and the concrete world forwards each to these
//!   functions. The calls and their order are those of the original's table.
//! - **No instance, a freed slot:** `func_801063C0` indexes the pool with the
//!   actor's id without a test. An actor without an instance reads the pool's
//!   head slot, a freed slot reads stale bytes; both panic here, with their own
//!   message (glitch candidates).
//! - **The wave's table search** ends at the table's end row, as the original's
//!   loop does, and uses that row when nothing matches.
//! - **The effect's mesh groups** are a copy of the instance's at the time the
//!   effect is made and are rewritten with them by [`MeshFx::rebind`].
//! - **The merged setters** (`func_800EDC10`, `func_800EDC64`, `func_800EDFBC`;
//!   `func_800EDCB8`, `func_800EDCEC`; `func_800EDD68`, `func_800EDDDC`;
//!   `func_800EDF2C`, `func_800EDF98`; `func_800EDBA0`) differ only in the mode
//!   byte (or an axis, or a constant argument); the parameter selects it. The
//!   stores of a setter come in the original's order, which nothing can observe
//!   (no call and no stop lies between them).
//! - **The kernels** the update runs through `_glid_entrypoint_0` are
//!   [`MeshKernel`] values: the kernel and the state it reads (the views of
//!   [`ControllerEffect::fade_blend`] and its siblings), which the world hands to
//!   `bt_render::model::mesh_kernels` over every run of the mesh's vertices. The
//!   original's kernel reads the controller's bytes at the call; the view holds
//!   the same fields at the same moment.
//! - **The sound's random steps** draw from the secondary random stream (the
//!   original calls `func_800DC264` and `func_800DC214`; the plan's
//!   `next_float_in` and `next_int_in` are the primary stream's).
//! - **The update's division** `time / duration` of a sounding controller is
//!   0 / 0 when both are 0, which the console stops on (an invalid
//!   operation); the port stops there too ([`bt_core::math::float::float_trap`]),
//!   before it reads the sound. A glitch candidate; DEVIATIONS row.
//! - **The fields `func_800EDB20` leaves alone** (`from`, `to`, the pitch range,
//!   the translation's ends, the fade's and the colour's ends) hold what the
//!   entry's memory held in the original (a fresh heap block) and zero here; each
//!   is written by the setter of the mode that reads it before anything reads it.

pub mod bounce;
pub mod flame;
pub mod flash;
pub mod furnace_fire;
pub mod glow;
pub mod gold_hoard;
pub mod light;
pub mod registry;
pub mod scroll;
pub mod twinkle;
pub mod vp;
pub mod water;
pub mod wave;
pub mod wibble;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::MeshFxId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{
    EngineWorld, FrameworkWorld, MeshGroupsRef, ModelRenderWorld, ModelWorld, SoundWorld,
};
use crate::world::manager::ManagerWorld;
use bt_audio::sfx::SourceId;
use bt_core::collections::FreeListPool;
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::vec3::Vec3;
use bt_render::model::mesh_kernels::{Axis, ColorBlend, Easing, Offset, Rotation, Translation};

/// The effect data of the kind `LightEffect`: 4d L6's unit `light` moved the type to `world::mesh_fx::light` (K0-D's stand-in was
/// provisional); re-exported here.
pub use light::LightEffect;

/// The effect data of the kind `ScrollEffect`: 4d L6's unit `light` moved the type to `world::mesh_fx::scroll` (K0-D's stand-in was
/// provisional); re-exported here.
pub use scroll::ScrollEffect;

/// The effect data of the kind `WaterEffect`: 4d L6's unit `water` moved the type to `world::mesh_fx::water` (K0-D's stand-in was
/// provisional); re-exported here.
pub use water::WaterEffect;

/// The effect data of the kind `GlowEffect`: 4d L6's unit `light` moved the type to `world::mesh_fx::glow` (K0-D's stand-in was
/// provisional); re-exported here.
pub use glow::GlowEffect;

/// The effect data of the kind `WaveEffect`: 4d L6's unit `water` moved the type to `world::mesh_fx::wave` (K0-D's stand-in was
/// provisional); re-exported here.
pub use wave::WaveEffect;

/// The effect data of the kind `GlowAlphaEffect`: 4d L6's unit `light` moved the type to `world::mesh_fx::glow` (K0-D's stand-in was
/// provisional); re-exported here.
pub use glow::GlowAlphaEffect;

/// The effect data of a mesh effect of the kind `FlashAlphaEffect`: 4d L6's unit `flash` moved the type to `world::mesh_fx::flash`
/// (K0-D's stand-in was provisional); re-exported here.
pub use flash::FlashAlphaEffect;

/// The effect data of the kind `WibbleEffect`: 4d L6's unit `water` moved the type to `world::mesh_fx::wibble` (K0-D's stand-in was
/// provisional); re-exported here.
pub use wibble::WibbleEffect;

/// The effect data of the kind `FlameEffect`: 4d L6's unit `water` moved the type to `world::mesh_fx::flame` (K0-D's stand-in was
/// provisional); re-exported here.
pub use flame::FlameEffect;
/// The effect data of the kinds `TwinkleEffect`, `TwinkleAlphaEffect` and `TwinkleColourEffect`: 4d L6's unit `twinkle` moved the types to
/// `world::mesh_fx::twinkle` (K0-D's stand-ins were provisional); re-exported here.
pub use twinkle::{TwinkleAlphaEffect, TwinkleColourEffect, TwinkleEffect};

/// The effect data of the kind `BounceEffect` and the frame's contact state `MeshBounce`: 4d L6's unit `bounce` completed the types in
/// `world::mesh_fx::bounce` (K0-D's stand-ins were provisional); re-exported here.
pub use bounce::{BounceEffect, MeshBounce};

/// The map's mesh effects (`D_80127EF8`): 4d L6's unit `registry` moved the type to `world::mesh_fx::registry` (K0-D's stand-in
/// was provisional); re-exported here.
pub use registry::MapMeshEffects;

/// The bounds of one mesh group: two corners in whole units, the pair of
/// `s16` triples `_glidmake_entrypoint_2` writes (`g4/progress.md`: declared by
/// 4b group 4). Step `rest_mesh_fx_a` of wave 4b gives the K0-D stand-in its
/// two fields (the only user of the type is this module).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBounds {
    /// The lower corner (x, y, z).
    pub low: [i16; 3],
    /// The upper corner (x, y, z).
    pub high: [i16; 3],
}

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

    /// Whether the map has mesh effects (`D_80127EF8`: state, not a call;
    /// `g1/manager.md` F11, D-4b-5).
    fn has_map_mesh_effects(&self) -> bool;

    /// A frame of the map's mesh effects (`_idworld_entrypoint_5`;
    /// `g1/manager.md` F11, D-4b-5).
    fn update_map_mesh_effects(&mut self);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_idworldmake_entrypoint_4`. Empty: the registry's init.
    fn init_map_mesh_effects(&mut self);
    /// `_idworldmake_entrypoint_3`. Frees every entry of the registry.
    fn free_map_mesh_effects(&mut self);
    /// `_idworldmake_entrypoint_0`. Makes an entry for each mesh id of a model that names an effect, for a host (P2-103, P3-10).
    fn create_mesh_effects(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        host: crate::world::mesh_fx::MeshEffectHost,
    );
    /// `_idworldmake_entrypoint_2`. Removes the entries of an owner.
    fn remove_mesh_effects(&mut self, owner: crate::actors::framework::world::MeshGroupsRef);
    /// `_idworldmake_entrypoint_5`. Stores the switch of every entry of an owner (as it comes).
    fn set_mesh_effects_enabled(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        enabled: i32,
    );
    /// `_idworldmake_entrypoint_6`. As `set_mesh_effects_enabled`, but for the kinds in a mask.
    fn set_mesh_effects_enabled_except(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        enabled: i32,
        kinds: crate::world::mesh_fx::registry::MapMeshEffectKinds,
    );
    /// `_idworldmake_entrypoint_7`. Stores the switch of one mesh id of an owner.
    fn set_mesh_effect_enabled(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        mesh: i32,
        enabled: i32,
    );
    /// `_vpmodule_entrypoint_0`. The vertex effects of one map section; `None` for a section without any; the vertex set and a tint go to the model's copy (P2-103).
    fn new_vertex_effects(
        &mut self,
        section: Option<crate::actors::framework::world::ModelSectionRef>,
        vertices: Option<crate::actors::framework::world::VertexBufferRef>,
        tint: [i32; 3],
    ) -> Option<Box<crate::world::scene::map_layers::VertexEffects>>;
    /// `_vpmodule_entrypoint_1`. Frees a section's vertex effects.
    fn free_vertex_effects(
        &mut self,
        effects: Box<crate::world::scene::map_layers::VertexEffects>,
        section: Option<crate::actors::framework::world::ModelSectionRef>,
    );
    /// `_vpmodule_entrypoint_2`. Each enabled entry's update (P2-103).
    fn update_vertex_effects(
        &mut self,
        effects: &mut crate::world::scene::map_layers::VertexEffects,
        section: Option<crate::actors::framework::world::ModelSectionRef>,
    );
    /// `_vpmodule_entrypoint_3`. The draw step: applies the effects to every changed, visible vertex group of the vertex set (P2-103).
    fn apply_vertex_effects(
        &mut self,
        effects: &mut crate::world::scene::map_layers::VertexEffects,
        section: Option<crate::actors::framework::world::ModelSectionRef>,
        vertices: Option<crate::actors::framework::world::VertexBufferRef>,
    );
    /// `_vpmodule_entrypoint_4`. Switches the effect with an id on or off; `false` if the section has none with it.
    fn set_vertex_effect_enabled(
        &mut self,
        effects: &mut crate::world::scene::map_layers::VertexEffects,
        section: Option<crate::actors::framework::world::ModelSectionRef>,
        id: i32,
        enabled: i32,
    ) -> bool;
    /// `_idworldmake_entrypoint_1`. One entry for a mesh id as a given range id.
    fn create_mesh_effect_as(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        range_id: i32,
        mesh: i32,
        host: crate::world::mesh_fx::MeshEffectHost,
    );
    /// `_idworld_entrypoint_0` with `_idglowa_entrypoint_1`. The glow effect of a mesh id; `None` without one.
    fn find_map_glow_alpha(
        &mut self,
        mesh: i32,
    ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex>;
    fn glow_alpha_level(&mut self, effect: crate::world::mesh_fx::registry::MapEffectIndex) -> f32;
    /// `_idworld_entrypoint_3`. The controller effect of a mesh id, driven through the root's controller functions.
    fn find_map_controller(
        &mut self,
        mesh: i32,
    ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex>;
    fn map_controller_mut(
        &mut self,
        effect: crate::world::mesh_fx::registry::MapEffectIndex,
    ) -> &mut crate::world::mesh_fx::ControllerEffect;
    /// `_idworld_entrypoint_4` with `_idwibble_entrypoint_5`. The wibble of an owner's mesh id, and its height offset.
    fn find_map_wibble(
        &mut self,
        owner: crate::actors::framework::world::MeshGroupsRef,
        mesh: i32,
    ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex>;
    fn set_wibble_height_offset(
        &mut self,
        effect: crate::world::mesh_fx::registry::MapEffectIndex,
        offset: i16,
    );
    /// `_idwater_entrypoint_1`. A water effect's height (`bt_render::particles`, §5.5).
    fn water_height(&mut self, effect: crate::world::mesh_fx::registry::MapEffectIndex) -> i16;
}

// =============================================================== the actor's fields

/// The actor's fields the mesh effects read and write (4a's actor: +0x70, +0x74,
/// +0x7C and +0x90 `mesh_fx`): state, not a call. The concrete world forwards
/// each method to the actor array.
pub trait MeshFxActorQuery {
    /// The actor's instance (+0x90); `None` for the stored 0.
    fn actor_mesh_fx(&self, actor: ActorIndex) -> Option<MeshFxId>;
    /// Stores the actor's instance (+0x90).
    fn set_actor_mesh_fx(&mut self, actor: ActorIndex, id: Option<MeshFxId>);
    /// The actor's marker (+0x00).
    fn actor_marker(&self, actor: ActorIndex) -> MarkerId;
    /// The marker's model asset (+0x14).
    fn marker_model_asset(&self, marker: MarkerId) -> u16;
    /// Whether the actor has a second vertex buffer (territory bit 24).
    fn actor_has_two_buffers(&self, actor: ActorIndex) -> bool;
    /// Whether the actor's resources are acquired (territory bit 3).
    fn actor_resources_acquired(&self, actor: ActorIndex) -> bool;
    /// Whether the actor is blocked (behaviour bit 22).
    fn actor_blocked(&self, actor: ActorIndex) -> bool;
    /// Whether the actor was drawn this frame (activity bit 12).
    fn actor_drawn(&self, actor: ActorIndex) -> bool;
}

// =============================================================== the kinds

/// The host the root passes to a leaf's init hook for an actor's effect: the
/// original's constant fifth argument, 4 (P3-10).
const ACTOR_HOST: MeshEffectHost = MeshEffectHost(4);

impl MeshEffectKind {
    /// H1 \[fixed\]. The kind and the index in its range for a mesh id, as the
    /// ranges of `func_80105DFC` give them; `None` outside them.
    #[doc(alias = "func_80105DFC")]
    pub fn of_mesh_id(id: i16) -> Option<(Self, i32)> {
        // (first id, one past the last, the id the index counts from, kind)
        const RANGES: [(i32, i32, i32, MeshEffectKind); 12] = [
            (0x65, 0xC8, 0x64, MeshEffectKind::Scroll),
            (0xC8, 0x12C, 0xC8, MeshEffectKind::Light),
            (0x12C, 0x190, 0x12C, MeshEffectKind::Water),
            (0x190, 0x1F4, 0x190, MeshEffectKind::Controller),
            (0x1F4, 0x258, 0x1F4, MeshEffectKind::Glow),
            (0x258, 0x2BC, 0x258, MeshEffectKind::Controller),
            (0x2BC, 0x320, 0x2BC, MeshEffectKind::Wave),
            (0x320, 0x384, 0x320, MeshEffectKind::GlowA),
            (0x384, 0x3E8, 0x384, MeshEffectKind::FlashA),
            (0x4B0, 0x6A4, 0x4B0, MeshEffectKind::Wibble),
            (0x6A4, 0x708, 0x6A4, MeshEffectKind::Bounce),
            (0x76C, 0x7D0, 0x76C, MeshEffectKind::Flame),
        ];
        let id = i32::from(id);
        RANGES
            .iter()
            .find(|(first, end, _, _)| (*first..*end).contains(&id))
            .map(|&(_, _, base, kind)| (kind, id - base))
    }

    /// The leaf this kind is dispatched to; `None` for the controller, whose
    /// hooks are this module's.
    fn leaf(self) -> Option<LeafKind> {
        Some(match self {
            MeshEffectKind::Light => LeafKind::Light,
            MeshEffectKind::Scroll => LeafKind::Scroll,
            MeshEffectKind::Controller => return None,
            MeshEffectKind::Water => LeafKind::Water,
            MeshEffectKind::Glow => LeafKind::Glow,
            MeshEffectKind::Wave => LeafKind::Wave,
            MeshEffectKind::GlowA => LeafKind::GlowA,
            MeshEffectKind::FlashA => LeafKind::FlashA,
            MeshEffectKind::Wibble => LeafKind::Wibble,
            MeshEffectKind::Flame => LeafKind::Flame,
            MeshEffectKind::Bounce => LeafKind::Bounce,
        })
    }
}

impl MeshEffectData {
    /// The kind of this data.
    pub fn kind(&self) -> MeshEffectKind {
        match self {
            MeshEffectData::Light(_) => MeshEffectKind::Light,
            MeshEffectData::Scroll(_) => MeshEffectKind::Scroll,
            MeshEffectData::Controller(_) => MeshEffectKind::Controller,
            MeshEffectData::Water(_) => MeshEffectKind::Water,
            MeshEffectData::Glow(_) => MeshEffectKind::Glow,
            MeshEffectData::Wave(_) => MeshEffectKind::Wave,
            MeshEffectData::GlowA(_) => MeshEffectKind::GlowA,
            MeshEffectData::FlashA(_) => MeshEffectKind::FlashA,
            MeshEffectData::Wibble(_) => MeshEffectKind::Wibble,
            MeshEffectData::Flame(_) => MeshEffectKind::Flame,
            MeshEffectData::Bounce(_) => MeshEffectKind::Bounce,
        }
    }

    /// A fresh entry's data for a kind (the vector's new element, before its
    /// init hook).
    pub fn new(kind: MeshEffectKind) -> Self {
        match kind {
            MeshEffectKind::Light => MeshEffectData::Light(LightEffect::default()),
            MeshEffectKind::Scroll => MeshEffectData::Scroll(ScrollEffect::default()),
            MeshEffectKind::Controller => MeshEffectData::Controller(ControllerEffect::default()),
            MeshEffectKind::Water => MeshEffectData::Water(WaterEffect::default()),
            MeshEffectKind::Glow => MeshEffectData::Glow(GlowEffect::default()),
            MeshEffectKind::Wave => MeshEffectData::Wave(WaveEffect::default()),
            MeshEffectKind::GlowA => MeshEffectData::GlowA(GlowAlphaEffect::default()),
            MeshEffectKind::FlashA => MeshEffectData::FlashA(FlashAlphaEffect::default()),
            MeshEffectKind::Wibble => MeshEffectData::Wibble(WibbleEffect::default()),
            MeshEffectKind::Flame => MeshEffectData::Flame(FlameEffect::default()),
            MeshEffectKind::Bounce => MeshEffectData::Bounce(BounceEffect::default()),
        }
    }
}

// =============================================================== the state's queries

impl MeshFx {
    /// The pool of instances.
    ///
    /// # Panics
    ///
    /// Before `init_mesh_fx` and after `free_mesh_fx`: the original reads the
    /// pool through its null pointer.
    fn pool(&self) -> &FreeListPool<MeshFxInstance> {
        self.instances
            .as_ref()
            .expect("the mesh effect pool is read without a pool: the original reads address 0")
    }

    /// The pool of instances, to change (as [`MeshFx::pool`]).
    fn pool_mut(&mut self) -> &mut FreeListPool<MeshFxInstance> {
        self.instances
            .as_mut()
            .expect("the mesh effect pool is read without a pool: the original reads address 0")
    }

    /// H2 \[fixed C3\]. `func_801063C0` (no `return` in the C: its result is
    /// `freelist_at`'s): the actor's instance.
    ///
    /// # Panics
    ///
    /// For `None`, where the original reads the pool's head slot, which holds
    /// no instance, and for a freed slot, where it reads stale bytes (glitch
    /// candidates).
    #[doc(alias = "func_801063C0")]
    pub fn instance(&self, id: Option<MeshFxId>) -> &MeshFxInstance {
        let id = id.expect(
            "the mesh effect instance of an actor without one: the original reads the pool's head slot",
        );
        let instance = self.pool().at(i32::from(id.0.get()));
        assert!(
            instance.groups.is_some(),
            "the mesh effect instance of a freed slot: the original reads stale bytes"
        );
        instance
    }

    /// The actor's instance, to change (as [`MeshFx::instance`]).
    #[doc(alias = "func_801063C0")]
    pub fn instance_mut(&mut self, id: Option<MeshFxId>) -> &mut MeshFxInstance {
        // The checks of `instance`, then the slot again.
        let _ = self.instance(id);
        let id = id.expect("checked by `instance`");
        self.pool_mut().at_mut(i32::from(id.0.get()))
    }

    /// The effect a slot names.
    ///
    /// # Panics
    ///
    /// As [`MeshFx::instance`], and for an index beyond the instance's effects.
    pub fn effect_mut(&mut self, slot: MeshEffectSlot) -> &mut MeshEffect {
        &mut self.instance_mut(Some(slot.instance)).effects[slot.index]
    }

    /// F182 \[fixed\]. `func_80106314`: the marker being made for.
    #[doc(alias = "func_80106314")]
    pub fn making_for(&self) -> Option<MarkerId> {
        self.making_for
    }

    /// F183 \[fixed O14, O4\]. `func_8010649C`: the first controller of the
    /// actor's instance with mesh id `id`; `None` (the original's NULL) if there
    /// is none.
    ///
    /// # Panics
    ///
    /// As [`MeshFx::instance`].
    #[doc(alias = "func_8010649C")]
    pub fn find_controller(&self, instance: Option<MeshFxId>, id: i32) -> Option<MeshEffectSlot> {
        let found = self.instance(instance).effects.iter().position(|effect| {
            effect.data.kind() == MeshEffectKind::Controller && i32::from(effect.id) == id
        })?;
        Some(MeshEffectSlot {
            instance: instance.expect("checked by `instance`"),
            index: found,
        })
    }

    /// F184 \[fixed O14\]. `func_80106520`: the first flash effect of the running
    /// instance with mesh id `id`; `None` (NULL) if there is none.
    ///
    /// # Panics
    ///
    /// Before any effect ran (the original reads a vector through a null
    /// pointer), and as [`MeshFx::instance`] for a running instance that was
    /// freed since.
    #[doc(alias = "func_80106520")]
    pub fn running_flash_effect(&self, id: i32) -> Option<MeshEffectSlot> {
        let running = self
            .running
            .expect("no mesh effect ran yet: the original reads a vector through a null pointer");
        let found = self
            .instance(Some(running))
            .effects
            .iter()
            .position(|effect| {
                effect.data.kind() == MeshEffectKind::FlashA && i32::from(effect.id) == id
            })?;
        Some(MeshEffectSlot {
            instance: running,
            index: found,
        })
    }

    /// F185 \[fixed O4\]. `func_801065A4`: the actor's mesh groups; `None` for an
    /// actor without effects (the original's 0).
    ///
    /// # Panics
    ///
    /// As [`MeshFx::instance`] for an id.
    #[doc(alias = "func_801065A4")]
    pub fn groups_of(&self, instance: Option<MeshFxId>) -> Option<MeshGroupsRef> {
        instance?;
        self.instance(instance).groups
    }

    /// F186 \[fixed C3\]. `func_801063EC`: when `groups` differs from the
    /// instance's, writes it into every effect, then into the instance.
    ///
    /// # Panics
    ///
    /// As [`MeshFx::instance`].
    #[doc(alias = "func_801063EC")]
    pub fn rebind(&mut self, instance: Option<MeshFxId>, groups: MeshGroupsRef) {
        let state = self.instance_mut(instance);
        if state.groups != Some(groups) {
            for effect in &mut state.effects {
                effect.groups = groups;
            }
            state.groups = Some(groups);
        }
    }
}

/// F187 \[fixed; D: declared with one parameter, the caller's second argument
/// passes through to `func_801063EC`; no `return` read\]. `func_8010647C`: the
/// actor's instance to new mesh groups (the caller, wave 5's bouncy castle,
/// frees the old groups and makes the new).
///
/// # Panics
///
/// As [`MeshFx::instance`].
#[doc(alias = "func_8010647C")]
pub fn rebind_mesh_fx<W: MeshFxState + MeshFxActorQuery>(
    world: &mut W,
    actor: ActorIndex,
    groups: MeshGroupsRef,
) {
    let instance = world.actor_mesh_fx(actor);
    world.mesh_fx_mut().rebind(instance, groups);
}

// =============================================================== the controller (1EC6180)

impl ControllerEffect {
    /// F190 \[fixed; O13 none\]. `func_800ED9B4` (the quartic one) and
    /// `func_800EDBA0` (the linear one, part b's original; no caller of either
    /// in the game, decomp `dd255b2`; the two differ
    /// only in the mode byte and in the order of two plain stores): a
    /// translation from `start` to `end`, then `ControllerEffect::begin` (private).
    #[doc(alias = "func_800ED9B4")]
    #[doc(alias = "func_800EDBA0")]
    pub fn start_translation(
        &mut self,
        easing: Easing,
        start: &Vec3,
        end: &Vec3,
        duration: f32,
        target: i32,
    ) {
        self.start = *start;
        self.end = *end;
        self.mode = match easing {
            Easing::Quartic => ControllerMode::TranslateQuartic,
            Easing::Linear => ControllerMode::TranslateLinear,
        };
        self.current = 0;
        self.duration = duration;
        self.time = 0.0;
        // The original stores the low halfword.
        self.target = target as i16;
        self.begin();
    }

    /// H3 \[fixed C4\]. `func_800ED964`: a zero duration becomes 1e-5; then the
    /// callback (none in the game: no function stores one).
    #[doc(alias = "func_800ED964")]
    fn begin(&mut self) {
        if self.duration == 0.0 {
            self.duration = 1e-5;
        }
        if let Some(callback) = self.callback {
            match callback {}
        }
    }

    /// F197 \[fixed\]. `func_800EDA24`: `current`, the halfword at +0x4C. No
    /// caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800EDA24")]
    pub fn current(&self) -> i16 {
        self.current
    }

    /// F198 \[fixed; no caller\]. `func_800EDA2C`: whether `position` is within the
    /// bounds in x and z (low inclusive, high exclusive). No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "func_800EDA2C")]
    pub fn contains_xz(&self, position: &Vec3) -> bool {
        let bounds = &self.bounds;
        f32::from(bounds.low[0]) <= position.x
            && position.x < f32::from(bounds.high[0])
            && f32::from(bounds.low[2]) <= position.z
            && position.z < f32::from(bounds.high[2])
    }

    /// F191 \[fixed\]. `func_800EDC10` (mode 3, an offset of y), `func_800EDC64`
    /// (mode 7, an offset of z) and `func_800EDFBC` (mode 4, a rotation about the
    /// bounds' centre): `from` and `to` are the offset's or the angle's ends.
    /// Then `ControllerEffect::begin` (private). The original's three functions
    /// differ only in the mode byte they store. Panics for another mode.
    /// `func_800EDC10` and `func_800EDC64` are called by the game; no caller of
    /// `func_800EDFBC` (decomp `dd255b2`).
    #[doc(alias = "func_800EDC10")]
    #[doc(alias = "func_800EDC64")]
    #[doc(alias = "func_800EDFBC")]
    pub fn start_offset(
        &mut self,
        mode: ControllerMode,
        from: f32,
        to: f32,
        duration: f32,
        target: i32,
    ) {
        assert!(
            matches!(
                mode,
                ControllerMode::OffsetY | ControllerMode::OffsetZ | ControllerMode::Rotate
            ),
            "start_offset: {mode:?} is neither an offset nor a rotation"
        );
        self.mode = mode;
        self.from = from;
        self.time = 0.0;
        self.duration = duration;
        self.to = to;
        self.current = 0;
        // The original stores the low halfword.
        self.target = target as i16;
        self.begin();
    }

    /// F192 \[fixed\]. `func_800EDCB8` (y) and `func_800EDCEC` (z): an offset
    /// held at `amount`, the original's call of `func_800EDC10` or
    /// `func_800EDC64` with both ends `amount`, no time (the duration 0 that
    /// `ControllerEffect::begin` makes 1e-5) and the target 1. Both are called by
    /// the game's lava overlays.
    #[doc(alias = "func_800EDCB8")]
    #[doc(alias = "func_800EDCEC")]
    pub fn hold_offset(&mut self, axis: Axis, amount: f32) {
        let mode = match axis {
            Axis::Y => ControllerMode::OffsetY,
            Axis::Z => ControllerMode::OffsetZ,
        };
        self.start_offset(mode, amount, amount, 0.0, 1);
    }

    /// F193 \[fixed\]. `func_800EDD68` (the fade only) and `func_800EDDDC` (the
    /// fade with `scale_colors`, which also sets mode 6): the fade from `from` to
    /// `to`, its time 0, its duration (0.001 for one not above 0) and the shared
    /// `pending` counter 0. No caller of `func_800EDD68` in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "func_800EDD68")]
    #[doc(alias = "func_800EDDDC")]
    pub fn start_fade(
        &mut self,
        from: &[f32; 4],
        to: &[f32; 4],
        duration: f32,
        scale_colors: bool,
    ) {
        self.fade_from = *from;
        self.fade_to = *to;
        self.pending = 0;
        self.fade_time = 0.0;
        self.fade_duration = if duration > 0.0 { duration } else { 0.001 };
        if scale_colors {
            self.mode = ControllerMode::ScaleColors;
        }
    }

    /// F194 \[fixed C4\]. `func_800EDE54`: the colour from `from` to `to` (the
    /// integers converted to float), its time 0, its duration (0.001 for one not
    /// above 0) and `pending` 0. The mode stays as it is.
    #[doc(alias = "func_800EDE54")]
    pub fn start_color(&mut self, from: &[i32; 4], to: &[i32; 4], duration: f32) {
        self.color_from = from.map(|channel| channel as f32);
        self.color_to = to.map(|channel| channel as f32);
        self.pending = 0;
        self.color_duration = if duration > 0.0 { duration } else { 0.001 };
        self.color_time = 0.0;
    }

    /// F195 \[fixed C4\]. `func_800EDF2C` (and `func_800EDF98`, the same with
    /// both ends `from` and no time): mode 5, an alpha only. The colour's other
    /// channels are 0; the duration is 0.001 when it is not above 0 (it is for
    /// `func_800EDF98`). No caller of either in the game (decomp `dd255b2`; the
    /// only caller of `func_800EDF2C` is `func_800EDF98`).
    #[doc(alias = "func_800EDF2C")]
    #[doc(alias = "func_800EDF98")]
    pub fn start_alpha(&mut self, from: i32, to: i32, duration: f32) {
        self.mode = ControllerMode::Alpha;
        self.pending = 0;
        self.color_from = [0.0, 0.0, 0.0, from as f32];
        self.color_to = [0.0, 0.0, 0.0, to as f32];
        self.color_duration = if duration > 0.0 { duration } else { 0.001 };
        self.color_time = 0.0;
    }

    /// F196 \[fixed\]. `func_800EE0F0`: the callback that `ControllerEffect::begin`
    /// and the update's end call. No caller in the game (decomp `dd255b2`): the
    /// set of callbacks is empty ([`ControllerCallback`]), so only `None` can be
    /// stored.
    #[doc(alias = "func_800EE0F0")]
    pub fn set_callback(&mut self, callback: Option<ControllerCallback>) {
        self.callback = callback;
    }

    /// F196 \[fixed\]. `func_800EE0F8`: the second callback, which nothing
    /// reads. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800EE0F8")]
    pub fn set_stored_callback(&mut self, callback: Option<ControllerCallback>) {
        self.stored_callback = callback;
    }

    /// F197 \[fixed\]. `func_800EE100`: `current`'s setter (the original stores
    /// through the pointer arithmetic of a halfword at +0x4C; the low halfword of
    /// `value`). No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800EE100")]
    pub fn set_current(&mut self, value: i32) {
        self.current = value as i16;
    }

    /// The fade's state as the kernels read it (O3).
    pub fn fade_blend(&self) -> ColorBlend {
        ColorBlend {
            from: self.fade_from,
            to: self.fade_to,
            time: self.fade_time,
            duration: self.fade_duration,
        }
    }

    /// The colour's state as the kernels read it (O3).
    pub fn color_blend(&self) -> ColorBlend {
        ColorBlend {
            from: self.color_from,
            to: self.color_to,
            time: self.color_time,
            duration: self.color_duration,
        }
    }

    /// The translation's state as the kernels read it (O3).
    pub fn translation(&self) -> Translation {
        Translation {
            start: self.start,
            end: self.end,
            time: self.time,
            duration: self.duration,
        }
    }

    /// The offset's state as the kernels read it (O3).
    pub fn offset(&self) -> Offset {
        Offset {
            from: self.from,
            to: self.to,
            time: self.time,
            duration: self.duration,
        }
    }

    /// The rotation's state as the kernels read it (O3): the angle's ends and
    /// the bounds.
    pub fn rotation(&self) -> Rotation {
        Rotation {
            from: self.from,
            to: self.to,
            min: self.bounds.low,
            max: self.bounds.high,
            time: self.time,
            duration: self.duration,
        }
    }
}

/// A kernel of `bt_render::model::mesh_kernels` with the state it reads: what
/// the controller's update has [`ModelRenderWorld::run_mesh_kernel`] run over
/// every run of a mesh's vertices (`_glid_entrypoint_0` with the kernel's
/// function; `g4/mesh_fx.md` C6, D-4b-5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeshKernel {
    /// `func_800EC9F0`.
    FadeColors(ColorBlend),
    /// `func_800ED144`.
    LerpColors(ColorBlend),
    /// `func_800ED424`.
    ScaleColors(ColorBlend),
    /// `func_800ED79C`.
    LerpAlpha(ColorBlend),
    /// `func_800ECD60` (quartic) and `func_800ECEEC` (linear).
    Translate(Translation, Easing),
    /// `func_800ED064` (y) and `func_800ED0D4` (z).
    Offset(Offset, Axis),
    /// `func_800ED7F8`.
    Rotate(Rotation),
    /// `chdiggerbossdoor_entrypoint_1`: a height of the exit lift of Hag 1's arena.
    AddPositionY(i16),
}

/// The time step of a fade or a colour before its kernel runs: the time moves
/// on and stops at the duration, where `pending` becomes 2 unless it runs
/// already (the fade and the colour share it).
fn advance_blend(time: &mut f32, duration: f32, pending: &mut u8, dt: f32) {
    *time += dt;
    if duration <= *time {
        *time = duration;
        if *pending == 0 {
            *pending = 2;
        }
    }
}

/// What follows a fade's or a colour's kernel: a running `pending` counts down,
/// and the frame it reaches 0 the duration is cleared, which stops the blend.
fn settle_blend(duration: &mut f32, pending: &mut u8) {
    if *pending != 0 {
        *pending -= 1;
        if *pending == 0 {
            *duration = 0.0;
        }
    }
}

/// F199 \[fixed C5\]. `func_800EDD20`: the sound of a moving mesh
/// ([`start_moving_sound`]), then an offset of y ([`ControllerEffect::start_offset`]
/// with [`ControllerMode::OffsetY`]). No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EDD20")]
pub fn start_offset_with_sound<W: SoundWorld>(
    world: &mut W,
    effect: &mut ControllerEffect,
    from: f32,
    to: f32,
    duration: f32,
    target: i32,
) {
    start_moving_sound(world, effect);
    effect.start_offset(ControllerMode::OffsetY, from, to, duration, target);
}

/// The sound of a moving mesh: sound 1004 at a pitch of 0.7 to 0.9.
const MOVING_SOUND: i32 = 1004;

/// F199 \[fixed C5\]. `func_800EE010`: [`start_sound`] with the sound 1004 and
/// the pitch range 0.7 to 0.9. Its only caller is `func_800EDD20`.
#[doc(alias = "func_800EE010")]
pub fn start_moving_sound<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect) {
    start_sound(world, effect, MOVING_SOUND, 0.7, 0.9);
}

/// The release policy `func_800EE040` gives its source (the bits of
/// `bt_audio::sfx::ReleasePolicy`).
const SOUND_RELEASE_POLICY: i32 = 3;

/// The volume `func_800EE040` starts its source at.
const SOUND_START_VOLUME: u32 = 0x7D00;

/// F199 \[fixed C5\]. `func_800EE040`: a looping sound for the controller:
/// the source allocated once (the controller keeps it; no source when the pool is
/// full, and the calls then name source 0 as the original's do), the pitch range
/// stored, the source's sound set, its release policy, its pitch (the middle of
/// the range) and its volume, then played. Its only caller is `func_800EE010`.
#[doc(alias = "func_800EE040")]
pub fn start_sound<W: SoundWorld>(
    world: &mut W,
    effect: &mut ControllerEffect,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
) {
    let source = match effect.sound {
        Some(source) => source,
        None => {
            let source = world.allocate_source();
            effect.sound = (!source.is_none()).then_some(source);
            source
        }
    };
    effect.pitch_min = pitch_min;
    effect.pitch_max = pitch_max;
    world.set_source_sound(source, sound);
    world.set_source_release_policy(source, SOUND_RELEASE_POLICY);
    world.set_source_pitch(source, (pitch_min + pitch_max) * 0.5);
    world.set_source_volume(source, SOUND_START_VOLUME);
    world.play_source(effect.sound);
}

/// F200 \[fixed\]. `func_800EDB20`: the controller's init hook (`range_index`
/// is not read): the controller cleared (no sound, no callback, mode 0, no
/// pending step, the current and target values, the times and the durations
/// 0), and the mesh's bounds from its mesh groups. Every other field keeps what
/// it held (see the module doc).
#[doc(alias = "func_800EDB20")]
pub fn init_controller<W: ModelRenderWorld>(
    world: &mut W,
    effect: &mut ControllerEffect,
    _range_index: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    effect.sound = None;
    effect.callback = None;
    effect.stored_callback = None;
    effect.mode = ControllerMode::Idle;
    effect.pending = 0;
    effect.current = 0;
    effect.target = 0;
    effect.fade_time = 0.0;
    effect.fade_duration = 0.0;
    effect.color_duration = 0.0;
    effect.color_time = 0.0;
    effect.time = 0.0;
    effect.duration = 0.0;
    effect.bounds = world.mesh_group_bounds(groups, mesh);
}

/// F202 \[fixed; no `return` read\]. `func_800EDAF4`: the controller's release
/// hook: its sound source, if it has one, is finished.
#[doc(alias = "func_800EDAF4")]
pub fn release_controller<W: SoundWorld>(world: &mut W, effect: &mut ControllerEffect) {
    if let Some(source) = effect.sound {
        world.finish_source(source);
    }
}

/// The progress from which the sound's volume fades out.
const FADE_OUT_FROM: f32 = 0.85;

/// The span of the progress over which the volume falls to 0 (the original's
/// constant, a little less than 1 - 0.85).
const FADE_OUT_SPAN: f32 = 0.14999998;

/// The range the sound's volume is kept in: the lowest and the highest.
const SOUND_VOLUME_RANGE: (i32, i32) = (0x7918, 0x7FFF);

/// The sound's random walk of one frame (the part of `func_800EE108` that
/// runs with a source): the pitch and the volume move by a random step within
/// their limits, the volume falls off towards the end of the movement.
fn jitter_sound<W: EngineWorld + SoundWorld>(
    world: &mut W,
    effect: &ControllerEffect,
    source: SourceId,
    dt: f32,
) {
    if effect.time == 0.0 && effect.duration == 0.0 {
        float_trap(format_args!(
            "mesh effect controller: the sound's progress is 0 / 0 (the console stops on an invalid operation)"
        ));
    }
    let progress = effect.time / effect.duration;
    let mut pitch = world.source_pitch(source);
    let mut volume = i32::from(world.source_volume(source));
    pitch += world.rng_mut().next_secondary_float_in(-1.0, 1.0) * dt;
    pitch = if effect.pitch_min > pitch {
        effect.pitch_min
    } else {
        pitch
    };
    pitch = if effect.pitch_max < pitch {
        effect.pitch_max
    } else {
        pitch
    };
    volume += world.rng_mut().next_secondary_int_in(-15, 15);
    let (lowest, highest) = SOUND_VOLUME_RANGE;
    volume = if highest < volume { highest } else { volume };
    volume = if lowest > volume { lowest } else { volume };
    if progress >= FADE_OUT_FROM {
        volume =
            truncate_to_i32((1.0 - (progress - FADE_OUT_FROM) / FADE_OUT_SPAN) * volume as f32);
    }
    world.set_source_pitch(source, pitch);
    world.set_source_volume(source, volume as u32);
}

/// F201 \[fixed C6\]. `func_800EE108`: the controller's update hook, once per
/// frame. The fade runs while its duration is above 0, then the colour
/// likewise (a fade or a colour that has reached its end runs its kernel for
/// two more frames, counted by the shared `pending`, before its duration is
/// cleared). Then, in the modes with a movement (all but 0 and 5), the time moves
/// on (it stops at the duration), the sound, if any, takes its random step, the
/// mode's kernel runs and, at the end, the mode is 0, `current` is `target`, the
/// callback is called (none in the game) and the sound is finished and dropped.
/// The kernels run through [`ModelRenderWorld::run_mesh_kernel`], over the
/// mesh `mesh` of `groups`.
#[doc(alias = "func_800EE108")]
pub fn update_controller<W: EngineWorld + SoundWorld + ModelRenderWorld>(
    world: &mut W,
    effect: &mut ControllerEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let dt = world.frame_time().delta();
    if effect.fade_duration > 0.0 {
        advance_blend(
            &mut effect.fade_time,
            effect.fade_duration,
            &mut effect.pending,
            dt,
        );
        world.run_mesh_kernel(groups, mesh, MeshKernel::FadeColors(effect.fade_blend()));
        settle_blend(&mut effect.fade_duration, &mut effect.pending);
    }
    if effect.color_duration > 0.0 {
        advance_blend(
            &mut effect.color_time,
            effect.color_duration,
            &mut effect.pending,
            dt,
        );
        let blend = effect.color_blend();
        let kernel = match effect.mode {
            ControllerMode::Alpha => MeshKernel::LerpAlpha(blend),
            ControllerMode::ScaleColors => MeshKernel::ScaleColors(blend),
            _ => MeshKernel::LerpColors(blend),
        };
        world.run_mesh_kernel(groups, mesh, kernel);
        settle_blend(&mut effect.color_duration, &mut effect.pending);
    }
    if matches!(effect.mode, ControllerMode::Idle | ControllerMode::Alpha) {
        return;
    }
    effect.time += dt;
    if effect.duration < effect.time {
        effect.time = effect.duration;
    }
    if let Some(source) = effect.sound {
        jitter_sound(world, effect, source, dt);
    }
    let kernel = match effect.mode {
        ControllerMode::TranslateQuartic => {
            Some(MeshKernel::Translate(effect.translation(), Easing::Quartic))
        }
        ControllerMode::TranslateLinear => {
            Some(MeshKernel::Translate(effect.translation(), Easing::Linear))
        }
        ControllerMode::OffsetY => Some(MeshKernel::Offset(effect.offset(), Axis::Y)),
        ControllerMode::Rotate => Some(MeshKernel::Rotate(effect.rotation())),
        ControllerMode::OffsetZ => Some(MeshKernel::Offset(effect.offset(), Axis::Z)),
        ControllerMode::ScaleColors | ControllerMode::Idle | ControllerMode::Alpha => None,
    };
    if let Some(kernel) = kernel {
        world.run_mesh_kernel(groups, mesh, kernel);
    }
    if effect.duration <= effect.time {
        effect.mode = ControllerMode::Idle;
        effect.current = effect.target;
        if let Some(callback) = effect.callback {
            match callback {}
        }
        if let Some(source) = effect.sound.take() {
            world.finish_source(source);
        }
    }
}

/// F176 \[fixed 4b; no `return` read\]. `func_800EE718`: while a bounce
/// effect exists (`bounce_count` is not 0, a wrapping count), the bounce leaf's
/// step before the actors.
#[doc(alias = "func_800EE718")]
pub fn update_mesh_bounce_before_actors<W: MeshFxWorld + MeshFxState>(world: &mut W) {
    if world.mesh_fx().bounce_count != 0 {
        world.mesh_bounce_before_actors();
    }
}

/// F176 \[fixed 4b; no `return` read\]. `func_800EE748`: as
/// [`update_mesh_bounce_before_actors`], the bounce leaf's step after the actors.
#[doc(alias = "func_800EE748")]
pub fn update_mesh_bounce_after_actors<W: MeshFxWorld + MeshFxState>(world: &mut W) {
    if world.mesh_fx().bounce_count != 0 {
        world.mesh_bounce_after_actors();
    }
}

// =============================================================== the map's wave (1EC6180)

/// T60 \[fixed R-1.10\]. `D_80123580`: rows (map, mesh id, period, amplitude),
/// ended by a row with map 0 (ROM content).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshWaveTable {
    /// The rows; the last has map 0 and ends every search.
    pub rows: Vec<[i16; 4]>,
}

/// The ROM table (state, not a call): held by `bt_game`'s loader.
pub trait MeshWaveTableQuery {
    /// `D_80123580`.
    fn mesh_wave_table(&self) -> &MeshWaveTable;
}

/// F203 \[fixed C7\]. `func_800EC898`: the wave's init hook: the row of the
/// current map and mesh (the table's end row if none), the rates, the bounds and
/// the axes; nothing more when `second_period` is 0 beyond clearing the third
/// axis.
///
/// # Panics
///
/// For a table without its end row, where the original's search leaves the
/// table.
#[doc(alias = "func_800EC898")]
pub fn init_map_mesh_wave<W: ManagerWorld + ModelRenderWorld + MeshWaveTableQuery>(
    world: &mut W,
    wave: &mut MapMeshWave,
    argument: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let map = i32::from(world.current_map().0);
    let row = world
        .mesh_wave_table()
        .rows
        .iter()
        .find(|row| {
            row[0] == 0 || (map == i32::from(row[0]) && i32::from(mesh) == i32::from(row[1]))
        })
        .copied()
        .expect("the mesh wave table has no end row: the original's search leaves the table");
    wave.rate = 2048.0 / f32::from(row[2]);
    wave.amplitude = (i32::from(row[3]) << 6) as f32;
    wave.bounds = world.mesh_group_bounds(groups, mesh);
    let masked = argument / 10;
    wave.axes[0] = u8::from(masked & 1 == 0);
    wave.axes[1] = u8::from(masked & 2 == 0);
    wave.axes[2] = u8::from(masked & 4 == 0);
    let period = wave.second_period;
    if period == 0 {
        wave.axes[2] = 0;
        return;
    }
    wave.second_rate = 50.0 / f32::from(period);
}

/// F204 \[fixed\]. `func_800EC890`: the wave's release hook, empty.
#[doc(alias = "func_800EC890")]
pub fn release_map_mesh_wave(_wave: &mut MapMeshWave) {}

/// F204 \[fixed\]. `func_800EC9E0`: the wave's update hook, empty.
#[doc(alias = "func_800EC9E0")]
pub fn update_map_mesh_wave(_wave: &mut MapMeshWave, _groups: MeshGroupsRef, _mesh: i16) {}

// =============================================================== the actors' mesh effects (1EDED00)

/// F171 \[fixed 4b, committed\]. `func_80105C20`: a new, empty pool of instances.
#[doc(alias = "func_80105C20")]
pub fn init_mesh_fx<W: MeshFxState>(world: &mut W) {
    world.mesh_fx_mut().instances = Some(FreeListPool::new(0));
}

/// F172 \[fixed 4b, committed\]. `func_80105C48`: frees every live instance in
/// slot order (H4), then the pool.
///
/// # Panics
///
/// Without a pool (the original reads it through a null pointer).
#[doc(alias = "func_80105C48")]
pub fn free_mesh_fx<W: MeshFxState + ModelRenderWorld>(world: &mut W) {
    let capacity = i32::from(world.mesh_fx().pool().capacity());
    for slot in 1..capacity {
        if world.mesh_fx().pool().is_element_alive(slot) {
            let id = MeshFxId::from_raw(slot as u16).expect("slot 0 is the head");
            free_instance(world, id);
        }
    }
    let pool = world
        .mesh_fx_mut()
        .instances
        .take()
        .expect("checked by `pool`");
    pool.free();
}

/// F173 \[fixed 4b\]. `func_80105DFC`: for an actor without an instance, one for
/// its model's mesh groups (none, and the id 0, without groups), then one effect
/// per mesh id that lies in a kind's range ([`MeshEffectKind::of_mesh_id`]), in
/// the list's order. An actor with an instance is left alone.
///
/// # Panics
///
/// Without a pool.
pub fn acquire_mesh_fx<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    if world.actor_mesh_fx(actor).is_some() {
        return;
    }
    let (slot, _) = world.mesh_fx_mut().pool_mut().take_slot();
    let id = MeshFxId::from_raw(slot as u16).expect("slot 0 is the head");
    world.set_actor_mesh_fx(actor, Some(id));
    let asset = world.marker_model_asset(world.actor_marker(actor));
    let groups = world.new_mesh_groups(asset);
    let Some(groups) = groups else {
        world.mesh_fx_mut().pool_mut().erase(slot);
        world.set_actor_mesh_fx(actor, None);
        return;
    };
    let instance = world.mesh_fx_mut().pool_mut().at_mut(slot);
    instance.groups = Some(groups);
    for mesh in world.mesh_group_ids(groups) {
        if let Some((kind, range_index)) = MeshEffectKind::of_mesh_id(mesh) {
            make_effect(world, actor, mesh, kind, range_index);
        }
    }
}

/// H4 \[fixed\]. `func_801060E4`: frees the instance's vector, its mesh groups and
/// its slot.
#[doc(alias = "func_801060E4")]
fn free_instance<W: MeshFxState + ModelRenderWorld>(world: &mut W, id: MeshFxId) {
    let slot = i32::from(id.0.get());
    let instance = std::mem::take(world.mesh_fx_mut().pool_mut().at_mut(slot));
    let groups = instance
        .groups
        .expect("a live mesh effect instance holds its mesh groups");
    drop(instance.effects);
    world.free_mesh_groups(groups);
    world.mesh_fx_mut().pool_mut().erase(slot);
}

/// F174 \[fixed 4b; C1\]. `func_80106138`: every effect's release hook in order,
/// then the instance is freed (H4) and the actor's id is cleared.
///
/// # Panics
///
/// For an actor without an instance or with a freed one ([`MeshFx::instance`]).
#[doc(alias = "func_80106138")]
pub fn release_mesh_fx<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    let id = world.actor_mesh_fx(actor);
    let count = world.mesh_fx().instance(id).effects.len();
    let instance = id.expect("checked by `instance`");
    for index in 0..count {
        let slot = MeshEffectSlot { instance, index };
        let kind = world.mesh_fx_mut().effect_mut(slot).data.kind();
        match kind.leaf() {
            Some(leaf) => world.release_mesh_effect(leaf, slot),
            None => with_controller(world, slot, |world, controller| {
                world.release_controller(controller);
            }),
        }
    }
    free_instance(world, instance);
    world.set_actor_mesh_fx(actor, None);
}

/// F175 \[fixed 4b, committed; C2\]. `func_801061D8`: with the model in the
/// cache: its use ended, the mesh groups bound to the actor's vertex buffers
/// (the second one with two buffers) and, when the actor was drawn and is not
/// blocked, the running instance set and each effect's update hook run; without
/// the model and with the actor's resources acquired: the resources released.
///
/// # Panics
///
/// For an actor without an instance or with a freed one ([`MeshFx::instance`]),
/// before the model test as in the original.
#[doc(alias = "func_801061D8")]
pub fn update_mesh_fx<W>(world: &mut W, actor: ActorIndex)
where
    W: MeshFxWorld
        + MeshFxState
        + MeshFxActorQuery
        + FrameworkWorld
        + ModelWorld
        + ModelRenderWorld,
{
    let id = world.actor_mesh_fx(actor);
    let groups = world
        .mesh_fx()
        .instance(id)
        .groups
        .expect("a live mesh effect instance holds its mesh groups");
    let marker = world.actor_marker(actor);
    let Some(model) = world.cached_model_of(marker) else {
        if world.actor_resources_acquired(actor) {
            world.release_resources(actor);
        }
        return;
    };
    let asset = world.marker_model_asset(marker);
    world.end_asset_use(asset);
    let vertices = world.vertices_for(actor, Some(model));
    world.set_mesh_group_vertices(groups, vertices);
    if world.actor_has_two_buffers(actor) {
        let other = world.other_vertices_for(actor, Some(model));
        world.set_mesh_group_other_vertices(groups, other);
    }
    if !world.actor_drawn(actor) || world.actor_blocked(actor) {
        return;
    }
    let instance = id.expect("checked by `instance`");
    world.mesh_fx_mut().running = Some(instance);
    let count = world.mesh_fx().instance(id).effects.len();
    for index in 0..count {
        let slot = MeshEffectSlot { instance, index };
        let effect = world.mesh_fx_mut().effect_mut(slot);
        let (kind, groups, mesh) = (effect.data.kind(), effect.groups, effect.id);
        match kind.leaf() {
            Some(leaf) => world.update_mesh_effect(leaf, slot, groups, mesh),
            None => with_controller(world, slot, |world, controller| {
                world.update_controller(controller, groups, mesh);
            }),
        }
    }
}

/// H5 \[fixed C1\]. `func_80106320`: appends an effect of a kind to the actor's
/// instance, notes the actor's marker as the one being made for, and runs the
/// kind's init hook; the new effect's slot. (The original declares four
/// parameters and is called with five; the fifth, the host, is the constant 4,
/// which the leaves' hooks may read.)
///
/// # Panics
///
/// For an actor without an instance ([`MeshFx::instance`]).
#[doc(alias = "func_80106320")]
fn make_effect<W: MeshFxWorld + MeshFxState + MeshFxActorQuery + ModelRenderWorld>(
    world: &mut W,
    actor: ActorIndex,
    id: i16,
    kind: MeshEffectKind,
    range_index: i32,
) -> MeshEffectSlot {
    let instance_id = world.actor_mesh_fx(actor);
    let instance = world.mesh_fx_mut().instance_mut(instance_id);
    let groups = instance
        .groups
        .expect("a live mesh effect instance holds its mesh groups");
    instance.effects.push(MeshEffect {
        groups,
        id,
        data: MeshEffectData::new(kind),
    });
    let slot = MeshEffectSlot {
        instance: instance_id.expect("checked by `instance_mut`"),
        index: instance.effects.len() - 1,
    };
    let marker = world.actor_marker(actor);
    world.mesh_fx_mut().making_for = Some(marker);
    match kind.leaf() {
        Some(leaf) => {
            world.init_mesh_effect(leaf, slot, range_index, groups, id, ACTOR_HOST);
        }
        None => with_controller(world, slot, |world, controller| {
            world.init_controller(controller, range_index, groups, id);
        }),
    }
    slot
}

/// Runs a hook on the controller of an entry: the controller is taken out of
/// its entry for the call and put back (no hook reads its own entry through
/// the state).
///
/// # Panics
///
/// For a slot that does not hold a controller.
fn with_controller<W: MeshFxState>(
    world: &mut W,
    slot: MeshEffectSlot,
    hook: impl FnOnce(&mut W, &mut ControllerEffect),
) {
    let MeshEffectData::Controller(controller) = &mut world.mesh_fx_mut().effect_mut(slot).data
    else {
        panic!("a controller hook for an entry of another kind");
    };
    let mut taken = std::mem::take(controller);
    hook(world, &mut taken);
    if let MeshEffectData::Controller(controller) = &mut world.mesh_fx_mut().effect_mut(slot).data {
        *controller = taken;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(raw: u16) -> Option<MeshFxId> {
        MeshFxId::from_raw(raw)
    }

    /// A pool of four slots: slot 1 holds two effects (a controller of mesh
    /// 400 and a flash of mesh 900), slot 2 holds none, slot 3 is free.
    fn fx() -> MeshFx {
        let effect = |kind, mesh| MeshEffect {
            groups: MeshGroupsRef(7),
            id: mesh,
            data: MeshEffectData::new(kind),
        };
        let mut pool = FreeListPool::<MeshFxInstance>::new(3);
        let (_, first) = pool.take_slot();
        *first = MeshFxInstance {
            groups: Some(MeshGroupsRef(7)),
            effects: vec![
                effect(MeshEffectKind::Controller, 400),
                effect(MeshEffectKind::FlashA, 900),
                effect(MeshEffectKind::Controller, 400),
            ],
        };
        let (_, second) = pool.take_slot();
        second.groups = Some(MeshGroupsRef(8));
        MeshFx {
            instances: Some(pool),
            ..MeshFx::default()
        }
    }

    #[test]
    fn the_kinds_come_from_the_ranges_of_the_mesh_ids() {
        use MeshEffectKind::*;
        let kind = |id| MeshEffectKind::of_mesh_id(id);
        assert_eq!(kind(0x64), None);
        assert_eq!(kind(0x65), Some((Scroll, 1)));
        assert_eq!(kind(0xC7), Some((Scroll, 0x63)));
        assert_eq!(kind(0xC8), Some((Light, 0)));
        assert_eq!(kind(0x12B), Some((Light, 0x63)));
        assert_eq!(kind(0x12C), Some((Water, 0)));
        assert_eq!(kind(0x190), Some((Controller, 0)));
        assert_eq!(kind(0x1F3), Some((Controller, 0x63)));
        assert_eq!(kind(0x1F4), Some((Glow, 0)));
        assert_eq!(kind(0x258), Some((Controller, 0)));
        assert_eq!(kind(0x2BC), Some((Wave, 0)));
        assert_eq!(kind(0x320), Some((GlowA, 0)));
        assert_eq!(kind(0x384), Some((FlashA, 0)));
        assert_eq!(kind(0x3E7), Some((FlashA, 0x63)));
        assert_eq!(kind(0x3E8), None);
        assert_eq!(kind(0x4AF), None);
        assert_eq!(kind(0x4B0), Some((Wibble, 0)));
        assert_eq!(kind(0x6A3), Some((Wibble, 0x1F3)));
        assert_eq!(kind(0x6A4), Some((Bounce, 0)));
        assert_eq!(kind(0x707), Some((Bounce, 0x63)));
        assert_eq!(kind(0x708), None);
        assert_eq!(kind(0x76B), None);
        assert_eq!(kind(0x76C), Some((Flame, 0)));
        assert_eq!(kind(0x7CF), Some((Flame, 0x63)));
        assert_eq!(kind(0x7D0), None);
        assert_eq!(kind(-1), None);
    }

    #[test]
    fn every_kind_has_data_of_its_own_kind() {
        use MeshEffectKind::*;
        for kind in [
            Light, Scroll, Controller, Water, Glow, Wave, GlowA, FlashA, Wibble, Flame, Bounce,
        ] {
            assert_eq!(MeshEffectData::new(kind).kind(), kind);
            assert_eq!(kind.leaf().is_none(), kind == Controller);
        }
    }

    #[test]
    fn the_first_controller_with_the_mesh_id_is_found() {
        let fx = fx();
        let found = fx.find_controller(id(1), 400).expect("a controller");
        assert_eq!(found.index, 0);
        assert_eq!(
            fx.find_controller(id(1), 900),
            None,
            "a flash is no controller"
        );
        assert_eq!(fx.find_controller(id(1), 0x7FFF), None);
        assert_eq!(fx.find_controller(id(2), 400), None);
    }

    #[test]
    fn the_running_instance_gives_its_first_flash() {
        let mut fx = fx();
        fx.running = id(1);
        let found = fx.running_flash_effect(900).expect("a flash");
        assert_eq!((found.instance, found.index), (id(1).unwrap(), 1));
        assert_eq!(fx.running_flash_effect(400), None);
    }

    #[test]
    fn an_actor_without_effects_has_no_mesh_groups() {
        let fx = fx();
        assert_eq!(fx.groups_of(None), None);
        assert_eq!(fx.groups_of(id(2)), Some(MeshGroupsRef(8)));
    }

    #[test]
    fn rebinding_rewrites_every_effect_only_for_other_groups() {
        let mut fx = fx();
        fx.rebind(id(1), MeshGroupsRef(7));
        assert!(fx.instance(id(1)).effects.iter().all(|e| e.groups.0 == 7));
        fx.rebind(id(1), MeshGroupsRef(9));
        assert_eq!(fx.instance(id(1)).groups, Some(MeshGroupsRef(9)));
        assert!(fx.instance(id(1)).effects.iter().all(|e| e.groups.0 == 9));
    }

    #[test]
    #[should_panic(expected = "an actor without one: the original reads the pool's head slot")]
    fn the_instance_of_an_actor_without_one_panics() {
        let _ = fx().instance(None);
    }

    #[test]
    #[should_panic(expected = "a freed slot: the original reads stale bytes")]
    fn the_instance_of_a_freed_slot_panics() {
        let _ = fx().instance(id(3));
    }

    #[test]
    #[should_panic(expected = "a freed slot: the original reads stale bytes")]
    fn the_instance_of_a_freed_slot_cannot_be_changed_either() {
        let _ = fx().instance_mut(id(3));
    }

    #[test]
    #[should_panic(expected = "an actor without one: the original reads the pool's head slot")]
    fn the_instance_of_an_actor_without_one_cannot_be_changed_either() {
        let _ = fx().instance_mut(None);
    }

    #[test]
    #[should_panic(expected = "no mesh effect ran yet")]
    fn the_flash_search_before_any_loop_panics() {
        let _ = fx().running_flash_effect(900);
    }

    #[test]
    #[should_panic(expected = "without a pool")]
    fn a_pool_that_was_never_made_panics() {
        let _ = MeshFx::default().instance(id(1));
    }

    #[test]
    fn a_translation_stores_its_ends_and_a_zero_duration_becomes_a_tiny_one() {
        let mut effect = ControllerEffect::default();
        let (start, end) = (
            Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Vec3 {
                x: 4.0,
                y: 5.0,
                z: 6.0,
            },
        );
        effect.current = 9;
        effect.start_translation(Easing::Quartic, &start, &end, 0.0, 0x1_2345);
        assert_eq!(effect.mode, ControllerMode::TranslateQuartic);
        assert_eq!((effect.start, effect.end), (start, end));
        assert_eq!(
            (effect.current(), effect.target, effect.time),
            (0, 0x2345, 0.0)
        );
        assert_eq!(effect.duration, 1e-5);
        effect.start_translation(Easing::Linear, &start, &end, -1.0, -1);
        assert_eq!(effect.mode, ControllerMode::TranslateLinear);
        assert_eq!((effect.duration, effect.target), (-1.0, -1));
    }

    #[test]
    fn the_bounds_include_the_low_edge_and_exclude_the_high_one() {
        let effect = ControllerEffect {
            bounds: MeshBounds {
                low: [-10, 0, 20],
                high: [10, 99, 40],
            },
            ..ControllerEffect::default()
        };
        let at = |x, z| effect.contains_xz(&Vec3 { x, y: 1000.0, z });
        assert!(at(-10.0, 20.0));
        assert!(at(9.5, 39.5));
        assert!(!at(10.0, 30.0));
        assert!(!at(0.0, 40.0));
        assert!(!at(-10.5, 30.0));
        assert!(!at(0.0, 19.5));
    }

    /// A controller whose every field has a value of its own, to tell the
    /// views' fields apart.
    fn marked() -> ControllerEffect {
        ControllerEffect {
            from: 1.0,
            to: 2.0,
            bounds: MeshBounds {
                low: [-3, -4, -5],
                high: [6, 7, 8],
            },
            start: Vec3::new(10.0, 11.0, 12.0),
            end: Vec3::new(13.0, 14.0, 15.0),
            time: 16.0,
            duration: 17.0,
            fade_from: [20.0, 21.0, 22.0, 23.0],
            fade_to: [24.0, 25.0, 26.0, 27.0],
            fade_time: 28.0,
            fade_duration: 29.0,
            color_from: [30.0, 31.0, 32.0, 33.0],
            color_to: [34.0, 35.0, 36.0, 37.0],
            color_time: 38.0,
            color_duration: 39.0,
            ..ControllerEffect::default()
        }
    }

    #[test]
    fn the_views_hold_the_fields_the_kernels_read() {
        let c = marked();
        assert_eq!(
            c.fade_blend(),
            ColorBlend {
                from: [20.0, 21.0, 22.0, 23.0],
                to: [24.0, 25.0, 26.0, 27.0],
                time: 28.0,
                duration: 29.0
            }
        );
        assert_eq!(
            c.color_blend(),
            ColorBlend {
                from: [30.0, 31.0, 32.0, 33.0],
                to: [34.0, 35.0, 36.0, 37.0],
                time: 38.0,
                duration: 39.0
            }
        );
        assert_eq!(
            c.translation(),
            Translation {
                start: Vec3::new(10.0, 11.0, 12.0),
                end: Vec3::new(13.0, 14.0, 15.0),
                time: 16.0,
                duration: 17.0
            }
        );
        assert_eq!(
            c.offset(),
            Offset {
                from: 1.0,
                to: 2.0,
                time: 16.0,
                duration: 17.0
            }
        );
        assert_eq!(
            c.rotation(),
            Rotation {
                from: 1.0,
                to: 2.0,
                min: [-3, -4, -5],
                max: [6, 7, 8],
                time: 16.0,
                duration: 17.0
            }
        );
    }

    #[test]
    fn an_offset_stores_its_ends_and_the_mode_and_a_zero_duration_becomes_a_tiny_one() {
        for mode in [
            ControllerMode::OffsetY,
            ControllerMode::OffsetZ,
            ControllerMode::Rotate,
        ] {
            let mut effect = marked();
            effect.current = 9;
            effect.start_offset(mode, -1.5, 2.5, 0.0, 0x1_0007);
            assert_eq!(effect.mode, mode);
            assert_eq!((effect.from, effect.to), (-1.5, 2.5));
            assert_eq!((effect.time, effect.duration), (0.0, 1e-5));
            assert_eq!((effect.current, effect.target), (0, 7));
            // The translation's ends and the blends are not touched.
            assert_eq!(effect.start, marked().start);
            assert_eq!(effect.fade_blend(), marked().fade_blend());
            effect.start_offset(mode, 0.0, 1.0, -3.0, -1);
            assert_eq!((effect.duration, effect.target), (-3.0, -1));
        }
    }

    #[test]
    #[should_panic(expected = "is neither an offset nor a rotation")]
    fn an_offset_cannot_be_started_in_another_mode() {
        ControllerEffect::default().start_offset(ControllerMode::Alpha, 0.0, 1.0, 1.0, 0);
    }

    #[test]
    fn a_held_offset_has_both_ends_at_the_amount_and_the_target_1() {
        let mut effect = marked();
        effect.hold_offset(Axis::Y, 4.5);
        assert_eq!(effect.mode, ControllerMode::OffsetY);
        assert_eq!((effect.from, effect.to), (4.5, 4.5));
        assert_eq!(
            (effect.duration, effect.target, effect.current),
            (1e-5, 1, 0)
        );
        effect.hold_offset(Axis::Z, -4.5);
        assert_eq!(effect.mode, ControllerMode::OffsetZ);
        assert_eq!((effect.from, effect.to), (-4.5, -4.5));
    }

    #[test]
    fn a_fade_starts_at_time_0_with_a_duration_above_0_and_no_pending_step() {
        let mut effect = marked();
        effect.pending = 2;
        effect.mode = ControllerMode::OffsetY;
        let (from, to) = ([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]);
        effect.start_fade(&from, &to, 2.5, false);
        assert_eq!((effect.fade_from, effect.fade_to), (from, to));
        assert_eq!((effect.fade_time, effect.fade_duration), (0.0, 2.5));
        assert_eq!(effect.pending, 0);
        assert_eq!(effect.mode, ControllerMode::OffsetY, "the mode stays");
        assert_eq!(effect.color_blend(), marked().color_blend());
        for duration in [0.0, -1.0, f32::NAN] {
            effect.start_fade(&from, &to, duration, true);
            assert_eq!(effect.fade_duration, 0.001);
            assert_eq!(effect.mode, ControllerMode::ScaleColors);
        }
    }

    #[test]
    fn a_colour_converts_its_integers_and_keeps_the_mode() {
        let mut effect = marked();
        effect.pending = 1;
        effect.mode = ControllerMode::Rotate;
        effect.start_color(&[0, 255, -1, 16_777_217], &[1, 2, 3, i32::MAX], 0.5);
        assert_eq!(effect.color_from, [0.0, 255.0, -1.0, 16_777_216.0]);
        assert_eq!(effect.color_to, [1.0, 2.0, 3.0, 2_147_483_648.0]);
        assert_eq!((effect.color_time, effect.color_duration), (0.0, 0.5));
        assert_eq!(effect.pending, 0);
        assert_eq!(effect.mode, ControllerMode::Rotate);
        assert_eq!(effect.fade_blend(), marked().fade_blend());
        effect.start_color(&[0; 4], &[0; 4], 0.0);
        assert_eq!(effect.color_duration, 0.001);
    }

    #[test]
    fn an_alpha_sets_only_the_alpha_channel_and_mode_5() {
        let mut effect = marked();
        effect.pending = 2;
        effect.start_alpha(10, 200, 3.0);
        assert_eq!(effect.mode, ControllerMode::Alpha);
        assert_eq!(effect.color_from, [0.0, 0.0, 0.0, 10.0]);
        assert_eq!(effect.color_to, [0.0, 0.0, 0.0, 200.0]);
        assert_eq!((effect.color_time, effect.color_duration), (0.0, 3.0));
        assert_eq!(effect.pending, 0);
        effect.start_alpha(-1, 1, -2.0);
        assert_eq!(effect.color_duration, 0.001);
    }

    #[test]
    fn the_setters_store_into_their_own_fields() {
        let mut effect = marked();
        effect.set_callback(None);
        effect.set_stored_callback(None);
        assert_eq!((effect.callback, effect.stored_callback), (None, None));
        effect.set_current(0x1_2345);
        assert_eq!(effect.current(), 0x2345);
        effect.set_current(-1);
        assert_eq!(effect.current(), -1);
        assert_eq!(effect.target, 0, "only current is set");
    }

    #[test]
    fn a_blend_stops_at_its_duration_and_counts_down_two_more_frames() {
        let (mut time, mut duration, mut pending) = (0.0, 1.0, 0);
        advance_blend(&mut time, duration, &mut pending, 0.25);
        assert_eq!((time, pending), (0.25, 0));
        settle_blend(&mut duration, &mut pending);
        assert_eq!((duration, pending), (1.0, 0));
        // Reaching the end: the time stops there and the counter starts.
        advance_blend(&mut time, duration, &mut pending, 5.0);
        assert_eq!((time, pending), (1.0, 2));
        settle_blend(&mut duration, &mut pending);
        assert_eq!((duration, pending), (1.0, 1));
        // The next frame the counter, already running, is not restarted.
        advance_blend(&mut time, duration, &mut pending, 0.0);
        assert_eq!(pending, 1);
        settle_blend(&mut duration, &mut pending);
        assert_eq!((duration, pending), (0.0, 0));
    }

    /// A sound world that logs its calls and hands out the source it is told.
    struct Sounds {
        next: SourceId,
        log: Vec<String>,
    }

    impl SoundWorld for Sounds {
        #[allow(unused_variables)]
        fn play_positional_sound(
            &mut self,
            sound: i32,
            pitch: f32,
            volume: i32,
            position: &bt_core::math::vec3::Vec3,
            near: f32,
            far: f32,
        ) {
            unreachable!("SoundWorld::play_positional_sound is not called by this test world")
        }
        #[allow(unused_variables)]
        fn play_sound_with_value(&mut self, sound: i32, value: f32, volume: i32) {
            unreachable!("SoundWorld::play_sound_with_value is not called by this test world")
        }
        fn run_sound_script(
            &mut self,
            _: Option<SourceId>,
            _: Option<&Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) -> Option<SourceId> {
            unreachable!("no script is run")
        }
        fn play_source(&mut self, source: Option<SourceId>) {
            self.log.push(format!("play {source:?}"));
        }
        fn finish_source(&mut self, source: SourceId) {
            self.log.push(format!("finish {}", source.0));
        }
        fn set_source_volume(&mut self, source: SourceId, volume: u32) {
            self.log.push(format!("volume {} {volume:#x}", source.0));
        }
        fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {
            self.log.push(format!("pitch {} {pitch}", source.0));
        }
        fn set_source_reverb(&mut self, _: Option<SourceId>, _: i32) {
            unreachable!("no reverb is set")
        }
        fn set_listener_mode(&mut self, _: Option<SourceId>, _: bt_audio::sfx::ListenerMode) {
            unreachable!("no listener mode is set")
        }
        fn allocate_source(&mut self) -> SourceId {
            self.log.push("allocate".to_string());
            self.next
        }
        fn set_source_sound(&mut self, source: SourceId, sound: i32) {
            self.log.push(format!("sound {} {sound}", source.0));
        }
        fn set_source_release_policy(&mut self, source: SourceId, policy: i32) {
            self.log.push(format!("policy {} {policy}", source.0));
        }
        fn source_volume(&mut self, _: SourceId) -> i16 {
            unreachable!("no volume is read")
        }
        fn source_pitch(&mut self, _: SourceId) -> f32 {
            unreachable!("no pitch is read")
        }
        fn set_reverb_settings(&mut self, _: f32, _: f32) {
            unreachable!("set_reverb_settings is not called by mesh_fx")
        }
        fn free_finished_channels(&mut self) {
            unreachable!("free_finished_channels is not called by mesh_fx")
        }
        fn free_finished_sources(&mut self) {
            unreachable!("free_finished_sources is not called by mesh_fx")
        }
        fn set_default_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::set_default_sound is not called by this test world")
        }
        fn set_default_volume(&mut self, _: i32) {
            unreachable!("SoundWorld::set_default_volume is not called by this test world")
        }
        fn set_default_pitch(&mut self, _: f32) {
            unreachable!("SoundWorld::set_default_pitch is not called by this test world")
        }
        fn play_sound_list(&mut self, _: i32) {
            unreachable!("SoundWorld::play_sound_list is not called by this test world")
        }
        fn play_sound_with_pitch_and_volume(&mut self, _: i32, _: f32, _: i32) {
            unreachable!(
                "SoundWorld::play_sound_with_pitch_and_volume is not called by this test world"
            )
        }
        fn play_packed_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::play_packed_sound is not called by this test world")
        }
        fn play_packed_positional_sound(&mut self, _: i32, _: &bt_core::math::vec3::Vec3, _: i32) {
            unreachable!(
                "SoundWorld::play_packed_positional_sound is not called by this test world"
            )
        }
        fn play_sound_script(
            &mut self,
            _: Option<&bt_core::math::vec3::Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) {
            unreachable!("SoundWorld::play_sound_script is not called by this test world")
        }
        fn play_positional_sound_muffled(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled is not called by this test world"
            )
        }
        fn play_positional_sound_muffled_underwater(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled_underwater is not called by this test world"
            )
        }
        fn set_source_position(
            &mut self,
            _: bt_audio::sfx::SourceId,
            _: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!("SoundWorld::set_source_position is not called by this test world")
        }
        fn set_source_audible_range(&mut self, _: bt_audio::sfx::SourceId, _: f32, _: f32) {
            unreachable!("SoundWorld::set_source_audible_range is not called by this test world")
        }
        fn stop_source(&mut self, _: bt_audio::sfx::SourceId) {
            unreachable!("SoundWorld::stop_source is not called by this test world")
        }
    }

    fn sounds(next: u8) -> Sounds {
        Sounds {
            next: SourceId(next),
            log: Vec::new(),
        }
    }

    #[test]
    fn a_sound_allocates_its_source_once_and_plays_it_at_the_middle_pitch() {
        let mut world = sounds(7);
        let mut effect = ControllerEffect::default();
        start_sound(&mut world, &mut effect, 1234, 0.5, 1.5);
        assert_eq!(effect.sound, Some(SourceId(7)));
        assert_eq!((effect.pitch_min, effect.pitch_max), (0.5, 1.5));
        assert_eq!(
            world.log,
            [
                "allocate",
                "sound 7 1234",
                "policy 7 3",
                "pitch 7 1",
                "volume 7 0x7d00",
                "play Some(SourceId(7))"
            ]
        );
        // The source is kept: a second start does not allocate again.
        world.log.clear();
        world.next = SourceId(9);
        start_sound(&mut world, &mut effect, 5, 0.0, 2.0);
        assert_eq!(effect.sound, Some(SourceId(7)));
        assert_eq!(world.log[0], "sound 7 5");
        assert_eq!(world.log.len(), 5);
    }

    #[test]
    fn a_full_pool_of_sources_leaves_the_controller_without_one() {
        let mut world = sounds(0);
        let mut effect = ControllerEffect::default();
        start_sound(&mut world, &mut effect, 1, 0.0, 0.0);
        assert_eq!(effect.sound, None);
        assert_eq!(world.log[1], "sound 0 1");
        assert_eq!(world.log[5], "play None");
        // Another start asks again.
        world.log.clear();
        start_sound(&mut world, &mut effect, 1, 0.0, 0.0);
        assert_eq!(world.log[0], "allocate");
    }

    #[test]
    fn the_moving_sound_is_1004_at_0_7_to_0_9_and_the_offset_follows() {
        let mut world = sounds(3);
        let mut effect = ControllerEffect::default();
        start_offset_with_sound(&mut world, &mut effect, -2.0, 6.0, 4.0, 5);
        assert_eq!(world.log[1], "sound 3 1004");
        assert_eq!((effect.pitch_min, effect.pitch_max), (0.7, 0.9));
        assert_eq!(world.log[3], format!("pitch 3 {}", (0.7f32 + 0.9) * 0.5));
        assert_eq!(effect.mode, ControllerMode::OffsetY);
        assert_eq!((effect.from, effect.to, effect.duration), (-2.0, 6.0, 4.0));
        assert_eq!(effect.target, 5);
        let mut other = ControllerEffect::default();
        let mut quiet = sounds(4);
        start_moving_sound(&mut quiet, &mut other);
        assert_eq!(other.sound, Some(SourceId(4)));
        assert_eq!(other.mode, ControllerMode::Idle);
    }

    #[test]
    fn a_release_finishes_the_source_it_has_and_keeps_it() {
        let mut world = sounds(0);
        let mut effect = ControllerEffect::default();
        release_controller(&mut world, &mut effect);
        assert!(world.log.is_empty());
        effect.sound = Some(SourceId(12));
        release_controller(&mut world, &mut effect);
        assert_eq!(world.log, ["finish 12"]);
        assert_eq!(effect.sound, Some(SourceId(12)));
    }
}
