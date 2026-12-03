//! `subsystems::camera::pod::dialog` (TU `nc/pod/dialog.c`): the pod's conversation camera. Two participants (A, usually the
//! player, and B, the speaker) are given by the callers as a box (top, width, depth, bottom), a position and a rotation; a
//! shot (0 to 9) fixes the camera's position and focus, the position is refined until both boxes sit centred inside the
//! screen, the line of sight and the path are tested against the map, and a failing shot is replaced by another. The camera
//! then moves along a ten-point arc and hands each frame's pose to the pod ([`super::Pod::set_pose`]).
//!
//! # Provenance
//!
//! - The block of 0x21C bytes is [`DialogCamera`]; the participants are an array of two ([`Participant`]), the path and its
//!   rotations and look points are arrays of ten. Its allocation and release (`ncpoddialog_entrypoint_0`, `_3`) are dropped
//!   (D-20); [`DialogCamera::new`] is `_2`.
//! - `D_80802A40_ncpoddialog` (eight camera offsets, 96 bytes) is ROM content: [`DialogFramingSteps`], read through
//!   [`DialogCameraWorld::framing_steps`] (the leaves' ROM tables); no value is in this crate.
//! - Pure geometry (projection, bounds, interpolation, sphere clearance) are free functions without the world; the shot
//!   functions that touch only the record are methods; the functions that call the world or send events take
//!   `(world, camera)`.
//! - Every call outside the unit that is not a vector, angle or spline helper of `bt_core` goes through the one narrow trait
//!   [`DialogCameraWorld`] (one method per original callee, the docs name the originals). The concrete world forwards each
//!   method to its owner.
//!
//! # Equivalence decisions
//!
//! - `func_80800128` tests the rectangle's left edge twice and never the right one; its result has no reader. Reproduced.
//! - `func_80800B28` hands its `max` array to `func_80800710` as the minimum and back; the port keeps which value lands
//!   where (its size is therefore the minimum minus the maximum, its centre the maximum plus half of that).
//! - `func_808015CC` leaves the speed unchanged between 0.15 and 0.85 of the path (the last edge value carries).
//! - `func_80802048`'s call of `func_800F05F8` hands one float for what stores two roots on a double hit (the original
//!   overruns its local there); the port reads the first root, which is the value the original tests.
//!
//! # Glitch candidates
//!
//! - A movement outside 0 to 2 makes `func_808015CC` read two locals that were never written; the port panics with
//!   `"dialog camera: movement without speeds"` when the edge of the path needs them.
//! - A participant outside 0 and 1 makes `ncpoddialog_entrypoint_4` and `_5` write into the next fields; the port panics with
//!   `"dialog camera: participant out of range"`.
//! - A shot that frames neither participant makes `func_80800B28` read bounds that were never written; the port panics with
//!   `"dialog camera: shot frames nobody"`.

use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::CameraRef;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::{
    angle_difference_magnitude, is_angle_within, pitch_between_points, signed_angle_difference,
    yaw_between_points,
};
use bt_core::math::geometry::{RayCircleHits, ray_circle_intersection_xz};
use bt_core::math::matrix::{Mat4, transform_point_row_vector};
use bt_core::math::quaternion::{Quat, conjugate, from_euler_degrees_yxz, to_matrix4};
use bt_core::math::scalar::{remap_clamped, unwrap_keyframe_angles};
use bt_core::math::spline::{
    catmull_rom_derivative, catmull_rom_position, parameter_after_arc_length,
};
use bt_core::math::trig::{normalize_degrees, tan_degrees};
use bt_core::math::vec3::{self, Vec3};

/// T1. The shot (+0x211, `s8`) \[O2: the value as the callers give it, its low byte stored; L3's shot codes and wave 5's
/// literals; the named ones have cases\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogShot(pub i8);

impl DialogShot {
    pub const NONE: Self = Self(-1);
    pub const CURRENT_VIEW: Self = Self(0);
    pub const CURRENT_VIEW_AGAIN: Self = Self(1);
    pub const SIDE_ON_A: Self = Self(2);
    pub const CLOSE_UP_A: Self = Self(3);
    pub const OVER_THE_SHOULDER: Self = Self(4);
    pub const CLOSE_UP_B: Self = Self(5);
    pub const SIDE_ON_B: Self = Self(6);
    pub const LEAVE: Self = Self(7);
    pub const PULLED_BACK: Self = Self(8);
    pub const NODE: Self = Self(9);
}

/// T2. How the camera moves to a new shot (+0x213, the low byte of the caller's mode) \[O2: 0, 1, 2 have speeds; another
/// value reads the speeds' undefined locals, a glitch candidate\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogMove(pub u8);

impl DialogMove {
    pub const GLIDE: Self = Self(0);
    pub const CUT: Self = Self(1);
    pub const SLOW: Self = Self(2);
}

/// T3. The state (+0x210) \[O5: closed set, the literals 1 and 2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogCameraState {
    Holding = 1,
    Moving = 2,
}

/// The results of the sub-cameras' updates and of the pod's events \[O2: an open set of numbers\]: the ones this unit tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraStep(pub i32);

impl CameraStep {
    /// The camera runs.
    pub const RUNNING: Self = Self(3);
    /// The pod was left.
    pub const POD_LEFT: Self = Self(4);
    /// The receiver answered.
    pub const ANSWERED: Self = Self(5);
}

/// What the dialog camera hands a pod event as its reply (`ncpod_entrypoint_5`'s last argument): nothing, or its own block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogReply {
    None,
    DialogCamera,
}

/// One participant: the box, its radius, position and rotation (A: +0x00, +0x20, +0x28, +0x40; B: +0x10, +0x24, +0x34,
/// +0x4C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Participant {
    /// Top, width, depth, bottom (the caller's four floats).
    pub bounds: [f32; 4],
    /// The larger of width and depth, set with a changed box.
    pub radius: f32,
    pub position: Vec3,
    pub rotation: Vec3,
}

/// ROM content (R-1.10): the eight camera offsets of the framing steps (`D_80802A40_ncpoddialog`, 96 bytes), loaded with the
/// leaves' tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogFramingSteps(pub [Vec3; 8]);

/// A screen rectangle (left, top, right, bottom): `pane_rect`'s four words.
pub type PaneEdges = [i32; 4];

/// The pod's event that asks for a replacement shot when the line of sight is blocked (reply: the dialog's block).
const EVENT_SHOT_BLOCKED: i32 = 0xAC;
/// The pod's event that tells the shot is over.
const EVENT_SHOT_OVER: i32 = 0x58;
/// The interrupt the dialog camera tells the main player (`main_player_send_interrupt_with_value`).
const INTERRUPT_SHOT: i32 = 100;
/// The map query's surface mask and length of every line-of-sight test.
const SIGHT_SKIP: SurfaceFlags = SurfaceFlags(0x86_0020);
const SIGHT_LENGTH: f32 = 30.0;

