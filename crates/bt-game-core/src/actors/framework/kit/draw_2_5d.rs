//! `su/baddie/draw25d.c` (the sprite draw of an actor, "2.5D"): wave 4a,
//! group 1 (`presentation.md`, part `draw` of the rest). Ports
//! `subaddiedraw25d_entrypoint_0` ([`mark_drawn`]), `_1` ([`draw_rotated`]),
//! `_2` ([`draw_billboard`]) and `_3` ([`set_sprite_distance`]; a K&R
//! definition with an implicit `int` result that nothing reads).
//!
//! An actor whose model asset is a sprite is drawn by the sprite renderer,
//! as a plain billboard or rotated by its pitch and yaw. Before the draw the
//! actor sets the renderer up: the blend (the actor's alpha while it fades,
//! else a combine mode by the sprite's format flags), the colour (the actor's
//! tint, when it is drawn in colour), the distance beyond which the sprite is
//! not drawn, and a hook that marks the actor drawn in this frame
//! ([`mark_drawn`]). The sprite's frame and its mirroring are bits of the
//! marker's prop (its flags, [`CubePropFlags`](crate::actors::framework::props::CubePropFlags)).
//!
//! - **\[E\]** The sprite is the actor's model asset
//!   ([`model_asset_of`], the original's `func_80103AE4`: the asset cache's
//!   lookup by the marker's model id). It is `None` for a marker without a
//!   model and goes on to the renderer as it is.
//! - **\[E\]** The hook the renderer calls is a function of the original
//!   (`_subaddiedraw25d_entrypoint_0`); the port hands it
//!   [`mark_drawn`] as an [`ActorHook`](crate::actors::framework::kind::ActorHook) and
//!   the actor.
//! - **\[E\]** The block of `_1` and `_2` that sets the renderer up (blend,
//!   colour, distance, hook) is the helper [`set_up_sprite`]; it makes the
//!   same up-calls in the same order as the original's two copies, which
//!   differ only in how they read the alpha (the original's `_1` reads the
//!   byte at +0x9B, `_2` the field: the same byte).
//! - **\[E\]** The bound of the plan's `SpriteDrawWorld` (T11) is
//!   [`SpriteDrawWorld`]: the actors, the asset cache and the format flags
//!   ([`ModelWorld`]), the sprite renderer ([`SpriteWorld`]), the map's far
//!   distance ([`SceneWorld`]); the sprite's prop is read from the framework's
//!   array of cube props (since step bridge-B3 of wave 4a; the bound had the
//!   bridge's `cube_prop` before).
//!
//! Where the original reads through a NULL pointer (a marker without a prop:
//! the draw reads the prop's flags at +0xA) the port panics.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::actor_info;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::model::model_asset_of;
use crate::actors::framework::world::{ActorWorld, AssetRef, ModelWorld, SceneWorld, SpriteWorld};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The bits of a sprite's format flags that make the draw blend with the
/// combine mode 1: the sprite has an alpha channel or an intensity format
/// (bits 8, 9 and 11).
const BLENDED_FORMATS: u32 = 0xB00;

/// The combine mode of a blended sprite (and of a fading actor).
const COMBINE_BLENDED: u32 = 1;

/// The combine mode of an opaque sprite.
const COMBINE_OPAQUE: u32 = 3;

/// What the sprite draw reaches: the actors, the asset cache, the sprite
/// renderer, the map's far distance and the bridge's props (T11 of the
/// plan).
pub trait SpriteDrawWorld: ActorWorld + ModelWorld + SpriteWorld + SceneWorld {}

impl<W> SpriteDrawWorld for W where W: ActorWorld + ModelWorld + SpriteWorld + SceneWorld {}

/// The sprite hook: marks the actor as drawn in this frame (the
/// drawn-this-frame flag of its activity word). The sprite renderer calls
/// it when it draws.
#[doc(alias = "subaddiedraw25d_entrypoint_0")]
pub fn mark_drawn<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_drawn_this_frame(true);
}

