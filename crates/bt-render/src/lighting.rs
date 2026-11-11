//! Light sets, directional, point and additive lights, environment-map
//! coordinates and the floor tint.
//!
//! Ported so far: the light list ([`light_list`], from `core2/1EA1DA0.c`). The
//! other parts (the light set, the animator, the vertex lighting modes, the
//! player lighting and the map lights) are not ported yet. The TUs this module
//! receives are listed under `bt_render::lighting` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod light_list;
