//! `subsystems::ui::option_menu` (TU `gc/newoption.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l4/option_menu.md` fills it.

pub mod boxes;

/// T18. A menu of options, each a zoombox (`gc/newoption.c`, 0x260 bytes in an extra data block of the
/// actor that shows it). Owner: group L4. Held by Chuffy's controls (L8), the cheats' menu (L4), the
/// game select (session) and the kinds of wave 5. The fields and the methods are the owner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionMenu {}

/// An option menu's event, packed with the option's index into the message's argument
/// (L4 `option_menu.md`; the owner names and numbers the events).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OptionEvent {
    /// The menu opened.
    #[default]
    Opened,
    /// An option was toggled.
    Toggled,
    /// The menu was cancelled.
    Cancelled,
    /// An option was chosen.
    Chosen,
    /// The choice was confirmed.
    Confirmed,
    /// The menu went back.
    Back,
    /// The stick went left.
    Left,
    /// The stick went right.
    Right,
    /// The menu is ready.
    Ready,
    /// The title is shown.
    TitleShown,
    /// The menu settled.
    Settled,
}

/// The function an option menu calls back (the owner fixes the parameters; R-hook): the actor that
/// shows the menu and two words.
pub type OptionMenuHook<W> = fn(&mut W, crate::actors::framework::array::ActorIndex, i32, i32);
