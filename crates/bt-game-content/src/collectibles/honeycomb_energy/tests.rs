//! Tests of the honeycomb energy kinds in a world that records the calls (the nests' test world, with the honey's
//! services too): the branches the oracle does not reach with its cases (the exact boundaries of the states' timers,
//! the order of the services of a touch, the cap's choice of the oldest drop, the roll's redraw) and the direct calls
//! of the kit the oracle cannot run (rule 20).

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::float_of_word;
use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::{ActorId, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{AssetRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actor, Actors};
use bt_game_core::world::manager::LevelId;
use bt_render::gfx::display_list::DisplayList;

use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};

use super::shared::HoneyServices;
use super::{
    BIG_HONEY_DROP, HONEY_DROP, HoneyDrop, HoneycombEnergyData, PLACED_HONEYCOMB,
    big_honey_drop_entry, cap, collect, count_up, enter, first_update, honey_drop_entry,
    honey_kinds, lifetime_over, on_message, on_remove, placed_honeycomb_entry, roll,
    step_for_level, tick, twinkle, update,
};
use crate::collectibles::nests::tests::{A, TOUCHER_WORD, World};
use crate::kind::{local, local_mut};

impl HoneyServices for World {
    fn frame_count(&mut self) -> i32 {
        self.log("frame_count".into());
        self.frames
    }
    fn current_level(&mut self) -> LevelId {
        self.level
    }
    fn next_int_in(&mut self, low: i32, high: i32) -> i32 {
        self.log(format!("next_int_in {low} {high}"));
        self.integers.pop_front().expect("a drawn integer")
    }
    fn reset_activity_radius(&mut self, _: ActorIndex, everywhere: bool) {
        self.log(format!("reset_activity_radius {everywhere}"));
    }
    fn refill_health(&mut self) {
        self.log("refill_health".into());
    }
    fn shown_health(&mut self) -> i32 {
        self.health
    }
    fn max_health(&mut self) -> i32 {
        self.max_health
    }
    fn set_shown_health(&mut self, health: i32) {
        self.log(format!("set_shown_health {health}"));
        self.health = health;
    }
    fn show_health_display(&mut self, show: bool) {
        self.log(format!("show_health_display {show}"));
    }
    fn set_main_control_lock(&mut self, lock: i32) {
        self.log(format!("set_main_control_lock {lock}"));
    }
    fn skip_allowed(&mut self) -> bool {
        self.skip
    }
    fn hold_frames(&mut self, pad: i32, button: i32) -> i32 {
        self.log(format!("hold_frames {pad} {button}"));
        self.pad_held
    }
    fn start_timer(&mut self, slot: i32, time: f32, display: i32) {
        self.log(format!("start_timer {slot} {time} {display}"));
    }
    fn enable_timer(&mut self, slot: i32, enable: bool) {
        self.log(format!("enable_timer {slot} {enable}"));
    }
    fn timer_expired(&mut self, slot: i32) -> bool {
        self.log(format!("timer_expired {slot}"));
        self.hud_time
    }
    fn set_hud_extra(&mut self, slot: i32, option: i32) {
        self.log(format!("set_hud_extra {slot} {option}"));
    }
    fn play_with_pitch_and_volume(&mut self, sound: i32, pitch: f32, volume: i32) {
        self.log(format!(
            "play_with_pitch_and_volume {sound:#x} {pitch} {volume:#x}"
        ));
    }
    fn set_default_pitch(&mut self, pitch: f32) {
        self.log(format!("set_default_pitch {pitch}"));
    }
    fn player_within(&mut self, _: &Vec3, radius: u32) -> bool {
        self.log(format!("player_within {radius}"));
        self.near
    }
    fn map_has(&mut self, option: i32) -> bool {
        self.log(format!("map_has {option}"));
        self.map_option
    }
    fn bone_position(&mut self, _: ActorIndex, bone: i32) -> Option<Vec3> {
        self.log(format!("bone_position {bone}"));
        self.bone
    }
    fn update_loop_sound(
        &mut self,
        _: ActorIndex,
        _: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool {
        self.log(format!("update_loop_sound {enable} {}", sound.0));
        true
    }
    fn acquire_shared(&mut self, animation: SharedAnimation) {
        self.log(format!("acquire_shared {}", animation.0));
    }
    fn release_shared(&mut self, animation: SharedAnimation) {
        self.log(format!("release_shared {}", animation.0));
    }
    fn apply_shared(&mut self, _: ActorIndex, animation: SharedAnimation, model: AssetRef) {
        self.log(format!("apply_shared {} {}", animation.0, model.0));
    }
    fn set_part_selector(&mut self, part: i32, value: i32) {
        self.log(format!("set_part_selector {part} {value}"));
    }
    fn draw_with_message_setup(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.log("draw_with_message_setup".into());
    }
    fn follow_path(&mut self, _: ActorIndex) {
        self.log("follow_path".into());
    }
}

/// Installs the zero sine table the other kinds' tests use (the twinkles' direction is not what these tests check).
fn install_sine_table() {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
}

const TICK_SOUND: SoundScriptRef = SoundScriptRef(7);
const LOOP_SOUND: SoundScriptRef = SoundScriptRef(8);

/// The marker kinds of the three kinds.
const PLACED_MARKER: u32 = 0x55;
const ROLL_MARKER: u32 = 0x22B;
const COUNT_MARKER: u32 = 0x22C;

/// A honey kind of a marker kind in a state, at (10, 0, 0).
fn honey(id: ActorId, marker_kind: u32, state: u32) -> World {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        position: Vec3::new(10.0, 0.0, 0.0),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.ids.set_actor_id(id);
    actor.territory.set_kind_state(state);
    let mut world = World::new(actor);
    world.set_marker_kind(marker_kind);
    world.content.collectibles.honeycomb_energy = HoneycombEnergyData {
        found_ids: [PLACED_HONEYCOMB, HONEY_DROP, BIG_HONEY_DROP],
        tick_sound: TICK_SOUND,
        loop_sound: LOOP_SOUND,
    };
    world
}

/// A rolling drop in a state.
fn rolling(state: u32) -> World {
    let mut world = honey(HONEY_DROP, ROLL_MARKER, state);
    world.actor().presentation.set_kind_index(1);
    world
}

/// A counting drop in a state.
fn counting(state: u32) -> World {
    let mut world = honey(BIG_HONEY_DROP, COUNT_MARKER, state);
    world.actor().presentation.set_kind_index(2);
    world
}

fn drop_state(world: &mut World) -> HoneyDrop {
    *local::<World, HoneyDrop>(world, A)
}

fn set_drop(world: &mut World, set: impl FnOnce(&mut HoneyDrop)) {
    set(local_mut::<World, HoneyDrop>(world, A));
}

#[test]
fn the_step_time_follows_the_level() {
    let table = [
        (15, 0.59999084),
        (16, 0.7999878),
        (18, 0.3999939),
        (19, 1.0),
        (20, 0.2999878),
        (21, 0.19999695),
        (22, 0.099990845),
        (23, 0.07499695),
        (24, 0.049987793),
        (25, 0.049987793),
        (26, 0.7999878),
    ];
    for level in 0..=255u8 {
        let expected = table
            .iter()
            .find(|&&(row, _)| row == level)
            .map_or(0.0, |&(_, step)| step);
        assert_eq!(step_for_level(level), expected, "{level}");
    }
}

#[test]
fn entering_a_state_starts_it_and_a_display_state_resets_the_blinks_of_the_one_it_leaves() {
    for state in [2, 3] {
        let mut world = rolling(state);
        set_drop(&mut world, |drop| drop.blinks = 4.0);
        enter(&mut world, A, 5);
        assert_eq!(drop_state(&mut world).blinks, 0.0);
    }
    for state in [1, 4, 5, 6, 7, 8] {
        let mut world = rolling(state);
        set_drop(&mut world, |drop| drop.blinks = 4.0);
        enter(&mut world, A, 5);
        assert_eq!(drop_state(&mut world).blinks, 4.0);
    }
}

#[test]
fn the_text_states_start_the_first_time_talk_of_the_drop() {
    let mut world = rolling(1);
    enter(&mut world, A, 7);
    assert_eq!(world.take(), ["start_state 7", "start_talk 0 0xce6 12 0"]);
    enter(&mut world, A, 8);
    assert_eq!(world.take(), ["start_state 8", "start_talk 0 0xce7 12 0"]);
}

#[test]
fn the_display_states_lock_the_player_start_the_timer_and_take_the_step_as_the_time() {
    for state in [2, 3] {
        let mut world = rolling(1);
        set_drop(&mut world, |drop| drop.step = 0.3);
        enter(&mut world, A, state);
        assert_eq!(
            world.take(),
            [
                format!("start_state {state}"),
                "set_main_control_lock 2".to_string(),
                "start_timer 6 10 10".to_string(),
                "enable_timer 6 true".to_string(),
                "set_hud_extra 0 1".to_string(),
            ]
        );
        assert_eq!(world.actor().timer, 0.3);
    }
}

#[test]
fn the_blink_states_restart_the_timer_and_the_refill_keeps_the_shown_health() {
    for state in [5, 6] {
        let mut world = rolling(1);
        world.actor().timer = 9.0;
        enter(&mut world, A, state);
        assert_eq!(world.take(), [format!("start_state {state}")]);
        assert_eq!(world.actor().timer, 0.0);
    }
    let mut world = rolling(1);
    world.health = 5;
    enter(&mut world, A, 4);
    assert_eq!(
        world.take(),
        ["start_state 4", "set_hud_extra 0 0", "set_shown_health 0"]
    );
    assert_eq!(world.actor().ids.kind_value(), 5);
    assert_eq!(world.actor().timer, 0.2);
    let mut world = rolling(1);
    enter(&mut world, A, 1);
    assert_eq!(world.take(), ["start_state 1"]);
}

#[test]
fn the_first_update_sets_the_spawn_time_the_life_the_scale_and_the_variant() {
    for (kind, id, variant, step) in [
        (PLACED_MARKER, PLACED_HONEYCOMB, 0, 0.0),
        (ROLL_MARKER, HONEY_DROP, 1, 0.7999878),
        (COUNT_MARKER, BIG_HONEY_DROP, 2, 0.7999878),
    ] {
        let mut world = honey(id, kind, 1);
        world.level = LevelId(16);
        world.frames = 0x1234;
        world.actor().presentation.set_kind_index(3);
        first_update(&mut world, A);
        assert_eq!(world.actor().target_yaw.to_bits(), 0x1234);
        assert_eq!(world.actor().scale, 0.5);
        assert_eq!(drop_state(&mut world).lifetime, 20.0);
        assert_eq!(drop_state(&mut world).step, step);
        assert_eq!(
            world.actor().presentation.kind_index(),
            if variant == 0 { 0 } else { variant }
        );
        assert_eq!(
            world.take(),
            [
                "frame_count",
                "reset_activity_radius true",
                "flag_is_set 1612",
                "set_collidable false"
            ]
        );
    }
}

#[test]
fn a_marker_of_another_kind_keeps_the_variant_and_the_step() {
    let mut world = honey(HONEY_DROP, 0x77, 1);
    world.actor().presentation.set_kind_index(3);
    first_update(&mut world, A);
    assert_eq!(world.actor().presentation.kind_index(), 3);
    assert_eq!(drop_state(&mut world).step, 0.0);
}

#[test]
fn a_disabled_actor_has_no_activity_radius_everywhere_and_the_flag_makes_it_collidable() {
    let mut world = honey(PLACED_HONEYCOMB, PLACED_MARKER, 1);
    world.actor().presentation.set_overlay_resident(true);
    world.flags_set.push(0x64C);
    first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "frame_count",
            "reset_activity_radius false",
            "flag_is_set 1612",
            "set_collidable true"
        ]
    );
}

