//! The bubble: a camera-facing quad that bends the picture behind it.
//!
//! Ported from `overlays/ch/bubble.c` (decomp `dd255b2`): its one function,
//! the draw. The bubbles of the boss of Jolly Roger's Lagoon and of the
//! bubble elevator call it once per bubble and frame.
//!
//! # What the original does
//!
//! A bubble is a quad of two sizes that faces the camera at a position of
//! the world. Bubbles farther from the camera than a given distance are not
//! drawn (the function returns 0). For the others the function
//!
//! 1. moves the matrix stack to the bubble (the camera's rotation, the
//!    bubble's position as the translation) and puts the matrix into the
//!    frame's matrix pool;
//! 2. works out where the bubble is on the screen and copies the 32 by 32
//!    pixels of the colour image that lie there (a window of 36 by 32 pixels
//!    starting at the nearest multiple of four to the left, which the tile's
//!    size then shifts back) into the texture memory, as a texture of the
//!    quad;
//! 3. draws the quad with that texture and the bubble's own picture
//!    (assets 0x9CC for the framebuffer copy's set-up and 0x9CB for the
//!    picture of the bubble), in two passes: the first refracts (the copy of
//!    the picture behind the bubble is shifted by the bubble's colour), the
//!    second adds the picture of the bubble on top, translucent.
//!
//! The 8 vertices of the two quads are written into the frame's vertex
//! pool.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbubble_entrypoint_0` | [`draw_bubble`] |
//! | `BubbleDrawContext` (the three cursors of the caller) | [`FrameBuffers`] (the list, the matrices, the vertices) |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The caller's cursors** are the frame's three buffers: the original
//!   appends commands at `ctx->gfx`, a matrix at `ctx->mtx` and eight
//!   vertices at `ctx->verts`, and moves each cursor on.
//! - **The commands** are the typed commands for the words the original
//!   writes by hand (a macro `BUBBLE_COMMAND` per word): `gSPMatrix`,
//!   `gDPPipeSync`, `gSPGeometryMode` twice, `gSPTexture`, `gDPSetTextureLOD`,
//!   `gDPSetCycleType`, `gDPSetCombineLERP`, `gDPSetRenderMode` (the render
//!   mode: translucent surfaces with a depth test and the translucent depth mode, the first cycle passing
//!   the pixel on), `gDPSetTextureImage`,
//!   `gDPSetTile`, `gDPLoadSync`, `gDPLoadTile`, `gDPSetTileSize`,
//!   `gSPVertex`, `gSP2Triangles`, `gDPSetPrimColor`, `gDPSetTextureLUT` and
//!   `gSPPopMatrix`. The oracle compares their encoding with the words of the
//!   original.
//! - **The vertex flag.** The original does not write the halfword at +6 of
//!   a vertex; the RSP ignores it. The port writes 0 (the adapter leaves
//!   those bytes of the case's buffer alone) \[A\].
//! - **The framebuffer.** The original takes the address of the colour image
//!   from the video code (`func_80014F00`, not ported: [`BubbleEnvironment`])
//!   and adds the byte offset of the copied window to it; the port names the
//!   image and the offset ([`Address::ImageAt`]).
//! - **The assets** come from the asset cache (`func_800D674C`,
//!   [`SpriteAssets`]) in the order of the original: 0x9CC, then 0x9CB. The
//!   texture of the framebuffer copy is asked for before the copy is set up.
//! - **The projection** of the bubble's position (`func_800E4140`,
//!   `bt_render::camera::current::is_on_current_screen`) runs for the current
//!   slot of the frame driver ([`ViewSlots`]); its result is not read.
//! - **The current view** (`func_800E3980`, `func_800E401C`: the camera's
//!   position and rotation matrix) is an argument, as in `bt_render::camera`.
//! - **A view that is NULL or an asset that the cache cannot load:** the
//!   original reads through the NULL pointer; the port panics (an asset that
//!   is `None`).
//! - **Clamped window.** The window of the copy starts at `x` in 0 to 272
//!   and `y` in 0 to 196, so that 32 pixels (36 for the shift) fit into the
//!   304 by 228 image.
//! - **Floats to integers** (`width`, `height`, `x`, `y`) go through
//!   [`truncate_to_i32`]: the console stops for a value outside the `i32`
//!   range, an infinity or a NaN, and so does the port.

use bt_assets::cache::AssetData;
use bt_assets::model::N64Vertex;
use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{self, Vec3};

