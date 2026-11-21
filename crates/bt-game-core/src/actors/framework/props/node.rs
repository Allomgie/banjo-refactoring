//! The node props the map's set-up places (`include/common.h`'s `Prop`, 0x14
//! bytes): wave 4a, group 2 (`props.md` T7). **Step K0-D declares the type
//! and the views that more than one unit reads** (the constructor, the
//! searches of group 3, the zone bounds and the spline of 4d); the lookups
//! of `gs/propctrl.c` and `gs/propmarker.c` (`scale`, `spline_control`,
//! the lighting and path options, `reset_options`) and the byte conversions
//! are the unit's.
//!
//! **Step K0-g2 ports** `gspropmarker_entrypoint_3` ([`NodeProp::scale`]),
//! `gspropctrl_entrypoint_9` (`short_to_int`) and the byte conversions
//! ([`NodeProp::from_bytes`], [`NodeProp::to_bytes`]: the only place with the
//! node's offsets, R-4.8). The other views and lookups are the unit's rest.
//!
//! **The rest, part A of the overlays (`props_overlays_a`), ports** the
//! accessors of `gs/propctrl.c` (`gspropctrl_entrypoint_0` to `_8`, `_12` and
//! `_13`) as methods of [`NodeProp`] and [`NodeParameter`], and the table
//! lookup [`node_distance`] (`_7`, no caller in the game). Entries 9, 10 and
//! 11 are computations that `bt_core::math::vec3` already has
//! (`short_to_int`, `copy_short`, `short_to_float`), which carry their
//! aliases (F102; `_10` is also merged there, a deviation from F103's
//! `copy_position`). The table `D_80800140_gspropctrl` is a field of
//! [`PropTables`] (`distances`), loaded at start-up, and [`node_distance`] lives
//! here, not in `tables.rs` as the plan's cut says, so that this part and the
//! part B of the overlays do not both extend one file.
//!
//! - **\[E\]** `gspropctrl_entrypoint_13` declares an `int` result and has no
//!   `return`: the masked word stays in the result register, which its
//!   callers read, so the port returns it.
//!
//! A node's packed words keep their bits (O3); a view reads or writes its bits
//! and a setter keeps the others.
//!
//! - **\[E\]** `gspropctrl_entrypoint_9` is the computation of `func_800EE8CC`
//!   (`bt_core::math::vec3::short_to_int`), which carries the alias (F102).
//! - **\[E\]** The original's scale is the parameter's low 23 bits as a float
//!   times 0.01, and 1.0 for 0. A 23-bit number is exact in `f32`, so the
//!   conversion rounds nothing.

use super::tables::PropTables;
use bt_core::math::vec3::{IntVec3, ShortVec3, short_to_int};

/// A node prop: its element in the array of node props (the original holds a
/// pointer, which stays valid when the array moves).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodePropRef(pub u16);

/// The kind of a node prop: six bits of its [`NodeShape`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeKind(pub u8);

impl NodeKind {
    /// The kind of a node that spawns an actor.
    pub const ACTOR: NodeKind = NodeKind(6);
    /// The first kind that is not a plain node.
    const FIRST_SPECIAL: u8 = 6;
    /// The last kind that is not a plain node.
    const LAST_SPECIAL: u8 = 12;

    /// Whether the node is a plain one: its kind is not 6 to 12.
    pub fn is_plain(self) -> bool {
        !(Self::FIRST_SPECIAL..=Self::LAST_SPECIAL).contains(&self.0)
    }
}

/// The halfword at +0x06 of a node prop: radius, kind and the pass-on bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeShape(pub u16);

impl NodeShape {
    /// Bits 15 to 7: the node's radius (the props' loader stores it as the
    /// actor's placement value).
    pub fn radius(self) -> u32 {
        u32::from(self.0 >> 7)
    }

