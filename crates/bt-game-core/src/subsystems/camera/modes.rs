//! `subsystems::camera::modes`: a root declared by wave 4d's step 4d-0; it holds the `pub mod` lines of the
//! files that the 4d plans fill below it.
//!
//! Unit `l1/modes` (plan `l1/modes.md`) adds the shared items of the ability modes below the declarations:
//! the world bound [`ModeWorld`] with its narrow trait [`ModePlayerWorld`] (the waypoint routing, once a second
//! narrow trait, is `waypoint::route` since unit `l1/modes_placed`), the
//! component word [`ReservedWord`], the empty hook [`empty_hook`] that every mode-table row without a body
//! names, and the helpers [`dynamic_mut`], [`orbit`] and [`look_from`].
//!
//! Provenance: the TUs `nc/ba/bee.c`, `climb.c`, `die.c`, `dive.c`, `fly.c`, `glide.c`, `ledge.c`, `sub.c`,
//! `suck.c`, `swim.c` and `kaztorp.c` (and `string.c`'s enter, a copy of the ledge's). `glide.c` has no module:
//! its three functions are copies of fly's (and the empty hook), so `fly` carries their aliases (PORTING_GUIDE
//! §6.7). The `ncba…_entrypoint_0` size functions of the climb, die, dive, fly and swim components are dropped
//! (D-20: the components are typed fields of the dynamic camera). The forwards (`func_8080…`, one call to the
//! target's focus or the player's target sphere each) are merged into their callers' calls.

use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::{EngineWorld, PlayerWorld};
use crate::actors::player::PlayerSlot;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::climb_target::ClimbKind;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::camera::dynamic::{DynamicCamera, dynamic_of_mut};
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::GeometryWorld;
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::vec3::{self, Vec3};

pub mod bee;
pub mod climb;
pub mod death;
pub mod dive;
pub mod dolly;
pub mod first_person;
pub mod fixed_pos_rot;
pub mod fixed_position;
pub mod fly;
pub mod glide;
pub mod jiggy_jig;
pub mod ledge;
pub mod pan;
pub mod pivot;
pub mod spiral;
pub mod spline;
pub mod string;
pub mod submarine;
pub mod suck;
pub mod swim;
pub mod talon_torpedo;
pub mod target;
pub mod waypoint;

/// What the player's record tells a camera that follows a thrust or a swim: the speed of the movement
/// (`_bamovethrust_entrypoint_6`, `_baswim_entrypoint_14`), the player's pitch (`func_8009BFCC`) and its yaw
/// (`yaw_get`). The three are one service call: the original looks the record up once (`func_800F53D0`) and
/// reads the three from it in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModePlayerMotion {
    pub speed: f32,
    pub pitch: f32,
    pub yaw: f32,
}

