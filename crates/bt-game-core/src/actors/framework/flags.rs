//! The flag words of an actor (T2 of the interface plan of wave 4a): one
//! newtype over the original's word each. Every bit stays in the word (the
//! kinds and modules not yet ported own most of them); the bits the plans
//! name have views, and the setters keep the other bits. Bits are counted
//! from the word's bit 0.
//!
//! **Who names a bit** (R-bit, INTERFACE §4.2): the unit that decides on
//! the bit names its view. Stage F named the bits its loops decide on; the
//! wave-4a plans added the rest (`animation.md` §4.2 for group 1,
//! `spawn_respawn.md` T1 for group 2, `damage_targets.md` §0.1 for group 3).
//! Where two plans name one bit for two uses, both views exist and each
//! documentation names the other (the precedent is behaviour bit 4,
//! Q-4a-10). Bits that only the constructor stores, and that no unit decides
//! on, have no view: the constructor writes them through the word.
//!
//! The views of this file are plain bit accessors; the original's small
//! functions over a word (`func_80103110`, `func_80102F14`, ...) are the
//! methods that the units of wave 4a add beside them.

use super::components::{PathFollowerId, RespawnId};
use super::kind::ActorId;

/// Sets or clears one bit of a word.
fn with_bit(word: u32, bit: u32, on: bool) -> u32 {
    if on {
        word | 1 << bit
    } else {
        word & !(1 << bit)
    }
}

/// Replaces the `width` bits of a word from bit `shift` up by the low
/// `width` bits of `value`; the other bits stay.
fn with_field(word: u32, shift: u32, width: u32, value: u32) -> u32 {
    let mask = ((1u32 << width) - 1) << shift;
    (word & !mask) | ((value << shift) & mask)
}

