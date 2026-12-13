//! `subsystems::ui::intro_text` (TUs `ch/intro/text.c`, overlay `chintrotext`, nine functions, and `gc/introtext.c`,
//! overlay `gcintrotext`, five functions): the title card of a map (kind 0x3B0). The card copies a string, splits it
//! into up to nine lines (a `#` marks the small font of a line), waits for the screen transition, fades in, holds
//! and fades out, and keeps the game flag 0x6AD set while it shows; a ROM table gives each map's string and a game
//! flag (0x6CB) turns the cards off. Wave 4d, unit `l4/screen_text`, plan `plans/4d/l4/screen_text.md` F1 to F11.
//!
//! The actor's two data blocks: block 0 is the string ([`IntroTextLines`] cuts it into lines in place: each line
//! ends with a 0), block 1 (0x40 bytes) is [`IntroTextLines`]. The ROM content is [`IntroTextTables`] (the map
//! table of 199 records and the excluded maps of `gc/introtext.c`, and the three timing rows of `ch/intro/text.c`),
//! handed out by the world ([`IntroTextData`]) and read by symbol at run time; no value is written here.
//!
//! **Equivalence decisions.**
//!
//! - \[D\] `func_8080051C` passes the state as a third argument to the fade, which ignores it: dropped.
//!   `chintrotext_entrypoint_1` is a K&R `int` without a `return` that nobody uses: it returns nothing.
//! - \[E\] The font of line `i` is the original's `styles[i + 1]` (the array starts one halfword before the lines'
//!   fonts): the block's first font is written by the first update, `#` sets the font of the line being cut, a
//!   newline sets that of the next. (The plan's idiom text says line 0's font is never written; the C writes it.)
//! - \[E\] The string's pointer arguments (the kerned draw's text) are byte offsets into block 0.
//! - \[E\] `chintrotext_entrypoint_3` stores the placement and the timing it is given in the block: the callers'
//!   literals are 0 to 2 (O5); [`IntroPlacement::from_raw`] and the timing rows' lookup panic beyond them.
//! - \[E\] The deferred spawn carries its four words in the order of `chintrotext_entrypoint_3`'s parameters
//!   (strings, index, placement, timing): `chintrotext_entrypoint_1` passes its last two swapped into the queue.
//! - The kind's other descriptor fields are stage F's; [`kind`] sets the actor id, the hooks and block 1's size.
//!
//! # Panics
//!
//! * "intro text placement beyond the three styles": a placement byte above 2 (the original leaves the first
//!   line's height undefined, a stack slot). Written only by the spawn from literals 0 to 2: unreachable.
//! * "intro text timing beyond the timing rows": a timing byte above 2 (the original reads beside its table).
//! * "intro text without its blocks" / "intro text line beyond the block": a missing data block or a line count
//!   above ten (written only by [`first_update`], at most nine).

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorHook, ActorId, ActorInfo};
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_cosine_eased;
use bt_core::math::vec3::{Vec3, clear};
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;

/// The kind's actor id.
pub const INTRO_TEXT_ACTOR: ActorId = ActorId(0x3B0);
/// The game flag set while a card shows (`FLAG2_6AD_CURRENTLY_SHOWING_INTROTEXT`).
pub const SHOWING_FLAG: GameFlag = GameFlag(0x6AD);
/// The game flag that turns the title cards off.
pub const DISABLED_FLAG: GameFlag = GameFlag(0x6CB);
/// The font asset of a line (the title font).
pub const TITLE_FONT: IntroFont = IntroFont(0xC26);
/// The font asset of a line marked with `#` (the small font).
pub const SMALL_FONT: IntroFont = IntroFont(0xC25);
/// The size of block 1 and its field offsets.
const LINES_SIZE: u32 = 0x40;
const COUNT_AT: usize = 0x00;
const Y_AT: usize = 0x02;
const START_AT: usize = 0x16;
const FONT_AT: usize = 0x2A;
const PLACEMENT_AT: usize = 0x3E;
const TIMING_AT: usize = 0x3F;
/// The lines a card can have and the arrays' length in block 1.
const MAX_LINES: i16 = 9;
const LINE_SLOTS: usize = 10;
/// The state numbers of the card.
const LAYOUT: i32 = 1;
const WAIT_FOR_TRANSITION: i32 = 2;
const FADE_IN: i32 = 3;
const HOLD: i32 = 4;
const FADE_OUT: i32 = 5;
/// Pixel rows: the screen's height for the low and centred cards and half of it for the upper one.
const SCREEN_HEIGHT: i32 = 228;
const HALF_HEIGHT: i32 = 114;
/// The low card sits two and a half lines lower.
const LOW_SHIFT: f32 = 2.5;
/// The opaque alpha.
const OPAQUE: f32 = 255.0;
/// The small font's scale.
const SMALL_SCALE: f32 = 0.75;
/// The kit's position vector is the origin.
const SPAWN_YAW: i32 = 0;

