//! `subsystems::cutscene::credits` (TU `ch/credits.c`, overlay `chcredits`): the end credits and the parade of
//! characters. The credits are an actor kind that walks a list of **shots**: each shot is a map, a camera node and
//! text (two title lines from a name bank, up to three role lines). The progress (the shot, the list and how the
//! run was started) is a global that survives the warps. The start sets the progress, sets flag 0x650 and starts the
//! director's cutscene 0x8C into the first shot's map. In each map the actor fades the screen fill, fades the text
//! in, shows it, fades it out and moves to the next shot: in the same map by releasing the pod camera, else by a
//! cutscene start that keeps the music. The first shot shows a rotating logo. After the last shot the next list
//! starts or the cutscene ends; in the two end maps the actor waits, then returns to the front end (replay) or
//! warps to the game's map, or starts the next run. The player can skip a shot's fade with a button.
//!
//! # What is ported
//!
//! The 21 functions of `ch/credits.c` that are code and the kind's descriptor (`l2/credits.md` C115 to C136): the
//! shot tables' readers ([`shot_map`], [`shot_camera_node`], [`last_shot_done`]), the progress ([`set_credits_mode`],
//! [`end_credits_cutscene`], [`next_credits_mode`], [`start_credits`], [`parade_camera_node`]), the shot's start and
//! end ([`begin_shot`], [`next_shot`], [`exit_credits`], [`start_shot_camera`]), the text ([`load_shot_text`]), the
//! phase ([`set_credits_phase`]), the update ([`credits_update`], with [`chain_credits`] for its phase 7), the
//! removal and first update, and the draw ([`draw_logo`], [`draw_centred_text`], [`draw_shot_text`],
//! [`credits_draw`]). The lunch of the ending is [`chompas_lunch`].
//!
//! # State
//!
//! - `D_80127610` (3 bytes: the shot, the mode, the start) is [`CreditsProgress`], the root's field
//!   [`Cutscenes::credits`](crate::subsystems::cutscene::Cutscenes::credits).
//! - `D_80801554` (the logo's rotation, ROM-initialised to zero, its third component written by the draw) is
//!   [`LogoRotation`], the root's field [`Cutscenes::credits_logo`](crate::subsystems::cutscene::Cutscenes).
//! - The actor's block 0 (0x280 bytes) is [`CreditsText`] (five lines of 0x80 bytes), reached through
//!   [`CreditsBlocks`]; the local's word at +0x34 is the hold timer ([`CreditsLocal`]); the kind state is the phase
//!   ([`CreditsPhase`]); the kind value (bits 8 to 0 of the ids word) is the fade's alpha; the timer (+0x58) is the
//!   phase's timer.
//! - The shot records, the camera rows, the logo's position and the fill colour are ROM content of the overlay,
//!   read through [`CreditsData`] by symbol.
//!
//! # Equivalence decisions
//!
//! - **The phase call.** `func_80102424` stores the kind state and starts the animation; the original reads the
//!   kind state back after it. [`CreditsServices::start_phase`] is that call, and the port reads the actor's kind
//!   state after it ([`set_credits_phase`]), so the world's implementation decides what is read.
//! - **The strings.** `func_800E715C` (copy) and `func_800E7188` (length) are done in Rust on the block's lines. A
//!   string of 0x80 bytes or more would run into the next line in the original; the port panics
//!   ([`LINE_OVERFLOW`], glitch candidate). The parade's name line is copied without a test for a missing string
//!   (the original copies from address 0): the port panics ([`MISSING_NAME`], glitch candidate).
//! - **The text's colour and shape** are the sprite text's setters, one service method per original function.
//! - **The conversions** are the original's: the fade's alpha is `(u32)` of a remap, stored into nine bits.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::cutscene::CutsceneState;
use crate::subsystems::effects::ambient_kit::{
    kind_value, local_float, set_kind_value, set_local_float,
};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

pub mod chompas_lunch;
#[cfg(test)]
mod tests;

/// The flag the credits set while they run.
pub const CREDITS_FLAG: GameFlag = GameFlag(0x650);
/// The id of the credits' cutscene.
pub const CREDITS_CUTSCENE: i32 = 0x8C;
/// The map of the first end screen (the replay's return, then the next run of the credits).
pub const END_MAP_CREDITS: MapId = MapId(0x19C);
/// The map of the second end screen (the next run of the parade).
pub const END_MAP_PARADE: MapId = MapId(0x19D);
/// The map the game goes on in after the credits.
pub const GAME_MAP: MapId = MapId(0x194);
/// The map in which the text of a shot stays longer.
pub const LONG_SHOT_MAP: MapId = MapId(0x116);
/// The panic message of a string that does not fit its line.
pub const LINE_OVERFLOW: &str = "credits text line overflow: the string does not fit 0x80 bytes";
/// The panic message of a parade name that the text bank does not have.
pub const MISSING_NAME: &str = "credits parade name missing from its text bank";

