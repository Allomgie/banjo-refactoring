//! Light sets, directional, point and additive lights, environment-map
//! coordinates and the floor tint.
//!
//! Ported so far: the light list ([`light_list`], from `core2/1EA1DA0.c`), the
//! map's light set-up ([`map_lights`], `overlays/gc/lightsDll.c`) and the light
//! animator ([`animator`], `overlays/su/lights.c`). The other parts (the light
//! set, the vertex lighting modes, the player lighting, the vertex pre-lighting
//! and the map point lights) are not ported yet. The TUs this module
//! receives are listed under `bt_render::lighting` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod animator;
pub mod light_list;
pub mod map_lights;
