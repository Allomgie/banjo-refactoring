//! The pool of the actors' animation controllers (`core2/1EDDA60.c`,
//! `animation.md` C1 to C9, F1 to F11). Step K0-g1 ported the lookup by id
//! (`func_80104200`) and the acquisition (`func_80104268`); step K1 ports the
//! actor's controller (`func_80104248`, [`ActorAnimations::of_actor`]), the
//! acquisition and the release for an actor (`func_801042B8`,
//! [`acquire_animation`]; `func_80104328`, [`release_animation`]) and the
//! release of a handle (`func_801042D8`, [`release_controller`]), and the two
//! helpers the plan adds ([`with_controller`], F10, and [`update_animation`],
//! F11, the manager's per-frame call). The rest step ports the set-up and the
//! freeing of the pool ([`ActorAnimations::init`], `func_80104170`;
//! [`ActorAnimations::free`], `func_801041A0`); `func_801041C8` (the pool's
//! defragmentation) is dropped (D-20: the heap is Rust ownership, nothing
//! moves).
//!
//! - **\[E\]** The original's pool is a free list of controllers (the
//!   global `D_80136E70`); an actor holds the index of its slot
//!   ([`AnimationId`]). The port holds the pool as a
//!   [`FreeListPool`] of `Option<AnimationController>`: the element is an
//!   `Option` because the pool needs `Default` and a controller has none.
//!   A slot that is in use always holds `Some`; the original's lookup hands
//!   out the pointer of any slot, a free one too, and the port answers `None`
//!   for a free slot whose controller was taken out (the callers pass the ids
//!   they got from [`ActorAnimations::acquire`]).
//! - **\[A\]** The original reads and writes past the pool for an id beyond
//!   its capacity; the port panics.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::components::AnimationId;
use crate::actors::framework::world::{AnimationWorld, EngineWorld};
use bt_assets::anim::AnimationSettings;
use bt_core::collections::FreeListPool;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, ControllerTiming, controller::AnimationController};

/// The pool of the actors' animation controllers (T14 of the interface
/// plan). The state depends on the world's type (a controller evaluates
/// through the world), so it is not a field of `Framework`: it is reached
/// through `AnimationWorld` (R-generic).
///
/// The element is an `Option` because the pool needs `Default` and a
/// controller has none; a free slot holds `None`.
pub struct ActorAnimations<W: AnimationEvaluator> {
    /// The pool; `None` before `init` and after `free` (the original's NULL
    /// pointer, `D_80136E70`). The pool starts with room for 0x20
    /// controllers.
    pub pool: Option<FreeListPool<Option<AnimationController<W>>>>,
}

impl<W: AnimationEvaluator> Default for ActorAnimations<W> {
    /// No pool: the state before `init`.
    fn default() -> Self {
        ActorAnimations { pool: None }
    }
}

/// The slots the pool starts with (`func_80104170`).
const INITIAL_ROOM: i32 = 0x20;

/// The stop of a handle beyond the pool.
///
/// # Panics
///
/// If the handle names a slot the pool does not have ("animation handle N lies
/// beyond the pool"): the original reads behind its block.
fn check_in_pool(id: AnimationId, slots: usize) {
    assert!(
        usize::from(id.0.get()) < slots,
        "animation handle {} lies beyond the pool of {slots} slots",
        id.0.get()
    );
}

impl<W: AnimationEvaluator> ActorAnimations<W> {
    /// Makes the pool, with room for 0x20 controllers; the free chain starts
    /// at the first slot. A pool that exists is replaced (the original
    /// overwrites its pointer and leaves the old block). The original gives
    /// the pool the size of one controller (`func_8008B4F4`, not called
    /// here: the pool's slots are `Option<AnimationController>`).
    #[doc(alias = "func_80104170")]
    pub fn init(&mut self) {
        self.pool = Some(FreeListPool::new(INITIAL_ROOM));
    }

