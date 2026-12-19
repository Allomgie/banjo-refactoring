//! Unit tests of the path scripts: what the oracle cannot reach (the glitch candidates, the
//! reproduced rows, the hooks' identities) and what its stubs answer alike.

use super::PathId;
use super::script::{
    ScriptTiming, animation_controller, find_node, jiggy_count_hook, run_script, set_window,
    set_window_angles, set_window_speeds, spawn_path_follower,
};
use super::test_support::*;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::AnimationId;
use crate::actors::framework::flags::FadeState;
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::CubePropRef;
use crate::subsystems::paths::registry::{PathNode, SplinePath, follow_target, register_path};
use bt_core::math::vec3::ShortVec3;

fn c(opcode: i32, argument: i32) -> Vec<i32> {
    vec![0, op(opcode, argument)]
}

/// A command that is not due yet at the clock 10, so the script does not end after the others.
fn later() -> Vec<i32> {
    vec![1000, op(0, 0)]
}

/// A world whose follower runs the commands at the clock 10 (every command is due).
fn run_with(commands: Vec<Vec<i32>>, setup: impl FnOnce(&mut TestWorld)) -> TestWorld {
    let mut w = world(Vec::new(), &program(&commands));
    w.paths.registry.clock = 10.0;
    setup(&mut w);
    run_script(&mut w, A);
    w
}

fn run(commands: Vec<Vec<i32>>) -> TestWorld {
    run_with(commands, |_| {})
}

fn node_with_id(id: u32, t: f32) -> PathNode {
    PathNode {
        t,
        link: super::NodeLink(id << 21),
        ..PathNode::default()
    }
}

#[test]
fn the_hooks_are_the_functions_the_original_names() {
    let mut dialog = c(41, 5);
    dialog.push(0x0102_0304);
    let w = run(vec![dialog, vec![0, op(36, 77), 3 | 2 << 12]]);
    assert_eq!(
        w.hooks,
        [
            jiggy_count_hook::<TestWorld> as *const () as usize,
            spawn_path_follower::<TestWorld> as *const () as usize
        ]
    );
    assert!(w.log.contains(&"start_script_dialog 5 1 772 2".to_string()));
    // The spawn waits for the deferred call with the actor, the placement and the path.
    assert!(w.log.contains(&"defer [77, 8195, 0]".to_string()));
}

#[test]
fn the_jiggy_hook_asks_for_the_count_of_category_1() {
    let mut w = world(Vec::new(), &program(&[]));
    assert_eq!(jiggy_count_hook(&mut w, 1, 2, 3), 7);
    assert_eq!(w.log, ["collected_count 1"]);
}

#[test]
#[should_panic(expected = "paths: script 5 is beyond the recorded programs")]
fn g3_a_script_beyond_the_programs_stops() {
    run_with(vec![c(7, 1)], |w| follower_mut(w).head.set_script(5));
}

#[test]
#[should_panic(expected = "paths: script 1 has no command at word 3")]
fn g16_a_program_without_an_end_marker_stops_behind_the_asset() {
    let mut w = world(Vec::new(), &[0x10005, 0, op(7, 1)]);
    w.paths.registry.clock = 10.0;
    run_script(&mut w, A);
}

#[test]
#[should_panic(expected = "paths: command 21 names a node no path has")]
fn g7_a_jump_to_a_node_no_path_has_stops() {
    run(vec![c(21, 9)]);
}

#[test]
fn a_jump_moves_the_actor_to_the_node() {
    let mut w = world(vec![node_with_id(5, 0.5)], &program(&[c(21, 5)]));
    w.paths.registry.clock = 10.0;
    run_script(&mut w, A);
    assert_eq!(follower(&w).t, 0.5);
    assert_eq!(follower(&w).head.path(), PathId(0));
    assert_eq!(w.framework.actors.get(A).position, point(50.0, 0.0, 0.0));
}

#[test]
#[should_panic(expected = "paths: barrier 200 is beyond the table")]
fn g12_a_barrier_beyond_the_table_stops() {
    run(vec![c(32, 200)]);
}

#[test]
#[should_panic(expected = "paths: barrier 200 is beyond the table")]
fn g12_a_reset_of_a_barrier_beyond_the_table_stops() {
    run(vec![c(33, 200)]);
}

#[test]
fn a_barrier_counts_down_to_zero_and_holds_the_follower() {
    let w = run_with(vec![c(32, 3), later()], |w| {
        w.paths.registry.barriers[3] = 2;
        w.paths.registry.barriers[4] = 5;
    });
    assert_eq!(w.paths.registry.barriers[3], 1);
    assert_eq!(w.paths.registry.barriers[4], 5);
    assert_eq!(follower(&w).holds.event(), 4);
    assert_eq!(follower(&w).saved_elapsed, 10.0);
    let w = run_with(vec![c(32, 3)], |_| {});
    assert_eq!(w.paths.registry.barriers[3], 0);
}

