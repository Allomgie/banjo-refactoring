//! The conditions that read the input (`PlayerInputWorld` queries; `core2/1E66990.c`).
//!
//! About half of the player's predicates say whether a move may start: an ability learned, and
//! for most of the moves the pair together. This step (4c K0-a) ports [`learned_and_together`]
//! (`func_8008D0A0`, `func_8008D14C`, `func_8008D370` and `func_8008D8E4`, `func_8008D964`),
//! each original with its own ability. Step K1a adds the checks of the moves that ask the
//! progress world, the party or the player's flags ([`can_use_eggs`], [`can_air_flap`],
//! [`can_pack_whack`], [`can_rat_a_tat_rap`], [`can_talon_torpedo`]) and the `Player` predicates
//! on the blocks (`func_8008D630`, `func_8008DDEC`, `func_8008DE74`, `func_8008DEA4`,
//! `player_isStable`, `func_8008E124`, `func_8008E148`, `player_inWater`, `func_8008E39C`). Step
//! K1b adds the checks that read the floor, the water, the camera or the state table
//! ([`can_dive`], [`can_enter_first_person`], `Player::{is_falling_far, in_first_person_class,
//! ignores_hits, about_to_land, on_hazard_floor}`). Wave 4c's rest of `g2/conditions` ports the
//! other 34 originals: the ability checks that stand alone ([`can_beak_bomb`], [`can_take_off`],
//! [`learned`], [`ask_ability_unused`], and the five more moves that join
//! [`learned_and_together`]), the pair's checks ([`can_rejoin`], [`duo_meeting_and_together`],
//! [`ready_for_duo`], [`pair_apart`], [`apart_and_backpack_free`]), the aim and facing checks
//! ([`faces_away_from`], [`aims_at`], [`Player::turning_round`]), the situation checks ([`can_grip_grab`],
//! [`will_take_fall_damage`], [`may_move`], [`on_surface_kind`], [`on_material_e00`],
//! [`shoes_mode_is`] and the rest) and the move dispatch [`move_ready`].
//!
//! Equivalence decisions:
//!
//! * The plan merges `func_8008D370` into `learned`, the ability alone. The decompilation asks
//!   whether the pair is together there too (`func_800C6E38(8) && func_800A3304(..)`; found by
//!   the oracle): it is one of the moves of [`learned_and_together`].
//! * The original takes the player and passes it through; neither the ability test nor the
//!   party's mode reads it, so the port takes the world only.
//! * The ability is a parameter of the item: each original passes its own literal.
//! * The plan's row C2 says `func_8008D1B0`, `func_8008D6D4` ask the ability alone; the
//!   decompilation asks the pair too (as it does for `func_8008D370`), so they join
//!   [`learned_and_together`] with `func_8008D694`, `func_8008D750` and `func_8008D924`. Only
//!   `func_8008D544` is the ability alone ([`learned`]).
//! * No unit test: a world for it implements `ProgressWorld` and `PartyWorld`, about eighty
//!   methods whose stub macros are private to `actors::framework`; the oracle covers it.

use crate::actors::framework::world::ScreenEffectWorld;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::api::main_player::{main_player_rotation, main_player_yaw};
use crate::actors::player::api::queries::has_transformation_in;
use crate::actors::player::collision::PlayerCollisionWorld;
use crate::actors::player::input::MoveCheck;
use crate::actors::player::lifecycle::common::pair_together;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::party::duo::duo_partner;
use crate::actors::player::state_machine::form_data::FormData;
use crate::actors::player::state_machine::state_has;
use crate::actors::player::{
    AbilityId, PartyMode, Player, PlayerFlagId, PlayerSlot, PlayerStateId, PlayerStateTimerId,
    PlayersState, ShoesMode, StateClass, StateRow, StateTraits, TransformationId,
    TransformationMask,
};
use crate::subsystems::camera::{CameraWorld, FirstPersonState};
use crate::subsystems::cutscene::in_cutscene as cutscene_flag_set;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{ManagerWorld, MapId};
use bt_core::math::angle::{
    is_angle_within, pitch_and_yaw_between_points, signed_angle_difference, yaw_towards_point,
};
use bt_core::math::float::truncate_to_u32;
use bt_core::math::geometry::is_point_in_circle_xz;
use bt_core::math::vec3::Vec3;
use bt_core::math::vec3::distance_squared;
use bt_render::animation::AnimationEvaluator;

