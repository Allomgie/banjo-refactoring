//! Unit tests of the weather kinds and the appear effect (wave 4d, part B): the descriptors' hooks and
//! ids, the order of the calls, the decisions between two calls of one stub and the panics that the
//! oracle's stubs (which answer every call alike) cannot tell apart.

use super::ambient_kit::AmbientRandom;
use super::ambient_kit_test_world::install_sine_table;
use super::appear_fx::{
    APPEAR_FX, AppearBlocks, AppearData, AppearFlags, AppearFx, AppearKind, AppearParticle,
    AppearRow, AppearServices, AppearSound, AppearSprite, add_appear_particle, appear_effect,
    appear_effect_later, appear_effect_now, appear_fx_entry, appear_fx_first_update,
    appear_fx_on_message, draw_appear_fx, release_ducked_track, update_appear_fx,
};
use super::weather::{
    WEATHER_FALLING, WEATHER_LEAVES, WEATHER_NONE, WEATHER_RAIN, ZoneCondition, ZoneRow,
    ZoneWeatherData, ZoneWeatherServices, always, clear_weather_when_ready, player_x_above,
    player_z_above, player_z_below, start_weather_when_ready, switch_weather, update_zone_weather,
    weather_clearer_entry, weather_on_message, weather_starter_entry, zone_weather_entry_204,
    zone_weather_entry_205, zone_weather_entry_206, zone_weather_entry_207, zone_weather_entry_208,
    zone_weather_entry_209,
};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::deferred::{DeferredCalls, float_word, marker_word};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld, Framework};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use std::collections::VecDeque;
use std::ptr::fn_addr_eq;

/// The actor of the tests (the effect, or the zone controller).
const ACTOR: ActorIndex = ActorIndex(0);
/// The target of the appear effect.
const TARGET: ActorIndex = ActorIndex(1);

/// One world for both: two actors, the services logged by name.
struct World {
    framework: Framework,
    deferred: DeferredCalls<World>,
    log: Vec<String>,
    player: Vec3,
    ready: bool,
    rows: Vec<ZoneRow>,
    fx: AppearFx,
    link_valid: bool,
    linked: Vec3,
    parity: i32,
    delta: f32,
    floats: VecDeque<f32>,
    ints: VecDeque<i32>,
    radius: f32,
    kinds: Vec<AppearRow>,
}

impl World {
    fn new() -> World {
        install_sine_table();
        let mut deferred = DeferredCalls::default();
        deferred.allocate();
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default(), Actor::default()]),
                ..Framework::default()
            },
            deferred,
            log: Vec::new(),
            player: Vec3::ZERO,
            ready: false,
            rows: (0..6)
                .map(|k| ZoneRow {
                    state: WEATHER_LEAVES + k % 3,
                    rain_option: k % 2 == 0,
                    condition: ZoneCondition::Always,
                })
                .collect(),
            fx: AppearFx::default(),
            link_valid: false,
            linked: Vec3::ZERO,
            parity: 1,
            delta: 0.5,
            floats: VecDeque::new(),
            ints: VecDeque::new(),
            radius: 100.0,
            kinds: (0..4)
                .map(|k| AppearRow {
                    sprite: 10 + k,
                    scale_bits: (1.0 + k as f32).to_bits(),
                })
                .collect(),
        }
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ACTOR)
    }

    fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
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

impl DeferredWorld for World {
    fn deferred(&self) -> &DeferredCalls<Self> {
        &self.deferred
    }
    fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
        &mut self.deferred
    }
}

impl ZoneWeatherData for World {
    fn zone_row(&self, index: usize) -> Option<ZoneRow> {
        self.rows.get(index).copied()
    }
}

