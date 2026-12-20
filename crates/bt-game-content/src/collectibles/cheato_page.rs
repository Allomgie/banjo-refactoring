//! The Cheato page (`overlays/ch/eatopage.c`, overlay `chcheatopage`, 7 functions): a page that
//! spins and, unless its flag says it was found, can be collected. A touch makes it sparkle, adds
//! a page, marks its place in the registry and starts the page jingle; the fifth page of the
//! game starts a line of talk. The first page outside the exclusion row, while the tutorial flag
//! is clear, flies to the player in a short cutscene; every other page is deleted.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcheatopage_entrypoint_0` | [`cheato_page_entry`], [`cheato_page_info`] |
//! | `func_8080000C_chcheatopage` | [`first_update`] |
//! | `func_80800070_chcheatopage` | [`update`] |
//! | `func_80800124_chcheatopage` | [`on_message`] |
//! | `func_80800194_chcheatopage` | [`collect`] |
//! | `func_808002A0_chcheatopage` | [`draw`] |
//! | `func_808002F0_chcheatopage` | [`excluded`] |
//!
//! # Equivalence decisions
//!
//! - **The registry index** is kept as a word in the float `target_pitch` (+0x50).
//! - **The kind's views.** The lifecycle word's bit 20 (`LifecycleFlags::kind_latch`) says the page
//!   was told to sparkle (message 0x14); the first update plays the page's track and clears it.
//! - **\[A\]** The exclusion row has one entry; [`excluded`] compares it with the index as the
//!   original does (a byte against a word).

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;

use super::pickups::collect::{CollectStep, run};
use super::pickups::shared::{PickupKindsServices, kind_entry};
use crate::kind::{float_of_word, word_of};

/// The actor id of the Cheato page.
pub const CHEATO_PAGE: ActorId = ActorId(0x136);

/// The overlay `chcheatopage`'s place in the overlay table.
const OVERLAY: u16 = 223;

/// Where the descriptor lies (`D_80800330_chcheatopage`).
const DESCRIPTOR: u32 = 0x8080_0330;

/// The animation states of the page: spinning where it lies, and flying to the player.
const SPINNING: u32 = 1;
const FLYING: u32 = 2;

/// The flag that says the page is already found: the page then cannot be collected.
const FOUND: GameFlag = GameFlag(0x666);

/// The flag of the tutorial of the first page: the page flies to the player while it is clear (the
/// call sets it).
const TUTORIAL_SEEN: GameFlag = GameFlag(0x67);

/// The degrees the page turns in a second.
const SPIN_PER_SECOND: f32 = 186.0;

/// The track the first update plays for a page told to sparkle.
const SPARKLE_TRACK: i32 = 0x77;

/// The sparkle of the collection, and the page jingle.
const COLLECT_SPARKLE: i32 = 0x14;
const COLLECT_TRACK: i32 = 0x72;

/// The page after which Cheato talks (the fifth).
const TALK_AT_PAGE: i32 = 5;

/// The line Cheato speaks, and its option word.
const TALK_DIALOG: u32 = 0x114A;
const TALK_OPTIONS: u32 = 4;

/// The player's control lock while the page flies to the player, and when it ends.
const CONTROLS_LOCKED: i32 = 2;
const CONTROLS_FREE: i32 = 0;

/// The seconds the page flies, and its flying animation.
const FLIGHT_TIME: f32 = 0.75;

/// The cutscene after the flight: its map and its number.
const CUTSCENE_MAP: MapId = MapId(0xAD);
const CUTSCENE: i32 = 1;

/// The Cheato page's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheatoPageData {
    /// The indexes of the pages that never fly to the player (`D_80800378_chcheatopage`).
    pub excluded: [u8; 1],
}

/// The registry index of the page, kept as a word in `target_pitch`.
fn index_of<W: PickupKindsServices>(world: &W, actor: ActorIndex) -> i32 {
    word_of(world.actors().get(actor).target_pitch)
}

/// `func_8080000C_chcheatopage`: the first update: the page can be collected unless it was found; a
/// page told to sparkle plays its track once.
#[doc(alias = "func_8080000C_chcheatopage")]
pub fn first_update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).set_active(false);
    let found = world.flag_is_set(FOUND);
    world.set_collidable(actor, !found);
    let sparkles = world.actors().get(actor).lifecycle.kind_latch();
    if sparkles {
        world.start_track(SPARKLE_TRACK);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(false);
    }
}

