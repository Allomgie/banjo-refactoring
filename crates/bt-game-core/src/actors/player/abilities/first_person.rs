//! The first-person control (`FirstPerson`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/first_person.md` fills it in. Step K0-c ports
//! the five level-0 reads and writes of the block: [`FirstPerson::look_scale`]
//! (`bafpctrl_entrypoint_3`), [`FirstPerson::mode`] (`bafpctrl_entrypoint_4`),
//! [`FirstPerson::is_aiming_eggs`] (`bafpctrl_entrypoint_5`), [`FirstPerson::set_follows_body`]
//! (`bafpctrl_entrypoint_9`) and [`FirstPerson::set_options`] (`bafpctrl_entrypoint_11`).
//!
//! Equivalence decisions:
//! - `bafpctrl_entrypoint_3` is a K&R function without a `return`: the mapped value stays in the
//!   float result register and the callers use it, so the port returns it.
//! - The sounds of the view's changes are four records of the overlay's data (`D_808010A0` to
//!   `D_808010D0`): the world plays them by name ([`FirstPersonSound`]).
//! - The view is read as a byte and compared with 2; the port's view is the enum of its three
//!   values, so the oracle draws those.

use crate::actors::framework::world::DeferredWorld;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::abilities::eggs::aim::{enter_egg_aim, leave_egg_aim, update_egg_aim};
use crate::actors::player::abilities::eggs::common::EggLaunchBounds;
use crate::actors::player::abilities::eggs::cursor::EggCursorMode;
use crate::actors::player::{
    AbilityId, ControlLock, EggKind, FirstPersonMode, MediumClass, OptionalComponent, PlayerFlagId,
    PlayerSlot, PlayersState, StateClass,
};
use crate::subsystems::camera::FirstPersonState;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::spatial::look_rotation;
use bt_core::math::trig::tan_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;

/// U3 T1. +0x90 (0x1C bytes).
#[derive(Default)]
pub struct FirstPerson {
    pub options: FirstPersonOptions,
    pub fixed_angles: Vec3,
    pub mode: FirstPersonMode,
    pub follows_body: u8,
    pub eggs_blocked: u8,
    pub allowed: u8,
    pub view: FirstPersonView,
    pub aim_armed: bool,
    pub aim_entered: u8,
    pub field_of_view: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FirstPersonOptions(pub u32);

impl FirstPersonOptions {
    /// The camera takes the stored angles.
    pub const FIXED_ANGLES: Self = Self(1);
    /// The exit button does nothing.
    pub const NO_EXIT: Self = Self(2);
    /// The egg aim cannot be started.
    pub const NO_AIM: Self = Self(4);
    /// The view opens without its sound and at once.
    pub const QUIET: Self = Self(8);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FirstPersonView {
    #[default]
    None = 0,
    Look = 1,
    EggAim = 2,
}

impl FirstPerson {
    /// How fast the view turns with the stick: the field of view from 10 to 40 mapped to 0.2 to 1.
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_3")]
    pub fn look_scale(&self) -> f32 {
        remap_clamped(self.field_of_view, 10.0, 40.0, 0.2, 1.0)
    }

    /// The control's mode (1 off, 2 available, 3 active).
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_4")]
    pub fn mode(&self) -> FirstPersonMode {
        self.mode
    }

    /// Whether the view is the egg aim.
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_5")]
    pub fn is_aiming_eggs(&self) -> bool {
        self.view == FirstPersonView::EggAim
    }

    /// Stores the byte that says the body follows the view.
    #[doc(alias = "bafpctrl_entrypoint_9")]
    pub fn set_follows_body(&mut self, follows: u8) {
        self.follows_body = follows;
    }

