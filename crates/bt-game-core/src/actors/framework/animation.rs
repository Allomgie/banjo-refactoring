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
//! - [`shared`]: the shared animations of `core2/1EE73D0.c` (types).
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
//! **Not ported here: `func_80102394`.** It reads the reply pointer after
//! message 0x99, which needs `ReplyRef::AnimationTable` in `messages.rs`, a
//! shared file of stage F that the step may not edit (the coordinator adds
//! the variant on main, see the step's report).

pub mod playback;
pub mod pool;
pub mod posing;
pub mod shared;

pub use playback::{AnimationEntry, AnimationEntryFlags, AnimationIndex, SpeedDuration};
pub use pool::ActorAnimations;
pub use shared::{
    SHARED_ANIMATION_COUNT, SharedAnimation, SharedAnimationEntry, SharedAnimationSlot,
    SharedVertexMode,
};
