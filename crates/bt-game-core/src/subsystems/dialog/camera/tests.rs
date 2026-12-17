//! Unit tests of the dialog camera: a world that logs every call and answers from fields. The framing table is made
//! up for these tests (row `i` is `[i, 100 + i, 0, 1]`), it is not the ROM's.

use super::*;
use crate::subsystems::dialog::Dialog;

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Matches(i32, i32, i32),
    Enter(i32, i32, u32),
    Leave(bool),
    Owner,
    PodFlags(u32),
    Kind(PodCameraKind),
    Message(Message, i32, PodReply),
    Shot(i32, i32),
    Box(i32, [f32; 4]),
    Position(i32, Vec3),
    Rotation(i32, Vec3),
    Bounds(MarkerId),
    Pose(MarkerId),
    Send(MarkerId, Message, i32),
    MainPlayer,
    PlayerPosition(PlayerSlot),
    PlayerFacing(PlayerSlot),
    FormMask,
    Shoes,
    Medium,
    FirstPerson,
    Traits200,
    Snowball,
}

struct World {
    dialog: Dialog<World>,
    log: Vec<Call>,
    tables: DialogCameraTables,
    matches: bool,
    enters: bool,
    pod_owner: i32,
    message_answer: i32,
    actor_message_answer: i32,
    bounds: (u16, f32),
    mask: i32,
    shoes: bool,
    medium: i32,
    first_person: bool,
    traits_200: bool,
    snowball: f32,
    marker_id: i32,
}

impl World {
    fn new() -> World {
        let mut dialog = Dialog::default();
        dialog.conversation.exec.caller_portrait = 9;
        dialog.conversation.owner = Some(MarkerId(3));
        dialog.conversation.owner_id = 7;
        World {
            dialog,
            log: Vec::new(),
            tables: DialogCameraTables {
                framings: (0..21)
                    .map(|i| [i as f32, 100.0 + i as f32, 0.0, 1.0])
                    .collect(),
            },
            matches: false,
            enters: true,
            pod_owner: -1,
            message_answer: 0,
            actor_message_answer: 0,
            bounds: (10, 2.0),
            mask: 0,
            shoes: false,
            medium: 0,
            first_person: false,
            traits_200: false,
            snowball: 1.0,
            marker_id: 7,
        }
    }

    /// The framing of a form: row `row` of the made-up table, scaled.
    fn row(row: usize, scale: f32) -> [f32; 4] {
        [row as f32 * scale, (100.0 + row as f32) * scale, 0.0, scale]
    }
}

impl DialogState for World {
    fn dialog(&self) -> &Dialog<Self> {
        &self.dialog
    }
    fn dialog_mut(&mut self) -> &mut Dialog<Self> {
        &mut self.dialog
    }
}

impl MarkerQuery for World {
    fn marker_id(&self, marker: MarkerId) -> i32 {
        assert_eq!(marker, MarkerId(3));
        self.marker_id
    }
}

impl DialogCameraData for World {
    fn dialog_camera_tables(&self) -> &DialogCameraTables {
        &self.tables
    }
}

impl DialogCameraPod for World {
    fn dialog_shot_matches(&mut self, shot: i32, mode: i32, query: i32) -> bool {
        self.log.push(Call::Matches(shot, mode, query));
        self.matches
    }
    fn enter_pod(&mut self, target: i32, kind: i32, flags: u32) -> bool {
        self.log.push(Call::Enter(target, kind, flags));
        self.enters
    }
    fn leave_pod(&mut self, keep: bool) -> i32 {
        self.log.push(Call::Leave(keep));
        0
    }
    fn main_pod_owner(&mut self) -> i32 {
        self.log.push(Call::Owner);
        self.pod_owner
    }
    fn set_pod_flags(&mut self, flags: u32) {
        self.log.push(Call::PodFlags(flags));
    }
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind) {
        self.log.push(Call::Kind(kind));
    }
    fn message_pod_target(&mut self, message: Message, argument: i32, reply: PodReply) -> i32 {
        self.log.push(Call::Message(message, argument, reply));
        self.message_answer
    }
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32) {
        self.log.push(Call::Shot(shot, variant));
    }
    fn main_set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 4]) {
        self.log.push(Call::Box(participant, *bounds));
    }
    fn main_set_dialog_participant_position(&mut self, participant: i32, position: &Vec3) {
        self.log.push(Call::Position(participant, *position));
    }
    fn main_set_dialog_participant_rotation(&mut self, participant: i32, rotation: &Vec3) {
        self.log.push(Call::Rotation(participant, *rotation));
    }
}

