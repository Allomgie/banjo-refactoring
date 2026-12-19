//! Unit tests of the player control zone: what the oracle cannot say alone (the glitch candidate G1, the clear
//! angles at their boundaries, the cooldown's timer, the box's corners, the cube's faces, the music's range, the
//! descriptor's hooks).

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;
use std::collections::BTreeSet;

const ZONE: ActorIndex = ActorIndex(0);
const PLAYER: PlayerSlot = PlayerSlot(2);

/// A world with one zone actor; the services log their calls and answer from the fields.
#[derive(Default)]
struct World {
    framework: Framework,
    time: FrameTime,
    tables: ZoneTables,
    log: Vec<String>,
    /// The queries that answer yes.
    yes: BTreeSet<&'static str>,
    position: Vec3,
    velocity: Vec3,
    bounds: (Vec3, Vec3),
    transformation: u8,
    medium: i32,
    reply: i16,
    volume: i32,
    parity: i32,
    present: bool,
    playing: bool,
    map: u16,
    floor: Option<f32>,
}

impl World {
    fn new() -> World {
        let mut world = World {
            time: FrameTime::from_parts(0.5, 0),
            present: true,
            reply: InterruptReply::ACCEPTED.0,
            ..World::default()
        };
        world.framework.actors = Actors::from_actors(vec![Actor::default()]);
        world
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ZONE)
    }

    fn set_mode(&mut self, mode: ZoneMode) {
        self.actor().territory.set_kind_state(mode.0 as u32);
    }

    fn yes(&mut self, queries: &[&'static str]) {
        self.yes.extend(queries.iter().copied());
    }

    fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
    }

    fn answer(&mut self, query: &'static str, player: PlayerSlot) -> bool {
        self.log.push(format!("{query}({})", player.0));
        self.yes.contains(query)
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

impl ControlZoneData for World {
    fn zone_tables(&self) -> &ZoneTables {
        &self.tables
    }
}

impl ControlZoneServices for World {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn current_map(&mut self) -> MapId {
        self.log.push("current_map".into());
        MapId(self.map)
    }
    fn start_state(&mut self, _: ActorIndex, state: i32) {
        self.log.push(format!("start_state({state})"));
    }
    fn assign_territory_here(&mut self, _: ActorIndex) {
        self.log.push("assign_territory_here".into());
    }
    fn territory_volume_at(&mut self, _: &Vec3, group: i32, first_try: i32) -> i32 {
        self.log
            .push(format!("territory_volume_at({group}, {first_try})"));
        self.volume
    }
    fn frame_parity(&mut self, divisor: i32) -> i32 {
        self.log.push(format!("frame_parity({divisor})"));
        self.parity
    }
    fn main_player_present(&mut self) -> bool {
        self.present
    }
    fn player_position(&mut self) -> Vec3 {
        self.log.push("player_position".into());
        self.position
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.log.push("main_player".into());
        PLAYER
    }
    fn main_player_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply {
        self.log.push(format!("main_interrupt({:#x})", interrupt.0));
        InterruptReply(self.reply)
    }
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply {
        self.log
            .push(format!("interrupt({}, {:#x})", player.0, interrupt.0));
        InterruptReply(self.reply)
    }
    fn send_interrupt_at_with_word(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        point: &Vec3,
        word: i32,
    ) -> InterruptReply {
        self.log.push(format!(
            "interrupt_at({}, {:#x}, {point:?}, {word})",
            player.0, interrupt.0
        ));
        InterruptReply(self.reply)
    }
    fn player_within_cylinder(&mut self, _: &Vec3, radius: i32, top: i32, bottom: i32) -> bool {
        self.log
            .push(format!("cylinder({radius}, {top}, {bottom})"));
        self.yes.contains("cylinder")
    }
    fn yaw_to_player(&mut self, _: ActorIndex) -> f32 {
        self.log.push("yaw_to_player".into());
        0.0
    }
    fn is_stable(&mut self, player: PlayerSlot) -> bool {
        self.answer("stable", player)
    }
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool {
        self.answer("noticeable", player)
    }
    fn is_present(&mut self, player: PlayerSlot) -> bool {
        self.answer("present", player)
    }
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId {
        self.log.push(format!("transformation({})", player.0));
        TransformationId(self.transformation)
    }
    fn has_transformation_in(&mut self, player: PlayerSlot, set: TransformationMask) -> bool {
        self.log
            .push(format!("has_transformation({}, {:#x})", player.0, set.0));
        self.yes.contains("van")
    }
    fn in_class_12(&mut self, player: PlayerSlot) -> bool {
        self.answer("class12", player)
    }
    fn in_class_13(&mut self, player: PlayerSlot) -> bool {
        self.answer("class13", player)
    }
    fn in_class_a(&mut self, player: PlayerSlot) -> bool {
        self.answer("class_a", player)
    }
    fn in_class_8(&mut self, player: PlayerSlot) -> bool {
        self.answer("class8", player)
    }
    fn in_climb_state(&mut self, player: PlayerSlot) -> bool {
        self.answer("climb", player)
    }
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool {
        self.answer("first_person", player)
    }
    fn stable_on_water_floor(&mut self, player: PlayerSlot) -> bool {
        self.answer("water_floor", player)
    }
    fn high_above_water(&mut self, player: PlayerSlot) -> bool {
        self.answer("high_above", player)
    }
    fn shoes_worn(&mut self, player: PlayerSlot) -> i32 {
        self.log.push(format!("shoes({})", player.0));
        0
    }
    fn medium_of(&mut self, player: PlayerSlot) -> i32 {
        self.log.push(format!("medium({})", player.0));
        self.medium
    }
    fn standing_on(&mut self, player: PlayerSlot) -> bool {
        self.answer("standing", player)
    }
    fn velocity_of(&mut self, player: PlayerSlot) -> Vec3 {
        self.log.push(format!("velocity({})", player.0));
        self.velocity
    }
    fn bounds_points_of(&mut self, player: PlayerSlot) -> (Vec3, Vec3) {
        self.log.push(format!("bounds({})", player.0));
        self.bounds
    }
    fn move_to(&mut self, player: PlayerSlot, position: &Vec3) {
        self.log
            .push(format!("move_to({}, {position:?})", player.0));
    }
    fn push_from_point(&mut self, player: PlayerSlot, kind: i32, point: &Vec3) -> bool {
        self.log
            .push(format!("push_from({}, {kind}, {point:?})", player.0));
        true
    }
    fn throw_from(&mut self, player: PlayerSlot, point: &Vec3) {
        self.log.push(format!("throw({}, {point:?})", player.0));
    }
    fn request_hurt_sound(&mut self, player: PlayerSlot, sound: i32) {
        self.log.push(format!("hurt({}, {sound})", player.0));
    }
    fn hit(&mut self, player: PlayerSlot, kind: i32, side: i32) -> bool {
        self.log.push(format!("hit({}, {kind}, {side})", player.0));
        self.yes.contains("hit")
    }
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool {
        self.log.push(format!(
            "sphere({}, {centre:?}, {height}, {radius})",
            player.0
        ));
        false
    }
    fn rumble(&mut self, player: PlayerSlot, start: f32, end: f32, duration: f32) {
        self.log
            .push(format!("rumble({}, {start}, {end}, {duration})", player.0));
    }
    fn floor_height_between(
        &mut self,
        _: &Vec3,
        above: f32,
        below: f32,
        _: SurfaceFlags,
    ) -> Option<f32> {
        self.log.push(format!("floor({above}, {below})"));
        self.floor
    }
    fn steam_burst(&mut self, _: ActorIndex, scale: f32) {
        self.log.push(format!("steam({scale})"));
    }
    fn play_script(&mut self, _: &Vec3, script: &[i16; 8]) {
        self.log.push(format!("script({})", script[0]));
    }
    fn add_duck(&mut self, category: u32) {
        self.log.push(format!("add_duck({category})"));
    }
    fn remove_duck(&mut self, category: u32) {
        self.log.push(format!("remove_duck({category})"));
    }
    fn set_duck_scale(&mut self, scale: f32) {
        self.log.push(format!("duck_scale({scale})"));
    }
    fn is_track_playing(&mut self, track: i32) -> bool {
        self.log.push(format!("playing({track})"));
        self.playing
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.log.push(format!("start_track({track})"));
    }
    fn fade_track(&mut self, track: i32, volume: i32, millis: i32) {
        self.log.push(format!("fade({track}, {volume}, {millis})"));
    }
    fn stop_track_at_zero(&mut self, track: i32) {
        self.log.push(format!("stop_track({track})"));
    }
}

fn block(world: &mut World, x: f32, y: f32, z: f32) {
    let mut local = ZoneLocal::of(world.actor());
    local.player_position = Vec3::new(x, y, z);
    local.store(world.actor());
}

#[test]
fn the_descriptor_holds_the_three_hooks_of_the_kind() {
    let info = zone_kind::<World>();
    assert_eq!(info.actor_id, ZONE_ACTOR);
    assert!(std::ptr::fn_addr_eq(
        info.update.expect("an update"),
        zone_update::<World> as fn(&mut World, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_remove.expect("a remove hook"),
        zone_removed::<World> as fn(&mut World, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.first_update.expect("a first update"),
        zone_first_update::<World> as fn(&mut World, ActorIndex)
    ));
}

#[test]
fn an_angle_is_clear_from_six_degrees_of_the_axes_and_seven_of_the_diagonals() {
    assert!(!angle_is_clear(5.0));
    assert!(!angle_is_clear(6.0 - f32::EPSILON * 8.0));
    assert!(angle_is_clear(6.5));
    assert!(!angle_is_clear(90.0 + 5.9));
    assert!(angle_is_clear(90.0 + 6.1));
    assert!(!angle_is_clear(360.0));
    assert!(!angle_is_clear(0.0));
    assert!(!angle_is_clear(45.0));
    assert!(!angle_is_clear(45.0 + 6.9));
    assert!(angle_is_clear(45.0 + 7.1));
    assert!(!angle_is_clear(315.0 - 6.9));
    assert!(angle_is_clear(315.0 - 7.1));
    assert!(!angle_is_clear(-45.0));
}

#[test]
fn the_nearest_clear_angle_is_searched_up_then_down_in_growing_odd_steps() {
    // 10 is clear itself, but the search starts one away.
    assert_eq!(nearest_clear_angle(9.0), 10.0);
    // 5 + 1 = 6 is just clear on the axis side (strictly less than 6 is refused).
    assert_eq!(nearest_clear_angle(5.0), 6.0);
    // 3 is refused, 4 and 2 too ... the first clear angle up is 6 (step 3), down -4 + ... is not clear.
    assert_eq!(nearest_clear_angle(3.0), 6.0);
    // Below the axis the downward step is tried second: -1 first (not clear), then 3 - 3 = 0 (no) ... 6.
    assert_eq!(nearest_clear_angle(-3.0), -6.0);
    // The angle itself is never returned.
    assert_eq!(nearest_clear_angle(20.0), 21.0);
}

#[test]
fn a_cooldown_zone_without_a_rule_stops_where_the_original_calls_a_null_pointer() {
    let mut world = World::new();
    world.set_mode(ZoneMode::HOT_FLOOR);
    let local = ZoneLocal {
        phase: PHASE_WAITING,
        ..ZoneLocal::of(world.actor())
    };
    local.store(world.actor());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cooldown_step(
            &mut world, ZONE
        )))
        .is_err()
    );
    let mut world = World::new();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| set_phase(
            &mut world,
            ZONE,
            PHASE_COOLING
        )))
        .is_err()
    );
}

