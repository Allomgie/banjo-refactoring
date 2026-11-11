//! The light animator: a pool of tween slots that fade, move or flicker
//! point lights over time.
//!
//! Ported from `overlays/su/lights.c` (decomp `dd255b2`, overlay `sulights`):
//! the slot allocator `func_80800000_sulights`, the per-kind update and finish
//! functions (`func_808000D0` to `func_8080038C`) and the entrypoints
//! `sulights_entrypoint_0` to `_9`.
//!
//! # What the original does
//!
//! `D_80127EF0` points to a `core2/vector.c` vector of 0x3C-byte slots, made
//! (one slot of room, grown by five) when the first tween starts. A slot with
//! kind 0 is free; a tween takes the first free slot or pushes a new one.
//! The kinds are 1 (colour fade), 2 (radii fade), 3 (colour flicker), 4
//! (colour ping-pong) and 5 (radii ping-pong). The world update calls
//! `entrypoint_9` each frame, only when the pool exists
//! (`core2/1EC3810.c`): it adds the frame's time step to the slot's elapsed
//! time (clamped to the duration), runs the update function of the kind, and
//! when the elapsed time has reached the duration runs the finish function
//! of the kind, if it has one. The functions are in a table of callbacks in
//! the overlay's data, indexed by kind.
//!
//! # Rust shape
//!
//! [`LightAnimator`] owns the pool (an `Option<Vec<TweenSlot>>`; `None` is
//! the NULL pointer). A [`TweenSlot`] holds the data of its kind as a
//! [`Tween`], which replaces the callback table: closed set of kinds, so a
//! `match` (`TweenSlot::update` and `TweenSlot::finish`) is the table.
//! The slot's bytes that a kind does not use (the integer vectors of a radii
//! tween, the floats of a colour tween) are not modelled: no function reads
//! them for that kind.
//!
//! # Equivalence decisions
//!
//! - **The table of callbacks** (`D_80800A00`) is the overlay's initialised
//!   data, function pointers into the overlay itself. The port writes the
//!   dispatch as code; the table would only name the same functions. \[A\]:
//!   the table of the build is the one the C source declares (the C source
//!   defines it in this TU; the oracle runs the table of the build, and the
//!   comparison of `update` covers every kind).
//! - **The light of a slot is a byte** (`slot->light = light` stores the low
//!   8 bits of the id). Updates use the byte; the entrypoints that start a
//!   tween use the full id for the first colour or radii set. Cancelling
//!   compares the id with the byte, so an id above 255 never cancels.
//! - **A kind beyond 5** cannot occur: only the entrypoints write the kind.
//!   The table has an entry for kind 6 without callbacks; the port has no
//!   such kind.
//! - **The pool does not exist** when `update` is called: the original reads
//!   the vector header at address 0 (`vector_end(NULL)`) and walks whatever
//!   lies there. The caller checks first, so it does not happen. The port
//!   panics (a bug of the game, latent).
//! - **Argument types.** `sulights_entrypoint_1` and `_3` declare `to` as
//!   `s32` and pass it through to `_0` and `_2`, which read three integers
//!   and two floats from it: it is a pointer. `sulights_entrypoint_6` declares
//!   `light` as `s32[3]`; it is the light id. `func_80800000_sulights` returns
//!   a slot as `f32 *`; the port returns the index. The entrypoints have no
//!   `return` where they are declared `s32` (`_1`, `_3`, `_8`); the port
//!   returns nothing.
//! - **Truncations.** The colour of a fade is
//!   `(s32)(start + delta * t)` with the sum in single precision, the colour
//!   words are then compared and stored as the light list does
//!   ([`LightList::set_color`]); the flicker adds the product to the colour
//!   in single precision and truncates.
//! - **Random numbers.** The flicker draws one number of the primary stream
//!   per update, before it reads the colour, as the original does.

use crate::lighting::light_list::{LightId, LightList};
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::IntVec3;

/// Slots a new pool has room for (`vector_new(sizeof(LightSlot), 1)`).
pub const INITIAL_SLOTS: usize = 1;

/// The shortest duration of a tween.
const MIN_DURATION: f32 = 0.001;

