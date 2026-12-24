//! The fireball, or ball of ice, that a [dragon brother](super) spits (`ch/dragonbrothers.c`, actor
//! 0x379): it flies straight at where the player was when it was spat, spinning, with a trail, and
//! bursts on what it hits.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdragonbrothers_entrypoint_2` | [`entry`] |
//! | `func_80803F4C_chdragonbrothers` | [`first_update`] |
//! | `func_808040A0_chdragonbrothers` | [`on_remove`] |
//! | `func_808040A8_chdragonbrothers` | [`update`] |
//! | `func_80804318_chdragonbrothers` | [`draw`] |
//! | `func_80804350_chdragonbrothers` | [`on_message`] |
//!
//! \[O1\] The spin is added to the rotation as it is, once in a frame: the original also scales it by
//! the frame's time, into a vector it never reads (dropped, O5).

use super::shared::{DragonPartsServices, dragon_of, random_spin, spin, take_brother_from_map};
use super::{
    FIREBALL, FIRST_PLACEMENT, KNOCK_BACK, OVERLAY, argument_marker, dragon, is_hard, is_ice,
    marker, position, state,
};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::angle::pitch_between_points;
use bt_core::math::vec3::{Vec3, add, add_assign, scale_into, set_direction_from_angles};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::camera::shakes::ShakeAxis;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;

/// Where the descriptor lies: `D_808058A8_chdragonbrothers`.
pub const FIREBALL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_58A8);

/// The only state in which it flies.
const FLYING: AnimationIndex = AnimationIndex(1);
/// The model of the ball of ice (the actor's own is the fireball's).
const ICE_MODEL: u16 = 0x814;
/// The speed, and that of the harder fight, in units per second.
const SPEED: f32 = 4000.0;
const HARD_SPEED: f32 = 6000.0;
/// How far above the player's position it aims.
const AIM_RISE: f32 = 30.0;
/// The height below which it fades: it has missed the arena.
const LOST_BELOW: f32 = -400.0;
/// When the trail begins, and when the ball is heard, in seconds of its flight.
const TRAIL_FROM: f32 = 0.25;
const HEARD_FROM: f32 = 0.3;
const SHAKE_AMPLITUDE: f32 = 100.0;
const SHAKE_DECAY: f32 = 0.85;
const BURST_PARTICLES: i32 = 6;
/// The part that the drawn model shows, and the pieces' section with what it shows of it.
const DRAWN_PART: i32 = 1;
const PIECES_SECTION: i32 = 1;
const PIECES_SHOWN: i32 = 2;
/// The sound of the pieces on the ground.
const PIECES_SOUND: i32 = 6;

/// The ROM content of the fireball.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FireballData {
    /// The fire dragon's ball: `D_80805448`, `D_80805460`, `D_808057A8` and `D_80805870`.
    pub fire: BallData,
    /// The ice dragon's: `D_80805794`, `D_80805474`, `D_808057E0` and `D_80805840`.
    pub ice: BallData,
    /// The second script of the ice's trail (`D_80805810`).
    pub ice_flakes: ParticleScriptRef,
}

/// The sounds and the particles of one brother's ball.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BallData {
    pub impact_sound: SoundDesc,
    pub flight_sound: SoundDesc,
    pub trail: ParticleScriptRef,
    pub burst: ParticleScriptRef,
}

/// The fireball's descriptor.
pub fn info<W: DragonPartsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FIREBALL,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::CONTACT_ONLY),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the fireball.
#[doc(alias = "chdragonbrothers_entrypoint_2")]
pub fn entry<W: DragonPartsServices>() -> KindEntry<W> {
    KindEntry {
        data: FIREBALL_DATA,
        info: info::<W>,
    }
}

/// The ball of the fireball's brother.
fn ball_data<W: DragonPartsServices>(world: &W, actor: ActorIndex) -> BallData {
    let data = &world.content().bosses.dragon_brothers.fireball;
    if is_ice(world, actor) {
        data.ice
    } else {
        data.fire
    }
}