/// The font asset of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntroFont(pub i16);

/// O2. Where the card stands: the C's style, the literals 0, 1 and 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IntroPlacement {
    /// 0: the lines centred two and a half line heights below the middle.
    #[default]
    LowCentre,
    /// 1: the lines centred in the upper half.
    UpperHalf,
    /// 2: the lines centred on the screen.
    Centre,
}

impl IntroPlacement {
    /// The placement of the stored byte.
    ///
    /// # Panics
    ///
    /// If the byte is above 2 ("intro text placement beyond the three styles").
    pub fn from_raw(raw: u8) -> IntroPlacement {
        match raw {
            0 => IntroPlacement::LowCentre,
            1 => IntroPlacement::UpperHalf,
            2 => IntroPlacement::Centre,
            _ => panic!("intro text placement beyond the three styles"),
        }
    }

    /// The byte the block stores.
    pub fn raw(self) -> u8 {
        match self {
            IntroPlacement::LowCentre => 0,
            IntroPlacement::UpperHalf => 1,
            IntroPlacement::Centre => 2,
        }
    }
}

/// One line of a card: its height, where it starts in the string and its font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroLine {
    /// The line's y (+0x02 and up).
    pub y: i16,
    /// The offset of the line's first byte in the string (+0x16 and up).
    pub start: i16,
    /// The line's font (+0x2A and up).
    pub font: IntroFont,
}

/// Block 1 (0x40 bytes): the lines of the card and how it is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroTextLines {
    /// The number of lines (+0x00).
    pub count: i16,
    /// The lines (ten slots).
    pub lines: [IntroLine; LINE_SLOTS],
    /// The placement byte (+0x3E), see [`IntroPlacement::from_raw`].
    pub placement: u8,
    /// The index of the timing row (+0x3F).
    pub timing: u8,
}

impl IntroTextLines {
    /// Reads block 1.
    pub fn from_bytes(block: &[u8]) -> Self {
        let half = |at: usize| i16::from_be_bytes([block[at], block[at + 1]]);
        IntroTextLines {
            count: half(COUNT_AT),
            lines: std::array::from_fn(|i| IntroLine {
                y: half(Y_AT + 2 * i),
                start: half(START_AT + 2 * i),
                font: IntroFont(half(FONT_AT + 2 * i)),
            }),
            placement: block[PLACEMENT_AT],
            timing: block[TIMING_AT],
        }
    }

    /// Writes block 1 (the bytes beside the fields stay).
    pub fn write_to(&self, block: &mut [u8]) {
        let mut put =
            |at: usize, value: i16| block[at..at + 2].copy_from_slice(&value.to_be_bytes());
        put(COUNT_AT, self.count);
        for (i, line) in self.lines.iter().enumerate() {
            put(Y_AT + 2 * i, line.y);
            put(START_AT + 2 * i, line.start);
            put(FONT_AT + 2 * i, line.font.0);
        }
        block[PLACEMENT_AT] = self.placement;
        block[TIMING_AT] = self.timing;
    }
}

/// The ROM's per-map record: a packed word (map 10 bits, strings 16, index 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroTextRecord {
    /// The map the record is for.
    pub map: MapId,
    /// The strings table (`text_id`).
    pub strings: u16,
    /// The string's index in it (the C's `style`, N2).
    pub index: u8,
}

/// One row of the timing table (`IntroTextTiming`): the three phases' lengths and the line height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntroTiming {
    /// The fade-in's length in seconds.
    pub fade_in: f32,
    /// The hold's length.
    pub hold: f32,
    /// The fade-out's length.
    pub fade_out: f32,
    /// The height of a line in pixels.
    pub line_height: i32,
}

/// T4. The ROM content: the map table, the excluded maps and the timing rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntroTextTables {
    /// The 199 records of `D_80800250`.
    pub records: Vec<IntroTextRecord>,
    /// The two maps of `D_8080056C` and the 24 of `D_80800570`.
    pub excluded: Vec<MapId>,
    /// The three rows of `D_808007A0`.
    pub timings: Vec<IntroTiming>,
}

