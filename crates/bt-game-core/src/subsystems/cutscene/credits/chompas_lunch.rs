//! `subsystems::cutscene::credits::chompas_lunch` (TU `ch/ompaslun.c`, overlay `chchompaslunch`): Chompa's lunch, a
//! small kind of the credits' ending. It is removed unless the ending cutscene runs; it picks one of three colour
//! variants (the model's part selectors), plays bite sounds at animation frames, then a chewing sound, then lets
//! the footsteps' routine run without a frame list.
//!
//! # What is ported
//!
//! The six functions of the TU that are code and the kind's descriptor (`l2/credits.md` C137 to C143): the first
//! update ([`lunch_first_update`]), the update ([`lunch_update`], by kind state 1 to 3), the message hook
//! ([`lunch_on_message`]), the part selectors ([`apply_variant`]), the bite sounds ([`play_bite_sounds`]) and the
//! chewing sound ([`play_chew_sound`]).
//!
//! # State
//!
//! The variant is the actor's kind value (bits 8 to 0 of the ids word), the phase its kind state, the sound source
//! the actor's loop sound (`Actor::loop_sound`), the timer its timer. The variants' rows, the four bite sounds and
//! the quick sounds' rows are ROM content of the overlay, read through [`LunchData`] by symbol.
//!
//! # Equivalence decisions
//!
//! - **The bite frames** are four words of ROM that the original hands to the animation test as the float they are
//!   ([`BiteSound::frame`]).
//! - **The removal** is the framework's deferred mark (`func_800FFAB0`, a service method); the stores of the first
//!   update after it still run, in order.
//! - **The sound source** is made once: while the actor's loop sound is none the sound script is started and its
//!   number stored (0 stays none).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::effects::ambient_kit::{kind_value, set_kind_value};
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_core::time::countdown_step;

/// The seconds of the lunch's bite phase.
const BITE_SECONDS: f32 = 8.0;
/// The number of variants (the draw of the first update is below it).
const VARIANT_COUNT: i32 = 3;
/// The number of bite sounds.
const BITE_COUNT: usize = 4;
/// The widest the pitch of a bite varies.
const PITCH_SPREAD: f32 = 0.02;
/// The kind state of the bites, of the chewing and of the end.
const BITING: u32 = 1;
const CHEWING: u32 = 2;
const DONE: u32 = 3;
/// The message that draws the actor (the draw's preparation).
const DRAW_MESSAGE: Message = Message(0x1F);
/// The message that removes the actor.
const REMOVE_MESSAGE: Message = Message(0xBC);
/// The part selectors the draw sets.
const SELECTOR_FIRST: i32 = 4;
const SELECTOR_SECOND: i32 = 5;
const SELECTOR_THIRD: i32 = 6;
const SELECTOR_CLEARED: i32 = 7;
const SELECTOR_FOURTH: i32 = 8;

/// T41. A row of the variants' part selectors (ROM, 3 rows of six `s16`; four are read).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunchVariantRow(pub [i16; 6]);

/// T42. A bite sound: the four ROM arrays read in step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiteSound {
    /// The animation time at which the bite sounds.
    pub frame: f32,
    /// The pitch before the random part.
    pub pitch: f32,
    /// The sound.
    pub sound: i16,
    /// The volume.
    pub volume: i16,
}

/// The ROM content of the lunch overlay, read by symbol at run time (D-18).
pub trait LunchData {
    /// Row `variant` of `D_80800428_chchompaslunch` (three rows); the variant is the kind value.
    ///
    /// # Panics
    ///
    /// For a variant beyond the table (the original reads behind it; the first update draws 0 to 2).
    fn variant_row(&mut self, variant: usize) -> LunchVariantRow;
    /// Bite sound `index` (0 to 3) of `D_80800468`, `D_80800478`, `D_80800488` and `D_80800490`.
    fn bite_sound(&mut self, index: usize) -> BiteSound;
    /// The rows of the bite quick sound: `D_8080044C` (three words) and `D_80800458` (four words).
    fn bite_quick_rows(&mut self) -> ([i32; 3], [i32; 4]);
    /// The row of the chewing quick sound: `D_808004A4` (seven words).
    fn chew_quick_row(&mut self) -> [i32; 7];
}

