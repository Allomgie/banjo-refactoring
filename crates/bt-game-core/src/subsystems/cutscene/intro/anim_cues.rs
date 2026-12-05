//! `subsystems::cutscene::intro::anim_cues` (TU `in/antab.c`, overlay `inantab`): the cue scripts of the
//! animated cutscene characters. When a character starts an animation, its **cue character** names a ROM list
//! of (animation, cue set) pairs; the cue set of the new animation is registered on the character's event list
//! ([`super::super::anim_seq`]). Two switches hold the cue sets: the **story cues** ([`story_cue_script`]) and,
//! for a set the first has no case for, the **effect cues** ([`effect_cue_script`]). Each case is a fixed
//! sequence of pushes; the scripts are the static data of [`cue_scripts`] and one interpreter
//! ([`run_cue_script`]) runs them in the original's order. Four small callbacks are cue actions of their own
//! ([`cue_map_part`], [`cue_random_duration`], [`cue_step_message`], [`cue_camera_shake`]).
//!
//! # What is ported
//!
//! The 8 functions of the TU (`l2/anim_cues.md` C62 to C69): the four callbacks, the registration of a cue
//! character's cues ([`register_anim_cues`]), the two switches (the scripts) and the registration of one cue set
//! (private). The interpreter and [`bind_template`] are the port's own.
//!
//! # Equivalence decisions
//!
//! - **The scripts** are the original's `case` labels as `match` arms of [`CueSet`] in
//!   [`cue_scripts`]: the push order, the times of single pushes, the callbacks' words and the empty cases
//!   (labels without a push) are code. A cue-time **array** of the overlay's data is not: it is a
//!   [`RomTimes`] (a symbol and a count) and the world reads the floats ([`CueTables::cue_time`]).
//! - **The callbacks** the pushes name are [`CueAction`] values with the character's marker left open
//!   ([`CueTemplate`]); [`bind_template`] fills the marker in when the script runs.
//! - **The tables** (the cue lists of the characters, the shake presets, the cue times) are ROM data read
//!   through the narrow trait [`CueTables`]; the services the callbacks call are [`CueServices`].
//! - **The result register** of `inantab_entrypoint_0` and `func_808064DC_inantab` (declared without a
//!   return) is not ported; no caller reads it.
//! - **The `Delay` step** (T17) is used by the cue scripts of unit 4 (`l2/character`) only: no case of the two
//!   switches of this TU sets an event's delay.

use super::cue_drivers::{AudioTarget, FxCue, LightCommand};
pub mod cue_scripts;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use crate::subsystems::cutscene::CutsceneState;
use crate::subsystems::cutscene::anim_seq::{
    AnimSequence, CueAction, push_anim_event, set_anim_event_delay,
};
use cue_scripts::{effect_cue_script, story_cue_script};

/// T11. A cue character: the index into the ROM list of cue lists (`D_80806D5C`); the holder's `None` is 0.
/// Declared by `l2/anim_seq` because its slots hold one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CueCharacter(pub i32);

/// T12. A cue set: the number a cue list pairs an animation with (0 ends a list); from ROM, so an open set of
/// numbers (O2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CueSet(pub i16);

/// T14. The index of a shake preset row (a code literal at every push).
/// Declared by `l2/anim_seq` because its cue actions hold one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShakePreset(pub i32);

/// T13. A row of the ROM table of shake presets (`D_80806E30`, 0x18 bytes in the original): what
/// [`cue_camera_shake`] starts. An `amplitude`, `ramp_change` or `decay` of -1.0 leaves that part of the shake
/// as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShakePresetRow {
    /// +0: the shake's offset (and the peak of a curve shake).
    pub amplitude: f32,
    /// +4: the change the ramp adds to the offset.
    pub ramp_change: f32,
    /// +8: the ramp's duration (and the duration of a curve shake).
    pub ramp_time: f32,
    /// +0xC: the factor per swing pair.
    pub decay: f32,
    /// +0x10: the curve of a curve shake as the original holds it (a pointer word, resolved by the world);
    /// 0 for a shake without a curve.
    pub curve: u32,
    /// +0x14: the number of points of the curve.
    pub curve_count: u8,
    /// +0x15: the shake's direction.
    pub axis: u8,
}