/// Draws the actor's sprite rotated by its pitch and yaw (roll 0), at its
/// position and scale. The renderer is set up first ([`set_up_sprite`]).
///
/// # Panics
///
/// If the actor has no marker or the marker no prop (the original reads
/// through the NULL pointer), and as [`set_sprite_distance`].
#[doc(alias = "subaddiedraw25d_entrypoint_1")]
pub fn draw_rotated<W: SpriteDrawWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let marker = marker_of(world, actor);
    let sprite = model_asset_of(world, marker);
    let this = world.actors().get(actor);
    let scale = Vec3 {
        x: this.scale,
        y: this.scale,
        z: this.scale,
    };
    let rotation = Vec3 {
        x: this.rotation.x,
        y: this.rotation.y,
        z: 0.0,
    };
    set_up_sprite(world, actor, sprite);
    let (frame, flip) = frame_and_flip(world, marker);
    let position = world.actors().get(actor).position;
    world.draw_rotated_sprite(list, sprite, frame, flip, &position, &rotation, &scale);
}

/// Draws the actor's sprite as a plain billboard at its position and scale.
/// The renderer is set up first ([`set_up_sprite`]).
///
/// # Panics
///
/// As [`draw_rotated`].
#[doc(alias = "subaddiedraw25d_entrypoint_2")]
pub fn draw_billboard<W: SpriteDrawWorld>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let marker = marker_of(world, actor);
    let sprite = model_asset_of(world, marker);
    let scale = world.actors().get(actor).scale;
    let scale = Vec3 {
        x: scale,
        y: scale,
        z: scale,
    };
    set_up_sprite(world, actor, sprite);
    let (frame, flip) = frame_and_flip(world, marker);
    let position = world.actors().get(actor).position;
    world.draw_billboard(list, sprite, frame, flip, &position, &scale);
}

/// Sets the sprite renderer up for the actor: the blend (the actor's alpha
/// and combine mode 1 while it fades; else mode 1 for a sprite whose format
/// flags have any of bits 8, 9 and 11, and mode 3 for the others), the
/// actor's tint when it is drawn in colour, the distance
/// ([`set_sprite_distance`]) and the hook [`mark_drawn`].
///
/// # Panics
///
/// As [`set_sprite_distance`].
pub fn set_up_sprite<W: SpriteDrawWorld>(
    world: &mut W,
    actor: ActorIndex,
    sprite: Option<AssetRef>,
) {
    let this = world.actors().get(actor);
    if this.presentation.fading() {
        let alpha = this.alpha;
        world.set_sprite_alpha(alpha);
        world.set_sprite_combine_mode(COMBINE_BLENDED);
    } else if world.sprite_format_flags(sprite) & BLENDED_FORMATS != 0 {
        world.set_sprite_combine_mode(COMBINE_BLENDED);
    } else {
        world.set_sprite_combine_mode(COMBINE_OPAQUE);
    }
    let this = world.actors().get(actor);
    if this.presentation.drawn_in_colour() {
        let tint = this.tint;
        world.set_sprite_colour(tint.r, tint.g, tint.b);
    }
    set_sprite_distance(world, actor);
    world.set_sprite_hook(mark_drawn::<W>, actor);
}

/// Sets the distance the sprite renderer draws to: turns its distance fade
/// on or off by the actor's territory bit 20, then sets the draw distance of
/// the kind's descriptor, or, for a kind without one, the map's far distance
/// when the actor's marker lies inside the cube grid (a marker outside the
/// grid sets none).
///
/// # Panics
///
/// If the actor has no kind, and, for a kind without a draw distance, if it
/// has no marker.
#[doc(alias = "subaddiedraw25d_entrypoint_3")]
pub fn set_sprite_distance<W: SpriteDrawWorld>(world: &mut W, actor: ActorIndex) {
    let fades = world.actors().get(actor).territory.fades_with_distance();
    world.set_sprite_distance_fade(fades);
    let draw_distance = actor_info(world, actor).draw_distance;
    if draw_distance != 0 {
        world.set_sprite_draw_distance(i32::from(draw_distance));
        return;
    }
    let marker = marker_of(world, actor);
    if !world.markers().get(marker).stamp.outside_cubes() {
        let far = world.far_distance();
        world.set_sprite_draw_distance(far);
    }
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has none (the original reads through the NULL pointer).
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker")
}

/// The sprite's frame (bits 15 to 11 of its prop's flags) and its mirror
/// flag (bit 5), as the marker's prop holds them.
///
/// # Panics
///
/// If the marker has no prop.
fn frame_and_flip<W: SpriteDrawWorld>(world: &W, marker: MarkerId) -> (u32, bool) {
    let prop = world
        .markers()
        .get(marker)
        .prop
        .expect("a sprite's marker has its prop");
    let flags = world.framework().props.prop(prop).flags;
    (u32::from(flags.frame()), flags.marker_mirrored())
}
