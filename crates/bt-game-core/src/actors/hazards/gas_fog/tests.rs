//! Unit tests of the gas fog: what the oracle cannot say alone (the order of the calls, the drift's boundaries, the
//! sectors' borders, the fade's branches, the descriptor's hooks). The values are the tests' own.

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorHook, KindRef, MessageHook};
use crate::actors::framework::local::KindBlock;
use crate::actors::framework::world::Framework;
use bt_core::time::FrameTime;
use std::ptr::fn_addr_eq;

const FOG: ActorIndex = ActorIndex(0);
const COMPANION: ActorIndex = ActorIndex(1);
const COMPANION_MARKER: MarkerId = MarkerId(9);

/// A world with the fog as actor 0 and a companion as actor 1; the services log their calls and answer from the
/// fields.
#[derive(Default)]
struct World {
    framework: Framework,
    log: Vec<String>,
    map: u16,
    flag: bool,
    present: bool,
    flag_17: bool,
    camera: Vec3,
    angles: Vec3,
    draws: Vec<f32>,
    delta: f32,
    companion: bool,
    alpha: u8,
}

impl World {
    fn new(map: MapId) -> World {
        let companion = Actor {
            marker: Some(COMPANION_MARKER),
            ..Actor::default()
        };
        let fog = Actor {
            marker: Some(MarkerId(3)),
            ..Actor::default()
        };
        World {
            map: map.0,
            delta: 1.0,
            alpha: 200,
            framework: Framework {
                actors: Actors::from_actors(vec![fog, companion]),
                ..Framework::default()
            },
            ..World::default()
        }
    }

    fn fog(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(FOG)
    }

    fn local(&mut self) -> FogLocal {
        FogLocal::of(self.fog())
    }

    fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
    }

    fn say(&mut self, text: String) {
        self.log.push(text);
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

impl FogServices for World {
    fn current_map(&mut self) -> MapId {
        self.say("current_map".into());
        MapId(self.map)
    }
    fn enter_water(&mut self, water: i32) {
        self.say(format!("enter_water {water}"));
    }
    fn leave_water(&mut self) {
        self.say("leave_water".into());
    }
    fn camera_position(&mut self) -> Vec3 {
        self.say("camera_position".into());
        self.camera
    }
    fn camera_angles(&mut self) -> Vec3 {
        self.say("camera_angles".into());
        self.angles
    }
    fn progress_flag(&mut self, flag: i32) -> bool {
        self.say(format!("progress_flag {flag:#X}"));
        self.flag
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.say(format!("mark_for_deletion {}", actor.0));
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.say("main_player".into());
        PlayerSlot(1)
    }
    fn is_present(&mut self, player: PlayerSlot) -> bool {
        self.say(format!("is_present {}", player.0));
        self.present
    }
    fn has_flag_17(&mut self, player: PlayerSlot) -> bool {
        self.say(format!("has_flag_17 {}", player.0));
        self.flag_17
    }
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.say(format!("start_animation {} {}", actor.0, index.0));
    }
    fn start_fade_in(&mut self, actor: ActorIndex) {
        self.say(format!("start_fade_in {}", actor.0));
    }
    fn set_alpha_and_stop_fade(&mut self, actor: ActorIndex, alpha: i32) {
        self.say(format!("set_alpha_and_stop_fade {} {alpha}", actor.0));
    }
    fn start_fade_out_and_delete(&mut self, actor: ActorIndex) {
        self.say(format!("start_fade_out_and_delete {}", actor.0));
    }
    fn actor_alpha(&mut self, actor: ActorIndex) -> u8 {
        self.say(format!("actor_alpha {}", actor.0));
        self.alpha
    }
    fn next_unit(&mut self) -> f32 {
        self.say("next_unit".into());
        self.draws.remove(0)
    }
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool {
        self.say("step_timer_or_expire".into());
        FrameTime::from_parts(self.delta, 0).step_timer_or_expire(timer)
    }
    fn first_of_id(&mut self, id: ActorId) -> Option<ActorIndex> {
        self.say(format!("first_of_id {:#X}", id.0));
        self.companion.then_some(COMPANION)
    }
    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.say(format!("set_standard_draw {}", actor.0));
    }
    fn set_message_pointer(&mut self, _: &mut DisplayList) {
        self.say("set_message_pointer".into());
    }
    fn send_to_marker(&mut self, marker: Option<MarkerId>, message: Message, argument: i32) {
        self.say(format!(
            "send_to_marker {:?} {:#X} {argument}",
            marker.map(|marker| marker.0),
            message.0
        ));
    }
    fn set_part_selector(&mut self, selector: i32, value: i32) {
        self.say(format!("set_part_selector {selector} {value}"));
    }
    fn save_view(&mut self) {
        self.say("save_view".into());
    }
    fn set_view_position(&mut self, position: &Vec3) {
        self.say(format!(
            "set_view_position {} {} {}",
            position.x, position.y, position.z
        ));
    }
    fn set_view_rotation(&mut self, rotation: &Vec3) {
        self.say(format!(
            "set_view_rotation {} {} {}",
            rotation.x, rotation.y, rotation.z
        ));
    }
    fn rebuild_view(&mut self) {
        self.say("rebuild_view".into());
    }
    fn load_perspective(&mut self, _: &mut DisplayList) {
        self.say("load_perspective".into());
    }
    fn set_env_alpha(&mut self, alpha: i32) {
        self.say(format!("set_env_alpha {alpha}"));
    }
    fn set_render_mode(&mut self, mode: i32) {
        self.say(format!("set_render_mode {mode}"));
    }
    fn prepare_model_override(&mut self, marker: Option<MarkerId>) {
        self.say(format!(
            "prepare_model_override {:?}",
            marker.map(|marker| marker.0)
        ));
    }
    fn draw_model(&mut self, position: &Vec3, rotation: &Vec3, scale: f32) {
        self.say(format!(
            "draw_model {} {} {} / {} {} {} / {scale}",
            position.x, position.y, position.z, rotation.x, rotation.y, rotation.z
        ));
    }
    fn restore_view(&mut self) {
        self.say("restore_view".into());
    }
}

