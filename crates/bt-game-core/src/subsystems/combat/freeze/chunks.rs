//! `subsystems::combat::freeze::chunks` (TU `overlays/ch/newfreezy.c`, the chunk ice, actor 0x2FF):
//! the kind, its hooks and its types. The set-up from the frozen actor's skeleton is
//! [`chunks_build`](super::chunks_build).
//!
//! **What the chunk ice is.** The frozen actor answers [`Message::ICE_CHUNKS`] with a list of rows
//! (a bone, a scale factor, one of three ice models, a parent bone or a placement code) and their
//! count; an actor that answers nothing gets the ice block instead. The ice takes the frozen
//! actor's current pose (turning two joints by its look angles when it answers
//! [`Message::LOOK_ANGLES`]), makes one [`IcePiece`] per bone, measures each bone's size and
//! position from the bone matrices, picks the bone nearest the hit point as the seed and spreads a
//! growth front along the skeleton from it; the pieces the rows name grow in when the front
//! reaches them. Every frame it deflects what comes near and sparkles on one piece; when the thaw
//! time is over, the frozen actor is released or a shot passes the hit on, the pieces fly off with
//! random speed and spin, bounce on the map and settle; five seconds later, or when no piece is
//! left in play, it fades out and is deleted.
//!
//! **Provenance.**
//!
//! | Original | Item |
//! |---|---|
//! | `chnewfreezy_entrypoint_1`, `D_80801978_chnewfreezy` | [`chunks_entry`], [`chunks_info`] |
//! | `func_80800000_chnewfreezy` | the descriptor's first update is [`start_thaw_timer`] (the original's wrapper hands its register on to `sufreezy_entrypoint_1`) |
//! | `func_80800020_chnewfreezy` | [`chunks_on_remove`] |
//! | `func_808000AC_chnewfreezy` | [`release_and_seal`] |
//! | `func_808000D4_chnewfreezy` | [`shatter_pieces`] |
//! | `func_808002C0_chnewfreezy` | [`chunks_update`] (with [`sparkle_piece`], [`grow_piece`], [`fly_piece`]) |
//! | `chnewfreezy_entrypoint_0` | [`spawn_chunk_ice`] |
//! | `func_808016B4_chnewfreezy` | [`chunks_draw`] |
//! | `func_808017FC_chnewfreezy` | [`chunks_on_message`] |
//!
//! **Equivalence decisions.**
//!
//! - **The state is typed.** The ice's local block is [`ChunkIceLocal`] (eight words, kept in the
//!   actor's local bytes), data block 0 is [`IcePieces`] (one [`IcePiece`] of 0x60 bytes per
//!   bone, the world's [`ChunkIceEnv::ice_pieces`]), data block 1 is the freeze's link.
//! - **The fields have the plan's names.** The ice's `target_pitch` is its age and `target_yaw`
//!   the time since the shatter; the lifecycle word's bit 20 is `shattered`; the ids word's bits
//!   8 to 0 are the piece count, the behaviour word's bits 15 to 7 the reach in whole units.
//! - **The count and the reach keep nine bits** ([`spawn_chunk_ice`] stores them; a radius of 512
//!   or more wraps) and every loop runs to the stored count.
//! - **\[D\] The register the call does not set.** The wrapper `func_80800000_chnewfreezy` and
//!   `func_808000AC_chnewfreezy` call the block's service functions without an argument: the
//!   first register is the ice.
//! - **The world is narrow.** [`ChunkIceEnv`] has one method per original callee that the oracle
//!   replaces by a stub (the random draws, the bone matrices, the pose, the matrix stack, the
//!   draw calls, the map's segment test, the reply registers, the spawn); the numbers, the
//!   vectors and the quaternions run for real. The draws are stubs because the message hook's
//!   strike path reaches [`FreezeEnv::random_in`] (a stub of the same function) in one entry.
//! - **Glitch candidates** (DEVIATIONS §1): G10 the sparkle's direction is jittered twice in the
//!   yaw and never in the pitch (reproduced). G11 [`spawn_chunk_ice`] without a spawned actor:
//!   "freeze: no chunk ice was spawned". G12 a frozen actor without a pose: "freeze: chunk ice
//!   for an actor without a pose". G13 a piece's model outside the three: "freeze: a piece's
//!   model outside the three". A bone without a matrix: "freeze: a piece's bone has no matrix".

use super::{FreezeEnv, finish_toucher, pass_hit_to_frozen, release_frozen};
use super::{restart_thaw_timer, restore_target_classes, shatter, start_thaw_timer};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::components::BoneMatricesId;
use crate::actors::framework::flags::{ActorIds, BehaviourFlags, LifecycleFlags};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use bt_assets::model::skeleton::Skeleton;
use bt_core::math::matrix::Mat4;
use bt_core::math::quaternion::Quat;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, IntVec3, Vec3};
use bt_core::time::countdown_step;
use bt_render::gfx::display_list::DisplayList;

