//! The submarine's block (`SubmarineForm`) and the functions of the overlay `basub`
//! (`ba/sub.c`) that work on it.
//!
//! The block holds the boost, the engine's sound, the fins and the propeller, the sonar's
//! cooldown, the torpedoes alive and the torpedo burst. Each frame ([`update_submarine_form`])
//! counts the boost and the cooldown down, turns the propeller, glides the fins to their target,
//! moves the engine's sound to the player and runs the burst ([`update_burst`]). A torpedo that the
//! player queues ([`SubmarineForm::queue_torpedo`]) waits a short window for the burst's next
//! shot; a shot ([`set_burst_state`] with [`TorpedoBurst::FIRING`]) plays the launch sound and
//! queues [`fire_torpedo`] for the end of the frame, which aims, hands the torpedo to its unit
//! ([`SubmarineServices::spawn_torpedo`]) and lists it ([`SubmarineForm::track_torpedo`]). The
//! torpedo calls [`torpedo_gone`] when it ends. The sonar ping ([`ping`]) plays its sound and
//! queues [`spawn_ping_later`].
//!
//! # Provenance
//!
//! - `basub_entrypoint_0` (the block's size) is dropped (G2, D-20); [`SubmarineForm`] carries
//!   its alias.
//! - The functions that other units' world calls are services of the narrow trait
//!   [`SubmarineServices`] (the torpedo's and the ping's units are not ported yet; coordinator
//!   rule 12), one method per callee of the original.
//! - The block is a pointer to a heap block in the original; here it is the player's field.
//! - The time step is read where the original reads it (`func_800D8FF8`), so a frame's calls
//!   stay in the original's order.
//! - The sounds the block plays are overlay data by symbol (`D_80800C10_basub`,
//!   `D_80800C24_basub`, `D_80800C30_basub`): places in the tables the world loads
//!   ([`BLAST_SOUND`], [`LAUNCH_SOUND`], [`ENGINE_SOUND`]).
//!
//! # Glitch candidates
//!
//! - A deferred call whose slot holds no player ("submarine: the deferred ping finds no player in
//!   the slot n", "submarine: the deferred torpedo finds no player in the slot n"): the original
//!   reads through NULL (DEVIATIONS row).
//! - The owner callback of a torpedo for a slot without a player ("submarine: a torpedo's owner
//!   is gone, no player in the slot n"): the same.
//! - A model without bone overrides ("submarine: the player's model has no bone overrides"):
//!   the original hands NULL to the weight setter and writes through it.

use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{BoneOverridesRef, SoundScriptRef};
use crate::actors::player::{AnchorId, PlayerSlot, PlayersState};
use bt_audio::sfx::SourceId;
use bt_core::math::scalar::approach;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::countdown_step;

/// The channel pool of the launch sound and of the blast (literals of the code).
const SOUND_POOL_LAUNCH: i32 = 0xB;
/// The channel pool of the torpedo's blast.
const SOUND_POOL_BLAST: i32 = 6;
/// The pan mode of both sounds.
const SOUND_PAN: i32 = -1;
/// The ping's sound (a literal of the code).
const PING_SOUND: i32 = 0x52A;
/// The ping's volume.
const PING_VOLUME: i32 = 0x7FFF;
/// The sonar's cooldown after a ping, in seconds.
const PING_COOLDOWN: f32 = 3.0;
/// How long a queued torpedo waits for the burst, in seconds.
const QUEUE_WINDOW: f32 = 0.35;
/// The most torpedoes alive and queued together.
const TORPEDO_LIMIT: i32 = 10;
/// The model bone the torpedoes leave from (the muzzle) and the anchor the aimed shot starts at.
const MUZZLE_BONE: i32 = 5;
/// How far the aim direction is scaled before the muzzle moves along it.
const AIM_REACH: f32 = 100.0;
/// The propeller's bone.
const PROPELLER_BONE: u8 = 0x2A;
/// The two fins' bones.
const FIN_BONES: [u8; 2] = [0x41, 0x43];
/// The fins' speed in degrees per second.
const FIN_RATE: f32 = 450.0;
/// The speed of the torpedoes in the minisub challenge and in the normal game.
const FAST_SPEED: f32 = 3000.0;
const NORMAL_SPEED: f32 = 1500.0;
/// The burst's size in the challenge and in the normal game.
const FAST_BURST: u8 = 6;
const NORMAL_BURST: u8 = 3;
/// The pause before a burst and the time between two shots.
const BURST_DELAY: f32 = 0.8;
const SHOT_INTERVAL: f32 = 0.28;

/// The torpedo's blast (`D_80800C10_basub`): a place in the table of sound scripts the world
/// loads (O14, G10).
pub const BLAST_SOUND: SoundScriptRef = SoundScriptRef(0);
/// The launch (`D_80800C24_basub`).
pub const LAUNCH_SOUND: SoundScriptRef = SoundScriptRef(1);
/// The engine's looping sound (`D_80800C30_basub`).
pub const ENGINE_SOUND: SoundScriptRef = SoundScriptRef(2);

/// T7. +0x130 (0x6C bytes, `ba/sub.c`): the submarine. Owner: group T3; no other user.
/// The fields are T3's §4 (P2-124).
#[doc(alias = "basub_entrypoint_0")]
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SubmarineForm {
    /// +0x00: the boost's speed cap.
    pub boost_speed: f32,
    /// +0x04: the boost's time left.
    pub boost_left: f32,
    /// +0x08: the boost's duration.
    pub boost_duration: f32,
    /// +0x0C: the engine's looping sound (none after the leave).
    pub engine_source: SourceId,
    /// +0x10: the engine sound's pitch.
    pub engine_pitch: f32,
    /// +0x14: the fins' angle (bones 0x41 and 0x43).
    pub fin_angle: f32,
    /// +0x18: the fins' target angle.
    pub fin_target: f32,
    /// +0x1C: the sonar's cooldown.
    pub ping_cooldown: f32,
    /// +0x20: the propeller's angle (bone 0x2A).
    pub propeller_angle: f32,
    /// +0x24: the propeller's spin in degrees per second.
    pub propeller_speed: f32,
    /// +0x28: the torpedoes alive (kept by [`SubmarineForm::track_torpedo`] and
    /// [`SubmarineForm::untrack_torpedo`]).
    pub torpedo_count: i32,
    /// +0x2C: the torpedoes alive \[O4\].
    pub torpedoes: [Option<MarkerId>; 10],
    /// +0x54: the burst's timer.
    pub burst_timer: f32,
    /// +0x58: the queue's window: when it runs out, the queue empties.
    pub queue_window: f32,
    /// +0x5C: the shots left in the burst.
    pub shots_left: u8,
    /// +0x5D.
    pub burst_state: TorpedoBurst,
    /// +0x5E: the torpedoes queued.
    pub queued: u8,
    /// +0x5F: the torpedoes of a burst.
    pub burst_size: u8,
    /// +0x60: the pause before a burst.
    pub burst_delay: f32,
    /// +0x64: the time between two shots.
    pub shot_interval: f32,
    /// +0x68: the torpedo's launch speed.
    pub torpedo_speed: f32,
}

/// T3 `submarine_component.md`: the torpedo burst's state \[O2: the readers test 1 and 2\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TorpedoBurst(pub u8);

