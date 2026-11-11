//! The falling leaves: a weather overlay whose instance holds up to 50 leaves
//! that drift around the player and are drawn with one model each.
//!
//! Ported from `overlays/fx/leaves.c` (decomp `dd255b2`): all 10 functions.
//! The dispatcher that creates the instance, updates and draws it is
//! [`WeatherEffects`](super::WeatherEffects); this module is the overlay behind
//! its [`WeatherOverlays`](super::WeatherOverlays) methods.
//!
//! # What the original does
//!
//! The emitter (0x3C bytes, [`LeafEmitter`]) owns a `core2/vector.c` vector of
//! leaves (0x38 bytes each, [`Leaf`]) and the four model assets the leaves
//! cycle through. Every update moves each leaf by its velocity, jitters the
//! velocity and the spin, and removes a leaf that is more than 500 units below
//! the player unless the last draw showed it. One leaf per update (a different
//! one each time) is also removed if it is more than 1320 units from the
//! player. A timer of a tenth of a second adds a leaf while the emitter is
//! spawning and the camera does not hold the effect back: 50 to 1200 units
//! from the player, in the direction the camera looks (all around while the
//! player stands almost still), 200 to 500 units up, and lifted by 100 units
//! per step (at most ten) out of the ground when it is closer than 600 units.
//! A leaf takes the next of the four models.
//!
//! # Shape of the port
//!
//! | Original | Rust |
//! |---|---|
//! | the emitter (`heap_alloc(0x3C)`) | [`LeafEmitter`] |
//! | its vector of leaves (`vector_new(0x38, n)`) | [`LeafEmitter::leaves`], a [`SlotVector`] |
//! | a leaf (0x38 bytes) | [`Leaf`] |
//! | the emitter's mode byte | [`LeafMode`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxleaves` | [`LeafEmitter::spawn_leaf`] |
//! | `func_80800288_fxleaves` | [`LeafEmitter::set_mode`] |
//! | `fxleaves_entrypoint_0` | [`LeafEmitter::clear`] |
//! | `fxleaves_entrypoint_1` | [`LeafEmitter::draw`] |
//! | `fxleaves_entrypoint_2` | [`LeafEmitter::is_finished`] |
//! | `fxleaves_entrypoint_3` | [`LeafEmitter::free`] |
//! | `fxleaves_entrypoint_4` | [`LeafEmitter::new`] |
//! | `fxleaves_entrypoint_5` | [`LeafEmitter::start`] |
//! | `fxleaves_entrypoint_6` | [`LeafEmitter::stop`] |
//! | `fxleaves_entrypoint_7` | [`LeafEmitter::update`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`LeavesEnvironment`] (the player, the camera, the model renderer); the
//! time step and the random stream are arguments.
//!
//! # Equivalence decisions
//!
//! - **The vector is a block of slots.** `core2/vector.c` is replaced by the
//!   standard library elsewhere, but here the bytes of a slot past the live
//!   count are behaviour: a new leaf does not write its `drawn` byte, so it
//!   keeps what its slot held (the leaf that was removed from it, or the zeroed
//!   block of a new vector), and that byte decides whether a leaf below the
//!   player is removed. [`SlotVector`] keeps all slots of the vector's
//!   block, and its `erase` moves the following slots down and leaves the old
//!   last slot as it was, as `vector_erase` does. The padding bytes of a leaf
//!   are part of the slot for the same reason ([`Leaf::padding`]).
//! - **Capacity.** `vector_new` is given the emitter's maximum count and
//!   `vector_push_back` is called only below it, so the vector never has to
//!   grow. The original's growth (`+5` slots by reallocating) is not ported:
//!   [`SlotVector::push_back`] panics on a full vector, which no emitter the
//!   game creates can reach (the maximum count is the capacity). It stays
//!   reachable by a state the game never builds (a maximum count above the
//!   capacity) \[A\].
//! - **A new emitter** has its block zeroed except the fields the creation
//!   writes (the heap block of the original holds whatever was there); the
//!   spawn timer and the model ids are written, the rest is zero.
//! - **The leaf model ids** are the literal ids 0x9ED to 0x9F0 of the code.
//!   They are kept in the emitter like the original keeps them.
//! - **The index of the distance check** is a signed word that only grows or
//!   is reset to 0; the port panics where the original would read before the
//!   vector (a negative index).
//! - **Return values.** `func_80800288_fxleaves`, `fxleaves_entrypoint_3` and
//!   `fxleaves_entrypoint_0` are declared with a result and return nothing;
//!   no caller reads one, so the ports return nothing.
//! - **A result nobody reads.** `func_800E3958` (the camera's view
//!   direction) is called by the spawn and its result is never read; the call
//!   stays (the environment is asked, in the original's order).
//! - **Freeing** `fxleaves_entrypoint_3` frees the vector and then the
//!   emitter; in Rust the emitter is consumed ([`LeafEmitter::free`]).
//! - **The models.** The model renderer (`core2/1EB5E70.c`: the mode, the
//!   draw and the visibility of the last draw) is behind [`LeavesEnvironment`]:
//!   its draw writes into the frame's display list, which this module never
//!   sees, and the leaves' own results are the arguments of those calls and
//!   the `drawn` byte.