use crate::camera::current::is_on_current_screen;
use crate::camera::lens::ViewSlots;
use crate::camera::view::View;
use crate::gfx::arena::FrameBuffers;
use crate::gfx::combine::{
    AlphaCombine, AlphaFactor, AlphaTerm, ColorA, ColorB, ColorC, ColorCombine, ColorD,
    CombineCycle, CombineMode,
};
use crate::gfx::display_list::{
    Address, AssetId, Command, CycleType, DisplayList, FrameBuffer, GeometryMode, ImageFormat,
    ImageHandle, MatrixOperation, MatrixTarget, PixelSize, RenderMode, TexelCoord, TextureLod,
    TextureLut, TileIndex, TileWrap,
};
use crate::gfx::matrix::top_as_fixed_point;
use crate::gfx::modes::{Blend, DepthMode};
use crate::sprite::frame_texture::{WrapMode, load_frame_texture};
use crate::sprite::{SpriteAsset, SpriteAssets};

/// The asset of the picture of the bubble (the second texture).
const BUBBLE_PICTURE: u16 = 0x9CB;
/// The asset whose frame sets the tile up for the copy of the framebuffer
/// (the first texture).
const BUBBLE_COPY_SETUP: u16 = 0x9CC;

/// The width of the colour image in pixels (a literal of the C).
const IMAGE_WIDTH: i32 = 304;
/// The largest left edge of the copied window: 304 minus 32 (a literal of
/// the C).
const WINDOW_MAX_X: i32 = 272;
/// The largest top edge of the copied window: 228 minus 32 (a literal of the
/// C).
const WINDOW_MAX_Y: i32 = 196;
/// The factor of the size to the width and height of the quad, in units per
/// unit of size (a literal of the C).
const QUAD_PER_SIZE: f32 = 200.0;
/// The factor of the size to the offset of the copied window from the
/// bubble's centre on the screen, in pixels (a literal of the C).
const WINDOW_PER_SIZE: f32 = 25.0;
/// The size of the copied window in texels, as the last texel: 32 columns
/// and rows, and three more columns to line the window up (the load starts
/// at a multiple of four).
const WINDOW_LAST_COLUMN: i32 = 35;
/// The last row of the copied window.
const WINDOW_LAST_ROW: i32 = 31;
/// The last texel of the 32 by 32 picture the window shows.
const PICTURE_LAST_TEXEL: i32 = 31;
/// Where the copy goes in the texture memory, in 64-bit words.
const COPY_MEMORY_OFFSET: u16 = 0x80;
/// The length of a line of the copy in the texture memory, in 64-bit words
/// (36 texels of 16 bits, rounded up).
const COPY_LINE: u16 = 9;
/// The colour of the first quad's vertices (red, green, blue, alpha).
const REFRACTION_COLOR: [u8; 4] = [0xB4, 0xF0, 0xFF, 0xA0];
/// The colour of the second quad's vertices.
const PICTURE_COLOR: [u8; 4] = [0xFF; 4];
/// The primitive colour of the second pass.
const PICTURE_PRIMITIVE_COLOR: Rgba8 = Rgba8::new(0x50, 0xF0, 0xFF, 0xFF);

/// What the bubble asks of the rest of the game: the asset cache, the
/// frame driver's view slots (for the projection) and the video code.
pub trait BubbleEnvironment: SpriteAssets + ViewSlots {
    /// The image the RDP draws the picture into now. The original's
    /// `func_80014F00` (`core1/1E2C940.c`, the video code, not ported yet).
    fn frame_image(&mut self) -> ImageHandle;
}

/// One bubble to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bubble {
    /// Where the bubble is in the world.
    pub position: Vec3,
    /// The size of the quad in the world's units over 200 (width and
    /// height).
    pub size: [f32; 2],
    /// A factor on the size.
    pub scale: f32,
    /// The distance from the camera beyond which the bubble is not drawn;
    /// 0 or less draws it at any distance.
    pub max_distance: f32,
}

/// The sprite of the asset cache with the id the commands name it by.
fn sprite(assets: &mut impl SpriteAssets, id: u16) -> SpriteAsset {
    let data: AssetData = assets
        .asset(i32::from(id))
        .expect("the asset cache could not load a bubble texture");
    SpriteAsset::new(AssetId(u32::from(id)), data)
}

