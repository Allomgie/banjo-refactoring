//! Unit tests of the exploders: the decisions between two calls of one stub, the thresholds and the
//! panics that the oracle's stubs (which answer every call alike) cannot tell apart.

use super::RayHit;
use super::api::{
    drop_exploder_bones, explode, explode_at, explode_later, explode_model, explode_model_later,
    keep_exploder_bones, set_exploder_dust, set_exploder_gravity, set_exploder_impact_sound,
    set_exploder_max_bounces, set_exploder_model, set_exploder_radius, set_exploder_section,
    set_exploder_speed, set_exploder_spin,
};
use super::kind::{
    DustKind, ExploderLocal, ExploderOptions, ExploderPiece, ExploderSections, ImpactSound,
    exploder_on_message, exploder_update, release_model_instance,
};
use super::pieces::{
    activate_piece, apply_options, impact_dust, impact_sound, mark_model_options, move_pieces,
    pieces_from_pose, pieces_from_skeleton, pose_exploder, set_defaults, throw_pieces,
};
use super::skeleton::{
    PieceState, SkeletonLocal, SkeletonPiece, SkeletonSections, bounce_sound, explode_skeleton,
    explode_skeleton_at, explode_skeleton_at_short, explode_skeleton_later, inherit_from_source,
    pose_skeleton, set_skeleton_light_group, set_skeleton_section, set_skeleton_sound_set,
    set_skeleton_speed, set_skeleton_spin, skeleton_first_update, skeleton_on_message,
    skeleton_pieces_from_pose, skeleton_pieces_from_rest, skeleton_update, throw_piece,
    throw_skeleton_pieces,
};
use super::test_world::{ACTOR, SOURCE, TestWorld};
use crate::actors::framework::deferred::{float_word, marker_word};
use crate::actors::framework::local::KindBlock;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use bt_core::math::vec3::{ShortVec3, Vec3};

fn flying(position: Vec3, velocity: Vec3) -> ExploderPiece {
    ExploderPiece {
        position,
        velocity,
        active: true,
        can_bounce: true,
        ..ExploderPiece::default()
    }
}

fn world_with(pieces: Vec<ExploderPiece>) -> TestWorld {
    let mut world = TestWorld::new();
    world.pieces.0 = pieces;
    world.head.radius = 6;
    world.head.max_bounces = 4;
    world.head.sound_timer = 0.0;
    world
}

fn row() -> ImpactSound {
    ImpactSound {
        sound: 0x4A0,
        volume: 0x61A8,
        pitch_min: 0x100,
        pitch_max: 0x200,
        pitch_step: 0x10,
    }
}

// ---- the pieces' physics -------------------------------------------------------------------

#[test]
fn an_inactive_piece_is_skipped_and_the_active_ones_are_counted() {
    let mut off = flying(Vec3::ZERO, Vec3::ZERO);
    off.active = false;
    let mut world = world_with(vec![
        off,
        flying(Vec3::ZERO, Vec3::ZERO),
        flying(Vec3::ZERO, Vec3::ZERO),
    ]);
    world.parity = 9;
    assert_eq!(move_pieces(&mut world, ACTOR), 2);
    assert_eq!(world.head.sound_timer, 0.5);
}

#[test]
fn a_piece_beyond_3500_units_is_dropped() {
    let mut world = world_with(vec![flying(Vec3::new(3501.0, 0.0, 0.0), Vec3::ZERO)]);
    assert_eq!(move_pieces(&mut world, ACTOR), 0);
    assert!(!world.pieces.0[0].active);
    let mut world = world_with(vec![flying(Vec3::new(3500.0, 0.0, 0.0), Vec3::ZERO)]);
    assert_eq!(move_pieces(&mut world, ACTOR), 1);
}

#[test]
fn the_cast_runs_on_the_pieces_parity_frame_only() {
    let mut world = world_with(vec![
        flying(Vec3::ZERO, Vec3::ZERO),
        flying(Vec3::ZERO, Vec3::ZERO),
    ]);
    world.parity = 1;
    move_pieces(&mut world, ACTOR);
    let casts: Vec<_> = world
        .calls()
        .into_iter()
        .filter(|c| *c == "sphere_cast")
        .collect();
    assert_eq!(casts.len(), 1);
    let at = world
        .calls()
        .iter()
        .position(|c| *c == "sphere_cast")
        .unwrap();
    // piece 0 (even) ran no cast; the cast belongs to piece 1: dust of piece 0 comes first
    assert!(world.calls()[..at].contains(&"frame_parity"));
}

#[test]
fn a_piece_that_does_not_collide_is_not_cast() {
    let mut piece = flying(Vec3::ZERO, Vec3::ZERO);
    piece.no_collide = true;
    let mut world = world_with(vec![piece]);
    move_pieces(&mut world, ACTOR);
    assert!(!world.calls().contains(&"sphere_cast"));
}

#[test]
fn a_hit_bounces_a_ready_piece_with_a_third_of_the_speed() {
    let mut world = world_with(vec![flying(Vec3::ZERO, Vec3::new(0.0, -400.0, 0.0))]);
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    world.pieces.0[0].spin = [100, -100];
    assert_eq!(move_pieces(&mut world, ACTOR), 1);
    let piece = world.pieces.0[0];
    assert_eq!(piece.bounces, 1);
    assert!(
        (piece.velocity.y - 140.0).abs() < 0.01,
        "{:?}",
        piece.velocity
    );
    assert_eq!(piece.spin, [35, -35]);
    assert_eq!(piece.position.y, -200.0);
}

#[test]
fn a_hit_does_not_bounce_a_piece_that_is_not_ready_and_a_miss_makes_it_ready() {
    let mut piece = flying(Vec3::ZERO, Vec3::new(0.0, -400.0, 0.0));
    piece.can_bounce = false;
    let mut world = world_with(vec![piece]);
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    move_pieces(&mut world, ACTOR);
    assert_eq!(world.pieces.0[0].bounces, 0);
    assert!(!world.pieces.0[0].can_bounce);
    world.sphere.push_back(None);
    move_pieces(&mut world, ACTOR);
    assert!(world.pieces.0[0].can_bounce);
}

#[test]
fn a_piece_that_has_bounced_too_often_or_too_slowly_stops() {
    let mut piece = flying(Vec3::ZERO, Vec3::new(0.0, -400.0, 0.0));
    piece.bounces = 4;
    let mut world = world_with(vec![piece]);
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    assert_eq!(move_pieces(&mut world, ACTOR), 0);
    assert!(!world.pieces.0[0].active);
    // exactly the maximum is still allowed
    let mut piece = flying(Vec3::ZERO, Vec3::new(0.0, -400.0, 0.0));
    piece.bounces = 3;
    let mut world = world_with(vec![piece]);
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    assert_eq!(move_pieces(&mut world, ACTOR), 1);
    // 2 dt speed = 10 settles nothing, below 10 does
    let mut world = world_with(vec![flying(Vec3::ZERO, Vec3::new(0.0, -10.0, 0.0))]);
    world.delta = 0.5;
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    assert_eq!(move_pieces(&mut world, ACTOR), 1);
    let mut world = world_with(vec![flying(Vec3::ZERO, Vec3::new(0.0, -9.9, 0.0))]);
    world.sphere.push_back(Some(Vec3::new(0.0, 1.0, 0.0)));
    assert_eq!(move_pieces(&mut world, ACTOR), 0);
}

