//! The saved state of a map's actors (`overlays/su/baddie/store.c`, N27): wave
//! 4a, group 2 (`autospawn_snapshot.md`, §5.2). **Step R-D declared**
//! [`PathFollowerState`]; **the rest step ports** the policy, the saving of
//! one record and the restoring (`func_80800260_subaddiestore`,
//! `func_808004FC_subaddiestore`, `subaddiestore_entrypoint_1`,
//! `func_80800B24_subaddiestore`); the snapshot's type, its lookup and the
//! taking are [`kit::store`](super::kit::store).
//!
//! When a map is left, the actors that ask for it are saved: a **record**
//! ([`ActorRecord`]) holds the whole actor, what its marker and animation
//! controller hold, its path follower and its respawn record; an actor of a
//! kind that wants only its place kept gets a **placement** entry (its
//! placement number). When the map is entered again, [`restore_snapshot`]
//! matches the live actors by placement number, applies the saved state
//! ([`apply_record`]), deletes the actors the snapshot does not know and
//! spawns the saved actors that no longer exist.
//!
//! - **\[E\] The blob is a value.** The original writes a byte blob (a
//!   header of two `s16` counts, the records of 0xB0 bytes each followed by
//!   the follower's 0x48, the respawn record's 0x18 and the three extra data
//!   blocks, then the placement numbers) behind the caller's bytes, reading
//!   its size back from the heap. The port keeps a [`Snapshot`] of records:
//!   the blob's size bookkeeping, the record walk (`func_80800FD0`) and the
//!   byte count of the first pass are dropped (D-20); the adapter of the
//!   oracle test owns the byte form. The counts stored as `s16` wrap above
//!   32767 actors, which the actor array (200 markers) cannot hold.
//! - **\[E\] The extra data blocks** are the saved actor's
//!   [`local_data`](Actor::local_data) (owned buffers, stage F's A5): the
//!   original saves their sizes and bytes, makes new blocks on a restore and
//!   frees the live actor's when the record has any. The port moves the
//!   record's buffers into the live actor with the actor itself. The
//!   original frees the live actor's blocks only when the record has some;
//!   a live block that a record without blocks overwrites is leaked by the
//!   original and dropped by the port (a heap leak, not observable: D-20).
//! - **\[E\] The restore stages in the snapshot (X21).** The original
//!   prepares the record for the live actor inside the blob (the live marker
//!   and animation handle, a new path follower, a new respawn record) and
//!   copies the record's 0x9C bytes over the actor; the blob's bytes are
//!   compared after the call. [`restore_snapshot`] takes `&mut Snapshot`,
//!   [`apply_record`] stages on [`ActorRecord::actor`] and assigns a clone
//!   of it to the live actor. The caller drops the snapshot afterwards, as the
//!   original frees the blob.
//! - **\[E\] Presence of the follower and the respawn record (X23).** The
//!   original tests the path follower's twelve id bits and the respawn
//!   record's ten id bits of the saved actor's words; the record holds them
//!   as `Option`s, and the id bits stay in the saved actor as they were. The
//!   two agree in every snapshot the game makes.
//! - **\[E\] The bits of the record beyond the actor** (+0x9C to +0xAF) are
//!   the fields of [`MarkerRecord`] and [`AnimationRecord`]; the marker's
//!   class mask keeps six of its eight bits, the saved timers and range ends
//!   are 16 bits (the original stores `(unsigned)(x * 32768)` and keeps the
//!   low halfword), the playback type three bits, the animation index 14.
//! - **\[E\] The saved animation fills its record field by field, in the
//!   original's order (X20).** Each of the four conversions of the
//!   controller's floats (times 32768, to unsigned) can stop; the original
//!   stores each result before the next conversion, so the record the port
//!   has pushed already holds what was stored when a conversion stops
//!   (`save_record`'s caller keeps it). The original clears the record's
//!   marker pointer and animation handle only behind the animation block, so
//!   a stopped save keeps both; [`save_record`] clears them at the same place.
//! - **\[A\]** Every actor the policy lets through has a marker and its
//!   marker a prop; the original reads through the pointers without a test,
//!   the port panics. An animation handle names a controller in its slot; a
//!   saved respawn record exists exactly when the kind of the staged actor
//!   has a respawn table and the actor a placement number (the actor had one
//!   when it was saved).
//! - **\[G, latent\]** A restore overwrites the live actor's floor record,
//!   mesh effect, surface attachment, loop sound, vertex instance and
//!   partner and link with the saved actor's cleared ones without releasing
//!   them (the original leaks the resources; the port drops the ids). At a
//!   map's start the live actors have not acquired them yet.
//! - **\[G, latent\]** The original applies the saved record to NULL when the
//!   respawn of a saved actor fails and copies into NULL when the respawn
//!   record cannot be made; the port panics (messages below).
//! - **\[A\]** A saved playback type is 0 to 4: the original stores any value
//!   it is given, the port has no type for 5 to 7 and panics.

