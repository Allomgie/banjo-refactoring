//! `su/baddie/audioloop.c` and `audioquick.c` (the loop sounds and the
//! one-shot sounds of an actor) and the stop of `su/baddie/fx.c`: wave 4a,
//! group 1 (`presentation.md`). Step K0-D declares [`SoundDesc`]; step K0-g1
//! ports `subaddieaudioquick_entrypoint_0` ([`set_source_mode`]); step K1
//! ports `subaddieaudioquick_entrypoint_1` ([`new_one_shot`]) and `_2`
//! ([`play_one_shot`]); the rest of the plan's part `sound_shadow` ports the
//! other functions of the three TUs: the loop sounds (`audioloop` `_0` to
//! `_8`: [`set_loop_pitch`], [`set_loop_volume`], [`stop_loop_sound`],
//! [`stop_source`], [`update_loop_sound`], [`update_loop_sound_in_range`],
//! [`update_source_in_range`], [`update_source`], [`fade_in_loop_sound`]),
//! the sounds on keyframes (`audioquick` `_3`, `_4`: [`play_one_shot_at`],
//! [`play_one_shot_at_any`]) and the stun effect's stop
//! (`subaddiefx_entrypoint_1`: [`stop_stun_fx`]).
//!
//! - **\[E\]** The kit's own sound scripts are ROM content in the overlay's data
//!   (`D_808001D0_subaddieaudioquick` and four more); they are places in the
//!   table of sound scripts the world loads ([`KitScripts`], O14).
//! - **\[D\]** `subaddieaudioquick_entrypoint_2` calls `_1` with one argument
//!   and relies on its position still being in the second argument register;
//!   the port passes the position. `subaddieaudioloop_entrypoint_1` calls
//!   the volume function with the sound only and relies on the volume still
//!   being in the second argument register: the port takes it as a
//!   parameter. `subaddieaudioloop_entrypoint_8` has a second parameter that
//!   it never reads; the port leaves it out.
//! - **\[E\]** The sound source of an actor is a byte (+0x5F) of which 0
//!   means none ([`Actor::loop_sound`](crate::actors::framework::Actor)); the
//!   functions that take or return a source take an `Option` (O4).
//! - **\[E\]** The range of a loop sound is the original's `int` with -1 for
//!   the default of 3000: `None` (and a `Some(-1)`, which the original treats
//!   alike). The range is squared in an `i32` that wraps, then compared with
//!   the squared distance as a float, as the original does; the squared range
//!   is converted to `f32`, rounding like the original's conversion.
//! - **\[E\]** The listener of a range test is `func_8010D640`
//!   ([`player_or_camera_position_in_play`]): the player's position while
//!   the player is present and no cutscene runs, else the camera's, so the
//!   test always has a position (the plan's Q-g1-6 assumed otherwise).

use crate::actors::framework::animation::playback::has_passed;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::stun_fx::StunFx;
use crate::actors::framework::player_sense::player_or_camera_position_in_play;
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, EngineWorld, ParticleScriptRef, PlayerWorld,
    SoundScriptRef, SoundWorld, ViewWorld,
};
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::vec3::{Vec3, distance_squared};

/// A sound script of an actor (the interface plan's `SoundDesc`): ROM
/// content, a place in the table of sound scripts the world loads (O14).
pub type SoundDesc = SoundScriptRef;

/// Chooses how the listener hears a sound source: a positional (3D) source
/// gets the listener mode 1 and a reverb of 0x40, any other source the
/// listener mode 2. The source is passed as it is, `None` (the stored 0)
/// included (`subaddieaudioquick_entrypoint_0`).
///
/// The original's second parameter is an `int` that is only tested; its
/// callers pass the actor's positional bit ([`TerritoryFlags::sounds_are_positional`]),
/// and the port takes a `bool` (O5).
///
/// [`TerritoryFlags::sounds_are_positional`]: crate::actors::framework::flags::TerritoryFlags::sounds_are_positional
#[doc(alias = "subaddieaudioquick_entrypoint_0")]
pub fn set_source_mode<W: SoundWorld>(world: &mut W, source: Option<SourceId>, positional: bool) {
    if positional {
        world.set_listener_mode(source, ListenerMode::MUFFLED_ABOVE_WATER);
        world.set_source_reverb(source, 0x40);
    } else {
        world.set_listener_mode(source, ListenerMode::MUFFLED_UNDERWATER);
    }
}

