//! `actors::player::states::first_person::combat` (TU `bs/firstp.c`): firing and ammunition,
//! the egg's spawn, the freeze egg's hook, the hit spheres, the contact with other players,
//! hits, dying's start and knockback of the first person.
//!
//! Declared empty by wave 4d's step 4d-0, filled by step K-S5 (the fire state's reset:
//! [`reset_fire`], [`clear_fire_state`]) and by unit s5/combat (the rest).
//!
//! What the functions ask of the rest of the game is the narrow trait [`CombatServices`]: one
//! method per original callee outside the player's own blocks (the ammunition of the single
//! player and of the deathmatch, the health, the match's state, the egg cursor, the camera, the
//! sounds, the other players). The bound of the functions is [`CombatBounds`].
//!
//! Equivalence decisions:
//! - The single player and the deathmatch are told apart by `deathmatch.is_some()` (the
//!   original tests the word at +0x158 for 0).
//! - The out-pointers of the originals are results: [`take_fire_request`] returns the state the
//!   shot goes to (the original returns whether there is one and writes the state), `aim_ray`
//!   returns the origin and the direction.
//! - The two deferred hooks [`fire_egg`] and [`freeze_hit`] receive the slot of the player as
//!   their one word (the original calls `func_800F53D0` with the hook's argument still in the
//!   argument register) and read the first person's memory when the queue runs, which is past
//!   the session when the player has left it: a glitch candidate that panics.
//! - The original's `func_80802D14` has no `return`: it passes its callee's result on; the port
//!   returns it. So does `func_80802C90` (the callee's count tells whether there is ammunition).
//! - The knockback's variant is read from the memory ([`super::FirstPersonMemory::knockback_variant`]);
//!   no function of the unit stores it (the assembly of `func_80808F38` has no store to +0x104),
//!   so it stays at the memory's initial value.
//! - The five animation pairs the fire states, the hit, the two deaths and the dash play are read by
//!   [`FirstPersonTables::animation_pair`], the fire's single animation by
//!   [`FirstPersonTables::fire_animation`] (the core unit's pairs joined them with part 1).

use super::movement::set_walk_targets;
use super::viewmodel::{ViewModelBounds, ViewModelServices, play_view_model_animation};
use super::{
    FirstPersonTables, character, memory, memory_mut,
    movement::{MovementBounds, MovementServices},
    tables,
};
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::collision::hit_spheres::SphereAnchor;
use crate::actors::player::states::memory::StateMemory;
use crate::actors::player::{
    InterruptId, PlayerFlagId, PlayerSlot, PlayerStateId, PlayersState, StepTimerId,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::countdown_step;
use bt_render::animation::controller::PlaybackType;

/// The shot's row of an egg (`D_8080AC24`, four words): which state fires it (0 or 1), the
/// egg's speed and two cooldowns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EggShot {
    pub kind: i32,
    pub speed: f32,
    pub refire: f32,
    pub rapid: f32,
}

/// What [`take_hit`] decided (the original returns 0, 1 or 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOutcome {
    /// The state does not take hits, or the player is invulnerable.
    Ignored = 0,
    /// The hit was taken and the player is alive (or the match's rules spared it).
    Hurt = 1,
    /// The hit killed the player.
    Killed = 2,
}

/// An animation of a pair (`FirstPersonAnimationEvent`): the animation (0 for none) and its
/// duration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairAnimation {
    pub animation: i16,
    pub duration: f32,
}

/// Which of the first person's animation pairs [`FirstPersonTables::animation_pair`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationPairKind {
    /// The hit's pair (`func_808026AC`: `D_8080B0C8` and `D_8080B0F0`).
    Hurt,
    /// The first death's pair (`func_80802700`: `D_8080B118` and `D_8080B140`).
    FirstDeath,
    /// The second death's pair (`func_80802754`: `D_8080B168` and `D_8080B190`).
    SecondDeath,
    /// The dash's pair (`func_808025C8`: `D_8080B1B8` and `D_8080B1E0`).
    Dash,
    /// The heavy fire's pair (`func_8080261C`: `D_8080B208` and `D_8080B230`).
    HeavyFire,
}

/// The combat's ROM tables: `D_8080AC24` (the shot per egg), `D_8080ACF8`, `D_8080AD4C`,
/// `D_8080ADA0` (the aim records of the states 0x166, 0x165 and 0x164), `D_8080AC94` (100 bytes:
/// ammunition and health rows), `D_8080A650` (knockback rows of five floats), `D_8080B4A4` (the
/// freeze sound, 8 bytes), `D_8080B4AC`, `D_8080B4B8`, `D_8080B4C4` (the hit spheres' points) and
/// the six animation tables of the three pairs (`D_8080B0C8`, `D_8080B0F0`, `D_8080B118`,
/// `D_8080B140`, `D_8080B168`, `D_8080B190`: five rows each). No value of them is in the code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombatTables {
    /// Row 0 is egg 1.
    pub egg_shots: Vec<EggShot>,
    /// Per state 0x166, 0x165, 0x164: row 0 is index 1.
    pub aim_records: [Vec<[u16; 7]>; 3],
    pub match_rows: Vec<u8>,
    /// Row per variant: speed, vertical speed, gravity, time and the table's fifth value.
    pub knockback: Vec<[f32; 5]>,
    pub freeze_sound: Vec<u8>,
    pub sphere_points: [Vec3; 3],
    /// Per pair kind: the first and the second animation of each character 1 to 5.
    pub animation_pairs: [Vec<(PairAnimation, PairAnimation)>; 5],
    /// `D_8080B258`: the fire animation of each character 1 to 5.
    pub fire_animations: Vec<PairAnimation>,
}

impl FirstPersonTables {
    /// The shot's row of an egg (`func_808027A8`).
    ///
    /// # Panics
    ///
    /// For egg 0, where the original reads before the table (G-2), and for an egg beyond it.
    #[must_use]
    #[doc(alias = "func_808027A8_bsfirstp")]
    pub fn egg_shot(&self, egg: i16) -> &EggShot {
        usize::try_from(i32::from(egg) - 1)
            .ok()
            .and_then(|row| self.combat.egg_shots.get(row))
            .unwrap_or_else(|| {
                panic!(
                    "first_person: egg {egg} is outside the shot table of {} rows",
                    self.combat.egg_shots.len()
                )
            })
    }

