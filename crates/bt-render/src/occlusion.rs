//! Z-buffer visibility probes for the camera and the light effects
//! (ARCHITECTURE §4.8).
//!
//! Ported from `core2/1EC1AD0.c` (decomp `dd255b2`): 11 of its 12 functions.
//! The twelfth, `func_800E81E0`, decodes a sample of the N64's compressed
//! depth buffer into a linear depth; the mapping gives it to
//! `bt_platform::gfx_backend` (a backend that reads its own depth buffer
//! returns the linear depth directly), and it is the method
//! [`ProbeEnvironment::linear_depth`] here.
//!
//! # What the original does
//!
//! A caller registers a *probe*: a point of the world that it wants to know
//! the visibility of (the sun for a lens flare, the target of the dynamic
//! camera, the glow of a lamp). A probe is a slot of a free list that holds
//! the position, a tolerance and, for each of the five view slots and each of
//! two frames, a *sample*. The visibility is answered one frame late:
//!
//! 1. [`OcclusionProbes::visibility`] (`func_800E8918`), asked while the frame
//!    is drawn, projects the probe to the screen of a view slot and files the
//!    screen position, the distance from the camera and the camera position
//!    in the sample of the frame that is in progress. The sample becomes
//!    *pending*. It returns the visibility the sample has, which an earlier
//!    update has set.
//! 2. [`OcclusionProbes::update`] (`func_800E82EC`), once per frame, first
//!    stores the depth constants of every view slot that has a view (from its
//!    near and far distance) in the frame that is ending, flips the frame
//!    index, and then reads, for every pending sample of the frame that is
//!    now current, the depth buffer at the sample's pixel. The buffer holds
//!    what was drawn in the previous frame, with the depth constants of that
//!    frame. A sample with a probe in [`ProbeMode::DEPTH`] is *visible* if the
//!    probe is not behind what was drawn (the difference of the two depths
//!    is within the probe's tolerance, or the probe is nearer), *occluded*
//!    otherwise; with [`ProbeMode::BACKGROUND`] the sample is visible if
//!    nothing was drawn at the pixel (the depth is the clear value `0xFFFC`).
//!    A sample outside the 304 by 228 screen, or without depth constants, is
//!    *unknown*. Every sample the update looks at stops being pending.
//!
//! # Shape of the port
//!
//! The original keeps one pointer, `D_8012D600`, to the free list of probes,
//! and uses the words behind it (`D_8012D604` to `D_8012D67C`) as the table of
//! depth constants and the frame index; the C reaches them through two
//! struct views of one address. They are the fields of
//! [`OcclusionProbes`]:
//!
//! | Original | Rust |
//! |---|---|
//! | `D_8012D600` | [`OcclusionProbes::probes`] (`None` is NULL) |
//! | `D_8012D604` to `D_8012D67B`, ten of `{proj_a, proj_b, active}` | [`OcclusionProbes::views`], `[frame][slot]` |
//! | `D_8012D67C` | [`OcclusionProbes::frame`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E829C` | [`OcclusionProbes::reset_views`] |
//! | `func_800E82EC` | [`OcclusionProbes::update`] |
//! | `func_800E86DC` | [`OcclusionProbes::release_all`] |
//! | `func_800E8714` | [`OcclusionProbes::register`] |
//! | `func_800E87E0` | [`OcclusionProbes::unregister`] |
//! | `func_800E8830` | [`OcclusionProbes::set_position`] |
//! | `func_800E8870` | [`OcclusionProbes::set_tolerance`] |
//! | `func_800E88AC` | [`OcclusionProbes::visibility_on_current_slot_with_screen`] |
//! | `func_800E88E4` | [`OcclusionProbes::visibility_on_current_slot`] |
//! | `func_800E8918` | [`OcclusionProbes::visibility`] |
//! | `func_800E8A20` | [`OcclusionProbes::defrag`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`ProbeEnvironment`]: the view slots of the frame driver (the supertrait
//! [`ViewSlots`], which `bt_render::camera::lens` defines for its
//! projections), the depth buffer (`bt_platform::gfx_backend`), the progress
//! flags (`bt_game`) and the jiggy minigame's overlay. The *current* view of
//! `core2/1EBCFC0.c` (`D_8012D500`) is an argument of the queries, as in
//! `bt_render::camera::current`.
//!
//! # Equivalence decisions
//!
//! - **The free list** is a [`FreeListPool`] of [`Probe`]s, created with the
//!   capacity [`INITIAL_PROBE_CAPACITY`] when the first probe is registered
//!   and freed when the last one is unregistered (`func_800E87E0`). The
//!   handle a caller keeps is the slot index, as a byte (the original
//!   returns `(u8) handle` and takes `u8` handles; a pool of more than 255
//!   slots would not fit, which the callers, with a handful of probes, never
//!   reach). The update walks the slots by their index, not by a handle.
//! - **`bzero` of a new probe.** A registered probe starts as a probe of
//!   zeros, every sample [`Visibility::Unknown`], the tolerance
//!   [`DEFAULT_TOLERANCE`], and the mode the caller gives. [`Probe::new`]
//!   writes all of it, so that the stale values of a slot that was freed and
//!   taken again cannot show.
//! - **The mode** is the `s16` the caller registers ([`ProbeMode`]). The
//!   original stores any value; one other than the two it tests leaves the
//!   visibility of the samples as it is. The callers pass the two constants.
//! - **Heap.** The block of the list comes from the game's heap; growth and
//!   freeing are `bt_core::collections`' (D-20).
//! - **`func_800E8A20`** hands the list to the heap's defragmenter and stores
//!   the pointer it returns. Rust allocations do not move (D-20,
//!   ARCHITECTURE §5), so [`OcclusionProbes::defrag`] has nothing to do. The
//!   oracle sees the original's call of `freelist_defrag` through a stub that
//!   returns another object of the case; the adapter makes the pool
//!   "move" there (category A).
//! - **Return values of K&R functions.** `func_800E86DC` and `func_800E87E0`
//!   are declared `int` without a `return`; no caller reads the value, so the
//!   ports return nothing. `func_800E88AC` and `func_800E88E4` are declared
//!   `int` without a `return` as well, but their callers compare the value
//!   with 1: it is what `func_800E8918` returned (an `s16`, left in `$v0`),
//!   and the ports return it as a [`Visibility`].
//! - **Out-parameters.** `func_800E8918` writes the screen position and the
//!   hit position of the sample through two pointers that may be NULL, after
//!   its last store to the probe. The port returns both with the visibility
//!   in a [`ProbeResult`]; a caller takes what it asked for.
//! - **Arguments of the callers.** `func_800E87E0` is called with extra
//!   arguments in some places (a pointer, an actor) that it never reads.
//!   `func_800E8870` takes its tolerance as a word and stores it in a float:
//!   its callers pass a float (`func_800E8870(u8, f32)`), so it is an `f32`.
//! - **Field names.** The decomp's `unk_10`, `unk_1C`, `unk_28` of a sample are
//!   the camera position at the time of the projection, the probe's
//!   position, and the point on the line from the camera through the probe
//!   at the depth the depth buffer holds (`func_800E8918` and `func_800E82EC`
//!   show it). The first twelve bytes of a probe are its position
//!   (`func_800E8830` copies a vector there), the two bytes after the mode
//!   belong to no function.
//! - **The jiggy minigame.** `func_800E82EC` asks whether the progress flag
//!   `0xD4E` or `0xD4F` is set and then calls the entry point of the jiggy
//!   minigame's overlay, once per frame. The mapping notes say the hook
//!   belongs to the caller; the port keeps it where the original has it
//!   ([`ProbeEnvironment::flag_is_set`], [`ProbeEnvironment::update_jiggy_game`]),
//!   in the original's order and with the original's short circuit.
//! - **Depth buffer pixel.** The screen position is a float; the original
//!   passes it to `func_8001A0C0` and `func_800E81E0` as an `int`, which
//!   truncates ([`truncate_to_i32`]; the position is checked to lie in
//!   `0..304` and `0..228` first, so the conversion cannot stop the game).
//! - **View slot** (`func_800E8918`). The original does not check its index
//!   (an index of 5 or more reads the next frame's sample). The port takes
//!   a `usize` and panics. The callers pass the current slot
//!   (`func_800A89F8`) or `0..4`.

