//! `world::transit::map_exits` (TU `gc/sectionskip.c`, overlay `gcsectionskip`): what a map exit does when a
//! player touches it, or when Chuffy's train leaves (wave 5's `chuffy` calls it with neither node nor marker).
//!
//! [`use_map_exit`] refuses while the warp lock is set, for another player's marker, while the player is busy
//! and for Kazooie alone in one party mode. Then the exit's [`ExitCondition`] (the node's byte +0x0B, 33 kinds)
//! tests the transformation, the abilities, the flags and the counters, may change the map or the exit, may
//! say a line and may push the player back out of the exit's area; last come the replay and multiplayer
//! checks, the level check and a pending warp. A taken exit warps through goto's `warp_from`.
//!
//! The push back ([`push_back`]) moves the player's next step back along its velocity until it leaves the
//! exit's square or diamond area ([`step_out`], [`push_out`]).
//!
//! # What became what
//!
//! - `D_80801040_gcsectionskip` (initialised data: the exits of condition 14 by a four-bit counter) is
//!   [`MapExitTables::counter_exits`], a field of the root's `Transit` filled by the loader from the build's
//!   data (R-1.10: no value is written here).
//! - The original's `int *` pairs (a map and an exit it writes through pointers) are [`ExitTarget`]s that
//!   the functions return (O6); the condition helpers return a `ConditionOutcome`.
//! - Every callee of another module is one method of [`MapExitWorld`] (a narrow trait, rule 12): the
//!   player's, the progress', the session's, the dialog's, goto's and Chuffy's. The node and the marker the
//!   original reads through their pointers are [`MapExitWorld::node_prop`] and [`MapExitWorld::marker_player`].
//!   The vector functions are `bt_core`'s and run for real.
//! - The original is one 270-line function; the steps before and after the condition are
//!   [`use_map_exit`], the condition's match is `first_conditions` and `later_conditions` (split again by
//!   what they test), the cloud huts are `cloud_huts` and the last checks `final_checks`.
//!
//! # Equivalence decisions
//!
//! - **Order of the calls** is the original's wherever a call has a visible effect (O7): the busy tests in
//!   their `||` order with a second look at the main player for the last; conditions 25 and 26 look at the
//!   main player before they test the form; a refusal's remark comes before its push back, the other
//!   refusals' lines either side as the original has them.
//! - **Values named here** (`MapId`, `GameFlag` and the interrupts, abilities and party mode the player's
//!   module does not name yet) are code immediates of the original.
//! - **An unnamed condition passes** without a test (the node's byte comes from the ROM).
//! - A **marker** of the main player is compared as a number (the bits +0x1A >> 5; R2).

use super::TransitState;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::{NodeProp, NodePropRef};
use crate::actors::player::{
    AbilityId, InterruptId, PartyMode, PlayerSlot, TransformationId, TransformationMask,
};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::{LevelId, MapId};
use bt_core::math::float::float_trap;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{Vec3, copy, equal, scale_assign, short_to_float, subtract};

/// T1 \[fixed; O2\]. A map exit's condition: the node's byte +0x0B (4a's `NodeProp::reserved`, 4b-1's
/// `exit_condition`). The values outside the named ones pass without a test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ExitCondition(pub i32);

impl ExitCondition {
    /// The player's state must not have the trait 0x20000.
    pub const PLAYER_FREE: Self = Self(0);
    /// Leaving Chuffy's cab or entering it (`chchuffycont_entrypoint_0`).
    pub const CHUFFY_CAB: Self = Self(1);
    /// Leaving Chuffy's wagon or entering it (`chchuffycont_entrypoint_1`; no level check).
    pub const CHUFFY_WAGON: Self = Self(2);
    /// Passes with the flag 0xB2.
    pub const FLAG_B2: Self = Self(3);
    /// Banjo-Kazooie only.
    pub const PAIR_ONLY: Self = Self(4);
    /// Kazooie alone only.
    pub const KAZOOIE_ONLY: Self = Self(5);
    /// Banjo alone only (no level check).
    pub const BANJO_ONLY: Self = Self(6);
    /// Closed once the flag 0xB6 is set.
    pub const UNTIL_FLAG_B6: Self = Self(7);
    /// Closed while the three-bit counter 0xA34 is not 0.
    pub const UNTIL_COUNTER_A34: Self = Self(8);
    /// Banjo-Kazooie with the ability 0x1B.
    pub const PAIR_WITH_ABILITY_1B: Self = Self(9);
    /// No test.
    pub const PLAIN: Self = Self(10);
    /// The next exit once the flag 0x327 is set.
    pub const NEXT_EXIT_BY_FLAG: Self = Self(11);
    /// The cloud level's two huts.
    pub const CLOUD_HUTS: Self = Self(12);
    /// The exit by the progress ([`redirect_by_progress`]).
    pub const BY_PROGRESS: Self = Self(13);
    /// The exit from the table by the four-bit counter 0x3A4.
    pub const EXIT_BY_COUNTER: Self = Self(14);
    /// No test.
    pub const PLAIN_TOO: Self = Self(15);
    /// Banjo-Kazooie or Stony (no level check).
    pub const PAIR_OR_STONY: Self = Self(16);
    /// The submarine only.
    pub const SUB_ONLY: Self = Self(17);
    /// Banjo and Kazooie split: a line for each.
    pub const NOT_SPLIT: Self = Self(18);
    /// Stony only.
    pub const STONY_ONLY: Self = Self(19);
    /// Banjo-Kazooie with three abilities; the Hag 1 map by flags.
    pub const PAIR_WITH_ABILITIES: Self = Self(20);
    /// The Jinjo village map by the flag 0x360.
    pub const MAP_BY_FLAG_360: Self = Self(21);
    /// A transformation of the mask 0x601.
    pub const IN_MASK_601: Self = Self(22);
    /// A transformation of the mask 0x801 with two abilities.
    pub const IN_MASK_801_WITH_ABILITIES: Self = Self(23);
    /// Not the clockwork Kazooie.
    pub const NOT_CLOCKWORK: Self = Self(24);
    /// As 24, and the interrupt 0x95 goes to the player.
    pub const NOT_CLOCKWORK_ANNOUNCED: Self = Self(25);
    /// As 25, and the interrupt 0x96 follows.
    pub const NOT_CLOCKWORK_ANNOUNCED_TWICE: Self = Self(26);
    /// The factory: Banjo-Kazooie with an ability, else the tannoy's remark.
    pub const FACTORY_PAIR: Self = Self(27);
    /// Not Stony.
    pub const NOT_STONY: Self = Self(28);
    /// Banjo-Kazooie only, with a remark.
    pub const PAIR_ONLY_REMARK: Self = Self(29);
    /// Not Mumbo.
    pub const NOT_MUMBO: Self = Self(30);
    /// Open with the flag 0x360 or 0x3B.
    pub const FLAG_360_OR_3B: Self = Self(31);
    /// Needs the ability 0x2F.
    pub const ABILITY_2F: Self = Self(32);
}

