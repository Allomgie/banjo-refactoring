//! Unit tests of the climb states: the step sounds, the stick's velocity, the session's start and
//! end, the three states' decisions, the interrupt and the three state tables.

use super::*;
use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
use crate::actors::player::states::walk::probe::{clear_answers, set_answer};
use bt_assets::anim::AnimationSettings;
use bt_render::animation::controller::PlaybackType;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static INTS: RefCell<BTreeMap<&'static str, i64>> = const { RefCell::new(BTreeMap::new()) };
    static FLOATS: RefCell<BTreeMap<&'static str, f32>> = const { RefCell::new(BTreeMap::new()) };
    static VECTORS: RefCell<BTreeMap<&'static str, Vec3>> = const { RefCell::new(BTreeMap::new()) };
    static SOUNDS: RefCell<ClimbSounds> = RefCell::new(ClimbSounds::default());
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

fn set_v(key: &'static str, value: Vec3) {
    VECTORS.with(|map| {
        map.borrow_mut().insert(key, value);
    });
}

fn int(key: &'static str) -> i64 {
    INTS.with(|map| map.borrow().get(key).copied().unwrap_or(0))
}

fn float(key: &'static str) -> f32 {
    FLOATS.with(|map| map.borrow().get(key).copied().unwrap_or(0.0))
}

fn vector(key: &'static str) -> Vec3 {
    VECTORS.with(|map| map.borrow().get(key).copied().unwrap_or(Vec3::ZERO))
}

/// The unit's services on the attack states' probe: a log, and answers from `set`, `set_f` and
/// `set_v`.
impl ClimbServices for AttackProbe {
    fn previous_is(&mut self, _: PlayerSlot, class: StateClass) -> bool {
        self.log.push(format!("previous_is{:?}", (class,)));
        int("previous_is") != 0
    }
    fn next_is(&mut self, _: PlayerSlot, class: StateClass) -> bool {
        self.log.push(format!("next_is{:?}", (class,)));
        int("next_is") != 0
    }
    fn climb_surface(&mut self) -> u8 {
        self.log.push("climb_surface".to_string());
        int("surface") as u8
    }
    fn climb_kind(&mut self) -> ClimbKind {
        self.log.push("climb_kind".to_string());
        ClimbKind(int("kind") as u8)
    }
    fn climb_bottom(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("climb_bottom".to_string());
        vector("bottom")
    }
    fn climb_bottom_y(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("climb_bottom_y".to_string());
        float("bottom_y")
    }
    fn climb_top_y(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("climb_top_y".to_string());
        float("top_y")
    }
    fn climb_top_exit(&mut self, _: PlayerSlot) -> u8 {
        self.log.push("climb_top_exit".to_string());
        int("top_exit") as u8
    }
    fn climb_exit_point(&mut self, _: PlayerSlot) -> Option<Vec3> {
        self.log.push("climb_exit_point".to_string());
        (int("has_exit_point") != 0).then(|| vector("exit_point"))
    }
    fn main_player_position(&mut self) -> Vec3 {
        self.log.push("main_player_position".to_string());
        vector("main")
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, mode: CollisionMode) {
        self.log.push(format!("set_collision_mode{:?}", (mode.0,)));
    }
    fn set_collision_size(&mut self, _: PlayerSlot, lift: f32, radius: f32) {
        self.log
            .push(format!("set_collision_size{:?}", (lift, radius)));
    }
    fn reset_collision_size(&mut self, _: PlayerSlot) {
        self.log.push("reset_collision_size".to_string());
    }
    fn force_camera(&mut self, _: PlayerSlot, camera: i32) {
        self.log.push(format!("force_camera{:?}", (camera,)));
    }
    fn clear_forced_camera(&mut self, _: PlayerSlot) {
        self.log.push("clear_forced_camera".to_string());
    }
    fn next_unit(&mut self) -> f32 {
        self.log.push("next_unit".to_string());
        float("draw")
    }
    fn time_step(&mut self) -> f32 {
        self.log.push("time_step".to_string());
        float("time_step")
    }
    fn reset_fall_height(&mut self, _: PlayerSlot) {
        self.log.push("reset_fall_height".to_string());
    }
    fn control_lock_top(&mut self) -> ControlLock {
        self.log.push("control_lock_top".to_string());
        ControlLock(int("lock") as u8)
    }
    fn interrupt_id(&mut self, _: PlayerSlot) -> InterruptId {
        self.log.push("interrupt_id".to_string());
        InterruptId(int("interrupt") as i32)
    }
    fn set_reply(&mut self, _: PlayerSlot, reply: InterruptReply) {
        self.log.push(format!("set_reply{:?}", (reply.0,)));
    }
    fn play_step_effect(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log
            .push(format!("play_step_effect{:?}", (sound, pitch, volume)));
    }
}

