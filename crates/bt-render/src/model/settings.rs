//! The per-draw settings of the model renderer, and the render context the
//! draw entry fills for the geometry commands and the draw callbacks.
//!
//! Ported from `core2/1EB5E70.c` (decomp `dd255b2`): the setters and getters
//! of the renderer's globals, the reset that clears them after every draw
//! (`func_800DE318`), and the accessors that the draw callbacks use to read
//! the render context. The geometry commands of the same TU are
//! [`super::geometry`]; its draw entry is not ported yet.
//!
//! # What the original does
//!
//! Before it draws a model, the game's code sets what is special about this
//! draw through a family of tiny functions: the draw distance, whether the
//! frustum is tested, a colour, a lighting callback, the table of geometry
//! commands, a pose, an extra transform, which parts of the model a selector
//! shows. They write about 40 globals. The draw entry reads them, and
//! `func_800DE318` clears most of them again at the end of every draw, so the
//! next draw starts from the defaults.
//!
//! The port keeps them in one struct, [`DrawSettings`], that the owner of the
//! renderer holds and passes to the draw. A setter is a method of it. The
//! globals that the original keeps in the 0x3C bytes at `D_8012C948` (the
//! pointers and the scale that the callbacks and the geometry commands read)
//! are the [`RenderContext`] inside it.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_8012C824` | [`DrawSettings::bone_matrix_variant`] |
//! | `D_8012C828` | [`DrawSettings::frustum_test`] |
//! | `D_8012C82C` | [`DrawSettings::draw_distance`] |
//! | `D_8012C830` | [`DrawSettings::draw_distance_scale`] |
//! | `D_8012C834` | [`DrawSettings::distance_fade`] |
//! | `D_8012C838` | [`DrawSettings::callbacks_enabled`] |
//! | `D_8012C83C` | [`DrawSettings::color_mode`] |
//! | `D_8012C840` | [`DrawSettings::bone_matrices`] |
//! | `D_8012C844` | [`DrawSettings::point_buffer`] |
//! | `D_8012C848` | [`DrawSettings::zone_state`] |
//! | `D_8012C850` | [`DrawSettings::part_selectors`] |
//! | `D_8012C940` | [`DrawSettings::visible`] |
//! | `D_8012C948` | [`DrawSettings::context`] |
//! | `D_8012C988` | [`DrawSettings::prim_color`], [`DrawSettings::env_color`] (`D_8012C9A4` is its alpha) |
//! | `D_8012C9A8`, `D_8012C9AC` | [`DrawSettings::pre_draw_hook`] |
//! | `D_8012C9B0`, `D_8012C9B4` | [`DrawSettings::post_draw_hook`] |
//! | `D_8012C9B8`, `D_8012C9BC`, `D_8012C9C8` | [`DrawSettings::extra_transform`] |
//! | `D_8012CA08`, `D_8012CA0C`, `D_8012CA11` | [`DrawSettings::callback_args`], [`DrawSettings::callback_set`] |
//! | `D_8012CA18`, `D_8012CA1C`, `D_8012CA20` | [`DrawSettings::model_override`] |
//! | `D_8012CA28`, `D_80122DC8` to `D_80122DEC` | [`DrawSettings::render_mode`], [`DrawSettings::render_mode_lists`] |
//! | `D_8012CA38` | [`DrawSettings::lod_selector`] |
//! | `D_8012CF8C` | [`DrawSettings::geometry_table`] |
//!
//! # Not ported
//!
//! `func_800DF874` hands the pose container `D_8012C840` and the light set
//! to the heap defragmentation (`func_800AE5F0`, `func_8010E358`), which is
//! replaced by Rust ownership (D-20); it is dropped with its call in the
//! map's defragmentation.
//!
//! # Equivalence decisions
//!
//! - **Pointers to model data** (the texture, display-list and vertex blocks
//!   of a model, the packed vertices of an instance, the zones, the extra
//!   section) are [`ModelAddress`] values: the original's pointer word. The
//!   renderer never computes with them except to add a byte offset, and
//!   reads through them only via
//!   the model-memory environment of the geometry commands, which the owner of the
//!   model data implements. A setter stores the word as it is.
//! - **Callbacks** (`D_8012C9A8`, `D_8012C9B0`, `D_8012CA08`) are function
//!   pointers of the original. The port stores the word as a [`DrawHook`], an
//!   id the owner of the callbacks resolves
//!   (the draw environment); a zero word is no
//!   hook. The reset clears the two hooks and keeps their arguments, as the
//!   original does.
//! - **Types of the original.** Several setters are declared `int` and have
//!   no `return`; the value is whatever the compiler left in a register, and
//!   no caller reads it (the callers of the decomp, (assumption A)). The port returns
//!   nothing, except for `func_800DF428`, which returns the old distance as
//!   its comment says.
//! - **Bounds.** The selector array has 60 entries (a model's part
//!   selectors); the original does not check an index. The port panics for
//!   an index outside it (a bug of the game, latent: the callers pass
//!   constants below 60 and the model data's indices).
//! - **Booleans.** `D_8012C828` and `D_8012C838` only ever hold 0 or 1 (their
//!   setters and the reset store those), so they are `bool`. `D_8012C83C`
//!   holds 0 to 3 ([`ColorMode`]). `D_8012C834` (the distance fade) keeps
//!   the word its setter stores (any value; the draw tests it against 0,
//!   [`DrawSettings::fades_with_distance`]).
//! - **Zero for none.** The zone state and the animated-texture slot are
//!   `Option`s of a non-zero value: the original's 0 is `None`, and the
//!   setters take the original's number. The model override stays a number:
//!   a draw without a model asks the asset cache for it even when it is 0.
//! - **Index into the tables.** The table of geometry commands is chosen by
//!   [`GeometryTable`] (0 to 2); the original's table has three more entries
//!   that are NULL, which no caller selects.

