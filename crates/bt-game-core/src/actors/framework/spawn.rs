//! The constructor of an actor and every spawn (`core2/1EE1510.c`): wave 4a,
//! group 2 (`spawn_respawn.md`, §6.1: `construct_actor`, the spawns by actor
//! id, the lighting options and the deferred spawn and messages). The kind's
//! spawn hook type and the spawn argument are in [`kind`](super::kind).
//!
//! **Step K0-g2 ports** `func_80108CF4` ([`linked_end_node`]); step K1 ports
//! `func_80108C90` ([`spawn`]), `func_80108454` ([`spawn_at`]),
//! `func_80108474` ([`spawn_at_point`]), `func_801084B0`
//! ([`spawn_at_actor`]), `func_80108DC0` ([`spawn_on_path`]),
//! `func_80108658` ([`set_lighting_options`]), `func_80108944`
//! ([`copy_lighting_options`]) and `chbaddiesetup_entrypoint_8`
//! ([`spawn_at_words`]).
//!
//! **The rest (step spawn_a) ports** the other 14 functions of
//! `core2/1EE1510.c`: `func_80107C20` ([`actor_handlers`]), `func_80107C2C`
//! ([`construct_actor`], with [`construct_from_argument`], its form as a
//! kind's spawn hook), `func_80108528` (the alias of [`spawn_at_point`]),
//! `func_8010856C` ([`spawn_pitched`]), `func_801085CC`
//! ([`spawn_at_short`]), `func_80108618` ([`delete_if_flag`]),
//! `func_801088A8` ([`reset_lighting_options`]), `func_80108A30`
//! ([`defer_spawn`]), `func_80108A8C` ([`spawn_deferred`]), `func_80108B04`
//! and `func_80108BD4` ([`defer_message`], [`defer_alternate_message`]),
//! `func_80108B44` and `func_80108B8C` ([`deliver_message`],
//! [`deliver_alternate_message`]) and `func_80108C14`
//! ([`delete_flagged_kinds`]).
//!
//! - **\[E\]** `func_80107C20` hands out the table of collision handlers
//!   `D_80124580`; the port hands out the registry place of that table,
//!   [`HandlersRef::ACTOR`] (O14; step R-D declared the place, the plan's
//!   `HandlersTable` is not declared).
//! - **\[E\]** The constructor receives the kind's descriptor as a pointer
//!   in the original and the kind's registry place in the port; it asks
//!   the world for the descriptor once ([`ActorWorld::kind_info`]) and copies
//!   it. The 27 kind flags the constructor copies to the actor have no known
//!   meaning yet (Q-g2-8): the ones without a named view are rows of a
//!   private table of literals (`KIND_OPTIONS`), the others use their
//!   view's setter.
//! - **\[E\]** `func_80108528` is `func_80108474` and then a re-read of the
//!   caller's actor through its marker; an index does not move (\[A\]: the
//!   caller's marker names the caller's actor), so it is the same port
//!   function ([`spawn_at_point`] carries both aliases). `func_801084B0`
//!   ends the same way.
//! - **\[E\]** `func_80108C14` ends each despawn with `func_800819B4`
//!   (the overlay's unload, R-3.6): not ported.
//! - **\[D\]** The deferred spawn takes an actor id of 16 bits
//!   (`ActorId`; a wider word panics); the original passes an `int` on to
//!   the registry's lookup.
//!   The words of the deferred hooks are `u32`s: the hooks read as many as
//!   the plan says and panic with a message on fewer (the original reads
//!   the stack).
//!
//! - **\[E\]** The original returns a pointer to the node prop (NULL for
//!   none); the port returns its reference into the array of node props
//!   ([`NodePropRef`], O14) and reads the node through
//!   [`CubeProps::node`](super::props::CubeProps::node). Both searches of the
//!   chain are the world's `SpatialWorld::node_by_placement`
//!   (`_gccubesearch_entrypoint_17` without a cube output).
//! - **\[A\]** A chain of nodes ends: the nodes' `next` links do not run in
//!   a circle through nodes that pass the chain on. The original would loop
//!   for ever, and so does the port.

use super::animation::playback::{AnimationIndex, play_animation};
use super::array::{Actor, ActorCursor, ActorIndex};
use super::deferred::{float_word, marker_word, word_float, word_marker};
use super::floor::probe_floor_if;
use super::kind::{ActorId, ActorInfo, KindFlag, KindFlags, KindRef, SpawnArgument, actor_info};
use super::kit::fade::set_tint;
use super::kit::util::assign_territory_here;
use super::kit::zone::refresh_environment_zone;
use super::markers::{self, HandlersRef, Marker, MarkerId, set_draw_layer, set_prop_flag};
use super::messages::{Message, send_to_marker};
use super::props::{NodeProp, NodePropRef};
use super::resources::{ResourceWorld, release_resources, resources_changed};
use super::respawn::acquire_respawn;
use super::world::{ActorWorld, DeferredWorld, PathWorld, ProgressWorld, SceneWorld, SpatialWorld};
use crate::subsystems::progress::GameFlag;
use crate::world::scene::DrawLayer;
use bt_core::math::color::Rgb8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3, float_to_int, short_to_int};

/// Follows the chain of node props from the node of a placement number to the
/// node it ends in: the first node is followed whether or not it passes the
/// chain on; each later one only if it does; the chain also ends at a node
/// without a next link. The end is returned if it is not the first node, does
/// not pass the chain on, and exists (a link may name no node); otherwise
/// `None`.
///
/// # Panics
///
/// If a node the search finds is not in the array of node props.
#[doc(alias = "func_80108CF4")]
pub fn linked_end_node<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    placement: u32,
) -> Option<NodePropRef> {
    let mut node = world.node_by_placement(placement);
    let mut first = true;
    while let Some(reference) = node {
        let current = world.framework().props.node(reference);
        let next = current.links.next();
        if !(first || current.shape.passes_on()) || next == 0 {
            break;
        }
        node = world.node_by_placement(next);
        first = false;
    }
    let reference = node?;
    if first || world.framework().props.node(reference).shape.passes_on() {
        None
    } else {
        Some(reference)
    }
}

/// Spawns an actor by its actor id: asks the registry for the kind, then
/// the kind's spawn hook makes the actor at the position with the yaw and the
/// argument. `None` for an id without a kind, and the hook's answer
/// otherwise.
///
/// # Panics
///
/// If the kind has no spawn hook (the original calls through the NULL
/// pointer).
#[doc(alias = "func_80108C90")]
pub fn spawn<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
    argument: SpawnArgument,
) -> Option<ActorIndex> {
    let kind = world.kind_of(actor_id)?;
    let hook = world
        .kind_info(kind)
        .spawn
        .expect("a kind that is spawned has a spawn hook");
    hook(world, position, yaw, kind, argument)
}

/// Spawns an actor at a position of whole units, with a yaw and no argument
/// ([`spawn`]).
#[doc(alias = "func_80108454")]
pub fn spawn_at<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
) -> Option<ActorIndex> {
    spawn(world, actor_id, position, yaw, SpawnArgument::NONE)
}

/// Spawns an actor at a point (truncated to whole units), with a yaw and no
/// argument ([`spawn`]).
///
/// # Panics
///
/// If a component of the point does not fit an `i32` (the console stops
/// there, before the spawn).
#[doc(alias = "func_80108474")]
#[doc(alias = "func_80108528")]
pub fn spawn_at_point<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &Vec3,
    yaw: i32,
) -> Option<ActorIndex> {
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, position);
    spawn(world, actor_id, &whole, yaw, SpawnArgument::NONE)
}

