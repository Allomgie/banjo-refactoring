//! The actor array (`D_80136EE0`, `core2/1EDFED0.c`): every live actor, in
//! the order the original keeps them.
//!
//! The original holds the actors in a growable heap vector of 0x9C-byte
//! elements. The port holds a `Vec<Actor>` behind an `Option`: the array
//! does not exist before [`Actors::init`] and after [`Actors::free`], and
//! the readers answer for that case as the original does (count 0, no
//! actor, the cursor left alone).
//!
//! The order is behaviour (R-4.10): every loop over the actors runs by
//! index, and removal moves the last actor into the hole
//! ([`Actors::remove`], the original's unordered erase, `Vec::swap_remove`).
//! An actor's index therefore changes; its stable id is its marker
//! ([`MarkerId`]), which holds the current index and which the removal
//! keeps up to date.
//!
//! - **\[E\]** The original's vector grows by five elements when it is full
//!   and starts with room for 30 (`vector_new(0x9C, 0x1E)`); a `Vec` grows
//!   on its own. The room is not game state: nothing reads it but the
//!   vector (D-20). The re-basing after a heap defragmentation
//!   (`func_80106630`) is not ported: a `Vec` never moves under its owner.
//! - **\[A\]** Every caller passes an index inside the array to
//!   [`Actors::remove`] and [`Actors::get`]; the original checks nothing
//!   and works on the memory past the last actor, the port panics.
//! - **\[A\]** The actor that [`Actors::remove`] moves has a marker; the
//!   original writes through the pointer without a test.
//!
//! The four cursors are the original's: an index the caller keeps between
//! calls ([`ActorCursor`]). They hold no borrow of the array, so a loop can
//! call into the rest of the game between steps; the reverse cursor clamps
//! to the current count, so it survives removals, and actors appended
//! during a loop lie behind it.

use super::kind::KindRef;
use super::markers::{MarkerId, Markers};
use bt_core::math::vec3::Vec3;

/// The room the original's vector starts with.
pub const INITIAL_ROOM: usize = 30;

/// An actor's position in the array: the original's index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorIndex(pub usize);

/// The position a loop over the actors has reached; the caller keeps it
/// between steps. The original's `int`: it may lie outside the array, and
/// each step clamps or wraps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorCursor(pub i32);

/// One actor, 0x9C bytes in the original.
///
/// The fields the skeleton reads are named; the rest are placeholders that
/// the units of wave 4a name (R-5.1).
#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    /// The actor's marker (+0x00): its stable id. `None` in a new actor
    /// until the spawn gives it one.
    pub marker: Option<MarkerId>,
    /// Where the actor is (+0x04).
    pub position: Vec3,
    /// The actor's kind (+0x10); `None` in a new actor.
    pub kind: Option<KindRef>,
    /// TODO(stage F, `core2/1ED8C80.c`): local state, scale, links and
    /// rotation, bytes 0x14 to 0x63.
    pub unknown_14: [u8; 0x50],
    /// The flag word at +0x64.
    pub lifecycle: LifecycleFlags,
    /// TODO(stage F): bytes 0x68 to 0x6B.
    pub unknown_68: [u8; 4],
    /// The word at +0x6C that holds the actor id.
    pub ids: ActorIds,
    /// TODO(stage F): bytes 0x70 to 0x73.
    pub unknown_70: [u8; 4],
    /// The flag word at +0x74.
    pub behaviour: BehaviourFlags,
    /// TODO(stage F, `core2/1ED8C80.c`): flags, components and alpha,
    /// bytes 0x78 to 0x9B.
    pub unknown_78: [u8; 0x24],
}

impl Default for Actor {
    /// The zeroed actor that [`Actors::push`] appends.
    fn default() -> Self {
        Actor {
            marker: None,
            position: Vec3::default(),
            kind: None,
            unknown_14: [0; 0x50],
            lifecycle: LifecycleFlags(0),
            unknown_68: [0; 4],
            ids: ActorIds(0),
            unknown_70: [0; 4],
            behaviour: BehaviourFlags(0),
            unknown_78: [0; 0x24],
        }
    }
}

