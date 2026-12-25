//! The room inside the machine of [Hag 1](super) (`overlays/ch/digger/bossinterior.c`): an unseen
//! actor that shows how many targets are left, plays the room's sound and lets one or two
//! [ground minions](super::minions::ground) loose on the player.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerbossinterior_entrypoint_0` | [`entry`] |
//! | `func_8080000C_chdiggerbossinterior` | [`first_update`] |
//! | `func_8080002C_chdiggerbossinterior` | [`update`] |
//! | `func_808000F4_chdiggerbossinterior` | [`on_message`] |
//! | `func_80800178_chdiggerbossinterior` | [`spawn_minion`] |
//!
//! - **The kind index** of the actor's presentation word is the countdown to the minions' chase. It
//!   is tested before it is counted down and has four bits, so that it wraps: the minions are sent
//!   after the player again every sixteenth frame.
//! - **`func_80800178` returns its first argument** in the C, the room's own actor, and
//!   `func_808000F4` goes on with it under the name of the minion. The port returns nothing.
//! - The descriptor's standard slots, the path follower's empty hook (`func_80102EC0`) and the spawn
//!   (`func_80107C2C`), are not named here.

use super::minions::set_landed;
use crate::actor_ids::{GROUND_MINION, HAG1_INTERIOR};
use crate::actors::enemies::ai::walker::{Walker, target_main_player};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindFlags, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::{first_of_id, next_of_id};
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::NodeProp;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_render::gfx::display_list::DisplayList;

#[cfg(test)]
mod tests;

/// The descriptor (`D_80800230_chdiggerbossinterior`).
pub const DESCRIPTOR: KindDataRef = kind_data(383, 0x8080_0230);

/// The state in which the room counts down to the chase; before it, in state 1, it waits for the
/// map.
pub const RELEASING: AnimationIndex = AnimationIndex(2);

/// The targets of the room: the flag of the first, and how many there are.
const TARGETS_HIT: GameFlag = GameFlag(0xA4F);
const TARGETS: i32 = 2;
/// The counter of the targets that are left.
const TARGET_COUNTER: HudItem = HudItem(0x10B);
/// The frames from the spawn to the chase.
const CHASE_DELAY: u32 = 1;

/// The props that mark where the minions come from: their id, and the selectors of the first
/// minion's and of the second's.
const MINION_PROP: i32 = 0x154;
const FIRST_MINION: i32 = 0x32;
const SECOND_MINION: i32 = 0x33;
/// The minions' placement value and the lighting options they are drawn with.
const MINION_PLACEMENT: u32 = 100;
const MINION_LIGHTING: KindFlags = KindFlags {
    first: 0x2000_2000,
    second: 0,
};

/// The callees of the room that leave the content: one method each, named as the port item it stands
/// for.
pub trait InteriorServices: ActorWorld {
    /// `func_800FE850`: keeps the theme's phase across the next map change
    /// (`Music::keep_theme_phase`; the music is the host's).
    fn keep_theme_phase(&mut self);

    /// `func_800D2498`: shows a counter (`ui::show_counter`; bound `UiState + UiWorld`).
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);

    /// `func_800DA980`: how many of a row of progress flags are set
    /// (`ProgressWorld::count_progress_flags`; bound `ProgressWorld`).
    fn count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32;

    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound, here one
    /// without a position (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;

    /// `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`;
    /// bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `_subaddiemarker_entrypoint_1`: the props with an id and a selector
    /// (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
    fn props_of_id_and_selector(&mut self, id: i32, selector: i32) -> Vec<FoundProp>;

    /// `func_80108658`: the lighting options of an actor (`spawn::set_lighting_options`; bound
    /// `ResourceWorld`).
    fn set_lighting_options(
        &mut self,
        actor: ActorIndex,
        flags: KindFlags,
        placement: Option<&NodeProp>,
    );

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the functions of the room need of the world.
pub trait InteriorWorld: InteriorServices + ContentWorld {}

