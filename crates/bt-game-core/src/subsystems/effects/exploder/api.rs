//! `subsystems::effects::exploder::api` (`overlays/ch/exploder.c`; plan `4d/l5/exploders.md`, F15 to
//! F23): the starts of an explosion (queued as deferred calls) and the entry points wave 5 tunes it
//! through.
//!
//! | Original | Item |
//! |---|---|
//! | `chexploder_entrypoint_3` | [`explode`] |
//! | `chexploder_entrypoint_4` | [`explode_at`] |
//! | `chexploder_entrypoint_5` | [`explode_model`] |
//! | `chexploder_entrypoint_1` | [`explode_later`] |
//! | `chexploder_entrypoint_2` | [`explode_model_later`] |
//! | `chexploder_entrypoint_6`, `_7`, `_8` | [`set_exploder_speed`], [`set_exploder_gravity`], [`set_exploder_spin`] |
//! | `chexploder_entrypoint_9` | [`set_exploder_section`] |
//! | `chexploder_entrypoint_10`, `_11` | [`keep_exploder_bones`], [`drop_exploder_bones`] |
//! | `chexploder_entrypoint_12` to `_16` | [`set_exploder_radius`], [`set_exploder_impact_sound`], [`set_exploder_max_bounces`], [`set_exploder_dust`], [`set_exploder_model`] |
//!
//! - **\[D\]** `chexploder_entrypoint_4` converts a vector of **halfwords** (`func_800EE88C`); the plan
//!   says an integer vector.
//! - **\[D\]** The words of a deferred call are the original's: the marker (its slot plus one), floats as
//!   their bit patterns and two halfwords packed in a word (the high one first).
//! - **\[G\]** A spawn that fails (the original goes on with the null actor) panics "exploder: the spawn
//!   failed"; a section index outside the 59 bytes of the list "exploder section outside the list".

