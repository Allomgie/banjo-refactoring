//! `subsystems::effects::exploder::pieces` (`overlays/ch/exploder.c`; plan `4d/l5/exploders.md`, F5 to
//! F14): the exploder's pieces: posing the model's bones from them, moving them, the impact sound and
//! dust of a bounce, and making and throwing them.
//!
//! | Original | Item |
//! |---|---|
//! | `func_80800154_chexploder` | [`pose_exploder`] (with [`piece_matrix`]) |
//! | `func_808002FC_chexploder` | [`move_pieces`] (with `bounce_piece`) |
//! | `func_8080067C_chexploder` | [`impact_sound`] |
//! | `func_80800834_chexploder` | [`impact_dust`] |
//! | `func_80800A18_chexploder` | [`set_defaults`] |
//! | `func_80800AC8_chexploder` | [`pieces_from_pose`] (with [`activate_piece`]) |
//! | `func_80800D7C_chexploder` | [`pieces_from_skeleton`] (the source it does not read is dropped) |
//! | `func_80800F74_chexploder` | [`throw_pieces`] (the source it does not read is dropped) |
//! | `func_808010E0_chexploder` | [`apply_options`] |
//! | `func_80801188_chexploder` | [`mark_model_options`] (the third argument it does not read is dropped) |
//!
//! - **\[E\]** A piece is copied out of its block for the step and written back when the step is over:
//!   the impact sound and the dust fetch the head again as the original does, and no service reads the
//!   pieces' block.
//! - **\[E\]** [`throw_pieces`] sets the length twice, as the original does: the second call rescales
//!   the already rescaled vector and can differ from the first in the last bit.
//! - **\[G\]** A model instance that is not there (the original reads the marker's halfword of a marker
//!   without one) panics "exploder: the actor has no model instance"; an impact sound outside the table
//!   "exploder impact sound outside the table"; a source that has no animation where one is asked
//!   "exploder: the source has no animation"; a bone without a matrix "exploder: a piece's bone has no
//!   matrix". The conversions of the radius, the throw and the spin go through `truncate_to_i32`.

use super::ExploderBounds;
use super::api::set_exploder_section;
use super::kind::{DustKind, ExploderOptions, ExploderPiece};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::BoneMatricesId;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{Mat4, euler_angles_degrees};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{
    self, Vec3, add_assign, distance_squared, length, length_squared, reflect, rotate_xyz,
    scale_assign, scale_into, set_direction_from_angles, set_length,
};

/// The distance from the actor beyond which a piece is dropped, squared.
const REACH_SQUARED: f32 = 12_250_000.0;
/// The speed a bouncing piece keeps.
const BOUNCE_KEEP: f32 = 0.35;
/// The bounce speed (over two frames) below which a piece settles.
const SETTLE_SPEED: f32 = 10.0;
/// The time since the last impact sound below which no new one plays.
const SOUND_GAP: f32 = 0.1;
/// The factor of the impact table's pitches (1/256).
const PITCH_UNIT: f32 = 0.003_906_25;
/// The volume a bounce lowers the impact sound by.
const VOLUME_STEP: i32 = 4000;
/// The speed squared below which a piece raises no dust.
const DUST_SPEED_SQUARED: f32 = 90_000.0;
/// A piece raises dust for its first bounces only.
const DUST_BOUNCES: u8 = 3;
/// The emitter slot of the dust.
const DUST_SLOT: i32 = 0x18;
/// The speed a piece is thrown from the centre with, before the random throw.
const START_SPEED: f32 = 1000.0;
/// The time the sound timer starts at (no sound until the first impact).
const FIRST_SOUND_TIMER: f32 = 1e10;
/// The bone whose piece is thrown only by an option.
const OPTIONAL_BONE: u8 = 3;
/// The shake the camera gets (the code's values).
const SHAKE_AMPLITUDE: f32 = 30.0;
/// How fast the shake decays.
const SHAKE_DECAY: f32 = 0.9;
/// The rumble's intensity and duration.
const RUMBLE: (f32, f32) = (3.0, 0.25);