/// A single-bit view and, optionally, its setter.
macro_rules! bit_view {
    ($(#[$doc:meta])* $get:ident, $bit:expr) => {
        $(#[$doc])*
        pub fn $get(self) -> bool {
            self.0 & 1 << $bit != 0
        }
    };
    ($(#[$doc:meta])* $get:ident, $set:ident, $bit:expr) => {
        bit_view!($(#[$doc])* $get, $bit);

        #[doc = concat!("Sets or clears the bit that [`", stringify!($get), "`](Self::", stringify!($get), ") reads; the other bits stay.")]
        pub fn $set(&mut self, on: bool) {
            self.0 = with_bit(self.0, $bit, on);
        }
    };
}

/// A view of several bits as an integer, and its setter (which stores the
/// low bits of the value and keeps the other bits).
macro_rules! field_view {
    ($(#[$doc:meta])* $get:ident, $set:ident, $shift:expr, $width:expr) => {
        $(#[$doc])*
        pub fn $get(self) -> u32 {
            (self.0 >> $shift) & ((1u32 << $width) - 1)
        }

        #[doc = concat!("Stores the low bits of `value` in the field that [`", stringify!($get), "`](Self::", stringify!($get), ") reads; the other bits stay.")]
        pub fn $set(&mut self, value: u32) {
            self.0 = with_field(self.0, $shift, $width, value);
        }
    };
}

/// The fade's state: presentation bits 17 and 16 (O2: two bits, four
/// values, each with its own reaction in `kit::fade`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadeState {
    /// 0: no fade.
    None,
    /// 1: the alpha rises.
    In,
    /// 2: the alpha falls and the actor is deleted at the end.
    OutAndDelete,
    /// 3: the alpha falls and the actor stays.
    Out,
}

impl FadeState {
    /// The state of the two bits (the low two bits of `bits`).
    pub fn from_bits(bits: u32) -> FadeState {
        match bits & 3 {
            0 => FadeState::None,
            1 => FadeState::In,
            2 => FadeState::OutAndDelete,
            _ => FadeState::Out,
        }
    }

    /// The two bits of the state.
    pub fn to_bits(self) -> u32 {
        match self {
            FadeState::None => 0,
            FadeState::In => 1,
            FadeState::OutAndDelete => 2,
            FadeState::Out => 3,
        }
    }
}

/// The flag word at +0x64.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifecycleFlags(pub u32);

impl LifecycleFlags {
    bit_view!(
        /// Bit 31: other actors' route search counts this actor as an
        /// obstacle only with it (`kit::route`).
        blocks_routes,
        set_blocks_routes,
        31
    );

    bit_view!(
        /// Bit 30: the actor chases the player (`kit::chase`).
        chases,
        set_chases,
        30
    );

    bit_view!(
        /// Bit 29: the actor is driven by a player's controller
        /// (`kit::chase` leaves it out, `kit::joy` rumbles only then).
        player_driven,
        set_player_driven,
        29
    );

    /// Bits 28 and 27: the controller of a player-driven actor (`kit::joy`).
    pub fn controller(self) -> usize {
        ((self.0 >> 27) & 3) as usize
    }

    /// Stores the controller in bits 28 and 27 (the low two bits of `controller`); the other
    /// bits stay.
    pub fn set_controller(&mut self, controller: usize) {
        self.0 = with_field(self.0, 27, 2, controller as u32);
    }

    bit_view!(
        /// Bit 24: the constructor sets it from the kind's flags; some kinds clear or set it
        /// themselves. No code of the framework decides on it, so it is named by its storage
        /// (D-W5-9) and the kinds that use it wrap it in a view named by its meaning there.
        lifecycle_bit_24,
        set_lifecycle_bit_24,
        24
    );

    bit_view!(
        /// Bit 25: some kinds set or clear it themselves. No code of the framework decides on it,
        /// so it is named by its storage, as bit 24 is (D-W5-9).
        lifecycle_bit_25,
        set_lifecycle_bit_25,
        25
    );

    bit_view!(
        /// Bit 23: a hand-over to the actor is pending
        /// (`kit::item_exchange`).
        hand_over_pending,
        set_hand_over_pending,
        23
    );

    bit_view!(
        /// Bit 22: the hand-over has started (`kit::item_exchange`). The
        /// same bit is the throw's [`thrown`](Self::thrown) (P2-11).
        hand_over_started,
        22
    );

    bit_view!(
        /// Bit 22: the held actor was thrown (`bs/throw.c` sets it,
        /// `ch/pickups.c` reads and clears it). The same bit is
        /// [`hand_over_started`](Self::hand_over_started) to
        /// `kit::item_exchange`.
        thrown,
        set_thrown,
        22
    );

    bit_view!(
        /// Bit 17: the actor is marked for deletion; the loops skip it.
        pending_delete,
        set_pending_delete,
        17
    );

    bit_view!(
        /// Bit 16: the actor is visible: the draw and `kit::section` test
        /// it. The same bit is the shadow's
        /// [`shadow_on_floor`](Self::shadow_on_floor) (Q-g1-5); the
        /// constructor sets it.
        visible,
        set_visible,
        16
    );

    bit_view!(
        /// Bit 16: the shadow kind has found a floor that carries shadows;
        /// `update_shadow` reads it of the linked actor. The same bit is
        /// [`visible`](Self::visible) to the draw.
        shadow_on_floor,
        set_shadow_on_floor,
        16
    );

    bit_view!(
        /// Bit 26: the kind's on-remove hook has run (it runs once).
        remove_hook_run,
        set_remove_hook_run,
        26
    );

    bit_view!(
        /// Bit 20: the kind's first latch. The bit means what the kind that owns the actor says,
        /// so it is named by its storage (D-W5-8) and each kind wraps it in a view named by its
        /// meaning: the floor smoke's hiss and the waterfall's "no drops" (both in
        /// `subsystems::effects`), the chunk ice's [`shattered`](Self::shattered); the same bit
        /// also stops the spell bag's following and is the `blob` of the player's blob shadow.
        /// The other words have a `kind_latch` of their own at bit 18
        /// ([`BehaviourFlags::kind_latch`], [`PresentationFlags::kind_latch`]) and this word has
        /// a second one, [`kind_latch_2`](Self::kind_latch_2).
        kind_latch,
        set_kind_latch,
        20
    );

    bit_view!(
        /// Bit 19: the kind's second latch, named by its storage like
        /// [`kind_latch`](Self::kind_latch); the waterfall's "the loop sound's volume has been
        /// raised" is a view of it, and the path scripts write the same bit as their
        /// `set_script_bit_19`.
        kind_latch_2,
        set_kind_latch_2,
        19
    );
}

/// The word at +0x6C. Bits 31 to 21 are the placement number, bits 20 to 9
/// the actor id (the kind's number in the game's tables); bits 8 to 0 are the
/// kind's own value ([`kind_value`](ActorIds::kind_value): the neutral field
/// of wave 5's kinds, P3-19).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorIds(pub u32);

impl ActorIds {
    /// The actor id, bits 20 to 9.
    pub fn actor_id(self) -> ActorId {
        ActorId(((self.0 << 11) >> 20) as u16)
    }

    /// Stores the actor id: its low twelve bits (bits 20 to 9).
    pub fn set_actor_id(&mut self, actor_id: ActorId) {
        self.0 = with_field(self.0, 9, 12, u32::from(actor_id.0));
    }

    /// The placement number of the node prop the actor was made from, bits
    /// 31 to 21 (0 for an actor that was spawned by id).
    pub fn placement(self) -> u32 {
        self.0 >> 21
    }

    /// Stores the placement number: its low eleven bits.
    pub fn set_placement(&mut self, placement: u32) {
        self.0 = with_field(self.0, 21, 11, placement);
    }

    field_view!(
        /// Bits 8 to 0: the kind's own value, a counter, a selector or a slot that the kind
        /// defines (named by its storage, D-W5-9); each kind wraps it in a view named by its
        /// meaning. The chunk ice's piece count and the block ice's sparkle countdown are such
        /// views ([`piece_count`](Self::piece_count),
        /// [`sparkle_countdown`](Self::sparkle_countdown)).
        kind_value,
        set_kind_value,
        0,
        9
    );
}

/// The word at +0x70: the territory and options of the resource set-up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerritoryFlags(pub u32);

impl TerritoryFlags {
    bit_view!(
        /// Bit 0: the actor's sounds are positional (3D): the constructor
        /// copies it from the placement; `kit::audio` reads it.
        sounds_are_positional,
        set_sounds_are_positional,
        0
    );

    bit_view!(
        /// Bit 2: the tint is replaced by a fixed grey colour
        /// (`kit::fade`, the floor tint).
        grey_tint,
        set_grey_tint,
        2
    );

    bit_view!(
        /// Bit 3: the actor's resources are acquired (`func_80103508`).
        resources_acquired,
        set_resources_acquired,
        3
    );

    /// Bits 9 to 4 (the stored value less one): the volume of the actor's
    /// territory group; -1 for none. The value is passed on to
    /// `world::spatial` without a test, as the original does (O4, O5).
    pub fn territory_volume(self) -> i32 {
        ((self.0 >> 4) & 0x3F) as i32 - 1
    }

    /// Stores the volume plus one in bits 9 to 4 (its low six bits).
    pub fn set_territory_volume(&mut self, volume: i32) {
        self.0 = with_field(self.0, 4, 6, volume.wrapping_add(1) as u32);
    }

    field_view!(
        /// Bits 15 to 10: the kind's state number (the index of the
        /// animation entry the kind plays; the constructor stores it).
        kind_state,
        set_kind_state,
        10,
        6
    );

    bit_view!(
        /// Bit 17: the actor exists only during a cutscene (the snapshot
        /// decides on it).
        cutscene_only,
        set_cutscene_only,
        17
    );

    bit_view!(
        /// Bit 18: the actor keeps its environment zone: `kit::zone` does
        /// not look it up again (Q-g3-6); the constructor sets it.
        keeps_environment_zone,
        set_keeps_environment_zone,
        18
    );

    bit_view!(
        /// Bit 19: the shadow takes the position it is given, without a
        /// floor search (`shad.c`).
        shadow_stays_put,
        set_shadow_stays_put,
        19
    );

    bit_view!(
        /// Bit 20: the draw's distance fade applies to the actor.
        fades_with_distance,
        set_fades_with_distance,
        20
    );

    bit_view!(
        /// Bit 21: the actor's vertex instance has a single buffer (not
        /// double-buffered; Q-g1-5: it is bit 21, not 23).
        has_single_buffer,
        set_single_buffered,
        21
    );

    bit_view!(
        /// Bit 22: an option of the resource set-up that Mingy Jongo sets at his reveal
        /// (`ch/evilmumbo.c`); no code of the framework decides on it, so it is named by its
        /// storage (D-W5-9, P1-17) and the kind wraps it in a view named by its meaning.
        territory_bit_22,
        set_territory_bit_22,
        22
    );

    /// Bit 23 as a number: which buffer of the double-buffered vertex
    /// instance is drawn (0 or 1). The update flips it
    /// ([`toggle_alternation`](Self::toggle_alternation)).
    pub fn current_buffer(self) -> u32 {
        (self.0 >> 23) & 1
    }

    bit_view!(
        /// Bit 24: the actor alternates bit 23 in every frame in which it
        /// has the drawn-this-frame flag ([`ActivityFlags::drawn_this_frame`]):
        /// its vertex instance has two buffers.
        alternates,
        24
    );

    /// Flips bit 23, the alternating bit
    /// ([`current_buffer`](Self::current_buffer)).
    pub fn toggle_alternation(&mut self) {
        self.0 ^= 1 << 23;
    }

    /// Bits 31 to 25 (the stored value less one): the actor's territory
    /// group; -1 for none. The value is passed on to `world::spatial`
    /// without a test, as the original does (O4, O5); the test is
    /// [`has_territory`](Self::has_territory).
    pub fn territory_group(self) -> i32 {
        (self.0 >> 25) as i32 - 1
    }

    /// Stores the group plus one in bits 31 to 25 (its low seven bits).
    pub fn set_territory_group(&mut self, group: i32) {
        self.0 = with_field(self.0, 25, 7, group.wrapping_add(1) as u32);
    }

    /// Whether the actor has a territory (the stored group is not 0).
    pub fn has_territory(self) -> bool {
        self.0 >> 25 != 0
    }
}

/// The flag word at +0x74.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BehaviourFlags(pub u32);

impl BehaviourFlags {
    bit_view!(
        /// Bit 31: the model's hit set-up has run (`model_of`; the custom
        /// hits are installed).
        hits_set_up,
        set_hits_set_up,
        31
    );

    bit_view!(
        /// Bit 30: the actor's talk has been latched (`kit::talk`).
        talk_latched,
        set_talk_latched,
        30
    );

    bit_view!(
        /// Bit 29: the kind's behaviour bit; named by its storage (D-W5-9), as the framework
        /// does not decide on it. The kinds that use it wrap it in a view of their own.
        kind_behaviour_bit_29,
        set_kind_behaviour_bit_29,
        29
    );

    bit_view!(
        /// Bit 28: the actor accepts messages.
        accepts_messages,
        set_accepts_messages,
        28
    );

    bit_view!(
        /// Bit 27: the actor's animation runs in the update.
        animates,
        set_animates,
        27
    );

    bit_view!(
        /// Bit 26: the shadow is drawn at half scale instead of by height.
        shadow_keeps_size,
        set_shadow_keeps_size,
        26
    );

    bit_view!(
        /// Bit 25: the actor's lighting is the alternative one (the
        /// constructor copies it from the kind's flags; the resource
        /// set-up reads it).
        lit_alternative,
        set_lit_alternative,
        25
    );

    bit_view!(
        /// Bit 23: the resources' set-up starts the animation of the kind's
        /// state.
        starts_animated,
        set_starts_animated,
        23
    );

    bit_view!(
        /// Bit 21: the kind's first update has run.
        first_update_done,
        set_first_update_done,
        21
    );

    bit_view!(
        /// Bit 20: the actor has a blob shadow (`update_shadow`); the
        /// constructor sets it from the kind's shadow scale.
        has_blob_shadow,
        set_has_blob_shadow,
        20
    );

    bit_view!(
        /// Bit 18: the kind's latch of `func_80102F14` (its meaning is
        /// open, Q-g1-7). The lifecycle word has latches of its own
        /// ([`LifecycleFlags::kind_latch`], bit 20).
        kind_latch,
        set_kind_latch,
        18
    );

    bit_view!(
        /// Bit 17: the actor is part of the map's snapshot (the snapshot
        /// decides on it).
        in_snapshot,
        set_in_snapshot,
        17
    );

    field_view!(
        /// Bits 15 to 7: the placement value, the node's radius field
        /// that the props' loader stores. `kit::find` reads the same bits
        /// as [`instance_number`](Self::instance_number).
        placement_value,
        set_placement_value,
        7,
        9
    );

    /// Bits 15 to 7: the instance number `kit::find` searches by. The
    /// same bits are the [`placement_value`](Self::placement_value).
    pub fn instance_number(self) -> u32 {
        self.placement_value()
    }

    bit_view!(
        /// Bit 6: the actor is lit by the floor (the constructor copies it
        /// from the placement's lighting options).
        lit_by_floor,
        set_lit_by_floor,
        6
    );

    bit_view!(
        /// Bit 5: the marker keeps its place; the update copies only the
        /// actor's rotation into it. The floor tint skips such actors.
        marker_fixed,
        set_marker_fixed,
        5
    );

    bit_view!(
        /// Bit 4: the update runs the kind's alternative update (the path
        /// follower's release clears it) instead of the first update and the
        /// update. Two other readers use the same bit under their own
        /// names ([`snaps_turn`](Self::snaps_turn),
        /// [`fade_is_timed`](Self::fade_is_timed); Q-4a-10).
        alternative_update,
        set_alternative_update,
        4
    );

    bit_view!(
        /// Bit 4: the rotation code snaps the yaw instead of easing it. The
        /// same bit is [`alternative_update`](Self::alternative_update) to
        /// the update loop and [`fade_is_timed`](Self::fade_is_timed) to
        /// `kit::fade`.
        snaps_turn,
        4
    );

    bit_view!(
        /// Bit 4: the fade runs over a duration. The same bit is
        /// [`alternative_update`](Self::alternative_update) to the update
        /// loop and [`snaps_turn`](Self::snaps_turn) to the rotation code.
        fade_is_timed,
        4
    );

    /// Bits 3 to 0: the draw mode (0 plain, 1 blinking, 2 eyes shut;
    /// group 1 decides on it, O2).
    pub fn draw_mode(self) -> u32 {
        self.0 & 0xF
    }

    /// Clears bit 24, which marking the actor for deletion clears; its
    /// readers are not ported yet (Q-F8 of the stage F record).
    pub fn clear_deletion_bit(&mut self) {
        self.0 &= !(1 << 24);
    }

    bit_view!(
        /// Bit 24 (the byte at +0x74's bit 0): the actor burns (D-W5-61). The fire's push-out
        /// spread reads it; the walker sets it on fire and clears it when the burning ends. It is
        /// the bit [`clear_deletion_bit`](Self::clear_deletion_bit) clears.
        burning,
        set_burning,
        24
    );
}

/// The flag word at +0x78: the presentation (fade, draw options).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentationFlags(pub u32);

impl PresentationFlags {
    /// Bits 31 to 24: the actor's environment zone in the map's zone
    /// model (`kit::zone`, the draw-list fill).
    pub fn environment_zone(self) -> u8 {
        (self.0 >> 24) as u8
    }

    /// Stores the environment zone in bits 31 to 24.
    pub fn set_environment_zone(&mut self, zone: u8) {
        self.0 = with_field(self.0, 24, 8, u32::from(zone));
    }

    bit_view!(
        /// Bit 19: the kind's animation table is asked for by a message
        /// (the animation set-up).
        animation_table_by_message,
        set_animation_table_by_message,
        19
    );

    bit_view!(
        /// Bit 18: the kind's latch of `func_80102F44` (its meaning is
        /// open, Q-g1-7). The lifecycle word has latches of its own
        /// ([`LifecycleFlags::kind_latch`], bit 20).
        kind_latch,
        set_kind_latch,
        18
    );

    field_view!(
        /// Bits 23 to 20 (the high nibble of the byte at +0x79): the kind's index, a row or a
        /// selector that the kind defines; named by its storage (D-W5-9). Each kind wraps it in
        /// a view named by its meaning. The ice's `saved_target_classes` is such a view of the
        /// same bits.
        kind_index,
        set_kind_index,
        20,
        4
    );

    /// Bits 17 and 16, the fade's state.
    pub fn fade_state(self) -> FadeState {
        FadeState::from_bits(self.0 >> 16)
    }

    /// Stores the fade's state in bits 17 and 16.
    pub fn set_fade_state(&mut self, state: FadeState) {
        self.0 = with_field(self.0, 16, 2, state.to_bits());
    }

    /// Bits 17 and 16, the fade state: whether the actor fades.
    pub fn fading(self) -> bool {
        self.0 & 3 << 16 != 0
    }

    field_view!(
        /// Bits 15 and 14: the render mode the actor's draw and the shadow
        /// pass on. The shadow's own name for the field is
        /// [`shadow_mode`](Self::shadow_mode).
        render_mode,
        set_render_mode,
        14,
        2
    );

    field_view!(
        /// Bits 15 and 14: the shadow's mode (`shad.c`). The same bits are
        /// the [`render_mode`](Self::render_mode) of the actor's draw.
        shadow_mode,
        set_shadow_mode,
        14,
        2
    );

    field_view!(
        /// Bits 13 and 12: the eye blink's state in the draw mode 1.
        blink_state,
        set_blink_state,
        12,
        2
    );

    field_view!(
        /// Bits 11 to 9: the eye blink's step.
        blink_step,
        set_blink_step,
        9,
        3
    );

    field_view!(
        /// Bits 7 and 6: the actor's light mode, set by the constructor
        /// from the kind's flags and the placement and read by the
        /// resource set-up (0: none).
        light_mode,
        set_light_mode,
        6,
        2
    );

    /// Whether the actor's vertex instance is made with a variant (a
    /// palette): the light mode is not 0.
    pub fn has_instance_variant(self) -> bool {
        self.light_mode() != 0
    }

    bit_view!(
        /// Bit 5: the actor's overlay is resident (not ported, R-3.6: the
        /// bit stays and the manager reads it).
        overlay_resident,
        set_overlay_resident,
        5
    );

    bit_view!(
        /// Bit 3: the actor bounces.
        bounces,
        set_bounces,
        3
    );

    /// Clears bit 2, which marking the actor for deletion clears; its
    /// readers are not ported yet (Q-F8 of the stage F record).
    pub fn clear_deletion_bit(&mut self) {
        self.0 &= !(1 << 2);
    }

    bit_view!(
        /// Bit 2, which [`clear_deletion_bit`](Self::clear_deletion_bit) clears: named by its
        /// storage (D-W5-9) for the kinds that read and write it; each wraps it in a view named
        /// by its meaning. The ice's `frozen` is the same bit.
        presentation_bit_2,
        set_presentation_bit_2,
        2
    );

    bit_view!(
        /// Bit 8 (the low bit of the byte at +0x7A): named by its storage (D-W5-9) for the kinds
        /// that read and write it; each wraps it in a view named by its meaning. The dragon
        /// brothers' `is_ice` is such a view (the map sets it on the dragon and its parts).
        presentation_bit_8,
        set_presentation_bit_8,
        8
    );

    bit_view!(
        /// Bit 1: the actor is drawn in colour: the floor tint updates and
        /// the sprite draw colours by the tint. The same bit is
        /// [`is_tinted`](Self::is_tinted) to the model draw.
        drawn_in_colour,
        set_drawn_in_colour,
        1
    );

    bit_view!(
        /// Bit 1: the floor tint updates. The same bit is
        /// [`drawn_in_colour`](Self::drawn_in_colour) to `kit::draw_2_5d`.
        is_tinted,
        1
    );
}

/// The flag word at +0x7C: the actor's activity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivityFlags(pub u32);

impl ActivityFlags {
    /// Bits 31 to 16: the radius around the reference point within which
    /// the actor is active; 0 for everywhere.
    pub fn radius(self) -> u32 {
        self.0 >> 16
    }

    /// Stores the radius in bits 31 to 16 (its low sixteen bits).
    pub fn set_radius(&mut self, radius: u16) {
        self.0 = with_field(self.0, 16, 16, u32::from(radius));
    }

    bit_view!(
        /// Bit 15: the actor has been activated (the activation message went
        /// out).
        activated,
        set_activated,
        15
    );

    bit_view!(
        /// Bit 14: the actor is active.
        active,
        set_active,
        14
    );

    bit_view!(
        /// Bit 13: with the drawn-this-frame flag, the actor is active
        /// whatever its distance.
        active_while_flagged,
        set_active_while_flagged,
        13
    );

    bit_view!(
        /// Bit 12, the drawn-this-frame flag: the actor's pre-draw hooks
        /// set it during a frame (Q-g1-5; stage F called it the frame flag,
        /// Q-F8) and the frame's end clears it for every actor
        /// (`func_800FFC3C`); the activity test, the blob shadow and the
        /// alternation read it.
        drawn_this_frame,
        set_drawn_this_frame,
        12
    );

    /// Clears the drawn-this-frame flag.
    pub fn clear_drawn_this_frame(&mut self) {
        self.0 &= !(1 << 12);
    }

    /// Bits 11 to 0: the actor's path follower.
    pub fn path_follower(self) -> Option<PathFollowerId> {
        PathFollowerId::from_raw((self.0 & 0xFFF) as u16)
    }

    /// Stores the path follower in bits 11 to 0 (its low twelve bits; 0 for
    /// `None`).
    pub fn set_path_follower(&mut self, follower: Option<PathFollowerId>) {
        self.0 = with_field(self.0, 0, 12, u32::from(PathFollowerId::to_raw(follower)));
    }
}

/// The word at +0x94: the respawn record and options of the constructor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentFlags(pub u32);

impl ComponentFlags {
    bit_view!(
        /// Bit 31: the actor is mirrored (`drawn_rotation`).
        is_mirrored,
        set_mirrored,
        31
    );

    bit_view!(
        /// Bit 30: the draw skips the frustum test.
        skips_frustum_test,
        set_skips_frustum_test,
        30
    );

    /// Bits 29 to 20: the actor's respawn record.
    pub fn respawn_record(self) -> Option<RespawnId> {
        RespawnId::from_raw(((self.0 << 2) >> 22) as u16)
    }

    /// Stores the respawn record in bits 29 to 20 (its low ten bits; 0 for
    /// `None`).
    pub fn set_respawn_record(&mut self, record: Option<RespawnId>) {
        self.0 = with_field(self.0, 20, 10, u32::from(RespawnId::to_raw(record)));
    }

    /// Bits 19 and 18: the actor's expression slot, stored plus one (0 for
    /// none); `kit::expression` decides on it.
    pub fn expression_slot(self) -> Option<usize> {
        (((self.0 >> 18) & 3) as usize).checked_sub(1)
    }

    /// Stores the expression slot plus one in bits 19 and 18 (the low two
    /// bits of the sum).
    pub fn set_expression_slot(&mut self, slot: Option<usize>) {
        let stored = slot.map_or(0, |slot| slot.wrapping_add(1)) as u32;
        self.0 = with_field(self.0, 18, 2, stored);
    }

    bit_view!(
        /// Bit 16: the actor has a draw offset (the draw). The constructor
        /// copies behaviour bit 20 into the same bit as the
        /// [`shadow_at_spawn`](Self::shadow_at_spawn) (no reader found).
        has_draw_offset,
        set_has_draw_offset,
        16
    );

    bit_view!(
        /// Bit 16: the constructor copied the blob shadow's bit here and one
        /// kind flag clears it (no reader found, Q-g2-8). The same bit is
        /// [`has_draw_offset`](Self::has_draw_offset) to the draw.
        shadow_at_spawn,
        set_shadow_at_spawn,
        16
    );

    bit_view!(
        /// Bit 15: the actor's vertex instance is tinted (the resources'
        /// set-up).
        instance_is_tinted,
        set_instance_tinted,
        15
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every one-bit view reads exactly its bit, and its setter changes
    /// exactly that bit.
    macro_rules! single_bits {
        ($ty:ident: $($get:ident, $bit:expr);* $(;)?) => {
            $(
                {
                    let on = $ty(1 << $bit);
                    assert!(on.$get(), concat!(stringify!($ty), "::", stringify!($get)));
                    assert!(!$ty(!(1u32 << $bit)).$get(), concat!(stringify!($ty), "::", stringify!($get), " ignores the others"));
                }
            )*
        };
    }

    macro_rules! setters {
        ($ty:ident: $($set:ident, $get:ident, $bit:expr);* $(;)?) => {
            $(
                {
                    let mut word = $ty(0);
                    word.$set(true);
                    assert_eq!(word.0, 1 << $bit, concat!(stringify!($ty), "::", stringify!($set)));
                    assert!(word.$get());
                    let mut word = $ty(u32::MAX);
                    word.$set(false);
                    assert_eq!(word.0, !(1u32 << $bit), concat!(stringify!($ty), "::", stringify!($set), " clears"));
                    assert!(!word.$get());
                }
            )*
        };
    }

    #[test]
    fn lifecycle_bits_sit_where_the_plans_put_them() {
        single_bits!(LifecycleFlags:
            blocks_routes, 31; chases, 30; player_driven, 29; hand_over_pending, 23;
            hand_over_started, 22; thrown, 22; pending_delete, 17; visible, 16;
            shadow_on_floor, 16; remove_hook_run, 26; lifecycle_bit_25, 25;
            lifecycle_bit_24, 24; kind_latch, 20;
            kind_latch_2, 19);
        setters!(LifecycleFlags:
            set_blocks_routes, blocks_routes, 31; set_chases, chases, 30;
            set_player_driven, player_driven, 29;
            set_hand_over_pending, hand_over_pending, 23; set_thrown, thrown, 22;
            set_pending_delete, pending_delete, 17; set_visible, visible, 16;
            set_shadow_on_floor, shadow_on_floor, 16;
            set_remove_hook_run, remove_hook_run, 26;
            set_lifecycle_bit_25, lifecycle_bit_25, 25;
            set_lifecycle_bit_24, lifecycle_bit_24, 24; set_kind_latch, kind_latch, 20;
            set_kind_latch_2, kind_latch_2, 19);
        assert_eq!(LifecycleFlags(0b00 << 27).controller(), 0);
        assert_eq!(LifecycleFlags(0b01 << 27).controller(), 1);
        assert_eq!(LifecycleFlags(0b10 << 27).controller(), 2);
        assert_eq!(LifecycleFlags(0b11 << 27).controller(), 3);
        assert_eq!(LifecycleFlags(!(3u32 << 27)).controller(), 0);
    }

    #[test]
    fn the_controller_setter_stores_two_bits_and_keeps_the_others() {
        for controller in 0..4 {
            let mut flags = LifecycleFlags(u32::MAX);
            flags.set_controller(controller);
            assert_eq!(flags.0, !(3u32 << 27) | (controller as u32) << 27);
            assert_eq!(flags.controller(), controller);
            let mut flags = LifecycleFlags(0);
            flags.set_controller(controller);
            assert_eq!(flags.0, (controller as u32) << 27);
        }
        let mut flags = LifecycleFlags(u32::MAX);
        flags.set_controller(0xFFFF_FFFE);
        assert_eq!(flags.controller(), 2, "the low two bits");
        assert_eq!(flags.0, !(1u32 << 27), "the other bits stay");
    }

    /// A view of `width` bits from `shift` reads exactly those bits: all of
    /// them set gives the largest value, all of them clear gives 0.
    macro_rules! fields {
        ($ty:ident: $($get:ident, $shift:expr, $width:expr);* $(;)?) => {
            $(
                {
                    let mask = ((1u32 << $width) - 1) << $shift;
                    assert_eq!(
                        $ty(mask).$get() as u32,
                        (1u32 << $width) - 1,
                        concat!(stringify!($ty), "::", stringify!($get))
                    );
                    assert_eq!(
                        $ty(!mask).$get() as u32,
                        0,
                        concat!(stringify!($ty), "::", stringify!($get), " ignores the others")
                    );
                }
            )*
        };
    }

    #[test]
    fn every_field_view_reads_exactly_its_bits() {
        fields!(LifecycleFlags: controller, 27, 2);
        fields!(TerritoryFlags: kind_state, 10, 6);
        fields!(BehaviourFlags: placement_value, 7, 9; instance_number, 7, 9; draw_mode, 0, 4);
        fields!(PresentationFlags:
            environment_zone, 24, 8; kind_index, 20, 4; render_mode, 14, 2; shadow_mode, 14, 2;
            blink_state, 12, 2; blink_step, 9, 3; light_mode, 6, 2);
        fields!(ActivityFlags: radius, 16, 16);
        fields!(ActorIds: placement, 21, 11; kind_value, 0, 9);
    }

    #[test]
    fn the_ids_word_splits_into_placement_actor_id_and_the_rest() {
        let ids = ActorIds(0xFFE0_0000 | 0x243 << 9 | 0x1FF);
        assert_eq!(ids.actor_id(), ActorId(0x243));
        assert_eq!(ids.placement(), 0x7FF);
        assert_eq!(ActorIds(0x243 << 9).placement(), 0);
        assert_eq!(ActorIds(0x7FF << 21).actor_id(), ActorId(0));
        let mut ids = ActorIds(u32::MAX);
        ids.set_actor_id(ActorId(0x2A5));
        assert_eq!(ids.0, !(0xFFFu32 << 9) | 0x2A5 << 9);
        ids.set_actor_id(ActorId(0xF2A5));
        assert_eq!(ids.actor_id(), ActorId(0x2A5), "the low twelve bits");
        let mut ids = ActorIds(u32::MAX);
        ids.set_placement(0x123);
        assert_eq!(ids.0, 0x123 << 21 | 0x1F_FFFF);
        ids.set_placement(0xFFFF_F123);
        assert_eq!(ids.placement(), 0x123, "the low eleven bits");
    }

    #[test]
    fn the_kind_value_is_the_low_nine_bits_of_the_ids_word() {
        let ids = ActorIds(0xFFE0_0000 | 0x243 << 9 | 0x1A5);
        assert_eq!(ids.kind_value(), 0x1A5);
        assert_eq!(ids.actor_id(), ActorId(0x243), "the actor id is untouched");
        assert_eq!(ids.placement(), 0x7FF, "the placement is untouched");
        let mut ids = ActorIds(u32::MAX);
        ids.set_kind_value(0x0A5);
        assert_eq!(ids.0, !0x1FFu32 | 0x0A5);
        ids.set_kind_value(0xFFFF_FE5A);
        assert_eq!(ids.kind_value(), 0x05A, "the low nine bits");
        assert_eq!(ids.0 >> 9, u32::MAX >> 9, "the other bits stay");
        let mut ids = ActorIds(0);
        ids.set_kind_value(0x1FF);
        assert_eq!(ids.0, 0x1FF);
    }

    #[test]
    fn territory_bits_sit_where_the_plans_put_them() {
        single_bits!(TerritoryFlags:
            sounds_are_positional, 0; grey_tint, 2; resources_acquired, 3; cutscene_only, 17;
            keeps_environment_zone, 18; shadow_stays_put, 19; fades_with_distance, 20;
            has_single_buffer, 21; alternates, 24);
        setters!(TerritoryFlags:
            set_sounds_are_positional, sounds_are_positional, 0;
            set_grey_tint, grey_tint, 2; set_resources_acquired, resources_acquired, 3;
            set_cutscene_only, cutscene_only, 17;
            set_keeps_environment_zone, keeps_environment_zone, 18;
            set_shadow_stays_put, shadow_stays_put, 19;
            set_fades_with_distance, fades_with_distance, 20;
            set_single_buffered, has_single_buffer, 21);
        assert_eq!(TerritoryFlags(1 << 23).current_buffer(), 1);
        assert_eq!(TerritoryFlags(!(1 << 23)).current_buffer(), 0);
        let mut flags = TerritoryFlags(0);
        flags.toggle_alternation();
        assert_eq!(flags.0, 1 << 23);
        flags.toggle_alternation();
        assert_eq!(flags.0, 0);
    }

    #[test]
    fn the_territory_fields_are_stored_plus_one() {
        assert_eq!(TerritoryFlags(0).territory_group(), -1);
        assert!(!TerritoryFlags(0).has_territory());
        assert_eq!(TerritoryFlags(1 << 25).territory_group(), 0);
        assert!(TerritoryFlags(1 << 25).has_territory());
        assert_eq!(TerritoryFlags(0x7F << 25).territory_group(), 126);
        assert_eq!(TerritoryFlags(0).territory_volume(), -1);
        assert_eq!(TerritoryFlags(1 << 4).territory_volume(), 0);
        assert_eq!(TerritoryFlags(0x3F << 4).territory_volume(), 62);
        let mut flags = TerritoryFlags(u32::MAX);
        flags.set_territory_group(5);
        assert_eq!(flags.0, 6 << 25 | 0x1FF_FFFF);
        flags.set_territory_group(-1);
        assert_eq!(flags.territory_group(), -1);
        assert_eq!(flags.0, 0x1FF_FFFF);
        flags.set_territory_group(127);
        assert_eq!(flags.0 >> 25, 0, "the sum wraps in its seven bits");
        let mut flags = TerritoryFlags(u32::MAX);
        flags.set_territory_volume(2);
        assert_eq!(flags.0, !(0x3Fu32 << 4) | 3 << 4);
        flags.set_territory_volume(-1);
        assert_eq!(flags.territory_volume(), -1);
        assert_eq!(flags.0, !(0x3Fu32 << 4));
    }

    #[test]
    fn the_kind_state_is_six_bits_at_ten() {
        assert_eq!(TerritoryFlags(0x3F << 10).kind_state(), 0x3F);
        assert_eq!(TerritoryFlags(!(0x3Fu32 << 10)).kind_state(), 0);
        let mut flags = TerritoryFlags(u32::MAX);
        flags.set_kind_state(0x15);
        assert_eq!(flags.0, !(0x3Fu32 << 10) | 0x15 << 10);
        flags.set_kind_state(0xFFFF_FF95);
        assert_eq!(flags.kind_state(), 0x15, "the low six bits");
    }

    #[test]
    fn behaviour_bits_sit_where_the_plans_put_them() {
        single_bits!(BehaviourFlags:
            hits_set_up, 31; talk_latched, 30; kind_behaviour_bit_29, 29; accepts_messages, 28;
            animates, 27;
            shadow_keeps_size, 26; lit_alternative, 25; burning, 24; starts_animated, 23;
            first_update_done, 21; has_blob_shadow, 20; kind_latch, 18; in_snapshot, 17;
            lit_by_floor, 6; marker_fixed, 5; alternative_update, 4; snaps_turn, 4;
            fade_is_timed, 4);
        setters!(BehaviourFlags:
            set_hits_set_up, hits_set_up, 31; set_talk_latched, talk_latched, 30;
            set_kind_behaviour_bit_29, kind_behaviour_bit_29, 29;
            set_accepts_messages, accepts_messages, 28; set_animates, animates, 27;
            set_shadow_keeps_size, shadow_keeps_size, 26;
            set_lit_alternative, lit_alternative, 25; set_burning, burning, 24;
            set_starts_animated, starts_animated, 23;
            set_first_update_done, first_update_done, 21;
            set_has_blob_shadow, has_blob_shadow, 20; set_kind_latch, kind_latch, 18;
            set_in_snapshot, in_snapshot, 17; set_lit_by_floor, lit_by_floor, 6;
            set_marker_fixed, marker_fixed, 5;
            set_alternative_update, alternative_update, 4);
    }

    #[test]
    fn the_placement_value_and_the_draw_mode_are_fields() {
        assert_eq!(BehaviourFlags(0x1FF << 7).placement_value(), 0x1FF);
        assert_eq!(BehaviourFlags(0x1FF << 7).instance_number(), 0x1FF);
        assert_eq!(BehaviourFlags(!(0x1FFu32 << 7)).placement_value(), 0);
        let mut flags = BehaviourFlags(u32::MAX);
        flags.set_placement_value(0x0A5);
        assert_eq!(flags.0, !(0x1FFu32 << 7) | 0xA5 << 7);
        flags.set_placement_value(0xFFFF_FEA5);
        assert_eq!(flags.placement_value(), 0x0A5, "the low nine bits");
        assert_eq!(BehaviourFlags(0xF).draw_mode(), 0xF);
        assert_eq!(BehaviourFlags(0x9).draw_mode(), 9);
        assert_eq!(BehaviourFlags(!0xFu32).draw_mode(), 0);
        let mut flags = BehaviourFlags(u32::MAX);
        flags.clear_deletion_bit();
        assert_eq!(flags.0, !(1u32 << 24));
    }

    #[test]
    fn presentation_bits_sit_where_the_plans_put_them() {
        single_bits!(PresentationFlags:
            animation_table_by_message, 19; kind_latch, 18; overlay_resident, 5; bounces, 3;
            presentation_bit_8, 8; presentation_bit_2, 2; drawn_in_colour, 1; is_tinted, 1);
        setters!(PresentationFlags:
            set_animation_table_by_message, animation_table_by_message, 19;
            set_kind_latch, kind_latch, 18; set_overlay_resident, overlay_resident, 5;
            set_presentation_bit_8, presentation_bit_8, 8;
            set_presentation_bit_2, presentation_bit_2, 2;
            set_drawn_in_colour, drawn_in_colour, 1);
        assert_eq!(PresentationFlags(0xAB << 24).environment_zone(), 0xAB);
        assert_eq!(PresentationFlags(0x00FF_FFFF).environment_zone(), 0);
        let mut flags = PresentationFlags(u32::MAX);
        flags.set_environment_zone(0x5A);
        assert_eq!(flags.0, 0x5AFF_FFFF);
        let mut flags = PresentationFlags(u32::MAX);
        flags.clear_deletion_bit();
        assert_eq!(flags.0, !(1u32 << 2));
    }

    #[test]
    fn the_kind_index_is_the_high_nibble_of_the_byte_at_0x79() {
        let mut flags = PresentationFlags(u32::MAX);
        flags.set_kind_index(0x5);
        assert_eq!(flags.0, !(0xFu32 << 20) | 0x5 << 20);
        flags.set_kind_index(0xFFFF_FFFA);
        assert_eq!(flags.kind_index(), 0xA, "the low four bits");
        assert_eq!(flags.0, !(0xFu32 << 20) | 0xA << 20);
        let mut flags = PresentationFlags(0);
        flags.set_kind_index(0xF);
        assert_eq!(flags.0, 0x00F0_0000);
        // The byte at +0x79 is bits 23 to 16: the index is its high nibble.
        assert_eq!(PresentationFlags(0x0080_0000).kind_index(), 8);
        assert_eq!(PresentationFlags(0x000F_0000).kind_index(), 0);
    }

    #[test]
    fn presentation_bit_2_is_the_bit_that_the_deletion_clears() {
        let mut flags = PresentationFlags(0);
        flags.set_presentation_bit_2(true);
        flags.clear_deletion_bit();
        assert!(!flags.presentation_bit_2());
        assert_eq!(flags.0, 0);
    }

    #[test]
    fn the_fade_state_is_the_two_bits_at_sixteen() {
        for (bits, state) in [
            (0, FadeState::None),
            (1, FadeState::In),
            (2, FadeState::OutAndDelete),
            (3, FadeState::Out),
        ] {
            assert_eq!(PresentationFlags(bits << 16).fade_state(), state);
            assert_eq!(
                PresentationFlags(!(3u32 << 16) | bits << 16).fade_state(),
                state
            );
            let mut flags = PresentationFlags(u32::MAX);
            flags.set_fade_state(state);
            assert_eq!(flags.0, !(3u32 << 16) | bits << 16);
            assert_eq!(FadeState::from_bits(bits), state);
            assert_eq!(state.to_bits(), bits);
            assert_eq!(PresentationFlags(bits << 16).fading(), bits != 0);
        }
        assert_eq!(FadeState::from_bits(0xFFFF_FFFE), FadeState::OutAndDelete);
    }

    #[test]
    fn presentation_fields_sit_where_the_plans_put_them() {
        for (shift, width) in [(14, 2), (12, 2), (9, 3), (6, 2)] {
            let mask = ((1u32 << width) - 1) << shift;
            let word = PresentationFlags(mask);
            let (render, shadow, state, step, light) = (
                word.render_mode(),
                word.shadow_mode(),
                word.blink_state(),
                word.blink_step(),
                word.light_mode(),
            );
            let expected = (1 << width) - 1;
            match shift {
                14 => assert_eq!(
                    (render, shadow, state, step, light),
                    (expected, expected, 0, 0, 0)
                ),
                12 => assert_eq!((render, shadow, state, step, light), (0, 0, expected, 0, 0)),
                9 => assert_eq!((render, shadow, state, step, light), (0, 0, 0, expected, 0)),
                _ => assert_eq!((render, shadow, state, step, light), (0, 0, 0, 0, expected)),
            }
        }
        let mut flags = PresentationFlags(u32::MAX);
        flags.set_render_mode(1);
        assert_eq!(flags.0, !(3u32 << 14) | 1 << 14);
        flags.set_shadow_mode(2);
        assert_eq!(flags.render_mode(), 2);
        flags.set_blink_state(2);
        assert_eq!(flags.0 >> 12 & 3, 2);
        flags.set_blink_step(5);
        assert_eq!(flags.0 >> 9 & 7, 5);
        flags.set_light_mode(0);
        assert!(!flags.has_instance_variant());
        flags.set_light_mode(2);
        assert!(flags.has_instance_variant());
        assert_eq!(flags.0 >> 6 & 3, 2);
        assert!(PresentationFlags(1 << 6).has_instance_variant());
        assert!(PresentationFlags(1 << 7).has_instance_variant());
        assert!(!PresentationFlags(!(3u32 << 6)).has_instance_variant());
    }

    #[test]
    fn activity_bits_sit_where_stage_f_and_the_plans_put_them() {
        single_bits!(ActivityFlags:
            activated, 15; active, 14; active_while_flagged, 13; drawn_this_frame, 12);
        setters!(ActivityFlags:
            set_activated, activated, 15; set_active, active, 14;
            set_active_while_flagged, active_while_flagged, 13;
            set_drawn_this_frame, drawn_this_frame, 12);
        let mut flags = ActivityFlags(u32::MAX);
        flags.clear_drawn_this_frame();
        assert_eq!(flags.0, !(1u32 << 12));
        assert_eq!(ActivityFlags(0xABCD_0000).radius(), 0xABCD);
        assert_eq!(ActivityFlags(0xFFFF).radius(), 0);
        let mut flags = ActivityFlags(u32::MAX);
        flags.set_radius(0x1234);
        assert_eq!(flags.0, 0x1234_FFFF);
    }

    #[test]
    fn the_path_follower_is_the_low_twelve_bits() {
        assert_eq!(ActivityFlags(0).path_follower(), None);
        assert_eq!(ActivityFlags(0xFFFF_F000).path_follower(), None);
        assert_eq!(
            ActivityFlags(0x0000_0ABC).path_follower(),
            PathFollowerId::from_raw(0xABC)
        );
        let mut flags = ActivityFlags(u32::MAX);
        flags.set_path_follower(PathFollowerId::from_raw(0x123));
        assert_eq!(flags.0, 0xFFFF_F123);
        flags.set_path_follower(None);
        assert_eq!(flags.0, 0xFFFF_F000);
        flags.set_path_follower(PathFollowerId::from_raw(0xFABC));
        assert_eq!(flags.0, 0xFFFF_FABC, "the low twelve bits");
    }

    #[test]
    fn component_bits_sit_where_the_plans_put_them() {
        single_bits!(ComponentFlags:
            is_mirrored, 31; skips_frustum_test, 30; has_draw_offset, 16;
            shadow_at_spawn, 16; instance_is_tinted, 15);
        setters!(ComponentFlags:
            set_mirrored, is_mirrored, 31; set_skips_frustum_test, skips_frustum_test, 30;
            set_has_draw_offset, has_draw_offset, 16;
            set_shadow_at_spawn, shadow_at_spawn, 16;
            set_instance_tinted, instance_is_tinted, 15);
    }

    #[test]
    fn the_respawn_record_is_ten_bits_at_twenty() {
        assert_eq!(ComponentFlags(0).respawn_record(), None);
        assert_eq!(ComponentFlags(!(0x3FFu32 << 20)).respawn_record(), None);
        assert_eq!(
            ComponentFlags(0x2A5 << 20).respawn_record(),
            RespawnId::from_raw(0x2A5)
        );
        let mut flags = ComponentFlags(u32::MAX);
        flags.set_respawn_record(RespawnId::from_raw(0x155));
        assert_eq!(flags.0, 0xC000_0000 | 0x155 << 20 | 0xF_FFFF);
        flags.set_respawn_record(None);
        assert_eq!(flags.0, 0xC00F_FFFF);
        flags.set_respawn_record(RespawnId::from_raw(0xFFFF));
        assert_eq!(flags.0, 0xFFFF_FFFF, "the low ten bits");
    }

    #[test]
    fn the_expression_slot_is_stored_plus_one() {
        assert_eq!(ComponentFlags(0).expression_slot(), None);
        assert_eq!(ComponentFlags(1 << 18).expression_slot(), Some(0));
        assert_eq!(ComponentFlags(2 << 18).expression_slot(), Some(1));
        assert_eq!(ComponentFlags(3 << 18).expression_slot(), Some(2));
        assert_eq!(ComponentFlags(!(3u32 << 18)).expression_slot(), None);
        let mut flags = ComponentFlags(u32::MAX);
        flags.set_expression_slot(Some(1));
        assert_eq!(flags.0, !(3u32 << 18) | 2 << 18);
        flags.set_expression_slot(None);
        assert_eq!(flags.0, !(3u32 << 18));
    }
}