use super::animation::pool::{acquire_animation, release_animation};
use super::array::{Actor, ActorCursor, ActorIndex};
use super::body::sync_marker_rotation;
use super::kind::{KindFlag, kind_has};
use super::kit::store::{Snapshot, SnapshotEntry, has_no_live_actor};
use super::markers::{prop_flag, replace_prop_flag};
use super::respawn::{RespawnRecord, release_respawn};
use super::spawn::spawn_at_point;
use super::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, EngineWorld, ManagerWorld, PathWorld, PhysicsWorld,
    SpatialWorld, TriggerWorld,
};
use crate::world::scene::DrawLayerMask;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::clamp_f32;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::{AnimationController, Direction, PlaybackType};

/// The bytes of a path follower (0x48), as the snapshot keeps them, until
/// `subsystems::paths` (4b) gives them their type. Declared with the
/// snapshot's types by step K0-D because `PathWorld` hands them out and takes
/// them back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathFollowerState(pub [u8; 0x48]);

/// How the snapshot keeps an actor (`func_80800260_subaddiestore`: 0, 1 or
/// 2). The original's function returns only these values and its callers
/// have no branch for others (X22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(alias = "func_80800260_subaddiestore")]
pub enum StorePolicy {
    /// The actor is left out.
    Skip,
    /// The actor is saved in full, as a record.
    Full,
    /// Only the actor's placement number is saved.
    PlacementOnly,
}

/// What the snapshot keeps of an actor's marker (the bits the original packs
/// into +0x9C, +0xAC and +0xAE of a record).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerRecord {
    /// The marker's kind, ten bits (saved, never restored).
    pub kind: u16,
    /// The stamp's running number, 15 bits.
    pub number: u16,
    /// Whether a move lets the marker set off triggers.
    pub touches_triggers: bool,
    /// The marker's collidable bit.
    pub collidable: bool,
    /// The solid bit of the marker's prop.
    pub prop_solid: bool,
    /// The low six bits of the marker's class mask (the original saves six
    /// of its eight bits).
    pub target_classes: u8,
    /// Whether the marker stays out of the cube grid.
    pub outside_cubes: bool,
    /// Bit 0 of the marker's halfword at +0x1A (Q-g2-41, provisional name).
    pub slot_flag: bool,
}

/// What the snapshot keeps of an actor's animation controller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimationRecord {
    /// The animation's index, 14 bits.
    pub index: u16,
    /// The playback type, three bits; 0 leaves the controller's type.
    pub playback: u8,
    /// The direction (`func_8008B28C`).
    pub direction: bool,
    /// Whether the smooth transition is on (`func_8008B29C`).
    pub smooth: bool,
    /// The duration of one run.
    pub duration: f32,
    /// The subrange's start as a fraction scaled by 32768, as stored.
    pub range_start: i16,
    /// The subrange's end, scaled by 32768.
    pub range_end: i16,
    /// The animation's timer, scaled by 32768.
    pub timer: i16,
    /// The controller's own timer, scaled by 32768.
    pub previous_timer: i16,
}

/// One actor saved in full: the original's record of 0xB0 bytes and the
/// parts behind it.
#[derive(Clone, Debug, PartialEq)]
pub struct ActorRecord {
    /// The actor as saved (+0x00 to +0x9B), its handles cleared. The extra
    /// data blocks are its [`local_data`](Actor::local_data).
    pub actor: Actor,
    /// What the marker held (+0x9C, +0xAC and +0xAE).
    pub marker: MarkerRecord,
    /// What the animation controller held, if the actor had one.
    pub animation: Option<AnimationRecord>,
    /// The path follower's bytes, if the actor had one (X23).
    pub path_follower: Option<PathFollowerState>,
    /// The respawn record, if the actor had one (X23).
    pub respawn: Option<RespawnRecord>,
}

