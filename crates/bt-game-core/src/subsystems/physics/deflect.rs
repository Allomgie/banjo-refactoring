//! `subsystems::physics::deflect` (TU `su/deflect.c`, overlay `sudeflect`): the keep-out volume around an
//! actor (plan `l9/deflect.md`).
//!
//! A volume (a sphere, a cylinder or a box, [`KeepOutVolume`]) and a mask ([`KeepOutMask`]) say what is kept
//! out of it: the players in play are pushed out and remembered ([`KeepOut`]), the main camera is
//! deflected (sphere and cylinder only), and the eggs and the actors of marker kind
//! [`PROJECTILE_MARKER_KIND`] in the 27 cubes around the centre get message 5 (eggs with argument 0,
//! the others with -1). The result is the mask of the parts that hit something. A fourth entry keeps
//! the players out of a turned box; a fifth pushes the players the last call caught, unless they are
//! in a state that does not let them be pushed.
//!
//! # Provenance
//!
//! | Original | Rust |
//! |---|---|
//! | `sudeflect_entrypoint_0` | [`keep_out_of_sphere`] (body: `keep_out`) |
//! | `sudeflect_entrypoint_1` | [`keep_out_of_cylinder`] (body: `keep_out`) |
//! | `sudeflect_entrypoint_2` | [`keep_out_of_box`] (body: `keep_out`) |
//! | `sudeflect_entrypoint_3` | [`keep_out_of_turned_box`] |
//! | `sudeflect_entrypoint_4` | [`push_caught_players`] |
//! | `func_80800630_sudeflect` | `may_push` |
//! | `func_808006A4`, `_808007F4`, `_80800940`, `_80800A98`, `_80800BEC`, `_80800D14` | `deflect_in_cubes` (one walk: the six differ in the marker test, the margin, the message's argument and the shape's test) |
//! | `func_80800E44_sudeflect`, `func_80800ECC_sudeflect` | [`KeepOutVolume::holds`] (the cylinder's and the box's arm; the sphere's arm is the walks' own test) |
//! | `B_80801020` words 1 to 9 | [`KeepOut`] (`Physics::deflect`) |
//!
//! Word 0 of `B_80801020` (the list of cubes) lives only during a call and is 0 after every call of
//! the first three entries: the port keeps the list local (O10). The entries that the original reads
//! without an argument (the cube search of `_0` and `_1`) get the centre, which is what the first
//! register holds there (\[D\]).
//!
//! # Equivalence decisions
//!
//! The callees of other units are one narrow trait, [`DeflectWorld`], with a method per original
//! callee (the pushes of 4c, the camera's two deflections of 4b-3, the cube search and the cube
//! props, the marker lookups, the egg test, the message). The concrete world implements it by
//! calling those items; the oracle's adapter stubs and logs them.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::props::cube_prop::CubeProp;
use crate::actors::player::{AttackKind, PlayerSlot, TransformationId};
use crate::subsystems::physics::PhysicsState;
use crate::world::spatial::CubeRef;
use bt_core::math::geometry::{is_point_in_circle_xz, spheres_overlap};
use bt_core::math::vec3::Vec3;

/// The marker kind of the actors the keep-out deflects with the mask's bit 0x10 (provisional name,
/// plan N43: what kind 0x27A is stays open).
pub const PROJECTILE_MARKER_KIND: u32 = 0x27A;
/// The margin of the eggs' test (a sphere around the actor's position).
pub const EGG_MARGIN: f32 = 38.0;
/// The margin of the 0x27A actors' test.
pub const PROJECTILE_MARGIN: f32 = 40.0;
/// The message the keep-out sends to what it deflects.
const DEFLECTED: Message = Message(5);
/// The transformation whose player may be pushed at once (the clockwork Kazooie's).
const PUSHABLE_TRANSFORMATION: TransformationId = TransformationId(0x11);

/// The keep-out record of the last call: the players it pushed (T30, `B_80801020` words 1 to 9).
/// `Physics::deflect` holds it; the root re-exports the type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepOut {
    /// Words 1 to 8: the players the last keep-out pushed, in slot order; entries from `caught_count` on
    /// are the older calls' (the original leaves them in place).
    pub caught: [PlayerSlot; 8],
    /// Word 9: how many of `caught` are valid.
    pub caught_count: i32,
}

/// What a keep-out keeps out (T31): the sum of the parts' bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepOutMask(pub u32);

impl KeepOutMask {
    /// The players in play.
    pub const PLAYERS: KeepOutMask = KeepOutMask(0x2);
    /// The main camera.
    pub const CAMERA: KeepOutMask = KeepOutMask(0x4);
    /// The eggs.
    pub const EGGS: KeepOutMask = KeepOutMask(0x8);
    /// The actors of marker kind [`PROJECTILE_MARKER_KIND`] (the name is provisional).
    pub const PROJECTILES: KeepOutMask = KeepOutMask(0x10);