/// Whether the move of `ability` may start: the ability is learned and the pair is together. The
/// pair is asked only if the ability is learned.
#[doc(alias = "func_8008D0A0")]
#[doc(alias = "func_8008D14C")]
#[doc(alias = "func_8008D1B0")]
#[doc(alias = "func_8008D370")]
#[doc(alias = "func_8008D694")]
#[doc(alias = "func_8008D6D4")]
#[doc(alias = "func_8008D750")]
#[doc(alias = "func_8008D8E4")]
#[doc(alias = "func_8008D924")]
#[doc(alias = "func_8008D964")]
pub fn learned_and_together<W: ProgressWorld + PartyWorld>(
    world: &mut W,
    ability: AbilityId,
) -> bool {
    world.ability_learned(ability) && pair_together(world)
}

/// Whether the eggs may be used (`func_8008D280`): the ability is learned, the game flag 0x6B6 is
/// clear, and Banjo alone or the pair (transformation 1 or 0xA) is together.
#[doc(alias = "func_8008D280")]
pub fn can_use_eggs<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if !world.ability_learned(AbilityId::USE_EGGS) {
        return false;
    }
    if world.progress_flag(GameFlag::HEALTH_DISPLAY_SUPPRESSED) {
        return false;
    }
    let transformation = world.player(player).common.transformation();
    if (transformation == TransformationId::BANJO_KAZOOIE
        || transformation == TransformationId::BANJO)
        && !pair_together(world)
    {
        return false;
    }
    true
}

/// Whether the feathery flap is available (`func_8008D304`): not flapped or pecked yet, the
/// ability learned and the pair together.
#[doc(alias = "func_8008D304")]
pub fn can_air_flap<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let flags = &world.player(player).flags;
    flags.is_clear(PlayerFlagId::HAS_FLAPPED)
        && flags.is_clear(PlayerFlagId::HAS_PECKED)
        && world.ability_learned(AbilityId::FEATHERY_FLAP)
        && pair_together(world)
}

/// Whether the pack whack is available (`func_8008D568`): the ability is learned and the player
/// has not flapped or pecked.
#[doc(alias = "func_8008D568")]
pub fn can_pack_whack<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    if !world.ability_learned(AbilityId::PACK_WHACK) {
        return false;
    }
    let flags = &world.player(player).flags;
    flags.is_clear(PlayerFlagId::HAS_PECKED) && flags.is_clear(PlayerFlagId::HAS_FLAPPED)
}

/// Whether the rat-a-tat rap is available (`func_8008D5C4`): not pecked or flapped, the ability
/// learned and the pair together.
#[doc(alias = "func_8008D5C4")]
pub fn can_rat_a_tat_rap<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let flags = &world.player(player).flags;
    flags.is_clear(PlayerFlagId::HAS_PECKED)
        && flags.is_clear(PlayerFlagId::HAS_FLAPPED)
        && world.ability_learned(AbilityId::RAT_A_TAT_RAP)
        && pair_together(world)
}

/// The map where the talon torpedo is refused beyond a line.
const TORPEDO_REFUSED_MAP: MapId = MapId(0x117);
/// The z below which the talon torpedo is refused on [`TORPEDO_REFUSED_MAP`].
const TORPEDO_REFUSED_BELOW_Z: f32 = -6130.0;

/// Whether the talon torpedo is available (`func_8008D850`): the ability is learned, the pair
/// together and the first person not aiming eggs; on map 0x117 not beyond z -6130.
#[doc(alias = "func_8008D850")]
pub fn can_talon_torpedo<W: PlayersState + ProgressWorld + PartyWorld + ManagerWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if !world.ability_learned(AbilityId::TALON_TORPEDO) || !pair_together(world) {
        return false;
    }
    let player = world.player(player);
    if player.first_person.is_aiming_eggs() {
        return false;
    }
    let z = player.position.get().z;
    !(world.current_map() == TORPEDO_REFUSED_MAP && z < TORPEDO_REFUSED_BELOW_Z)
}

/// The camera's answer the first-person entry asks beside [`CameraWorld`]: declared by step K1b
/// (narrow; the owner is `subsystems::camera::player_control`, whose free function reads the
/// camera state the world holds).
pub trait FirstPersonEntryWorld {
    /// Whether the player's camera is in the dynamic mode (`func_800A4D40`,
    /// `subsystems::camera::player_control::camera_is_dynamic`; it panics for a player without a
    /// camera).
    fn camera_is_dynamic(&mut self, player: PlayerSlot) -> bool;
}