use bt_core::collections::FreeListPool;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{self, Vec3};

use crate::camera::lens::{VIEW_COUNT, ViewSlots, project_to_screen};
use crate::camera::view::View;

/// The number of frames a sample is double buffered over.
pub const FRAME_COUNT: usize = 2;

/// Slots (probes) the free list has when the first probe is registered
/// (`freelist_new(sizeof(Probe), 4)`). The list grows by
/// `bt_core::collections::FREE_LIST_GROWTH` when it is full.
pub const INITIAL_PROBE_CAPACITY: i32 = 4;

/// The tolerance of a new probe, in world units.
pub const DEFAULT_TOLERANCE: f32 = 20.0;

/// The depth the depth buffer holds where nothing was drawn (the value the
/// buffer is cleared to).
pub const CLEARED_DEPTH: u16 = 0xFFFC;

/// The width of the screen the samples are checked against.
const SCREEN_WIDTH: f32 = 304.0;
/// The height of that screen.
const SCREEN_HEIGHT: f32 = 228.0;

/// The factor of the depth constant `proj_b` (a literal of the C: the
/// difference of the clip range of the projection, `2.0f`).
const PROJECTION_RANGE: f32 = 2.0;

/// The visibility of a probe in one sample: the original's `s16` state, and
/// what the queries return.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(i16)]
pub enum Visibility {
    /// Not known: not asked, outside the screen, or the view slot had no
    /// view (-1).
    Unknown = -1,
    /// The probe is hidden (0). It is the default because it is the zero
    /// of fresh memory; a registered probe starts with every sample
    /// [`Visibility::Unknown`] ([`Probe::new`]).
    #[default]
    Occluded = 0,
    /// The probe is visible (1).
    Visible = 1,
}

