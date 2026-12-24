//! Terry on the way up to her nest (TU `ch/phlegm.c`, overlay `chphlegm`, its third kind, actor
//! 0x3A0): unseen, she warns the player off and spits [goo](super::phlegm) at who goes on.
//!
//! The kind draws nothing. While the player stands on ground that is marked for it, a goo ball
//! falls out of the sky at the player every few seconds.
//!
//! | Original | Rust |
//! |---|---|
//! | `chphlegm_entrypoint_2` | [`spitter_info`] (with the registration [`spitter_kinds`]) |
//! | `func_80800848_chphlegm` | [`first_update`] |
//! | `func_80800850_chphlegm` | [`update`] |
//! | `func_808009DC_chphlegm` | [`on_message`] |
//! | `func_80800A58_chphlegm` | [`spit`] |
//!
//! - **The spawn hook** of the descriptor is the framework's own (`func_80107C2C`); the kind sets
//!   the others.
//! - **\[A\] A ball that could not be spawned** stops the port (the original writes through the null
//!   pointer); it is never hit.

use super::phlegm::{OVERLAY, PhlegmServices, state};
use super::{GOO_BALL, SPEAKER};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::{Vec3, set_length, subtract};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::SurfaceFlags;

/// Where the descriptor lies: `D_80800BE8_chphlegm`.
pub const SPITTER_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0BE8);
/// The actor id of the spitter.
pub const SPITTER: ActorId = ActorId(0x3A0);

/// The states: the screen's transition runs; she watches the player; she has spat; she talks.
const START: AnimationIndex = AnimationIndex(1);
const WATCH: AnimationIndex = AnimationIndex(2);
const PAUSE: AnimationIndex = AnimationIndex(3);
const TALK: AnimationIndex = AnimationIndex(4);

/// The ground on which she spits at the player.
const IN_REACH: SurfaceFlags = SurfaceFlags::HOT;
/// How near the player comes before she speaks up, what she says, and the flag that she has.
const EARSHOT: f32 = 1000.0;
const HAIL: u32 = 0x1800;
const HAILED: GameFlag = GameFlag(0x1A6);
/// What she says before the first ball, and the flag that she has.
const WARNING: u32 = 0x17FF;
const WARNED: GameFlag = GameFlag(0x170);
const TALK_OPTIONS: u32 = 4;

/// The seconds between two balls.
const PAUSE_TIME: (f32, f32) = (3.0, 4.0);
/// Where a ball starts above the player, how large and how fast it is.
const BALL_HEIGHT: f32 = 2500.0;
const BALL_SCALE: (f32, f32) = (3.0, 4.0);
const BALL_SPEED: f32 = 3500.0;

/// The spitter's state in the local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpitterLocal {
    /// Where the player is (+0x18).
    pub player: Vec3,
}

impl KindState for SpitterLocal {}

/// The ROM content of the spitter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpitterData {
    /// She spits, up in her nest (`D_80800CC4`, `D_80800CD8`).
    pub spit_sound: SoundDesc,
    pub spit_place: Vec3,
}

/// The kind of this module, with the actor id it is registered under.
pub fn spitter_kinds<W: PhlegmServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        SPITTER,
        KindEntry {
            data: SPITTER_DATA,
            info: spitter_info::<W>,
        },
    )]
}

/// The spitter's descriptor.
#[doc(alias = "chphlegm_entrypoint_2")]
pub fn spitter_info<W: PhlegmServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: SPITTER,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw_nothing::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The first update: nothing to do.
#[doc(alias = "func_80800848_chphlegm")]
pub fn first_update<W>(_world: &mut W, _actor: ActorIndex) {}

/// A frame of the spitter.
#[doc(alias = "func_80800850_chphlegm")]
pub fn update<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    let player = world.framework().player_sense.position();
    local_mut::<W, SpitterLocal>(world, actor).player = player;
    match state(world, actor) {
        START => {
            if !world.main_transition_active() {
                world.start_animation(actor, WATCH);
            }
        }
        WATCH => watch(world, actor, &player),
        PAUSE => {
            let mut timer = world.actors().get(actor).timer;
            let has_run_out = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if has_run_out {
                world.start_animation(actor, WATCH);
            }
        }
        _ => {}
    }
}

/// Hails the player who comes near, and spits at the one in reach, after a warning.
fn watch<W: PhlegmServices>(world: &mut W, actor: ActorIndex, player: &Vec3) {
    let slot = world.main_player();
    let floor = world.floor_flags_of(slot);
    let position = world.actors().get(actor).position;
    if !world.progress_flag(HAILED) && is_point_in_sphere(&position, EARSHOT, player) {
        world.set_progress_flag(HAILED);
        say(world, actor, HAIL);
    }
    if floor & IN_REACH.0 == 0 || world.main_player_noticeable() == 0 {
        return;
    }
    if world.progress_flag(WARNED) {
        world.defer_message(actor, 0);
        world.start_animation(actor, PAUSE);
        let (shortest, longest) = PAUSE_TIME;
        world.actors_mut().get_mut(actor).timer = world.next_float_in(shortest, longest);
    } else {
        world.set_progress_flag(WARNED);
        say(world, actor, WARNING);
        world.start_animation(actor, TALK);
    }
}

fn say<W: PhlegmServices>(world: &mut W, actor: ActorIndex, text: u32) {
    let marker = world.actors().get(actor).marker;
    world.start_dialog(marker, text, TALK_OPTIONS, None, SPEAKER);
}

/// The spitter's messages: a ball is due, the talk is over, the spitter is placed.
#[doc(alias = "func_808009DC_chphlegm")]
pub fn on_message<W: PhlegmServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => spit(world, actor),
        Message::DIALOG_ENDED => world.start_animation(actor, WATCH),
        Message::ACTIVATED => world.start_animation(actor, START),
        _ => return 0,
    }
    1
}

/// Drops a goo ball on the player.
///
/// # Panics
///
/// If the ball could not be spawned (the original writes through the null pointer).
#[doc(alias = "func_80800A58_chphlegm")]
pub fn spit<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    let SpitterData {
        spit_sound,
        spit_place,
    } = world.content().bosses.terry.spitter;
    world.play_one_shot(actor, Some(&spit_place), spit_sound);
    let target = world.main_player_position();
    let mut start = target;
    start.y += BALL_HEIGHT;
    let ball =
        spawn_at_point(world, GOO_BALL, &start, 0).expect("phlegm spitter: goo ball spawn failed");
    let (smallest, largest) = BALL_SCALE;
    let scale = world.next_float_in(smallest, largest);
    world.actors_mut().get_mut(ball).set_scale(scale);
    let velocity = &mut local_mut::<W, Motion>(world, ball).velocity;
    subtract(velocity, &target, &start);
    set_length(velocity, BALL_SPEED);
    let ball = world.actors_mut().get_mut(ball);
    // Out of the sky: the ball is never lost.
    ball.lifecycle.set_kind_latch_2(true);
}
