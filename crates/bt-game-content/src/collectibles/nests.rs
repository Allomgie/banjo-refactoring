//! The nests (`overlays/ch/nests.c`, overlay `chnests`, 47 functions): the ammo and note pickups of
//! all worlds, 13 kinds over one table of 14 nest types. The egg nests (seven kinds) and the feather
//! nests (two) give a row's ammo when touched, show a first-time text and then vanish for good or, by
//! their variant, for a random time; the note nests (two: a note and a treble clef) are items of the
//! registry's category 6; the two cycling nests change their type over time to one whose ability the
//! player has learned. The eggs and the feathers each share one animation (three messages).
//!
//! | Original | Rust |
//! |---|---|
//! | `chnests_entrypoint_0` to `_12` | the `<kind>_entry` / `<kind>_info` pairs of the 13 kinds |
//! | `chnests_entrypoint_13` | [`nest_value`] |
//! | `func_80800000_chnests` | [`set_up`] |
//! | `func_80800098_chnests` | [`special_first_update`] |
//! | `func_808000E8_chnests` | [`show_first_time_text`] |
//! | `func_80800144_chnests` | [`give_reward`] |
//! | `func_808001F0_chnests` | [`take`] |
//! | `func_808002E0_chnests` | [`hide`] |
//! | `func_80800324_chnests` | [`take_and_hide`] |
//! | `func_8080034C_chnests` | [`reappear`] |
//! | `func_808003AC_chnests` | [`update`] |
//! | `func_808003F4_chnests` | [`on_message`] |
//! | `func_80800670_chnests` | [`take_note`] |
//! | `func_808006C4_chnests` | [`note_first_update`] |
//! | `func_808007C8_chnests` | [`note_update`] |
//! | `func_8080082C_chnests` | [`draw_note`] |
//! | `func_80800898_chnests` | [`draw_nest`] |
//! | `func_8080093C_chnests`, `func_808009D4_chnests` | [`apply_egg_animation`], [`apply_feather_animation`] |
//! | `func_80800960_chnests`, `func_808009F8_chnests`, `func_80800A6C_chnests` | [`nothing_on_removal`] |
//! | `func_80800968_chnests`, `func_80800A00_chnests` | [`draw_nest_with_row_part`] (the two are copies) |
//! | `func_80800A74_chnests` | [`next_learned_row`] |
//! | `func_80800B4C_chnests` | [`restart_cycle`] |
//! | `func_80800B80_chnests` | [`cycle_if_flagged`] |
//! | `func_80800BA0_chnests` | [`set_row`] |
//! | `func_80800BD8_chnests` | [`cycle_first_update`] |
//! | `func_80800C3C_chnests` | [`cycle_update`] |
//! | `func_80800D8C_chnests` | [`draw_cycling`] |
//! | `func_80800ED8_chnests`, `func_80800F08_chnests` | [`cycling_egg_first_update`], [`cycling_feather_first_update`] |
//! | `func_80801014_chnests`, `func_808010A0_chnests` | [`is_egg_kind`], [`is_feather_kind`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The EEPROM check.** The reward of a touch is given only if the high byte of the EEPROM
//!   word `_gleeprom_entrypoint_0` is 16 (the check of a save's tamper state); the port has no such
//!   state and gives the reward without the check (plan C4, C11; DEVIATIONS §3).
//! - **\[D\] The toucher.** `func_80800324` and `func_80800670` call the reward without the toucher;
//!   the register still holds it, so the original gives to the toucher as well (Q-5a5-10): the
//!   callers pass it on.
//! - **\[D\] Calls without an argument.** The original calls `func_80800000` (from `func_80800098`),
//!   `func_8010A570` (from `func_808002E0`) and `_subaddiefade_entrypoint_2` (from `func_8080034C`
//!   and the cycle) without the argument; the actor stays in its register, and the port passes it.
//! - **\[D\] The yaw interrupt.** The special nest sends its yaw as the interrupt's value; the
//!   original passes the word of the local array that holds the actor's yaw (`actorData[12]`, +0x48).
//! - **The kind's views.** Lifecycle bit 16 (`visible`) is set while the nest is there; bit 20
//!   (`kind_latch`) marks a nest that cycles; the id bits 8..0 (`kind_value`) hold the cycle's next
//!   row; the behaviour bit 27 (`animates`) is the note's "it spins"; the presentation bits 17..16 are
//!   the fade state, bits 7..6 the alpha mode of the cross-fade.
//! - **\[O\] Glitch candidates.** A row index outside the table (a marker kind that no row names
//!   never reaches the kinds; a cycle from the last rows would) reads past the table's end in the
//!   original; the port panics on the index. A note nest whose variant is outside 1 to 17 is deleted.

pub mod shared;
#[cfg(test)]
pub(crate) mod tests;

use bt_core::math::float::truncate_to_i32;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::set_target_classes;
use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::AssetRef;
use bt_game_core::actors::framework::{KindEntry, KindState, local_mut};
use bt_game_core::actors::player::{AbilityId, InterruptId};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayerMask;
use bt_render::gfx::display_list::DisplayList;