impl ZoneWeatherServices for World {
    fn player_position(&mut self) -> Vec3 {
        self.player
    }
    fn ensure_leaves(&mut self) -> i32 {
        self.log.push("ensure_leaves".into());
        11
    }
    fn start_leaves(&mut self, handle: i32) {
        self.log.push(format!("start_leaves {handle}"));
    }
    fn stop_leaves(&mut self, handle: i32) {
        self.log.push(format!("stop_leaves {handle}"));
    }
    fn ensure_rain(&mut self) -> i32 {
        self.log.push("ensure_rain".into());
        22
    }
    fn start_rain(&mut self, handle: i32) {
        self.log.push(format!("start_rain {handle}"));
    }
    fn start_rain_cycle(&mut self, handle: i32, a: f32, b: f32, c: f32, d: f32) {
        self.log
            .push(format!("rain_cycle {handle} {a} {b} {c} {d}"));
    }
    fn stop_rain(&mut self, handle: i32) {
        self.log.push(format!("stop_rain {handle}"));
    }
    fn allocate_falling(&mut self) {
        self.log.push("allocate_falling".into());
    }
    fn start_falling(&mut self) {
        self.log.push("start_falling".into());
    }
    fn stop_falling(&mut self) {
        self.log.push("stop_falling".into());
    }
    fn weather_ready(&mut self) -> bool {
        self.ready
    }
    fn start_weather(&mut self) {
        self.log.push("start_weather".into());
    }
    fn clear_weather(&mut self) {
        self.log.push("clear_weather".into());
    }
}

impl AmbientRandom for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn random_float(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("random_float {low} {high}"));
        self.floats.pop_front().expect("a scripted float")
    }
    fn random_int(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("random_int {low} {high}"));
        self.ints.pop_front().expect("a scripted int")
    }
    fn random_unit(&mut self) -> f32 {
        unreachable!("the appear effect draws no unit float")
    }
    fn chance(&mut self, probability: f32) -> bool {
        self.log.push(format!("chance {probability}"));
        false
    }
}

impl AppearBlocks for World {
    fn appear_fx(&mut self, _: ActorIndex) -> &mut AppearFx {
        &mut self.fx
    }
    fn create_appear_fx(&mut self, _: ActorIndex, capacity: usize) {
        self.log.push(format!("create_block {capacity}"));
        self.fx = AppearFx::default();
    }
}

impl AppearData for World {
    fn appear_row(&self, kind: usize) -> Option<AppearRow> {
        self.kinds.get(kind).copied()
    }
}

impl AppearServices for World {
    fn frame_parity(&mut self, divisor: i32) -> i32 {
        self.log.push(format!("parity {divisor}"));
        self.parity
    }
    fn fade_track(&mut self, track: i32, volume: i32, millis: i32) {
        self.log
            .push(format!("fade_track {track} {volume} {millis}"));
    }
    fn stop_track_at_zero(&mut self, track: i32) {
        self.log.push(format!("stop_track {track}"));
    }
    fn start_track_at(&mut self, track: i32) {
        self.log.push(format!("start_track {track}"));
    }
    fn start_state(&mut self, _: ActorIndex, state: i32) {
        self.log.push(format!("start_state {state}"));
    }
    fn remove_actor(&mut self, _: ActorIndex) {
        self.log.push("remove_actor".into());
    }
    fn link_init(&mut self, _: ActorIndex) {
        self.log.push("link_init".into());
    }
    fn link_to(&mut self, _: ActorIndex, target: ActorIndex) {
        self.log.push(format!("link_to {}", target.0));
    }
    fn link_valid(&mut self, _: ActorIndex) -> bool {
        self.log.push("link_valid".into());
        self.link_valid
    }
    fn link_refresh(&mut self, _: ActorIndex) {
        self.log.push("link_refresh".into());
    }
    fn linked_position(&mut self, _: ActorIndex) -> Vec3 {
        self.linked
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log.push(format!("actor_of_marker {}", marker.0));
        TARGET
    }
    fn spawn_at_target(&mut self, actor_id: u16, _: ActorIndex) -> Option<ActorIndex> {
        self.log.push(format!("spawn {actor_id:#x}"));
        Some(ACTOR)
    }
    fn actor_radius(&mut self, _: ActorIndex) -> f32 {
        self.radius
    }
    fn set_actor_scale(&mut self, _: ActorIndex, scale: f32) {
        self.log.push(format!("scale {scale}"));
    }
    fn play_appear_sound(&mut self, _: ActorIndex, _: &Vec3, _: AppearSound) {
        self.log.push("sound".into());
    }
    fn fade_in(&mut self, _: ActorIndex) {
        self.log.push("fade_in".into());
    }
    fn sprite_of(&mut self, sprite_id: i32) -> AppearSprite {
        self.log.push(format!("sprite {sprite_id}"));
        AppearSprite(7)
    }
    fn set_combine_mode(&mut self, mode: u32) {
        self.log.push(format!("combine {mode}"));
    }
    fn begin_batch(&mut self, _: &mut DisplayList, _: AppearSprite) {
        self.log.push("begin".into());
    }
    fn set_keep_small(&mut self, keep: u32) {
        self.log.push(format!("keep_small {keep}"));
    }
    fn set_roll(&mut self, roll: f32) {
        self.log.push(format!("roll {roll}"));
    }
    fn draw_billboard(
        &mut self,
        _: &mut DisplayList,
        frame: i32,
        _: &Vec3,
        size: &Vec3,
        alpha: i32,
    ) {
        self.log
            .push(format!("billboard {frame} {} {alpha}", size.x));
    }
    fn end_batch(&mut self, _: &mut DisplayList) {
        self.log.push("end".into());
    }
}