/// The flag word at +0x64. The bits the framework does not name stay in
/// the word: they belong to the kinds and to modules not yet ported.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifecycleFlags(pub u32);

impl LifecycleFlags {
    /// Bit 17: the actor is marked for deletion; the loops skip it.
    pub fn pending_delete(self) -> bool {
        self.0 & 1 << 17 != 0
    }
}

/// The word at +0x6C. Bits 20 to 9 are the actor id (the kind's number in
/// the game's tables); the others stay in the word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorIds(pub u32);

impl ActorIds {
    /// The actor id, bits 20 to 9.
    pub fn actor_id(self) -> u32 {
        (self.0 << 11) >> 20
    }
}

/// The flag word at +0x74. The bits the framework does not name stay in
/// the word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BehaviourFlags(pub u32);

impl BehaviourFlags {
    /// Bit 28: the actor accepts messages.
    pub fn accepts_messages(self) -> bool {
        self.0 & 1 << 28 != 0
    }
}

/// The actor array.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Actors {
    list: Option<Vec<Actor>>,
}

impl Actors {
    /// An array that holds these actors.
    pub fn from_actors(actors: Vec<Actor>) -> Self {
        Actors { list: Some(actors) }
    }

    /// The actors in their order, `None` if the array does not exist.
    pub fn as_slice(&self) -> Option<&[Actor]> {
        self.list.as_deref()
    }

    /// Creates the array, empty. An array that exists is replaced.
    #[doc(alias = "func_801065E0")]
    pub fn init(&mut self) {
        self.list = Some(Vec::with_capacity(INITIAL_ROOM));
    }

    /// Frees the array; it no longer exists.
    #[doc(alias = "func_80106608")]
    pub fn free(&mut self) {
        self.list = None;
    }

    /// Appends a zeroed actor and returns its index.
    ///
    /// # Panics
    ///
    /// If the array does not exist (the original reads through the NULL
    /// vector).
    #[doc(alias = "func_80106668")]
    pub fn push(&mut self) -> ActorIndex {
        let list = self.list.as_mut().expect("the actor array exists");
        list.push(Actor::default());
        ActorIndex(list.len() - 1)
    }

    /// Removes the actor at `index`: the last actor takes its place, and
    /// that actor's marker gets its new index.
    ///
    /// # Panics
    ///
    /// If the array does not exist, if `index` lies outside it, or if the
    /// moved actor has no marker (see the module's assumptions).
    #[doc(alias = "func_801066C0")]
    pub fn remove(&mut self, markers: &mut Markers, index: ActorIndex) {
        let list = self.list.as_mut().expect("the actor array exists");
        list.swap_remove(index.0);
        if let Some(moved) = list.get(index.0) {
            let marker = moved.marker.expect("a moved actor has a marker");
            markers.get_mut(marker).set_actor_index(index);
        }
    }

    /// The number of actors; 0 if the array does not exist.
    #[doc(alias = "func_80106730")]
    pub fn count(&self) -> usize {
        self.list.as_ref().map_or(0, Vec::len)
    }

    /// The actor at `index`.
    ///
    /// # Panics
    ///
    /// If the array does not exist or `index` lies outside it.
    #[doc(alias = "func_80106768")]
    pub fn get(&self, index: ActorIndex) -> &Actor {
        &self.list.as_ref().expect("the actor array exists")[index.0]
    }

    /// The actor at `index`, to change it.
    ///
    /// # Panics
    ///
    /// As [`Actors::get`].
    pub fn get_mut(&mut self, index: ActorIndex) -> &mut Actor {
        &mut self.list.as_mut().expect("the actor array exists")[index.0]
    }