/// Spawns an actor where another actor is, with its yaw (truncated): the
/// position's conversion, then the yaw's, then the spawn.
///
/// # Panics
///
/// If the position or the yaw does not fit an `i32` (the console stops
/// there, before the spawn).
#[doc(alias = "func_801084B0")]
pub fn spawn_at_actor<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    actor: ActorIndex,
) -> Option<ActorIndex> {
    let this = world.actors().get(actor);
    let (position, rotation) = (this.position, this.rotation.y);
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, &position);
    let yaw = truncate_to_i32(rotation);
    spawn(world, actor_id, &whole, yaw, SpawnArgument::NONE)
}

/// The hook of a deferred spawn by words: the actor id and the position in
/// whole units as the integers of the words, spawned with yaw 0
/// ([`spawn_at`]).
///
/// # Panics
///
/// If there are fewer than four words (the original reads the stack).
#[doc(alias = "chbaddiesetup_entrypoint_8")]
pub fn spawn_at_words<W: ActorWorld>(world: &mut W, words: &[u32]) {
    let [id, x, y, z, ..] = *words else {
        panic!(
            "a deferred spawn by words has four words, not {}",
            words.len()
        );
    };
    let position = IntVec3 {
        x: x as i32,
        y: y as i32,
        z: z as i32,
    };
    spawn_at(world, ActorId(id as u16), &position, 0);
}

/// Spawns an actor and puts it on the path through the placement of a node: the
/// path is the one from the position to the position of the node the
/// placement's chain ends at ([`linked_end_node`]), or the one through the
/// position without a node; with a path the actor gets a path follower, set to
/// the path and to the position's parameter along it, and its alternative
/// update. Returns what the spawn returned.
///
/// # Panics
///
/// As [`spawn`] and [`linked_end_node`].
#[doc(alias = "func_80108DC0")]
pub fn spawn_on_path<W: ActorWorld + PathWorld + SpatialWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
    placement: u32,
    argument: SpawnArgument,
) -> Option<ActorIndex> {
    let actor = spawn(world, actor_id, position, yaw, argument)?;
    let path = match linked_end_node(world, placement) {
        Some(node) => {
            let mut node_position = IntVec3::default();
            short_to_int(
                &mut node_position,
                &world.framework().props.node(node).position,
            );
            world.find_path_through(position, &node_position)
        }
        None => world.find_path_at(position),
    };
    if path.0 >= 0 {
        world.acquire_path_follower(actor);
        let point = Vec3 {
            x: position.x as f32,
            y: position.y as f32,
            z: position.z as f32,
        };
        let parameter = world.path_parameter(path, &point);
        world.set_follower_path(actor, path, parameter);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_alternative_update(true);
    }
    Some(actor)
}

/// Whether an actor has a single-buffered or double-buffered vertex
/// instance: the territory's bits 21 and 24.
fn has_instance_buffers(actor: &super::array::Actor) -> bool {
    actor.territory.has_single_buffer() || actor.territory.alternates()
}

/// Sets the actor's lighting from its kind's flags and its placement: clears
/// the tinted-instance bit, the lit-alternative bit, the lit-by-floor bit and
/// the light mode; each of the first word's two mode flags (0x10000000,
/// 0x20000000) adds 1 or 2 to the mode and gives the actor a single-buffered
/// instance if it has none; 0x2000 gives at least mode 1 and sets the
/// lit-by-floor bit; the second word's flags (each tested with both of its
/// bits) set the lit-alternative bit (0x80010000) and the tinted-instance bit
/// (0x80080000); a placement gives the mode and the lit-by-floor bit only when
/// none of the three first-word flags is set, and a single-buffered instance
/// if either is not 0. An actor with acquired resources and a mode not 0
/// releases its resources ([`release_resources`]).
#[doc(alias = "func_80108658")]
pub fn set_lighting_options<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    flags: KindFlags,
    placement: Option<&NodeProp>,
) {
    let this = world.actors_mut().get_mut(actor);
    this.components.set_instance_tinted(false);
    this.behaviour.set_lit_alternative(false);
    this.behaviour.0 &= !(1 << 6);
    this.presentation.set_light_mode(0);
    if flags.first & 0x1000_0000 != 0 {
        let mode = this.presentation.light_mode().wrapping_add(1);
        this.presentation.set_light_mode(mode);
        if !has_instance_buffers(this) {
            this.territory.set_single_buffered(true);
        }
    }
    if flags.first & 0x2000_0000 != 0 {
        let mode = this.presentation.light_mode().wrapping_add(2);
        this.presentation.set_light_mode(mode);
        if !has_instance_buffers(this) {
            this.territory.set_single_buffered(true);
        }
    }
    if flags.first & 0x2000 != 0 {
        if this.presentation.light_mode() == 0 {
            this.presentation.set_light_mode(1);
        }
        this.behaviour.0 |= 1 << 6;
    }
    if flags.second & 0x8001_0000 == 0x8001_0000 {
        this.behaviour.set_lit_alternative(true);
    }
    if flags.second & 0x8008_0000 == 0x8008_0000 {
        this.components.set_instance_tinted(true);
    }
    if let Some(node) = placement
        && flags.first & 0x3000_2000 == 0
    {
        this.presentation.set_light_mode(node.links.lighting_mode());
        let by_floor = u32::from(node.links.lit_by_floor());
        this.behaviour.0 = (this.behaviour.0 & !(1 << 6)) | by_floor << 6;
        if (this.presentation.light_mode() != 0 || this.behaviour.0 & 1 << 6 != 0)
            && !has_instance_buffers(this)
        {
            this.territory.set_single_buffered(true);
        }
    }
    let this = world.actors().get(actor);
    if this.presentation.light_mode() != 0 && this.territory.resources_acquired() {
        release_resources(world, actor);
    }
}

/// Gives an actor the lighting of another: the mode (as the first word's
/// flags: 1, 2 or 3 in the mode flags), the lit-by-floor bit (flag 0x2000),
/// the tinted-instance bit (flag 0x80080000 of the second word), and, if the
/// source is tinted (presentation bit 1), the destination is marked tinted and
/// gets the source's tint, before the lighting is set
/// ([`set_lighting_options`], with no placement).
#[doc(alias = "func_80108944")]
pub fn copy_lighting_options<W: ResourceWorld>(world: &mut W, to: ActorIndex, from: ActorIndex) {
    let source = world.actors().get(from);
    let mut first = match source.presentation.light_mode() {
        1 => 0x1000_0000,
        2 => 0x2000_0000,
        3 => 0x3000_0000,
        _ => 0,
    };
    if source.behaviour.0 & 1 << 6 != 0 {
        first |= 0x2000;
    }
    let tinted = source.presentation.is_tinted();
    let tint = source.tint_as();
    let second = if source.components.instance_is_tinted() {
        0x8008_0000
    } else {
        0
    };
    if tinted {
        world
            .actors_mut()
            .get_mut(to)
            .presentation
            .set_drawn_in_colour(true);
        set_tint(world, to, &tint);
    }
    set_lighting_options(world, to, KindFlags { first, second }, None);
}

/// The health value of a new actor's three counters (the constructor sets
/// each to it).
pub const FULL_HEALTH: u8 = 0x63;

/// The collision filter of a new actor.
const NEW_ACTOR_COLLISION_FILTER: u32 = 0x004A_0021;

/// Hands out the collision handlers every actor's marker has unless its
/// kind names its own (`D_80124580`, whose one hook is group 3's
/// `func_80108F08`): the registry place [`HandlersRef::ACTOR`]. The
/// constructor stores the function's address in such a marker.
#[doc(alias = "func_80107C20")]
pub fn actor_handlers() -> HandlersRef {
    HandlersRef::ACTOR
}

/// The word of an actor a kind flag sets a bit of.
#[derive(Clone, Copy)]
enum FlagWord {
    Lifecycle,
    Territory,
    Components,
}