/// The matrix of a piece: its rest point as the centre, moved by the position, turned by the rotation
/// (pitch, yaw, roll), moved back (helper of `func_80800154_chexploder` and
/// `func_80800E88_chskeletonexplode`).
pub fn piece_matrix(rest: &Vec3, position: &Vec3, rotation: &Vec3) -> Mat4 {
    let mut stack = MatrixStack::new();
    stack.reset_to_identity();
    stack.translate(rest.x, rest.y, rest.z);
    stack.translate(position.x, position.y, position.z);
    stack.rotate_yaw_pitch_roll(rotation.x, rotation.y, rotation.z);
    stack.translate(-rest.x, -rest.y, -rest.z);
    let mut matrix = Mat4::default();
    stack.get(&mut matrix);
    matrix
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
        .expect("exploder: the actor has no model instance");
    world
        .markers()
        .get(marker)
        .bone_matrices
        .expect("exploder: the actor has no model instance")
}

/// F5. Poses the model's bones from the pieces: one matrix per piece (the piece's position scaled
/// back by the actor's scale), then the sections' shown states.
#[doc(alias = "func_80800154_chexploder")]
pub fn pose_exploder<W: ExploderBounds>(world: &mut W, actor: ActorIndex, model: i32) {
    let skeleton = world.skeleton_of_model(model);
    let pieces = world.exploder_pieces(actor).0.clone();
    let sections = world.exploder_head(actor).sections.clone();
    world.pre_draw(actor);
    let instance = model_instance(world, actor);
    world.set_instance_skeleton(instance, &skeleton);
    let list = world.instance_bones(instance);
    let inverse_scale = 1.0 / world.actors().get(actor).scale;
    for piece in &pieces {
        let position = Vec3::new(
            piece.position.x * inverse_scale,
            piece.position.y * inverse_scale,
            piece.position.z * inverse_scale,
        );
        let matrix = piece_matrix(&piece.rest, &position, &piece.rotation);
        world.set_bone_matrix(list, &skeleton, i32::from(piece.bone), &matrix);
    }
    world.use_bone_list(list);
    for index in 1..=i32::from(sections.count) {
        let shown = sections
            .shown
            .get(index as usize - 1)
            .expect("exploder section outside the list");
        world.set_section(index, *shown);
    }
}

/// F6. Moves the pieces for a frame (spin, gravity, the look-ahead cast against the map on the
/// piece's parity frame, the bounce, the step) and returns how many are still active.
#[doc(alias = "func_808002FC_chexploder")]
pub fn move_pieces<W: ExploderBounds>(world: &mut W, actor: ActorIndex) -> i32 {
    let delta = world.frame_delta();
    let parity = world.frame_parity(1);
    let head = world.exploder_head(actor);
    head.sound_timer += delta;
    let (radius, max_bounces) = (head.radius, head.max_bounces);
    let count = world.exploder_pieces(actor).0.len();
    let (scale, position, filter) = {
        let this = world.actors().get(actor);
        (this.scale, this.position, this.collision_filter)
    };
    let mut alive = 0;
    for index in 0..count {
        let mut piece = world.exploder_pieces(actor).0[index];
        if !piece.active {
            continue;
        }
        piece.rotation.x += f32::from(piece.spin[0]) * delta;
        piece.rotation.z += f32::from(piece.spin[1]) * delta;
        piece.velocity.y += delta * f32::from(piece.gravity);
        let mut lookahead = Vec3::ZERO;
        scale_into(&mut lookahead, &piece.velocity, 2.0 * delta);
        let mut step = Vec3::ZERO;
        scale_into(&mut step, &piece.velocity, delta);
        let mut point = Vec3::ZERO;
        scale_into(&mut point, &piece.rest, scale);
        add_assign(&mut point, &piece.position);
        add_assign(&mut point, &position);
        let ray_from = point;
        let mut ray_to = point;
        add_assign(&mut ray_to, &lookahead);
        if distance_squared(&ray_to, &position) > REACH_SQUARED {
            piece.active = false;
        } else {
            let settled = !piece.no_collide
                && bounce_piece(
                    world,
                    &mut piece,
                    (index, parity),
                    (&ray_from, &ray_to),
                    (filter, radius, max_bounces, delta),
                    actor,
                );
            if settled {
                piece.active = false;
            } else {
                add_assign(&mut piece.position, &step);
                impact_dust(world, actor, &piece, &ray_to);
                alive += 1;
            }
        }
        world.exploder_pieces(actor).0[index] = piece;
    }
    alive
}