    /// A nibble of an egg aim record (`bsfirstp_entrypoint_3`): the record of the state's table
    /// (0x164 to 0x166) at `index` (1 and up; 0 gives 0), the halfword `field >> 2` and in it
    /// the nibble `field & 3` counted from the top.
    ///
    /// # Panics
    ///
    /// For a state other than the three, where the original reads a local that was never
    /// written (G-3), and for an index or a field beyond the tables.
    #[must_use]
    #[doc(alias = "bsfirstp_entrypoint_3")]
    pub fn aim_record_field(&self, state: i32, index: i32, field: i32) -> u32 {
        if index == 0 {
            return 0;
        }
        let table = match state {
            0x166 => 0,
            0x165 => 1,
            0x164 => 2,
            _ => panic!("first_person: aim record of an unknown state"),
        };
        let record = usize::try_from(index - 1)
            .ok()
            .and_then(|row| self.combat.aim_records[table].get(row))
            .unwrap_or_else(|| panic!("first_person: aim record {index} is outside the table"));
        let half = usize::try_from(field >> 2)
            .ok()
            .and_then(|word| record.get(word))
            .copied()
            .unwrap_or_else(|| {
                panic!("first_person: aim record field {field} is outside the record")
            });
        let half = u32::from(half);
        match field & 3 {
            0 => half >> 12,
            1 => (half >> 8) & 0xF,
            2 => (half >> 4) & 0xF,
            _ => half & 0xF,
        }
    }

    /// The first and the second animation of a pair for the character (`func_808026AC`,
    /// `func_80802700`, `func_80802754`, `func_808025C8`, `func_8080261C`).
    ///
    /// # Panics
    ///
    /// For character 0 and for one beyond 5, where the original reads outside the table (G-2).
    #[must_use]
    #[doc(alias = "func_808026AC_bsfirstp")]
    #[doc(alias = "func_80802700_bsfirstp")]
    #[doc(alias = "func_80802754_bsfirstp")]
    #[doc(alias = "func_808025C8_bsfirstp")]
    #[doc(alias = "func_8080261C_bsfirstp")]
    pub fn animation_pair(
        &self,
        kind: AnimationPairKind,
        character: super::FirstPersonCharacter,
    ) -> (PairAnimation, PairAnimation) {
        let rows = &self.combat.animation_pairs[kind as usize];
        usize::try_from(character.0 - 1)
            .ok()
            .and_then(|row| rows.get(row))
            .copied()
            .unwrap_or_else(|| {
                panic!(
                    "first_person: character {} is outside the animation pair table",
                    character.0
                )
            })
    }

    /// The animation the fire plays on the view model for the character (`func_80802670`).
    ///
    /// # Panics
    ///
    /// For character 0 and for one beyond 5, where the original reads outside the table (G-2).
    #[must_use]
    #[doc(alias = "func_80802670_bsfirstp")]
    pub fn fire_animation(&self, character: super::FirstPersonCharacter) -> PairAnimation {
        usize::try_from(character.0 - 1)
            .ok()
            .and_then(|row| self.combat.fire_animations.get(row))
            .copied()
            .unwrap_or_else(|| {
                panic!(
                    "first_person: character {} is outside the fire animation table",
                    character.0
                )
            })
    }
}

