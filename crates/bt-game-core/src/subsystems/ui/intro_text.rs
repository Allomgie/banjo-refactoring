//! `subsystems::ui::intro_text` (TU `ch/intro/text.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l4/screen_text.md` fills it.

/// Where the intro text stands (L4 `screen_text.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IntroPlacement {
    /// At the top.
    #[default]
    Top,
    /// At the bottom.
    Bottom,
}