    /// Sets the mask's bits of the options, or clears them.
    #[doc(alias = "bafpctrl_entrypoint_11")]
    pub fn set_options(&mut self, mask: u32, on: bool) {
        if on {
            self.options.0 |= mask;
        } else {
            self.options.0 &= !mask;
        }
    }
}

/// The flag that asks the egg aim to open at once (`BA_FLAG_0x24`).
const FLAG_AIM_REQUESTED: PlayerFlagId = PlayerFlagId(0x24);
/// The flag of the view that looks at a drone's point.
const FLAG_DRONE_VIEW: PlayerFlagId = PlayerFlagId(0x25);
/// The flag that freezes the zoom and the look.
const FLAG_VIEW_FROZEN: PlayerFlagId = PlayerFlagId(0x2E);
/// The flag that fixes the zoom.
const FLAG_ZOOM_FIXED: PlayerFlagId = PlayerFlagId(0x3A);
/// The ability that zooms the first-person view.
const ABILITY_ZOOM: AbilityId = AbilityId(0x2B);
/// The ability to aim eggs on land.
const ABILITY_AIM_LAND: AbilityId = AbilityId(0x16);
/// The ability to aim eggs in flight.
const ABILITY_AIM_FLY: AbilityId = AbilityId(0x1B);
/// The ability to aim eggs under water.
const ABILITY_AIM_DIVE: AbilityId = AbilityId(0x1F);
/// The widest field of view the zoom button gives.
const FIELD_OF_VIEW_WIDE: f32 = 40.0;
/// The narrowest field of view the zoom button gives.
const FIELD_OF_VIEW_NARROW: f32 = 5.21;
/// What a press of the zoom button changes the field of view by.
const FIELD_OF_VIEW_STEP: f32 = 1.5;
/// How far in front of the head the eye is.
const EYE_FORWARD: f32 = 5.0;

impl FirstPersonMode {
    /// 0: the mode before the first set.
    pub const UNSET: Self = Self(0);
    /// 1: off.
    pub const OFF: Self = Self(1);
    /// 2: available.
    pub const AVAILABLE: Self = Self(2);
    /// 3: active.
    pub const ACTIVE: Self = Self(3);
}

/// The control's mode.
fn mode_of(world: &impl PlayersState, player: PlayerSlot) -> FirstPersonMode {
    world.player(player).first_person.mode
}

/// A player's dynamic camera as `func_800A4CA8` hands it out (the original asks once and uses it
/// for several calls in the egg aim's camera turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraRef(pub u32);

/// The records of the overlay's data that the view's changes play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstPersonSound {
    /// `D_808010A0`: the view opens.
    Enter,
    /// `D_808010B0`: the view closes.
    Leave,
    /// `D_808010C0`: the egg aim opens.
    AimEnter,
    /// `D_808010D0`: the egg aim closes.
    AimLeave,
}

/// What the first-person control, the egg aim, the cursor, the firing and the spawn ask of the
/// camera, the sounds and the other parts of the player, one method per original callee
/// (R-lower, form 2). The player is the argument of every method that asks about one.
pub trait FirstPersonServices {
    /// `bakey_pressed`. Whether the button went down in this frame.
    fn pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_held`. Whether the button is down.
    fn held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800C6E38`. Whether the ability is learned.
    fn knows_ability(&mut self, ability: AbilityId) -> bool;
    /// `func_8009E71C`. Whether the player's state is of the class.
    fn state_class_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_8009E674` with the trait 2: whether the player's state has the water trait.
    fn in_water_state(&mut self, player: PlayerSlot) -> bool;
    /// `player_inWater`. Whether the player is below the surface.
    fn player_in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DF8C`. Whether the player is about to land from the height.
    fn about_to_land(&mut self, player: PlayerSlot, height: i32) -> bool;
    /// `func_8009CC68`. The player's top control lock.
    fn control_lock_top(&mut self, player: PlayerSlot) -> ControlLock;
    /// `func_800F6774`. Whether nothing keeps the player from interacting.
    fn interaction_allowed(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F3BD0` with the anchor 5: the player's head.
    fn head_anchor(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8008FD48` = 1: whether the main player is Banjo and Kazooie.
    fn main_is_banjo_kazooie(&mut self) -> bool;
    /// `func_8008FF94`: the main player's medium (ground, air or water).
    fn main_medium_class(&mut self) -> MediumClass;
    /// `func_80099A7C`. The point the player's interrupt carries.
    fn interrupt_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `_badrone_entrypoint_33`. Sets the point the drone looks at.
    fn set_drone_look_point(&mut self, player: PlayerSlot, point: &Vec3);
    /// `func_800A3544`. Sets the byte that says the first person came by an interrupt.
    fn set_first_person_by_interrupt(&mut self, player: PlayerSlot, value: i32);
    /// `func_8009337C`. Sets whether the model is shown in the player's own view.
    fn set_shown_in_own_view(&mut self, player: PlayerSlot, shown: i32);
    /// `_ncba1p_entrypoint_10` of `func_800A4CA8`: the first-person state of the player's camera.
    fn camera_state(&mut self, player: PlayerSlot) -> FirstPersonState;
    /// `func_800A4CA8`: the player's dynamic camera.
    fn camera_of(&mut self, player: PlayerSlot) -> CameraRef;
    /// `_ncba1p_entrypoint_8`: the angles of a first-person camera.
    fn camera_angles_of(&mut self, camera: CameraRef) -> Vec3;
    /// `_ncba1p_entrypoint_7`: turns a first-person camera.
    fn set_camera_angles_of(&mut self, camera: CameraRef, angles: &Vec3);
    /// `_ncba1p_entrypoint_8` of `func_800A4CA8`: the angles of the player's first-person camera.
    fn camera_angles(&mut self, player: PlayerSlot) -> Vec3 {
        let camera = self.camera_of(player);
        self.camera_angles_of(camera)
    }
    /// `_ncba1p_entrypoint_7` of `func_800A4CA8`: turns the player's first-person camera.
    fn set_camera_angles(&mut self, player: PlayerSlot, angles: &Vec3) {
        let camera = self.camera_of(player);
        self.set_camera_angles_of(camera, angles);
    }
    /// The same call as [`set_camera_angles`](Self::set_camera_angles), where the original hands the player's
    /// own stored fixed angles by address (`func_80800880_bafpctrl`) and not a local copy.
    fn set_camera_angles_to_fixed(&mut self, player: PlayerSlot, angles: &Vec3) {
        self.set_camera_angles(player, angles);
    }
    /// `_ncba1p_entrypoint_6` of `func_800A4CA8`: puts the player's first-person camera.
    fn set_camera_position(&mut self, player: PlayerSlot, position: &Vec3);
    /// `_ncba1p_entrypoint_11` of `func_800A4CA8`: the camera's blend (the float at +0x48).
    fn camera_blend(&mut self, player: PlayerSlot) -> f32;
    /// `_ncba1p_entrypoint_12` of `func_800A4CA8`: sets the camera's blend.
    fn set_camera_blend(&mut self, player: PlayerSlot, blend: f32);
    /// `func_80110BF0` of `func_800A4CA8`: the camera enters the first person.
    fn enter_camera_view(&mut self, player: PlayerSlot);
    /// `func_80110C2C` of `func_800A4CA8`: the camera leaves the first person.
    fn leave_camera_view(&mut self, player: PlayerSlot);
    /// `func_800C51A4` of `func_800A4C68`: sets the zoom of the player's pane.
    fn set_pane_zoom(&mut self, player: PlayerSlot, zoom: f32);
    /// `_bsdronelook_entrypoint_2`: clamps a look pitch.
    fn clamp_look_pitch(&mut self, pitch: f32) -> f32;
    /// `func_8010D930` with the pool 0xC and no position: plays one of the view's records.
    fn play_view_sound(&mut self, territory: bool, sound: FirstPersonSound);
    /// `func_800A4EC8`: the player's camera leaves its first-person control.
    fn release_player_camera_view(&mut self, player: PlayerSlot);
    /// `_plcamera_entrypoint_0`: resets the player's camera.
    fn reset_player_camera_from_view(&mut self, player: PlayerSlot);
    /// `func_800A89F8`: the pane that is being drawn.
    fn current_pane(&mut self) -> i32;
    /// `func_800A4C68`: the pane of the player's view.
    fn pane_of(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A9C98`: whether the cursor's drawing is suppressed.
    fn cursor_hidden(&mut self) -> bool;
    /// `func_800E253C`, `func_800E257C`, `func_800E2434`, `func_800E24CC`, `func_800A7180`,
    /// `func_800D674C` and `func_800E30E0`: draws the cursor's sprite (asset 0x64E) with the
    /// scale and alpha at the screen position in quarter pixels.
    fn draw_cursor_sprite(&mut self, scale: f32, alpha: i32, x: i32, y: i32);
    /// `func_800C5008` of `func_800A4C68`: a screen point scaled to the viewport.
    fn scale_to_viewport(&mut self, player: PlayerSlot, x: f32, y: f32) -> (f32, f32);
    /// `func_800C4E58` of `func_800A4C68`: a viewport point (with its depth) in the world.
    fn unproject_to_world(&mut self, player: PlayerSlot, point: &Vec3) -> Vec3;
    /// `func_800A4CE8`: where the player's camera is.
    fn view_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800C6DA0`: counts the use of an ability.
    fn use_ability(&mut self, ability: AbilityId);
    /// `func_80094510`: the egg kind the player has selected.
    fn selected_egg(&mut self, player: PlayerSlot) -> EggKind;
    /// `func_800944F8`: whether the kind fires rapidly (the shot table's second byte; the
    /// original hands it out as an `int`).
    fn egg_rapid(&mut self, player: PlayerSlot, kind: EggKind) -> i32;
    /// `func_800944E0`: the size of the kind's burst (the first byte of the shot table's row; the
    /// original hands it out as an `int`).
    fn egg_burst(&mut self, player: PlayerSlot, kind: EggKind) -> i32;
    /// `func_80094B14`: whether an egg may be fired.
    fn egg_can_fire(&mut self, player: PlayerSlot) -> bool;
    /// `func_80094AB4`: shows the counter of the selected egg kind.
    fn show_egg_count(&mut self, player: PlayerSlot);
    /// `func_80094C0C`: spends an egg of the kind.
    fn spend_egg_of(&mut self, player: PlayerSlot, kind: EggKind);
    /// `func_800947EC`: sets or clears bits of the egg selection's options.
    fn set_egg_option(&mut self, player: PlayerSlot, option: EggOptions, on: bool);
    /// `_bababykaz_entrypoint_13`: prepares the clockwork Kazooie's launch.
    fn prepare_clockwork(&mut self, player: PlayerSlot);
    /// `func_8009DAAC`: splits a sound id into the sound and its flag bits and adjusts the pitch.
    fn split_sound_flags(&mut self, sound: i32, pitch: f32) -> (i32, f32);
    /// `func_800C4B64`, `func_800C4B70`, `func_800C4B7C` and `func_8010D930`: plays an egg's
    /// sound at a point, in a pool, with the volume, the pitch and the sound id.
    fn play_egg_sound(&mut self, pool: i32, position: &Vec3, volume: i32, pitch: f32, sound: i32);
}

/// The worlds the first-person control and the egg aim need.
pub trait FirstPersonBounds: EggLaunchBounds + DeferredWorld + FirstPersonServices {}

impl<W> FirstPersonBounds for W where W: EggLaunchBounds + DeferredWorld + FirstPersonServices {}

impl FirstPerson {
    /// Whether the body follows the view (`bafpctrl_entrypoint_1`).
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_1")]
    pub fn follows_body(&self) -> u8 {
        self.follows_body
    }

    /// Whether the eggs are blocked (`bafpctrl_entrypoint_2`).
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_2")]
    pub fn eggs_blocked(&self) -> u8 {
        self.eggs_blocked
    }

    /// Whether the control is allowed (`bafpctrl_entrypoint_6`).
    #[must_use]
    #[doc(alias = "bafpctrl_entrypoint_6")]
    pub fn allowed(&self) -> u8 {
        self.allowed
    }

    /// Stores the byte that blocks the eggs.
    #[doc(alias = "bafpctrl_entrypoint_10")]
    pub fn set_eggs_blocked(&mut self, blocked: u8) {
        self.eggs_blocked = blocked;
    }

    /// Stores the angles the camera has while the options say `FIXED_ANGLES`. The original is
    /// declared with an `int` result and no `return`; its copy's source is the caller's second
    /// argument.
    #[doc(alias = "bafpctrl_entrypoint_12")]
    #[doc(alias = "func_800F81D4")]
    pub fn set_fixed_angles(&mut self, angles: &Vec3) {
        self.fixed_angles = *angles;
    }
}

/// Whether the player asks to leave the view: the exit button while allowed and not forbidden, or
/// the main player's change of medium, or (on land, when the player is not about to land) that the
/// control is off (`func_80800008_bafpctrl`).
#[doc(alias = "func_80800008_bafpctrl")]
pub fn wants_exit<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    if world.pressed(player, ControllerButton::CUp)
        && world.player(player).first_person.allowed() != 0
        && world.player(player).first_person.options.0 & FirstPersonOptions::NO_EXIT.0 == 0
    {
        return true;
    }
    if world.player_in_water(player) {
        if world.main_is_banjo_kazooie() && world.main_medium_class() == MediumClass::GROUND {
            return true;
        }
    } else if !world.about_to_land(player, 0x19) && mode_of(world, player) == FirstPersonMode::OFF {
        return true;
    }
    false
}

/// Stores the field of view and applies the zoom to the player's pane
/// (`func_808000DC_bafpctrl`).
#[doc(alias = "func_808000DC_bafpctrl")]
pub fn set_field_of_view<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    zoom: f32,
    fov: f32,
) {
    world.player_mut(player).first_person.field_of_view = fov;
    world.set_pane_zoom(player, zoom);
}

/// The button zoom of the field of view, from 5.21 to 40 degrees (`func_80800114_bafpctrl`).
#[doc(alias = "func_80800114_bafpctrl")]
pub fn update_zoom<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).flags.get(FLAG_ZOOM_FIXED) != 0 {
        return;
    }
    if world.player(player).flags.get(FLAG_VIEW_FROZEN) != 0 || !world.knows_ability(ABILITY_ZOOM) {
        return;
    }
    let mut fov = world.player(player).first_person.field_of_view;
    if world.held(player, ControllerButton::CLeft) && fov < FIELD_OF_VIEW_WIDE {
        fov += FIELD_OF_VIEW_STEP;
    }
    if world.held(player, ControllerButton::CRight) && FIELD_OF_VIEW_NARROW < fov {
        fov -= FIELD_OF_VIEW_STEP;
    }
    set_field_of_view(world, player, 0.363_970_22 / tan_degrees(fov * 0.5), fov);
}

