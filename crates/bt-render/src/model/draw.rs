//! The draw entry of the model renderer: it sets up one draw of a model and
//! starts the node walker of [`super::geometry`].
//!
//! Ported from `core2/1EB5E70.c` (decomp `dd255b2`): `func_800DE498`, the
//! draw proper, its wrapper `func_800DE448` (which asks the frame for its
//! buffers and draws into them) and `func_800DF944`, the draw of a model in
//! screen space for the HUD and the menus. The settings that the draw reads
//! and resets are [`super::settings`], the geometry commands it starts are
//! [`super::geometry`].
//!
//! # What the original does
//!
//! A draw is the chain of the settings the caller has made
//! ([`DrawSettings`]) and one call of the entry with the model's position,
//! rotation, scale and an optional extra transform. The entry
//!
//! 1. asks the camera for its position and angles and finds the distance of
//!    the model; it **rejects** the draw (and resets the settings) if the
//!    model is more than 30000 units away along an axis, farther than its draw
//!    distance, or outside the view frustum. A model far away and large
//!    shrinks the draw distance to what its size allows
//!    (`radius * scale * factor * 50`).
//! 2. asks the pre-draw hook, takes the model from the asset cache if the
//!    caller gave none, fills the render context with the blocks of the model
//!    (display lists, textures, vertices, zones, normals) unless the caller
//!    set them, and fades the model out over the last 700 units of its draw
//!    distance if the caller asked for that.
//! 3. writes the **set-up commands** into the list: the segments of the
//!    vertices and the textures, the seven animated-texture segments, the
//!    pipeline, cycle type, blend, primitive and environment colours, the
//!    Z-buffer mode, the render-mode lists of the opaque or translucent
//!    draw, the table of mode lists of the model's geometry flags, the look-at
//!    of environment mapping (and the ring of look-ats it keeps), and the
//!    fog colour.
//! 4. makes the pose container, runs the zone and animation overlays,
//!    builds the model matrix on the matrix stack (position, rotation, scale,
//!    extra transform) and writes it to the matrix pool. A skinned model
//!    multiplies the matrix onto the projection and writes the matrices of its
//!    bones behind it; any other model loads it onto the model-view stack.
//! 5. fills the render context for the callbacks, runs the begin callback of
//!    the callback set (environment mapping and the lighting modes), and runs
//!    the node walker over the model's nodes.
//! 6. closes the draw: a pop of the model-view stack (a skinned model
//!    reloads the projection instead), the call that ends the mode lists, the
//!    end callback, the post-draw hook, and the reset of the settings.
//!
//! `func_800DF944` loads the orthographic projection of the screen, places the
//! model by screen coordinates (the 4-pixel unit of the HUD, and the aspect
//! of the pane in widescreen), switches off the frustum test and the render
//! mode, draws, and reloads the perspective projection.
//!
//! # Rust shape
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DE498`, `func_800DE448` | [`ModelDraw::draw`] |
//! | `func_800DF944` | [`ModelDraw::draw_in_screen_space`] |
//! | the arguments `render_buffers->gfx`, `->mtx` | [`ModelDraw::list`], [`ModelDraw::pool`] |
//! | `D_8012CE58`, `D_8012CE98`, `D_8012CEA8`, `D_8012CEAC`, `D_8012C820`, `D_8012CEC4` | [`ModelDraw::view`] ([`GeometryView`]) |
//! | `D_8012CA40`, `D_8012CE40`, `D_8012CE44`, `D_8012CE48` | [`DrawSettings::look_at_ring`] and [`DrawEnvironment::write_look_at`] |
//! | `D_8012B320` | [`ModelDraw::fog`] |
//! | `D_80137210` and its words | [`ModelDraw::environment_map`] |
//! | the matrix stack `D_8007B4F0` | [`ModelDraw::stack`] |
//!
//! `func_800DE448` is `func_800DE498` with `func_800A7180`'s buffers, which the
//! port's caller holds (the frame's list and pool): the two are one Rust
//! function, as the guide merges thin wrappers (§6.7), and each original has
//! its own entry in the specification. The walker of [`super::geometry`] is
//! called for real. What the draw asks of the rest of the game goes through
//! [`DrawEnvironment`] (and [`ScreenDrawEnvironment`] for the screen-space
//! draw) and [`DrawMatrixPool`].
//!
//! # Equivalence decisions
//!
//! - **Callbacks held as function pointers** (`D_8012C9A8`, `D_8012C9B0` and
//!   the table `D_80123030`, 12 bytes per callback set: begin, geometry,
//!   end) are [`DrawHook`] ids. The table is initialised data of the build, so
//!   the environment answers which hooks a set holds
//!   ([`DrawEnvironment::callback_hooks`]) and runs them
//!   ([`DrawEnvironment::run_hook`], [`DrawEnvironment::run_begin_callback`],
//!   [`DrawEnvironment::run_end_callback`]); the geometry hook becomes
//!   [`GeometryView::render_callback`] for the walker. This is the design the
//!   part-2 report proposes and the author has not decided
//!   (`reports/porting/bt_render/model_draw.md`); it is kept in these four
//!   methods and [`CallbackHooks`] so that it is easy to replace. The two
//!   lighting callbacks that the draw calls directly for a model with
//!   geometry flag 16 (`func_8010EF70`, `func_8010F270`) are called for real
//!   on [`ModelDraw::environment_map`].
//! - **Environment-map state and the context word.** `func_8010EF70` stores the
//!   address of the render context (`D_8012C948`) as the word that marks "a
//!   model is being drawn"; the port passes [`RENDER_CONTEXT`], the
//!   address of the global in the build.
//! - **The look-at ring.** The ring of 32 look-ats is memory the RSP reads
//!   through the commands `gSPLookAtX` and `gSPLookAtY` (`Command::SetLookAt`,
//!   `Address::LookAtRing`); the port keeps the cursor
//!   ([`DrawSettings::look_at_ring`]) and the environment stores the lights
//!   and writes the cache back ([`DrawEnvironment::write_look_at`]). The
//!   matrix of the reflection look-at is written to the matrix cursor and
//!   never advanced over; the matrix written next overwrites it, so nothing
//!   of it reaches the list and the port drops it
//!   ([`super::reflection::reflection_look_at`]); the one difference is a
//!   look-at matrix whose conversion to fixed point stops the console, where
//!   the port panics before it stores the lights (the oracle keeps the eye
//!   and the model within reach) \[A\].
//! - **The pool's cursor.** The original moves the matrix cursor after the
//!   command that uses a matrix; the pool moves it when the matrix is
//!   written ([`MatrixPool::write_stack_top`]), and nothing writes in between.
//!   A skinned model's bone matrices start one matrix after the model matrix
//!   (`D_8012C948 + 0x38` is the cursor after the matrix plus 64 bytes): the
//!   port reads the cursor ([`DrawMatrixPool::next_slot`]).
//! - **A skinned model.** Geometry flag 64 multiplies the model matrix onto
//!   the projection (`gSPMatrix` with `G_MTX_PROJECTION`, no push; the comment
//!   of the decomp says "push") and reloads the projection at the end through
//!   the camera ([`DrawEnvironment::reload_projection`], `func_800E4640`)
//!   instead of popping.
//! - **Reading the model.** The model's header is read through
//!   [`ModelMemory`] at the offsets of the original's struct (`ModelBinHeader`:
//!   the texture offset at +8 is a halfword, the flags at +10 a halfword, the
//!   others words). The flags are read once; the original reads them again at
//!   each use, and nothing in between writes the model \[A\].
//! - **The scratch globals** `D_8012CEB0` (the camera's roll, written by
//!   `func_800E39A8` with its angles) and `D_8012CEB8` (a copy of the
//!   rotation) are written and read by nothing else (a search of the decomp);
//!   the port does not keep them \[A\].
//! - **Out-of-range inputs.** A render mode outside the five of the table
//!   panics (the original reads the data behind the table); a skinned model
//!   without bone matrices panics (the original passes NULL to
//!   `func_800AE598`); a look-at cursor outside the ring panics.
//! - **Verified by the oracle** (`draw.toml`, `draw_filled.toml`,
//!   `draw_edges.toml`, `draw_callbacks.toml`, `draw_screen.toml`): the whole draw with the callees
//!   named above as stubs, and the callbacks held as function pointers through
//!   stubs that the pointers name (the case writes the addresses of stubbed
//!   functions of the lighting unit into the hooks and the callback table).
//!   **Not seen by the oracle:** the pointers of the render context to the
//!   draw's own arguments (`RenderContext::position`, `rotation`,
//!   `extra_transform`, `extra_rotation`: the first points into the draw's
//!   frame, which no case can compare; the unit tests check them), the
//!   geometry callback's calls by the walker's handlers (the node chains of the
//!   cases call display lists only; `bt_render::model::geometry` covers them),
//!   a draw that stops the console in a float or fixed-point conversion (the
//!   cases keep every matrix inside the range), and the stubs' fixed answers
//!   (the seven animated-texture entries answer alike) \[A\].

use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{self, Vec3};

use crate::camera::current::{MatrixPool, MatrixSlot};
use crate::camera::look_at::LookAtLights;
use crate::effects::fog::FogState;
use crate::gfx::address::{Address, Segment, StaticData};
use crate::gfx::display_list::{Command, DisplayList};
use crate::gfx::modes::{
    CycleType, GeometryMode, LookAtAxis, MatrixOperation, MatrixTarget, PipelineMode,
};
use crate::lighting::environment_map::EnvironmentMap;
use crate::lighting::model_target::ContextHandle;
use crate::model::geometry::{
    GeometryEnvironment, GeometryView, ModeLists, ModelMemory, NodeWalker,
};
use crate::model::reflection::reflection_look_at;
use crate::model::settings::{
    BoneMatricesHandle, ColorMode, DEFAULT_DRAW_DISTANCE, DrawHook, DrawSettings, ExtraTransform,
    LOOK_AT_SLOT_COUNT, LightingCallbacks, ModelAddress, RenderContext, RenderModeLists,
};

/// The handle the lighting callbacks keep for "the model being drawn": the
/// address of the render context `D_8012C948` in the build.
pub const RENDER_CONTEXT: ContextHandle = ContextHandle(0x8012_C948);

/// The distance along an axis beyond which a model is not drawn.
const AXIS_DISTANCE_LIMIT: f32 = 30000.0;
/// The distance from which the draw distance of a model shrinks to what its
/// size allows.
const SHRINK_DISTANCE: f32 = 4000.0;
/// The factor of that size.
const SIZE_FACTOR: f32 = 50.0;
/// The length of the distance fade at the end of the draw distance.
const FADE_LENGTH: f32 = 700.0;
/// The segment of the model's vertices.
const VERTEX_SEGMENT: u8 = 1;
/// The segment of the model's textures.
const TEXTURE_SEGMENT: u8 = 2;
/// The segment of the render-mode list.
const MODE_SEGMENT: u8 = 3;
/// The segment of the skinned model's bone matrices.
const SKIN_SEGMENT: u8 = 5;
/// The segment of the table of mode lists of a skinned model.
const SKIN_MODE_LISTS_SEGMENT: u8 = 6;
/// The first of the seven segments of the animated textures; the others
/// count down from it.
const FIRST_ANIMATED_SEGMENT: u8 = 15;
/// The number of animated-texture entries of a model.
const ANIMATED_ENTRIES: i32 = 7;
/// The bytes of a fixed-point matrix.
const MATRIX_BYTES: u32 = 64;
/// The blend colour that every draw sets: black, alpha 128.
const BLEND_COLOR: Rgba8 = Rgba8::new(0, 0, 0, 128);

/// The geometry flags of a model (`ModelBinHeader::geo_typ_A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GeometryFlags(i16);

