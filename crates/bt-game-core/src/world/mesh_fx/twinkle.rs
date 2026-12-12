//! `world::mesh_fx::twinkle` (TUs `id/twinkle.c`, `id/twinklea.c` and `id/twinklecolour.c`; wave 4d, unit `l6/twinkle`): three
//! effects that make single vertices of a map mesh shine. The twinkle picks a random vertex as a centre, gathers up to ten
//! vertices around it and fades each towards white and back, each after a random delay; when all are done it waits and starts
//! again. The twinkle alpha shows the same points on another mesh (the mesh id 200 higher) by setting their alpha. The colour
//! twinkle keeps a number of sparkles, each fading the colour of a vertex towards a colour of its palette, and re-seeds each one
//! that is done; it runs only while its bounds are in view.
//!
//! | Original | Rust |
//! |---|---|
//! | `idtwinkle_entrypoint_0` (per vertex, the gathering) | [`gather_point`] |
//! | `idtwinkle_entrypoint_1`, `idtwinklecolour_entrypoint_1` (duplicates, per vertex, the centre search) | [`pick_center`] |
//! | `idtwinkle_entrypoint_2` (kernel, over a run of vertices) | [`whiten_points`] |
//! | `func_80800478_idtwinkle` | `gather_points` (private) |
//! | `idtwinkle_entrypoint_3` | [`release_twinkle`] |
//! | `idtwinkle_entrypoint_4` | [`init_twinkle`] |
//! | `idtwinkle_entrypoint_5` | [`update_twinkle`] |
//! | `idtwinkle_entrypoint_6` | [`TwinkleEffect::current_points`] |
//! | `idtwinklea_entrypoint_0` | [`init_twinkle_alpha`] |
//! | `idtwinklea_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idtwinklea_entrypoint_2` | [`update_twinkle_alpha`] |
//! | `idtwinklea_entrypoint_3` (kernel, over a run of vertices) | [`show_points`] |
//! | `idtwinklecolour_entrypoint_0` (per vertex, the placing) | [`place_sparkle`] |
//! | `idtwinklecolour_entrypoint_2` (kernel, over a run of vertices) | [`tint_sparkles`] |
//! | `func_80800574_idtwinklecolour` | `reseed_sparkle` (private) |
//! | `idtwinklecolour_entrypoint_3` | [`release_twinkle_colour`] |
//! | `idtwinklecolour_entrypoint_4` | [`init_twinkle_colour`] |
//! | `idtwinklecolour_entrypoint_5` | [`update_twinkle_colour`] |
//!
//! Original globals: `D_80800970_idtwinklecolour` (the colour twinkle's palette, initialised data: ROM content, D-11) is the
//! [`TwinklePalette`] that [`TwinklePaletteTable`] hands out. The heap blocks of the original (the twinkle's ten points, the colour
//! twinkle's sparkles) are an owned box and an owned vector (D-20).
//!
//! # Equivalence decisions
//!
//! - **The twinkle alpha keeps no state of its own** (O10, Q-4dL6-7): its two state words are the range of the twinkle's points
//!   that `idtwinkle_entrypoint_6` writes just before the kernel reads them, in the same update. The port hands the kernel the
//!   points themselves ([`TwinkleWorld::twinkle_points`]).
//! - **The points are a fixed box of ten** (R-4.11): the init does not clear them and sets the count to 0, so the points
//!   behind the count are never read; the gathering stores into the box and a full list gathers no more.
//! - **The centre search and the gathering are walks of the game's vertex callback** ([`LeafKernel`]): the world runs the
//!   callback ([`pick_center`], [`gather_point`], [`place_sparkle`]) over each vertex of the mesh group, in order.
//! - **The sizes of the mesh's bounds are 16-bit differences, their squares and the sum are 32-bit** (wrapping), so the
//!   conversion of the square root stops (a panic that starts with [`bt_core::math::float::FLOAT_TRAP`]) for a sum that wraps
//!   negative; the vertex count is stored before.
//! - **A colour or fade is converted to a byte as the console does** ([`truncate_to_u32`], then the low 8 bits).
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - A point count above the box's ten, or a sparkle index beyond the sparkles, would read beside the block in the original:
//!   the port panics with [`POINTS_BEYOND_BLOCK`], [`SPARKLES_BEYOND_BLOCK`] or [`POINTS_RELEASED`]. The init keeps the counts
//!   within the blocks, and nothing else writes them.
//! - The palette index of a sparkle beyond the table's rows would read beside the table: [`PALETTE_INDEX_BEYOND_TABLE`]. Only
//!   [`place_sparkle`] writes it (0 or 1).

use super::registry::LeafKernel;
use super::registry::MapEffectIndex;
use super::vp::truncate_to_i16;
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::vec3::ShortVec3;

/// How many points a twinkle gathers at most (R-4.11: a full list gathers no more).
pub const TWINKLE_POINT_CAPACITY: usize = 10;

/// How many sparkles a colour twinkle keeps at most; its init takes 5 for any other count.
pub const SPARKLE_LIMIT: i16 = 20;

/// The count of sparkles when the effect's id gives none that fits.
const DEFAULT_SPARKLE_COUNT: i16 = 5;

/// The speed a point or a sparkle starts fading in at, per second (the sign turns at the top).
const FADE_RATE: i8 = 10;

/// The panic message for a point count above the box's capacity.
pub const POINTS_BEYOND_BLOCK: &str =
    "twinkle: the point count is above the capacity of the points' block";

/// The panic message for a twinkle whose points were released while it still counts points.
pub const POINTS_RELEASED: &str = "twinkle: the points were released";

/// The panic message for a sparkle index beyond the sparkles of the colour twinkle.
pub const SPARKLES_BEYOND_BLOCK: &str =
    "twinkle colour: the sparkle index is beyond the sparkles' block";

/// The panic message for a palette index beyond the table's rows.
pub const PALETTE_INDEX_BEYOND_TABLE: &str = "twinkle colour: palette index beyond the table";

/// T1. One point of a twinkle (0x10 bytes): a vertex that fades towards white and back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwinklePoint {
    /// How far the vertex is towards white (+0), 0 to 1.
    pub fade: f32,
    /// How long the point waits before it starts to fade in (+4), in seconds.
    pub delay: f32,
    /// The vertex's position (+8): the point stands for the vertex that has it.
    pub position: [i16; 3],
    /// Whether the point has faded out again (+0xE).
    pub done: bool,
    /// How fast the fade moves (+0xF), per second: positive going up, negative going down.
    pub rate: i8,
}

/// T2 \[fixed G4\]. The centre search both twinkles share: the centre is the position of the vertex with the chosen index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CenterPick {
    /// The position of the chosen vertex.
    pub center: [i16; 3],
    /// How many vertices the walk has passed (+0x24 of the twinkle, +0x1C of the colour twinkle).
    pub counter: i16,
    /// The index of the vertex to take (+0x26 of the twinkle, +0x1E of the colour twinkle).
    pub index: i16,
}

/// T3. The state of the twinkle effect (the 0x30 bytes of its data); the bytes +0 to +0xB are no fields (O10): nothing writes
/// or reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TwinkleEffect {
    /// How many vertices the mesh has (+0xC).
    pub vertex_count: i16,
    /// The centre search (+0xE centre, +0x24 counter, +0x26 index).
    pub pick: CenterPick,
    /// The squared radius around the centre in which vertices are gathered (+0x14).
    pub radius_squared: i32,
    /// The smallest radius a draw gives (+0x18).
    pub min_radius: i16,
    /// The largest radius (+0x1A): a quarter of the mesh's diagonal.
    pub max_radius: i16,
    /// The wait before the next gathering (+0x1C), in seconds; the gathering starts when it runs out.
    pub timer: f32,
    /// The longest wait a draw gives (+0x20): the effect's id within its range, a tenth of it plus one.
    pub max_delay: f32,
    /// How many points are gathered (+0x28), at most [`TWINKLE_POINT_CAPACITY`].
    pub count: i16,
    /// The points (+0x2C): allocated by the init, `None` after the release.
    pub points: Option<Box<[TwinklePoint; TWINKLE_POINT_CAPACITY]>>,
}