use self::shared::NestsServices;
use super::pickups::shared::kind_entry;

/// The overlay `chnests`'s place in the overlay table.
const OVERLAY: u16 = 191;

/// The actor ids of the 13 kinds, in the order of the original's getters.
pub const BLUE_EGG_NEST: ActorId = ActorId(0x1C8);
pub const FIRE_EGG_NEST: ActorId = ActorId(0x1C9);
pub const GRENADE_EGG_NEST: ActorId = ActorId(0x1CA);
pub const ICE_EGG_NEST: ActorId = ActorId(0x1CB);
pub const CLOCKWORK_EGG_NEST: ActorId = ActorId(0x1CC);
/// The nest that gives through the yaw interrupt, when the player carries the egg kind 7.
pub const SPECIAL_NEST: ActorId = ActorId(0x1CD);
/// The nest whose reward is the unnamed item 0x45.
pub const ITEM_45_NEST: ActorId = ActorId(0x2B8);
pub const RED_FEATHER_NEST: ActorId = ActorId(0x1CE);
pub const GOLD_FEATHER_NEST: ActorId = ActorId(0x1CF);
pub const NOTE_NEST: ActorId = ActorId(0x1D7);
pub const TREBLE_CLEF_NEST: ActorId = ActorId(0x1D8);
pub const CYCLING_EGG_NEST: ActorId = ActorId(0x1E9);
pub const CYCLING_FEATHER_NEST: ActorId = ActorId(0x4A6);

/// Where the descriptors lie (`D_808011E8_chnests` and the twelve after it, 0x48 bytes apart).
const DESCRIPTORS: [u32; 13] = [
    0x8080_11E8,
    0x8080_1230,
    0x8080_1278,
    0x8080_12C0,
    0x8080_1308,
    0x8080_1350,
    0x8080_1398,
    0x8080_13E0,
    0x8080_1428,
    0x8080_1470,
    0x8080_14B8,
    0x8080_1500,
    0x8080_1548,
];

/// The number of nest types, the rows of the table.
pub const ROWS: usize = 14;

/// The marker kinds of the note and the treble clef rows, and of the special row.
const NOTE_MARKER_KIND: u32 = 0x1D9;
const TREBLE_CLEF_MARKER_KIND: u32 = 0x1DA;
const SPECIAL_MARKER_KIND: u32 = 0x1D4;
/// The marker kinds the cycling nests start with: the blue egg's and the red feather's.
const BLUE_EGG_MARKER_KIND: u32 = 0x1CE;
const RED_FEATHER_MARKER_KIND: u32 = 0x1D5;

/// The placement value of a nest that vanishes for good; the next three are the variants that come
/// back after the three respawn ranges; a note's variant is its number in the world plus 50.
const BASE_VARIANT: i32 = 0x32;
const NOTE_BASE: i32 = 50;
const NOTE_VARIANTS: i32 = 18;

/// The state in which a taken nest waits to come back (the kind's state, which the original
/// starts as an animation).
const WAITING: u32 = 4;
/// The state a nest comes back in for a message that makes it reappear.
const REAPPEARS: i32 = 1;
/// The note's spinning state.
const SPINNING: u32 = 2;

/// The animations the eggs and the feathers share.
const EGG_ANIMATION: SharedAnimation = SharedAnimation(0);
const FEATHER_ANIMATION: SharedAnimation = SharedAnimation(1);

/// The yaw interrupt of the special nest.
const YAW_INTERRUPT: InterruptId = InterruptId(0x5F);
/// The hit sources the nests ignore (`func_80109EEC`).
const IGNORED_HIT_SOURCES: u32 = 0x44;
/// The part of a nest's model a part selector turns on.
const PART_ON: i32 = 1;
/// The draw layer a cycling nest is in after it has changed its type.
const CYCLED_LAYERS: u8 = 1;

/// The time the cross-fade of a cycling nest takes, and the alpha's range.
const CROSS_FADE: f32 = 0.25;
const OPAQUE: u32 = 255;
/// The alpha modes of the cross-fade's two draws (the render mode, presentation bits 15..14: 2 and 1).
const OLD_TYPE_MODE: u32 = 2;
const NEW_TYPE_MODE: u32 = 1;

/// The phases of a cycling nest (local word 6).
mod phase {
    /// Waiting for the time to change.
    pub const WAITING: i32 = 0;
    /// The cross-fade to the next type.
    pub const FADING: i32 = 1;
    /// Hidden after a take, waiting to come back.
    pub const HIDDEN: i32 = 2;
}

/// One nest type, a row of `D_80801118_chnests` (0xE bytes). The separators between the groups of
/// types the cycle walks have the marker ids -1 and -2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NestRow {
    /// The marker kind the row stands for (+0x00).
    pub marker_id: i16,
    /// The ability whose learning allows the type in a cycle, 0 for none (+0x02).
    pub ability_flag: i16,
    /// The sparkle kind of a take, 0 for none (+0x04).
    pub sparkle: i16,
    /// The track of a take, 0 for none (+0x06).
    pub sound: i16,
    /// The first-time text of a take (+0x08).
    pub dialog_flag: Option<GameFlag>,
    /// The item the player gets, 0 for none (+0x0A).
    pub reward: u8,
    /// How many of it; for a note row the value of the nest (+0x0B).
    pub amount: u8,
    /// The part of the model the type shows (+0x0C).
    pub map_part: u8,
}

