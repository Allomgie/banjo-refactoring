//! Shared physics, and carrying on moving platforms.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the surface attachment
//! [`SurfaceAttachment`] (T23) and the carry slot [`CarrySlot`] (T24), the state
//! [`Physics`] (S7) with the state trait [`PhysicsState`] (F7), and the service
//! trait [`PhysicsWorld`] (F26 and the methods the plans add by R-up, with
//! `update_bounce`, which the bridge of INTERFACE 14 moves here from stage F's
//! `PendingFramework`). The submodules are the files the two plans of this
//! module name in their section 6 (`g2/physics.md`: [`carry`], [`push_out`];
//! `g2/physics_steps.md`: [`steps`], [`separation`]); each declares the records
//! its plan puts there and is filled by that plan's functions.
//!
//! Original globals: `D_80132DD8` is [`Physics::carry`], `D_8012C020` is
//! [`Physics::attachments`], `D_80136F20` to `D_80136F4F` are
//! [`Physics::last_step`]. The records of 4d's leaves ([`BounceSpawner`],
//! [`KeepOut`]) are provisional.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::SurfaceAttachmentId;
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::subsystems::physics::carry::ATTACHMENTS_PER_BLOCK;
use crate::subsystems::physics::steps::{LastStep, Motion, MoveResult, MoveSteps};
use crate::world::spatial::TriangleHit;
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::Vec3;

pub mod bounce;
pub mod carry;
pub mod deflect;
pub mod push_out;
pub mod separation;
pub mod steps;
pub mod water_current;

/// A point held on a triangle of a moving mesh (T23, 0x1C bytes,
/// `core2/1EB2130.c`): the weights of the point on two edges, the point and
/// the triangle's vertices.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfaceAttachment {
    /// +0x00.
    pub weights: [f32; 2],
    /// +0x08.
    pub point: Vec3,
    /// +0x14.
    pub vertices: [i16; 3],
    /// +0x1A \[O1: every writer stores 0 or 1 and the one reader tests it\].
    pub active: bool,
}

/// Who carries a player (T24, 0x14 bytes of `D_80132DD8`, one per player
/// slot): where the player touched the carrier, the carrier's marker and the
/// triangle of its model the player touched (the third word is the hit the
/// query returned: O14).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarrySlot {
    /// +0x00: where the player touched the carrier.
    pub contact: Vec3,
    /// +0x0C.
    pub carrier: Option<MarkerId>,
    /// +0x10: the triangle of the carrier's model the player touched.
    pub triangle: Option<TriangleHit>,
}

/// The provisional record of 4d L9 `bounce`: what the bounce spawner keeps
/// (`bounce.md`, T21). **Provisional declaration of wave 4b's step K0-D**
/// (R-field, P4-05): the owner is 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceSpawner {}

/// The provisional record of 4d L9 `deflect`: the keep-out volumes
/// (`deflect.md`, T30). **Provisional declaration of wave 4b's step K0-D**
/// (R-field, P4-05): the owner is 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeepOut {}

/// S7. The state of `subsystems::physics`: the carry slots, the surface
/// attachments and the move steps' state, with the two leaf records of 4d's
/// L9.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Physics {
    /// `D_80132DD8` (T1): one per player slot.
    pub carry: [CarrySlot; 8],
    /// `D_8012C020` (T2): blocks of four attachments; the id is 4a's
    /// `SurfaceAttachmentId`.
    pub attachments: Option<FreeListPool<[SurfaceAttachment; ATTACHMENTS_PER_BLOCK]>>,
    /// `D_80136F20` to `D_80136F4F` (`g2/physics_steps.md` T1).
    pub last_step: LastStep,
    /// L9 `bounce`'s state (its T21; `g2/physics.md` T6).
    pub bounce: BounceSpawner,
    /// L9 `deflect`'s state (its T30; `g2/physics.md` T6).
    pub deflect: KeepOut,
}

/// F7. The state trait.
#[allow(clippy::too_many_arguments)]
pub trait PhysicsState {
    /// The state of `subsystems::physics`, to read.
    fn physics(&self) -> &Physics;
    /// The state of `subsystems::physics`, to change.
    fn physics_mut(&mut self) -> &mut Physics;
}