impl ClimbTablesWorld for AttackProbe {
    fn climb_sounds(&self) -> &ClimbSounds {
        // The rows live in a thread-local of the test; the probe hands out a leaked copy so the
        // borrow can outlive the cell (a test leaks a few bytes).
        let copy = SOUNDS.with(|sounds| sounds.borrow().clone());
        Box::leak(Box::new(copy))
    }
}

/// Three rows of made-up values (the real ones are ROM content).
fn load_sounds() {
    let row = |sound: i16, base: f32| ClimbSoundRow {
        sound,
        steps: [
            (base, 100 + i32::from(sound)),
            (base + 0.5, 200 + i32::from(sound)),
        ],
    };
    SOUNDS.with(|sounds| {
        *sounds.borrow_mut() = ClimbSounds {
            rows: vec![row(0x11, 1.0), row(0x22, 2.0), row(0x33, 3.0)],
        };
    });
}

fn fresh() -> AttackProbe {
    clear_answers();
    INTS.with(|map| map.borrow_mut().clear());
    FLOATS.with(|map| map.borrow_mut().clear());
    VECTORS.with(|map| map.borrow_mut().clear());
    load_sounds();
    AttackProbe::new()
}

fn state_asked(state: i32) -> String {
    format!("set_state{:?}", (PlayerStateId(state),))
}

/// The state the update asked for: the last `set_state` of the log.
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

fn pressed(probe: &mut AttackProbe, buttons: &[ControllerButton]) {
    for button in buttons {
        probe.buttons.push(("button_pressed", *button));
    }
}

/// The animation passes `mark` in this frame.
fn at(probe: &mut AttackProbe, mark: f32) {
    let controller = probe.me().animation.controller_mut();
    controller.set_timer(mark - 0.001);
    controller.set_animation_timer(mark + 0.001);
}

fn stop(probe: &mut AttackProbe) {
    probe
        .me()
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
}

fn playing(probe: &mut AttackProbe, id: i32) {
    let settings = AnimationSettings::new(0);
    probe.me().animation.play_loop_smooth(&settings, id, 3.0);
}

/// The stick's y and the physics' target velocity.
fn stick(probe: &mut AttackProbe, y: f32) {
    probe.me().stick.value[1] = y;
}

fn target_velocity(probe: &mut AttackProbe, y: f32) {
    probe
        .me()
        .physics
        .set_target_velocity(Some(&Vec3::new(0.0, y, 0.0)));
}

// ---- the step sounds ----

#[test]
fn the_step_sound_is_the_row_of_the_surface_and_the_step() {
    for (surface, sound, base) in [(1, 0x11, 1.0), (2, 0x22, 2.0), (3, 0x33, 3.0)] {
        for (step, pitch, volume) in [(0, base, 100 + sound), (1, base + 0.5, 200 + sound)] {
            let mut probe = fresh();
            set("surface", surface);
            play_climb_step(&mut probe, SLOT, step);
            assert_eq!(
                probe.log,
                vec![
                    "climb_surface".to_string(),
                    format!("play_step_effect{:?}", (sound, pitch, volume)),
                ],
                "surface {surface} step {step}"
            );
        }
    }
}

#[test]
#[should_panic(expected = "climb: no step sound for surface 0")]
fn surface_zero_has_no_step_sound() {
    let mut probe = fresh();
    set("surface", 0);
    play_climb_step(&mut probe, SLOT, 0);
}

#[test]
#[should_panic(expected = "climb: no step sound for surface 4")]
fn surface_four_has_no_step_sound() {
    let mut probe = fresh();
    set("surface", 4);
    play_climb_step(&mut probe, SLOT, 1);
}