/// Whether the player may dive (`func_8008D214`): the ability 0xF is learned and the water's
/// surface is more than 100 above the floor. The ability is asked first; the heights only then.
#[doc(alias = "func_8008D214")]
pub fn can_dive<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    if !world.ability_learned(AbilityId(0xF)) {
        return false;
    }
    let player = world.player(player);
    100.0 < player.collision.water_height() - player.collision.floor_height()
}

/// Whether the player may enter the first-person view (`func_8008D9A4`): the first-person state
/// of the player's dynamic camera is not 3, the camera is dynamic, and the player is stable or in
/// the water.
///
/// # Panics
///
/// "can_enter_first_person: the player has no dynamic camera" for a player without one (the
/// original hands the null camera on; glitch candidate), and as `camera_is_dynamic`.
#[doc(alias = "func_8008D9A4")]
pub fn can_enter_first_person<W: PlayersState + CameraWorld + FirstPersonEntryWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let camera = world
        .dynamic_camera_of(player)
        .expect("can_enter_first_person: the player has no dynamic camera");
    if world.first_person_state(camera) == FirstPersonState(3) {
        return false;
    }
    if !world.camera_is_dynamic(player) {
        return false;
    }
    let player = world.player(player);
    player.is_stable() || player.in_water() != 0
}

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the player may be squashed (`func_8008D630`): the flags 0x14 and 0x19 are clear
    /// and the state is not the rebound.
    #[doc(alias = "func_8008D630")]
    pub fn may_be_squashed(&self) -> bool {
        self.flags.is_clear(PlayerFlagId::LOSE_BOGGY_RACE)
            && self.flags.is_clear(PlayerFlagId::SQUASH_IMMUNE)
            && self.state.current() != PlayerStateId::REBOUND
    }

    /// Whether the player is within `radius` of `point` in the ground plane (`func_8008DDEC`; the
    /// original hands the callee's answer through).
    #[doc(alias = "func_8008DDEC")]
    pub fn within(&self, point: &Vec3, radius: f32) -> bool {
        is_point_in_circle_xz(point, radius, &self.position.get())
    }

    /// Whether the state has the trait 0x4000 (`func_8008DE74`).
    #[doc(alias = "func_8008DE74")]
    pub fn in_trait_4000_state(&self, table: &[StateRow]) -> bool {
        state_has(table, self.state.current(), StateTraits::BEE_FLYING)
    }

    /// Whether the player's height is within `tolerance` of the point's (`func_8008DEA4`).
    #[doc(alias = "func_8008DEA4")]
    pub fn at_height_of(&self, point: &Vec3, tolerance: f32) -> bool {
        let y = self.position.get().y;
        point.y - tolerance <= y && y <= point.y + tolerance
    }

    /// Whether the player stands firm and does not move up (`player_isStable`): the contact byte
    /// is set and the vertical velocity is negative.
    #[doc(alias = "player_isStable")]
    #[doc(alias = "func_800F6C5C")]
    pub fn is_stable(&self) -> bool {
        self.water.contact() != 0 && self.physics.vertical_velocity() < 0.0
    }

    /// Whether the player is high above a floor it does not stand on (`func_8008DD04`): more than
    /// 60 above the floor and not stable. The original is declared `void` without a `return` on
    /// the other path and hands out the register as it is, 0.
    #[doc(alias = "func_8008DD04")]
    pub fn is_falling_far(&self) -> bool {
        self.position.get().y - self.collision.floor_height() > 60.0 && !self.is_stable()
    }

    /// Whether the state is of the first-person class (`func_8008DD70`; the original is declared
    /// `void` and hands the callee's answer through).
    #[doc(alias = "func_8008DD70")]
    #[doc(alias = "func_800F693C")]
    pub fn in_first_person_class(&self, table: &[StateRow]) -> bool {
        self.state.current_is(table, StateClass::FIRST_PERSON)
    }

    /// Whether hits pass the player by (`func_8008DD90`): the state has the trait 0x10, or the
    /// trait 8 (the drone) and the drone's mode takes no hits.
    #[doc(alias = "func_8008DD90")]
    pub fn ignores_hits(&self, table: &[StateRow], data: &FormData) -> bool {
        if self.state.current_has(table, StateTraits::NO_MELT) {
            return true;
        }
        self.state.current_has(table, StateTraits::DRONE) && self.drone.mode_property(data) == 0
    }

    /// Whether the player is about to land (`func_8008DF8C`): stable, or (unless the floor's normal
    /// leans steeply, y in [0, 0.35)) falling and less than `max_height` above the floor.
    #[doc(alias = "func_8008DF8C")]
    pub fn about_to_land(&self, max_height: i32) -> bool {
        if self.is_stable() {
            return true;
        }
        let normal_y = self.collision.floor_normal().y;
        if (0.0..0.35).contains(&normal_y) {
            return false;
        }
        self.physics.vertical_velocity() < 0.0
            && self.position.get().y - self.collision.floor_height() < max_height as f32
    }

    /// Whether the player stands on a floor that hurts it (`func_8008E1C4`): the floor has the bit
    /// 0x10 and the flag 3 is clear, or the bit 0x40 and the flag 4 is clear (both are computed).
    #[doc(alias = "func_8008E1C4")]
    pub fn on_hazard_floor(&self) -> bool {
        let first = self.collision.floor_has(0x10) != 0 && self.flags.is_clear(PlayerFlagId(3));
        let second = self.collision.floor_has(0x40) != 0 && self.flags.is_clear(PlayerFlagId(4));
        first || second
    }

    /// Whether a control lock is on the stack (`func_8008E124`).
    #[doc(alias = "func_8008E124")]
    #[doc(alias = "func_800F6D24")]
    pub fn is_locked(&self) -> bool {
        self.control_locks.top() != crate::actors::player::ControlLock::NONE
    }

    /// Whether a slide is requested (`func_8008E148`): state timer 5 runs, or the slip is 1.
    #[doc(alias = "func_8008E148")]
    pub fn slip_requested(&self) -> bool {
        self.state_timers.is_active(SLIP_TIMER) || self.common.slip() == 1.0
    }

    /// Whether the player is below the surface (`player_inWater`): the water state's first byte as
    /// it is.
    #[doc(alias = "player_inWater")]
    pub fn in_water(&self) -> u8 {
        self.water.below()
    }

    /// Whether shoes are worn (`func_8008E39C`): the mode is none of 0, 1, 2.
    #[doc(alias = "func_8008E39C")]
    pub fn wears_shoes(&self) -> bool {
        !matches!(
            self.shoes.mode(),
            ShoesMode::UNSET | ShoesMode::NONE | ShoesMode::AVAILABLE
        )
    }
}

