//! `actors::player::states::first_person` (TU `bs/firstp.c`, overlay `bsfirstp`): the first person
//! of Banjo-Kazooie, twenty states of the class 5.
//!
//! Declared empty by wave 4d's step 4d-0 (the five submodule lines below); the plans
//! `plans/4d/s5/first_person.md` and its five unit plans fill it. Wave 4d's step K-S5 added
//! the group's shared types (T1 to T9 of the core's plan) below the submodule lines and ported
//! the core's functions the cycle calls forward: [`FirstPersonTables::profile`],
//! [`FirstPersonTables::view_data`], [`play_reaction`] and [`reset_view_state`].
//!
//! Wave 4d's unit s5/first_person, part 1, ported the session and the states that use it: the
//! session's start, frame, update and end ([`enter_first_person_session`],
//! [`update_first_person_frame`], [`update_first_person_session`], [`leave_first_person_session`]),
//! the memory's allocation, set-up and release, the character's profile and aim values, the
//! clockwork link, the dash, the idle, the walk, the fire, the heavy fire, the frozen and the hurt
//! state with their rows of four hooks, and the answer to the interrupts. The calls to other
//! owners' code that no unit's trait has are the narrow trait [`FirstPersonStateServices`]; the
//! states' bound is [`FirstPersonStatesBounds`].
//!
//! Part 2 ported the TU's other states: the death and the heavy death with the dying interrupt,
//! the raise, the raised, the begin and the lower, the drone and the lowered drone, the clockwork's
//! wait, the clockwork Kazooie and its detonation, and the rest and the locked state, each with its
//! row of hooks. The calls to the owners they hand over to (the sounds, the drone's, the rest's and
//! the clockwork Kazooie's sessions, the death trigger, the broadcast) are the narrow trait
//! [`FirstPersonRestServices`]; the bound is [`FirstPersonRestBounds`]. With part 2 every function
//! of the TU has a port.
//!
//! The memory (`func_80800000`'s 0x2A8 bytes behind `+0x188` of the player) is
//! [`FirstPersonMemory`]; it lives in the player's `state_memory`
//! ([`StateMemory::FirstPerson`]) between the session's enter and leave. The group's functions reach
//! it through [`memory`] and [`memory_mut`], which panic when the player holds no first person
//! memory (the original reads through a stale pointer: Q-4d-7, a glitch candidate).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; the memory is a field, not a
//!   pointer, so the original's pointer reads are field reads.
//! - The ROM tables (`D_8080ABF0`, `D_8080A890`, `D_8080B45C` and the units' own) are
//!   [`FirstPersonTables`], reached through the narrow trait [`FirstPersonTablesWorld`] (the
//!   plan's `StateTablesWorld` of group S1 is not on main yet). The tables hold no values in the
//!   code; the world (the loader, a test) fills them from the ROM.
//! - The character is the byte `func_800A3280` reads; the three per-character pointer tables
//!   are indexed by it directly. They hold six rows (characters 0 to 5): a character outside
//!   that range reads past the table, which the port reports with a panic (G-2; the plan's
//!   domain "1 to 6" is the assembly's 0 to 5, see the report's deviations).
//!
//! The family's bound bundle is [`FirstPersonStateBounds`] (the plan's `FirstPersonBounds`; the
//! name is taken by 4c's bundle of the first-person control).

pub mod aim;
pub mod camera;
pub mod combat;
pub mod movement;
pub mod viewmodel;

use self::aim::AimBounds;
use self::aim::CursorRequest;
use self::camera::CameraBounds;
use self::combat::{AnimationPairKind, CombatBounds, CombatServices, HitOutcome};
use self::viewmodel::{ViewModelServices, play_view_model_animation};
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::effects::sounds::{SoundsBounds, play_voice_with_volume};
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::states::memory::StateMemory;
use crate::actors::player::{
    ControlLock, ControlMask, InterruptId, InterruptReply, OptionalComponent, PlayerFlagId,
    PlayerIntentId, PlayerSlot, PlayerStateId, PlayersState, StateClass, StateHook, StateScript,
    StepTimerId,
};
use crate::actors::transformations::clockwork_kazooie::states::{
    ClockworkSessionBounds, explode_clockwork_kazooie, leave_clockwork_session,
    update_clockwork_session,
};
use crate::actors::transformations::clockwork_kazooie::stop_fuse_music;
use bt_core::math::scalar::clamp_f32;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::{AnimationController, Direction, PlaybackType};

/// The family's bound bundle (4d §4.1's form): what the group's functions call on the world.
/// The plan names it `FirstPersonBounds`; 4c's bundle of the first-person control has that
/// name. Each unit adds the services its functions need; the functions that need less than the
/// bundle (the sounds, the egg cursor's mode) take their own narrower bounds.
pub trait FirstPersonStateBounds: AnimationBounds + FirstPersonTablesWorld {}

impl<W> FirstPersonStateBounds for W where W: AnimationBounds + FirstPersonTablesWorld {}

/// Where the world keeps the family's ROM tables (T9; the plan's `StateTablesWorld` of group S1
/// owns them once it is ported, and this trait's one method moves there).
pub trait FirstPersonTablesWorld {
    /// The tables of the first person.
    fn first_person_tables(&self) -> &FirstPersonTables;
}

/// T2. The character the first person is played as (`func_800A3280`, the index of every
/// per-character table) \[O2: a newtype; the memory's copy is `NONE` after the model is
/// restored\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstPersonCharacter(pub i32);

impl FirstPersonCharacter {
    /// The memory's value after `restore_player_model`.
    pub const NONE: Self = Self(-1);

    /// The row of a six-row table (`D_8080ABF0`, `D_8080A890`, `D_8080AFB4`, `D_8080AFCC`: the
    /// original indexes them by the character).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5, where the original reads past the table (G-2).
    fn row(self, table: &'static str, rows: usize) -> usize {
        usize::try_from(self.0)
            .ok()
            .filter(|&row| row < rows)
            .unwrap_or_else(|| {
                panic!(
                    "first_person: character {} is outside the {table} table of {rows} rows",
                    self.0
                )
            })
    }
}

/// T3. One trend record (0x1C bytes) of the stick and the keys.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickTrend {
    pub value: f32,     // +0x00
    pub curve: f32,     // +0x04
    pub range: f32,     // +0x08
    pub direction: i32, // +0x0C: -1, 0, 1
    pub previous: f32,  // +0x10
    pub low: f32,       // +0x14
    pub high: f32,      // +0x18
}

/// T4. The movement's mode (+0x19C) \[O2: closed, `set_movement_mode`'s four literals\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MovementMode {
    #[default]
    Plain = 0,
    Held = 1,
    Strafe = 2,
    Orbit = 3,
}

/// T5. The first person's memory (+0x188 of the player, 0x2A8 bytes; the interface's T14 with
/// the fields S5 names). A gap nobody reads or writes is an `unknown_*` field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstPersonMemory {
    pub character: FirstPersonCharacter, // +0x000
    /// +0x004: the hurt and clockwork states' phase.
    pub phase: i32,
    /// +0x008: -1 forces `apply_cursor_aim_mode`.
    pub applied_cursor_aim: i32,
    /// +0x00C: only 0 is stored (Q-4dS5-9).
    pub control_scheme: i32,
    /// +0x010: only 1 is stored.
    pub auto_pitch_enabled: i32,
    pub unknown_014: u32,
    /// +0x018: two writers, `pose_view_model` (\[0\], \[1\]) and `set_fade_strength` (all four);
    /// `view_model_placement` reads \[0\], \[1\] (Q-4dS5-10).
    pub view_offset: [f32; 4],
    /// +0x028: 0 or 1.
    pub posing: i32,
    pub expected_velocity: Vec3, // +0x02C
    pub smoothed_velocity: Vec3, // +0x038
    /// +0x044: forward, side, turn.
    pub sway: [f32; 3],
    pub follow_pitch: f32, // +0x050
    /// +0x054: phase and value of the forward bob, then of the side bob.
    pub bob: [f32; 4],
    /// +0x064: the clockwork child's slot (Q-4dS5-1, P2-120).
    pub clockwork_child: PlayerSlot,
    /// +0x068: the clockwork owner's slot (Q-4dS5-1, P2-120).
    pub clockwork_owner: PlayerSlot,
    pub tint: [i16; 3], // +0x06C
    pub tint_alpha: u8, // +0x072
    pub unknown_073: [u8; 0x19],
    /// +0x08C: the row of the fade table (0 or 1).
    pub fade_kind: i32,
    pub fade_strength: f32, // +0x090
    pub unknown_094: u32,
    pub fov_target: f32, // +0x098
    pub fov: f32,        // +0x09C
    /// +0x0A0: 0 or 1.
    pub cursor_aim: i32,
    pub saved_cursor_aim: i32, // +0x0A4
    /// +0x0A8: 0 off, 1 on, 2 suspended.
    pub cursor_state: i32,
    pub saved_cursor_state: i32, // +0x0AC
    /// +0x0B0: the toggle's step, 0 to 5.
    pub cursor_toggle: i32,
    pub cursor_blend: f32,   // +0x0B4
    pub cursor: [f32; 2],    // +0x0B8
    pub edge_push: [f32; 2], // +0x0C0
    /// +0x0C8: vertical, horizontal.
    pub cursor_angles: [f32; 2],
    pub unknown_0d0: u32,
    pub fire_pressed: i16, // +0x0D4
    pub fire_held: i16,    // +0x0D6
    pub refire_time: f32,  // +0x0D8
    pub rapid_time: f32,   // +0x0DC
    /// +0x0E0: 0 to 4.
    pub fire_state: i16,
    /// +0x0E2: 0 to 2.
    pub shot_request: i16,
    pub previous_request: i16, // +0x0E4
    pub empty_clicked: i16,    // +0x0E6
    /// +0x0E8: the egg of the shot.
    pub egg: i16,
    pub unknown_0ea: u16,
    pub hit_code: InterruptId, // +0x0EC
    pub hit_value: i32,        // +0x0F0
    pub hit_damage: i32,       // +0x0F4
    pub hit_direction: Vec3,   // +0x0F8
    /// +0x104: no store in the C (Q-4dS5-6).
    pub knockback_variant: i32,
    pub knockback_phase: i32, // +0x108
    pub knockback_time: f32,  // +0x10C
    pub lean: f32,            // +0x110
    /// +0x114: the frozen state's marker (the original tests it for 0).
    pub freeze_marker: Option<MarkerId>,
    pub stick_swap: i32, // +0x118
    /// +0x11C, +0x124: the two key axes, each value and last target.
    pub key_axes: [[f32; 2]; 2],
    /// +0x12C, +0x148, +0x164, +0x180.
    pub trends: [StickTrend; 4],
    pub movement_mode: MovementMode, // +0x19C
    pub orbit_centre: Vec3,          // +0x1A0
    pub orbit_point: Vec3,           // +0x1AC
    pub relative_velocity: Vec3,     // +0x1B8
    pub relative_speed: f32,         // +0x1C4
    pub relative_angle: f32,         // +0x1C8
    /// +0x1CC: target, rate, speed, carry.
    pub side: [f32; 4],
    /// +0x1DC: current, target, velocity.
    pub swing: [f32; 3],
    /// +0x1E8: copied from the profile.
    pub pitch_params: [f32; 8],
    pub target_pitch: f32, // +0x208
    pub pitch: f32,        // +0x20C
    /// +0x210: rate, carry.
    pub pitch_rate: [f32; 2],
    /// +0x218: 0xFF on the clockwork's entry.
    pub walk_zone: u8,
    pub walk_forward: u8, // +0x219
    pub unknown_21a: u16,
    pub walk_durations: [f32; 2],  // +0x21C
    pub walk_thresholds: [f32; 2], // +0x224
    pub unknown_22c: u32,
    /// +0x230: copied from the profile.
    pub turn_params: [f32; 6],
    /// +0x248: 0 to 2.
    pub yaw_mode: i16,
    pub unknown_24a: u16,
    /// +0x24C: rate, carry.
    pub yaw_rate: [f32; 2],
    /// +0x254 to +0x2A7.
    pub auto_pitch: AutoPitch,
}

/// T6. The automatic pitch's block (+0x254 to +0x2A7 of the memory).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AutoPitch {
    /// +0x254: -1, 0 or 1.
    pub state: i32,
    pub latch: i32,        // +0x258
    pub target: f32,       // +0x25C
    pub counter: i32,      // +0x260
    pub previous_hit: i32, // +0x264
    pub hit: i32,          // +0x268
    /// +0x26C: 0 to 3.
    pub near_class: i32,
    pub slope_pitch: f32,   // +0x270
    pub probe: Vec3,        // +0x274
    pub probe_end: Vec3,    // +0x280
    pub probe_normal: Vec3, // +0x28C
    pub ahead_pitch: f32,   // +0x298
    pub distance: f32,      // +0x29C
    pub distance_step: f32, // +0x2A0
    /// +0x2A4: 0 to 3.
    pub far_class: i32,
}

/// The ROM tables of the first person that the ported functions read (T9; D-11, R-1.10: no
/// value of them is in the code). The units that read more tables add their fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstPersonTables {
    /// `D_8080ABF0`: the profile per character (six rows of 35 words).
    pub profiles: Vec<FirstPersonProfile>,
    /// `D_8080A890`: the view model's data per character (six rows of 19 words).
    pub view_data: Vec<ViewModelData>,
    /// `D_8080B45C`: the reaction sounds per character.
    pub reactions: Vec<Vec<ReactionSound>>,
    /// The view model's own tables.
    pub view_model: viewmodel::ViewModelTables,
    /// The movement's own tables.
    pub movement: movement::MovementTables,
    /// The aim's own tables.
    pub aim: aim::AimTables,
    /// The combat's own tables.
    pub combat: combat::CombatTables,
}

/// One character's profile row (`D_8080ABF0`'s row: 35 words).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstPersonProfile {
    pub words: Vec<u32>,
}

/// One character's view model data row (`D_8080A890`'s row: 19 words).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewModelData {
    pub words: Vec<u32>,
}