#[test]
fn a_touch_of_the_placed_honeycomb_refills_the_health_and_deletes_it() {
    let mut world = honey(PLACED_HONEYCOMB, PLACED_MARKER, 1);
    world.actor().lifecycle.set_visible(true);
    world.actor().behaviour.set_has_blob_shadow(true);
    world.actor().presentation.set_fade_state(FadeState::Out);
    assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCHER_WORD), 1);
    assert_eq!(
        world.take(),
        [
            "first_time_dialog_later 0.75 47",
            "refill_health",
            "start_track 8",
            "mark_for_deletion 0",
            "sparkle 1",
            "set_collidable false"
        ]
    );
    assert!(!world.actor().lifecycle.visible());
    assert!(!world.actor().behaviour.has_blob_shadow());
    assert_eq!(world.actor().presentation.fade_state(), FadeState::None);
}

#[test]
fn a_touch_of_a_drop_plays_its_track_and_enters_the_text_state_the_first_time_and_the_display_after()
 {
    for (make, track, flag, text, display) in [
        (rolling as fn(u32) -> World, 0x80, 0x40D, 7, 2),
        (counting, 0x81, 0x40E, 8, 3),
    ] {
        let mut world = make(1);
        assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCHER_WORD), 1);
        let calls = world.take();
        assert_eq!(calls[0], format!("start_track {track}"));
        assert_eq!(calls[1], format!("replace_progress_flag {flag:#x} true"));
        assert_eq!(calls[2], format!("start_state {text}"));
        assert!(world.flags_set.contains(&flag));
        let mut world = make(1);
        world.flags_set.push(flag);
        assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCHER_WORD), 1);
        let calls = world.take();
        assert_eq!(calls[2], format!("start_state {display}"));
        assert_eq!(
            calls[calls.len() - 2..],
            ["sparkle 1", "set_collidable false"]
        );
    }
}