/// What the combat asks of the rest of the game (one method per original callee, the oracle
/// stubs them): the ammunition, the health, the match, the egg cursor, the camera, the sounds
/// and the other players.
pub trait CombatServices {
    /// `func_80094430`: unlimited eggs for a time (single player).
    fn set_unlimited_eggs(&mut self, player: PlayerSlot, time: f32);
    /// `func_80094510`: the selected egg (single player).
    fn selected_egg(&mut self, player: PlayerSlot) -> i32;
    /// `func_80094BC0`: the supply of the selected egg (single player).
    fn egg_supply(&mut self, player: PlayerSlot) -> i32;
    /// `func_80094C0C`: spends an egg (single player).
    fn spend_egg(&mut self, player: PlayerSlot);
    /// `func_80094A10`: the next egg (single player).
    fn cycle_egg(&mut self, player: PlayerSlot) -> i32;
    /// `_badeathmatch_entrypoint_8`: unlimited eggs for a time (deathmatch).
    fn deathmatch_set_unlimited(&mut self, player: PlayerSlot, time: f32);
    /// `_badeathmatch_entrypoint_6`: the egg the deathmatch shows.
    fn deathmatch_shown_egg(&mut self, player: PlayerSlot) -> i32;
    /// `_badeathmatch_entrypoint_9`: the deathmatch's count of an egg.
    fn deathmatch_count(&mut self, player: PlayerSlot, egg: i32) -> i32;
    /// `_badeathmatch_entrypoint_5`: changes the deathmatch's ammunition of an egg.
    fn deathmatch_change_ammo(&mut self, player: PlayerSlot, egg: i32, delta: i32);
    /// `_badeathmatch_entrypoint_0`: the deathmatch's next egg.
    fn deathmatch_cycle_egg(&mut self, player: PlayerSlot) -> i32;
    /// `_badeathmatch_entrypoint_10`: sets the deathmatch's ammunition and maximum of an egg.
    fn deathmatch_set_ammo(&mut self, player: PlayerSlot, egg: i32, ammo: i32, max: i32);
    /// `func_800FC660`: starts a music track.
    fn start_track(&mut self, track: i32);
    /// `func_800A18C8`: the deathmatch's highest health.
    fn init_deathmatch_health(&mut self, player: PlayerSlot, max: i32);
    /// `func_800A1870`: sets the health.
    fn set_health(&mut self, player: PlayerSlot, value: i32);
    /// `func_800A17A8`: changes the health.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800A1718`: the health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `bakey_pressed`.
    fn button_pressed(&mut self, player: PlayerSlot, button: i32) -> bool;
    /// `bakey_held`.
    fn button_held(&mut self, player: PlayerSlot, button: i32) -> bool;
    /// `func_8009E674`: whether the current state has a trait.
    fn current_state_has(&mut self, player: PlayerSlot, traits: u32) -> bool;
    /// `func_8009CA70`: whether a state has a trait.
    fn state_has(&mut self, player: PlayerSlot, state: PlayerStateId, traits: u32) -> bool;
    /// `func_8009E0AC`: sets whether the player's sounds are positional.
    fn set_positional(&mut self, player: PlayerSlot, positional: u32);
    /// `func_80802A40`: the reaction sound (K-S5's `play_reaction`).
    fn play_reaction(&mut self, player: PlayerSlot, index: i32) -> bool;
    /// `func_8009D89C`: the fallback voice.
    fn play_fallback_voice(&mut self, player: PlayerSlot, volume: f32);
    /// `_baeggcursor_entrypoint_8`: pulses the egg cursor.
    fn pulse_egg_cursor(&mut self, player: PlayerSlot);
    /// `_baeggcursor_entrypoint_3`: where the egg cursor is.
    fn egg_cursor_position(&mut self, player: PlayerSlot) -> [f32; 2];
    /// `func_800A4C68` and `func_800C5008`: a screen point scaled to the player's viewport.
    fn scale_to_viewport(&mut self, player: PlayerSlot, point: [f32; 2]) -> [f32; 2];
    /// `func_800A4C68` and `func_800C4E58`: a viewport point (with its depth) in the world.
    fn unproject_from_screen(&mut self, player: PlayerSlot, point: &Vec3) -> Vec3;
    /// `func_800A4CE8`: where the player's camera is.
    fn view_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bainvisible_entrypoint_7`: sets the limits of the player's alpha.
    fn set_alpha_limits(&mut self, player: PlayerSlot, mode: i32, from: f32, to: f32, time: f32);
    /// `_bainvisible_entrypoint_3`: clears the alpha's limits.
    fn clear_alpha_limits(&mut self, player: PlayerSlot);
    /// `_baeggsetup_entrypoint_3`: spawns the egg now.
    fn spawn_egg(&mut self, owner: u32, egg: i32, origin: &Vec3, target: &Vec3, direction: &Vec3);
    /// `_ch1pfreeze_entrypoint_1`: freezes the player's body; its marker.
    fn freeze_player(&mut self, slot: u32) -> Option<MarkerId>;
    /// `func_8010D930`: plays a sound at a point.
    fn play_sound_at(&mut self, pool: i32, pan_mode: i32, position: &Vec3, sound: &[u8]);
    /// `func_8009E4E0`: sets or clears the anchor of a hit sphere.
    fn set_hit_sphere_anchor(
        &mut self,
        player: PlayerSlot,
        sphere: i32,
        anchor: Option<SphereAnchor<Self>>,
    ) where
        Self: Sized;
    /// `func_8009E154`: where a hit sphere is.
    fn hit_sphere_position(&mut self, player: PlayerSlot, sphere: i32) -> Vec3;
    /// `func_8009E138`: the radius of a hit sphere.
    fn hit_sphere_radius(&mut self, player: PlayerSlot, sphere: i32) -> f32;
    /// `func_800F5898`: the number of player slots.
    fn player_count(&mut self) -> i32;
    /// `func_800F53E4`: whether a slot is in use.
    fn player_in_use(&mut self, slot: i32) -> bool;
    /// `func_800F7C58`: sends a player an interrupt with a word.
    fn send_interrupt_with_word(&mut self, slot: i32, interrupt: i32, word: i32);
    /// `_gcstatusDll_entrypoint_20`: the match's mode.
    fn match_mode(&mut self) -> i32;
    /// `_gcstatusDll_entrypoint_14`: the match's kind of game.
    fn game_kind(&mut self) -> i32;
    /// `_gcstatusDll_entrypoint_15`: the match's designated player.
    fn designated_player(&mut self) -> i32;
    /// `func_80101180`: sends a message to the actor of an id.
    fn send_message_to_actor_id(&mut self, actor: i32, message: i32, word: i32);
    /// `_bamotor_entrypoint_0`: the rumble.
    fn rumble(&mut self, player: PlayerSlot, strength: f32, time: f32);
    /// `func_800F7F98`: freezes (1) or frees (0) the input of the player of a slot.
    fn set_input_frozen(&mut self, slot: i32, frozen: i32);
    /// `func_800F7E64`: gives the player of a slot a transformation (and loads its model).
    fn become_transformation(&mut self, slot: i32, transformation: i32);
    /// `func_8008E944`: the player's marker stops colliding.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`: the player's marker collides.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `_bababykaz_entrypoint_14`: gives the clockwork Kazooie's input back.
    fn unlock_clockwork_input(&mut self, player: PlayerSlot);
    /// `func_8009FFD8`: sets the animation's, the yaw's, the turn's and the physics' mode.
    fn set_modes(&mut self, player: PlayerSlot, animation: i32, yaw: i32, turn: i32, physics: i32);
    /// `_basudie_entrypoint_1`: announces the death.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `func_800EA068`: whether the map has an option.
    fn map_has_option(&mut self, option: i32) -> bool;
}

/// The bound of the combat's functions.
pub trait CombatBounds: MovementBounds + ViewModelBounds + CombatServices {}

impl<W> CombatBounds for W where W: MovementBounds + ViewModelBounds + CombatServices {}

/// The ticks of the single player's step timer 0 (`_batimer_set(player, 0, ..)`).
const FREEZE_TIMER: StepTimerId = StepTimerId(0);
/// The state of a frozen player (`bs_getCurrentState` is compared with it).
const FROZEN_STATE: PlayerStateId = PlayerStateId(0xD9);

fn is_deathmatch<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).deathmatch.is_some()
}

// ================================================================ ammunition

/// Match rows into the deathmatch's ammunition (`bsfirstp_entrypoint_4`): for the eggs 1 to 7
/// the ammunition and the maximum of the row's pair.
///
/// # Panics
///
/// For a row outside the table (the original reads outside `D_8080AC94`).
#[doc(alias = "bsfirstp_entrypoint_4")]
pub fn apply_match_ammo<W: CombatBounds>(world: &mut W, player: PlayerSlot, row: i32) {
    for egg in 1..8 {
        let at = usize::try_from(row * 14 + 2 * (egg - 1))
            .ok()
            .filter(|&at| at + 1 < tables(world).combat.match_rows.len())
            .unwrap_or_else(|| {
                panic!("first_person: match row {row} is outside the ammunition table")
            });
        let rows = &tables(world).combat.match_rows;
        let (ammo, max) = (i32::from(rows[at]), i32::from(rows[at + 1]));
        world.deathmatch_set_ammo(player, egg, ammo, max);
    }
}

/// The match's health into the player (`bsfirstp_entrypoint_5`): the byte at row * 5 + column
/// less 0x92 of the match table is the highest health of the deathmatch and the health.
///
/// # Panics
///
/// For a column and row outside the table.
#[doc(alias = "bsfirstp_entrypoint_5")]
pub fn apply_match_health<W: CombatBounds>(
    world: &mut W,
    player: PlayerSlot,
    column: i32,
    row: i32,
) {
    let at = row.wrapping_mul(5).wrapping_add(column).wrapping_sub(0x92);
    let value = usize::try_from(at)
        .ok()
        .and_then(|at| tables(world).combat.match_rows.get(at))
        .map(|&byte| i32::from(byte))
        .unwrap_or_else(|| {
            panic!("first_person: match health row {row} column {column} is outside the table")
        });
    world.init_deathmatch_health(player, value);
    world.set_health(player, value);
}

