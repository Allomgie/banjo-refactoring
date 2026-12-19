//! `subsystems::effects::exploder::skeleton` (`overlays/ch/skeletonexplode.c`, overlay
//! `chskeletonexplode`; plan `4d/l5/exploders.md`, F25 to F41): the skeleton explosion, the lighter
//! variant: one piece per bone with a pivot and a spin, a ray cast per frame, a bounce sound set,
//! sections and a light group, and a fade after five seconds.
//!
//! | Original | Item |
//! |---|---|
//! | `chskeletonexplode_entrypoint_9`, `D_80801138_chskeletonexplode` | [`skeleton_explosion_entry`] |
//! | `func_80800000_chskeletonexplode` | [`skeleton_first_update`] |
//! | `func_80800034_chskeletonexplode` | [`release_model_instance`] (merged with `func_80800078_chexploder`) |
//! | `func_8080007C_chskeletonexplode` | [`bounce_sound`] |
//! | `func_808001BC_chskeletonexplode` | [`skeleton_update`] (with `move_skeleton_piece`) |
//! | `func_808004DC_chskeletonexplode` | [`inherit_from_source`] |
//! | `func_80800594_chskeletonexplode` | [`SkeletonLocal::set_default_ranges`] |
//! | `chskeletonexplode_entrypoint_0` | [`explode_skeleton_later`] (with [`throw_skeleton_pieces`]) |
//! | `func_808005CC_chskeletonexplode` | [`skeleton_pieces_from_pose`] (with [`throw_piece`]) |
//! | `func_80800894_chskeletonexplode` | [`skeleton_pieces_from_rest`] (the source it does not read is dropped) |
//! | `func_8080100C_chskeletonexplode` | [`skeleton_on_message`] |
//! | `func_80800E88_chskeletonexplode` | [`pose_skeleton`] |
//! | `chskeletonexplode_entrypoint_1`, `_2` | [`set_skeleton_speed`], [`set_skeleton_spin`] (no caller) |
//! | `chskeletonexplode_entrypoint_3` | [`set_skeleton_section`] |
//! | `chskeletonexplode_entrypoint_4`, `_5` | [`set_skeleton_sound_set`], [`set_skeleton_light_group`] |
//! | `chskeletonexplode_entrypoint_6`, `_7`, `_8` | [`explode_skeleton`], [`explode_skeleton_at`], [`explode_skeleton_at_short`] |
//!
//! - **\[D\]** The piece count is the low nine bits of the ids word (`ActorIds::piece_count`, which
//!   the chunk ice of the freeze already names).
//! - **\[E\]** The dead loop of [`skeleton_pieces_from_pose`] (pieces in state 4, which nothing makes)
//!   is kept: it keeps the pose-points call in place.
//! - **\[G\]** A section index outside 0 to 59 (the original writes into the sound set and beyond)
//!   panics "skeleton explosion section outside the list"; a source without an animation where one
//!   is asked "skeleton explosion: the source has no animation"; a missing model instance
//!   "skeleton explosion: the actor has no model instance"; a bone without a matrix "skeleton
//!   explosion: a piece's bone has no matrix"; a failed spawn "skeleton explosion: the spawn failed".

use super::kind::release_model_instance;
use super::pieces::piece_matrix;
use super::{ExploderBounds, ExploderServices};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::components::BoneMatricesId;
use crate::actors::framework::deferred::{DeferredHook, marker_word, word_marker};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::matrix::euler_angles_degrees;
use bt_core::math::vec3::{
    IntVec3, ShortVec3, Vec3, add, add_assign, distance, float_to_int, length, reflect,
    scale_assign, scale_into, set_direction, set_length, subtract_assign,
};

/// The skeleton explosion's actor id.
pub const SKELETON_EXPLOSION: ActorId = ActorId(0x304);

