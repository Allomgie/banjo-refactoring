//! Unit tests of `world::mesh_fx::light`: each function against the original's behaviour, with the service calls logged. The
//! test world is shared with the tests of `scroll` and `glow` (the four leaves have the same service calls).

use super::{LightEffect, init_light, release_nothing, scale_colors, update_light};
use crate::actors::framework::world::MeshGroupsRef;
use crate::world::mesh_fx::registry::LeafKernel;
use crate::world::mesh_fx::water::LeafEffectsWorld;
use crate::world::mesh_fx::wibble::WibbleSettingsTable;
use bt_assets::model::N64Vertex;
use bt_core::math::float::FLOAT_TRAP;
use bt_core::math::vec3::{ShortVec3, Vec3};

pub(in crate::world::mesh_fx) fn vertex(color: [u8; 4], texture: [i16; 2]) -> N64Vertex {
    N64Vertex {
        position: [1, 2, 3],
        flags: 4,
        texture,
        color,
    }
}

/// The world: the answers of the services and a log of the calls (the kernels with the value they carry).
#[derive(Default)]
pub(in crate::world::mesh_fx) struct TestWorld {
    pub(in crate::world::mesh_fx) frame: f32,
    pub(in crate::world::mesh_fx) floats: Vec<f32>,
    pub(in crate::world::mesh_fx) log: Vec<String>,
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
            LeafKernel::LightScale(light) => format!("light {}", light.level),
            LeafKernel::GlowScale(glow) => format!("glow {}", glow.level),
            LeafKernel::GlowAlpha(glow) => format!("glowa {}", glow.level),
            LeafKernel::ScrollTexture(scroll) => format!("scroll {}", scroll.texture_offset),
            _ => panic!("not a light kernel"),
        };
        self.log.push(format!("kernel {} {mesh} {what}", groups.0));
    }

    fn wibble_settings(&self) -> &WibbleSettingsTable {
        unreachable!("the light leaves read no wibble settings")
    }

    fn mesh_group_bounds(&mut self, _: MeshGroupsRef, _: i16) -> (ShortVec3, ShortVec3) {
        unreachable!("the light leaves read no bounds")
    }

    fn mesh_group_vertex_count(&mut self, _: MeshGroupsRef, _: i16) -> i16 {
        unreachable!("the light leaves read no vertex count")
    }

    fn box_is_visible(&mut self, _: &Vec3, _: &Vec3) -> bool {
        unreachable!("the light leaves read no boxes")
    }
}

#[test]
fn the_kernel_scales_the_colours_and_leaves_the_rest() {
    let src = [vertex([100, 200, 255, 77], [9, 8])];
    let mut dst = [vertex([0, 0, 0, 5], [1, 2])];
    scale_colors(0.5, &src, &mut dst);
    assert_eq!(dst[0].color, [50, 100, 127, 5]);
    assert_eq!(dst[0].texture, [1, 2]);
    assert_eq!(dst[0].position, [1, 2, 3]);
}

#[test]
fn the_kernel_truncates_towards_zero_and_keeps_the_low_byte() {
    let src = [vertex([255, 3, 1, 0], [0, 0])];
    let mut dst = [vertex([0; 4], [0, 0])];
    scale_colors(1.99, &src, &mut dst);
    // 255 * 1.99 = 507.45 -> 507 = 0x1FB, stored as 0xFB.
    assert_eq!(dst[0].color, [251, 5, 1, 0]);
    // 255 * 1.5 = 382.5 -> 382 = 0x17E, stored as 0x7E.
    scale_colors(1.5, &src, &mut dst);
    assert_eq!(dst[0].color[0], 0x7E);
}

#[test]
fn the_kernel_converts_a_negative_product_to_all_ones() {
    let src = [vertex([1, 2, 0, 0], [0, 0])];
    let mut dst = [vertex([0; 4], [0, 0])];
    // -2 and -4 convert to an unsigned integer as 0xFFFF_FFFF, whose low byte is 255; a product above -1 is 0.
    scale_colors(-2.0, &src, &mut dst);
    assert_eq!(dst[0].color, [255, 255, 0, 0]);
    scale_colors(-0.4, &src, &mut dst);
    assert_eq!(dst[0].color, [0, 0, 0, 0]);
}