/// Unlimited eggs for a time (`func_80802BE8`).
#[doc(alias = "func_80802BE8_bsfirstp")]
pub fn set_unlimited_ammo<W: CombatBounds>(world: &mut W, player: PlayerSlot, time: f32) {
    if is_deathmatch(world, player) {
        world.deathmatch_set_unlimited(player, time);
    } else {
        world.set_unlimited_eggs(player, time);
    }
}

/// The selected egg (`func_80802C30`).
#[doc(alias = "func_80802C30_bsfirstp")]
fn selected_egg<W: CombatBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    if is_deathmatch(world, player) {
        world.deathmatch_shown_egg(player)
    } else {
        CombatServices::selected_egg(world, player)
    }
}

/// The click of an empty gun (`func_80802C6C`; its argument is unread).
#[doc(alias = "func_80802C6C_bsfirstp")]
fn play_empty_click<W: CombatBounds>(world: &mut W) {
    world.start_track(15);
}

/// Whether there is ammunition for the selected egg (`func_80802C90`; the original has no
/// `return` and hands its callee's count through).
#[doc(alias = "func_80802C90_bsfirstp")]
fn has_ammo<W: CombatBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let count = if is_deathmatch(world, player) {
        let egg = world.deathmatch_shown_egg(player);
        world.deathmatch_count(player, egg)
    } else {
        world.egg_supply(player)
    };
    count != 0
}

/// Spends the ammunition of an egg (`func_80802CD8`).
#[doc(alias = "func_80802CD8_bsfirstp")]
fn spend_ammo<W: CombatBounds>(world: &mut W, player: PlayerSlot, egg: i16) {
    if is_deathmatch(world, player) {
        world.deathmatch_change_ammo(player, i32::from(egg), -1);
    } else {
        world.spend_egg(player);
    }
}

/// The next egg (`func_80802D14`; the original has no `return` and hands its callee's result
/// through).
#[doc(alias = "func_80802D14_bsfirstp")]
fn cycle_ammo<W: CombatBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    if is_deathmatch(world, player) {
        world.deathmatch_cycle_egg(player)
    } else {
        world.cycle_egg(player)
    }
}

// ================================================================ the fire state

/// Takes the pending shot request (`func_80802D50`): the state the shot goes to (0xD8 for the
/// row's kind 0, 0xD6 for kind 1), or `None` when there is no shot (no request; or none of the
/// ammunition: the click, or the next egg for a held request).
///
/// # Panics
///
/// For a row of another kind (G-6: the original leaves the out-parameter unset).
#[doc(alias = "func_80802D50_bsfirstp")]
pub fn take_fire_request<W: CombatBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<PlayerStateId> {
    let ammo = has_ammo(world, player);
    let request = memory(world, player).shot_request;
    match request {
        0 => return None,
        1 if !ammo => {
            let memory = memory_mut(world, player);
            memory.shot_request = 0;
            if memory.empty_clicked == 0 {
                memory.empty_clicked = 1;
                play_empty_click(world);
            }
            return None;
        }
        2 if !ammo => {
            let memory = memory_mut(world, player);
            memory.shot_request = 0;
            match memory.empty_clicked {
                0 => {
                    memory.empty_clicked = 1;
                    play_empty_click(world);
                }
                1 => {
                    let egg = cycle_ammo(world, player);
                    let memory = memory_mut(world, player);
                    memory.egg = egg as i16;
                    start_shot(world, player);
                }
                _ => {}
            }
            return None;
        }
        _ => {}
    }
    match start_shot(world, player) {
        0 => Some(PlayerStateId(0xD8)),
        1 => Some(PlayerStateId(0xD6)),
        kind => panic!("first_person: egg shot of kind {kind} is unknown"),
    }
}

/// Starts the shot of the memory's egg and returns the row's kind (`func_80802E7C`).
fn start_shot<W: CombatBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    let egg = memory(world, player).egg;
    let shot = *tables(world).egg_shot(egg);
    memory_mut(world, player).begin_shot(&shot)
}

impl super::FirstPersonMemory {
    /// Starts a shot on the memory alone (`func_80802E7C`): the fire state is 2, the request is
    /// done and remembered, the clicks start over and the cooldowns are the row's. Returns the
    /// row's kind.
    #[doc(alias = "func_80802E7C_bsfirstp")]
    fn begin_shot(&mut self, shot: &EggShot) -> i32 {
        let previous = self.shot_request;
        self.fire_state = 2;
        self.shot_request = 0;
        self.empty_clicked = 0;
        self.previous_request = previous;
        self.refire_time = shot.refire;
        self.rapid_time = shot.rapid;
        shot.kind
    }
}

/// Resets the fire state (`func_80802ED4`, and its wrapper `func_80802F00`): the original stores
/// 4 and then calls [`clear_fire_state`], which stores 0, so the state ends at 0; the first store
/// is kept in the order of the original.
#[doc(alias = "func_80802ED4_bsfirstp")]
#[doc(alias = "func_80802F00_bsfirstp")]
pub fn reset_fire<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).fire_state = 4;
    clear_fire_state(world, player);
}

/// Sets the fire state to ready (`func_80803124`; its second argument is unread).
#[doc(alias = "func_80803124_bsfirstp")]
pub fn clear_fire_state<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).fire_state = 0;
}

/// The fire state's frame (`func_80802F20`): without the fire bit of the state's row the state
/// is cleared once; with it the button's press and hold are read, and the state ready (0), the
/// held cooldown (1), the shot (2) and the locked state (3) step their cooldowns.
#[doc(alias = "func_80802F20_bsfirstp")]
pub fn update_fire<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    if !world.current_state_has(player, FIRE_TRAIT) {
        if memory(world, player).fire_state != 4 {
            clear_fire_state(world, player);
        }
        return;
    }
    if memory(world, player).fire_state == 4 {
        clear_fire_state(world, player);
    }
    if world.button_pressed(player, FIRE_BUTTON) {
        memory_mut(world, player).fire_pressed = 1;
    }
    let held = world.button_held(player, FIRE_BUTTON);
    memory_mut(world, player).fire_held = i16::from(held);
    let delta = MovementServices::unclamped_delta(world);
    match memory(world, player).fire_state {
        0 => {
            if memory(world, player).fire_pressed != 0 {
                request_shot(world, player, 2);
            } else if memory(world, player).fire_held != 0 {
                request_shot(world, player, 1);
            }
        }
        1 => {
            let memory = memory_mut(world, player);
            if countdown_step(&mut memory.rapid_time, delta) {
                memory.fire_state = 0;
            }
            if memory.fire_pressed != 0 {
                request_shot(world, player, 2);
            }
        }
        2 => {
            let memory = memory_mut(world, player);
            if countdown_step(&mut memory.refire_time, delta) {
                memory.fire_state = 1;
            }
            if countdown_step(&mut memory.rapid_time, delta) {
                memory.fire_state = 0;
            }
        }
        3 => {
            let memory = memory_mut(world, player);
            countdown_step(&mut memory.refire_time, delta);
            countdown_step(&mut memory.rapid_time, delta);
            memory.fire_pressed = 0;
        }
        _ => {}
    }
}

