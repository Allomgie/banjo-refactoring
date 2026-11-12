//! The weather dispatcher: the two weather overlays (falling leaves, rain)
//! and the falling weather of the core, driven together.
//!
//! Ported from `core2/1E8F430.c` (decomp `dd255b2`): the 11 functions of its
//! last part (`func_800B7BB0` to `func_800B7E38`). The rest of the file is
//! the screen text printer (`bt_render::sprite`) and the slot functions of
//! the shared emitters ([`SharedEmitterCache`](super::shared_emitters)).
//!
//! # What the original does
//!
//! Two words hold the handles of the overlays' effect instances
//! (`D_801282B0` for the leaves, `D_801282B4` for the rain). Their entry
//! points are called through the overlay loader (`_fxleaves_entrypoint_N`,
//! `_fxrain_entrypoint_N`); the dispatcher creates an instance on demand,
//! forwards the frame's update and draw, starts and stops the effects and
//! frees them. The falling weather of the core ([`FallingWeather`]) is
//! driven along with them. The weather zones (`overlays/ch/weather.c`) choose
//! which effect runs; the world's tick updates, the frame's drawing draws.
//!
//! # Shape of the port
//!
//! | Original | Rust |
//! |---|---|
//! | `D_801282B0` | [`WeatherEffects::leaves`] |
//! | `D_801282B4` | [`WeatherEffects::rain`] |
//! | `D_80127128` and after | [`WeatherEffects::falling`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B7BB0` | [`WeatherEffects::draw`] |
//! | `func_800B7C10` | [`WeatherEffects::ensure_leaves`] |
//! | `func_800B7C54` | [`WeatherEffects::ensure_rain`] |
//! | `func_800B7C98` | [`WeatherEffects::rain_handle`] |
//! | `func_800B7CA4` | [`WeatherEffects::allocate_falling`] |
//! | `func_800B7CC4` | [`WeatherEffects::free`] |
//! | `func_800B7D14` | [`WeatherEffects::forget_handles`] |
//! | `func_800B7D28` | [`WeatherEffects::start`] |
//! | `func_800B7D78` | [`WeatherEffects::stop`] |
//! | `func_800B7DC8` | [`WeatherEffects::clear`] |
//! | `func_800B7E38` | [`WeatherEffects::update`] |
//!
//! The overlays are [`WeatherOverlays`]; their entry points are its methods,
//! named after what they do. The overlays themselves are the submodules
//! [`leaves`] (`overlays/fx/leaves.c`) and [`rain`] (`overlays/fx/rain.c`).
//! Their functions work on the instance as `self`; the glue between a handle
//! and an instance (the overlay loader) is part of neither. The vector both
//! keep their elements in is [`SlotVector`].
//!
//! # Equivalence decisions
//!
//! - **The names of the draw and the update.** The decomp names
//!   `func_800B7BB0` an update and `func_800B7E38` a draw, with a comment
//!   "Draw the weather effects" on the latter. They are the other way round:
//!   `func_800B7BB0` is called from the frame's drawing
//!   (`core2/1EC3810.c`) and calls the draws of the overlays
//!   (`_fxleaves_entrypoint_1`, `_fxrain_entrypoint_1`) and
//!   [`FallingWeather::draw`]; `func_800B7E38` is called from the world's
//!   tick and calls their updates (category D of the report).
//! - **Handles.** The original keeps the overlay's pointer as an `s32`, 0
//!   for none. The port's [`EffectHandle`] is a nonzero word; a creation
//!   that returns 0 leaves the effect without a handle, as in the original.
//! - **Freeing** (`func_800B7CC4`) frees the instances but leaves the handles
//!   in the words, which stay stale until the owner replaces or forgets them
//!   (`func_800B7D14`); the port keeps them likewise.
//! - **Return values.** `func_800B7CC4`, `func_800B7D28` and `func_800B7D78`
//!   are declared `s32` without a `return`; no caller reads a value, so the
//!   ports return nothing.
//! - **Frame buffers** for the drawing come from
//!   [`WeatherEnvironment::frame_buffers`], as the original asks for them.

