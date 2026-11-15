//! Messages to actors and the reply registers (`core2/1EDA900.c`).
//!
//! A message goes to the kind's message hook and its `i32` reply is the
//! return value; an actor that does not accept messages answers -1. The
//! sends to many actors walk the array backwards, skip actors marked for
//! deletion and return the first positive reply (0 if there is none).
//!
//! Replies that are more than an `i32` go through three registers that a
//! hook sets and the sender reads after the send ([`MessageReplies`]).
//! They stay state, not return values (decision A6 of stage F): nothing
//! clears them, so a sender whose message no hook answered reads the
//! previous reply, and the port keeps that.
//!
//! - **\[E\]** The original wraps the hook's call in the overlay residency
//!   of the kind's code (`func_80081D34`, `func_80081D80`, `func_800819B4`):
//!   with static linking there is nothing to load or unload (R-3.6).
//! - The send to the props in the cubes around a point (`func_801013A8`)
//!   is ported with the cube grid (`world::spatial`, wave 4b): its callees
//!   hand out the cubes' prop lists, which the oracle can only give once
//!   that module runs.

use super::array::{ActorCursor, ActorIndex};
use super::kind::actor_info;
use super::markers::MarkerId;
use super::world::ActorWorld;
use bt_core::math::vec3::{Vec3, copy, distance_squared};

/// A message id. The kinds' handlers have a default branch and the game
/// passes ids through, so this is an open set of numbers, not an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Message(pub i32);

/// What the pointer register holds: what the replying kind chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyRef {
    /// A marker (the kinds that answer with another actor or a prop).
    Marker(MarkerId),
}

/// The three reply registers (`D_80135A70`, `D_80135A7C`, `D_80135A80`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MessageReplies {
    vector: Vec3,
    value: f32,
    pointer: Option<ReplyRef>,
}

impl MessageReplies {
    /// Sets the vector register.
    #[doc(alias = "func_80101010")]
    pub fn set_vector(&mut self, vector: &Vec3) {
        copy(&mut self.vector, vector);
    }

    /// Copies the vector register into `out`.
    #[doc(alias = "func_80101038")]
    pub fn vector(&self, out: &mut Vec3) {
        copy(out, &self.vector);
    }

    /// Sets the number register.
    #[doc(alias = "func_8010105C")]
    pub fn set_value(&mut self, value: f32) {
        self.value = value;
    }

    /// The number register.
    #[doc(alias = "func_80101068")]
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Sets the pointer register.
    #[doc(alias = "func_80101074")]
    pub fn set_pointer(&mut self, pointer: Option<ReplyRef>) {
        self.pointer = pointer;
    }

    /// The pointer register.
    #[doc(alias = "func_80101080")]
    pub fn pointer(&self) -> Option<ReplyRef> {
        self.pointer
    }
}

/// Sends a message to an actor and returns the reply of its kind's
/// message hook; -1 if the actor does not accept messages.
///
/// # Panics
///
/// If the actor's kind has no message hook (the original calls through the
/// NULL pointer).
#[doc(alias = "func_8010108C")]
pub fn send_message<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    arg: i32,
) -> i32 {
    if !world.actors().get(actor).behaviour.accepts_messages() {
        return -1;
    }
    let hook = actor_info(world, actor)
        .on_message
        .expect("a kind that accepts messages has a message hook");
    hook(world, actor, message, arg)
}

/// Sends a message to the actor of a marker.
#[doc(alias = "func_8010114C")]
pub fn send_to_marker<W: ActorWorld>(
    world: &mut W,
    marker: MarkerId,
    message: Message,
    arg: i32,
) -> i32 {
    let (actors, markers) = world.actors_and_markers();
    let actor = actors.of_marker(markers, marker);
    send_message(world, actor, message, arg)
}

/// Sends a message to every actor that `select` picks, backwards through
/// the array, skipping actors marked for deletion; returns the first
/// positive reply, 0 if there is none.
fn send_to_each<W: ActorWorld>(
    world: &mut W,
    message: Message,
    arg: i32,
    select: impl Fn(&super::array::Actor) -> bool,
) -> i32 {
    let mut cursor = ActorCursor::default();
    let mut result = 0;
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        let actor = world.actors().get(index);
        if !actor.lifecycle.pending_delete() && select(actor) {
            let reply = send_message(world, index, message, arg);
            if reply > 0 && result == 0 {
                result = reply;
            }
        }
        next = world.actors().previous(&mut cursor);
    }
    result
}

