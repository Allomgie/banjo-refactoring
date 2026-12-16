//! `subsystems::effects::lights::fader` (TU `ch/light/fader.c`, overlay `chlightfader`; wave 4d, unit `l5/lights`, plan
//! `l5/lights.md` F7 to F11): the shared fade-out of a point light. [`fade_out_light`] queues a deferred call
//! ([`fade_out_light_later`]) that spawns a helper actor of kind 0x33C at the light; the helper copies the light's colour and radii and
//! scales them down over a duration (with an optional flicker) while the light is in some player's view, then frees the light and
//! deletes itself. During a screen transition the light is freed at once.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlightfader_entrypoint_0` | [`light_fader_entry`] |
//! | `func_8080000C_chlightfader` | [`light_fader_first_update`] |
//! | `func_80800014_chlightfader` | [`fade_light`] (and its helper `light_in_view`) |
//! | `chlightfader_entrypoint_1` | [`fade_out_light`] |
//! | `chlightfader_entrypoint_2` | [`fade_out_light_later`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The duration travels as bits.** The deferred call carries words; the original declares the duration `s32` in the entry
//!   point and `f32` in the deferred hook and relies on the same word. The port passes `duration.to_bits()` and reads
//!   `f32::from_bits`.
//! - **\[D\] The helper's state** is the actor's data block 0 ([`LightFade`], 0x3C bytes), typed by the world
//!   ([`LightFadeServices::fade_state`]). The word at +0x0C (the light's flags) is stored and never read.
//! - **\[D\] The services** are one narrow trait ([`LightFadeServices`]), one method per original callee that the oracle replaces
//!   by a stub; the lights are [`LightServices`], the queue is the framework's.
//! - **\[G\] No helper.** If the helper actor cannot be spawned the original reads through the NULL actor; the port panics "the light
//!   fader's helper actor could not be spawned" (glitch candidate: the actor array is full).

use super::LightServices;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, DeferredWorld};
use bt_core::math::color::{IntRgb, copy_int_rgb, scale_int_rgb};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_render::gfx::split_screen::ViewHandle;
use bt_render::lighting::light_list::LightId;

/// The actor id of the helper that fades a light.
pub const LIGHT_FADER: ActorId = ActorId(0x33C);
/// How many players' views the fade looks at.
const PLAYER_VIEWS: i32 = 8;
/// The scale of the colour at the end of the fade (the fade's end value).
const FADE_END: f32 = 0.1;
/// The scale of the dim half of the flicker.
const FLICKER_DIM: f32 = 0.6;

/// T3. The flags of a fade (open set; the callers pass literals).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FadeFlags(pub i32);

impl FadeFlags {
    /// The radii shrink.
    pub const RESIZE: FadeFlags = FadeFlags(1);
    /// The colour darkens.
    pub const DIM: FadeFlags = FadeFlags(2);
    /// The colour flickers with the frame's parity.
    pub const FLICKER: FadeFlags = FadeFlags(4);

    /// Whether the bit of `flag` is set.
    pub fn has(self, flag: FadeFlags) -> bool {
        self.0 & flag.0 != 0
    }
}

/// T2. A sample of a light: its radii and its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FadeSample {
    /// The inner and the outer radius.
    pub radii: [f32; 2],
    /// The colour.
    pub colour: IntRgb,
}

/// T1. The light fader's state (data block 0, 0x3C bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightFade {
    /// The light that fades (+0x00).
    pub light: LightId,
    /// How long the fade takes (+0x04).
    pub duration: f32,
    /// What fades (+0x08).
    pub flags: FadeFlags,
    /// The light's own flags (+0x0C), stored and never read.
    pub light_flags: i32,
    /// The radius within which the light counts as seen (+0x10): the outer radius of the last sample.
    pub cull_radius: f32,
    /// The light as the fade began (+0x14).
    pub start: FadeSample,
    /// The light as the fade has made it (+0x28).
    pub current: FadeSample,
}

