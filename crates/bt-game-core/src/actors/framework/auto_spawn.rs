//! The actors of the map that appear on their own (`overlays/su/autobaddies.c`):
//! wave 4a, group 2 (`autospawn_snapshot.md`, §5.1). **Step K0-g2 ports**
//! `func_80800258_suautobaddies` ([`resume_quiz`]); **step K1 ports the two
//! functions K0 left blocked**, `func_80800104_suautobaddies`
//! ([`spawn_intro_text`]) and `suautobaddies_entrypoint_2`
//! ([`hand_over_items`]), now that `SessionWorld`, `ManagerWorld::level_feature`
//! and `EngineWorld::timed_calls_mut` are on main; **step K1-c3 ports the
//! rest of the rules**: `func_80800194_suautobaddies`
//! ([`spawn_story_actor`]), `func_80800298_suautobaddies`
//! ([`spawn_origin_actor`]), `func_8080036C_suautobaddies`
//! ([`schedule_item_hand_over`]), `func_808003DC_suautobaddies`
//! ([`spawn_lens_flare`]), `suautobaddies_entrypoint_3`
//! ([`spawn_all_jiggies_actor`]) and the entry point
//! `suautobaddies_entrypoint_0` ([`spawn_system_actors`]), with the world
//! methods they need (`SessionWorld::{special_sequence, in_bottles_revenge,
//! in_replay_mode, replay_entry_unlocked}`, `ManagerWorld::map_has_lens_flare`);
//! **the rest step ports** the last entry point, `suautobaddies_entrypoint_1`
//! ([`broadcast_cutscene`]: the cutscene's id to every actor).
//!
//! - **\[E\]** The quiz's progress flag has no name in the game's header
//!   (Q-g2-43); `QUIZ_FLAG` is named after the rule that tests it. The other
//!   flags, the maps and the five actor ids are named after their header
//!   (`FLAG2_…_UNK`, `MAP_…`) or after what the rule spawns.
//! - **\[E\]** The deferred spawns of the rules are pushes onto the queue
//!   ([`DeferredCalls::push`](super::deferred::DeferredCalls::push)) of the
//!   hook [`spawn_at_words`] with the actor id and three zero words: the
//!   original passes the address of the overlay's loader stub of
//!   `chbaddiesetup_entrypoint_8`, which the adapter maps to the hook.
//! - **\[E\]** `_gcsectionDll_entrypoint_3(_gcsectionDll_entrypoint_2(map),
//!   0x2000)` after `func_800EA05C` is [`ManagerWorld::map_has`] of the
//!   option bit 0x2000: the adapter's method makes the three calls.

use super::array::ActorCursor;
use super::deferred::DeferredHook;
use super::kind::ActorId;
use super::messages::{Message, send_message};
use super::spawn::{spawn_at_point, spawn_at_words};
use super::world::{
    ActorWorld, CollectiblesWorld, CutsceneWorld, DeferredWorld, EngineWorld, ManagerWorld,
    MinigameWorld, ProgressWorld, SceneWorld, UiWorld,
};
use crate::session::SessionWorld;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::{LevelId, MapId, MapOptions};
use bt_core::math::vec3::Vec3;
use bt_core::time::TimedCall;

/// The progress flag the story actor's rule sets or clears (`0x6A7`).
const STORY_FLAG: GameFlag = GameFlag(0x6A7);

/// The progress flag that asks for the origin actor (`0x650`).
const ORIGIN_FLAG: GameFlag = GameFlag(0x650);

/// The progress flag that asks for the item hand-over (`0x6E7`).
const HAND_OVER_FLAG: GameFlag = GameFlag(0x6E7);

/// The actor the story rule spawns.
const STORY_ACTOR: ActorId = ActorId(0x153);

/// The actor the origin rule spawns.
const ORIGIN_ACTOR: ActorId = ActorId(0x174);

/// The actor a map with the section option 0x2000 gets.
const SECTION_ACTOR: ActorId = ActorId(0x374);

/// The lens flare actor.
const LENS_FLARE_ACTOR: ActorId = ActorId(0x3FE);

/// The actor the complete jiggy collection spawns.
const ALL_JIGGIES_ACTOR: ActorId = ActorId(0x524);

/// The map option the section actor's map has (the section flag 0x2000).
const SECTION_ACTOR_OPTION: MapOptions = MapOptions(0x2000);