/// The player's data the modes read through its record (4c's getters under the narrow trait of this unit;
/// each method stands for the record's lookup `func_800F53D0` and the getter(s) named). The real world
/// implements every method by the 4c function named in its doc.
pub trait ModePlayerWorld {
    /// `func_800F53D0`, `func_8009861C`. The kind of the player's climb target.
    fn climb_kind(&mut self, player: PlayerSlot) -> ClimbKind;
    /// `func_800F5E7C` (4c's `surface_height_of`, which `PlayerWorld` also names; this narrow trait asks for it
    /// under its own name so that the modes' test worlds need not answer the wide trait). The height of the
    /// surface above the player.
    fn player_surface_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F5F7C` (4c's `height_of`, as above). The player's height.
    fn player_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F5628` (4c's `floor_height_of`, as above). The height of the floor under the player.
    fn player_floor_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F71D4` (4c's `water_byte_of`, as above, read as a flag). Whether the player's water byte
    /// is set.
    fn player_in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F53D0`, `_bamovethrust_entrypoint_6`, `func_8009BFCC`, `yaw_get`. The player's thrust.
    fn thrust_motion(&mut self, player: PlayerSlot) -> ModePlayerMotion;
    /// `func_800F53D0`, `_baswim_entrypoint_14`, `func_8009BFCC`, `yaw_get`. The player's swim.
    fn swim_motion(&mut self, player: PlayerSlot) -> ModePlayerMotion;
    /// `func_800F53D0`, `func_80092BC4`. Whether the drawn yaw is overridden (the byte as it is).
    fn yaw_override_on(&mut self, player: PlayerSlot) -> u8;
    /// `func_800F53D0`, `func_80092BD0`. The yaw the drawn yaw is overridden with.
    fn yaw_override(&mut self, player: PlayerSlot) -> f32;
}

/// The world of the modes.
pub trait ModeWorld:
    CameraState
    + CameraWorld
    + PlayerWorld
    + AppearanceWorld
    + LifecycleWorld
    + PartyWorld
    + EngineWorld
    + CollisionWorld
    + GeometryWorld
    + ViewWorld
    + ModePlayerWorld
{
}

impl<W> ModeWorld for W where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + AppearanceWorld
        + LifecycleWorld
        + PartyWorld
        + EngineWorld
        + CollisionWorld
        + GeometryWorld
        + ViewWorld
        + ModePlayerWorld
{
}

/// T1. A component word nothing reads or writes (climb, fly, swim, pivot: their size function's four bytes)
/// \[kept for the adapter's layout\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReservedWord(pub u32);

/// F1. The empty hooks \[merged, PORTING_GUIDE §6.7: functions with no body; the rows of the mode table name
/// this one\].
#[doc(alias = "ncbabee_entrypoint_1")]
#[doc(alias = "ncbaclimb_entrypoint_2")]
#[doc(alias = "ncbadie_entrypoint_2")]
#[doc(alias = "ncbafly_entrypoint_2")]
#[doc(alias = "ncbaglide_entrypoint_1")]
#[doc(alias = "ncbaledge_entrypoint_1")]
#[doc(alias = "ncbasub_entrypoint_0")]
#[doc(alias = "ncbasuck_entrypoint_1")]
#[doc(alias = "ncbaswim_entrypoint_1")]
#[doc(alias = "ncbakaztorp_entrypoint_0")]
#[doc(alias = "ncbadolly_entrypoint_2")]
#[doc(alias = "ncbafixpos_entrypoint_2")]
#[doc(alias = "ncbajig_entrypoint_2")]
#[doc(alias = "ncbapan_entrypoint_2")]
#[doc(alias = "ncbapivot_entrypoint_2")]
#[doc(alias = "ncbaspiral_entrypoint_2")]
#[doc(alias = "ncbastring_entrypoint_2")]
#[doc(alias = "ncbatarget_entrypoint_2")]
pub fn empty_hook<W>(_world: &mut W, _camera: CameraRef) {}

/// F2 (helper). The dynamic camera of `camera` (the modes run only from its update and its mode changes, so
/// it exists).
///
/// # Panics
///
/// "the camera of a slot has no dynamic camera" as `dynamic_of_mut`.
pub fn dynamic_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut DynamicCamera {
    dynamic_of_mut(world, camera)
}

/// F3 (helper). From the position to `focus`: the offset (position minus focus), its length, and its pitch
/// and yaw in an angle vector whose roll is 0 (`pitch_and_yaw_of_vector` leaves it alone).
///
/// # Panics
///
/// As [`pitch_and_yaw_of_vector`].
pub fn orbit<W: CameraState>(world: &mut W, camera: CameraRef, focus: &Vec3) -> (Vec3, f32, Vec3) {
    let position = dynamic_mut(world, camera).position();
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, focus);
    let length = vec3::length(&offset);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    (offset, length, angles)
}

/// F4 (helper). The common tail: the rotation from `point` to the position
/// ([`DynamicCamera::rotation_from`]), stored as the rotation.
///
/// # Panics
///
/// As [`DynamicCamera::rotation_from`].
pub fn look_from<W: CameraState>(world: &mut W, camera: CameraRef, point: &Vec3) {
    let dynamic = dynamic_mut(world, camera);
    let rotation = dynamic.rotation_from(point);
    dynamic.set_rotation(&rotation);
}

/// F5 (helper). The point at `distance` from `focus` in the direction of `angles` (pitch, yaw): the orbit's
/// new camera position (`set_direction_from_angles`, then the sum with the focus).
pub fn orbit_point(focus: &Vec3, angles: &Vec3, distance: f32) -> Vec3 {
    let mut offset = Vec3::ZERO;
    vec3::set_direction_from_angles(&mut offset, angles, distance);
    let mut point = Vec3::ZERO;
    vec3::add(&mut point, focus, &offset);
    point
}