pub use crate::subsystems::combat::freeze::chunks_build::{
    apply_rows, measure_pieces, place_pieces, pose_rotations, reach, seed_growth, spread_growth,
    turn_look_joints,
};

/// T20. The reply of a frozen kind to the request for its ice chunks: which list (numbered by
/// `bt_game`'s loader; the lists are the content's ROM rows) and how many rows of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IceChunksRef {
    /// The list's place in the loader's numbering.
    pub list: usize,
    /// The number of rows.
    pub count: i32,
}

/// T20. A row of the lists the repliers of [`Message::ICE_CHUNKS`] hold (12 bytes, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IceChunkRow {
    /// The bone the row is for (+0x00).
    pub bone: i32,
    /// The factor the bone's piece scales by (+0x04).
    pub scale: f32,
    /// Which of the three ice models (+0x08).
    pub model: i8,
    /// The parent bone, or a placement code from -5 to -2 (+0x09).
    pub parent: i8,
}

/// T20. A list of rows (the content's tables hold them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceChunks {
    /// The rows.
    pub rows: Vec<IceChunkRow>,
}

/// R-up (Q-4dL9-14): the lists are the content's; `bt_game` resolves them.
pub trait IceChunksWorld {
    /// The list a reply names.
    fn ice_chunks(&self, list: IceChunksRef) -> &IceChunks;
}

/// The chunk ice's actor id.
pub const CHUNK_ICE: ActorId = ActorId(0x2FF);

/// The asset ids of the three ice models (literals of the code).
pub const ICE_MODELS: [i32; 3] = [0x74C, 0x74D, 0x74E];

/// T16. `Combat::freeze`'s chunk ice values: the overlay's initialised data (ROM content, named
/// by symbol only: `D_80801950_chnewfreezy`, 12 bytes, the probe vector of the size measure, and
/// the third word of `D_8080196C_chnewfreezy`, 12 bytes, the look angles' roll).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkIceData {
    /// The vector each bone matrix transforms to measure the piece's size.
    pub probe: Vec3,
    /// The third angle of the look turn.
    pub look_roll: f32,
}

/// T15. The chunk ice's local block (0x20 bytes, eight words, in the actor's local bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkIceLocal {
    /// Words 0 to 2: the hit point (whole units as floats).
    pub hit_point: Vec3,
    /// Word 3: the growth front's distance from the seed.
    pub front: f32,
    /// Words 4 to 6: the frozen actor's model centre (the draw's sphere).
    pub centre: Vec3,
    /// Word 7: the frozen actor's scale.
    pub size: f32,
}

impl ChunkIceLocal {
    /// The block as the actor's local bytes hold it.
    pub fn read(actor: &Actor) -> ChunkIceLocal {
        let word = |n: usize| {
            f32::from_be_bytes(
                actor.local[4 * n..4 * n + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        ChunkIceLocal {
            hit_point: Vec3::new(word(0), word(1), word(2)),
            front: word(3),
            centre: Vec3::new(word(4), word(5), word(6)),
            size: word(7),
        }
    }

    /// Stores the block into the actor's local bytes.
    pub fn write(&self, actor: &mut Actor) {
        let words = [
            self.hit_point.x,
            self.hit_point.y,
            self.hit_point.z,
            self.front,
            self.centre.x,
            self.centre.y,
            self.centre.z,
            self.size,
        ];
        for (n, word) in words.into_iter().enumerate() {
            actor.local[4 * n..4 * n + 4].copy_from_slice(&word.to_be_bytes());
        }
    }
}

/// T17. A piece's state (O2, second form: the readers compare with 1 to 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PieceState(pub i8);

impl PieceState {
    /// Growing in with the front.
    pub const GROWING: PieceState = PieceState(1);
    /// Grown: it sparkles now and then.
    pub const GROWN: PieceState = PieceState(2);
    /// Not used by the ice (no row names its bone): it is not drawn and not counted.
    pub const UNUSED: PieceState = PieceState(3);
    /// Flying after the shatter.
    pub const FLYING: PieceState = PieceState(4);
    /// Settled on the map.
    pub const SETTLED: PieceState = PieceState(5);
}

/// T18. One bone's piece (0x60 bytes in the original; the pad byte +0x5F is not a field).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IcePiece {
    /// +0x00.
    pub position: Vec3,
    /// +0x0C.
    pub rotation: Vec3,
    /// +0x18.
    pub velocity: Vec3,
    /// +0x24: where the piece grows from.
    pub origin: Vec3,
    /// +0x30: the spin after the shatter.
    pub spin: Vec3,
    /// +0x3C.
    pub draw_position: Vec3,
    /// +0x48.
    pub full_scale: f32,
    /// +0x4C.
    pub scale: f32,
    /// +0x50.
    pub progress: f32,
    /// +0x54.
    pub grow_start: f32,
    /// +0x58: -1 until the front's spread reaches the piece.
    pub grow_end: f32,
    /// +0x5C.
    pub state: PieceState,
    /// +0x5D: which of the three ice models.
    pub model: i8,
    /// +0x5E: the parent bone, or a placement code -5 to -2.
    pub parent: i8,
}

/// T19. Data block 0: one piece per bone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IcePieces(pub Vec<IcePiece>);

/// A list of bone matrices as the world keeps it (`func_800AE080` of a handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoneListRef(pub u32);

/// A model asset of the ice (`func_800D674C`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IceModel(pub u32);

impl ActorIds {
    /// Bits 8 to 0: the chunk ice's piece count.
    pub fn piece_count(self) -> usize {
        (self.0 & 0x1FF) as usize
    }

    /// Stores the piece count: its low nine bits.
    pub fn set_piece_count(&mut self, count: usize) {
        self.0 = (self.0 & !0x1FF) | (count as u32 & 0x1FF);
    }
}

impl BehaviourFlags {
    /// Bits 15 to 7: the chunk ice's reach in whole units.
    pub fn reach_units(self) -> u32 {
        (self.0 >> 7) & 0x1FF
    }

    /// Stores the reach: its low nine bits.
    pub fn set_reach_units(&mut self, reach: u32) {
        self.0 = (self.0 & !(0x1FF << 7)) | (reach & 0x1FF) << 7;
    }
}

impl LifecycleFlags {
    /// Bit 20: the chunk ice has shattered.
    pub fn shattered(self) -> bool {
        self.0 & 1 << 20 != 0
    }

    /// Sets [`shattered`](Self::shattered).
    pub fn set_shattered(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 20)) | u32::from(on) << 20;
    }
}

