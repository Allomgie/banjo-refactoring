//! `subsystems::physics::water_current` (TU `overlays/ch/banjocurrent.c`, overlay `chbanjocurrent`; plan
//! `4d/l9/water_current.md`, F1 to F9): the two water-current actor kinds. Both move the main player when the
//! player can feel a current, is in a medium and the water triangle under it carries a current id that matches
//! the actor's yaw. The **flow** kind moves the player along the triangle's line of constant U texture
//! coordinate (the vector from the vertex with the lowest U to the point of the opposite edge that has the same U;
//! the plan's summary calls it the direction in which U grows), steepened by the slope; the **wave** kind pushes the
//! player radially from the map's origin with a travelling sine wave.
//!
//! | Original | Item |
//! |---|---|
//! | `func_80800000_chbanjocurrent` | [`feels_current`] (F1) |
//! | `chbanjocurrent_entrypoint_0`, `D_808007D0_chbanjocurrent` | [`flow_entry`], [`flow_info`] (F2) |
//! | `func_80800034_chbanjocurrent` | `[u16; 3]::rotate_left(1)` at the two places of [`read_flow_triangle`] (F3) |
//! | `func_80800050_chbanjocurrent` | [`read_flow_triangle`] (F4) |
//! | `func_808001D0_chbanjocurrent` | [`flow_update`] with [`flow_direction`] (F5) |
//! | `chbanjocurrent_entrypoint_1`, `D_80800818_chbanjocurrent` | [`wave_entry`], [`wave_info`] (F6) |
//! | `func_80800514_chbanjocurrent` | [`radial_push`] (F7) |
//! | `func_808005F4_chbanjocurrent` | [`wave_update`] (F8) |
//!
//! * **\[D\]** The descriptors' other data (the model, the generic hooks `func_80102EC0`, `func_8010A730`,
//!   `func_80107C2C` and the flag words) is initialised data of the build; [`flow_info`] and [`wave_info`] set the
//!   actor id and the update, as the other kinds of the core do. The descriptors' getters return the descriptor
//!   itself ([`ActorInfo`]).
//! * **\[D\]** `func_80800000_chbanjocurrent` has no `return`: its result is its callee's, as [`feels_current`]'s.
//! * **The kinds' list** [`current_kinds`] gives the two kinds with their ids for the core's registry
//!   (Q-4dL9-22).
//! * **The current id** is [`CollisionTriangle::current_id`] (bits 30..27 of the triangle's flags).
//! * **The strength** is the actor's instance number (behaviour bits 15..7) as an unsigned float; the flow kind
//!   multiplies it after the time, the wave kind multiplies the time by it before the factor 4.
//! * **Glitches.** G18: the flow kind with a yaw of 0 (it matches any id) computes the move and never applies
//!   it. G19: a map without a model on both layers: the original reads through null; the port panics
//!   `water current: the map has no model`. G20: a vertex index past the model's vertex list: the original reads
//!   past the list; the port panics `water current: a vertex past the map model's list`.
//!
//! The model's vertices are the world's ([`CurrentEnv::model_vertices`], which asks `func_800B2840` once for the
//! three), the rest of the callees are the player's and the map's services, one method each.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::actors::player::{MediumClass, PlayerSlot};
use crate::world::scene::MapLayer;
use crate::world::spatial::CollisionTriangle;
use bt_assets::model::N64Vertex;
use bt_core::math::trig::{arccos_degrees, normalize_radians, sin_cos_radians};
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign_scaled, clear, cross, length, normalize, scale_assign,
    short_to_float, subtract, subtract_assign,
};

/// The flow kind's actor id (the first word of `D_808007D0_chbanjocurrent`, low half).
pub const FLOW_CURRENT: ActorId = ActorId(0x1D1);
/// The wave kind's actor id (the first word of `D_80800818_chbanjocurrent`, low half).
pub const WAVE_CURRENT: ActorId = ActorId(0x1D6);