/// A reaction sound of a character (`FirstPersonAnimation`: the sound, the volume that is 0
/// for an entry that is off, the pitch).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReactionSound {
    pub sound: i16,
    pub volume: i16,
    pub pitch: f32,
}

impl FirstPersonTables {
    /// The character's profile row (`func_80802458`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802458_bsfirstp")]
    pub fn profile(&self, character: FirstPersonCharacter) -> &FirstPersonProfile {
        &self.profiles[character.row("profile", self.profiles.len())]
    }

    /// The character's view model data row (`func_80802484`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802484_bsfirstp")]
    pub fn view_data(&self, character: FirstPersonCharacter) -> &ViewModelData {
        &self.view_data[character.row("view data", self.view_data.len())]
    }
}

/// The player's first person memory.
///
/// # Panics
///
/// When the player holds no first person memory (outside the session: Q-4d-7).
pub fn memory<W: PlayersState>(world: &W, player: PlayerSlot) -> &FirstPersonMemory {
    match &world.player(player).state_memory {
        Some(StateMemory::FirstPerson(memory)) => memory,
        _ => panic!("first_person: the player holds no first person memory"),
    }
}

/// The player's first person memory, to change.
///
/// # Panics
///
/// As [`memory`].
pub fn memory_mut<W: PlayersState>(world: &mut W, player: PlayerSlot) -> &mut FirstPersonMemory {
    match &mut world.player_mut(player).state_memory {
        Some(StateMemory::FirstPerson(memory)) => memory,
        _ => panic!("first_person: the player holds no first person memory"),
    }
}

/// The family's ROM tables.
pub fn tables<W: FirstPersonTablesWorld>(world: &W) -> &FirstPersonTables {
    world.first_person_tables()
}

/// The character the player is played as (`func_800A3280`).
pub fn character<W: PlayersState>(world: &W, player: PlayerSlot) -> FirstPersonCharacter {
    FirstPersonCharacter(i32::from(
        world.player(player).common.first_person_character(),
    ))
}

/// Plays the character's reaction sound `index` on the voice source; false for an entry that
/// is off (`func_80802A40`).
///
/// # Panics
///
/// For a character or an index beyond the table (G-2).
#[doc(alias = "func_80802A40_bsfirstp")]
pub fn play_reaction<W: SoundsBounds + FirstPersonTablesWorld>(
    world: &mut W,
    player: PlayerSlot,
    index: usize,
) -> bool {
    let character = character(world, player);
    let reactions = &tables(world).reactions;
    let entry = reactions[character.row("reaction", reactions.len())][index];
    if entry.volume == 0 {
        return false;
    }
    play_voice_with_volume(
        world,
        player,
        i32::from(entry.sound),
        entry.pitch,
        i32::from(entry.volume),
    );
    true
}

/// The session's reset of the view (`func_80807D70`): the script stops, the automatic pitch
/// is on, the pitch and the cursor start, the fire resets, the player casts no shadow and is
/// vulnerable. The original is `int` without a `return`; its callers ignore the value.
#[doc(alias = "func_80807D70_bsfirstp")]
pub fn reset_view_state<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    viewmodel::stop_view_model_script(world, player);
    aim::set_auto_pitch(world, player, 1);
    aim::reset_pitch(world, player);
    aim::request_cursor(world, player, aim::CursorRequest::Start);
    combat::reset_fire(world, player);
    let block = world.player_mut(player);
    block.common.set_casts_shadow(0);
    block.init_invulnerability();
}

// ==================================================================== the family's names (N1, N2)

/// The first person's class of the state table (`func_8009E77C` / `func_8009E74C` compare with it).
const FIRST_PERSON_CLASS: StateClass = StateClass::FIRST_PERSON;

/// N1: the first person's states (`FIRST_PERSON_*`; the plan's proposal, P1-04).
pub mod states {
    use crate::actors::player::PlayerStateId;

    /// 0xCA: the idle (`FIRST_PERSON_IDLE`).
    pub const IDLE: PlayerStateId = PlayerStateId(0xCA);
    /// 0xC8: the raise (`FIRST_PERSON_RAISE`).
    pub const RAISE: PlayerStateId = PlayerStateId(0xC8);
    /// 0xC9: the lower (`FIRST_PERSON_LOWER`).
    pub const LOWER: PlayerStateId = PlayerStateId(0xC9);
    /// 0xCC: the begin (`FIRST_PERSON_BEGIN`).
    pub const BEGIN: PlayerStateId = PlayerStateId(0xCC);
    /// 0xD1: the walk (`FIRST_PERSON_WALK`).
    pub const WALK: PlayerStateId = PlayerStateId(0xD1);
    /// 0xD2: the dash (`FIRST_PERSON_DASH`).
    pub const DASH: PlayerStateId = PlayerStateId(0xD2);
    /// 0xD6: the heavy fire (`FIRST_PERSON_HEAVY_FIRE`).
    pub const HEAVY_FIRE: PlayerStateId = PlayerStateId(0xD6);
    /// 0xD7: the clockwork's wait (`FIRST_PERSON_CLOCKWORK_WAIT`).
    pub const CLOCKWORK_WAIT: PlayerStateId = PlayerStateId(0xD7);
    /// 0xD8: the fire (`FIRST_PERSON_FIRE`).
    pub const FIRE: PlayerStateId = PlayerStateId(0xD8);
    /// 0xD9: the frozen (`FIRST_PERSON_FROZEN`).
    pub const FROZEN: PlayerStateId = PlayerStateId(0xD9);
    /// 0xDA: the hurt (`FIRST_PERSON_HURT`).
    pub const HURT: PlayerStateId = PlayerStateId(0xDA);
    /// 0xDB: the death (`FIRST_PERSON_DIE`).
    pub const DIE: PlayerStateId = PlayerStateId(0xDB);
    /// 0xDC: the heavy death (`FIRST_PERSON_DIE_HEAVY`).
    pub const DIE_HEAVY: PlayerStateId = PlayerStateId(0xDC);
    /// 0xCB: the raised (`FIRST_PERSON_RAISED`).
    pub const RAISED: PlayerStateId = PlayerStateId(0xCB);
    /// 0xCD: the drone (`FIRST_PERSON_DRONE`).
    pub const DRONE: PlayerStateId = PlayerStateId(0xCD);
    /// 0xCE: the lowered drone (`FIRST_PERSON_DRONE_LOWERED`).
    pub const DRONE_LOWERED: PlayerStateId = PlayerStateId(0xCE);
    /// 0xCF: the rest (`FIRST_PERSON_REST`).
    pub const REST: PlayerStateId = PlayerStateId(0xCF);
    /// 0xD0: the locked (`FIRST_PERSON_LOCKED`).
    pub const LOCKED: PlayerStateId = PlayerStateId(0xD0);
    /// 0x139: the clockwork Kazooie's first person (`FIRST_PERSON_CLOCKWORK`).
    pub const CLOCKWORK: PlayerStateId = PlayerStateId(0x139);
    /// 0xA1: the clockwork's detonation (`FIRST_PERSON_DETONATE`).
    pub const DETONATE: PlayerStateId = PlayerStateId(0xA1);
}

/// N2: the interrupts the first person answers (the plan's proposal, P1-04), with the codes it
/// shares with other families named after what they do.
mod interrupts {
    use crate::actors::player::InterruptId;

    /// 0x0F: the frozen player's thaw.
    pub const THAW: InterruptId = InterruptId(0x0F);
    /// 0x1F: a hit of the clockwork.
    pub const HIT_1F: InterruptId = InterruptId(0x1F);
    /// 0x20: a hit without a source.
    pub const HIT_PLAIN: InterruptId = InterruptId(0x20);
    /// 0x21: a hit.
    pub const HIT_21: InterruptId = InterruptId(0x21);
    /// 0x24: a push.
    pub const PUSH_24: InterruptId = InterruptId(0x24);
    /// 0x45: the fall.
    pub const FALL: InterruptId = InterruptId(0x45);
    /// 0x47: an egg hits the player.
    pub const EGG_HIT: InterruptId = InterruptId(0x47);
    /// 0x4C: the pair splits while in the first person.
    pub const SPLIT: InterruptId = InterruptId(0x4C);
    /// 0x4E: a hit with a value, a code and a point.
    pub const HIT_4E: InterruptId = InterruptId(0x4E);
    /// 0x4F: the link of the clockwork ended (`LINK_ENDED`).
    pub const LINK_ENDED: InterruptId = InterruptId(0x4F);
    /// 0x51: a hit at the previous position.
    pub const HIT_51: InterruptId = InterruptId(0x51);
    /// 0x5F: unlimited eggs.
    pub const UNLIMITED_AMMO: InterruptId = InterruptId(0x5F);
    /// 0x61: the first person starts, by the word.
    pub const START: InterruptId = InterruptId(0x61);
    /// 0x62: the view is wanted.
    pub const VIEW_WANTED: InterruptId = InterruptId(0x62);
    /// 0x63: the view is let go.
    pub const VIEW_RELEASED: InterruptId = InterruptId(0x63);
    /// 0x64: the dialog's view (`VIEW_DIALOG`).
    pub const VIEW_DIALOG: InterruptId = InterruptId(0x64);
    /// 0x6D: another player touches this one (`TOUCHED_BY_PLAYER`).
    pub const TOUCHED_BY_PLAYER: InterruptId = InterruptId(0x6D);
    /// 0x72: the dash is blocked (`DASH_BLOCKED`).
    pub const DASH_BLOCKED: InterruptId = InterruptId(0x72);
    /// 0x7D: ammunition is picked up in a deathmatch (`AMMO_PICKUP`).
    pub const AMMO_PICKUP: InterruptId = InterruptId(0x7D);
    /// 0x83: the dying player is revived (`REVIVE`).
    pub const REVIVE: InterruptId = InterruptId(0x83);
    /// 0x8E: the clockwork is launched (`CLOCKWORK_LAUNCH`).
    pub const CLOCKWORK_LAUNCH: InterruptId = InterruptId(0x8E);
    /// 0x73: the view is forced (`FORCE_FIRST_PERSON_VIEW`).
    pub const FORCE_VIEW: InterruptId = InterruptId(0x73);
    /// 0x99: the camera is applied again (`REAPPLY_FIRST_PERSON_CAMERA`).
    pub const REAPPLY_CAMERA: InterruptId = InterruptId(0x99);
}

/// The message to the actors around a point that a call-out sends (`CALL_OUT`, 0x6F).
const CALL_OUT: Message = Message(0x6F);
/// The message that releases a frozen player's egg (`FREEZE_RELEASE`, 4).
const FREEZE_RELEASE: Message = Message(4);

/// The first person's `StateTraits`-free decisions use these numbers of the original: the key of
/// the call-out (`bakey_pressed(player, 8)`), the dash (`bakey_pressed(player, 9)`) and the dash's
/// ability.
const CALL_OUT_KEY: i32 = 8;
const DASH_KEY: i32 = 9;
const DASH_ABILITY: i32 = 0x1A;
/// The egg option the session sets (`func_800947EC(player, 8, ..)`).
const SESSION_EGG_OPTION: EggOptions = EggOptions::SHOW_COUNT;
/// The map option that lets the multiplayer choose the character (`func_800EA068(0x4000)`).
const CHARACTER_MAP_OPTION: i32 = 0x4000;
/// The optional component of the blaster (`func_8009ADF0(player, 0xB, ..)`).
const BLASTER_COMPONENT: OptionalComponent = OptionalComponent::FirstPersonDraw;
/// The input intent that the session switches off (`bainput_enable(player, 3, ..)`).
const SESSION_INTENT: PlayerIntentId = PlayerIntentId(3);
/// The flag the dash keeps set while its hit sphere is active (`baflag_set(player, 0x3B)`).
const DASH_FLAG: PlayerFlagId = PlayerFlagId(0x3B);
/// The step timer of the frozen state (`_batimer_set(player, 0, ..)`).
const STATE_TIMER: StepTimerId = StepTimerId(0);

