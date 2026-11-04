//! Game-side rendering: it builds display lists for models, animation,
//! lighting, particles, sprites and effects, and does the camera's
//! maths. It knows no GPU API; `bt_platform` draws the lists.

#![forbid(unsafe_code)]

pub mod animation;
pub mod camera;
pub mod effects;
pub mod gfx;
pub mod lighting;
pub mod model;
pub mod occlusion;
pub mod particles;
pub mod sprite;