    /// The index of the actor a marker belongs to, as the marker holds it.
    /// Nothing is checked: the index may lie outside the array, and the
    /// marker may belong to no actor.
    ///
    /// # Panics
    ///
    /// If the array does not exist (the original reads through the NULL
    /// vector).
    #[doc(alias = "func_80106790")]
    pub fn of_marker(&self, markers: &Markers, marker: MarkerId) -> ActorIndex {
        assert!(self.list.is_some(), "the actor array exists");
        markers.get(marker).actor_index()
    }

    /// Starts a loop backwards: puts the cursor on the last actor and
    /// returns its index; `None` for an empty array (the cursor is then
    /// -1). If the array does not exist the cursor stays as it is.
    #[doc(alias = "func_801067C4")]
    pub fn last(&self, cursor: &mut ActorCursor) -> Option<ActorIndex> {
        let list = self.list.as_ref()?;
        cursor.0 = list.len() as i32 - 1;
        (cursor.0 >= 0).then_some(ActorIndex(cursor.0 as usize))
    }

    /// Steps a backward loop to the previous actor and returns its index;
    /// `None` at the end. A cursor past the end (actors were removed since
    /// the last step) is first clamped to the count.
    #[doc(alias = "func_8010682C")]
    pub fn previous(&self, cursor: &mut ActorCursor) -> Option<ActorIndex> {
        let count = self.list.as_ref()?.len() as i32;
        if cursor.0 >= count {
            cursor.0 = count;
        }
        if cursor.0 > 0 {
            cursor.0 -= 1;
            return Some(ActorIndex(cursor.0 as usize));
        }
        None
    }

    /// The actor at the cursor of a round-robin pass, the cursor reset to
    /// 0 when it lies outside the array; `None` for an empty array. The
    /// cursor does not advance.
    #[doc(alias = "func_801068A8")]
    pub fn round_robin(&self, cursor: &mut ActorCursor) -> Option<ActorIndex> {
        let count = self.list.as_ref()?.len() as i32;
        if count <= 0 {
            return None;
        }
        if cursor.0 < 0 || cursor.0 >= count {
            cursor.0 = 0;
        }
        Some(ActorIndex(cursor.0 as usize))
    }

    /// Steps a backward round-robin pass: the cursor goes back by one,
    /// wrapping to the last actor, and the actor there is returned; `None`
    /// for an empty array (the cursor is then -1).
    #[doc(alias = "func_80106920")]
    pub fn round_robin_back(&self, cursor: &mut ActorCursor) -> Option<ActorIndex> {
        let count = self.list.as_ref()?.len() as i32;
        cursor.0 = cursor.0.wrapping_sub(1);
        if cursor.0 < 0 || cursor.0 >= count {
            cursor.0 = count - 1;
        }
        (cursor.0 >= 0).then_some(ActorIndex(cursor.0 as usize))
    }