use std::num::NonZeroU32;

pub mod leaves;
pub mod rain;

use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;

use super::falling_weather::{FallingWeather, WeatherEnvironment};

/// The most leaves the overlay's instance is created for.
pub const LEAVES_CAPACITY: i32 = 0x32;

/// The most raindrops the overlay's instance is created for.
pub const RAIN_CAPACITY: i32 = 0x1E;

/// The handle of an instance of a weather overlay (the original keeps the
/// instance's address, which is never 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectHandle(NonZeroU32);

impl EffectHandle {
    /// The handle a word of the original holds; `None` for 0.
    pub const fn new(raw: u32) -> Option<EffectHandle> {
        match NonZeroU32::new(raw) {
            Some(raw) => Some(EffectHandle(raw)),
            None => None,
        }
    }

    /// The word the original holds.
    pub const fn raw(self) -> u32 {
        self.0.get()
    }
}

/// The entry points of the two weather overlays (`overlays/fx/leaves.c` and
/// `overlays/fx/rain.c`, layer C). Each takes the handle of an instance; the
/// original reaches them through the overlay loader.
pub trait WeatherOverlays {
    /// Creates a leaves instance for up to `capacity` leaves:
    /// `_fxleaves_entrypoint_4`. `None` stands for the handle 0.
    fn leaves_create(&mut self, capacity: i32) -> Option<EffectHandle>;
    /// Removes the leaves: `_fxleaves_entrypoint_0`.
    fn leaves_clear(&mut self, handle: EffectHandle);
    /// Draws the leaves: `_fxleaves_entrypoint_1`.
    fn leaves_draw(&mut self, handle: EffectHandle);
    /// Frees the instance: `_fxleaves_entrypoint_3`.
    fn leaves_free(&mut self, handle: EffectHandle);
    /// Starts spawning leaves: `_fxleaves_entrypoint_5`.
    fn leaves_start(&mut self, handle: EffectHandle);
    /// Stops spawning leaves: `_fxleaves_entrypoint_6`.
    fn leaves_stop(&mut self, handle: EffectHandle);
    /// Updates the leaves: `_fxleaves_entrypoint_7`.
    fn leaves_update(&mut self, handle: EffectHandle);

    /// Creates a rain instance for up to `capacity` drops:
    /// `_fxrain_entrypoint_5`. `None` stands for the handle 0.
    fn rain_create(&mut self, capacity: i32) -> Option<EffectHandle>;
    /// Removes the drops: `_fxrain_entrypoint_0`.
    fn rain_clear(&mut self, handle: EffectHandle);
    /// Draws the rain: `_fxrain_entrypoint_1`.
    fn rain_draw(&mut self, handle: EffectHandle);
    /// Frees the instance: `_fxrain_entrypoint_4`.
    fn rain_free(&mut self, handle: EffectHandle);
    /// Starts the rain: `_fxrain_entrypoint_7`.
    fn rain_start(&mut self, handle: EffectHandle);
    /// Stops the rain: `_fxrain_entrypoint_8`.
    fn rain_stop(&mut self, handle: EffectHandle);
    /// Updates the rain: `_fxrain_entrypoint_9`.
    fn rain_update(&mut self, handle: EffectHandle);
}

/// Everything the dispatcher asks of the game.
pub trait WeatherServices: WeatherEnvironment + WeatherOverlays {}

impl<T: WeatherEnvironment + WeatherOverlays> WeatherServices for T {}

/// The weather: the two overlay effects and the falling weather of the core.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherEffects {
    /// The leaves instance (`D_801282B0`).
    pub leaves: Option<EffectHandle>,
    /// The rain instance (`D_801282B4`).
    pub rain: Option<EffectHandle>,
    /// The falling weather of the core (`D_80127128` and after).
    pub falling: FallingWeather,
}