impl<W: InteriorServices + ContentWorld> InteriorWorld for W {}

/// The ROM content of the room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InteriorData {
    /// `D_80800278_chdiggerbossinterior`: the sound of the room.
    pub ambience: SoundDesc,
}

/// The room's first update: the music goes on where it is after the way back to the arena.
#[doc(alias = "func_8080000C_chdiggerbossinterior")]
pub fn first_update<W: InteriorWorld>(world: &mut W, _actor: ActorIndex) {
    world.keep_theme_phase();
}

/// A frame of the room: the counter, the sound and the countdown to the minions' chase.
#[doc(alias = "func_8080002C_chdiggerbossinterior")]
pub fn update<W: InteriorWorld>(world: &mut W, actor: ActorIndex) {
    let left = TARGETS - world.count_progress_flags(TARGETS_HIT, TARGETS);
    world.show_counter(TARGET_COUNTER, left as u32, 0);
    let ambience = world.content().bosses.hag1_interior.ambience;
    world.update_loop_sound(actor, None, true, ambience);
    let this = world.actors_mut().get_mut(actor);
    if this.territory.kind_state() != RELEASING.0 {
        return;
    }
    let countdown = this.presentation.kind_index();
    this.presentation.set_kind_index(countdown.wrapping_sub(1));
    if countdown == 0 {
        send_minions_after_player(world);
    }
}

/// Makes the main player the target of every ground minion.
fn send_minions_after_player<W: InteriorWorld>(world: &mut W) {
    let id = i32::from(GROUND_MINION.0);
    let Some((first, mut cursor)) = first_of_id(world.framework(), id) else {
        return;
    };
    let mut next = Some(first);
    while let Some(minion) = next {
        target_main_player::<W, Walker>(world, minion);
        next = next_of_id(world.framework(), id, &mut cursor);
    }
}

/// The room's message: when the map is there, the minions come, a second one if a target has been
/// hit already. Answers whether it took the message.
///
/// # Panics
///
/// As [`spawn_minion`].
#[doc(alias = "func_808000F4_chdiggerbossinterior")]
pub fn on_message<W: InteriorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::MAP_LOADED {
        return 0;
    }
    spawn_minion(world, FIRST_MINION);
    if world.count_progress_flags(TARGETS_HIT, TARGETS) > 0 {
        spawn_minion(world, SECOND_MINION);
    }
    world.start_animation(actor, RELEASING);
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_kind_index(CHASE_DELAY);
    1
}

/// Spawns a ground minion, as one that has landed already, at the prop with a selector; nothing
/// without the prop.
///
/// # Panics
///
/// If the minion does not spawn (the original writes through the null pointer).
#[doc(alias = "func_80800178_chdiggerbossinterior")]
pub fn spawn_minion<W: InteriorWorld>(world: &mut W, selector: i32) {
    let found = world.props_of_id_and_selector(MINION_PROP, selector);
    let Some(place) = found.first() else {
        return;
    };
    let yaw = truncate_to_i32(place.yaw);
    let minion = spawn_at_point(world, GROUND_MINION, &place.position, yaw)
        .expect("interior: minion spawn failed");
    let body = world.actors_mut().get_mut(minion);
    set_landed(body, true);
    body.behaviour.set_in_snapshot(false);
    body.behaviour.set_placement_value(MINION_PLACEMENT);
    body.set_scale(place.scale);
    world.set_lighting_options(minion, MINION_LIGHTING, None);
}

/// The room's descriptor.
pub fn info<W: InteriorWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_INTERIOR,
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(W::set_standard_draw),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the room: the descriptor and the hooks.
#[doc(alias = "chdiggerbossinterior_entrypoint_0")]
pub fn entry<W: InteriorWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}

/// The room with the actor id it is registered under.
pub fn interior_kinds<W: InteriorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(HAG1_INTERIOR, entry::<W>())]
}
