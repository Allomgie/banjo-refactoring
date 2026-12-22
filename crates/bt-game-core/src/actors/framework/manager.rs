//! The actor manager (`core2/1ED8C80.c`): the set-up and freeing of the
//! actor system, the update of each frame, deletion and removal, and the
//! kinds' one-time hooks.
//!
//! **The update** ([`update`]) walks the actors backwards with the
//! original's cursor. For each actor not marked for deletion it runs the
//! kind's first update once ([`run_first_update`]), asks whether the actor
//! is active ([`is_active`]: activated, and within its radius of the
//! reference point, the camera in a cutscene and the main player
//! otherwise), runs the kind's update (or its alternative update), and then
//! the actor's components in the original's order: animation, mesh effect,
//! fade, respawn record, floor tint, bounce, the marker and the environment
//! zone, the shadow. Hooks may mark actors for deletion and spawn actors:
//! the loop looks the actor up again after every call that can change the
//! world (decision A2 of stage F), and spawned actors lie behind the
//! cursor.
//!
//! **Deletion is deferred:** [`Framework::mark_for_deletion`] sets the
//! actor's flag (and its linked actor's) and counts it; [`remove_marked`]
//! later runs each marked actor's on-remove hook, releases its components,
//! takes it out of the array and frees its marker.
//!
//! The pools of the components belong to other units; the calls into them
//! are the up-calls of the service traits and, for the framework's own
//! units of wave 4a, of [`PhysicsWorld`](super::world::PhysicsWorld). Step K1-B of wave 4a switched
//! the calls whose function is ported to the ports: the actor's animation
//! ([`update_animation`], [`release_animation`]), its resources
//! ([`release_resources`]), its floor record ([`release_floor`]) and the
//! kind's flags ([`kind_has`]). The manager's functions that reach them
//! therefore need a [`ResourceWorld`] (and [`ControllerTiming`] for the
//! update). Step animation-B switched the pool of the controllers
//! ([`ActorAnimations::init`](super::animation::ActorAnimations::init) and
//! `free`, called through [`AnimationWorld`]) and the shared animations
//! ([`reset_shared_applied`], [`update_shared`] and [`free_shared`]): the
//! set-up needs an [`AnimationWorld`], the frame's end only an
//! [`ActorWorld`], and the update and the freeing reach the shared animations
//! through the [`ResourceWorld`] they already need. Step bridge-B2 switched
//! the pool of the floor records
//! ([`FloorRecords::init`](super::floor::FloorRecords::init) and `free`,
//! reached through the framework), the actor's floor tint
//! ([`update_floor_tint`]) and its loop sound ([`stop_loop_sound`], which
//! needs a [`SoundWorld`] in the functions that release components).
//! Step bridge-B3 switched the cutscene broadcast of the settling
//! ([`broadcast_cutscene`]) and the asset-cache test of the stale-resource
//! release ([`model_cached`]).
//! Step bridge-B4 switched the respawn pool's set-up and freeing
//! ([`RespawnRecords::init`](super::respawn::RespawnRecords::init) and
//! `free`, reached through the framework) and the map's respawn delay
//! ([`init_respawn_delay_factor`]: the set-up needs a [`SpatialWorld`]).
//! Step bridge-B4-b switched the two that bridge-B4 kept: the fade
//! ([`update_fade`]) and the actor's respawn
//! record ([`update_respawn`]), so that the
//! update needs the worlds of their callees as well ([`ManagerWorld`],
//! [`SoundWorld`], [`HitVolumeWorld`] and [`ParticleWorld`]).
//! Step bridge-B6 switched the blob shadow ([`update_shadow`], the last call of
//! an actor's step): the update needs a [`ShadowWorld`] (the shadow kind's
//! placement chain: collision casts, the deferred queue, the floor), whose
//! parts the manager's oracle answers like the original's callees.
//!
//! - **\[E\]** The overlay residency (R-3.6): `func_801002C0` asks for the
//!   main player's position and unloads the code of the kinds of active
//!   actors that have no radius or lie outside it (`func_80100230`,
//!   `func_80081D34`, `func_800819B4`), and `func_8010038C` asks the
//!   residency of the kind of an actor with the residency bit (+0x78 bit 5)
//!   on its activation and drops the answer. With static linking there is nothing to load or unload;
//!   [`settle_actors`] keeps the rest of `func_801002C0`.
//! - **\[E\]** Defragmentation (D-20): `func_800FFE08` and its round-robin
//!   cursor (`D_80124394`) are not ported, nor the empty `func_80106A20`
//!   that the set-up calls (`bt_render::model::actor_lighting` drops it).
//! - **\[E\]** [`free`] does not clear each actor's marker pointer before it
//!   frees the array, as the original does: the actors go with the array.
//! - **\[A\]** An actor that the update copies the rotation into its marker
//!   for (behaviour bit 5) has a marker; an actor marked for deletion
//!   whose link names a marker names one whose actor lies inside the array.
//!   The original writes through the pointers without a test; the port
//!   panics.
//! - **Finding (G):** the original holds the actor's pointer across the
//!   kind's hooks; a hook that spawns an actor into a full array makes the
//!   vector move, and the loop goes on in the freed block. The port looks
//!   the actor up again (decision A2 of stage F).

use super::animation::pool::{release_animation, update_animation};
use super::animation::shared::{free_shared, reset_shared_applied, update_shared};
use super::array::{ActorCursor, ActorIndex, Actors};
use super::auto_spawn::broadcast_cutscene;
use super::body::{sync_marker_rotation, update_shadow};
use super::floor::{release_floor, update_floor_tint};
use super::kind::{ActorId, KindFlag, actor_info, kind_has};
use super::kit::audio::stop_loop_sound;
use super::kit::fade::update_fade;
use super::kit::volume::HitVolumeWorld;
use super::kit::zone::refresh_environment_zone;
use super::markers::{MarkerId, free as free_marker};
use super::messages::{Message, broadcast, send_message};
use super::model::model_cached;
use super::player_sense::refresh_player_sense;
use super::resources::{ResourceWorld, release_resources};
use super::respawn::{init_respawn_delay_factor, release_respawn, update_respawn};
use super::shadow::ShadowWorld;
use super::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, EngineWorld, Framework, HoneyDropsWorld,
    ManagerWorld, MeshFxWorld, ParticleWorld, PathWorld, PlayerWorld, SceneWorld, SoundWorld,
    SpatialWorld, TriggerWorld, ViewWorld,
};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::Vec3;
use bt_render::animation::ControllerTiming;
use bt_render::model::actor_lighting::ActorLightingEnvironment;

/// The actor id of the kind whose deletion leaves its linked actor alone.
pub const KEEPS_LINKED_ACTOR: ActorId = ActorId(0x243);

/// Sets up the actor system: the array, the count of deletions and the
/// pools of the components, in the original's order.
///
/// The original is an `int` function without a `return`; its callers do
/// not read the value.
#[doc(alias = "func_800FF390")]
pub fn init<W>(world: &mut W)
where
    W: AnimationWorld + PathWorld + MeshFxWorld + SpatialWorld,
{
    let framework = world.framework_mut();
    framework.pending_deletes = 0;
    framework.actors.init();
    world.animations_mut().init();
    world.framework_mut().floors.init();
    world.init_path_followers();
    world.init_mesh_fx();
    world.framework_mut().respawns.init();
    init_respawn_delay_factor(world);
}

/// Runs the kind's on-remove hook of an actor, once: an actor whose hook
/// has run is left alone, and the flag is set whether or not the kind has
/// the hook.
#[doc(alias = "func_800FF3EC")]
pub fn run_remove_hook<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.remove_hook_run() {
        return;
    }
    if let Some(hook) = actor_info(world, actor).on_remove {
        hook(world, actor);
    }
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.set_remove_hook_run(true);
}