impl TwinkleEffect {
    /// The point `index` of the box.
    ///
    /// # Panics
    ///
    /// With [`POINTS_BEYOND_BLOCK`] for an index beyond the box, with [`POINTS_RELEASED`] after the release.
    fn point(&self, index: usize) -> &TwinklePoint {
        assert!(index < TWINKLE_POINT_CAPACITY, "{POINTS_BEYOND_BLOCK}");
        &self.points.as_ref().expect(POINTS_RELEASED)[index]
    }

    /// [`TwinkleEffect::point`], writable.
    fn point_mut(&mut self, index: usize) -> &mut TwinklePoint {
        assert!(index < TWINKLE_POINT_CAPACITY, "{POINTS_BEYOND_BLOCK}");
        &mut self.points.as_mut().expect(POINTS_RELEASED)[index]
    }

    /// F8. `idtwinkle_entrypoint_6`: the points that are gathered (the range the twinkle alpha reads: from the first point on, as
    /// many as the count says; none for a count of 0 or below).
    ///
    /// # Panics
    ///
    /// With [`POINTS_BEYOND_BLOCK`] for a count above the box's capacity, with [`POINTS_RELEASED`] after the release.
    #[doc(alias = "idtwinkle_entrypoint_6")]
    pub fn current_points(&self) -> &[TwinklePoint] {
        let count = usize::try_from(self.count).unwrap_or(0);
        if count == 0 {
            return &[];
        }
        assert!(count <= TWINKLE_POINT_CAPACITY, "{POINTS_BEYOND_BLOCK}");
        &self.points.as_ref().expect(POINTS_RELEASED)[..count]
    }
}

/// T4 \[fixed O10, Q-4dL6-7\]. The twinkle alpha's state: none of its own (its two words are the twinkle's range).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwinkleAlphaEffect;

/// T5. One sparkle of the colour twinkle (0x14 bytes): a vertex whose colour fades towards a colour of the palette.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sparkle {
    /// How far the colour is towards the palette's (+0), 0 to 1.
    pub blend: f32,
    /// The vertex's position (+4).
    pub position: [i16; 3],
    /// Whether a vertex has been found for the sparkle (+0xA); nothing reads it.
    pub placed: bool,
    /// How fast the blend moves (+0xB), per second: positive going up, negative going down.
    pub rate: i8,
    /// The row of the palette the colour fades towards (+0xC): 0 or 1 as the game draws it.
    pub palette_index: u8,
    /// Whether the sparkle has faded out and waits for a new vertex (+0xD).
    pub done: bool,
}

/// T6. The state of the colour twinkle effect (the 0x28 bytes of its data).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TwinkleColourEffect {
    /// The lowest corner of the mesh's bounds (+0).
    pub low: ShortVec3,
    /// The highest corner (+6).
    pub high: ShortVec3,
    /// How many vertices the mesh has (+0xC).
    pub vertex_count: i16,
    /// The centre search (+0xE centre, +0x1C counter, +0x1E index).
    pub pick: CenterPick,
    /// The squared radius around the centre in which the vertex of a re-seeded sparkle is looked for (+0x14).
    pub radius_squared: i32,
    /// The smallest radius a draw gives (+0x18).
    pub min_radius: i16,
    /// The largest radius (+0x1A): a quarter of the mesh's diagonal.
    pub max_radius: i16,
    /// The sparkle that is being re-seeded (+0x20).
    pub current: i16,
    /// How many sparkles there are (+0x22): the stored 16 bits of the effect's id, or 5 if that gives none (the vector's length).
    pub count: i16,
    /// The sparkles (+0x24): allocated and zeroed by the init.
    pub sparkles: Vec<Sparkle>,
}

/// T7 \[fixed R-1.10\]. The palette of the colour twinkle: the rows of the table `D_80800970_idtwinklecolour` (ROM content).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TwinklePalette {
    /// The red, green and blue of each row.
    pub colors: Vec<[u8; 3]>,
}

/// The table `D_80800970_idtwinklecolour` (ROM content, D-11).
pub trait TwinklePaletteTable {
    /// The palette the colour twinkle's kernel reads.
    fn twinkle_palette(&self) -> &TwinklePalette;
}

/// What the three twinkles need of the engine, on top of [`LeafEffectsWorld`] (the frame time, the secondary stream's floats, the
/// run of a kernel over a mesh group, the mesh's bounds and vertex count).
pub trait TwinkleWorld: LeafEffectsWorld + TwinklePaletteTable {
    /// An integer from `low` towards `high` from the secondary random stream (`func_800DC214`, `next_secondary_int_in`).
    fn secondary_int_in(&mut self, low: i32, high: i32) -> i32;
    /// Whether the box with these corners is in view (`func_800E3DC0`, `short_box_is_visible`).
    fn short_box_is_visible(&mut self, low: &ShortVec3, high: &ShortVec3) -> bool;
    /// The twinkle effect of the mesh with this id, if the map has one (`idworld_entrypoint_2`, `MapMeshEffects::find_twinkle`).
    fn find_map_twinkle(&mut self, mesh: i32) -> Option<MapEffectIndex>;
    /// The points of that twinkle effect (`idtwinkle_entrypoint_6`, [`TwinkleEffect::current_points`]).
    fn twinkle_points(&mut self, index: MapEffectIndex) -> Vec<TwinklePoint>;
}

/// The squared distance of a vertex from a centre, in 32 bits as the original sums it (wrapping).
fn squared_distance(position: [i16; 3], center: [i16; 3]) -> i32 {
    let mut sum = 0_i32;
    for axis in 0..3 {
        let diff = i32::from(position[axis]) - i32::from(center[axis]);
        sum = sum.wrapping_add(diff.wrapping_mul(diff));
    }
    sum
}

/// F1. `idtwinkle_entrypoint_0`: the gathering's callback for one vertex: when the vertex lies within the radius of the centre
/// and no point has its position yet and the box is not full, it becomes the next point (only its position is written).
///
/// # Panics
///
/// With [`POINTS_BEYOND_BLOCK`] when the search runs past the box (a count above its capacity), with [`POINTS_RELEASED`] after
/// the release.
#[doc(alias = "idtwinkle_entrypoint_0")]
pub fn gather_point(twinkle: &mut TwinkleEffect, vertex: &N64Vertex) {
    let position = vertex.position;
    if twinkle.radius_squared < squared_distance(position, twinkle.pick.center) {
        return;
    }
    let count = twinkle.count;
    let mut found = false;
    for index in 0..usize::try_from(count).unwrap_or(0) {
        if twinkle.point(index).position == position {
            found = true;
            break;
        }
    }
    if !found && (0..TWINKLE_POINT_CAPACITY as i16).contains(&count) {
        twinkle.point_mut(count as usize).position = position;
        twinkle.count += 1;
    }
}

/// F2. `idtwinkle_entrypoint_1` and `idtwinklecolour_entrypoint_1` (the same function in both TUs): the centre search's callback
/// for one vertex: the vertex whose number is the chosen index becomes the centre; the counter counts every vertex.
#[doc(alias = "idtwinkle_entrypoint_1")]
#[doc(alias = "idtwinklecolour_entrypoint_1")]
pub fn pick_center(pick: &mut CenterPick, vertex: &N64Vertex) {
    if pick.index == pick.counter {
        pick.center = vertex.position;
    }
    pick.counter = pick.counter.wrapping_add(1);
}

