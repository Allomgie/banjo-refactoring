//! The actor kit: the helpers the kinds of wave 5 call (`su/baddie/*.c`,
//! `su/chase.c` and the entry points the mapping gives to
//! `bt_game::actors::framework::kit`), as free functions over the world and
//! the actor's index (INTERFACE §5.2, §4.6).
//!
//! One file per original TU, filled by the plan named in each module's
//! documentation. Step K0-D created the files and declared the kit's
//! state types.

pub mod audio;
pub mod bounce;
pub mod chase;
pub mod custom_hits;
pub mod draw_2_5d;
pub mod fade;
pub mod find;
pub mod item_exchange;
pub mod joy;
pub mod link;
pub mod marker;
pub mod multi;
pub mod palette;
pub mod probe;
pub mod route;
pub mod section;
pub mod skeleton;
pub mod store;
pub mod stun_fx;
pub mod talk;
pub mod util;
pub mod volume;
pub mod zone;
