//! The footsteps (`Footsteps`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/footsteps.md` fills it in
//! step by step. Wave 4c's step K1b ports [`place_step_effect`] (`func_800A2C84`) and [`step`]
//! (`func_800A2EEC`), with the new [`StepEffectWorld`]: the three entries of 4d's `fx/step` they call.
//!
//! Wave 4c's rest ports the other thirteen functions of the unit: the two hooks the step record
//! calls ([`on_step_first`], `func_800A2A00`; [`on_step_second`], `func_800A2848`), the surface and
//! step splashes (private), the init and free of the block ([`init_footsteps`], [`free_footsteps`],
//! [`Footsteps::set_volume`]), [`refresh_footsteps`], the settling and the variants of a step
//! ([`settle_steps`], [`restart_step`], [`step_variant`]) and the steps at an animation frame
//! ([`step_at_frame`], [`step_variant_at_frame`]). Every call into another unit (the other entries
//! of `fx/step`, the splash emitter, the ripple, the sounds, the shake, the snowball, the van and
//! the washer, the main player's model point, the multiplayer test) is one method of the new narrow
//! trait [`FootstepServices`]: its doc names the original and its owner. The block, the
//! roster, the state table, the shoes and the animation controller are used directly.
//!
//! Equivalence decisions: both hooks choose by the **main** player's form, not the stepping
//! player's (as the original; two players of different forms get the main player's step effects).
//! A hook looks its player up by the slot it was registered with and stops with a message when the
//! slot is empty (the original reads through NULL). The calls the original makes without an
//! argument (`bs_getCurrentState()`, `func_800A2C84()` in `func_800A2EAC` and `func_800A2FCC`) take
//! the player here: the registers still hold it.

use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::api::main_player::main_player_transformation;
use crate::actors::player::state_machine::{state_class, state_has};
use crate::actors::player::{
    PlayerSlot, PlayersState, ShoesMode, StateClass, StateTraits, TransformationId,
};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// T1. The footsteps (0xC bytes), the interface's `Footsteps<W>`: generic,
/// because the record it holds stores two hooks of the holder (R-hook, P2-94).
pub struct Footsteps<W> {
    /// +0x00: the step record \[O4: created by the init\].
    pub effect: Option<Box<StepSounds<W>>>,
    /// +0x04: the kind of the last step (the model point of the splash).
    pub kind: i8,
    /// +0x08: the steps' volume (passed on to the record).
    pub volume: f32,
}

impl<W> Footsteps<W> {
    /// Sets the steps' volume (`func_800A2EDC`, declared `int` without a `return`: nothing reads
    /// its result).
    #[doc(alias = "func_800A2EDC")]
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
    }
}

impl<W> Default for Footsteps<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            effect: Default::default(),
            kind: Default::default(),
            volume: Default::default(),
        }
    }
}

/// 4d L5's T1 `StepSounds<W>` (the record of `fx/step`, 0x28 bytes, boxed;
/// stand-in: L5 declares it). The block holds it (P2-94).
pub struct StepSounds<W> {
    pub on_step: Option<StepHook<W>>,
    pub on_step_argument: i32,
    pub on_splash: Option<StepHook<W>>,
    pub on_splash_argument: i32,
}

/// The record's hook (4d L5's T2): the record, the surface, the hook's argument (the slot).
pub type StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32);

/// 4d L5's T3 (stand-in): the surface a step lands on \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepSurface(pub i32);

/// New (the plan's `StepEffectWorld`, narrowed to the entries the ported functions call; 4d names
/// the rest): the step record's entries of `fx/step`, called with the player's record.
pub trait StepEffectWorld: Sized {
    /// `_fxstep_entrypoint_5`. Stores the floor's flags and the water's height in the record.
    fn set_step_ground(&mut self, sounds: &mut StepSounds<Self>, floor: SurfaceFlags, water: f32);
    /// `_fxstep_entrypoint_6`. Stores the position in the record.
    fn set_step_position(&mut self, sounds: &mut StepSounds<Self>, position: &Vec3);
    /// `_fxstep_entrypoint_11`. Plays a step from the table of the variants and runs the first hook.
    fn play_step_variant(
        &mut self,
        sounds: &mut StepSounds<Self>,
        pitch_offset: f32,
        volume_scale: f32,
    );
}

/// Gives the player's step record to `call` while the world is borrowed by it.
///
/// # Panics
///
/// "the player has no step effect" where the original hands the effect a NULL record.
fn with_effect<W: PlayersState + StepEffectWorld, R>(
    world: &mut W,
    player: PlayerSlot,
    call: impl FnOnce(&mut W, &mut StepSounds<W>) -> R,
) -> R {
    let mut sounds = world
        .player_mut(player)
        .footsteps
        .effect
        .take()
        .expect("the player has no step effect");
    let result = call(world, &mut sounds);
    world.player_mut(player).footsteps.effect = Some(sounds);
    result
}