/// The level the story rule leaves out (the level of the map's record is 0xD).
const NO_STORY_LEVEL: LevelId = LevelId(0xD);

/// Spiral Mountain (`MAP_AF_SM_SPIRAL_MOUNTAIN`): the story rule runs there
/// whatever the game mode is.
const SPIRAL_MOUNTAIN: MapId = MapId(0xAF);

/// The two cutscene maps without the origin actor (`MAP_19C_CS_CREDITS` and
/// `MAP_19D_CS_CHARACTER_PARADE`).
const CREDITS_MAP: MapId = MapId(0x19C);
const CHARACTER_PARADE_MAP: MapId = MapId(0x19D);

/// The two maps of the item hand-over (`MAP_154_IOH_PINE_GROVE`,
/// `MAP_CA_MT_KICKBALL_3`).
const PINE_GROVE_MAP: MapId = MapId(0x154);
const KICKBALL_MAP: MapId = MapId(0xCA);

/// The special sequence byte that starts the jiggy challenge.
const JIGGY_CHALLENGE_SEQUENCE: u8 = 1;

/// The replay menu's entry the jiggy rule asks about (0x85), the jiggy
/// category (1) and the count that completes the collection (90).
const JIGGY_REPLAY_ENTRY: crate::session::ReplayEntry = crate::session::ReplayEntry(0x85);
const JIGGY_CATEGORY: i32 = 1;
const ALL_JIGGIES: i32 = 90;

/// The progress flag that tells a quiz has been started (`0x6B6`).
const QUIZ_FLAG: GameFlag = GameFlag(0x6B6);

/// The progress flag that blocks the intro text (`0x647`).
const INTRO_TEXT_BLOCKED_FLAG: GameFlag = GameFlag(0x647);

/// The cutscene whose running blocks the intro text (0x6F).
const INTRO_TEXT_BLOCKING_CUTSCENE: i32 = 0x6F;

/// The level feature that blocks the intro text (mask 0x40).
const INTRO_TEXT_BLOCKING_FEATURE: i32 = 0x40;

/// The first item of the hand-over (0x4B) and the second (0x4C).
const FIRST_ITEM: i32 = 0x4B;
const SECOND_ITEM: i32 = 0x4C;

/// The delay between two hand-overs, in seconds.
const HAND_OVER_DELAY: f32 = 1.5;

/// Tells every actor which cutscene the map starts with
/// (`suautobaddies_entrypoint_1`): the cutscene's id goes to each actor, last
/// to first, as [`Message::MAP_LOADED`], whether or not the actor is marked
/// for deletion. Replaced the bridge method `PhysicsWorld::auto_spawn`
/// (whose name described another function); step bridge-B3 of wave 4a
/// switched its call site, [`settle_actors`](super::manager::settle_actors).
///
/// # Panics
///
/// If an actor accepts messages and its kind has no message hook
/// ([`send_message`]).
#[doc(alias = "suautobaddies_entrypoint_1")]
pub fn broadcast_cutscene<W: ActorWorld + CutsceneWorld>(world: &mut W) {
    let cutscene = world.cutscene_id();
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        send_message(world, actor, Message::MAP_LOADED, cutscene);
        next = world.actors().previous(&mut cursor);
    }
}

/// Spawns the intro text unless one of seven conditions holds, asked in this
/// order and each only when the ones before it do not hold: a cutscene plays, the
/// intro text's flag is set, a special sequence runs, the intro text has been
/// seen, the cutscene 0x6F runs, the ending cutscene runs, the level has the
/// feature 0x40 (`func_80800104_suautobaddies`). The spawn is not "always".
#[doc(alias = "func_80800104_suautobaddies")]
pub fn spawn_intro_text<W>(world: &mut W)
where
    W: CutsceneWorld + ProgressWorld + SessionWorld + UiWorld + ManagerWorld,
{
    if world.cutscene_playing()
        || world.progress_flag(INTRO_TEXT_BLOCKED_FLAG)
        || world.in_special_sequence()
        || world.intro_text_seen()
        || world.cutscene_runs(INTRO_TEXT_BLOCKING_CUTSCENE)
        || world.ending_cutscene_runs()
        || world.level_feature(INTRO_TEXT_BLOCKING_FEATURE) != 0
    {
        return;
    }
    world.spawn_intro_text(false);
}