/// Decides how the snapshot keeps an actor (`func_80800260_subaddiestore`):
/// left out without a marker, for an actor that is not in the snapshot
/// ([`BehaviourFlags::in_snapshot`](super::flags::BehaviourFlags::in_snapshot))
/// and for one marked for deletion; a cutscene-only actor
/// ([`TerritoryFlags::cutscene_only`](super::flags::TerritoryFlags::cutscene_only))
/// is saved in full while a cutscene runs whose map is not the current map
/// and left out otherwise; a kind with
/// [`KindFlag::PLACEMENT_ONLY_IN_SNAPSHOT`] keeps the placement only; every
/// other actor is saved in full.
///
/// # Panics
///
/// If the actor is not cutscene-only and has no kind (the original calls
/// through the NULL pointer).
#[doc(alias = "func_80800260_subaddiestore")]
pub fn store_policy<W>(world: &mut W, actor: ActorIndex) -> StorePolicy
where
    W: ActorWorld + CutsceneWorld + ManagerWorld,
{
    let this = world.actors().get(actor);
    if this.marker.is_none() {
        return StorePolicy::Skip;
    }
    if !this.behaviour.in_snapshot() || this.lifecycle.pending_delete() {
        return StorePolicy::Skip;
    }
    if this.territory.cutscene_only() {
        let active = world.in_cutscene() && world.cutscene_map() != world.current_map();
        return if active {
            StorePolicy::Full
        } else {
            StorePolicy::Skip
        };
    }
    if kind_has(world, actor, KindFlag::PLACEMENT_ONLY_IN_SNAPSHOT) {
        return StorePolicy::PlacementOnly;
    }
    StorePolicy::Full
}

/// Saves an actor in full: pushes its record onto the snapshot
/// (`func_808004FC_subaddiestore`). Does nothing unless the policy is
/// [`StorePolicy::Full`]; the policy is asked again here, as the original
/// does (the stub calls are logged). The record holds a copy of the actor
/// with its marker, partner, link, loop sound, vertex instance, surface
/// attachment, floor and mesh effect cleared, the resources-acquired bit, the
/// remove-hook-run bit and the behaviour bits 31 and 18 cleared (and, behind
/// the animation's conversions, the marker and the animation handle); the
/// marker's bits ([`MarkerRecord`]); the animation controller's
/// ([`AnimationRecord`], X20); the path follower and the respawn record where
/// the actor has them.
///
/// The record is pushed before its animation is filled in, field by field
/// (X20): a conversion of the controller's floats that stops leaves the
/// record with what had been stored.
///
/// # Panics
///
/// If the marker has no prop (the original reads through the NULL pointer);
/// if the animation handle names an empty slot ("the stored actor's animation
/// handle has no controller"); if a float of the controller does not convert
/// to an unsigned integer after the scaling (the console stops there).
#[doc(alias = "func_808004FC_subaddiestore")]
pub fn save_record<W>(world: &mut W, actor: ActorIndex, snapshot: &mut Snapshot)
where
    W: ActorWorld + AnimationWorld + CutsceneWorld + ManagerWorld + PathWorld,
{
    if store_policy(world, actor) != StorePolicy::Full {
        return;
    }
    let this = world.actors().get(actor);
    let marker_id = this.marker.expect("a saved actor has a marker");
    // The marker and the animation handle are cleared at the end, behind the
    // animation's conversions (X20): a save that stops keeps both.
    let mut saved = this.clone();
    saved.partner = None;
    saved.link = None;
    saved.loop_sound = None;
    saved.vertex_instance = None;
    saved.surface_attachment = None;
    saved.floor = None;
    saved.mesh_fx = None;
    saved.territory.set_resources_acquired(false);
    saved.lifecycle.set_remove_hook_run(false);
    saved.behaviour.set_hits_set_up(false);
    saved.behaviour.set_kind_latch(false);
    let has_animation = this.animation.is_some();
    let has_follower = this.activity.path_follower().is_some();
    let respawn = this.components.respawn_record().is_some();

    let marker = world.markers().get(marker_id);
    let (packed, stamp, slot_flag) = (marker.packed, marker.stamp, marker.slot_flag());
    let prop_solid = prop_flag(world, actor);
    snapshot.records.push(ActorRecord {
        actor: saved,
        marker: MarkerRecord {
            kind: packed.kind() as u16,
            number: stamp.number(),
            touches_triggers: packed.touches_triggers(),
            collidable: packed.collidable(),
            prop_solid,
            target_classes: packed.draw_layers().0 & 0x3F,
            outside_cubes: stamp.outside_cubes(),
            slot_flag,
        },
        animation: None,
        path_follower: None,
        respawn: None,
    });
    if has_animation {
        let controller = world
            .animations()
            .of_actor(world.actors().get(actor))
            .expect("the stored actor's animation handle has no controller");
        let record = snapshot.records.last_mut().expect("the record was pushed");
        save_animation(controller, record);
    }
    let record = snapshot.records.last_mut().expect("the record was pushed");
    record.actor.marker = None;
    record.actor.animation = None;
    if has_follower {
        let state = world.path_follower_state(actor);
        let record = snapshot.records.last_mut().expect("the record was pushed");
        record.path_follower = Some(state);
    }
    if respawn {
        let saved = world
            .framework()
            .respawns
            .of_actor(world.actors().get(actor))
            .cloned();
        let record = snapshot.records.last_mut().expect("the record was pushed");
        record.respawn = saved;
    }
}

