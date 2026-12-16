//! `subsystems::effects::water::air_bubbles` (TU `fx/airbub.c`, overlay `fxairbub`): the air-bubble preset.
//!
//! | Original | Rust |
//! |---|---|
//! | `fxairbub_entrypoint_1` | [`spawn_air_bubbles`] |
//!
//! `fxairbub_entrypoint_0`, the pop hook, is [`super::ripple_where_landed`].

use super::{AIR_BUBBLE_SLOT, WaterBounds, WaterScript, ripple_where_landed, run_script};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// F2. Bubbles in a box around the position, from the shared slot 2: the emitter's ceiling is `ceiling`, the box runs from
/// `-half_size` to `half_size` on both horizontal axes, a bubble that pops leaves a ripple ([`ripple_where_landed`]), and the
/// bubbles' script runs at the position at `scale`. The three lengths are cut to whole numbers, then to 16 bits.
///
/// # Panics
///
/// If a length is NaN, infinite or outside the `i32` range (the console stops at the conversion).
#[doc(alias = "fxairbub_entrypoint_1")]
pub fn spawn_air_bubbles<W: WaterBounds>(
    world: &mut W,
    position: &Vec3,
    half_size: f32,
    ceiling: f32,
    scale: f32,
) -> EmitterId {
    let emitter = world.slot_emitter(AIR_BUBBLE_SLOT);
    let max_y = truncate_to_i32(ceiling);
    world.set_emitter_max_y(emitter, max_y as i16);
    let low = truncate_to_i32(-half_size);
    let high = truncate_to_i32(half_size);
    world.set_emitter_box_range(
        emitter,
        [low as i16, 0, low as i16],
        [high as i16, 0, high as i16],
    );
    world.set_bounce_hook(emitter, ripple_where_landed::<W>);
    run_script(
        world,
        emitter,
        Some(position),
        scale,
        WaterScript::AirBubbles,
    )
}