use std::num::{NonZeroI32, NonZeroU8, NonZeroU32};

use bt_assets::model::{Model, Section};
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::Vec3;

use crate::camera::current::MatrixSlot;
use crate::gfx::display_list::{Address, StaticData};

/// An address of the game's model data (the pointer word of the original).
///
/// The renderer only adds byte offsets to it and hands it to the
/// environment that owns the data; it never uses it as a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ModelAddress(pub u32);

impl ModelAddress {
    /// The original's pointer word: the address, or 0 for NULL.
    pub const fn word(self) -> u32 {
        self.0
    }

    /// The address `bytes` further on (a node, a vertex, a display list;
    /// wrapping as the pointer arithmetic of the original does).
    pub const fn offset(self, bytes: i32) -> ModelAddress {
        ModelAddress(self.0.wrapping_add_signed(bytes))
    }

    /// The address a pointer word names; `None` for NULL.
    pub const fn from_word(word: u32) -> Option<ModelAddress> {
        if word == 0 {
            None
        } else {
            Some(ModelAddress(word))
        }
    }
}

/// The id of a callback of the original (its function pointer), which the
/// environment resolves. Never 0: no callback is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DrawHook(NonZeroU32);

impl DrawHook {
    /// The hook a function-pointer word names; `None` for NULL.
    pub const fn from_word(word: u32) -> Option<DrawHook> {
        match NonZeroU32::new(word) {
            Some(word) => Some(DrawHook(word)),
            None => None,
        }
    }

    /// The function-pointer word.
    pub const fn word(self) -> u32 {
        self.0.get()
    }
}

impl HookSlot {
    /// The function-pointer word of the slot's callback, or 0 for none.
    pub fn callback_word(&self) -> u32 {
        self.callback.map_or(0, DrawHook::word)
    }
}

/// A hook and the argument it is called with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HookSlot {
    /// What is called; `None` for nothing.
    pub callback: Option<DrawHook>,
    /// The argument.
    pub argument: i32,
}

/// The handle of the pose container (the bone matrices of the model being
/// drawn), which the runtime part of `bt_render::model` owns. The original's
/// pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoneMatricesHandle(pub u32);

/// The lighting callback sets the game chooses by number (records of the
/// table `D_80123030`, whose set 0 is the environment map's). Named by what
/// the actors' lighting chooses them for; which vertex lighting mode each
/// holds is open in the mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingCallbacks {
    /// Lit by lights: a light set (the player's, the actors' collector) or a
    /// count of lights.
    Lit = 1,
    /// A flat-lit actor.
    Flat = 2,
    /// An actor whose mode is negative.
    NegativeMode = 3,
}

impl LightingCallbacks {
    /// The number of the set ([`DrawSettings::callback_set`]).
    pub fn set(self) -> u8 {
        self as u8
    }
}

/// The handle of a model point buffer ([`ModelPoints`](super::points::ModelPoints))
/// that the geometry commands store into during one draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModelPointsHandle(pub u32);

/// How the draw colours the model (`D_8012C83C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    /// The primitive and environment colours are white and opaque.
    #[default]
    Off,
    /// Both colours are given ([`DrawSettings::set_colors`]).
    PrimAndEnv,
    /// The environment colour is given ([`DrawSettings::set_env_color`]).
    Env,
    /// The primitive colour is one value in all four channels
    /// ([`DrawSettings::set_fade_color`]).
    Fade,
}

impl ColorMode {
    /// The original's number.
    pub const fn number(self) -> i32 {
        match self {
            ColorMode::Off => 0,
            ColorMode::PrimAndEnv => 1,
            ColorMode::Env => 2,
            ColorMode::Fade => 3,
        }
    }

    /// The mode a number names; `None` outside 0 to 3.
    pub const fn from_number(number: i32) -> Option<ColorMode> {
        match number {
            0 => Some(ColorMode::Off),
            1 => Some(ColorMode::PrimAndEnv),
            2 => Some(ColorMode::Env),
            3 => Some(ColorMode::Fade),
            _ => None,
        }
    }
}

/// Which table of geometry-command handlers the draw uses
/// (`D_8012CF8C`, chosen from `D_80123198`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GeometryTable {
    /// The model's own coordinates: the usual table.
    #[default]
    Local,
    /// Positions scaled by the draw's scale.
    Scaled,
    /// Positions scaled and moved to the model's position.
    ScaledAndMoved,
}

impl GeometryTable {
    /// The table `index` of the original's list; `None` for an index the
    /// original has no table for.
    pub const fn from_index(index: i32) -> Option<GeometryTable> {
        match index {
            0 => Some(GeometryTable::Local),
            1 => Some(GeometryTable::Scaled),
            2 => Some(GeometryTable::ScaledAndMoved),
            _ => None,
        }
    }