/// What the lunch asks of the rest of the game, one method per original callee that the oracle replaces by a stub.
pub trait LunchServices {
    /// `func_800D8FF8`: the frame's time step.
    fn frame_delta(&mut self) -> f32;
    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs.
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `func_800DC128`: a random integer in `lo..hi` (the original's range).
    fn next_int_in(&mut self, lo: i32, hi: i32) -> i32;
    /// `func_800DC178`: a random float between the bounds.
    fn next_float_in(&mut self, lo: f32, hi: f32) -> f32;
    /// `func_800FFAB0`: removes an actor (the framework's deferred mark).
    fn remove_actor(&mut self, actor: ActorIndex);
    /// `func_80102424`: stores the actor's kind state and starts its animation.
    fn start_phase(&mut self, actor: ActorIndex, phase: i32);
    /// `func_80101DDC`: whether the actor's animation has stopped.
    fn animation_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time.
    fn animation_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80105230(actor, 0)`: the footsteps' routine without a frame list.
    fn play_footsteps(&mut self, actor: ActorIndex);
    /// `func_801015D0`: the actor's model draw.
    fn draw_actor_model(&mut self, actor: ActorIndex);
    /// `func_800DF744`: sets a part selector of the model.
    fn set_part_selector(&mut self, selector: i32, value: i32);
    /// `func_800C4350(0, position, script)`: starts the bite sound script at a position; returns its source.
    fn start_bite_source(&mut self, position: &Vec3) -> SourceId;
    /// `func_800C301C`: sets a source's sound.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C31DC`: sets a source's pitch.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C3058`: sets a source's volume.
    fn set_source_volume(&mut self, source: SourceId, volume: i32);
    /// `func_800C3BDC`: plays a source.
    fn play_source(&mut self, source: SourceId);
    /// `_subaddieaudioquick_entrypoint_4`: the kit's quick sound 4 at a position.
    fn play_quick_sound_4(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        first: &[i32; 3],
        second: &[i32; 4],
    );
    /// `_subaddieaudioquick_entrypoint_3`: the kit's quick sound 3 at a position.
    fn play_quick_sound_3(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        row: &[i32; 7],
        delay: f32,
    );
}

/// What the lunch's functions need of the world.
pub trait LunchBounds: ActorWorld + LunchServices + LunchData {}

impl<W> LunchBounds for W where W: ActorWorld + LunchServices + LunchData {}

/// The kind's hooks (`chchompaslunch_entrypoint_0`): the update, the first update and the message hook; the rest
/// of the descriptor is initialised data of the build.
#[doc(alias = "chchompaslunch_entrypoint_0")]
#[doc(alias = "_chchompaslunch_entrypoint_0")]
pub fn chompas_lunch_entry<W: LunchBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(lunch_update::<W>),
        first_update: Some(lunch_first_update::<W>),
        on_message: Some(lunch_message::<W>),
        ..ActorInfo::default()
    }
}

/// The message hook of the descriptor: the reply is 1 when the message was handled.
fn lunch_message<W: LunchBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    i32::from(lunch_on_message(world, actor, message, argument))
}

/// The first update (`func_8080000C_chchompaslunch`): the actor is removed unless the ending cutscene runs; the
/// timer is 8 and the variant a random 0 to 2.
#[doc(alias = "func_8080000C_chchompaslunch")]
pub fn lunch_first_update<W: LunchBounds>(world: &mut W, actor: ActorIndex) {
    if !world.ending_cutscene_runs() {
        world.remove_actor(actor);
    }
    world.actors_mut().get_mut(actor).timer = BITE_SECONDS;
    let variant = world.next_int_in(0, VARIANT_COUNT);
    set_kind_value(world.actors_mut().get_mut(actor), variant as u32);
}