/// The bytes of a text line.
pub const LINE_SIZE: usize = 0x80;
/// The first shot index beyond the credits' list (`>= 0x16` is done).
const CREDITS_SHOTS: u8 = 0x16;
/// The first shot index beyond the parade's list.
const PARADE_SHOTS: u8 = 0x51;
/// The text bank of the parade's titles (added to the shot's title).
const PARADE_TITLE_BANK: i32 = 0x1B86;
/// The text bank of the parade's names (added to the shot's name bank).
const PARADE_NAME_BANK: i32 = 0x1B88;
/// The text bank of the credits' titles.
const CREDITS_TITLE_BANK: i32 = 0x1B68;
/// The text bank of the credits' roles (added to the shot).
const CREDITS_ROLE_BANK: i32 = 0x1B6F;
/// The fade's seconds into and out of a shot's text.
const FADE_SECONDS: f32 = 0.75;
/// The seconds a shot's text stays (the long shot's map, and the others).
const LONG_SHOW_SECONDS: f32 = 10.0;
const SHOW_SECONDS: f32 = 7.0;
/// The hold at the start of the logo and the end screens' phase.
const HOLD_SECONDS: f32 = 1.0;
/// The lifecycle bit (19) that the credits use as "the screen fill is off".
const FILL_OFF: u32 = 1 << 19;
/// The bits 15 and 14 of the presentation word (the byte at +0x7A, bits 7 and 6) that the first update clears.
const FIRST_UPDATE_CLEARED: u32 = 0xC000;

/// T33. Which list the credits run (`D_80127610` +1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreditsMode(pub u8);

impl CreditsMode {
    /// No list yet.
    pub const NONE: CreditsMode = CreditsMode(0);
    /// The credits' list.
    pub const CREDITS: CreditsMode = CreditsMode(1);
    /// The parade of characters.
    pub const PARADE: CreditsMode = CreditsMode(2);
}

/// T34. How the credits were started (`D_80127610` +2; [`start_credits`]'s argument as a byte).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreditsStart(pub u8);

impl CreditsStart {
    /// The credits only.
    pub const CREDITS_ONLY: CreditsStart = CreditsStart(0);
    /// The parade only.
    pub const PARADE_ONLY: CreditsStart = CreditsStart(1);
    /// The credits, then the parade.
    pub const BOTH: CreditsStart = CreditsStart(2);
}

/// T35. The credits' progress (`D_80127610`, three bytes; survives the warps): the root's field
/// [`Cutscenes::credits`](crate::subsystems::cutscene::Cutscenes::credits).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreditsProgress {
    /// The index of the shot (+0).
    pub shot: u8,
    /// The list (+1).
    pub mode: CreditsMode,
    /// How the run was started (+2).
    pub start: CreditsStart,
}

/// T37. The phase of the credits actor: the actor's kind state, 2 to 8 (any value of the six bits can be read).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreditsPhase(pub u8);

impl CreditsPhase {
    /// The logo turns in (the hold counts down).
    pub const LOGO: CreditsPhase = CreditsPhase(2);
    /// The text fades in.
    pub const FADE_IN: CreditsPhase = CreditsPhase(3);
    /// The text shows.
    pub const SHOW: CreditsPhase = CreditsPhase(4);
    /// The text fades out.
    pub const FADE_OUT: CreditsPhase = CreditsPhase(5);
    /// The end screen waits (the hold counts down).
    pub const END_WAIT: CreditsPhase = CreditsPhase(6);
    /// The end screen chains the next run.
    pub const CHAIN: CreditsPhase = CreditsPhase(7);
    /// The end screen leaves.
    pub const EXIT: CreditsPhase = CreditsPhase(8);
}

/// T38. The credits actor's local: the hold timer at +0x34 (word 7 of the actor's local block).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CreditsLocal {
    /// +0x34: the logo's and the end's timer.
    pub hold_timer: f32,
}

impl CreditsLocal {
    /// The word of the hold timer in the actor's local block.
    const HOLD_WORD: usize = 7;

    /// Reads the local of an actor.
    pub fn of(actor: &Actor) -> CreditsLocal {
        CreditsLocal {
            hold_timer: local_float(actor, Self::HOLD_WORD),
        }
    }

    /// Stores the local into an actor.
    pub fn store(self, actor: &mut Actor) {
        set_local_float(actor, Self::HOLD_WORD, self.hold_timer);
    }
}

/// T39. Block 0: five text lines of [`LINE_SIZE`] bytes (the two title lines, then three role lines; the parade
/// uses line 2 for the name and leaves lines 3 and 4 as they were).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreditsText(pub [[u8; LINE_SIZE]; 5]);

impl Default for CreditsText {
    fn default() -> Self {
        CreditsText([[0; LINE_SIZE]; 5])
    }
}

impl CreditsText {
    /// The length of a line up to its terminator (`func_800E7188`).
    pub fn length(&self, line: usize) -> usize {
        self.0[line]
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(LINE_SIZE)
    }

    /// Copies a string into a line, with its terminator (`func_800E715C`).
    ///
    /// # Panics
    ///
    /// With [`LINE_OVERFLOW`] if the string and its terminator do not fit the line.
    pub fn copy_into(&mut self, line: usize, text: &[u8]) {
        assert!(text.len() < LINE_SIZE, "{LINE_OVERFLOW}");
        self.0[line][..text.len()].copy_from_slice(text);
        self.0[line][text.len()] = 0;
    }

    /// The line up to its terminator.
    pub fn line(&self, line: usize) -> &[u8] {
        &self.0[line][..self.length(line)]
    }
}

/// T40. The logo's rotation (`D_80801554`, ROM-initialised, its third component written by the draw): the root's
/// field [`Cutscenes::credits_logo`](crate::subsystems::cutscene::Cutscenes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LogoRotation(pub Vec3);

/// The fields of a parade record that name its text (`D_808012BC`, 8 bytes a record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParadeText {
    /// +0: the title's bank; negative for none.
    pub title: i8,
    /// +1: the name's bank.
    pub name_bank: i8,
    /// +2: the entry of the name in its bank.
    pub name_entry: i8,
}