    /// Whether any bit of the part is set.
    pub fn has(self, part: KeepOutMask) -> bool {
        self.0 & part.0 != 0
    }

    /// Whether the cube search is needed (the mask's 0x18 bits).
    fn needs_cubes(self) -> bool {
        self.0 & (Self::EGGS.0 | Self::PROJECTILES.0) != 0
    }
}

/// The three volumes of the first three entries (T32).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeepOutVolume {
    /// A sphere about the centre raised by `y_offset`.
    Sphere {
        centre: Vec3,
        y_offset: f32,
        radius: f32,
    },
    /// A vertical cylinder about the centre, up to `y_max` and down to `y_min` (relative to the centre).
    Cylinder {
        centre: Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
    },
    /// The box between two corners.
    Box { min: Vec3, max: Vec3 },
}

impl KeepOutVolume {
    /// The point the cube search starts from: the centre (the box's is the middle of its corners,
    /// per axis `min + (max - min) * 0.5`).
    fn cube_centre(&self) -> Vec3 {
        match *self {
            KeepOutVolume::Sphere { centre, .. } | KeepOutVolume::Cylinder { centre, .. } => centre,
            KeepOutVolume::Box { min, max } => Vec3 {
                x: min.x + (max.x - min.x) * 0.5,
                y: min.y + (max.y - min.y) * 0.5,
                z: min.z + (max.z - min.z) * 0.5,
            },
        }
    }

    /// Whether a position, grown by the margin, touches the volume: the sphere's overlap test
    /// (`func_800F0008`), the cylinder's band and circle (`func_80800E44_sudeflect`) or the box's faces
    /// (`func_80800ECC_sudeflect`; equality excludes).
    #[doc(alias = "func_80800E44_sudeflect")]
    #[doc(alias = "func_80800ECC_sudeflect")]
    pub fn holds(&self, position: &Vec3, margin: f32) -> bool {
        match *self {
            KeepOutVolume::Sphere {
                centre,
                y_offset,
                radius,
            } => {
                let raised = Vec3 {
                    y: centre.y + y_offset,
                    ..centre
                };
                spheres_overlap(&raised, radius, position, margin)
            }
            KeepOutVolume::Cylinder {
                centre,
                y_max,
                y_min,
                radius,
            } => {
                let dy = position.y - centre.y;
                if y_max < dy - margin || dy + margin < y_min {
                    return false;
                }
                is_point_in_circle_xz(&centre, radius + margin, position)
            }
            KeepOutVolume::Box { min, max } => box_touches(&min, &max, position, margin),
        }
    }
}

/// The box's test: the position grown by the margin on every axis overlaps the box on y, x and z
/// (an overlap needs the grown extent to pass the face; touching does not count).
fn box_touches(min: &Vec3, max: &Vec3, position: &Vec3, margin: f32) -> bool {
    let low = Vec3 {
        x: position.x - margin,
        y: position.y - margin,
        z: position.z - margin,
    };
    let high = Vec3 {
        x: position.x + margin,
        y: position.y + margin,
        z: position.z + margin,
    };
    if low.y >= max.y || high.y <= min.y {
        return false;
    }
    let overlaps =
        |low: f32, high: f32, min: f32, max: f32| !(low - max >= 0.0 || high - min <= 0.0);
    overlaps(low.x, high.x, min.x, max.x) && overlaps(low.z, high.z, min.z, max.z)
}

