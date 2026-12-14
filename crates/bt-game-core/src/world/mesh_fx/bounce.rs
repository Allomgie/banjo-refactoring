//! `world::mesh_fx::bounce` (TU `id/bounce.c`; wave 4d, unit `l6/bounce`): the bouncy floor. Every vertex of the mesh is a spring
//! towards its rest height with a velocity of its own. While the main player stands on a bouncy floor, the vertices inside an inner
//! radius around it sag by its weight (scaled by the transformation and by the speed of the landing) and those between the inner
//! and the outer radius sag less; the first vertex inside the inner radius that moves up launches the player, once a frame.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_idbounce` | [`launch_factor`] |
//! | `idbounce_entrypoint_0`, `_1`, `_2` (the three kernels) | [`bounce_run`] with a [`BounceKernel`] |
//! | `func_80800874_idbounce` | [`BounceTable::find`] |
//! | `func_808008B4_idbounce` | [`on_bouncy_floor`] |
//! | `idbounce_entrypoint_3` | [`release_bounce`] |
//! | `idbounce_entrypoint_4` | [`init_bounce`] (with the private `actor_mode`) |
//! | `idbounce_entrypoint_5` | [`update_bounce`] |
//! | `idbounce_entrypoint_6`, `_7` | [`begin_bounce_frame`], [`end_bounce_frame`] (the root's two frame hooks run them) |
//!
//! The original's three kernels share all but two steps (the list the position is read from, and what the launch speed and the floor
//! clamp are): one function with the kernel as a parameter (G3). The world runs it over the runs of a mesh group
//! ([`MeshBounceEnv::run_bounce_kernel`], Q-4dL6-3: the original passes the kernel's address and the effect's data to
//! `_glid_entrypoint_0` or `_glid_entrypoint_1`).
//!
//! Original globals: `D_80135480` to `D_80135482` are the three flags of [`MeshBounce`] (a field of the root's
//! `MeshFx`), `D_80135483` is the root's `MeshFx::bounce_count`. The velocity block (a heap block of one float per vertex) is the
//! [`Vec`] of the effect, its end (+0x2C) is derived; the cursor (+0x28) is an index into it. The table of settings
//! `D_80800E50_idbounce` is ROM content (D-11): the world holds it ([`MeshBounceEnv::bounce_table`]).
//!
//! # Equivalence decisions
//!
//! - **The float to `s16` conversions** truncate towards zero through a 32-bit integer (a value outside the 32-bit range stops,
//!   with the velocity already stored, as the original's conversion does) and keep the low 16 bits.
//! - **The launch order** is the original's: the main player asked, its vertical velocity set, then the flag.
//! - **Invalid operations** stop the console (a panic that starts with `FLOAT_TRAP`, as `water::divide` does): the landing term's
//!   0/0 (a zero frame time), the launch speed's 0/0 (a zero inverse scale), and the init's `0 × ∞` (an actor of scale 0 has the
//!   inverse scale ∞).
//! - **Glitches.** G21: a vertex past the velocity block (more vertices than the init counted) reads and writes beside the block
//!   in the original; the port panics `bounce: a vertex past the velocity block`. G22: a negative vertex count at the init
//!   allocates a block of a negative size; the port panics `bounce: a negative vertex count`. G23: a table without its end row
//!   is read past its end; the port panics `bounce: the settings table has no end row`. G24: an actor's effect without an actor in
//!   the making reads through NULL; the port panics `bounce: actor effect without an actor`.

use super::MeshEffectHost;
use super::MeshFxState;
use super::vp::truncate_to_i16;
use super::water::divide;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::MeshGroupsRef;
use crate::actors::player::{PlayerSlot, TransformationId};
use crate::world::manager::MapId;
use crate::world::spatial::SurfaceFlags;
use bt_assets::model::N64Vertex;
use bt_core::math::float::float_trap;
use bt_core::math::vec3::{Vec3, copy, scale_assign, subtract_assign};

/// The fastest launch the floor gives (`2000.0f`).
const LAUNCH_LIMIT: f32 = 2000.0;
/// The factor of the sag by the weight (`-2700.0f`; the init divides the row's strength by it, the update multiplies by it).
const WEIGHT_FACTOR: f32 = -2700.0;

