//! The clip planes of a camera: the six probes that keep the near plane
//! clear of walls (`core2/1EED8E0.c`).
//!
//! The records `g3/controller.md` T6 and T7, which
//! [`Camera::clip`](super::controller::Camera::clip) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the block's creation
//! ([`ClipPlanes::new`], `func_80114BD4`), its small accessors and stores
//! ([`ClipPlanes::nearest_probe`], [`ClipPlanes::near_and_far`],
//! [`ClipPlanes::store_triangle`]: `func_80113FF0`, `func_80114C9C`,
//! `func_80114CF4`) and the two probes of the walls that only ask the view
//! ([`probe_end`], [`lower_to_sphere`]: `func_8011413C`, `func_801143A4`).
//! `func_80114C7C` (the free) is the drop of the field and `func_80114CD4`
//! (the defragmentation) is dropped: the block is inline in `Camera` and the
//! heap becomes Rust ownership (D-20). Step K1a (unit `k1a_camera`) ported one
//! probe of a frame ([`probe`], `func_80114184`) and the lowering for the marker
//! actors ([`lower_to_markers`], `func_8011458C`). [`target_radius_factor`]
//! (`func_80114444`) takes the player's slot, which the plan's signature lacks
//! (D-4b-3: the original passes its own argument on to `func_800F5410`). Step
//! K1b (unit `k1b_camera_a`) ported the lowering for the other players
//! ([`lower_to_players`], `func_8011447C`). The rest of that plan's functions
//! are ported by the rest of that plan.
//!
//! Step 4b-rest (unit `rest_camera_controller`) ported the two near overrides
//! ([`ClipPlanes::set_near_override`], [`ClipPlanes::set_near_once`]:
//! `func_80114CB0`, `func_80114CC0`).
//!
//! Step K1b-b (unit `k1b_camera_b`) ported [`near_from_surroundings`]
//! (`func_80114774`) and [`update_planes`] (`func_8011490C`). The plan's C6 takes the
//! clip planes out of the camera for the call; the port works on a copy (the planes
//! are `Copy`) and stores it back, which is the same where the call does not fail.
//!
//! Equivalence decisions:
//! - The original's block comes from the heap and `func_80114BD4` does not
//!   write the near and far planes or the stored triangle; they are written
//!   before every read (C5), so the port starts them at 0.
//! - `func_8011413C` and `func_80114C9C` write through out-pointers; the port
//!   returns what they write (O6).

use crate::actors::framework::markers::bounds;
use crate::actors::framework::world::{ActorWorld, ModelWorld, PlayerWorld, ScreenEffectWorld};
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::camera::components::player_target_sphere;
use crate::subsystems::camera::controller::view_of;
use crate::subsystems::camera::dynamic::dynamic_of;
use crate::subsystems::camera::{CameraRef, CameraState, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::world::scene::SceneWorld;
use crate::world::spatial::{GridWorld, SurfaceFlags};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{max_f32, min_f32};
use bt_core::math::spatial::farthest_corner_distance;
use bt_core::math::vec3::{self, IntVec3, Vec3};
use bt_render::effects::transition_objects::main_transition_distance;
use bt_render::gfx::split_screen::ViewHandle;

// =================================================================== clip planes (1EED8E0)

/// The number of probe records: six directions in a ring and the stored
/// triangle's.
pub const PROBE_COUNT: usize = 7;

/// The ring's length: the record after it holds the stored triangle.
pub const PROBE_RING: usize = 6;

/// T6 \[fixed\]. The clip planes of a camera (`heap_alloc` by `func_80114BD4`,
/// 0x9C bytes) [D-20: inline in `Camera`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipPlanes {
    /// +0x00: the next ring record (0 to 5).
    pub ring_position: i16,
    /// +0x02: every hit so far is a wall of water or a wall \[O1\].
    pub near_wall: bool,
    /// +0x03: a triangle is stored this frame \[O1\].
    pub has_triangle: bool,
    /// +0x04: the override lasts one frame \[O1\].
    pub override_once: bool,
    /// +0x08: the near plane's override; 0 is none.
    pub near_override: f32,
    /// +0x0C, +0x10.
    pub near: f32,
    pub far: f32,
    /// +0x14: the stored triangle's vertices, +0x38 its flags, +0x3C its
    /// normal (`store_triangle`).
    pub triangle: [Vec3; 3],
    pub triangle_flags: SurfaceFlags,
    pub triangle_normal: Vec3,
    /// +0x48: the probe records, 12 bytes each.
    pub probes: [ProbeRecord; PROBE_COUNT],
}

/// T7 \[fixed\]. A probe's record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeRecord {
    /// +0: the surface's flags, 0 for no hit.
    pub flags: SurfaceFlags,
    /// +4: the distance, -1 for no hit.
    pub distance: f32,
    /// +8: \[O1: stored 0/1, tested\].
    pub valid: bool,
}

/// The distance a probe record holds for no hit.
const NO_HIT_DISTANCE: f32 = -1.0;

/// The flag of a surface the camera does not keep (bit 18).
const IGNORED_SURFACE: SurfaceFlags = SurfaceFlags::CAMERA_IGNORED;

/// The direction product under which the view counts as looking at the stored
/// triangle's plane.
const FACING_LIMIT: f32 = 0.1;

impl ClipPlanes {
    /// F30 \[fixed\]. The cleared state (ring 0, flags clear, no override,
    /// every record empty). \[D: the original has no return statement; the
    /// block's address stays in `$v0`, which the caller stores. The near, far
    /// and triangle are not set: written before every read (C5).\]
    #[doc(alias = "func_80114BD4")]
    pub fn new() -> Self {
        let empty = ProbeRecord {
            flags: SurfaceFlags(0),
            distance: NO_HIT_DISTANCE,
            valid: false,
        };
        ClipPlanes {
            ring_position: 0,
            near_wall: false,
            has_triangle: false,
            override_once: false,
            near_override: 0.0,
            probes: [empty; PROBE_COUNT],
            ..ClipPlanes::default()
        }
    }

