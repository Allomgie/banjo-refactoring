//! Unit tests of the node events: the glitch candidates, the identity of the dialog's hook and
//! the sign rules the oracle's draws cannot all reach.

use super::node_events::{NodeOutcome, run_node};
use super::registry::{PathNode, speed_to_end};
use super::script::jiggy_count_hook;
use super::test_support::*;
use super::{NodeAction, NodeAnimation, NodeControl, NodeLink, PathId};
use crate::actors::framework::components::AnimationId;
use crate::actors::framework::flags::FadeState;

/// An action node of the kind (bits 3 to 1 of the control word) with the control word's other
/// bits, the link word and the action word's value and its other bits.
fn action(kind: u32, control: u32, link: u32, other: u32, value: u32) -> PathNode {
    PathNode {
        t: 0.5,
        control: NodeControl(control | kind << 1 | 1),
        animation: NodeAnimation(0),
        action: NodeAction(other | value << 1 | 1),
        link: NodeLink(link),
    }
}

/// A control node with the given words (the action word's bit 0 is cleared).
fn control(control: u32, animation: u32, link: u32, action_word: u32) -> PathNode {
    PathNode {
        t: 0.25,
        control: NodeControl(control),
        animation: NodeAnimation(animation),
        action: NodeAction(action_word & !1),
        link: NodeLink(link),
    }
}

fn with_id(mut node: PathNode, id: u32) -> PathNode {
    node.link.0 = node.link.0 & !(0x7FF << 21) | id << 21;
    node
}

fn run(nodes: Vec<PathNode>, index: usize) -> (TestWorld, NodeOutcome) {
    let mut w = world(nodes, &program(&[]));
    w.paths.registry.clock = 10.0;
    let outcome = run_node(&mut w, A, PathId(0), index);
    (w, outcome)
}

#[test]
fn a_control_nodes_words_split_where_the_original_does() {
    let all = NodeControl(u32::MAX);
    assert_eq!(all.window_end_node(), 0x7FF);
    assert_eq!(all.speed_class(), 3);
    assert_eq!(all.window_blend(), 3);
    assert_eq!(all.pitch(), 0x1FF);
    assert_eq!(all.orientation_mode(), 7);
    assert_eq!(all.kind(), 7);
    assert!(all.timed());
    assert_eq!(all.fade_direction(), 1);
    assert_eq!(all.fade_speed_quarters(), 0x7FFF);
    assert_eq!(all.dialog_second(), 0xFF);
    assert_eq!(all.dialog_third(), 0xF);
    assert_eq!(all.flag(), 0xFFFF);
    let none = NodeControl(0);
    assert_eq!(none.window_end_node(), 0);
    assert!(!none.timed());
    let all = NodeAnimation(u32::MAX);
    assert_eq!(all.sequence(), 0x3FF);
    assert_eq!(all.duration_quarters(), 0x7FF);
    assert!(all.starts_animation() && all.sets_speed_to_end() && all.sets_wait());
    assert_eq!(all.path_index(), 0xFF);
    let all = NodeAction(u32::MAX);
    assert_eq!(all.yaw(), 0x1FF);
    assert_eq!(all.time_quarters(), 0x7FF);
    assert_eq!(all.value(), 0x7FF);
    assert!(all.is_action());
    assert_eq!(all.script(), 0xFF);
    assert!(all.starts_dialog());
    assert_eq!(all.dialog(), 0xFF);
    let all = NodeLink(u32::MAX);
    assert_eq!(all.id(), 0x7FF);
    assert_eq!(all.dialog_first(), 0x3F);
    assert!(all.holds_bit() && all.value_is_wait_mode() && all.sets_fade());
    assert!(all.triggers_backward());
    let none = NodeLink(0);
    assert!(!none.holds_bit() && !none.value_is_wait_mode() && !none.sets_fade());
}