/// The dialog camera (0x21C bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct DialogCamera {
    /// A and B.
    pub participants: [Participant; 2],
    /// +0x58: the camera path; the last point is the shot's position.
    pub path: [Vec3; 10],
    /// +0xD0: the rotations along it; the last is the shot's.
    pub path_rotations: [Vec3; 10],
    /// +0x148: the point the shot frames.
    pub focus: Vec3,
    /// +0x154.
    pub speed: f32,
    /// +0x158, +0x164: the camera's pose when the shot starts.
    pub start_position: Vec3,
    pub start_rotation: Vec3,
    /// +0x170, +0x17C: the pose handed to the pod.
    pub view_position: Vec3,
    pub view_rotation: Vec3,
    /// +0x188: the look points along the path.
    pub look_points: [Vec3; 10],
    /// +0x200: the first look point.
    pub start_look_point: Vec3,
    /// +0x20C: 0 to 1 along the path.
    pub progress: f32,
    /// +0x210.
    pub state: DialogCameraState,
    /// +0x211.
    pub shot: DialogShot,
    /// +0x212 \[O1: 0/1 flag bytes, only tested\].
    pub rebuild_pending: u8,
    /// +0x213.
    pub movement: DialogMove,
    /// +0x214, +0x215, +0x216, +0x217.
    pub mirrored: u8,
    pub side_forced: u8,
    pub moved: u8,
    /// Never set but at the creation: the zoom-in pass always runs.
    pub skip_zoom_in: u8,
    /// +0x218: shot 9's node \[O2: the low byte of the caller's int\].
    pub node: u8,
}

impl Default for DialogCamera {
    fn default() -> Self {
        Self {
            participants: [Participant::default(); 2],
            path: [Vec3::ZERO; 10],
            path_rotations: [Vec3::ZERO; 10],
            focus: Vec3::ZERO,
            speed: 0.0,
            start_position: Vec3::ZERO,
            start_rotation: Vec3::ZERO,
            view_position: Vec3::ZERO,
            view_rotation: Vec3::ZERO,
            look_points: [Vec3::ZERO; 10],
            start_look_point: Vec3::ZERO,
            progress: 0.0,
            state: DialogCameraState::Holding,
            shot: DialogShot::NONE,
            rebuild_pending: 0,
            movement: DialogMove::GLIDE,
            mirrored: 0,
            side_forced: 0,
            moved: 0,
            skip_zoom_in: 0,
            node: 0,
        }
    }
}

