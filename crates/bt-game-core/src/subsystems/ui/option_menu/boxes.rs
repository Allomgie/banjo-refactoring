//! `subsystems::ui::option_menu::boxes`: the zoboxes of an option menu (`gc/newoption.c`): making and freeing
//! them, refreshing what they show, sliding them along the list and the steps that open and close them one
//! after the other. The methods of [`OptionMenu`] here read and move the record only; the free functions call
//! the zoombox module with the world and address the menu through its [`OptionMenuAt`] (see the parent
//! module).

use super::{
    MenuFlags, MenuLook, NO_BOX, OptionMenu, OptionMenuAt, OptionMenuBounds, OptionMenuServices,
    OptionMode, option_index,
};
use crate::subsystems::dialog::ZoomboxStatus;
use crate::subsystems::dialog::zoombox::VoiceMode;
use crate::subsystems::dialog::zoombox::frame::{
    close_zoombox, dismiss_zoombox, new_zoombox, release_zoombox, update_zoombox,
};
use crate::subsystems::dialog::zoombox::record::{TextRef, Zoombox};
use crate::subsystems::dialog::zoombox::voice::replace_zoombox_portrait;
use crate::subsystems::dialog::zoombox_data::play_portrait_voice;
use bt_core::math::float::truncate_to_i32;
use bt_core::time::countdown_step;

/// The sound of a toggle that switched off.
const TRACK_OFF: i32 = 0x96;
/// The sound of a toggle that switched on.
const TRACK_ON: i32 = 0x97;
/// The sound of a toggle of an option that cannot be selected.
const TRACK_UNSELECTABLE: i32 = 0xF;

// ---------------------------------------------------------------- the record's helpers

impl OptionMenu {
    /// F32, `func_80800000_gcnewoption`: the box `delta` slots after the first box, wrapped once around the
    /// number of boxes (an `int`: the original does not check the range).
    #[must_use]
    #[doc(alias = "func_80800000_gcnewoption")]
    pub fn box_index(&self, delta: i32) -> i32 {
        let count = i32::from(self.visible_count);
        let mut index = i32::from(self.first_box) + delta;
        if index >= count {
            index -= count;
        } else if index < 0 {
            index += count;
        }
        index
    }

    /// The array index of the box `delta` slots after the first box ([`OptionMenu::box_index`]).
    ///
    /// # Panics
    ///
    /// The index of a box beside the array (`NO_BOX`).
    #[must_use]
    pub fn box_of_slot(&self, delta: i32) -> usize {
        match usize::try_from(self.box_index(delta)) {
            Ok(index) if index < super::VISIBLE_CAPACITY => index,
            _ => panic!("{NO_BOX}"),
        }
    }

    /// F32, `func_80800038_gcnewoption`: the visible slot of an option, -1 when it is not visible.
    #[must_use]
    #[doc(alias = "func_80800038_gcnewoption")]
    pub fn slot_of_option(&self, item: i32) -> i32 {
        let slot = item - i32::from(self.first_visible);
        if slot >= i32::from(self.visible_count) || slot < 0 {
            return -1;
        }
        slot
    }

    /// F32, `func_80800070_gcnewoption`: the option shown in a visible slot.
    #[must_use]
    #[doc(alias = "func_80800070_gcnewoption")]
    pub fn option_of_slot(&self, slot: i32) -> i32 {
        i32::from(self.first_visible) + slot
    }

    /// F33, `func_80801114_gcnewoption`: moves the selection up and scrolls the boxes when it leaves the
    /// window; whether it moved.
    #[doc(alias = "func_80801114_gcnewoption")]
    pub fn move_up(&mut self) -> bool {
        if self.selected <= 0 {
            return false;
        }
        self.selected -= 1;
        if self.slot_of_option(i32::from(self.selected)) == -1 {
            self.first_visible = self.first_visible.wrapping_sub(1);
            self.first_box = self.first_box.wrapping_sub(1);
            if self.first_box < 0 {
                self.first_box = self.visible_count.wrapping_sub(1);
            }
        }
        true
    }

