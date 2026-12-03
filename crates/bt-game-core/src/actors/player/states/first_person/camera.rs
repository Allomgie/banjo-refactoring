//! `actors::player::states::first_person::camera` (TU `bs/firstp.c`): the first person's glue to
//! the camera, wave 4d's unit s5/camera. The head's pose from the player, the field of view, the
//! look view of the player's camera and the first-person camera mode's hooks.
//!
//! Provenance: the 15 functions `func_808015C0` to `func_80801A98` and `func_80809250` of
//! `overlays/bs/firstp.c`. The 8-byte jump stub of `bsfirstp_entrypoint_2` is not ported. The
//! plan's idioms hold: every function is a free function `(world, player)`; the camera's own
//! calls go through the narrow trait [`CameraServices`] (one method per original callee outside
//! the player's own blocks, each a stub of the oracle), whose implementor delegates to the
//! camera subsystem (`CameraWorld`, the player control and the first-person camera of L1). The
//! bound of the functions is [`CameraBounds`].
//!
//! Which fields became what: `D_8080A5B0`-style view data words are the character's row of
//! [`super::FirstPersonTables::view_data`] (word 0 the near plane's bits, word 1 the field of view the
//! mode starts with, word 2 the eye height); the memory's `+0x98` and `+0x9C` are
//! [`super::FirstPersonMemory::fov_target`] and [`super::FirstPersonMemory::fov`], `+0x20C` is its `pitch`.
//!
//! Equivalence decisions:
//! - The out-vectors of `func_808015C0` are results ([`view_from_player`] returns the position
//!   and the rotation, O6).
//! - `func_8080175C` calls `func_800A4C68` without an argument; the register still holds the
//!   player (checked in the assembly, \[D\]): [`snap_fov`] passes the player.
//! - `bsfirstp_entrypoint_2` hands the first word of the view data to `func_8010FD60` as the
//!   float's bits in `$a1` (the callee's second argument, a float, follows a pointer and so
//!   travels in an integer register; \[D\], assembly): [`apply_first_person_camera`] passes
//!   `f32::from_bits(word)`. It sets the limits `0, 0, 360, 360` of the dynamic camera.
//! - `func_80809250` asks for the player's dynamic camera twice (before each of the two head
//!   setters), as the original does; the stub log has two calls.
//! - Where the original passes a camera pointer that is 0 (the player has none), the stubs of
//!   the oracle would take it; the port panics (glitch candidate, L1's `require`).

use super::{FirstPersonStateBounds, character, memory, memory_mut, tables};
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::{CameraRef, FirstPersonState};
use bt_assets::anim::BoneTransform;
use bt_core::math::scalar::{abs_f32, sign_or_zero};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::split_screen::ViewHandle;

