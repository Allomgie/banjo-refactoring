//! Unit tests of the ledge states: the tests that lead from one state to the next, the session's
//! start and end, the shimmy's vector and sound, the fidgets, the six updates' decisions and the
//! six state tables.

use super::*;
use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
use crate::actors::player::states::walk::probe::{clear_answers, set_answer};
use bt_assets::anim::AnimationSettings;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_render::animation::controller::PlaybackType;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static INTS: RefCell<BTreeMap<&'static str, i64>> = const { RefCell::new(BTreeMap::new()) };
    static FLOATS: RefCell<BTreeMap<&'static str, f32>> = const { RefCell::new(BTreeMap::new()) };
}

fn set(key: &'static str, value: i64) {
    INTS.with(|map| {
        map.borrow_mut().insert(key, value);
    });
}

fn set_f(key: &'static str, value: f32) {
    FLOATS.with(|map| {
        map.borrow_mut().insert(key, value);
    });
}

fn int(key: &'static str) -> i64 {
    INTS.with(|map| map.borrow().get(key).copied().unwrap_or(0))
}

fn float(key: &'static str) -> f32 {
    FLOATS.with(|map| map.borrow().get(key).copied().unwrap_or(0.0))
}

/// The unit's services on the attack states' probe: a log, and answers from `set` and `set_f`.
impl LedgeServices for AttackProbe {
    fn previous_is(&mut self, _: PlayerSlot, class: StateClass) -> bool {
        self.log.push(format!("previous_is{:?}", (class,)));
        int("previous_is") != 0
    }
    fn next_is(&mut self, _: PlayerSlot, class: StateClass) -> bool {
        self.log.push(format!("next_is{:?}", (class,)));
        int("next_is") != 0
    }
    fn is_split_up(&mut self, _: PlayerSlot) -> bool {
        self.log.push("is_split_up".to_string());
        int("is_split_up") != 0
    }
    fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("stick_angle_in_view".to_string());
        float("angle")
    }
    fn ledge_yaw(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("ledge_yaw".to_string());
        float("yaw")
    }
    fn ledge_probe(&mut self, _: PlayerSlot) -> LedgeProbe {
        self.log.push("ledge_probe".to_string());
        match int("probe") {
            4 => LedgeProbe::FloorBelow,
            _ => LedgeProbe::Found,
        }
    }
    fn ledge_room_clear(&mut self, _: PlayerSlot) -> bool {
        self.log.push("ledge_room_clear".to_string());
        int("room") != 0
    }
    fn collision_mode(&mut self, _: PlayerSlot) -> CollisionMode {
        self.log.push("collision_mode".to_string());
        CollisionMode(int("mode") as i32)
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, mode: CollisionMode) {
        self.log.push(format!("set_collision_mode{:?}", (mode.0,)));
    }
    fn set_state_camera(&mut self, _: PlayerSlot, mode: DynamicMode) {
        self.log.push(format!("set_state_camera{:?}", (mode.0,)));
    }
    fn clear_forced_camera(&mut self, _: PlayerSlot) {
        self.log.push("clear_forced_camera".to_string());
    }
    fn dynamic_camera(&mut self, _: PlayerSlot) -> Option<CameraRef> {
        self.log.push("dynamic_camera".to_string());
        (int("camera") != 0).then_some(CameraRef(1))
    }
    fn set_target_mode(&mut self, _: CameraRef, mode: TargetMode) {
        self.log.push(format!("set_target_mode{:?}", (mode.0,)));
    }
    fn set_floor_tint_mode(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("set_floor_tint_mode{:?}", (mode,)));
    }
    fn set_shadow_enabled(&mut self, _: PlayerSlot, enabled: i32) {
        self.log.push(format!("set_shadow_enabled{:?}", (enabled,)));
    }
    fn set_root_motion_mode(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("set_root_motion_mode{:?}", (mode,)));
    }
    fn set_expression_after(&mut self, _: PlayerSlot, expression: i32, delay: f32) {
        self.log
            .push(format!("set_expression_after{:?}", (expression, delay)));
    }
    fn play_voice_random(
        &mut self,
        _: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    ) {
        self.log.push(format!(
            "play_voice_random{:?}",
            (sound, pitch_min, pitch_max, volume_min, volume_max)
        ));
    }
    fn play_effect(&mut self, _: PlayerSlot, sound: i32, pitch: f32) {
        self.log.push(format!("play_effect{:?}", (sound, pitch)));
    }
    fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
        self.log.push("transformation".to_string());
        TransformationId(int("transformation") as u8)
    }
    fn next_int_in(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("next_int_in{:?}", (low, high)));
        int("random_int") as i32
    }
    fn next_float_in(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("next_float_in{:?}", (low, high)));
        float("random_float")
    }
    fn leave_rest(&mut self, _: PlayerSlot) {
        self.log.push("leave_rest".to_string());
    }
    fn enter_rest_with(&mut self, _: PlayerSlot, face_target: bool) {
        self.log
            .push(format!("enter_rest_with{:?}", (face_target,)));
    }
    fn update_rest_with(&mut self, _: PlayerSlot, face_target: bool) -> bool {
        self.log
            .push(format!("update_rest_with{:?}", (face_target,)));
        int("rest_done") != 0
    }
}

thread_local! {
    static LOADED: RefCell<LedgeTables> = RefCell::new(LedgeTables::default());
}

impl LedgeTablesWorld for AttackProbe {
    fn ledge_tables(&self) -> &LedgeTables {
        // The tables live in a thread-local of the test; the probe hands out a leaked copy so the
        // borrow can outlive the cell (a test leaks a few bytes).
        let copy = LOADED.with(|tables| tables.borrow().clone());
        Box::leak(Box::new(copy))
    }
}

fn load_tables(sounds: &[i16], pair: &[u8], banjo: &[u8]) {
    LOADED.with(|tables| {
        *tables.borrow_mut() = LedgeTables {
            fidget_sounds: sounds.to_vec(),
            pair_fidgets: pair.to_vec(),
            banjo_fidgets: banjo.to_vec(),
        };
    });
}