/// The places of the kit's sound scripts in the table of sound scripts the
/// world loads (T8, in the order the plan lists them).
pub struct KitScripts;

impl KitScripts {
    /// The defaults of a loop sound (`D_808003C0_subaddieaudioloop`).
    pub const LOOP_DEFAULTS: SoundDesc = SoundScriptRef(0);
    /// The script of a fading loop sound (`D_808003CC_subaddieaudioloop`).
    pub const FADING_LOOP: SoundDesc = SoundScriptRef(1);
    /// The defaults of a one-shot sound (`D_808001D0_subaddieaudioquick`).
    pub const ONE_SHOT_DEFAULTS: SoundDesc = SoundScriptRef(2);
    /// The loop sound of the stun effect (`D_80800500_subaddiefx`).
    pub const FOURTH: SoundDesc = SoundScriptRef(3);
    /// The particle script of the stun effect's rings
    /// (`D_808004E0_subaddiefx`), a place in the table of particle scripts
    /// the world loads (O14).
    pub const STUN_PARTICLES: ParticleScriptRef = ParticleScriptRef(0);
}

/// The range a loop sound is heard within when the caller gives none
/// (the original's `-1`).
pub const DEFAULT_LOOP_RANGE: i32 = 3000;

/// Makes a source for a one-shot sound of an actor: a new source with the
/// kit's one-shot defaults at the position, heard as the actor's sounds are
/// ([`set_source_mode`], by the actor's positional bit). Returns the
/// source.
#[doc(alias = "subaddieaudioquick_entrypoint_1")]
pub fn new_one_shot<W: ActorWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
) -> Option<SourceId> {
    let source = world.run_sound_script(None, position, Some(KitScripts::ONE_SHOT_DEFAULTS));
    let positional = world.actors().get(actor).territory.sounds_are_positional();
    set_source_mode(world, source, positional);
    source
}

/// Plays a one-shot sound of an actor: a new source ([`new_one_shot`]), the
/// sound's script run on it at the position, and the source played. The
/// position is `None` for a sound that is not placed.
#[doc(alias = "subaddieaudioquick_entrypoint_2")]
pub fn play_one_shot<W: ActorWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
    sound: SoundDesc,
) {
    let source = new_one_shot(world, actor, position);
    world.run_sound_script(source, position, Some(sound));
    world.play_source(source);
}

/// Sets the pitch of the actor's loop sound; nothing for an actor without
/// one (`subaddieaudioloop_entrypoint_0`).
#[doc(alias = "subaddieaudioloop_entrypoint_0")]
pub fn set_loop_pitch<W: ActorWorld + SoundWorld>(world: &mut W, actor: ActorIndex, pitch: f32) {
    if let Some(source) = world.actors().get(actor).loop_sound {
        world.set_source_pitch(source, pitch);
    }
}

/// Sets the volume of the actor's loop sound; nothing for an actor without
/// one (`subaddieaudioloop_entrypoint_1`).
///
/// \[D\] The original passes the volume to the sound library through the
/// register it arrived in; it is a parameter here.
#[doc(alias = "subaddieaudioloop_entrypoint_1")]
pub fn set_loop_volume<W: ActorWorld + SoundWorld>(world: &mut W, actor: ActorIndex, volume: u32) {
    if let Some(source) = world.actors().get(actor).loop_sound {
        world.set_source_volume(source, volume);
    }
}

/// Stops the actor's loop sound and clears it
/// (`subaddieaudioloop_entrypoint_2`).
#[doc(alias = "subaddieaudioloop_entrypoint_2")]
pub fn stop_loop_sound<W: ActorWorld + SoundWorld>(world: &mut W, actor: ActorIndex) {
    let source = world.actors().get(actor).loop_sound;
    let stopped = stop_source(world, source);
    world.actors_mut().get_mut(actor).loop_sound = stopped;
}

