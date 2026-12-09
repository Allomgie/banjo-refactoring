//! `subsystems::ui::infobar` (TUs `sc/infobar.c`, `sc/custom.c`, `sc/custom_big.c`, `sc/custom_banjo.c` and
//! `ch/honeyb.c` entry point 2): the box of one HUD counter.
//!
//! The box slides open and closed, shows an item's icon (animated for some items), draws the value in one of nine
//! styles (a number, "value/max", a clock, the big font, a row of icons, the air meter, Honey B's growing
//! honeycomb row) and cross-fades to another item's icon when the counter's slot changes item. The counter slots
//! (`CounterSlot::infobar`, `ui.rs`) make, update, draw and free it.
//!
//! `Infobar` is a plain record (0x34 bytes in the original) held by the slot. The setters and getters are its
//! methods; the functions that start or stop the icon's animator, read the frame time, draw or ask the player's air
//! are free functions `(world, &mut Infobar, ...)` over the narrow trait [`InfobarServices`] (one method per
//! original callee; the holder takes the box out of the slot for the call). The original's table of the styles
//! (`D_80800D54`: a draw function, a width function and a scale per row) is the enum [`InfobarStyleKind`] with two
//! matches; **there are no function-pointer hooks** in this unit.
//!
//! | Original | Rust |
//! |---|---|
//! | `scinfobar_entrypoint_0`, `_1`, `_2` | [`new_infobar`], [`free_infobar`], [`update_infobar`] |
//! | `scinfobar_entrypoint_3` to `_10` | [`Infobar::set_style`], [`Infobar::set_extra`], [`Infobar::set_tint`], [`show_infobar`], [`Infobar::swap_item`], [`Infobar::set_value`], [`Infobar::set_max`], [`Infobar::set_slide_length`] |
//! | `scinfobar_entrypoint_11` to `_23` | [`Infobar::slide_offset`] and the fields of [`Infobar`] (aliases on the fields), [`Infobar::is_hidden`], [`Infobar::is_shown`], [`Infobar::is_opening`] |
//! | `func_80800000` to `func_80800144` | [`start_icon`], [`Infobar::clear_deferred`], [`finish_swap`], [`enter_state`] |
//! | `scinfobar_entrypoint_24`, `func_80800608`, `func_808006EC` | [`draw_infobar`], [`draw_icon`], [`draw_frame`] |
//! | the draws and widths of `sc/custom*.c`, `ch/honeyb.c` entry point 2 | [`counter_text`] and [`icon_row`], through [`InfobarStyleKind::draw`] and [`InfobarStyleKind::width`] |
//!
//! # Equivalence decisions
//!
//! * The width function is called by the original with the record still in the first argument register (the table's
//!   functions take the record); the port passes the record (`enter_state`).
//! * The width functions of `custom.c` and `custom_big.c` return their helper's result without a `return` (K&R);
//!   the port returns it. `sccustom_entrypoint_4` calls the value getter without its argument (the record stays in
//!   the register); the port reads the record's value.
//! * `scinfobar_entrypoint_3` is a K&R `int` without `return`; no caller uses the value.
//! * The animator's id is a byte; the original treats the id 0 as "no animator" everywhere (a created animator
//!   with id 0 is never drawn nor freed); [`start_icon`] stores the id as it is and [`Infobar::icon`] is `None` for 0.
//! * The static text buffers (16 bytes each) are locals of the draws.
//!
//! # Glitches
//!
//! * An item of 99 or more (the icon table has 99 rows) reads beside the table in `start_icon` and `draw_icon` (the
//!   draw tests `< 100`): the port panics "infobar item beyond the icon table". The items come from the counter
//!   entries (ROM data of the HUD), none known to reach 99.
//! * A style of 9 or more reads beside the style table: [`InfobarStyleKind::from_raw`] panics "infobar style beyond the
//!   style table".
//! * A counter text of more than 15 characters overflows the original's 16-byte static buffer into the next
//!   object: the port panics "counter text beyond its 16-byte buffer" (`counter_text`).

pub mod counter_text;
pub mod icon_row;

use crate::actors::framework::world::AssetRef;
use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;
use std::rc::Rc;

/// The id of an item's icon animator (`bt_render::sprite::frame_animator`; 0 is "none" in the original).
pub type AnimatorId = u8;