/// The state timer whose running means a slide is requested.
const SLIP_TIMER: PlayerStateTimerId = PlayerStateTimerId(5);

/// The party's mode while Banjo and Kazooie are split up.
const PARTY_SPLIT_UP: PartyMode = PartyMode(2);

/// The state whose running refuses the rejoin (`func_8008D40C`; the state table has no name for it).
const STATE_REFUSING_REJOIN_B9: PlayerStateId = PlayerStateId(0xB9);
/// The second state whose running refuses the rejoin (`func_8008D40C`).
const STATE_REFUSING_REJOIN_BA: PlayerStateId = PlayerStateId(0xBA);

/// The states `func_8008E2AC` counts as holding something (the table has no name for the group).
const HOLD_STATES: [PlayerStateId; 7] = [
    PlayerStateId(0x2B),
    PlayerStateId(0x2C),
    PlayerStateId(0x2D),
    PlayerStateId(0x2E),
    PlayerStateId(0x30),
    PlayerStateId(0x39),
    PlayerStateId(0x4C),
];

/// 65536 / 360, the factor that turns degrees into the 16-bit angle (the original's `f32` literal).
const DEGREES_TO_ANGLE: f32 = 182.044_45;
/// The squared distance under which Banjo and Kazooie are close enough to rejoin (90 squared).
const REJOIN_DISTANCE_SQUARED: f32 = 8100.0;
/// The angle between the ideal and the current yaw over which the player turns round.
const TURNING_ROUND_ANGLE: f32 = 135.0;
/// The floor material the player checks for in `func_8008DE24` (the material bits 0xE00).
const FLOOR_MATERIAL_E00: u32 = 0xE00;
/// The vertical velocity under which the grip grab may start (100).
const GRIP_GRAB_BELOW_VELOCITY: f32 = 100.0;