#[test]
fn spin_and_gravity_move_the_piece_before_the_cast() {
    let mut piece = flying(Vec3::ZERO, Vec3::ZERO);
    piece.spin = [10, 20];
    piece.gravity = -100;
    let mut world = world_with(vec![piece]);
    world.parity = 1;
    move_pieces(&mut world, ACTOR);
    let moved = world.pieces.0[0];
    assert_eq!((moved.rotation.x, moved.rotation.z), (5.0, 10.0));
    assert_eq!(moved.velocity.y, -50.0);
    assert_eq!(moved.position.y, -25.0);
}

#[test]
fn the_sound_gap_is_a_tenth_of_a_second_and_a_nan_plays() {
    let mut world = world_with(vec![]);
    world.table = vec![row()];
    world.head.impact_sound = 1;
    let piece = ExploderPiece {
        bounces: 2,
        ..ExploderPiece::default()
    };
    world.head.sound_timer = 0.099;
    impact_sound(&mut world, ACTOR, &piece, &Vec3::ZERO);
    assert!(world.log.is_empty());
    assert_eq!(world.head.sound_timer, 0.099);
    world.head.sound_timer = 0.1;
    impact_sound(&mut world, ACTOR, &piece, &Vec3::ZERO);
    assert_eq!(
        world.calls(),
        [
            "random_between",
            "set_default_sound",
            "set_default_pitch",
            "set_default_volume",
            "play_impact_sound"
        ]
    );
    assert_eq!(world.head.sound_timer, 0.0);
    world.log.clear();
    world.head.sound_timer = f32::NAN;
    impact_sound(&mut world, ACTOR, &piece, &Vec3::ZERO);
    assert_eq!(world.log.len(), 5);
}

#[test]
fn the_impact_sound_takes_its_pitch_and_volume_from_the_row_and_the_bounces() {
    let mut world = world_with(vec![]);
    world.table = vec![ImpactSound::default(), row()];
    world.head.impact_sound = 2;
    world.head.sound_timer = 1.0;
    world.randoms.push_back(1.5);
    let piece = ExploderPiece {
        bounces: 3,
        ..ExploderPiece::default()
    };
    world.actors_mut_for_test().territory.0 = 1;
    impact_sound(&mut world, ACTOR, &piece, &Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(world.log[0], "random_between(1, 2)");
    assert_eq!(world.log[1], "set_default_sound(1184)");
    // pitch 1.5 - (3 - 1) * 16/256
    assert_eq!(world.log[2], "set_default_pitch(1.375)");
    assert_eq!(
        world.log[3],
        format!("set_default_volume({})", 0x61A8 - 3 * 4000 + 4000)
    );
    assert_eq!(
        world.log[4],
        "play_impact_sound(1, Vec3 { x: 1.0, y: 2.0, z: 3.0 })"
    );
}

#[test]
fn a_muted_head_or_no_sound_plays_nothing_but_resets_the_timer() {
    let mut world = world_with(vec![]);
    world.table = vec![row()];
    world.head.sound_timer = 1.0;
    let piece = ExploderPiece::default();
    impact_sound(&mut world, ACTOR, &piece, &Vec3::ZERO);
    assert!(world.log.is_empty());
    assert_eq!(world.head.sound_timer, 0.0);
    world.head.impact_sound = 1;
    world.head.muted = true;
    world.head.sound_timer = 1.0;
    impact_sound(&mut world, ACTOR, &piece, &Vec3::ZERO);
    assert!(world.log.is_empty());
    assert_eq!(world.head.sound_timer, 0.0);
}

#[test]
fn the_one_sound_option_mutes_the_head_after_the_first_sound() {
    let mut world = world_with(vec![]);
    world.table = vec![row()];
    world.head.impact_sound = 1;
    world.head.sound_timer = 1.0;
    world.head.options = ExploderOptions(0x100);
    impact_sound(&mut world, ACTOR, &ExploderPiece::default(), &Vec3::ZERO);
    assert!(world.head.muted);
    let mut world = world_with(vec![]);
    world.table = vec![row()];
    world.head.impact_sound = 1;
    world.head.sound_timer = 1.0;
    world.head.options = ExploderOptions(0xFEFF);
    impact_sound(&mut world, ACTOR, &ExploderPiece::default(), &Vec3::ZERO);
    assert!(!world.head.muted);
}

#[test]
#[should_panic(expected = "exploder impact sound outside the table")]
fn a_sound_past_the_table_panics() {
    let mut world = world_with(vec![]);
    world.table = vec![row()];
    world.head.impact_sound = 2;
    world.head.sound_timer = 1.0;
    impact_sound(&mut world, ACTOR, &ExploderPiece::default(), &Vec3::ZERO);
}

#[test]
fn the_dust_needs_fewer_than_three_bounces_and_a_speed_of_300() {
    let fast = |bounces| ExploderPiece {
        bounces,
        velocity: Vec3::new(300.0, 0.0, 0.0),
        ..ExploderPiece::default()
    };
    let mut world = world_with(vec![]);
    world.head.dust_kind = DustKind(2);
    world.head.dust_scale = 1.5;
    impact_dust(&mut world, ACTOR, &fast(2), &Vec3::ZERO);
    assert_eq!(world.log.len(), 3);
    assert_eq!(world.log[0], "dust_emitter(24)");
    assert!(world.log[1].ends_with(", 1.5, 0)"));
    assert!(world.log[2].ends_with(", 1.5, 2)"));
    world.log.clear();
    impact_dust(&mut world, ACTOR, &fast(3), &Vec3::ZERO);
    let slow = ExploderPiece {
        velocity: Vec3::new(299.0, 0.0, 0.0),
        ..ExploderPiece::default()
    };
    impact_dust(&mut world, ACTOR, &slow, &Vec3::ZERO);
    assert!(world.log.is_empty());
}

#[test]
fn dust_kinds_outside_1_to_4_raise_nothing() {
    for kind in [0u8, 5, 255] {
        let mut world = world_with(vec![]);
        world.head.dust_kind = DustKind(kind);
        let piece = ExploderPiece {
            velocity: Vec3::new(500.0, 0.0, 0.0),
            ..ExploderPiece::default()
        };
        impact_dust(&mut world, ACTOR, &piece, &Vec3::ZERO);
        assert!(world.log.is_empty(), "{kind}");
    }
    for kind in [1u8, 4] {
        let mut world = world_with(vec![]);
        world.head.dust_kind = DustKind(kind);
        let piece = ExploderPiece {
            velocity: Vec3::new(500.0, 0.0, 0.0),
            ..ExploderPiece::default()
        };
        impact_dust(&mut world, ACTOR, &piece, &Vec3::ZERO);
        assert_eq!(world.log.len(), 3, "{kind}");
    }
}

#[test]
fn the_defaults_come_from_the_actors_scale() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().scale = 2.5;
    world.head.sections.count = 9;
    set_defaults(&mut world, ACTOR);
    assert_eq!(world.head.radius, 75);
    assert_eq!(world.head.speed_range, [0x320, 0x3E8]);
    assert_eq!(world.head.spin_range, [0xC8, 0x12C]);
    assert_eq!(world.head.gravity_range, [-0x41A, -0x3B6]);
    assert_eq!(world.head.max_bounces, 4);
    assert_eq!(world.head.dust_scale, 1.0);
    assert_eq!(world.head.impact_sound, 0);
    assert_eq!(world.head.sections.count, 2);
    assert_eq!(&world.head.sections.shown[..2], &[0, 1]);
}