    /// Stores the radius in bits 15 to 7 (its low nine bits).
    pub fn set_radius(&mut self, radius: u32) {
        self.0 = (self.0 & 0x7F) | ((radius & 0x1FF) as u16) << 7;
    }

    /// Bits 6 to 1: the node's kind.
    pub fn kind(self) -> NodeKind {
        NodeKind(((self.0 >> 1) & 0x3F) as u8)
    }

    /// Stores the kind in bits 6 to 1 (its low six bits).
    pub fn set_kind(&mut self, kind: NodeKind) {
        self.0 = (self.0 & !(0x3F << 1)) | u16::from(kind.0 & 0x3F) << 1;
    }

    /// Bit 0: the chain of nodes goes on through this node.
    pub fn passes_on(self) -> bool {
        self.0 & 1 != 0
    }

    /// Sets or clears bit 0.
    pub fn set_passes_on(&mut self, on: bool) {
        self.0 = (self.0 & !1) | u16::from(on);
    }
}

/// The word at +0x0C of a node prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeParameter(pub u32);

impl NodeParameter {
    /// Bits 31 to 23: the high part (the yaw of a spawn, the height of a
    /// zone's volume).
    #[doc(alias = "gspropctrl_entrypoint_12")]
    pub fn high(self) -> u32 {
        self.0 >> 23
    }

    /// Bits 22 to 0: the low part (the scale of a node; the open ends of a
    /// path). The original (`gspropctrl_entrypoint_13`, a function without a
    /// return statement) leaves exactly this masked word in the result
    /// register, and its callers read it from there.
    #[doc(alias = "gspropctrl_entrypoint_13")]
    pub fn low(self) -> u32 {
        self.0 & 0x7F_FFFF
    }
}

/// The word at +0x10 of a node prop: the node's links and options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeLinks(pub u32);

impl NodeLinks {
    /// Bits 31 to 21: the node's placement number.
    pub fn placement(self) -> u32 {
        self.0 >> 21
    }

    /// Bits 20 to 10: the next node of the chain.
    pub fn next(self) -> u32 {
        (self.0 >> 10) & 0x7FF
    }

    /// Bit 9: a territory volume asks for the wall probe (the zone bounds,
    /// P4-01).
    pub fn has_walls(self) -> bool {
        self.0 & 1 << 9 != 0
    }

    /// Bit 8: the node ends its chain; set in a new node and by the loader
    /// for a node that does not pass on.
    pub fn is_end(self) -> bool {
        self.0 & 1 << 8 != 0
    }

    /// Sets or clears bit 8.
    pub fn set_is_end(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 8)) | u32::from(on) << 8;
    }

    /// The options of a new node (`func_800E9A24`): bits 9 to 0 cleared and
    /// bit 8 (the end of the chain) set; the placement and the next node
    /// (bits 31 to 10) stay.
    #[doc(alias = "func_800E9A24")]
    pub fn reset_options(&mut self) {
        self.0 = (self.0 & !0x3FF) | 1 << 8;
    }

    /// Bit 6: the zone is a blocker (the zone bounds, P4-01).
    pub fn is_blocker(self) -> bool {
        self.0 & 1 << 6 != 0
    }

    /// Bit 5: the zone is a large one (the zone bounds, P4-01).
    pub fn is_large(self) -> bool {
        self.0 & 1 << 5 != 0
    }

    /// Bits 1 and 0: the zone's kind (the zone bounds, P4-01).
    pub fn zone_kind(self) -> u32 {
        self.0 & 3
    }

    /// Bit 1: the node's sounds are positional (3D); the actor's constructor
    /// copies it to the actor's territory bit 0 (`g2/props.md` 4; the
    /// neighbours are [`zone_kind`](Self::zone_kind) and
    /// [`path_control`](Self::path_control), which read the same low bits
    /// for other purposes, as `Q-4a-10`; step R-D).
    pub fn sounds_3d(self) -> bool {
        self.0 & 1 << 1 != 0
    }

    /// Bits 2 to 0: the path control of a node (`gspropctrl_entrypoint_6`
    /// reads it with the trigger's bits 4 to 3; `g2/props.md` 4; step R-D).
    pub fn path_control(self) -> u32 {
        self.0 & 7
    }

    /// Bit 4: the lights of a spawned actor follow the floor
    /// (`func_80108658`, which stores it as the actor's behaviour bit 6).
    pub fn lit_by_floor(self) -> bool {
        self.0 & 1 << 4 != 0
    }

    /// Bits 3 and 2: the lighting mode of a spawned actor (`func_80108658`,
    /// which stores it as the actor's two presentation bits 7 and 6).
    pub fn lighting_mode(self) -> u32 {
        (self.0 >> 2) & 3
    }
}

