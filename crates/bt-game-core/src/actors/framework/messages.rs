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
use super::kind::{AnimationTableRef, actor_info};
use super::markers::MarkerId;
use super::world::ActorWorld;
use crate::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_core::math::vec3::{Vec3, copy, distance_squared};

/// A message id. The kinds' handlers have a default branch and the game
/// passes ids through, so this is an open set of numbers, not an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Message(pub i32);

impl Message {
    /// Message 1: Bottles' revenge possesses the receiver (`ch/evilspirit.c`, wave 6, 6-3, its
    /// only sender); the battery and the walking beehive receive it.
    pub const POSSESSED: Message = Message(1);
    /// Message 2: Bottles' revenge releases the receiver. Same sender and receivers as
    /// [`POSSESSED`](Self::POSSESSED).
    pub const RELEASED: Message = Message(2);
    /// Sent to an actor to dismiss it (message 0x4F; wave 4d's unit `l9/combat` names it under its
    /// sender, P2-18; the receivers of wave 5 use it).
    pub const DISMISS: Message = Message(0x4F);
    /// Sent to every actor before the framework removes them all.
    pub const REMOVING_ALL: Message = Message(0x93);
    /// Sent to an actor when the update first asks whether it is active (`func_8010038C`). The kinds
    /// that keep links or settings answer it by (re)loading them: the lens flare registers its
    /// occlusion probe, the furnace fire and the fire kinds find the actors they link to again, the
    /// screen adjustment reloads the offset.
    pub const ACTIVATED: Message = Message(0x95);
    /// Sent when the actor's resources have been acquired (group 1 of wave
    /// 4a, `func_80103508`).
    pub const RESOURCES_ACQUIRED: Message = Message(0x29);
    /// Sent when the actor's resources have been released (group 1).
    pub const RESOURCES_RELEASED: Message = Message(0x2A);
    /// Asks the actor to run its pre-draw step (group 1; `core2/1EDAEA0.c`). The credits' lunch
    /// scene draws its actor on it.
    pub const PRE_DRAW: Message = Message(0x1F);
    /// Asks a kind with a pose for it (group 1).
    pub const POSE: Message = Message(0x9C);
    /// Asks the kind for its table of animations; the reply pointer holds
    /// it (group 1, `func_80102394`).
    pub const ANIMATION_TABLE: Message = Message(0x99);
    /// Tells the actor its respawn state (group 2, `func_801073AC`).
    pub const RESPAWN_STATE: Message = Message(0x8F);
    /// Tells the actors the map has been loaded, with the cutscene's id
    /// (group 2, `suautobaddies_entrypoint_1`). The Mumbo heal spell's beam reads the id on it.
    pub const MAP_LOADED: Message = Message(0x49);
    /// The message of the deferred send (group 2, `chbaddiesetup`).
    pub const AFTER_LOOP: Message = Message(0x3D);
    /// A cutscene character's step cue: tells the marker's actor that a foot comes down (message 0x5A,
    /// `inantab_entrypoint_2` of wave 4d's unit `l2/anim_cues`).
    pub const CUE_STEP: Message = Message(0x5A);
    /// The message of the deferred alternate send (group 2).
    pub const AFTER_LOOP_ALTERNATE: Message = Message(0x59);
    /// The message a player's contact sends to the actor it touches
    /// (`func_80109F18`, entry of the standard handler tables; step R-D,
    /// `g3/damage_targets.md` C4).
    pub const TOUCHED: Message = Message(0x3E);
    /// The message of a strike on the actor (`func_80109F40`; step R-D,
    /// `g3/damage_targets.md` C4).
    pub const STRUCK: Message = Message(0x3F);
    /// The message of a shot at the actor (`func_80109F68`; step R-D,
    /// `g3/damage_targets.md` C4).
    pub const SHOT: Message = Message(0x40);
    /// Asks the actor whether it takes a hit: the reply 0 refuses it
    /// (`func_80109F90`; step R-D, `g3/damage_targets.md` C5).
    pub const HIT_QUERY: Message = Message(0x41);
    /// What the player's code sends to an actor it notices
    /// (`func_8010D5DC`; step R-D, `g3/player_sense.md` C27, Q-g3-21).
    pub const PLAYER_NOTICE: Message = Message(0x32);
    /// Sent to an actor when a dialog it started ends
    /// (`subaddiedialog_entrypoint_12`; step R-D, `g3/talk_control.md`
    /// Q-g3-32: the name follows the plan's assumption, checked when
    /// `gc/dialog/exec` is ported).
    pub const DIALOG_ENDED: Message = Message(0x2E);
    /// Sent to an actor during a dialog (`subaddiedialog_entrypoint_13`;
    /// name as [`DIALOG_ENDED`](Self::DIALOG_ENDED)).
    pub const DIALOG_STEP: Message = Message(0x2F);
    /// Asks an actor for the choice of a dialog; the reply is used
    /// (`subaddiedialog_entrypoint_14`; name as
    /// [`DIALOG_ENDED`](Self::DIALOG_ENDED)).
    pub const DIALOG_CHOICE: Message = Message(0x30);
    /// Asks an actor a yes or no question of a dialog; the reply is used
    /// (`subaddiedialog_entrypoint_15`; name as
    /// [`DIALOG_ENDED`](Self::DIALOG_ENDED)).
    pub const DIALOG_QUERY: Message = Message(0x3A);
    /// Asks an actor to resolve a negative dialog id into a dialog; the
    /// reply is the dialog (`func_808010C8_subaddiedialog`, step R-D,
    /// `g3/talk_control.md` C11).
    pub const RESOLVE_DIALOG: Message = Message(0xB8);
    /// Tells an actor it has been handed an item; the argument is the item
    /// (`func_80800224_subaddieitem`, step R-D, `g3/talk_control.md` C19).
    pub const ITEM_RECEIVED: Message = Message(0x2D);