/// F3. `idtwinkle_entrypoint_2`: the kernel for a run of vertices: each vertex that is a point gets its colour faded towards white
/// by the point's fade (per channel: the colour plus the rest up to 255 times the fade, as a byte); the others stay as the
/// destination has them.
///
/// # Panics
///
/// `src` and `dst` have the same length. At a float conversion where the console stops ([`truncate_to_u32`]), with the vertices
/// before it written. With [`POINTS_BEYOND_BLOCK`] or [`POINTS_RELEASED`] as [`gather_point`].
#[doc(alias = "idtwinkle_entrypoint_2")]
pub fn whiten_points(twinkle: &TwinkleEffect, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "twinkle: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let mut found = None;
        for index in 0..usize::try_from(twinkle.count).unwrap_or(0) {
            if twinkle.point(index).position == input.position {
                found = Some(index);
                break;
            }
        }
        let Some(index) = found else { continue };
        let fade = twinkle.point(index).fade;
        for channel in 0..3 {
            let colour = input.color[channel];
            let rest = 255 - i32::from(colour);
            output.color[channel] =
                truncate_to_u32(f32::from(colour) + rest as f32 * fade).to_le_bytes()[0];
        }
    }
}

/// F4. `func_80800478_idtwinkle`: picks a random vertex as the centre (a draw from 0 to the vertex count, then the walk of the
/// centre search), draws the radius, gathers the points around the centre (the walk of the gathering, from a count of 0), and
/// gives each point its start: fade 0, rate 10, not done, and a delay drawn from 0 to 1 (one draw per point, in order).
#[doc(alias = "func_80800478_idtwinkle")]
fn gather_points<W: TwinkleWorld>(
    world: &mut W,
    twinkle: &mut TwinkleEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    twinkle.pick.index = world.secondary_int_in(0, i32::from(twinkle.vertex_count)) as i16;
    twinkle.pick.counter = 0;
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinklePick(&mut *twinkle));
    let radius =
        world.secondary_int_in(i32::from(twinkle.min_radius), i32::from(twinkle.max_radius));
    twinkle.radius_squared = radius.wrapping_mul(radius);
    twinkle.count = 0;
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleGather(&mut *twinkle));
    for index in 0..usize::try_from(twinkle.count).unwrap_or(0) {
        let delay = world.secondary_float_in(0.0, 1.0);
        let point = twinkle.point_mut(index);
        point.fade = 0.0;
        point.rate = FADE_RATE;
        point.done = false;
        point.delay = delay;
    }
}

/// F5. `idtwinkle_entrypoint_3`: frees the points.
#[doc(alias = "idtwinkle_entrypoint_3")]
pub fn release_twinkle(twinkle: &mut TwinkleEffect) {
    twinkle.points = None;
}

/// The squared length of the mesh's bounds as the sum of the squares of the three sizes (16-bit differences, 32-bit squares and
/// sum, wrapping), and from it the largest radius: a quarter of the diagonal, in 16 bits.
///
/// # Panics
///
/// At the conversion of the square root where the console stops ([`truncate_to_i32`]): a sum that wrapped negative.
fn radius_of_bounds(low: &ShortVec3, high: &ShortVec3) -> i16 {
    let sizes = [
        high.x.wrapping_sub(low.x),
        high.y.wrapping_sub(low.y),
        high.z.wrapping_sub(low.z),
    ];
    let mut sum = 0_i32;
    for size in sizes {
        sum = sum.wrapping_add(i32::from(size) * i32::from(size));
    }
    let diagonal = truncate_to_i32((sum as f32).sqrt());
    truncate_to_i16(diagonal as f32 * 0.25)
}

/// F6. `idtwinkle_entrypoint_4`: starts the twinkle from the mesh group: the vertex count, the largest radius a quarter of the
/// bounds' diagonal and the smallest half of that, the longest wait the effect's id's tenth plus one, the first wait a draw from 0
/// to that, and a box of ten points with a count of 0.
///
/// # Panics
///
/// At the conversion of the diagonal where the console stops ([`truncate_to_i32`]), with the vertex count already stored.
#[doc(alias = "idtwinkle_entrypoint_4")]
pub fn init_twinkle<W: TwinkleWorld>(
    world: &mut W,
    twinkle: &mut TwinkleEffect,
    local_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let (low, high) = world.mesh_group_bounds(groups, mesh);
    twinkle.vertex_count = world.mesh_group_vertex_count(groups, mesh);
    twinkle.max_radius = radius_of_bounds(&low, &high);
    twinkle.min_radius = truncate_to_i16(f32::from(twinkle.max_radius) * 0.5);
    twinkle.max_delay = local_id as f32 * 0.1 + 1.0;
    twinkle.timer = world.secondary_float_in(0.0, twinkle.max_delay);
    twinkle.points = Some(Box::default());
    twinkle.count = 0;
}

/// F7. `idtwinkle_entrypoint_5`: the frame's update. While the timer runs, it counts down, and when it runs out the points are
/// gathered anew. Otherwise each point waits out its delay, then fades in and out at its rate (turning at the top, done below 0),
/// the kernel runs over the mesh group, and when every point is done the timer is drawn from 0 to the longest wait.
///
/// # Panics
///
/// With [`POINTS_BEYOND_BLOCK`] or [`POINTS_RELEASED`] as [`gather_point`].
#[doc(alias = "idtwinkle_entrypoint_5")]
pub fn update_twinkle<W: TwinkleWorld>(
    world: &mut W,
    twinkle: &mut TwinkleEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let delta = world.frame_time();
    if twinkle.timer > 0.0 {
        twinkle.timer -= delta;
        if twinkle.timer <= 0.0 {
            gather_points(world, twinkle, groups, mesh);
        }
        return;
    }
    let mut finished = 0_i32;
    for index in 0..usize::try_from(twinkle.count).unwrap_or(0) {
        let point = twinkle.point_mut(index);
        if point.delay > 0.0 {
            point.delay -= delta;
        } else if !point.done {
            point.fade += f32::from(point.rate) * delta;
            if point.fade >= 1.0 {
                point.fade = 1.0;
                point.rate = point.rate.wrapping_neg();
            } else if point.fade < 0.0 {
                point.fade = 0.0;
                point.done = true;
            }
        } else {
            finished += 1;
        }
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleWhiten(&*twinkle));
    if finished == i32::from(twinkle.count) {
        twinkle.timer = world.secondary_float_in(0.0, twinkle.max_delay);
    }
}

/// F9. `idtwinklea_entrypoint_0`: starts the twinkle alpha. The original clears the two words of its state, which the port does
/// not keep (O10, Q-4dL6-7).
#[doc(alias = "idtwinklea_entrypoint_0")]
pub fn init_twinkle_alpha(alpha: &mut TwinkleAlphaEffect) {
    *alpha = TwinkleAlphaEffect;
}

/// F10. `idtwinklea_entrypoint_2`: the frame's update: when the map has a twinkle on the mesh 200 ids lower, the kernel runs over
/// the mesh group with that twinkle's points.
#[doc(alias = "idtwinklea_entrypoint_2")]
pub fn update_twinkle_alpha<W: TwinkleWorld>(
    world: &mut W,
    _alpha: &mut TwinkleAlphaEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let Some(twinkle) = world.find_map_twinkle(i32::from(mesh) - 200) else {
        return;
    };
    let points = world.twinkle_points(twinkle);
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleShow(&points));
}

/// F11. `idtwinklea_entrypoint_3`: the kernel for a run of vertices: the alpha of each vertex is 255 where a point has its position
/// and 0 elsewhere; the other fields stay as the destination has them.
///
/// # Panics
///
/// `src` and `dst` have the same length.
#[doc(alias = "idtwinklea_entrypoint_3")]
pub fn show_points(points: &[TwinklePoint], src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "twinkle alpha: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let shown = points.iter().any(|point| point.position == input.position);
        output.color[3] = if shown { 255 } else { 0 };
    }
}