/// A reference to an icon's animation keys (ROM content, resolved by the concrete world).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InfobarAnimationKeysRef(pub u32);

/// T2. The slide state of the box (written only by this TU: the literals 0x64 to 0x67).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BarState {
    /// 0x64.
    #[default]
    Hidden = 0x64,
    /// 0x65.
    Opening = 0x65,
    /// 0x66.
    Shown = 0x66,
    /// 0x67.
    Closing = 0x67,
}

impl BarState {
    /// The state of a byte of the original's record.
    ///
    /// # Panics
    ///
    /// For a byte this TU never writes.
    #[must_use]
    pub fn from_raw(raw: u8) -> BarState {
        match raw {
            0x64 => BarState::Hidden,
            0x65 => BarState::Opening,
            0x66 => BarState::Shown,
            0x67 => BarState::Closing,
            _ => panic!("infobar state beyond the slide states"),
        }
    }
}

/// T3. The tint of the value text (the literals 0, 1 and 2; reset to 0 each update).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Tint {
    /// 0: the text's own colour.
    #[default]
    None = 0,
    /// 1: grey.
    Grey = 1,
    /// 2: a grey level that pulses with the frame counter.
    Pulse = 2,
}

impl Tint {
    /// The tint of the original's byte.
    ///
    /// # Panics
    ///
    /// For a value the callers never pass.
    #[must_use]
    pub fn from_raw(raw: i32) -> Tint {
        match raw {
            0 => Tint::None,
            1 => Tint::Grey,
            2 => Tint::Pulse,
            _ => panic!("infobar tint beyond the three tints"),
        }
    }
}

/// T4. The style of a box: how its value is drawn (the original's table of nine rows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum InfobarStyleKind {
    /// 0: the value as a number.
    #[default]
    Number = 0,
    /// 1: "value/max" (the tint turns grey when they are equal).
    Fraction = 1,
    /// 2: a row of icons, one per maximum.
    IconRow = 2,
    /// 3: the air meter.
    AirMeter = 3,
    /// 4: the value as a clock.
    Clock = 4,
    /// 5: the value in the big font.
    BigNumber = 5,
    /// 6: "value/max" in the big font.
    BigFraction = 6,
    /// 7: Honey B's row of icons, the last one growing by a fraction.
    GrowingIconRow = 7,
    /// 8: the value as a number, "LOTS" for 999.
    NumberOrLots = 8,
}

impl InfobarStyleKind {
    /// The style of the original's word.
    ///
    /// # Panics
    ///
    /// For 9 and up (and for a negative word): the original reads beside its style table.
    #[must_use]
    pub fn from_raw(raw: i32) -> InfobarStyleKind {
        match raw {
            0 => InfobarStyleKind::Number,
            1 => InfobarStyleKind::Fraction,
            2 => InfobarStyleKind::IconRow,
            3 => InfobarStyleKind::AirMeter,
            4 => InfobarStyleKind::Clock,
            5 => InfobarStyleKind::BigNumber,
            6 => InfobarStyleKind::BigFraction,
            7 => InfobarStyleKind::GrowingIconRow,
            8 => InfobarStyleKind::NumberOrLots,
            _ => panic!("infobar style beyond the style table"),
        }
    }

    /// Draws the value of the box in this style (the table's draw function).
    pub fn draw<W: InfobarServices>(
        self,
        world: &mut W,
        gfx: &mut DisplayList,
        bar: &mut Infobar,
        x: i32,
        y: i32,
    ) {
        match self {
            InfobarStyleKind::Number => counter_text::draw_number(world, gfx, bar, x, y),
            InfobarStyleKind::Fraction => counter_text::draw_fraction(world, gfx, bar, x, y),
            InfobarStyleKind::IconRow => icon_row::draw_icon_row(world, gfx, bar, x, y),
            InfobarStyleKind::AirMeter => icon_row::draw_air_meter(world, gfx, bar, x, y),
            InfobarStyleKind::Clock => counter_text::draw_clock(world, gfx, bar, x, y),
            InfobarStyleKind::BigNumber => counter_text::draw_big_number(world, gfx, bar, x, y),
            InfobarStyleKind::BigFraction => counter_text::draw_big_fraction(world, gfx, bar, x, y),
            InfobarStyleKind::GrowingIconRow => icon_row::draw_growing_row(world, gfx, bar, x, y),
            InfobarStyleKind::NumberOrLots => {
                counter_text::draw_number_or_lots(world, gfx, bar, x, y)
            }
        }
    }