/// What the chunk ice asks of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach).
pub trait ChunkIceEnv: FreezeEnv + IceChunksWorld {
    /// `func_80100094(ice, 0)`: the ice's data block 0.
    fn ice_pieces(&mut self, ice: ActorIndex) -> &mut IcePieces;

    /// `func_80100074(ice, 0, count * 0x60)`: gives the ice a data block 0 of `count` zeroed
    /// pieces (the size is the count's nine bits times 0x60).
    fn resize_ice_pieces(&mut self, ice: ActorIndex, count: usize);

    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `func_80103DFC`: the centre of the actor's model in the world.
    fn frozen_model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// `func_800DC128`: a random integer between the bounds (the primary stream; the float draws
    /// are [`FreezeEnv::random_in`], the same stream).
    fn random_int_in(&mut self, lo: i32, hi: i32) -> i32;

    /// `func_8010D254`: where the main player was at the sense's refresh.
    fn player_position(&mut self) -> Vec3;

    /// `_sudeflect_entrypoint_0`: pushes what comes near a point away from it.
    fn deflect_around(&mut self, point: &Vec3, inner: f32, outer: f32, mode: i32);

    /// `func_800E3980`: where the view is.
    fn view_position(&mut self) -> Vec3;

    /// `_fxtwinkle_entrypoint_1`: a twinkle of a sprite at a point.
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32);

    /// `func_800BEF00`: whether the map is hit between two points; the end point moves to the
    /// hit, the normal is the surface's.
    fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, mask: i32)
    -> bool;

    /// `func_800EC708`: a marker's radius.
    fn marker_radius(&mut self, marker: MarkerId) -> f32;

    /// `func_801084B0(0x2FF, &frozen)`: spawns the chunk ice at an actor; `None` when none could
    /// be made.
    fn spawn_ice_actor(&mut self, frozen: ActorIndex) -> Option<ActorIndex>;

    /// `func_80101080`: the pointer register after [`Message::ICE_CHUNKS`].
    fn reply_chunks(&mut self) -> Option<IceChunksRef>;

    /// `func_80101038`: the vector register after [`Message::LOOK_ANGLES`].
    fn reply_vector(&mut self) -> Vec3;

    /// `func_800B27E0(func_801039E4(model))`: the skeleton section of the actor's model; `None`
    /// when the actor has no model or no section.
    fn skeleton_of(&mut self, actor: ActorIndex) -> Option<Skeleton>;

    /// `func_800AE020`: a new bone matrix list.
    fn new_bone_matrices(&mut self) -> BoneMatricesId;

    /// `func_800ADFE0`: frees a bone matrix list.
    fn free_bone_matrices(&mut self, id: BoneMatricesId);

    /// `func_800DF324`: the pose variant for the next draw's bone matrices.
    fn bone_matrix_variant(&mut self) -> i32;

    /// `func_800DF41C`: sets that variant.
    fn set_bone_matrix_variant(&mut self, variant: i32);

    /// `func_800DF41C`'s argument in `chnewfreezy_entrypoint_0`: the pose variant of the actor's
    /// animation controller (`func_8008B4D4(func_80104248(actor))`); `None` without a controller.
    fn animation_variant(&mut self, actor: ActorIndex) -> Option<i32>;

    /// `func_800AE080`: the list of a handle.
    fn bone_list(&mut self, id: BoneMatricesId) -> BoneListRef;

    /// `func_800AE290`: builds a list from the skeleton and the pose of a variant.
    fn build_bone_matrices(&mut self, id: BoneMatricesId, skeleton: &Skeleton, variant: i32);

    /// `func_800AE40C`: as [`build_bone_matrices`](Self::build_bone_matrices), with the pose's
    /// scale applied.
    fn build_bone_matrices_scaled(&mut self, id: BoneMatricesId, skeleton: &Skeleton, variant: i32);

    /// `func_800AE1E8`: updates a list from the skeleton and the pose of a variant.
    fn update_bone_matrices(&mut self, id: BoneMatricesId, skeleton: &Skeleton, variant: i32);

    /// `func_800ADE50`: the matrix of the joint with a bone id; `None` when there is none.
    fn bone_matrix(&mut self, list: BoneListRef, skeleton: &Skeleton, bone_id: i32)
    -> Option<Mat4>;

    /// `func_800AE630`: writes the position of the joint with a bone id into `position`, which is
    /// the position of the ice's piece `piece` (the original hands on a pointer into the piece and
    /// does not read the answer); leaves it when the joint has none.
    fn bone_position(
        &mut self,
        piece: usize,
        list: BoneListRef,
        skeleton: &Skeleton,
        bone_id: i32,
        position: &mut Vec3,
    );

    /// `mlMtxSet`: sets the matrix stack's top.
    fn matrix_set(&mut self, matrix: &Mat4);

    /// `mlMtxRotatePYR`: turns the matrix stack's top by pitch, yaw and roll.
    fn matrix_rotate(&mut self, pitch: f32, yaw: f32, roll: f32);

    /// `mlMtxGet`: the matrix stack's top.
    fn matrix_get(&mut self) -> Mat4;

    /// `func_800DFB40`: a joint's rotation in the pose of a variant.
    fn pose_rotation(&mut self, variant: i32, joint: usize) -> Quat;

    /// `func_800DFF2C`: sets a joint's rotation in the pose of a variant.
    fn set_pose_rotation(&mut self, variant: i32, joint: usize, rotation: &Quat);

    /// `func_800E3E8C`: whether a sphere may be visible.
    fn sphere_visible(&mut self, centre: &Vec3, radius: f32) -> bool;

    /// `func_800D674C`: a model asset.
    fn ice_model(&mut self, asset: i32) -> IceModel;

    /// `func_800DF410`: the environment alpha of the next draw.
    fn set_env_alpha(&mut self, alpha: i32);

    /// `func_800DF830`: the render mode of the next draw.
    fn set_render_mode(&mut self, mode: i32);

    /// `func_800DE448`: draws a model at a position, with a rotation and a scale. The position and
    /// the rotation are those of the ice's piece `piece` (the original hands on pointers into the
    /// piece).
    fn draw_model(
        &mut self,
        piece: usize,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: IceModel,
    );
}

