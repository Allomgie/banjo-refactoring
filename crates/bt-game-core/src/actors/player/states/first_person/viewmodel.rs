//! `actors::player::states::first_person::viewmodel` (TU `bs/firstp.c`): the blaster as the
//! player sees it, played by the player's second animation controller.
//!
//! Declared empty by wave 4d's step 4d-0; the plan `plans/4d/s5/viewmodel.md` fills it. Wave
//! 4d's step K-S5 ported the functions the cycle's other units call forward: the controller's
//! plays and holds ([`play_view_model_animation`], [`hold_view_model_animation`],
//! [`play_loop_at_current_time`]), the posing flag ([`set_posing`]), the script's start, step
//! and stop ([`start_view_model_script`], [`step_view_model_script`],
//! [`stop_view_model_script`]), the idle loop ([`play_idle_loop`]) and the two tables the
//! script and the idle loop read ([`FirstPersonTables::script`],
//! [`FirstPersonTables::idle_loop`]).
//!
//! Equivalence decisions:
//! - The five play helpers (`func_808002CC`, `_0340`, `_03B4`, `_0424`, `_0488`) differ only in
//!   an optional smooth-transition-off call, an optional start and the playback type; they are
//!   one function, [`play_view_model_animation`], that keeps the one order of their setters.
//!   Three of the five (`_02CC`, `_0340`, `_0488`) are called by later units of the cycle; their
//!   aliases are on this item.
//! - The script's state is three words of the player's scratch: +0x15C the phase
//!   (`ScriptPhase`: 0 holds, 1 runs a timer, 2 plays), +0x160 the index of the next step and
//!   +0x16C the timer (`StateScratch`).
//! - The playback types the original passes as the literals 1, 2 and 3 are
//!   [`PlaybackType::Once`], [`PlaybackType::Loop`] and [`PlaybackType::Stopped`].
//! - A character without a script (character 0's entry is null) reads through NULL in the
//!   original; the port panics.
//! - `func_80800290`'s third parameter is the duration passed as the float's bits; the port
//!   takes the `f32`.

use super::{
    FirstPersonCharacter, FirstPersonStateBounds, FirstPersonTables, character, memory_mut, tables,
};
use crate::actors::framework::world::EngineWorld;
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_render::animation::controller::{AnimationController, PlaybackType};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// The script's timer when it starts (`func_80808C48`'s literal): a step without a timer of its
/// own never reads it before the first step stores it.
const SCRIPT_START_TIMER: f32 = 5.0;

/// The view model's ROM tables that the ported functions read (T1): the scripts and the idle
/// loops. The units that read more of the overlay's tables add their fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewModelTables {
    /// `D_8080AFB4` and its rows: the script per character (`None` for the table's null).
    pub scripts: Vec<Option<Vec<ScriptStep>>>,
    /// `D_8080AFCC`: the idle loop per character.
    pub idle_loops: Vec<IdleLoop>,
}

/// A step of a view model script (T2; `FirstPersonScriptStep1612`). The step after the last
/// has animation 0; its `flags` is then the index the script starts again at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScriptStep {
    /// The animation to play (0 ends the script).
    pub animation: i16,
    /// Bit 0 holds the animation at its end, bit 1 (value 2) runs the timer.
    pub flags: i16,
    /// The animation's duration, also the timer's start.
    pub duration: f32,
}

impl ScriptStep {
    /// Whether the animation is held at its end (bit 0 of the flags).
    fn holds_at_end(self) -> bool {
        self.flags & 1 != 0
    }

    /// Whether the step runs the script's timer (bit 1 of the flags).
    fn runs_timer(self) -> bool {
        self.flags & 2 != 0
    }

    /// The phase the step leaves the script in: the original sets playing, then hold for a
    /// held step, then timed for a timed one; the last it set stays.
    fn phase(self) -> ScriptPhase {
        if self.runs_timer() {
            ScriptPhase::Timed
        } else if self.holds_at_end() {
            ScriptPhase::Hold
        } else {
            ScriptPhase::Playing
        }
    }
}

/// The idle loop of a character (T3): the animation and its duration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IdleLoop {
    pub animation: i16,
    pub duration: f32,
}

