//! The roster of playable characters, splitting up and swapping.
//!
//! Wave 4c's step K0-a ports the party block's accessors (plan `4c/g1/party_members.md` F5, F13,
//! F14, F22 of `core2/1ED2190.c`): [`Party::mode`], [`Party::byte`], [`Party::set_byte`],
//! [`Party::talk_allowed`], [`Party::swap_running`], [`Party::swap_at_end`], [`Party::left_at`],
//! [`Party::left_yaw`], [`Party::set_left_yaw`] and [`Party::set_left_at`] (the store of
//! `func_800F9098`; its world function `leave_at` reads the current map and is a later step's).
//!
//! The rest of the plan's functions (wave 4c, rest of `g1/party_members`) is [`Party::section_started`]
//! (`func_800F9178`) here, and in the submodules the members' accessors, the party's start and end
//! (`parked`) and the swap's small entries (`swap`).
//!
//! Equivalence decisions:
//! - The three bytes' setters store the low byte of their `int` (O1): the callers' door is the
//!   `u8` argument, the oracle's adapter takes the low byte.
//! - `func_800F89E4` returns an undefined local for a transformation other than Banjo and
//!   Kazooie (category D; no caller passes one but `ba/setup.c`, which ignores the answer): the
//!   port answers with the place of the member the return-to-map rule picks (Banjo's if he is
//!   parked, else Kazooie's), so that it stays total.
//! - `func_800F9098` stores the map in every case and the point for Banjo and Kazooie only.