/// The nests' ROM content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NestsData {
    /// The 14 nest types (`D_80801118_chnests`).
    pub rows: [NestRow; ROWS],
    /// The three ranges the time of a respawn is drawn from, in seconds (`D_808011DC_chnests`).
    pub respawn: [(i16, i16); 3],
}

/// The state of a nest in its local block (words 0 to 6).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nest {
    /// Word 0: the state the nest comes back in.
    pub saved_state: i32,
    /// Word 1: the row of the nest's type.
    pub row: u32,
    /// Word 2: a note nest's number in the registry.
    pub note: u32,
    /// Word 3: the map section the nest lies in, -1 for none.
    pub section: i32,
    /// Word 4: a cycling nest's shortest wait; a note's yaw it is drawn with.
    pub a: f32,
    /// Word 5: a cycling nest's longest wait; a note's spin speed.
    pub b: f32,
    /// Word 6: a cycling nest's phase (the `phase` constants).
    pub phase: i32,
}

impl KindState for Nest {}

/// `chnests_entrypoint_13`: the value of the nest type with a marker id: the amount of its row, 0
/// for an unknown id. The registry asks it for the notes' counts.
#[doc(alias = "chnests_entrypoint_13")]
pub fn nest_value(data: &NestsData, marker_id: i32) -> u8 {
    data.rows
        .iter()
        .find(|row| i32::from(row.marker_id) == marker_id)
        .map_or(0, |row| row.amount)
}

/// The nest state of an actor (made from the zeroed block on first use).
fn nest<W: NestsServices>(world: &mut W, actor: ActorIndex) -> Nest {
    *local_mut::<W, Nest>(world, actor)
}

/// The row of the nest's type.
///
/// # Panics
///
/// If the nest's row is outside the table.
fn row_of<W: NestsServices>(world: &mut W, actor: ActorIndex) -> NestRow {
    let row = nest(world, actor).row as usize;
    world.content().collectibles.nests.rows[row]
}

/// The marker kind of the actor's marker (`unk24 >> 22`).
///
/// # Panics
///
/// If the actor has no marker.
fn marker_kind<W: NestsServices>(world: &W, actor: ActorIndex) -> u32 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("nests: an actor without a marker");
    world.markers().get(marker).packed.kind()
}

/// `func_80801014_chnests`: whether the actor is of one of the egg kinds (the cycling egg too).
#[doc(alias = "func_80801014_chnests")]
pub fn is_egg_kind(id: ActorId) -> bool {
    [
        BLUE_EGG_NEST,
        FIRE_EGG_NEST,
        GRENADE_EGG_NEST,
        ICE_EGG_NEST,
        CLOCKWORK_EGG_NEST,
        SPECIAL_NEST,
        ITEM_45_NEST,
        CYCLING_EGG_NEST,
    ]
    .contains(&id)
}

/// `func_808010A0_chnests`: whether the actor is of one of the feather kinds (the cycling feather
/// too).
#[doc(alias = "func_808010A0_chnests")]
pub fn is_feather_kind(id: ActorId) -> bool {
    [RED_FEATHER_NEST, GOLD_FEATHER_NEST, CYCLING_FEATHER_NEST].contains(&id)
}

/// `func_80800000_chnests`: the first update: looks the nest's type up by its marker's kind: an
/// unknown kind deletes the nest, a known one is placed in its map section.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800000_chnests")]
pub fn set_up<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    let kind = marker_kind(world, actor);
    let row = world
        .content()
        .collectibles
        .nests
        .rows
        .iter()
        .position(|row| i64::from(row.marker_id) == i64::from(kind));
    let Some(row) = row else {
        world.mark_for_deletion(actor);
        return;
    };
    let section = world.section_of(actor);
    let state = local_mut::<W, Nest>(world, actor);
    state.row = row as u32;
    state.section = section;
    if section != -1 {
        world.probe_section_floor(actor, section, false);
    }
}

/// `func_80800098_chnests`: the first update of the special nest: the nest is set up; outside a
/// multiplayer game, with the egg kind 7 selected, it is taken at once and hides.
#[doc(alias = "func_80800098_chnests")]
pub fn special_first_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    set_up(world, actor);
    if !world.in_multiplayer() {
        let player = world.main_player();
        if world.has_egg_kind_7(player) {
            hide(world, actor);
        }
    }
}

/// `func_808000E8_chnests`: the nest's first-time text, if its row has one and the player has not
/// seen it.
#[doc(alias = "func_808000E8_chnests")]
pub fn show_first_time_text<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of(world, actor);
    if let Some(flag) = row.dialog_flag
        && !world.flag_is_set(flag)
    {
        world.first_time_dialog(flag, 0);
    }
}