    /// The width of the box's value in this style (the table's width function), in pixels.
    pub fn width<W: InfobarServices>(self, world: &mut W, bar: &Infobar) -> i32 {
        match self {
            InfobarStyleKind::Number => counter_text::number_width(world, bar),
            InfobarStyleKind::Fraction => counter_text::fraction_width(world, bar),
            InfobarStyleKind::IconRow | InfobarStyleKind::GrowingIconRow => {
                icon_row::icon_row_width(bar)
            }
            InfobarStyleKind::AirMeter => icon_row::air_meter_width(world, bar),
            InfobarStyleKind::Clock => counter_text::clock_width(world, bar),
            InfobarStyleKind::BigNumber => counter_text::big_number_width(world, bar),
            InfobarStyleKind::BigFraction => counter_text::big_fraction_width(world, bar),
            InfobarStyleKind::NumberOrLots => counter_text::number_or_lots_width(world, bar),
        }
    }
}

/// T5. The infobar's item: the index of the icon table (the counter slot's "style").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InfobarItem(pub i16);

/// T1. One counter's box on the screen (the original's 0x34-byte record).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Infobar {
    /// +0x00.
    pub state: BarState,
    /// +0x01: the slot's layout (ROM); 2 mirrors the text, the frame turns `side` times 90 degrees.
    #[doc(alias = "scinfobar_entrypoint_15")]
    pub side: u8,
    /// +0x02: the state at which a pending item swap completes (`Opening` or `Closing`); `None` for no swap.
    pub swap_after: Option<BarState>,
    /// +0x04.
    #[doc(alias = "scinfobar_entrypoint_16")]
    pub item: InfobarItem,
    /// +0x06: the item the cross-fade goes to (-1 in the original: none).
    pub next_item: Option<InfobarItem>,
    /// +0x08: the pixels the box slides (the width of its text; `set_slide_length` stores the low half).
    #[doc(alias = "scinfobar_entrypoint_12")]
    pub slide_length: i16,
    /// +0x0A.
    #[doc(alias = "scinfobar_entrypoint_17")]
    pub tint: Tint,
    /// +0x0C: the style's scale.
    #[doc(alias = "scinfobar_entrypoint_18")]
    pub scale: f32,
    /// +0x14: 0 closed, 1 open.
    #[doc(alias = "scinfobar_entrypoint_13")]
    pub slide: f32,
    /// +0x18: per second.
    pub slide_speed: f32,
    /// +0x1C.
    pub style: InfobarStyleKind,
    /// +0x20.
    #[doc(alias = "scinfobar_entrypoint_19")]
    pub value: i32,
    /// +0x24.
    #[doc(alias = "scinfobar_entrypoint_20")]
    pub max: i32,
    /// +0x28: the icon-row mode, or the bits of an `f32` (see [`Infobar::extra_fraction`]).
    #[doc(alias = "scinfobar_entrypoint_14")]
    pub extra: i32,
    /// +0x2C: the value set while a swap is pending.
    pub deferred_value: i16,
    /// +0x2E: the maximum set while a swap is pending.
    pub deferred_max: i16,
    /// +0x30: the style set while a swap is pending (cleared to the style 0).
    pub deferred_style: InfobarStyleKind,
    /// +0x32: the icon's animator.
    pub icon: Option<AnimatorId>,
}

impl Infobar {
    /// `scinfobar_entrypoint_3`: sets the style; while a swap is pending only the deferred style is set. The
    /// style's scale comes from the style table (ROM).
    #[doc(alias = "scinfobar_entrypoint_3")]
    pub fn set_style(&mut self, tables: &InfobarTables, style: InfobarStyleKind) {
        if self.swap_after.is_some() {
            self.deferred_style = style;
        } else {
            self.style = style;
            self.scale = tables.style_scales[style as usize];
        }
    }

    /// `scinfobar_entrypoint_4`: sets the icon-row mode (or the bits of a fraction).
    #[doc(alias = "scinfobar_entrypoint_4")]
    pub fn set_extra(&mut self, extra: i32) {
        self.extra = extra;
    }