/// Puts the step effect where the player is: its position, the floor's flags and the water's height
/// (`func_800A2C84`).
#[doc(alias = "func_800A2C84")]
pub fn place_step_effect<W: PlayersState + StepEffectWorld>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let position = block.position.get();
    let (floor, water) = (
        block.collision.floor_flags(),
        block.collision.water_height(),
    );
    with_effect(world, player, |world, sounds| {
        world.set_step_position(sounds, &position);
        world.set_step_ground(sounds, floor, water);
    });
}

/// Plays a step of a kind: the effect is placed, the kind is stored (the model point of the splash),
/// and the step is played with the variant's table; softly (0.2 pitch offset) in the wading boots
/// and in the states of the talon trot, plain otherwise (`func_800A2EEC`).
#[doc(alias = "func_800A2EEC")]
pub fn step<W: PlayersState + StepEffectWorld>(world: &mut W, player: PlayerSlot, kind: i8) {
    let state = world.player(player).state.current();
    place_step_effect(world, player);
    world.player_mut(player).footsteps.kind = kind;
    let table = &world.players().state_table;
    let soft = state_class(table, state) == StateClass::WADING_BOOTS
        || state_has(table, state, StateTraits::TALON_TROT);
    let volume = world.player(player).footsteps.volume;
    with_effect(world, player, |world, sounds| {
        world.play_step_variant(sounds, if soft { 0.2 } else { 0.0 }, volume);
    });
}

/// The calls the rest of the footsteps make into other units (wave 4c's rest of `g5/footsteps`; the
/// plan's wider bound is narrowed to this trait). Each method is one call of the original; the
/// concrete world implements it with the owner's item, and the oracle's adapter stubs it.
///
/// The step record's entries are named by their number until 4d names them
/// (`step_effect_entry_N`).
pub trait FootstepServices: StepEffectWorld {
    /// `func_800D3948`. Whether the game runs with more than one player; the original passes
    /// its result tested against 0.
    fn is_multiplayer(&mut self) -> bool;
    /// `_fxstep_entrypoint_1`. Creates the step record.
    fn create_step_effect(&mut self) -> Box<StepSounds<Self>>;
    /// `_fxstep_entrypoint_0`. Frees the step record.
    fn free_step_effect(&mut self, sounds: Box<StepSounds<Self>>);
    /// `_fxstep_entrypoint_3`. Sets whether the record plays for a single player.
    fn step_effect_single_player(&mut self, sounds: &mut StepSounds<Self>, single_player: bool);
    /// `_fxstep_entrypoint_4`. Registers the first hook with its argument.
    fn register_first_hook(
        &mut self,
        sounds: &mut StepSounds<Self>,
        hook: StepHook<Self>,
        argument: i32,
    );
    /// `_fxstep_entrypoint_7`. Registers the second hook with its argument.
    fn register_second_hook(
        &mut self,
        sounds: &mut StepSounds<Self>,
        hook: StepHook<Self>,
        argument: i32,
    );
    /// `_fxstep_entrypoint_2`.
    fn step_effect_entry_2(&mut self, sounds: &mut StepSounds<Self>, value: i32);
    /// `_fxstep_entrypoint_8`. The refresh of the record with a pitch offset and the volume.
    fn step_effect_entry_8(
        &mut self,
        sounds: &mut StepSounds<Self>,
        pitch_offset: f32,
        volume_scale: f32,
    );
    /// `_fxstep_entrypoint_9`.
    fn step_effect_entry_9(&mut self, sounds: &mut StepSounds<Self>);
    /// `_fxstep_entrypoint_10`. The extra effect of a step (the first hook's).
    fn step_effect_entry_10(&mut self, sounds: &mut StepSounds<Self>, effect: i32);
    /// `_fxstep_entrypoint_12`.
    fn step_effect_entry_12(&mut self, sounds: &mut StepSounds<Self>);
    /// `_fxstep_entrypoint_13`. The extra effect of a step (the second hook's).
    fn step_effect_entry_13(&mut self, sounds: &mut StepSounds<Self>, effect: i32);
    /// `func_8009FC34` (`subsystems::effects::spawn_player_ripple`). A ripple at the player.
    fn spawn_player_ripple_at(&mut self, player: PlayerSlot, size: i32);
    /// `_fxsplash_entrypoint_2`. Starts a splash emitter at a point with a size.
    fn spawn_splash(&mut self, position: &Vec3, size: f32) -> EmitterId;
    /// `func_800BABB8`. Runs a particle script on the emitter (no first point, no second point, scale
    /// 1.0).
    fn run_splash_script(&mut self, emitter: EmitterId, script: ParticleScriptRef);
    /// `func_800BA930`. Sets the emitter's velocity box.
    fn set_splash_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA22C`. Spawns particles of the emitter.
    fn spawn_splash_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_8008FE94`. The **main** player's model point of a kind (owner: `api::main_player`).
    fn main_player_model_point(&mut self, kind: u8) -> Vec3;
    /// `func_8009DB04` (`effects::sounds::play_sound`).
    fn play_footstep_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBF0` (`effects::sounds::play_sound_plain`).
    fn play_footstep_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DC98` (`effects::sounds::play_sound_random_pitch_plain`).
    fn play_footstep_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    );
    /// `_bashake_entrypoint_0` (`effects::impact_shake::impact_shake`).
    fn shake_for_step(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `_basnowball_entrypoint_5` (4d). How big the snowball is, 0.0 to 1.0.
    fn snowball_amount(&mut self, player: PlayerSlot) -> f32;
    /// `_basnowball_entrypoint_10` (4d). The snowball's step.
    fn snowball_step(&mut self, player: PlayerSlot);
    /// `_bsvan_entrypoint_2` (4d). The van's step.
    fn van_step(&mut self, player: PlayerSlot);
    /// `_bswasher_entrypoint_0` (4d). The washing machine's step.
    fn washer_step(&mut self, player: PlayerSlot);
}

