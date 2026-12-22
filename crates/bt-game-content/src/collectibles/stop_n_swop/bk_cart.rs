//! The BK cart (`overlays/ch/bkcart.c`, overlay `chbkcart`, 4 functions): a cartridge creature that holds the ice key
//! or one of the eggs (the variants 50 to 52 of the placement). It introduces itself once, runs from the player along
//! its route, staggers when it is struck and, hit by a shot, falls apart: it throws its item through the bounce kit.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbkcart_entrypoint_0` | [`bk_cart_entry`], [`bk_cart_info`] |
//! | `func_80800000_chbkcart` | [`first_update`] |
//! | `func_80800130_chbkcart` | [`update`] |
//! | `func_808004DC_chbkcart` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The cart's words** are views of the actor's own fields: the variant is the behaviour's placement value
//!   (50 the ice key, 51 the blue egg, 52 the pink egg); the introduction was shown is the behaviour's talk latch
//!   (+0x74 bit 30, `introduced`); a halted cart (+0x78 bit 2, the presentation's bit 2) neither runs nor reacts
//!   to hits.
//! - **The cart's block** (+0x18) keeps the speed in word 3 and, as floats, the route's last block in word 4 and the
//!   speed it accelerates to in word 5 ([`BkCart`]); the move steps see them with the words they share
//!   (\[D\] the words of the move steps' motion).
//! - **\[A\]** A variant past 52 has no item: the original throws what the last variable held; the port stops.
//! - **\[D\]** The shot reuses the original's variable for the spawned remnant: the deferred message, the
//!   collision switch and the sound belong to it.

use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::approach;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::route::{Headings, SteerBlock, SteerOptions};
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::squared_distance_to_player;
use bt_game_core::actors::framework::{KindBlock, KindEntry};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::physics::steps::{Motion, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;

use crate::collectibles::glowbo::shared::RouteBlock;
use crate::collectibles::jiggy::shared::{follow_path_hook, standard_draw_hook};
use crate::collectibles::pickups::shared::kind_entry;
use crate::collectibles::stop_n_swop::{StopNSwopServices, before_terminator};
use crate::kind::{KindState, block, block_mut, local_mut};

/// The actor id of the cart.
pub const BK_CART: ActorId = ActorId(0x51A);

/// The overlay `chbkcart`'s place in the overlay table, and where the descriptor lies (`D_80800880_chbkcart`).
const OVERLAY: u16 = 624;
const DESCRIPTOR: u32 = 0x8080_0880;

/// The animations (the kind state) of the cart.
const INTRODUCE: u32 = 1;
const RUN: u32 = 2;
const STAGGER: u32 = 3;
const FALL_APART: u32 = 4;

/// The first variant and the actor ids of what the cart throws.
const FIRST_VARIANT: u32 = 50;
const ICE_KEY_ACTOR: ActorId = ActorId(0x513);
const EGG_ACTOR: ActorId = ActorId(0x517);
/// The models of the blue and the pink egg.
const BLUE_EGG_MODEL: u16 = 0x975;
const PINK_EGG_MODEL: u16 = 0x974;

/// The rows of the bounce kit: the remnant of a shot cart, the ice key and the egg.
const SHOT_ROW: usize = 0x13;
const KEY_ROW: usize = 0x14;
const EGG_ROW: usize = 0x12;

/// The flags: the cart has introduced itself, and the items the variants wait for (the ice key's, the blue egg's
/// and the pink egg's, each two).
const INTRODUCED_FLAG: GameFlag = GameFlag(0x342);
const KEY_FLAG: GameFlag = GameFlag(0x3E2);
const BLUE_FLAGS: [GameFlag; 2] = [GameFlag(0x3E3), GameFlag(0x3E4)];
const PINK_FLAGS: [GameFlag; 2] = [GameFlag(0x3E5), GameFlag(0x3E6)];

/// The cart's introduction: the line, its options and the camera's argument.
const LINE: u32 = 0x154B;
const LINE_OPTIONS: u32 = 0xF;
const LINE_ARGUMENT: i16 = 0x6F;
/// How near the player must be for the introduction.
const INTRODUCE_RADIUS: i32 = 0x258;

/// The route's steering: the options, the distance and the squared distance within which the cart flees.
const STEER_OPTIONS: SteerOptions = SteerOptions(0x4803);
const STEER_DISTANCE: f32 = 200.0;
const FLEE_DISTANCE_SQUARED: f32 = 1_000_000.0;
/// The move words of the run.
const RUN_STEPS: MoveSteps = MoveSteps(0x30_5425);

/// The sounds, as the sound words and the packed distances the original passes.
const STEP_SOUND: i32 = 0xBFCF_A447_u32 as i32;
const HIT_SOUND: i32 = 0x7FFB_5C16;
const STAGGER_SOUND: i32 = 0xBFD7_7447_u32 as i32;
const SOUND_DISTANCES: i32 = 0x04B0_00FA;

/// The cart's local state (the block at +0x18).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BkCart {
    /// +0x24: the speed.
    pub speed: f32,
    /// +0x28: the route's last block, kept as a float.
    pub node: f32,
    /// +0x2C: the speed the cart accelerates to.
    pub top_speed: f32,
}

