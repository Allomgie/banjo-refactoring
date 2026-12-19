//! The thrown pickups (`overlays/ch/pickups.c`, 21 functions, wave 5 unit 5a-5).
//!
//! A character (a cook, a pawnbroker, Honey B, Heggy, ...) throws an item at the player: the item flies to
//! a point in an arc, lands, lies there and may be held by the player (it then follows the player and is
//! thrown again on request). When the player touches it, it gives the player its item (the player's code
//! maps the actor id to the item) and is deleted.
//!
//! Eleven kinds share every hook; they differ in the descriptor (model, size, flags, which the ROM
//! holds) and in four `match`es on the actor id: the throw's announcement, the landing sound, the
//! collection's fanfare and the deflector. Each kind has an entry ([`thrown_ticket_entry`], ...) with its
//! own descriptor ([`thrown_ticket_info`], ...); the thrown doubloon also spins as the doubloon does.
//!
//! The kinds keep their state in the actor's local block ([`ThrownPickup`]): the point it lands at and its
//! velocity.
//!
//! # Equivalence decisions
//!
//! - **One narrow service trait.** [`PickupsServices`] has one method per callee that the oracle replaces
//!   by a stub (R-reach): the player's API, the animation, the effects and the sound. `bt_game` forwards
//!   them to the owners' functions. The standard hooks of the descriptors (the alternative update, the draw,
//!   the spawn and the handlers' getter, which are values of the core) are not named here; they are
//!   descriptor data the registry's walk completes, as in the wave-4 kinds.
//! - **The block's layout.** The header's `PickupsData` (`ch/pickups.h`) is `{ f32[3] landing, f32, f32[3]
//!   velocity, 3 × f32 }`, the actor's local block; [`ThrownPickup`] holds the two vectors. The plan's words 3 to 5 for the velocity are the header's words 4 to 6. The words no
//!   code touches are not fields (L1).
//! - **O8: the throw's frame count.** The original counts the frames of the arc with a loop that always
//!   ends (the height falls without bound); the count is a float.
//! - **\[D\]** The check `marker kind != 0x37 && marker kind == 0x67` of the flight is only the second test.
//! - **\[E\]** The throw takes the marker of the pickup, as the original, and looks its actor up first
//!   ([`PickupsServices::actor_of_marker`]); [`follow_holder`] does the same lookup of its own marker.