    /// The original's index.
    pub const fn index(self) -> i32 {
        match self {
            GeometryTable::Local => 0,
            GeometryTable::Scaled => 1,
            GeometryTable::ScaledAndMoved => 2,
        }
    }
}

/// The extra transform applied to the model after its position and rotation
/// (`D_8012C9B8`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ExtraTransform {
    /// None.
    #[default]
    None,
    /// A rotation about the three axes (pitch, yaw, roll).
    Rotation(Vec3),
    /// A scale along the three axes.
    Scale(Vec3),
    /// A matrix applied to the stack.
    Matrix(Mat4),
}

/// The render context: what the draw entry has set up for the geometry
/// commands and the callbacks of the draw in progress (the 0x3C bytes at
/// `D_8012C948`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RenderContext {
    /// The draw's scale (`+0x00`).
    pub scale: f32,
    /// The model's position (`+0x04`, the draw's local copy).
    pub position: Vec3,
    /// The model's rotation if the draw was given one (`+0x08`).
    pub rotation: Option<Vec3>,
    /// The extra transform argument of the draw (`+0x0C`).
    pub extra_transform: Option<Vec3>,
    /// The rotation of [`ExtraTransform::Rotation`] while it is set
    /// (`+0x10`).
    pub extra_rotation: Option<Vec3>,
    /// The texture block (`+0x14`).
    pub texture_block: Option<ModelAddress>,
    /// The display-list block (`+0x18`).
    pub gfx_block: Option<ModelAddress>,
    /// The vertex block (`+0x1C`).
    pub vertex_block: Option<ModelAddress>,
    /// The bone matrices the geometry commands use (`+0x20`).
    pub bone_matrices: Option<BoneMatricesHandle>,
    /// The slot of the model's animated textures (`+0x24`, 0 for none).
    pub anim_texture_slot: Option<NonZeroU8>,
    /// The zones of the model (`+0x28`).
    pub zone_block: Option<ModelAddress>,
    /// The packed vertices of the instance that the lighting callbacks read
    /// (`+0x2C`).
    pub packed_vertices: Option<ModelAddress>,
    /// The vertex normals of the model (`+0x30`).
    pub vertex_normals: Option<ModelAddress>,
    /// The model's section at `+0x28`, which the draw entry passes to the
    /// animation overlay (`+0x34`).
    pub anim_block: Option<ModelAddress>,
    /// The bone matrices of a skinned model in the frame's matrix pool
    /// (`+0x38`).
    pub skin_matrices: Option<MatrixSlot>,
}

/// The number of part selectors a model has.
pub const PART_SELECTOR_COUNT: usize = 60;

/// How many render modes the table has: the four modes of the game and the
/// one a caller can install ([`DrawSettings::set_custom_render_mode`]).
pub const RENDER_MODE_COUNT: usize = 5;

/// The render mode a caller can install ([`DrawSettings::set_custom_render_mode`]).
pub const CUSTOM_RENDER_MODE: usize = 4;

/// The level-of-detail selector (`D_8012CA38`): the level the draw shows,
/// and the levels the geometry walk has counted so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LodSelector {
    /// The level to draw, counted from 1; 0 to choose by distance.
    pub level: i16,
    /// The level-of-detail nodes the walk has passed.
    pub seen: i16,
}

/// The render-mode lists of one mode: the display list that sets the
/// blender for an opaque draw and the one for a translucent draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderModeLists {
    /// The list for an opaque model.
    pub opaque: Address,
    /// The list for a translucent model.
    pub translucent: Address,
}

/// The render modes of the game, by number: the lists of the build's table
/// (`D_80122DC8` and the words after it). [`CUSTOM_RENDER_MODE`] starts as
/// mode 0.
fn default_render_modes() -> [RenderModeLists; RENDER_MODE_COUNT] {
    let lists = |opaque, translucent| RenderModeLists {
        opaque: Address::Static(opaque),
        translucent: Address::Static(translucent),
    };
    [
        lists(
            StaticData::ModelOpaqueModes0,
            StaticData::ModelTranslucentModes0,
        ),
        lists(
            StaticData::ModelOpaqueModes1,
            StaticData::ModelTranslucentModes1,
        ),
        lists(
            StaticData::ModelOpaqueModes2,
            StaticData::ModelTranslucentModes2,
        ),
        lists(
            StaticData::ModelOpaqueModes3,
            StaticData::ModelTranslucentModes3,
        ),
        lists(
            StaticData::ModelOpaqueModes0,
            StaticData::ModelTranslucentModes0,
        ),
    ]
}

/// The number of reflection look-ats the renderer keeps: the display list of
/// a frame points to the one of each model drawn with environment mapping, so
/// they form a ring (`D_8012CA40`, 0x400 bytes of 32).
pub const LOOK_AT_SLOT_COUNT: usize = 32;

/// The ring of reflection look-ats and the eye position they are built for
/// (`D_8012CA40`, its cursor `D_8012CE40` with its end, and the eye
/// `D_8012CE48`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LookAtRing {
    /// The slot the next model with environment mapping uses (the original
    /// keeps a pointer into the ring), 0 to 31.
    pub next_slot: usize,
    /// The camera's position, the eye of the look-at.
    pub eye: Vec3,
}