/// Saves a controller's state into the record's animation, field by field in
/// the original's order (X20): the index, the playback type, the direction,
/// the smooth transition and the duration, then the subrange's start, its
/// end, the animation's timer and the controller's timer, each converted
/// (times 32768, to unsigned, its low 16 bits) and stored before the next
/// conversion.
///
/// # Panics
///
/// If a conversion does not fit (the console stops there); the fields
/// before it are stored.
fn save_animation<W: AnimationEvaluator>(
    controller: &AnimationController<W>,
    record: &mut ActorRecord,
) {
    let animation = record.animation.insert(AnimationRecord {
        index: (controller.animation_id() as u16) & 0x3FFF,
        playback: controller.playback_type().code() & 7,
        direction: controller.direction() == Direction::Forward,
        smooth: controller.smooth_transition(),
        duration: controller.duration(),
        ..AnimationRecord::default()
    });
    let (range_start, range_end) = controller.subrange();
    animation.range_start = store_fraction(range_start);
    animation.range_end = store_fraction(range_end);
    animation.timer = store_fraction(controller.animation_timer());
    animation.previous_timer = store_fraction(controller.timer());
}

/// A fraction as the original stores it: times 32768, converted to unsigned
/// (the console stops outside the range), its low 16 bits.
///
/// # Panics
///
/// If the scaled value does not convert (NaN, infinite or too large).
fn store_fraction(fraction: f32) -> i16 {
    let units = truncate_to_u32(fraction * 32768.0);
    let low = units as u16;
    i16::from_ne_bytes(low.to_ne_bytes())
}

/// A stored fraction as a float: the unsigned halfword times 2^-15.
fn load_fraction(stored: i16) -> f32 {
    let units = u16::from_ne_bytes(stored.to_ne_bytes());
    f32::from(units) * (1.0 / 32768.0)
}

/// Restores the snapshot onto the map (`subaddiestore_entrypoint_1`; the
/// original's first parameter is unused and not ported).
///
/// The first loop runs over the live actors with a placement number, last
/// to first: the actor's entry in the snapshot ([`Snapshot::find`]) decides.
/// A record is applied ([`apply_record`]) unless the record is cutscene-only
/// and no cutscene plays; a placement entry leaves the actor alone; an actor
/// without an entry is marked for deletion unless it is cutscene-only or its
/// kind has [`KindFlag::KEPT_BY_SNAPSHOT`]. The second loop runs over the
/// records, in order: a record without a live actor
/// ([`has_no_live_actor`], asked again for each record, so an actor spawned
/// by an earlier record counts) is spawned again at its saved position and
/// yaw (truncated before the spawn) and the record is applied to the new
/// actor. The actors the second loop spawns lie behind the first loop's
/// cursor and are not visited by it.
///
/// The snapshot is staged in place (X21): the caller drops it afterwards.
///
/// # Panics
///
/// If the spawn of a saved actor fails ("a saved actor could not be spawned
/// again"; the original applies the record to NULL); if the saved yaw does
/// not convert to an integer (the console stops there, before the spawn); and
/// as [`apply_record`].
#[doc(alias = "subaddiestore_entrypoint_1")]
pub fn restore_snapshot<W>(world: &mut W, snapshot: &mut Snapshot)
where
    W: PhysicsWorld
        + ActorWorld
        + AnimationWorld
        + CutsceneWorld
        + EngineWorld
        + PathWorld
        + SpatialWorld
        + TriggerWorld,
{
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        let placement = world.actors().get(actor).ids.placement();
        if placement != 0 {
            match snapshot.find(placement) {
                Some(SnapshotEntry::Record(index)) => {
                    let record = &mut snapshot.records[index];
                    if !record.actor.territory.cutscene_only() || world.cutscene_playing() {
                        apply_record(world, record, actor);
                    }
                }
                Some(SnapshotEntry::PlacementOnly) => {}
                None => {
                    let this = world.actors().get(actor);
                    if !this.territory.cutscene_only()
                        && !kind_has(world, actor, KindFlag::KEPT_BY_SNAPSHOT)
                    {
                        world.framework_mut().mark_for_deletion(actor);
                    }
                }
            }
        }
        next = world.actors().previous(&mut cursor);
    }
    for index in 0..snapshot.records.len() {
        if has_no_live_actor(world, &snapshot.records[index].actor) {
            let record = &mut snapshot.records[index];
            let position = record.actor.position;
            let yaw = truncate_to_i32(record.actor.rotation.y);
            let actor = spawn_at_point(world, record.actor.ids.actor_id(), &position, yaw)
                .expect("a saved actor could not be spawned again");
            apply_record(world, record, actor);
        }
    }
}