/// The ray casts' collision filter (a literal of the code).
const RAY_FILTER: u32 = 0x20020;
/// The age after which the explosion fades out.
const LIFETIME: f32 = 5.0;
/// How far below the actor a piece falls before it counts as landed.
const FALL_LIMIT: f32 = 2000.0;
/// The speed below which a bouncing piece lands.
const LAND_SPEED: f32 = 250.0;
/// The time between two bounce sounds.
const SOUND_GAP: f32 = 0.25;
/// The number of section values the state holds.
pub const SECTION_VALUES: usize = 59;
/// The number of bounce sound sets.
const SOUND_SETS: u8 = 7;
/// The speed a piece is thrown with.
const START_SPEED: f32 = 1000.0;

/// T4. A piece's state (open set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PieceState(pub u8);

impl PieceState {
    /// The piece flies.
    pub const IN_FLIGHT: PieceState = PieceState(1);
    /// The piece has landed.
    pub const LANDED: PieceState = PieceState(2);
    /// The state of the dead loop of [`skeleton_pieces_from_pose`]; nothing sets it.
    pub const POSED: PieceState = PieceState(4);
}

/// T4. One piece (0x40 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkeletonPiece {
    /// Where the piece is, relative to its pivot (+0x00).
    pub position: Vec3,
    /// The bone's pivot (+0x0C).
    pub pivot: Vec3,
    /// The rotation in degrees (+0x18).
    pub rotation: Vec3,
    /// The velocity (+0x24).
    pub velocity: Vec3,
    /// The spin (+0x30).
    pub spin: Vec3,
    /// The state (+0x3C).
    pub state: PieceState,
}

/// T4. Data block 0: one piece per bone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkeletonPieces(pub Vec<SkeletonPiece>);

/// T5. The sections: the count (+0x04 of the state) and the value of each section after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonSections {
    /// The number of sections that are set.
    pub count: i32,
    /// The value of section 1 to 59.
    pub values: Vec<i32>,
}

impl Default for SkeletonSections {
    fn default() -> Self {
        SkeletonSections {
            count: 0,
            values: vec![0; SECTION_VALUES],
        }
    }
}

/// T5. Data block 1 (0xF6 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkeletonExplosion {
    /// The time until the next bounce sound may play (+0x00).
    pub cooldown: f32,
    /// The sections (+0x04 to +0xF3).
    pub sections: SkeletonSections,
    /// The bounce sound set, 1 to 7, 0 for none (+0xF4).
    pub sound_set: u8,
    /// The light group, 0 for none (+0xF5).
    pub light_group: u8,
}

/// T6. The ranges in the explosion's local block (+0x18 to +0x37).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkeletonLocal {
    /// The highest spin (+0x18).
    pub spin_max: f32,
    /// The bytes +0x1C to +0x27, which nothing reads.
    pub unknown_1c: [u8; 12],
    /// The lowest speed (+0x28).
    pub speed_min: f32,
    /// The highest speed (+0x2C).
    pub speed_max: f32,
    /// The lowest spin (+0x30).
    pub spin_min: f32,
    /// The gravity (+0x34).
    pub gravity: f32,
}