/// The map-section queries `func_8008E454` asks of the scene (two narrow methods, as the owners'
/// traits are wide; the oracle stubs each).
pub trait MapSectionWorld {
    /// `func_800BFAA4`. Whether the map has sections enabled (the count, as the word).
    fn map_sections_enabled(&mut self) -> bool;
    /// `_gcmapsects_entrypoint_4`. The map section whose box holds the point, -1 for none.
    fn section_at(&mut self, position: &Vec3) -> i32;
}

/// The fall damage the vitals' owner computes (`func_800954E8`, of `g2/vitals`, not on main yet):
/// a narrow trait, one method, which a test world answers with the original's body.
pub trait FallDamageWorld {
    /// `func_800954E8`. The damage of the fall so far (its kind output is overwritten by the
    /// damage in the original's caller and not used).
    fn fall_damage(&mut self, player: PlayerSlot) -> i32;
}

/// Whether the beak bomb may start (`func_8008D0E0`): the ability is learned, the flag 0x39 is
/// clear, and the pair is together or the player is Kazooie.
#[doc(alias = "func_8008D0E0")]
pub fn can_beak_bomb<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    world.ability_learned(AbilityId::BEAK_BOMB)
        && world
            .player(player)
            .flags
            .is_clear(PlayerFlagId::BEAK_BOMB_BLOCKED)
        && (pair_together(world)
            || world.player(player).common.transformation() == TransformationId::KAZOOIE)
}

/// Asks whether the ability is learned and drops the answer (`func_8008D18C`, `func_8008D1F0`;
/// the originals are declared `void`, nothing reads the answer).
#[doc(alias = "func_8008D18C")]
#[doc(alias = "func_8008D1F0")]
pub fn ask_ability_unused<W: ProgressWorld>(world: &mut W, ability: AbilityId) {
    let _ = world.ability_learned(ability);
}

/// Whether the ability is learned (`func_8008D544`: the original hands the progress word's answer
/// through).
#[doc(alias = "func_8008D544")]
pub fn learned<W: ProgressWorld>(world: &mut W, ability: AbilityId) -> bool {
    world.ability_learned(ability)
}

/// Whether the player may take off (`func_8008D3B0`): the flag 1 is set, the ability to fly is
/// learned and the player is Banjo-Kazooie or Kazooie.
#[doc(alias = "func_8008D3B0")]
pub fn can_take_off<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    world.player(player).flags.get(PlayerFlagId::ON_FLIGHT_PAD) != 0
        && world.ability_learned(AbilityId::FLYING)
        && has_transformation_in(world, player, TransformationMask::PAIR_OR_KAZOOIE)
}

/// What rides in the backpack (`func_8008E0C8`, K&R: the player passes through unused; the
/// original is declared `void` and hands the callee's answer through).
#[doc(alias = "func_8008E0C8")]
pub fn backpack_busy<W: PlayersState>(world: &W, _player: PlayerSlot) -> i32 {
    world.players().pack_passenger()
}

/// Whether Banjo and Kazooie are split up (`func_8008E23C`; the original takes the player and
/// does not use it).
#[doc(alias = "func_8008E23C")]
pub fn pair_apart<W: PartyWorld>(world: &mut W) -> bool {
    world.party_mode() == PARTY_SPLIT_UP
}

/// Whether the pair is split and nothing rides in the backpack (`func_8008E0E8`).
#[doc(alias = "func_8008E0E8")]
pub fn apart_and_backpack_free<W: PlayersState + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    pair_apart(world) && backpack_busy(world, player) == 0
}

/// Whether Banjo and Kazooie can rejoin (`func_8008D40C`): the party is split up and the roster
/// holds both, nothing rides in the backpack, no swap runs, the state is not 0xB9 or 0xBA, the
/// player and its partner are stable, the main player may interact, and the two are closer than
/// 90 (the squared distance under 8100). The partner is asked twice, as the original does.
#[doc(alias = "func_8008D40C")]
pub fn can_rejoin<W: PlayersState + PlayerWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if world.party_mode() != PARTY_SPLIT_UP || !world.players().both_apart() {
        return false;
    }
    if backpack_busy(world, player) != 0 {
        return false;
    }
    if world.swap_running() {
        return false;
    }
    let state = world.player(player).state.current();
    if state == STATE_REFUSING_REJOIN_B9 || state == STATE_REFUSING_REJOIN_BA {
        return false;
    }
    let partner = duo_partner(world, player);
    if !world.player(player).is_stable() || !world.is_stable(partner) {
        return false;
    }
    let main = world.players().main();
    if !world.can_interact(main) {
        return false;
    }
    let position = world.player(player).position.get();
    let partner = duo_partner(world, player);
    let partner_position = world.player_position_of(partner);
    distance_squared(&position, &partner_position) < REJOIN_DISTANCE_SQUARED
}

