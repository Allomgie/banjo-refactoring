//! `subsystems::ui::pause_menu::header` (TU `gc/newpause.c`): the totals pages' sliding header, the B
//! button's and the stick's arrows, and the page turn's start.
//!
//! The header and the three arrows slide in and out by the same table of steps ([`Slide::step`], the C's
//! `func_80801248`); the arrows are frame animators of the sprite layer ([`super::PauseMenuServices`]).

use super::{
    HEADER_STRINGS, PauseMenu, PauseMenuWorld, PauseTables, SLIDE_STEPS, SOUND_VOLUME, Slide,
    sounds,
};
use bt_render::gfx::display_list::DisplayList;

/// The assets of the arrows' sprites.
const B_ARROW_ASSET: i32 = 0xB59;
const STICK_ARROW_ASSET: i32 = 0xB57;
/// The gradient of the header's text.
const HEADER_GRADIENT: i32 = 0xC28;
/// The seconds the arrows' animators run.
const B_ARROW_SECONDS: f32 = 0.6;
const STICK_ARROW_SECONDS: f32 = 0.8;
/// The header text's offset below the header's position.
const HEADER_TEXT_OFFSET: i32 = 0x20;
/// The positions of the arrows' sprites.
const B_ARROW_X: i32 = 0x260;
const LEFT_ARROW_X: i32 = 0x78;
const RIGHT_ARROW_X: i32 = 0x448;
const ARROW_BASE_Y: i32 = 0x340;
/// The message of a panic where the original reads a string from a table it never loaded.
pub const NO_HEADER_STRINGS: &str = "pause menu: the totals header without its string table";

impl Slide {
    /// F15, `func_80801248`: one step of the slide: in (motion 1) along the table until the last step, out
    /// along it backwards; `false` when it is out already. Any motion but 1 slides out.
    #[doc(alias = "func_80801248")]
    pub fn step(&mut self, tables: &PauseTables, motion: i32) -> bool {
        let mut moved = true;
        if motion == 1 {
            if usize::from(self.step) < SLIDE_STEPS {
                self.position = self
                    .position
                    .wrapping_add(i16::from(tables.slide_steps[usize::from(self.step)]));
                self.step += 1;
            }
        } else if self.step > 0 {
            self.step -= 1;
            self.position = self
                .position
                .wrapping_sub(i16::from(tables.slide_steps[usize::from(self.step)]));
        } else {
            moved = false;
        }
        moved
    }
}

impl PauseMenu {
    /// F15, `func_80801330`: slides the header; it is drawn while it moves.
    #[doc(alias = "func_80801330")]
    pub fn slide_header(&mut self, tables: &PauseTables, motion: i32) -> bool {
        self.header_drawn = self.header.step(tables, motion);
        self.header_drawn
    }

    /// F15, `func_80801580`: slides the B button's arrow (in while the page opens or closes) and the stick's.
    #[doc(alias = "func_80801580")]
    pub fn slide_arrows(&mut self, tables: &PauseTables) {
        let motion = i32::from(self.header_motion != 0 || self.page_turn != 0);
        self.b.step(tables, motion);
        self.left.step(tables, i32::from(self.can_left));
        self.right.step(tables, i32::from(self.can_right));
    }
}

/// F16, `func_80801660`: opens the header's strings and puts the header out of the screen.
#[doc(alias = "func_80801660")]
pub fn open_totals_header<W: PauseMenuWorld>(world: &mut W) {
    let strings = world.acquire_strings(HEADER_STRINGS);
    let menu = world.pause_menu();
    menu.strings = strings.map(super::super::option_menu::MenuStrings);
    menu.header = Slide {
        position: -i16::from(menu.slide_distance),
        step: 0,
    };
}

