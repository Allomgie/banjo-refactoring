//! The lifecycle of an actor's resources by kind flags (`core2/1EDCA30.c`):
//! wave 4a, group 1 (`model_draw.md`, §6: `acquire_resources`,
//! `release_resources`, `resources_changed` and their helpers).
//!
//! Step K0-g1 ports `func_80103930` ([`resources_changed`]); the rest is later
//! steps'.

use super::array::ActorIndex;

/// Tells the actor's resources that something changed. The original does
/// nothing (an empty function with one argument).
#[doc(alias = "func_80103930")]
pub fn resources_changed(_actor: ActorIndex) {}