// ---- the stick ----

#[test]
fn the_stick_sets_the_climb_velocity_straight_up_or_down() {
    for (y, expected) in [
        (0.0, 0.0),
        (0.029, 0.0),
        (-0.029, 0.0),
        (0.03, 100.0),
        (-0.03, -100.0),
        (0.515, 200.0),
        (-0.515, -200.0),
        (1.0, 300.0),
        (-1.0, -300.0),
        (2.0, 300.0),
        (-2.0, -300.0),
    ] {
        let mut probe = fresh();
        stick(&mut probe, y);
        probe
            .me()
            .physics
            .set_target_velocity(Some(&Vec3::new(5.0, 5.0, 5.0)));
        climb_by_stick(&mut probe, SLOT);
        let target = probe.me().physics.target_velocity;
        assert!((target.y - expected).abs() < 0.01, "{y}: {}", target.y);
        assert_eq!((target.x, target.z), (0.0, 0.0), "{y}");
        assert!(probe.log.is_empty());
    }
}

#[test]
fn a_player_climbs_when_the_velocity_or_the_yaw_asks_for_it() {
    for (velocity, yaw, ideal, expected) in [
        (0.0, 10.0, 10.0, false),
        (0.5, 10.0, 10.0, true),
        (-0.5, 10.0, 10.0, true),
        (0.0, 10.0, 11.0, true),
        (0.0, 11.0, 10.0, true),
        (-3.0, 10.0, 12.0, true),
    ] {
        let mut probe = fresh();
        target_velocity(&mut probe, velocity);
        probe.me().yaw.angle = yaw;
        probe.me().yaw.ideal = ideal;
        assert_eq!(
            climbing_moves(&probe, SLOT),
            expected,
            "{velocity} {yaw} {ideal}"
        );
    }
}

#[test]
fn the_countdown_is_a_draw_of_the_range_above_the_base() {
    for (draw, base, range, expected) in [
        (0.0, 1.0, 0.5, 1.0),
        (1.0, 1.0, 0.5, 1.5),
        (0.5, 3.0, 4.0, 5.0),
        (0.25, 3.0, 4.0, 4.0),
    ] {
        let mut probe = fresh();
        set_f("draw", draw);
        probe.me().scratch.floats[0] = -7.0;
        start_idle_countdown(&mut probe, SLOT, base, range);
        assert_eq!(probe.me().scratch.floats[0], expected);
        assert_eq!(probe.log, vec!["next_unit".to_string()]);
    }
}

// ---- the session's start and end ----

#[test]
fn the_session_starts_for_the_kind_of_the_climbable() {
    for (kind, turn) in [(1, 6), (2, 3), (0, 6), (3, 6)] {
        let mut probe = fresh();
        set("kind", kind);
        probe.me().stick.zones.upper = [9.0; 5];
        set_up_climb(&mut probe, SLOT);
        let me = probe.me();
        assert_eq!(me.turn_control.mode, TurnMode(turn), "kind {kind}");
        assert_eq!(me.yaw.mode, YawUpdateMode(3));
        assert_eq!((me.yaw.bounded_limit, me.yaw.bounded_rate), (500.0, 15.0));
        assert_eq!(me.stick.zones.upper, [0.03, 1.0, 9.0, 9.0, 9.0]);
        assert_eq!(me.physics.mode, PlayerPhysicsMode(0xA));
        assert_eq!(me.physics.approach_rate, 10.0);
    }
}

#[test]
fn the_session_starts_with_the_climb_collision_and_camera() {
    for free in [false, true] {
        let mut probe = fresh();
        set_answer("apart_and_backpack_free", i64::from(free));
        set_up_climb(&mut probe, SLOT);
        let mut expected: Vec<String> = [
            "climb_kind",
            "set_collision_mode(5,)",
            "set_collision_size(80.0, 10.0)",
            "force_camera(12,)",
            "apart_and_backpack_free",
        ]
        .map(str::to_string)
        .to_vec();
        if free {
            expected.push("set_backpack_pose(4,)".to_string());
        }
        assert_eq!(probe.log, expected, "free {free}");
    }
}

#[test]
fn the_session_ends_only_for_a_state_outside_it() {
    let mut probe = fresh();
    set("next_is", 1);
    climb_exit(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        vec![format!("next_is{:?}", (StateClass::CLIMB,))]
    );
}