impl KindState for BkCart {}

impl BkCart {
    /// The move steps' motion, with the words of the cart where the steps' words lie.
    fn as_motion(&self) -> Motion {
        Motion {
            anchor: Vec3::default(),
            speed: self.speed,
            velocity: Vec3 {
                x: self.node,
                y: self.top_speed,
                z: 0.0,
            },
            vertical: 0.0,
        }
    }

    /// Takes back the words the steps have changed.
    fn take_motion(&mut self, motion: &Motion) {
        self.speed = motion.speed;
        self.node = motion.velocity.x;
        self.top_speed = motion.velocity.y;
    }

    /// The route's last block, the float's whole part.
    fn block(&self) -> SteerBlock {
        SteerBlock(truncate_to_i32(self.node) as u16)
    }
}

/// The ROM content of the cart's overlay.
#[derive(Clone, Debug, PartialEq)]
pub struct BkCartData {
    /// The curve from the animation's time to the speed's scale (`D_80800828_chbkcart`, six points).
    pub speed_curve: [CurvePoint; 6],
    /// The times of the step sound (`D_80800858_chbkcart`, with its terminator).
    pub step_window: [f32; 3],
    /// How the animation's duration follows the speed (`D_80800864_chbkcart`).
    pub movement: SpeedDuration,
    /// The framing of the dialog camera (`D_80800870_chbkcart`).
    pub camera: [f32; 4],
}

impl Default for BkCartData {
    fn default() -> Self {
        BkCartData {
            speed_curve: [CurvePoint::default(); 6],
            step_window: [0.0; 3],
            movement: SpeedDuration {
                base: 0.0,
                per_unit: 0.0,
                minimum: 0.0,
            },
            camera: [0.0; 4],
        }
    }
}

/// Block 0, the route's steering result, made with the actor.
fn route_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(RouteBlock::default());
    block
}

/// The cart's variant, 50 to 52 for the cart's items.
fn variant<W: StopNSwopServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).behaviour.placement_value()
}

/// Whether the cart has introduced itself (the behaviour's talk latch).
fn introduced<W: StopNSwopServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.talk_latched()
}

/// Whether the cart is halted (the presentation's bit 2).
fn halted<W: StopNSwopServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).presentation.presentation_bit_2()
}

/// Whether the cart's item has been had: the key by its count or flag, the eggs by their two flags.
fn item_had<W: StopNSwopServices>(world: &mut W, variant: u32) -> bool {
    match variant {
        FIRST_VARIANT => world.item_count(ItemId::ICE_KEY.0) != 0 || world.flag_is_set(KEY_FLAG),
        51 => world.flag_is_set(BLUE_FLAGS[0]) || world.flag_is_set(BLUE_FLAGS[1]),
        52 => world.flag_is_set(PINK_FLAGS[0]) || world.flag_is_set(PINK_FLAGS[1]),
        _ => false,
    }
}

/// `func_80800000_chbkcart`: the first update: a cart whose item has been had is deleted; else it takes its route
/// and starts its animation (the run once it has introduced itself, else the introduction).
///
/// # Panics
///
/// If the cart has no marker where it must be deleted.
#[doc(alias = "func_80800000_chbkcart")]
pub fn first_update<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    let variant = variant(world, actor);
    if item_had(world, variant) {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("bk cart: the cart has a marker");
        world.mark_marker_for_deletion(marker);
        return;
    }
    block_mut::<_, RouteBlock>(world, actor, 0).0.reset();
    let introduced = world.flag_is_set(INTRODUCED_FLAG);
    world.play_animation(
        actor,
        AnimationIndex(if introduced { RUN } else { INTRODUCE }),
    );
}

