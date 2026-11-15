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

use super::components::{AnimationId, FloorRecordId, MeshFxId};
use super::flags::{
    ActivityFlags, ActorIds, BehaviourFlags, ComponentFlags, LifecycleFlags, PresentationFlags,
    TerritoryFlags,
};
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
/// The fields the ported functions read or write are named (the table of
/// the interface plan of wave 4a, §4.1); the rest are placeholders that the
/// units of wave 4a name (R-5.1, lesson L1).
#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    /// The actor's marker (+0x00): its stable id. `None` in a new actor
    /// until the spawn gives it one.
    pub marker: Option<MarkerId>,
    /// Where the actor is (+0x04).
    pub position: Vec3,
    /// The actor's kind (+0x10); `None` in a new actor.
    pub kind: Option<KindRef>,
    /// TODO(wave 4a, groups 2 and 1): a word of the constructor, the kind's
    /// local block and a float, bytes 0x14 to 0x37.
    pub unknown_14: [u8; 0x24],
    /// The actor's scale (+0x38); a marker's radius and centre grow with it.
    pub scale: f32,
    /// TODO(wave 4a, groups 2 and 1): a marker, bytes 0x3C to 0x3F.
    pub unknown_3c: [u8; 4],
    /// The linked actor's marker (+0x40); marking either actor for deletion
    /// marks both.
    pub link: Option<MarkerId>,
    /// The rotation in degrees (+0x44): pitch, yaw, roll.
    pub rotation: Vec3,
    /// TODO(wave 4a, groups 1 and 3): the target angles, health and model
    /// data, bytes 0x50 to 0x63.
    pub unknown_50: [u8; 0x14],
    /// The flag word at +0x64.
    pub lifecycle: LifecycleFlags,
    /// TODO(wave 4a, group 1): two model metrics, bytes 0x68 to 0x6B.
    pub unknown_68: [u8; 4],
    /// The word at +0x6C that holds the actor id.
    pub ids: ActorIds,
    /// The word at +0x70: territory and resource options.
    pub territory: TerritoryFlags,
    /// The flag word at +0x74.
    pub behaviour: BehaviourFlags,
    /// The flag word at +0x78: fade and draw options.
    pub presentation: PresentationFlags,
    /// The word at +0x7C: radius, activity and the path follower.
    pub activity: ActivityFlags,
    /// TODO(wave 4a, group 1): the surface attachment, bytes 0x80 to 0x81.
    pub unknown_80: [u8; 2],
    /// The kind's three extra data blocks (+0x82, handles of the original's
    /// movable heap blocks): owned buffers (decision A5 of stage F, D-20),
    /// `None` where the original's handle is 0. Their length is the size
    /// asked for, rounded up to a multiple of four.
    pub local_data: [Option<Vec<u8>>; 3],
    /// TODO(wave 4a, group 1): the model's height range, bytes 0x88 to 0x8B.
    pub unknown_88: [u8; 4],
    /// The actor's animation controller (+0x8C).
    pub animation: Option<AnimationId>,
    /// The actor's floor record (+0x8E).
    pub floor: Option<FloorRecordId>,
    /// The actor's mesh effect (+0x90).
    pub mesh_fx: Option<MeshFxId>,
    /// TODO(wave 4a, group 3): the collision scale, bytes 0x92 to 0x93.
    pub unknown_92: [u8; 2],
    /// The word at +0x94: the respawn record and constructor options.
    pub components: ComponentFlags,
    /// TODO(wave 4a, group 1): tint and alpha, bytes 0x98 to 0x9B.
    pub unknown_98: [u8; 4],
}

impl Default for Actor {
    /// The zeroed actor that [`Actors::push`] appends.
    fn default() -> Self {
        Actor {
            marker: None,
            position: Vec3::default(),
            kind: None,
            unknown_14: [0; 0x24],
            scale: 0.0,
            unknown_3c: [0; 4],
            link: None,
            rotation: Vec3::default(),
            unknown_50: [0; 0x14],
            lifecycle: LifecycleFlags(0),
            unknown_68: [0; 4],
            ids: ActorIds(0),
            territory: TerritoryFlags(0),
            behaviour: BehaviourFlags(0),
            presentation: PresentationFlags(0),
            activity: ActivityFlags(0),
            unknown_80: [0; 2],
            local_data: [None, None, None],
            unknown_88: [0; 4],
            animation: None,
            floor: None,
            mesh_fx: None,
            unknown_92: [0; 2],
            components: ComponentFlags(0),
            unknown_98: [0; 4],
        }
    }
}

impl Actor {
    /// Resizes extra data block `slot` to `size` bytes, rounded up to a
    /// multiple of four, and returns it; a missing block is made. New bytes
    /// are zero. A size of 0 frees the block, and `None` is returned.
    ///
    /// **\[A\]** The original zeroes a grown block from the size of its heap
    /// block, which may be larger than the size asked for before; the port
    /// zeroes from the size asked for. Equal as long as no kind reads past
    /// the size it asked for.
    ///
    /// # Panics
    ///
    /// If `slot` is 3 or more (the original writes past the three handles).
    #[doc(alias = "func_800FFECC")]
    #[doc(alias = "func_80100074")]
    pub fn resize_local_data(&mut self, slot: usize, size: u32) -> Option<&mut [u8]> {
        let block = &mut self.local_data[slot];
        if size == 0 {
            *block = None;
            return None;
        }
        // The original's mask also clears the sign bit.
        let rounded = (size.wrapping_add(3) & 0x7FFF_FFFC) as usize;
        let data = block.get_or_insert_with(Vec::new);
        data.resize(rounded, 0);
        Some(data.as_mut_slice())
    }

    /// Extra data block `slot`, if it exists.
    ///
    /// # Panics
    ///
    /// As [`Actor::resize_local_data`].
    #[doc(alias = "func_80100094")]
    pub fn local_data(&self, slot: usize) -> Option<&[u8]> {
        self.local_data[slot].as_deref()
    }

    /// Extra data block `slot`, to change it.
    ///
    /// # Panics
    ///
    /// As [`Actor::resize_local_data`].
    pub fn local_data_mut(&mut self, slot: usize) -> Option<&mut [u8]> {
        self.local_data[slot].as_deref_mut()
    }

    /// Extra data block `slot`, made with `size` bytes if it is missing;
    /// `None` if it is missing and `size` is 0.
    ///
    /// # Panics
    ///
    /// As [`Actor::resize_local_data`].
    #[doc(alias = "func_801000D8")]
    pub fn local_data_or_new(&mut self, slot: usize, size: u32) -> Option<&mut [u8]> {
        if self.local_data[slot].is_none() {
            self.resize_local_data(slot, size);
        }
        self.local_data_mut(slot)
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
