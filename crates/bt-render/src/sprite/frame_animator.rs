//! The looping sprite frame animators (`core2/1EC2350.c`, the animator part:
//! the 14 functions the mapping gives to `bt_render::sprite`; the audio
//! wave cache of the same TU is `bt_assets::sound`).
//!
//! # What the original does
//!
//! An animator drives the frame of a sprite (the pause menu's button and
//! joystick icons) along a curve. It is an element of a pool of 0x50 bytes
//! per element (`D_8012D680`, a free list of the game's heap that is created
//! with the first animator and freed with the last): the sprite's frame
//! count, the number of keys of the curve, the phase from 0 to 1, the
//! duration of one loop in seconds, the curve's value at the phase, and up to
//! eight keys (a position and a value each). Each frame
//! [`FrameAnimators::advance_all`] adds the frame's time divided by the
//! duration to the phase, keeps its fraction and evaluates the curve;
//! [`FrameAnimators::frame`] turns the value into a frame index.
//! A new animator starts with a curve of two keys that the game's data holds
//! (`D_80123500`, ROM content, an argument of the functions that need it), a
//! duration of 1 and a phase of 0.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E8A60` | [`FrameAnimators::initialise`] (empty) |
//! | `func_800E8A68` | [`FrameAnimators::advance_all`] |
//! | `func_800E8B04` | [`FrameAnimators::free`] |
//! | `func_800E8B3C` | [`FrameAnimators::defragment`] |
//! | `func_800E8B74` | [`FrameAnimators::create`] |
//! | `func_800E8C08` | [`FrameAnimators::destroy`] |
//! | `func_800E8C58` | [`FrameAnimators::frame`] |
//! | `func_800E8CB0` | [`FrameAnimators::animator`] |
//! | `func_800E8CDC` | [`FrameAnimators::reset`] |
//! | `func_800E8D28` | [`FrameAnimators::set_duration`] |
//! | `func_800E8D5C` | [`FrameAnimators::set_keys`] |
//! | `func_800E8DB0` | [`FrameAnimators::set_frame_count`] |
//! | `func_800E8DE4` | [`FrameAnimator::advance`] |
//! | `func_800E8E3C` | [`FrameAnimator::evaluate`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012D680` | [`FrameAnimators::pool`] |
//!
//! # Equivalence decisions
//!
//! * **The pool is a `FreeListPool<FrameAnimator>`** (`bt_core::collections`),
//!   owned by [`FrameAnimators`]; `None` is the original's NULL. The pool
//!   starts with two slots and grows by ten when it is full
//!   ([`bt_core::collections::FREE_LIST_GROWTH`]).
//! * **The defragmentation is dropped** (D-20): `func_800E8B3C` only moves the
//!   pool's block, so [`FrameAnimators::defragment`] does nothing. It is
//!   not compared with the original (the runner does not serve the
//!   defragmenting heap).
//! * **K&R functions.** `func_800E8CDC`, `func_800E8D28`, `func_800E8D5C`,
//!   `func_800E8DB0`, `func_800E8C08`, `func_800E8C58`, `func_800E8E3C` take
//!   their id as a `u8` or an address; the port passes the id as `u8` and the
//!   animator as a reference. `func_800E8B04` and `func_800E8CB0` and
//!   `func_800E8DE4` are declared `int` and return nothing; `func_800E8CB0`
//!   returns the animator's address, which the port's `animator` gives as a
//!   reference.
//! * **The time of a frame** (`func_800D8FF8`) is an argument of
//!   [`FrameAnimators::advance_all`]; the original asks for it first, also
//!   with no pool.
//! * **The sprite's frame count** comes from the first halfword of the sprite
//!   asset, which the cache hands out ([`SpriteAssets::asset`]); a sprite id of
//!   0 zeroes the element instead. A sprite the cache cannot load is a read at
//!   address 0 in the original; the port panics.
//! * **An index that is not an animator** reads a slot of the pool that is
//!   free (the original does not check): the port panics only outside the
//!   pool. More than eight keys write past the element: the port panics (G,
//!   latent, the callers pass two).
//! * **The link of a free slot** overlays the first halfword of its element
//!   (the frame count) in the original; the pool keeps it apart and the oracle
//!   compares the bytes.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/sprite.md`.

use bt_core::collections::FreeListPool;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;

use super::SpriteAssets;

/// The keys of an animator's curve (the element has room for eight).
pub const KEY_CAPACITY: usize = 8;

/// The slots a new pool has, the head included (`freelist_new(0x50, 2)`).
pub const INITIAL_ELEMENTS: i32 = 2;

/// The number of keys of the curve a new animator gets.
pub const DEFAULT_KEY_COUNT: usize = 2;

/// One key of an animator's curve: a phase and a value.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationKey {
    /// The phase, from 0 to 1.
    pub x: f32,
    /// The curve's value there.
    pub y: f32,
}

