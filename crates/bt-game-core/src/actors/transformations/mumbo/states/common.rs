//! `actors::transformations::mumbo::states::common` (TU `bs/mum.c`, overlay `bsmum`): what Mumbo's
//! land states share: the state names, the family's bounds and services, the session (the hit
//! spheres, the stick's zones, the model's scale, the wand), the interrupt answers and the stick's
//! speed. The states themselves are the sibling modules; `bs/mum/*.c` are their overlays.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): hooks are `<state>_<script>` functions
//! over the family's bounds ([`MumboBounds`]), the state table's getters are `<state>_hook` (a
//! `match` over the script), and each update ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - A call without arguments (`bsmum_entrypoint_1()`, `bsmum_entrypoint_13()`, `func_8009B7C0()`,
//!   …) passes the player still in `$a0` (G5); the player is passed explicitly.
//! - A float the C passes as its bit pattern through an unprototyped call is the float it stands
//!   for.
//! - The session is `leave_mumbo_session` / `enter_mumbo_session`; the family's class is
//!   [`StateClass::MUMBO`] (the class test of the original is `func_8009E74C` / `func_8009E77C`).
//! - The seven table getters of this TU are the sibling modules' `<state>_hook`; their interrupt
//!   words are [`mumbo_interrupt`] (`bsmum_entrypoint_0`), the detonator's `death_interrupt_hook` and
//!   `answer_interrupt_later_hook` (the death's and the deferring default answers of other owners, G6) and
//!   [`mumbo_drone_interrupt`].
//! - The services the states call on other owners' code are the narrow trait [`MumboServices`]
//!   beside the detonator's bundle ([`DetonatorBounds`]), as the clockwork Kazooie does: the
//!   existing traits of those owners are far wider than the calls made here.

use super::idle::MumboTablesWorld;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::conditions::{FallDamageWorld, on_material_e00};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript,
};
use crate::actors::transformations::detonator::states::DetonatorBounds;
use crate::subsystems::progress::GameFlag;
use bt_audio::sfx::SourceId;
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

// ===================================================================== names

impl PlayerStateId {
    /// Mumbo's idle (`bsmumstill_entrypoint_1`).
    pub const MUMBO_IDLE: Self = Self(0xE5);
    /// Mumbo's walk (`bsmummove_entrypoint_4`).
    pub const MUMBO_WALK: Self = Self(0xE6);
    /// Mumbo's run (`bsmummove_entrypoint_3`).
    pub const MUMBO_RUN: Self = Self(0xE7);
    /// Mumbo's jump (`bsmum_entrypoint_6`).
    pub const MUMBO_JUMP: Self = Self(0xE8);
    /// Mumbo's fall (`bsmum_entrypoint_5`).
    pub const MUMBO_FALL: Self = Self(0xE9);
    /// Mumbo's weak knock-back (`bsmum_entrypoint_7`).
    pub const MUMBO_OW: Self = Self(0xEA);
    /// Mumbo's death (`bsmum_entrypoint_3`).
    pub const MUMBO_DIE: Self = Self(0xEB);
    /// Mumbo's strong knock-back (`bsmum_entrypoint_11`).
    pub const MUMBO_BUMP: Self = Self(0xEC);
    /// Mumbo's somersault (`bsmum_entrypoint_14`).
    pub const MUMBO_SOMERSAULT: Self = Self(0xEE);
    /// Mumbo's landing (`bsmumstill_entrypoint_0`).
    pub const MUMBO_LAND: Self = Self(0xEF);
    /// Mumbo's swimming idle (the swim unit's state, named here for the states that enter it).
    pub const MUMBO_SWIM_IDLE: Self = Self(0xF0);
    /// Mumbo's entry into the water (the swim unit's state).
    pub const MUMBO_SWIM_ENTRY: Self = Self(0xF4);
    /// Mumbo's drone (`bsmum_entrypoint_4`).
    pub const MUMBO_DRONE: Self = Self(0xF5);
    /// Mumbo's rest (`bsmum_entrypoint_12`).
    pub const MUMBO_REST: Self = Self(0xF6);
    /// Mumbo's wand attack (`bsmumattack_entrypoint_0`).
    pub const MUMBO_WAND_ATTACK: Self = Self(0xF7);
    /// Mumbo's hard landing (`bsmumsplat_entrypoint_0`).
    pub const MUMBO_SPLAT: Self = Self(0xFF);
    /// Mumbo casts a spell on a pad (`bsmumcast_entrypoint_4`).
    pub const MUMBO_CAST_SPELL: Self = Self(0x11E);
}