    /// A beehive tells its partner it is broken (`ch/beehive.c`, message 0x53; the receiver is
    /// another actor of the level's script).
    pub const HIVE_BROKEN: Message = Message(0x53);

    /// Asks an actor for the rows of the ice chunks it freezes into; the reply is their count, and
    /// the pointer register holds the list (`func_808017FC`'s unit, `ch/newfreezy.c`; 5b-1's
    /// repliers, `ReplyRef::IceChunks`).
    pub const ICE_CHUNKS: Message = Message(0x38);
    /// Asks a frozen actor for the angles its head looks by; the reply is above 0 when it answers,
    /// and the vector register holds them (`ch/newfreezy.c`).
    pub const LOOK_ANGLES: Message = Message(0x94);

    /// The detonator asks a target for its stand point; the target answers in the reply vector
    /// (`bs/tnt.c`; T1's protocol, P2-18; the receivers are wave 5's actors).
    pub const TARGET_STAND_POINT: Message = Message(6);
    /// The detonator tells a target to go off; the argument is the player's slot (`bs/tnt.c`;
    /// P2-18). The keep-out of `subsystems::physics::deflect` sends it to what it deflects, and the
    /// ice to a toucher that is finished (an egg that touched it): the value means "the toucher is
    /// done", and the one name serves the three senders.
    pub const TARGET_DETONATE: Message = Message(5);

    /// Sent to an actor an ice holds when it is frozen (message 3; `ch/freezy.c`, the plan's N22).
    pub const STAND_DOWN: Message = Message(3);
    /// Sent to an actor when its ice lets it go (message 4; `su/freezy.c`); the player's code sends it
    /// the same way to a frozen player's egg to let it go (`bs/firstp.c`).
    pub const STAND_TO: Message = Message(4);
    /// Told to the actors a player owns when the player leaves the form that owns them; the
    /// argument is the player's slot (message 0x2C; `ba/sub.c`'s leave). The drone's bubbled mode
    /// sends it to the captor when the player is released (the plan's `LEFT_BUBBLE`).
    pub const OWNER_GONE: Message = Message(0x2C);
    // Message 5 is also what the ice sends a toucher that is finished (an egg that touched it):
    // the freeze items use `TARGET_DETONATE` for it, the one name of the value.