#[test]
fn entering_the_modes_four_and_five_starts_their_rule() {
    for (mode, rule) in [
        (ZoneMode::HOT_FLOOR, CooldownRule::HotWaterFloor),
        (ZoneMode::HIGH_ABOVE_WATER, CooldownRule::HighAboveWater),
    ] {
        let mut world = World::new();
        world.set_mode(mode);
        world.actor().territory.0 |= 0xFE00_0000;
        enter_mode(&mut world, ZONE);
        let local = ZoneLocal::of(world.actor());
        assert_eq!(local.rule, Some(rule));
        assert_eq!(local.phase, PHASE_WAITING);
        assert_eq!(local.cooldown, 3.0);
        assert_eq!(local.timer, 0.0);
        assert_eq!(world.actor().territory.0 >> 25, 0, "the group is cleared");
    }
}

#[test]
fn the_cooldown_waits_then_counts_down_and_tests_again_at_exactly_zero() {
    let mut world = World::new();
    world.set_mode(ZoneMode::HOT_FLOOR);
    enter_mode(&mut world, ZONE);
    world.yes(&["water_floor", "hit"]);
    cooldown_step(&mut world, ZONE);
    let local = ZoneLocal::of(world.actor());
    assert_eq!(local.phase, PHASE_COOLING);
    assert_eq!(
        local.timer, 3.0,
        "the effect acted: the timer is the cooldown"
    );
    assert!(world.calls().contains(&"steam(1)"));
    // 3.0 - 0.5 per frame: five frames stay in phase 2 without a test, the sixth reaches 0.0.
    for _ in 0..5 {
        world.log.clear();
        cooldown_step(&mut world, ZONE);
        assert!(world.calls().is_empty(), "no query while counting");
    }
    assert_eq!(ZoneLocal::of(world.actor()).timer, 0.5);
    world.log.clear();
    cooldown_step(&mut world, ZONE);
    assert_eq!(
        ZoneLocal::of(world.actor()).timer,
        3.0,
        "tested again, acted again"
    );
    // The condition fails at the next zero: back to waiting.
    world.yes.remove("water_floor");
    for _ in 0..6 {
        cooldown_step(&mut world, ZONE);
    }
    assert_eq!(ZoneLocal::of(world.actor()).phase, PHASE_WAITING);
}