    /// F31 \[fixed\]. The nearest valid record, `None` (-1) if none; the first
    /// of equal distances.
    #[doc(alias = "func_80113FF0")]
    pub fn nearest_probe(&self) -> Option<usize> {
        let mut nearest = None;
        let mut nearest_distance = NO_HIT_DISTANCE;
        for (index, record) in self.probes.iter().enumerate() {
            if record.valid && (nearest.is_none() || record.distance < nearest_distance) {
                nearest_distance = record.distance;
                nearest = Some(index);
            }
        }
        nearest
    }

    /// F32 \[fixed\]. The near and far plane \[O6: returned\].
    #[doc(alias = "func_80114C9C")]
    pub fn near_and_far(&self) -> (f32, f32) {
        (self.near, self.far)
    }

    /// F33 \[fixed\]. A lasting near override: the one-frame flag is cleared and
    /// the near plane's override is `near` (0 is none).
    #[doc(alias = "func_80114CB0")]
    pub fn set_near_override(&mut self, near: f32) {
        self.override_once = false;
        self.near_override = near;
    }

    /// F34 \[fixed\]. A near override for one frame: the one-frame flag is set
    /// and the near plane's override is `near`.
    #[doc(alias = "func_80114CC0")]
    pub fn set_near_once(&mut self, near: f32) {
        self.override_once = true;
        self.near_override = near;
    }

    /// F35 \[fixed\]. Stores a triangle the camera's collision hit (vertices,
    /// flags, normal; `has_triangle`) unless its flags have bit 18.
    #[doc(alias = "func_80114CF4")]
    pub fn store_triangle(&mut self, vertices: &[Vec3; 3], flags: SurfaceFlags, normal: &Vec3) {
        if flags.0 & IGNORED_SURFACE.0 != 0 {
            return;
        }
        for (stored, vertex) in self.triangle.iter_mut().zip(vertices) {
            vec3::copy(stored, vertex);
        }
        vec3::copy(&mut self.triangle_normal, normal);
        self.triangle_flags = flags;
        self.has_triangle = true;
    }
}

/// F36 \[fixed\]. The probe's end point: the view's edge ray `direction - 1`,
/// or its forward vector for 0, scaled to `length` \[O6: returned\].
#[doc(alias = "func_8011413C")]
pub fn probe_end<W: ViewWorld>(
    world: &mut W,
    view: ViewHandle,
    length: f32,
    direction: i32,
) -> Vec3 {
    let mut end = if direction != 0 {
        world.view_edge_ray(view, direction - 1)
    } else {
        world.view_forward(view)
    };
    vec3::scale_assign(&mut end, length);
    end
}

/// F38 \[fixed\]. Lowers `nearest` to a visible sphere's distance along the
/// view (the distance from the view's position along its forward vector,
/// less the radius), when that is nearer; returns whether it did.
#[doc(alias = "func_801143A4")]
pub fn lower_to_sphere<W: ViewWorld>(
    world: &mut W,
    view: ViewHandle,
    centre: &Vec3,
    radius: f32,
    nearest: &mut f32,
) -> bool {
    let (position, forward) = world.view_position_and_forward(view);
    let mut to_centre = Vec3::default();
    vec3::subtract(&mut to_centre, centre, &position);
    let distance = vec3::dot(&to_centre, &forward) - radius;
    if distance < *nearest && world.view_sphere_visible(view, centre, radius) {
        *nearest = distance;
        return true;
    }
    false
}

/// The bits of a probe record's surface flags (bits 17 and 5) that make a hit a
/// wall of water or a wall: a record with one of them keeps the near-wall flag
/// set.
const WALL_OR_WATER: u32 = SurfaceFlags::WATER.0;

/// How far past the sphere's surface a marker actor's bounds reach, as a share of
/// its radius.
const MARKER_RADIUS_SHARE: f32 = 0.8;

/// The nearest plane a marker actor leaves.
const SMALLEST_NEAR_FOR_MARKERS: f32 = 25.0;

/// The marker's model word that stands for no model, beside 0.
const NO_MODEL: u16 = 0xFFFF;

/// Bit 14 of an actor's word at +0x94 ([`ComponentFlags`]): the marker actors
/// the camera keeps its near plane clear of have it set. Nothing else of the
/// port reads it, so the view has no name in the framework (\[Q\]; named by its
/// use here).
///
/// [`ComponentFlags`]: crate::actors::framework::flags::ComponentFlags
const ACTOR_BIT_14: u32 = 1 << 14;

