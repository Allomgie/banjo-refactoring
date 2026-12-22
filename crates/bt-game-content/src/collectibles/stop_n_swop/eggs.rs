//! The Stop 'n' Swop eggs (`overlays/ch/secreteggs.c`, overlay `chsecreteggs`, 5 functions): one kind, three eggs
//! by the marker's model (pink, blue, yellow). They sparkle in their colour and make sounds while they idle;
//! a touch gives the secret egg item (the pink and the blue egg set their flag and show a line) and deletes the
//! egg. The yellow egg hatches: a message makes it play its hatch, which pushes the player and tells actor 0x514.
//!
//! | Original | Rust |
//! |---|---|
//! | `chsecreteggs_entrypoint_0` | [`egg_entry`], [`egg_info`] |
//! | `func_80800000_chsecreteggs` | [`sparkle`] |
//! | `func_808000C0_chsecreteggs` | [`first_update`] |
//! | `func_80800118_chsecreteggs` | [`update`] |
//! | `func_80800328_chsecreteggs` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The egg that hatches** is the placement's bit (the presentation's bit 5, `hatches`): the yellow egg of the
//!   hatching sequence has it, the eggs in the world do not.
//! - **The draw** of the descriptor is `func_801018A4`, which has no port item on main yet: the info leaves it out.
//! - **\[A\]** The pre-draw reads the animation table's row of the state: a state past the three rows would read
//!   what follows the table; the port stops there.

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::actors::player::{InterruptId, PlayerSlot};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::progress::GameFlag;

use crate::collectibles::jiggy::shared::follow_path_hook;
use crate::collectibles::pickups::shared::kind_entry;
use crate::collectibles::stop_n_swop::{StopNSwopServices, before_terminator};

/// The actor id of the egg.
pub const EGG: ActorId = ActorId(0x517);

/// The overlay `chsecreteggs`'s place in the overlay table, and where the descriptor lies
/// (`D_8080050C_chsecreteggs`).
const OVERLAY: u16 = 626;
const DESCRIPTOR: u32 = 0x8080_050C;

/// The models of the three eggs.
const PINK_MODEL: u16 = 0x974;
const BLUE_MODEL: u16 = 0x975;
const YELLOW_MODEL: u16 = 0x976;

/// The animation's states.
const IDLE: u32 = 1;
const HATCH: u32 = 2;

/// The flags of the eggs: acquired blue and pink, and the yellow egg hatched.
const BLUE_ACQUIRED: GameFlag = GameFlag(0x3E3);
const PINK_ACQUIRED: GameFlag = GameFlag(0x3E5);
const YELLOW_HATCHED: GameFlag = GameFlag(0x3E7);

/// The lines of the pink and the blue egg, their options and the camera's argument.
const PINK_LINE: u32 = 0x1552;
const BLUE_LINE: u32 = 0x1551;
const LINE_OPTIONS: u32 = 4;
const LINE_ARGUMENT: i16 = 0x6F;
/// The jingle's track.
const JINGLE: i32 = 0xE;

/// The sounds, as the sound words and the packed distances the original passes.
const IDLE_SOUND_A: i32 = 0xF2EF_A53F_u32 as i32;
const IDLE_SOUND_B: i32 = 0xBFCF_A53D_u32 as i32;
const HATCH_SOUND_A: i32 = 0x7FFF_4561;
const SOUND_DISTANCES: i32 = 0x04B0_00FA;

/// The interrupt the hatching egg sends the player that stands on it, and the push of the hatch.
const STANDING_INTERRUPT: InterruptId = InterruptId(0x53);
const HATCH_PUSH: i32 = 9;
/// The actor the hatch tells, and what it tells it.
const HATCH_LISTENER: i32 = 0x514;

/// The emitter's capacity and the number of particles of the sparkle.
const SPARKLE_COUNT: i32 = 0x14;

/// The three eggs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EggColour {
    /// The pink egg (model 0x974).
    Pink,
    /// The blue egg (model 0x975).
    Blue,
    /// The yellow egg (model 0x976).
    Yellow,
}

impl EggColour {
    /// The egg of a marker's model; `None` for any other model.
    pub fn of_model(model: u16) -> Option<EggColour> {
        match model {
            PINK_MODEL => Some(EggColour::Pink),
            BLUE_MODEL => Some(EggColour::Blue),
            YELLOW_MODEL => Some(EggColour::Yellow),
            _ => None,
        }
    }

    /// The asset of the sparkle's particles.
    fn sparkle_asset(self) -> u16 {
        match self {
            EggColour::Pink => 0x9DF,
            EggColour::Blue => 0x9E0,
            EggColour::Yellow => 0x9E2,
        }
    }
}

/// The ROM content of the eggs' overlay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EggsData {
    /// The first halfword of each row of the animation table's rows, by state (`D_80800494_chsecreteggs`).
    pub animation_ids: [u16; 3],
    /// The sparkle's script (`D_808004A8_chsecreteggs`).
    pub sparkle: ParticleScriptRef,
    /// The times of the idle sounds (`D_808004EC_chsecreteggs`, `D_80800500_chsecreteggs`, with their -1.0
    /// terminators).
    pub idle_windows: ([f32; 5], [f32; 3]),
}

/// Whether the egg hatches (the presentation's bit 5, set on the yellow egg of the hatching sequence).
fn hatches<W: StopNSwopServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).presentation.overlay_resident()
}

/// The egg's colour, by its marker's model.
fn colour_of<W: StopNSwopServices>(world: &W, actor: ActorIndex) -> Option<EggColour> {
    let marker = world.actors().get(actor).marker?;
    EggColour::of_model(world.markers().get(marker).model)
}

