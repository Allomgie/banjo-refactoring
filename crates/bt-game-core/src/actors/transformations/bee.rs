//! The bee's sting and wing-sound blocks (`BeeForm`, `BeeBuzz`) and the functions of the
//! overlays `babee` (`ba/bee.c`) and `babuzz` (`ba/buzz.c`) that work on them.
//!
//! The sting is a stack of two settings (speed, cooldown, range) with a cooldown: the session
//! resets it ([`BeeForm::reset_sting`]), the states push and pop the stack and set the entry in
//! force, and each frame counts the cooldown down ([`BeeForm::update`]). A sting
//! ([`sting`]) that finds the cooldown run out adds the setting's cooldown, plays its sound and
//! queues [`fire_stinger`] for the end of the frame; that hook aims at the lock-on target or
//! along the egg-aim direction, puffs at the muzzle and hands the stinger to its kind
//! ([`StingServices::launch_stinger`]). The wing buzz is one looping sound whose pitch and volume
//! glide to targets ([`start_buzz`], [`update_buzz`], [`stop_buzz`]).
//!
//! # Provenance
//!
//! - `babee_entrypoint_0` and `babuzz_entrypoint_0` (the two blocks' sizes) are dropped (G2,
//!   D-20); [`BeeForm`] and [`BeeBuzz`] carry their aliases.
//! - The stack's index is a byte that the two steps count down and up without a test (it wraps
//!   as the original's byte); only the reads of the entry in force test it
//!   ([`BeeForm::current`], [`BeeForm::set_sting`]).
//! - The session's reset sets the index, the cooldown and entry 0 only (Q-4dT2-11); entry 1 keeps
//!   what it had.
//! - The frame's time step is a value the block's update and the glide take (Q-4dT2-14); the
//!   original reads it where it needs it, and the adapter lets that read run.
//! - The two particle scripts and the one sound script the bee uses are overlay data
//!   (`D_80800390_babee`, `D_808003BC_babee`): the module names them by symbol (G10), places in
//!   the tables the world loads ([`MUZZLE_PUFF`], [`STING_SOUND`]).
//!
//! # Glitch candidates
//!
//! - The index beyond the stack ("bee sting: settings index beyond the stack"): the original
//!   reads past the block (Q-4dT2-10, DEVIATIONS row).
//! - The deferred hook's empty slot ("bee sting: the deferred fire finds no player in the slot
//!   n"): the original reads through NULL (Q-4dT2-10, DEVIATIONS row).

pub mod states;
pub mod stinger;

use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use crate::actors::player::{AnchorId, PlayerSlot, PlayersState};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::fraction_of_period;
use bt_core::math::vec3::{self, Vec3};

/// One entry of the bee's sting settings (0xC bytes of `BaBee`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StingSettings {
    pub speed: f32,    // +0x00
    pub cooldown: f32, // +0x04
    pub range: f32,    // +0x08
}

/// T2. +0x1C, `BaBee` (0x20 bytes, `ba/bee.c`): the bee's sting. Owner: group T2; no other user.
#[doc(alias = "babee_entrypoint_0")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeeForm {
    /// +0x00: a stack of two settings; `index` is the one in force.
    pub settings: [StingSettings; 2],
    /// +0x18: the seconds until the next sting.
    pub cooldown: f32,
    /// +0x1C: entry points 5 and 6 count it down and up without a test (wraps as the original's byte).
    pub index: u8,
}

/// T3. +0x34, `BaBuzz` (0x18 bytes, `ba/buzz.c`): the bee's wing sound. Owner: group T2; no other user.
#[doc(alias = "babuzz_entrypoint_0")]
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BeeBuzz {
    /// +0x00: the sound source (`bt_audio::sfx`'s id; 0 is none, as the lower crate has it).
    pub source: SourceId,
    pub pitch: f32,         // +0x04
    pub volume: i32,        // +0x08
    pub target_pitch: f32,  // +0x0C
    pub target_volume: i32, // +0x10
    pub time: f32,          // +0x14
}