#[test]
#[should_panic(expected = "paths: node 3 beyond the list of path 0")]
fn a_node_the_path_does_not_have_stops() {
    run(vec![action(0, 0, 0, 0, 0)], 3);
}

#[test]
fn an_action_node_of_kind_0_starts_its_script() {
    let (w, outcome) = run(vec![action(0, 0, 0, 3 << 24, 0)], 0);
    assert_eq!(outcome, NodeOutcome::Stayed);
    let f = follower(&w);
    assert_eq!(
        (
            f.head.script(),
            f.start_time,
            f.head.command(),
            f.saved_elapsed
        ),
        (3, 10.0, 0, 0.0)
    );
    // Script 0 starts nothing.
    let mut w = world(vec![action(0, 0, 0, 0, 0)], &program(&[]));
    w.paths.registry.clock = 10.0;
    follower_mut(&mut w).saved_elapsed = 2.0;
    run_node(&mut w, A, PathId(0), 0);
    assert_eq!(follower(&w).head.script(), 1);
    assert_eq!(follower(&w).saved_elapsed, 2.0);
}

#[test]
fn an_action_node_of_kind_7_fades_and_opens_a_dialog() {
    // Fade direction 0 out, speed 6 quarters; the link's bit 3 asks for the fade.
    let node = action(7, 6 << 16 | 0x1203, 1 << 3 | 5 << 4, 1 << 21 | 77 << 13, 0);
    let (w, _) = run(vec![node], 0);
    let actor = w.framework.actors.get(A);
    assert_eq!(actor.presentation.fade_state(), FadeState::OutAndDelete);
    assert_eq!(actor.local_raw()[0..4], 1.5f32.to_be_bytes());
    assert_eq!(w.log, ["start_script_dialog 77 5 18 0"]);
    assert_eq!(
        w.hooks,
        [jiggy_count_hook::<TestWorld> as *const () as usize]
    );
    let node = action(7, 1 << 31, 1 << 3, 0, 0);
    let (w, _) = run(vec![node], 0);
    let actor = w.framework.actors.get(A);
    assert_eq!(actor.presentation.fade_state(), FadeState::In);
    assert_eq!(actor.local_raw()[0..4], 0.0f32.to_be_bytes());
    assert!(w.log.is_empty());
    // Neither bit: nothing happens.
    let (w, _) = run(vec![action(7, 0, 0, 0, 0)], 0);
    assert_eq!(
        w.framework.actors.get(A).presentation.fade_state(),
        FadeState::None
    );
}

#[test]
fn an_action_node_of_kind_6_sets_its_flag() {
    let (w, outcome) = run(vec![action(6, 0x1234 << 16, 0, 0, 0)], 0);
    assert_eq!(outcome, NodeOutcome::Stayed);
    assert_eq!(w.log, ["store_progress_flag 4660 1"]);
    for kind in [1, 2, 3, 4, 5] {
        let (w, _) = run(vec![action(kind, 0x1234 << 16, 0, 0, 0)], 0);
        assert!(w.log.is_empty(), "kind {kind}");
    }
}

#[test]
fn a_jump_takes_the_node_and_its_angles() {
    // The target node: id 4 on the path, a control node of mode 7 with a yaw and a pitch.
    let mut target = control(1 | 7 << 4 | 30 << 7, 0, 0, 90 << 23);
    target.t = 0.75;
    let nodes = vec![action(0, 0, 0, 0, 4), with_id(target, 4)];
    let (w, outcome) = run(nodes, 0);
    assert_eq!(outcome, NodeOutcome::Jumped);
    let f = follower(&w);
    assert_eq!((f.head.path(), f.t), (PathId(0), 0.75));
    let actor = w.framework.actors.get(A);
    assert_eq!(actor.position, point(75.0, 0.0, 0.0));
    assert_eq!((actor.rotation.y, actor.target_yaw), (90.0, 90.0));
    assert_eq!((actor.rotation.x, actor.target_pitch), (30.0, 30.0));
    // A node without angles leaves the rotation.
    let nodes = vec![action(0, 0, 0, 0, 4), with_id(control(0, 0, 0, 0), 4)];
    let mut w = world(nodes, &program(&[]));
    w.framework.actors.get_mut(A).rotation.y = 12.0;
    w.framework.actors.get_mut(A).rotation.x = 13.0;
    assert_eq!(run_node(&mut w, A, PathId(0), 0), NodeOutcome::Jumped);
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.rotation.y, actor.rotation.x), (12.0, 13.0));
    assert_eq!((actor.target_yaw, actor.target_pitch), (0.0, 0.0));
}