    /// F33, `func_80801190_gcnewoption`: moves the selection down and scrolls the boxes when it leaves the
    /// window; whether it moved.
    #[doc(alias = "func_80801190_gcnewoption")]
    pub fn move_down(&mut self) -> bool {
        if i32::from(self.selected) >= i32::from(self.option_count) - 1 {
            return false;
        }
        self.selected += 1;
        if self.slot_of_option(i32::from(self.selected)) == -1 {
            self.first_visible = self.first_visible.wrapping_add(1);
            self.first_box = self.first_box.wrapping_add(1);
            if self.first_box >= self.visible_count {
                self.first_box = 0;
            }
        }
        true
    }

    /// F35, `func_80801B5C_gcnewoption`: slides each box toward its slot and fades the boxes that wrap
    /// around; a box that is still on its way sets the moving bit.
    ///
    /// # Panics
    ///
    /// "option menu: no box in the slot" for a visible slot without a box.
    #[doc(alias = "func_80801B5C_gcnewoption")]
    pub fn slide_boxes(&mut self) {
        let count = i32::from(self.visible_count);
        for i in 0..count {
            let box_index = self.box_of_slot(i);
            let spacing = self.spacing;
            let target = (i + 1) as f32 * spacing;
            let limit = spacing * 1.9;
            let diff = target - self.boxes[box_index].y;
            if limit < diff {
                self.boxes[box_index].y = spacing * (count + 1) as f32;
                self.zoombox_at(box_index).set_alpha(0);
                self.fade = 255;
            } else if diff < -limit {
                self.boxes[box_index].y = 0.0;
                self.zoombox_at(box_index).set_alpha(0);
                self.fade = 255;
            }
            if f32::from(self.fade) >= 20.0 {
                let faded = truncate_to_i32(f32::from(self.fade) - 20.0);
                self.fade = faded as i16;
            }
            let y = self.boxes[box_index].y;
            if spacing * 0.66 < y && y < (f32::from(self.visible_count) + 0.66) * spacing {
                let alpha = self.zoombox_at(box_index).alpha();
                if alpha < 236 {
                    self.zoombox_at(box_index).set_alpha(alpha.wrapping_add(20));
                }
            } else {
                let alpha = self.zoombox_at(box_index).alpha();
                if alpha >= 20 {
                    self.zoombox_at(box_index).set_alpha(alpha.wrapping_sub(20));
                }
            }
            let y = self.boxes[box_index].y;
            if target != y {
                if target < y {
                    self.boxes[box_index].y -= 4.0;
                    if self.boxes[box_index].y <= target {
                        self.boxes[box_index].y = target;
                    } else {
                        self.flags.set(MenuFlags::MOVING, true);
                    }
                } else if y < target {
                    self.boxes[box_index].y += 4.0;
                    if target <= self.boxes[box_index].y {
                        self.boxes[box_index].y = target;
                    } else {
                        self.flags.set(MenuFlags::MOVING, true);
                    }
                }
                // Only a box that was not at its place is put at its new height.
                let y = truncate_to_i32(f32::from(self.box_y) + self.boxes[box_index].y);
                self.zoombox_at(box_index).set_y(y);
            }
        }
    }

    /// F40, `func_80802A9C_gcnewoption`: forgets the statuses seen of the boxes and the title.
    #[doc(alias = "func_80802A9C_gcnewoption")]
    pub fn forget_statuses(&mut self) {
        for slot in 0..usize::try_from(self.visible_count).unwrap_or(0) {
            self.boxes[slot].status = None;
        }
        self.title_status = None;
    }

    /// F41, `func_80802B24_gcnewoption`: sets or clears the bit that says the boxes but the chosen one are
    /// hidden.
    #[doc(alias = "func_80802B24_gcnewoption")]
    pub fn set_others_hidden(&mut self, on: bool) {
        self.flags.set(MenuFlags::OTHERS_HIDDEN, on);
    }

    /// The box in a slot of the array (a missing one panics where the original dereferences it).
    fn zoombox_at(&mut self, index: usize) -> &mut Zoombox {
        self.boxes[index].zoombox.as_deref_mut().expect(NO_BOX)
    }

    /// The status of the box in a slot of the array.
    fn box_status(&self, index: usize) -> ZoomboxStatus {
        self.boxes[index].zoombox.as_deref().expect(NO_BOX).status()
    }

