//! Mumbo's life force spell (TU `ch/lifeforcespell.c`, overlay `chlifeforcespell`, 6
//! functions): the effect actor that the characters of the sick aliens' story ask for when Mumbo
//! has cast on them, and the tint they take while the spell runs.
//!
//! The spell is made on a target ([`spawn`]): it builds a sparkling sphere on a bone of the
//! target, which grows, holds and fades; at its end it tells the target [`Message::SPELL_DONE`]
//! and sets [`GameFlag::MUMBO_SPELL_DONE`]. While it runs the target takes a tint ([`tint`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chlifeforcespell_entrypoint_0` | [`info`], [`entry`] |
//! | `chlifeforcespell_entrypoint_1` | [`spawn`] |
//! | `chlifeforcespell_entrypoint_2` | [`tint`] |
//! | `func_8080000C_chlifeforcespell` | [`first_update`] |
//! | `func_808000C8_chlifeforcespell` | [`update`] |
//! | `func_8080028C_chlifeforcespell` | [`draw`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The owner.** The original's first parameter points to a slot that holds the actor
//!   (the callers pass the address of a local); the port takes the actor itself. The spell's
//!   partner is the owner's marker.
//! - **\[D\] The out-parameter.** The tint is written through a pointer in the original; the
//!   port returns it with the answer ([`tint`]).
//! - **\[D\] The spawn's fourth argument.** The original passes the owner's slot to the spawn,
//!   which the spell kind's spawn hook (the generic one) ignores; [`spawn_at_point`] has no such
//!   argument.
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`SpellServices`](super::SpellServices)).

use super::{SpellWorld, has_effect, spell_sprite, with_effect};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::color::{IntRgb, lerp_int_rgb};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, send_to_marker};
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::subsystems::effects::mumbo_magic::effect::{MagicEffect, TintStrength};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The spell's actor id.
pub const LIFE_FORCE_SPELL: ActorId = ActorId(0x45C);
/// The overlay `chlifeforcespell`'s place in the overlay table, and where the descriptor lies in
/// it (`D_80800460_chlifeforcespell`).
const OVERLAY: u16 = 338;
const DESCRIPTOR: u32 = 0x8080_0460;

/// The pad whose spell this is (Life Force).
const PAD: u8 = 0xD;
/// How many sparkles the effect has, and the range of them the sphere moves.
const SPARKLES: i32 = 0x14;
/// The effect's start: the strength of its tint, its scale and how long it fades in.
const TINT_STRENGTH: TintStrength = TintStrength(0x96);
const EFFECT_SCALE: f32 = 0.7;
const FADE_IN_SECONDS: f32 = 2.0;
const DURATION: f32 = 3.0;
/// How long the spell's timer waits for the sparkles to be in, and the seconds the fade-out takes.
const SPAWN_SECONDS: f32 = 1.85;
const FADE_OUT_SECONDS: f32 = 1.5;
/// The intensity below which a fading spell is over.
const OVER_BELOW: f32 = 0.05;

/// The states: the sparkles fade in, the spell holds, the sparkles fade out.
const FADING_IN: u32 = 1;
const HOLDING: u32 = 2;
const FADING_OUT: u32 = 3;

/// The spell's local block: the sphere's radius (word 3) and how long it holds (word 4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LifeForceSpell {
    /// Word 3: the radius of the sphere, from the integer the caller gave.
    pub radius: f32,
    /// Word 4: the seconds the spell holds.
    pub hold: f32,
}

impl KindState for LifeForceSpell {}

/// The spell's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LifeForceData {
    /// `D_808004A8_chlifeforcespell`: the colour the effect's screen tint starts with.
    pub first_tint: IntRgb,
    /// `D_808004B4_chlifeforcespell`: the rotation of the sphere's sparkles.
    pub rotation: Vec3,
    /// `D_808004C0_chlifeforcespell`: the colour the target's tint goes to.
    pub target_tint: IntRgb,
}

/// The spell's entry for the registry.
pub fn entry<W: SpellWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The spell's descriptor: the hooks of this module.
#[doc(alias = "chlifeforcespell_entrypoint_0")]
pub fn info<W: SpellWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// Makes the spell at a position, on a bone of the owner: the sphere's radius, the seconds it
/// holds and the bone are stored, its timer is the time the sparkles take, and the owner's marker
/// is the partner. Answers the spell's marker.
///
/// # Panics
///
/// If the spell cannot be made, or the owner has no marker.
#[doc(alias = "chlifeforcespell_entrypoint_1")]
pub fn spawn<W: SpellWorld>(
    world: &mut W,
    owner: ActorIndex,
    position: &Vec3,
    radius: i32,
    hold: f32,
    bone: u16,
) -> MarkerId {
    let spell =
        spawn_at_point(world, LIFE_FORCE_SPELL, position, 0).expect("the life force spell is made");
    let partner = world.actors().get(owner).marker;
    let this = world.actors_mut().get_mut(spell);
    this.ids.set_kind_value(u32::from(bone));
    this.timer = SPAWN_SECONDS;
    this.partner = partner;
    let state = local_mut::<W, LifeForceSpell>(world, spell);
    state.radius = radius as f32;
    state.hold = hold;
    world
        .actors()
        .get(spell)
        .marker
        .expect("the spell has a marker")
}