impl WeatherEffects {
    /// Draws the weather effects (`func_800B7BB0`): the leaves, the rain, and
    /// the falling weather if it has an emitter.
    ///
    /// # Panics
    ///
    /// As [`FallingWeather::draw`].
    #[doc(alias = "func_800B7BB0")]
    pub fn draw(&mut self, env: &mut impl WeatherServices, stack: &mut MatrixStack) {
        if let Some(handle) = self.leaves {
            env.leaves_draw(handle);
        }
        if let Some(handle) = self.rain {
            env.rain_draw(handle);
        }
        if self.falling.emitter.is_some() {
            self.falling.draw(env, stack);
        }
    }

    /// The leaves handle, creating the instance first if there is none
    /// (`func_800B7C10`).
    #[doc(alias = "func_800B7C10")]
    pub fn ensure_leaves(&mut self, overlays: &mut impl WeatherOverlays) -> Option<EffectHandle> {
        if self.leaves.is_none() {
            self.leaves = overlays.leaves_create(LEAVES_CAPACITY);
        }
        self.leaves
    }

    /// The rain handle, creating the instance first if there is none
    /// (`func_800B7C54`).
    #[doc(alias = "func_800B7C54")]
    pub fn ensure_rain(&mut self, overlays: &mut impl WeatherOverlays) -> Option<EffectHandle> {
        if self.rain.is_none() {
            self.rain = overlays.rain_create(RAIN_CAPACITY);
        }
        self.rain
    }

    /// The rain handle, without creating it (`func_800B7C98`).
    #[doc(alias = "func_800B7C98")]
    pub fn rain_handle(&self) -> Option<EffectHandle> {
        self.rain
    }

    /// Allocates the falling weather's emitter (`func_800B7CA4`).
    #[doc(alias = "func_800B7CA4")]
    pub fn allocate_falling(&mut self) {
        self.falling.allocate();
    }

    /// Frees the overlays' instances and the falling weather's emitter
    /// (`func_800B7CC4`); the handles stay.
    #[doc(alias = "func_800B7CC4")]
    pub fn free(&mut self, overlays: &mut impl WeatherOverlays) {
        if let Some(handle) = self.leaves {
            overlays.leaves_free(handle);
        }
        if let Some(handle) = self.rain {
            overlays.rain_free(handle);
        }
        self.falling.free();
    }

    /// Forgets both handles without freeing anything (`func_800B7D14`).
    #[doc(alias = "func_800B7D14")]
    pub fn forget_handles(&mut self) {
        self.leaves = None;
        self.rain = None;
    }

    /// Starts all three effects (`func_800B7D28`).
    #[doc(alias = "func_800B7D28")]
    pub fn start(&mut self, overlays: &mut impl WeatherOverlays) {
        if let Some(handle) = self.leaves {
            overlays.leaves_start(handle);
        }
        if let Some(handle) = self.rain {
            overlays.rain_start(handle);
        }
        self.falling.start_spawning();
    }

    /// Stops all three effects from spawning (`func_800B7D78`).
    #[doc(alias = "func_800B7D78")]
    pub fn stop(&mut self, overlays: &mut impl WeatherOverlays) {
        if let Some(handle) = self.leaves {
            overlays.leaves_stop(handle);
        }
        if let Some(handle) = self.rain {
            overlays.rain_stop(handle);
        }
        self.falling.stop_spawning();
    }

    /// Removes the particles of all three effects and stops them spawning
    /// (`func_800B7DC8`).
    #[doc(alias = "func_800B7DC8")]
    pub fn clear(&mut self, overlays: &mut impl WeatherOverlays) {
        if let Some(handle) = self.leaves {
            overlays.leaves_clear(handle);
            overlays.leaves_stop(handle);
        }
        if let Some(handle) = self.rain {
            overlays.rain_clear(handle);
            overlays.rain_stop(handle);
        }
        self.falling.clear_particles();
        self.falling.stop_spawning();
    }

