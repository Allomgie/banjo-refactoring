//! The pool of the actors' animation controllers (`core2/1EDDA60.c`,
//! `animation.md` C1 to C9, F1 to F11). Step K0-g1 ports the lookup by id
//! (`func_80104200`) and the acquisition (`func_80104268`); the rest of the
//! pool (its set-up, free and release, `func_80104170`, `func_801041A0`,
//! `func_801042D8`, `func_80104328`, the actor's controller
//! `func_80104248`, `func_801042B8`) belongs to later steps.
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

use crate::actors::framework::components::AnimationId;
use bt_assets::anim::AnimationSettings;
use bt_core::collections::FreeListPool;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, controller::AnimationController};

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
}