    /// `scinfobar_entrypoint_5`: sets the tint.
    #[doc(alias = "scinfobar_entrypoint_5")]
    pub fn set_tint(&mut self, tint: Tint) {
        self.tint = tint;
    }

    /// `scinfobar_entrypoint_8`: sets the value; while a swap is pending only its deferred half (16 bits).
    #[doc(alias = "scinfobar_entrypoint_8")]
    pub fn set_value(&mut self, value: i32) {
        if self.swap_after.is_some() {
            self.deferred_value = value as i16;
        } else {
            self.value = value;
        }
    }

    /// `scinfobar_entrypoint_9`: sets the maximum; while a swap is pending only its deferred half (16 bits).
    #[doc(alias = "scinfobar_entrypoint_9")]
    pub fn set_max(&mut self, max: i32) {
        if self.swap_after.is_some() {
            self.deferred_max = max as i16;
        } else {
            self.max = max;
        }
    }

    /// `scinfobar_entrypoint_7`: asks for a cross-fade to another item. `false` while one is pending; an item the
    /// box shows or goes to already is left (`true`).
    #[doc(alias = "scinfobar_entrypoint_7")]
    pub fn swap_item(&mut self, item: i32) -> bool {
        if self.swap_after.is_some() {
            return false;
        }
        let next = self.next_item.map_or(-1, |next| i32::from(next.0));
        if item == i32::from(self.item.0) || item == next {
            return true;
        }
        self.next_item = Some(InfobarItem(item as i16));
        self.swap_after = Some(
            if matches!(self.state, BarState::Shown | BarState::Opening) {
                BarState::Closing
            } else {
                BarState::Opening
            },
        );
        true
    }

    /// `scinfobar_entrypoint_10`: sets how far the box slides; the speed follows (250 pixels per slide length
    /// frame).
    #[doc(alias = "scinfobar_entrypoint_10")]
    pub fn set_slide_length(&mut self, length: i32) {
        self.slide_length = length as i16;
        self.slide_speed = 250.0 / length as f32;
    }

    /// `scinfobar_entrypoint_11`: how far the box has slid, in pixels.
    #[doc(alias = "scinfobar_entrypoint_11")]
    #[must_use]
    pub fn slide_offset(&self) -> i32 {
        truncate_to_i32(f32::from(self.slide_length) * self.slide)
    }

    /// `func_808000B0`: clears the deferred value, maximum and style.
    #[doc(alias = "func_808000B0_scinfobar")]
    pub fn clear_deferred(&mut self) {
        self.deferred_style = InfobarStyleKind::Number;
        self.deferred_max = 0;
        self.deferred_value = 0;
    }

    /// `scinfobar_entrypoint_21`: whether the box is hidden.
    #[doc(alias = "scinfobar_entrypoint_21")]
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.state == BarState::Hidden
    }

    /// `scinfobar_entrypoint_22`: whether the box is fully shown.
    #[doc(alias = "scinfobar_entrypoint_22")]
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.state == BarState::Shown
    }

    /// `scinfobar_entrypoint_23`: whether the box is opening.
    #[doc(alias = "scinfobar_entrypoint_23")]
    #[must_use]
    pub fn is_opening(&self) -> bool {
        self.state == BarState::Opening
    }

    /// The icon-row mode word read as an `f32` (Honey B's growing row keeps the fraction of the last icon there).
    #[must_use]
    pub fn extra_fraction(&self) -> f32 {
        f32::from_bits(u32::from_ne_bytes(self.extra.to_ne_bytes()))
    }
}

/// T7. One row of the icon table (`D_808008B0`, 99 rows of 12 bytes: ROM content, I9).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InfobarIconRow {
    /// +0: the icon's sprite.
    pub icon: i16,
    /// +2, +3: the icon's offset in the box.
    pub offset: [i8; 2],
    /// +4: the scale the icon is drawn at in 256ths (0: the dialog's own).
    pub draw_scale: i16,
    /// +6 bit 15: draws the icon mirrored.
    pub mirrored: bool,
    /// +6 low 15 bits: the animation's duration scale in 256ths (0: no animator); a signed 15-bit field.
    pub animation_scale: u16,
    /// +8: the animation's keys (`None`: the animator's own).
    pub keys: Option<InfobarAnimationKeysRef>,
}

