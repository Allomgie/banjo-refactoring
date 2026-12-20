//! The dance jiggy (`overlays/ch/jigsaw/dance.c`, overlay `chjigsawdance`, 6 functions, actor id 0x22C): the
//! jiggy the player holds up in the jiggy dance. It follows the player's hand and animation; the dance state
//! of `bs/jig.c` drives it by signals.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chjigsawdance` | [`first_update`] |
//! | `func_808000AC_chjigsawdance` | [`on_remove`] |
//! | `func_808000F0_chjigsawdance` | [`update`] |
//! | `chjigsawdance_entrypoint_0` | [`set_jiggy`] |
//! | `chjigsawdance_entrypoint_1` | [`signal`] |
//! | `chjigsawdance_entrypoint_2` | [`dance_entry`], [`dance_info`] |
//!
//! # Equivalence decisions
//!
//! - **The light** is the nine bits of the ids word, as in the jiggy.
//! - **The following of the player's animation** is one call of the services
//!   ([`JiggyServices::follow_player_animation`]): the controller's calls it stands for have no bound inside
//!   `ActorWorld`, and each of the six places makes them in this order.
//! - **\[D\]** `set_jiggy` and the signal are declared `s32` and return nothing; the update and the removal
//!   are declared `int` and return nothing.

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::player::AnchorId;
use bt_render::lighting::light_list::LightId;

use super::shared::{FollowAnimation, JiggyServices, follow_path_hook, standard_draw_hook};
use crate::collectibles::pickups::shared::kind_entry;

/// The actor id of the dance jiggy.
pub const JIGGY_DANCE: ActorId = ActorId(0x22C);

/// The overlay `chjigsawdance`'s place in the overlay table.
const OVERLAY: u16 = 179;

/// Where the descriptor lies (`D_80800488_chjigsawdance`).
const DESCRIPTOR: u32 = 0x8080_0488;

/// The kind states of the dance jiggy.
const WAITING: u32 = 1;
const RAISED: u32 = 2;
const HELD: u32 = 3;
const FOLLOWING: u32 = 4;

/// The anchor of the main player's hand the light follows.
const HAND_ANCHOR: AnchorId = AnchorId(7);

/// How far the animation has run when the light is freed.
const LIGHT_FREE_AT: f32 = 0.85;

/// The signals the jiggy dance sends (`bs/jig.c`); other values do nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DanceSignal(pub i32);

impl DanceSignal {
    /// The player holds the jiggy out.
    pub const START: DanceSignal = DanceSignal(1);
    /// The jiggy is held.
    pub const HOLD: DanceSignal = DanceSignal(2);
    /// The player raises the jiggy.
    pub const RAISE: DanceSignal = DanceSignal(3);
    /// The jiggy follows the player once.
    pub const FOLLOW: DanceSignal = DanceSignal(4);
    /// The dance is over: the light is freed and the jiggy deleted.
    pub const END: DanceSignal = DanceSignal(5);
}

/// The jiggy's registry item, which the light's row belongs to.
fn item_of<W: JiggyServices>(
    world: &W,
    actor: ActorIndex,
) -> bt_game_core::collectibles::CollectibleRef {
    let number = bt_core::math::float::truncate_to_i32(world.actors().get(actor).target_pitch);
    bt_game_core::collectibles::CollectibleRef::new(
        number as u32,
        bt_game_core::collectibles::CollectibleCategory::JIGGIES,
    )
}

/// `func_80800000_chjigsawdance`: the first update: a jiggy with a light row gets a light at its place.
#[doc(alias = "func_80800000_chjigsawdance")]
pub fn first_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let item = item_of(world, actor);
    let position = world.actors().get(actor).position;
    let light = if world.light_row(item).is_some() {
        let light = world.allocate_light();
        world
            .actors_mut()
            .get_mut(actor)
            .ids
            .set_kind_value(light.0 as u32);
        let stored = LightId(world.actors().get(actor).ids.kind_value() as i32);
        world.set_up_light(item, stored);
        world.set_light_position(stored, &position);
        stored.0 as u32
    } else {
        0
    };
    world.actors_mut().get_mut(actor).ids.set_kind_value(light);
}