/// What the start and the end of the renderer ask of the rest of the game:
/// the pose container and the light set the renderer uses.
///
/// The methods stand for functions of other modules, called in the original's
/// order; their documents name the originals.
pub trait RendererLifecycle {
    /// Frees the pose container (the original's `func_800ADF5C`, of the
    /// runtime part of `bt_render::model`); called also when there is none.
    fn free_bone_matrices(&mut self, handle: Option<BoneMatricesHandle>);
    /// Makes a pose container (the original's `func_800ADF98`).
    fn create_bone_matrices(&mut self) -> Option<BoneMatricesHandle>;
    /// Frees the light set of the lighting callbacks (the original's
    /// `func_8010E390`, `bt_render::lighting`).
    fn free_light_set(&mut self);
    /// Makes the light set of the lighting callbacks (the original's
    /// `func_8010E334`).
    fn create_light_set(&mut self);
}

/// The settings of the next draw of a model, and the state the draw leaves.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawSettings {
    /// Which variant of the pose the bone matrices are made for; 0 for the
    /// usual one.
    pub bone_matrix_variant: i32,
    /// Whether the draw tests the model's sphere against the frustum.
    pub frustum_test: bool,
    /// The distance beyond which the model is not drawn.
    pub draw_distance: f32,
    /// A factor on the draw distance of a model that is far away.
    pub draw_distance_scale: f32,
    /// The word that turns on the fade over the last 700 units of the draw
    /// distance: any value but 0 ([`DrawSettings::fades_with_distance`]).
    pub distance_fade: i32,
    /// Whether the render callbacks of [`DrawSettings::callback_set`] run.
    pub callbacks_enabled: bool,
    /// How the model is coloured.
    pub color_mode: ColorMode,
    /// The pose container of the model being drawn; none until it is made.
    pub bone_matrices: Option<BoneMatricesHandle>,
    /// The buffer the point commands store into during this draw.
    pub point_buffer: Option<ModelPointsHandle>,
    /// The zone state of the model (`D_8012C848`, 0 for none).
    pub zone_state: Option<NonZeroI32>,
    /// The part selectors: entry `i` says which child of the select command
    /// `i` is drawn (a negative value is a bit mask of children).
    pub part_selectors: [i32; PART_SELECTOR_COUNT],
    /// Whether the last draw was inside the view.
    pub visible: bool,
    /// The render context.
    pub context: RenderContext,
    /// The primitive colour: red, green, blue, alpha.
    pub prim_color: [i32; 4],
    /// The environment colour: red, green, blue, alpha.
    pub env_color: [i32; 4],
    /// Called before the draw.
    pub pre_draw_hook: HookSlot,
    /// Called after the draw.
    pub post_draw_hook: HookSlot,
    /// The extra transform of the draw.
    pub extra_transform: ExtraTransform,
    /// The two arguments of the render callbacks.
    pub callback_args: [i32; 2],
    /// Which set of render callbacks the draw runs.
    pub callback_set: u8,
    /// A model to draw instead of the one given (an asset id), 0 for none.
    pub model_override: i32,
    /// The draw radius of the model override.
    pub override_draw_radius: f32,
    /// The bounding radius of the model override.
    pub override_bounding_radius: f32,
    /// The render mode: an index into [`DrawSettings::render_mode_lists`].
    pub render_mode: i32,
    /// The lists of the render modes.
    pub render_mode_lists: [RenderModeLists; RENDER_MODE_COUNT],
    /// The level-of-detail selector.
    pub lod_selector: LodSelector,
    /// The table of geometry-command handlers.
    pub geometry_table: GeometryTable,
    /// The reflection look-ats.
    pub look_at_ring: LookAtRing,
}

impl Default for DrawSettings {
    /// The state of a game that has not drawn a model yet: the memory is
    /// zero, except for the render-mode table, which is data of the build
    /// (a model draw resets the rest to the defaults the reset gives).
    fn default() -> DrawSettings {
        DrawSettings {
            bone_matrix_variant: 0,
            frustum_test: false,
            draw_distance: 0.0,
            draw_distance_scale: 0.0,
            distance_fade: 0,
            callbacks_enabled: false,
            color_mode: ColorMode::Off,
            bone_matrices: None,
            point_buffer: None,
            zone_state: None,
            part_selectors: [0; PART_SELECTOR_COUNT],
            visible: false,
            context: RenderContext::default(),
            prim_color: [0; 4],
            env_color: [0; 4],
            pre_draw_hook: HookSlot::default(),
            post_draw_hook: HookSlot::default(),
            extra_transform: ExtraTransform::None,
            callback_args: [0; 2],
            callback_set: 0,
            model_override: 0,
            override_draw_radius: 0.0,
            override_bounding_radius: 0.0,
            render_mode: 0,
            render_mode_lists: default_render_modes(),
            lod_selector: LodSelector::default(),
            geometry_table: GeometryTable::Local,
            look_at_ring: LookAtRing::default(),
        }
    }
}

/// The draw distance that the reset restores.
pub const DEFAULT_DRAW_DISTANCE: f32 = 30000.0;

