//! The places of the content's tables of collision handlers in the registry (5-0 Q-5-6 (a)).
//!
//! A descriptor names its marker's handlers by a getter, which the port keeps as a
//! [`HandlersRef`]: a place in the registry of `bt_game`, which hands out the table the content
//! exposes as a function (`MarkerHandlers<W>`). The content names each place here; `bt_game`
//! registers the tables at these places. Places 0 to 5 are the framework's and the combat's
//! (`markers::HandlersRef`, `combat`).

use bt_game_core::actors::framework::markers::HandlersRef;

/// The switch library's toggle table (`chswitch_entrypoint_0`, `D_80800DB0_chswitch`): an attack
/// or a shot toggles the switch, a hit is the standard one.
pub const SWITCH_TOGGLE: HandlersRef = HandlersRef(6);

/// The pounded switch's table (`chswitch_entrypoint_1`, `D_80800DC4_chswitch`): a touch attack
/// presses it.
pub const SWITCH_POUND: HandlersRef = HandlersRef(7);

/// The press table (`chswitch_entrypoint_2`, `D_80800DD8_chswitch`): a beak buster presses the
/// switch.
pub const SWITCH_PRESS: HandlersRef = HandlersRef(8);

/// The walker library's hit table (`sucoasterhit_entrypoint_0`, `D_80800CB0_sucoasterhit`): a
/// touch, an attack and a shot go to the walker's reactions, a hit is the walker's own.
pub const WALKER_HIT: HandlersRef = HandlersRef(9);

/// The walker library's hit table over the hillbilly's block 0
/// (`walker::hit::hit_handlers::<W, Hillbilly>`).
pub const HILLBILLY_HIT: HandlersRef = HandlersRef(10);

/// The walker library's hit table over the 2D baddy's block 0
/// (`walker::hit::hit_handlers::<W, Baddy2d>`).
pub const BADDY_2D_HIT: HandlersRef = HandlersRef(11);

/// The flyer library's hit table (`sucoasterfly_entrypoint_0`, `D_80802280_sucoasterfly`): an
/// attack and a shot go to the flyer's reactions, a hit is the flyer's own.
pub const FLYER_HIT: HandlersRef = HandlersRef(12);

/// The same table over the fire imp's own block (`sucoasterfly_entrypoint_0` in the fire imp's
/// descriptor, `D_808001F8_chfireimp`).
pub const FIRE_IMP_HIT: HandlersRef = HandlersRef(13);