/// Stops a source if there is one. The result is always `None`: the caller
/// stores it as the cleared source (`subaddieaudioloop_entrypoint_3`).
#[doc(alias = "subaddieaudioloop_entrypoint_3")]
pub fn stop_source<W: SoundWorld>(world: &mut W, source: Option<SourceId>) -> Option<SourceId> {
    if let Some(source) = source {
        world.finish_source(source);
    }
    None
}

/// Starts, keeps or stops the actor's loop sound at a position, positional
/// when the actor's sounds are ([`update_source`]); returns whether the actor
/// has a sound afterwards (`subaddieaudioloop_entrypoint_4`). Without a
/// position the source gets none (the original passes a null pointer).
#[doc(alias = "subaddieaudioloop_entrypoint_4")]
pub fn update_loop_sound<'p, W: ActorWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: impl Into<Option<&'p Vec3>>,
    enable: bool,
    sound: SoundDesc,
) -> bool {
    let this = world.actors().get(actor);
    let (source, positional) = (this.loop_sound, this.territory.sounds_are_positional());
    let source = update_source(world, source, position, enable, sound, positional);
    world.actors_mut().get_mut(actor).loop_sound = source;
    source.is_some()
}

/// Whether the listener is within a range of a position: the squared
/// distance from the player (or the camera, see the module's \[E\]) is at
/// at most the squared range (the original disables a sound for which the
/// squared range is less than the squared distance; no NaN arises, so this is
/// the same test). The range is `None` (the original's -1) for the
/// default of [`DEFAULT_LOOP_RANGE`]. The square is taken in an `i32` that
/// wraps, and converted to `f32` for the comparison.
fn listener_in_range<W>(world: &mut W, position: &Vec3, range: Option<i32>) -> bool
where
    W: ActorWorld + PlayerWorld + CutsceneWorld + ViewWorld,
{
    let listener = player_or_camera_position_in_play(world);
    within_range(&listener, position, range)
}

/// The test of [`listener_in_range`] for a known listener: the squared range
/// (the default for `None` and for the original's -1) against the squared
/// distance.
fn within_range(listener: &Vec3, position: &Vec3, range: Option<i32>) -> bool {
    let range = match range {
        None | Some(-1) => DEFAULT_LOOP_RANGE,
        Some(range) => range,
    };
    let squared = range.wrapping_mul(range);
    (squared as f32) >= distance_squared(listener, position)
}

/// Like [`update_loop_sound`], but a sound further from the listener than the
/// range is stopped: with `enable` the listener is asked, and one out of
/// range counts as disabled (`subaddieaudioloop_entrypoint_5`).
#[doc(alias = "subaddieaudioloop_entrypoint_5")]
pub fn update_loop_sound_in_range<W>(
    world: &mut W,
    actor: ActorIndex,
    position: &Vec3,
    enable: bool,
    range: Option<i32>,
    sound: SoundDesc,
) where
    W: ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld,
{
    let enable = enable && listener_in_range(world, position, range);
    update_loop_sound(world, actor, position, enable, sound);
}

/// Like [`update_source`], but a sound further from the listener than the
/// range is stopped, as [`update_loop_sound_in_range`]
/// (`subaddieaudioloop_entrypoint_6`).
#[doc(alias = "subaddieaudioloop_entrypoint_6")]
pub fn update_source_in_range<W>(
    world: &mut W,
    source: Option<SourceId>,
    position: &Vec3,
    enable: bool,
    range: Option<i32>,
    sound: SoundDesc,
    positional: bool,
) -> Option<SourceId>
where
    W: ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld,
{
    let enable = enable && listener_in_range(world, position, range);
    update_source(world, source, position, enable, sound, positional)
}

