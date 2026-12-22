//! The two shock pad switches (TUs `ch/castleshockpadswit.c` and `ch/witchy/shockpadswitch.c`,
//! overlays `chcastleshockpadswitch` and `chwitchyshockpadswitch`, 3 functions each): the same
//! code with another flag and another camera shot. The switch finds its marker in the map, and
//! when it is pressed it shows the camera's shot and, after the loop, spawns the shock-jump pad
//! (actor 0x210) there, with the appear effect when the pad is new.
//!
//! The decomp's comment guesses the objects (a Crazy Castle and a Witchyworld switch); the kinds
//! are named by their maps. The pair is one body over [`ShockPadSwitchParams`] (5-0 N-4).
//!
//! | Original | Rust |
//! |---|---|
//! | `chcastleshockpadswitch_entrypoint_0` | [`castle_info`] |
//! | `chwitchyshockpadswitch_entrypoint_0` | [`witchyworld_info`] |
//! | `func_8080000C_chcastleshockpadswitch`, `func_8080000C_chwitchyshockpadswitch` | [`first_update_castle`], [`first_update_witchyworld`] over [`bind`] |
//! | `func_80800094_chcastleshockpadswitch`, `func_80800094_chwitchyshockpadswitch` | [`on_message_castle`], [`on_message_witchyworld`] over [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] One body for both kinds.** The two TUs' functions are the same but for the flag and
//!   the shot's node; each alias sits on the thin hook of its kind, and the body carries the
//!   parameters.
//! - **\[O\] The spawn.** The new pad is read through when it was spawned (the appear effect);
//!   the port panics with a message of its own where the spawn failed, as the original would
//!   read through a null pointer.
//! - **\[O\] The yaw's conversion** to a whole number is the console's truncation; a yaw that
//!   does not fit stops the game, so the port panics (`truncate_to_i32`).
//! - **The standard slots.** The descriptors' other slots hold the framework's functions and the
//!   switch library's update; the kinds set only their own hooks.

use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, Switch, SwitchServices, SwitchWorld, bind_flag, deactivate_when_pressed, messages,
};
use crate::kind::{ActorInfo, Embeds, KindEntry, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::progress::GameFlag;

/// The overlays' places in the overlay table and where the descriptors lie in them
/// (`D_80800170_chcastleshockpadswitch`, `D_80800170_chwitchyshockpadswitch`).
const CASTLE_OVERLAY: u16 = 364;
const WITCHYWORLD_OVERLAY: u16 = 369;
const DESCRIPTOR: u32 = 0x8080_0170;

/// The actor ids the kinds are registered under.
pub const CASTLE_SHOCK_PAD_SWITCH: ActorId = ActorId(0x470);
pub const WITCHYWORLD_SHOCK_PAD_SWITCH: ActorId = ActorId(0x4E7);

/// The shock-jump pad the switch spawns, and the marker it finds its place by: the actor id of
/// the marker's props and their selector.
const SHOCK_JUMP_PAD: ActorId = ActorId(0x210);
const MARKER_ID: i32 = 0x4E8;
const MARKER_SELECTOR: i32 = 50;

/// The shot's flags: the pod's.
const SHOT_FLAGS: PodFlags = PodFlags(0x10);

/// The appear effect of a new pad: the flags, the kind and the scale.
const APPEAR_FLAGS: AppearFlags = AppearFlags(0x22);
const APPEAR_KIND: AppearKind = AppearKind(1);
const APPEAR_SIZE: f32 = 1.0;

/// What differs between the two switches (5-0 N-4): the flag that says the pad was shown and the
/// node of the camera's shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShockPadSwitchParams {
    /// The flag the switch binds.
    pub flag: GameFlag,
    /// The camera node of the shot.
    pub shot: i32,
}

impl ShockPadSwitchParams {
    /// The switch of Crazy Castle.
    pub const CASTLE: ShockPadSwitchParams = ShockPadSwitchParams {
        flag: GameFlag(0xA2),
        shot: 6,
    };

    /// The switch of Witchyworld.
    pub const WITCHYWORLD: ShockPadSwitchParams = ShockPadSwitchParams {
        flag: GameFlag(0x365),
        shot: 0x8B,
    };
}

