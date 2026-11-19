//! The draw of an actor's model (`core2/1EDAEA0.c`): the standard pre-draw,
//! the draw with a hook, the draw offset, the draw modes and the eye blink's
//! draw. Wave 4a, group 1 (`model_draw.md`, §6, which names the file
//! `draw.rs`; group 3's [`draw`](super::draw) holds the kind's draw hook and
//! the actors' entry into the draw, so this file has another name).
//!
//! Step K0-g1 ports `func_80101918` ([`draw_offset`]), `func_80101934`
//! ([`run_draw_mode`]) and, with it, the two hooks of the draw-mode table
//! `D_801243E8` that it calls, `func_80101A50` ([`blink_eyes`]) and
//! `func_80101BA0` ([`shut_eyes`]). The plan leaves the two hooks to the
//! unit's rest, but the original reaches them only through the table (data,
//! not a call in `func_80101934`), so the dependency scan did not see them
//! and `run_draw_mode` cannot be compared without them (see the report's
//! deviations). The accessors of the route block (`func_801015B0`,
//! `func_801015BC`) are merged into
//! [`KitState::routes`](super::state::KitState).
//!
//! - **\[E\]** The draw-mode table `D_801243E8` of the original has six
//!   entries, `{ none, blink, eyes shut, none, none, none }`, and the draw mode
//!   is four bits of the behaviour word; the call is made for every mode
//!   except 0. The port's [`DrawMode`] has the three modes with a hook; any
//!   other mode panics with a message.
//! - **\[G\]** Draw modes 3 to 5 call a NULL entry and 6 to 15 an entry
//!   behind the table (whatever data lies there); no actor of the game has such
//!   a mode (the setter, group 3's `func_8010A85C`, is called with the
//!   constants of the kinds). Latent; the port panics (DEVIATIONS §1).

use super::array::ActorIndex;
use super::world::{ActorWorld, EngineWorld, Framework, ModelRenderWorld};

/// The eye blink's state 0: waiting for the next blink (presentation bits 13
/// and 12).
const BLINK_WAITING: u32 = 0;
/// The eye blink's state 1: closing (the step counts up to 3).
const BLINK_CLOSING: u32 = 1;
/// The eye blink's state 2: opening (the step counts down to 0).
const BLINK_OPENING: u32 = 2;
/// The step at which a closing blink turns to opening.
const BLINK_LAST_STEP: u32 = 3;
/// The random number under which a waiting blink starts.
const BLINK_CHANCE: f32 = 0.03;

/// The hook of an actor's draw mode (behaviour bits 3 to 0, O2: the field is
/// four raw bits that group 3 sets; the mode is derived at the point of use).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawMode {
    /// 0: no hook.
    Plain,
    /// 1: the eyes blink ([`blink_eyes`]).
    Blinking,
    /// 2: the eyes are shut ([`shut_eyes`]).
    EyesShut,
    /// 3 to 15: no hook (a NULL or a stray entry of the original's table).
    Invalid(u32),
}

impl DrawMode {
    /// The mode of the four bits of the behaviour word.
    pub fn of(bits: u32) -> DrawMode {
        match bits & 0xF {
            0 => DrawMode::Plain,
            1 => DrawMode::Blinking,
            2 => DrawMode::EyesShut,
            other => DrawMode::Invalid(other),
        }
    }
}

/// The draw offset: sets its second number to -4 over the scale and returns
/// both numbers (the first is the offset the world loaded, 0 in the game's
/// data).
///
/// A scale of 0 gives infinity, as the original's float division does.
#[doc(alias = "func_80101918")]
pub fn draw_offset(framework: &mut Framework, scale: f32) -> [f32; 2] {
    framework.body.draw_offset[1] = -4.0 / scale;
    framework.body.draw_offset
}

