//! `subsystems::effects::lights::halo` (TU `ch/light/halo.c`, overlay `chlighthalo`; wave 4d, unit `l5/lights`, plan
//! `l5/lights.md` F12 to F17): the light halo, a coloured glow drawn as a billboard whose alpha follows an occlusion probe and fades
//! at the screen's edges. Its spawn message picks the colour by the placement's variant and, for the variants below 60, adds a
//! point light.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chlighthalo` | [`move_halo_probe`] |
//! | `func_80800030_chlighthalo` | [`release_halo_probe`] |
//! | `func_80800068_chlighthalo` | [`draw_halo`] (and its helper [`edge_fade`]) |
//! | `func_80800448_chlighthalo` | [`light_halo_on_message`] (and its helper [`halo_colour`]) |
//! | `func_80800630_chlighthalo` | [`light_halo_first_update`] |
//! | `chlighthalo_entrypoint_0` | [`light_halo_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The descriptor.** Only the hooks of this file are set; the rest (the path step, the spawn hook, the ids) is the build's
//!   data.
//! - **\[D\] The services.** One narrow trait ([`LightHaloServices`]: the sprite calls, the asset cache, the lights in the map and
//!   the ROM radii; the lights are [`LightServices`], the probes [`OcclusionWorld`]) per original callee instead of the framework's
//!   `SpriteWorld` and `ModelWorld` (35 methods of which the halo uses five); the kit's colour and 2.5D marker are called for real.
//! - **\[D\] The local block.** The point light's id is the word at +0x24 and the probe's handle the byte at +0x34 of the actor, as
//!   the original keeps them; the drawn bit is bit 20 of the actor's lifecycle word.
//! - **\[G\] The edge fade tests only the vertical band.** The original tests `fade_y != -1` twice and `fade_x` never: with the halo
//!   past the left or right margin and inside the vertical band, `fade_x` is -1 and the target alpha is negative; the byte wraps to
//!   a high value (a flash at the edge). Reproduced (`(alpha + target) >> 1`, then the byte).
//! - **The light is never freed** (no hook frees it), as in the original; nothing is observable.

use super::{LightServices, set_local_word};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::kit::draw_2_5d::mark_drawn;
use crate::actors::framework::kit::fade::set_tint;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, AssetRef, OcclusionWorld};
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use bt_render::occlusion::{ProbeMode, ProbeResult, Visibility};

/// Where the point light's id lies in the actor's local block (+0x24).
const LIGHT_AT: usize = 0x0C;
/// Where the probe's handle lies in the actor's local block (+0x34).
const PROBE_AT: usize = 0x1C;
/// The bit of the actor's lifecycle word that says the halo was drawn.
const DRAWN_BIT: u32 = 1 << 20;
/// The width of the screen the halo fades at (x) and its height (y).
const SCREEN_WIDTH: f32 = 304.0;
const SCREEN_HEIGHT: f32 = 228.0;
/// How far past the screen's edge, in units of the actor's scale, the fade goes.
const EDGE_MARGIN: f32 = 30.0;
/// The share of the alpha a halo keeps while its probe is hidden.
const HIDDEN_ALPHA_SHARE: f32 = 0.3;
/// The variants below this get a point light.
const LIGHT_BELOW_VARIANT: u32 = 60;
/// The point light's flags.
const LIGHT_FLAGS: i32 = 5;
/// The tolerance of the probe.
const PROBE_TOLERANCE: f32 = 50.0;
/// How much the halo's yaw is turned when it appears.
const YAW_TURN: f32 = 50.0;

/// What the light halo asks of the world beyond the lights, the probes, the sprites and the model cache, one method per original
/// callee that the oracle replaces by a stub.
pub trait LightHaloServices {
    /// `func_800A89F8`: the pane that is drawn.
    fn current_pane(&mut self) -> i32;
    /// `func_800BF8E4` > 0: the map has lights.
    fn lights_in_map(&mut self) -> bool;
    /// `D_808006A0_chlighthalo` (ROM content): the radii of the halo's point light for the scale 1.
    fn halo_light_radii(&mut self) -> [f32; 2];
    /// `func_800D674C`: the asset of the marker's model, loaded on a miss.
    fn halo_asset(&mut self, model: u16) -> Option<AssetRef>;
    /// `func_800E2588`: the sprite's combine mode.
    fn set_halo_combine_mode(&mut self, mode: u32);
    /// `func_800E24F8`: the sprite's colour.
    fn set_halo_colour(&mut self, red: u8, green: u8, blue: u8);
    /// `func_800E257C`: the sprite's alpha.
    fn set_halo_alpha(&mut self, alpha: u8);
    /// `func_800E2AA4`: draws a billboard of the asset.
    fn draw_halo_billboard(
        &mut self,
        list: &mut DisplayList,
        asset: Option<AssetRef>,
        position: &Vec3,
        scale: &Vec3,
    );
}