/// What the first person's states ask of other owners' code besides the services of the five
/// units: one method per original callee (the verification adapter answers each by a stub at the
/// callee's address). A narrow trait of this group (note 12); the player's own blocks are used
/// directly.
pub trait FirstPersonStateServices {
    /// `func_8009E77C`. Whether the state before the current one is of a class.
    fn previous_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_8009E74C`. Whether the state the player changes to is of a class.
    fn next_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `bs_setState`. Nothing for `NONE`; else the change of state.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `bastatemem_entrypoint_1`. Lets go of the player's state memory (the block goes back to
    /// the heap; the verification's adapter frees the served block after the memory's last
    /// state is read).
    fn release_memory(&mut self, player: PlayerSlot);
    /// `_gcstatusDll_entrypoint_13`. The character the match gave a player (wave 5).
    fn match_character(&mut self, slot: i32) -> i32;
    /// `_gcstatusDll_entrypoint_3`. Sets a player's status in the match (wave 5).
    fn set_match_status(&mut self, slot: i32, status: i32);
    /// `_bafpctrl_entrypoint_14`. Sets the mode of the first-person control.
    fn set_first_person_control(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800F7B9C`. Delivers an interrupt to the current state of a player.
    fn send_interrupt_to(&mut self, slot: i32, interrupt: InterruptId);
    /// `_baeggsetup_entrypoint_7` and `_chbaddiesetup_entrypoint_1`. Queues a deferred call of a
    /// hook with the player's slot.
    fn defer_call(&mut self, player: PlayerSlot, hook: DeferredHook<Self>)
    where
        Self: Sized;
    /// `func_800C6E38`. Whether an ability is learned.
    fn ability_learned(&mut self, ability: i32) -> bool;
    /// `func_801013A8`. Sends a message to the actors around a point.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    /// `func_8010114C`. Sends a message to the actor of a marker.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_800F5A00`. Where the player of a slot is.
    fn position_of_slot(&mut self, slot: i32) -> Vec3;
    /// `_baduo_entrypoint_14`. Splits the pair off while the first person is open.
    fn split_off_in_first_person(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_8009E5A4`. Sets the bone of a hit sphere.
    fn set_sphere_bone(&mut self, player: PlayerSlot, sphere: i32, bone: i32);
    /// `func_8008DF8C`. Whether the player is about to land within a height.
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `player_isStable`. Whether the player stands firm.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `_suegg_entrypoint_6`. What an egg's marker carries: its value, its position and its kind.
    fn egg_impact(&mut self, marker: Option<MarkerId>) -> EggImpact;
    /// `_gcegg_entrypoint_7`. The damage mode of an egg kind.
    fn egg_hit_mode(&mut self, kind: i32) -> i32;
    /// `_sueggmisc_entrypoint_2`. The sparkle an egg leaves at a point.
    fn egg_sparkle(&mut self, position: &Vec3, kind: i32);
}

/// What an egg's marker carries (`_suegg_entrypoint_6`: the value is returned, the position and
/// the kind are written through pointers).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EggImpact {
    pub value: i32,
    pub position: Vec3,
    pub kind: i32,
}

/// The first person's states' bound: the five units' bounds and the services above.
pub trait FirstPersonStatesBounds:
    CombatBounds + AimBounds + CameraBounds + FirstPersonStateServices + MovementDataAccess
{
}

impl<W> FirstPersonStatesBounds for W where
    W: CombatBounds + AimBounds + CameraBounds + FirstPersonStateServices + MovementDataAccess
{
}

// ==================================================================== the memory (C1)

/// Allocates the first person's memory, zeroed (`func_80800000`: `_bastatemem_entrypoint_0` with
/// the size 0x2A8 and a clearing of the block; the original returns the block).
#[doc(alias = "func_80800000_bsfirstp")]
pub fn allocate_memory<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .hold_state_memory(StateMemory::FirstPerson(Box::default()));
}

/// Lets go of the first person's memory (`func_80800040`).
#[doc(alias = "func_80800040_bsfirstp")]
pub fn free_memory<W: FirstPersonStateBounds + FirstPersonStateServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    world.release_memory(player);
}

/// Three values of the character's profile (`bsfirstp_entrypoint_6`): the words 5, 6 and 7 as
/// floats, the first times 0.67 outside multiplayer.
///
/// # Panics
///
/// For a character outside the table (G-2).
#[doc(alias = "bsfirstp_entrypoint_6")]
pub fn first_person_profile_values<W: FirstPersonStateBounds + ViewModelServices>(
    world: &mut W,
    player: PlayerSlot,
) -> (f32, f32, f32) {
    let row = tables(world).profile(character(world, player));
    let (first, second, third) = (
        f32::from_bits(row.words[5]),
        f32::from_bits(row.words[6]),
        f32::from_bits(row.words[7]),
    );
    if ViewModelServices::multiplayer_game(world) {
        (first, second, third)
    } else {
        (first * 0.67, second, third)
    }
}

/// Two values of the character's profile (`bsfirstp_entrypoint_7`): the words 3 and 4.
///
/// # Panics
///
/// For a character outside the table (G-2).
#[doc(alias = "bsfirstp_entrypoint_7")]
pub fn first_person_aim_values<W: FirstPersonStateBounds>(
    world: &W,
    player: PlayerSlot,
) -> (f32, f32) {
    let row = tables(world).profile(character(world, player));
    (f32::from_bits(row.words[3]), f32::from_bits(row.words[4]))
}

/// The empty body of the session's set-up (`func_80802BD8`).
#[doc(alias = "func_80802BD8_bsfirstp")]
pub fn set_up_nothing<W: PlayersState>(_world: &mut W, _player: PlayerSlot) {}

/// The empty body of the session's update (`func_80802BE0`).
#[doc(alias = "func_80802BE0_bsfirstp")]
pub fn update_nothing<W: PlayersState>(_world: &mut W, _player: PlayerSlot) {}

// ==================================================================== the session (C2)

/// Fills the fresh memory (`func_80807AF8`): the character (the match's in a multiplayer map that
/// lets the players choose, 1 else; in a multiplayer map without that option the player's status
/// becomes 1), the applied cursor aim and the two clockwork slots at -1, the physics
/// stopped, the modes set (`func_8009FFD8(player, 1, 0, 0, 0x10)`) and the intent 3 switched off.
#[doc(alias = "func_80807AF8_bsfirstp")]
pub fn init_memory<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut character = 1;
    if ViewModelServices::multiplayer_game(world) {
        if world.map_has_option(CHARACTER_MAP_OPTION) {
            character = world.match_character(player.0);
        } else {
            world.set_match_status(player.0, 1);
        }
    }
    world
        .player_mut(player)
        .common
        .set_first_person_character(character);
    let memory = memory_mut(world, player);
    memory.character = FirstPersonCharacter(character);
    memory.applied_cursor_aim = -1;
    memory.clockwork_child = PlayerSlot::NONE;
    memory.clockwork_owner = PlayerSlot::NONE;
    world.player_mut(player).physics.stop_horizontal();
    world.set_modes(player, 1, 0, 0, 0x10);
    world
        .player_mut(player)
        .action_input
        .enable(SESSION_INTENT, false);
}

/// The session's start (`func_80807BB8`), unless the state before is of the first person's class:
/// the memory, the abilities' egg option, the cursor, the movement, the look-ahead, the pitch, the
/// turn, the hit spheres, the trends, the fire, the blaster component, the control and the view
/// model, in the original's order.
#[doc(alias = "func_80807BB8_bsfirstp")]
pub fn enter_first_person_session<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.previous_is(player, FIRST_PERSON_CLASS) {
        return;
    }
    allocate_memory(world, player);
    init_memory(world, player);
    world
        .player_mut(player)
        .egg_selection
        .set_option(SESSION_EGG_OPTION, true);
    let memory = memory_mut(world, player);
    memory.control_scheme = 0;
    memory.auto_pitch_enabled = 1;
    aim::enter_cursor(world, player);
    movement::stop_movement(world, player);
    aim::reset_look_ahead(world, player);
    aim::init_pitch(world, player);
    movement::init_turn(world, player);
    combat::install_hit_spheres(world, player);
    aim::reset_trends(world, player);
    set_up_nothing(world, player);
    combat::reset_fire(world, player);
    set_blaster_component(world, player, true);
    world.set_first_person_control(player, 1);
    viewmodel::reset_view_model_motion(world, player);
    viewmodel::init_tint(world, player);
}

/// The session's end (`func_80807C8C`), unless the state after is of the first person's class:
/// the link's end is told to the clockwork's owner, then the model, the cursor, the physics, the
/// intent, the egg option, the blaster component, the hit spheres, the look and the tint go back,
/// and the memory is let go.
#[doc(alias = "func_80807C8C_bsfirstp")]
pub fn leave_first_person_session<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.next_is(player, FIRST_PERSON_CLASS) {
        return;
    }
    let owner = memory(world, player).clockwork_owner;
    if owner.0 >= 0 {
        world.send_interrupt_to(owner.0, interrupts::LINK_ENDED);
        memory_mut(world, player).clockwork_owner = PlayerSlot::NONE;
    }
    viewmodel::restore_player_model(world, player);
    aim::leave_cursor(world, player);
    movement::reset_physics(world, player);
    world
        .player_mut(player)
        .action_input
        .enable(SESSION_INTENT, true);
    world
        .player_mut(player)
        .egg_selection
        .set_option(SESSION_EGG_OPTION, false);
    set_blaster_component(world, player, false);
    combat::remove_hit_spheres(world, player);
    camera::close_look(world, player);
    viewmodel::disable_tint(world, player);
    free_memory(world, player);
}

/// The session's update (`func_80807D48`): the empty update, then the tint.
#[doc(alias = "func_80807D48_bsfirstp")]
pub fn update_first_person_session<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_nothing(world, player);
    viewmodel::update_tint(world, player);
}

/// Enters the view through the interrupt's path and goes to the idle (`func_80807F5C`): the
/// interrupt flag is set, the view model switches, the look is forced and the state is the idle.
#[doc(alias = "func_80807F5C_bsfirstp")]
pub fn enter_view_and_idle<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    ViewModelServices::set_first_person_by_interrupt(world, player, 1);
    viewmodel::switch_view_model(world, player);
    camera::force_look(world, player);
    world.set_state(player, states::IDLE);
}

/// One frame of the family's common update (`func_80808E78`): the trends, the camera, the cursor,
/// its aim mode, the automatic pitch, the pitch, the turn, the view model's motion, the call-out
/// and the fire.
#[doc(alias = "func_80808E78_bsfirstp")]
pub fn update_first_person_frame<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let scheme = memory(world, player).control_scheme;
    aim::update_trends(world, player, scheme);
    camera::update_camera(world, player);
    aim::update_cursor(world, player);
    aim::apply_cursor_aim_mode(world, player);
    aim::update_auto_pitch(world, player);
    aim::update_pitch(world, player);
    aim::update_yaw(world, player);
    viewmodel::update_view_model_motion(world, player);
    call_out(world, player);
    combat::update_fire(world, player);
}

/// The call-out (`func_80808EF0`): the key sends the message 0x6F with the player's slot to the
/// actors around the player.
#[doc(alias = "func_80808EF0_bsfirstp")]
pub fn call_out<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.button_pressed(player, CALL_OUT_KEY) {
        let position = world.player(player).position.get();
        world.send_message_around(&position, CALL_OUT, player.0);
    }
}

/// Switches the blaster component on or off (`func_80809C90`, `func_80809CB4`).
#[doc(alias = "func_80809C90_bsfirstp")]
#[doc(alias = "func_80809CB4_bsfirstp")]
pub fn set_blaster_component<W: PlayersState>(world: &mut W, player: PlayerSlot, on: bool) {
    world
        .player_mut(player)
        .switches
        .set(BLASTER_COMPONENT, u32::from(on));
}

// ==================================================================== the exits (C4)

/// The exit of the states that only close the session (`func_80803320`, `func_80808A8C`,
/// `func_80809384`).
#[doc(alias = "func_80803320_bsfirstp")]
#[doc(alias = "func_80808A8C_bsfirstp")]
#[doc(alias = "func_80809384_bsfirstp")]
#[doc(alias = "func_80804B84_bsfirstp")]
#[doc(alias = "func_80804D80_bsfirstp")]
#[doc(alias = "func_80804EB4_bsfirstp")]
#[doc(alias = "func_80804FB4_bsfirstp")]
pub fn plain_exit<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    leave_first_person_session(world, player);
}

/// The exit of the states that end a knockback (`func_80803F6C`): the knockback ends, then the
/// session closes.
#[doc(alias = "func_80803F6C_bsfirstp")]
#[doc(alias = "func_80804210_bsfirstp")]
#[doc(alias = "func_8080436C_bsfirstp")]
pub fn knockback_exit<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    combat::end_knockback(world, player);
    leave_first_person_session(world, player);
}

// ==================================================================== link (C14)

/// Links a player and its clockwork Kazooie (`bsfirstp_entrypoint_28`): this player's
/// `clockwork_child` is the other, the other's `clockwork_owner` is this player (both memories).
///
/// # Panics
///
/// When a player holds no first person memory.
#[doc(alias = "bsfirstp_entrypoint_28")]
pub fn link_clockwork<W: PlayersState>(world: &mut W, player: PlayerSlot, other: PlayerSlot) {
    memory_mut(world, player).clockwork_child = other;
    memory_mut(world, other).clockwork_owner = player;
}

// ==================================================================== the states' hooks

/// A state's hook table row (the table of four function addresses in the TU's data, as a
/// `match` over the script: R-hook; the order of the original's row is exit, enter, update,
/// interrupt).
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    })
}

// -------------------------------------------------------------------- heavy fire 0xD6 (C5)

/// The heavy fire's row (`bsfirstp_entrypoint_8`).
#[doc(alias = "bsfirstp_entrypoint_8")]
pub fn heavy_fire_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        heavy_fire_exit::<W>,
        heavy_fire_enter::<W>,
        heavy_fire_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// The heavy fire's enter (`func_80803134`): the session, the cursor's aim mode, the phase 0, the
/// pair's first animation on the view model and its second on the body, the egg's deferred spawn,
/// the fire state 3 and the face's first-person part.
#[doc(alias = "func_80803134_bsfirstp")]
pub fn heavy_fire_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    aim::apply_cursor_aim_mode(world, player);
    set_phase_word(world, player, 0);
    play_pair(world, player, AnimationPairKind::HeavyFire);
    world.defer_call(player, combat::fire_egg::<W>);
    memory_mut(world, player).fire_state = 3;
    world.player_mut(player).appearance.set_first_person_part(1);
}

/// The heavy fire's exit (`func_808031D0`): no fire state, no first-person part, the session's
/// end.
#[doc(alias = "func_808031D0_bsfirstp")]
pub fn heavy_fire_exit<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).fire_state = 0;
    world.player_mut(player).appearance.set_first_person_part(0);
    leave_first_person_session(world, player);
}

/// The heavy fire's update (`func_80803204`): the frame; phase 0 waits for the arms' animation to
/// pass 0.6 and then clears the fire state; phase 1 goes to the idle when the arms have stopped.
#[doc(alias = "func_80803204_bsfirstp")]
pub fn heavy_fire_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    update_first_person_frame(world, player);
    movement::set_walk_targets(world, player, 1.0);
    match phase_word(world, player) {
        0 if arms_passed(world, player, 0.6) => {
            combat::clear_fire_state(world, player);
            set_phase_word(world, player, 1);
        }
        1 if viewmodel::view_model_animation_held(world, player) => {
            world.set_state(player, states::IDLE);
        }
        _ => {}
    }
}

// -------------------------------------------------------------------- fire 0xD8 (C6)

/// The fire's row (`bsfirstp_entrypoint_9`).
#[doc(alias = "bsfirstp_entrypoint_9")]
pub fn fire_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        fire_enter::<W>,
        fire_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// Plays the character's fire animation on the view model and queues the egg's spawn.
fn start_fire_animation<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let fire = tables(world).fire_animation(character(world, player));
    play_view_model_animation(
        world,
        player,
        i32::from(fire.animation),
        fire.duration,
        None,
        false,
        PlaybackType::Once,
    );
    world.defer_call(player, combat::fire_egg::<W>);
}

/// The fire's enter (`func_808032C0`).
#[doc(alias = "func_808032C0_bsfirstp")]
pub fn fire_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    aim::apply_cursor_aim_mode(world, player);
    start_fire_animation(world, player);
}

/// The fire's update (`func_80803340`): the frame; a new request fires again; the walk's zone
/// follows the stick; once the arms have stopped the state is the walk zone's.
#[doc(alias = "func_80803340_bsfirstp")]
pub fn fire_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_first_person_session(world, player);
    update_first_person_frame(world, player);
    movement::set_walk_targets(world, player, 1.0);
    if combat::take_fire_request(world, player).is_some() {
        start_fire_animation(world, player);
    }
    let zone = memory(world, player).walk_zone;
    let target = movement::next_walk_zone(world, player, zone);
    match target {
        0 => {
            if zone != 0 {
                viewmodel::play_idle_loop(world, player);
                memory_mut(world, player).walk_zone = 0;
            }
        }
        1 | 2 => {
            if zone != target {
                movement::enter_walk_zone(world, player, target);
            }
            movement::pace_walk(world, player);
        }
        _ => {}
    }
    if viewmodel::view_model_animation_held(world, player) {
        next = state_from_walk_zone(world, player);
    }
    if next != PlayerStateId::NONE {
        world.set_state(player, next);
    }
}

// -------------------------------------------------------------------- frozen 0xD9 (C7)

/// The frozen's row (`bsfirstp_entrypoint_11`).
#[doc(alias = "bsfirstp_entrypoint_11")]
pub fn frozen_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        frozen_exit::<W>,
        frozen_enter::<W>,
        frozen_update::<W>,
        frozen_interrupt::<W>,
    )
}

/// The frozen's enter (`func_808036F0`): the session, the push switches (not pushable, pushes
/// others), the plain movement, the body's playback stopped, the arms held and the freeze's hit
/// queued.
#[doc(alias = "func_808036F0_bsfirstp")]
pub fn frozen_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    world.player_mut(player).common.set_push_switches(0, 1);
    movement::set_movement_mode(world, player, MovementMode::Plain);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
    viewmodel::hold_view_model_animation(world, player);
    world.defer_call(player, combat::freeze_hit::<W>);
}

/// The freeze starts over (`func_80803760`): the timer is five seconds again.
#[doc(alias = "func_80803760_bsfirstp")]
pub fn refreeze<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .step_timers
        .set(STATE_TIMER, FREEZE_SECONDS);
}

/// How long the player stays frozen.
const FREEZE_SECONDS: f32 = 5.0;

/// The frozen's exit (`func_80803784`): a held freeze egg is told to let go and forgotten, the
/// push switches are back (pushable, pushes others) and the session ends.
#[doc(alias = "func_80803784_bsfirstp")]
pub fn frozen_exit<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(marker) = memory(world, player).freeze_marker {
        world.send_to_marker(marker, FREEZE_RELEASE, player.0);
        memory_mut(world, player).freeze_marker = None;
    }
    world.player_mut(player).common.set_push_switches(1, 1);
    leave_first_person_session(world, player);
}

/// The frozen's update (`func_808037E4`): the idle once the timer has run out.
#[doc(alias = "func_808037E4_bsfirstp")]
pub fn frozen_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(STATE_TIMER, delta)
    {
        next = states::IDLE;
    }
    if next != PlayerStateId::NONE {
        world.set_state(player, next);
    }
}

/// The frozen's interrupt (`func_80803828`): the thaw forgets the freeze egg without a reply;
/// every other interrupt is the family's.
#[doc(alias = "func_80803828_bsfirstp")]
pub fn frozen_interrupt<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == interrupts::THAW {
        let memory = memory_mut(world, player);
        if memory.freeze_marker.is_some() {
            memory.freeze_marker = None;
        }
    } else {
        answer_first_person_interrupt(world, player);
    }
}

// -------------------------------------------------------------------- hurt 0xDA (C8)

/// The hurt's row (`bsfirstp_entrypoint_15`).
#[doc(alias = "bsfirstp_entrypoint_15")]
pub fn hurt_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit::<W>,
        hurt_enter::<W>,
        hurt_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// The hurt's enter (`func_80803E84`): the session, the hit pair, the body's first part of the
/// animation, the reaction sound (the fallback voice without one), the player's translucency, the
/// knockback and a second and a quarter of invulnerability.
#[doc(alias = "func_80803E84_bsfirstp")]
pub fn hurt_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    play_pair(world, player, AnimationPairKind::Hurt);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_subrange(0.0, 0.43);
    if !CombatServices::play_reaction(world, player, 10) {
        world.play_fallback_voice(player, 1.0);
    }
    world.set_alpha_limits(player, 3, 1.0, 1.0, 0.5);
    combat::start_knockback(world, player);
    memory_mut(world, player).phase = 0;
    world.player_mut(player).make_invulnerable(1.25);
}

/// The hurt's update (`func_80803F94`): the frame, the knockback, and by the phase: 0 waits for
/// the landing, 1 for the player to stand firm (and gives the input back), 2 is the walk and the
/// idle once the arms stopped.
#[doc(alias = "func_80803F94_bsfirstp")]
pub fn hurt_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_first_person_session(world, player);
    let scheme = memory(world, player).control_scheme;
    aim::update_trends(world, player, scheme);
    camera::update_camera(world, player);
    aim::update_cursor(world, player);
    call_out(world, player);
    combat::update_fire(world, player);
    combat::update_knockback(world, player);
    match memory(world, player).phase {
        0 => {
            if world.about_to_land(player, 0x5A) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_playback_type(PlaybackType::Once);
                memory_mut(world, player).phase = 1;
            }
        }
        1 => {
            if world.is_stable(player) {
                memory_mut(world, player).phase = 2;
                world.set_input_frozen(player.0, 0);
            }
        }
        2 => {
            aim::update_auto_pitch(world, player);
            aim::update_pitch(world, player);
            aim::update_yaw(world, player);
            next = state_from_walk_zone(world, player);
            if next == states::IDLE && !world.player(player).animation.is_stopped() {
                next = PlayerStateId::NONE;
            }
        }
        _ => {}
    }
    world.set_state(player, next);
}

// -------------------------------------------------------------------- dash 0xD2 / idle 0xCA / walk 0xD1 (C18)

/// The dash's row (`bsfirstp_entrypoint_34`).
#[doc(alias = "bsfirstp_entrypoint_34")]
pub fn dash_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        dash_exit::<W>,
        dash_enter::<W>,
        dash_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// The idle's row (`bsfirstp_entrypoint_35`).
#[doc(alias = "bsfirstp_entrypoint_35")]
pub fn idle_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        idle_enter::<W>,
        idle_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// The walk's row (`bsfirstp_entrypoint_36`).
#[doc(alias = "bsfirstp_entrypoint_36")]
pub fn walk_hook<W: FirstPersonStatesBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        walk_enter::<W>,
        walk_update::<W>,
        answer_first_person_interrupt::<W>,
    )
}

/// Whether the dash is asked for (`func_80808630`): the ability is learned and its key went down.
#[doc(alias = "func_80808630_bsfirstp")]
pub fn dash_requested<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.ability_learned(DASH_ABILITY) && world.button_pressed(player, DASH_KEY)
}

/// The interrupt that ends the dash (`func_80808678`; the original's second argument is unread):
/// the dash's phase 3 and gentler walk targets.
#[doc(alias = "func_80808678_bsfirstp")]
pub fn end_dash_blocked<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    set_dash_phase(world, player, 3);
    movement::set_walk_targets(world, player, 0.15);
}

/// Sets the dash's phase (`func_808086B0`) and stores it: 1 slows the walk, plays the dash's
/// reaction and pair; 2 sets the sprint, the sphere's radius, bone and anchor and the flag; 3
/// ends them.
///
/// # Panics
///
/// For a character outside the profile table (G-2).
#[doc(alias = "func_808086B0_bsfirstp")]
pub fn set_dash_phase<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot, phase: i32) {
    match phase {
        1 => {
            let physics = &mut world.player_mut(player).physics;
            let speed = physics.target_speed();
            physics.set_target_speed(speed * 0.3);
            CombatServices::play_reaction(world, player, 8);
            play_pair(world, player, AnimationPairKind::Dash);
        }
        2 => {
            world.player_mut(player).physics.set_target_speed(1000.0);
            let radius = f32::from_bits(tables(world).profile(character(world, player)).words[2]);
            ViewModelServices::set_sphere_radius(world, player, 2, radius);
            world.set_sphere_bone(player, 2, 3);
            world.set_hit_sphere_anchor(player, 2, Some(combat::hit_sphere_anchor::<W>));
            world.player_mut(player).flags.set(DASH_FLAG);
            CombatServices::play_reaction(world, player, 9);
        }
        3 => {
            movement::set_walk_targets(world, player, 0.3);
            let physics = &mut world.player_mut(player).physics;
            if physics.target_speed() < 0.0 {
                physics.set_target_speed(0.0);
            }
            world.set_sphere_bone(player, 2, 2);
            ViewModelServices::set_sphere_radius(world, player, 2, 0.0);
            world.player_mut(player).flags.clear(DASH_FLAG);
        }
        _ => {}
    }
    set_phase_word(world, player, phase);
}

/// The dash's enter (`func_80808848`).
#[doc(alias = "func_80808848_bsfirstp")]
pub fn dash_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    aim::apply_cursor_aim_mode(world, player);
    world.set_alpha_limits(player, 3, 1.0, 1.0, 0.4);
    set_dash_phase(world, player, 1);
}

/// The dash's exit (`func_808088A4`).
#[doc(alias = "func_808088A4_bsfirstp")]
pub fn dash_exit<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    set_dash_phase(world, player, 3);
    leave_first_person_session(world, player);
}

/// The dash's update (`func_808088D0`): the frame; phase 1 starts the sprint at 0.285 of the
/// arms' animation, 2 ends it at 0.8 (the target yaw follows the yaw), 3 goes to the idle when
/// the arms stopped; the lean follows the animation's time.
#[doc(alias = "func_808088D0_bsfirstp")]
pub fn dash_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_first_person_frame(world, player);
    match phase_word(world, player) {
        1 => {
            if arms_passed(world, player, 0.285) {
                set_dash_phase(world, player, 2);
            }
        }
        2 => {
            let yaw = world.player(player).yaw.get();
            world.player_mut(player).physics.set_target_yaw(yaw);
            if arms_passed(world, player, 0.8) {
                set_dash_phase(world, player, 3);
            }
        }
        3 if arms_controller(world, player).is_stopped() => next = states::IDLE,
        _ => {}
    }
    let time = arms_animation_timer(world, player);
    combat::set_lean(
        world,
        player,
        sin_degrees((clamp_f32(time, 0.285, 0.8) - 0.285) * 1.941_747_7 * 180.0),
    );
    world.set_state(player, next);
}

/// The idle's enter (`func_80808A24`): the session, the cursor's aim mode forced, the view model's
/// script from the start, posing, and the idle loop.
#[doc(alias = "func_80808A24_bsfirstp")]
pub fn idle_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    memory_mut(world, player).applied_cursor_aim = -1;
    aim::apply_cursor_aim_mode(world, player);
    world.player_mut(player).scratch.words[1] = 0;
    viewmodel::step_view_model_script(world, player, true);
    viewmodel::set_posing(world, player, true);
    viewmodel::play_idle_loop(world, player);
}

/// The idle's update (`func_80808AAC`): the frame; the decision (a shot, the dash, the walk) or
/// the view model's script.
#[doc(alias = "func_80808AAC_bsfirstp")]
pub fn idle_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    update_first_person_frame(world, player);
    movement::set_walk_targets(world, player, 1.0);
    let next = idle_next_state(world, player);
    if next != PlayerStateId::NONE {
        world.set_state(player, next);
        return;
    }
    viewmodel::update_view_model_script(world, player);
}

/// What the idle goes to (`func_80808B24`): a shot's state, the dash, the walk, or nothing.
#[doc(alias = "func_80808B24_bsfirstp")]
pub fn idle_next_state<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    if let Some(state) = combat::take_fire_request(world, player) {
        return state;
    }
    if dash_requested(world, player) {
        return states::DASH;
    }
    if movement::next_walk_zone(world, player, 0) != 0 {
        return states::WALK;
    }
    PlayerStateId::NONE
}

/// The walk's enter (`func_80809334`): the session, the cursor's aim mode, the walk's stop
/// animation, posing and zone 0.
#[doc(alias = "func_80809334_bsfirstp")]
pub fn walk_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    aim::apply_cursor_aim_mode(world, player);
    movement::play_walk_stop(world, player);
    viewmodel::set_posing(world, player, true);
    movement::enter_walk_zone(world, player, 0);
}

/// The walk's update (`func_808093A4`): the frame; a forced state (a shot, the dash) wins;
/// else the walk zone decides: 0 is the idle, 1 and 2 enter their zone and pace the walk.
#[doc(alias = "func_808093A4_bsfirstp")]
pub fn walk_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    update_first_person_frame(world, player);
    movement::set_walk_targets(world, player, 1.0);
    let forced = walk_forced_state(world, player);
    let mut next = forced;
    if forced == PlayerStateId::NONE {
        let zone = memory(world, player).walk_zone;
        match movement::next_walk_zone(world, player, zone) {
            0 => next = states::IDLE,
            target @ (1 | 2) if zone != target => {
                movement::enter_walk_zone(world, player, target);
            }
            _ => {}
        }
        movement::pace_walk(world, player);
    }
    if next != PlayerStateId::NONE {
        world.set_state(player, next);
    }
}

/// What forces the walk away (`func_808094A4`): a shot's state, the dash, or nothing.
#[doc(alias = "func_808094A4_bsfirstp")]
pub fn walk_forced_state<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    if let Some(state) = combat::take_fire_request(world, player) {
        return state;
    }
    if dash_requested(world, player) {
        return states::DASH;
    }
    PlayerStateId::NONE
}

/// The state the walk's zone leads to (`func_808094F4`): zone 0 the idle, zones 1 and 2 the walk.
#[doc(alias = "func_808094F4_bsfirstp")]
pub fn state_from_walk_zone<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    match movement::next_walk_zone(world, player, 1) {
        0 => states::IDLE,
        1 | 2 => states::WALK,
        _ => PlayerStateId::NONE,
    }
}

// -------------------------------------------------------------------- the states' shared steps

/// The state's phase word (`+0x15C` of the player, the first scratch word).
fn phase_word<W: PlayersState>(world: &W, player: PlayerSlot) -> u32 {
    world.player(player).scratch.words[0]
}

/// Sets the state's phase word.
fn set_phase_word<W: PlayersState>(world: &mut W, player: PlayerSlot, phase: i32) {
    world.player_mut(player).scratch.words[0] = phase as u32;
}

/// Whether the view model's animation has passed a time (`anctrl_isAt` on the second controller).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
fn arms_passed<W: PlayersState>(world: &W, player: PlayerSlot, time: f32) -> bool {
    arms_controller(world, player).has_passed(time)
}

/// The view model's animation timer (`anctrl_getAnimTimer` on the second controller).
fn arms_animation_timer<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    arms_controller(world, player).animation_timer()
}

fn arms_controller<W: PlayersState>(world: &W, player: PlayerSlot) -> &AnimationController<W> {
    world
        .player(player)
        .animation
        .secondary()
        .expect("first_person: the player has no second animation controller")
}

/// Plays a pair of animations (`func_80800424` for the first on the view model, once;
/// `baanim_playForDuration_onceSmooth` for the second on the body).
///
/// # Panics
///
/// For a character outside the table (G-2).
fn play_pair<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: AnimationPairKind,
) {
    let (first, second) = tables(world).animation_pair(kind, character(world, player));
    play_view_model_animation(
        world,
        player,
        i32::from(first.animation),
        first.duration,
        None,
        false,
        PlaybackType::Once,
    );
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        i32::from(second.animation),
        second.duration,
    );
}

// ==================================================================== the interrupt answer (C13, E26)

/// The family's answer to an interrupt (`bsfirstp_entrypoint_26`), split as the plan says into
/// the code switch and three helpers: the codes it does not know go to the default answer; the
/// rest set the reply (2 when the state acted, 1 else) and may change the state.
#[doc(alias = "bsfirstp_entrypoint_26")]
pub fn answer_first_person_interrupt<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    let code = world.player(player).state.interrupt();
    let mut next = PlayerStateId::NONE;
    let mut reply = InterruptReply::IGNORED;
    match code {
        interrupts::REAPPLY_CAMERA => camera::reapply_camera(world, player),
        interrupts::SPLIT => {
            let position = world.player(player).interrupt.position();
            world.split_off_in_first_person(player, &position);
            next = states::CLOCKWORK_WAIT;
            reply = InterruptReply::ACCEPTED;
        }
        interrupts::LINK_ENDED => reply = InterruptReply::ACCEPTED,
        interrupts::START => {
            match world.player(player).interrupt.word(0) {
                0 => next = states::BEGIN,
                1 => {
                    ViewModelServices::set_first_person_by_interrupt(world, player, 0);
                    next = states::RAISE;
                }
                2 => next = states::LOWER,
                _ => {}
            }
            world.become_transformation(player.0, 9);
            reply = InterruptReply::ACCEPTED;
        }
        interrupts::FORCE_VIEW => {
            viewmodel::enter_view_by_interrupt(world, player);
            camera::force_look(world, player);
            reply = InterruptReply::ACCEPTED;
        }
        interrupts::VIEW_WANTED | interrupts::VIEW_RELEASED => {
            if answer_view_request(world, player, code) {
                reply = InterruptReply::ACCEPTED;
            }
        }
        interrupts::DASH_BLOCKED => {
            if world.player(player).state.current() == states::DASH {
                end_dash_blocked(world, player);
                reply = InterruptReply::ACCEPTED;
            }
        }
        interrupts::UNLIMITED_AMMO => {
            let time = world.player(player).interrupt.value(0);
            combat::set_unlimited_ammo(world, player, time);
            reply = InterruptReply::ACCEPTED;
        }
        interrupts::EGG_HIT => {
            if let Some((state, acted)) = answer_egg_hit(world, player, code) {
                next = state;
                reply = acted;
            }
        }
        interrupts::TOUCHED_BY_PLAYER
        | interrupts::HIT_4E
        | interrupts::HIT_PLAIN
        | interrupts::HIT_51
        | interrupts::FALL
        | interrupts::HIT_21
        | interrupts::PUSH_24 => {
            if let Some(state) = answer_damage(world, player, code) {
                next = state;
                reply = InterruptReply::ACCEPTED;
            }
        }
        _ => {
            world.answer_interrupt(player);
            return;
        }
    }
    world.player_mut(player).state.set_reply(reply);
    world.set_state(player, next);
}

/// The view requests (0x62 and 0x63): a wanted view without a request open enters the view; a
/// released one with a request open leaves it. True when the answer acted.
fn answer_view_request<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> bool {
    let open = ViewModelServices::first_person_by_interrupt(world, player) != 0;
    if code == interrupts::VIEW_WANTED && !open {
        viewmodel::enter_view_by_interrupt(world, player);
        true
    } else if code == interrupts::VIEW_RELEASED && open {
        viewmodel::leave_view_by_interrupt(world, player);
        true
    } else {
        false
    }
}

/// The egg's hit (0x47): the egg's kind picks the states a hit leads to (3 freezes, 4 and 5 and 6
/// go to the heavy death, else the plain ones); `take_hit` decides what happens; the kind 6's
/// sparkle and ammunition follow a hurt. `None` when the hit changed nothing, else the next state
/// and the reply.
fn answer_egg_hit<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<(PlayerStateId, InterruptReply)> {
    let marker = world.player(player).interrupt.marker();
    let impact = world.egg_impact(marker);
    let mut mode = world.egg_hit_mode(impact.kind);
    let (hurt, killed) = match impact.kind {
        4..=6 => {
            if impact.kind == 6 {
                mode = 0;
            }
            (states::HURT, states::DIE_HEAVY)
        }
        3 => {
            if world.player(player).state.current() != states::FROZEN {
                (states::FROZEN, PlayerStateId::NONE)
            } else {
                refreeze(world, player);
                (PlayerStateId::NONE, PlayerStateId::NONE)
            }
        }
        _ => (states::HURT, states::DIE),
    };
    match combat::take_hit(world, player, code, impact.value, mode, &impact.position) {
        HitOutcome::Ignored => None,
        HitOutcome::Killed => Some((killed, InterruptReply::ACCEPTED)),
        HitOutcome::Hurt => {
            if impact.kind == 6 {
                world.deathmatch_change_ammo(player, 6, 1);
                world.egg_sparkle(&impact.position, 6);
            }
            Some((hurt, InterruptReply::ACCEPTED))
        }
    }
}

/// The other damaging interrupts: each hands `take_hit` its value, its mode and its point, and a
/// hurt or a killed answer picks the plain or the heavy state. The fall (0x45) goes to the death
/// at any outcome but "ignored".
fn answer_damage<W: FirstPersonStatesBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<PlayerStateId> {
    let (value, mode, point, killed) = match code {
        interrupts::TOUCHED_BY_PLAYER => {
            let slot = world.player(player).interrupt.word(0);
            (slot, 1, world.position_of_slot(slot), states::DIE)
        }
        interrupts::HIT_4E => {
            let value = world.player(player).interrupt.word(2);
            let mode = world.player(player).interrupt.word(0);
            (
                value,
                mode,
                world.player(player).interrupt.position(),
                states::DIE_HEAVY,
            )
        }
        interrupts::HIT_PLAIN => (
            -1,
            1,
            world.player(player).interrupt.position(),
            states::DIE,
        ),
        interrupts::HIT_51 => (
            -1,
            1,
            world.player(player).position.previous(),
            states::DIE_HEAVY,
        ),
        interrupts::FALL => (-1, 8, Vec3::default(), states::DIE),
        _ => (-1, 1, Vec3::default(), states::DIE),
    };
    match combat::take_hit(world, player, code, value, mode, &point) {
        HitOutcome::Ignored => None,
        HitOutcome::Hurt if code == interrupts::FALL => Some(states::DIE),
        HitOutcome::Hurt => Some(states::HURT),
        HitOutcome::Killed => Some(killed),
    }
}

// ==================================================================== part 2: the other states

/// The actor that counts a multiplayer match (`func_80101180`'s first argument).
const MATCH_ACTOR: i32 = 0x2C4;
/// The message to the match actor that a player died (`PLAYER_DIED`).
const PLAYER_DIED: i32 = 0x71;
/// The message to the match actor that carries the clockwork's seconds and the owner
/// (`CLOCKWORK_STATUS`).
const CLOCKWORK_STATUS: i32 = 0x75;
/// The message to every actor that the first person is raised (`FIRST_PERSON_RAISED`).
const FIRST_PERSON_RAISED: Message = Message(0x77);
/// The seconds the dying wait before the death runs.
const DEATH_SECONDS: f32 = 3.0;
/// The state of Banjo-Kazooie's standing (`bs_setState(player, 1)` of the lower).
const STANDING: PlayerStateId = PlayerStateId(1);

/// The player's arms animation of the raise and the lower (the body's, 0x30C).
const BODY_RAISE: i32 = 0x30C;
/// The body's loop with the arms down (0x30D).
const BODY_LOOP: i32 = 0x30D;
/// The body's loop of the lowered drone (0x30E).
const BODY_LOWERED_LOOP: i32 = 0x30E;
/// The body's loop of the rest (0x272).
const BODY_REST_LOOP: i32 = 0x272;
/// The view model's raise and lower (0x310).
const VIEW_RAISE: i32 = 0x310;
/// The view model's loop with the arms down (0x311).
const VIEW_LOOP: i32 = 0x311;
/// The view model's loop of the lowered drone (0x312).
const VIEW_LOWERED_LOOP: i32 = 0x312;
/// Where the loops start (the animation's time; the original's 0.503600001f).
const LOOP_START: f32 = 0.5036;
/// The duration of the raise's and the loops' playback.
const PLAY_SECONDS: f32 = 2.0;
/// The transformation the raise makes the player (`func_800A3410(player, 9)`).
const FIRST_PERSON_TRANSFORMATION: i32 = 9;
/// The map option of the multiplayer's minigame maps (`func_800EA068(8)`).
const SPLIT_MAP_OPTION: i32 = 8;
/// The clockwork's key that asks for the detonation (`bakey_pressed(player, 9)`).
const DETONATE_KEY: i32 = 9;

/// What the first person's other states ask of other owners' code (part 2 of the unit): one method
/// per original callee, as [`FirstPersonStateServices`]; the verification adapter answers each by a
/// stub at the callee's address. The player's own blocks and the group's functions are used
/// directly.
pub trait FirstPersonRestServices {
    /// `func_8009DE38`. Plays a sound on the player's voice source at the plain volume.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DB04`. Plays a sound at the player: the sound, the pitch and the volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBF0`. Plays a sound at the player at the plain volume.
    fn play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `_basudie_entrypoint_0`. Lets the death run.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `func_80101238`. Sends a message to every actor; the first positive reply.
    fn broadcast(&mut self, message: Message, argument: i32) -> i32;
    /// `func_800DB9B0`. Whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `_glcutDll_entrypoint_1`. Whether the cutscene director plays.
    fn cutscene_playing(&mut self) -> bool;
    /// `_ncpoddialog_entrypoint_10`. Whether the shot (the interrupt's first word) is the dialog's.
    fn dialog_shot_matches(&mut self, shot: i32) -> bool;
    /// `func_800A16BC`. Holds the automatic display (one more) or lets it go (one less).
    fn hold_automatic_display(&mut self, on: bool);
    /// `func_800F9AAC`. Hands the main player's role back from a slot to another.
    fn hand_back(&mut self, from: PlayerSlot, to: i32);
    /// `func_800F53D0`, `_badeathmatch_entrypoint_4`, `_badeathmatch_entrypoint_5`. The owner's record
    /// (looked up by its slot) gets `amount` eggs of the egg the deathmatch item stands for.
    fn give_owner_item_ammo(&mut self, owner: PlayerSlot, item: i32, amount: i32);
    /// `func_800F53D0`, `func_80802BE8`. The owner's record (looked up by its slot) gets the unlimited
    /// eggs for `time` seconds (the combat's [`combat::set_unlimited_ammo`] on another player's record).
    fn give_owner_unlimited_ammo(&mut self, owner: PlayerSlot, time: f32);
    /// `_bsdrone_entrypoint_0`. The drone's enter.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone's update.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone's exit.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone's answer to an interrupt.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`. The rest's enter.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`. The rest's leave.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`. The rest's update; whether the rest is over.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_bsbabykaz_entrypoint_4`. The clockwork Kazooie's session starts: the one session call that stays a
    /// service, because its hit-sphere set-up calls `func_8009E4E0`, which the first person's own
    /// combat code reaches through a stub (a specification stubs a callee for every caller);
    /// follow-up A10 makes that anchor call a `HitSpheres` data call, then this one goes direct.
    fn enter_clockwork_session(&mut self, player: PlayerSlot);
    /// `_bababykaz_entrypoint_12`. The whole seconds left on the clockwork Kazooie's fuse (T2's
    /// [`crate::actors::transformations::clockwork_kazooie::ClockworkEggFuse::whole_seconds_left`]).
    fn clockwork_seconds_left(&mut self, player: PlayerSlot) -> i32;
    /// `_bababykaz_entrypoint_3`. Whether the clockwork Kazooie's detonation is asked for (T2's
    /// [`crate::actors::transformations::clockwork_kazooie::ClockworkEggFuse::detonation`]).
    fn clockwork_detonation(&mut self, player: PlayerSlot) -> i32;
    /// `_bababykaz_entrypoint_4`. The slot of the player that launched the clockwork Kazooie (T2's
    /// [`crate::actors::transformations::clockwork_kazooie::ClockworkEggFuse::launcher`]).
    fn clockwork_launcher(&mut self, player: PlayerSlot) -> i32;
    /// `_bsbabykaz_entrypoint_13`. Asks for the clockwork Kazooie's detonation (T2's
    /// `ClockworkInput::request_clockwork_detonation`).
    fn request_clockwork_detonation(&mut self, player: PlayerSlot);
}

/// The bound of the first person's other states: the states' bound, the services above and the
/// clockwork Kazooie's session functions' bound (called directly).
pub trait FirstPersonRestBounds:
    FirstPersonStatesBounds + FirstPersonRestServices + ClockworkSessionBounds
{
}

impl<W> FirstPersonRestBounds for W where
    W: FirstPersonStatesBounds + FirstPersonRestServices + ClockworkSessionBounds
{
}

/// The view model's controller.
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
fn arms_controller_mut<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
) -> &mut AnimationController<W> {
    world
        .player_mut(player)
        .animation
        .secondary_mut()
        .expect("first_person: the player has no second animation controller")
}