use super::ExploderBounds;
use super::kind::{DustKind, EXPLODER, ExploderLocal, ExploderOptions};
use super::pieces::{
    apply_options, mark_model_options, pieces_from_pose, pieces_from_skeleton, set_defaults,
    throw_pieces,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::{
    DeferredHook, float_word, marker_word, word_float, word_marker,
};
use crate::actors::framework::messages::Message;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{ShortVec3, Vec3, short_to_float};

/// The head stores the options in a halfword.
const HEAD_OPTION_MASK: i32 = 0xFFFF;

/// The marker word of an actor's marker.
///
/// # Panics
///
/// If the actor has no marker.
fn marker_word_of<W: ExploderBounds>(world: &W, actor: ActorIndex) -> u32 {
    marker_word(
        world
            .actors()
            .get(actor)
            .marker
            .expect("exploder: the source has a marker"),
    )
}

/// F15. Starts an explosion of a source: at the position given or at the centre of the source's model;
/// option 4 makes the source uncollidable; the explosion itself is a deferred call
/// ([`explode_later`]) with the source's marker, the position's words and the options.
#[doc(alias = "chexploder_entrypoint_3")]
pub fn explode<W: ExploderBounds>(
    world: &mut W,
    source: ActorIndex,
    position: Option<&Vec3>,
    options: ExploderOptions,
) {
    let centre = match position {
        Some(position) => *position,
        None => world.model_centre(source),
    };
    if options.has(ExploderOptions::DETACH_SOURCE) {
        world.make_uncollidable(source);
    }
    let words = [
        marker_word_of(world, source),
        float_word(centre.x),
        float_word(centre.y),
        float_word(centre.z),
        options.0 as u32,
    ];
    let hook: DeferredHook<W> = explode_later::<W>;
    world.deferred_mut().push(hook, &words);
}

/// F16. [`explode`] at a position of halfwords.
#[doc(alias = "chexploder_entrypoint_4")]
pub fn explode_at<W: ExploderBounds>(
    world: &mut W,
    source: ActorIndex,
    position: &ShortVec3,
    options: ExploderOptions,
) {
    let mut centre = Vec3::ZERO;
    short_to_float(&mut centre, position);
    explode(world, source, Some(&centre), options);
}

/// F17. Starts an explosion of a model by id at a position, with a yaw and a scale, optionally of a
/// source: the position's three components are truncated to halfwords and packed with the id, and
/// option 4 makes the source uncollidable; the explosion is a deferred call ([`explode_model_later`]).
///
/// # Panics
///
/// If a component of the position does not fit an `i32` (the console stops at the conversion).
#[doc(alias = "chexploder_entrypoint_5")]
pub fn explode_model<W: ExploderBounds>(
    world: &mut W,
    source: Option<ActorIndex>,
    model: i32,
    position: &Vec3,
    yaw: f32,
    scale: f32,
    options: ExploderOptions,
) {
    let marker = source.map_or(0, |source| marker_word_of(world, source));
    let pack = |high: i32, low: i32| (u32::from(high as u16) << 16) | u32::from(low as u16);
    let (x, y, z) = (
        truncate_to_i32(position.x),
        truncate_to_i32(position.y),
        truncate_to_i32(position.z),
    );
    if options.has(ExploderOptions::DETACH_SOURCE)
        && let Some(source) = source
    {
        world.make_uncollidable(source);
    }
    let words = [
        marker,
        pack(model, x),
        pack(y, z),
        float_word(yaw),
        float_word(scale),
        options.0 as u32,
    ];
    let hook: DeferredHook<W> = explode_model_later::<W>;
    world.deferred_mut().push(hook, &words);
}

/// F22. The deferred call of [`explode`]: spawns the exploder at the source, takes its model, makes
/// the pieces (from the source's pose when it has an animation, else from the skeleton), throws them
/// and applies the options. The words are the source's marker, the centre's three floats and the
/// options.
#[doc(alias = "chexploder_entrypoint_1")]
pub fn explode_later<W: ExploderBounds>(world: &mut W, words: &[u32]) {
    let [marker, x, y, z, options] = *words else {
        panic!("an exploder start has five words, not {}", words.len());
    };
    let options = ExploderOptions(options as i32);
    let source_marker = word_marker(marker).expect("exploder: the start names no source");
    let source = world.actor_of_marker(source_marker);
    let spawned = world.spawn_at_source(EXPLODER.0, source);
    let actor = spawned.expect("exploder: the spawn failed");
    let centre = Vec3::new(word_float(x), word_float(y), word_float(z));
    let source_state = {
        let this = world.actors().get(source);
        (this.rotation, this.scale)
    };
    {
        let this = world.actors_mut().get_mut(actor);
        ExploderLocal { centre }.write(this);
        this.rotation = source_state.0;
        this.scale = source_state.1;
    }
    let own_marker = world
        .actors()
        .get(actor)
        .marker
        .expect("exploder: the new actor has a marker");
    if world.markers().get(own_marker).bone_matrices.is_none() {
        let instance = world.new_model_instance();
        world.markers_mut().get_mut(own_marker).bone_matrices = Some(instance);
    }
    let (model, animation) = {
        let marker = world.markers().get(source_marker);
        (marker.model, marker.animation)
    };
    let head = world.exploder_head(actor);
    head.models = [model, animation];
    head.options = ExploderOptions(options.0 & HEAD_OPTION_MASK);
    world
        .actors_mut()
        .get_mut(source)
        .lifecycle
        .set_visible(false);
    world.copy_lighting_options(actor, source);
    let source_model = world.actor_model(source);
    mark_model_options(world, actor, source_model);
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_lit_alternative(false);
    world.set_models(actor, model, animation);
    set_defaults(world, actor);
    if world.animation_of(source).is_some() {
        pieces_from_pose(world, actor, source, &centre, options);
    } else {
        pieces_from_skeleton(world, actor, &centre, options);
    }
    world.set_reply_marker(actor);
    world.send_message(source, Message::EXPLODED, i32::from(model));
    throw_pieces(world, actor);
    apply_options(world, actor, Some(source), options);
}

/// F23. The deferred call of [`explode_model`]: spawns the exploder at the position with the yaw,
/// takes the model by id (the source, when there is one, may answer with another centre), makes the
/// pieces (from the source's pose only with option 0x80 and an animation), throws them and applies the
/// options. The words are the source's marker, the id and the x halfword, the y and z halfwords, the
/// yaw and the scale as floats, and the options.
///
/// # Panics
///
/// If the spawn fails, or the yaw does not fit an `i32`.
#[doc(alias = "chexploder_entrypoint_2")]
pub fn explode_model_later<W: ExploderBounds>(world: &mut W, words: &[u32]) {
    let [marker, id_x, y_z, yaw, scale, flags] = *words else {
        panic!("an exploder model start has six words, not {}", words.len());
    };
    let (id, x, y, z) = (
        i32::from((id_x >> 16) as i16),
        i32::from(id_x as i16),
        i32::from((y_z >> 16) as i16),
        i32::from(y_z as i16),
    );
    let (yaw, scale, options) = (
        word_float(yaw),
        word_float(scale),
        ExploderOptions(flags as i32),
    );
    let position = Vec3::new(x as f32, y as f32, z as f32);
    let spawned = world.spawn_at_point(EXPLODER.0, &position, truncate_to_i32(yaw));
    let actor = spawned.expect("exploder: the spawn failed");
    let source = word_marker(marker).map(|marker| world.actor_of_marker(marker));
    let actor_position = {
        let this = world.actors_mut().get_mut(actor);
        this.scale = scale;
        this.position
    };
    ExploderLocal {
        centre: actor_position,
    }
    .write(world.actors_mut().get_mut(actor));
    if let Some(source) = source {
        world.set_reply_marker(actor);
        if world.send_message(source, Message::ASK_MODEL, id) > 0 {
            let centre = world.reply_vector();
            ExploderLocal { centre }.write(world.actors_mut().get_mut(actor));
        }
    }
    let head = world.exploder_head(actor);
    head.models = [id as u16, 0];
    head.options = ExploderOptions(options.0 & HEAD_OPTION_MASK);
    if let Some(source) = source {
        world.copy_lighting_options(actor, source);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_lit_alternative(false);
    }
    world.set_models(actor, id as u16, 0);
    let own_model = world.actor_model(actor);
    mark_model_options(world, actor, own_model);
    set_defaults(world, actor);
    let centre = ExploderLocal::read(world.actors().get(actor)).centre;
    match source {
        Some(source)
            if options.has(ExploderOptions::FROM_POSE) && world.animation_of(source).is_some() =>
        {
            pieces_from_pose(world, actor, source, &centre, options);
        }
        _ => pieces_from_skeleton(world, actor, &centre, options),
    }
    if let Some(source) = source {
        world.set_reply_marker(actor);
        world.send_message(source, Message::EXPLODED, id as u16 as i32);
    }
    throw_pieces(world, actor);
    apply_options(world, actor, source, options);
}

/// F18. Sets the range of the speed the pieces are thrown with.
#[doc(alias = "chexploder_entrypoint_6")]
pub fn set_exploder_speed<W: ExploderBounds>(world: &mut W, actor: ActorIndex, min: f32, max: f32) {
    world.exploder_head(actor).speed_range =
        [truncate_to_i32(min) as i16, truncate_to_i32(max) as i16];
}

/// F18. Sets the range of the gravity.
#[doc(alias = "chexploder_entrypoint_7")]
pub fn set_exploder_gravity<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    min: f32,
    max: f32,
) {
    world.exploder_head(actor).gravity_range =
        [truncate_to_i32(min) as i16, truncate_to_i32(max) as i16];
}

