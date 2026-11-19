//! The actors of the map that appear on their own (`overlays/su/autobaddies.c`):
//! wave 4a, group 2 (`autospawn_snapshot.md`, §5.1). **Step K0-g2 ports**
//! `func_80800258_suautobaddies` ([`resume_quiz`]); **step K1 ports the two
//! functions K0 left blocked**, `func_80800104_suautobaddies`
//! ([`spawn_intro_text`]) and `suautobaddies_entrypoint_2`
//! ([`hand_over_items`]), now that `SessionWorld`, `ManagerWorld::level_feature`
//! and `EngineWorld::timed_calls_mut` are on main. The other rules
//! (`func_80800194`, `func_80800298`, `func_8080036C`, `func_808003DC`,
//! `suautobaddies_entrypoint_0` and `_3`) are not ported yet (see the
//! report).
//!
//! - **\[E\]** The quiz's progress flag has no name in the game's header
//!   (Q-g2-43); `QUIZ_FLAG` is named after the rule that tests it.

use super::world::{
    CollectiblesWorld, CutsceneWorld, EngineWorld, ManagerWorld, MinigameWorld, ProgressWorld,
    UiWorld,
};
use crate::session::SessionWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::time::TimedCall;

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