#[test]
fn a_van_or_a_player_of_class_12_or_13_does_not_start_the_cooldown() {
    for blocker in ["van", "class12", "class13"] {
        let mut world = World::new();
        world.set_mode(ZoneMode::HIGH_ABOVE_WATER);
        enter_mode(&mut world, ZONE);
        world.yes(&["high_above", blocker]);
        assert!(!cooldown_condition(&mut world, ZONE), "{blocker}");
    }
    let mut world = World::new();
    world.set_mode(ZoneMode::HIGH_ABOVE_WATER);
    enter_mode(&mut world, ZONE);
    world.yes(&["high_above"]);
    assert!(cooldown_condition(&mut world, ZONE));
    assert_eq!(
        world.calls(),
        [
            "main_player",
            "class12(2)",
            "class13(2)",
            "has_transformation(2, 0x8000)",
            "high_above(2)"
        ]
    );
}

#[test]
fn the_box_clamps_every_corner_and_pushes_back_from_the_side() {
    let mut world = World::new();
    world.set_mode(ZoneMode::BOX);
    world.bounds = (
        Vec3::new(-2000.0, -9999.0, -2000.0),
        Vec3::new(2000.0, 2000.0, 2000.0),
    );
    // The inset bounds: x and z from -800 to 800, y up to 800.
    block(&mut world, 5000.0, 5000.0, -5000.0);
    world.yes(&["first_person"]);
    keep_in_bounds(&mut world, ZONE, PLAYER);
    let clamped = ZoneLocal::of(world.actor()).player_position;
    assert_eq!(clamped, Vec3::new(800.0, 800.0, -800.0));
    // The push is +z (below the lower z) and -x (beyond the upper x), 100 long, taken from the position.
    let expected = format!(
        "push_from(2, 10, {:?})",
        Vec3::new(800.0 + 70.710_68, 800.0, -800.0 - 70.710_68)
    );
    let calls = world.calls();
    assert!(
        calls
            .iter()
            .any(|call| call.starts_with("push_from(2, 10, ")),
        "{calls:?} (like {expected})"
    );
    assert_eq!(
        calls.last().copied(),
        Some("move_to(2, Vec3 { x: 800.0, y: 800.0, z: -800.0 })")
    );
}