pub mod draw;
pub mod duo;
pub mod parked;
pub mod roster;
pub mod swap;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::ControlMask;
use crate::actors::player::DuoState;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::party::duo::SplitOff;
use crate::actors::player::party::parked::ParkedMember;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// F3. `player::party`: the roster, the main player, the parked members, the pair.
pub trait PartyWorld {
    /// `func_800F54E4`. The main player's slot; `NONE` before there is one.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5898`. The number of slots.
    fn slot_count(&mut self) -> i32;
    /// `func_800F6BE4`, `func_800F53E4`. Whether the slot is one of the eight and holds a player.
    fn slot_in_use(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F65D0`, `func_8008DAA8`. Whether the player is the main player; in the level 0x1B every player is.
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `_plsu_entrypoint_1`. The first slot in use with the transformation; `NONE` otherwise.
    fn slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot;
    /// `func_800F8B88`. The party's mode, the byte as it is.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_8008E23C`. Whether the party is split up (the mode is 2).
    fn is_split_up(&mut self) -> bool;
    /// `func_800F8DA8`. Whether a member of the transformation is parked.
    fn member_is_parked(&mut self, who: TransformationId) -> bool;
    /// `func_800F8EE4`. Parks the player of a slot: updates its member's record or adds one.
    fn park_member(&mut self, player: PlayerSlot);
    /// `func_800F8E78`. Removes the parked member of a transformation.
    fn unpark_member(&mut self, who: TransformationId);
    /// `func_800F8EBC`. `unpark_member` of the transformation of a slot's player.
    fn unpark_player(&mut self, player: PlayerSlot);
    /// `func_800F9070`. Stores a parked member's "controlled" byte.
    fn set_member_controlled(&mut self, who: TransformationId, controlled: i32);
    /// `func_800F8F3C`. While split up: gives the parked Banjo and Kazooie the places they were left at.
    fn place_parked_pair(&mut self);
    /// `func_800F8A5C`, `func_800F8A80`. The map and the entrance of a parked member.
    fn parked_map(&mut self, who: TransformationId) -> i16;
    fn parked_entrance(&mut self, who: TransformationId) -> u8;
    /// `func_800F8AA4`. The transformation of the first controlled parked member; 0 without one.
    fn controlled_member(&mut self) -> TransformationId;
    /// `func_800F89E4`. Where Banjo or Kazooie was left, and the map. \[D\]
    fn left_at(&mut self, who: TransformationId) -> (Vec3, i32);
    /// `func_800F89BC`. 0xB while split up, else 1. \[D\]
    fn follower_transformation(&mut self) -> TransformationId;
    /// `func_800F8B64`. The party's byte `D_801354F9`.
    fn party_byte_f9(&mut self) -> i32;
    /// `func_800F9110`. Stores the party's byte `D_801354FD`.
    fn set_party_byte_fd(&mut self, value: i32);
    /// `func_800F99E8`. Whether a swap of the party runs.
    fn swap_running(&mut self) -> bool;
    /// `func_800F73C4`. Empties the roster and makes the map's first players (`count` of them outside a cutscene, at least one).
    fn init_players(&mut self, count: i32);
    /// `func_800F732C`. Removes every player, the clockwork Kazooies first.
    fn remove_all_players(&mut self);
    /// `func_800F6140`, `func_800F61E4`, `func_800F6204`. A new player in the first free slot, for a controller (-1: none); slot 0 when all are taken, as the original.
    fn spawn_player(&mut self, controller: i32) -> PlayerSlot;
    /// `func_800F6224`. A new player beside the one of `of`, with its controller, position and yaw.
    fn spawn_partner(&mut self, of: PlayerSlot) -> PlayerSlot;
    /// `func_800F759C`. Removes the player; during the players' update only marks it as leaving.
    fn remove_player(&mut self, player: PlayerSlot);
    /// `func_800F8128`. Makes the slot the main player and tells the views.
    fn set_main_player(&mut self, player: PlayerSlot);
    /// `func_800F84FC`. A frame of all players: they push each other apart, each one's update, the party's, the health display on a change of the main player, the removal of the leaving ones.
    fn update_players(&mut self);
    /// `func_800F5008`. Draws the opaque players and collects the others.
    fn draw_players(&mut self, list: &mut DisplayList);
    /// `func_800F50D0`. Draws the collected players, the farthest from the view first.
    fn draw_players_last(&mut self, list: &mut DisplayList);
    /// `func_800F51CC`. Each active player's overlays (the egg cursor, the first person's).
    fn draw_player_overlays(&mut self);
    /// `_baduo_entrypoint_2`. The slot of the other of Banjo and Kazooie; 0 for another transformation. \[D\]
    fn duo_partner(&mut self, player: PlayerSlot) -> PlayerSlot;
    /// `_baduo_entrypoint_7`. Sets the pair's state and does what entering it asks for.
    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState);
    /// `_baduo_entrypoint_15`, `_baduo_entrypoint_17`, `_baduo_entrypoint_18`, `_baduo_entrypoint_20`. The four ways a second player leaves the first at a point (as a clockwork Kazooie, as a plain partner, as Mumbo, as the golden goliath with a yaw); group 1 names them.
    fn split_off(&mut self, player: PlayerSlot, how: SplitOff, at: &Vec3, yaw: f32);
    /// `_baduo_entrypoint_19`. Mumbo's player goes and the first player is played again.
    fn rejoin_after_mumbo(&mut self, player: PlayerSlot);
    /// `func_800F8B64` (4c: `party_byte_f9`).
    fn member_died(&mut self) -> i32;
    /// `func_800F9110` (4c: `set_party_byte_fd`).
    fn set_entered_where_left(&mut self, value: i32);
    /// `_plsu_entrypoint_0`. The nearest player to a point, and its position.
    fn nearest_player(&mut self, point: &Vec3) -> (PlayerSlot, Vec3);
    /// `_plsu_entrypoint_3`. The stable player standing on a marker; `NONE` otherwise.
    fn player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot;
    /// `func_800F5310`, `func_80090200`. The number of players.
    fn player_count(&mut self) -> i32;
    /// `func_800F4FC4`. Sends the clockwork Kazooie (if one plays) the interrupt 0x1F, then the framework's message.
    fn recall_clockwork_kazooie(&mut self);
    /// `func_800F5184`, `func_800F51A8`. Each active player's model, before and after the frame's drawing (group 5 names the callees). (P)
    fn prepare_player_models(&mut self);
    fn finish_player_models(&mut self);
    /// `func_800F8850`. Every active player gets the interrupt 0x99.
    fn interrupt_all_players(&mut self);
    /// `func_800F8E08`, `func_800F8DD8`. The party at the game's start; and its end.
    fn init_party(&mut self);
    fn free_party(&mut self);
    /// `func_800F9178`. A section starts.
    fn party_section_started(&mut self);
    /// `func_800F9098`. Keeps where Banjo (or Kazooie) is left, in this map.
    fn leave_at(&mut self, who: TransformationId, point: &Vec3);
    /// `func_800F9ADC`, `func_800F9AFC`, `func_800F9B54`, `func_800F9BA4`, `func_800F9C38`, `func_800F9AAC`, `func_800F9A6C`, `func_800F9BC4`.
    fn end_clockwork_kazooie(&mut self);
    fn return_from_clockwork_kazooie(&mut self);
    fn hand_back_from_clockwork_kazooie(&mut self);
    fn leave_clockwork_kazooie_cutscene(&mut self);
    fn request_rejoin(&mut self);
    fn hand_back(&mut self, from: PlayerSlot, to: i32);
    fn start_swap(&mut self);
    fn request_regroup(&mut self);
    fn detach_player(&mut self, player: PlayerSlot);
    fn reset_drone_walk(&mut self, player: PlayerSlot);
    fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
    fn pop_control_mask(&mut self, player: PlayerSlot);
    fn floor_flags_of(&mut self, player: PlayerSlot) -> u32;
    fn floor_height_of(&mut self, player: PlayerSlot) -> f32;
    fn rotation_of(&mut self, player: PlayerSlot) -> Vec3;
    fn velocity_of(&mut self, player: PlayerSlot) -> Vec3;
    fn next_position_of(&mut self, player: PlayerSlot) -> Vec3;
    fn height_of(&mut self, player: PlayerSlot) -> f32;
    fn set_state_timer(&mut self, player: PlayerSlot, timer: PlayerStateTimerId, time: f32);
    fn set_vertical_velocity(&mut self, player: PlayerSlot, velocity: f32);
    fn set_physics_scale(&mut self, player: PlayerSlot, scale: f32);
    fn set_lock_target(&mut self, player: PlayerSlot, target: Option<&Vec3>);
    /// `func_800F8D50`. Restores the camera of a parked member to a player.
    fn restore_member_camera(&mut self, player: PlayerSlot, who: TransformationId);
    /// `func_800F86C4`. Stores the main player and its transformation of the last update.
    fn set_previous_main(&mut self, main: i32, transformation: i32);
    /// `func_800F8358`. Lets the pair of a player rejoin (the duo's state 3).
    fn let_duo_rejoin(&mut self, player: PlayerSlot);
    /// Whether the party was swapped on entry: the party's byte `D_801354F9`
    /// is not 0 (`func_800F8B64`; 4c's `party_byte_f9`). Added by
    /// `subsystems::ui` (D-4b-5).
    fn party_swapped_on_entry(&mut self) -> bool;
}

