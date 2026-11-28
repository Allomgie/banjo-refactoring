//! The conditions that read the input (`PlayerInputWorld` queries; `core2/1E66990.c`).
//!
//! About half of the player's predicates say whether a move may start: an ability learned, and
//! for most of the moves the pair together. This step (4c K0-a) ports [`learned_and_together`]
//! (`func_8008D0A0`, `func_8008D14C`, `func_8008D370` and `func_8008D8E4`, `func_8008D964`),
//! each original with its own ability. Step K1a adds the checks of the moves that ask the
//! progress world, the party or the player's flags ([`can_use_eggs`], [`can_air_flap`],
//! [`can_pack_whack`], [`can_rat_a_tat_rap`], [`can_talon_torpedo`]) and the `Player` predicates
//! on the blocks (`func_8008D630`, `func_8008DDEC`, `func_8008DE74`, `func_8008DEA4`,
//! `player_isStable`, `func_8008E124`, `func_8008E148`, `player_inWater`, `func_8008E39C`). The
//! other conditions belong to later steps.
//!
//! Equivalence decisions:
//!
//! * The plan merges `func_8008D370` into `learned`, the ability alone. The decompilation asks
//!   whether the pair is together there too (`func_800C6E38(8) && func_800A3304(..)`; found by
//!   the oracle): it is one of the moves of [`learned_and_together`].
//! * The original takes the player and passes it through; neither the ability test nor the
//!   party's mode reads it, so the port takes the world only.
//! * The ability is a parameter of the item: each original passes its own literal.
//! * No unit test: a world for it implements `ProgressWorld` and `PartyWorld`, about eighty
//!   methods whose stub macros are private to `actors::framework`; the oracle covers it.

use crate::actors::player::lifecycle::common::pair_together;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::state_has;
use crate::actors::player::{
    AbilityId, Player, PlayerFlagId, PlayerSlot, PlayerStateId, PlayerStateTimerId, PlayersState,
    ShoesMode, StateRow, StateTraits, TransformationId,
};
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{ManagerWorld, MapId};
use bt_core::math::geometry::is_point_in_circle_xz;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

/// Whether the move of `ability` may start: the ability is learned and the pair is together. The
/// pair is asked only if the ability is learned.
#[doc(alias = "func_8008D0A0")]
#[doc(alias = "func_8008D14C")]
#[doc(alias = "func_8008D370")]
#[doc(alias = "func_8008D8E4")]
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
    pub fn is_stable(&self) -> bool {
        self.water.contact() != 0 && self.physics.vertical_velocity() < 0.0
    }

    /// Whether a control lock is on the stack (`func_8008E124`).
    #[doc(alias = "func_8008E124")]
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