/// Turns the camera to the body's pitch and roll and the yaw it turns to
/// (`func_8080022C_bafpctrl`).
#[doc(alias = "func_8080022C_bafpctrl")]
pub fn follow_body<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let mut rotation = block.rotation();
    rotation.x = -block.pitch.get();
    rotation.y = block.yaw.ideal() + 180.0;
    rotation.z = -block.roll.get();
    world.set_camera_angles(player, &rotation);
}

/// Looks with the stick, the pitch clamped, and turns the body's ideal yaw to the camera's
/// (`func_808002A4_bafpctrl`).
#[doc(alias = "func_808002A4_bafpctrl")]
pub fn look_with_stick<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.camera_state(player) == FirstPersonState(2) {
        let mut rotation = world.camera_angles(player);
        if world.player(player).flags.get(FLAG_DRONE_VIEW) == 0 {
            let dt = world.frame_time().delta();
            let block = world.player(player);
            let turn_rate = block.first_person.look_scale() * 90.0;
            rotation.x -= block.stick.y() * turn_rate * dt;
            rotation.y -= block.stick.x() * turn_rate * dt;
            rotation.z = 0.0;
            rotation.x = world.clamp_look_pitch(rotation.x);
        }
        world.set_camera_angles(player, &rotation);
        world.player_mut(player).yaw.set_ideal(rotation.y + 180.0);
    }
}

