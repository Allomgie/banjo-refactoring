//! The seven draw lists of a frame's props and what fills and draws them
//! (`D_80132E80`, `D_80132E9C`, `core2/1EC4CC0.c`).
//!
//! Plan `g1/scene_draw.md`, F2 to F8 (the rest of step `rest_scene_draw`; K0-D
//! declared the entry [`DrawEntry`], the lists and the current layer in
//! [`Scene`]):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800EB3D0` | [`add_to_draw_list`] (F2, with `Scene::insert_draw_entry` H6 and `grid_distance_squared` H3) |
//! | `func_800EB51C` | [`draw_layer`] (F3) |
//! | `func_800EB5E0` | [`collect_cube_props`] (F4) |
//! | `func_800EB70C` | [`Scene::init_draw_lists`] (F5) |
//! | `func_800EB750` | [`Scene::free_draw_lists`] (F6) |
//! | `func_800EB800` | [`Scene::clear_draw_lists`] (F7) |
//! | `func_800EB854` | [`Scene::current_draw_layer`] (F8) |
//!
//! Dropped (D-20, defragmentation): `func_800EB7A8`.
//!
//! Original globals: `D_80132E80` (seven vectors of 8-byte entries) is
//! [`Scene::draw_lists`], `D_80132E9C` (the halfword behind them) is
//! [`Scene::current_layer`].
//!
//! Equivalence decisions:
//!
//! * A list is a `Vec<DrawEntry>` made with the layer's first prop; the
//!   original's vector (`vector_new(8, 5)`, growing by five entries) is the
//!   `Vec`'s growth (D-20); the oracle compares the allocations of the
//!   original through the served heap, the adapter reports them.
//! * The plan's stand-in `PropsAccess` is [`ActorWorld`]: the props are the
//!   framework's ([`Framework::props`](crate::actors::framework::world::Framework::props)),
//!   the markers too. The original's `entry->object` is the marker's slot
//!   read from the prop ([`CubeProp::marker`](crate::actors::framework::props::CubeProp::marker)).
//! * The original's second parameter of `func_800EB5E0` (the draw layer,
//!   overwritten by the loop before use) is not ported; `func_800EB51C`'s
//!   second parameter is the display list.
//! * F2 walks back from the list's last entry like the original (a linear
//!   scan, not a search): the squared distances wrap in 32 bits, so a list
//!   need not be monotone and the scan decides where an entry goes.

use super::{DrawLayer, Scene, SceneState, SceneWorld};
use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{ActorWorld, FrameworkWorld};
use crate::subsystems::camera::ViewWorld;
use crate::world::spatial::{CubeRef, GridWorld};
use bt_core::math::vec3::ShortVec3;
use bt_render::gfx::display_list::DisplayList;

/// T1 \[fixed, 4b\]. An entry of a draw list (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawEntry {
    /// +0x00 \[O14\].
    pub prop: CubePropRef,
    /// +0x04: the squared whole-unit distance to the reference, wrapped to 32 bits.
    pub distance_squared: i32,
}

/// H3 \[preferred\]. The squared distance of two grid positions as the
/// original computes it: differences and products in 32 bits, wrapping.
fn grid_distance_squared(a: &ShortVec3, b: &ShortVec3) -> i32 {
    let dx = i32::from(a.x) - i32::from(b.x);
    let dy = i32::from(a.y) - i32::from(b.y);
    let dz = i32::from(a.z) - i32::from(b.z);
    dx.wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz))
}

/// The index of a layer's list.
///
/// # Panics
///
/// If the layer is not one of the seven the scene has lists for: the
/// original indexes the seven pointers without a test and would write past
/// them (the current layer and the globals behind it).
fn list_index(layer: DrawLayer) -> usize {
    let index = usize::from(layer.0);
    assert!(
        index < DrawLayer::COUNT,
        "draw lists: the layer is one of the seven that have a list"
    );
    index
}