/// Plays a loop on the body from its start (`baanim_playForDuration_loop`).
fn play_body_loop<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop(&settings, animation, duration);
}

/// Plays both loops with the arms down: the body's and the view model's, both from the loops'
/// start (`baanim_playForDuration_loopStartingAt` and `func_808002CC`).
fn play_arms_down_loops<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth_from(
        &settings,
        BODY_LOOP,
        PLAY_SECONDS,
        LOOP_START,
    );
    play_view_model_animation(
        world,
        player,
        VIEW_LOOP,
        PLAY_SECONDS,
        Some(LOOP_START),
        false,
        PlaybackType::Loop,
    );
}

/// Whether the player is in a multiplayer match (`func_800D3948`).
fn in_match<W: FirstPersonStateBounds + ViewModelServices>(world: &mut W) -> bool {
    ViewModelServices::multiplayer_game(world)
}

/// The first person's raise in the hand of another owner's call (`bsfirstp_entrypoint_18`, the
/// arrival hook of a drone walking to the raise: the first argument is not read): the player's
/// state is the raise, its phase 1.
#[doc(alias = "bsfirstp_entrypoint_18")]
pub fn raise_from_actor<W: FirstPersonStatesBounds>(world: &mut W, _unused: i32, slot: PlayerSlot) {
    world.set_state(slot, states::RAISE);
    set_phase_word(world, slot, 1);
}

