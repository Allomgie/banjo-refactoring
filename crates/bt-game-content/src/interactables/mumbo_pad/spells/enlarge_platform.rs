//! The platform that Mumbo's Enlarge spell makes bigger (TU `ch/swampplatform.c`, overlay
//! `chswampplatform`, 6 functions): the Mumbo pad of Witchyworld's swamp casts, and up to five
//! platforms of one kind (actor id 0x28E) grow together, shown with sparkles and a camera shot.
//!
//! The platform is a state machine over the territory's state number: 0 waits, 1 waits for the
//! spell (flag [`GameFlag::MUMBO_SPELL_ASKED`]) and starts it, 2 and 3 fade the sparkles in, 4
//! shrinks and then grows the platforms, 5 fades the sparkles out, 6 ends the spell, 7 is the
//! enlarged platform that stays.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chswampplatform` | [`first_update`] |
//! | `func_808000BC_chswampplatform` | [`update`] |
//! | `func_8080061C_chswampplatform` | [`draw`] |
//! | `func_808007A4_chswampplatform` | [`on_message`] |
//! | `func_80800804_chswampplatform` | [`feed_effect`] |
//! | `chswampplatform_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`SpellServices`](super::SpellServices)); the effect handed to its functions is the one in the actor's data
//!   block 1.
//! - **\[A\]** [`feed_effect`] divides 50 by the number of platforms found, and with none the
//!   original stops on the integer division; so does the port.
//! - **\[A\]** The draw reads the home of every platform in the list; a platform that has
//!   not had its first update has no block, and the port stops where the original reads zero.

use super::{SpellWorld, has_effect, spell_sprite, with_effect};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::color::IntRgb;
use bt_core::math::scalar::abs_f32;
use bt_core::math::trig::cos_degrees;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::actors_of_id;
use bt_game_core::actors::framework::markers::set_draw_layer;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::mumbo_magic::effect::TintStrength;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;

/// The platform's actor id.
pub const SWAMP_PLATFORM: ActorId = ActorId(0x28E);
/// The overlay `chswampplatform`'s place in the overlay table, and where the descriptor lies in
/// it (`D_808009F8_chswampplatform`).
const OVERLAY: u16 = 575;
const DESCRIPTOR: u32 = 0x8080_09F8;

/// The pad whose spell this is (the swamp's Enlarge), which is also the message's argument.
const PAD: u8 = 8;
/// The flag that says the platforms are enlarged for good (`0x160`).
const ENLARGED: GameFlag = GameFlag(0x160);
/// The most platforms the spell works on.
const MAX_PLATFORMS: usize = 5;
/// How many sparkles the effect has: they are shared out among the platforms.
const SPARKLES: i32 = 0x32;

/// The states.
const WAITING: u32 = 1;
const FADING_IN: u32 = 2;
const STEADY: u32 = 3;
const GROWING: u32 = 4;
const FADING_OUT: u32 = 5;
const ENDING: u32 = 6;

/// The platform's scale when it is not enlarged, and when it is.
const SMALL_SCALE: f32 = 2.0;
const ENLARGED_SCALE: f32 = 7.0;

/// The effect's start: the strength of its tint, its scale and how long it fades in.
const TINT_STRENGTH: TintStrength = TintStrength(0x7D);
const EFFECT_SCALE: f32 = 0.65;
const FADE_IN_SECONDS: f32 = 3.0;
/// The seconds the effect is held, kept steady and faded out in.
const HOLD_SECONDS: f32 = 4.0;
const SPARKLES_SECONDS: f32 = 4.0;
const FADE_OUT_SECONDS: f32 = 3.0;
/// The seconds in which the sparkles of the second state have spawned.
const SPAWN_SECONDS: f32 = 2.0;
/// The shot of the camera: the node and the pod's options.
const SHOT_NODE: i32 = 10;
const SHOT_FLAGS: PodFlags = PodFlags(0x210);
/// The draw layer the platforms are in while the spell runs, and afterwards.
const SPELL_LAYER: DrawLayer = DrawLayer(2);
const NORMAL_LAYER: DrawLayer = DrawLayer(0);

