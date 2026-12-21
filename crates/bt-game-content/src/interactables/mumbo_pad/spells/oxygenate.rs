//! The sunlight of Mumbo's Oxygenate spell (TU `ch/sunlightspell.c`, overlay `chsunlightspell`,
//! 8 functions): a sun that Mumbo calls down on the pad of the oxygen spell, which
//! shines until the spell is done.
//!
//! The sun is a state machine over the territory's state number, entered by [`enter_state`]: 1
//! waits (its flag decides), 2 waits for the spell, 3 fades the sparkles in, 4 holds them, 5
//! fades the sun in, 6 shines, 7 fades it out and 8 ends the spell. The sun is placed at the sky
//! point of the first sky layer ([`aim_from_sun`]) and the sparkles circle around it
//! ([`feed_effect`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chsunlightspell` | [`first_update`] |
//! | `func_80800048_chsunlightspell` | [`update`] |
//! | `func_80800404_chsunlightspell` | [`enter_state`] |
//! | `func_80800668_chsunlightspell` | [`aim_from_sun`] |
//! | `func_80800704_chsunlightspell` | [`feed_effect`] |
//! | `func_80800768_chsunlightspell` | [`draw`] |
//! | `func_808007CC_chsunlightspell` | [`on_message`] |
//! | `chsunlightspell_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`SpellServices`](super::SpellServices)).
//! - **\[O9\]** The alpha is the fade's share times 255 and the loop sound's volume the share
//!   times 20000, both truncated; the alpha's conversion keeps the low byte, as the store does.

use super::{SpellWorld, has_effect, spell_sprite, with_effect};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_cosine_eased;
use bt_core::math::vec3::{Vec3, add, set_direction_from_angles};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::mumbo_magic::effect::TintStrength;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The sun's actor id.
pub const SUNLIGHT_SPELL: ActorId = ActorId(0x297);
/// The overlay `chsunlightspell`'s place in the overlay table, and where the descriptor lies in
/// it (`D_808008BC_chsunlightspell`).
const OVERLAY: u16 = 569;
const DESCRIPTOR: u32 = 0x8080_08BC;

/// The pad whose spell this is (Oxygenate).
const PAD: u8 = 6;
/// The flag that says the sun has shone for good (`0xE9`).
const SHONE: GameFlag = GameFlag(0xE9);
/// How many sparkles the effect has, and which of them the sphere moves (all).
const SPARKLES: i32 = 0x2E;
/// The sphere's size while the sun shines in full.
const FULL_SIZE: f32 = 100.0;
/// The smallest the sphere is while the sun comes and goes.
const SMALL_SIZE: f32 = 10.0;

/// The states.
const WAITING_FOR_SPELL: u32 = 2;
const FADING_IN: u32 = 3;
const HOLDING: u32 = 4;
const GROWING: u32 = 5;
const SHINING: u32 = 6;
const FADING_OUT: u32 = 7;
const ENDING: u32 = 8;

/// The seconds of the effect's modes: the sparkles held, steady before and after, faded in and
/// out.
const FADE_IN_SECONDS: f32 = 3.0;
const HOLD_SECONDS: f32 = 6.0;
const STEADY_SECONDS: f32 = 2.0;
const SHINE_SECONDS: f32 = 6.0;
const DIM_SECONDS: f32 = 1.5;
const FADE_OUT_SECONDS: f32 = 3.0;
const GROW_SPAWN_SECONDS: f32 = 4.5;
/// The sun's scale at the start of the state in which it grows, and when it shines.
const SUN_START_SCALE: f32 = 0.01;
const SUN_SCALE: f32 = 1.0;
/// The effect's start: its scale and the strength of its tint.
const EFFECT_SCALE: f32 = 0.5;
const TINT_STRENGTH: TintStrength = TintStrength(0);
/// The shot of the camera: the node and the pod's options.
const SHOT_NODE: i32 = 0x12;
const SHOT_FLAGS: PodFlags = PodFlags(0x10);
/// The text the sun says when it is done, its options and its voice.
const TEXT_DONE: u32 = 0x1035;
const TEXT_OPTIONS: u32 = 7;
const TEXT_VOICE: i32 = 0x10;
/// The sky layer and the point of it where the sun stands, and how far the sun is from the camera.
const SKY_LAYER: usize = 0;
const SKY_INDEX: i32 = 4;
const SKY_DISTANCE: f32 = 1000.0;
/// The factor of a share to the alpha and to the loop sound's volume.
const ALPHA_FACTOR: f32 = 255.0;
const VOLUME_FACTOR: f32 = 20000.0;
/// The render mode of the sun (bits 15 and 14 of the presentation word).
const RENDER_MODE: u32 = 2;