/// T1 \[fixed O1: each byte written 0 or 1 and tested\]. `D_80135480` to `D_80135482`: the main player's contact with a bouncy
/// floor this frame (a field of the root's `MeshFx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBounce {
    /// `D_80135480` (also read as `D_8013546C + 0x14`): the contact began this frame.
    pub landed: bool,
    /// `D_80135481`: the main player is stable on a bouncy floor.
    pub on_bouncy_floor: bool,
    /// `D_80135482`: a launch was sent this frame.
    pub launched: bool,
}

/// T2 \[fixed O2: written only with the literals 0 to 3; the update's `switch` has no default\]. How a bounce moves its vertices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum BounceMode {
    /// 0: a map's floor, in place.
    #[default]
    MapInPlace = 0,
    /// 1: an actor's, in place, kept above 0, the launch scaled.
    ActorInPlace = 1,
    /// 2: an actor's (0x34C), from the other list, kept above 0.
    FromOtherListClamped = 2,
    /// 3: the listed actors' and maps', from the other list.
    FromOtherList = 3,
}

/// T3 \[fixed R-1.10\]. A row of `D_80800E50_idbounce` (0x20 bytes of ROM content: the mesh id and seven floats; the rows end with
/// the mesh id -1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BounceSettings {
    /// +0: the mesh id the row is for (-1 in the end row).
    pub mesh_id: i32,
    /// +4: the sag the player's weight gives.
    pub strength: f32,
    /// +8: the radius of the full sag.
    pub inner_radius: f32,
    /// +0xC: the radius the sag ends at.
    pub outer_radius: f32,
    /// +0x10: the spring.
    pub spring: f32,
    /// +0x14: the damping.
    pub damping: f32,
    /// +0x18: the speed above which a landing is launched by the next factor.
    pub launch_threshold: f32,
    /// +0x1C: that factor.
    pub launch_scale: f32,
}

/// T4 \[fixed R-1.10, D-11\]. `D_80800E50_idbounce`: the rows of ROM content, the world fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceTable {
    /// The rows, ending with a row whose mesh id is -1.
    pub rows: Vec<BounceSettings>,
}

impl BounceTable {
    /// F1 \[fixed O14\]. `func_80800874_idbounce`: the row of a mesh id, else the end row.
    ///
    /// # Panics
    ///
    /// `bounce: the settings table has no end row` if no row has the mesh id -1 (G23: the original reads on past the table).
    #[doc(alias = "func_80800874_idbounce")]
    pub fn find(&self, mesh_id: i32) -> &BounceSettings {
        for row in &self.rows {
            if row.mesh_id == -1 || row.mesh_id == mesh_id {
                return row;
            }
        }
        panic!("bounce: the settings table has no end row");
    }
}

/// T5 \[fixed\]. The effect data of `id/bounce.c` (0x60 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceEffect {
    /// +0: how the vertices move.
    pub mode: BounceMode,
    /// +4: the main player's position relative to `origin`, scaled.
    pub player: Vec3,
    /// +0x1C: the frame's time.
    pub frame_time: f32,
    /// +0x20: the sag the player's weight gives.
    pub sag: f32,
    /// +0x24: one velocity per vertex (the heap block; +0x2C, its end, is derived).
    pub velocities: Vec<f32>,
    /// +0x28: the index of the next velocity a kernel uses.
    pub cursor: usize,
    /// +0x30: the row's strength, scaled for an actor.
    pub strength: f32,
    /// +0x34: the radius of the full sag, scaled.
    pub inner_radius: f32,
    /// +0x38: the radius the sag ends at, scaled.
    pub outer_radius: f32,
    /// +0x3C: one over the width of the falling-off band.
    pub falloff: f32,
    /// +0x40: the spring, scaled.
    pub spring: f32,
    /// +0x44: the damping, scaled.
    pub damping: f32,
    /// +0x48: the row's launch threshold, scaled.
    pub launch_threshold: f32,
    /// +0x4C: the row's launch factor, divided by the scale.
    pub launch_scale: f32,
    /// +0x50: one over the actor's scale; 0 for a map that is not one of the five (not scaled), 1 for the other four.
    pub inverse_scale: f32,
    /// +0x54: the actor's position, or zero.
    pub origin: Vec3,
}