#[test]
fn a_touch_by_a_player_that_may_not_collect_changes_nothing_but_the_fade() {
    let mut world = rolling(1);
    world.may_collect = false;
    world.actor().lifecycle.set_visible(true);
    assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCHER_WORD), 1);
    assert!(world.take().is_empty());
    assert!(world.actor().lifecycle.visible());
}

#[test]
fn a_variant_that_is_none_of_the_three_is_only_sparkled() {
    let mut world = rolling(1);
    world.actor().presentation.set_kind_index(3);
    collect(&mut world, A, MarkerId(1));
    assert_eq!(world.take(), ["sparkle 1", "set_collidable false"]);
}

#[test]
fn the_reply_of_the_first_time_text_starts_the_display_of_its_drop() {
    for (high, state) in [
        (0xCE6, Some(2)),
        (0xCE7, Some(3)),
        (0xCE5, None),
        (0xCE8, None),
        (0, None),
    ] {
        let mut world = rolling(7);
        let argument = (high << 16) | 0x1234;
        assert_eq!(
            on_message(&mut world, A, Message::DIALOG_ENDED, argument),
            1
        );
        match state {
            Some(state) => assert_eq!(world.actor().territory.kind_state(), state),
            None => assert!(world.take().is_empty()),
        }
    }
}

