//! The TNT detonator of Glitter Gulch Mine (`overlays/ch/tnt/detonator.c`, overlay
//! `chtntdetonator`, 11 functions).
//!
//! The detonator stands beside a target. When the player, as the Detonator, is near its stand
//! point it tells the player so by an interrupt ([`DETONATOR_NEAR`]); the player's
//! [`Message::TARGET_DETONATE`] starts the countdown with a camera shot of the target, and when
//! the animation has stopped the detonator blasts, sends the same message to the target and goes.
//! Each target links the nearest detonator when it is activated ([`link_target`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chtntdetonator_entrypoint_0` | [`info`] |
//! | `func_8080000C_chtntdetonator` | [`first_update`] |
//! | `func_80800054_chtntdetonator` | [`update`] |
//! | `func_80800148_chtntdetonator` | [`draw`] |
//! | `func_8080021C_chtntdetonator` | [`notice_player`] |
//! | `func_808002D8_chtntdetonator` | [`blast`] |
//! | `func_808003C0_chtntdetonator`, `func_80800380_chtntdetonator` | [`debris_bursts`] |
//! | `func_80800400_chtntdetonator` | [`on_message`] |
//! | `func_80800588_chtntdetonator` | [`fuse_sound`] |
//! | `chtntdetonator_entrypoint_1` | [`link_target`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\]** The two debris bursts of the original (the same call with another count and
//!   script, back to back) are one function, [`debris_bursts`], which keeps their order.
//! - **\[D\]** `TARGET_DETONATE` for a detonator without a partner stops: the original reads the
//!   actor through a null marker (D1).
//! - **\[D\]** A target that is linked without a detonator within reach has no partner, and the
//!   original reads the actor behind a null marker (D1): the port stops ([`link_target`]).

use super::TntServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, copy, distance_squared_xz, is_zero};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::target_nearest;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::InterruptId;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::ShakeAxis;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The detonator's actor id.
pub const DETONATOR: ActorId = ActorId(0x149);
/// The actor ids of the targets: the rubble blockage, the hut and the mine cell door.
pub const BLOCKAGE: ActorId = ActorId(0x145);
pub const HUT: ActorId = ActorId(0x14A);
pub const MINE_CELL_DOOR: ActorId = ActorId(0x14B);
/// The actor the camera follows while the third blockage is shown.
pub const THIRD_BLOCKAGE_VIEW: ActorId = ActorId(0x2A3);

/// The interrupt that tells the Detonator that a detonator is within reach.
pub const DETONATOR_NEAR: InterruptId = InterruptId(0x42);

/// The states: waiting for the player, and counting down.
const WAITING: u32 = 1;
const COUNTING_DOWN: u32 = 2;

/// The transformation that sets the detonator off.
const DETONATOR_TRANSFORMATION: i32 = 15;
/// The squared distance, on the ground, within which the detonator notices the player, and the
/// heights around the stand point.
const NOTICE_DISTANCE_SQUARED: f32 = 4900.0;
const NOTICE_BELOW: f32 = -50.0;
const NOTICE_ABOVE: f32 = 140.0;

/// The bone of the model the stand point and the glow sit on.
const STAND_BONE: i32 = 4;
/// The glow's sprite, its size on each axis, and the frames of its animation.
const GLOW_SPRITE: u16 = 0x9C6;
const GLOW_SIZE: f32 = 0.4;
const GLOW_FRAMES: f32 = 14.0;
/// The frames the glow advances in a second.
const GLOW_RATE: f32 = 40.0;
/// The sprite renderer's combine mode and keep-small option of the glow.
const GLOW_MODE: u32 = 1;
const GLOW_KEEP_SMALL: u32 = 1;

/// The blast: how far above the detonator the explosion starts, its scale, and the shake.
const BLAST_RISE: f32 = 270.0;
const BLAST_SCALE: f32 = 1.5;
const SHAKE: (f32, f32) = (30.0, 0.9);
/// The rumble of the blast: channel, intensity and seconds.
const RUMBLE: (usize, f32, f32) = (0, 3.0, 0.25);
/// How many particles each burst of debris has.
const SMOKE_COUNT: i32 = 15;
const SPARKS_COUNT: i32 = 12;

/// The node camera each kind of target is shown with; the hut and the mine cell door have one
/// shot each, the blockage has one per variant ([`DetonatorData::blockage_shots`]).
const HUT_SHOT: i32 = 0x41;
const MINE_CELL_DOOR_SHOT: i32 = 0;
/// What the shot's table holds for a blockage without a shot.
const NO_SHOT: i32 = -1;
/// The placement value of the first blockage; the variant less this indexes the shots.
const FIRST_BLOCKAGE_VARIANT: i32 = 0x32;
/// The variant, less the first, whose shot also follows the third blockage's view.
const FOLLOWED_VARIANT: i32 = 2;
/// The pod's options of the shot: freeze the player.
const SHOT_OPTIONS: PodFlags = PodFlags(0x10);
/// The distance within which a target links the nearest detonator.
const LINK_DISTANCE: i32 = 800;
/// The animation state the detonator starts its countdown in.
const COUNTDOWN_ANIMATION: AnimationIndex = AnimationIndex(2);