/// The sparkle's sprite (a literal of the code).
const TWINKLE_SPRITE: i32 = 0x9E5;

/// The speed below which a bouncing piece settles (a literal of the code).
const SETTLE_SPEED: f32 = 250.0;

/// The mask of the pieces' flight against the map (a literal of the code).
const FLIGHT_MASK: i32 = 0x20020;

/// The count of pieces a shatter's particles use (a literal of the code).
const SHATTER_PARTICLES: i32 = 8;

/// The age a touch counts from, in seconds (a literal of the code).
const TOUCH_AGE: f32 = 0.75;

/// The seconds the shattered ice stays before it fades out (a literal of the code).
const SHATTERED_SECONDS: f32 = 5.0;

/// The marker a message argument names: the slot plus one, 0 for none.
fn argument_marker(argument: i32) -> Option<MarkerId> {
    if argument == 0 {
        return None;
    }
    let slot = u8::try_from(argument - 1).expect("a marker argument names a slot");
    Some(MarkerId(slot))
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the chunk ice has a marker")
}

/// F19. The chunk ice's kind (`D_80801978_chnewfreezy`): its actor id and the hooks the code
/// names; the rest of the descriptor is the content's (the loader fills it).
#[doc(alias = "D_80801978_chnewfreezy")]
pub fn chunks_info<W: ChunkIceEnv>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: CHUNK_ICE,
        update: Some(chunks_update::<W>),
        draw: Some(chunks_draw::<W>),
        on_remove: Some(chunks_on_remove::<W>),
        first_update: Some(start_thaw_timer::<W>),
        on_message: Some(chunks_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F19. The getter of the kind's descriptor.
#[doc(alias = "chnewfreezy_entrypoint_1")]
pub fn chunks_entry<W: ChunkIceEnv>() -> ActorInfo<W> {
    chunks_info()
}

/// F21. Frees the ice's bone matrix list when it has one.
#[doc(alias = "func_80800020_chnewfreezy")]
pub fn chunks_on_remove<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex) {
    let marker = marker_of(world, ice);
    if let Some(id) = world.markers().get(marker).bone_matrices {
        world.free_bone_matrices(id);
        world.markers_mut().get_mut(marker).bone_matrices = None;
    }
}