    /// Sent to an object that fell out of the world: from the bounce (`ba/bounce`'s objects, argument 0)
    /// and, with argument 1, from the steps when the actor has fallen 1000 below the map's floor
    /// (`func_8010C3E8`, `core2/1EE4270.c`). A reply above 0 means it stopped itself and the actor
    /// stays; many kinds share the branch (`core2/1E72EA0.c`).
    pub const FELL_OUT: Message = Message(0x4D);
    /// Sent by a Mumbo pad to the kind its spell works on (`ch/mumbo/pad.c`); the argument is the
    /// pad's number for the targets that serve several pads. The heal spell and the enlarge and
    /// oxygenate targets take it as their cue.
    pub const MUMBO_SPELL: Message = Message(0x4B);
    /// Sent by Mumbo's life force spell to the character it was cast on when it is over
    /// (`ch/lifeforcespell.c`).
    pub const SPELL_DONE: Message = Message(0x4C);
    /// Asks an actor whether it aims the dialog's camera itself (`gc/dialog/camera.c`); a positive reply
    /// keeps the framing from the radius away. The timetable board of the train answers it too.
    pub const DIALOG_AIM_YOURSELF: Message = Message(0x52);
    /// The pod's message that asks the target to frame the shot (`gc/dialog/camera.c`, \[F13\]); the
    /// kinds that frame it themselves (the monster's interior, Mumbo's hut ...) answer it.
    pub const DIALOG_FRAME_SHOT: Message = Message(0x57);
    /// The end of the pod's node shot (message 0x0B), sent to the shot's owner; the argument is the node
    /// (D-W5-10, the sender's meaning). The pod's own node camera ends its shot on it, and the pad of
    /// Mumbo's heal spell takes it as its cancel.
    pub const SHOT_END: Message = Message(0x0B);
    /// An option menu's event to its owner (`gcnewoption_entrypoint_35`, `gc/newoption.c`): the row and
    /// the event travel packed in the argument. The cheats menu and the train's controls own one.
    pub const OPTION_EVENT: Message = Message(0x20);
    /// Sent every frame to the actor a stable player stands on (`core2/1E6F080.c`; the argument is the
    /// player's slot). The name follows the sender: the message does not mean that the player talks
    /// (D-W5-11); the train's controls answer it by talking, and wave 5's switch library uses it too
    /// (D-W5-5).
    pub const STOOD_ON_TALK: Message = Message(0x91);

    /// The exploder's message that draws the model with the frame's list (`ch/exploder.c`; the gas fog
    /// answers it too).
    pub const DRAW_NOW: Message = Message(0xAB);
    /// The question to the source for its model id (`ch/exploder.c`; a reply above 0 is the answer).
    pub const ASK_MODEL: Message = Message(0x8D);
    /// Tells the source it has been exploded (`ch/exploder.c`; the argument is the model). The walls,
    /// plates and blockages that break, and the submarine's torpedo, answer it.
    pub const EXPLODED: Message = Message(0x90);
    /// Tells the marker's actor a skeleton explosion happened (`ch/skeletonexplode.c`).
    pub const SKELETON_EXPLODED: Message = Message(0xF);

    /// Tells an actor it burns (argument 1) or no longer burns (argument 0) (`ch/flamer.c`).
    pub const BURNING: Message = Message(0x2B);
    /// Tells the source of a fire that it set another actor alight (`ch/flamer.c`, `ch/bonfirecavern.c`,
    /// `ch/nicecavemen.c`; the egg answers it, `su/egg.c`).
    pub const IGNITED_BY: Message = Message(0x92);

    /// Asks the torpedo to be recalled (the submarine's torpedo kind, `ch/torpedo.c`; `ba/sub.c` and the
    /// eggs' proximity code are its other receivers).
    pub const RECALLED: Message = Message(0x78);
    /// The quiet blast: sent to the torpedo or egg that a shooter's shot ended (`ch/flysaucer.c`,
    /// `ch/minisubgame.c`, `ch/monsterinterior.c`, `ch/balloonburst.c`).
    pub const QUIET_BLAST: Message = Message(0x98);