/// Turns the body's ideal yaw to the camera's (`func_808003BC_bafpctrl`).
#[doc(alias = "func_808003BC_bafpctrl")]
pub fn face_camera<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.camera_state(player) == FirstPersonState(2) {
        let rotation = world.camera_angles(player);
        world.player_mut(player).yaw.set_ideal(rotation.y + 180.0);
    }
}

/// Changes the view (look or egg aim) and what goes with it (`func_80800424_bafpctrl`).
#[doc(alias = "func_80800424_bafpctrl")]
pub fn set_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot, view: FirstPersonView) {
    let previous = world.player(player).first_person.view;
    match previous {
        FirstPersonView::None => world.player_mut(player).first_person.aim_entered = 0,
        FirstPersonView::EggAim => {
            if view == FirstPersonView::Look {
                let underwater = world.in_water_state(player);
                world.play_view_sound(underwater, FirstPersonSound::AimLeave);
            }
            leave_egg_aim(world, player);
        }
        FirstPersonView::Look => {}
    }
    world.player_mut(player).first_person.view = view;
    match view {
        FirstPersonView::EggAim => {
            if world.player(player).first_person.aim_entered != 0 {
                let underwater = world.in_water_state(player);
                world.play_view_sound(underwater, FirstPersonSound::AimEnter);
            } else {
                world.player_mut(player).first_person.aim_entered += 1;
            }
            enter_egg_aim(world, player);
        }
        FirstPersonView::Look => {
            let flying = world.state_class_is(player, StateClass::FLY);
            let diving = world.state_class_is(player, StateClass::DIVE);
            let neither = !flying && !diving;
            let aim_fly = world.knows_ability(ABILITY_AIM_FLY);
            let aim_dive = world.knows_ability(ABILITY_AIM_DIVE);
            let aim_land = world.knows_ability(ABILITY_AIM_LAND);
            let allowed = (flying && aim_fly) || (diving && aim_dive) || (neither && aim_land);
            let block = &mut world.player_mut(player).first_person;
            block.aim_armed = previous == FirstPersonView::None
                && allowed
                && block.options.0 & FirstPersonOptions::NO_AIM.0 == 0;
        }
        FirstPersonView::None => {}
    }
}