/// T2 \[fixed\]. Where an exit leads (the original's two `int`s it passes by address).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExitTarget {
    /// The map the exit leads to.
    pub map: MapId,
    /// The exit of that map.
    pub exit: i32,
}

/// T3 \[fixed; R-1.10\]. The leaf's ROM table: `D_80801040_gcsectionskip`, the exits of condition 14 by a
/// four-bit counter (sixteen bytes; loaded by `bt_game`'s loader, no value is written in the code).
/// **Completes the provisional declaration of wave 4b's step K0-D** (P4-04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapExitTables {
    /// `D_80801040_gcsectionskip`: the exit by the counter's value.
    pub counter_exits: [u8; 16],
}

/// T4 \[preferred\]. What a condition decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConditionOutcome {
    /// The exit is taken unless the later checks stop it; `check_level` is false for the conditions that
    /// skip the level check.
    Pass {
        target: ExitTarget,
        check_level: bool,
    },
    /// The exit is refused (the condition did what it does on a refusal).
    Refused,
}

impl ConditionOutcome {
    /// A pass with the level check.
    fn pass(target: ExitTarget) -> Self {
        Self::Pass {
            target,
            check_level: true,
        }
    }
}

/// What a map exit asks of the rest of the game: one method per callee of the original (rule 12: a narrow
/// trait). The table is state ([`TransitState`]); the vector functions run for real.
pub trait MapExitWorld: TransitState {
    /// `_gcgoto_entrypoint_15` (goto's `locked`). Whether the warp lock is set.
    fn warp_locked(&mut self) -> bool;
    /// `_gcgoto_entrypoint_0` (goto's `remap_lagoon_map`; the original hands the map and the exit by
    /// address). The target after the old lagoon's remap.
    fn remap_lagoon(&mut self, target: ExitTarget) -> ExitTarget;
    /// `_gcgoto_entrypoint_3` (goto's `warp_from`). Warps from the node to the target.
    fn warp_from(&mut self, node: Option<NodePropRef>, target: ExitTarget);
    /// `_chchuffycont_entrypoint_0` (U5's `cab_exit`). Where leaving or entering the cab leads.
    fn chuffy_cab_exit(&mut self) -> Option<ExitTarget>;
    /// `_chchuffycont_entrypoint_1` (U5's `wagon_exit`). Where leaving or entering the wagon leads.
    fn chuffy_wagon_exit(&mut self) -> Option<ExitTarget>;
    /// `func_800F54E4`. The main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5410`. The player's transformation.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F6D24`. Whether a control lock is on the player.
    fn is_locked(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F8004`. Whether the player's input is frozen.
    fn input_frozen(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6CC8`. Whether the player's party is busy.
    fn is_busy(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F66F0`. Whether the player is in the state 0x6F.
    fn in_state_6f(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F70BC`. Whether the player's state is of the class 0xE.
    fn in_class_e(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F4BE4`. Whether the player's state lacks the trait 0x20000.
    fn state_lacks_trait_20000(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F8B88`. The party's mode.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_800F7B9C`. Sends an interrupt to the player's state.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800F7C9C`. Sends an interrupt with two words.
    fn send_interrupt_with_words(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        first: i32,
        second: i32,
    );
    /// `func_800F7E3C`. The player's remark (a hurt sound request); whether the state took it.
    fn request_hurt_sound(&mut self, player: PlayerSlot, sound: i32) -> bool;
    /// `func_800F64A4`. Whether the player's transformation is one of the mask's.
    fn has_transformation_in(&mut self, player: PlayerSlot, mask: TransformationMask) -> bool;
    /// `func_800C6E38`. Whether the main player has learned the ability.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800F5D9C`. The player's next position.
    fn next_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5D70`. The player's velocity.
    fn velocity(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800D8FF8`. The frame's time step.
    fn frame_time(&mut self) -> f32;
    /// `func_800F8418`. The player's next move leads to the point.
    fn move_to(&mut self, player: PlayerSlot, target: &Vec3);
    /// `func_800DA298`. A progress flag.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA564`. A counter of `bits` flag bits from `first`.
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800DA9E4`. Stores a flag and returns what it was.
    fn replace_progress_flag(&mut self, flag: GameFlag, value: i32) -> bool;
    /// `func_800DA3B8`. Stores a flag.
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DA524`. Clears a flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800EA05C`. The current map.
    fn current_map(&mut self) -> MapId;
    /// `D_8012762C`. The current level.
    fn current_level(&mut self) -> LevelId;
    /// `_gcsectionDll_entrypoint_4`. The level of a map.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// `func_800DC298`. True with the probability.
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_800D395C`. Whether the game runs a replay.
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800D3948`. Whether the game runs in multiplayer.
    fn in_multiplayer(&mut self) -> bool;
    /// `func_800A8264`. Whether a warp is pending.
    fn warp_pending(&mut self) -> bool;
    /// `func_800C05B8` with no choices, camera target, owner or hooks (Q-4dL8-19): a dialog line with a
    /// portrait argument.
    fn start_dialog_without_choice(&mut self, text: i32, argument: i32);
    /// `_chmrtannoy_entrypoint_0` (wave 5: the tannoy's remark).
    fn tannoy_remark(&mut self);
    /// The node prop's block (the original reads it through its pointer).
    fn node_prop(&mut self, node: NodePropRef) -> NodeProp;
    /// The player the marker's actor-index bits (+0x1A >> 5) name (the original reads the word through its
    /// pointer; R2).
    fn marker_player(&mut self, marker: MarkerId) -> PlayerSlot;
}

// ---------------------------------------------------------------- named literals
// The maps, flags, interrupts and abilities the code writes as literals (R-1.10: code), named after
// `maps.h` and `gameflags.h`; the header's `_UNK` flags by their use here.

/// `MAP_136_CCL_CLOUD_CUCKOOLAND`.
pub const CCL_CLOUD_CUCKOOLAND: MapId = MapId(0x136);
/// `MAP_13E_CCL_MUMBO`.
pub const CCL_MUMBO: MapId = MapId(0x13E);
/// `MAP_13F_CCL_MINGY_JONGO`.
pub const CCL_MINGY_JONGO: MapId = MapId(0x13F);
/// `MAP_AF_SM_SPIRAL_MOUNTAIN`.
pub const SM_SPIRAL_MOUNTAIN: MapId = MapId(0xAF);
/// `MAP_142_JV_JINJO_VILLAGE`.
pub const JV_JINJO_VILLAGE: MapId = MapId(0x142);
/// `MAP_15A_IOH_WASTELAND`.
pub const IOH_WASTELAND: MapId = MapId(0x15A);
/// `MAP_154_IOH_PINE_GROVE`.
pub const IOH_PINE_GROVE: MapId = MapId(0x154);
/// `MAP_15D_CK_CAULDRON_KEEP`.
pub const CK_CAULDRON_KEEP: MapId = MapId(0x15D);
/// `MAP_15F_CK_QUIZ`.
pub const CK_QUIZ: MapId = MapId(0x15F);
/// `MAP_19A_CK_CAULDRON_KEEP_HAG_1`.
pub const CK_CAULDRON_KEEP_HAG_1: MapId = MapId(0x19A);
/// `MAP_19B_JV_ZOMBIE_THRONE`.
pub const JV_ZOMBIE_THRONE: MapId = MapId(0x19B);
/// The level `LEVEL_1A` the level check treats alone (Mumbo may stay in it).
pub const SPECIAL_LEVEL: LevelId = LevelId(0x1A);
/// `FLAG_0B2_UNK`: condition 3 passes with it.
pub const CONDITION_3_OPEN: GameFlag = GameFlag(0x0B2);
/// `FLAG_0B6_PROGRESS_JRL_UFO_LEFT_JRL`.
pub const JRL_UFO_LEFT: GameFlag = GameFlag(0x0B6);
/// `FLAG3_A34_UNK`: the first of condition 8's three-bit counter.
pub const CONDITION_8_COUNTER: GameFlag = GameFlag(0xA34);
/// `FLAG_3A4_RANDOMISER_JRL_DAVY_LOCKER_1`: the first of condition 14's four-bit counter.
pub const JRL_DAVY_LOCKER_1: GameFlag = GameFlag(0x3A4);
/// `FLAG_327_UNK`: condition 11 takes the next exit with it.
pub const CONDITION_11_NEXT_EXIT: GameFlag = GameFlag(0x327);
/// `FLAG_044_RETRY_BOSS_HAG_1`.
pub const HAG_1_RETRY: GameFlag = GameFlag(0x044);
/// `FLAG_043_PROGRESS_DEFEATED_HAG_1`.
pub const HAG_1_DEFEATED: GameFlag = GameFlag(0x043);
/// `FLAG_360_PROGRESS_JINGALING_LIFE_SAPPED`.
pub const JINGALING_LIFE_SAPPED: GameFlag = GameFlag(0x360);
/// `FLAG_03B_PROGRESS_FINISHED_TOWER_OF_TRAGEDY`.
pub const TOWER_OF_TRAGEDY_FINISHED: GameFlag = GameFlag(0x03B);
/// `FLAG_409_RANDOMISER_CCL_SKULL_SET`.
pub const CCL_SKULL_SET: GameFlag = GameFlag(0x409);
/// `FLAG_40A_RANDOMISER_CCL_SKULL_1`.
pub const CCL_SKULL_1: GameFlag = GameFlag(0x40A);
/// `FLAG_318_PROGRESS_DEFEATED_KLUNGO_1`.
pub const KLUNGO_1_DEFEATED: GameFlag = GameFlag(0x318);
/// `FLAG_319_PROGRESS_DEFEATED_KLUNGO_2`.
pub const KLUNGO_2_DEFEATED: GameFlag = GameFlag(0x319);
/// `FLAG_31A_PROGRESS_DEFEATED_KLUNGO_3`.
pub const KLUNGO_3_DEFEATED: GameFlag = GameFlag(0x31A);
/// `FLAG_441_UNK`: tested for the Cauldron Keep exit ([`redirect_by_progress`]).
pub const CAULDRON_KEEP_REDIRECT: GameFlag = GameFlag(0x441);
/// `FLAG2_6C9_UNK`: cleared when dialog 0xDAA ends ([`clear_flag_after_dialog`]).
pub const DIALOG_DAA_PENDING: GameFlag = GameFlag(0x6C9);
/// The dialog whose end clears [`DIALOG_DAA_PENDING`].
pub const DIALOG_DAA: i32 = 0xDAA;
/// `ALLOW_BK | ALLOW_BANJO | ALLOW_KAZOOIE` (condition 22).
pub const BANJO_KAZOOIE_FORMS: TransformationMask = TransformationMask(0x601);
/// `ALLOW_BK | ALLOW_SUB` (condition 23).
pub const BANJO_KAZOOIE_OR_SUB: TransformationMask = TransformationMask(0x801);
/// The interrupt that sends Kazooie back to Banjo (party mode 3; no name on main yet).
pub const REJOIN_INTERRUPT: InterruptId = InterruptId(0x88);
/// The first of conditions 25 and 26's interrupts (no name on main yet).
pub const EXIT_ANNOUNCE_INTERRUPT: InterruptId = InterruptId(0x95);
/// The second of condition 26's interrupts (no name on main yet).
pub const EXIT_FOLLOW_INTERRUPT: InterruptId = InterruptId(0x96);
/// `ABILITY_15` (condition 20).
pub const ABILITY_15: AbilityId = AbilityId(0x15);
/// `ABILITY_1B` (condition 9).
pub const ABILITY_1B: AbilityId = AbilityId(0x1B);
/// `ABILITY_1F` (condition 23).
pub const ABILITY_1F: AbilityId = AbilityId(0x1F);
/// `ABILITY_2D` (conditions 23 and 27).
pub const ABILITY_2D: AbilityId = AbilityId(0x2D);
/// `ABILITY_2E` (condition 20).
pub const ABILITY_2E: AbilityId = AbilityId(0x2E);
/// `ABILITY_2F` (condition 32).
pub const ABILITY_2F: AbilityId = AbilityId(0x2F);

/// The dialog portrait of the lines the submarine and Banjo-Kazooie conditions say.
const PORTRAIT_BANJO: i32 = 0x22;
/// The dialog portrait of the lines Stony, Banjo and Kazooie get.
const PORTRAIT_KAZOOIE: i32 = 0xCB;
/// The dialog portrait of the lines the mask conditions say.
const PORTRAIT_GRUNTY: i32 = 0x6F;

// ---------------------------------------------------------------- the push back

/// F1 \[fixed; O6\]. Pushes a point out of the exit's area on the XZ plane: a square (along the axis that
/// needs the shorter move) or a diamond (scaled to its edge by the sum of the absolute offsets). The point
/// returned and whether it moved (it differs from the start).
///
/// # Panics
///
/// On the centre of a diamond the sum of the offsets is 0 and the division is 0 / 0, an invalid operation
/// that stops the console (the plan's R1 expected a NaN; the oracle's trap says otherwise): a floating-point
/// exception, "a map exit's diamond pushes a point on its centre: 0 / 0 (glitch candidate G1)".
#[doc(alias = "func_80800000_gcsectionskip")]
pub fn push_out(position: Vec3, centre: &Vec3, radius: f32, diamond: bool) -> (Vec3, bool) {
    let mut pushed = Vec3::default();
    copy(&mut pushed, &position);
    if diamond {
        let scale = (radius + radius) / 2.0_f32.sqrt();
        let offset_x = pushed.x - centre.x;
        let offset_z = pushed.z - centre.z;
        let sum = abs_f32(offset_x) + abs_f32(offset_z);
        if sum == 0.0 {
            float_trap(format_args!(
                "a map exit's diamond pushes a point on its centre: 0 / 0 (glitch candidate G1)"
            ));
        }
        pushed.x = centre.x + (offset_x * scale) / sum;
        pushed.z = centre.z + (offset_z * scale) / sum;
    } else {
        let mut dx = (centre.x + radius) - pushed.x;
        if dx > radius {
            dx -= radius + radius;
        }
        let mut dz = (centre.z + radius) - pushed.z;
        if dz > radius {
            dz -= radius + radius;
        }
        if abs_f32(dx) < abs_f32(dz) {
            pushed.x += dx;
        } else {
            pushed.z += dz;
        }
    }
    let moved = !equal(&position, &pushed);
    (pushed, moved)
}

/// F2 \[fixed; O6\]. Steps from `position` to `target` in quarters (0, 1/4, 2/4, 3/4); each point that
/// [`push_out`] still had to move replaces the result, the first it did not move ends the steps. The point
/// the steps ended on.
#[doc(alias = "func_8080019C_gcsectionskip")]
pub fn step_out(target: &Vec3, position: Vec3, centre: &Vec3, radius: f32, diamond: bool) -> Vec3 {
    let mut safe = position;
    for step in 0..4 {
        let mut test = Vec3::default();
        lerp(&mut test, &position, target, step as f32 / 4.0);
        let (pushed, moved) = push_out(test, centre, radius, diamond);
        if !moved {
            break;
        }
        safe = pushed;
    }
    safe
}

/// F3 \[fixed\]. With a node: the player's next move leads back out of the exit's area, against its velocity
/// of the frame. The node's radius is bits 15 to 7 of its halfword +0x06, the diamond bit 7 of its links.
#[doc(alias = "func_808002A0_gcsectionskip")]
pub fn push_back<W: MapExitWorld>(world: &mut W, player: PlayerSlot, node: Option<NodePropRef>) {
    let Some(node) = node else {
        return;
    };
    let node = world.node_prop(node);
    let diamond = node.links.0 & 0x80 != 0;
    let radius = node.shape.radius() as f32;
    let position = world.next_position(player);
    let mut velocity = world.velocity(player);
    let frame_time = world.frame_time();
    scale_assign(&mut velocity, frame_time);
    let mut target = Vec3::default();
    subtract(&mut target, &position, &velocity);
    let mut centre = Vec3::default();
    short_to_float(&mut centre, &node.position);
    let moved = step_out(&target, position, &centre, radius, diamond);
    world.move_to(player, &moved);
}

/// F4. The player's remark 0, then the push back (the original declares a result it never returns).
#[doc(alias = "func_80800374_gcsectionskip")]
pub fn refuse<W: MapExitWorld>(world: &mut W, player: PlayerSlot, node: Option<NodePropRef>) {
    world.request_hurt_sound(player, 0);
    push_back(world, player, node);
}

/// F12. A dialog line without a camera target, owner or hooks (Q-4dL8-19); the argument is the portrait.
#[doc(alias = "func_80800EF8_gcsectionskip")]
pub fn exit_dialog<W: MapExitWorld>(world: &mut W, text: i32, argument: i32) {
    world.start_dialog_without_choice(text, argument);
}

/// F5. A dialog callback (no caller found): the end of dialog 0xDAA clears the flag 0x6C9; the other
/// arguments are not read (the original declares a result it never returns).
#[doc(alias = "gcsectionskip_entrypoint_0")]
#[doc(alias = "_gcsectionskip_entrypoint_0")]
pub fn clear_flag_after_dialog<W: MapExitWorld>(
    world: &mut W,
    _first: i32,
    dialog: i32,
    _third: i32,
) {
    if dialog == DIALOG_DAA {
        world.clear_progress_flag(DIALOG_DAA_PENDING);
    }
}

// ---------------------------------------------------------------- the taking of an exit

/// F6 \[fixed\]. A player touched a map exit (4d F14 `use_map_exit`; split into F6 to F10): unless the warp
/// lock is set, the marker is another player's, the player is busy or the party forbids it, the condition
/// (`first_conditions`, `later_conditions`) and the final checks (`final_checks`) decide; a pass warps
/// through goto's `warp_from`. 1 when it warped, else 0. Wave 5's Chuffy calls it with neither node nor
/// marker (the conditions 1 and 2).
#[doc(alias = "gcsectionskip_entrypoint_1")]
#[doc(alias = "_gcsectionskip_entrypoint_1")]
pub fn use_map_exit<W: MapExitWorld>(
    world: &mut W,
    node: Option<NodePropRef>,
    map: MapId,
    exit: i32,
    condition: ExitCondition,
    marker: Option<MarkerId>,
) -> i32 {
    if world.warp_locked() {
        return 0;
    }
    let player = world.main_player();
    if let Some(marker) = marker
        && world.marker_player(marker) != player
    {
        return 0;
    }
    let form = world.transformation_of(player);
    let target = world.remap_lagoon(ExitTarget { map, exit });
    if is_busy(world, player) {
        push_back(world, player, node);
        return 0;
    }
    if world.party_mode() == PartyMode::SWAPPING && form == TransformationId::KAZOOIE {
        world.send_interrupt(player, REJOIN_INTERRUPT);
        return 0;
    }
    let outcome = if matches!(condition.0, 17..=28 | 30..=32) {
        later_conditions(world, player, node, condition, target, form)
    } else {
        first_conditions(world, player, node, condition, target, form)
    };
    let ConditionOutcome::Pass {
        target,
        check_level,
    } = outcome
    else {
        return 0;
    };
    if !final_checks(world, player, node, target, check_level, form) {
        return 0;
    }
    world.warp_from(node, target);
    1
}

/// The busy tests of F6, in the original's `||` order (the last asks for the main player again).
fn is_busy<W: MapExitWorld>(world: &mut W, player: PlayerSlot) -> bool {
    if world.is_locked(player) || world.input_frozen(player) || world.is_busy(player) {
        return true;
    }
    if world.in_state_6f(player) {
        return true;
    }
    let main = world.main_player();
    world.in_class_e(main)
}

/// F10 \[preferred\]. The checks after the condition: replay or multiplayer push the player back; with the
/// level check and not Banjo-Kazooie the current level against the target map's level (different, or both
/// the special level unless the player is Mumbo: refuse); a pending warp stops the exit without a push back.
/// Whether the exit may be warped.
fn final_checks<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    target: ExitTarget,
    check_level: bool,
    form: TransformationId,
) -> bool {
    if world.in_replay_mode() || world.in_multiplayer() {
        push_back(world, player, node);
        return false;
    }
    if check_level && form != TransformationId::BANJO_KAZOOIE {
        let current = world.current_level();
        let wanted = world.map_level(target.map);
        let same_level_form = wanted == current && form == TransformationId::MUMBO;
        if current != wanted || (current == SPECIAL_LEVEL && !same_level_form) {
            refuse(world, player, node);
            return false;
        }
    }
    !world.warp_pending()
}

// ---------------------------------------------------------------- the conditions

/// F7 \[preferred\]. The conditions 0 to 16 and 29.
fn first_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    let pair = form == TransformationId::BANJO_KAZOOIE;
    match condition {
        ExitCondition::PLAYER_FREE => {
            let free = world.state_lacks_trait_20000(player);
            refuse_unless(world, player, node, free, target)
        }
        ExitCondition::CHUFFY_CAB => match world.chuffy_cab_exit() {
            Some(target) => ConditionOutcome::pass(target),
            None => ConditionOutcome::Refused,
        },
        ExitCondition::CHUFFY_WAGON => match world.chuffy_wagon_exit() {
            Some(target) => ConditionOutcome::Pass {
                target,
                check_level: false,
            },
            None => ConditionOutcome::Refused,
        },
        ExitCondition::FLAG_B2 => open_if(world.progress_flag(CONDITION_3_OPEN), target),
        ExitCondition::PAIR_ONLY => refuse_unless(world, player, node, pair, target),
        ExitCondition::PAIR_ONLY_REMARK => {
            if !pair {
                push_back(world, player, node);
                world.request_hurt_sound(player, 0x1228);
                return ConditionOutcome::Refused;
            }
            ConditionOutcome::pass(target)
        }
        ExitCondition::KAZOOIE_ONLY => refuse_unless(
            world,
            player,
            node,
            form == TransformationId::KAZOOIE,
            target,
        ),
        ExitCondition::BANJO_ONLY => {
            let outcome =
                refuse_unless(world, player, node, form == TransformationId::BANJO, target);
            skip_level_check(outcome)
        }
        ExitCondition::UNTIL_FLAG_B6 => open_if(!world.progress_flag(JRL_UFO_LEFT), target),
        ExitCondition::UNTIL_COUNTER_A34 => {
            open_if(world.progress_counter(CONDITION_8_COUNTER, 3) == 0, target)
        }
        ExitCondition::EXIT_BY_COUNTER => {
            let index = world.progress_counter(JRL_DAVY_LOCKER_1, 4);
            let exit = i32::from(world.transit().map_exit_tables.counter_exits[index as usize]);
            ConditionOutcome::pass(ExitTarget { exit, ..target })
        }
        ExitCondition::NEXT_EXIT_BY_FLAG => {
            let next = world.progress_flag(CONDITION_11_NEXT_EXIT);
            ConditionOutcome::pass(ExitTarget {
                exit: target.exit.wrapping_add(i32::from(next)),
                ..target
            })
        }
        ExitCondition::CLOUD_HUTS => cloud_huts(world, target),
        ExitCondition::BY_PROGRESS => match redirect_by_progress(world, target) {
            Some(target) => ConditionOutcome::pass(target),
            None => {
                refuse(world, player, node);
                ConditionOutcome::Refused
            }
        },
        ExitCondition::PAIR_WITH_ABILITY_1B => pair_with_ability(world, player, node, pair, target),
        ExitCondition::PAIR_OR_STONY => {
            let allowed = pair || form == TransformationId::STONY;
            skip_level_check(refuse_unless(world, player, node, allowed, target))
        }
        _ => ConditionOutcome::pass(target),
    }
}

/// A pass of `target` when `open`, else a silent refusal.
fn open_if(open: bool, target: ExitTarget) -> ConditionOutcome {
    if open {
        ConditionOutcome::pass(target)
    } else {
        ConditionOutcome::Refused
    }
}

/// A pass of `target` when `allowed`, else F4's refusal.
fn refuse_unless<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    allowed: bool,
    target: ExitTarget,
) -> ConditionOutcome {
    if allowed {
        return ConditionOutcome::pass(target);
    }
    refuse(world, player, node);
    ConditionOutcome::Refused
}

/// The outcome with the level check switched off (a refusal stays).
fn skip_level_check(outcome: ConditionOutcome) -> ConditionOutcome {
    match outcome {
        ConditionOutcome::Pass { target, .. } => ConditionOutcome::Pass {
            target,
            check_level: false,
        },
        ConditionOutcome::Refused => ConditionOutcome::Refused,
    }
}

/// Condition 9: Banjo-Kazooie only, and with the ability 0x1B (the line 0x10FB without it).
fn pair_with_ability<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    pair: bool,
    target: ExitTarget,
) -> ConditionOutcome {
    if !pair {
        push_back(world, player, node);
        return ConditionOutcome::Refused;
    }
    if !world.ability_learned(ABILITY_1B) {
        push_back(world, player, node);
        exit_dialog(world, 0x10FB, PORTRAIT_BANJO);
        return ConditionOutcome::Refused;
    }
    ConditionOutcome::pass(target)
}

/// F9 \[preferred\]. Condition 12, the cloud level's two huts: unless the flag 0x409 was set (it is now) the
/// flag 0x40A is stored as 0 when the chance of one half comes up, else 1. Then by the current map: in the
/// cloud level the target map of one hut becomes the other's while 0x40A is clear, any other target map
/// refuses silently; in the huts the exit changes while 0x40A is clear.
fn cloud_huts<W: MapExitWorld>(world: &mut W, target: ExitTarget) -> ConditionOutcome {
    if !world.replace_progress_flag(CCL_SKULL_SET, 1) {
        let skull = i32::from(!world.chance(0.5));
        world.store_progress_flag(CCL_SKULL_1, skull);
    }
    let mut target = target;
    match world.current_map() {
        CCL_CLOUD_CUCKOOLAND => {
            let swapped = match target.map {
                CCL_MUMBO => CCL_MINGY_JONGO,
                CCL_MINGY_JONGO => CCL_MUMBO,
                _ => return ConditionOutcome::Refused,
            };
            if !world.progress_flag(CCL_SKULL_1) {
                target.map = swapped;
            }
        }
        CCL_MUMBO if !world.progress_flag(CCL_SKULL_1) => target.exit = 9,
        CCL_MINGY_JONGO if !world.progress_flag(CCL_SKULL_1) => target.exit = 0x16,
        _ => {}
    }
    ConditionOutcome::pass(target)
}

/// F8 \[preferred\]. The conditions 17 to 32 but 29: the form and ability gates that say a line, the
/// clockwork Kazooie's, the factory's and the last flag gates.
fn later_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    match condition {
        ExitCondition::SUB_ONLY
        | ExitCondition::NOT_SPLIT
        | ExitCondition::STONY_ONLY
        | ExitCondition::PAIR_WITH_ABILITIES => {
            saying_conditions(world, player, node, condition, target, form)
        }
        ExitCondition::MAP_BY_FLAG_360 => {
            let map = if world.progress_flag(JINGALING_LIFE_SAPPED) {
                JV_ZOMBIE_THRONE
            } else {
                target.map
            };
            ConditionOutcome::pass(ExitTarget { map, ..target })
        }
        ExitCondition::IN_MASK_601 | ExitCondition::IN_MASK_801_WITH_ABILITIES => {
            mask_conditions(world, player, node, condition, target)
        }
        ExitCondition::NOT_CLOCKWORK
        | ExitCondition::NOT_CLOCKWORK_ANNOUNCED
        | ExitCondition::NOT_CLOCKWORK_ANNOUNCED_TWICE
        | ExitCondition::FACTORY_PAIR
        | ExitCondition::NOT_STONY => {
            clockwork_conditions(world, player, node, condition, target, form)
        }
        _ => remark_conditions(world, player, node, condition, target, form),
    }
}

/// Conditions 17 to 20: a gate that says a line (the order of line and push back is each one's own).
fn saying_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    match condition {
        ExitCondition::SUB_ONLY => {
            if form != TransformationId::SUBMARINE {
                exit_dialog(world, 0x1219, PORTRAIT_BANJO);
                return ConditionOutcome::Refused;
            }
        }
        ExitCondition::NOT_SPLIT => {
            if form == TransformationId::BANJO {
                exit_dialog(world, 0x1545, PORTRAIT_KAZOOIE);
                return ConditionOutcome::Refused;
            }
            if form == TransformationId::KAZOOIE {
                exit_dialog(world, 0x1544, PORTRAIT_KAZOOIE);
                return ConditionOutcome::Refused;
            }
        }
        ExitCondition::STONY_ONLY => {
            if form != TransformationId::STONY {
                exit_dialog(world, 0xF56, PORTRAIT_KAZOOIE);
                push_back(world, player, node);
                return ConditionOutcome::Refused;
            }
        }
        _ => return hag_condition(world, player, node, target, form),
    }
    ConditionOutcome::pass(target)
}

/// Condition 20: Banjo-Kazooie with the abilities 0x15 and 0x2E (a line and a push back for each that
/// is missing); with the flag 0x44 set and 0x43 clear the exit is Hag 1's map by its exit 1.
fn hag_condition<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    let checks = [
        (0x1221, None),
        (0x1227, Some(ABILITY_15)),
        (0x122A, Some(ABILITY_2E)),
    ];
    for (text, ability) in checks {
        let held = match ability {
            None => form == TransformationId::BANJO_KAZOOIE,
            Some(ability) => world.ability_learned(ability),
        };
        if !held {
            push_back(world, player, node);
            exit_dialog(world, text, PORTRAIT_BANJO);
            return ConditionOutcome::Refused;
        }
    }
    if world.progress_flag(HAG_1_RETRY) && !world.progress_flag(HAG_1_DEFEATED) {
        return ConditionOutcome::pass(ExitTarget {
            map: CK_CAULDRON_KEEP_HAG_1,
            exit: 1,
        });
    }
    ConditionOutcome::pass(target)
}

/// Conditions 22 and 23: a transformation of a mask (and for 23 two abilities), the line first and then
/// the push back.
fn mask_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
) -> ConditionOutcome {
    let (mask, text) = if condition == ExitCondition::IN_MASK_601 {
        (BANJO_KAZOOIE_FORMS, 0x1211)
    } else {
        (BANJO_KAZOOIE_OR_SUB, 0x1223)
    };
    if !world.has_transformation_in(player, mask) {
        exit_dialog(world, text, PORTRAIT_GRUNTY);
        push_back(world, player, node);
        return ConditionOutcome::Refused;
    }
    if condition == ExitCondition::IN_MASK_801_WITH_ABILITIES
        && (!world.ability_learned(ABILITY_1F) || !world.ability_learned(ABILITY_2D))
    {
        exit_dialog(world, 0x1226, PORTRAIT_GRUNTY);
        push_back(world, player, node);
        return ConditionOutcome::Refused;
    }
    ConditionOutcome::pass(target)
}

/// Conditions 24 to 28: the clockwork Kazooie is refused; 25 and 26 send interrupts to the main player; 27
/// wants Banjo-Kazooie with the ability 0x2D (else the remark and the tannoy's); 28 refuses Stony twice.
fn clockwork_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    if condition == ExitCondition::NOT_STONY {
        if form == TransformationId::STONY {
            refuse(world, player, node);
            push_back(world, player, node);
            return ConditionOutcome::Refused;
        }
        return ConditionOutcome::pass(target);
    }
    let main = (condition.0 == 25 || condition.0 == 26).then(|| world.main_player());
    if form == TransformationId::CLOCKWORK_KAZOOIE {
        refuse(world, player, node);
        return ConditionOutcome::Refused;
    }
    if let Some(main) = main {
        let map = world.current_map();
        world.send_interrupt_with_words(main, EXIT_ANNOUNCE_INTERRUPT, i32::from(map.0), 2);
        if condition == ExitCondition::NOT_CLOCKWORK_ANNOUNCED_TWICE {
            world.send_interrupt(main, EXIT_FOLLOW_INTERRUPT);
        }
    }
    if condition == ExitCondition::FACTORY_PAIR {
        return factory_condition(world, player, node, target, form);
    }
    ConditionOutcome::pass(target)
}

/// Condition 27 after the clockwork test: Banjo-Kazooie with the ability 0x2D; each failure makes the
/// remark (the tannoy's too if it was taken) and pushes the player back.
fn factory_condition<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    let remark = if form != TransformationId::BANJO_KAZOOIE {
        0x1224
    } else if !world.ability_learned(ABILITY_2D) {
        0x122B
    } else {
        return ConditionOutcome::pass(target);
    };
    if world.request_hurt_sound(player, remark) {
        world.tannoy_remark();
    }
    push_back(world, player, node);
    ConditionOutcome::Refused
}

/// Conditions 30 to 32: a gate that makes a remark and pushes the player back.
fn remark_conditions<W: MapExitWorld>(
    world: &mut W,
    player: PlayerSlot,
    node: Option<NodePropRef>,
    condition: ExitCondition,
    target: ExitTarget,
    form: TransformationId,
) -> ConditionOutcome {
    let remark = match condition {
        ExitCondition::NOT_MUMBO if form == TransformationId::MUMBO => 0x1215,
        ExitCondition::FLAG_360_OR_3B
            if !world.progress_flag(JINGALING_LIFE_SAPPED)
                && !world.progress_flag(TOWER_OF_TRAGEDY_FINISHED) =>
        {
            0x1566
        }
        ExitCondition::ABILITY_2F if !world.ability_learned(ABILITY_2F) => 0x122C,
        _ => return ConditionOutcome::pass(target),
    };
    world.request_hurt_sound(player, remark);
    push_back(world, player, node);
    ConditionOutcome::Refused
}

/// F11 \[fixed; O6\]. Condition 13: only Banjo-Kazooie (the main player's form) passes (`None` is the
/// original's 0); six maps send the exit elsewhere by their progress flags; the other maps keep the
/// target. The target as changed.
#[doc(alias = "func_80800D3C_gcsectionskip")]
pub fn redirect_by_progress<W: MapExitWorld>(
    world: &mut W,
    target: ExitTarget,
) -> Option<ExitTarget> {
    let main = world.main_player();
    if world.transformation_of(main) != TransformationId::BANJO_KAZOOIE {
        return None;
    }
    let mut target = target;
    match world.current_map() {
        SM_SPIRAL_MOUNTAIN => {
            if world.progress_flag(KLUNGO_1_DEFEATED) {
                target = ExitTarget {
                    map: JV_JINJO_VILLAGE,
                    exit: 3,
                };
            }
        }
        JV_JINJO_VILLAGE => {
            target = if world.progress_flag(KLUNGO_1_DEFEATED) {
                ExitTarget {
                    map: SM_SPIRAL_MOUNTAIN,
                    exit: 3,
                }
            } else {
                ExitTarget { exit: 1, ..target }
            };
        }
        IOH_WASTELAND => {
            target = if world.progress_flag(KLUNGO_2_DEFEATED) {
                ExitTarget {
                    map: IOH_PINE_GROVE,
                    exit: 3,
                }
            } else {
                ExitTarget { exit: 1, ..target }
            };
        }
        IOH_PINE_GROVE => {
            if world.progress_flag(KLUNGO_2_DEFEATED) {
                target = ExitTarget {
                    map: IOH_WASTELAND,
                    exit: 1,
                };
            }
        }
        CK_CAULDRON_KEEP => {
            if world.progress_flag(KLUNGO_3_DEFEATED) {
                let exit = if world.progress_flag(CAULDRON_KEEP_REDIRECT) {
                    3
                } else {
                    1
                };
                target = ExitTarget { map: CK_QUIZ, exit };
            }
        }
        CK_QUIZ => {
            target = if world.progress_flag(KLUNGO_3_DEFEATED) {
                ExitTarget {
                    map: CK_CAULDRON_KEEP,
                    exit: 2,
                }
            } else {
                ExitTarget { exit: 1, ..target }
            };
        }
        _ => {}
    }
    Some(target)
}

#[cfg(test)]
mod tests;
