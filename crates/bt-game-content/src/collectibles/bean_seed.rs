//! The bean seed of Cloud Cuckooland (`overlays/ch/beanstalkseed.c`, overlay `chbeanstalkseed`; the
//! seed's 4 of the TU's 10 functions, the planting patch is `interactables::beanstalk_patch`): a
//! seed that walks about with footstep sounds. A touch sets the flag of its variant, plays a
//! fanfare and adds a bean; the first seed that Banjo-Kazooie picks up also starts a line of
//! talk.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbeanstalkseed_entrypoint_0` | [`bean_seed_entry`], [`bean_seed_info`] |
//! | `func_80800000_chbeanstalkseed` | [`first_update`] |
//! | `func_8080003C_chbeanstalkseed` | [`update`] |
//! | `func_8080026C_chbeanstalkseed` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The variant** is the placement value (`BehaviourFlags::placement_value`); the flag of a seed is
//!   `SEED_FLAGS` plus the variant.
//! - **The footsteps' pitch** is a random float from 0.95 to 1.05 times 1023, truncated to 16 bits and
//!   packed into bits 31 to 21 of the sound word (`packed_footstep`).
//! - **ROM content:** the two lists of animation times of the footsteps keep their terminator (-1).

use bt_core::math::float::truncate_to_u32;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::TransformationId;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::progress::GameFlag;

use super::pickups::collect::{CollectStep, run};
use super::pickups::shared::{PickupKindsServices, kind_entry};

/// The actor id of the bean seed.
pub const BEAN_SEED: ActorId = ActorId(0x40D);

/// The overlay `chbeanstalkseed`'s place in the overlay table.
const OVERLAY: u16 = 597;

/// Where the descriptor lies (`D_80800C00_chbeanstalkseed`).
const DESCRIPTOR: u32 = 0x8080_0C00;

/// The progress flag of the first seed variant: the seed of variant `n` has the flag this plus `n`.
const SEED_FLAGS: u16 = 0x33D;

/// The flag that says the line of the first seed has been spoken.
const LINE_SPOKEN: GameFlag = GameFlag(0x6BE);

/// The form the player must be in for the line.
const LINE_FORM: TransformationId = TransformationId::BANJO_KAZOOIE;

/// The line: its text, option word and the argument of the talk.
const LINE_DIALOG: u32 = 0x1430;
const LINE_OPTIONS: u32 = 6;
const LINE_ARGUMENT: i16 = 0xC;

/// The collection's fanfare (the track 0).
const COLLECT_FANFARE: i32 = 0;

/// The footsteps' sounds: the base word of each of the two windows' sounds, and the pitch range.
const STEP_SOUND_A: i32 = 0xDABF0;
const STEP_SOUND_B: i32 = 0xDACD5;
const PITCH_LOW: f32 = 0.95;
const PITCH_HIGH: f32 = 1.05;

/// The pitch scale of the sound word, and where its bits start.
const PITCH_SCALE: f32 = 1023.0;
const PITCH_SHIFT: u32 = 21;

/// The footsteps' distances: near 250, far 1000 (`0x03E800FA`).
const STEP_DISTANCES: i32 = 0x03E8_00FA;

/// The terminator of a list of animation times.
const TERMINATOR: f32 = -1.0;

/// The bean seed's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BeanSeedData {
    /// The animation times of the first footstep sound (`D_80800BE0_chbeanstalkseed`), ended by -1.
    pub steps_a: [f32; 5],
    /// The animation times of the second footstep sound (`D_80800BF4_chbeanstalkseed`), ended by -1.
    pub steps_b: [f32; 3],
}

/// The flag of the seed of an actor: `SEED_FLAGS` plus its variant.
fn seed_flag<W: PickupKindsServices>(world: &W, actor: ActorIndex) -> GameFlag {
    let variant = world.actors().get(actor).behaviour.placement_value();
    GameFlag(SEED_FLAGS + variant as u16)
}

/// The part of a list of animation times before its terminator.
fn before_terminator(times: &[f32]) -> &[f32] {
    let end = times
        .iter()
        .position(|&time| time == TERMINATOR)
        .unwrap_or(times.len());
    &times[..end]
}

/// The sound word of a footstep: the base word plus a pitch of bits 31 to 21 (a random factor of the
/// range times 1023, truncated to 16 bits).
fn packed_footstep(base: i32, pitch: f32) -> i32 {
    let scaled = truncate_to_u32(pitch * PITCH_SCALE) as u16;
    ((u32::from(scaled) << PITCH_SHIFT) as i32).wrapping_add(base)
}

/// `func_80800000_chbeanstalkseed`: the first update: a seed whose flag is already set is deleted.
///
/// # Panics
///
/// If the seed has no marker.
#[doc(alias = "func_80800000_chbeanstalkseed")]
pub fn first_update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let flag = seed_flag(world, actor);
    if world.flag_is_set(flag) {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("bean seed: no marker");
        world.mark_marker_for_deletion(marker);
    }
}

/// `func_8080003C_chbeanstalkseed`: the update of each frame: a footstep sound, of a random pitch, at
/// each of the animation times of the two lists (the first list wins).
#[doc(alias = "func_8080003C_chbeanstalkseed")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let data = world.content().collectibles.bean_seed;
    let base = if world
        .first_passed(actor, before_terminator(&data.steps_a))
        .is_some()
    {
        STEP_SOUND_A
    } else if world
        .first_passed(actor, before_terminator(&data.steps_b))
        .is_some()
    {
        STEP_SOUND_B
    } else {
        return;
    };
    let pitch = world.next_float_in(PITCH_LOW, PITCH_HIGH);
    let position = world.actors().get(actor).position;
    world.play_packed_positional_sound(packed_footstep(base, pitch), &position, STEP_DISTANCES);
}

/// `func_8080026C_chbeanstalkseed`: the message hook: a touch sets the seed's flag, plays the fanfare
/// and adds a bean; the first time, a player in the form of Banjo-Kazooie also hears the line; the
/// seed is deleted.
///
/// # Panics
///
/// If the seed has no marker.
#[doc(alias = "func_8080026C_chbeanstalkseed")]
pub fn on_message<W: PickupKindsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::TOUCHED {
        return 0;
    }
    let flag = seed_flag(world, actor);
    let steps = [
        CollectStep::SetFlag(flag),
        CollectStep::Fanfare(COLLECT_FANFARE),
        CollectStep::AddItem(ItemId::BEANS),
    ];
    run(world, actor, 0, &steps);
    if !world.flag_is_set(LINE_SPOKEN) {
        let player = world.main_player();
        if world.player_form(player) == LINE_FORM {
            let line = [
                CollectStep::Talk {
                    dialog: LINE_DIALOG,
                    options: LINE_OPTIONS,
                    at_actor: true,
                    argument: LINE_ARGUMENT,
                },
                CollectStep::SetFlag(LINE_SPOKEN),
            ];
            run(world, actor, 0, &line);
        }
    }
    run(world, actor, 0, &[CollectStep::DeleteByMarker]);
    1
}

/// The descriptor of the bean seed.
pub fn bean_seed_info<W: PickupKindsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: BEAN_SEED,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the bean seed (`chbeanstalkseed_entrypoint_0`).
#[doc(alias = "chbeanstalkseed_entrypoint_0")]
pub fn bean_seed_entry<W: PickupKindsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, bean_seed_info::<W>)
}
