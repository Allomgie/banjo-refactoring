//! Map trigger volumes and their handlers.
//!
//! **Wave 4b's step K0-D declares this module's shared items.** What is declared
//! here: the state [`Triggers`] (S5) with the state trait [`TriggerState`] (F1),
//! the trigger kinds [`TriggerKind`] and the table row [`TriggerMarkerRow`], and
//! the service trait [`TriggerWorld`] (F24 and the methods `g1/triggers.md`
//! adds). The functions of the TUs `core2/1EA78C0.c` and `core2/1EAEB40.c` and the
//! two handler enums (`EnterTriggerHandler`, `TouchTriggerHandler`, R-hook)
//! come with the unit `g1/triggers.md`, which is this one file.
//!
//! Original globals: `D_8012B020` is [`Triggers::kinds_present`], `D_8011AA10`
//! is [`Triggers::marker_kinds`] (ROM content, loaded by `bt_game`). The player
//! control zone's tables ([`Triggers::zone_tables`]) are 4d's: provisional until
//! it ports them.
//!
//! **Step `rest_triggers` ports the ten functions of the two TUs** (decomp
//! `dd255b2`):
//!
//! | Original | Port |
//! |---|---|
//! | `func_800CDFD0` | [`touch_triggers`] (with the private `trigger_holds`) |
//! | `func_800CE1A8` | [`in_diamond`] |
//! | `func_800CE21C` | [`Triggers::trigger_kind_of`] |
//! | `func_800CE2DC`, `func_800CE308` | [`Triggers::init_kinds`], [`collect_trigger_kinds`] |
//! | `func_800D5318` | [`dispatch_trigger`] |
//! | `func_800D5300`, `func_800D530C` | the variants [`EnterTriggerHandler::Nothing`] and [`TouchTriggerHandler::Nothing`] |
//! | `func_800D5424`, `func_800D542C` | [`camera_path_of_selector`], [`camera_path_node_id`] |
//!
//! The two tables of 80 function pointers (`D_8011B680`, `D_8011B7C0`) are the
//! conversions [`EnterTriggerHandler::of`] and [`TouchTriggerHandler::of`] and
//! the two `match`es [`run_enter_trigger`] and [`run_touch_trigger`] (R-hook).
//! Original globals: `D_801259B0` (the square root of two, a float literal of
//! the code; R-1.10a: [`core::f32::consts::SQRT_2`]) is a constant of
//! [`in_diamond`]; `D_8012B430` to `D_8012B432` are `subsystems::dialog`'s.
//!
//! Equivalence decisions:
//!
//! - **\[E\] A node's area.** A trigger node holds a marker when the marker's
//!   height lies strictly inside the node's height span and its position lies
//!   strictly inside the node's square, or inside its diamond ([`in_diamond`]:
//!   one diagonal's sum test is inclusive, the other's strict). The marker's
//!   position is the position of its prop, in whole units.
//! - **\[E\] The walk reads the world at every step.** The list of cubes is
//!   `world::spatial`'s state and is read by index, the node through its
//!   reference: a handler that takes the world may ask for the neighbourhood
//!   again (which refills the list) or move nodes. The node range and the
//!   count of plain nodes of a cube are read once per cube, as the original
//!   reads its end pointer.
//! - **\[E\] The stamp.** An enter trigger's parameter word is the frame of
//!   its last touch; the handler runs unless the stamp plus one (32-bit
//!   wrapping) is this frame, and the stamp is set to this frame either way,
//!   after the handler.
//! - **\[E\] The map exit's map** is the node's id plus 0xA0, kept in the map
//!   type's 16 bits (the original passes the sum as an `int` to a callee that
//!   stores it in a halfword); the exit is the parameter's low 23 bits and the
//!   condition the node's byte +0x0B.
//! - **\[E\] The marker's trigger kind.** The table `D_8011AA10` holds
//!   halfwords; the port's [`TriggerKind`] is a byte, and a row beyond 255
//!   stops the port ("the marker table names a trigger kind above 255"); the
//!   rows of the game are 0 to 6.
//! - **\[E\] `init_kinds`** makes sure the set's one word of bits exists: the
//!   original's buffer is a static of two words, the port's default state has
//!   none.
//!
//! Narrowed domains and bugs of the original (each with a message and a
//! DEVIATIONS row, Q-4b1-6 and Q-4b1-13):
//!
//! - a trigger kind of 32 or more (a node's byte in
//!   [`collect_trigger_kinds`], the marker table's column in
//!   [`touch_triggers`]) lies beside the set's one word of bits: the port
//!   stops with "triggers: a trigger kind of 32 or more lies beside the
//!   map's set of kinds";
//! - a selector without a function (80 and above in either table, 78 and 79
//!   in the touch table) is a jump to an address the table does not hold: the
//!   port stops with "triggers: an enter trigger's selector names no handler"
//!   or "triggers: a touch trigger's selector names no handler". The plain
//!   `Nothing` entries are real functions and do nothing.

pub mod player_control_zone;

use crate::actors::framework::markers::{MarkerId, prop_position};
use crate::actors::framework::props::PropRange;
use crate::actors::framework::props::{NodeKind, NodeProp, NodePropRef};
use crate::actors::framework::world::{
    ActorWorld, CubeRef, EngineWorld, GridWorld, MinigameWorld, PlayerWorld,
};
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::cheats::CheatWorld;
use crate::world::manager::MapId;
use crate::world::spatial::grid::GridLayout;
use crate::world::transit::TransitWorld;
use bt_core::collections::BitFieldBuffer;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, ShortVec3, short_to_int};
use core::f32::consts::SQRT_2;

/// T1 \[fixed\]. A kind of trigger: the byte of a trigger node, the second
/// column of the marker table, a bit of the map's set. \[O2\]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TriggerKind(pub u8);

/// T2 \[fixed\]. A row of `D_8011AA10` (ROM content): markers of a kind set off triggers of a kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerMarkerRow {
    pub marker_kind: u16,
    pub trigger_kind: u16,
}

/// R-4.11: the map's set has one word of bits; the table has seven rows.
pub const TRIGGER_KIND_COUNT: i32 = 7;

/// The tables of the player control zone: two points and three sound scripts
/// (4d L8 `player_control_zone`; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (R-leaf, P4-04: Q-4dL8-15): the owner is 4d's leaf.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoneTables {}

/// S5 \[fixed, 4b\]. The state of `world::triggers`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Triggers {
    /// `D_8012B020`: the trigger kinds the map has (the bit count and one word of bits).
    pub kinds_present: BitFieldBuffer,
    /// `D_8011AA10` (ROM content, seven rows; loaded at start-up by `bt_game`).
    pub marker_kinds: Vec<TriggerMarkerRow>,
    /// NEW \[P4-04: Q-4dL8-15; R-1.10, filled by the loader\]: L8's player
    /// control zone's tables (the two points, the three sound scripts).
    pub zone_tables: ZoneTables,
}

