//! `world::mesh_fx::gold_hoard` (TU `ch/idgoldhorde.c`, wave 4d, unit `l6/furnace_fire`): the gold hoard's sparkle. From time to
//! time the actor picks a random vertex of its mesh group and walks the group's vertices to it; the callback spawns a sparkle at
//! the chosen vertex, moved along its normal.
//!
//! | Original | Rust |
//! |---|---|
//! | `chidgoldhorde_entrypoint_0` | [`gold_hoard_entry`] |
//! | `func_8080000C_chidgoldhorde` | [`gold_hoard_first_update`] |
//! | `chidgoldhorde_entrypoint_1` | [`gold_hoard_vertex`] |
//! | `func_8080015C_chidgoldhorde` | [`gold_hoard_update`] |
//!
//! The block 0 of the actor (0xC bytes) is [`GoldHoard`]. The world walks the group's vertices with [`gold_hoard_vertex`] (G3: the
//! original passes the callback's address and the marker of the actor to `_glid_entrypoint_3`).
//!
//! # Equivalence decisions
//!
//! - **The counter wraps** (a halfword): `counter++` in the original.
//! - **The chance is the actor's yaw over 360** (the original multiplies by the constant folded to a float).
//! - **The block is fetched where the original fetches it** ([`GoldHoardEnv::gold_hoard_block`]); [`GoldHoardEnv::gold_hoard_at`]
//!   reads the block it names without a call.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - The update asks the random stream for a vertex between 0 and the group's count: with a count of 0 (a group without vertices)
//!   the draw is the stream's own for that range, and no vertex is ever the target; the original does the same.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, MeshGroupsRef};
use bt_core::math::vec3::{ShortVec3, Vec3, add_assign, short_to_float};

/// The gold hoard's actor id.
pub const GOLD_HOARD: ActorId = ActorId(0x1BD);

/// The kind of sparkle the hoard spawns.
const SPARKLE_KIND: i32 = 9;

/// How far a unit of a vertex's normal moves the sparkle (0.39370078 is 1 / 2.54).
const NORMAL_SCALE: f32 = 0.393_700_78;

/// The yaw's share of a turn: the chance is the actor's yaw over 360 degrees.
const TURN: f32 = 1.0 / 360.0;

/// T8. The block 0 of the gold hoard (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GoldHoard {
    /// The mesh group's id, the actor's instance number (+0).
    pub mesh: i16,
    /// How many vertices the group has (+2).
    pub vertex_count: i16,
    /// How many vertices the walk has passed (+4).
    pub counter: i16,
    /// The vertex that gets the sparkle (+6).
    pub target: i16,
    /// The chance each frame that a new walk starts (+8).
    pub chance: f32,
}

/// A block 0 of a gold hoard, as the world names it (the original's pointer that `func_80100094` hands out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoldHoardBlock(pub usize);

/// What the gold hoard asks of the rest of the game, one method per original callee that the oracle replaces by a stub (R-reach).
pub trait GoldHoardEnv: ActorWorld {
    /// `func_80100094(actor, 0)`: the actor's block 0.
    fn gold_hoard_block(&mut self, actor: ActorIndex) -> GoldHoardBlock;
    /// The block a [`GoldHoardBlock`] names (the memory behind the pointer; no call of the original).
    fn gold_hoard_at(&mut self, block: GoldHoardBlock) -> &mut GoldHoard;
    /// `func_800BEA88(0)`: the mesh groups of the map model's layer 0.
    fn map_mesh_groups(&mut self) -> MeshGroupsRef;
    /// `_glidmake_entrypoint_3`: the number of vertices of a mesh group.
    fn mesh_group_vertex_count(&mut self, groups: MeshGroupsRef, mesh: i16) -> i16;
    /// `func_800DC0C0`: a float in 0 to 1 from the primary stream.
    fn next_unit(&mut self) -> f32;
    /// `func_800DC128`: an integer between two bounds from the primary stream.
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `_glid_entrypoint_3` with the hoard's callback: the world calls [`gold_hoard_vertex`] for each vertex of the mesh group, with
    /// the vertex's position and its normal, and the marker it was given.
    fn visit_vertices(&mut self, groups: MeshGroupsRef, mesh: i16, marker: MarkerId);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `_fxsparkle_entrypoint_1`: sparkles of a kind at a position.
    fn spawn_sparkle(&mut self, position: &Vec3, kind: i32);
}