/// `func_80800000_chsecreteggs`: the sparkle of the egg: a new emitter runs the script at the egg and takes the
/// colour's particles, and 20 particles spawn.
#[doc(alias = "func_80800000_chsecreteggs")]
pub fn sparkle<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let script = world.content().collectibles.eggs.sparkle;
    let emitter = world.new_emitter(SPARKLE_COUNT);
    world.run_particle_script(emitter, Some(&position), Some(&position), 1.0, script);
    if let Some(colour) = colour_of(world, actor) {
        world.set_emitter_asset(emitter, colour.sparkle_asset());
    }
    world.spawn_particles(emitter, SPARKLE_COUNT);
}

/// `func_808000C0_chsecreteggs`: the first update: an egg that hatches is deleted when the yellow egg has hatched
/// already, else it is not collidable.
///
/// # Panics
///
/// If the egg has no marker.
#[doc(alias = "func_808000C0_chsecreteggs")]
pub fn first_update<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    if !hatches(world, actor) {
        return;
    }
    if world.flag_is_set(YELLOW_HATCHED) {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("egg: the egg has a marker");
        world.mark_marker_for_deletion(marker);
        return;
    }
    world.set_collidable(actor, false);
}

/// `func_80800118_chsecreteggs`: the update. State 1 makes the idle sounds at their times, and an egg that
/// hatches lets the player standing on it know. State 2, the hatch: a sound, the sparkle and the push of the
/// player at 0.4 of the animation, and at its end the hatch is flagged, actor 0x514 is told and the egg fades.
///
/// # Panics
///
/// If the egg has no marker where it needs one.
#[doc(alias = "func_80800118_chsecreteggs")]
pub fn update<W: StopNSwopServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        IDLE => {
            let (first, second) = world.content().collectibles.eggs.idle_windows;
            let position = world.actors().get(actor).position;
            if world
                .first_passed(actor, before_terminator(&first))
                .is_some()
            {
                world.play_packed_positional_sound(IDLE_SOUND_A, &position, SOUND_DISTANCES);
            } else if world
                .first_passed(actor, before_terminator(&second))
                .is_some()
            {
                world.play_packed_positional_sound(IDLE_SOUND_B, &position, SOUND_DISTANCES);
            }
            if hatches(world, actor) {
                let marker = world.actors().get(actor).marker;
                let player = world.player_standing_on(marker.expect("egg: the egg has a marker"));
                if player != PlayerSlot::NONE {
                    world.send_interrupt_from(player, STANDING_INTERRUPT, marker);
                }
            }
        }
        HATCH => {
            let position = world.actors().get(actor).position;
            if world.animation_passed(actor, 0.32) {
                world.play_packed_positional_sound(HATCH_SOUND_A, &position, SOUND_DISTANCES);
            }
            if world.animation_passed(actor, 0.4) {
                sparkle(world, actor);
                if hatches(world, actor) {
                    let player = world.main_player();
                    world.push_from_point(player, HATCH_PUSH, &position);
                }
            } else if world.animation_stopped(actor) {
                if hatches(world, actor) && !world.flag_is_set(YELLOW_HATCHED) {
                    world.set_progress_flag(YELLOW_HATCHED);
                    send_to_actor_id(world, HATCH_LISTENER, Message::DONE_WITH_EGG, 1);
                }
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
            }
        }
        _ => {}
    }
}

/// `func_80800328_chsecreteggs`: the message hook of the egg. The hatch message starts the hatch animation (unless it
/// runs). The pre-draw message prepares the draw and picks the model's part by the state's animation row. A touch sets the
/// pink or the blue egg's flag and shows its line, gives the secret egg item, sparkles, plays the jingle and deletes the
/// egg. Others are not handled.
///
/// # Panics
///
/// If the state is past the three rows of the animation table, or the touched egg has no marker.
#[doc(alias = "func_80800328_chsecreteggs")]
pub fn on_message<W: StopNSwopServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::DONE_WITH_EGG => {
            if world.actors().get(actor).territory.kind_state() != HATCH {
                world.play_animation(actor, AnimationIndex(HATCH));
            }
            1
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let state = world.actors().get(actor).territory.kind_state() as usize;
            match world.content().collectibles.eggs.animation_ids[state] {
                0x1D4 => world.set_part_selector(1, 1),
                0x1D5 => world.set_part_selector(1, 2),
                _ => {}
            }
            1
        }
        Message::TOUCHED => {
            let (flag, line) = match colour_of(world, actor) {
                Some(EggColour::Pink) => (Some(PINK_ACQUIRED), PINK_LINE),
                Some(EggColour::Blue) => (Some(BLUE_ACQUIRED), BLUE_LINE),
                _ => (None, 0),
            };
            if let Some(flag) = flag {
                world.set_progress_flag(flag);
            }
            let this = world.actors().get(actor);
            let (position, marker) = (this.position, this.marker);
            if line != 0 {
                world.start_talk(marker, line, LINE_OPTIONS, Some(&position), LINE_ARGUMENT);
            }
            world.add_item(ItemId::SECRET_EGGS);
            sparkle(world, actor);
            world.start_track(JINGLE);
            world.mark_marker_for_deletion(marker.expect("egg: the egg has a marker"));
            1
        }
        _ => 0,
    }
}

/// The egg's descriptor entry's hooks (the draw, `func_801018A4`, has no port item yet).
pub fn egg_info<W: StopNSwopServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: EGG,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chsecreteggs_entrypoint_0`: the egg's entry of the family's list.
#[doc(alias = "chsecreteggs_entrypoint_0")]
pub fn egg_entry<W: StopNSwopServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, egg_info::<W>)
}

#[cfg(test)]
mod tests;