impl DrawSettings {
    /// The place of a selector index.
    ///
    /// # Panics
    ///
    /// If the index is outside the 60 selectors, where the original reads or
    /// writes the globals behind the array.
    fn selector_place(index: i32) -> usize {
        match usize::try_from(index) {
            Ok(place) if place < PART_SELECTOR_COUNT => place,
            _ => panic!("part selector {index} is outside the {PART_SELECTOR_COUNT} selectors"),
        }
    }

    /// Clears the settings of a draw: what the draw entry does after every
    /// draw, and what the pause of the renderer does (`func_800DF38C`).
    ///
    /// The distance, the frustum test, the fade, the callbacks, the colour
    /// mode, the point buffer, the zone state, the context's pointers (not
    /// its scale, position or rotation), the hooks (not their arguments),
    /// the extra transform, the model override, the render mode, the
    /// level-of-detail selector and the geometry table go back to their
    /// defaults, the colours to a transparent primitive colour and an opaque
    /// white environment colour, and selector 1 to 1 and selector 2 to 0. The
    /// other selectors, the visibility, the last colour arguments, the render
    /// callbacks and the render-mode table stay.
    #[doc(alias = "func_800DE318")]
    pub fn reset(&mut self) {
        self.bone_matrix_variant = 0;
        self.draw_distance = DEFAULT_DRAW_DISTANCE;
        self.frustum_test = true;
        self.draw_distance_scale = 1.0;
        self.distance_fade = 0;
        self.callbacks_enabled = false;
        self.color_mode = ColorMode::Off;
        self.point_buffer = None;
        self.zone_state = None;
        let context = &mut self.context;
        context.gfx_block = None;
        context.bone_matrices = None;
        context.texture_block = None;
        context.anim_texture_slot = None;
        context.vertex_block = None;
        context.zone_block = None;
        context.vertex_normals = None;
        context.anim_block = None;
        context.packed_vertices = None;
        context.skin_matrices = None;
        self.pre_draw_hook.callback = None;
        self.post_draw_hook.callback = None;
        self.extra_transform = ExtraTransform::None;
        self.model_override = 0;
        self.render_mode = 0;
        self.lod_selector = LodSelector::default();
        self.geometry_table = GeometryTable::Local;
        self.set_part_selector(1, 1);
        self.set_part_selector(2, 0);
        self.prim_color = [0; 4];
        self.env_color = [0xFF; 4];
    }

    /// The pose variant for the next draw's bone matrices
    /// (`D_8012C824`).
    #[doc(alias = "func_800DF324")]
    pub fn bone_matrix_variant(&self) -> i32 {
        self.bone_matrix_variant
    }

    /// Sets the pose variant for the next draw's bone matrices.
    #[doc(alias = "func_800DF41C")]
    pub fn set_bone_matrix_variant(&mut self, variant: i32) {
        self.bone_matrix_variant = variant;
    }

    /// The place that holds the pose container: callers that make or free
    /// the container of the model they draw read and write it through this
    /// (the original returns the address of `D_8012C840`).
    #[doc(alias = "func_800DF330")]
    pub fn bone_matrices_mut(&mut self) -> &mut Option<BoneMatricesHandle> {
        &mut self.bone_matrices
    }

    /// The selector `index`.
    ///
    /// # Panics
    ///
    /// If `index` is outside the selectors.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DF33C")]
    pub fn part_selector(&self, index: i32) -> i32 {
        self.part_selectors[DrawSettings::selector_place(index)]
    }

    /// Whether the last draw was inside the view.
    #[doc(alias = "func_800DF350")]
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Ends the renderer's life: frees the pose container (the environment is
    /// asked even when there is none) and forgets it, then frees the light
    /// set.
    #[doc(alias = "func_800DF35C")]
    pub fn release(&mut self, environment: &mut impl RendererLifecycle) {
        environment.free_bone_matrices(self.bone_matrices);
        self.bone_matrices = None;
        environment.free_light_set();
    }

    /// Starts the renderer: resets the settings, empties the ring of
    /// reflection look-ats and clears its eye, makes the pose container and
    /// the light set.
    #[doc(alias = "func_800DF38C")]
    pub fn start(&mut self, environment: &mut impl RendererLifecycle) {
        self.reset();
        self.look_at_ring.next_slot = 0;
        self.look_at_ring.eye = Vec3::ZERO;
        self.bone_matrices = environment.create_bone_matrices();
        environment.create_light_set();
    }

    /// Sets every selector to 0.
    #[doc(alias = "func_800DF3E0")]
    pub fn clear_part_selectors(&mut self) {
        self.part_selectors = [0; PART_SELECTOR_COUNT];
    }

    /// Sets the alpha of the environment colour (`D_8012C9A4`, the last word of
    /// `D_8012C988`), which the distance fade scales and every colour setter
    /// sets with its colour.
    #[doc(alias = "func_800DF410")]
    pub fn set_env_alpha(&mut self, alpha: i32) {
        self.env_color[3] = alpha;
    }

    /// Sets the draw distance and returns the old one.
    #[doc(alias = "func_800DF428")]
    pub fn set_draw_distance(&mut self, distance: f32) -> f32 {
        let old = self.draw_distance;
        self.draw_distance = distance;
        old
    }

    /// Turns the frustum test of the draw on (any non-zero value) or off.
    #[doc(alias = "func_800DF440")]
    pub fn set_frustum_test(&mut self, enable: i32) {
        self.frustum_test = enable != 0;
    }