impl IntroTextTables {
    /// F11. The first record of a map (`func_808000C8`).
    #[doc(alias = "func_808000C8_gcintrotext")]
    pub fn record(&self, map: MapId) -> Option<IntroTextRecord> {
        self.records
            .iter()
            .copied()
            .find(|record| record.map == map)
    }

    /// F11. Whether a map is in the exclusion list (`func_808001AC` answers 0 for it).
    #[doc(alias = "func_808001AC_gcintrotext")]
    pub fn is_excluded(&self, map: MapId) -> bool {
        self.excluded.contains(&map)
    }

    /// The timing row of a stored index.
    ///
    /// # Panics
    ///
    /// If the index is beyond the rows ("intro text timing beyond the timing rows").
    pub fn timing(&self, index: u8) -> IntroTiming {
        *self
            .timings
            .get(usize::from(index))
            .expect("intro text timing beyond the timing rows")
    }
}

/// The ROM content of the intro text.
pub trait IntroTextData {
    /// The tables of the two overlays.
    fn intro_tables(&self) -> &IntroTextTables;
}

/// What a deferred spawn is told to make: the words of `chintrotext_entrypoint_3` in its parameters' order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroTextWords {
    /// The strings table.
    pub strings: u32,
    /// The string's index.
    pub index: u32,
    /// The placement byte.
    pub placement: u32,
    /// The timing row.
    pub timing: u32,
}

/// A strings table acquired from the database (`_gldbstring_entrypoint_0`'s handle).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntroStrings(pub i32);