/// Where the eye is: the head's anchor, moved on along the yaw (`func_808005FC_bafpctrl`; the
/// original fills a vector it is given, the port returns it).
#[doc(alias = "func_808005FC_bafpctrl")]
pub fn eye_point<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let mut point = world.head_anchor(player);
    let mut forward = Vec3::ZERO;
    vec3::set_xz_direction(&mut forward, world.player(player).yaw.get(), EYE_FORWARD);
    vec3::add_assign(&mut point, &forward);
    point
}

/// Leaves the view (`func_8080064C_bafpctrl`).
#[doc(alias = "func_8080064C_bafpctrl")]
pub fn leave_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.control_lock_top(player) == ControlLock::NONE {
        let underwater = world.in_water_state(player);
        world.play_view_sound(underwater, FirstPersonSound::Leave);
    }
    world.leave_camera_view(player);
    let flags = &mut world.player_mut(player).flags;
    flags.clear(FLAG_AIM_REQUESTED);
    flags.clear(FLAG_DRONE_VIEW);
    flags.clear(FLAG_VIEW_FROZEN);
    flags.clear(PlayerFlagId::FIRST_PERSON_VIEW);
    flags.clear(FLAG_ZOOM_FIXED);
    set_view(world, player, FirstPersonView::None);
    set_field_of_view(world, player, 1.0, FIELD_OF_VIEW_WIDE);
}

