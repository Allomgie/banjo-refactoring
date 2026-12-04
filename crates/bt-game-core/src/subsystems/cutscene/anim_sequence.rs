//! `subsystems::cutscene::anim_sequence` (TU `overlays/ch/anim.c`, overlay `chanim`): the slots of
//! an animated cutscene character. Block 0 of the actor holds 60 part selectors the draw copies to
//! the model, the actor's event list, its cue character and the animation of the last frame. When
//! the actor's animation changes, the list is cleared and the cue character's cues for the new
//! animation are registered; then the list runs. Three event actions write a slot (to 0, to a
//! value, to a random value).
//!
//! # What is ported
//!
//! The 10 functions of the TU (`l2/anim_seq.md` C52 to C61): the three slot actions
//! ([`clear_slot`], [`set_anim_slot`], [`random_slot`]), the block's life ([`init_anim_sequence`],
//! [`free_anim_sequence`]), the draw's copy ([`apply_anim_slots`]) and the frame's update
//! ([`update_anim_sequence`]). The three registrations (`chanim_entrypoint_3` to `_5`) are
//! [`super::anim_seq::push_anim_event`] with a slot action.
//!
//! # Equivalence decisions
//!
//! - **Block 0** is [`AnimSlots`] ([`AnimSlotServices::anim_slots`]: `func_80100094(actor, 0)`).
//! - **The marker word** of the three slot actions is only the call's first word: the actor comes
//!   from `func_80106790` (declared without a parameter; the word passes through in the register,
//!   Q-4dL2-9), so the actions take the marker and look the actor up.
//! - **The slot index** is a code literal in every push (3, 4, 0xD); an index outside the 60
//!   slots panics ("anim slot outside the 60 part selectors").
//! - **The id of the animation** is stored as the original's `int` and registered as `s16`.

use super::anim_seq::{AnimSeqBounds, AnimSequence, run_anim_sequence};
use super::intro::anim_cues::CueCharacter;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;

/// The part selectors of a character.
pub const SLOT_COUNT: usize = 60;

/// T10. Block 0 of a cutscene character (`func_80100074(actor, 0, 0xFC)`).
#[derive(Clone, Debug, PartialEq)]
pub struct AnimSlots {
    /// +0: the event list; `None` is the handle 0.
    pub sequence: Option<AnimSequence>,
    /// +4: the 60 part selectors.
    pub slots: [i32; SLOT_COUNT],
    /// +0xF4: the cue character; `None` is 0.
    pub cues: Option<CueCharacter>,
    /// +0xF8: the animation of the last frame.
    pub last_animation: i32,
}

/// What the slots ask of the rest of the game, one method per original callee (the concrete world
/// forwards each to the item its doc names).
pub trait AnimSlotServices {
    /// `func_80106790`: the actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80100094(actor, 0)`: the actor's block 0.
    fn anim_slots(&mut self, actor: ActorIndex) -> &mut AnimSlots;
    /// `func_80100074(actor, 0, 0xFC)`: gives the actor its block 0.
    fn set_anim_slots(&mut self, actor: ActorIndex, slots: AnimSlots);
    /// `func_801022E4`: the id of the actor's animation.
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// The marker of an actor (the field `unk0` of the actor).
    fn marker_of_actor(&mut self, actor: ActorIndex) -> MarkerId;
    /// `func_800DC128`: a random integer between the bounds.
    fn next_int_in(&mut self, lo: i32, hi: i32) -> i32;
    /// `func_800DF758`: hands the part selectors to the draw's model settings.
    fn copy_part_selectors(&mut self, slots: &[i32; SLOT_COUNT]);
    /// `inantab_entrypoint_4` (`l2/anim_cues` F59): registers the cues of a cue character's
    /// animation into a list.
    fn register_anim_cues(
        &mut self,
        cues: CueCharacter,
        marker: MarkerId,
        sequence: &mut AnimSequence,
        animation: i16,
    );
}

/// The index of a slot.
fn slot_index(slot: i32) -> usize {
    usize::try_from(slot)
        .ok()
        .filter(|slot| *slot < SLOT_COUNT)
        .expect("anim slot outside the 60 part selectors")
}