/// The callees of the intro text outside its TUs, one method each (the flags, the strings, the kit's deferred
/// call, the spawn, the fade, the transition, the kerned text).
pub trait IntroTextServices {
    /// The frame's time step.
    fn frame_time(&self) -> &FrameTime;
    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> MapId;
    /// `func_800DA544`: sets a game flag.
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a game flag.
    fn clear_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4`: sets a game flag to a value and returns the old value.
    fn replace_flag(&mut self, flag: GameFlag, value: i32) -> bool;
    /// `func_800A9C98`: whether a special sequence runs.
    fn special_sequence_active(&mut self) -> bool;
    /// `_chbaddiesetup_entrypoint_4`: queues the deferred call of [`spawn_intro_text`] with four words.
    fn defer_intro_text(&mut self, words: IntroTextWords);
    /// `func_80108474`: spawns an actor of a kind at a point with a yaw.
    fn spawn_at(&mut self, kind: ActorId, position: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `_gldbstring_entrypoint_0` (its first argument is 0): acquires a strings table.
    fn acquire_strings(&mut self, strings: i32) -> IntroStrings;
    /// `_gldbstring_entrypoint_1`: a string of the table (its bytes, without the terminator).
    fn string_at(&mut self, table: IntroStrings, index: i32) -> Vec<u8>;
    /// `_gldbstring_entrypoint_2`: releases a strings table.
    fn release_strings(&mut self, strings: i32);
    /// `func_80100074`: gives the actor's block 0 a size (the string and its terminator).
    fn resize_text_block(&mut self, actor: ActorIndex, size: u32);
    /// `func_800FFAB0`: removes an actor.
    fn remove_actor(&mut self, actor: ActorIndex);
    /// `func_80101FDC`: starts the actor's state.
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `func_800C954C`: whether the screen transition still runs.
    fn transition_running(&mut self) -> bool;
    /// `_subaddiefade_entrypoint_1`: sets the actor's fade alpha.
    fn set_fade(&mut self, actor: ActorIndex, alpha: i32);
    /// `_subaddiefade_entrypoint_0`: the actor's fade alpha.
    fn fade_alpha(&mut self, actor: ActorIndex) -> i32;
    /// `func_800A819C`: whether the game view is shown.
    fn game_view_shown(&mut self) -> bool;
    /// `_fxkern_entrypoint_2`: starts the kerned text.
    fn kern_begin(&mut self);
    /// `func_800B8C8C`: sets the text's alpha.
    fn set_text_alpha(&mut self, alpha: i32);
    /// `func_800B8CE0`: sets the text's gradient asset (the font).
    fn set_text_font(&mut self, font: i32);
    /// `_fxkern_entrypoint_3`: sets the kerned text's scale.
    fn kern_scale(&mut self, scale: f32);
    /// `_fxkern_entrypoint_1`: draws a line of block 0 (from the byte offset) at a height.
    fn kern_line(&mut self, gfx: &mut DisplayList, y: i32, text_offset: usize);
}

/// What the intro text needs of a world.
pub trait IntroTextBounds: ActorWorld + IntroTextServices + IntroTextData {}

impl<W: ActorWorld + IntroTextServices + IntroTextData> IntroTextBounds for W {}

/// F1. The kind's descriptor: the actor id, the hooks and the size of block 1 (the rest is stage F's).
#[doc(alias = "chintrotext_entrypoint_0")]
#[doc(alias = "_chintrotext_entrypoint_0")]
pub fn kind<W: IntroTextBounds>() -> ActorInfo<W> {
    let update: ActorHook<W> = update::<W>;
    let on_remove: ActorHook<W> = on_remove::<W>;
    let first_update: ActorHook<W> = first_update::<W>;
    let draw: DrawHook<W> = draw::<W>;
    ActorInfo {
        actor_id: INTRO_TEXT_ACTOR,
        update: Some(update),
        draw: Some(draw),
        on_remove: Some(on_remove),
        first_update: Some(first_update),
        local_data_sizes: [0, LINES_SIZE as u16],
        ..ActorInfo::default()
    }
}

/// The actor's block 1.
fn lines_of(actor: &Actor) -> IntroTextLines {
    IntroTextLines::from_bytes(actor.local_data(1).expect("intro text without its blocks"))
}

/// Stores block 1.
fn store_lines(actor: &mut Actor, lines: &IntroTextLines) {
    lines.write_to(
        actor
            .local_data_mut(1)
            .expect("intro text without its blocks"),
    );
}

/// The string `text` is cut into lines in place (F2's loop): the start of each line and the fonts go into `lines`.
/// A `#` is removed from the string and marks the line being cut with the small font; a newline ends the line
/// with a 0 and starts the next, which gets the title font; at nine lines the cutting stops.
fn cut_lines(text: &mut [u8], lines: &mut IntroTextLines) {
    lines.lines[0].start = 0;
    lines.count = 1;
    lines.lines[0].font = TITLE_FONT;
    let mut i = 0;
    while text[i] != 0 {
        if text[i] == b'#' {
            let mut j = i + 1;
            while text[j] != 0 {
                text[j - 1] = text[j];
                j += 1;
            }
            text[j - 1] = 0;
            lines.lines[lines.count as usize - 1].font = SMALL_FONT;
        }
        if text[i] == b'\n' {
            let next = lines.count as usize;
            lines.lines[next].start = (i + 1) as i16;
            lines.lines[next].font = TITLE_FONT;
            lines.count += 1;
            text[i] = 0;
            if lines.count == MAX_LINES {
                break;
            }
        }
        i += 1;
    }
}

/// F2. The first update: cuts the string into lines, then keeps the card's flag set.
#[doc(alias = "func_8080000C_chintrotext")]
pub fn first_update<W: IntroTextBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let mut text = this
        .local_data(0)
        .expect("intro text without its blocks")
        .to_vec();
    let mut lines = lines_of(this);
    cut_lines(&mut text, &mut lines);
    this.local_data_mut(0)
        .expect("intro text without its blocks")
        .copy_from_slice(&text);
    store_lines(this, &lines);
    world.set_flag(SHOWING_FLAG);
}

/// F3. Removal: the card's flag is cleared.
#[doc(alias = "func_80800130_chintrotext")]
pub fn on_remove<W: IntroTextBounds>(world: &mut W, _actor: ActorIndex) {
    world.clear_flag(SHOWING_FLAG);
}

/// The first line's y of a placement: the lines (count times the line height) centred in the screen or its upper
/// half; the low placement moves the result down by two and a half line heights (computed in floats).
fn first_line_y(placement: IntroPlacement, count: i16, line_height: i32) -> i32 {
    let block = i32::from(count).wrapping_mul(line_height);
    match placement {
        IntroPlacement::LowCentre => {
            let centred = SCREEN_HEIGHT.wrapping_sub(block) >> 1;
            truncate_to_i32(centred as f32 + LOW_SHIFT * line_height as f32)
        }
        IntroPlacement::UpperHalf => HALF_HEIGHT.wrapping_sub(block) >> 1,
        IntroPlacement::Centre => SCREEN_HEIGHT.wrapping_sub(block) >> 1,
    }
}