#[test]
fn bone_3_moves_only_by_option_and_the_collision_option_sticks() {
    let mut piece = ExploderPiece {
        bone: 3,
        ..ExploderPiece::default()
    };
    activate_piece(&mut piece, ExploderOptions(0));
    assert!(!piece.active && !piece.no_collide);
    activate_piece(&mut piece, ExploderOptions(0x20));
    assert!(piece.active);
    let mut piece = ExploderPiece {
        bone: 4,
        ..ExploderPiece::default()
    };
    activate_piece(&mut piece, ExploderOptions(0x10));
    assert!(piece.active && piece.no_collide);
    activate_piece(&mut piece, ExploderOptions(0));
    assert!(piece.no_collide);
}

#[test]
fn the_throw_draws_speed_gravity_and_two_spins_for_each_active_piece() {
    let off = ExploderPiece {
        active: false,
        ..ExploderPiece::default()
    };
    let mut world = world_with(vec![
        flying(Vec3::ZERO, Vec3::new(3.0, 4.0, 0.0)),
        off,
        flying(Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0)),
    ]);
    world.head.speed_range = [10, 20];
    world.head.gravity_range = [-30, -20];
    world.head.spin_range = [1, 2];
    world
        .randoms
        .extend([15.0, -25.7, 1.9, -1.9, 12.0, -22.0, 1.0, 2.0]);
    throw_pieces(&mut world, ACTOR);
    assert_eq!(
        world.log,
        [
            "random_between(10, 20)",
            "random_between(-30, -20)",
            "random_between(1, 2)",
            "random_between(1, 2)",
            "random_between(10, 20)",
            "random_between(-30, -20)",
            "random_between(1, 2)",
            "random_between(1, 2)"
        ]
    );
    let first = world.pieces.0[0];
    assert!((first.velocity.x - 9.0).abs() < 1e-4 && (first.velocity.y - 12.0).abs() < 1e-4);
    assert_eq!((first.gravity, first.spin), (-25, [1, -1]));
    assert_eq!(world.pieces.0[2].velocity.z, 12.0);
    assert_eq!(world.pieces.0[1].gravity, 0);
}

#[test]
fn each_option_acts_on_its_own() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().position = Vec3::new(4.0, 5.0, 6.0);
    apply_options(&mut world, ACTOR, Some(SOURCE), ExploderOptions(0));
    assert!(world.log.is_empty());
    apply_options(&mut world, ACTOR, Some(SOURCE), ExploderOptions(2));
    assert_eq!(
        world.log,
        ["start_shake_at(30, 0.9, Vec3 { x: 4.0, y: 5.0, z: 6.0 })"]
    );
    world.log.clear();
    apply_options(&mut world, ACTOR, Some(SOURCE), ExploderOptions(1));
    assert_eq!(world.log, ["start_rumble(0, 3, 0.25)"]);
    world.log.clear();
    apply_options(&mut world, ACTOR, Some(SOURCE), ExploderOptions(8));
    assert_eq!(world.log, ["remove_actor(1)"]);
    world.log.clear();
    apply_options(&mut world, ACTOR, None, ExploderOptions(8));
    assert!(world.log.is_empty());
    world.actors_mut_for_test().lifecycle.set_visible(true);
    apply_options(&mut world, ACTOR, None, ExploderOptions(0x40));
    assert!(!world.actors_mut_for_test().lifecycle.visible());
    world.actors_mut_for_test().lifecycle.set_visible(true);
    apply_options(&mut world, ACTOR, None, ExploderOptions(0x3F));
    assert!(world.actors_mut_for_test().lifecycle.visible());
}

#[test]
fn a_flagged_model_sets_bit_24_and_clears_bit_21() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().territory.0 = 1 << 21;
    mark_model_options(&mut world, ACTOR, 5);
    assert_eq!(world.actors_mut_for_test().territory.0, 1 << 21);
    world.model_flag = true;
    mark_model_options(&mut world, ACTOR, 5);
    assert_eq!(world.actors_mut_for_test().territory.0, 1 << 24);
}

#[test]
fn the_pose_matrices_use_the_scale_and_the_sections_one_to_count() {
    let mut piece = flying(Vec3::new(2.0, 0.0, 0.0), Vec3::ZERO);
    piece.bone = 12;
    let mut world = world_with(vec![piece]);
    world.actors_mut_for_test().scale = 2.0;
    world.head.sections.count = 2;
    world.head.sections.shown[0] = 5;
    world.head.sections.shown[1] = 6;
    with_instance(&mut world);
    pose_exploder(&mut world, ACTOR, 33);
    assert_eq!(
        world.log,
        [
            "skeleton_of_model(33)",
            "pre_draw()",
            "set_instance_skeleton()",
            "instance_bones()",
            "set_bone_matrix(12)",
            "use_bone_list()",
            "set_section(1, 5)",
            "set_section(2, 6)"
        ]
    );
}

// ---- the pieces' creation --------------------------------------------------------------------

fn with_instance(world: &mut TestWorld) {
    world.framework.markers.get_mut(MarkerId(0)).bone_matrices =
        crate::actors::framework::components::BoneMatricesId::from_raw(3);
}

#[test]
fn pieces_from_the_skeleton_start_at_the_rest_point_and_fly_from_the_centre() {
    let mut world = world_with(vec![]);
    with_instance(&mut world);
    world.actors_mut_for_test().rotation = Vec3::new(1.0, 2.0, 3.0);
    pieces_from_skeleton(&mut world, ACTOR, &Vec3::ZERO, ExploderOptions(0x10));
    assert_eq!(world.pieces.0.len(), 2);
    let piece = world.pieces.0[1];
    assert_eq!(piece.bone, 11);
    assert_eq!(piece.rest, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(piece.rotation, Vec3::new(0.0, 2.0, 0.0));
    assert!(piece.no_collide && piece.active);
    assert!((bt_core::math::vec3::length(&piece.velocity) - 1000.0).abs() < 0.5);
    assert_eq!(world.head.sound_timer, 1e10);
    assert_eq!(world.actors_mut_for_test().rotation, Vec3::ZERO);
}

#[test]
#[should_panic(expected = "exploder: the source has no animation")]
fn a_pose_start_without_an_animation_panics() {
    let mut world = world_with(vec![]);
    with_instance(&mut world);
    pieces_from_pose(&mut world, ACTOR, SOURCE, &Vec3::ZERO, ExploderOptions(0));
}

#[test]
#[should_panic(expected = "exploder: the actor has no model instance")]
fn a_pose_without_a_model_instance_panics() {
    let mut world = world_with(vec![flying(Vec3::ZERO, Vec3::ZERO)]);
    pose_exploder(&mut world, ACTOR, 1);
}

// ---- the hooks ----------------------------------------------------------------------------------

#[test]
fn the_exploder_goes_to_state_2_when_no_piece_is_left() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().territory.set_kind_state(1);
    exploder_update(&mut world, ACTOR);
    assert_eq!(
        world.calls(),
        [
            "frame_delta",
            "frame_parity",
            "start_state",
            "fade_out",
            "set_draw_layer"
        ]
    );
    assert_eq!(world.log[2], "start_state(2)");
    assert_eq!(world.log[4], "set_draw_layer(2)");
    let mut world = world_with(vec![flying(Vec3::ZERO, Vec3::ZERO)]);
    world.actors_mut_for_test().territory.set_kind_state(1);
    exploder_update(&mut world, ACTOR);
    assert!(!world.calls().contains(&"fade_out"));
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().territory.set_kind_state(2);
    exploder_update(&mut world, ACTOR);
    assert!(world.log.is_empty());
}