    /// Frees the pool: the pool is `None` again (the original's NULL
    /// pointer). The controllers of the slots in use are dropped without
    /// giving their pose slots back to the pose cache, as the original does
    /// (it frees the block, not the controllers); a pool that does not exist
    /// stays as it is (the original's `freelist_free` is then called with a
    /// NULL pointer, a case the manager does not produce: it frees what it
    /// made).
    #[doc(alias = "func_801041A0")]
    pub fn free(&mut self) {
        if let Some(pool) = self.pool.take() {
            pool.free();
        }
    }

    /// The controller of an id; `None` for no id (the handle 0) and for a
    /// slot that holds no controller.
    ///
    /// # Panics
    ///
    /// If there is an id and the pool does not exist, or the id lies beyond
    /// the pool (the original reads behind its block: a glitch candidate,
    /// DEVIATIONS §1).
    #[doc(alias = "func_80104200")]
    pub fn get(&self, id: Option<AnimationId>) -> Option<&AnimationController<W>> {
        let id = id?;
        let pool = self.pool.as_ref().expect("the animation pool exists");
        check_in_pool(id, pool.slots.len());
        pool.at(i32::from(id.0.get())).as_ref()
    }

    /// The controller of an id, to change it. As [`get`](Self::get).
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get).
    #[doc(alias = "func_80104200")]
    pub fn get_mut(&mut self, id: Option<AnimationId>) -> Option<&mut AnimationController<W>> {
        let id = id?;
        let pool = self.pool.as_mut().expect("the animation pool exists");
        check_in_pool(id, pool.slots.len());
        pool.at_mut(i32::from(id.0.get())).as_mut()
    }

    /// Takes a slot of the pool, makes a new controller in it
    /// ([`AnimationController::new`], which claims its pose slots from
    /// `cache`) and returns the slot's id. The original also hands the
    /// controller out; the caller reaches it through the id (O6).
    ///
    /// **\[A\]** The original's set-up (`func_8008B518`) does not set the
    /// callback's argument and the span flag of the controller's animation
    /// object: they keep the old bytes of the slot. The port's new controller
    /// has 0 and `false`; nothing reads either before a setter has written it
    /// (the oracle's adapter keeps the old bytes).
    ///
    /// # Panics
    ///
    /// If the pool does not exist (the original reads through the NULL
    /// pointer).
    #[doc(alias = "func_80104268")]
    pub fn acquire(&mut self, cache: &mut PoseCache, settings: &AnimationSettings) -> AnimationId {
        let pool = self.pool.as_mut().expect("the animation pool exists");
        let (index, slot) = pool.take_slot();
        *slot = Some(AnimationController::new(cache, settings));
        AnimationId::from_raw(index as u16).expect("a taken slot is never the head of the chain")
    }

    /// The actor's controller: the controller of the handle at actor +0x8C.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get).
    #[doc(alias = "func_80104248")]
    pub fn of_actor(&self, actor: &Actor) -> Option<&AnimationController<W>> {
        self.get(actor.animation)
    }

    /// The actor's controller, to change it. As [`of_actor`](Self::of_actor).
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get).
    #[doc(alias = "func_80104248")]
    pub fn of_actor_mut(&mut self, actor: &Actor) -> Option<&mut AnimationController<W>> {
        self.get_mut(actor.animation)
    }

    /// Takes the controller of an id out of its slot (the slot stays on its
    /// chain); the controller of a handle whose slot holds none, and no id,
    /// give `None`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get).
    fn take(&mut self, id: Option<AnimationId>) -> Option<AnimationController<W>> {
        let id = id?;
        let pool = self.pool.as_mut().expect("the animation pool exists");
        check_in_pool(id, pool.slots.len());
        pool.at_mut(i32::from(id.0.get())).take()
    }
}

/// Runs `call` with the controller of an id, the pose cache and the world:
/// the three come apart for the call, because a controller call that
/// evaluates needs the world as its evaluator while the controller and the
/// cache are inside it (F10, the plan's only place where a controller
/// leaves the pool). The controller and the cache go back before the result
/// is returned.
///
/// # Panics
///
/// If the id has no controller in its slot, or as
/// [`ActorAnimations::get`].
pub fn with_controller<W, R>(
    world: &mut W,
    id: AnimationId,
    call: impl FnOnce(&mut AnimationController<W>, &mut PoseCache, &mut W) -> R,
) -> R
where
    W: AnimationWorld + EngineWorld,
{
    let mut controller = world
        .animations_mut()
        .take(Some(id))
        .expect("the controller of the handle is in its slot");
    let mut cache = std::mem::take(world.pose_cache_mut());
    let result = call(&mut controller, &mut cache, world);
    *world.pose_cache_mut() = cache;
    *world
        .animations_mut()
        .pool
        .as_mut()
        .expect("the animation pool exists")
        .at_mut(i32::from(id.0.get())) = Some(controller);
    result
}