#[test]
fn the_session_ends_with_the_usual_modes_back() {
    for free in [false, true] {
        let mut probe = fresh();
        set_answer("apart_and_backpack_free", i64::from(free));
        probe.me().stick.zones.upper = [9.0; 5];
        probe.me().animation.mode = PlayerAnimUpdateMode(3);
        probe.me().physics.mode = PlayerPhysicsMode(0xA);
        climb_exit(&mut probe, SLOT);
        let mut expected: Vec<String> = [
            &format!("next_is{:?}", (StateClass::CLIMB,))[..],
            "clear_forced_camera",
            "set_collision_mode(1,)",
            "reset_collision_size",
            "apart_and_backpack_free",
        ]
        .map(str::to_string)
        .to_vec();
        if free {
            expected.push("set_backpack_pose(3,)".to_string());
        }
        assert_eq!(probe.log, expected, "free {free}");
        let me = probe.me();
        assert_ne!(me.stick.zones.upper, [9.0; 5], "the zones are reset");
        assert_eq!(me.animation.mode, PlayerAnimUpdateMode(1));
        assert_eq!(me.physics.mode, PlayerPhysicsMode(2));
    }
}

// ---- the idle ----

#[test]
fn the_idle_starts_facing_the_bottom_unless_it_came_from_the_session() {
    for came_from_session in [false, true] {
        let mut probe = fresh();
        set("previous_is", i64::from(came_from_session));
        set_v("main", Vec3::new(0.0, 0.0, 0.0));
        set_v("bottom", Vec3::new(10.0, 0.0, 0.0));
        probe.me().yaw.angle = 5.0;
        probe.me().yaw.ideal = 6.0;
        climb_idle_enter(&mut probe, SLOT);
        let me = probe.me();
        if came_from_session {
            assert_eq!((me.yaw.angle, me.yaw.ideal), (5.0, 6.0));
        } else {
            assert_eq!(me.yaw.ideal, 90.0);
            assert_eq!(me.yaw.angle, 90.0);
        }
    }
}

#[test]
fn a_bottom_at_the_player_turns_it_to_zero() {
    let mut probe = fresh();
    set_v("main", Vec3::new(3.0, 4.0, 5.0));
    set_v("bottom", Vec3::new(3.0, 4.0, 5.0));
    probe.me().yaw.ideal = 77.0;
    climb_idle_enter(&mut probe, SLOT);
    assert_eq!(probe.me().yaw.ideal, 0.0);
}

#[test]
fn the_idle_starts_in_the_order_of_the_original() {
    let mut probe = fresh();
    set_f("draw", 0.5);
    set_answer("apart_and_backpack_free", 1);
    probe.me().scratch.words = [9, 9, 9, 9];
    climb_idle_enter(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "main_player_position",
            "climb_bottom",
            &format!("previous_is{:?}", (StateClass::CLIMB,)),
            &format!("use_ability{:?}", (AbilityId(0x40),)),
            "climb_kind",
            "set_collision_mode(5,)",
            "set_collision_size(80.0, 10.0)",
            "force_camera(12,)",
            "apart_and_backpack_free",
            "set_backpack_pose(4,)",
            "next_unit",
        ]
        .map(str::to_string)
        .to_vec()
    );
    let me = probe.me();
    assert_eq!(me.animation.controller().animation_id(), 0xB2);
    assert_eq!(me.animation.controller().duration(), 2.64);
    assert_eq!(me.animation.mode, PlayerAnimUpdateMode(1));
    assert_eq!(me.scratch.words[HELD_WORD], 1);
    assert_eq!(me.scratch.words[PHASE_WORD], 0);
    assert_eq!(me.scratch.floats[0], 0.5 * 0.5 + 1.0);
}

