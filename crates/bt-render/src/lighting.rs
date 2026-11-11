//! Light sets, directional, point and additive lights, environment-map
//! coordinates and the floor tint.
//!
//! Ported so far: the light list ([`light_list`], from `core2/1EA1DA0.c`),
//! the map's light set-up ([`map_lights`], `overlays/gc/lightsDll.c`), the
//! light animator ([`animator`], `overlays/su/lights.c`), and, in part 3, the
//! light set ([`light_set`], `core2/1E8CC00.c`), the vertex lighting modes of
//! the model renderer ([`directional`], `core2/1EE7960.c`; [`point_lights`],
//! `core2/1EE8100.c` and `overlays/tr/angler.c`; [`glow`],
//! `core2/1EE8B70.c`; [`environment_map`], `core2/1EE8860.c`) and the
//! player's lighting ([`player`], `core2/1E7B250.c` and `core2/1E7BAB0.c`),
//! with [`model_target`] for what the modes read of the model. The map point
//! lights and the vertex pre-lighting are not ported yet. The TUs this module
//! receives are listed under `bt_render::lighting` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod animator;
pub mod directional;
pub mod environment_map;
pub mod glow;
pub mod light_list;
pub mod light_set;
pub mod map_lights;
pub mod model_target;
pub mod player;
pub mod point_lights;