/// Installs a sine table that the test computes (the game reads it from the ROM at start-up).
fn install_sine_table() {
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| {
            let exact = match k {
                0 | 1024 => Some(0.0),
                512 => Some(1.0),
                1536 => Some(-1.0),
                _ => None,
            };
            exact
                .unwrap_or_else(|| (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin())
                .to_bits()
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
}

fn fresh() -> AttackProbe {
    install_sine_table();
    clear_answers();
    INTS.with(|map| map.borrow_mut().clear());
    FLOATS.with(|map| map.borrow_mut().clear());
    load_tables(
        &[0x11, 0x22, 0x33],
        &[1, 2, 3, 4, 1, 2, 3, 4],
        &[2, 3, 4, 1, 2],
    );
    AttackProbe::new()
}

fn state_asked(state: i32) -> String {
    format!("set_state{:?}", (PlayerStateId(state),))
}

/// The animation passes `mark` in this frame.
fn at(probe: &mut AttackProbe, mark: f32) {
    let controller = probe.me().animation.controller_mut();
    controller.set_timer(mark - 0.001);
    controller.set_animation_timer(mark + 0.001);
}

/// The animation is `time` seconds on and did not move this frame.
fn timer(probe: &mut AttackProbe, time: f32) {
    let controller = probe.me().animation.controller_mut();
    controller.set_timer(time);
    controller.set_animation_timer(time);
}

/// The animation `id` plays, 3 seconds long (a restart makes it 1).
fn playing(probe: &mut AttackProbe, id: i32) {
    let settings = AnimationSettings::new(0);
    probe.me().animation.play_loop_smooth(&settings, id, 3.0);
}

fn stop(probe: &mut AttackProbe) {
    probe
        .me()
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
}

/// The log's lines that begin with `name`.
fn count(probe: &AttackProbe, name: &str) -> usize {
    probe.calls(name).len()
}

fn pressed(probe: &mut AttackProbe, buttons: &[ControllerButton]) {
    for button in buttons {
        probe.buttons.push(("button_pressed", *button));
    }
}

fn asked_states(probe: &AttackProbe) -> Vec<&str> {
    probe.calls("set_state")
}

#[test]
fn the_attack_needs_the_pair_together_and_b() {
    for (split, b, expected) in [
        (false, true, true),
        (false, false, false),
        (true, true, false),
        (true, false, false),
    ] {
        let mut probe = fresh();
        set("is_split_up", i64::from(split));
        if b {
            pressed(&mut probe, &[ControllerButton::B]);
        }
        assert_eq!(
            wants_ledge_attack(&mut probe, SLOT),
            expected,
            "{split} {b}"
        );
        let asks = probe
            .log
            .contains(&format!("button_pressed{:?}", (ControllerButton::B,)));
        assert_eq!(asks, !split, "B is asked only for the pair together");
    }
}

#[test]
fn the_pull_up_needs_a_and_room_and_asks_for_room_only_after_a() {
    for (a, room, expected) in [
        (true, true, true),
        (true, false, false),
        (false, true, false),
        (false, false, false),
    ] {
        let mut probe = fresh();
        set("room", i64::from(room));
        if a {
            pressed(&mut probe, &[ControllerButton::A]);
        }
        assert_eq!(wants_pull_up(&mut probe, SLOT), expected, "{a} {room}");
        assert_eq!(count(&probe, "ledge_room_clear"), usize::from(a));
    }
}

#[test]
fn the_grip_holds_in_the_ledge_collision_without_floor_below() {
    for (mode, probe_state, expected) in [(7, 1, true), (7, 4, false), (1, 1, false), (8, 4, false)]
    {
        let mut probe = fresh();
        set("mode", mode);
        set("probe", probe_state);
        assert_eq!(
            still_hanging(&mut probe, SLOT),
            expected,
            "{mode} {probe_state}"
        );
        assert_eq!(count(&probe, "ledge_probe"), usize::from(mode == 7));
    }
}

#[test]
fn the_player_shimmies_while_it_moves_horizontally() {
    let mut probe = fresh();
    assert!(!shimmying(&mut probe, SLOT));
    probe
        .me()
        .physics
        .set_velocity(Some(&Vec3::new(0.0, 50.0, 0.0)));
    assert!(!shimmying(&mut probe, SLOT), "the height is no shimmy");
    probe
        .me()
        .physics
        .set_velocity(Some(&Vec3::new(0.0, 0.0, -0.5)));
    assert!(shimmying(&mut probe, SLOT));
}

fn shimmy_with(distance: f32, angle: f32, yaw: f32) -> (Vec3, u32, AttackProbe) {
    let mut probe = fresh();
    probe.me().stick.distance = distance;
    set_f("angle", angle);
    set_f("yaw", yaw);
    probe.me().scratch.words[0] = 77;
    let vector = shimmy_vector(&mut probe, SLOT);
    let word = probe.me().scratch.words[0];
    (vector, word, probe)
}

fn along(yaw: f32, speed: f32) -> Vec3 {
    let mut expected = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut expected, yaw, speed);
    expected
}

#[test]
fn no_stick_is_no_shimmy_and_asks_nothing() {
    let (vector, word, probe) = shimmy_with(0.0, 90.0, 0.0);
    assert_eq!(vector, Vec3::ZERO);
    assert_eq!(word, 77);
    assert!(probe.log.is_empty());
}

#[test]
fn a_stick_along_the_normal_is_no_shimmy_within_ten_degrees() {
    for difference in [0.0, 5.0, 9.0, 175.0, 171.0, 180.0, -5.0, -175.0, -171.0] {
        let (vector, word, _) = shimmy_with(0.5, 20.0 + difference, 20.0);
        assert_eq!(vector, Vec3::ZERO, "{difference}");
        assert_eq!(word, 77, "{difference}: the side stays");
    }
}

#[test]
fn a_stick_across_the_wall_shimmies_to_its_side() {
    for (difference, side, turn) in [
        (10.0, -1_i32, 90.0),
        (45.0, -1, 90.0),
        (90.0, -1, 90.0),
        (100.0, -1, 90.0),
        (169.0, -1, 90.0),
        (-10.0, 1, -90.0),
        (-90.0, 1, -90.0),
        (-169.0, 1, -90.0),
    ] {
        let (vector, word, _) = shimmy_with(0.25, 30.0 + difference, 30.0);
        assert_eq!(word, side as u32, "{difference}");
        assert_eq!(
            vector,
            along(30.0 + turn, 40.0 + 160.0 * 0.25),
            "{difference}"
        );
    }
}

#[test]
fn the_shimmy_is_faster_the_further_the_stick_is() {
    for (distance, speed) in [(0.0625, 50.0), (0.5, 120.0), (1.0, 200.0)] {
        let (vector, _, _) = shimmy_with(distance, 90.0, 0.0);
        assert_eq!(vector, along(90.0, speed), "{distance}");
        assert_eq!(vector.y, 0.0);
    }
}

#[test]
fn the_session_starts_only_from_outside_it() {
    let mut probe = fresh();
    set("previous_is", 1);
    enter_ledge_session(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        vec![format!("previous_is{:?}", (StateClass::LEDGE_HANG,))]
    );
}

#[test]
fn the_session_starts_in_the_ledge_collision_facing_the_wall() {
    for free in [false, true] {
        let mut probe = fresh();
        set_f("yaw", 123.0);
        set_answer("apart_and_backpack_free", i64::from(free));
        probe.me().scratch.words[0] = 9;
        probe.me().yaw.angle = 5.0;
        enter_ledge_session(&mut probe, SLOT);
        let mut expected = vec![
            format!("previous_is{:?}", (StateClass::LEDGE_HANG,)),
            "save_hit_spheres".to_string(),
        ];
        expected.extend(
            [
                "set_hit_radius(0, 32.0)",
                "set_hit_height(0, 30.0)",
                "set_hit_radius(1, 28.0)",
                "set_hit_height(1, 30.0)",
                "set_collision_mode(7,)",
                "ledge_yaw",
                "apart_and_backpack_free",
            ]
            .map(String::from),
        );
        if free {
            expected.push("set_backpack_pose(4,)".to_string());
        }
        expected.extend(
            [
                "set_state_camera(21,)",
                "set_floor_tint_mode(3,)",
                "set_shadow_enabled(0,)",
            ]
            .map(String::from),
        );
        assert_eq!(probe.log, expected, "{free}");
        assert_eq!(probe.me().yaw.ideal, 123.0);
        assert_eq!(probe.me().yaw.angle, 123.0);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(probe.me().scratch.byte(12), 2);
        assert_eq!(probe.me().scratch.byte(13), 0);
    }
}

#[test]
fn the_session_ends_only_towards_outside_it() {
    let mut probe = fresh();
    set("next_is", 1);
    leave_ledge_session(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        vec![format!("next_is{:?}", (StateClass::LEDGE_HANG,))]
    );
}

#[test]
fn the_session_ends_with_the_sweep_when_the_collision_is_the_ledge() {
    for (mode, free) in [(7, false), (7, true), (1, true), (8, false)] {
        let mut probe = fresh();
        set("mode", mode);
        set_answer("apart_and_backpack_free", i64::from(free));
        leave_ledge_session(&mut probe, SLOT);
        let mut expected = vec![
            format!("next_is{:?}", (StateClass::LEDGE_HANG,)),
            "restore_hit_spheres".to_string(),
            "collision_mode".to_string(),
        ];
        if mode == 7 {
            expected.push("set_collision_mode(1,)".to_string());
        }
        expected.push("apart_and_backpack_free".to_string());
        if free {
            expected.push("set_backpack_pose(3,)".to_string());
        }
        expected.extend(
            [
                "clear_forced_camera",
                "set_floor_tint_mode(-1,)",
                "set_shadow_enabled(1,)",
            ]
            .map(String::from),
        );
        assert_eq!(probe.log, expected, "{mode} {free}");
    }
}

#[test]
fn the_sound_countdown_and_index_start_at_two_and_zero() {
    let mut probe = fresh();
    probe.me().scratch.set_byte(12, 77);
    probe.me().scratch.set_byte(13, 2);
    reset_fidget_sound(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.byte(12), 2);
    assert_eq!(probe.me().scratch.byte(13), 0);
}

#[test]
fn the_fidget_sound_counts_down_and_plays_on_zero() {
    for countdown in [2_u8, 1] {
        let mut probe = fresh();
        probe.me().scratch.set_byte(12, countdown);
        play_fidget_sound(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.byte(12), countdown - 1);
        assert!(probe.log.is_empty(), "{countdown}");
    }
    let mut probe = fresh();
    probe.me().scratch.set_byte(12, 0);
    probe.me().scratch.set_byte(13, 1);
    set("random_int", 2);
    set_f("random_float", 0.9);
    play_fidget_sound(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.byte(12), 2);
    assert_eq!(probe.me().scratch.byte(13), 2);
    assert_eq!(
        probe.log,
        vec![
            "next_int_in(1, 3)".to_string(),
            "next_float_in(0.8, 1.0)".to_string(),
            "play_voice_with_volume(34, 0.9, 10000)".to_string(),
        ]
    );
}

#[test]
fn the_countdown_wraps_below_zero_and_the_index_wraps_at_three() {
    let mut probe = fresh();
    probe.me().scratch.set_byte(12, 0);
    probe.me().scratch.set_byte(13, 2);
    set("random_int", 1);
    play_fidget_sound(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.byte(13), 0);
    assert!(
        probe
            .log
            .contains(&"play_voice_with_volume(51, 0.0, 10000)".to_string())
    );
    probe.me().scratch.set_byte(12, 0);
    set("random_int", 0);
    probe.log.clear();
    play_fidget_sound(&mut probe, SLOT);
    assert_eq!(
        probe.me().scratch.byte(12),
        0,
        "the sound plays on a new 0 as well"
    );
    assert!(
        probe
            .log
            .contains(&"play_voice_with_volume(17, 0.0, 10000)".to_string())
    );
}

#[test]
#[should_panic(expected = "ledge: the fidget sound 3 lies outside its table")]
fn a_sound_index_beyond_the_table_panics() {
    let mut probe = fresh();
    probe.me().scratch.set_byte(12, 0);
    probe.me().scratch.set_byte(13, 3);
    play_fidget_sound(&mut probe, SLOT);
}

#[test]
fn the_velocity_is_set_or_cleared() {
    let mut probe = fresh();
    set_hang_velocity(&mut probe, SLOT, Some(&Vec3::new(1.0, 2.0, 3.0)));
    assert_eq!(probe.me().physics.velocity(), Vec3::new(1.0, 2.0, 3.0));
    set_hang_velocity(&mut probe, SLOT, None);
    assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
}

#[test]
fn the_shimmy_becomes_the_velocity() {
    let mut probe = fresh();
    probe.me().stick.distance = 1.0;
    set_f("angle", 90.0);
    apply_shimmy(&mut probe, SLOT);
    assert_eq!(probe.me().physics.velocity(), along(90.0, 200.0));
}

#[test]
fn the_player_faces_the_wall_with_its_ideal_yaw_only() {
    let mut probe = fresh();
    probe.me().yaw.angle = 10.0;
    set_f("yaw", 200.0);
    face_ledge(&mut probe, SLOT);
    assert_eq!(probe.me().yaw.ideal, 200.0);
    assert_eq!(probe.me().yaw.angle, 10.0);
}

#[test]
fn the_shimmy_animation_follows_the_side() {
    let mut probe = fresh();
    for (word, animation) in [(1_u32, 6), (0, 6), (u32::MAX, 0x51), (5, 6)] {
        probe.me().scratch.words[0] = word;
        assert_eq!(shimmy_animation(&probe, SLOT), animation, "{word:#x}");
    }
}

#[test]
fn the_tables_start_from_the_position_and_wrap_at_their_length() {
    let table = [5, 6, 7];
    let mut position = 0;
    assert_eq!(next_fidget_from(&table, 3, &mut position), LedgeFidget(5));
    assert_eq!(next_fidget_from(&table, 3, &mut position), LedgeFidget(6));
    assert_eq!(next_fidget_from(&table, 3, &mut position), LedgeFidget(7));
    assert_eq!(position, 3);
    assert_eq!(next_fidget_from(&table, 3, &mut position), LedgeFidget(5));
    assert_eq!(position, 1);
    let mut beyond = 9;
    assert_eq!(next_fidget_from(&table, 3, &mut beyond), LedgeFidget(5));
    assert_eq!(beyond, 1);
}

#[test]
#[should_panic(expected = "ledge: the fidget position lies outside its table")]
fn a_table_shorter_than_its_length_panics() {
    let mut position = 2;
    let _ = next_fidget_from(&[1, 2], 3, &mut position);
}

#[test]
fn banjo_alone_reads_its_own_table_of_five() {
    let mut probe = fresh();
    set("transformation", i64::from(TransformationId::BANJO.0));
    probe.me().scratch.words[2] = 4;
    assert_eq!(next_fidget(&mut probe, SLOT), LedgeFidget(2));
    assert_eq!(probe.me().scratch.words[2], 5);
    assert_eq!(
        next_fidget(&mut probe, SLOT),
        LedgeFidget(2),
        "back to the first"
    );
    assert_eq!(probe.me().scratch.words[2], 1);
}

#[test]
fn the_pair_reads_its_table_of_eight() {
    let mut probe = fresh();
    set(
        "transformation",
        i64::from(TransformationId::BANJO_KAZOOIE.0),
    );
    probe.me().scratch.words[2] = 7;
    assert_eq!(next_fidget(&mut probe, SLOT), LedgeFidget(4));
    assert_eq!(probe.me().scratch.words[2], 8);
    assert_eq!(next_fidget(&mut probe, SLOT), LedgeFidget(1));
    assert_eq!(probe.me().scratch.words[2], 1);
    assert_eq!(count(&probe, "transformation"), 2);
}

fn fidget_started(old: u32, new: u32, free: bool) -> AttackProbe {
    let mut probe = fresh();
    set_answer("apart_and_backpack_free", i64::from(free));
    probe.me().scratch.words[1] = old;
    set_fidget(&mut probe, SLOT, LedgeFidget(new));
    probe
}

#[test]
fn leaving_the_swing_hangs_the_backpack_unless_free() {
    for (free, pose) in [(false, 1), (true, 0)] {
        let probe = fidget_started(1, 2, free);
        assert_eq!(count(&probe, "set_backpack_pose"), pose, "{free}");
        if !free {
            assert_eq!(probe.log[1], "set_backpack_pose(1,)");
        }
    }
}

#[test]
fn leaving_the_squawk_or_the_talking_swing_relaxes_the_face() {
    for old in [3, 4] {
        let probe = fidget_started(old, 2, true);
        assert_eq!(probe.log[0], "set_expression_after(0, 0.2)", "{old}");
    }
    for old in [0, 2, 5] {
        let probe = fidget_started(old, 2, true);
        assert_eq!(count(&probe, "set_expression_after"), 0, "{old}");
        assert_eq!(count(&probe, "set_backpack_pose"), 0, "{old}");
    }
}

#[test]
fn every_fidget_is_stored_with_its_animation() {
    for (fidget, expression, animation, duration) in [
        (1_u32, Some(0), 0x52, 1.8_f32),
        (2, None, 0x55, 4.5),
        (3, Some(1), 0x56, 5.0),
        (4, Some(1), 0x52, 2.0),
    ] {
        let mut probe = fidget_started(0, fidget, true);
        assert_eq!(probe.me().scratch.words[1], fidget);
        let set_expression = probe.calls("set_expression(");
        assert_eq!(
            set_expression,
            expression
                .map(|value| format!("set_expression({value},)"))
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        );
        assert_eq!(probe.me().animation.controller().animation_id(), animation);
        assert_eq!(probe.me().animation.controller().duration(), duration);
    }
}

#[test]
fn only_the_swing_hangs_the_backpack_lower_when_it_starts() {
    for (new, free, poses) in [
        (1, false, vec!["set_backpack_pose(5,)"]),
        (1, true, vec![]),
        (2, false, vec![]),
    ] {
        let probe = fidget_started(0, new, free);
        assert_eq!(probe.calls("set_backpack_pose"), poses, "{new} {free}");
    }
}

#[test]
fn no_fidget_and_unknown_ones_start_no_animation() {
    for new in [0, 5, 200] {
        let mut probe = fidget_started(2, new, true);
        assert_eq!(probe.me().scratch.words[1], new);
        assert_eq!(count(&probe, "set_expression"), 0);
        assert_eq!(count(&probe, "animation_settings"), 0);
        assert!(!probe.me().animation.is_stopped() || new == 0 || new == 5 || new == 200);
    }
}

fn hook_is<W>(got: StateHook<W>, expected: StateHook<W>) -> bool {
    std::ptr::fn_addr_eq(got, expected)
}

#[test]
fn the_hooks_hand_out_their_four_functions() {
    type P = AttackProbe;
    let interrupt: StateHook<P> = <P as AttackServices>::answer_interrupt;
    type Table = (fn(StateScript) -> StateHook<P>, [StateHook<P>; 3]);
    let tables: [Table; 6] = [
        (
            ledge_attack_hook::<P>,
            [
                ledge_attack_exit::<P>,
                ledge_attack_enter::<P>,
                ledge_attack_update::<P>,
            ],
        ),
        (
            pull_up_hook::<P>,
            [pull_up_exit::<P>, pull_up_enter::<P>, pull_up_update::<P>],
        ),
        (
            ledge_grab_hook::<P>,
            [
                ledge_exit::<P>,
                ledge_grab_enter::<P>,
                ledge_grab_update::<P>,
            ],
        ),
        (
            shimmy_hook::<P>,
            [ledge_exit::<P>, shimmy_enter::<P>, shimmy_update::<P>],
        ),
        (
            ledge_hang_hook::<P>,
            [
                ledge_hang_exit::<P>,
                ledge_hang_enter::<P>,
                ledge_hang_update::<P>,
            ],
        ),
        (
            ledge_rest_hook::<P>,
            [
                ledge_rest_exit::<P>,
                ledge_rest_enter::<P>,
                ledge_rest_update::<P>,
            ],
        ),
    ];
    for (index, (hook, [exit, enter, update])) in tables.into_iter().enumerate() {
        assert!(hook_is(hook(StateScript::Exit), exit), "{index} exit");
        assert!(hook_is(hook(StateScript::Enter), enter), "{index} enter");
        assert!(hook_is(hook(StateScript::Update), update), "{index} update");
        assert!(
            hook_is(hook(StateScript::Interrupt), interrupt),
            "{index} interrupt"
        );
    }
}

/// Runs a state's enter or update on a fresh probe set up by `setup`, and returns the probe.
fn run(
    function: fn(&mut AttackProbe, PlayerSlot),
    setup: impl FnOnce(&mut AttackProbe),
) -> AttackProbe {
    let mut probe = fresh();
    setup(&mut probe);
    function(&mut probe, SLOT);
    probe
}

fn modes(animation: i32, physics: i32) -> String {
    format!(
        "set_modes{:?}",
        (
            PlayerAnimUpdateMode(animation),
            YawUpdateMode(1),
            TurnMode(3),
            PlayerPhysicsMode(physics)
        )
    )
}

#[test]
fn the_attack_enter_picks_the_animation_of_the_side() {
    for (word, animation) in [(0_u32, 0x0D), (1, 0x0D), (u32::MAX, 0x1E)] {
        let mut probe = run(ledge_attack_enter, |probe| {
            set("previous_is", 1);
            probe.me().scratch.words[0] = word;
            probe
                .me()
                .physics
                .set_velocity(Some(&Vec3::new(1.0, 1.0, 1.0)));
        });
        assert_eq!(
            probe.me().animation.controller().animation_id(),
            animation,
            "{word:#x}"
        );
        assert_eq!(probe.me().animation.controller().duration(), 1.3);
        assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
        assert_eq!(
            probe.log[1..],
            [
                modes(1, 13).as_str(),
                "set_expression(1,)",
                "set_hit_radius(2, 30.0)",
                "set_hit_height(2, 10.0)"
            ]
        );
    }
}

#[test]
fn the_attack_exit_ends_the_session_and_closes_the_third_sphere() {
    let probe = run(ledge_attack_exit, |_| set("next_is", 1));
    assert_eq!(
        probe.log[1..],
        ["set_expression(0,)", "set_hit_radius(2, 0.0)"]
    );
}

/// What an update asked for: the state it set.
fn outcome(probe: &AttackProbe) -> String {
    let asked = asked_states(probe);
    assert_eq!(asked.len(), 1, "one state change: {asked:?}");
    asked[0].to_string()
}

fn hanging(probe: &mut AttackProbe) {
    set("mode", 7);
    set("probe", 1);
    let _ = probe;
}

#[test]
fn the_attack_update_waits_for_its_animation_to_lead_on() {
    let probe = run(ledge_attack_update, |probe| {
        hanging(probe);
        set_f("yaw", 44.0);
        timer(probe, 0.5);
        pressed(
            probe,
            &[
                ControllerButton::A,
                ControllerButton::B,
                ControllerButton::Z,
            ],
        );
        set("room", 1);
    });
    assert_eq!(outcome(&probe), state_asked(0), "nothing before 0.6329");
    assert_eq!(count(&probe, "stick_angle_in_view"), 0);
}

#[test]
fn the_attack_update_returns_to_the_hang_when_stopped() {
    let mut probe = run(ledge_attack_update, |probe| {
        hanging(probe);
        stop(probe);
    });
    assert_eq!(outcome(&probe), state_asked(0xA6));
    assert_eq!(probe.me().yaw.ideal, 0.0);
}

#[test]
fn the_attack_update_gives_its_two_sounds() {
    for (mark, pitch) in [(0.1233, "1.15"), (0.3, "1.1")] {
        let probe = run(ledge_attack_update, |probe| {
            hanging(probe);
            at(probe, mark);
        });
        assert_eq!(
            probe.calls("play_effect_with_volume"),
            [format!("play_effect_with_volume(17452, {pitch}, 22000)")]
        );
    }
}

#[test]
fn the_attack_update_after_the_mark_picks_the_last_request_in_its_order() {
    // (stick across the wall, A with room, B together, Z) -> state
    for (stick, pull_up, attack, z, expected) in [
        (false, false, false, false, 0),
        (true, false, false, false, 0xA7),
        (false, true, false, false, 0xAA),
        (true, true, false, false, 0xAA),
        (true, true, true, false, 0xA9),
        (false, false, true, false, 0xA9),
        (false, false, false, true, 0x2F),
        (true, true, true, true, 0x2F),
    ] {
        let probe = run(ledge_attack_update, |probe| {
            hanging(probe);
            timer(probe, 0.7);
            if stick {
                probe.me().stick.distance = 1.0;
                set_f("angle", 90.0);
            }
            set("room", i64::from(pull_up));
            if pull_up {
                pressed(probe, &[ControllerButton::A]);
            }
            if attack {
                pressed(probe, &[ControllerButton::B]);
            }
            if z {
                pressed(probe, &[ControllerButton::Z]);
            }
        });
        assert_eq!(
            outcome(&probe),
            state_asked(expected),
            "{stick} {pull_up} {attack} {z}"
        );
    }
}

#[test]
fn the_attack_update_falls_when_the_grip_is_lost_at_any_time() {
    for (mode, probe_state) in [(7, 4), (1, 1)] {
        let probe = run(ledge_attack_update, |probe| {
            set("mode", mode);
            set("probe", probe_state);
            timer(probe, 0.1);
        });
        assert_eq!(outcome(&probe), state_asked(0x2F), "{mode} {probe_state}");
    }
}

#[test]
fn the_attack_update_tests_the_grip_after_the_buttons() {
    let probe = run(ledge_attack_update, |probe| {
        hanging(probe);
        timer(probe, 0.7);
    });
    let log = &probe.log;
    let button = log
        .iter()
        .rposition(|line| line.starts_with("button_pressed"))
        .unwrap();
    let grip = log
        .iter()
        .position(|line| line == "collision_mode")
        .unwrap();
    assert!(button < grip);
}

#[test]
fn the_pull_up_enter_freezes_the_physics_and_holds_the_camera_target() {
    let mut probe = run(pull_up_enter, |probe| {
        set("previous_is", 1);
        set("camera", 1);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(1.0, 1.0, 1.0)));
    });
    assert_eq!(probe.me().animation.controller().animation_id(), 0x12);
    assert_eq!(probe.me().animation.controller().duration(), 1.7);
    assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
    assert_eq!(
        probe.log[1..],
        [
            modes(1, 7).as_str(),
            "set_collision_mode(8,)",
            "set_root_motion_mode(2,)",
            "dynamic_camera",
            "set_target_mode(6,)",
        ]
    );
}

