//! Particle emitters, the emitter script interpreter, particle drawing and
//! the weather of the core.
//!
//! The submodules are the parts of the original:
//!
//! | Module | Ported from |
//! |---|---|
//! | [`emitter`] | `core2/1E93440.c` without the interpreter: the emitter, spawning, the setters |
//! | [`script`] | `core2/1E93440.c`: the script interpreter and its wrappers |
//! | [`manager`] | `core2/1E8DFA0.c`: the list of emitters, the update, the draw passes |
//! | [`shared_emitters`] | `core2/1E8EFC0.c`, the slot functions of `core2/1E8DCD0.c` and `core2/1E8F430.c` |
//! | [`draw`] | `core2/1E95650.c`: drawing the particles |
//! | [`falling_weather`] | `core2/1E91790.c`: the falling weather of the core |
//! | [`weather`] | `core2/1E8F430.c`: the weather dispatcher |
//! | [`flame`] | `overlays/su/flamefx.c`: the flame component of an actor |
//! | [`weather::leaves`], [`weather::rain`] | `overlays/fx/leaves.c` and `overlays/fx/rain.c`: the two weather overlays |
//!
//! The dispatcher reaches the weather overlays through
//! [`weather::WeatherOverlays`]; the overlay modules hold their functions.
//!
//! The submodules' docs say what each ports, which original global became
//! which field, and the equivalence decisions.

pub mod draw;
pub mod emitter;
pub mod falling_weather;
pub mod flame;
pub mod manager;
pub mod script;
pub mod shared_emitters;
pub mod weather;
