//! The props of the cube grid (`core2/1EC2FD0.c`, `gs/propctrl.c`,
//! `gs/proplookup.c`, `gs/propmarker.c`, `gs/propsDll.c`,
//! `ch/proplighter.c`): wave 4a, group 2 (`props.md`, §6). **Step K0-D
//! declares the types** (T7 of the interface plan); the pool functions, the
//! lookups and the loader are the unit's.
//!
//! A cube of the grid (`world::spatial`, 4b) holds two ranges: of the node
//! props the map's set-up placed (0x14 bytes each, [`NodeProp`]) and of the
//! cube props (0xC bytes each: an actor, a model or a sprite,
//! [`CubeProp`]). The prop arrays are the framework's ([`CubeProps`], a
//! field of `Framework`); the ranges are the grid's ([`PropRange`]). A marker
//! holds its prop by [`CubePropRef`], the index in the array (Q-F12 of the
//! stage F record, completed here).
//!
//! - [`node`]: the node prop and the views of its packed words;
//! - [`cube_prop`]: the cube prop, its flags and its reference;
//! - [`storage`]: the arrays;
//! - [`tables`]: the overlays' tables (ROM content);
//! - [`loader`]: the map loader's functions.

pub mod cube_prop;
pub mod loader;
pub mod node;
pub mod storage;
pub mod tables;

pub use cube_prop::{CubeProp, CubePropFlags, CubePropRef};
pub use node::{NodeKind, NodeLinks, NodeParameter, NodeProp, NodePropRef, NodeShape};
pub use storage::{CUBE_PROP_SIZE, CubeProps, NODE_PROP_SIZE, PROP_POOL_INITIAL, PropRange};
pub use tables::{PropModelTable, PropSpriteTable, PropTables};