/// T15. An array of animation times of the overlay's data: its symbol and the number of floats the script
/// reads (the count is code, the floats are ROM data read by the world).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomTimes {
    /// The overlay symbol of the array.
    pub symbol: &'static str,
    /// How many times a script takes from it.
    pub count: usize,
}

/// The light argument of a [`CueTemplate::Lights`]: a word the script holds, or the character's marker (the
/// original passes the marker word there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightArgument {
    /// A word of the script.
    Word(i32),
    /// The character's marker.
    Marker,
}

/// T16. A [`CueAction`] with the character's marker left open: what one push of a script names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CueTemplate {
    /// [`CueAction::MapPart`].
    MapPart { part: i32, value: i32 },
    /// [`CueAction::SkyPart`].
    SkyPart { part: i32, value: i32 },
    /// [`CueAction::StepMessage`].
    StepMessage { foot: i32 },
    /// [`CueAction::CameraShake`].
    CameraShake { preset: ShakePreset },
    /// [`CueAction::Audio`].
    Audio { cue: i32, target: AudioTarget },
    /// [`CueAction::Fx`].
    Fx { fx: FxCue, bone: i32 },
    /// [`CueAction::Lights`].
    Lights {
        command: LightCommand,
        argument: LightArgument,
        extra: i32,
    },
    /// [`CueAction::SetSlot`].
    SetSlot { slot: i32, value: i32 },
    /// [`CueAction::RandomSlot`].
    RandomSlot { slot: i32, max: i32 },
    /// [`CueAction::RandomDuration`].
    RandomDuration { apply: i32, min: i32, max: i32 },
}

/// T17. One step of a cue script: a push at one time, or one push per time of a ROM array, in the array's
/// order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CueStep {
    /// One push at the time.
    At(f32, CueTemplate),
    /// One push for each of the array's times.
    EachTime(RomTimes, CueTemplate),
    /// The delay (in frames) of the next push (`anseq_entrypoint_7`): only the character's scripts
    /// ([`super::character`]) use it.
    Delay(i32),
}

/// A cue script: the pushes of one case, in the original's order.
pub type CueScript = &'static [CueStep];

/// One pair of a cue character's list: the animation and the cue set the animation starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuePair {
    /// The animation id (`s16`).
    pub animation: i16,
    /// The cue set; 0 ends the list.
    pub set: CueSet,
}

/// The ROM tables of the cue scripts, one method per kind of read (the concrete world reads the build's data).
pub trait CueTables {
    /// The animation of pair `index` of the character's list (`D_80806D5C`, the pointer table, then the list).
    ///
    /// # Panics
    ///
    /// For a cue character outside the pointer table (glitch candidate: the original reads past it).
    fn cue_list_animation(&mut self, character: CueCharacter, index: usize) -> i16;
    /// The cue set of pair `index` of the character's list; 0 ends the list.
    ///
    /// # Panics
    ///
    /// As [`CueTables::cue_list_animation`].
    fn cue_list_set(&mut self, character: CueCharacter, index: usize) -> CueSet;
    /// Row `preset` of the shake presets (`D_80806E30`).
    fn shake_preset(&mut self, preset: ShakePreset) -> ShakePresetRow;
    /// Float `index` of a cue-time array of the overlay.
    fn cue_time(&mut self, times: &RomTimes, index: usize) -> f32;
}

/// What the cue callbacks ask of the rest of the game, one method per original callee (the concrete world
/// forwards each to the item its doc names).
pub trait CueServices {
    /// `func_800BF744`: switches a part of the map.
    fn set_map_part(&mut self, part: i32, value: i32);
    /// `func_80106790`: the actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_800DC178`: a random float between the bounds.
    fn random_float_between(&mut self, low: f32, high: f32) -> f32;
    /// `func_80101CDC`: sets the duration of the actor's animation.
    fn set_animation_duration(&mut self, actor: ActorIndex, duration: f32);
    /// `func_8010114C`: sends a message to the actor of a marker (the reply is not read).
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32);
    /// `func_800E1540`: starts a shake of an axis.
    fn start_shake(&mut self, axis: ShakeAxis) -> ShakeRef;
    /// `func_800E13F0`: sets the shake's offset.
    fn set_shake_amplitude(&mut self, shake: ShakeRef, amplitude: f32);
    /// `func_800E1410`: a ramp of the shake's offset.
    fn ramp_shake(&mut self, shake: ShakeRef, change: f32, duration: f32);
    /// `func_800E144C`: sets the factor per swing pair.
    fn set_shake_decay(&mut self, shake: ShakeRef, decay: f32);
    /// `func_800E1664`: starts a shake that follows a curve (the curve is the row's pointer word).
    fn start_curve_shake(
        &mut self,
        axis: ShakeAxis,
        peak: f32,
        duration: f32,
        curve: u32,
        count: i16,
    );
}