/// The empty call the raise and the lower make with a flag (`func_80804A34`).
#[doc(alias = "func_80804A34_bsfirstp")]
pub fn hold_nothing<W: PlayersState>(_world: &mut W, _player: PlayerSlot, _hold: i32) {}

// -------------------------------------------------------------------- die 0xDB / die heavy 0xDC (C9)

/// The death's row (`bsfirstp_entrypoint_16`).
#[doc(alias = "bsfirstp_entrypoint_16")]
pub fn die_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit::<W>,
        die_enter::<W>,
        die_update::<W>,
        dying_interrupt::<W>,
    )
}

/// The death's enter (`func_808041D0`): the session, then the dying with the character's first
/// death pair.
///
/// # Panics
///
/// For a character outside the pair tables (G-2).
#[doc(alias = "func_808041D0_bsfirstp")]
pub fn die_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    let (first, second) =
        tables(world).animation_pair(AnimationPairKind::FirstDeath, character(world, player));
    combat::start_dying(world, player, first, second);
}

/// The death's update (`func_80804238`): the dying's steps, the knockback, the session's update and
/// the death camera.
#[doc(alias = "func_80804238_bsfirstp")]
pub fn die_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    step_dying(world, player);
    combat::update_knockback(world, player);
    update_first_person_session(world, player);
    camera::apply_death_camera(world, player);
}