#[test]
fn the_exploder_answers_three_messages() {
    let mut world = world_with(vec![]);
    world.head.models = [3, 4];
    assert_eq!(
        exploder_on_message(&mut world, ACTOR, Message::DRAW_NOW, 0),
        1
    );
    assert_eq!(world.log, ["draw_with_message_list()"]);
    world.log.clear();
    assert_eq!(
        exploder_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(world.log, ["set_models(3, 4)"]);
    world.log.clear();
    assert_eq!(exploder_on_message(&mut world, ACTOR, Message(0x40), 0), 0);
    assert!(world.log.is_empty());
}

#[test]
fn the_merged_removal_frees_the_instance_once() {
    let mut world = world_with(vec![]);
    release_model_instance(&mut world, ACTOR);
    assert!(world.log.is_empty());
    with_instance(&mut world);
    release_model_instance(&mut world, ACTOR);
    assert_eq!(world.log, ["free_model_instance(3)"]);
    assert!(
        world
            .framework
            .markers
            .get(MarkerId(0))
            .bone_matrices
            .is_none()
    );
    release_model_instance(&mut world, ACTOR);
    assert_eq!(world.log.len(), 1);
}

// ---- the tuning entry points ------------------------------------------------------------------

#[test]
fn a_section_index_runs_from_0_to_59() {
    let mut world = world_with(vec![]);
    set_exploder_section(&mut world, ACTOR, 59, 0x1FF);
    assert_eq!(world.head.sections.shown[58], 0xFF);
    assert_eq!(world.head.sections.count, 59);
    set_exploder_section(&mut world, ACTOR, 3, 1);
    assert_eq!(world.head.sections.count, 59);
    set_exploder_section(&mut world, ACTOR, 0, 7);
    assert_eq!(world.head.sections.count, 7);
}

#[test]
#[should_panic(expected = "exploder section outside the list")]
fn a_section_index_of_60_panics() {
    let mut world = world_with(vec![]);
    set_exploder_section(&mut world, ACTOR, 60, 1);
}

#[test]
#[should_panic(expected = "exploder section outside the list")]
fn a_negative_section_index_panics() {
    let mut world = world_with(vec![]);
    set_exploder_section(&mut world, ACTOR, -1, 1);
}

#[test]
fn the_bone_lists_select_by_bone() {
    let mut pieces = vec![flying(Vec3::ZERO, Vec3::ZERO); 3];
    pieces[0].bone = 1;
    pieces[1].bone = 2;
    pieces[2].bone = 3;
    let mut world = world_with(pieces.clone());
    keep_exploder_bones(&mut world, ACTOR, &[2, 3, 3]);
    assert_eq!(
        world.pieces.0.iter().map(|p| p.active).collect::<Vec<_>>(),
        [false, true, true]
    );
    keep_exploder_bones(&mut world, ACTOR, &[]);
    assert!(world.pieces.0.iter().all(|p| !p.active));
    let mut world = world_with(pieces);
    drop_exploder_bones(&mut world, ACTOR, &[2, 2]);
    assert_eq!(
        world.pieces.0.iter().map(|p| p.active).collect::<Vec<_>>(),
        [true, false, true]
    );
    drop_exploder_bones(&mut world, ACTOR, &[]);
    assert_eq!(world.pieces.0.iter().filter(|p| p.active).count(), 2);
}

#[test]
fn the_setters_convert_as_the_original_does() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().scale = 0.5;
    set_exploder_speed(&mut world, ACTOR, 10.9, -20.9);
    set_exploder_gravity(&mut world, ACTOR, 1.5, 2.5);
    set_exploder_spin(&mut world, ACTOR, -3.5, 4.5);
    assert_eq!(world.head.speed_range, [10, -20]);
    assert_eq!(world.head.gravity_range, [1, 2]);
    assert_eq!(world.head.spin_range, [-3, 4]);
    set_exploder_radius(&mut world, ACTOR, 101);
    assert_eq!(world.head.radius, 50);
    set_exploder_impact_sound(&mut world, ACTOR, 0x1_05);
    assert_eq!(world.head.impact_sound, 5);
    set_exploder_max_bounces(&mut world, ACTOR, 0x1_0003);
    assert_eq!(world.head.max_bounces, 3);
    set_exploder_dust(&mut world, ACTOR, DustKind(3), 2.0);
    assert_eq!(
        (world.head.dust_kind, world.head.dust_scale),
        (DustKind(3), 2.0)
    );
    world.head.models = [1, 2];
    set_exploder_model(&mut world, ACTOR, 0x1_0007);
    assert_eq!(world.log, ["set_models(7, 2)"]);
}

// ---- the starts -----------------------------------------------------------------------------------

fn queued(world: &TestWorld) -> (usize, Vec<u32>) {
    let call = &world.deferred.calls.as_ref().expect("the queue")[0];
    (
        call.count as usize,
        call.words[..call.count as usize].to_vec(),
    )
}

#[test]
fn a_start_queues_the_markers_the_position_and_the_options() {
    let mut world = world_with(vec![]);
    explode(&mut world, SOURCE, None, ExploderOptions(4));
    assert_eq!(world.log, ["model_centre()", "make_uncollidable(1)"]);
    let (count, words) = queued(&world);
    assert_eq!(count, 5);
    assert_eq!(
        words,
        [
            marker_word(MarkerId(1)),
            float_word(1.0),
            float_word(2.0),
            float_word(3.0),
            4
        ]
    );
    let mut world = world_with(vec![]);
    explode(
        &mut world,
        SOURCE,
        Some(&Vec3::new(5.0, 6.0, 7.0)),
        ExploderOptions(0),
    );
    assert_eq!(world.log.len(), 0);
    assert_eq!(queued(&world).1[1], float_word(5.0));
}

#[test]
fn a_start_at_halfwords_converts_them() {
    let mut world = world_with(vec![]);
    explode_at(
        &mut world,
        SOURCE,
        &ShortVec3::new(-5, 6, 7),
        ExploderOptions(0),
    );
    assert_eq!(
        queued(&world).1[1..4],
        [float_word(-5.0), float_word(6.0), float_word(7.0)]
    );
}

#[test]
fn a_model_start_packs_the_halfwords() {
    let mut world = world_with(vec![]);
    explode_model(
        &mut world,
        Some(SOURCE),
        0x1234,
        &Vec3::new(-2.9, 40000.0 - 40000.0 + 7.9, 70000.0),
        1.5,
        2.5,
        ExploderOptions(4),
    );
    assert_eq!(world.log, ["make_uncollidable(1)"]);
    let (count, words) = queued(&world);
    assert_eq!(count, 6);
    assert_eq!(words[0], marker_word(MarkerId(1)));
    assert_eq!(words[1], 0x1234_FFFE);
    assert_eq!(words[2], (7 << 16) | (70000 & 0xFFFF));
    assert_eq!(words[3..], [float_word(1.5), float_word(2.5), 4]);
    let mut world = world_with(vec![]);
    explode_model(
        &mut world,
        None,
        1,
        &Vec3::ZERO,
        0.0,
        1.0,
        ExploderOptions(4),
    );
    assert!(world.log.is_empty());
    assert_eq!(queued(&world).1[0], 0);
}