/// F1 \[fixed, 4b\]. The state trait.
pub trait TriggerState {
    fn triggers(&self) -> &Triggers;
    fn triggers_mut(&mut self) -> &mut Triggers;
}

/// Up-calls into `world::triggers` (4b's F24 with the methods the plans add
/// by R-up and R-leaf): the touch of a marker, the set-up of the map's
/// trigger kinds and the camera's spline queries.
pub trait TriggerWorld {
    /// Lets a marker that has moved set off the triggers it touches. The
    /// original's `func_800CDFD0`.
    fn touch_triggers(&mut self, marker: MarkerId);
    /// `func_800CE2DC`, `func_800CE308` (the leaf `cube_grid` calls them).
    fn init_trigger_kinds(&mut self);
    fn collect_trigger_kinds(&mut self);
    /// `func_800D5424`, `func_800D542C` (the camera's spline mode calls them).
    fn camera_path_of_selector(&mut self, selector: i32) -> i32;
    fn camera_path_node_id(&mut self, path: i32) -> i32;
}

// ---------------------------------------------------------------- the handlers (T3, T4)

/// T3 \[fixed, R-hook\]. What a trigger does on entering (the table
/// `D_8011B680`, 80 entries): the functions the table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnterTriggerHandler {
    /// `func_800D5300`: empty.
    #[doc(alias = "func_800D5300")]
    Nothing,
    /// `_gcgoto_entrypoint_9`: [`goto::warp_to_code_chamber`](crate::world::transit::goto::warp_to_code_chamber).
    #[doc(alias = "_gcgoto_entrypoint_9")]
    WarpToCodeChamber,
    /// `_gcgoto_entrypoint_10`: [`goto::warp_to_jade_snake_grove`](crate::world::transit::goto::warp_to_jade_snake_grove).
    #[doc(alias = "_gcgoto_entrypoint_10")]
    WarpToJadeSnakeGrove,
    /// `_gcgoto_entrypoint_11`: [`goto::warp_from_temple`](crate::world::transit::goto::warp_from_temple).
    #[doc(alias = "_gcgoto_entrypoint_11")]
    WarpFromTemple,
    /// `_gcgoto_entrypoint_7`: [`goto::empty_warp_trigger`](crate::world::transit::goto::empty_warp_trigger) (empty in the game, but an entry point of the leaf).
    #[doc(alias = "_gcgoto_entrypoint_7")]
    EmptyWarp,
    /// `_chcoderoombits_entrypoint_1`.
    #[doc(alias = "_chcoderoombits_entrypoint_1")]
    CodeChamberHit,
    /// `_chpotogoldgame_entrypoint_2`.
    #[doc(alias = "_chpotogoldgame_entrypoint_2")]
    PotOGoldLamp,
    /// `_chprisonbits_entrypoint_5`.
    #[doc(alias = "_chprisonbits_entrypoint_5")]
    PrisonDialog,
}

/// The number of entries of the enter table (`D_8011B680`).
const ENTER_TABLE_LEN: u16 = 80;

impl EnterTriggerHandler {
    /// F8a \[fixed form; R-hook\]. The handler of a selector: the conversion
    /// of the table `D_8011B680`. `None` beyond the table's 80 entries.
    #[doc(alias = "D_8011B680")]
    pub fn of(selector: u16) -> Option<Self> {
        match selector {
            2 => Some(Self::WarpToCodeChamber),
            3 => Some(Self::WarpToJadeSnakeGrove),
            4 => Some(Self::WarpFromTemple),
            8 => Some(Self::CodeChamberHit),
            23 => Some(Self::PotOGoldLamp),
            28 => Some(Self::PrisonDialog),
            29 => Some(Self::EmptyWarp),
            0..ENTER_TABLE_LEN => Some(Self::Nothing),
            _ => None,
        }
    }
}

/// T4 \[fixed, R-hook\]. What a trigger does while touched (`D_8011B7C0`, 80 entries, the last two empty).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchTriggerHandler {
    /// `func_800D530C`: empty.
    #[doc(alias = "func_800D530C")]
    Nothing,
    /// `func_800A5598`.
    #[doc(alias = "func_800A5598")]
    LeaveCameraPath,
    /// `func_800A5550`.
    #[doc(alias = "func_800A5550")]
    EnterCameraPath,
    /// `func_80090038`.
    #[doc(alias = "func_80090038")]
    InterruptPlayer,
}

/// The number of entries of the touch table (`D_8011B7C0`) that hold a
/// function; the table's last two entries are NULL.
const TOUCH_TABLE_FUNCTIONS: u16 = 78;

impl TouchTriggerHandler {
    /// F8b \[fixed form; R-hook\]. The handler of a selector: the conversion
    /// of the table `D_8011B7C0`. `None` for the two entries without a
    /// function (78 and 79) and beyond the table.
    #[doc(alias = "D_8011B7C0")]
    pub fn of(selector: u16) -> Option<Self> {
        match selector {
            22..=41 => Some(Self::LeaveCameraPath),
            42 => Some(Self::EnterCameraPath),
            43 => Some(Self::InterruptPlayer),
            0..TOUCH_TABLE_FUNCTIONS => Some(Self::Nothing),
            _ => None,
        }
    }
}

/// 4a group 2's `NodeKind`: the three kinds the dispatch decides on (R-bit:
/// named by their reader; additions to 4a's type, Q-4b1-12).
pub trait TriggerNodeKinds {
    /// 3: a trigger that fires when a marker enters it (not while the marker was in it the frame before).
    const ENTER_TRIGGER: NodeKind = NodeKind(3);
    /// 4: a trigger that fires in every frame a marker is in it.
    const TOUCH_TRIGGER: NodeKind = NodeKind(4);
    /// 5: a map exit.
    const MAP_EXIT: NodeKind = NodeKind(5);
}
impl TriggerNodeKinds for NodeKind {}

/// An addition to 4a group 2's `NodeProp` (R-bit): bit 7 of the links word.
pub trait TriggerNodeShape {
    /// The trigger's area is a square stood on a corner.
    fn is_diamond(&self) -> bool;
}
impl TriggerNodeShape for NodeProp {
    fn is_diamond(&self) -> bool {
        self.links.0 & DIAMOND_BIT != 0
    }
}

/// Bit 7 of a node's links word (the sign bit of its byte +0x13).
const DIAMOND_BIT: u32 = 1 << 7;

// ---------------------------------------------------------------- the state's functions

/// The number of words of bits the map's set has (the original's buffer is
/// the bit count and one word of bits).
const KIND_WORDS: usize = 1;

/// The size of the original's static buffer `D_8012B020` in words, the count
/// included (the length `func_800CE2DC` hands to the buffer's `reinit`).
const KIND_BUFFER_WORDS: i32 = 2;

/// The kinds the set holds are the bits of its one word.
const KIND_BITS: u8 = 32;

