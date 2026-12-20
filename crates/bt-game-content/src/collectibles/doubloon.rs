//! The doubloon of Jolly Roger's Lagoon (`overlays/ch/doubloon.c`, overlay `chdoubloon`, 6 functions):
//! a gold coin that spins (300 degrees a second) and twinkles about a point seen from the camera.
//! When the player touches it, it shows its first-time text, marks its place in the registry, adds a
//! doubloon, plays its sound, sparkles and is deleted. The thrown doubloon of [`super::pickups`]
//! spins the same way ([`spin`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chdoubloon_entrypoint_2` | [`doubloon_entry`], [`doubloon_info`] |
//! | `func_80800000_chdoubloon` | [`first_update`] |
//! | `func_8080000C_chdoubloon` | [`update`] |
//! | `chdoubloon_entrypoint_0` | [`draw`] |
//! | `chdoubloon_entrypoint_1` | [`spin`] |
//! | `func_808001D4_chdoubloon` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The registry index** is kept as a word in the float `target_yaw` (+0x54); `index_of` reads it.
//! - **\[D\]** The original's update has the result type `s32` and returns nothing; the draw passes its
//!   arguments to the standard draw.
//! - **The order of the random draws** of a twinkle is the original's: the chance, then the pitch's
//!   offset, then the yaw's.

use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::vec3::{Vec3, add_assign, set_direction};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

use super::pickups::collect::{CollectStep, run};
use super::pickups::shared::{PickupKindsServices, kind_entry};
use crate::kind::{float_of_word, word_of};

/// The actor id of the doubloon.
pub const DOUBLOON: ActorId = ActorId(0x4E5);

/// The overlay `chdoubloon`'s place in the overlay table.
const OVERLAY: u16 = 572;

/// Where the descriptor lies (`D_808002A0_chdoubloon`).
const DESCRIPTOR: u32 = 0x8080_02A0;

/// The degrees the coin turns in a second.
const SPIN_PER_SECOND: f32 = 300.0;

/// The chance, per try and frame, of a twinkle; there are [`TWINKLE_TRIES`] tries a frame.
const TWINKLE_CHANCE: f32 = 0.015;
const TWINKLE_TRIES: usize = 4;

/// How far a twinkle's direction strays from the direction of the camera, in degrees, in each angle.
const TWINKLE_SPREAD: f32 = 90.0;

/// How far from the coin's position the twinkle starts, and how much higher it appears.
const TWINKLE_DISTANCE: f32 = 30.0;
const TWINKLE_RISE: f32 = 30.0;

/// The sprite of the twinkle.
const TWINKLE_SPRITE: i32 = 0x9E2;

/// The first-time text of the doubloon, and its option word.
const FIRST_TIME_TEXT: GameFlag = GameFlag(0x165);
const FIRST_TIME_OPTIONS: i32 = 4;

/// The sparkle of the collection.
const COLLECT_SPARKLE: i32 = 0x13;

/// The doubloon's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoubloonData {
    /// The sound of the collection (`D_80800290_chdoubloon`).
    pub collect_sound: SoundScriptRef,
}

/// The registry index of the coin, kept as a word in `target_yaw`.
fn index_of<W: PickupKindsServices>(world: &W, actor: ActorIndex) -> u32 {
    word_of(world.actors().get(actor).target_yaw) as u32
}

/// `func_80800000_chdoubloon`: the first update: the coin stands upright.
#[doc(alias = "func_80800000_chdoubloon")]
pub fn first_update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).rotation.x = 0.0;
}

/// `func_8080000C_chdoubloon`: the update of each frame: the spin; the coin does not stay active.
#[doc(alias = "func_8080000C_chdoubloon")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    spin(world, actor);
    world.actors_mut().get_mut(actor).set_active(false);
}

/// `chdoubloon_entrypoint_0`: the draw: the standard draw; a coin that was on screen stays active.
#[doc(alias = "chdoubloon_entrypoint_0")]
pub fn draw<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    if world.actors().get(actor).activity.drawn_this_frame() {
        world.actors_mut().get_mut(actor).set_active(true);
    }
}

/// `chdoubloon_entrypoint_1`: the spin of a frame: the coin turns; on screen, up to four twinkles
/// appear at a distance from it, in a direction near that of the camera (also the thrown doubloon's).
///
/// # Panics
///
/// As [`pitch_and_yaw_between_points`] and [`set_direction`].
#[doc(alias = "chdoubloon_entrypoint_1")]
pub fn spin<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let (on_screen, position) = {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y += delta * SPIN_PER_SECOND;
        (this.activity.drawn_this_frame(), this.position)
    };
    if !on_screen {
        return;
    }
    let camera = world.camera_position();
    let mut angles = Vec3::default();
    pitch_and_yaw_between_points(&position, &camera, &mut angles);
    for _ in 0..TWINKLE_TRIES {
        if world.next_unit() < TWINKLE_CHANCE {
            let pitch = angles.x + world.next_float_in(-TWINKLE_SPREAD, TWINKLE_SPREAD);
            let yaw = angles.y + world.next_float_in(-TWINKLE_SPREAD, TWINKLE_SPREAD);
            let mut point = Vec3::default();
            set_direction(&mut point, pitch, yaw, TWINKLE_DISTANCE);
            add_assign(&mut point, &position);
            point.y += TWINKLE_RISE;
            world.spawn_twinkle(&point, TWINKLE_SPRITE);
        }
    }
}

/// `func_808001D4_chdoubloon`: the message hook: a touch collects the coin; the registry tells the
/// coin its index.
#[doc(alias = "func_808001D4_chdoubloon")]
pub fn on_message<W: PickupKindsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let index = index_of(world, actor);
            let sound = world.content().collectibles.doubloon.collect_sound;
            let steps = [
                CollectStep::FirstTimeDialog {
                    topic: FIRST_TIME_TEXT,
                    options: FIRST_TIME_OPTIONS,
                },
                CollectStep::MarkCollected(CollectibleCategory::DOUBLOONS),
                CollectStep::AddItem(ItemId::DOUBLOONS),
                CollectStep::QuickSound(sound),
                CollectStep::Sparkle(COLLECT_SPARKLE),
                CollectStep::Delete,
            ];
            run(world, actor, index, &steps);
            1
        }
        Message::COLLECTIBLE_NUMBER => {
            world.actors_mut().get_mut(actor).target_yaw = float_of_word(argument);
            1
        }
        _ => 0,
    }
}

/// The descriptor of the doubloon.
pub fn doubloon_info<W: PickupKindsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: DOUBLOON,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the doubloon (`chdoubloon_entrypoint_2`).
#[doc(alias = "chdoubloon_entrypoint_2")]
pub fn doubloon_entry<W: PickupKindsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, doubloon_info::<W>)
}