/// The calls the dialog camera makes outside its unit and outside `bt_core`'s vector, angle and spline helpers: the pod, the
/// map, the pane, the player and the node database. One method per original callee; the concrete world forwards each to the
/// function named in its doc.
pub trait DialogCameraWorld {
    /// The camera's dialog block (the pod's sub-camera of kind dialog).
    ///
    /// # Panics
    ///
    /// If the camera has no pod or its pod is of another kind (the original dereferences the wrong block).
    fn dialog_mut(&mut self, camera: CameraRef) -> &mut DialogCamera;
    /// The player the camera's pod was made for (`func_80110024`, then `_ncpod_entrypoint_4` = [`super::Pod::player`]).
    fn pod_player(&mut self, camera: CameraRef) -> PlayerSlot;
    /// Hands the pod a pose (`func_80110024`, then `_ncpod_entrypoint_8` = [`super::Pod::set_pose`]).
    fn pod_set_pose(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// Hands the pod its field of view (`func_80110024`, then `_ncpod_entrypoint_9` = [`super::Pod::set_field_of_view`]).
    fn pod_set_field_of_view(&mut self, camera: CameraRef, field_of_view: f32);
    /// The eight offsets of the framing steps (`D_80802A40_ncpoddialog`, ROM content).
    fn framing_steps(&self) -> &DialogFramingSteps;
    /// The rectangle of a pane's viewport (`func_800A8A04`).
    fn pane_rect(&mut self, pane: i32) -> PaneEdges;
    /// The map's segment query (`func_800BF340`): whether the segment from `from` towards `towards` hits the map; on a hit
    /// `towards` holds the point of impact.
    fn map_ray_hit(
        &mut self,
        from: &Vec3,
        towards: &mut Vec3,
        skip: SurfaceFlags,
        length: f32,
    ) -> bool;
    /// The same query from the path's point `index` (`func_800BF340`; the original passes the dialog's own field, an
    /// adapter names it as such).
    fn path_ray_hit(&mut self, camera: CameraRef, index: usize, towards: &mut Vec3) -> bool {
        let from = self.dialog_mut(camera).path[index];
        self.map_ray_hit(&from, towards, SIGHT_SKIP, SIGHT_LENGTH)
    }
    /// Passes an event to the pod's camera and returns its answer (`_ncpod_entrypoint_5`).
    fn pod_event(
        &mut self,
        camera: CameraRef,
        event: i32,
        argument: i32,
        reply: DialogReply,
    ) -> CameraStep;
    /// Tells the main player an interrupt with a value (`func_8009055C`).
    fn send_main_player_interrupt(&mut self, interrupt: i32, value: i32);
    /// Whether the player is in a climbing state (`func_800F690C`).
    fn in_climb_state(&mut self, player: PlayerSlot) -> bool;
    /// Whether the player is in a first-person state (`func_800F693C`).
    fn in_first_person_class(&mut self, player: PlayerSlot) -> bool;
    /// The pose of the player camera for first person and climbing (`_plcamera_entrypoint_14`).
    fn player_camera_pose(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// The pose of the camera of the player's view (`func_8010FFB0` of `func_800F5EF8`).
    fn view_pose(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// Selects a node of the camera database (`func_800A5800`).
    fn select_node(&mut self, node: i32);
    /// The selected node's position (`_cadbfunc_entrypoint_0`); `None` when the original writes nothing.
    fn node_position(&mut self) -> Option<Vec3>;
    /// The selected node's rotation (`_cadbfunc_entrypoint_2`); the dialog camera reads it and never uses it.
    fn node_rotation(&mut self) -> Option<Vec3>;
    /// The time step in seconds (`func_800D8FF8`).
    fn frame_delta(&mut self) -> f32;
}

impl DialogCamera {
    /// F15. A dialog camera as the creation leaves it: holding, no shot, everything cleared
    /// (`ncpoddialog_entrypoint_2`). The original's dereference and free (`_0`, `_3`) are dropped (D-20).
    #[must_use]
    #[doc(alias = "ncpoddialog_entrypoint_2")]
    pub fn new() -> Self {
        Self::default()
    }

    /// F1. A participant's aim point: its position raised into its box (`func_80800000`).
    #[must_use]
    #[doc(alias = "func_80800000_ncpoddialog")]
    pub fn aim_point(&self, participant: usize) -> Vec3 {
        let this = &self.participants[participant];
        let mut point = this.position;
        point.y += this.bounds[3];
        point.y += 0.5 * (this.bounds[0] - this.bounds[3]);
        point
    }

    /// F2. The side the shots mirror to, from where B stands seen from A (`func_8080008C`).
    #[doc(alias = "func_8080008C_ncpoddialog")]
    pub fn choose_side(&mut self) {
        let [a, b] = &self.participants;
        let mut angle =
            signed_angle_difference(yaw_between_points(&a.position, &b.position), a.rotation.y);
        if !(-90.0..=90.0).contains(&angle) {
            angle = -angle;
        }
        self.mirrored = u8::from(angle > 0.0);
    }

    /// F6. Whether the shot frames B (`func_80800698`).
    #[must_use]
    #[doc(alias = "func_80800698_ncpoddialog")]
    pub fn frames_b(&self) -> bool {
        matches!(i32::from(self.shot.0), 2 | 4 | 5 | 6 | 8 | 9)
    }

    /// F7. Whether the shot frames A (`func_808006D4`).
    #[must_use]
    #[doc(alias = "func_808006D4_ncpoddialog")]
    pub fn frames_a(&self) -> bool {
        matches!(i32::from(self.shot.0), 2 | 3 | 4 | 6 | 8 | 9)
    }

    /// F8. The screen bounds (minimum, maximum) of the corners of the framed boxes seen from a pose
    /// (`func_80800710`; the unused sixth parameter is dropped).
    ///
    /// # Panics
    ///
    /// `"dialog camera: shot frames nobody"` for a shot that frames neither participant: the original leaves its out arrays
    /// as they were (stack garbage).
    #[must_use]
    #[doc(alias = "func_80800710_ncpoddialog")]
    pub fn project_boxes(
        &self,
        position: &Vec3,
        rotation: &Vec3,
        rect: &PaneEdges,
    ) -> ([f32; 2], [f32; 2]) {
        let mut bounds = ([0.0; 2], [0.0; 2]);
        let mut has_bounds = false;
        if self.frames_a() {
            let a = &self.participants[0];
            self.grow_by_box(
                a,
                &a.rotation,
                position,
                rotation,
                rect,
                &mut bounds,
                &mut has_bounds,
            );
        }
        if self.frames_b() {
            let b = &self.participants[1];
            let mut turn = b.rotation;
            turn.x = 0.0;
            self.grow_by_box(
                b,
                &turn,
                position,
                rotation,
                rect,
                &mut bounds,
                &mut has_bounds,
            );
        }
        assert!(has_bounds, "dialog camera: shot frames nobody");
        bounds
    }

    /// The eight corners of one participant's box, turned by `turn` and moved to its position, grown into the bounds.
    #[allow(clippy::too_many_arguments)]
    fn grow_by_box(
        &self,
        participant: &Participant,
        turn: &Vec3,
        position: &Vec3,
        rotation: &Vec3,
        rect: &PaneEdges,
        bounds: &mut ([f32; 2], [f32; 2]),
        has_bounds: &mut bool,
    ) {
        let [top, width, depth, bottom] = participant.bounds;
        let half_y = (top - bottom) * 0.5;
        let half_x = width * 0.5;
        let half_z = depth * 0.5;
        let mut centre = Vec3::new(0.0, bottom + half_y, 0.0);
        let start = centre;
        vec3::rotate_xyz(&mut centre, turn, start.x, start.y, start.z);
        vec3::add_assign(&mut centre, &participant.position);
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let mut corner = Vec3::ZERO;
                    vec3::rotate_xyz(&mut corner, turn, half_x * sx, half_y * sy, half_z * sz);
                    vec3::add_assign(&mut corner, &centre);
                    grow_screen_bounds(
                        &corner,
                        &mut bounds.0,
                        &mut bounds.1,
                        position,
                        rotation,
                        has_bounds,
                        rect,
                    );
                }
            }
        }
    }

    /// F10. Moves the pose by the framing step `step` and measures: fills the centre of the framed boxes' bounds and their
    /// size (the lower bound minus the upper one, as the original does); false for the steps 5 and 6 when the bounds come
    /// within the margin of the rectangle (`func_80800B28`).
    #[allow(clippy::too_many_arguments)]
    #[doc(alias = "func_80800B28_ncpoddialog")]
    pub fn framing_step(
        &self,
        steps: &DialogFramingSteps,
        position: &mut Vec3,
        rotation: &Vec3,
        rect: &PaneEdges,
        step: usize,
        centre: &mut [f32; 2],
        size: &mut [f32; 2],
    ) -> bool {
        offset_by_rotation(position, rotation, &steps.0[step]);
        let (low, high) = self.project_boxes(position, rotation, rect);
        size[0] = low[0] - high[0];
        size[1] = low[1] - high[1];
        centre[0] = high[0] + size[0] * 0.5;
        centre[1] = high[1] + size[1] * 0.5;
        if matches!(step, 5 | 6) {
            let outside = |value: [f32; 2]| {
                value[0] < (rect[0] + 20) as f32
                    || ((rect[2] - 20) as f32) < value[0]
                    || value[1] < (rect[1] + 20) as f32
                    || ((rect[3] - 20) as f32) < value[1]
            };
            if outside(high) || outside(low) {
                return false;
            }
        }
        true
    }