    /// Whether a marker belongs to an actor whose index lies inside the
    /// array. `false` without a marker or without the array.
    #[doc(alias = "func_801069A4")]
    pub fn holds_marker(&self, markers: &Markers, marker: Option<MarkerId>) -> bool {
        let Some(list) = self.list.as_ref() else {
            return false;
        };
        let Some(marker) = marker.map(|id| markers.get(id)) else {
            return false;
        };
        marker.has_actor() && marker.actor_index().0 < list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers_for(actors: &mut Actors, markers: &mut Markers, n: usize) {
        actors.init();
        for i in 0..n {
            let index = actors.push();
            assert_eq!(index, ActorIndex(i));
            let id = MarkerId(i as u8 + 10);
            actors.get_mut(index).marker = Some(id);
            let marker = markers.get_mut(id);
            marker.flags = 1;
            marker.actor_slot = 0x1F;
            marker.set_actor_index(index);
        }
    }

    #[test]
    fn removal_moves_the_last_actor_and_keeps_its_marker_current() {
        let (mut actors, mut markers) = (Actors::default(), Markers::default());
        markers_for(&mut actors, &mut markers, 4);
        actors.remove(&mut markers, ActorIndex(1));
        assert_eq!(actors.count(), 3);
        assert_eq!(actors.get(ActorIndex(1)).marker, Some(MarkerId(13)));
        let moved = markers.get(MarkerId(13));
        assert_eq!(moved.actor_index(), ActorIndex(1));
        assert_eq!(moved.actor_slot & 0x1F, 0x1F, "the low bits stay");
        assert_eq!(actors.of_marker(&markers, MarkerId(13)), ActorIndex(1));
        // Removing the last actor moves nothing.
        actors.remove(&mut markers, ActorIndex(2));
        assert_eq!(actors.count(), 2);
    }

    #[test]
    fn a_backward_loop_survives_removals_and_skips_appended_actors() {
        let (mut actors, mut markers) = (Actors::default(), Markers::default());
        markers_for(&mut actors, &mut markers, 5);
        let mut cursor = ActorCursor::default();
        let mut seen = Vec::new();
        let mut next = actors.last(&mut cursor);
        while let Some(index) = next {
            seen.push(actors.get(index).marker);
            if index == ActorIndex(3) {
                // Removes two actors behind and appends one.
                actors.remove(&mut markers, ActorIndex(4));
                actors.remove(&mut markers, ActorIndex(3));
                let new = actors.push();
                actors.get_mut(new).marker = Some(MarkerId(99));
            }
            next = actors.previous(&mut cursor);
        }
        let ids: Vec<u8> = seen.iter().map(|m| m.unwrap().0).collect();
        assert_eq!(ids, [14, 13, 12, 11, 10]);
    }

    #[test]
    fn no_array_means_no_actors_and_an_untouched_cursor() {
        let mut actors = Actors::default();
        let mut cursor = ActorCursor(7);
        assert_eq!(actors.count(), 0);
        assert_eq!(actors.last(&mut cursor), None);
        assert_eq!(actors.previous(&mut cursor), None);
        assert_eq!(actors.round_robin(&mut cursor), None);
        assert_eq!(actors.round_robin_back(&mut cursor), None);
        assert_eq!(cursor, ActorCursor(7));
        assert!(!actors.holds_marker(&Markers::default(), Some(MarkerId(0))));
        actors.init();
        assert_eq!(actors.round_robin_back(&mut cursor), None);
        assert_eq!(cursor, ActorCursor(-1));
        actors.free();
        assert_eq!(actors.as_slice(), None);
    }

    /// The paths the oracle cannot compare: the original reads through the
    /// NULL vector (a bad address), the port panics.
    #[test]
    fn reading_through_a_missing_array_panics() {
        let quiet = |f: &mut dyn FnMut()| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err()
        };
        let mut actors = Actors::default();
        let mut markers = Markers::default();
        assert!(quiet(&mut || {
            actors.push();
        }));
        assert!(quiet(&mut || actors.remove(&mut markers, ActorIndex(0))));
        assert!(quiet(&mut || {
            actors.get(ActorIndex(0));
        }));
        assert!(quiet(&mut || {
            actors.of_marker(&markers, MarkerId(0));
        }));
    }

    /// A NULL marker, which the oracle's inputs cannot be.
    #[test]
    fn no_marker_is_not_held() {
        let (mut actors, mut markers) = (Actors::default(), Markers::default());
        markers_for(&mut actors, &mut markers, 2);
        assert!(!actors.holds_marker(&markers, None));
        assert!(actors.holds_marker(&markers, Some(MarkerId(11))));
    }

    #[test]
    fn the_backward_round_robin_wraps_from_the_lowest_cursor() {
        let (mut actors, mut markers) = (Actors::default(), Markers::default());
        markers_for(&mut actors, &mut markers, 3);
        let mut cursor = ActorCursor(i32::MIN);
        assert_eq!(actors.round_robin_back(&mut cursor), Some(ActorIndex(2)));
        assert_eq!(cursor, ActorCursor(2));
    }
}