fn state(world: &mut World, state: u32) {
    world.fog().territory.set_kind_state(state);
}

fn armed(world: &mut World) {
    world.fog().lifecycle.0 |= 1 << FADING_ARMED_BIT;
}

#[test]
fn the_descriptor_holds_the_five_hooks() {
    let info = gas_fog_info::<World>();
    assert!(fn_addr_eq(
        info.update.unwrap(),
        fog_update::<World> as ActorHook<World>
    ));
    assert!(fn_addr_eq(
        info.draw.unwrap(),
        fog_draw::<World> as DrawHook<World>
    ));
    assert!(fn_addr_eq(
        info.on_remove.unwrap(),
        fog_on_remove::<World> as ActorHook<World>
    ));
    assert!(fn_addr_eq(
        info.first_update.unwrap(),
        fog_first_update::<World> as ActorHook<World>
    ));
    assert!(fn_addr_eq(
        info.on_message.unwrap(),
        fog_on_message::<World> as MessageHook<World>
    ));
    assert!(info.alternative_update.is_none() && info.spawn.is_none());
}

#[test]
fn the_local_block_round_trips_and_keeps_the_other_bytes() {
    let mut actor = Actor {
        local: KindBlock::raw(&[0xAB; Actor::LOCAL_SIZE]),
        ..Actor::default()
    };
    let local = FogLocal {
        direction: [1.0, -1.0],
        cleared_24: 2.0,
        speed: Vec3::new(3.0, 4.0, 5.0),
        timer: 6.0,
    };
    local.store(&mut actor);
    assert_eq!(FogLocal::of(&actor), local);
    assert_eq!(
        actor.local_raw()[0x08..0x0C],
        [0xAB; 4],
        "the unused word stays"
    );
    assert_eq!(actor.local_raw()[0x00..0x04], 1.0f32.to_be_bytes());
    assert_eq!(actor.local_raw()[0x04..0x08], (-1.0f32).to_be_bytes());
    assert_eq!(actor.local_raw()[0x0C..0x10], 2.0f32.to_be_bytes());
    assert_eq!(actor.local_raw()[0x10..0x14], 3.0f32.to_be_bytes());
    assert_eq!(actor.local_raw()[0x14..0x18], 4.0f32.to_be_bytes());
    assert_eq!(actor.local_raw()[0x18..0x1C], 5.0f32.to_be_bytes());
    assert_eq!(actor.local_raw()[0x1C..0x20], 6.0f32.to_be_bytes());
}

