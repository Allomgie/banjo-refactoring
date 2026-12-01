//! The senders of the interrupts (`core2/1ECE0B0.c`, the part of the file that sends).
//!
//! A sender fills the fields of the player's interrupt block that the code needs, in the order
//! the original stores them, then sends the code through [`send_interrupt`]; nothing clears the
//! other arguments. The plain senders take the code ([`send_interrupt_with_word`],
//! [`send_interrupt_with_words`], [`send_interrupt_with_value`], [`send_interrupt_at`],
//! [`send_interrupt_at_with_value`], [`send_interrupt_at_with_word`], [`send_interrupt_from`]);
//! the named ones fix it ([`give_item`], [`hit`], [`hit_from_marker`], [`hit_from_point`],
//! [`push_from_marker`], [`push_from_point`], [`throw_from`], [`knock_from`], [`fire_to`],
//! [`call_to_actor`], [`shoot`], [`interrupt_48`], [`request_hurt_sound`], [`transform`],
//! [`held_item_ready`]); [`force_state`] and [`rest_and_lock`] put the player into the state it
//! rests in. The original takes the player's slot and looks the player up in the roster; here the
//! slot is the argument too.
//!
//! Equivalence decisions:
//!
//! * The plain senders return the reply (the original declares some of them `void`, and
//!   `func_800F7E3C` tests the reply of `func_800F7C58`); the named ones answer whether the state
//!   accepted the code (the reply is 2); [`give_item`] answers nothing.
//! * `func_800F7B9C`, the plain sender, is [`send_interrupt`] itself.
//! * `func_800F7AF4` and `func_800F7B1C` send the code of `HIT_FROM_POINT_UNGUARDED`, the code
//!   the plan calls the knock; `func_800F7AF4` is [`knock_from`] with the defaults of a throw.
//! * `func_800F7844`, `func_800F77E8` and `func_800F7814` are [`throw_from`] with the two floats of
//!   the call, or [`DEFAULT_THROW_SPEED`] and [`DEFAULT_THROW_FALL`], and without or with the
//!   hard form.
//! * [`force_state`]'s way beyond 1 to 5 does nothing, as in the original.

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::ControlLock;
use crate::actors::player::InterruptId;
use crate::actors::player::InterruptReply;
use crate::actors::player::PlayerSlot;
use crate::actors::player::StateTraits;
use crate::actors::player::TransformationId;
use crate::actors::player::lifecycle::handover::Arrival;
use crate::actors::player::state_machine::control_locks::SendBounds;
use crate::actors::player::state_machine::form_data::arrival_resting_state;
use crate::actors::player::state_machine::send_interrupt;
use crate::actors::player::state_machine::set_state;
use crate::world::transit::TransitWorld;
use bt_core::math::vec3::Vec3;

/// The speed a throw has when the caller gives none (the literal of `func_800F77E8`,
/// `func_800F7814` and `func_800F7AF4`).
pub const DEFAULT_THROW_SPEED: f32 = 840.0;
/// The fall a throw has when the caller gives none (the literal of the same three).
pub const DEFAULT_THROW_FALL: f32 = -1500.0;

/// What a thrown, fired or knocked player is told in its first word (the literals of
/// `func_800F7750`, `func_800F78EC` and `func_800F7B1C`).
const THROWN_WORD: i32 = 0xE;
const KNOCKED_WORD: i32 = 0x10;

/// Sends `interrupt` with the first word set (`func_800F7C58`; `func_800F78C8` is the call with
/// the code 0x17, `CUTSCENE_WORD`).
#[doc(alias = "func_800F7C58")]
#[doc(alias = "func_800F78C8")]
pub fn send_interrupt_with_word<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    word: i32,
) -> InterruptReply {
    world.player_mut(player).interrupt.set_word(0, word);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the first and the second word set (`func_800F7C9C`).
#[doc(alias = "func_800F7C9C")]
pub fn send_interrupt_with_words<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    first: i32,
    second: i32,
) -> InterruptReply {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, first);
    block.set_word(1, second);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the first float set (`func_800F7C0C`).