/// The state row's trait bit that lets the player fire (`func_8009E674`'s mask).
const FIRE_TRAIT: u32 = 0x10000;
/// The button that fires (`bakey_pressed` and `bakey_held`).
const FIRE_BUTTON: i32 = 1;

/// Asks for a shot of a level (`func_808030E0`): the press is used up, and a request of a lower
/// level is replaced by this one with the selected egg.
#[doc(alias = "func_808030E0_bsfirstp")]
fn request_shot<W: CombatBounds>(world: &mut W, player: PlayerSlot, level: i16) {
    memory_mut(world, player).fire_pressed = 0;
    if memory(world, player).shot_request < level {
        memory_mut(world, player).shot_request = level;
        let egg = selected_egg(world, player);
        memory_mut(world, player).egg = egg as i16;
    }
}

// ================================================================ the egg's spawn

/// The memory of a player that has the first person's memory; else the hook's panic.
fn queued_memory_mut<'a, W: PlayersState>(
    world: &'a mut W,
    player: PlayerSlot,
    message: &'static str,
) -> &'a mut super::FirstPersonMemory {
    match &mut world.player_mut(player).state_memory {
        Some(StateMemory::FirstPerson(memory)) => memory,
        _ => panic!("{message}"),
    }
}

/// The deferred spawn of the egg (`bsfirstp_entrypoint_10`): the hook's one word is the player's
/// slot. The shot flies along the cursor's ray, at the row's speed, with the strafe's push; the
/// player's reaction sounds, the cursor pulses, the player's alpha fades, the egg spawns and
/// the ammunition is spent.
///
/// # Panics
///
/// When the player holds no first person memory when the queue runs (the original reads
/// through a stale pointer: a glitch candidate).
#[doc(alias = "bsfirstp_entrypoint_10")]
pub fn fire_egg<W: CombatBounds>(world: &mut W, words: &[u32]) {
    let owner = words[0];
    let player = PlayerSlot(owner as i32);
    let (egg, strafe) = {
        let memory = queued_memory_mut(
            world,
            player,
            "first_person: egg shot queued past the session",
        );
        (memory.egg, memory.side[2])
    };
    let shot = *tables(world).egg_shot(egg);
    let (origin, mut direction) = aim_ray(world, player);
    vec3::set_length(&mut direction, 90.0);
    let mut target = Vec3::ZERO;
    vec3::add(&mut target, &origin, &direction);
    vec3::set_length(&mut direction, shot.speed);
    let yaw = world.player(player).yaw.get();
    vec3::add_assign_xz_direction(&mut direction, yaw - 90.0, strafe * 0.33);
    world.set_positional(player, 0);
    world.play_reaction(player, i32::from(egg));
    world.set_positional(player, 1);
    world.pulse_egg_cursor(player);
    world.set_alpha_limits(player, 3, 1.0, 1.0, 0.25);
    world.spawn_egg(owner, i32::from(egg), &origin, &target, &direction);
    spend_ammo(world, player, egg);
}

/// The ray of the shot (`func_808035EC`): from the player's previous position, raised by the
/// view model's height, along the line from the camera through the cursor's point.
#[doc(alias = "func_808035EC_bsfirstp")]
fn aim_ray<W: CombatBounds>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) {
    let height = {
        let character = character(world, player);
        f32::from_bits(tables(world).view_data(character).words[0x12])
    };
    let cursor = world.egg_cursor_position(player);
    let scaled = world.scale_to_viewport(player, cursor);
    let mut screen = Vec3::ZERO;
    vec3::set(&mut screen, scaled[0], scaled[1], 100.0);
    let point = world.unproject_from_screen(player, &screen);
    let view = world.view_position(player);
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, &point, &view);
    let mut origin = world.player(player).position.previous();
    direction.y += height * 2.5 / vec3::length(&direction);
    origin.y += height;
    vec3::set_length(&mut direction, 1.0);
    (origin, direction)
}

// ================================================================ the freeze egg and the spheres

/// The freeze egg's hit (`bsfirstp_entrypoint_12`, a deferred hook): the hook's one word is the
/// player's slot. A player in the frozen state gets the freeze's marker, a sound at its
/// position and the timer of five.
///
/// # Panics
///
/// When the frozen player holds no first person memory when the queue runs (a glitch candidate).
#[doc(alias = "bsfirstp_entrypoint_12")]
pub fn freeze_hit<W: CombatBounds>(world: &mut W, words: &[u32]) {
    let slot = words[0];
    let player = PlayerSlot(slot as i32);
    if world.player(player).state.current() != FROZEN_STATE {
        return;
    }
    let marker = world.freeze_player(slot);
    queued_memory_mut(
        world,
        player,
        "first_person: freeze hit queued past the session",
    )
    .freeze_marker = marker;
    let position = world.player(player).position.get();
    let sound = tables(world).combat.freeze_sound.clone();
    world.play_sound_at(7, -1, &position, &sound);
    world.player_mut(player).step_timers.set(FREEZE_TIMER, 5.0);
}

