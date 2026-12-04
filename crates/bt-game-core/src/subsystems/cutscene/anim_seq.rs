//! `subsystems::cutscene::anim_seq` (TU `overlays/an/seq.c`, overlay `anseq`): the event list of an
//! animated cutscene character. An event has an animation time (or none: every frame), a delay in
//! frames and an action. Once per frame the holder runs the list against the character's
//! animation controller: an event fires when the controller has just passed its time (or every
//! frame without a time); a delay counts frames down first, and an event with a delay fires once.
//! A global keeps the delay of the next push.
//!
//! # What is ported
//!
//! The 12 functions of the TU (`l2/anim_seq.md` C40 to C51): the list ([`AnimSequence`], its
//! methods [`AnimSequence::new`] and [`AnimSequence::clear`]), the push ([`push_anim_event`], which
//! stands for the three pushes with two, three and four words and for the three registrations of
//! `ch/anim.c`), the delay of the next push ([`set_anim_event_delay`]), the run
//! ([`run_anim_sequence`]) and the firing of one event (private). The global is the root's field
//! [`super::Cutscenes::anim_seq`] ([`AnimSeqState`]).
//!
//! # Equivalence decisions
//!
//! - **The handle** (`anseq_entrypoint_6` makes a handle of the movable heap, `_5` frees it, `_9`
//!   dereferences it) is the owner's `Option<AnimSequence>` (D-20): a holder takes the list out of
//!   its block, runs it and puts it back (R-object). `anseq_entrypoint_9` has no code of its own.
//! - **The callbacks** (a function pointer and up to four words, a count) are the closed enum
//!   [`CueAction`]: the count is the variant's, the words are typed fields. The original's switch
//!   on the count has the counts 0, 1 and 5 for nobody; they are not ported.
//! - **The mark byte** (`anseq_entrypoint_1`: +5 of an event, written 1 into the event pushed
//!   before when the time is -1) is not kept: nothing reads it (Q-4dL2-4), the byte is masked in
//!   the oracle. DEVIATIONS (P1-28): the write of mark 1 into the previously pushed event
//!   (possibly of another list, possibly freed by the vector's growth) is not reproduced.
//! - **The pending delay** is the original's `s32`; a push stores it `as u8`.
//! - **The run without a controller** (the original reads through a null controller pointer) is a
//!   glitch candidate: [`run_anim_sequence`] panics with "anim sequence without an animation
//!   controller" when a timed event needs the controller (Q-4dL2-12).
//! - **The cue types** (`CueCharacter`, [`ShakePreset`], [`AudioTarget`], [`FxCue`],
//!   [`LightCommand`]) belong to unit 3 (`l2/anim_cues`); they are declared minimally in its files
//!   because the actions hold them.

use super::CutsceneState;
use super::anim_sequence::{AnimSlotServices, clear_slot, random_slot, set_anim_slot};
use super::intro::anim_cues::ShakePreset;
use super::intro::cue_drivers::{AudioTarget, FxCue, LightCommand};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;

/// T6. What an event does when it fires: the closed set of the eleven callbacks the original
/// stores (O2); the argument count is the variant's (O10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueAction {
    /// `inantab_entrypoint_0` (two words; both pass through, Q-4dL2-9).
    MapPart { part: i32, value: i32 },
    /// `func_800BFCD0` (two words).
    SkyPart { part: i32, value: i32 },
    /// `inantab_entrypoint_2` (two words).
    StepMessage { marker: MarkerId, foot: i32 },
    /// `chanim_entrypoint_0` (two words).
    ClearSlot { marker: MarkerId, slot: i32 },
    /// `inantab_entrypoint_3` (three words; the first and the third are unread, the third is -1 in
    /// every push).
    CameraShake {
        marker: MarkerId,
        preset: ShakePreset,
    },
    /// `indrv_audio_entrypoint_0` (three words).
    Audio {
        marker: MarkerId,
        cue: i32,
        target: AudioTarget,
    },
    /// `indrv_fx_entrypoint_0` (three words).
    Fx {
        marker: MarkerId,
        fx: FxCue,
        bone: i32,
    },
    /// `indrv_lights_entrypoint_0` (three words).
    Lights {
        command: LightCommand,
        argument: i32,
        extra: i32,
    },
    /// `chanim_entrypoint_1` (three words).
    SetSlot {
        marker: MarkerId,
        slot: i32,
        value: i32,
    },
    /// `chanim_entrypoint_2` (three words).
    RandomSlot {
        marker: MarkerId,
        slot: i32,
        max: i32,
    },
    /// `inantab_entrypoint_1` (four words).
    RandomDuration {
        marker: MarkerId,
        apply: i32,
        min: i32,
        max: i32,
    },
}