/// F2 \[fixed, 4b\]. Inserts a prop into a layer's list (made on first use)
/// by the squared distance of the prop's position to the reference, before
/// the entries at the same distance or nearer: the lists are sorted from the
/// farthest to the nearest, and the new entry goes right after the last
/// entry that is farther.
///
/// # Panics
///
/// If the layer is not one of the seven (see `list_index`), or the array of
/// cube props does not exist or has no such prop.
#[doc(alias = "func_800EB3D0")]
#[doc(alias = "EntryEB")]
pub fn add_to_draw_list<W: SceneState + ActorWorld>(
    world: &mut W,
    prop: CubePropRef,
    layer: DrawLayer,
    reference: &ShortVec3,
) {
    let position = world.framework().props.prop(prop).position;
    let entry = DrawEntry {
        prop,
        distance_squared: grid_distance_squared(&position, reference),
    };
    world.scene_mut().insert_draw_entry(layer, entry);
}

impl Scene {
    /// H6 \[preferred\]. The list's part of F2: where an entry of a distance
    /// goes, and the insert. The list is made if the layer has none. The
    /// entry goes after the last entry whose distance is larger than its own
    /// (at the start if there is none).
    fn insert_draw_entry(&mut self, layer: DrawLayer, entry: DrawEntry) {
        let list = self.draw_lists[list_index(layer)].get_or_insert_with(Vec::new);
        let mut at = list.len();
        while at > 0 && entry.distance_squared >= list[at - 1].distance_squared {
            at -= 1;
        }
        list.insert(at, entry);
    }

    /// F5 \[fixed, 4b\]. All seven lists absent, the current layer -1.
    #[doc(alias = "func_800EB70C")]
    pub fn init_draw_lists(&mut self) {
        self.current_layer = -1;
        self.draw_lists = Default::default();
    }

    /// F6 \[fixed, 4b\]. Frees every list that exists (they are absent
    /// afterwards).
    #[doc(alias = "func_800EB750")]
    pub fn free_draw_lists(&mut self) {
        self.draw_lists = Default::default();
    }

    /// F7 \[fixed, 4b\]. Empties every list that exists (the lists stay).
    #[doc(alias = "func_800EB800")]
    pub fn clear_draw_lists(&mut self) {
        for list in self.draw_lists.iter_mut().flatten() {
            list.clear();
        }
    }

    /// F8 \[fixed\]. The layer drawn last, the halfword sign-extended.
    #[doc(alias = "func_800EB854")]
    pub fn current_draw_layer(&self) -> i32 {
        i32::from(self.current_layer)
    }
}

/// F3 \[fixed\]. Draws a layer's list from the first entry to the last: a
/// marker's prop through the framework's actor draw, another prop through
/// the leaf `props`. Nothing, and no change of the current layer, for an
/// absent or empty list. The bounds are read once, as the original reads
/// begin and end; each step reads its entry again, since a draw takes the
/// world.
///
/// # Panics
///
/// If the layer is not one of the seven (see `list_index`), or a marker's
/// prop has no marker.
#[doc(alias = "func_800EB51C")]
pub fn draw_layer<W: SceneState + SceneWorld + FrameworkWorld + ActorWorld>(
    world: &mut W,
    layer: DrawLayer,
    list: &mut DisplayList,
) {
    let index = list_index(layer);
    let Some(entries) = world.scene().draw_lists[index].as_ref() else {
        return;
    };
    let count = entries.len();
    if count == 0 {
        return;
    }
    world.scene_mut().current_layer = i16::from(layer.0);
    for at in 0..count {
        let prop = world.scene().draw_lists[index]
            .as_ref()
            .expect("draw lists: the list exists while it is drawn")[at]
            .prop;
        let flags = world.framework().props.prop(prop);
        if flags.flags.is_marker() {
            let marker = flags
                .marker()
                .expect("draw lists: a marker's prop has a marker");
            world.draw_actor(marker, list);
        } else {
            world.draw_plain_prop(prop, list);
        }
    }
}