    /// Updates the weather effects (`func_800B7E38`): the leaves, the rain,
    /// and the falling weather if it has an emitter.
    ///
    /// `frames` is the frame counter and `delta` the time step.
    ///
    /// # Panics
    ///
    /// As [`FallingWeather::update`].
    #[doc(alias = "func_800B7E38")]
    pub fn update(
        &mut self,
        env: &mut impl WeatherServices,
        rng: &mut Rng,
        frames: i32,
        delta: f32,
    ) {
        if let Some(handle) = self.leaves {
            env.leaves_update(handle);
        }
        if let Some(handle) = self.rain {
            env.rain_update(handle);
        }
        if self.falling.emitter.is_some() {
            self.falling.update(env, rng, frames, delta);
        }
    }
}

/// A vector of `core2/vector.c` in its block of slots, as the two overlays
/// use it: the first [`len`](SlotVector::len) slots are the live elements and
/// the others keep what they held.
///
/// `core2/vector.c` is replaced by the standard library elsewhere, but for
/// the leaves and the rain the bytes of a slot past the live count are
/// behaviour (see the equivalence decisions of [`leaves`]): a [`SlotVector`]
/// keeps every slot of the block, and its [`erase`](SlotVector::erase) moves
/// the following slots down and leaves the old last slot as it was, as
/// `vector_erase` does.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotVector<T> {
    slots: Vec<T>,
    len: usize,
}

impl<T: Copy + Default> SlotVector<T> {
    /// A new, empty vector with room for `capacity` elements (`vector_new`),
    /// its block zeroed.
    pub fn new(capacity: usize) -> SlotVector<T> {
        SlotVector {
            slots: vec![T::default(); capacity],
            len: 0,
        }
    }
}

impl<T: Copy> SlotVector<T> {
    /// A vector over the given block with `len` live elements.
    ///
    /// # Panics
    ///
    /// If `len` is past the block.
    pub fn from_slots(slots: Vec<T>, len: usize) -> SlotVector<T> {
        assert!(len <= slots.len(), "more live elements than slots");
        SlotVector { slots, len }
    }

    /// The number of live elements (`vector_size`).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether no element is live.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The number of slots of the block.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// The live elements.
    pub fn live(&self) -> &[T] {
        &self.slots[..self.len]
    }

    /// The live elements, mutable.
    pub fn live_mut(&mut self) -> &mut [T] {
        &mut self.slots[..self.len]
    }

    /// All slots of the block, live or not.
    pub fn slots(&self) -> &[T] {
        &self.slots
    }

    /// Makes the vector empty and keeps the block (`vector_clear`).
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Adds an element at the end and returns its slot, which holds what the
    /// slot held before (`vector_push_back`).
    ///
    /// # Panics
    ///
    /// If the vector is full: the original would reallocate the block.
    pub fn push_back(&mut self) -> &mut T {
        assert!(
            self.len < self.slots.len(),
            "the vector is full: its growth is not ported"
        );
        self.len += 1;
        &mut self.slots[self.len - 1]
    }