/// What the glue asks of the camera and of the rest of the game, one method per original callee
/// (each a stub of the oracle): the panes' lenses, the player's cameras and their limits, the
/// first-person camera of L1, the look view and the animation's bone samples.
pub trait CameraServices {
    /// `func_800A4C68`: the pane of the player's view.
    fn player_pane(&mut self, player: PlayerSlot) -> i32;
    /// `func_800C517C`: the base field of view of a pane, in degrees.
    fn pane_fov(&mut self, pane: i32) -> f32;
    /// `func_800C5148`: sets and applies the base field of view of a pane.
    fn set_pane_fov(&mut self, pane: i32, fov: f32);
    /// `func_800A4CA8`: the player's dynamic camera, `None` when it has none.
    fn dynamic_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_800A4C88`: the camera of the player's view slot, `None` when it has none.
    fn player_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_80111590`: the four limits of a dynamic camera.
    fn set_camera_limits(&mut self, camera: CameraRef, limits: [f32; 4]);
    /// `func_80110730`: freezes (1) or thaws (0) a dynamic camera.
    fn set_camera_frozen(&mut self, camera: CameraRef, frozen: i32);
    /// `_ncba1p_entrypoint_6`: the first-person camera's head position.
    fn set_head_position(&mut self, camera: CameraRef, position: &Vec3);
    /// `_ncba1p_entrypoint_7`: the first-person camera's head angles.
    fn set_head_angles(&mut self, camera: CameraRef, angles: &Vec3);
    /// `_ncba1p_entrypoint_2`: puts the first-person camera into state 2 and evaluates it once.
    fn begin_first_person_view(&mut self, camera: CameraRef);
    /// `_ncba1p_entrypoint_4`: the first-person camera's smoothing byte.
    fn set_first_person_smooth(&mut self, camera: CameraRef, smooth: i32);
    /// `_ncba1p_entrypoint_10`: the first-person camera's state.
    fn first_person_state(&mut self, camera: CameraRef) -> FirstPersonState;
    /// `func_8010FD60`: the near plane for one frame.
    fn set_near_once(&mut self, camera: CameraRef, near: f32);
    /// `func_8010FD38`: the lasting near override.
    fn set_near_override(&mut self, camera: CameraRef, near: f32);
    /// `func_800A5090`: the player's look view, `None` while none is open.
    fn look_view(&mut self, player: PlayerSlot) -> Option<ViewHandle>;
    /// `func_800A5004`: opens the player's look view.
    fn open_look_view(&mut self, player: PlayerSlot);
    /// `func_800A5044`: closes the player's look view.
    fn close_look_view(&mut self, player: PlayerSlot);
    /// `func_800CA6C0`: the near and far distance of a view.
    fn set_view_clip_range(&mut self, view: ViewHandle, near: f32, far: f32);
    /// `func_800A4D40`: whether the player's camera is in the dynamic mode.
    fn camera_is_dynamic(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A3404`: whether the first person was entered by an interrupt.
    fn first_person_by_interrupt(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A3544`: sets whether the first person was entered by an interrupt.
    fn set_first_person_by_interrupt(&mut self, player: PlayerSlot, value: i32);
    /// `func_800D674C` and `func_800E0050`: the transform of a bone of an animation at a time.
    fn bone_sample(&mut self, animation: i32, timer: f32, bone: i32) -> BoneTransform;
}

/// The bound of the camera glue: the family's bundle and the services.
pub trait CameraBounds: FirstPersonStateBounds + CameraServices {}

impl<W> CameraBounds for W where W: FirstPersonStateBounds + CameraServices {}

/// The view data's word of the eye height.
const EYE_HEIGHT_WORD: usize = 2;
/// The view data's word of the near plane's bits.
const NEAR_PLANE_WORD: usize = 0;
/// The view data's word of the field of view the mode starts with.
const START_FOV_WORD: usize = 1;
/// The first-person camera's state after the view began.
const FIRST_PERSON_STARTED: FirstPersonState = FirstPersonState(2);
/// The bone whose animation the dying camera follows.
const DEATH_CAMERA_BONE: i32 = 3;
/// The near and far distance of the look view (`1.0f` and `1000.0f`).
const LOOK_VIEW_NEAR: f32 = 1.0;
const LOOK_VIEW_FAR: f32 = 1000.0;

/// A float of the character's view data row (`func_80802484`).
fn view_float<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, index: usize) -> f32 {
    f32::from_bits(tables(world).view_data(character(world, player)).words[index])
}

/// The player's dynamic camera.
///
/// # Panics
///
/// When the player has none (the original passes the null on; L1's `require`, V15).
fn dynamic_camera_or_panic<W: CameraServices>(world: &mut W, player: PlayerSlot) -> CameraRef {
    world
        .dynamic_camera(player)
        .expect("first_person camera: the player has no dynamic camera")
}

/// The camera of the player's view slot.
///
/// # Panics
///
/// When the slot has none.
fn player_camera_or_panic<W: CameraServices>(world: &mut W, player: PlayerSlot) -> CameraRef {
    world
        .player_camera(player)
        .expect("first_person camera: the player has no camera")
}

/// The head's pose from the player (`func_808015C0`): the position (the player's, raised by the
/// view data's eye height) and the rotation (0, the yaw turned half way round, 0).
#[must_use]
#[doc(alias = "func_808015C0_bsfirstp")]
pub fn view_from_player<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot) -> (Vec3, Vec3) {
    let height = view_float(world, player, EYE_HEIGHT_WORD);
    let mut position = world.player(player).position.get();
    position.y += height;
    let rotation = Vec3 {
        x: 0.0,
        y: world.player(player).yaw.get() + 180.0,
        z: 0.0,
    };
    (position, rotation)
}

