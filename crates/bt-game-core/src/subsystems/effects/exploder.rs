//! `subsystems::effects::exploder` (TUs `overlays/ch/exploder.c`, overlay `chexploder`, and
//! `overlays/ch/skeletonexplode.c`, overlay `chskeletonexplode`; plan `4d/l5/exploders.md`): two ways of
//! blowing a model apart.
//!
//! The **exploder** (actor 0x1FF) takes over the model of a source actor (or a model by id) as a
//! posable model instance, makes one piece per bone (from the source's animated pose or the skeleton's
//! rest pose), throws the pieces away from a centre with random speed, spin and gravity, lets them
//! bounce on the map with an impact sound and dust, poses the bones from the pieces when the renderer
//! asks (the pre-draw message), and fades out when no piece is left. The **skeleton explosion**
//! (actor 0x304, [`skeleton`]) is the lighter variant: pieces with pivots and spins, a ray cast per
//! frame, a bounce sound set, sections and a light group, a five-second fade.
//!
//! Modules: [`kind`] (the types, the descriptor and the hooks), [`pieces`] (the pieces' physics and
//! creation), [`api`] (the starts and the tuning entry points wave 5 calls), [`skeleton`].
//!
//! - **\[E\] The world is narrow.** [`ExploderBlocks`] is the typed view of the actors' data blocks,
//!   [`ExploderServices`] has one method per original callee that the oracle replaces by a stub (the
//!   random draws, the frame time, the casts, the sounds, the dust, the model instance, the pose, the
//!   messages, the spawns), [`ExploderData`] the ROM content that the overlays hold (by symbol, O14).
//!   The vector, matrix and skeleton arithmetic runs for real.
//! - **\[D\] The hooks are `pub`** so that the oracle's adapters reach them.
//! - **\[D\] The wave-5 entry points are free functions** of [`api`] and [`skeleton`], not methods of
//!   `EffectsWorld`: the coordinator's decision (2026-12-05) puts the new service methods into a
//!   narrow trait of their own, and the report names the choice per function.

pub mod api;
pub mod kind;
pub mod pieces;
pub mod skeleton;

#[cfg(test)]
mod test_world;
#[cfg(test)]
mod tests;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::BoneMatricesId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld};
use crate::subsystems::combat::freeze::chunks::BoneListRef;
use bt_assets::model::skeleton::Skeleton;
use bt_core::math::matrix::Mat4;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;
use kind::{ExploderHead, ExploderPieces, ImpactSound};
use skeleton::{SkeletonExplosion, SkeletonPieces};

/// The messages the two kinds send and answer (the codes are the original's; `0x1F` is
/// [`Message::PRE_DRAW`], `0x95` [`Message::ACTIVATED`]).
pub mod messages {
    use super::Message;

    /// The exploder's message that draws the model with the frame's list.
    pub const DRAW_NOW: Message = Message(0xAB);
    /// The question to the source for its model id (the reply above 0 is the answer).
    pub const ASK_MODEL: Message = Message(0x8D);
    /// The message that tells the source it has been exploded (the argument is the model).
    pub const EXPLODED: Message = Message(0x90);
    /// The message that tells the marker's actor a skeleton explosion happened.
    pub const SKELETON_EXPLODED: Message = Message(0xF);
}

/// A pose of an animation controller (`func_8008AEDC`'s answer, opaque to the port).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PoseRef(pub u32);

/// What the exploders ask of the actors' data blocks (`func_80100094` and `func_80100074`), typed.
pub trait ExploderBlocks {
    /// `func_80100094(actor, 0)` of an exploder: its head.
    fn exploder_head(&mut self, actor: ActorIndex) -> &mut ExploderHead;
    /// `func_80100094(actor, 1)` of an exploder: its pieces.
    fn exploder_pieces(&mut self, actor: ActorIndex) -> &mut ExploderPieces;
    /// `func_80100074(actor, 1, count * 0x3C)`: gives an exploder room for `count` zeroed pieces.
    fn resize_exploder_pieces(&mut self, actor: ActorIndex, count: usize);
    /// `func_80100094(actor, 0)` of a skeleton explosion: its pieces.
    fn skeleton_pieces(&mut self, actor: ActorIndex) -> &mut SkeletonPieces;
    /// `func_80100074(actor, 0, count << 6)`: gives a skeleton explosion room for `count` zeroed
    /// pieces.
    fn resize_skeleton_pieces(&mut self, actor: ActorIndex, count: usize);
    /// `func_80100094(actor, 1)` of a skeleton explosion: its state.
    fn skeleton_explosion(&mut self, actor: ActorIndex) -> &mut SkeletonExplosion;
}

