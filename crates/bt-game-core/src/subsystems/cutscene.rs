//! Cutscene control and delayed actions: the game-side delayed actions of
//! `core2/1EA1DA0.c`, the players under cutscene control of
//! `core2/1EB2B30.c` and the "in a cutscene" query of `core2/1EB45C0.c`
//! (plan `g4/cutscene.md`, decomp `dd255b2`).
//!
//! # What is ported
//!
//! 22 functions, in the one file the plan's section 6 names.
//!
//! - **The delayed actions** (`core2/1EA1DA0.c`, 16 functions): a sound, a
//!   positional sound, a line of dialogue, a message to a marker, a change of
//!   the main player's control, the main camera's fix and release, a music
//!   start and a music fade, each as a pair. The scheduler ("later") queues a
//!   call in the timed queue of `bt_core::time` (reached through
//!   [`EngineWorld::timed_calls_mut`], R-reach); the callback ("now") is the
//!   function the queue runs, with the queue's words or block:
//!
//!   | Original | Scheduler | Callback |
//!   |---|---|---|
//!   | `func_800C9BB4`, `func_800C99B4` | [`play_sound_later`] | [`play_sound_now`] |
//!   | `func_800C9C04`, `func_800C9974` | [`start_music_later`] | [`start_music_now`] |
//!   | `func_800C9C34`, `func_800C9994` | [`fade_music_later`] | [`fade_music_now`] |
//!   | `func_800C9C70`, `func_800C99F0` | [`play_positional_sound_later`] | [`play_positional_sound_now`] |
//!   | `func_800C9CD0`, `func_800C9A38` | [`say_later`] | [`say_now`] |
//!   | `func_800C9D38`, `func_800C9AB0` | [`set_player_control_later`] | [`set_player_control_now`] |
//!   | `func_800C9F48`, `func_800C9B30` | [`send_message_later`] | [`send_message_now`] |
//!   | `func_800C9D60`, `func_800C9D88` | [`fix_camera_later`], [`release_camera_later`] | [`fix_camera_now`], [`release_camera_now`] |
//!
//!   The original queues the camera's own functions (`func_800A54F8`,
//!   `func_800A5524`) for the last pair; the port queues the two adapters
//!   [`fix_camera_now`] and [`release_camera_now`], which call the camera
//!   module's methods ([`CameraWorld::fix_main_camera`],
//!   [`CameraWorld::release_main_camera`]). They port no original function.
//! - **The players under cutscene control** (`core2/1EB2B30.c`, 5
//!   functions): [`return_to_parked_member`], [`park_all_players`],
//!   [`interrupt_all_players`], [`cutscene_hook`] and
//!   [`unpark_controlled_member`].
//! - **The query** [`in_cutscene`] (`core2/1EB45C0.c`, `func_800DB9B0`): the
//!   progress flag of the cutscene storage.
//!
//! K0-D declared the state ([`Cutscenes`], empty: the root has no global of its
//! own), the state trait, the two blocks and the service trait
//! [`CutsceneWorld`]; its declarations are as it made them.
//!
//! # Equivalence decisions
//!
//! - **The queue's words and blocks.** The original queues words
//!   (`func_800C9DE4`, `func_800C9E20`, `func_800C9E64`, `func_800C9750`) or a
//!   block of `0x50` bytes (`func_800C9EF8`) and the callback address. The
//!   port queues a [`TimedCall`] with the monomorphised callback `fn` item and
//!   the same words. The block of the two block calls is encoded in the
//!   original's byte order ([`DelayedSound::encode`], [`DelayedLine::encode`]);
//!   the original copies `0x50` bytes from a smaller stack record, so the
//!   bytes behind the record are whatever the stack held and nobody reads
//!   them; the port zeroes them.
//! - **A marker in a queued word.** The original queues the marker's
//!   address and its id (the upper 15 bits of the halfword at +0x12);
//!   [`send_message_now`] sends only if the marker is still in use and still
//!   has that id. The port queues the marker's index (`MarkerId`) and the id,
//!   and keeps both tests. The id comes from [`MarkerQuery`] (the dialog's
//!   query, "state, not a call"), the test of "in use" from
//!   [`FrameworkWorld::marker_alive`].
//! - **A line without a position.** The original's scheduler stores the zero
//!   vector for a null pointer and the callback hands the dialog no position
//!   for a zero vector (`-0.0` counts as zero, a NaN does not), so a position
//!   that is the zero vector is the same as none. [`say_later`] takes the
//!   block with that vector as K0-D declared it.
//! - **The music callbacks and the second word of the sound.** `func_800C9974`
//!   and `func_800C9994` call their callee without arguments: the queued words
//!   pass through in the argument registers (the callee takes two or three
//!   words, which is what the queue holds). [`play_sound_now`] does the same
//!   for its third word: `func_800C99B4` is declared with two parameters and
//!   calls `func_800C3FF0` with the sound and the value, but that function
//!   takes a volume as its third word, and the register still holds the
//!   queued third word (the `extra` word of `func_800C9BB4`). The plan calls
//!   this word "not read"; the assembly shows the volume
//!   (`[D]`, DECOMP_NOTES). `func_800D9240` likewise hands its caller's
//!   argument to `func_800F8E78` (the unpark), see [`return_to_parked_member`].
//! - **`func_800C9AB0` and its result.** The switch has no default and the
//!   function has no `return` (no caller reads a value): the control words 0,
//!   1, 2, 3 and 5 act, every other word (4, 6 and above, a negative one)
//!   does nothing ([`PlayerControl::from_word`]).
//! - **The float to int of `func_800C9BB4`.** `value * 1000.0` is converted
//!   with [`truncate_to_i32`], which panics where the console stops (a value
//!   whose thousandths do not fit an `int`, NaN, infinity or a subnormal). The
//!   conversion happens before the call is queued.
//! - **A queued marker index is the index it was made from.**
//!   [`send_message_now`] reads the first word as a `MarkerId` index (`u8`); the
//!   word comes from [`send_message_later`] only. A word that is no index
//!   panics (a narrowed domain; the original takes any address).
//! - **Functions without a caller.** `func_800C9D38`, `func_800C9D60` and
//!   `func_800C9D88` have no caller in the game (decomp `dd255b2`). They are
//!   ported and verified like the others; their doc comments say so.