#[test]
fn the_deferred_start_builds_the_explosion_in_the_originals_order() {
    let mut world = world_with(vec![]);
    world.framework.markers.get_mut(MarkerId(1)).model = 40;
    world.framework.markers.get_mut(MarkerId(1)).animation = 41;
    world.actors_mut_for_test_at(SOURCE).rotation = Vec3::new(1.0, 2.0, 3.0);
    world.actors_mut_for_test_at(SOURCE).scale = 3.0;
    world
        .actors_mut_for_test_at(SOURCE)
        .lifecycle
        .set_visible(true);
    world
        .actors_mut_for_test()
        .behaviour
        .set_lit_alternative(true);
    explode_later(
        &mut world,
        &[
            marker_word(MarkerId(1)),
            float_word(5.0),
            float_word(0.0),
            float_word(0.0),
            0x1_0042,
        ],
    );
    assert_eq!(
        world.calls(),
        [
            "actor_of_marker",
            "spawn_at_source",
            "new_model_instance",
            "copy_lighting_options",
            "actor_model",
            "model_has_flag",
            "set_models",
            "animation_of",
            "actor_model",
            "skeleton_of_model",
            "resize_exploder_pieces",
            "set_reply_marker",
            "send_message",
            "random_between",
            "random_between",
            "random_between",
            "random_between",
            "random_between",
            "random_between",
            "random_between",
            "random_between",
            "start_shake_at",
        ]
    );
    assert_eq!(world.log[1], "spawn_at_source(0x1ff, 1)");
    assert_eq!(world.log[12], "send_message(1, 0x90, 40)");
    assert_eq!(world.head.models, [40, 41]);
    assert_eq!(world.head.options, ExploderOptions(0x42));
    assert_eq!(world.actors_mut_for_test().scale, 3.0);
    assert_eq!(world.actors_mut_for_test().rotation, Vec3::ZERO);
    assert!(!world.actors_mut_for_test_at(SOURCE).lifecycle.visible());
    assert!(!world.actors_mut_for_test().behaviour.lit_alternative());
    assert_eq!(
        ExploderLocal::read(world.actors_mut_for_test()).centre,
        Vec3::new(5.0, 0.0, 0.0)
    );
}

#[test]
fn the_deferred_start_uses_the_pose_when_the_source_animates() {
    let mut world = world_with(vec![]);
    world.animation = Some(2);
    with_instance(&mut world);
    explode_later(&mut world, &[marker_word(MarkerId(1)), 0, 0, 0, 0]);
    assert!(world.calls().contains(&"copy_pose_to_instance"));
}

#[test]
#[should_panic(expected = "exploder: the spawn failed")]
fn a_failed_spawn_panics() {
    let mut world = world_with(vec![]);
    world.spawn_ok = false;
    explode_later(&mut world, &[marker_word(MarkerId(1)), 0, 0, 0, 0]);
}

#[test]
fn the_model_start_asks_the_source_for_its_centre() {
    let mut world = world_with(vec![]);
    world.message_answer = 1;
    let words = [
        marker_word(MarkerId(1)),
        (0x55u32 << 16) | 3,
        0,
        float_word(90.9),
        float_word(2.0),
        0x80,
    ];
    explode_model_later(&mut world, &words);
    assert_eq!(
        world.log[0],
        "spawn_at_point(0x1ff, Vec3 { x: 3.0, y: 0.0, z: 0.0 }, 90)"
    );
    assert_eq!(world.log[1], "actor_of_marker(1)");
    assert_eq!(world.log[2], "set_reply_marker(0)");
    assert_eq!(world.log[3], "send_message(1, 0x8d, 85)");
    assert_eq!(world.log[4], "reply_vector()");
    assert_eq!(world.head.models, [0x55, 0]);
    assert_eq!(world.actors_mut_for_test().scale, 2.0);
    assert_eq!(
        ExploderLocal::read(world.actors_mut_for_test()).centre,
        world.reply
    );
    // option 0x80 without an animation: the skeleton's pieces
    assert!(!world.calls().contains(&"copy_pose_to_instance"));
}

#[test]
fn a_model_start_without_a_source_keeps_the_spawn_position_and_sends_nothing() {
    let mut world = world_with(vec![]);
    world.actors_mut_for_test().position = Vec3::new(8.0, 9.0, 10.0);
    explode_model_later(&mut world, &[0, 1 << 16, 0, 0, float_word(1.0), 0]);
    assert!(!world.calls().contains(&"send_message"));
    assert!(!world.calls().contains(&"actor_of_marker"));
    assert_eq!(
        ExploderLocal::read(world.actors_mut_for_test()).centre,
        Vec3::new(8.0, 9.0, 10.0)
    );
}

#[test]
fn the_pose_option_needs_the_animation_too() {
    let mut world = world_with(vec![]);
    world.animation = Some(1);
    with_instance(&mut world);
    explode_model_later(&mut world, &[marker_word(MarkerId(1)), 0, 0, 0, 0, 0]);
    assert!(!world.calls().contains(&"copy_pose_to_instance"));
    let mut world = world_with(vec![]);
    world.animation = Some(1);
    with_instance(&mut world);
    explode_model_later(&mut world, &[marker_word(MarkerId(1)), 0, 0, 0, 0, 0x80]);
    assert!(world.calls().contains(&"copy_pose_to_instance"));
}

// ---- the skeleton explosion ------------------------------------------------------------------------

fn flier(velocity: Vec3) -> SkeletonPiece {
    SkeletonPiece {
        velocity,
        state: PieceState::IN_FLIGHT,
        spin: Vec3::new(1.0, 2.0, 3.0),
        ..SkeletonPiece::default()
    }
}

fn skeleton_world(pieces: Vec<SkeletonPiece>) -> TestWorld {
    let mut world = TestWorld::new();
    world
        .actors_mut_for_test()
        .ids
        .set_piece_count(pieces.len());
    world.skeleton_pieces.0 = pieces;
    world.actors_mut_for_test().local = KindBlock::raw(&[0; 32]);
    let local = SkeletonLocal {
        gravity: -100.0,
        ..SkeletonLocal::default()
    };
    local.write(world.actors_mut_for_test());
    world
}

#[test]
fn the_first_update_clears_the_timer_and_the_cooldown() {
    let mut world = skeleton_world(vec![]);
    world.actors_mut_for_test().timer = 3.0;
    world.explosion.cooldown = 1.0;
    skeleton_first_update(&mut world, ACTOR);
    assert_eq!(world.actors_mut_for_test().timer, 0.0);
    assert_eq!(world.explosion.cooldown, 0.0);
}

