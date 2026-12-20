//! The switch library (`overlays/ch/swit.c`): the state machine of a switch
//! that a player's weight or attack presses, and the pieces a member of the
//! family builds its own switch from.
//!
//! About forty kinds of the game are switches or have one. A member keeps the
//! library's four words ([`Switch`]) in its local block, names the library's
//! hooks ([`update`], [`on_message`]) in its descriptor and binds its flag
//! in its first update ([`bind_flag`], [`bind_linked`]). Words 0 to 3 of the
//! block stay the member's own: the hooks are generic over the member's state
//! `S`, which holds the part ([`Embeds`]); a member without words of its own
//! names [`Switch`] itself.
//!
//! This part of the library is the flag switch: a player of an allowed
//! transformation stands on it (or presses it with a notice) and is held
//! there for a moment; then the switch goes down, sets its flag and tells the
//! actor itself ([`messages::SWITCH_PRESSED`]); when nobody stands on it any
//! more it comes up again, clears the flag and says so
//! ([`messages::SWITCH_RELEASED`]).
//!
//! The library's other part are three more shapes that share the words:
//!
//! - the **pounded switch** ([`bind_pounded`], [`update_pounded`], [`on_message_pounded`] and the
//!   table [`pound_handlers`]): a touch attack or a player standing on it presses it, and it
//!   stays down;
//! - the **timed switch** ([`bind_timed`], [`update_timed`] and the table [`toggle_handlers`]):
//!   an attack or an egg toggles it, and it comes up after its time;
//! - the switch **released by a second flag** ([`bind_flag_with_reset`],
//!   [`update_released_by_flag`] and the table [`press_handlers`]).
//!
//! The tables of contact hooks are values here ([`MarkerHandlers`]); each has its
//! [`HandlersRef`](bt_game_core::actors::framework::markers::HandlersRef) in [`crate::handlers`].
//!
//! The part is stored in words 4 to 7 of the actor's local block, which the
//! host's state holds as it likes: the stored form is the adapter's.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::deferred::{float_of_word, word_of};
use bt_game_core::actors::framework::handlers::{HitMatch, MarkerHandlers};
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::send_message;
use bt_game_core::actors::framework::{ActorIndex, ActorWorld, Embeds, KindState, Message};
use bt_game_core::actors::framework::{kind::ActorId, local_part_mut};
use bt_game_core::actors::player::{AttackKind, PlayerSlot, TransformationId, TransformationMask};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::collision::CollisionQuerier;
use bt_game_core::subsystems::progress::GameFlag;

/// The switch's messages: module constants, since 0x07 and 0x08 have other
/// meanings in other kinds (the door's are [`door::messages`]).
///
/// [`door::messages`]: super::door::messages
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// The switch went down: the flag is set. The actor sends it to itself, and the
    /// member's message hook takes it from there.
    pub const SWITCH_PRESSED: Message = Message(0x07);
    /// The switch came up: the flag is clear.
    pub const SWITCH_RELEASED: Message = Message(0x08);
}

/// The transformations a switch accepts as pressers when its member names none: all.
pub const ANY_PRESSER: TransformationMask = TransformationMask(u32::MAX);

/// The animations of a switch, which are also its state numbers.
const UP: AnimationIndex = AnimationIndex(1);
/// The switch is going down.
const PRESSING: AnimationIndex = AnimationIndex(2);
/// The switch is down.
const DOWN: AnimationIndex = AnimationIndex(3);
/// The switch is coming up.
const RISING: AnimationIndex = AnimationIndex(4);

/// The seconds a player has to stand on a switch before it goes down.
const HOLD_TIME: f32 = 0.375;

/// The seconds the switch waits after a player has left it, before it comes up.
const RELEASE_TIME: f32 = 0.15;

/// The sound of the switch coming up (the sound list's first).
const RELEASE_SOUND: i32 = 0;

/// The bit of a floor's flags that hides the floor from the switch ("hidden floor").
const HIDDEN_FLOOR: u32 = 0x0800_0000;

/// The number of players a switch looks through for a second one on it.
const PLAYER_SLOTS: i32 = PlayerSlot::COUNT;

/// The library's words of a switch (words 4 to 7 of the local block).
///
/// Word 5 is one word with two views: the library's own flag switch reads it as the
/// transformations that may press ([`Switch::pressers`]), the released switch as the flag that
/// resets it ([`Switch::reset_flag`]); a member stores one of the two.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Switch {
    /// +0x28. The player who presses a pounded or a notified switch.
    pub presser: PlayerSlot,
    /// +0x2C. Word 5 as stored.
    word5: u32,
    /// +0x30. Whether the switch is deactivated once pressed (stays down). The original
    /// stores only 0 and 1 and tests for 0.
    pub deactivates_when_pressed: bool,
    /// +0x34. The flag the switch sets when it is down.
    pub flag: GameFlag,
}