/// `func_80800130_chbkcart`: the update. State 1, the introduction: the first time the player is near, the cart
/// speaks, and it turns to the player; once the flag says it has introduced itself it runs. State 2, the run (unless
/// halted): on the turn frames the cart flees from the player when the player is in its territory or within 1000
/// units, else it turns at random; it steers, turns, accelerates (400 within 1500 units of the player, else 150), moves by
/// the curve of its animation and makes its step sound. States 3 and 4 play their sounds; the stagger returns to the run,
/// the fall ends in the fade.
///
/// # Panics
///
/// As the services do.
#[doc(alias = "func_80800130_chbkcart")]
pub fn update<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        INTRODUCE => {
            let position = world.actors().get(actor).position;
            if world
                .framework()
                .player_sense
                .noticeable_player_within_circle(&position, INTRODUCE_RADIUS)
                && !introduced(world, actor)
            {
                let marker = world.actors().get(actor).marker;
                world.start_talk(marker, LINE, LINE_OPTIONS, Some(&position), LINE_ARGUMENT);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .behaviour
                    .set_talk_latched(true);
            }
            world.turn_yaw_to_player_or_camera(actor);
            if world.flag_is_set(INTRODUCED_FLAG) {
                world.play_animation(actor, AnimationIndex(RUN));
            }
        }
        RUN => {
            if !halted(world, actor) {
                run(world, actor);
            }
        }
        STAGGER => {
            let position = world.actors().get(actor).position;
            if world.animation_passed(actor, 0.58) {
                world.play_packed_positional_sound(STAGGER_SOUND, &position, SOUND_DISTANCES);
            } else if world.animation_stopped(actor) {
                world.play_animation(actor, AnimationIndex(RUN));
            }
        }
        FALL_APART => {
            let position = world.actors().get(actor).position;
            if world.animation_passed(actor, 0.58) {
                world.play_packed_positional_sound(STAGGER_SOUND, &position, SOUND_DISTANCES);
            } else if world.animation_stopped(actor) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
            }
        }
        _ => {}
    }
}

/// The run of state 2.
fn run<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    if world.is_turn_frame(actor) {
        let squared = squared_distance_to_player(world.framework(), actor) as f32;
        let near = world.player_in_territory(actor) || squared < FLEE_DISTANCE_SQUARED;
        if near {
            let player = world.main_player();
            world.actors_mut().get_mut(actor).target_yaw =
                world.yaw_to_player_of(actor, player) - 180.0;
        } else {
            let node = local_mut::<_, BkCart>(world, actor).block();
            world.turn_randomly_unless_blocked(actor, node, 0x3F, 0.4, 0x14, 0x28);
        }
        let mut route = block::<_, RouteBlock>(world, actor, 0).0;
        let this = world.actors().get(actor);
        let headings = Headings {
            wanted: this.rotation.y,
            goal: this.target_yaw,
        };
        world.steer(
            actor,
            &mut route,
            headings,
            STEER_DISTANCE,
            STEER_OPTIONS,
            None,
        );
        block_mut::<_, RouteBlock>(world, actor, 0).0 = route;
        local_mut::<_, BkCart>(world, actor).node = f32::from(route.block.0);
    }
    let route = block::<_, RouteBlock>(world, actor, 0).0;
    let node = local_mut::<_, BkCart>(world, actor).block();
    world.turn_after_step(actor, &route.obstacle_position, node, 0.15, 8.0, 200.0);
    let position = world.actors().get(actor).position;
    let top_speed = if world
        .framework()
        .player_sense
        .player_within_circle(&position, 0x5DC)
    {
        400.0
    } else {
        150.0
    };
    let delta = world.frame_delta();
    let cart = local_mut::<_, BkCart>(world, actor);
    cart.top_speed = top_speed;
    cart.speed = approach(cart.speed, top_speed, delta * 300.0);
    let speed = cart.speed;
    let movement = world.content().collectibles.bk_cart.movement;
    world.set_duration_by_speed(actor, movement, speed);
    let time = world.animation_timer(actor);
    let scale = evaluate(&world.content().collectibles.bk_cart.speed_curve, time);
    let mut moved = local_mut::<_, BkCart>(world, actor).as_motion();
    world.move_actor_scaled(actor, &mut moved, RUN_STEPS, scale);
    local_mut::<_, BkCart>(world, actor).take_motion(&moved);
    let window = world.content().collectibles.bk_cart.step_window;
    if world
        .first_passed(actor, before_terminator(&window))
        .is_some()
    {
        let position = world.actors().get(actor).position;
        world.play_packed_positional_sound(STEP_SOUND, &position, SOUND_DISTANCES);
    }
}