/// Enters the view (`func_80800704_bafpctrl`).
#[doc(alias = "func_80800704_bafpctrl")]
pub fn enter_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let quiet = world.player(player).first_person.options.0 & FirstPersonOptions::QUIET.0 != 0;
    if !quiet {
        let underwater = world.in_water_state(player);
        world.play_view_sound(underwater, FirstPersonSound::Enter);
    }
    world.enter_camera_view(player);
    let position = eye_point(world, player);
    world.set_camera_position(player, &position);
    let mut rotation = Vec3::ZERO;
    if world.player(player).flags.get(FLAG_DRONE_VIEW) != 0 {
        let target = world.interrupt_position(player);
        world.set_drone_look_point(player, &target);
        look_rotation(&mut rotation, &target, &position);
    } else {
        rotation = world.player(player).rotation();
        rotation.x = 0.0;
        rotation.z = 0.0;
        rotation.y += 180.0;
    }
    world.set_camera_angles(player, &rotation);
    world.player_mut(player).yaw.set_ideal(180.0 + rotation.y);
    if world.player(player).first_person.options.0 & FirstPersonOptions::QUIET.0 != 0 {
        world.player_mut(player).yaw.apply_ideal();
        world.set_camera_blend(player, 0.01);
    }
    let block = world.player_mut(player);
    block.flags.set(PlayerFlagId::FIRST_PERSON_VIEW);
    block.first_person.view = FirstPersonView::None;
    set_view(world, player, FirstPersonView::Look);
}

/// With the option `FIXED_ANGLES`, hands the stored angles to the camera (`func_80800880_bafpctrl`;
/// the original also passes the player as a third argument, which the callee ignores).
#[doc(alias = "func_80800880_bafpctrl")]
pub fn apply_fixed_angles<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let block = &world.player(player).first_person;
    if block.options.0 & FirstPersonOptions::FIXED_ANGLES.0 != 0 {
        let angles = block.fixed_angles;
        world.set_camera_angles_to_fixed(player, &angles);
    }
}

/// Puts the camera at the eye (`func_808008CC_bafpctrl`).
#[doc(alias = "func_808008CC_bafpctrl")]
pub fn place_camera<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let position = eye_point(world, player);
    world.set_camera_position(player, &position);
}

/// Whether the player asks for the egg aim: the button, the ability, the control allowed and the
/// option `NO_AIM` clear (`func_80800904_bafpctrl`).
#[doc(alias = "func_80800904_bafpctrl")]
pub fn wants_aim<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.pressed(player, ControllerButton::CDown)
        && world.knows_ability(ABILITY_AIM_LAND)
        && world.player(player).first_person.allowed() != 0
        && world.player(player).first_person.options.0 & FirstPersonOptions::NO_AIM.0 == 0
}

/// Whether the player asks for the view: the button, the control allowed, the player able to
/// interact and the camera not in its state 3 (`func_80800E30_bafpctrl`).
#[doc(alias = "func_80800E30_bafpctrl")]
pub fn wants_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.pressed(player, ControllerButton::CUp)
        && world.player(player).first_person.allowed() != 0
        && world.interaction_allowed(player)
        && world.camera_state(player) != FirstPersonState(3)
}