impl GeometryFlags {
    /// The model uses the table of mode lists of flag 2.
    const MODE_LISTS_2: i16 = 2;
    /// The model is drawn with environment mapping.
    const ENVIRONMENT_MAP: i16 = 4;
    /// The model calls the lighting callbacks of the environment map directly.
    const LIGHTING_CALLBACKS: i16 = 16;
    /// The model sets the fog colour.
    const FOG_COLOR: i16 = 32;
    /// The model is skinned.
    const SKINNED: i16 = 64;
    /// The model uses the table of mode lists of flag 128.
    const MODE_LISTS_128: i16 = 128;
    /// The model uses the table of mode lists of flag 256.
    const MODE_LISTS_256: i16 = 256;

    fn has(self, flag: i16) -> bool {
        self.0 & flag != 0
    }

    /// The table of mode lists the flags choose: that of the first of the
    /// flags 2, 128 and 256 that is set.
    fn mode_lists(self) -> Option<ModeLists> {
        if self.has(Self::MODE_LISTS_2) {
            Some(ModeLists::Flag2)
        } else if self.has(Self::MODE_LISTS_128) {
            Some(ModeLists::Flag128)
        } else if self.has(Self::MODE_LISTS_256) {
            Some(ModeLists::Flag256)
        } else {
            None
        }
    }

    fn environment_map(self) -> bool {
        self.has(Self::ENVIRONMENT_MAP)
    }

    fn lighting_callbacks(self) -> bool {
        self.has(Self::LIGHTING_CALLBACKS)
    }

    fn fog_color(self) -> bool {
        self.has(Self::FOG_COLOR)
    }

    fn skinned(self) -> bool {
        self.has(Self::SKINNED)
    }
}

/// The header of a model (`ModelBinHeader`): the offsets of its blocks from
/// the model's start, 0 for a block the model does not have. The words are
/// read where the draw needs them, as the original reads them.
#[derive(Debug, Clone, Copy)]
struct ModelHeader(ModelAddress);

impl ModelHeader {
    const NODES: i32 = 4;
    const TEXTURES: i32 = 8;
    const FLAGS: i32 = 10;
    const DISPLAY_LISTS: i32 = 12;
    const VERTICES: i32 = 16;
    const SKELETON: i32 = 24;
    const ZONES: i32 = 32;
    const ANIMATION: i32 = 40;
    const NORMALS: i32 = 56;

    /// The block whose word offset is at `at`.
    fn block(self, env: &impl ModelMemory, at: i32) -> ModelAddress {
        self.0.offset(env.read_i32(self.0.offset(at)))
    }

    /// The block whose word offset is at `at`; `None` for the offset 0.
    fn optional_block(self, env: &impl ModelMemory, at: i32) -> Option<ModelAddress> {
        let offset = env.read_i32(self.0.offset(at));
        (offset != 0).then(|| self.0.offset(offset))
    }

    /// The node the walker starts at.
    fn nodes(self, env: &impl ModelMemory) -> ModelAddress {
        self.block(env, Self::NODES)
    }

    /// The texture block (its offset is a halfword).
    fn textures(self, env: &impl ModelMemory) -> ModelAddress {
        self.0
            .offset(i32::from(env.read_i16(self.0.offset(Self::TEXTURES))))
    }

    fn flags(self, env: &impl ModelMemory) -> GeometryFlags {
        GeometryFlags(env.read_i16(self.0.offset(Self::FLAGS)))
    }

    fn display_lists(self, env: &impl ModelMemory) -> ModelAddress {
        self.block(env, Self::DISPLAY_LISTS)
    }

    fn vertices(self, env: &impl ModelMemory) -> ModelAddress {
        self.block(env, Self::VERTICES)
    }

    fn skeleton(self, env: &impl ModelMemory) -> Option<ModelAddress> {
        self.optional_block(env, Self::SKELETON)
    }

    fn zones(self, env: &impl ModelMemory) -> Option<ModelAddress> {
        self.optional_block(env, Self::ZONES)
    }

    fn animation(self, env: &impl ModelMemory) -> Option<ModelAddress> {
        self.optional_block(env, Self::ANIMATION)
    }

    fn normals(self, env: &impl ModelMemory) -> Option<ModelAddress> {
        self.optional_block(env, Self::NORMALS)
    }
}

/// Where a draw that passed the cull puts the model.
struct Placed {
    /// The model's position.
    position: Vec3,
    /// The model's position relative to the camera.
    view_position: Vec3,
    /// The model's distance from the camera.
    distance: f32,
}

// The offsets in the vertex block and the texture block.
const VERTEX_LOCAL_RADIUS: i32 = 18;
const VERTEX_GLOBAL_RADIUS: i32 = 20;
const VERTEX_BASE: i32 = 24;
const TEXTURE_SECTION_COUNT: i32 = 4;
const TEXTURE_BASE: i32 = 8;

/// The callbacks a callback set holds (a record of 12 bytes of the build's
/// table `D_80123030`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CallbackHooks {
    /// Run before the geometry (`+0`).
    pub begin: Option<DrawHook>,
    /// Run by the geometry commands that call back (`+4`); the walker's
    /// [`GeometryView::render_callback`].
    pub geometry: Option<DrawHook>,
    /// Run after the geometry (`+8`).
    pub end: Option<DrawHook>,
}

/// What the draw entry asks of the rest of the game, besides the bytes of the
/// model and what the geometry commands ask ([`GeometryEnvironment`]). The
/// methods stand for functions of other modules, called where the original
/// calls them; their documents name the originals, and, once ported, the Rust
/// items.
pub trait DrawEnvironment: GeometryEnvironment {
    /// The position and rotation of the camera of the current view (the
    /// original's `func_800E39A8`, `View::position_and_rotation`); the
    /// rotation is pitch, yaw, roll.
    fn camera_position_and_rotation(&mut self) -> (Vec3, Vec3);

    /// The camera's scale of the draw distance (the original's `func_800E42C0`,
    /// `View::scale`).
    fn camera_scale(&mut self) -> f32;

    /// The model of an asset, from the asset cache (the original's
    /// `func_800D674C`, `bt_assets::cache`); `None` if there is none.
    fn model_asset(&mut self, asset: i32) -> Option<ModelAddress>;

    /// The offset of the current frame of animated texture `entry` of `slot`
    /// (the original's `func_800DB9FC`, `AnimTextures::current_offset`);
    /// `None` for an entry that is not used.
    fn animated_texture_offset(&mut self, slot: u8, entry: i32) -> Option<i32>;

    /// Makes the pose container for a model's skeleton, or resizes the one
    /// there is (the original's `func_800ADCD0` with `func_800B27E0` of the
    /// model, `BoneMatrixList::resize_to_skeleton`); `bones` is the original's
    /// `D_8012C840`, which the callee may set.
    fn create_bone_matrices(
        &mut self,
        bones: &mut Option<BoneMatricesHandle>,
        skeleton: ModelAddress,
    );

