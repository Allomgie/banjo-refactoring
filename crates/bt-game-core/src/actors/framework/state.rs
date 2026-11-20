//! The state that group 1 of wave 4a adds to [`Framework`](super::world::Framework):
//! [`BodyState`] (`Framework::body`) and the kit's globals
//! ([`KitState`], `Framework::kit`), T11 and T12 of `animation.md` and
//! T5 and T6 of `model_draw.md`. **Step K0-D declares the types**; the
//! accessor functions that merge the original's static blocks into them
//! (`func_80104124`, `func_8010413C`, `func_801015B0`, `func_801015BC`) are
//! the units'; the property table's two readers (`func_800D8840`,
//! `func_800D8854`, `core2/1EB2130.c`) are [`PropertyDefaults::value`] and
//! [`PropertyDefaults::flag`] (step R-model-draw).
//!
//! The state of the framework that depends on the world's type
//! (`ActorAnimations<W>`, `DeferredCalls<W>`) cannot be here without making
//! every adapter implement the bounds; it has its own accessor pair on its own
//! trait (R-generic, INTERFACE §4.5).

use super::animation::{SHARED_ANIMATION_COUNT, SharedAnimationSlot};
use super::kit::chase::ChaseCache;
use super::kit::custom_hits::CustomHitCache;
use super::kit::route::RouteGraphs;
use crate::actors::player::abilities::TaxiFlight;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_render::model::settings::ModelPointsHandle;

/// The stun effect's shared sound (`D_80136BE8`, 0x10 bytes): the effect's
/// actors share one source.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StunSound {
    /// Where the sound is (+0x00).
    pub position: Vec3,
    /// The sound's source (+0x0C); `None` for the stored 0.
    pub source: Option<SourceId>,
    /// Whether the sound has been placed (+0x0D; O1: only 0 and 1 are
    /// stored).
    pub placed: bool,
    /// The number of actors that use the sound (+0x0E).
    pub users: i16,
}

/// An entry of the table of property defaults (`D_8011B960`, 8 bytes; ROM
/// content, loaded at run time).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PropertyDefault {
    /// The entry's flags (+0x01).
    pub flags: u8,
    /// The entry's value (+0x04).
    pub value: f32,
}

/// The table of property defaults (`D_8011B960`), which `func_800D8840` and
/// `func_800D8854` read. ROM content: loaded by `bt_game`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyDefaults(pub Vec<PropertyDefault>);

impl PropertyDefaults {
    /// The entry of an index.
    ///
    /// # Panics
    ///
    /// For an index outside the table ("property defaults: index N lies
    /// outside the table of M entries"): the original reads the memory
    /// behind or before the table.
    fn entry(&self, index: i32) -> &PropertyDefault {
        usize::try_from(index)
            .ok()
            .and_then(|at| self.0.get(at))
            .unwrap_or_else(|| {
                panic!(
                    "property defaults: index {index} lies outside the table of {} entries",
                    self.0.len()
                )
            })
    }

    /// The value of an entry (`func_800D8840`); the medium's default of the
    /// player's physics reads it.
    ///
    /// # Panics
    ///
    /// For an index outside the table (the original reads the memory behind or before the table).
    #[doc(alias = "func_800D8840")]
    pub fn value(&self, index: i32) -> f32 {
        self.entry(index).value
    }

    /// The flag of an entry, bit 0 of its flags byte (`func_800D8854`).
    ///
    /// # Panics
    ///
    /// For an index outside the table (see the panic of [`PropertyDefaults::value`]).
    #[doc(alias = "func_800D8854")]
    pub fn flag(&self, index: i32) -> bool {
        self.entry(index).flags & 1 != 0
    }
}

/// Group 1's part of the framework's state (T11 of `animation.md`).
#[derive(Clone, Debug, PartialEq)]
pub struct BodyState {
    /// The shared animations (`D_80136D88`, eleven of 0x14 bytes; the
    /// original's accessor `func_80104148` indexes the block, an index beyond
    /// eleven panics).
    #[doc(alias = "func_80104148")]
    pub shared_animations: [SharedAnimationSlot; SHARED_ANIMATION_COUNT],
    /// The point buffer of actors whose kind has the shared-points flag and
    /// whose marker has none (`D_80136BF8`, 0x118 bytes; `func_80104130`).
    /// The world registers the buffer; the adapter derives the handle from
    /// the block's address.
    #[doc(alias = "func_80104130")]
    pub shared_points: ModelPointsHandle,
    /// The taxi pack's flight (`D_80136BC0`, 0x28 bytes): 4c-6's type
    /// (P4-01, Q-4c6-22); the original's accessor `func_8010410C` hands out
    /// its address.
    #[doc(alias = "func_8010410C")]
    pub taxi_flight: TaxiFlight,
    /// The offset the draw of an actor with a draw offset gets
    /// (`D_801243E0`); the second number is written before each such
    /// draw.
    pub draw_offset: [f32; 2],
    /// The table of property defaults (`D_8011B960`).
    pub property_defaults: PropertyDefaults,
}