/// What the footsteps need of the world.
pub trait FootstepsBounds: PlayersState + FootstepServices {}
impl<W: PlayersState + FootstepServices> FootstepsBounds for W {}

/// Event numbers of the second hook and of the first (the surface the step lands on).
const EVENT_WATER_STEP: i32 = 4;
const EVENT_WATER_SURFACE: i32 = 11;
const EVENT_MUD: i32 = 20;
const EVENT_MUD_SPLASH: i32 = 21;

/// A splash at the water's surface: where the player is, at the height of the water, with a ripple
/// (`func_800A26B8`). Skipped where the water lies lower below the position than the player's lift
/// and reach together.
#[doc(alias = "func_800A26B8")]
fn surface_splash<W: FootstepsBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let mut position = block.position.get();
    let water = block.collision.water_height();
    let (lift, reach) = block.collision.size();
    // Written as the original's negation: not "reach beyond", which differs for NaN.
    let out_of_reach =
        (lift + reach).partial_cmp(&(water - position.y)) == Some(std::cmp::Ordering::Less);
    if !out_of_reach {
        position.y = water;
        world.spawn_player_ripple_at(player, 1);
        let emitter = world.spawn_splash(&position, 25.0);
        let script = world.players().effects.splash_script;
        world.run_splash_script(emitter, script);
    }
}

/// A splash at the step's model point, as wide as the player is fast (`func_800A275C`): a ripple,
/// the extent from the speed (70 at rest to 250 at 500, clamped before its conversion), the main
/// player's model point of the step's kind, the splash and its velocity box and particles.
///
/// The original's local for the point's height is the one it overwrites with the water's height
/// when `reads_water` (a step that is not event 21): the splash sits at the water's surface then,
/// and at the model point's own height for the mud splash.
#[doc(alias = "func_800A275C")]
fn step_splash<W: FootstepsBounds>(world: &mut W, player: PlayerSlot, reads_water: bool) {
    world.spawn_player_ripple_at(player, 2);
    let block = world.player(player);
    let extent = remap_clamped(block.physics.horizontal_speed(), 0.0, 500.0, 70.0, 250.0);
    let kind = block.footsteps.kind as u8;
    let mut position = world.main_player_model_point(kind);
    if reads_water {
        position.y = world.player(player).collision.water_height();
    }
    let emitter = world.spawn_splash(&position, 8.0);
    let wide = truncate_to_i32(extent) as i16;
    let narrow = truncate_to_i32(-extent) as i16;
    world.set_splash_velocity_box(emitter, [narrow, 0x12C, narrow], [wide, 0x15E, wide]);
    world.spawn_splash_particles(emitter, 5);
}

/// Whether the player's state is of the shoes' trait.
fn has_shoes_trait<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(0x80))
}

/// The player of a step hook's slot.
fn hook_player<W: PlayersState>(world: &W, slot: i32, hook: &str) -> PlayerSlot {
    let player = PlayerSlot(slot);
    assert!(
        world.players().get(player).is_some(),
        "{hook}: the slot {slot} holds no player"
    );
    player
}