use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::countdown_step;

/// The assets of the four leaf models.
pub const LEAF_MODEL_IDS: [i32; 4] = [0x9ED, 0x9EE, 0x9EF, 0x9F0];

/// The seconds between two leaves.
pub const SPAWN_INTERVAL: f32 = 0.1;

/// A leaf more than this far below the player is removed (unless it was
/// drawn in the last draw).
const REMOVE_BELOW: f32 = 500.0;
/// The distance from the player beyond which the checked leaf is removed.
const REMOVE_DISTANCE: f32 = 1320.0;
/// The squared speed of the player below which leaves appear all around.
const STILL_SPEED_SQUARED: f32 = 25.0;
/// The half angle of the spread in front of the camera, in degrees.
const MOVING_SPREAD: f32 = 70.0;
/// A new leaf nearer than this is lifted out of the ground.
const GROUND_TEST_DISTANCE: f32 = 600.0;
/// The most steps up out of the ground.
const GROUND_TEST_STEPS: u32 = 10;
/// The height of a step up out of the ground.
const GROUND_STEP: f32 = 100.0;
/// The render mode a leaf is drawn in.
const LEAF_RENDER_MODE: i32 = 2;

/// A vector of `core2/vector.c` in its block of slots: the first
/// [`len`](SlotVector::len) slots are the live elements and the others keep
/// what they held.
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

/// One leaf (0x38 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct Leaf {
    /// The asset id of the leaf's model.
    pub model: i32,
    /// The position in the world.
    pub position: Vec3,
    /// The velocity in units per second.
    pub velocity: Vec3,
    /// The rotation in degrees.
    pub rotation: Vec3,
    /// The spin in degrees per second.
    pub angular_velocity: Vec3,
    /// What the model renderer said of the leaf at the last draw (non-zero:
    /// it was drawn). A new leaf does not set it.
    pub drawn: u8,
    /// The three padding bytes of the original's element. Nothing reads or
    /// writes them; they travel with the slot when the vector moves it, so
    /// that the block after an erase is the original's.
    pub padding: [u8; 3],
}

/// The emitter's mode byte: 1 spawns leaves, 2 lets the remaining ones fall
/// out, 0 is a new emitter. The setter stores any byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LeafMode(pub u8);

impl LeafMode {
    /// A new emitter.
    pub const IDLE: LeafMode = LeafMode(0);
    /// Adds leaves.
    pub const SPAWNING: LeafMode = LeafMode(1);
    /// Adds no leaves; the emitter is finished once the last one is gone.
    pub const STOPPING: LeafMode = LeafMode(2);
}

