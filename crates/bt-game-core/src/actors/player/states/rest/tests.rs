//! Unit tests of the rest states and helpers: the turn to the lock's target, the animation of the
//! three states, the release, the first-person look, the five helpers and the three state tables.

use super::*;
use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
use crate::actors::player::states::walk::probe::{clear_answers, set_answer};
use bt_assets::anim::AnimationSettings;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static INTS: RefCell<BTreeMap<&'static str, i64>> = const { RefCell::new(BTreeMap::new()) };
    static VECTORS: RefCell<BTreeMap<&'static str, Vec3>> = const { RefCell::new(BTreeMap::new()) };
    static ROWS: RefCell<BTreeMap<&'static str, (i16, f32)>> = const { RefCell::new(BTreeMap::new()) };
}

fn set(key: &'static str, value: i64) {
    INTS.with(|map| {
        map.borrow_mut().insert(key, value);
    });
}

fn set_v(key: &'static str, value: Vec3) {
    VECTORS.with(|map| {
        map.borrow_mut().insert(key, value);
    });
}

fn set_row(key: &'static str, animation: i16, duration: f32) {
    ROWS.with(|map| {
        map.borrow_mut().insert(key, (animation, duration));
    });
}

fn int(key: &'static str) -> i64 {
    INTS.with(|map| map.borrow().get(key).copied().unwrap_or(0))
}

fn vector(key: &'static str) -> Vec3 {
    VECTORS.with(|map| map.borrow().get(key).copied().unwrap_or(Vec3::ZERO))
}

fn row(key: &'static str) -> (i16, f32) {
    ROWS.with(|map| map.borrow().get(key).copied().unwrap_or((0, 0.0)))
}

/// The unit's services on the attack states' probe: a log, and answers from `set`, `set_v` and
/// `set_row`.
impl RestServices for AttackProbe {
    fn control_lock_top(&mut self, _: PlayerSlot) -> ControlLock {
        self.log.push("control_lock_top".to_string());
        ControlLock(int("lock") as u8)
    }
    fn lock_target(&mut self, _: PlayerSlot) -> Option<Vec3> {
        self.log.push("lock_target".to_string());
        (int("has_target") != 0).then(|| vector("target"))
    }
    fn dynamic_camera(&mut self, _: PlayerSlot) -> Option<CameraRef> {
        self.log.push("dynamic_camera".to_string());
        (int("no_camera") == 0).then_some(CameraRef(7))
    }
    fn set_camera_override(&mut self, camera: CameraRef, value: i32) {
        self.log
            .push(format!("set_camera_override{:?}", (camera.0, value)));
    }
    fn enter_first_person(&mut self, camera: CameraRef) {
        self.log
            .push(format!("enter_first_person{:?}", (camera.0,)));
    }
    fn leave_first_person(&mut self, camera: CameraRef) {
        self.log
            .push(format!("leave_first_person{:?}", (camera.0,)));
    }
    fn set_first_person_position(&mut self, camera: CameraRef, position: &Vec3) {
        self.log.push(format!(
            "set_first_person_position{:?}",
            (camera.0, position)
        ));
    }
    fn set_first_person_angles(&mut self, camera: CameraRef, angles: &Vec3) {
        self.log
            .push(format!("set_first_person_angles{:?}", (camera.0, angles)));
    }
    fn head_anchor(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("head_anchor".to_string());
        vector("head")
    }
    fn rest_animation(&mut self, _: PlayerSlot, table: AnimationTable) -> StateAnimation {
        self.log.push(format!("rest_animation{:?}", (table,)));
        let key = match table {
            AnimationTable::RestLocked => "locked",
            AnimationTable::RestWaiting => "waiting",
            AnimationTable::RestListening => "listening",
            other => panic!("the rest asks for no table {other:?}"),
        };
        let (animation, duration) = row(key);
        StateAnimation {
            state: 0,
            animation,
            duration,
        }
    }
    fn turns_in_rest(&mut self, _: PlayerSlot) -> bool {
        self.log.push("turns_in_rest".to_string());
        int("turns") != 0
    }
    fn resting_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        self.log.push("resting_state".to_string());
        PlayerStateId(int("resting_state") as i32)
    }
    fn first_person_mode(&mut self, _: PlayerSlot) -> FirstPersonMode {
        self.log.push("first_person_mode".to_string());
        FirstPersonMode(int("first_person_mode") as u8)
    }
    fn expression(&mut self, _: PlayerSlot) -> i32 {
        self.log.push("expression".to_string());
        int("expression") as i32
    }
    fn set_expression_after(&mut self, _: PlayerSlot, expression: i32, delay: f32) {
        self.log
            .push(format!("set_expression_after{:?}", (expression, delay)));
    }
    fn set_pitch_ideal(&mut self, _: PlayerSlot, pitch: f32) {
        self.log.push(format!("set_pitch_ideal{:?}", (pitch,)));
    }
    fn set_roll_ideal(&mut self, _: PlayerSlot, roll: f32) {
        self.log.push(format!("set_roll_ideal{:?}", (roll,)));
    }
    fn align_to_floor(&mut self, _: PlayerSlot, reversed: bool) {
        self.log.push(format!("align_to_floor{:?}", (reversed,)));
    }
}

