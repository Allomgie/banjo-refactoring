//! Unit tests of the screen adjust: the stick's dead zone and limits, the settings' calls, the message, the
//! brackets' order and the descriptor's hooks.

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;

const ACTOR: ActorIndex = ActorIndex(0);

struct World {
    framework: Framework,
    time: FrameTime,
    stick: [f32; 2],
    stored: (i32, i32),
    log: Vec<String>,
}

impl World {
    fn new(delta: f32) -> World {
        let framework = Framework {
            actors: Actors::from_actors(vec![Actor::default()]),
            ..Framework::default()
        };
        World {
            framework,
            time: FrameTime::from_parts(delta, 0),
            stick: [0.0; 2],
            stored: (0, 0),
            log: Vec::new(),
        }
    }

    fn offset(&self) -> [f32; 2] {
        ScreenAdjust::of(self.framework.actors.get(ACTOR)).offset
    }

    fn set_offset(&mut self, x: f32, y: f32) {
        ScreenAdjust { offset: [x, y] }.store(self.framework.actors.get_mut(ACTOR));
    }
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the tests make no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl ScreenAdjustServices for World {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn stick(&mut self, pad: usize) -> [f32; 2] {
        self.log.push(format!("stick({pad})"));
        self.stick
    }
    fn set_screen_offset(&mut self, x: i32, y: i32) {
        self.log.push(format!("set({x}, {y})"));
    }
    fn screen_offset(&mut self) -> (i32, i32) {
        self.log.push("get".into());
        self.stored
    }
    fn fill_rectangle(
        &mut self,
        _: &mut DisplayList,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        red: i32,
        green: i32,
        blue: i32,
    ) {
        self.log.push(format!(
            "fill({left}, {top}, {width}, {height}, {red}, {green}, {blue})"
        ));
    }
}

#[test]
fn the_descriptor_holds_the_actor_id_and_the_three_hooks() {
    let info = kind::<World>();
    assert_eq!(info.actor_id, ActorId(0x1E8));
    assert!(std::ptr::fn_addr_eq(
        info.update.expect("an update"),
        update::<World> as fn(&mut World, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.draw.expect("a draw"),
        draw::<World> as fn(&mut World, ActorIndex, &mut DisplayList)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_message.expect("a message hook"),
        on_message::<World> as fn(&mut World, ActorIndex, Message, i32) -> i32
    ));
    assert!(info.first_update.is_none() && info.on_remove.is_none());
}

#[test]
fn the_stick_moves_x_forward_and_y_backward() {
    let mut world = World::new(0.5);
    world.stick = [0.5, 0.5];
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [16.0, -16.0]);
    assert_eq!(world.log, ["stick(0)", "set(16, -16)"]);
}

#[test]
fn an_axis_inside_the_dead_zone_does_not_move() {
    let mut world = World::new(0.5);
    world.stick = [0.05, -0.05];
    world.set_offset(1.0, 2.0);
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [1.0, 2.0]);
    world.stick = [0.0501, -0.0501];
    update(&mut world, ACTOR);
    assert_ne!(world.offset(), [1.0, 2.0]);
}

#[test]
fn the_offset_stops_at_its_limits() {
    let mut world = World::new(1.0);
    world.stick = [1.0, 1.0];
    world.set_offset(31.0, -39.0);
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [32.0, -40.0]);
    world.stick = [-1.0, -1.0];
    world.set_offset(-31.0, 23.0);
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [-32.0, 24.0]);
    // Exactly on a limit stays on it.
    world.stick = [0.0, 0.0];
    world.set_offset(32.0, 24.0);
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [32.0, 24.0]);
    world.set_offset(-32.0, -40.0);
    update(&mut world, ACTOR);
    assert_eq!(world.offset(), [-32.0, -40.0]);
}

#[test]
fn the_settings_get_the_offset_truncated_toward_zero() {
    let mut world = World::new(1.0);
    world.set_offset(-3.9, 3.9);
    update(&mut world, ACTOR);
    assert_eq!(world.log.last().map(String::as_str), Some("set(-3, 3)"));
}

#[test]
fn a_nan_offset_stops_where_the_console_stops() {
    let mut world = World::new(1.0);
    world.set_offset(f32::NAN, 0.0);
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| update(&mut world, ACTOR)));
    assert!(result.is_err());
}

#[test]
fn the_reload_message_copies_the_settings_offset_and_answers_one() {
    let mut world = World::new(1.0);
    world.stored = (-7, 9);
    assert_eq!(on_message(&mut world, ACTOR, Message(0x95), 123), 1);
    assert_eq!(world.offset(), [-7.0, 9.0]);
    assert_eq!(world.log, ["get"]);
}

#[test]
fn any_other_message_answers_zero_and_touches_nothing() {
    let mut world = World::new(1.0);
    world.set_offset(1.0, 2.0);
    for id in [0, 0x94, 0x96, -0x95] {
        assert_eq!(on_message(&mut world, ACTOR, Message(id), 0), 0);
    }
    assert_eq!(world.offset(), [1.0, 2.0]);
    assert!(world.log.is_empty());
}

#[test]
fn the_brackets_fill_two_arms_in_each_corner_in_order() {
    let mut world = World::new(1.0);
    draw_brackets(
        &mut world,
        &mut DisplayList::default(),
        [10, 20, 110, 90],
        30,
        4,
        [1, 2, 3],
    );
    assert_eq!(
        world.log,
        [
            "fill(10, 20, 30, 4, 1, 2, 3)",
            "fill(10, 20, 4, 30, 1, 2, 3)",
            "fill(80, 20, 30, 4, 1, 2, 3)",
            "fill(106, 20, 4, 30, 1, 2, 3)",
            "fill(10, 86, 30, 4, 1, 2, 3)",
            "fill(10, 60, 4, 30, 1, 2, 3)",
            "fill(80, 86, 30, 4, 1, 2, 3)",
            "fill(106, 60, 4, 30, 1, 2, 3)",
        ]
    );
}

#[test]
fn the_draw_hook_makes_the_outer_then_the_inner_brackets_in_red() {
    let mut world = World::new(1.0);
    draw(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.log.len(), 16);
    assert_eq!(world.log[0], "fill(0, 0, 64, 10, 255, 0, 0)");
    assert_eq!(world.log[7], "fill(294, 164, 10, 64, 255, 0, 0)");
    assert_eq!(world.log[8], "fill(32, 32, 32, 5, 255, 0, 0)");
    assert_eq!(world.log[15], "fill(267, 164, 5, 32, 255, 0, 0)");
}