    /// F26. The path, the look points and the rotations between its ends (`func_80801B98`).
    #[doc(alias = "func_80801B98_ncpoddialog")]
    pub fn build_path(&mut self) {
        let focus = self.focus;
        let mut angles = [0.0_f32; 10];
        angles[0] = normalize_degrees(yaw_between_points(&focus, &self.path[0]));
        angles[9] = normalize_degrees(yaw_between_points(&focus, &self.path[9]));
        interpolate_angles(&mut angles);
        let mut distances = [0.0_f32; 10];
        distances[0] = vec3::distance_xz(&self.path[0], &focus);
        distances[9] = vec3::distance_xz(&self.path[9], &focus);
        interpolate_values(&mut distances);
        place_arc_points(&mut self.path, &angles, &distances, &focus);
        let end_distance = vec3::distance(&self.path[9], &focus);
        let mut points = [Vec3::ZERO; 10];
        points[0] = self.start_look_point;
        points[9] = self.path[9];
        let end_rotation = self.path_rotations[9];
        vec3::add_assign_direction(
            &mut points[9],
            -end_rotation.x,
            end_rotation.y,
            -end_distance,
        );
        let (first, last) = (points[0], points[9]);
        for (i, point) in points.iter_mut().enumerate().take(9).skip(1) {
            let t = i as f32;
            point.x = remap_clamped(t, 0.0, 9.0, first.x, last.x);
            point.y = remap_clamped(t, 0.0, 9.0, first.y, last.y);
            point.z = remap_clamped(t, 0.0, 9.0, first.z, last.z);
        }
        self.look_points = points;
        for ((rotation, point), path) in self
            .path_rotations
            .iter_mut()
            .zip(&points)
            .zip(&self.path)
            .take(9)
            .skip(1)
        {
            rotation.y = normalize_degrees(yaw_between_points(point, path));
            rotation.x = normalize_degrees(-pitch_between_points(point, path));
            rotation.z = 0.0;
        }
        let mut flat = [0.0_f32; 30];
        for (chunk, rotation) in flat.chunks_exact_mut(3).zip(&self.path_rotations) {
            chunk.copy_from_slice(&[rotation.x, rotation.y, rotation.z]);
        }
        unwrap_keyframe_angles(10, &mut flat);
        for (chunk, rotation) in flat.chunks_exact(3).zip(&mut self.path_rotations) {
            *rotation = Vec3::new(chunk[0], chunk[1], chunk[2]);
        }
    }

    /// F27. The close-up of a participant (shots 3 and 5): the focus is its aim point, the camera at the box's larger
    /// extent and the angle turned by its rotation (`func_80801DB8`).
    #[doc(alias = "func_80801DB8_ncpoddialog")]
    pub fn close_up(&mut self, participant: usize, angle: f32) {
        self.focus = self.aim_point(participant);
        let this = self.participants[participant];
        let angle = angle + this.rotation.y;
        let mut distance = this.bounds[0] - this.bounds[3];
        if distance < this.bounds[1] {
            distance = this.bounds[1];
        }
        if distance < this.bounds[2] {
            distance = this.bounds[2];
        }
        vec3::set_xz_direction(&mut self.path[9], angle, distance);
        vec3::add_assign(&mut self.path[9], &self.focus);
        self.path[9].y = self.focus.y;
    }

    /// F28. The side-on shot (shots 2 and 6): from the side of the two participants, at the height between them
    /// (`func_80801E78`).
    #[doc(alias = "func_80801E78_ncpoddialog")]
    pub fn side_on(&mut self, participant: usize, flip: bool) {
        let other = 1 - participant;
        self.path[9] = self.aim_point(other);
        self.focus = self.aim_point(participant);
        self.path[9].y += self.focus.y;
        self.path[9].y *= 0.5;
        self.focus.y = self.path[9].y;
        let mut angle = yaw_between_points(&self.focus, &self.path[9]);
        if flip {
            angle += 90.0;
        } else {
            angle -= 90.0;
        }
        let mut offset = Vec3::ZERO;
        vec3::set_xz_direction(&mut offset, angle, self.participants[other].radius);
        vec3::add_assign(&mut self.path[9], &offset);
        vec3::subtract(&mut offset, &self.path[9], &self.focus);
        vec3::scale_assign(&mut offset, 0.5);
        vec3::add_assign(&mut self.path[9], &offset);
    }

    /// F29. The over-the-shoulder shot (shot 4) (`func_80801F88`).
    #[doc(alias = "func_80801F88_ncpoddialog")]
    pub fn over_the_shoulder(&mut self, angle_offset: f32) {
        let behind = self.aim_point(1);
        let mut middle = Vec3::ZERO;
        vec3::add(&mut middle, &self.participants[0].position, &behind);
        vec3::scale_assign(&mut middle, 0.5);
        let angle = yaw_between_points(&self.participants[0].position, &behind) + angle_offset;
        vec3::set_direction(&mut self.path[9], 0.0, angle, 500.0);
        vec3::add_scaled(&mut self.focus, &middle, &self.path[9], -0.1);
        vec3::add_assign(&mut self.path[9], &middle);
    }

    /// F31. The sphere clearances the shot needs (`func_8080230C`).
    #[doc(alias = "func_8080230C_ncpoddialog")]
    pub fn apply_clearance(&mut self) {
        let shot = i32::from(self.shot.0);
        let focus = self.focus;
        if matches!(shot, 4 | 5 | 6 | 8) {
            let this = self.participants[0];
            clear_sphere(&focus, &mut self.path[9], &this.position, this.radius);
        }
        if matches!(shot, 2 | 3 | 4 | 8) {
            let this = self.participants[1];
            clear_sphere(&focus, &mut self.path[9], &this.position, this.radius);
        }
    }

    /// F33. Takes a participant's new box; each value that changed by more than 10 is kept, then the radius follows and the
    /// camera counts as moved (`ncpoddialog_entrypoint_4`).
    ///
    /// # Panics
    ///
    /// `"dialog camera: participant out of range"` for a participant other than 0 and 1.
    #[doc(alias = "ncpoddialog_entrypoint_4")]
    pub fn set_participant_box(&mut self, participant: i32, bounds: &[f32; 4]) {
        let this = participant_mut(&mut self.participants, participant);
        let mut changed = false;
        for (current, new) in this.bounds.iter_mut().zip(bounds) {
            if *new + 10.0 < *current || *current < *new - 10.0 {
                *current = *new;
                changed = true;
            }
        }
        if changed {
            this.radius = if this.bounds[2] < this.bounds[1] {
                this.bounds[1]
            } else {
                this.bounds[2]
            };
            self.moved = 1;
        }
    }

    /// F34. Takes a participant's position when it is farther than 10 from the old one (`ncpoddialog_entrypoint_5`).
    ///
    /// # Panics
    ///
    /// `"dialog camera: participant out of range"` for a participant other than 0 and 1.
    #[doc(alias = "ncpoddialog_entrypoint_5")]
    pub fn set_participant_position(&mut self, participant: i32, position: &Vec3) {
        let this = participant_mut(&mut self.participants, participant);
        if !vec3::is_near(&this.position, position, 10.0) {
            this.position = *position;
            self.moved = 1;
        }
    }

    /// F35. Takes a participant's rotation (`ncpoddialog_entrypoint_6`).
    ///
    /// # Panics
    ///
    /// `"dialog camera: participant out of range"` for a participant other than 0 and 1.
    #[doc(alias = "ncpoddialog_entrypoint_6")]
    pub fn set_participant_rotation(&mut self, participant: i32, rotation: &Vec3) {
        participant_mut(&mut self.participants, participant).rotation = *rotation;
    }