#[test]
#[should_panic(expected = "ledge: pull-up without a dynamic camera")]
fn the_pull_up_without_a_dynamic_camera_panics() {
    let _ = run(pull_up_enter, |_| set("previous_is", 1));
}

#[test]
fn the_pull_up_exit_sweeps_again_and_resets_the_root_motion() {
    let probe = run(pull_up_exit, |_| set("next_is", 1));
    assert_eq!(
        probe.log[1..],
        ["set_collision_mode(1,)", "set_root_motion_mode(1,)"]
    );
}

#[test]
fn the_pull_up_update_gives_two_voices_and_ends_in_the_idle() {
    for (mark, sound, volume) in [(0.2, 0x583, 20000), (0.7, 0x584, 12000)] {
        let probe = run(pull_up_update, |probe| at(probe, mark));
        assert_eq!(
            probe.calls("play_voice_random"),
            [format!(
                "play_voice_random{:?}",
                (sound, 0.95_f32, 1.05_f32, volume, volume)
            )]
        );
        assert_eq!(outcome(&probe), state_asked(0));
    }
    let probe = run(pull_up_update, |probe| {
        set_f("yaw", 8.0);
        stop(probe);
    });
    assert_eq!(outcome(&probe), state_asked(1));
    assert_eq!(count(&probe, "play_voice_random"), 0);
}