/// T12. The party (`D_801354F0` to `D_80135522`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Party {
    /// `D_801354F0`: the parked members; `None` before `init` and after `free` [O4: one test, in `place_parked_pair`].
    pub members: Option<Vec<ParkedMember>>,
    /// `D_801354F8`: the mode, the byte as it is (T24).
    pub mode: PartyMode,
    /// `D_801354F9`: a member of the split-up pair died (set by `ba/sudie`) \[O1: the setter stores its argument\].
    pub member_died: u8,
    /// `D_801354FA`: the per-section flags were reset (cleared by the section's start, set by the first update) \[O1: 0 and 1 only, read as a test\].
    pub flags_reset: bool,
    /// `D_801354FC`: the death was handled \[O1: setter stores its argument\].
    pub death_handled: u8,
    /// `D_801354FD`: the map was entered at the place the pair was left \[O1: setter stores its argument\].
    pub entered_where_left: u8,
    /// `D_80135500`, `D_80135510`: where Banjo and Kazooie were left.
    pub banjo_left_at: Vec3,
    pub kazooie_left_at: Vec3,
    /// `D_8013550C`: the yaw kept with the places.
    pub left_yaw: f32,
    /// `D_8013551C`: the map of the places (the word as stored).
    pub left_map: i32,
    /// `D_80135520`: the swap's state.
    pub swap: SwapState,
    /// `D_80135521`, `D_80135522`: the slots of a hand-back, stored as their low bytes.
    pub hand_back_from: i8,
    pub hand_back_to: i8,
}