impl TwinkleColourEffect {
    /// The sparkle `index`.
    ///
    /// # Panics
    ///
    /// With [`SPARKLES_BEYOND_BLOCK`] for an index beyond the sparkles.
    fn sparkle(&self, index: usize) -> &Sparkle {
        self.sparkles.get(index).expect(SPARKLES_BEYOND_BLOCK)
    }

    /// [`TwinkleColourEffect::sparkle`], writable.
    fn sparkle_mut(&mut self, index: usize) -> &mut Sparkle {
        self.sparkles.get_mut(index).expect(SPARKLES_BEYOND_BLOCK)
    }
}

/// F12. `idtwinklecolour_entrypoint_0`: the placing's callback for one vertex: when the sparkle being re-seeded is done, the vertex
/// lies within the radius of the centre and no sparkle has its position, the sparkle is placed on the vertex (blend 0, rate 10,
/// not done) with a palette row drawn from 0 to 1. The walk goes on over the other vertices; the sparkle is no longer done.
///
/// # Panics
///
/// With [`SPARKLES_BEYOND_BLOCK`] for a sparkle index or count beyond the sparkles.
#[doc(alias = "idtwinklecolour_entrypoint_0")]
pub fn place_sparkle<W: TwinkleWorld>(
    world: &mut W,
    colour: &mut TwinkleColourEffect,
    vertex: &N64Vertex,
) {
    let current = colour.current as usize;
    if !colour.sparkle(current).done {
        return;
    }
    let position = vertex.position;
    if colour.radius_squared < squared_distance(position, colour.pick.center) {
        return;
    }
    for index in 0..usize::try_from(colour.count).unwrap_or(0) {
        if colour.sparkle(index).position == position {
            return;
        }
    }
    let palette_index = world.secondary_int_in(0, 1) as u8;
    let sparkle = colour.sparkle_mut(current);
    sparkle.position = position;
    sparkle.blend = 0.0;
    sparkle.rate = FADE_RATE;
    sparkle.placed = true;
    sparkle.done = false;
    sparkle.palette_index = palette_index;
}

/// F13. `idtwinklecolour_entrypoint_2`: the kernel for a run of vertices: each vertex that is a sparkle gets its colour faded
/// towards the palette's row of the sparkle by the sparkle's blend (per channel: the colour plus the distance to the target times
/// the blend, as a byte); the others stay as the destination has them.
///
/// # Panics
///
/// `src` and `dst` have the same length. At a float conversion where the console stops ([`truncate_to_u32`]), with the vertices
/// before it written. With [`SPARKLES_BEYOND_BLOCK`] for a count beyond the sparkles, with [`PALETTE_INDEX_BEYOND_TABLE`] for a
/// row beyond the table.
#[doc(alias = "idtwinklecolour_entrypoint_2")]
pub fn tint_sparkles(
    colour: &TwinkleColourEffect,
    palette: &TwinklePalette,
    src: &[N64Vertex],
    dst: &mut [N64Vertex],
) {
    assert_eq!(src.len(), dst.len(), "twinkle colour: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let mut found = None;
        for index in 0..usize::try_from(colour.count).unwrap_or(0) {
            if colour.sparkle(index).position == input.position {
                found = Some(index);
                break;
            }
        }
        let Some(index) = found else { continue };
        let sparkle = colour.sparkle(index);
        let target = palette
            .colors
            .get(usize::from(sparkle.palette_index))
            .expect(PALETTE_INDEX_BEYOND_TABLE);
        for ((out, &colour), &goal) in output.color.iter_mut().zip(&input.color).zip(target) {
            let from = i32::from(colour);
            let towards = (i32::from(goal) - from) as f32 * sparkle.blend;
            *out = truncate_to_u32(from as f32 + towards).to_le_bytes()[0];
        }
    }
}

/// F14. `func_80800574_idtwinklecolour`: re-seeds the sparkle `index`: a random vertex becomes the centre (a draw from 0 to the
/// vertex count, then the walk of the centre search), the radius is drawn between the smallest and the largest, and the placing
/// walks over the vertices to find the sparkle's new vertex.
#[doc(alias = "func_80800574_idtwinklecolour")]
fn reseed_sparkle<W: TwinkleWorld>(
    world: &mut W,
    colour: &mut TwinkleColourEffect,
    groups: MeshGroupsRef,
    mesh: i16,
    index: i16,
) {
    colour.pick.index = world.secondary_int_in(0, i32::from(colour.vertex_count)) as i16;
    colour.pick.counter = 0;
    colour.current = index;
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleColourPick(&mut *colour));
    let radius = world.secondary_int_in(i32::from(colour.min_radius), i32::from(colour.max_radius));
    colour.radius_squared = radius.wrapping_mul(radius);
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleColourPlace(&mut *colour));
}

/// F15. `idtwinklecolour_entrypoint_3`: frees the sparkles.
#[doc(alias = "idtwinklecolour_entrypoint_3")]
pub fn release_twinkle_colour(colour: &mut TwinkleColourEffect) {
    colour.sparkles = Vec::new();
}

/// F16. `idtwinklecolour_entrypoint_4`: starts the colour twinkle from the mesh group: the bounds and the vertex count, the largest
/// radius a quarter of the bounds' diagonal and the smallest half of that, the sparkle count the low 16 bits of the effect's id (5
/// if that is 0 or below or above 20), and all sparkles, zeroed and done, re-seeded in order.
///
/// # Panics
///
/// At the conversion of the diagonal where the console stops ([`truncate_to_i32`]), with the bounds and the vertex count already
/// stored.
#[doc(alias = "idtwinklecolour_entrypoint_4")]
pub fn init_twinkle_colour<W: TwinkleWorld>(
    world: &mut W,
    colour: &mut TwinkleColourEffect,
    local_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let (low, high) = world.mesh_group_bounds(groups, mesh);
    colour.low = low;
    colour.high = high;
    colour.vertex_count = world.mesh_group_vertex_count(groups, mesh);
    colour.max_radius = radius_of_bounds(&low, &high);
    colour.count = local_id as i16;
    colour.min_radius = truncate_to_i16(f32::from(colour.max_radius) * 0.5);
    if colour.count <= 0 || colour.count > SPARKLE_LIMIT {
        colour.count = DEFAULT_SPARKLE_COUNT;
    }
    colour.sparkles = vec![Sparkle::default(); colour.count as usize];
    for index in 0..colour.count {
        colour.sparkle_mut(index as usize).done = true;
        reseed_sparkle(world, colour, groups, mesh, index);
    }
}