/// The local block of the switches: where the pad is and which way it faces (words 0 to 3), and
/// the switch library's words (4 to 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShockPadSwitch {
    /// Words 0 to 2: where the marker is, and so where the pad appears.
    pub pad_position: Vec3,
    /// Word 3: the marker's yaw.
    pub pad_yaw: f32,
    /// Words 4 to 7.
    pub switch: Switch,
}

impl KindState for ShockPadSwitch {}

impl Embeds<Switch> for ShockPadSwitch {
    fn part(&self) -> &Switch {
        &self.switch
    }

    fn part_mut(&mut self) -> &mut Switch {
        &mut self.switch
    }
}

/// What the switches ask of the game outside the content, one method per original callee that is
/// not reached directly (rule 19a: decided by the bound of the port item).
pub trait ShockPadSwitchServices: SwitchServices {
    /// `_subaddiemarker_entrypoint_1`: the node props of an id with a selector, among the first
    /// 40 of the id (`kit::marker::props_of_id_and_selector`; bound `ActorWorld +
    /// SpatialWorld`).
    fn props_of_id_and_selector(&mut self, id: i32, selector: i32) -> Vec<FoundProp>;

    /// `func_80108B04`: queues the delivery of a message to an actor after the actor loop
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// `_chappearfx_entrypoint_1`: starts an appear effect at a target
    /// (`appear_fx::appear_effect`; bound `AppearBounds`).
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    );
}

/// What the kinds' functions need of the world: the services (the switch library's included).
pub trait ShockPadSwitchWorld: ShockPadSwitchServices + SwitchWorld {}

impl<W: ShockPadSwitchServices + SwitchWorld> ShockPadSwitchWorld for W {}

/// The kinds of the module with the actor id each is registered under.
pub fn shock_pad_switch_kinds<W: ShockPadSwitchWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            CASTLE_SHOCK_PAD_SWITCH,
            KindEntry {
                data: kind_data(CASTLE_OVERLAY, DESCRIPTOR),
                info: castle_info::<W>,
            },
        ),
        (
            WITCHYWORLD_SHOCK_PAD_SWITCH,
            KindEntry {
                data: kind_data(WITCHYWORLD_OVERLAY, DESCRIPTOR),
                info: witchyworld_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the castle's switch (`chcastleshockpadswitch_entrypoint_0`).
#[doc(alias = "chcastleshockpadswitch_entrypoint_0")]
pub fn castle_info<W: ShockPadSwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, ShockPadSwitch>),
        first_update: Some(first_update_castle::<W>),
        on_message: Some(on_message_castle::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of Witchyworld's switch (`chwitchyshockpadswitch_entrypoint_0`).
#[doc(alias = "chwitchyshockpadswitch_entrypoint_0")]
pub fn witchyworld_info<W: ShockPadSwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, ShockPadSwitch>),
        first_update: Some(first_update_witchyworld::<W>),
        on_message: Some(on_message_witchyworld::<W>),
        ..ActorInfo::default()
    }
}

/// The castle switch's first update (`func_8080000C_chcastleshockpadswitch`).
#[doc(alias = "func_8080000C_chcastleshockpadswitch")]
pub fn first_update_castle<W: ShockPadSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind(world, actor, &ShockPadSwitchParams::CASTLE);
}

/// Witchyworld's switch's first update (`func_8080000C_chwitchyshockpadswitch`).
#[doc(alias = "func_8080000C_chwitchyshockpadswitch")]
pub fn first_update_witchyworld<W: ShockPadSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind(world, actor, &ShockPadSwitchParams::WITCHYWORLD);
}

/// The castle switch's message hook (`func_80800094_chcastleshockpadswitch`).
#[doc(alias = "func_80800094_chcastleshockpadswitch")]
pub fn on_message_castle<W: ShockPadSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message(
        world,
        actor,
        message,
        argument,
        &ShockPadSwitchParams::CASTLE,
    )
}