/// What the leaves ask of the rest of the game: the player, the camera, the
/// ground test and the model renderer. The methods stand for functions of
/// other modules and name the originals.
pub trait LeavesEnvironment {
    /// The model asset: what `func_800D674C` returns.
    type Asset: Copy;

    /// Whether the player's camera holds the effect back: the original's
    /// `func_800A5490`. While it is true the update clears all leaves.
    fn particles_held_back(&mut self) -> bool;

    /// The player's position: the original's `func_8008FE68`.
    fn player_position(&mut self) -> Vec3;

    /// The camera's view direction: the original's `func_800E3958`.
    fn camera_forward(&mut self) -> Vec3;

    /// The camera's rotation, pitch first, in degrees: the original's
    /// `func_800E3A58`.
    fn camera_rotation(&mut self) -> Vec3;

    /// Whether a point is below the camera's top plane: the original's
    /// `func_800E3F8C` (`bt_render::camera::current::point_is_below_top_plane`).
    fn point_is_below_top_plane(&mut self, x: f32, y: f32, z: f32) -> bool;

    /// Loads (or finds) an asset: the original's `func_800D674C`.
    fn load_asset(&mut self, asset_id: i32) -> Self::Asset;

    /// Sets the render mode of the next model: the original's `func_800DF830`.
    fn set_model_mode(&mut self, mode: i32);

    /// Draws a model at `position` with `rotation` and `scale`: the original's
    /// `func_800DE448`. The fourth argument of the original is NULL in every
    /// call of the leaves.
    fn draw_model(&mut self, position: &Vec3, rotation: &Vec3, scale: f32, model: Self::Asset);

    /// The result of the last model draw: the original's `func_800DF350`.
    fn model_draw_result(&mut self) -> i32;
}

/// The emitter of the falling leaves (0x3C bytes in the original).
#[derive(Debug, Clone, PartialEq)]
pub struct LeafEmitter {
    /// The player's position at the last update.
    pub player_position: Vec3,
    /// How far the player moved in the last update.
    pub player_movement: Vec3,
    /// Which leaf the next update checks for distance (`+0x18`).
    pub check_index: i32,
    /// The leaves.
    pub leaves: SlotVector<Leaf>,
    /// The most leaves the emitter adds (`+0x20`).
    pub max_count: i16,
    /// Whether it adds leaves.
    pub mode: LeafMode,
    /// The assets of the four leaf models.
    pub model_ids: [i32; 4],
    /// Which model the last leaf took.
    pub model_index: u8,
    /// The seconds until the next leaf.
    pub spawn_timer: f32,
}

impl LeafEmitter {
    /// Creates an emitter for up to `max_count` leaves
    /// (`fxleaves_entrypoint_4`): the vector has room for that many.
    ///
    /// # Panics
    ///
    /// If `max_count` is negative (the original would ask the heap for a
    /// block of a negative size).
    #[doc(alias = "fxleaves_entrypoint_4")]
    pub fn new(max_count: i32) -> LeafEmitter {
        assert!(max_count >= 0, "a vector with a negative capacity");
        LeafEmitter {
            player_position: Vec3::ZERO,
            player_movement: Vec3::ZERO,
            check_index: 0,
            leaves: SlotVector::new(max_count as usize),
            max_count: max_count as i16,
            mode: LeafMode::IDLE,
            model_ids: LEAF_MODEL_IDS,
            model_index: 0,
            spawn_timer: SPAWN_INTERVAL,
        }
    }

    /// Frees the emitter and its vector (`fxleaves_entrypoint_3`).
    #[doc(alias = "fxleaves_entrypoint_3")]
    pub fn free(self) {
        drop(self);
    }

    /// Sets the mode byte (`func_80800288_fxleaves`).
    #[doc(alias = "func_80800288_fxleaves")]
    pub fn set_mode(&mut self, mode: i32) {
        self.mode = LeafMode(mode as u8);
    }