/// A frame of the lunch (`func_80800070_chchompaslunch`): by kind state 1 the bite sounds until the timer runs out,
/// by 2 the chewing until the animation stops, by 3 the footsteps' routine.
#[doc(alias = "func_80800070_chchompaslunch")]
pub fn lunch_update<W: LunchBounds>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        BITING => {
            play_bite_sounds(world, actor);
            let delta = world.frame_delta();
            let this = world.actors_mut().get_mut(actor);
            if countdown_step(&mut this.timer, delta) {
                world.start_phase(actor, 2);
            }
        }
        CHEWING => {
            play_chew_sound(world, actor);
            if world.animation_stopped(actor) {
                world.start_phase(actor, DONE as i32);
            }
        }
        DONE => world.play_footsteps(actor),
        _ => {}
    }
}

/// The message hook (`func_80800118_chchompaslunch`): 0x1F sets the part selectors, 0xBC removes the actor; the
/// result is whether the message was handled.
#[doc(alias = "func_80800118_chchompaslunch")]
pub fn lunch_on_message<W: LunchBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> bool {
    match message {
        DRAW_MESSAGE => apply_variant(world, actor),
        REMOVE_MESSAGE => world.remove_actor(actor),
        _ => return false,
    }
    true
}

/// Draws the actor and sets the part selectors of its variant (`func_8080017C_chchompaslunch`, K&R).
#[doc(alias = "func_8080017C_chchompaslunch")]
pub fn apply_variant<W: LunchBounds>(world: &mut W, actor: ActorIndex) {
    world.draw_actor_model(actor);
    let variant = kind_value(world.actors().get(actor)) as usize;
    let row = world.variant_row(variant).0;
    world.set_part_selector(SELECTOR_FIRST, i32::from(row[0]));
    world.set_part_selector(SELECTOR_SECOND, i32::from(row[1]));
    world.set_part_selector(SELECTOR_THIRD, i32::from(row[2]));
    world.set_part_selector(SELECTOR_CLEARED, 0);
    world.set_part_selector(SELECTOR_FOURTH, i32::from(row[3]));
}

/// The bite sounds (`func_80800250_chchompaslunch`, K&R): the first of the four frames the animation has passed
/// plays its sound with a pitch varied at random; the variant 0 adds the kit's quick sound 4.
#[doc(alias = "func_80800250_chchompaslunch")]
pub fn play_bite_sounds<W: LunchBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let source = match world.actors().get(actor).loop_sound {
        Some(source) => source,
        None => {
            let source = world.start_bite_source(&position);
            world.actors_mut().get_mut(actor).loop_sound =
                (source != SourceId::NONE).then_some(source);
            source
        }
    };
    for index in 0..BITE_COUNT {
        let bite = world.bite_sound(index);
        if world.animation_passed(actor, bite.frame) {
            world.set_source_sound(source, i32::from(bite.sound));
            let pitch = bite.pitch + world.next_float_in(-PITCH_SPREAD, PITCH_SPREAD);
            world.set_source_pitch(source, pitch);
            world.set_source_volume(source, i32::from(bite.volume));
            world.play_source(source);
            break;
        }
    }
    if kind_value(world.actors().get(actor)) == 0 {
        let (first, second) = world.bite_quick_rows();
        world.play_quick_sound_4(actor, &position, &first, &second);
    }
}

/// The chewing sound (`func_8080037C_chchompaslunch`, K&R): the kit's quick sound 3 at the actor's position.
#[doc(alias = "func_8080037C_chchompaslunch")]
pub fn play_chew_sound<W: LunchBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let row = world.chew_quick_row();
    world.play_quick_sound_3(actor, &position, &row, 0.0);
}
