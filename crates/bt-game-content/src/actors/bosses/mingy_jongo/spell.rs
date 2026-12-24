//! The homing spell [Mingy Jongo](super) casts (`overlays/ch/evilmumbo.c`, target 2): a bolt with
//! a point light. It flies at the point above the player the boss aims at and turns by a share of
//! the angle each frame; the share fades once its homing time is out, and after two full turns the
//! bolt fades away. A wall or a shot bursts it. With fewer than five parts left the boss's spells
//! turn harder and home longer.
//!
//! | Original | Rust |
//! |---|---|
//! | `chevilmumbo_entrypoint_1` | [`entry`] |
//! | `func_8080300C_chevilmumbo` | [`burst`] |
//! | `func_808030AC_chevilmumbo` | [`update`] |
//! | `func_80803358_chevilmumbo` | [`on_remove`] |
//! | `func_80803388_chevilmumbo` | [`first_update`] |
//! | `func_808034C8_chevilmumbo` | [`on_message`] |
//! | `func_808035A8_chevilmumbo` | [`draw`] |
//!
//! - **The local block is a [`Motion`]**, as the move steps want it. The three words of its anchor
//!   and the vertical speed, which no step of this kind reads, hold the spell's own numbers:
//!   see [`SpellMotion`].
//! - **The light's id has nine bits** (the ids' kind value), as in the original: an id above 511
//!   would name another light (Q-5b5-15).

use super::shared::{MingyPartsWorld, SharedPose, boss_of};
use super::{
    FAST_BELOW, JIGGY, LOOK_RISE, MingyLocal, OVERLAY, data, fetch, mingy, position_of, retry_flag,
    state_of,
};
use crate::actor_ids::MINGY_JONGO_SPELL;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::angle::{pitch_between_points, signed_angle_difference, yaw_between_points};
use bt_core::math::color::IntRgb;
use bt_core::math::quaternion::{Quat, from_euler_degrees_yxz};
use bt_core::math::vec3::{Vec3, set_direction};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{HandlersRef, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

#[cfg(test)]
mod tests;

/// The descriptor of the spell (`D_808044F0_chevilmumbo`).
pub const DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_44F0);

/// The one state in which the spell flies.
const FLYING: u32 = 1;
const SCALE: f32 = 0.4;
const START_SPEED: f32 = 1000.0;
/// How much of its speed it loses in a second.
const SLOWDOWN: f32 = 200.0;
const LIFETIME: f32 = 2.5;
/// How long a spell homes with its full share, and the share of the angle it turns in a frame: of
/// a boss with fewer than five parts, and of one with more.
const HOMING_TIMES: [f32; 2] = [0.5, 0.25];
const TURN_SHARES: [f32; 2] = [0.799_987_8, 0.399_993_9];
/// How far a spell turns in all before it gives up (two full turns).
const MOST_TURNING: f32 = 720.0;
/// Degrees in a second.
const ROLL_SPEED: f32 = 500.0;
/// The radii of the light, for a spell of scale 1.
const LIGHT_RADII: [f32; 2] = [400.0, 1000.0];
const LIGHT_FADE: (f32, i32) = (1.4, 3);
/// The forward step and the wall sweep.
const FLIGHT: MoveSteps = MoveSteps(0x40_0007);
const BURST_PARTICLES: i32 = 12;
/// The glow drawn around the bolt, and its render mode.
const GLOW_MODEL: u16 = 0x69E;
const GLOW_RENDER_MODE: u32 = 2;
/// The bone the roll turns.
const ROLL_BONE: usize = 0x2A;

/// The ROM content of the spell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellData {
    /// `D_80804208_chevilmumbo`: the flight's loop.
    pub flight_sound: SoundDesc,
    /// `D_80804220_chevilmumbo`: the burst.
    pub burst_sound: SoundDesc,
    /// `D_808044A8_chevilmumbo`: the burst's particles.
    pub burst_particles: ParticleScriptRef,
    /// `D_808044E4_chevilmumbo`: the light's colour.
    pub light_colour: IntRgb,
}