impl InterruptId {
    /// The Mumbo pad asks Mumbo to cast his spell.
    pub const CAST_SPELL: Self = Self(0x43);
}

/// The interrupt of the drone state's default answer (`func_80800130_bsmum`'s `case 0x3F`).
const DRONE_ANSWER_CODE: InterruptId = InterruptId(0x3F);

/// The states in which the pad's interrupt starts the cast.
const CAST_FROM: [PlayerStateId; 4] = [
    PlayerStateId::MUMBO_IDLE,
    PlayerStateId::MUMBO_WALK,
    PlayerStateId::MUMBO_RUN,
    PlayerStateId::MUMBO_WAND_ATTACK,
];

/// The hit spheres' radii and heights of the session: sphere 0, then sphere 1.
const SPHERE_RADII: [f32; 2] = [38.0, 32.0];
const SPHERE_HEIGHTS: [f32; 2] = [15.0, 5.0];
/// The bone sphere 2 follows.
const SPHERE_BONE: i32 = 0xA;
/// The model's scale and the shadow's while the session holds (the session's end puts 1.0 back).
const SESSION_SCALE: f32 = 0.5;
const SESSION_SHADOW: f32 = 2.399_994;

/// The slow, the walking and the running target speeds of the stick (the three functions
/// `bsmummove_entrypoint_2`, `_1` and `_0`).
const CREEP_SPEED: f32 = 80.0;
const WALK_SPEED: f32 = 120.0;
const RUN_SPEED: f32 = 600.0;
/// The stick's distance range that maps to the target speed on the floor `0xE00`.
const FLOOR_DISTANCE: (f32, f32) = (30.0, 150.0);

// ================================================================== the services

/// What Mumbo's land states ask of other owners' code, beyond the detonator's bundle and the wand
/// glow's: one method per original function.
pub trait MumboServices {
    /// `_bamum_entrypoint_4` (`mumbo::show_wand`). Shows or hides the wand.
    fn show_wand(&mut self, player: PlayerSlot, on: bool);
    /// `_bamum_entrypoint_5` (`MumboForm::set_intensity`). The wand's sparkle intensity.
    fn set_wand_intensity(&mut self, player: PlayerSlot, intensity: f32);
    /// `_bawandglow_entrypoint_6` (`WandGlow::reset`). Forgets the wand's glow.
    fn reset_wand_glow(&mut self, player: PlayerSlot);
    /// `_bawandglow_entrypoint_4` (`wand_glow::want_glow`).
    fn want_wand_glow(&mut self, player: PlayerSlot);
    /// `_bawandglow_entrypoint_5` (`wand_glow::drop_glow`).
    fn drop_wand_glow(&mut self, player: PlayerSlot);
    /// `_bawandglow_entrypoint_7` (`wand_glow::fade_glow`).
    fn fade_wand_glow(&mut self, player: PlayerSlot);
    /// `_bawandglow_entrypoint_3` (`wand_glow::strike_with_wand`). The wand's strike (radius).
    fn strike_with_wand(&mut self, player: PlayerSlot, radius: f32);
    /// `func_800DC0C0`. A random float in 0 to 1.
    fn random_unit(&mut self) -> f32;
    /// `func_8009DE38`. A voice of the player (sound, pitch).
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF18`. A voice with a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBF0`. A sound of the player (sound, pitch).
    fn play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009E0DC`. Stops the player's voice.
    fn stop_voice(&mut self, player: PlayerSlot);
    /// `func_8009FE58`. Refreshes the footsteps' surface.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800A2CE8`. A footstep at an animation frame (frame, kind).
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A046C`. Ends the held jiggy's dance.
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `func_8008D544`. Whether the jump ability is learned.
    fn jump_ability_learned(&mut self) -> bool;
    /// `_basudie_entrypoint_2`. Starts the death's flight (slide speed, vertical velocity,
    /// gravity).
    fn start_death(&mut self, player: PlayerSlot, speed: f32, vertical: f32, gravity: f32);
    /// `_basudie_entrypoint_5`. A frame of the death.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The death's end.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `func_8008E944`. The marker stops colliding.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. The marker collides again.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `_badust_entrypoint_3`. A puff of dust at an offset of the player.
    fn puff_at(&mut self, player: PlayerSlot, x: f32, z: f32);
    /// `_badust_entrypoint_9`. A cycle of the dust's puffs.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `_bssplat_entrypoint_0`. The damage of the splat's fall.
    fn apply_splat_damage(&mut self, player: PlayerSlot);
    /// `func_800DA298`. Whether a game flag is set.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a game flag.
    fn set_game_flag(&mut self, flag: GameFlag);
    /// `func_800DA3B8`. Stores a value into a game flag.
    fn store_game_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800FC6B0`. Starts the spell's music track.
    fn start_spell_track(&mut self, track: i32);
    /// `bakey_held`. Whether the button is down.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800FCAE0`. Fades a track (track, volume, time).
    fn fade_track(&mut self, track: i32, volume: i32, time: i32);
    /// `func_800FCA90`. Stops a track.
    fn stop_track(&mut self, track: i32);
    /// `_chjujubagfx_entrypoint_2`. The spell bag's effect at the cast.
    fn spell_bag_effect(&mut self, player: PlayerSlot);
    /// `_badata_entrypoint_32`. The state a locked player's cast leaves for.
    fn cutscene_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800C8A98`. Allocates a light; 0 is none.
    fn allocate_light(&mut self) -> u32;
    /// `func_800C8B84`. Resets a light to its defaults.
    fn reset_light(&mut self, light: u32);
    /// `func_80092C48`. The position of the wand's tip.
    fn wand_tip(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800C8CB8`. Places a light.
    fn set_light_position(&mut self, light: u32, position: &Vec3);
    /// `func_800C8D4C`. Colours a light (red, green, blue).
    fn set_light_color(&mut self, light: u32, red: i32, green: i32, blue: i32);
    /// `func_800C8E84`. The radii of a light (near, far).
    fn set_light_radii(&mut self, light: u32, near: f32, far: f32);
    /// `func_8001210C(1)`. Whether the light is bright.
    fn bright_light(&mut self) -> bool;
    /// `func_800C31DC`. The pitch of a sound source.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
}