/// `func_80800144_chnests`: the reward of a take: the row's sparkle at the nest, its track, and its
/// item to the player of the toucher's marker.
#[doc(alias = "func_80800144_chnests")]
pub fn give_reward<W: NestsServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let row = row_of(world, actor);
    let position = world.actors().get(actor).position;
    if row.sparkle != 0 {
        world.sparkle(&position, i32::from(row.sparkle));
    }
    if row.sound != 0 {
        world.start_track(i32::from(row.sound));
    }
    if row.reward != 0 {
        let player = world.markers().get(toucher).player();
        world.give_item(player, i32::from(row.reward), i32::from(row.amount));
    }
}

/// `func_808001F0_chnests`: a take: the reward and the text; a nest of the variants 1 to 3 hides
/// for a time drawn from the variant's range and waits (state 4), the others (variant 0) are
/// deleted with their marker.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_808001F0_chnests")]
pub fn take<W: NestsServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("nests: an actor without a marker");
    let variant = world.actors().get(actor).behaviour.placement_value() as i32 - BASE_VARIANT;
    give_reward(world, actor, toucher);
    show_first_time_text(world, actor);
    match variant {
        1..=3 => {
            let (low, high) = world.content().collectibles.nests.respawn[variant as usize - 1];
            let time = world.next_float_in(f32::from(low), f32::from(high));
            let this = world.actors_mut().get_mut(actor);
            this.timer = time;
            this.lifecycle.set_visible(false);
            world.set_collidable(actor, false);
            world.actors_mut().get_mut(actor).set_active(true);
            world.reset_activity_radius(actor, true);
            let state = world.actors().get(actor).territory.kind_state();
            local_mut::<W, Nest>(world, actor).saved_state = state as i32;
            world.start_state(actor, AnimationIndex(WAITING));
            cycle_if_flagged(world, actor);
        }
        _ => world.mark_marker_for_deletion(marker),
    }
}

/// `func_808002E0_chnests`: hides the nest without a reward: not there, not collidable, the state
/// kept; it waits (state 4).
#[doc(alias = "func_808002E0_chnests")]
pub fn hide<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_visible(false);
    world.set_collidable(actor, false);
    let state = world.actors().get(actor).territory.kind_state();
    local_mut::<W, Nest>(world, actor).saved_state = state as i32;
    world.start_state(actor, AnimationIndex(WAITING));
}

/// `func_80800324_chnests`: the reward, then the nest hides.
#[doc(alias = "func_80800324_chnests")]
pub fn take_and_hide<W: NestsServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    give_reward(world, actor, toucher);
    hide(world, actor);
}

/// `func_8080034C_chnests`: the nest comes back: it fades in, is collidable and there again, and
/// its state is the one it kept.
#[doc(alias = "func_8080034C_chnests")]
pub fn reappear<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).start_fade_in();
    world.actors_mut().get_mut(actor).set_active(false);
    world.reset_activity_radius(actor, false);
    world.set_collidable(actor, true);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_visible(true);
    let state = nest(world, actor).saved_state;
    world.start_state(actor, AnimationIndex(state as u32));
}

/// `func_808003AC_chnests`: the update: a waiting nest counts its time down and reappears when it
/// runs out.
#[doc(alias = "func_808003AC_chnests")]
pub fn update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != WAITING {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    let ran_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    if ran_out {
        reappear(world, actor);
    }
}

/// `func_808003F4_chnests`: the message hook of all nests: a touch (by a player that may collect),
/// the setting up of the shared animation by the egg and feather kinds (three messages), the
/// activation, and the order to reappear.
///
/// # Panics
///
/// On a touch by no marker.
#[doc(alias = "func_808003F4_chnests")]
pub fn on_message<W: NestsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let id = world.actors().get(actor).ids.actor_id();
    match message {
        Message::TOUCHED => {
            let toucher = word_marker(argument as u32).expect("nests: touched by no marker");
            let player = world.markers().get(toucher).player();
            if !world.state_lacks_trait_200000(player) {
                return 0;
            }
            match marker_kind(world, actor) {
                NOTE_MARKER_KIND | TREBLE_CLEF_MARKER_KIND => take_note(world, actor, toucher),
                SPECIAL_MARKER_KIND => {
                    let yaw = world.actors().get(actor).rotation.y;
                    world.send_interrupt_with_value(player, YAW_INTERRUPT, yaw);
                    if world.actors().get(actor).behaviour.placement_value() as i32 == BASE_VARIANT
                    {
                        take(world, actor, toucher);
                    } else {
                        take_and_hide(world, actor, toucher);
                    }
                }
                _ => take(world, actor, toucher),
            }
            1
        }
        Message::PRE_DRAW => {
            if is_egg_kind(id) {
                apply_egg_animation(world, actor, AssetRef(argument as u32));
                return 1;
            }
            if is_feather_kind(id) {
                apply_feather_animation(world, actor, AssetRef(argument as u32));
            }
            1
        }
        Message::ACTIVATED => {
            if id != CYCLING_EGG_NEST && id != CYCLING_FEATHER_NEST {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
            1
        }
        Message::RESOURCES_ACQUIRED => {
            if is_egg_kind(id) {
                world.acquire_shared(EGG_ANIMATION);
                return 1;
            }
            if is_feather_kind(id) {
                world.acquire_shared(FEATHER_ANIMATION);
            }
            1
        }
        Message::RESOURCES_RELEASED => {
            if is_egg_kind(id) {
                world.release_shared(EGG_ANIMATION);
                return 1;
            }
            if is_feather_kind(id) {
                world.release_shared(FEATHER_ANIMATION);
            }
            1
        }
        Message::REAPPEAR => {
            reappear(world, actor);
            world.start_state(actor, AnimationIndex(REAPPEARS as u32));
            1
        }
        _ => 0,
    }
}