/// T13. Which of the party's three bytes (4c's `PartyByte`, named).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartyByte {
    MemberDied,
    DeathHandled,
    EnteredWhereLeft,
}

/// T14. The swap's state (`D_80135520`) [O2: an enum; only `func_800F9488` and `func_800F9A44`
/// store it, with literals of this TU].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SwapState {
    #[default]
    Reset = 0,
    Idle = 1,
    CoverHere = 2,
    RevealHere = 3,
    CoverAway = 4,
    TravelAway = 5,
    RevealAway = 6,
    CoverToFollower = 7,
    TravelToFollower = 8,
    RevealFollower = 9,
    ClockworkBack = 10,
    HandBack = 11,
    ClockworkEnds = 12,
    CoverRegroup = 13,
    TravelRegroup = 14,
    RevealRegroup = 15,
    RegroupHere = 16,
    RejoinHere = 17,
    RegroupRequested = 18,
    RejoinRequested = 19,
}

impl Party {
    /// The party's mode, the byte as it is.
    #[doc(alias = "func_800F8B88")]
    pub fn mode(&self) -> PartyMode {
        self.mode
    }

    /// One of the party's three bytes.
    #[doc(alias = "func_800F8B64")]
    #[doc(alias = "func_800F8B70")]
    #[doc(alias = "func_800F8B7C")]
    pub fn byte(&self, which: PartyByte) -> u8 {
        match which {
            PartyByte::MemberDied => self.member_died,
            PartyByte::DeathHandled => self.death_handled,
            PartyByte::EnteredWhereLeft => self.entered_where_left,
        }
    }

    /// Stores one of the party's three bytes.
    #[doc(alias = "func_800F90F8")]
    #[doc(alias = "func_800F9104")]
    #[doc(alias = "func_800F9110")]
    pub fn set_byte(&mut self, which: PartyByte, value: u8) {
        match which {
            PartyByte::MemberDied => self.member_died = value,
            PartyByte::DeathHandled => self.death_handled = value,
            PartyByte::EnteredWhereLeft => self.entered_where_left = value,
        }
    }

    /// Whether the section's flags were not reset yet.
    #[doc(alias = "func_800F9184")]
    pub fn talk_allowed(&self) -> bool {
        !self.flags_reset
    }

    /// A section starts: the flags are not reset yet.
    #[doc(alias = "func_800F9178")]
    pub fn section_started(&mut self) {
        self.flags_reset = false;
    }

    /// Whether a swap runs (its state is not `Idle`).
    #[doc(alias = "func_800F99E8")]
    pub fn swap_running(&self) -> bool {
        self.swap != SwapState::Idle
    }

    /// Whether the swap is at `TravelRegroup`.
    #[doc(alias = "func_800F99FC")]
    pub fn swap_at_end(&self) -> bool {
        self.swap == SwapState::TravelRegroup
    }

    /// Where Banjo or Kazooie was left, and the map. Another transformation: see the module doc.
    #[doc(alias = "func_800F89E4")]
    pub fn left_at(&self, who: TransformationId) -> (Vec3, i32) {
        let point = match who {
            TransformationId::BANJO => self.banjo_left_at,
            TransformationId::KAZOOIE => self.kazooie_left_at,
            _ if self.parked(TransformationId::BANJO).is_some() => self.banjo_left_at,
            _ => self.kazooie_left_at,
        };
        (point, self.left_map)
    }

    /// The yaw kept with the places.
    #[doc(alias = "func_800F8A50")]
    pub fn left_yaw(&self) -> f32 {
        self.left_yaw
    }

    #[doc(alias = "func_800F90EC")]
    pub fn set_left_yaw(&mut self, yaw: f32) {
        self.left_yaw = yaw;
    }

    /// Keeps where Banjo or Kazooie is left (another transformation: only the map), and the map.
    #[doc(alias = "func_800F9098")]
    pub fn set_left_at(&mut self, who: TransformationId, point: &Vec3, map: i32) {
        match who {
            TransformationId::BANJO => self.banjo_left_at = *point,
            TransformationId::KAZOOIE => self.kazooie_left_at = *point,
            _ => {}
        }
        self.left_map = map;
    }