/// A node prop, 0x14 bytes in the original.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeProp {
    /// The node's position in whole units (+0x00).
    pub position: ShortVec3,
    /// The node's radius, kind and pass-on bit (+0x06).
    pub shape: NodeShape,
    /// The actor id of a spawn node, a selector for other nodes (+0x08).
    pub id: u16,
    /// The node's trigger (+0x0A).
    pub trigger: u8,
    /// The byte at +0x0B: cleared in a new node, no reader found (Q-g2-21).
    pub reserved: u8,
    /// The node's parameter word (+0x0C).
    pub parameter: NodeParameter,
    /// The node's links and options (+0x10).
    pub links: NodeLinks,
}

/// The size of a node prop in bytes.
const SIZE: usize = 0x14;

impl NodeProp {
    /// A node prop from its 0x14 bytes, big-endian as the original lays them
    /// out.
    pub fn from_bytes(bytes: &[u8; SIZE]) -> NodeProp {
        let half = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
        let word = |at: usize| {
            u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        NodeProp {
            position: ShortVec3 {
                x: half(0) as i16,
                y: half(2) as i16,
                z: half(4) as i16,
            },
            shape: NodeShape(half(6)),
            id: half(8),
            trigger: bytes[0xA],
            reserved: bytes[0xB],
            parameter: NodeParameter(word(0xC)),
            links: NodeLinks(word(0x10)),
        }
    }

    /// The node prop's 0x14 bytes ([`from_bytes`](Self::from_bytes) back).
    pub fn to_bytes(&self) -> [u8; SIZE] {
        let mut bytes = [0; SIZE];
        bytes[0..2].copy_from_slice(&self.position.x.to_be_bytes());
        bytes[2..4].copy_from_slice(&self.position.y.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.position.z.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.shape.0.to_be_bytes());
        bytes[8..0xA].copy_from_slice(&self.id.to_be_bytes());
        bytes[0xA] = self.trigger;
        bytes[0xB] = self.reserved;
        bytes[0xC..0x10].copy_from_slice(&self.parameter.0.to_be_bytes());
        bytes[0x10..0x14].copy_from_slice(&self.links.0.to_be_bytes());
        bytes
    }

    /// The node's trigger byte (+0x0A).
    #[doc(alias = "gspropctrl_entrypoint_0")]
    pub fn trigger(&self) -> u8 {
        self.trigger
    }

    /// The node's position widened to whole words, and its radius (the
    /// original writes the position through an output pointer and returns the
    /// radius; nothing can stop between the stores, X12).
    #[doc(alias = "gspropctrl_entrypoint_1")]
    pub fn position_and_radius(&self) -> (IntVec3, u32) {
        let mut position = IntVec3::default();
        short_to_int(&mut position, &self.position);
        (position, self.radius())
    }

    /// The node's kind: six bits of its shape.
    #[doc(alias = "gspropctrl_entrypoint_2")]
    pub fn kind(&self) -> NodeKind {
        self.shape.kind()
    }

    /// The node's parameter word (+0x0C), as it is stored.
    #[doc(alias = "gspropctrl_entrypoint_3")]
    pub fn parameter(&self) -> u32 {
        self.parameter.0
    }

    /// The node's id (+0x08): the actor id of a spawn node, a selector for
    /// other nodes.
    #[doc(alias = "gspropctrl_entrypoint_4")]
    pub fn id(&self) -> u16 {
        self.id
    }

    /// Stores the node's parameter word (+0x0C) as it comes.
    #[doc(alias = "gspropctrl_entrypoint_5")]
    pub fn set_parameter(&mut self, value: u32) {
        self.parameter = NodeParameter(value);
    }

    /// The control of a spline path (0 to 31): the links' bits 2 to 0 times
    /// four, plus the trigger's bits 4 and 3 (the original reads them from the
    /// word at +0x08, bits 12 and 11).
    #[doc(alias = "gspropctrl_entrypoint_6")]
    pub fn spline_control(&self) -> u32 {
        self.links.path_control() * 4 + u32::from((self.trigger >> 3) & 3)
    }

    /// The node's radius: bits 15 to 7 of its shape.
    #[doc(alias = "gspropctrl_entrypoint_8")]
    pub fn radius(&self) -> u32 {
        self.shape.radius()
    }

    /// The scale of the actor the node spawns: the parameter's low part over
    /// a hundred, 1.0 where it is 0.
    #[doc(alias = "gspropmarker_entrypoint_3")]
    pub fn scale(&self) -> f32 {
        let low = self.parameter.low();
        if low != 0 { low as f32 * 0.01 } else { 1.0 }
    }
}

/// The draw distance of a node prop's type from the table of 32 distances
/// (`gspropctrl_entrypoint_7`), sign-extended. No caller in the game.
///
/// # Panics
///
/// With "the node distance index lies inside the table" if the index is
/// negative or past the table: the original reads beside its table (a glitch
/// candidate).
#[doc(alias = "gspropctrl_entrypoint_7")]
pub fn node_distance(tables: &PropTables, index: i32) -> i32 {
    let distance = usize::try_from(index)
        .ok()
        .and_then(|index| tables.distances.get(index))
        .expect("the node distance index lies inside the table");
    i32::from(*distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_node_is_one_outside_the_special_kinds() {
        for kind in 0..=63 {
            assert_eq!(
                NodeKind(kind).is_plain(),
                !(6..=12).contains(&kind),
                "{kind}"
            );
        }
        assert_eq!(NodeKind::ACTOR, NodeKind(6));
        assert!(!NodeKind::ACTOR.is_plain());
    }

    #[test]
    fn the_shape_splits_into_radius_kind_and_pass_on() {
        let shape = NodeShape(0xFFFF);
        assert_eq!(
            (shape.radius(), shape.kind(), shape.passes_on()),
            (0x1FF, NodeKind(0x3F), true)
        );
        let shape = NodeShape(0x1FF << 7);
        assert_eq!(
            (shape.radius(), shape.kind(), shape.passes_on()),
            (0x1FF, NodeKind(0), false)
        );
        let shape = NodeShape(0x3F << 1);
        assert_eq!(
            (shape.radius(), shape.kind(), shape.passes_on()),
            (0, NodeKind(0x3F), false)
        );
        let shape = NodeShape(1);
        assert_eq!(
            (shape.radius(), shape.kind(), shape.passes_on()),
            (0, NodeKind(0), true)
        );
    }

    #[test]
    fn the_shape_setters_keep_the_other_bits() {
        let mut shape = NodeShape(0xFFFF);
        shape.set_radius(0x0A5);
        assert_eq!(shape.0, 0x7F | 0x0A5 << 7);
        shape.set_radius(0xFFFF_FE5A);
        assert_eq!(shape.radius(), 0x05A, "the low nine bits");
        let mut shape = NodeShape(0xFFFF);
        shape.set_kind(NodeKind(6));
        assert_eq!(shape.0, !(0x3Fu16 << 1) | 6 << 1);
        shape.set_kind(NodeKind(0xFF));
        assert_eq!(shape.kind(), NodeKind(0x3F));
        let mut shape = NodeShape(0xFFFF);
        shape.set_passes_on(false);
        assert_eq!(shape.0, 0xFFFE);
        shape.set_passes_on(true);
        assert_eq!(shape.0, 0xFFFF);
    }

    #[test]
    fn the_parameter_is_a_high_and_a_low_part() {
        assert_eq!(NodeParameter(0xFFFF_FFFF).high(), 0x1FF);
        assert_eq!(NodeParameter(0xFFFF_FFFF).low(), 0x7F_FFFF);
        assert_eq!(NodeParameter(0x1FF << 23).low(), 0);
        assert_eq!(NodeParameter(0x7F_FFFF).high(), 0);
        assert_eq!(NodeParameter(0x8000_0000 | 0x55).high(), 0x100);
    }

    #[test]
    fn the_links_word_keeps_its_bits_where_the_plan_puts_them() {
        assert_eq!(NodeLinks(0xFFFF_FFFF).placement(), 0x7FF);
        assert_eq!(NodeLinks(0x1F_FFFF).placement(), 0);
        assert_eq!(NodeLinks(0x7FF << 10).next(), 0x7FF);
        assert_eq!(NodeLinks(!(0x7FFu32 << 10)).next(), 0);
        assert!(NodeLinks(1 << 9).has_walls() && !NodeLinks(!(1u32 << 9)).has_walls());
        assert!(NodeLinks(1 << 8).is_end() && !NodeLinks(!(1u32 << 8)).is_end());
        assert!(NodeLinks(1 << 6).is_blocker() && !NodeLinks(!(1u32 << 6)).is_blocker());
        assert!(NodeLinks(1 << 5).is_large() && !NodeLinks(!(1u32 << 5)).is_large());
        assert!(NodeLinks(1 << 1).sounds_3d() && !NodeLinks(!(1u32 << 1)).sounds_3d());
        assert_eq!(NodeLinks(7).path_control(), 7);
        assert_eq!(NodeLinks(!7u32).path_control(), 0);
        assert_eq!(NodeLinks(5).path_control(), 5);
        assert_eq!(NodeLinks(3).zone_kind(), 3);
        assert_eq!(NodeLinks(!3u32).zone_kind(), 0);
        let mut links = NodeLinks(0);
        links.set_is_end(true);
        assert_eq!(links.0, 1 << 8);
        let mut links = NodeLinks(u32::MAX);
        links.set_is_end(false);
        assert_eq!(links.0, !(1u32 << 8));
    }

    #[test]
    fn the_options_of_a_new_node_leave_the_upper_bits() {
        let mut links = NodeLinks(0xFFFF_FFFF);
        links.reset_options();
        assert_eq!(links.0, 0xFFFF_FC00 | 1 << 8);
        let mut links = NodeLinks(0);
        links.reset_options();
        assert_eq!(links.0, 0x100);
    }

    #[test]
    fn a_node_is_its_twenty_bytes() {
        let node = NodeProp {
            position: ShortVec3::new(-2, 3, -32768),
            shape: NodeShape(0xA55B),
            id: 0x1234,
            trigger: 0x56,
            reserved: 0x78,
            parameter: NodeParameter(0x9ABC_DEF0),
            links: NodeLinks(0x0F1E_2D3C),
        };
        let bytes = node.to_bytes();
        assert_eq!(bytes[0..2], [0xFF, 0xFE], "x, big-endian");
        assert_eq!(bytes[2..4], [0x00, 0x03]);
        assert_eq!(bytes[4..6], [0x80, 0x00]);
        assert_eq!(bytes[6..8], [0xA5, 0x5B]);
        assert_eq!(bytes[8..0xA], [0x12, 0x34]);
        assert_eq!(bytes[0xA..0xC], [0x56, 0x78]);
        assert_eq!(bytes[0xC..0x10], [0x9A, 0xBC, 0xDE, 0xF0]);
        assert_eq!(bytes[0x10..0x14], [0x0F, 0x1E, 0x2D, 0x3C]);
        assert_eq!(NodeProp::from_bytes(&bytes), node);
        assert_eq!(NodeProp::default().to_bytes(), [0; 0x14]);
    }

    #[test]
    fn the_scale_is_the_low_part_over_a_hundred() {
        let scale = |parameter: u32| {
            NodeProp {
                parameter: NodeParameter(parameter),
                ..NodeProp::default()
            }
            .scale()
        };
        assert_eq!(scale(0), 1.0);
        assert_eq!(scale(0xFF80_0000), 1.0, "the high part is not the scale");
        assert_eq!(scale(1), 0.01);
        assert_eq!(scale(100), 100.0 * 0.01);
        assert_eq!(scale(0x7F_FFFF), 8_388_607.0 * 0.01);
        assert_eq!(scale(0xFFFF_FFFF), 8_388_607.0 * 0.01);
    }

    #[test]
    fn the_accessors_read_the_fields_they_name() {
        let node = NodeProp {
            position: ShortVec3::new(-5, 6, 32767),
            shape: NodeShape(0x1FF << 7 | 9 << 1 | 1),
            id: 0xBEEF,
            trigger: 0b0001_1000,
            reserved: 0xFF,
            parameter: NodeParameter(0xDEAD_BEEF),
            links: NodeLinks(0xFFFF_FFFD),
        };
        assert_eq!(node.trigger(), 0x18);
        assert_eq!(node.kind(), NodeKind(9));
        assert_eq!(node.parameter(), 0xDEAD_BEEF);
        assert_eq!(node.id(), 0xBEEF);
        assert_eq!(node.radius(), 0x1FF);
        assert_eq!(node.parameter.high(), 0x1BD);
        assert_eq!(node.parameter.low(), 0x2D_BEEF);
        let (position, radius) = node.position_and_radius();
        assert_eq!((position.x, position.y, position.z), (-5, 6, 32767));
        assert_eq!(radius, 0x1FF);
    }

    #[test]
    fn the_spline_control_joins_two_fields() {
        let control = |links: u32, trigger: u8| {
            NodeProp {
                links: NodeLinks(links),
                trigger,
                ..NodeProp::default()
            }
            .spline_control()
        };
        assert_eq!(control(0, 0), 0);
        assert_eq!(control(7, 0), 28);
        assert_eq!(control(0, 0x18), 3);
        assert_eq!(control(0xFFFF_FFFF, 0xFF), 31);
        assert_eq!(control(!7u32, !0x18u8), 0);
        assert_eq!(control(5, 0x08), 21);
    }

    #[test]
    fn the_parameter_is_stored_as_it_comes() {
        let mut node = NodeProp::default();
        node.set_parameter(0x8000_0001);
        assert_eq!(node.parameter(), 0x8000_0001);
        assert_eq!(node.to_bytes()[0xC..0x10], [0x80, 0, 0, 1]);
    }

    #[test]
    fn a_distance_is_the_table_entry_sign_extended() {
        let tables = PropTables {
            distances: vec![0, 0x32, -2],
            ..PropTables::default()
        };
        assert_eq!(node_distance(&tables, 0), 0);
        assert_eq!(node_distance(&tables, 1), 0x32);
        assert_eq!(node_distance(&tables, 2), -2);
    }

    #[test]
    #[should_panic(expected = "the node distance index lies inside the table")]
    fn an_index_past_the_table_panics() {
        node_distance(&PropTables::default(), 0);
    }

    #[test]
    #[should_panic(expected = "the node distance index lies inside the table")]
    fn a_negative_index_panics() {
        let tables = PropTables {
            distances: vec![1],
            ..PropTables::default()
        };
        node_distance(&tables, -1);
    }
}