    /// Sets the factor on the draw distance of a far model.
    #[doc(alias = "func_800DF464")]
    pub fn set_draw_distance_scale(&mut self, scale: f32) {
        self.draw_distance_scale = scale;
    }

    /// Sets whether the model fades out over the last 700 units of its draw
    /// distance.
    #[doc(alias = "func_800DF470")]
    pub fn set_distance_fade(&mut self, fade: i32) {
        self.distance_fade = fade;
    }

    /// Whether the model fades out over the last 700 units of its draw
    /// distance.
    pub fn fades_with_distance(&self) -> bool {
        self.distance_fade != 0
    }

    /// Sets the hook that runs before the draw, and its argument.
    #[doc(alias = "func_800DF47C")]
    pub fn set_pre_draw_hook(&mut self, callback: Option<DrawHook>, argument: i32) {
        self.pre_draw_hook = HookSlot { callback, argument };
    }

    /// Sets the hook that runs after the draw, and its argument.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DF490")]
    pub fn set_post_draw_hook(&mut self, callback: Option<DrawHook>, argument: i32) {
        self.post_draw_hook = HookSlot { callback, argument };
    }

    /// Sets the display-list block that the geometry commands refer to
    /// instead of the model's own.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DF4A4")]
    pub fn set_gfx_block(&mut self, block: Option<ModelAddress>) {
        self.context.gfx_block = block;
    }

    /// Chooses the table of geometry-command handlers.
    #[doc(alias = "func_800DF4B0")]
    pub fn select_geometry_table(&mut self, table: GeometryTable) {
        self.geometry_table = table;
    }

    /// Sets the extra transform to a rotation about the three axes.
    #[doc(alias = "func_800DF4CC")]
    pub fn set_extra_rotation(&mut self, rotation: &Vec3) {
        self.extra_transform = ExtraTransform::Rotation(*rotation);
    }

    /// Sets the extra transform to a scale along the three axes.
    #[doc(alias = "func_800DF500")]
    pub fn set_extra_scale(&mut self, x: f32, y: f32, z: f32) {
        self.extra_transform = ExtraTransform::Scale(Vec3::new(x, y, z));
    }

    /// Sets the extra transform to a matrix.
    #[doc(alias = "func_800DF540")]
    pub fn set_extra_matrix(&mut self, matrix: &Mat4) {
        self.extra_transform = ExtraTransform::Matrix(*matrix);
    }

    /// Sets the level the level-of-detail commands draw (0 to choose by
    /// distance).
    #[doc(alias = "func_800DF574")]
    pub fn set_lod_level(&mut self, level: i16) {
        self.lod_selector.level = level;
    }

    /// Sets both colours: the model is drawn with the primitive colour
    /// `prim` and the environment colour `env`, each four whole numbers (red,
    /// green, blue, alpha).
    #[doc(alias = "func_800DF580")]
    pub fn set_colors(&mut self, env: &[i32; 4], prim: &[i32; 4]) {
        self.color_mode = ColorMode::PrimAndEnv;
        self.env_color = *env;
        self.prim_color = *prim;
    }

    /// Sets the environment colour from red, green and blue, each at most
    /// 255 (a larger value, read as a signed number, is 255), and the fade
    /// alpha.
    #[doc(alias = "func_800DF5D8")]
    pub fn set_env_color(&mut self, red: u32, green: u32, blue: u32, env_alpha: i32) {
        self.color_mode = ColorMode::Env;
        let channel = |value: u32| {
            if (value as i32) >= 0x100 {
                0xFF
            } else {
                value as i32
            }
        };
        self.env_color[0] = channel(red);
        self.env_color[1] = channel(green);
        self.env_color[2] = channel(blue);
        self.set_env_alpha(env_alpha);
    }

    /// Sets the render callbacks of the next draw: the set `callback_set`
    /// runs with the two arguments, as long as they are not both zero (then
    /// the callbacks are off), and the fade alpha.
    #[doc(alias = "func_800DF660")]
    pub fn set_render_callbacks(
        &mut self,
        callback_set: i32,
        argument_1: i32,
        argument_2: i32,
        env_alpha: i32,
    ) {
        if argument_1 == 0 && argument_2 == 0 {
            self.callbacks_enabled = false;
            return;
        }
        self.callbacks_enabled = true;
        self.callback_args = [argument_1, argument_2];
        self.callback_set = callback_set as u8;
        self.set_env_alpha(env_alpha);
    }

    /// [`DrawSettings::set_render_callbacks`] with one of the lighting
    /// callback sets the game names.
    pub fn set_lighting_callbacks(
        &mut self,
        callbacks: LightingCallbacks,
        argument_1: i32,
        argument_2: i32,
        env_alpha: i32,
    ) {
        self.set_render_callbacks(
            i32::from(callbacks.set()),
            argument_1,
            argument_2,
            env_alpha,
        );
    }

    /// Sets the primitive colour to one value (at most 255) in all four
    /// channels, and the fade alpha.
    #[doc(alias = "func_800DF6BC")]
    pub fn set_fade_color(&mut self, value: i32, env_alpha: i32) {
        self.color_mode = ColorMode::Fade;
        let channel = if value >= 0x100 { 0xFF } else { value };
        self.prim_color = [channel; 4];
        self.set_env_alpha(env_alpha);
    }