/// The detonator's local state: where the glow is, which the first drawn frame sets (zero until
/// then).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detonator {
    /// Words 0 to 2.
    pub stand_point: Vec3,
}

impl KindState for Detonator {}

/// The detonator's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetonatorData {
    /// `D_80800798_chtntdetonator`: the fuse's loop sound.
    pub fuse_loop: SoundScriptRef,
    /// `D_808006F0_chtntdetonator`: the blast's sound.
    pub blast_sound: SoundScriptRef,
    /// `D_80800704_chtntdetonator`: the particles of the sparks.
    pub sparks: ParticleScriptRef,
    /// `D_80800754_chtntdetonator`: the particles of the smoke.
    pub smoke: ParticleScriptRef,
    /// `D_80800790_chtntdetonator`: the node camera of each variant of the blockage.
    pub blockage_shots: [i16; 4],
}

/// The detonator's entry for the registry.
pub fn entry<W: TntServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(231, 0x808006A8),
        info: info::<W>,
    }
}

/// The detonator's descriptor: the hooks of this module.
#[doc(alias = "chtntdetonator_entrypoint_0")]
pub fn info<W: TntServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the detonator is half as big as placed, lit by the map and solid.
#[doc(alias = "func_8080000C_chtntdetonator")]
pub fn first_update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * 0.5);
    world.set_tint_from_ambient(actor);
    world.set_prop_flag(actor);
}

/// A frame: the fuse's sound; waiting, the detonator notices the player; counting down, the
/// glow's frame advances, and when the animation has stopped the detonator blasts, tells its
/// target and goes.
#[doc(alias = "func_80800054_chtntdetonator")]
pub fn update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    fuse_sound(world, actor);
    match world.actors().get(actor).territory.kind_state() {
        WAITING => notice_player(world, actor),
        COUNTING_DOWN => {
            let delta = world.frame_delta();
            let this = world.actors_mut().get_mut(actor);
            this.target_pitch += delta * GLOW_RATE;
            if GLOW_FRAMES <= this.target_pitch {
                this.target_pitch = 0.0;
            }
            if world.is_stopped(actor) {
                blast(world, actor);
                if let Some(partner) = world.actors().get(actor).partner {
                    let target = world.actor_of_marker(partner);
                    send_message(world, target, Message::TARGET_DETONATE, 0);
                }
                world.mark_for_deletion(actor);
            }
        }
        _ => {}
    }
}

/// Draws the detonator; on a frame it is drawn, its stand point is the bone's, and counting down
/// it has a glowing billboard there.
#[doc(alias = "func_80800148_chtntdetonator")]
pub fn draw<W: TntServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.draw_standard(actor, list);
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    let stand_point = world.bone_position(STAND_BONE);
    local_mut::<W, Detonator>(world, actor).stand_point = stand_point;
    let (counting, glow_frame) = {
        let this = world.actors().get(actor);
        (
            this.territory.kind_state() == COUNTING_DOWN,
            this.target_pitch,
        )
    };
    if counting {
        let frame = truncate_to_i32(glow_frame) as u32;
        let sprite = world.sprite_asset(GLOW_SPRITE);
        let size = Vec3::new(GLOW_SIZE, GLOW_SIZE, GLOW_SIZE);
        world.set_sprite_combine_mode(GLOW_MODE);
        world.set_keep_small(GLOW_KEEP_SMALL);
        world.draw_billboard(list, sprite, frame, false, &stand_point, &size);
    }
}

/// Tells the player that the detonator is within reach: the player is the Detonator, within the
/// notice distance of the stand point on the ground and between a little below and above it.
#[doc(alias = "func_8080021C_chtntdetonator")]
pub fn notice_player<W: TntServices>(world: &mut W, actor: ActorIndex) {
    if world.framework().player_sense.transformation() != DETONATOR_TRANSFORMATION {
        return;
    }
    let stand_point = stand_point_of(world, actor);
    if is_zero(&stand_point) {
        return;
    }
    let player = world.framework().player_sense.position();
    if distance_squared_xz(&stand_point, &player) < NOTICE_DISTANCE_SQUARED
        && player.y < stand_point.y + NOTICE_ABOVE
        && stand_point.y + NOTICE_BELOW < player.y
    {
        let marker = world.actors().get(actor).marker;
        world.send_main_player_interrupt_from(DETONATOR_NEAR, marker);
    }
}

/// The blast: the explosion above the detonator, the debris, the sound, the shake and the rumble.
#[doc(alias = "func_808002D8_chtntdetonator")]
pub fn blast<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let mut point = Vec3::ZERO;
    copy(&mut point, &position);
    point.y += BLAST_RISE;
    let explosion = world.explosion_script();
    world.create_from_script(&point, None, BLAST_SCALE, 1, explosion);
    debris_bursts(world, actor);
    let sound = world.content().interactables.tnt_detonator.blast_sound;
    world.play_sound_script(&position, sound);
    world.start_shake_at(ShakeAxis(0), SHAKE.0, SHAKE.1, &position);
    world.start_rumble(RUMBLE.0, RUMBLE.1, RUMBLE.2);
}

