//! `subsystems::combat::freeze::chunks`: declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l9/freeze_chunks.md` fills it. Wave 4d's unit `l9/combat` adds the reference its
//! `ReplyRef::IceChunks` variant carries (Q-4dL9-14, P3-20); `l9/freeze_chunks` adds the rest of its
//! declarations (the row, the list and `IceChunksWorld`).

/// T20. The reply of a frozen kind to the request for its ice chunks: which list (numbered by
/// `bt_game`'s loader; the lists are the content's ROM rows) and how many rows of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IceChunksRef {
    /// The list's place in the loader's numbering.
    pub list: usize,
    /// The number of rows.
    pub count: i32,
}