/// F17. The gold hoard's descriptor (`chidgoldhorde_entrypoint_0`): its id and its hooks. The rest of the descriptor is initialised
/// data of the build.
#[doc(alias = "chidgoldhorde_entrypoint_0")]
pub fn gold_hoard_entry<W: GoldHoardEnv>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: GOLD_HOARD,
        update: Some(gold_hoard_update::<W>),
        first_update: Some(gold_hoard_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F18. `func_8080000C_chidgoldhorde`: the first update: the mesh group is the actor's instance number, its vertices are counted, the
/// chance is the yaw over 360, and the actor is hidden.
#[doc(alias = "func_8080000C_chidgoldhorde")]
pub fn gold_hoard_first_update<W: GoldHoardEnv>(world: &mut W, actor: ActorIndex) {
    let block = world.gold_hoard_block(actor);
    let groups = world.map_mesh_groups();
    let mesh = world.actors().get(actor).behaviour.instance_number() as i16;
    world.gold_hoard_at(block).mesh = mesh;
    let count = world.mesh_group_vertex_count(groups, mesh);
    world.gold_hoard_at(block).vertex_count = count;
    let yaw = world.actors().get(actor).rotation.y;
    world.gold_hoard_at(block).chance = yaw * TURN;
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_visible(false);
}

/// F19. `chidgoldhorde_entrypoint_1`: the callback for each vertex of the walk: the counter of the actor of the marker goes up (a
/// halfword, wrapping), and at the target vertex a sparkle appears at the vertex, moved along its normal.
#[doc(alias = "chidgoldhorde_entrypoint_1")]
pub fn gold_hoard_vertex<W: GoldHoardEnv>(
    world: &mut W,
    marker: MarkerId,
    vertex: &ShortVec3,
    normal: [i8; 3],
) {
    let actor = world.actor_of_marker(marker);
    let block = world.gold_hoard_block(actor);
    let hoard = world.gold_hoard_at(block);
    let hit = hoard.counter == hoard.target;
    hoard.counter = hoard.counter.wrapping_add(1);
    if hit {
        let mut position = Vec3::ZERO;
        short_to_float(&mut position, vertex);
        let mut offset = Vec3::ZERO;
        offset.x = f32::from(normal[0]) * NORMAL_SCALE;
        offset.y = f32::from(normal[1]) * NORMAL_SCALE;
        offset.z = f32::from(normal[2]) * NORMAL_SCALE;
        add_assign(&mut position, &offset);
        world.spawn_sparkle(&position, SPARKLE_KIND);
    }
}

/// F20. `func_8080015C_chidgoldhorde`: the update of each frame: with the chance, a walk starts: the counter is reset, a random
/// vertex of the group is the target, and the world walks the vertices.
#[doc(alias = "func_8080015C_chidgoldhorde")]
pub fn gold_hoard_update<W: GoldHoardEnv>(world: &mut W, actor: ActorIndex) {
    let block = world.gold_hoard_block(actor);
    let hoard = *world.gold_hoard_at(block);
    if world.next_unit() < hoard.chance {
        let groups = world.map_mesh_groups();
        world.gold_hoard_at(block).counter = 0;
        let target = world.next_int_in(0, i32::from(hoard.vertex_count));
        world.gold_hoard_at(block).target = target as i16;
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("gold hoard: the actor has no marker");
        world.visit_vertices(groups, hoard.mesh, marker);
    }
}

#[cfg(test)]
mod tests;