const POSITION: Vec3 = Vec3 {
    x: 1.0,
    y: 2.0,
    z: 3.0,
};
const ROTATION: Vec3 = Vec3 {
    x: 4.0,
    y: 5.0,
    z: 6.0,
};
const PLAYER: PlayerSlot = PlayerSlot(0);

impl DialogCameraServices for World {
    fn dialog_actor_bounds(&mut self, marker: MarkerId) -> (u16, f32) {
        self.log.push(Call::Bounds(marker));
        self.bounds
    }
    fn dialog_actor_pose(&mut self, marker: MarkerId) -> (Vec3, Vec3) {
        self.log.push(Call::Pose(marker));
        (POSITION, ROTATION)
    }
    fn send_actor_message(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
        self.log.push(Call::Send(marker, message, argument));
        self.actor_message_answer
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.log.push(Call::MainPlayer);
        PLAYER
    }
    fn player_position(&mut self, player: PlayerSlot) -> Vec3 {
        self.log.push(Call::PlayerPosition(player));
        POSITION
    }
    fn player_facing(&mut self, player: PlayerSlot) -> Vec3 {
        self.log.push(Call::PlayerFacing(player));
        ROTATION
    }
    fn player_form_mask(&mut self, _: PlayerSlot) -> i32 {
        self.log.push(Call::FormMask);
        self.mask
    }
    fn player_wears_shoes(&mut self, _: PlayerSlot) -> bool {
        self.log.push(Call::Shoes);
        self.shoes
    }
    fn player_medium_class(&mut self, _: PlayerSlot) -> i32 {
        self.log.push(Call::Medium);
        self.medium
    }
    fn player_in_first_person_family(&mut self, _: PlayerSlot) -> bool {
        self.log.push(Call::FirstPerson);
        self.first_person
    }
    fn player_in_state_traits_200(&mut self, _: PlayerSlot) -> bool {
        self.log.push(Call::Traits200);
        self.traits_200
    }
    fn player_snowball_size(&mut self, _: PlayerSlot) -> f32 {
        self.log.push(Call::Snowball);
        self.snowball
    }
}

/// What a world of these tests does when the player's framing is asked, with the framing of a row.
fn framing_of(world: &mut World) -> [f32; 4] {
    framing_for_player(world, PLAYER)
}

#[test]
fn a_shot_code_splits_by_its_range() {
    let shot = |code: i32| ShotCode(code).decode();
    assert_eq!(
        shot(-5),
        Shot {
            shot: -5,
            variant: 0
        }
    );
    assert_eq!(
        shot(0),
        Shot {
            shot: 0,
            variant: 0
        }
    );
    assert_eq!(
        shot(49),
        Shot {
            shot: 49,
            variant: 0
        }
    );
    assert_eq!(
        shot(50),
        Shot {
            shot: 0,
            variant: 0x32
        }
    );
    assert_eq!(
        shot(99),
        Shot {
            shot: 49,
            variant: 0x32
        }
    );
    assert_eq!(
        shot(100),
        Shot {
            shot: 0,
            variant: 1
        }
    );
    assert_eq!(
        shot(163),
        Shot {
            shot: 63,
            variant: 1
        }
    );
}

#[test]
fn the_camera_takes_what_the_pod_does_not_match() {
    let mut world = World::new();
    let shot = Shot {
        shot: 3,
        variant: 0x32,
    };
    assert!(dialog_camera_takes(&mut world, shot));
    world.matches = true;
    assert!(!dialog_camera_takes(&mut world, shot));
    assert_eq!(world.log[0], Call::Matches(3, 0x32, 0));
}

#[test]
fn leaving_for_a_mode_other_than_0x58_does_nothing() {
    let mut world = World::new();
    assert_eq!(leave_for_mode(&mut world, 0x57, ShotCode(5)), 0);
    assert!(world.log.is_empty());
}

#[test]
fn leaving_for_the_mode_0x58_leaves_the_pod_only_for_a_shot_it_matches() {
    let mut world = World::new();
    assert_eq!(leave_for_mode(&mut world, 0x58, ShotCode(60)), 3);
    assert_eq!(world.log, [Call::Matches(10, 0x32, 0)]);
    world.log.clear();
    world.matches = true;
    assert_eq!(leave_for_mode(&mut world, 0x58, ShotCode(105)), 4);
    assert_eq!(world.log, [Call::Matches(5, 1, 0), Call::Leave(false)]);
}

#[test]
fn the_refresh_does_nothing_without_a_pod_or_for_the_pod_of_owner_one() {
    for owner in [-1, 1] {
        let mut world = World::new();
        world.pod_owner = owner;
        refresh_dialog_camera(&mut world);
        assert_eq!(world.log, [Call::Owner]);
    }
}

