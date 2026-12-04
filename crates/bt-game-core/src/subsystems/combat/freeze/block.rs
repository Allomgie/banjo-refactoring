//! The ice block of `overlays/ch/freezy.c`: actor 0x363, the cube of ice that holds a frozen
//! actor whose kind lists no chunks (wave 4d's l9/freeze_block; the plan's U3).
//!
//! | Original | Item |
//! |---|---|
//! | `chfreezy_entrypoint_0`, `D_80800700_chfreezy` | [`block_entry`], [`block_info`] |
//! | `func_8080000C_chfreezy` | [`block_first_update`] |
//! | `func_80800080_chfreezy` | [`block_update`] |
//! | `func_80800190_chfreezy` | [`block_on_message`] |
//! | `chfreezy_entrypoint_2` | [`encase`] |
//! | `func_8080044C_chfreezy` | [`place_on_frozen`] |
//! | `func_808004B8_chfreezy` | [`fit_to_frozen`] |
//! | `func_80800538_chfreezy` | [`sparkle`] |
//! | `func_808006C0_chfreezy` | [`release_and_remove`] |
//!
//! The entry point that freezes an actor (`chfreezy_entrypoint_1`) is [`freeze`](super::freeze), and
//! `func_8080003C_chfreezy` is [`restore_target_classes`], both in the parent module.
//!
//! - **The block is the fallback.** [`encase`] tries the chunk ice first
//!   ([`spawn_chunk_ice`](super::chunks::spawn_chunk_ice)); the block (actor 0x363) is made when the frozen actor's kind lists
//!   no chunks.
//! - **\[D\] Return values.** `func_808004B8_chfreezy` and `func_808006C0_chfreezy` are declared
//!   to return a value and return none; no caller reads it.
//! - **The marker kind test (G8).** [`place_on_frozen`] and [`fit_to_frozen`] test the ice
//!   marker's kind against the block's literal; both ice kinds' descriptors give it, so the
//!   chunk ice is placed and sized the same way. Reproduced.
//! - **The saved classes keep four bits (G9)**, as in the parent module.

use super::{
    FreezeEnv, finish_toucher, pass_hit_to_frozen, release_frozen, restart_thaw_timer,
    restore_target_classes, shatter, start_thaw_timer,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::word_marker;
use crate::actors::framework::draw::{set_target_classes, target_classes};
use crate::actors::framework::flags::ActorIds;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld};
use crate::world::scene::DrawLayerMask;
use bt_core::math::scalar::approach;
use bt_core::math::vec3::{self, IntVec3, Vec3};
use bt_core::time::{countdown_step, seconds_to_frames};

/// The ice block's actor id (a literal of the code).
pub const ICE_BLOCK: ActorId = ActorId(0x363);

/// The marker kind the placement tests for (a literal of the code).
pub const ICE_MARKER_KIND: u32 = 0x2F6;

/// The sprite of the sparkles (a literal of the code).
pub const SPARKLE_SPRITE: i32 = 0x9E5;

/// The scale the block starts with (a literal of the code).
const FIRST_SCALE: f32 = 0.2;

/// The count of pieces of the block's shatter (a literal of the code).
const SHATTER_PIECES: i32 = 16;

/// The factor of the scale's approach to its target per frame (a literal of the code).
const SCALE_STEP: f32 = 0.1;

/// The sparkles' distance from the centre, per unit of scale (a literal of the code).
const SPARKLE_REACH: f32 = 100.0;

/// What the ice block asks of the rest of the game, one method per original callee that the
/// oracle replaces by a stub (R-reach): the queue of deferred calls (the encasing is pushed by
/// [`freeze`](super::freeze)), the spawns of the two ice kinds, and the block's own space and
/// effect services (the ones the chunk ice's [`ChunkIceEnv`](super::chunks::ChunkIceEnv) has too: a world that is both
/// answers them in one place).
pub trait BlockIceEnv: FreezeEnv + DeferredWorld {
    /// `_chnewfreezy_entrypoint_0`: puts chunk ice on the frozen actor's marker at a point
    /// ([`spawn_chunk_ice`](super::chunks::spawn_chunk_ice) for a world that has the chunk ice);
    /// `None` when the actor's kind lists no chunks.
    fn spawn_chunk_ice(&mut self, frozen: MarkerId, point: IntVec3) -> Option<ActorIndex>;