use bt_core::math::vec3::{self, IntVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::actors::framework::{KindDataRef, KindEntry, OverlayRef};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::progress::GameFlag;

use crate::kind::{KindState, local_mut};

pub mod collect;

use crate::state::ContentWorld;
use collect::CollectServices;

/// The overlay of `ch/pickups.c` (overlay 177 of the build).
const OVERLAY: OverlayRef = OverlayRef(177);

/// The base address of the overlay's data: the descriptors' offsets count from it.
const OVERLAY_BASE: u32 = 0x8080_0000;

/// The actor ids of the eleven kinds.
pub const THROWN_1D9: ActorId = ActorId(0x1D9);
/// The thrown pickup of the ticket, id 0x4E2 (Conga throws it).
pub const THROWN_TICKET: ActorId = ActorId(0x4E2);
/// The thrown Cheato page, id 0x4E3.
pub const THROWN_CHEATO_PAGE: ActorId = ActorId(0x4E3);
/// The thrown doubloon, id 0x4E4.
pub const THROWN_DOUBLOON: ActorId = ActorId(0x4E4);
/// The thrown empty honeycomb, id 0x4B7 (Honey B throws it).
pub const THROWN_HONEYCOMB: ActorId = ActorId(0x4B7);
/// The thrown bean, id 0x481.
pub const THROWN_BEAN: ActorId = ActorId(0x481);
/// The thrown blue egg, id 0x515 (Heggy throws it).
pub const THROWN_BLUE_EGG: ActorId = ActorId(0x515);
/// The thrown pink egg, id 0x516.
pub const THROWN_PINK_EGG: ActorId = ActorId(0x516);
/// The thrown pickup of id 0x3CA (its model is not named in the decomp).
pub const THROWN_3CA: ActorId = ActorId(0x3CA);
/// The thrown pickup of id 0x3CB.
pub const THROWN_3CB: ActorId = ActorId(0x3CB);
/// The thrown pickup of id 0x4D7.
pub const THROWN_4D7: ActorId = ActorId(0x4D7);

/// The kind of marker the deflecting pickup has: it pushes the player away unless the player is Banjo
/// or the gold relic is back.
const DEFLECTING_MARKER_KIND: u32 = 0x1DD;

/// The kind of marker that makes a landing pickup disappear (the check against 0x37 before it is
/// redundant).
const DISAPPEARING_MARKER_KIND: u32 = 0x67;

/// The flag of the gold relic's return.
const GOLD_RELIC_RETURNED: GameFlag = GameFlag(0x5A);

/// The forms the deflecting pickup lets by: Banjo-Kazooie (`ALLOW_BK`) and Banjo (`ALLOW_BANJO`).
const BANJO_OR_BK: TransformationMask = TransformationMask(0x201);

/// The message that tells the actors of an id that a pickup landed on something that ends it.
const LANDING_END: Message = Message(0x7D);

/// The actor id that message goes to.
const LANDING_END_ACTOR: ActorId = ActorId(0x4A5);

/// The track of the sparkle's fanfare (the 0x1D9 pickup's collection).
const COLLECT_FANFARE: i32 = 0xE;

/// The sparkle's kind of that collection.
const COLLECT_SPARKLE: i32 = 5;

/// The states of the kind (the kind state is the animation the pickup plays), named by what the code does with them.
pub mod phase {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Flying, like [`THROWN`], but not thrown by a character; the spawning code sets it. It can be collected.
    pub const FLYING: AnimationIndex = AnimationIndex(1);
    /// Lying where it landed: it can be collected, the deflecting kind pushes.
    pub const RESTING: AnimationIndex = AnimationIndex(2);
    /// Held by the player: it follows the player.
    pub const HELD: AnimationIndex = AnimationIndex(3);
    /// Thrown: flying to its landing point.
    pub const THROWN: AnimationIndex = AnimationIndex(4);
    /// The state the pickup starts in; its update sets [`RESTING`].
    pub const NEW: AnimationIndex = AnimationIndex(5);
}

/// Gravity per frame at 30 frames per second: the vertical velocity falls this much per second squared.
const GRAVITY: f32 = 150.0;

/// The frame rate the velocities scale by.
const FRAME_RATE: f32 = 30.0;

/// The vertical speed of a throw, per frame.
const THROW_SPEED: f32 = 28.0;

/// How much the vertical speed falls each frame of a throw's arc.
const THROW_DROP: f32 = 5.0;

/// The block of a thrown pickup (the local block's first words, `PickupsData`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThrownPickup {
    /// The point the pickup lands at (words 0 to 2).
    pub landing: Vec3,
    /// Its velocity (words 4 to 6), per second.
    pub velocity: Vec3,
}

impl KindState for ThrownPickup {}

/// The rows of the landing sound, ROM content (`D_80800AA8`, `D_80800AB8`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickupsData {
    /// The landing sound of the bean (`D_80800AA8`).
    pub bean_landing: SoundScriptRef,
    /// The landing sound of the kinds that make one (`D_80800AB8`).
    pub landing: SoundScriptRef,
}

/// What the pickups ask of the rest of the game, one method per original callee that the oracle replaces
/// by a stub (R-reach). `bt_game` forwards them to the owners' functions.
pub trait PickupsServices: CollectServices + ContentWorld {
    /// `func_800D8FF8`: the time of the last frame in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8008FDEC`: the marker of what the main player carries.
    fn held_item_marker(&mut self) -> Option<MarkerId>;
    /// `func_800F5D44`: where the player is (the player's common vector).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F822C`: the offsets the player carries an item at.
    fn set_carry_offsets(&mut self, player: PlayerSlot, height: f32, second: f32);
    /// `func_800F6388`: the player gets the item of an actor id.
    fn give_carried(&mut self, player: PlayerSlot, actor_id: ActorId);
    /// `func_800F63E0`: the player loses the item of an actor id (its counter is shown).
    fn lose_carried(&mut self, player: PlayerSlot, actor_id: ActorId);
    /// `func_800900D0`: the main player is told the item of an actor id was thrown.
    fn note_thrown(&mut self, actor_id: ActorId);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80101FDC`: starts the animation (the kind state) of an actor.
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex);
    /// `func_80101180`: sends a message to the actors of an id.
    fn send_to_actor_id(&mut self, actor_id: ActorId, message: Message, argument: i32);
    /// `func_80103EAC`: the actor's scaled radius.
    fn actor_radius(&mut self, actor: ActorIndex) -> f32;
    /// `func_80103EF4`: the actor's scaled height.
    fn actor_height(&mut self, actor: ActorIndex) -> f32;
    /// `_sudeflect_entrypoint_1`: pushes what a mask selects out of a cylinder (its reply is not read).
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: u32,
    );
    /// `_chdoubloon_entrypoint_1`: the doubloon's spin and twinkle of a frame (the doubloon's own port,
    /// `pickup_kinds`; the thrown doubloon does it after its pickup update).
    fn spin_doubloon(&mut self, actor: ActorIndex);
    /// `func_800DA298`: whether a game flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_80090178`: whether the main player's transformation is in the mask.
    fn main_player_is_in(&mut self, forms: TransformationMask) -> bool;
}

