//! Swappy: the swap pad that exists while the party is split (TU `ch/swappy.c`, overlay
//! `chswappy`, 8 functions). A split character that touches the pad is sent the swap interrupt,
//! and the pad waits for the interrupt that ends it; solo Banjo is kept out of the pad; the pad
//! sparkles. Its sparkle trail is also called by Jamjars's dummy.
//!
//! | Original | Rust |
//! |---|---|
//! | `chswappy_entrypoint_0` | [`sparkle_trail`] |
//! | `chswappy_entrypoint_1` | [`swappy_info`] |
//! | `func_80800000_chswappy` | [`first_update`] |
//! | `func_808000B0_chswappy` | [`enter_state`] |
//! | `func_80800108_chswappy` | [`update`] |
//! | `func_80800234_chswappy` | [`on_touched`] |
//! | `func_80800300_chswappy` | [`on_message`] |
//! | `func_808003DC_chswappy` | [`draw`] |
//!
//! The states (the pad's animations): 1 waits for a touch, 2 has been touched, 3 waits for the
//! player's return.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The enter function's argument.** `func_808000B0_chswappy` calls `start_animation`
//!   with no argument: the registers still hold the actor and the state, which is the animation.
//! - **The activity bits.** The update clears the pad's active bit (14) last and the draw sets it
//!   (and the drawn-this-frame bit, 12) again: the pad stays active only while it is drawn. The
//!   port keeps both stores in their hooks.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80105834`, `func_80108ED0`, `func_80107C2C`); the kind sets only its own hooks, as the
//!   other kinds of the content do.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::{self, Vec3};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    InterruptId, InterruptReply, PartyMode, PlayerSlot, TransformationId, TransformationMask,
};
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The overlay `chswappy`'s place in the overlay table.
const OVERLAY: u16 = 547;
/// Where the descriptor lies: `D_808006D4_chswappy`.
const DESCRIPTOR: u32 = 0x8080_06D4;
/// The actor id the kind is registered under.
const SWAPPY: ActorId = ActorId(0x158);

/// The party mode in which the pad exists: Banjo and Kazooie are split up.
const SPLIT_UP: PartyMode = PartyMode(2);
/// The scale of the pad against its placement.
const SCALE_FACTOR: f32 = 0.6;
/// The alphas of the pad that exists and of the one that does not.
const SHOWN_ALPHA: u32 = 255;
const HIDDEN_ALPHA: u32 = 0;
/// The pad's states.
const WAITING: u32 = 1;
const TOUCHED: u32 = 2;
const PLAYER_AWAY: u32 = 3;
/// The interrupts: the swap that a touch sends, and the one that ends the wait.
const SWAP: InterruptId = InterruptId(0x40);
const SWAP_ENDS: InterruptId = InterruptId(0x41);
/// Banjo alone is kept out of the pad when he is within this distance.
const KEEP_OUT_RANGE: f32 = 100.0;
/// The keep-out cylinder: its top, bottom and radius, and the mask.
const KEEP_OUT_TOP: f32 = 125.0;
const KEEP_OUT_BOTTOM: f32 = 0.0;
const KEEP_OUT_RADIUS: f32 = 40.0;
const KEEP_OUT_MASK: KeepOutMask = KeepOutMask(28);
/// The forms of the split characters (Banjo and Kazooie, apart).
const SPLIT_FORMS: TransformationMask = TransformationMask(0x600);
/// The placement value of a pad that is touched only by a character that stands on it.
const STANDING_VARIANT: u32 = 0x32;
/// The marker kind of a player's marker.
const PLAYER_MARKER_KIND: u32 = 0;
/// The radius of the pad's visibility sphere, and the squared distance within which it is drawn.
const VISIBLE_RADIUS: f32 = 300.0;
const DRAW_DISTANCE_SQUARED: f32 = 6_250_000.0;
/// The slots of the shared emitters of the sparkles: the touched pad's, and the first of three.
const TOUCHED_EMITTER: usize = 0x1D;
const FIRST_EMITTER: usize = 0x1E;
/// The asset of a touched pad's sparkles.
const TOUCHED_ASSET: u16 = 0x9DE;
/// The sparkles' range of choices of the three assets.
const SPARKLE_KINDS: i32 = 3;
/// The sparkles per frame, the yaw they spread around (from the pad towards the view), their
/// distance, the height they start below the pad, their lift and its range, and their scale.
const SPARKLES: u32 = 2;
const SPREAD: f32 = 90.0;
const SPARKLE_DISTANCE: f32 = 50.0;
const ORIGIN_DROP: f32 = 200.0;
const SPARKLE_LIFT: f32 = -30.0;
const SPARKLE_RISE: f32 = 100.0;
const SPARKLE_SCALE: f32 = 1.0;
/// What the message hook answers.
const HANDLED: i32 = 1;
const UNKNOWN: i32 = 0;