/// Sends a message to every actor with this actor id.
#[doc(alias = "func_80101180")]
pub fn send_to_actor_id<W: ActorWorld>(
    world: &mut W,
    actor_id: i32,
    message: Message,
    arg: i32,
) -> i32 {
    // The original compares the unsigned id with the int argument as
    // unsigned words.
    send_to_each(world, message, arg, |actor| {
        actor.ids.actor_id() == actor_id as u32
    })
}

/// Sends a message to every actor.
#[doc(alias = "func_80101238")]
pub fn broadcast<W: ActorWorld>(world: &mut W, message: Message, arg: i32) -> i32 {
    send_to_each(world, message, arg, |_| true)
}

/// Sends a message to every actor closer to `position` than `radius`.
#[doc(alias = "func_801012D0")]
pub fn send_within<W: ActorWorld>(
    world: &mut W,
    position: &Vec3,
    radius: f32,
    message: Message,
    arg: i32,
) -> i32 {
    let limit = radius * radius;
    send_to_each(world, message, arg, |actor| {
        distance_squared(&actor.position, position) < limit
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors, BehaviourFlags};
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::markers::Markers;

    /// A world with one kind whose hook replies with the actor's index
    /// minus one and appends the actor it was sent to.
    #[derive(Default)]
    struct TestWorld {
        actors: Actors,
        markers: Markers,
        replies: MessageReplies,
        info: ActorInfo<TestWorld>,
        seen: Vec<usize>,
    }

    impl ActorWorld for TestWorld {
        fn actors(&mut self) -> &mut Actors {
            &mut self.actors
        }
        fn markers(&mut self) -> &mut Markers {
            &mut self.markers
        }
        fn actors_and_markers(&mut self) -> (&mut Actors, &mut Markers) {
            (&mut self.actors, &mut self.markers)
        }
        fn replies(&mut self) -> &mut MessageReplies {
            &mut self.replies
        }
        fn kind_info(&mut self, _kind: KindRef) -> &ActorInfo<Self> {
            &self.info
        }
    }

    fn reply(world: &mut TestWorld, actor: ActorIndex, _message: Message, _arg: i32) -> i32 {
        world.seen.push(actor.0);
        actor.0 as i32 - 1
    }

    fn world(n: usize, accepting: &[usize]) -> TestWorld {
        let mut world = TestWorld::default();
        world.info.on_message = Some(reply);
        world.actors = Actors::from_actors(
            (0..n)
                .map(|i| Actor {
                    kind: Some(KindRef(0)),
                    behaviour: BehaviourFlags(if accepting.contains(&i) { 1 << 28 } else { 0 }),
                    ..Actor::default()
                })
                .collect(),
        );
        world
    }

    #[test]
    fn a_broadcast_goes_backwards_and_keeps_the_first_positive_reply() {
        let mut world = world(4, &[0, 1, 2, 3]);
        assert_eq!(broadcast(&mut world, Message(1), 0), 2);
        assert_eq!(world.seen, [3, 2, 1, 0]);
    }

    #[test]
    fn an_actor_that_does_not_accept_messages_answers_minus_one() {
        let mut world = world(2, &[1]);
        assert_eq!(send_message(&mut world, ActorIndex(0), Message(1), 0), -1);
        assert_eq!(send_message(&mut world, ActorIndex(1), Message(1), 0), 0);
        assert_eq!(world.seen, [1]);
    }

    #[test]
    fn the_registers_keep_a_reply_until_the_next_one() {
        let mut replies = MessageReplies::default();
        replies.set_pointer(Some(ReplyRef::Marker(MarkerId(3))));
        replies.set_value(2.5);
        replies.set_vector(&Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        });
        let mut out = Vec3::default();
        replies.vector(&mut out);
        assert_eq!((out.x, out.y, out.z), (1.0, 2.0, 3.0));
        assert_eq!(replies.value(), 2.5);
        assert_eq!(replies.pointer(), Some(ReplyRef::Marker(MarkerId(3))));
    }
}