/// The sting's speed after a reset (a literal of the code).
const FIRST_SPEED: f32 = 1500.0;
/// The sting's cooldown after a reset, in seconds (a literal of the code).
const FIRST_COOLDOWN: f32 = 0.5;
/// The sting's range after a reset (a literal of the code).
const FIRST_RANGE: f32 = 3000.0;
/// The bone of the model the muzzle sits at while the lock-on shows the bee (a literal of the
/// code).
const MUZZLE_BONE: i32 = 4;
/// How far the egg-aim direction is scaled before the muzzle moves along it.
const AIM_REACH: f32 = 100.0;
/// How far ahead of the muzzle the puff appears when the stinger flies along the egg aim.
const AIMED_PUFF_OFFSET: f32 = 80.0;
/// The channel pool the sting's sound plays in (a literal of the code).
pub const STING_POOL: i32 = 0xB;
/// The pan mode the sting's sound plays with (a literal of the code).
pub const STING_PAN: i32 = -1;

/// The muzzle's puff (`D_80800390_babee`): a place in the table of particle scripts the world
/// loads (O14, G10).
pub const MUZZLE_PUFF: ParticleScriptRef = ParticleScriptRef(0);
/// The sting's sound (`D_808003BC_babee`): a place in the table of sound scripts the world loads
/// (O14, G10).
pub const STING_SOUND: SoundScriptRef = SoundScriptRef(0);

/// The wing buzz's sound (a literal of the code).
const BUZZ_SOUND: i32 = 0x49B;
/// The release policy of the buzz's source (a literal of the code).
const BUZZ_POLICY: i32 = 2;
/// The pitch the buzz starts at and glides to (a literal of the code).
const BUZZ_FIRST_PITCH: f32 = 1.0;
/// The volume the buzz starts at and glides to (a literal of the code).
const BUZZ_FIRST_VOLUME: i32 = 8000;
/// How fast the pitch glides to its target, per second (a literal of the code).
const PITCH_RATE: f32 = 0.3;
/// How fast the volume glides to its target, per second (a literal of the code).
const VOLUME_RATE: f32 = 100.0;
/// The period of the wobble, in seconds (a literal of the code).
const WOBBLE_PERIOD: f32 = 0.7;
/// The wobble's amplitude, peak to peak (a literal of the code).
const WOBBLE_SPAN: f32 = 0.04;

impl BeeForm {
    /// The entry in force.
    ///
    /// # Panics
    ///
    /// "bee sting: settings index beyond the stack" when the index is beyond 1 (the original
    /// reads past the block; a glitch candidate, Q-4dT2-10).
    pub fn current(&self) -> &StingSettings {
        self.settings
            .get(usize::from(self.index))
            .expect("bee sting: settings index beyond the stack")
    }

    /// The entry in force, to change.
    ///
    /// # Panics
    ///
    /// As [`current`](Self::current).
    fn current_mut(&mut self) -> &mut StingSettings {
        self.settings
            .get_mut(usize::from(self.index))
            .expect("bee sting: settings index beyond the stack")
    }

    /// The session's reset: the index, the cooldown and entry 0 only (Q-4dT2-11).
    #[doc(alias = "babee_entrypoint_4")]
    pub fn reset_sting(&mut self) {
        self.index = 0;
        self.cooldown = 0.0;
        self.settings[0].range = FIRST_RANGE;
        self.settings[0].cooldown = FIRST_COOLDOWN;
        self.settings[0].speed = FIRST_SPEED;
    }

    /// Takes the entry below the one in force, without a test: the byte wraps.
    #[doc(alias = "babee_entrypoint_5")]
    pub fn pop_sting(&mut self) {
        self.index = self.index.wrapping_sub(1);
    }

    /// Takes the entry above the one in force, without a test: the byte wraps.
    #[doc(alias = "babee_entrypoint_6")]
    pub fn push_sting(&mut self) {
        self.index = self.index.wrapping_add(1);
    }

    /// Sets the entry in force.
    ///
    /// # Panics
    ///
    /// As [`current`](Self::current).
    #[doc(alias = "babee_entrypoint_7")]
    pub fn set_sting(&mut self, speed: f32, cooldown: f32, range: f32) {
        let entry = self.current_mut();
        entry.speed = speed;
        entry.cooldown = cooldown;
        entry.range = range;
    }

    /// Counts the cooldown down by the frame's time step while it is above 0.
    #[doc(alias = "babee_entrypoint_8")]
    pub fn update(&mut self, frame_time: f32) {
        if 0.0 < self.cooldown {
            self.cooldown -= frame_time;
        }
    }
}