/// Witchyworld's switch's message hook (`func_80800094_chwitchyshockpadswitch`).
#[doc(alias = "func_80800094_chwitchyshockpadswitch")]
pub fn on_message_witchyworld<W: ShockPadSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message(
        world,
        actor,
        message,
        argument,
        &ShockPadSwitchParams::WITCHYWORLD,
    )
}

/// The first update of both switches: the switch takes the place and the yaw of the first marker
/// of the map (a switch without one deletes itself), binds its flag, defers its first message
/// when the flag says the switch is down already, and deactivates once pressed.
pub fn bind<W: ShockPadSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    params: &ShockPadSwitchParams,
) {
    let found = world.props_of_id_and_selector(MARKER_ID, MARKER_SELECTOR);
    let Some(marker) = found.first() else {
        world.framework_mut().mark_for_deletion(actor);
        return;
    };
    {
        let this = local_mut::<W, ShockPadSwitch>(world, actor);
        this.pad_position = marker.position;
        this.pad_yaw = marker.yaw;
    }
    if bind_flag::<W, ShockPadSwitch>(world, actor, params.flag) {
        world.defer_message(actor, 0);
    }
    deactivate_when_pressed::<W, ShockPadSwitch>(world, actor);
}

/// The message hook of both switches: the press defers the switch's loop message with an argument
/// of 1 and starts the camera's shot; after the loop the shock-jump pad is spawned at the marker
/// (with the appear effect when the argument is not 0); the other messages are the library's.
pub fn on_message<W: ShockPadSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
    params: &ShockPadSwitchParams,
) -> i32 {
    match message {
        messages::SWITCH_PRESSED => {
            world.defer_message(actor, 1);
            let marker = world.actors().get(actor).marker;
            world.enter_pod_with_node_camera(marker, None, params.shot, SHOT_FLAGS);
            1
        }
        Message::AFTER_LOOP => {
            let (position, yaw) = {
                let this = local::<W, ShockPadSwitch>(world, actor);
                (this.pad_position, this.pad_yaw)
            };
            let pad = spawn_at_point(world, SHOCK_JUMP_PAD, &position, truncate_to_i32(yaw))
                .expect("the shock-jump pad can be spawned");
            if argument != 0 {
                world.actors_mut().get_mut(pad).start_fade_in();
                world.appear_effect(pad, APPEAR_FLAGS, APPEAR_KIND, APPEAR_SIZE);
            }
            1
        }
        _ => switch::on_message::<W, ShockPadSwitch>(world, actor, message, argument),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interactables::wall_crusher::test_world::{Call, TestWorld};
    use bt_core::math::vec3::IntVec3;
    use bt_game_core::actors::framework::flags::FadeState;
    use bt_game_core::actors::framework::world::ActorWorld;

    /// After the loop the shock-jump pad is made at the marker's place (the oracle's world cannot
    /// spawn, rule 20): with the fade-in and the appear effect when the argument is not 0, and
    /// the reply is 1.
    #[test]
    fn the_shock_jump_pad_appears_after_the_loop() {
        for (argument, appears) in [(0, false), (1, true), (2, true)] {
            let mut world = TestWorld::new();
            let switch = world.add_actor(CASTLE_SHOCK_PAD_SWITCH, Vec3::default());
            {
                let state = local_mut::<TestWorld, ShockPadSwitch>(&mut world, switch);
                state.pad_position = Vec3::new(5.0, 6.0, 7.0);
                state.pad_yaw = 90.0;
            }
            let reply = on_message_castle(&mut world, switch, Message::AFTER_LOOP, argument);
            let pad = ActorIndex(1);
            let mut expected = vec![
                Call::KindOf(ActorId(0x210)),
                Call::Spawned(ActorId(0x210), IntVec3 { x: 5, y: 6, z: 7 }),
            ];
            if appears {
                expected.push(Call::AppearEffect(
                    pad,
                    AppearFlags(0x22),
                    AppearKind(1),
                    1.0,
                ));
            }
            assert_eq!(world.take_calls(), expected);
            assert_eq!(reply, 1);
            let faded = world.actors().get(pad).presentation.fade_state() == FadeState::In;
            assert_eq!(faded, appears);
        }
    }
}
