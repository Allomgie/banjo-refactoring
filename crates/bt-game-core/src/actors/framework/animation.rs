//! The actors' animation controllers and the shared animations
//! (`core2/1EDB4D0.c`, `1EDDA60.c`, `1EDD9C0.c`, `1EE73D0.c`): wave 4a,
//! group 1 (`animation.md`, §6).
//!
//! The unit is cut into four child modules, as the plan's §6 names them:
//!
//! - [`pool`]: the pool of controllers ([`ActorAnimations`]), a component
//!   of the actor (its id is [`AnimationId`](super::components::AnimationId)):
//!   the lookup of a controller by its id (`func_80104200`) and the
//!   acquisition of a new one (`func_80104268`);
//! - [`playback`]: a kind's animation table (entries, flags) and the actor's
//!   controller (start, set, read); of the table-driven start only the
//!   actor's freeze (`func_80102190`) is ported so far;
//! - [`posing`]: the helpers that pose vertices or bones outside the draw
//!   (`func_8010262C`);
//! - [`shared`]: the shared animations of `core2/1EE73D0.c`.
//!
//! **Ported in step K0-g1:** `func_80104200` ([`ActorAnimations::get`]),
//! `func_80104268` ([`ActorAnimations::acquire`]), `func_80102190`
//! ([`Actor::freeze_animation`](super::array::Actor::freeze_animation)) and
//! `func_8010262C` ([`posing::bone_overrides_of`]). The four accessors of
//! static blocks (`func_80104118`, `func_80104124`, `func_80104130`,
//! `func_8010413C`) are merged into the fields of
//! [`BodyState`](super::state::BodyState) and
//! [`KitState`](super::state::KitState) (INTERFACE §5.4: no function
//! survives).
//!
//! **Ported in step K1:** the controller's own helpers of the pool
//! ([`pool::acquire_animation`], [`pool::release_animation`],
//! [`pool::release_controller`], [`pool::with_controller`],
//! [`pool::update_animation`]) and the table-driven start of
//! [`playback`] (`func_80102394`, `func_80101BE0`, `func_80101F64`,
//! `func_80101FDC`, `func_80102424`, `func_80101E14`).
//!
//! **Ported in the rest step (w4a):** the pool's set-up and freeing
//! ([`ActorAnimations::init`], [`ActorAnimations::free`]), the other readers
//! and setters of the actor's controller and of a table entry
//! ([`playback`]), the vertex pose outside the draw
//! ([`posing::pose_vertices_now`]) and the shared animations ([`shared`]).
//! `func_801041C8` (the pool's defragmentation) is dropped (D-20);
//! `func_8010410C` and `func_80104148` are merged into the fields
//! [`BodyState::taxi_flight`](super::state::BodyState::taxi_flight) and
//! [`BodyState::shared_animations`](super::state::BodyState::shared_animations).

pub mod playback;
pub mod pool;
pub mod posing;
pub mod shared;

pub use playback::{AnimationEntry, AnimationEntryFlags, AnimationIndex, SpeedDuration};
pub use pool::ActorAnimations;
pub use shared::{
    SHARED_ANIMATION_COUNT, SharedAnimation, SharedAnimationEntry, SharedAnimationSlot,
    SharedAnimationTable, SharedVertexMode,
};