/// The kind flags whose meaning is not known yet (Q-g2-8): the constructor
/// sets the bit of the actor's word when the kind has the flag. The flags
/// whose bit has a named view use the view's setter in `apply_kind_options`.
const KIND_OPTIONS: [(KindFlag, FlagWord, u32); 7] = [
    (KindFlag(0x8), FlagWord::Territory, 24),
    (KindFlag(0x20_0000), FlagWord::Lifecycle, 25),
    (KindFlag(0x0400_0000), FlagWord::Territory, 22),
    (KindFlag(0x8000_1000), FlagWord::Territory, 16),
    (KindFlag(0x8000_0001), FlagWord::Lifecycle, 24),
    (KindFlag(0x8020_0000), FlagWord::Components, 17),
    (KindFlag(0x8400_0000), FlagWord::Components, 14),
];

/// Sets the actor's fields from the position, the yaw and the kind's
/// descriptor: the kind, its state, the position, the yaw (also the target
/// yaw), the lifecycle bits 16 and 18, the scale 1, the actor id, the last
/// word of the local block (0.0), the draw mode 0, the shadow mode 1, the
/// radius, the shadow bit (behaviour bit 20) from the kind's shadow scale and
/// the components bit 16 from that bit.
fn init_actor_fields<W>(
    actor: &mut Actor,
    position: &IntVec3,
    yaw: i32,
    kind: KindRef,
    info: &ActorInfo<W>,
) {
    actor.kind = Some(kind);
    actor.territory.set_kind_state(info.initial_state as u32);
    actor.position = Vec3 {
        x: position.x as f32,
        y: position.y as f32,
        z: position.z as f32,
    };
    actor.rotation.y = yaw as f32;
    actor.target_yaw = yaw as f32;
    actor.lifecycle.set_visible(true);
    actor.lifecycle.0 |= 1 << 18;
    actor.scale = 1.0;
    actor.ids.set_actor_id(info.actor_id);
    // The zeroed block already holds the 0.0 of its last word: only a block
    // that has bytes needs the store (D-W5-1, an empty `KindBlock` is the
    // zeroed block).
    if !actor.local.is_empty() {
        actor.local_raw_mut()[Actor::LOCAL_SIZE - 4..].fill(0);
    }
    actor.behaviour.0 &= !0xF;
    actor.presentation.set_shadow_mode(1);
    actor.activity.set_radius(info.activity_radius);
    actor
        .behaviour
        .set_has_blob_shadow(info.shadow_scale != 0.0);
    let shadow = actor.behaviour.has_blob_shadow();
    actor.components.set_shadow_at_spawn(shadow);
}

/// Makes the actor's marker: the marker's kind from the descriptor and its
/// model (a model of asset type 7 gives a marker that is not a model; no
/// model gives one that is), the kind flag 0x400 (the marker stays out of the
/// cube grid), the has-actor bit, the kind's own collision handlers or the
/// actors' (`func_80107C20`'s), the actor's index, the model and the
/// animation asset.
fn create_actor_marker<W>(
    world: &mut W,
    actor: ActorIndex,
    position: &IntVec3,
    info: &ActorInfo<W>,
) -> MarkerId
where
    W: ResourceWorld + SpatialWorld,
{
    let is_model = info.model == ActorInfo::<W>::NO_MODEL || world.asset_type(info.model) != 7;
    let outside_cubes = info.flags.first & 0x400 != 0;
    let marker = markers::create(
        world,
        position,
        is_model,
        i32::from(info.marker_kind) as u32,
        outside_cubes,
    );
    world.actors_mut().get_mut(actor).marker = Some(marker);
    let this = world.markers_mut().get_mut(marker);
    this.set_has_actor(true);
    this.handlers = Some(info.handlers.unwrap_or_else(actor_handlers));
    this.set_actor_index(actor);
    this.set_model(i32::from(info.model));
    this.set_animation(i32::from(info.animation_asset));
    marker
}

/// Copies the kind's flags to the actor and its marker: each flag of the
/// kind sets one bit (the table `KIND_OPTIONS` and the named views below),
/// the two that are set when the kind lacks the flag (the snapshot's
/// exclusion and the distance fade) included; the second word's flag 2 makes
/// the marker not collidable.
fn apply_kind_options(actor: &mut Actor, marker: &mut Marker, flags: KindFlags) {
    let has = |flag: u32| flags.has(KindFlag(flag));
    if has(0x80_0000) {
        actor.territory.set_single_buffered(true);
    }
    if has(0x100) {
        actor.behaviour.0 = (actor.behaviour.0 & !0xF) | 1;
    }
    if !has(0x4) {
        actor.behaviour.set_in_snapshot(true);
    }
    if !has(0x10_0000) {
        actor.territory.set_fades_with_distance(true);
    }
    if has(0x0800_0000) {
        actor.territory.set_keeps_environment_zone(true);
    }
    if has(0x8000_0002) {
        marker.packed.set_collidable(false);
    }
    if has(0x8000_0004) {
        actor.lifecycle.set_blocks_routes(true);
    }
    if has(0x8000_0008) {
        actor.lifecycle.set_chases(true);
    }
    if has(0x8000_0400) {
        actor.territory.set_cutscene_only(true);
    }
    if has(0x8000_2000) {
        actor.behaviour.set_marker_fixed(true);
    }
    if has(0x8000_4000) {
        actor.activity.set_active_while_flagged(true);
    }
    if has(0x8000_0100) {
        actor.behaviour.set_shadow_keeps_size(true);
    }
    if has(0x8010_0000) {
        actor.behaviour.set_starts_animated(true);
    }
    if has(0x8000_0010) {
        actor.presentation.set_drawn_in_colour(true);
    }
    if has(0x8040_0000) {
        actor.components.set_mirrored(true);
    }
    if has(0x8080_0000) {
        actor.components.set_skips_frustum_test(true);
    }
    if has(0x8000_0040) {
        actor.territory.set_grey_tint(true);
    }
    if has(0x8004_0000) {
        actor.presentation.set_animation_table_by_message(true);
    }
    if has(0x8000_0080) {
        actor.territory.set_shadow_stays_put(true);
    }
    if has(0x8200_0000) {
        actor.components.set_shadow_at_spawn(false);
    }
    for (flag, word, bit) in KIND_OPTIONS {
        if flags.has(flag) {
            match word {
                FlagWord::Lifecycle => actor.lifecycle.0 |= 1 << bit,
                FlagWord::Territory => actor.territory.0 |= 1 << bit,
                FlagWord::Components => actor.components.0 |= 1 << bit,
            }
        }
    }
}

/// What the kind's flags ask of the floor probe of a new actor: whether it
/// updates the tint (the kind flag 0x40000000) and whether it snaps the actor
/// to the floor (the kind flag 0x10).
fn floor_probe_options(flags: KindFlags) -> (bool, bool) {
    (flags.has(KindFlag(0x4000_0000)), flags.has(KindFlag(0x10)))
}

/// Gives the actor its target class: class 0; the kind flag 0x800 gives
/// class 1 and sets the solid bit of the marker's prop; then the first of the
/// flags 0x20000, 0x400000 and 0x80008000 that the kind has gives class 2, 3
/// or 4.
fn assign_target_class<W>(world: &mut W, actor: ActorIndex, flags: KindFlags)
where
    W: ActorWorld,
{
    let has = |flag: u32| flags.has(KindFlag(flag));
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
    if has(0x800) {
        set_draw_layer(world.framework_mut(), actor, DrawLayer(1));
        set_prop_flag(world, actor);
    }
    if has(0x2_0000) {
        set_draw_layer(world.framework_mut(), actor, DrawLayer(2));
    } else if has(0x40_0000) {
        set_draw_layer(world.framework_mut(), actor, DrawLayer(3));
    } else if has(0x8000_8000) {
        set_draw_layer(world.framework_mut(), actor, DrawLayer(4));
    }
}