#[test]
fn a_reset_gives_the_barrier_its_start_value() {
    let w = run_with(vec![c(33, 6)], |w| {
        w.paths.registry.barriers[6] = 1;
        w.paths.registry.barrier_starts[6] = 9;
        w.paths.registry.barrier_starts[7] = 8;
    });
    assert_eq!(w.paths.registry.barriers[6], 9);
    assert_eq!(w.paths.registry.barriers[7], 0);
}

#[test]
#[should_panic(expected = "paths: command 11 frees the focus slot of a follower that has none")]
fn g13_freeing_a_focus_slot_that_is_not_held_stops() {
    run(vec![c(11, 0)]);
}

#[test]
fn a_focus_slot_is_given_back() {
    let w = run_with(vec![c(11, 0)], |w| {
        follower_mut(w).options.0 |= 3 << 6;
        w.paths.registry.focus[2].in_use = true;
        w.paths.registry.focus[0].in_use = true;
    });
    assert_eq!(follower(&w).options.focus(), 0);
    assert!(!w.paths.registry.focus[2].in_use);
    assert!(w.paths.registry.focus[0].in_use);
}

#[test]
fn a_placement_actor_takes_the_first_free_focus_slot() {
    let w = run_with(vec![c(11, 5)], |w| {
        w.placement_actor = Some(A);
        w.paths.registry.focus[0].in_use = true;
        follower_mut(w).holds.0 |= 7;
        follower_mut(w).options.0 |= 7 << 13;
    });
    assert_eq!(follower(&w).options.focus(), 2);
    assert!(follower(&w).holds.follow() == 0);
    assert!(!follower(&w).options.faces_player());
    assert!(!follower(&w).options.interpolates_yaw());
    assert!(!follower(&w).options.interpolates_pitch());
    let slot = w.paths.registry.focus[1];
    assert!(slot.in_use && !slot.fixed);
    assert_eq!(slot.marker, Some(MarkerId(3)));
    assert_eq!(w.log, ["cached_asset 0", "actor_by_placement 5"]);
}

#[test]
fn a_placement_prop_takes_a_fixed_focus_slot() {
    let w = run_with(vec![c(11, 5)], |w| {
        w.placement_prop = Some(CubePropRef(1));
        w.prop_position = ShortVec3 { x: 1, y: 2, z: 3 };
    });
    let slot = w.paths.registry.focus[0];
    assert!(slot.in_use && slot.fixed);
    assert_eq!(slot.position, ShortVec3 { x: 1, y: 2, z: 3 });
    assert_eq!(follower(&w).options.focus(), 1);
    assert!(w.log.contains(&"cube_prop_by_placement 5".to_string()));
    assert!(w.log.contains(&"cube_prop_position 0".to_string()));
}

#[test]
fn r4_a_placement_nobody_has_sets_the_slot_without_taking_it() {
    let w = run_with(vec![c(11, 5)], |_| {});
    assert_eq!(follower(&w).options.focus(), 1);
    assert!(!w.paths.registry.focus[0].in_use);
}

#[test]
fn a_placement_with_all_slots_taken_changes_no_slot() {
    let w = run_with(vec![c(11, 5)], |w| {
        w.placement_actor = Some(A);
        for slot in &mut w.paths.registry.focus {
            slot.in_use = true;
        }
    });
    assert_eq!(follower(&w).options.focus(), 0);
}

#[test]
#[should_panic(expected = "paths: command delete names the empty follow slot 9")]
fn g15_deleting_the_actor_of_an_empty_slot_stops() {
    run(vec![c(34, 9)]);
}

#[test]
#[should_panic(expected = "paths: command delete names the empty follow slot 9")]
fn g15_deleting_with_a_camera_reset_of_an_empty_slot_stops() {
    run(vec![c(35, 9)]);
}

#[test]
#[should_panic(expected = "paths: command follow names the empty follow slot 9")]
fn g15_following_the_actor_of_an_empty_slot_stops() {
    run(vec![c(10, 9)]);
}

#[test]
fn the_delete_commands_mark_the_actors_own_marker_or_the_slots() {
    let w = run(vec![c(34, 0), c(34, 2)]);
    assert!(w.log.contains(&"mark_marker_for_deletion 3".to_string()));
    assert!(w.log.contains(&"mark_marker_for_deletion 5".to_string()));
    let w = run(vec![c(35, 0)]);
    assert!(w.log.contains(&"set_main_camera_mode 2".to_string()));
}