#[test]
fn the_removal_pops_the_drain() {
    let mut world = World::new(CANARY_CAVE);
    fog_on_remove(&mut world, FOG);
    assert_eq!(world.calls(), ["leave_water"]);
}

#[test]
fn the_dismiss_message_fades_out_and_pops() {
    let mut world = World::new(CANARY_CAVE);
    assert_eq!(fog_on_message(&mut world, FOG, Message::DISMISS, 77), 1);
    assert_eq!(
        world.calls(),
        ["start_fade_out_and_delete 0", "leave_water"]
    );
    let mut world = World::new(CANARY_CAVE);
    assert_eq!(fog_on_message(&mut world, FOG, Message(0x4E), 0), 0);
    assert_eq!(fog_on_message(&mut world, FOG, Message(0x50), 0), 0);
    assert_eq!(fog_on_message(&mut world, FOG, Message(0), 0x4F), 0);
    assert!(world.log.is_empty());
}

/// A world of `map` whose fog holds a used block, for the first update.
fn used(map: MapId) -> World {
    let mut world = World::new(map);
    world.camera = Vec3::new(1.0, 2.0, 3.0);
    let this = world.fog();
    this.position = Vec3::new(7.0, 8.0, 9.0);
    this.rotation = Vec3::new(4.0, 5.0, 6.0);
    FogLocal {
        direction: [-1.0, -1.0],
        cleared_24: 5.0,
        speed: Vec3::new(0.5, 0.6, 0.7),
        timer: 9.0,
    }
    .store(this);
    this.local_raw_mut()[0x08..0x0C].copy_from_slice(&[0xCD; 4]);
    world
}

#[test]
fn the_first_update_records_the_camera_and_clears_the_drift() {
    let mut world = used(CHEESE_WEDGE);
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        ["camera_position", "current_map", "enter_water 6"]
    );
    let local = world.local();
    let this = world.fog();
    assert_eq!(this.rotation, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(this.position, Vec3::default());
    assert_eq!(local.direction, [1.0, 1.0]);
    assert_eq!(local.speed, Vec3::default());
    assert_eq!(local.timer, 9.0, "the timer stays");
    assert_eq!(local.cleared_24, 5.0, "only the Quality Control clears it");
    assert_eq!(this.local_raw()[0x08..0x0C], [0xCD; 4]);
    assert_eq!(this.lifecycle.0, 0, "the latch is the Quality Control's");
}

#[test]
fn the_first_update_picks_the_drain_by_map() {
    // Every map beside the fog's own five (each one off), and two far ones.
    let beside = [
        CANARY_CAVE.0,
        QUALITY_CONTROL.0 - 1,
        QUALITY_CONTROL.0 + 1,
        CANARY_CAVE.0 - 1,
        CHEESE_WEDGE.0 - 1,
        CHEESE_WEDGE.0 + 1,
        CLINKERS_CAVERN.0 - 1,
        CLINKERS_CAVERN.0 + 1,
        HAG_1.0 - 1,
        HAG_1.0 + 1,
        0,
        1,
    ];
    for map in beside {
        let mut world = used(MapId(map));
        fog_first_update(&mut world, FOG);
        assert_eq!(
            world.calls(),
            ["camera_position", "current_map", "enter_water 2"],
            "map {map:#X}"
        );
    }
    let mut world = used(CLINKERS_CAVERN);
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "camera_position",
            "current_map",
            "start_animation 0 2",
            "start_fade_in 0",
            "enter_water 7"
        ]
    );
    let mut world = used(HAG_1);
    world.fog().behaviour.0 = 0xFFFF_FFFF;
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "camera_position",
            "current_map",
            "start_animation 0 2",
            "start_fade_in 0",
            "enter_water 8"
        ]
    );
    assert_eq!(world.fog().behaviour.0, !(1u32 << 17));
    assert_eq!(world.fog().lifecycle.0, 0);
}