/// The marker kind of an actor's marker.
///
/// # Panics
///
/// If the actor has no marker.
fn marker_kind<W: PickupsServices>(world: &W, actor: ActorIndex) -> u32 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("pickups: an actor without a marker");
    world.markers().get(marker).packed.kind()
}

/// The actor id and the kind state of an actor.
fn id_and_state<W: PickupsServices>(world: &W, actor: ActorIndex) -> (ActorId, u32) {
    let actor = world.actors().get(actor);
    (actor.ids.actor_id(), actor.territory.kind_state())
}

/// `func_80800084_chpickups`: the message hook. A touch collects the pickup; the activation message
/// makes a pickup that was held when it was set up drop to its state 3.
#[doc(alias = "func_80800084_chpickups")]
pub fn on_message<W: PickupsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            collect(world, actor);
            1
        }
        Message::ACTIVATED => {
            if world.actors().get(actor).lifecycle.hand_over_pending() {
                let player = world.main_player();
                world.set_carry_offsets(player, 0.0, 0.0);
                world.start_state(actor, phase::HELD);
            }
            1
        }
        _ => 0,
    }
}

/// `func_80800110_chpickups`: the player collects the pickup: it gives the player its item and is deleted.
/// Only states 1 and 2 collect; the 0x1D9 kind sparkles first.
#[doc(alias = "func_80800110_chpickups")]
pub fn collect<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    let (id, state) = id_and_state(world, actor);
    if state != phase::FLYING.0 && state != phase::RESTING.0 {
        return;
    }
    if id == THROWN_1D9 {
        let position = world.actors().get(actor).position;
        world.sparkle(&position, COLLECT_SPARKLE);
        world.start_track_if_free(COLLECT_FANFARE);
    }
    let player = world.main_player();
    world.give_carried(player, id);
    world.mark_for_deletion(actor);
}

/// `func_808001A0_chpickups`: starts the throw of the pickup of a marker to a target: the velocity that
/// lands it there in an arc, and the time it takes (in the actor's timer).
///
/// The arc starts with a vertical speed of 28 per frame that falls by 5 each frame; it takes as many
/// frames as the pickup needs to come down below the target's height.
///
/// # Panics
///
/// If the target is not a position a whole number can hold (the console stops the game then).
#[doc(alias = "func_808001A0_chpickups")]
pub fn throw_to<W: PickupsServices>(world: &mut W, marker: MarkerId, target: &Vec3) {
    let actor = world.actor_of_marker(marker);
    let mut whole = IntVec3::default();
    vec3::float_to_int(&mut whole, target);
    let id = world.actors().get(actor).ids.actor_id();
    if !matches!(
        id,
        THROWN_TICKET
            | THROWN_HONEYCOMB
            | THROWN_CHEATO_PAGE
            | THROWN_DOUBLOON
            | THROWN_BLUE_EGG
            | THROWN_PINK_EGG
    ) {
        world.note_thrown(id);
    }
    world.start_state(actor, phase::THROWN);
    let start = world.actors().get(actor).position;
    let mut pickup = ThrownPickup {
        landing: *target,
        velocity: Vec3::new(
            whole.x as f32 - start.x,
            THROW_SPEED,
            whole.z as f32 - start.z,
        ),
    };
    let mut frames = 0.0_f32;
    let mut speed = THROW_SPEED;
    let mut height = start.y;
    while !(height < whole.y as f32 && speed < 0.0) {
        speed -= THROW_DROP;
        height += speed;
        frames += 1.0;
    }
    pickup.velocity.x /= frames;
    pickup.velocity.z /= frames;
    vec3::scale_assign(&mut pickup.velocity, FRAME_RATE);
    *local_mut::<W, ThrownPickup>(world, actor) = pickup;
    world.actors_mut().get_mut(actor).timer = frames * FRAME_RATE;
}

/// `func_80800344_chpickups`: a new pickup comes to rest.
#[doc(alias = "func_80800344_chpickups")]
pub fn rest<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    world.start_state(actor, phase::RESTING);
}