/// T6 \[fixed R-hook\]. The three kernels `idbounce_entrypoint_5` hands to `_glid_entrypoint_0` and `_1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BounceKernel {
    /// `idbounce_entrypoint_0` (mode 0), once per run (`_glid_entrypoint_0`).
    MapInPlace,
    /// `idbounce_entrypoint_1` (mode 1), once per run (`_glid_entrypoint_0`).
    ActorInPlace,
    /// `idbounce_entrypoint_2` (modes 2 and 3), once per run, with the other list (`_glid_entrypoint_1`).
    FromOtherList,
}

/// What the bounce needs of the world: one method per callee the oracle stubs.
pub trait MeshBounceEnv: MeshFxState {
    /// The main player's transformation (`func_8008FD48`).
    fn main_player_transformation(&mut self) -> TransformationId;
    /// The main player (`func_800F54E4`).
    fn main_player(&mut self) -> PlayerSlot;
    /// A player's position (`func_800F5A00`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// A player's velocity (`func_800F5D70`).
    fn player_velocity(&mut self, player: PlayerSlot) -> Vec3;
    /// Sets a player's vertical velocity (`func_800F83E4`).
    fn set_player_vertical_velocity(&mut self, player: PlayerSlot, velocity: f32);
    /// Whether a player stands firm and does not move up (`func_800F6C5C`, `player_isStable`).
    fn player_is_stable(&mut self, player: PlayerSlot) -> bool;
    /// The surface flags of the floor a player stands on (`func_800F55FC`).
    fn player_floor_flags(&mut self, player: PlayerSlot) -> SurfaceFlags;
    /// The time step of the frame (`func_800D8FF8`).
    fn frame_time(&self) -> f32;
    /// The map being played (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;
    /// The marker of the actor whose effect is being made (`func_80106314`); `None` outside the making.
    fn mesh_fx_making_for(&mut self) -> Option<MarkerId>;
    /// The actor of a marker (`func_80106790`).
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// An actor's scale (state: +0x38).
    fn actor_scale(&self, actor: ActorIndex) -> f32;
    /// An actor's position (state: +0x04).
    fn actor_position(&self, actor: ActorIndex) -> Vec3;
    /// An actor's id (state: bits 20 to 9 of +0x6C).
    fn actor_id(&self, actor: ActorIndex) -> i32;
    /// The number of vertices of a mesh group (`_glidmake_entrypoint_3`).
    fn mesh_group_vertex_count(&mut self, groups: MeshGroupsRef, mesh: i16) -> i16;
    /// Runs a kernel over the runs of a mesh group (`_glid_entrypoint_0` for the two in-place kernels, `_glid_entrypoint_1` for the
    /// one with the other list): the world calls [`bounce_run`] for each run with the effect it was given.
    fn run_bounce_kernel(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
        kernel: BounceKernel,
        effect: &mut BounceEffect,
    );
    /// The table of settings (`D_80800E50_idbounce`, ROM content: state, not a call).
    fn bounce_table(&self) -> &BounceTable;
}

/// F2 \[fixed\]. `func_80800000_idbounce`: the factor of the launch and of the sag by the main player's transformation (the
/// clockwork Kazooie 0.1, Banjo 0.7, Kazooie 0.4, any other 1).
#[doc(alias = "func_80800000_idbounce")]
pub fn launch_factor<W: MeshBounceEnv>(world: &mut W) -> f32 {
    match world.main_player_transformation() {
        TransformationId::CLOCKWORK_KAZOOIE => 0.1,
        TransformationId::BANJO => 0.7,
        TransformationId::KAZOOIE => 0.4,
        _ => 1.0,
    }
}

/// A product as the console does it: a zero times an infinity is an invalid operation, where the console stops.
///
/// # Panics
///
/// For 0 × ∞ (a panic that starts with [`bt_core::math::float::FLOAT_TRAP`]).
fn times(a: f32, b: f32) -> f32 {
    if (a == 0.0 && b.is_infinite()) || (a.is_infinite() && b == 0.0) {
        float_trap(format_args!(
            "the product 0 x infinity is an invalid operation"
        ));
    }
    a * b
}