/// Up-calls into `subsystems::physics` and its leaf `bounce` (4b's F26 with
/// the methods the plans add by R-up). The first six methods are 4a's
/// committed ones, the next five are F26's carry slots and the circle push;
/// `update_bounce` is the bridge's method (INTERFACE 14: it was
/// `PendingFramework::update_bounce`); the rest are the additions of
/// `g2/physics.md` and `g2/physics_steps.md`. **State, not a call:**
/// `last_wall_normal` and `last_step_end`. 4d's L9 adds the bounce's other
/// calls (`set_bounce_yaw`, `start_bounce`, ...) by R-up.
#[allow(clippy::too_many_arguments)]
pub trait PhysicsWorld {
    /// Makes a surface attachment (`func_800D88F8`).
    fn acquire_surface_attachment(&mut self) -> Option<SurfaceAttachmentId>;
    /// Releases a surface attachment (`func_800D8954`).
    fn release_surface_attachment(&mut self, attachment: SurfaceAttachmentId);
    /// Sets the bounce's spawn angle (`_chbounce_entrypoint_2`; P2-09).
    fn set_bounce_angle(&mut self, angle: f32);
    /// Whether the bounce is flying and younger than 1.2 seconds
    /// (`_chbounce_entrypoint_10`).
    fn bounce_is_fresh(&mut self) -> bool;
    /// Spawns an actor through the bounce (`_chbounce_entrypoint_6`).
    fn spawn_with_bounce(&mut self, actor_id: ActorId, position: &Vec3);
    /// Slides a point that entered a circle back out along its move
    /// (`func_8010BFA4`). Step R-D, `g3/navigation.md`.
    fn slide_out_of_circle(
        &mut self,
        position: &mut Vec3,
        previous: &Vec3,
        centre: &Vec3,
        radius: f32,
    ) -> bool;
    /// Makes the carry state, which is empty (`func_800EA390`: the original
    /// calls an empty function, so the log has it; 4b's `init_carry`, row
    /// 20). Step R-D, `g2/props.md` C60.
    fn init_carry(&mut self);
    /// Frees the carry state, which is empty (`func_800EA398`; 4b's
    /// `free_carry`, row 20). Step R-D, `g2/props.md`.
    fn free_carry(&mut self);
    /// Clears the eight carry slots (`func_800EA370`, which only calls
    /// `func_800EA3A0`: 4b merges the two into `clear_carry_slots`, the
    /// props' reset and forget `g2/props.md` C60 and C61 call it). Step R-D.
    fn clear_carry_slots(&mut self);
    /// Records, for each carry slot with a carrier, the player's transform
    /// relative to the carrier (`func_800EA45C`). Step R-D, `g2/props.md`
    /// C63.
    fn record_carried_players(&mut self);
    /// Moves the carried players with their carriers (`func_800EA51C`). Step
    /// R-D, `g2/props.md` C63.
    fn move_carried_players(&mut self);
    /// `_chbounce_entrypoint_8` (4b F26; the bridge of INTERFACE 14): moves here from stage F's `PendingFramework`, which goes. The function itself is 4d L9's (`bounce`).
    fn update_bounce(&mut self, actor: ActorIndex);
    /// `func_800EA400` (R-up, `g2/physics.md` F13): records where a player touched a carrier: the contact, the carrier and the triangle.
    fn carry_contact(
        &mut self,
        player: PlayerSlot,
        carrier: MarkerId,
        contact: &Vec3,
        triangle: Option<TriangleHit>,
    );
    /// `func_8010AA54` (R-up, `g2/physics_steps.md` F2): the normal of the last wall hit of a move step: state, not a call.
    fn last_wall_normal(&self) -> Vec3;
    /// `func_8010AA78` (R-up, `g2/physics_steps.md` F3): where the last wall test of a move step ended: state, not a call.
    fn last_step_end(&self) -> Vec3;
    /// `func_8010B990` (R-up, 5b-1's name; `g2/physics_steps.md` F19): the steps of the word in row order; `MoveResult::NONE` when a step deleted the actor.
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_8010BA80` (R-up; F20): `move_actor`, the position put back if the result has any of `undo_on`.
    fn move_actor_or_stay(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        undo_on: MoveResult,
    ) -> MoveResult;
    /// `func_8010BAEC` (R-up; F21): `move_actor`, the position put back unless the result has all of `keep_on`.
    fn move_actor_keep_if_all(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        keep_on: MoveResult,
    ) -> MoveResult;
    /// `func_8010BF4C` \[D\] (R-up; F25): the speed set, a turn towards `target` by at most `max_turn`, then `move_actor`.
    fn turn_and_move(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        target: &Vec3,
        speed: f32,
        max_turn: i32,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_8010C3A8` \[D\] (R-up; F29): `move_actor` with the speed scaled for the move.
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_chbounce_entrypoint_0`. Resets the bounce's three spawn values.
    fn init_bounce(&mut self);
    /// `_chbounce_entrypoint_1`. Empty: the bounce's free.
    fn free_bounce(&mut self);
    /// `_sudeflect_entrypoint_1`. Pushes what a mask selects (players, actors, props) out of a cylinder; the mask of what was hit.
    fn keep_out_of_cylinder(
        &mut self,
        centre: &bt_core::math::vec3::Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: u32,
    ) -> u32;
}