/// Casts the piece's look-ahead on its parity frame and bounces it off what it hits (helper of
/// `func_808002FC_chexploder`): `true` when the piece settles (it bounced too often or too slowly).
fn bounce_piece<W: ExploderBounds>(
    world: &mut W,
    piece: &mut ExploderPiece,
    (index, parity): (usize, i32),
    (ray_from, ray_to): (&Vec3, &Vec3),
    (filter, radius, max_bounces, delta): (u32, i16, i16, f32),
    actor: ActorIndex,
) -> bool {
    let hit = if parity == (index & 1) as i32 {
        world.sphere_cast(ray_from, ray_to, filter, f32::from(radius))
    } else {
        None
    };
    match hit {
        Some(normal) => {
            if piece.can_bounce {
                let speed = length(&piece.velocity);
                let incoming = piece.velocity;
                reflect(&mut piece.velocity, &incoming, &normal);
                set_length(&mut piece.velocity, speed * BOUNCE_KEEP);
                for spin in &mut piece.spin {
                    let kept = truncate_to_i32(f32::from(*spin) * BOUNCE_KEEP);
                    *spin = kept as i16;
                }
                piece.bounces = piece.bounces.wrapping_add(1);
                if i32::from(max_bounces) < i32::from(piece.bounces)
                    || 2.0 * (delta * speed) < SETTLE_SPEED
                {
                    return true;
                }
                impact_sound(world, actor, piece, ray_to);
            }
        }
        None => {
            if !piece.can_bounce {
                piece.can_bounce = true;
            }
        }
    }
    false
}

/// F7. Plays the impact sound of a bounce: at most every tenth of a second, from the head's table row,
/// with a random pitch that falls with each bounce and a volume that does too.
///
/// # Panics
///
/// If the head's sound names a row past the table ("exploder impact sound outside the table").
#[doc(alias = "func_8080067C_chexploder")]
pub fn impact_sound<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    piece: &ExploderPiece,
    point: &Vec3,
) {
    let head = world.exploder_head(actor).clone();
    // A timer that is NaN does not pass this test as "less" and so plays.
    if head.sound_timer < SOUND_GAP {
        return;
    }
    if head.impact_sound != 0 && !head.muted {
        let row = head
            .impact_row()
            .and_then(|row| world.impact_sound_row(row))
            .expect("exploder impact sound outside the table");
        let pitch = world.random_between(
            f32::from(row.pitch_min) * PITCH_UNIT,
            f32::from(row.pitch_max) * PITCH_UNIT,
        );
        let step = f32::from(row.pitch_step) * PITCH_UNIT;
        let bounces = i32::from(piece.bounces);
        world.set_default_sound(i32::from(row.sound));
        world.set_default_pitch(pitch - (f32::from(piece.bounces) - 1.0) * step);
        world.set_default_volume(i32::from(row.volume) - bounces * VOLUME_STEP + VOLUME_STEP);
        let positional = (world.actors().get(actor).territory.0 & 1) as i32;
        world.play_impact_sound(positional, point);
        if head.options.has(ExploderOptions::ONE_IMPACT_SOUND) {
            world.exploder_head(actor).muted = true;
        }
    }
    world.exploder_head(actor).sound_timer = 0.0;
}

/// F8. Raises the dust of a piece that has bounced fewer than three times and is fast enough: the
/// common script and the dust kind's own, at the point.
#[doc(alias = "func_80800834_chexploder")]
pub fn impact_dust<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    piece: &ExploderPiece,
    point: &Vec3,
) {
    let head = world.exploder_head(actor);
    let (kind, scale) = (head.dust_kind, head.dust_scale);
    let speed_squared = length_squared(&piece.velocity);
    if piece.bounces < DUST_BOUNCES
        && (speed_squared >= DUST_SPEED_SQUARED || speed_squared.is_nan())
        && let DustKind(1..=4) = kind
    {
        let emitter = world.dust_emitter(DUST_SLOT);
        world.run_dust_script(emitter, point, scale, 0);
        world.run_dust_script(emitter, point, scale, kind.0);
    }
}