/// The ROM content of the two overlays, by symbol (O14).
pub trait ExploderData {
    /// A row of `D_80801B28_chexploder` (12 rows of five halfwords); `None` past the table.
    fn impact_sound_row(&self, index: usize) -> Option<ImpactSound>;
}

/// What the exploders ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach).
pub trait ExploderServices {
    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_8001210C(1)`: the frame's parity.
    fn frame_parity(&mut self, divisor: i32) -> i32;
    /// `func_800DC178`: a random float between the bounds (the primary stream).
    fn random_between(&mut self, low: f32, high: f32) -> f32;
    /// `func_800BF340`: casts a sphere of `radius` along a segment against the map with the actor's
    /// collision filter; the surface's normal on a hit.
    fn sphere_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32, radius: f32) -> Option<Vec3>;
    /// `func_800BEF00`: casts a ray along a segment against the map; the hit's point (where the
    /// original moves the end point) and normal.
    fn ray_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32) -> Option<RayHit>;

    /// `func_800C4B7C`: sets the default sound.
    fn set_default_sound(&mut self, sound: i32);
    /// `func_800C4B64`: sets the default pitch.
    fn set_default_pitch(&mut self, pitch: f32);
    /// `func_800C4B70`: sets the default volume.
    fn set_default_volume(&mut self, volume: i32);
    /// `func_8010D930` with the pool 7 and the impact script `D_80801BA0_chexploder`: plays the
    /// default sound at a point; `positional` is the actor's territory bit 0.
    fn play_impact_sound(&mut self, positional: i32, position: &Vec3);
    /// `_subaddieaudioquick_entrypoint_2` with the script of a bounce sound set of the skeleton
    /// explosion (`D_80801090_chskeletonexplode` and the next five, in order, for the sets 1 to 7).
    fn play_bounce_sound(&mut self, actor: ActorIndex, position: &Vec3, set: u8);

    /// `func_800B5BE4`: the shared emitter of a slot.
    fn dust_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BABB8` with the common dust script `D_80801BB0_chexploder` (`kind` 0) or the kind's
    /// own (`D_80801BD8_chexploder`, `D_80801BE4_chexploder`, `D_80801BF0_chexploder`,
    /// `D_80801C00_chexploder` for the kinds 1 to 4): runs the script at a point.
    fn run_dust_script(&mut self, emitter: EmitterId, position: &Vec3, scale: f32, kind: u8);
    /// `func_800E1610` with the axis 0: a shake with a source at a point.
    fn start_shake_at(&mut self, amplitude: f32, decay: f32, at: &Vec3);
    /// `func_80018820`: a constant rumble of a controller channel.
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);

    /// `func_800AE020`: a new model instance.
    fn new_model_instance(&mut self) -> BoneMatricesId;
    /// `func_800ADFE0`: frees a model instance.
    fn free_model_instance(&mut self, id: BoneMatricesId);
    /// `func_800AE080`: the bone list of an instance.
    fn instance_bones(&mut self, id: BoneMatricesId) -> BoneListRef;
    /// `func_800AE124`: the bone count of an instance.
    fn instance_bone_count(&mut self, id: BoneMatricesId) -> i32;
    /// `func_800ADD80`: gives an instance its skeleton.
    fn set_instance_skeleton(&mut self, id: BoneMatricesId, skeleton: &Skeleton);
    /// `func_800ADEC4`: sets the matrix of a bone.
    fn set_bone_matrix(&mut self, list: BoneListRef, skeleton: &Skeleton, bone: i32, matrix: &Mat4);
    /// `func_800ADE50`: the matrix of a bone; `None` where there is none.
    fn bone_matrix(&mut self, list: BoneListRef, skeleton: &Skeleton, bone: i32) -> Option<Mat4>;
    /// `func_800AE630`: where a bone is; `None` where it has none (the original leaves the target).
    fn bone_position(&mut self, list: BoneListRef, skeleton: &Skeleton, bone: i32) -> Option<Vec3>;
    /// `func_800DF72C`: lets the model settings use the bone list.
    fn use_bone_list(&mut self, list: BoneListRef);
    /// `func_800DF744`: sets the shown state of a section of the model.
    fn set_section(&mut self, index: i32, shown: u8);
    /// `func_800DF758`: copies the section list (the count and the values) into the model
    /// settings.
    fn set_section_list(&mut self, count: i32, values: &[i32]);
    /// `func_800DF6BC`: sets the fade colour of a light group with an alpha.
    fn set_light_group(&mut self, group: u8, alpha: u8);
    /// `func_800B27E0`: the skeleton of a model asset.
    fn skeleton_of_model(&mut self, model: i32) -> Skeleton;
    /// `func_801039E4`: the model asset of an actor's marker.
    fn actor_model(&mut self, actor: ActorIndex) -> i32;
    /// `func_80103140`: sets the marker's model and animation assets.
    fn set_models(&mut self, actor: ActorIndex, model: u16, animation: u16);
    /// `func_800B26F0`: whether the model asset has the property the exploder tests.
    fn model_has_flag(&mut self, model: i32) -> bool;

    /// `func_80104248`: the animation controller of an actor; `None` for none.
    fn animation_of(&mut self, actor: ActorIndex) -> Option<u32>;
    /// `func_8008AEDC`: the pose of a controller.
    fn pose_of(&mut self, animation: u32) -> PoseRef;
    /// `func_8008C238`: copies a pose into an instance.
    fn copy_pose_to_instance(&mut self, id: BoneMatricesId, skeleton: &Skeleton, pose: PoseRef);
    /// `func_8008C200`: applies a pose to an instance.
    fn apply_pose_to_instance(&mut self, id: BoneMatricesId, skeleton: &Skeleton, pose: PoseRef);
    /// `func_8008C27C`: the translation points of a pose.
    fn pose_points(&mut self, pose: PoseRef) -> PoseRef;
    /// `func_800DFC20`: where a bone is in a pose's points.
    fn pose_point(&mut self, points: PoseRef, bone: i32) -> Vec3;

    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_801084B0(id, &source)`: spawns an actor at another actor; `None` where it fails.
    fn spawn_at_source(&mut self, actor_id: u16, source: ActorIndex) -> Option<ActorIndex>;
    /// `func_80108474`: spawns an actor at a point with a yaw; `None` where it fails.
    fn spawn_at_point(&mut self, actor_id: u16, position: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `func_80108944`: copies the source's lighting options to the new actor.
    fn copy_lighting_options(&mut self, to: ActorIndex, from: ActorIndex);
    /// `func_80101FDC`: starts the animation of a state number.
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `_subaddiefade_entrypoint_3`: starts the fade-out and deletion of an actor.
    fn fade_out(&mut self, actor: ActorIndex);
    /// `func_8010A800(actor, 2)`: puts the actor on a draw layer.
    fn set_draw_layer(&mut self, actor: ActorIndex, layer: i32);
    /// `func_8010A570`: makes an actor uncollidable.
    fn make_uncollidable(&mut self, actor: ActorIndex);
    /// `func_800FFAB0`: marks an actor for deletion.
    fn remove_actor(&mut self, actor: ActorIndex);
    /// `func_80103DFC`: the centre of an actor's model in the world.
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_80101074`: puts the marker of an actor into the message pointer register.
    fn set_reply_marker(&mut self, actor: ActorIndex);
    /// `func_8010108C`: sends a message to an actor; its answer.
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;
    /// `func_8010114C`: sends a message to the actor of a marker.
    fn send_message_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32);
    /// `func_80101038`: the vector register after a message.
    fn reply_vector(&mut self) -> Vec3;
    /// `func_801018A4(actor, func_80101080())`: draws the actor's model with the display list of
    /// the message in flight.
    fn draw_with_message_list(&mut self, actor: ActorIndex);
    /// `func_801015D0`: the pre-draw hook of the actor's model.
    fn pre_draw(&mut self, actor: ActorIndex);
}

/// The hit of a ray cast: the point and the surface's normal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RayHit {
    /// Where the ray hit.
    pub point: Vec3,
    /// The surface's normal.
    pub normal: Vec3,
}

/// What the exploder functions need of the world.
pub trait ExploderBounds:
    ActorWorld + DeferredWorld + ExploderBlocks + ExploderData + ExploderServices
{
}

impl<W> ExploderBounds for W where
    W: ActorWorld + DeferredWorld + ExploderBlocks + ExploderData + ExploderServices
{
}