/// What the credits ask of the actors' data blocks (`func_80100094(actor, 0)`).
pub trait CreditsBlocks {
    /// The actor's block 0.
    fn credits_text(&mut self, actor: ActorIndex) -> &mut CreditsText;
}

/// The ROM content of the credits overlay, read by symbol at run time (D-18).
pub trait CreditsData {
    /// The map of a shot: halfword `[shot][0]` of `D_80801208` (credits) or `D_808012C0` (parade); shot -1 is
    /// the halfword before the first record.
    fn shot_map_entry(&mut self, parade: bool, shot: i32) -> i16;
    /// The camera node of a shot: halfword `[shot][0]` of `D_80801202` (credits) or `D_808012BA` (parade).
    fn shot_camera_node_entry(&mut self, parade: bool, shot: i32) -> i16;
    /// The title bank byte of a credits shot (`D_80801204`, +0 of the record).
    fn credits_title(&mut self, shot: u8) -> i8;
    /// The text fields of a parade shot (`D_808012BC`).
    fn parade_text(&mut self, shot: u8) -> ParadeText;
    /// The two rows of the logo camera for a screen setting: the position's and the rotation's (`D_80801578` and
    /// `D_80801560`, three floats each).
    fn logo_camera_rows(&mut self, widescreen: bool) -> ([f32; 3], [f32; 3]);
    /// The logo model's position (`D_80801548`).
    fn logo_position(&mut self) -> Vec3;
    /// The colour of the screen fill (`D_80801590`).
    fn fill_colour(&mut self) -> [i32; 3];
}