/// Seconds left of the effect at which the platforms start to grow, and the angles (in
/// degrees) of the cosines that shape the two halves of the swing.
const SWING_AT: f32 = 2.0;
const HALF: f32 = 0.5;
const QUARTER_TURN: f32 = 90.0;
const FULL_TURN: f32 = 360.0;
/// The factors of the swing.
const SHRINK_FACTOR: f32 = 5.0;
const WOBBLE_FACTORS: [f32; 3] = [1.5, 2.5, 2.0];
const GROWN_OFFSET: f32 = 2.5;

/// The platform's local block: where it stands (words 0 to 2), the extra scale of the swing (4 to
/// 6) and the largest size the sparkles have been fed with (7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwampPlatform {
    /// Words 0 to 2: the platform's position when it was made.
    pub home: Vec3,
    /// Words 4 to 6: the extra scale along each axis, 1 at rest.
    pub extra_scale: Vec3,
    /// Word 7: the largest size the sparkles have been fed with so far.
    pub largest_size: f32,
}

impl KindState for SwampPlatform {}

/// The platform's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwampPlatformData {
    /// `D_808009D0_chswampplatform`: the sound of the shrinking.
    pub shrink_sound: SoundScriptRef,
    /// `D_808009E4_chswampplatform`: the sound of the growing.
    pub grow_sound: SoundScriptRef,
}

/// The platform's entry for the registry.
pub fn entry<W: SpellWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The platform's descriptor: the hooks of this module.
#[doc(alias = "chswampplatform_entrypoint_0")]
pub fn info<W: SpellWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the platform is enlarged for good when the spell has been cast, otherwise
/// it is small, and starts its first animation unless a platform with a lower placement number
/// exists; its position is its home, its extra scale 1, its latches clear.
#[doc(alias = "func_80800000_chswampplatform")]
pub fn first_update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let scale = if world.progress_flag(ENLARGED) {
        ENLARGED_SCALE
    } else {
        let placement = world.actors().get(actor).ids.placement();
        if world.count_props_with_id_below(i32::from(SWAMP_PLATFORM.0), placement) == 0 {
            world.start_animation(actor, AnimationIndex(0));
        }
        SMALL_SCALE
    };
    let this = world.actors_mut().get_mut(actor);
    this.scale = scale;
    let position = this.position;
    this.lifecycle.set_kind_latch(false);
    this.lifecycle.set_kind_latch_2(false);
    let platform = local_mut::<W, SwampPlatform>(world, actor);
    platform.home = position;
    platform.extra_scale = Vec3::new(1.0, 1.0, 1.0);
    platform.largest_size = 0.0;
}

/// A frame, by the state: the spell is started when it is asked for, the sparkles fade in, the
/// platforms shrink and grow, the sparkles fade out, and the spell ends with the platforms
/// enlarged for good.
#[doc(alias = "func_808000BC_chswampplatform")]
pub fn update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        0 | 7 => world.actors_mut().get_mut(actor).set_active(false),
        WAITING => {
            if world.progress_flag(GameFlag::MUMBO_SPELL_ASKED) {
                start_spell(world, actor);
            }
        }
        FADING_IN => {
            feed_and_update(world, actor);
            if with_effect(world, actor, |world, effect| {
                world.magic_is_finished(effect)
            }) {
                with_effect(world, actor, |world, effect| {
                    world.begin_magic_held(effect, HOLD_SECONDS);
                });
                world.start_animation(actor, AnimationIndex(3));
            }
        }
        STEADY => {
            feed_and_update(world, actor);
            with_effect(world, actor, |world, effect| {
                world.fade_in_magic_effect(effect, SPAWN_SECONDS);
            });
            if with_effect(world, actor, |world, effect| {
                world.magic_is_finished(effect)
            }) {
                with_effect(world, actor, |world, effect| {
                    world.begin_magic_steady(effect, SPARKLES_SECONDS);
                });
                world.start_animation(actor, AnimationIndex(4));
            }
        }
        GROWING => {
            swing(world, actor);
            feed_and_update(world, actor);
            if with_effect(world, actor, |world, effect| {
                world.magic_is_finished(effect)
            }) {
                world.queue_glowbo_reward();
                world.start_animation(actor, AnimationIndex(5));
                with_effect(world, actor, |world, effect| {
                    world.begin_magic_fade_out(effect, FADE_OUT_SECONDS);
                });
            }
        }
        FADING_OUT => {
            feed_and_update(world, actor);
            if with_effect(world, actor, |world, effect| {
                world.magic_is_finished(effect)
            }) {
                world.start_animation(actor, AnimationIndex(6));
            }
        }
        ENDING => {
            world.free_magic_effect(actor, 1);
            world.clear_progress_flag(GameFlag::MUMBO_SPELL_ASKED);
            world.set_progress_flag(GameFlag::MUMBO_SPELL_DONE);
            set_draw_layer(world.framework_mut(), actor, NORMAL_LAYER);
            world.set_progress_flag(ENLARGED);
            world.start_animation(actor, AnimationIndex(7));
        }
        _ => {}
    }
}