    /// The status of the title box.
    fn title_box_status(&self) -> Option<ZoomboxStatus> {
        self.title.as_deref().map(Zoombox::status)
    }
}

// ---------------------------------------------------------------- the world's access to a box

/// Calls `f` with the world and the box in slot `index` of the array, taken out of the menu for the call (the
/// menu is looked up again after it).
///
/// # Panics
///
/// "option menu: no box in the slot" without it.
pub(crate) fn with_box<W: OptionMenuServices, R>(
    world: &mut W,
    at: OptionMenuAt,
    index: usize,
    f: impl FnOnce(&mut W, &mut Zoombox) -> R,
) -> R {
    let mut zoombox = world.option_menu(at).boxes[index]
        .zoombox
        .take()
        .expect(NO_BOX);
    let result = f(world, &mut zoombox);
    world.option_menu(at).boxes[index].zoombox = Some(zoombox);
    result
}

/// Calls `f` with the world and the title box, taken out of the menu for the call.
///
/// # Panics
///
/// "option menu: no box in the slot" without a title.
pub(crate) fn with_title<W: OptionMenuServices, R>(
    world: &mut W,
    at: OptionMenuAt,
    f: impl FnOnce(&mut W, &mut Zoombox) -> R,
) -> R {
    let mut zoombox = world.option_menu(at).title.take().expect(NO_BOX);
    let result = f(world, &mut zoombox);
    world.option_menu(at).title = Some(zoombox);
    result
}

/// `_gldbstring_entrypoint_1(menu->strings, text)`: the text of a string number in the menu's table.
///
/// # Panics
///
/// "option menu: no strings" for a menu without a table (the original reads through a null pointer).
pub(crate) fn text_of<W: OptionMenuServices>(
    world: &mut W,
    at: OptionMenuAt,
    text: i16,
) -> Option<TextRef> {
    let table = world
        .option_menu(at)
        .strings
        .clone()
        .expect("option menu: no strings");
    world.find_menu_string(&table.0, text)
}

// ---------------------------------------------------------------- making and freeing

/// F34, `func_80800D28_gcnewoption`: makes the boxes of the options and the title box.
#[doc(alias = "func_80800D28_gcnewoption")]
pub fn create_boxes<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let count = i32::from(world.option_menu(at).visible_count);
    for i in 0..count {
        let index = option_index(i);
        let menu = world.option_menu(at);
        let spacing = menu.spacing;
        let y = truncate_to_i32((i + 1) as f32 * spacing + f32::from(menu.box_y));
        let portrait = menu.options[index].portrait;
        let right_side = menu.look.contains(MenuLook::RIGHT_SIDE);
        let mut zoombox = new_zoombox(world, y, portrait, VoiceMode::SILENT, right_side, None);
        let menu = world.option_menu(at);
        zoombox.set_duration(45.0);
        zoombox.set_open_duration(0.3);
        zoombox.place(
            i32::from(menu.box_x),
            menu.box_scale,
            menu.box_open_extent,
            false,
        );
        zoombox.set_translucent(menu.look.contains(MenuLook::TRANSLUCENT));
        zoombox.set_sounds(!menu.silent);
        if menu.look.contains(MenuLook::WAVY) {
            zoombox.configure(100.0, 0, 2, 0.1, false, false);
        }
        if menu.mode_is(OptionMode::Display) {
            zoombox.set_duration(1000.0);
            zoombox.set_lit(false);
        }
        let slot = &mut menu.boxes[index];
        slot.zoombox = Some(zoombox);
        slot.y = (i + 1) as f32 * spacing;
        slot.shown_colour = [255; 3];
        slot.shown_text = -1;
        slot.shown_portrait = portrait.0 as u8;
    }
    let menu = world.option_menu(at);
    menu.selected = if menu.mode_is(OptionMode::Display) {
        -1
    } else {
        0
    };
    menu.first_visible = 0;
    menu.flags.set(MenuFlags::CANCELLED, false);
    if menu.flags.contains(MenuFlags::NO_TITLE) {
        menu.title = None;
    } else {
        let portrait = menu.title_portrait;
        let zoombox = new_zoombox(world, 0x1C, portrait, VoiceMode(0), false, None);
        world.option_menu(at).title = Some(zoombox);
        if !world.option_menu(at).look.contains(MenuLook::TITLE_LATER) {
            let menu = world.option_menu(at);
            menu.look.set(MenuLook::TITLE_SET, true);
            let text = menu.title_text;
            let line = text_of(world, at, text);
            with_title(world, at, |_, zoombox| {
                zoombox.set_string(line);
            });
        }
        let menu = world.option_menu(at);
        let (silent, wavy) = (menu.silent, menu.look.contains(MenuLook::WAVY));
        with_title(world, at, |_, zoombox| {
            zoombox.set_sounds(!silent);
            if wavy {
                zoombox.configure(30.0, 0, 2, 0.1, false, false);
            }
        });
    }
    world.option_menu(at).forget_statuses();
}