    /// Starts spawning leaves (`fxleaves_entrypoint_5`).
    #[doc(alias = "fxleaves_entrypoint_5")]
    pub fn start(&mut self) {
        self.set_mode(1);
    }

    /// Stops spawning leaves; those that exist fall out
    /// (`fxleaves_entrypoint_6`).
    #[doc(alias = "fxleaves_entrypoint_6")]
    pub fn stop(&mut self) {
        self.set_mode(2);
    }

    /// Removes all leaves and keeps the vector (`fxleaves_entrypoint_0`).
    #[doc(alias = "fxleaves_entrypoint_0")]
    pub fn clear(&mut self) {
        self.leaves.clear();
    }

    /// Whether spawning is off and every leaf is gone
    /// (`fxleaves_entrypoint_2`).
    #[doc(alias = "fxleaves_entrypoint_2")]
    pub fn is_finished(&self) -> bool {
        self.mode != LeafMode::SPAWNING && self.leaves.is_empty()
    }

    /// Draws every leaf with its model and remembers whether the renderer
    /// showed it (`fxleaves_entrypoint_1`).
    #[doc(alias = "fxleaves_entrypoint_1")]
    pub fn draw(&mut self, env: &mut impl LeavesEnvironment) {
        for leaf in self.leaves.live_mut() {
            env.set_model_mode(LEAF_RENDER_MODE);
            let model = env.load_asset(leaf.model);
            env.draw_model(&leaf.position, &leaf.rotation, 1.0, model);
            leaf.drawn = env.model_draw_result() as u8;
        }
    }

    /// Adds a leaf around the player, in the direction the camera looks and
    /// lifted out of the ground (`func_80800000_fxleaves`), if the emitter has
    /// room.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: in the rotation of the new leaf for
    /// an angle beyond the sine table's range. And if the vector is full
    /// ([`SlotVector::push_back`]).
    #[doc(alias = "func_80800000_fxleaves")]
    pub fn spawn_leaf(&mut self, env: &mut impl LeavesEnvironment, rng: &mut Rng) {
        if self.leaves.len() as i64 >= i64::from(self.max_count) {
            return;
        }
        let player = env.player_position();
        let _view_direction = env.camera_forward();
        let camera_rotation = env.camera_rotation();
        let model_ids = self.model_ids;
        let still = vec3::length_squared(&self.player_movement) < STILL_SPEED_SQUARED;
        let mut model_index = self.model_index;
        let leaf = self.leaves.push_back();
        let distance = rng.next_float_in(50.0, 1200.0);
        let mut place = Vec3::ZERO;
        vec3::set(&mut place, 0.0, rng.next_float_in(200.0, 500.0), -distance);
        let before = place;
        if still {
            vec3::rotate_y(&mut place, &before, rng.next_float_in(0.0, 360.0));
        } else {
            let angle = camera_rotation.y + rng.next_float_in(-MOVING_SPREAD, MOVING_SPREAD);
            vec3::rotate_y(&mut place, &before, angle);
        }
        let around = place;
        vec3::add(&mut place, &player, &around);
        if distance < GROUND_TEST_DISTANCE {
            let mut step = 0;
            while step < GROUND_TEST_STEPS
                && env.point_is_below_top_plane(place.x, place.y - 10.0, place.z)
            {
                place.y += GROUND_STEP;
                step += 1;
            }
        }
        vec3::copy(&mut leaf.position, &place);
        vec3::set(&mut leaf.velocity, 0.0, -100.0, 0.0);
        vec3::clear(&mut leaf.rotation);
        let spin_x = rng.next_float_in(-300.0, 300.0);
        let spin_y = rng.next_float_in(-300.0, 300.0);
        vec3::set(
            &mut leaf.angular_velocity,
            spin_x,
            spin_y,
            rng.next_float_in(-300.0, 300.0),
        );
        model_index = model_index.wrapping_add(1);
        if model_index >= 4 {
            model_index = 0;
        }
        leaf.model = model_ids[usize::from(model_index)];
        self.model_index = model_index;
    }