impl InfobarIconRow {
    /// The animation scale as the original's signed 15-bit field.
    #[must_use]
    pub fn animation_scale_signed(&self) -> i16 {
        ((self.animation_scale << 1) as i16) >> 1
    }
}

/// T7. The tables of the overlay (ROM content, I9): the icon table, the style table's scales and the text
/// `D_80800920` points to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InfobarTables {
    /// `D_808008B0`: 99 rows.
    pub icons: Vec<InfobarIconRow>,
    /// `D_80800D54`: the third word of each of the nine rows.
    pub style_scales: [f32; 9],
    /// The string `D_80800920` points to (the value 999's text).
    pub lots_text: Vec<u8>,
}

impl InfobarTables {
    /// The row of an item.
    ///
    /// # Panics
    ///
    /// For an item beside the table (negative or 99 and up): the original reads beside it.
    #[must_use]
    pub fn icon_row(&self, item: InfobarItem) -> InfobarIconRow {
        usize::try_from(item.0)
            .ok()
            .and_then(|index| self.icons.get(index))
            .copied()
            .expect("infobar item beyond the icon table")
    }
}

/// What the box needs of the rest of the game. Every method is one call of the original with its arguments and
/// result (the original's name in the docs).
pub trait InfobarServices {
    /// The overlay's tables (ROM).
    fn infobar_tables(&mut self) -> Rc<InfobarTables>;
    /// `func_800D8FF8`: the frame's time in seconds.
    fn frame_seconds(&mut self) -> f32;
    /// `func_8001211C`: the frame counter.
    fn frame_counter(&mut self) -> i32;
    /// `func_800E8B74`: makes a frame animator for a sprite; its id.
    fn animator_create(&mut self, sprite: i32) -> AnimatorId;
    /// `func_800E8D5C(id, keys, 0)`: gives an animator its keys.
    fn animator_set_keys(&mut self, id: AnimatorId, keys: InfobarAnimationKeysRef);
    /// `func_800E8D28`: sets an animator's duration scale.
    fn animator_set_duration(&mut self, id: AnimatorId, duration: f32);
    /// `func_800E8C08`: destroys an animator.
    fn animator_destroy(&mut self, id: AnimatorId);
    /// `func_800E8C58`: an animator's frame.
    fn animator_frame(&mut self, id: AnimatorId) -> i32;
    /// `_fxdialog_entrypoint_0`: resets the placement of the dialog's pictures.
    fn dialog_reset_placement(&mut self);
    /// `_fxdialog_entrypoint_1`: stores the origin of the dialog's pictures.
    fn dialog_set_origin(&mut self, x: i32, y: i32);
    /// `_fxdialog_entrypoint_2`: stores the scale of the dialog's pictures.
    fn dialog_set_scale(&mut self, scale: f32);
    /// `_fxdialog_entrypoint_3`: draws the dialog's model (the box's frame).
    fn dialog_draw_model(&mut self, gfx: &mut DisplayList, width: f32, turns: i32, alpha: i32);
    /// `_fxdialog_entrypoint_4`: draws a dialog sprite at an offset, mirrored on demand.
    #[allow(clippy::too_many_arguments)]
    fn dialog_draw_sprite(
        &mut self,
        gfx: &mut DisplayList,
        sprite: i32,
        frame: i32,
        dx: f32,
        dy: f32,
        alpha: i32,
        flip: bool,
    );
    /// `func_800B8C50`: resets the text style.
    fn text_reset(&mut self);
    /// `func_800B8C98`: sets the text font.
    fn text_set_font(&mut self, font: i32);
    /// `func_800B8CE0`: sets the text's gradient asset.
    fn text_set_gradient(&mut self, asset: i32);
    /// `func_800B8CBC`: sets the text's colour.
    fn text_set_colour(&mut self, red: u8, green: u8, blue: u8);
    /// `func_800B8C8C`: sets the text's alpha.
    fn text_set_alpha(&mut self, alpha: i32);
    /// `func_800B7F14`: begins drawing text into a list.
    fn text_begin(&mut self, gfx: &mut DisplayList);
    /// `func_800B8DEC`: draws one glyph.
    fn text_draw_glyph(&mut self, gfx: &mut DisplayList, x: i32, y: i32, glyph: u8);
    /// `func_800B811C`: ends the text.
    fn text_end(&mut self, gfx: &mut DisplayList);
    /// `func_800D674C`: the sprite asset of an id.
    fn sprite_asset(&mut self, id: i32) -> AssetRef;
    /// `func_800E257C`: sets the sprite renderer's alpha.
    fn sprite_set_alpha(&mut self, alpha: i32);
    /// `func_800E253C`: sets the sprite renderer's scale.
    fn sprite_set_scale(&mut self, scale: f32);
    /// `func_800E24F8`: sets the sprite renderer's primitive colour.
    fn sprite_set_colour(&mut self, red: i32, green: i32, blue: i32);
    /// `func_800E30E0(gfx, sprite, 0, xy)`: draws a sprite at a screen position (in quarter pixels).
    fn sprite_draw(&mut self, gfx: &mut DisplayList, sprite: AssetRef, frame: i32, xy: [i32; 2]);
    /// `func_800CF6B0`: the air the player has left, in icons.
    fn air_remaining(&mut self) -> i32;
    /// `func_800CF6D0`: the air meter's icons.
    fn air_capacity(&mut self) -> i32;
}