/// The update of the look view; whether the view ends.
fn update_look<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let mut result = false;
    if wants_aim(world, player) || world.player(player).flags.get(FLAG_AIM_REQUESTED) != 0 {
        world.player_mut(player).first_person.aim_armed = true;
    }
    if world.player(player).first_person.aim_armed
        && world.player(player).egg_cursor.mode == EggCursorMode::Idle
        && world.camera_blend(player) < 0.25
    {
        set_view(world, player, FirstPersonView::EggAim);
    } else if wants_exit(world, player) && world.camera_state(player) == FirstPersonState(2) {
        result = true;
    } else if world.player(player).first_person.allowed() != 0 {
        if world.player(player).first_person.follows_body() != 0 {
            follow_body(world, player);
        } else {
            look_with_stick(world, player);
        }
        apply_fixed_angles(world, player);
        place_camera(world, player);
    }
    result
}

/// The update of the egg-aim view; whether the view ends.
fn update_aim_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let mut result = false;
    world.show_egg_count(player);
    if wants_aim(world, player) && world.player(player).egg_cursor.mode == EggCursorMode::Aiming {
        if world.player(player).flags.get(FLAG_AIM_REQUESTED) != 0 {
            result = true;
        } else {
            set_view(world, player, FirstPersonView::Look);
        }
    } else if wants_exit(world, player) {
        result = true;
    } else if world.player(player).first_person.allowed() != 0 {
        if world.player(player).first_person.follows_body() != 0 {
            follow_body(world, player);
        } else {
            face_camera(world, player);
        }
        place_camera(world, player);
        apply_fixed_angles(world, player);
        update_egg_aim(world, player);
    }
    result
}

/// The frame's update of the view; whether the view ends (`func_80800970_bafpctrl`).
#[doc(alias = "func_80800970_bafpctrl")]
pub fn update_view<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let result = match world.player(player).first_person.view {
        FirstPersonView::Look => update_look(world, player),
        FirstPersonView::EggAim => update_aim_view(world, player),
        FirstPersonView::None => false,
    };
    update_zoom(world, player);
    result
}

/// Allows or forbids the control; the egg cursor's byte takes the same value
/// (`bafpctrl_entrypoint_13`).
#[doc(alias = "bafpctrl_entrypoint_13")]
pub fn allow_first_person<W: PlayersState>(world: &mut W, player: PlayerSlot, allowed: i32) {
    let block = world.player_mut(player);
    block.first_person.allowed = allowed as u8;
    block.egg_cursor.set_enabled(block.first_person.allowed);
}

/// The control's free step: nothing (`bafpctrl_entrypoint_7`).
#[doc(alias = "bafpctrl_entrypoint_7")]
pub fn free_first_person() {}

/// The control's init: mode off, no angles, no options, nothing allowed to the body or the
/// eggs, the control allowed and the field of view wide (`bafpctrl_entrypoint_8`).
#[doc(alias = "bafpctrl_entrypoint_8")]
pub fn init_first_person<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).first_person.mode = FirstPersonMode::UNSET;
    set_first_person(world, player, FirstPersonMode::OFF);
    let block = &mut world.player_mut(player).first_person;
    block.fixed_angles = Vec3::ZERO;
    block.options = FirstPersonOptions(0);
    block.set_follows_body(0);
    block.set_eggs_blocked(0);
    allow_first_person(world, player, 1);
    world.player_mut(player).first_person.field_of_view = FIELD_OF_VIEW_WIDE;
}

/// Sets the control's mode (`bafpctrl_entrypoint_14`).
#[doc(alias = "bafpctrl_entrypoint_14")]
pub fn set_first_person<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    mode: FirstPersonMode,
) {
    match mode_of(world, player) {
        FirstPersonMode::OFF => {
            if mode == FirstPersonMode::OFF {
                return;
            }
        }
        FirstPersonMode::ACTIVE => leave_view(world, player),
        _ => {}
    }
    world.player_mut(player).first_person.mode = mode;
    match mode {
        FirstPersonMode::OFF => {
            let block = world.player_mut(player);
            block.first_person.set_follows_body(0);
            block.first_person.set_eggs_blocked(0);
            block.first_person.options = FirstPersonOptions(0);
            block.switches.set(OptionalComponent::FirstPerson, 0);
        }
        FirstPersonMode::AVAILABLE => {
            world
                .player_mut(player)
                .switches
                .set(OptionalComponent::FirstPerson, 1);
        }
        FirstPersonMode::ACTIVE => {
            world
                .player_mut(player)
                .switches
                .set(OptionalComponent::FirstPerson, 1);
            enter_view(world, player);
        }
        _ => {}
    }
}