/// `func_80800364_chpickups`: a step of the flight: gravity, the move, and the landing (a sound by kind,
/// the stop at the landing height; a pickup thrown into a deleting marker disappears).
#[doc(alias = "func_80800364_chpickups")]
pub fn fly<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let pickup = *local_mut::<W, ThrownPickup>(world, actor);
    let ground = pickup.landing.y;
    let mut velocity = pickup.velocity;
    velocity.y -= GRAVITY * (FRAME_RATE * delta);
    let position = {
        let this = world.actors_mut().get_mut(actor);
        this.position.x += velocity.x * delta;
        this.position.y += velocity.y * delta;
        this.position.z += velocity.z * delta;
        this.position
    };
    local_mut::<W, ThrownPickup>(world, actor).velocity = velocity;
    if !(position.y < ground && velocity.y < 0.0) {
        return;
    }
    let (id, state) = id_and_state(world, actor);
    let data = world.content().collectibles.pickups;
    match id {
        THROWN_3CA | THROWN_3CB | THROWN_HONEYCOMB | THROWN_4D7 | THROWN_TICKET
        | THROWN_CHEATO_PAGE | THROWN_DOUBLOON => {}
        THROWN_BEAN => world.play_one_shot(actor, &position, data.bean_landing),
        _ => world.play_one_shot(actor, &position, data.landing),
    }
    world.actors_mut().get_mut(actor).position.y = ground;
    if state == phase::THROWN.0 && marker_kind(world, actor) == DISAPPEARING_MARKER_KIND {
        world.send_to_actor_id(LANDING_END_ACTOR, LANDING_END, 0);
        world.mark_for_deletion(actor);
    }
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_thrown(false);
    this.lifecycle.set_hand_over_pending(false);
    world.start_state(actor, phase::RESTING);
}

/// `func_80800528_chpickups`: the pickup is held: if it is not what the player carries any more, the
/// player loses its item and the pickup is deleted; if it was thrown, it is thrown again to the player.
#[doc(alias = "func_80800528_chpickups")]
pub fn follow_holder<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    let (marker, id) = {
        let this = world.actors().get(actor);
        (this.marker, this.ids.actor_id())
    };
    if world.held_item_marker() != marker {
        let player = world.main_player();
        world.lose_carried(player, id);
        world.mark_for_deletion(actor);
        return;
    }
    if world.actors().get(actor).lifecycle.thrown() {
        let player = world.main_player();
        let position = world.player_position(player);
        let marker = marker.expect("pickups: a held actor without a marker");
        throw_to(world, marker, &position);
    }
}

/// `func_808005B8_chpickups`: makes the pickup collidable or not and, while it rests, pushes the player
/// out of its cylinder (the mask is 8, or 10 when the pickup is not solid for the player).
#[doc(alias = "func_808005B8_chpickups")]
pub fn deflect<W: PickupsServices>(world: &mut W, actor: ActorIndex, on: bool) {
    world.set_collidable(actor, on);
    if world.actors().get(actor).territory.kind_state() == phase::RESTING.0 {
        let targets: u32 = if on { 8 } else { 10 };
        let position = world.actors().get(actor).position;
        let height = world.actor_height(actor);
        let radius = world.actor_radius(actor);
        world.keep_out_of_cylinder(&position, height, 0.0, radius, targets);
    }
}

/// `func_80800638_chpickups`: the update of each frame, by state; the deflecting kind also checks
/// whether it lets the player by.
#[doc(alias = "func_80800638_chpickups")]
pub fn update<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.pending_delete() {
        return;
    }
    let state = world.actors().get(actor).territory.kind_state();
    match state {
        s if s == phase::NEW.0 => rest(world, actor),
        s if s == phase::FLYING.0 || s == phase::THROWN.0 => fly(world, actor),
        s if s == phase::HELD.0 => follow_holder(world, actor),
        _ => {}
    }
    if marker_kind(world, actor) == DEFLECTING_MARKER_KIND {
        if world.flag_is_set(GOLD_RELIC_RETURNED) {
            deflect(world, actor, false);
        } else if world.main_player_is_in(BANJO_OR_BK) {
            deflect(world, actor, true);
        } else {
            deflect(world, actor, false);
        }
    }
}

/// `func_80800734_chpickups`: the thrown doubloon's first update: it starts upright.
#[doc(alias = "func_80800734_chpickups")]
pub fn first_update_spinning<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).rotation.x = 0.0;
}

/// `func_80800740_chpickups`: the update of the thrown doubloon: the pickup's, then the doubloon's spin.
#[doc(alias = "func_80800740_chpickups")]
pub fn update_spinning<W: PickupsServices>(world: &mut W, actor: ActorIndex) {
    update(world, actor);
    world.spin_doubloon(actor);
}