    /// The first person's call-out: tells the actors around a point (the player's position) that the player calls; the
    /// argument is the player's slot (message 0x6F; sender `bs/firstp.c` through the around-a-point send; receiver: the
    /// door's `on_message`, `ch/door.c`, which answers it when it is flagged to).
    pub const CALL_OUT: Message = Message(0x6F);
    /// The first person is raised: sent to every actor, the argument is the player (message 0x77; sender `bs/firstp.c`;
    /// receivers: the doors and gates that wait for it, `ch/temple/lobbydoor.c`, `ch/tnt/mineshoot.c`, `ch/clinker.c`,
    /// `ch/monsterinterior.c`).
    pub const FIRST_PERSON_RAISED: Message = Message(0x77);
    /// A taken nest comes back at once (message 0x76; receivers the nest kinds' `on_message`, `ch/nests.c`).
    pub const REAPPEAR: Message = Message(0x76);
    /// Tells a taxi passenger that has just been spawned which one it is; the argument is the passenger's id (message 0x44;
    /// sender `su/baddie/taxi.c`, the spawn of the passenger; receivers: the passenger kinds' `on_message`, e.g. `ch/floaty.c`,
    /// `ch/sabreman.c`, `ch/terryegg.c`, `ch/boggy/fatboy.c`).
    pub const PASSENGER_ID: Message = Message(0x44);
    /// A player in the match died; the argument is the player's slot (message 0x71, to the match actor 0x2C4; senders the
    /// first person, `bs/firstp.c`, and the forms that can end a match, `bs/sub.c`, `bs/beemain.c`; receiver `ch/fpsgame.c`).
    /// Not [`PLAYER_DIED`](Self::PLAYER_DIED) (0x96): that one is the death trigger's message to the player's own actors.
    pub const MATCH_PLAYER_DIED: Message = Message(0x71);
    /// The clockwork's state for the match: sent every frame while a match runs; the argument is the seconds left in the
    /// high half and the owner's slot in the low half (message 0x75, to the match actor 0x2C4; sender the first person,
    /// `bs/firstp.c`; receivers `ch/fpsgame.c` and `ch/quiz.c`).
    pub const CLOCKWORK_STATUS: Message = Message(0x75);
    /// The clockwork Kazooie's end: sent around the player's position when the egg blows up or the fuse runs out, and to
    /// the end-level actor 0x418, whose answer 1 means that it ends the clockwork itself (message 0x39; sender
    /// `bs/babykaz.c`, three sends; receivers `ch/weldarboss.c`, `ch/fantasy/safeswitch.c`, `ch/crate.c` and the core
    /// module `core2/1E66990.c`).
    pub const CLOCKWORK_END: Message = Message(0x39);