#[test]
fn the_pre_draw_poses_the_model_with_the_slot_of_the_drop_and_selects_its_variant_part() {
    for (bounces, slot) in [(true, 2), (false, 3)] {
        let mut world = rolling(1);
        world.actor().presentation.set_bounces(bounces);
        assert_eq!(on_message(&mut world, A, Message::PRE_DRAW, 0x22), 1);
        assert_eq!(
            world.take(),
            [
                format!("apply_shared {slot} 34"),
                "set_part_selector 3 1".to_string()
            ]
        );
    }
    let mut world = honey(PLACED_HONEYCOMB, PLACED_MARKER, 1);
    assert_eq!(on_message(&mut world, A, Message::PRE_DRAW, 0), 1);
    assert_eq!(world.take(), ["apply_shared 3 0"]);
    let mut world = counting(1);
    on_message(&mut world, A, Message::PRE_DRAW, 0);
    assert_eq!(world.take(), ["apply_shared 3 0", "set_part_selector 3 2"]);
}

#[test]
fn the_activation_counts_the_drop_and_the_eleventh_removes_the_oldest() {
    for live in 0..14 {
        let mut world = rolling(1);
        world.content.collectibles.honey_drops.live_drops = live;
        world.actor().presentation.set_bounces(false);
        world.actor().lifecycle.set_kind_latch_2(true);
        world.frames = 50;
        assert_eq!(on_message(&mut world, A, Message::ACTIVATED, 0), 1);
        assert_eq!(world.content.collectibles.honey_drops.live_drops, live + 1);
        assert!(!world.actor().lifecycle.kind_latch_2());
        assert!(world.actor().lifecycle.kind_latch());
        assert_eq!(
            world.actor().lifecycle.ignored_hit_sources_among(0xFFFF),
            0x44
        );
        let capped = world.take().contains(&"frame_count".to_string());
        assert_eq!(capped, live + 1 >= 11, "{live}");
    }
}

#[test]
fn the_activation_of_a_disabled_drop_or_another_marker_is_not_counted() {
    let mut world = rolling(1);
    world.actor().presentation.set_overlay_resident(true);
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert_eq!(world.content.collectibles.honey_drops.live_drops, 0);
    let mut world = honey(HONEY_DROP, 0x77, 1);
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert_eq!(world.content.collectibles.honey_drops.live_drops, 0);
    let mut world = rolling(1);
    world.actor().presentation.set_bounces(true);
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert!(!world.actor().lifecycle.kind_latch());
    assert_eq!(world.content.collectibles.honey_drops.live_drops, 1);
}

#[test]
fn other_messages_get_no_reply() {
    let mut world = rolling(1);
    for message in [
        Message::SHOT,
        Message::REAPPEAR,
        Message(0x3F),
        Message::RESOURCES_ACQUIRED,
    ] {
        assert_eq!(on_message(&mut world, A, message, 0), 0);
    }
    assert!(world.take().is_empty());
}