    /// F36. A negative side chooses the side by itself; 0 and above force it (`ncpoddialog_entrypoint_7`).
    #[doc(alias = "ncpoddialog_entrypoint_7")]
    pub fn set_side(&mut self, side: i32) {
        if side >= 0 {
            self.side_forced = 1;
            self.mirrored = u8::from(side != 0);
        } else {
            self.side_forced = 0;
        }
    }

    /// F37. Sets the node shot 9 uses (the low byte) and answers (`ncpoddialog_entrypoint_8`).
    #[must_use]
    #[doc(alias = "ncpoddialog_entrypoint_8")]
    pub fn set_node(&mut self, node: i32) -> CameraStep {
        self.node = node as u8;
        CameraStep::ANSWERED
    }
}

/// A participant of the array; the original writes into the next fields for another index.
///
/// # Panics
///
/// `"dialog camera: participant out of range"` for an index other than 0 and 1.
fn participant_mut(participants: &mut [Participant; 2], participant: i32) -> &mut Participant {
    match participant {
        0 => &mut participants[0],
        1 => &mut participants[1],
        _ => panic!("dialog camera: participant out of range"),
    }
}

/// F3. A point on the screen at the dialog's fixed field of view (20 degrees) seen from a pose; the flag is true only when
/// the point lies in front of the camera and on the rectangle's left edge or inside it (G1: the original tests the left edge
/// twice and never the right one; the flag has no reader) (`func_80800128`).
#[must_use]
#[doc(alias = "func_80800128_ncpoddialog")]
pub fn project_point(
    point: &Vec3,
    position: &Vec3,
    rotation: &Vec3,
    rect: &PaneEdges,
) -> ([f32; 2], bool) {
    let field_of_view_scale = 1.0 / tan_degrees(20.0);
    let mut orientation = Quat::IDENTITY;
    from_euler_degrees_yxz(&mut orientation, rotation);
    let mut inverse = Quat::IDENTITY;
    conjugate(&mut inverse, &orientation);
    let mut matrix = Mat4::default();
    to_matrix4(&inverse, &mut matrix);
    let mut view = Vec3::ZERO;
    vec3::subtract(&mut view, point, position);
    let offset = view;
    transform_point_row_vector(&mut view, &matrix, &offset);
    let height = (rect[3] - rect[1]) as f32;
    let width = (rect[2] - rect[0]) as f32;
    let focal = height * field_of_view_scale * 0.5;
    let inverse_depth = 1.0 / view.z;
    let mut out = [
        width * 0.5 - view.x * focal * inverse_depth,
        height * 0.5 + view.y * focal * inverse_depth,
    ];
    out[0] += rect[0] as f32;
    out[1] += rect[1] as f32;
    let outside = view.z > 0.0
        || out[0] < rect[0] as f32
        || (rect[0] as f32) < out[0]
        || out[1] < rect[1] as f32
        || (rect[3] as f32) < out[1];
    (out, !outside)
}

/// F5. Grows the bounds by a projected point: 2 for the first point, 1 when the bounds grew, 0 when not
/// (`func_80800584`; the unused sixth parameter is dropped).
#[doc(alias = "func_80800584_ncpoddialog")]
pub fn grow_screen_bounds(
    point: &Vec3,
    bounds_min: &mut [f32; 2],
    bounds_max: &mut [f32; 2],
    position: &Vec3,
    rotation: &Vec3,
    has_bounds: &mut bool,
    rect: &PaneEdges,
) -> i32 {
    let (screen, _) = project_point(point, position, rotation, rect);
    let mut changed = 0;
    if *has_bounds {
        if screen[0] < bounds_min[0] {
            bounds_min[0] = screen[0];
            changed = 1;
        }
        if bounds_max[0] < screen[0] {
            bounds_max[0] = screen[0];
            changed = 1;
        }
        if screen[1] < bounds_min[1] {
            bounds_min[1] = screen[1];
            changed = 1;
        }
        if bounds_max[1] < screen[1] {
            bounds_max[1] = screen[1];
            changed = 1;
        }
    } else {
        *bounds_min = screen;
        *bounds_max = screen;
        *has_bounds = true;
        changed = 2;
    }
    changed
}

/// F9. A position moved by an offset turned by a rotation: about Z, then X, then Y (`func_80800A98`).
#[doc(alias = "func_80800A98_ncpoddialog")]
pub fn offset_by_rotation(position: &mut Vec3, rotation: &Vec3, offset: &Vec3) {
    let mut moved = Vec3::ZERO;
    vec3::set(&mut moved, offset.x, offset.y, offset.z);
    let step = moved;
    vec3::rotate_z(&mut moved, &step, rotation.z);
    let step = moved;
    vec3::rotate_x(&mut moved, &step, rotation.x);
    let step = moved;
    vec3::rotate_y(&mut moved, &step, rotation.y);
    vec3::add_assign(position, &moved);
}

/// F23. Entries 1 to 8 of ten angles between the ends, the short way round (`func_8080189C`).
#[doc(alias = "func_8080189C_ncpoddialog")]
pub fn interpolate_angles(angles: &mut [f32; 10]) {
    if angles[9] + 178.0 <= angles[0] {
        angles[0] -= 360.0;
    }
    if angles[0] + 178.0 <= angles[9] {
        angles[9] -= 360.0;
    }
    for i in 1..9 {
        angles[i] =
            angles[0] * ((9 - i) as f32 * 0.111_111_11) + angles[9] * (i as f32 * 0.111_111_11);
    }
}

/// F24. Entries 1 to 8 of ten values between the ends (`func_80801A30`).
#[doc(alias = "func_80801A30_ncpoddialog")]
pub fn interpolate_values(values: &mut [f32; 10]) {
    for i in 1..9 {
        values[i] = remap_clamped(i as f32, 0.0, 9.0, values[0], values[9]);
    }
}

/// F25. Places the path points 1 to 8 on an arc round `centre` from the interpolated angles and distances, their heights
/// interpolated between the ends (`func_80801AC0`).
#[doc(alias = "func_80801AC0_ncpoddialog")]
pub fn place_arc_points(
    path: &mut [Vec3; 10],
    angles: &[f32; 10],
    distances: &[f32; 10],
    centre: &Vec3,
) {
    for i in 1..9 {
        vec3::set_xz_direction(&mut path[i], angles[i], distances[i]);
        vec3::add_assign(&mut path[i], centre);
        path[i].y = remap_clamped(i as f32, 0.0, 9.0, path[0].y, path[9].y);
    }
}