/// Whether `info`'s hooks are those of the zone controller kind.
fn is_zone_info(info: &ActorInfo<World>, id: u16) -> bool {
    info.actor_id.0 == id
        && fn_addr_eq(
            info.update.expect("update"),
            update_zone_weather::<World> as fn(&mut World, _),
        )
        && fn_addr_eq(
            info.on_message.expect("message"),
            weather_on_message::<World> as fn(&mut World, _, _, _) -> i32,
        )
}

#[test]
fn the_zone_controllers_have_their_ids_and_hooks() {
    assert!(is_zone_info(&zone_weather_entry_204::<World>(), 0x204));
    assert!(is_zone_info(&zone_weather_entry_205::<World>(), 0x205));
    assert!(is_zone_info(&zone_weather_entry_206::<World>(), 0x206));
    assert!(is_zone_info(&zone_weather_entry_207::<World>(), 0x207));
    assert!(is_zone_info(&zone_weather_entry_208::<World>(), 0x208));
    assert!(is_zone_info(&zone_weather_entry_209::<World>(), 0x209));
}

#[test]
fn the_starter_and_the_clearer_have_their_ids_and_hooks() {
    let starter = weather_starter_entry::<World>();
    assert_eq!(starter.actor_id.0, 0x20A);
    assert!(fn_addr_eq(
        starter.update.expect("update"),
        start_weather_when_ready::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        starter.on_message.expect("message"),
        weather_on_message::<World> as fn(&mut World, _, _, _) -> i32
    ));
    let clearer = weather_clearer_entry::<World>();
    assert_eq!(clearer.actor_id.0, 0x20B);
    assert!(fn_addr_eq(
        clearer.update.expect("update"),
        clear_weather_when_ready::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        clearer.on_message.expect("message"),
        weather_on_message::<World> as fn(&mut World, _, _, _) -> i32
    ));
}

#[test]
fn the_conditions_are_strict_at_seventeen_hundred() {
    let mut world = World::new();
    assert!(always(&mut world, ACTOR));
    for (z, below, above) in [
        (-1700.0, false, false),
        (-1700.5, true, false),
        (1700.0, false, false),
        (1700.5, false, true),
    ] {
        world.player = Vec3::new(0.0, 0.0, z);
        assert_eq!(player_z_below(&mut world, ACTOR), below, "z {z}");
        assert_eq!(player_z_above(&mut world, ACTOR), above, "z {z}");
    }
    for (x, above) in [(1700.0, false), (1700.5, true), (-1700.5, false)] {
        world.player = Vec3::new(x, 0.0, 0.0);
        assert_eq!(player_x_above(&mut world, ACTOR), above, "x {x}");
    }
}

#[test]
fn a_switch_runs_the_leaves_then_the_rain_then_the_falling_in_that_order() {
    let mut world = World::new();
    world.actor().ids.set_actor_id(ActorId(0x204));
    world
        .actor()
        .territory
        .set_kind_state(WEATHER_LEAVES as u32);
    switch_weather(&mut world, ACTOR, WEATHER_RAIN);
    assert_eq!(
        world.calls(),
        [
            "ensure_leaves",
            "stop_leaves 11",
            "ensure_rain",
            "start_rain 22",
            "rain_cycle 22 5 30 5 30"
        ]
    );
    assert_eq!(world.actor().territory.kind_state() as i32, WEATHER_RAIN);
    world.log.clear();
    switch_weather(&mut world, ACTOR, WEATHER_LEAVES);
    assert_eq!(
        world.calls(),
        [
            "ensure_leaves",
            "start_leaves 11",
            "ensure_rain",
            "stop_rain 22"
        ]
    );
}