/// One animator (an element of the pool, 0x50 bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FrameAnimator {
    /// The number of frames of the sprite (+0).
    pub frame_count: i16,
    /// The number of keys in use (+2).
    pub key_count: i16,
    /// The phase of the loop, from 0 to 1 (+4).
    pub phase: f32,
    /// The duration of one loop in seconds (+8).
    pub duration: f32,
    /// The curve's value at the phase (+0xC).
    pub value: f32,
    /// The keys of the curve (+0x10).
    pub keys: [AnimationKey; KEY_CAPACITY],
}

impl FrameAnimator {
    /// Adds the frame's time over the duration to the phase, keeps the
    /// phase's fraction and evaluates the curve (`func_800E8DE4`).
    ///
    /// # Panics
    ///
    /// As [`FrameAnimator::evaluate`]; and where the console stops in the
    /// conversion of the phase (R-4.5b).
    #[doc(alias = "func_800E8DE4")]
    pub fn advance(&mut self, delta_time: f32) {
        let step = delta_time / self.duration;
        self.phase += step;
        self.phase -= truncate_to_i32(self.phase) as f32;
        self.evaluate();
    }

    /// Evaluates the curve at the phase into the value (`func_800E8E3C`).
    ///
    /// # Panics
    ///
    /// If the animator has no key, or more than eight (the original reads
    /// before the table, or past the element).
    #[doc(alias = "func_800E8E3C")]
    pub fn evaluate(&mut self) {
        let points: Vec<CurvePoint> = self.keys[..usize::try_from(self.key_count)
            .ok()
            .filter(|count| (1..=KEY_CAPACITY).contains(count))
            .expect("the animator has one to eight keys")]
            .iter()
            .map(|key| CurvePoint::new(key.x, key.y))
            .collect();
        self.value = evaluate(&points, self.phase);
    }
}

/// The pool of animators (`D_8012D680`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FrameAnimators {
    /// The pool; `None` until the first animator and after the last.
    pub pool: Option<FreeListPool<FrameAnimator>>,
}

impl FrameAnimators {
    /// No pool.
    pub const fn new() -> FrameAnimators {
        FrameAnimators { pool: None }
    }

    /// The initialisation hook of the map set-up: empty in the original
    /// (`func_800E8A60`).
    #[doc(alias = "func_800E8A60")]
    pub fn initialise(&mut self) {}

    /// Advances every live animator by the frame's time (`func_800E8A68`);
    /// the animators are the slots 1 up to the capacity that are not on the
    /// chain of free slots.
    ///
    /// # Panics
    ///
    /// As [`FrameAnimator::advance`].
    #[doc(alias = "func_800E8A68")]
    pub fn advance_all(&mut self, delta_time: f32) {
        let Some(pool) = &mut self.pool else {
            return;
        };
        if pool.capacity() >= 2 {
            let mut id = 1;
            loop {
                if pool.is_element_alive(id) {
                    pool.slots[id as usize].value.advance(delta_time);
                }
                id += 1;
                if id >= i32::from(pool.capacity()) {
                    break;
                }
            }
        }
    }

    /// Frees the pool (`func_800E8B04`).
    #[doc(alias = "func_800E8B04")]
    pub fn free(&mut self) {
        self.pool = None;
    }

    /// Defragments the pool's block (`func_800E8B3C`): nothing, since there is
    /// no defragmenting heap (D-20).
    #[doc(alias = "func_800E8B3C")]
    pub fn defragment(&mut self) {}

    /// Creates an animator for `sprite_id` and returns its id
    /// (`func_800E8B74`): the pool is created with the first one; the
    /// animator's frame count is the sprite's, or the element is zeroed for a
    /// sprite id of 0; then it is reset to the default curve
    /// (`default_keys`: `D_80123500`).
    ///
    /// # Panics
    ///
    /// If the cache cannot load the sprite, or it is shorter than two bytes.
    #[doc(alias = "func_800E8B74")]
    pub fn create(
        &mut self,
        assets: &mut impl SpriteAssets,
        default_keys: &[AnimationKey; DEFAULT_KEY_COUNT],
        sprite_id: u32,
    ) -> u8 {
        let pool = self
            .pool
            .get_or_insert_with(|| FreeListPool::new(INITIAL_ELEMENTS));
        let (id, animator) = pool.take_slot();
        if sprite_id != 0 {
            let asset = assets
                .asset(sprite_id as i32)
                .expect("the sprite is loaded: the original reads at address 0");
            let bytes = asset.bytes();
            animator.frame_count = i16::from_be_bytes([bytes[0], bytes[1]]);
        } else {
            *animator = FrameAnimator::default();
        }
        self.reset(id as u8, default_keys);
        id as u8
    }