/// The base field of view of the player's pane (`func_80801640`).
#[doc(alias = "func_80801640_bsfirstp")]
pub fn current_fov<W: CameraServices>(world: &mut W, player: PlayerSlot) -> f32 {
    let pane = world.player_pane(player);
    world.pane_fov(pane)
}

/// Sets the field of view the first person approaches (`func_80801668`): the current value is
/// read from the pane, the target is the argument.
#[doc(alias = "func_80801668_bsfirstp")]
pub fn set_fov_target<W: CameraBounds>(world: &mut W, player: PlayerSlot, target: f32) {
    let current = current_fov(world, player);
    let memory = memory_mut(world, player);
    memory.fov = current;
    memory.fov_target = target;
}

/// Steps the field of view toward its target (`func_808016A0`): by half the gap, but at least
/// 0.5 (the rest of the gap when that is less); the pane gets the new value.
#[doc(alias = "func_808016A0_bsfirstp")]
pub fn step_fov<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let (target, mut current) = {
        let memory = memory(world, player);
        (memory.fov_target, memory.fov)
    };
    if target != current {
        let gap = target - current;
        let direction = sign_or_zero(gap);
        let distance = abs_f32(gap);
        let mut step = distance * 0.5;
        if step < 0.5 {
            step = if distance > 0.5 { 0.5 } else { distance };
        }
        current += step * direction;
        memory_mut(world, player).fov = current;
        let pane = world.player_pane(player);
        world.set_pane_fov(pane, current);
    }
}

/// Makes the field of view its target at once (`func_8080175C`).
#[doc(alias = "func_8080175C_bsfirstp")]
pub fn snap_fov<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let target = memory(world, player).fov_target;
    memory_mut(world, player).fov = target;
    let pane = world.player_pane(player);
    world.set_pane_fov(pane, target);
}

/// Puts the player's dynamic camera into the first person (`bsfirstp_entrypoint_2`): the limits,
/// the frozen byte, the head's pose, the first-person view's start (when the mode was entered by
/// an interrupt), the near plane and the field of view.
///
/// # Panics
///
/// When the player has no dynamic camera or no camera (the original passes the null on).
#[doc(alias = "bsfirstp_entrypoint_2")]
pub fn apply_first_person_camera<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let near = view_float(world, player, NEAR_PLANE_WORD);
    let start_fov = view_float(world, player, START_FOV_WORD);
    let camera = dynamic_camera_or_panic(world, player);
    world.set_camera_limits(camera, [0.0, 0.0, 360.0, 360.0]);
    world.set_camera_frozen(camera, 1);
    let (position, rotation) = view_from_player(world, player);
    world.set_head_position(camera, &position);
    world.set_head_angles(camera, &rotation);
    if world.first_person_by_interrupt(player) {
        world.begin_first_person_view(camera);
        world.set_first_person_smooth(camera, 0);
    }
    let view_camera = player_camera_or_panic(world, player);
    world.set_near_once(view_camera, near);
    set_fov_target(world, player, start_fov);
}

/// Opens the look view when none is open (`func_8080187C`): the view's range is 1 to 1000 and
/// the field of view target is the pane's current value.
///
/// # Panics
///
/// When the view just opened is not there.
#[doc(alias = "func_8080187C_bsfirstp")]
pub fn open_look<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    if world.look_view(player).is_none() {
        world.open_look_view(player);
        let view = world
            .look_view(player)
            .expect("first_person camera: the look view did not open");
        world.set_view_clip_range(view, LOOK_VIEW_NEAR, LOOK_VIEW_FAR);
        let current = current_fov(world, player);
        set_fov_target(world, player, current);
    }
}

/// Closes the look view (`func_808018E0`): the dynamic camera thaws, the near override is
/// cleared and the view closes.
///
/// # Panics
///
/// When the player has no dynamic camera or no camera.
#[doc(alias = "func_808018E0_bsfirstp")]
pub fn close_look<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let dynamic = dynamic_camera_or_panic(world, player);
    world.set_camera_frozen(dynamic, 0);
    let camera = player_camera_or_panic(world, player);
    world.set_near_override(camera, 0.0);
    world.close_look_view(player);
}