/// The action a template stands for with the character's marker filled in.
pub fn bind_template(template: CueTemplate, marker: MarkerId) -> CueAction {
    match template {
        CueTemplate::MapPart { part, value } => CueAction::MapPart { part, value },
        CueTemplate::SkyPart { part, value } => CueAction::SkyPart { part, value },
        CueTemplate::StepMessage { foot } => CueAction::StepMessage { marker, foot },
        CueTemplate::CameraShake { preset } => CueAction::CameraShake { marker, preset },
        CueTemplate::Audio { cue, target } => CueAction::Audio {
            marker,
            cue,
            target,
        },
        CueTemplate::Fx { fx, bone } => CueAction::Fx { marker, fx, bone },
        CueTemplate::Lights {
            command,
            argument,
            extra,
        } => CueAction::Lights {
            command,
            argument: match argument {
                LightArgument::Word(word) => word,
                LightArgument::Marker => i32::from(marker.0),
            },
            extra,
        },
        CueTemplate::SetSlot { slot, value } => CueAction::SetSlot {
            marker,
            slot,
            value,
        },
        CueTemplate::RandomSlot { slot, max } => CueAction::RandomSlot { marker, slot, max },
        CueTemplate::RandomDuration { apply, min, max } => CueAction::RandomDuration {
            marker,
            apply,
            min,
            max,
        },
    }
}

/// Pushes the events of a cue script onto a list, in the script's order, for the character of `marker`.
pub fn run_cue_script<W: CutsceneState + CueTables>(
    world: &mut W,
    script: CueScript,
    marker: MarkerId,
    sequence: &mut AnimSequence,
) {
    for step in script {
        match *step {
            CueStep::At(time, template) => {
                push_anim_event(world, sequence, time, bind_template(template, marker));
            }
            CueStep::EachTime(times, template) => {
                for index in 0..times.count {
                    let time = world.cue_time(&times, index);
                    push_anim_event(world, sequence, time, bind_template(template, marker));
                }
            }
            CueStep::Delay(frames) => set_anim_event_delay(world, frames),
        }
    }
}

/// Registers the cues of a cue set: the story cues when they have a case for it, else the effect cues
/// (`func_808064DC_inantab`); a set neither has registers nothing.
#[doc(alias = "func_808064DC_inantab")]
pub fn register_cue_set<W: CutsceneState + CueTables>(
    world: &mut W,
    set: CueSet,
    marker: MarkerId,
    sequence: &mut AnimSequence,
) {
    if let Some(script) = story_cue_script(set).or_else(|| effect_cue_script(set)) {
        run_cue_script(world, script, marker, sequence);
    }
}

/// Registers the cues of a cue character's animation onto a list (`inantab_entrypoint_4`): the cue set of the
/// first pair of the character's list that names the animation; a list ends at the pair with the set 0.
///
/// # Panics
///
/// As [`CueTables::cue_list_set`].
#[doc(alias = "inantab_entrypoint_4")]
#[doc(alias = "_inantab_entrypoint_4")]
pub fn register_anim_cues<W: CutsceneState + CueTables>(
    world: &mut W,
    cues: CueCharacter,
    marker: MarkerId,
    sequence: &mut AnimSequence,
    animation: i16,
) {
    let mut index = 0;
    let mut set = world.cue_list_set(cues, index);
    while set.0 != 0 {
        if animation == world.cue_list_animation(cues, index) {
            register_cue_set(world, set, marker, sequence);
            return;
        }
        index += 1;
        set = world.cue_list_set(cues, index);
    }
}

/// An event action: switches a part of the map (`inantab_entrypoint_0`; both words pass through, Q-4dL2-9).
#[doc(alias = "inantab_entrypoint_0")]
#[doc(alias = "_inantab_entrypoint_0")]
pub fn cue_map_part<W: CueServices>(world: &mut W, part: i32, value: i32) {
    world.set_map_part(part, value);
}