/// Starts, keeps or stops a loop sound source and returns it. Enabled and
/// silent: a new source with the kit's loop defaults, then the sound's script
/// on it; enabled with a source: the source's mode is set, its script run
/// without a script change (a position update) and it is played; disabled
/// with a source: it is stopped. Returns `None` for a stopped or missing
/// source (`subaddieaudioloop_entrypoint_7`). Without a position the source
/// gets none (the original passes a null pointer).
#[doc(alias = "subaddieaudioloop_entrypoint_7")]
pub fn update_source<'p, W: SoundWorld>(
    world: &mut W,
    source: Option<SourceId>,
    position: impl Into<Option<&'p Vec3>>,
    enable: bool,
    sound: SoundDesc,
    positional: bool,
) -> Option<SourceId> {
    let position = position.into();
    if !enable {
        return stop_source(world, source);
    }
    let mut source = source;
    if source.is_none() {
        source = world.run_sound_script(None, position, Some(KitScripts::LOOP_DEFAULTS));
        world.run_sound_script(source, position, Some(sound));
    }
    if source.is_some() {
        set_source_mode(world, source, positional);
        world.run_sound_script(source, position, None);
        world.play_source(source);
    }
    source
}

/// A loop sound that fades in: with `enable` and no sound, a new source runs
/// the kit's fading script at the actor's position and the timer starts at
/// 0.7; with a sound, the repeating countdown of 0.7 seconds replays the
/// source each time it runs out; without `enable` the sound is stopped and
/// cleared. Returns the timer (`subaddieaudioloop_entrypoint_8`).
///
/// \[D\] The original's second parameter is never read; it is left out.
#[doc(alias = "subaddieaudioloop_entrypoint_8")]
pub fn fade_in_loop_sound<W: ActorWorld + SoundWorld + EngineWorld>(
    world: &mut W,
    actor: ActorIndex,
    enable: bool,
    timer: f32,
) -> f32 {
    /// The period of the fade-in's countdown, in seconds.
    const PERIOD: f32 = 0.7;
    let mut timer = timer;
    let source = world.actors().get(actor).loop_sound;
    if enable {
        if source.is_none() {
            let position = world.actors().get(actor).position;
            let started =
                world.run_sound_script(None, Some(&position), Some(KitScripts::FADING_LOOP));
            world.actors_mut().get_mut(actor).loop_sound = started;
            timer = PERIOD;
        } else if world.frame_time().count_down_repeating(&mut timer, PERIOD) {
            let source = world.actors().get(actor).loop_sound;
            if source.is_some() {
                world.play_source(source);
            }
        }
    } else if source.is_some() {
        let stopped = stop_source(world, source);
        world.actors_mut().get_mut(actor).loop_sound = stopped;
    }
    timer
}

/// Plays a one-shot sound ([`play_one_shot`]) once the actor's animation has
/// passed a time; returns whether it did (`subaddieaudioquick_entrypoint_3`).
#[doc(alias = "subaddieaudioquick_entrypoint_3")]
pub fn play_one_shot_at<W: AnimationWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
    sound: SoundDesc,
    time: f32,
) -> bool {
    if has_passed(world, actor, time) {
        play_one_shot(world, actor, position, sound);
        return true;
    }
    false
}

/// Plays a one-shot sound ([`play_one_shot`]) once for the first time of the
/// list that the actor's animation has passed; returns whether it did
/// (`subaddieaudioquick_entrypoint_4`). The original's list ends at -1.0: the
/// slice ends there too (a -1.0 inside it ends the list).
#[doc(alias = "subaddieaudioquick_entrypoint_4")]
pub fn play_one_shot_at_any<W: AnimationWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
    sound: SoundDesc,
    times: &[f32],
) -> bool {
    for &time in times.iter().take_while(|&&time| time != -1.0) {
        if has_passed(world, actor, time) {
            play_one_shot(world, actor, position, sound);
            return true;
        }
    }
    false
}