/// What the states of Mumbo's family ask of the world (`MumboBounds`, T3).
pub trait MumboBounds:
    DetonatorBounds + MumboServices + FallDamageWorld + MumboTablesWorld
{
}

impl<W> MumboBounds for W where
    W: DetonatorBounds + MumboServices + FallDamageWorld + MumboTablesWorld
{
}

// ================================================================== the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
pub(super) fn row<W>(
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

// ================================================================== the session

/// Leaves the family (`bsmum_entrypoint_1`, K&R; every exit hook of the family): unless the next
/// state is of Mumbo's class, the egg option, the hit spheres, the stick's zones, the model's
/// scale and the shadow are put back and the wand is hidden.
#[doc(alias = "bsmum_entrypoint_1")]
#[doc(alias = "_bsmum_entrypoint_1")]
pub fn leave_mumbo_session<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::MUMBO)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.hit_spheres.restore();
    block.stick.reset_zones();
    block.model.set_scale(1.0);
    world.show_wand(player, false);
    world.player_mut(player).model.set_shadow_scale(1.0);
}

/// Enters the family (`bsmum_entrypoint_2`, K&R; every enter hook of the family): unless the
/// previous state is of Mumbo's class, the hit spheres are saved and set, the stick's zones
/// widened, the idle hands raised, the model's scale and the shadow's set, the wand shown and the
/// egg option set.
#[doc(alias = "bsmum_entrypoint_2")]
#[doc(alias = "_bsmum_entrypoint_2")]
pub fn enter_mumbo_session<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::MUMBO)
    {
        return;
    }
    let block = world.player_mut(player);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, SPHERE_RADII[0]);
    block.hit_spheres.set_height(0, SPHERE_HEIGHTS[0]);
    block.hit_spheres.set_radius(1, SPHERE_RADII[1]);
    block.hit_spheres.set_height(1, SPHERE_HEIGHTS[1]);
    block.hit_spheres.set_bone(2, SPHERE_BONE);
    block.stick.set_three_zones_wide();
    block.appearance.set_idle_hands(1);
    block.model.set_scale(SESSION_SCALE);
    world.show_wand(player, true);
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    block.model.set_shadow_scale(SESSION_SHADOW);
}

// ================================================================== the interrupts

/// The interrupt of nine states (`bsmum_entrypoint_0`, reached through the core2 trampoline
/// `_bsmum_entrypoint_0`, `TransformationsWorld::answer_mumbo_interrupt`): the pad's request to
/// cast starts the cast in the idle, the walk, the run and the wand attack and is ignored
/// elsewhere; any other interrupt goes to the answer of most states.
#[doc(alias = "bsmum_entrypoint_0")]
#[doc(alias = "_bsmum_entrypoint_0")]
pub fn mumbo_interrupt<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::CAST_SPELL {
        let current = world.player(player).state.current();
        if CAST_FROM.contains(&current) {
            world.set_state(player, PlayerStateId::MUMBO_CAST_SPELL);
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
        } else {
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::IGNORED);
        }
        return;
    }
    world.answer_interrupt(player);
}