    /// Removes the element at `index`: the elements after it move down one
    /// slot and the old last slot is left as it was (`vector_erase`).
    ///
    /// # Panics
    ///
    /// If `index` is not a live element.
    pub fn erase(&mut self, index: usize) {
        assert!(index < self.len, "erase of an element that is not live");
        self.slots.copy_within(index + 1..self.len, index);
        self.len -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::arena::{Arena, FrameBuffers};
    use crate::gfx::display_list::DisplayList;
    use crate::gfx::matrix::FixedPointMatrix;
    use crate::particles::falling_weather::Spawning;
    use bt_assets::cache::AssetData;
    use bt_assets::model::N64Vertex;
    use bt_core::math::vec3::Vec3;

    /// Records the calls of the overlays and of the falling weather's environment.
    struct Recorder {
        calls: Vec<String>,
        created: Option<EffectHandle>,
        held_back: bool,
        list: DisplayList,
        matrices: Arena<FixedPointMatrix>,
        vertices: Arena<N64Vertex>,
    }

    fn recorder() -> Recorder {
        Recorder {
            calls: Vec::new(),
            created: EffectHandle::new(7),
            held_back: false,
            list: DisplayList::new(),
            matrices: Arena::with_capacity(4),
            vertices: Arena::with_capacity(0),
        }
    }

    impl WeatherEnvironment for Recorder {
        fn particles_held_back(&mut self) -> bool {
            self.calls.push("held back?".into());
            self.held_back
        }
        fn focus_position(&mut self) -> Vec3 {
            Vec3::ZERO
        }
        fn camera_yaw(&mut self) -> f32 {
            0.0
        }
        fn point_is_below_top_plane(&mut self, _: f32, _: f32, _: f32) -> bool {
            false
        }
        fn sphere_is_visible(&mut self, _: &Vec3, _: f32) -> bool {
            false
        }
        fn camera_position_and_rotation(&mut self) -> (Vec3, Vec3) {
            (Vec3::ZERO, Vec3::ZERO)
        }
        fn model_asset(&mut self) -> AssetData {
            AssetData::from_vec(vec![0; 0x200])
        }
        fn frame_buffers(&mut self) -> FrameBuffers<'_> {
            FrameBuffers {
                display_list: &mut self.list,
                matrices: &mut self.matrices,
                vertices: &mut self.vertices,
            }
        }
    }

    macro_rules! record {
        ($($method:ident => $name:literal),* $(,)?) => {
            $(fn $method(&mut self, handle: EffectHandle) {
                self.calls.push(format!("{} {}", $name, handle.raw()));
            })*
        };
    }

    impl WeatherOverlays for Recorder {
        fn leaves_create(&mut self, capacity: i32) -> Option<EffectHandle> {
            self.calls.push(format!("leaves create {capacity}"));
            self.created
        }
        fn rain_create(&mut self, capacity: i32) -> Option<EffectHandle> {
            self.calls.push(format!("rain create {capacity}"));
            self.created
        }
        record! {
            leaves_clear => "leaves clear",
            leaves_draw => "leaves draw",
            leaves_free => "leaves free",
            leaves_start => "leaves start",
            leaves_stop => "leaves stop",
            leaves_update => "leaves update",
            rain_clear => "rain clear",
            rain_draw => "rain draw",
            rain_free => "rain free",
            rain_start => "rain start",
            rain_stop => "rain stop",
            rain_update => "rain update",
        }
    }

    fn handles() -> WeatherEffects {
        WeatherEffects {
            leaves: EffectHandle::new(1),
            rain: EffectHandle::new(2),
            falling: FallingWeather::default(),
        }
    }

    #[test]
    fn a_handle_is_a_nonzero_word() {
        assert_eq!(EffectHandle::new(0), None);
        assert_eq!(EffectHandle::new(0xFFFF_FFFF).unwrap().raw(), 0xFFFF_FFFF);
    }

    #[test]
    fn an_instance_is_created_once_with_its_capacity() {
        let mut effects = WeatherEffects::default();
        let mut env = recorder();
        assert_eq!(effects.ensure_leaves(&mut env), EffectHandle::new(7));
        assert_eq!(effects.ensure_leaves(&mut env), EffectHandle::new(7));
        assert_eq!(effects.ensure_rain(&mut env), EffectHandle::new(7));
        assert_eq!(effects.ensure_rain(&mut env), EffectHandle::new(7));
        assert_eq!(env.calls, ["leaves create 50", "rain create 30"]);
        assert_eq!(effects.rain_handle(), EffectHandle::new(7));
    }

    #[test]
    fn a_creation_that_returns_nothing_is_tried_again() {
        let mut effects = WeatherEffects::default();
        let mut env = recorder();
        env.created = None;
        assert_eq!(effects.ensure_rain(&mut env), None);
        assert_eq!(effects.ensure_rain(&mut env), None);
        assert_eq!(env.calls, ["rain create 30", "rain create 30"]);
    }