/// F30. Swings the camera round a sphere that blocks the line to the focus (`func_80802048`).
#[doc(alias = "func_80802048_ncpoddialog")]
pub fn clear_sphere(focus: &Vec3, position: &mut Vec3, centre: &Vec3, radius: f32) {
    let saved_height = position.y;
    let radius = radius * 0.75;
    if radius < 5.0 {
        return;
    }
    let mut camera_distance = vec3::distance_xz(focus, position);
    if camera_distance < vec3::distance_xz(focus, centre) - radius {
        return;
    }
    let sphere_distance = vec3::distance_xz(focus, centre);
    let sphere_angle = yaw_between_points(focus, centre);
    let mut camera_angle = yaw_between_points(focus, position);
    let mut edge = Vec3::ZERO;
    vec3::set_xz_direction(&mut edge, sphere_angle + 90.0, radius);
    vec3::add_assign(&mut edge, centre);
    let half_angle = angle_difference_magnitude(yaw_between_points(focus, &edge), sphere_angle);
    if is_angle_within(camera_angle, sphere_angle, half_angle) {
        let minimum_distance = radius * 0.5 + sphere_distance;
        if camera_distance < minimum_distance {
            camera_distance = minimum_distance;
        }
        let quarter = half_angle * 0.5;
        if is_angle_within(camera_angle, quarter + sphere_angle, quarter) {
            camera_angle = sphere_angle + half_angle;
        } else {
            camera_angle = sphere_angle - half_angle;
        }
        vec3::set_xz_direction(position, camera_angle, camera_distance);
        vec3::add_assign(position, focus);
        let mut ray_end = Vec3::ZERO;
        vec3::subtract(&mut ray_end, position, focus);
        let mut hit = true;
        let mut passes = 0;
        while hit && {
            passes += 1;
            passes - 1 < 5
        } {
            let root = match ray_circle_intersection_xz(focus, &ray_end, centre, radius) {
                Some(RayCircleHits::One(root) | RayCircleHits::Two(root, _)) => Some(root),
                None => None,
            };
            hit = root.is_some();
            if let Some(root) = root
                && root < 1.0
            {
                camera_angle += if half_angle < 0.0 { -5.0 } else { 5.0 };
                vec3::set_xz_direction(&mut ray_end, camera_angle, camera_distance);
            }
        }
        vec3::set_xz_direction(position, camera_angle, camera_distance);
        vec3::add_assign(position, focus);
    }
    position.y = saved_height;
}

/// F39. Whether a packed shot (the shot in the low half, the mode in the high half) is a cut to the current view: mode 1
/// and shot 0 or 1 (`ncpoddialog_entrypoint_10`; the original's result stays in `$v0`).
#[must_use]
#[doc(alias = "ncpoddialog_entrypoint_10")]
pub fn shot_is_close_up(packed: u32) -> bool {
    let high = (packed & 0xFFFF_0000) >> 16;
    let low = packed & 0xFFFF;
    shot_matches(low as i32, high as i32, 1)
}

/// F40. Query 0: the shot is 0 or 7. Query 1: the mode is 1 and the shot 0 or 1. Else false
/// (`ncpoddialog_entrypoint_11`).
#[must_use]
#[doc(alias = "ncpoddialog_entrypoint_11")]
pub fn shot_matches(shot: i32, mode: i32, query: i32) -> bool {
    match query {
        0 => shot == 0 || shot == 7,
        1 => mode == 1 && (shot == 0 || shot == 1),
        _ => false,
    }
}

/// F4. Sets the state; `Moving` rebuilds the shot, checks the line of sight and the path, and may change the shot or the
/// movement and rebuild again (recursion, at most three levels) (`func_80800338`). Returns 3, or 4 when the pod was left.
#[doc(alias = "func_80800338_ncpoddialog")]
pub fn set_dialog_state<W: DialogCameraWorld>(
    world: &mut W,
    camera: CameraRef,
    state: DialogCameraState,
) -> CameraStep {
    world.dialog_mut(camera).state = state;
    if state != DialogCameraState::Moving {
        return CameraStep::RUNNING;
    }
    let this = world.dialog_mut(camera);
    if this.side_forced == 0 {
        this.choose_side();
    }
    this.speed = 0.0;
    match this.movement.0 {
        1 => this.progress = 1.0,
        0 | 2 => this.progress = 0.0,
        _ => {}
    }
    set_up_shot(world, camera);
    if !matches!(world.dialog_mut(camera).shot.0, 0 | 1) {
        refine_framing(world, camera);
    }
    world.dialog_mut(camera).build_path();
    let line_of_sight = has_line_of_sight(world, camera);
    let path_clear = path_is_clear(world, camera);
    let this = world.dialog_mut(camera);
    let (shot, movement) = (this.shot, this.movement.0);
    if shot == DialogShot::NODE {
        return CameraStep::RUNNING;
    }
    if this.rebuild_pending != 0 && shot == DialogShot::PULLED_BACK && !line_of_sight {
        if world.pod_event(
            camera,
            EVENT_SHOT_BLOCKED,
            i32::from(shot.0),
            DialogReply::DialogCamera,
        ) != CameraStep::ANSWERED
        {
            let answer = world.pod_event(
                camera,
                EVENT_SHOT_OVER,
                i32::from(shot.0),
                DialogReply::None,
            );
            if answer == CameraStep::POD_LEFT {
                return answer;
            }
            world.dialog_mut(camera).rebuild_pending = 0;
            set_dialog_state(world, camera, DialogCameraState::Holding);
            return CameraStep::RUNNING;
        }
        let this = world.dialog_mut(camera);
        this.shot = DialogShot::NODE;
        this.rebuild_pending = 1;
        set_dialog_state(world, camera, DialogCameraState::Moving);
    } else {
        if matches!(movement, 0 | 2) && !path_clear {
            world.dialog_mut(camera).movement = DialogMove::CUT;
            set_dialog_state(world, camera, DialogCameraState::Moving);
            return CameraStep::RUNNING;
        }
        if matches!(movement, 0..=2) {
            if !line_of_sight {
                let this = world.dialog_mut(camera);
                this.shot = if shot != DialogShot::SIDE_ON_A && shot != DialogShot::SIDE_ON_B {
                    DialogShot::PULLED_BACK
                } else {
                    DialogShot::OVER_THE_SHOULDER
                };
                this.rebuild_pending = 1;
                set_dialog_state(world, camera, DialogCameraState::Moving);
                return CameraStep::RUNNING;
            }
            let this = world.dialog_mut(camera);
            this.start_look_point = this.look_points[9];
        }
    }
    CameraStep::RUNNING
}