/// The component's update: the mode available starts the view when asked; the mode active ends
/// it when it says so (`bafpctrl_entrypoint_15`; in the original the case 2 falls through into
/// the case 1's `return`, which has no effect).
#[doc(alias = "bafpctrl_entrypoint_15")]
#[allow(clippy::collapsible_match)] // the test has side effects: a guard would hide them
pub fn update_first_person<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    match mode_of(world, player) {
        FirstPersonMode::AVAILABLE => {
            if wants_view(world, player) {
                set_first_person(world, player, FirstPersonMode::ACTIVE);
            }
        }
        FirstPersonMode::ACTIVE => {
            if update_view(world, player) {
                set_first_person(world, player, FirstPersonMode::AVAILABLE);
            }
        }
        _ => {}
    }
}

/// Sets the mode `mode` when the control is allowed and not active (`bafpctrl_entrypoint_16`; the
/// original passes on the second register of its caller, 3 from `bsdronelook` and 2 from
/// `baswim`).
#[doc(alias = "bafpctrl_entrypoint_16")]
pub fn first_person_on_if_allowed<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    mode: FirstPersonMode,
) {
    let block = &world.player(player).first_person;
    if block.allowed() != 0 && block.mode != FirstPersonMode::ACTIVE {
        set_first_person(world, player, mode);
    }
}

/// Turns the control off when it is allowed (`bafpctrl_entrypoint_17`).
#[doc(alias = "bafpctrl_entrypoint_17")]
pub fn first_person_off_if_allowed<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).first_person.allowed() != 0 {
        set_first_person(world, player, FirstPersonMode::OFF);
    }
}

/// Turns the control off when it is active, and lets go of the camera's view
/// (`bafpctrl_entrypoint_19`).
#[doc(alias = "bafpctrl_entrypoint_19")]
pub fn first_person_off_if_active<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if mode_of(world, player) == FirstPersonMode::ACTIVE {
        set_first_person(world, player, FirstPersonMode::OFF);
        world.set_first_person_by_interrupt(player, 0);
        world.set_shown_in_own_view(player, 1);
        world.release_player_camera_view(player);
        world.reset_player_camera_from_view(player);
    }
}

/// Switches the first person for a ride (the bee's flight and the sub): on makes the control
/// available with the body following and the eggs blocked, off turns it off
/// (`bafpctrl_entrypoint_18`; the original is declared `int` without a `return`).
#[doc(alias = "bafpctrl_entrypoint_18")]
pub fn set_first_person_ride<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot, on: bool) {
    if on {
        set_first_person(world, player, FirstPersonMode::AVAILABLE);
        let block = world.player_mut(player);
        block.first_person.set_follows_body(1);
        block.first_person.set_eggs_blocked(1);
        world.set_egg_option(player, EggOptions::NO_CYCLE, true);
        world.set_egg_option(player, EggOptions::NO_COUNT_POPUP, true);
    } else {
        set_first_person(world, player, FirstPersonMode::OFF);
        world.set_egg_option(player, EggOptions::NO_CYCLE, false);
        world.set_egg_option(player, EggOptions::NO_COUNT_POPUP, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> FirstPerson {
        FirstPerson {
            options: FirstPersonOptions(0b1010),
            fixed_angles: Vec3::ZERO,
            mode: FirstPersonMode(2),
            follows_body: 0,
            eggs_blocked: 0,
            allowed: 0,
            view: FirstPersonView::EggAim,
            aim_armed: false,
            aim_entered: 0,
            field_of_view: 25.0,
        }
    }

    #[test]
    fn the_look_scale_follows_the_field_of_view() {
        let mut block = block();
        block.field_of_view = 10.0;
        assert_eq!(block.look_scale(), 0.2);
        block.field_of_view = 40.0;
        assert_eq!(block.look_scale(), 1.0);
        block.field_of_view = 100.0;
        assert_eq!(block.look_scale(), 1.0);
    }

    #[test]
    fn the_options_are_set_and_cleared_by_mask() {
        let mut block = block();
        block.set_options(0b0101, true);
        assert_eq!(block.options.0, 0b1111);
        block.set_options(0b0011, false);
        assert_eq!(block.options.0, 0b1100);
    }

    #[test]
    fn the_small_accessors_read_and_write_their_bytes() {
        let mut block = block();
        assert_eq!(block.mode(), FirstPersonMode(2));
        assert!(block.is_aiming_eggs());
        block.view = FirstPersonView::Look;
        assert!(!block.is_aiming_eggs());
        block.set_follows_body(7);
        assert_eq!(block.follows_body, 7);
    }
}