/// The data of a tween, by kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tween {
    /// Kind 0: the slot is free.
    Free,
    /// Kind 1: the colour goes from `start` to `start + delta`.
    ColorFade { start: [i32; 3], delta: [i32; 3] },
    /// Kind 2: the radii go from `start` to `start + delta`.
    RadiiFade { start: [f32; 2], delta: [f32; 2] },
    /// Kind 3: the colour flickers around `center` by up to `range`; the
    /// slot's `duration` field holds the speed.
    ColorFlicker { center: [i32; 3], range: [i32; 3] },
    /// Kind 4: the colour goes to and fro.
    ColorPingPong { start: [i32; 3], delta: [i32; 3] },
    /// Kind 5: the radii go to and fro.
    RadiiPingPong { start: [f32; 2], delta: [f32; 2] },
}

impl Tween {
    /// The kind byte of the slot.
    pub fn kind(&self) -> u8 {
        match self {
            Tween::Free => 0,
            Tween::ColorFade { .. } => 1,
            Tween::RadiiFade { .. } => 2,
            Tween::ColorFlicker { .. } => 3,
            Tween::ColorPingPong { .. } => 4,
            Tween::RadiiPingPong { .. } => 5,
        }
    }
}

/// A slot of the pool, 0x3C bytes in the original.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TweenSlot {
    /// The light the tween drives (the low byte of its id).
    pub light: u8,
    /// Seconds since the tween started (0x34).
    pub elapsed: f32,
    /// Seconds the tween lasts, or the speed of a flicker (0x38).
    pub duration: f32,
    /// The kind and its data.
    pub tween: Tween,
}

impl TweenSlot {
    /// A free slot.
    pub fn free() -> TweenSlot {
        TweenSlot {
            light: 0,
            elapsed: 0.0,
            duration: 0.0,
            tween: Tween::Free,
        }
    }

    fn id(&self) -> LightId {
        LightId(i32::from(self.light))
    }

    /// Frees the slot (kind 0).
    #[doc(alias = "func_808000D0_sulights")]
    pub fn release(&mut self) {
        self.tween = Tween::Free;
    }

    /// Sets the light's colour for the point the tween has reached (kinds 1
    /// and 4).
    #[doc(alias = "func_808000D8_sulights")]
    pub fn update_color(&self, list: &mut LightList) {
        let (Tween::ColorFade { start, delta } | Tween::ColorPingPong { start, delta }) =
            &self.tween
        else {
            panic!("not a colour tween");
        };
        let t = self.elapsed / self.duration;
        let mut color = [0u32; 3];
        for i in 0..3 {
            color[i] = truncate_to_i32(start[i] as f32 + delta[i] as f32 * t) as u32; // lint: allow(float-as-int) the conversion is truncate_to_i32; as u32 reinterprets
        }
        list.set_color(self.id(), &color);
    }

    /// Sets the light's radii for the point the tween has reached (kinds 2
    /// and 5).
    #[doc(alias = "func_80800194_sulights")]
    pub fn update_radii(&self, list: &mut LightList) {
        let (Tween::RadiiFade { start, delta } | Tween::RadiiPingPong { start, delta }) =
            &self.tween
        else {
            panic!("not a radii tween");
        };
        let t = self.elapsed / self.duration;
        let mut radii = [0.0f32; 2];
        for i in 0..2 {
            radii[i] = start[i] + delta[i] * t;
        }
        list.set_radii(self.id(), &radii);
    }

    /// Flicker (kind 3): nudges each channel of the light's colour by a random
    /// sign times `speed * range * elapsed`, keeps it within
    /// `center - range ..= center + range`, and restarts the elapsed time.
    #[doc(alias = "func_8080021C_sulights")]
    pub fn update_flicker(&mut self, list: &mut LightList, rng: &mut Rng) {
        let Tween::ColorFlicker { center, range } = self.tween else {
            panic!("not a flicker");
        };
        let sign = if rng.next_unit() > 0.5 {
            1.0f32
        } else {
            -1.0f32
        };
        let mut current = IntRgb::default();
        list.color_or_black(self.id(), &mut current);
        let mut color = [current.r, current.g, current.b];
        for i in 0..3 {
            color[i] = truncate_to_i32(
                color[i] as f32 + sign * (self.duration * range[i] as f32 * self.elapsed),
            );
            let high = range[i].wrapping_add(center[i]);
            if high < color[i] {
                color[i] = high;
            }
            let low = center[i].wrapping_sub(range[i]);
            if color[i] < low {
                color[i] = low;
            }
        }
        list.set_color(self.id(), &color.map(|c| c as u32));
        self.elapsed = 0.0;
    }