/// The hooks every kind has: the update and the message hook.
fn thrown_info<W: PickupsServices>(actor_id: ActorId) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        update: Some(update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the thrown doubloon: it spins (the first update and the update are its own).
pub fn thrown_doubloon_info<W: PickupsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update_spinning::<W>),
        first_update: Some(first_update_spinning::<W>),
        ..thrown_info(THROWN_DOUBLOON)
    }
}

/// The entry of the thrown doubloon (`chpickups_entrypoint_6`).
#[doc(alias = "chpickups_entrypoint_6")]
pub fn thrown_doubloon_entry<W: PickupsServices>() -> KindEntry<W> {
    thrown_entry(0x8080_0940, thrown_doubloon_info::<W>)
}

/// The entry of a kind: where its descriptor lies in the overlay's data, and its hooks.
fn thrown_entry<W: PickupsServices>(descriptor: u32, info: fn() -> ActorInfo<W>) -> KindEntry<W> {
    KindEntry {
        data: KindDataRef {
            overlay: OVERLAY,
            offset: descriptor - OVERLAY_BASE,
        },
        info,
    }
}

macro_rules! kinds {
    ($(($entry:ident, $info:ident, $id:ident, $descriptor:literal, $original:literal)),* $(,)?) => {$(
        #[doc = concat!("The entry of the thrown pickup of id `", stringify!($id), "`.")]
        #[doc(alias = $original)]
        pub fn $entry<W: PickupsServices>() -> KindEntry<W> {
            thrown_entry($descriptor, $info::<W>)
        }

        #[doc = concat!("The descriptor of the thrown pickup of id `", stringify!($id), "`.")]
        pub fn $info<W: PickupsServices>() -> ActorInfo<W> {
            thrown_info($id)
        }
    )*};
}

kinds!(
    (
        thrown_1d9_entry,
        thrown_1d9_info,
        THROWN_1D9,
        0x8080_0790,
        "chpickups_entrypoint_0"
    ),
    (
        thrown_3ca_entry,
        thrown_3ca_info,
        THROWN_3CA,
        0x8080_07D8,
        "chpickups_entrypoint_1"
    ),
    (
        thrown_3cb_entry,
        thrown_3cb_info,
        THROWN_3CB,
        0x8080_0820,
        "chpickups_entrypoint_2"
    ),
    (
        thrown_bean_entry,
        thrown_bean_info,
        THROWN_BEAN,
        0x8080_0868,
        "chpickups_entrypoint_3"
    ),
    (
        thrown_ticket_entry,
        thrown_ticket_info,
        THROWN_TICKET,
        0x8080_08B0,
        "chpickups_entrypoint_4"
    ),
    (
        thrown_cheato_page_entry,
        thrown_cheato_page_info,
        THROWN_CHEATO_PAGE,
        0x8080_08F8,
        "chpickups_entrypoint_5"
    ),
    (
        thrown_4d7_entry,
        thrown_4d7_info,
        THROWN_4D7,
        0x8080_0988,
        "chpickups_entrypoint_7"
    ),
    (
        thrown_blue_egg_entry,
        thrown_blue_egg_info,
        THROWN_BLUE_EGG,
        0x8080_09D0,
        "chpickups_entrypoint_8"
    ),
    (
        thrown_pink_egg_entry,
        thrown_pink_egg_info,
        THROWN_PINK_EGG,
        0x8080_0A18,
        "chpickups_entrypoint_9"
    ),
    (
        thrown_honeycomb_entry,
        thrown_honeycomb_info,
        THROWN_HONEYCOMB,
        0x8080_0A60,
        "chpickups_entrypoint_10"
    ),
);

/// The kinds of the module with the ids they are registered under, in the order of the entry points.
pub fn pickup_kinds<W: PickupsServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (THROWN_1D9, thrown_1d9_entry()),
        (THROWN_3CA, thrown_3ca_entry()),
        (THROWN_3CB, thrown_3cb_entry()),
        (THROWN_BEAN, thrown_bean_entry()),
        (THROWN_TICKET, thrown_ticket_entry()),
        (THROWN_CHEATO_PAGE, thrown_cheato_page_entry()),
        (THROWN_DOUBLOON, thrown_doubloon_entry()),
        (THROWN_4D7, thrown_4d7_entry()),
        (THROWN_BLUE_EGG, thrown_blue_egg_entry()),
        (THROWN_PINK_EGG, thrown_pink_egg_entry()),
        (THROWN_HONEYCOMB, thrown_honeycomb_entry()),
    ]
}

#[cfg(test)]
mod tests;
