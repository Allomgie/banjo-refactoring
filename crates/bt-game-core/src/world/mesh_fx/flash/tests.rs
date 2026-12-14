//! Unit tests of `world::mesh_fx::flash`: each function against the original's behaviour, with the service calls logged.

use super::{
    FlashAlphaEffect, FlashAlphaRef, FlashEffect, FlashPhase, FlashSource, FlashWorld,
    brighten_colors, enter_phase, init_flash, init_flash_alpha, set_alpha, update_flash,
    update_flash_alpha,
};
use crate::actors::framework::components::MeshFxId;
use crate::actors::framework::world::MeshGroupsRef;
use crate::world::mesh_fx::MeshEffectSlot;
use crate::world::mesh_fx::registry::{LeafKernel, MapEffectIndex};
use crate::world::mesh_fx::water::LeafEffectsWorld;
use crate::world::mesh_fx::wibble::WibbleSettingsTable;
use bt_assets::model::N64Vertex;
use bt_core::math::float::FLOAT_TRAP;
use bt_core::math::vec3::{ShortVec3, Vec3};

fn vertex(color: [u8; 4]) -> N64Vertex {
    N64Vertex {
        position: [1, 2, 3],
        flags: 4,
        texture: [5, 6],
        color,
    }
}

fn slot() -> MeshEffectSlot {
    MeshEffectSlot {
        instance: MeshFxId::from_raw(1).expect("slot 1"),
        index: 3,
    }
}

/// The world: the answers of the services and a log of the calls.
#[derive(Default)]
struct TestWorld {
    frame: f32,
    ints: Vec<i32>,
    floats: Vec<f32>,
    map_alpha: Option<MapEffectIndex>,
    actor_alpha: Option<MeshEffectSlot>,
    level: i32,
    log: Vec<String>,
}

impl LeafEffectsWorld for TestWorld {
    fn frame_time(&self) -> f32 {
        self.frame
    }

    fn secondary_float_in(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("float {low} {high}"));
        if self.floats.is_empty() {
            low
        } else {
            self.floats.remove(0)
        }
    }

    fn run_leaf_kernel(&mut self, groups: MeshGroupsRef, mesh: i16, kernel: LeafKernel<'_>) {
        let what = match kernel {
            LeafKernel::FlashBrighten(flash, source) => {
                format!("brighten {} {source:?}", flash.level)
            }
            LeafKernel::FlashAlpha(alpha) => format!("alpha {}", alpha.level),
            _ => panic!("not a flash kernel"),
        };
        self.log.push(format!("kernel {} {mesh} {what}", groups.0));
    }

    fn wibble_settings(&self) -> &WibbleSettingsTable {
        unreachable!("the flashes read no wibble settings")
    }

    fn mesh_group_bounds(&mut self, _: MeshGroupsRef, _: i16) -> (ShortVec3, ShortVec3) {
        unreachable!("the flashes read no bounds")
    }

    fn mesh_group_vertex_count(&mut self, _: MeshGroupsRef, _: i16) -> i16 {
        unreachable!("the flashes read no vertex count")
    }

    fn box_is_visible(&mut self, _: &Vec3, _: &Vec3) -> bool {
        unreachable!("the flashes read no boxes")
    }
}

impl FlashWorld for TestWorld {
    fn secondary_int_in(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("int {low} {high}"));
        if self.ints.is_empty() {
            low
        } else {
            self.ints.remove(0)
        }
    }

    fn find_map_flash_alpha(&mut self, mesh: i32) -> Option<MapEffectIndex> {
        self.log.push(format!("map {mesh}"));
        self.map_alpha
    }

    fn running_flash_alpha(&mut self, id: i32) -> Option<MeshEffectSlot> {
        self.log.push(format!("actor {id}"));
        self.actor_alpha
    }

    fn flash_alpha_level(&mut self, at: FlashAlphaRef) -> i32 {
        self.log.push(format!("level {at:?}"));
        self.level
    }
}

fn panic_message(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let error = std::panic::catch_unwind(f).expect_err("a stop");
    error
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| error.downcast_ref::<&str>().map(|m| (*m).to_owned()))
        .expect("a message")
}

// ---------------------------------------------------------------- the kernels