/// T7. An event (0x1C bytes in the original; the mark byte at +5 is not kept, Q-4dL2-4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimEvent {
    /// The animation time; `None` is the original's -1.0: the event fires every frame.
    pub at: Option<f32>,
    /// Frames to wait; 0xFF is done.
    pub delay: u8,
    /// What the event does.
    pub action: CueAction,
}

/// T8. The event list (R-object): the original's handle and vector. A holder keeps
/// `Option<AnimSequence>`; `None` is the handle 0 (D-20).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimSequence {
    pub events: Vec<AnimEvent>,
}

/// T9. The global `B_80800490_anseq` (the root's field [`super::Cutscenes::anim_seq`]); the last
/// pushed event is not kept (Q-4dL2-4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimSeqState {
    /// The delay the next push stores (as a byte).
    pub pending_delay: i32,
}

/// The delay of an event that has fired (and never fires again).
const DONE: u8 = 0xFF;

impl AnimSequence {
    /// A new, empty list (the handle and a vector of capacity 2).
    #[doc(alias = "anseq_entrypoint_6")]
    #[doc(alias = "_anseq_entrypoint_6")]
    pub fn new() -> Self {
        Self {
            events: Vec::with_capacity(2),
        }
    }

    /// Empties the list.
    #[doc(alias = "anseq_entrypoint_0")]
    #[doc(alias = "_anseq_entrypoint_0")]
    pub fn clear(&mut self) {
        self.events.clear();
    }
}

/// What the event list asks of the rest of the game, one method per original callee of an
/// event's action or of the run (the concrete world forwards each to the item its doc names).
pub trait AnimSeqServices {
    /// `func_800BFCD0`: sets a part of the sky.
    fn set_sky_part(&mut self, part: i32, value: i32);
    /// `inantab_entrypoint_0` (`l2/anim_cues` F55).
    fn cue_map_part(&mut self, part: i32, value: i32);
    /// `inantab_entrypoint_1` (F56).
    fn cue_random_duration(&mut self, marker: MarkerId, apply: i32, min: i32, max: i32);
    /// `inantab_entrypoint_2` (F57).
    fn cue_step_message(&mut self, marker: MarkerId, foot: i32);
    /// `inantab_entrypoint_3` (F58; the first word, the marker, is unread there and passes through).
    fn cue_camera_shake(&mut self, marker: MarkerId, preset: ShakePreset);
    /// `indrv_audio_entrypoint_0` (F67).
    fn cue_audio(&mut self, marker: MarkerId, cue: i32, target: AudioTarget);
    /// `indrv_fx_entrypoint_0` (F69).
    fn cue_fx(&mut self, marker: MarkerId, fx: FxCue, bone: i32);
    /// `indrv_lights_entrypoint_0` (F70).
    fn cue_lights(&mut self, command: LightCommand, argument: i32, extra: i32);
    /// `func_80104248(actor) != 0`: whether the actor has an animation controller.
    fn has_animation_controller(&mut self, actor: ActorIndex) -> bool;
    /// `anctrl_isAt` of the actor's controller: whether it has just passed a time.
    fn controller_has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
}

/// The bound of the list's functions: the root's state and the services.
pub trait AnimSeqBounds: CutsceneState + AnimSeqServices + AnimSlotServices {}

impl<W> AnimSeqBounds for W where W: CutsceneState + AnimSeqServices + AnimSlotServices {}

