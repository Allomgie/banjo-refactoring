//! `world::transit::map_exits` (TU `gc/sectionskip.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l8/map_exits.md` fills it.

/// The condition of a map exit (L8 `map_exits.md`; the owner names the values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ExitCondition(pub i32);