    /// Takes the animator `id` out of the pool (`func_800E8C08`); the pool is
    /// freed with the last one. Returns the freed pool, as it was when the
    /// original freed its block (the erase has written its link): callers
    /// ignore it; the oracle compares the block's bytes.
    #[doc(alias = "func_800E8C08")]
    pub fn destroy(&mut self, id: u8) -> Option<FreeListPool<FrameAnimator>> {
        let pool = self
            .pool
            .as_mut()
            .expect("there is a pool: the original reads NULL");
        pool.erase(i32::from(id));
        if pool.used_count() == 0 {
            self.pool.take()
        } else {
            None
        }
    }

    /// The animator `id` (`func_800E8CB0`).
    ///
    /// # Panics
    ///
    /// If there is no pool or the id is not a slot of it.
    #[doc(alias = "func_800E8CB0")]
    pub fn animator(&mut self, id: u8) -> &mut FrameAnimator {
        let pool = self
            .pool
            .as_mut()
            .expect("there is a pool: the original reads NULL");
        &mut pool.slots[usize::from(id)].value
    }

    /// The frame of the sprite the animator shows: its value times the frame
    /// count, truncated, and at most the last frame (`func_800E8C58`).
    #[doc(alias = "func_800E8C58")]
    pub fn frame(&mut self, id: u8) -> i32 {
        let animator = self.animator(id);
        let frame_count = i32::from(animator.frame_count);
        let mut frame = truncate_to_i32(animator.value * frame_count as f32);
        if frame >= frame_count {
            frame = frame_count - 1;
        }
        frame
    }

    /// Starts the animator over: phase 0, duration 1 and the default curve
    /// (`func_800E8CDC`).
    #[doc(alias = "func_800E8CDC")]
    pub fn reset(&mut self, id: u8, default_keys: &[AnimationKey; DEFAULT_KEY_COUNT]) {
        self.animator(id).phase = 0.0;
        self.set_duration(id, 1.0);
        self.set_keys(id, default_keys);
    }

    /// Sets the duration of a loop in seconds (`func_800E8D28`).
    #[doc(alias = "func_800E8D28")]
    pub fn set_duration(&mut self, id: u8, duration: f32) {
        self.animator(id).duration = duration;
    }

    /// Sets the curve's keys and evaluates it (`func_800E8D5C`).
    ///
    /// # Panics
    ///
    /// For more than eight keys (the original writes past the element), and
    /// as [`FrameAnimator::evaluate`].
    #[doc(alias = "func_800E8D5C")]
    pub fn set_keys(&mut self, id: u8, keys: &[AnimationKey]) {
        assert!(
            keys.len() <= KEY_CAPACITY,
            "more keys than an animator holds"
        );
        let animator = self.animator(id);
        animator.key_count = keys.len() as i16;
        animator.keys[..keys.len()].copy_from_slice(keys);
        animator.evaluate();
    }

    /// Sets the sprite's frame count, the low 16 bits (`func_800E8DB0`).
    #[doc(alias = "func_800E8DB0")]
    pub fn set_frame_count(&mut self, id: u8, frame_count: i32) {
        self.animator(id).frame_count = frame_count as i16;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_assets::cache::AssetData;

    struct Sprites;

    impl SpriteAssets for Sprites {
        fn asset(&mut self, _id: i32) -> Option<AssetData> {
            Some(AssetData::from_vec(vec![0, 6, 0, 0]))
        }

        fn is_cached(&mut self, _id: i32) -> bool {
            true
        }
    }

    const KEYS: [AnimationKey; 2] = [
        AnimationKey { x: 0.0, y: 0.0 },
        AnimationKey { x: 1.0, y: 1.0 },
    ];

    #[test]
    fn an_animator_loops_along_its_curve_and_shows_a_frame() {
        let mut animators = FrameAnimators::new();
        let id = animators.create(&mut Sprites, &KEYS, 0xB59);
        assert_eq!(id, 1);
        assert_eq!(animators.animator(id).frame_count, 6);
        animators.set_duration(id, 2.0);
        animators.advance_all(1.0);
        assert_eq!(animators.animator(id).phase, 0.5);
        assert_eq!(animators.frame(id), 3);
        animators.advance_all(1.5);
        // 0.5 + 0.75 = 1.25: the fraction is kept.
        assert_eq!(animators.animator(id).phase, 0.25);
        // The value 1.0 is the last frame, not the one after.
        animators.animator(id).value = 1.0;
        assert_eq!(animators.frame(id), 5);
    }

    #[test]
    fn the_pool_lives_from_the_first_animator_to_the_last() {
        let mut animators = FrameAnimators::new();
        animators.advance_all(1.0);
        assert!(animators.pool.is_none());
        let a = animators.create(&mut Sprites, &KEYS, 0);
        let b = animators.create(&mut Sprites, &KEYS, 0);
        let c = animators.create(&mut Sprites, &KEYS, 0);
        assert_eq!((a, b, c), (1, 2, 3));
        // The pool had three slots and grew by ten.
        assert_eq!(animators.pool.as_ref().map(|p| p.capacity()), Some(13));
        animators.destroy(b);
        animators.destroy(a);
        animators.destroy(c);
        assert!(animators.pool.is_none());
    }
}