/// The first update: the effect is made and set up, with the sprite of the Life Force pad.
#[doc(alias = "func_8080000C_chlifeforcespell")]
pub fn first_update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let colour = world.content().interactables.life_force.first_tint;
    let sprite = spell_sprite(world, PAD);
    world.create_magic_effect(actor, 1, SPARKLES, sprite);
    with_effect(world, actor, |world, effect| {
        world.reset_magic_effect(effect);
        world.set_magic_tint(effect, TINT_STRENGTH, &colour);
        world.set_magic_scale(effect, EFFECT_SCALE);
        world.begin_magic_fade_in(effect, FADE_IN_SECONDS);
        world.set_magic_duration(effect, DURATION);
    });
}

/// A frame: while the spell is asked for, the sphere follows the bone of the target, and by the
/// state the sparkles fade in, the spell holds and the sparkles fade out; at the end the target
/// is told and the spell goes. The effect is fetched once, before anything else.
///
/// # Panics
///
/// Without a partner or an effect (the original reads through NULL).
#[doc(alias = "func_808000C8_chlifeforcespell")]
pub fn update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    assert!(
        has_effect(world, actor),
        "the life force spell has its effect"
    );
    let mut effect = world.detach_magic_effect(actor, 1);
    let ended = run(world, actor, &mut effect);
    if !ended {
        world.attach_magic_effect(actor, 1, effect);
    }
}

/// The frame with the effect in hand; whether the spell ended (and gave its effect back).
fn run<W: SpellWorld>(world: &mut W, actor: ActorIndex, effect: &mut MagicEffect) -> bool {
    let partner = world
        .actors()
        .get(actor)
        .partner
        .expect("the life force spell has a target");
    let target = world.actors().of_marker(world.markers(), partner);
    if !world.progress_flag(GameFlag::MUMBO_SPELL_ASKED) {
        return false;
    }
    let bone = world.actors().get(actor).ids.kind_value();
    if let Some(at_bone) = world.bone_position(target, bone as i32) {
        world.actors_mut().get_mut(actor).position = at_bone;
    }
    let bone_position = world.actors().get(actor).position;
    let radius = local::<W, LifeForceSpell>(world, actor).radius;
    let rotation = world.content().interactables.life_force.rotation;
    world.update_magic_sphere(
        effect,
        radius,
        0,
        SPARKLES,
        &Vec3::ZERO,
        Some(&bone_position),
        Some(&rotation),
    );
    match world.actors().get(actor).territory.kind_state() {
        FADING_IN => {
            if world.magic_time_left(effect) == 0.0 {
                let mut timer = world.actors().get(actor).timer;
                world.step_timer(&mut timer);
                world.actors_mut().get_mut(actor).timer = timer;
                if world.fade_in_magic_effect(effect, SPAWN_SECONDS) {
                    let hold = local::<W, LifeForceSpell>(world, actor).hold;
                    world.begin_magic_steady(effect, hold);
                    world.start_animation(actor, AnimationIndex(2));
                    world.actors_mut().get_mut(actor).timer = hold;
                }
            }
        }
        HOLDING => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out {
                world.queue_glowbo_reward();
                world.begin_magic_fade_out(effect, FADE_OUT_SECONDS);
                world.start_animation(actor, AnimationIndex(3));
            }
        }
        FADING_OUT if world.magic_intensity(effect) < OVER_BELOW => {
            world.free_magic_effect(actor, 1);
            send_to_marker(world, partner, Message::SPELL_DONE, 0);
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("the spell has a marker");
            world.framework_mut().mark_marker_for_deletion(marker);
            world.set_progress_flag(GameFlag::MUMBO_SPELL_DONE);
            world.clear_progress_flag(GameFlag::MUMBO_SPELL_ASKED);
            return true;
        }
        _ => {}
    }
    world.update_magic_effect(effect);
    false
}

/// Draws the spell: the screen tint of its effect, then its sparkles.
#[doc(alias = "func_8080028C_chlifeforcespell")]
pub fn draw<W: SpellWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    with_effect(world, actor, |world, effect| {
        world.apply_magic_tint(effect, list)
    });
    with_effect(world, actor, |world, effect| {
        world.draw_magic_effect(effect, list)
    });
}

/// The tint a target takes while the spell runs: its own tint blended towards the spell's colour,
/// by how far the spell has come (while the sparkles fade in, by the spell's timer; afterwards by
/// the effect's intensity). With the spell not running the target's own tint, and `false`.
///
/// # Panics
///
/// If the spell's marker is not live or the spell has no effect while it runs.
#[doc(alias = "chlifeforcespell_entrypoint_2")]
pub fn tint<W: SpellWorld>(world: &mut W, actor: ActorIndex, spell: MarkerId) -> (IntRgb, bool) {
    let spell = world.actors().of_marker(world.markers(), spell);
    let present = has_effect(world, spell);
    if !(world.progress_flag(GameFlag::MUMBO_SPELL_ASKED) && present) {
        return (world.actors().get(actor).tint_as(), false);
    }
    let own = world.actors().get(actor).tint_as();
    let target = world.content().interactables.life_force.target_tint;
    let (state, timer) = {
        let this = world.actors().get(spell);
        (this.territory.kind_state(), this.timer)
    };
    let by = if state == FADING_IN {
        remap_clamped(timer, 0.0, SPAWN_SECONDS, 1.0, 0.0)
    } else {
        let mut effect = world.detach_magic_effect(spell, 1);
        let intensity = world.magic_intensity(&mut effect);
        world.attach_magic_effect(spell, 1, effect);
        intensity
    };
    let mut result = IntRgb::default();
    lerp_int_rgb(&mut result, &own, &target, by);
    (result, true)
}