fn fresh() -> AttackProbe {
    clear_answers();
    INTS.with(|map| map.borrow_mut().clear());
    VECTORS.with(|map| map.borrow_mut().clear());
    ROWS.with(|map| map.borrow_mut().clear());
    AttackProbe::new()
}

fn state_asked(state: i32) -> String {
    format!("set_state{:?}", (PlayerStateId(state),))
}

fn asked(probe: &AttackProbe) -> String {
    probe
        .calls("set_state")
        .last()
        .expect("a state is asked for")
        .to_string()
}

fn count(probe: &AttackProbe, name: &str) -> usize {
    probe.calls(name).len()
}

/// The names of the log's calls, in order.
fn names(probe: &AttackProbe) -> Vec<String> {
    probe
        .log
        .iter()
        .map(|line| line.split(['(', '{']).next().unwrap_or("").to_string())
        .collect()
}

fn playing(probe: &mut AttackProbe, id: i32, duration: f32) {
    let settings = AnimationSettings::new(0);
    probe
        .me()
        .animation
        .play_loop_smooth(&settings, id, duration);
}

fn controller_id(probe: &mut AttackProbe) -> i32 {
    probe.me().animation.controller().animation_id()
}

fn flag_set(probe: &mut AttackProbe) -> bool {
    !probe.me().flags.is_clear(LOOK_FLAG)
}

// ---- face_lock_target ----

#[test]
fn without_a_lock_nothing_else_is_asked() {
    let mut probe = fresh();
    face_lock_target(&mut probe, SLOT);
    assert_eq!(probe.log, ["control_lock_top"]);
}

#[test]
fn a_lock_with_a_target_turns_the_ideal_yaw_to_it() {
    for (target, yaw) in [
        (Vec3::new(10.0, 0.0, 0.0), 90.0),
        (Vec3::new(0.0, 5.0, 10.0), 0.0),
        (Vec3::new(-10.0, 0.0, 0.0), 270.0),
    ] {
        let mut probe = fresh();
        set("lock", 2);
        set("has_target", 1);
        set_v("target", target);
        probe.set_vector("position", Vec3::new(0.0, 1.0, 0.0));
        probe.me().yaw.set_ideal(123.0);
        face_lock_target(&mut probe, SLOT);
        assert_eq!(probe.log, ["control_lock_top", "position", "lock_target"]);
        assert_eq!(probe.me().yaw.ideal(), yaw);
    }
}

#[test]
fn the_yaw_runs_from_the_position_to_the_target() {
    let mut probe = fresh();
    set("lock", 1);
    set("has_target", 1);
    set_v("target", Vec3::new(3.0, 0.0, 4.0));
    probe.set_vector("position", Vec3::new(3.0, 0.0, 0.0));
    face_lock_target(&mut probe, SLOT);
    assert_eq!(probe.me().yaw.ideal(), 0.0);
    probe.set_vector("position", Vec3::new(0.0, 0.0, 4.0));
    face_lock_target(&mut probe, SLOT);
    assert_eq!(probe.me().yaw.ideal(), 90.0);
}