    /// The horn of the van, sent to the props near it (`ba/van.c`; the argument is the player's slot).
    pub const HORN: Message = Message(0x19);
    /// Tells the actors an ability has been learned; the argument is the ability.
    pub const ABILITY_LEARNED: Message = Message(0x1A);
    /// Tells the actors the duo has split up (`ba/duo.c`, to the duo's actor).
    pub const DUO_SPLIT_UP: Message = Message(0x16);
    /// Tells the actors the duo has rejoined (`ba/duo.c`).
    pub const DUO_REJOINED: Message = Message(0x17);
    /// The message that tells an egg the player is done with it (the player's hatch state sends it to the egg
    /// it sat on; `ch/secreteggs.c` starts its hatch on it).
    pub const DONE_WITH_EGG: Message = Message(0x18);
    /// The hit handler's message to the hitter (`core2/1E67DA0.c`): the reply picks the kind of push or
    /// hit; the argument packs the hit type and the player's id. Torpedoes, coasters and the antab
    /// answer it.
    pub const HIT_REPLY: Message = Message(0x50);
    /// Sent to the cutscene prop (actor 0x2B0) with the state it is to show (`ch/gold/statue.c` sends 2
    /// when the statue wakes, `ch/rainbow.c`, `ch/wumbawigwam.c` and `ch/factory/empspell.c` other
    /// values). Named from its senders' use; the prop's kinds answer it.
    pub const CUTSCENE_PROP_STATE: Message = Message(0xBB);
    /// Every actor gets it when the player's death fires, with the player's slot as the argument
    /// (the original's literal 0x96, `subsystems::..::death_trigger`); if no actor answers, the death goes on.
    pub const PLAYER_DIED: Message = Message(0x96);
    /// The large T-Rex's roar, sent to the props near the player with the player's slot as the argument
    /// (`bs/trexlarge.c`). No kind of the port answers it yet.
    pub const LARGE_ROAR: Message = Message(0x1B);
    /// Asks a kind how it can be seen: 1, or 2 in a state of its own. Mingy Jongo's spell
    /// (`ch/evilmumbo.c`) answers it; the octopus (`ch/octopus.c`) will too, it is not ported yet.
    pub const VISIBILITY_QUERY: Message = Message(0x1C);
    /// The small T-Rex's short roar, sent to the props near the player with the player's slot as the
    /// argument (`bs/trexsmall.c`). `ch/smalltrexdoor.c` (the door opens) and `ch/dino/roargrill.c` (the
    /// grill's sequence) answer it; neither is ported yet.
    pub const SMALL_ROAR_SHORT: Message = Message(0x1D);
    /// The small T-Rex's long roar (`bs/trexsmall.c`); answered like [`Message::SMALL_ROAR_SHORT`].
    pub const SMALL_ROAR_LONG: Message = Message(0x1E);
    /// Sent to the parent that holds a spawned collectible, with the packed item (`func_800D0DAC`; the
    /// name is its one receiver's, 5c-5's Ssslumber).
    pub const RELEASE_HELD: Message = Message(0x0D);
    /// Sent to a collectible of the "falls" table: it drops in (`func_800CFBC8`, argument 1).
    pub const COLLECTIBLE_FALLS: Message = Message(0x12);
    /// Sent to a new collectible with its number as the argument (`func_800CFBC8`).
    pub const COLLECTIBLE_NUMBER: Message = Message(0x13);
    /// Sent to a collectible spawned with the effect: it sparkles (`func_800D0DAC`, argument 1).
    pub const COLLECTIBLE_SPARKLES: Message = Message(0x14);
    /// Sent to a collectible that has a light row (`func_800CFBC8`, argument 1).
    pub const COLLECTIBLE_LIGHT: Message = Message(0x55);
    /// Sent to every actor when a Jinjo or a jiggy is collected: the argument is the packed item
    /// (`func_800D0BD4`).
    pub const COLLECTIBLE_COLLECTED: Message = Message(0xB7);

    /// Sent to a door's own actor when its opening has ended (message 0x9D; `ch/door.c`). The members
    /// of the door family and the actors that wait for a door answer it.
    pub const DOOR_OPENED: Message = Message(0x9D);
    /// Sent to a door's own actor when its closing has ended (message 0x9E; `ch/door.c`).
    pub const DOOR_CLOSED: Message = Message(0x9E);
    /// The party is beaten: the players' death sends it to every actor (message 0x9F; the sender
    /// `actors::player::states::die` keeps a private constant for it until 5b-4's `hag1` unit).
    /// Mingy Jongo (`ch/evilmumbo.c`), the dragon brothers (`ch/dragonbrothers.c`) and Terry
    /// (`ch/dino/boss.c`) answer it by ending the fight.
    pub const PARTY_DEFEATED: Message = Message(0x9F);
    /// The camera tells the actor of a node camera's shot that the camera reached a node; the
    /// argument is the node (message 0x0E; the pod's sender, `ch/door.c` answers it for the shots
    /// it waits for).
    pub const POD_NODE_REACHED: Message = Message(0x0E);
    /// Bottles' revenge asks the actor it possesses where it is attached (message 0x97;
    /// `ch/evilspirit.c`, wave 6, 6-3, its only sender): the vector register holds the offset from
    /// the actor's position.
    pub const ATTACH_POINT: Message = Message(0x97);
    /// A walker asks its own message hook for a state change; the argument is the packed request
    /// (state and reason), a reply above 0 accepts it (message 0x42; `su/coaster.c`, 5b-1).
    pub const STATE_REQUEST: Message = Message(0x42);
    /// A walker is beaten and dies (message 0x9A; the walker's library answers it, its sender is
    /// Grunty, 5b-4).
    pub const BEAT: Message = Message(0x9A);
    /// Where can you be aimed at (message 0xA2, asked through `FrameworkWorld::target_points`):
    /// the reply counts the points, the pointer register names them.
    pub const TARGET_POINTS: Message = Message(0xA2);
    /// A walker's attack stomps the ground (message 0xB6; sent by the walker to itself, its
    /// members answer it, `su/coaster/hit.c`).
    pub const STOMPED: Message = Message(0xB6);
}