/// `func_808004DC_chbkcart`: the message hook of the cart. A shot (unless halted): the fall apart animation and the
/// bounce's remnant, which gets a deferred message of 0, loses its collision and plays the hit sound at its place; 1. A
/// strike (unless halted): the stagger and the hit sound; 1. Activated: the cart takes its route; 1. After the loop: the
/// item flies off (see [`drop_item`]); 1. The dialog's end sets the flag of the introduction and starts the run; 1. The
/// dialog camera's aim: the cart's position and the framing scaled by the cart's scale; 3. Others are not handled.
///
/// # Panics
///
/// If the shot's bounce spawns no remnant, and as [`drop_item`].
#[doc(alias = "func_808004DC_chbkcart")]
pub fn on_message<W: StopNSwopServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            if !halted(world, actor) {
                world.play_animation(actor, AnimationIndex(FALL_APART));
                let player = world.main_player();
                let yaw = world.yaw_to_player_of(actor, player) + 210.0;
                world.set_bounce_yaw(yaw);
                let remnant = world
                    .start_bounce(SHOT_ROW, actor)
                    .expect("bk cart: the shot spawns a remnant");
                world.defer_message(remnant, 0);
                world.set_collidable(remnant, false);
                let position = world.actors().get(remnant).position;
                world.play_packed_positional_sound(HIT_SOUND, &position, SOUND_DISTANCES);
            }
            1
        }
        Message::STRUCK => {
            if !halted(world, actor) {
                world.play_animation(actor, AnimationIndex(STAGGER));
                let position = world.actors().get(actor).position;
                world.play_packed_positional_sound(HIT_SOUND, &position, SOUND_DISTANCES);
            }
            1
        }
        Message::ACTIVATED => {
            world.acquire_route(actor);
            1
        }
        Message::AFTER_LOOP => {
            drop_item(world, actor);
            1
        }
        Message::DIALOG_ENDED => {
            world.set_progress_flag(INTRODUCED_FLAG);
            world.play_animation(actor, AnimationIndex(RUN));
            1
        }
        Message::DIALOG_AIM_YOURSELF => {
            let this = world.actors().get(actor);
            let (position, scale) = (this.position, this.scale);
            world.set_shot_position(&position);
            let camera = world.content().collectibles.bk_cart.camera;
            world.set_shot_scaled(&camera, scale);
            3
        }
        _ => 0,
    }
}

/// The `AFTER_LOOP` branch of the message hook: throws the cart's item through the bounce kit with the yaw to the
/// player plus 150: the ice key (turned up and half the size) or the blue or the pink egg (the egg's model, the
/// cart's animation asset, the animation 1), collidable; the item.
///
/// # Panics
///
/// If the variant is not 50 to 52 (the original throws what the last variable held) or the bounce spawns no item.
#[doc(alias = "func_808004DC_chbkcart")]
pub fn drop_item<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) -> ActorIndex {
    let player = world.main_player();
    let yaw = world.yaw_to_player_of(actor, player) + 150.0;
    world.set_bounce_yaw(yaw);
    let position = world.actors().get(actor).position;
    let cart_animation = {
        let marker = world.actors().get(actor).marker;
        marker.map_or(0, |marker| world.markers().get(marker).animation)
    };
    let variant = variant(world, actor);
    let item = match variant.wrapping_sub(FIRST_VARIANT) {
        0 => {
            let item = world
                .spawn_bounce_as(KEY_ROW, &position, ICE_KEY_ACTOR)
                .expect("bk cart: the bounce spawns the item");
            let this = world.actors_mut().get_mut(item);
            this.rotation.x = 90.0;
            this.scale = 0.5;
            item
        }
        1 | 2 => {
            let item = world
                .spawn_bounce_as(EGG_ROW, &position, EGG_ACTOR)
                .expect("bk cart: the bounce spawns the item");
            let model = if variant == FIRST_VARIANT + 1 {
                BLUE_EGG_MODEL
            } else {
                PINK_EGG_MODEL
            };
            world.set_model(item, model, cart_animation);
            world.play_animation(item, AnimationIndex(1));
            item
        }
        _ => panic!("bk cart: variant {variant} has no item"),
    };
    world.set_collidable(item, true);
    item
}

/// The cart's descriptor entry's hooks.
pub fn bk_cart_info<W: StopNSwopServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: BK_CART,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(route_block), None],
        ..ActorInfo::default()
    }
}

/// `chbkcart_entrypoint_0`: the cart's entry of the family's list.
#[doc(alias = "chbkcart_entrypoint_0")]
pub fn bk_cart_entry<W: StopNSwopServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, bk_cart_info::<W>)
}

#[cfg(test)]
mod tests;
