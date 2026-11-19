//! The order in which the world is drawn each frame: sky, map layers and map
//! mesh effects.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::world::scene` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// The index of one of the seven draw lists of a frame's props: 0 to 6
/// (N20 of the 4b interface plan; the 4a plans' target class, which
/// Q-g3-1 showed to be the same eight marker bits, §15 of the 4a
/// interface plan).
///
/// **Provisional declaration of wave 4a's step K0-D.** The owner is 4b's
/// group 1 (`world::scene`, T18); the marker's view of its bits needs the
/// type. 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DrawLayer(pub u8);

impl DrawLayer {
    /// The number of draw lists.
    pub const COUNT: usize = 7;
}

/// The marker's mask of draw layers: bits 8 to 1 of the marker's word
/// +0x28 (eight bits are stored, seven are read; O3).
///
/// **Provisional declaration of wave 4a's step K0-D** (owner: 4b's group 1,
/// T19; see [`DrawLayer`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawLayerMask(pub u8);

impl DrawLayerMask {
    /// The mask of one layer.
    ///
    /// # Panics
    ///
    /// If the layer is not one of the eight bits the marker stores.
    pub fn only(layer: DrawLayer) -> DrawLayerMask {
        assert!(
            layer.0 < 8,
            "a draw layer is one of the marker's eight bits"
        );
        DrawLayerMask(1 << layer.0)
    }

    /// Whether the mask contains the layer (layers from 8 are never in it).
    pub fn contains(self, layer: DrawLayer) -> bool {
        layer.0 < 8 && self.0 & 1 << layer.0 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_is_one_bit_of_the_mask() {
        for layer in 0..8 {
            let mask = DrawLayerMask::only(DrawLayer(layer));
            assert_eq!(mask.0, 1 << layer);
            for other in 0..8 {
                assert_eq!(mask.contains(DrawLayer(other)), other == layer);
            }
        }
        assert!(!DrawLayerMask(0xFF).contains(DrawLayer(8)));
        assert_eq!(DrawLayer::COUNT, 7);
    }

    #[test]
    #[should_panic(expected = "a draw layer is one of the marker's eight bits")]
    fn a_ninth_layer_has_no_bit() {
        let _ = DrawLayerMask::only(DrawLayer(8));
    }
}