/// The camera's frame (`func_80801928`): with a look view open the head follows the player (the
/// pitch of the memory for the first angle) and the near plane is renewed; the field of view
/// steps either way.
///
/// # Panics
///
/// When the player has no dynamic camera or no camera while the look view is open.
#[doc(alias = "func_80801928_bsfirstp")]
pub fn update_camera<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    if world.look_view(player).is_some() {
        let pitch = memory(world, player).pitch;
        let (position, mut rotation) = view_from_player(world, player);
        rotation.x = pitch;
        let camera = dynamic_camera_or_panic(world, player);
        world.set_head_position(camera, &position);
        let camera = dynamic_camera_or_panic(world, player);
        world.set_head_angles(camera, &rotation);
        refresh_near(world, player);
    }
    step_fov(world, player);
}

/// Sets the near plane of the player's camera for this frame (`func_808019B0`).
///
/// # Panics
///
/// When the player has no camera.
#[doc(alias = "func_808019B0_bsfirstp")]
pub fn refresh_near<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let near = view_float(world, player, NEAR_PLANE_WORD);
    let camera = player_camera_or_panic(world, player);
    world.set_near_once(camera, near);
}

/// Renews the camera when the camera is dynamic and a look view is open (`func_808019EC`, the
/// hook of the interrupt 0x99): the near plane and the field of view.
///
/// # Panics
///
/// As [`refresh_near`].
#[doc(alias = "func_808019EC_bsfirstp")]
pub fn reapply_camera<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    if world.camera_is_dynamic(player) && world.look_view(player).is_some() {
        refresh_near(world, player);
        snap_fov(world, player);
    }
}

/// Opens the look view and puts the camera into the first person (`func_80801A34`).
///
/// # Panics
///
/// As [`open_look`] and [`apply_first_person_camera`].
#[doc(alias = "func_80801A34_bsfirstp")]
pub fn open_and_apply<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    open_look(world, player);
    apply_first_person_camera(world, player);
}

/// Forces the look (`func_80801A5C`, the hook of the interrupt 0x73): the view opens, the mode
/// counts as entered by an interrupt, the camera is applied and the field of view snaps.
///
/// # Panics
///
/// As [`open_look`] and [`apply_first_person_camera`].
#[doc(alias = "func_80801A5C_bsfirstp")]
pub fn force_look<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    open_look(world, player);
    world.set_first_person_by_interrupt(player, 1);
    apply_first_person_camera(world, player);
    snap_fov(world, player);
}

/// Whether the first-person camera has reached its head (`func_80801A98`): its state is 2.
///
/// # Panics
///
/// When the player has no dynamic camera.
#[doc(alias = "func_80801A98_bsfirstp")]
pub fn view_reached_head<W: CameraBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let camera = dynamic_camera_or_panic(world, player);
    world.first_person_state(camera) == FIRST_PERSON_STARTED
}

/// The camera of the dying states (`func_80809250`): the head follows the player, turned by the
/// bone 3 of the animation the arms play at its time.
///
/// # Panics
///
/// When the player has no dynamic camera (the original passes the null on).
#[doc(alias = "func_80809250_bsfirstp")]
pub fn apply_death_camera<W: CameraBounds>(world: &mut W, player: PlayerSlot) {
    let (timer, animation) = {
        let controller = world.player(player).animation.controller();
        (controller.animation_timer(), controller.animation_id())
    };
    let sample = world.bone_sample(animation, timer, DEATH_CAMERA_BONE);
    let height = view_float(world, player, EYE_HEIGHT_WORD);
    let mut position = world.player(player).position.get();
    position.y += height;
    let rotation = Vec3 {
        x: -sample.rotation[0],
        y: sample.rotation[1] + world.player(player).yaw.get() + 180.0,
        z: sample.rotation[2],
    };
    let camera = dynamic_camera_or_panic(world, player);
    world.set_head_position(camera, &position);
    let camera = dynamic_camera_or_panic(world, player);
    world.set_head_angles(camera, &rotation);
}