impl KindState for Switch {}

impl Switch {
    /// The transformations that press the switch (word 5, read as a mask).
    pub fn pressers(&self) -> TransformationMask {
        TransformationMask(self.word5)
    }

    /// Stores the transformations that press the switch.
    pub fn set_pressers(&mut self, pressers: TransformationMask) {
        self.word5 = pressers.0;
    }

    /// The flag that resets a released switch (word 5, read as a flag); `None` for the
    /// original's -1.
    pub fn reset_flag(&self) -> Option<GameFlag> {
        (self.word5 != u32::MAX).then_some(GameFlag(self.word5 as u16))
    }

    /// Stores the flag that resets a released switch.
    pub fn set_reset_flag(&mut self, flag: Option<GameFlag>) {
        self.word5 = flag.map_or(u32::MAX, |flag| u32::from(flag.0));
    }
}

/// What a switch asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41; the kit's and the framework's functions that only need the actors run
/// for real: `send_message`). The send by actor id is a method too, as in the pickups: a world
/// that holds the actor array answers it with `messages::send_to_actor_id`.
pub trait SwitchServices: ActorWorld {
    /// `func_800D9078`: steps a timer by the frame's time (`FrameTime::step_timer`); whether it
    /// ran out. The timer is written before the answer.
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// `func_800D90A4`: as [`step_timer`](Self::step_timer), and a timer that ran out stays
    /// at 0 (`FrameTime::step_timer_or_expire`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;

    /// `func_80101180`: sends a message to every actor of a kind, by actor id, and answers the
    /// first positive reply (`messages::send_to_actor_id`).
    fn send_to_actor_id(&mut self, actor_id: ActorId, message: Message, argument: i32) -> i32;

    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;

    /// `func_80102424`: plays an animation, which is also the actor's state number
    /// (`animation::playback::play_animation`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_80102204`: poses the actor's vertices now (`animation::posing::pose_vertices_now`).
    fn pose_vertices_now(&mut self, actor: ActorIndex);

    /// `func_80102E08`: puts the actor on the floor below it (`rotation::align_to_floor`).
    fn align_to_floor(&mut self, actor: ActorIndex) -> bool;

    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// `func_800DA524`: clears a progress flag (`ProgressWorld::clear_progress_flag`).
    fn clear_progress_flag(&mut self, flag: GameFlag);

    /// `_gcaudiolist_entrypoint_0`: plays a sound of the sound list
    /// (`SoundWorld::play_sound_list`).
    fn play_sound_list(&mut self, index: i32);

    /// `_plsu_entrypoint_1`: the first player of a transformation; `NONE` if there is none
    /// (`PartyWorld::slot_of_transformation`).
    fn slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot;

    /// `_plsu_entrypoint_0`: the player nearest to a point, and where it is
    /// (`PartyWorld::nearest_player`).
    fn nearest_player(&mut self, point: &Vec3) -> (PlayerSlot, Vec3);

    /// `func_800F5410`: what a player is (`PlayerWorld::transformation_of`).
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;