fn without_follower(w: &mut TestWorld) {
    w.framework
        .actors
        .get_mut(ActorIndex(1))
        .activity
        .set_path_follower(None);
}

#[test]
#[should_panic(expected = "paths: follow on an actor without a follower")]
fn g14_following_for_an_actor_without_a_follower_stops() {
    run_with(vec![c(10, 2)], without_follower);
}

#[test]
#[should_panic(expected = "paths: start on an actor without a follower")]
fn g14_starting_a_script_on_an_actor_without_a_follower_stops() {
    run_with(vec![c(42, 1 | 2 << 12)], without_follower);
}

#[test]
#[should_panic(expected = "paths: pause on an actor without a follower")]
fn g14_pausing_an_actor_without_a_follower_stops() {
    run_with(vec![c(43, 2)], without_follower);
}

#[test]
#[should_panic(expected = "paths: resume on an actor without a follower")]
fn g14_resuming_an_actor_without_a_follower_stops() {
    run_with(vec![c(44, 2)], without_follower);
}

#[test]
fn r1_a_pause_saves_the_running_actors_elapsed_time() {
    let w = run_with(vec![c(43, 2)], |w| {
        follower_mut(w).start_time = 4.0;
        second_mut(w).start_time = 1.0;
    });
    assert_eq!(second(&w).wait, 1_700_000.0);
    assert_eq!(second(&w).saved_elapsed, 6.0);
    // A pause of the running actor itself.
    let w = run_with(vec![c(43, 0)], |_| {});
    assert_eq!(follower(&w).wait, 1_700_000.0);
}

#[test]
fn a_pause_of_a_program_counted_by_the_parameter_saves_nothing() {
    let mut w = world(Vec::new(), &[0x10006, 0, op(43, 2), 0, 2, 0, 0, 0]);
    follower_mut(&mut w).t = 0.5;
    run_script(&mut w, A);
    assert_eq!(second(&w).wait, 1_700_000.0);
    assert_eq!(second(&w).saved_elapsed, 0.0);
}

#[test]
fn a_resume_clears_the_wait() {
    let w = run_with(vec![c(44, 2)], |w| second_mut(w).wait = 5.0);
    assert_eq!(second(&w).wait, 0.0);
    assert_eq!(follower(&w).wait, 0.0);
}

#[test]
fn a_started_script_begins_at_the_clock() {
    let w = run_with(vec![c(42, 1 | 2 << 12)], |w| {
        second_mut(w).saved_elapsed = 3.0;
        second_mut(w).head.set_script(7);
    });
    assert_eq!(second(&w).head.script(), 1);
    assert_eq!(second(&w).start_time, 10.0);
    assert_eq!(second(&w).saved_elapsed, 0.0);
    assert_eq!(second(&w).head.command(), 0);
}

#[test]
fn a_script_started_on_the_actor_itself_goes_on_at_its_second_word() {
    // The command sets the index to 0; the loop adds 2.
    let w = run(vec![c(42, 1), vec![50, op(7, 1)]]);
    assert_eq!(follower(&w).head.command(), 2);
    assert_eq!(follower(&w).start_time, 10.0);
}

#[test]
fn a_command_is_due_at_its_time_and_not_one_tick_before() {
    let mut w = world(
        Vec::new(),
        &program(&[vec![10, op(19, 8)], vec![11, op(19, 4)]]),
    );
    w.paths.registry.clock = 10.0;
    run_script(&mut w, A);
    // The first is due (10 <= 10), the second waits.
    assert_eq!(follower(&w).wait, 2.0);
    assert_eq!(follower(&w).head.command(), 3);
}

#[test]
fn a_command_of_a_parameter_program_is_due_at_the_parameter() {
    let words = [
        0x10006,
        2_000_000,
        op(19, 4),
        2_000_001,
        op(19, 8),
        0,
        2,
        0,
        0,
        0,
    ];
    let mut w = world(Vec::new(), &words);
    follower_mut(&mut w).t = 0.5;
    run_script(&mut w, A);
    assert_eq!(follower(&w).wait, 1.0);
    assert_eq!(follower(&w).saved_elapsed, 0.0);
}

#[test]
fn a_program_of_an_unknown_timing_runs_no_command() {
    let w = {
        let mut w = world(Vec::new(), &[0x10007, 0, op(19, 4), 0, 2, 0, 0, 0]);
        w.paths.registry.clock = 10.0;
        run_script(&mut w, A);
        w
    };
    assert_eq!(follower(&w).wait, 0.0);
}