/// The depth at which the flow kind's push has faded to nothing.
pub const FLOW_DEPTH: f32 = 1000.0;
/// The depth at which the wave kind's push has faded to nothing.
pub const WAVE_DEPTH: f32 = 2000.0;
/// The flow kind's fade per unit of depth (a literal of the code).
const FLOW_FADE: f32 = 0.001;
/// The wave kind's fade per unit of depth (a literal of the code).
const WAVE_FADE: f32 = 0.0005;
/// The wave's factor from a distance to an angle in radians (π / 200).
pub const WAVE_STEP: f32 = 0.015707964;
/// The wave's amplitude and the scale of its horizontal push (literals of the code).
const WAVE_AMPLITUDE: f32 = 20.0;
/// How many times the wave's horizontal push is applied to the position (a literal of the code).
const WAVE_PUSH: f32 = 8.0;
/// The wave kind's phase speed per unit of strength (a literal of the code).
const PHASE_SPEED: f32 = 4.0;
/// The slope's weight in the flow kind's steepening (a literal of the code).
const SLOPE_WEIGHT: f32 = 0.05;

/// The service traits of the actors' own: what the two kinds ask of the rest of the game, one method per
/// original callee that the oracle replaces by a stub (R-reach).
pub trait CurrentEnv: ActorWorld {
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F4C24`: whether the player may be moved by a current.
    fn can_use_current(&mut self, player: PlayerSlot) -> bool;

    /// `func_8008FF94`: the medium the main player is in.
    fn main_player_medium_class(&mut self) -> MediumClass;

    /// `func_800F5E7C`: the height of the water surface where the player found water, else its own height.
    fn surface_height_of(&mut self, player: PlayerSlot) -> f32;

    /// `func_800F5F7C`: the player's height.
    fn player_height(&mut self, player: PlayerSlot) -> f32;

    /// `func_800F5E50`: the water triangle under the player.
    fn water_triangle_of(&mut self, player: PlayerSlot) -> CollisionTriangle;

    /// `func_800BEB28`: the model of a map layer.
    fn map_layer_model(&mut self, layer: MapLayer) -> Option<AssetRef>;

    /// `func_800B2840` and the vertices at the three indices of the model's vertex list; `None` when an index
    /// lies past the list (G20: the original reads beside it).
    fn model_vertices(&mut self, model: AssetRef, indices: [u16; 3]) -> Option<[N64Vertex; 3]>;

    /// `func_80090794`: the main player's next position.
    fn main_player_next_position(&mut self) -> Vec3;

    /// `func_800907C0`: moves the main player to a position.
    fn main_player_move_to(&mut self, position: &Vec3);

    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
}

/// T33. What the flow kind reads of a triangle: the three vertices and their U and V, and the order by U
/// (an index into the other two arrays, the smallest U first).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlowTriangle {
    /// The vertices' positions.
    pub positions: [Vec3; 3],
    /// The vertices' texture coordinates, U then V.
    pub uvs: [[f32; 2]; 3],
    /// The vertices by U, the second and third in the order the original's two left rotations leave them.
    pub order: [usize; 3],
}

/// The two kinds, with their actor ids, for the core's registry (Q-4dL9-22).
pub fn current_kinds<W: CurrentEnv>() -> [(ActorId, ActorInfo<W>); 2] {
    [
        (FLOW_CURRENT, flow_entry::<W>()),
        (WAVE_CURRENT, wave_entry::<W>()),
    ]
}

/// F1. Whether the main player may be moved by a current (the callee's result, \[D\]).
#[doc(alias = "func_80800000_chbanjocurrent")]
pub fn feels_current<W: CurrentEnv>(world: &mut W) -> bool {
    let player = world.main_player();
    world.can_use_current(player)
}

/// F2. The flow kind's descriptor: its actor id and its update.
#[doc(alias = "D_808007D0_chbanjocurrent")]
pub fn flow_info<W: CurrentEnv>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FLOW_CURRENT,
        update: Some(flow_update::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The getter of the flow kind's descriptor.
#[doc(alias = "chbanjocurrent_entrypoint_0")]
pub fn flow_entry<W: CurrentEnv>() -> ActorInfo<W> {
    flow_info()
}

/// F6. The wave kind's descriptor: its actor id and its update.
#[doc(alias = "D_80800818_chbanjocurrent")]
pub fn wave_info<W: CurrentEnv>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: WAVE_CURRENT,
        update: Some(wave_update::<W>),
        ..ActorInfo::default()
    }
}

/// F6. The getter of the wave kind's descriptor.
#[doc(alias = "chbanjocurrent_entrypoint_1")]
pub fn wave_entry<W: CurrentEnv>() -> ActorInfo<W> {
    wave_info()
}

/// F4. Reads a triangle's three vertices from the map's model (the translucent layer's, else the opaque
/// layer's) and orders them by U. The original sorts with a rotation of three words (`func_80800034_chbanjocurrent`)
/// done at most twice.
///
/// # Panics
///
/// `water current: the map has no model` if neither layer has a model (G19); `water current: a vertex past
/// the map model's list` if an index lies past the model's vertex list (G20).
#[doc(alias = "func_80800050_chbanjocurrent")]
#[doc(alias = "func_80800034_chbanjocurrent")]
pub fn read_flow_triangle<W: CurrentEnv>(world: &mut W, vertices: [u16; 3]) -> FlowTriangle {
    let model = match world.map_layer_model(MapLayer::Translucent) {
        Some(model) => model,
        None => world
            .map_layer_model(MapLayer::Opaque)
            .expect("water current: the map has no model"),
    };
    let read = world
        .model_vertices(model, vertices)
        .expect("water current: a vertex past the map model's list");
    let mut triangle = FlowTriangle::default();
    for (index, vertex) in read.iter().enumerate() {
        short_to_float(
            &mut triangle.positions[index],
            &ShortVec3 {
                x: vertex.position[0],
                y: vertex.position[1],
                z: vertex.position[2],
            },
        );
        triangle.uvs[index] = [f32::from(vertex.texture[0]), f32::from(vertex.texture[1])];
        triangle.order[index] = index;
    }
    for _ in 0..2 {
        if triangle.uvs[triangle.order[2]][0] <= triangle.uvs[triangle.order[1]][0] {
            triangle.order.rotate_left(1);
        }
    }
    triangle
}

/// F5's helper. The direction of the flow: the vector from the triangle's first vertex by U to the point of the
/// edge (second to third vertex by U) that has the first vertex's U, normalised (the zero vector for a triangle
/// with no change of U between its second and third vertex), scaled by one plus the slope's angle in degrees
/// times a twentieth. The two ends have the same U: the vector runs along the line of constant U.
pub fn flow_direction(triangle: &FlowTriangle) -> Vec3 {
    let [first, second, third] = triangle.order;
    let mut direction = Vec3::default();
    let mut edge = Vec3::default();
    subtract(
        &mut edge,
        &triangle.positions[third],
        &triangle.positions[second],
    );
    let du = triangle.uvs[third][0] - triangle.uvs[second][0];
    if du != 0.0 {
        let t = (triangle.uvs[first][0] - triangle.uvs[second][0]) / du;
        let base = triangle.positions[second];
        let point = Vec3 {
            x: base.x + edge.x * t,
            y: base.y + edge.y * t,
            z: base.z + edge.z * t,
        };
        subtract(&mut direction, &point, &triangle.positions[first]);
        normalize(&mut direction);
    } else {
        clear(&mut direction);
    }
    let mut normal = Vec3::default();
    slope_normal(&triangle.positions, &mut normal);
    scale_assign(
        &mut direction,
        arccos_degrees(normal.y) * SLOPE_WEIGHT + 1.0,
    );
    direction
}

/// The triangle's unit normal, from the two edges at its first vertex (in the stored order, not the U order).
fn slope_normal(positions: &[Vec3; 3], normal: &mut Vec3) {
    let mut first = positions[1];
    let mut second = positions[2];
    subtract_assign(&mut first, &positions[0]);
    subtract_assign(&mut second, &positions[0]);
    cross(normal, &first, &second);
    normalize(normal);
}

/// F9. The test of the medium and the depth both updates make: `None` when the update has nothing to do (the
/// player is on the ground, or under water at or below `depth_limit`), else the fade of the push: 1 outside
/// water, `1 - depth * fade_per_unit` under water (the depth clamped at 0).
fn depth_fade<W: CurrentEnv>(
    world: &mut W,
    player: PlayerSlot,
    depth_limit: f32,
    fade_per_unit: f32,
) -> Option<f32> {
    let medium = world.main_player_medium_class();
    if medium == MediumClass::GROUND {
        return None;
    }
    if medium != MediumClass::UNDERWATER {
        return Some(1.0);
    }
    let mut depth = world.surface_height_of(player) - world.player_height(player);
    if depth >= depth_limit {
        return None;
    }
    if depth < 0.0 {
        depth = 0.0;
    }
    Some(1.0 - depth * fade_per_unit)
}

/// F5. The flow kind's update: moves the main player along the flow of the water triangle under it.
#[doc(alias = "func_808001D0_chbanjocurrent")]
pub fn flow_update<W: CurrentEnv>(world: &mut W, actor: ActorIndex) {
    if !feels_current(world) {
        return;
    }
    let player = world.main_player();
    let Some(fade) = depth_fade(world, player, FLOW_DEPTH, FLOW_FADE) else {
        return;
    };
    let triangle = world.water_triangle_of(player);
    let id = triangle.current_id();
    if id == 0 {
        return;
    }
    let this = world.actors().get(actor);
    let (yaw, strength) = (this.rotation.y, this.behaviour.instance_number());
    if yaw != 0.0 && yaw != id as f32 {
        return;
    }
    let flow = read_flow_triangle(world, triangle.vertices);
    let direction = flow_direction(&flow);
    let mut position = world.main_player_next_position();
    let step = world.frame_delta() * strength as f32 * fade;
    add_assign_scaled(&mut position, &direction, step);
    // G18: with a yaw of 0 the move is computed and never applied.
    if yaw != 0.0 {
        world.main_player_move_to(&position);
    }
}

/// F7. The wave's height and the horizontal push at an offset from the map's origin, for a phase: the
/// sine of the distance behind the phase, and the push along the offset with the cosine's strength.
#[doc(alias = "func_80800514_chbanjocurrent")]
pub fn radial_push(offset: &Vec3, phase: f32) -> (f32, [f32; 2]) {
    let distance = length(offset);
    let wave = sin_cos_radians(normalize_radians((distance - phase) * WAVE_STEP));
    let height = wave.sin * WAVE_AMPLITUDE;
    let speed = wave.cos * WAVE_AMPLITUDE * WAVE_STEP;
    if distance != 0.0 {
        let scale = speed / distance;
        (height, [offset.x * scale, offset.z * scale])
    } else {
        (height, [offset.x * speed, offset.z * speed])
    }
}

/// F8. The wave kind's update: advances the phase (whenever the player can feel a current), then pushes the
/// main player radially.
#[doc(alias = "func_808005F4_chbanjocurrent")]
pub fn wave_update<W: CurrentEnv>(world: &mut W, actor: ActorIndex) {
    if !feels_current(world) {
        return;
    }
    let player = world.main_player();
    let strength = world.actors().get(actor).behaviour.instance_number();
    let advance = world.frame_delta() * strength as f32 * PHASE_SPEED;
    world.actors_mut().get_mut(actor).timer += advance;
    let Some(fade) = depth_fade(world, player, WAVE_DEPTH, WAVE_FADE) else {
        return;
    };
    let id = world.water_triangle_of(player).current_id();
    let this = world.actors().get(actor);
    let (yaw, phase) = (this.rotation.y, this.timer);
    if id == 0 || yaw != id as f32 {
        return;
    }
    let mut position = world.main_player_next_position();
    let (_, push) = radial_push(&position, phase);
    position.x += push[0] * WAVE_PUSH * fade;
    position.z += push[1] * WAVE_PUSH * fade;
    world.main_player_move_to(&position);
}

#[cfg(test)]
mod tests;