#[test]
fn the_removal_counts_a_drop_less_and_releases_the_animation_it_holds() {
    for (held, latch, released) in [
        (true, true, Some(2)),
        (true, false, Some(3)),
        (false, true, None),
        (false, false, None),
    ] {
        let mut world = rolling(1);
        world.content.collectibles.honey_drops.live_drops = 4;
        world.actor().lifecycle.set_kind_latch_2(held);
        world.actor().lifecycle.set_kind_latch(latch);
        on_remove(&mut world, A);
        assert_eq!(world.content.collectibles.honey_drops.live_drops, 3);
        match released {
            Some(slot) => assert_eq!(world.take(), [format!("release_shared {slot}")]),
            None => assert!(world.take().is_empty()),
        }
    }
    let mut world = rolling(1);
    on_remove(&mut world, A);
    assert_eq!(world.content.collectibles.honey_drops.live_drops, -1);
}

/// A world of the drops at the given spawn times and visibilities, the first (actor 0) being the one that caps.
fn crowd(drops: &[(i32, bool)]) -> World {
    let mut world = honey(HONEY_DROP, ROLL_MARKER, 1);
    let first = world.framework.actors.get(A).clone();
    let actors: Vec<Actor> = drops
        .iter()
        .enumerate()
        .map(|(index, &(spawn, visible))| {
            let mut actor = first.clone();
            actor.target_yaw = float_of_word(spawn);
            actor.lifecycle.set_visible(visible);
            actor.position = Vec3::new(index as f32, 0.0, 0.0);
            actor.marker = Some(MarkerId(index as u8));
            actor
        })
        .collect();
    world.framework.actors = Actors::from_actors(actors);
    world
}

#[test]
fn the_cap_removes_the_oldest_visible_drop_that_is_not_the_current_one() {
    let mut world = crowd(&[(10, true), (30, true), (20, true), (25, true)]);
    world.frames = 100;
    cap(&mut world, ActorIndex(0));
    assert_eq!(
        world.take(),
        ["frame_count", "sparkle 0", "mark_marker_for_deletion 2"]
    );
}

#[test]
fn a_drop_that_is_not_visible_or_spawned_later_than_now_is_not_the_oldest() {
    let mut world = crowd(&[(10, true), (30, false), (20, true), (101, true)]);
    world.frames = 100;
    cap(&mut world, ActorIndex(0));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 2")
    );
    let mut world = crowd(&[(10, true), (20, true), (20, true)]);
    world.frames = 20;
    cap(&mut world, ActorIndex(0));
    // The list runs from the last actor to the first: the tie goes to the later one in it, the first actor.
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 1")
    );
    let mut world = crowd(&[(10, true), (100, true)]);
    world.frames = 100;
    cap(&mut world, ActorIndex(0));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 1")
    );
}

#[test]
fn the_cap_counts_the_placed_honeycomb_and_both_drops_and_nothing_else() {
    let mut world = crowd(&[(10, true), (30, true), (5, true), (40, true)]);
    world.frames = 100;
    world
        .framework
        .actors
        .get_mut(ActorIndex(2))
        .ids
        .set_actor_id(PLACED_HONEYCOMB);
    world
        .framework
        .actors
        .get_mut(ActorIndex(3))
        .ids
        .set_actor_id(BIG_HONEY_DROP);
    cap(&mut world, ActorIndex(0));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 2")
    );
    // The oldest actor of another kind is not looked at.
    world
        .framework
        .actors
        .get_mut(ActorIndex(2))
        .ids
        .set_actor_id(ActorId(0x100));
    cap(&mut world, ActorIndex(0));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 1")
    );
}

#[test]
fn the_cap_looks_at_fourteen_actors_at_most() {
    // Fifteen drops, the oldest the first one: the list of the fourteen last ones does not hold it.
    let mut drops = vec![(5, true)];
    drops.extend([(50, true); 14]);
    let mut world = crowd(&drops);
    world.frames = 100;
    cap(&mut world, ActorIndex(14));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 1")
    );
}

#[test]
fn the_cap_without_a_candidate_takes_the_first_one_found() {
    let mut world = crowd(&[(10, true), (20, false), (30, false)]);
    world.frames = 100;
    cap(&mut world, ActorIndex(0));
    // The search runs from the last actor to the first: the first one found is the last actor.
    assert_eq!(
        world.take(),
        ["frame_count", "sparkle 0", "mark_marker_for_deletion 2"]
    );
}

#[test]
fn the_twinkles_try_four_times_on_a_drop_that_is_on_screen() {
    install_sine_table();
    for (kind, id) in [(ROLL_MARKER, HONEY_DROP), (COUNT_MARKER, BIG_HONEY_DROP)] {
        let mut world = honey(id, kind, 1);
        world.actor().activity.set_drawn_this_frame(true);
        world.floats.extend([0.0, 1.0, 0.0, 1.0]);
        world.floats.extend([0.0, 90.0, 0.0, 90.0]);
        twinkle(&mut world, A);
        let calls = world.take();
        assert_eq!(
            calls
                .iter()
                .filter(|call| call.starts_with("chance"))
                .count(),
            4
        );
        assert_eq!(
            calls
                .iter()
                .filter(|call| call.starts_with("bone_position 1"))
                .count(),
            2
        );
        assert_eq!(
            calls
                .iter()
                .filter(|call| call.starts_with("spawn_gold_twinkle"))
                .count(),
            2
        );
    }
}

