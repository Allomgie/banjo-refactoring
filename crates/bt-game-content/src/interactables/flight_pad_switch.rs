//! The flight pad's switch and the pad of Grunty Industries (TU `ch/factory/flypad.c`, overlay
//! `chfactoryflypad`, 7 functions): a floor switch plays a cutscene, and the flight pad stays
//! hidden until the switch was used or the cutscene runs.
//!
//! - The **switch** (actor 0x42E) is the library's flag switch on the flag 0x16B; its press starts
//!   the cutscene 0x42 of map 0x100 and is answered without the library.
//! - The **pad** (actor 0x42F) is a placeholder: when it is activated it decides, from the
//!   cutscene and the flag, whether it stays (and defers its loop message), or is deleted. After
//!   the loop it is replaced by the real pad (actor 0x234), with the appear effect while the
//!   cutscene runs.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactoryflypad_entrypoint_0` | [`switch_info`] |
//! | `func_80800018_chfactoryflypad` | [`switch_first_update`] |
//! | `func_80800044_chfactoryflypad` | [`switch_on_message`] |
//! | `chfactoryflypad_entrypoint_1` | [`pad_info`] |
//! | `func_80800080_chfactoryflypad` | [`pad_first_update`] |
//! | `func_80800088_chfactoryflypad` | [`pad_activated`] |
//! | `func_80800130_chfactoryflypad` | [`pad_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The switch's library call.** The message hook is declared with two parameters and
//!   calls the library with a third: the register as received, which is the message's argument.
//! - **\[D\] The pad's first update is empty** (`func_80800080`): the slot holds a function that
//!   does nothing; [`pad_first_update`] is that function.
//! - **\[O\] The nearest pad.** The camera's shot of the map-loaded message looks at the nearest
//!   other pad (actor 0x42F); the original reads its marker without a test, and the port panics
//!   with a message of its own where there is none. The spawn of the real pad is read the same
//!   way.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions (the
//!   switch's also the library's update); the kinds set only their own hooks.

use crate::interactables::kind_data;
use crate::interactables::switch::messages::SWITCH_PRESSED;
use crate::interactables::switch::{
    self, Switch, SwitchServices, SwitchWorld, bind_flag, deactivate_when_pressed,
};
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::find::nearest_to_actor;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

/// The overlay `chfactoryflypad`'s place in the overlay table.
const OVERLAY: u16 = 328;

/// The actor ids the kinds are registered under and where their descriptors lie
/// (`D_80800250_chfactoryflypad`, `D_80800298_chfactoryflypad`).
pub const FLIGHT_PAD_SWITCH: ActorId = ActorId(0x42E);
pub const FLIGHT_PAD: ActorId = ActorId(0x42F);
const SWITCH_DESCRIPTOR: u32 = 0x8080_0250;
const PAD_DESCRIPTOR: u32 = 0x8080_0298;

/// The real flight pad the placeholder is replaced by.
const REAL_PAD: ActorId = ActorId(0x234);

/// The flag of the switch.
const SWITCH_FLAG: GameFlag = GameFlag(0x16B);

/// The cutscene the press starts and the map it belongs to.
const CUTSCENE_MAP: MapId = MapId(0x100);
const CUTSCENE: i32 = 0x42;

/// The placement value of the pads that look at the next pad in the map-loaded message.
const SHOT_VARIANT: u32 = 0x32;
/// The camera's shot of the map-loaded message: the node and the pod's flags.
const SHOT_NODE: i32 = 5;
const SHOT_FLAGS: PodFlags = PodFlags(0x900);

/// The appear effect of the new pad: the flags, the kind and the scale.
const APPEAR_FLAGS: AppearFlags = AppearFlags(0x22);
const APPEAR_KIND: AppearKind = AppearKind(2);
const APPEAR_SIZE: f32 = 1.0;

/// The messages of the module.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// 0x0C: the receiver defers its loop message and replies 3. The number carries other
    /// meanings elsewhere, so it is a constant of its receiver.
    pub const DEFER_QUERY: Message = Message(0x0C);
}

