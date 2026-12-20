//! The empty honeycomb (`overlays/ch/honeycarrier.c`, overlay `chhoneycarrier`, 6 functions): a
//! honeycomb that spins at random in either direction, twinkles and may carry a light. A touch by
//! a player who may collect it (while its flag is clear) frees the light, marks its place in the
//! registry, plays the honeycomb's music, starts the first-time text after two seconds, adds the
//! honeycomb, sparkles and deletes it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chhoneycarrier_entrypoint_0` | [`empty_honeycomb_entry`], [`empty_honeycomb_info`] |
//! | `func_80800000_chhoneycarrier` | [`collect`] |
//! | `func_808000C4_chhoneycarrier` | [`on_message`] |
//! | `func_80800210_chhoneycarrier` | [`first_update`] |
//! | `func_80800260_chhoneycarrier` | [`update`] |
//! | `func_80800380_chhoneycarrier` | [`draw`] |
//!
//! # Equivalence decisions
//!
//! - **O9: the registry index** is kept as a float in `target_pitch` (+0x50); [`collect`] converts it
//!   to a whole number, which stops the game where the float is not one (the message's argument
//!   converts exactly up to 2^24).
//! - **The light** is the id in the ids word's bits 8 to 0 (`ActorIds::kind_value`); 0 is none.
//! - **The kind's views.** Bit 19 of the lifecycle word (`LifecycleFlags::kind_latch_2`) is "falls";
//!   the original stores the lowest bit of the message's argument in it.
//! - **The order of the random draws** of a twinkle is the original's: the chance, then the two
//!   angles.

use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::add_assign_direction;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

use super::pickups::collect::{CollectStep, run};
use super::pickups::shared::{PickupKindsServices, kind_entry};

/// What the empty honeycomb asks of the game: the simple collectibles' services and the point lights.
pub trait EmptyHoneycombServices: PickupKindsServices + LightServices {}

impl<W: PickupKindsServices + LightServices> EmptyHoneycombServices for W {}

/// The actor id of the empty honeycomb.
pub const EMPTY_HONEYCOMB: ActorId = ActorId(0x220);

/// The overlay `chhoneycarrier`'s place in the overlay table.
const OVERLAY: u16 = 438;

/// Where the descriptor lies (`D_808003F4_chhoneycarrier`).
const DESCRIPTOR: u32 = 0x8080_03F4;

/// The flag that stops collisions with the honeycomb (`FLAG2_663_EMPTY_HONEYCOMB_COLLISION`).
const COLLISION_OFF: GameFlag = GameFlag(0x663);

/// The first-time text of the honeycomb (`FLAG_032_FTT_ITEM_EMPTY_HONEYCOMB`) and its delay.
const FIRST_TIME_TEXT: GameFlag = GameFlag(0x32);
const FIRST_TIME_DELAY: f32 = 2.0;

/// The music of the collection: its track and volume.
const COLLECT_TRACK: i32 = 9;
const COLLECT_VOLUME: i32 = 0x6D60;

/// The sparkle of the collection.
const COLLECT_SPARKLE: i32 = 0;

/// The degrees a second the honeycomb turns, in either direction, and the chance of the positive one.
const SPIN_PER_SECOND: f32 = 200.0;
const SPIN_FORWARD_CHANCE: f32 = 0.5;

/// The chance, per try and frame, of a twinkle; there are [`TWINKLE_TRIES`] tries a frame.
const TWINKLE_CHANCE: f32 = 0.03;
const TWINKLE_TRIES: usize = 4;

/// How far from the model's centre a twinkle starts.
const TWINKLE_DISTANCE: f32 = 60.0;

/// How far above the honeycomb its light is moved after it is made.
const LIGHT_RISE: f32 = 150.0;

/// The empty honeycomb's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmptyHoneycombData {
    /// The colour of the light (`D_808003E0_chhoneycarrier`).
    pub light_colour: [u32; 3],
    /// The inner and the outer radius of the light (`D_808003EC_chhoneycarrier`).
    pub light_radii: [f32; 2],
}

/// `func_80800000_chhoneycarrier`: the touch of a player: if the player may collect the honeycomb and
/// its flag is clear, the light is freed and the honeycomb is collected.
///
/// # Panics
///
/// If the honeycomb has no marker, or the index is not a whole number (O9).
#[doc(alias = "func_80800000_chhoneycarrier")]
pub fn collect<W: EmptyHoneycombServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let player = world.markers().get(toucher).player();
    if !world.state_lacks_trait_200000(player) || world.flag_is_set(COLLISION_OFF) {
        return;
    }
    let (light, index) = {
        let this = world.actors().get(actor);
        (this.ids.kind_value(), this.target_pitch)
    };
    if light != 0 {
        world.free_light(LightId(light as i32));
    }
    let steps = [
        CollectStep::MarkCollected(CollectibleCategory::EMPTY_HONEYCOMBS),
        CollectStep::TrackAt {
            track: COLLECT_TRACK,
            volume: COLLECT_VOLUME,
        },
        CollectStep::LaterFirstTimeDialog {
            delay: FIRST_TIME_DELAY,
            topic: FIRST_TIME_TEXT,
        },
        CollectStep::AddItem(ItemId::EMPTY_HONEYCOMBS),
        CollectStep::Sparkle(COLLECT_SPARKLE),
        CollectStep::DeleteByMarker,
    ];
    run(world, actor, truncate_to_i32(index) as u32, &steps);
}

