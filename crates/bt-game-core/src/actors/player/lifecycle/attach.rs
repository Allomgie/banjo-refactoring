//! The player's link to an actor that drives it.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/spawn.md` fills it in
//! its own step (nothing is ported here yet).

/// The hook a player forwards events to: the id, the event and two arguments.
pub type AttachHook<W> = fn(&mut W, i32, i32, i32, i32);

/// The player's link to an actor that drives it (+0x08, `BaAttach`): the actor's id and the
/// hook the states forward events to.
pub struct PlayerAttach<W> {
    pub id: i32,
    /// The hook (id, event, two arguments). `ep6` calls it whenever the id is not 0, with no
    /// test of the hook [O4 does not apply: `None` with an id is a panic, spawn.md §3].
    pub on_event: Option<AttachHook<W>>,
}

impl<W> Default for PlayerAttach<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            id: Default::default(),
            on_event: Default::default(),
        }
    }
}