/// `func_80800670_chnests`: a take of a note nest: the reward and the text; the note is collected
/// in the registry and the nest is deleted.
#[doc(alias = "func_80800670_chnests")]
pub fn take_note<W: NestsServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    give_reward(world, actor, toucher);
    show_first_time_text(world, actor);
    let note = nest(world, actor).note;
    world.mark_collected(CollectibleRef::new(note, CollectibleCategory::NOTES));
    world.mark_for_deletion(actor);
}

/// `func_808006C4_chnests`: the first update of a note nest: its number in the registry is the
/// notes before the level plus its variant; a collected note deletes the nest; the others are set
/// up and spin with a random speed and direction from a random yaw.
#[doc(alias = "func_808006C4_chnests")]
pub fn note_first_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    let variant = world.actors().get(actor).behaviour.placement_value() as i32 - NOTE_BASE;
    if variant <= 0 || variant >= NOTE_VARIANTS {
        world.mark_for_deletion(actor);
        return;
    }
    let level = world.current_level();
    let before = world.notes_before_world(CollectibleCategory::NOTES, level);
    let note = (before + variant) as u32;
    local_mut::<W, Nest>(world, actor).note = note;
    if world.collected_state(CollectibleRef::new(note, CollectibleCategory::NOTES)) != 0 {
        world.mark_for_deletion(actor);
        return;
    }
    set_up(world, actor);
    let yaw = world.actors().get(actor).rotation.y;
    local_mut::<W, Nest>(world, actor).a = yaw;
    let sign = if world.chance(0.5) { -1.0 } else { 1.0 };
    let speed = world.next_float_in(540.0, 630.0) * sign;
    local_mut::<W, Nest>(world, actor).b = speed;
    let start = world.next_float_in(0.0, 360.0);
    world.actors_mut().get_mut(actor).rotation.y = start;
}

/// `func_808007C8_chnests`: the update of a note nest: a spinning note turns by its speed; it does
/// not stay active.
#[doc(alias = "func_808007C8_chnests")]
pub fn note_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    if this.territory.kind_state() == SPINNING && this.behaviour.animates() {
        let speed = nest(world, actor).b;
        let delta = world.frame_delta();
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y += speed * delta;
        this.set_active(false);
    }
}

/// `func_8080082C_chnests`: the draw of a note nest: the nest's model, drawn at the yaw of word 4,
/// then the standard draw; a spinning note on screen is active.
#[doc(alias = "func_8080082C_chnests")]
pub fn draw_note<W: NestsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let yaw = nest(world, actor).a;
    if draw_nest(world, actor, yaw) {
        world.set_standard_draw(actor, list);
        let this = world.actors_mut().get_mut(actor);
        if this.activity.drawn_this_frame() && this.territory.kind_state() == SPINNING {
            this.set_active(true);
        }
    }
}

/// `func_80800898_chnests`: draws the nests' model at the actor's place turned by `yaw` about the
/// vertical, with the actor's alpha; whether it was drawn.
#[doc(alias = "func_80800898_chnests")]
pub fn draw_nest<W: NestsServices>(world: &mut W, actor: ActorIndex, yaw: f32) -> bool {
    let alpha = world.actors().get(actor).alpha();
    world.draw_nest_model(actor, yaw, alpha)
}

/// `func_8080093C_chnests`: the egg kinds' pose with the shared animation, in the pre-draw.
#[doc(alias = "func_8080093C_chnests")]
pub fn apply_egg_animation<W: NestsServices>(world: &mut W, actor: ActorIndex, model: AssetRef) {
    world.apply_shared(actor, EGG_ANIMATION, model);
}

/// `func_808009D4_chnests`: the feather kinds' pose with the shared animation, in the pre-draw.
#[doc(alias = "func_808009D4_chnests")]
pub fn apply_feather_animation<W: NestsServices>(
    world: &mut W,
    actor: ActorIndex,
    model: AssetRef,
) {
    world.apply_shared(actor, FEATHER_ANIMATION, model);
}