/// Stops the stun effect of one actor: if the actor's state is counted among
/// the effect's users, its phases and the count are cleared, the shared sound
/// is marked as not placed, the users go down by one (a 16-bit count that
/// wraps), and the last user leaving stops the shared sound
/// (`subaddiefx_entrypoint_1`).
#[doc(alias = "subaddiefx_entrypoint_1")]
pub fn stop_stun_fx<W: ActorWorld + SoundWorld>(world: &mut W, state: &mut StunFx) {
    if state.counted == 0 {
        return;
    }
    state.first_phase = 0;
    state.second_phase = 0;
    state.counted = 0;
    let shared = &mut world.framework_mut().kit.stun_sound;
    shared.placed = false;
    shared.users = shared.users.wrapping_sub(1);
    if shared.users == 0 {
        let source = shared.source;
        let stopped = stop_source(world, source);
        world.framework_mut().kit.stun_sound.source = stopped;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z: 0.0 }
    }

    /// A sound world that notes the positions its scripts run at.
    struct Sounds {
        positions: Vec<Option<Vec3>>,
    }

    /// Services the loop sounds do not reach.
    macro_rules! never {
        ($($name:ident($($ty:ty),*) $(-> $ret:ty)?;)*) => {
            $(
                fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                    unreachable!(concat!(stringify!($name), " is not reached by a loop sound"))
                }
            )*
        };
    }

    impl SoundWorld for Sounds {
        fn run_sound_script(
            &mut self,
            _: Option<SourceId>,
            position: Option<&Vec3>,
            _: Option<SoundScriptRef>,
        ) -> Option<SourceId> {
            self.positions.push(position.copied());
            Some(SourceId(7))
        }
        fn play_source(&mut self, _: Option<SourceId>) {}
        fn set_source_reverb(&mut self, _: Option<SourceId>, _: i32) {}
        fn set_listener_mode(&mut self, _: Option<SourceId>, _: ListenerMode) {}
        never! {
            finish_source(SourceId);
            set_source_volume(SourceId, u32);
            set_source_pitch(SourceId, f32);
            free_finished_channels();
            free_finished_sources();
            set_reverb_settings(f32, f32);
            allocate_source() -> SourceId;
            set_source_sound(SourceId, i32);
            set_source_release_policy(SourceId, i32);
            source_volume(SourceId) -> i16;
            source_pitch(SourceId) -> f32;
            play_sound_with_value(i32, f32, i32);
            play_positional_sound(i32, f32, i32, &Vec3, f32, f32);
            set_default_sound(u32);
            set_default_volume(i32);
            set_default_pitch(f32);
            play_sound_list(i32);
            play_sound_with_pitch_and_volume(i32, f32, i32);
            play_packed_sound(u32);
            play_packed_positional_sound(i32, &Vec3, i32);
            play_sound_script(Option<&Vec3>, Option<SoundScriptRef>);
            play_positional_sound_muffled(i32, f32, i32, &Vec3, f32, f32);
            play_positional_sound_muffled_underwater(i32, f32, i32, &Vec3, f32, f32);
            set_source_position(SourceId, &Vec3);
            set_source_audible_range(SourceId, f32, f32);
            stop_source(SourceId);
        }
    }

    #[test]
    fn a_loop_sound_without_a_position_hands_none_to_its_scripts() {
        let mut world = Sounds {
            positions: Vec::new(),
        };
        let source = update_source(&mut world, None, None, true, SoundScriptRef(1), true);
        assert_eq!(source, Some(SourceId(7)));
        assert_eq!(world.positions, [None; 3]);
        world.positions.clear();
        update_source(&mut world, source, &at(5.0), true, SoundScriptRef(1), true);
        assert_eq!(world.positions, [Some(at(5.0))]);
    }

    #[test]
    fn the_original_s_minus_one_is_the_default_range() {
        for distance in [0.0, 2999.5, 3000.0, 3000.5, 3001.0] {
            assert_eq!(
                within_range(&at(distance), &at(0.0), Some(-1)),
                within_range(&at(distance), &at(0.0), None)
            );
        }
        assert!(within_range(&at(3000.0), &at(0.0), None));
        assert!(!within_range(&at(3000.5), &at(0.0), None));
    }

    #[test]
    fn the_listener_at_the_range_is_in_range() {
        assert!(within_range(&at(100.0), &at(0.0), Some(100)));
        assert!(!within_range(&at(100.5), &at(0.0), Some(100)));
        assert!(within_range(&at(99.5), &at(0.0), Some(100)));
    }

    #[test]
    fn the_squared_range_wraps_in_an_i32() {
        // 46341 squared is 2147488281, which wraps to a negative number.
        assert!(!within_range(&at(0.0), &at(0.0), Some(46341)));
        assert!(within_range(&at(0.0), &at(0.0), Some(46340)));
    }
}