/// F23. Lets the frozen actor go and makes the ice untouchable.
#[doc(alias = "func_808000AC_chnewfreezy")]
pub fn release_and_seal<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex) {
    release_frozen(world, ice);
    set_collidable(world, ice, false);
}

/// F24. Shatters the ice: every piece in use flies off with a random velocity and spin, and the
/// shatter's particles and sound play. Once only.
#[doc(alias = "func_808000D4_chnewfreezy")]
pub fn shatter_pieces<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex) {
    if world.actors().get(ice).lifecycle.shattered() {
        return;
    }
    {
        let actor = world.actors_mut().get_mut(ice);
        actor.lifecycle.set_shattered(true);
        actor.target_yaw = 0.0;
    }
    let player = world.player_position();
    let count = world.actors().get(ice).ids.piece_count();
    for i in 0..count {
        if world.ice_pieces(ice).0[i].state == PieceState::UNUSED {
            continue;
        }
        let position = world.ice_pieces(ice).0[i].position;
        let aim = bt_core::math::angle::yaw_between_points(&position, &player);
        let spread = world.random_in(-20.0, 20.0);
        let lift = world.random_in(-65.0, 65.0);
        let speed = world.random_in(800.0, 1000.0);
        let spin = [
            world.random_in(-25.0, 25.0),
            world.random_in(-25.0, 25.0),
            world.random_in(-25.0, 25.0),
        ];
        let piece = &mut world.ice_pieces(ice).0[i];
        vec3::set_direction(&mut piece.velocity, spread + 130.0, lift + aim, speed);
        piece.spin = Vec3::new(spin[0], spin[1], spin[2]);
        piece.state = PieceState::FLYING;
        piece.scale *= 0.6;
    }
    let marker = marker_of(world, ice);
    shatter(world, marker, SHATTER_PARTICLES);
}

/// C7a. One sparkle on a grown piece: a twinkle at a point a little off the piece, towards the
/// view.
///
/// The yaw is jittered twice and the pitch never (the original's loop does not index its
/// angle; G10).
#[doc(alias = "func_808002C0_chnewfreezy")]
pub fn sparkle_piece<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, piece: usize) {
    let view = world.view_position();
    let (position, scale) = {
        let piece = &world.ice_pieces(ice).0[piece];
        (piece.position, piece.scale)
    };
    let mut angles = Vec3::ZERO;
    bt_core::math::angle::pitch_and_yaw_between_points(&position, &view, &mut angles);
    for _ in 0..2 {
        angles.y += world.random_in(0.0, 160.0) - 80.0;
    }
    let mut sparkle = Vec3::ZERO;
    vec3::set_direction_from_angles(&mut sparkle, &angles, scale * 25.0);
    vec3::add_assign(&mut sparkle, &position);
    world.spawn_twinkle(&sparkle, TWINKLE_SPRITE);
}

/// C7b. One growing piece: its progress along the front, its scale and where it is drawn between
/// its origin and its place.
#[doc(alias = "func_808002C0_chnewfreezy")]
pub fn grow_piece<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, piece: usize, front: f32) {
    let piece = &mut world.ice_pieces(ice).0[piece];
    piece.progress = remap_clamped(front, piece.grow_start, piece.grow_end, 0.0, 1.0);
    if 1.0 <= piece.progress {
        piece.state = PieceState::GROWN;
    }
    piece.scale = piece.full_scale * piece.progress;
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &piece.position, &piece.origin);
    vec3::scale_assign(&mut offset, piece.progress);
    vec3::add(&mut piece.draw_position, &piece.origin, &offset);
}

/// C7c's hit: the piece's step is shortened when the map was hit before the step's end, its
/// velocity is reflected and cut to 0.35 of its speed, its spin to 0.35, and it settles when it was
/// slower than 250; then it moves by the step.
fn bounce_piece(piece: &mut IcePiece, old: &Vec3, new: &Vec3, mut step: Vec3, normal: &Vec3) {
    let speed = vec3::length(&piece.velocity);
    let swept = vec3::length(&step) * 2.0;
    let reached = vec3::distance(old, new);
    if reached < swept {
        vec3::scale_assign(&mut step, reached / swept * 0.9);
    }
    let mut bounced = Vec3::ZERO;
    vec3::reflect(&mut bounced, &piece.velocity, normal);
    piece.velocity = bounced;
    vec3::set_length(&mut piece.velocity, speed * 0.35);
    vec3::scale_assign(&mut piece.spin, 0.35);
    if speed < SETTLE_SPEED {
        piece.state = PieceState::SETTLED;
    }
    vec3::add_assign(&mut piece.draw_position, &step);
}