/// `gczoombox_entrypoint_0` for a box of the menu: the release, then the heap takes the block back.
fn free_box<W: OptionMenuBounds>(world: &mut W, mut zoombox: Box<Zoombox>) {
    release_zoombox(world, &mut zoombox);
    world.free_zoombox_block(zoombox);
}

/// F36, `func_8080103C_gcnewoption`: frees the boxes and the title.
#[doc(alias = "func_8080103C_gcnewoption")]
pub fn free_boxes<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let count = usize::try_from(world.option_menu(at).visible_count).unwrap_or(0);
    for i in 0..count {
        let menu = world.option_menu(at);
        if let Some(zoombox) = menu.boxes[i].zoombox.take() {
            free_box(world, zoombox);
            world.option_menu(at).boxes[i].status = None;
        }
    }
    if let Some(title) = world.option_menu(at).title.take() {
        free_box(world, title);
        world.option_menu(at).title_status = None;
    }
}

/// F37, `func_808010E0_gcnewoption`: plays the voice of an option's portrait, unless the menu is silent.
#[doc(alias = "func_808010E0_gcnewoption")]
pub fn play_option_voice<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, item: i32) {
    let menu = world.option_menu(at);
    if !menu.silent {
        let portrait = menu.options[option_index(item)].portrait;
        play_portrait_voice(world, portrait);
    }
}

/// F38, `func_808012C8_gcnewoption`: plays the sound of a toggle value (0, 1 or -1; nothing for others).
#[doc(alias = "func_808012C8_gcnewoption")]
pub fn play_toggle_sound<W: OptionMenuBounds>(world: &mut W, value: i16) {
    let track = match value {
        0 => TRACK_OFF,
        1 => TRACK_ON,
        -1 => TRACK_UNSELECTABLE,
        _ => return,
    };
    world.start_track_if_free(track);
}

// ---------------------------------------------------------------- one frame of the boxes

/// F35, `func_808019D0_gcnewoption`: one frame of the boxes and the title: their highlight and light, the
/// voice of the selected one, the slide, the title's status; the language is noted last.
#[doc(alias = "func_808019D0_gcnewoption")]
pub fn update_boxes<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let menu = world.option_menu(at);
    if !menu.look.contains(MenuLook::FROZEN) {
        let selected_slot = menu.slot_of_option(i32::from(menu.selected));
        let count = i32::from(menu.visible_count);
        for slot in 0..count {
            let menu = world.option_menu(at);
            let box_index = menu.box_of_slot(slot);
            let item = menu.option_of_slot(slot);
            refresh_box(world, at, slot);
            let menu = world.option_menu(at);
            let is_selected = selected_slot == slot;
            let highlighted = if menu.look.contains(MenuLook::SELECTION_LIT) {
                is_selected
            } else {
                menu.options[option_index(item)].lit != 0
            };
            let was_lit = with_box(world, at, box_index, |_, zoombox| {
                zoombox.set_highlighted(highlighted);
                zoombox.is_lit()
            });
            if is_selected && !was_lit {
                play_option_voice(world, at, item);
            }
            with_box(world, at, box_index, |world, zoombox| {
                zoombox.set_lit(is_selected);
                update_zoombox(world, zoombox);
            });
        }
        world.option_menu(at).slide_boxes();
    }
    if world.option_menu(at).title.is_some() {
        let status = with_title(world, at, |world, zoombox| {
            let status = zoombox.status();
            update_zoombox(world, zoombox);
            status
        });
        let menu = world.option_menu(at);
        if matches!(menu.state as u8, 3..=5) {
            menu.title_status = Some(status);
        }
    }
    let language = world.language();
    world.option_menu(at).language = language as i16;
}

