//! The timer alarm (`TimerAlarm`, `overlays/ba/alarm.c`): the beeps of a countdown, played on a
//! source of their own.
//!
//! Wave 4c's rest of `g5/sounds` ports the functions: [`new_alarm`], [`free_alarm`],
//! [`alarm_beep`] and the private release-policy helper `set_policy`. The size getter
//! `baalarm_get_size` is dropped (D-20).
//!
//! Equivalence decisions:
//! - The block's source is an `Option` (O4): the original tests the byte `!= 0`.
//! - `baalarm_new` calls the listener mode, the release policy and the falloff of the source it
//!   got even when the pool was full (id 0); the services take the id as it is.

use crate::actors::framework::world::{EngineWorld, SoundWorld};
use crate::actors::player::effects::sounds::{SoundSourceServices, SoundWorldAdditions};
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::scalar::remap_clamped;

/// T3. The alarm (`BaAlarm`, 2 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TimerAlarm {
    /// +0x00: the beeps' source [O4: tested `!= 0` by the free].
    pub source: Option<SourceId>,
    /// +0x01: set by the init \[O1: a literal 1; the free does not clear it\].
    pub active: bool,
}

/// The bounds of the alarm's functions.
pub trait AlarmBounds:
    PlayersState + SoundWorld + SoundWorldAdditions + SoundSourceServices + EngineWorld
{
}
impl<W: PlayersState + SoundWorld + SoundWorldAdditions + SoundSourceServices + EngineWorld>
    AlarmBounds for W
{
}

/// The volume of every beep.
const BEEP_VOLUME: u32 = 0x7FFF;

/// Gives the player the alarm's source (`baalarm_new`): a new source, heard unaffected by the
/// listener, released by the owner (policy 2), without a falloff; the alarm is active.
#[doc(alias = "baalarm_new")]
pub fn new_alarm<W: AlarmBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.allocate_source();
    world.player_mut(player).alarm.source = (!source.is_none()).then_some(source);
    world.set_listener_mode(Some(source), ListenerMode::UNAFFECTED);
    world.set_source_release_policy(source, 2);
    world.set_source_falloff(source, 0);
    world.player_mut(player).alarm.active = true;
}

/// Gives the alarm's source back if there is one (`baalarm_free`); the active flag stays.
#[doc(alias = "baalarm_free")]
pub fn free_alarm<W: AlarmBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(source) = world.player(player).alarm.source {
        world.finish_source(source);
    }
    world.player_mut(player).alarm.source = None;
}

/// Sets the release policy of a source, stopping it first when it differs
/// (`func_80800294_baalarm`).
#[doc(alias = "func_80800294_baalarm")]
fn set_policy<W: AlarmBounds>(world: &mut W, source: SourceId, policy: i32) {
    if world.source_release_policy(source) != ReleasePolicy::from_bits(policy) {
        world.stop_source(source);
        world.set_source_release_policy(source, policy);
    }
}

/// Plays the alarm for a countdown going from `before` to `now` seconds (`baalarm_entrypoint_3`):
/// below one second a single sound at every change; from there on the beeps of the whole
/// seconds from 5 down, the step between them shrinking, alternating by their index, when the
/// countdown crosses one of them. Nothing while the alarm is not active.
#[doc(alias = "baalarm_entrypoint_3")]
#[doc(alias = "_baalarm_entrypoint_3")]
pub fn alarm_beep<W: AlarmBounds>(world: &mut W, player: PlayerSlot, before: f32, now: f32) {
    if !world.player(player).alarm.active {
        return;
    }
    let source = world.player(player).alarm.source.unwrap_or(SourceId::NONE);
    let position = world.player(player).position.get();
    if now < 1.0 {
        if before != now {
            set_policy(world, source, 2);
            world.set_source_position(source, &position);
            world.set_source_sound(source, 0x414);
            world.set_source_volume(source, BEEP_VOLUME);
            world.play_source(Some(source));
        }
    } else {
        let mut mark = 5.0f32;
        let mut odd = false;
        while 0.0 < mark {
            if mark <= before && now < mark {
                world.set_source_position(source, &position);
                world.set_source_sound(source, if odd { 0x41C } else { 0x438 });
                world.set_source_volume(source, BEEP_VOLUME);
                set_policy(world, source, 3);
                world.play_source(Some(source));
                break;
            }
            odd = !odd;
            mark -= remap_clamped(mark, 0.0, 5.0, 0.1, 0.25);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_block_is_silent_and_inactive() {
        let alarm = TimerAlarm::default();
        assert_eq!(alarm.source, None);
        assert!(!alarm.active);
    }
}