/// Allocates the new actor's extra data blocks from the descriptor's two
/// sizes. A kind that has typed a block ([`ActorInfo::data_blocks`]) makes its
/// state (R-zero; the size only says that the original allocates the block);
/// any other block is raw bytes of the size, rounded up to four.
fn make_data_blocks<W>(actor: &mut Actor, info: &ActorInfo<W>) {
    for (slot, size) in info.local_data_sizes.into_iter().enumerate() {
        match info.data_blocks[slot] {
            Some(make) if size != 0 => actor.local_data[slot] = make(),
            _ => {
                actor.resize_local_data(slot, u32::from(size));
            }
        }
    }
}

/// Makes an actor of a kind at a position, with a yaw and, if the actor
/// comes from a placement node, that node: the actor is appended to the
/// array and filled from the kind's descriptor; it gets its local data
/// blocks, its marker, the kind's flags (territory, lifecycle, behaviour,
/// activity, presentation and components bits), its target class, the node's
/// placement number and sound bit, its lighting ([`set_lighting_options`]),
/// the collision filter, full health, a white tint, its animation of the
/// kind's state, a respawn record ([`acquire_respawn`]), the floor probe the
/// kind's flags ask for and, with environment zones in the map, its zone.
/// Returns the new actor.
///
/// # Panics
///
/// As [`markers::create`] (a full marker pool, a position the cube grid
/// stops at), and for the callees' panics: the animation of the kind's
/// state, the floor probe and the lighting.
#[doc(alias = "func_80107C2C")]
pub fn construct_actor<W>(
    world: &mut W,
    position: &IntVec3,
    yaw: i32,
    kind: KindRef,
    placement: Option<&NodeProp>,
) -> ActorIndex
where
    W: ResourceWorld + SpatialWorld + SceneWorld,
{
    let info = *world.kind_info(kind);
    let flags = info.flags;
    let actor = world.actors_mut().push();
    init_actor_fields(
        world.actors_mut().get_mut(actor),
        position,
        yaw,
        kind,
        &info,
    );
    make_data_blocks(world.actors_mut().get_mut(actor), &info);
    create_actor_marker(world, actor, position, &info);
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.0 |= 1 << 16;
    this.behaviour.0 |= 1 << 19;
    if flags.has(KindFlag(0x1)) {
        assign_territory_here(world, actor);
    }
    let framework = world.framework_mut();
    let marker = framework
        .actors
        .get(actor)
        .marker
        .expect("the new actor has its marker");
    apply_kind_options(
        framework.actors.get_mut(actor),
        framework.markers.get_mut(marker),
        flags,
    );
    assign_target_class(world, actor, flags);
    let this = world.actors_mut().get_mut(actor);
    this.activity.set_active(!flags.has(KindFlag(0x8000_0800)));
    this.lifecycle
        .set_visible(!flags.has(KindFlag(0x8000_0200)));
    if let Some(node) = placement {
        this.ids.set_placement(node.links.placement());
        this.territory
            .set_sounds_are_positional(node.links.sounds_3d());
    }
    set_lighting_options(world, actor, flags, placement);
    let this = world.actors_mut().get_mut(actor);
    this.collision_filter = NEW_ACTOR_COLLISION_FILTER;
    this.health = [FULL_HEALTH; 3];
    this.tint = Rgb8 {
        r: 255,
        g: 255,
        b: 255,
    };
    this.alpha = 255;
    this.behaviour
        .set_accepts_messages(info.on_message.is_some());
    this.behaviour.set_animates(true);
    let state = this.territory.kind_state();
    play_animation(world, actor, AnimationIndex(state));
    resources_changed(actor);
    world.actors_mut().get_mut(actor).set_collision_scale(1.0);
    acquire_respawn(world, actor);
    let (update_tint, snap_to_floor) = floor_probe_options(flags);
    probe_floor_if(world, actor, update_tint, snap_to_floor);
    if world.map_has_zones() {
        refresh_environment_zone(world, actor);
    }
    actor
}

/// [`construct_actor`] in the form of a kind's spawn hook ([`SpawnHook`]):
/// the argument names the placement node, if any (a spawn argument is the
/// node's index plus one); the node is copied out of the array of node props.
///
/// # Panics
///
/// As [`construct_actor`], and if the argument names no node of the array.
///
/// [`SpawnHook`]: super::kind::SpawnHook
#[doc(alias = "func_80107C2C")]
pub fn construct_from_argument<W>(
    world: &mut W,
    position: &IntVec3,
    yaw: i32,
    kind: KindRef,
    argument: SpawnArgument,
) -> Option<ActorIndex>
where
    W: ResourceWorld + SpatialWorld + SceneWorld,
{
    let placement = argument
        .placement()
        .map(|node| world.framework().props.node(node));
    Some(construct_actor(
        world,
        position,
        yaw,
        kind,
        placement.as_ref(),
    ))
}

/// Spawns an actor at a position of 16-bit components, with a yaw and no
/// argument ([`spawn`]).
#[doc(alias = "func_801085CC")]
pub fn spawn_at_short<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &ShortVec3,
    yaw: i32,
) -> Option<ActorIndex> {
    let mut whole = IntVec3::default();
    short_to_int(&mut whole, position);
    spawn(world, actor_id, &whole, yaw, SpawnArgument::NONE)
}

/// Spawns an actor at a point (truncated to whole units) on the path through
/// the position ([`spawn_on_path`], with no placement and no argument) and
/// gives it the pitch; the yaw is truncated too.
///
/// # Panics
///
/// If a component of the position or the yaw does not fit an `i32` (the
/// console stops there, before the spawn: the position first), and if the spawn
/// makes no actor (the original stores the pitch through the NULL result).
#[doc(alias = "func_8010856C")]
pub fn spawn_pitched<W: ActorWorld + PathWorld + SpatialWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &Vec3,
    pitch: f32,
    yaw: f32,
) -> ActorIndex {
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, position);
    let yaw = truncate_to_i32(yaw);
    let actor = spawn_on_path(world, actor_id, &whole, yaw, 0, SpawnArgument::NONE)
        .expect("a pitched spawn makes an actor");
    world.actors_mut().get_mut(actor).rotation.x = pitch;
    actor
}

/// Deletes an actor ([`Framework::mark_for_deletion`](super::world::Framework::mark_for_deletion))
/// if a game flag is set; returns whether it did. No code of the game calls it.
#[doc(alias = "func_80108618")]
pub fn delete_if_flag<W: ActorWorld + ProgressWorld>(
    world: &mut W,
    actor: ActorIndex,
    flag: GameFlag,
) -> bool {
    if world.progress_flag(flag) {
        world.framework_mut().mark_for_deletion(actor);
        true
    } else {
        false
    }
}

/// Clears the actor's lighting (the tinted-instance bit, the lit-alternative
/// bit, the lit-by-floor bit and the light mode) and, if the map's light state
/// is not 0, sets it from the flags and the placement
/// ([`set_lighting_options`]).
#[doc(alias = "func_801088A8")]
pub fn reset_lighting_options<W: ResourceWorld + SceneWorld>(
    world: &mut W,
    actor: ActorIndex,
    flags: KindFlags,
    placement: Option<&NodeProp>,
) {
    let this = world.actors_mut().get_mut(actor);
    this.components.set_instance_tinted(false);
    this.behaviour.set_lit_alternative(false);
    this.behaviour.set_lit_by_floor(false);
    this.presentation.set_light_mode(0);
    if world.map_light_state() != 0 {
        set_lighting_options(world, actor, flags, placement);
    }
}