/// F18. Sets the range of the spin.
#[doc(alias = "chexploder_entrypoint_8")]
pub fn set_exploder_spin<W: ExploderBounds>(world: &mut W, actor: ActorIndex, min: f32, max: f32) {
    world.exploder_head(actor).spin_range =
        [truncate_to_i32(min) as i16, truncate_to_i32(max) as i16];
}

/// F19. Sets the shown byte of a section (the low byte of `shown`) and raises the section count to
/// the index. Index 0 is the count itself.
///
/// # Panics
///
/// For an index outside 0 to 59 (the original writes into the head's other fields): "exploder
/// section outside the list".
#[doc(alias = "chexploder_entrypoint_9")]
pub fn set_exploder_section<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    index: i32,
    shown: i32,
) {
    let sections = &mut world.exploder_head(actor).sections;
    match index {
        0 => sections.count = shown as u8,
        1..=59 => sections.shown[index as usize - 1] = shown as u8,
        _ => panic!("exploder section outside the list"),
    }
    if i32::from(sections.count) < index {
        sections.count = index as u8;
    }
}

/// F20. Keeps the pieces of the listed bones moving and stops the others.
#[doc(alias = "chexploder_entrypoint_10")]
pub fn keep_exploder_bones<W: ExploderBounds>(world: &mut W, actor: ActorIndex, bones: &[i16]) {
    for piece in &mut world.exploder_pieces(actor).0 {
        piece.active = bones.contains(&i16::from(piece.bone));
    }
}

/// F20. Stops the pieces of the listed bones.
#[doc(alias = "chexploder_entrypoint_11")]
pub fn drop_exploder_bones<W: ExploderBounds>(world: &mut W, actor: ActorIndex, bones: &[i16]) {
    for piece in &mut world.exploder_pieces(actor).0 {
        if bones.contains(&i16::from(piece.bone)) {
            piece.active = false;
        }
    }
}

/// F21. Sets the radius of the pieces' collision sphere: the radius times the actor's scale.
#[doc(alias = "chexploder_entrypoint_12")]
pub fn set_exploder_radius<W: ExploderBounds>(world: &mut W, actor: ActorIndex, radius: i32) {
    let scale = world.actors().get(actor).scale;
    let grown = truncate_to_i32(radius as f32 * scale);
    world.exploder_head(actor).radius = grown as i16;
}

/// F21. Sets the impact sound (its low byte; 1-based, 0 for none).
#[doc(alias = "chexploder_entrypoint_13")]
pub fn set_exploder_impact_sound<W: ExploderBounds>(world: &mut W, actor: ActorIndex, sound: i32) {
    world.exploder_head(actor).impact_sound = sound as u8;
}

/// F21. Sets how often a piece may bounce.
#[doc(alias = "chexploder_entrypoint_14")]
pub fn set_exploder_max_bounces<W: ExploderBounds>(world: &mut W, actor: ActorIndex, bounces: i32) {
    world.exploder_head(actor).max_bounces = bounces as i16;
}

/// F21. Sets the dust of an impact and its scale.
#[doc(alias = "chexploder_entrypoint_15")]
pub fn set_exploder_dust<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    kind: DustKind,
    scale: f32,
) {
    let head = world.exploder_head(actor);
    head.dust_kind = kind;
    head.dust_scale = scale;
}

/// F21. Sets the model the exploder shows and shows it again.
#[doc(alias = "chexploder_entrypoint_16")]
pub fn set_exploder_model<W: ExploderBounds>(world: &mut W, actor: ActorIndex, model: i32) {
    let head = world.exploder_head(actor);
    head.models[0] = model as u16;
    let models = head.models;
    world.set_models(actor, models[0], models[1]);
}