/// The anchor of the first two hit spheres (`bsfirstp_entrypoint_13`): the point of the mode
/// (1 and 2 the table's points, 3 the point between them leaning toward the third), turned by
/// the pitch and the yaw and moved to the player. The mirrored flag swaps modes 1 and 3; a
/// state with the trait 0x20 takes mode 2.
///
/// # Panics
///
/// For a mode other than 1 to 3 (the original leaves the result unwritten).
#[doc(alias = "bsfirstp_entrypoint_13")]
pub fn hit_sphere_anchor<W: CombatBounds>(world: &mut W, player: PlayerSlot, mode: i16) -> Vec3 {
    let mut mode = mode;
    if world.player(player).flags.get(MIRRORED_FLAG) != 0 {
        match mode {
            1 => mode = 3,
            3 => mode = 1,
            _ => {}
        }
    }
    if world.current_state_has(player, SPHERE_TRAIT) {
        mode = 2;
    }
    let points = tables(world).combat.sphere_points;
    let mut local = Vec3::ZERO;
    match mode {
        1 => vec3::copy(&mut local, &points[0]),
        2 => vec3::copy(&mut local, &points[1]),
        3 => {
            let mut midpoint = Vec3::ZERO;
            vec3::add(&mut midpoint, &points[0], &points[1]);
            vec3::scale_assign(&mut midpoint, 0.5);
            let mut offset = Vec3::ZERO;
            vec3::subtract(&mut offset, &points[2], &midpoint);
            vec3::scale_assign(&mut offset, lean(world, player));
            vec3::add(&mut local, &midpoint, &offset);
        }
        _ => panic!("first_person: hit sphere anchor mode {mode} is not 1 to 3"),
    }
    let position = world.player(player).position.get();
    let pitch = world.player(player).pitch.get();
    let yaw = world.player(player).yaw.get();
    let mut result = Vec3::ZERO;
    vec3::rotate_x(&mut result, &local, pitch);
    let tilted = result;
    vec3::rotate_y(&mut result, &tilted, yaw);
    vec3::add_assign(&mut result, &position);
    result
}

/// The flag that mirrors the player (`baflag_isTrue`'s flag 0x3B).
const MIRRORED_FLAG: PlayerFlagId = PlayerFlagId(0x3B);
/// The state row's trait bit of the compact sphere (`func_8009E674`'s mask).
const SPHERE_TRAIT: u32 = 0x20;

/// Gives the three hit spheres their anchors (`func_80803A84`): the first two the hook
/// [`hit_sphere_anchor`], the third none; the lean is 0.
#[doc(alias = "func_80803A84_bsfirstp")]
pub fn install_hit_spheres<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    for sphere in 0..2 {
        world.set_hit_sphere_anchor(player, sphere, Some(hit_sphere_anchor::<W>));
    }
    world.set_hit_sphere_anchor(player, 2, None);
    set_lean(world, player, 0.0);
}

/// Takes the anchors off the three hit spheres (`func_80803B04`).
#[doc(alias = "func_80803B04_bsfirstp")]
pub fn remove_hit_spheres<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    for sphere in 0..3 {
        world.set_hit_sphere_anchor(player, sphere, None);
    }
}

/// Sets the lean of the third sphere (`func_80803B58`).
#[doc(alias = "func_80803B58_bsfirstp")]
pub fn set_lean<W: PlayersState>(world: &mut W, player: PlayerSlot, lean: f32) {
    memory_mut(world, player).lean = lean;
}

/// The lean of the third sphere (`func_80803B68`).
#[doc(alias = "func_80803B68_bsfirstp")]
fn lean<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    memory(world, player).lean
}

/// The player touches the others (`bsfirstp_entrypoint_14`): every other player in use whose
/// second or third hit sphere comes within the radii of this player's first sphere is sent the
/// interrupt 0x6D with this player's slot.
#[doc(alias = "bsfirstp_entrypoint_14")]
pub fn touch_other_players<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    let own_index = player.0;
    let own_position = world.hit_sphere_position(player, 0);
    let own_radius = world.hit_sphere_radius(player, 0);
    let mut other = 0;
    while other < world.player_count() {
        if other != own_index && world.player_in_use(other) {
            let other_slot = PlayerSlot(other);
            let own_radius_squared = own_radius * own_radius;
            let third = world.hit_sphere_position(other_slot, 2);
            let second = world.hit_sphere_position(other_slot, 1);
            let third_radius = world.hit_sphere_radius(other_slot, 2);
            let second_radius = world.hit_sphere_radius(other_slot, 1);
            let second_limit = second_radius * second_radius + own_radius_squared;
            if vec3::distance_squared(&own_position, &third)
                < third_radius * third_radius + own_radius_squared
                || vec3::distance_squared(&own_position, &second) < second_limit
            {
                world.send_interrupt_with_word(other, 0x6D, own_index);
            }
        }
        other += 1;
    }
}

// ================================================================ hits, dying, knockback

/// The state a hit is taken in (`func_8009CA70`'s mask: the states that take no hits).
const HIT_PROOF_TRAIT: u32 = 4;
/// The invulnerable state byte (`func_8009BD44`).
const INVULNERABLE: u8 = 3;

/// The word of the hit's message to the match's actor: the slot above the interrupt's value.
fn hit_message_word(slot: i32, value: i32) -> i32 {
    (slot << 4) | value
}

/// Takes a hit (`func_80803CD4`): the interrupt, its value, the damage and the direction. A
/// state that takes no hits and an invulnerable player ignore it. In a match the match's rules
/// decide the damage and who is told; else the health changes and the player dies at 0. The
/// rumble follows the damage, and the hit is remembered in the memory.
#[doc(alias = "func_80803CD4_bsfirstp")]
pub fn take_hit<W: CombatBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
    value: i32,
    damage: i32,
    direction: &Vec3,
) -> HitOutcome {
    let mut damage = damage;
    let state = world.player(player).state.current();
    if world.state_has(player, state, HIT_PROOF_TRAIT) {
        return HitOutcome::Ignored;
    }
    if world.player(player).invulnerability.state() == INVULNERABLE {
        return HitOutcome::Ignored;
    }
    let (notify, outcome);
    if world.match_mode() == 1 {
        if world.game_kind() == 5 {
            if world.designated_player() == player.0 {
                damage = 0;
                notify = true;
                outcome = HitOutcome::Hurt;
            } else if damage != 0 {
                notify = true;
                outcome = HitOutcome::Killed;
            } else {
                notify = false;
                outcome = HitOutcome::Hurt;
            }
        } else {
            damage = 0;
            notify = true;
            outcome = HitOutcome::Hurt;
        }
    } else {
        world.change_health(player, -damage);
        if world.health(player) != 0 {
            notify = false;
            outcome = HitOutcome::Hurt;
        } else {
            notify = true;
            outcome = HitOutcome::Killed;
        }
    }
    if notify {
        world.send_message_to_actor_id(0x2C4, 0x70, hit_message_word(player.0, value));
    }
    let rumble = remap_clamped(damage as f32, 0.0, 8.0, 0.8, 1.4);
    world.rumble(player, rumble, 0.25);
    let memory = memory_mut(world, player);
    memory.hit_code = code;
    memory.hit_value = value;
    memory.hit_damage = damage;
    memory.hit_direction = *direction;
    outcome
}