#[test]
fn a_target_above_the_position_leaves_the_yaw() {
    let mut probe = fresh();
    set("lock", 1);
    set("has_target", 1);
    set_v("target", Vec3::new(2.0, 9.0, 2.0));
    probe.set_vector("position", Vec3::new(2.0, 0.0, 2.0));
    probe.me().yaw.set_ideal(77.0);
    face_lock_target(&mut probe, SLOT);
    assert_eq!(probe.me().yaw.ideal(), 77.0);
}

#[test]
fn a_lock_without_a_target_clears_the_cameras_override() {
    let mut probe = fresh();
    set("lock", 3);
    probe.me().yaw.set_ideal(77.0);
    face_lock_target(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "control_lock_top",
            "position",
            "lock_target",
            "dynamic_camera",
            "set_camera_override(7, 0)",
        ]
    );
    assert_eq!(probe.me().yaw.ideal(), 77.0);
}

#[test]
#[should_panic(expected = "rest: the player has no dynamic camera")]
fn a_lock_without_a_target_and_a_camera_panics() {
    let mut probe = fresh();
    set("lock", 3);
    set("no_camera", 1);
    face_lock_target(&mut probe, SLOT);
}

// ---- come_to_rest, through the pose ----

#[test]
fn the_pose_sets_the_modes_and_stands_still() {
    let mut probe = fresh();
    probe
        .me()
        .physics
        .set_velocity(Some(&Vec3::new(1.0, 2.0, 3.0)));
    probe.me().physics.set_target_speed(50.0);
    probe.set("is_stable", 1);
    enter_rest_pose_with(&mut probe, SLOT, true);
    assert_eq!(
        probe.log,
        [
            "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
            "is_stable",
            "dynamic_camera",
            "control_lock_top",
            "control_lock_top",
        ]
    );
    assert_eq!(probe.me().physics.target_speed(), 0.0);
    assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
}