/// The largest trigger kind the marker table can name here: [`TriggerKind`] is a byte.
const MAX_TABLE_KIND: u16 = 255;

impl Triggers {
    /// F5 \[fixed; O4\]. The trigger kind the markers of a kind set off:
    /// the first of the table's seven rows with the marker kind; `None`
    /// without one.
    ///
    /// # Panics
    ///
    /// If the row names a kind above 255 ([`TriggerKind`] is a byte; the
    /// rows of the game are 0 to 6).
    #[doc(alias = "func_800CE21C")]
    pub fn trigger_kind_of(&self, marker_kind: i32) -> Option<TriggerKind> {
        let row = self
            .marker_kinds
            .iter()
            .take(TRIGGER_KIND_COUNT as usize)
            .find(|row| i32::from(row.marker_kind) == marker_kind)?;
        assert!(
            row.trigger_kind <= MAX_TABLE_KIND,
            "triggers: the marker table names a trigger kind above 255"
        );
        Some(TriggerKind(row.trigger_kind as u8))
    }

    /// F6 \[fixed\]. Sets the map's set up: seven bits, cleared.
    #[doc(alias = "func_800CE2DC")]
    pub fn init_kinds(&mut self) {
        // The original's buffer is a static: its word of bits always exists.
        self.kinds_present.words.resize(KIND_WORDS, 0);
        self.kinds_present
            .reinit(TRIGGER_KIND_COUNT, KIND_BUFFER_WORDS);
    }

    /// Whether the map has a trigger of a kind (`func_800DAB54` on the set).
    ///
    /// # Panics
    ///
    /// For a kind of 32 or more, which lies beside the set's word of bits.
    pub fn has_kind(&self, kind: TriggerKind) -> bool {
        assert!(
            kind.0 < KIND_BITS,
            "triggers: a trigger kind of 32 or more lies beside the map's set of kinds"
        );
        self.kinds_present.get_bit(i32::from(kind.0))
    }

    /// Notes that the map has a trigger of a kind (`func_800DAAF8` on the set).
    ///
    /// # Panics
    ///
    /// For a kind of 32 or more, which lies beside the set's word of bits.
    fn note_kind(&mut self, kind: TriggerKind) {
        assert!(
            kind.0 < KIND_BITS,
            "triggers: a trigger kind of 32 or more lies beside the map's set of kinds"
        );
        self.kinds_present.set_bit(i32::from(kind.0), true);
    }
}

/// F7 \[fixed\]. Makes the map's set anew: cleared, then every cube with
/// plain nodes gives the trigger byte of each of its nodes that does not pass on.
///
/// # Panics
///
/// For a trigger byte of 32 or more (see [`Triggers::has_kind`]).
#[doc(alias = "func_800CE308")]
pub fn collect_trigger_kinds<W: TriggerState + TriggerGrid + ActorWorld>(world: &mut W) {
    world.triggers_mut().kinds_present.fill(false);
    let cube_count = world.grid_layout().cube_count;
    for id in 0..cube_count {
        let cube = CubeRef(id);
        if *world.plain_node_count_mut(cube) == 0 {
            continue;
        }
        let range = world.node_range(cube);
        let nodes = world.framework().props.nodes_in_range(range);
        for node in nodes {
            let node = world.framework().props.node(node);
            if !node.shape.passes_on() {
                world.triggers_mut().note_kind(TriggerKind(node.trigger()));
            }
        }
    }
}

// ---------------------------------------------------------------- the walk and the dispatch

/// What the walk and the dispatch reach: the module's state, the framework's
/// markers and nodes, the frame counter ([`TriggerClock`]), the cube grid
/// ([`TriggerGrid`]) and the handlers' callees ([`TriggerCallees`]). The
/// game's world satisfies every part through its service traits.
pub trait TriggerDispatch:
    TriggerState + ActorWorld + TriggerClock + TriggerGrid + TriggerCallees
{
}

impl<W> TriggerDispatch for W where
    W: TriggerState + ActorWorld + TriggerClock + TriggerGrid + TriggerCallees
{
}

/// The frame counter ([`EngineWorld::frame_counter`], `func_8001211C`): a query
/// trait only this unit uses, so that a test world need not stub the engine.
pub trait TriggerClock {
    /// The frames counted so far.
    fn frames(&self) -> i32;
}

impl<W: EngineWorld> TriggerClock for W {
    fn frames(&self) -> i32 {
        self.frame_counter().frames()
    }
}

/// The callees of the two handler tables and of the map exit (R-reach: a
/// query trait only this unit uses; every method is the service method of the
/// trait named in its doc, and every world that has those traits is one).
pub trait TriggerCallees {
    /// [`TransitWorld::use_map_exit`].
    fn use_map_exit(
        &mut self,
        node: NodePropRef,
        map: MapId,
        exit: i32,
        condition: i32,
        marker: MarkerId,
    ) -> i32;
    /// [`TransitWorld::warp_to_code_chamber`].
    fn warp_to_code_chamber(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`TransitWorld::warp_to_jade_snake_grove`].
    fn warp_to_jade_snake_grove(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`TransitWorld::warp_from_temple`].
    fn warp_from_temple(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`TransitWorld::empty_warp_trigger`].
    fn empty_warp_trigger(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`CameraWorld::enter_camera_path`].
    fn enter_camera_path(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`CameraWorld::leave_camera_path`].
    fn leave_camera_path(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`CheatWorld::code_chamber_hit`].
    fn code_chamber_hit(&mut self, hit: MarkerId);
    /// [`MinigameWorld::pot_o_gold_lamp_touched`].
    fn pot_o_gold_lamp_touched(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`EnvironmentsWorld::start_prison_dialog`].
    fn start_prison_dialog(&mut self, node: NodePropRef, marker: MarkerId);
    /// [`PlayerWorld::interrupt_58_at`].
    fn interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId);
}

impl<W> TriggerCallees for W
where
    W: TransitWorld + CameraWorld + CheatWorld + MinigameWorld + EnvironmentsWorld + PlayerWorld,
{
    fn use_map_exit(
        &mut self,
        node: NodePropRef,
        map: MapId,
        exit: i32,
        condition: i32,
        marker: MarkerId,
    ) -> i32 {
        TransitWorld::use_map_exit(self, node, map, exit, condition, marker)
    }
    fn warp_to_code_chamber(&mut self, node: NodePropRef, marker: MarkerId) {
        TransitWorld::warp_to_code_chamber(self, node, marker)
    }
    fn warp_to_jade_snake_grove(&mut self, node: NodePropRef, marker: MarkerId) {
        TransitWorld::warp_to_jade_snake_grove(self, node, marker)
    }
    fn warp_from_temple(&mut self, node: NodePropRef, marker: MarkerId) {
        TransitWorld::warp_from_temple(self, node, marker)
    }
    fn empty_warp_trigger(&mut self, node: NodePropRef, marker: MarkerId) {
        TransitWorld::empty_warp_trigger(self, node, marker)
    }
    fn enter_camera_path(&mut self, node: NodePropRef, marker: MarkerId) {
        CameraWorld::enter_camera_path(self, node, marker)
    }
    fn leave_camera_path(&mut self, node: NodePropRef, marker: MarkerId) {
        CameraWorld::leave_camera_path(self, node, marker)
    }
    fn code_chamber_hit(&mut self, hit: MarkerId) {
        CheatWorld::code_chamber_hit(self, hit)
    }
    fn pot_o_gold_lamp_touched(&mut self, node: NodePropRef, marker: MarkerId) {
        MinigameWorld::pot_o_gold_lamp_touched(self, node, marker)
    }
    fn start_prison_dialog(&mut self, node: NodePropRef, marker: MarkerId) {
        EnvironmentsWorld::start_prison_dialog(self, node, marker)
    }
    fn interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId) {
        PlayerWorld::interrupt_58_at(self, position, marker)
    }
}