/// Defers the spawn of an actor at a point with a yaw and a placement value
/// to after the actor loop: queues [`spawn_deferred`] with six words (the id,
/// the three coordinates and the yaw as bit patterns of floats, and the value).
/// A full queue drops the call.
#[doc(alias = "func_80108A30")]
pub fn defer_spawn<W: DeferredWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &Vec3,
    yaw: f32,
    placement_value: u32,
) {
    let words = [
        u32::from(actor_id.0),
        float_word(position.x),
        float_word(position.y),
        float_word(position.z),
        float_word(yaw),
        placement_value,
    ];
    world.deferred_mut().push(spawn_deferred::<W>, &words);
}

/// The hook of a deferred spawn: the words are the actor id, the position and
/// the yaw as floats and the placement value. Spawns the actor at the point
/// ([`spawn_at_point`]) with the yaw truncated and, if it was made, gives it
/// the yaw as it is and the placement value's low nine bits.
///
/// # Panics
///
/// For fewer than six words (the original reads the stack); for an actor id
/// of more than 16 bits (the port's `ActorId`; the original passes the `int` on
/// to the registry); as [`spawn_at_point`]; if the yaw does not fit an `i32`
/// (the console stops there, before the spawn).
#[doc(alias = "func_80108A8C")]
pub fn spawn_deferred<W: ActorWorld>(world: &mut W, words: &[u32]) {
    let [id, x, y, z, yaw, value, ..] = *words else {
        panic!("a deferred spawn has six words, not {}", words.len());
    };
    let position = Vec3 {
        x: word_float(x),
        y: word_float(y),
        z: word_float(z),
    };
    let yaw = word_float(yaw);
    let whole_yaw = truncate_to_i32(yaw);
    let actor_id = ActorId(u16::try_from(id).expect("a deferred spawn's actor id fits 16 bits"));
    if let Some(actor) = spawn_at_point(world, actor_id, &position, whole_yaw) {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y = yaw;
        this.behaviour.set_placement_value(value);
    }
}

/// Defers a message to an actor to after the actor loop: queues
/// [`deliver_message`] with three words (the actor's marker, the argument and
/// the marker's number).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80108B04")]
pub fn defer_message<W: DeferredWorld>(world: &mut W, actor: ActorIndex, argument: u32) {
    let words = deferred_message_words(world, actor, argument);
    world.deferred_mut().push(deliver_message::<W>, &words);
}

/// As [`defer_message`] for the other message ([`deliver_alternate_message`]).
#[doc(alias = "func_80108BD4")]
pub fn defer_alternate_message<W: DeferredWorld>(world: &mut W, actor: ActorIndex, argument: u32) {
    let words = deferred_message_words(world, actor, argument);
    world
        .deferred_mut()
        .push(deliver_alternate_message::<W>, &words);
}

/// The three words of a deferred message.
fn deferred_message_words<W: ActorWorld>(world: &W, actor: ActorIndex, argument: u32) -> [u32; 3] {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("an actor that is sent a deferred message has a marker");
    let number = world.markers().get(marker).stamp.number();
    [marker_word(marker), argument, u32::from(number)]
}

/// The hook of a deferred message: the words are the marker, the argument and
/// the marker's number (`send_if_same_marker` with the message 0x3D).
///
/// # Panics
///
/// As `send_if_same_marker`.
#[doc(alias = "func_80108B44")]
pub fn deliver_message<W: ActorWorld>(world: &mut W, words: &[u32]) {
    send_if_same_marker(world, words, Message::AFTER_LOOP);
}

/// As [`deliver_message`] with the message 0x59.
#[doc(alias = "func_80108B8C")]
pub fn deliver_alternate_message<W: ActorWorld>(world: &mut W, words: &[u32]) {
    send_if_same_marker(world, words, Message::AFTER_LOOP_ALTERNATE);
}

/// Sends the message to the marker's actor with the argument, if the marker
/// still has the number the words name and belongs to an actor of the array
/// ([`Actors::holds_marker`](super::array::Actors::holds_marker)).
///
/// # Panics
///
/// For fewer than three words (the original reads the stack), if the first
/// word names no marker (the original reads through NULL), and as
/// [`send_to_marker`].
fn send_if_same_marker<W: ActorWorld>(world: &mut W, words: &[u32], message: Message) {
    let [marker, argument, number, ..] = *words else {
        panic!("a deferred message has three words, not {}", words.len());
    };
    let marker = word_marker(marker).expect("a deferred message names a marker");
    if u32::from(world.markers().get(marker).stamp.number()) == number
        && world.actors().holds_marker(world.markers(), Some(marker))
    {
        send_to_marker(world, marker, message, argument as i32);
    }
}

