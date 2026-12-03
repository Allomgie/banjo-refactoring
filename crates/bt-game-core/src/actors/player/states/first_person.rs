//! `actors::player::states::first_person` (TU `bs/firstp.c`, overlay `bsfirstp`): the first person
//! of Banjo-Kazooie, twenty states of the class 5.
//!
//! Declared empty by wave 4d's step 4d-0 (the five submodule lines below); the plans
//! `plans/4d/s5/first_person.md` and its five unit plans fill it. Wave 4d's step K-S5 added
//! the group's shared types (T1 to T9 of the core's plan) below the submodule lines and ported
//! the core's functions the cycle calls forward: [`FirstPersonTables::profile`],
//! [`FirstPersonTables::view_data`], [`play_reaction`] and [`reset_view_state`].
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

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::effects::sounds::{SoundsBounds, play_voice_with_volume};
use crate::actors::player::states::memory::StateMemory;
use crate::actors::player::{InterruptId, PlayerSlot, PlayersState};
use bt_core::math::vec3::Vec3;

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
}