impl TorpedoBurst {
    /// Waiting for a queued torpedo.
    pub const READY: Self = Self(1);
    /// Firing a burst.
    pub const FIRING: Self = Self(2);
}

impl SubmarineForm {
    /// Takes the first empty slot and counts it; nothing when all ten are taken.
    #[doc(alias = "func_80800254_basub")]
    pub fn track_torpedo(&mut self, torpedo: MarkerId) {
        if let Some(slot) = self.torpedoes.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(torpedo);
            self.torpedo_count += 1;
        }
    }

    /// Empties the first slot holding the torpedo and counts it down; nothing when none does.
    #[doc(alias = "func_80800358_basub")]
    pub fn untrack_torpedo(&mut self, torpedo: MarkerId) {
        if let Some(slot) = self
            .torpedoes
            .iter_mut()
            .find(|slot| **slot == Some(torpedo))
        {
            *slot = None;
            self.torpedo_count -= 1;
        }
    }

    /// All ten slots empty, the count 0.
    #[doc(alias = "func_808004C8_basub")]
    pub fn clear_torpedoes(&mut self) {
        self.torpedoes = [None; 10];
        self.torpedo_count = 0;
    }

    /// The boost's cap while it runs, else 0.
    #[doc(alias = "basub_entrypoint_2")]
    pub fn boost_speed(&self) -> f32 {
        if self.boost_left > 0.0 {
            return self.boost_speed;
        }
        0.0
    }

    /// Starts a boost unless one runs.
    #[doc(alias = "basub_entrypoint_3")]
    pub fn start_boost(&mut self, speed: f32, duration: f32) {
        // The test is "not above 0": a NaN time left starts a boost, as the original's.
        let running = self.boost_left > 0.0;
        if !running {
            self.boost_speed = speed;
            self.boost_left = duration;
            self.boost_duration = self.boost_left;
        }
    }

    /// One more torpedo queued while fewer than ten are alive or queued (the caller's speed is
    /// not read).
    #[doc(alias = "basub_entrypoint_8")]
    pub fn queue_torpedo(&mut self) {
        let queued = self.queued;
        if self.torpedo_count + i32::from(queued) < TORPEDO_LIMIT {
            self.queued = queued.wrapping_add(1);
            self.queue_window = QUEUE_WINDOW;
        }
    }

    /// Sets the engine sound's pitch.
    #[doc(alias = "basub_entrypoint_11")]
    pub fn set_engine_pitch(&mut self, pitch: f32) {
        self.engine_pitch = pitch;
    }

    /// Sets the fins' target angle. \[D\] the original is declared `int` and has no `return`.
    #[doc(alias = "basub_entrypoint_12")]
    pub fn set_fin_target(&mut self, angle: f32) {
        self.fin_target = angle;
    }

    /// Sets the propeller's spin.
    #[doc(alias = "basub_entrypoint_13")]
    pub fn set_propeller_speed(&mut self, speed: f32) {
        self.propeller_speed = speed;
    }

    /// The torpedoes' speed and burst: fast (the minisub challenge) or normal. \[D\] the original
    /// is declared `int` and has no `return`.
    #[doc(alias = "basub_entrypoint_15")]
    pub fn set_torpedo_mode(&mut self, fast: bool) {
        if fast {
            self.torpedo_speed = FAST_SPEED;
            self.burst_size = FAST_BURST;
        } else {
            self.torpedo_speed = NORMAL_SPEED;
            self.burst_size = NORMAL_BURST;
        }
        self.burst_delay = BURST_DELAY;
        self.shot_interval = SHOT_INTERVAL;
    }
}

/// The owner callback a torpedo calls with its marker, a message and the word it was given.
pub type TorpedoOwnerHook<W> = fn(&mut W, MarkerId, Message, i32);

/// What the block's functions ask of the rest of the game: one call of the original each (the
/// original's callee in the method's doc). The torpedo's and the sonar ping's units are later
/// units; the world answers their calls with those units' functions.
pub trait SubmarineServices: PlayersState {
    /// `func_800D8FF8`. The frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_8009C128`. Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80092CDC`. Where a bone of the model is (the zero vector when the model does not move it).
    fn muzzle_bone(&mut self, player: PlayerSlot, bone: i32) -> Vec3;
    /// `func_80092EB0`. The model's byte +0x18, as it is.
    fn model_shown_in_own_view(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F3BD0`. One of the player's anchors.
    fn anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3;
    /// `func_8009BFCC`. The player's pitch, in degrees.
    fn pitch_of(&mut self, player: PlayerSlot) -> f32;
    /// `yaw_get`. The player's yaw, in degrees.
    fn yaw_of(&mut self, player: PlayerSlot) -> f32;
    /// `_baeggfire_entrypoint_3`. Where a shot starts and where it goes.
    fn shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `_baeggcursor_entrypoint_8`. Pulses the egg cursor.
    fn pulse_egg_cursor(&mut self, player: PlayerSlot);
    /// `func_800964DC`. The height of the water at the player.
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    /// `_chtorpedo_entrypoint_0`. Spawns a torpedo; `owner` is called with `slot` when it ends.
    fn spawn_torpedo(
        &mut self,
        muzzle: &Vec3,
        aim: &Vec3,
        velocity: &Vec3,
        owner: TorpedoOwnerHook<Self>,
        slot: i32,
        water_height: f32,
    ) -> MarkerId;
    /// `_chping_entrypoint_0`. Spawns the sonar ping of a player's slot.
    fn spawn_sonar_ping(&mut self, slot: i32);
    /// `func_8010114C`. Sends a message to the actor of a marker; the reply is not read here.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_8008F880`. Where the actor of a marker is.
    fn marker_position(&mut self, marker: MarkerId) -> Vec3;
    /// `func_8010D930`. A sound of a channel pool at a position.
    fn play_pooled_sound(&mut self, pool: i32, pan: i32, position: &Vec3, sound: SoundScriptRef);
    /// `_chbaddiesetup_entrypoint_1` and `_2`. Queues a deferred call of a hook with words.
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]);
    /// `func_8009DB04`. A sound at the player with a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D454(player, 0, script)`. Starts a looping sound source at the player.
    fn start_source(&mut self, player: PlayerSlot, script: SoundScriptRef) -> SourceId;
    /// `func_800C2FDC`. Finishes a source.
    fn finish_source(&mut self, source: SourceId);
    /// `func_800C35E8`. Places a source at a position.
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C33DC`. Sets a source's positional flag.
    fn set_source_positional_flag(&mut self, source: SourceId, positional: i32);
    /// `func_800C368C`. Sets a source's positional bit.
    fn set_source_positional(&mut self, source: SourceId, positional: i32);
    /// `func_800C31DC`. Sets a source's pitch.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C3BDC`. Starts a source's voice.
    fn play_source(&mut self, source: SourceId);
    /// `func_80092AD8`. The model's list of bone overrides; `None` when it has none.
    fn bone_overrides(&mut self, player: PlayerSlot) -> Option<BoneOverridesRef>;
    /// `func_800E0AF0`. Sets the weight of a list of bone overrides.
    fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone (Euler angles in degrees) to the list.
    fn rotate_bone(&mut self, overrides: BoneOverridesRef, bone: u8, weight: f32, angles: Vec3);
    /// `_bawobble_entrypoint_2`. Clears the player's wobble.
    fn clear_wobble(&mut self, player: PlayerSlot);
    /// `_bawobble_entrypoint_3`. Stops the player's wobble.
    fn stop_wobble(&mut self, player: PlayerSlot);
}