/// F37 \[fixed\]. One probe of a frame. With `trace` false, only the nearest
/// record is found \[D: the original's bare `return`; the index stays in
/// `$v0`; no caller passes false\]. Else: the record of the stored triangle
/// (index 6) is filled when the view looks at it (its direction against the
/// triangle's normal under 0.1) with the distance of the view's position from
/// the triangle's plane, else it is emptied; the ring record gets the hit of the
/// segment from the view's position along the probe's direction (the ring
/// position's, [`probe_end`]) through the collision world with `skip` (its
/// surface flags and the distance), else it is emptied; the ring position steps
/// on (back to 0 from 6); the near-wall flag is set when every hit surface so far
/// is a wall or water, cleared at the first that is not; the result is
/// [`ClipPlanes::nearest_probe`].
///
/// # Panics
///
/// "clip planes ring position out of range" for a ring position outside 0 to 5
/// (the original writes beside the block; no caller reaches it, \[A\]).
#[doc(alias = "func_80114184")]
pub fn probe<W: ViewWorld + CollisionWorld>(
    world: &mut W,
    clip: &mut ClipPlanes,
    view: ViewHandle,
    length: f32,
    trace: bool,
    skip: SurfaceFlags,
) -> Option<usize> {
    if !trace {
        return clip.nearest_probe();
    }
    let (position, direction) = world.view_position_and_forward(view);
    let stored = &mut clip.probes[PROBE_RING];
    if clip.has_triangle && vec3::dot(&direction, &clip.triangle_normal) < FACING_LIMIT {
        let mut offset = Vec3::default();
        vec3::subtract(&mut offset, &position, &clip.triangle[0]);
        stored.flags = clip.triangle_flags;
        stored.valid = true;
        stored.distance = vec3::dot(&offset, &clip.triangle_normal);
    } else {
        stored.flags = SurfaceFlags(0);
        stored.distance = NO_HIT_DISTANCE;
        stored.valid = false;
    }
    let ring = usize::try_from(clip.ring_position)
        .ok()
        .filter(|ring| *ring < PROBE_RING)
        .expect("clip planes ring position out of range");
    let mut end = probe_end(world, view, length, i32::from(clip.ring_position));
    vec3::add_assign(&mut end, &position);
    let mut hit_point = Vec3::default();
    let distance = match world.segment_hit(&position, &mut end, &mut hit_point, skip) {
        Some(hit) => {
            clip.probes[ring].flags = hit.triangle.flags;
            clip.probes[ring].valid = true;
            vec3::distance(&position, &end)
        }
        None => {
            clip.probes[ring].flags = SurfaceFlags(0);
            clip.probes[ring].valid = false;
            NO_HIT_DISTANCE
        }
    };
    clip.probes[ring].distance = distance;
    clip.ring_position += 1;
    if clip.ring_position >= PROBE_RING as i16 {
        clip.ring_position = 0;
    }
    clip.near_wall = false;
    for record in &clip.probes {
        if record.flags.0 != 0 {
            if record.flags.0 & WALL_OR_WATER != 0 {
                clip.near_wall = true;
            } else {
                clip.near_wall = false;
                break;
            }
        }
    }
    clip.nearest_probe()
}

/// F41 \[fixed\]. Lowers `nearest` for the marker actors of the cubes around
/// `position` (and the outside cube): each prop of a cube that is a marker's,
/// enabled and not solid, whose marker belongs to an actor and has a model, whose
/// actor is active, not marked for deletion and not in the respawn cycle, gives
/// the sphere around the marker ([`bounds`], the radius times 0.8) to
/// [`lower_to_sphere`]; the first sphere that makes `nearest` negative sets it to
/// 0 and ends the search. When any sphere lowered it, it is at least 25. Returns
/// whether any did.
///
/// # Panics
///
/// As [`bounds`]; and "the array of cube props exists" without the array.
#[doc(alias = "func_8011458C")]
pub fn lower_to_markers<W>(
    world: &mut W,
    view: ViewHandle,
    position: &Vec3,
    nearest: &mut f32,
) -> bool
where
    W: ViewWorld + GridWorld + ActorWorld + ModelWorld,
{
    let mut found = false;
    'cubes: for cube in world.cubes_around_and_outside(position) {
        let range = world.prop_range(cube);
        let props: Vec<_> = world.framework().props.in_range(range).collect();
        for prop in props {
            let prop = world.framework().props.prop(prop);
            if !prop.flags.enabled() || !prop.flags.is_marker() || prop.flags.solid() {
                continue;
            }
            let marker = prop
                .marker()
                .expect("a marker's prop in a cube holds its marker");
            let (has_actor, model) = {
                let marker = world.markers().get(marker);
                (marker.has_actor(), marker.model)
            };
            if !has_actor || model == 0 || model == NO_MODEL {
                continue;
            }
            let index = world.actors().of_marker(world.markers(), marker);
            let actor = world.actors().get(index);
            if actor.components.0 & ACTOR_BIT_14 == 0
                || actor.lifecycle.pending_delete()
                || world.framework().respawns.in_cycle(actor)
            {
                continue;
            }
            let (radius, centre) = bounds(world, marker);
            if lower_to_sphere(world, view, &centre, radius * MARKER_RADIUS_SHARE, nearest) {
                found = true;
                if *nearest < 0.0 {
                    *nearest = 0.0;
                    break 'cubes;
                }
            }
        }
    }
    if found && *nearest < SMALLEST_NEAR_FOR_MARKERS {
        *nearest = SMALLEST_NEAR_FOR_MARKERS;
    }
    found
}

/// The transformation of the Mumbo player (the value `func_800F5410` answers
/// that makes the radius larger).
const MUMBO_TRANSFORMATION: TransformationId = TransformationId(0xD);

/// F39 \[fixed, D-4b-3\]. The radius factor of another player's target: 1.1
/// for a player whose transformation is 0xD, 0.8 otherwise. \[D: the plan's
/// signature has no slot; the original passes its own argument on to
/// `func_800F5410`, so the slot decides.\]
#[doc(alias = "func_80114444")]
pub fn target_radius_factor<W: PlayerWorld>(world: &mut W, slot: PlayerSlot) -> f32 {
    if world.transformation_of(slot) == MUMBO_TRANSFORMATION {
        1.1
    } else {
        0.8
    }
}

/// F40 \[fixed\]. Lowers `nearest` for every other player's target sphere: for
/// each slot of the roster (the count is asked again at each step) that is in
/// use (asked twice, as the original), present, drawn and shown in its own view,
/// the sphere of its camera's dynamic camera with its radius times
/// [`target_radius_factor`] ([`lower_to_sphere`], always asked); whether any
/// lowered it.
///
/// # Panics
///
/// "the player has no camera" for a slot that passes the tests but whose camera
/// is missing (the original reads through a NULL pointer), and as
/// `dynamic_of`.
#[doc(alias = "func_8011447C")]
pub fn lower_to_players<W: CameraState + ViewWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    view: ViewHandle,
    nearest: &mut f32,
) -> bool {
    let mut found = false;
    let mut index = 0;
    while index < world.slot_count() {
        let slot = PlayerSlot(index);
        if world.slot_in_use(slot)
            && world.slot_in_use(slot)
            && world.is_present(slot)
            && world.is_drawn(slot)
            && world.model_shown_in_own_view(slot) != 0
        {
            let camera = world.camera_of(slot).expect("the player has no camera");
            let player = dynamic_of(world, camera).player();
            let (radius, centre) = player_target_sphere(world, player);
            let radius = radius * target_radius_factor(world, slot);
            found |= lower_to_sphere(world, view, &centre, radius, nearest);
        }
        index += 1;
    }
    found
}