#[test]
fn the_quality_control_fog_deletes_itself_without_the_flag() {
    let mut world = used(QUALITY_CONTROL);
    world.fog().presentation.0 = 0xFFFF_FFFF;
    world.present = true;
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "camera_position",
            "current_map",
            "progress_flag 0x1BD",
            "mark_for_deletion 0"
        ]
    );
    let local = world.local();
    assert_eq!(local.cleared_24, 0.0);
    assert_eq!(local.timer, 9.0, "no drain, no timer reset");
    assert!(fading_armed(world.fog()), "the latch is set anyway");
}

#[test]
fn the_quality_control_fog_drains_with_a_present_player() {
    let mut world = used(QUALITY_CONTROL);
    world.flag = true;
    world.present = true;
    world.fog().presentation.set_overlay_resident(true);
    world.fog().lifecycle.0 = 0x1234;
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "camera_position",
            "current_map",
            "progress_flag 0x1BD",
            "main_player",
            "is_present 1",
            "enter_water 4"
        ]
    );
    let local = world.local();
    assert_eq!(local.timer, 0.0);
    assert_eq!(local.cleared_24, 0.0);
    assert_eq!(world.fog().lifecycle.0, 0x1234 | 1 << 19);
}

#[test]
fn the_quality_control_drain_needs_the_resident_bit_and_a_present_player() {
    let mut world = used(QUALITY_CONTROL);
    world.flag = true;
    world.present = true;
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        ["camera_position", "current_map", "progress_flag 0x1BD"],
        "without the bit the player is not asked"
    );
    assert_eq!(world.local().timer, 9.0);
    assert!(fading_armed(world.fog()));
    let mut world = used(QUALITY_CONTROL);
    world.flag = true;
    world.fog().presentation.set_overlay_resident(true);
    fog_first_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "camera_position",
            "current_map",
            "progress_flag 0x1BD",
            "main_player",
            "is_present 1"
        ]
    );
    assert_eq!(world.local().timer, 9.0);
    assert_eq!(world.local().cleared_24, 0.0);
}

#[test]
fn the_draw_picks_the_part_by_map_and_draws_the_companions() {
    for (map, part) in [
        (0x0, 1),
        (0x10C, 1),
        (CANARY_CAVE.0 + 1, 1),
        (CHEESE_WEDGE.0, 2),
        (CLINKERS_CAVERN.0, 2),
        (HAG_1.0, 3),
        (0x19B, 1),
    ] {
        let mut world = World::new(MapId(map));
        world.companion = true;
        let mut gfx = DisplayList::default();
        assert_eq!(draw_companion(&mut world, &mut gfx), part, "map {map:#X}");
        assert_eq!(world.calls(), ["current_map"], "no companion on {map:#X}");
    }
    let mut world = World::new(QUALITY_CONTROL);
    world.companion = true;
    let mut gfx = DisplayList::default();
    assert_eq!(draw_companion(&mut world, &mut gfx), 1);
    assert_eq!(
        world.calls(),
        ["current_map", "first_of_id 0x416", "set_standard_draw 1"]
    );
    let mut world = World::new(CANARY_CAVE);
    world.companion = true;
    assert_eq!(draw_companion(&mut world, &mut gfx), 1);
    assert_eq!(
        world.calls(),
        [
            "current_map",
            "first_of_id 0x176",
            "set_message_pointer",
            "send_to_marker Some(9) 0xAB 0"
        ]
    );
    for map in [QUALITY_CONTROL, CANARY_CAVE] {
        let mut world = World::new(map);
        assert_eq!(draw_companion(&mut world, &mut gfx), 1);
        assert_eq!(world.log.len(), 2, "the id is looked up, nothing is drawn");
    }
}