#[test]
fn the_box_does_nothing_for_a_player_inside_and_moves_one_above_only_at_the_top() {
    let mut world = World::new();
    world.bounds = (
        Vec3::new(-2000.0, -9999.0, -2000.0),
        Vec3::new(2000.0, 2000.0, 2000.0),
    );
    block(&mut world, 0.0, -5000.0, 0.0);
    keep_in_bounds(&mut world, ZONE, PLAYER);
    assert!(
        !world.calls().iter().any(|call| call.starts_with("move_to")),
        "the lower y has no bound"
    );
    block(&mut world, 0.0, 800.5, 0.0);
    keep_in_bounds(&mut world, ZONE, PLAYER);
    assert_eq!(ZoneLocal::of(world.actor()).player_position.y, 800.0);
    assert!(world.calls().iter().any(|call| call.starts_with("move_to")));
}

#[test]
fn the_cube_throws_from_its_top_over_the_player_on_the_nearer_axis() {
    let mut world = World::new();
    world.transformation = 0x0A;
    world.actor().position = Vec3::new(1000.0, 500.0, 1000.0);
    world.actor().behaviour.0 = 100 << 7;
    // Inside the cube, close to its +x face (the centre plus the radius is 1100).
    block(&mut world, 1090.0, 450.0, 1000.0);
    cube_throw(&mut world, ZONE);
    assert_eq!(
        world.calls(),
        [
            "main_player",
            "transformation(2)",
            "hurt(2, 0)",
            "throw(2, Vec3 { x: 1100.0, y: 600.0, z: 1000.0 })"
        ]
    );
    // Banjo-Kazooie is not thrown.
    let mut other = World::new();
    other.transformation = 1;
    other.actor().behaviour.0 = 100 << 7;
    cube_throw(&mut other, ZONE);
    assert_eq!(other.calls(), ["main_player", "transformation(2)"]);
}