pub mod anim_seq;
pub mod anim_sequence;
pub mod credits;
pub mod director;
pub mod intro;
pub mod intro_sync;
pub mod sequence_tables;

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{
    EngineWorld, FrameworkWorld, MusicWorld, PlayerWorld, SoundWorld, TalkWorld,
};
use crate::actors::player::ControlLock;
use crate::actors::player::InterruptId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::dialog::MarkerQuery;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::MapId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::{BLOCK_SIZE, TimedCall};

/// T25 \[fixed 4b S14\]. The state of `subsystems::cutscene`: the root has no
/// global of its own; the leaves hold theirs as fields (4d L2).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cutscenes {
    /// The director's record (`D_801275E8`; leaf `director`).
    pub director: director::CutsceneDirector,
    /// The intro's clock (`D_80127194` +0x43C to +0x44B; leaf `intro_sync`).
    pub intro_clock: intro_sync::IntroClock,
    /// The pending delay of the next event pushed (`B_80800490_anseq`; leaf `anim_seq`).
    pub anim_seq: anim_seq::AnimSeqState,
    /// The credits' progress (`D_80127610`; leaf `credits`).
    pub credits: credits::CreditsProgress,
    /// The logo's rotation (`D_80801554`; leaf `credits`).
    pub credits_logo: credits::LogoRotation,
}

/// The state trait \[fixed 4b F14\].
pub trait CutsceneState {
    fn cutscenes(&self) -> &Cutscenes;
    fn cutscenes_mut(&mut self) -> &mut Cutscenes;
}

/// T27 \[preferred\]. The block of a delayed positional sound (`S_C9C70`, in
/// the queue's block of `BLOCK_SIZE` bytes, encoded in the original's order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedSound {
    pub sound: u32,
    pub pitch: f32,
    pub volume: u32,
    pub position: Vec3,
    pub near: f32,
    pub far: f32,
}

/// T28b \[preferred\]. The block of a delayed line of the talk kit (`S_C9CD0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedLine {
    pub marker: u32,
    pub text: u32,
    pub options: u32,
    /// The zero vector stands for "no position" (the scheduler stores it
    /// for a null pointer; the callback tests it, `func_800EEEA8`).
    pub position: Vec3,
    pub voice: i16,
}

/// Up-calls into `subsystems::cutscene` and its leaf `director` (4b's F34
/// with the methods the plans add by R-up and R-leaf). The first six methods
/// are 4a's committed ones; the rest are the root's functions with a caller
/// outside the unit (`g4/cutscene.md`).
pub trait CutsceneWorld {
    /// Whether a cutscene runs (the progress flag of the cutscene storage).
    /// The original's `func_800DB9B0`.
    fn in_cutscene(&mut self) -> bool;
    /// Whether a cutscene is playing (`_glcutDll_entrypoint_1`).
    fn cutscene_playing(&mut self) -> bool;
    /// The id of the cutscene that is playing (`_glcutDll_entrypoint_18`).
    fn cutscene_id(&mut self) -> i32;
    /// Whether the cutscene of an id runs (`_glcutDll_entrypoint_19`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    /// Whether the ending cutscene runs (`_glcutDll_entrypoint_20`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// The map the cutscene plays in (`_glcutDll_entrypoint_8`; 4b's
    /// `cutscene_map() -> MapId`, row 5). Step R-D,
    /// `g2/autospawn_snapshot.md` §5.3 (a neighbour of K1-c3's
    /// declarations for the auto-spawn rules).
    fn cutscene_map(&mut self) -> MapId;
    // -- NEW: the root's functions with a caller outside the unit (wave 5's
    // actors and the game select; 4c's party; 4d L2's director)
    /// `func_800C9BB4`, `func_800C9C70`, `func_800C9F48`, `func_800C9C04`,
    /// `func_800C9C34`, `func_800C9CD0`.
    fn play_sound_later(&mut self, delay: f32, sound: i32, value: f32, extra: i32);
    fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
    fn send_message_later(&mut self, delay: f32, marker: MarkerId, argument: i32);
    fn start_music_later(&mut self, delay: f32, track: i32, volume: i32);
    fn fade_music_later(&mut self, delay: f32, track: i32, target: i32, rate: i32);
    fn say_later(&mut self, delay: f32, line: DelayedLine);
    /// `func_800D9240`, `func_800D9290`, `func_800D92EC`, `func_800D92F4`, `func_800D9330`.
    fn return_to_parked_member(&mut self, member: i32);
    fn park_all_players(&mut self);
    fn cutscene_hook(&mut self);
    fn unpark_controlled_member(&mut self);
    fn interrupt_all_players(&mut self, interrupt: u32);
    // -- NEW: the root's call into its leaf (R-leaf, 4d §5.5 L2 `gl/cutDll.c` 12)
    /// `_glcutDll_entrypoint_12` (L2's `suppress_theme_hold`, P2-56: the
    /// callers pass a flag; the word stores "is 0").
    fn suppress_theme_hold(&mut self, suppress: bool);
    /// `_glcutDll_entrypoint_10` (4d F4 `set_cutscene_return_map`; repeated here as the root calls it).
    fn set_cutscene_return_map(&mut self, map: MapId);

