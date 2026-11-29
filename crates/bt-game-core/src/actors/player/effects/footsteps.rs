//! The footsteps (`Footsteps`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/footsteps.md` fills it in
//! step by step. Wave 4c's step K1b ports [`place_step_effect`] (`func_800A2C84`) and [`step`]
//! (`func_800A2EEC`), with the new [`StepEffectWorld`]: the three entries of 4d's `fx/step` they call.

use crate::actors::player::state_machine::{state_class, state_has};
use crate::actors::player::{PlayerSlot, PlayersState, StateClass, StateTraits};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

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