#[doc(alias = "func_800F7C0C")]
pub fn send_interrupt_with_value<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    value: f32,
) -> InterruptReply {
    world.player_mut(player).interrupt.set_value(0, value);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the position set (`func_800F7CF4`).
#[doc(alias = "func_800F7CF4")]
pub fn send_interrupt_at<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    position: &Vec3,
) -> InterruptReply {
    world.player_mut(player).interrupt.set_position(position);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the position, then the first float set (`func_800F7D38`).
#[doc(alias = "func_800F7D38")]
pub fn send_interrupt_at_with_value<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    position: &Vec3,
    value: f32,
) -> InterruptReply {
    let block = &mut world.player_mut(player).interrupt;
    block.set_position(position);
    block.set_value(0, value);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the position, then the first word set (`func_800F7D90`).
#[doc(alias = "func_800F7D90")]
pub fn send_interrupt_at_with_word<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    position: &Vec3,
    word: i32,
) -> InterruptReply {
    let block = &mut world.player_mut(player).interrupt;
    block.set_position(position);
    block.set_word(0, word);
    send_interrupt(world, player, interrupt)
}

/// Sends `interrupt` with the marker set (`func_800F7BC8`).
#[doc(alias = "func_800F7BC8")]
pub fn send_interrupt_from<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
    marker: Option<MarkerId>,
) -> InterruptReply {
    world.player_mut(player).interrupt.set_marker(marker);
    send_interrupt(world, player, interrupt)
}

/// Gives the player `amount` of the item `item` (`func_800F7664`): the first and the second word
/// are set and `GIVE_ITEM` is sent; the reply is not looked at.
#[doc(alias = "func_800F7664")]
pub fn give_item<W: SendBounds>(world: &mut W, player: PlayerSlot, item: i32, amount: i32) {
    send_interrupt_with_words(world, player, InterruptId::GIVE_ITEM, item, amount);
}

/// Hits the player with the hit `kind` from the side `side` (`func_800F798C`; `func_800F796C` is
/// the call with the side 1): the first word and the second word are set and `HIT` is sent.
/// Whether the state accepted it.
#[doc(alias = "func_800F798C")]
#[doc(alias = "func_800F796C")]
pub fn hit<W: SendBounds>(world: &mut W, player: PlayerSlot, kind: i32, side: i32) -> bool {
    send_interrupt_with_words(world, player, InterruptId::HIT, kind, side).is_accepted()
}

/// Hits the player from a marker (`func_800F79DC`): the first word, then the marker are set and
/// `HIT_FROM_MARKER` is sent. Whether the state accepted it.
#[doc(alias = "func_800F79DC")]
pub fn hit_from_marker<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: i32,
    marker: Option<MarkerId>,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, kind);
    block.set_marker(marker);
    send_interrupt(world, player, InterruptId::HIT_FROM_MARKER).is_accepted()
}

/// Hits the player from a point (`func_800F7A2C`): the first word, then the position are set and
/// `HIT_FROM_POINT` is sent. Whether the state accepted it.
#[doc(alias = "func_800F7A2C")]
pub fn hit_from_point<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: i32,
    point: &Vec3,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, kind);
    block.set_position(point);
    send_interrupt(world, player, InterruptId::HIT_FROM_POINT).is_accepted()
}

/// Pushes the player from a marker (`func_800F76B0`): the first word, then the marker are set and
/// `PUSHED_FROM_MARKER` is sent. Whether the state accepted it.
#[doc(alias = "func_800F76B0")]
pub fn push_from_marker<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: i32,
    marker: Option<MarkerId>,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, kind);
    block.set_marker(marker);
    send_interrupt(world, player, InterruptId::PUSHED_FROM_MARKER).is_accepted()
}