#[test]
fn the_rain_gets_its_cycle_only_where_the_row_has_the_option() {
    for (id, cycle) in [(0x204, true), (0x205, false)] {
        let mut world = World::new();
        world.actor().ids.set_actor_id(ActorId(id));
        world.actor().territory.set_kind_state(WEATHER_NONE as u32);
        switch_weather(&mut world, ACTOR, WEATHER_RAIN);
        assert_eq!(
            world.calls().iter().any(|c| c.starts_with("rain_cycle")),
            cycle,
            "{id:#x}"
        );
    }
}

#[test]
fn the_falling_particles_start_and_stop_with_their_emitter_made() {
    let mut world = World::new();
    world
        .actor()
        .territory
        .set_kind_state(WEATHER_FALLING as u32);
    switch_weather(&mut world, ACTOR, WEATHER_NONE);
    assert_eq!(world.calls(), ["allocate_falling", "stop_falling"]);
    let mut world = World::new();
    world.actor().territory.set_kind_state(WEATHER_NONE as u32);
    switch_weather(&mut world, ACTOR, WEATHER_FALLING);
    assert_eq!(world.calls(), ["allocate_falling", "start_falling"]);
}

#[test]
fn a_zone_starts_when_idle_and_inside_and_stops_when_on_and_outside() {
    let mut world = World::new();
    world.actor().ids.set_actor_id(ActorId(0x204));
    world.actor().territory.set_kind_state(WEATHER_NONE as u32);
    update_zone_weather(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state() as i32, WEATHER_LEAVES);
    world.rows[0].condition = ZoneCondition::PlayerZBelow;
    world.log.clear();
    update_zone_weather(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state() as i32, WEATHER_NONE);
    world.log.clear();
    update_zone_weather(&mut world, ACTOR);
    assert!(world.log.is_empty(), "idle and outside: nothing");
}

#[test]
#[should_panic(expected = "weather zone row outside the table")]
fn a_zone_controller_past_the_table_panics() {
    let mut world = World::new();
    world.actor().ids.set_actor_id(ActorId(0x20A));
    update_zone_weather(&mut world, ACTOR);
}

#[test]
fn the_starter_and_the_clearer_wait_for_the_game() {
    for ready in [false, true] {
        let mut world = World::new();
        world.ready = ready;
        start_weather_when_ready(&mut world, ACTOR);
        clear_weather_when_ready(&mut world, ACTOR);
        let expected: &[&str] = if ready {
            &["start_weather", "clear_weather"]
        } else {
            &[]
        };
        assert_eq!(world.calls(), expected);
    }
}

#[test]
fn only_the_activation_message_switches_the_weather_off() {
    let mut world = World::new();
    world.actor().ids.set_actor_id(ActorId(0x204));
    world
        .actor()
        .territory
        .set_kind_state(WEATHER_LEAVES as u32);
    assert_eq!(weather_on_message(&mut world, ACTOR, Message(0x94), 0), 0);
    assert_eq!(world.actor().territory.kind_state() as i32, WEATHER_LEAVES);
    assert_eq!(
        weather_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(world.actor().territory.kind_state() as i32, WEATHER_NONE);
}

#[test]
fn the_appear_effects_descriptor_names_its_hooks() {
    let info = appear_fx_entry::<World>();
    assert_eq!(info.actor_id, APPEAR_FX);
    assert_eq!(APPEAR_FX.0, 0x3D9);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        update_appear_fx::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.draw.expect("draw"),
        draw_appear_fx::<World> as fn(&mut World, _, &mut DisplayList)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("remove"),
        release_ducked_track::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        appear_fx_first_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.on_message.expect("message"),
        appear_fx_on_message::<World> as fn(&mut World, _, _, _) -> i32
    ));
}

#[test]
fn an_appear_effect_is_queued_with_the_start_as_its_hook_and_four_words() {
    let mut world = World::new();
    world.framework.actors.get_mut(TARGET).marker = Some(MarkerId(5));
    appear_effect(&mut world, TARGET, AppearFlags(0x2A), AppearKind(2), 1.5);
    assert_eq!(world.deferred.count, 1);
    let call = world.deferred.calls.as_ref().expect("block")[0];
    assert!(fn_addr_eq(
        call.hook.expect("hook"),
        appear_effect_later::<World> as fn(&mut World, &[u32])
    ));
    assert_eq!(call.count, 4);
    assert_eq!(
        call.words[..4],
        [marker_word(MarkerId(5)), 0x2A, 2, float_word(1.5)]
    );
    assert!(world.log.is_empty(), "nothing runs before the flush");
}