    /// Updates the pose container from the model's skeleton and the pose
    /// variant (the original's `func_800AE160` with `func_800B27E0` of the
    /// model, `BoneMatrixList::update_from_pose`).
    fn update_bone_matrices(
        &mut self,
        bones: &mut Option<BoneMatricesHandle>,
        skeleton: ModelAddress,
        variant: i32,
    );

    /// Writes the base matrix and the bone matrices of the pose container to
    /// the pool, one slot each (the original's `func_800AE598`,
    /// `BoneMatrixList::copy_to_matrix_pool`).
    fn write_bone_matrices<P: DrawMatrixPool>(&mut self, bones: BoneMatricesHandle, pool: &mut P);

    /// Stores the two lights of a reflection look-at in slot `slot` of the
    /// ring and writes the data cache back, so that the RSP reads them
    /// (the original's stores by `func_80013C80` and `osWritebackDCache`).
    fn write_look_at(&mut self, slot: usize, lights: &LookAtLights);

    /// Marks the zones of the model that the camera is inside (the original's
    /// `_dbzone_entrypoint_1`, a function of the `db` overlay): the zone
    /// block, the camera's position, the draw's scale and the model's
    /// position.
    fn activate_zones(&mut self, zones: ModelAddress, camera: &Vec3, scale: f32, position: &Vec3);

    /// Hands the zone state to the `gl` overlay (the original's
    /// `_glzone_entrypoint_2`).
    fn mark_zone_state(&mut self, zone_state: i32);

    /// Animates the vertices of the model (the original's
    /// `_dbanim_entrypoint_0`, or `_dbanim_entrypoint_1` with `callbacks`
    /// set): the model's animation section, its vertex block, its pose
    /// container and its vertex normals.
    fn animate_vertices(
        &mut self,
        animation: ModelAddress,
        vertices: ModelAddress,
        bones: BoneMatricesHandle,
        normals: Option<ModelAddress>,
        callbacks: bool,
    );

    /// Reloads the camera's projection (the original's `func_800E4640`,
    /// `ViewContext::reload_projection`), which writes into the list.
    fn reload_projection(&mut self, list: &mut DisplayList);

    /// Runs a hook of the settings (`D_8012C9A8`, `D_8012C9B0`) with its
    /// argument.
    fn run_hook(&mut self, hook: DrawHook, argument: i32);

    /// The callbacks of a callback set (the build's table `D_80123030`).
    fn callback_hooks(&mut self, set: u8) -> CallbackHooks;

    /// Runs the begin callback of a set: the render context, the two
    /// arguments of the callbacks (`D_8012CA08`, `D_8012CA0C`) and the camera's
    /// position (`&D_8012CE98`); the callback may use the matrix stack.
    fn run_begin_callback(
        &mut self,
        hook: DrawHook,
        stack: &mut MatrixStack,
        context: &RenderContext,
        arguments: [i32; 2],
        camera: &Vec3,
    );

    /// Runs the end callback of a set.
    fn run_end_callback(&mut self, hook: DrawHook);
}

/// What the screen-space draw asks of the rest of the game on top of the draw
/// entry's own needs.
pub trait ScreenDrawEnvironment: DrawEnvironment {
    /// Loads the orthographic projection of the screen and its model-view
    /// matrix (the original's `func_800E42F0`, `ViewContext::load_orthographic`):
    /// it writes into the list and the pool.
    fn load_orthographic<P: MatrixPool>(
        &mut self,
        list: &mut DisplayList,
        pool: &mut P,
        use_widescreen: bool,
    );

    /// Whether the game is in widescreen (the original's `widescreen_enabled`).
    fn widescreen_enabled(&mut self) -> bool;

    /// The aspect ratio of the current pane of the split screen (the original's
    /// `func_800A8AF0(func_800A89F8())`, `SplitScreen::aspect_ratio`).
    fn current_pane_aspect_ratio(&mut self) -> f32;
}

/// The frame's pool of matrices, with what the draw needs besides writing
/// the top of the stack.
pub trait DrawMatrixPool: MatrixPool {
    /// The slot the next matrix is written to (the original's cursor
    /// `RenderBuffers::mtx`).
    fn next_slot(&self) -> MatrixSlot;
}

/// One draw of a model: the state and the environment of the draw entry
/// (`func_800DE498`).
pub struct ModelDraw<'a, E, P> {
    /// The settings of the draw ([`DrawSettings`]).
    pub settings: &'a mut DrawSettings,
    /// What the draw hands to the node walker, and keeps between draws.
    pub view: &'a mut GeometryView,
    /// The environment-map state of the lighting callbacks.
    pub environment_map: &'a mut EnvironmentMap,
    /// The fog of the frame.
    pub fog: &'a mut FogState,
    /// The matrix stack.
    pub stack: &'a mut MatrixStack,
    /// The display list the draw appends to (`RenderBuffers::gfx`).
    pub list: &'a mut DisplayList,
    /// The frame's matrix pool (`RenderBuffers::mtx`).
    pub pool: &'a mut P,
    /// The rest of the game.
    pub env: &'a mut E,
}

/// A colour of the settings as the bytes the command holds: the low eight
/// bits of each channel.
fn rgba(color: [i32; 4]) -> Rgba8 {
    let [r, g, b, a] = color.map(|channel| channel as u8);
    Rgba8::new(r, g, b, a)
}