/// Aims the ball at the player: the dragon has turned it already, the pitch is its own.
#[doc(alias = "func_80803F4C_chdragonbrothers")]
pub fn first_update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let player = dragon(world, dragon_of(world, actor)).target_player;
    let behaviour = &mut world.actors_mut().get_mut(actor).behaviour;
    behaviour.set_placement_value(behaviour.placement_value().wrapping_sub(FIRST_PLACEMENT));

    let mut target = world.player_position(player);
    target.y += AIM_RISE;
    let speed = if is_hard(world, actor) {
        HARD_SPEED
    } else {
        SPEED
    };
    let this = world.actors_mut().get_mut(actor);
    this.rotation.x = pitch_between_points(&this.position, &target);
    let rotation = this.rotation;
    let motion = local_mut::<W, Motion>(world, actor);
    set_direction_from_angles(&mut motion.velocity, &rotation, speed);

    take_brother_from_map(world, actor);
    if is_ice(world, actor) {
        let marker = marker(world, actor);
        let animation = world.markers().get(marker).animation;
        world.set_model_keeping_animation(actor, ICE_MODEL, animation);
    }
    let random = random_spin(world);
    *spin(local_mut(world, actor)) = random;
}

/// The removal: nothing to do.
#[doc(alias = "func_808040A0_chdragonbrothers")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// A frame of the flight.
#[doc(alias = "func_808040A8_chdragonbrothers")]
pub fn update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    world.actors_mut().get_mut(actor).timer += delta;
    if state(world, actor) != FLYING {
        return;
    }
    fly(world, actor, delta);
    let mut motion = *local::<W, Motion>(world, actor);
    let this = world.actors_mut().get_mut(actor);
    add_assign(&mut this.rotation, spin(&mut motion));
    if this.timer > TRAIL_FROM {
        leave_trail(world, actor);
    }
}

/// Moves the ball on, up to what it hits: there it bursts. Far below the arena it fades.
fn fly<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let start = position(world, actor);
    let velocity = local::<W, Motion>(world, actor).velocity;
    let mut step = Vec3::default();
    scale_into(&mut step, &velocity, delta);
    let mut next = Vec3::default();
    add(&mut next, &start, &step);
    let hit = world.segment_hit(&start, &mut next, &mut Vec3::default(), SurfaceFlags::WATER);
    let this = world.actors_mut().get_mut(actor);
    this.position = next;
    if hit.is_none() {
        if next.y < LOST_BELOW {
            this.start_fade_out_and_delete();
        }
        return;
    }
    world.explode(actor, Some(&next), ExploderOptions::REMOVE_SOURCE);
    world.start_shake_at(ShakeAxis::FORWARDS, SHAKE_AMPLITUDE, SHAKE_DECAY, &next);
    let sound = ball_data(world, actor).impact_sound;
    let heard_from = (!is_ice(world, actor)).then_some(&next);
    world.play_one_shot(actor, heard_from, sound);
}

/// The particles behind the ball, and once the sound of its flight.
fn leave_trail<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let ball = ball_data(world, actor);
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    world.create_from_script(&position, None, scale, 1, ball.trail);
    if is_ice(world, actor) {
        let flakes = world.content().bosses.dragon_brothers.fireball.ice_flakes;
        world.create_from_script(&position, None, scale, 2, flakes);
    }
    let this = world.actors().get(actor);
    if !this.lifecycle.kind_latch() && this.timer > HEARD_FROM {
        world.play_one_shot(actor, Some(&position), ball.flight_sound);
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(true);
    }
}

/// Draws the ball.
#[doc(alias = "func_80804318_chdragonbrothers")]
pub fn draw<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_part_selector(DRAWN_PART, 1);
    world.set_standard_draw(actor, list);
}

/// Dresses the pieces of its explosion, and throws a player back whom it touches.
#[doc(alias = "func_80804350_chdragonbrothers")]
pub fn on_message<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SKELETON_EXPLODED | Message::EXPLODED => dress_pieces(world, actor),
        Message::TOUCHED => {
            let toucher = argument_marker(argument);
            if world.markers().get(toucher).packed.kind() == 0 {
                let player = world.main_player();
                world.send_interrupt(player, KNOCK_BACK);
            }
        }
        _ => return 0,
    }
    1
}

/// Gives the pieces of the burst ball their look, their sound and their dust, and adds smoke.
///
/// # Panics
///
/// If the reply register does not name the exploder.
fn dress_pieces<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let Some(ReplyRef::Marker(exploder)) = world.replies().pointer() else {
        panic!("the reply register names the fireball's exploder");
    };
    let exploder = world.actors().of_marker(world.markers(), exploder);
    let dust = DustKind(if is_ice(world, actor) { 2 } else { 4 });
    world.set_exploder_section(exploder, PIECES_SECTION, PIECES_SHOWN);
    world.set_exploder_impact_sound(exploder, PIECES_SOUND);
    world.set_exploder_dust(exploder, dust, 1.0);
    let burst = ball_data(world, actor).burst;
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    world.create_from_script(&position, Some(&position), scale, BURST_PARTICLES, burst);
}

#[cfg(test)]
mod tests;