/// The block of a player.
fn form<W: SubmarineServices>(world: &mut W, player: PlayerSlot) -> &mut SubmarineForm {
    &mut world.player_mut(player).submarine
}

/// The word the player's slot goes by in messages and deferred calls (+0x184).
fn slot_word<W: SubmarineServices>(world: &W, player: PlayerSlot) -> i32 {
    world.player(player).slot.0
}

/// Sets the burst's state: READY from FIRING clears the queue and waits the delay less one
/// interval; FIRING counts a shot (the burst less one from READY, else one less) and launches.
/// Other values are only stored.
#[doc(alias = "func_80800008_basub")]
pub fn set_burst_state<W: SubmarineServices>(
    world: &mut W,
    player: PlayerSlot,
    state: TorpedoBurst,
) {
    match state {
        TorpedoBurst::READY => {
            let block = form(world, player);
            if block.burst_state == TorpedoBurst::FIRING {
                block.queued = 0;
                block.burst_timer = block.burst_delay - block.shot_interval;
            }
        }
        TorpedoBurst::FIRING => {
            let block = form(world, player);
            if block.burst_state == TorpedoBurst::READY {
                block.shots_left = block.burst_size.wrapping_sub(1);
            } else {
                block.shots_left = block.shots_left.wrapping_sub(1);
            }
            block.burst_timer += block.shot_interval;
            launch_torpedo(world, player);
        }
        _ => {}
    }
    form(world, player).burst_state = state;
}

/// The burst back to READY, the timers and the queue cleared.
#[doc(alias = "func_808000CC_basub")]
pub fn reset_burst<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    let block = form(world, player);
    block.queue_window = 0.0;
    block.queued = 0;
    block.burst_timer = 0.0;
    block.burst_state = TorpedoBurst(0);
    set_burst_state(world, player, TorpedoBurst::READY);
}

/// A frame of the burst: the queue's window runs out, READY waits for a queued torpedo and
/// starts a burst, FIRING counts down to the next shot.
#[doc(alias = "func_80800110_basub")]
pub fn update_burst<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let block = form(world, player);
    if block.queue_window > 0.0 {
        block.queue_window -= delta;
        if block.queue_window <= 0.0 {
            block.queued = 0;
        }
    }
    match block.burst_state {
        TorpedoBurst::READY => {
            if block.burst_timer > 0.0 {
                block.burst_timer -= delta;
            }
            if block.burst_timer <= 0.0 && block.queued != 0 {
                set_burst_state(world, player, TorpedoBurst::FIRING);
            }
        }
        TorpedoBurst::FIRING => {
            block.burst_timer -= delta;
            if block.burst_timer <= 0.0 {
                let again = block.shots_left != 0 && block.queued != 0;
                let next = if again {
                    TorpedoBurst::FIRING
                } else {
                    TorpedoBurst::READY
                };
                set_burst_state(world, player, next);
            }
        }
        _ => {}
    }
}

/// Sends a message to every torpedo alive, with the player's slot as the argument. A torpedo
/// that goes in reply leaves the list at once ([`torpedo_gone`]), so each slot is read when its
/// turn comes.
#[doc(alias = "func_80800458_basub")]
pub fn message_torpedoes<W: SubmarineServices>(
    world: &mut W,
    player: PlayerSlot,
    message: Message,
) {
    for index in 0..10 {
        if let Some(marker) = world.player(player).submarine.torpedoes[index] {
            let argument = slot_word(world, player);
            world.send_to_marker(marker, message, argument);
        }
    }
}

/// Every torpedo alive explodes.
#[doc(alias = "basub_entrypoint_1")]
pub fn detonate_torpedoes<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    message_torpedoes(world, player, Message::TARGET_DETONATE);
}

/// The deferred spawn of the sonar ping (word 0 the player's slot).
///
/// # Panics
///
/// "submarine: the deferred ping finds no player in the slot n" for an empty slot (the original
/// reads through NULL; a glitch candidate) and "submarine: the deferred ping carries no slot" for
/// a call without the word.
#[doc(alias = "basub_entrypoint_4")]
pub fn spawn_ping_later<W: SubmarineServices>(world: &mut W, words: &[u32]) {
    let slot = words
        .first()
        .copied()
        .expect("submarine: the deferred ping carries no slot");
    let player = PlayerSlot(slot as i32);
    let word = world
        .players()
        .get(player)
        .unwrap_or_else(|| {
            panic!("submarine: the deferred ping finds no player in the slot {slot}")
        })
        .slot
        .0;
    world.spawn_sonar_ping(word);
}

/// A ping unless the cooldown runs: sets the cooldown, plays the sound and queues the spawn.
#[doc(alias = "basub_entrypoint_5")]
pub fn ping<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    let block = form(world, player);
    if block.ping_cooldown == 0.0 {
        block.ping_cooldown = PING_COOLDOWN;
        world.play_sound(player, PING_SOUND, 1.0, PING_VOLUME);
        let slot = slot_word(world, player);
        world.defer_call(spawn_ping_later::<W>, &[slot as u32]);
    }
}

/// The torpedo's owner callback ([`TorpedoOwnerHook`]; `argument` is the player's slot): the
/// blast's sound on `DETONATE`, then the torpedo leaves the list whatever the message.
/// \[D\] the original is declared `int` and has no `return`.
///
/// # Panics
///
/// "submarine: a torpedo's owner is gone, no player in the slot n" for an empty slot (the
/// original reads through NULL; a glitch candidate).
#[doc(alias = "basub_entrypoint_6")]
pub fn torpedo_gone<W: SubmarineServices>(
    world: &mut W,
    torpedo: MarkerId,
    message: Message,
    argument: i32,
) {
    let player = PlayerSlot(argument);
    if world.players().get(player).is_none() {
        panic!("submarine: a torpedo's owner is gone, no player in the slot {argument}");
    }
    if message == Message::TARGET_DETONATE {
        let position = world.marker_position(torpedo);
        world.play_pooled_sound(SOUND_POOL_BLAST, SOUND_PAN, &position, BLAST_SOUND);
    }
    form(world, player).untrack_torpedo(torpedo);
}