/// Gives the actor a controller: takes a slot of the pool, sets a new
/// controller up in it and stores its handle in the actor (+0x8C). The
/// caller reaches the controller through the actor ([`ActorAnimations::of_actor`]).
///
/// # Panics
///
/// If the pool does not exist ([`ActorAnimations::acquire`]).
#[doc(alias = "func_801042B8")]
pub fn acquire_animation<W>(world: &mut W, actor: ActorIndex)
where
    W: AnimationWorld + EngineWorld,
{
    let id = acquire_controller(world);
    world.actors_mut().get_mut(actor).animation = Some(id);
}

/// Takes a slot of the pool and sets a new controller up in it, with the
/// world's pose cache and animation settings (what `func_80104268` does for
/// both of its callers: the actor's acquisition and the shared animations').
/// Returns the slot's id.
///
/// # Panics
///
/// If the pool does not exist ([`ActorAnimations::acquire`]).
#[doc(alias = "func_80104268")]
pub(crate) fn acquire_controller<W>(world: &mut W) -> AnimationId
where
    W: AnimationWorld + EngineWorld,
{
    let settings = *world.animation_settings();
    let mut cache = std::mem::take(world.pose_cache_mut());
    let id = world.animations_mut().acquire(&mut cache, &settings);
    *world.pose_cache_mut() = cache;
    id
}

/// Releases the controller of a handle: gives its pose slots back, puts its
/// slot on the front of the free chain. No handle: nothing happens. The
/// caller clears its copy of the handle.
///
/// \[E\] The original makes the controller's pose slots free through the
/// controller's address; a slot of the pool that holds no controller is
/// not a case the callers produce (their handles come from
/// [`ActorAnimations::acquire`]), the port still puts it on the chain, as the
/// original does for every handle that is not 0.
///
/// # Panics
///
/// As [`ActorAnimations::get`].
#[doc(alias = "func_801042D8")]
pub fn release_controller<W>(world: &mut W, id: Option<AnimationId>)
where
    W: AnimationWorld + EngineWorld,
{
    let Some(handle) = id else { return };
    if let Some(controller) = world.animations_mut().take(id) {
        let mut cache = std::mem::take(world.pose_cache_mut());
        controller.free(&mut cache, world);
        *world.pose_cache_mut() = cache;
    }
    world
        .animations_mut()
        .pool
        .as_mut()
        .expect("the animation pool exists")
        .erase(i32::from(handle.0.get()));
}

/// Releases the actor's controller and clears the actor's handle. An actor
/// without a controller is left as it is.
///
/// # Panics
///
/// As [`ActorAnimations::get`].
#[doc(alias = "func_80104328")]
pub fn release_animation<W>(world: &mut W, actor: ActorIndex)
where
    W: AnimationWorld + EngineWorld,
{
    let id = world.actors().get(actor).animation;
    release_controller(world, id);
    if id.is_some() {
        world.actors_mut().get_mut(actor).animation = None;
    }
}

