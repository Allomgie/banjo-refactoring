//! The platform in the arena of the [dragon brothers](super) (`ch/dragonbrothers.c`, actor 0x37B):
//! the dragon has it raised for the fight and lowered again, and is told when it has arrived.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdragonbrothers_entrypoint_4` | [`entry`] |
//! | `func_80804CD0_chdragonbrothers` | [`first_update`] |
//! | `func_80804DB0_chdragonbrothers` | [`on_remove`] |
//! | `func_80804DB8_chdragonbrothers` | [`set_state`] |
//! | `func_80804E1C_chdragonbrothers` | [`update`] |

use super::shared::{
    DragonPartsServices, brother_beaten, dragon_of, join_dragon, take_brother_from_map,
};
use super::{OVERLAY, PlatformCommand, dragon, dragon_mut, state};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::world::ActorWorld;

/// The actor id the platform is registered under.
pub const PLATFORM: ActorId = ActorId(0x37B);
/// Where the descriptor lies: `D_80805A5C_chdragonbrothers`.
pub const PLATFORM_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_5A5C);

/// The states of the platform.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const RAISED: AnimationIndex = AnimationIndex(1);
    pub const LOWERING: AnimationIndex = AnimationIndex(2);
    pub const LOWERED: AnimationIndex = AnimationIndex(3);
    pub const RAISING: AnimationIndex = AnimationIndex(4);
}

use states::*;

/// The heights it moves between, and its speed in units per second.
const LOWERED_HEIGHT: f32 = -500.0;
const RAISED_HEIGHT: f32 = -200.0;
const SPEED: f32 = 150.0;
const PLACE: Vec3 = Vec3::new(0.0, LOWERED_HEIGHT, 3150.0);
const SCALE: f32 = 1.68;

/// The ROM content of the platform.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlatformData {
    /// It stops (`D_80805488`).
    pub stop_sound: SoundDesc,
    /// Where its sounds come from (`D_80805A50`).
    pub sound_point: Vec3,
}

/// The platform's descriptor.
pub fn info<W: DragonPartsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: PLATFORM,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(|world, actor, list| world.set_standard_draw(actor, list)),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the platform.
#[doc(alias = "chdragonbrothers_entrypoint_4")]
pub fn entry<W: DragonPartsServices>() -> KindEntry<W> {
    KindEntry {
        data: PLATFORM_DATA,
        info: info::<W>,
    }
}

/// The platform takes its place, lowered and upside down. After its dragon's defeat it stays there:
/// it has no dragon to listen to.
#[doc(alias = "func_80804CD0_chdragonbrothers")]
pub fn first_update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.position = PLACE;
    this.rotation.z = 180.0;
    this.scale = SCALE;
    take_brother_from_map(world, actor);
    if !brother_beaten(world, actor) {
        join_dragon(world, actor);
        world.actors_mut().get_mut(actor).set_active(true);
    }
}

/// The removal: nothing to do.
#[doc(alias = "func_80804DB0_chdragonbrothers")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// Puts the platform into a state; a move ends with a sound.
#[doc(alias = "func_80804DB8_chdragonbrothers")]
pub fn set_state<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    new_state: AnimationIndex,
) {
    if let LOWERING | RAISING = state(world, actor) {
        let PlatformData {
            stop_sound,
            sound_point,
        } = world.content().bosses.dragon_brothers.platform;
        world.play_one_shot(actor, Some(&sound_point), stop_sound);
    }
    world.start_animation(actor, new_state);
}

/// A frame of the platform: at rest it waits for the dragon's command, else it moves on.
#[doc(alias = "func_80804E1C_chdragonbrothers")]
pub fn update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if world.actors().get(actor).partner.is_none() {
        return;
    }
    let command = dragon(world, dragon_of(world, actor)).platform_command;
    let height = world.actors().get(actor).position.y;
    match (state(world, actor), command) {
        (RAISED, PlatformCommand::LOWER) => set_state(world, actor, LOWERING),
        (LOWERED, PlatformCommand::RAISE) => set_state(world, actor, RAISING),
        (LOWERING, _) if height > LOWERED_HEIGHT => move_by(world, actor, -(SPEED * delta)),
        (LOWERING, _) => arrive(world, actor, LOWERED, PlatformCommand::LOWERED),
        (RAISING, _) if height < RAISED_HEIGHT => move_by(world, actor, SPEED * delta),
        (RAISING, _) => arrive(world, actor, RAISED, PlatformCommand::RAISED),
        _ => {}
    }
}

/// Moves the platform up or down, with its grinding.
fn move_by<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, step: f32) {
    world.actors_mut().get_mut(actor).position.y += step;
    let content = &world.content().bosses.dragon_brothers;
    let (sound, point) = (content.move_sound, content.platform.sound_point);
    world.update_loop_sound(actor, &point, true, sound);
}

/// The platform has arrived, and tells its dragon.
fn arrive<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    rest: AnimationIndex,
    answer: PlatformCommand,
) {
    set_state(world, actor, rest);
    let dragon = dragon_of(world, actor);
    dragon_mut(world, dragon).platform_command = answer;
}

#[cfg(test)]
mod tests;