/// Starts the dying (`func_80804104`): the view model plays the first animation of the pair
/// when it has one and the arms the second, the death's track starts, the reaction sound
/// plays (or the fallback voice), the player stops, the knockback starts and a single-player
/// death is announced; where the map has no option 8 the player's input is frozen.
#[doc(alias = "func_80804104_bsfirstp")]
pub fn start_dying<W: CombatBounds>(
    world: &mut W,
    player: PlayerSlot,
    first: PairAnimation,
    second: PairAnimation,
) {
    if first.animation != 0 {
        play_view_model_animation(
            world,
            player,
            i32::from(first.animation),
            first.duration,
            None,
            false,
            PlaybackType::Once,
        );
    }
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        i32::from(second.animation),
        second.duration,
    );
    world.start_track(11);
    if !CombatServices::play_reaction(world, player, 11) {
        world.play_fallback_voice(player, 1.0);
    }
    world.clear_alpha_limits(player);
    world.player_mut(player).physics.set_target_speed(0.0);
    world.player_mut(player).scratch.words[0] = 0;
    start_knockback(world, player);
    if !ViewModelServices::multiplayer_game(world) {
        world.announce_death(player);
    }
    if !world.map_has_option(8) {
        world.become_transformation(player.0, 1);
    }
}

/// Starts the knockback (`func_80808F38`): the variant (1 for a deathmatch player that is not the
/// match's designated one; else 2 for the hit 0x45, else 3, 4 or 5 by the damage 1, 2 or 4,
/// 3 for any other), the marker stops colliding, the input freezes, the clockwork input is
/// given back, and the player is thrown away from the hit with the row's speeds.
///
/// # Panics
///
/// For a table without the variant's row.
#[doc(alias = "func_80808F38_bsfirstp")]
pub fn start_knockback<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    let mut variant = 0;
    if ViewModelServices::multiplayer_game(world)
        && world.game_kind() == 5
        && world.designated_player() != player.0
    {
        variant = 1;
    }
    world.disable_marker_collision(player);
    world.set_input_frozen(player.0, 1);
    world.unlock_clockwork_input(player);
    if variant == 0 {
        let memory = memory(world, player);
        variant = if memory.hit_code == InterruptId(0x45) {
            2
        } else {
            match memory.hit_damage {
                2 => 4,
                4 => 5,
                _ => 3,
            }
        };
    }
    let position = world.player(player).position.get();
    let direction = memory(world, player).hit_direction;
    let yaw = yaw_towards_point(&direction, &position).unwrap_or(0.0);
    let row = *tables(world)
        .combat
        .knockback
        .get(variant)
        .unwrap_or_else(|| panic!("first_person: knockback variant {variant} has no row"));
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(row[0]);
    physics.set_target_yaw(yaw);
    physics.set_horizontal_velocity(yaw, row[0]);
    physics.set_vertical_velocity(row[1]);
    physics.set_gravity(row[2]);
    memory_mut(world, player).knockback_time = row[3];
    set_knockback_phase(world, player, 0);
    world.player_mut(player).yaw.apply_ideal();
}

/// Ends the knockback (`func_808090D8`): the cursor's aim mode is applied again, the marker
/// collides and the input is free.
#[doc(alias = "func_808090D8_bsfirstp")]
pub fn end_knockback<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).applied_cursor_aim = -1;
    super::aim::apply_cursor_aim_mode(world, player);
    world.enable_marker_collision(player);
    world.set_input_frozen(player.0, 0);
}

/// Sets the knockback's phase and the player's modes with it (`func_8080911C`): phase 0 flies
/// (modes 1, 1, 2, 3), phase 1 lands (1, 0, 0, 0x10); another phase sets only the memory.
#[doc(alias = "func_8080911C_bsfirstp")]
fn set_knockback_phase<W: CombatBounds>(world: &mut W, player: PlayerSlot, phase: i32) {
    match phase {
        0 => world.set_modes(player, 1, 1, 2, 3),
        1 => world.set_modes(player, 1, 0, 0, 0x10),
        _ => {}
    }
    memory_mut(world, player).knockback_phase = phase;
}

