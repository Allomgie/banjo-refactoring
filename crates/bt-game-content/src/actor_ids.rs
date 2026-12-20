//! The actor ids that kinds spawn, send to or search for (T7): one constant
//! of [`ActorId`] per kind that
//! another kind names. The name is the decompilation's where its headers have
//! one; the group that ports the first user adds the constant (§4.3 of the
//! interface plan).

use bt_game_core::actors::framework::kind::ActorId;

/// The slab door of Hailfire Peaks (`ch/lava/slab.c`; the slab's switch
/// sends it the message that opens it).
pub const SLAB_DOOR: ActorId = ActorId(0x250);