/// The light, freed and forgotten.
fn free_own_light<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let light = world.actors().get(actor).ids.kind_value();
    if light != 0 {
        world.free_light(LightId(light as i32));
        world.actors_mut().get_mut(actor).ids.set_kind_value(0);
    }
}

/// `func_808000AC_chjigsawdance`: the removal: the light is freed.
#[doc(alias = "func_808000AC_chjigsawdance")]
pub fn on_remove<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    free_own_light(world, actor);
}

/// The place and the yaw of the main player, which the jiggy takes over.
fn take_player_place<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let position = world.framework().player_sense.position();
    let yaw = world.main_player_yaw();
    let this = world.actors_mut().get_mut(actor);
    this.position = position;
    this.rotation.y = yaw;
}

/// `func_808000F0_chjigsawdance`: the update: the light is freed when the animation has run 85 percent, else
/// it follows the hand; state 2 takes the player's place and animation, state 3 follows the animation, state 4
/// takes the place and follows the animation.
#[doc(alias = "func_808000F0_chjigsawdance")]
pub fn update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let light = world.actors().get(actor).ids.kind_value();
    if light != 0 {
        if world.animation_timer(actor) > LIGHT_FREE_AT {
            free_own_light(world, actor);
        } else {
            let hand = world.main_player_anchor(HAND_ANCHOR);
            world.set_light_position(LightId(light as i32), &hand);
        }
    }
    match world.actors().get(actor).territory.kind_state() {
        WAITING => {}
        RAISED => {
            take_player_place(world, actor);
            world.follow_player_animation(actor, FollowAnimation::WithIndex);
        }
        HELD => world.follow_player_animation(actor, FollowAnimation::Timer),
        FOLLOWING => {
            take_player_place(world, actor);
            world.follow_player_animation(actor, FollowAnimation::Timer);
        }
        _ => {}
    }
}

/// `chjigsawdance_entrypoint_0`: tells the dance jiggy which jiggy it is.
#[doc(alias = "chjigsawdance_entrypoint_0")]
pub fn set_jiggy<W: JiggyServices>(world: &mut W, actor: ActorIndex, jiggy: i32) {
    world.actors_mut().get_mut(actor).target_pitch = jiggy as f32;
}

/// `chjigsawdance_entrypoint_1`: the signal of the jiggy dance (`signal_jiggy_dance`): raise (in state 1 only)
/// plays the raising animation once, hold and start change the state, follow takes the player's place once,
/// end frees the light and deletes the jiggy's actor.
#[doc(alias = "chjigsawdance_entrypoint_1")]
pub fn signal<W: JiggyServices>(world: &mut W, actor: ActorIndex, signal: DanceSignal) {
    match signal {
        DanceSignal::RAISE => {
            if world.actors().get(actor).territory.kind_state() == WAITING {
                world.start_state(actor, AnimationIndex(RAISED));
                world.play_animation_once(actor);
            }
        }
        DanceSignal::HOLD => world.start_state(actor, AnimationIndex(HELD)),
        DanceSignal::START => world.start_state(actor, AnimationIndex(FOLLOWING)),
        DanceSignal::FOLLOW => {
            take_player_place(world, actor);
            world.follow_player_animation(actor, FollowAnimation::TimerPlayerLater);
        }
        DanceSignal::END => {
            free_own_light(world, actor);
            if let Some(marker) = world.actors().get(actor).marker {
                world.mark_marker_for_deletion(marker);
            }
        }
        _ => {}
    }
}

/// The dance jiggy's descriptor entry.
pub fn dance_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY_DANCE,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        on_remove: Some(on_remove::<W>),
        ..ActorInfo::default()
    }
}

/// `chjigsawdance_entrypoint_2`: the dance jiggy's entry of the family's list.
#[doc(alias = "chjigsawdance_entrypoint_2")]
pub fn dance_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, dance_info::<W>)
}