/// `scinfobar_entrypoint_0`: makes a box for an item; it starts hidden.
#[doc(alias = "scinfobar_entrypoint_0")]
pub fn new_infobar<W: InfobarServices>(
    world: &mut W,
    item: InfobarItem,
    side: u8,
    style: InfobarStyleKind,
) -> Box<Infobar> {
    let tables = world.infobar_tables();
    let mut bar = Box::new(Infobar {
        state: BarState::Hidden,
        swap_after: None,
        item,
        next_item: None,
        side,
        icon: None,
        tint: Tint::None,
        slide: 0.0,
        ..Infobar::default()
    });
    bar.set_style(&tables, style);
    bar.set_slide_length(0xD8);
    bar.max = 0;
    bar.extra = 0;
    bar.value = 0;
    bar.clear_deferred();
    start_icon(world, &mut bar, item);
    bar
}

/// `scinfobar_entrypoint_1`: frees a box and its icon's animator.
#[doc(alias = "scinfobar_entrypoint_1")]
#[allow(clippy::boxed_local)] // the box is the slot's: freeing consumes it
pub fn free_infobar<W: InfobarServices>(world: &mut W, bar: Box<Infobar>) {
    if let Some(icon) = bar.icon {
        world.animator_destroy(icon);
    }
}

/// `scinfobar_entrypoint_2`: advances the slide by the frame's time; the box is shown or hidden when it reaches
/// the end. The tint is reset.
#[doc(alias = "scinfobar_entrypoint_2")]
pub fn update_infobar<W: InfobarServices>(world: &mut W, bar: &mut Infobar) {
    let seconds = world.frame_seconds();
    match bar.state {
        BarState::Hidden | BarState::Shown => {}
        BarState::Opening => {
            bar.slide += seconds * bar.slide_speed;
            if bar.slide > 1.0 {
                enter_state(world, bar, BarState::Shown);
            }
        }
        BarState::Closing => {
            bar.slide -= seconds * bar.slide_speed;
            if bar.slide < 0.0 {
                enter_state(world, bar, BarState::Hidden);
            }
        }
    }
    bar.tint = Tint::None;
}

/// `scinfobar_entrypoint_6`: shows or hides the box.
#[doc(alias = "scinfobar_entrypoint_6")]
pub fn show_infobar<W: InfobarServices>(world: &mut W, bar: &mut Infobar, shown: bool) {
    if shown {
        if bar.state != BarState::Shown {
            enter_state(world, bar, BarState::Opening);
        }
    } else if bar.state != BarState::Hidden {
        enter_state(world, bar, BarState::Closing);
    }
}

/// `func_80800000`: starts the animator of an item's icon (none when the item's row has no animation scale).
///
/// # Panics
///
/// For an item beside the icon table.
#[doc(alias = "func_80800000_scinfobar")]
pub fn start_icon<W: InfobarServices>(world: &mut W, bar: &mut Infobar, item: InfobarItem) {
    let tables = world.infobar_tables();
    let row = tables.icon_row(item);
    if row.animation_scale != 0 {
        let scale = f32::from(row.animation_scale_signed()) / 256.0;
        let id = world.animator_create(i32::from(row.icon));
        bar.icon = (id != 0).then_some(id);
        if let Some(keys) = row.keys {
            world.animator_set_keys(id, keys);
        }
        world.animator_set_duration(id, scale);
    } else {
        bar.icon = None;
    }
}