impl Default for BodyState {
    /// The state before the first frame: no shared animation in use, the
    /// shared point buffer's handle 0 (the world registers the real one),
    /// the flight block and the draw offset zeroed.
    fn default() -> Self {
        BodyState {
            shared_animations: [SharedAnimationSlot::default(); SHARED_ANIMATION_COUNT],
            shared_points: ModelPointsHandle(0),
            taxi_flight: TaxiFlight::default(),
            draw_offset: [0.0; 2],
            property_defaults: PropertyDefaults::default(),
        }
    }
}

/// The kit's globals (T12 of `animation.md`, `InteractionKitState` of
/// `damage_targets.md` §0.3): group 1's stun sound and group 3's three
/// blocks.
///
/// `func_8010413C` hands out the address of the static list `D_80136D10` (30
/// words) that group 3's search of the actors in a sphere fills and returns;
/// the port returns a `Vec` from that search (`search_links.md`, the only
/// user of the accessor), so the accessor is merged into it and the block has
/// no field.
#[doc(alias = "func_8010413C")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KitState {
    /// The stun effect's shared sound (`D_80136BE8`; the original's accessor
    /// `func_80104118` hands out its address).
    #[doc(alias = "func_80104118")]
    pub stun_sound: StunSound,
    /// The nearest chaser of the frame (`D_808001D0_suchase`).
    pub chase: ChaseCache,
    /// The last hit of the model test (`D_80124400`; the original's accessor
    /// `func_80104124` returns the block's address).
    #[doc(alias = "func_80104124")]
    pub custom_hit: CustomHitCache,
    /// The route graphs (`D_80135A90`, with the count `D_80135A94`): the
    /// original's accessor `func_801015B0` hands out the block's address and
    /// `func_801015BC` clears the count. Group 3's `RouteGraphs` owns the
    /// clearing.
    #[doc(alias = "func_801015B0")]
    #[doc(alias = "func_801015BC")]
    pub routes: RouteGraphs,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> PropertyDefaults {
        PropertyDefaults(
            (0..11)
                .map(|i| PropertyDefault {
                    flags: i as u8,
                    value: i as f32 + 0.5,
                })
                .collect(),
        )
    }

    #[test]
    fn the_property_defaults_read_their_entry() {
        let defaults = table();
        assert_eq!(defaults.value(0), 0.5);
        assert_eq!(defaults.value(10), 10.5);
        assert!(!defaults.flag(0));
        assert!(defaults.flag(1));
        assert!(!defaults.flag(2));
        assert!(defaults.flag(3));
        assert!(!defaults.flag(10));
    }

    #[test]
    fn only_bit_zero_of_the_flags_is_the_flag() {
        let defaults = PropertyDefaults(vec![PropertyDefault {
            flags: 0xFE,
            value: 0.0,
        }]);
        assert!(!defaults.flag(0));
    }

    #[test]
    #[should_panic(expected = "property defaults: index 11 lies outside the table of 11 entries")]
    fn an_index_past_the_table_stops_the_value() {
        table().value(11);
    }

    #[test]
    #[should_panic(expected = "property defaults: index -1 lies outside the table of 11 entries")]
    fn a_negative_index_stops_the_flag() {
        table().flag(-1);
    }

    #[test]
    fn the_state_starts_empty() {
        let body = BodyState::default();
        assert_eq!(body.shared_animations.len(), 11);
        assert!(body.shared_animations.iter().all(|slot| slot.users == 0));
        assert_eq!(body.draw_offset, [0.0, 0.0]);
        let kit = KitState::default();
        assert_eq!(kit.stun_sound.users, 0);
        assert_eq!(kit.custom_hit.marker_number, -1);
        assert!(kit.routes.groups.is_none());
    }
}