#[test]
#[should_panic(expected = "paths: a node jumps to a node no path has")]
fn g7_a_jump_to_a_node_no_path_has_stops() {
    run(vec![action(0, 0, 0, 0, 9)], 0);
}

#[test]
#[should_panic(expected = "paths: a window ends at a node the path does not have")]
fn g8_a_window_ending_at_a_node_the_list_lacks_stops() {
    run(vec![control(9 << 21, 0, 0, 0)], 0);
}

#[test]
#[should_panic(expected = "paths: run_node on an actor without a follower")]
fn g11_a_node_for_an_actor_without_a_follower_stops() {
    let mut w = world(vec![action(0, 0, 0, 3 << 24, 0)], &program(&[]));
    w.framework
        .actors
        .get_mut(A)
        .activity
        .set_path_follower(None);
    run_node(&mut w, A, PathId(0), 0);
}

#[test]
fn a_control_node_sets_the_wait_or_the_wait_mode() {
    let (w, outcome) = run(vec![control(0, 1 << 8, 0, 9 << 1)], 0);
    assert_eq!(outcome, NodeOutcome::Stayed);
    assert_eq!(follower(&w).wait, 2.25);
    let (w, _) = run(vec![control(0, 1 << 8, 1 << 7, (0x69 + 5) << 1)], 0);
    assert_eq!(follower(&w).options.wait_mode(), 5);
    assert_eq!(follower(&w).wait, 0.0);
    let (w, _) = run(vec![control(0, 0, 1 << 7, 9 << 1)], 0);
    assert_eq!(
        (follower(&w).wait, follower(&w).options.wait_mode()),
        (0.0, 0)
    );
}

#[test]
fn a_control_node_starts_an_animation() {
    // Sequence 5, 12 quarters.
    let node = control(0, 5 << 22 | 12 << 11 | 1 << 10, 0, 0);
    let (w, _) = run(vec![node], 0);
    assert_eq!(
        w.log,
        [
            "animation_of",
            "sequence_animation 5 false",
            "acquire_animation",
            "reset_animation 9",
            "set_animation_index 9 1005",
            "set_animation_duration 9 3",
            "set_animation_direction 9 Forward",
            "start_animation 9",
        ]
    );
    assert_eq!(follower(&w).animation_duration, 3.0);
    let mut w = world(vec![node], &program(&[]));
    w.animation = AnimationId::from_raw(4);
    run_node(&mut w, A, PathId(0), 0);
    assert_eq!(w.log[2], "set_animation_index 4 1005");
    assert_eq!(w.log.len(), 6);
}

#[test]
fn the_travel_kinds_set_the_mode_the_sign_and_the_playback() {
    for (kind, mode, speed, expected, playback) in [
        (2, 0, -5.0f32, 5.0f32, Some("Once")),
        (2, 0, 5.0, 5.0, Some("Once")),
        (3, 0, 5.0, -5.0, Some("Once")),
        (3, 0, -5.0, -5.0, Some("Once")),
        (4, 1, -5.0, 5.0, Some("Loop")),
        (5, 1, 5.0, -5.0, Some("Loop")),
        (6, 2, 5.0, 5.0, None),
        (6, 2, -5.0, -5.0, None),
        (1, 0, 5.0, 5.0, None),
    ] {
        let mut w = world(vec![control(kind << 1, 0, 0, 0)], &program(&[]));
        follower_mut(&mut w).speed = speed;
        run_node(&mut w, A, PathId(0), 0);
        assert_eq!(follower(&w).speed, expected, "kind {kind} speed {speed}");
        assert_eq!(
            follower(&w).holds.travel_mode(),
            if kind == 1 { 0 } else { mode }
        );
        let expected_log: Vec<String> = playback
            .map(|p| format!("set_actor_playback 0 {p}"))
            .into_iter()
            .collect();
        assert_eq!(w.log, expected_log, "kind {kind}");
    }
}

