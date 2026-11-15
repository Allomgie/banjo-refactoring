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
//! - [`markers`]: the marker pool (`core2/1EC4CC0.c`, in part): allocation,
//!   release, the running number, the marker's setters, its prop in the cube
//!   grid and its position.
//! - [`props`]: the props of the cube grid, as far as markers need them
//!   (provisional for wave 4a's group 2).
//! - [`world`]: the framework's state and what it needs from the rest of the
//!   game.
//!
//! The other TUs this module receives are listed under
//! `bt_game::actors::framework` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod array;
pub mod components;
pub mod flags;
pub mod kind;
pub mod manager;
pub mod markers;
pub mod messages;
pub mod props;
pub mod world;

pub use array::{Actor, ActorCursor, ActorIndex, Actors};
pub use kind::{ActorInfo, KindRef};
pub use markers::{HandlersRef, Marker, MarkerId, MarkerPacked, MarkerStamp, Markers};
pub use messages::{Message, MessageReplies, ReplyRef};
pub use world::{ActorWorld, Framework};