impl<E: DrawEnvironment, P: DrawMatrixPool> ModelDraw<'_, E, P> {
    /// The render-mode lists of the settings' render mode.
    ///
    /// # Panics
    ///
    /// If the mode is not one of the five of the table.
    fn render_mode_lists(&self) -> RenderModeLists {
        let mode = usize::try_from(self.settings.render_mode)
            .ok()
            .and_then(|mode| self.settings.render_mode_lists.get(mode))
            .expect("the render mode is an index into the table of render modes");
        *mode
    }

    /// The texture block's address of animated entry offset `offset`.
    fn texture_address(&self, textures: ModelAddress, offset: i32) -> Address {
        let sections = i32::from(self.env.read_i16(textures.offset(TEXTURE_SECTION_COUNT)));
        Address::ModelData {
            word: textures
                .offset(sections.wrapping_mul(8))
                .offset(offset)
                .offset(TEXTURE_BASE)
                .word(),
        }
    }

    /// Draws `model` (or the model of the settings' model override if there is
    /// none) at `position`, turned by `rotation`, scaled by `scale`, and
    /// moved by the extra transform `extra_transform` (a pivot): rejects it
    /// if it is too far or outside the view, else writes its commands into
    /// the list and resets the settings. Returns the model that was drawn,
    /// `None` if the draw was rejected.
    ///
    /// The original's `func_800DE498` with the frame's buffers
    /// (`func_800DE448` takes them from `func_800A7180`).
    ///
    /// # Panics
    ///
    /// As the documentation of the module says: a render mode outside the
    /// table, a skinned model without bone matrices, a look-at cursor outside
    /// its ring, and where the console stops (the float conversions, the
    /// fixed-point conversion of a matrix).
    #[doc(alias = "func_800DE498")]
    #[doc(alias = "func_800DE448")]
    pub fn draw(
        &mut self,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        extra_transform: Option<&Vec3>,
        model: Option<ModelAddress>,
    ) -> Option<ModelAddress> {
        let Some(placed) = self.cull(position, scale, model) else {
            self.settings.reset();
            return None;
        };
        if let Some(hook) = self.settings.pre_draw_hook.callback {
            self.env
                .run_hook(hook, self.settings.pre_draw_hook.argument);
        }
        let Some(model) = model.or_else(|| self.env.model_asset(self.settings.model_override))
        else {
            self.settings.reset();
            return None;
        };
        let header = ModelHeader(model);

        self.fill_context(header);
        self.fade_with_distance(placed.distance);
        self.write_segments();
        self.write_pipeline_setup();
        let flags = header.flags(&*self.env);
        self.write_model_modes(flags, placed.view_position);
        self.prepare_pose_and_zones(header, scale, &placed.position);
        self.load_model_matrix(flags, &placed.position, rotation, scale, extra_transform);
        self.fill_callback_context(placed.position, rotation, scale, extra_transform);
        let hooks = self.begin_callbacks(flags);

        let nodes = header.nodes(&*self.env);
        NodeWalker {
            settings: &mut *self.settings,
            view: &*self.view,
            stack: &mut *self.stack,
            list: &mut *self.list,
            pool: &mut *self.pool,
            env: &mut *self.env,
        }
        .walk(nodes);

        self.close(flags, hooks);
        Some(model)
    }

    /// Asks the camera for its place and decides whether the model is drawn:
    /// not if it is more than 30000 units away along an axis, beyond its draw
    /// distance (which a far model shrinks to what its size allows, and the
    /// camera scales), or outside the view when the frustum is tested. `None`
    /// for a rejected draw; the caller resets the settings.
    fn cull(
        &mut self,
        position: Option<&Vec3>,
        scale: f32,
        model: Option<ModelAddress>,
    ) -> Option<Placed> {
        self.settings.visible = false;
        let (camera_position, camera_rotation) = self.env.camera_position_and_rotation();
        self.view.camera_position = camera_position;
        self.view.camera_pitch = camera_rotation.x;
        self.view.camera_yaw = camera_rotation.y;

        let object_position = position.copied().unwrap_or(Vec3::ZERO);
        let mut view_position = Vec3::ZERO;
        vec3::subtract(
            &mut view_position,
            &object_position,
            &self.view.camera_position,
        );
        if [view_position.x, view_position.y, view_position.z]
            .into_iter()
            .any(|component| AXIS_DISTANCE_LIMIT < abs_f32(component))
        {
            return None;
        }

        // The radii that size the draw distance and the frustum test.
        let (local_radius, global_radius) = match model {
            Some(model) => {
                let vertices = self
                    .settings
                    .context
                    .vertex_block
                    .unwrap_or_else(|| ModelHeader(model).vertices(&*self.env));
                self.vertex_radii(vertices)
            }
            None => (
                self.settings.override_draw_radius,
                self.settings.override_bounding_radius,
            ),
        };

        let distance = vec3::length(&view_position);
        if distance >= SHRINK_DISTANCE && self.settings.draw_distance == DEFAULT_DRAW_DISTANCE {
            let sized = local_radius * scale * self.settings.draw_distance_scale * SIZE_FACTOR;
            if sized < self.settings.draw_distance {
                self.settings.draw_distance = sized;
            }
        }
        let camera_scale = self.env.camera_scale();
        self.settings.draw_distance *= camera_scale;
        if self.settings.draw_distance <= distance {
            return None;
        }

        self.settings.visible = !self.settings.frustum_test
            || self
                .env
                .sphere_is_visible(&object_position, global_radius * scale);
        self.settings.visible.then_some(Placed {
            position: object_position,
            view_position,
            distance,
        })
    }

    /// The local and the global radius of a vertex block (unsigned
    /// halfwords).
    fn vertex_radii(&self, vertices: ModelAddress) -> (f32, f32) {
        let radius = |at: i32| {
            let halfword = self.env.read_i16(vertices.offset(at)) as u16;
            f32::from(halfword)
        };
        (radius(VERTEX_LOCAL_RADIUS), radius(VERTEX_GLOBAL_RADIUS))
    }

    /// Fills the blocks of the render context that the caller did not set,
    /// from the model's header.
    fn fill_context(&mut self, header: ModelHeader) {
        let env = &*self.env;
        let context = &mut self.settings.context;
        if context.gfx_block.is_none() {
            context.gfx_block = Some(header.display_lists(env));
        }
        if context.texture_block.is_none() {
            context.texture_block = Some(header.textures(env));
        }
        if context.vertex_block.is_none() {
            context.vertex_block = Some(header.vertices(env));
        }
        context.zone_block = header.zones(env);
        if context.vertex_normals.is_none() {
            context.vertex_normals = header.normals(env);
        }
    }

    /// The segments of the vertices, the textures and the animated textures.
    fn write_segments(&mut self) {
        let context = self.settings.context;
        let vertices = context
            .vertex_block
            .expect("the draw has set the vertex block");
        let textures = context
            .texture_block
            .expect("the draw has set the texture block");
        self.list.push(Command::SetSegment {
            segment: Segment::new(VERTEX_SEGMENT),
            base: Address::ModelData {
                word: vertices.offset(VERTEX_BASE).word(),
            },
        });
        self.list.push(Command::SetSegment {
            segment: Segment::new(TEXTURE_SEGMENT),
            base: self.texture_address(textures, 0),
        });
        if let Some(slot) = context.anim_texture_slot {
            for entry in 0..ANIMATED_ENTRIES {
                if let Some(offset) = self.env.animated_texture_offset(slot.get(), entry) {
                    self.list.push(Command::SetSegment {
                        segment: Segment::new(FIRST_ANIMATED_SEGMENT - entry as u8),
                        base: self.texture_address(textures, offset),
                    });
                }
            }
        }
    }

    /// The commands the model's geometry flags ask for: the table of mode
    /// lists, the reflection look-at of environment mapping and the fog
    /// colour.
    fn write_model_modes(&mut self, flags: GeometryFlags, view_position: Vec3) {
        self.view.mode_lists = flags.mode_lists();
        if let Some(lists) = self.view.mode_lists {
            self.list
                .push(Command::CallList(Address::Static(lists.data())));
        }
        if flags.environment_map() {
            self.write_look_at(view_position);
        }
        if flags.fog_color() {
            self.fog.emit_fog_color(self.list);
        }
    }

    /// Builds the model matrix on the stack (the position, rotation, scale
    /// and extra transform argument, then the settings' extra transform),
    /// writes it to the pool and loads it: a skinned model multiplies it onto
    /// the projection and sets the segments of its bones, any other model
    /// loads it onto the model-view stack.
    fn load_model_matrix(
        &mut self,
        flags: GeometryFlags,
        position: &Vec3,
        rotation: Option<&Vec3>,
        scale: f32,
        extra_transform: Option<&Vec3>,
    ) {
        self.stack.reset_to_identity();
        self.stack
            .apply_transform(Some(position), rotation, scale, extra_transform);
        match self.settings.extra_transform {
            ExtraTransform::None => {}
            ExtraTransform::Rotation(angles) => {
                self.stack
                    .rotate_yaw_pitch_roll(angles.x, angles.y, angles.z);
            }
            ExtraTransform::Scale(factors) => {
                self.stack.scale_xyz(factors.x, factors.y, factors.z);
            }
            ExtraTransform::Matrix(matrix) => self.stack.premultiply(&matrix),
        }
        self.stack.get(&mut self.view.model_matrix);
        let slot = self.pool.write_stack_top(self.stack);

        if flags.skinned() {
            self.list.push(Command::Matrix {
                matrix: slot.address(),
                target: MatrixTarget::Projection,
                operation: MatrixOperation::Multiply,
                push: false,
            });
            self.write_skin_segments();
        } else {
            self.list.push(Command::Matrix {
                matrix: slot.address(),
                target: MatrixTarget::ModelView,
                operation: MatrixOperation::Load,
                push: true,
            });
        }
    }

    /// The segments of a skinned model: its bone matrices, which follow the
    /// model matrix in the pool unless the caller set them, and its table of
    /// mode lists.
    fn write_skin_segments(&mut self) {
        if self.settings.context.skin_matrices.is_none() {
            let bones = self
                .settings
                .context
                .bone_matrices
                .expect("a skinned model has bone matrices");
            let first = self.pool.next_slot();
            self.env.write_bone_matrices(bones, self.pool);
            self.settings.context.skin_matrices =
                Some(MatrixSlot(first.0.wrapping_add(MATRIX_BYTES)));
        }
        let skin = self
            .settings
            .context
            .skin_matrices
            .expect("the draw has set the skin matrices");
        self.list.push(Command::SetSegment {
            segment: Segment::new(SKIN_SEGMENT),
            base: skin.address(),
        });
        if let Some(lists) = self.view.mode_lists {
            self.list.push(Command::SetSegment {
                segment: Segment::new(SKIN_MODE_LISTS_SEGMENT),
                base: Address::Static(lists.data()),
            });
        }
    }

    /// Fills the render context with the draw's arguments, for the callbacks.
    fn fill_callback_context(
        &mut self,
        position: Vec3,
        rotation: Option<&Vec3>,
        scale: f32,
        extra_transform: Option<&Vec3>,
    ) {
        let context = &mut self.settings.context;
        context.position = position;
        context.rotation = rotation.copied();
        context.scale = scale;
        context.extra_transform = extra_transform.copied();
        context.extra_rotation = match self.settings.extra_transform {
            ExtraTransform::Rotation(angles) => Some(angles),
            _ => None,
        };
    }

    /// Starts the callbacks: the environment map's lighting for a model with
    /// geometry flag 16, then, if the callbacks are on, the begin callback of
    /// the settings' set, whose geometry callback the walker gets. Returns
    /// the hooks of the set if the callbacks are on.
    fn begin_callbacks(&mut self, flags: GeometryFlags) -> Option<CallbackHooks> {
        if flags.lighting_callbacks() {
            self.environment_map.begin(
                self.stack,
                &self.settings.context,
                RENDER_CONTEXT,
                &self.view.camera_position,
            );
        }
        if !self.settings.callbacks_enabled {
            return None;
        }
        let hooks = self.env.callback_hooks(self.settings.callback_set);
        if let Some(begin) = hooks.begin {
            self.env.run_begin_callback(
                begin,
                self.stack,
                &self.settings.context,
                self.settings.callback_args,
                &self.view.camera_position,
            );
        }
        self.view.render_callback = hooks.geometry;
        Some(hooks)
    }

    /// Closes the draw: pops the model matrix (a skinned model reloads the
    /// projection), ends the mode lists, runs the end callback of the set and
    /// the environment map's end, the post-draw hook, and resets the
    /// settings.
    fn close(&mut self, flags: GeometryFlags, hooks: Option<CallbackHooks>) {
        if flags.skinned() {
            self.env.reload_projection(self.list);
        } else {
            self.list.push(Command::PopMatrix { count: 1 });
        }
        if flags.mode_lists().is_some() {
            self.list.push(Command::CallList(Address::Static(
                StaticData::ModelEndModes,
            )));
        }
        if let Some(hooks) = hooks {
            if let Some(end) = hooks.end {
                self.env.run_end_callback(end);
            }
            self.view.render_callback = None;
        }
        if flags.lighting_callbacks() {
            self.environment_map.end();
        }
        if let Some(hook) = self.settings.post_draw_hook.callback {
            self.env
                .run_hook(hook, self.settings.post_draw_hook.argument);
        }
        self.settings.reset();
    }

    /// Fades the model out over the last 700 units of its draw distance, if
    /// the settings ask for it: the environment alpha is scaled.
    fn fade_with_distance(&mut self, view_distance: f32) {
        if !self.settings.fades_with_distance() {
            return;
        }
        let fade_start = self.settings.draw_distance - FADE_LENGTH;
        if fade_start < view_distance {
            let fade =
                truncate_to_i32((1.0 - ((view_distance - fade_start) / FADE_LENGTH)) * 256.0);
            self.settings.env_color[3] = self.settings.env_color[3].wrapping_mul(fade) / 256;
        }
    }

    /// The commands that set the pipeline, the colours, the Z-buffer and the
    /// render-mode lists for the draw.
    fn write_pipeline_setup(&mut self) {
        let settings = &mut *self.settings;
        let prim_alpha = settings.prim_color[3];
        if prim_alpha != 0 && settings.color_mode != ColorMode::Fade {
            settings.prim_color[3] = 0;
            settings.env_color[3] = settings.env_color[3].wrapping_add(
                255i32
                    .wrapping_sub(settings.env_color[3])
                    .wrapping_mul(prim_alpha)
                    / 255,
            );
        }
        let (prim, env) = (settings.prim_color, settings.env_color);
        self.list.push(Command::PipeSync);
        self.list
            .push(Command::SetPipelineMode(PipelineMode::OnePrimitive));
        self.list.push(Command::SetCycleType(CycleType::TwoCycle));
        self.list.push(Command::SetBlendColor(BLEND_COLOR));
        self.list.push(Command::SetPrimColor {
            min_level: 0,
            lod_fraction: 0,
            color: rgba(prim),
        });
        self.list.push(Command::SetEnvColor(rgba(env)));
        let (clear, set) = if self.settings.uses_z_buffer() {
            (GeometryMode::NONE, GeometryMode::Z_BUFFER)
        } else {
            (GeometryMode::Z_BUFFER, GeometryMode::NONE)
        };
        self.list.push(Command::GeometryMode { clear, set });
        let lists = self.render_mode_lists();
        let list = if self.settings.env_color[3] == 255 {
            lists.opaque
        } else {
            lists.translucent
        };
        self.list.push(Command::SetSegment {
            segment: Segment::new(MODE_SEGMENT),
            base: list,
        });
    }

    /// Builds the reflection look-at for the model's place in the view, loads
    /// its two lights and moves the ring's cursor on.
    fn write_look_at(&mut self, mut view_position: Vec3) {
        if view_position.z == 0.0 {
            view_position.z = -0.1;
        }
        let ring = &mut self.settings.look_at_ring;
        let slot = ring.next_slot;
        assert!(
            slot < LOOK_AT_SLOT_COUNT,
            "the look-at cursor is inside the ring of {LOOK_AT_SLOT_COUNT} look-ats"
        );
        let up = Vec3::new(0.0, 1.0, 0.0);
        let mut lights = LookAtLights::default();
        let _unused_matrix = reflection_look_at(&ring.eye, &view_position, &up, &mut lights);
        self.list.push(Command::SetLookAt {
            axis: LookAtAxis::X,
            light: Address::LookAtRing {
                slot: slot as u8,
                axis: LookAtAxis::X,
            },
        });
        self.list.push(Command::SetLookAt {
            axis: LookAtAxis::Y,
            light: Address::LookAtRing {
                slot: slot as u8,
                axis: LookAtAxis::Y,
            },
        });
        self.env.write_look_at(slot, &lights);
        let ring = &mut self.settings.look_at_ring;
        ring.next_slot += 1;
        if ring.next_slot == LOOK_AT_SLOT_COUNT {
            ring.next_slot = 0;
        }
    }

    /// Makes or drops the pose container as the model needs, marks the zones
    /// and runs the animation overlay.
    fn prepare_pose_and_zones(&mut self, header: ModelHeader, scale: f32, position: &Vec3) {
        let skeleton = header.skeleton(&*self.env);
        let has_bones = self.settings.context.bone_matrices.is_some();
        if has_bones && skeleton.is_none() {
            self.settings.context.bone_matrices = None;
        } else if !has_bones && let Some(skeleton) = skeleton {
            let variant = self.settings.bone_matrix_variant;
            if variant == 0 {
                self.env
                    .create_bone_matrices(&mut self.settings.bone_matrices, skeleton);
            } else {
                self.env
                    .update_bone_matrices(&mut self.settings.bone_matrices, skeleton, variant);
            }
            self.settings.context.bone_matrices = self.settings.bone_matrices;
        }

        if let Some(zones) = self.settings.context.zone_block {
            self.env
                .activate_zones(zones, &self.view.camera_position, scale, position);
            if let Some(state) = self.settings.zone_state {
                self.env.mark_zone_state(state.get());
            }
        }

        if let Some(animation) = header.animation(&*self.env)
            && let Some(bones) = self.settings.context.bone_matrices
        {
            self.settings.context.anim_block = Some(animation);
            let context = self.settings.context;
            let vertices = context
                .vertex_block
                .expect("the draw has set the vertex block");
            let callbacks = context.vertex_normals.is_some()
                && self.settings.callbacks_enabled
                && self.settings.callback_set != LightingCallbacks::Flat.set()
                && self.settings.callback_set != LightingCallbacks::NegativeMode.set();
            self.env.animate_vertices(
                animation,
                vertices,
                bones,
                context.vertex_normals,
                callbacks,
            );
        }
    }
}