    /// `func_800F7F98`: freezes or frees a player's input (`PlayerWorld::set_input_frozen_of`).
    fn set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool);

    /// `func_800F55FC`: the flags of the floor a player stands on (`PartyWorld::floor_flags_of`).
    fn floor_flags_of(&mut self, player: PlayerSlot) -> u32;

    /// `func_800F64A4`: whether a player's transformation is in a set
    /// (`PlayerWorld::has_transformation_in`).
    fn has_transformation_in(&mut self, player: PlayerSlot, mask: TransformationMask) -> bool;

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F6438`: whether a player is there (`PlayerWorld::is_present`).
    fn is_present(&mut self, player: PlayerSlot) -> bool;

    /// `func_800F6C5C`: whether a player stands stable (`PlayerWorld::is_stable`).
    fn is_stable(&mut self, player: PlayerSlot) -> bool;

    /// `func_800F55D0`: the marker a player stands on (`PlayerWorld::standing_on`).
    fn standing_on(&mut self, player: PlayerSlot) -> Option<MarkerId>;

    /// `func_800F7874`: calls a player to an actor's marker at a point
    /// (`state_machine::requests::call_to_actor`); whether its state accepted it.
    fn call_to_actor(&mut self, player: PlayerSlot, actor: Option<MarkerId>, point: &Vec3) -> bool;

    /// `func_800CB854`: who asks the collision now (`collision::querier`).
    fn querier(&mut self) -> CollisionQuerier;

    /// `func_80100120`: runs an actor's first update if it has not run
    /// (`manager::run_first_update`).
    fn run_first_update(&mut self, actor: ActorIndex);

    /// `_capod_entrypoint_13`: the camera shot of a node for the main player, held by a marker
    /// (`CameraWorld::main_enter_pod_with_node_camera`).
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    /// `func_80106790`: the actor a marker belongs to (`ActorArray::of_marker`, which needs the
    /// markers next to the array; the pickups have the same method).
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;

    /// `func_8008FCC8`: what the main player's attack touches
    /// (`main_player_attack_on`; bound `PartyWorld + PlayerWorld`).
    fn main_player_attack_on(&mut self, target: Option<MarkerId>) -> AttackKind;

    /// `func_8008FCF4`: the attack the main player's touch makes
    /// (`main_player_touch_attack`; bound `PartyWorld + AbilitiesWorld`).
    fn main_player_touch_attack(&mut self) -> AttackKind;

    /// `func_80101E14`: whether the actor's animation has passed a time
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;

    /// `func_80101EE4`: sets the time of the actor's animation
    /// (`animation::playback::set_timer`; bound `AnimationWorld`).
    fn set_animation_timer(&mut self, actor: ActorIndex, time: f32);

    /// `func_800F6CC8`: whether a player is busy (`api::state::is_busy`; bound `PlayersState`).
    fn is_busy(&mut self, player: PlayerSlot) -> bool;

    /// `func_800D8FF8`: the frame's time step in seconds (`FrameTime::delta`, read through
    /// `EngineWorld::frame_time`).
    fn frame_delta(&mut self) -> f32;

    /// `func_80108F08`: applies a hit to a victim (`combat::apply_hit`; bound `HitWorld`). The
    /// kit's function stands behind the tables' hit slot.
    fn apply_hit(&mut self, victim: MarkerId, attacker: Option<MarkerId>, hit: HitMatch);
}

/// What a switch's functions need of the game: the services, nothing else. Every world that
/// has them is one.
pub trait SwitchWorld: SwitchServices {}

impl<W: SwitchServices> SwitchWorld for W {}

/// The switch part of the member's state.
fn part<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
) -> &mut Switch {
    local_part_mut::<W, S, Switch>(world, actor)
}

/// The actor's state number.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The transformation of the presser, which the actor keeps in its target pitch.
fn presser_transformation<W: ActorWorld>(world: &W, actor: ActorIndex) -> TransformationId {
    TransformationId(word_of(world.actors().get(actor).target_pitch) as u8)
}

/// Stores the transformation of the presser in the target pitch.
fn set_presser_transformation<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    transformation: TransformationId,
) {
    world.actors_mut().get_mut(actor).target_pitch = float_of_word(i32::from(transformation.0));
}

/// Whether the switch is down: the first latch of the actor's lifecycle.
fn is_pressed<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

fn set_pressed<W: ActorWorld>(world: &mut W, actor: ActorIndex, pressed: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(pressed);
}

/// Whether a player stands on the switch: the kind's value of the actor's ids.
fn is_stood_on<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).ids.kind_value() != 0
}

fn set_stood_on<W: ActorWorld>(world: &mut W, actor: ActorIndex, stood_on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_kind_value(u32::from(stood_on));
}

/// The switch's update (`chswitch_entrypoint_6`): a pressed switch is held by its player until
/// the hold time is over, then goes down and says so; when nobody stands on it any more, it comes
/// up after a moment and says so.
#[doc(alias = "chswitch_entrypoint_6")]
pub fn update<W: SwitchWorld, S: Embeds<Switch> + Default>(world: &mut W, actor: ActorIndex) {
    match kind_state(world, actor) {
        PRESSING if world.is_stopped(actor) => world.play_animation(actor, DOWN),
        DOWN => update_down::<W, S>(world, actor),
        RISING if world.is_stopped(actor) => {
            let flag = part::<W, S>(world, actor).flag;
            world.actors_mut().get_mut(actor).set_active(false);
            world.play_animation(actor, UP);
            world.clear_progress_flag(flag);
            set_presser_transformation(world, actor, TransformationId::NONE);
            send_message(world, actor, messages::SWITCH_RELEASED, 0);
        }
        _ => {}
    }
    set_stood_on(world, actor, false);
}

/// The update of a switch that is down: the presser's hold time runs, or the release time.
fn update_down<W: SwitchWorld, S: Embeds<Switch> + Default>(world: &mut W, actor: ActorIndex) {
    let transformation = presser_transformation(world, actor);
    let player = world.slot_of_transformation(transformation);
    if !is_pressed(world, actor) && !player.is_none() {
        let mut hold = world.actors().get(actor).target_yaw;
        let held = world.step_timer(&mut hold);
        world.actors_mut().get_mut(actor).target_yaw = hold;
        if held {
            let (flag, deactivates) = {
                let switch = part::<W, S>(world, actor);
                (switch.flag, switch.deactivates_when_pressed)
            };
            world.set_input_frozen_of(player, false);
            world.set_progress_flag(flag);
            set_pressed(world, actor, true);
            if deactivates {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            send_message(world, actor, messages::SWITCH_PRESSED, 0);
        }
    } else if !is_stood_on(world, actor) || player.is_none() {
        let mut timer = world.actors().get(actor).timer;
        let expired = world.step_timer_or_expire(&mut timer);
        world.actors_mut().get_mut(actor).timer = timer;
        if expired {
            world.play_sound_list(RELEASE_SOUND);
            world.play_animation(actor, RISING);
            set_pressed(world, actor, false);
            world.actors_mut().get_mut(actor).target_yaw = HOLD_TIME;
        }
    } else {
        world.actors_mut().get_mut(actor).timer = RELEASE_TIME;
    }
}

/// Binds a flag to the switch (`chswitch_entrypoint_7`): the switch starts down if the flag is
/// set and up if it is not, and any transformation may press it. Whether the flag is set.
#[doc(alias = "chswitch_entrypoint_7")]
pub fn bind_flag<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    flag: GameFlag,
) -> bool {
    let is_set = world.progress_flag(flag);
    {
        let switch = part::<W, S>(world, actor);
        switch.flag = flag;
        switch.set_pressers(ANY_PRESSER);
        switch.deactivates_when_pressed = false;
    }
    {
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw = if is_set { 0.0 } else { HOLD_TIME };
        this.target_pitch = 0.0;
    }
    world.play_animation(actor, if is_set { DOWN } else { UP });
    world.align_to_floor(actor);
    is_set
}

/// Names the transformations that may press the switch (`chswitch_entrypoint_8`).
#[doc(alias = "chswitch_entrypoint_8")]
pub fn set_pressers<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    pressers: TransformationMask,
) {
    part::<W, S>(world, actor).set_pressers(pressers);
}

/// Makes the switch deactivate once pressed (`chswitch_entrypoint_9`): it stays down.
#[doc(alias = "chswitch_entrypoint_9")]
pub fn deactivate_when_pressed<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
) {
    part::<W, S>(world, actor).deactivates_when_pressed = true;
}

/// The switch's message hook (`chswitch_entrypoint_10`); the reply is 1 for the messages the
/// library answers and 0 for the others.
#[doc(alias = "chswitch_entrypoint_10")]
pub fn on_message<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::RESOURCES_ACQUIRED => on_resources_acquired::<W, S>(world, actor),
        Message::PLAYER_NOTICE => {
            let player = PlayerSlot(argument);
            let transformation = world.transformation_of(player);
            set_presser_transformation(world, actor, transformation);
            world.actors_mut().get_mut(actor).timer = RELEASE_TIME;
            world.play_sound_list(RELEASE_SOUND);
            world.actors_mut().get_mut(actor).target_yaw = HOLD_TIME;
            world.play_animation(actor, PRESSING);
            world.actors_mut().get_mut(actor).set_active(true);
            world.set_input_frozen_of(player, true);
            1
        }
        Message::STOOD_ON_TALK => {
            on_stood_on::<W, S>(world, actor, PlayerSlot(argument));
            1
        }
        Message::ACTIVATED => {
            on_activated::<W, S>(world, actor);
            1
        }
        _ => 0,
    }
}

/// A player stands on the switch (the message `STOOD_ON_TALK`, sent every frame): the switch
/// notes whether players are accepted and who stands on it; the main player, if nobody else
/// stands on the switch, is walked onto it.
fn on_stood_on<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    player: PlayerSlot,
) {
    let on_hidden_floor = world.floor_flags_of(player) & HIDDEN_FLOOR != 0;
    let accepts = world.progress_flag(GameFlag::SWITCHES_ACCEPT_PLAYERS);
    set_stood_on(world, actor, accepts);
    let transformation = world.transformation_of(player);
    set_presser_transformation(world, actor, transformation);
    if on_hidden_floor || kind_state(world, actor) != UP {
        return;
    }
    let pressers = part::<W, S>(world, actor).pressers();
    if !world.has_transformation_in(player, pressers)
        || !world.progress_flag(GameFlag::SWITCHES_ACCEPT_PLAYERS)
        || world.main_player() != player
    {
        return;
    }
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    let mut another_on_it = false;
    for slot in (0..PLAYER_SLOTS).map(PlayerSlot) {
        if world.is_present(slot)
            && slot != player
            && world.is_stable(slot)
            && world.standing_on(slot) == marker
        {
            another_on_it = true;
            break;
        }
    }
    if !another_on_it {
        world.call_to_actor(player, marker, &position);
    }
}

/// The switch is activated (the message `ACTIVATED`, `func_80800694`): a switch whose flag is set
/// goes down, and the player nearest to it is its presser.
#[doc(alias = "func_80800694_chswitch")]
pub fn on_activated<W: SwitchWorld, S: Embeds<Switch> + Default>(world: &mut W, actor: ActorIndex) {
    let (flag, deactivates) = {
        let switch = part::<W, S>(world, actor);
        (switch.flag, switch.deactivates_when_pressed)
    };
    if !world.progress_flag(flag) {
        return;
    }
    let position = world.actors().get(actor).position;
    let (player, _) = world.nearest_player(&position);
    world.actors_mut().get_mut(actor).set_active(!deactivates);
    if !is_stood_on(world, actor) {
        world.play_animation(actor, DOWN);
        if !deactivates && !player.is_none() {
            set_pressed(world, actor, true);
            let transformation = world.transformation_of(player);
            set_presser_transformation(world, actor, transformation);
            set_stood_on(world, actor, true);
        }
    } else {
        let transformation = world.transformation_of(player);
        set_presser_transformation(world, actor, transformation);
    }
}

/// The resources are acquired (the message `RESOURCES_ACQUIRED`, `func_8080093C`): if a player is
/// asking the collision, the first update runs now, and a switch whose flag is set is down from
/// the start. The reply is 1.
#[doc(alias = "func_8080093C_chswitch")]
pub fn on_resources_acquired<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
) -> i32 {
    if world.querier().mode == 1 {
        world.run_first_update(actor);
        let flag = part::<W, S>(world, actor).flag;
        if !world.actors().get(actor).lifecycle.pending_delete() && world.progress_flag(flag) {
            world.play_animation(actor, DOWN);
            world.pose_vertices_now(actor);
            set_pressed(world, actor, true);
            set_stood_on(world, actor, true);
        }
    }
    1
}

/// The seconds a toggled switch is blocked after a toggle.
const TOGGLE_BLOCK_TIME: f32 = 2.0;

/// The hold time a pounded switch is bound with.
const POUNDED_HOLD_TIME: f32 = 0.75;

/// The animation time at which a timed switch has gone down.
const TIMED_DOWN_TIME: f32 = 0.5;

/// The table of the toggled switches (`chswitch_entrypoint_0`, `D_80800DB0_chswitch`): a touch
/// that is an attack and a shot toggle the switch, a hit goes to the standard hook.
#[doc(alias = "chswitch_entrypoint_0")]
#[doc(alias = "D_80800DB0_chswitch")]
pub fn toggle_handlers<W: SwitchWorld>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [Some(toggle_on_attack::<W>), None, Some(toggle_on_shot::<W>)],
        hit: Some(apply_hit::<W>),
        accepts_hit: None,
    }
}

/// The table of the pounded switches (`chswitch_entrypoint_1`, `D_80800DC4_chswitch`): a touch
/// presses the switch. No kind of the game names it.
#[doc(alias = "chswitch_entrypoint_1")]
#[doc(alias = "D_80800DC4_chswitch")]
pub fn pound_handlers<W: SwitchWorld, S: Embeds<Switch> + Default>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [Some(pound_on_contact::<W, S>), None, None],
        ..MarkerHandlers::default()
    }
}

/// The table of the switches that a beak buster presses (`chswitch_entrypoint_2`,
/// `D_80800DD8_chswitch`).
#[doc(alias = "chswitch_entrypoint_2")]
#[doc(alias = "D_80800DD8_chswitch")]
pub fn press_handlers<W: SwitchWorld, S: Embeds<Switch> + Default>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [Some(press_on_contact::<W, S>), None, None],
        ..MarkerHandlers::default()
    }
}

/// The hit slot of the toggle table: the combat's standard hit (`func_80108F08`), through the
/// service.
fn apply_hit<W: SwitchWorld>(
    world: &mut W,
    victim: MarkerId,
    attacker: Option<MarkerId>,
    hit: HitMatch,
) {
    world.apply_hit(victim, attacker, hit);
}

/// Toggles a toggled switch: the pressed latch flips, the switch is blocked for a moment and
/// active.
fn toggle<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    let pressed = is_pressed(world, actor);
    set_pressed(world, actor, !pressed);
    let this = world.actors_mut().get_mut(actor);
    this.timer = TOGGLE_BLOCK_TIME;
    this.set_active(true);
}

/// The touch of a toggled switch (`func_80800024_chswitch`): a beak barge toggles it unless
/// it is blocked. The reply is 0 (the original's `void`).
#[doc(alias = "func_80800024_chswitch")]
fn toggle_on_attack<W: SwitchWorld>(world: &mut W, own: MarkerId, _other: Option<MarkerId>) -> i32 {
    let actor = world.actor_of_marker(own);
    if world.actors().get(actor).timer > 0.0 {
        return 0;
    }
    if world.main_player_attack_on(Some(own)) == AttackKind::BEAK_BARGE {
        toggle(world, actor);
    }
    0
}

/// The shot of a toggled switch (`func_808000B8_chswitch`): toggles it unless it is blocked.
#[doc(alias = "func_808000B8_chswitch")]
fn toggle_on_shot<W: SwitchWorld>(world: &mut W, own: MarkerId, _other: Option<MarkerId>) -> i32 {
    let actor = world.actor_of_marker(own);
    if world.actors().get(actor).timer <= 0.0 {
        toggle(world, actor);
    }
    0
}

/// A player starts to press a switch that is up: the sound, the pressing animation, the player
/// is the presser and held.
fn start_pressing<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    presser: PlayerSlot,
) {
    world.play_sound_list(RELEASE_SOUND);
    world.play_animation(actor, PRESSING);
    part::<W, S>(world, actor).presser = presser;
    world.set_input_frozen_of(presser, true);
}

/// The player a marker stands for.
///
/// # Panics
///
/// Without a marker (the original reads through NULL).
fn player_of<W: ActorWorld>(world: &W, marker: Option<MarkerId>) -> PlayerSlot {
    let marker = marker.expect("a switch is touched by a marker (the original reads through NULL)");
    world.markers().get(marker).player()
}

/// The touch of a switch that a beak buster presses (`func_8080012C_chswitch`): if it is up, the
/// toucher presses it and is held. The reply is 0.
#[doc(alias = "func_8080012C_chswitch")]
fn press_on_contact<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    own: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    let actor = world.actor_of_marker(own);
    if world.main_player_attack_on(Some(own)) == AttackKind::BEAK_BUSTER
        && kind_state(world, actor) == UP
    {
        let presser = player_of(world, other);
        start_pressing::<W, S>(world, actor, presser);
    }
    0
}

/// The touch of a pounded switch (`func_808002B4_chswitch`): a touch attack presses it; it is
/// not hit again and stays active. The reply is 0.
#[doc(alias = "func_808002B4_chswitch")]
fn pound_on_contact<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    own: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    let actor = world.actor_of_marker(own);
    if world.main_player_touch_attack() == AttackKind::BEAK_BUSTER {
        press_pounded::<W, S>(world, actor, player_of(world, other));
    }
    0
}

/// A pounded switch is pressed by a player: as [`start_pressing`], and the switch can not be
/// touched again and is active.
fn press_pounded<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    presser: PlayerSlot,
) {
    world.play_sound_list(RELEASE_SOUND);
    world.play_animation(actor, PRESSING);
    set_collidable(world, actor, false);
    world.actors_mut().get_mut(actor).set_active(true);
    part::<W, S>(world, actor).presser = presser;
    world.set_input_frozen_of(presser, true);
}

/// Binds a flag to a pounded switch (`chswitch_entrypoint_3`): inactive, with its hold time; the
/// switch is put on the floor. Whether the flag is set; the animation is the member's.
#[doc(alias = "chswitch_entrypoint_3")]
pub fn bind_pounded<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    flag: GameFlag,
) -> bool {
    let is_set = world.progress_flag(flag);
    part::<W, S>(world, actor).flag = flag;
    let this = world.actors_mut().get_mut(actor);
    this.set_active(false);
    this.target_yaw = POUNDED_HOLD_TIME;
    world.align_to_floor(actor);
    is_set
}

/// The update of a pounded switch (`chswitch_entrypoint_4`): once the pressing animation is over
/// and the hold time is, the presser is freed, the flag set and the switch says it is down.
#[doc(alias = "chswitch_entrypoint_4")]
pub fn update_pounded<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
) {
    if kind_state(world, actor) != PRESSING || !world.is_stopped(actor) || is_pressed(world, actor)
    {
        return;
    }
    let mut hold = world.actors().get(actor).target_yaw;
    let held = world.step_timer(&mut hold);
    world.actors_mut().get_mut(actor).target_yaw = hold;
    if !held {
        return;
    }
    set_pressed(world, actor, true);
    world.play_animation(actor, DOWN);
    world.actors_mut().get_mut(actor).set_active(false);
    let (presser, flag) = {
        let switch = part::<W, S>(world, actor);
        (switch.presser, switch.flag)
    };
    world.set_input_frozen_of(presser, false);
    world.set_progress_flag(flag);
    send_message(world, actor, messages::SWITCH_PRESSED, 0);
}

/// The message hook of a pounded switch (`chswitch_entrypoint_5`); the reply is 1 for the
/// messages it answers, 0 for the others. A player standing on it presses it when it is up; the
/// activation puts it down, or up, by its flag.
#[doc(alias = "chswitch_entrypoint_5")]
pub fn on_message_pounded<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::RESOURCES_ACQUIRED => on_resources_acquired::<W, S>(world, actor),
        Message::STOOD_ON_TALK => {
            if kind_state(world, actor) != UP {
                return 0;
            }
            press_pounded::<W, S>(world, actor, PlayerSlot(argument));
            1
        }
        Message::ACTIVATED => {
            let flag = part::<W, S>(world, actor).flag;
            if world.progress_flag(flag) {
                world.play_animation(actor, DOWN);
                set_pressed(world, actor, true);
                set_collidable(world, actor, false);
            } else {
                world.play_animation(actor, UP);
            }
            1
        }
        _ => 0,
    }
}

/// The update of the switch that its flag releases (`chswitch_entrypoint_11`): the animations
/// run on their own; the switch says it is down (7) when it has gone down, and when the reset
/// flag is set it rises, clears the flag and says it is up (8).
///
/// # Panics
///
/// When the switch is down and has no reset flag (word 5 is -1): the original asks for flag -1,
/// which lies outside the flags.
#[doc(alias = "chswitch_entrypoint_11")]
pub fn update_released_by_flag<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
) {
    match kind_state(world, actor) {
        PRESSING if world.is_stopped(actor) => {
            let (presser, flag) = {
                let switch = part::<W, S>(world, actor);
                (switch.presser, switch.flag)
            };
            world.set_progress_flag(flag);
            world.play_animation(actor, DOWN);
            world.set_input_frozen_of(presser, false);
            send_message(world, actor, messages::SWITCH_PRESSED, 0);
        }
        DOWN => {
            let reset = part::<W, S>(world, actor).reset_flag().expect(
                "a released switch has a reset flag (the original reads outside the flags for -1)",
            );
            if world.progress_flag(reset) {
                world.clear_progress_flag(reset);
                world.play_sound_list(RELEASE_SOUND);
                world.play_animation(actor, RISING);
            }
        }
        RISING if world.is_stopped(actor) => {
            let flag = part::<W, S>(world, actor).flag;
            world.clear_progress_flag(flag);
            world.play_animation(actor, UP);
            send_message(world, actor, messages::SWITCH_RELEASED, 0);
        }
        _ => {}
    }
}

/// Binds a flag and a reset flag to a switch (`chswitch_entrypoint_12`): the switch starts down
/// if the flag is set and up if not; the reset flag is cleared. No kind of the game calls it.
#[doc(alias = "chswitch_entrypoint_12")]
pub fn bind_flag_with_reset<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    flag: GameFlag,
    reset_flag: Option<GameFlag>,
) {
    let is_set = world.progress_flag(flag);
    {
        let switch = part::<W, S>(world, actor);
        switch.set_reset_flag(reset_flag);
        switch.flag = flag;
    }
    if let Some(reset) = reset_flag {
        world.clear_progress_flag(reset);
    }
    world.play_animation(actor, if is_set { DOWN } else { UP });
    world.align_to_floor(actor);
}

/// The update of a timed switch (`chswitch_entrypoint_13`): its pressed latch (an attack toggled
/// it) takes it down and up; it stays active for the blocked time. The switch says 7 or 8 when
/// the animation of the way down or up is over.
#[doc(alias = "chswitch_entrypoint_13")]
pub fn update_timed<W: SwitchWorld, S: Embeds<Switch> + Default>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    match kind_state(world, actor) {
        UP => {
            if is_pressed(world, actor) {
                world.play_sound_list(RELEASE_SOUND);
                world.play_animation(actor, PRESSING);
            }
            run_down_timer(world, actor, delta);
        }
        PRESSING => {
            if world.has_passed(actor, TIMED_DOWN_TIME) {
                world.play_animation(actor, DOWN);
                world.set_animation_timer(actor, TIMED_DOWN_TIME);
                let main = world.main_player();
                if !world.is_busy(main) {
                    let flag = part::<W, S>(world, actor).flag;
                    world.set_progress_flag(flag);
                    send_message(world, actor, messages::SWITCH_PRESSED, 0);
                }
            }
        }
        DOWN => {
            if !is_pressed(world, actor) {
                world.play_sound_list(RELEASE_SOUND);
                world.play_animation(actor, RISING);
            }
            run_down_timer(world, actor, delta);
        }
        RISING if world.is_stopped(actor) => {
            let flag = part::<W, S>(world, actor).flag;
            world.clear_progress_flag(flag);
            world.play_animation(actor, UP);
            send_message(world, actor, messages::SWITCH_RELEASED, 0);
        }
        _ => {}
    }
}

/// The blocked time of a timed switch runs down; at its end the switch is inactive.
fn run_down_timer<W: SwitchWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let this = world.actors_mut().get_mut(actor);
    if this.timer <= 0.0 {
        this.set_active(false);
    } else {
        this.timer -= delta;
    }
}

/// Binds a flag to a timed switch (`chswitch_entrypoint_14`): down (pressed) if the flag is set,
/// up if not, and inactive. Whether the flag is set.
#[doc(alias = "chswitch_entrypoint_14")]
pub fn bind_timed<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    flag: GameFlag,
) -> bool {
    let is_set = world.progress_flag(flag);
    part::<W, S>(world, actor).flag = flag;
    if is_set {
        world.play_animation(actor, DOWN);
        world.set_animation_timer(actor, TIMED_DOWN_TIME);
    } else {
        world.play_animation(actor, UP);
    }
    set_pressed(world, actor, is_set);
    world.actors_mut().get_mut(actor).set_active(false);
    is_set
}

/// A camera shot that starts when a switch is pressed: the node and the pod's flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeShot {
    /// The camera node.
    pub node: i32,
    /// The pod's flags.
    pub flags: PodFlags,
}

/// How a member that links its switch to another actor is built (5-0 N-3): the numbers of what
/// the switch binds and what it sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkedSwitch {
    /// The flag the switch sets.
    pub flag: GameFlag,
    /// The transformations that may press it; `None` leaves all.
    pub pressers: Option<TransformationMask>,
    /// Whether the switch deactivates once pressed.
    pub deactivates_when_pressed: bool,
    /// The actor id the switch's messages go to.
    pub target: ActorId,
    /// What the target is told when the switch goes down.
    pub on_pressed: Message,
    /// What the target is told when the switch comes up, if it is told.
    pub on_released: Option<Message>,
    /// The camera shot that starts when the switch goes down.
    pub shot: Option<NodeShot>,
    /// Whether the library's message hook answers the press (a member whose press arm
    /// replies 1 without it sets this to false).
    pub library_on_press: bool,
}

/// A linked member's first update: binds the flag, names the pressers if there are any and makes
/// the switch deactivate if it does, in the members' order.
pub fn bind_linked<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    link: &LinkedSwitch,
) {
    bind_flag::<W, S>(world, actor, link.flag);
    if let Some(pressers) = link.pressers {
        set_pressers::<W, S>(world, actor, pressers);
    }
    if link.deactivates_when_pressed {
        deactivate_when_pressed::<W, S>(world, actor);
    }
}

/// A linked member's message hook: tells the target what the link says when the switch goes down
/// or comes up, starts the shot after the press, and gives the library's reply (a member whose
/// press arm does not use the library replies 1 to the press).
pub fn on_message_linked<W: SwitchWorld, S: Embeds<Switch> + Default>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
    link: &LinkedSwitch,
) -> i32 {
    if message == messages::SWITCH_PRESSED {
        world.send_to_actor_id(link.target, link.on_pressed, 0);
        if let Some(shot) = link.shot {
            let marker = world.actors().get(actor).marker;
            world.enter_pod_with_node_camera(marker, None, shot.node, shot.flags);
        }
        if !link.library_on_press {
            return 1;
        }
    } else if message == messages::SWITCH_RELEASED
        && let Some(released) = link.on_released
    {
        world.send_to_actor_id(link.target, released, 0);
    }
    on_message::<W, S>(world, actor, message, argument)
}

#[cfg(test)]
mod tests;