/// F16, `func_8080136C`: makes the arrows' animators and puts the arrows out of the screen.
#[doc(alias = "func_8080136C")]
pub fn create_arrows<W: PauseMenuWorld>(world: &mut W) {
    let tables = world.pause_tables();
    let b = world.create_animator(B_ARROW_ASSET);
    world.set_animator_duration(b, B_ARROW_SECONDS);
    world.set_animator_keys(b, &tables.sprite_keys[0], 3);
    let stick = world.create_animator(STICK_ARROW_ASSET);
    world.set_animator_duration(stick, STICK_ARROW_SECONDS);
    world.set_animator_keys(stick, &tables.sprite_keys[1], 3);
    let menu = world.pause_menu();
    menu.b_arrow = Some(b).filter(|&id| id != 0);
    menu.stick_arrows = Some(stick).filter(|&id| id != 0);
    let out = Slide {
        position: -i16::from(menu.slide_distance),
        step: 0,
    };
    menu.right = out;
    menu.left = out;
    menu.b = out;
}

/// F16, `func_80801410`: draws the arrows.
#[doc(alias = "func_80801410")]
pub fn draw_arrows<W: PauseMenuWorld>(world: &mut W, gfx: &mut DisplayList) {
    let menu = world.pause_menu();
    let (b_arrow, stick_arrows) = (menu.b_arrow, menu.stick_arrows);
    let (b, left, right) = (menu.b.position, menu.left.position, menu.right.position);
    if let Some(arrow) = b_arrow {
        let y = -i32::from(b) * 4 + ARROW_BASE_Y;
        let image = world.sprite_image(B_ARROW_ASSET);
        let frame = world.animator_frame(arrow);
        world.draw_sprite(gfx, &image, frame, B_ARROW_X, y);
    }
    if let Some(arrow) = stick_arrows {
        let image = world.sprite_image(STICK_ARROW_ASSET);
        let frame = world.animator_frame(arrow);
        let y = -i32::from(left) * 4 + ARROW_BASE_Y;
        world.set_sprite_size(i32::from(image.width) * -4, i32::from(image.height) * 4);
        world.draw_sprite(gfx, &image, frame, LEFT_ARROW_X, y);
        let y = -i32::from(right) * 4 + ARROW_BASE_Y;
        world.draw_sprite(gfx, &image, frame, RIGHT_ARROW_X, y);
    }
}

/// F16, `func_8080152C`: frees the arrows' animators.
#[doc(alias = "func_8080152C")]
pub fn free_arrows<W: PauseMenuWorld>(world: &mut W) {
    if let Some(arrow) = world.pause_menu().b_arrow {
        world.destroy_animator(arrow);
        world.pause_menu().b_arrow = None;
    }
    if let Some(arrow) = world.pause_menu().stick_arrows {
        world.destroy_animator(arrow);
        world.pause_menu().stick_arrows = None;
    }
}

/// F16, `func_808012CC`: draws the header's text while the header moves.
#[doc(alias = "func_808012CC")]
pub fn draw_header<W: PauseMenuWorld>(world: &mut W, gfx: &mut DisplayList) {
    let menu = world.pause_menu();
    if !menu.header_drawn {
        return;
    }
    let (position, page) = (menu.header.position, menu.totals_page);
    let strings = menu.strings.clone().expect(NO_HEADER_STRINGS);
    world.begin_kerned_text();
    world.set_gradient_asset(HEADER_GRADIENT);
    let text = world.find_menu_string(&strings.0, i16::from(page.0));
    world.draw_kerned_text(gfx, i32::from(position) + HEADER_TEXT_OFFSET, text);
}

/// F17, `func_808015F8`: the page starts to close (the arrows and header slide out); `with_start` leaves the
/// menu afterwards instead of going back to the main page.
#[doc(alias = "func_808015F8")]
pub fn leave_totals<W: PauseMenuWorld>(world: &mut W, with_start: bool) {
    let menu = world.pause_menu();
    menu.leave_with_start = with_start;
    menu.header_motion = -1;
    menu.sound_delay = 0;
    world.play_sound_set(sounds::CLOSE, SOUND_VOLUME);
}

/// F17, `func_8080162C`: the page starts to turn the way `direction` says.
#[doc(alias = "func_8080162C")]
pub fn turn_page<W: PauseMenuWorld>(world: &mut W, direction: i8) {
    let menu = world.pause_menu();
    menu.page_turn = direction;
    menu.header_motion = -1;
    menu.sound_delay = 0;
    world.play_sound_set(sounds::CLOSE, SOUND_VOLUME);
}