#[test]
fn the_placed_honeycomb_and_a_drop_off_screen_do_not_twinkle() {
    let mut world = honey(PLACED_HONEYCOMB, PLACED_MARKER, 1);
    world.actor().activity.set_drawn_this_frame(true);
    twinkle(&mut world, A);
    let mut world = rolling(1);
    world.actor().activity.set_drawn_this_frame(false);
    twinkle(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn a_twinkle_of_a_model_without_the_bone_is_skipped() {
    install_sine_table();
    let mut world = rolling(1);
    world.bone = None;
    world.actor().activity.set_drawn_this_frame(true);
    world.floats.extend([1.0, 10.0, 20.0, 0.0, 0.0, 0.0]);
    twinkle(&mut world, A);
    let calls = world.take();
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("spawn_gold_twinkle"))
    );
}

#[test]
fn the_tick_sounds_once_its_time_is_out_with_a_pitch_that_rises_with_the_health() {
    for (health, pitch) in [(1, 0.8), (10, 1.5), (5, 0.8 + 4.0 / 9.0 * 0.7)] {
        let mut world = rolling(1);
        tick(&mut world, A, health);
        let calls = world.take();
        assert_eq!(calls[1], "play_one_shot 7");
        assert_eq!(
            calls[0],
            format!(
                "set_default_pitch {}",
                bt_core::math::scalar::remap_clamped(health as f32, 1.0, 10.0, 0.8, 1.5)
            )
        );
        assert!(
            (bt_core::math::scalar::remap_clamped(health as f32, 1.0, 10.0, 0.8, 1.5) - pitch)
                .abs()
                < 1e-5
        );
        assert_eq!(drop_state(&mut world).tick, 0.1);
    }
    for tick_time in [0.001, 5.0] {
        let mut world = rolling(1);
        set_drop(&mut world, |drop| drop.tick = tick_time);
        tick(&mut world, A, 3);
        assert!(world.take().is_empty());
        assert_eq!(drop_state(&mut world).tick, tick_time);
    }
}

#[test]
fn the_roll_counts_its_timers_down_and_draws_a_new_health_when_the_step_is_out() {
    let mut world = rolling(2);
    world.actor().timer = 0.75;
    set_drop(&mut world, |drop| {
        drop.step = 0.3;
        drop.tick = 3.0;
    });
    roll(&mut world, A);
    assert_eq!(world.actor().timer, 0.25);
    assert_eq!(drop_state(&mut world).tick, 2.5);
    assert!(world.take().is_empty());
    world.integers.push_back(5);
    world.health = 2;
    roll(&mut world, A);
    assert_eq!(world.take(), ["next_int_in 1 7", "set_shown_health 5"]);
    assert_eq!(world.actor().timer, 0.3);
}

#[test]
fn the_roll_draws_again_while_the_health_is_the_one_shown() {
    let mut world = rolling(2);
    world.actor().timer = 0.0;
    world.health = 3;
    world.integers.extend([3, 3, 4]);
    roll(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "next_int_in 1 7",
            "next_int_in 1 7",
            "next_int_in 1 7",
            "set_shown_health 4",
            "set_default_pitch 1.0333333",
            "play_one_shot 7",
        ]
    );
    assert_eq!(world.health, 4);
}

#[test]
fn the_count_goes_up_one_step_and_wraps_to_one_past_the_largest_health() {
    for (health, max, expected) in [(1, 6, 2), (5, 6, 6), (6, 6, 1), (9, 6, 1), (0, 0, 1)] {
        let mut world = counting(3);
        world.actor().timer = 0.0;
        world.health = health;
        world.max_health = max;
        set_drop(&mut world, |drop| drop.step = 0.4);
        count_up(&mut world, A);
        assert_eq!(world.health, expected, "{health} {max}");
        assert_eq!(world.actor().timer, 0.4);
    }
    let mut world = counting(3);
    world.actor().timer = 0.6;
    count_up(&mut world, A);
    assert!(world.take().is_empty());
    assert!((world.actor().timer - 0.1).abs() < 1e-6);
}