/// Hands over one of two items per call, as a timed call: with the first item
/// in the count, hands it over (its count 0, shown), and, if the second is
/// there too, schedules itself again after 1.5 seconds; without the first,
/// hands over the second if it is there (`suautobaddies_entrypoint_2`).
#[doc(alias = "suautobaddies_entrypoint_2")]
pub fn hand_over_items<W>(world: &mut W)
where
    W: CollectiblesWorld + EngineWorld,
{
    if world.item_count(FIRST_ITEM) != 0 {
        world.set_item_count(FIRST_ITEM, 0, true);
        if world.item_count(SECOND_ITEM) != 0 {
            world
                .timed_calls_mut()
                .schedule(HAND_OVER_DELAY, TimedCall::NoArgs(hand_over_items::<W>));
        }
    } else if world.item_count(SECOND_ITEM) != 0 {
        world.set_item_count(SECOND_ITEM, 0, true);
    }
}

/// Queues the deferred spawn of an actor at the origin of the world: the hook
/// [`spawn_at_words`] with the actor id and three zero words
/// (`_chbaddiesetup_entrypoint_4`).
fn queue_spawn<W: DeferredWorld>(world: &mut W, actor_id: ActorId) {
    let hook: DeferredHook<W> = spawn_at_words::<W>;
    world
        .deferred_mut()
        .push(hook, &[u32::from(actor_id.0), 0, 0, 0]);
}

/// Spawns the story actor, unless a cutscene or a special sequence runs or the
/// map's level is 0xD: in the story mode or in Spiral Mountain the story flag
/// is set and the actor is queued, otherwise the flag is cleared
/// (`func_80800194_suautobaddies`). The conditions are asked in the original's
/// order, the map first.
#[doc(alias = "func_80800194_suautobaddies")]
pub fn spawn_story_actor<W>(world: &mut W)
where
    W: ManagerWorld + CutsceneWorld + ProgressWorld + SessionWorld + DeferredWorld,
{
    let map = world.current_map();
    if world.in_cutscene()
        || world.cutscene_playing()
        || world.progress_flag(INTRO_TEXT_BLOCKED_FLAG)
        || world.in_special_sequence()
        || world.map_level(map) == NO_STORY_LEVEL
    {
        return;
    }
    if world.in_bottles_revenge() || map == SPIRAL_MOUNTAIN {
        world.set_progress_flag(STORY_FLAG);
        queue_spawn(world, STORY_ACTOR);
        return;
    }
    world.clear_progress_flag(STORY_FLAG);
}

/// Spawns the origin actor at the origin when its flag is set, except on the
/// credits and the character parade (`func_80800298_suautobaddies`).
#[doc(alias = "func_80800298_suautobaddies")]
pub fn spawn_origin_actor<W>(world: &mut W)
where
    W: ProgressWorld + ManagerWorld + super::world::ActorWorld,
{
    if !world.progress_flag(ORIGIN_FLAG) {
        return;
    }
    let map = world.current_map();
    if map != CREDITS_MAP && map != CHARACTER_PARADE_MAP {
        spawn_at_point(world, ORIGIN_ACTOR, &Vec3::default(), 0);
    }
}

/// Schedules the item hand-over after 1.5 seconds and clears its flag, on
/// Pine Grove, on Mt. Kickball 3 or when the flag is set, unless a cutscene is
/// stored (`func_8080036C_suautobaddies`).
#[doc(alias = "func_8080036C_suautobaddies")]
pub fn schedule_item_hand_over<W>(world: &mut W)
where
    W: ManagerWorld + CutsceneWorld + ProgressWorld + EngineWorld + CollectiblesWorld,
{
    let map = world.current_map();
    if !world.in_cutscene()
        && (map == PINE_GROVE_MAP || map == KICKBALL_MAP || world.progress_flag(HAND_OVER_FLAG))
    {
        world.clear_progress_flag(HAND_OVER_FLAG);
        world
            .timed_calls_mut()
            .schedule(HAND_OVER_DELAY, TimedCall::NoArgs(hand_over_items::<W>));
    }
}

/// Queues the lens flare actor when the map has a lens flare
/// (`func_808003DC_suautobaddies`).
#[doc(alias = "func_808003DC_suautobaddies")]
pub fn spawn_lens_flare<W>(world: &mut W)
where
    W: SceneWorld + DeferredWorld,
{
    if world.map_has_lens_flare() {
        queue_spawn(world, LENS_FLARE_ACTOR);
    }
}