#[test]
fn brighten_adds_the_boost_to_each_colour_channel_and_leaves_the_rest() {
    let src = [vertex([10, 20, 30, 40]), vertex([0, 100, 200, 9])];
    let mut dst = [vertex([1, 2, 3, 77]), vertex([4, 5, 6, 88])];
    brighten_colors(0.5, &src, &mut dst);
    // level 0.5 -> boost 25
    assert_eq!(dst[0].color, [35, 45, 55, 77]);
    assert_eq!(dst[1].color, [25, 125, 225, 88]);
    assert_eq!(dst[0].position, [1, 2, 3]);
    assert_eq!(dst[1].texture, [5, 6]);
}

#[test]
fn brighten_clamps_a_sum_of_256_or_more_at_255() {
    let src = [vertex([205, 206, 100, 0])];
    let mut dst = [vertex([0; 4])];
    // boost 50: 255 stays, 256 clamps, 150 is plain
    brighten_colors(1.0, &src, &mut dst);
    assert_eq!(dst[0].color, [255, 255, 150, 0]);
}

#[test]
fn brighten_truncates_the_boost_once_towards_zero() {
    let src = [vertex([100, 100, 100, 0])];
    let mut dst = [vertex([0; 4])];
    brighten_colors(0.0399, &src, &mut dst); // 1.995 -> 1
    assert_eq!(dst[0].color[..3], [101, 101, 101]);
    brighten_colors(-0.0399, &src, &mut dst); // -1.995 -> -1
    assert_eq!(dst[0].color[..3], [99, 99, 99]);
}

#[test]
fn brighten_stores_a_negative_sum_as_a_wrapped_byte() {
    let src = [vertex([5, 255, 60, 0])];
    let mut dst = [vertex([0; 4])];
    brighten_colors(-1.0, &src, &mut dst); // boost -50
    assert_eq!(dst[0].color[..3], [211, 205, 10]);
}

#[test]
fn brighten_converts_a_boost_up_to_the_largest_float_below_two_to_the_31() {
    // the largest boost is 2147483392 (the product of the level 42949668 in f32): a sum stays within the integers, so it clamps
    let src = [vertex([0, 128, 255, 0])];
    let mut dst = [vertex([0; 4])];
    brighten_colors(42_949_668.0, &src, &mut dst);
    assert_eq!(dst[0].color[..3], [255, 255, 255]);
    // the next level's product is 2^31: the conversion stops
    let message = panic_message(std::panic::AssertUnwindSafe(|| {
        brighten_colors(42_949_672.0, &src, &mut dst);
    }));
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
}

#[test]
fn brighten_stops_before_any_store_for_a_boost_outside_the_integers() {
    let src = [vertex([1, 2, 3, 4])];
    let mut dst = [vertex([9, 9, 9, 9])];
    let message = panic_message(std::panic::AssertUnwindSafe(|| {
        brighten_colors(1.0e9, &src, &mut dst);
    }));
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    assert_eq!(dst[0].color, [9, 9, 9, 9]);
}

#[test]
fn set_alpha_writes_the_low_byte_of_the_level_into_every_alpha() {
    let mut dst = [vertex([1, 2, 3, 4]), vertex([5, 6, 7, 8])];
    set_alpha(0x1A5, &mut dst);
    assert_eq!(dst[0].color, [1, 2, 3, 0xA5]);
    assert_eq!(dst[1].color, [5, 6, 7, 0xA5]);
    set_alpha(-1, &mut dst);
    assert_eq!(dst[1].color[3], 255);
}

// ---------------------------------------------------------------- the flash

#[test]
fn init_flash_clears_the_level() {
    let mut flash = FlashEffect { level: 0.7 };
    init_flash(&mut flash);
    assert_eq!(flash.level, 0.0);
}