/// C7c. One flying piece: it moves by its velocity, bounces on the map (settling when it is
/// slow) or falls with damping, and turns by its spin.
#[doc(alias = "func_808002C0_chnewfreezy")]
pub fn fly_piece<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, piece: usize) {
    let delta = world.frame_delta();
    let (velocity, draw_position) = {
        let piece = &world.ice_pieces(ice).0[piece];
        (piece.velocity, piece.draw_position)
    };
    let mut step = Vec3::ZERO;
    vec3::scale_into(&mut step, &velocity, delta);
    let old = draw_position;
    let mut new = Vec3::ZERO;
    vec3::add(&mut new, &old, &step);
    vec3::add_assign(&mut new, &step);
    let mut normal = Vec3::ZERO;
    if world.map_segment_hit(&old, &mut new, &mut normal, FLIGHT_MASK) {
        let piece = &mut world.ice_pieces(ice).0[piece];
        bounce_piece(piece, &old, &new, step, &normal);
    } else {
        let piece = &mut world.ice_pieces(ice).0[piece];
        piece.velocity.x *= 0.95;
        piece.velocity.z *= 0.95;
        piece.velocity.y -= 50.0;
        let spin = piece.spin;
        vec3::add_assign(&mut piece.rotation, &spin);
        vec3::scale_assign(&mut piece.spin, 0.99);
        vec3::add_assign(&mut piece.draw_position, &step);
    }
}

/// F25. The ice's update of each frame: the time since the shatter, the link to the frozen actor
/// (released when it is no longer frozen, shattered when the thaw time is over or the actor is
/// hit), the pieces by state, and the fade out when none is left.
#[doc(alias = "func_808002C0_chnewfreezy")]
pub fn chunks_update<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex) {
    let count = world.actors().get(ice).ids.piece_count();
    let mut remaining = count as i32;
    if world.actors().get(ice).lifecycle.shattered() {
        if world.actors().get(ice).target_yaw < SHATTERED_SECONDS {
            let delta = world.frame_delta();
            world.actors_mut().get_mut(ice).target_yaw += delta;
        } else {
            world.actors_mut().get_mut(ice).start_fade_out_and_delete();
        }
    }
    let mut link = world.ice_link(ice);
    let frozen = link.actor(world.framework());
    world.set_ice_link(ice, link);
    if let Some(frozen) = frozen {
        if !world.actors().get(frozen).presentation.frozen() {
            restore_target_classes(world, ice);
            release_and_seal(world, ice);
        } else {
            let (position, reach) = {
                let actor = world.actors().get(ice);
                (actor.position, actor.behaviour.reach_units())
            };
            world.deflect_around(&position, 0.0, reach as f32 * 0.75, 2);
            let mut timer = world.actors().get(ice).timer;
            let expired = countdown_step(&mut timer, world.frame_delta());
            world.actors_mut().get_mut(ice).timer = timer;
            if expired {
                restore_target_classes(world, ice);
                shatter_pieces(world, ice);
                release_and_seal(world, ice);
            }
        }
    }
    let sparkle = world.random_int_in(0, count as i32 * 5);
    let front = ChunkIceLocal::read(world.actors().get(ice)).front;
    for i in 0..count {
        match world.ice_pieces(ice).0[i].state {
            PieceState::GROWN => {
                if i as i32 == sparkle {
                    sparkle_piece(world, ice, i);
                }
            }
            PieceState::GROWING => grow_piece(world, ice, i, front),
            PieceState::FLYING => fly_piece(world, ice, i),
            PieceState::UNUSED | PieceState::SETTLED => remaining -= 1,
            _ => {}
        }
    }
    let delta = world.frame_delta();
    if remaining == 0 {
        world.actors_mut().get_mut(ice).start_fade_out_and_delete();
    } else {
        let actor = world.actors_mut().get_mut(ice);
        let mut local = ChunkIceLocal::read(actor);
        local.front += (delta * 450.0) * local.size;
        local.write(actor);
    }
    world.actors_mut().get_mut(ice).target_pitch += delta;
}