/// Queues the actor of the complete jiggy collection: outside the replay
/// mode, with no cutscene stored and the replay entry 0x85 locked, when the
/// player has collected exactly 90 jiggies (`suautobaddies_entrypoint_3`).
#[doc(alias = "suautobaddies_entrypoint_3")]
pub fn spawn_all_jiggies_actor<W>(world: &mut W)
where
    W: SessionWorld + CutsceneWorld + CollectiblesWorld + DeferredWorld,
{
    if !world.in_replay_mode()
        && !world.in_cutscene()
        && !world.replay_entry_unlocked(JIGGY_REPLAY_ENTRY)
        && world.collected_count(JIGGY_CATEGORY) == ALL_JIGGIES
    {
        queue_spawn(world, ALL_JIGGIES_ACTOR);
    }
}

/// The map's start: the seven rules in the original's order, then the section
/// actor (the map's option 0x2000) and the jiggy challenge when the special
/// sequence is 1 (`suautobaddies_entrypoint_0`).
#[doc(alias = "suautobaddies_entrypoint_0")]
pub fn spawn_system_actors<W>(world: &mut W)
where
    W: CutsceneWorld
        + ProgressWorld
        + SessionWorld
        + UiWorld
        + ManagerWorld
        + CollectiblesWorld
        + MinigameWorld
        + EngineWorld
        + DeferredWorld
        + SceneWorld,
{
    spawn_intro_text(world);
    spawn_story_actor(world);
    resume_quiz(world);
    spawn_origin_actor(world);
    schedule_item_hand_over(world);
    spawn_lens_flare(world);
    spawn_all_jiggies_actor(world);
    if world.map_has(SECTION_ACTOR_OPTION) {
        queue_spawn(world, SECTION_ACTOR);
    }
    if world.special_sequence() == JIGGY_CHALLENGE_SEQUENCE {
        let hook = world.jiggy_challenge_hook();
        world.deferred_mut().push(hook, &[]);
    }
}

/// Resumes the quiz when its flag is set and a cutscene runs
/// (`func_80800258_suautobaddies`). The flag is asked first, and the
/// cutscene only when it is set.
#[doc(alias = "func_80800258_suautobaddies")]
pub fn resume_quiz<W: ProgressWorld + CutsceneWorld + MinigameWorld>(world: &mut W) {
    if world.progress_flag(QUIZ_FLAG) && world.in_cutscene() {
        world.resume_quiz();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Quiz {
        flag: bool,
        cutscene: bool,
        log: Vec<String>,
    }

    impl ProgressWorld for Quiz {
        k0d_progress_world_stubs!("the K0-D additions");
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.log.push(format!("flag {:#x}", flag.0));
            self.flag
        }
        fn set_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the quiz sets no flag")
        }
        fn clear_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the quiz clears no flag")
        }
    }

    impl CutsceneWorld for Quiz {
        k0d_cutscene_world_stubs!("the K0-D additions");
        unreached_cutscene_world!("the unit tests of auto_spawn");
        fn in_cutscene(&mut self) -> bool {
            self.log.push("cutscene".to_string());
            self.cutscene
        }
    }

    impl MinigameWorld for Quiz {
        fn resume_quiz(&mut self) {
            self.log.push("resume".to_string());
        }
        fn jiggy_challenge_hook(&self) -> crate::actors::framework::deferred::DeferredHook<Self> {
            unreachable!("the quiz starts no jiggy challenge")
        }
        fn pot_o_gold_lamp_touched(
            &mut self,
            _: crate::actors::framework::props::NodePropRef,
            _: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!("the quiz touches no lamp")
        }
    }

    #[test]
    fn the_quiz_resumes_only_with_its_flag_and_a_cutscene() {
        for (flag, cutscene) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut world = Quiz {
                flag,
                cutscene,
                ..Quiz::default()
            };
            resume_quiz(&mut world);
            let mut expected = vec!["flag 0x6b6"];
            if flag {
                expected.push("cutscene");
                if cutscene {
                    expected.push("resume");
                }
            }
            assert_eq!(world.log, expected, "flag {flag}, cutscene {cutscene}");
        }
    }
}