impl BeeBuzz {
    /// Sets the pitch the buzz glides to.
    #[doc(alias = "babuzz_entrypoint_4")]
    pub fn set_target_pitch(&mut self, target_pitch: f32) {
        self.target_pitch = target_pitch;
    }

    /// Sets the volume the buzz glides to. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "babuzz_entrypoint_5")]
    pub fn set_target_volume(&mut self, target_volume: i32) {
        self.target_volume = target_volume;
    }
}

/// What the bee's functions ask of the world besides the players: the deferred queue, the
/// aim, the muzzle and the sting's sound. Each method is a service of another unit that the
/// world answers with that unit's function; the trait is narrow so that the oracle's adapter
/// implements only what the bee asks.
pub trait StingServices: PlayersState {
    /// `_chbaddiesetup_entrypoint_1`. Queues a deferred call of a hook with the player's slot.
    fn defer_call(&mut self, hook: DeferredHook<Self>, player: PlayerSlot);

    /// `func_8009C128`. Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;

    /// `func_8010D930(0xB, -1, position, D_808003BC_babee)`. Plays the sting's sound
    /// ([`STING_POOL`], [`STING_PAN`], [`STING_SOUND`]) at a position.
    fn play_sting_sound(&mut self, position: &Vec3);

    /// `func_80092CDC(player, out, 4)`. Where the model's bone 4 is (the zero vector when the
    /// model does not move it): the lock-on's muzzle.
    fn muzzle_bone(&mut self, player: PlayerSlot, bone: i32) -> Vec3;

    /// `func_80092EB0`. The model's byte +0x18, as it is.
    fn model_shown_in_own_view(&mut self, player: PlayerSlot) -> i32;

    /// `player_isStable`. Whether the player stands on a floor.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;

    /// `func_8009BFCC`. The player's pitch, in degrees.
    fn pitch_of(&mut self, player: PlayerSlot) -> f32;

    /// `yaw_get`. The player's yaw, in degrees.
    fn yaw_of(&mut self, player: PlayerSlot) -> f32;

    /// `func_800F3BD0`. One of the player's anchors.
    fn anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3;

    /// `_baeggfire_entrypoint_3`. Where a shot starts and where it goes, from the egg cursor
    /// through the view.
    fn shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3);

    /// `_baeggcursor_entrypoint_8`. Pulses the egg cursor.
    fn pulse_egg_cursor(&mut self, player: PlayerSlot);

    /// `func_800BBCB8(position, 0, 1.0, 1, script)`. Creates the puff of a particle script at a
    /// position.
    fn create_puff(&mut self, position: &Vec3, script: ParticleScriptRef);

    /// `_chstinger_entrypoint_0` ([`stinger::spawn_stinger`]). Launches a stinger from `muzzle`;
    /// `origin` is where the shot came from (a wall between it and the muzzle pulls the stinger
    /// back), `range` and `slot` configure its homing.
    fn launch_stinger(
        &mut self,
        muzzle: &Vec3,
        origin: &Vec3,
        direction: &Vec3,
        range: f32,
        slot: PlayerSlot,
    );
}

/// Spawns the muzzle's puff, pushed out by `offset` along `direction`
/// (`func_80800008_babee`).
#[doc(alias = "func_80800008_babee")]
pub fn spawn_muzzle_puff<W: StingServices>(
    world: &mut W,
    muzzle: &Vec3,
    direction: &Vec3,
    offset: f32,
) {
    let mut position = Vec3::ZERO;
    vec3::set_length_into(&mut position, direction, offset);
    vec3::add_assign(&mut position, muzzle);
    world.create_puff(&position, MUZZLE_PUFF);
}