#[test]
fn the_kernel_runs_every_vertex_of_the_run() {
    let src = [
        vertex([10, 20, 30, 0], [0, 0]),
        vertex([40, 50, 60, 0], [0, 0]),
    ];
    let mut dst = [vertex([0; 4], [0, 0]); 2];
    scale_colors(2.0, &src, &mut dst);
    assert_eq!(dst[0].color, [20, 40, 60, 0]);
    assert_eq!(dst[1].color, [80, 100, 120, 0]);
}

#[test]
fn the_kernel_stores_the_channels_before_the_one_that_traps() {
    let src = [vertex([0, 0, 1, 0], [0, 0]), vertex([9, 9, 9, 0], [0, 0])];
    let mut dst = [vertex([7, 7, 7, 7], [0, 0]); 2];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        scale_colors(1.0e30, &src, &mut dst);
    }));
    let message = *result
        .expect_err("the kernel traps")
        .downcast::<String>()
        .expect("a formatted message");
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
    // 0 * 1e30 = 0 converts; the third channel traps; the second vertex is not reached.
    assert_eq!(dst[0].color, [0, 0, 7, 7]);
    assert_eq!(dst[1].color, [7, 7, 7, 7]);
}

#[test]
#[should_panic(expected = "a run of two lengths")]
fn the_kernel_refuses_two_lengths() {
    scale_colors(1.0, &[vertex([0; 4], [0, 0])], &mut []);
}

#[test]
fn release_does_nothing() {
    release_nothing();
}

#[test]
fn init_starts_at_full_brightness() {
    let mut light = LightEffect { level: 0.25 };
    init_light(&mut light);
    assert_eq!(light.level, 1.0);
}

fn update(level: f32, step: f32) -> (LightEffect, Vec<String>) {
    let mut world = TestWorld {
        floats: vec![step],
        ..TestWorld::default()
    };
    let mut light = LightEffect { level };
    update_light(&mut world, &mut light, MeshGroupsRef(7), 12);
    (light, world.log)
}

#[test]
fn the_update_draws_one_step_between_the_limits_and_runs_the_kernel_after_it() {
    let (light, log) = update(0.9, 0.03);
    assert_eq!(light.level, 0.9 + 0.03);
    assert_eq!(log[0], "float -0.04 0.04");
    assert_eq!(log[1], format!("kernel 7 12 light {}", light.level));
    assert_eq!(log.len(), 2);
}

#[test]
fn the_update_adds_a_negative_step() {
    let (light, _) = update(0.9, -0.04);
    assert_eq!(light.level, 0.9 - 0.04);
}

#[test]
fn the_update_stops_at_the_top() {
    assert_eq!(update(0.99, 0.04).0.level, 1.0);
    assert_eq!(update(1.0, 0.0).0.level, 1.0);
    // 1.01 is above 1.0 after the step of zero too.
    assert_eq!(update(1.01, 0.0).0.level, 1.0);
}

#[test]
fn the_update_stops_at_the_bottom() {
    assert_eq!(update(0.81, -0.04).0.level, 0.8);
    assert_eq!(update(0.79, 0.0).0.level, 0.8);
    // Exactly 0.8 stays.
    assert_eq!(update(0.8, 0.0).0.level, 0.8);
}

#[test]
fn the_update_clamps_levels_far_outside_the_limits() {
    // A level far above gives 1.0.
    assert_eq!(update(5.0, 0.0).0.level, 1.0);
    // A level far below gives 0.8.
    assert_eq!(update(-5.0, 0.0).0.level, 0.8);
}

#[test]
fn the_update_takes_the_level_in_the_range_as_it_is() {
    assert_eq!(update(0.85, 0.0).0.level, 0.85);
}