#[test]
fn the_life_of_a_drop_fades_it_out_when_it_runs_out_and_only_while_it_is_there() {
    let mut world = rolling(1);
    world.actor().lifecycle.set_visible(true);
    set_drop(&mut world, |drop| drop.lifetime = 0.75);
    assert!(!lifetime_over(&mut world, A));
    assert_eq!(drop_state(&mut world).lifetime, 0.25);
    assert!(lifetime_over(&mut world, A));
    assert_eq!(
        world.actor().presentation.fade_state(),
        FadeState::OutAndDelete
    );
    let mut world = rolling(1);
    set_drop(&mut world, |drop| drop.lifetime = 0.25);
    assert!(!lifetime_over(&mut world, A));
    assert_eq!(world.actor().presentation.fade_state(), FadeState::None);
}

#[test]
fn a_drop_that_is_disabled_going_or_on_a_map_with_the_option_does_not_age() {
    let mut world = rolling(1);
    set_drop(&mut world, |_| {});
    world.actor().lifecycle.set_visible(true);
    world.actor().presentation.set_overlay_resident(true);
    assert!(!lifetime_over(&mut world, A));
    assert_eq!(drop_state(&mut world).lifetime, 0.0);
    let mut world = rolling(1);
    set_drop(&mut world, |_| {});
    world.actor().lifecycle.set_pending_delete(true);
    assert!(!lifetime_over(&mut world, A));
    assert_eq!(drop_state(&mut world).lifetime, 0.0);
    let mut world = rolling(1);
    world.map_option = true;
    set_drop(&mut world, |drop| drop.lifetime = 0.1);
    assert!(!lifetime_over(&mut world, A));
    assert_eq!(world.take(), ["map_has 2"]);
    assert_eq!(drop_state(&mut world).lifetime, 0.1);
}

#[test]
fn the_update_follows_the_slot_bit_with_the_shared_animation() {
    for (latch, bounces, held, expected) in [
        (
            false,
            true,
            true,
            vec!["release_shared 3", "acquire_shared 2"],
        ),
        (false, true, false, vec!["acquire_shared 2"]),
        (
            true,
            false,
            true,
            vec!["release_shared 2", "acquire_shared 3"],
        ),
        (true, false, false, vec!["acquire_shared 3"]),
        (true, true, true, vec![]),
        (false, false, false, vec![]),
    ] {
        let mut world = rolling(0);
        world.map_option = true;
        world.actor().lifecycle.set_kind_latch(latch);
        world.actor().presentation.set_bounces(bounces);
        world.actor().lifecycle.set_kind_latch_2(held);
        update(&mut world, A);
        let calls: Vec<String> = world
            .take()
            .into_iter()
            .filter(|call| call.contains("shared"))
            .collect();
        assert_eq!(calls, expected);
        assert_eq!(world.actor().lifecycle.kind_latch(), bounces);
        assert_eq!(
            world.actor().lifecycle.kind_latch_2(),
            held || latch != bounces
        );
    }
}

#[test]
fn a_waiting_drop_is_collidable_while_the_player_has_health_and_shows_the_display_near_it() {
    for (max, near, shows) in [(6, true, true), (6, false, false), (0, true, false)] {
        let mut world = rolling(1);
        world.map_option = true;
        world.max_health = max;
        world.near = near;
        update(&mut world, A);
        let calls = world.take();
        assert!(calls.contains(&format!("set_collidable {}", max != 0)));
        assert_eq!(
            calls.contains(&"show_health_display true".to_string()),
            shows
        );
        assert!(calls.contains(&"player_within 500".to_string()));
    }
    let mut world = honey(PLACED_HONEYCOMB, PLACED_MARKER, 1);
    world.map_option = true;
    update(&mut world, A);
    let calls = world.take();
    assert!(!calls.iter().any(|call| call.starts_with("player_within")));
}

#[test]
fn the_text_states_show_the_display_and_nothing_else() {
    for state in [7, 8] {
        let mut world = rolling(state);
        world.map_option = true;
        update(&mut world, A);
        assert_eq!(world.take(), ["map_has 2", "show_health_display true"]);
    }
}

#[test]
fn the_roll_state_ends_with_the_button_or_the_timer() {
    let mut world = rolling(2);
    world.map_option = true;
    world.actor().timer = 5.0;
    world.skip = true;
    world.pad_held = 1;
    update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        calls[..3],
        ["map_has 2", "show_health_display true", "hold_frames 0 1"]
    );
    assert!(calls.contains(&"enable_timer 6 false".to_string()));
    assert!(calls.contains(&"start_state 5".to_string()));
}