impl Visibility {
    /// The original's value.
    pub const fn raw(self) -> i16 {
        self as i16
    }

    /// The visibility the original's value stands for, `None` for a value
    /// the original does not store.
    pub const fn from_raw(raw: i16) -> Option<Visibility> {
        match raw {
            -1 => Some(Visibility::Unknown),
            0 => Some(Visibility::Occluded),
            1 => Some(Visibility::Visible),
            _ => None,
        }
    }
}

/// How the update decides the visibility of a probe's samples: the `s16`
/// the caller registers. The original stores any value; a value other than
/// the two constants leaves the visibility of the samples as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProbeMode(pub i16);

impl ProbeMode {
    /// *Visible* when nothing was drawn at the sample's pixel (the depth
    /// buffer holds the clear value, [`CLEARED_DEPTH`]). The lens flares use
    /// it.
    pub const BACKGROUND: ProbeMode = ProbeMode(0);
    /// *Visible* when the probe is not behind what was drawn at the pixel
    /// (within the tolerance, or nearer). The dynamic camera and the lamps'
    /// halos use it.
    pub const DEPTH: ProbeMode = ProbeMode(1);
}

/// The depth constants of one view slot in one frame, which turn a depth
/// buffer sample into a linear depth (`{proj_a, proj_b, active}` of the
/// original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ViewDepthConstants {
    /// The offset of the depth's reciprocal.
    pub proj_a: f32,
    /// The numerator of the depth's reciprocal.
    pub proj_b: f32,
    /// Whether the slot had a view when the constants were stored (the
    /// original's word, 0 or 1).
    pub active: bool,
}

/// What one probe knows about one view slot in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ProbeSample {
    /// The probe's position on the screen when it was projected.
    pub screen: [f32; 2],
    /// The probe's depth along the camera's view direction when it was
    /// projected (`func_800E3928`).
    pub distance: f32,
    /// The linear depth the depth buffer holds at the pixel, negated (set by
    /// the update in [`ProbeMode::DEPTH`]).
    pub depth: f32,
    /// The camera's position when the probe was projected.
    pub camera_position: Vec3,
    /// The probe's position when it was projected.
    pub probe_position: Vec3,
    /// The point on the line from the camera through the probe at the depth
    /// the depth buffer holds (set by the update in [`ProbeMode::DEPTH`]).
    pub hit_position: Vec3,
    /// The visibility the last update found.
    pub state: Visibility,
    /// From the projection until the next update looks at the sample (the
    /// original's `s16`, 0 or 1).
    pub pending: bool,
}

/// A probe: a point of the world and its samples (`EntryE82`, 0x244 bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Probe {
    /// The position of the world that the probe stands for.
    pub position: Vec3,
    /// How far the depth buffer's depth may lie in front of the probe's
    /// distance for the probe to count as visible.
    pub tolerance: f32,
    /// `[frame][view slot]`.
    pub samples: [[ProbeSample; VIEW_COUNT]; FRAME_COUNT],
    /// How the update decides the samples' visibility.
    pub mode: ProbeMode,
    /// The two bytes after the mode; no function reads or writes them.
    pub reserved: u16,
}

