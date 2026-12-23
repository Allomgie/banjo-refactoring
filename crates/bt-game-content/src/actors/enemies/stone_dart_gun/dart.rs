//! The dart the [stone dart gun](super) fires (`overlays/ch/stonedartgunhead.c`, the second half):
//! it flies straight, falls after a short way and bursts where it lands, when its time is up or
//! when a player's shot meets it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chstonedartgunhead_entrypoint_1` | [`info`] |
//! | `func_80800BE8_chstonedartgunhead` | [`first_update`] |
//! | `func_80800C28_chstonedartgunhead` | [`update`] |
//! | `func_80800D50_chstonedartgunhead` | [`on_message`] |
//!
//! The local block is [`Motion`]: `anchor` is the point the dart started at, `speed` its speed in
//! units per second, which the gun sets.

use super::{OVERLAY, StoneDartGunWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::vec3::{add_assign_direction, distance_squared};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};

/// The descriptor of the dart (`D_80800FB0_chstonedartgunhead`).
pub const DART_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0FB0);
/// The dart's actor id.
pub const DART: ActorId = ActorId(0x123);

/// The dart's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Flying straight.
    pub const FLY: AnimationIndex = AnimationIndex(1);
    /// Bursting.
    pub const BURST: AnimationIndex = AnimationIndex(9);
    /// Falling.
    pub const FALL: AnimationIndex = AnimationIndex(10);
}
use state::{BURST, FALL, FLY};

/// The squared distance the dart flies straight.
const STRAIGHT_SQUARED: f32 = 22_500.0;
/// The seconds it falls at the longest, and the steps that move it then.
const FALL_SECONDS: f32 = 4.0;
const FALL_STEPS: MoveSteps = MoveSteps(0x10_0006);
const BURST_COUNT: i32 = 2;

/// The dart's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DartData {
    /// `D_80800F58_chstonedartgunhead`: the splinters.
    pub burst_script: ParticleScriptRef,
    /// `D_80800FA0_chstonedartgunhead`: the burst's sound.
    pub burst_sound: SoundScriptRef,
}

/// The dart's entry for the registry.
pub fn entry<W: StoneDartGunWorld>() -> KindEntry<W> {
    KindEntry {
        data: DART_DATA,
        info: info::<W>,
    }
}

/// The dart's descriptor: the hooks of this module.
#[doc(alias = "chstonedartgunhead_entrypoint_1")]
pub fn info<W: StoneDartGunWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the dart remembers where it starts.
#[doc(alias = "func_80800BE8_chstonedartgunhead")]
pub fn first_update<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.timer = FALL_SECONDS;
    let start = this.position;
    local_mut::<W, Motion>(world, actor).anchor = start;
}

/// A frame of the dart: it flies, falls or bursts.
#[doc(alias = "func_80800C28_chstonedartgunhead")]
pub fn update<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    let state = world.actors().get(actor).territory.kind_state();
    match AnimationIndex(state) {
        FLY => {
            let Motion { anchor, speed, .. } = *local::<W, Motion>(world, actor);
            let this = world.actors_mut().get_mut(actor);
            let (pitch, yaw) = (this.rotation.x, this.rotation.y);
            add_assign_direction(&mut this.position, pitch, yaw, speed * time.delta());
            if distance_squared(&anchor, &this.position) > STRAIGHT_SQUARED {
                world.start_animation(actor, FALL);
            }
        }
        FALL => {
            if time.step_timer(&mut world.actors_mut().get_mut(actor).timer) || lands(world, actor)
            {
                world.play_animation(actor, BURST);
            }
        }
        BURST => {
            let this = world.actors().get(actor);
            let (position, scale) = (this.position, this.scale);
            let data = &world.content().enemies.stone_dart_gun.dart;
            let (script, sound) = (data.burst_script, data.burst_sound);
            world.create_from_script(&position, None, scale, BURST_COUNT, script);
            world.play_one_shot(actor, &position, sound);
            world.framework_mut().mark_for_deletion(actor);
        }
        _ => {}
    }
}

/// Moves the falling dart; whether it met anything.
fn lands<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let mut motion = *local::<W, Motion>(world, actor);
    let result = world.move_actor(actor, &mut motion, FALL_STEPS);
    *local_mut::<W, Motion>(world, actor) = motion;
    result != MoveResult::NONE
}

/// The message hook; 1 for a shot, which bursts the dart if it is a player's.
///
/// # Panics
///
/// If a shot names no marker.
#[doc(alias = "func_80800D50_chstonedartgunhead")]
pub fn on_message<W: StoneDartGunWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let shot = word_marker(argument as u32).expect("a shot names its marker");
    if world.markers().get(shot).packed.kind() == 0 {
        world.play_animation(actor, BURST);
    }
    1
}