#[test]
fn the_count_state_waits_for_the_timer_when_no_button_is_held() {
    for (skip, held, expired, ends) in [
        (true, 0, false, false),
        (true, 0, true, true),
        (false, 1, false, false),
        (false, 1, true, true),
    ] {
        let mut world = counting(3);
        world.map_option = true;
        world.actor().timer = 5.0;
        world.skip = skip;
        world.pad_held = held;
        world.hud_time = expired;
        update(&mut world, A);
        assert_eq!(
            world.actor().territory.kind_state() == 5,
            ends,
            "{skip} {held} {expired}"
        );
    }
}

#[test]
fn the_blinks_alternate_ten_times_with_the_loop_sound_then_the_refill_starts() {
    let mut world = rolling(5);
    world.map_option = true;
    world.delta = 0.0625;
    update(&mut world, A);
    assert_eq!(world.actor().timer, 0.0);
    assert_eq!(world.actor().territory.kind_state(), 6);
    assert_eq!(drop_state(&mut world).blinks, 1.0);
    let calls = world.take();
    assert_eq!(calls[calls.len() - 1], "update_loop_sound true 8");
    update(&mut world, A);
    assert_eq!(world.actor().territory.kind_state(), 5);
    let mut world = rolling(5);
    world.map_option = true;
    world.delta = 0.0625;
    set_drop(&mut world, |drop| drop.blinks = 9.0);
    update(&mut world, A);
    assert_eq!(world.actor().territory.kind_state(), 6);
    let mut world = rolling(5);
    world.map_option = true;
    world.delta = 0.0625;
    set_drop(&mut world, |drop| drop.blinks = 10.0);
    world.health = 3;
    update(&mut world, A);
    assert_eq!(world.actor().territory.kind_state(), 4);
    assert_eq!(world.actor().ids.kind_value(), 3);
    assert_eq!(world.health, 0);
}

#[test]
fn the_blinks_wait_while_the_timer_is_not_above_a_fifth() {
    let mut world = rolling(5);
    world.map_option = true;
    world.delta = 0.05;
    update(&mut world, A);
    assert_eq!(world.actor().territory.kind_state(), 5);
    assert!(world.actor().timer > 0.19 && world.actor().timer < 0.21);
    let mut world = rolling(6);
    world.map_option = true;
    world.delta = 0.05;
    update(&mut world, A);
    assert_eq!(world.actor().territory.kind_state(), 6);
}

#[test]
fn the_refill_counts_the_health_up_to_the_one_the_display_started_with_and_frees_the_player() {
    let mut world = rolling(4);
    world.map_option = true;
    world.actor().ids.set_kind_value(3);
    world.actor().timer = 0.3;
    world.health = 1;
    update(&mut world, A);
    assert_eq!(world.actor().timer, 0.2);
    let calls = world.take();
    assert!(
        calls
            .iter()
            .any(|call| call.starts_with("play_with_pitch_and_volume 0x66c"))
    );
    assert_eq!(world.health, 2);
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("set_main_control_lock"))
    );
    world.actor().timer = 0.0;
    update(&mut world, A);
    assert_eq!(world.health, 3);
    let calls = world.take();
    assert_eq!(
        calls[calls.len() - 2..],
        ["set_main_control_lock 0", "mark_for_deletion 0"]
    );
    assert_eq!(world.actor().timer, 0.2);
}

#[test]
fn the_refill_counts_when_its_timer_reaches_exactly_zero() {
    let mut world = rolling(4);
    world.map_option = true;
    world.actor().timer = 0.5;
    world.health = 1;
    update(&mut world, A);
    assert_eq!(world.health, 2);
    assert_eq!(world.actor().timer, 0.2);
}

#[test]
fn the_refill_waits_while_its_timer_is_above_the_frame() {
    let mut world = rolling(4);
    world.map_option = true;
    world.actor().timer = 0.75;
    world.health = 1;
    update(&mut world, A);
    assert_eq!(world.health, 1);
    assert_eq!(world.actor().timer, 0.25);
}

#[test]
fn the_three_kinds_are_registered_under_their_ids_and_descriptors() {
    let kinds = honey_kinds::<World>();
    assert_eq!(kinds.len(), 3);
    for ((id, entry), (actor_id, offset)) in
        kinds
            .iter()
            .zip([(0x229, 0x1048), (0x196, 0x1090), (0x197, 0x10D8)])
    {
        assert_eq!(id.0, actor_id);
        assert_eq!((entry.info)().actor_id.0, actor_id);
        assert_eq!(entry.data.overlay.0, 424);
        assert_eq!(entry.data.offset, offset);
    }
    let _ = (
        placed_honeycomb_entry::<World>,
        honey_drop_entry::<World>,
        big_honey_drop_entry::<World>,
    );
    let info = (kinds[1].1.info)();
    assert!(info.alternative_update.is_some() && info.on_remove.is_some() && info.draw.is_some());
}