/// The longest probe ray's floor and the near plane's cap for the wall probe.
const WALL_RAY_FLOOR: f32 = 350.0;

/// The surfaces the wall probe of a frame skips: bits 23, 17 and 5.
const WALL_PROBE_SKIP: SurfaceFlags =
    SurfaceFlags(SurfaceFlags::CAMERA_SKIPPED.0 | SurfaceFlags::WATER.0);

/// How much of a wall probe's distance the near plane keeps, and how much is
/// taken off it.
const WALL_NEAR_SHARE: f32 = 0.8;
const WALL_NEAR_MARGIN: f32 = 15.0;

/// How much of the main transition's distance the near plane keeps.
const TRANSITION_NEAR_SHARE: f32 = 0.8;

/// The near plane above which the marker actors are asked.
const MARKERS_ASKED_ABOVE: f32 = 25.0;

/// The smallest near plane beside a wall and elsewhere.
const NEAR_MINIMUM_BESIDE_WALL: f32 = 25.0;
const NEAR_MINIMUM: f32 = 10.0;

/// F42 \[fixed\]. The near plane from the surroundings of the view: the nearest
/// wall of a probe of a frame (a ray of the near plane or 350, whichever is
/// longer, [`probe`] with the wall mask: 0.8 times its distance less 15), the
/// other players' spheres ([`lower_to_players`]; a negative distance is 0), the
/// marker actors' ([`lower_to_markers`], asked only above a near plane of 25) and
/// the main transition (0.8 times its distance), each taking the smaller of it and
/// the plane so far; at least 25 beside a wall (the clip planes' flag), else at
/// least 10. \[The original's second argument, the camera, is not read.\]
///
/// # Panics
///
/// As [`probe`], [`lower_to_players`] and [`lower_to_markers`].
#[doc(alias = "func_80114774")]
pub fn near_from_surroundings<W>(
    world: &mut W,
    clip: &mut ClipPlanes,
    view: ViewHandle,
    position: &Vec3,
) -> f32
where
    W: CameraState
        + ViewWorld
        + CollisionWorld
        + PlayerWorld
        + PartyWorld
        + GridWorld
        + ActorWorld
        + ModelWorld
        + ScreenEffectWorld,
{
    let ray = max_f32(WALL_RAY_FLOOR, clip.near);
    let nearest = probe(world, clip, view, ray, true, WALL_PROBE_SKIP);
    let mut near = clip.near;
    if let Some(index) = nearest {
        let wall = clip.probes[index].distance * WALL_NEAR_SHARE - WALL_NEAR_MARGIN;
        near = min_f32(near, wall);
    }
    let mut distance = near;
    if lower_to_players(world, view, &mut distance) {
        if distance < 0.0 {
            distance = 0.0;
        }
        near = min_f32(near, distance);
    }
    distance = near;
    if near > MARKERS_ASKED_ABOVE && lower_to_markers(world, view, position, &mut distance) {
        near = min_f32(near, distance);
    }
    if world.main_transition_active() {
        near = min_f32(near, main_transition_distance() * TRANSITION_NEAR_SHARE);
    }
    let minimum = if clip.near_wall {
        NEAR_MINIMUM_BESIDE_WALL
    } else {
        NEAR_MINIMUM
    };
    if near < minimum {
        near = minimum;
    }
    near
}

/// What is added to the farthest corner's distance for the far plane, and the
/// far plane's range.
const FAR_MARGIN: f32 = 100.0;
const FAR_RANGE: (f32, f32) = (1000.0, 32000.0);

/// The near plane's share of the far plane (1/128), and its smallest value
/// before the surroundings are asked.
const NEAR_OF_FAR: f32 = 0.0078125;
const NEAR_FLOOR: f32 = 10.0;

/// One axis of the mirrored bounds: the box grows to the reflected corners
/// (the original compares the integer bounds as floats and stores the reflected
/// float converted back).
fn grow_bounds(low: &mut i32, high: &mut i32, corner_low: f32, corner_high: f32) {
    if corner_low < *low as f32 {
        *low = truncate_to_i32(corner_low);
    }
    if (*high as f32) < corner_high {
        *high = truncate_to_i32(corner_high);
    }
    if (*high as f32) < corner_low {
        *high = truncate_to_i32(corner_low);
    }
    if corner_high < *low as f32 {
        *low = truncate_to_i32(corner_high);
    }
}