/// `func_808000C4`: finishes the cross-fade: the next item becomes the item and the deferred value, maximum and
/// style apply.
#[doc(alias = "func_808000C4_scinfobar")]
pub fn finish_swap<W: InfobarServices>(world: &mut W, bar: &mut Infobar) {
    bar.item = bar.next_item.unwrap_or(InfobarItem(-1));
    bar.next_item = None;
    bar.swap_after = None;
    if let Some(icon) = bar.icon {
        world.animator_destroy(icon);
    }
    let item = bar.item;
    start_icon(world, bar, item);
    bar.set_value(i32::from(bar.deferred_value));
    bar.set_max(i32::from(bar.deferred_max));
    let tables = world.infobar_tables();
    bar.set_style(&tables, bar.deferred_style);
    bar.clear_deferred();
}

/// `func_80800144`: enters a slide state. A pending swap completes first when the box leaves the state it waits
/// for; opening sets the slide length to the style's width.
#[doc(alias = "func_80800144_scinfobar")]
pub fn enter_state<W: InfobarServices>(world: &mut W, bar: &mut Infobar, state: BarState) {
    if state == bar.state {
        return;
    }
    if bar.swap_after == Some(bar.state) {
        finish_swap(world, bar);
    }
    bar.state = state;
    match state {
        BarState::Opening => {
            let style = if bar.swap_after.is_some() {
                bar.deferred_style
            } else {
                bar.style
            };
            let width = style.width(world, bar);
            bar.set_slide_length(width);
        }
        BarState::Shown => bar.slide = 1.0,
        BarState::Closing => {}
        BarState::Hidden => bar.slide = 0.0,
    }
}

/// `scinfobar_entrypoint_24`: draws the box: the frame, the style's value, then the icon (cross-fading to the
/// next item when a swap is pending at this state).
#[doc(alias = "scinfobar_entrypoint_24")]
pub fn draw_infobar<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &mut Infobar,
    x: i32,
    y: i32,
) {
    draw_frame(world, gfx, bar, x, y);
    if bar.state != BarState::Hidden {
        bar.style.draw(world, gfx, bar, x, y);
    }
    if bar.swap_after == Some(bar.state) {
        let mut alpha = truncate_to_i32(bar.slide * 255.0);
        if bar.swap_after == Some(BarState::Opening) {
            alpha = 255 - alpha;
        }
        draw_icon(world, gfx, bar.item, alpha, bar.icon);
        let next = bar.next_item.unwrap_or(InfobarItem(-1));
        draw_icon(world, gfx, next, 255 - alpha, None);
        return;
    }
    draw_icon(world, gfx, bar.item, 255, bar.icon);
}

/// `func_80800608`: draws the icon of an item with an alpha (nothing for an item outside 1 to 99).
///
/// # Panics
///
/// For the item 99 (the table has 99 rows).
#[doc(alias = "func_80800608_scinfobar")]
pub fn draw_icon<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    item: InfobarItem,
    alpha: i32,
    animator: Option<AnimatorId>,
) {
    if item.0 <= 0 || item.0 >= 100 {
        return;
    }
    let tables = world.infobar_tables();
    let row = tables.icon_row(item);
    if row.draw_scale != 0 {
        world.dialog_set_scale(f32::from(row.draw_scale) * (1.0 / 256.0));
    }
    let frame = animator.map_or(0, |id| world.animator_frame(id));
    world.dialog_draw_sprite(
        gfx,
        i32::from(row.icon),
        frame,
        f32::from(row.offset[0]),
        f32::from(row.offset[1]),
        alpha,
        row.mirrored,
    );
}

/// `func_808006EC`: draws the box's frame at a position: as wide as the slid pixels, turned by the side.
#[doc(alias = "func_808006EC_scinfobar")]
pub fn draw_frame<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    world.dialog_reset_placement();
    world.dialog_set_origin(x, y);
    world.dialog_set_scale(bar.scale);
    world.dialog_draw_model(
        gfx,
        bar.slide * f32::from(bar.slide_length),
        i32::from(bar.side),
        0xFF,
    );
}

#[cfg(test)]
mod tests;