#[test]
fn the_cube_has_faces_half_open_and_a_top_a_hundred_short() {
    let at = |x: f32, y: f32, z: f32| {
        let mut world = World::new();
        world.transformation = 0x0A;
        world.actor().position = Vec3::new(0.0, 0.0, 0.0);
        world.actor().behaviour.0 = 100 << 7;
        block(&mut world, x, y, z);
        cube_throw(&mut world, ZONE);
        world.calls().len() > 2
    };
    assert!(at(-100.0, -50.0, 0.0), "the lower x face is inside");
    assert!(!at(-100.1, -50.0, 0.0));
    assert!(!at(100.0, -50.0, 0.0), "the upper x face is outside");
    assert!(at(99.9, -50.0, 0.0));
    assert!(at(0.0, -100.0, 0.0));
    assert!(!at(0.0, -100.1, 0.0));
    assert!(at(0.0, -0.1, 0.0), "the top is at the radius less 100");
    assert!(!at(0.0, 0.0, 0.0));
    assert!(at(0.0, -50.0, -100.0));
    assert!(!at(0.0, -50.0, 100.0));
}

#[test]
fn the_ceiling_puts_a_higher_player_on_the_zones_height() {
    let mut world = World::new();
    world.actor().position.y = 300.0;
    block(&mut world, 1.0, 301.0, 2.0);
    ceiling(&mut world, ZONE);
    assert_eq!(
        ZoneLocal::of(world.actor()).player_position,
        Vec3::new(1.0, 300.0, 2.0)
    );
    assert_eq!(
        world.calls().last().copied(),
        Some("move_to(2, Vec3 { x: 1.0, y: 300.0, z: 2.0 })")
    );
    let mut level = World::new();
    level.actor().position.y = 300.0;
    block(&mut level, 1.0, 300.0, 2.0);
    ceiling(&mut level, ZONE);
    assert!(level.calls().is_empty());
}