/// The heavy death's row (`bsfirstp_entrypoint_17`).
#[doc(alias = "bsfirstp_entrypoint_17")]
pub fn die_heavy_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit::<W>,
        die_heavy_enter::<W>,
        die_heavy_update::<W>,
        dying_interrupt::<W>,
    )
}

/// The heavy death's enter (`func_8080432C`): as the death's, with the character's second pair.
///
/// # Panics
///
/// For a character outside the pair tables (G-2).
#[doc(alias = "func_8080432C_bsfirstp")]
pub fn die_heavy_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    let (first, second) =
        tables(world).animation_pair(AnimationPairKind::SecondDeath, character(world, player));
    combat::start_dying(world, player, first, second);
}

/// The heavy death's update (`func_80804394`): the death's, but the death camera comes before the
/// session's update.
#[doc(alias = "func_80804394_bsfirstp")]
pub fn die_heavy_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    step_dying(world, player);
    combat::update_knockback(world, player);
    camera::apply_death_camera(world, player);
    update_first_person_session(world, player);
}

/// The dying's phases: 0 waits for the body's animation to stop and starts the three seconds (the
/// player is not pushable, but pushes), 1 lets the death run when they are over: in a match the
/// match actor is told, else the death trigger is set.
fn step_dying<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    match phase_word(world, player) {
        0 if world.player(player).animation.is_stopped() => {
            let block = world.player_mut(player);
            block.step_timers.set(STATE_TIMER, DEATH_SECONDS);
            block.common.set_push_switches(0, 1);
            set_phase_word(world, player, 1);
        }
        1 => {
            let delta = world.frame_delta();
            if world
                .player_mut(player)
                .step_timers
                .count_down(STATE_TIMER, delta)
            {
                if in_match(world) {
                    world.send_message_to_actor_id(MATCH_ACTOR, PLAYER_DIED, player.0);
                } else {
                    world.trigger_death(player);
                }
                set_phase_word(world, player, 2);
            }
        }
        _ => {}
    }
}

/// The dying's answer to an interrupt (`func_808058F0`): only the revival (0x83) is answered: the
/// player is invulnerable for a second and a half, the view is reset (through the view model's service, as
/// the other states do), the look forced, the view
/// model and the player are shown, and the state is the idle; every other interrupt is ignored.
#[doc(alias = "func_808058F0_bsfirstp")]
pub fn dying_interrupt<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let mut reply = InterruptReply::IGNORED;
    if world.player(player).state.interrupt() == interrupts::REVIVE {
        reply = InterruptReply::ACCEPTED;
        next = states::IDLE;
        world.player_mut(player).make_invulnerable(1.5);
        ViewModelServices::reset_view(world, player);
        camera::force_look(world, player);
        world.set_shown_in_own_view(player, 0);
        world.set_view_model_shown(player, 1);
        world.set_player_shown(player, 1);
    }
    world.player_mut(player).state.set_reply(reply);
    world.set_state(player, next);
}

// -------------------------------------------------------------------- raise 0xC8 / raised 0xCB / begin 0xCC / lower 0xC9 (C10)

/// Tells every actor that the first person is raised (`func_80804A3C`): the message 0x77 with the
/// player's slot.
#[doc(alias = "func_80804A3C_bsfirstp")]
pub fn announce_raised<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    world.broadcast(FIRST_PERSON_RAISED, player.0);
}

/// The raise's, the raised's, the begin's and the lower's answer to an interrupt
/// (`func_80804A64`): a wanted view (0x62) without a request opens the view and the fade (in for the raise,
/// else out); every other interrupt is the family's.
#[doc(alias = "func_80804A64_bsfirstp")]
pub fn raise_interrupt<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() != interrupts::VIEW_WANTED {
        answer_first_person_interrupt(world, player);
        return;
    }
    let mut reply = InterruptReply::IGNORED;
    if ViewModelServices::first_person_by_interrupt(world, player) == 0 {
        viewmodel::enter_view_by_interrupt(world, player);
        let kind = i32::from(world.player(player).state.current() == states::RAISE);
        viewmodel::start_fade(world, player, kind);
        reply = InterruptReply::ACCEPTED;
    }
    world.player_mut(player).state.set_reply(reply);
}

/// The raise's row (`bsfirstp_entrypoint_19`).
#[doc(alias = "bsfirstp_entrypoint_19")]
pub fn raise_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        raise_enter::<W>,
        raise_update::<W>,
        raise_interrupt::<W>,
    )
}

/// The raise's enter (`func_80804B10`): the session, the first-person transformation, the view
/// model, the arms hidden, the raise on the body and on the view model, the phase 0.
#[doc(alias = "func_80804B10_bsfirstp")]
pub fn raise_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    world
        .player_mut(player)
        .set_transformation(FIRST_PERSON_TRANSFORMATION);
    viewmodel::switch_view_model(world, player);
    world.set_view_model_shown(player, 0);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, BODY_RAISE, PLAY_SECONDS);
    play_view_model_animation(
        world,
        player,
        VIEW_RAISE,
        PLAY_SECONDS,
        None,
        true,
        PlaybackType::Once,
    );
    hold_nothing(world, player, 1);
    set_phase_word(world, player, 0);
}

/// The raise's update (`func_80804BA4`). Entered by the interrupt the fade runs and the idle
/// follows; else the body's animation times the arms (shown at 0.1081, the sounds at 0.25, 0.5 and
/// 0.61, the camera at 0.4) and the phase 1 waits for the animation to stop before it tells the
/// actors.
#[doc(alias = "func_80804BA4_bsfirstp")]
pub fn raise_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    aim::update_auto_pitch(world, player);
    if ViewModelServices::first_person_by_interrupt(world, player) == 0 {
        if world.player(player).animation.is_at(0.1081) {
            world.set_view_model_shown(player, 1);
        }
        if world.player(player).animation.is_at(0.25) {
            world.play_voice(player, 0x442E, 1.117);
        }
        if phase_word(world, player) == 0 && world.player(player).animation.is_at(0.4) {
            camera::open_and_apply(world, player);
        }
        if world.player(player).animation.is_at(0.5) {
            world.play_sound(player, 0x4639, 1.0, 20000);
        }
        if world.player(player).animation.is_at(0.61) {
            world.play_sound(player, 0x463A, 1.0, 20000);
        }
        if phase_word(world, player) == 1 {
            if world.player(player).animation.is_stopped() {
                announce_raised(world, player);
                set_phase_word(world, player, 2);
            }
            camera::update_camera(world, player);
        }
    } else {
        camera::update_camera(world, player);
        if !viewmodel::step_fade(world, player) {
            world.set_state(player, states::IDLE);
            announce_raised(world, player);
        }
    }
}

/// The raised's row (`bsfirstp_entrypoint_20`).
#[doc(alias = "bsfirstp_entrypoint_20")]
pub fn raised_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        raised_enter::<W>,
        raised_update::<W>,
        raise_interrupt::<W>,
    )
}

/// The raised's enter (`func_80804D18`): the session, the view model, both loops with the arms
/// down and the camera.
#[doc(alias = "func_80804D18_bsfirstp")]
pub fn raised_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    viewmodel::switch_view_model(world, player);
    play_arms_down_loops(world, player);
    camera::open_and_apply(world, player);
}

/// The raised's update (`func_80804DA0`): entered by the interrupt the camera follows and the fade
/// runs; when it is over the state is the idle and the actors are told.
#[doc(alias = "func_80804DA0_bsfirstp")]
pub fn raised_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    aim::update_auto_pitch(world, player);
    if ViewModelServices::first_person_by_interrupt(world, player) != 0 {
        camera::update_camera(world, player);
        if !viewmodel::step_fade(world, player) {
            world.set_state(player, states::IDLE);
            announce_raised(world, player);
        }
    }
}

/// The begin's row (`bsfirstp_entrypoint_21`).
#[doc(alias = "bsfirstp_entrypoint_21")]
pub fn begin_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        begin_enter::<W>,
        begin_update::<W>,
        raise_interrupt::<W>,
    )
}

/// The begin's enter (`func_80804E1C`): entered by the interrupt or in a cutscene the session
/// starts and the view is entered; else the view model is switched and both loops play.
#[doc(alias = "func_80804E1C_bsfirstp")]
pub fn begin_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    if ViewModelServices::first_person_by_interrupt(world, player) != 0 || world.cutscene_playing()
    {
        enter_first_person_session(world, player);
        enter_view_and_idle(world, player);
    } else {
        enter_first_person_session(world, player);
        viewmodel::switch_view_model(world, player);
        play_arms_down_loops(world, player);
    }
}

/// The begin's update (`func_80804ED4`): the state goes to the raised, in a map with the option 8,
/// else to the lower.
#[doc(alias = "func_80804ED4_bsfirstp")]
pub fn begin_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    let next = if world.map_has_option(SPLIT_MAP_OPTION) {
        states::RAISED
    } else {
        states::LOWER
    };
    world.set_state(player, next);
}

/// The lower's row (`bsfirstp_entrypoint_22`).
#[doc(alias = "bsfirstp_entrypoint_22")]
pub fn lower_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        plain_exit::<W>,
        lower_enter::<W>,
        lower_update::<W>,
        raise_interrupt::<W>,
    )
}

/// The lower's enter (`func_80804F28`): the session, the raise animations played from the
/// 0.375 backwards on both controllers and the plain movement.
#[doc(alias = "func_80804F28_bsfirstp")]
pub fn lower_enter<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    let settings = *world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    animation.play_once_smooth_from(&settings, BODY_RAISE, PLAY_SECONDS, LOWER_START);
    animation
        .controller_mut()
        .set_direction(Direction::Backward);
    play_view_model_animation(
        world,
        player,
        VIEW_RAISE,
        PLAY_SECONDS,
        Some(LOWER_START),
        false,
        PlaybackType::Once,
    );
    arms_controller_mut(world, player).set_direction(Direction::Backward);
    hold_nothing(world, player, 0);
    movement::set_movement_mode(world, player, MovementMode::Plain);
}

/// Where the lower's animations start (and so end, played backwards; the original's 0x3EC00000).
const LOWER_START: f32 = 0.375;

/// The lower's update (`func_80804FD4`): a sound at 0.3; when the body's animation has stopped the
/// player is Banjo-Kazooie again and in the standing state.
#[doc(alias = "func_80804FD4_bsfirstp")]
pub fn lower_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    if world.player(player).animation.is_at(0.3) {
        world.play_sound_plain(player, 0x45A5, 1.0);
    }
    if world.player(player).animation.is_stopped() {
        world.player_mut(player).set_transformation(1);
        world.set_state(player, STANDING);
    }
}