#[test]
fn update_flash_asks_exactly_one_lookup_for_each_source() {
    let mut world = TestWorld {
        map_alpha: Some(MapEffectIndex(2)),
        actor_alpha: Some(slot()),
        level: 255,
        ..TestWorld::default()
    };
    let mut flash = FlashEffect::default();
    update_flash(
        &mut world,
        &mut flash,
        FlashSource::Map,
        MeshGroupsRef(7),
        1042,
    );
    assert_eq!(
        world.log,
        [
            "map 942".to_owned(),
            "level Map(MapEffectIndex(2))".to_owned(),
            "kernel 7 1042 brighten 1 Map".to_owned(),
        ]
    );
    world.log.clear();
    update_flash(
        &mut world,
        &mut flash,
        FlashSource::RunningActor,
        MeshGroupsRef(8),
        1010,
    );
    assert_eq!(world.log.len(), 3);
    assert_eq!(world.log[0], "actor 910");
    assert!(world.log[1].starts_with("level Actor("));
    assert_eq!(world.log[2], "kernel 8 1010 brighten 1 RunningActor");
}

#[test]
fn update_flash_without_a_flash_alpha_is_dark_and_still_runs_the_kernel() {
    let mut world = TestWorld {
        level: 99,
        ..TestWorld::default()
    };
    let mut flash = FlashEffect { level: 0.9 };
    update_flash(
        &mut world,
        &mut flash,
        FlashSource::Map,
        MeshGroupsRef(1),
        1000,
    );
    assert_eq!(flash.level, 0.0);
    assert_eq!(world.log, ["map 900", "kernel 1 1000 brighten 0 Map"]);
}

#[test]
fn update_flash_scales_the_level_over_255_and_takes_it_as_a_signed_integer() {
    let mut world = TestWorld {
        map_alpha: Some(MapEffectIndex(0)),
        level: 51,
        ..TestWorld::default()
    };
    let mut flash = FlashEffect::default();
    update_flash(
        &mut world,
        &mut flash,
        FlashSource::Map,
        MeshGroupsRef(0),
        100,
    );
    assert_eq!(flash.level, 51.0 * 0.003_921_569);
    assert_eq!(world.log[0], "map 0");
    world.level = -255;
    update_flash(
        &mut world,
        &mut flash,
        FlashSource::Map,
        MeshGroupsRef(0),
        -32768,
    );
    assert_eq!(flash.level, -255.0 * 0.003_921_569);
    assert_eq!(world.log[3], "map -32868");
}

// ---------------------------------------------------------------- the flash alpha

#[test]
fn level_is_sign_extended() {
    let flash = FlashAlphaEffect {
        level: -2,
        ..FlashAlphaEffect::default()
    };
    assert_eq!(flash.level(), -2);
    let flash = FlashAlphaEffect {
        level: 255,
        ..FlashAlphaEffect::default()
    };
    assert_eq!(flash.level(), 255);
}

#[test]
fn init_flash_alpha_draws_a_new_burst_and_its_wait_and_keeps_the_peak_and_the_length() {
    let mut world = TestWorld {
        ints: vec![3],
        floats: vec![5.5],
        ..TestWorld::default()
    };
    let mut flash = FlashAlphaEffect {
        level: 9,
        peak: 222,
        flash_count: 7,
        burst_size: 9,
        phase: FlashPhase::Flashing,
        timer: 1.0,
        duration: 0.1,
    };
    init_flash_alpha(&mut world, &mut flash);
    assert_eq!(
        flash,
        FlashAlphaEffect {
            level: 0,
            peak: 222,
            flash_count: 0,
            burst_size: 3,
            phase: FlashPhase::Waiting,
            timer: 5.5,
            duration: 0.1,
        }
    );
    assert_eq!(world.log, ["int 1 4", "float 4 6"]);
}

#[test]
fn a_flash_starts_with_a_peak_and_a_length_drawn_in_that_order() {
    let mut world = TestWorld {
        ints: vec![230],
        floats: vec![0.1],
        ..TestWorld::default()
    };
    let mut flash = FlashAlphaEffect {
        level: 5,
        flash_count: i32::MAX,
        ..FlashAlphaEffect::default()
    };
    enter_phase(&mut world, &mut flash, FlashPhase::Flashing);
    assert_eq!(world.log, ["int 200 255", "float 0.08 0.12"]);
    assert_eq!(flash.level, 0);
    assert_eq!(flash.peak, 230);
    assert_eq!(flash.flash_count, i32::MIN, "the counter wraps");
    assert_eq!((flash.timer, flash.duration), (0.1, 0.1));
    assert_eq!(flash.phase, FlashPhase::Flashing);
}