    /// Starts the clock of a map's scripted timing
    /// (`_glintrosyncDll_entrypoint_0`, the leaf `intro_sync`: its signature
    /// takes the target map, P2-102; `g1/manager.md` F20, D-4b-5).
    fn start_intro_sync(&mut self, map: MapId);

    /// Waits until real time has caught up with the script
    /// (`_glintrosyncDll_entrypoint_1`; `g1/manager.md` F20, D-4b-5).
    fn wait_for_intro_sync(&mut self);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_glcutDll_entrypoint_6`. Starts a cutscene: resets the director, stores the map and the id, and asks for the change of map.
    fn start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32);
    /// `_glcutDll_entrypoint_24`. Starts a cutscene and keeps the music's settings; `None` keeps the return map or the id (the C's -1, O4; P2-106).
    fn start_cutscene_keeping_music(
        &mut self,
        cutscene_map: crate::world::manager::MapId,
        return_map: Option<crate::world::manager::MapId>,
        cutscene: Option<i32>,
    );
    /// `_glcutDll_entrypoint_0`. Resets the director: the return map is the current map, the music's settings their defaults.
    fn reset_cutscene_director(&mut self);
    /// `_glcutDll_entrypoint_7`. Stores the cutscene's map.
    fn set_cutscene_map(&mut self, map: crate::world::manager::MapId);
    /// `_glcutDll_entrypoint_22`. Stores the cutscene's id.
    fn set_cutscene_id(&mut self, cutscene: i32);
    /// `_glcutDll_entrypoint_16`. Asks for the change into the cutscene's map (the director's step 2).
    fn request_cutscene_map(&mut self);
    /// `_glcutDll_entrypoint_17`. Ends the cutscene: in place if the current map is the return map, else by a change of map.
    fn end_cutscene(&mut self);
    /// `_glcutDll_entrypoint_4`. The director's step 6, unless it is idle: the cutscene's clean-up (L2's name; P2-106).
    fn clean_up_cutscene(&mut self);
    /// `_glcutDll_entrypoint_5`. The director's step 3, unless it is idle: the cutscene's play begins (L2's name; P2-106).
    fn begin_cutscene_play(&mut self);
    /// `_glintrosyncDll_entrypoint_5`. The frame time scaled by the intro's speed.
    fn scaled_frame_time(&mut self) -> f32;
    /// `_glintrosyncDll_entrypoint_6`. Looks the intro's speed up for a map (1.0 outside the intro's level).
    fn set_intro_speed_for(&mut self, map: crate::world::manager::MapId);
    /// `_glintrosyncDll_entrypoint_1`. Waits until real time has caught up with the script's time of the current step.
    fn wait_for_intro_step(&mut self);
    /// `_seqdat_entrypoint_0`. The animation of a cutscene script's index; 0 when `suppress` is set (O1; P2-106).
    fn sequence_animation(&mut self, index: i32, suppress: bool) -> i32;
    /// `_seqdefine_entrypoint_0`. The game flag of a sequence number.
    fn sequence_flag(&mut self, sequence: i32) -> i32;
}

/// The interrupt `func_800F78C8` sends: the cutscene's own (the first word
/// carries the state the cutscene forces).
const CUTSCENE_INTERRUPT: u32 = 0x17;

/// The message a delayed message sends (`func_800C9B30`).
const DELAYED_MESSAGE: Message = Message(0x22);

/// The message of the delayed player control "the main camera back to the
/// player" is the control word 5; this is the word of each variant.
const RESET_CAMERA_WORD: u32 = 5;

/// What a delayed player-control action does (T26 \[preferred; O2 enum:
/// `func_800C9AB0`'s `switch` has no default and does nothing for other
/// values, so `None` from [`PlayerControl::from_word`] is "nothing"\]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerControl {
    /// Words 0, 1, 2, 3: the main player's control lock 0, 1, 3, 2 (4c's
    /// `ControlLock`, here its raw value).
    Lock(i32),
    /// Word 5: the main camera back to the player.
    ResetCamera,
}

impl PlayerControl {
    /// The action of a queued word (4 and the others: none).
    ///
    /// The words 2 and 3 swap: word 2 is the lock 3, word 3 the lock 2.
    #[doc(alias = "func_800C9AB0")]
    pub fn from_word(word: u32) -> Option<Self> {
        match word {
            0 => Some(PlayerControl::Lock(0)),
            1 => Some(PlayerControl::Lock(1)),
            2 => Some(PlayerControl::Lock(3)),
            3 => Some(PlayerControl::Lock(2)),
            RESET_CAMERA_WORD => Some(PlayerControl::ResetCamera),
            _ => None,
        }
    }

    /// The queued word of an action: the inverse of
    /// [`PlayerControl::from_word`].
    ///
    /// # Panics
    ///
    /// For a lock that no word stands for (only the locks 0 to 3 do).
    pub fn word(self) -> u32 {
        match self {
            PlayerControl::Lock(0) => 0,
            PlayerControl::Lock(1) => 1,
            PlayerControl::Lock(3) => 2,
            PlayerControl::Lock(2) => 3,
            PlayerControl::Lock(lock) => {
                panic!("cutscene: no control word stands for the lock {lock}")
            }
            PlayerControl::ResetCamera => RESET_CAMERA_WORD,
        }
    }
}

/// Writes a vector at an offset of a block, as three big-endian words.
fn put_vec3(block: &mut [u8; BLOCK_SIZE], at: usize, v: &Vec3) {
    put_f32(block, at, v.x);
    put_f32(block, at + 4, v.y);
    put_f32(block, at + 8, v.z);
}

fn put_u32(block: &mut [u8; BLOCK_SIZE], at: usize, word: u32) {
    block[at..at + 4].copy_from_slice(&word.to_be_bytes());
}

fn put_f32(block: &mut [u8; BLOCK_SIZE], at: usize, value: f32) {
    put_u32(block, at, value.to_bits());
}

fn get_u32(block: &[u8; BLOCK_SIZE], at: usize) -> u32 {
    u32::from_be_bytes([block[at], block[at + 1], block[at + 2], block[at + 3]])
}

fn get_f32(block: &[u8; BLOCK_SIZE], at: usize) -> f32 {
    f32::from_bits(get_u32(block, at))
}

fn get_vec3(block: &[u8; BLOCK_SIZE], at: usize) -> Vec3 {
    Vec3 {
        x: get_f32(block, at),
        y: get_f32(block, at + 4),
        z: get_f32(block, at + 8),
    }
}

/// Where the fields of the two blocks lie (the original's records
/// `S_C9C70` and `S_C9CD0`: the first three words, the vector at +0xC, then
/// the tail of the record).
mod block_offset {
    pub const WORD_0: usize = 0x00;
    pub const WORD_1: usize = 0x04;
    pub const WORD_2: usize = 0x08;
    pub const POSITION: usize = 0x0C;
    /// The sound's near distance, the line's voice (a halfword).
    pub const TAIL: usize = 0x18;
    /// The sound's far distance.
    pub const FAR: usize = 0x1C;
}

impl DelayedSound {
    /// The block the queue holds, in the original's layout (the sound, the
    /// pitch, the volume, the position, the near and the far distance; the
    /// bytes behind the record are zero).
    pub fn encode(&self) -> [u8; BLOCK_SIZE] {
        let mut block = [0; BLOCK_SIZE];
        put_u32(&mut block, block_offset::WORD_0, self.sound);
        put_f32(&mut block, block_offset::WORD_1, self.pitch);
        put_u32(&mut block, block_offset::WORD_2, self.volume);
        put_vec3(&mut block, block_offset::POSITION, &self.position);
        put_f32(&mut block, block_offset::TAIL, self.near);
        put_f32(&mut block, block_offset::FAR, self.far);
        block
    }

    /// The sound a block holds.
    pub fn decode(block: &[u8; BLOCK_SIZE]) -> Self {
        DelayedSound {
            sound: get_u32(block, block_offset::WORD_0),
            pitch: get_f32(block, block_offset::WORD_1),
            volume: get_u32(block, block_offset::WORD_2),
            position: get_vec3(block, block_offset::POSITION),
            near: get_f32(block, block_offset::TAIL),
            far: get_f32(block, block_offset::FAR),
        }
    }
}

impl DelayedLine {
    /// The block the queue holds, in the original's layout (the marker, the
    /// text, the options, the position, the voice as a halfword; the bytes
    /// behind the record are zero).
    pub fn encode(&self) -> [u8; BLOCK_SIZE] {
        let mut block = [0; BLOCK_SIZE];
        put_u32(&mut block, block_offset::WORD_0, self.marker);
        put_u32(&mut block, block_offset::WORD_1, self.text);
        put_u32(&mut block, block_offset::WORD_2, self.options);
        put_vec3(&mut block, block_offset::POSITION, &self.position);
        block[block_offset::TAIL..block_offset::TAIL + 2]
            .copy_from_slice(&self.voice.to_be_bytes());
        block
    }

    /// The line a block holds.
    pub fn decode(block: &[u8; BLOCK_SIZE]) -> Self {
        DelayedLine {
            marker: get_u32(block, block_offset::WORD_0),
            text: get_u32(block, block_offset::WORD_1),
            options: get_u32(block, block_offset::WORD_2),
            position: get_vec3(block, block_offset::POSITION),
            voice: i16::from_be_bytes([block[block_offset::TAIL], block[block_offset::TAIL + 1]]),
        }
    }
}

// ----------------------------------------------------- the delayed actions' callbacks

/// The queued music start (`func_800C9974`): the two words pass to the
/// start of the track (`func_800FC63C`) as its track and volume.
#[doc(alias = "func_800C9974")]
pub fn start_music_now<W: MusicWorld>(world: &mut W, track: u32, volume: u32) {
    world.start_track_at(track as i32, volume as i32);
}

/// The queued music fade (`func_800C9994`): the three words pass to the
/// fade (`func_800FCAE0`) as its track, volume and step.
#[doc(alias = "func_800C9994")]
pub fn fade_music_now<W: MusicWorld>(world: &mut W, track: u32, target: u32, rate: u32) {
    world.fade_track(track as i32, target as i32, rate as i32);
}

/// The queued sound (`func_800C99B4`): the thousandths, as a signed word,
/// divided by 1000 are the value (the pitch); the third queued word is the
/// volume (see the module doc).
#[doc(alias = "func_800C99B4")]
pub fn play_sound_now<W: SoundWorld>(world: &mut W, sound: u32, thousandths: u32, volume: u32) {
    let value = (thousandths as i32) as f32 / 1000.0;
    world.play_sound_with_value(sound as i32, value, volume as i32);
}

/// The queued positional sound (`func_800C99F0`): the block's words and
/// position go to the positional sound (`func_800C4244`).
#[doc(alias = "func_800C99F0")]
pub fn play_positional_sound_now<W: SoundWorld>(world: &mut W, block: &[u8; BLOCK_SIZE]) {
    let sound = DelayedSound::decode(block);
    world.play_positional_sound(
        sound.sound as i32,
        sound.pitch,
        sound.volume as i32,
        &sound.position,
        sound.near,
        sound.far,
    );
}

/// The queued line (`func_800C9A38`): said at the block's position, or at
/// none when that is the zero vector.
#[doc(alias = "func_800C9A38")]
pub fn say_now<W: TalkWorld>(world: &mut W, block: &[u8; BLOCK_SIZE]) {
    let line = DelayedLine::decode(block);
    let position = if vec3::is_zero(&line.position) {
        None
    } else {
        Some(&line.position)
    };
    world.say(
        line.marker,
        line.text,
        line.options,
        position,
        i32::from(line.voice),
    );
}

/// The queued player control (`func_800C9AB0`): the main player's control
/// lock, or the main camera back to the player; a word that is no
/// [`PlayerControl`] does nothing. The original has no `return`; no caller
/// reads a value.
#[doc(alias = "func_800C9AB0")]
pub fn set_player_control_now<W: PlayerWorld + CameraWorld>(world: &mut W, control: u32) {
    match PlayerControl::from_word(control) {
        Some(PlayerControl::Lock(lock)) => {
            world.set_main_player_control_lock(ControlLock(lock as u8))
        }
        Some(PlayerControl::ResetCamera) => world.reset_main_camera(),
        None => {}
    }
}

/// The queued message 0x22 (`func_800C9B30`): sent if the marker is in use
/// and still has the queued id (a slot reused by another marker fails the id
/// test).
///
/// # Panics
///
/// If the marker word is no index of a marker (only [`send_message_later`]
/// queues one).
#[doc(alias = "func_800C9B30")]
pub fn send_message_now<W: FrameworkWorld + MarkerQuery>(
    world: &mut W,
    marker: u32,
    id: u32,
    argument: u32,
) {
    let marker = MarkerId(
        u8::try_from(marker).expect("cutscene: a queued marker word is the index of a marker"),
    );
    if world.marker_alive(marker) && id == world.marker_id(marker) as u32 {
        world.send_message(marker, DELAYED_MESSAGE, argument as i32);
    }
}

/// The queue's adapter for `func_800A54F8`: the main camera's fix at a
/// place. The original queues that function itself.
pub fn fix_camera_now<W: CameraWorld>(world: &mut W, place: u32) {
    world.fix_main_camera(place as i32);
}

/// The queue's adapter for `func_800A5524`: the main camera's release.
pub fn release_camera_now<W: CameraWorld>(world: &mut W) {
    world.release_main_camera();
}

// ----------------------------------------------------- the schedulers

/// Queues a sound (`func_800C9BB4`): the value in thousandths, truncated
/// (a value whose thousandths do not fit an `int` stops the game: the port
/// panics, R-4.5b), then [`play_sound_now`] with the sound, the thousandths
/// and the volume word.
#[doc(alias = "func_800C9BB4")]
pub fn play_sound_later<W: EngineWorld + SoundWorld>(
    world: &mut W,
    delay: f32,
    sound: i32,
    value: f32,
    extra: i32,
) {
    let thousandths = truncate_to_i32(value * 1000.0);
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::ThreeArgs(
            play_sound_now::<W>,
            [sound as u32, thousandths as u32, extra as u32],
        ),
    );
}

/// Queues a music start (`func_800C9C04`).
#[doc(alias = "func_800C9C04")]
pub fn start_music_later<W: EngineWorld + MusicWorld>(
    world: &mut W,
    delay: f32,
    track: i32,
    volume: i32,
) {
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::TwoArgs(start_music_now::<W>, [track as u32, volume as u32]),
    );
}

/// Queues a music fade (`func_800C9C34`).
#[doc(alias = "func_800C9C34")]
pub fn fade_music_later<W: EngineWorld + MusicWorld>(
    world: &mut W,
    delay: f32,
    track: i32,
    target: i32,
    rate: i32,
) {
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::ThreeArgs(
            fade_music_now::<W>,
            [track as u32, target as u32, rate as u32],
        ),
    );
}

/// Queues a positional sound with its block (`func_800C9C70`).
#[doc(alias = "func_800C9C70")]
pub fn play_positional_sound_later<W: EngineWorld + SoundWorld>(
    world: &mut W,
    delay: f32,
    sound: DelayedSound,
) {
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::Block(play_positional_sound_now::<W>, sound.encode()),
    );
}

/// Queues a line with its block (`func_800C9CD0`); the line's position is the
/// zero vector for none.
#[doc(alias = "func_800C9CD0")]
pub fn say_later<W: EngineWorld + TalkWorld>(world: &mut W, delay: f32, line: DelayedLine) {
    world
        .timed_calls_mut()
        .schedule(delay, TimedCall::Block(say_now::<W>, line.encode()));
}

/// Queues a player control (`func_800C9D38`). No caller in the game (decomp
/// `dd255b2`); the original has no `return` that anyone reads.
#[doc(alias = "func_800C9D38")]
pub fn set_player_control_later<W: EngineWorld + PlayerWorld + CameraWorld>(
    world: &mut W,
    delay: f32,
    control: u32,
) {
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::OneArg(set_player_control_now::<W>, control),
    );
}

/// Queues the main camera's fix at a place (`func_800C9D60`). No caller in
/// the game (decomp `dd255b2`).
#[doc(alias = "func_800C9D60")]
pub fn fix_camera_later<W: EngineWorld + CameraWorld>(world: &mut W, delay: f32, place: i32) {
    world
        .timed_calls_mut()
        .schedule(delay, TimedCall::OneArg(fix_camera_now::<W>, place as u32));
}

/// Queues the main camera's release (`func_800C9D88`). No caller in the game
/// (decomp `dd255b2`).
#[doc(alias = "func_800C9D88")]
pub fn release_camera_later<W: EngineWorld + CameraWorld>(world: &mut W, delay: f32) {
    world
        .timed_calls_mut()
        .schedule(delay, TimedCall::NoArgs(release_camera_now::<W>));
}

/// Queues the message 0x22 to a marker with the marker's current id
/// (`func_800C9F48`).
#[doc(alias = "func_800C9F48")]
pub fn send_message_later<W: EngineWorld + FrameworkWorld + MarkerQuery>(
    world: &mut W,
    delay: f32,
    marker: MarkerId,
    argument: i32,
) {
    let id = world.marker_id(marker) as u32;
    world.timed_calls_mut().schedule(
        delay,
        TimedCall::ThreeArgs(
            send_message_now::<W>,
            [u32::from(marker.0), id, argument as u32],
        ),
    );
}

// ----------------------------------------------------- players under cutscene control

/// Unparks `member`, then returns the cutscene to the parked follower's
/// map in mode 1: the follower is the party's follower transformation; the
/// cutscene gets its map, the follower is marked controlled, and the theme
/// hold is suppressed (the leaf's word 1). The original is declared without
/// parameters: the member its caller passes in the argument register goes to
/// the unpark (`func_800F8E78`) unchanged, which is what `member` is (\[D\]).
/// No `return` is read.
#[doc(alias = "func_800D9240")]
pub fn return_to_parked_member<W: PlayerWorld + PartyWorld + CutsceneWorld>(
    world: &mut W,
    member: i32,
) {
    world.unpark_member(TransformationId(member as u8));
    let follower = world.follower_transformation();
    let map = world.parked_map(follower);
    world.set_cutscene_return_map(MapId(map as u16));
    world.set_member_controlled(follower, 1);
    world.suppress_theme_hold(true);
}

/// Parks every player slot that is in use, in slot order
/// (`func_800D9290`). The slot count is asked again after every slot, as the
/// original does.
#[doc(alias = "func_800D9290")]
pub fn park_all_players<W: PlayerWorld + PartyWorld>(world: &mut W) {
    let mut slot = 0;
    while slot < world.slot_count() {
        if world.slot_in_use(PlayerSlot(slot)) {
            world.park_member(PlayerSlot(slot));
        }
        slot += 1;
    }
}

/// Sends every player slot that is in use, in slot order, the cutscene's
/// interrupt with `interrupt` (the state the cutscene forces) as its word
/// (`func_800D9330`, which calls `func_800F78C8`). The slot count is asked
/// again after every slot.
#[doc(alias = "func_800D9330")]
pub fn interrupt_all_players<W: PlayerWorld + PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: u32,
) {
    let mut slot = 0;
    while slot < world.slot_count() {
        if world.slot_in_use(PlayerSlot(slot)) {
            world.send_interrupt_with_word(
                PlayerSlot(slot),
                InterruptId(CUTSCENE_INTERRUPT as i32),
                interrupt as i32,
            );
        }
        slot += 1;
    }
}

/// The director's hook: empty (`func_800D92EC`). Kept as an entry point.
#[doc(alias = "func_800D92EC")]
pub fn cutscene_hook() {}

/// Unparks the controlled member, if that one is parked (`func_800D92F4`).
#[doc(alias = "func_800D92F4")]
pub fn unpark_controlled_member<W: PlayerWorld + PartyWorld>(world: &mut W) {
    let member = world.controlled_member();
    if world.member_is_parked(member) {
        world.unpark_member(member);
    }
}

/// Whether a cutscene runs: the progress flag of the cutscene storage
/// (`func_800DB9B0`).
#[doc(alias = "func_800DB9B0")]
pub fn in_cutscene<W: ProgressWorld>(world: &mut W) -> bool {
    world.progress_flag(GameFlag::CUTSCENE_STORAGE_ACTIVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound() -> DelayedSound {
        DelayedSound {
            sound: 0x1234_5678,
            pitch: 1.5,
            volume: 0x7FFF,
            position: Vec3 {
                x: 1.0,
                y: -2.0,
                z: 3.5,
            },
            near: 250.0,
            far: 5400.0,
        }
    }

    fn line() -> DelayedLine {
        DelayedLine {
            marker: 0xDEAD_BEEF,
            text: 0x129E,
            options: 0x10,
            position: Vec3 {
                x: -1.0,
                y: 2.0,
                z: 0.25,
            },
            voice: -3,
        }
    }

    #[test]
    fn the_sound_block_round_trips_and_has_the_originals_layout() {
        let block = sound().encode();
        assert_eq!(DelayedSound::decode(&block), sound());
        assert_eq!(block[0..4], [0x12, 0x34, 0x56, 0x78]);
        assert_eq!(block[4..8], 1.5f32.to_be_bytes());
        assert_eq!(block[8..12], [0, 0, 0x7F, 0xFF]);
        assert_eq!(block[12..16], 1.0f32.to_be_bytes());
        assert_eq!(block[16..20], (-2.0f32).to_be_bytes());
        assert_eq!(block[20..24], 3.5f32.to_be_bytes());
        assert_eq!(block[24..28], 250.0f32.to_be_bytes());
        assert_eq!(block[28..32], 5400.0f32.to_be_bytes());
        assert!(block[32..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn the_line_block_round_trips_and_has_the_originals_layout() {
        let block = line().encode();
        assert_eq!(DelayedLine::decode(&block), line());
        assert_eq!(block[0..4], [0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(block[4..8], [0, 0, 0x12, 0x9E]);
        assert_eq!(block[8..12], [0, 0, 0, 0x10]);
        assert_eq!(block[12..16], (-1.0f32).to_be_bytes());
        assert_eq!(block[16..20], 2.0f32.to_be_bytes());
        assert_eq!(block[20..24], 0.25f32.to_be_bytes());
        assert_eq!(block[24..26], [0xFF, 0xFD]);
        assert!(block[26..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn a_nan_position_survives_the_block() {
        let mut sound = sound();
        sound.position.y = f32::from_bits(0x7FC0_1234);
        let back = DelayedSound::decode(&sound.encode());
        assert_eq!(back.position.y.to_bits(), 0x7FC0_1234);
    }

    #[test]
    fn the_control_words_map_as_the_switch_does() {
        assert_eq!(PlayerControl::from_word(0), Some(PlayerControl::Lock(0)));
        assert_eq!(PlayerControl::from_word(1), Some(PlayerControl::Lock(1)));
        assert_eq!(PlayerControl::from_word(2), Some(PlayerControl::Lock(3)));
        assert_eq!(PlayerControl::from_word(3), Some(PlayerControl::Lock(2)));
        assert_eq!(
            PlayerControl::from_word(5),
            Some(PlayerControl::ResetCamera)
        );
        for word in [4, 6, 7, 0x8000_0000, u32::MAX] {
            assert_eq!(PlayerControl::from_word(word), None, "word {word:#x}");
        }
    }

    #[test]
    fn a_control_word_comes_back_from_its_action() {
        for word in [0, 1, 2, 3, 5] {
            let control = PlayerControl::from_word(word).unwrap();
            assert_eq!(control.word(), word);
        }
    }

    #[test]
    #[should_panic(expected = "cutscene: no control word stands for the lock 4")]
    fn a_lock_without_a_word_panics() {
        PlayerControl::Lock(4).word();
    }

    #[test]
    fn the_hook_does_nothing() {
        cutscene_hook();
    }

    // -- a world with the marker calls of the delayed message

    use crate::actors::framework::array::ActorIndex;
    use crate::actors::framework::world::{AssetRef, VertexBufferRef};

    /// A world with one marker: whether it is in use, its id, and a log.
    struct MarkerWorld {
        alive: bool,
        id: i32,
        log: Vec<String>,
    }

    impl FrameworkWorld for MarkerWorld {
        fn marker_alive(&mut self, marker: MarkerId) -> bool {
            self.log.push(format!("alive {}", marker.0));
            self.alive
        }
        fn send_message(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
            self.log
                .push(format!("send {} {:#x} {argument}", marker.0, message.0));
            0
        }
        fn cached_model_of(&mut self, _: MarkerId) -> Option<AssetRef> {
            unreachable!()
        }
        fn vertices_for(&mut self, _: ActorIndex, _: Option<AssetRef>) -> Option<VertexBufferRef> {
            unreachable!()
        }
        fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
            unreachable!()
        }
        fn marker_bounds(&mut self, _: MarkerId) -> (f32, Vec3) {
            unreachable!()
        }
        fn release_stale_resources(&mut self, _: bool) {
            unreachable!()
        }
        fn broadcast_message(&mut self, _: Message, _: i32) {
            unreachable!()
        }
        fn other_vertices_for(
            &mut self,
            _: ActorIndex,
            _: Option<AssetRef>,
        ) -> Option<VertexBufferRef> {
            unreachable!()
        }
        fn release_resources(&mut self, _: ActorIndex) {
            unreachable!()
        }
        fn target_points(&mut self, _: ActorIndex) -> Vec<Vec3> {
            unreachable!()
        }
        fn dispatch_contact(
            &mut self,
            _: MarkerId,
            _: Option<MarkerId>,
            _: crate::actors::framework::handlers::ContactSlot,
        ) {
            unreachable!()
        }
        fn update_world_objects(&mut self) {
            unreachable!()
        }
        fn finish_frame(&mut self) {
            unreachable!()
        }
        fn spawn_after_load(&mut self) {
            unreachable!()
        }
        fn set_spawn_after_load(&mut self, _: i32) {
            unreachable!()
        }
        fn reset_world_objects(&mut self) {
            unreachable!()
        }
        fn vertex_list_of(&mut self, _: ActorIndex) -> Option<bt_assets::model::VertexList> {
            unreachable!()
        }
        fn fill_draw_lists_with_actors(
            &mut self,
            _: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!("fill_draw_lists_with_actors is not called by cutscene")
        }
        fn model_of(
            &mut self,
            _: crate::actors::framework::markers::MarkerId,
        ) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!("model_of is not called by cutscene")
        }
        fn acquire_resources(&mut self, _: crate::actors::framework::array::ActorIndex) {
            unreachable!("acquire_resources is not called by cutscene")
        }
        fn custom_hit_bounds(
            &mut self,
            _: crate::actors::framework::array::ActorIndex,
        ) -> (f32, bt_core::math::vec3::Vec3) {
            unreachable!("custom_hit_bounds is not called by cutscene")
        }
        fn measure_model(&mut self, _: crate::actors::framework::array::ActorIndex) {
            unreachable!("measure_model is not called by cutscene")
        }
        fn draw_actor(
            &mut self,
            _: crate::actors::framework::markers::MarkerId,
            _: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!("draw_actor is not called by cutscene")
        }
    }

    impl MarkerQuery for MarkerWorld {
        fn marker_id(&self, _: MarkerId) -> i32 {
            self.id
        }
    }

    fn marker_world(alive: bool, id: i32) -> MarkerWorld {
        MarkerWorld {
            alive,
            id,
            log: Vec::new(),
        }
    }

    #[test]
    fn the_delayed_message_goes_to_a_marker_in_use_with_its_id() {
        let mut world = marker_world(true, 7);
        send_message_now(&mut world, 3, 7, 0xFFFF_FFFF);
        assert_eq!(world.log, ["alive 3", "send 3 0x22 -1"]);
    }

    #[test]
    fn the_delayed_message_is_not_sent_to_a_marker_with_another_id() {
        let mut world = marker_world(true, 7);
        send_message_now(&mut world, 3, 8, 5);
        assert_eq!(world.log, ["alive 3"]);
        // The id is compared as an unsigned word: -1 never matches.
        send_message_now(&mut world, 3, u32::MAX, 5);
        assert_eq!(world.log, ["alive 3", "alive 3"]);
    }

    #[test]
    fn the_delayed_message_is_not_sent_to_a_marker_that_is_not_in_use() {
        let mut world = marker_world(false, 7);
        send_message_now(&mut world, 3, 7, 5);
        assert_eq!(world.log, ["alive 3"]);
    }

    #[test]
    #[should_panic(expected = "cutscene: a queued marker word is the index of a marker")]
    fn a_marker_word_that_is_no_index_panics() {
        send_message_now(&mut marker_world(true, 0), 256, 0, 0);
    }
}