#[test]
fn the_idle_counts_down_and_looks_around_when_it_reaches_zero() {
    for (countdown, step, looks) in [
        (1.0, 0.25, false),
        (0.25, 0.25, true),
        (0.2, 0.25, true),
        (0.2501, 0.25, false),
    ] {
        let mut probe = fresh();
        set_f("time_step", step);
        probe.me().scratch.floats[0] = countdown;
        probe.me().scratch.words[HELD_WORD] = 1;
        playing(&mut probe, 0xB2);
        climb_idle_update(&mut probe, SLOT);
        let me = probe.me();
        assert_eq!(me.scratch.floats[0], countdown - step, "{countdown}");
        assert_eq!(
            me.scratch.words[PHASE_WORD],
            u32::from(looks),
            "{countdown}"
        );
        if looks {
            assert_eq!(me.animation.controller().animation_id(), 0xB1);
            assert_eq!(me.animation.controller().duration(), 2.96);
            assert_eq!(
                me.animation.controller().playback_type(),
                PlaybackType::Once
            );
        } else {
            assert_eq!(me.animation.controller().animation_id(), 0xB2);
        }
    }
}

#[test]
fn the_idle_goes_back_to_holding_when_the_look_around_ends() {
    for stopped in [false, true] {
        let mut probe = fresh();
        set_f("draw", 0.5);
        probe.me().scratch.words = [1, 1, 0, 0];
        probe.me().scratch.floats[0] = 9.0;
        playing(&mut probe, 0xB1);
        if stopped {
            stop(&mut probe);
        }
        climb_idle_update(&mut probe, SLOT);
        let me = probe.me();
        assert_eq!(me.scratch.words[PHASE_WORD], u32::from(!stopped));
        if stopped {
            assert_eq!(me.scratch.floats[0], 0.5 * 4.0 + 3.0);
            assert_eq!(me.animation.controller().animation_id(), 0xB2);
            assert_eq!(me.animation.controller().duration(), 2.64);
            assert_eq!(
                me.animation.controller().playback_type(),
                PlaybackType::Loop
            );
        } else {
            assert_eq!(me.scratch.floats[0], 9.0);
            assert_eq!(me.animation.controller().animation_id(), 0xB1);
        }
        assert_eq!(count(&probe, "next_unit"), usize::from(stopped));
    }
}

#[test]
fn an_unknown_phase_does_nothing_in_the_idle() {
    for phase in [2, 3, 0xFFFF_FFFF] {
        let mut probe = fresh();
        probe.me().scratch.words = [phase, 1, 0, 0];
        probe.me().scratch.floats[0] = 5.0;
        playing(&mut probe, 0xB2);
        climb_idle_update(&mut probe, SLOT);
        let me = probe.me();
        assert_eq!(me.scratch.words[PHASE_WORD], phase);
        assert_eq!(me.scratch.floats[0], 5.0);
        assert_eq!(count(&probe, "time_step"), 0);
    }
}

#[test]
fn the_idle_starts_over_the_fall_height_and_the_stick_sets_the_velocity() {
    let mut probe = fresh();
    set_f("time_step", 0.1);
    probe.me().scratch.floats[0] = 5.0;
    probe.me().scratch.words[HELD_WORD] = 1;
    stick(&mut probe, 1.0);
    climb_idle_update(&mut probe, SLOT);
    assert_eq!(probe.log[0], "reset_fall_height");
    assert_eq!(probe.me().physics.target_velocity.y, 300.0);
    assert_eq!(asked(&probe), state_asked(0x50));
}

#[test]
fn the_idle_stays_while_nothing_moves() {
    let mut probe = fresh();
    probe.me().scratch.floats[0] = 5.0;
    probe.me().scratch.words[HELD_WORD] = 1;
    climb_idle_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0));
}

#[test]
fn the_yaw_alone_moves_the_idle_on() {
    let mut probe = fresh();
    probe.me().scratch.floats[0] = 5.0;
    probe.me().scratch.words[HELD_WORD] = 1;
    probe.me().yaw.ideal = 30.0;
    climb_idle_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0x50));
}

#[test]
fn a_and_a_missing_interrupt_overrule_the_idle_in_that_order() {
    for (a, held, moving, expected) in [
        (false, 1, false, 0),
        (false, 1, true, 0x50),
        (true, 1, false, 5),
        (true, 1, true, 5),
        (false, 0, false, 1),
        (false, 0, true, 1),
        (true, 0, false, 1),
        (true, 0, true, 1),
    ] {
        let mut probe = fresh();
        probe.me().scratch.floats[0] = 5.0;
        probe.me().scratch.words[HELD_WORD] = held;
        if a {
            pressed(&mut probe, &[ControllerButton::A]);
        }
        if moving {
            stick(&mut probe, 1.0);
        }
        climb_idle_update(&mut probe, SLOT);
        assert_eq!(asked(&probe), state_asked(expected), "{a} {held} {moving}");
        assert_eq!(
            probe.me().scratch.words[HELD_WORD],
            0,
            "the flag is cleared"
        );
    }
}