/// What the view model's script is doing (scratch word 0, +0x15C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum ScriptPhase {
    /// The step's animation is held at its end.
    Hold = 0,
    /// The step runs a timer.
    Timed = 1,
    /// The step's animation plays.
    Playing = 2,
}

impl FirstPersonTables {
    /// The character's script (`func_808024DC`); `None` for character 0, whose entry is the
    /// table's null.
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_808024DC_bsfirstp")]
    pub fn script(&self, character: FirstPersonCharacter) -> Option<&[ScriptStep]> {
        let scripts = &self.view_model.scripts;
        scripts[character.row("script", scripts.len())].as_deref()
    }

    /// The character's idle loop (`func_80802508`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802508_bsfirstp")]
    pub fn idle_loop(&self, character: FirstPersonCharacter) -> IdleLoop {
        let loops = &self.view_model.idle_loops;
        loops[character.row("idle loop", loops.len())]
    }
}

/// The view model's script ends and the posing stops (`func_808001D0`).
#[doc(alias = "func_808001D0_bsfirstp")]
pub fn stop_view_model_script<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    start_view_model_script(world, player);
    set_posing(world, player, false);
}

/// Holds the view model's animation where it is: the second controller stops
/// (`func_808001FC`).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[doc(alias = "func_808001FC_bsfirstp")]
pub fn hold_view_model_animation<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    secondary_controller(world, player).set_playback_type(PlaybackType::Stopped);
}

/// Plays the arms' loop from the timer they have, over a duration (`func_80800290`).
#[doc(alias = "func_80800290_bsfirstp")]
pub fn play_loop_at_current_time<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    let arms = &mut world.player_mut(player).animation;
    let start = arms.timer();
    arms.play_loop_smooth_from(&settings, animation, duration, start);
}

/// Plays an animation on the view model's controller: it resets, turns the smooth transition
/// off when asked, sets the animation, the duration, the start when given and the playback
/// type, and starts. The five original helpers are the parameters' combinations:
/// `func_808002CC` (a start, looping), `func_80800340` (a start, once), `func_808003B4` (no
/// smooth transition, once), `func_80800424` (once) and `func_80800488` (no smooth
/// transition, looping).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[doc(alias = "func_808002CC_bsfirstp")]
#[doc(alias = "func_80800340_bsfirstp")]
#[doc(alias = "func_808003B4_bsfirstp")]
#[doc(alias = "func_80800424_bsfirstp")]
#[doc(alias = "func_80800488_bsfirstp")]
pub fn play_view_model_animation<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
    start: Option<f32>,
    smooth_off: bool,
    playback: PlaybackType,
) {
    let settings = *world.animation_settings();
    let controller = secondary_controller(world, player);
    controller.reset(&settings);
    if smooth_off {
        controller.set_smooth_transition(false);
    }
    controller.set_animation_index(animation as i16);
    controller.set_duration(duration);
    if let Some(start) = start {
        controller.set_start(start);
    }
    controller.set_playback_type(playback);
    controller.start();
}

/// Sets whether the view model poses (`func_80800858`).
#[doc(alias = "func_80800858_bsfirstp")]
pub fn set_posing<W: PlayersState>(world: &mut W, player: PlayerSlot, posing: bool) {
    memory_mut(world, player).posing = i32::from(posing);
}

/// Starts the view model's script over: the first step plays without the smooth transition,
/// the idle loop plays on the arms and both controllers evaluate (`func_80808C48`).
#[doc(alias = "func_80808C48_bsfirstp")]
pub fn start_view_model_script<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[1] = 0;
    scratch.floats[0] = SCRIPT_START_TIMER;
    step_view_model_script(world, player, false);
    play_idle_loop(world, player);
    evaluate_primary(world, player);
    evaluate_secondary_controller(world, player);
}

