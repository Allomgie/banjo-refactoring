//! `subsystems::dialog::first_time` (TU `su/dialog.c`, overlay `sudialog`): the first-time texts. A table pairs a game
//! flag with the dialog that explains it; the entry point shows that dialog once and sets the flag when the dialog
//! started.
//!
//! # What is ported
//!
//! The two functions of the TU (`l3/first_time.md` C1, C2): the table's lookup ([`FirstTimeTexts::find`]) and the entry
//! point ([`show_first_time_text`]). The seam [`crate::subsystems::dialog::DialogWorld::show_first_time_text`] is bound by
//! the concrete world, which forwards to the free function with a [`FirstTimeWorld`] view of itself.
//!
//! # State
//!
//! The table `D_808000E0_sudialog` (ROM: pairs of a flag and a dialog, ended by a negative flag) is read at run time by
//! the loader of `bt_game`; the loader stops at the terminator, so [`FirstTimeTexts`] holds the rows before it. No value of
//! the table is written here.
//!
//! # Equivalence decisions
//!
//! - **The result of the entry point** is the flag read last: on the path that starts a text the original has no `return`
//!   and `v0` still holds the answer of the second `func_800DA298` (assembly read); the port returns that answer. It
//!   is `false` when the flag was set already and when the table has no text for it.
//! - **The dialog word** is passed as the table's signed half-word, as the original loads it (`lh`).

use crate::subsystems::progress::GameFlag;

/// T1 \[fixed R-1.10\]. `D_808000E0_sudialog`: the table's rows before its terminator (the first negative flag).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstTimeTexts {
    /// The rows in table order.
    pub rows: Vec<FirstTimeText>,
}

/// One row of the table: a progress flag and the dialog that explains it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstTimeText {
    /// The flag (never negative in a row of the table).
    pub flag: i16,
    /// The dialog.
    pub dialog: i16,
}

impl FirstTimeTexts {
    /// F1. `func_80800000_sudialog`: the first row of `flag`, or none. The original answers the row's index or -1.
    #[doc(alias = "func_80800000_sudialog")]
    pub fn find(&self, flag: GameFlag) -> Option<&FirstTimeText> {
        self.rows
            .iter()
            .find(|row| i32::from(row.flag) == i32::from(flag.0))
    }
}

/// What the first-time texts need of the world.
pub trait FirstTimeWorld {
    /// `D_808000E0_sudialog`.
    fn first_time_texts(&self) -> &FirstTimeTexts;
    /// `func_800DA298`. A game flag's value.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800C05B8` without camera target, owner or hooks (demand Q-4dL3-9): whether the dialog started.
    fn start_plain_dialog(&mut self, dialog: i16, options: i32) -> bool;
}

/// F2. `sudialog_entrypoint_0`: shows the first-time text of `flag` once. Nothing happens (and the answer is `false`) if
/// the flag is set or the table has no text for it; otherwise the text starts with `options`, the flag is set when it
/// did, and the answer is the flag's value read afterwards \[D\].
#[doc(alias = "sudialog_entrypoint_0")]
pub fn show_first_time_text<W: FirstTimeWorld>(
    world: &mut W,
    flag: GameFlag,
    options: i32,
) -> bool {
    if world.progress_flag(flag) {
        return false;
    }
    let Some(text) = world.first_time_texts().find(flag).copied() else {
        return false;
    };
    if world.start_plain_dialog(text.dialog, options) {
        world.set_progress_flag(flag);
    }
    world.progress_flag(flag)
}

#[cfg(test)]
mod tests;
