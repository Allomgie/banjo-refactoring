//! Buttons, input locks, the stick and the preconditions of moves.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::input` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod buttons;
pub mod conditions;
pub mod intents;
pub mod rumble;
pub mod stick;

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

/// F5. `player::input`.
pub trait PlayerInputWorld {
    /// `bakey_held`. Whether the button is down; `false` while its lock of the last frame holds.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_pressed`. Whether the button went down in this frame; `false` while locked.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_getControllerIndex`, `func_800F54F0`. The controller the player's buttons are read from.
    fn controller_of(&mut self, player: PlayerSlot) -> i32;
    /// `bakey_setControllerIndex`. Sets it.
    fn set_controller(&mut self, player: PlayerSlot, controller: i32);
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the view of the player's camera.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `bainput_should_beak_barge`, `bainput_should_enter_first_person`, `bainput_should_exit_first_person`, `bainput_should_rotate_camera_left`, `bainput_should_rotate_camera_right`. The intents two modules ask for.
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `bainput_func_80097B4C`. The R button held for nine frames or more.
    fn holds_r(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_func_80097C7C`, `bainput_func_80097D28`. The R button tapped (let go in less than `frames`, 9 or 7), while the player is noticeable and the intent 6 is off (P2-62).
    fn tapped_r(&mut self, player: PlayerSlot, frames: i32) -> bool;
    /// `func_8008D1B0`, `func_8008D370`, `func_8008D3B0`, `func_8008D568`, `func_8008D694`. Whether a move is learned and the player's state lets it start; group 2 names the moves.
    fn move_ready(&mut self, player: PlayerSlot, which: MoveCheck) -> bool;
    /// `func_8008D40C`. Whether Banjo and Kazooie can rejoin: split up, both stable and near each other, no swap running.
    fn can_rejoin(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E454`. Whether the player may move: outside a cutscene, or in a loaded map section. \[D\]
    fn may_move(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DAE8`. Whether the player faces away from the target within a tolerance (it reads the main player's yaw).
    fn faces_away_from(&mut self, player: PlayerSlot, target: &Vec3, tolerance: f32) -> bool;
    /// `func_8008DC90`. Whether the main player's pitch and yaw point at the target within a tolerance (`f32`, P2-63).
    fn aims_at(&mut self, player: PlayerSlot, target: &Vec3, tolerance: f32) -> bool;
    /// `_bamotor_entrypoint_0`, `_bamotor_entrypoint_1`, `_bamotor_entrypoint_2`, `_bamotor_entrypoint_3`. Rumble on the player's controller: one `RumbleRequest` variant per motor entry, `f32` fields named after `bt_input`'s ported functions (4c-2's T7, F19; P1-09). The one door; every caller passes the request.
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
}

/// The intents of `bainput` (completed by group 2; input.md §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    BeakBarge,
    EnterFirstPerson,
    ExitFirstPerson,
    RotateCameraLeft,
    RotateCameraRight,
    BeakBuster,
    PoopEgg,
    ShootEgg,
    FeatheryFlap,
    AirFlap,
    FlapFlip,
    Glide,
    PackWhack,
    RatATatRap,
    Dive,
    WingWhack,
    TalonTorpedo,
    TalonTrot,
    Wonderwing,
}

/// The move checks of `core2/1E66990.c` a second module asks for (named by the move;
/// conditions.md §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCheck {
    /// `func_8008D1B0` (ability 4).
    StandingPeck,
    /// `func_8008D370` (ability 8).
    FlapFlip,
    /// `func_8008D3B0` (on a flight pad, ability 9, Banjo-Kazooie or Kazooie).
    TakeOff,
    /// `func_8008D568` (ability 0x29).
    PackWhack,
    /// `func_8008D694` (ability 0xC).
    Roll,
}

/// The four requests: `bt_input::controller::Rumble`'s `request_constant`, `request`, `force`
/// and `schedule_envelope`. The motor's `s32` parameters carry the floats' bits (input.md §3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RumbleRequest {
    Constant {
        intensity: f32,
        duration: f32,
    },
    Fading {
        start: f32,
        end: f32,
        duration: f32,
    },
    Forced {
        start: f32,
        end: f32,
        duration: f32,
    },
    Envelope {
        peak: f32,
        sustain_level: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    },
}
