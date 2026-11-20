//! `su/baddie/palette.c` (an actor's palette): wave 4a, group 1
//! (`presentation.md`, C34 to C37), the part `fade` of the rest `presentation`.
//!
//! An actor with a palette keeps 512 colours (the 0x800 bytes of a palette
//! asset) in a block of its own, fades them from one palette asset to another
//! and uploads them to its vertices. The block is [`ActorPalette`], owned by
//! the kind that uses it (the original's heap block of 0x810 bytes: ten
//! bytes of state, the timer and the duration, then the colours).
//!
//! | Original | Rust |
//! |---|---|
//! | `subaddiepalette_entrypoint_0` | [`load_palette`] |
//! | `subaddiepalette_entrypoint_1` | [`update_palette`] |
//! | `subaddiepalette_entrypoint_2` | [`start_palette_fade`] |
//! | `subaddiepalette_entrypoint_3` | [`upload_palette`] |
//! | `subaddiepalette_entrypoint_4` | [`ActorPalette::request_upload`] |
//!
//! - **\[E\]** The block's state word is a [`bool`] (`fading`): the original
//!   stores 0 and 1 and tests only for those (O1).
//! - **\[E\]** The block's three words that the C names `pad_6` are the
//!   number of uploads left ([`ActorPalette::uploads_left`]), the timer and
//!   the duration of the fade.
//! - **\[E\]** The colours are read from the palette asset by
//!   [`ModelWorld::palette_colours`] (the asset's 0x800 bytes as 512 words),
//!   which is data of the asset, not a call of the original.
//! - **\[E\]** `subaddiepalette_entrypoint_2` writes the palette's asset id
//!   into the marker's animation id (+0x16): the model of such an actor
//!   keeps the id of the palette it shows in its animation field, where the
//!   model's own animation asset would be.
//! - **\[G\]** The blend of `subaddiepalette_entrypoint_1` is a local array
//!   of four integers of which the callee that blends the colours writes
//!   three; the fourth, the alpha channel the original packs into every
//!   blended colour, is stack residue. The port packs 0 (glitch candidate,
//!   see the DEVIATIONS row; the oracle's stack holds 0 there).
//! - **\[G\]** The palette asset that [`load_palette`] and [`update_palette`]
//!   copy from may be missing from the cache (`func_800D674C` answers NULL):
//!   the original then copies from or reads through address 0. The port
//!   panics (glitch candidate).

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::model::set_model_keeping_animation;
use crate::actors::framework::resources::ResourceWorld;
use crate::actors::framework::vertices::vertices_of;
use crate::actors::framework::world::{
    ActorWorld, AssetRef, EngineWorld, Framework, ModelRenderWorld, ModelWorld, RecolourSource,
};
use bt_core::math::color::{IntRgb, IntRgba, lerp_int_rgb};
use bt_core::math::scalar::remap_cosine_eased;
use bt_render::model::palette::{pack_entry, unpack_entry};

/// The number of colours of an actor's palette.
pub const PALETTE_COLOURS: usize = 512;

/// An actor's palette: the asset it shows (`to`), the asset it fades from
/// (`from`), the fade's timer and duration, the colours as they are now and
/// how many more frames they are to be uploaded.
#[derive(Clone, Debug, PartialEq)]
pub struct ActorPalette {
    /// The id of the palette asset the colours are (or are fading to; +0x00).
    pub to: u16,
    /// The id of the palette asset the fade starts from (+0x02).
    pub from: u16,
    /// Whether a fade runs (+0x04; O1: the original stores 0 and 1 and only
    /// compares).
    pub fading: bool,
    /// The frames the colours are still to be uploaded for (+0x06).
    pub uploads_left: i16,
    /// The fade's timer in seconds, counting down (+0x08).
    pub timer: f32,
    /// The fade's duration in seconds (+0x0C).
    pub duration: f32,
    /// The colours (+0x10), 512 words.
    pub colours: Box<[u32; PALETTE_COLOURS]>,
}

impl Default for ActorPalette {
    /// The zeroed block.
    fn default() -> ActorPalette {
        ActorPalette {
            to: 0,
            from: 0,
            fading: false,
            uploads_left: 0,
            timer: 0.0,
            duration: 0.0,
            colours: Box::new([0; PALETTE_COLOURS]),
        }
    }
}

impl ActorPalette {
    /// Asks for the colours to be uploaded: one frame, and a second for an
    /// actor whose vertex instance has two buffers and no variant (the
    /// territory's alternation bit, with no instance or no light mode), so
    /// that both buffers get them.
    #[doc(alias = "subaddiepalette_entrypoint_4")]
    pub fn request_upload(&mut self, actor: &Actor) {
        self.uploads_left = 1;
        let has_variant =
            actor.vertex_instance.is_some() && actor.presentation.has_instance_variant();
        if !has_variant && actor.territory.alternates() {
            self.uploads_left += 1;
        }
    }
}

/// Loads the palette asset `id` into the actor's palette, shows it (no fade),
/// asks for an upload and gives the actor's marker the palette's id as its
/// animation (the model keeps its own id and its controller).
///
/// # Panics
///
/// If the asset cache cannot give the palette asset (the original copies from
/// address 0), if the actor has no marker, and as [`set_model_keeping_animation`].
#[doc(alias = "subaddiepalette_entrypoint_0")]
pub fn load_palette<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    palette: &mut ActorPalette,
    id: u16,
) {
    let asset = world
        .cached_asset(id)
        .expect("load_palette: the palette asset is not in the cache");
    *palette.colours = world.palette_colours(asset);
    world.free_asset(id);
    palette.to = id;
    palette.fading = false;
    palette.request_upload(world.actors().get(actor));
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("load_palette: the actor has a marker");
    let model = world.markers().get(marker).model;
    set_model_keeping_animation(world, actor, model, id);
}