/// The drone state's interrupt (`func_80800130_bsmum`): the code 0x3F gets the default answer
/// first, then the drone's hook answers (both run for that code; the original has no `else`).
#[doc(alias = "func_80800130_bsmum")]
pub fn mumbo_drone_interrupt<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == DRONE_ANSWER_CODE {
        world.answer_interrupt(player);
    }
    world.drone_interrupt(player);
}

// ================================================================== the stick's speed

/// The running target speed (`bsmummove_entrypoint_0`; K&R, the argument is not read).
#[doc(alias = "bsmummove_entrypoint_0")]
#[doc(alias = "_bsmummove_entrypoint_0")]
pub fn mumbo_run_speed() -> f32 {
    RUN_SPEED
}

/// The walking target speed (`bsmummove_entrypoint_1`; K&R, the argument is not read).
#[doc(alias = "bsmummove_entrypoint_1")]
#[doc(alias = "_bsmummove_entrypoint_1")]
pub fn mumbo_walk_speed() -> f32 {
    WALK_SPEED
}

/// The slow target speed (`bsmummove_entrypoint_2`; K&R, the argument is not read).
#[doc(alias = "bsmummove_entrypoint_2")]
#[doc(alias = "_bsmummove_entrypoint_2")]
pub fn mumbo_creep_speed() -> f32 {
    CREEP_SPEED
}

/// Maps the stick to the target speed (`bsmum_entrypoint_13`, K&R: the player comes from the
/// caller): on the floor `0xE00` and standing, by the stick's distance, else by the zone: the
/// first zone creeps to walks, the second walks to runs.
#[doc(alias = "bsmum_entrypoint_13")]
#[doc(alias = "_bsmum_entrypoint_13")]
pub fn apply_mumbo_stick_speed<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let zone_position = block.stick.zone_position();
    let zone = block.stick.zone();
    if on_material_e00(world, player) && world.player(player).is_stable() {
        let block = world.player_mut(player);
        if zone == StickZone::Dead {
            block.physics.set_target_speed(0.0);
        } else {
            let distance = block.stick.distance();
            block
                .physics
                .set_target_speed(lerp(distance, FLOOR_DISTANCE.0, FLOOR_DISTANCE.1));
        }
        return;
    }
    let block = world.player_mut(player);
    match zone {
        StickZone::Dead => block.physics.set_target_speed(0.0),
        StickZone::First => block.physics.set_target_speed(lerp(
            zone_position,
            mumbo_creep_speed(),
            mumbo_walk_speed(),
        )),
        StickZone::Second => block.physics.set_target_speed(lerp(
            zone_position,
            mumbo_walk_speed(),
            mumbo_run_speed(),
        )),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names are the state numbers of the game's table; the oracle sees them through the
    /// states that name each other, but not the ones no state of this unit enters.
    #[test]
    fn the_state_names_are_the_numbers_of_the_table() {
        let names = [
            (PlayerStateId::MUMBO_IDLE, 0xE5),
            (PlayerStateId::MUMBO_WALK, 0xE6),
            (PlayerStateId::MUMBO_RUN, 0xE7),
            (PlayerStateId::MUMBO_JUMP, 0xE8),
            (PlayerStateId::MUMBO_FALL, 0xE9),
            (PlayerStateId::MUMBO_OW, 0xEA),
            (PlayerStateId::MUMBO_DIE, 0xEB),
            (PlayerStateId::MUMBO_BUMP, 0xEC),
            (PlayerStateId::MUMBO_SOMERSAULT, 0xEE),
            (PlayerStateId::MUMBO_LAND, 0xEF),
            (PlayerStateId::MUMBO_SWIM_IDLE, 0xF0),
            (PlayerStateId::MUMBO_SWIM_ENTRY, 0xF4),
            (PlayerStateId::MUMBO_DRONE, 0xF5),
            (PlayerStateId::MUMBO_REST, 0xF6),
            (PlayerStateId::MUMBO_WAND_ATTACK, 0xF7),
            (PlayerStateId::MUMBO_SPLAT, 0xFF),
            (PlayerStateId::MUMBO_CAST_SPELL, 0x11E),
        ];
        for (name, number) in names {
            assert_eq!(name, PlayerStateId(number));
        }
    }
}
