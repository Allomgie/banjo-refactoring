//! The collection of the simple pickups as a list of steps (decision D1 of the plan, N-15 of the
//! interface plan).
//!
//! The doubloon, the ticket, the Cheato page, the empty honeycomb, the ice key, the eggs and the
//! Glowbo each do the same kinds of things when the player touches them, in an order of their own: a
//! first-time dialog, the registry's collected flag, the item, a sound, a sparkle, the deletion. The
//! order reaches the particle list and the sound voices, so it is each kind's: a kind passes its steps
//! as a list ([`CollectStep`]) and [`run`] does them in that order (no helper with a fixed order, which
//! the plan rejects). The helper is new code; each member's order is its original's.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::ActorWorld;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;

/// One thing a collection does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CollectStep {
    /// The first-time text of a flag, with an option word (`_sudialog_entrypoint_0`).
    FirstTimeDialog { topic: GameFlag, options: i32 },
    /// The same text, after a delay in seconds (`func_800C9E20` schedules the call).
    LaterFirstTimeDialog { delay: f32, topic: GameFlag },
    /// A talk of the pickup's marker (`subaddiedialog_entrypoint_11`); with `at_actor` the camera looks at
    /// the pickup, else at no point.
    Talk {
        dialog: u32,
        options: u32,
        at_actor: bool,
        argument: i16,
    },
    /// Sets a progress flag (`func_800DA544`).
    SetFlag(GameFlag),
    /// The registry's collected flag of the item of this category, with the index the caller passes
    /// (`func_800D0BD4`).
    MarkCollected(CollectibleCategory),
    /// One more of an item (`func_800D1844`).
    AddItem(ItemId),
    /// A fanfare, if its track is free (`func_800FC6B0`).
    Fanfare(i32),
    /// A track (`func_800FC660`).
    Track(i32),
    /// A track at a volume (`func_800FC63C`).
    TrackAt { track: i32, volume: i32 },
    /// A particle burst at the pickup (`func_800BBCB8`).
    Burst(ParticleScriptRef),
    /// A one-shot sound at the pickup (`subaddieaudioquick_entrypoint_2`).
    QuickSound(SoundScriptRef),
    /// A sparkle of a kind (`_fxsparkle_entrypoint_1`).
    Sparkle(i32),
    /// The pickup stops being collidable (`func_8010A570`).
    NotCollidable,
    /// The pickup is deleted (`func_800FFAB0`).
    Delete,
    /// The pickup's marker's actor is deleted (`func_800FFA88`).
    DeleteByMarker,
}

/// What a collection asks of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach). `bt_game` forwards them to the owners' functions.
pub trait CollectServices: ActorWorld {
    /// `_sudialog_entrypoint_0`: the first-time text of a flag.
    fn first_time_dialog(&mut self, topic: GameFlag, options: i32);
    /// `func_800C9E20`: the cutscene queue calls the first-time text of a flag after a delay.
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag);
    /// `subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, the camera at a point.
    fn start_talk(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        argument: i16,
    );
    /// `func_800DA544`: sets a progress flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D0BD4`: the registry's collected flag of an item.
    fn mark_collected(&mut self, item: CollectibleRef);
    /// `func_800D1844`: one more of an item (the inventory's `add_items` with 1).
    fn add_item(&mut self, item: ItemId);
    /// `func_800FC6B0`: starts a track if its slot is free.
    fn start_track_if_free(&mut self, track: i32);
    /// `func_800FC660`: starts a track.
    fn start_track(&mut self, track: i32);
    /// `func_800FC63C`: starts a track at a volume.
    fn start_track_at(&mut self, track: i32, volume: i32);
    /// `func_800BBCB8`: a burst of particles of a script at a position.
    fn burst(&mut self, position: &Vec3, script: ParticleScriptRef);
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a position.
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `_fxsparkle_entrypoint_1`: sparkles of a kind at a position.
    fn sparkle(&mut self, position: &Vec3, kind: i32);
    /// `func_8010A5B0`: makes the actor's marker collidable or not.
    fn set_collidable(&mut self, actor: ActorIndex, on: bool);
    /// `func_800FFAB0`: marks an actor for deletion.
    fn mark_for_deletion(&mut self, actor: ActorIndex);
    /// `func_800FFA88`: marks the actor of a marker for deletion.
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);
}

/// Does the steps of a collection in order. `index` is the item's number the registry's step uses.
///
/// # Panics
///
/// If the actor has no marker, for the steps that name it ([`CollectStep::Talk`],
/// [`CollectStep::DeleteByMarker`]).
pub fn run<W: CollectServices>(
    world: &mut W,
    actor: ActorIndex,
    index: u32,
    steps: &[CollectStep],
) {
    for step in steps {
        let (marker, position) = {
            let this = world.actors().get(actor);
            (this.marker, this.position)
        };
        match *step {
            CollectStep::FirstTimeDialog { topic, options } => {
                world.first_time_dialog(topic, options)
            }
            CollectStep::LaterFirstTimeDialog { delay, topic } => {
                world.first_time_dialog_later(delay, topic);
            }
            CollectStep::Talk {
                dialog,
                options,
                at_actor,
                argument,
            } => world.start_talk(
                marker,
                dialog,
                options,
                at_actor.then_some(&position),
                argument,
            ),
            CollectStep::SetFlag(flag) => world.set_progress_flag(flag),
            CollectStep::MarkCollected(category) => {
                world.mark_collected(CollectibleRef::new(index, category));
            }
            CollectStep::AddItem(item) => world.add_item(item),
            CollectStep::Fanfare(track) => world.start_track_if_free(track),
            CollectStep::Track(track) => world.start_track(track),
            CollectStep::TrackAt { track, volume } => world.start_track_at(track, volume),
            CollectStep::Burst(script) => world.burst(&position, script),
            CollectStep::QuickSound(sound) => world.play_one_shot(actor, &position, sound),
            CollectStep::Sparkle(kind) => world.sparkle(&position, kind),
            CollectStep::NotCollidable => world.set_collidable(actor, false),
            CollectStep::Delete => world.mark_for_deletion(actor),
            CollectStep::DeleteByMarker => world
                .mark_marker_for_deletion(marker.expect("pickups: a collection without a marker")),
        }
    }
}