#[test]
fn a_wait_within_a_burst_is_short_and_keeps_the_counter() {
    for (count, burst) in [(1, 2), (3, 4)] {
        let mut world = TestWorld {
            floats: vec![0.15],
            ..TestWorld::default()
        };
        let mut flash = FlashAlphaEffect {
            level: 8,
            flash_count: count,
            burst_size: burst,
            phase: FlashPhase::Flashing,
            ..FlashAlphaEffect::default()
        };
        enter_phase(&mut world, &mut flash, FlashPhase::Waiting);
        assert_eq!(world.log, ["float 0.1 0.2"]);
        assert_eq!(
            (flash.level, flash.flash_count, flash.burst_size),
            (0, count, burst)
        );
        assert_eq!(flash.timer, 0.15);
        assert_eq!(flash.phase, FlashPhase::Waiting);
    }
}

#[test]
fn the_end_of_a_burst_draws_the_size_before_the_long_wait() {
    // the counter at the size, above the size, and zero: all start a new burst
    for (count, burst) in [(2, 2), (5, 2), (0, 2), (-1, 3)] {
        let mut world = TestWorld {
            ints: vec![4],
            floats: vec![5.0],
            ..TestWorld::default()
        };
        let mut flash = FlashAlphaEffect {
            flash_count: count,
            burst_size: burst,
            phase: FlashPhase::Flashing,
            ..FlashAlphaEffect::default()
        };
        enter_phase(&mut world, &mut flash, FlashPhase::Waiting);
        assert_eq!(world.log, ["int 1 4", "float 4 6"], "{count} of {burst}");
        assert_eq!(
            (flash.flash_count, flash.burst_size, flash.timer),
            (0, 4, 5.0)
        );
    }
}

fn flashing(timer: f32, duration: f32, peak: i16) -> FlashAlphaEffect {
    FlashAlphaEffect {
        peak,
        phase: FlashPhase::Flashing,
        timer,
        duration,
        flash_count: 1,
        burst_size: 3,
        ..FlashAlphaEffect::default()
    }
}

#[test]
fn the_fade_in_scales_the_peak_by_the_timer_over_the_fade_time() {
    // timer <= 0.04: the level is the peak times timer / 0.04 (truncated)
    let mut world = TestWorld {
        frame: 0.001,
        ..TestWorld::default()
    };
    let mut flash = flashing(0.02, 0.1, 200);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 100);
    let mut flash = flashing(0.04, 0.1, 255);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 255, "the fade runs up to and including 0.04");
}

#[test]
fn the_hold_keeps_the_peak_between_the_two_fades() {
    let mut world = TestWorld {
        frame: 0.001,
        ..TestWorld::default()
    };
    // duration 0.1: the hold is 0.04 < timer < 0.06
    let mut flash = flashing(0.05, 0.1, 211);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 211);
    // exactly duration - 0.04: the fade out starts (the level is the peak times 1.0 here)
    let mut flash = flashing(0.1 - 0.04, 0.1, 100);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 100);
    // just above the fade-in bound: the hold
    let mut flash = flashing(0.0401, 0.1, 77);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 77);
}

#[test]
fn the_boundary_of_the_hold_belongs_to_the_fade_out() {
    // duration 0.18 and the timer exactly duration - 0.04 (in f32): the fade out's quotient is just below one, so the level
    // is the peak less one (the hold would give the peak)
    let duration = 0.18_f32;
    let mut world = TestWorld {
        frame: 0.0,
        ..TestWorld::default()
    };
    let mut flash = flashing(duration - 0.04, duration, 255);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 254);
}

#[test]
fn the_fade_out_scales_the_peak_by_the_elapsed_time_over_the_fade_time() {
    // timer 0.06 of a flash of 0.1 s: elapsed 0.04, but that is not yet below the bound; timer 0.07: elapsed 0.03
    let mut world = TestWorld {
        frame: 0.0,
        ..TestWorld::default()
    };
    let mut flash = flashing(0.0475, 0.1, 100);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 100); // hold: 0.0475 < 0.06
    let mut flash = flashing(0.07, 0.1, 100);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(1), 5);
    assert_eq!(flash.level, 75); // 100 * ((0.1 - 0.07) / 0.04), truncated
}