#[test]
fn a_hold_stops_the_script_before_its_commands() {
    let w = run_with(vec![c(19, 4)], |w| follower_mut(w).wait = 0.5);
    assert_eq!(follower(&w).wait, 0.5);
    assert_eq!(follower(&w).head.command(), 1);
    for hold in [
        |w: &mut TestWorld| follower_mut(w).options.0 |= 1 << 9,
        |w: &mut TestWorld| follower_mut(w).holds.0 |= 1 << 7,
        |w: &mut TestWorld| follower_mut(w).holds.0 |= 1 << 18,
        |w: &mut TestWorld| follower_mut(w).cap = 0.5,
    ] {
        let w = run_with(vec![c(19, 4)], hold);
        assert_eq!(follower(&w).wait, 0.0);
    }
    // A pod time of zero or below, and a wait of -0.0, hold nothing.
    let w = run_with(vec![c(19, 4)], |w| {
        follower_mut(w).cap = -0.0;
        follower_mut(w).wait = -0.0;
    });
    assert_eq!(follower(&w).wait, 1.0);
}

#[test]
fn the_end_marker_clears_the_script() {
    let w = run_with(Vec::new(), |w| {
        follower_mut(w).start_time = 3.0;
        follower_mut(w).saved_elapsed = 0.0;
    });
    let f = follower(&w);
    assert_eq!(
        (
            f.head.script(),
            f.head.command(),
            f.start_time,
            f.saved_elapsed
        ),
        (0, 0, 0.0, 0.0)
    );
}

#[test]
fn a_resumed_script_restores_the_elapsed_time() {
    let w = run_with(vec![c(7, 1), later()], |w| {
        follower_mut(w).saved_elapsed = 4.0
    });
    assert_eq!(follower(&w).start_time, 6.0);
    assert_eq!(follower(&w).saved_elapsed, 0.0);
    // A program counted by the parameter keeps its start time.
    let mut w = world(
        Vec::new(),
        &[0x10006, 0, op(7, 1), 2_000_000_000, op(0, 0), 0, 2, 0, 0, 0],
    );
    follower_mut(&mut w).saved_elapsed = 4.0;
    follower_mut(&mut w).start_time = 7.0;
    run_script(&mut w, A);
    assert_eq!(follower(&w).start_time, 7.0);
    assert_eq!(follower(&w).saved_elapsed, 0.0);
}

#[test]
fn the_asset_is_asked_for_at_every_run() {
    let mut w = world(Vec::new(), &program(&[]));
    w.paths.registry.script_asset = 3;
    run_script(&mut w, A);
    assert_eq!(w.log, ["cached_asset 3"]);
}

#[test]
fn the_holds_save_the_elapsed_time_of_a_clock_program_only() {
    for command in [c(19, 4), c(20, 0x69 + 2), c(28, 1), c(29, 1), c(32, 1)] {
        let w = run_with(vec![command.clone(), later()], |w| {
            follower_mut(w).start_time = 3.0
        });
        assert_eq!(follower(&w).saved_elapsed, 7.0, "{command:?}");
    }
    let mut w = world(Vec::new(), &[0x10006, 0, op(19, 4), 0, 2, 0, 0, 0]);
    run_script(&mut w, A);
    assert_eq!(follower(&w).saved_elapsed, 0.0);
}

#[test]
fn the_hold_commands_set_their_fields() {
    let w = run(vec![c(19, 8)]);
    assert_eq!(follower(&w).wait, 2.0);
    let w = run(vec![c(20, 0x69 + 3)]);
    assert_eq!(follower(&w).options.wait_mode(), 3);
    let w = run(vec![c(28, 4)]);
    assert_eq!(
        (
            follower(&w).holds.sequence(),
            follower(&w).holds.reset_sequence()
        ),
        (5, false)
    );
    let w = run(vec![c(29, 4)]);
    assert_eq!(
        (
            follower(&w).holds.sequence(),
            follower(&w).holds.reset_sequence()
        ),
        (5, true)
    );
    let w = run(vec![c(31, 6)]);
    assert_eq!(follower(&w).cap, 6.0);
}

#[test]
fn the_sequence_flag_is_stored_with_its_reset_bit() {
    let w = run(vec![c(27, 0x4000 | 0x123)]);
    assert!(w.log.contains(&"sequence_flag 291".to_string()));
    assert!(w.log.contains(&"store_progress_flag 677 1".to_string()));
    let w = run(vec![c(27, 0x123)]);
    assert!(w.log.contains(&"store_progress_flag 677 0".to_string()));
}

