//! The actor array, spawning and despawning, the update and draw loop,
//! messages, component pools, markers, props, respawning, and the descriptor of
//! an actor kind (`ActorInfo`, ARCHITECTURE §4.3).
//!
//! The skeleton of stage F is being ported here; the decisions it follows
//! (storage, iteration, world access, the kind descriptor) are recorded in
//! ARCHITECTURE §4.3 and D-27. Ported so far:
//!
//! - [`array`](mod@array): the actor array (`core2/1EDFED0.c`) and the
//!   actor, with its extra data blocks (`core2/1ED8C80.c`).
//! - [`flags`]: the actor's flag words; [`components`]: the typed ids of
//!   its components.
//! - [`manager`]: the set-up, the update of each frame, deletion and
//!   removal (`core2/1ED8C80.c`).
//! - [`messages`]: messages and the reply registers (`core2/1EDA900.c`).
//! - [`kind`]: the descriptor of an actor kind and how an actor reaches it.
//! - [`mod@local`]: the kind's own state, the four blocks of an actor (wave 5's
//!   kind pattern).
//! - [`markers`]: the marker pool (`core2/1EC4CC0.c`, in part): allocation,
//!   release, the running number, the marker's setters, its prop in the cube
//!   grid and its position.
//! - [`props`]: the props of the cube grid (types; group 2 of wave 4a fills
//!   the functions).
//! - [`world`]: the framework's state and what it needs from the rest of the
//!   game.
//!
//! **Wave 4a's declarations (step K0-D).** The shared declarations of the
//! 14 plans of wave 4a are here, so that the units that follow add code to
//! existing files and never edit the module tree: the types of the actor and
//! its flag words ([`array`](mod@array), [`flags`], [`components`]), the
//! descriptor's data ([`kind`]), the shared records ([`floor`], [`respawn`],
//! [`deferred`], [`population`], [`player_sense`], [`state`],
//! [`handlers`], [`registry`]) and the service traits ([`world`]). Each
//! further module names the plan that fills it:
//!
//! - group 1, the actor's body: [`animation`], [`expression`], [`model`],
//!   [`resources`], [`metrics`], [`vertices`], [`model_draw`], [`rotation`],
//!   [`body`], [`eye_blink`], [`shadow`] and the kit's `audio`, `fade`,
//!   `palette`, `draw_2_5d`, `skeleton`, `volume` and `stun_fx`;
//! - group 2, the population: [`spawn`], [`respawn`], [`deferred`],
//!   [`population`], [`props`], [`prop_lighter`], [`registry`],
//!   [`auto_spawn`], [`snapshot`] and the kit's `store`;
//! - group 3, interaction: [`handlers`], [`draw`], [`player_sense`] and the
//!   kit's `find`, `link`, `chase`, `marker`, `zone`, `section`, `probe`,
//!   `custom_hits`, `route`, `util`, `bounce`, `multi`, `talk`,
//!   `item_exchange` and `joy`.
//!
//! The other TUs this module receives are listed under
//! `bt_game::actors::framework` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

#[cfg(test)]
#[macro_use]
mod test_stubs;

pub mod animation;
pub mod array;
pub mod auto_spawn;
pub mod body;
pub mod components;
pub mod deferred;
pub mod draw;
pub mod expression;
pub mod eye_blink;
pub mod flags;
pub mod floor;
pub mod handlers;
pub mod kind;
pub mod kit;
pub mod local;
pub mod manager;
pub mod markers;
pub mod messages;
pub mod metrics;
pub mod model;
pub mod model_draw;
pub mod player_sense;
pub mod population;
pub mod prop_lighter;
pub mod props;
pub mod registry;
pub mod resources;
pub mod respawn;
pub mod rotation;
pub mod shadow;
pub mod snapshot;
pub mod spawn;
pub mod state;
pub mod vertices;
pub mod world;

pub use array::{Actor, ActorCursor, ActorIndex, Actors};
pub use handlers::MarkerHandlers;
pub use kind::{ActorInfo, KindData, KindDataRef, KindEntry, KindPointers, KindRef, OverlayRef};
pub use local::{
    Embeds, KindBlock, KindState, KindStateBase, RawLocal, TimedFade, block, block_mut, block_part,
    block_part_mut, local, local_mut, local_part_mut, set_block,
};
pub use markers::{HandlersRef, Marker, MarkerId, MarkerPacked, MarkerStamp, Markers};
pub use messages::{Message, MessageReplies, ReplyRef};
pub use registry::{KindDataSource, KindRegistry, KindTable};
pub use world::{ActorWorld, Framework};