/// The knockback's frame (`func_80809198`): in phase 0 the timer runs down and phase 1 starts;
/// in phase 1 the walk's targets follow the stick by the variant's scale (none in a state with
/// the trait 4).
///
/// # Panics
///
/// For a variant without a row.
#[doc(alias = "func_80809198_bsfirstp")]
pub fn update_knockback<W: CombatBounds>(world: &mut W, player: PlayerSlot) {
    match memory(world, player).knockback_phase {
        0 => {
            let delta = MovementServices::unclamped_delta(world);
            let memory = memory_mut(world, player);
            if countdown_step(&mut memory.knockback_time, delta) {
                set_knockback_phase(world, player, 1);
            }
        }
        1 => {
            let scale = if world.current_state_has(player, 4) {
                0.0
            } else {
                let variant = memory(world, player).knockback_variant;
                usize::try_from(variant)
                    .ok()
                    .and_then(|row| tables(world).combat.knockback.get(row))
                    .map(|row| row[4])
                    .unwrap_or_else(|| {
                        panic!("first_person: knockback variant {variant} has no row")
                    })
            };
            set_walk_targets(world, player, scale);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Probe, SLOT};
    use super::super::{FirstPersonCharacter, FirstPersonTables};
    use super::*;

    fn tables_with_rows() -> FirstPersonTables {
        let mut tables = FirstPersonTables::default();
        tables.combat.egg_shots = vec![
            EggShot {
                kind: 0,
                speed: 1.0,
                refire: 0.5,
                rapid: 0.25,
            },
            EggShot {
                kind: 1,
                speed: 2.0,
                refire: 1.5,
                rapid: 0.75,
            },
        ];
        tables.combat.aim_records[0] = vec![[0x1234, 0x5678, 0x9ABC, 0, 0, 0, 0]];
        tables.combat.aim_records[1] = vec![[0xFEDC, 0, 0, 0, 0, 0, 0]];
        tables.combat.aim_records[2] = vec![[0x000F, 0, 0, 0, 0, 0, 0]];
        let pair = |a: i16| {
            (
                PairAnimation {
                    animation: a,
                    duration: 1.0,
                },
                PairAnimation {
                    animation: a + 1,
                    duration: 2.0,
                },
            )
        };
        for (kind, base) in [(0, 10), (1, 20), (2, 30), (3, 50), (4, 70)] {
            tables.combat.animation_pairs[kind] = (0..5).map(|i| pair(base + 2 * i)).collect();
        }
        tables.combat.fire_animations = (0..5i16)
            .map(|i| PairAnimation {
                animation: 90 + i,
                duration: 0.5 + f32::from(i),
            })
            .collect();
        tables
    }

    #[test]
    fn the_shot_row_of_an_egg_is_read_from_one() {
        let tables = tables_with_rows();
        assert_eq!(tables.egg_shot(1).speed, 1.0);
        assert_eq!(tables.egg_shot(2).kind, 1);
    }

    #[test]
    #[should_panic(expected = "egg 0 is outside the shot table")]
    fn egg_zero_has_no_shot_row() {
        let _ = tables_with_rows().egg_shot(0);
    }

    #[test]
    #[should_panic(expected = "egg 3 is outside the shot table")]
    fn an_egg_beyond_the_table_has_no_shot_row() {
        let _ = tables_with_rows().egg_shot(3);
    }

    #[test]
    fn aim_record_nibbles_count_from_the_top() {
        let tables = tables_with_rows();
        let nibbles: Vec<u32> = (0..4)
            .map(|f| tables.aim_record_field(0x166, 1, f))
            .collect();
        assert_eq!(nibbles, [1, 2, 3, 4]);
        assert_eq!(tables.aim_record_field(0x166, 1, 4), 5);
        assert_eq!(tables.aim_record_field(0x166, 1, 11), 0xC);
        assert_eq!(tables.aim_record_field(0x165, 1, 0), 0xF);
        assert_eq!(tables.aim_record_field(0x165, 1, 3), 0xC);
        assert_eq!(tables.aim_record_field(0x164, 1, 3), 0xF);
    }

    #[test]
    fn aim_record_zero_is_none_for_any_state() {
        assert_eq!(tables_with_rows().aim_record_field(0x42, 0, 99), 0);
    }

    #[test]
    #[should_panic(expected = "aim record of an unknown state")]
    fn an_unknown_state_has_no_aim_record() {
        let _ = tables_with_rows().aim_record_field(0x42, 1, 0);
    }

    #[test]
    #[should_panic(expected = "aim record 2 is outside the table")]
    fn an_aim_record_beyond_the_table_panics() {
        let _ = tables_with_rows().aim_record_field(0x166, 2, 0);
    }

    #[test]
    #[should_panic(expected = "aim record -1 is outside the table")]
    fn a_negative_aim_record_panics() {
        let _ = tables_with_rows().aim_record_field(0x166, -1, 0);
    }

    #[test]
    #[should_panic(expected = "aim record field 28 is outside the record")]
    fn an_aim_record_field_beyond_the_record_panics() {
        let _ = tables_with_rows().aim_record_field(0x166, 1, 28);
    }

    #[test]
    fn each_pair_kind_reads_its_own_table() {
        let tables = tables_with_rows();
        let (first, second) =
            tables.animation_pair(AnimationPairKind::Hurt, FirstPersonCharacter(1));
        assert_eq!((first.animation, second.animation), (10, 11));
        let (first, _) =
            tables.animation_pair(AnimationPairKind::FirstDeath, FirstPersonCharacter(3));
        assert_eq!(first.animation, 24);
        let (_, second) =
            tables.animation_pair(AnimationPairKind::SecondDeath, FirstPersonCharacter(5));
        assert_eq!(second.animation, 39);
    }

    #[test]
    fn the_dash_and_the_heavy_fire_have_pair_tables_of_their_own() {
        let tables = tables_with_rows();
        let (first, second) =
            tables.animation_pair(AnimationPairKind::Dash, FirstPersonCharacter(2));
        assert_eq!((first.animation, second.animation), (52, 53));
        let (first, second) =
            tables.animation_pair(AnimationPairKind::HeavyFire, FirstPersonCharacter(5));
        assert_eq!((first.animation, second.animation), (78, 79));
    }

    #[test]
    fn the_fire_animation_is_the_characters_row_from_one() {
        let tables = tables_with_rows();
        let first = tables.fire_animation(FirstPersonCharacter(1));
        assert_eq!((first.animation, first.duration), (90, 0.5));
        let last = tables.fire_animation(FirstPersonCharacter(5));
        assert_eq!((last.animation, last.duration), (94, 4.5));
    }

    #[test]
    #[should_panic(expected = "character 0 is outside the fire animation table")]
    fn character_zero_has_no_fire_animation() {
        let _ = tables_with_rows().fire_animation(FirstPersonCharacter(0));
    }

    #[test]
    #[should_panic(expected = "character 6 is outside the fire animation table")]
    fn character_six_has_no_fire_animation() {
        let _ = tables_with_rows().fire_animation(FirstPersonCharacter(6));
    }

    #[test]
    #[should_panic(expected = "character 0 is outside the animation pair table")]
    fn character_zero_has_no_pair() {
        let _ = tables_with_rows().animation_pair(AnimationPairKind::Hurt, FirstPersonCharacter(0));
    }

    #[test]
    #[should_panic(expected = "character 6 is outside the animation pair table")]
    fn character_six_has_no_pair() {
        let _ = tables_with_rows().animation_pair(AnimationPairKind::Hurt, FirstPersonCharacter(6));
    }

    #[test]
    fn beginning_a_shot_takes_the_rows_cooldowns_and_remembers_the_request() {
        let mut memory = super::super::FirstPersonMemory {
            shot_request: 2,
            empty_clicked: 1,
            fire_state: 3,
            ..Default::default()
        };
        let shot = EggShot {
            kind: 1,
            speed: 3.0,
            refire: 0.5,
            rapid: 0.25,
        };
        assert_eq!(memory.begin_shot(&shot), 1);
        assert_eq!(memory.fire_state, 2);
        assert_eq!(memory.shot_request, 0);
        assert_eq!(memory.empty_clicked, 0);
        assert_eq!(memory.previous_request, 2);
        assert_eq!((memory.refire_time, memory.rapid_time), (0.5, 0.25));
    }

    #[test]
    fn clearing_the_fire_state_makes_it_ready() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).fire_state = 3;
        clear_fire_state(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fire_state, 0);
    }

    #[test]
    fn resetting_the_fire_ends_at_ready() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).fire_state = 4;
        reset_fire(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fire_state, 0);
    }

    #[test]
    fn the_hit_message_carries_the_slot_above_the_value() {
        assert_eq!(hit_message_word(0, 5), 5);
        assert_eq!(hit_message_word(3, 5), 0x35);
    }

    #[test]
    fn the_hit_outcomes_keep_the_originals_numbers() {
        assert_eq!(HitOutcome::Ignored as i32, 0);
        assert_eq!(HitOutcome::Hurt as i32, 1);
        assert_eq!(HitOutcome::Killed as i32, 2);
    }
}