/// Runs the palette's fade for one frame: the timer counts down, every colour
/// is the blend of the two palettes at the eased fraction of the time left
/// (1 at the start of the fade, 0 at its end, so the colours go from the
/// `from` palette to the `to` one), and the colours are asked for again. The
/// fade ends with the timer. Without a fade nothing happens.
///
/// \[G\] The alpha channel of the blend is stack residue in the original; the
/// port blends the three colour channels and packs 0 as alpha.
///
/// # Panics
///
/// If the asset cache cannot give one of the two palettes (the original reads
/// through address 0), and as [`lerp_int_rgb`].
#[doc(alias = "subaddiepalette_entrypoint_1")]
pub fn update_palette<W: ActorWorld + ModelWorld + EngineWorld>(
    world: &mut W,
    actor: ActorIndex,
    palette: &mut ActorPalette,
) {
    if !palette.fading {
        return;
    }
    let done = world.frame_time().step_timer(&mut palette.timer);
    let factor = remap_cosine_eased(palette.timer, 0.0, palette.duration, 1.0, 0.0);
    let from = world
        .cached_asset(palette.from)
        .expect("update_palette: the palette asset to fade from is not in the cache");
    let to = world
        .cached_asset(palette.to)
        .expect("update_palette: the palette asset to fade to is not in the cache");
    let from = world.palette_colours(from);
    let to = world.palette_colours(to);
    for index in 0..PALETTE_COLOURS {
        let from = unpack_entry(&from, index);
        let to = unpack_entry(&to, index);
        let mut blend = IntRgb::default();
        lerp_int_rgb(
            &mut blend,
            &IntRgb::new(from.r, from.g, from.b),
            &IntRgb::new(to.r, to.g, to.b),
            factor,
        );
        pack_entry(
            &mut palette.colours[..],
            index,
            &IntRgba::new(blend.r, blend.g, blend.b, 0),
        );
    }
    palette.request_upload(world.actors().get(actor));
    if done {
        palette.fading = false;
    }
}

/// Starts a fade of the actor's palette to the palette asset `id` over
/// `duration` seconds and gives the actor's marker the id as its animation.
/// Returns false, and changes nothing, when the palette shows that asset
/// already.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "subaddiepalette_entrypoint_2")]
pub fn start_palette_fade(
    framework: &mut Framework,
    actor: ActorIndex,
    palette: &mut ActorPalette,
    id: u16,
    duration: f32,
) -> bool {
    if palette.to == id {
        return false;
    }
    palette.fading = true;
    palette.duration = duration;
    palette.timer = duration;
    palette.from = palette.to;
    palette.to = id;
    let marker = framework
        .actors
        .get(actor)
        .marker
        .expect("start_palette_fade: the actor has a marker");
    framework
        .markers
        .get_mut(marker)
        .set_animation(i32::from(id));
    true
}

/// Uploads the actor's palette to its vertices when an upload is due, and
/// counts the uploads down: an actor with a vertex instance with a variant
/// gets the colours into the variant and the instance's packed vertices set;
/// any other actor has the vertex list it is drawn from recoloured from the
/// colours (`model` is the model asset it is drawn with).
///
/// An `uploads_left` below 0 counts as due and goes on counting down
/// (wrapping).
#[doc(alias = "subaddiepalette_entrypoint_3")]
pub fn upload_palette<W: ActorWorld + ModelWorld + ModelRenderWorld>(
    world: &mut W,
    actor: ActorIndex,
    palette: &mut ActorPalette,
    model: AssetRef,
) {
    if palette.uploads_left != 0 {
        let this = world.actors().get(actor);
        match this.vertex_instance {
            Some(instance) if this.presentation.has_instance_variant() => {
                world.regenerate_variant(instance, &palette.colours);
                world.set_packed_vertices_of(instance);
            }
            _ => {
                let vertices = vertices_of(world, actor);
                let source = world.model_vertices(model);
                world.recolour_vertices(
                    vertices,
                    source,
                    RecolourSource::Colours(&palette.colours),
                );
            }
        }
        palette.uploads_left = palette.uploads_left.wrapping_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor_with(instance: bool, light_mode: u32, alternates: bool) -> Actor {
        let mut actor = Actor::default();
        if instance {
            actor.vertex_instance = Some(bt_render::model::vertex_instances::InstanceId(1));
        }
        actor.presentation.set_light_mode(light_mode);
        actor.territory.0 = u32::from(alternates) << 24;
        actor
    }

    #[test]
    fn an_upload_is_asked_for_one_frame_or_two() {
        let mut palette = ActorPalette::default();
        palette.request_upload(&actor_with(false, 0, false));
        assert_eq!(palette.uploads_left, 1);
        palette.request_upload(&actor_with(false, 0, true));
        assert_eq!(palette.uploads_left, 2);
        // An instance with a variant takes one upload, whatever the bit says.
        palette.request_upload(&actor_with(true, 1, true));
        assert_eq!(palette.uploads_left, 1);
        // An instance without a variant, or a light mode without an instance,
        // takes two with the bit.
        palette.request_upload(&actor_with(true, 0, true));
        assert_eq!(palette.uploads_left, 2);
        palette.request_upload(&actor_with(false, 3, true));
        assert_eq!(palette.uploads_left, 2);
        palette.request_upload(&actor_with(true, 0, false));
        assert_eq!(palette.uploads_left, 1);
    }
}
