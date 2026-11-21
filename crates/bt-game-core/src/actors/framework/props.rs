//! The props of the cube grid (`core2/1EC2FD0.c`, `gs/propctrl.c`,
//! `gs/proplookup.c`, `gs/propmarker.c`, `gs/propsDll.c`,
//! `ch/proplighter.c`): wave 4a, group 2 (`props.md`, §6). **Step K0-D
//! declares the types** (T7 of the interface plan); the pool functions, the
//! lookups and the loader are the unit's.
//!
//! A cube of the grid (`world::spatial`, 4b) holds two ranges: of the node
//! props the map's set-up placed (0x14 bytes each, [`NodeProp`]) and of the
//! cube props (0xC bytes each: an actor, a model or a sprite,
//! [`CubeProp`]). The prop arrays are the framework's ([`CubeProps`], a
//! field of `Framework`); the ranges are the grid's ([`PropRange`]). A marker
//! holds its prop by [`CubePropRef`], the index in the array (Q-F12 of the
//! stage F record, completed here).
//!
//! - [`node`]: the node prop and the views of its packed words;
//! - [`cube_prop`]: the cube prop, its flags and its reference;
//! - [`storage`]: the arrays;
//! - [`tables`]: the overlays' tables (ROM content);
//! - [`loader`]: the map loader's functions.
//!
//! **The rest, part A (`props_core_a`) adds** the world objects' reset,
//! forget, set-up, tear-down and update ([`reset_world_objects`],
//! [`forget_carried_players`], [`init_world_objects`],
//! [`free_world_objects`], [`update_world_objects`]: the first half of
//! `core2/1EC2FD0.c`), the arrays' functions of [`storage`] and the codec
//! and the views the new props need.
//!
//! - **\[E\]** `func_800EBB6C` (the reset's second call) is an empty function
//!   (mapping target `none::matching_artifact`): the port has no call for it.
//! - **\[E\]** `func_800EA370` (the forget) only calls `func_800EA3A0` (the
//!   reset's first call), and the two empty carry entry points `func_800EA390`
//!   and `func_800EA398` are `init_carry` and `free_carry` of
//!   [`PhysicsWorld`]: the physics module merges the first two into
//!   `clear_carry_slots`, and the port calls it once for either name.
//! - **Deviation from the plan (F95).** The plan gives `forget_carried_players`
//!   the signature `(framework: &mut Framework)`; step R-D declared the
//!   carry slots as `PhysicsWorld` methods, so the function takes the world.

pub mod cube_prop;
pub mod loader;
pub mod node;
pub mod storage;
pub mod tables;

use super::kit::volume::HitVolumeWorld;
use super::manager::update;
use super::resources::ResourceWorld;
use super::shadow::ShadowWorld;
use super::world::{
    ActorWorld, CameraWorld, CutsceneWorld, EngineWorld, ManagerWorld, MeshFxWorld, ParticleWorld,
    PhysicsWorld, PlayerWorld, SceneWorld, SoundWorld, SpatialWorld, TriggerWorld,
};
use bt_render::animation::ControllerTiming;

pub use cube_prop::{CubeProp, CubePropFlags, CubePropRef};
pub use node::{NodeKind, NodeLinks, NodeParameter, NodeProp, NodePropRef, NodeShape};
pub use storage::{CUBE_PROP_SIZE, CubeProps, NODE_PROP_SIZE, PROP_POOL_INITIAL, PropRange};
pub use tables::{PropModelTable, PropSpriteTable, PropTables};

/// The game's reset of the world objects (`func_800E96E0`): clears the
/// carry slots. (Its second call, `func_800EBB6C`, is empty.)
#[doc(alias = "func_800E96E0")]
pub fn reset_world_objects<W: PhysicsWorld>(world: &mut W) {
    world.clear_carry_slots();
}

/// Forgets who carries whom (`func_800E9708`, which calls `func_800EA370`):
/// clears the carry slots.
#[doc(alias = "func_800E9708")]
pub fn forget_carried_players<W: PhysicsWorld>(world: &mut W) {
    world.clear_carry_slots();
}

/// Sets the world objects up (`func_800E9728`): the carry state, the draw
/// lists, then the two prop arrays.
#[doc(alias = "func_800E9728")]
pub fn init_world_objects<W: ActorWorld + PhysicsWorld + SceneWorld>(world: &mut W) {
    world.init_carry();
    world.init_draw_lists();
    world.framework_mut().props.init();
}

/// Tears the world objects down (`func_800E9774`): the carry state, the draw
/// lists, then the two prop arrays.
#[doc(alias = "func_800E9774")]
pub fn free_world_objects<W: ActorWorld + PhysicsWorld + SceneWorld>(world: &mut W) {
    world.free_carry();
    world.free_draw_lists();
    world.framework_mut().props.free();
}

/// The world objects' update of each frame (`func_800E97C0`): unless the
/// world's state is 1, the carried players' transforms are recorded, the
/// actors are updated ([`update`], the original's
/// `func_800A5CFC`) and the carried players are moved with their carriers.
#[doc(alias = "func_800E97C0")]
pub fn update_world_objects<W>(world: &mut W)
where
    W: ManagerWorld
        + PhysicsWorld
        + ResourceWorld
        + ControllerTiming
        + SceneWorld
        + CutsceneWorld
        + CameraWorld
        + MeshFxWorld
        + PlayerWorld
        + SpatialWorld
        + TriggerWorld
        + EngineWorld
        + SoundWorld
        + HitVolumeWorld
        + ParticleWorld
        + ShadowWorld,
{
    if world.world_state().0 != 1 {
        world.record_carried_players();
        update(world);
        world.move_carried_players();
    }
}