/// The sun's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SunlightData {
    /// `D_80800890_chsunlightspell`: the loop sound of the sun.
    pub loop_sound: SoundDesc,
    /// `D_808008A4_chsunlightspell`: the colour of the effect's screen tint.
    pub tint: IntRgb,
    /// `D_808008B0_chsunlightspell`: the point the sun's rotation is aimed at.
    pub point: Vec3,
}

/// The sun's entry for the registry.
pub fn entry<W: SpellWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The sun's descriptor: the hooks of this module.
#[doc(alias = "chsunlightspell_entrypoint_0")]
pub fn info<W: SpellWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the sun that has shone is deleted, the others start waiting.
#[doc(alias = "func_80800000_chsunlightspell")]
pub fn first_update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(SHONE) {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the sun has a marker");
        world.framework_mut().mark_marker_for_deletion(marker);
    } else {
        enter_state(world, actor, 1);
    }
}

/// A frame, by the state: the spell when it is asked for starts the sparkles, which fade in, are
/// held, and then fade the sun in; the sun shines, fades out, and the spell ends. States 1 and 9
/// do nothing.
#[doc(alias = "func_80800048_chsunlightspell")]
pub fn update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let state = world.actors().get(actor).territory.kind_state();
    match state {
        WAITING_FOR_SPELL => {
            if world.progress_flag(GameFlag::MUMBO_SPELL_ASKED) {
                enter_state(world, actor, FADING_IN);
            }
        }
        FADING_IN => {
            aim_from_sun(world, actor);
            feed_effect(world, actor, FULL_SIZE);
            if finished(world, actor) {
                enter_state(world, actor, HOLDING);
            }
        }
        HOLDING => {
            aim_from_sun(world, actor);
            feed_effect(world, actor, FULL_SIZE);
            with_effect(world, actor, |world, effect| {
                world.fade_in_magic_effect(effect, GROW_SPAWN_SECONDS);
            });
            if finished(world, actor) {
                enter_state(world, actor, GROWING);
            }
        }
        GROWING => {
            let progress = progress(world, actor);
            aim_from_sun(world, actor);
            let size = remap_cosine_eased(progress, 0.0, 1.0, FULL_SIZE, SMALL_SIZE);
            feed_effect(world, actor, size);
            if finished(world, actor) {
                enter_state(world, actor, SHINING);
            }
        }
        SHINING => {
            let progress = progress(world, actor);
            aim_from_sun(world, actor);
            let size = remap_cosine_eased(progress, 0.0, 1.0, SMALL_SIZE, FULL_SIZE);
            feed_effect(world, actor, size);
            let scale = remap_cosine_eased(progress, 0.0, 1.0, SUN_START_SCALE, SUN_SCALE);
            world.actors_mut().get_mut(actor).scale = scale;
            play_loop_sound(world, actor);
            if finished(world, actor) {
                enter_state(world, actor, FADING_OUT);
            }
        }
        FADING_OUT => {
            aim_from_sun(world, actor);
            feed_effect(world, actor, FULL_SIZE);
            play_loop_sound(world, actor);
            if finished(world, actor) {
                enter_state(world, actor, ENDING);
            }
        }
        ENDING => {
            aim_from_sun(world, actor);
            feed_effect(world, actor, FULL_SIZE);
            let fade = 1.0 - progress(world, actor);
            let alpha = truncate_to_i32(fade * ALPHA_FACTOR);
            world.actors_mut().get_mut(actor).alpha = alpha as u8;
            play_loop_sound(world, actor);
            let volume = truncate_to_i32(fade * VOLUME_FACTOR);
            world.set_loop_volume(actor, volume as u32);
            if finished(world, actor) {
                enter_state(world, actor, 9);
            }
        }
        _ => {}
    }
}

/// Whether the effect's time has run out.
fn finished<W: SpellWorld>(world: &mut W, actor: ActorIndex) -> bool {
    with_effect(world, actor, |world, effect| {
        world.magic_is_finished(effect)
    })
}

/// How far the effect's mode has come.
fn progress<W: SpellWorld>(world: &mut W, actor: ActorIndex) -> f32 {
    with_effect(world, actor, |world, effect| world.magic_progress(effect))
}

/// Starts or keeps the sun's loop sound at its position.
fn play_loop_sound<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.sunlight.loop_sound;
    world.update_loop_sound(actor, &position, true, sound);
}