// -------------------------------------------------------------------- drone 0xCD / drone lowered 0xCE (C11)

/// The drone's row (`bsfirstp_entrypoint_23`).
#[doc(alias = "bsfirstp_entrypoint_23")]
pub fn drone_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit::<W>,
        drone_enter::<W>,
        drone_update::<W>,
        <W as FirstPersonRestServices>::drone_interrupt,
    )
}

/// The drone's enter (`func_80805058`): the drone's, the session, both loops with the arms down.
#[doc(alias = "func_80805058_bsfirstp")]
pub fn drone_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    FirstPersonRestServices::drone_enter(world, player);
    enter_first_person_session(world, player);
    play_arms_down_loops(world, player);
}

/// The drone's exit (`func_808050B0`, `func_8080519C`): the drone's, the session's end.
#[doc(alias = "func_808050B0_bsfirstp")]
#[doc(alias = "func_8080519C_bsfirstp")]
pub fn drone_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    FirstPersonRestServices::drone_exit(world, player);
    leave_first_person_session(world, player);
}

/// The drone's update (`func_808050D8`, `func_808051C4`): the drone's, the session's update and the
/// automatic pitch.
#[doc(alias = "func_808050D8_bsfirstp")]
#[doc(alias = "func_808051C4_bsfirstp")]
pub fn drone_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    FirstPersonRestServices::drone_update(world, player);
    update_first_person_session(world, player);
    aim::update_auto_pitch(world, player);
}

/// The lowered drone's row (`bsfirstp_entrypoint_24`).
#[doc(alias = "bsfirstp_entrypoint_24")]
pub fn drone_lowered_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit::<W>,
        drone_lowered_enter::<W>,
        drone_update::<W>,
        <W as FirstPersonRestServices>::drone_interrupt,
    )
}

/// The lowered drone's enter (`func_8080511C`): the drone's, the session, the view left when it was
/// entered by the interrupt, both loops from half their time and the view model's timer.
#[doc(alias = "func_8080511C_bsfirstp")]
pub fn drone_lowered_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    FirstPersonRestServices::drone_enter(world, player);
    enter_first_person_session(world, player);
    if ViewModelServices::first_person_by_interrupt(world, player) != 0 {
        viewmodel::leave_view_by_interrupt(world, player);
    }
    play_body_loop(world, player, BODY_LOWERED_LOOP, 1.5);
    world.player_mut(player).animation.set_animation_timer(0.5);
    play_view_model_animation(
        world,
        player,
        VIEW_LOWERED_LOOP,
        1.5,
        None,
        true,
        PlaybackType::Loop,
    );
    viewmodel::set_view_model_timer(world, player, 0.5);
}

// -------------------------------------------------------------------- clockwork wait 0xD7 / clockwork 0x139 / detonate 0xA1 (C12)

/// The clockwork wait's row (`bsfirstp_entrypoint_29`).
#[doc(alias = "bsfirstp_entrypoint_29")]
pub fn clockwork_wait_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        clockwork_wait_exit::<W>,
        clockwork_wait_enter::<W>,
        clockwork_wait_update::<W>,
        clockwork_wait_interrupt::<W>,
    )
}

/// The clockwork wait's enter (`func_80806C58`): the session, the view model hidden, the player
/// shown in the own view, the horizontal movement stopped, the cursor parked, the plain movement and
/// the automatic display held.
#[doc(alias = "func_80806C58_bsfirstp")]
pub fn clockwork_wait_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    world.set_view_model_shown(player, 0);
    world.set_shown_in_own_view(player, 1);
    world.player_mut(player).physics.stop_horizontal();
    aim::request_cursor(world, player, CursorRequest::Suspend);
    movement::set_movement_mode(world, player, MovementMode::Plain);
    world.hold_automatic_display(true);
}

/// The clockwork wait's exit (`func_80806CC0`): a linked clockwork Kazooie hears that the link ended,
/// the field of view snaps, the view model is shown, the cursor resumes, the cursor's aim mode is
/// applied again, the session ends, the automatic display is let go and the fuse's music stops.
#[doc(alias = "func_80806CC0_bsfirstp")]
pub fn clockwork_wait_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    let child = memory(world, player).clockwork_child;
    if child.0 >= 0 {
        world.send_interrupt_to(child.0, interrupts::LINK_ENDED);
        memory_mut(world, player).clockwork_child = PlayerSlot::NONE;
    }
    camera::snap_fov(world, player);
    world.set_view_model_shown(player, 1);
    world.set_shown_in_own_view(player, 0);
    aim::request_cursor(world, player, CursorRequest::Resume);
    memory_mut(world, player).applied_cursor_aim = -1;
    aim::apply_cursor_aim_mode(world, player);
    leave_first_person_session(world, player);
    world.hold_automatic_display(false);
    stop_fuse_music(world, player);
}

/// The clockwork wait's update (`func_80806D64`): the walk's targets and the camera.
#[doc(alias = "func_80806D64_bsfirstp")]
pub fn clockwork_wait_update<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    movement::set_walk_targets(world, player, 1.0);
    camera::update_camera(world, player);
}

/// The clockwork wait's answer to an interrupt (`func_80806D90`): the end of the link forgets the
/// clockwork Kazooie and goes to the idle; every other interrupt is the family's.
#[doc(alias = "func_80806D90_bsfirstp")]
pub fn clockwork_wait_interrupt<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == interrupts::LINK_ENDED {
        memory_mut(world, player).clockwork_child = PlayerSlot::NONE;
        world.set_state(player, states::IDLE);
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else {
        answer_first_person_interrupt(world, player);
    }
}

/// The clockwork's row (`bsfirstp_entrypoint_30`).
#[doc(alias = "bsfirstp_entrypoint_30")]
pub fn clockwork_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        clockwork_exit::<W>,
        clockwork_enter::<W>,
        clockwork_update::<W>,
        clockwork_interrupt::<W>,
    )
}

/// The clockwork's enter (`func_80806E0C`): the session, no shadow, the character 0 (in the
/// player's block and in the memory), the phase 0, the draw mode 3, the held movement, no walk zone,
/// the walk animation, the clockwork Kazooie's session and the camera.
#[doc(alias = "func_80806E0C_bsfirstp")]
pub fn clockwork_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    world.set_casts_shadow(player, 0);
    world
        .player_mut(player)
        .common
        .set_first_person_character(0);
    let memory = memory_mut(world, player);
    memory.character = FirstPersonCharacter(0);
    memory.phase = 0;
    world.set_draw_mode(player, 3);
    movement::set_movement_mode(world, player, MovementMode::Held);
    memory_mut(world, player).walk_zone = NO_WALK_ZONE;
    movement::update_walk_animation(world, player);
    world.enter_clockwork_session(player);
    camera::open_and_apply(world, player);
}

/// The walk zone that no zone is (the clockwork's entry stores 0xFF).
const NO_WALK_ZONE: u8 = 0xFF;

/// The clockwork's exit (`func_80806E9C`): the clockwork Kazooie's session ends, then the session.
#[doc(alias = "func_80806E9C_bsfirstp")]
pub fn clockwork_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    leave_clockwork_session(world, player);
    leave_first_person_session(world, player);
}

/// The clockwork's update (`func_80806EC4`): the clockwork Kazooie's frame, the tint, in a match the
/// seconds left go to the match actor, and a detonation goes to the detonate state. Else phase 0
/// waits for the camera to reach the head and shows both, phase 1 is the aim, the walk and the
/// call-out, and the key asks for the detonation. The camera and the walk animation follow in both.
///
/// # Panics
///
/// The fuse's seconds are the clockwork Kazooie's (where the console stops on them, T2's function
/// panics, not this).
#[doc(alias = "func_80806EC4_bsfirstp")]
pub fn clockwork_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    update_clockwork_session(world, player);
    viewmodel::update_tint(world, player);
    if in_match(world) {
        let owner = memory(world, player).clockwork_owner;
        let seconds = world.clockwork_seconds_left(player);
        world.send_message_to_actor_id(
            MATCH_ACTOR,
            CLOCKWORK_STATUS,
            (seconds << 16) | (owner.0 & 0xFFFF),
        );
    }
    if world.clockwork_detonation(player) != 0 {
        world.set_state(player, states::DETONATE);
        return;
    }
    match memory(world, player).phase {
        0 => {
            if camera::view_reached_head(world, player) {
                world.set_view_model_shown(player, 1);
                world.set_shown_in_own_view(player, 1);
                aim::apply_cursor_aim_mode(world, player);
                memory_mut(world, player).phase += 1;
            }
        }
        1 => {
            let scheme = memory(world, player).control_scheme;
            aim::update_trends(world, player, scheme);
            aim::update_cursor(world, player);
            aim::update_auto_pitch(world, player);
            aim::update_pitch(world, player);
            aim::update_yaw(world, player);
            movement::set_walk_targets(world, player, 1.0);
            call_out(world, player);
            if world.button_pressed(player, DETONATE_KEY) {
                world.request_clockwork_detonation(player);
            }
        }
        _ => {}
    }
    camera::update_camera(world, player);
    movement::update_walk_animation(world, player);
}

/// The clockwork's answer to an interrupt (`func_80807024`): the hits (0x1F, 0x21, 0x24, 0x47,
/// 0x4E) and the end of the link (0x4F, which also zeroes the timer) ask for the detonation; the
/// launch (0x8E) clears the first scratch word and goes to the detonate; in a deathmatch the
/// ammunition pickup (0x7D) and the unlimited eggs (0x5F) go to the owner; every other interrupt
/// is the plain answer.
#[doc(alias = "func_80807024_bsfirstp")]
pub fn clockwork_interrupt<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    let code = world.player(player).state.interrupt();
    match code {
        interrupts::HIT_1F
        | interrupts::HIT_21
        | interrupts::PUSH_24
        | interrupts::EGG_HIT
        | interrupts::HIT_4E => {
            world.request_clockwork_detonation(player);
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
        }
        interrupts::LINK_ENDED => {
            world.request_clockwork_detonation(player);
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
            world.player_mut(player).step_timers.set(STATE_TIMER, 0.0);
        }
        interrupts::CLOCKWORK_LAUNCH => {
            world.player_mut(player).scratch.words[1] = 0;
            world.set_state(player, states::DETONATE);
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
            world.player_mut(player).step_timers.set(STATE_TIMER, 0.0);
        }
        interrupts::AMMO_PICKUP => {
            if world.player(player).deathmatch.is_some() {
                let owner = memory(world, player).clockwork_owner;
                let item = world.player(player).interrupt.word(0);
                let amount = world.player(player).interrupt.word(1);
                world.give_owner_item_ammo(owner, item, amount);
            } else {
                world.answer_interrupt(player);
            }
        }
        interrupts::UNLIMITED_AMMO => {
            if world.player(player).deathmatch.is_some() {
                let owner = memory(world, player).clockwork_owner;
                let time = world.player(player).interrupt.value(0);
                world.give_owner_unlimited_ammo(owner, time);
            }
        }
        _ => world.answer_interrupt(player),
    }
}

/// The detonate's row (`bsfirstp_entrypoint_31`): its interrupt slot is empty, the state answers
/// none.
#[doc(alias = "bsfirstp_entrypoint_31")]
pub fn detonate_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(detonate_exit::<W>),
        StateScript::Enter => Some(detonate_enter::<W>),
        StateScript::Update => Some(detonate_update::<W>),
        StateScript::Interrupt => None,
    }
}

/// The detonate's exit (`func_808071D8`): the control mask's top is let go, the clockwork Kazooie's
/// session ends, then the session.
#[doc(alias = "func_808071D8_bsfirstp")]
pub fn detonate_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).control_mask.pop();
    leave_clockwork_session(world, player);
    leave_first_person_session(world, player);
}

/// The detonate's enter (`func_80807208`): the session, the clockwork Kazooie's session, its
/// explosion, the fuse's music stops, the update is a mask of its own and the timer is half a second.
#[doc(alias = "func_80807208_bsfirstp")]
pub fn detonate_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    enter_first_person_session(world, player);
    world.enter_clockwork_session(player);
    explode_clockwork_kazooie(world, player);
    stop_fuse_music(world, player);
    world
        .player_mut(player)
        .control_mask
        .push(ControlMask::UPDATE);
    world.player_mut(player).step_timers.set(STATE_TIMER, 0.5);
}

/// The detonate's update (`func_80807264`): when the timer has run out the main player's role goes
/// back from this player to the one that launched the clockwork Kazooie.
#[doc(alias = "func_80807264_bsfirstp")]
pub fn detonate_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let timers = &mut world.player_mut(player).step_timers;
    timers.count_down(STATE_TIMER, delta);
    if timers.is_zero(STATE_TIMER) {
        let launcher = world.clockwork_launcher(player);
        world.hand_back(player, launcher);
    }
}

// -------------------------------------------------------------------- rest 0xCF / locked 0xD0 (C15)

/// The rest's row (`bsfirstp_entrypoint_32`).
#[doc(alias = "bsfirstp_entrypoint_32")]
pub fn rest_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit::<W>,
        rest_enter::<W>,
        rest_update::<W>,
        rest_interrupt::<W>,
    )
}

/// Shows the player in the own view, and the view model unless the view was entered by the
/// interrupt in a cutscene (`func_808072C8`).
#[doc(alias = "func_808072C8_bsfirstp")]
pub fn show_view_model_unless_cutscene<W: FirstPersonRestBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    let shown =
        !(ViewModelServices::first_person_by_interrupt(world, player) != 0 && world.in_cutscene());
    world.set_shown_in_own_view(player, 1);
    world.set_view_model_shown(player, i32::from(shown));
}