/// The colour combiner of the first pass: the framebuffer copy times the
/// shade, with the alpha of the bubble's picture.
const REFRACTION_COMBINE: CombineMode = CombineMode {
    first: CombineCycle {
        color: ColorCombine {
            a: ColorA::Texel1,
            b: ColorB::Zero,
            c: ColorC::Shade,
            d: ColorD::Zero,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Texel0,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Shade,
            d: AlphaTerm::Zero,
        },
    },
    second: CombineCycle {
        color: ColorCombine {
            a: ColorA::Zero,
            b: ColorB::Zero,
            c: ColorC::Zero,
            d: ColorD::Combined,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Zero,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Zero,
            d: AlphaTerm::Combined,
        },
    },
};

/// The colour combiner of the second pass: the bubble's picture blended
/// towards the primitive colour, times the shade.
const PICTURE_COMBINE: CombineMode = CombineMode {
    first: CombineCycle {
        color: ColorCombine {
            a: ColorA::Texel0,
            b: ColorB::Primitive,
            c: ColorC::Texel0,
            d: ColorD::Primitive,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Texel0,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Shade,
            d: AlphaTerm::Zero,
        },
    },
    second: CombineCycle {
        color: ColorCombine {
            a: ColorA::Combined,
            b: ColorB::Zero,
            c: ColorC::Shade,
            d: ColorD::Zero,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Zero,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Zero,
            d: AlphaTerm::Combined,
        },
    },
};

/// The four vertices of a quad of `size` (width, height) around the
/// origin, in the order of the original: row by row, each row left to
/// right. The texture coordinates run from `last_texel.0` at the left
/// column to 0 at the right (mirrored in s) and from 0 at the top row to
/// `last_texel.1` at the bottom, in 1/64 texels. The position and the
/// texture coordinates are 16-bit fields of the vertex: the integers are
/// truncated to them.
fn quad(size: (i32, i32), last_texel: (i32, i32), color: [u8; 4]) -> [N64Vertex; 4] {
    let (width, height) = size;
    let (last_s, last_t) = last_texel;
    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(column, row): (i32, i32)| N64Vertex {
        position: [
            (width >> 1).wrapping_sub(column.wrapping_mul(width)) as i16,
            (height >> 1).wrapping_sub(row.wrapping_mul(height)) as i16,
            0,
        ],
        flags: 0,
        texture: [
            ((column ^ 1).wrapping_mul(last_s) << 6) as i16,
            (last_t.wrapping_mul(row) << 6) as i16,
        ],
        color,
    })
}

/// The render state of the first pass: the geometry mode, the texture, two
/// cycles with the refraction's combiner, and the translucent render mode
/// with a depth test.
fn push_render_state(list: &mut DisplayList) {
    list.push(Command::PipeSync);
    list.push(Command::GeometryMode {
        clear: GeometryMode::Z_BUFFER
            .union(GeometryMode::SHADE)
            .union(GeometryMode::FOG)
            .union(GeometryMode::LIGHTING)
            .union(GeometryMode::TEXTURE_GEN)
            .union(GeometryMode::TEXTURE_GEN_LINEAR)
            .union(GeometryMode::LOD)
            .union(GeometryMode::SHADING_SMOOTH),
        set: GeometryMode::NONE,
    });
    list.push(Command::GeometryMode {
        clear: GeometryMode::NONE,
        set: GeometryMode::SHADING_SMOOTH
            .union(GeometryMode::SHADE)
            .union(GeometryMode::Z_BUFFER),
    });
    list.push(Command::Texture {
        scale_s: 0x8000,
        scale_t: 0x8000,
        level: 0,
        tile: TileIndex::RENDER,
        on: true,
    });
    list.push(Command::SetTextureLod(TextureLod::Tile));
    list.push(Command::SetCycleType(CycleType::TwoCycle));
    list.push(Command::SetCombine(REFRACTION_COMBINE));
    list.push(Command::SetRenderMode(RenderMode {
        depth_compare: true,
        depth_mode: DepthMode::Translucent,
        first_cycle: Blend::PASS,
        ..RenderMode::TRANSLUCENT_SURFACE
    }));
}