impl SkeletonLocal {
    /// The block as the actor's local bytes hold it.
    pub fn read(actor: &Actor) -> SkeletonLocal {
        let word = |n: usize| {
            f32::from_be_bytes(
                actor.local_raw()[4 * n..4 * n + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        SkeletonLocal {
            spin_max: word(0),
            unknown_1c: actor.local_raw()[4..16].try_into().expect("twelve bytes"),
            speed_min: word(4),
            speed_max: word(5),
            spin_min: word(6),
            gravity: word(7),
        }
    }

    /// Stores the block into the actor's local bytes.
    pub fn write(&self, actor: &mut Actor) {
        actor.local_raw_mut()[0..4].copy_from_slice(&self.spin_max.to_be_bytes());
        actor.local_raw_mut()[4..16].copy_from_slice(&self.unknown_1c);
        actor.local_raw_mut()[16..20].copy_from_slice(&self.speed_min.to_be_bytes());
        actor.local_raw_mut()[20..24].copy_from_slice(&self.speed_max.to_be_bytes());
        actor.local_raw_mut()[24..28].copy_from_slice(&self.spin_min.to_be_bytes());
        actor.local_raw_mut()[28..32].copy_from_slice(&self.gravity.to_be_bytes());
    }

    /// F30. The defaults a new explosion gets: spins 15 to 15, speeds 800 to 1000, gravity -2000.
    #[doc(alias = "func_80800594_chskeletonexplode")]
    pub fn set_default_ranges(&mut self) {
        self.spin_min = 15.0;
        self.spin_max = 15.0;
        self.speed_min = 800.0;
        self.speed_max = 1000.0;
        self.gravity = -2000.0;
    }
}

/// F25. The skeleton explosion's descriptor (`chskeletonexplode_entrypoint_9`,
/// `D_80801138_chskeletonexplode`): its id and its hooks. The rest of the descriptor is initialised
/// data of the build.
#[doc(alias = "chskeletonexplode_entrypoint_9")]
pub fn skeleton_explosion_entry<W: ExploderBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: SKELETON_EXPLOSION,
        update: Some(skeleton_update::<W>),
        on_remove: Some(release_model_instance::<W>),
        first_update: Some(skeleton_first_update::<W>),
        on_message: Some(skeleton_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F26. The first update: the actor's timer and the sound cooldown start at 0.
#[doc(alias = "func_80800000_chskeletonexplode")]
pub fn skeleton_first_update<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    world.skeleton_explosion(actor);
    world.actors_mut().get_mut(actor).timer = 0.0;
    world.skeleton_explosion(actor).cooldown = 0.0;
}

/// F28. Plays the bounce sound of the sound set at a point, at most every quarter of a second: while
/// the cooldown runs the frame time is taken off it; else sets 1 to 7 play and the cooldown starts.
#[doc(alias = "func_8080007C_chskeletonexplode")]
pub fn bounce_sound<W: ExploderBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    let state = world.skeleton_explosion(actor);
    let (cooldown, set) = (state.cooldown, state.sound_set);
    if cooldown > 0.0 {
        let delta = world.frame_delta();
        world.skeleton_explosion(actor).cooldown -= delta;
    } else {
        if (1..=SOUND_SETS).contains(&set) {
            world.play_bounce_sound(actor, position, set);
        }
        world.skeleton_explosion(actor).cooldown = SOUND_GAP;
    }
}

/// Moves one flying piece (helper of `func_808001BC_chskeletonexplode`): the step, the ray along two
/// steps, the fall limit, the bounce off the map or the drag, gravity and spin; then the step is taken.
fn move_skeleton_piece<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    piece: &mut SkeletonPiece,
    delta: f32,
    position: &Vec3,
) {
    let mut step = Vec3::ZERO;
    scale_into(&mut step, &piece.velocity, delta);
    let mut point = Vec3::ZERO;
    add(&mut point, &piece.pivot, &piece.position);
    add_assign(&mut point, position);
    let ray_start = point;
    let mut ray_end = ray_start;
    add_assign(&mut ray_end, &step);
    add_assign(&mut ray_end, &step);
    if position.y - ray_end.y > FALL_LIMIT {
        piece.state = PieceState::LANDED;
    } else if let Some(hit) = world.ray_cast(&ray_start, &ray_end, RAY_FILTER) {
        ray_end = hit.point;
        let speed = length(&piece.velocity);
        let reach = length(&step) * 2.0;
        let hit_distance = distance(&ray_start, &ray_end);
        if hit_distance < reach {
            scale_assign(&mut step, hit_distance / reach * 0.9);
        }
        let incoming = piece.velocity;
        reflect(&mut piece.velocity, &incoming, &hit.normal);
        set_length(&mut piece.velocity, speed * 0.35);
        scale_assign(&mut piece.spin, 0.35);
        if speed < LAND_SPEED {
            piece.state = PieceState::LANDED;
        }
        bounce_sound(world, actor, &ray_end);
    } else {
        piece.velocity.x *= 0.95;
        piece.velocity.z *= 0.95;
        let gravity = SkeletonLocal::read(world.actors().get(actor)).gravity;
        let again = world.frame_delta();
        piece.velocity.y += gravity * again;
        add_assign(&mut piece.rotation, &piece.spin);
        scale_assign(&mut piece.spin, 0.99);
    }
    add_assign(&mut piece.position, &step);
}

/// F27. The update: the age grows to five seconds, then the explosion fades out; every flying piece
/// moves; when none flies the explosion fades out.
#[doc(alias = "func_808001BC_chskeletonexplode")]
pub fn skeleton_update<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if world.actors().get(actor).timer < LIFETIME {
        world.actors_mut().get_mut(actor).timer += delta;
    } else {
        world.fade_out(actor);
    }
    let count = world.actors().get(actor).ids.piece_count();
    let position = world.actors().get(actor).position;
    let mut all_done = true;
    for index in 0..count {
        let mut piece = world.skeleton_pieces(actor).0[index];
        if piece.state == PieceState::IN_FLIGHT {
            all_done = false;
            move_skeleton_piece(world, actor, &mut piece, delta, &position);
            world.skeleton_pieces(actor).0[index] = piece;
        }
    }
    if all_done {
        world.fade_out(actor);
    }
}

