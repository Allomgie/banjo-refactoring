//! The two draws of a prop without a marker: a model's and a sprite's
//! (`func_800BFAD0`, `func_800BFB58`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/scene_draw.md` T2, the
//! nine parameters of a sprite prop's draw, which
//! [`SceneWorld::draw_sprite_prop`](super::SceneWorld::draw_sprite_prop) takes.
//! The functions (F12, F13) are ported by the rest of that plan.

use bt_core::math::vec3::Vec3;

/// T2 \[fixed\]. What a sprite prop is drawn with (the original's nine parameters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePropDraw {
    pub position: Vec3,
    pub scale: f32,
    /// The sprite's asset id.
    pub sprite: u16,
    /// Per channel, how many sixteenths the colour lies below white [raw: any `int`; the low byte of the result is used].
    pub darkening: [i32; 3],
    pub flip: bool,
    pub frame: u32,
}