/// Stores a value into a slot of the marker's actor.
fn store_slot<W: AnimSeqBounds>(world: &mut W, marker: MarkerId, slot: i32, value: i32) {
    let actor = world.actor_of_marker(marker);
    world.anim_slots(actor).slots[slot_index(slot)] = value;
}

/// An event action: slot := 0 (`chanim_entrypoint_0`).
#[doc(alias = "chanim_entrypoint_0")]
#[doc(alias = "_chanim_entrypoint_0")]
pub fn clear_slot<W: AnimSeqBounds>(world: &mut W, marker: MarkerId, slot: i32) {
    store_slot(world, marker, slot, 0);
}

/// An event action and a direct call: slot := value (`chanim_entrypoint_1`).
#[doc(alias = "chanim_entrypoint_1")]
#[doc(alias = "_chanim_entrypoint_1")]
pub fn set_anim_slot<W: AnimSeqBounds>(world: &mut W, marker: MarkerId, slot: i32, value: i32) {
    store_slot(world, marker, slot, value);
}

/// An event action: slot := a random integer between 0 and `max + 1` (`chanim_entrypoint_2`).
#[doc(alias = "chanim_entrypoint_2")]
#[doc(alias = "_chanim_entrypoint_2")]
pub fn random_slot<W: AnimSeqBounds>(world: &mut W, marker: MarkerId, slot: i32, max: i32) {
    let actor = world.actor_of_marker(marker);
    let value = world.next_int_in(0, max.wrapping_add(1));
    world.anim_slots(actor).slots[slot_index(slot)] = value;
}

/// Frees the list of block 0 (`chanim_entrypoint_6`): the handle is 0 afterwards.
#[doc(alias = "chanim_entrypoint_6")]
#[doc(alias = "_chanim_entrypoint_6")]
pub fn free_anim_sequence<W: AnimSeqBounds>(world: &mut W, actor: ActorIndex) {
    if let Some(sequence) = world.anim_slots(actor).sequence.take() {
        super::anim_seq::free_anim_sequence_list(sequence);
    }
}

/// Gives the actor its block 0: the slots zero, the animation 0, the cue character (`None` is
/// 0) and, with one, a new list (`chanim_entrypoint_7`).
#[doc(alias = "chanim_entrypoint_7")]
#[doc(alias = "_chanim_entrypoint_7")]
pub fn init_anim_sequence<W: AnimSeqBounds>(
    world: &mut W,
    actor: ActorIndex,
    cues: Option<CueCharacter>,
) {
    world.set_anim_slots(
        actor,
        AnimSlots {
            sequence: cues.map(|_| AnimSequence::new()),
            slots: [0; SLOT_COUNT],
            cues,
            last_animation: 0,
        },
    );
}

/// Hands the slots to the draw's part selectors, for an actor with a controller and a list
/// (`chanim_entrypoint_8`).
#[doc(alias = "chanim_entrypoint_8")]
#[doc(alias = "_chanim_entrypoint_8")]
pub fn apply_anim_slots<W: AnimSeqBounds>(world: &mut W, actor: ActorIndex) {
    if !world.has_animation_controller(actor) {
        return;
    }
    let block = world.anim_slots(actor);
    if block.sequence.is_some() {
        let slots = block.slots;
        world.copy_part_selectors(&slots);
    }
}

/// On a new animation clears the list and registers the cues; then runs the list
/// (`chanim_entrypoint_9`). Nothing happens for an actor without a controller or a list.
#[doc(alias = "chanim_entrypoint_9")]
#[doc(alias = "_chanim_entrypoint_9")]
pub fn update_anim_sequence<W: AnimSeqBounds>(world: &mut W, actor: ActorIndex) {
    if !world.has_animation_controller(actor) {
        return;
    }
    let Some(mut sequence) = world.anim_slots(actor).sequence.take() else {
        return;
    };
    let animation = world.animation_id(actor);
    let block = world.anim_slots(actor);
    if animation != block.last_animation {
        block.last_animation = animation;
        let cues = block.cues;
        sequence.clear();
        if let Some(cues) = cues {
            let marker = world.marker_of_actor(actor);
            world.register_anim_cues(cues, marker, &mut sequence, animation as i16);
        }
    }
    run_anim_sequence(world, &mut sequence, actor);
    world.anim_slots(actor).sequence = Some(sequence);
}