/// F44, `func_808027DC_gcnewoption`: shows a slot's option in its box again when the text, the colour, the
/// portrait (as a byte) or the language changed.
#[doc(alias = "func_808027DC_gcnewoption")]
pub fn refresh_box<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, slot: i32) {
    let menu = world.option_menu(at);
    let item = menu.option_of_slot(slot);
    let box_index = menu.box_of_slot(slot);
    let option = menu.options[option_index(item)];
    let language = world.language();
    let menu = world.option_menu(at);
    let shown = &menu.boxes[box_index];
    if i32::from(option.text) != i32::from(shown.shown_text)
        || shown.shown_colour != option.colour
        || i32::from(shown.shown_portrait) != i32::from(option.portrait.0)
        || language != i32::from(menu.language)
    {
        with_box(world, at, box_index, |_, zoombox| {
            zoombox.clear();
            zoombox.set_color(option.colour);
        });
        let line = text_of(world, at, option.text);
        with_box(world, at, box_index, |world, zoombox| {
            zoombox.set_string(line);
            zoombox.set_highlighted(option.lit != 0);
            replace_zoombox_portrait(world, zoombox, option.portrait);
        });
        let shown = &mut world.option_menu(at).boxes[box_index];
        shown.shown_text = option.text;
        shown.shown_colour = option.colour;
        shown.shown_portrait = option.portrait.0 as u8;
    }
}

/// F43, `func_80802998_gcnewoption`: steps the title's cycle of texts: when its time is up the next text
/// (after the last, the one before the first) is shown; while the page is done the time runs.
#[doc(alias = "func_80802998_gcnewoption")]
pub fn cycle_title<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let menu = world.option_menu(at);
    if menu.title.is_none() || (menu.title_first == 0 && menu.title_last == 0) {
        return;
    }
    if menu.title_timer <= 0.0 {
        let mut next = menu.title_text.wrapping_add(1);
        if menu.title_last < next {
            next = menu.title_first.wrapping_sub(1);
        }
        with_title(world, at, |_, zoombox| {
            zoombox.clear();
        });
        let line = text_of(world, at, next);
        with_title(world, at, |_, zoombox| {
            zoombox.set_string(line);
        });
        let menu = world.option_menu(at);
        menu.look.set(MenuLook::TITLE_SET, true);
        menu.title_text = next;
        menu.title_timer = menu.title_period;
    } else if menu.title_box_status() == Some(ZoomboxStatus::PAGE_DONE) {
        let delta = world.frame_delta();
        world.option_menu(at).title_timer -= delta;
    }
}

// ---------------------------------------------------------------- the steps that open and close

/// F39, `func_80801E68_gcnewoption`: opens the boxes one after the other (the first after the title, each
/// after the one before it slid in or its delay ran out); whether all are open.
#[doc(alias = "func_80801E68_gcnewoption")]
pub fn open_boxes<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let mut all_ready = true;
    let count = usize::try_from(world.option_menu(at).visible_count).unwrap_or(0);
    for i in 0..count {
        let state = world.option_menu(at).box_status(i);
        match state {
            ZoomboxStatus::NONE => {
                let go = if i == 0 {
                    let menu = world.option_menu(at);
                    menu.title.is_none()
                        || matches!(
                            menu.title_box_status(),
                            Some(
                                ZoomboxStatus::SLID_IN
                                    | ZoomboxStatus::OPENED
                                    | ZoomboxStatus::PAGE_DONE
                            )
                        )
                        || {
                            let delta = world.frame_delta();
                            countdown_step(&mut world.option_menu(at).title_delay, delta)
                        }
                } else {
                    let menu = world.option_menu(at);
                    matches!(
                        menu.box_status(i - 1),
                        ZoomboxStatus::SLID_IN | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE
                    ) || {
                        let delta = world.frame_delta();
                        countdown_step(&mut world.option_menu(at).boxes[i - 1].delay, delta)
                    }
                };
                if go {
                    let menu = world.option_menu(at);
                    menu.zoombox_at(i).request_slide_in();
                    if menu.boxes[i].delay == 0.0 {
                        menu.boxes[i].delay = menu.open_delay;
                    }
                }
            }
            ZoomboxStatus::SLID_IN => {
                let menu = world.option_menu(at);
                menu.zoombox_at(i).request_open();
                menu.boxes[i].status = Some(state);
            }
            ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE => {
                world.option_menu(at).boxes[i].status = Some(state);
            }
            _ => {}
        }
        if world.option_menu(at).boxes[i]
            .status
            .is_none_or(|status| status.0 == 0)
        {
            all_ready = false;
        }
    }
    let menu = world.option_menu(at);
    if let Some(state) = menu.title_box_status() {
        if state == ZoomboxStatus::NONE {
            all_ready = false;
            if Some(state) != menu.title_status {
                let title = menu.title.as_deref_mut().expect(NO_BOX);
                title.request_slide_in();
                title.request_open();
                if menu.title_delay == 0.0 {
                    menu.title_delay = menu.open_delay;
                }
            }
        }
        world.option_menu(at).title_status = Some(state);
    }
    all_ready
}