/// `func_80800070_chcheatopage`: the update of each frame: a spinning page turns and does not stay
/// active; a flying page counts its time down and then frees the player, is deleted and starts the
/// cutscene.
#[doc(alias = "func_80800070_chcheatopage")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        SPINNING => {
            let delta = world.frame_delta();
            let this = world.actors_mut().get_mut(actor);
            this.rotation.y += SPIN_PER_SECOND * delta;
            this.set_active(false);
        }
        FLYING => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out {
                let player = world.main_player();
                world.set_control_lock(player, CONTROLS_FREE);
                world.mark_for_deletion(actor);
                world.start_cutscene(CUTSCENE_MAP, CUTSCENE);
            }
        }
        _ => {}
    }
}

/// `func_80800124_chcheatopage`: the message hook: a touch collects the page; the registry tells the
/// page its index; message 0x14 tells it to sparkle.
///
/// # Panics
///
/// On a touch by no marker (the original reads through a null pointer).
#[doc(alias = "func_80800124_chcheatopage")]
pub fn on_message<W: PickupKindsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let toucher = word_marker(argument as u32).expect("Cheato page: touched by no marker");
            collect(world, actor, toucher);
            1
        }
        Message::COLLECTIBLE_NUMBER => {
            world.actors_mut().get_mut(actor).target_pitch = float_of_word(argument);
            1
        }
        Message::COLLECTIBLE_SPARKLES => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
            1
        }
        _ => 0,
    }
}

/// `func_80800194_chcheatopage`: the player's touch collects the page, if the player sees it: it
/// sparkles, a page is added and marked in the registry, the jingle starts; the fifth page starts
/// Cheato's line. The first page outside the exclusion row flies to the player while the tutorial
/// flag is clear; any other page is deleted.
///
/// # Panics
///
/// If the page or the toucher has no marker.
#[doc(alias = "func_80800194_chcheatopage")]
pub fn collect<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let player = world.markers().get(toucher).player();
    if !world.player_sees_actor(actor, player) {
        return;
    }
    let index = index_of(world, actor);
    let steps = [
        CollectStep::Sparkle(COLLECT_SPARKLE),
        CollectStep::AddItem(ItemId::CHEATO_PAGES),
        CollectStep::MarkCollected(CollectibleCategory::CHEATO_PAGES),
        CollectStep::Track(COLLECT_TRACK),
    ];
    run(world, actor, index as u32, &steps);
    if world.collected_count(CollectibleCategory::CHEATO_PAGES.0 as i32) == TALK_AT_PAGE {
        let talk = [CollectStep::Talk {
            dialog: TALK_DIALOG,
            options: TALK_OPTIONS,
            at_actor: false,
            argument: 0,
        }];
        run(world, actor, index as u32, &talk);
    }
    let data = world.content().collectibles.cheato_page;
    if !excluded(&data, index) && !world.replace_progress_flag(TUTORIAL_SEEN, true) {
        let main_player = world.main_player();
        world.set_control_lock(main_player, CONTROLS_LOCKED);
        world.set_collidable(actor, false);
        world.start_state(
            actor,
            bt_game_core::actors::framework::animation::playback::AnimationIndex(FLYING),
        );
        let this = world.actors_mut().get_mut(actor);
        this.timer = FLIGHT_TIME;
        this.set_active(true);
        this.lifecycle.set_visible(false);
        this.behaviour.set_has_blob_shadow(false);
    } else {
        world.mark_for_deletion(actor);
    }
}

/// `func_808002A0_chcheatopage`: the draw: the standard draw; a spinning page that is on screen stays
/// active.
#[doc(alias = "func_808002A0_chcheatopage")]
pub fn draw<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    let this = world.actors_mut().get_mut(actor);
    if this.activity.drawn_this_frame() && this.territory.kind_state() == SPINNING {
        this.set_active(true);
    }
}

/// `func_808002F0_chcheatopage`: whether the page of this index is in the exclusion row.
#[doc(alias = "func_808002F0_chcheatopage")]
pub fn excluded(data: &CheatoPageData, index: i32) -> bool {
    data.excluded.iter().any(|&row| i32::from(row) == index)
}

/// The descriptor of the Cheato page.
pub fn cheato_page_info<W: PickupKindsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: CHEATO_PAGE,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the Cheato page (`chcheatopage_entrypoint_0`).
#[doc(alias = "chcheatopage_entrypoint_0")]
pub fn cheato_page_entry<W: PickupKindsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, cheato_page_info::<W>)
}