/// The part of [`GridWorld`] the walk and the collection read: the cubes
/// around a position, the cubes of the grid and their node ranges and counts
/// of plain nodes (R-reach: a query trait only this unit uses, so that a test
/// world need not stub the whole grid). Every [`GridWorld`] is one, by
/// forwarding.
pub trait TriggerGrid {
    /// `func_800BDD24`: fills the list of cubes with nodes around a position.
    fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize;
    /// `D_80128458`: the list's entry, state, not a call.
    fn nearby_node_cube(&self, index: usize) -> Option<CubeRef>;
    /// `func_800BE52C`: the grid's shape, state, not a call.
    fn grid_layout(&self) -> GridLayout;
    /// A cube's range of node props, state, not a call.
    fn node_range(&self, cube: CubeRef) -> PropRange;
    /// `func_800BE5C4`: the count of a cube's plain node props.
    fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
}

impl<W: GridWorld> TriggerGrid for W {
    fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize {
        GridWorld::find_cubes_with_nodes_around(self, position)
    }
    fn nearby_node_cube(&self, index: usize) -> Option<CubeRef> {
        GridWorld::nearby_node_cube(self, index)
    }
    fn grid_layout(&self) -> GridLayout {
        GridWorld::grid_layout(self)
    }
    fn node_range(&self, cube: CubeRef) -> PropRange {
        GridWorld::node_range(self, cube)
    }
    fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8 {
        GridWorld::plain_node_count_mut(self, cube)
    }
}

/// Up-calls into wave 5's `world::environments` from the trigger tables
/// (4d's §5.2.4: a trait named after the callee's module, declared by the
/// caller; only this unit uses it).
pub trait EnvironmentsWorld {
    /// The prison's dialog starts (`_chprisonbits_entrypoint_5`, an enter
    /// handler of the trigger tables).
    fn start_prison_dialog(&mut self, node: NodePropRef, marker: MarkerId);
}

/// F3 \[fixed, 4b\]. Lets a marker set off the triggers it touches: nothing
/// for a marker kind without a trigger kind or a kind the map lacks; else
/// every plain node of that trigger kind in the cubes with nodes around
/// the marker whose height span and whose square or diamond hold the
/// marker goes to [`dispatch_trigger`], in the cubes' and the nodes' order.
///
/// # Panics
///
/// As [`Triggers::trigger_kind_of`] and [`Triggers::has_kind`], and as
/// [`dispatch_trigger`] for a node whose selector names no handler.
#[doc(alias = "func_800CDFD0")]
pub fn touch_triggers<W: TriggerDispatch>(world: &mut W, marker: MarkerId) {
    let marker_kind = world.markers().get(marker).packed.kind() as i32;
    let Some(kind) = world.triggers().trigger_kind_of(marker_kind) else {
        return;
    };
    if !world.triggers().has_kind(kind) {
        return;
    }
    let mut position = IntVec3::default();
    short_to_int(&mut position, &prop_position(&*world, marker));
    world.find_cubes_with_nodes_around(&position);
    // The list is `world::spatial`'s state: a handler may refill it, and the
    // original reads it entry by entry.
    let mut at = 0;
    while let Some(cube) = world.nearby_node_cube(at) {
        let range = world.node_range(cube);
        let plain = usize::from(*world.plain_node_count_mut(cube));
        let nodes = world.framework().props.nodes_in_range(range).take(plain);
        for node_ref in nodes {
            let node = world.framework().props.node(node_ref);
            if i32::from(node.trigger()) == i32::from(kind.0) && trigger_holds(&node, &position) {
                dispatch_trigger(world, node_ref, marker);
            }
        }
        at += 1;
    }
}

/// H1 \[preferred\]. Whether a trigger node's area holds a whole-unit
/// position: strictly inside the height span, then the diamond or the
/// square test.
fn trigger_holds(node: &NodeProp, position: &IntVec3) -> bool {
    let (centre, radius) = node.position_and_radius();
    let radius = radius as i32;
    if !(centre.y - radius < position.y && position.y < centre.y + radius) {
        return false;
    }
    if node.is_diamond() {
        in_diamond(position, &centre, radius)
    } else {
        centre.x - radius < position.x
            && position.x < centre.x + radius
            && centre.z - radius < position.z
            && position.z < centre.z + radius
    }
}

/// F4 \[fixed\]. The diamond test: the position against a square of half
/// diagonal `radius` stood on a corner (the scaled radius truncated; one
/// diagonal's sum test is inclusive, the other's strict).
///
/// # Panics
///
/// If the radius times the square root of two does not fit an `i32`; a
/// node's radius has nine bits.
#[doc(alias = "func_800CE1A8")]
pub fn in_diamond(position: &IntVec3, centre: &IntVec3, radius: i32) -> bool {
    // `D_801259B0` (the single-precision square root of two) times the radius.
    let half_diagonal = truncate_to_i32(radius as f32 * SQRT_2);
    let along = position
        .x
        .wrapping_sub(centre.x)
        .wrapping_add(half_diagonal);
    let depth = position.z.wrapping_sub(centre.z);
    let across = along.wrapping_sub(depth);
    let side = half_diagonal.wrapping_mul(2);
    let sum = along.wrapping_add(depth);
    if sum < 0 || side < sum {
        return false;
    }
    across > 0 && across < side
}

/// The number the map exit's map is counted from: the node's id plus this
/// is the map (the maps' numbers after the level's first 0xA0).
const MAP_EXIT_BASE: u16 = 0xA0;