/// F29. Gives the explosion the source's rotation, scale, models and three presentation fields (the
/// draw mode in the low nibble of the behaviour word, the phase and step in bits 13 to 9 of the
/// presentation word).
#[doc(alias = "func_808004DC_chskeletonexplode")]
pub fn inherit_from_source<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    source: ActorIndex,
    models: [u16; 2],
) {
    let (rotation, scale, behaviour, presentation) = {
        let from = world.actors().get(source);
        (
            from.rotation,
            from.scale,
            from.behaviour.0,
            from.presentation.0,
        )
    };
    {
        let this = world.actors_mut().get_mut(actor);
        this.rotation = rotation;
        this.scale = scale;
    }
    world.set_models(actor, models[0], models[1]);
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.0 = (this.behaviour.0 & !0xF) | (behaviour & 0xF);
    this.presentation.0 = (this.presentation.0 & !(0x1F << 9)) | (presentation & (0x1F << 9));
}

/// The model instance of the actor's marker.
///
/// # Panics
///
/// If the marker has none.
fn model_instance<W: ExploderBounds>(world: &W, actor: ActorIndex) -> BoneMatricesId {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("skeleton explosion: the actor has no model instance");
    world
        .markers()
        .get(marker)
        .bone_matrices
        .expect("skeleton explosion: the actor has no model instance")
}

/// The velocity of a thrown piece (helper of `func_808005CC_chskeletonexplode` and
/// `func_80800894_chskeletonexplode`): an elevation of 130 plus or minus 20 and a yaw of the given
/// yaw plus or minus 65, speed 1000; the two draws in that order.
pub fn throw_piece<W: ExploderServices>(world: &mut W, yaw: f32) -> Vec3 {
    let elevation = world.random_between(-20.0, 20.0);
    let spread = world.random_between(-65.0, 65.0);
    let mut velocity = Vec3::ZERO;
    set_direction(&mut velocity, elevation + 130.0, spread + yaw, START_SPEED);
    velocity
}