/// Enters a state: what the state starts, then its animation (the state number is the
/// animation's).
#[doc(alias = "func_80800404_chsunlightspell")]
pub fn enter_state<W: SpellWorld>(world: &mut W, actor: ActorIndex, state: u32) {
    match state {
        1 => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(false),
        2 => {
            let this = world.actors_mut().get_mut(actor);
            this.set_active(true);
            this.presentation.set_render_mode(RENDER_MODE);
        }
        3 => {
            let tint = world.content().interactables.sunlight.tint;
            let sprite = spell_sprite(world, PAD);
            world.create_magic_effect(actor, 1, SPARKLES, sprite);
            with_effect(world, actor, |world, effect| {
                world.reset_magic_effect(effect)
            });
            with_effect(world, actor, |world, effect| {
                world.begin_magic_fade_in(effect, FADE_IN_SECONDS);
            });
            with_effect(world, actor, |world, effect| {
                world.set_magic_scale(effect, EFFECT_SCALE);
            });
            with_effect(world, actor, |world, effect| {
                world.set_magic_tint(effect, TINT_STRENGTH, &tint);
            });
            let marker = world.actors().get(actor).marker;
            world.main_enter_pod_with_node_camera(marker, None, SHOT_NODE, SHOT_FLAGS);
        }
        4 => with_effect(world, actor, |world, effect| {
            world.begin_magic_held(effect, HOLD_SECONDS);
        }),
        5 => with_effect(world, actor, |world, effect| {
            world.begin_magic_steady(effect, STEADY_SECONDS);
        }),
        6 => {
            with_effect(world, actor, |world, effect| {
                world.begin_magic_steady(effect, SHINE_SECONDS);
            });
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch_2(true);
            this.scale = SUN_START_SCALE;
        }
        7 => {
            with_effect(world, actor, |world, effect| {
                world.begin_magic_steady(effect, DIM_SECONDS);
            });
            world.actors_mut().get_mut(actor).scale = SUN_SCALE;
        }
        8 => with_effect(world, actor, |world, effect| {
            world.begin_magic_fade_out(effect, FADE_OUT_SECONDS);
        }),
        9 => {
            world.free_magic_effect(actor, 1);
            world.clear_progress_flag(GameFlag::MUMBO_SPELL_ASKED);
            world.set_progress_flag(GameFlag::MUMBO_SPELL_DONE);
            world.set_progress_flag(SHONE);
            let (marker, position) = {
                let this = world.actors().get(actor);
                (this.marker.expect("the sun has a marker"), this.position)
            };
            world.say(marker, TEXT_DONE, TEXT_OPTIONS, &position, TEXT_VOICE);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
            world.stop_loop_sound(actor);
            world.framework_mut().mark_for_deletion(actor);
        }
        _ => {}
    }
    world.play_animation(actor, AnimationIndex(state));
}

/// Puts the sun at the sky point, far from the camera in its direction, and turns it towards its
/// own point. Nothing happens without the sky point.
#[doc(alias = "func_80800668_chsunlightspell")]
pub fn aim_from_sun<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let Some(mut sky) = world.sky_point(SKY_LAYER, SKY_INDEX) else {
        return;
    };
    let camera = world.camera_position();
    let mut angles = Vec3::default();
    pitch_and_yaw_between_points(&camera, &sky, &mut angles);
    set_direction_from_angles(&mut sky, &angles, SKY_DISTANCE);
    let mut position = Vec3::default();
    add(&mut position, &camera, &sky);
    let point = world.content().interactables.sunlight.point;
    pitch_and_yaw_between_points(&position, &point, &mut angles);
    let this = world.actors_mut().get_mut(actor);
    this.position = position;
    this.rotation.y = angles.y;
    this.rotation.x = angles.x;
}

/// Feeds the sparkles to the sun: all of them move on a sphere of the size around the sun's
/// position, and the effect runs a frame.
#[doc(alias = "func_80800704_chsunlightspell")]
pub fn feed_effect<W: SpellWorld>(world: &mut W, actor: ActorIndex, size: f32) {
    let position = world.actors().get(actor).position;
    with_effect(world, actor, |world, effect| {
        world.update_magic_sphere(effect, size, 0, SPARKLES, &position, None, None);
    });
    with_effect(world, actor, |world, effect| {
        world.update_magic_effect(effect)
    });
}

/// Draws the sun: its sparkles when it has an effect, and itself once its latch says so.
#[doc(alias = "func_80800768_chsunlightspell")]
pub fn draw<W: SpellWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if has_effect(world, actor) {
        with_effect(world, actor, |world, effect| {
            world.draw_magic_effect(effect, list)
        });
    }
    if world.actors().get(actor).lifecycle.kind_latch_2() {
        world.standard_draw(actor, list);
    }
}

/// The messages: the pad's spell cast for the sun takes it out of the cube grid and starts it
/// (state 2) and answers 1; the end of a dialog deletes the sun and answers 1; the others 0.
#[doc(alias = "func_808007CC_chsunlightspell")]
pub fn on_message<W: SpellWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("the sun has a marker");
            world.framework_mut().mark_marker_for_deletion(marker);
            1
        }
        Message::MUMBO_SPELL => {
            world.leave_cube_grid(actor);
            enter_state(world, actor, 2);
            1
        }
        _ => 0,
    }
}