/// The pad's ROM content: the three assets of the sparkles, a table of halfwords
/// (`D_808006CC_chswappy`). Left unloaded (default) until the world loads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwappyData {
    /// The assets the sparkles of an untouched pad are chosen from.
    pub sparkle_assets: [u16; 3],
}

/// What Swappy asks of the world besides the actors, one method per original callee that
/// leaves the content. Each takes the signature of the port item it stands for.
pub trait SwappyServices {
    /// `func_800F8B88` (`Party::mode`): the party's mode.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_80101FDC` (`start_animation`): starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddieDll_entrypoint_4` (`reset_activity_radius`): resets the actor's activity radius
    /// to its kind's (`false`) or to everywhere (`true`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `_plsu_entrypoint_1` (`Players::slot_of`): the slot of the player of a form.
    fn slot_of(&mut self, who: TransformationId) -> PlayerSlot;
    /// `func_800F5A00` (`Player::position`): a player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `_sudeflect_entrypoint_1` (`keep_out_of_cylinder`): pushes what the mask selects out of a
    /// cylinder.
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `func_800F6BE4` (`Players::in_use`): whether the slot holds a player.
    fn player_in_use(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7B9C` (`send_interrupt`): sends a player an interrupt.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7CF4` (`send_interrupt_at`): sends a player an interrupt with a position.
    fn send_interrupt_at(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
    ) -> InterruptReply;
    /// `func_800F64A4` (`has_transformation_in`): whether the player is one of the forms.
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `func_800F55D0` (`Player::standing_on`): the marker the player stands on.
    fn standing_on(&mut self, player: PlayerSlot) -> Option<MarkerId>;
    /// `func_800E3E8C` (`sphere_is_visible`): whether a sphere is in the current view.
    fn sphere_is_visible(&mut self, centre: &Vec3, radius: f32) -> bool;
    /// `func_8010A73C` (`draw_nothing_with_model`): the draw that asks for the model and draws
    /// nothing.
    fn draw_nothing_with_model(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800E3980` (`View::position`): the current view's position.
    fn view_position(&mut self) -> Vec3;
    /// `func_800B5BE4` (`move_slot_emitter`): the particle emitter of a shared slot.
    fn slot_emitter(&mut self, slot: usize) -> EmitterId;
    /// `func_800BA3FC` (`Emitter::set_asset`): sets the asset of an emitter.
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8` (`run_script`) with the sparkles' script (`D_80800690_chswappy`, ROM
    /// content): runs it from a position towards a point.
    fn run_sparkle_script(&mut self, emitter: EmitterId, position: &Vec3, point: &Vec3, scale: f32);
    /// `func_800DC128` (`Rng::next_int_in`): an integer between two bounds.
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178` (`Rng::next_float_in`): a float between two bounds.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
}

/// What Swappy's functions need of the world.
pub trait SwappyBounds: ActorWorld + ContentWorld + SwappyServices {}

impl<W> SwappyBounds for W where W: ActorWorld + ContentWorld + SwappyServices {}

/// The descriptor of Swappy (`chswappy_entrypoint_1`).
#[doc(alias = "chswappy_entrypoint_1")]
pub fn swappy_info<W: SwappyBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kind of the module with the actor id it is registered under.
pub fn swappy_kinds<W: SwappyBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        SWAPPY,
        KindEntry {
            data: kind_data(OVERLAY, DESCRIPTOR),
            info: swappy_info::<W>,
        },
    )]
}

/// The player the pad waits for: the presentation's kind index.
fn player_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> PlayerSlot {
    PlayerSlot(world.actors().get(actor).presentation.kind_index() as i32)
}

/// Whether Banjo and Kazooie are split up.
fn is_split<W: SwappyBounds>(world: &mut W) -> bool {
    world.party_mode() == SPLIT_UP
}

/// The first update: the pad is scaled, and exists (shown, active, collidable) only while the
/// party is split up.
#[doc(alias = "func_80800000_chswappy")]
pub fn first_update<W: SwappyBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * SCALE_FACTOR);
    let exists = is_split(world);
    let this = world.actors_mut().get_mut(actor);
    this.set_alpha_and_stop_fade(if exists { SHOWN_ALPHA } else { HIDDEN_ALPHA });
    this.set_active(exists);
    set_collidable(world, actor, exists);
    enter_state(world, actor, WAITING);
}

/// Enters a state of the pad: starts the state's animation; waiting resets the activity radius.
#[doc(alias = "func_808000B0_chswappy")]
pub fn enter_state<W: SwappyBounds>(world: &mut W, actor: ActorIndex, state: u32) {
    world.start_animation(actor, AnimationIndex(state));
    if state == WAITING {
        world.reset_activity_radius(actor, false);
    }
}

/// A frame of the pad: waiting keeps solo Banjo out, a touch waits for the player's return, and
/// while the party is split the pad sparkles; the active bit is cleared last (the draw sets it).
#[doc(alias = "func_80800108_chswappy")]
pub fn update<W: SwappyBounds>(world: &mut W, actor: ActorIndex) {
    let state = world.actors().get(actor).territory.kind_state();
    let touched = state == TOUCHED;
    match state {
        WAITING => {
            let banjo = world.slot_of(TransformationId::BANJO);
            if banjo != PlayerSlot::NONE {
                let at = world.player_position(banjo);
                let position = world.actors().get(actor).position;
                if is_point_in_sphere(&position, KEEP_OUT_RANGE, &at) {
                    world.keep_out_of_cylinder(
                        &at,
                        KEEP_OUT_TOP,
                        KEEP_OUT_BOTTOM,
                        KEEP_OUT_RADIUS,
                        KEEP_OUT_MASK,
                    );
                }
            }
        }
        TOUCHED => enter_state(world, actor, PLAYER_AWAY),
        PLAYER_AWAY => {
            let player = player_of(world, actor);
            if !world.player_in_use(player)
                || world.send_interrupt(player, SWAP_ENDS) == InterruptReply::ACCEPTED
            {
                enter_state(world, actor, WAITING);
            }
        }
        _ => {}
    }
    if is_split(world) {
        sparkle_trail(world, actor, touched);
    }
    world.actors_mut().get_mut(actor).activity.set_active(false);
}

/// A character touches the pad: a split player's marker (not a limb's) that is on the pad, or
/// that is on any pad but the one that wants the player standing on it, is sent the swap
/// interrupt (the pad already waiting for it needs none) and the pad is touched.
#[doc(alias = "func_80800234_chswappy")]
pub fn on_touched<W: SwappyBounds>(world: &mut W, actor: ActorIndex, contact: MarkerId) {
    let marker = world.markers().get(contact);
    if marker.packed.kind() != PLAYER_MARKER_KIND {
        return;
    }
    let player = marker.player();
    if !world.has_transformation_in(player, SPLIT_FORMS) {
        return;
    }
    let this = world.actors().get(actor);
    let (variant, state, position) = (
        this.behaviour.placement_value(),
        this.territory.kind_state(),
        this.position,
    );
    if (variant != STANDING_VARIANT || world.standing_on(player).is_some())
        && (state == PLAYER_AWAY
            || world.send_interrupt_at(player, SWAP, &position) == InterruptReply::ACCEPTED)
    {
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_kind_index(player.0 as u32);
        enter_state(world, actor, TOUCHED);
    }
}

/// The messages of the pad: activated, the party split up and rejoined (the pad appears and
/// disappears), and a touch.
#[doc(alias = "func_80800300_chswappy")]
pub fn on_message<W: SwappyBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => enter_state(world, actor, WAITING),
        Message::DUO_SPLIT_UP => {
            enter_state(world, actor, WAITING);
            world.actors_mut().get_mut(actor).set_active(true);
            set_collidable(world, actor, true);
            world.actors_mut().get_mut(actor).start_fade_in();
        }
        Message::DUO_REJOINED => {
            enter_state(world, actor, WAITING);
            world.actors_mut().get_mut(actor).set_active(false);
            set_collidable(world, actor, false);
            world.actors_mut().get_mut(actor).start_fade_out();
        }
        Message::TOUCHED => on_touched(world, actor, MarkerId(argument as u8)),
        _ => return UNKNOWN,
    }
    HANDLED
}

/// The draw: the pad that is in view while the party is split is drawn with its model and, within
/// the distance, marked as drawn; it stays active.
#[doc(alias = "func_808003DC_chswappy")]
pub fn draw<W: SwappyBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let position = world.actors().get(actor).position;
    let visible = world.sphere_is_visible(&position, VISIBLE_RADIUS);
    world.draw_nothing_with_model(actor, list);
    if visible && is_split(world) {
        let view = world.view_position();
        let this = world.actors_mut().get_mut(actor);
        if vec3::distance_squared(&position, &view) < DRAW_DISTANCE_SQUARED {
            this.activity.set_drawn_this_frame(true);
        }
        this.activity.set_active(true);
    }
}

/// The sparkle trail (also Jamjars's dummy's): while the pad is drawn, two sparkles per frame
/// rise from below it and stream towards the view; a touched pad's are of its own asset.
#[doc(alias = "chswappy_entrypoint_0")]
pub fn sparkle_trail<W: SwappyBounds>(world: &mut W, actor: ActorIndex, touched: bool) {
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    let emitter = if touched {
        let emitter = world.slot_emitter(TOUCHED_EMITTER);
        world.set_emitter_asset(emitter, TOUCHED_ASSET);
        emitter
    } else {
        let kind = world.next_int_in(0, SPARKLE_KINDS);
        let emitter = world.slot_emitter(FIRST_EMITTER + kind as usize);
        let asset = world.content().interactables.swappy.sparkle_assets[kind as usize];
        world.set_emitter_asset(emitter, asset);
        emitter
    };
    let view = world.view_position();
    let position = world.actors().get(actor).position;
    let mut angles = Vec3::default();
    pitch_and_yaw_between_points(&position, &view, &mut angles);
    let mut origin = position;
    origin.y -= ORIGIN_DROP;
    for _ in 0..SPARKLES {
        let yaw = angles.y + world.next_float_in(-SPREAD, SPREAD);
        let mut offset = Vec3::default();
        vec3::set_xz_direction(&mut offset, yaw, SPARKLE_DISTANCE);
        vec3::add_assign(&mut offset, &position);
        offset.y += SPARKLE_LIFT + world.next_float_in(0.0, SPARKLE_RISE);
        world.run_sparkle_script(emitter, &offset, &origin, SPARKLE_SCALE);
    }
}