/// F11. Centres the shot's position in the rectangle and zooms in and out, in up to ten steps a pass
/// (`func_80800D10`).
#[doc(alias = "func_80800D10_ncpoddialog")]
pub fn refine_framing<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) {
    let mut rect = world.pane_rect(0);
    rect[1] = 28;
    rect[3] = 200;
    let steps = world.framing_steps().clone();
    let centre_x = bt_core::math::float::truncate_to_i32(rect[0] as f32 + rect[2] as f32 * 0.5);
    let this = world.dialog_mut(camera);
    let mut position = this.path[9];
    let rotation = this.path_rotations[9];
    let mut centre = [0.0_f32; 2];
    let mut size = [0.0_f32; 2];
    this.framing_step(
        &steps,
        &mut position,
        &rotation,
        &rect,
        0,
        &mut centre,
        &mut size,
    );
    if this.shot != DialogShot::PULLED_BACK && this.shot != DialogShot::NODE {
        let target = centre_x as f32;
        repeat_step_while(
            this,
            &steps,
            &mut position,
            &rotation,
            &rect,
            1,
            &mut centre,
            &mut size,
            |c| target < c[0],
        );
        repeat_step_while(
            this,
            &steps,
            &mut position,
            &rotation,
            &rect,
            2,
            &mut centre,
            &mut size,
            |c| c[0] < target,
        );
        let target = 0x72 as f32;
        repeat_step_while(
            this,
            &steps,
            &mut position,
            &rotation,
            &rect,
            3,
            &mut centre,
            &mut size,
            |c| c[1] < target,
        );
        repeat_step_while(
            this,
            &steps,
            &mut position,
            &rotation,
            &rect,
            4,
            &mut centre,
            &mut size,
            |c| target < c[1],
        );
    }
    let mut passes = 0;
    if this.skip_zoom_in == 0 {
        while this.framing_step(
            &steps,
            &mut position,
            &rotation,
            &rect,
            5,
            &mut centre,
            &mut size,
        ) && passes < 10
        {
            passes += 1;
        }
        passes = 0;
    }
    while !this.framing_step(
        &steps,
        &mut position,
        &rotation,
        &rect,
        6,
        &mut centre,
        &mut size,
    ) && passes < 10
    {
        passes += 1;
    }
    this.path[9] = position;
}

/// Repeats the framing step `step` while `wanted` holds for the centre, at most ten times.
#[allow(clippy::too_many_arguments)]
fn repeat_step_while(
    this: &DialogCamera,
    steps: &DialogFramingSteps,
    position: &mut Vec3,
    rotation: &Vec3,
    rect: &PaneEdges,
    step: usize,
    centre: &mut [f32; 2],
    size: &mut [f32; 2],
    wanted: impl Fn(&[f32; 2]) -> bool,
) {
    let mut passes = 0;
    while wanted(centre) && passes != 10 {
        passes += 1;
        this.framing_step(steps, position, rotation, rect, step, centre, size);
    }
}

/// F12. Rebuilds the shot when a rebuild is pending (`func_80801058`); else 3.
#[doc(alias = "func_80801058_ncpoddialog")]
pub fn rebuild_if_pending<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    let this = world.dialog_mut(camera);
    if this.rebuild_pending != 0 {
        this.rebuild_pending = 0;
        return set_dialog_state(world, camera, DialogCameraState::Moving);
    }
    CameraStep::RUNNING
}

/// F14. The frame (pod F25): a pending rebuild, then one step along the path while moving (`ncpoddialog_entrypoint_1`).
#[doc(alias = "ncpoddialog_entrypoint_1")]
pub fn update_dialog_camera<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    let mut result = rebuild_if_pending(world, camera);
    if result == CameraStep::POD_LEFT {
        return result;
    }
    if world.dialog_mut(camera).state == DialogCameraState::Moving {
        result = move_along_path(world, camera);
    }
    result
}

/// F16. The pose of the player's camera (the player camera's for first person and climbing)
/// (`func_808012A0`).
#[doc(alias = "func_808012A0_ncpoddialog")]
pub fn read_camera_pose<W: DialogCameraWorld>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) {
    if world.in_climb_state(player) || world.in_first_person_class(player) {
        world.player_camera_pose(player)
    } else {
        world.view_pose(player)
    }
}

/// F17. The start pose and the first look point (`func_80801310`).
#[doc(alias = "func_80801310_ncpoddialog")]
pub fn set_start_pose<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) {
    let player = world.pod_player(camera);
    let (position, rotation) = read_camera_pose(world, player);
    let this = world.dialog_mut(camera);
    this.start_position = position;
    this.start_rotation = rotation;
    this.start_look_point = position;
    vec3::add_assign_direction(&mut this.start_look_point, -rotation.x, rotation.y, -500.0);
}

/// F19. Map rays from the shot's position to each framed participant's aim point and back (`func_808013C0`).
#[doc(alias = "func_808013C0_ncpoddialog")]
pub fn has_line_of_sight<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) -> bool {
    let this = world.dialog_mut(camera);
    let framed = [this.frames_a(), this.frames_b()];
    let eye = this.path[9];
    let aims = [this.aim_point(0), this.aim_point(1)];
    let mut clear = true;
    for (aim, framed) in aims.into_iter().zip(framed) {
        if !framed {
            continue;
        }
        let mut target = aim;
        let mut from_camera = eye;
        if world.map_ray_hit(&eye, &mut target, SIGHT_SKIP, SIGHT_LENGTH)
            || world.map_ray_hit(&target, &mut from_camera, SIGHT_SKIP, SIGHT_LENGTH)
        {
            clear = false;
        }
    }
    clear
}

/// F20. Map rays along the nine segments of the path (`func_80801504`).
#[doc(alias = "func_80801504_ncpoddialog")]
pub fn path_is_clear<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) -> bool {
    let path = world.dialog_mut(camera).path;
    let mut clear = true;
    for i in 0..9 {
        let mut next = path[i + 1];
        if world.path_ray_hit(camera, i, &mut next) {
            clear = false;
        }
    }
    clear
}