/// F32. Makes one piece per bone from the source's animated pose: the pose goes onto the instance,
/// each piece takes its bone's rotation, position and pivot, and is thrown away from the origin.
///
/// # Panics
///
/// If the marker has no model instance, the source no animation, or a bone no matrix.
#[doc(alias = "func_808005CC_chskeletonexplode")]
pub fn skeleton_pieces_from_pose<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    source: ActorIndex,
    origin: &Vec3,
) {
    let model = world.actor_model(actor);
    let skeleton = world.skeleton_of_model(model);
    let animation = world
        .animation_of(source)
        .expect("skeleton explosion: the source has no animation");
    let instance = model_instance(world, actor);
    let pose = world.pose_of(animation);
    world.apply_pose_to_instance(instance, &skeleton, pose);
    let pose = world.pose_of(animation);
    let points = world.pose_points(pose);
    let bones = world.instance_bone_count(instance);
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_piece_count(usize::try_from(bones).unwrap_or(0));
    let list = world.instance_bones(instance);
    let count = world.actors().get(actor).ids.piece_count();
    world.resize_skeleton_pieces(actor, count);
    let (position, actor_yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    for index in 0..count {
        let bone = i32::from(skeleton.joint_bone_id(index as i32));
        let matrix = world
            .bone_matrix(list, &skeleton, bone)
            .expect("skeleton explosion: a piece's bone has no matrix");
        let found = world.bone_position(list, &skeleton, bone);
        let mut piece = world.skeleton_pieces(actor).0[index];
        euler_angles_degrees(&mut piece.rotation, &matrix);
        if let Some(found) = found {
            piece.position = found;
        }
        let mut point = Vec3::ZERO;
        add(&mut point, &position, &piece.position);
        let yaw = yaw_between_points(&point, origin) - actor_yaw;
        // A bone without a joint gives the zero vector (the original zeroes the output).
        let [px, py, pz] = skeleton.joint_position(bone).unwrap_or_default();
        piece.pivot = Vec3::new(px, py, pz);
        let pivot = piece.pivot;
        subtract_assign(&mut piece.position, &pivot);
        piece.velocity = throw_piece(world, yaw);
        piece.state = PieceState::IN_FLIGHT;
        world.skeleton_pieces(actor).0[index] = piece;
    }
    // The original's second loop acts on pieces in state 4, which nothing makes; it is kept.
    for index in 0..count {
        let mut piece = world.skeleton_pieces(actor).0[index];
        if piece.state == PieceState::POSED {
            piece.position =
                world.pose_point(points, i32::from(skeleton.joint_bone_id(index as i32)));
            scale_assign(&mut piece.position, skeleton.scale());
            world.skeleton_pieces(actor).0[index] = piece;
        }
    }
}

/// F33. Makes one piece per bone from the skeleton's rest pose and throws it away from the origin;
/// the actor's own rotation goes. The original takes the source and does not read it.
#[doc(alias = "func_80800894_chskeletonexplode")]
pub fn skeleton_pieces_from_rest<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    origin: &Vec3,
) {
    let model = world.actor_model(actor);
    let skeleton = world.skeleton_of_model(model);
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_piece_count(usize::try_from(skeleton.bone_count()).unwrap_or(0));
    let count = world.actors().get(actor).ids.piece_count();
    world.resize_skeleton_pieces(actor, count);
    let (position, actor_yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    for index in 0..count {
        let bone = i32::from(skeleton.joint_bone_id(index as i32));
        let mut piece = world.skeleton_pieces(actor).0[index];
        // A bone without a joint gives the zero vector (the original zeroes the output).
        let [px, py, pz] = skeleton.joint_position(bone).unwrap_or_default();
        piece.pivot = Vec3::new(px, py, pz);
        piece.position = Vec3::ZERO;
        let mut point = Vec3::ZERO;
        add(&mut point, &piece.pivot, &position);
        let yaw = yaw_between_points(&point, origin);
        piece.rotation = Vec3::new(0.0, actor_yaw, 0.0);
        piece.velocity = throw_piece(world, yaw);
        piece.state = PieceState::IN_FLIGHT;
        world.skeleton_pieces(actor).0[index] = piece;
    }
    world.actors_mut().get_mut(actor).rotation = Vec3::ZERO;
}

/// Gives every piece its random speed (the velocity scaled by a draw of the speed range over 1000) and
/// its three random spins (helper of `chskeletonexplode_entrypoint_0`; four draws a piece).
pub fn throw_skeleton_pieces<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let local = SkeletonLocal::read(world.actors().get(actor));
    let count = world.actors().get(actor).ids.piece_count();
    for index in 0..count {
        let factor = world.random_between(local.speed_min, local.speed_max) / 1000.0;
        let spin = [
            world.random_between(local.spin_min, local.spin_max),
            world.random_between(local.spin_min, local.spin_max),
            world.random_between(local.spin_min, local.spin_max),
        ];
        let piece = &mut world.skeleton_pieces(actor).0[index];
        scale_assign(&mut piece.velocity, factor);
        piece.spin = Vec3::new(spin[0], spin[1], spin[2]);
    }
}