#[test]
fn the_refresh_sets_the_shot_of_the_owner_six_and_asks_the_others_target() {
    let mut world = World::new();
    world.pod_owner = 6;
    refresh_dialog_camera(&mut world);
    assert_eq!(world.log, [Call::Owner, Call::Shot(0, 0x64)]);
    world.log.clear();
    world.pod_owner = 2;
    refresh_dialog_camera(&mut world);
    assert_eq!(
        world.log,
        [
            Call::Owner,
            Call::Message(
                Message::DIALOG_FRAME_SHOT,
                0x10000,
                PodReply::Marker(MarkerId(3))
            )
        ]
    );
    world.log.clear();
    world.dialog.conversation.owner = None;
    refresh_dialog_camera(&mut world);
    assert_eq!(
        world.log[1],
        Call::Message(Message::DIALOG_FRAME_SHOT, 0x10000, PodReply::None)
    );
}

#[test]
fn the_radius_frames_the_box_of_participant_zero() {
    let mut world = World::new();
    frame_by_radius(&mut world, MarkerId(3));
    assert_eq!(
        world.log,
        [
            Call::Bounds(MarkerId(3)),
            Call::Box(0, [20.0, 20.0, 20.0, 10.0])
        ]
    );
}

#[test]
fn an_actor_that_aims_the_camera_itself_is_not_framed() {
    let mut world = World::new();
    world.actor_message_answer = 1;
    frame_actor(&mut world, MarkerId(3));
    assert_eq!(
        world.log,
        [Call::Send(MarkerId(3), Message::DIALOG_AIM_YOURSELF, 0)]
    );
    for answer in [0, -1] {
        let mut world = World::new();
        world.actor_message_answer = answer;
        frame_actor(&mut world, MarkerId(3));
        assert_eq!(world.log.len(), 3, "the answer {answer} frames the actor");
    }
}

#[test]
fn the_shot_setters_pass_scaled_values_and_vectors_to_participant_zero() {
    let mut world = World::new();
    set_shot_scaled(&mut world, &[1.0, 2.0, 3.0, 4.0], 0.5);
    set_shot_position(&mut world, &POSITION);
    set_shot_direction(&mut world, &ROTATION);
    assert_eq!(
        world.log,
        [
            Call::Box(0, [0.5, 1.0, 1.5, 2.0]),
            Call::Position(0, POSITION),
            Call::Rotation(0, ROTATION)
        ]
    );
}

#[test]
fn aiming_at_an_actor_places_it_and_then_frames_it() {
    let mut world = World::new();
    aim_at(&mut world, MarkerId(3));
    assert_eq!(
        world.log,
        [
            Call::Pose(MarkerId(3)),
            Call::Position(0, POSITION),
            Call::Rotation(0, ROTATION),
            Call::Send(MarkerId(3), Message::DIALOG_AIM_YOURSELF, 0),
            Call::Bounds(MarkerId(3)),
            Call::Box(0, [20.0, 20.0, 20.0, 10.0]),
        ]
    );
}

#[test]
fn every_form_has_its_row() {
    let rows: [(i32, usize); 15] = [
        (0x80, 2),
        (0x8000, 3),
        (0x4000, 4),
        (0x1000, 6),
        (0x40, 9),
        (0x20, 0xA),
        (0x100, 0xB),
        (0x20000, 0xD),
        (0x800, 0xE),
        (0x10000, 0xF),
        (0x2000, 0x13),
        (0x40000, 0x14),
        (0x7, 0),
        (0, 0),
        (-1, 0),
    ];
    for (mask, row) in rows {
        let mut world = World::new();
        world.mask = mask;
        assert_eq!(
            framing_of(&mut world),
            World::row(row, 1.0),
            "mask {mask:#x}"
        );
        assert_eq!(world.log, [Call::FormMask], "mask {mask:#x}");
    }
}

#[test]
fn the_form_one_wears_shoes_or_walks_by_its_medium() {
    let mut world = World::new();
    world.mask = 1;
    world.shoes = true;
    assert_eq!(framing_of(&mut world), World::row(0x10, 1.0));
    assert_eq!(world.log, [Call::FormMask, Call::Shoes]);
    for (mask, medium, first_person, row) in [
        (1, 0, false, 1),
        (1, 0, true, 0xC),
        (1, 1, false, 7),
        (1, 2, false, 8),
        (0x200, 0, false, 1),
        (0x200, 0, true, 0xC),
        (0x200, 1, true, 7),
        (0x200, 2, true, 8),
    ] {
        let mut world = World::new();
        world.mask = mask;
        world.medium = medium;
        world.first_person = first_person;
        assert_eq!(
            framing_of(&mut world),
            World::row(row, 1.0),
            "{mask:#x} {medium}"
        );
    }
    let mut world = World::new();
    world.mask = 0x200;
    framing_of(&mut world);
    assert_eq!(
        world.log,
        [Call::FormMask, Call::Medium, Call::FirstPerson],
        "no shoes test for 0x200"
    );
}