/// `func_808000C4_chhoneycarrier`: the message hook: a touch collects the honeycomb; the registry
/// tells it whether it falls and its index; message 0x55 gives it a light.
///
/// # Panics
///
/// On a touch by no marker (the original reads through a null pointer).
#[doc(alias = "func_808000C4_chhoneycarrier")]
pub fn on_message<W: EmptyHoneycombServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let toucher =
                word_marker(argument as u32).expect("empty honeycomb: touched by no marker");
            collect(world, actor, toucher);
        }
        Message::COLLECTIBLE_FALLS => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch_2(argument & 1 != 0);
        }
        Message::COLLECTIBLE_NUMBER => {
            world.actors_mut().get_mut(actor).target_pitch = argument as f32;
        }
        Message::COLLECTIBLE_LIGHT => attach_light(world, actor),
        _ => return 0,
    }
    1
}

/// Message 0x55: the honeycomb takes a light at its position, with the ROM's radii and colour, and
/// moves it up by [`LIGHT_RISE`].
fn attach_light<W: EmptyHoneycombServices>(world: &mut W, actor: ActorIndex) {
    let allocated = world.allocate_light();
    // The original keeps the light in nine bits of the ids word and uses what it stored from then on.
    let (light, position) = {
        let this = world.actors_mut().get_mut(actor);
        this.ids.set_kind_value(allocated.0 as u32);
        (LightId(this.ids.kind_value() as i32), this.position)
    };
    let data = world.content().collectibles.empty_honeycomb;
    world.set_light_position(light, &position);
    world.set_light_radii(light, data.light_radii);
    world.set_light_colour(
        light,
        &IntRgb {
            r: data.light_colour[0] as i32,
            g: data.light_colour[1] as i32,
            b: data.light_colour[2] as i32,
        },
    );
    let mut raised = position;
    raised.y += LIGHT_RISE;
    world.set_light_position(light, &raised);
}

/// `func_80800210_chhoneycarrier`: the first update: the honeycomb turns one way or the other, by
/// chance (the speed is kept in the timer).
#[doc(alias = "func_80800210_chhoneycarrier")]
pub fn first_update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let forward = world.chance(SPIN_FORWARD_CHANCE);
    world.actors_mut().get_mut(actor).timer = if forward {
        SPIN_PER_SECOND
    } else {
        -SPIN_PER_SECOND
    };
}

/// `func_80800260_chhoneycarrier`: the update of each frame: the honeycomb turns, wrapped to one
/// turn; on screen, up to four twinkles appear around its model's centre; it does not stay active.
///
/// # Panics
///
/// As [`normalize_degrees`] and [`add_assign_direction`].
#[doc(alias = "func_80800260_chhoneycarrier")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let on_screen = {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y = normalize_degrees(this.rotation.y + delta * this.timer);
        this.activity.drawn_this_frame()
    };
    if on_screen {
        for _ in 0..TWINKLE_TRIES {
            if world.chance(TWINKLE_CHANCE) {
                let mut point = world.model_centre(actor);
                let pitch = world.next_float_in(0.0, 360.0);
                let yaw = world.next_float_in(0.0, 360.0);
                add_assign_direction(&mut point, pitch, yaw, TWINKLE_DISTANCE);
                world.spawn_gold_twinkle(&point);
            }
        }
    }
    world.actors_mut().get_mut(actor).set_active(false);
}

/// `func_80800380_chhoneycarrier`: the draw: the standard draw; a honeycomb on screen stays active.
#[doc(alias = "func_80800380_chhoneycarrier")]
pub fn draw<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    if world.actors().get(actor).activity.drawn_this_frame() {
        world.actors_mut().get_mut(actor).set_active(true);
    }
}

/// The descriptor of the empty honeycomb.
pub fn empty_honeycomb_info<W: EmptyHoneycombServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: EMPTY_HONEYCOMB,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the empty honeycomb (`chhoneycarrier_entrypoint_0`).
#[doc(alias = "chhoneycarrier_entrypoint_0")]
pub fn empty_honeycomb_entry<W: EmptyHoneycombServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, empty_honeycomb_info::<W>)
}