/// What the pointer register holds: what the replying kind chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyRef {
    /// A marker (the kinds that answer with another actor or a prop).
    Marker(MarkerId),
    /// A kind's table of animations: the reply to message 0x99, which
    /// `func_80102394` asks for (`animation.md`; prepared for step K1).
    AnimationTable(AnimationTableRef),
    /// The list of the pieces an ice block breaks into: the reply of a frozen kind to the message
    /// that asks for them (`ICE_CHUNKS`; Q-4dL9-14, P3-20). The list is the content's.
    IceChunks(IceChunksRef),
    /// The places of Mr. Patch's patches: his reply to [`Message::TARGET_POINTS`]. The list is the
    /// content's, as many points as the reply counts.
    MrPatchTargets,
    /// The exposed boil or the eye of Lord Woo Fak Fak: his reply to [`Message::TARGET_POINTS`].
    /// The point is the content's.
    WooFakFakTarget,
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
    let actor = world.actors().of_marker(world.markers(), marker);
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
        u32::from(actor.ids.actor_id().0) == actor_id as u32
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

    #[test]
    fn the_message_ids_are_distinct_numbers_of_the_plans() {
        let ids = [
            (Message::POSSESSED, 1),
            (Message::RELEASED, 2),
            (Message::HIVE_BROKEN, 0x53),
            (Message::REMOVING_ALL, 0x93),
            (Message::REAPPEAR, 0x76),
            (Message::ACTIVATED, 0x95),
            (Message::RESOURCES_ACQUIRED, 0x29),
            (Message::RESOURCES_RELEASED, 0x2A),
            (Message::PRE_DRAW, 0x1F),
            (Message::POSE, 0x9C),
            (Message::ANIMATION_TABLE, 0x99),
            (Message::RESPAWN_STATE, 0x8F),
            (Message::MAP_LOADED, 0x49),
            (Message::AFTER_LOOP, 0x3D),
            (Message::AFTER_LOOP_ALTERNATE, 0x59),
            (Message::TOUCHED, 0x3E),
            (Message::STRUCK, 0x3F),
            (Message::SHOT, 0x40),
            (Message::MUMBO_SPELL, 0x4B),
            (Message::SPELL_DONE, 0x4C),
            (Message::HIT_QUERY, 0x41),
            (Message::PLAYER_NOTICE, 0x32),
            (Message::DIALOG_ENDED, 0x2E),
            (Message::DIALOG_STEP, 0x2F),
            (Message::DIALOG_CHOICE, 0x30),
            (Message::DIALOG_QUERY, 0x3A),
            (Message::STAND_DOWN, 3),
            (Message::STAND_TO, 4),
            (Message::OWNER_GONE, 0x2C),
            (Message::TARGET_DETONATE, 5),
            (Message::SHOT_END, 0x0B),
            (Message::RESOLVE_DIALOG, 0xB8),
            (Message::ITEM_RECEIVED, 0x2D),
            (Message::ICE_CHUNKS, 0x38),
            (Message::LOOK_ANGLES, 0x94),
            (Message::STATE_REQUEST, 0x42),
            (Message::BEAT, 0x9A),
            (Message::TARGET_POINTS, 0xA2),
            (Message::STOMPED, 0xB6),
        ];
        for (i, (message, value)) in ids.iter().enumerate() {
            assert_eq!(message.0, *value);
            assert!(ids[..i].iter().all(|(other, _)| other != message));
        }
    }

    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::flags::BehaviourFlags;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    /// A world with one kind whose hook replies with the actor's index
    /// minus one and appends the actor it was sent to.
    #[derive(Default)]
    struct TestWorld {
        framework: Framework,
        info: ActorInfo<TestWorld>,
        seen: Vec<usize>,
    }

    impl ActorWorld for TestWorld {
        unreached_actor_world!("the unit-test world of messages");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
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
        world.framework.actors = Actors::from_actors(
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