// ---- the move ----

#[test]
fn the_move_starts_with_the_climbing_animation() {
    let mut probe = fresh();
    climb_move_enter(&mut probe, SLOT);
    let me = probe.me();
    assert_eq!(me.animation.controller().animation_id(), 10);
    assert_eq!(me.animation.controller().duration(), 0.9);
    assert_eq!(
        me.animation.controller().playback_type(),
        PlaybackType::Loop
    );
    assert_eq!(me.animation.mode, PlayerAnimUpdateMode(3));
    assert_eq!(
        (me.animation.duration_min, me.animation.duration_max),
        (0.3, 1.5)
    );
    assert_eq!(
        (me.animation.speed_min, me.animation.speed_max),
        (100.0, 300.0)
    );
    assert_eq!(
        (
            me.animation.relative_duration_min,
            me.animation.relative_duration_max
        ),
        (0.6, 0.4)
    );
    assert_eq!(count(&probe, "climb_kind"), 1);
    assert_eq!(count(&probe, "force_camera"), 1);
}

fn moving(probe: &mut AttackProbe) {
    probe.me().scratch.words[HELD_WORD] = 1;
    stick(probe, 1.0);
}

#[test]
fn the_steps_sound_at_their_marks() {
    for (mark, step) in [(0.25, Some(0)), (0.75, Some(1)), (0.5, None)] {
        let mut probe = fresh();
        set("surface", 2);
        moving(&mut probe);
        playing(&mut probe, 10);
        at(&mut probe, mark);
        climb_move_update(&mut probe, SLOT);
        let steps = probe.calls("play_step_effect");
        match step {
            Some(0) => assert_eq!(steps, vec!["play_step_effect(34, 2.0, 134)"]),
            Some(_) => assert_eq!(steps, vec!["play_step_effect(34, 2.5, 234)"]),
            None => assert!(steps.is_empty()),
        }
    }
}

#[test]
fn the_move_goes_back_to_the_idle_when_it_stopped_and_is_slow() {
    for (velocity, vertical, expected) in [
        (0.0, 29.9, 0x4F),
        (0.0, 30.0, 0),
        (0.0, 31.0, 0),
        (0.0, -5.0, 0x4F),
        (1.0, 0.0, 0),
    ] {
        let mut probe = fresh();
        probe.me().scratch.words[HELD_WORD] = 1;
        probe.me().physics.velocity.y = vertical;
        if velocity != 0.0 {
            stick(&mut probe, 1.0);
        }
        climb_move_update(&mut probe, SLOT);
        assert_eq!(
            asked(&probe),
            state_asked(expected),
            "{velocity} {vertical}"
        );
    }
}

#[test]
fn the_move_stands_at_the_bottom_when_it_goes_down() {
    for (down, bottom, expected) in [
        (true, 10.0, 1),
        (true, 10.5, 0),
        (true, 9.5, 0),
        (false, 10.0, 0),
    ] {
        let mut probe = fresh();
        moving(&mut probe);
        stick(&mut probe, if down { -1.0 } else { 1.0 });
        set_f("bottom_y", bottom);
        probe.set_vector("position", Vec3::new(1.0, 10.0, 2.0));
        climb_move_update(&mut probe, SLOT);
        // The held flag is set by `moving`, so only the bottom test decides.
        assert_eq!(asked(&probe), state_asked(expected), "{down} {bottom}");
        assert_eq!(count(&probe, "climb_bottom_y"), usize::from(down));
    }
}