/// Whether the player's duo block has a meeting point and the pair is together (`func_8008D714`).
#[doc(alias = "func_8008D714")]
pub fn duo_meeting_and_together<W: PlayersState + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    world.player(player).duo.meeting_requested() != 0 && pair_together(world)
}

/// Whether the player is ready for the pair's move (`func_8008D790`): the pair is split in the duo
/// block, no shoes are worn, the player is stable, no screen transition runs, no cutscene runs, the
/// input is not frozen, no control lock is on, and the flag 0x34 is clear.
#[doc(alias = "func_8008D790")]
pub fn ready_for_duo<W: PlayersState + PlayerWorld + ProgressWorld + ScreenEffectWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let state = world.player(player);
    if state.duo.apart() == 0 || state.wears_shoes() || !state.is_stable() {
        return false;
    }
    if world.main_transition_active() || cutscene_flag_set(world) {
        return false;
    }
    if world.input_frozen(player) || world.is_locked(player) {
        return false;
    }
    world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::CLOCKWORK_LAUNCH)
}

/// Whether the player may grip a ledge (`func_8008DA24`): the ability is learned, the player does
/// not rise faster than 100, the collision has no contact, and a ledge can be grabbed.
#[doc(alias = "func_8008DA24")]
pub fn can_grip_grab<W: PlayersState + ProgressWorld + PlayerCollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    world.ability_learned(AbilityId::GRIP_GRAB)
        && world.player(player).physics.vertical_velocity() < GRIP_GRAB_BELOW_VELOCITY
        && world.player(player).water.contact() == 0
        && world.can_grab_ledge(player)
}

/// Whether the player is controlled (`func_8008DAA8`: the original is declared `void` and hands
/// the callee's answer through).
#[doc(alias = "func_8008DAA8")]
pub fn is_controlled<W: PlayersState + ManagerWorld>(world: &W, player: PlayerSlot) -> bool {
    world
        .players()
        .is_controlled_in(player, world.current_level())
}

/// Whether a cutscene runs (`func_8008DAC8`; the original is declared `int` without a `return`
/// and hands the progress flag's answer through).
#[doc(alias = "func_8008DAC8")]
pub fn in_cutscene<W: ProgressWorld>(world: &mut W) -> bool {
    cutscene_flag_set(world)
}

/// Whether the player faces away from the target within `tolerance` degrees (`func_8008DAE8`):
/// the yaw to the target and the main player's yaw are turned to 16-bit angles (an unsigned cast:
/// a negative angle gives the all-ones word, so the low 16 bits are 0xFFFF), and the distance of
/// their difference from half a turn is compared as a float with the tolerance in the same angle.
///
/// # Panics
///
/// If a yaw's angle does not fit an `i32` (the console stops at the conversion).
#[doc(alias = "func_8008DAE8")]
#[doc(alias = "func_800F66BC")]
pub fn faces_away_from<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    target: &Vec3,
    tolerance: f32,
) -> bool {
    let position = world.player(player).position.get();
    let target_yaw = yaw_towards_point(target, &position).unwrap_or(0.0);
    let mut relative = truncate_to_u32(target_yaw * DEGREES_TO_ANGLE) as u16;
    let yaw = main_player_yaw(world);
    relative = relative.wrapping_sub(truncate_to_u32(yaw * DEGREES_TO_ANGLE) as u16);
    ((0x8000 - i32::from(relative)) as f32).abs() < tolerance * DEGREES_TO_ANGLE
}

/// Whether the main player's pitch and yaw point at the target within `tolerance` (`func_8008DC90`;
/// the tolerance travels as the bits of a float, Q-4c2-3).
#[doc(alias = "func_8008DC90")]
pub fn aims_at<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    target: &Vec3,
    tolerance: f32,
) -> bool {
    let position = world.player(player).position.get();
    let aim = main_player_rotation(world);
    let mut wanted = Vec3::ZERO;
    pitch_and_yaw_between_points(&position, target, &mut wanted);
    is_angle_within(aim.x, wanted.x, tolerance) && is_angle_within(aim.y, wanted.y, tolerance)
}