/// Tells every actor that all are about to be removed
/// ([`Message::REMOVING_ALL`]), then runs every actor's on-remove hook.
#[doc(alias = "func_800FF44C")]
pub fn run_remove_hooks<W: ActorWorld>(world: &mut W) {
    broadcast(world, Message::REMOVING_ALL, 0);
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        run_remove_hook(world, index);
        next = world.actors().previous(&mut cursor);
    }
}

/// Releases an actor's components: its resources, its path follower, its
/// marker's kind, its animation, loop sound, floor and respawn records and
/// its extra data blocks.
///
/// # Panics
///
/// If the actor has no marker (the original writes through the pointer).
#[doc(alias = "func_800FF4A4")]
pub fn release_components<W>(world: &mut W, actor: ActorIndex)
where
    W: ResourceWorld + PathWorld + SoundWorld,
{
    let marker = world.actors().get(actor).marker;
    release_resources(world, actor);
    release_floor(world.framework_mut(), actor);
    if world.actors().get(actor).activity.path_follower().is_some() {
        let focus = world.path_focus(actor);
        world.release_path_focus(focus);
        world.release_path_follower(actor);
    }
    let marker = marker.expect("an actor that releases its components has a marker");
    world.markers_mut().get_mut(marker).packed.set_kind(0);
    release_animation(world, actor);
    stop_loop_sound(world, actor);
    release_floor(world.framework_mut(), actor);
    release_respawn(world.framework_mut(), actor);
    let data = world.actors_mut().get_mut(actor);
    for slot in 0..data.local_data.len() {
        data.resize_local_data(slot, 0);
    }
}

/// Removes every actor and frees the actor system: each actor's
/// on-remove hook, its components and its marker, then the array and the
/// pools.
#[doc(alias = "func_800FF564")]
pub fn free<W>(world: &mut W)
where
    W: ResourceWorld
        + SpatialWorld
        + PathWorld
        + MeshFxWorld
        + EngineWorld
        + SoundWorld
        + HoneyDropsWorld
        + ActorLightingEnvironment,
{
    broadcast(world, Message::REMOVING_ALL, 0);
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        run_remove_hook(world, index);
        release_components(world, index);
        if let Some(marker) = world.actors().get(index).marker {
            free_marker(world, marker);
        }
        next = world.actors().previous(&mut cursor);
    }
    let framework = world.framework_mut();
    framework.pending_deletes = 0;
    world.reset_honey_drops();
    world.animations_mut().free();
    world.framework_mut().floors.free();
    world.free_path_followers();
    world.free_mesh_fx();
    world.actors_mut().free();
    let mut lighting = *world.actor_lighting();
    lighting.release(world);
    *world.actor_lighting_mut() = lighting;
    world.framework_mut().respawns.free();
    free_shared(world);
}

/// The update of each frame (see the module's documentation).
#[doc(alias = "func_800FF62C")]
#[doc(alias = "func_800A5CFC")]
pub fn update<W>(world: &mut W)
where
    W: ResourceWorld
        + ControllerTiming
        + SceneWorld
        + CutsceneWorld
        + ViewWorld
        + ManagerWorld
        + MeshFxWorld
        + PlayerWorld
        + SpatialWorld
        + TriggerWorld
        + EngineWorld
        + SoundWorld
        + HitVolumeWorld
        + ParticleWorld
        + ShadowWorld,
{
    let zones = world.map_has_zones();
    refresh_player_sense(world);
    let reference = if world.in_cutscene() {
        world.camera_position()
    } else {
        world.framework().player_sense.position()
    };
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        let actor = world.actors().get(index);
        if !actor.lifecycle.pending_delete() {
            let marker = actor.marker;
            update_actor(world, index, marker, &reference, zones);
        }
        next = world.actors().previous(&mut cursor);
    }
    update_shared(world);
}

/// One actor's step of [`update`]. `marker` is the actor's marker as it
/// was before the step.
fn update_actor<W>(
    world: &mut W,
    index: ActorIndex,
    marker: Option<MarkerId>,
    reference: &Vec3,
    zones: bool,
) where
    W: ResourceWorld
        + ControllerTiming
        + ManagerWorld
        + MeshFxWorld
        + SceneWorld
        + SpatialWorld
        + TriggerWorld
        + EngineWorld
        + SoundWorld
        + HitVolumeWorld
        + ParticleWorld
        + ShadowWorld,
{
    if world.actors().get(index).behaviour.alternative_update() {
        if is_active(world, index, reference) {
            let hook = actor_info(world, index)
                .alternative_update
                .expect("a kind whose actors use the alternative update has the hook");
            hook(world, index);
        }
    } else {
        run_first_update(world, index);
        if is_active(world, index, reference)
            && let Some(hook) = actor_info(world, index).update
        {
            hook(world, index);
        }
    }
    let actor = world.actors().get(index);
    if actor.animation.is_some() && actor.behaviour.animates() {
        update_animation(world, index);
    }
    if world.actors().get(index).mesh_fx.is_some() {
        world.update_mesh_fx(index);
    }
    if world.actors().get(index).presentation.fading() {
        update_fade(world, index);
    }
    if world
        .actors()
        .get(index)
        .components
        .respawn_record()
        .is_some()
    {
        update_respawn(world, index);
    }
    if world.actors().get(index).floor.is_some() {
        update_floor_tint(world.framework_mut(), index);
    }
    let actor = world.actors().get(index);
    let (bounces, rotation) = (actor.presentation.bounces(), actor.rotation);
    if bounces || !actor.behaviour.marker_fixed() {
        if bounces {
            world.update_bounce(index);
        }
        sync_marker_rotation(world, index);
        if zones {
            refresh_environment_zone(world, index);
        }
    } else {
        let marker = marker.expect("an actor with a fixed marker has a marker");
        world
            .markers_mut()
            .get_mut(marker)
            .packed
            .set_rotation(&rotation);
    }
    update_shadow(world, index);
}

/// Takes one actor marked for deletion out of the game: its on-remove
/// hook, its components, its place in the array (the index its marker
/// holds) and its marker.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the pointer).
#[doc(alias = "func_800FFA3C")]
pub fn remove_actor<W>(world: &mut W, actor: ActorIndex)
where
    W: ResourceWorld + PathWorld + SpatialWorld + SoundWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("an actor that is removed has a marker");
    run_remove_hook(world, actor);
    release_components(world, actor);
    let Framework {
        actors, markers, ..
    } = world.framework_mut();
    let index = markers.get(marker).actor_index();
    actors.remove(markers, index);
    free_marker(world, marker);
}

impl Framework {
    /// Marks an actor for deletion, and its linked actor with it (unless
    /// the actor is of kind [`KEEPS_LINKED_ACTOR`]): both lose the link.
    /// Each marked actor is counted; [`remove_marked`] removes them.
    ///
    /// # Panics
    ///
    /// If the link's marker holds an index outside the array (see the
    /// module's assumptions).
    #[doc(alias = "func_800FFAB0")]
    pub fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.actors
            .get_mut(actor)
            .lifecycle
            .set_pending_delete(true);
        self.pending_deletes += 1;
        let this = self.actors.get(actor);
        if let Some(link) = this.link
            && this.ids.actor_id() != KEEPS_LINKED_ACTOR
        {
            let linked = self.actors.of_marker(&self.markers, link);
            self.actors
                .get_mut(linked)
                .lifecycle
                .set_pending_delete(true);
            self.actors.get_mut(actor).link = None;
            self.actors.get_mut(linked).link = None;
            self.pending_deletes += 1;
        }
        let this = self.actors.get_mut(actor);
        this.presentation.clear_deletion_bit();
        this.behaviour.clear_deletion_bit();
    }

    /// Marks the actor of a marker for deletion.
    #[doc(alias = "func_800FFA88")]
    pub fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        let actor = self.actors.of_marker(&self.markers, marker);
        self.mark_for_deletion(actor);
    }
}