/// F17. `idtwinklecolour_entrypoint_5`: the frame's update, only while the bounds are in view: each sparkle fades in and out at its
/// rate (turning at the top, done below 0), the kernel runs over the mesh group, and each sparkle that is done is re-seeded.
///
/// # Panics
///
/// With [`SPARKLES_BEYOND_BLOCK`] for a count beyond the sparkles.
#[doc(alias = "idtwinklecolour_entrypoint_5")]
pub fn update_twinkle_colour<W: TwinkleWorld>(
    world: &mut W,
    colour: &mut TwinkleColourEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let delta = world.frame_time();
    if !world.short_box_is_visible(&colour.low, &colour.high) {
        return;
    }
    for index in 0..usize::try_from(colour.count).unwrap_or(0) {
        let sparkle = colour.sparkle_mut(index);
        sparkle.blend += f32::from(sparkle.rate) * delta;
        if sparkle.blend >= 1.0 {
            sparkle.blend = 1.0;
            sparkle.rate = sparkle.rate.wrapping_neg();
        } else if sparkle.blend < 0.0 {
            sparkle.blend = 0.0;
            sparkle.done = true;
        }
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::TwinkleColourTint(&*colour));
    for index in 0..colour.count.max(0) {
        if colour.sparkle(index as usize).done {
            reseed_sparkle(world, colour, groups, mesh, index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::mesh_fx::wibble::WibbleSettingsTable;
    use bt_core::math::float::FLOAT_TRAP;
    use bt_core::math::vec3::Vec3;

    const GROUPS: MeshGroupsRef = MeshGroupsRef(7);

    /// The world of the tests: the draws and the vertices are the test's, and the kernels run their callbacks over the vertices as the
    /// game's walk does.
    #[derive(Default)]
    struct TestWorld {
        frame: f32,
        ints: Vec<i32>,
        floats: Vec<f32>,
        asked_ints: Vec<(i32, i32)>,
        asked_floats: Vec<(f32, f32)>,
        vertices: Vec<N64Vertex>,
        written: Vec<N64Vertex>,
        palette: TwinklePalette,
        bounds: (ShortVec3, ShortVec3),
        vertex_count: i16,
        visible: bool,
        boxes: Vec<(ShortVec3, ShortVec3)>,
        /// The twinkle the map has on one mesh id, with its points.
        map_twinkle: Option<(i32, Vec<TwinklePoint>)>,
        asked_meshes: Vec<i32>,
        kernels: Vec<&'static str>,
        table: WibbleSettingsTable,
    }

    impl TestWorld {
        fn with_vertices(positions: &[[i16; 3]]) -> TestWorld {
            let mut world = TestWorld::default();
            for position in positions {
                let mut vertex = N64Vertex::from_bytes(&[0; 16]);
                vertex.position = *position;
                vertex.color = [100, 100, 100, 7];
                world.vertices.push(vertex);
            }
            world.vertex_count = positions.len() as i16;
            world.palette = TwinklePalette {
                colors: vec![
                    [255, 255, 255],
                    [0, 0, 0],
                    [10, 20, 30],
                    [0, 0, 0],
                    [0, 0, 0],
                ],
            };
            world
        }
    }

    impl LeafEffectsWorld for TestWorld {
        fn frame_time(&self) -> f32 {
            self.frame
        }

        fn secondary_float_in(&mut self, low: f32, high: f32) -> f32 {
            self.asked_floats.push((low, high));
            if self.floats.is_empty() {
                low
            } else {
                self.floats.remove(0)
            }
        }

        fn run_leaf_kernel(&mut self, _groups: MeshGroupsRef, _mesh: i16, kernel: LeafKernel<'_>) {
            let vertices = self.vertices.clone();
            let mut out = vertices.clone();
            match kernel {
                LeafKernel::TwinklePick(twinkle) => {
                    self.kernels.push("pick");
                    for vertex in &vertices {
                        pick_center(&mut twinkle.pick, vertex);
                    }
                }
                LeafKernel::TwinkleGather(twinkle) => {
                    self.kernels.push("gather");
                    for vertex in &vertices {
                        gather_point(twinkle, vertex);
                    }
                }
                LeafKernel::TwinkleWhiten(twinkle) => {
                    self.kernels.push("whiten");
                    whiten_points(twinkle, &vertices, &mut out);
                }
                LeafKernel::TwinkleShow(points) => {
                    self.kernels.push("show");
                    show_points(points, &vertices, &mut out);
                }
                LeafKernel::TwinkleColourPick(colour) => {
                    self.kernels.push("colour pick");
                    for vertex in &vertices {
                        pick_center(&mut colour.pick, vertex);
                    }
                }
                LeafKernel::TwinkleColourPlace(colour) => {
                    self.kernels.push("colour place");
                    for vertex in &vertices {
                        place_sparkle(self, colour, vertex);
                    }
                }
                LeafKernel::TwinkleColourTint(colour) => {
                    self.kernels.push("colour tint");
                    let palette = self.palette.clone();
                    tint_sparkles(colour, &palette, &vertices, &mut out);
                }
                _ => panic!("not a twinkle kernel"),
            }
            self.written = out;
        }

        fn wibble_settings(&self) -> &WibbleSettingsTable {
            &self.table
        }

        fn mesh_group_bounds(&mut self, _: MeshGroupsRef, _: i16) -> (ShortVec3, ShortVec3) {
            self.bounds
        }

        fn mesh_group_vertex_count(&mut self, _: MeshGroupsRef, _: i16) -> i16 {
            self.vertex_count
        }

        fn box_is_visible(&mut self, _: &Vec3, _: &Vec3) -> bool {
            unreachable!("the twinkles test short boxes")
        }
    }

    impl TwinklePaletteTable for TestWorld {
        fn twinkle_palette(&self) -> &TwinklePalette {
            &self.palette
        }
    }

    impl TwinkleWorld for TestWorld {
        fn secondary_int_in(&mut self, low: i32, high: i32) -> i32 {
            self.asked_ints.push((low, high));
            if self.ints.is_empty() {
                low
            } else {
                self.ints.remove(0)
            }
        }

        fn short_box_is_visible(&mut self, low: &ShortVec3, high: &ShortVec3) -> bool {
            self.boxes.push((*low, *high));
            self.visible
        }

        fn find_map_twinkle(&mut self, mesh: i32) -> Option<MapEffectIndex> {
            self.asked_meshes.push(mesh);
            self.map_twinkle
                .as_ref()
                .filter(|(id, _)| *id == mesh)
                .map(|_| MapEffectIndex(3))
        }

        fn twinkle_points(&mut self, index: MapEffectIndex) -> Vec<TwinklePoint> {
            assert_eq!(index, MapEffectIndex(3));
            self.map_twinkle.as_ref().expect("a twinkle").1.clone()
        }
    }

    fn vertex_at(position: [i16; 3]) -> N64Vertex {
        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
        vertex.position = position;
        vertex
    }

    fn point_at(position: [i16; 3]) -> TwinklePoint {
        TwinklePoint {
            position,
            ..TwinklePoint::default()
        }
    }

    fn twinkle_with(points: &[TwinklePoint]) -> TwinkleEffect {
        let mut block = Box::<[TwinklePoint; TWINKLE_POINT_CAPACITY]>::default();
        block[..points.len()].copy_from_slice(points);
        TwinkleEffect {
            count: points.len() as i16,
            points: Some(block),
            ..TwinkleEffect::default()
        }
    }

    // ----------------------------------------------------------- the gathering

    #[test]
    fn a_vertex_within_the_radius_becomes_the_next_point_once() {
        let mut twinkle = twinkle_with(&[]);
        twinkle.radius_squared = 25;
        twinkle.pick.center = [1, 2, 3];
        gather_point(&mut twinkle, &vertex_at([4, 6, 3]));
        assert_eq!(twinkle.count, 1);
        assert_eq!(twinkle.point(0).position, [4, 6, 3]);
        gather_point(&mut twinkle, &vertex_at([4, 6, 3]));
        assert_eq!(twinkle.count, 1, "no point twice");
        gather_point(&mut twinkle, &vertex_at([4, 6, 4]));
        assert_eq!(twinkle.count, 1, "26 is beyond 25");
        gather_point(&mut twinkle, &vertex_at([5, 2, 3]));
        assert_eq!(twinkle.count, 2);
        assert_eq!(twinkle.point(1).position, [5, 2, 3]);
        assert_eq!(twinkle.point(1).fade, 0.0, "only the position is written");
    }

    #[test]
    fn a_full_box_gathers_no_more() {
        let mut twinkle = twinkle_with(&[]);
        twinkle.radius_squared = i32::MAX;
        for x in 0..12 {
            gather_point(&mut twinkle, &vertex_at([x, 0, 0]));
        }
        assert_eq!(twinkle.count, 10);
        assert_eq!(twinkle.point(9).position, [9, 0, 0]);
    }

    #[test]
    fn the_squared_distance_wraps_in_32_bits() {
        let mut twinkle = twinkle_with(&[]);
        twinkle.pick.center = [-3, -3, -3];
        twinkle.radius_squared = 0;
        // 32770 squared three times is above 2^31: the sum wraps negative, which is within a radius of 0.
        gather_point(&mut twinkle, &vertex_at([32767, 32767, 32767]));
        assert_eq!(twinkle.count, 1);
        assert_eq!(squared_distance([32767, 0, 0], [-3, 0, 0]), 32770 * 32770);
    }

    #[test]
    fn the_centre_is_the_vertex_with_the_chosen_number() {
        let mut pick = CenterPick {
            index: 1,
            ..CenterPick::default()
        };
        pick_center(&mut pick, &vertex_at([1, 1, 1]));
        assert_eq!((pick.center, pick.counter), ([0, 0, 0], 1));
        pick_center(&mut pick, &vertex_at([2, 3, 4]));
        assert_eq!((pick.center, pick.counter), ([2, 3, 4], 2));
        pick_center(&mut pick, &vertex_at([9, 9, 9]));
        assert_eq!((pick.center, pick.counter), ([2, 3, 4], 3));
        pick.counter = i16::MAX;
        pick_center(&mut pick, &vertex_at([9, 9, 9]));
        assert_eq!(pick.counter, i16::MIN, "the counter wraps");
    }

    // ----------------------------------------------------------- the kernels

    #[test]
    fn the_whitening_fades_the_colour_of_a_point_towards_white() {
        let mut twinkle = twinkle_with(&[point_at([1, 2, 3])]);
        twinkle.points.as_mut().unwrap()[0].fade = 0.5;
        let mut src = [vertex_at([1, 2, 3]), vertex_at([1, 2, 4])];
        for vertex in &mut src {
            vertex.color = [0, 100, 255, 9];
        }
        let mut dst = src;
        dst[0].color = [1, 1, 1, 1];
        dst[1].color = [2, 2, 2, 2];
        whiten_points(&twinkle, &src, &mut dst);
        assert_eq!(
            dst[0].color,
            [127, 177, 255, 1],
            "the alpha stays as the destination has it"
        );
        assert_eq!(dst[1].color, [2, 2, 2, 2], "no point there");
    }

    #[test]
    fn a_negative_count_whitens_nothing() {
        let mut twinkle = twinkle_with(&[point_at([1, 2, 3])]);
        twinkle.count = -1;
        let src = [vertex_at([1, 2, 3])];
        let mut dst = [vertex_at([1, 2, 3])];
        dst[0].color = [7, 7, 7, 7];
        whiten_points(&twinkle, &src, &mut dst);
        assert_eq!(dst[0].color, [7, 7, 7, 7]);
    }

    #[test]
    fn the_whitening_converts_like_the_console() {
        let mut twinkle = twinkle_with(&[point_at([0, 0, 0])]);
        let mut src = [vertex_at([0, 0, 0])];
        src[0].color = [0, 0, 0, 0];
        let mut dst = src;
        twinkle.points.as_mut().unwrap()[0].fade = -0.5;
        whiten_points(&twinkle, &src, &mut dst);
        assert_eq!(
            dst[0].color[0], 255,
            "a negative result converts to all ones, then its low byte"
        );
        twinkle.points.as_mut().unwrap()[0].fade = 1.0;
        whiten_points(&twinkle, &src, &mut dst);
        assert_eq!(dst[0].color[..3], [255, 255, 255]);
        twinkle.points.as_mut().unwrap()[0].fade = 1e10;
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            whiten_points(&twinkle, &src, &mut dst);
        }));
        let message = *caught.unwrap_err().downcast::<String>().unwrap();
        assert!(message.starts_with(FLOAT_TRAP));
    }

    #[test]
    fn the_alpha_kernel_shows_the_points_only() {
        let points = [point_at([1, 1, 1]), point_at([2, 2, 2])];
        let src = [
            vertex_at([2, 2, 2]),
            vertex_at([1, 1, 2]),
            vertex_at([1, 1, 1]),
        ];
        let mut dst = src;
        for vertex in &mut dst {
            vertex.color = [5, 6, 7, 8];
        }
        show_points(&points, &src, &mut dst);
        assert_eq!(
            dst.map(|v| v.color),
            [[5, 6, 7, 255], [5, 6, 7, 0], [5, 6, 7, 255]]
        );
        show_points(&[], &src, &mut dst);
        assert_eq!(dst.map(|v| v.color[3]), [0, 0, 0]);
    }

    #[test]
    #[should_panic(expected = "twinkle alpha: a run of two lengths")]
    fn the_alpha_kernel_needs_runs_of_one_length() {
        show_points(&[], &[vertex_at([0; 3])], &mut []);
    }

    #[test]
    #[should_panic(expected = "twinkle: a run of two lengths")]
    fn the_whitening_needs_runs_of_one_length() {
        whiten_points(&twinkle_with(&[]), &[vertex_at([0; 3])], &mut []);
    }

    // ----------------------------------------------------------- the twinkle

    #[test]
    fn the_init_sizes_the_radii_from_the_bounds() {
        let mut world = TestWorld {
            bounds: (ShortVec3::new(0, 0, 5), ShortVec3::new(300, 400, 5)),
            vertex_count: 33,
            floats: vec![0.75],
            ..TestWorld::default()
        };
        let mut twinkle = TwinkleEffect::default();
        init_twinkle(&mut world, &mut twinkle, 5, GROUPS, 2);
        assert_eq!(twinkle.vertex_count, 33);
        assert_eq!((twinkle.max_radius, twinkle.min_radius), (125, 62));
        assert_eq!(twinkle.max_delay, 1.5);
        assert_eq!(twinkle.timer, 0.75);
        assert_eq!(world.asked_floats, vec![(0.0, 1.5)]);
        assert_eq!(twinkle.count, 0);
        assert!(twinkle.points.is_some());
        release_twinkle(&mut twinkle);
        assert!(twinkle.points.is_none());
    }

    #[test]
    fn the_init_stops_where_the_console_does() {
        let mut world = TestWorld {
            bounds: (ShortVec3::new(-15000, 0, 0), ShortVec3::new(15000, 0, 0)),
            vertex_count: 9,
            ..TestWorld::default()
        };
        let mut twinkle = TwinkleEffect::default();
        // 30000 squared is 900 million; 3 sizes of that would wrap, one does not: no trap here.
        init_twinkle(&mut world, &mut twinkle, 0, GROUPS, 2);
        assert_eq!(twinkle.max_radius, 7500);
        world.bounds = (
            ShortVec3::new(-15000, -15000, -15000),
            ShortVec3::new(15000, 15000, 15000),
        );
        let mut twinkle = TwinkleEffect::default();
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            init_twinkle(&mut world, &mut twinkle, 0, GROUPS, 2);
        }));
        let message = *caught.unwrap_err().downcast::<String>().unwrap();
        assert!(message.starts_with(FLOAT_TRAP), "{message}");
        assert_eq!(twinkle.vertex_count, 9, "stored before the conversion");
        assert!(twinkle.points.is_none());
    }

    #[test]
    fn a_running_timer_counts_down_and_gathers_when_it_runs_out() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0], [1, 0, 0], [2, 0, 0], [30, 0, 0]]);
        // The box still holds the last round's points: the start overwrites fade, rate and done of every gathered one.
        let leftover = TwinklePoint {
            fade: 0.9,
            rate: -3,
            done: true,
            ..TwinklePoint::default()
        };
        let mut twinkle = twinkle_with(&[leftover; 4]);
        twinkle.count = 0;
        twinkle.vertex_count = 4;
        twinkle.min_radius = 1;
        twinkle.max_radius = 3;
        twinkle.timer = 0.5;
        world.frame = 0.25;
        update_twinkle(&mut world, &mut twinkle, GROUPS, 4);
        assert_eq!(twinkle.timer, 0.25);
        assert!(world.kernels.is_empty() && world.asked_ints.is_empty());
        // The next frame runs it out: the centre is vertex 1, the radius 2.
        world.ints = vec![1, 2];
        world.floats = vec![0.5, 0.75, 0.25];
        update_twinkle(&mut world, &mut twinkle, GROUPS, 4);
        assert_eq!(twinkle.timer, 0.0);
        assert_eq!(world.kernels, ["pick", "gather"]);
        assert_eq!(world.asked_ints, vec![(0, 4), (1, 3)]);
        assert_eq!(
            (
                twinkle.pick.index,
                twinkle.pick.center,
                twinkle.radius_squared
            ),
            (1, [1, 0, 0], 4)
        );
        assert_eq!(twinkle.count, 3);
        assert_eq!(world.asked_floats, vec![(0.0, 1.0); 3]);
        for (index, delay) in [0.5, 0.75, 0.25].into_iter().enumerate() {
            let point = twinkle.point(index);
            assert_eq!(
                (point.fade, point.rate, point.done, point.delay),
                (0.0, 10, false, delay)
            );
            assert_eq!(point.position, [index as i16, 0, 0]);
        }
    }

    #[test]
    fn a_point_that_reaches_one_exactly_turns_and_a_negative_count_runs_none() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.125;
        let top = TwinklePoint {
            rate: 8,
            fade: 0.0,
            ..point_at([0, 0, 0])
        };
        let mut twinkle = twinkle_with(&[top]);
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!((twinkle.point(0).fade, twinkle.point(0).rate), (1.0, -8));
        // Exactly 0 is not below 0: the point is not done.
        twinkle.points.as_mut().unwrap()[0].fade = 0.5;
        twinkle.points.as_mut().unwrap()[0].rate = -4;
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!((twinkle.point(0).fade, twinkle.point(0).done), (0.0, false));
        twinkle.count = -1;
        twinkle.points.as_mut().unwrap()[0].fade = 0.5;
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!(twinkle.point(0).fade, 0.5, "no point runs");
    }

    #[test]
    fn the_points_wait_fade_in_turn_and_finish() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.05;
        let mut points = [point_at([0, 0, 0]); 4];
        points[0].delay = 0.1;
        points[1].rate = 10;
        points[2].rate = 10;
        points[2].fade = 0.9;
        points[3].rate = -10;
        points[3].fade = 0.1;
        let mut twinkle = twinkle_with(&points);
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!(world.kernels, ["whiten"]);
        let after = twinkle.current_points().to_vec();
        assert_eq!(
            (after[0].delay, after[0].fade),
            (0.1 - 0.05, 0.0),
            "waiting"
        );
        assert_eq!(after[1].fade, 0.5);
        assert_eq!(
            (after[2].fade, after[2].rate),
            (1.0, -10),
            "turned at the top"
        );
        assert_eq!((after[3].fade, after[3].done), (0.0, true), "done below 0");
        // The done point counts as finished on the next frame; the others are not: no new timer.
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert!(world.asked_floats.is_empty());
    }

    #[test]
    fn a_finished_twinkle_draws_its_timer() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.05;
        world.floats = vec![2.5];
        let mut done = point_at([0, 0, 0]);
        done.done = true;
        let mut twinkle = twinkle_with(&[done, done]);
        twinkle.max_delay = 3.0;
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!(twinkle.timer, 2.5);
        assert_eq!(world.asked_floats, vec![(0.0, 3.0)]);
        // With no points at all the count of finished points equals the count: the same.
        let mut twinkle = twinkle_with(&[]);
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!(world.asked_floats.len(), 2);
    }

    #[test]
    fn the_rate_negates_in_8_bits() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 1.0;
        let mut point = point_at([0, 0, 0]);
        point.rate = i8::MIN;
        point.fade = 2.0;
        let mut twinkle = twinkle_with(&[point]);
        update_twinkle(&mut world, &mut twinkle, GROUPS, 0);
        assert_eq!(twinkle.point(0).rate, i8::MIN);
    }

    #[test]
    fn the_current_points_are_the_counted_ones() {
        let mut twinkle = twinkle_with(&[point_at([1, 1, 1]), point_at([2, 2, 2])]);
        assert_eq!(twinkle.current_points().len(), 2);
        assert_eq!(twinkle.current_points()[1].position, [2, 2, 2]);
        twinkle.count = 0;
        assert!(twinkle.current_points().is_empty());
        twinkle.count = -3;
        assert!(twinkle.current_points().is_empty());
        twinkle.count = 10;
        assert_eq!(twinkle.current_points().len(), 10);
        let mut released = twinkle_with(&[]);
        release_twinkle(&mut released);
        assert!(
            released.current_points().is_empty(),
            "the range is empty without points"
        );
    }

    #[test]
    #[should_panic(expected = "the point count is above the capacity")]
    fn a_count_beyond_the_box_stops() {
        let mut twinkle = twinkle_with(&[]);
        twinkle.count = 11;
        let _ = twinkle.current_points();
    }

    #[test]
    #[should_panic(expected = "the points were released")]
    fn a_released_twinkle_has_no_points() {
        let mut twinkle = twinkle_with(&[point_at([0; 3])]);
        release_twinkle(&mut twinkle);
        let _ = twinkle.current_points();
    }

    // ----------------------------------------------------------- the twinkle alpha

    #[test]
    fn the_alpha_shows_the_points_of_the_twinkle_200_ids_lower() {
        let mut world = TestWorld::with_vertices(&[[1, 1, 1], [2, 2, 2]]);
        world.map_twinkle = Some((17, vec![point_at([2, 2, 2])]));
        let mut alpha = TwinkleAlphaEffect;
        init_twinkle_alpha(&mut alpha);
        update_twinkle_alpha(&mut world, &mut alpha, GROUPS, 217);
        assert_eq!(world.asked_meshes, vec![17]);
        assert_eq!(world.kernels, ["show"]);
        assert_eq!(
            world.written.iter().map(|v| v.color[3]).collect::<Vec<_>>(),
            [0, 255]
        );
        update_twinkle_alpha(&mut world, &mut alpha, GROUPS, 218);
        assert_eq!(world.asked_meshes, vec![17, 18]);
        assert_eq!(
            world.kernels,
            ["show"],
            "no twinkle on that mesh: nothing runs"
        );
    }

    // ----------------------------------------------------------- the colour twinkle

    fn palette() -> TwinklePalette {
        TwinklePalette {
            colors: vec![
                [255, 255, 255],
                [0, 0, 0],
                [10, 20, 30],
                [0, 0, 0],
                [0, 0, 0],
            ],
        }
    }

    fn colour_with(sparkles: &[Sparkle]) -> TwinkleColourEffect {
        TwinkleColourEffect {
            count: sparkles.len() as i16,
            sparkles: sparkles.to_vec(),
            ..TwinkleColourEffect::default()
        }
    }

    #[test]
    fn a_done_sparkle_is_placed_on_a_vertex_in_range_that_no_sparkle_has() {
        let mut world = TestWorld {
            ints: vec![1],
            ..TestWorld::default()
        };
        let done = Sparkle {
            done: true,
            ..Sparkle::default()
        };
        let taken = Sparkle {
            position: [1, 0, 0],
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[taken, done]);
        colour.current = 1;
        colour.radius_squared = 9;
        colour.pick.center = [0, 0, 0];
        place_sparkle(&mut world, &mut colour, &vertex_at([4, 0, 0]));
        assert!(world.asked_ints.is_empty(), "beyond the radius");
        place_sparkle(&mut world, &mut colour, &vertex_at([1, 0, 0]));
        assert!(world.asked_ints.is_empty(), "another sparkle has it");
        place_sparkle(&mut world, &mut colour, &vertex_at([2, 1, 0]));
        let sparkle = colour.sparkle(1);
        assert_eq!(
            (
                sparkle.position,
                sparkle.blend,
                sparkle.rate,
                sparkle.placed,
                sparkle.done,
                sparkle.palette_index
            ),
            ([2, 1, 0], 0.0, 10, true, false, 1)
        );
        assert_eq!(world.asked_ints, vec![(0, 1)]);
        // The sparkle is no longer done: the walk goes on without effect.
        place_sparkle(&mut world, &mut colour, &vertex_at([0, 0, 0]));
        assert_eq!(colour.sparkle(1).position, [2, 1, 0]);
        assert_eq!(world.asked_ints.len(), 1);
    }

    #[test]
    fn the_colour_kernel_fades_towards_the_palette_row() {
        let sparkle = Sparkle {
            position: [1, 2, 3],
            blend: 0.5,
            palette_index: 2,
            ..Sparkle::default()
        };
        let colour = colour_with(&[sparkle]);
        let mut src = [vertex_at([1, 2, 3]), vertex_at([0, 2, 3])];
        for vertex in &mut src {
            vertex.color = [20, 20, 20, 9];
        }
        let mut dst = src;
        dst[0].color = [0, 0, 0, 1];
        dst[1].color = [4, 4, 4, 4];
        tint_sparkles(&colour, &palette(), &src, &mut dst);
        assert_eq!(dst[0].color, [15, 20, 25, 1]);
        assert_eq!(dst[1].color, [4, 4, 4, 4]);
        let mut white = colour.clone();
        white.sparkles[0].palette_index = 0;
        white.sparkles[0].blend = -1.0;
        tint_sparkles(&white, &palette(), &src, &mut dst);
        assert_eq!(
            dst[0].color[..3],
            [255, 255, 255],
            "20 + (255 - 20) * -1 is -215: all ones, low byte"
        );
    }

    #[test]
    #[should_panic(expected = "twinkle colour: palette index beyond the table")]
    fn a_palette_index_beyond_the_table_stops() {
        let sparkle = Sparkle {
            palette_index: 5,
            ..Sparkle::default()
        };
        let mut dst = [vertex_at([0; 3])];
        tint_sparkles(
            &colour_with(&[sparkle]),
            &palette(),
            &[vertex_at([0; 3])],
            &mut dst,
        );
    }

    #[test]
    fn the_colour_init_counts_the_sparkles_and_seeds_each() {
        for (local_id, count) in [
            (0, 5),
            (1, 1),
            (20, 20),
            (21, 5),
            (-1, 5),
            (65_541, 5),
            (3 + 65_536, 3),
        ] {
            let mut world = TestWorld::with_vertices(&[[0, 0, 0], [1, 0, 0]]);
            world.bounds = (ShortVec3::new(0, 0, 0), ShortVec3::new(100, 0, 0));
            world.vertex_count = 2;
            world.ints = vec![1, 10];
            let mut colour = TwinkleColourEffect::default();
            init_twinkle_colour(&mut world, &mut colour, local_id, GROUPS, 2);
            assert_eq!(colour.count, count, "id {local_id}");
            assert_eq!(colour.sparkles.len(), usize::try_from(count).unwrap());
            assert_eq!((colour.max_radius, colour.min_radius), (25, 12));
            assert_eq!(
                (colour.low, colour.high),
                (ShortVec3::new(0, 0, 0), ShortVec3::new(100, 0, 0))
            );
            assert_eq!(colour.vertex_count, 2);
            // Two draws per sparkle: the centre from 0 to the vertex count, the radius from the smallest to the largest (and the
            // palette row of each sparkle that finds a vertex).
            assert!(world.asked_ints.len() >= 2 * usize::try_from(count).unwrap());
            assert_eq!(world.asked_ints[..2], [(0, 2), (12, 25)]);
            assert_eq!(world.kernels[..2], ["colour pick", "colour place"]);
            // Placed on the first vertex within the radius that no sparkle has yet: the zeroed sparkles all stand at the origin.
            assert_eq!(colour.sparkle(0).position, [1, 0, 0]);
            assert!(!colour.sparkle(0).done);
        }
    }

    #[test]
    fn the_colour_update_runs_only_in_view() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.05;
        let sparkle = Sparkle {
            rate: 10,
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[sparkle]);
        colour.low = ShortVec3::new(1, 2, 3);
        colour.high = ShortVec3::new(4, 5, 6);
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(world.boxes, vec![(colour.low, colour.high)]);
        assert_eq!(colour.sparkle(0).blend, 0.0);
        assert!(world.kernels.is_empty());
        world.visible = true;
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(colour.sparkle(0).blend, 0.5);
        assert_eq!(world.kernels, ["colour tint"]);
    }

    #[test]
    fn a_sparkle_turns_at_the_top_and_is_reseeded_when_done() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0], [1, 0, 0]]);
        world.frame = 1.0;
        world.visible = true;
        world.vertex_count = 2;
        let up = Sparkle {
            blend: 0.5,
            rate: 10,
            position: [5, 5, 5],
            ..Sparkle::default()
        };
        let down = Sparkle {
            blend: 0.5,
            rate: -10,
            position: [9, 9, 9],
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[up, down]);
        colour.max_radius = 5;
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(
            (
                colour.sparkle(0).blend,
                colour.sparkle(0).rate,
                colour.sparkle(0).done
            ),
            (1.0, -10, false)
        );
        assert_eq!(
            (colour.sparkle(1).blend, colour.sparkle(1).done),
            (0.0, false),
            "placed again on a vertex"
        );
        assert_eq!(colour.sparkle(1).position, [0, 0, 0]);
        assert_eq!(colour.current, 1, "the sparkle that was re-seeded");
        assert_eq!(
            world.kernels,
            ["colour tint", "colour pick", "colour place"]
        );
        let rate = Sparkle {
            rate: i8::MIN,
            blend: 2.0,
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[rate]);
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(colour.sparkle(0).rate, i8::MIN);
    }

    #[test]
    fn a_negative_sparkle_count_runs_no_sparkle() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.5;
        world.visible = true;
        let sparkle = Sparkle {
            position: [0, 0, 0],
            blend: 0.25,
            rate: 2,
            done: true,
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[sparkle]);
        colour.count = -1;
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(colour.sparkle(0).blend, 0.25, "the update");
        // The search of the placing and the kernel see no sparkle either.
        colour.current = 0;
        colour.radius_squared = 1;
        place_sparkle(&mut world, &mut colour, &vertex_at([0, 0, 0]));
        assert!(colour.sparkle(0).placed, "no sparkle holds the position");
        colour.sparkles[0].blend = 1.0;
        colour.sparkles[0].palette_index = 2;
        let mut src = [vertex_at([0, 0, 0])];
        src[0].color = [20, 20, 20, 9];
        let mut dst = src;
        tint_sparkles(&colour, &palette(), &src, &mut dst);
        assert_eq!(dst[0].color, [20, 20, 20, 9]);
    }

    #[test]
    fn a_sparkle_that_reaches_zero_exactly_is_not_done() {
        let mut world = TestWorld::with_vertices(&[[0, 0, 0]]);
        world.frame = 0.0625;
        world.visible = true;
        let sparkle = Sparkle {
            blend: 0.5,
            rate: -8,
            ..Sparkle::default()
        };
        let mut colour = colour_with(&[sparkle]);
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
        assert_eq!(
            (colour.sparkle(0).blend, colour.sparkle(0).done),
            (0.0, false)
        );
        assert_eq!(world.kernels, ["colour tint"], "nothing re-seeded");
    }

    #[test]
    #[should_panic(expected = "the sparkle index is beyond the sparkles' block")]
    fn a_sparkle_beyond_the_block_stops() {
        let mut colour = colour_with(&[Sparkle::default()]);
        colour.count = 2;
        let mut world = TestWorld {
            visible: true,
            ..TestWorld::default()
        };
        update_twinkle_colour(&mut world, &mut colour, GROUPS, 1);
    }

    #[test]
    fn the_release_frees_the_sparkles() {
        let mut colour = colour_with(&[Sparkle::default()]);
        release_twinkle_colour(&mut colour);
        assert!(colour.sparkles.is_empty());
    }
}