#[test]
fn on_unstable_ground_the_velocity_stays() {
    let mut probe = fresh();
    probe
        .me()
        .physics
        .set_velocity(Some(&Vec3::new(1.0, 2.0, 3.0)));
    probe.me().physics.set_target_speed(50.0);
    enter_rest_pose_with(&mut probe, SLOT, true);
    assert_eq!(probe.me().physics.target_speed(), 0.0);
    assert_eq!(probe.me().physics.velocity(), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn the_pose_turns_only_when_asked() {
    for (face, turns) in [(true, 2), (false, 1)] {
        let mut probe = fresh();
        enter_rest_pose_with(&mut probe, SLOT, face);
        assert_eq!(count(&probe, "control_lock_top"), turns);
    }
    let mut probe = fresh();
    enter_rest_pose(&mut probe, SLOT);
    assert_eq!(count(&probe, "control_lock_top"), 2);
}

// ---- the first-person look ----

#[test]
fn the_facing_lock_begins_the_look() {
    let mut probe = fresh();
    set("lock", 4);
    set_v("head", Vec3::new(1.0, 2.0, 3.0));
    enter_rest_pose_with(&mut probe, SLOT, false);
    assert!(flag_set(&mut probe));
    assert_eq!(
        probe.log[3..],
        [
            "control_lock_top",
            "enter_first_person(7,)",
            "head_anchor",
            "set_first_person_position(7, Vec3 { x: 1.0, y: 2.0, z: 3.0 })",
        ]
    );
}

#[test]
fn another_lock_does_not_begin_the_look() {
    for lock in [0, 1, 2, 3, 5] {
        let mut probe = fresh();
        set("lock", lock);
        enter_rest_pose_with(&mut probe, SLOT, false);
        assert!(!flag_set(&mut probe), "lock {lock}");
        assert_eq!(count(&probe, "enter_first_person"), 0);
    }
}

#[test]
#[should_panic(expected = "rest: the player has no dynamic camera")]
fn the_look_without_a_camera_panics() {
    let mut probe = fresh();
    set("lock", 4);
    set("no_camera", 1);
    enter_rest_pose_with(&mut probe, SLOT, false);
}

#[test]
fn another_lock_without_a_camera_is_fine() {
    let mut probe = fresh();
    set("no_camera", 1);
    enter_rest_pose_with(&mut probe, SLOT, false);
    assert_eq!(count(&probe, "dynamic_camera"), 1);
}

#[test]
fn the_follow_puts_the_camera_at_the_head_and_turns_it_to_the_target() {
    let mut probe = fresh();
    set("lock", 4);
    set("has_target", 1);
    probe.me().flags.set(LOOK_FLAG);
    set_v("head", Vec3::new(0.0, 0.0, 0.0));
    set_v("target", Vec3::new(10.0, 0.0, 0.0));
    follow_lock_in_first_person(&mut probe, SLOT);
    assert_eq!(
        names(&probe),
        [
            "dynamic_camera",
            "control_lock_top",
            "head_anchor",
            "set_first_person_position",
            "head_anchor",
            "lock_target",
            "set_first_person_angles",
        ]
    );
    let mut angles = Vec3::ZERO;
    look_rotation(&mut angles, &Vec3::new(10.0, 0.0, 0.0), &Vec3::ZERO);
    assert_eq!(
        probe.calls("set_first_person_angles"),
        [format!("set_first_person_angles{:?}", (7u8, angles))]
    );
}

#[test]
fn the_follow_needs_the_facing_lock_and_the_flag() {
    for (lock, flag) in [(4, false), (3, true), (0, true), (5, true)] {
        let mut probe = fresh();
        set("lock", lock);
        set("has_target", 1);
        if flag {
            probe.me().flags.set(LOOK_FLAG);
        }
        follow_lock_in_first_person(&mut probe, SLOT);
        assert_eq!(
            count(&probe, "set_first_person_position"),
            0,
            "{lock} {flag}"
        );
    }
}

#[test]
#[should_panic(expected = "rest: the first-person look has no lock target")]
fn the_follow_without_a_target_panics() {
    let mut probe = fresh();
    set("lock", 4);
    probe.me().flags.set(LOOK_FLAG);
    follow_lock_in_first_person(&mut probe, SLOT);
}

#[test]
fn the_release_clears_the_flag_and_leaves_the_first_person() {
    let mut probe = fresh();
    probe.me().flags.set(LOOK_FLAG);
    release_first_person_look(&mut probe, SLOT);
    assert!(!flag_set(&mut probe));
    assert_eq!(probe.log, ["dynamic_camera", "leave_first_person(7,)"]);
}

#[test]
fn the_release_without_the_flag_does_nothing() {
    let mut probe = fresh();
    release_first_person_look(&mut probe, SLOT);
    assert!(probe.log.is_empty());
}

// ---- the animation of the states ----

#[test]
fn a_state_plays_the_animation_of_its_table() {
    for (enter, table, key) in [
        (
            rest_locked_enter::<AttackProbe> as fn(&mut AttackProbe, PlayerSlot),
            "RestLocked",
            "locked",
        ),
        (rest_waiting_enter::<AttackProbe>, "RestWaiting", "waiting"),
        (
            rest_listening_enter::<AttackProbe>,
            "RestListening",
            "listening",
        ),
    ] {
        let mut probe = fresh();
        set_row(key, 0x21, 3.5);
        enter(&mut probe, SLOT);
        assert_eq!(
            probe.calls("rest_animation"),
            [format!("rest_animation({table},)")]
        );
        assert_eq!(controller_id(&mut probe), 0x21);
        assert_eq!(probe.me().animation.controller().duration(), 3.5);
        assert_eq!(count(&probe, "set_expression"), 0);
    }
}

#[test]
fn the_rest_loop_from_another_animation_plays_the_settle_animation_once() {
    let mut probe = fresh();
    set_row("locked", 0x50, 3.0);
    playing(&mut probe, 0x21, 1.0);
    rest_locked_enter(&mut probe, SLOT);
    assert_eq!(probe.calls("set_expression"), ["set_expression(1,)"]);
    assert_eq!(controller_id(&mut probe), 0x5B);
    assert_eq!(probe.me().animation.controller().duration(), 0.5);
    assert_eq!(
        probe.me().animation.controller().playback_type(),
        PlaybackType::Once
    );
}

#[test]
fn the_rest_loop_from_the_rest_loop_loops_again() {
    let mut probe = fresh();
    set_row("locked", 0x50, 3.0);
    playing(&mut probe, 0x50, 1.0);
    rest_locked_enter(&mut probe, SLOT);
    assert_eq!(controller_id(&mut probe), 0x50);
    assert_eq!(probe.me().animation.controller().duration(), 3.0);
    assert_eq!(
        probe.me().animation.controller().playback_type(),
        PlaybackType::Loop
    );
}

#[test]
fn the_rest_loop_from_the_settle_animation_restarts_it_in_four_tenths() {
    let mut probe = fresh();
    set_row("locked", 0x50, 3.0);
    playing(&mut probe, 0x5B, 1.0);
    rest_locked_enter(&mut probe, SLOT);
    assert_eq!(controller_id(&mut probe), 0x5B);
    assert_eq!(probe.me().animation.controller().duration(), 0.4);
    assert_eq!(
        probe.me().animation.controller().playback_type(),
        PlaybackType::Once
    );
}

#[test]
fn the_state_sets_the_modes_stands_and_faces_the_target() {
    let mut probe = fresh();
    set_row("waiting", 0x21, 1.0);
    rest_waiting_enter(&mut probe, SLOT);
    assert_eq!(
        names(&probe),
        [
            "rest_animation",
            "set_modes",
            "is_stable",
            "control_lock_top"
        ]
    );
}

#[test]
fn the_listening_state_begins_the_look_last() {
    let mut probe = fresh();
    set("lock", 4);
    set_row("listening", 0x21, 1.0);
    set_v("head", Vec3::new(1.0, 1.0, 1.0));
    rest_listening_enter(&mut probe, SLOT);
    let log = names(&probe);
    let last = log.len();
    assert_eq!(
        log[last - 3..],
        [
            "enter_first_person",
            "head_anchor",
            "set_first_person_position"
        ]
    );
    assert!(flag_set(&mut probe));
}

// ---- the release ----

fn released_with(probe: &mut AttackProbe) -> bool {
    rest_released(probe, SLOT)
}

#[test]
fn the_rest_loop_is_released_without_a_lock() {
    for (lock, released) in [(0, true), (1, false), (4, false)] {
        let mut probe = fresh();
        playing(&mut probe, 0x50, 1.0);
        set("lock", lock);
        assert_eq!(released_with(&mut probe), released, "lock {lock}");
    }
}

#[test]
fn another_animation_is_released_without_a_lock() {
    for (lock, released) in [(0, true), (2, false)] {
        let mut probe = fresh();
        playing(&mut probe, 0x21, 1.0);
        set("lock", lock);
        assert_eq!(released_with(&mut probe), released, "lock {lock}");
    }
}

#[test]
fn a_settle_animation_that_runs_holds_the_rest() {
    let mut probe = fresh();
    playing(&mut probe, 0x5B, 1.0);
    assert!(!released_with(&mut probe));
    assert_eq!(probe.calls("control_lock_top").len(), 1);
}

fn stopped_settle(probe: &mut AttackProbe, direction: Direction) {
    playing(probe, 0x5B, 1.0);
    let controller = probe.me().animation.controller_mut();
    controller.set_playback_type(PlaybackType::Stopped);
    controller.set_direction(direction);
}

#[test]
fn a_stopped_settle_animation_that_ran_forward_loops_the_rest() {
    let mut probe = fresh();
    stopped_settle(&mut probe, Direction::Forward);
    assert!(!released_with(&mut probe));
    assert_eq!(controller_id(&mut probe), 0x50);
    assert_eq!(probe.me().animation.controller().duration(), 11.4);
    assert_eq!(count(&probe, "control_lock_top"), 1);
}

#[test]
fn a_stopped_settle_animation_that_ran_backward_is_released_without_a_lock() {
    for (lock, released) in [(0, true), (3, false)] {
        let mut probe = fresh();
        stopped_settle(&mut probe, Direction::Backward);
        set("lock", lock);
        assert_eq!(released_with(&mut probe), released, "lock {lock}");
        assert_eq!(controller_id(&mut probe), 0x5B);
    }
}

#[test]
fn the_release_faces_the_target_first() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    released_with(&mut probe);
    assert_eq!(names(&probe)[0], "control_lock_top");
    assert_eq!(count(&probe, "control_lock_top"), 2);
}

// ---- the updates ----

#[test]
fn an_update_without_water_or_release_keeps_the_state() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("lock", 1);
    rest_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0));
    assert_eq!(count(&probe, "set_state"), 1);
}