/// F8 \[fixed\]. A marker touched a trigger node: by the node's kind, the
/// enter handler (not when the node's stamp says it was touched in the
/// frame before this one; the stamp is set to this frame either way), the
/// map exit, or the touch handler; nothing for other kinds.
///
/// # Panics
///
/// For a selector without a function (the original calls through the table
/// unchecked): "triggers: an enter trigger's selector names no handler" and
/// "triggers: a touch trigger's selector names no handler".
#[doc(alias = "func_800D5318")]
pub fn dispatch_trigger<W: TriggerDispatch>(
    world: &mut W,
    node_ref: NodePropRef,
    marker: MarkerId,
) {
    let node = world.framework().props.node(node_ref);
    let kind = node.kind();
    if kind == NodeKind::ENTER_TRIGGER {
        let frame = world.frames();
        if node.parameter().wrapping_add(1) as i32 != frame {
            let handler = EnterTriggerHandler::of(node.id())
                .expect("triggers: an enter trigger's selector names no handler");
            run_enter_trigger(world, handler, node_ref, marker);
        }
        world
            .framework_mut()
            .props
            .update_node(node_ref, |node| node.set_parameter(frame as u32));
    } else if kind == NodeKind::MAP_EXIT {
        let map = MapId(node.id().wrapping_add(MAP_EXIT_BASE));
        let exit = node.parameter.low() as i32;
        world.use_map_exit(node_ref, map, exit, i32::from(node.reserved), marker);
    } else if kind == NodeKind::TOUCH_TRIGGER {
        let handler = TouchTriggerHandler::of(node.id())
            .expect("triggers: a touch trigger's selector names no handler");
        run_touch_trigger(world, handler, node_ref, marker);
    }
}

/// F9 \[fixed\]. The `match` over [`EnterTriggerHandler`].
pub fn run_enter_trigger<W: TriggerDispatch>(
    world: &mut W,
    handler: EnterTriggerHandler,
    node: NodePropRef,
    marker: MarkerId,
) {
    match handler {
        EnterTriggerHandler::Nothing => {}
        EnterTriggerHandler::WarpToCodeChamber => world.warp_to_code_chamber(node, marker),
        EnterTriggerHandler::WarpToJadeSnakeGrove => world.warp_to_jade_snake_grove(node, marker),
        EnterTriggerHandler::WarpFromTemple => world.warp_from_temple(node, marker),
        EnterTriggerHandler::EmptyWarp => world.empty_warp_trigger(node, marker),
        EnterTriggerHandler::CodeChamberHit => world.code_chamber_hit(marker),
        EnterTriggerHandler::PotOGoldLamp => world.pot_o_gold_lamp_touched(node, marker),
        EnterTriggerHandler::PrisonDialog => world.start_prison_dialog(node, marker),
    }
}

/// F10 \[fixed\]. The `match` over [`TouchTriggerHandler`].
pub fn run_touch_trigger<W: TriggerDispatch>(
    world: &mut W,
    handler: TouchTriggerHandler,
    node: NodePropRef,
    marker: MarkerId,
) {
    match handler {
        TouchTriggerHandler::Nothing => {}
        TouchTriggerHandler::LeaveCameraPath => world.leave_camera_path(node, marker),
        TouchTriggerHandler::EnterCameraPath => world.enter_camera_path(node, marker),
        TouchTriggerHandler::InterruptPlayer => {
            let position = world.framework().props.node(node).position;
            world.interrupt_58_at(&position, marker);
        }
    }
}

/// The selector the camera's paths start at: an entry trigger's selector less
/// this is the path's number (the table's camera-path entries).
const CAMERA_PATH_FIRST_SELECTOR: i32 = 0x16;

/// The node id of camera path number 0: a path's node id is its number plus this.
const CAMERA_PATH_FIRST_NODE_ID: i32 = 0x9A;

/// F11 \[fixed\]. The number of the camera path an entry trigger's selector
/// stands for (the selector less a literal: the place of the table's
/// camera-path entries). Wrapping. Its one caller is the camera's spline
/// mode. \[D\]: implicit `int`.
#[doc(alias = "func_800D5424")]
pub fn camera_path_of_selector(selector: i32) -> i32 {
    selector.wrapping_sub(CAMERA_PATH_FIRST_SELECTOR)
}