/// F34. Puts chunk ice on a frozen actor whose kind lists ice chunks; `None` when it lists none.
///
/// # Panics
///
/// With "freeze: no chunk ice was spawned" when the actor array has no room (the original writes
/// through the null actor; G11), with "freeze: chunk ice for an actor without a pose" when the
/// frozen actor has no animation controller or no skeleton section (G12), and when the radius's
/// conversion to a whole number does not fit (the console stops there, after the pieces are
/// written).
#[doc(alias = "chnewfreezy_entrypoint_0")]
pub fn spawn_chunk_ice<W: ChunkIceEnv>(
    world: &mut W,
    frozen: MarkerId,
    point: IntVec3,
) -> Option<ActorIndex> {
    let frozen = world.actors().of_marker(world.markers(), frozen);
    let count = world.send_message(frozen, Message::ICE_CHUNKS, 0);
    if count <= 0 {
        return None;
    }
    let rows = world
        .reply_chunks()
        .expect("freeze: the replier of the ice chunks named no list");
    let ice = world
        .spawn_ice_actor(frozen)
        .expect("freeze: no chunk ice was spawned");
    let (rotation, scale) = {
        let actor = world.actors().get(frozen);
        (actor.rotation, actor.scale)
    };
    {
        let actor = world.actors_mut().get_mut(ice);
        let mut local = ChunkIceLocal::read(actor);
        local.hit_point = Vec3::new(point.x as f32, point.y as f32, point.z as f32);
        local.size = scale;
        local.write(actor);
        actor.rotation = rotation;
        actor.target_pitch = 0.0;
    }
    let centre = world.frozen_model_centre(frozen);
    {
        let actor = world.actors_mut().get_mut(ice);
        let mut local = ChunkIceLocal::read(actor);
        local.centre = centre;
        local.write(actor);
    }
    let skeleton = world
        .skeleton_of(frozen)
        .expect("freeze: chunk ice for an actor without a pose");
    let pieces = skeleton.bone_count() as usize;
    world.actors_mut().get_mut(ice).ids.set_piece_count(pieces);
    let stored = world.actors().get(ice).ids.piece_count();
    world.resize_ice_pieces(ice, stored);
    let marker = marker_of(world, ice);
    if world.markers().get(marker).bone_matrices.is_none() {
        let id = world.new_bone_matrices();
        world.markers_mut().get_mut(marker).bone_matrices = Some(id);
    }
    let variant = world
        .animation_variant(frozen)
        .expect("freeze: chunk ice for an actor without a pose");
    world.set_bone_matrix_variant(variant);
    let mut angles = None;
    if world.send_message(frozen, Message::LOOK_ANGLES, 0) > 0 {
        let vector = world.reply_vector();
        angles = Some((vector.x, vector.y));
    }
    if let Some((pitch, yaw)) = angles {
        turn_look_joints(world, yaw, pitch);
    }
    pose_rotations(world, ice, &skeleton);
    measure_pieces(world, ice, &skeleton);
    place_pieces(world, ice, &skeleton);
    seed_growth(world, ice, &skeleton);
    let list = world.ice_chunks(rows).clone();
    apply_rows(world, ice, &skeleton, &list.rows[..count as usize]);
    let reach = reach(
        &ChunkIceLocal::read(world.actors().get(ice)),
        &world.ice_pieces(ice).0,
        stored,
    );
    let whole = bt_core::math::float::truncate_to_u32(reach);
    world
        .actors_mut()
        .get_mut(ice)
        .behaviour
        .set_reach_units(whole);
    let radius = world.marker_radius(marker);
    let reach = world.actors().get(ice).behaviour.reach_units();
    world.actors_mut().get_mut(ice).scale = reach as f32 / radius;
    super::play_freeze_sound(world, ice);
    Some(ice)
}

/// F35. Draws one ice model per piece in use.
///
/// # Panics
///
/// With "freeze: a piece's model outside the three" for a model other than 0 to 2 (the original
/// reads past its local array; G13).
#[doc(alias = "func_808016B4_chnewfreezy")]
pub fn chunks_draw<W: ChunkIceEnv>(world: &mut W, ice: ActorIndex, _list: &mut DisplayList) {
    let (centre, reach, count) = {
        let actor = world.actors().get(ice);
        (
            ChunkIceLocal::read(actor).centre,
            actor.behaviour.reach_units(),
            actor.ids.piece_count(),
        )
    };
    if !world.sphere_visible(&centre, reach as f32) {
        return;
    }
    let models = ICE_MODELS.map(|asset| world.ice_model(asset));
    for i in 0..count {
        let piece = world.ice_pieces(ice).0[i].clone();
        if piece.state == PieceState::UNUSED {
            continue;
        }
        let alpha = world.actors().get(ice).alpha();
        if alpha < 255 {
            world.set_env_alpha(i32::from(alpha));
        }
        world.set_render_mode(2);
        let model = usize::try_from(piece.model)
            .ok()
            .and_then(|model| models.get(model))
            .expect("freeze: a piece's model outside the three");
        world.draw_model(
            i,
            &piece.draw_position,
            &piece.rotation,
            piece.scale,
            *model,
        );
    }
}

