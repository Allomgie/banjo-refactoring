//! The dialog front end.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::subsystems::dialog` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

use crate::actors::framework::markers::MarkerId;
use bt_core::math::vec3::Vec3;

/// A dialog: the first word `func_800C0534` takes (T28 of the 4b interface
/// plan; O2: the callers pass a number, and a negative one is resolved by the
/// asking actor first).
///
/// **Provisional declaration of wave 4a's step R-D.** The owner is 4b's
/// group 4 (`subsystems::dialog`); 4a's `kit::talk` starts dialogs with it.
/// 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DialogId(pub u32);

/// A dialog's hook: the owner's marker and two words (4b's T23, fixed).
pub type DialogHook<W> = fn(&mut W, Option<MarkerId>, i32, i32);

/// The hook that answers with a word (4b's T23, fixed).
pub type DialogChoiceHook<W> = fn(&mut W, Option<MarkerId>, i32, i32) -> i32;

/// The hooks of who starts a dialog: the three functions `func_800C0534`
/// takes after its owner (arguments 5 to 7). `Copy`; `Default` has none.
///
/// **Provisional declaration of wave 4a's step R-D** (owner: 4b's group 4;
/// `kit::talk` passes no hooks, the player's dialog passes them).
pub struct DialogHooks<W> {
    /// Called when the dialog closes.
    pub on_close: Option<DialogHook<W>>,
    /// Called when the dialog turns a page.
    pub on_page: Option<DialogHook<W>>,
    /// Called to answer a choice.
    pub on_choice: Option<DialogChoiceHook<W>>,
}

impl<W> Clone for DialogHooks<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for DialogHooks<W> {}

impl<W> Default for DialogHooks<W> {
    fn default() -> Self {
        DialogHooks {
            on_close: None,
            on_page: None,
            on_choice: None,
        }
    }
}

/// Up-calls into `subsystems::dialog` (4b's F33, `DialogWorld`; the root
/// file of the module it calls into, Q-4b-2). The owner is 4b's group 4; a
/// new trait of step R-D with the five methods the actor framework's units
/// call. 4b adds `update_dialog` and `end_dialog_line` (F33's other two).
pub trait DialogWorld: Sized {
    /// Starts a dialog and answers the word the dialog system answers
    /// (`func_800C0534`). `camera_target` is `None` where the caller passes
    /// none (the original tests it for NULL; P2-57).
    fn start_dialog(
        &mut self,
        dialog: DialogId,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        hooks: DialogHooks<Self>,
        argument: i16,
    ) -> u32;

    /// Whether a dialog runs (`func_800C0638`).
    fn dialog_active(&mut self) -> bool;

    /// The model of the dialog's speaker (`func_800D52F4`).
    fn dialog_speaker(&mut self) -> i32;

    /// The expression the dialog asks of its speaker, plus one; 0 for none
    /// (`func_800D52A4`).
    fn dialog_expression(&mut self) -> i32;

    /// Whether a line started in this frame (`func_800D5298`).
    fn dialog_line_started(&mut self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World;

    #[test]
    fn a_hook_table_is_copy_and_defaults_to_no_hooks() {
        let hooks = DialogHooks::<World>::default();
        let copy = hooks;
        assert!(hooks.on_close.is_none() && copy.on_page.is_none() && copy.on_choice.is_none());
    }
}