#[test]
fn the_flag_commands_set_their_flags() {
    let w = run(vec![c(30, 0), c(52, 0)]);
    assert!(w.log.contains(&"set_progress_flag 1604".to_string()));
    assert!(w.log.contains(&"set_progress_flag 0".to_string()));
}

#[test]
fn the_player_and_camera_commands_pass_their_arguments() {
    let w = run(vec![
        c(46, 4586),
        c(47, 1),
        c(47, 0),
        c(53, 1),
        c(53, 0),
        c(49, 77),
    ]);
    for line in [
        "set_main_player_model_byte 4586",
        "set_main_player_control_lock 0",
        "set_main_player_control_lock 2",
        "set_main_camera_near_override 5",
        "set_main_camera_near_override 0",
        "set_alpha_and_stop_fade 0 77",
    ] {
        assert!(w.log.contains(&line.to_string()), "{line}");
    }
}

#[test]
fn the_intro_text_is_shown_with_its_fixed_strings_and_style() {
    let w = run(vec![c(51, 43872)]);
    assert!(
        w.log
            .contains(&"show_intro_text 0x18bc 43872 2 2".to_string())
    );
}

#[test]
fn the_flag_bits_of_the_actor_follow_the_arguments() {
    let w = run(vec![c(13, 1), c(48, 3)]);
    let flags = w.framework.actors.get(A).lifecycle.0;
    assert_eq!(flags >> 18 & 3, 3);
    let w = run(vec![c(13, 0), c(48, 2)]);
    let flags = w.framework.actors.get(A).lifecycle.0;
    assert_eq!(flags >> 18 & 3, 0);
    let w = run(vec![c(54, 5), c(55, 0x13)]);
    let actor = w.framework.actors.get(A);
    assert_eq!(actor.presentation.blink_step(), 5);
    assert_eq!(actor.behaviour.draw_mode(), 3);
    let w = run(vec![c(56, 3)]);
    assert!(follower(&w).options.delete_at_end());
    let w = run(vec![c(56, 2)]);
    assert!(!follower(&w).options.delete_at_end());
}

#[test]
fn a_fade_takes_the_sign_and_the_magnitude_of_its_argument() {
    for (argument, state, speed) in [
        (0xFFFC, FadeState::OutAndDelete, 1.0f32),
        (4, FadeState::In, 1.0),
        (0, FadeState::None, 0.0),
        (0x8000, FadeState::OutAndDelete, 8192.0),
        (1, FadeState::In, 0.25),
    ] {
        let w = run(vec![c(40, argument)]);
        let actor = w.framework.actors.get(A);
        assert_eq!(actor.presentation.fade_state(), state, "{argument:#x}");
        assert_eq!(
            actor.local_raw()[0..4],
            speed.to_be_bytes(),
            "{argument:#x}"
        );
        assert_eq!(actor.local_raw()[4..8], 0.0f32.to_be_bytes());
    }
}

#[test]
fn the_target_angles_follow_their_conditions() {
    // Command 7 needs the yaw interpolation (bit 15), 8 the pitch's (bit 14); a follower that
    // faces the player (bit 13), follows a slot or has a focus is left alone.
    let w = run_with(vec![c(7, 90), c(8, 45)], |w| {
        follower_mut(w).options.0 = 3 << 14
    });
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.target_yaw, actor.target_pitch), (90.0, 45.0));
    for blocked in [
        |w: &mut TestWorld| follower_mut(w).options.0 |= 1 << 13,
        |w: &mut TestWorld| follower_mut(w).holds.0 |= 1,
        |w: &mut TestWorld| follower_mut(w).options.0 |= 1 << 6,
    ] {
        let w = run_with(vec![c(7, 90), c(8, 45)], |w| {
            follower_mut(w).options.0 = 3 << 14;
            blocked(w);
        });
        let actor = w.framework.actors.get(A);
        assert_eq!((actor.target_yaw, actor.target_pitch), (0.0, 0.0));
    }
    let w = run(vec![c(7, 90), c(8, 45)]);
    assert_eq!(w.framework.actors.get(A).target_yaw, 0.0);
}

#[test]
fn a_follow_command_names_the_slot_and_clears_the_rest() {
    let w = run_with(vec![c(10, 2 | 7 << 6)], |w| {
        second_mut(w).options.0 = 7 << 13 | 3 << 6;
    });
    assert_eq!(second(&w).holds.follow(), 7);
    assert_eq!(second(&w).options.focus(), 0);
    assert!(!second(&w).options.faces_player());
    assert!(!second(&w).options.interpolates_yaw());
    assert!(!second(&w).options.interpolates_pitch());
    let w = run(vec![c(10, 5 << 6)]);
    assert_eq!(follower(&w).holds.follow(), 5);
}