#[test]
fn the_draw_puts_the_fog_under_a_fixed_view() {
    let mut world = World::new(HAG_1);
    world.fog().position = Vec3::new(10.0, -20.0, 0.0);
    world.alpha = 77;
    fog_draw(&mut world, FOG, &mut DisplayList::default());
    assert_eq!(
        world.calls(),
        [
            "current_map",
            "set_part_selector 3 3",
            "save_view",
            "set_view_position 0 0 300",
            "set_view_rotation 0 0 0",
            "rebuild_view",
            "load_perspective",
            "actor_alpha 0",
            "set_env_alpha 77",
            "set_render_mode 0",
            "prepare_model_override Some(3)",
            "draw_model 10 -20 0 / -90 0 0 / 0.2",
            "restore_view",
            "load_perspective",
        ]
    );
}

#[test]
fn the_drift_draws_decide_the_reversals() {
    let mut local = FogLocal {
        direction: [1.0, -1.0],
        ..FogLocal::default()
    };
    let mut offsets = [0.0; 2];
    drift(&mut local, &mut offsets, [0.0099, 0.01]);
    assert_eq!(local.direction, [-1.0, -1.0], "below the chance reverses");
    drift(&mut local, &mut offsets, [0.01, 0.0]);
    assert_eq!(local.direction, [-1.0, 1.0], "the chance itself does not");
}

#[test]
fn the_drift_builds_its_speed_up_to_the_limit() {
    let mut local = FogLocal {
        direction: [1.0, -1.0],
        ..FogLocal::default()
    };
    let mut offsets = [0.0; 2];
    drift(&mut local, &mut offsets, [0.5; 2]);
    assert_eq!((local.speed.x, local.speed.y), (0.05, -0.05));
    assert_eq!(offsets, [0.05, -0.05]);
    local.speed = Vec3::new(0.15, -0.15, 3.0);
    drift(&mut local, &mut offsets, [0.5; 2]);
    assert_eq!(
        (local.speed.x, local.speed.y),
        (0.15, -0.15),
        "at the limit"
    );
    assert_eq!(local.speed.z, 3.0, "z is not touched");
    local.speed = Vec3::new(0.14, -0.14, 0.0);
    drift(&mut local, &mut offsets, [0.5; 2]);
    assert_eq!(local.speed.x, 0.14f32 + 0.05);
    assert_eq!(local.speed.y, -0.14f32 - 0.05);
    local.speed = Vec3::new(-1.0, 1.0, 0.0);
    drift(&mut local, &mut offsets, [0.5; 2]);
    assert_eq!(local.speed.x, -1.0f32 + 0.05, "against the direction");
    assert_eq!(local.speed.y, 1.0f32 - 0.05);
}

#[test]
fn the_drift_reverses_at_the_bounds_and_does_not_move_that_frame() {
    let draws = [0.5; 2];
    for (offset, direction, reversed) in [
        (-200.1, -1.0, Some(1.0)),
        (-200.1, 1.0, None),
        (-200.0, -1.0, None),
        (200.1, 1.0, Some(-1.0)),
        (200.1, -1.0, None),
        (200.0, 1.0, None),
    ] {
        for axis in 0..2 {
            let mut local = FogLocal {
                direction: [direction; 2],
                speed: Vec3::new(0.1, 0.1, 0.0),
                ..FogLocal::default()
            };
            let mut offsets = [0.0; 2];
            offsets[axis] = offset;
            drift(&mut local, &mut offsets, draws);
            let step = if direction == 1.0 {
                0.1f32 + 0.05
            } else {
                0.1 - 0.05
            };
            match reversed {
                Some(new) => {
                    assert_eq!(local.direction[axis], new, "{offset} {direction}");
                    assert_eq!(offsets[axis], offset, "the reversal frame stays put");
                }
                None => {
                    assert_eq!(local.direction[axis], direction, "{offset} {direction}");
                    assert_eq!(offsets[axis], offset + step);
                }
            }
        }
    }
}