/// What the flight pad's switch and pad ask of the game outside the content, one method per
/// original callee that is not reached directly (rule 19a: decided by the bound of the port
/// item).
pub trait FlightPadServices: SwitchServices {
    /// `_glcutDll_entrypoint_6`: starts a cutscene (`cutscene::director::start_cutscene`; bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);

    /// `_glcutDll_entrypoint_19`: whether the cutscene of an id runs
    /// (`cutscene::director::cutscene_runs`; bound `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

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
pub trait FlightPadWorld: FlightPadServices + SwitchWorld {}

impl<W: FlightPadServices + SwitchWorld> FlightPadWorld for W {}

/// The kinds of the module with the actor id each is registered under.
pub fn flight_pad_kinds<W: FlightPadWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            FLIGHT_PAD_SWITCH,
            KindEntry {
                data: kind_data(OVERLAY, SWITCH_DESCRIPTOR),
                info: switch_info::<W>,
            },
        ),
        (
            FLIGHT_PAD,
            KindEntry {
                data: kind_data(OVERLAY, PAD_DESCRIPTOR),
                info: pad_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the switch (`chfactoryflypad_entrypoint_0`).
#[doc(alias = "chfactoryflypad_entrypoint_0")]
pub fn switch_info<W: FlightPadWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the pad (`chfactoryflypad_entrypoint_1`).
#[doc(alias = "chfactoryflypad_entrypoint_1")]
pub fn pad_info<W: FlightPadWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(pad_first_update::<W>),
        on_message: Some(pad_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The switch's first update (`func_80800018_chfactoryflypad`): binds the flag and makes the
/// switch deactivate once pressed.
#[doc(alias = "func_80800018_chfactoryflypad")]
pub fn switch_first_update<W: FlightPadWorld>(world: &mut W, actor: ActorIndex) {
    bind_flag::<W, Switch>(world, actor, SWITCH_FLAG);
    deactivate_when_pressed::<W, Switch>(world, actor);
}

/// The switch's message hook (`func_80800044_chfactoryflypad`): the press starts the cutscene and
/// is answered; the other messages are the library's.
#[doc(alias = "func_80800044_chfactoryflypad")]
pub fn switch_on_message<W: FlightPadWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == SWITCH_PRESSED {
        world.start_cutscene(CUTSCENE_MAP, CUTSCENE);
        return 1;
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

/// The pad's first update (`func_80800080_chfactoryflypad`): the slot's function, which does
/// nothing.
#[doc(alias = "func_80800080_chfactoryflypad")]
pub fn pad_first_update<W: FlightPadWorld>(_world: &mut W, _actor: ActorIndex) {}

/// Whether the pad is of the placement value that looks at the next pad.
fn is_shot_variant<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.placement_value() == SHOT_VARIANT
}

/// The pad's activation (`func_80800088_chfactoryflypad`): the pad stays and defers its loop
/// message while the cutscene runs for the pad of the shot's variant, or after the switch was
/// used and the cutscene is over; a pad that has no reason to stay is deleted.
#[doc(alias = "func_80800088_chfactoryflypad")]
pub fn pad_activated<W: FlightPadWorld>(world: &mut W, actor: ActorIndex) {
    let mut stays = false;
    if is_shot_variant(world, actor) && world.cutscene_runs(CUTSCENE) {
        world.defer_message(actor, 0);
        stays = true;
    }
    if !world.cutscene_runs(CUTSCENE) && world.progress_flag(SWITCH_FLAG) {
        world.defer_message(actor, 0);
        stays = true;
    }
    if !stays && !world.cutscene_runs(CUTSCENE) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The pad's message hook (`func_80800130_chfactoryflypad`): after the loop the real pad takes the
/// placeholder's place; the map-loaded message points the camera at the next pad while the
/// cutscene runs; the defer query is answered 3; the activation is [`pad_activated`].
#[doc(alias = "func_80800130_chfactoryflypad")]
pub fn pad_on_message<W: FlightPadWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => {
            let spawned =
                spawn_at_actor(world, REAL_PAD, actor).expect("the real flight pad can be spawned");
            if world.cutscene_runs(CUTSCENE) {
                world.appear_effect(spawned, APPEAR_FLAGS, APPEAR_KIND, APPEAR_SIZE);
            }
            world.framework_mut().mark_for_deletion(actor);
            1
        }
        Message::MAP_LOADED => {
            if is_shot_variant(world, actor) && world.cutscene_runs(CUTSCENE) {
                let next = nearest_to_actor(world.framework(), actor, Some(FLIGHT_PAD), None)
                    .actor
                    .expect("another flight pad is placed");
                let marker = world.actors().get(actor).marker;
                let target = world.actors().get(next).marker;
                world.enter_pod_with_node_camera(marker, target, SHOT_NODE, SHOT_FLAGS);
                1
            } else {
                0
            }
        }
        messages::DEFER_QUERY => {
            world.defer_message(actor, 0);
            3
        }
        Message::ACTIVATED => {
            pad_activated(world, actor);
            1
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interactables::wall_crusher::test_world::{Call, TestWorld};
    use bt_core::math::vec3::{IntVec3, Vec3};

    /// The pad of the shot's variant, with the next pad as the nearest other flight pad.
    fn world_of_two_pads(variant: u32) -> (TestWorld, ActorIndex, ActorIndex) {
        let mut world = TestWorld::new();
        let pad = world.add_actor(FLIGHT_PAD, Vec3::new(10.0, 20.0, 30.0));
        let next = world.add_actor(FLIGHT_PAD, Vec3::new(100.0, 20.0, 30.0));
        world.add_actor(FLIGHT_PAD, Vec3::new(500.0, 20.0, 30.0));
        world
            .actors_mut()
            .get_mut(pad)
            .behaviour
            .set_placement_value(variant);
        (world, pad, next)
    }

    /// After the loop the real pad is made where the placeholder is, with the appear effect while
    /// the cutscene runs, and the placeholder goes; the oracle's world cannot spawn (rule 20).
    #[test]
    fn the_placeholder_is_replaced_by_the_real_pad() {
        for runs in [false, true] {
            let (mut world, pad, _) = world_of_two_pads(0);
            world.cutscene_runs = runs;
            let reply = pad_on_message(&mut world, pad, Message::AFTER_LOOP, 0);
            let spawned = ActorIndex(3);
            let mut expected = vec![
                Call::KindOf(ActorId(0x234)),
                Call::Spawned(
                    ActorId(0x234),
                    IntVec3 {
                        x: 10,
                        y: 20,
                        z: 30,
                    },
                ),
                Call::CutsceneRuns(0x42),
            ];
            if runs {
                expected.push(Call::AppearEffect(
                    spawned,
                    AppearFlags(0x22),
                    AppearKind(2),
                    1.0,
                ));
            }
            assert_eq!(world.take_calls(), expected);
            assert_eq!(reply, 1);
            assert!(world.actors().get(pad).lifecycle.pending_delete());
        }
    }

    /// When the map is loaded the pad of the shot's variant looks at the next pad while the
    /// cutscene runs, and answers 1; every other pad, and every other time, answers 0.
    #[test]
    fn the_shot_pad_looks_at_the_next_pad() {
        let (mut world, pad, next) = world_of_two_pads(SHOT_VARIANT);
        world.cutscene_runs = true;
        assert_eq!(pad_on_message(&mut world, pad, Message::MAP_LOADED, 0), 1);
        let marker = world.actors().get(pad).marker;
        let target = world.actors().get(next).marker;
        let pod = Call::Pod(marker, target, 5, PodFlags(0x900));
        assert!(world.take_calls().contains(&pod));
        world.cutscene_runs = false;
        assert_eq!(pad_on_message(&mut world, pad, Message::MAP_LOADED, 0), 0);
        assert!(
            !world
                .take_calls()
                .iter()
                .any(|call| matches!(call, Call::Pod(..)))
        );
        let (mut other, pad, _) = world_of_two_pads(SHOT_VARIANT + 1);
        other.cutscene_runs = true;
        assert_eq!(pad_on_message(&mut other, pad, Message::MAP_LOADED, 0), 0);
        assert!(
            !other
                .take_calls()
                .iter()
                .any(|call| matches!(call, Call::Pod(..)))
        );
    }
}