/// The deferred launch (word 0 the player's slot, word 1 not read): aims, spawns the torpedo and
/// lists it.
///
/// # Panics
///
/// "submarine: the deferred torpedo finds no player in the slot n" for an empty slot (the
/// original reads through NULL; a glitch candidate) and "submarine: the deferred torpedo carries
/// no slot" for a call without the word.
#[doc(alias = "basub_entrypoint_7")]
pub fn fire_torpedo<W: SubmarineServices>(world: &mut W, words: &[u32]) {
    let slot = words
        .first()
        .copied()
        .expect("submarine: the deferred torpedo carries no slot");
    let player = PlayerSlot(slot as i32);
    if world.players().get(player).is_none() {
        panic!("submarine: the deferred torpedo finds no player in the slot {slot}");
    }
    let mut muzzle = world.muzzle_bone(player, MUZZLE_BONE);
    // [D] the original tests the callee's return value, which is declared `int`; the port's
    // answer is the bone's position, and the callee answers 0 when it moves nothing.
    let found = vec3::is_nonzero(&muzzle);
    let shown = world.model_shown_in_own_view(player);
    let speed = world.player(player).submarine.torpedo_speed;
    let mut velocity = Vec3::ZERO;
    let aim;
    if found && shown != 0 {
        aim = world.anchor_position(player, AnchorId(MUZZLE_BONE));
        let pitch = -world.pitch_of(player);
        let yaw = world.yaw_of(player);
        vec3::set_direction(&mut velocity, pitch, yaw, speed);
    } else {
        let (origin, direction) = world.shot_ray(player);
        aim = origin;
        velocity = direction;
        vec3::set_length(&mut velocity, AIM_REACH);
        vec3::add(&mut muzzle, &aim, &velocity);
        vec3::set_length(&mut velocity, speed);
        world.pulse_egg_cursor(player);
    }
    let block = form(world, player);
    block.queued = block.queued.wrapping_sub(1);
    let owner_slot = slot_word(world, player);
    let water = world.water_height(player);
    let torpedo = world.spawn_torpedo(
        &muzzle,
        &aim,
        &velocity,
        torpedo_gone::<W>,
        owner_slot,
        water,
    );
    form(world, player).track_torpedo(torpedo);
}

/// The launch's sound at the player and the deferred [`fire_torpedo`].
#[doc(alias = "func_80800834_basub")]
pub fn launch_torpedo<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    let position = world.player_position(player);
    world.play_pooled_sound(SOUND_POOL_LAUNCH, SOUND_PAN, &position, LAUNCH_SOUND);
    let slot = slot_word(world, player);
    world.defer_call(fire_torpedo::<W>, &[slot as u32, 0]);
}

/// The session's end of the block: the torpedoes told, the engine stopped, the wobble cleared.
#[doc(alias = "basub_entrypoint_9")]
pub fn leave_submarine_form<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    message_torpedoes(world, player, Message::OWNER_GONE);
    let source = form(world, player).engine_source;
    world.finish_source(source);
    form(world, player).engine_source = SourceId::NONE;
    world.clear_wobble(player);
}

/// The session's start of the block: the burst reset, the boost, fins, propeller and sonar at
/// rest, the engine's sound started, the torpedoes cleared, the normal mode.
#[doc(alias = "basub_entrypoint_10")]
pub fn enter_submarine_form<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    world.stop_wobble(player);
    reset_burst(world, player);
    let block = form(world, player);
    block.boost_speed = 0.0;
    block.boost_duration = 0.0;
    block.boost_left = block.boost_duration;
    let source = world.start_source(player, ENGINE_SOUND);
    let block = form(world, player);
    block.engine_source = source;
    block.engine_pitch = 1.0;
    block.fin_target = 0.0;
    block.fin_angle = block.fin_target;
    block.ping_cooldown = 0.0;
    block.propeller_angle = 0.0;
    block.propeller_speed = 0.0;
    block.clear_torpedoes();
    block.set_torpedo_mode(false);
}