#[test]
fn the_bounce_sound_waits_out_its_cooldown() {
    let mut world = skeleton_world(vec![]);
    world.explosion.sound_set = 3;
    world.explosion.cooldown = 0.5;
    bounce_sound(&mut world, ACTOR, &Vec3::ZERO);
    assert_eq!(world.log, ["frame_delta(0.5)"]);
    assert_eq!(world.explosion.cooldown, 0.0);
    world.log.clear();
    bounce_sound(&mut world, ACTOR, &Vec3::ZERO);
    assert_eq!(
        world.log,
        ["play_bounce_sound(3, Vec3 { x: 0.0, y: 0.0, z: 0.0 })"]
    );
    assert_eq!(world.explosion.cooldown, 0.25);
}

#[test]
fn only_the_sets_1_to_7_make_a_sound_but_all_start_the_cooldown() {
    for set in [0u8, 8, 255] {
        let mut world = skeleton_world(vec![]);
        world.explosion.sound_set = set;
        bounce_sound(&mut world, ACTOR, &Vec3::ZERO);
        assert!(world.log.is_empty(), "{set}");
        assert_eq!(world.explosion.cooldown, 0.25);
    }
    for set in [1u8, 7] {
        let mut world = skeleton_world(vec![]);
        world.explosion.sound_set = set;
        bounce_sound(&mut world, ACTOR, &Vec3::ZERO);
        assert_eq!(world.log.len(), 1, "{set}");
    }
}

#[test]
fn the_age_grows_to_five_seconds_and_then_the_explosion_fades() {
    let mut world = skeleton_world(vec![flier(Vec3::ZERO)]);
    world.actors_mut_for_test().timer = 4.9;
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.actors_mut_for_test().timer, 5.4);
    assert!(!world.calls().contains(&"fade_out"));
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.actors_mut_for_test().timer, 5.4);
    assert!(world.calls().contains(&"fade_out"));
}

#[test]
fn a_fall_of_2000_lands_the_piece() {
    let mut piece = flier(Vec3::new(0.0, -2000.0, 0.0));
    piece.position = Vec3::new(0.0, -1000.0, 0.0);
    let mut world = skeleton_world(vec![piece]);
    world.delta = 0.5;
    skeleton_update(&mut world, ACTOR);
    // the ray ends 1000 + 2 * 1000 below = 3000 below
    assert_eq!(world.skeleton_pieces.0[0].state, PieceState::LANDED);
    assert!(!world.calls().contains(&"fade_out"));
    assert!(!world.calls().contains(&"ray_cast"));
}

#[test]
fn a_fall_of_exactly_2000_does_not_land_the_piece() {
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -2000.0, 0.0))]);
    world.delta = 1.0;
    skeleton_update(&mut world, ACTOR);
    // the ray ends 4000 below the actor: landed; with delta 0.5 it ends 2000 below
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -2000.0, 0.0))]);
    world.delta = 0.5;
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.skeleton_pieces.0[0].state, PieceState::IN_FLIGHT);
}

#[test]
fn a_ray_hit_shortens_the_step_reflects_and_plays_the_sound() {
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -400.0, 0.0))]);
    world.explosion.sound_set = 2;
    world.rays.push_back(Some(RayHit {
        point: Vec3::new(0.0, -100.0, 0.0),
        normal: Vec3::new(0.0, 1.0, 0.0),
    }));
    world.delta = 0.5;
    skeleton_update(&mut world, ACTOR);
    let piece = world.skeleton_pieces.0[0];
    // step 0.5 * 400 = 200 down, reach 400, hit distance 100: the step is 200 * (0.25 * 0.9)
    assert!(
        (piece.position.y + 45.0).abs() < 1e-3,
        "{:?}",
        piece.position
    );
    assert!((piece.velocity.y - 140.0).abs() < 1e-3);
    assert_eq!(piece.spin, Vec3::new(0.35, 0.7, 1.05));
    assert_eq!(piece.state, PieceState::IN_FLIGHT);
    assert!(world.calls().contains(&"play_bounce_sound"));
    assert!(world.log.iter().any(|entry| entry.contains("y: -100.0")));
}

#[test]
fn a_hit_at_less_than_250_lands_the_piece_and_a_hit_beyond_the_reach_keeps_the_step() {
    let hit = Some(RayHit {
        point: Vec3::new(0.0, -999.0, 0.0),
        normal: Vec3::new(0.0, 1.0, 0.0),
    });
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -249.0, 0.0))]);
    world.rays.push_back(hit);
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.skeleton_pieces.0[0].state, PieceState::LANDED);
    assert!((world.skeleton_pieces.0[0].position.y + 124.5).abs() < 1e-3);
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -250.0, 0.0))]);
    world.rays.push_back(hit);
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.skeleton_pieces.0[0].state, PieceState::IN_FLIGHT);
}

#[test]
fn a_miss_drags_the_piece_and_takes_its_gravity_from_a_second_frame_time() {
    let mut world = skeleton_world(vec![flier(Vec3::new(100.0, 0.0, -100.0))]);
    world.deltas = [0.5, 0.25].into();
    skeleton_update(&mut world, ACTOR);
    let piece = world.skeleton_pieces.0[0];
    assert_eq!(piece.velocity, Vec3::new(95.0, -25.0, -95.0));
    assert_eq!(piece.rotation, Vec3::new(1.0, 2.0, 3.0));
    assert!((piece.spin.x - 0.99).abs() < 1e-6);
    assert_eq!(piece.position.x, 50.0);
}

#[test]
fn landed_pieces_stay_and_a_flying_one_keeps_the_explosion_alive() {
    let mut landed = flier(Vec3::ZERO);
    landed.state = PieceState::LANDED;
    let mut world = skeleton_world(vec![landed, flier(Vec3::ZERO)]);
    skeleton_update(&mut world, ACTOR);
    assert!(!world.calls().contains(&"fade_out"));
    let mut world = skeleton_world(vec![landed]);
    skeleton_update(&mut world, ACTOR);
    assert!(world.calls().contains(&"fade_out"));
}

#[test]
fn a_new_explosion_inherits_the_sources_look() {
    let mut world = skeleton_world(vec![]);
    world.actors_mut_for_test_at(SOURCE).rotation = Vec3::new(1.0, 2.0, 3.0);
    world.actors_mut_for_test_at(SOURCE).scale = 4.0;
    world.actors_mut_for_test_at(SOURCE).behaviour.0 = 0xFFFF_FFF7;
    world.actors_mut_for_test_at(SOURCE).presentation.0 = 0x0000_3E00 | 0xFFFF_C1FF;
    world.actors_mut_for_test().behaviour.0 = 0x0000_0000;
    world.actors_mut_for_test().presentation.0 = 0x0000_0000;
    inherit_from_source(&mut world, ACTOR, SOURCE, [9, 8]);
    assert_eq!(
        world.actors_mut_for_test().rotation,
        Vec3::new(1.0, 2.0, 3.0)
    );
    assert_eq!(world.actors_mut_for_test().scale, 4.0);
    assert_eq!(world.actors_mut_for_test().behaviour.0, 0x7);
    assert_eq!(world.actors_mut_for_test().presentation.0, 0x3E00);
    assert_eq!(world.log, ["set_models(9, 8)"]);
}