#[test]
fn the_sink_restarts_its_timer_only_where_the_state_accepts() {
    let mut world = World::new();
    world.medium = SINK_MEDIUM;
    world.yes(&["stable"]);
    world.actor().timer = 0.25;
    sink(&mut world, ZONE);
    assert_eq!(world.actor().timer, 3.0);
    let mut refused = World::new();
    refused.medium = SINK_MEDIUM;
    refused.reply = InterruptReply::IGNORED.0;
    refused.yes(&["stable"]);
    sink(&mut refused, ZONE);
    assert_eq!(refused.actor().timer, 0.0);
    let mut running = World::new();
    running.actor().timer = 2.0;
    sink(&mut running, ZONE);
    assert_eq!(running.actor().timer, 1.5);
    assert!(running.calls().is_empty());
}

#[test]
fn the_music_ducks_once_and_fades_by_the_height_above_the_zone() {
    let mut world = World::new();
    world.actor().position.y = 100.0;
    world.position = Vec3::new(0.0, 1100.0, 0.0);
    music_by_height(&mut world, ZONE);
    assert_eq!(
        world.calls(),
        [
            "player_position",
            "add_duck(3)",
            "duck_scale(0.5)",
            "playing(74)",
            "start_track(74)",
            "fade(74, 10000, 2000)"
        ]
    );
    world.log.clear();
    world.playing = true;
    world.position = Vec3::new(0.0, 2100.0, 0.0);
    music_by_height(&mut world, ZONE);
    assert_eq!(
        world.calls(),
        [
            "player_position",
            "duck_scale(0)",
            "playing(74)",
            "fade(74, 20000, 2000)"
        ],
        "the duck is added once"
    );
    world.log.clear();
    world.position = Vec3::new(0.0, 100.0, 0.0);
    music_by_height(&mut world, ZONE);
    assert_eq!(
        world.calls(),
        [
            "player_position",
            "remove_duck(3)",
            "fade(74, 0, 2000)",
            "stop_track(74)"
        ]
    );
}

#[test]
fn the_music_ends_on_removal_only_in_mode_eleven() {
    let mut world = World::new();
    world.actor().lifecycle.0 = FLAG_20;
    world.set_mode(ZoneMode::KILL_PLANE);
    zone_removed(&mut world, ZONE);
    assert!(world.calls().is_empty());
    assert_ne!(world.actor().lifecycle.0 & FLAG_20, 0);
    world.set_mode(ZoneMode::MUSIC);
    zone_removed(&mut world, ZONE);
    assert_eq!(
        world.calls(),
        ["remove_duck(3)", "fade(74, 0, 2000)", "stop_track(74)"]
    );
    assert_eq!(world.actor().lifecycle.0 & FLAG_20, 0);
}

#[test]
fn the_kill_plane_voids_a_player_below_the_zones_height_inside_its_territory() {
    let mut world = World::new();
    world.actor().position.y = 100.0;
    block(&mut world, 0.0, 99.0, 0.0);
    kill_plane(&mut world, ZONE);
    assert_eq!(world.calls(), ["main_interrupt(0x91)"]);
    let mut level = World::new();
    level.actor().position.y = 100.0;
    block(&mut level, 0.0, 100.0, 0.0);
    kill_plane(&mut level, ZONE);
    assert!(level.calls().is_empty(), "at the height is not below");
    let mut zoned = World::new();
    zoned.actor().position.y = 100.0;
    zoned.actor().territory.set_territory_group(4);
    zoned.volume = -1;
    block(&mut zoned, 0.0, 99.0, 0.0);
    kill_plane(&mut zoned, ZONE);
    assert_eq!(zoned.calls(), ["territory_volume_at(4, 0)"]);
}