    /// Colour ping-pong finish: starts again in the opposite direction.
    #[doc(alias = "func_80800340_sulights")]
    pub fn restart_color_ping_pong(&mut self) {
        let Tween::ColorPingPong { start, delta } = &mut self.tween else {
            panic!("not a colour ping-pong");
        };
        self.elapsed = 0.0;
        for i in 0..3 {
            start[i] = start[i].wrapping_add(delta[i]);
            delta[i] = delta[i].wrapping_mul(-1);
        }
    }

    /// Radii ping-pong finish: starts again in the opposite direction.
    #[doc(alias = "func_8080038C_sulights")]
    pub fn restart_radii_ping_pong(&mut self) {
        let Tween::RadiiPingPong { start, delta } = &mut self.tween else {
            panic!("not a radii ping-pong");
        };
        self.elapsed = 0.0;
        for i in 0..2 {
            start[i] += delta[i];
            delta[i] *= -1.0;
        }
    }

    /// The update function of the slot's kind (the first callback of the
    /// table). The slot must not be free.
    fn update(&mut self, list: &mut LightList, rng: &mut Rng) {
        match self.tween {
            Tween::ColorFade { .. } | Tween::ColorPingPong { .. } => self.update_color(list),
            Tween::RadiiFade { .. } | Tween::RadiiPingPong { .. } => self.update_radii(list),
            Tween::ColorFlicker { .. } => self.update_flicker(list, rng),
            Tween::Free => unreachable!("a free slot is not updated"),
        }
    }

    /// The finish function of the slot's kind (the second callback of the
    /// table), if the kind has one.
    fn finish(&mut self) {
        match self.tween {
            Tween::ColorFade { .. } | Tween::RadiiFade { .. } => self.release(),
            Tween::ColorPingPong { .. } => self.restart_color_ping_pong(),
            Tween::RadiiPingPong { .. } => self.restart_radii_ping_pong(),
            Tween::ColorFlicker { .. } | Tween::Free => {}
        }
    }
}

/// The pool of tween slots (`D_80127EF0`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightAnimator {
    slots: Option<Vec<TweenSlot>>,
}

impl LightAnimator {
    /// No pool, as before the first tween.
    pub fn new() -> LightAnimator {
        LightAnimator::default()
    }

    /// An animator over existing slots (for the adapter and tests).
    pub fn from_parts(slots: Option<Vec<TweenSlot>>) -> LightAnimator {
        LightAnimator { slots }
    }

    /// The slots in order, or `None` when there is no pool.
    pub fn slots(&self) -> Option<&[TweenSlot]> {
        self.slots.as_deref()
    }

    /// Takes the first free slot (making the pool first when there is none,
    /// and pushing a slot when none is free) and starts a tween in it.
    #[doc(alias = "func_80800000_sulights")]
    fn start(&mut self, light: i32, tween: Tween, duration: f32) {
        let slots = self
            .slots
            .get_or_insert_with(|| Vec::with_capacity(INITIAL_SLOTS));
        let slot = TweenSlot {
            light: light as u8,
            elapsed: 0.0,
            duration,
            tween,
        };
        match slots.iter().position(|s| s.tween == Tween::Free) {
            Some(index) => slots[index] = slot,
            None => slots.push(slot),
        }
    }

    /// Fades a light's colour from `from` to `to`, and sets it to `from` now.
    #[doc(alias = "sulights_entrypoint_0")]
    pub fn fade_color(
        &mut self,
        list: &mut LightList,
        light: i32,
        from: &IntVec3,
        to: &IntVec3,
        duration: f32,
    ) {
        let delta = [
            to.x.wrapping_sub(from.x),
            to.y.wrapping_sub(from.y),
            to.z.wrapping_sub(from.z),
        ];
        self.start(
            light,
            Tween::ColorFade {
                start: [from.x, from.y, from.z],
                delta,
            },
            clamp_duration(duration),
        );
        list.set_color(
            LightId(light),
            &[from.x as u32, from.y as u32, from.z as u32],
        );
    }