#[test]
fn a_flash_ends_in_the_update_its_timer_runs_out_and_the_next_wait_is_drawn() {
    let mut world = TestWorld {
        frame: 0.05,
        floats: vec![0.15],
        ..TestWorld::default()
    };
    let mut flash = flashing(0.03, 0.1, 100); // count 1 of 3
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(3), 9);
    // the fade used the timer before the countdown; the phase change then zeroed the level
    assert_eq!(flash.level, 0);
    assert_eq!(flash.phase, FlashPhase::Waiting);
    assert_eq!(flash.timer, 0.15);
    assert_eq!(world.log, ["float 0.1 0.2", "kernel 3 9 alpha 0"]);
}

#[test]
fn the_wait_ends_and_the_first_fade_step_runs_in_the_same_update() {
    let mut world = TestWorld {
        frame: 0.5,
        ints: vec![240],
        floats: vec![0.1, 0.17],
        ..TestWorld::default()
    };
    let mut flash = FlashAlphaEffect {
        flash_count: 0,
        burst_size: 2,
        timer: 0.25, // runs out (0.25 - 0.5 < 0)
        ..FlashAlphaEffect::default()
    };
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(2), 4);
    // the flash started (peak 240, length 0.1), the fade block ran with the new timer (the fade out's first step: 0), and the
    // same update's countdown ended the flash (0.1 - 0.5 <= 0): the next wait of the burst (1 of 2) is drawn
    assert_eq!(
        world.log,
        [
            "int 200 255",
            "float 0.08 0.12",
            "float 0.1 0.2",
            "kernel 2 4 alpha 0"
        ]
    );
    assert_eq!(flash.phase, FlashPhase::Waiting);
    assert_eq!((flash.peak, flash.flash_count, flash.level), (240, 1, 0));
    assert_eq!(flash.timer, 0.17);
}

#[test]
fn a_waiting_timer_that_is_not_positive_never_fires() {
    let mut world = TestWorld {
        frame: 1.0,
        ..TestWorld::default()
    };
    let mut flash = FlashAlphaEffect {
        timer: 0.0,
        ..FlashAlphaEffect::default()
    };
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(0), 0);
    assert_eq!(flash.phase, FlashPhase::Waiting);
    assert_eq!(flash.timer, 0.0);
    assert_eq!(world.log, ["kernel 0 0 alpha 0"]);
}

#[test]
fn the_fade_stops_for_a_product_outside_the_integers_after_the_flash_started() {
    // phase flashing, timer -1.0e10, peak 255: the product leaves the s32 range
    let mut world = TestWorld {
        frame: 0.01,
        ..TestWorld::default()
    };
    let mut flash = flashing(-1.0e10, 0.1, 255);
    let message = panic_message(std::panic::AssertUnwindSafe(|| {
        update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(0), 0);
    }));
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    assert_eq!(flash.timer, -1.0e10, "the countdown has not run");
}

#[test]
fn a_stop_in_the_fade_of_the_frame_a_flash_starts_leaves_the_new_flash_stored() {
    // the wait ends and the new flash's length is huge negative: the fade block's fade out gives
    // a product outside the integers; the stores of the phase change stand
    let mut world = TestWorld {
        frame: 1.0,
        ints: vec![255],
        floats: vec![-1.0e10],
        ..TestWorld::default()
    };
    let mut flash = FlashAlphaEffect {
        timer: 0.5,
        ..FlashAlphaEffect::default()
    };
    let message = panic_message(std::panic::AssertUnwindSafe(|| {
        update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(0), 0);
    }));
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    assert_eq!(flash.phase, FlashPhase::Flashing);
    assert_eq!(flash.peak, 255);
    assert_eq!(flash.timer, -1.0e10);
    assert_eq!(flash.duration, -1.0e10);
    assert_eq!(flash.flash_count, 1);
}

#[test]
fn the_kernel_runs_with_the_level_of_the_frame() {
    let mut world = TestWorld {
        frame: 0.001,
        ..TestWorld::default()
    };
    let mut flash = flashing(0.05, 0.1, 211);
    update_flash_alpha(&mut world, &mut flash, MeshGroupsRef(6), -3);
    assert_eq!(
        world.log.last().map(String::as_str),
        Some("kernel 6 -3 alpha 211")
    );
}