/// H1 \[fixed O7: the stores of the original between the two player calls\]. The launch: the main player asked, its vertical velocity
/// set, the flag of the frame set.
fn launch<W: MeshBounceEnv>(world: &mut W, speed: f32) {
    let player = world.main_player();
    world.set_player_vertical_velocity(player, speed);
    world.mesh_fx_mut().bounce.launched = true;
}

/// The speed a vertex's velocity launches the player with, by kernel: the map's in-place kernel launches with the velocity, the
/// actor's with the velocity over the scale, the other list's by the velocity's sign and size (a downward velocity and a slow
/// upward one launch with the velocity over the scale, or -1 for a slow upward one; a fast one with the row's factor). The launch
/// never exceeds 2000.
fn launch_speed(kernel: BounceKernel, effect: &BounceEffect, velocity: f32) -> f32 {
    let speed = match kernel {
        BounceKernel::MapInPlace => velocity,
        BounceKernel::ActorInPlace => divide(velocity, effect.inverse_scale),
        BounceKernel::FromOtherList => {
            if velocity < 0.0 {
                divide(velocity, effect.inverse_scale)
            } else if velocity < 10.0 * effect.inverse_scale {
                -1.0
            } else if effect.launch_threshold < velocity {
                velocity * effect.launch_scale
            } else {
                divide(velocity, effect.inverse_scale)
            }
        }
    };
    // The map's kernel tests the velocity itself against the limit; the other two the speed they computed: the same comparison.
    if LAUNCH_LIMIT < speed {
        LAUNCH_LIMIT
    } else {
        speed
    }
}

/// F3 \[fixed C3, G3\]. `idbounce_entrypoint_0`, `_1`, `_2`: one run of vertices sprung towards the rest positions (the player's
/// sag inside the radii), the velocities advanced (the cursor walks the velocity block across the runs of one update), the first
/// contact inside the inner radius launching the main player once a frame. `rest` is the run's original vertices; `src` is the list
/// the positions are read from (the destination itself for the two in-place kernels, `None` then); the kernels write the height.
///
/// # Panics
///
/// `bounce: a vertex past the velocity block` if the cursor leaves the velocity block (G21: the original reads and writes beside the
/// block).
#[doc(alias = "idbounce_entrypoint_0")]
#[doc(alias = "idbounce_entrypoint_1")]
#[doc(alias = "idbounce_entrypoint_2")]
pub fn bounce_run<W: MeshBounceEnv>(
    world: &mut W,
    kernel: BounceKernel,
    effect: &mut BounceEffect,
    rest: &[N64Vertex],
    src: Option<&[N64Vertex]>,
    dst: &mut [N64Vertex],
) {
    let other_list = kernel == BounceKernel::FromOtherList;
    let clamp_floor = effect.mode == BounceMode::FromOtherListClamped;
    for (index, rest_vertex) in rest.iter().enumerate() {
        let at = match src {
            Some(src) if other_list => src[index].position,
            _ => dst[index].position,
        };
        let on_floor = world.mesh_fx().bounce.on_bouncy_floor;
        let mut dist = effect.outer_radius;
        let mut acc = 0.0f32;
        if on_floor {
            let dx = f32::from(at[0]) - effect.player.x;
            let dz = f32::from(at[2]) - effect.player.z;
            dist = (dx * dx + dz * dz).sqrt();
            if dist < effect.inner_radius {
                acc -= effect.sag;
            } else if dist < effect.outer_radius {
                acc -= effect.sag * (1.0 - (dist - effect.inner_radius) * effect.falloff);
            }
        }
        let cursor = effect.cursor;
        let velocity = *effect
            .velocities
            .get(cursor)
            .expect("bounce: a vertex past the velocity block");
        let lift = i32::from(rest_vertex.position[1]) - i32::from(at[1]);
        acc += lift as f32 * effect.spring - velocity * effect.damping;
        let velocity = velocity + acc * effect.frame_time;
        effect.velocities[cursor] = velocity;
        // The in-place kernels add the step to the height, the other list's the height to the step: the same sum.
        dst[index].position[1] = truncate_to_i16(f32::from(at[1]) + velocity * effect.frame_time);
        if on_floor && !world.mesh_fx().bounce.launched && dist < effect.inner_radius {
            launch(world, launch_speed(kernel, effect, velocity));
        }
        let clamped = match kernel {
            BounceKernel::MapInPlace => false,
            BounceKernel::ActorInPlace => true,
            BounceKernel::FromOtherList => clamp_floor,
        };
        if clamped && dst[index].position[1] < 0 {
            dst[index].position[1] = 0;
        }
        effect.cursor += 1;
    }
}