/// `func_80800960_chnests`, `func_808009F8_chnests`, `func_80800A6C_chnests`: the removal of the
/// egg, feather and cycling kinds; it does nothing, so the descriptors' slot stays empty.
#[doc(alias = "func_80800960_chnests")]
#[doc(alias = "func_808009F8_chnests")]
#[doc(alias = "func_80800A6C_chnests")]
pub fn nothing_on_removal() {}

/// The part selector of a row's model part, with the others cleared.
fn select_part<W: NestsServices>(world: &mut W, part: u8) {
    world.clear_part_selectors();
    world.set_part_selector(i32::from(part), PART_ON);
}

/// `func_80800968_chnests` and `func_80800A00_chnests` (copies of each other): the draw of an egg or
/// feather nest: the model at the actor's yaw, then the row's part with the draw that sets itself
/// up by message.
#[doc(alias = "func_80800968_chnests")]
#[doc(alias = "func_80800A00_chnests")]
pub fn draw_nest_with_row_part<W: NestsServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let yaw = world.actors().get(actor).rotation.y;
    if draw_nest(world, actor, yaw) {
        let part = row_of(world, actor).map_part;
        select_part(world, part);
        world.draw_with_message_setup(actor, list);
    }
}

/// `func_80800A74_chnests`: the next row after `row` whose type the player may have: from the next
/// row on, at a group's end (a separator -1 after a row that is none) back to the group's start;
/// the first row that has no ability flag or whose ability is learned; the row itself if no other
/// qualifies.
///
/// # Panics
///
/// If the walk leaves the table (a row of the last group).
///
/// A walk that would never end in the original (see the deviation below) answers `row`.
#[doc(alias = "func_80800A74_chnests")]
pub fn next_learned_row<W: NestsServices>(world: &mut W, row: usize) -> usize {
    let rows = world.content().collectibles.nests.rows;
    let start = rows[row].marker_id;
    let mut index = row + 1;
    // [D] The original never ends when the walk starts at a group's first row and no ability is learned (it
    // comes back to that row through the separator without the start test); the port gives up after one
    // step per table row and answers the row itself (DEVIATIONS).
    let mut steps = 0;
    while start != rows[index].marker_id {
        if steps == rows.len() {
            return row;
        }
        steps += 1;
        if rows[index].marker_id == -1 && index > 0 && rows[index - 1].marker_id != -1 {
            loop {
                index -= 1;
                if index == 0 || rows[index - 1].marker_id == -1 {
                    break;
                }
            }
        }
        let flag = rows[index].ability_flag;
        if flag == 0 || world.ability_learned(AbilityId(i32::from(flag))) {
            break;
        }
        index += 1;
    }
    index
}

/// `func_80800B4C_chnests`: restarts the cycle: the time until the next change is drawn between
/// words 4 and 5, and the phase is waiting.
#[doc(alias = "func_80800B4C_chnests")]
pub fn restart_cycle<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    let Nest { a, b, .. } = nest(world, actor);
    let time = world.next_float_in(a, b);
    world.actors_mut().get_mut(actor).timer = time;
    local_mut::<W, Nest>(world, actor).phase = phase::WAITING;
}

/// `func_80800B80_chnests`: a nest that cycles (its lifecycle bit 20) goes to the hidden phase.
#[doc(alias = "func_80800B80_chnests")]
pub fn cycle_if_flagged<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.kind_latch() {
        local_mut::<W, Nest>(world, actor).phase = phase::HIDDEN;
    }
}

/// `func_80800BA0_chnests`: switches the nest to the type of `row`: the row and the marker's kind.
///
/// # Panics
///
/// If the actor has no marker, or the row is outside the table.
#[doc(alias = "func_80800BA0_chnests")]
pub fn set_row<W: NestsServices>(world: &mut W, actor: ActorIndex, row: usize) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("nests: an actor without a marker");
    local_mut::<W, Nest>(world, actor).row = row as u32;
    let kind = world.content().collectibles.nests.rows[row].marker_id;
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_kind(i32::from(kind) as u32);
}

/// `func_80800BD8_chnests`: the first update of a cycling nest: the marker's kind is the start type's,
/// the nest is set up, it cycles with the waits between `a` and `b` seconds.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800BD8_chnests")]
pub fn cycle_first_update<W: NestsServices>(
    world: &mut W,
    actor: ActorIndex,
    marker_kind: u32,
    a: f32,
    b: f32,
) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("nests: an actor without a marker");
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_kind(marker_kind);
    set_up(world, actor);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(true);
    let state = local_mut::<W, Nest>(world, actor);
    state.a = a;
    state.b = b;
    restart_cycle(world, actor);
}

/// `func_80800ED8_chnests`: the first update of the cycling egg nest: it starts as the blue egg.
#[doc(alias = "func_80800ED8_chnests")]
pub fn cycling_egg_first_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    cycle_first_update(world, actor, BLUE_EGG_MARKER_KIND, 1.0, 1.0);
}

/// `func_80800F08_chnests`: the first update of the cycling feather nest: it starts as the red
/// feather.
#[doc(alias = "func_80800F08_chnests")]
pub fn cycling_feather_first_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    cycle_first_update(world, actor, RED_FEATHER_MARKER_KIND, 1.0, 1.0);
}