/// The smoke and then the sparks of the blast, at the detonator's position and scale.
#[doc(alias = "func_808003C0_chtntdetonator")]
#[doc(alias = "func_80800380_chtntdetonator")]
pub fn debris_bursts<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    let data = &world.content().interactables.tnt_detonator;
    let (smoke, sparks) = (data.smoke, data.sparks);
    world.create_from_script(&position, None, scale, SMOKE_COUNT, smoke);
    world.create_from_script(&position, None, scale, SPARKS_COUNT, sparks);
}

/// The messages: the player's `TARGET_DETONATE` starts the countdown with the camera on the
/// target, and `TARGET_STAND_POINT` answers where the player stands to set the charge.
///
/// # Panics
///
/// For `TARGET_DETONATE` without a partner.
#[doc(alias = "func_80800400_chtntdetonator")]
pub fn on_message<W: TntServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TARGET_DETONATE => {
            let partner = world
                .actors()
                .get(actor)
                .partner
                .expect("a detonator that is set off has a target");
            let target = world.actor_of_marker(partner);
            let (id, variant) = {
                let target = world.actors().get(target);
                (
                    target.ids.actor_id(),
                    target.behaviour.placement_value() as i32 - FIRST_BLOCKAGE_VARIANT,
                )
            };
            let shot = match id {
                BLOCKAGE => i32::from(
                    world.content().interactables.tnt_detonator.blockage_shots[variant as usize],
                ),
                HUT => HUT_SHOT,
                MINE_CELL_DOOR => MINE_CELL_DOOR_SHOT,
                _ => NO_SHOT,
            };
            if shot != NO_SHOT {
                let mut tracked = None;
                if id == BLOCKAGE && variant == FOLLOWED_VARIANT {
                    tracked = world
                        .first_of_id(THIRD_BLOCKAGE_VIEW)
                        .and_then(|view| world.actors().get(view).marker);
                }
                let marker = world.actors().get(actor).marker;
                world.enter_pod_with_node_camera(marker, tracked, shot, SHOT_OPTIONS);
            }
            world.play_animation(actor, COUNTDOWN_ANIMATION);
            world.reset_activity_radius(actor, true);
        }
        Message::TARGET_STAND_POINT => {
            let stand_point = stand_point_of(world, actor);
            let point = if is_zero(&stand_point) {
                world.actors().get(actor).position
            } else {
                stand_point
            };
            world.replies_mut().set_vector(&point);
        }
        _ => return 0,
    }
    1
}

/// The fuse's loop sound plays, at the stand point, while the countdown runs, and stops when the
/// source is left over.
#[doc(alias = "func_80800588_chtntdetonator")]
pub fn fuse_sound<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let (counting, has_source) = {
        let this = world.actors().get(actor);
        (
            this.territory.kind_state() == COUNTING_DOWN,
            this.loop_sound.is_some(),
        )
    };
    if counting || has_source {
        let stand_point = stand_point_of(world, actor);
        let sound = world.content().interactables.tnt_detonator.fuse_loop;
        world.update_loop_sound(actor, &stand_point, counting, sound);
    }
}

/// Where the glow is (zero before the first drawn frame).
fn stand_point_of<W: TntServices>(world: &mut W, actor: ActorIndex) -> Vec3 {
    local_mut::<W, Detonator>(world, actor).stand_point
}

/// The marker of the actor's partner, which the original reads through a null pointer where it has
/// none.
///
/// # Panics
///
/// Without a partner.
fn partner_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .partner
        .expect("a target that is linked has a detonator for a partner")
}

/// What a target does when it is activated: with its flag set it is gone and takes the nearest
/// detonator with it; otherwise it makes the nearest detonator (within the link distance, and not
/// exactly on it) its own. Answers whether the target stays.
///
/// # Panics
///
/// If a detonator is expected and the target has no partner.
#[doc(alias = "chtntdetonator_entrypoint_1")]
pub fn link_target<W: TntServices>(world: &mut W, target: ActorIndex, flag: GameFlag) -> bool {
    if world.progress_flag(flag) {
        if target_nearest(
            world.framework_mut(),
            target,
            Some(DETONATOR),
            LINK_DISTANCE,
        ) != -1
        {
            let partner = partner_of(world, target);
            world.mark_marker_for_deletion(partner);
        }
        world.mark_for_deletion(target);
        false
    } else {
        if target_nearest(
            world.framework_mut(),
            target,
            Some(DETONATOR),
            LINK_DISTANCE,
        ) != 0
        {
            let partner = partner_of(world, target);
            let detonator = world.actor_of_marker(partner);
            let marker = world.actors().get(target).marker;
            world.actors_mut().get_mut(detonator).partner = marker;
        }
        true
    }
}