impl<E: ScreenDrawEnvironment, P: DrawMatrixPool> ModelDraw<'_, E, P> {
    /// Draws a model at screen coordinates: the orthographic projection is
    /// loaded, the model is placed at `coords` in the HUD's units of four per
    /// pixel (the origin if there are none), turned about z by `rotation_z`,
    /// scaled by four times `scale` and moved by `offset`, the render mode and
    /// the frustum test are switched off, and the perspective projection is
    /// loaded again. In widescreen with `widescreen`, the x position is
    /// scaled by the pane's aspect ratio over 4:3. Returns the model that
    /// was drawn.
    ///
    /// The original's `func_800DF944`.
    #[doc(alias = "func_800DF944")]
    pub fn draw_in_screen_space(
        &mut self,
        coords: Option<[f32; 2]>,
        rotation_z: f32,
        scale: f32,
        offset: Option<[f32; 2]>,
        widescreen: bool,
        model: Option<ModelAddress>,
    ) -> Option<ModelAddress> {
        self.env.load_orthographic(self.list, self.pool, widescreen);
        let mut position = match coords {
            Some(coords) => Vec3::new(coords[0] * 4.0 - 608.0, 456.0 - coords[1] * 4.0, -10.0),
            None => Vec3::new(0.0, 0.0, -10.0),
        };
        if widescreen && self.env.widescreen_enabled() {
            position.x *= self.env.current_pane_aspect_ratio() / 1.333_333_4;
        }
        let rotation = Vec3::new(0.0, 0.0, rotation_z);
        let extra_transform = match offset {
            Some(offset) => Vec3::new(offset[0], offset[1], 0.0),
            None => Vec3::ZERO,
        };
        self.settings.set_render_mode(0);
        self.settings.set_frustum_test(0);
        let drawn = self.draw(
            Some(&position),
            Some(&rotation),
            4.0 * scale,
            Some(&extra_transform),
            model,
        );
        self.env.reload_projection(self.list);
        drawn
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of the draw entry: what the oracle cannot see (the render
    //! context's copies of the arguments, which point into the draw's own frame
    //! in the original) and the paths that are easier to state here.

    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};

    use super::*;
    use crate::gfx::address::FrameBuffer;
    use crate::model::geometry::StackMatrix;
    use crate::model::settings::{HookSlot, ModelPointsHandle, RenderContext};

    /// Where the test model starts in the environment's memory.
    const BASE: u32 = 0x1000;

    /// Installs a sine table of `f32::sin` (not the game's), as the rotations of the matrix stack
    /// need one.
    fn install_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| {
                        (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin()
                    })
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words)
            .expect("the table has its length")
            .install();
    }

    /// A model: the header words the draw reads, the blocks they point to and
    /// one node that calls display list 5.
    fn model_bytes(flags: i16, skeleton: i32) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x200];
        let word = |bytes: &mut Vec<u8>, at: usize, value: i32| {
            bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
        };
        word(&mut bytes, 4, 0x100);
        bytes[8..10].copy_from_slice(&0x80i16.to_be_bytes());
        bytes[10..12].copy_from_slice(&flags.to_be_bytes());
        word(&mut bytes, 12, 0x90);
        word(&mut bytes, 16, 0xA0);
        word(&mut bytes, 24, skeleton);
        bytes[0x84..0x86].copy_from_slice(&2i16.to_be_bytes());
        bytes[0xB2..0xB4].copy_from_slice(&10u16.to_be_bytes());
        bytes[0xB4..0xB6].copy_from_slice(&20u16.to_be_bytes());
        word(&mut bytes, 0x100, 3);
        bytes[0x108..0x10A].copy_from_slice(&5i16.to_be_bytes());
        bytes
    }

    struct TestEnv {
        memory: Vec<u8>,
        log: Vec<String>,
        camera: Vec3,
        scale: f32,
        visible: bool,
        hooks: CallbackHooks,
        lights: Vec<usize>,
    }

    impl TestEnv {
        fn new(flags: i16, skeleton: i32) -> TestEnv {
            TestEnv {
                memory: model_bytes(flags, skeleton),
                log: Vec::new(),
                camera: Vec3::ZERO,
                scale: 1.0,
                visible: true,
                hooks: CallbackHooks::default(),
                lights: Vec::new(),
            }
        }

        fn model() -> Option<ModelAddress> {
            Some(ModelAddress(BASE))
        }

        fn bytes<const N: usize>(&self, address: ModelAddress) -> [u8; N] {
            let at = (address.word() - BASE) as usize;
            self.memory[at..at + N].try_into().unwrap()
        }
    }

    impl ModelMemory for TestEnv {
        fn read_i8(&self, address: ModelAddress) -> i8 {
            i8::from_be_bytes(self.bytes(address))
        }
        fn read_u8(&self, address: ModelAddress) -> u8 {
            u8::from_be_bytes(self.bytes(address))
        }
        fn read_i16(&self, address: ModelAddress) -> i16 {
            i16::from_be_bytes(self.bytes(address))
        }
        fn read_i32(&self, address: ModelAddress) -> i32 {
            i32::from_be_bytes(self.bytes(address))
        }
        fn read_f32(&self, address: ModelAddress) -> f32 {
            f32::from_be_bytes(self.bytes(address))
        }
    }

    impl GeometryEnvironment for TestEnv {
        fn bone_matrix(&mut self, _: BoneMatricesHandle, _: i32) -> bt_core::math::matrix::Mat4 {
            unreachable!()
        }
        fn store_model_point(&mut self, _: ModelPointsHandle, _: i32, _: &Vec3) {
            unreachable!()
        }
        fn sphere_is_visible(&mut self, _: &Vec3, _: f32) -> bool {
            self.log.push("sphere".into());
            self.visible
        }
        fn box_is_visible(&mut self, _: &Vec3, _: &Vec3) -> bool {
            unreachable!()
        }
        fn any_zone_inside(&mut self, _: Option<ModelAddress>, _: ModelAddress, _: u8) -> bool {
            unreachable!()
        }
        fn mark_zone_active(&mut self, _: i32, _: u8) {
            unreachable!()
        }
        fn transform_vertex_normals(
            &mut self,
            _: &mut MatrixStack,
            _: StackMatrix,
            _: &mut i32,
            _: i16,
        ) {
            unreachable!()
        }
        fn run_render_callback(
            &mut self,
            hook: DrawHook,
            _: &mut MatrixStack,
            _: StackMatrix,
            _: &mut i32,
            _: i16,
        ) {
            self.log.push(format!("render {}", hook.word()));
        }
    }

    impl DrawEnvironment for TestEnv {
        fn camera_position_and_rotation(&mut self) -> (Vec3, Vec3) {
            (self.camera, Vec3::new(1.0, 2.0, 3.0))
        }
        fn camera_scale(&mut self) -> f32 {
            self.scale
        }
        fn model_asset(&mut self, asset: i32) -> Option<ModelAddress> {
            self.log.push(format!("asset {asset}"));
            TestEnv::model()
        }
        fn animated_texture_offset(&mut self, slot: u8, entry: i32) -> Option<i32> {
            self.log.push(format!("texture {slot} {entry}"));
            (entry == 1).then_some(16)
        }
        fn create_bone_matrices(
            &mut self,
            bones: &mut Option<BoneMatricesHandle>,
            _: ModelAddress,
        ) {
            self.log.push("create bones".into());
            *bones = Some(BoneMatricesHandle(7));
        }
        fn update_bone_matrices(
            &mut self,
            bones: &mut Option<BoneMatricesHandle>,
            _: ModelAddress,
            variant: i32,
        ) {
            self.log.push(format!("update bones {variant}"));
            *bones = Some(BoneMatricesHandle(8));
        }
        fn write_bone_matrices<P: DrawMatrixPool>(
            &mut self,
            bones: BoneMatricesHandle,
            pool: &mut P,
        ) {
            self.log.push(format!("write bones {}", bones.0));
            // The matrices of the bones: the base and two more.
            for _ in 0..3 {
                pool.write_identity();
            }
        }
        fn write_look_at(&mut self, slot: usize, _: &LookAtLights) {
            self.lights.push(slot);
        }
        fn activate_zones(&mut self, _: ModelAddress, _: &Vec3, _: f32, _: &Vec3) {
            self.log.push("zones".into());
        }
        fn mark_zone_state(&mut self, state: i32) {
            self.log.push(format!("zone state {state}"));
        }
        fn animate_vertices(
            &mut self,
            _: ModelAddress,
            _: ModelAddress,
            _: BoneMatricesHandle,
            _: Option<ModelAddress>,
            callbacks: bool,
        ) {
            self.log.push(format!("animate {callbacks}"));
        }
        fn reload_projection(&mut self, list: &mut DisplayList) {
            self.log.push("reload".into());
            list.push(Command::PipeSync);
        }
        fn run_hook(&mut self, hook: DrawHook, argument: i32) {
            self.log.push(format!("hook {} {argument}", hook.word()));
        }
        fn callback_hooks(&mut self, set: u8) -> CallbackHooks {
            self.log.push(format!("set {set}"));
            self.hooks
        }
        fn run_begin_callback(
            &mut self,
            hook: DrawHook,
            _: &mut MatrixStack,
            context: &RenderContext,
            arguments: [i32; 2],
            camera: &Vec3,
        ) {
            self.log.push(format!(
                "begin {} {arguments:?} scale {} camera {}",
                hook.word(),
                context.scale,
                camera.x
            ));
        }
        fn run_end_callback(&mut self, hook: DrawHook) {
            self.log.push(format!("end {}", hook.word()));
        }
    }

    impl ScreenDrawEnvironment for TestEnv {
        fn load_orthographic<P: MatrixPool>(
            &mut self,
            _: &mut DisplayList,
            pool: &mut P,
            wide: bool,
        ) {
            self.log.push(format!("orthographic {wide}"));
            pool.write_identity();
            pool.write_identity();
        }
        fn widescreen_enabled(&mut self) -> bool {
            true
        }
        fn current_pane_aspect_ratio(&mut self) -> f32 {
            2.0
        }
    }

    #[derive(Default)]
    struct TestPool {
        slots: u32,
    }

    impl MatrixPool for TestPool {
        fn write_orthographic(
            &mut self,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
        ) -> MatrixSlot {
            self.write_identity()
        }
        fn write_identity(&mut self) -> MatrixSlot {
            self.slots += 1;
            MatrixSlot((self.slots - 1) * 64)
        }
        fn write_stack_top(&mut self, _: &MatrixStack) -> MatrixSlot {
            self.write_identity()
        }
        fn stack_top_exceeds_fixed_point(&mut self, _: &MatrixStack) -> bool {
            false
        }
    }

    impl DrawMatrixPool for TestPool {
        fn next_slot(&self) -> MatrixSlot {
            MatrixSlot(self.slots * 64)
        }
    }

    struct Parts {
        settings: DrawSettings,
        view: GeometryView,
        environment_map: EnvironmentMap,
        fog: FogState,
        stack: MatrixStack,
        list: DisplayList,
        pool: TestPool,
        env: TestEnv,
    }

    impl Parts {
        fn new(env: TestEnv) -> Parts {
            let mut settings = DrawSettings::default();
            settings.reset();
            Parts {
                settings,
                view: GeometryView::default(),
                environment_map: EnvironmentMap::default(),
                fog: FogState::default(),
                stack: MatrixStack::default(),
                list: DisplayList::new(),
                pool: TestPool::default(),
                env,
            }
        }

        fn model_draw(&mut self) -> ModelDraw<'_, TestEnv, TestPool> {
            ModelDraw {
                settings: &mut self.settings,
                view: &mut self.view,
                environment_map: &mut self.environment_map,
                fog: &mut self.fog,
                stack: &mut self.stack,
                list: &mut self.list,
                pool: &mut self.pool,
                env: &mut self.env,
            }
        }

        fn draw(
            &mut self,
            position: Option<&Vec3>,
            rotation: Option<&Vec3>,
            scale: f32,
            extra: Option<&Vec3>,
        ) -> Option<ModelAddress> {
            self.model_draw()
                .draw(position, rotation, scale, extra, TestEnv::model())
        }

        fn commands(&self) -> &[Command] {
            self.list.commands()
        }
    }

    #[test]
    fn a_model_beyond_the_axis_limit_is_rejected_before_anything_is_written() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        let far = Vec3::new(0.0, 30001.0, 0.0);
        assert_eq!(parts.draw(Some(&far), None, 1.0, None), None);
        assert!(parts.commands().is_empty());
        assert!(parts.env.log.is_empty(), "{:?}", parts.env.log);
        let edge = Vec3::new(30000.0, 0.0, 0.0);
        assert_eq!(
            parts.draw(Some(&edge), None, 1000.0, None),
            None,
            "the distance, not the axis"
        );
        let inside = Vec3::new(29999.0, 0.0, 0.0);
        assert!(parts.draw(Some(&inside), None, 1000.0, None).is_some());
    }

    #[test]
    fn the_draw_distance_shrinks_for_a_small_model_far_away() {
        // View distance 5000, local radius 10, scale 1, factor 1: 10 * 50 = 500 < 5000.
        let mut parts = Parts::new(TestEnv::new(0, 0));
        let far = Vec3::new(5000.0, 0.0, 0.0);
        assert_eq!(parts.draw(Some(&far), None, 1.0, None), None);
        assert!(
            parts.env.log.is_empty(),
            "no sphere test: {:?}",
            parts.env.log
        );
        // A model with a larger radius (a scale of 100) stays in range.
        assert!(parts.draw(Some(&far), None, 100.0, None).is_some());
        // The distance is the camera's scale times the default: 3000 < 5000.
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.env.scale = 0.1;
        assert_eq!(
            parts.draw(Some(&Vec3::new(3500.0, 0.0, 0.0)), None, 1000.0, None),
            None
        );
    }

    #[test]
    fn a_model_outside_the_frustum_is_rejected_and_the_settings_are_reset() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.env.visible = false;
        parts.settings.draw_distance = 1234.0;
        parts.settings.render_mode = 2;
        assert_eq!(parts.draw(None, None, 1.0, None), None);
        assert_eq!(parts.env.log, ["sphere"]);
        assert_eq!(parts.settings.draw_distance, DEFAULT_DRAW_DISTANCE);
        assert_eq!(parts.settings.render_mode, 0);
        assert!(!parts.settings.visible);
        assert!(parts.commands().is_empty());
        // With the frustum test off the sphere is not asked.
        parts.settings.frustum_test = false;
        assert!(parts.draw(None, None, 1.0, None).is_some());
        assert!(parts.settings.visible);
    }

    #[test]
    fn the_render_context_keeps_the_arguments_of_the_draw() {
        install_sine_table();
        let mut parts = Parts::new(TestEnv::new(0, 0));
        let position = Vec3::new(1.0, 2.0, 3.0);
        let rotation = Vec3::new(10.0, 20.0, 30.0);
        let extra = Vec3::new(4.0, 5.0, 6.0);
        parts.settings.extra_transform = ExtraTransform::Rotation(Vec3::new(7.0, 8.0, 9.0));
        parts.draw(Some(&position), Some(&rotation), 2.0, Some(&extra));
        let context = parts.settings.context;
        assert_eq!(context.position, position);
        assert_eq!(context.rotation, Some(rotation));
        assert_eq!(context.scale, 2.0);
        assert_eq!(context.extra_transform, Some(extra));
        assert_eq!(context.extra_rotation, Some(Vec3::new(7.0, 8.0, 9.0)));
        // The reset clears the blocks, and keeps what the draw was given.
        assert_eq!(context.gfx_block, None);
        // The next draw without them has none, but a scale that is not a rotation.
        parts.settings.extra_transform = ExtraTransform::Scale(Vec3::new(1.0, 1.0, 1.0));
        parts.draw(None, None, 1.0, None);
        let context = parts.settings.context;
        assert_eq!(context.position, Vec3::ZERO);
        assert_eq!(
            (
                context.rotation,
                context.extra_transform,
                context.extra_rotation
            ),
            (None, None, None)
        );
    }

    #[test]
    fn the_commands_of_a_plain_draw_are_in_the_originals_order() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.color_mode = ColorMode::PrimAndEnv;
        parts.settings.prim_color = [1, 2, 3, 4];
        parts.settings.env_color = [5, 6, 7, 255];
        assert_eq!(parts.draw(None, None, 1.0, None), TestEnv::model());
        let commands = parts.commands();
        assert_eq!(commands.len(), 13);
        let segment = |n| match commands[n] {
            Command::SetSegment { segment, .. } => segment.number(),
            other => panic!("{other:?}"),
        };
        assert_eq!((segment(0), segment(1)), (1, 2));
        assert_eq!(commands[2], Command::PipeSync);
        assert_eq!(
            commands[3],
            Command::SetPipelineMode(PipelineMode::OnePrimitive)
        );
        assert_eq!(commands[4], Command::SetCycleType(CycleType::TwoCycle));
        assert_eq!(
            commands[5],
            Command::SetBlendColor(Rgba8::new(0, 0, 0, 128))
        );
        assert!(matches!(
            commands[6],
            // The primitive alpha is folded into the environment alpha (see below).
            Command::SetPrimColor { color, .. } if color == Rgba8::new(1, 2, 3, 0)
        ));
        assert_eq!(commands[7], Command::SetEnvColor(Rgba8::new(5, 6, 7, 255)));
        assert_eq!(
            commands[8],
            Command::GeometryMode {
                clear: GeometryMode::Z_BUFFER,
                set: GeometryMode::NONE
            }
        );
        // The environment alpha is 255: the opaque list of mode 0.
        assert_eq!(segment(9), 3);
        assert!(matches!(
            commands[9],
            Command::SetSegment {
                base: Address::Static(StaticData::ModelOpaqueModes0),
                ..
            }
        ));
        assert!(matches!(
            commands[10],
            Command::Matrix {
                operation: MatrixOperation::Load,
                push: true,
                ..
            }
        ));
        assert!(matches!(
            commands[11],
            Command::CallList(Address::ModelData { .. })
        ));
        assert_eq!(commands[12], Command::PopMatrix { count: 1 });
    }

    #[test]
    fn a_translucent_model_in_a_depth_mode_uses_the_translucent_list_and_the_z_buffer() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.render_mode = 1;
        parts.settings.env_color[3] = 254;
        parts.draw(None, None, 1.0, None);
        let commands = parts.commands();
        assert_eq!(
            commands[8],
            Command::GeometryMode {
                clear: GeometryMode::NONE,
                set: GeometryMode::Z_BUFFER
            }
        );
        assert!(matches!(
            commands[9],
            Command::SetSegment {
                base: Address::Static(StaticData::ModelTranslucentModes1),
                ..
            }
        ));
    }

    #[test]
    fn a_primitive_alpha_is_folded_into_the_environment_alpha_unless_the_colour_mode_is_fade() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.prim_color[3] = 128;
        parts.settings.env_color[3] = 100;
        parts.draw(None, None, 1.0, None);
        // 100 + (155 * 128) / 255 = 177.
        assert!(matches!(
            parts.commands()[6],
            Command::SetPrimColor { color, .. } if color.a == 0
        ));
        assert_eq!(
            parts.commands()[7],
            Command::SetEnvColor(Rgba8::new(255, 255, 255, 177))
        );
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.color_mode = ColorMode::Fade;
        parts.settings.prim_color[3] = 128;
        parts.settings.env_color[3] = 100;
        parts.draw(None, None, 1.0, None);
        assert_eq!(
            parts.commands()[7],
            Command::SetEnvColor(Rgba8::new(255, 255, 255, 100))
        );
    }

    #[test]
    fn the_distance_fade_scales_the_environment_alpha_over_the_last_700_units() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.distance_fade = 1;
        parts.settings.draw_distance = 1000.0;
        // View distance 650: the fade starts at 300, (650 - 300) / 700 = 0.5, alpha 255 * 128 / 256.
        parts.draw(Some(&Vec3::new(650.0, 0.0, 0.0)), None, 1.0, None);
        assert_eq!(
            parts.commands()[7],
            Command::SetEnvColor(Rgba8::new(255, 255, 255, 127))
        );
        // Nearer than the start of the fade: unchanged.
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.distance_fade = 1;
        parts.settings.draw_distance = 1000.0;
        parts.draw(Some(&Vec3::new(299.0, 0.0, 0.0)), None, 1.0, None);
        assert_eq!(
            parts.commands()[7],
            Command::SetEnvColor(Rgba8::new(255, 255, 255, 255))
        );
    }

    #[test]
    fn animated_textures_set_the_segments_from_15_down() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.set_anim_texture_slot(3);
        parts.draw(None, None, 1.0, None);
        assert_eq!(
            parts
                .env
                .log
                .iter()
                .filter(|l| l.starts_with("texture 3"))
                .count(),
            7
        );
        let commands = parts.commands();
        // Entry 1 answers: segment 14, the texture block's offset (0x80 + 8 + 2 * 8) plus 16.
        assert_eq!(
            commands[2],
            Command::SetSegment {
                segment: Segment::new(14),
                base: Address::ModelData {
                    word: BASE + 0x80 + 8 + 16 + 16
                },
            }
        );
        assert_eq!(
            commands[1],
            Command::SetSegment {
                segment: Segment::new(2),
                base: Address::ModelData {
                    word: BASE + 0x80 + 8 + 16
                },
            }
        );
    }

    #[test]
    fn the_mode_lists_of_the_flags_are_called_and_ended() {
        for (flags, lists) in [
            (2, ModeLists::Flag2),
            (128, ModeLists::Flag128),
            (256, ModeLists::Flag256),
            (130, ModeLists::Flag2),
        ] {
            let mut parts = Parts::new(TestEnv::new(flags, 0));
            parts.draw(None, None, 1.0, None);
            assert_eq!(parts.view.mode_lists, Some(lists));
            let commands = parts.commands();
            assert_eq!(
                commands[10],
                Command::CallList(Address::Static(lists.data())),
                "{flags}"
            );
            assert_eq!(
                *commands.last().unwrap(),
                Command::CallList(Address::Static(StaticData::ModelEndModes))
            );
        }
    }

    #[test]
    fn the_ring_of_look_ats_hands_out_its_slots_in_turn_and_wraps() {
        let mut parts = Parts::new(TestEnv::new(4, 0));
        for _ in 0..33 {
            parts.draw(None, None, 1.0, None);
        }
        let expected: Vec<usize> = (0..32).chain(0..1).collect();
        assert_eq!(parts.env.lights, expected);
        assert_eq!(parts.settings.look_at_ring.next_slot, 1);
        // A model with its view position on the camera plane gets the nudge.
        let looks: Vec<_> = parts
            .commands()
            .iter()
            .filter(|c| matches!(c, Command::SetLookAt { .. }))
            .collect();
        assert_eq!(looks.len(), 66);
        assert_eq!(
            *looks[1],
            Command::SetLookAt {
                axis: LookAtAxis::Y,
                light: Address::LookAtRing {
                    slot: 0,
                    axis: LookAtAxis::Y
                }
            }
        );
    }

    #[test]
    fn the_fog_colour_is_written_once_for_a_model_with_the_flag() {
        let mut parts = Parts::new(TestEnv::new(32, 0));
        parts.fog.color = [1, 2, 3, 4];
        parts.draw(None, None, 1.0, None);
        parts.draw(None, None, 1.0, None);
        let fogs = parts
            .commands()
            .iter()
            .filter(|c| matches!(c, Command::SetFogColor(_)))
            .count();
        assert_eq!(fogs, 1);
    }

    #[test]
    fn a_skinned_model_multiplies_the_projection_writes_its_bones_and_reloads() {
        let mut parts = Parts::new(TestEnv::new(64 | 2, 0xC0));
        parts.draw(None, None, 1.0, None);
        assert_eq!(
            parts.env.log,
            ["sphere", "create bones", "write bones 7", "reload"]
        );
        let commands = parts.commands();
        let matrix = commands
            .iter()
            .position(|c| matches!(c, Command::Matrix { .. }))
            .unwrap();
        assert_eq!(
            commands[matrix],
            Command::Matrix {
                matrix: MatrixSlot(0).address(),
                target: MatrixTarget::Projection,
                operation: MatrixOperation::Multiply,
                push: false,
            }
        );
        // The bones start behind the model matrix and one more matrix (the base).
        assert_eq!(
            commands[matrix + 1],
            Command::SetSegment {
                segment: Segment::new(5),
                base: Address::Frame {
                    buffer: FrameBuffer::Matrices,
                    offset: 64 + 64
                },
            }
        );
        assert_eq!(
            commands[matrix + 2],
            Command::SetSegment {
                segment: Segment::new(6),
                base: Address::Static(StaticData::ModelModeListsFlag2)
            }
        );
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, Command::PopMatrix { .. }))
        );
        assert_eq!(parts.pool.slots, 4);
        // A pose variant other than 0 updates the pose instead; a pose the draw has is kept.
        let mut parts = Parts::new(TestEnv::new(0, 0xC0));
        parts.settings.bone_matrix_variant = 3;
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.env.log, ["sphere", "update bones 3"]);
        assert_eq!(parts.settings.bone_matrices, Some(BoneMatricesHandle(8)));
        let mut parts = Parts::new(TestEnv::new(0, 0xC0));
        parts.settings.context.bone_matrices = Some(BoneMatricesHandle(1));
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.env.log, ["sphere"]);
        // A model without a skeleton drops the pose of the context.
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.context.bone_matrices = Some(BoneMatricesHandle(1));
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.settings.context.bone_matrices, None);
    }

    #[test]
    #[should_panic(expected = "bone matrices")]
    fn a_skinned_model_without_bone_matrices_stops() {
        let mut parts = Parts::new(TestEnv::new(64, 0));
        parts.draw(None, None, 1.0, None);
    }

    #[test]
    fn the_callbacks_of_the_set_run_around_the_walk_and_the_geometry_callback_is_cleared() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.env.hooks = CallbackHooks {
            begin: DrawHook::from_word(11),
            geometry: DrawHook::from_word(12),
            end: DrawHook::from_word(13),
        };
        parts.settings.callbacks_enabled = true;
        parts.settings.callback_set = 2;
        parts.settings.callback_args = [8, 9];
        parts.settings.pre_draw_hook = HookSlot {
            callback: DrawHook::from_word(21),
            argument: -1,
        };
        parts.settings.post_draw_hook = HookSlot {
            callback: DrawHook::from_word(22),
            argument: -2,
        };
        parts.draw(Some(&Vec3::new(3.0, 0.0, 0.0)), None, 2.0, None);
        assert_eq!(
            parts.env.log,
            [
                "sphere",
                "hook 21 -1",
                "set 2",
                "begin 11 [8, 9] scale 2 camera 0",
                "end 13",
                "hook 22 -2"
            ]
        );
        assert_eq!(parts.view.render_callback, None);
        // The reset clears the hooks and the callbacks, and keeps their arguments.
        assert_eq!(
            parts.settings.pre_draw_hook,
            HookSlot {
                callback: None,
                argument: -1
            }
        );
        assert!(!parts.settings.callbacks_enabled);
        assert_eq!(parts.settings.callback_args, [8, 9]);
    }

    #[test]
    fn the_geometry_callback_of_the_set_is_the_walkers_render_callback() {
        // A node of command 17 (a display list with callbacks) at the model's chain runs the
        // render callback of the walker's view, which the draw sets from the callback set.
        let mut env = TestEnv::new(0, 0);
        env.memory[0x100..0x104].copy_from_slice(&17i32.to_be_bytes());
        env.hooks = CallbackHooks {
            begin: None,
            geometry: DrawHook::from_word(12),
            end: None,
        };
        let mut parts = Parts::new(env);
        parts.settings.callbacks_enabled = true;
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.env.log, ["sphere", "set 0", "render 12"]);
        assert_eq!(parts.view.render_callback, None);
        // Without the callbacks the walker has none.
        let mut env = TestEnv::new(0, 0);
        env.memory[0x100..0x104].copy_from_slice(&17i32.to_be_bytes());
        env.hooks.geometry = DrawHook::from_word(12);
        let mut parts = Parts::new(env);
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.env.log, ["sphere"]);
    }

    #[test]
    fn the_animation_overlay_takes_its_second_entry_with_callbacks_and_normals() {
        let mut env = TestEnv::new(0, 0xC0);
        env.memory[0x28..0x2C].copy_from_slice(&0xE0i32.to_be_bytes());
        env.memory[0x38..0x3C].copy_from_slice(&0xF0i32.to_be_bytes());
        let mut parts = Parts::new(env);
        parts.settings.callbacks_enabled = true;
        parts.draw(None, None, 1.0, None);
        assert!(
            parts.env.log.contains(&"animate true".to_string()),
            "{:?}",
            parts.env.log
        );
        for set in [2, 3] {
            let mut env = TestEnv::new(0, 0xC0);
            env.memory[0x28..0x2C].copy_from_slice(&0xE0i32.to_be_bytes());
            env.memory[0x38..0x3C].copy_from_slice(&0xF0i32.to_be_bytes());
            let mut parts = Parts::new(env);
            parts.settings.callbacks_enabled = true;
            parts.settings.callback_set = set;
            parts.draw(None, None, 1.0, None);
            assert!(
                parts.env.log.contains(&"animate false".to_string()),
                "{set}: {:?}",
                parts.env.log
            );
        }
    }

    #[test]
    fn the_zones_are_marked_with_the_zone_state_when_the_model_has_zones() {
        let mut env = TestEnv::new(0, 0);
        env.memory[0x20..0x24].copy_from_slice(&0xD0i32.to_be_bytes());
        let mut parts = Parts::new(env);
        parts.settings.set_zone_state(5);
        parts.draw(None, None, 1.0, None);
        assert_eq!(parts.env.log, ["sphere", "zones", "zone state 5"]);
    }

    #[test]
    fn a_model_from_the_asset_cache_is_asked_for_by_the_override() {
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.set_model_override(0x637, 100.0, 50.0);
        let drawn = parts.model_draw().draw(None, None, 1.0, None, None);
        assert_eq!(drawn, TestEnv::model());
        assert_eq!(parts.env.log, ["sphere", "asset 1591"]);
    }

    #[test]
    fn the_screen_draw_places_the_model_by_its_coordinates_and_switches_modes_off() {
        install_sine_table();
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts.settings.render_mode = 3;
        let drawn = parts.model_draw().draw_in_screen_space(
            Some([100.0, 50.0]),
            15.0,
            0.5,
            Some([1.0, 2.0]),
            true,
            TestEnv::model(),
        );
        assert_eq!(drawn, TestEnv::model());
        // No sphere test and the mode-0 lists, in widescreen with an aspect of 2: x = (2 / 4:3) * -208.
        assert_eq!(parts.env.log, ["orthographic true", "reload"]);
        assert_eq!(
            parts.commands()[0],
            Command::SetSegment {
                segment: Segment::new(1),
                base: Address::ModelData {
                    word: BASE + 0xA0 + 24
                },
            }
        );
        let context = parts.settings.context;
        assert_eq!(context.scale, 2.0);
        assert_eq!(
            context.position,
            Vec3::new(
                (2.0 / 1.333_333_4) * (100.0 * 4.0 - 608.0),
                456.0 - 50.0 * 4.0,
                -10.0
            )
        );
        assert_eq!(context.rotation, Some(Vec3::new(0.0, 0.0, 15.0)));
        assert_eq!(context.extra_transform, Some(Vec3::new(1.0, 2.0, 0.0)));
        assert_eq!(parts.pool.slots, 3);
        // Without widescreen in the argument the position is not scaled.
        let mut parts = Parts::new(TestEnv::new(0, 0));
        parts
            .model_draw()
            .draw_in_screen_space(None, 0.0, 1.0, None, false, TestEnv::model());
        assert_eq!(parts.settings.context.position, Vec3::new(0.0, 0.0, -10.0));
        assert_eq!(parts.settings.context.extra_transform, Some(Vec3::ZERO));
    }
}