#[test]
fn r3_a_kept_sign_leaves_negative_zero_and_nan_as_they_are() {
    for kind in [2u32, 4] {
        let mut w = world(vec![control(kind << 1, 0, 0, 0)], &program(&[]));
        follower_mut(&mut w).speed = -0.0;
        run_node(&mut w, A, PathId(0), 0);
        assert!(
            follower(&w).speed == 0.0 && follower(&w).speed.is_sign_negative(),
            "kind {kind}"
        );
        follower_mut(&mut w).speed = f32::NAN;
        run_node(&mut w, A, PathId(0), 0);
        assert!(follower(&w).speed.is_nan());
    }
    for kind in [3u32, 5] {
        let mut w = world(vec![control(kind << 1, 0, 0, 0)], &program(&[]));
        follower_mut(&mut w).speed = -0.0;
        run_node(&mut w, A, PathId(0), 0);
        assert!(
            follower(&w).speed == 0.0 && follower(&w).speed.is_sign_positive(),
            "kind {kind}"
        );
        follower_mut(&mut w).speed = 0.0;
        run_node(&mut w, A, PathId(0), 0);
        assert!(follower(&w).speed == 0.0 && follower(&w).speed.is_sign_negative());
    }
}

#[test]
fn a_speed_class_comes_from_the_table() {
    let mut w = world(
        vec![control(2 << 18, 0, 0, 0), control(0, 0, 0, 0)],
        &program(&[]),
    );
    w.paths.node_events.speed_classes = [0, 5, 6, 7, 0, 0, 0, 0];
    follower_mut(&mut w).holds.set_speed_class(5);
    run_node(&mut w, A, PathId(0), 1);
    assert_eq!(follower(&w).holds.speed_class(), 5);
    run_node(&mut w, A, PathId(0), 0);
    assert_eq!(follower(&w).holds.speed_class(), 6);
}

#[test]
fn the_nodes_hold_bit_is_copied_to_the_follower() {
    let mut w = world(
        vec![control(0, 0, 1 << 8, 0), control(0, 0, 0, 0)],
        &program(&[]),
    );
    run_node(&mut w, A, PathId(0), 0);
    assert!(follower(&w).holds.node_link_bit());
    run_node(&mut w, A, PathId(0), 1);
    assert!(!follower(&w).holds.node_link_bit());
}

#[test]
fn a_node_can_set_the_speed_that_covers_the_rest_of_the_path() {
    let mut w = world(vec![control(0, 1 << 9, 0, 8 << 12)], &program(&[]));
    follower_mut(&mut w).t = 0.25;
    run_node(&mut w, A, PathId(0), 0);
    let expected = speed_to_end(&w.paths.registry, PathId(0), 0.25, 8);
    assert_eq!(follower(&w).speed, expected);
    assert_ne!(expected, 100.0);
}