/// State 1: lays the lines out by the placement, then waits for the transition.
fn lay_out<W: IntroTextBounds>(world: &mut W, actor: ActorIndex, line_height: i32) {
    let this = world.actors_mut().get_mut(actor);
    let mut lines = lines_of(this);
    let start = first_line_y(
        IntroPlacement::from_raw(lines.placement),
        lines.count,
        line_height,
    );
    for i in 0..usize::try_from(lines.count).unwrap_or(0) {
        let y = start.wrapping_add((i as i32).wrapping_mul(line_height));
        lines
            .lines
            .get_mut(i)
            .expect("intro text line beyond the block")
            .y = y as i16;
    }
    store_lines(this, &lines);
    enter_state(world, actor, WAIT_FOR_TRANSITION);
}

/// The fade alpha of a phase: the timer counts down, so the eased value runs from `from` (at the phase's full length) to `to` (at 0).
fn fade_value(timer: f32, length: f32, from: f32, to: f32) -> i32 {
    truncate_to_i32(remap_cosine_eased(timer, 0.0, length, from, to))
}

/// F4. The update: the timer counts down every frame, and the state machine runs: 1 lays the lines out, 2 waits
/// for the transition, 3 fades in, 4 holds, 5 fades out and removes the card.
///
/// # Panics
///
/// See the module doc (placement and timing beyond their rows).
#[doc(alias = "func_80800154_chintrotext")]
pub fn update<W: IntroTextBounds>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    let this = world.actors_mut().get_mut(actor);
    let done = time.step_timer(&mut this.timer);
    let timing = world
        .intro_tables()
        .timing(lines_of(world.actors().get(actor)).timing);
    match world.actors().get(actor).territory.kind_state() as i32 {
        LAYOUT => lay_out(world, actor, timing.line_height),
        WAIT_FOR_TRANSITION => {
            world.set_flag(SHOWING_FLAG);
            if !world.transition_running() {
                enter_state(world, actor, FADE_IN);
            }
        }
        FADE_IN => {
            world.set_flag(SHOWING_FLAG);
            let timer = world.actors().get(actor).timer;
            world.set_fade(actor, fade_value(timer, timing.fade_in, OPAQUE, 0.0));
            if done {
                enter_state(world, actor, HOLD);
            }
        }
        HOLD => {
            world.set_flag(SHOWING_FLAG);
            if done {
                enter_state(world, actor, FADE_OUT);
            }
        }
        FADE_OUT => {
            let timer = world.actors().get(actor).timer;
            world.set_fade(actor, fade_value(timer, timing.fade_out, 0.0, OPAQUE));
            if done {
                world.remove_actor(actor);
            }
        }
        _ => {}
    }
}

/// F5. The draw: from the fade-in on and in the game view, every line is drawn in its font (the small font at
/// three quarters of the scale) at its height, skipping an alternate-text marker at its start.
#[doc(alias = "func_808003EC_chintrotext")]
pub fn draw<W: IntroTextBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let lines = lines_of(world.actors().get(actor));
    if (world.actors().get(actor).territory.kind_state() as i32) < FADE_IN
        || !world.game_view_shown()
    {
        return;
    }
    world.kern_begin();
    let alpha = world.fade_alpha(actor);
    world.set_text_alpha(alpha);
    for i in 0..usize::try_from(lines.count).unwrap_or(0) {
        let line = lines
            .lines
            .get(i)
            .expect("intro text line beyond the block");
        world.set_text_font(i32::from(line.font.0));
        world.kern_scale(if line.font == SMALL_FONT {
            SMALL_SCALE
        } else {
            1.0
        });
        let start = usize::try_from(line.start).expect("intro text line start below its string");
        let text = world
            .actors()
            .get(actor)
            .local_data(0)
            .expect("intro text without its blocks");
        let offset = start + bt_assets::text::skip_alternate_marker(&text[start..]);
        world.kern_line(gfx, i32::from(line.y), offset);
    }
}

/// F6. Enters a state: starts it, then its entry: state 2 clears the fade and sets the flag, 3 to 5 load the timer
/// with the row's fade-in, hold or fade-out (state 5 also clears the flag).
#[doc(alias = "func_8080051C_chintrotext")]
pub fn enter_state<W: IntroTextBounds>(world: &mut W, actor: ActorIndex, state: i32) {
    let timing = lines_of(world.actors().get(actor)).timing;
    world.start_state(actor, state);
    match state {
        WAIT_FOR_TRANSITION => {
            world.set_fade(actor, 0);
            world.set_flag(SHOWING_FLAG);
        }
        FADE_IN => {
            world.actors_mut().get_mut(actor).timer = world.intro_tables().timing(timing).fade_in
        }
        HOLD => world.actors_mut().get_mut(actor).timer = world.intro_tables().timing(timing).hold,
        FADE_OUT => {
            world.clear_flag(SHOWING_FLAG);
            world.actors_mut().get_mut(actor).timer = world.intro_tables().timing(timing).fade_out;
        }
        _ => {}
    }
}