#[test]
fn an_update_in_the_water_goes_to_the_surface_swim() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("lock", 1);
    probe.set("in_water", 1);
    rest_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0x77));
}

#[test]
fn a_released_update_goes_to_the_state_after_the_rest() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("resting_state", 0x3F);
    rest_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0x3F));
}

#[test]
fn the_release_wins_over_the_water() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("resting_state", 0x3F);
    probe.set("in_water", 1);
    rest_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0x3F));
}

#[test]
fn the_update_asks_the_water_before_the_release() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    rest_update(&mut probe, SLOT);
    let log = names(&probe);
    let water = log.iter().position(|name| name == "in_water").unwrap();
    let lock = log
        .iter()
        .position(|name| name == "control_lock_top")
        .unwrap();
    assert!(water < lock);
    assert_eq!(log.last().unwrap(), "set_state");
}

#[test]
fn the_listening_update_follows_the_look_first() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("lock", 4);
    set("has_target", 1);
    probe.me().flags.set(LOOK_FLAG);
    rest_listening_update(&mut probe, SLOT);
    let log = names(&probe);
    assert_eq!(log[0], "dynamic_camera");
    assert!(log.contains(&"set_first_person_angles".to_string()));
    assert_eq!(asked(&probe), state_asked(0));
}

#[test]
fn the_listening_update_asks_the_water_after_the_look() {
    let mut probe = fresh();
    playing(&mut probe, 0x50, 1.0);
    set("lock", 1);
    probe.set("in_water", 1);
    rest_listening_update(&mut probe, SLOT);
    let log = names(&probe);
    assert!(
        log.iter().position(|name| name == "dynamic_camera")
            < log.iter().position(|name| name == "in_water")
    );
    assert_eq!(asked(&probe), state_asked(0x77));
}