/// Applies a saved record to a live actor (`func_80800B24_subaddiestore`):
/// stages the record (`stage_components`), assigns the staged actor to the
/// live one, restores the animation controller (`restore_animation`) and
/// the marker (`restore_marker`) and moves the marker to the actor
/// ([`sync_marker_rotation`]).
///
/// # Panics
///
/// As the four steps.
#[doc(alias = "func_80800B24_subaddiestore")]
pub fn apply_record<W>(world: &mut W, record: &mut ActorRecord, actor: ActorIndex)
where
    W: ActorWorld
        + AnimationWorld
        + EngineWorld
        + PathWorld
        + PhysicsWorld
        + SpatialWorld
        + TriggerWorld,
{
    stage_components(world, record, actor);
    *world.actors_mut().get_mut(actor) = record.actor.clone();
    restore_animation(world, record, actor);
    restore_marker(world, record, actor);
    sync_marker_rotation(world, actor);
}

/// Prepares the record for the live actor inside the snapshot (X21): the
/// live marker and animation handle go into the staged actor; the live
/// actor's path follower and respawn record are released; the saved follower
/// is made for the staged actor ([`PathWorld::restore_path_follower`]) and
/// the saved respawn record is taken from the pool and given the saved
/// record's content (the pool's record is first set to the staged actor's
/// home, as `func_80106E88` does, and then overwritten).
///
/// # Panics
///
/// If the live actor has no marker; if the staged actor has a respawn record
/// and its kind has no respawn table or it has no placement number ("the
/// staged actor wants no respawn record"; the original copies into NULL); and
/// as [`release_respawn`] and the respawn pool's acquisition.
fn stage_components<W>(world: &mut W, record: &mut ActorRecord, actor: ActorIndex)
where
    W: ActorWorld + PathWorld,
{
    let live = world.actors().get(actor);
    record.actor.marker = live.marker;
    record.actor.animation = live.animation;
    let (has_follower, has_respawn) = (
        live.activity.path_follower().is_some(),
        live.components.respawn_record().is_some(),
    );
    if has_follower {
        world.release_path_follower(actor);
    }
    if has_respawn {
        release_respawn(world.framework_mut(), actor);
    }
    if let Some(state) = &record.path_follower {
        record.actor.activity.set_path_follower(None);
        world.restore_path_follower(&mut record.actor, state);
    }
    if let Some(saved) = &record.respawn {
        record.actor.components.set_respawn_record(None);
        let kind = record.actor.kind.expect("the actor has a kind");
        let wants = world.kind_info(kind).respawn.is_some() && record.actor.ids.placement() != 0;
        assert!(wants, "the staged actor wants no respawn record");
        let respawns = &mut world.framework_mut().respawns;
        respawns.acquire(&mut record.actor);
        *respawns
            .of_actor_mut(&record.actor)
            .expect("the record was just acquired") = *saved;
    }
}