#[cfg(test)]
mod tests {
    use super::super::ViewModelData;
    use super::super::testing::{Probe, SLOT};
    use super::*;
    use crate::actors::player::PlayersState;
    use std::cell::RefCell;

    /// What the scripted services answer and what they were asked.
    #[derive(Default)]
    struct Scene {
        log: Vec<String>,
        dynamic: Option<CameraRef>,
        camera: Option<CameraRef>,
        look: Option<ViewHandle>,
        by_interrupt: bool,
        dynamic_mode: bool,
        state: i32,
        pane_fov: f32,
    }

    thread_local! {
        static SCENE: RefCell<Scene> = RefCell::new(Scene::default());
    }

    fn scene<R>(body: impl FnOnce(&mut Scene) -> R) -> R {
        SCENE.with(|cell| body(&mut cell.borrow_mut()))
    }

    fn note(entry: String) {
        scene(|scene| scene.log.push(entry));
    }

    fn log() -> Vec<String> {
        scene(|scene| std::mem::take(&mut scene.log))
    }

    impl CameraServices for Probe {
        fn player_pane(&mut self, _: PlayerSlot) -> i32 {
            note("pane".into());
            3
        }
        fn pane_fov(&mut self, pane: i32) -> f32 {
            note(format!("fov {pane}"));
            scene(|scene| scene.pane_fov)
        }
        fn set_pane_fov(&mut self, pane: i32, fov: f32) {
            note(format!("set_fov {pane} {fov}"));
        }
        fn dynamic_camera(&mut self, _: PlayerSlot) -> Option<CameraRef> {
            note("dynamic".into());
            scene(|scene| scene.dynamic)
        }
        fn player_camera(&mut self, _: PlayerSlot) -> Option<CameraRef> {
            note("camera".into());
            scene(|scene| scene.camera)
        }
        fn set_camera_limits(&mut self, camera: CameraRef, limits: [f32; 4]) {
            note(format!("limits {} {limits:?}", camera.0));
        }
        fn set_camera_frozen(&mut self, camera: CameraRef, frozen: i32) {
            note(format!("frozen {} {frozen}", camera.0));
        }
        fn set_head_position(&mut self, camera: CameraRef, position: &Vec3) {
            note(format!(
                "position {} {} {} {}",
                camera.0, position.x, position.y, position.z
            ));
        }
        fn set_head_angles(&mut self, camera: CameraRef, angles: &Vec3) {
            note(format!(
                "angles {} {} {} {}",
                camera.0, angles.x, angles.y, angles.z
            ));
        }
        fn begin_first_person_view(&mut self, camera: CameraRef) {
            note(format!("begin {}", camera.0));
        }
        fn set_first_person_smooth(&mut self, camera: CameraRef, smooth: i32) {
            note(format!("smooth {} {smooth}", camera.0));
        }
        fn first_person_state(&mut self, camera: CameraRef) -> FirstPersonState {
            note(format!("state {}", camera.0));
            FirstPersonState(scene(|scene| scene.state))
        }
        fn set_near_once(&mut self, camera: CameraRef, near: f32) {
            note(format!("near_once {} {near}", camera.0));
        }
        fn set_near_override(&mut self, camera: CameraRef, near: f32) {
            note(format!("near_override {} {near}", camera.0));
        }
        fn look_view(&mut self, _: PlayerSlot) -> Option<ViewHandle> {
            note("look".into());
            scene(|scene| scene.look)
        }
        fn open_look_view(&mut self, _: PlayerSlot) {
            note("open".into());
            scene(|scene| scene.look = Some(ViewHandle(9)));
        }
        fn close_look_view(&mut self, _: PlayerSlot) {
            note("close".into());
        }
        fn set_view_clip_range(&mut self, view: ViewHandle, near: f32, far: f32) {
            note(format!("clip {} {near} {far}", view.0));
        }
        fn camera_is_dynamic(&mut self, _: PlayerSlot) -> bool {
            note("is_dynamic".into());
            scene(|scene| scene.dynamic_mode)
        }
        fn first_person_by_interrupt(&mut self, _: PlayerSlot) -> bool {
            note("by_interrupt".into());
            scene(|scene| scene.by_interrupt)
        }
        fn set_first_person_by_interrupt(&mut self, _: PlayerSlot, value: i32) {
            note(format!("set_by_interrupt {value}"));
        }
        fn bone_sample(&mut self, _: i32, _: f32, _: i32) -> BoneTransform {
            unreachable!("the dying camera is checked by the oracle")
        }
    }