    /// Sets the skin matrices of the next draw.
    #[doc(alias = "func_800DF714")]
    pub fn set_skin_matrices(&mut self, matrices: Option<MatrixSlot>) {
        self.context.skin_matrices = matrices;
    }

    /// Sets the packed vertices of the instance, for the lighting callbacks.
    #[doc(alias = "func_800DF720")]
    pub fn set_packed_vertices(&mut self, vertices: Option<ModelAddress>) {
        self.context.packed_vertices = vertices;
    }

    /// Sets the pose container that the geometry commands of the next draw
    /// take their bone matrices from.
    #[doc(alias = "func_800DF72C")]
    pub fn set_bone_matrices(&mut self, matrices: Option<BoneMatricesHandle>) {
        self.context.bone_matrices = matrices;
    }

    /// Sets the buffer the point commands of the next draw store into.
    #[doc(alias = "func_800DF738")]
    pub fn set_point_buffer(&mut self, buffer: Option<ModelPointsHandle>) {
        self.point_buffer = buffer;
    }

    /// Sets selector `index` to `value`.
    ///
    /// # Panics
    ///
    /// If `index` is outside the selectors.
    #[doc(alias = "func_800DF744")]
    pub fn set_part_selector(&mut self, index: i32, value: i32) {
        self.part_selectors[DrawSettings::selector_place(index)] = value;
    }

    /// Copies selectors 1 to 59 from `source`; selector 0 stays.
    #[doc(alias = "func_800DF758")]
    pub fn copy_part_selectors(&mut self, source: &[i32; PART_SELECTOR_COUNT]) {
        self.part_selectors[1..].copy_from_slice(&source[1..]);
    }

    /// Sets selector `index` to the negative of `value`: a bit mask of the
    /// children to draw.
    ///
    /// # Panics
    ///
    /// If `index` is outside the selectors.
    #[doc(alias = "func_800DF7C4")]
    pub fn set_part_selector_mask(&mut self, index: i32, value: i32) {
        self.part_selectors[DrawSettings::selector_place(index)] = value.wrapping_neg();
    }

    /// Sets the texture block that the next draw uses instead of the model's.
    #[doc(alias = "func_800DF7DC")]
    pub fn set_texture_block(&mut self, block: Option<ModelAddress>) {
        self.context.texture_block = block;
    }

    /// Sets the slot of the model's animated textures
    /// ([`AnimTextures`](super::anim_textures::AnimTextures)); 0 for none.
    #[doc(alias = "func_800DF7E8")]
    pub fn set_anim_texture_slot(&mut self, slot: u8) {
        self.context.anim_texture_slot = NonZeroU8::new(slot);
    }

    /// Sets a model to draw instead of the one given (an asset id) and the two
    /// radii (the draw radius and the bounding radius) the draw's distance
    /// tests use for it.
    #[doc(alias = "func_800DF7F8")]
    pub fn set_model_override(&mut self, model_id: i32, draw_radius: f32, bounding_radius: f32) {
        self.model_override = model_id;
        self.override_draw_radius = draw_radius;
        self.override_bounding_radius = bounding_radius;
    }

    /// Sets the vertex block that the next draw uses instead of the model's.
    #[doc(alias = "func_800DF818")]
    pub fn set_vertex_block(&mut self, block: Option<ModelAddress>) {
        self.context.vertex_block = block;
    }

    /// Sets the vertex normals that the next draw uses instead of the
    /// model's.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DF824")]
    pub fn set_vertex_normals(&mut self, block: Option<ModelAddress>) {
        self.context.vertex_normals = block;
    }

    /// Whether the draw uses the Z-buffer: every render mode but 0.
    pub fn uses_z_buffer(&self) -> bool {
        self.render_mode != 0
    }

    /// Sets the render mode of the next draw.
    #[doc(alias = "func_800DF830")]
    pub fn set_render_mode(&mut self, mode: i32) {
        self.render_mode = mode;
    }

    /// Sets the zone state of the next draw (0 for none).
    #[doc(alias = "func_800DF83C")]
    pub fn set_zone_state(&mut self, state: i32) {
        self.zone_state = NonZeroI32::new(state);
    }

    /// Installs render-mode lists as [`CUSTOM_RENDER_MODE`] and selects it
    /// for the next draw.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DF848")]
    pub fn set_custom_render_mode(&mut self, lists: RenderModeLists) {
        self.render_mode = CUSTOM_RENDER_MODE as i32;
        self.render_mode_lists[CUSTOM_RENDER_MODE] = lists;
    }
}

impl RenderContext {
    /// The vertex block of the draw in progress.
    #[doc(alias = "func_800DF8B4")]
    pub fn vertex_block(&self) -> Option<ModelAddress> {
        self.vertex_block
    }

    /// The packed vertices of the instance being drawn.
    #[doc(alias = "func_800DF8BC")]
    pub fn packed_vertices(&self) -> Option<ModelAddress> {
        self.packed_vertices
    }

    /// The draw's scale.
    #[doc(alias = "func_800DF8C4")]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The vertex normals of the draw in progress.
    #[doc(alias = "func_800DF8CC")]
    pub fn vertex_normals(&self) -> Option<ModelAddress> {
        self.vertex_normals
    }