#[test]
fn the_speed_class_and_the_named_actor_are_stored() {
    let w = run(vec![c(12, 5)]);
    assert_eq!(follower(&w).holds.speed_class(), 5);
    let w = run_with(vec![c(37, 4)], |_| {});
    assert_eq!(follow_target(&w, 4), Some(MarkerId(3)));
}

#[test]
fn a_path_can_become_a_b_spline() {
    let w = run(vec![c(45, 1)]);
    assert_eq!(w.paths.registry.paths[0].path.subtype, 1);
    let w = run_with(vec![c(45, 0)], |w| {
        w.paths.registry.paths[0].path.subtype = 1
    });
    assert_eq!(w.paths.registry.paths[0].path.subtype, 0);
}

#[test]
fn the_animation_commands_log_the_controller_calls_in_order() {
    let mut play = c(14, 77);
    play.push(2_000_000);
    let w = run_with(vec![play], |w| w.animation = None);
    assert_eq!(
        w.log[1..],
        [
            "animation_of",
            "acquire_animation",
            "reset_animation 9",
            "sequence_animation 77 false",
            "set_animation_index 9 1077",
            "set_animation_duration 9 0.5",
            "set_animation_direction 9 Forward",
            "start_animation 9",
            "set_animation_timer 9 0.00001",
        ]
    );
    assert_eq!(follower(&w).animation_duration, 0.5);
    assert_eq!(follower(&w).options.animation(), 1077);
    let mut transition = c(15, 0);
    transition.push(1_000_000);
    let w = run_with(vec![transition, c(16, 0), c(17, 0)], |w| {
        w.animation = AnimationId::from_raw(4);
    });
    assert_eq!(
        w.log[1..],
        [
            "animation_of",
            "set_animation_transition 4 0.25",
            "animation_of",
            "set_animation_playback 4 Once",
            "animation_of",
            "set_animation_playback 4 Loop",
        ]
    );
}

#[test]
fn the_window_commands_set_the_window_then_its_angles_or_speeds() {
    let mut angles = c(38, 0);
    angles.extend([5 << 16 | 7, 2_000_000]);
    let w = run_with(vec![angles], |w| {
        w.framework.actors.get_mut(A).rotation.y = 100.0;
        w.framework.actors.get_mut(A).rotation.x = 20.0;
        follower_mut(w).t = 0.25;
    });
    let f = follower(&w);
    assert_eq!(f.blend.blend_mode(), 1);
    assert_eq!((f.window_start, f.window_end), (10.0, 10.0));
    assert!(f.blend.on_clock());
    assert_eq!(
        (
            f.angles.yaw_start(),
            f.angles.yaw_end(),
            f.angles.pitch_start(),
            f.blend.pitch_end()
        ),
        (100, 5, 20, 7)
    );
    let mut speeds = c(39, 0);
    speeds.extend([8, 2_000_000]);
    let w = run_with(vec![speeds], |w| follower_mut(w).speed = 30.0);
    let f = follower(&w);
    assert_eq!(f.blend.blend_mode(), 2);
    assert_eq!(f.start_speed, 30.0);
    assert!((f.end_speed - 25.0).abs() < 1e-3, "{}", f.end_speed);
}

#[test]
fn a_truncated_command_stops() {
    let result = std::panic::catch_unwind(|| {
        let mut w = world(Vec::new(), &[0x10005, 0, op(14, 1)]);
        run_script(&mut w, A);
    });
    let message = *result.unwrap_err().downcast::<String>().unwrap();
    assert!(
        message.starts_with("paths: command 14 has words behind"),
        "{message}"
    );
}

#[test]
fn the_window_helpers_follow_the_timing() {
    let mut w = world(Vec::new(), &program(&[]));
    w.paths.registry.clock = 12.0;
    follower_mut(&mut w).t = 0.3;
    set_window(&mut w, A, 1_000_000, 2, ScriptTiming::PARAMETER, 5);
    let f = follower(&w);
    assert_eq!(
        (f.window_start, f.window_end, f.blend.on_clock()),
        (0.3, 0.25, false)
    );
    assert_eq!(f.blend.blend_mode(), 2);
    set_window(&mut w, A, 1_000_000, 1, ScriptTiming::CLOCK, 5);
    let f = follower(&w);
    assert_eq!(
        (f.window_start, f.window_end, f.blend.on_clock()),
        (12.0, 17.0, true)
    );
    set_window(&mut w, A, 0, 3, ScriptTiming(7), 9);
    let f = follower(&w);
    assert_eq!(
        (f.window_start, f.window_end, f.blend.blend_mode()),
        (12.0, 17.0, 3)
    );
}