/// F7. Spawns a card unless a special sequence runs: the kit queues the deferred call of [`spawn_intro_text`] with
/// the four words in its parameters' order (placement before timing).
#[doc(alias = "chintrotext_entrypoint_1")]
#[doc(alias = "_chintrotext_entrypoint_1")]
pub fn show_intro_text<W: IntroTextBounds>(
    world: &mut W,
    strings: u16,
    index: i16,
    timing: u8,
    placement: IntroPlacement,
) {
    if !world.special_sequence_active() {
        world.defer_intro_text(IntroTextWords {
            strings: u32::from(strings),
            index: index as u32,
            placement: u32::from(placement.raw()),
            timing: u32::from(timing),
        });
    }
}

/// F8. Spawns the card of the current map; whether it did. A map with no record gives none, an excluded map one
/// only with `even_excluded`.
#[doc(alias = "chintrotext_entrypoint_2")]
#[doc(alias = "_chintrotext_entrypoint_2")]
pub fn show_map_intro_text<W: IntroTextBounds>(world: &mut W, even_excluded: bool) -> bool {
    match intro_text_for_map(world, None) {
        Some((record, allowed)) if even_excluded || allowed => {
            show_intro_text(
                world,
                record.strings,
                i16::from(record.index),
                0,
                IntroPlacement::LowCentre,
            );
            true
        }
        _ => false,
    }
}

/// F9. The deferred spawn: makes the card at the origin, copies its string into block 0 and stores the placement and
/// the timing in block 1.
///
/// # Panics
///
/// If the placement is above 2 or the timing above the rows (see the module doc).
#[doc(alias = "chintrotext_entrypoint_3")]
#[doc(alias = "_chintrotext_entrypoint_3")]
pub fn spawn_intro_text<W: IntroTextBounds>(world: &mut W, words: IntroTextWords) {
    let mut position = Vec3::default();
    clear(&mut position);
    let Some(actor) = world.spawn_at(INTRO_TEXT_ACTOR, &position, SPAWN_YAW) else {
        return;
    };
    let table = world.acquire_strings(words.strings as i32);
    let text = world.string_at(table, words.index as i32);
    world.resize_text_block(actor, text.len() as u32 + 1);
    let block = world
        .actors_mut()
        .get_mut(actor)
        .local_data_mut(0)
        .expect("a block with room for the string");
    block[..text.len()].copy_from_slice(&text);
    block[text.len()] = 0;
    world.release_strings(words.strings as i32);
    let mut lines = lines_of(world.actors().get(actor));
    lines.placement = IntroPlacement::from_raw(words.placement as u8).raw();
    lines.timing = u8::try_from(words.timing).expect("intro text timing beyond the timing rows");
    store_lines(world.actors_mut().get_mut(actor), &lines);
}

/// F10. Turns the cards off: sets the game flag 0x6CB.
#[doc(alias = "gcintrotext_entrypoint_0")]
#[doc(alias = "_gcintrotext_entrypoint_0")]
pub fn disable_intro_texts<W: IntroTextBounds>(world: &mut W) {
    world.set_flag(DISABLED_FLAG);
}

/// F10. Whether the cards are turned off: the flag's old value (the original stores 0 into it as it reads).
#[doc(alias = "gcintrotext_entrypoint_1")]
#[doc(alias = "_gcintrotext_entrypoint_1")]
pub fn intro_texts_disabled<W: IntroTextBounds>(world: &mut W) -> bool {
    world.replace_flag(DISABLED_FLAG, 0)
}

/// F11. The record of a map (`None`: the current map), and whether the map is not excluded; `None` when the table
/// has no record for it.
#[doc(alias = "gcintrotext_entrypoint_2")]
#[doc(alias = "_gcintrotext_entrypoint_2")]
pub fn intro_text_for_map<W: IntroTextBounds>(
    world: &mut W,
    map: Option<MapId>,
) -> Option<(IntroTextRecord, bool)> {
    let map = match map {
        Some(map) => map,
        None => world.current_map(),
    };
    let record = world.intro_tables().record(map)?;
    Some((record, !world.intro_tables().is_excluded(map)))
}

#[cfg(test)]
mod tests;