/// Removes every actor marked for deletion ([`remove_actor`]), backwards
/// through the array, and resets the count; nothing happens while the
/// count is not positive.
#[doc(alias = "func_800FFB74")]
pub fn remove_marked<W>(world: &mut W)
where
    W: ResourceWorld + PathWorld + SpatialWorld + SoundWorld,
{
    if world.framework().pending_deletes <= 0 {
        return;
    }
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        if world.actors().get(index).lifecycle.pending_delete() {
            remove_actor(world, index);
        }
        next = world.actors().previous(&mut cursor);
    }
    world.framework_mut().pending_deletes = 0;
}

/// The end of a frame: clears every actor's frame flag and resets the
/// shared animations. The original has this function twice.
#[doc(alias = "func_800FFBEC")]
#[doc(alias = "func_800FFC14")]
pub fn finish_frame<W: ActorWorld>(world: &mut W) {
    world.actors_mut().clear_frame_flags();
    reset_shared_applied(world.framework_mut());
}

impl Actors {
    /// Clears every actor's frame flag.
    #[doc(alias = "func_800FFC3C")]
    pub fn clear_frame_flags(&mut self) {
        let mut cursor = ActorCursor::default();
        let mut next = self.last(&mut cursor);
        while let Some(index) = next {
            self.get_mut(index).activity.clear_drawn_this_frame();
            next = self.previous(&mut cursor);
        }
    }

    /// Flips the alternating bit of every actor that alternates and has the
    /// frame flag.
    #[doc(alias = "func_800FFC90")]
    pub fn alternate(&mut self) {
        let mut cursor = ActorCursor::default();
        let mut next = self.last(&mut cursor);
        while let Some(index) = next {
            let actor = self.get_mut(index);
            if actor.activity.drawn_this_frame() && actor.territory.alternates() {
                actor.territory.toggle_alternation();
            }
            next = self.previous(&mut cursor);
        }
    }
}

/// Releases the resources of actors whose model the asset cache no longer
/// holds, going on round-robin from where the last call stopped: ten
/// actors at most with `ten_at_most`, otherwise as many as there are.
#[doc(alias = "func_800FFD10")]
pub fn release_stale_resources<W>(world: &mut W, ten_at_most: bool)
where
    W: ResourceWorld,
{
    let mut remaining = if ten_at_most {
        10
    } else {
        world.actors().count() as i32
    };
    let mut cursor = world.framework().release_cursor;
    let mut next = world.actors().round_robin(&mut cursor);
    world.framework_mut().release_cursor = cursor;
    while let Some(index) = next
        && remaining > 0
    {
        if world.actors().get(index).territory.resources_acquired() && !model_cached(world, index) {
            release_resources(world, index);
        }
        let mut cursor = world.framework().release_cursor;
        next = world.actors().round_robin_back(&mut cursor);
        world.framework_mut().release_cursor = cursor;
        remaining -= 1;
    }
}

/// Releases the resources of every actor.
#[doc(alias = "func_800FFDBC")]
pub fn release_all_resources<W: ResourceWorld>(world: &mut W) {
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        release_resources(world, index);
        next = world.actors().previous(&mut cursor);
    }
}

/// Runs the kind's first update of an actor, once. An actor whose
/// resources are acquired first releases them if its kind asks for that
/// ([`KindFlag::RELEASE_BEFORE_FIRST_UPDATE`]); an actor the hook marks for
/// deletion is left activated and inactive. Without the hook only the flag
/// is set.
#[doc(alias = "func_80100120")]
pub fn run_first_update<W: ResourceWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).behaviour.first_update_done() {
        return;
    }
    if let Some(hook) = actor_info(world, actor).first_update {
        if world.actors().get(actor).territory.resources_acquired()
            && kind_has(world, actor, KindFlag::RELEASE_BEFORE_FIRST_UPDATE)
        {
            release_resources(world, actor);
        }
        hook(world, actor);
        let this = world.actors_mut().get_mut(actor);
        if this.lifecycle.pending_delete() {
            this.activity.set_activated(true);
            this.activity.set_active(false);
        }
    }
    let behaviour = &mut world.actors_mut().get_mut(actor).behaviour;
    behaviour.set_first_update_done(true);
}

/// Runs the first update of every actor that has not had it, after
/// refreshing what the actors know of the players, and removes the actors
/// marked for deletion.
#[doc(alias = "func_801001D8")]
pub fn run_first_updates<W>(world: &mut W)
where
    W: ResourceWorld + PathWorld + SpatialWorld + PlayerWorld + SoundWorld,
{
    refresh_player_sense(world);
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(index) = next {
        run_first_update(world, index);
        next = world.actors().previous(&mut cursor);
    }
    remove_marked(world);
}

/// Settles the actors between frames: their first updates, the actors
/// that appear on their own, and the removal of the actors marked for
/// deletion. The overlay residency of the original's rest is not ported
/// (see the module's documentation).
#[doc(alias = "func_801002C0")]
pub fn settle_actors<W>(world: &mut W)
where
    W: ResourceWorld + PathWorld + SpatialWorld + PlayerWorld + SoundWorld + CutsceneWorld,
{
    run_first_updates(world);
    broadcast_cutscene(world);
    remove_marked(world);
}