/// The spell starts: the effect is made, reset and set up, the camera looks at the platforms, and
/// the platform fades its sparkles in.
fn start_spell<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let sprite = spell_sprite(world, PAD);
    world.create_magic_effect(actor, 1, SPARKLES, sprite);
    with_effect(world, actor, |world, effect| {
        world.reset_magic_effect(effect)
    });
    with_effect(world, actor, |world, effect| {
        world.set_magic_tint(effect, TINT_STRENGTH, &IntRgb::default());
    });
    with_effect(world, actor, |world, effect| {
        world.set_magic_scale(effect, EFFECT_SCALE);
    });
    with_effect(world, actor, |world, effect| {
        world.begin_magic_fade_in(effect, FADE_IN_SECONDS);
    });
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_node_camera(marker, None, SHOT_NODE, SHOT_FLAGS);
    world.start_animation(actor, AnimationIndex(2));
    set_draw_layer(world.framework_mut(), actor, SPELL_LAYER);
}

/// Feeds the sparkles to the platforms and runs the effect a frame.
fn feed_and_update<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    feed_effect(world, actor);
    with_effect(world, actor, |world, effect| {
        world.update_magic_effect(effect)
    });
}

/// The swing of the platforms: the sparkles' time left shapes the scale and the extra scale of the
/// platform, first the shrinking (until two seconds are left) and then the growing, with the
/// sound of each played once.
fn swing<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let left = with_effect(world, actor, |world, effect| world.magic_time_left(effect));
    let position = world.actors().get(actor).position;
    if SWING_AT < left {
        if !world.actors().get(actor).lifecycle.kind_latch() {
            let sound = world.content().interactables.swamp_platform.shrink_sound;
            world.play_one_shot(actor, Some(&position), sound);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
        }
        let left = with_effect(world, actor, |world, effect| world.magic_time_left(effect));
        let cosine = cos_degrees((left - SWING_AT) * HALF * QUARTER_TURN);
        let extra = (cosine + cosine) + 1.0;
        let this = world.actors_mut().get_mut(actor);
        this.timer = cosine;
        this.scale = (cosine * SHRINK_FACTOR) * HALF + SMALL_SCALE;
        local_mut::<W, SwampPlatform>(world, actor).extra_scale = Vec3::new(extra, extra, extra);
    } else {
        if !world.actors().get(actor).lifecycle.kind_latch_2() {
            let sound = world.content().interactables.swamp_platform.grow_sound;
            world.play_one_shot(actor, Some(&position), sound);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch_2(true);
        }
        let left = with_effect(world, actor, |world, effect| world.magic_time_left(effect));
        let cosine = cos_degrees(left * HALF * QUARTER_TURN);
        let grown = 1.0 - cosine;
        let this = world.actors_mut().get_mut(actor);
        this.timer = grown;
        let remaining = 1.0 - grown;
        this.scale = ((remaining * SHRINK_FACTOR) * HALF + SMALL_SCALE) + GROWN_OFFSET;
        let wobble = |factor: f32| {
            let angle = (grown * factor) * FULL_TURN;
            abs_f32(cos_degrees(angle)) * (grown + grown) + 1.0
        };
        let x = wobble(WOBBLE_FACTORS[0]);
        let y = wobble(WOBBLE_FACTORS[1]);
        let z = wobble(WOBBLE_FACTORS[2]);
        local_mut::<W, SwampPlatform>(world, actor).extra_scale = Vec3::new(x, y, z);
    }
}