#[test]
fn the_angle_window_takes_the_rotation_and_the_word() {
    let mut w = world(Vec::new(), &program(&[]));
    w.framework.actors.get_mut(A).rotation.y = 359.0;
    w.framework.actors.get_mut(A).rotation.x = 12.0;
    set_window_angles(&mut w, A, 0x0123_0145);
    let f = follower(&w);
    assert_eq!(
        (
            f.angles.yaw_start(),
            f.angles.yaw_end(),
            f.angles.pitch_start()
        ),
        (359, 0x123, 12)
    );
    assert_eq!(f.blend.pitch_end(), 0x145);
    let actor = w.framework.actors.get(A);
    assert_eq!((actor.target_yaw, actor.target_pitch), (359.0, 12.0));
}

#[test]
fn the_speed_window_covers_the_rest_of_the_path_in_the_time() {
    let mut w = world(Vec::new(), &program(&[]));
    follower_mut(&mut w).speed = -20.0;
    set_window_speeds(&mut w, A, 2_000_000, 8);
    let f = follower(&w);
    assert_eq!(f.start_speed, -20.0);
    assert!((f.end_speed - 25.0).abs() < 1e-3, "{}", f.end_speed);
}

#[test]
#[should_panic(expected = "paths: a speed window on a follower without a path")]
fn g11_a_speed_window_without_a_path_stops() {
    let mut w = world(Vec::new(), &program(&[]));
    follower_mut(&mut w).head.set_path(PathId(-1));
    set_window_speeds(&mut w, A, 0, 4);
}

#[test]
fn the_animation_controller_is_taken_and_reset_when_missing() {
    let mut w = world(Vec::new(), &program(&[]));
    let id = animation_controller(&mut w, A);
    assert_eq!(id.0.get(), 9);
    assert_eq!(
        w.log,
        ["animation_of", "acquire_animation", "reset_animation 9"]
    );
    let mut w = world(Vec::new(), &program(&[]));
    w.animation = AnimationId::from_raw(4);
    assert_eq!(animation_controller(&mut w, A).0.get(), 4);
    assert_eq!(w.log, ["animation_of"]);
}

fn two_paths(nodes_a: Vec<PathNode>, nodes_b: Vec<PathNode>) -> TestWorld {
    let mut w = world(nodes_a, &program(&[]));
    let path = SplinePath {
        points: vec![point(0.0, 0.0, 0.0), point(0.0, 100.0, 0.0)],
        ..SplinePath::default()
    };
    register_path(&mut w.paths.registry, path, nodes_b);
    w
}

#[test]
fn a_node_is_found_on_the_current_path_first() {
    let mut w = two_paths(vec![node_with_id(4, 0.25)], vec![node_with_id(4, 0.5)]);
    let found = find_node(&mut w, 4, PathId(1)).unwrap();
    assert_eq!((found.path, found.t), (PathId(1), 0.5));
    assert_eq!(found.position, point(0.0, 50.0, 0.0));
    let found = find_node(&mut w, 4, PathId(-1)).unwrap();
    assert_eq!((found.path, found.t), (PathId(0), 0.25));
    assert_eq!(found.position, point(25.0, 0.0, 0.0));
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!(found.path, PathId(0));
    assert!(find_node(&mut w, 5, PathId(0)).is_none());
}

#[test]
fn the_node_of_another_path_is_found_after_the_current_one() {
    let mut w = two_paths(vec![node_with_id(1, 0.25)], vec![node_with_id(4, 0.5)]);
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!(found.path, PathId(1));
}

#[test]
fn a_control_node_of_mode_7_gives_its_angles() {
    let mut node = node_with_id(4, 0.5);
    // Timed, orientation mode 7, a pitch of 90 (bits 15 to 7), a yaw of 45 (bits 31 to 23).
    node.control.0 = 1 | 7 << 4 | 90 << 7;
    node.action.0 = 45 << 23;
    let mut w = two_paths(vec![node], Vec::new());
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!((found.yaw, found.pitch), (45.0, 90.0));
    // An action node (bit 0 of the action word) or an untimed node has none.
    let mut action = node;
    action.action.0 |= 1;
    let mut w = two_paths(vec![action], Vec::new());
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!((found.yaw, found.pitch), (-9999.0, -9999.0));
    let mut untimed = node;
    untimed.control.0 &= !1;
    let mut w = two_paths(vec![untimed], Vec::new());
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!((found.yaw, found.pitch), (-9999.0, -9999.0));
    let mut mode = node;
    mode.control.0 = 1 | 6 << 4;
    let mut w = two_paths(vec![mode], Vec::new());
    let found = find_node(&mut w, 4, PathId(0)).unwrap();
    assert_eq!((found.yaw, found.pitch), (-9999.0, -9999.0));
}

