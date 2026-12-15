//! Unit tests of `world::mesh_fx::scroll`: each function against the original's behaviour, with the service calls logged.

use super::{ScrollEffect, init_scroll, scroll_texture, update_scroll};
use crate::actors::framework::world::MeshGroupsRef;
use crate::world::mesh_fx::light::tests::{TestWorld, vertex};
use bt_core::math::float::FLOAT_TRAP;

#[test]
fn the_kernel_adds_the_offset_and_takes_off_8192_in_16_bits() {
    let src = [vertex([1, 2, 3, 4], [30, 100])];
    let mut dst = [vertex([9, 9, 9, 9], [0, 0])];
    scroll_texture(500, &src, &mut dst);
    assert_eq!(dst[0].texture, [0, 100 + 500 - 8192]);
    assert_eq!(dst[0].color, [9, 9, 9, 9]);
    assert_eq!(dst[0].position, [1, 2, 3]);
}

#[test]
fn the_kernel_wraps_in_16_bits() {
    let src = [vertex([0; 4], [0, -32000])];
    let mut dst = [vertex([0; 4], [0, 0])];
    scroll_texture(-1000, &src, &mut dst);
    assert_eq!(
        dst[0].texture[1],
        (-32000i16).wrapping_sub(1000).wrapping_sub(8192)
    );
    let src = [vertex([0; 4], [0, 32000])];
    scroll_texture(i16::MAX, &src, &mut dst);
    assert_eq!(
        dst[0].texture[1],
        32000i16.wrapping_add(i16::MAX).wrapping_sub(8192)
    );
}

#[test]
fn the_kernel_runs_every_vertex() {
    let src = [vertex([0; 4], [0, 8192]), vertex([0; 4], [0, 8192 + 7])];
    let mut dst = [vertex([0; 4], [0, 0]); 2];
    scroll_texture(3, &src, &mut dst);
    assert_eq!(dst[0].texture[1], 3);
    assert_eq!(dst[1].texture[1], 10);
}

#[test]
#[should_panic(expected = "a run of two lengths")]
fn the_kernel_refuses_two_lengths() {
    scroll_texture(0, &[vertex([0; 4], [0, 0])], &mut []);
}

#[test]
fn init_starts_at_zero_with_the_local_id_as_speed() {
    let mut scroll = ScrollEffect {
        offset: 9.0,
        texture_offset: 77,
        speed: 3.0,
    };
    init_scroll(&mut scroll, 42);
    assert_eq!(scroll.offset, 0.0);
    assert_eq!(scroll.speed, 42.0);
    assert_eq!(scroll.texture_offset, 77);
}

fn update(offset: f32, speed: f32, frame: f32) -> (ScrollEffect, Vec<String>) {
    let mut world = TestWorld {
        frame,
        ..TestWorld::default()
    };
    let mut scroll = ScrollEffect {
        offset,
        texture_offset: -5,
        speed,
    };
    update_scroll(&mut world, &mut scroll, MeshGroupsRef(7), 12);
    (scroll, world.log)
}

#[test]
fn the_update_advances_by_speed_times_64_times_the_frame_time() {
    let (scroll, log) = update(100.0, 2.0, 0.5);
    assert_eq!(scroll.offset, 100.0 + 2.0 * 64.0 * 0.5);
    assert_eq!(scroll.texture_offset, 164);
    assert_eq!(log, ["kernel 7 12 scroll 164"]);
}

#[test]
fn the_update_truncates_the_texture_offset() {
    let (scroll, _) = update(0.0, 1.0, 0.0234375);
    // 1.5 truncates to 1.
    assert_eq!(scroll.offset, 1.5);
    assert_eq!(scroll.texture_offset, 1);
    let (scroll, _) = update(0.0, -1.0, 0.0234375);
    assert_eq!(scroll.texture_offset, -1);
}

#[test]
fn the_update_wraps_above_8192_with_one_subtraction() {
    let (scroll, _) = update(8190.0, 1.0, 0.0625);
    // 8190 + 4 = 8194 > 8192: loses 8192.
    assert_eq!(scroll.offset, 2.0);
    assert_eq!(scroll.texture_offset, 2);
    // Far above: one subtraction only.
    let (scroll, _) = update(30000.0, 0.0, 0.0);
    assert_eq!(scroll.offset, 30000.0 - 8192.0);
    assert_eq!(scroll.texture_offset, (30000 - 8192) as i16);
}

#[test]
fn the_update_wraps_by_the_truncated_value_so_8192_point_5_does_not_wrap_at_8192() {
    // 8192.5 truncates to 8192, which is not above 8192.
    let (scroll, _) = update(8192.5, 0.0, 0.0);
    assert_eq!(scroll.offset, 8192.5);
    assert_eq!(scroll.texture_offset, 8192);
    // 8193.0 wraps.
    let (scroll, _) = update(8193.0, 0.0, 0.0);
    assert_eq!(scroll.offset, 1.0);
}

#[test]
fn the_update_stores_the_texture_offset_as_16_bits() {
    let (scroll, _) = update(40000.0, 0.0, 0.0);
    // 40000 - 8192 = 31808, fits.
    assert_eq!(scroll.texture_offset, 31808);
    let (scroll, _) = update(-40000.0, 0.0, 0.0);
    assert_eq!(scroll.texture_offset, (-40000i32) as i16);
}

#[test]
fn the_update_stores_the_offset_before_the_conversion_that_traps() {
    let mut world = TestWorld::default();
    let mut scroll = ScrollEffect {
        offset: 3.0e9,
        texture_offset: 17,
        speed: 0.0,
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        update_scroll(&mut world, &mut scroll, MeshGroupsRef(1), 2);
    }));
    let message = *result
        .expect_err("the update traps")
        .downcast::<String>()
        .expect("a formatted message");
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    assert_eq!(scroll.offset, 3.0e9);
    assert_eq!(scroll.texture_offset, 17);
    assert!(world.log.is_empty());
}