/// F21. One frame along the path, slow at both ends; at the end of the path the event 0x58 and `Holding`
/// (`func_808015CC`). Returns 0, or 4 when the pod was left.
///
/// # Panics
///
/// `"dialog camera: movement without speeds"` for a movement outside 0 to 2 when the path's edges ask for its speeds (the
/// original reads two locals that were never written).
#[doc(alias = "func_808015CC_ncpoddialog")]
pub fn move_along_path<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    let this = world.dialog_mut(camera);
    let speeds = match this.movement.0 {
        2 => Some((10.0_f32, 20.0_f32)),
        0 => Some((125.0, 500.0)),
        1 => Some((5000.0, 5000.0)),
        _ => None,
    };
    let speeds = || speeds.expect("dialog camera: movement without speeds");
    if this.progress < 0.15 {
        let (edge, cruise) = speeds();
        this.speed = remap_clamped(this.progress, 0.0, 0.15, edge, cruise);
    } else if this.progress > 0.85 {
        let (edge, cruise) = speeds();
        this.speed = remap_clamped(this.progress, 0.85, 1.0, cruise, edge);
    }
    if this.progress < 1.0 {
        if this.movement == DialogMove::CUT {
            this.progress = 1.0;
        } else {
            let (progress, speed, path) = (this.progress, this.speed, this.path);
            let delta = world.frame_delta();
            world.dialog_mut(camera).progress =
                parameter_after_arc_length(10, progress, speed * delta, 1.0, &|t| {
                    catmull_rom_derivative(t, &path)
                });
        }
    } else {
        this.progress = 1.0;
        let shot = i32::from(this.shot.0);
        if world.pod_event(camera, EVENT_SHOT_OVER, shot, DialogReply::None) == CameraStep::POD_LEFT
        {
            return CameraStep::POD_LEFT;
        }
        set_dialog_state(world, camera, DialogCameraState::Holding);
    }
    let this = world.dialog_mut(camera);
    this.view_position = catmull_rom_position(this.progress, &this.path);
    this.view_rotation = catmull_rom_position(this.progress, &this.path_rotations);
    let (position, rotation) = (this.view_position, this.view_rotation);
    world.pod_set_pose(camera, &position, &rotation);
    world.pod_set_field_of_view(camera, 40.0);
    CameraStep(0)
}

/// F22. The shot's position and focus, the path's start from the camera and the shot's rotation (`func_808017F4`).
#[doc(alias = "func_808017F4_ncpoddialog")]
pub fn set_up_shot<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) {
    let player = world.pod_player(camera);
    compute_shot(world, camera);
    let (position, rotation) = read_camera_pose(world, player);
    let this = world.dialog_mut(camera);
    this.path[0] = position;
    this.path_rotations[0] = rotation;
    this.path_rotations[0].x = normalize_degrees(this.path_rotations[0].x);
    this.path_rotations[0].y = normalize_degrees(this.path_rotations[0].y);
    let (focus, end) = (this.focus, this.path[9]);
    this.path_rotations[9].y = normalize_degrees(yaw_between_points(&focus, &end));
    this.path_rotations[9].x = normalize_degrees(-pitch_between_points(&focus, &end));
}

/// F32. The position and focus by shot; shot 9 reads the node database (`func_808023B4`).
#[doc(alias = "func_808023B4_ncpoddialog")]
pub fn compute_shot<W: DialogCameraWorld>(world: &mut W, camera: CameraRef) {
    let this = world.dialog_mut(camera);
    let mirror = this.mirrored == 1;
    match this.shot.0 {
        0 | 1 => {
            this.path[9] = this.start_position;
            vec3::set_direction(
                &mut this.focus,
                -this.start_rotation.x,
                this.start_rotation.y,
                500.0,
            );
            vec3::add_assign(&mut this.focus, &this.start_position);
        }
        4 => this.over_the_shoulder(if mirror { -90.0 } else { 90.0 }),
        2 => this.side_on(0, !mirror),
        6 => this.side_on(1, mirror),
        5 => this.close_up(1, if mirror { 10.0 } else { -10.0 }),
        3 => this.close_up(0, if mirror { -10.0 } else { 10.0 }),
        8 => pull_back(this),
        9 => {
            let first = this.aim_point(0);
            this.focus = this.aim_point(1);
            vec3::add_assign(&mut this.focus, &first);
            vec3::scale_assign(&mut this.focus, 0.5);
            let node = i32::from(this.node);
            world.select_node(node);
            if let Some(position) = world.node_position() {
                world.dialog_mut(camera).path[9] = position;
            }
            // The rotation is read into a local the original never uses.
            let _ = world.node_rotation();
        }
        _ => {}
    }
    world.dialog_mut(camera).apply_clearance();
}

/// The pulled-back shot (shot 8): the camera 250 from the middle of the two aim points along the line from where the
/// shot started, the first look point behind the path's start.
fn pull_back(this: &mut DialogCamera) {
    let from = this.start_position;
    let first = this.aim_point(0);
    this.focus = this.aim_point(1);
    vec3::add_assign(&mut this.focus, &first);
    vec3::scale_assign(&mut this.focus, 0.5);
    vec3::subtract(&mut this.path[9], &this.focus, &from);
    vec3::set_length(&mut this.path[9], 250.0);
    vec3::add_assign(&mut this.path[9], &from);
    let rotation = this.path_rotations[0];
    vec3::set_direction(&mut this.look_points[0], -rotation.x, rotation.y, -200.0);
    vec3::add_assign(&mut this.look_points[0], &this.path[0]);
    this.start_look_point = this.look_points[0];
}

/// F38. A new shot and movement; tells the main player (interrupt 100) (`ncpoddialog_entrypoint_9`). The shot is stored as a
/// byte, the mode as a byte, the packed word `mode << 16 | shot` is the interrupt's value.
#[doc(alias = "ncpoddialog_entrypoint_9")]
pub fn set_shot<W: DialogCameraWorld>(world: &mut W, camera: CameraRef, shot: i32, mode: i32) {
    if world.dialog_mut(camera).shot == DialogShot::NONE {
        set_start_pose(world, camera);
    }
    let this = world.dialog_mut(camera);
    if shot == i32::from(this.shot.0) && this.moved == 0 {
        return;
    }
    this.moved = 0;
    this.shot = DialogShot(shot as i8);
    this.movement = DialogMove(mode as u8);
    let (stored_shot, movement) = (this.shot, this.movement);
    world.send_main_player_interrupt(INTERRUPT_SHOT, mode.wrapping_shl(16) | shot);
    if (stored_shot == DialogShot::CURRENT_VIEW && movement == DialogMove::CUT)
        || stored_shot == DialogShot::LEAVE
    {
        if world.pod_event(
            camera,
            EVENT_SHOT_OVER,
            i32::from(stored_shot.0),
            DialogReply::None,
        ) != CameraStep::POD_LEFT
        {
            set_dialog_state(world, camera, DialogCameraState::Holding);
        }
    } else {
        world.dialog_mut(camera).rebuild_pending = 1;
    }
}