/// Whether a status is one of the three of a box that is opening or open.
fn is_opening(status: ZoomboxStatus) -> bool {
    matches!(
        status,
        ZoomboxStatus::NONE | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE
    )
}

/// F40, `func_808020C4_gcnewoption`: closes all boxes and the title (the boxes slide out when none is still
/// opening); whether they are all out.
#[doc(alias = "func_808020C4_gcnewoption")]
pub fn close_all<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let menu = world.option_menu(at);
    let count = usize::try_from(menu.visible_count).unwrap_or(0);
    let mut any_active = (0..count).any(|i| is_opening(menu.box_status(i)));
    if let Some(state) = menu.title_box_status() {
        any_active |= is_opening(state);
    }
    let mut all_settled = true;
    for i in 0..count {
        let state = world.option_menu(at).box_status(i);
        match state {
            ZoomboxStatus::NONE | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE => {
                all_settled = false;
                if Some(state) != world.option_menu(at).boxes[i].status {
                    with_box(world, at, i, |world, zoombox| {
                        close_zoombox(world, zoombox);
                    });
                }
                world.option_menu(at).boxes[i].status = Some(state);
            }
            ZoomboxStatus::CLOSED => {
                all_settled = false;
                if !any_active {
                    let menu = world.option_menu(at);
                    if Some(state) != menu.boxes[i].status {
                        menu.zoombox_at(i).request_slide_out();
                    }
                    menu.boxes[i].status = Some(state);
                }
            }
            _ => world.option_menu(at).boxes[i].status = Some(state),
        }
    }
    if let Some(state) = world.option_menu(at).title_box_status() {
        let previous = world.option_menu(at).title_status;
        match state {
            ZoomboxStatus::RESET => {}
            ZoomboxStatus::NONE | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE => {
                all_settled = false;
                if Some(state) != previous {
                    with_title(world, at, |world, zoombox| {
                        close_zoombox(world, zoombox);
                    });
                }
            }
            ZoomboxStatus::CLOSED => {
                all_settled = false;
                if Some(state) != previous {
                    world
                        .option_menu(at)
                        .title
                        .as_deref_mut()
                        .expect(NO_BOX)
                        .request_slide_out();
                }
            }
            _ => {}
        }
        world.option_menu(at).title_status = Some(state);
    }
    all_settled
}

/// F41, `func_808022E0_gcnewoption`: closes the boxes but the chosen one; whether they are settled.
#[doc(alias = "func_808022E0_gcnewoption")]
pub fn close_others<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let mut settled = true;
    let count = i32::from(world.option_menu(at).visible_count);
    for i in 0..count {
        let menu = world.option_menu(at);
        if menu.option_of_slot(i) == i32::from(menu.selected) {
            continue;
        }
        let slot = menu.box_of_slot(i);
        let state = menu.box_status(slot);
        let changed = Some(state) != menu.boxes[slot].status;
        match state {
            ZoomboxStatus::NONE | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE => {
                settled = false;
                if changed {
                    let zoombox = menu.zoombox_at(slot);
                    zoombox.request_close();
                    zoombox.request_slide_out();
                }
            }
            ZoomboxStatus::CLOSED if changed => {
                menu.zoombox_at(slot).request_slide_out();
            }
            _ => {}
        }
        menu.boxes[slot].status = Some(state);
    }
    settled
}