#[test]
#[should_panic(expected = "appear effect: the target has no marker")]
fn an_appear_effect_needs_a_target_with_a_marker() {
    let mut world = World::new();
    appear_effect(&mut world, TARGET, AppearFlags(0), AppearKind(0), 1.0);
}

#[test]
#[should_panic(expected = "appear effect: the target has no marker")]
fn an_immediate_appear_effect_needs_a_target_with_a_marker() {
    let mut world = World::new();
    appear_effect_now(&mut world, TARGET, AppearFlags(0), AppearKind(0), 1.0);
}

#[test]
#[should_panic(expected = "an appear effect start has four words, not 3")]
fn the_start_takes_four_words() {
    let mut world = World::new();
    appear_effect_later(&mut world, &[1, 2, 3]);
}

#[test]
#[should_panic(expected = "appear effect kind outside the table")]
fn the_start_of_a_kind_past_the_table_panics() {
    let mut world = World::new();
    appear_effect_later(
        &mut world,
        &[marker_word(MarkerId(1)), 0, 4, float_word(1.0)],
    );
}

/// The log of a start with `flags` of a target with the model heights and scale given.
fn start(flags: u32, top: i16, bottom: i16, scale: f32, kind: u32) -> World {
    let mut world = World::new();
    let target = world.framework.actors.get_mut(TARGET);
    (target.model_max_y, target.model_min_y, target.scale) = (top, bottom, scale);
    appear_effect_later(
        &mut world,
        &[marker_word(MarkerId(1)), flags, kind, float_word(2.0)],
    );
    world
}

#[test]
fn the_start_sizes_the_effect_from_the_target() {
    let world = start(0, 100, -30, 2.0, 3);
    let fx = &world.fx;
    // radius (100 + 20) * 2; the top 200; the bottom -60; count remap(260, 0..500, 15..40) = 28.
    assert_eq!(
        (fx.radius, fx.radius_again, fx.cull_radius),
        (240, 240, 640)
    );
    assert_eq!(
        (fx.max_y, fx.min_y, fx.capacity, fx.alpha),
        (200, -60, 28, 255)
    );
    assert_eq!((fx.flags, fx.kind, fx.ducked), (0, 3, false));
    assert_eq!(world.framework.actors.get(ACTOR).timer, 3.0);
    assert_eq!(
        world.calls(),
        [
            "actor_of_marker 1",
            "spawn 0x3d9",
            "create_block 28",
            "link_init",
            "scale 4"
        ]
    );
}

#[test]
fn the_start_keeps_the_heights_beyond_fifty_and_zero() {
    let world = start(0, 10, 30, 1.0, 0);
    assert_eq!((world.fx.max_y, world.fx.min_y), (50, 0));
    assert_eq!(world.fx.capacity, 17);
}

#[test]
fn each_start_flag_does_its_own_thing_in_order() {
    let all = start(0x2 | 0x4 | 0x8 | 0x20, 100, -30, 2.0, 0);
    assert_eq!(
        all.calls()[all.calls().len() - 4..],
        ["sound", "start_track 16", "link_to 1", "fade_in"]
    );
    for (flag, call) in [
        (0x2, "sound"),
        (0x4, "start_track 16"),
        (0x8, "link_to 1"),
        (0x20, "fade_in"),
    ] {
        let world = start(flag, 100, -30, 2.0, 0);
        let calls = world.calls();
        assert_eq!(calls[calls.len() - 1], call, "flag {flag:#x}");
        assert_eq!(calls.len(), 6, "flag {flag:#x}");
    }
    assert_eq!(
        start(0x10, 100, -30, 2.0, 0).calls().len(),
        5,
        "flag 0x10 only changes the draw"
    );
}