    /// The model's position of the draw in progress.
    #[doc(alias = "func_800DF8F8")]
    pub fn position(&self) -> &Vec3 {
        &self.position
    }
}

/// Whether a model has zones and no section at `+0x34`: the lighting
/// callbacks ask it of the model they light.
///
/// The original has no `return` for a model without zones, so its value is
/// whatever the compiler left in the result register: the test of the zones
/// (0). The port returns `false`.
#[doc(alias = "func_800DF8D4")]
pub fn has_zones_without_section_34(model: &Model) -> bool {
    model.section_offset(Section::AtOffset20).is_some()
        && model.section_offset(Section::AtOffset34).is_none()
}

/// Pushes the inverse of the draw in progress's transform onto the matrix
/// stack: a translation by nothing, then the inverse of the placement the
/// context holds (its position, rotation, scale and the extra transform
/// argument as the pivot). The callbacks use it to take a point of the world
/// into the model's space.
///
/// # Panics
///
/// As [`MatrixStack::apply_inverse_transform`] and
/// [`MatrixStack::push_translation`].
#[doc(alias = "func_800DF900")]
pub fn apply_inverse_of_draw_transform(stack: &mut MatrixStack, context: &RenderContext) {
    stack.push_translation(0.0, 0.0, 0.0);
    stack.apply_inverse_transform(
        Some(&context.position),
        context.rotation.as_ref(),
        context.scale,
        context.extra_transform.as_ref(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reset_restores_the_defaults_and_keeps_the_rest() {
        let mut settings = DrawSettings::default();
        settings.set_draw_distance(100.0);
        settings.set_frustum_test(0);
        settings.set_part_selector(7, 3);
        settings.set_part_selector(1, 9);
        settings.set_env_alpha(5);
        settings.set_pre_draw_hook(DrawHook::from_word(0x8000_1234), 77);
        settings.set_env_color(1, 2, 3, 4);
        settings.visible = true;
        settings.reset();
        assert_eq!(settings.draw_distance, DEFAULT_DRAW_DISTANCE);
        assert!(settings.frustum_test);
        assert_eq!(settings.color_mode, ColorMode::Off);
        assert_eq!(settings.part_selector(1), 1);
        assert_eq!(settings.part_selector(2), 0);
        assert_eq!(settings.part_selector(7), 3);
        assert_eq!(settings.env_color, [0xFF; 4]);
        assert_eq!(settings.prim_color, [0; 4]);
        assert_eq!(settings.pre_draw_hook.callback, None);
        assert_eq!(settings.pre_draw_hook.argument, 77);
        assert_eq!(settings.env_color[3], 0xFF);
        assert!(settings.visible);
    }

    #[test]
    fn a_colour_channel_is_clamped_to_255_as_a_signed_number() {
        let mut settings = DrawSettings::default();
        settings.set_env_color(0x100, 255, 0xFFFF_FFFF, 0);
        assert_eq!(settings.env_color[..3], [0xFF, 255, -1]);
        settings.set_fade_color(1000, 0);
        assert_eq!(settings.prim_color, [0xFF; 4]);
        assert_eq!(settings.color_mode, ColorMode::Fade);
    }

    #[test]
    fn render_callbacks_with_two_zero_arguments_are_off() {
        let mut settings = DrawSettings::default();
        settings.set_render_callbacks(2, 5, 0, 9);
        assert!(settings.callbacks_enabled);
        assert_eq!(settings.callback_set, 2);
        settings.set_env_alpha(0);
        settings.set_render_callbacks(3, 0, 0, 9);
        assert!(!settings.callbacks_enabled);
        // The fade alpha is not set when the callbacks are turned off.
        assert_eq!(settings.env_color[3], 0);
    }

    #[test]
    fn the_selectors_have_a_mask_form_and_a_copy_that_skips_the_first() {
        let mut settings = DrawSettings::default();
        settings.set_part_selector_mask(4, 6);
        assert_eq!(settings.part_selector(4), -6);
        let mut source = [5; PART_SELECTOR_COUNT];
        source[0] = 9;
        settings.set_part_selector(0, 1);
        settings.copy_part_selectors(&source);
        assert_eq!(settings.part_selector(0), 1);
        assert_eq!(settings.part_selector(59), 5);
        settings.clear_part_selectors();
        assert_eq!(settings.part_selector(59), 0);
    }

    #[test]
    #[should_panic(expected = "outside the 60 selectors")]
    fn a_selector_beyond_the_array_panics() {
        DrawSettings::default().set_part_selector(60, 1);
    }

    #[test]
    fn a_custom_render_mode_is_mode_4() {
        let mut settings = DrawSettings::default();
        let lists = RenderModeLists {
            opaque: Address::Static(StaticData::ModelOpaqueModes2),
            translucent: Address::Static(StaticData::ModelTranslucentModes3),
        };
        settings.set_custom_render_mode(lists);
        assert_eq!(settings.render_mode, 4);
        assert_eq!(settings.render_mode_lists[4], lists);
        // The reset puts the mode back, and the table stays.
        settings.reset();
        assert_eq!(settings.render_mode, 0);
        assert_eq!(settings.render_mode_lists[4], lists);
    }
}