/// The second hook of the step record (`func_800A2848`; registered by [`init_footsteps`] with the
/// player's slot): on the surface events a splash at the step's point, then by the **main**
/// player's form the extra effects, the sounds and the shakes of the detonator, the golden
/// Goliath, the big T. rex and the claw-clamber and springy-step shoes of Banjo-Kazooie and
/// Kazooie.
///
/// # Panics
///
/// "the second step hook: the slot ... holds no player" for an empty slot (the original reads
/// through NULL).
#[doc(alias = "func_800A2848")]
pub fn on_step_second<W: FootstepsBounds>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    surface: StepSurface,
    slot: i32,
) {
    let player = hook_player(world, slot, "the second step hook");
    let event = surface.0;
    let splash_event =
        event == EVENT_WATER_STEP || event == EVENT_WATER_SURFACE || event == EVENT_MUD_SPLASH;
    let in_water = world.player(player).in_water() != 0;
    if splash_event {
        step_splash(world, player, event != EVENT_MUD_SPLASH);
    }
    match main_player_transformation(world) {
        TransformationId::DETONATOR => {
            if splash_event || in_water {
                world.step_effect_entry_13(sounds, 14);
            } else {
                world.play_footstep_sound(player, 0x448, 1.0, 5000);
            }
        }
        TransformationId::GOLDEN_GOLIATH => {
            world.shake_for_step(player, 0, 0);
            world.step_effect_entry_13(sounds, 19);
            if event == EVENT_MUD {
                world.step_effect_entry_13(sounds, 20);
            }
        }
        TransformationId::TREX_LARGE => {
            world.shake_for_step(player, 0, 0);
            world.step_effect_entry_13(sounds, 22);
        }
        TransformationId::BANJO_KAZOOIE | TransformationId::KAZOOIE
            if has_shoes_trait(world, player) =>
        {
            match world.player(player).shoes.mode() {
                ShoesMode::CLAW_CLAMBER_BOOTS => world.step_effect_entry_13(sounds, 23),
                ShoesMode::SPRINGY_STEP_SHOES => world.step_effect_entry_13(sounds, 26),
                _ => {}
            }
        }
        _ => {}
    }
}

/// The first hook of the step record (`func_800A2A00`): on the surface events (or in water) a splash
/// at the water, then by the **main** player's form the snowball's sound and steps, the extra
/// effects, the shakes, the van's and the washer's steps and the shoes' extra effects.
///
/// # Panics
///
/// "the first step hook: the slot ... holds no player" for an empty slot.
#[doc(alias = "func_800A2A00")]
pub fn on_step_first<W: FootstepsBounds>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    surface: StepSurface,
    slot: i32,
) {
    let player = hook_player(world, slot, "the first step hook");
    let event = surface.0;
    let splash = event == EVENT_WATER_STEP
        || event == EVENT_WATER_SURFACE
        || world.player(player).in_water() != 0;
    if splash {
        surface_splash(world, player);
    }
    match main_player_transformation(world) {
        TransformationId::SNOWBALL => {
            let amount = world.snowball_amount(player);
            world.snowball_step(player);
            let pitch = remap_clamped(amount, 0.0, 1.0, 1.5, 0.85);
            let volume = truncate_to_i32(remap_clamped(amount, 0.0, 1.0, 8000.0, 32767.0));
            world.play_footstep_sound(player, 0x56E, pitch, volume);
            if amount == 1.0 {
                world.shake_for_step(player, 1, 2);
            }
        }
        TransformationId::GOLDEN_GOLIATH => {
            world.step_effect_entry_10(sounds, 0x13);
            if event == EVENT_MUD {
                world.step_effect_entry_13(sounds, 0x14);
            }
            world.shake_for_step(player, 3, 3);
        }
        TransformationId::TREX_LARGE => {
            world.step_effect_entry_10(sounds, 0x16);
            world.shake_for_step(player, 3, 3);
        }
        TransformationId::TREX_SMALL => world.shake_for_step(player, 1, 2),
        TransformationId::VAN => {
            world.play_footstep_sound_plain(player, 0x4C7, 1.3);
            world.shake_for_step(player, 1, 2);
            world.van_step(player);
        }
        TransformationId::WASHING_MACHINE => {
            world.play_footstep_sound_random_pitch(player, 0x4C1, 0.9, 0.92);
            world.shake_for_step(player, 1, 2);
            world.washer_step(player);
        }
        TransformationId::BANJO_KAZOOIE | TransformationId::KAZOOIE
            if has_shoes_trait(world, player) =>
        {
            match world.player(player).shoes.mode() {
                ShoesMode::CLAW_CLAMBER_BOOTS => world.step_effect_entry_10(sounds, 0x17),
                ShoesMode::SPRINGY_STEP_SHOES => world.step_effect_entry_10(sounds, 0x1A),
                _ => {}
            }
        }
        _ => {}
    }
}