/// Plays the script's next step (`func_80808CAC`): the animation (with the smooth transition
/// when `smooth`), then the phase the step's flags ask for, then the wrap to the script's start
/// when the next step ends it.
///
/// # Panics
///
/// For a character without a script, and where the index is beyond the script (the original
/// reads past the table).
#[doc(alias = "func_80808CAC_bsfirstp")]
pub fn step_view_model_script<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    smooth: bool,
) {
    let character = character(world, player);
    let script = tables(world)
        .script(character)
        .unwrap_or_else(|| panic!("first_person: character {} has no script", character.0));
    let index = world.player(player).scratch.words[1] as usize;
    let step = script[index];
    let next = script[index + 1];
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[1] = scratch.words[1].wrapping_add(1);
    play_view_model_animation(
        world,
        player,
        i32::from(step.animation),
        step.duration,
        None,
        !smooth,
        PlaybackType::Once,
    );
    if step.holds_at_end() {
        hold_view_model_animation(world, player);
    }
    if step.runs_timer() {
        world.player_mut(player).scratch.floats[0] = step.duration;
    }
    set_phase(world, player, step.phase());
    if next.animation == 0 {
        world.player_mut(player).scratch.words[1] = i32::from(next.flags) as u32;
    }
}

/// Plays the character's idle loop on the arms, with the smooth transition (`func_80808D80`).
#[doc(alias = "func_80808D80_bsfirstp")]
pub fn play_idle_loop<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let idle = tables(world).idle_loop(character(world, player));
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        i32::from(idle.animation),
        idle.duration,
    );
}

fn set_phase<W: PlayersState>(world: &mut W, player: PlayerSlot, phase: ScriptPhase) {
    world.player_mut(player).scratch.words[0] = phase as u32;
}

/// The view model's controller.
///
/// # Panics
///
/// Without a second controller.
fn secondary_controller<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
) -> &mut AnimationController<W> {
    world
        .player_mut(player)
        .animation
        .secondary_mut()
        .expect("first_person: the player has no second animation controller")
}

/// Evaluates the primary controller (`func_8008B304` on `baanim_getAnimCtrlPtr`).
fn evaluate_primary<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    crate::actors::player::appearance::animation::evaluate_animation(world, player);
}

/// Evaluates the second controller (`func_8008B304` on `func_8008D04C`), without making its
/// pose the variant of the next model's bones, as `evaluate_secondary` does.
///
/// # Panics
///
/// Without a second controller.
fn evaluate_secondary_controller<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let mut controller = world
        .player_mut(player)
        .animation
        .secondary
        .take()
        .expect("first_person: the player has no second animation controller");
    let mut cache = std::mem::take(EngineWorld::pose_cache_mut(world));
    // As the animation module's own helper: the controller goes back into its block when the
    // evaluation panics.
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        controller.evaluate(&mut cache, world);
    }));
    *EngineWorld::pose_cache_mut(world) = cache;
    world.player_mut(player).animation.secondary = Some(controller);
    if let Err(panic) = outcome {
        resume_unwind(panic);
    }
}

#[cfg(test)]
mod tests {
    use super::super::memory;
    use super::super::testing::{Probe, SLOT};
    use super::*;

    fn tables() -> FirstPersonTables {
        let step = |animation, flags, duration| ScriptStep {
            animation,
            flags,
            duration,
        };
        FirstPersonTables {
            view_model: ViewModelTables {
                scripts: vec![
                    None,
                    Some(vec![step(1, 0, 1.0), step(0, 0, 0.0)]),
                    Some(vec![step(2, 1, 2.0), step(0, 0, 0.0)]),
                ],
                idle_loops: vec![
                    IdleLoop::default(),
                    IdleLoop {
                        animation: 7,
                        duration: 3.0,
                    },
                    IdleLoop {
                        animation: 8,
                        duration: 4.0,
                    },
                ],
            },
            ..FirstPersonTables::default()
        }
    }

    #[test]
    fn the_scripts_and_idle_loops_are_the_characters() {
        let tables = tables();
        assert_eq!(tables.script(FirstPersonCharacter(0)), None);
        assert_eq!(
            tables
                .script(FirstPersonCharacter(2))
                .map(|script| script[0].animation),
            Some(2)
        );
        assert_eq!(tables.idle_loop(FirstPersonCharacter(1)).animation, 7);
    }