    /// `func_801084B0(0x363, &frozen)`: spawns the block at an actor; `None` when none could be
    /// made.
    fn spawn_block_actor(&mut self, frozen: ActorIndex) -> Option<ActorIndex>;

    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `func_80103DFC`: the centre of the actor's model in the world.
    fn frozen_model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// `func_800EC708`: a marker's radius.
    fn marker_radius(&mut self, marker: MarkerId) -> f32;

    /// `_sudeflect_entrypoint_0`: pushes what comes near a point away from it.
    fn deflect_around(&mut self, point: &Vec3, inner: f32, outer: f32, mode: i32);

    /// `func_800E3980`: where the view is.
    fn view_position(&mut self) -> Vec3;

    /// `_fxtwinkle_entrypoint_1`: a twinkle of a sprite at a point.
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32);
}

impl ActorIds {
    /// Bits 8 to 0: the block's sparkle countdown, in frames (N21).
    pub fn sparkle_countdown(self) -> i32 {
        (self.0 & 0x1FF) as i32
    }

    /// Stores the countdown: its low nine bits.
    pub fn set_sparkle_countdown(&mut self, frames: i32) {
        self.0 = (self.0 & !0x1FF) | (frames as u32 & 0x1FF);
    }
}

/// F1. The block's kind (`D_80800700_chfreezy`): its marker kind, its actor id and the hooks the
/// code names; the rest of the descriptor is the content's (the loader fills it).
#[doc(alias = "D_80800700_chfreezy")]
pub fn block_info<W: BlockIceEnv>() -> ActorInfo<W> {
    ActorInfo {
        marker_kind: ICE_MARKER_KIND as i16,
        actor_id: ICE_BLOCK,
        update: Some(block_update::<W>),
        first_update: Some(block_first_update::<W>),
        on_message: Some(block_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F1. The getter of the kind's descriptor.
#[doc(alias = "chfreezy_entrypoint_0")]
pub fn block_entry<W: BlockIceEnv>() -> ActorInfo<W> {
    block_info()
}

/// F2. The block's first update: the thaw time starts and the scale is a fifth.
#[doc(alias = "func_8080000C_chfreezy")]
pub fn block_first_update<W: BlockIceEnv>(world: &mut W, ice: ActorIndex) {
    start_thaw_timer(world, ice);
    world.actors_mut().get_mut(ice).scale = FIRST_SCALE;
}

/// F4. The block's update: it lets go when it or the frozen actor is being deleted or the actor
/// is no longer frozen, grows towards its target scale, deflects what comes near, sparkles and
/// shatters when its thaw time is over.
#[doc(alias = "func_80800080_chfreezy")]
pub fn block_update<W: BlockIceEnv>(world: &mut W, ice: ActorIndex) {
    let mut link = world.ice_link(ice);
    let frozen = link.actor(world.framework());
    world.set_ice_link(ice, link);
    if world.actors().get(ice).lifecycle.pending_delete() {
        return;
    }
    let frozen = match frozen {
        Some(frozen) if !world.actors().get(frozen).lifecycle.pending_delete() => frozen,
        _ => {
            release_and_remove(world, ice);
            return;
        }
    };
    let actor = world.actors_mut().get_mut(ice);
    let target = actor.target_pitch;
    actor.scale = approach(actor.scale, target, (target - actor.scale) * SCALE_STEP);
    if !world.actors().get(frozen).presentation.frozen() {
        release_and_remove(world, ice);
        return;
    }
    let (position, scale) = {
        let actor = world.actors().get(ice);
        (actor.position, actor.scale)
    };
    world.deflect_around(&position, 0.0, scale * SPARKLE_REACH, 2);
    sparkle(world, ice);
    let mut timer = world.actors().get(ice).timer;
    let expired = countdown_step(&mut timer, world.frame_delta());
    world.actors_mut().get_mut(ice).timer = timer;
    if expired {
        let marker = marker_of(world, ice);
        shatter(world, marker, SHATTER_PIECES);
        release_and_remove(world, ice);
    }
}

/// F5. The block's message hook: a touch, a strike, a shot and the activation; the reply is 1
/// for these four, 0 for the others.
#[doc(alias = "func_80800190_chfreezy")]
pub fn block_on_message<W: BlockIceEnv>(
    world: &mut W,
    ice: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let marker = marker_of(world, ice);
    match message {
        Message::TOUCHED => {
            restore_target_classes(world, ice);
            finish_toucher(world, marker, marker_of_argument(argument));
            shatter(world, marker, SHATTER_PIECES);
            release_and_remove(world, ice);
            1
        }
        Message::STRUCK => {
            restart_thaw_timer(world, marker);
            1
        }
        Message::SHOT => {
            restore_target_classes(world, ice);
            pass_hit_to_frozen(world, marker);
            shatter(world, marker, SHATTER_PIECES);
            world.framework_mut().mark_for_deletion(ice);
            1
        }
        Message::ACTIVATED => {
            let mut link = world.ice_link(ice);
            let held = link.rebind(world.framework());
            world.set_ice_link(ice, link);
            if !held {
                world.framework_mut().mark_for_deletion(ice);
            }
            1
        }
        _ => 0,
    }
}

/// F7. The deferred call [`freeze`](super::freeze) pushes: puts ice around the
/// frozen actor. The words are the frozen actor's marker, whether the block's scale snaps to
/// its target, and the hit point. The ice is the chunk ice when the actor's kind lists chunks,
/// else the block; the ice holds the actor through its link, saves its target classes and
/// narrows them to the first class.
#[doc(alias = "chfreezy_entrypoint_2")]
pub fn encase<W: BlockIceEnv>(world: &mut W, words: &[u32]) {
    let handle = word_marker(words[0]);
    let snap = words[1] != 0;
    let point = IntVec3 {
        x: words[2] as i32,
        y: words[3] as i32,
        z: words[4] as i32,
    };
    let frozen_marker = handle.expect("freeze: the encasing names no actor");
    let mut frozen = world.actors().of_marker(world.markers(), frozen_marker);
    let marker = world
        .actors()
        .get(frozen)
        .marker
        .expect("the frozen actor has a marker");
    let mut ice = world.spawn_chunk_ice(marker, point);
    if ice.is_none() {
        ice = world.spawn_block_actor(frozen);
    } else {
        frozen = world.actors().of_marker(world.markers(), frozen_marker);
    }
    if let Some(ice) = ice {
        let mut link = world.ice_link(ice);
        link.track(world.framework(), handle);
        world.set_ice_link(ice, link);
        place_on_frozen(world, ice, frozen, snap);
        let classes = target_classes(world.framework(), frozen);
        world
            .actors_mut()
            .get_mut(ice)
            .presentation
            .set_saved_target_classes(classes.0);
        set_target_classes(world.framework_mut(), frozen, DrawLayerMask(1));
    }
}

/// F8. Puts the ice on the frozen actor: its rotation, and its model's centre as the position,
/// then the size (when the ice's marker has the ice kind).
#[doc(alias = "func_8080044C_chfreezy")]
pub fn place_on_frozen<W: BlockIceEnv>(
    world: &mut W,
    ice: ActorIndex,
    frozen: ActorIndex,
    snap: bool,
) {
    if has_ice_kind(world, ice) {
        let rotation = world.actors().get(frozen).rotation;
        world.actors_mut().get_mut(ice).rotation = rotation;
        let centre = world.frozen_model_centre(frozen);
        world.actors_mut().get_mut(ice).position = centre;
        fit_to_frozen(world, ice, frozen, snap);
    }
}

/// F9. Sets the ice's target scale to the frozen actor's size over the ice's size at scale 1
/// (when the ice's marker has the ice kind), and the scale itself when `snap` is set.
///
/// The original is declared to return a value and returns none \[D\].
#[doc(alias = "func_808004B8_chfreezy")]
pub fn fit_to_frozen<W: BlockIceEnv>(
    world: &mut W,
    ice: ActorIndex,
    frozen: ActorIndex,
    snap: bool,
) {
    if has_ice_kind(world, ice) {
        let frozen_marker = marker_of(world, frozen);
        let ice_marker = marker_of(world, ice);
        let frozen_size = world.marker_radius(frozen_marker);
        let unit_size = world.marker_radius(ice_marker) / world.actors().get(ice).scale;
        let actor = world.actors_mut().get_mut(ice);
        actor.target_pitch = frozen_size / unit_size;
        if snap {
            actor.scale = actor.target_pitch;
        }
    }
}

/// F10. Counts the sparkle countdown down and, when the block was drawn this frame, its thaw
/// time is at least 1 and the countdown is over, spawns a twinkle around the block (towards the
/// view, with both angles spread by 80 degrees) and draws the next countdown (half to eight
/// tenths of a second).
#[doc(alias = "func_80800538_chfreezy")]
pub fn sparkle<W: BlockIceEnv>(world: &mut W, ice: ActorIndex) {
    let actor = world.actors_mut().get_mut(ice);
    let countdown = actor.ids.sparkle_countdown();
    if countdown != 0 {
        actor.ids.set_sparkle_countdown(countdown - 1);
    }
    let actor = world.actors().get(ice);
    // The original tests `!(timer < 1.0)`: a NaN timer passes.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    let due = actor.activity.drawn_this_frame()
        && !(actor.timer < 1.0)
        && actor.ids.sparkle_countdown() == 0;
    if due {
        let (position, scale) = (actor.position, actor.scale);
        let view = world.view_position();
        let mut angles = Vec3::ZERO;
        bt_core::math::angle::pitch_and_yaw_between_points(&position, &view, &mut angles);
        angles.x += world.random_in(0.0, 160.0) - 80.0;
        angles.y += world.random_in(0.0, 160.0) - 80.0;
        let mut offset = Vec3::ZERO;
        vec3::set_direction_from_angles(&mut offset, &angles, scale * SPARKLE_REACH);
        let mut at = Vec3::ZERO;
        vec3::add(&mut at, &position, &offset);
        world.spawn_twinkle(&at, SPARKLE_SPRITE);
        let seconds = world.random_in(0.5, 0.8);
        world
            .actors_mut()
            .get_mut(ice)
            .ids
            .set_sparkle_countdown(seconds_to_frames(seconds));
    }
}

/// F11. Lets the frozen actor go ([`release_frozen`]) and marks the block for deletion.
///
/// The original is declared to return a value and returns none \[D\].
#[doc(alias = "func_808006C0_chfreezy")]
pub fn release_and_remove<W: BlockIceEnv>(world: &mut W, ice: ActorIndex) {
    release_frozen(world, ice);
    world.framework_mut().mark_for_deletion(ice);
}

/// Whether the ice's marker has the kind the placement tests for.
fn has_ice_kind<W: ActorWorld>(world: &W, ice: ActorIndex) -> bool {
    let marker = marker_of(world, ice);
    world.markers().get(marker).packed.kind() == ICE_MARKER_KIND
}

/// The marker a message argument names: the slot plus one, 0 for none.
fn marker_of_argument(argument: i32) -> Option<MarkerId> {
    word_marker(argument as u32)
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the ice block has a marker")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::flags::BehaviourFlags;

    #[test]
    fn the_countdown_keeps_nine_bits() {
        let mut ids = ActorIds(0xFFFF_FE00);
        ids.set_sparkle_countdown(512 + 7);
        assert_eq!(ids.sparkle_countdown(), 7);
        assert_eq!(ids.0 & !0x1FF, 0xFFFF_FE00);
    }

    #[test]
    fn the_resistance_is_bit_24() {
        let mut flags = BehaviourFlags(0);
        flags.set_resists_freeze(true);
        assert_eq!(flags.0, 1 << 24);
        flags.set_resists_freeze(false);
        assert_eq!(flags.0, 0);
    }

    #[test]
    fn a_message_argument_names_the_slot_plus_one() {
        assert_eq!(marker_of_argument(0), None);
        assert_eq!(marker_of_argument(3), Some(MarkerId(2)));
    }
}