#[test]
fn the_camera_sway_follows_the_yaw_sector() {
    // (yaw, the axis the sector looks along, the sway a displacement of -6 gives)
    let sectors = [
        (180.0, 0, FogSway::Plus),
        (140.0, 0, FogSway::Plus),
        (220.0, 0, FogSway::Plus),
        (0.0, 0, FogSway::Minus),
        (350.0, 0, FogSway::Minus),
        (320.0, 0, FogSway::Minus),
        (40.0, 0, FogSway::Minus),
        (90.0, 2, FogSway::Plus),
        (50.0, 2, FogSway::Plus),
        (130.0, 2, FogSway::Plus),
        (270.0, 2, FogSway::Minus),
        (230.0, 2, FogSway::Minus),
        (310.0, 2, FogSway::Minus),
    ];
    for (yaw, axis, minus_six) in sectors {
        let plus_six = if minus_six == FogSway::Plus {
            FogSway::Minus
        } else {
            FogSway::Plus
        };
        for (motion, want) in [
            (-6.0, minus_six),
            (-5.0, FogSway::Still),
            (0.0, FogSway::Still),
            (5.0, FogSway::Still),
            (6.0, plus_six),
        ] {
            let mut world = World::new(CANARY_CAVE);
            world.angles = Vec3::new(1.0, yaw, 2.0);
            let mut position = [0.0; 3];
            position[axis] = motion;
            world.camera = Vec3::new(position[0], position[1], position[2]);
            let (sway, _, _) = camera_sway(&mut world, FOG);
            assert_eq!(sway, want, "yaw {yaw}, axis {axis}, motion {motion}");
            let other = 2 - axis;
            let mut position = [0.0; 3];
            position[other] = motion;
            world.camera = Vec3::new(position[0], position[1], position[2]);
            let (sway, _, _) = camera_sway(&mut world, FOG);
            assert_eq!(sway, FogSway::Still, "the other axis does not count");
        }
    }
}

#[test]
fn a_border_yaw_matches_no_sector() {
    for yaw in [45.0, 135.0, 225.0, 315.0] {
        let mut world = World::new(CANARY_CAVE);
        world.angles = Vec3::new(0.0, yaw, 0.0);
        world.camera = Vec3::new(-50.0, 0.0, -50.0);
        assert_eq!(camera_sway(&mut world, FOG).0, FogSway::Still, "{yaw}");
        world.camera = Vec3::new(50.0, 0.0, 50.0);
        assert_eq!(camera_sway(&mut world, FOG).0, FogSway::Still, "{yaw}");
    }
}

#[test]
fn the_sway_measures_against_the_last_position_and_asks_in_order() {
    let mut world = World::new(CANARY_CAVE);
    world.fog().rotation = Vec3::new(100.0, 10.0, 20.0);
    world.angles = Vec3::new(0.0, 180.0, 0.0);
    world.camera = Vec3::new(106.5, 14.0, 26.0);
    let (sway, vertical, position) = camera_sway(&mut world, FOG);
    assert_eq!(sway, FogSway::Minus);
    assert_eq!(vertical, 4.0);
    assert_eq!(position, world.camera);
    assert_eq!(
        world.calls(),
        [
            "camera_angles",
            "camera_position",
            "main_player",
            "has_flag_17 1"
        ]
    );
    assert_eq!(world.fog().rotation, Vec3::new(100.0, 10.0, 20.0));
}

#[test]
fn the_first_person_sway_follows_the_angles_and_keeps_them() {
    for (last_yaw, yaw, want) in [
        (10.0, 20.0, FogSway::Minus),
        (20.0, 10.0, FogSway::Plus),
        (10.0, 10.0, FogSway::Still),
    ] {
        for (last_pitch, pitch, want_vertical) in
            [(10.0, 20.0, 5.0), (20.0, 10.0, -5.0), (10.0, 10.0, 0.5)]
        {
            let mut world = World::new(CANARY_CAVE);
            world.flag_17 = true;
            world.fog().target_yaw = last_yaw;
            world.fog().target_pitch = last_pitch;
            world.fog().rotation = Vec3::new(0.0, 0.5, 0.0);
            world.angles = Vec3::new(pitch, yaw, 0.0);
            world.camera = Vec3::new(100.0, 1.0, 100.0);
            let (sway, vertical, _) = camera_sway(&mut world, FOG);
            assert_eq!(sway, want);
            assert_eq!(vertical, want_vertical);
            assert_eq!(world.fog().target_yaw, yaw);
            assert_eq!(world.fog().target_pitch, pitch);
        }
    }
}