    /// Fades a light's colour from its current colour (black when it is off).
    #[doc(alias = "sulights_entrypoint_1")]
    pub fn fade_color_from_current(
        &mut self,
        list: &mut LightList,
        light: i32,
        to: &IntVec3,
        duration: f32,
    ) {
        let mut current = IntRgb::default();
        list.color_or_black(LightId(light), &mut current);
        let from = IntVec3 {
            x: current.r,
            y: current.g,
            z: current.b,
        };
        self.fade_color(list, light, &from, to, duration);
    }

    /// Fades a light's radii from `from` to `to`, and sets them to `from`
    /// now.
    #[doc(alias = "sulights_entrypoint_2")]
    pub fn fade_radii(
        &mut self,
        list: &mut LightList,
        light: i32,
        from: &[f32; 2],
        to: &[f32; 2],
        duration: f32,
    ) {
        self.start(
            light,
            Tween::RadiiFade {
                start: *from,
                delta: [to[0] - from[0], to[1] - from[1]],
            },
            clamp_duration(duration),
        );
        list.set_radii(LightId(light), from);
    }

    /// Fades a light's radii from its current radii.
    #[doc(alias = "sulights_entrypoint_3")]
    pub fn fade_radii_from_current(
        &mut self,
        list: &mut LightList,
        light: i32,
        to: &[f32; 2],
        duration: f32,
    ) {
        let mut current = [0.0f32; 2];
        list.radii(LightId(light), &mut current);
        self.fade_radii(list, light, &current, to, duration);
    }

    /// Flickers a light's colour around `center` by up to `range`; sets the
    /// colour to `center` now. The slot's speed is `4 / duration`.
    #[doc(alias = "sulights_entrypoint_4")]
    pub fn flicker_color(
        &mut self,
        list: &mut LightList,
        light: i32,
        center: &IntVec3,
        range: &IntVec3,
        duration: f32,
    ) {
        let clamped = if duration < MIN_DURATION {
            MIN_DURATION
        } else {
            duration
        };
        self.start(
            light,
            Tween::ColorFlicker {
                center: [center.x, center.y, center.z],
                range: [range.x, range.y, range.z],
            },
            4.0f32 / clamped,
        );
        list.set_color(
            LightId(light),
            &[center.x as u32, center.y as u32, center.z as u32],
        );
    }

    /// Moves a light's colour to and fro between `from` and `to`; a trip
    /// takes half of `duration`.
    #[doc(alias = "sulights_entrypoint_5")]
    pub fn ping_pong_color(
        &mut self,
        list: &mut LightList,
        light: i32,
        from: &IntVec3,
        to: &IntVec3,
        duration: f32,
    ) {
        let half = if duration < MIN_DURATION {
            MIN_DURATION
        } else {
            duration * 0.5f32
        };
        let delta = [
            to.x.wrapping_sub(from.x),
            to.y.wrapping_sub(from.y),
            to.z.wrapping_sub(from.z),
        ];
        self.start(
            light,
            Tween::ColorPingPong {
                start: [from.x, from.y, from.z],
                delta,
            },
            half,
        );
        list.set_color(
            LightId(light),
            &[from.x as u32, from.y as u32, from.z as u32],
        );
    }

    /// Moves a light's radii to and fro between `from` and `to`; a trip takes
    /// half of `duration`.
    #[doc(alias = "sulights_entrypoint_6")]
    pub fn ping_pong_radii(
        &mut self,
        list: &mut LightList,
        light: i32,
        from: &[f32; 2],
        to: &[f32; 2],
        duration: f32,
    ) {
        let half = if duration < MIN_DURATION {
            MIN_DURATION
        } else {
            duration / 2.0f32
        };
        self.start(
            light,
            Tween::RadiiPingPong {
                start: *from,
                delta: [to[0] - from[0], to[1] - from[1]],
            },
            half,
        );
        list.set_radii(LightId(light), from);
    }

    /// Cancels every tween of a light (frees its slots).
    #[doc(alias = "sulights_entrypoint_7")]
    pub fn cancel(&mut self, light: i32) {
        if let Some(slots) = self.slots.as_mut() {
            for slot in slots.iter_mut() {
                if slot.tween != Tween::Free && light == i32::from(slot.light) {
                    slot.release();
                }
            }
        }
    }

    /// Frees the pool (world unload).
    #[doc(alias = "sulights_entrypoint_8")]
    pub fn free(&mut self) {
        self.slots = None;
    }

