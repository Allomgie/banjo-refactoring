//! `world::scene::props` (TU `overlays/gs/propprop.c`, overlay `gspropprop`): the cube props' scene side. Wave 4d,
//! unit l7/props (plan `plans/4d/l7/props.md`).
//!
//! | Original | Rust |
//! |---|---|
//! | `gspropprop_entrypoint_0` | [`prop_position`] |
//! | `func_8080001C_gspropprop` | [`sprite_prop_extent`] |
//! | `func_80800050_gspropprop` | [`model_prop_extent`] |
//! | `gspropprop_entrypoint_1` | [`prop_radius`] |
//! | `gspropprop_entrypoint_2` | [`advance_sprite_prop`] (+ the pure [`sprite_frame`]) |
//! | `gspropprop_entrypoint_3` | [`draw_plain_prop`] |
//!
//! The functions are free functions over [`PropsWorld`] (the framework's props, which are 4a group 2's, plus the
//! narrow [`PropServices`] with one method per callee of another unit); there is no state. The scene's seams
//! `SceneWorld::advance_sprite_prop` and `SceneWorld::draw_plain_prop` are bound by the concrete world calling
//! [`advance_sprite_prop`] and [`draw_plain_prop`].
//!
//! Equivalence decisions:
//!
//! * The original's callees `func_800BFC34` and `func_800BFC94` (the cache's wrappers of `func_800D674C`) are
//!   [`PropServices::model_asset`] and [`PropServices::sprite_asset`]; the lookups `_gsproplookup_entrypoint_0` and `_1`
//!   are [`PropServices::prop_model_id`] and [`PropServices::prop_sprite_id`], which a world answers with
//!   `actors::framework::props::tables::{prop_model, prop_sprite}`.
//! * The sprite header's two words that the animation reads (the frame count and the word at +0x10) are
//!   [`SpriteAnimation`], read by [`PropServices::sprite_animation`] (the plan's T1; it lives here because
//!   `bt_assets` has no reader for it yet).
//! * The original's integer arithmetic is kept: `%` and `/` are the signed ones of `i32`.
//! * The mirror and offset bits are the prop's bits: the sprite's mirror flag and the offset-rule-3 bit are both bit 1
//!   of the halfword at +2 (the first word's bit 1); [`CubeProp::sprite_offset`] is another bit (bit 9) that this
//!   unit does not read. A marker's prop keeps its mirror flag in bit 5 of the flag halfword instead.
//!
//! # Panics
//!
//! A sprite with a zero frames-per-step, a zero cycle or no frames traps in the original (`break 7`): the port panics
//! with "props: sprite {asset} with a zero step or cycle" (glitch candidate: the headers are ROM data, not checked).
//! A marker's prop whose first word names no marker panics as the draw lists' do.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::{CubeProp, CubePropRef};
use crate::actors::framework::world::{ActorWorld, AssetRef, VertexBufferRef};
use crate::world::scene::prop_draw::SpritePropDraw;
use bt_core::math::vec3::{IntVec3, Vec3, short_to_float};
use bt_render::gfx::display_list::DisplayList;

/// The hundredth of a percent scale: props scale by percent times 0.01.
const PERCENT: f32 = 0.01;

/// The animation of a sprite asset: its frame count and the word at +0x10 of its header (T1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteAnimation {
    /// The number of frames (+0x00).
    pub frame_count: i16,
    /// How many counted frames one sprite frame lasts (bits 31 to 28 of the word at +0x10).
    pub frames_per_step: u8,
    /// 0 still, 1 and 2 back and forth, 3 loop, 4 back and forth with a flip (bits 27 to 25).
    pub mode: u8,
    /// How the frame's offset is chosen (bits 24 and 23): 1 the phase's bit 1, 2 always, 3 the prop's offset bit.
    pub offset_rule: u8,
    /// How the mirror bit is chosen (bits 22 and 21): 1 the phase's bit 0, 2 always, else the prop's mirror bit.
    pub mirror_rule: u8,
}