#[test]
fn the_grab_enter_gives_the_voice_of_the_state_before() {
    for (previous, sound, volume) in [
        (0x2F, 0x58E, 26000),
        (0x30, 0x584, 12000),
        (0, 0x584, 12000),
    ] {
        let mut probe = run(ledge_grab_enter, |probe| {
            set("previous_is", 1);
            probe.set("previous_state", previous);
        });
        assert_eq!(probe.me().animation.controller().animation_id(), 0x13);
        assert_eq!(probe.me().animation.controller().duration(), 0.8);
        assert_eq!(
            probe.log[1..],
            [
                modes(1, 13).as_str(),
                "previous_state",
                &format!(
                    "play_voice_random{:?}",
                    (sound, 0.95_f32, 1.05_f32, volume, volume)
                ),
            ],
            "{previous:#x}"
        );
    }
}

#[test]
fn the_grab_update_leads_on_after_the_first_third_in_its_own_order() {
    // (A with room, shimmy, B, Z) -> state
    for (pull_up, shimmy, attack, z, expected) in [
        (false, false, false, false, 0),
        (true, false, false, false, 0xAA),
        (false, true, false, false, 0xA7),
        (true, true, false, false, 0xA7),
        (true, true, true, false, 0xA9),
        (false, false, true, false, 0xA9),
        (false, false, false, true, 0x2F),
    ] {
        let probe = run(ledge_grab_update, |probe| {
            timer(probe, 0.4);
            set("room", 1);
            if shimmy {
                probe.me().stick.distance = 1.0;
                set_f("angle", 90.0);
            }
            if pull_up {
                pressed(probe, &[ControllerButton::A]);
            }
            if attack {
                pressed(probe, &[ControllerButton::B]);
            }
            if z {
                pressed(probe, &[ControllerButton::Z]);
            }
        });
        assert_eq!(
            outcome(&probe),
            state_asked(expected),
            "{pull_up} {shimmy} {attack} {z}"
        );
    }
}