/// Restores the live actor's animation controller from the record
/// (`func_80800B24_subaddiestore`, after the actor was overwritten): with a
/// saved animation the controller is made if the actor has none, and set in
/// the original's order (the playback type if it is not 0, the index, the
/// direction, the smooth transition, the duration; the timers are scaled by
/// 2^-15 and clamped into the subrange; the animation's timer, the subrange,
/// the start, the controller's timer and the animation's timer again); without
/// a saved animation the actor's controller is released.
///
/// # Panics
///
/// If the actor's animation handle names an empty slot ("the live actor's
/// animation handle has no controller"); for a saved playback type above 4
/// ("a saved playback type is 0 to 4").
fn restore_animation<W>(world: &mut W, record: &ActorRecord, actor: ActorIndex)
where
    W: AnimationWorld + EngineWorld,
{
    let live_animation = world.actors().get(actor).animation;
    let Some(saved) = &record.animation else {
        if live_animation.is_some() {
            release_animation(world, actor);
        }
        return;
    };
    if live_animation.is_none() {
        acquire_animation(world, actor);
    }
    let (actors, animations) = world.actors_and_animations_mut();
    let controller = animations
        .of_actor_mut(actors.get(actor))
        .expect("the live actor's animation handle has no controller");
    if saved.playback != 0 {
        let playback =
            PlaybackType::from_code(saved.playback).expect("a saved playback type is 0 to 4");
        controller.set_playback_type(playback);
    }
    controller.set_animation_index(saved.index as i16);
    controller.set_direction(if saved.direction {
        Direction::Forward
    } else {
        Direction::Backward
    });
    controller.set_smooth_transition(saved.smooth);
    controller.set_duration(saved.duration);
    let range_start = load_fraction(saved.range_start);
    let range_end = load_fraction(saved.range_end);
    let timer = clamp_f32(load_fraction(saved.timer), range_start, range_end);
    let previous_timer = clamp_f32(load_fraction(saved.previous_timer), range_start, range_end);
    controller.set_animation_timer(timer);
    controller.set_subrange(range_start, range_end);
    controller.start();
    controller.set_timer(previous_timer);
    controller.set_animation_timer(timer);
}

/// Restores the live actor's marker from the record
/// (`func_80800B24_subaddiestore`, the tail): the stamp's number, the prop's
/// solid bit, the triggers bit and the collidable bit, the `activated` bit
/// and the drawn-this-frame flag cleared in the actor, the class mask (the
/// saved six bits, the other two cleared), the stamp's outside-cubes bit and
/// the slot flag.
///
/// The marker's kind is saved and not restored.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop.
fn restore_marker<W>(world: &mut W, record: &ActorRecord, actor: ActorIndex)
where
    W: ActorWorld,
{
    let marker_id = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let saved = &record.marker;
    world
        .markers_mut()
        .get_mut(marker_id)
        .stamp
        .set_number(i32::from(saved.number));
    replace_prop_flag(world, actor, saved.prop_solid);
    let marker = world.markers_mut().get_mut(marker_id);
    // The triggers bit is bit 10 of the packed word; markers.rs has no setter
    // for it (the collidable bit, bit 9, has one).
    marker.packed.0 = (marker.packed.0 & !(1 << 10)) | u64::from(saved.touches_triggers) << 10;
    marker.packed.set_collidable(saved.collidable);
    let activity = &mut world.actors_mut().get_mut(actor).activity;
    activity.set_activated(false);
    activity.clear_drawn_this_frame();
    let marker = world.markers_mut().get_mut(marker_id);
    marker
        .packed
        .set_target_classes(DrawLayerMask(saved.target_classes));
    marker.stamp.set_outside_cubes(saved.outside_cubes);
    marker.set_slot_flag(saved.slot_flag);
}

/// A world for the unit tests of the snapshot and of `kit::store`: actors
/// with kinds whose flag words the test sets, the cutscene's queries and the
/// current map; every question is logged.
#[cfg(test)]
pub(crate) mod test_world {
    use super::super::array::{Actor, Actors};
    use super::super::flags::{BehaviourFlags, TerritoryFlags};
    use super::super::kind::{ActorId, ActorInfo, KindFlags, KindRef};
    use super::super::markers::MarkerId;
    use super::super::world::{ActorWorld, CutsceneWorld, Framework, ManagerWorld};
    use crate::world::manager::{LevelId, MapId, MapOptions, MapRecordRef, WorldState};

    /// The world: kind `n` has the first flag word `kinds[n]`.
    #[derive(Default)]
    pub(crate) struct TestWorld {
        pub framework: Framework,
        pub info: ActorInfo<TestWorld>,
        pub kinds: Vec<u32>,
        pub in_cutscene: bool,
        pub cutscene_map: u16,
        pub map: u16,
        pub log: Vec<&'static str>,
    }

    impl ActorWorld for TestWorld {
        unreached_actor_world!("the unit tests of the snapshot");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self> {
            self.log.push("kind");
            self.info.flags = KindFlags {
                first: self.kinds[usize::from(kind.0)],
                second: 0,
            };
            &self.info
        }
    }