#[test]
fn the_default_ranges_leave_the_other_bytes_alone() {
    let mut world = skeleton_world(vec![]);
    world.actors_mut_for_test().local_raw_mut()[4..16].fill(0xAB);
    let mut local = SkeletonLocal::read(world.actors_mut_for_test());
    local.set_default_ranges();
    local.write(world.actors_mut_for_test());
    let local = SkeletonLocal::read(world.actors_mut_for_test());
    assert_eq!(
        (
            local.spin_min,
            local.spin_max,
            local.speed_min,
            local.speed_max,
            local.gravity
        ),
        (15.0, 15.0, 800.0, 1000.0, -2000.0)
    );
    assert_eq!(local.unknown_1c, [0xAB; 12]);
    set_skeleton_speed(&mut world, ACTOR, 1.0, 2.0);
    set_skeleton_spin(&mut world, ACTOR, 3.0, 4.0);
    let local = SkeletonLocal::read(world.actors_mut_for_test());
    assert_eq!(
        (
            local.speed_min,
            local.speed_max,
            local.spin_min,
            local.spin_max
        ),
        (1.0, 2.0, 3.0, 4.0)
    );
    assert_eq!(
        &world.actors_mut_for_test().local_raw()[16..20],
        &1.0f32.to_be_bytes()
    );
    assert_eq!(
        &world.actors_mut_for_test().local_raw()[24..28],
        &3.0f32.to_be_bytes()
    );
}

#[test]
fn a_thrown_piece_flies_up_and_sideways_with_two_draws_in_order() {
    let mut world = skeleton_world(vec![]);
    world.randoms.extend([10.0, 30.0]);
    let velocity = throw_piece(&mut world, 90.0);
    assert_eq!(
        world.log,
        ["random_between(-20, 20)", "random_between(-65, 65)"]
    );
    // pitch 140, yaw 120
    assert!((bt_core::math::vec3::length(&velocity) - 1000.0).abs() < 1.0);
    assert!(velocity.y > 600.0 && velocity.y < 700.0);
}

#[test]
fn the_pieces_get_one_speed_factor_and_three_spins_each() {
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, 100.0, 0.0)); 2]);
    let mut local = SkeletonLocal::read(world.actors_mut_for_test());
    local.speed_min = 500.0;
    local.speed_max = 600.0;
    local.spin_min = -3.0;
    local.spin_max = 4.0;
    local.write(world.actors_mut_for_test());
    world
        .randoms
        .extend([550.0, 1.0, 2.0, 3.0, 600.0, 4.0, 5.0, 6.0]);
    throw_skeleton_pieces(&mut world, ACTOR);
    assert_eq!(world.log[0], "random_between(500, 600)");
    assert_eq!(world.log[1], "random_between(-3, 4)");
    assert_eq!(world.log.len(), 8);
    assert!((world.skeleton_pieces.0[0].velocity.y - 55.0).abs() < 1e-3);
    assert_eq!(world.skeleton_pieces.0[1].spin, Vec3::new(4.0, 5.0, 6.0));
}

#[test]
fn pieces_from_the_rest_pose_clear_the_actors_rotation() {
    let mut world = skeleton_world(vec![]);
    world.actors_mut_for_test().rotation = Vec3::new(1.0, 2.0, 3.0);
    skeleton_pieces_from_rest(&mut world, ACTOR, &Vec3::ZERO);
    assert_eq!(world.skeleton_pieces.0.len(), 2);
    assert_eq!(world.actors_mut_for_test().ids.piece_count(), 2);
    let piece = world.skeleton_pieces.0[1];
    assert_eq!(piece.pivot, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(piece.rotation, Vec3::new(0.0, 2.0, 0.0));
    assert_eq!(piece.state, PieceState::IN_FLIGHT);
    assert_eq!(world.actors_mut_for_test().rotation, Vec3::ZERO);
}

#[test]
fn the_skeleton_start_tells_the_marker_only_when_its_flag_is_set() {
    let words = [marker_word(MarkerId(1)), 0, 0, 0, 40, 41];
    let mut world = skeleton_world(vec![]);
    explode_skeleton_later(&mut world, &words);
    assert!(!world.calls().contains(&"send_message_to_marker"));
    assert_eq!(world.explosion.sections.count, 0);
    let mut world = skeleton_world(vec![]);
    world.framework.markers.get_mut(MarkerId(1)).flags = 0x20 | 1;
    explode_skeleton_later(&mut world, &words);
    let at = world
        .calls()
        .iter()
        .position(|c| *c == "send_message_to_marker")
        .unwrap();
    assert_eq!(world.log[at], "send_message_to_marker(1, 0xf, 0)");
    assert_eq!(world.log[at - 1], "set_reply_marker(0)");
    // two pieces draw two numbers each before the message and four each after it
    let draws = |range: std::ops::Range<usize>| {
        world.calls()[range]
            .iter()
            .filter(|c| **c == "random_between")
            .count()
    };
    assert_eq!(draws(0..at), 4);
    assert_eq!(draws(at..world.log.len()), 8);
    assert_eq!(world.log[0], "actor_of_marker(1)");
    assert_eq!(world.log[1], "spawn_at_source(0x304, 1)");
    assert_eq!(world.log[2], "actor_of_marker(1)");
    assert_eq!(world.log[3], "set_models(40, 41)");
}

#[test]
fn the_skeleton_start_resets_the_state_it_made() {
    let mut world = skeleton_world(vec![]);
    world.explosion.sections.count = 4;
    world.explosion.sound_set = 4;
    world.explosion.light_group = 4;
    explode_skeleton_later(&mut world, &[marker_word(MarkerId(1)), 0, 0, 0, 0, 0]);
    assert_eq!(
        (
            world.explosion.sections.count,
            world.explosion.sound_set,
            world.explosion.light_group
        ),
        (0, 0, 0)
    );
    let local = SkeletonLocal::read(world.actors_mut_for_test());
    assert_eq!((local.speed_min, local.gravity), (800.0, -2000.0));
}

#[test]
fn the_skeleton_answers_only_the_pre_draw_message() {
    let mut world = skeleton_world(vec![]);
    with_instance(&mut world);
    assert_eq!(
        skeleton_on_message(&mut world, ACTOR, Message::PRE_DRAW, 0),
        1
    );
    assert!(world.calls().contains(&"pre_draw"));
    world.log.clear();
    assert_eq!(
        skeleton_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        0
    );
    assert!(world.log.is_empty());
}

#[test]
fn the_skeleton_pose_sets_the_sections_and_the_light_group_by_alpha() {
    let mut world = skeleton_world(vec![flier(Vec3::ZERO), flier(Vec3::ZERO)]);
    with_instance(&mut world);
    world.explosion.sections.count = 3;
    pose_skeleton(&mut world, ACTOR);
    assert!(!world.calls().contains(&"set_light_group"));
    assert!(world.log.contains(&"set_bone_matrix(11)".to_string()));
    assert!(world.log.contains(&"set_section_list(3, 59)".to_string()));
    world.explosion.light_group = 2;
    world.actors_mut_for_test().alpha = 99;
    world.log.clear();
    pose_skeleton(&mut world, ACTOR);
    assert_eq!(world.log.last().unwrap(), "set_light_group(2, 99)");
}

#[test]
fn the_skeleton_sections_run_from_0_to_59() {
    let mut world = skeleton_world(vec![]);
    set_skeleton_section(&mut world, ACTOR, 59, -4);
    assert_eq!(world.explosion.sections.values[58], -4);
    assert_eq!(world.explosion.sections.count, 59);
    set_skeleton_section(&mut world, ACTOR, 0, 2);
    assert_eq!(world.explosion.sections.count, 2);
    set_skeleton_sound_set(&mut world, ACTOR, 0x103);
    set_skeleton_light_group(&mut world, ACTOR, 0x207);
    assert_eq!(
        (world.explosion.sound_set, world.explosion.light_group),
        (3, 7)
    );
}

#[test]
#[should_panic(expected = "skeleton explosion section outside the list")]
fn a_skeleton_section_index_of_60_panics() {
    let mut world = skeleton_world(vec![]);
    set_skeleton_section(&mut world, ACTOR, 60, 1);
}

#[test]
#[should_panic(expected = "skeleton explosion section outside the list")]
fn a_negative_skeleton_section_index_panics() {
    let mut world = skeleton_world(vec![]);
    set_skeleton_section(&mut world, ACTOR, -1, 1);
}

#[test]
fn the_skeleton_starts_queue_six_words() {
    let mut world = skeleton_world(vec![]);
    world.framework.markers.get_mut(MarkerId(0)).model = 70;
    world.framework.markers.get_mut(MarkerId(0)).animation = 71;
    explode_skeleton(&mut world, ACTOR, &Vec3::new(1.9, -2.9, 3.0), [5, 6]);
    assert_eq!(
        queued(&world),
        (
            6,
            vec![marker_word(MarkerId(0)), 1, (-2i32) as u32, 3, 5, 6]
        )
    );
    let mut world = skeleton_world(vec![]);
    world.framework.markers.get_mut(MarkerId(0)).model = 70;
    world.framework.markers.get_mut(MarkerId(0)).animation = 71;
    explode_skeleton_at(&mut world, ACTOR, &Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(queued(&world).1[1..], [4, 5, 6, 70, 71]);
    let mut world = skeleton_world(vec![]);
    world.framework.markers.get_mut(MarkerId(0)).model = 70;
    world.framework.markers.get_mut(MarkerId(0)).animation = 71;
    explode_skeleton_at_short(&mut world, ACTOR, &ShortVec3::new(-4, 5, 6));
    assert_eq!(queued(&world).1[1..], [(-4i32) as u32, 5, 6, 70, 71]);
}

// ---- the edges the oracle cannot draw --------------------------------------------------------------

#[test]
fn a_negative_bone_count_makes_no_pieces() {
    let mut world = world_with(vec![]);
    world.bones = Some(-1);
    with_instance(&mut world);
    world.animation = Some(1);
    pieces_from_skeleton(&mut world, ACTOR, &Vec3::ZERO, ExploderOptions(0));
    assert_eq!(world.pieces.0.len(), 0);
    pieces_from_pose(&mut world, ACTOR, SOURCE, &Vec3::ZERO, ExploderOptions(0));
    assert_eq!(world.pieces.0.len(), 0);
    let mut world = skeleton_world(vec![]);
    world.bones = Some(-1);
    skeleton_pieces_from_rest(&mut world, ACTOR, &Vec3::ZERO);
    assert_eq!(world.skeleton_pieces.0.len(), 0);
    assert_eq!(world.actors_mut_for_test().ids.piece_count(), 0);
    let mut world = skeleton_world(vec![]);
    world.bones = Some(-1);
    with_instance(&mut world);
    world.animation = Some(1);
    skeleton_pieces_from_pose(&mut world, ACTOR, SOURCE, &Vec3::ZERO);
    assert_eq!(world.skeleton_pieces.0.len(), 0);
    assert_eq!(world.actors_mut_for_test().ids.piece_count(), 0);
}

#[test]
fn the_sections_start_zeroed() {
    let sections = ExploderSections::default();
    assert_eq!(sections.count, 0);
    assert_eq!(sections.shown, vec![0; 59]);
    let sections = SkeletonSections::default();
    assert_eq!(sections.count, 0);
    assert_eq!(sections.values, vec![0; 59]);
}

#[test]
fn a_fall_of_2100_lands_the_piece() {
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -2100.0, 0.0))]);
    world.delta = 0.5;
    skeleton_update(&mut world, ACTOR);
    assert_eq!(world.skeleton_pieces.0[0].state, PieceState::LANDED);
}