/// F9. Gives the head its defaults (the ranges, the radius from the actor's scale, four bounces, no
/// sound, no dust) and sections 1 (hidden) and 2 (shown).
#[doc(alias = "func_80800A18_chexploder")]
pub fn set_defaults<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let scale = world.actors().get(actor).scale;
    let head = world.exploder_head(actor);
    head.speed_range = [0x320, 0x3E8];
    head.spin_range = [0xC8, 0x12C];
    head.gravity_range = [-0x41A, -0x3B6];
    let radius = truncate_to_i32(scale * 30.0);
    head.radius = radius as i16;
    head.max_bounces = 4;
    head.sections.count = 0;
    head.impact_sound = 0;
    head.dust_kind = DustKind::NONE;
    head.dust_scale = 1.0;
    set_exploder_section(world, actor, 1, 0);
    set_exploder_section(world, actor, 2, 1);
}

/// Sets a made piece's activity (helper of `func_80800AC8_chexploder` and `func_80800D7C_chexploder`):
/// no collision by option; bone 3's piece moves only by option, every other piece does.
pub fn activate_piece(piece: &mut ExploderPiece, options: ExploderOptions) {
    if options.has(ExploderOptions::NO_COLLIDE) {
        piece.no_collide = true;
    }
    piece.active = match piece.bone {
        OPTIONAL_BONE => options.has(ExploderOptions::KEEP_BONE_3),
        _ => true,
    };
}

/// F10. Makes one piece per bone from the source's animated pose: the pose goes onto the exploder's
/// model instance, each piece takes its bone's rotation and (after the pose is applied again) its rest
/// point, and starts at the centre's side of it with a velocity away from the centre.
///
/// # Panics
///
/// If the marker has no model instance, the source no animation, or a bone no matrix.
#[doc(alias = "func_80800AC8_chexploder")]
pub fn pieces_from_pose<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    source: ActorIndex,
    centre: &Vec3,
    options: ExploderOptions,
) {
    let model = world.actor_model(actor);
    let skeleton = world.skeleton_of_model(model);
    let animation = world
        .animation_of(source)
        .expect("exploder: the source has no animation");
    let instance = model_instance(world, actor);
    let pose = world.pose_of(animation);
    world.copy_pose_to_instance(instance, &skeleton, pose);
    let count = world.instance_bone_count(instance);
    let count = usize::try_from(count).unwrap_or(0);
    world.resize_exploder_pieces(actor, count);
    let list = world.instance_bones(instance);
    for index in 0..count {
        let bone = skeleton.joint_bone_id(index as i32) as u8;
        let matrix = world
            .bone_matrix(list, &skeleton, i32::from(bone))
            .expect("exploder: a piece's bone has no matrix");
        let piece = &mut world.exploder_pieces(actor).0[index];
        piece.bone = bone;
        euler_angles_degrees(&mut piece.rotation, &matrix);
    }
    let pose = world.pose_of(animation);
    world.apply_pose_to_instance(instance, &skeleton, pose);
    let list = world.instance_bones(instance);
    let (rotation, scale, position) = {
        let this = world.actors().get(actor);
        (this.rotation, this.scale, this.position)
    };
    for index in 0..count {
        let bone = world.exploder_pieces(actor).0[index].bone;
        let found = world.bone_position(list, &skeleton, i32::from(bone));
        let piece = &mut world.exploder_pieces(actor).0[index];
        if let Some(rest) = found {
            piece.rest = rest;
        }
        let mut point = Vec3::ZERO;
        rotate_xyz(
            &mut point,
            &rotation,
            piece.rest.x,
            piece.rest.y,
            piece.rest.z,
        );
        scale_assign(&mut point, scale);
        add_assign(&mut point, &position);
        let mut angles = Vec3::ZERO;
        pitch_and_yaw_between_points(centre, &point, &mut angles);
        piece.position = Vec3::ZERO;
        set_direction_from_angles(&mut piece.velocity, &angles, START_SPEED);
        activate_piece(piece, options);
    }
    finish_pieces(world, actor);
}

/// The end of both piece makers: the sound timer starts at its "no sound yet" value, and the actor's
/// own rotation goes (the pieces carry it).
fn finish_pieces<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    world.exploder_head(actor).sound_timer = FIRST_SOUND_TIMER;
    world.actors_mut().get_mut(actor).rotation = Vec3::ZERO;
}