/// A frame of the block: the boost and the cooldown, the propeller and the fins, the engine
/// sound, the burst.
///
/// # Panics
///
/// "submarine: the player's model has no bone overrides" (the original hands NULL to the weight
/// setter; a glitch candidate).
#[doc(alias = "basub_entrypoint_14")]
pub fn update_submarine_form<W: SubmarineServices>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let overrides = world
        .bone_overrides(player)
        .expect("submarine: the player's model has no bone overrides");
    world.set_bone_override_weight(overrides, 1.0);
    let block = form(world, player);
    countdown_step(&mut block.boost_left, delta);
    let spent = if delta < block.ping_cooldown {
        delta
    } else {
        block.ping_cooldown
    };
    block.ping_cooldown -= spent;
    block.propeller_angle += block.propeller_speed * delta;
    let propeller = block.propeller_angle;
    world.rotate_bone(
        overrides,
        PROPELLER_BONE,
        1.0,
        Vec3::new(0.0, 0.0, propeller),
    );
    let block = form(world, player);
    block.fin_angle = approach(block.fin_angle, block.fin_target, FIN_RATE * delta);
    let fins = block.fin_angle;
    for bone in FIN_BONES {
        world.rotate_bone(overrides, bone, 1.0, Vec3::new(fins, 0.0, 0.0));
    }
    let position = world.player_position(player);
    let block = form(world, player);
    let (source, pitch) = (block.engine_source, block.engine_pitch);
    world.set_source_position(source, &position);
    world.set_source_positional_flag(source, 0);
    world.set_source_positional(source, 0);
    world.set_source_pitch(source, pitch);
    world.play_source(source);
    update_burst(world, player);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::deferred::DeferredHook;
    use crate::actors::player::{Player, Players};
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
    use std::ptr::fn_addr_eq;

    /// Installs the sine table of the tests (`f32::sin`, the quarter points exact; not the game's
    /// table), the one every test of this crate that needs a sine table installs.
    fn install_test_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    /// One call of a service, as the test world logs it.
    #[derive(Clone, Debug, PartialEq)]
    enum Call {
        Delta,
        Position,
        Muzzle(i32),
        Shown,
        Anchor(AnchorId),
        PlayerPitch,
        Yaw,
        Ray,
        Cursor,
        Water,
        Torpedo {
            muzzle: Vec3,
            aim: Vec3,
            velocity: Vec3,
            slot: i32,
            water: f32,
        },
        Ping(i32),
        Send(MarkerId, Message, i32),
        MarkerPosition(MarkerId),
        Pooled(i32, i32, Vec3, SoundScriptRef),
        Defer(&'static str, Vec<u32>),
        Sound(i32, f32, i32),
        Start(SoundScriptRef),
        Finish(SourceId),
        SourcePosition(SourceId, Vec3),
        Flag(SourceId, i32),
        Positional(SourceId, i32),
        SourcePitch(SourceId, f32),
        Play(SourceId),
        Overrides,
        Weight(BoneOverridesRef, f32),
        Rotate(BoneOverridesRef, u8, f32, Vec3),
        ClearWobble,
        StopWobble,
    }

    /// A world with one player (slot 0, slot word 3) whose services log their calls and answer
    /// what the test set.
    struct Probe {
        players: Players<Probe>,
        log: Vec<Call>,
        delta: f32,
        position: Vec3,
        muzzle: Vec3,
        shown: i32,
        anchor: Vec3,
        pitch: f32,
        yaw: f32,
        ray: (Vec3, Vec3),
        water: f32,
        torpedo: MarkerId,
        marker_position: Vec3,
        source: SourceId,
        overrides: Option<BoneOverridesRef>,
        /// A message to the first marker removes the second from the player's list (the
        /// torpedo's reply).
        remove_on_send: Option<(MarkerId, MarkerId)>,
    }

    const ME: PlayerSlot = PlayerSlot(0);

    impl Probe {
        fn new() -> Probe {
            let mut players = Players::new();
            let mut player = Player::new(ME);
            player.slot = PlayerSlot(3);
            players.slots[0] = Some(Box::new(player));
            Probe {
                players,
                log: Vec::new(),
                delta: 0.5,
                position: Vec3::new(1.0, 2.0, 3.0),
                muzzle: Vec3::ZERO,
                shown: 0,
                anchor: Vec3::new(4.0, 5.0, 6.0),
                pitch: 10.0,
                yaw: 20.0,
                ray: (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 2.0, 0.0)),
                water: 7.0,
                torpedo: MarkerId(9),
                marker_position: Vec3::new(8.0, 9.0, 10.0),
                source: SourceId(5),
                overrides: Some(BoneOverridesRef(7)),
                remove_on_send: None,
            }
        }

        fn block(&mut self) -> &mut SubmarineForm {
            &mut self.players.slots[0].as_mut().unwrap().submarine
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

    impl SubmarineServices for Probe {
        fn frame_delta(&mut self) -> f32 {
            self.log.push(Call::Delta);
            self.delta
        }
        fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
            self.log.push(Call::Position);
            self.position
        }
        fn muzzle_bone(&mut self, _: PlayerSlot, bone: i32) -> Vec3 {
            self.log.push(Call::Muzzle(bone));
            self.muzzle
        }
        fn model_shown_in_own_view(&mut self, _: PlayerSlot) -> i32 {
            self.log.push(Call::Shown);
            self.shown
        }
        fn anchor_position(&mut self, _: PlayerSlot, anchor: AnchorId) -> Vec3 {
            self.log.push(Call::Anchor(anchor));
            self.anchor
        }
        fn pitch_of(&mut self, _: PlayerSlot) -> f32 {
            self.log.push(Call::PlayerPitch);
            self.pitch
        }
        fn yaw_of(&mut self, _: PlayerSlot) -> f32 {
            self.log.push(Call::Yaw);
            self.yaw
        }
        fn shot_ray(&mut self, _: PlayerSlot) -> (Vec3, Vec3) {
            self.log.push(Call::Ray);
            self.ray
        }
        fn pulse_egg_cursor(&mut self, _: PlayerSlot) {
            self.log.push(Call::Cursor);
        }
        fn water_height(&mut self, _: PlayerSlot) -> f32 {
            self.log.push(Call::Water);
            self.water
        }
        fn spawn_torpedo(
            &mut self,
            muzzle: &Vec3,
            aim: &Vec3,
            velocity: &Vec3,
            owner: TorpedoOwnerHook<Self>,
            slot: i32,
            water: f32,
        ) -> MarkerId {
            assert!(fn_addr_eq(
                owner,
                torpedo_gone::<Probe> as TorpedoOwnerHook<Probe>
            ));
            self.log.push(Call::Torpedo {
                muzzle: *muzzle,
                aim: *aim,
                velocity: *velocity,
                slot,
                water,
            });
            self.torpedo
        }
        fn spawn_sonar_ping(&mut self, slot: i32) {
            self.log.push(Call::Ping(slot));
        }
        fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
            self.log.push(Call::Send(marker, message, argument));
            if let Some((first, removed)) = self.remove_on_send
                && marker == first
            {
                self.block().untrack_torpedo(removed);
            }
            0
        }
        fn marker_position(&mut self, marker: MarkerId) -> Vec3 {
            self.log.push(Call::MarkerPosition(marker));
            self.marker_position
        }
        fn play_pooled_sound(
            &mut self,
            pool: i32,
            pan: i32,
            position: &Vec3,
            sound: SoundScriptRef,
        ) {
            self.log.push(Call::Pooled(pool, pan, *position, sound));
        }
        fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]) {
            let name = if fn_addr_eq(hook, spawn_ping_later::<Probe> as DeferredHook<Probe>) {
                "ping"
            } else if fn_addr_eq(hook, fire_torpedo::<Probe> as DeferredHook<Probe>) {
                "fire"
            } else {
                "other"
            };
            self.log.push(Call::Defer(name, words.to_vec()));
        }
        fn play_sound(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            self.log.push(Call::Sound(sound, pitch, volume));
        }
        fn start_source(&mut self, _: PlayerSlot, script: SoundScriptRef) -> SourceId {
            self.log.push(Call::Start(script));
            self.source
        }
        fn finish_source(&mut self, source: SourceId) {
            self.log.push(Call::Finish(source));
        }
        fn set_source_position(&mut self, source: SourceId, position: &Vec3) {
            self.log.push(Call::SourcePosition(source, *position));
        }
        fn set_source_positional_flag(&mut self, source: SourceId, positional: i32) {
            self.log.push(Call::Flag(source, positional));
        }
        fn set_source_positional(&mut self, source: SourceId, positional: i32) {
            self.log.push(Call::Positional(source, positional));
        }
        fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {
            self.log.push(Call::SourcePitch(source, pitch));
        }
        fn play_source(&mut self, source: SourceId) {
            self.log.push(Call::Play(source));
        }
        fn bone_overrides(&mut self, _: PlayerSlot) -> Option<BoneOverridesRef> {
            self.log.push(Call::Overrides);
            self.overrides
        }
        fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32) {
            self.log.push(Call::Weight(overrides, weight));
        }
        fn rotate_bone(
            &mut self,
            overrides: BoneOverridesRef,
            bone: u8,
            weight: f32,
            angles: Vec3,
        ) {
            self.log.push(Call::Rotate(overrides, bone, weight, angles));
        }
        fn clear_wobble(&mut self, _: PlayerSlot) {
            self.log.push(Call::ClearWobble);
        }
        fn stop_wobble(&mut self, _: PlayerSlot) {
            self.log.push(Call::StopWobble);
        }
    }

    /// A block as a mode-0 enter leaves it, with the burst's timing set.
    fn burst_block() -> SubmarineForm {
        SubmarineForm {
            burst_size: 3,
            burst_delay: 0.8,
            shot_interval: 0.25,
            ..SubmarineForm::default()
        }
    }

    #[test]
    fn the_list_takes_the_first_free_slot_and_counts() {
        let mut block = SubmarineForm::default();
        block.track_torpedo(MarkerId(1));
        block.track_torpedo(MarkerId(2));
        block.untrack_torpedo(MarkerId(1));
        block.track_torpedo(MarkerId(3));
        assert_eq!(block.torpedoes[0], Some(MarkerId(3)));
        assert_eq!(block.torpedoes[1], Some(MarkerId(2)));
        assert_eq!(block.torpedo_count, 2);
    }

    #[test]
    fn a_full_list_takes_no_eleventh_torpedo() {
        let mut block = SubmarineForm::default();
        for marker in 1..=11 {
            block.track_torpedo(MarkerId(marker));
        }
        assert_eq!(block.torpedo_count, 10);
        assert_eq!(block.torpedoes[9], Some(MarkerId(10)));
    }

    #[test]
    fn untracking_a_stranger_changes_nothing() {
        let mut block = SubmarineForm::default();
        block.track_torpedo(MarkerId(1));
        let before = block.clone();
        block.untrack_torpedo(MarkerId(2));
        assert_eq!(block, before);
    }

    #[test]
    fn untracking_takes_only_the_first_of_a_doubled_marker() {
        let mut block = SubmarineForm::default();
        block.torpedoes[1] = Some(MarkerId(4));
        block.torpedoes[3] = Some(MarkerId(4));
        block.torpedo_count = 2;
        block.untrack_torpedo(MarkerId(4));
        assert_eq!(block.torpedoes[1], None);
        assert_eq!(block.torpedoes[3], Some(MarkerId(4)));
        assert_eq!(block.torpedo_count, 1);
    }

    #[test]
    fn clearing_empties_all_ten() {
        let mut block = SubmarineForm::default();
        for marker in 1..=10 {
            block.track_torpedo(MarkerId(marker));
        }
        block.clear_torpedoes();
        assert_eq!(block.torpedoes, [None; 10]);
        assert_eq!(block.torpedo_count, 0);
    }

    #[test]
    fn the_boost_cap_shows_only_while_it_runs() {
        let mut block = SubmarineForm::default();
        block.start_boost(500.0, 2.0);
        assert_eq!(block.boost_speed(), 500.0);
        block.boost_left = 0.0;
        assert_eq!(block.boost_speed(), 0.0);
        block.boost_left = -1.0;
        assert_eq!(block.boost_speed(), 0.0);
    }

    #[test]
    fn a_running_boost_is_not_restarted() {
        let mut block = SubmarineForm::default();
        block.start_boost(500.0, 2.0);
        block.start_boost(900.0, 5.0);
        assert_eq!(
            (block.boost_speed, block.boost_left, block.boost_duration),
            (500.0, 2.0, 2.0)
        );
        block.boost_left = 0.0;
        block.start_boost(900.0, 5.0);
        assert_eq!(
            (block.boost_speed, block.boost_left, block.boost_duration),
            (900.0, 5.0, 5.0)
        );
    }

    #[test]
    fn queueing_stops_at_ten_alive_and_queued() {
        let mut block = SubmarineForm {
            torpedo_count: 4,
            queued: 5,
            ..SubmarineForm::default()
        };
        block.queue_torpedo();
        assert_eq!((block.queued, block.queue_window), (6, 0.35));
        block.queue_window = 0.0;
        block.queue_torpedo();
        assert_eq!((block.queued, block.queue_window), (6, 0.0));
        block.torpedo_count = 3;
        block.queue_torpedo();
        assert_eq!(block.queued, 7);
        block.queue_torpedo();
        assert_eq!(block.queued, 7);
    }

    #[test]
    fn the_setters_store() {
        let mut block = SubmarineForm::default();
        block.set_engine_pitch(1.5);
        block.set_fin_target(30.0);
        block.set_propeller_speed(90.0);
        assert_eq!(
            (block.engine_pitch, block.fin_target, block.propeller_speed),
            (1.5, 30.0, 90.0)
        );
    }

    #[test]
    fn the_modes_set_speed_and_burst() {
        let mut block = SubmarineForm::default();
        block.set_torpedo_mode(true);
        assert_eq!(
            (
                block.torpedo_speed,
                block.burst_size,
                block.burst_delay,
                block.shot_interval
            ),
            (3000.0, 6, 0.8, 0.28)
        );
        block.set_torpedo_mode(false);
        assert_eq!(
            (
                block.torpedo_speed,
                block.burst_size,
                block.burst_delay,
                block.shot_interval
            ),
            (1500.0, 3, 0.8, 0.28)
        );
    }

    #[test]
    fn ready_from_firing_clears_the_queue_and_waits() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            queued: 4,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::READY);
        let block = world.block();
        assert_eq!(block.burst_state, TorpedoBurst::READY);
        assert_eq!(block.queued, 0);
        assert_eq!(block.burst_timer, 0.8 - 0.25);
    }

    #[test]
    fn ready_from_another_state_only_stores() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst(7),
            queued: 4,
            burst_timer: 9.0,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::READY);
        let block = world.block();
        assert_eq!(
            (block.burst_state, block.queued, block.burst_timer),
            (TorpedoBurst::READY, 4, 9.0)
        );
    }

    #[test]
    fn firing_from_ready_starts_the_burst_and_launches() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            burst_timer: -0.1,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::FIRING);
        let block = world.block();
        assert_eq!(block.burst_state, TorpedoBurst::FIRING);
        assert_eq!(block.shots_left, 2);
        assert_eq!(block.burst_timer, -0.1 + 0.25);
        assert_eq!(
            world.log,
            [
                Call::Position,
                Call::Pooled(0xB, -1, Vec3::new(1.0, 2.0, 3.0), LAUNCH_SOUND),
                Call::Defer("fire", vec![3, 0]),
            ]
        );
    }

    #[test]
    fn firing_from_firing_counts_a_shot_down_and_wraps() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            shots_left: 2,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::FIRING);
        assert_eq!(world.block().shots_left, 1);
        world.block().shots_left = 0;
        set_burst_state(&mut world, ME, TorpedoBurst::FIRING);
        assert_eq!(world.block().shots_left, 255);
    }

    #[test]
    fn firing_from_a_third_state_counts_down_too() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst(0),
            shots_left: 5,
            burst_size: 3,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::FIRING);
        assert_eq!(world.block().shots_left, 4);
    }

    #[test]
    fn a_burst_of_zero_wraps_the_shots_left() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            burst_size: 0,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst::FIRING);
        assert_eq!(world.block().shots_left, 255);
    }

    #[test]
    fn another_value_is_only_stored() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            queued: 4,
            burst_timer: 9.0,
            shots_left: 6,
            ..burst_block()
        };
        set_burst_state(&mut world, ME, TorpedoBurst(3));
        let block = world.block();
        assert_eq!(
            (
                block.burst_state,
                block.queued,
                block.burst_timer,
                block.shots_left
            ),
            (TorpedoBurst(3), 4, 9.0, 6)
        );
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_reset_clears_the_timers_and_waits_ready() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            queued: 4,
            burst_timer: 9.0,
            queue_window: 3.0,
            ..burst_block()
        };
        reset_burst(&mut world, ME);
        let block = world.block();
        assert_eq!(block.queue_window, 0.0);
        assert_eq!(block.queued, 0);
        assert_eq!(block.burst_timer, 0.0);
        assert_eq!(block.burst_state, TorpedoBurst::READY);
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_queue_window_runs_out_and_empties_the_queue() {
        let mut world = Probe::new();
        world.delta = 0.5;
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            queue_window: 0.75,
            queued: 2,
            burst_timer: 5.0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!(
            (world.block().queue_window, world.block().queued),
            (0.25, 2)
        );
        update_burst(&mut world, ME);
        assert_eq!(
            (world.block().queue_window, world.block().queued),
            (-0.25, 0)
        );
        update_burst(&mut world, ME);
        assert_eq!(world.block().queue_window, -0.25);
    }

    #[test]
    fn a_window_that_ends_exactly_empties_the_queue() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            queue_window: 0.5,
            queued: 2,
            burst_timer: 5.0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!((world.block().queue_window, world.block().queued), (0.0, 0));
    }

    #[test]
    fn ready_counts_its_timer_and_fires_a_queued_torpedo() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            burst_timer: 0.75,
            queued: 1,
            queue_window: 9.0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!(world.block().burst_timer, 0.25);
        assert_eq!(world.block().burst_state, TorpedoBurst::READY);
        update_burst(&mut world, ME);
        assert_eq!(world.block().burst_state, TorpedoBurst::FIRING);
        assert_eq!(world.block().burst_timer, -0.25 + 0.25);
        assert_eq!(world.block().shots_left, 2);
    }

    #[test]
    fn ready_without_a_queued_torpedo_waits() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            burst_timer: 0.0,
            queued: 0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!(world.block().burst_state, TorpedoBurst::READY);
        assert_eq!(world.block().burst_timer, 0.0);
    }

    #[test]
    fn ready_does_not_count_a_timer_that_is_not_above_zero() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::READY,
            burst_timer: -2.0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!(world.block().burst_timer, -2.0);
    }

    #[test]
    fn firing_goes_on_while_shots_and_queue_are_left() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            burst_timer: 0.25,
            shots_left: 2,
            queued: 1,
            queue_window: 9.0,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        let block = world.block();
        assert_eq!(block.burst_state, TorpedoBurst::FIRING);
        assert_eq!(block.shots_left, 1);
        assert_eq!(block.burst_timer, -0.25 + 0.25);
    }

    #[test]
    fn firing_ends_when_the_queue_is_empty_or_the_burst_is_done() {
        for (shots_left, queued) in [(2, 0), (0, 1), (0, 0)] {
            let mut world = Probe::new();
            *world.block() = SubmarineForm {
                burst_state: TorpedoBurst::FIRING,
                burst_timer: 0.25,
                shots_left,
                queued,
                queue_window: 9.0,
                ..burst_block()
            };
            update_burst(&mut world, ME);
            assert_eq!(
                world.block().burst_state,
                TorpedoBurst::READY,
                "{shots_left} {queued}"
            );
            assert_eq!(world.block().queued, 0);
            assert_eq!(world.block().burst_timer, 0.8 - 0.25);
        }
    }

    #[test]
    fn firing_waits_for_its_timer() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst::FIRING,
            burst_timer: 1.0,
            shots_left: 2,
            queued: 1,
            ..burst_block()
        };
        update_burst(&mut world, ME);
        assert_eq!(world.block().burst_state, TorpedoBurst::FIRING);
        assert_eq!(world.block().burst_timer, 0.5);
    }

    #[test]
    fn another_state_does_nothing_in_the_frame() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            burst_state: TorpedoBurst(0),
            burst_timer: 1.0,
            queued: 1,
            ..burst_block()
        };
        let before = world.block().clone();
        update_burst(&mut world, ME);
        assert_eq!(*world.block(), before);
        assert_eq!(world.log, [Call::Delta]);
    }

    #[test]
    fn the_messages_go_to_the_torpedoes_alive_with_the_slot_word() {
        let mut world = Probe::new();
        world.block().torpedoes[1] = Some(MarkerId(4));
        world.block().torpedoes[8] = Some(MarkerId(6));
        detonate_torpedoes(&mut world, ME);
        assert_eq!(
            world.log,
            [
                Call::Send(MarkerId(4), Message::TARGET_DETONATE, 3),
                Call::Send(MarkerId(6), Message::TARGET_DETONATE, 3),
            ]
        );
    }

    #[test]
    fn a_torpedo_that_left_in_reply_is_not_sent_to() {
        let mut world = Probe::new();
        world.block().track_torpedo(MarkerId(4));
        world.block().track_torpedo(MarkerId(6));
        world.block().track_torpedo(MarkerId(8));
        world.remove_on_send = Some((MarkerId(4), MarkerId(6)));
        message_torpedoes(&mut world, ME, Message(0x77));
        assert_eq!(
            world.log,
            [
                Call::Send(MarkerId(4), Message(0x77), 3),
                Call::Send(MarkerId(8), Message(0x77), 3),
            ]
        );
    }

    #[test]
    fn the_last_slot_is_told_too() {
        let mut world = Probe::new();
        world.block().torpedoes[9] = Some(MarkerId(2));
        message_torpedoes(&mut world, ME, Message(0x77));
        assert_eq!(world.log, [Call::Send(MarkerId(2), Message(0x77), 3)]);
    }

    #[test]
    fn a_ping_sets_the_cooldown_plays_and_queues() {
        let mut world = Probe::new();
        ping(&mut world, ME);
        assert_eq!(world.block().ping_cooldown, 3.0);
        assert_eq!(
            world.log,
            [
                Call::Sound(0x52A, 1.0, 0x7FFF),
                Call::Defer("ping", vec![3])
            ]
        );
    }

    #[test]
    fn a_ping_waits_while_the_cooldown_runs() {
        let mut world = Probe::new();
        world.block().ping_cooldown = 0.001;
        ping(&mut world, ME);
        world.block().ping_cooldown = -1.0;
        ping(&mut world, ME);
        assert_eq!(world.block().ping_cooldown, -1.0);
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_deferred_ping_spawns_by_the_slot_word() {
        let mut world = Probe::new();
        spawn_ping_later(&mut world, &[0, 99]);
        assert_eq!(world.log, [Call::Ping(3)]);
    }

    #[test]
    #[should_panic(expected = "submarine: the deferred ping finds no player in the slot 2")]
    fn the_deferred_ping_of_an_empty_slot_panics() {
        spawn_ping_later(&mut Probe::new(), &[2]);
    }

    #[test]
    #[should_panic(expected = "submarine: the deferred ping carries no slot")]
    fn the_deferred_ping_without_a_word_panics() {
        spawn_ping_later(&mut Probe::new(), &[]);
    }

    #[test]
    fn a_torpedo_that_detonates_sounds_and_leaves_the_list() {
        let mut world = Probe::new();
        world.block().track_torpedo(MarkerId(4));
        torpedo_gone(&mut world, MarkerId(4), Message::TARGET_DETONATE, 0);
        assert_eq!(
            world.log,
            [
                Call::MarkerPosition(MarkerId(4)),
                Call::Pooled(6, -1, Vec3::new(8.0, 9.0, 10.0), BLAST_SOUND),
            ]
        );
        assert_eq!(world.block().torpedo_count, 0);
        assert_eq!(world.block().torpedoes[0], None);
    }

    #[test]
    fn a_torpedo_that_is_recalled_or_otherwise_told_leaves_without_sound() {
        for message in [Message(0x78), Message(0), Message(6)] {
            let mut world = Probe::new();
            world.block().track_torpedo(MarkerId(4));
            torpedo_gone(&mut world, MarkerId(4), message, 0);
            assert!(world.log.is_empty());
            assert_eq!(world.block().torpedo_count, 0);
        }
    }

    #[test]
    #[should_panic(expected = "submarine: a torpedo's owner is gone, no player in the slot 5")]
    fn a_torpedo_of_an_empty_slot_panics() {
        torpedo_gone(&mut Probe::new(), MarkerId(4), Message(0), 5);
    }

    #[test]
    fn a_launch_plays_at_the_player_and_queues_the_fire() {
        let mut world = Probe::new();
        launch_torpedo(&mut world, ME);
        assert_eq!(
            world.log,
            [
                Call::Position,
                Call::Pooled(0xB, -1, Vec3::new(1.0, 2.0, 3.0), LAUNCH_SOUND),
                Call::Defer("fire", vec![3, 0]),
            ]
        );
    }

    /// The test world's block, set for the fire: speed 1500 and two torpedoes queued.
    fn fire_ready() -> Probe {
        let mut world = Probe::new();
        world.block().torpedo_speed = 1500.0;
        world.block().queued = 2;
        world
    }

    #[test]
    fn the_fire_with_the_muzzle_in_view_goes_from_the_head_anchor() {
        install_test_sine_table();
        let mut world = fire_ready();
        world.muzzle = Vec3::new(1.0, 2.0, 3.0);
        world.shown = 1;
        fire_torpedo(&mut world, &[0, 55]);
        let mut velocity = Vec3::ZERO;
        vec3::set_direction(&mut velocity, -10.0, 20.0, 1500.0);
        assert_eq!(
            world.log,
            [
                Call::Muzzle(5),
                Call::Shown,
                Call::Anchor(AnchorId(5)),
                Call::PlayerPitch,
                Call::Yaw,
                Call::Water,
                Call::Torpedo {
                    muzzle: Vec3::new(1.0, 2.0, 3.0),
                    aim: Vec3::new(4.0, 5.0, 6.0),
                    velocity,
                    slot: 3,
                    water: 7.0,
                },
            ]
        );
        assert_ne!(velocity, Vec3::ZERO);
        let block = world.block();
        assert_eq!(block.queued, 1);
        assert_eq!(block.torpedoes[0], Some(MarkerId(9)));
        assert_eq!(block.torpedo_count, 1);
    }

    #[test]
    fn the_fire_aims_by_the_ray_without_a_muzzle_or_a_view() {
        let cases = [
            (Vec3::ZERO, 1),
            (Vec3::new(-0.0, 0.0, -0.0), 1),
            (Vec3::new(1.0, 0.0, 0.0), 0),
        ];
        for (muzzle, shown) in cases {
            let mut world = fire_ready();
            world.muzzle = muzzle;
            world.shown = shown;
            fire_torpedo(&mut world, &[0]);
            assert_eq!(
                world.log,
                [
                    Call::Muzzle(5),
                    Call::Shown,
                    Call::Ray,
                    Call::Cursor,
                    Call::Water,
                    Call::Torpedo {
                        muzzle: Vec3::new(1.0, 100.0, 0.0),
                        aim: Vec3::new(1.0, 0.0, 0.0),
                        velocity: Vec3::new(0.0, 1500.0, 0.0),
                        slot: 3,
                        water: 7.0,
                    },
                ],
                "{muzzle:?} {shown}"
            );
        }
    }

    #[test]
    fn a_fire_with_the_queue_at_zero_wraps_it() {
        let mut world = fire_ready();
        world.block().queued = 0;
        fire_torpedo(&mut world, &[0]);
        assert_eq!(world.block().queued, 255);
    }

    #[test]
    fn a_fire_with_a_full_list_loses_the_marker() {
        let mut world = fire_ready();
        for marker in 20..30 {
            world.block().track_torpedo(MarkerId(marker));
        }
        fire_torpedo(&mut world, &[0]);
        assert_eq!(world.block().torpedo_count, 10);
        assert!(!world.block().torpedoes.contains(&Some(MarkerId(9))));
    }

    #[test]
    #[should_panic(expected = "submarine: the deferred torpedo finds no player in the slot 4")]
    fn the_fire_of_an_empty_slot_panics() {
        fire_torpedo(&mut Probe::new(), &[4, 0]);
    }

    #[test]
    #[should_panic(expected = "submarine: the deferred torpedo carries no slot")]
    fn the_fire_without_a_word_panics() {
        fire_torpedo(&mut Probe::new(), &[]);
    }

    #[test]
    fn leaving_tells_the_torpedoes_stops_the_engine_and_clears_the_wobble() {
        let mut world = Probe::new();
        world.block().torpedoes[2] = Some(MarkerId(4));
        world.block().engine_source = SourceId(5);
        leave_submarine_form(&mut world, ME);
        assert_eq!(
            world.log,
            [
                Call::Send(MarkerId(4), Message::OWNER_GONE, 3),
                Call::Finish(SourceId(5)),
                Call::ClearWobble,
            ]
        );
        assert_eq!(world.block().engine_source, SourceId::NONE);
    }

    #[test]
    fn entering_sets_the_block_to_rest() {
        let mut world = Probe::new();
        *world.block() = SubmarineForm {
            boost_speed: 1.0,
            boost_left: 2.0,
            boost_duration: 3.0,
            engine_pitch: 4.0,
            fin_angle: 5.0,
            fin_target: 6.0,
            ping_cooldown: 7.0,
            propeller_angle: 8.0,
            propeller_speed: 9.0,
            torpedo_count: 2,
            torpedoes: [Some(MarkerId(1)); 10],
            burst_timer: 1.0,
            queue_window: 1.0,
            shots_left: 5,
            burst_state: TorpedoBurst::FIRING,
            queued: 3,
            torpedo_speed: 3000.0,
            burst_size: 6,
            ..burst_block()
        };
        enter_submarine_form(&mut world, ME);
        assert_eq!(world.log, [Call::StopWobble, Call::Start(ENGINE_SOUND)]);
        let block = world.block();
        assert_eq!(
            *block,
            SubmarineForm {
                engine_source: SourceId(5),
                engine_pitch: 1.0,
                burst_state: TorpedoBurst::READY,
                torpedo_speed: 1500.0,
                burst_size: 3,
                burst_delay: 0.8,
                shot_interval: 0.28,
                shots_left: 5,
                ..SubmarineForm::default()
            }
        );
    }

    #[test]
    fn a_frame_runs_the_boost_the_cooldown_the_parts_and_the_burst() {
        let mut world = Probe::new();
        world.delta = 0.5;
        *world.block() = SubmarineForm {
            boost_left: 2.0,
            ping_cooldown: 0.25,
            propeller_angle: 10.0,
            propeller_speed: 20.0,
            fin_angle: 0.0,
            fin_target: 400.0,
            engine_source: SourceId(5),
            engine_pitch: 1.25,
            burst_state: TorpedoBurst(0),
            ..burst_block()
        };
        update_submarine_form(&mut world, ME);
        let overrides = BoneOverridesRef(7);
        assert_eq!(
            world.log,
            [
                Call::Delta,
                Call::Overrides,
                Call::Weight(overrides, 1.0),
                Call::Rotate(overrides, 0x2A, 1.0, Vec3::new(0.0, 0.0, 20.0)),
                Call::Rotate(overrides, 0x41, 1.0, Vec3::new(225.0, 0.0, 0.0)),
                Call::Rotate(overrides, 0x43, 1.0, Vec3::new(225.0, 0.0, 0.0)),
                Call::Position,
                Call::SourcePosition(SourceId(5), Vec3::new(1.0, 2.0, 3.0)),
                Call::Flag(SourceId(5), 0),
                Call::Positional(SourceId(5), 0),
                Call::SourcePitch(SourceId(5), 1.25),
                Call::Play(SourceId(5)),
                Call::Delta,
            ]
        );
        let block = world.block();
        assert_eq!(block.boost_left, 1.5);
        assert_eq!(block.ping_cooldown, 0.0);
        assert_eq!(block.propeller_angle, 20.0);
        assert_eq!(block.fin_angle, 225.0);
    }

    #[test]
    fn the_cooldown_stops_at_zero_and_the_boost_runs_out() {
        let mut world = Probe::new();
        world.delta = 0.5;
        world.block().ping_cooldown = 2.0;
        world.block().boost_left = 0.25;
        update_submarine_form(&mut world, ME);
        assert_eq!(world.block().ping_cooldown, 1.5);
        assert_eq!(world.block().boost_left, 0.0);
    }

    #[test]
    #[should_panic(expected = "submarine: the player's model has no bone overrides")]
    fn a_frame_without_bone_overrides_panics() {
        let mut world = Probe::new();
        world.overrides = None;
        update_submarine_form(&mut world, ME);
    }
}