#[test]
fn the_form_0x400_asks_for_the_trait() {
    for (traits, row) in [(false, 5), (true, 0x11)] {
        let mut world = World::new();
        world.mask = 0x400;
        world.traits_200 = traits;
        assert_eq!(framing_of(&mut world), World::row(row, 1.0));
        assert_eq!(world.log, [Call::FormMask, Call::Traits200]);
    }
}

#[test]
fn the_snowball_form_scales_its_row() {
    let mut world = World::new();
    world.mask = 2;
    world.snowball = 0.5;
    assert_eq!(framing_of(&mut world), World::row(0x12, 0.5));
    assert_eq!(world.log, [Call::FormMask, Call::Snowball]);
}

#[test]
#[should_panic(expected = "dialog framing with an undefined row")]
fn a_medium_class_beyond_two_has_no_row() {
    let mut world = World::new();
    world.mask = 1;
    world.medium = 3;
    framing_of(&mut world);
}

#[test]
#[should_panic(expected = "dialog framing beside the table")]
fn a_table_without_the_row_panics() {
    let mut world = World::new();
    world.mask = 0x40000;
    world.tables.framings.truncate(0x14);
    framing_of(&mut world);
}

#[test]
fn the_players_place_and_framing_are_participant_one() {
    let mut world = World::new();
    world.mask = 0x80;
    place_at_player(&mut world);
    assert_eq!(
        world.log,
        [
            Call::MainPlayer,
            Call::PlayerPosition(PLAYER),
            Call::PlayerFacing(PLAYER),
            Call::Position(1, POSITION),
            Call::Rotation(1, ROTATION),
            Call::MainPlayer,
            Call::FormMask,
            Call::Box(1, World::row(2, 1.0)),
        ]
    );
}

#[test]
fn the_dialog_pod_gets_its_camera_only_when_it_entered() {
    let mut world = World::new();
    assert!(enter_dialog_pod(&mut world, 0x30));
    assert_eq!(
        world.log,
        [Call::Enter(0, 6, 0x30), Call::Kind(PodCameraKind::DIALOG)]
    );
    world.log.clear();
    world.enters = false;
    assert!(!enter_dialog_pod(&mut world, 0x30));
    assert_eq!(world.log, [Call::Enter(0, 6, 0x30)]);
}

#[test]
fn a_shot_aims_at_both_and_flags_the_pod_for_shot_seven_only() {
    let mut world = World::new();
    show_shot(
        &mut world,
        Some(MarkerId(3)),
        Shot {
            shot: 7,
            variant: 1,
        },
    );
    let calls = world.log.len();
    assert_eq!(
        world.log[calls - 2..],
        [Call::PodFlags(0x200), Call::Shot(7, 1)]
    );
    let mut world = World::new();
    show_shot(
        &mut world,
        Some(MarkerId(3)),
        Shot {
            shot: 6,
            variant: 0,
        },
    );
    assert_eq!(world.log.last(), Some(&Call::Shot(6, 0)));
    assert!(
        !world
            .log
            .iter()
            .any(|call| matches!(call, Call::PodFlags(_)))
    );
}

#[test]
#[should_panic(expected = "dialog camera without a speaker")]
fn a_shot_without_an_actor_panics() {
    let mut world = World::new();
    show_shot(&mut world, None, Shot::default());
}

fn shown(world: &World) -> bool {
    world.log.iter().any(|call| matches!(call, Call::Shot(..)))
}

#[test]
fn a_conversation_without_a_caller_portrait_keeps_its_shot() {
    let mut world = World::new();
    world.dialog.conversation.exec.caller_portrait = 0;
    switch_dialog_shot(&mut world, ShotCode(5), 0);
    assert!(world.log.is_empty());
}

#[test]
fn an_owner_that_is_there_enters_the_pod_when_there_is_none_and_shows_the_shot() {
    let mut world = World::new();
    switch_dialog_shot(&mut world, ShotCode(105), 0x44);
    assert_eq!(
        world.log[..3],
        [
            Call::Owner,
            Call::Enter(0, 6, 0x44),
            Call::Kind(PodCameraKind::DIALOG)
        ]
    );
    assert_eq!(world.log.last(), Some(&Call::Shot(5, 1)));
}

