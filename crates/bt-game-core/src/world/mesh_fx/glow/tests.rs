//! Unit tests of `world::mesh_fx::glow`: each function against the original's behaviour, with the service calls logged.

use super::{
    GlowAlphaEffect, GlowAlphaPhase, GlowEffect, init_glow, init_glow_alpha, scale_alpha,
    update_glow, update_glow_alpha,
};
use crate::actors::framework::world::MeshGroupsRef;
use crate::world::mesh_fx::light::tests::{TestWorld, vertex};
use bt_core::math::float::FLOAT_TRAP;

#[test]
fn the_alpha_kernel_scales_the_alpha_and_leaves_the_rest() {
    let src = [vertex([100, 200, 255, 201], [9, 8])];
    let mut dst = [vertex([1, 2, 3, 0], [1, 2])];
    scale_alpha(0.5, &src, &mut dst);
    assert_eq!(dst[0].color, [1, 2, 3, 100]);
    assert_eq!(dst[0].texture, [1, 2]);
}

#[test]
fn the_alpha_kernel_converts_to_unsigned_and_keeps_the_low_byte() {
    let src = [vertex([0, 0, 0, 255], [0, 0])];
    let mut dst = [vertex([0; 4], [0, 0])];
    // 255 * 1.5 = 382.5 -> 382 = 0x17E -> 0x7E.
    scale_alpha(1.5, &src, &mut dst);
    assert_eq!(dst[0].color[3], 0x7E);
    // A negative product converts to all ones: low byte 0xFF.
    scale_alpha(-1.0, &src, &mut dst);
    assert_eq!(dst[0].color[3], 0xFF);
    // A product between -1 and 0 truncates to 0.
    let src = [vertex([0, 0, 0, 1], [0, 0])];
    scale_alpha(-0.5, &src, &mut dst);
    assert_eq!(dst[0].color[3], 0);
}

#[test]
fn the_alpha_kernel_stores_the_vertices_before_the_one_that_traps() {
    let src = [
        vertex([0; 4], [0, 0]),
        vertex([0, 0, 0, 3], [0, 0]),
        vertex([0, 0, 0, 9], [0, 0]),
    ];
    let mut dst = [vertex([0, 0, 0, 7], [0, 0]); 3];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        scale_alpha(1.0e30, &src, &mut dst);
    }));
    let message = *result
        .expect_err("the kernel traps")
        .downcast::<String>()
        .expect("a formatted message");
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    assert_eq!(dst[0].color[3], 0);
    assert_eq!(dst[1].color[3], 7);
}

#[test]
#[should_panic(expected = "a run of two lengths")]
fn the_alpha_kernel_refuses_two_lengths() {
    scale_alpha(1.0, &[vertex([0; 4], [0, 0])], &mut []);
}

#[test]
fn init_glow_starts_at_half_with_a_speed_from_the_local_id() {
    let mut glow = GlowEffect::default();
    init_glow(&mut glow, 9);
    assert_eq!(glow.level, 0.5);
    assert_eq!(glow.speed, (9.0f32 + 1.0) * 0.01);
    init_glow(&mut glow, 0);
    assert_eq!(glow.speed, 0.01);
}

fn update(level: f32, speed: f32, frame: f32) -> (GlowEffect, Vec<String>) {
    let mut world = TestWorld {
        frame,
        ..TestWorld::default()
    };
    let mut glow = GlowEffect { level, speed };
    update_glow(&mut world, &mut glow, MeshGroupsRef(7), 12);
    (glow, world.log)
}

#[test]
fn the_glow_update_moves_the_level_and_runs_the_kernel() {
    let (glow, log) = update(0.5, 0.5, 0.25);
    assert_eq!(glow.level, 0.5 + 0.5 * 0.25);
    assert_eq!(glow.speed, 0.5);
    assert_eq!(log, [format!("kernel 7 12 glow {}", glow.level)]);
}

#[test]
fn the_glow_update_turns_at_the_top_including_exactly_one() {
    let (glow, _) = update(0.9, 1.0, 0.5);
    assert_eq!((glow.level, glow.speed), (1.0, -1.0));
    let (glow, _) = update(1.0, 1.0, 0.0);
    assert_eq!((glow.level, glow.speed), (1.0, -1.0));
}

#[test]
fn the_glow_update_turns_below_the_bottom_but_not_at_it() {
    let (glow, _) = update(0.4, -1.0, 0.5);
    assert_eq!((glow.level, glow.speed), (0.3, 1.0));
    // Exactly the limit does not turn.
    let (glow, _) = update(0.3, -1.0, 0.0);
    assert_eq!((glow.level, glow.speed), (0.3, -1.0));
}

#[test]
fn the_glow_update_leaves_the_middle_alone() {
    let (glow, _) = update(0.6, -0.1, 1.0);
    assert_eq!(glow.level, 0.6 - 0.1);
    assert_eq!(glow.speed, -0.1);
}