/// F4 \[fixed O13\]. `func_808008B4_idbounce`: whether the main player is stable on a floor with the bouncy flag (the flag is read
/// only when the player is stable).
#[doc(alias = "func_808008B4_idbounce")]
pub fn on_bouncy_floor<W: MeshBounceEnv>(world: &mut W) -> bool {
    let player = world.main_player();
    if !world.player_is_stable(player) {
        return false;
    }
    world.player_floor_flags(player).0 & SurfaceFlags::BOUNCY.0 != 0
}

/// F5 \[fixed\]. `idbounce_entrypoint_3`: the velocities freed, the root's count of bounce effects taken down by one (wrapping).
#[doc(alias = "idbounce_entrypoint_3")]
pub fn release_bounce<W: MeshBounceEnv>(world: &mut W, bounce: &mut BounceEffect) {
    bounce.velocities = Vec::new();
    let state = world.mesh_fx_mut();
    state.bounce_count = state.bounce_count.wrapping_sub(1);
}

/// H2 \[preferred\]. The mode of an actor's bounce by the actor's id (the ids are literals of the C): 0x34C moves the vertices from
/// the other list and keeps them above 0, the listed ones from the other list, any other in place.
fn actor_mode(actor_id: i32) -> BounceMode {
    match actor_id {
        0x34C => BounceMode::FromOtherListClamped,
        0x47E | 0x4C4..=0x4C7 | 0x50B | 0x50C | 0x531 => BounceMode::FromOtherList,
        _ => BounceMode::ActorInPlace,
    }
}

/// F6 \[fixed C6, G2; reads the host\]. `idbounce_entrypoint_4`: the effect started from the row of the mesh id. The velocities
/// start at 0 (one per vertex of the mesh group), the row's values are taken (scaled for an actor's by one over its scale, which also
/// gives the mode), and one effect more is counted.
///
/// A map's bounce is in place with nothing scaled, except on the five maps whose floors are the bouncy ones (a mesh of the other
/// list, scale 1).
///
/// # Panics
///
/// `bounce: a negative vertex count` (G22), `bounce: actor effect without an actor` (G24).
#[doc(alias = "idbounce_entrypoint_4")]
pub fn init_bounce<W: MeshBounceEnv>(
    world: &mut W,
    bounce: &mut BounceEffect,
    mesh_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
    host: MeshEffectHost,
) {
    let row = *world.bounce_table().find(mesh_id);
    let count = world.mesh_group_vertex_count(groups, mesh);
    let count = usize::try_from(count).expect("bounce: a negative vertex count");
    bounce.velocities = vec![0.0; count];
    bounce.cursor = count;
    bounce.sag = 0.0;
    bounce.strength = -row.strength / WEIGHT_FACTOR;
    bounce.inner_radius = row.inner_radius;
    bounce.outer_radius = row.outer_radius;
    bounce.spring = row.spring;
    bounce.damping = row.damping;
    bounce.launch_threshold = row.launch_threshold;
    bounce.launch_scale = row.launch_scale;
    if host == MeshEffectHost::ACTOR {
        let marker = world
            .mesh_fx_making_for()
            .expect("bounce: actor effect without an actor");
        let actor = world.actor_of_marker(marker);
        bounce.inverse_scale = divide(1.0, world.actor_scale(actor));
        copy(&mut bounce.origin, &world.actor_position(actor));
        bounce.mode = actor_mode(world.actor_id(actor));
    } else {
        bounce.origin = Vec3::default();
        let map = world.current_map();
        if matches!(map.0, 0xE2 | 0xE4 | 0xE5 | 0xF8 | 0x138) {
            bounce.mode = BounceMode::FromOtherList;
            bounce.inverse_scale = 1.0;
        } else {
            bounce.inverse_scale = 0.0;
            bounce.mode = BounceMode::MapInPlace;
        }
    }
    if bounce.inverse_scale != 0.0 {
        // The order of the original's multiplications and stores (a stop in the middle, a zero row value times an infinite inverse
        // scale, leaves what was stored by then): the first three products, the strength's store, the spring's product, the
        // inner radius's store, the damping's product, the outer radius's store, the threshold's product, the spring's and the
        // damping's stores, the launch scale's quotient, the stores of the threshold and of the launch scale.
        let inverse = bounce.inverse_scale;
        let strength = times(bounce.strength, inverse);
        let inner_radius = times(bounce.inner_radius, inverse);
        let outer_radius = times(bounce.outer_radius, inverse);
        bounce.strength = strength;
        let spring = times(bounce.spring, inverse);
        bounce.inner_radius = inner_radius;
        let damping = times(bounce.damping, inverse);
        bounce.outer_radius = outer_radius;
        let launch_threshold = times(bounce.launch_threshold, inverse);
        bounce.spring = spring;
        bounce.damping = damping;
        let launch_scale = divide(bounce.launch_scale, inverse);
        bounce.launch_threshold = launch_threshold;
        bounce.launch_scale = launch_scale;
    }
    bounce.falloff = 1.0 / (row.outer_radius - row.inner_radius);
    let state = world.mesh_fx_mut();
    state.bounce_count = state.bounce_count.wrapping_add(1);
}

