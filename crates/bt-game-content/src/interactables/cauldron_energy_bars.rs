//! The two energy barriers of Cauldron Keep (`overlays/ch/cauldronenergybars.c`, overlay
//! `chcauldronenergybars`): they block the way to the keep and to the battle with Hag 1 until
//! the world is open (Jiggywiggy's challenge, the cheat), shock what touches them and fade away
//! when they are told to open. One descriptor serves both, told apart by the actor's variant.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcauldronenergybars_entrypoint_0` | [`energy_bars_info`] |
//! | `func_80800000_chcauldronenergybars` | [`energy_bars_first_update`] |
//! | `func_808000B8_chcauldronenergybars` | [`energy_bars_update`] |
//! | `func_808001C4_chcauldronenergybars` | [`energy_bars_on_message`] |
//!
//! The bars share their services with the other entrances
//! ([`WorldEntryServices`]).
//!
//! - **\[A\] The struck message's argument** is the marker of what touched the bars.

use super::door::messages::OPEN;
use super::kind_data;
use super::world_entry_doors::{
    PROGRESS_OPENED_WORLD_CK, PROGRESS_OPENED_WORLD_HAG_1_BATTLE, WorldEntryServices,
    mark_for_deletion, step_actor_timer_or_expire,
};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, set_loop_pitch, update_loop_sound};
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::cheats::Cheat;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::progress::world_unlocks::WorldIndex;

/// The actor id of the bars.
pub const ENERGY_BARS: ActorId = ActorId(0x48D);

/// The bars' states: waiting for the world to open, fading away.
const BARS_IDLE: AnimationIndex = AnimationIndex(1);
const BARS_FADING: AnimationIndex = AnimationIndex(2);

/// The placement value of the bars of Cauldron Keep (the others are the battle's).
const KEEP_VARIANT: u32 = 0x32;
/// What the keep's bars ask for: their world, flag and cutscene; and the battle's.
const KEEP: (WorldIndex, GameFlag, i32) = (WorldIndex(8), PROGRESS_OPENED_WORLD_CK, 0x82);
const BATTLE: (WorldIndex, GameFlag, i32) =
    (WorldIndex(9), PROGRESS_OPENED_WORLD_HAG_1_BATTLE, 0x83);

/// The seconds the bars do not shock after a touch.
const SHOCK_COOLDOWN: f32 = 0.2;
/// The loop sound's pitch range while the bars fade.
const PITCH_FROM: f32 = 1.4;
const PITCH_TO: f32 = 0.7;

/// The bars' local state: the seconds until they shock again (word 4) and the seconds their fade
/// takes (word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnergyBars {
    /// The seconds left of the shock's rest.
    pub shock_cooldown: f32,
    /// The seconds the fade takes.
    pub fade_time: f32,
}

impl KindState for EnergyBars {}

/// The bars' ROM content: the loop sound they hum (`D_808002C0_chcauldronenergybars`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnergyBarsData {
    /// The loop sound.
    pub hum: SoundDesc,
}

/// The kind of the module with the actor id it is registered under.
pub fn cauldron_energy_bars_kinds<W: WorldEntryServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        ENERGY_BARS,
        KindEntry {
            data: kind_data(514, 0x8080_02D4),
            info: energy_bars_info::<W>,
        },
    )]
}

/// The bars' descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chcauldronenergybars_entrypoint_0")]
pub fn energy_bars_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(energy_bars_update::<W> as ActorHook<W>),
        first_update: Some(energy_bars_first_update::<W> as ActorHook<W>),
        on_message: Some(energy_bars_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// What the actor's bars ask for.
fn bars_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> (WorldIndex, GameFlag, i32) {
    if world.actors().get(actor).behaviour.placement_value() == KEEP_VARIANT {
        KEEP
    } else {
        BATTLE
    }
}

/// If the bars' world may open, their flag is set; with their flag set they go away at once, and
/// so they do when the cheat opens them, unless the world's opening cutscene runs.
#[doc(alias = "func_80800000_chcauldronenergybars")]
pub fn energy_bars_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let (index, flag, cutscene) = bars_of(world, actor);
    if world.entrance_may_open(index) {
        world.set_progress_flag(flag);
    }
    if world.progress_flag(flag) {
        mark_for_deletion(world, actor);
        return;
    }
    if world.cheat_active(Cheat::OPEN_ALL_WORLDS) && !world.cutscene_runs(cutscene) {
        mark_for_deletion(world, actor);
    }
}

/// Waiting, the bars become solid again when their rest from a shock is over; fading, they go
/// away when the fade is over and their loop sound and the actor's alpha follow the fade.
///
/// Both states hum (the loop sound at the actor's position).
#[doc(alias = "func_808000B8_chcauldronenergybars")]
pub fn energy_bars_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let hum = world.content().interactables.cauldron_energy_bars.hum;
    let position = world.actors().get(actor).position;
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        BARS_IDLE => {
            let mut cooldown = local::<W, EnergyBars>(world, actor).shock_cooldown;
            let rested = world.frame_time().step_timer(&mut cooldown);
            local_mut::<W, EnergyBars>(world, actor).shock_cooldown = cooldown;
            if rested {
                set_collidable(world, actor, true);
            }
            update_loop_sound(world, actor, &position, true, hum);
        }
        BARS_FADING => {
            if step_actor_timer_or_expire(world, actor) {
                mark_for_deletion(world, actor);
            }
            update_loop_sound(world, actor, &position, true, hum);
            let fade_time = local::<W, EnergyBars>(world, actor).fade_time;
            let timer = world.actors().get(actor).timer;
            set_loop_pitch(
                world,
                actor,
                remap_clamped(timer, fade_time, 0.0, PITCH_FROM, PITCH_TO),
            );
            let timer = world.actors().get(actor).timer;
            let alpha = truncate_to_i32(remap_clamped(timer, fade_time, 0.0, 255.0, 0.0));
            world.actors_mut().get_mut(actor).alpha = alpha as u8;
        }
        _ => {}
    }
}

/// Told to open, the bars start to fade for the seconds they were told, become active
/// everywhere and non-solid, and set their world's flag; touched, they shock what touched them
/// and rest, non-solid.
///
/// # Panics
///
/// As the callees.
#[doc(alias = "func_808001C4_chcauldronenergybars")]
pub fn energy_bars_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        OPEN => {
            let seconds = argument as f32;
            local_mut::<W, EnergyBars>(world, actor).fade_time = seconds;
            world.actors_mut().get_mut(actor).timer = seconds;
            start_animation(world, actor, BARS_FADING);
            reset_activity_radius(world, actor, true);
            set_collidable(world, actor, false);
            let (_, flag, _) = bars_of(world, actor);
            world.set_progress_flag(flag);
            1
        }
        Message::STRUCK => {
            let (_, point) = world.marker_bounds(MarkerId(argument as u8));
            world.electric_zap(actor, &point);
            local_mut::<W, EnergyBars>(world, actor).shock_cooldown = SHOCK_COOLDOWN;
            set_collidable(world, actor, false);
            1
        }
        _ => 0,
    }
}