impl Probe {
    /// A probe as `func_800E8714` leaves it: zeros (`bzero`), every sample
    /// unknown, the default tolerance, the given mode.
    #[doc(alias = "func_800E8714")]
    pub fn new(mode: ProbeMode) -> Probe {
        let mut probe = Probe {
            tolerance: DEFAULT_TOLERANCE,
            mode,
            ..Probe::default()
        };
        for sample in probe.samples.iter_mut().flatten() {
            sample.state = Visibility::Unknown;
        }
        probe
    }
}

/// What [`OcclusionProbes::visibility`] answers about a probe in one view
/// slot: the return value and the two out-parameters of `func_800E8918`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProbeResult {
    /// The sample's visibility, which an earlier update has set.
    pub visibility: Visibility,
    /// The sample's screen position, as the projection left it.
    pub screen: [f32; 2],
    /// The sample's hit position.
    pub hit_position: Vec3,
}

/// What the probes ask of the rest of the game.
///
/// The methods stand for functions of other modules; they name the originals
/// and, where those are ported, the Rust item.
pub trait ProbeEnvironment: ViewSlots {
    /// The depth buffer's raw 16-bit sample at a pixel: the original's
    /// `func_8001A0C0` (`bt_platform::gfx_backend`).
    fn raw_depth(&mut self, x: i32, y: i32) -> u16;

    /// The linear depth at a pixel, decoded from the raw sample with the
    /// constants of the view: the original's `func_800E81E0` of the same TU
    /// (the mapping gives it to `bt_platform::gfx_backend`). A depth buffer
    /// that returns the linear depth needs no constants.
    fn linear_depth(&mut self, x: i32, y: i32, proj_a: f32, proj_b: f32) -> f32;

    /// Whether a progress flag is set: the original's `func_800DA298`
    /// (`bt_game::subsystems::progress`).
    fn flag_is_set(&mut self, flag: i32) -> bool;

    /// The entry point of the jiggy minigame's overlay that the update calls
    /// while one of the minigame's flags is set: the original's
    /// `_chjiggygamenew_entrypoint_2` (layer C).
    fn update_jiggy_game(&mut self);
}

/// The progress flag that starts the jiggy minigame's update.
const JIGGY_GAME_FLAG_A: i32 = 0xD4E;
/// The other progress flag that does.
const JIGGY_GAME_FLAG_B: i32 = 0xD4F;

/// The probes and the depth constants of the views.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OcclusionProbes {
    /// The probes: `D_8012D600`. `None` is NULL: no probe is registered.
    pub probes: Option<FreeListPool<Probe>>,
    /// The depth constants of each view slot, in each frame: `[frame][slot]`.
    pub views: [[ViewDepthConstants; VIEW_COUNT]; FRAME_COUNT],
    /// The frame the next samples are filed in (0 or 1): `D_8012D67C`.
    pub frame: usize,
}

impl OcclusionProbes {
    /// The state of the game's `.bss` (no probes, zeros).
    pub fn new() -> OcclusionProbes {
        OcclusionProbes::default()
    }

    fn probe_mut(&mut self, handle: u8) -> &mut Probe {
        let pool = self.probes.as_mut().expect("no probe is registered");
        &mut pool.slots[usize::from(handle)].value
    }

    /// Marks every view slot of both frames as without depth constants. The
    /// original writes the first word of ten 12-byte records starting 12
    /// bytes behind `D_8012D600`, which are the `active` words of the table.
    #[doc(alias = "func_800E829C")]
    pub fn reset_views(&mut self) {
        for view in self.views.iter_mut().flatten() {
            view.active = false;
        }
    }