/// What the light halo needs of the world.
pub trait LightHaloBounds: ActorWorld + LightServices + OcclusionWorld + LightHaloServices {}

impl<W> LightHaloBounds for W where
    W: ActorWorld + LightServices + OcclusionWorld + LightHaloServices
{
}

/// The probe's handle of a halo.
fn probe_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u8 {
    world.actors().get(actor).local_raw()[PROBE_AT]
}

/// F12. The update: the probe follows the actor, if it has one.
#[doc(alias = "func_80800000_chlighthalo")]
pub fn move_halo_probe<W: LightHaloBounds>(world: &mut W, actor: ActorIndex) {
    let probe = probe_of(world, actor);
    if probe != 0 {
        let position = world.actors().get(actor).position;
        world.set_probe_position(probe, &position);
    }
}

/// F13. The removal: the probe is given up, if there is one.
#[doc(alias = "func_80800030_chlighthalo")]
pub fn release_halo_probe<W: LightHaloBounds>(world: &mut W, actor: ActorIndex) {
    let probe = probe_of(world, actor);
    if probe != 0 {
        world.unregister_probe(probe);
        world.actors_mut().get_mut(actor).local_raw_mut()[PROBE_AT] = 0;
    }
}

/// How much of the halo stays at one axis of the screen (`low` to `high`): -1 past the margin (30 times the actor's `scale`), 0 to 1
/// inside the margin (falling to 0 at its outer edge), 1 elsewhere; a NaN screen position gives 1.
pub fn edge_fade(screen: f32, low: f32, high: f32, scale: f32) -> f32 {
    let outer = scale * -EDGE_MARGIN;
    let high_outer = high + scale * EDGE_MARGIN;
    if screen < outer || high_outer < screen {
        -1.0
    } else if screen <= low && outer <= screen {
        remap_clamped(screen, low, outer, 1.0, 0.0)
    } else if high <= screen && screen <= high_outer {
        remap_clamped(screen, high, high_outer, 1.0, 0.0)
    } else {
        1.0
    }
}

/// Whether the halo was drawn the last time.
fn was_drawn<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.0 & DRAWN_BIT != 0
}

/// Sets or clears the drawn bit.
fn set_drawn<W: ActorWorld>(world: &mut W, actor: ActorIndex, drawn: bool) {
    let flags = &mut world.actors_mut().get_mut(actor).lifecycle.0;
    if drawn {
        *flags |= DRAWN_BIT;
    } else {
        *flags &= !DRAWN_BIT;
    }
}

/// F14. The draw: the probe's visibility sets the target alpha (hidden: 0.3 of the alpha, drawn while it is not 0; seen: 255;
/// unknown and drawn before: the edges of the screen fade it, drawn when the vertical band allows); the alpha moves half way to the
/// target; a halo that is drawn goes through the 2.5D draw, in its colour and alpha, as a billboard of the marker's model at the
/// actor with its scale.
///
/// # Panics
///
/// As [`truncate_to_i32`] (a trap of the original's float conversion); "the light halo has no marker" for a halo without one.
#[doc(alias = "func_80800068_chlighthalo")]
pub fn draw_halo<W: LightHaloBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let probe = probe_of(world, actor);
    let pane = world.current_pane();
    let ProbeResult {
        visibility, screen, ..
    } = world.probe_visibility(probe, pane);
    let scale = world.actors().get(actor).scale;
    let alpha = world.actors().get(actor).alpha;
    let mut target = 0;
    let mut drawing = visibility == Visibility::Visible;
    let mut hidden = visibility != Visibility::Visible;
    if visibility == Visibility::Unknown && was_drawn(world, actor) {
        let fade_x = edge_fade(screen[0], 0.0, SCREEN_WIDTH, scale);
        let fade_y = edge_fade(screen[1], 0.0, SCREEN_HEIGHT, scale);
        // The original tests `fade_y` twice and `fade_x` never (G).
        if fade_y != -1.0 {
            target = truncate_to_i32((fade_x + fade_y) * 0.5 * 255.0);
            drawing = true;
            hidden = false;
        }
    }
    if hidden {
        target = truncate_to_i32(f32::from(alpha) * HIDDEN_ALPHA_SHARE);
        drawing = target != 0;
    } else if visibility == Visibility::Visible {
        target = 0xFF;
    }
    let alpha = ((i32::from(alpha) + target) >> 1) as u8;
    world.actors_mut().get_mut(actor).alpha = alpha;
    if drawing {
        mark_drawn(world, actor);
        let scale_vector = Vec3::new(scale, scale, scale);
        world.set_halo_combine_mode(0);
        let this = world.actors().get(actor);
        let (tint, position) = (this.tint, this.position);
        world.set_halo_colour(tint.r, tint.g, tint.b);
        world.set_halo_alpha(alpha);
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the light halo has no marker");
        let model = world.markers().get(marker).model;
        let asset = world.halo_asset(model);
        world.draw_halo_billboard(list, asset, &position, &scale_vector);
    }
    set_drawn(world, actor, drawing);
}