/// Whether an actor is active this frame: activated, active, and within its
/// radius of `reference` (any radius 0, or the frame flag with bit 13,
/// counts as within). The first time it is asked for an actor, the actor
/// is activated and gets [`Message::ACTIVATED`]; an actor that the message
/// marks for deletion is not active.
#[doc(alias = "func_8010038C")]
pub fn is_active<W: ActorWorld>(world: &mut W, actor: ActorIndex, reference: &Vec3) -> bool {
    if !world.actors().get(actor).activity.activated() {
        world
            .actors_mut()
            .get_mut(actor)
            .activity
            .set_activated(true);
        send_message(world, actor, Message::ACTIVATED, 0);
        if world.actors().get(actor).lifecycle.pending_delete() {
            return false;
        }
    }
    let this = world.actors().get(actor);
    let activity = this.activity;
    if !activity.active() {
        return false;
    }
    if activity.radius() == 0 {
        return true;
    }
    if activity.active_while_flagged() && activity.drawn_this_frame() {
        return true;
    }
    is_point_in_sphere(&this.position, activity.radius() as f32, reference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::Actor;
    use crate::actors::framework::deferred::DeferredCalls;
    use crate::actors::framework::flags::{ActivityFlags, BehaviourFlags, LifecycleFlags};
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::props::{NodePropRef, PropRange};
    use crate::actors::framework::world::{CollisionWorld, CubeRef, DeferredWorld, PropChange};
    use crate::actors::player::PlayerSlot;
    use bt_core::math::vec3::IntVec3;

    /// A world that logs every up-call. Kind 0's update marks its actor for
    /// deletion, kind 1's spawns an actor.
    #[derive(Default)]
    struct TestWorld {
        framework: Framework,
        infos: [ActorInfo<TestWorld>; 2],
        log: Vec<String>,
        /// The range of the props of cube 0, which holds every marker's.
        range: PropRange,
        rng: bt_core::math::rng::Rng,
        /// The queue of deferred calls, which the shadow's placement pushes onto.
        queue: crate::actors::framework::deferred::DeferredCalls<TestWorld>,
    }

    impl ActorWorld for TestWorld {
        unreached_actor_world!("the unit-test world of manager");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self> {
            &self.infos[usize::from(kind.0)]
        }
    }

    macro_rules! logged {
        ($($name:ident),*) => {
            $(fn $name(&mut self) {
                self.log.push(stringify!($name).to_string());
            })*
        };
    }

    macro_rules! logged_actor {
        ($($name:ident),*) => {
            $(fn $name(&mut self, actor: ActorIndex) {
                self.log.push(format!("{} {}", stringify!($name), actor.0));
            })*
        };
    }

    impl SceneWorld for TestWorld {
        fn map_has_lens_flare(&mut self) -> bool {
            unreachable!("the manager asks no lens flare")
        }

        k0d_scene_world_stubs!("the K0-D additions");
        unreached_scene_extras!("the manager test world");
        fn map_has_zones(&mut self) -> bool {
            true
        }
        fn environment_zone_at(&mut self, _: &Vec3, previous: u8) -> u8 {
            self.log.push(format!("environment_zone_at {previous}"));
            previous
        }
        fn environment_zone_flag(&mut self, _: u8) -> u8 {
            unreachable!("the manager asks no zone flag")
        }
    }

    impl PlayerWorld for TestWorld {
        #[allow(unused_variables)]
        fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(
                "PlayerWorld::set_main_player_control_lock is not called by this test world"
            )
        }
        #[allow(unused_variables)]
        fn transformation_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::player_transformation is not called by this test world")
        }
        unreached_player_world!("the manager test world");
        fn player_position(&mut self) -> Vec3 {
            self.log.push("player_position".to_string());
            Vec3::default()
        }
        fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!("the manager asks no slot")
        }
        fn main_player_present(&mut self) -> i32 {
            1
        }
        fn main_player_noticeable(&mut self) -> i32 {
            1
        }
        fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId {
            crate::actors::player::TransformationId(1)
        }
        fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass {
            crate::actors::player::MovementClass(1)
        }
        k0d_player_world_stubs!("the manager test world");
    }

    impl crate::actors::player::state_machine::StateTableWorld for TestWorld {
        k0d_state_table_world_stubs!("the manager test world");
    }

    impl crate::actors::player::party::PartyWorld for TestWorld {
        #[allow(unused_variables)]
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::controlled_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::follower_transformation is not called by this test world")
        }
        #[allow(unused_variables)]
        fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerWorld::park_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
            unreachable!("PlayerWorld::parked_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_member_controlled(
            &mut self,
            member: crate::actors::player::TransformationId,
            controlled: i32,
        ) {
            unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
            unreachable!("PlayerWorld::unpark_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::slot_in_use is not called by this test world")
        }
        #[allow(unused_variables)]
        fn party_mode(&mut self) -> crate::actors::player::PartyMode {
            unreachable!("PlayerWorld::party_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn member_is_parked(&mut self, character: crate::actors::player::TransformationId) -> bool {
            unreachable!("PlayerWorld::character_is_parked is not called by this test world")
        }
        unreached_player_world__party_world!("the manager test world");
        fn main_player(&mut self) -> PlayerSlot {
            unreachable!("the manager asks no slot")
        }
        k0d_party_world_stubs!("the manager test world");
        k0d_party_world_committed_stubs!("the manager test world");
    }

    impl crate::actors::player::input::PlayerInputWorld for TestWorld {
        unreached_player_world__player_input_world!("the manager test world");
        k0d_player_input_world_stubs!("the manager test world");
    }

    impl crate::actors::player::vitals::VitalsWorld for TestWorld {
        unreached_player_world__vitals_world!("the manager test world");
        k0d_vitals_world_stubs!("the manager test world");
        k0d_vitals_world_committed_stubs!("the manager test world");
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for TestWorld {
        unreached_player_world__lifecycle_world!("the manager test world");
        k0d_lifecycle_world_stubs!("the manager test world");
    }

    impl crate::actors::player::state_machine::StateMachineWorld for TestWorld {
        #[allow(unused_variables)]
        fn send_interrupt_with_word(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::send_interrupt_with_word is not called by this test world")
        }
        #[allow(unused_variables)]
        fn send_interrupt(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::interrupt_player is not called by this test world")
        }
        unreached_player_world__state_machine_world!("the manager test world");
        k0d_state_machine_world_stubs!("the manager test world");
    }

    impl crate::actors::player::movement::MovementWorld for TestWorld {
        #[allow(unused_variables)]
        fn player_own_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("PlayerWorld::player_own_position is not called by this test world")
        }
        unreached_player_world__movement_world!("the manager test world");
        k0d_movement_world_stubs!("the manager test world");
        k0d_movement_world_committed_stubs!("the manager test world");
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for TestWorld {
        unreached_player_world__player_collision_world!("the manager test world");
        k0d_player_collision_world_stubs!("the manager test world");
    }

    impl crate::actors::player::appearance::AppearanceWorld for TestWorld {
        unreached_player_world__appearance_world!("the manager test world");
        k0d_appearance_world_stubs!("the manager test world");
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for TestWorld {
        unreached_player_world__player_effects_world!("the manager test world");
        k0d_player_effects_world_stubs!("the manager test world");
    }

    impl crate::actors::player::abilities::AbilitiesWorld for TestWorld {
        unreached_player_world__abilities_world!("the manager test world");
        k0d_abilities_world_stubs!("the manager test world");
    }

    impl crate::actors::player::states::PlayerStatesWorld for TestWorld {
        k0d_player_states_world_stubs!("the manager test world");
    }

    impl CutsceneWorld for TestWorld {
        k0d_cutscene_world_stubs!("the K0-D additions");
        unreached_cutscene_extras!("the unit-test world of manager");
        fn cutscene_playing(&mut self) -> bool {
            unreachable!("the manager asks no cutscene")
        }
        /// The id the map-loaded message carries.
        fn cutscene_id(&mut self) -> i32 {
            self.log.push("cutscene_id".to_string());
            11
        }
        fn cutscene_runs(&mut self, _: i32) -> bool {
            unreachable!("the manager asks no cutscene")
        }
        fn ending_cutscene_runs(&mut self) -> bool {
            unreachable!("the manager asks no cutscene")
        }
        fn in_cutscene(&mut self) -> bool {
            false
        }
    }

    impl ViewWorld for TestWorld {
        #[allow(unused_variables)]
        fn camera_grid_position(&mut self) -> bt_core::math::vec3::ShortVec3 {
            unreachable!("ViewWorld::camera_grid_position is not called by the K0-D test world")
        }
        #[allow(unused_variables)]
        fn camera_yaw(&mut self) -> f32 {
            unreachable!("ViewWorld::camera_yaw is not called by the K0-D test world")
        }
        k0d_view_world_stubs!("the K0-D additions");
        fn camera_position(&mut self) -> Vec3 {
            unreachable!("no cutscene")
        }
        fn current_view_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::current_view_rotation is not called by the K0-D test world")
        }
        fn current_view_sees_sphere(&mut self, _: &bt_core::math::vec3::Vec3, _: f32) -> bool {
            unreachable!("ViewWorld::current_view_sees_sphere is not called by the K0-D test world")
        }
    }

    impl crate::actors::framework::world::CameraWorld for TestWorld {
        k0d_camera_world_stubs!("the K0-D additions");
        unreached_camera_world!("the manager test world");
    }

    impl MeshFxWorld for TestWorld {
        k0d_mesh_fx_world_stubs!("the K0-D additions");
        unreached_mesh_fx_world!("the unit-test world of manager");
        logged!(init_mesh_fx, free_mesh_fx);
        logged_actor!(update_mesh_fx);
    }

    impl PathWorld for TestWorld {
        k0d_path_world_stubs!("the K0-D additions");
        unreached_path_world!("the unit-test world of manager");
        logged!(init_path_followers, free_path_followers);
        logged_actor!(release_path_follower);
        fn path_focus(&mut self, _: ActorIndex) -> u32 {
            5
        }
        fn release_path_focus(&mut self, focus: u32) {
            self.log.push(format!("release_path_focus {focus}"));
        }
    }

    /// Only the fade's up-calls are named, and no actor of the tests fades.
    impl crate::actors::framework::world::ManagerWorld for TestWorld {
        k0d_manager_world_stubs!("the K0-D additions");
        fn current_map(&mut self) -> crate::world::manager::MapId {
            unreachable!("the manager asks no map")
        }
        fn map_has(&mut self, _: crate::world::manager::MapOptions) -> bool {
            unreachable!("the manager asks no map option")
        }
        fn world_state(&mut self) -> crate::world::manager::WorldState {
            unreachable!("the manager asks no world state")
        }
        fn current_level(&self) -> crate::world::manager::LevelId {
            unreachable!("the manager asks no level")
        }
        fn map_record(
            &mut self,
            _: crate::world::manager::MapId,
        ) -> Option<crate::world::manager::MapRecordRef> {
            unreachable!("the manager asks no map record")
        }
        fn map_level(&mut self, _: crate::world::manager::MapId) -> crate::world::manager::LevelId {
            unreachable!("the manager asks no map level")
        }
        fn level_feature(&mut self, _: i32) -> i32 {
            unreachable!("the manager asks no level feature")
        }

        fn restore_map_state(&mut self, _: crate::world::manager::MapId) {
            unreachable!("the manager restores no map state")
        }
    }

    impl DeferredWorld for TestWorld {
        fn deferred(&self) -> &DeferredCalls<Self> {
            &self.queue
        }
        fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
            &mut self.queue
        }
    }

    /// No actor of the tests has a blob shadow that is placed on a floor.
    impl CollisionWorld for TestWorld {
        k0d_collision_world_stubs!("the K0-D additions");
        fn segment_hit(
            &mut self,
            _: &Vec3,
            _: &mut Vec3,
            _: &mut Vec3,
            _: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!("the manager's unit tests cast no ray")
        }
        fn floor_height_between(
            &mut self,
            _: &Vec3,
            _: f32,
            _: f32,
            _: crate::world::spatial::SurfaceFlags,
        ) -> Option<f32> {
            unreachable!("the manager's unit tests ask no floor height")
        }
        fn sphere_hits_model(
            &mut self,
            _: &crate::subsystems::collision::PosedModel<'_>,
            _: &Vec3,
            _: f32,
            _: &mut Vec3,
            _: u32,
        ) -> i32 {
            unreachable!("the manager's unit tests test no sphere")
        }
    }

    /// No actor of the tests has a respawn record in a state that makes a
    /// burst of particles, so the volumes and the particles are never asked.
    impl crate::actors::framework::kit::volume::HitVolumeWorld for TestWorld {
        fn hit_volumes(
            &mut self,
            _: crate::actors::framework::world::ModelSectionRef,
        ) -> crate::actors::framework::kit::volume::HitVolumes {
            unreachable!("the manager's unit tests draw no volumes")
        }
    }

    impl crate::actors::framework::world::ParticleWorld for TestWorld {
        k0d_particle_world_stubs!("the manager test world");
        fn slot_emitter(&mut self, _: u32) -> bt_render::particles::manager::EmitterId {
            unreachable!("the manager's unit tests emit no particles")
        }
        fn set_emitter_asset(&mut self, _: bt_render::particles::manager::EmitterId, _: u16) {
            unreachable!("the manager's unit tests emit no particles")
        }
        fn run_particle_script(
            &mut self,
            _: bt_render::particles::manager::EmitterId,
            _: Option<&Vec3>,
            _: Option<&Vec3>,
            _: f32,
            _: crate::actors::framework::world::ParticleScriptRef,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!("the manager's unit tests emit no particles")
        }

        #[allow(unused_variables)]
        fn update_weather(&mut self) {
            unreachable!("ParticleWorld::update_weather is not called by this test world")
        }
        #[allow(unused_variables)]
        fn update_shared_emitters(&mut self) {
            unreachable!("ParticleWorld::update_shared_emitters is not called by this test world")
        }
        #[allow(unused_variables)]
        fn update_emitters(&mut self) {
            unreachable!("ParticleWorld::update_emitters is not called by this test world")
        }
    }

    /// Only the stop of a loop sound is reached (`finish_source`).
    impl SoundWorld for TestWorld {
        #[allow(unused_variables)]
        fn play_positional_sound(
            &mut self,
            sound: i32,
            pitch: f32,
            volume: i32,
            position: &bt_core::math::vec3::Vec3,
            near: f32,
            far: f32,
        ) {
            unreachable!("SoundWorld::play_positional_sound is not called by this test world")
        }
        #[allow(unused_variables)]
        fn play_sound_with_value(&mut self, sound: i32, value: f32, volume: i32) {
            unreachable!("SoundWorld::play_sound_with_value is not called by this test world")
        }
        fn run_sound_script(
            &mut self,
            _: Option<bt_audio::sfx::SourceId>,
            _: Option<&Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) -> Option<bt_audio::sfx::SourceId> {
            unreachable!("no sound is played")
        }
        fn play_source(&mut self, _: Option<bt_audio::sfx::SourceId>) {
            unreachable!("no sound is played")
        }
        fn finish_source(&mut self, source: bt_audio::sfx::SourceId) {
            self.log.push(format!("finish_source {}", source.0));
        }
        fn set_source_volume(&mut self, _: bt_audio::sfx::SourceId, _: u32) {
            unreachable!("no sound is played")
        }
        fn set_source_pitch(&mut self, _: bt_audio::sfx::SourceId, _: f32) {
            unreachable!("no sound is played")
        }
        fn set_source_reverb(&mut self, _: Option<bt_audio::sfx::SourceId>, _: i32) {
            unreachable!("no sound is played")
        }
        fn set_listener_mode(
            &mut self,
            _: Option<bt_audio::sfx::SourceId>,
            _: bt_audio::sfx::ListenerMode,
        ) {
            unreachable!("no sound is played")
        }

        #[allow(unused_variables)]
        fn free_finished_channels(&mut self) {
            unreachable!("SoundWorld::free_finished_channels is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_finished_sources(&mut self) {
            unreachable!("SoundWorld::free_finished_sources is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_reverb_settings(&mut self, offset: f32, scale: f32) {
            unreachable!("SoundWorld::set_reverb_settings is not called by this test world")
        }
        fn allocate_source(&mut self) -> bt_audio::sfx::SourceId {
            unreachable!("no sound is played")
        }
        fn set_source_sound(&mut self, _: bt_audio::sfx::SourceId, _: i32) {
            unreachable!("no sound is played")
        }
        fn set_source_release_policy(&mut self, _: bt_audio::sfx::SourceId, _: i32) {
            unreachable!("no sound is played")
        }
        fn source_volume(&mut self, _: bt_audio::sfx::SourceId) -> i16 {
            unreachable!("no sound is played")
        }
        fn source_pitch(&mut self, _: bt_audio::sfx::SourceId) -> f32 {
            unreachable!("no sound is played")
        }
        fn set_default_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::set_default_sound is not called by this test world")
        }
        fn set_default_volume(&mut self, _: i32) {
            unreachable!("SoundWorld::set_default_volume is not called by this test world")
        }
        fn set_default_pitch(&mut self, _: f32) {
            unreachable!("SoundWorld::set_default_pitch is not called by this test world")
        }
        fn play_sound_list(&mut self, _: i32) {
            unreachable!("SoundWorld::play_sound_list is not called by this test world")
        }
        fn play_sound_with_pitch_and_volume(&mut self, _: i32, _: f32, _: i32) {
            unreachable!(
                "SoundWorld::play_sound_with_pitch_and_volume is not called by this test world"
            )
        }
        fn play_packed_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::play_packed_sound is not called by this test world")
        }
        fn play_packed_positional_sound(&mut self, _: i32, _: &bt_core::math::vec3::Vec3, _: i32) {
            unreachable!(
                "SoundWorld::play_packed_positional_sound is not called by this test world"
            )
        }
        fn play_sound_script(
            &mut self,
            _: Option<&bt_core::math::vec3::Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) {
            unreachable!("SoundWorld::play_sound_script is not called by this test world")
        }
        fn play_positional_sound_muffled(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled is not called by this test world"
            )
        }
        fn play_positional_sound_muffled_underwater(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled_underwater is not called by this test world"
            )
        }
        fn set_source_position(
            &mut self,
            _: bt_audio::sfx::SourceId,
            _: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!("SoundWorld::set_source_position is not called by this test world")
        }
        fn set_source_audible_range(&mut self, _: bt_audio::sfx::SourceId, _: f32, _: f32) {
            unreachable!("SoundWorld::set_source_audible_range is not called by this test world")
        }
        fn stop_source(&mut self, _: bt_audio::sfx::SourceId) {
            unreachable!("SoundWorld::stop_source is not called by this test world")
        }
    }

    impl crate::actors::framework::world::GridWorld for TestWorld {
        k0d_grid_world_stubs!("the K0-D additions");

        unreached_spatial_world_but_props_with_id_grid!("the unit-test world of manager");

        /// The set-up's search for the map's respawn delay.
        fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef> {
            self.log.push(format!("props_with_id {id} {limit}"));
            Vec::new()
        }

        fn prop_range(&self, _: CubeRef) -> PropRange {
            self.range
        }

        fn prop_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            &mut self.range
        }

        /// The marker's free: the prop leaves cube 0's range; `i` is
        /// marker `i`'s.
        fn prop_range_change(&mut self, _: CubeRef, change: PropChange) {
            match change {
                PropChange::Take(prop) => self.log.push(format!("free_marker {}", prop.0)),
                PropChange::Push => unreachable!("no marker is made"),
            }
        }

        fn cube_id(&mut self, _: CubeRef) -> i32 {
            unreachable!("no marker is made")
        }

        fn cube_by_id(&mut self, id: i32) -> CubeRef {
            CubeRef(id)
        }

        fn cube_at(&mut self, _: &IntVec3) -> CubeRef {
            unreachable!("no marker is made")
        }

        /// The cube of every marker is 0: a move only changes the prop's
        /// position.
        fn cube_id_at(&mut self, _: &IntVec3) -> i32 {
            0
        }

        fn outside_cube(&mut self) -> CubeRef {
            unreachable!("no marker is made")
        }
    }

    impl crate::actors::framework::world::GeometryWorld for TestWorld {
        k0d_geometry_world_stubs!("the K0-D additions");

        unreached_spatial_world_but_props_with_id_geo!("the unit-test world of manager");
    }

    impl crate::actors::framework::world::ZoneWorld for TestWorld {
        k0d_zone_world_stubs!("the K0-D additions");

        unreached_spatial_world_but_props_with_id_zone!("the unit-test world of manager");
    }

    // The resource functions run for real (step K1-B) over actors without
    // components, so no up-call of theirs is reached.
    unreached_resource_world!(TestWorld, "the unit-test world of manager");

    impl crate::actors::framework::world::ModelWorld for TestWorld {
        unreached_model_core!("the unit-test world of manager");
        unreached_model_world!("the unit-test world of manager");

        #[allow(unused_variables)]
        fn evict_assets(&mut self) {
            unreachable!("ModelWorld::evict_assets is not called by this test world")
        }

        #[allow(unused_variables)]
        fn vertex_effect_record_exists(
            &mut self,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
        ) -> bool {
            unreachable!("ModelWorld::vertex_effect_record_exists is not called by this test world")
        }
    }

    impl TriggerWorld for TestWorld {
        k0d_trigger_world_stubs!("the K0-D additions");
        fn touch_triggers(&mut self, marker: MarkerId) {
            self.log.push(format!("touch_triggers {}", marker.0));
        }
    }

    impl EngineWorld for TestWorld {
        unreached_engine_world!("the unit-test world of manager");
        fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
            unreachable!("no actor is lit")
        }
        fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
            unreachable!("no actor is lit")
        }
        fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
            &mut self.rng
        }
    }

    fn deletes_itself(world: &mut TestWorld, actor: ActorIndex) {
        world.log.push(format!("update {}", actor.0));
        world.framework.mark_for_deletion(actor);
    }

    fn spawns(world: &mut TestWorld, actor: ActorIndex) {
        world.log.push(format!("update {}", actor.0));
        world.framework.actors.push();
    }

    /// A message hook: the map-loaded message marks the actor for deletion,
    /// as a spawn that replaces it.
    fn deleted_on_map_loaded(
        world: &mut TestWorld,
        actor: ActorIndex,
        message: Message,
        argument: i32,
    ) -> i32 {
        world.log.push(format!("message {} {argument}", actor.0));
        if message == Message::MAP_LOADED {
            world.framework.mark_for_deletion(actor);
        }
        0
    }

    fn removed(world: &mut TestWorld, actor: ActorIndex) {
        world.log.push(format!("on_remove {}", actor.0));
    }

    /// Active, activated actors of the kinds `kinds`, each with its marker
    /// (marker `i` for actor `i`), the first update done.
    fn world(kinds: &[u16]) -> TestWorld {
        let mut world = TestWorld::default();
        world.infos[0].update = Some(deletes_itself);
        world.infos[1].update = Some(spawns);
        for info in &mut world.infos {
            info.on_remove = Some(removed);
            info.on_message = Some(deleted_on_map_loaded);
        }
        let actors = kinds
            .iter()
            .enumerate()
            .map(|(i, &kind)| Actor {
                marker: Some(MarkerId(i as u8)),
                kind: Some(KindRef(kind)),
                behaviour: BehaviourFlags(1 << 21),
                activity: ActivityFlags(1 << 15 | 1 << 14),
                ..Actor::default()
            })
            .collect();
        world.framework.actors = Actors::from_actors(actors);
        for i in 0..kinds.len() {
            let marker = world.framework.markers.get_mut(MarkerId(i as u8));
            marker.set_actor_index(ActorIndex(i));
        }
        world.framework.props.init();
        for i in 0..kinds.len() {
            let Framework { markers, props, .. } = &mut world.framework;
            let prop = props.push_marker_prop(markers, &mut world.range);
            props.update_prop(prop, |entry| entry.set_marker(Some(MarkerId(i as u8))));
            markers.get_mut(MarkerId(i as u8)).prop = Some(prop);
        }
        world
    }

    fn updates(world: &TestWorld) -> Vec<&str> {
        world
            .log
            .iter()
            .map(String::as_str)
            .filter(|l| l.starts_with("update "))
            .collect()
    }

    fn logged(world: &TestWorld, line: &str) -> bool {
        world.log.iter().any(|l| l == line)
    }

    #[test]
    fn the_set_up_makes_the_respawn_pool_and_asks_the_map_for_the_delay() {
        let mut world = world(&[]);
        // The set-up's two steps (the other pools have their own worlds).
        world.framework.respawns.init();
        init_respawn_delay_factor(&mut world);
        let pool = world.framework.respawns.pool.as_ref();
        assert_eq!(
            pool.map(|pool| pool.slots.len()),
            Some(13),
            "12 records and the head"
        );
        // The map has no node with the delay's id: the factor is 1.0.
        assert_eq!(world.framework.respawns.delay_factor(), 1.0);
        assert_eq!(
            world
                .log
                .iter()
                .filter(|l| l.starts_with("props_with_id"))
                .collect::<Vec<_>>(),
            ["props_with_id 1264 4"]
        );
        world.framework.respawns.free();
        assert!(world.framework.respawns.pool.is_none());
    }

    #[test]
    fn the_update_goes_backwards_and_skips_the_actors_it_spawns() {
        let mut world = world(&[1, 0, 1]);
        update(&mut world);
        assert_eq!(updates(&world), ["update 2", "update 1", "update 0"]);
        assert_eq!(world.framework.actors.count(), 5);
        assert_eq!(world.framework.pending_deletes, 1);
    }

    #[test]
    fn the_end_of_a_frame_clears_the_applied_marks_of_the_shared_animations() {
        let mut world = world(&[0]);
        for slot in &mut world.framework.body.shared_animations {
            slot.applied = true;
            slot.users = 2;
        }
        finish_frame(&mut world);
        assert!(
            world
                .framework
                .body
                .shared_animations
                .iter()
                .all(|slot| !slot.applied && slot.users == 2)
        );
    }

    #[test]
    fn an_actor_marked_for_deletion_is_skipped_and_removed_later() {
        let mut world = world(&[0, 0, 0, 0]);
        world.framework.mark_for_deletion(ActorIndex(1));
        update(&mut world);
        // Actor 1 is marked: the others update and mark themselves.
        assert_eq!(updates(&world), ["update 3", "update 2", "update 0"]);
        remove_marked(&mut world);
        assert_eq!(world.framework.pending_deletes, 0);
        assert_eq!(world.framework.actors.count(), 0);
        for i in 0..4 {
            assert!(logged(&world, &format!("on_remove {i}")));
        }
        assert_eq!(world.range.count, 0, "every marker's prop left its cube");
        // The props go in the order of the removals, which are the actors'.
        let freed: Vec<_> = world
            .log
            .iter()
            .filter(|l| l.starts_with("free_marker"))
            .collect();
        assert_eq!(freed.len(), 4);
    }

    #[test]
    fn settling_removes_what_the_first_updates_and_the_spawns_mark() {
        let mut world = world(&[0, 0, 0]);
        world.infos[0].first_update = Some(deletes_itself);
        let first = &mut world.framework.actors.get_mut(ActorIndex(0)).behaviour;
        first.set_first_update_done(false);
        // The last actor takes the map-loaded message, which marks it.
        world
            .framework
            .actors
            .get_mut(ActorIndex(2))
            .behaviour
            .set_accepts_messages(true);
        settle_actors(&mut world);
        // Actor 0's first update marks it; the broadcast of the map-loaded
        // message with the cutscene's id (11) then reaches the actor that
        // accepts messages, which marks itself; both are removed together.
        assert_eq!(world.framework.actors.count(), 1);
        assert_eq!(world.framework.pending_deletes, 0);
        assert!(logged(&world, "cutscene_id"));
        assert_eq!(
            world
                .log
                .iter()
                .filter(|line| line.starts_with("message "))
                .count(),
            1,
            "only the actor that accepts messages is told"
        );
        assert!(world.log.iter().any(|line| line.ends_with(" 11")));
        assert_eq!(world.range.count, 1, "two markers' props left the cube");
    }

    #[test]
    fn marking_for_deletion_takes_the_linked_actor_along() {
        let mut world = world(&[0, 0, 0]);
        world.framework.actors.get_mut(ActorIndex(0)).link = Some(MarkerId(2));
        world.framework.mark_for_deletion(ActorIndex(0));
        let pending = |i| {
            world
                .framework
                .actors
                .get(ActorIndex(i))
                .lifecycle
                .pending_delete()
        };
        assert!(pending(0) && pending(2) && !pending(1));
        assert_eq!(world.framework.pending_deletes, 2);
        assert_eq!(world.framework.actors.get(ActorIndex(0)).link, None);
    }

    #[test]
    fn the_kind_that_keeps_its_linked_actor_keeps_it() {
        let mut world = world(&[0, 0]);
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.link = Some(MarkerId(1));
        actor.ids.0 = u32::from(KEEPS_LINKED_ACTOR.0) << 9;
        world.framework.mark_for_deletion(ActorIndex(0));
        let actors = &world.framework.actors;
        assert!(!actors.get(ActorIndex(1)).lifecycle.pending_delete());
        assert_eq!(actors.get(ActorIndex(0)).link, Some(MarkerId(1)));
        assert_eq!(world.framework.pending_deletes, 1);
    }

    #[test]
    fn the_remove_hook_runs_once() {
        let mut world = world(&[0]);
        run_remove_hook(&mut world, ActorIndex(0));
        run_remove_hook(&mut world, ActorIndex(0));
        assert_eq!(world.log, ["on_remove 0"]);
        let lifecycle = world.framework.actors.get(ActorIndex(0)).lifecycle;
        assert_eq!(lifecycle, LifecycleFlags(1 << 26));
    }

    #[test]
    fn the_release_frees_the_path_follower_and_the_data_blocks() {
        let mut world = world(&[0]);
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.activity.0 |= 7;
        actor.resize_local_data(1, 5);
        let marker = world.framework.markers.get_mut(MarkerId(0));
        marker.packed.set_kind(0x3FF);
        release_components(&mut world, ActorIndex(0));
        assert!(logged(&world, "release_path_focus 5"));
        let actor = world.framework.actors.get(ActorIndex(0));
        assert!(actor.local_data(1).is_none());
        assert_eq!(world.framework.markers.get(MarkerId(0)).packed.kind(), 0);
    }

    #[test]
    fn the_release_stops_and_clears_the_actors_loop_sound() {
        let mut world = world(&[0, 0]);
        world.framework.actors.get_mut(ActorIndex(0)).loop_sound = Some(bt_audio::sfx::SourceId(7));
        release_components(&mut world, ActorIndex(0));
        release_components(&mut world, ActorIndex(1));
        assert_eq!(world.framework.actors.get(ActorIndex(0)).loop_sound, None);
        // The actor without a loop sound asks the sound library for nothing.
        assert_eq!(
            world
                .log
                .iter()
                .filter(|l| l.starts_with("finish_source"))
                .collect::<Vec<_>>(),
            ["finish_source 7"]
        );
    }

    /// An actor of kind 0 (no update hook) with a respawn record in the
    /// state, at the alpha, fading out (the stepped fade, without deletion).
    fn fading_respawner(
        state: crate::actors::framework::respawn::RespawnState,
        alpha: u8,
    ) -> TestWorld {
        let mut world = world(&[0]);
        world.infos[0].update = None;
        world.framework.respawns.init();
        let Framework {
            actors, respawns, ..
        } = &mut world.framework;
        let actor = actors.get_mut(ActorIndex(0));
        respawns.acquire(actor);
        respawns.of_actor_mut(actor).expect("a record").state = state;
        actor.alpha = alpha;
        actor
            .presentation
            .set_fade_state(crate::actors::framework::flags::FadeState::Out);
        world
    }

    #[test]
    fn the_update_fades_an_actor_out_by_seven_a_frame() {
        use crate::actors::framework::respawn::RespawnState;
        // The record is alive: the respawn arm leaves it alone.
        let mut world = fading_respawner(RespawnState::ALIVE, 20);
        update(&mut world);
        assert_eq!(world.framework.actors.get(ActorIndex(0)).alpha, 13);
    }

    /// The fade runs before the record: a vanishing record sees the alpha the
    /// fade has just brought to 0 and takes its next state in the same frame,
    /// which asks the kind's respawn table (the unit-test world has none).
    #[test]
    #[should_panic(expected = "the kind of a respawning actor has a table")]
    fn the_respawn_record_sees_the_alpha_the_fade_left() {
        use crate::actors::framework::respawn::RespawnState;
        let mut world = fading_respawner(RespawnState::VANISHING, 7);
        update(&mut world);
    }

    /// With the alpha still above 0 after the fade the vanishing record waits.
    #[test]
    fn a_vanishing_record_waits_while_the_alpha_is_above_zero() {
        use crate::actors::framework::respawn::RespawnState;
        let mut world = fading_respawner(RespawnState::VANISHING, 8);
        update(&mut world);
        let framework = &world.framework;
        let actor = framework.actors.get(ActorIndex(0));
        assert_eq!(actor.alpha, 1);
        let record = framework.respawns.of_actor(actor).expect("a record");
        assert_eq!(record.state, RespawnState::VANISHING);
    }

    /// The shadow is the last call of an actor's step: a drawn actor with a
    /// blob shadow and no shadow yet asks the shadow kind to place one, which
    /// queues the spawn (the owner's marker, the scale, the position) (step
    /// bridge-B6).
    #[test]
    fn the_update_asks_for_the_blob_shadow_of_a_drawn_actor() {
        use crate::actors::framework::deferred::{
            DEFERRED_CAPACITY, DeferredCall, DeferredCalls, float_word, marker_word,
        };
        let mut world = world(&[0]);
        world.infos[0].update = None;
        world.infos[0].shadow_scale = 0.5;
        world.queue = DeferredCalls {
            calls: Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY])),
            count: 0,
        };
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.behaviour.0 |= 1 << 20;
        actor.activity.set_drawn_this_frame(true);
        actor.scale = 2.0;
        actor.position = Vec3::new(1.0, 2.0, 3.0);
        update(&mut world);
        assert_eq!(world.queue.count, 1);
        let call = world.queue.calls.as_ref().expect("the queue")[0];
        assert_eq!(call.count, 5);
        assert_eq!(
            call.words[..5],
            [
                marker_word(MarkerId(0)),
                float_word(1.0),
                float_word(1.0),
                float_word(2.0),
                float_word(3.0)
            ]
        );
    }

    /// An actor that was not drawn in this frame and has no shadow to look at
    /// asks for none.
    #[test]
    fn the_update_asks_for_no_blob_shadow_of_an_actor_that_was_not_drawn() {
        use crate::actors::framework::deferred::{DEFERRED_CAPACITY, DeferredCall, DeferredCalls};
        let mut world = world(&[0]);
        world.infos[0].update = None;
        world.queue = DeferredCalls {
            calls: Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY])),
            count: 0,
        };
        world.framework.actors.get_mut(ActorIndex(0)).behaviour.0 |= 1 << 20;
        update(&mut world);
        assert_eq!(world.queue.count, 0);
    }

    #[test]
    fn the_update_tints_an_actor_by_its_floor_record() {
        use crate::actors::framework::floor::{FLOOR_WHITE, acquire_floor};
        let mut world = world(&[0]);
        world.framework.floors.init();
        acquire_floor(&mut world.framework, ActorIndex(0));
        let id = world
            .framework
            .actors
            .get(ActorIndex(0))
            .floor
            .expect("a record");
        let record = world
            .framework
            .floors
            .pool
            .as_mut()
            .unwrap()
            .at_mut(i32::from(id.0.get()));
        record.valid = true;
        record.collision_flags = FLOOR_WHITE;
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.presentation.set_drawn_in_colour(true);
        actor.tint = bt_core::math::color::Rgb8::new(0, 100, 255);
        update(&mut world);
        // A quarter of the way to white (the floor's colour is brightened and clamped).
        assert_eq!(
            world.framework.actors.get(ActorIndex(0)).tint,
            bt_core::math::color::Rgb8::new(63, 138, 255)
        );
    }

    /// The animation pool is not part of the unit-test world (the oracle of
    /// `manager.toml` holds no animation either): an actor's handle makes the
    /// ported animation functions ask the world for the pool, which stops the
    /// test with the world's message. That the call is made, and when, is what
    /// these tests see.
    fn with_animation(world: &mut TestWorld, behaviour: u32, handle: u16) {
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.behaviour = BehaviourFlags(behaviour);
        actor.animation = crate::actors::framework::components::AnimationId::from_raw(handle);
    }

    #[test]
    #[should_panic(
        expected = "AnimationWorld::animations_mut is not called by the unit-test world"
    )]
    fn the_update_runs_the_animation_of_an_actor_that_animates() {
        let mut world = world(&[1]);
        with_animation(&mut world, 1 << 21 | 1 << 27, 1);
        update(&mut world);
    }

    #[test]
    fn the_update_leaves_the_animation_of_an_actor_that_does_not_animate_or_has_none() {
        // A handle without the behaviour bit, and the bit without a handle.
        for (behaviour, handle) in [(1 << 21, 1), (1 << 21 | 1 << 27, 0)] {
            let mut world = world(&[1]);
            with_animation(&mut world, behaviour, handle);
            update(&mut world);
            assert_eq!(updates(&world), ["update 0"]);
        }
    }

    #[test]
    #[should_panic(
        expected = "AnimationWorld::animations_mut is not called by the unit-test world"
    )]
    fn the_release_gives_back_the_animation_of_the_actor() {
        let mut world = world(&[0]);
        with_animation(&mut world, 1 << 21, 1);
        release_components(&mut world, ActorIndex(0));
    }

    #[test]
    fn the_extra_data_blocks_are_rounded_up_and_zeroed() {
        let mut actor = Actor::default();
        assert_eq!(actor.resize_local_data(0, 5).map(|b| b.len()), Some(8));
        actor.local_data_mut(0).unwrap()[0] = 9;
        assert_eq!(actor.local_data_or_new(0, 64).map(|b| b[0]), Some(9));
        let mut grown = vec![0; 12];
        grown[0] = 9;
        assert_eq!(
            actor.resize_local_data(0, 12).map(|b| b.to_vec()),
            Some(grown)
        );
        assert_eq!(actor.resize_local_data(0, 0), None);
        assert_eq!(actor.local_data_or_new(2, 0), None);
    }

    #[test]
    fn an_actor_is_active_within_its_radius() {
        let mut world = world(&[0]);
        let reference = Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        };
        assert!(is_active(&mut world, ActorIndex(0), &reference));
        let activity = &mut world.framework.actors.get_mut(ActorIndex(0)).activity;
        activity.0 |= 9 << 16;
        assert!(!is_active(&mut world, ActorIndex(0), &reference));
        let activity = &mut world.framework.actors.get_mut(ActorIndex(0)).activity;
        activity.0 |= 1 << 13 | 1 << 12;
        assert!(is_active(&mut world, ActorIndex(0), &reference));
    }

    #[test]
    #[should_panic(expected = "a fixed marker has a marker")]
    fn an_actor_with_a_fixed_marker_needs_one() {
        let mut world = world(&[0]);
        let actor = world.framework.actors.get_mut(ActorIndex(0));
        actor.marker = None;
        actor.kind = Some(KindRef(1));
        actor.behaviour.0 |= 1 << 5;
        update(&mut world);
    }
}