/// F43 \[fixed\]. The clip planes of a camera for a frame. The far plane is the
/// distance to the farthest corner of the play bounds seen from the view
/// ([`farthest_corner_distance`]) plus 100, held to 1000 to 32000; with a mirror
/// on, the bounds first grow to the mirrored corners. The near plane is 1/128 of
/// it, or the override when that is above 0, else at least 10 and the smaller of
/// it and [`near_from_surroundings`]. Both are divided by the zoom of the
/// player's pane when that is not 1, a one-frame override is cleared after use,
/// and the stored triangle is forgotten (`has_triangle`). \[C6: the planes are
/// worked on as a copy and stored back at the end; the world calls in between do
/// not read them.\]
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as
/// [`near_from_surroundings`] and [`farthest_corner_distance`].
#[doc(alias = "func_8011490C")]
pub fn update_planes<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + ViewWorld
        + SceneWorld
        + CollisionWorld
        + PlayerWorld
        + PartyWorld
        + GridWorld
        + ActorWorld
        + ModelWorld
        + ScreenEffectWorld,
{
    let view = view_of(world, camera);
    let controller = world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller");
    let (mut clip, player) = (controller.clip, controller.player);
    let (mut low, mut high) = world.play_bounds();
    let (position, direction) = world.view_position_and_forward(view);
    if world.mirror_is_reflecting() {
        let mut corner_low = Vec3::default();
        let mut corner_high = Vec3::default();
        vec3::int_to_float(&mut corner_low, &low);
        vec3::int_to_float(&mut corner_high, &high);
        corner_low = world.mirror_reflect(&corner_low);
        corner_high = world.mirror_reflect(&corner_high);
        grow_bounds(&mut low.x, &mut high.x, corner_low.x, corner_high.x);
        grow_bounds(&mut low.y, &mut high.y, corner_low.y, corner_high.y);
        grow_bounds(&mut low.z, &mut high.z, corner_low.z, corner_high.z);
    }
    let low: IntVec3 = low;
    clip.far = farthest_corner_distance(&low, &high, &position, &direction) as f32 + FAR_MARGIN;
    if clip.far < FAR_RANGE.0 {
        clip.far = FAR_RANGE.0;
    } else if FAR_RANGE.1 < clip.far {
        clip.far = FAR_RANGE.1;
    }
    clip.near = clip.far * NEAR_OF_FAR;
    if clip.near_override > 0.0 {
        clip.near = clip.near_override;
    } else if clip.near < NEAR_FLOOR {
        clip.near = NEAR_FLOOR;
    } else {
        let surroundings = near_from_surroundings(world, &mut clip, view, &position);
        clip.near = min_f32(clip.near, surroundings);
    }
    let pane = world.cameras().views.pane(player.0 as usize);
    let scale = 1.0 / world.pane_zoom(pane);
    if scale != 1.0 {
        clip.near *= scale;
        clip.far *= scale;
    }
    if clip.near_override > 0.0 && clip.override_once {
        clip.override_once = false;
        clip.near_override = 0.0;
    }
    clip.has_triangle = false;
    world.cameras_mut().views.slots[usize::from(camera.0)]
        .camera
        .as_mut()
        .expect("camera without a controller")
        .clip = clip;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_block_is_cleared_with_every_record_empty() {
        let planes = ClipPlanes::new();
        assert_eq!(planes.ring_position, 0);
        assert!(!planes.has_triangle && !planes.near_wall && !planes.override_once);
        assert_eq!(planes.near_override, 0.0);
        for record in planes.probes {
            assert_eq!(record.flags, SurfaceFlags(0));
            assert_eq!(record.distance, -1.0);
            assert!(!record.valid);
        }
        assert_eq!(planes.nearest_probe(), None);
    }

    #[test]
    fn the_nearest_probe_is_the_first_of_the_nearest_valid_records() {
        let mut planes = ClipPlanes::new();
        for (index, distance, valid) in [
            (1, 40.0, true),
            (2, 10.0, true),
            (3, 10.0, true),
            (4, 1.0, false),
        ] {
            planes.probes[index].distance = distance;
            planes.probes[index].valid = valid;
        }
        assert_eq!(planes.nearest_probe(), Some(2));
    }

    #[test]
    fn a_triangle_the_camera_ignores_is_not_stored() {
        let mut planes = ClipPlanes::new();
        let triangle = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::new(7.0, 8.0, 9.0),
        ];
        let normal = Vec3::new(0.0, 1.0, 0.0);
        planes.store_triangle(&triangle, SurfaceFlags(0x4_0001), &normal);
        assert_eq!(planes, ClipPlanes::new());
        planes.store_triangle(&triangle, SurfaceFlags(0x1), &normal);
        assert!(planes.has_triangle);
        assert_eq!(planes.triangle, triangle);
        assert_eq!(planes.triangle_normal, normal);
        assert_eq!(planes.triangle_flags, SurfaceFlags(0x1));
    }

    #[test]
    fn the_near_and_far_planes_are_returned_in_that_order() {
        let planes = ClipPlanes {
            near: 2.0,
            far: 9.0,
            ..ClipPlanes::new()
        };
        assert_eq!(planes.near_and_far(), (2.0, 9.0));
    }

    #[test]
    fn the_near_overrides_set_the_value_and_the_one_frame_flag() {
        let mut planes = ClipPlanes::new();
        planes.set_near_once(4.5);
        assert_eq!((planes.near_override, planes.override_once), (4.5, true));
        planes.set_near_override(8.0);
        assert_eq!((planes.near_override, planes.override_once), (8.0, false));
        assert_eq!(planes.near_and_far(), (0.0, 0.0));
        planes.set_near_once(0.0);
        assert_eq!((planes.near_override, planes.override_once), (0.0, true));
    }
}

/// The unit tests of [`lower_to_markers`], which the oracle does not compare: the
/// cubes, the props, the markers and the actors are the framework's own state
/// and the model's radius comes from `bounds` (a unit test world answers all of it).
#[cfg(test)]
#[allow(unused_variables)]
mod marker_tests {
    use super::*;
    use crate::actors::framework::Message;
    use crate::actors::framework::kind::ActorId;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::props::{CubePropRef, NodePropRef, PropRange};
    use crate::actors::framework::world::ModelSectionRef;
    use crate::actors::framework::world::{AssetRef, PropChange, VertexBufferRef};
    use crate::actors::framework::{ActorIndex, Framework, MarkerId};
    use crate::world::spatial::CubeRef;
    use crate::world::spatial::grid::GridLayout;
    use crate::world::spatial::nearest_prop::SearchKind;
    use crate::world::spatial::nearest_prop::{FoundProp, PropFilter};
    use bt_assets::level::stream::Reader;
    use bt_assets::model::Section;
    use bt_core::math::vec3::{IntVec3, ShortVec3};
    use bt_render::gfx::display_list::DisplayList;
    use std::collections::BTreeMap;