#[test]
fn the_normal_sway_leaves_the_angles_alone() {
    let mut world = World::new(CANARY_CAVE);
    world.fog().target_yaw = 7.0;
    world.fog().target_pitch = 8.0;
    world.angles = Vec3::new(1.0, 2.0, 3.0);
    camera_sway(&mut world, FOG);
    assert_eq!(
        (world.fog().target_pitch, world.fog().target_yaw),
        (8.0, 7.0)
    );
}

#[test]
fn the_camera_pushes_the_horizontal_drift() {
    let mut local = FogLocal {
        direction: [1.0, 1.0],
        speed: Vec3::new(1.0, 0.0, 0.0),
        ..FogLocal::default()
    };
    follow_camera(&mut local, FogSway::Plus, 3.0);
    assert_eq!(local.direction[0], -1.0);
    assert_eq!(local.speed.x, 1.0 + (-5.0 - 1.0) * 0.5);
    let mut local = FogLocal {
        direction: [-1.0, 1.0],
        speed: Vec3::new(1.0, 0.0, 0.0),
        ..FogLocal::default()
    };
    follow_camera(&mut local, FogSway::Minus, 3.0);
    assert_eq!(local.direction[0], 1.0);
    assert_eq!(local.speed.x, 1.0 + (5.0 - 1.0) * 0.5);
}

#[test]
fn the_camera_pushes_the_vertical_drift() {
    for (vertical, direction, target) in [(2.6, -1.0, -2.0), (-2.6, 1.0, 2.0)] {
        let mut local = FogLocal {
            direction: [0.0, 0.0],
            speed: Vec3::new(0.0, 1.0, 0.0),
            ..FogLocal::default()
        };
        follow_camera(&mut local, FogSway::Still, vertical);
        assert_eq!(local.direction, [0.0, direction]);
        assert_eq!(local.speed.y, 1.0 + (target - 1.0) * 0.5);
        assert_eq!(local.speed.x, 0.0);
    }
    for vertical in [2.5, -2.5, 0.0] {
        let mut local = FogLocal {
            direction: [0.0, 0.0],
            speed: Vec3::new(1.0, 1.0, 0.0),
            ..FogLocal::default()
        };
        follow_camera(&mut local, FogSway::Plus, vertical);
        assert_eq!(local.direction[1], 0.0, "{vertical} is no vertical motion");
        assert_eq!(local.speed.y, 1.0, "the vertical fallback leaves y alone");
    }
}

#[test]
fn the_damping_tests_are_both_sides_of_the_limit() {
    // G21: damped unless exactly 0.15 (a negative speed too).
    for (speed, damped) in [
        (0.15, false),
        (0.16, true),
        (0.14, true),
        (-0.15, true),
        (0.0, true),
    ] {
        let mut local = FogLocal {
            speed: Vec3::new(speed, 0.0, 0.0),
            ..FogLocal::default()
        };
        follow_camera(&mut local, FogSway::Still, 0.0);
        // G22: the fallback damps the horizontal speed again.
        let want = if damped { speed * 0.8 * 0.3 } else { speed };
        assert_eq!(local.speed.x, want, "speed {speed}");
    }
    let mut local = FogLocal {
        speed: Vec3::new(0.15, 0.0, 0.0),
        ..FogLocal::default()
    };
    follow_camera(&mut local, FogSway::Plus, 0.0);
    assert_eq!(
        local.speed.x,
        (0.15 + (-5.0 - 0.15) * 0.5) * 0.3,
        "the fallback damps the pushed speed too"
    );
}