// ---- the exits and the interrupt ----

#[test]
fn the_exits_relax_an_expression() {
    for exit in [
        rest_exit::<AttackProbe> as fn(&mut AttackProbe, PlayerSlot),
        rest_listening_exit::<AttackProbe>,
    ] {
        let mut probe = fresh();
        set("expression", 3);
        exit(&mut probe, SLOT);
        assert_eq!(
            probe.log[..2],
            ["expression", "set_expression_after(0, 0.5)"]
        );
    }
}

#[test]
fn the_exits_leave_a_face_without_an_expression_alone() {
    for exit in [
        rest_exit::<AttackProbe> as fn(&mut AttackProbe, PlayerSlot),
        rest_listening_exit::<AttackProbe>,
    ] {
        let mut probe = fresh();
        exit(&mut probe, SLOT);
        assert_eq!(count(&probe, "set_expression_after"), 0);
    }
}

#[test]
fn only_the_listening_exit_ends_the_look() {
    let mut probe = fresh();
    probe.me().flags.set(LOOK_FLAG);
    rest_exit(&mut probe, SLOT);
    assert!(flag_set(&mut probe));
    rest_listening_exit(&mut probe, SLOT);
    assert!(!flag_set(&mut probe));
    assert_eq!(count(&probe, "leave_first_person"), 1);
}