    #[test]
    #[should_panic(expected = "outside the idle loop table")]
    fn an_idle_loop_beyond_the_table_panics() {
        let _ = tables().idle_loop(FirstPersonCharacter(3));
    }

    #[test]
    fn a_steps_flags_pick_the_phase_that_was_set_last() {
        let step = |flags| ScriptStep {
            flags,
            ..ScriptStep::default()
        };
        assert_eq!(step(0).phase(), ScriptPhase::Playing);
        assert_eq!(step(1).phase(), ScriptPhase::Hold);
        assert_eq!(step(2).phase(), ScriptPhase::Timed);
        assert_eq!(step(3).phase(), ScriptPhase::Timed);
        assert_eq!(
            [step(0), step(1), step(2), step(3)].map(ScriptStep::holds_at_end),
            [false, true, false, true]
        );
        assert_eq!(
            [step(0), step(1), step(2), step(3)].map(ScriptStep::runs_timer),
            [false, false, true, true]
        );
        // The other bits of the flags are not the step's.
        assert_eq!(step(4).phase(), ScriptPhase::Playing);
    }

    /// A world whose player (character 1) has a second controller and plays `script`.
    fn world_with_script(script: Vec<ScriptStep>) -> Probe {
        let mut world = Probe::new();
        world.tables.view_model.scripts = vec![None, Some(script)];
        let settings = world.settings;
        let player = world.player_mut(SLOT);
        player.common.set_first_person_character(1);
        player.animation.secondary = Some(AnimationController::new(
            &mut bt_render::animation::pose_cache::PoseCache::default(),
            &settings,
        ));
        world
    }

    #[test]
    fn a_step_plays_its_animation_and_leaves_the_phase_its_flags_ask_for() {
        let script = |flags| {
            vec![
                ScriptStep {
                    animation: 5,
                    flags,
                    duration: 2.5,
                },
                ScriptStep {
                    animation: 6,
                    flags: 0,
                    duration: 1.0,
                },
                ScriptStep {
                    animation: 0,
                    flags: 7,
                    duration: 0.0,
                },
            ]
        };
        for flags in 0..4 {
            let mut world = world_with_script(script(flags));
            world.player_mut(SLOT).scratch.floats[0] = 9.0;
            step_view_model_script(&mut world, SLOT, true);
            let player = world.player(SLOT);
            let controller = player.animation.secondary.as_ref().expect("the controller");
            assert_eq!(controller.animation_index(), 5, "flags {flags}");
            assert_eq!(
                controller.playback_type() == PlaybackType::Stopped,
                flags & 1 != 0,
                "flags {flags}"
            );
            assert_eq!(
                player.scratch.floats[0],
                if flags & 2 != 0 { 2.5 } else { 9.0 },
                "flags {flags}"
            );
            let phase = match flags {
                0 => ScriptPhase::Playing,
                1 => ScriptPhase::Hold,
                _ => ScriptPhase::Timed,
            };
            assert_eq!(player.scratch.words[0], phase as u32, "flags {flags}");
            assert_eq!(player.scratch.words[1], 1, "flags {flags}");
        }
    }

    #[test]
    fn the_step_before_the_end_wraps_to_the_index_the_end_names() {
        let mut world = world_with_script(vec![
            ScriptStep {
                animation: 5,
                flags: 0,
                duration: 1.0,
            },
            ScriptStep {
                animation: 0,
                flags: 7,
                duration: 0.0,
            },
        ]);
        step_view_model_script(&mut world, SLOT, false);
        assert_eq!(world.player(SLOT).scratch.words[1], 7);
    }

    #[test]
    #[should_panic(expected = "character 0 has no script")]
    fn a_character_without_a_script_panics() {
        let mut world = world_with_script(Vec::new());
        world.player_mut(SLOT).common.set_first_person_character(0);
        step_view_model_script(&mut world, SLOT, false);
    }

    #[test]
    fn the_posing_flag_is_stored_as_a_word() {
        let mut world = Probe::new();
        set_posing(&mut world, SLOT, true);
        assert_eq!(memory(&world, SLOT).posing, 1);
        set_posing(&mut world, SLOT, false);
        assert_eq!(memory(&world, SLOT).posing, 0);
    }
}