#[test]
fn the_update_asks_the_draws_before_the_camera() {
    let mut world = World::new(CANARY_CAVE);
    world.draws = vec![0.5, 0.5];
    fog_update(&mut world, FOG);
    assert_eq!(
        world.calls(),
        [
            "next_unit",
            "next_unit",
            "camera_angles",
            "camera_position",
            "main_player",
            "has_flag_17 1"
        ]
    );
}

#[test]
fn the_update_drifts_and_follows_the_camera() {
    let mut world = World::new(CANARY_CAVE);
    world.draws = vec![0.5, 0.5];
    world.camera = Vec3::new(1.0, 2.0, 3.0);
    world.fog().position = Vec3::new(10.0, -20.0, 4.0);
    FogLocal {
        direction: [1.0, 1.0],
        ..FogLocal::default()
    }
    .store(world.fog());
    fog_update(&mut world, FOG);
    let speed = 0.05f32;
    let local = world.local();
    // The camera stands still: both damping tests damp x by 0.8 and again by 0.3.
    assert_eq!(local.speed.x, speed * 0.8 * 0.3);
    assert_eq!(local.speed.y, speed);
    assert_eq!(local.direction, [1.0, 1.0]);
    let this = world.fog();
    assert_eq!(this.position.x, 10.0 + speed);
    assert_eq!(this.position.y, -20.0 + speed);
    assert_eq!(this.position.z, 4.0);
    assert_eq!(this.rotation, Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn the_fade_runs_in_state_one_with_the_latch() {
    let mut world = World::new(CANARY_CAVE);
    world.draws = vec![0.5, 0.5];
    state(&mut world, 1);
    armed(&mut world);
    let mut local = world.local();
    local.timer = 4.0;
    local.store(world.fog());
    fog_update(&mut world, FOG);
    assert_eq!(world.local().timer, 3.0);
    assert_eq!(
        world.calls().last(),
        Some(&"set_alpha_and_stop_fade 0 159"),
        "255 * (1 - 3/8)"
    );
    assert_eq!(
        world.calls()[world.calls().len() - 2],
        "step_timer_or_expire"
    );
}

#[test]
fn the_fade_stops_when_the_timer_runs_out() {
    for timer in [0.0, 1.0, -3.0] {
        let mut world = World::new(CANARY_CAVE);
        world.draws = vec![0.5, 0.5];
        state(&mut world, 1);
        armed(&mut world);
        let mut local = world.local();
        local.timer = timer;
        local.store(world.fog());
        fog_update(&mut world, FOG);
        assert_eq!(world.calls().last(), Some(&"step_timer_or_expire"));
        assert_eq!(world.local().timer, 0.0, "the timer is stored");
    }
}

#[test]
fn the_fade_needs_state_one_and_the_latch() {
    for (state_number, latch) in [
        (0, true),
        (2, true),
        (3, true),
        (63, true),
        (1, false),
        (0, false),
    ] {
        let mut world = World::new(CANARY_CAVE);
        world.draws = vec![0.5, 0.5];
        state(&mut world, state_number);
        if latch {
            armed(&mut world);
        }
        let mut local = world.local();
        local.timer = 4.0;
        local.store(world.fog());
        fog_update(&mut world, FOG);
        assert_eq!(
            world.local().timer,
            4.0,
            "state {state_number} latch {latch}"
        );
        assert!(!world.calls().contains(&"step_timer_or_expire"));
    }
}

#[test]
fn the_fade_alpha_follows_the_timer_and_is_clamped() {
    for (timer, alpha) in [(0.5, 239), (8.5, 0), (7.0, 31), (8.0001, 0)] {
        let mut world = World::new(CANARY_CAVE);
        world.draws = vec![0.5, 0.5];
        world.delta = 0.0001;
        state(&mut world, 1);
        armed(&mut world);
        let mut local = world.local();
        local.timer = timer;
        local.store(world.fog());
        fog_update(&mut world, FOG);
        assert_eq!(
            world.calls().last().copied(),
            Some(format!("set_alpha_and_stop_fade 0 {alpha}").as_str())
        );
    }
}