#[test]
fn a_spawn_puts_the_actor_on_the_node() {
    let mut node = node_with_id(3, 0.5);
    node.control.0 = 1 | 7 << 4 | 90 << 7;
    node.action.0 = 45 << 23;
    let mut w = world(vec![node], &program(&[]));
    w.spawned = Some(ActorIndex(1));
    spawn_path_follower(&mut w, &[77, 3 | 2 << 12, 0]);
    assert_eq!(
        w.spawn_request,
        Some((ActorId(77), point(50.0, 0.0, 0.0), 45))
    );
    let f = second(&w);
    assert_eq!((f.head.path(), f.t), (PathId(0), 0.5));
    let actor = w.framework.actors.get(ActorIndex(1));
    assert_eq!((actor.target_pitch, actor.rotation.x), (90.0, 90.0));
    assert!(actor.behaviour.alternative_update());
    assert_eq!(follow_target(&w, 2), Some(MarkerId(5)));
}

#[test]
fn r2_a_spawn_on_a_node_without_angles_takes_the_marker_value() {
    let mut w = world(vec![node_with_id(3, 0.5)], &program(&[]));
    w.spawned = Some(ActorIndex(1));
    w.paths.registry.follow_targets[1] = None;
    spawn_path_follower(&mut w, &[77, 3, 0]);
    assert_eq!(w.spawn_request.unwrap().2, -9999);
    assert_eq!(w.framework.actors.get(ActorIndex(1)).target_pitch, -9999.0);
    // Slot 0 names no follow target: the table is as it was.
    assert_eq!(follow_target(&w, 1), None);
}

#[test]
#[should_panic(expected = "paths: command 36 names a node on no path")]
fn g9_a_spawn_on_a_node_no_path_has_stops() {
    let mut w = world(Vec::new(), &program(&[]));
    w.spawned = Some(ActorIndex(1));
    spawn_path_follower(&mut w, &[77, 3, 0]);
}

#[test]
#[should_panic(expected = "paths: command 36's spawn gives no actor")]
fn g10_a_spawn_that_gives_no_actor_stops() {
    let mut w = world(vec![node_with_id(3, 0.5)], &program(&[]));
    spawn_path_follower(&mut w, &[77, 3, 0]);
}

#[test]
#[should_panic(expected = "paths: command 36's actor has no follower")]
fn g10_a_spawned_actor_without_a_follower_stops() {
    let mut w = world(vec![node_with_id(3, 0.5)], &program(&[]));
    w.spawned = Some(ActorIndex(1));
    without_follower(&mut w);
    spawn_path_follower(&mut w, &[77, 3, 0]);
}

#[test]
fn the_setters_keep_the_low_bits_and_leave_their_neighbours() {
    use super::follower::{FollowerAngles, FollowerHolds};
    let mut holds = FollowerHolds(0);
    holds.set_travel_mode(7);
    assert_eq!(holds.travel_mode(), 3);
    assert!(!holds.node_link_bit());
    let mut angles = FollowerAngles(0);
    angles.set_yaw_end(0x1A4);
    angles.set_yaw_start(0x3FF);
    assert_eq!((angles.yaw_start(), angles.yaw_end()), (0x1FF, 0x1A4));
}

#[test]
fn a_target_angle_needs_its_own_interpolation() {
    for yaw in [true, false] {
        let mut w = world(Vec::new(), &program(&[c(7, 33), c(8, 44)]));
        w.paths.registry.clock = 10.0;
        {
            let options = &mut follower_mut(&mut w).options;
            options.set_faces_player(false);
            options.set_interpolates_yaw(yaw);
            options.set_interpolates_pitch(!yaw);
        }
        run_script(&mut w, A);
        let actor = w.framework.actors.get(A);
        let expected = if yaw { (33.0, 0.0) } else { (0.0, 44.0) };
        assert_eq!(
            (actor.target_yaw, actor.target_pitch),
            expected,
            "yaw {yaw}"
        );
    }
}

#[test]
#[should_panic(expected = "paths: a script runs its commands without an end")]
fn g17_a_script_that_restarts_itself_at_time_zero_stops() {
    // Command 42 on the actor itself sets the index to 0, the loop adds 2: the command at word 2
    // reads the opcode word as its time (due at the parameter 0.9) and runs the same command.
    let mut w = world(
        Vec::new(),
        &[0x10006, 0, op(42, 1), op(42, 1), 0, 2, 0, 0, 0],
    );
    follower_mut(&mut w).t = 0.9;
    run_script(&mut w, A);
}