/// The deferred fire of a sting (`babee_entrypoint_1`): word 0 is the player's slot. With the
/// lock-on showing the bee the stinger flies in the direction the player faces, else along the
/// egg aim; the settings in force give the speed and the range.
///
/// # Panics
///
/// "bee sting: the deferred fire finds no player in the slot n" for an empty slot (the original
/// reads through NULL; a glitch candidate, Q-4dT2-10), "bee sting: the deferred fire carries no
/// slot" for a call without the word, and as [`BeeForm::current`].
#[doc(alias = "babee_entrypoint_1")]
pub fn fire_stinger<W: StingServices>(world: &mut W, words: &[u32]) {
    let slot = words
        .first()
        .copied()
        .expect("bee sting: the deferred fire carries no slot");
    let player = PlayerSlot(slot as i32);
    let settings = *world
        .players()
        .get(player)
        .unwrap_or_else(|| {
            panic!("bee sting: the deferred fire finds no player in the slot {slot}")
        })
        .bee
        .current();
    let mut muzzle = world.muzzle_bone(player, MUZZLE_BONE);
    let has_target = vec3::is_nonzero(&muzzle);
    let shown = world.model_shown_in_own_view(player);
    let mut direction = Vec3::ZERO;
    let origin;
    if has_target && shown != 0 {
        let pitch = if world.is_stable(player) {
            0.0
        } else {
            -world.pitch_of(player)
        };
        origin = world.anchor_position(player, AnchorId::HEAD);
        let yaw = world.yaw_of(player);
        vec3::set_direction(&mut direction, pitch, yaw, settings.speed);
        spawn_muzzle_puff(world, &muzzle, &direction, 0.0);
    } else {
        let (aim, aimed) = world.shot_ray(player);
        origin = aim;
        direction = aimed;
        vec3::set_length(&mut direction, AIM_REACH);
        vec3::add(&mut muzzle, &origin, &direction);
        vec3::set_length(&mut direction, settings.speed);
        world.pulse_egg_cursor(player);
        spawn_muzzle_puff(world, &muzzle, &direction, AIMED_PUFF_OFFSET);
    }
    world.launch_stinger(&muzzle, &origin, &direction, settings.range, player);
}

/// Stings when the cooldown has run out (`babee_entrypoint_2`): adds the setting's cooldown,
/// plays the sound at the player and queues the fire for the end of the frame.
///
/// # Panics
///
/// As [`BeeForm::current`], and for an empty slot.
#[doc(alias = "babee_entrypoint_2")]
pub fn sting<W: StingServices>(world: &mut W, player: PlayerSlot) {
    let bee = &mut world.player_mut(player).bee;
    // The test is "not above 0": a NaN cooldown fires, as the original's.
    let cooling_down = 0.0 < bee.cooldown;
    if !cooling_down {
        let added = bee.current().cooldown;
        bee.cooldown += added;
        let position = world.player_position(player);
        world.play_sting_sound(&position);
        // The queue is told the player's own slot word (+0x184), as the original's.
        let slot = world.player(player).slot;
        world.defer_call(fire_stinger::<W>, slot);
    }
}

/// Ends the sting's session (`babee_entrypoint_3`): the original's function is empty and its
/// caller still calls it (G3).
#[doc(alias = "babee_entrypoint_3")]
pub fn end_sting<W: StingServices>(_world: &mut W, _player: PlayerSlot) {}

/// What the wing buzz asks of the world: the sound sources and the frame's time step. The
/// methods are the sound world's.
pub trait BuzzServices: PlayersState {
    /// `func_800C2E04`. Takes a source; [`SourceId::NONE`] when the pool is full.
    fn allocate_source(&mut self) -> SourceId;

    /// `func_800C301C`. Sets a source's sound.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);

    /// `func_800C330C`. Sets a source's release policy, by the bits of the policy's type.
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);

    /// `func_800C31DC`. Sets a source's pitch.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);

    /// `func_800C3058`. Sets a source's volume.
    fn set_source_volume(&mut self, source: SourceId, volume: u32);

    /// `func_800C3BDC`. Starts a source's voice.
    fn play_source(&mut self, source: SourceId);

    /// `func_800C2FDC`. Finishes a source.
    fn finish_source(&mut self, source: SourceId);

    /// `func_800D8FF8`. The frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
}

/// Stops the buzz (`babuzz_entrypoint_1`): finishes the source and forgets it.
#[doc(alias = "babuzz_entrypoint_1")]
pub fn stop_buzz<W: BuzzServices>(world: &mut W, player: PlayerSlot) {
    let source = world.player(player).buzz.source;
    world.finish_source(source);
    world.player_mut(player).buzz.source = SourceId::NONE;
}