#[test]
fn the_grab_update_asks_for_nothing_before_a_third_and_hangs_when_stopped() {
    let probe = run(ledge_grab_update, |probe| {
        timer(probe, 0.3);
        pressed(
            probe,
            &[
                ControllerButton::A,
                ControllerButton::B,
                ControllerButton::Z,
            ],
        );
        set("room", 1);
    });
    assert_eq!(outcome(&probe), state_asked(0));
    assert_eq!(count(&probe, "button_pressed"), 0);
    let probe = run(ledge_grab_update, |probe| {
        timer(probe, 0.4);
        pressed(probe, &[ControllerButton::Z]);
        stop(probe);
    });
    assert_eq!(outcome(&probe), state_asked(0xA6), "the stop wins over Z");
}

#[test]
fn the_shimmy_enter_scales_the_animation_to_the_speed() {
    for (word, animation) in [(1_u32, 6), (u32::MAX, 0x51)] {
        let mut probe = run(shimmy_enter, |probe| {
            set("previous_is", 1);
            probe.me().scratch.words[0] = word;
        });
        let controller = probe.me().animation.controller();
        assert_eq!(controller.animation_id(), animation);
        assert_eq!(controller.duration(), 1.0);
        assert_eq!(controller.playback_type(), PlaybackType::Loop);
        assert_eq!(probe.log[1..], [modes(2, 13).as_str()]);
        let animation = &probe.me().animation;
        assert_eq!((animation.duration_min, animation.duration_max), (0.2, 2.0));
        assert_eq!((animation.speed_min, animation.speed_max), (40.0, 200.0));
        assert_eq!(
            (
                animation.relative_duration_min,
                animation.relative_duration_max
            ),
            (1.5, 0.65)
        );
    }
}