#[test]
fn the_move_leaves_the_top_by_the_exit_point_or_a_jump() {
    for (exit, up, top, point, expected) in [
        (2, true, 20.0, true, 7),
        (2, true, 20.0, false, 0x51),
        (2, true, 20.5, true, 0),
        (2, false, 20.0, true, 0),
        (1, true, 20.0, true, 0),
        (3, true, 20.0, true, 0),
    ] {
        let mut probe = fresh();
        moving(&mut probe);
        stick(&mut probe, if up { 1.0 } else { -1.0 });
        set("top_exit", exit);
        set_f("top_y", top);
        set_f("bottom_y", -1.0);
        set("has_exit_point", i64::from(point));
        set_v("exit_point", Vec3::new(4.0, 5.0, 6.0));
        set_answer("drone_state", 7);
        probe.set_vector("position", Vec3::new(1.0, 20.0, 2.0));
        climb_move_update(&mut probe, SLOT);
        assert_eq!(
            asked(&probe),
            state_asked(expected),
            "{exit} {up} {top} {point}"
        );
        if expected == 7 {
            assert_eq!(
                probe.calls("drone_state"),
                vec![format!(
                    "drone_state{:?}",
                    DroneRequest::JumpTo(&Vec3::new(4.0, 5.0, 6.0))
                )]
            );
        } else {
            assert!(probe.calls("drone_state").is_empty());
        }
        assert_eq!(
            count(&probe, "climb_exit_point"),
            usize::from(exit == 2 && up && top == 20.0)
        );
    }
}

#[test]
fn a_and_a_missing_interrupt_overrule_the_move_in_that_order() {
    for (a, held, expected) in [(false, 1, 0), (true, 1, 5), (false, 0, 1), (true, 0, 1)] {
        let mut probe = fresh();
        probe.me().scratch.words[HELD_WORD] = held;
        stick(&mut probe, 1.0);
        if a {
            pressed(&mut probe, &[ControllerButton::A]);
        }
        climb_move_update(&mut probe, SLOT);
        assert_eq!(asked(&probe), state_asked(expected), "{a} {held}");
        assert_eq!(probe.me().scratch.words[HELD_WORD], 0);
    }
}

#[test]
fn the_move_overrules_the_idle_and_the_top_overrules_the_bottom() {
    // Not moving and slow: the idle; at the bottom going down: stand; the top: the exit.
    let mut probe = fresh();
    probe.me().scratch.words[HELD_WORD] = 1;
    set("top_exit", 2);
    set_f("top_y", 5.0);
    set_f("bottom_y", 5.0);
    probe.set_vector("position", Vec3::new(0.0, 5.0, 0.0));
    stick(&mut probe, -1.0);
    climb_move_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(1), "the bottom beats the idle");
    let mut probe = fresh();
    probe.me().scratch.words[HELD_WORD] = 1;
    set("top_exit", 2);
    set_f("top_y", 5.0);
    probe.set_vector("position", Vec3::new(0.0, 5.0, 0.0));
    stick(&mut probe, 1.0);
    climb_move_update(&mut probe, SLOT);
    assert_eq!(asked(&probe), state_asked(0x51), "the top beats the rest");
}

#[test]
fn the_move_asks_in_the_order_of_the_original() {
    let mut probe = fresh();
    set("surface", 1);
    set("top_exit", 2);
    moving(&mut probe);
    set_f("top_y", 99.0);
    set_f("bottom_y", 99.0);
    playing(&mut probe, 10);
    at(&mut probe, 0.25);
    climb_move_update(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "reset_fall_height",
            "climb_surface",
            "play_step_effect(17, 1.0, 117)",
            "position",
            "climb_top_exit",
            "climb_top_y",
            "button_pressed(A,)",
            "set_state(PlayerStateId(0),)",
        ]
        .map(str::to_string)
        .to_vec()
    );
}

// ---- the locked hold ----

#[test]
fn the_locked_hold_starts_with_the_physics_standing_still() {
    let mut probe = fresh();
    climb_locked_enter(&mut probe, SLOT);
    let me = probe.me();
    assert_eq!(me.animation.controller().animation_id(), 0xB2);
    assert_eq!(me.animation.controller().duration(), 2.64);
    assert_eq!(me.animation.mode, PlayerAnimUpdateMode(1));
    assert_eq!(me.physics.mode, PlayerPhysicsMode(7));
    assert_eq!(count(&probe, "climb_kind"), 1);
}