#[test]
fn the_first_update_sets_the_splash_flag_everywhere_but_in_chilli_billi() {
    for (map, set) in [(HP_CHILLI_BILLI.0, false), (0x100, true)] {
        let mut world = World::new();
        world.map = map;
        world.actor().rotation.y = 3.9;
        world.actor().position = Vec3::new(5.0, 6.0, 7.0);
        world.actor().lifecycle.0 = if set { 0 } else { FLAG_20 };
        world.set_mode(ZoneMode::HOT_WATER);
        zone_first_update(&mut world, ZONE);
        assert_eq!(world.actor().lifecycle.0 & FLAG_20 != 0, set);
        assert_eq!(world.actor().position, Vec3::new(0.0, 6.0, 0.0));
        assert_eq!(world.calls(), ["current_map", "start_state(3)"]);
    }
    let mut other = World::new();
    other.actor().rotation.y = 2.5;
    other.actor().lifecycle.0 = 0;
    zone_first_update(&mut other, ZONE);
    assert_eq!(
        other.actor().lifecycle.0,
        0,
        "other modes leave the flag alone"
    );
    assert_eq!(other.calls(), ["start_state(2)"]);
}

#[test]
fn the_update_does_nothing_without_a_main_player_and_for_modes_outside_one_to_twelve() {
    let mut world = World::new();
    world.present = false;
    world.set_mode(ZoneMode::SINK);
    zone_update(&mut world, ZONE);
    assert!(world.calls().is_empty());
    world.present = true;
    for mode in [0, 1, 13, 63] {
        world.set_mode(ZoneMode(mode));
        world.log.clear();
        zone_update(&mut world, ZONE);
        assert_eq!(world.calls(), ["player_position"], "mode {mode}");
    }
}

#[test]
fn the_sphere_pushes_only_in_the_first_person_family() {
    let mut world = World::new();
    world.actor().position = Vec3::new(1.0, 2.0, 3.0);
    world.actor().behaviour.0 = 250 << 7;
    sphere_push(&mut world, ZONE);
    assert_eq!(world.calls(), ["main_player", "first_person(2)"]);
    world.log.clear();
    world.yes(&["first_person"]);
    sphere_push(&mut world, ZONE);
    assert_eq!(
        world.calls().last().copied(),
        Some("sphere(2, Vec3 { x: 1.0, y: 2.0, z: 3.0 }, 0, 250)")
    );
}

#[test]
fn add_xz_moves_x_and_z_only() {
    assert_eq!(
        add_xz(Vec3::new(1.0, 2.0, 3.0), 10.0, -5.0),
        Vec3::new(11.0, 2.0, -2.0)
    );
}

#[test]
fn the_loader_reads_big_endian_floats_and_halfwords_in_order() {
    let mut centre = [0u8; 12];
    centre[..4].copy_from_slice(&1.234_567_9f32.to_be_bytes());
    centre[4..8].copy_from_slice(&(-2.345_678_9f32).to_be_bytes());
    centre[8..].copy_from_slice(&3.456_789f32.to_be_bytes());
    let mut origin = [0u8; 12];
    origin[4..8].copy_from_slice(&7.654_321f32.to_be_bytes());
    let mut scripts = [[0u8; 16]; 3];
    for (which, bytes) in scripts.iter_mut().enumerate() {
        for index in 0..8 {
            let value = (which as i16 + 1) * 1000 - index as i16 * 257;
            bytes[index * 2..index * 2 + 2].copy_from_slice(&value.to_be_bytes());
        }
    }
    let tables = load_zone_tables(&centre, &origin, [&scripts[0], &scripts[1], &scripts[2]]);
    assert_eq!(
        tables.hot_water_centre,
        Vec3::new(1.234_567_9, -2.345_678_9, 3.456_789)
    );
    assert_eq!(tables.ledge_origin, Vec3::new(0.0, 7.654_321, 0.0));
    for (which, script) in tables.scripts.iter().enumerate() {
        for (index, halfword) in script.iter().enumerate() {
            assert_eq!(*halfword, (which as i16 + 1) * 1000 - index as i16 * 257);
        }
    }
}