    impl CutsceneWorld for TestWorld {
        k0d_cutscene_world_stubs!("the K0-D additions");
        fn in_cutscene(&mut self) -> bool {
            self.log.push("in_cutscene");
            self.in_cutscene
        }
        fn cutscene_playing(&mut self) -> bool {
            unreachable!("the policy asks no playing cutscene")
        }
        fn cutscene_id(&mut self) -> i32 {
            unreachable!("the policy asks no cutscene id")
        }
        fn cutscene_runs(&mut self, _: i32) -> bool {
            unreachable!("the policy asks no cutscene by number")
        }
        fn ending_cutscene_runs(&mut self) -> bool {
            unreachable!("the policy asks no ending cutscene")
        }
        fn cutscene_map(&mut self) -> MapId {
            self.log.push("cutscene_map");
            MapId(self.cutscene_map)
        }
    }

    impl crate::actors::framework::world::SceneWorld for TestWorld {
        #[allow(unused_variables)]
        fn map_has_zones(&mut self) -> bool {
            unreachable!("SceneWorld::map_has_zones is not called by this test world")
        }
        #[allow(unused_variables)]
        fn environment_zone_at(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            previous: u8,
        ) -> u8 {
            unreachable!("SceneWorld::environment_zone_at is not called by this test world")
        }
        #[allow(unused_variables)]
        fn environment_zone_flag(&mut self, zone: u8) -> u8 {
            unreachable!("SceneWorld::environment_zone_flag is not called by this test world")
        }
        #[allow(unused_variables)]
        fn map_light_state(&mut self) -> i32 {
            unreachable!("SceneWorld::map_light_state is not called by this test world")
        }
        #[allow(unused_variables)]
        fn far_distance(&mut self) -> i32 {
            unreachable!("SceneWorld::far_distance is not called by this test world")
        }
        #[allow(unused_variables)]
        fn init_draw_lists(&mut self) {
            unreachable!("SceneWorld::init_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_draw_lists(&mut self) {
            unreachable!("SceneWorld::free_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn clear_draw_lists(&mut self) {
            unreachable!("SceneWorld::clear_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn add_to_draw_list(
            &mut self,
            prop: crate::actors::framework::props::CubePropRef,
            layer: crate::world::scene::DrawLayer,
            reference: &bt_core::math::vec3::ShortVec3,
        ) {
            unreachable!("SceneWorld::add_to_draw_list is not called by this test world")
        }
        k0d_scene_world_stubs!("the K0-D additions");
        fn map_has_lens_flare(&mut self) -> bool {
            unreachable!("the policy asks no lens flare")
        }
    }

    impl ManagerWorld for TestWorld {
        k0d_manager_world_stubs!("the K0-D additions");
        fn current_map(&mut self) -> MapId {
            self.log.push("current_map");
            MapId(self.map)
        }
        fn map_has(&mut self, _: MapOptions) -> bool {
            unreachable!("the policy asks no map option")
        }
        fn world_state(&mut self) -> WorldState {
            unreachable!("the policy asks no world state")
        }
        fn current_level(&self) -> LevelId {
            unreachable!("the policy asks no level")
        }
        fn map_record(&mut self, _: MapId) -> Option<MapRecordRef> {
            unreachable!("the policy asks no map record")
        }
        fn map_level(&mut self, _: MapId) -> LevelId {
            unreachable!("the policy asks no map level")
        }
        fn level_feature(&mut self, _: i32) -> i32 {
            unreachable!("the policy asks no level feature")
        }

        fn restore_map_state(&mut self, _: MapId) {
            unreachable!("the policy restores no map state")
        }
    }

    /// An actor that the snapshot may keep: a marker, in the snapshot, of
    /// kind 0, with the placement number.
    pub(crate) fn kept(placement: u32) -> Actor {
        let mut actor = Actor {
            marker: Some(MarkerId(0)),
            kind: Some(KindRef(0)),
            ..Actor::default()
        };
        actor.behaviour = BehaviourFlags(1 << 17);
        actor.ids.set_placement(placement);
        actor.ids.set_actor_id(ActorId(0x100));
        actor
    }

    /// A cutscene-only actor.
    pub(crate) fn cutscene_only(placement: u32) -> Actor {
        let mut actor = kept(placement);
        actor.territory = TerritoryFlags(1 << 17);
        actor
    }

    pub(crate) fn world_of(actors: Vec<Actor>, kinds: Vec<u32>) -> TestWorld {
        let mut world = TestWorld {
            kinds,
            ..TestWorld::default()
        };
        world.framework.actors = Actors::from_actors(actors);
        world
    }
}

#[cfg(test)]
mod tests {
    use super::test_world::{cutscene_only, kept, world_of};
    use super::*;
    use crate::actors::framework::array::ActorIndex;
    use crate::actors::framework::kit::store::{count_entries, save_placement};
    #[allow(unused_imports)]
    use crate::actors::framework::world::SceneWorld;

    fn policy(world: &mut test_world::TestWorld, index: usize) -> StorePolicy {
        store_policy(world, ActorIndex(index))
    }

    #[test]
    fn an_actor_without_a_marker_or_outside_the_snapshot_or_marked_is_left_out() {
        let mut no_marker = kept(1);
        no_marker.marker = None;
        let mut outside = kept(2);
        outside.behaviour = crate::actors::framework::flags::BehaviourFlags(0);
        let mut marked = kept(3);
        marked.lifecycle.set_pending_delete(true);
        let mut world = world_of(vec![no_marker, outside, marked, kept(4)], vec![0]);
        for i in 0..3 {
            assert_eq!(policy(&mut world, i), StorePolicy::Skip, "actor {i}");
        }
        assert!(world.log.is_empty(), "a skipped actor asks nothing");
        assert_eq!(policy(&mut world, 3), StorePolicy::Full);
        assert_eq!(world.log, ["kind"]);
    }

    #[test]
    fn the_kinds_flag_decides_between_full_and_placement_only() {
        let mut world = world_of(vec![kept(1), kept(1)], vec![0x80]);
        assert_eq!(policy(&mut world, 0), StorePolicy::PlacementOnly);
        world.kinds = vec![!0x80];
        assert_eq!(policy(&mut world, 1), StorePolicy::Full);
        world.kinds = vec![0x4 | 0x80000];
        assert_eq!(
            policy(&mut world, 1),
            StorePolicy::Full,
            "other bits do not"
        );
    }

    #[test]
    fn a_cutscene_only_actor_is_kept_while_a_cutscene_of_another_map_runs() {
        let mut world = world_of(vec![cutscene_only(1)], vec![0x80]);
        // No cutscene: skipped after one question.
        assert_eq!(policy(&mut world, 0), StorePolicy::Skip);
        assert_eq!(world.log, ["in_cutscene"]);
        // A cutscene of the current map: skipped, both maps asked in order.
        world.log.clear();
        world.in_cutscene = true;
        world.cutscene_map = 7;
        world.map = 7;
        assert_eq!(policy(&mut world, 0), StorePolicy::Skip);
        assert_eq!(world.log, ["in_cutscene", "cutscene_map", "current_map"]);
        // A cutscene of another map: full, whatever the kind's flag says.
        world.log.clear();
        world.map = 8;
        assert_eq!(policy(&mut world, 0), StorePolicy::Full);
        assert_eq!(world.log, ["in_cutscene", "cutscene_map", "current_map"]);
    }

    #[test]
    fn the_counts_and_the_placements_follow_the_policy() {
        let mut world = world_of(vec![kept(1), kept(2), kept(3), kept(0)], vec![0x80]);
        world.framework.actors.get_mut(ActorIndex(1)).marker = None;
        world.kinds = vec![0];
        assert_eq!(count_entries(&mut world), (3, 0));
        world.kinds = vec![0x80];
        assert_eq!(count_entries(&mut world), (0, 3));
        let mut snapshot = Snapshot::default();
        for i in 0..4 {
            save_placement(&mut world, ActorIndex(i), &mut snapshot);
        }
        assert_eq!(
            snapshot.placements,
            [1, 3, 0],
            "an actor without a marker is left out"
        );
    }

    #[test]
    fn a_saved_fraction_keeps_its_low_halfword_and_comes_back_as_an_unsigned_one() {
        assert_eq!(store_fraction(0.0), 0);
        assert_eq!(store_fraction(0.5), 0x4000);
        assert_eq!(
            store_fraction(1.0),
            i16::MIN,
            "32768 is the halfword 0x8000"
        );
        assert_eq!(
            store_fraction(1.999_999),
            0x7FFF_u16.wrapping_add(0x8000) as i16
        );
        assert_eq!(store_fraction(2.0), 0, "65536 keeps no bit of the halfword");
        assert_eq!(
            store_fraction(-0.000_01),
            0,
            "a tiny negative one truncates to 0"
        );
        assert_eq!(
            store_fraction(-0.5),
            -1,
            "a negative result loads 0xFFFFFFFF (IDO's unsigned conversion)"
        );
        assert_eq!(load_fraction(0), 0.0);
        assert_eq!(load_fraction(0x4000), 0.5);
        assert_eq!(load_fraction(-1), 65535.0 / 32768.0, "0xFFFF is unsigned");
        assert_eq!(load_fraction(i16::MIN), 1.0);
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn a_fraction_that_does_not_convert_stops() {
        let _ = store_fraction(1.0e6);
    }
}