#[test]
fn a_window_blends_angles_and_speeds_to_its_end_node() {
    // The first node blends both (bits 17 and 16), its end node is the one with id 3.
    let mut start = control(3 << 16 | 3 << 21 | 40 << 7, 0, 0, 100 << 23);
    start.t = 0.25;
    let mut end = with_id(control(20 << 7, 0, 0, 200 << 23 | 8 << 12), 3);
    end.t = 0.75;
    let mut w = world(vec![start, end], &program(&[]));
    run_node(&mut w, A, PathId(0), 0);
    let f = follower(&w);
    assert_eq!(f.blend.blend_mode(), 3);
    assert!(!f.blend.on_clock());
    assert_eq!((f.window_start, f.window_end), (0.25, 0.75));
    assert_eq!(
        (
            f.angles.yaw_start(),
            f.angles.yaw_end(),
            f.angles.pitch_start(),
            f.blend.pitch_end()
        ),
        (100, 200, 40, 20)
    );
    assert_eq!(f.start_speed, 100.0);
    assert!((f.end_speed - 12.5).abs() < 1e-3, "{}", f.end_speed);
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.target_yaw, actor.rotation.y), (100.0, 100.0));
    assert_eq!((actor.target_pitch, actor.rotation.x), (40.0, 40.0));
    // Only the speed blended: the angles stay.
    let mut start = control(2 << 16 | 3 << 21, 0, 0, 100 << 23);
    start.t = 0.25;
    let mut end = with_id(control(20 << 7, 0, 0, 200 << 23 | 8 << 12), 3);
    end.t = 0.75;
    let mut w = world(vec![start, end], &program(&[]));
    run_node(&mut w, A, PathId(0), 0);
    let f = follower(&w);
    assert_eq!((f.blend.blend_mode(), f.angles.yaw_start()), (2, 0));
    assert!((f.end_speed - 12.5).abs() < 1e-3, "{}", f.end_speed);
    assert_eq!(w.framework.actors.get(A).target_yaw, 0.0);
    // Only the angles blended: the speeds stay.
    let mut w = world(
        vec![
            control(1 << 16 | 3 << 21, 0, 0, 0),
            with_id(control(0, 0, 0, 0), 3),
        ],
        &program(&[]),
    );
    run_node(&mut w, A, PathId(0), 0);
    assert_eq!(
        (follower(&w).start_speed, follower(&w).end_speed),
        (0.0, 0.0)
    );
}

#[test]
fn the_target_angles_follow_the_interpolation_bits() {
    let node = control(33 << 7, 0, 0, 77 << 23);
    let mut w = world(vec![node], &program(&[]));
    follower_mut(&mut w).options.0 = 3 << 14;
    run_node(&mut w, A, PathId(0), 0);
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.target_yaw, actor.target_pitch), (77.0, 33.0));
    for blocked in [1u32 << 13, 1 << 6] {
        let mut w = world(vec![node], &program(&[]));
        follower_mut(&mut w).options.0 = 3 << 14 | blocked;
        run_node(&mut w, A, PathId(0), 0);
        assert_eq!(w.framework.actors.get(A).target_yaw, 0.0);
    }
    let mut w = world(vec![node], &program(&[]));
    follower_mut(&mut w).options.0 = 3 << 14;
    follower_mut(&mut w).holds.0 |= 1;
    run_node(&mut w, A, PathId(0), 0);
    assert_eq!(w.framework.actors.get(A).target_pitch, 0.0);
    let mut w = world(vec![node], &program(&[]));
    follower_mut(&mut w).options.0 = 1 << 15;
    run_node(&mut w, A, PathId(0), 0);
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.target_yaw, actor.target_pitch), (77.0, 0.0));
}

#[test]
fn a_fade_of_one_quarter_has_a_speed_and_one_of_none_has_none() {
    for (quarters, speed) in [(1u32, 0.25f32), (0, 0.0), (2, 0.5)] {
        let node = action(7, quarters << 16, 1 << 3, 0, 0);
        let (w, _) = run(vec![node], 0);
        let actor = w.framework.actors.get(A);
        assert_eq!(actor.presentation.fade_state(), FadeState::OutAndDelete);
        assert_eq!(
            actor.local_raw()[0..4],
            speed.to_be_bytes(),
            "quarters {quarters}"
        );
    }
}