#[test]
fn the_box_leaves_a_player_exactly_on_its_bounds_alone() {
    let mut world = World::new();
    world.bounds = (
        Vec3::new(-2000.0, -9999.0, -2000.0),
        Vec3::new(2000.0, 2000.0, 2000.0),
    );
    block(&mut world, 800.0, 800.0, 800.0);
    keep_in_bounds(&mut world, ZONE, PLAYER);
    block(&mut world, -800.0, 800.0, -800.0);
    keep_in_bounds(&mut world, ZONE, PLAYER);
    let calls = world.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("push_from") || call.starts_with("move_to")),
        "{calls:?}"
    );
}

#[test]
fn the_floor_guard_tells_a_player_exactly_at_the_band_s_top_and_voids_one_at_the_height() {
    let mut world = World::new();
    world.actor().position.y = 100.0;
    world.yes(&["first_person"]);
    block(&mut world, 0.0, 300.0, 0.0);
    floor_guard(&mut world, ZONE, PLAYER);
    assert_eq!(world.calls().last().copied(), Some("interrupt(2, 0x18)"));
    let mut above = World::new();
    above.actor().position.y = 100.0;
    above.yes(&["first_person"]);
    block(&mut above, 0.0, 300.5, 0.0);
    floor_guard(&mut above, ZONE, PLAYER);
    assert!(
        !above
            .calls()
            .iter()
            .any(|call| call.starts_with("interrupt"))
    );
}

#[test]
fn the_cube_throws_a_player_on_its_centre_axis_to_the_top_corner() {
    let mut world = World::new();
    world.transformation = 0x0A;
    world.actor().position = Vec3::new(1000.0, 500.0, 1000.0);
    world.actor().behaviour.0 = 100 << 7;
    block(&mut world, 1000.0, 450.0, 1000.0);
    cube_throw(&mut world, ZONE);
    assert_eq!(
        world.calls().last().copied(),
        Some("throw(2, Vec3 { x: 1000.0, y: 600.0, z: 1100.0 })")
    );
}

fn ledge_world(floor: Option<f32>) -> World {
    static TABLE: std::sync::Once = std::sync::Once::new();
    TABLE.call_once(|| {
        let words: Vec<u32> = (0..bt_core::math::trig::SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| {
                        (k as f32 * std::f32::consts::TAU
                            / bt_core::math::trig::SINE_TABLE_LEN as f32)
                            .sin()
                    })
                    .to_bits()
            })
            .collect();
        bt_core::math::trig::SineTable::from_words(&words)
            .expect("2048 words")
            .install();
    });
    let mut world = World::new();
    world.parity = 1;
    world.medium = 0x14;
    world.floor = floor;
    world.yes(&["noticeable", "present", "stable"]);
    world
}

#[test]
fn the_ledge_launch_accepts_a_floor_only_strictly_inside_its_window() {
    let target = |floor: Option<f32>| {
        let mut world = ledge_world(floor);
        ledge_launch(&mut world, ZONE);
        world
            .calls()
            .last()
            .copied()
            .unwrap_or_default()
            .to_string()
    };
    let none = target(None);
    assert!(none.starts_with("interrupt_at("), "{none}");
    assert_eq!(target(Some(-2980.0)), none);
    assert_eq!(target(Some(-3020.0)), none);
    assert_ne!(target(Some(-2981.0)), none);
    assert_ne!(target(Some(-3019.0)), none);
}

#[test]
fn the_kind_is_actor_0x14d_and_mode_one_is_nothing() {
    assert_eq!(zone_kind::<World>().actor_id, ActorId(0x14D));
    assert_eq!(ZoneMode::NOTHING, ZoneMode(1));
    assert_eq!(ZoneMode::SPHERE_PUSH, ZoneMode(12));
}

#[test]
fn the_local_block_keeps_its_phase_in_the_byte_at_0x30() {
    let mut world = World::new();
    let local = ZoneLocal {
        phase: 2,
        ..ZoneLocal::of(world.actor())
    };
    local.store(world.actor());
    // The block starts at +0x18: the phase byte is at +0x30, the word after the cooldown (+0x2C).
    assert_eq!(world.actor().local_raw()[0x18], 2);
    assert_eq!(world.actor().local_raw()[0x19], 0);
    assert_eq!(ZoneLocal::of(world.actor()).phase, 2);
}
