//! The actor ids that kinds spawn, send to or search for (T7): one constant
//! of [`ActorId`] per kind that
//! another kind names. The name is the decompilation's where its headers have
//! one; the group that ports the first user adds the constant (§4.3 of the
//! interface plan).

use bt_game_core::actors::framework::kind::ActorId;

/// The slab door of Hailfire Peaks (`ch/lava/slab.c`; the slab's switch
/// sends it the message that opens it).
pub const SLAB_DOOR: ActorId = ActorId(0x250);

/// The switch of the slab door (`ch/lava/slabswitch.c`; row 0x246 of the table of getters, ten rows
/// before the slab door's).
pub const SLAB_SWITCH: ActorId = ActorId(0x246);

/// The left leaf of the gate to Jade Snake Grove (`ch/gate1doors.c`; the leaves look for each
/// other by their ids).
pub const JADE_SNAKE_GROVE_GATE_LEFT_LEAF: ActorId = ActorId(0x128);

/// The right leaf of the gate to Jade Snake Grove (`ch/gate1doors.c`).
pub const JADE_SNAKE_GROVE_GATE_RIGHT_LEAF: ActorId = ActorId(0x129);

/// Mingy Jongo, the Cloud Cuckooland boss disguised as Mumbo (`ch/evilmumbo.c`).
pub const MINGY_JONGO: ActorId = ActorId(0x37C);

/// Mingy Jongo's homing spell (`ch/evilmumbo.c`; he casts it from his hand).
pub const MINGY_JONGO_SPELL: ActorId = ActorId(0x37D);

/// The prop of Mingy Jongo's arena (`ch/evilmumbo.c`; he raises it once).
pub const MINGY_JONGO_ARENA_PROP: ActorId = ActorId(0x37E);

/// The flash at Mingy Jongo's hand when he casts (`ch/evilmumbo.c`).
pub const MINGY_JONGO_FLASH: ActorId = ActorId(0x380);