#[test]
fn an_owner_that_is_there_shows_the_shot_in_the_dialog_mode_without_entering() {
    let mut world = World::new();
    world.pod_owner = 6;
    switch_dialog_shot(&mut world, ShotCode(5), 0x44);
    assert_eq!(world.log[0], Call::Owner);
    assert!(!world.log.iter().any(|call| matches!(call, Call::Enter(..))));
    assert_eq!(world.log.last(), Some(&Call::Shot(5, 0)));
}

#[test]
fn another_mode_asks_the_target_and_shows_only_for_the_answer_two() {
    for (answer, shows) in [(0, false), (1, false), (2, true), (3, false), (-1, false)] {
        let mut world = World::new();
        world.pod_owner = 2;
        world.message_answer = answer;
        switch_dialog_shot(&mut world, ShotCode(55), 0);
        assert_eq!(
            world.log[1],
            Call::Message(
                Message::DIALOG_FRAME_SHOT,
                (0x32 << 16) | 5,
                PodReply::Marker(MarkerId(3))
            )
        );
        assert_eq!(shown(&world), shows, "the answer {answer}");
    }
}

#[test]
fn the_asked_word_carries_the_shot_in_the_low_half_and_the_variant_above() {
    let mut world = World::new();
    world.pod_owner = 2;
    switch_dialog_shot(&mut world, ShotCode(100 + 9), 0);
    assert_eq!(
        world.log[1],
        Call::Message(
            Message::DIALOG_FRAME_SHOT,
            (1 << 16) | 9,
            PodReply::Marker(MarkerId(3))
        )
    );
}

#[test]
fn an_owner_that_is_gone_shows_the_shot_only_in_the_dialog_mode() {
    for (id, pod_owner, shows) in [(5, 6, true), (5, 2, false), (5, -1, false), (-1, 6, true)] {
        let mut world = World::new();
        world.dialog.conversation.owner_id = id;
        world.pod_owner = pod_owner;
        switch_dialog_shot(&mut world, ShotCode(5), 0);
        assert_eq!(world.log[0], Call::Owner, "id {id}");
        assert_eq!(shown(&world), shows, "id {id} owner {pod_owner}");
    }
}

#[test]
fn an_owner_whose_marker_changed_is_gone() {
    let mut world = World::new();
    world.marker_id = 8;
    world.pod_owner = 6;
    switch_dialog_shot(&mut world, ShotCode(5), 0);
    assert!(shown(&world));
    assert!(
        !world
            .log
            .iter()
            .any(|call| matches!(call, Call::Message(..)))
    );
}

#[test]
#[should_panic(expected = "dialog camera owner is missing")]
fn a_missing_owner_with_an_id_panics() {
    let mut world = World::new();
    world.dialog.conversation.owner = None;
    switch_dialog_shot(&mut world, ShotCode(5), 0);
}

#[test]
#[should_panic(expected = "dialog camera without a speaker")]
fn a_missing_owner_with_no_id_shows_nothing_but_panics_where_the_original_reads_address_zero() {
    let mut world = World::new();
    world.dialog.conversation.owner = None;
    world.dialog.conversation.owner_id = -1;
    world.pod_owner = 6;
    switch_dialog_shot(&mut world, ShotCode(5), 0);
}

#[test]
fn a_marker_has_the_id_it_reports_but_never_minus_one() {
    let mut world = World::new();
    assert!(marker_has_id(&mut world, MarkerId(3), 7));
    assert!(!marker_has_id(&mut world, MarkerId(3), 8));
    world.marker_id = -1;
    assert!(!marker_has_id(&mut world, MarkerId(3), -1));
}

#[test]
fn the_asked_word_ors_the_variant_into_a_shot_that_reaches_its_bits() {
    let mut world = World::new();
    world.pod_owner = 2;
    switch_dialog_shot(&mut world, ShotCode(0x10000 + 100), 0);
    assert_eq!(
        world.log[1],
        Call::Message(
            Message::DIALOG_FRAME_SHOT,
            0x10000,
            PodReply::Marker(MarkerId(3))
        )
    );
}

#[test]
fn a_missing_owner_without_an_id_does_not_ask_the_pod_target() {
    let mut world = World::new();
    world.dialog.conversation.owner = None;
    world.dialog.conversation.owner_id = -1;
    world.pod_owner = 2;
    switch_dialog_shot(&mut world, ShotCode(5), 0);
    assert_eq!(world.log, [Call::Owner]);
}