/// Fires one event (`func_80800000_anseq`): the delay counts down, then the action runs.
#[doc(alias = "func_80800000_anseq")]
pub fn fire<W: AnimSeqBounds>(world: &mut W, event: &mut AnimEvent) {
    if event.delay != 0 {
        if event.delay == DONE {
            return;
        }
        event.delay -= 1;
        if event.delay != 0 {
            return;
        }
        event.delay = DONE;
    }
    run_action(world, event.action);
}

/// The action's call (the original's switch on the count and the call through the pointer).
fn run_action<W: AnimSeqBounds>(world: &mut W, action: CueAction) {
    match action {
        CueAction::MapPart { part, value } => world.cue_map_part(part, value),
        CueAction::SkyPart { part, value } => world.set_sky_part(part, value),
        CueAction::StepMessage { marker, foot } => world.cue_step_message(marker, foot),
        CueAction::ClearSlot { marker, slot } => clear_slot(world, marker, slot),
        CueAction::CameraShake { marker, preset } => world.cue_camera_shake(marker, preset),
        CueAction::Audio {
            marker,
            cue,
            target,
        } => world.cue_audio(marker, cue, target),
        CueAction::Fx { marker, fx, bone } => world.cue_fx(marker, fx, bone),
        CueAction::Lights {
            command,
            argument,
            extra,
        } => world.cue_lights(command, argument, extra),
        CueAction::SetSlot {
            marker,
            slot,
            value,
        } => set_anim_slot(world, marker, slot, value),
        CueAction::RandomSlot { marker, slot, max } => random_slot(world, marker, slot, max),
        CueAction::RandomDuration {
            marker,
            apply,
            min,
            max,
        } => world.cue_random_duration(marker, apply, min, max),
    }
}

/// Appends an event (`func_80800134_anseq`): the delay is the pending one (its low byte), then
/// the pending delay is 0. The three pushes with two, three and four words
/// (`anseq_entrypoint_2` to `_4`) and the three registrations of the slots' actions
/// (`chanim_entrypoint_3` to `_5`) are this function with the action. A time of -1.0 is the
/// event that fires every frame.
#[doc(alias = "func_80800134_anseq")]
#[doc(alias = "anseq_entrypoint_2")]
#[doc(alias = "_anseq_entrypoint_2")]
#[doc(alias = "anseq_entrypoint_3")]
#[doc(alias = "_anseq_entrypoint_3")]
#[doc(alias = "anseq_entrypoint_4")]
#[doc(alias = "_anseq_entrypoint_4")]
#[doc(alias = "chanim_entrypoint_3")]
#[doc(alias = "_chanim_entrypoint_3")]
#[doc(alias = "chanim_entrypoint_4")]
#[doc(alias = "_chanim_entrypoint_4")]
#[doc(alias = "chanim_entrypoint_5")]
#[doc(alias = "_chanim_entrypoint_5")]
pub fn push_anim_event<W: CutsceneState>(
    world: &mut W,
    sequence: &mut AnimSequence,
    time: f32,
    action: CueAction,
) {
    let state = &mut world.cutscenes_mut().anim_seq;
    let delay = state.pending_delay as u8;
    state.pending_delay = 0;
    sequence.events.push(AnimEvent {
        at: if time == -1.0 { None } else { Some(time) },
        delay,
        action,
    });
}

/// Stores the delay of the next push (`anseq_entrypoint_7`).
#[doc(alias = "anseq_entrypoint_7")]
#[doc(alias = "_anseq_entrypoint_7")]
pub fn set_anim_event_delay<W: CutsceneState>(world: &mut W, frames: i32) {
    world.cutscenes_mut().anim_seq.pending_delay = frames;
}

/// Fires every event whose time the actor's animation controller has just passed, and every
/// event without a time (`anseq_entrypoint_8`). The list is the holder's, taken out of its block.
///
/// # Panics
///
/// "anim sequence without an animation controller" when an event with a time meets an actor
/// without a controller (the original reads through a null pointer; glitch candidate).
#[doc(alias = "anseq_entrypoint_8")]
#[doc(alias = "_anseq_entrypoint_8")]
pub fn run_anim_sequence<W: AnimSeqBounds>(
    world: &mut W,
    sequence: &mut AnimSequence,
    actor: ActorIndex,
) {
    let controller = world.has_animation_controller(actor);
    for event in &mut sequence.events {
        let due = match event.at {
            None => true,
            Some(time) => {
                assert!(controller, "anim sequence without an animation controller");
                world.controller_has_passed(actor, time)
            }
        };
        if due {
            fire(world, event);
        }
    }
}