/// Pushes the player from a point (`func_800F7700`): the first word, then the position are set
/// and `PUSHED_FROM_POINT` is sent. Whether the state accepted it.
#[doc(alias = "func_800F7700")]
pub fn push_from_point<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: i32,
    point: &Vec3,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, kind);
    block.set_position(point);
    send_interrupt(world, player, InterruptId::PUSHED_FROM_POINT).is_accepted()
}

/// Throws the player away from `point` (`func_800F7750`; `func_800F7844`, `func_800F77E8` and
/// `func_800F7814` are the calls that pass the defaults [`DEFAULT_THROW_SPEED`] and
/// [`DEFAULT_THROW_FALL`] or the hard form): the speed, the fall, the first word (0xE) and the
/// position are set and `THROWN`, or `THROWN_HARD` for `hard`, is sent. Whether the state
/// accepted it.
#[doc(alias = "func_800F7750")]
#[doc(alias = "func_800F7844")]
#[doc(alias = "func_800F77E8")]
#[doc(alias = "func_800F7814")]
pub fn throw_from<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    point: &Vec3,
    speed: f32,
    fall: f32,
    hard: bool,
) -> bool {
    let interrupt = if hard {
        InterruptId::THROWN_HARD
    } else {
        InterruptId::THROWN
    };
    let block = &mut world.player_mut(player).interrupt;
    block.set_value(0, speed);
    block.set_value(1, fall);
    block.set_word(0, THROWN_WORD);
    block.set_position(point);
    send_interrupt(world, player, interrupt).is_accepted()
}

/// Knocks the player away from `point` (`func_800F7B1C`; `func_800F7AF4`, which the game never
/// calls, is the call with [`DEFAULT_THROW_SPEED`] and [`DEFAULT_THROW_FALL`]): as a throw, with
/// the first word 0x10, and sends `HIT_FROM_POINT_UNGUARDED`. Whether the state accepted it.
#[doc(alias = "func_800F7B1C")]
#[doc(alias = "func_800F7AF4")]
pub fn knock_from<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    point: &Vec3,
    speed: f32,
    fall: f32,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_value(0, speed);
    block.set_value(1, fall);
    block.set_word(0, KNOCKED_WORD);
    block.set_position(point);
    send_interrupt(world, player, InterruptId::HIT_FROM_POINT_UNGUARDED).is_accepted()
}

/// Fires the player to `target` (`func_800F78EC`): as a throw, with the first word 0xE, and
/// sends `FIRED`. Whether the state accepted it.
#[doc(alias = "func_800F78EC")]
pub fn fire_to<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    target: &Vec3,
    speed: f32,
    fall: f32,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_value(0, speed);
    block.set_value(1, fall);
    block.set_word(0, THROWN_WORD);
    block.set_position(target);
    send_interrupt(world, player, InterruptId::FIRED).is_accepted()
}

/// Calls the player to an actor (`func_800F7874`): the position, then the marker are set and
/// `WALK_TO_ACTOR` is sent. Whether the state accepted it.
#[doc(alias = "func_800F7874")]
pub fn call_to_actor<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    actor: Option<MarkerId>,
    point: &Vec3,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_position(point);
    block.set_marker(actor);
    send_interrupt(world, player, InterruptId::WALK_TO_ACTOR).is_accepted()
}

/// Shoots the player (`func_800F7A7C`): the third word is the shooter, the first the damage, the
/// second the kind, then the position is set and `SHOT` is sent (the default answer subtracts the
/// first word from the health). Whether the state accepted it.
#[doc(alias = "func_800F7A7C")]
pub fn shoot<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    shooter: i32,
    damage: i32,
    kind: i32,
    from: &Vec3,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(2, shooter);
    block.set_word(0, damage);
    block.set_word(1, kind);
    block.set_position(from);
    send_interrupt(world, player, InterruptId::SHOT).is_accepted()
}

