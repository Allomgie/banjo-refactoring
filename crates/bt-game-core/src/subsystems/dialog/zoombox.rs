//! `subsystems::dialog::zoombox` (TU `gc/zoombox.c`): the dialog's text box with a character portrait. `record` is
//! the box's record and its small operations, `voice` the portrait's voice blips, `frame` the box's life
//! (create, update, close, free), `draw` its picture; the world's services are the traits of `frame` and `draw`.

pub mod draw;
pub mod frame;
pub mod record;
pub mod tables;
pub mod voice;

/// T9 \[preferred, O2 newtype: the callers pass 0 and 2; the byte is stored as it comes\]. The zoombox's voice
/// mode (+0x176).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VoiceMode(pub u8);

impl VoiceMode {
    /// No voice sources (the option menus, the game select, the extra box).
    pub const SILENT: VoiceMode = VoiceMode(2);
}

/// T6 \[fixed; R-4.3: the closed set of the functions the game stores at +0x16C\]. Who hears of the box's
/// status changes; every other holder passes none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoomboxListener {
    /// `func_800C01D8`: the conversation's side boxes (on to `dialog::exec`).
    ConversationSide,
    /// `func_800C0890`: the conversation's extra box.
    ConversationExtra,
}

#[cfg(test)]
mod tests;