/// What the credits ask of the rest of the game, one method per original callee that the oracle replaces by a stub.
pub trait CreditsServices {
    /// `func_800D8FF8`: the frame's time step.
    fn frame_delta(&mut self) -> f32;
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800DA544`: sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `_glcutDll_entrypoint_17`: ends the cutscene (the director's `end_cutscene`).
    fn end_cutscene(&mut self);
    /// `_glcutDll_entrypoint_0`: resets the director.
    fn reset_cutscene_director(&mut self);
    /// `_glcutDll_entrypoint_7`: sets the cutscene's map.
    fn set_cutscene_map(&mut self, map: MapId);
    /// `_glcutDll_entrypoint_22`: sets the cutscene's id.
    fn set_cutscene_id(&mut self, cutscene: i32);
    /// `_glcutDll_entrypoint_16`: asks for the change into the cutscene's map.
    fn request_cutscene_map(&mut self);
    /// `_glcutDll_entrypoint_24(map, -1, -1)`: starts a cutscene in a map and keeps the music, the return map
    /// and the cutscene id.
    fn start_cutscene_keeping_music(&mut self, map: MapId);
    /// `func_80102424`: stores the actor's kind state and starts its animation.
    fn start_phase(&mut self, actor: ActorIndex, phase: i32);
    /// `func_800DA9E4`: sets a game flag to a value and returns the old value as a flag.
    fn replace_progress_flag(&mut self, flag: GameFlag, value: i32) -> bool;
    /// `_gcfrontend_entrypoint_9`: a front-end unlock.
    fn unlock_in_frontend(&mut self, value: i32);
    /// `_gcfrontend_entrypoint_10`: returns to the front end.
    fn return_to_frontend(&mut self);
    /// `func_800D395C`: whether the credits run as a replay.
    fn credits_replay(&mut self) -> bool;
    /// `_gcgoto_entrypoint_1`: warps to a map's exit.
    fn warp_to(&mut self, map: MapId, exit: i32);
    /// `func_800C954C`: whether a screen transition runs.
    fn transition_active(&mut self) -> bool;
    /// `func_80015ECC(0, ..)`: the main pad's six words (the second is the first button's hold frames).
    fn pad_words(&mut self) -> [i32; 6];
    /// `func_800A5854`: the kind of a camera node.
    fn camera_node_kind(&mut self, node: i32) -> i32;
    /// `_capod_entrypoint_14`: releases the pod camera.
    fn release_pod(&mut self);
    /// `_capod_entrypoint_21(*actor, 0, node, flags)`: enters the pod with a fixed camera.
    fn enter_pod_with_fixed_camera(&mut self, actor: ActorIndex, node: i32, flags: i32);
    /// `_capod_entrypoint_13(*actor, 0, node, flags)`: enters the pod with the node's camera.
    fn enter_pod_with_node_camera(&mut self, actor: ActorIndex, node: i32, flags: i32);
    /// `_gldbstring_entrypoint_0(0, id)`: opens a text bank; returns its handle.
    fn open_text_bank(&mut self, kind: i32, id: i32) -> i32;
    /// `_gldbstring_entrypoint_1`: line `index` of an open bank up to its terminator; `None` for none.
    fn text_line(&mut self, bank: i32, index: i32) -> Option<Vec<u8>>;
    /// `_gldbstring_entrypoint_2`: closes a text bank by its id.
    fn close_text_bank(&mut self, id: i32);
    /// `_glglobalsettings_entrypoint_3`: whether the wide screen is on.
    fn widescreen_enabled(&mut self) -> bool;

    /// `func_800E41CC`: saves the camera.
    fn save_camera(&mut self);
    /// `func_800E3C8C`: sets the camera's near and far plane.
    fn set_camera_clip(&mut self, near: f32, far: f32);
    /// `func_800E39D8`: sets the camera's position and rotation.
    fn set_camera_pose(&mut self, position: [f32; 3], rotation: [f32; 3]);
    /// `func_800E3CE8`: rebuilds the camera's view.
    fn rebuild_camera(&mut self);
    /// `func_800E44FC`: loads the camera's perspective into the list.
    fn load_camera_perspective(&mut self, gfx: &mut DisplayList);
    /// `func_800E7C28`: clears the depth image.
    fn clear_depth_image(&mut self, gfx: &mut DisplayList);
    /// `func_800E7CF4`: sets the colour image.
    fn set_colour_image(&mut self, gfx: &mut DisplayList);
    /// `func_800DF830`: sets the model's light mode.
    fn set_light_mode(&mut self, mode: i32);
    /// `func_800D674C`: the model of an asset id.
    fn load_model(&mut self, asset: i32) -> u32;
    /// `func_800DE498(list, position, rotation, scale, 0, model)`: draws a model at a position and rotation with a
    /// scale.
    fn draw_model(
        &mut self,
        gfx: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: u32,
    );
    /// `func_80101870`: the actor's standard draw set-up.
    fn set_standard_draw(&mut self, actor: ActorIndex, gfx: &mut DisplayList);
    /// `func_800E4208`: restores the camera.
    fn restore_camera(&mut self);
    /// `func_800B99CC`: tints the active scissor.
    fn tint_screen(&mut self, gfx: &mut DisplayList, alpha: i32, colour: [i32; 3]);

    /// `func_800B8C50`: resets the sprite text.
    fn reset_text(&mut self);
    /// `func_800B7F14`: begins the sprite text in the list.
    fn begin_text(&mut self, gfx: &mut DisplayList);
    /// `func_800B8CB0`: sets the proportional font.
    fn set_text_proportional(&mut self, proportional: i32);
    /// `func_800B8C8C`: sets the text's alpha.
    fn set_text_alpha(&mut self, alpha: i32);
    /// `func_800B8CBC`: sets the text's colour.
    fn set_text_colour(&mut self, red: i32, green: i32, blue: i32);
    /// `func_800B8CF0`: sets the text's scale.
    fn set_text_scale(&mut self, scale: f32);
    /// `func_800B80D0`: puts the text's colour command into the list.
    fn emit_text_colour(&mut self, gfx: &mut DisplayList);
    /// `func_800B8CFC`: the width of a string in pixels.
    fn text_width(&mut self, text: &[u8]) -> i32;
    /// `func_800B8E28`: draws a string at a pixel position.
    fn draw_text(&mut self, gfx: &mut DisplayList, x: i32, y: i32, text: &[u8]);
    /// `func_800B811C`: ends the sprite text in the list.
    fn end_text(&mut self, gfx: &mut DisplayList);
}

/// What the credits' functions need of the world.
pub trait CreditsBounds:
    CutsceneState + ActorWorld + CreditsServices + CreditsData + CreditsBlocks
{
}

impl<W> CreditsBounds for W where
    W: CutsceneState + ActorWorld + CreditsServices + CreditsData + CreditsBlocks
{
}

/// The kind state of the actor as a phase.
fn phase_of(world: &impl ActorWorld, actor: ActorIndex) -> CreditsPhase {
    CreditsPhase(world.actors().get(actor).territory.kind_state() as u8)
}

/// Whether the credits run the parade's list.
fn parading<W: CreditsBounds>(world: &W) -> bool {
    world.cutscenes().credits.mode == CreditsMode::PARADE
}

/// The map of shot `shot` in the current list (`func_80800000_chcredits`, K&R); -1 is the halfword before the first
/// record.
#[doc(alias = "func_80800000_chcredits")]
pub fn shot_map<W: CreditsBounds>(world: &mut W, shot: i32) -> MapId {
    let parade = parading(world);
    MapId(world.shot_map_entry(parade, shot) as u16)
}

/// The camera node of shot `shot` in the current list (`func_8080003C_chcredits`).
#[doc(alias = "func_8080003C_chcredits")]
pub fn shot_camera_node<W: CreditsBounds>(world: &mut W, shot: i32) -> i16 {
    let parade = parading(world);
    world.shot_camera_node_entry(parade, shot)
}

/// Whether the last shot is done (`func_80800078_chcredits`): the parade's list ends at shot 0x51, the credits' at
/// shot 0x16.
#[doc(alias = "func_80800078_chcredits")]
pub fn last_shot_done<W: CreditsBounds>(world: &mut W) -> bool {
    let progress = world.cutscenes().credits;
    if progress.mode == CreditsMode::PARADE {
        progress.shot >= PARADE_SHOTS
    } else {
        progress.shot >= CREDITS_SHOTS
    }
}

/// Sets the list and restarts at the first shot (`func_808000B4_chcredits`; declared `int` without a result, the
/// callers ignore it).
#[doc(alias = "func_808000B4_chcredits")]
pub fn set_credits_mode<W: CreditsBounds>(world: &mut W, mode: CreditsMode) {
    let progress = &mut world.cutscenes_mut().credits;
    progress.mode = mode;
    progress.shot = 0;
}

/// Ends the credits' cutscene (`func_808000C8_chcredits`).
#[doc(alias = "func_808000C8_chcredits")]
pub fn end_credits_cutscene<W: CreditsBounds>(world: &mut W) {
    world.end_cutscene();
}

/// Goes on to the next list or ends (`func_808000E8_chcredits`): by how the run was started and which list ran.
#[doc(alias = "func_808000E8_chcredits")]
pub fn next_credits_mode<W: CreditsBounds>(world: &mut W) {
    let progress = world.cutscenes().credits;
    match progress.start {
        CreditsStart::CREDITS_ONLY => match progress.mode {
            CreditsMode::NONE => set_credits_mode(world, CreditsMode::CREDITS),
            CreditsMode::CREDITS => end_credits_cutscene(world),
            _ => {}
        },
        CreditsStart::PARADE_ONLY => {
            world.unlock_in_frontend(0x85);
            match world.cutscenes().credits.mode {
                CreditsMode::NONE => set_credits_mode(world, CreditsMode::PARADE),
                CreditsMode::PARADE => end_credits_cutscene(world),
                _ => {}
            }
        }
        CreditsStart::BOTH => match progress.mode {
            CreditsMode::NONE => set_credits_mode(world, CreditsMode::CREDITS),
            CreditsMode::CREDITS => set_credits_mode(world, CreditsMode::PARADE),
            CreditsMode::PARADE => end_credits_cutscene(world),
            _ => {}
        },
        _ => {}
    }
}

/// Starts the credits (`chcredits_entrypoint_0`): the list is none, the start is the low byte of the argument; the
/// first list is chosen, flag 0x650 set and the director's cutscene 0x8C started into the first shot's map.
#[doc(alias = "chcredits_entrypoint_0")]
#[doc(alias = "_chcredits_entrypoint_0")]
pub fn start_credits<W: CreditsBounds>(world: &mut W, start: u32) {
    let progress = &mut world.cutscenes_mut().credits;
    progress.mode = CreditsMode::NONE;
    progress.start = CreditsStart(start as u8);
    next_credits_mode(world);
    world.set_progress_flag(CREDITS_FLAG);
    world.reset_cutscene_director();
    let first = shot_map(world, -1);
    world.set_cutscene_map(first);
    world.set_cutscene_id(CREDITS_CUTSCENE);
    world.request_cutscene_map();
}

/// The camera node of the parade's current shot, -1 outside the parade (`chcredits_entrypoint_1`).
#[doc(alias = "chcredits_entrypoint_1")]
#[doc(alias = "_chcredits_entrypoint_1")]
pub fn parade_camera_node<W: CreditsBounds>(world: &mut W) -> i32 {
    let progress = world.cutscenes().credits;
    if progress.mode == CreditsMode::PARADE {
        i32::from(shot_camera_node(world, i32::from(progress.shot)))
    } else {
        -1
    }
}

/// Starts a shot's phase and camera (`func_808002A4_chcredits`): the logo at the first shot, the text fade-in
/// after it.
#[doc(alias = "func_808002A4_chcredits")]
pub fn begin_shot<W: CreditsBounds>(world: &mut W, actor: ActorIndex) {
    let shot = world.cutscenes().credits.shot;
    if shot == 0 {
        set_credits_phase(world, actor, CreditsPhase::LOGO);
    } else {
        set_credits_phase(world, actor, CreditsPhase::FADE_IN);
    }
    let node_shot = world.cutscenes().credits.shot;
    let node = shot_camera_node(world, i32::from(node_shot));
    start_shot_camera(world, actor, i32::from(node));
}

/// Moves on to the next shot (`func_80800300_chcredits`): after the last one the next list; else in another map a
/// cutscene start that keeps the music, in the same map the pod's release and the shot's start.
#[doc(alias = "func_80800300_chcredits")]
pub fn next_shot<W: CreditsBounds>(world: &mut W, actor: ActorIndex) {
    if last_shot_done(world) {
        next_credits_mode(world);
        return;
    }
    let shot = world.cutscenes().credits.shot;
    let map = shot_map(world, i32::from(shot));
    let progress = &mut world.cutscenes_mut().credits;
    progress.shot = progress.shot.wrapping_add(1);
    if world.current_map() != map {
        world.start_cutscene_keeping_music(map);
    } else {
        world.release_pod();
        begin_shot(world, actor);
    }
}

/// Leaves the credits from an end map (`func_8080038C_chcredits`): back to the front end for a replay, else to the
/// game's map.
#[doc(alias = "func_8080038C_chcredits")]
pub fn exit_credits<W: CreditsBounds>(world: &mut W) {
    let map = world.current_map();
    if map == END_MAP_CREDITS || map == END_MAP_PARADE {
        if world.credits_replay() {
            world.return_to_frontend();
        } else {
            world.warp_to(GAME_MAP, 0);
        }
    }
}

/// The kind of camera node that enters the pod with a fixed camera.
const FIXED_CAMERA_NODE: i32 = 2;
/// The kinds of camera node that enter the pod with the node's camera.
const NODE_CAMERA_NODES: [i32; 3] = [5, 6, 8];
/// The flags of the pod entry with a fixed camera.
const FIXED_CAMERA_FLAGS: i32 = 0x814;
/// The flags of the pod entry with the node's camera.
const NODE_CAMERA_FLAGS: i32 = 0x834;

/// Puts the pod camera on a node (`func_808003E8_chcredits`, K&R): by the node's kind a fixed camera or the node's.
#[doc(alias = "func_808003E8_chcredits")]
pub fn start_shot_camera<W: CreditsBounds>(world: &mut W, actor: ActorIndex, node: i32) {
    let kind = world.camera_node_kind(node);
    if kind != FIXED_CAMERA_NODE {
        if NODE_CAMERA_NODES.contains(&kind) {
            world.enter_pod_with_node_camera(actor, node, NODE_CAMERA_FLAGS);
        }
    } else {
        world.enter_pod_with_fixed_camera(actor, node, FIXED_CAMERA_FLAGS);
    }
}

/// Copies the lines of a text bank's entries into the block, from line `first` on: `count` lines, a missing
/// string as an empty one.
fn copy_bank_lines<W: CreditsBounds>(
    world: &mut W,
    actor: ActorIndex,
    bank: i32,
    count: i32,
    first: usize,
) {
    for index in 0..count {
        let line = world.text_line(bank, index);
        let text = world.credits_text(actor);
        text.copy_into(first + index as usize, line.as_deref().unwrap_or(b""));
    }
}

/// Loads the lines of the current shot into block 0 (`func_80800464_chcredits`): the parade's title lines and name
/// line, or the credits' title lines and three role lines.
#[doc(alias = "func_80800464_chcredits")]
pub fn load_shot_text<W: CreditsBounds>(world: &mut W, actor: ActorIndex) {
    let progress = world.cutscenes().credits;
    if progress.mode == CreditsMode::PARADE {
        let row = world.parade_text(progress.shot);
        load_title_lines(world, actor, row.title, PARADE_TITLE_BANK);
        let id = i32::from(row.name_bank) + PARADE_NAME_BANK;
        let bank = world.open_text_bank(0, id);
        let name = world
            .text_line(bank, i32::from(row.name_entry))
            .expect(MISSING_NAME);
        world.credits_text(actor).copy_into(2, &name);
        world.close_text_bank(id);
    } else {
        let title = world.credits_title(progress.shot);
        load_title_lines(world, actor, title, CREDITS_TITLE_BANK);
        let id = i32::from(progress.shot) + CREDITS_ROLE_BANK;
        let bank = world.open_text_bank(0, id);
        copy_bank_lines(world, actor, bank, 3, 2);
        world.close_text_bank(id);
    }
}

/// The title lines (0 and 1) of a shot: the bank's two entries, or empty lines for a negative title.
fn load_title_lines<W: CreditsBounds>(world: &mut W, actor: ActorIndex, title: i8, base: i32) {
    if title >= 0 {
        let id = i32::from(title) + base;
        let bank = world.open_text_bank(0, id);
        copy_bank_lines(world, actor, bank, 2, 0);
        world.close_text_bank(id);
    } else {
        let text = world.credits_text(actor);
        text.copy_into(0, b"");
        text.copy_into(1, b"");
    }
}

/// Sets the phase and runs what the new phase starts (`func_80800710_chcredits`, K&R): the logo's and the end's
/// hold, the text's load and the timers.
#[doc(alias = "func_80800710_chcredits")]
pub fn set_credits_phase<W: CreditsBounds>(world: &mut W, actor: ActorIndex, phase: CreditsPhase) {
    world.start_phase(actor, i32::from(phase.0));
    match phase_of(world, actor) {
        CreditsPhase::LOGO => {
            set_fill_off(world, actor, true);
            set_hold(world, actor, HOLD_SECONDS);
        }
        CreditsPhase::FADE_IN => {
            load_shot_text(world, actor);
            world.actors_mut().get_mut(actor).timer = FADE_SECONDS;
        }
        CreditsPhase::SHOW => {
            set_fill_off(world, actor, false);
            let seconds = if world.current_map() == LONG_SHOT_MAP {
                LONG_SHOW_SECONDS
            } else {
                SHOW_SECONDS
            };
            world.actors_mut().get_mut(actor).timer = seconds;
        }
        CreditsPhase::FADE_OUT => world.actors_mut().get_mut(actor).timer = FADE_SECONDS,
        CreditsPhase::EXIT => exit_credits(world),
        CreditsPhase::END_WAIT => set_hold(world, actor, HOLD_SECONDS),
        _ => {}
    }
}

/// Sets or clears the lifecycle bit 19 (the screen fill is off).
fn set_fill_off(world: &mut impl ActorWorld, actor: ActorIndex, off: bool) {
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.0 = if off {
        lifecycle.0 | FILL_OFF
    } else {
        lifecycle.0 & !FILL_OFF
    };
}

/// The hold timer of the actor.
fn hold(world: &impl ActorWorld, actor: ActorIndex) -> f32 {
    CreditsLocal::of(world.actors().get(actor)).hold_timer
}

/// Stores the hold timer of the actor.
fn set_hold(world: &mut impl ActorWorld, actor: ActorIndex, seconds: f32) {
    CreditsLocal {
        hold_timer: seconds,
    }
    .store(world.actors_mut().get_mut(actor));
}

/// Stores the fade's alpha: the low nine bits of the conversion of a float.
fn set_alpha(world: &mut impl ActorWorld, actor: ActorIndex, alpha: u32) {
    set_kind_value(world.actors_mut().get_mut(actor), alpha);
}

/// Counts the hold down by the frame's time; whether it was already run out (`false` after the subtraction).
fn run_hold<W: CreditsBounds>(world: &mut W, actor: ActorIndex, delta: f32) -> bool {
    let seconds = hold(world, actor);
    if seconds <= 0.0 {
        return true;
    }
    set_hold(world, actor, seconds - delta);
    false
}

/// A frame of the credits actor (`func_80800800_chcredits`): the skip in the phases 3 to 5, then by phase the
/// holds, the fades and the timers.
#[doc(alias = "func_80800800_chcredits")]
pub fn credits_update<W: CreditsBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let phase = phase_of(world, actor);
    if (CreditsPhase::FADE_IN.0..CreditsPhase::END_WAIT.0).contains(&phase.0)
        && world.pad_words()[1] == 1
    {
        end_credits_cutscene(world);
    }
    match phase_of(world, actor) {
        CreditsPhase::LOGO => {
            if run_hold(world, actor, delta) {
                set_credits_phase(world, actor, CreditsPhase::FADE_IN);
            }
        }
        CreditsPhase::FADE_IN => {
            if world.actors().get(actor).timer <= 0.0 {
                set_credits_phase(world, actor, CreditsPhase::SHOW);
                set_alpha(world, actor, 0xFF);
                return;
            }
            let timer = world.actors().get(actor).timer - delta;
            world.actors_mut().get_mut(actor).timer = timer;
            set_alpha(
                world,
                actor,
                truncate_to_u32(remap_clamped(timer, FADE_SECONDS, 0.0, 0.0, 255.0)),
            );
        }
        CreditsPhase::SHOW => {
            if world.actors().get(actor).timer <= 0.0 {
                set_credits_phase(world, actor, CreditsPhase::FADE_OUT);
                return;
            }
            world.actors_mut().get_mut(actor).timer -= delta;
        }
        CreditsPhase::FADE_OUT => {
            if world.actors().get(actor).timer <= 0.0 {
                next_shot(world, actor);
                set_alpha(world, actor, 0);
                return;
            }
            let timer = world.actors().get(actor).timer - delta;
            world.actors_mut().get_mut(actor).timer = timer;
            set_alpha(
                world,
                actor,
                truncate_to_u32(remap_clamped(timer, FADE_SECONDS, 0.0, 255.0, 0.0)),
            );
        }
        CreditsPhase::CHAIN => chain_credits(world),
        // The guard counts the hold down; a running hold leaves the phase as it is.
        CreditsPhase::END_WAIT if run_hold(world, actor, delta) => {
            set_credits_phase(world, actor, CreditsPhase::EXIT);
        }
        _ => {}
    }
}

/// Phase 7 of the update: once no transition runs, in the end maps the next run of the credits (or the exit when
/// the flag was already clear).
#[doc(hidden)]
pub fn chain_credits<W: CreditsBounds>(world: &mut W) {
    if world.transition_active() {
        return;
    }
    let map = world.current_map();
    let next_run = if map == END_MAP_CREDITS {
        0
    } else if map == END_MAP_PARADE {
        1
    } else {
        return;
    };
    if world.replace_progress_flag(CREDITS_FLAG, 0) {
        exit_credits(world);
    } else {
        start_credits(world, next_run);
    }
}

/// The removal of the credits actor (`func_80800BCC_chcredits`): nothing.
#[doc(alias = "func_80800BCC_chcredits")]
pub fn credits_on_remove<W: CreditsBounds>(_world: &mut W, _actor: ActorIndex) {}

/// The first update (`func_80800BD4_chcredits`, K&R): clears two bits of the presentation word, puts the actor at
/// the origin and starts the shot; in the end maps the end screen's phase instead.
#[doc(alias = "func_80800BD4_chcredits")]
pub fn credits_first_update<W: CreditsBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.presentation.0 &= !FIRST_UPDATE_CLEARED;
    vec3::set(&mut this.position, 0.0, 0.0, 0.0);
    let map = world.current_map();
    if map == END_MAP_CREDITS || map == END_MAP_PARADE {
        if world.replace_progress_flag(CREDITS_FLAG, 0) {
            set_credits_phase(world, actor, CreditsPhase::END_WAIT);
        } else {
            set_credits_phase(world, actor, CreditsPhase::CHAIN);
        }
        start_shot_camera(world, actor, 0);
        return;
    }
    begin_shot(world, actor);
}

/// The seconds' scale to the logo's turn (360 degrees).
const LOGO_TURN: f32 = 360.0;
/// The logo camera's near and far plane.
const LOGO_NEAR: f32 = 50.0;
const LOGO_FAR: f32 = 2000.0;
/// The light mode of the logo model.
const LOGO_LIGHT_MODE: i32 = 1;
/// The asset id of the logo model.
const LOGO_MODEL: i32 = 0x9A1;

/// Draws the rotating logo (`func_80800C84_chcredits`): the camera is set up, the logo's scale follows the phase
/// (the hold in the logo and end-wait phases, 1 in the chain and exit phases), the model is drawn when the scale is
/// positive, the actor's standard draw runs and the camera is restored.
#[doc(alias = "func_80800C84_chcredits")]
pub fn draw_logo<W: CreditsBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let mut scale = 0.0_f32;
    let widescreen = world.widescreen_enabled();
    world.save_camera();
    world.set_camera_clip(LOGO_NEAR, LOGO_FAR);
    let (position_row, rotation_row) = world.logo_camera_rows(widescreen);
    world.set_camera_pose(position_row, rotation_row);
    world.rebuild_camera();
    world.load_camera_perspective(gfx);
    world.clear_depth_image(gfx);
    world.set_colour_image(gfx);
    match phase_of(world, actor) {
        CreditsPhase::LOGO => {
            scale = remap_clamped(hold(world, actor), 1.0, 0.0, 1.0, 0.0);
            world.cutscenes_mut().credits_logo.0.z = scale * LOGO_TURN;
        }
        CreditsPhase::END_WAIT => {
            scale = remap_clamped(hold(world, actor), 1.0, 0.0, 0.0, 1.0);
            world.cutscenes_mut().credits_logo.0.z = scale * LOGO_TURN;
        }
        CreditsPhase::CHAIN | CreditsPhase::EXIT => scale = 1.0,
        _ => {}
    }
    if scale > 0.0 {
        world.set_light_mode(LOGO_LIGHT_MODE);
        let position = world.logo_position();
        let rotation = world.cutscenes().credits_logo.0;
        let model = world.load_model(LOGO_MODEL);
        world.draw_model(gfx, &position, &rotation, scale, model);
    }
    world.set_standard_draw(actor, gfx);
    world.restore_camera();
    world.load_camera_perspective(gfx);
}

/// The width of the text's area in pixels, minus which the text is centred.
const TEXT_AREA: f32 = 304.0;
/// The text's scale on the wide screen.
const WIDE_TEXT_SCALE: f32 = 0.95;

/// Draws a line centred with a drop shadow (`func_80800E4C_chcredits`, K&R): the shadow in black one pixel right
/// and below, the text in white above it, both one pixel below `y`.
#[doc(alias = "func_80800E4C_chcredits")]
pub fn draw_centred_text<W: CreditsBounds>(
    world: &mut W,
    gfx: &mut DisplayList,
    y: i32,
    text: &[u8],
    alpha: i32,
) {
    let scale = if world.widescreen_enabled() {
        WIDE_TEXT_SCALE
    } else {
        1.0
    };
    let width = world.text_width(text);
    let x = truncate_to_i32((TEXT_AREA - width as f32 * scale) / 2.0);
    world.set_text_alpha(alpha);
    world.set_text_colour(0, 0, 0);
    world.set_text_scale(scale);
    world.emit_text_colour(gfx);
    let shadow_y = y + 1;
    world.draw_text(gfx, x + 1, shadow_y, text);
    world.set_text_colour(255, 255, 255);
    world.set_text_scale(scale);
    world.emit_text_colour(gfx);
    world.draw_text(gfx, x, shadow_y, text);
}

/// The vertical positions of the lines: the parade's name and role lines, the credits'.
const PARADE_NAME_Y: i32 = 0xA0;
const PARADE_ROLE_Y: i32 = 0xAF;
/// The parade's name line when the second title line is not empty.
const PARADE_TWO_LINE_NAME_Y: i32 = 0x91;
const CREDITS_NAME_Y: i32 = 0x55;
const CREDITS_ROLE_Y: i32 = 0x78;
/// Half the distance of two title lines.
const TITLE_SPREAD: f32 = 7.5;
/// The distance of two role lines.
const ROLE_SPACING: i32 = 15;

/// Draws the shot's text (`func_80800F50_chcredits`): the title lines and the role lines with the fade's alpha.
#[doc(alias = "func_80800F50_chcredits")]
pub fn draw_shot_text<W: CreditsBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let lines = world.credits_text(actor).clone();
    world.reset_text();
    world.begin_text(gfx);
    world.set_text_proportional(1);
    let (name_y, role_y) = if world.cutscenes().credits.mode == CreditsMode::PARADE {
        let name_y = if lines.length(1) != 0 {
            PARADE_TWO_LINE_NAME_Y
        } else {
            PARADE_NAME_Y
        };
        (name_y, PARADE_ROLE_Y)
    } else {
        (CREDITS_NAME_Y, CREDITS_ROLE_Y)
    };
    let alpha = kind_value(world.actors().get(actor)) as i32;
    if lines.length(0) != 0 {
        if lines.length(1) != 0 {
            draw_centred_text(
                world,
                gfx,
                truncate_to_i32(name_y as f32 - TITLE_SPREAD),
                lines.line(0),
                alpha,
            );
            draw_centred_text(
                world,
                gfx,
                truncate_to_i32(name_y as f32 + TITLE_SPREAD),
                lines.line(1),
                alpha,
            );
        } else {
            draw_centred_text(world, gfx, name_y, lines.line(0), alpha);
        }
    }
    for k in 0..3 {
        if lines.length(2 + k) != 0 {
            draw_centred_text(
                world,
                gfx,
                k as i32 * ROLE_SPACING + role_y,
                lines.line(2 + k),
                alpha,
            );
        }
    }
    world.end_text(gfx);
}

/// The alpha from which the fill is drawn opaque, and below which it is not drawn.
const FILL_OPAQUE_FROM: i32 = 0xF6;
const FILL_CLEAR_BELOW: i32 = 10;

/// The draw hook (`func_80801108_chcredits`): the screen fill with the inverse of the fade's alpha unless it is off,
/// then the text and the logo.
#[doc(alias = "func_80801108_chcredits")]
pub fn credits_draw<W: CreditsBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    if world.actors().get(actor).lifecycle.0 & FILL_OFF == 0 {
        let mut alpha = 0xFF - kind_value(world.actors().get(actor)) as i32;
        if alpha >= FILL_OPAQUE_FROM {
            alpha = 0xFF;
        } else if alpha < FILL_CLEAR_BELOW {
            alpha = 0;
        }
        let colour = world.fill_colour();
        world.tint_screen(gfx, alpha, colour);
    }
    draw_shot_text(world, actor, gfx);
    draw_logo(world, actor, gfx);
}

/// The kind's hooks (`chcredits_entrypoint_2`): the update, the draw, the removal and the first update; the rest of
/// the descriptor is initialised data of the build.
#[doc(alias = "chcredits_entrypoint_2")]
#[doc(alias = "_chcredits_entrypoint_2")]
pub fn credits_entry<W: CreditsBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(credits_update::<W>),
        draw: Some(credits_draw::<W>),
        on_remove: Some(credits_on_remove::<W>),
        first_update: Some(credits_first_update::<W>),
        ..ActorInfo::default()
    }
}