    /// The parked member of a transformation, if there is one.
    #[doc(alias = "func_800F88A0")]
    pub fn parked(&self, who: TransformationId) -> Option<&ParkedMember> {
        self.members
            .as_ref()?
            .iter()
            .find(|member| member.transformation == who)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn party() -> Party {
        Party {
            members: None,
            mode: PartyMode::TOGETHER,
            member_died: 0,
            flags_reset: false,
            death_handled: 0,
            entered_where_left: 0,
            banjo_left_at: Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            kazooie_left_at: Vec3 {
                x: -1.0,
                y: -2.0,
                z: -3.0,
            },
            left_yaw: 0.0,
            left_map: 7,
            swap: SwapState::Idle,
            hand_back_from: 0,
            hand_back_to: 0,
        }
    }

    fn member(transformation: TransformationId) -> ParkedMember {
        ParkedMember {
            transformation,
            controlled: 0,
            rest: crate::actors::player::party::parked::RestForm::PLAIN,
            padding_03: 0,
            camera: [Vec3::default(); 2],
            pushes_others: 0,
            pushable: 0,
            padding_1e: [0; 2],
            parked_mark: 0,
            entrance: 0,
            map: 0,
            position: Vec3::default(),
            rotation: Vec3::default(),
        }
    }

    #[test]
    fn each_byte_is_its_own() {
        let mut party = party();
        party.set_byte(PartyByte::MemberDied, 1);
        party.set_byte(PartyByte::EnteredWhereLeft, 3);
        assert_eq!(party.byte(PartyByte::MemberDied), 1);
        assert_eq!(party.byte(PartyByte::DeathHandled), 0);
        assert_eq!(party.byte(PartyByte::EnteredWhereLeft), 3);
    }

    #[test]
    fn the_swap_runs_unless_idle_and_ends_at_the_regroup_travel() {
        let mut party = party();
        assert!(!party.swap_running() && !party.swap_at_end());
        party.swap = SwapState::Reset;
        assert!(party.swap_running());
        party.swap = SwapState::TravelRegroup;
        assert!(party.swap_running() && party.swap_at_end());
        party.flags_reset = true;
        assert!(!party.talk_allowed());
    }

    #[test]
    fn left_at_answers_the_place_of_banjo_or_kazooie_and_the_map() {
        let party = party();
        assert_eq!(
            party.left_at(TransformationId::BANJO),
            (party.banjo_left_at, 7)
        );
        assert_eq!(
            party.left_at(TransformationId::KAZOOIE),
            (party.kazooie_left_at, 7)
        );
        // Another id: Kazooie's place unless Banjo is parked.
        assert_eq!(
            party.left_at(TransformationId::MUMBO).0,
            party.kazooie_left_at
        );
        let mut parked = party;
        parked.members = Some(vec![member(TransformationId::BANJO)]);
        assert_eq!(
            parked.left_at(TransformationId::MUMBO).0,
            parked.banjo_left_at
        );
    }

    #[test]
    fn set_left_at_keeps_the_point_of_the_pair_and_always_the_map() {
        let mut party = party();
        let point = Vec3 {
            x: 9.0,
            y: 8.0,
            z: 7.0,
        };
        party.set_left_at(TransformationId::KAZOOIE, &point, 11);
        assert_eq!((party.kazooie_left_at, party.left_map), (point, 11));
        party.set_left_at(TransformationId::MUMBO, &Vec3::default(), 12);
        assert_eq!(
            (party.kazooie_left_at, party.banjo_left_at.x, party.left_map),
            (point, 1.0, 12)
        );
    }

    #[test]
    fn parked_finds_the_member_of_a_transformation() {
        let mut party = party();
        assert!(party.parked(TransformationId::BANJO).is_none());
        party.members = Some(vec![
            member(TransformationId::KAZOOIE),
            member(TransformationId::BANJO),
        ]);
        assert_eq!(
            party
                .parked(TransformationId::BANJO)
                .map(|m| m.transformation),
            Some(TransformationId::BANJO)
        );
        assert!(party.parked(TransformationId::MUMBO).is_none());
    }
    #[test]
    fn the_readers_of_a_parked_member_find_it_by_its_transformation() {
        let mut party = party();
        let mut banjo = member(TransformationId::BANJO);
        banjo.entrance = 5;
        banjo.position = Vec3::new(1.0, 2.0, 3.0);
        banjo.rotation = Vec3::new(4.0, 5.0, 6.0);
        party.members = Some(vec![member(TransformationId::KAZOOIE), banjo]);
        assert_eq!(party.parked_entrance(TransformationId::BANJO), 5);
        assert_eq!(
            party.parked_position(TransformationId::BANJO),
            Vec3::new(1.0, 2.0, 3.0)
        );
        assert_eq!(
            party.parked_rotation(TransformationId::BANJO),
            Vec3::new(4.0, 5.0, 6.0)
        );
    }

    #[test]
    #[should_panic(expected = "parked_entrance: no parked member of that transformation")]
    fn parked_entrance_of_a_transformation_that_is_not_parked_panics() {
        party().parked_entrance(TransformationId::BANJO);
    }

    #[test]
    #[should_panic(expected = "parked_position: no parked member of that transformation")]
    fn parked_position_of_a_transformation_that_is_not_parked_panics() {
        party().parked_position(TransformationId::BANJO);
    }

    #[test]
    #[should_panic(expected = "parked_rotation: no parked member of that transformation")]
    fn parked_rotation_of_a_transformation_that_is_not_parked_panics() {
        party().parked_rotation(TransformationId::BANJO);
    }

    #[test]
    fn the_first_controlled_member_is_found_in_order() {
        let mut party = party();
        party.members = Some(vec![]);
        assert_eq!(party.controlled_member(), TransformationId::NONE);
        let mut second = member(TransformationId::KAZOOIE);
        second.controlled = 1;
        let mut third = member(TransformationId::BANJO);
        third.controlled = 0xFF;
        party.members = Some(vec![member(TransformationId::MUMBO), second, third]);
        assert_eq!(party.controlled_member(), TransformationId::KAZOOIE);
    }

    #[test]
    #[should_panic(expected = "controlled_member: the party holds no vector of members")]
    fn the_controlled_member_of_a_party_without_a_vector_panics() {
        party().controlled_member();
    }

    #[test]
    fn the_parked_pair_is_placed_only_while_split_up() {
        let mut party = party();
        party.left_yaw = 90.0;
        party.members = Some(vec![
            member(TransformationId::KAZOOIE),
            member(TransformationId::BANJO),
            member(TransformationId::MUMBO),
        ]);
        party.place_parked_pair();
        assert_eq!(
            party.members.as_ref().unwrap()[1],
            member(TransformationId::BANJO)
        );
        party.mode = PartyMode(2);
        party.place_parked_pair();
        let members = party.members.as_ref().unwrap();
        assert_eq!(members[0].position, party.kazooie_left_at);
        assert_eq!(members[1].position, party.banjo_left_at);
        assert_eq!(members[0].map, 7);
        assert_eq!(members[1].rotation, Vec3::new(0.0, 90.0, 0.0));
        assert_eq!(members[2], member(TransformationId::MUMBO));
        // Without a vector there is nothing to place.
        party.members = None;
        party.place_parked_pair();
    }

    #[test]
    fn the_swap_entries_without_actions_store_their_state() {
        let mut party = party();
        party.end_clockwork_kazooie();
        assert_eq!(party.swap, SwapState::ClockworkEnds);
        party.reset_swap();
        assert_eq!(party.swap, SwapState::Reset);
        party.restart_swap();
        assert_eq!(party.swap, SwapState::Idle);
        // A rejoin is only requested while swapping (the mode 3).
        party.request_rejoin();
        assert_eq!(party.swap, SwapState::Idle);
        party.mode = PartyMode::SWAPPING;
        party.request_rejoin();
        assert_eq!(party.swap, SwapState::RejoinRequested);
    }

    #[test]
    fn a_section_start_clears_the_flag() {
        let mut party = party();
        party.flags_reset = true;
        party.section_started();
        assert!(party.talk_allowed());
    }
}