#[test]
fn the_shimmy_update_restarts_the_animation_of_the_other_side_only() {
    for (word, id, restarts) in [
        (1_u32, 6, false),
        (1, 0x51, true),
        (u32::MAX, 0x51, false),
        (u32::MAX, 6, true),
    ] {
        let mut probe = fresh();
        hanging(&mut probe);
        probe.me().scratch.words[0] = word;
        playing(&mut probe, id);
        shimmy_update(&mut probe, SLOT);
        let controller = probe.me().animation.controller();
        let wanted = if word == 1 { 6 } else { 0x51 };
        assert_eq!(controller.animation_id(), wanted, "{word:#x} {id}");
        assert_eq!(
            controller.duration(),
            if restarts { 1.0 } else { 3.0 },
            "{word:#x} {id}"
        );
    }
}

#[test]
fn the_shimmy_update_sounds_at_its_four_marks() {
    for (mark, expected) in [
        (0.15, vec!["play_effect_with_volume(1134, 0.77, 10000)"]),
        (0.65, vec!["play_effect_with_volume(1134, 0.87, 10000)"]),
    ] {
        let probe = run(shimmy_update, |probe| {
            hanging(probe);
            set("camera", 1);
            probe.me().scratch.words[0] = 1;
            playing(probe, 6);
            at(probe, mark);
        });
        assert_eq!(probe.calls("play_effect_with_volume"), expected, "{mark}");
        assert_eq!(count(&probe, "next_int_in"), 0);
    }
    for mark in [0.22, 0.72] {
        let mut probe = run(shimmy_update, |probe| {
            hanging(probe);
            probe.me().scratch.words[0] = 1;
            playing(probe, 6);
            probe.me().scratch.set_byte(12, 0);
            probe.me().scratch.set_byte(13, 0);
            at(probe, mark);
        });
        assert_eq!(count(&probe, "next_int_in"), 1, "{mark}");
        assert_eq!(count(&probe, "play_effect_with_volume"), 0);
        assert_eq!(probe.me().scratch.byte(13), 1);
    }
}