/// Loads the window of the colour image `image` whose top left corner is
/// near (`x`, `y`) into the texture memory, and sets tile 1 to the 32 by 32
/// pixels at (`x`, `y`) in it: the load starts at the multiple of four to
/// the left of `x`, and the tile moves back by what that dropped.
fn push_copy_window(list: &mut DisplayList, image: ImageHandle, x: i32, y: i32) {
    let window = (y * IMAGE_WIDTH) << 1;
    let window = window.wrapping_add((x & 0xFFFC) << 1);
    list.push(Command::SetTextureImage {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        width: IMAGE_WIDTH as u16,
        image: Address::ImageAt {
            image,
            offset: window as u32,
        },
    });
    list.push(Command::SetTile {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        line: COPY_LINE,
        memory_offset: COPY_MEMORY_OFFSET,
        tile: TileIndex::LOAD,
        palette: 0,
        t: TileWrap::CLAMP,
        s: TileWrap::CLAMP,
    });
    list.push(Command::LoadSync);
    list.push(Command::LoadTile {
        tile: TileIndex::LOAD,
        left: TexelCoord::from_texels(0),
        top: TexelCoord::from_texels(0),
        right: TexelCoord::from_texels(WINDOW_LAST_COLUMN),
        bottom: TexelCoord::from_texels(WINDOW_LAST_ROW),
    });
    list.push(Command::PipeSync);
    list.push(Command::SetTile {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        line: COPY_LINE,
        memory_offset: COPY_MEMORY_OFFSET,
        tile: TileIndex::new(1),
        palette: 0,
        t: TileWrap::CLAMP,
        s: TileWrap::CLAMP,
    });
    let shift = 3 - x % 4;
    list.push(Command::SetTileSize {
        tile: TileIndex::new(1),
        left: TexelCoord::from_texels(shift),
        top: TexelCoord::from_texels(0),
        right: TexelCoord::from_texels(shift + PICTURE_LAST_TEXEL),
        bottom: TexelCoord::from_texels(WINDOW_LAST_ROW),
    });
}