/// F4 \[fixed\]. Sorts the enabled props of a cube into the draw lists: a
/// prop that is no model first advances its sprite; a marker's prop whose
/// actor has a model goes into every layer of the marker's mask (layer 0 to
/// 6, ascending), another prop into `SOLID` or `DEFAULT` by its solid bit.
/// The reference is the camera's position in whole units, read once.
///
/// # Panics
///
/// If a marker's prop has no marker, or the array of cube props does not
/// exist.
#[doc(alias = "func_800EB5E0")]
pub fn collect_cube_props<W: SceneState + SceneWorld + ViewWorld + GridWorld + ActorWorld>(
    world: &mut W,
    cube: CubeRef,
) {
    let reference = world.camera_grid_position();
    let range = world.prop_range(cube);
    let props: Vec<CubePropRef> = world.framework().props.in_range(range).collect();
    for prop in props {
        let value = world.framework().props.prop(prop);
        if !value.flags.enabled() {
            continue;
        }
        if !value.flags.is_model() {
            world.advance_sprite_prop(prop);
        }
        let value = world.framework().props.prop(prop);
        if value.flags.is_marker() {
            let marker = value
                .marker()
                .expect("draw lists: a marker's prop has a marker");
            if world.markers().get(marker).actor_has_model() {
                let mask = world.markers().get(marker).packed.draw_layers();
                for layer in 0..7 {
                    if mask.contains(DrawLayer(layer)) {
                        add_to_draw_list(world, prop, DrawLayer(layer), &reference);
                    }
                }
            }
        } else {
            let layer = if value.flags.solid() {
                DrawLayer::SOLID
            } else {
                DrawLayer::DEFAULT
            };
            add_to_draw_list(world, prop, layer, &reference);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(prop: u16, distance_squared: i32) -> DrawEntry {
        DrawEntry {
            prop: CubePropRef(prop),
            distance_squared,
        }
    }

    #[test]
    fn entries_at_the_same_distance_go_before_the_older_ones() {
        let mut scene = Scene::default();
        for (prop, distance) in [(1, 10), (2, 10), (3, 20), (4, 10), (5, 5)] {
            scene.insert_draw_entry(DrawLayer(0), entry(prop, distance));
        }
        let order: Vec<u16> = scene.draw_lists[0]
            .as_ref()
            .unwrap()
            .iter()
            .map(|e| e.prop.0)
            .collect();
        // farthest first; at equal distance the newer entry goes first
        assert_eq!(order, [3, 4, 2, 1, 5]);
    }

    #[test]
    fn the_scan_decides_for_a_list_that_is_not_sorted() {
        let mut scene = Scene::default();
        scene.draw_lists[1] = Some(vec![entry(1, 5), entry(2, 50), entry(3, 7)]);
        // the scan from the end stops at the first entry that is farther
        scene.insert_draw_entry(DrawLayer(1), entry(4, 6));
        scene.insert_draw_entry(DrawLayer(1), entry(5, 20));
        let order: Vec<u16> = scene.draw_lists[1]
            .as_ref()
            .unwrap()
            .iter()
            .map(|e| e.prop.0)
            .collect();
        assert_eq!(order, [1, 2, 5, 3, 4]);
    }

    #[test]
    fn distances_wrap_in_32_bits() {
        let a = ShortVec3 {
            x: i16::MAX,
            y: i16::MAX,
            z: i16::MAX,
        };
        let b = ShortVec3 {
            x: i16::MIN,
            y: i16::MIN,
            z: i16::MIN,
        };
        let delta = 65535i32;
        let square = delta.wrapping_mul(delta);
        assert_eq!(
            grid_distance_squared(&a, &b),
            square.wrapping_add(square).wrapping_add(square)
        );
    }

    #[test]
    fn init_free_and_clear_follow_the_original() {
        let mut scene = Scene {
            current_layer: 3,
            ..Scene::default()
        };
        scene.draw_lists[2] = Some(vec![entry(1, 1)]);
        scene.draw_lists[4] = Some(vec![]);
        scene.clear_draw_lists();
        assert_eq!(scene.draw_lists[2].as_deref(), Some(&[][..]));
        assert_eq!(scene.draw_lists[4].as_deref(), Some(&[][..]));
        assert_eq!(scene.draw_lists[0], None);
        assert_eq!(scene.current_draw_layer(), 3);
        scene.free_draw_lists();
        assert!(scene.draw_lists.iter().all(Option::is_none));
        assert_eq!(scene.current_draw_layer(), 3);
        scene.init_draw_lists();
        assert_eq!(scene.current_draw_layer(), -1);
    }

    #[test]
    fn the_layer_halfword_is_handed_out_sign_extended() {
        let mut scene = Scene {
            current_layer: -1,
            ..Scene::default()
        };
        assert_eq!(scene.current_draw_layer(), -1);
        scene.current_layer = 6;
        assert_eq!(scene.current_draw_layer(), 6);
    }

    #[test]
    #[should_panic(expected = "draw lists: the layer is one of the seven that have a list")]
    fn a_layer_beyond_the_seven_panics() {
        let _ = list_index(DrawLayer(7));
    }
}