/// F31. The deferred call of the starts: spawns the explosion at the source, takes its rotation, scale
/// and models, makes the pieces (from the pose with an animation, else from the rest pose), tells the
/// marker's actor when the marker's flag asks, and throws the pieces. The words are the source's
/// marker, the origin's three integers and the two models.
///
/// # Panics
///
/// If the spawn fails.
#[doc(alias = "chskeletonexplode_entrypoint_0")]
pub fn explode_skeleton_later<W: ExploderBounds>(world: &mut W, words: &[u32]) {
    let [marker, x, y, z, model, animation] = *words else {
        panic!(
            "a skeleton explosion start has six words, not {}",
            words.len()
        );
    };
    let (x, y, z) = (x as i32, y as i32, z as i32);
    let origin = Vec3::new(x as f32, y as f32, z as f32);
    let source_marker = word_marker(marker).expect("skeleton explosion: the start names no source");
    let source = world.actor_of_marker(source_marker);
    let spawned = world.spawn_at_source(SKELETON_EXPLOSION.0, source);
    let actor = spawned.expect("skeleton explosion: the spawn failed");
    let source = world.actor_of_marker(source_marker);
    world.skeleton_explosion(actor);
    inherit_from_source(world, actor, source, [model as u16, animation as u16]);
    let own_marker = world
        .actors()
        .get(actor)
        .marker
        .expect("skeleton explosion: the actor has no model instance");
    if world.markers().get(own_marker).bone_matrices.is_none() {
        let instance = world.new_model_instance();
        world.markers_mut().get_mut(own_marker).bone_matrices = Some(instance);
    }
    world
        .actors_mut()
        .get_mut(source)
        .lifecycle
        .set_visible(false);
    let mut local = SkeletonLocal::read(world.actors().get(actor));
    local.set_default_ranges();
    local.write(world.actors_mut().get_mut(actor));
    if world.animation_of(source).is_some() {
        skeleton_pieces_from_pose(world, actor, source, &origin);
    } else {
        skeleton_pieces_from_rest(world, actor, &origin);
    }
    let state = world.skeleton_explosion(actor);
    state.sections.count = 0;
    state.sound_set = 0;
    state.light_group = 0;
    if world.markers().get(source_marker).flags & 1 != 0 {
        world.set_reply_marker(actor);
        world.send_message_to_marker(source_marker, Message::SKELETON_EXPLODED, 0);
    }
    throw_skeleton_pieces(world, actor);
}

/// F34. The message hook: the pre-draw message poses the bones from the pieces and is answered 1;
/// every other message is not answered.
#[doc(alias = "func_8080100C_chskeletonexplode")]
pub fn skeleton_on_message<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _data: i32,
) -> i32 {
    if message == Message::PRE_DRAW {
        pose_skeleton(world, actor);
        1
    } else {
        0
    }
}

/// F35. Poses the model's bones from the pieces (each piece's matrix about its pivot), the sections
/// and the light group (faded by the actor's alpha).
#[doc(alias = "func_80800E88_chskeletonexplode")]
pub fn pose_skeleton<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let model = world.actor_model(actor);
    let skeleton = world.skeleton_of_model(model);
    let pieces = world.skeleton_pieces(actor).0.clone();
    let state = world.skeleton_explosion(actor).clone();
    world.pre_draw(actor);
    let instance = model_instance(world, actor);
    world.set_instance_skeleton(instance, &skeleton);
    let list = world.instance_bones(instance);
    let count = world.actors().get(actor).ids.piece_count();
    for (index, piece) in pieces.iter().enumerate().take(count) {
        let bone = i32::from(skeleton.joint_bone_id(index as i32));
        let matrix = piece_matrix(&piece.pivot, &piece.position, &piece.rotation);
        world.set_bone_matrix(list, &skeleton, bone, &matrix);
    }
    world.use_bone_list(list);
    world.set_section_list(state.sections.count, &state.sections.values);
    if state.light_group != 0 {
        let alpha = world.actors().get(actor).alpha;
        world.set_light_group(state.light_group, alpha);
    }
}

/// F36. Sets the range of the speed (no caller in the game).
#[doc(alias = "chskeletonexplode_entrypoint_1")]
pub fn set_skeleton_speed<W: ExploderBounds>(world: &mut W, actor: ActorIndex, min: f32, max: f32) {
    let this = world.actors_mut().get_mut(actor);
    let mut local = SkeletonLocal::read(this);
    local.speed_min = min;
    local.speed_max = max;
    local.write(this);
}