    /// Updates the leaves (`fxleaves_entrypoint_7`): the player's movement,
    /// the leaves' motion and removal, the distance check of one leaf, and
    /// the timer that adds a leaf.
    ///
    /// `delta` is the time step (`func_800D8FF8`).
    ///
    /// # Panics
    ///
    /// As [`LeafEmitter::spawn_leaf`], and if the index of the distance
    /// check is negative.
    #[doc(alias = "fxleaves_entrypoint_7")]
    pub fn update(&mut self, env: &mut impl LeavesEnvironment, rng: &mut Rng, delta: f32) {
        let player = env.player_position();
        vec3::subtract(&mut self.player_movement, &player, &self.player_position);
        vec3::copy(&mut self.player_position, &player);
        if env.particles_held_back() {
            self.leaves.clear();
        }
        let mut index = 0;
        while index < self.leaves.len() {
            let leaf = &mut self.leaves.live_mut()[index];
            leaf.position.x += leaf.velocity.x * delta;
            leaf.position.y += leaf.velocity.y * delta;
            leaf.position.z += leaf.velocity.z * delta;
            leaf.velocity.x += rng.next_float_in(-400.0, 400.0) * delta;
            leaf.velocity.z += rng.next_float_in(-400.0, 400.0) * delta;
            leaf.rotation.x += leaf.angular_velocity.x * delta;
            leaf.rotation.y += leaf.angular_velocity.y * delta;
            leaf.rotation.z += leaf.angular_velocity.z * delta;
            leaf.angular_velocity.x += rng.next_float_in(-300.0, 300.0) * delta;
            leaf.angular_velocity.y += rng.next_float_in(-300.0, 300.0) * delta;
            leaf.angular_velocity.z += rng.next_float_in(-300.0, 300.0) * delta;
            if leaf.position.y < player.y - REMOVE_BELOW && leaf.drawn == 0 {
                self.leaves.erase(index);
            } else {
                index += 1;
            }
        }
        self.check_index = self.check_index.wrapping_add(1);
        if (self.check_index as i64) < self.leaves.len() as i64 {
            let checked = usize::try_from(self.check_index)
                .expect("the index of the distance check is not negative");
            if vec3::distance(&self.leaves.live()[checked].position, &player) > REMOVE_DISTANCE {
                self.leaves.erase(checked);
            }
        } else {
            self.check_index = 0;
        }
        if countdown_step(&mut self.spawn_timer, delta) {
            if self.mode == LeafMode::SPAWNING && !env.particles_held_back() {
                self.spawn_leaf(env, rng);
            }
            self.spawn_timer = SPAWN_INTERVAL;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_new_emitter_has_the_four_models_and_the_timer() {
        let emitter = LeafEmitter::new(50);
        assert_eq!(emitter.model_ids, [0x9ED, 0x9EE, 0x9EF, 0x9F0]);
        assert_eq!(emitter.spawn_timer, 0.1);
        assert_eq!(emitter.leaves.capacity(), 50);
        assert_eq!(emitter.mode, LeafMode::IDLE);
        assert!(emitter.is_finished());
    }

    #[test]
    fn the_mode_decides_whether_the_emitter_is_finished() {
        let mut emitter = LeafEmitter::new(3);
        emitter.start();
        assert!(!emitter.is_finished());
        emitter.stop();
        assert!(emitter.is_finished());
        emitter.leaves.push_back();
        assert!(!emitter.is_finished());
        emitter.clear();
        assert!(emitter.is_finished());
        emitter.set_mode(0x105);
        assert_eq!(emitter.mode, LeafMode(5));
    }
}