/// Whether the floor's material bits are 0xE00 (`func_8008DE24`; the original is declared `void`
/// and hands the callee's answer through).
#[doc(alias = "func_8008DE24")]
pub fn on_material_e00<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world
        .player(player)
        .collision
        .floor_material_is(FLOOR_MATERIAL_E00)
}

/// Never (`func_8008DE44` returns 0).
#[doc(alias = "func_8008DE44")]
pub fn never(_player: PlayerSlot) -> bool {
    false
}

/// Whether the surface under the player is of the kind (`func_8008DE50`: 3, `func_8008E1A0`: 0x18;
/// both K&R, the player passes through to the collision's query).
#[doc(alias = "func_8008DE50")]
#[doc(alias = "func_8008E1A0")]
pub fn on_surface_kind<W: PlayerCollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
    kind: i32,
) -> bool {
    world.surface_kind(player) == kind
}

/// Whether the player will take damage from the fall (`func_8008E260`): not stable, and the fall
/// damage is not 0 (the original passes the address of its result as the damage's kind output
/// and overwrites it with the damage).
#[doc(alias = "func_8008E260")]
pub fn will_take_fall_damage<W: PlayersState + FallDamageWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if world.player(player).is_stable() {
        return false;
    }
    world.fall_damage(player) != 0
}

/// Whether the shoes' mode is `mode` (`func_8008E3E8`: 3, `func_8008E40C`: 4, `func_8008E430`:
/// 5; the last two are K&R and pass the player through).
#[doc(alias = "func_8008E3E8")]
#[doc(alias = "func_8008E40C")]
#[doc(alias = "func_8008E430")]
pub fn shoes_mode_is<W: PlayersState>(world: &W, player: PlayerSlot, mode: ShoesMode) -> bool {
    world.player(player).shoes.mode() == mode
}

/// Whether the player may move (`func_8008E454`): outside a cutscene or without map sections it
/// always may; otherwise the map has a section at the player's position (the section number plus
/// one is not 0).
#[doc(alias = "func_8008E454")]
pub fn may_move<W: PlayersState + ProgressWorld + MapSectionWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if cutscene_flag_set(world) && world.map_sections_enabled() {
        let position = world.player(player).position.get();
        return world.section_at(&position).wrapping_add(1) != 0;
    }
    true
}

/// Whether the move of `which` may start (the dispatch of the interface's `move_ready`): the ability
/// and the pair for the standing peck, the flap flip and the roll, and the checks of the take-off
/// and the pack whack.
pub fn move_ready<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
    which: MoveCheck,
) -> bool {
    match which {
        MoveCheck::StandingPeck => learned_and_together(world, AbilityId::STANDING_PECK),
        MoveCheck::FlapFlip => learned_and_together(world, AbilityId::FLAP_FLIP),
        MoveCheck::TakeOff => can_take_off(world, player),
        MoveCheck::PackWhack => can_pack_whack(world, player),
        MoveCheck::Roll => learned_and_together(world, AbilityId::ROLL),
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the player slides on a steep floor (`func_8008DF18`): state timer 6 runs, or the
    /// slip is 1 and the floor has the bit 0x40.
    #[doc(alias = "func_8008DF18")]
    pub fn sliding_on_steep(&self) -> bool {
        self.state_timers.is_active(STEEP_SLIDE_TIMER)
            || (self.common.slip() == 1.0 && self.collision.floor_has(0x40) != 0)
    }

    /// Whether the state is one the player holds something in (`func_8008E2AC`, K&R: the state is
    /// the current one).
    #[doc(alias = "func_8008E2AC")]
    pub fn in_hold_state(&self) -> bool {
        HOLD_STATES.contains(&self.state.current())
    }

    /// Whether the player turns round (`func_8008E300`): the ideal yaw is more than 135 degrees
    /// from the yaw.
    #[doc(alias = "func_8008E300")]
    pub fn turning_round(&self) -> bool {
        signed_angle_difference(self.yaw.ideal(), self.yaw.get()).abs() > TURNING_ROUND_ANGLE
    }

    /// The water state's second byte as it is (`func_8008E37C`; the original is declared `void`
    /// and hands the byte through).
    #[doc(alias = "func_8008E37C")]
    #[doc(alias = "func_800F71D4")]
    pub fn water_byte_1(&self) -> u8 {
        self.water.dived()
    }
}

/// The state timer whose running means the player slides on a steep floor.
const STEEP_SLIDE_TIMER: PlayerStateTimerId = PlayerStateTimerId(6);
