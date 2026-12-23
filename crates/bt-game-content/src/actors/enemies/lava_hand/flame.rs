//! The flames of the [lava hand](super) (`overlays/ch/lava/hand.c`, the second half): two follow
//! each hand, pulse with its swipe, blaze up when it burns and fade as it sinks. The hand draws
//! them at its own bones.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavahand_entrypoint_1` | [`info`] |
//! | `func_80800E0C_chlavahand` | [`update`] |
//! | `func_80800FB4_chlavahand` | [`draw_on_hand`] |
//! | `func_808011BC_chlavahand` | [`draw_at_bone`] |
//!
//! A flame's partner is its hand's marker. As the original does, the target pitch holds the running
//! number that marker had: a marker used again has another one, and the flame goes out.
//!
//! - **\[D\] The shadow's mode is not handed to [`draw_at_bone`]**, whose original reads it nowhere.
//! - **\[D\] A bone the model lacks is skipped** (the original draws at a point it has not set);
//!   the hand's models have all eight.
//! - **\[A\] A flame without a partner panics** (the original reads through NULL). It is never
//!   reached: the hand sets the partner when it makes the flame.

use super::state::{BURN_LEFT, BURN_RIGHT, SINK_LEFT, SINK_RIGHT, SWIPE_LEFT, SWIPE_RIGHT};
use super::{LavaHandWorld, OVERLAY, state_of};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_degrees;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::deferred::{float_of_word, word_of};
use bt_game_core::actors::framework::draw::{DrawHook, draw_nothing};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef};
use bt_render::gfx::display_list::DisplayList;

/// The descriptor of the flame (`D_80801418_chlavahand`).
pub const FLAME_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1418);
/// The flame's actor id.
pub const FLAME: ActorId = ActorId(0x400);

/// The models of the two flames, and the bones of the hand each burns at.
pub const OUTER_FLAME_MODEL: u16 = 0x927;
pub const INNER_FLAME_MODEL: u16 = 0x926;
const OUTER_BONES: [i32; 6] = [0x2A, 0x2C, 0x2D, 0x2F, 0x30, 0x32];
const INNER_BONES: [i32; 2] = [0x33, 0x35];
/// The scale up to which a hand is too small to burn.
const SMALLEST_HAND: f32 = 0.2;
/// Where in the hand's burning its flames have grown, and to how many times its scale.
const GROWN_MARK: f32 = 0.99;
const GROWN: f32 = 2.0;
/// The render mode of the flames.
const RENDER_MODE: u32 = 2;

/// The flame's entry for the registry.
pub fn entry<W: LavaHandWorld>() -> KindEntry<W> {
    KindEntry {
        data: FLAME_DATA,
        info: info::<W>,
    }
}

/// The flame's descriptor: the hooks of this module. The hand draws it.
#[doc(alias = "chlavahand_entrypoint_1")]
pub fn info<W: LavaHandWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw_nothing::<W> as DrawHook<W>),
        ..ActorInfo::default()
    }
}

/// Makes a flame of a hand; `None` when the spawn fails.
///
/// # Panics
///
/// If the hand has no marker, and as `spawn_at_point`.
pub(super) fn spawn_flame<W: LavaHandWorld>(
    world: &mut W,
    hand: ActorIndex,
    model: u16,
) -> Option<ActorIndex> {
    let position = world.actors().get(hand).position;
    let flame = spawn_at_point(world, FLAME, &position, 0)?;
    world.set_model(flame, model, 0);
    let marker = world.actors().get(hand).marker;
    let marker = marker.expect("the lava hand has a marker");
    let number = number_of(world, marker);
    let this = world.actors_mut().get_mut(flame);
    this.partner = Some(marker);
    this.target_pitch = float_of_word(number);
    Some(flame)
}

/// The running number of a marker.
fn number_of<W: ActorWorld>(world: &W, marker: MarkerId) -> i32 {
    i32::from(world.markers().get(marker).stamp.number())
}

/// The marker of a flame's hand.
fn hand_marker(flame: &Actor) -> MarkerId {
    flame.partner.expect("a flame has a lava hand")
}

/// A frame: the flame follows its hand's state, and goes out when the hand is no more.
///
/// # Panics
///
/// If the flame has no partner, or no marker when it goes out.
#[doc(alias = "func_80800E0C_chlavahand")]
pub fn update<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let marker = hand_marker(this);
    if number_of(world, marker) != word_of(this.target_pitch) {
        let own = this.marker.expect("the flame has a marker");
        world.framework_mut().mark_marker_for_deletion(own);
        return;
    }
    let hand = world.actors().of_marker(world.markers(), marker);
    let Actor {
        scale: hand_scale,
        alpha: hand_alpha,
        presentation,
        ..
    } = *world.actors().get(hand);
    let suspended = presentation.presentation_bit_2();
    if suspended || hand_scale <= SMALLEST_HAND {
        return;
    }
    let (scale, alpha) = match state_of(world, hand) {
        SWIPE_LEFT | SWIPE_RIGHT => {
            let pulse = sin_degrees(world.animation_timer(actor) * 180.0);
            (Some(pulse * hand_scale + hand_scale), u8::MAX)
        }
        BURN_LEFT | BURN_RIGHT => {
            let progress = world.animation_timer(hand);
            let growth = remap_clamped(progress, 0.0, 1.0, 1.0, GROWN);
            (
                (progress < GROWN_MARK).then_some(growth * hand_scale),
                u8::MAX,
            )
        }
        SINK_LEFT | SINK_RIGHT => {
            let left = remap_clamped(f32::from(hand_alpha), 255.0, 0.0, GROWN, 0.0);
            (Some(left * hand_scale), hand_alpha)
        }
        _ => return,
    };
    let this = world.actors_mut().get_mut(actor);
    if let Some(scale) = scale {
        this.scale = scale;
    }
    this.alpha = alpha;
    this.lifecycle.set_visible(true);
}

/// Draws a flame at its bones of its hand.
///
/// # Panics
///
/// If the flame has no marker or no partner.
#[doc(alias = "func_80800FB4_chlavahand")]
pub fn draw_on_hand<W: LavaHandWorld>(world: &mut W, flame: ActorIndex, list: &mut DisplayList) {
    let this = world.actors().get(flame);
    let hand = world.actors().of_marker(world.markers(), hand_marker(this));
    let marker = this.marker.expect("the flame has a marker");
    let id = world.markers().get(marker).model;
    let model = world.cached_asset(id);
    world.standard_pre_draw(flame);
    let bones: &[i32] = if id == OUTER_FLAME_MODEL {
        &OUTER_BONES
    } else {
        &INNER_BONES
    };
    let Actor { scale, alpha, .. } = *world.actors().get(flame);
    for &bone in bones {
        draw_at_bone(world, list, hand, bone, scale, alpha, model);
    }
    let this = world.actors_mut().get_mut(flame);
    this.activity.set_drawn_this_frame(true);
}

/// Draws a flame's model at a bone of a hand.
#[doc(alias = "func_808011BC_chlavahand")]
pub fn draw_at_bone<W: LavaHandWorld>(
    world: &mut W,
    list: &mut DisplayList,
    hand: ActorIndex,
    bone: i32,
    scale: f32,
    alpha: u8,
    model: Option<AssetRef>,
) {
    if let Some(point) = world.bone_position(hand, bone) {
        world.set_env_alpha(i32::from(alpha));
        world.set_render_mode(RENDER_MODE);
        world.draw_model(list, Some(&point), None, scale, None, model);
    }
}