/// `func_80800C3C_chnests`: the update of a cycling nest. Waiting: once the fade is over and the
/// time is out, the next type the player has learned is chosen; the same type restarts the wait,
/// another one starts the cross-fade (a quarter second). Fading: when it is over the nest has the
/// new type and is in the draw layer 1. Hidden: when the time is out the nest fades back in.
#[doc(alias = "func_80800C3C_chnests")]
pub fn cycle_update<W: NestsServices>(world: &mut W, actor: ActorIndex) {
    match nest(world, actor).phase {
        phase::WAITING => {
            let this = world.actors().get(actor);
            if this.presentation.fade_state() == FadeState::None && step_timer_of(world, actor) {
                let row = nest(world, actor).row as usize;
                let next = next_learned_row(world, row);
                let this = world.actors_mut().get_mut(actor);
                this.ids.set_kind_value(next as u32);
                if this.ids.kind_value() == row as u32 {
                    restart_cycle(world, actor);
                    return;
                }
                this.timer = CROSS_FADE;
                local_mut::<W, Nest>(world, actor).phase = phase::FADING;
            }
        }
        phase::FADING => {
            if step_timer_of(world, actor) {
                let next = world.actors().get(actor).ids.kind_value();
                set_row(world, actor, next as usize);
                restart_cycle(world, actor);
                set_target_classes(world.framework_mut(), actor, DrawLayerMask(CYCLED_LAYERS));
            }
        }
        phase::HIDDEN if step_timer_of(world, actor) => {
            world.actors_mut().get_mut(actor).start_fade_in();
            world.set_collidable(actor, true);
            world.reset_activity_radius(actor, false);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(true);
            let state = nest(world, actor).saved_state;
            world.start_state(actor, AnimationIndex(state as u32));
            restart_cycle(world, actor);
        }
        _ => {}
    }
}

/// Steps the actor's timer down by the frame time: whether it ran out.
fn step_timer_of<W: NestsServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let ran_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    ran_out
}

/// `func_80800D8C_chnests`: the draw of a cycling nest: the model, then the part of its row; during
/// the cross-fade the old row's part and the new row's are drawn one over the other, the old one
/// with the alpha of the time left and the new one with the rest.
#[doc(alias = "func_80800D8C_chnests")]
pub fn draw_cycling<W: NestsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let yaw = world.actors().get(actor).rotation.y;
    if !draw_nest(world, actor, yaw) {
        return;
    }
    let state = nest(world, actor);
    let part = world.content().collectibles.nests.rows[state.row as usize].map_part;
    select_part(world, part);
    if state.phase != phase::FADING {
        world.draw_with_message_setup(actor, list);
        return;
    }
    let timer = world.actors().get(actor).timer;
    let alpha = truncate_to_i32(timer / CROSS_FADE * 255.0);
    let alpha = alpha as u32;
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_render_mode(OLD_TYPE_MODE);
    this.set_alpha_and_stop_fade(alpha);
    world.draw_with_message_setup(actor, list);
    let next = world.actors().get(actor).ids.kind_value() as usize;
    let next_part = world.content().collectibles.nests.rows[next].map_part;
    select_part(world, next_part);
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_render_mode(NEW_TYPE_MODE);
    this.set_alpha_and_stop_fade(OPAQUE.wrapping_sub(alpha));
    world.draw_with_message_setup(actor, list);
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_render_mode(NEW_TYPE_MODE);
    this.set_alpha_and_stop_fade(OPAQUE);
}

/// The hooks of an egg or feather kind's descriptor with a first update of its own.
fn nest_info<W: NestsServices>(
    actor_id: ActorId,
    first_update: fn(&mut W, ActorIndex),
    draw: fn(&mut W, ActorIndex, &mut DisplayList),
) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        first_update: Some(first_update),
        update: Some(update::<W>),
        draw: Some(draw),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The hooks of a note kind's descriptor.