/// F36. The ice's message hook: a touch (after its first three-quarters of a second), a strike,
/// a shot and the activation.
#[doc(alias = "func_808017FC_chnewfreezy")]
pub fn chunks_on_message<W: ChunkIceEnv>(
    world: &mut W,
    ice: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let marker = marker_of(world, ice);
    match message {
        Message::TOUCHED => {
            if world.actors().get(ice).target_pitch > TOUCH_AGE {
                restore_target_classes(world, ice);
                finish_toucher(world, marker, argument_marker(argument));
                shatter_pieces(world, ice);
                release_and_seal(world, ice);
            }
            1
        }
        Message::STRUCK => {
            restart_thaw_timer(world, marker);
            1
        }
        Message::SHOT => {
            restore_target_classes(world, ice);
            pass_hit_to_frozen(world, marker);
            shatter_pieces(world, ice);
            release_and_seal(world, ice);
            1
        }
        Message::ACTIVATED => {
            let mut link = world.ice_link(ice);
            let held = link.rebind(world.framework());
            world.set_ice_link(ice, link);
            if !held {
                world.framework_mut().mark_for_deletion(ice);
            }
            1
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_and_the_reach_keep_nine_bits() {
        let mut ids = ActorIds(0xFFFF_FE00);
        ids.set_piece_count(512 + 7);
        assert_eq!(ids.piece_count(), 7);
        assert_eq!(ids.0 & !0x1FF, 0xFFFF_FE00);
        let mut behaviour = BehaviourFlags(0x7F);
        behaviour.set_reach_units(513);
        assert_eq!(behaviour.reach_units(), 1);
        assert_eq!(behaviour.0 & 0x7F, 0x7F);
    }

    #[test]
    fn the_local_block_round_trips_through_the_actor_bytes() {
        let mut actor = Actor::default();
        let local = ChunkIceLocal {
            hit_point: Vec3::new(1.0, 2.0, 3.0),
            front: 4.0,
            centre: Vec3::new(5.0, 6.0, 7.0),
            size: 8.0,
        };
        local.write(&mut actor);
        assert_eq!(ChunkIceLocal::read(&actor), local);
    }

    #[test]
    fn a_message_argument_names_the_slot_plus_one() {
        assert_eq!(argument_marker(0), None);
        assert_eq!(argument_marker(3), Some(MarkerId(2)));
    }

    #[test]
    fn the_shattered_bit_is_bit_20() {
        let mut flags = LifecycleFlags(0);
        flags.set_shattered(true);
        assert_eq!(flags.0, 1 << 20);
        assert!(flags.shattered());
    }

    fn flying(velocity: Vec3) -> IcePiece {
        IcePiece {
            velocity,
            spin: Vec3::new(2.0, 0.0, 0.0),
            state: PieceState::FLYING,
            ..IcePiece::default()
        }
    }

    #[test]
    fn a_hit_at_the_steps_end_leaves_the_step_alone() {
        // The segment's twice-the-step length equals the hit's distance: nothing is shortened.
        let mut piece = flying(Vec3::new(0.0, -10.0, 0.0));
        let step = Vec3::new(1.0, 0.0, 0.0);
        bounce_piece(
            &mut piece,
            &Vec3::ZERO,
            &Vec3::new(2.0, 0.0, 0.0),
            step,
            &Vec3::new(0.0, 1.0, 0.0),
        );
        assert_eq!(piece.draw_position, Vec3::new(1.0, 0.0, 0.0));
        // A hit nearer than that shortens it to the share reached, times 0.9.
        let mut piece = flying(Vec3::new(0.0, -10.0, 0.0));
        bounce_piece(
            &mut piece,
            &Vec3::ZERO,
            &Vec3::new(1.0, 0.0, 0.0),
            step,
            &Vec3::new(0.0, 1.0, 0.0),
        );
        assert_eq!(piece.draw_position, Vec3::new(0.45, 0.0, 0.0));
    }

    #[test]
    fn a_bounce_settles_below_250() {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let mut piece = flying(Vec3::new(0.0, -250.5, 0.0));
        bounce_piece(&mut piece, &Vec3::ZERO, &Vec3::ZERO, Vec3::ZERO, &normal);
        assert_eq!(piece.state, PieceState::FLYING);
        assert_eq!(piece.spin.x, 2.0 * 0.35);
        // Exactly 250 does not settle (the test is strict).
        let mut piece = flying(Vec3::new(0.0, -250.0, 0.0));
        bounce_piece(&mut piece, &Vec3::ZERO, &Vec3::ZERO, Vec3::ZERO, &normal);
        assert_eq!(piece.state, PieceState::FLYING);
        let mut piece = flying(Vec3::new(0.0, -249.5, 0.0));
        bounce_piece(&mut piece, &Vec3::ZERO, &Vec3::ZERO, Vec3::ZERO, &normal);
        assert_eq!(piece.state, PieceState::SETTLED);
    }
}