/// F7 \[fixed C7\]. `idbounce_entrypoint_5`: the frame of a bounce. The player's position (relative to the origin and scaled) and the
/// sag (the weight's, plus the landing's: the player's vertical velocity over the frame time) are refreshed, the cursor starts at the
/// first velocity, and the kernel of the mode runs over the mesh group.
#[doc(alias = "idbounce_entrypoint_5")]
pub fn update_bounce<W: MeshBounceEnv>(
    world: &mut W,
    bounce: &mut BounceEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    bounce.frame_time = world.frame_time();
    let player = world.main_player();
    bounce.player = world.player_position(player);
    subtract_assign(&mut bounce.player, &bounce.origin);
    if bounce.inverse_scale != 0.0 {
        scale_assign(&mut bounce.player, bounce.inverse_scale);
    }
    bounce.sag = -bounce.strength * launch_factor(world) * WEIGHT_FACTOR;
    if world.mesh_fx().bounce.landed {
        let player = world.main_player();
        let velocity = world.player_velocity(player);
        bounce.sag -= divide(
            bounce.strength * launch_factor(world) * velocity.y,
            bounce.frame_time,
        );
    }
    bounce.cursor = 0;
    let kernel = match bounce.mode {
        BounceMode::MapInPlace => BounceKernel::MapInPlace,
        BounceMode::ActorInPlace => BounceKernel::ActorInPlace,
        BounceMode::FromOtherListClamped | BounceMode::FromOtherList => BounceKernel::FromOtherList,
    };
    world.run_bounce_kernel(groups, mesh, kernel, bounce);
}

/// F8 \[fixed C8\]. `idbounce_entrypoint_6`: the frame's contact state, before the actors: no launch yet, the player has landed if it
/// is on a bouncy floor now and was not the frame before.
#[doc(alias = "idbounce_entrypoint_6")]
pub fn begin_bounce_frame<W: MeshBounceEnv>(world: &mut W) {
    let on_floor = on_bouncy_floor(world);
    let bounce = &mut world.mesh_fx_mut().bounce;
    bounce.launched = false;
    bounce.landed = !bounce.on_bouncy_floor && on_floor;
    bounce.on_bouncy_floor = on_floor;
}

/// F9 \[fixed C9\]. `idbounce_entrypoint_7`: on a bouncy floor without a launch this frame, the main player's vertical velocity is
/// set to -1 (after the actors: it holds the player down on the floor).
#[doc(alias = "idbounce_entrypoint_7")]
pub fn end_bounce_frame<W: MeshBounceEnv>(world: &mut W) {
    let bounce = world.mesh_fx().bounce;
    if bounce.on_bouncy_floor && !bounce.launched {
        let player = world.main_player();
        world.set_player_vertical_velocity(player, -1.0);
    }
}

#[cfg(test)]
mod tests;