#[test]
fn the_level_reads_the_level() {
    let glow = GlowAlphaEffect {
        level: 0.25,
        pause: 3.0,
        speed: 2.0,
        phase: GlowAlphaPhase::Paused,
    };
    assert_eq!(glow.level(), 0.25);
}

#[test]
fn init_glow_alpha_starts_pulsing_at_half() {
    let mut glow = GlowAlphaEffect {
        phase: GlowAlphaPhase::Paused,
        level: 0.0,
        speed: 0.0,
        pause: 4.0,
    };
    init_glow_alpha(&mut glow, 49);
    assert_eq!(glow.phase, GlowAlphaPhase::Pulsing);
    assert_eq!(glow.level, 0.5);
    assert_eq!(glow.speed, 50.0f32 * 0.01);
    // The pause is not touched.
    assert_eq!(glow.pause, 4.0);
}

#[test]
fn entering_the_pause_starts_a_second_and_other_phases_leave_it() {
    let mut glow = GlowAlphaEffect {
        pause: 0.25,
        ..GlowAlphaEffect::default()
    };
    glow.enter(GlowAlphaPhase::Pulsing);
    assert_eq!((glow.phase, glow.pause), (GlowAlphaPhase::Pulsing, 0.25));
    glow.enter(GlowAlphaPhase::Unset);
    assert_eq!((glow.phase, glow.pause), (GlowAlphaPhase::Unset, 0.25));
    glow.enter(GlowAlphaPhase::Paused);
    assert_eq!((glow.phase, glow.pause), (GlowAlphaPhase::Paused, 1.0));
}

fn update_alpha(glow: GlowAlphaEffect, frame: f32) -> (GlowAlphaEffect, Vec<String>) {
    let mut world = TestWorld {
        frame,
        ..TestWorld::default()
    };
    let mut glow = glow;
    update_glow_alpha(&mut world, &mut glow, MeshGroupsRef(7), 12);
    (glow, world.log)
}

fn alpha(phase: GlowAlphaPhase, level: f32, speed: f32, pause: f32) -> GlowAlphaEffect {
    GlowAlphaEffect {
        phase,
        level,
        speed,
        pause,
    }
}

#[test]
fn a_pulse_moves_the_level_and_runs_the_kernel() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Pulsing, 0.5, 0.5, 9.0), 0.25);
    assert_eq!(glow.level, 0.5 + 0.5 * 0.25);
    assert_eq!(glow.speed, 0.5);
    assert_eq!(glow.phase, GlowAlphaPhase::Pulsing);
    assert_eq!(glow.pause, 9.0);
    assert_eq!(log, [format!("kernel 7 12 glowa {}", glow.level)]);
}

#[test]
fn a_pulse_turns_at_the_top_including_exactly_one() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Pulsing, 0.9, 1.0, 0.0), 0.5);
    assert_eq!(
        (glow.level, glow.speed, glow.phase),
        (1.0, -1.0, GlowAlphaPhase::Pulsing)
    );
    assert_eq!(log.len(), 1);
    let (glow, _) = update_alpha(alpha(GlowAlphaPhase::Pulsing, 1.0, 1.0, 0.0), 0.0);
    assert_eq!((glow.level, glow.speed), (1.0, -1.0));
}

#[test]
fn the_end_of_a_pulse_pauses_and_skips_the_kernel() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Pulsing, 0.1, -1.0, 0.0), 0.5);
    assert_eq!(glow.level, 0.0);
    assert_eq!(glow.speed, 1.0);
    assert_eq!(glow.phase, GlowAlphaPhase::Paused);
    assert_eq!(glow.pause, 1.0);
    assert!(log.is_empty());
}

#[test]
fn a_level_of_exactly_zero_does_not_end_the_pulse() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Pulsing, 0.5, -1.0, 0.0), 0.5);
    assert_eq!((glow.level, glow.phase), (0.0, GlowAlphaPhase::Pulsing));
    assert_eq!(log.len(), 1);
}

#[test]
fn the_pause_counts_down_and_runs_the_kernel() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Paused, 0.0, 1.0, 1.0), 0.25);
    assert_eq!(glow.pause, 0.75);
    assert_eq!(glow.phase, GlowAlphaPhase::Paused);
    assert_eq!(log, ["kernel 7 12 glowa 0"]);
}

#[test]
fn the_end_of_the_pause_starts_pulsing_and_runs_the_kernel() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Paused, 0.0, 1.0, 0.25), 0.25);
    assert_eq!(glow.phase, GlowAlphaPhase::Pulsing);
    assert_eq!(glow.level, 0.0);
    assert_eq!(log.len(), 1);
}

#[test]
fn an_unset_phase_runs_only_the_kernel() {
    let (glow, log) = update_alpha(alpha(GlowAlphaPhase::Unset, 0.3, 1.0, 5.0), 0.5);
    assert_eq!(glow, alpha(GlowAlphaPhase::Unset, 0.3, 1.0, 5.0));
    assert_eq!(log, ["kernel 7 12 glowa 0.3"]);
}