/// F6 (helper). The obstruction test the orbits make after a follow that moved the camera: the collision
/// blocked long, or `focus` farther than 1.5 times the distance's maximum from the camera's position. The
/// second is asked only when the first is not (the first counts frames).
pub fn obstructed<W: CameraState>(world: &mut W, camera: CameraRef, focus: &Vec3) -> bool {
    let dynamic = dynamic_mut(world, camera);
    if dynamic.collision.blocked_long() {
        return true;
    }
    let position = dynamic.position();
    dynamic.distance.is_too_far(&position, focus)
}

/// The yaw of a direction for the modes that keep it: the original's yaw function answers 0 for a zero vector
/// (the port's answers `None`).
pub(super) fn yaw_or_zero(yaw: Option<f32>) -> f32 {
    yaw.unwrap_or(0.0)
}

// ---- unit `l1/modes_placed`: the narrow trait of the placed modes ----
//
// The camera-database reads that the starts of the dolly, the fixed-position and the spiral mode make through
// the node a volume names, and the spiral's prop lookup. The node reads are the `_cadbfunc_entrypoint_*`
// getters that `l1/node_db` types as `Option` methods of the node database; the real world implements each
// method by the database's getter named in its doc. A getter answers `None` when the selected node's kind has
// no such field: the original then leaves its output local unwritten and reads it \[D\], and the starts panic
// (DEVIATIONS row V12, a glitch candidate: 4b-3's volume dispatch calls each start only for a node of its
// kind). The node's position and number are `CameraWorld`'s `node_position` and `node_number`.

/// What the placed modes ask of the world beyond [`ModeWorld`].
pub trait PlacedModeWorld {
    /// `_cadbfunc_entrypoint_29`. One of the selected node's flags (1 and 2 are asked), as the word it
    /// stores; `None` for a kind without that flag.
    fn node_flag(&mut self, index: i32) -> Option<i32>;
    /// `_cadbfunc_entrypoint_4`. The selected node's target point.
    fn node_target(&mut self) -> Option<Vec3>;
    /// `_cadbfunc_entrypoint_6`. The selected node's spring (stiffness, damping).
    fn node_spring(&mut self) -> Option<(f32, f32)>;
    /// `_cadbfunc_entrypoint_8`. The selected node's alternate spring.
    fn node_alternate_spring(&mut self) -> Option<(f32, f32)>;
    /// `_cadbfunc_entrypoint_18`. The selected node's near distance.
    fn node_near(&mut self) -> Option<f32>;
    /// `_cadbfunc_entrypoint_20`. The selected node's far distance.
    fn node_far(&mut self) -> Option<f32>;
    /// `_gccubesearch_entrypoint_1`. The first prop with the id, searching near `position` first; `None`
    /// without such a prop.
    fn first_prop_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. Where a node prop stands.
    fn prop_place(&mut self, prop: NodePropRef) -> Vec3;
}

/// A field the start reads from the selected node. The original leaves its output local unwritten for a
/// node whose kind has no such field and reads it: `None` panics "`mode` start: node without `field`" (row
/// V12 of DEVIATIONS, a glitch candidate).
pub(crate) fn node_field<T>(read: Option<T>, mode: &str, field: &str) -> T {
    read.unwrap_or_else(|| panic!("{mode} start: node without {field}"))
}

#[cfg(test)]
mod tests {
    use super::{ModePlayerMotion, ReservedWord, node_field, yaw_or_zero};

    #[test]
    fn the_reserved_word_and_the_motion_start_at_zero() {
        assert_eq!(ReservedWord::default(), ReservedWord(0));
        assert_eq!(ModePlayerMotion::default().speed, 0.0);
    }

    #[test]
    fn a_field_the_node_has_is_taken() {
        assert_eq!(node_field(Some(3), "dolly", "flag 1"), 3);
    }

    #[test]
    #[should_panic(expected = "dolly start: node without flag 1")]
    fn a_node_without_the_field_panics_with_the_mode_and_the_field() {
        node_field::<i32>(None, "dolly", "flag 1");
    }

    #[test]
    #[should_panic(expected = "fixed position start: node without alternate spring")]
    fn the_fixed_position_names_itself() {
        node_field::<(f32, f32)>(None, "fixed position", "alternate spring");
    }

    #[test]
    fn a_zero_vector_has_the_yaw_zero() {
        assert_eq!(yaw_or_zero(None), 0.0);
        assert_eq!(yaw_or_zero(Some(12.5)), 12.5);
    }
}