/// Sends the interrupt 0x48 (`func_800F7DE8`): the first word, then the marker are set. Whether
/// the state accepted it.
#[doc(alias = "func_800F7DE8")]
pub fn interrupt_48<W: SendBounds>(
    world: &mut W,
    player: PlayerSlot,
    marker: Option<MarkerId>,
    word: i32,
) -> bool {
    let block = &mut world.player_mut(player).interrupt;
    block.set_word(0, word);
    block.set_marker(marker);
    send_interrupt(world, player, InterruptId::CODE_48).is_accepted()
}

/// Asks the player's state for a hurt sound (`func_800F7E3C`): `HURT_SOUND` with the first word
/// `sound`. Whether the state accepted it.
#[doc(alias = "func_800F7E3C")]
pub fn request_hurt_sound<W: SendBounds>(world: &mut W, player: PlayerSlot, sound: i32) -> bool {
    send_interrupt_with_word(world, player, InterruptId::HURT_SOUND, sound).is_accepted()
}

/// Transforms the player (`func_800F8730`): the drone's wanted transformation is set and
/// `TRANSFORM` is sent; if the state accepted it and the player is not the transformation yet,
/// the game restarts as it. Whether the state accepted it. The transformation is read after the
/// send, because the hook may change it.
#[doc(alias = "func_800F8730")]
pub fn transform<W: SendBounds + TransitWorld>(
    world: &mut W,
    player: PlayerSlot,
    transformation: TransformationId,
) -> bool {
    world
        .player_mut(player)
        .common
        .set_wanted_transformation(i32::from(transformation.0));
    let accepted = send_interrupt(world, player, InterruptId::TRANSFORM).is_accepted();
    if accepted && world.player(player).common.transformation() != transformation {
        world.restart_as(transformation);
    }
    accepted
}

/// Uses what the player carries (`func_800F87A4`): only if the player carries something and its
/// state has the trait `CARRYING`, `USE_CARRIED` is sent; whether the state accepted it. Without a
/// send, false.
#[doc(alias = "func_800F87A4")]
pub fn held_item_ready<W: SendBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    let carries = block.carry.held().is_some()
        && block
            .state
            .current_has(&world.players().state_table, StateTraits::CARRYING);
    carries && send_interrupt(world, player, InterruptId::USE_CARRIED).is_accepted()
}

/// Puts the player into the state it rests in on arrival, with the way of the arrival
/// (`func_800F608C`): way 1 at once; the ways 2 to 5 with the arrival 4, 3, 2 or 5 set while the
/// state is looked up and changed, and the arrival 1 afterwards; any other way does nothing.
#[doc(alias = "func_800F608C")]
pub fn force_state<W: SendBounds>(world: &mut W, player: PlayerSlot, way: i32) {
    match way {
        1 => rest(world, player),
        2 => rest_with_arrival(world, player, Arrival::BEE_CLASS_9),
        3 => rest_with_arrival(world, player, Arrival::CLASS_18),
        4 => rest_with_arrival(world, player, Arrival::TURNED),
        5 => rest_with_arrival(world, player, Arrival::DATA_5),
        _ => {}
    }
}

/// Sets the arrival, puts the player into its resting state and sets the arrival 1
/// (`func_800F604C`).
#[doc(alias = "func_800F604C")]
fn rest_with_arrival<W: SendBounds>(world: &mut W, player: PlayerSlot, arrival: Arrival) {
    world.players_mut().handover.set_arrival(arrival);
    rest(world, player);
    world.players_mut().handover.set_arrival(Arrival::PLAIN);
}

/// Changes to the state in which a player that has just arrived rests.
fn rest<W: SendBounds>(world: &mut W, player: PlayerSlot) {
    let state = arrival_resting_state(world, player);
    set_state(world, player, state);
}

/// Puts the player into its resting state and sets a control lock (`func_800F521C`): lock none
/// lets go of the top lock, any other pushes it.
#[doc(alias = "func_800F521C")]
pub fn rest_and_lock<W: SendBounds>(world: &mut W, player: PlayerSlot, lock: ControlLock) {
    rest(world, player);
    world.player_mut(player).set_control_lock(lock);
}