/// F11. Makes one piece per bone from the skeleton's rest pose: the rest point from the skeleton, the
/// velocity away from the centre, the rotation the actor's yaw.
///
/// The original takes the source and does not read it; the port drops it.
#[doc(alias = "func_80800D7C_chexploder")]
pub fn pieces_from_skeleton<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    centre: &Vec3,
    options: ExploderOptions,
) {
    let model = world.actor_model(actor);
    let skeleton = world.skeleton_of_model(model);
    let count = usize::try_from(skeleton.bone_count()).unwrap_or(0);
    world.resize_exploder_pieces(actor, count);
    let (position, yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    for index in 0..count {
        let piece = &mut world.exploder_pieces(actor).0[index];
        piece.bone = skeleton.joint_bone_id(index as i32) as u8;
        // A bone without a joint gives the zero vector (the original zeroes the output).
        let [x, y, z] = skeleton
            .joint_position(i32::from(piece.bone))
            .unwrap_or_default();
        piece.rest = Vec3::new(x, y, z);
        piece.position = Vec3::ZERO;
        let mut point = Vec3::ZERO;
        vec3::add(&mut point, &piece.rest, &position);
        let mut angles = Vec3::ZERO;
        pitch_and_yaw_between_points(centre, &point, &mut angles);
        set_direction_from_angles(&mut piece.velocity, &angles, START_SPEED);
        piece.rotation = Vec3::new(0.0, yaw, 0.0);
        activate_piece(piece, options);
    }
    finish_pieces(world, actor);
}

/// F12. Throws every active piece: a random speed (the velocity keeps its direction), gravity and the
/// two spins, four draws a piece in that order.
#[doc(alias = "func_80800F74_chexploder")]
pub fn throw_pieces<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let head = world.exploder_head(actor).clone();
    let count = world.exploder_pieces(actor).0.len();
    for index in 0..count {
        if !world.exploder_pieces(actor).0[index].active {
            continue;
        }
        let speed = world.random_between(
            f32::from(head.speed_range[0]),
            f32::from(head.speed_range[1]),
        );
        let gravity = world.random_between(
            f32::from(head.gravity_range[0]),
            f32::from(head.gravity_range[1]),
        );
        let spin_x =
            world.random_between(f32::from(head.spin_range[0]), f32::from(head.spin_range[1]));
        let spin_z =
            world.random_between(f32::from(head.spin_range[0]), f32::from(head.spin_range[1]));
        let piece = &mut world.exploder_pieces(actor).0[index];
        // The original sets the length twice; the second rounding can differ in the last bit.
        set_length(&mut piece.velocity, speed);
        set_length(&mut piece.velocity, speed);
        piece.gravity = truncate_to_i32(gravity) as i16;
        piece.spin = [
            truncate_to_i32(spin_x) as i16,
            truncate_to_i32(spin_z) as i16,
        ];
    }
}

/// F13. Applies the options that act outside the exploder: the camera shake (2), the rumble (1), the
/// removal of the source (8, with a source) and the clearing of the actor's lifecycle bit 16 (0x40).
#[doc(alias = "func_808010E0_chexploder")]
pub fn apply_options<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    source: Option<ActorIndex>,
    options: ExploderOptions,
) {
    if options.has(ExploderOptions::SHAKE) {
        let position = world.actors().get(actor).position;
        world.start_shake_at(SHAKE_AMPLITUDE, SHAKE_DECAY, &position);
    }
    if options.has(ExploderOptions::RUMBLE) {
        world.start_rumble(0, RUMBLE.0, RUMBLE.1);
    }
    if let Some(source) = source
        && options.has(ExploderOptions::REMOVE_SOURCE)
    {
        world.remove_actor(source);
    }
    if options.has(ExploderOptions::CLEAR_SOURCE_BIT) {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_visible(false);
    }
}

/// F14. A model with the property the exploder tests gets the alternative update and loses the
/// single buffer (territory bit 24 set, bit 21 cleared).
#[doc(alias = "func_80801188_chexploder")]
pub fn mark_model_options<W: ExploderBounds>(world: &mut W, actor: ActorIndex, model: i32) {
    if world.model_has_flag(model) {
        let territory = &mut world.actors_mut().get_mut(actor).territory;
        territory.0 |= 1 << 24;
        territory.0 &= !(1 << 21);
    }
}