    #[test]
    fn freeing_keeps_the_handles_and_forgetting_drops_them() {
        let mut effects = handles();
        effects.allocate_falling();
        let mut env = recorder();
        effects.free(&mut env);
        assert_eq!(env.calls, ["leaves free 1", "rain free 2"]);
        assert!(effects.falling.emitter.is_none());
        assert_eq!(effects.leaves, EffectHandle::new(1));
        effects.forget_handles();
        assert_eq!((effects.leaves, effects.rain), (None, None));
    }

    #[test]
    fn start_and_stop_reach_the_overlays_and_the_falling_weather() {
        let mut effects = handles();
        effects.allocate_falling();
        let mut env = recorder();
        effects.start(&mut env);
        assert_eq!(env.calls, ["leaves start 1", "rain start 2"]);
        assert_eq!(
            effects.falling.emitter.as_ref().unwrap().spawning,
            Spawning::Active
        );
        env.calls.clear();
        effects.stop(&mut env);
        assert_eq!(env.calls, ["leaves stop 1", "rain stop 2"]);
        assert_eq!(
            effects.falling.emitter.as_ref().unwrap().spawning,
            Spawning::Stopped
        );
    }

    #[test]
    fn clearing_removes_the_particles_and_stops_each_effect() {
        let mut effects = handles();
        effects.allocate_falling();
        effects.falling.emitter.as_mut().unwrap().count = 4;
        let mut env = recorder();
        effects.clear(&mut env);
        assert_eq!(
            env.calls,
            [
                "leaves clear 1",
                "leaves stop 1",
                "rain clear 2",
                "rain stop 2"
            ]
        );
        let emitter = effects.falling.emitter.as_ref().unwrap();
        assert_eq!((emitter.count, emitter.spawning), (0, Spawning::Stopped));
    }

    #[test]
    fn the_update_runs_the_overlays_first_and_the_falling_weather_only_with_an_emitter() {
        let mut effects = handles();
        let mut env = recorder();
        let mut rng = Rng::new();
        effects.update(&mut env, &mut rng, 0, 0.1);
        assert_eq!(env.calls, ["leaves update 1", "rain update 2"]);
        effects.allocate_falling();
        env.calls.clear();
        effects.update(&mut env, &mut rng, 0, 0.1);
        assert_eq!(
            env.calls,
            ["leaves update 1", "rain update 2", "held back?"]
        );
    }

    #[test]
    fn the_draw_runs_the_overlays_and_skips_an_emitter_without_particles() {
        let mut effects = handles();
        effects.allocate_falling();
        let mut env = recorder();
        effects.draw(&mut env, &mut MatrixStack::new());
        assert_eq!(env.calls, ["leaves draw 1", "rain draw 2"]);
        assert!(env.list.commands().is_empty());
        let mut none = WeatherEffects::default();
        let mut env = recorder();
        none.draw(&mut env, &mut MatrixStack::new());
        assert!(env.calls.is_empty());
    }

    #[test]
    fn erase_moves_the_rest_down_and_keeps_the_old_last_slot() {
        let mut vector = SlotVector::from_slots(vec![1, 2, 3, 4], 4);
        vector.erase(1);
        assert_eq!(vector.live(), [1, 3, 4]);
        assert_eq!(vector.slots(), [1, 3, 4, 4]);
        vector.erase(2);
        assert_eq!(vector.slots(), [1, 3, 4, 4]);
        assert_eq!(vector.len(), 2);
    }

    #[test]
    fn a_pushed_slot_keeps_what_it_held() {
        let mut vector = SlotVector::from_slots(vec![5u8, 6, 7], 1);
        *vector.push_back() += 10;
        assert_eq!(vector.live(), [5, 16]);
    }

    #[test]
    #[should_panic(expected = "full")]
    fn a_full_vector_does_not_grow() {
        let mut vector: SlotVector<u8> = SlotVector::new(1);
        vector.push_back();
        vector.push_back();
    }
}