    /// The update of a frame: stores the depth constants of the views,
    /// flips the frame, and resolves the pending samples against the depth
    /// buffer (see the module doc).
    #[doc(alias = "func_800E82EC")]
    pub fn update(&mut self, environment: &mut impl ProbeEnvironment) {
        // The original keeps the constant 2.0 in the variable it later uses
        // for the depth difference; the view loop runs first.
        for (slot, constants) in self.views[self.frame].iter_mut().enumerate() {
            match environment.view(slot) {
                Some(view) => {
                    let (near, far) = view.clip_range();
                    let reciprocal = 1.0 / (near - far);
                    *constants = ViewDepthConstants {
                        proj_a: -((near + far) * reciprocal),
                        proj_b: -(PROJECTION_RANGE * near * far * reciprocal),
                        active: true,
                    };
                }
                None => constants.active = false,
            }
        }
        self.frame += 1;
        if self.frame >= FRAME_COUNT {
            self.frame = 0;
        }
        if environment.flag_is_set(JIGGY_GAME_FLAG_A) || environment.flag_is_set(JIGGY_GAME_FLAG_B)
        {
            environment.update_jiggy_game();
        }
        let frame = self.frame;
        let views = self.views[frame];
        let Some(pool) = self.probes.as_mut() else {
            return;
        };
        for index in 1..pool.slots.len() {
            if !pool.is_element_alive(index as i32) {
                continue;
            }
            let probe = &mut pool.slots[index].value;
            for (slot, constants) in views.iter().enumerate() {
                resolve_sample(environment, probe, frame, slot, constants);
            }
        }
    }

    /// Frees the list of probes, if there is one.
    #[doc(alias = "func_800E86DC")]
    pub fn release_all(&mut self) {
        self.probes = None;
    }

    /// Registers a probe in the given mode and returns its handle. The first
    /// probe creates the list ([`INITIAL_PROBE_CAPACITY`]); a full list grows.
    #[doc(alias = "func_800E8714")]
    pub fn register(&mut self, mode: ProbeMode) -> u8 {
        let pool = self
            .probes
            .get_or_insert_with(|| FreeListPool::new(INITIAL_PROBE_CAPACITY));
        let (handle, slot) = pool.take_slot();
        *slot = Probe::new(mode);
        handle as u8
    }

    /// Removes a probe. When it was the last one the list is freed.
    #[doc(alias = "func_800E87E0")]
    pub fn unregister(&mut self, handle: u8) {
        let pool = self.probes.as_mut().expect("no probe is registered");
        pool.erase(i32::from(handle));
        if pool.used_count() == 0 {
            self.probes = None;
        }
    }

    /// Sets the position of a probe.
    #[doc(alias = "func_800E8830")]
    pub fn set_position(&mut self, handle: u8, position: &Vec3) {
        self.probe_mut(handle).position = *position;
    }

    /// Sets the tolerance of a probe.
    #[doc(alias = "func_800E8870")]
    pub fn set_tolerance(&mut self, handle: u8, tolerance: f32) {
        self.probe_mut(handle).tolerance = tolerance;
    }

    /// The visibility of a probe on the screen of the slot that is drawn
    /// now, and the probe's screen position.
    #[doc(alias = "func_800E88AC")]
    pub fn visibility_on_current_slot_with_screen(
        &mut self,
        environment: &mut impl ProbeEnvironment,
        current_view: &View,
        handle: u8,
    ) -> (Visibility, [f32; 2]) {
        let slot = environment.current();
        let result = self.visibility(environment, current_view, handle, slot);
        (result.visibility, result.screen)
    }

    /// The visibility of a probe on the screen of the slot that is drawn
    /// now.
    #[doc(alias = "func_800E88E4")]
    pub fn visibility_on_current_slot(
        &mut self,
        environment: &mut impl ProbeEnvironment,
        current_view: &View,
        handle: u8,
    ) -> Visibility {
        let slot = environment.current();
        self.visibility(environment, current_view, handle, slot)
            .visibility
    }