/// Draws the platform: while the spell runs, every platform (up to five) is lowered by half its
/// height, scaled by the swing and drawn, and the sparkles are drawn with the screen tint;
/// otherwise the platform is lowered by half its height and drawn.
#[doc(alias = "func_8080061C_chswampplatform")]
pub fn draw<W: SpellWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.progress_flag(GameFlag::MUMBO_SPELL_ASKED) {
        if !has_effect(world, actor) {
            return;
        }
        let platforms = actors_of_id(
            world.framework(),
            i32::from(SWAMP_PLATFORM.0),
            MAX_PLATFORMS,
        );
        with_effect(world, actor, |world, effect| {
            world.apply_magic_tint(effect, list)
        });
        for platform in platforms {
            let height = world.scaled_model_height(platform);
            let home_y = local::<W, SwampPlatform>(world, platform).home.y;
            world.actors_mut().get_mut(platform).position.y = home_y - height * HALF;
            let extra = local::<W, SwampPlatform>(world, actor).extra_scale;
            if extra.x != 0.0 && extra.y != 0.0 && extra.z != 0.0 {
                world.set_extra_scale(extra.x, extra.y, extra.z);
            }
            let scale = world.actors().get(actor).scale;
            world.actors_mut().get_mut(platform).scale = scale;
            world.standard_draw(platform, list);
        }
        with_effect(world, actor, |world, effect| {
            world.draw_magic_effect(effect, list)
        });
    } else {
        let height = world.scaled_model_height(actor);
        let home_y = local::<W, SwampPlatform>(world, actor).home.y;
        world.actors_mut().get_mut(actor).position.y = home_y - height * HALF;
        world.standard_draw(actor, list);
    }
}

/// The messages: the pad's spell cast for the platform's pad starts the platform's spell when it
/// waits; the answer is 1 for the spell's message and 0 for the others.
#[doc(alias = "func_808007A4_chswampplatform")]
pub fn on_message<W: SpellWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::MUMBO_SPELL {
        return 0;
    }
    if argument == i32::from(PAD) && world.actors().get(actor).territory.kind_state() == 0 {
        world.start_animation(actor, AnimationIndex(1));
        world.actors_mut().get_mut(actor).set_active(true);
    }
    1
}

/// Feeds the sparkles of the effect to the platforms: each of the (up to five) platforms gets its
/// share of the 50 sparkles, around the centre of its model, in a sphere as large as the largest
/// the swing has been (the radius of the model times the largest extra scale).
///
/// # Panics
///
/// With no platform: the original divides 50 by their number.
#[doc(alias = "func_80800804_chswampplatform")]
pub fn feed_effect<W: SpellWorld>(world: &mut W, actor: ActorIndex) {
    let radius = world.scaled_model_radius(actor);
    let (extra, largest_so_far) = {
        let platform = local::<W, SwampPlatform>(world, actor);
        (platform.extra_scale, platform.largest_size)
    };
    let largest = extra.x.max(extra.y).max(extra.z);
    let mut size = largest * radius;
    let platforms = actors_of_id(
        world.framework(),
        i32::from(SWAMP_PLATFORM.0),
        MAX_PLATFORMS,
    );
    let count = platforms.len() as i32;
    let step = SPARKLES / count;
    if largest_so_far < size {
        local_mut::<W, SwampPlatform>(world, actor).largest_size = size;
    } else {
        size = largest_so_far;
    }
    let (mut first, mut last) = (0, step);
    for platform in platforms {
        let centre = world.model_centre(platform);
        with_effect(world, actor, |world, effect| {
            world.update_magic_sphere(effect, size, first, last, &centre, None, None);
        });
        first += step;
        last += step;
    }
}