/// Draws a bubble. Returns `false`, having written nothing, if the bubble is
/// farther from the camera than its largest distance.
///
/// # Panics
///
/// As [`truncate_to_i32`] for a size, a scale or a screen position that the
/// console does not convert; as [`top_as_fixed_point`] for a matrix element of
/// 32768 or more; as [`load_frame_texture`] for a texture with a width or
/// height of 0; if the asset cache cannot load a texture; and if a frame
/// buffer is full.
#[doc(alias = "chbubble_entrypoint_0")]
pub fn draw_bubble(
    buffers: &mut FrameBuffers<'_>,
    stack: &mut MatrixStack,
    view: &View,
    env: &mut impl BubbleEnvironment,
    bubble: &Bubble,
) -> bool {
    let camera = view.position();
    // Cull when farther than the largest distance.
    if bubble.max_distance > 0.0
        && bubble.max_distance * bubble.max_distance
            < vec3::distance_squared(&bubble.position, &camera)
    {
        return false;
    }
    // Move to the bubble position.
    let position = bubble.position;
    stack.reset_to(view.camera_to_world());
    stack.set_translation(position.x, position.y, position.z);
    let matrix = top_as_fixed_point(stack);
    let matrix_slot = buffers.matrices.push(matrix);
    buffers.display_list.push(Command::Matrix {
        matrix: Address::Frame {
            buffer: FrameBuffer::Matrices,
            offset: matrix_slot as u32 * 64,
        },
        target: MatrixTarget::ModelView,
        operation: MatrixOperation::Load,
        push: true,
    });
    let width = truncate_to_i32(bubble.size[0] * QUAD_PER_SIZE * bubble.scale);
    let height = truncate_to_i32(bubble.size[1] * QUAD_PER_SIZE * bubble.scale);
    let (_, screen) = is_on_current_screen(env, &bubble.position);
    // Keep the framebuffer copy area on screen.
    let x = truncate_to_i32(screen[0] + bubble.size[0] * WINDOW_PER_SIZE).clamp(0, WINDOW_MAX_X);
    let y = truncate_to_i32(screen[1] + bubble.size[1] * WINDOW_PER_SIZE).clamp(0, WINDOW_MAX_Y);
    let list = &mut *buffers.display_list;
    push_render_state(list);
    // The tile set-up of the first texture; its size is not used.
    let copy_setup = sprite(env, BUBBLE_COPY_SETUP);
    load_frame_texture(
        list,
        &copy_setup,
        0,
        0,
        TileIndex::RENDER,
        WrapMode::REPEAT,
        WrapMode::REPEAT,
    );
    // Copy the window of the colour image behind the bubble.
    let image = env.frame_image();
    push_copy_window(list, image, x, y);
    let first_vertex = buffers.vertices.len();
    list.push(Command::LoadVertices {
        vertices: Address::Frame {
            buffer: FrameBuffer::Vertices,
            offset: first_vertex as u32 * 16,
        },
        count: 8,
        first: 0,
    });
    list.push(Command::Triangles2 {
        first: [0, 1, 3],
        second: [0, 3, 2],
    });
    // The bubble's own picture; its size scales the second quad's texture
    // coordinates.
    let picture = sprite(env, BUBBLE_PICTURE);
    let picture_size = load_frame_texture(
        list,
        &picture,
        0,
        0,
        TileIndex::RENDER,
        WrapMode::CLAMP,
        WrapMode::CLAMP,
    );
    list.push(Command::PipeSync);
    list.push(Command::SetCombine(PICTURE_COMBINE));
    list.push(Command::SetPrimColor {
        min_level: 0,
        lod_fraction: 0,
        color: PICTURE_PRIMITIVE_COLOR,
    });
    list.push(Command::Triangles2 {
        first: [7, 4, 5],
        second: [6, 4, 7],
    });
    list.push(Command::PipeSync);
    list.push(Command::SetTextureLut(TextureLut::None));
    list.push(Command::PopMatrix { count: 1 });
    // The vertices of the two quads, written after the commands: the
    // texture coordinates of the first run over the 32 by 32 copy, those of
    // the second over the bubble's picture.
    let refraction = quad(
        (width, height),
        (PICTURE_LAST_TEXEL, PICTURE_LAST_TEXEL),
        REFRACTION_COLOR,
    );
    let last_texel = (
        picture_size.width.wrapping_sub(1),
        picture_size.height.wrapping_sub(1),
    );
    for vertex in refraction
        .into_iter()
        .chain(quad((width, height), last_texel, PICTURE_COLOR))
    {
        buffers.vertices.push(vertex);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::lens::{ViewportRect, ViewportSize};
    use crate::gfx::arena::Arena;
    use crate::gfx::display_list::DisplayList;
    use crate::gfx::matrix::FixedPointMatrix;

    /// An environment that stops at the first question: the function has
    /// not been culled when it asks.
    struct Stops;

    impl ViewSlots for Stops {
        fn viewport(&mut self, _: usize) -> ViewportRect {
            unreachable!("reached the viewport")
        }
        fn full_viewport(&mut self, _: usize) -> ViewportRect {
            unreachable!("reached the viewport")
        }
        fn set_fov(&mut self, _: usize, _: f32) {
            unreachable!("reached the field of view")
        }
        fn fov(&mut self, _: usize) -> f32 {
            unreachable!("reached the field of view")
        }
        fn current(&mut self) -> usize {
            panic!("reached the projection")
        }
        fn view(&mut self, _: usize) -> Option<&View> {
            unreachable!("reached the view")
        }
        fn viewport_size(&mut self, _: usize) -> Option<ViewportSize> {
            unreachable!("reached the viewport")
        }
    }

    impl SpriteAssets for Stops {
        fn asset(&mut self, _: i32) -> Option<AssetData> {
            unreachable!("reached the assets")
        }
        fn is_cached(&mut self, _: i32) -> bool {
            unreachable!("reached the assets")
        }
    }

    impl BubbleEnvironment for Stops {
        fn frame_image(&mut self) -> ImageHandle {
            unreachable!("reached the image")
        }
    }

    fn draw(position: f32, max_distance: f32) -> bool {
        let (mut list, mut matrices, mut vertices) = (
            DisplayList::new(),
            Arena::<FixedPointMatrix>::with_capacity(4),
            Arena::<N64Vertex>::with_capacity(16),
        );
        let mut buffers = FrameBuffers {
            display_list: &mut list,
            matrices: &mut matrices,
            vertices: &mut vertices,
        };
        let bubble = Bubble {
            position: Vec3 {
                x: position,
                y: 0.0,
                z: 0.0,
            },
            size: [1.0, 1.0],
            scale: 1.0,
            max_distance,
        };
        draw_bubble(
            &mut buffers,
            &mut MatrixStack::new(),
            &View::zeroed(),
            &mut Stops,
            &bubble,
        )
    }

    #[test]
    fn a_bubble_farther_than_the_largest_distance_is_culled() {
        assert!(!draw(3.5, 3.0));
        assert!(!draw(-3.5, 3.0));
    }

    #[test]
    #[should_panic(expected = "reached the projection")]
    fn a_bubble_at_exactly_the_largest_distance_is_drawn() {
        let _ = draw(3.0, 3.0);
    }

    #[test]
    #[should_panic(expected = "reached the projection")]
    fn no_largest_distance_draws_at_any_distance() {
        let _ = draw(1.0e4, 0.0);
    }
}