/// The colour of a halo of a variant: 50 and 60, 51 and 61, 52 and 62, 53, 54, 63 and 64, 55 and 65, 56 and 66, 57 and 67 have
/// their own; every other variant is white.
pub fn halo_colour(variant: u32) -> IntRgb {
    let (r, g, b) = match variant {
        50 | 60 => (0xFF, 0xFF, 0x20),
        51 | 61 => (0x20, 0xFF, 0x00),
        52 | 62 => (0xFF, 0x20, 0x20),
        53 | 54 | 63 | 64 => (0x20, 0xFF, 0xFF),
        55 | 65 => (0xFF, 0x80, 0x20),
        56 | 66 => (0xFF, 0x60, 0xFF),
        _ => (0xFF, 0xFF, 0xFF),
    };
    IntRgb { r, g, b }
}

/// F15. The message hook: the activation colours the actor by its variant; below 60, where the map has lights, a point light of
/// the halo's colour is made at the actor; the probe is registered at the actor, the yaw turns by 50, the drawn bit and the alpha
/// are cleared. Answers 1; every other message 0.
#[doc(alias = "func_80800448_chlighthalo")]
pub fn light_halo_on_message<W: LightHaloBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _data: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    let variant = world.actors().get(actor).behaviour.placement_value();
    let colour = halo_colour(variant);
    set_tint(world, actor, &colour);
    if variant < LIGHT_BELOW_VARIANT && world.lights_in_map() {
        let scale = world.actors().get(actor).scale;
        let [inner, outer] = world.halo_light_radii();
        let light = world.allocate_light();
        set_local_word(world.actors_mut().get_mut(actor), LIGHT_AT, light.0 as u32);
        world.set_light_channels(light, colour.r, colour.g, colour.b);
        let position = world.actors().get(actor).position;
        world.set_light_position(light, &position);
        world.set_light_flags(light, LIGHT_FLAGS);
        world.set_light_radii(light, [inner * scale, outer * scale]);
        world.set_light_lit(light, 1);
    }
    let probe = world.register_probe(ProbeMode::DEPTH);
    world.actors_mut().get_mut(actor).local_raw_mut()[PROBE_AT] = probe;
    let position = world.actors().get(actor).position;
    world.set_probe_position(probe, &position);
    world.actors_mut().get_mut(actor).rotation.y += YAW_TURN;
    world.set_probe_tolerance(probe, PROBE_TOLERANCE);
    set_drawn(world, actor, false);
    world.actors_mut().get_mut(actor).alpha = 0;
    1
}

/// F16. The first update: nothing.
#[doc(alias = "func_80800630_chlighthalo")]
pub fn light_halo_first_update<W: LightHaloBounds>(_world: &mut W, _actor: ActorIndex) {}

/// F17. The descriptor of the light halo: its update, its removal, its first update, its draw and its message hook.
#[doc(alias = "chlighthalo_entrypoint_0")]
pub fn light_halo_entry<W: LightHaloBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(move_halo_probe::<W>),
        draw: Some(draw_halo::<W>),
        on_remove: Some(release_halo_probe::<W>),
        first_update: Some(light_halo_first_update::<W>),
        on_message: Some(light_halo_on_message::<W>),
        ..ActorInfo::default()
    }
}