/// F36. Sets the range of the spin (no caller in the game).
#[doc(alias = "chskeletonexplode_entrypoint_2")]
pub fn set_skeleton_spin<W: ExploderBounds>(world: &mut W, actor: ActorIndex, min: f32, max: f32) {
    let this = world.actors_mut().get_mut(actor);
    let mut local = SkeletonLocal::read(this);
    local.spin_min = min;
    local.spin_max = max;
    local.write(this);
}

/// F37. Sets the value of a section and raises the section count to the index. Index 0 is the count
/// itself.
///
/// # Panics
///
/// For an index outside 0 to 59 (the original writes into the sound set and beyond): "skeleton
/// explosion section outside the list".
#[doc(alias = "chskeletonexplode_entrypoint_3")]
pub fn set_skeleton_section<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    index: i32,
    value: i32,
) {
    let sections = &mut world.skeleton_explosion(actor).sections;
    match index {
        0 => sections.count = value,
        1..=59 => sections.values[index as usize - 1] = value,
        _ => panic!("skeleton explosion section outside the list"),
    }
    if sections.count < index {
        sections.count = index;
    }
}

/// F38. Selects the bounce sound set (its low byte).
#[doc(alias = "chskeletonexplode_entrypoint_4")]
pub fn set_skeleton_sound_set<W: ExploderBounds>(world: &mut W, actor: ActorIndex, set: i32) {
    world.skeleton_explosion(actor).sound_set = set as u8;
}

/// F38. Selects the light group (its low byte).
#[doc(alias = "chskeletonexplode_entrypoint_5")]
pub fn set_skeleton_light_group<W: ExploderBounds>(world: &mut W, actor: ActorIndex, group: i32) {
    world.skeleton_explosion(actor).light_group = group as u8;
}

/// The words of a start: the actor's marker, the origin and the two models.
fn start_words<W: ExploderBounds>(
    world: &W,
    actor: ActorIndex,
    origin: &IntVec3,
    models: [i32; 2],
) -> [u32; 6] {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("skeleton explosion: the source has a marker");
    [
        marker_word(marker),
        origin.x as u32,
        origin.y as u32,
        origin.z as u32,
        models[0] as u32,
        models[1] as u32,
    ]
}

/// Queues a start.
fn queue_start<W: ExploderBounds>(world: &mut W, words: [u32; 6]) {
    let hook: DeferredHook<W> = explode_skeleton_later::<W>;
    world.deferred_mut().push(hook, &words);
}

/// The source's model and animation assets (the marker's +0x14 and +0x16).
fn marker_models<W: ExploderBounds>(world: &W, actor: ActorIndex) -> [i32; 2] {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("skeleton explosion: the source has a marker");
    let marker = world.markers().get(marker);
    [i32::from(marker.model), i32::from(marker.animation)]
}

/// F39. Starts an explosion of an actor at a position with two models.
///
/// # Panics
///
/// If a component of the position does not fit an `i32`.
#[doc(alias = "chskeletonexplode_entrypoint_6")]
pub fn explode_skeleton<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    position: &Vec3,
    models: [i32; 2],
) {
    let mut origin = IntVec3::default();
    float_to_int(&mut origin, position);
    let words = start_words(world, actor, &origin, models);
    queue_start(world, words);
}

/// F40. Starts an explosion of an actor at a position, with the actor's own models.
///
/// # Panics
///
/// If a component of the position does not fit an `i32`.
#[doc(alias = "chskeletonexplode_entrypoint_7")]
pub fn explode_skeleton_at<W: ExploderBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    let models = marker_models(world, actor);
    let mut origin = IntVec3::default();
    float_to_int(&mut origin, position);
    let words = start_words(world, actor, &origin, models);
    queue_start(world, words);
}

/// F41. Starts an explosion of an actor at a position of halfwords, with the actor's own models.
#[doc(alias = "chskeletonexplode_entrypoint_8")]
pub fn explode_skeleton_at_short<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    position: &ShortVec3,
) {
    let models = marker_models(world, actor);
    let origin = IntVec3::new(
        i32::from(position.x),
        i32::from(position.y),
        i32::from(position.z),
    );
    let words = start_words(world, actor, &origin, models);
    queue_start(world, words);
}