    /// The per-frame update: advances every tween by `delta` seconds (the
    /// frame's time step), updates the light, and runs the finish function
    /// of tweens that have run their time.
    ///
    /// # Panics
    ///
    /// If there is no pool (see the module doc).
    #[doc(alias = "sulights_entrypoint_9")]
    pub fn update(&mut self, list: &mut LightList, rng: &mut Rng, delta: f32) {
        let slots = self.slots.as_mut().expect("the pool exists");
        for slot in slots.iter_mut() {
            if slot.tween == Tween::Free {
                continue;
            }
            slot.elapsed += delta;
            if slot.elapsed > slot.duration {
                slot.elapsed = slot.duration;
            }
            slot.update(list, rng);
            if slot.elapsed >= slot.duration {
                slot.finish();
            }
        }
    }
}

/// The duration of a tween: at least [`MIN_DURATION`].
fn clamp_duration(duration: f32) -> f32 {
    if duration < MIN_DURATION {
        MIN_DURATION
    } else {
        duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lighting::light_list::LightDefaults;
    use bt_core::math::vec3::Vec3;

    fn defaults() -> LightDefaults {
        LightDefaults {
            new_position: Vec3::ZERO,
            new_radii: [10.0, 20.0],
            new_color: [0, 0, 0],
            reset_position: Vec3::ZERO,
            reset_radii: [0.0, 0.0],
            reset_color: [0, 0, 0],
        }
    }

    fn color(r: i32, g: i32, b: i32) -> IntVec3 {
        IntVec3 { x: r, y: g, z: b }
    }

    #[test]
    fn a_fade_reaches_its_target_and_frees_the_slot() {
        let mut list = LightList::new();
        let id = list.allocate(&defaults());
        let mut animator = LightAnimator::new();
        let mut rng = Rng::new();
        animator.fade_color(
            &mut list,
            id.0,
            &color(0, 100, 200),
            &color(100, 0, 200),
            1.0,
        );
        animator.update(&mut list, &mut rng, 0.5);
        assert_eq!(list.light(id).color.r, 50);
        animator.update(&mut list, &mut rng, 0.5);
        assert_eq!(list.light(id).color.r, 100);
        assert_eq!(animator.slots().unwrap()[0].tween, Tween::Free);
    }

    #[test]
    fn a_ping_pong_turns_round() {
        let mut list = LightList::new();
        let id = list.allocate(&defaults());
        let mut animator = LightAnimator::new();
        let mut rng = Rng::new();
        animator.ping_pong_radii(&mut list, id.0, &[10.0, 20.0], &[30.0, 60.0], 2.0);
        animator.update(&mut list, &mut rng, 1.0);
        assert_eq!(list.light(id).outer_radius, 60);
        let slot = animator.slots().unwrap()[0];
        assert_eq!(slot.elapsed, 0.0);
        assert_eq!(
            slot.tween,
            Tween::RadiiPingPong {
                start: [30.0, 60.0],
                delta: [-20.0, -40.0]
            }
        );
    }

    #[test]
    fn cancel_frees_the_slots_of_one_light() {
        let mut list = LightList::new();
        let a = list.allocate(&defaults());
        let b = list.allocate(&defaults());
        let mut animator = LightAnimator::new();
        animator.fade_radii(&mut list, a.0, &[1.0, 2.0], &[3.0, 4.0], 1.0);
        animator.fade_radii(&mut list, b.0, &[1.0, 2.0], &[3.0, 4.0], 1.0);
        animator.cancel(a.0);
        let slots = animator.slots().unwrap();
        assert_eq!(slots[0].tween, Tween::Free);
        assert_ne!(slots[1].tween, Tween::Free);
        animator.fade_radii(&mut list, b.0, &[1.0, 2.0], &[3.0, 4.0], 1.0);
        assert_eq!(animator.slots().unwrap().len(), 2);
    }

    #[test]
    fn the_flicker_stays_within_its_range() {
        let mut list = LightList::new();
        let id = list.allocate(&defaults());
        let mut animator = LightAnimator::new();
        let mut rng = Rng::new();
        animator.flicker_color(
            &mut list,
            id.0,
            &color(100, 100, 100),
            &color(10, 10, 10),
            1.0,
        );
        for _ in 0..50 {
            animator.update(&mut list, &mut rng, 0.1);
            let c = list.light(id).color;
            assert!((90..=110).contains(&i32::from(c.r)));
        }
    }
}