#[test]
fn the_interrupt_is_the_resident_answer() {
    let mut probe = fresh();
    rest_answer_interrupt(&mut probe, SLOT);
    assert_eq!(probe.log, ["answer_interrupt"]);
}

// ---- the helpers ----

#[test]
fn the_state_after_the_rest_is_the_look_when_the_control_follows() {
    let mut probe = fresh();
    set("first_person_mode", 3);
    set_answer("drone_state", 0x42);
    set("resting_state", 0x24);
    assert_eq!(state_after_rest(&mut probe, SLOT), PlayerStateId(0x42));
    assert_eq!(probe.log, ["first_person_mode", "drone_stateLook"]);
}

#[test]
fn the_state_after_the_rest_is_the_forms_otherwise() {
    for mode in [0, 1, 2, 4] {
        let mut probe = fresh();
        set("first_person_mode", mode);
        set("resting_state", 0x24);
        assert_eq!(state_after_rest(&mut probe, SLOT), PlayerStateId(0x24));
        assert_eq!(probe.log, ["first_person_mode", "resting_state"]);
    }
}

#[test]
fn leaving_a_rest_levels_the_pitch_and_roll_and_ends_the_look() {
    let mut probe = fresh();
    probe.me().flags.set(LOOK_FLAG);
    leave_rest(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "set_pitch_ideal(0.0,)",
            "set_roll_ideal(0.0,)",
            "dynamic_camera",
            "leave_first_person(7,)",
        ]
    );
}

#[test]
fn entering_a_rest_plays_the_animation_of_the_lock() {
    for (lock, table, key) in [
        (1, "RestLocked", "locked"),
        (3, "RestWaiting", "waiting"),
        (2, "RestListening", "listening"),
        (0, "RestListening", "listening"),
        (4, "RestListening", "listening"),
        (9, "RestListening", "listening"),
    ] {
        let mut probe = fresh();
        set("lock", lock);
        set_row(key, 0x21, 2.5);
        enter_rest_with(&mut probe, SLOT, false);
        assert_eq!(
            probe.calls("rest_animation"),
            [format!("rest_animation({table},)")]
        );
        assert_eq!(controller_id(&mut probe), 0x21, "lock {lock}");
        assert_eq!(probe.me().animation.controller().duration(), 2.5);
    }
}

#[test]
fn entering_a_rest_plays_no_animation_with_id_0() {
    let mut probe = fresh();
    set("lock", 1);
    playing(&mut probe, 0x33, 1.0);
    enter_rest_with(&mut probe, SLOT, false);
    assert_eq!(controller_id(&mut probe), 0x33);
}

#[test]
fn entering_a_rest_ends_in_the_pose() {
    let mut probe = fresh();
    set("lock", 1);
    set_row("locked", 0x21, 2.5);
    enter_rest_with(&mut probe, SLOT, true);
    assert_eq!(
        names(&probe),
        [
            "control_lock_top",
            "rest_animation",
            "set_modes",
            "is_stable",
            "dynamic_camera",
            "control_lock_top",
            "control_lock_top",
            "position",
            "lock_target",
            "dynamic_camera",
            "set_camera_override",
        ]
    );
}

#[test]
fn enter_rest_turns_to_the_target() {
    let mut probe = fresh();
    set("lock", 1);
    enter_rest(&mut probe, SLOT);
    assert_eq!(count(&probe, "control_lock_top"), 3);
    let mut probe = fresh();
    set("lock", 1);
    enter_rest_with(&mut probe, SLOT, false);
    assert_eq!(count(&probe, "control_lock_top"), 2);
}

#[test]
fn updating_a_rest_with_the_turn_faces_the_target_and_the_floor() {
    let mut probe = fresh();
    set("turns", 1);
    assert!(update_rest_with(&mut probe, SLOT, true));
    assert_eq!(
        probe.log,
        [
            "control_lock_top",
            "turns_in_rest",
            "align_to_floor(false,)",
            "dynamic_camera",
            "control_lock_top",
            "control_lock_top",
        ]
    );
}