    /// A world with character 1 whose view data is the near plane 4.5, the field of view 60 and
    /// the eye height 10, the cameras 2 (dynamic) and 5 (the view slot's).
    fn world() -> Probe {
        let mut world = Probe::new();
        world.player_mut(SLOT).common.set_first_person_character(1);
        let words = vec![4.5f32.to_bits(), 60.0f32.to_bits(), 10.0f32.to_bits()];
        world.tables.view_data = vec![ViewModelData::default(), ViewModelData { words }];
        scene(|scene| {
            *scene = Scene {
                dynamic: Some(CameraRef(2)),
                camera: Some(CameraRef(5)),
                pane_fov: 50.0,
                state: 2,
                ..Scene::default()
            };
        });
        world
    }

    fn set_fovs(world: &mut Probe, target: f32, current: f32) {
        let memory = memory_mut(world, SLOT);
        memory.fov_target = target;
        memory.fov = current;
    }

    #[test]
    fn the_head_is_raised_by_the_eye_height_and_turned_round() {
        let mut world = world();
        let block = world.player_mut(SLOT);
        block.position.current = Vec3::new(1.0, 2.0, 3.0);
        block.yaw.angle = 30.0;
        let (position, rotation) = view_from_player(&world, SLOT);
        assert_eq!((position.x, position.y, position.z), (1.0, 12.0, 3.0));
        assert_eq!((rotation.x, rotation.y, rotation.z), (0.0, 210.0, 0.0));
    }

    #[test]
    fn the_fov_steps_by_half_the_gap() {
        let mut world = world();
        set_fovs(&mut world, 60.0, 40.0);
        step_fov(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fov, 50.0);
        assert_eq!(log(), ["pane", "set_fov 3 50"]);
    }

    #[test]
    fn the_fov_steps_at_least_half_a_degree_and_never_past_the_target() {
        let mut world = world();
        set_fovs(&mut world, 41.0, 40.0);
        step_fov(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fov, 40.5);
        set_fovs(&mut world, 40.25, 40.0);
        step_fov(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fov, 40.25);
    }

    #[test]
    fn the_fov_steps_down_toward_a_lower_target() {
        let mut world = world();
        set_fovs(&mut world, 40.0, 60.0);
        step_fov(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fov, 50.0);
    }

    #[test]
    fn a_fov_at_its_target_asks_nothing() {
        let mut world = world();
        set_fovs(&mut world, 45.0, 45.0);
        step_fov(&mut world, SLOT);
        assert!(log().is_empty());
    }

    #[test]
    fn snapping_sets_the_pane_to_the_target() {
        let mut world = world();
        set_fovs(&mut world, 70.0, 40.0);
        snap_fov(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fov, 70.0);
        assert_eq!(log(), ["pane", "set_fov 3 70"]);
    }

    #[test]
    fn a_new_target_reads_the_panes_value_as_the_current_one() {
        let mut world = world();
        set_fov_target(&mut world, SLOT, 80.0);
        let memory = memory(&world, SLOT);
        assert_eq!((memory.fov_target, memory.fov), (80.0, 50.0));
        assert_eq!(log(), ["pane", "fov 3"]);
    }

    #[test]
    fn the_first_person_camera_is_set_up_in_order() {
        let mut world = world();
        scene(|scene| scene.by_interrupt = true);
        apply_first_person_camera(&mut world, SLOT);
        assert_eq!(
            log(),
            [
                "dynamic",
                "limits 2 [0.0, 0.0, 360.0, 360.0]",
                "frozen 2 1",
                "position 2 0 10 0",
                "angles 2 0 180 0",
                "by_interrupt",
                "begin 2",
                "smooth 2 0",
                "camera",
                "near_once 5 4.5",
                "pane",
                "fov 3",
            ]
        );
        assert_eq!(memory(&world, SLOT).fov_target, 60.0);
    }