/// F11 \[fixed\]. The node id that belongs to a camera path's number (the
/// number plus a literal). Wrapping. Its one caller is the camera's spline
/// mode. \[D\]: implicit `int`.
#[doc(alias = "func_800D542C")]
pub fn camera_path_node_id(path: i32) -> i32 {
    path.wrapping_add(CAMERA_PATH_FIRST_NODE_ID)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::props::{NodeParameter, NodeShape};
    use bt_core::math::vec3::ShortVec3;

    #[test]
    fn the_enter_table_names_its_seven_functions_and_nothing_elsewhere() {
        let named = [
            (2, EnterTriggerHandler::WarpToCodeChamber),
            (3, EnterTriggerHandler::WarpToJadeSnakeGrove),
            (4, EnterTriggerHandler::WarpFromTemple),
            (8, EnterTriggerHandler::CodeChamberHit),
            (23, EnterTriggerHandler::PotOGoldLamp),
            (28, EnterTriggerHandler::PrisonDialog),
            (29, EnterTriggerHandler::EmptyWarp),
        ];
        for selector in 0..80 {
            let expected = named
                .iter()
                .find(|(s, _)| *s == selector)
                .map_or(EnterTriggerHandler::Nothing, |(_, h)| *h);
            assert_eq!(EnterTriggerHandler::of(selector), Some(expected));
        }
        for selector in [80, 81, 255, 0x8000, 0xFFFF] {
            assert_eq!(EnterTriggerHandler::of(selector), None);
        }
    }

    #[test]
    fn the_touch_table_has_camera_paths_and_two_entries_without_a_function() {
        for selector in 0..78 {
            let expected = match selector {
                22..=41 => TouchTriggerHandler::LeaveCameraPath,
                42 => TouchTriggerHandler::EnterCameraPath,
                43 => TouchTriggerHandler::InterruptPlayer,
                _ => TouchTriggerHandler::Nothing,
            };
            assert_eq!(TouchTriggerHandler::of(selector), Some(expected));
        }
        for selector in [78, 79, 80, 255, 0xFFFF] {
            assert_eq!(TouchTriggerHandler::of(selector), None);
        }
    }

    fn rows() -> Triggers {
        Triggers {
            marker_kinds: (0..7)
                .map(|i| TriggerMarkerRow {
                    marker_kind: 100 + i,
                    trigger_kind: i,
                })
                .collect(),
            ..Triggers::default()
        }
    }

    #[test]
    fn a_marker_kind_finds_the_first_row_with_it() {
        let mut triggers = rows();
        assert_eq!(triggers.trigger_kind_of(103), Some(TriggerKind(3)));
        assert_eq!(triggers.trigger_kind_of(106), Some(TriggerKind(6)));
        assert_eq!(triggers.trigger_kind_of(107), None);
        assert_eq!(triggers.trigger_kind_of(-1), None);
        triggers.marker_kinds[5].marker_kind = 100;
        assert_eq!(triggers.trigger_kind_of(100), Some(TriggerKind(0)));
        // Only the table's seven rows are looked at.
        triggers.marker_kinds.push(TriggerMarkerRow {
            marker_kind: 7,
            trigger_kind: 1,
        });
        assert_eq!(triggers.trigger_kind_of(7), None);
        assert_eq!(Triggers::default().trigger_kind_of(0), None);
    }

    #[test]
    fn a_table_row_of_255_is_the_largest_kind() {
        let triggers = Triggers {
            marker_kinds: vec![TriggerMarkerRow {
                marker_kind: 1,
                trigger_kind: 255,
            }],
            ..Triggers::default()
        };
        assert_eq!(triggers.trigger_kind_of(1), Some(TriggerKind(255)));
    }

    #[test]
    #[should_panic(expected = "triggers: the marker table names a trigger kind above 255")]
    fn a_table_row_above_a_byte_stops() {
        let triggers = Triggers {
            marker_kinds: vec![TriggerMarkerRow {
                marker_kind: 1,
                trigger_kind: 256,
            }],
            ..Triggers::default()
        };
        let _ = triggers.trigger_kind_of(1);
    }

    #[test]
    fn the_set_is_made_with_seven_bits_and_one_cleared_word() {
        let mut triggers = Triggers::default();
        triggers.init_kinds();
        assert_eq!(triggers.kinds_present.num_bits, 7);
        assert_eq!(triggers.kinds_present.words, vec![0]);
        triggers.note_kind(TriggerKind(3));
        triggers.note_kind(TriggerKind(31));
        assert!(triggers.has_kind(TriggerKind(3)));
        assert!(triggers.has_kind(TriggerKind(31)));
        assert!(!triggers.has_kind(TriggerKind(4)));
        triggers.init_kinds();
        assert_eq!(triggers.kinds_present.words, vec![0]);
    }

    #[test]
    #[should_panic(expected = "triggers: a trigger kind of 32 or more lies beside the map's set")]
    fn a_kind_beside_the_set_cannot_be_asked() {
        let mut triggers = Triggers::default();
        triggers.init_kinds();
        let _ = triggers.has_kind(TriggerKind(32));
    }

    #[test]
    #[should_panic(expected = "triggers: a trigger kind of 32 or more lies beside the map's set")]
    fn kind_32_cannot_be_noted_either() {
        let mut triggers = Triggers::default();
        triggers.init_kinds();
        triggers.note_kind(TriggerKind(32));
    }

    #[test]
    #[should_panic(expected = "triggers: a trigger kind of 32 or more lies beside the map's set")]
    fn a_kind_beside_the_set_cannot_be_noted() {
        let mut triggers = Triggers::default();
        triggers.init_kinds();
        triggers.note_kind(TriggerKind(200));
    }

    fn at(x: i32, y: i32, z: i32) -> IntVec3 {
        IntVec3 { x, y, z }
    }

    #[test]
    fn the_diamond_holds_what_is_inside_its_four_sides() {
        // Radius 100: the half diagonal is 141.
        let centre = at(1000, 0, -500);
        for (dx, dz, inside) in [
            (0, 0, true),
            (140, 0, true),
            (-140, 0, true),
            (0, 140, true),
            (0, -140, true),
            (70, 70, true),
            (71, 71, false),
            (-71, 71, false),
            (141, 0, false),
            (-141, 0, false),
            (0, 142, false),
            (0, -142, false),
        ] {
            let position = at(1000 + dx, 77, -500 + dz);
            assert_eq!(
                in_diamond(&position, &centre, 100),
                inside,
                "offset {dx} {dz}"
            );
        }
    }

    #[test]
    fn the_diamond_has_one_inclusive_and_one_strict_diagonal() {
        let centre = at(0, 0, 0);
        // Radius 10: half diagonal 14, side 28; with `along = x + 14` and
        // `depth = z`, the sum `along + depth` runs 0 to 28 inclusive and the
        // difference `along - depth` strictly between 0 and 28.
        for (x, z, inside) in [
            (-4, -10, true),  // sum 0, difference 20
            (-5, -10, false), // sum -1
            (10, 4, true),    // sum 28, difference 20
            (11, 4, false),   // sum 29
            (-9, 5, false),   // difference 0
            (-8, 5, true),    // difference 1
            (6, -8, false),   // difference 28
            (5, -8, true),    // difference 27
        ] {
            assert_eq!(in_diamond(&at(x, 0, z), &centre, 10), inside, "{x} {z}");
        }
    }

    #[test]
    fn the_diamond_of_radius_zero_holds_nothing() {
        let centre = at(5, 5, 5);
        assert!(!in_diamond(&centre, &centre, 0));
    }

    fn node(position: ShortVec3, radius: u32, diamond: bool) -> NodeProp {
        let mut shape = NodeShape::default();
        shape.set_radius(radius);
        NodeProp {
            position,
            shape,
            links: crate::actors::framework::props::NodeLinks(if diamond { 0x80 } else { 0 }),
            parameter: NodeParameter(0),
            ..NodeProp::default()
        }
    }

    #[test]
    fn a_nodes_area_is_strict_on_every_side() {
        let node = node(ShortVec3::new(100, 200, 300), 50, false);
        assert!(!node.is_diamond());
        assert!(trigger_holds(&node, &at(100, 200, 300)));
        for (x, y, z, inside) in [
            (149, 200, 300, true),
            (150, 200, 300, false),
            (50, 200, 300, false),
            (51, 200, 300, true),
            (100, 249, 300, true),
            (100, 250, 300, false),
            (100, 150, 300, false),
            (100, 151, 300, true),
            (100, 200, 349, true),
            (100, 200, 350, false),
            (100, 200, 250, false),
            (100, 200, 251, true),
        ] {
            assert_eq!(trigger_holds(&node, &at(x, y, z)), inside, "{x} {y} {z}");
        }
    }

    #[test]
    fn a_diamond_nodes_corners_are_outside_its_square() {
        let node = node(ShortVec3::new(0, 0, 0), 100, true);
        assert!(node.is_diamond());
        assert!(trigger_holds(&node, &at(0, 0, 0)));
        assert!(trigger_holds(&node, &at(70, 99, 70)));
        assert!(!trigger_holds(&node, &at(71, 99, 71)));
        // The height is tested first, strictly.
        assert!(!trigger_holds(&node, &at(0, 100, 0)));
        assert!(!trigger_holds(&node, &at(0, -100, 0)));
    }

    #[test]
    fn the_camera_paths_wrap_in_32_bits() {
        assert_eq!(camera_path_of_selector(22), 0);
        assert_eq!(camera_path_of_selector(0), -22);
        assert_eq!(camera_path_of_selector(i32::MIN), i32::MAX - 21);
        assert_eq!(camera_path_node_id(0), 154);
        assert_eq!(camera_path_node_id(-154), 0);
        assert_eq!(camera_path_node_id(i32::MAX), i32::MIN + 153);
    }

    // ---- a world for the walk, the collection and the dispatch ----

    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::markers::MarkerPacked;
    use crate::actors::framework::props::CubePropRef;
    use crate::actors::framework::world::Framework;
    use bt_core::collections::RunPool;

    #[derive(Default)]
    struct World {
        triggers: Triggers,
        framework: Framework,
        info: ActorInfo<World>,
        frames: i32,
        /// The cubes' node ranges, plain counts, and the list around a position.
        cubes: Vec<(PropRange, u8)>,
        list: Vec<CubeRef>,
        log: Vec<String>,
    }

    impl TriggerState for World {
        fn triggers(&self) -> &Triggers {
            &self.triggers
        }
        fn triggers_mut(&mut self) -> &mut Triggers {
            &mut self.triggers
        }
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            &self.info
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            None
        }
    }

    impl TriggerClock for World {
        fn frames(&self) -> i32 {
            self.frames
        }
    }

    impl TriggerGrid for World {
        fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize {
            self.log.push(format!(
                "around {} {} {}",
                position.x, position.y, position.z
            ));
            self.list.len()
        }
        fn nearby_node_cube(&self, index: usize) -> Option<CubeRef> {
            self.list.get(index).copied()
        }
        fn grid_layout(&self) -> GridLayout {
            GridLayout {
                cube_count: self.cubes.len() as i32,
                ..GridLayout::default()
            }
        }
        fn node_range(&self, cube: CubeRef) -> PropRange {
            self.cubes[cube.0 as usize].0
        }
        fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8 {
            &mut self.cubes[cube.0 as usize].1
        }
    }

    impl TriggerCallees for World {
        fn use_map_exit(
            &mut self,
            node: NodePropRef,
            map: MapId,
            exit: i32,
            condition: i32,
            marker: MarkerId,
        ) -> i32 {
            self.log.push(format!(
                "exit {} {} {exit} {condition} {}",
                node.0, map.0, marker.0
            ));
            0
        }
        fn warp_to_code_chamber(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log
                .push(format!("code_chamber_warp {} {}", node.0, marker.0));
        }
        fn warp_to_jade_snake_grove(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log
                .push(format!("jade_snake_grove {} {}", node.0, marker.0));
        }
        fn warp_from_temple(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log
                .push(format!("from_temple {} {}", node.0, marker.0));
        }
        fn empty_warp_trigger(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log.push(format!("empty_warp {} {}", node.0, marker.0));
        }
        fn enter_camera_path(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log
                .push(format!("enter_camera {} {}", node.0, marker.0));
        }
        fn leave_camera_path(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log
                .push(format!("leave_camera {} {}", node.0, marker.0));
        }
        fn code_chamber_hit(&mut self, hit: MarkerId) {
            self.log.push(format!("code_chamber_hit {}", hit.0));
        }
        fn pot_o_gold_lamp_touched(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log.push(format!("lamp {} {}", node.0, marker.0));
        }
        fn start_prison_dialog(&mut self, node: NodePropRef, marker: MarkerId) {
            self.log.push(format!("prison {} {}", node.0, marker.0));
        }
        fn interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId) {
            self.log.push(format!(
                "interrupt {} {} {} {}",
                position.x, position.y, position.z, marker.0
            ));
        }
    }

    /// A node of the kind, with the radius, trigger byte and selector.
    fn placed(kind: u8, selector: u16, at: (i16, i16, i16), radius: u32, trigger: u8) -> NodeProp {
        let mut shape = NodeShape::default();
        shape.set_kind(NodeKind(kind));
        shape.set_radius(radius);
        NodeProp {
            position: ShortVec3::new(at.0, at.1, at.2),
            shape,
            id: selector,
            trigger,
            ..NodeProp::default()
        }
    }

    /// A world whose node pool holds `nodes` as elements 1, 2, ...
    fn world_with(nodes: &[NodeProp]) -> World {
        let mut world = World::default();
        let mut elements = vec![0; 20];
        for node in nodes {
            elements.extend_from_slice(&node.to_bytes());
        }
        world.framework.props.nodes = Some(RunPool {
            element_size: 20,
            capacity: nodes.len() as i16 + 1,
            elements,
        });
        world
    }

    #[test]
    fn an_enter_trigger_runs_its_handler_once_and_stamps_the_frame() {
        let mut world = world_with(&[placed(3, 2, (0, 0, 0), 5, 0)]);
        world.frames = 10;
        let node = NodePropRef(1);
        dispatch_trigger(&mut world, node, MarkerId(7));
        assert_eq!(world.log, ["code_chamber_warp 1 7"]);
        assert_eq!(world.framework.props.node(node).parameter(), 10);
        // The next frame the stamp says the node was touched the frame before.
        world.frames = 11;
        dispatch_trigger(&mut world, node, MarkerId(7));
        assert_eq!(world.log.len(), 1);
        assert_eq!(world.framework.props.node(node).parameter(), 11);
        // A frame later again (a gap) it runs.
        world.frames = 13;
        dispatch_trigger(&mut world, node, MarkerId(7));
        assert_eq!(world.log.len(), 2);
        // Touched twice in a frame: fires twice.
        dispatch_trigger(&mut world, node, MarkerId(7));
        assert_eq!(world.log.len(), 3);
    }

    #[test]
    fn the_stamp_is_compared_in_32_bits() {
        let mut node = placed(3, 4, (0, 0, 0), 5, 0);
        node.parameter = NodeParameter(u32::MAX);
        let mut world = world_with(&[node]);
        world.frames = 0;
        dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
        assert!(world.log.is_empty(), "stamp -1 plus one is frame 0");
    }

    #[test]
    fn each_enter_selector_reaches_its_callee() {
        let expected = [
            (0, None),
            (2, Some("code_chamber_warp 1 3")),
            (3, Some("jade_snake_grove 1 3")),
            (4, Some("from_temple 1 3")),
            (8, Some("code_chamber_hit 3")),
            (23, Some("lamp 1 3")),
            (28, Some("prison 1 3")),
            (29, Some("empty_warp 1 3")),
            (79, None),
        ];
        for (selector, call) in expected {
            let mut world = world_with(&[placed(3, selector, (0, 0, 0), 5, 0)]);
            world.frames = 5;
            dispatch_trigger(&mut world, NodePropRef(1), MarkerId(3));
            assert_eq!(
                world.log,
                call.map(String::from).into_iter().collect::<Vec<_>>(),
                "selector {selector}"
            );
        }
    }

    #[test]
    fn each_touch_selector_reaches_its_callee() {
        let expected = [
            (0, None),
            (22, Some("leave_camera 1 3")),
            (41, Some("leave_camera 1 3")),
            (42, Some("enter_camera 1 3")),
            (43, Some("interrupt 10 -20 30 3")),
            (77, None),
        ];
        for (selector, call) in expected {
            let mut world = world_with(&[placed(4, selector, (10, -20, 30), 5, 0)]);
            dispatch_trigger(&mut world, NodePropRef(1), MarkerId(3));
            assert_eq!(
                world.log,
                call.map(String::from).into_iter().collect::<Vec<_>>(),
                "selector {selector}"
            );
        }
    }

    #[test]
    fn a_touch_trigger_runs_in_every_frame() {
        let mut world = world_with(&[placed(4, 42, (0, 0, 0), 5, 0)]);
        for frame in 0..3 {
            world.frames = frame;
            dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
        }
        assert_eq!(world.log.len(), 3);
    }

    #[test]
    fn a_map_exit_names_its_map_exit_and_condition() {
        let mut node = placed(5, 0x10, (0, 0, 0), 5, 0);
        node.reserved = 9;
        node.parameter = NodeParameter(0xFF80_1234);
        let mut world = world_with(&[node]);
        dispatch_trigger(&mut world, NodePropRef(1), MarkerId(2));
        assert_eq!(world.log, ["exit 1 176 4660 9 2"]); // 0x10 + 0xA0; 0xFF801234 keeps its low 23 bits
    }

    #[test]
    fn a_map_exit_keeps_16_bits_of_the_map() {
        let mut world = world_with(&[placed(5, 0xFFFF, (0, 0, 0), 5, 0)]);
        dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
        assert_eq!(world.log, ["exit 1 159 0 0 0"]);
    }

    #[test]
    fn a_node_of_another_kind_does_nothing() {
        for kind in [0, 1, 2, 6, 7, 12, 63] {
            let mut world = world_with(&[placed(kind, 2, (0, 0, 0), 5, 0)]);
            dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
            assert!(world.log.is_empty(), "kind {kind}");
        }
    }

    #[test]
    #[should_panic(expected = "triggers: an enter trigger's selector names no handler")]
    fn an_enter_selector_beyond_the_table_stops() {
        let mut world = world_with(&[placed(3, 80, (0, 0, 0), 5, 0)]);
        dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
    }

    #[test]
    #[should_panic(expected = "triggers: a touch trigger's selector names no handler")]
    fn a_touch_selector_without_a_function_stops() {
        let mut world = world_with(&[placed(4, 78, (0, 0, 0), 5, 0)]);
        dispatch_trigger(&mut world, NodePropRef(1), MarkerId(0));
    }

    /// A world with a marker 3 of the kind `marker_kind` at `at`; the table maps
    /// marker kind 5 to trigger kind 2, and the map has trigger kind 2.
    fn walking(nodes: &[NodeProp], at: (i16, i16, i16)) -> World {
        let mut world = world_with(nodes);
        world.triggers.marker_kinds = vec![TriggerMarkerRow {
            marker_kind: 5,
            trigger_kind: 2,
        }];
        world.triggers.init_kinds();
        world.triggers.kinds_present.words[0] = 1 << 2;
        let marker = world.framework.markers.get_mut(MarkerId(3));
        marker.packed = MarkerPacked(5 << 54);
        marker.prop = Some(CubePropRef(1));
        let mut prop = [0u8; 12];
        for (i, v) in [at.0, at.1, at.2].into_iter().enumerate() {
            prop[4 + 2 * i..6 + 2 * i].copy_from_slice(&v.to_be_bytes());
        }
        let mut elements = vec![0; 12];
        elements.extend_from_slice(&prop);
        world.framework.props.props = Some(RunPool {
            element_size: 12,
            capacity: 2,
            elements,
        });
        world.frames = 7;
        world
    }

    fn one_cube(nodes: i16, plain: u8) -> (PropRange, u8) {
        (
            PropRange {
                start: 1,
                count: nodes,
            },
            plain,
        )
    }

    #[test]
    fn the_walk_touches_the_nodes_of_the_kind_that_hold_the_marker_in_order() {
        let nodes = [
            placed(3, 2, (0, 0, 0), 10, 2),   // 1: holds
            placed(3, 3, (0, 0, 0), 10, 1),   // 2: another trigger kind
            placed(4, 42, (5, 0, -5), 10, 2), // 3: holds
            placed(3, 4, (50, 0, 0), 10, 2),  // 4: too far
            placed(3, 2, (0, 0, 0), 10, 2),   // 5: not plain (beyond the count)
        ];
        let mut world = walking(&nodes, (3, 9, -9));
        world.cubes = vec![one_cube(5, 4)];
        world.list = vec![CubeRef(0)];
        touch_triggers(&mut world, MarkerId(3));
        assert_eq!(
            world.log,
            ["around 3 9 -9", "code_chamber_warp 1 3", "enter_camera 3 3"]
        );
    }

    #[test]
    fn the_walk_visits_every_cube_of_the_list() {
        let nodes = [
            placed(4, 42, (0, 0, 0), 10, 2),
            placed(4, 22, (0, 0, 0), 10, 2),
        ];
        let mut world = walking(&nodes, (0, 0, 0));
        world.cubes = vec![
            (PropRange { start: 1, count: 1 }, 1),
            (PropRange { start: 2, count: 1 }, 0),
            (PropRange { start: 2, count: 1 }, 1),
        ];
        world.list = vec![CubeRef(0), CubeRef(1), CubeRef(2)];
        touch_triggers(&mut world, MarkerId(3));
        assert_eq!(
            world.log,
            ["around 0 0 0", "enter_camera 1 3", "leave_camera 2 3"]
        );
    }

    #[test]
    fn the_walk_stops_early_without_a_row_or_a_kind_in_the_map() {
        let nodes = [placed(4, 42, (0, 0, 0), 10, 2)];
        let mut world = walking(&nodes, (0, 0, 0));
        world.cubes = vec![one_cube(1, 1)];
        world.list = vec![CubeRef(0)];
        world.triggers.kinds_present.words[0] = 0;
        touch_triggers(&mut world, MarkerId(3));
        assert!(world.log.is_empty());
        world.triggers.kinds_present.words[0] = 1 << 2;
        world.framework.markers.get_mut(MarkerId(3)).packed = MarkerPacked(6 << 54);
        touch_triggers(&mut world, MarkerId(3));
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_collection_notes_the_trigger_bytes_of_nodes_that_end_a_chain() {
        let mut passing = placed(0, 0, (0, 0, 0), 1, 5);
        passing.shape.set_passes_on(true);
        let nodes = [
            placed(0, 0, (0, 0, 0), 1, 3),
            passing,
            placed(0, 0, (0, 0, 0), 1, 6),
            placed(0, 0, (0, 0, 0), 1, 4), // a cube without plain nodes
        ];
        let mut world = world_with(&nodes);
        world.triggers.init_kinds();
        world.triggers.kinds_present.words[0] = 1 << 1; // stale: cleared first
        world.cubes = vec![
            (PropRange { start: 1, count: 3 }, 2),
            (PropRange { start: 4, count: 1 }, 0),
        ];
        collect_trigger_kinds(&mut world);
        assert_eq!(
            world.triggers.kinds_present.words,
            vec![(1 << 3) | (1 << 6)]
        );
        assert_eq!(world.triggers.kinds_present.num_bits, 7);
    }
}