    /// Projects a probe to the screen of a view slot, files the projection
    /// in the sample of the current frame if the probe is in front of the
    /// camera and on the screen, and returns the visibility of the sample
    /// (set by an earlier [`OcclusionProbes::update`]) with its screen and
    /// hit position.
    ///
    /// `current_view` is the view of `core2/1EBCFC0.c` (`D_8012D500`), which
    /// gives the camera position and the depth.
    ///
    /// # Panics
    ///
    /// For a slot outside `0..5`, a handle outside the list, or without a
    /// list (the original reads wild memory or address 0).
    #[doc(alias = "func_800E8918")]
    pub fn visibility(
        &mut self,
        environment: &mut impl ProbeEnvironment,
        current_view: &View,
        handle: u8,
        slot: usize,
    ) -> ProbeResult {
        assert!(slot < VIEW_COUNT, "the viewport is not a view slot");
        let frame = self.frame;
        let probe = self.probe_mut(handle);
        let world = probe.position;
        let sample = &mut probe.samples[frame][slot];
        // The original clears the flag only where it is set.
        sample.pending = false;
        let mut screen = sample.screen;
        let projection = project_to_screen(environment, slot, &world, &mut screen);
        sample.screen = screen;
        if projection.in_front && projection.on_screen {
            let mut offset = Vec3::default();
            sample.distance = current_view.depth_of(&world, &mut offset);
            sample.camera_position = current_view.position();
            sample.probe_position = world;
            sample.pending = true;
        }
        ProbeResult {
            visibility: sample.state,
            screen: sample.screen,
            hit_position: sample.hit_position,
        }
    }

    /// Hands the list to the heap's defragmenter, which may move it. Nothing
    /// moves in Rust, so there is nothing to do.
    #[doc(alias = "func_800E8A20")]
    pub fn defrag(&mut self) {}
}

/// Resolves the sample of a probe at `[frame][slot]` against the depth
/// buffer: the body of the update's inner loop.
fn resolve_sample(
    environment: &mut impl ProbeEnvironment,
    probe: &mut Probe,
    frame: usize,
    slot: usize,
    constants: &ViewDepthConstants,
) {
    let (tolerance, mode) = (probe.tolerance, probe.mode);
    let sample = &mut probe.samples[frame][slot];
    sample.state = match sample_pixel(sample, constants) {
        None => Visibility::Unknown,
        Some(pixel) => match mode {
            ProbeMode::DEPTH => depth_visibility(environment, sample, tolerance, pixel, constants),
            ProbeMode::BACKGROUND => {
                if environment.raw_depth(pixel.0, pixel.1) == CLEARED_DEPTH {
                    Visibility::Visible
                } else {
                    Visibility::Occluded
                }
            }
            ProbeMode(_) => sample.state,
        },
    };
    sample.pending = false;
}

/// The pixel of the depth buffer the update reads for a sample, or `None`
/// when the sample is not pending, its view slot had no view, or it lies
/// outside the screen.
///
/// The bounds test keeps the original's negated comparisons: a NaN cannot
/// come from arithmetic in the running game (it stops the console), so the
/// two forms are the same for every value the game can hold.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn sample_pixel(sample: &ProbeSample, constants: &ViewDepthConstants) -> Option<(i32, i32)> {
    if !sample.pending || !constants.active {
        return None;
    }
    let [x, y] = sample.screen;
    let on_screen = !(x < 0.0) && !(x >= SCREEN_WIDTH) && !(y < 0.0) && !(y >= SCREEN_HEIGHT);
    // The pixel is checked to lie on the screen: the conversions cannot stop
    // the game.
    on_screen.then(|| (truncate_to_i32(x), truncate_to_i32(y)))
}