/// What the keep-out asks of the world: one method per callee in another unit.
pub trait DeflectWorld: PhysicsState {
    /// `func_800F6438`. Whether the slot holds a player in play.
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F4F34`. Pushes the player out of a sphere about the centre raised by `height`; whether
    /// it pushed (the original returns what the push of 4b-2 returns, which its callers here test).
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool;
    /// `func_800F4EC8`. Pushes the player out of a cylinder; whether it pushed.
    fn push_out_of_cylinder(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_800F4D18`. Pushes the player out of a box; whether it pushed.
    fn push_out_of_box(&mut self, player: PlayerSlot, min: &Vec3, max: &Vec3) -> bool;
    /// `func_800F4E5C`. Pushes the player out of a box turned about a position; whether it pushed.
    fn push_out_of_turned_box(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        rotation: &Vec3,
        min: &Vec3,
        max: &Vec3,
    ) -> bool;
    /// `func_800A52E0`. Deflects the main camera from a sphere.
    fn deflect_camera_from_sphere(&mut self, centre: &Vec3, height: f32, radius: f32);
    /// `func_800A5298`. Deflects the main camera from a cylinder.
    fn deflect_camera_from_cylinder(&mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32);
    /// `func_800BE3F8`. The cubes with props among the 27 around a position.
    fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
    /// `func_800E9E88`, `func_800E9EB4`. The props of a cube, in order.
    fn cube_props(&mut self, cube: CubeRef) -> Vec<CubeProp>;
    /// `sueggmisc_entrypoint_0`. Whether the marker is an egg's.
    fn is_egg(&mut self, marker: MarkerId) -> bool;
    /// The marker's kind (the top ten bits of its packed word, `unk24 >> 22`).
    fn marker_kind(&mut self, marker: MarkerId) -> u32;
    /// `func_80106790`. The actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// The actor's lifecycle bit 17 (`unk64_17`, marked for deletion).
    fn is_pending_delete(&mut self, actor: ActorIndex) -> bool;
    /// The actor's position.
    fn actor_position(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_8010108C`. Sends a message to an actor.
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32);
    /// `func_800F6720`. Whether the player is in the first-person family of states.
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5410`. The player's transformation.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F52B8` (target 0). The player's attack on no target.
    fn attack_on_nothing(&mut self, player: PlayerSlot) -> AttackKind;
    /// `func_800F7700`. A push without damage from a point.
    fn push_from_point(&mut self, player: PlayerSlot, kind: i32, from: &Vec3);
}

/// Pushes what the mask selects out of a sphere: the parts that hit something.
#[doc(alias = "sudeflect_entrypoint_0")]
pub fn keep_out_of_sphere<W: DeflectWorld>(
    world: &mut W,
    centre: &Vec3,
    y_offset: f32,
    radius: f32,
    mask: KeepOutMask,
) -> KeepOutMask {
    let volume = KeepOutVolume::Sphere {
        centre: *centre,
        y_offset,
        radius,
    };
    keep_out(world, &volume, mask)
}

/// Pushes what the mask selects out of a cylinder: the parts that hit something.
#[doc(alias = "sudeflect_entrypoint_1")]
pub fn keep_out_of_cylinder<W: DeflectWorld>(
    world: &mut W,
    centre: &Vec3,
    y_max: f32,
    y_min: f32,
    radius: f32,
    mask: KeepOutMask,
) -> KeepOutMask {
    let volume = KeepOutVolume::Cylinder {
        centre: *centre,
        y_max,
        y_min,
        radius,
    };
    keep_out(world, &volume, mask)
}

/// Pushes what the mask selects out of a box (no camera): the parts that hit something.
#[doc(alias = "sudeflect_entrypoint_2")]
pub fn keep_out_of_box<W: DeflectWorld>(
    world: &mut W,
    min: &Vec3,
    max: &Vec3,
    mask: KeepOutMask,
) -> KeepOutMask {
    let volume = KeepOutVolume::Box {
        min: *min,
        max: *max,
    };
    keep_out(world, &volume, mask)
}

/// The shared body of the first three entries: the count reset, the cube list (when the mask has 8
/// or 0x10), the players, the camera, the eggs, the 0x27A actors.
fn keep_out<W: DeflectWorld>(
    world: &mut W,
    volume: &KeepOutVolume,
    mask: KeepOutMask,
) -> KeepOutMask {
    let mut hit = KeepOutMask(0);
    world.physics_mut().deflect.caught_count = 0;
    let cubes = if mask.needs_cubes() {
        world.cubes_around(&volume.cube_centre())
    } else {
        Vec::new()
    };
    if mask.has(KeepOutMask::PLAYERS) && push_players_out(world, volume) {
        hit.0 |= KeepOutMask::PLAYERS.0;
    }
    if mask.has(KeepOutMask::CAMERA) {
        deflect_camera(world, volume);
    }
    if mask.has(KeepOutMask::EGGS) && deflect_in_cubes(world, &cubes, volume, true) != 0 {
        hit.0 |= KeepOutMask::EGGS.0;
    }
    if mask.has(KeepOutMask::PROJECTILES) && deflect_in_cubes(world, &cubes, volume, false) != 0 {
        hit.0 |= KeepOutMask::PROJECTILES.0;
    }
    hit
}

/// Pushes every player in play out of the volume, in slot order, and remembers those it pushed; whether
/// any was.
fn push_players_out<W: DeflectWorld>(world: &mut W, volume: &KeepOutVolume) -> bool {
    let mut any = false;
    for slot in 0..PlayerSlot::COUNT {
        let player = PlayerSlot(slot);
        if world.is_present(player) && push_player(world, player, volume) {
            remember(world, player);
            any = true;
        }
    }
    any
}

/// The volume's own push of one player; whether it pushed.
fn push_player<W: DeflectWorld>(world: &mut W, player: PlayerSlot, volume: &KeepOutVolume) -> bool {
    match *volume {
        KeepOutVolume::Sphere {
            centre,
            y_offset,
            radius,
        } => world.push_out_of_sphere(player, &centre, y_offset, radius),
        KeepOutVolume::Cylinder {
            centre,
            y_max,
            y_min,
            radius,
        } => world.push_out_of_cylinder(player, &centre, y_max, y_min, radius),
        KeepOutVolume::Box { min, max } => world.push_out_of_box(player, &min, &max),
    }
}

/// Appends a player to the caught list.
fn remember<W: DeflectWorld>(world: &mut W, player: PlayerSlot) {
    let keep = &mut world.physics_mut().deflect;
    keep.caught[keep.caught_count as usize] = player;
    keep.caught_count += 1;
}

/// Deflects the main camera from a sphere or a cylinder; the box has no camera push.
fn deflect_camera<W: DeflectWorld>(world: &mut W, volume: &KeepOutVolume) {
    match *volume {
        KeepOutVolume::Sphere {
            centre,
            y_offset,
            radius,
        } => world.deflect_camera_from_sphere(&centre, y_offset, radius),
        KeepOutVolume::Cylinder {
            centre,
            y_max,
            y_min,
            radius,
        } => world.deflect_camera_from_cylinder(&centre, y_max, y_min, radius),
        KeepOutVolume::Box { .. } => {}
    }
}

/// Sends message 5 to every egg (`eggs`: argument 0) or every actor of kind 0x27A (argument -1) whose
/// position touches the volume, over the props of the cubes in the search's order; how many.
#[doc(alias = "func_808006A4_sudeflect")]
#[doc(alias = "func_808007F4_sudeflect")]
#[doc(alias = "func_80800940_sudeflect")]
#[doc(alias = "func_80800A98_sudeflect")]
#[doc(alias = "func_80800BEC_sudeflect")]
#[doc(alias = "func_80800D14_sudeflect")]
fn deflect_in_cubes<W: DeflectWorld>(
    world: &mut W,
    cubes: &[CubeRef],
    volume: &KeepOutVolume,
    eggs: bool,
) -> i32 {
    let (margin, argument) = if eggs {
        (EGG_MARGIN, 0)
    } else {
        (PROJECTILE_MARGIN, -1)
    };
    let mut count = 0;
    for &cube in cubes {
        for prop in world.cube_props(cube) {
            if !prop.flags.is_marker() {
                continue;
            }
            let marker = prop
                .marker()
                .expect("a marker's prop in a cube holds its marker");
            let wanted = if eggs {
                world.is_egg(marker)
            } else {
                world.marker_kind(marker) == PROJECTILE_MARKER_KIND
            };
            if !wanted {
                continue;
            }
            let actor = world.actor_of_marker(marker);
            if world.is_pending_delete(actor) {
                continue;
            }
            let position = world.actor_position(actor);
            if volume.holds(&position, margin) {
                count += 1;
                world.send_message(actor, DEFLECTED, argument);
            }
        }
    }
    count
}

/// Keeps the players out of a box turned about a position (mask bit 2 only); the parts that hit
/// something. The cube list and the camera are not touched.
#[doc(alias = "sudeflect_entrypoint_3")]
pub fn keep_out_of_turned_box<W: DeflectWorld>(
    world: &mut W,
    position: &Vec3,
    rotation: &Vec3,
    min: &Vec3,
    max: &Vec3,
    mask: KeepOutMask,
) -> KeepOutMask {
    let mut hit = KeepOutMask(0);
    world.physics_mut().deflect.caught_count = 0;
    if mask.has(KeepOutMask::PLAYERS) {
        for slot in 0..PlayerSlot::COUNT {
            let player = PlayerSlot(slot);
            if world.is_present(player)
                && world.push_out_of_turned_box(player, position, rotation, min, max)
            {
                remember(world, player);
                hit.0 |= KeepOutMask::PLAYERS.0;
            }
        }
    }
    hit
}

/// Pushes back the players the last keep-out caught, unless they are in a state that does not let them
/// be pushed; the push is of the given kind, from the point.
#[doc(alias = "sudeflect_entrypoint_4")]
pub fn push_caught_players<W: DeflectWorld>(world: &mut W, kind: i32, from: &Vec3) {
    let count = world.physics().deflect.caught_count;
    for index in 0..count {
        let player = world.physics().deflect.caught[index as usize];
        if may_push(world, player) {
            world.push_from_point(player, kind, from);
        }
    }
}

/// Whether the player may be pushed: in the first-person family, as the clockwork Kazooie, or
/// attacking with a beak buster or a bill drill.
#[doc(alias = "func_80800630_sudeflect")]
fn may_push<W: DeflectWorld>(world: &mut W, player: PlayerSlot) -> bool {
    if world.in_first_person_family(player) {
        return true;
    }
    if world.transformation_of(player) == PUSHABLE_TRANSFORMATION {
        return true;
    }
    let attack = world.attack_on_nothing(player);
    attack == AttackKind::BEAK_BUSTER || attack == AttackKind::BILL_DRILL
}

#[cfg(test)]
mod tests;