/// Creates the step record of a player and registers the two hooks with the player's slot
/// (`func_800A2D94`): volume 1.0, the record plays for a single player when the game has one.
#[doc(alias = "func_800A2D94")]
pub fn init_footsteps<W: FootstepsBounds>(world: &mut W, player: PlayerSlot) {
    let mut sounds = world.create_step_effect();
    world.player_mut(player).footsteps.set_volume(1.0);
    let single_player = !world.is_multiplayer();
    world.step_effect_single_player(&mut sounds, single_player);
    let slot = world.player(player).slot.0;
    world.register_first_hook(&mut sounds, on_step_first::<W>, slot);
    world.register_second_hook(&mut sounds, on_step_second::<W>, slot);
    world.player_mut(player).footsteps.effect = Some(sounds);
}

/// Frees the step record of a player (`func_800A2D70`). The original leaves the pointer in the
/// block; the block holds no record afterwards.
///
/// # Panics
///
/// "the player has no step effect" where the original hands the free a NULL record.
#[doc(alias = "func_800A2D70")]
pub fn free_footsteps<W: FootstepsBounds>(world: &mut W, player: PlayerSlot) {
    let sounds = world
        .player_mut(player)
        .footsteps
        .effect
        .take()
        .expect("the player has no step effect");
    world.free_step_effect(sounds);
}

/// Places the step effect and refreshes it: with the pitch offset 0.2 in the wading boots' class
/// and the talon trot's states, else 0, at the block's volume (`func_800A2E18`; the original calls
/// `bs_getCurrentState` without its argument).
#[doc(alias = "func_800A2E18")]
#[doc(alias = "func_8009FE58")]
pub fn refresh_footsteps<W: FootstepsBounds>(world: &mut W, player: PlayerSlot) {
    let state = world.player(player).state.current();
    place_step_effect(world, player);
    let table = &world.players().state_table;
    let soft = state_class(table, state) == StateClass::WADING_BOOTS
        || state_has(table, state, StateTraits::TALON_TROT);
    let volume = world.player(player).footsteps.volume;
    with_effect(world, player, |world, sounds| {
        world.step_effect_entry_8(sounds, if soft { 0.2 } else { 0.0 }, volume);
    });
}

/// Places the step effect and settles it (`func_800A2EAC`; the original calls `func_800A2C84`
/// without its argument).
#[doc(alias = "func_800A2EAC")]
pub fn settle_steps<W: FootstepsBounds>(world: &mut W, player: PlayerSlot) {
    place_step_effect(world, player);
    with_effect(world, player, |world, sounds| {
        world.step_effect_entry_9(sounds)
    });
}

/// Clears the record's entry 2, then plays a step of a kind (`func_800A2F90`). No caller in the game
/// (decomp dd255b2).
#[doc(alias = "func_800A2F90")]
pub fn restart_step<W: FootstepsBounds>(world: &mut W, player: PlayerSlot, kind: i8) {
    with_effect(world, player, |world, sounds| {
        world.step_effect_entry_2(sounds, 0)
    });
    step(world, player, kind);
}

/// Places the step effect, stores the kind and plays the step's variant by entry 12
/// (`func_800A2FCC`; the original calls `func_800A2C84` without its argument).
#[doc(alias = "func_800A2FCC")]
pub fn step_variant<W: FootstepsBounds>(world: &mut W, player: PlayerSlot, kind: i8) {
    place_step_effect(world, player);
    world.player_mut(player).footsteps.kind = kind;
    with_effect(world, player, |world, sounds| {
        world.step_effect_entry_12(sounds)
    });
}

/// A step of a kind when the player's animation has passed the frame (`func_800A2CE8`).
#[doc(alias = "func_800A2CE8")]
pub fn step_at_frame<W: FootstepsBounds>(world: &mut W, player: PlayerSlot, frame: f32, kind: i8) {
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(frame)
    {
        step(world, player, kind);
    }
}

/// A step's variant of a kind when the player's animation has passed the frame (`func_800A2D2C`).
#[doc(alias = "func_800A2D2C")]
pub fn step_variant_at_frame<W: FootstepsBounds>(
    world: &mut W,
    player: PlayerSlot,
    frame: f32,
    kind: i8,
) {
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(frame)
    {
        step_variant(world, player, kind);
    }
}