/// Starts the buzz (`babuzz_entrypoint_2`): a new source with the buzz's sound at the first pitch
/// and volume, the time 0.
#[doc(alias = "babuzz_entrypoint_2")]
pub fn start_buzz<W: BuzzServices>(world: &mut W, player: PlayerSlot) {
    let source = world.allocate_source();
    {
        let buzz = &mut world.player_mut(player).buzz;
        buzz.source = source;
        buzz.pitch = BUZZ_FIRST_PITCH;
        buzz.target_pitch = BUZZ_FIRST_PITCH;
        buzz.volume = BUZZ_FIRST_VOLUME;
        buzz.target_volume = BUZZ_FIRST_VOLUME;
    }
    world.set_source_sound(source, BUZZ_SOUND);
    world.set_source_release_policy(source, BUZZ_POLICY);
    world.set_source_pitch(source, BUZZ_FIRST_PITCH);
    world.set_source_volume(source, BUZZ_FIRST_VOLUME as u32);
    world.player_mut(player).buzz.time = 0.0;
}

/// One frame of the buzz (`babuzz_entrypoint_3`): the time runs, the pitch and the volume glide to
/// their targets, the source gets the pitch with the wobble and the volume, and starts.
///
/// # Panics
///
/// As [`truncate_to_i32`] for the volume's conversion back to an integer (the console stops
/// there; the volume stays within the integer range while its targets do).
#[doc(alias = "babuzz_entrypoint_3")]
pub fn update_buzz<W: BuzzServices>(world: &mut W, player: PlayerSlot) {
    let frame_time = world.frame_delta();
    let buzz = &mut world.player_mut(player).buzz;
    buzz.time += frame_time;
    buzz.pitch = approach(buzz.pitch, buzz.target_pitch, PITCH_RATE, frame_time);
    buzz.volume = truncate_to_i32(approach(
        buzz.volume as f32,
        buzz.target_volume as f32,
        VOLUME_RATE,
        frame_time,
    ));
    let (source, pitch, volume, time) = (buzz.source, buzz.pitch, buzz.volume, buzz.time);
    world.set_source_pitch(source, pitch + buzz_wobble(time));
    world.set_source_volume(source, volume as u32);
    world.play_source(source);
}

/// The buzz's pitch wobble: a triangle wave of the time (`func_80800008_babuzz`), from -0.02 to
/// 0.02.
#[doc(alias = "func_80800008_babuzz")]
pub fn buzz_wobble(time: f32) -> f32 {
    let mut wave = fraction_of_period(time, WOBBLE_PERIOD);
    wave *= 2.0;
    if 1.0 <= wave {
        wave = 2.0 - wave;
    }
    wave -= 0.5;
    wave * WOBBLE_SPAN
}