/// F42, `func_8080241C_gcnewoption`: closes the boxes but the chosen one at once and forgets what they show;
/// whether they are settled.
#[doc(alias = "func_8080241C_gcnewoption")]
pub fn hide_others_step<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let mut settled = true;
    let count = i32::from(world.option_menu(at).visible_count);
    for i in 0..count {
        let menu = world.option_menu(at);
        if menu.option_of_slot(i) == i32::from(menu.selected) {
            continue;
        }
        let slot = menu.box_of_slot(i);
        let state = menu.box_status(slot);
        if matches!(
            state,
            ZoomboxStatus::NONE | ZoomboxStatus::OPENED | ZoomboxStatus::PAGE_DONE
        ) {
            settled = false;
            if Some(state) != menu.boxes[slot].status {
                with_box(world, at, slot, |world, zoombox| {
                    close_zoombox(world, zoombox);
                });
                world.option_menu(at).boxes[slot].shown_text = -1;
            }
        }
        world.option_menu(at).boxes[slot].status = Some(state);
    }
    settled
}

/// F42, `func_80802534_gcnewoption`: opens the boxes but the chosen one again; whether they are settled.
#[doc(alias = "func_80802534_gcnewoption")]
pub fn show_others_step<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let mut settled = true;
    let count = i32::from(world.option_menu(at).visible_count);
    for i in 0..count {
        let menu = world.option_menu(at);
        if menu.option_of_slot(i) == i32::from(menu.selected) {
            continue;
        }
        let slot = menu.box_of_slot(i);
        let state = menu.box_status(slot);
        let changed = Some(state) != menu.boxes[slot].status;
        match state {
            ZoomboxStatus::NONE => {
                settled = false;
                if changed {
                    let zoombox = menu.zoombox_at(slot);
                    zoombox.request_slide_in();
                    zoombox.request_open();
                }
            }
            ZoomboxStatus::CLOSED => {
                settled = false;
                if changed {
                    menu.zoombox_at(slot).request_open();
                }
            }
            _ => {}
        }
        menu.boxes[slot].status = Some(state);
    }
    settled
}

/// F41, `func_80802674_gcnewoption`: closes the chosen box and the title; whether they are settled.
#[doc(alias = "func_80802674_gcnewoption")]
pub fn close_chosen<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    let mut settled = true;
    let menu = world.option_menu(at);
    let slot = menu.box_of_slot(menu.slot_of_option(i32::from(menu.selected)));
    let state = menu.box_status(slot);
    let changed = Some(state) != menu.boxes[slot].status;
    match state {
        ZoomboxStatus::NONE | ZoomboxStatus::PAGE_DONE => {
            if changed {
                with_box(world, at, slot, |world, zoombox| {
                    dismiss_zoombox(world, zoombox);
                });
            }
            settled = false;
        }
        ZoomboxStatus::CLOSED => {
            if changed {
                world.option_menu(at).zoombox_at(slot).request_slide_out();
            }
            settled = false;
        }
        _ => {}
    }
    world.option_menu(at).boxes[slot].status = Some(state);
    if let Some(state) = world.option_menu(at).title_box_status() {
        let changed = Some(state) != world.option_menu(at).title_status;
        match state {
            ZoomboxStatus::NONE
            | ZoomboxStatus::OPENED
            | ZoomboxStatus::PAGE_DONE
            | ZoomboxStatus::RESET => {
                settled = false;
                if changed {
                    with_title(world, at, |world, zoombox| {
                        dismiss_zoombox(world, zoombox);
                    });
                }
            }
            ZoomboxStatus::CLOSED => {
                settled = false;
                if changed {
                    world
                        .option_menu(at)
                        .title
                        .as_deref_mut()
                        .expect(NO_BOX)
                        .request_slide_out();
                }
            }
            _ => {}
        }
        world.option_menu(at).title_status = Some(state);
    }
    settled
}