/// The spell's own numbers in the words of its [`Motion`] that no move step of the spell reads.
pub trait SpellMotion {
    /// The bolt's roll in degrees (the anchor's x).
    fn roll(&mut self) -> &mut f32;
    /// How far it has turned so far, in degrees (the anchor's y).
    fn turned(&mut self) -> &mut f32;
    /// The time it still homes with its full share (the anchor's z).
    fn homing_time(&mut self) -> &mut f32;
    /// The share of the angle to its target it turns in a frame (the vertical speed).
    fn turn_share(&mut self) -> &mut f32;
}

impl SpellMotion for Motion {
    fn roll(&mut self) -> &mut f32 {
        &mut self.anchor.x
    }

    fn turned(&mut self) -> &mut f32 {
        &mut self.anchor.y
    }

    fn homing_time(&mut self) -> &mut f32 {
        &mut self.anchor.z
    }

    fn turn_share(&mut self) -> &mut f32 {
        &mut self.vertical
    }
}

/// The spell's light; `None` while the nine bits hold 0.
fn light_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<LightId> {
    let id = world.actors().get(actor).ids.kind_value();
    (id != 0).then(|| LightId(id.cast_signed()))
}

/// Keeps the low nine bits of a light's id.
fn set_light<W: ActorWorld>(world: &mut W, actor: ActorIndex, id: i32) {
    let this = world.actors_mut().get_mut(actor);
    this.ids.set_kind_value(id.cast_unsigned());
}

/// The point the spell flies at: above the target of its boss.
fn target_of<W: ActorWorld>(world: &W, boss: ActorIndex) -> Vec3 {
    let mut target = local::<W, MingyLocal>(world, boss).target;
    target.y += LOOK_RISE;
    target
}

/// The spell bursts: its light fades, sparks fly, and it is gone.
///
/// # Panics
///
/// If the spell has no marker.
#[doc(alias = "func_8080300C_chevilmumbo")]
pub fn burst<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(light) = light_of(world, actor) {
        let (duration, flags) = LIGHT_FADE;
        let left = world.fade_out_light(light, duration, flags);
        set_light(world, actor, left);
    }
    let position = position_of(world, actor);
    let SpellData {
        burst_sound,
        burst_particles,
        ..
    } = data(world).spell;
    world.create_from_script(
        &position,
        Some(&position),
        1.0,
        BURST_PARTICLES,
        burst_particles,
    );
    world.play_one_shot(actor, Some(&position), burst_sound);
    set_collidable(world, actor, false);
    world.framework_mut().mark_for_deletion(actor);
}

/// A frame of the flight: the light follows, the bolt turns to its target while the jiggy is still
/// to be won, moves, and ends at a wall or when its time is out.
///
/// # Panics
///
/// If the spell has no boss, and as [`burst`].
#[doc(alias = "func_808030AC_chevilmumbo")]
pub fn update<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let boss = boss_of(world, actor);
    fetch(world, boss);
    let position = position_of(world, actor);
    let SpellData {
        flight_sound,
        light_colour,
        ..
    } = data(world).spell;
    world.update_loop_sound(actor, &position, true, flight_sound);
    *local_mut::<W, Motion>(world, actor).roll() += delta * ROLL_SPEED;
    if state_of(world, actor) != FLYING {
        return;
    }
    let light = LightId(world.actors().get(actor).ids.kind_value().cast_signed());
    let scale = world.actors().get(actor).scale;
    let [inner, outer] = LIGHT_RADII.map(|radius| scale * radius);
    world.set_light_radii_pair(light, inner, outer);
    world.set_light_colour(light, &light_colour);
    world.set_light_position(light, &position);
    if !world.is_spawned(JIGGY) {
        turn_to_target(world, actor, boss, delta);
    }
    let rotation = world.actors().get(actor).rotation;
    let mut motion = *local::<W, Motion>(world, actor);
    let speed = motion.speed;
    set_direction(&mut motion.velocity, rotation.x, rotation.y, speed);
    let moved = world.move_actor(actor, &mut motion, FLIGHT);
    *local_mut::<W, Motion>(world, actor) = motion;
    if moved.any(MoveResult::HIT_WALL) {
        burst(world, actor);
    }
    local_mut::<W, Motion>(world, actor).speed -= SLOWDOWN * delta;
    let this = world.actors_mut().get_mut(actor);
    if this.timer > 0.0 {
        this.timer -= delta;
    } else {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// Turns the bolt by its share of the angle to the target; one that has turned too far fades away.
fn turn_to_target<W: MingyPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    boss: ActorIndex,
    delta: f32,
) {
    let target = target_of(world, boss);
    let mut motion = *local::<W, Motion>(world, actor);
    let share = *motion.turn_share();
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = yaw_between_points(&this.position, &target);
    this.target_pitch = pitch_between_points(&this.position, &target);
    let turn = share * signed_angle_difference(this.target_yaw, this.rotation.y);
    this.rotation.y += turn;
    this.rotation.x += signed_angle_difference(this.target_pitch, this.rotation.x) * share;
    if !this.presentation.fading() {
        *motion.turned() += if turn > 0.0 { turn } else { -turn };
        if *motion.turned() > MOST_TURNING {
            this.start_fade_out_and_delete();
        }
    }
    if *motion.homing_time() > 0.0 {
        *motion.homing_time() -= delta;
    } else {
        *motion.turn_share() *= 0.5;
    }
    *local_mut::<W, Motion>(world, actor) = motion;
}