/// An event action: a random duration for the marker's animation (`inantab_entrypoint_1`). With `apply` 0 the
/// duration is a random float between `min / 256` and `max / 256`; any other `apply` does nothing.
#[doc(alias = "inantab_entrypoint_1")]
#[doc(alias = "_inantab_entrypoint_1")]
pub fn cue_random_duration<W: CueServices>(
    world: &mut W,
    marker: MarkerId,
    apply: i32,
    min: i32,
    max: i32,
) {
    let actor = world.actor_of_marker(marker);
    if apply == 0 {
        let duration =
            world.random_float_between(min as f32 * (1.0 / 256.0), max as f32 * (1.0 / 256.0));
        world.set_animation_duration(actor, duration);
    }
}

/// An event action: the step message to the marker's actor (`inantab_entrypoint_2`).
#[doc(alias = "inantab_entrypoint_2")]
#[doc(alias = "_inantab_entrypoint_2")]
pub fn cue_step_message<W: CueServices>(world: &mut W, marker: MarkerId, foot: i32) {
    world.send_to_marker(marker, Message::CUE_STEP, foot);
}

/// An event action: a camera shake by preset row (`inantab_entrypoint_3`; the marker word and the third word,
/// -1 in every push, are unread). A row with a curve starts a curve shake; any other starts the axis's shake and
/// sets the amplitude, the ramp and the decay the row gives (not -1.0).
#[doc(alias = "inantab_entrypoint_3")]
#[doc(alias = "_inantab_entrypoint_3")]
pub fn cue_camera_shake<W: CueServices + CueTables>(
    world: &mut W,
    _marker: MarkerId,
    preset: ShakePreset,
) {
    let row = world.shake_preset(preset);
    let axis = ShakeAxis(row.axis);
    if row.curve != 0 {
        world.start_curve_shake(
            axis,
            row.amplitude,
            row.ramp_time,
            row.curve,
            i16::from(row.curve_count),
        );
        return;
    }
    let shake = world.start_shake(axis);
    if row.amplitude != -1.0 {
        world.set_shake_amplitude(shake, row.amplitude);
    }
    if row.ramp_change != -1.0 {
        world.ramp_shake(shake, row.ramp_change, row.ramp_time);
    }
    if row.decay != -1.0 {
        world.set_shake_decay(shake, row.decay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::cutscene::Cutscenes;

    /// A world that logs the service calls as text (made-up values).
    struct Log {
        cutscenes: Cutscenes,
        calls: Vec<String>,
        /// The pairs of each character's list.
        lists: Vec<Vec<(i16, i16)>>,
        presets: Vec<ShakePresetRow>,
        times: Vec<f32>,
    }

    impl Log {
        fn new() -> Self {
            Self {
                cutscenes: Cutscenes::default(),
                calls: Vec::new(),
                lists: Vec::new(),
                presets: Vec::new(),
                times: vec![0.5, 1.5, 2.5, 3.5],
            }
        }
    }

    impl CutsceneState for Log {
        fn cutscenes(&self) -> &Cutscenes {
            &self.cutscenes
        }
        fn cutscenes_mut(&mut self) -> &mut Cutscenes {
            &mut self.cutscenes
        }
    }

    impl CueTables for Log {
        fn cue_list_animation(&mut self, character: CueCharacter, index: usize) -> i16 {
            self.calls
                .push(format!("animation {} {index}", character.0));
            self.lists[character.0 as usize][index].0
        }
        fn cue_list_set(&mut self, character: CueCharacter, index: usize) -> CueSet {
            self.calls.push(format!("set {} {index}", character.0));
            CueSet(self.lists[character.0 as usize][index].1)
        }
        fn shake_preset(&mut self, preset: ShakePreset) -> ShakePresetRow {
            self.presets[preset.0 as usize]
        }
        fn cue_time(&mut self, times: &RomTimes, index: usize) -> f32 {
            self.calls.push(format!("time {} {index}", times.symbol));
            self.times[index]
        }
    }

    impl CueServices for Log {
        fn set_map_part(&mut self, part: i32, value: i32) {
            self.calls.push(format!("map {part} {value}"));
        }
        fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
            self.calls.push(format!("actor {}", marker.0));
            ActorIndex(usize::from(marker.0))
        }
        fn random_float_between(&mut self, low: f32, high: f32) -> f32 {
            self.calls.push(format!("random {low} {high}"));
            0.75
        }
        fn set_animation_duration(&mut self, actor: ActorIndex, duration: f32) {
            self.calls.push(format!("duration {} {duration}", actor.0));
        }
        fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) {
            self.calls
                .push(format!("send {} {} {argument}", marker.0, message.0));
        }
        fn start_shake(&mut self, axis: ShakeAxis) -> ShakeRef {
            self.calls.push(format!("shake {}", axis.0));
            ShakeRef(4)
        }
        fn set_shake_amplitude(&mut self, shake: ShakeRef, amplitude: f32) {
            self.calls
                .push(format!("amplitude {} {amplitude}", shake.0));
        }
        fn ramp_shake(&mut self, shake: ShakeRef, change: f32, duration: f32) {
            self.calls
                .push(format!("ramp {} {change} {duration}", shake.0));
        }
        fn set_shake_decay(&mut self, shake: ShakeRef, decay: f32) {
            self.calls.push(format!("decay {} {decay}", shake.0));
        }
        fn start_curve_shake(
            &mut self,
            axis: ShakeAxis,
            peak: f32,
            duration: f32,
            curve: u32,
            count: i16,
        ) {
            self.calls.push(format!(
                "curve {} {peak} {duration} {curve} {count}",
                axis.0
            ));
        }
    }

    /// The first cue set that has a script of the given kind with at least one step.
    fn first_set(script: fn(CueSet) -> Option<CueScript>) -> CueSet {
        (0..=i16::MAX)
            .map(CueSet)
            .find(|set| script(*set).is_some_and(|s| !s.is_empty()))
            .unwrap()
    }

    /// The first effect set the story cues have no case for.
    fn effect_only_set() -> CueSet {
        (0..=i16::MAX)
            .map(CueSet)
            .find(|set| story_cue_script(*set).is_none() && effect_cue_script(*set).is_some())
            .unwrap()
    }

    #[test]
    fn the_switches_have_the_original_number_of_cases() {
        let count = |script: fn(CueSet) -> Option<CueScript>| {
            (i16::MIN..=i16::MAX)
                .filter(|set| script(CueSet(*set)).is_some())
                .count()
        };
        assert_eq!(count(story_cue_script), 84);
        assert_eq!(count(effect_cue_script), 22);
    }

    #[test]
    fn a_set_with_no_case_has_no_script() {
        assert!(story_cue_script(CueSet(-1)).is_none());
        assert!(effect_cue_script(CueSet(-1)).is_none());
        assert!(story_cue_script(CueSet(i16::MAX)).is_none());
    }

    #[test]
    fn the_templates_bind_the_marker_where_the_action_has_one() {
        let marker = MarkerId(9);
        let bound = |template| bind_template(template, marker);
        assert_eq!(
            bound(CueTemplate::MapPart { part: 1, value: 2 }),
            CueAction::MapPart { part: 1, value: 2 }
        );
        assert_eq!(
            bound(CueTemplate::SkyPart { part: 3, value: 4 }),
            CueAction::SkyPart { part: 3, value: 4 }
        );
        assert_eq!(
            bound(CueTemplate::StepMessage { foot: 1 }),
            CueAction::StepMessage { marker, foot: 1 }
        );
        assert_eq!(
            bound(CueTemplate::CameraShake {
                preset: ShakePreset(2)
            }),
            CueAction::CameraShake {
                marker,
                preset: ShakePreset(2)
            }
        );
        assert_eq!(
            bound(CueTemplate::Audio {
                cue: 5,
                target: AudioTarget(6)
            }),
            CueAction::Audio {
                marker,
                cue: 5,
                target: AudioTarget(6)
            }
        );
        assert_eq!(
            bound(CueTemplate::Fx {
                fx: FxCue(7),
                bone: 8
            }),
            CueAction::Fx {
                marker,
                fx: FxCue(7),
                bone: 8
            }
        );
        assert_eq!(
            bound(CueTemplate::SetSlot { slot: 1, value: 2 }),
            CueAction::SetSlot {
                marker,
                slot: 1,
                value: 2
            }
        );
        assert_eq!(
            bound(CueTemplate::RandomSlot { slot: 1, max: 2 }),
            CueAction::RandomSlot {
                marker,
                slot: 1,
                max: 2
            }
        );
        assert_eq!(
            bound(CueTemplate::RandomDuration {
                apply: 1,
                min: 2,
                max: 3
            }),
            CueAction::RandomDuration {
                marker,
                apply: 1,
                min: 2,
                max: 3
            }
        );
    }

    #[test]
    fn the_light_argument_is_a_word_or_the_marker() {
        let lights = |argument| CueTemplate::Lights {
            command: LightCommand(0x10006),
            argument,
            extra: -1,
        };
        let marker = MarkerId(200);
        assert_eq!(
            bind_template(lights(LightArgument::Word(-77)), marker),
            CueAction::Lights {
                command: LightCommand(0x10006),
                argument: -77,
                extra: -1
            }
        );
        assert_eq!(
            bind_template(lights(LightArgument::Marker), marker),
            CueAction::Lights {
                command: LightCommand(0x10006),
                argument: 200,
                extra: -1
            }
        );
    }

    #[test]
    fn a_delay_step_delays_only_the_next_push() {
        const SCRIPT: CueScript = &[
            CueStep::Delay(7),
            CueStep::At(0.5, CueTemplate::SetSlot { slot: 1, value: 2 }),
            CueStep::At(0.75, CueTemplate::SetSlot { slot: 3, value: 4 }),
        ];
        let mut world = Log::new();
        let mut list = AnimSequence::new();
        run_cue_script(&mut world, SCRIPT, MarkerId(3), &mut list);
        let delays: Vec<u8> = list.events.iter().map(|event| event.delay).collect();
        assert_eq!(delays, vec![7, 0]);
        assert_eq!(world.cutscenes.anim_seq.pending_delay, 0);
    }

    #[test]
    fn a_script_pushes_in_order_one_event_per_time_of_an_array() {
        const SCRIPT: CueScript = &[
            CueStep::At(0.25, CueTemplate::SetSlot { slot: 1, value: 2 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "times",
                    count: 3,
                },
                CueTemplate::StepMessage { foot: 1 },
            ),
            CueStep::At(-1.0, CueTemplate::RandomSlot { slot: 4, max: 5 }),
        ];
        let mut world = Log::new();
        let mut list = AnimSequence::new();
        run_cue_script(&mut world, SCRIPT, MarkerId(3), &mut list);
        let marker = MarkerId(3);
        let event = |at, action| crate::subsystems::cutscene::anim_seq::AnimEvent {
            at,
            delay: 0,
            action,
        };
        assert_eq!(
            list.events,
            vec![
                event(
                    Some(0.25),
                    CueAction::SetSlot {
                        marker,
                        slot: 1,
                        value: 2
                    }
                ),
                event(Some(0.5), CueAction::StepMessage { marker, foot: 1 }),
                event(Some(1.5), CueAction::StepMessage { marker, foot: 1 }),
                event(Some(2.5), CueAction::StepMessage { marker, foot: 1 }),
                event(
                    None,
                    CueAction::RandomSlot {
                        marker,
                        slot: 4,
                        max: 5
                    }
                ),
            ]
        );
        assert_eq!(
            world.calls,
            ["time times 0", "time times 1", "time times 2"]
        );
    }

    /// The events a cue set's scripts push for a marker.
    fn expected(set: CueSet, marker: MarkerId) -> AnimSequence {
        let mut world = Log::new();
        let mut list = AnimSequence::new();
        let script = story_cue_script(set)
            .or_else(|| effect_cue_script(set))
            .unwrap();
        run_cue_script(&mut world, script, marker, &mut list);
        list
    }

    fn registered(world: &mut Log, character: i32, animation: i16) -> AnimSequence {
        let mut list = AnimSequence::new();
        register_anim_cues(
            world,
            CueCharacter(character),
            MarkerId(7),
            &mut list,
            animation,
        );
        list
    }

    #[test]
    fn the_first_pair_with_the_animation_registers_its_cue_set() {
        let story = first_set(story_cue_script);
        let effect = effect_only_set();
        let mut world = Log::new();
        world.lists = vec![vec![(10, story.0), (20, effect.0), (20, story.0), (0, 0)]];
        assert_eq!(registered(&mut world, 0, 10), expected(story, MarkerId(7)));
        assert!(!world.calls.iter().any(|c| c.starts_with("animation 0 1")));
        // The second pair: the first is read, found different, the second matches (the first of the two with
        // animation 20 wins).
        world.calls.clear();
        assert_eq!(registered(&mut world, 0, 20), expected(effect, MarkerId(7)));
        assert_eq!(
            world.calls[..4],
            ["set 0 0", "animation 0 0", "set 0 1", "animation 0 1"]
        );
    }

    #[test]
    fn a_pair_with_no_match_registers_nothing_and_the_list_ends_at_set_0() {
        let story = first_set(story_cue_script);
        let mut world = Log::new();
        // The pair after the end is never read: its animation would match.
        world.lists = vec![vec![(10, story.0), (30, 0), (50, story.0)], vec![(10, 0)]];
        assert!(registered(&mut world, 0, 30).events.is_empty());
        assert_eq!(
            world.calls,
            ["set 0 0", "animation 0 0", "set 0 1"],
            "the list ends at the pair whose set is 0"
        );
        world.calls.clear();
        assert!(registered(&mut world, 1, 10).events.is_empty());
        assert_eq!(world.calls, ["set 1 0"], "an empty list reads one set");
    }

    #[test]
    fn a_cue_set_neither_switch_knows_registers_nothing() {
        let mut world = Log::new();
        world.lists = vec![vec![(10, -1), (0, 0)]];
        assert!(registered(&mut world, 0, 10).events.is_empty());
    }

    #[test]
    fn no_set_has_a_case_in_both_switches() {
        assert!(
            (i16::MIN..=i16::MAX)
                .map(CueSet)
                .all(|set| story_cue_script(set).is_none() || effect_cue_script(set).is_none())
        );
    }

    #[test]
    fn a_map_part_passes_both_words() {
        let mut world = Log::new();
        cue_map_part(&mut world, 4, -5);
        assert_eq!(world.calls, ["map 4 -5"]);
    }

    #[test]
    fn a_random_duration_applies_only_with_apply_0() {
        let mut world = Log::new();
        cue_random_duration(&mut world, MarkerId(3), 0, 256, 512);
        assert_eq!(world.calls, ["actor 3", "random 1 2", "duration 3 0.75"]);
        world.calls.clear();
        cue_random_duration(&mut world, MarkerId(3), 1, 256, 512);
        assert_eq!(world.calls, ["actor 3"]);
        world.calls.clear();
        cue_random_duration(&mut world, MarkerId(3), 0, 64, -128);
        assert_eq!(world.calls[1], "random 0.25 -0.5");
    }

    #[test]
    fn a_step_message_goes_to_the_marker() {
        let mut world = Log::new();
        cue_step_message(&mut world, MarkerId(6), 2);
        assert_eq!(world.calls, ["send 6 90 2"]);
    }

    fn row(curve: u32) -> ShakePresetRow {
        ShakePresetRow {
            amplitude: 1.5,
            ramp_change: 2.5,
            ramp_time: 3.5,
            decay: 4.5,
            curve,
            curve_count: 9,
            axis: 2,
        }
    }

    #[test]
    fn a_shake_row_with_a_curve_starts_a_curve_shake() {
        let mut world = Log::new();
        world.presets = vec![row(77)];
        cue_camera_shake(&mut world, MarkerId(0), ShakePreset(0));
        assert_eq!(world.calls, ["curve 2 1.5 3.5 77 9"]);
    }

    #[test]
    fn a_shake_row_without_a_curve_sets_what_it_gives() {
        let mut world = Log::new();
        world.presets = vec![
            row(0),
            ShakePresetRow {
                amplitude: -1.0,
                ..row(0)
            },
            ShakePresetRow {
                ramp_change: -1.0,
                ..row(0)
            },
            ShakePresetRow {
                decay: -1.0,
                ..row(0)
            },
        ];
        cue_camera_shake(&mut world, MarkerId(0), ShakePreset(0));
        assert_eq!(
            world.calls,
            [
                "shake 2",
                "amplitude 4 1.5",
                "ramp 4 2.5 3.5",
                "decay 4 4.5"
            ]
        );
        world.calls.clear();
        cue_camera_shake(&mut world, MarkerId(0), ShakePreset(1));
        assert_eq!(world.calls, ["shake 2", "ramp 4 2.5 3.5", "decay 4 4.5"]);
        world.calls.clear();
        cue_camera_shake(&mut world, MarkerId(0), ShakePreset(2));
        assert_eq!(world.calls, ["shake 2", "amplitude 4 1.5", "decay 4 4.5"]);
        world.calls.clear();
        cue_camera_shake(&mut world, MarkerId(0), ShakePreset(3));
        assert_eq!(
            world.calls,
            ["shake 2", "amplitude 4 1.5", "ramp 4 2.5 3.5"]
        );
    }
}
