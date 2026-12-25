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

/// The left door of Klungo's arenas (`ch/klungo/doors.c`; Klungo opens and closes both).
pub const KLUNGO_DOOR_LEFT: ActorId = ActorId(0x41F);

/// The right door of Klungo's arenas (`ch/klungo/doors.c`).
pub const KLUNGO_DOOR_RIGHT: ActorId = ActorId(0x420);

/// The bubble around Klungo (`ch/klungo/forcefield.c`).
pub const KLUNGO_FORCEFIELD: ActorId = ActorId(0x421);

/// Klungo walking off after his last fight (`ch/klungo/leave.c`).
pub const KLUNGO_LEAVE: ActorId = ActorId(0x323);

/// The phial Klungo throws (`ch/klungo/phial.c`).
pub const KLUNGO_PHIAL: ActorId = ActorId(0x422);

/// The actor that keeps the sprites of the phials (`ch/klungo/phial.c`; the phial looks for it).
pub const KLUNGO_PHIAL_TRAIL: ActorId = ActorId(0x423);

/// The walking minion of Hag 1's arena (`ch/digger/ground.c`; the minions' spawner throws it).
pub const GROUND_MINION: ActorId = ActorId(0x131);

/// The shell of Hag 1's mortars (`ch/digger/bossshell.c`; Gruntilda fires it from the machine).
pub const HAG1_SHELL: ActorId = ActorId(0x4F3);

/// The bomblet of Hag 1's mortar shell (`ch/digger/bossshell.c`; the shell splits into four).
pub const HAG1_BOMBLET: ActorId = ActorId(0x4F4);

/// Mr. Patch, the inflatable boss of Witchyworld's Big Top (`ch/inflatableboss.c`; Conga sends to
/// him, the balloon bomb and the spotlights belong to him).
pub const MR_PATCH: ActorId = ActorId(0x13C);

/// The balloon bomb Mr. Patch throws (`ch/balloonbomb.c`).
pub const BALLOON_BOMB: ActorId = ActorId(0x13D);

/// The door of the Big Top's arena (`ch/inflatablebossdoor.c`; Mr. Patch and Conga send to it).
pub const MR_PATCH_ARENA_DOOR: ActorId = ActorId(0x46E);

/// The flight pad (Mr. Patch has some appear in his arena).
pub const FLIGHT_PAD: ActorId = ActorId(0x234);

/// Old King Coal (`ch/boiler/boss.c`; the furnace looks for him).
pub const OLD_KING_COAL: ActorId = ActorId(0x118);

/// The left arm Old King Coal throws (`ch/boiler/boss.c`).
pub const OLD_KING_COAL_LEFT_ARM: ActorId = ActorId(0x223);

/// The right arm Old King Coal throws (`ch/boiler/boss.c`).
pub const OLD_KING_COAL_RIGHT_ARM: ActorId = ActorId(0x224);

/// The head Old King Coal throws (`ch/boiler/boss.c`).
pub const OLD_KING_COAL_HEAD: ActorId = ActorId(0x225);

/// The lift out of Hag 1's arena (`ch/digger/bossdoor.c`; Gruntilda has it rise).
pub const HAG1_EXIT_LIFT: ActorId = ActorId(0x4F1);

/// A battery inside Hag 1's machine (`ch/digger/bossbattery.c`).
pub const HAG1_BATTERY: ActorId = ActorId(0x4F5);

/// The room inside Hag 1's machine (`ch/digger/bossinterior.c`).
pub const HAG1_INTERIOR: ActorId = ActorId(0x4F7);

/// The unseen actor above Hag 1's machine (`ch/digger/bossdeflect.c`; the machine spawns it).
pub const HAG1_FOLLOWER: ActorId = ActorId(0x4FF);

/// Lord Woo Fak Fak, the anglerfish boss of Jolly Roger's Lagoon (`ch/anglerboss.c`).
pub const LORD_WOO_FAK_FAK: ActorId = ActorId(0x45D);

/// The light at Lord Woo Fak Fak's lure (`ch/anglerboss.c`; he spawns it and sends to it).
pub const LORD_WOO_FAK_FAK_LURE: ActorId = ActorId(0x45E);

/// The flare Lord Woo Fak Fak spits (`ch/anglerboss/flare.c`).
pub const LORD_WOO_FAK_FAK_FLARE: ActorId = ActorId(0x45F);

/// The bubble Lord Woo Fak Fak blows (`ch/anglerboss/bubble.c`; he looks for those that are left).
pub const LORD_WOO_FAK_FAK_BUBBLE: ActorId = ActorId(0x460);

/// The door of Lord Woo Fak Fak's cave (he sends it the messages that open and close it).
pub const LORD_WOO_FAK_FAK_DOOR: ActorId = ActorId(0x46C);