/// Moves `value` towards `target` by `rate` per second, and not beyond it
/// (`func_80800074_babuzz`).
#[doc(alias = "func_80800074_babuzz")]
pub fn approach(mut value: f32, target: f32, rate: f32, frame_time: f32) -> f32 {
    if value < target {
        value += frame_time * rate;
        if target < value {
            value = target;
        }
    } else {
        value -= frame_time * rate;
        if value < target {
            value = target;
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// A world with players and no services: every service is unreached.
    #[derive(Default)]
    struct Probe {
        players: Players<Probe>,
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

    impl StingServices for Probe {
        fn defer_call(&mut self, _: DeferredHook<Self>, _: PlayerSlot) {
            unreachable!()
        }
        fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!()
        }
        fn play_sting_sound(&mut self, _: &Vec3) {
            unreachable!()
        }
        fn muzzle_bone(&mut self, _: PlayerSlot, _: i32) -> Vec3 {
            unreachable!()
        }
        fn model_shown_in_own_view(&mut self, _: PlayerSlot) -> i32 {
            unreachable!()
        }
        fn is_stable(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn pitch_of(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
        fn yaw_of(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
        fn anchor_position(&mut self, _: PlayerSlot, _: AnchorId) -> Vec3 {
            unreachable!()
        }
        fn shot_ray(&mut self, _: PlayerSlot) -> (Vec3, Vec3) {
            unreachable!()
        }
        fn pulse_egg_cursor(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn create_puff(&mut self, _: &Vec3, _: ParticleScriptRef) {
            unreachable!()
        }
        fn launch_stinger(&mut self, _: &Vec3, _: &Vec3, _: &Vec3, _: f32, _: PlayerSlot) {
            unreachable!()
        }
    }

    fn form() -> BeeForm {
        let mut bee = BeeForm::default();
        bee.settings[0] = StingSettings {
            speed: 1.0,
            cooldown: 2.0,
            range: 3.0,
        };
        bee.settings[1] = StingSettings {
            speed: 4.0,
            cooldown: 5.0,
            range: 6.0,
        };
        bee
    }

    #[test]
    fn the_reset_clears_the_index_and_the_cooldown_and_sets_the_first_entry() {
        let mut bee = form();
        bee.index = 1;
        bee.cooldown = 9.0;
        bee.reset_sting();
        assert_eq!(bee.index, 0);
        assert_eq!(bee.cooldown, 0.0);
        assert_eq!(
            bee.settings[0],
            StingSettings {
                speed: FIRST_SPEED,
                cooldown: FIRST_COOLDOWN,
                range: FIRST_RANGE,
            }
        );
        assert_eq!(
            bee.settings[1].speed, 4.0,
            "the second entry keeps what it had"
        );
    }

    #[test]
    fn the_steps_count_the_index_without_a_test_and_wrap() {
        let mut bee = form();
        bee.pop_sting();
        assert_eq!(bee.index, 255);
        bee.push_sting();
        assert_eq!(bee.index, 0);
        bee.push_sting();
        assert_eq!(bee.index, 1);
    }

    #[test]
    fn the_entry_in_force_is_the_one_at_the_index() {
        let mut bee = form();
        bee.settings[1] = StingSettings {
            speed: 7.0,
            cooldown: 8.0,
            range: 9.0,
        };
        bee.index = 1;
        assert_eq!(*bee.current(), bee.settings[1]);
        bee.index = 0;
        assert_eq!(*bee.current(), bee.settings[0]);
        assert_ne!(bee.settings[0], bee.settings[1]);
    }

    #[test]
    fn the_setter_writes_the_entry_in_force() {
        let mut bee = form();
        bee.index = 1;
        bee.set_sting(7.0, 8.0, 9.0);
        assert_eq!(bee.settings[0].speed, 1.0);
        assert_eq!(
            bee.settings[1],
            StingSettings {
                speed: 7.0,
                cooldown: 8.0,
                range: 9.0,
            }
        );
    }

    #[test]
    #[should_panic(expected = "settings index beyond the stack")]
    fn an_index_beyond_the_stack_has_no_entry() {
        let mut bee = form();
        bee.index = 2;
        bee.set_sting(1.0, 1.0, 1.0);
    }

    #[test]
    fn the_cooldown_counts_down_only_while_above_zero() {
        let mut bee = form();
        bee.cooldown = 0.5;
        bee.update(0.25);
        assert_eq!(bee.cooldown, 0.25);
        bee.cooldown = 0.0;
        bee.update(0.25);
        assert_eq!(bee.cooldown, 0.0);
        bee.cooldown = -1.0;
        bee.update(0.25);
        assert_eq!(bee.cooldown, -1.0);
        bee.cooldown = f32::NAN;
        bee.update(0.25);
        assert!(bee.cooldown.is_nan());
    }

    #[test]
    fn the_targets_are_stored_as_they_come() {
        let mut buzz = BeeBuzz::default();
        buzz.set_target_pitch(2.5);
        buzz.set_target_volume(-7);
        assert_eq!(buzz.target_pitch, 2.5);
        assert_eq!(buzz.target_volume, -7);
    }

    #[test]
    fn the_wobble_is_a_triangle_wave_of_two_hundredths_each_way() {
        assert_eq!(buzz_wobble(0.0), -0.02);
        assert!((buzz_wobble(0.35) - 0.02).abs() < 1e-6);
        assert!((buzz_wobble(0.7) + 0.02).abs() < 1e-6);
    }

    #[test]
    fn the_glide_stops_at_the_target_from_either_side() {
        assert_eq!(approach(0.0, 1.0, 0.3, 0.5), 0.15);
        assert_eq!(approach(0.9, 1.0, 0.3, 0.5), 1.0);
        assert_eq!(approach(1.0, 0.0, 0.3, 0.5), 1.0 - 0.5 * 0.3);
        assert_eq!(approach(0.1, 0.0, 0.3, 0.5), 0.0);
        assert_eq!(approach(1.0, 1.0, 0.3, 0.5), 1.0);
    }

    #[test]
    #[should_panic(expected = "the deferred fire carries no slot")]
    fn the_deferred_fire_needs_a_slot() {
        fire_stinger(&mut Probe::default(), &[]);
    }

    #[test]
    #[should_panic(expected = "finds no player in the slot 3")]
    fn the_deferred_fire_needs_a_player_in_the_slot() {
        let mut world = Probe::default();
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        fire_stinger(&mut world, &[3]);
    }
}
