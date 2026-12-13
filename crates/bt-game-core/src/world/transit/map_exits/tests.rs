//! Unit tests of the map exits: a recording world, the order of the services and the decisions the
//! oracle's draws reach rarely.

use super::*;
use crate::actors::framework::props::NodeShape;
use crate::world::transit::Transit;
use bt_core::math::vec3::ShortVec3;

#[derive(Default)]
struct World {
    transit: Transit,
    log: Vec<String>,
    player: i32,
    form: u8,
    marker_player: i32,
    locked: bool,
    mode: u8,
    flags: Vec<u16>,
    level: u8,
    wanted_level: u8,
    replay: bool,
    pending: bool,
    map: u16,
    node: Option<NodeProp>,
}

impl TransitState for World {
    fn transit(&self) -> &Transit {
        &self.transit
    }
    fn transit_mut(&mut self) -> &mut Transit {
        &mut self.transit
    }
}

impl World {
    fn new() -> Self {
        Self {
            form: TransformationId::BANJO_KAZOOIE.0,
            ..Self::default()
        }
    }
    fn note(&mut self, text: String) {
        self.log.push(text);
    }
}

impl MapExitWorld for World {
    fn warp_locked(&mut self) -> bool {
        self.locked
    }
    fn remap_lagoon(&mut self, target: ExitTarget) -> ExitTarget {
        target
    }
    fn warp_from(&mut self, _node: Option<NodePropRef>, target: ExitTarget) {
        self.note(format!("warp {:#x} {}", target.map.0, target.exit));
    }
    fn chuffy_cab_exit(&mut self) -> Option<ExitTarget> {
        None
    }
    fn chuffy_wagon_exit(&mut self) -> Option<ExitTarget> {
        None
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(self.player)
    }
    fn transformation_of(&mut self, _player: PlayerSlot) -> TransformationId {
        TransformationId(self.form)
    }
    fn is_locked(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn input_frozen(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn is_busy(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn in_state_6f(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn in_class_e(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn state_lacks_trait_20000(&mut self, _player: PlayerSlot) -> bool {
        false
    }
    fn party_mode(&mut self) -> PartyMode {
        PartyMode(self.mode)
    }
    fn send_interrupt(&mut self, _player: PlayerSlot, interrupt: InterruptId) {
        self.note(format!("interrupt {:#x}", interrupt.0));
    }
    fn send_interrupt_with_words(
        &mut self,
        _player: PlayerSlot,
        interrupt: InterruptId,
        _first: i32,
        _second: i32,
    ) {
        self.note(format!("interrupt {:#x}", interrupt.0));
    }
    fn request_hurt_sound(&mut self, _player: PlayerSlot, sound: i32) -> bool {
        self.note(format!("remark {sound}"));
        false
    }
    fn has_transformation_in(&mut self, _player: PlayerSlot, _mask: TransformationMask) -> bool {
        false
    }
    fn ability_learned(&mut self, _ability: AbilityId) -> bool {
        false
    }
    fn next_position(&mut self, _player: PlayerSlot) -> Vec3 {
        Vec3::new(0.0, 0.0, 10.0)
    }
    fn velocity(&mut self, _player: PlayerSlot) -> Vec3 {
        Vec3::new(0.0, 0.0, 6.0)
    }
    fn frame_time(&mut self) -> f32 {
        0.5
    }
    fn move_to(&mut self, _player: PlayerSlot, target: &Vec3) {
        self.note(format!("move {} {} {}", target.x, target.y, target.z));
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag.0)
    }
    fn progress_counter(&mut self, _first: GameFlag, _bits: i32) -> i32 {
        0
    }
    fn replace_progress_flag(&mut self, _flag: GameFlag, _value: i32) -> bool {
        false
    }
    fn store_progress_flag(&mut self, _flag: GameFlag, _value: i32) {}
    fn clear_progress_flag(&mut self, flag: GameFlag) {
        self.note(format!("clear {:#x}", flag.0));
    }
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }
    fn current_level(&mut self) -> LevelId {
        LevelId(self.level)
    }
    fn map_level(&mut self, _map: MapId) -> LevelId {
        LevelId(self.wanted_level)
    }
    fn chance(&mut self, _probability: f32) -> bool {
        false
    }
    fn in_replay_mode(&mut self) -> bool {
        self.replay
    }
    fn in_multiplayer(&mut self) -> bool {
        false
    }
    fn warp_pending(&mut self) -> bool {
        self.pending
    }
    fn start_dialog_without_choice(&mut self, text: i32, argument: i32) {
        self.note(format!("dialog {text:#x} {argument:#x}"));
    }
    fn tannoy_remark(&mut self) {
        self.note("tannoy".to_string());
    }
    fn node_prop(&mut self, _node: NodePropRef) -> NodeProp {
        self.node.expect("a node")
    }
    fn marker_player(&mut self, _marker: MarkerId) -> PlayerSlot {
        PlayerSlot(self.marker_player)
    }
}

/// A condition the original has no test for: it passes.
const OPEN: ExitCondition = ExitCondition(99);

fn take(world: &mut World, condition: ExitCondition) -> i32 {
    use_map_exit(
        world,
        Some(NodePropRef(0)),
        MapId(0x123),
        4,
        condition,
        None,
    )
}

#[test]
fn the_open_exit_warps_and_the_locked_one_does_not() {
    let mut world = World::new();
    world.node = Some(NodeProp::default());
    assert_eq!(take(&mut world, OPEN), 1);
    assert_eq!(world.log, ["warp 0x123 4"]);
    let mut locked = World::new();
    locked.locked = true;
    assert_eq!(take(&mut locked, OPEN), 0);
    assert!(locked.log.is_empty());
}

#[test]
fn another_players_marker_stops_the_exit() {
    let mut world = World::new();
    world.marker_player = 2;
    let taken = use_map_exit(&mut world, None, MapId(1), 0, OPEN, Some(MarkerId(0)));
    assert_eq!(taken, 0);
    assert!(world.log.is_empty());
}

#[test]
fn swapping_kazooie_rejoins_instead_of_leaving() {
    let mut world = World::new();
    world.form = TransformationId::KAZOOIE.0;
    world.mode = PartyMode::SWAPPING.0;
    assert_eq!(take(&mut world, OPEN), 0);
    assert_eq!(world.log, ["interrupt 0x88"]);
}

#[test]
fn replay_pushes_the_player_back_and_a_pending_warp_does_not() {
    let mut world = World::new();
    world.node = Some(NodeProp::default());
    world.replay = true;
    assert_eq!(take(&mut world, OPEN), 0);
    assert_eq!(world.log.len(), 1);
    assert!(world.log[0].starts_with("move "));
    let mut pending = World::new();
    pending.node = Some(NodeProp::default());
    pending.pending = true;
    assert_eq!(take(&mut pending, OPEN), 0);
    assert!(pending.log.is_empty());
}

#[test]
fn the_level_check_refuses_a_different_level() {
    let mut world = World::new();
    world.node = Some(NodeProp::default());
    world.form = TransformationId::BANJO.0;
    world.level = 3;
    world.wanted_level = 4;
    // The refusal of the level check: the remark, then the push back.
    assert_eq!(take(&mut world, OPEN), 0);
    assert_eq!(world.log[0], "remark 0");
    assert!(world.log[1].starts_with("move "));
    // The same level passes, except the special one, which only Mumbo may leave.
    let mut same = World::new();
    same.node = Some(NodeProp::default());
    same.form = TransformationId::BANJO.0;
    same.level = SPECIAL_LEVEL.0;
    same.wanted_level = SPECIAL_LEVEL.0;
    assert_eq!(take(&mut same, OPEN), 0);
    same.log.clear();
    same.form = TransformationId::MUMBO.0;
    assert_eq!(take(&mut same, OPEN), 1);
}

#[test]
fn the_push_back_steps_back_to_the_edge_of_a_square() {
    let mut world = World::new();
    world.node = Some(NodeProp {
        position: ShortVec3::new(0, 0, 0),
        shape: NodeShape(8 << 7),
        ..NodeProp::default()
    });
    push_back(&mut world, PlayerSlot(0), Some(NodePropRef(0)));
    // The player is at z 10 moving 3 units back: the target 7 is inside the square of radius 8 and is
    // pushed out to its edge.
    assert_eq!(world.log, ["move 0 0 8"]);
    let mut none = World::new();
    push_back(&mut none, PlayerSlot(0), None);
    assert!(none.log.is_empty());
}

#[test]
fn push_out_moves_a_point_to_the_nearer_edge() {
    let centre = Vec3::new(0.0, 0.0, 0.0);
    let (point, moved) = push_out(Vec3::new(20.0, 0.0, 0.0), &centre, 10.0, false);
    assert!(moved);
    assert_eq!((point.x, point.z), (20.0, 10.0));
    let (point, moved) = push_out(Vec3::new(3.0, 0.0, 1.0), &centre, 10.0, false);
    assert!(moved);
    assert_eq!((point.x, point.z), (10.0, 1.0));
}

#[test]
#[should_panic(expected = "floating-point exception")]
fn a_point_on_the_centre_of_a_diamond_stops_the_console() {
    let centre = Vec3::new(5.0, 0.0, 5.0);
    push_out(centre, &centre, 10.0, true);
}

#[test]
fn the_dialog_callback_clears_the_flag_only_for_its_dialog() {
    let mut world = World::new();
    clear_flag_after_dialog(&mut world, 0, 0xDAB, 0);
    assert!(world.log.is_empty());
    clear_flag_after_dialog(&mut world, 0, 0xDAA, 0);
    assert_eq!(world.log, ["clear 0x6c9"]);
    exit_dialog(&mut world, 0x10FB, 0x22);
    assert_eq!(world.log[1], "dialog 0x10fb 0x22");
}

#[test]
fn the_progress_redirects_only_serve_banjo_kazooie() {
    let target = ExitTarget {
        map: MapId(9),
        exit: 5,
    };
    let mut world = World::new();
    world.map = SM_SPIRAL_MOUNTAIN.0;
    assert_eq!(redirect_by_progress(&mut world, target), Some(target));
    world.flags.push(KLUNGO_1_DEFEATED.0);
    assert_eq!(
        redirect_by_progress(&mut world, target),
        Some(ExitTarget {
            map: JV_JINJO_VILLAGE,
            exit: 3
        })
    );
    world.form = TransformationId::BANJO.0;
    assert_eq!(redirect_by_progress(&mut world, target), None);
    let mut quiz = World::new();
    quiz.map = CK_QUIZ.0;
    assert_eq!(
        redirect_by_progress(&mut quiz, target),
        Some(ExitTarget {
            map: MapId(9),
            exit: 1
        })
    );
}