/// Runs the hook of the actor's draw mode: nothing for a plain actor, the
/// eye blink or the shut eyes.
///
/// # Panics
///
/// For a draw mode of 3 to 15 ("draw mode N has no hook"): the original
/// calls a NULL entry of its table or an entry behind it.
#[doc(alias = "func_80101934")]
pub fn run_draw_mode<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + EngineWorld + ModelRenderWorld,
{
    match DrawMode::of(world.actors().get(actor).behaviour.draw_mode()) {
        DrawMode::Plain => {}
        DrawMode::Blinking => blink_eyes(world, actor),
        DrawMode::EyesShut => shut_eyes(world),
        DrawMode::Invalid(mode) => no_hook(mode),
    }
}

/// The stop of a draw mode without a hook.
fn no_hook(mode: u32) -> ! {
    panic!(
        "run_draw_mode: draw mode {mode} has no hook (the original calls an empty or stray entry of its table)"
    )
}

/// The eye blink's state machine of the actor's draw, then the two eye parts
/// are set to the frame of the step. The state changes only for an actor that
/// was not drawn in this frame: waiting starts a blink when the next random
/// number is below 0.03, closing counts the step up to 3 and turns to opening,
/// opening counts it down (three bits) and turns to waiting at 0.
#[doc(alias = "func_80101A50")]
pub fn blink_eyes<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + EngineWorld + ModelRenderWorld,
{
    let this = world.actors().get(actor);
    let mut presentation = this.presentation;
    if !this.activity.drawn_this_frame() {
        match presentation.blink_state() {
            BLINK_WAITING => {
                if world.rng_mut().next_unit() < BLINK_CHANCE {
                    presentation.set_blink_state(BLINK_CLOSING);
                }
            }
            BLINK_CLOSING => {
                if presentation.blink_step() == BLINK_LAST_STEP {
                    presentation.set_blink_state(BLINK_OPENING);
                } else {
                    presentation.set_blink_step(presentation.blink_step() + 1);
                }
            }
            BLINK_OPENING => {
                presentation.set_blink_step(presentation.blink_step().wrapping_sub(1));
                if presentation.blink_step() == 0 {
                    presentation.set_blink_state(BLINK_WAITING);
                }
            }
            _ => {}
        }
        world.actors_mut().get_mut(actor).presentation = presentation;
    }
    let frame = presentation.blink_step() as i32 + 1;
    world.set_part_selector(1, frame);
    world.set_part_selector(2, frame);
}

/// Sets both eye parts to the shut frame (4).
#[doc(alias = "func_80101BA0")]
pub fn shut_eyes<W: ModelRenderWorld>(world: &mut W) {
    world.set_part_selector(1, 4);
    world.set_part_selector(2, 4);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draw_mode_is_four_bits() {
        assert_eq!(DrawMode::of(0), DrawMode::Plain);
        assert_eq!(DrawMode::of(1), DrawMode::Blinking);
        assert_eq!(DrawMode::of(2), DrawMode::EyesShut);
        assert_eq!(DrawMode::of(3), DrawMode::Invalid(3));
        assert_eq!(DrawMode::of(0x1F), DrawMode::Invalid(15));
        assert_eq!(DrawMode::of(0x10), DrawMode::Plain);
    }

    #[test]
    #[should_panic(expected = "run_draw_mode: draw mode 7 has no hook")]
    fn a_draw_mode_without_a_hook_stops_with_its_number() {
        no_hook(7);
    }

    #[test]
    fn the_blink_steps_are_the_states_of_the_draw() {
        assert_eq!(
            (BLINK_WAITING, BLINK_CLOSING, BLINK_OPENING, BLINK_LAST_STEP),
            (0, 1, 2, 3)
        );
        assert_eq!(BLINK_CHANCE, 0.03);
    }

    #[test]
    fn the_draw_offset_keeps_its_first_number_and_scales_the_second() {
        let mut framework = Framework::default();
        framework.body.draw_offset = [1.5, 9.0];
        assert_eq!(draw_offset(&mut framework, 2.0), [1.5, -2.0]);
        assert_eq!(framework.body.draw_offset, [1.5, -2.0]);
        assert_eq!(draw_offset(&mut framework, 0.0)[1], f32::NEG_INFINITY);
    }
}