    /// Defines methods that the test never reaches: each panics when called.
    macro_rules! never {
        ($(fn $name:ident($($args:tt)*) $(-> $ret:ty)?;)*) => {
            $(
                #[allow(unused_variables)]
                fn $name($($args)*) $(-> $ret)? {
                    unreachable!(concat!(stringify!($name), " is not called by the marker tests"))
                }
            )*
        };
    }

    /// The world of the marker tests: a framework with its props, markers and actors, the
    /// cubes the position's search hands out and a view that sees every sphere
    /// from the origin along +z (its calls are counted).
    struct MarkerWorld {
        framework: Framework,
        ranges: BTreeMap<i32, PropRange>,
        around: Vec<CubeRef>,
        visible: bool,
        spheres_asked: usize,
        asked_at: Vec<Vec3>,
    }

    impl ActorWorld for MarkerWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self> {
            unreachable!("the marker tests ask no kind")
        }
        fn kind_of(&mut self, actor_id: ActorId) -> Option<KindRef> {
            unreachable!("the marker tests ask no kind")
        }
    }

    impl ModelWorld for MarkerWorld {
        never! {
        fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
        fn asset_in_cache(&mut self, id: u16) -> bool;
        fn end_asset_use(&mut self, id: u16);
        fn free_asset(&mut self, id: u16);
        fn model_bounds(&mut self, model: AssetRef) -> (Vec3, f32);
        fn billboard_extent(&mut self, sprite: Option<AssetRef>) -> i32;
        fn asset_if_cached(&mut self, id: u16) -> Option<AssetRef>;
        fn hold_asset(&mut self, id: u16, hold: bool);
        fn texture_slot_of(&mut self, id: u16) -> u8;
        fn asset_type(&mut self, id: u16) -> u32;
        fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;
        fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
        fn vertex_radii(&self, vertices: VertexBufferRef) -> (u16, u16);
        fn max_horizontal_extent(&mut self, vertices: VertexBufferRef) -> i32;
        fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3);
        fn vertex_centre_and_radius(&mut self, vertices: VertexBufferRef) -> (Vec3, f32);
        fn asset_cached(&mut self, id: u16) -> bool;
        fn sprite_format_flags(&mut self, sprite: Option<AssetRef>) -> u32;
        fn joint_position(&mut self, skeleton: ModelSectionRef, bone: i32) -> Option<Vec3>;
        fn palette_colours(&self, palette: AssetRef) -> [u32; 512];
        }
        fn release_deferred_assets(&mut self) {
            unreachable!("release_deferred_assets is not called by clip_planes")
        }
        fn evict_assets(&mut self) {
            unreachable!("evict_assets is not called by clip_planes")
        }

        #[allow(unused_variables)]
        fn vertex_effect_record_exists(
            &mut self,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
        ) -> bool {
            unreachable!("ModelWorld::vertex_effect_record_exists is not called by this test world")
        }
        fn hit_volumes(
            &self,
            _: crate::actors::framework::world::AssetRef,
        ) -> crate::subsystems::collision::hit_volumes::ModelHitVolumes {
            unreachable!("hit_volumes is not called by clip_planes")
        }
        fn collect_unused_assets(&mut self, _: i32) {
            unreachable!("collect_unused_assets is not called by clip_planes")
        }
    }

    impl GridWorld for MarkerWorld {
        fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef> {
            self.asked_at.push(*position);
            self.around.clone()
        }
        fn prop_range(&self, cube: CubeRef) -> PropRange {
            self.ranges.get(&cube.0).copied().unwrap_or_default()
        }
        never! {
        fn cube_id(&mut self, cube: CubeRef) -> i32;
        fn cube_by_id(&mut self, id: i32) -> CubeRef;
        fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
        fn cube_id_at(&mut self, position: &IntVec3) -> i32;
        fn outside_cube(&mut self) -> CubeRef;
        fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
        fn node_range(&self, cube: CubeRef) -> PropRange;
        fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
        fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
        fn prop_range_change(&mut self, cube: CubeRef, change: PropChange);
        fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
        fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
        fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
        fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;
        fn props_with_ids(&mut self, ids: &[i32], limit: usize) -> Vec<NodePropRef>;
        fn first_prop_with_id(&mut self, id: i32, near: Option<&IntVec3>) -> Option<NodePropRef>;
        fn nearest_prop( &mut self, position: &IntVec3, kind: i32, radius: i32, ) -> Option<(CubeRef, CubePropRef)>;
        fn register_cube_zones(&mut self);
        fn spawn_placed_actors(&mut self);
        fn finish_cube_setup(&mut self);
        fn prop_with_id_and_value_nearby( &mut self, id: i32, value: u32, position: &Vec3, ) -> Option<NodePropRef>;
        fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32;
        fn nearest_prop_position_by_id(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
        fn nearest_prop_position_by_id_flat(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
        fn prop_with_value(&mut self, value: u32) -> Option<(NodePropRef, CubeRef)>;
        fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
        fn cube_size(&mut self) -> i32;
        fn cube_at_coordinates(&mut self, coordinates: &IntVec3) -> CubeRef;
        fn cube_range(&mut self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3);
        fn prop_position_by_id_float(&mut self, id: i32) -> Option<Vec3>;
        fn init_cube_grid(&mut self);
        fn free_cube_grid(&mut self);
        fn fill_draw_lists(&mut self, list: &mut DisplayList);
        fn read_cubes(&mut self, setup: &mut Reader);
        fn read_cube_extras(&mut self, setup: &mut Reader);
        fn clamped_cube_coordinates(&mut self, coordinates: &mut IntVec3, position: &Vec3);
        fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize;
        fn grid_layout(&self) -> GridLayout;
        fn nearby_node_cube(&self, index: usize) -> Option<CubeRef>;
        fn count_layer_nodes(&mut self);
        fn free_layer_counts(&mut self);
        fn layer_has_nodes(&mut self, layer: i32) -> bool;
        fn set_prop_filter(&mut self, filter: Option<PropFilter<Self>>, argument: i32);
        fn clear_prop_filter(&mut self);
        fn begin_nearest_prop_search(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32);
        fn consider_cube_for_search(&mut self, cube: CubeRef);
        fn nearest_prop_found(&mut self) -> Option<FoundProp>;
        fn build_cube_grid(&mut self);
        fn free_cube_grid_storage(&mut self);
        fn read_cube_section(&mut self, setup: &mut Reader);
        fn read_cube_extra_section(&mut self, setup: &mut Reader);
        fn spawn_actors_in_cubes(&mut self);
        fn finish_cubes(&mut self);
        fn collect_zones_in_cubes(&mut self);
        }
        #[allow(unused_variables)]
        fn first_prop_with_id_near(
            &mut self,
            id: i32,
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!("GridWorld::first_prop_with_id_near is not called by the test world")
        }
        #[allow(unused_variables)]
        fn first_prop_with_id_near_actor(
            &mut self,
            id: i32,
            actor: Option<crate::actors::framework::array::ActorIndex>,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!("GridWorld::first_prop_with_id_near_actor is not called by the test world")
        }
        #[allow(unused_variables)]
        fn prop_position_by_id(&mut self, id: i32) -> Option<bt_core::math::vec3::IntVec3> {
            unreachable!("GridWorld::prop_position_by_id is not called by the test world")
        }
        #[allow(unused_variables)]
        fn nearest_prop_with_ids(
            &mut self,
            ids: &[i32],
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!("GridWorld::nearest_prop_with_ids is not called by the test world")
        }
        #[allow(unused_variables)]
        fn nearest_prop_with_ids_nearby(
            &mut self,
            ids: &[i32],
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!("GridWorld::nearest_prop_with_ids_nearby is not called by the test world")
        }
        #[allow(unused_variables)]
        fn all_node_props(
            &mut self,
        ) -> Vec<(crate::actors::framework::props::node::NodePropRef, i32)> {
            unreachable!("GridWorld::all_node_props is not called by the test world")
        }
        #[allow(unused_variables)]
        fn highest_prop_value(&mut self) -> u32 {
            unreachable!("GridWorld::highest_prop_value is not called by the test world")
        }
    }

    impl ViewWorld for MarkerWorld {
        fn view_position_and_forward(&mut self, view: ViewHandle) -> (Vec3, Vec3) {
            (Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0))
        }
        fn view_sphere_visible(&mut self, view: ViewHandle, centre: &Vec3, radius: f32) -> bool {
            self.spheres_asked += 1;
            self.visible
        }
        never! {
        fn camera_grid_position(&mut self) -> ShortVec3;
        fn camera_yaw(&mut self) -> f32;
        fn camera_position(&mut self) -> Vec3;
        fn camera_forward(&mut self) -> Vec3;
        fn clip_range(&mut self) -> (f32, f32);
        fn set_clip_range(&mut self, near: f32, far: f32);
        fn view_scale(&mut self) -> f32;
        fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool;
        fn load_perspective(&mut self, list: &mut DisplayList);
        fn set_camera_position(&mut self, x: f32, y: f32, z: f32);
        fn set_camera_rotation(&mut self, pitch: f32, yaw: f32, roll: f32);
        fn advance_camera(&mut self, distance: f32);
        fn rebuild_camera(&mut self);
        fn create_view(&mut self) -> ViewHandle;
        fn free_view(&mut self, view: ViewHandle);
        fn advance_view(&mut self, view: ViewHandle, amount: f32);
        fn set_view_position(&mut self, view: ViewHandle, position: &Vec3);
        fn set_view_rotation(&mut self, view: ViewHandle, rotation: &Vec3);
        fn set_view_pose(&mut self, view: ViewHandle, position: &Vec3, rotation: &Vec3);
        fn set_view_clip_range(&mut self, view: ViewHandle, near: f32, far: f32);
        fn view_position(&mut self, view: ViewHandle) -> Vec3;
        fn view_pose(&mut self, view: ViewHandle) -> (Vec3, Vec3);
        fn view_forward(&mut self, view: ViewHandle) -> Vec3;
        fn view_rotation(&mut self, view: ViewHandle) -> Vec3;
        fn view_edge_ray(&mut self, view: ViewHandle, edge: i32) -> Vec3;
        fn rebuild_view(&mut self, view: ViewHandle);
        fn copy_view(&mut self, to: ViewHandle, from: ViewHandle);
        fn pane_zoom(&mut self, pane: i32) -> f32;
        fn add_lens_shake(&mut self, pane: i32, first: f32, second: f32);
        fn view_camera_to_world(&mut self, view: ViewHandle) -> bt_core::math::matrix::Mat4;
        }
        fn current_view_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::current_view_rotation is not called by this test world")
        }
        fn current_view_sees_sphere(&mut self, _: &bt_core::math::vec3::Vec3, _: f32) -> bool {
            unreachable!("ViewWorld::current_view_sees_sphere is not called by this test world")
        }
    }

    impl Default for MarkerWorld {
        fn default() -> Self {
            let mut framework = Framework::default();
            framework.props.init();
            framework.actors.init();
            framework.respawns.init();
            MarkerWorld {
                framework,
                ranges: BTreeMap::new(),
                around: vec![CubeRef(1)],
                visible: true,
                spheres_asked: 0,
                asked_at: Vec::new(),
            }
        }
    }

    /// A marker in cube 1 with everything the search wants: an enabled prop, an
    /// actor with the bit and a model, a radius of 10 and the centre `z` away.
    fn marker(world: &mut MarkerWorld, cube: i32, z: i16) -> MarkerId {
        let Framework {
            props,
            markers,
            actors,
            ..
        } = &mut world.framework;
        let id = markers.alloc().expect("a free marker");
        let range = world.ranges.entry(cube).or_default();
        let prop = props.push_marker_prop(markers, range);
        props.update_prop(prop, |p| {
            p.set_marker(Some(id));
            p.position = ShortVec3 { x: 0, y: 0, z };
        });
        let actor = actors.push();
        actors.get_mut(actor).components.0 |= 1 << 14;
        actors.get_mut(actor).scale = 1.0;
        let marker = markers.get_mut(id);
        marker.prop = Some(prop);
        marker.model = 5;
        marker.flags |= 1;
        marker.set_cached_radius(10);
        marker.set_actor_index(actor);
        id
    }

    fn lowered(world: &mut MarkerWorld, nearest: f32) -> (bool, f32) {
        let mut nearest = nearest;
        let found = lower_to_markers(
            world,
            ViewHandle(1),
            &Vec3::new(1.0, 2.0, 3.0),
            &mut nearest,
        );
        (found, nearest)
    }

    #[test]
    fn a_marker_actor_lowers_the_nearest_distance_to_its_sphere() {
        let mut world = MarkerWorld::default();
        marker(&mut world, 1, 100);
        // The radius 10 times 0.8 off the centre 100 along the view.
        assert_eq!(lowered(&mut world, 500.0), (true, 92.0));
        // A sphere that is not nearer lowers nothing (and finds nothing).
        assert_eq!(lowered(&mut world, 50.0), (false, 50.0));
    }

    #[test]
    fn a_found_sphere_leaves_at_least_25() {
        let mut world = MarkerWorld::default();
        marker(&mut world, 1, 30);
        assert_eq!(lowered(&mut world, 500.0), (true, 25.0));
        assert_eq!(world.asked_at, [Vec3::new(1.0, 2.0, 3.0)]);
        // Nothing found: a small distance is left alone, not raised.
        world.around.clear();
        assert_eq!(lowered(&mut world, 10.0), (false, 10.0));
    }

    #[test]
    fn a_sphere_behind_the_view_ends_the_search_and_the_floor_is_25() {
        let mut world = MarkerWorld::default();
        marker(&mut world, 1, -50);
        marker(&mut world, 1, -60);
        // The distance goes negative, is set to 0 and the search ends; the floor
        // of 25 for a find then applies.
        assert_eq!(lowered(&mut world, 500.0), (true, 25.0));
        assert_eq!(world.spheres_asked, 1, "the second marker is not asked");
    }

    #[test]
    fn the_cubes_are_walked_in_order_and_a_hidden_sphere_is_not_a_find() {
        let mut world = MarkerWorld {
            around: vec![CubeRef(1), CubeRef(2)],
            ..MarkerWorld::default()
        };
        marker(&mut world, 1, 300);
        marker(&mut world, 2, 200);
        assert_eq!(lowered(&mut world, 500.0), (true, 192.0));
        world.visible = false;
        assert_eq!(lowered(&mut world, 500.0), (false, 500.0));
        world.around.clear();
        assert_eq!(lowered(&mut world, 500.0), (false, 500.0));
    }

    /// A change of a marker's state.
    type Change = Box<dyn Fn(&mut MarkerWorld, MarkerId)>;

    /// Whether the search finds the marker after `change` made to it.
    fn finds(change: impl FnOnce(&mut MarkerWorld, MarkerId)) -> bool {
        let mut world = MarkerWorld::default();
        let id = marker(&mut world, 1, 100);
        change(&mut world, id);
        lowered(&mut world, 500.0).0
    }

    #[test]
    fn a_marker_is_skipped_unless_every_condition_holds() {
        assert!(finds(|_, _| {}));
        let prop =
            |world: &MarkerWorld, id: MarkerId| world.framework.markers.get(id).prop.unwrap();
        let changes: Vec<Change> = vec![
            Box::new(move |w, id| {
                let prop = prop(w, id);
                w.framework
                    .props
                    .update_prop(prop, |p| p.flags.set_enabled(false));
            }),
            Box::new(move |w, id| {
                let prop = prop(w, id);
                w.framework
                    .props
                    .update_prop(prop, |p| p.flags.set_is_marker(false));
            }),
            Box::new(move |w, id| {
                let prop = prop(w, id);
                w.framework
                    .props
                    .update_prop(prop, |p| p.flags.set_solid(true));
            }),
            Box::new(|w, id| w.framework.markers.get_mut(id).flags &= !1),
            Box::new(|w, id| w.framework.markers.get_mut(id).model = 0),
            Box::new(|w, id| w.framework.markers.get_mut(id).model = 0xFFFF),
            Box::new(|w, _| {
                w.framework.actors.get_mut(ActorIndex(0)).components.0 &= !ACTOR_BIT_14
            }),
            Box::new(|w, _| {
                w.framework
                    .actors
                    .get_mut(ActorIndex(0))
                    .lifecycle
                    .set_pending_delete(true)
            }),
        ];
        for change in changes {
            assert!(!finds(change));
        }
    }

    #[test]
    fn an_actor_in_the_respawn_cycle_is_skipped() {
        use crate::actors::framework::components::RespawnId;
        use crate::actors::framework::respawn::RespawnState;
        let mut world = MarkerWorld::default();
        marker(&mut world, 1, 100);
        let pool = world.framework.respawns.pool.as_mut().unwrap();
        pool.take_slot();
        let (slot, record) = pool.take_slot();
        record.state = RespawnState::ALIVE;
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor
            .components
            .set_respawn_record(RespawnId::from_raw(slot as u16));
        assert!(lowered(&mut world, 500.0).0, "an alive actor counts");
        let pool = world.framework.respawns.pool.as_mut().unwrap();
        pool.at_mut(slot).state = RespawnState::RETURNING;
        assert!(!lowered(&mut world, 500.0).0, "one that returns does not");
    }
}