fn note_info<W: NestsServices>(actor_id: ActorId) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        first_update: Some(note_first_update::<W>),
        update: Some(note_update::<W>),
        draw: Some(draw_note::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The hooks of a cycling kind's descriptor.
fn cycling_info<W: NestsServices>(
    actor_id: ActorId,
    first_update: fn(&mut W, ActorIndex),
) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        first_update: Some(first_update),
        update: Some(cycle_update::<W>),
        draw: Some(draw_cycling::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the blue egg nest.
pub fn blue_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(BLUE_EGG_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the fire egg nest.
pub fn fire_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(FIRE_EGG_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the grenade egg nest.
pub fn grenade_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(GRENADE_EGG_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the ice egg nest.
pub fn ice_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(ICE_EGG_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the clockwork egg nest.
pub fn clockwork_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(
        CLOCKWORK_EGG_NEST,
        set_up::<W>,
        draw_nest_with_row_part::<W>,
    )
}

/// The descriptor of the special nest: its first update hides it for a player with the egg kind 7.
pub fn special_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(
        SPECIAL_NEST,
        special_first_update::<W>,
        draw_nest_with_row_part::<W>,
    )
}

/// The descriptor of the nest of item 0x45.
pub fn item_45_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(ITEM_45_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the red feather nest.
pub fn red_feather_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(RED_FEATHER_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the gold feather nest.
pub fn gold_feather_nest_info<W: NestsServices>() -> ActorInfo<W> {
    nest_info(GOLD_FEATHER_NEST, set_up::<W>, draw_nest_with_row_part::<W>)
}

/// The descriptor of the note nest.
pub fn note_nest_info<W: NestsServices>() -> ActorInfo<W> {
    note_info(NOTE_NEST)
}

/// The descriptor of the treble clef nest.
pub fn treble_clef_nest_info<W: NestsServices>() -> ActorInfo<W> {
    note_info(TREBLE_CLEF_NEST)
}

/// The descriptor of the cycling egg nest.
pub fn cycling_egg_nest_info<W: NestsServices>() -> ActorInfo<W> {
    cycling_info(CYCLING_EGG_NEST, cycling_egg_first_update::<W>)
}

/// The descriptor of the cycling feather nest.
pub fn cycling_feather_nest_info<W: NestsServices>() -> ActorInfo<W> {
    cycling_info(CYCLING_FEATHER_NEST, cycling_feather_first_update::<W>)
}

/// `chnests_entrypoint_0`: the blue egg nest's entry.
#[doc(alias = "chnests_entrypoint_0")]
pub fn blue_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[0], blue_egg_nest_info::<W>)
}

/// `chnests_entrypoint_1`: the fire egg nest's entry.
#[doc(alias = "chnests_entrypoint_1")]
pub fn fire_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[1], fire_egg_nest_info::<W>)
}

/// `chnests_entrypoint_2`: the grenade egg nest's entry.
#[doc(alias = "chnests_entrypoint_2")]
pub fn grenade_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[2], grenade_egg_nest_info::<W>)
}

/// `chnests_entrypoint_3`: the ice egg nest's entry.
#[doc(alias = "chnests_entrypoint_3")]
pub fn ice_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[3], ice_egg_nest_info::<W>)
}

/// `chnests_entrypoint_4`: the clockwork egg nest's entry.
#[doc(alias = "chnests_entrypoint_4")]
pub fn clockwork_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[4], clockwork_egg_nest_info::<W>)
}

/// `chnests_entrypoint_5`: the special nest's entry.
#[doc(alias = "chnests_entrypoint_5")]
pub fn special_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[5], special_nest_info::<W>)
}

/// `chnests_entrypoint_6`: the entry of the nest of item 0x45.
#[doc(alias = "chnests_entrypoint_6")]
pub fn item_45_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[6], item_45_nest_info::<W>)
}

/// `chnests_entrypoint_7`: the red feather nest's entry.
#[doc(alias = "chnests_entrypoint_7")]
pub fn red_feather_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[7], red_feather_nest_info::<W>)
}

/// `chnests_entrypoint_8`: the gold feather nest's entry.
#[doc(alias = "chnests_entrypoint_8")]
pub fn gold_feather_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[8], gold_feather_nest_info::<W>)
}

/// `chnests_entrypoint_9`: the note nest's entry.
#[doc(alias = "chnests_entrypoint_9")]
pub fn note_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[9], note_nest_info::<W>)
}

/// `chnests_entrypoint_10`: the treble clef nest's entry.
#[doc(alias = "chnests_entrypoint_10")]
pub fn treble_clef_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[10], treble_clef_nest_info::<W>)
}

/// `chnests_entrypoint_11`: the cycling egg nest's entry.
#[doc(alias = "chnests_entrypoint_11")]
pub fn cycling_egg_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[11], cycling_egg_nest_info::<W>)
}

/// `chnests_entrypoint_12`: the cycling feather nest's entry.
#[doc(alias = "chnests_entrypoint_12")]
pub fn cycling_feather_nest_entry<W: NestsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[12], cycling_feather_nest_info::<W>)
}

/// The 13 kinds of the nests, each with its actor id.
pub fn nest_kinds<W: NestsServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (BLUE_EGG_NEST, blue_egg_nest_entry()),
        (FIRE_EGG_NEST, fire_egg_nest_entry()),
        (GRENADE_EGG_NEST, grenade_egg_nest_entry()),
        (ICE_EGG_NEST, ice_egg_nest_entry()),
        (CLOCKWORK_EGG_NEST, clockwork_egg_nest_entry()),
        (SPECIAL_NEST, special_nest_entry()),
        (ITEM_45_NEST, item_45_nest_entry()),
        (RED_FEATHER_NEST, red_feather_nest_entry()),
        (GOLD_FEATHER_NEST, gold_feather_nest_entry()),
        (NOTE_NEST, note_nest_entry()),
        (TREBLE_CLEF_NEST, treble_clef_nest_entry()),
        (CYCLING_EGG_NEST, cycling_egg_nest_entry()),
        (CYCLING_FEATHER_NEST, cycling_feather_nest_entry()),
    ]
}