/// What the light fader asks of the world beyond the lights, one method per original callee that the oracle replaces by a stub.
pub trait LightFadeServices {
    /// `func_80100094(actor, 0)`: the helper's state, the actor's data block 0.
    fn fade_state(&mut self, actor: ActorIndex) -> &mut LightFade;
    /// The frame's time step (`func_800D9078`'s clock).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8001210C`: the frame counter masked with `mask` (the flicker takes the parity of the frame).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800C954C`: whether the screen transition runs.
    fn transition_active(&mut self) -> bool;
    /// `func_800A946C`: how many views are in use.
    fn view_count(&mut self) -> i32;
    /// `func_800F6438`: whether a player's slot holds a player.
    fn player_present(&mut self, player: i32) -> bool;
    /// `func_800A9420`: whether a player's view is in use.
    fn view_in_use(&mut self, player: i32) -> bool;
    /// `func_800A93F8`: a player's view, if it has one.
    fn view_of(&mut self, player: i32) -> Option<ViewHandle>;
    /// `func_800CACEC`: whether a view sees a sphere.
    fn view_sees_sphere(&mut self, view: ViewHandle, centre: &Vec3, radius: f32) -> bool;
    /// `func_800E3E8C`: whether the current view sees a sphere.
    fn current_view_sees_sphere(&mut self, centre: &Vec3, radius: f32) -> bool;
    /// `func_80108474`: spawns an actor at a point with a yaw; `None` when it cannot.
    fn spawn_at_point(&mut self, actor_id: ActorId, at: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `func_800FFA88`: marks the actor of a marker for deletion.
    fn delete_actor_of(&mut self, marker: MarkerId);
}

/// What the light fader needs of the world.
pub trait LightFadeBounds: ActorWorld + DeferredWorld + LightServices + LightFadeServices {}

impl<W> LightFadeBounds for W where W: ActorWorld + DeferredWorld + LightServices + LightFadeServices
{}

/// F7. The descriptor of the light fader helper: its update and its first update (the alternative update, the path step, is the
/// build's data).
#[doc(alias = "chlightfader_entrypoint_0")]
pub fn light_fader_entry<W: LightFadeBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: LIGHT_FADER,
        update: Some(fade_light::<W>),
        first_update: Some(light_fader_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F8. The first update: nothing.
#[doc(alias = "func_8080000C_chlightfader")]
pub fn light_fader_first_update<W: LightFadeBounds>(_world: &mut W, _actor: ActorIndex) {}

/// Whether some player's view sees the sphere: with two or more views the views of the present players with a view in use (players
/// 0 to 7, the first that sees it ends the search), else the current view.
fn light_in_view<W: LightFadeBounds>(world: &mut W, centre: &Vec3, radius: f32) -> bool {
    if world.view_count() < 2 {
        return world.current_view_sees_sphere(centre, radius);
    }
    for player in 0..PLAYER_VIEWS {
        if world.player_present(player)
            && world.view_in_use(player)
            && let Some(view) = world.view_of(player)
            && world.view_sees_sphere(view, centre, radius)
        {
            return true;
        }
    }
    false
}

/// F9. The helper's update: the timer counts down; the radii and the colour of the light fall from their start by the fade (1 down
/// to 0.1 of the duration), the colour flickers if asked; a light in some view gets the colour (and the radii); at the end the light
/// is freed and the helper deleted.
///
/// # Panics
///
/// As [`scale_int_rgb`] (a trap of the original's float conversion); "the light fader has no marker" for a helper without one.
#[doc(alias = "func_80800014_chlightfader")]
pub fn fade_light<W: LightFadeBounds>(world: &mut W, actor: ActorIndex) {
    let mut state = *world.fade_state(actor);
    let mut timer = world.actors().get(actor).timer;
    let done = world.frame_time().step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let fade = remap_clamped(timer, 0.0, state.duration, 1.0, FADE_END);
    let mut resize = false;
    if state.flags.has(FadeFlags::RESIZE) {
        for (now, start) in state.current.radii.iter_mut().zip(state.start.radii) {
            *now = start * (1.0 - fade);
        }
        resize = true;
    }
    if state.flags.has(FadeFlags::DIM) {
        scale_int_rgb(&mut state.current.colour, &state.start.colour, 1.0 - fade);
    }
    let mut tint = IntRgb::default();
    copy_int_rgb(&mut tint, &state.current.colour);
    if state.flags.has(FadeFlags::FLICKER) {
        let flicker = if world.frame_masked(1) != 0 {
            1.0
        } else {
            FLICKER_DIM
        };
        let from = tint;
        scale_int_rgb(&mut tint, &from, flicker);
    }
    let position = world.actors().get(actor).position;
    if light_in_view(world, &position, state.cull_radius) {
        state.cull_radius = state.current.radii[1];
        world.set_light_colour(state.light, &tint);
        if resize {
            world.set_light_radii(state.light, state.current.radii);
        }
    }
    *world.fade_state(actor) = state;
    if done {
        world.free_light(state.light);
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the light fader has no marker");
        world.delete_actor_of(marker);
    }
}

/// F10. Fades a light out: during a screen transition the light is freed at once, else the fade is queued (the deferred call of
/// [`fade_out_light_later`] with the light, the duration's bits and the flags). Always 0.
#[doc(alias = "chlightfader_entrypoint_1")]
pub fn fade_out_light<W: LightFadeBounds>(
    world: &mut W,
    light: LightId,
    duration: f32,
    flags: FadeFlags,
) -> i32 {
    if world.transition_active() {
        world.free_light(light);
    } else {
        world.deferred_mut().push(
            fade_out_light_later::<W>,
            &[light.0 as u32, duration.to_bits(), flags.0 as u32],
        );
    }
    0
}

/// F11. The deferred call of [`fade_out_light`] (`arguments`: the light, the duration's bits, the flags): the helper is spawned at
/// the light's position and copies the light's flags, colour and radii (twice: start and current), its duration, flags and cull
/// radius; its timer is the duration.
///
/// # Panics
///
/// "the light fader's helper actor could not be spawned" if the actor array is full (the original goes on with a NULL actor).
#[doc(alias = "chlightfader_entrypoint_2")]
pub fn fade_out_light_later<W: LightFadeBounds>(world: &mut W, arguments: &[u32]) {
    let light = LightId(arguments[0] as i32);
    let duration = f32::from_bits(arguments[1]);
    let flags = FadeFlags(arguments[2] as i32);
    let position = world.light_position(light);
    let helper = world
        .spawn_at_point(LIGHT_FADER, &position, 0)
        .expect("the light fader's helper actor could not be spawned");
    let light_flags = world.light_flags(light);
    let mut samples = [FadeSample::default(); 2];
    for sample in &mut samples {
        sample.colour = world.light_colour(light);
        sample.radii = world.light_radii(light);
    }
    *world.fade_state(helper) = LightFade {
        light,
        duration,
        flags,
        light_flags,
        cull_radius: samples[1].radii[1],
        start: samples[0],
        current: samples[1],
    };
    world.actors_mut().get_mut(helper).timer = duration;
}