#[test]
fn a_sparkle_is_added_only_where_there_is_room_and_by_seven_draws_in_order() {
    let mut world = World::new();
    world.fx.capacity = 1;
    world.fx.max_y = 200;
    world.fx.min_y = -50;
    world.floats.extend([100.7, 1.0, 1.1, 90.0]);
    world.ints.extend([300, -5]);
    add_appear_particle(&mut world, ACTOR);
    assert_eq!(
        world.calls(),
        [
            "random_float 0 359",
            "random_int 250 350",
            "random_float 0.8 1.2",
            "chance 0.5",
            "random_float 0.8 1.4",
            "random_float 0 360",
            "random_int -200 200"
        ]
    );
    let p = world.fx.particles[0];
    // rise factor remap(250, 0..500, 30..350) = 190; 1.0 * 190.
    assert_eq!(
        (
            p.angle,
            p.orbit_speed,
            p.rise_speed,
            p.frame,
            p.height,
            p.spin_speed
        ),
        (100, 300, 190, 0, -50, -5)
    );
    world.log.clear();
    add_appear_particle(&mut world, ACTOR);
    assert!(world.log.is_empty(), "no room: no draw");
    assert_eq!(world.fx.particles.len(), 1);
}

#[test]
fn the_message_hook_refreshes_the_link_only_for_the_activation() {
    let mut world = World::new();
    assert_eq!(appear_fx_on_message(&mut world, ACTOR, Message(0x94), 0), 0);
    assert!(world.log.is_empty());
    assert_eq!(
        appear_fx_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(world.calls(), ["link_refresh"]);
}

#[test]
fn a_ducked_track_is_released_on_removal_and_only_then() {
    let mut world = World::new();
    release_ducked_track(&mut world, ACTOR);
    assert!(world.log.is_empty());
    world.fx.ducked = true;
    release_ducked_track(&mut world, ACTOR);
    assert_eq!(world.calls(), ["fade_track 28 0 500", "stop_track 28"]);
    assert!(!world.fx.ducked);
}

#[test]
fn the_draw_marks_the_actor_and_draws_nothing_without_sparkles() {
    let mut world = World::new();
    draw_appear_fx(&mut world, ACTOR, &mut DisplayList::default());
    assert!(world.actor().activity.drawn_this_frame());
    assert!(world.log.is_empty());
}

#[test]
fn the_draw_batches_the_sprite_of_the_kind() {
    let mut world = World::new();
    world.fx.kind = 2;
    world.fx.alpha = 200;
    world.fx.particles = vec![
        AppearParticle {
            frame: 1,
            scale: 0.5,
            ..AppearParticle::default()
        },
        AppearParticle {
            frame: 3,
            scale: 2.0,
            roll: 9.0,
            ..AppearParticle::default()
        },
    ];
    world.actor().scale = 2.0;
    draw_appear_fx(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(
        world.calls(),
        [
            "sprite 12",
            "combine 1",
            "begin",
            "keep_small 1",
            "roll 0",
            "billboard 1 1 200",
            "roll 9",
            "billboard 3 4 200",
            "end"
        ]
    );
    world.fx.flags = 0x10;
    world.log.clear();
    draw_appear_fx(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.calls()[1], "combine 0");
}

#[test]
#[should_panic(expected = "appear effect kind outside the table")]
fn the_draw_of_a_kind_past_the_table_panics() {
    let mut world = World::new();
    world.fx.kind = 4;
    world.fx.particles = vec![AppearParticle::default()];
    draw_appear_fx(&mut world, ACTOR, &mut DisplayList::default());
}

#[test]
#[should_panic(expected = "appear effect kind outside the table")]
fn the_start_of_kind_four_panics_even_where_the_world_has_a_fifth_row() {
    let mut world = World::new();
    world.kinds.push(AppearRow {
        sprite: 99,
        scale_bits: 0,
    });
    appear_effect_later(
        &mut world,
        &[marker_word(MarkerId(1)), 0, 4, float_word(1.0)],
    );
}

#[test]
fn the_start_of_kind_three_takes_the_last_row() {
    let world = start(0, 100, -30, 2.0, 3);
    assert_eq!(world.fx.kind, 3);
}

#[test]
fn a_negative_capacity_has_no_room_for_a_sparkle() {
    let mut world = World::new();
    world.fx.capacity = -1;
    add_appear_particle(&mut world, ACTOR);
    assert!(world.log.is_empty());
    assert!(world.fx.particles.is_empty());
    world.fx.capacity = 0;
    add_appear_particle(&mut world, ACTOR);
    assert!(world.log.is_empty(), "capacity 0: no room either");
}