/// The removal: a light that is still the spell's is freed.
#[doc(alias = "func_80803358_chevilmumbo")]
pub fn on_remove<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(light) = light_of(world, actor) {
        world.free_light(light);
    }
}

/// The first update: the spell gets its light, its speed and its time, and looks at its target.
///
/// # Panics
///
/// If the spell has no boss.
#[doc(alias = "func_80803388_chevilmumbo")]
pub fn first_update<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    fetch(world, boss);
    let strength = usize::from(mingy(world, boss).health >= FAST_BELOW);
    let light = world.allocate_light();
    set_light(world, actor, light.0);
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = START_SPEED;
    *motion.homing_time() = HOMING_TIMES[strength];
    *motion.turn_share() = TURN_SHARES[strength];
    let target = target_of(world, boss);
    let this = world.actors_mut().get_mut(actor);
    this.scale = SCALE;
    this.timer = LIFETIME;
    this.rotation.y = yaw_between_points(&this.position, &target);
    this.rotation.x = pitch_between_points(&this.position, &target);
}

/// Answers a shot (the spell bursts), the question whether it can be seen (2 in a retry of the
/// fight, else 1) and the pre-draw (the bolt rolls).
///
/// # Panics
///
/// If the spell has no boss when it is asked, and as [`burst`].
#[doc(alias = "func_808034C8_chevilmumbo")]
pub fn on_message<W: MingyPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => burst(world, actor),
        Message::VISIBILITY_QUERY => {
            let boss = boss_of(world, actor);
            return if retry_flag(world, boss) { 2 } else { 1 };
        }
        Message::PRE_DRAW => {
            let pose: SharedPose = world.identity_pose();
            world.standard_pre_draw(actor);
            world.set_bone_matrix_variant(pose);
            let roll = *local_mut::<W, Motion>(world, actor).roll();
            let mut rotation = Quat::IDENTITY;
            from_euler_degrees_yxz(&mut rotation, &Vec3::new(roll, 0.0, 0.0));
            world.set_pose_rotation(pose, ROLL_BONE, &rotation);
        }
        _ => return 0,
    }
    1
}

/// Draws the glow and the bolt, both with the pitch turned round.
#[doc(alias = "func_808035A8_chevilmumbo")]
pub fn draw<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    negate_pitch(world, actor);
    world.set_draw_distance_of(actor);
    world.set_render_mode(GLOW_RENDER_MODE);
    let model = world.cached_asset(GLOW_MODEL);
    let this = world.actors().get(actor);
    let (position, rotation, scale) = (this.position, this.rotation, this.scale);
    world.draw_model(list, Some(&position), Some(&rotation), scale, None, model);
    world.draw_with_message_setup(actor, list);
    negate_pitch(world, actor);
}

fn negate_pitch<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    rotation.x = -rotation.x;
}

/// The descriptor's second update: the path follower (`func_80105834`).
fn follow_path_hook<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The descriptor's hooks: those of this module, the path follower and the damageable handlers.
pub fn info<W: MingyPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: MINGY_JONGO_SPELL,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the spell: the descriptor and the hooks.
#[doc(alias = "chevilmumbo_entrypoint_1")]
pub fn entry<W: MingyPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