#[test]
fn a_form_that_does_not_turn_is_not_aligned() {
    let mut probe = fresh();
    let _ = update_rest_with(&mut probe, SLOT, true);
    assert_eq!(count(&probe, "align_to_floor"), 0);
}

#[test]
fn updating_a_rest_without_the_turn_clears_the_override() {
    let mut probe = fresh();
    assert!(update_rest_with(&mut probe, SLOT, false));
    assert_eq!(
        probe.log[..2],
        ["dynamic_camera", "set_camera_override(7, 0)"]
    );
    assert_eq!(count(&probe, "turns_in_rest"), 0);
}

#[test]
#[should_panic(expected = "rest: the player has no dynamic camera")]
fn updating_a_rest_without_the_turn_and_a_camera_panics() {
    let mut probe = fresh();
    set("no_camera", 1);
    let _ = update_rest_with(&mut probe, SLOT, false);
}

#[test]
fn the_update_answers_whether_no_lock_holds() {
    for (lock, answer) in [(0, true), (1, false), (4, false)] {
        let mut probe = fresh();
        set("lock", lock);
        if lock == 4 {
            set("has_target", 1);
        }
        assert_eq!(update_rest(&mut probe, SLOT), answer, "lock {lock}");
    }
}

#[test]
fn update_rest_turns_to_the_target() {
    let mut probe = fresh();
    let _ = update_rest(&mut probe, SLOT);
    assert_eq!(count(&probe, "turns_in_rest"), 1);
}

// ---- the state tables ----

type Hook = StateHook<AttackProbe>;

fn same(a: Hook, b: Hook) -> bool {
    std::ptr::fn_addr_eq(a, b)
}

#[test]
fn the_locked_table_names_its_functions() {
    assert!(same(
        rest_locked_hook(StateScript::Exit),
        rest_exit::<AttackProbe>
    ));
    assert!(same(
        rest_locked_hook(StateScript::Enter),
        rest_locked_enter::<AttackProbe>
    ));
    assert!(same(
        rest_locked_hook(StateScript::Update),
        rest_update::<AttackProbe>
    ));
    assert!(same(
        rest_locked_hook(StateScript::Interrupt),
        rest_answer_interrupt::<AttackProbe>
    ));
}

#[test]
fn the_waiting_table_names_its_functions() {
    assert!(same(
        rest_waiting_hook(StateScript::Exit),
        rest_exit::<AttackProbe>
    ));
    assert!(same(
        rest_waiting_hook(StateScript::Enter),
        rest_waiting_enter::<AttackProbe>
    ));
    assert!(same(
        rest_waiting_hook(StateScript::Update),
        rest_update::<AttackProbe>
    ));
    assert!(same(
        rest_waiting_hook(StateScript::Interrupt),
        rest_answer_interrupt::<AttackProbe>
    ));
}

#[test]
fn the_listening_table_names_its_functions() {
    assert!(same(
        rest_listening_hook(StateScript::Exit),
        rest_listening_exit::<AttackProbe>
    ));
    assert!(same(
        rest_listening_hook(StateScript::Enter),
        rest_listening_enter::<AttackProbe>
    ));
    assert!(same(
        rest_listening_hook(StateScript::Update),
        rest_listening_update::<AttackProbe>
    ));
    assert!(same(
        rest_listening_hook(StateScript::Interrupt),
        rest_answer_interrupt::<AttackProbe>
    ));
}

#[test]
fn the_three_tables_differ_where_the_states_do() {
    assert!(!same(
        rest_locked_hook(StateScript::Enter),
        rest_waiting_hook(StateScript::Enter)
    ));
    assert!(!same(
        rest_locked_hook(StateScript::Enter),
        rest_listening_hook(StateScript::Enter)
    ));
    assert!(!same(
        rest_locked_hook(StateScript::Update),
        rest_listening_hook(StateScript::Update)
    ));
    assert!(!same(
        rest_waiting_hook(StateScript::Exit),
        rest_listening_hook(StateScript::Exit)
    ));
    assert!(same(
        rest_locked_hook(StateScript::Update),
        rest_waiting_hook(StateScript::Update)
    ));
}