/// The visibility of a sample in [`ProbeMode::DEPTH`]: stores the depth the
/// buffer holds at the pixel and the hit position, and compares the depth
/// with the probe's distance.
///
/// The comparison is the original's: occluded only when the difference is
/// not within the tolerance and the probe lies behind (`!(a < b)` keeps the
/// original's result for a NaN tolerance).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn depth_visibility(
    environment: &mut impl ProbeEnvironment,
    sample: &mut ProbeSample,
    tolerance: f32,
    (x, y): (i32, i32),
    constants: &ViewDepthConstants,
) -> Visibility {
    let depth = -environment.linear_depth(x, y, constants.proj_a, constants.proj_b);
    let difference = sample.distance - depth;
    sample.depth = depth;
    vec3::subtract(
        &mut sample.hit_position,
        &sample.probe_position,
        &sample.camera_position,
    );
    vec3::scale_assign(&mut sample.hit_position, sample.depth / sample.distance);
    vec3::add_assign(&mut sample.hit_position, &sample.camera_position);
    if !(abs_f32(difference) < tolerance) && difference > 0.0 {
        Visibility::Occluded
    } else {
        Visibility::Visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::lens::{ViewportRect, ViewportSize};

    /// An environment without views (every slot is empty) unless `view` is
    /// set, which every slot then has.
    #[derive(Default)]
    struct Empty {
        view: Option<View>,
        flags: Vec<i32>,
        jiggy_updates: u32,
        raw: u16,
        linear: f32,
    }

    impl ViewSlots for Empty {
        fn viewport(&mut self, _: usize) -> ViewportRect {
            ViewportRect::default()
        }
        fn full_viewport(&mut self, _: usize) -> ViewportRect {
            ViewportRect::default()
        }
        fn set_fov(&mut self, _: usize, _: f32) {}
        fn fov(&mut self, _: usize) -> f32 {
            0.0
        }
        fn current(&mut self) -> usize {
            0
        }
        fn view(&mut self, _: usize) -> Option<&View> {
            self.view.as_ref()
        }
        fn viewport_size(&mut self, _: usize) -> Option<ViewportSize> {
            None
        }
    }

    impl ProbeEnvironment for Empty {
        fn raw_depth(&mut self, _: i32, _: i32) -> u16 {
            self.raw
        }
        fn linear_depth(&mut self, _: i32, _: i32, _: f32, _: f32) -> f32 {
            self.linear
        }
        fn flag_is_set(&mut self, flag: i32) -> bool {
            self.flags.contains(&flag)
        }
        fn update_jiggy_game(&mut self) {
            self.jiggy_updates += 1;
        }
    }

    /// Makes the sample `[frame][0]` of a probe pending at a pixel on the
    /// screen, with depth constants for its slot.
    fn pending_sample(probes: &mut OcclusionProbes, handle: u8, frame: usize) -> &mut ProbeSample {
        probes.views[frame][0].active = true;
        let sample = &mut probes.probe_mut(handle).samples[frame][0];
        sample.pending = true;
        sample.screen = [10.0, 20.0];
        sample
    }

    #[test]
    fn registering_creates_the_list_and_the_last_unregister_frees_it() {
        let mut probes = OcclusionProbes::new();
        let first = probes.register(ProbeMode::DEPTH);
        assert_eq!(first, 1);
        assert_eq!(probes.probes.as_ref().map(FreeListPool::capacity), Some(5));
        let second = probes.register(ProbeMode::BACKGROUND);
        assert_eq!(second, 2);
        let probe = probes.probe_mut(first);
        assert_eq!(probe.tolerance, DEFAULT_TOLERANCE);
        assert_eq!(probe.mode, ProbeMode::DEPTH);
        assert_eq!(probe.samples[1][4].state, Visibility::Unknown);
        probes.unregister(first);
        assert!(probes.probes.is_some());
        probes.unregister(second);
        assert!(probes.probes.is_none());
    }

    #[test]
    fn a_full_list_grows_by_ten_slots() {
        let mut probes = OcclusionProbes::new();
        for expected in 1..=5 {
            assert_eq!(probes.register(ProbeMode::DEPTH), expected);
        }
        assert_eq!(probes.probes.as_ref().map(FreeListPool::capacity), Some(15));
    }

    #[test]
    fn the_update_flips_the_frame_and_clears_pending_samples() {
        let mut probes = OcclusionProbes::new();
        let handle = probes.register(ProbeMode::DEPTH);
        probes.frame = 0;
        probes.probe_mut(handle).samples[1][2].pending = true;
        probes.probe_mut(handle).samples[1][2].state = Visibility::Visible;
        let mut environment = Empty::default();
        probes.update(&mut environment);
        assert_eq!(probes.frame, 1);
        // The slot has no view, so the sample is unknown and no longer pending.
        let sample = probes.probe_mut(handle).samples[1][2];
        assert_eq!((sample.state, sample.pending), (Visibility::Unknown, false));
        probes.update(&mut environment);
        assert_eq!(probes.frame, 0);
    }

    #[test]
    fn the_jiggy_minigame_is_updated_while_either_flag_is_set() {
        let mut probes = OcclusionProbes::new();
        let mut environment = Empty::default();
        probes.update(&mut environment);
        assert_eq!(environment.jiggy_updates, 0);
        environment.flags.push(JIGGY_GAME_FLAG_B);
        probes.update(&mut environment);
        assert_eq!(environment.jiggy_updates, 1);
    }

    #[test]
    fn the_background_mode_is_visible_where_the_buffer_is_cleared() {
        let mut probes = OcclusionProbes::new();
        let handle = probes.register(ProbeMode::BACKGROUND);
        pending_sample(&mut probes, handle, 1);
        let mut environment = Empty {
            raw: CLEARED_DEPTH,
            ..Empty::default()
        };
        probes.update(&mut environment);
        assert_eq!(
            probes.probe_mut(handle).samples[1][0].state,
            Visibility::Visible
        );
        pending_sample(&mut probes, handle, 0);
        environment.raw = CLEARED_DEPTH - 1;
        probes.update(&mut environment);
        assert_eq!(
            probes.probe_mut(handle).samples[0][0].state,
            Visibility::Occluded
        );
    }

    #[test]
    fn the_depth_mode_compares_with_the_tolerance() {
        let mut probes = OcclusionProbes::new();
        let handle = probes.register(ProbeMode::DEPTH);
        pending_sample(&mut probes, handle, 1).distance = 100.0;
        // The depth buffer says 75: the probe is 25 behind, beyond the
        // tolerance of 20.
        let mut environment = Empty {
            linear: -75.0,
            ..Empty::default()
        };
        probes.update(&mut environment);
        let sample = probes.probe_mut(handle).samples[1][0];
        assert_eq!((sample.state, sample.depth), (Visibility::Occluded, 75.0));
        // 15 behind is within the tolerance; 25 in front is nearer.
        for (depth, frame) in [(-85.0, 0), (-125.0, 1)] {
            pending_sample(&mut probes, handle, frame).distance = 100.0;
            environment.linear = depth;
            probes.update(&mut environment);
            let state = probes.probe_mut(handle).samples[frame][0].state;
            assert_eq!(state, Visibility::Visible, "depth {depth}");
        }
    }

    #[test]
    fn another_mode_leaves_the_visibility() {
        let mut probes = OcclusionProbes::new();
        let handle = probes.register(ProbeMode(2));
        pending_sample(&mut probes, handle, 1).state = Visibility::Visible;
        probes.update(&mut Empty::default());
        let sample = probes.probe_mut(handle).samples[1][0];
        assert_eq!((sample.state, sample.pending), (Visibility::Visible, false));
    }

    #[test]
    fn the_update_resolves_probes_beyond_the_handles_range() {
        let mut probes = OcclusionProbes::new();
        for _ in 0..300 {
            probes.register(ProbeMode::BACKGROUND);
        }
        probes.views[1][0].active = true;
        let pool = probes.probes.as_mut().expect("the list");
        let sample = &mut pool.slots[260].value.samples[1][0];
        sample.pending = true;
        sample.screen = [10.0, 20.0];
        probes.update(&mut Empty {
            raw: CLEARED_DEPTH,
            ..Empty::default()
        });
        let pool = probes.probes.as_ref().expect("the list");
        assert_eq!(
            pool.slots[260].value.samples[1][0].state,
            Visibility::Visible
        );
        // Slot 4 (260 as a byte) had nothing pending.
        assert_eq!(pool.slots[4].value.samples[1][0].state, Visibility::Unknown);
    }

    #[test]
    fn the_visibility_returns_the_sample_and_clears_its_pending_flag() {
        let mut probes = OcclusionProbes::new();
        let handle = probes.register(ProbeMode::DEPTH);
        let sample = &mut probes.probe_mut(handle).samples[0][3];
        sample.pending = true;
        sample.state = Visibility::Visible;
        sample.hit_position = Vec3::new(1.0, 2.0, 3.0);
        sample.screen = [7.0, 8.0];
        let mut environment = Empty {
            view: Some(View::zeroed()),
            ..Empty::default()
        };
        let result = probes.visibility(&mut environment, &View::zeroed(), handle, 3);
        assert_eq!(result.visibility, Visibility::Visible);
        assert_eq!(result.hit_position, Vec3::new(1.0, 2.0, 3.0));
        // The probe sits on the camera, not in front of it: the projection
        // sets the screen position to zeros and the sample stays unfiled.
        assert_eq!(result.screen, [0.0, 0.0]);
        assert!(!probes.probe_mut(handle).samples[0][3].pending);
    }

    #[test]
    fn the_raw_visibility_is_the_originals_value() {
        for visibility in [
            Visibility::Unknown,
            Visibility::Occluded,
            Visibility::Visible,
        ] {
            assert_eq!(Visibility::from_raw(visibility.raw()), Some(visibility));
        }
        assert_eq!(Visibility::Unknown.raw(), -1);
        assert_eq!(Visibility::from_raw(2), None);
    }
}