impl SpriteAnimation {
    /// The animation of a header's frame count and its word at +0x10.
    pub fn from_words(frame_count: i16, word: u32) -> Self {
        SpriteAnimation {
            frame_count,
            frames_per_step: (word >> 28) as u8,
            mode: ((word >> 25) & 7) as u8,
            offset_rule: ((word >> 23) & 3) as u8,
            mirror_rule: ((word >> 21) & 3) as u8,
        }
    }
}

/// A sprite prop's animation frame and its mirror bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteFrame {
    /// The frame (the prop keeps its low five bits).
    pub frame: i32,
    /// Whether the sprite is mirrored.
    pub mirrored: bool,
}

/// What the props' functions ask of the rest of the game, one method per original callee of another unit (R-reach).
pub trait PropServices {
    /// `_gsproplookup_entrypoint_0`: the model asset id of a prop's type.
    fn prop_model_id(&mut self, prop: &CubeProp) -> i32;
    /// `_gsproplookup_entrypoint_1`: the sprite asset id of a prop's type.
    fn prop_sprite_id(&mut self, prop: &CubeProp) -> i32;
    /// `func_800BFC34`: the model of an id, from the cache.
    ///
    /// # Panics
    ///
    /// If the cache gives none (the original passes the null on and crashes).
    fn model_asset(&mut self, id: i32) -> AssetRef;
    /// `func_800BFC94`: the sprite of an id, from the cache; `None` where the cache has none.
    fn sprite_asset(&mut self, id: i32) -> Option<AssetRef>;
    /// `func_800EC3E8`: the model (sprite) asset of a marker, `None` without one.
    fn marker_asset(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800B0CFC`: the extent of a sprite in units (1 without one).
    fn billboard_extent(&mut self, sprite: Option<AssetRef>) -> i32;
    /// `func_800B2840`: the vertex list of a model.
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// `func_800B2354`: the draw radius in the header of a vertex list.
    fn draw_radius(&mut self, vertices: VertexBufferRef) -> f32;
    /// The sprite header's animation (data of the asset, not a call).
    fn sprite_animation(&mut self, sprite: AssetRef) -> SpriteAnimation;
    /// `func_8001211C`: the frames counted so far.
    fn counted_frames(&mut self) -> i32;
    /// `func_800BFAD0`: draws a model prop (`scene::prop_draw::draw_model_prop`).
    fn draw_model_prop(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: u16,
    );
    /// `func_800BFB58`: draws a sprite prop (`scene::prop_draw::draw_sprite_prop`).
    fn draw_sprite_prop(&mut self, list: &mut DisplayList, sprite: &SpritePropDraw);
}

/// What the props' functions need of the world.
pub trait PropsWorld: ActorWorld + PropServices {}

impl<W> PropsWorld for W where W: ActorWorld + PropServices {}

/// The scale of a sprite prop in percent: bits 9 to 2 of the first word.
fn sprite_scale_percent(prop: &CubeProp) -> u8 {
    (prop.head >> 2) as u8
}

/// F3. A prop's position as integers (`gspropprop_entrypoint_0`, which writes it through its second argument).
#[doc(alias = "gspropprop_entrypoint_0")]
#[doc(alias = "_gspropprop_entrypoint_0")]
pub fn prop_position(prop: &CubeProp) -> IntVec3 {
    IntVec3::new(
        i32::from(prop.position.x),
        i32::from(prop.position.y),
        i32::from(prop.position.z),
    )
}

/// F1. The extent of a sprite prop's sprite (`func_8080001C_gspropprop`): the cache's sprite of the prop's type,
/// the billboard extent as a float.
#[doc(alias = "func_8080001C_gspropprop")]
pub fn sprite_prop_extent<W: PropsWorld>(world: &mut W, prop: CubePropRef) -> f32 {
    let value = world.framework().props.prop(prop);
    let id = world.prop_sprite_id(&value);
    let sprite = world.sprite_asset(id);
    world.billboard_extent(sprite) as f32
}

/// F2. The radius of a model prop's model (`func_80800050_gspropprop`): the draw radius of the vertex list of the
/// cache's model of the prop's type. The original declares no return value; the code returns the radius call's float.
#[doc(alias = "func_80800050_gspropprop")]
pub fn model_prop_extent<W: PropsWorld>(world: &mut W, prop: CubePropRef) -> f32 {
    let value = world.framework().props.prop(prop);
    let id = world.prop_model_id(&value);
    let model = world.model_asset(id);
    let vertices = world.model_vertices(model);
    world.draw_radius(vertices)
}

/// F4. A prop's radius (`gspropprop_entrypoint_1`): half the model's draw radius or the sprite's extent, times the
/// prop's percent scale, in the original's order of products.
#[doc(alias = "gspropprop_entrypoint_1")]
#[doc(alias = "_gspropprop_entrypoint_1")]
pub fn prop_radius<W: PropsWorld>(world: &mut W, prop: CubePropRef) -> f32 {
    let value = world.framework().props.prop(prop);
    if value.flags.is_model() {
        let extent = model_prop_extent(world, prop);
        extent * 0.5 * f32::from(value.flags.model_scale_percent()) * PERCENT
    } else {
        let extent = sprite_prop_extent(world, prop);
        extent * 0.5 * f32::from(sprite_scale_percent(&value)) * PERCENT
    }
}

/// The length of one animation cycle in frames: a loop's frame count, else the way there and back (one frame fewer
/// for the back-and-forth modes 1 and 2, whose end frames are not repeated).
fn cycle_length(animation: &SpriteAnimation) -> i32 {
    let frames = i32::from(animation.frame_count);
    let back = i32::from(back_and_forth(animation.mode));
    if animation.mode == 3 {
        frames
    } else {
        (frames - back) * 2
    }
}

/// Whether the mode (1 or 2) walks the frames there and back without repeating the ends.
fn back_and_forth(mode: u8) -> bool {
    mode == 1 || mode == 2
}

/// The frame's offset by the animation's offset rule (1: the phase's bit 1; 2: always; 3: the prop's offset bit).
fn frame_offset(rule: u8, phase: u32, offset_bit: bool) -> bool {
    match rule {
        1 => phase & 2 != 0,
        2 => true,
        3 => offset_bit,
        _ => false,
    }
}

/// The mirror bit by the animation's mirror rule (1: the phase's bit 0; 2: always; else the prop's mirror bit).
fn mirror_by_rule(rule: u8, phase: u32, mirror_bit: bool) -> bool {
    match rule {
        1 => phase & 1 != 0,
        2 => true,
        _ => mirror_bit,
    }
}

/// F5, the pure part. The frame and mirror bit of a sprite prop at a counted-frames value; `None` where the original
/// traps (a zero step, cycle or frame count). `phase` is the prop's five-bit phase, `offset_bit` its offset bit
/// (offset rule 3), `mirror_bit` its mirror flag (mirror rule 0 and 3 and the modes that use the rules). A sprite
/// whose mode is 0 stays still and has no frame to compute: the caller does not ask.
pub fn sprite_frame(
    animation: &SpriteAnimation,
    phase: u32,
    offset_bit: bool,
    mirror_bit: bool,
    counter: i32,
) -> Option<SpriteFrame> {
    let frames = i32::from(animation.frame_count);
    let step = i32::from(animation.frames_per_step);
    let cycle = cycle_length(animation);
    let start = (phase as i32 * cycle) / 32;
    let span = cycle.checked_mul(step).filter(|span| *span != 0)?;
    let counted = counter % span / step + start;
    let mut frame = counted.checked_rem(cycle)?;
    let offset = frame_offset(animation.offset_rule, phase, offset_bit);
    let (flip, mirrored) = match animation.mode {
        4 => (frames <= frame, frames <= frame),
        1 => (false, frames <= frame),
        2 => (
            frames <= frame,
            mirror_by_rule(animation.mirror_rule, phase, mirror_bit),
        ),
        _ => (
            false,
            mirror_by_rule(animation.mirror_rule, phase, mirror_bit),
        ),
    };
    if flip ^ mirrored ^ offset {
        frame = cycle - frame;
    }
    frame += if back_and_forth(animation.mode) {
        i32::from(offset)
    } else {
        -i32::from(offset)
    };
    frame = if frame < 0 {
        frame + frames
    } else {
        frame.checked_rem(frames)?
    };
    Some(SpriteFrame { frame, mirrored })
}

/// F5. Advances a sprite prop's animation frame (`gspropprop_entrypoint_2`): the sprite (a marker's prop takes its
/// marker's, any other the cache's sprite of its type); with an animating sprite, the frame and the mirror bit from the
/// frame counter. The frame is stored first, then the mirror bit: a marker's prop in bit 5 of its flag halfword, any
/// other in bit 1 of its first word.
///
/// # Panics
///
/// "props: sprite {asset} with a zero step or cycle" where the original traps; the marker's prop's marker as in
/// [`CubeProp::marker`].
#[doc(alias = "gspropprop_entrypoint_2")]
#[doc(alias = "_gspropprop_entrypoint_2")]
pub fn advance_sprite_prop<W: PropsWorld>(world: &mut W, prop: CubePropRef) {
    let value = world.framework().props.prop(prop);
    let marker_prop = value.flags.is_marker();
    let sprite = if marker_prop {
        let marker = value
            .marker()
            .expect("props: a marker's prop holds its marker");
        world.marker_asset(marker)
    } else {
        let id = world.prop_sprite_id(&value);
        world.sprite_asset(id)
    };
    let Some(sprite) = sprite else {
        return;
    };
    let animation = world.sprite_animation(sprite);
    if animation.mode == 0 {
        return;
    }
    let counter = world.counted_frames();
    let mirror_bit = if marker_prop {
        value.flags.marker_mirrored()
    } else {
        value.sprite_mirrored()
    };
    let phase = u32::from(value.flags.phase());
    let result = sprite_frame(
        &animation,
        phase,
        value.sprite_mirrored(),
        mirror_bit,
        counter,
    )
    .unwrap_or_else(|| panic!("props: sprite {:#X} with a zero step or cycle", sprite.0));
    world.framework_mut().props.update_prop(prop, |stored| {
        stored.flags.set_frame(result.frame as u16);
        if marker_prop {
            stored.flags.set_marker_mirrored(result.mirrored);
        } else {
            stored.set_sprite_mirrored(result.mirrored);
        }
    });
}

/// F6. Draws a plain prop (`gspropprop_entrypoint_3`) as a model, at its position with the rotation (0, twice the
/// yaw byte, twice the pitch byte) and the percent scale, or as a sprite: its percent scale, the three darkening
/// fields, the flip bit and the frame.
#[doc(alias = "gspropprop_entrypoint_3")]
#[doc(alias = "_gspropprop_entrypoint_3")]
pub fn draw_plain_prop<W: PropsWorld>(world: &mut W, prop: CubePropRef, list: &mut DisplayList) {
    let value = world.framework().props.prop(prop);
    let mut position = Vec3::new(0.0, 0.0, 0.0);
    short_to_float(&mut position, &value.position);
    if value.flags.is_model() {
        let model = world.prop_model_id(&value);
        let rotation = Vec3::new(
            0.0,
            2.0 * f32::from(value.model_yaw()),
            2.0 * f32::from(value.model_pitch()),
        );
        let scale = f32::from(value.flags.model_scale_percent()) * PERCENT;
        world.draw_model_prop(list, &position, &rotation, scale, model as u16);
    } else {
        let sprite = world.prop_sprite_id(&value);
        let darkening = [
            ((value.head >> 16) & 7) as i32,
            ((value.head >> 13) & 7) as i32,
            ((value.head >> 10) & 7) as i32,
        ];
        world.draw_sprite_prop(
            list,
            &SpritePropDraw {
                position,
                scale: f32::from(sprite_scale_percent(&value)) * PERCENT,
                sprite: sprite as u16,
                darkening,
                flip: value.sprite_mirrored(),
                frame: u32::from(value.flags.frame()),
            },
        );
    }
}

#[cfg(test)]
mod tests;