/// A frame of the rest's view (`func_80807328`): the session's update, the trends of the looking
/// controls, the camera, the cursor, its aim mode, the automatic pitch, the pitch, the turn and the
/// view model's motion.
#[doc(alias = "func_80807328_bsfirstp")]
pub fn update_rest_view<W: FirstPersonStatesBounds>(world: &mut W, player: PlayerSlot) {
    update_first_person_session(world, player);
    aim::update_trends(world, player, -1);
    camera::update_camera(world, player);
    aim::update_cursor(world, player);
    aim::apply_cursor_aim_mode(world, player);
    aim::update_auto_pitch(world, player);
    aim::update_pitch(world, player);
    aim::update_yaw(world, player);
    viewmodel::update_view_model_motion(world, player);
}

/// The rest's and the locked's answer to an interrupt (`func_80807394`): a wanted view (0x62)
/// enters the view; the dialog's (0x64) leaves it and loops the arms down when the multiplayer is
/// not on, and a shot of the dialog sets the phase 1; a released view (0x63) leaves it; every other
/// interrupt is the family's. The state is then none.
#[doc(alias = "func_80807394_bsfirstp")]
pub fn rest_interrupt<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    let mut reply = InterruptReply::IGNORED;
    match world.player(player).state.interrupt() {
        interrupts::VIEW_WANTED => {
            if ViewModelServices::first_person_by_interrupt(world, player) == 0 {
                viewmodel::enter_view_by_interrupt(world, player);
                reply = InterruptReply::ACCEPTED;
            }
        }
        interrupts::VIEW_DIALOG => {
            if ViewModelServices::first_person_by_interrupt(world, player) != 0 && !in_match(world)
            {
                viewmodel::leave_view_by_interrupt(world, player);
                play_body_loop(world, player, BODY_LOOP, PLAY_SECONDS);
                play_view_model_animation(
                    world,
                    player,
                    VIEW_LOOP,
                    PLAY_SECONDS,
                    None,
                    true,
                    PlaybackType::Loop,
                );
                reply = InterruptReply::ACCEPTED;
            }
            let shot = world.player(player).interrupt.word(0);
            if world.dialog_shot_matches(shot) {
                set_phase_word(world, player, 1);
                reply = InterruptReply::ACCEPTED;
            }
        }
        interrupts::VIEW_RELEASED => {
            if ViewModelServices::first_person_by_interrupt(world, player) != 0 {
                viewmodel::leave_view_by_interrupt(world, player);
                reply = InterruptReply::ACCEPTED;
            }
        }
        _ => {
            answer_first_person_interrupt(world, player);
            return;
        }
    }
    world.player_mut(player).state.set_reply(reply);
    world.set_state(player, PlayerStateId::NONE);
}

/// The rest's exit (`func_808074D0`): the view model is shown, the rest is left, the session ends.
#[doc(alias = "func_808074D0_bsfirstp")]
pub fn rest_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    world.set_view_model_shown(player, 1);
    world.leave_rest(player);
    leave_first_person_session(world, player);
}

/// The rest's enter (`func_80807504`): the phase says how the rest begins: 2 entered by the
/// interrupt in a cutscene, 0 entered by it, 3 after the raise, 1 else; the plain movement; then
/// the phases 2, 0 and 1 enter the rest and the session, the phases 2 and 0 loop the body's
/// rest animation, and the phase 2 hides the view model and shows the player in the own view.
#[doc(alias = "func_80807504_bsfirstp")]
pub fn rest_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    let phase = if ViewModelServices::first_person_by_interrupt(world, player) != 0 {
        if world.in_cutscene() { 2 } else { 0 }
    } else if world.player(player).state.previous() == states::RAISE {
        3
    } else {
        1
    };
    set_phase_word(world, player, phase);
    movement::set_movement_mode(world, player, MovementMode::Plain);
    match phase_word(world, player) {
        2 => {
            world.enter_rest(player);
            enter_first_person_session(world, player);
            play_body_loop(world, player, BODY_REST_LOOP, PLAY_SECONDS);
            world.set_view_model_shown(player, 0);
            world.set_shown_in_own_view(player, 1);
        }
        0 => {
            world.enter_rest(player);
            enter_first_person_session(world, player);
            play_body_loop(world, player, BODY_REST_LOOP, PLAY_SECONDS);
        }
        1 => {
            world.enter_rest(player);
            enter_first_person_session(world, player);
        }
        _ => {}
    }
}

/// The rest's update (`func_8080762C`): the phases 0, 2 and 1 show the view model and run the view
/// until the rest is over, then the view is entered; the phase 3 follows the raise (the view model
/// shown at 0.1081, then at the end of the animation the loops with a slower transition and the
/// rest, phase 4); the phase 4 runs the view until the rest is over and enters the view by the
/// interrupt.
#[doc(alias = "func_8080762C_bsfirstp")]
pub fn rest_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    match phase_word(world, player) {
        0 | 2 => {
            show_view_model_unless_cutscene(world, player);
            update_rest_view(world, player);
            if world.update_rest(player) {
                enter_view_and_idle(world, player);
            }
        }
        1 => {
            update_rest_view(world, player);
            if world.update_rest(player) {
                enter_view_and_idle(world, player);
            }
        }
        3 => {
            if world.player(player).animation.is_at(0.1081) {
                world.set_view_model_shown(player, 1);
            }
            if world.player(player).animation.is_stopped() {
                play_arms_down_loops(world, player);
                world
                    .player_mut(player)
                    .animation
                    .controller_mut()
                    .set_transition_duration(SLOW_TRANSITION);
                arms_controller_mut(world, player).set_transition_duration(SLOW_TRANSITION);
                world.enter_rest(player);
                set_phase_word(world, player, 4);
            }
            update_rest_view(world, player);
        }
        4 => {
            update_rest_view(world, player);
            if world.update_rest(player) {
                viewmodel::enter_view_by_interrupt(world, player);
                enter_view_and_idle(world, player);
            }
        }
        _ => {}
    }
}

/// The duration of the loops' transition after the raise's rest (the original's 0.75).
const SLOW_TRANSITION: f32 = 0.75;

/// The locked's row (`bsfirstp_entrypoint_33`).
#[doc(alias = "bsfirstp_entrypoint_33")]
pub fn locked_hook<W: FirstPersonRestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        locked_exit::<W>,
        locked_enter::<W>,
        locked_update::<W>,
        rest_interrupt::<W>,
    )
}

/// The locked's exit (`func_808077AC`): the cursor resumes, the rest is left, the session ends.
#[doc(alias = "func_808077AC_bsfirstp")]
pub fn locked_exit<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    aim::request_cursor(world, player, CursorRequest::Resume);
    world.leave_rest(player);
    leave_first_person_session(world, player);
}

/// The locked's enter (`func_808077E0`): the cursor is parked, the session starts, the rest is
/// entered, the loops play (the body's rest loop, smooth, when the view was entered by the
/// interrupt; else both loops with the arms down) and the phase is 0.
#[doc(alias = "func_808077E0_bsfirstp")]
pub fn locked_enter<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    aim::request_cursor(world, player, CursorRequest::Suspend);
    enter_first_person_session(world, player);
    world.enter_rest(player);
    if ViewModelServices::first_person_by_interrupt(world, player) != 0 {
        let settings = *world.animation_settings();
        world.player_mut(player).animation.play_loop_smooth(
            &settings,
            BODY_REST_LOOP,
            PLAY_SECONDS,
        );
    } else {
        play_body_loop(world, player, BODY_LOOP, PLAY_SECONDS);
        play_view_model_animation(
            world,
            player,
            VIEW_LOOP,
            PLAY_SECONDS,
            None,
            true,
            PlaybackType::Loop,
        );
    }
    set_phase_word(world, player, 0);
}

/// The locked's update (`func_80807864`): without a control lock the phase is 1; the phase 0 runs the
/// rest, the yaw and the view; the phase 1 enters the view.
#[doc(alias = "func_80807864_bsfirstp")]
pub fn locked_update<W: FirstPersonRestBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).control_locks.top() == ControlLock::NONE {
        set_phase_word(world, player, 1);
    }
    match phase_word(world, player) {
        0 => {
            world.update_rest(player);
            let delta = world.frame_delta();
            world.player_mut(player).yaw.update(delta);
            update_rest_view(world, player);
        }
        1 => enter_view_and_idle(world, player),
        _ => {}
    }
}

/// A world for the unit tests of the group: one player with a first person memory, the animation
/// settings and the tables; the services the tests do not reach panic.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::actors::framework::world::EngineWorld;
    use crate::actors::player::{Player, Players};
    use bt_assets::anim::AnimationSettings;
    use bt_render::animation::pose_cache::PoseCache;
    use bt_render::animation::{
        AnimationEvaluator, ControllerTiming, PoseBuffers, PoseHandle, PosedModelDrawing,
    };
    use bt_render::model::points::ModelPoints;
    use bt_render::model::settings::ModelPointsHandle;

    pub(crate) const SLOT: PlayerSlot = PlayerSlot(0);

    pub(crate) struct Probe {
        pub(crate) players: Players<Probe>,
        pub(crate) settings: AnimationSettings,
        pub(crate) cache: PoseCache,
        pub(crate) tables: FirstPersonTables,
    }

    impl Probe {
        /// A world whose player has a default first person memory.
        pub(crate) fn new() -> Self {
            let mut player = Player::<Probe>::new(SLOT);
            player.state_memory = Some(StateMemory::FirstPerson(Box::default()));
            let mut players = Players::new();
            players.slots[SLOT.index()] = Some(Box::new(player));
            Probe {
                players,
                settings: AnimationSettings::default(),
                cache: PoseCache::default(),
                tables: FirstPersonTables::default(),
            }
        }
    }

    impl PoseBuffers for Probe {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for Probe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Probe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl FirstPersonTablesWorld for Probe {
        fn first_person_tables(&self) -> &FirstPersonTables {
            &self.tables
        }
    }

    impl PosedModelDrawing for Probe {
        type Skeleton = ();
        fn build_bone_matrices_with_overrides(&mut self, _: i16, _: (), _: ()) {
            unreachable!()
        }
        fn build_bone_matrices(&mut self, _: i16, _: (), _: ()) {
            unreachable!()
        }
    }

    impl ControllerTiming for Probe {
        fn frame_delta(&mut self) -> f32 {
            unreachable!()
        }
        fn intro_sync_delta(&mut self) -> f32 {
            unreachable!()
        }
    }

    impl EngineWorld for Probe {
        fn input(&self) -> &bt_input::controller::InputState {
            unreachable!()
        }
        fn rumble_mut(&mut self) -> &mut bt_input::controller::Rumble {
            unreachable!()
        }
        fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
            unreachable!()
        }
        fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
            unreachable!()
        }
        fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
            unreachable!()
        }
        fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
            unreachable!()
        }
        fn frame_time(&self) -> &bt_core::time::FrameTime {
            unreachable!()
        }
        fn frame_counter(&self) -> &bt_core::time::FrameCounter {
            unreachable!()
        }
        fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
            unreachable!()
        }
        fn pose_cache_mut(&mut self) -> &mut PoseCache {
            &mut self.cache
        }
        fn animation_settings(&self) -> &AnimationSettings {
            &self.settings
        }
        fn model_points(&self, _: ModelPointsHandle) -> &ModelPoints {
            unreachable!()
        }
        fn add_model_points(&mut self, _: ModelPoints) -> ModelPointsHandle {
            unreachable!()
        }
        fn remove_model_points(&mut self, _: ModelPointsHandle) -> ModelPoints {
            unreachable!()
        }
        fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
            unreachable!()
        }
        fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
            unreachable!()
        }
        fn age_pose_buffers(&mut self) {
            unreachable!()
        }
        fn release_pose_buffers(&mut self) {
            unreachable!()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Probe, SLOT};
    use super::*;

    #[test]
    fn character_rows_are_zero_to_five() {
        let tables = FirstPersonTables {
            profiles: (0..6)
                .map(|i| FirstPersonProfile { words: vec![i] })
                .collect(),
            view_data: (0..6).map(|i| ViewModelData { words: vec![i] }).collect(),
            ..FirstPersonTables::default()
        };
        assert_eq!(tables.profile(FirstPersonCharacter(0)).words, [0]);
        assert_eq!(tables.view_data(FirstPersonCharacter(5)).words, [5]);
    }

    #[test]
    #[should_panic(expected = "outside the profile table")]
    fn a_character_beyond_the_table_panics() {
        let tables = FirstPersonTables {
            profiles: vec![FirstPersonProfile::default(); 6],
            ..FirstPersonTables::default()
        };
        let _ = tables.profile(FirstPersonCharacter(6));
    }

    #[test]
    #[should_panic(expected = "holds no first person memory")]
    fn the_memory_is_the_sessions() {
        let mut world = Probe::new();
        world.players.slots[SLOT.index()]
            .as_mut()
            .expect("the player")
            .state_memory = None;
        let _ = memory(&world, SLOT);
    }

    #[test]
    fn the_memory_is_the_players() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).pitch = 3.5;
        assert_eq!(memory(&world, SLOT).pitch, 3.5);
    }

    #[test]
    fn the_empty_hold_changes_nothing() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).pitch = 3.5;
        hold_nothing(&mut world, SLOT, 1);
        hold_nothing(&mut world, SLOT, 0);
        assert_eq!(memory(&world, SLOT).pitch, 3.5);
    }

    #[test]
    fn the_part_two_states_and_interrupts_are_the_tables_numbers() {
        let states = [
            (states::RAISED, 0xCB),
            (states::DRONE, 0xCD),
            (states::DRONE_LOWERED, 0xCE),
            (states::REST, 0xCF),
            (states::LOCKED, 0xD0),
            (states::CLOCKWORK, 0x139),
            (states::DETONATE, 0xA1),
        ];
        for (state, number) in states {
            assert_eq!(state, PlayerStateId(number));
        }
        assert_eq!(interrupts::HIT_1F.0, 0x1F);
        assert_eq!(interrupts::VIEW_DIALOG.0, 0x64);
        assert_eq!(interrupts::AMMO_PICKUP.0, 0x7D);
        assert_eq!(interrupts::REVIVE.0, 0x83);
        assert_eq!(interrupts::CLOCKWORK_LAUNCH.0, 0x8E);
    }
}