#[test]
fn the_shimmy_update_hangs_when_the_player_stands_still_and_leads_on_by_request() {
    // (moving, A with room, B together, Z, grip) -> state
    for (moving, pull_up, attack, z, grip, expected) in [
        (true, false, false, false, true, 0),
        (false, false, false, false, true, 0xA6),
        (true, true, false, false, true, 0xAA),
        (false, true, false, false, true, 0xAA),
        (true, false, true, false, true, 0xA9),
        (true, true, true, false, true, 0xA9),
        (true, false, false, true, true, 0x2F),
        (true, false, false, false, false, 0x2F),
        (false, false, false, false, false, 0x2F),
    ] {
        let probe = run(shimmy_update, |probe| {
            set("mode", if grip { 7 } else { 1 });
            set("probe", 1);
            set("room", 1);
            probe.me().scratch.words[0] = 1;
            playing(probe, 6);
            if moving {
                // The stick pushes along the ledge: the velocity the update sets is moving.
                probe.me().stick.distance = 1.0;
                set_f("angle", 90.0);
            }
            if pull_up {
                pressed(probe, &[ControllerButton::A]);
            }
            if attack {
                pressed(probe, &[ControllerButton::B]);
            }
            if z {
                pressed(probe, &[ControllerButton::Z]);
            }
        });
        assert_eq!(
            outcome(&probe),
            state_asked(expected),
            "{moving} {pull_up} {attack} {z} {grip}"
        );
    }
}

fn hang_update_with(fidget: u32, setup: impl FnOnce(&mut AttackProbe)) -> AttackProbe {
    run(ledge_hang_update, |probe| {
        hanging(probe);
        probe.me().scratch.words[1] = fidget;
        set("transformation", 1);
        setup(probe);
    })
}