/// The per-frame update of the actor's controller (the manager's inline call
/// of `func_8008ADE4`, which the stage F bridge named `update_animation`):
/// the timer moves as the playback type says, in the controller's timing
/// mode. An actor without a controller is left as it is.
///
/// # Panics
///
/// If the actor's handle has no controller in its slot, or as
/// [`ActorAnimations::get`].
pub fn update_animation<W>(world: &mut W, actor: ActorIndex)
where
    W: AnimationWorld + EngineWorld + ControllerTiming,
{
    if let Some(id) = world.actors().get(actor).animation {
        with_controller(world, id, |controller, _, timing| controller.update(timing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    struct NoWorld;

    impl PoseBuffers for NoWorld {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for NoWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    #[test]
    fn there_is_no_pool_before_init() {
        let animations = ActorAnimations::<NoWorld>::default();
        assert!(animations.pool.is_none());
    }

    #[test]
    fn no_id_is_no_controller_even_without_a_pool() {
        let mut animations = ActorAnimations::<NoWorld>::default();
        assert!(animations.get(None).is_none());
        assert!(animations.get_mut(None).is_none());
    }

    #[test]
    #[should_panic(expected = "the animation pool exists")]
    fn an_id_without_a_pool_panics() {
        let animations = ActorAnimations::<NoWorld>::default();
        let _ = animations.get(AnimationId::from_raw(1));
    }

    #[test]
    fn acquiring_takes_the_slots_in_order_and_grows_the_pool_by_ten() {
        use bt_render::animation::pose_cache::PoseCache;
        let mut animations = ActorAnimations::<NoWorld> {
            pool: Some(FreeListPool::new(2)),
        };
        let mut cache = PoseCache::new();
        let settings = AnimationSettings::new(0);
        let ids: Vec<u16> = (0..3)
            .map(|_| animations.acquire(&mut cache, &settings).0.get())
            .collect();
        assert_eq!(ids, [1, 2, 3]);
        assert_eq!(animations.pool.as_ref().unwrap().capacity(), 13);
        for id in ids {
            assert!(animations.get(AnimationId::from_raw(id)).is_some());
        }
        assert!(animations.get_mut(AnimationId::from_raw(2)).is_some());
        assert!(animations.get(AnimationId::from_raw(4)).is_none());
    }

    #[test]
    #[should_panic(expected = "animation handle 4 lies beyond the pool of 4 slots")]
    fn the_handle_at_the_capacity_is_beyond_the_pool() {
        let animations = ActorAnimations::<NoWorld> {
            pool: Some(FreeListPool::new(3)),
        };
        let _ = animations.get(AnimationId::from_raw(4));
    }

    #[test]
    fn a_free_slot_has_no_controller() {
        let animations = ActorAnimations::<NoWorld> {
            pool: Some(FreeListPool::new(3)),
        };
        assert!(animations.get(AnimationId::from_raw(2)).is_none());
    }

    #[test]
    #[should_panic(expected = "animation handle 9 lies beyond the pool of 4 slots")]
    fn an_id_beyond_the_pool_panics() {
        let animations = ActorAnimations::<NoWorld> {
            pool: Some(FreeListPool::new(3)),
        };
        let _ = animations.get(AnimationId::from_raw(9));
    }

    #[test]
    fn init_makes_a_pool_of_thirty_three_slots_chained_in_order() {
        let mut animations = ActorAnimations::<NoWorld>::default();
        animations.init();
        let pool = animations.pool.as_ref().expect("the pool exists");
        assert_eq!(pool.slots.len(), 0x21);
        assert_eq!(pool.slots[0].next_free, 1);
        assert_eq!(pool.slots[1].next_free, 2);
        assert_eq!(pool.slots[0x20].next_free, 0);
        assert!(pool.slots.iter().skip(1).all(|slot| slot.value.is_none()));
    }

    #[test]
    fn init_replaces_a_pool_that_exists() {
        let mut animations = ActorAnimations::<NoWorld> {
            pool: Some(FreeListPool::new(3)),
        };
        animations.init();
        assert_eq!(animations.pool.as_ref().unwrap().slots.len(), 0x21);
    }

    #[test]
    fn free_leaves_no_pool_and_drops_the_controllers_without_releasing_them() {
        use bt_render::animation::pose_cache::PoseCache;
        let mut animations = ActorAnimations::<NoWorld>::default();
        animations.init();
        let mut cache = PoseCache::new();
        let settings = AnimationSettings::new(0);
        let id = animations.acquire(&mut cache, &settings);
        assert!(animations.get(Some(id)).is_some());
        let cache_before = cache.clone();
        animations.free();
        assert!(animations.pool.is_none());
        assert_eq!(cache, cache_before, "the pose slots are not given back");
        // A second free of no pool is a no-op.
        animations.free();
        assert!(animations.pool.is_none());
    }
}