#[test]
fn the_locked_hold_ends_when_no_control_lock_is_in_force() {
    for (lock, expected) in [(0, 0x4F), (1, 0), (2, 0), (4, 0)] {
        let mut probe = fresh();
        set("lock", lock);
        climb_locked_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            vec!["control_lock_top".to_string(), state_asked(expected)],
            "lock {lock}"
        );
    }
}

// ---- the interrupt ----

#[test]
fn the_climbable_s_interrupt_holds_the_session() {
    let mut probe = fresh();
    set("interrupt", 0x0C);
    probe.me().scratch.words[HELD_WORD] = 0;
    climb_interrupt(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.words[HELD_WORD], 1);
    assert_eq!(
        probe.log,
        vec![
            "interrupt_id".to_string(),
            "set_reply(1,)".to_string(),
            state_asked(0)
        ]
    );
}

#[test]
fn any_other_interrupt_gets_the_default_answer() {
    for code in [0, 0x0B, 0x0D, 0x04, -12] {
        let mut probe = fresh();
        set("interrupt", code);
        probe.me().scratch.words[HELD_WORD] = 0;
        climb_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[HELD_WORD], 0, "{code}");
        assert_eq!(
            probe.log,
            vec!["interrupt_id".to_string(), "answer_interrupt".to_string()],
            "{code}"
        );
    }
}

// ---- the idle's phase and the state tables ----

#[test]
fn the_idle_phase_is_known_for_zero_and_one_only() {
    assert_eq!(ClimbIdlePhase::of(0), Some(ClimbIdlePhase::Holding));
    assert_eq!(ClimbIdlePhase::of(1), Some(ClimbIdlePhase::LookingAround));
    assert_eq!(ClimbIdlePhase::of(2), None);
    assert_eq!(ClimbIdlePhase::of(u32::MAX), None);
}

type P = AttackProbe;

fn same(hook: StateHook<P>, expected: StateHook<P>) -> bool {
    std::ptr::fn_addr_eq(hook, expected)
}

#[test]
fn the_idle_table_holds_the_idle_hooks() {
    let hook = climb_idle_hook::<P>;
    assert!(same(hook(StateScript::Exit), climb_exit::<P>));
    assert!(same(hook(StateScript::Enter), climb_idle_enter::<P>));
    assert!(same(hook(StateScript::Update), climb_idle_update::<P>));
    assert!(same(hook(StateScript::Interrupt), climb_interrupt::<P>));
}

#[test]
fn the_move_table_holds_the_move_hooks() {
    let hook = climb_move_hook::<P>;
    assert!(same(hook(StateScript::Exit), climb_exit::<P>));
    assert!(same(hook(StateScript::Enter), climb_move_enter::<P>));
    assert!(same(hook(StateScript::Update), climb_move_update::<P>));
    assert!(same(hook(StateScript::Interrupt), climb_interrupt::<P>));
}

#[test]
fn the_locked_table_holds_the_locked_hooks() {
    let hook = climb_locked_hook::<P>;
    assert!(same(hook(StateScript::Exit), climb_exit::<P>));
    assert!(same(hook(StateScript::Enter), climb_locked_enter::<P>));
    assert!(same(hook(StateScript::Update), climb_locked_update::<P>));
    assert!(same(hook(StateScript::Interrupt), climb_interrupt::<P>));
}

#[test]
fn the_three_tables_differ_in_their_enter_and_update() {
    for script in [StateScript::Enter, StateScript::Update] {
        assert!(!same(
            climb_idle_hook::<P>(script),
            climb_move_hook::<P>(script)
        ));
        assert!(!same(
            climb_idle_hook::<P>(script),
            climb_locked_hook::<P>(script)
        ));
        assert!(!same(
            climb_move_hook::<P>(script),
            climb_locked_hook::<P>(script)
        ));
    }
}

#[test]
fn the_exit_hooks_are_not_the_enter_or_the_update() {
    for hook in [
        climb_idle_hook::<P>,
        climb_move_hook::<P>,
        climb_locked_hook::<P>,
    ] {
        assert!(!same(hook(StateScript::Exit), hook(StateScript::Enter)));
        assert!(!same(hook(StateScript::Exit), hook(StateScript::Update)));
        assert!(!same(
            hook(StateScript::Interrupt),
            hook(StateScript::Update)
        ));
    }
}