    #[test]
    fn without_the_interrupt_the_view_does_not_begin() {
        let mut world = world();
        apply_first_person_camera(&mut world, SLOT);
        let entries = log();
        assert!(!entries.iter().any(|entry| entry.starts_with("begin")));
        assert!(!entries.iter().any(|entry| entry.starts_with("smooth")));
    }

    #[test]
    #[should_panic(expected = "the player has no dynamic camera")]
    fn a_player_without_a_dynamic_camera_panics() {
        let mut world = world();
        scene(|scene| scene.dynamic = None);
        apply_first_person_camera(&mut world, SLOT);
    }

    #[test]
    fn an_open_look_view_is_left_alone() {
        let mut world = world();
        scene(|scene| scene.look = Some(ViewHandle(4)));
        open_look(&mut world, SLOT);
        assert_eq!(log(), ["look"]);
    }

    #[test]
    fn opening_the_look_view_sets_its_range_and_the_fov_target() {
        let mut world = world();
        open_look(&mut world, SLOT);
        assert_eq!(
            log(),
            [
                "look",
                "open",
                "look",
                "clip 9 1 1000",
                "pane",
                "fov 3",
                "pane",
                "fov 3"
            ]
        );
        assert_eq!(memory(&world, SLOT).fov_target, 50.0);
    }

    #[test]
    fn closing_the_look_thaws_the_camera_and_clears_the_near_override() {
        let mut world = world();
        close_look(&mut world, SLOT);
        assert_eq!(
            log(),
            [
                "dynamic",
                "frozen 2 0",
                "camera",
                "near_override 5 0",
                "close"
            ]
        );
    }

    #[test]
    fn the_frame_follows_the_player_only_with_a_look_view() {
        let mut world = world();
        set_fovs(&mut world, 45.0, 45.0);
        update_camera(&mut world, SLOT);
        assert_eq!(log(), ["look"]);
        scene(|scene| scene.look = Some(ViewHandle(4)));
        memory_mut(&mut world, SLOT).pitch = 12.0;
        update_camera(&mut world, SLOT);
        assert_eq!(
            log(),
            [
                "look",
                "dynamic",
                "position 2 0 10 0",
                "dynamic",
                "angles 2 12 180 0",
                "camera",
                "near_once 5 4.5",
            ]
        );
    }

    #[test]
    fn the_hook_renews_only_a_dynamic_camera_with_a_look_view() {
        let mut world = world();
        reapply_camera(&mut world, SLOT);
        assert_eq!(log(), ["is_dynamic"]);
        scene(|scene| scene.dynamic_mode = true);
        reapply_camera(&mut world, SLOT);
        assert_eq!(log(), ["is_dynamic", "look"]);
        scene(|scene| scene.look = Some(ViewHandle(4)));
        reapply_camera(&mut world, SLOT);
        assert_eq!(
            log(),
            [
                "is_dynamic",
                "look",
                "camera",
                "near_once 5 4.5",
                "pane",
                "set_fov 3 0"
            ]
        );
    }

    #[test]
    fn forcing_the_look_marks_the_interrupt_before_the_camera_is_applied() {
        let mut world = world();
        scene(|scene| scene.look = Some(ViewHandle(4)));
        force_look(&mut world, SLOT);
        let entries = log();
        assert_eq!(entries[0], "look");
        assert_eq!(entries[1], "set_by_interrupt 1");
        assert_eq!(entries[2], "dynamic");
        assert_eq!(entries.last().map(String::as_str), Some("set_fov 3 60"));
    }

    #[test]
    fn opening_and_applying_runs_both() {
        let mut world = world();
        open_and_apply(&mut world, SLOT);
        let entries = log();
        assert!(entries.iter().any(|entry| entry == "open"));
        assert!(
            entries
                .iter()
                .any(|entry| entry == "limits 2 [0.0, 0.0, 360.0, 360.0]")
        );
    }

    #[test]
    fn the_head_is_reached_in_state_two() {
        let mut world = world();
        assert!(view_reached_head(&mut world, SLOT));
        scene(|scene| scene.state = 1);
        assert!(!view_reached_head(&mut world, SLOT));
    }
}