#[test]
fn the_hang_enter_starts_with_the_swing() {
    let mut probe = run(ledge_hang_enter, |probe| {
        set("previous_is", 1);
        probe.me().scratch.words[1] = 9;
        probe.me().scratch.words[2] = 9;
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(1.0, 1.0, 1.0)));
    });
    assert_eq!(probe.me().scratch.words[1], 1);
    assert_eq!(probe.me().scratch.words[2], 0);
    assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
    assert_eq!(probe.me().animation.controller().animation_id(), 0x52);
    assert_eq!(probe.log[1], modes(1, 13));
}

#[test]
fn the_hang_exit_ends_the_fidget_before_the_session() {
    let mut probe = run(ledge_hang_exit, |probe| {
        set("next_is", 1);
        probe.me().scratch.words[1] = 3;
    });
    assert_eq!(probe.me().scratch.words[1], 0);
    assert_eq!(probe.log[0], "set_expression_after(0, 0.2)");
    assert_eq!(
        probe.log[1],
        format!("next_is{:?}", (StateClass::LEDGE_HANG,))
    );
}

#[test]
fn a_stopped_fidget_gives_way_to_the_next_of_the_table() {
    // The pair's test table is 1 2 3 4 1 2 3 4; position 5 holds the 2, then comes the 3.
    for fidget in [1_u32, 2, 3, 4] {
        let mut probe = hang_update_with(fidget, |probe| {
            stop(probe);
            probe.me().scratch.words[2] = 5;
        });
        assert_eq!(probe.me().scratch.words[1], 2, "{fidget}");
        assert_eq!(probe.me().scratch.words[2], 6);
        assert_eq!(count(&probe, "transformation"), 1);
    }
}

#[test]
fn a_running_fidget_stays() {
    for fidget in [1_u32, 2, 3, 4] {
        let mut probe = hang_update_with(fidget, |probe| timer(probe, 0.5));
        assert_eq!(probe.me().scratch.words[1], fidget);
        assert_eq!(count(&probe, "transformation"), 0);
    }
}

#[test]
fn an_unknown_fidget_never_ends() {
    for fidget in [0_u32, 5, 77] {
        let mut probe = hang_update_with(fidget, stop);
        assert_eq!(probe.me().scratch.words[1], fidget);
    }
}

#[test]
fn the_squawk_gives_its_cues_at_its_marks() {
    for (marks, expected) in [
        (vec![0.007], vec!["play_squawk"]),
        (
            vec![0.1983],
            vec![
                "play_effect_with_volume(1048, 1.8, 16000)",
                "rumble(Fading { start: 0.5, end: 0.25, duration: 0.4 },)",
            ],
        ),
        (
            vec![0.2302],
            vec![
                "play_effect_with_volume(1048, 1.8, 16000)",
                "rumble(Fading { start: 0.5, end: 0.25, duration: 0.4 },)",
            ],
        ),
        (
            vec![0.2502],
            vec!["play_effect_with_volume(1093, 1.0, 28000)"],
        ),
        (vec![0.376], vec!["play_effect(17391, 1.6)"]),
        (vec![0.4095], vec!["play_effect(17391, 1.45)"]),
        (vec![0.4495], vec!["play_effect(17391, 1.4)"]),
        (
            vec![0.5395],
            vec!["play_effect_with_volume(1097, 1.0, 14000)"],
        ),
    ] {
        let probe = hang_update_with(3, |probe| at(probe, marks[0]));
        let cues: Vec<&str> = probe
            .log
            .iter()
            .map(String::as_str)
            .filter(|line| {
                ["play_squawk", "play_effect", "rumble"]
                    .iter()
                    .any(|name| line.starts_with(name))
            })
            .collect();
        assert_eq!(cues, expected, "{marks:?}");
    }
}

#[test]
fn only_the_squawk_plays_cues() {
    for fidget in [1_u32, 2, 4] {
        let probe = hang_update_with(fidget, |probe| at(probe, 0.2502));
        assert_eq!(count(&probe, "play_effect"), 0, "{fidget}");
    }
}

#[test]
fn the_hang_update_leads_on_in_the_order_shimmy_pull_up_attack_z_grip() {
    for (shimmy, pull_up, attack, z, grip, expected) in [
        (false, false, false, false, true, 0),
        (true, false, false, false, true, 0xA7),
        (true, true, false, false, true, 0xAA),
        (true, true, true, false, true, 0xA9),
        (true, true, true, true, true, 0x2F),
        (false, false, false, false, false, 0x2F),
    ] {
        let probe = hang_update_with(0, |probe| {
            set("mode", if grip { 7 } else { 1 });
            set("room", 1);
            if shimmy {
                probe.me().stick.distance = 1.0;
                set_f("angle", 90.0);
            }
            if pull_up {
                pressed(probe, &[ControllerButton::A]);
            }
            if attack {
                pressed(probe, &[ControllerButton::B]);
            }
            if z {
                pressed(probe, &[ControllerButton::Z]);
            }
        });
        assert_eq!(
            outcome(&probe),
            state_asked(expected),
            "{shimmy} {pull_up} {attack} {z} {grip}"
        );
    }
}

#[test]
fn the_rest_wraps_the_rest_family() {
    let probe = run(ledge_rest_enter, |probe| {
        set("previous_is", 1);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(1.0, 1.0, 1.0)));
    });
    assert_eq!(probe.log[1..], ["enter_rest_with(false,)"]);
    let mut probe = run(ledge_rest_exit, |_| set("next_is", 1));
    assert_eq!(probe.log[0], "leave_rest");
    assert_eq!(probe.me().physics.velocity(), Vec3::ZERO);
    for done in [false, true] {
        let probe = run(ledge_rest_update, |_| set("rest_done", i64::from(done)));
        assert_eq!(probe.log[0], "update_rest_with(false,)");
        assert_eq!(outcome(&probe), state_asked(if done { 0xA6 } else { 0 }));
    }
}

#[test]
fn the_grab_and_the_shimmy_exit_end_the_session() {
    let probe = run(ledge_exit, |_| set("next_is", 1));
    assert_eq!(
        probe.log,
        vec![format!("next_is{:?}", (StateClass::LEDGE_HANG,))]
    );
}
