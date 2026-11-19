//! The actors of the map that appear on their own (`overlays/su/autobaddies.c`):
//! wave 4a, group 2 (`autospawn_snapshot.md`, §5.1). **Step K0-g2 ports**
//! `func_80800258_suautobaddies` ([`resume_quiz`]); the other rules are the
//! unit's rest, and two of this step's three functions wait for world
//! traits that step K0-D did not declare (see the report).
//!
//! - **\[E\]** The quiz's progress flag has no name in the game's header
//!   (Q-g2-43); `QUIZ_FLAG` is named after the rule that tests it.

use super::world::{CutsceneWorld, MinigameWorld, ProgressWorld};
use crate::subsystems::progress::GameFlag;

/// The progress flag that tells a quiz has been started (`0x6B6`).
const QUIZ_FLAG: GameFlag = GameFlag(0x6B6);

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