/// Marks for deletion every actor whose kind has a removal flag that is set
/// (the actors are visited from the last to the first). The original
/// then asks the overlay of the kind to unload (`func_800819B4`, R-3.6): not
/// ported.
#[doc(alias = "func_80108C14")]
pub fn delete_flagged_kinds<W: ActorWorld + ProgressWorld>(world: &mut W) {
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        if let Some(flag) = actor_info(world, actor).removal_flag
            && world.progress_flag(flag)
        {
            world.framework_mut().mark_for_deletion(actor);
        }
        next = world.actors().previous(&mut cursor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::local::KindBlock;

    #[derive(Clone, Debug, Default, PartialEq)]
    struct Typed(u32);
    impl crate::actors::framework::local::KindState for Typed {}

    fn typed_block() -> KindBlock {
        let mut block = KindBlock::default();
        block.set(Typed(7));
        block
    }

    #[test]
    fn the_constructor_makes_raw_blocks_from_the_sizes() {
        let info = ActorInfo::<()> {
            local_data_sizes: [5, 0],
            ..ActorInfo::default()
        };
        let mut actor = Actor::default();
        make_data_blocks(&mut actor, &info);
        assert_eq!(actor.local_data(0).map(<[u8]>::len), Some(8));
        assert!(actor.local_data[1].is_empty());
        assert!(actor.local_data[2].is_empty());
    }

    #[test]
    fn a_typed_block_is_made_by_its_kind_where_the_size_asks_for_one() {
        let info = ActorInfo::<()> {
            local_data_sizes: [0x48, 0],
            data_blocks: [Some(typed_block), Some(typed_block)],
            ..ActorInfo::default()
        };
        let mut actor = Actor::default();
        make_data_blocks(&mut actor, &info);
        assert_eq!(actor.local_data[0].expect::<Typed>(), &Typed(7));
        assert!(
            actor.local_data[1].is_empty(),
            "a size of 0 allocates nothing"
        );
    }

    fn other_typed_block() -> KindBlock {
        let mut block = KindBlock::default();
        block.set(Typed(9));
        block
    }

    #[test]
    fn each_data_slot_is_made_by_its_own_maker() {
        let info = ActorInfo::<()> {
            local_data_sizes: [0x10, 0x20],
            data_blocks: [Some(typed_block), Some(other_typed_block)],
            ..ActorInfo::default()
        };
        let mut actor = Actor::default();
        make_data_blocks(&mut actor, &info);
        assert_eq!(actor.local_data[0].expect::<Typed>(), &Typed(7));
        assert_eq!(actor.local_data[1].expect::<Typed>(), &Typed(9));
    }

    use crate::actors::framework::props::{NodeLinks, NodeProp, PropRange};
    use crate::actors::framework::world::{CubeRef, Framework};
    use crate::world::spatial::{SurfaceFlags, TriangleHit};
    use bt_core::collections::RunPool;
    use bt_core::math::vec3::{IntVec3, Vec3};

    /// A world whose node props are the elements 1.. of the array and whose
    /// placement number `n` names the node `n` (0 names none).
    struct NodeWorld {
        framework: Framework,
        existing: Vec<u32>,
        asked: Vec<u32>,
    }

    impl NodeWorld {
        /// `nodes[i]` is the node of number `i + 1`: whether it passes the
        /// chain on, and its next number.
        fn new(nodes: &[(bool, u32)]) -> NodeWorld {
            let mut pool = RunPool::new(0x14, nodes.len() as i32);
            for (i, &(passes_on, next)) in nodes.iter().enumerate() {
                let mut node = NodeProp::default();
                node.shape.set_passes_on(passes_on);
                node.links = NodeLinks(next << 10);
                let at = pool.element_offset(i as i32 + 1) as usize;
                pool.elements[at..at + 0x14].copy_from_slice(&node.to_bytes());
            }
            let mut framework = Framework::default();
            framework.props.nodes = Some(pool);
            NodeWorld {
                framework,
                existing: (1..=nodes.len() as u32).collect(),
                asked: Vec::new(),
            }
        }
    }

    impl ActorWorld for NodeWorld {
        /// The registry has no kind for any id.
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            None
        }
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    impl PathWorld for NodeWorld {
        k0d_path_world_stubs!("the K0-D additions");
        unreached_path_world!("the unit tests of spawn");
        fn init_path_followers(&mut self) {
            unreachable!()
        }
        fn free_path_followers(&mut self) {
            unreachable!()
        }
        fn path_focus(&mut self, _: ActorIndex) -> u32 {
            unreachable!()
        }
        fn release_path_focus(&mut self, _: u32) {
            unreachable!()
        }
        fn release_path_follower(&mut self, _: ActorIndex) {
            unreachable!()
        }
    }

    impl crate::actors::framework::world::GridWorld for NodeWorld {
        k0d_prop_range_change_unreached!("the K0-D additions");
        k0d_grid_world_stubs!("the K0-D additions");

        unreached_spatial_extras_grid!("the spawn test world");

        fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef> {
            self.asked.push(placement);
            self.existing
                .contains(&placement)
                .then_some(NodePropRef(placement as u16))
        }

        fn cube_id(&mut self, _: CubeRef) -> i32 {
            unreachable!()
        }

        fn cube_by_id(&mut self, _: i32) -> CubeRef {
            unreachable!()
        }

        fn cube_at(&mut self, _: &IntVec3) -> CubeRef {
            unreachable!()
        }

        fn cube_id_at(&mut self, _: &IntVec3) -> i32 {
            unreachable!()
        }

        fn outside_cube(&mut self) -> CubeRef {
            unreachable!()
        }

        fn cubes_around(&mut self, _: &Vec3) -> Vec<CubeRef> {
            unreachable!()
        }

        fn cubes_around_and_outside(&mut self, _: &Vec3) -> Vec<CubeRef> {
            unreachable!()
        }

        fn node_range(&self, _: CubeRef) -> PropRange {
            unreachable!()
        }

        fn node_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            unreachable!()
        }

        fn prop_range(&self, _: CubeRef) -> PropRange {
            unreachable!()
        }

        fn prop_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            unreachable!()
        }

        fn plain_node_count_mut(&mut self, _: CubeRef) -> &mut u8 {
            unreachable!()
        }

        fn node_and_cube_by_placement(&mut self, _: u32) -> Option<(NodePropRef, CubeRef)> {
            unreachable!()
        }
    }

    impl crate::actors::framework::world::GeometryWorld for NodeWorld {
        k0d_geometry_world_stubs!("the K0-D additions");

        unreached_spatial_extras_geo!("the spawn test world");

        fn map_segment_hit(
            &mut self,
            _: &Vec3,
            _: &mut Vec3,
            _: &mut Vec3,
            _: SurfaceFlags,
        ) -> Option<TriangleHit> {
            unreachable!()
        }

        fn last_hit_vertices(&mut self) -> [Vec3; 3] {
            unreachable!()
        }

        fn last_hit_colours(&mut self) -> [[u8; 4]; 3] {
            unreachable!()
        }
    }

    impl crate::actors::framework::world::ZoneWorld for NodeWorld {
        k0d_zone_world_stubs!("the K0-D additions");

        unreached_spatial_extras_zone!("the spawn test world");

        fn territory_volume_at(&mut self, _: &Vec3, _: i32, _: i32) -> i32 {
            unreachable!()
        }

        fn territory_group_at(&mut self, _: &Vec3) -> i32 {
            unreachable!()
        }
    }

    #[test]
    #[should_panic(expected = "a pitched spawn makes an actor")]
    fn a_pitched_spawn_that_makes_no_actor_is_a_panic() {
        // The registry has no kind: the original stores the pitch through the
        // NULL the spawn returns.
        let mut world = NodeWorld::new(&[(false, 0)]);
        let at = Vec3::default();
        spawn_pitched(&mut world, ActorId(0xB5), &at, 1.0, 0.0);
    }

    #[test]
    fn a_placement_without_a_node_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 0)]);
        assert_eq!(linked_end_node(&mut world, 7), None);
        assert_eq!(world.asked, [7]);
    }

    #[test]
    fn the_first_node_alone_is_no_end() {
        // The only node does not pass the chain on and links nowhere.
        let mut world = NodeWorld::new(&[(false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        // It passes the chain on and links nowhere.
        let mut world = NodeWorld::new(&[(true, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1]);
    }

    #[test]
    fn the_first_node_is_followed_whether_or_not_it_passes_the_chain_on() {
        for passes_on in [false, true] {
            // Node 1 links to 2, which ends the chain.
            let mut world = NodeWorld::new(&[(passes_on, 2), (false, 0)]);
            assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
            assert_eq!(world.asked, [1, 2]);
        }
    }

    #[test]
    fn a_later_node_is_followed_only_if_it_passes_the_chain_on() {
        // 1 -> 2 -> 3, and 2 passes on: the end is 3.
        let mut world = NodeWorld::new(&[(false, 2), (true, 3), (false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(3)));
        assert_eq!(world.asked, [1, 2, 3]);
        // 2 does not pass the chain on: the end is 2, and 3 is not asked.
        let mut world = NodeWorld::new(&[(false, 2), (false, 3), (false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    fn a_chain_that_ends_in_a_node_that_passes_on_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 2), (true, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    fn a_link_to_a_missing_node_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 9)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 9]);
        let mut world = NodeWorld::new(&[(false, 2), (true, 9)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 2, 9]);
    }

    #[test]
    fn the_link_is_the_eleven_bits_20_to_10_of_the_links_word() {
        let mut world = NodeWorld::new(&[(false, 2), (false, 0)]);
        // Bits around the link: the placement number above and the options
        // below do not make a link.
        let mut node = world.framework.props.node(NodePropRef(2));
        node.links = NodeLinks(0xFFE0_03FF);
        let at = world
            .framework
            .props
            .nodes
            .as_ref()
            .unwrap()
            .element_offset(2) as usize;
        world.framework.props.nodes.as_mut().unwrap().elements[at..at + 0x14]
            .copy_from_slice(&node.to_bytes());
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn a_node_found_without_an_array_is_a_read_through_null() {
        let mut world = NodeWorld::new(&[(false, 0)]);
        world.framework.props.nodes = None;
        let _ = linked_end_node(&mut world, 1);
    }

    mod rest {
        use super::*;
        use crate::actors::framework::deferred::DeferredCalls;
        use crate::actors::framework::kind::{ActorInfo, KindRef};
        use crate::actors::framework::world::{ActorWorld, DeferredWorld, Framework};

        /// A world with a queue and a table of progress flags.
        #[derive(Default)]
        struct QueueWorld {
            framework: Framework,
            queue: DeferredCalls<QueueWorld>,
            flags_set: Vec<u16>,
            removal: Vec<Option<GameFlag>>,
            asked: Vec<u16>,
        }

        impl ActorWorld for QueueWorld {
            unreached_actor_world!("the unit tests of the spawn rest");
            fn framework(&self) -> &Framework {
                &self.framework
            }
            fn framework_mut(&mut self) -> &mut Framework {
                &mut self.framework
            }
            fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self> {
                // The kind's index picks the removal flag; the descriptor is
                // leaked, which a unit test may.
                let info = ActorInfo {
                    removal_flag: self.removal[usize::from(kind.0)],
                    ..ActorInfo::default()
                };
                Box::leak(Box::new(info))
            }
        }

        impl DeferredWorld for QueueWorld {
            fn deferred(&self) -> &DeferredCalls<Self> {
                &self.queue
            }
            fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
                &mut self.queue
            }
        }

        impl ProgressWorld for QueueWorld {
            k0d_progress_world_stubs!("the K0-D additions");
            fn progress_flag(&mut self, flag: GameFlag) -> bool {
                self.asked.push(flag.0);
                self.flags_set.contains(&flag.0)
            }
            fn set_progress_flag(&mut self, _: GameFlag) {
                unreachable!()
            }
            fn clear_progress_flag(&mut self, _: GameFlag) {
                unreachable!()
            }
        }

        fn world_with_queue() -> QueueWorld {
            let mut world = QueueWorld::default();
            world.framework.actors.init();
            world.queue.calls = Some(Box::new(
                [crate::actors::framework::deferred::DeferredCall::default();
                    crate::actors::framework::deferred::DEFERRED_CAPACITY],
            ));
            world
        }

        #[test]
        fn the_actors_handlers_are_the_registry_place_of_their_table() {
            assert_eq!(actor_handlers(), HandlersRef::ACTOR);
        }

        #[test]
        fn a_deferred_spawn_queues_six_words_and_a_full_queue_drops_it() {
            let mut world = world_with_queue();
            let at = Vec3 {
                x: 1.5,
                y: -2.0,
                z: 3.25,
            };
            defer_spawn(&mut world, ActorId(0x1B5), &at, 90.0, 0x1FF);
            let queue = &world.queue;
            assert_eq!(queue.count, 1);
            let call = queue.calls.as_ref().unwrap()[0];
            assert_eq!(call.count, 6);
            assert_eq!(
                call.words,
                [
                    0x1B5,
                    1.5f32.to_bits(),
                    (-2.0f32).to_bits(),
                    3.25f32.to_bits(),
                    90.0f32.to_bits(),
                    0x1FF
                ]
            );
            assert!(call.hook.is_some());
            world.queue.count = 22;
            defer_spawn(&mut world, ActorId(1), &at, 0.0, 0);
            assert_eq!(world.queue.count, 22);
        }

        #[test]
        fn a_deferred_message_queues_the_marker_the_argument_and_the_number() {
            let mut world = world_with_queue();
            let actor = world.framework.actors.push();
            let marker = world.framework.markers.alloc().unwrap();
            world
                .framework
                .markers
                .get_mut(marker)
                .stamp
                .set_number(0x6C4);
            world.framework.actors.get_mut(actor).marker = Some(marker);
            defer_message(&mut world, actor, 77);
            defer_alternate_message(&mut world, actor, 78);
            let calls = world.queue.calls.as_ref().unwrap();
            assert_eq!(world.queue.count, 2);
            assert_eq!(calls[0].count, 3);
            assert_eq!(calls[0].words[..3], [1, 77, 0x6C4]);
            assert_eq!(calls[1].words[..3], [1, 78, 0x6C4]);
            // The two hooks are the two deliveries.
            let first: DeferredHook<QueueWorld> = deliver_message::<QueueWorld>;
            let second: DeferredHook<QueueWorld> = deliver_alternate_message::<QueueWorld>;
            assert!(calls[0].hook.unwrap() as usize == first as usize);
            assert!(calls[1].hook.unwrap() as usize == second as usize);
        }

        use crate::actors::framework::deferred::DeferredHook;

        #[test]
        #[should_panic(expected = "an actor that is sent a deferred message has a marker")]
        fn a_deferred_message_for_an_actor_without_a_marker_is_a_panic() {
            let mut world = world_with_queue();
            let actor = world.framework.actors.push();
            defer_message(&mut world, actor, 1);
        }

        #[test]
        #[should_panic(expected = "a deferred message has three words, not 2")]
        fn a_delivery_with_two_words_is_a_panic() {
            let mut world = QueueWorld::default();
            deliver_message(&mut world, &[1, 2]);
        }

        #[test]
        #[should_panic(expected = "a deferred message names a marker")]
        fn a_delivery_to_no_marker_is_a_panic() {
            let mut world = QueueWorld::default();
            deliver_alternate_message(&mut world, &[0, 2, 3]);
        }

        #[test]
        fn a_delivery_to_a_marker_with_another_number_does_nothing() {
            // The number differs: the test stops before the actor array is
            // asked, which does not exist here.
            let mut world = QueueWorld::default();
            let marker = world.framework.markers.alloc().unwrap();
            world.framework.markers.get_mut(marker).stamp.set_number(5);
            deliver_message(&mut world, &[1, 9, 6]);
        }

        #[test]
        #[should_panic(expected = "a deferred spawn's actor id fits 16 bits")]
        fn a_deferred_spawn_with_a_wide_actor_id_is_a_panic() {
            let mut world = QueueWorld::default();
            spawn_deferred(&mut world, &[0x1_0000, 0, 0, 0, 0, 0]);
        }

        #[test]
        #[should_panic(expected = "a deferred spawn has six words, not 5")]
        fn a_deferred_spawn_with_five_words_is_a_panic() {
            let mut world = QueueWorld::default();
            spawn_deferred(&mut world, &[1, 2, 3, 4, 5]);
        }

        #[test]
        fn delete_if_flag_marks_the_actor_only_with_the_flag_set() {
            let mut world = QueueWorld::default();
            world.framework.actors.init();
            let actor = world.framework.actors.push();
            world.flags_set = vec![7];
            assert!(!delete_if_flag(&mut world, actor, GameFlag(8)));
            assert_eq!(world.framework.pending_deletes, 0);
            assert!(!world.framework.actors.get(actor).lifecycle.pending_delete());
            assert!(delete_if_flag(&mut world, actor, GameFlag(7)));
            assert_eq!(world.framework.pending_deletes, 1);
            assert!(world.framework.actors.get(actor).lifecycle.pending_delete());
        }

        #[test]
        fn the_flagged_kinds_are_deleted_from_the_last_actor_to_the_first() {
            let mut world = QueueWorld::default();
            world.framework.actors.init();
            // Three actors of kinds 0, 1 and 2 with removal flags 5, none and 6.
            world.removal = vec![Some(GameFlag(5)), None, Some(GameFlag(6))];
            for kind in 0..3 {
                let actor = world.framework.actors.push();
                world.framework.actors.get_mut(actor).kind = Some(KindRef(kind));
            }
            world.flags_set = vec![5, 6];
            delete_flagged_kinds(&mut world);
            assert_eq!(world.asked, [6, 5], "a kind without a flag asks nothing");
            let marked: Vec<bool> = (0..3)
                .map(|i| {
                    world
                        .framework
                        .actors
                        .get(ActorIndex(i))
                        .lifecycle
                        .pending_delete()
                })
                .collect();
            assert_eq!(marked, [true, false, true]);
            assert_eq!(world.framework.pending_deletes, 2);
        }

        /// The actor and marker a kind's flags leave: a kind with one flag
        /// sets its bit and no other.
        fn options_of(first: u32, second: u32) -> (Actor, Marker) {
            let mut actor = Actor::default();
            let mut marker = Marker::default();
            marker.packed.set_collidable(true);
            // The two flags that act when absent are present, so that only
            // the flag under test acts.
            let flags = KindFlags {
                first: first | 0x4 | 0x10_0000,
                second,
            };
            apply_kind_options(&mut actor, &mut marker, flags);
            (actor, marker)
        }

        #[test]
        fn every_kind_flag_sets_its_bit_and_no_other() {
            // (first word, second word, the word and the bit that results).
            #[derive(Clone, Copy, PartialEq, Debug)]
            enum Word {
                Lifecycle,
                Territory,
                Behaviour,
                Presentation,
                Activity,
                Components,
            }
            let rows: [(u32, u32, Word, u32); 25] = [
                (0x80_0000, 0, Word::Territory, 21),
                (0x8, 0, Word::Territory, 24),
                (0x20_0000, 0, Word::Lifecycle, 25),
                (0x0400_0000, 0, Word::Territory, 22),
                (0x0800_0000, 0, Word::Territory, 18),
                (0, 0x4, Word::Lifecycle, 31),
                (0, 0x8, Word::Lifecycle, 30),
                (0, 0x400, Word::Territory, 17),
                (0, 0x1000, Word::Territory, 16),
                (0, 0x2000, Word::Behaviour, 5),
                (0, 0x4000, Word::Activity, 13),
                (0, 0x100, Word::Behaviour, 26),
                (0, 0x10_0000, Word::Behaviour, 23),
                (0, 0x1, Word::Lifecycle, 24),
                (0, 0x10, Word::Presentation, 1),
                (0, 0x40_0000, Word::Components, 31),
                (0, 0x80_0000, Word::Components, 30),
                (0, 0x40, Word::Territory, 2),
                (0, 0x4_0000, Word::Presentation, 19),
                (0, 0x20_0000, Word::Components, 17),
                (0, 0x0400_0000, Word::Components, 14),
                (0, 0x80, Word::Territory, 19),
                (0, 0x4_0000 | 0x80, Word::Presentation, 19),
                (0, 0x4_0000 | 0x80, Word::Territory, 19),
                (0x100, 0, Word::Behaviour, 0),
            ];
            // The absent-flag bits that the base sets: behaviour 17 (flag 4
            // absent) and territory 20 (flag 0x100000 absent) stay clear
            // because the base gives the flags.
            for (first, second, word, bit) in rows {
                let (actor, _) = options_of(first, second);
                let words = [
                    (Word::Lifecycle, actor.lifecycle.0),
                    (Word::Territory, actor.territory.0),
                    (Word::Behaviour, actor.behaviour.0),
                    (Word::Presentation, actor.presentation.0),
                    (Word::Activity, actor.activity.0),
                    (Word::Components, actor.components.0),
                ];
                let (_, found) = words.iter().find(|(w, _)| *w == word).unwrap();
                assert!(
                    found & 1 << bit != 0,
                    "flags {first:#x} {second:#x}: {word:?} bit {bit} not set"
                );
            }
            // A single flag leaves every other word and bit alone.
            let (actor, _) = options_of(0x8, 0);
            assert_eq!(actor.territory.0, 1 << 24);
            assert_eq!(
                (actor.lifecycle.0, actor.behaviour.0, actor.presentation.0),
                (0, 0, 0)
            );
            let (actor, _) = options_of(0, 0x4000);
            assert_eq!(actor.activity.0, 1 << 13);
            assert_eq!(actor.components.0, 0);
        }

        #[test]
        fn the_flags_that_act_when_absent_and_the_marker_flag() {
            let mut actor = Actor::default();
            let mut marker = Marker::default();
            marker.packed.set_collidable(true);
            apply_kind_options(&mut actor, &mut marker, KindFlags::default());
            assert!(actor.behaviour.in_snapshot());
            assert!(actor.territory.fades_with_distance());
            assert_eq!(actor.behaviour.0, 1 << 17);
            assert_eq!(actor.territory.0, 1 << 20);
            assert!(marker.packed.collidable());
            apply_kind_options(
                &mut actor,
                &mut marker,
                KindFlags {
                    first: 0,
                    second: 0x2,
                },
            );
            assert!(!marker.packed.collidable());
            // The shadow flag clears the components bit.
            actor.components.set_shadow_at_spawn(true);
            apply_kind_options(
                &mut actor,
                &mut marker,
                KindFlags {
                    first: 0,
                    second: 0x0200_0000,
                },
            );
            assert!(!actor.components.shadow_at_spawn());
            // The draw mode flag stores 1 in the low nibble and keeps the rest.
            actor.behaviour.0 = 0xFFFF_FFF7;
            apply_kind_options(
                &mut actor,
                &mut marker,
                KindFlags {
                    first: 0x100 | 0x4 | 0x10_0000,
                    second: 0,
                },
            );
            assert_eq!(actor.behaviour.0 & 0xF, 1);
            assert_eq!(actor.behaviour.0 >> 4, 0x0FFF_FFFF);
        }

        #[test]
        fn the_floor_probe_of_a_new_actor_follows_two_kind_flags() {
            let flags = |first: u32, second: u32| KindFlags { first, second };
            assert_eq!(floor_probe_options(flags(0, 0)), (false, false));
            assert_eq!(floor_probe_options(flags(0x4000_0000, 0)), (true, false));
            assert_eq!(floor_probe_options(flags(0x10, 0)), (false, true));
            assert_eq!(floor_probe_options(flags(0x4000_0010, 0)), (true, true));
            // Both flags are in the first word; the second word names none.
            assert_eq!(floor_probe_options(flags(0, 0x4000_0010)), (false, false));
        }

        #[test]
        fn a_new_actor_is_filled_from_the_descriptor() {
            let info = ActorInfo::<QueueWorld> {
                initial_state: 0x47,
                actor_id: ActorId(0x1FFF),
                activity_radius: 0x1234,
                shadow_scale: 0.5,
                ..ActorInfo::default()
            };
            let mut actor = Actor {
                local: KindBlock::raw(&[0xFF; Actor::LOCAL_SIZE]),
                ..Actor::default()
            };
            actor.behaviour.0 = 0xF;
            let at = IntVec3 {
                x: -7,
                y: 16_777_217,
                z: 3,
            };
            init_actor_fields(&mut actor, &at, -91, KindRef(9), &info);
            assert_eq!(actor.kind, Some(KindRef(9)));
            // The state is stored into six bits, the actor id into twelve.
            assert_eq!(actor.territory.kind_state(), 0x7);
            assert_eq!(actor.ids.actor_id(), ActorId(0xFFF));
            assert_eq!(
                (actor.position.x, actor.position.y, actor.position.z),
                (-7.0, 16_777_216.0, 3.0)
            );
            assert_eq!((actor.rotation.y, actor.target_yaw), (-91.0, -91.0));
            assert!(actor.lifecycle.visible());
            assert_eq!(actor.lifecycle.0, 1 << 16 | 1 << 18);
            assert_eq!(actor.scale, 1.0);
            assert_eq!(actor.local_raw()[..0x1C], [0xFF; 0x1C]);
            assert_eq!(actor.local_raw()[0x1C..], [0; 4]);
            assert_eq!(actor.presentation.shadow_mode(), 1);
            assert_eq!(actor.activity.radius(), 0x1234);
            assert!(actor.behaviour.has_blob_shadow());
            assert_eq!(actor.behaviour.draw_mode(), 0);
            assert!(actor.components.shadow_at_spawn());
            // No shadow scale: both bits are clear.
            let info = ActorInfo::<QueueWorld>::default();
            init_actor_fields(&mut actor, &at, 0, KindRef(0), &info);
            assert!(!actor.behaviour.has_blob_shadow());
            assert!(!actor.components.shadow_at_spawn());
        }
    }
}
