//! `subsystems::dialog::zoombox` (TU `gc/zoombox.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l3/zoombox_data.md` fills it.

pub mod draw;
pub mod frame;
pub mod record;
pub mod tables;
pub mod voice;

/// The zoombox's voice mode (L3 `zoombox.md`; the owner names the values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VoiceMode(pub u8);

/// Who hears the zoombox's events (L3 `zoombox.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ZoomboxListener {
    /// Nobody.
    #[default]
    None,
    /// The actor that owns the box.
    Owner,
}