#[test]
fn a_hit_at_exactly_the_reach_keeps_the_step() {
    let mut world = skeleton_world(vec![flier(Vec3::new(0.0, -400.0, 0.0))]);
    world.delta = 0.5;
    world.rays.push_back(Some(RayHit {
        point: Vec3::new(0.0, -400.0, 0.0),
        normal: Vec3::new(0.0, 1.0, 0.0),
    }));
    skeleton_update(&mut world, ACTOR);
    assert_eq!(
        world.skeleton_pieces.0[0].position,
        Vec3::new(0.0, -200.0, 0.0)
    );
}

#[test]
fn a_bone_without_a_position_keeps_the_pieces_rest_point() {
    let mut world = world_with(vec![ExploderPiece {
        rest: Vec3::new(5.0, 6.0, 7.0),
        ..ExploderPiece::default()
    }]);
    with_instance(&mut world);
    world.animation = Some(1);
    world.no_bone_position = true;
    pieces_from_pose(&mut world, ACTOR, SOURCE, &Vec3::ZERO, ExploderOptions(0));
    assert_eq!(world.pieces.0[0].rest, Vec3::new(5.0, 6.0, 7.0));
}

#[test]
fn a_bone_without_a_position_keeps_the_skeleton_pieces_position() {
    let mut world = skeleton_world(vec![SkeletonPiece {
        position: Vec3::new(5.0, 6.0, 7.0),
        ..SkeletonPiece::default()
    }]);
    with_instance(&mut world);
    world.animation = Some(1);
    world.no_bone_position = true;
    world.bones = Some(1);
    skeleton_pieces_from_pose(&mut world, ACTOR, SOURCE, &Vec3::ZERO);
    let piece = world.skeleton_pieces.0[0];
    assert_eq!(
        piece.position,
        Vec3::new(
            5.0 - piece.pivot.x,
            6.0 - piece.pivot.y,
            7.0 - piece.pivot.z
        )
    );
}

#[test]
fn the_entries_name_their_ids_and_hooks() {
    use crate::actors::framework::array::ActorIndex;
    use crate::actors::framework::kind::ActorId;
    let at = |hook: Option<fn(&mut TestWorld, ActorIndex)>| hook.map(|hook| hook as usize);
    let info = super::kind::exploder_entry::<TestWorld>();
    assert_eq!(info.actor_id, ActorId(0x1FF));
    assert_eq!(at(info.update), at(Some(exploder_update::<TestWorld>)));
    assert_eq!(
        at(info.first_update),
        at(Some(super::kind::exploder_first_update::<TestWorld>))
    );
    assert_eq!(
        at(info.on_remove),
        at(Some(release_model_instance::<TestWorld>))
    );
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(exploder_on_message::<TestWorld> as *const () as usize)
    );
    let info = super::skeleton::skeleton_explosion_entry::<TestWorld>();
    assert_eq!(info.actor_id, ActorId(0x304));
    assert_eq!(at(info.update), at(Some(skeleton_update::<TestWorld>)));
    assert_eq!(
        at(info.first_update),
        at(Some(skeleton_first_update::<TestWorld>))
    );
    assert_eq!(
        at(info.on_remove),
        at(Some(release_model_instance::<TestWorld>))
    );
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(skeleton_on_message::<TestWorld> as *const () as usize)
    );
}