/// Frees a list (`anseq_entrypoint_5`): the owner drops it.
#[doc(alias = "anseq_entrypoint_5")]
#[doc(alias = "_anseq_entrypoint_5")]
pub fn free_anim_sequence_list(sequence: AnimSequence) {
    drop(sequence);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::cutscene::Cutscenes;
    use crate::subsystems::cutscene::anim_sequence::{
        AnimSlots, SLOT_COUNT, apply_anim_slots, free_anim_sequence, init_anim_sequence,
        update_anim_sequence,
    };
    use crate::subsystems::cutscene::intro::anim_cues::CueCharacter;

    /// A world that logs every service call as text (made-up values).
    struct Log {
        cutscenes: Cutscenes,
        calls: Vec<String>,
        slots: Vec<AnimSlots>,
        controller: bool,
        passed_at: Vec<u32>,
        animation: i32,
        random: i32,
    }

    impl Log {
        fn new() -> Self {
            Self {
                cutscenes: Cutscenes::default(),
                calls: Vec::new(),
                slots: vec![
                    AnimSlots {
                        sequence: Some(AnimSequence::new()),
                        slots: [0; SLOT_COUNT],
                        cues: None,
                        last_animation: 0,
                    };
                    2
                ],
                controller: true,
                passed_at: Vec::new(),
                animation: 0,
                random: 7,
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

    impl AnimSeqServices for Log {
        fn set_sky_part(&mut self, part: i32, value: i32) {
            self.calls.push(format!("sky {part} {value}"));
        }
        fn cue_map_part(&mut self, part: i32, value: i32) {
            self.calls.push(format!("map {part} {value}"));
        }
        fn cue_random_duration(&mut self, marker: MarkerId, apply: i32, min: i32, max: i32) {
            self.calls
                .push(format!("duration {} {apply} {min} {max}", marker.0));
        }
        fn cue_step_message(&mut self, marker: MarkerId, foot: i32) {
            self.calls.push(format!("step {} {foot}", marker.0));
        }
        fn cue_camera_shake(&mut self, marker: MarkerId, preset: ShakePreset) {
            self.calls.push(format!("shake {} {}", marker.0, preset.0));
        }
        fn cue_audio(&mut self, marker: MarkerId, cue: i32, target: AudioTarget) {
            self.calls
                .push(format!("audio {} {cue} {}", marker.0, target.0));
        }
        fn cue_fx(&mut self, marker: MarkerId, fx: FxCue, bone: i32) {
            self.calls.push(format!("fx {} {} {bone}", marker.0, fx.0));
        }
        fn cue_lights(&mut self, command: LightCommand, argument: i32, extra: i32) {
            self.calls
                .push(format!("lights {} {argument} {extra}", command.0));
        }
        fn has_animation_controller(&mut self, _: ActorIndex) -> bool {
            self.calls.push("controller".into());
            self.controller
        }
        fn controller_has_passed(&mut self, _: ActorIndex, time: f32) -> bool {
            self.calls.push(format!("passed {time}"));
            self.passed_at.contains(&(time as u32))
        }
    }

    impl AnimSlotServices for Log {
        fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
            self.calls.push(format!("actor {}", marker.0));
            ActorIndex(usize::from(marker.0))
        }
        fn anim_slots(&mut self, actor: ActorIndex) -> &mut AnimSlots {
            &mut self.slots[actor.0]
        }
        fn set_anim_slots(&mut self, actor: ActorIndex, slots: AnimSlots) {
            self.slots[actor.0] = slots;
        }
        fn animation_id(&mut self, _: ActorIndex) -> i32 {
            self.calls.push("animation".into());
            self.animation
        }
        fn marker_of_actor(&mut self, actor: ActorIndex) -> MarkerId {
            MarkerId(actor.0 as u8)
        }
        fn next_int_in(&mut self, lo: i32, hi: i32) -> i32 {
            self.calls.push(format!("random {lo} {hi}"));
            self.random
        }
        fn copy_part_selectors(&mut self, slots: &[i32; SLOT_COUNT]) {
            self.calls.push(format!("selectors {}", slots[3]));
        }
        fn register_anim_cues(
            &mut self,
            cues: CueCharacter,
            marker: MarkerId,
            sequence: &mut AnimSequence,
            animation: i16,
        ) {
            self.calls
                .push(format!("register {} {} {animation}", cues.0, marker.0));
            sequence.events.push(AnimEvent {
                at: Some(1.0),
                delay: 0,
                action: CueAction::MapPart { part: 1, value: 2 },
            });
        }
    }

    fn map_part() -> CueAction {
        CueAction::MapPart { part: 3, value: 4 }
    }

    fn event(delay: u8) -> AnimEvent {
        AnimEvent {
            at: None,
            delay,
            action: map_part(),
        }
    }

    #[test]
    fn an_event_without_a_delay_fires_every_time() {
        let mut world = Log::new();
        let mut event = event(0);
        fire(&mut world, &mut event);
        fire(&mut world, &mut event);
        assert_eq!(world.calls, ["map 3 4", "map 3 4"]);
        assert_eq!(event.delay, 0);
    }

    #[test]
    fn a_delay_counts_down_and_fires_once() {
        let mut world = Log::new();
        let mut event = event(2);
        fire(&mut world, &mut event);
        assert_eq!((event.delay, world.calls.len()), (1, 0));
        fire(&mut world, &mut event);
        assert_eq!((event.delay, world.calls.len()), (0xFF, 1));
        fire(&mut world, &mut event);
        assert_eq!((event.delay, world.calls.len()), (0xFF, 1));
    }

    #[test]
    fn a_delay_of_one_fires_at_once() {
        let mut world = Log::new();
        let mut event = event(1);
        fire(&mut world, &mut event);
        assert_eq!((event.delay, world.calls.len()), (0xFF, 1));
    }

    #[test]
    fn every_action_calls_its_service() {
        let mut world = Log::new();
        let marker = MarkerId(1);
        for action in [
            CueAction::MapPart { part: 1, value: 2 },
            CueAction::SkyPart { part: 3, value: 4 },
            CueAction::StepMessage { marker, foot: 5 },
            CueAction::CameraShake {
                marker,
                preset: ShakePreset(6),
            },
            CueAction::Audio {
                marker,
                cue: 7,
                target: AudioTarget(8),
            },
            CueAction::Fx {
                marker,
                fx: FxCue(9),
                bone: 10,
            },
            CueAction::Lights {
                command: LightCommand(11),
                argument: 12,
                extra: 13,
            },
            CueAction::RandomDuration {
                marker,
                apply: 14,
                min: 15,
                max: 16,
            },
        ] {
            fire(
                &mut world,
                &mut AnimEvent {
                    at: None,
                    delay: 0,
                    action,
                },
            );
        }
        assert_eq!(
            world.calls,
            [
                "map 1 2",
                "sky 3 4",
                "step 1 5",
                "shake 1 6",
                "audio 1 7 8",
                "fx 1 9 10",
                "lights 11 12 13",
                "duration 1 14 15 16"
            ]
        );
    }

    #[test]
    fn the_slot_actions_write_the_slots_of_the_markers_actor() {
        let mut world = Log::new();
        let marker = MarkerId(1);
        for (action, slot) in [
            (
                CueAction::SetSlot {
                    marker,
                    slot: 3,
                    value: 9,
                },
                3,
            ),
            (
                CueAction::RandomSlot {
                    marker,
                    slot: 4,
                    max: 5,
                },
                4,
            ),
            (CueAction::ClearSlot { marker, slot: 3 }, 3),
        ] {
            fire(
                &mut world,
                &mut AnimEvent {
                    at: None,
                    delay: 0,
                    action,
                },
            );
            let _ = slot;
        }
        assert_eq!(world.slots[1].slots[3], 0);
        assert_eq!(world.slots[1].slots[4], 7);
        assert_eq!(world.slots[0].slots[3], 0);
        assert_eq!(world.calls, ["actor 1", "actor 1", "random 0 6", "actor 1"]);
    }

    #[test]
    fn a_random_slot_of_the_largest_maximum_wraps() {
        let mut world = Log::new();
        random_slot(&mut world, MarkerId(0), 0, i32::MAX);
        assert_eq!(world.calls, ["actor 0", "random 0 -2147483648"]);
    }

    #[test]
    #[should_panic(expected = "anim slot outside the 60 part selectors")]
    fn a_slot_past_the_block_panics() {
        set_anim_slot(&mut Log::new(), MarkerId(0), 60, 1);
    }

    #[test]
    #[should_panic(expected = "anim slot outside the 60 part selectors")]
    fn a_negative_slot_panics() {
        set_anim_slot(&mut Log::new(), MarkerId(0), -1, 1);
    }

    #[test]
    fn the_last_slot_is_the_59th() {
        let mut world = Log::new();
        set_anim_slot(&mut world, MarkerId(0), 59, 8);
        assert_eq!(world.slots[0].slots[59], 8);
    }

    #[test]
    fn a_push_stores_the_pending_delay_once() {
        let mut world = Log::new();
        let mut list = AnimSequence::new();
        set_anim_event_delay(&mut world, 0x1_0005);
        push_anim_event(&mut world, &mut list, 2.5, map_part());
        push_anim_event(&mut world, &mut list, -1.0, map_part());
        assert_eq!(list.events[0].delay, 5);
        assert_eq!(list.events[0].at, Some(2.5));
        assert_eq!(list.events[1].delay, 0);
        assert_eq!(list.events[1].at, None);
        assert_eq!(world.cutscenes.anim_seq.pending_delay, 0);
    }

    #[test]
    fn a_push_grows_the_list_in_order() {
        let mut world = Log::new();
        let mut list = AnimSequence::new();
        for n in 0..9 {
            push_anim_event(&mut world, &mut list, n as f32, map_part());
        }
        assert_eq!(list.events.len(), 9);
        assert_eq!(list.events[8].at, Some(8.0));
        list.clear();
        assert!(list.events.is_empty());
    }

    #[test]
    fn the_run_fires_the_passed_and_the_untimed_events_in_order() {
        let mut world = Log::new();
        world.passed_at = vec![2];
        let mut list = AnimSequence::new();
        push_anim_event(
            &mut world,
            &mut list,
            1.0,
            CueAction::SkyPart { part: 1, value: 1 },
        );
        push_anim_event(
            &mut world,
            &mut list,
            2.0,
            CueAction::SkyPart { part: 2, value: 2 },
        );
        push_anim_event(
            &mut world,
            &mut list,
            -1.0,
            CueAction::SkyPart { part: 3, value: 3 },
        );
        run_anim_sequence(&mut world, &mut list, ActorIndex(0));
        assert_eq!(
            world.calls,
            ["controller", "passed 1", "passed 2", "sky 2 2", "sky 3 3"]
        );
    }

    #[test]
    fn an_empty_list_runs_nothing() {
        let mut world = Log::new();
        run_anim_sequence(&mut world, &mut AnimSequence::new(), ActorIndex(0));
        assert_eq!(world.calls, ["controller"]);
    }

    #[test]
    fn untimed_events_run_without_a_controller() {
        let mut world = Log::new();
        world.controller = false;
        let mut list = AnimSequence::new();
        push_anim_event(&mut world, &mut list, -1.0, map_part());
        run_anim_sequence(&mut world, &mut list, ActorIndex(0));
        assert_eq!(world.calls, ["controller", "map 3 4"]);
    }

    #[test]
    #[should_panic(expected = "anim sequence without an animation controller")]
    fn a_timed_event_without_a_controller_panics() {
        let mut world = Log::new();
        world.controller = false;
        let mut list = AnimSequence::new();
        push_anim_event(&mut world, &mut list, 1.0, map_part());
        run_anim_sequence(&mut world, &mut list, ActorIndex(0));
    }

    #[test]
    fn the_block_starts_empty_and_with_a_list_for_a_cue_character() {
        let mut world = Log::new();
        world.slots[1].slots[5] = 3;
        init_anim_sequence(&mut world, ActorIndex(1), None);
        assert_eq!(world.slots[1].sequence, None);
        assert_eq!(world.slots[1].slots, [0; SLOT_COUNT]);
        assert_eq!(world.slots[1].cues, None);
        init_anim_sequence(&mut world, ActorIndex(1), Some(CueCharacter(4)));
        assert_eq!(world.slots[1].sequence, Some(AnimSequence::new()));
        assert_eq!(world.slots[1].cues, Some(CueCharacter(4)));
        assert_eq!(world.slots[1].last_animation, 0);
    }

    #[test]
    fn freeing_empties_the_handle() {
        let mut world = Log::new();
        free_anim_sequence(&mut world, ActorIndex(1));
        assert_eq!(world.slots[1].sequence, None);
        free_anim_sequence(&mut world, ActorIndex(1));
        assert!(world.slots[0].sequence.is_some());
    }

    #[test]
    fn the_selectors_go_to_the_draw_only_with_a_controller_and_a_list() {
        let mut world = Log::new();
        world.slots[0].slots[3] = 11;
        apply_anim_slots(&mut world, ActorIndex(0));
        world.controller = false;
        apply_anim_slots(&mut world, ActorIndex(0));
        world.controller = true;
        world.slots[0].sequence = None;
        apply_anim_slots(&mut world, ActorIndex(0));
        assert_eq!(
            world.calls,
            ["controller", "selectors 11", "controller", "controller"]
        );
    }

    #[test]
    fn an_update_without_a_controller_or_a_list_does_nothing() {
        let mut world = Log::new();
        world.controller = false;
        world.animation = 5;
        update_anim_sequence(&mut world, ActorIndex(0));
        world.controller = true;
        world.slots[0].sequence = None;
        update_anim_sequence(&mut world, ActorIndex(0));
        assert_eq!(world.calls, ["controller", "controller"]);
        assert_eq!(world.slots[0].last_animation, 0);
    }

    #[test]
    fn a_new_animation_clears_the_list_and_registers_the_cues() {
        let mut world = Log::new();
        world.animation = 0x1_0002;
        world.slots[0].cues = Some(CueCharacter(3));
        let mut list = AnimSequence::new();
        push_anim_event(
            &mut world,
            &mut list,
            -1.0,
            CueAction::SkyPart { part: 9, value: 9 },
        );
        world.slots[0].sequence = Some(list);
        update_anim_sequence(&mut world, ActorIndex(0));
        assert_eq!(world.slots[0].last_animation, 0x1_0002);
        assert_eq!(
            world.calls,
            [
                "controller",
                "animation",
                "register 3 0 2",
                "controller",
                "passed 1"
            ]
        );
        let list = world.slots[0].sequence.as_ref().expect("the list is back");
        assert_eq!(list.events.len(), 1);
        assert_eq!(list.events[0].at, Some(1.0));
    }

    #[test]
    fn the_same_animation_keeps_the_list_and_runs_it() {
        let mut world = Log::new();
        world.animation = 4;
        world.slots[0].last_animation = 4;
        world.slots[0].cues = Some(CueCharacter(3));
        let mut list = AnimSequence::new();
        push_anim_event(
            &mut world,
            &mut list,
            -1.0,
            CueAction::SkyPart { part: 9, value: 9 },
        );
        world.slots[0].sequence = Some(list);
        update_anim_sequence(&mut world, ActorIndex(0));
        assert_eq!(
            world.calls,
            ["controller", "animation", "controller", "sky 9 9"]
        );
        assert_eq!(
            world.slots[0].sequence.as_ref().map(|l| l.events.len()),
            Some(1)
        );
    }

    #[test]
    fn a_new_animation_without_a_cue_character_clears_only() {
        let mut world = Log::new();
        world.animation = 4;
        let mut list = AnimSequence::new();
        push_anim_event(&mut world, &mut list, 1.0, map_part());
        world.slots[0].sequence = Some(list);
        update_anim_sequence(&mut world, ActorIndex(0));
        assert_eq!(world.slots[0].last_animation, 4);
        assert_eq!(world.slots[0].sequence, Some(AnimSequence::new()));
        assert_eq!(world.calls, ["controller", "animation", "controller"]);
    }
}
