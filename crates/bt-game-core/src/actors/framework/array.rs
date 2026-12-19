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
//! The actor's collision scale (`func_8010A3E8`, `func_8010A40C`; wave 4a,
//! step K0-g3) is an 8.8 fixed-point halfword: [`Actor::set_collision_scale`]
//! truncates `256 * scale` to an integer (the console stops outside the
//! integer range, and the port panics) and keeps its low 16 bits, so a scale of
//! 128.0 or more wraps; [`Actor::collision_scale`] reads it back as a float.
//!
//! The four cursors are the original's: an index the caller keeps between
//! calls ([`ActorCursor`]). They hold no borrow of the array, so a loop can
//! call into the rest of the game between steps; the reverse cursor clamps
//! to the current count, so it survives removals, and actors appended
//! during a loop lie behind it.

use super::components::{AnimationId, FloorRecordId, MeshFxId, SurfaceAttachmentId};
use super::flags::{
    ActivityFlags, ActorIds, BehaviourFlags, ComponentFlags, LifecycleFlags, PresentationFlags,
    TerritoryFlags,
};
use super::kind::KindRef;
use super::local::{KindBlock, RawLocal};
use super::markers::{MarkerId, Markers};
use bt_audio::sfx::SourceId;
use bt_core::math::color::Rgb8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::model::vertex_instances::InstanceId;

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
/// Every byte has a field, in the original's order (R-order). The fields
/// follow the table of the interface plan of wave 4a (§4.1) as the group
/// plans completed it (L1): group 1 names the body (rotation targets, model
/// metrics, tint), group 2 the constructor's fields, group 3 the collision
/// scale. The flag words are newtypes ([`flags`](super::flags)); the ids of
/// the components are typed ([`components`](super::components)).
#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    /// The actor's marker (+0x00): its stable id. `None` in a new actor
    /// until the spawn gives it one.
    pub marker: Option<MarkerId>,
    /// Where the actor is (+0x04).
    pub position: Vec3,
    /// The actor's kind (+0x10); `None` in a new actor.
    pub kind: Option<KindRef>,
    /// The filter of the collision casts the actor makes (+0x14): the
    /// constructor stores a constant, the respawn sets one bit, and every
    /// reader passes the word as the mask of a cast (`func_800BEF00`,
    /// `func_800C6A7C`). Its bits are `world::spatial`'s
    /// ([`SurfaceFlags`](crate::world::spatial::SurfaceFlags)); the word stays
    /// a `u32` until 4b names them (group 2).
    pub collision_filter: u32,
    /// The kind's own state (+0x18 to +0x37, [`Actor::LOCAL_SIZE`] bytes):
    /// every kind casts it to its own struct (Q-4a-3, decided in wave 5's
    /// kind pattern: a [`KindBlock`], empty for the zeroed block, otherwise
    /// the kind's typed state or [`RawLocal`] bytes).
    /// Its neutral views are `velocity` (+0x28) and `gravity` (+0x34), for
    /// the movement of 4d (P4-01).
    pub local: KindBlock,
    /// The actor's scale (+0x38); a marker's radius and centre grow with it.
    pub scale: f32,
    /// A second actor's marker that a kind keeps (+0x3C; `ch/boxingglove.c`,
    /// `ch/dino/switches.c`, `ch/gobi/hailfire.c`; O4: tested for NULL). The
    /// snapshot clears it (group 2). Group 3 (`damage_targets.md` 4,
    /// `search_links.md`) calls the same field `target`: the marker another
    /// actor made this actor's target (`func_80109FB8`, `kit::find`); the
    /// name here is group 2's, each plan's text names the other (the
    /// precedent is Q-4a-10, step R-D).
    pub partner: Option<MarkerId>,
    /// The linked actor's marker (+0x40); marking either actor for deletion
    /// marks both.
    pub link: Option<MarkerId>,
    /// The rotation in degrees (+0x44): pitch, yaw, roll.
    pub rotation: Vec3,
    /// The pitch the rotation turns towards (+0x50; group 1,
    /// `core2/1EDC070.c`).
    pub target_pitch: f32,
    /// The yaw the rotation turns towards (+0x54; the constructor sets it
    /// with the yaw).
    pub target_yaw: f32,
    /// The actor's timer (+0x58): the neutral field of wave 5's kinds
    /// (P1-17: 5-0's `timer`, T25); no unit of 4a uses it.
    pub timer: f32,
    /// The actor's three health counters (+0x5C; group 3, `func_80108F08`
    /// moved to `subsystems::combat`; the constructor fills them).
    pub health: [u8; 3],
    /// The source of the actor's loop sound (+0x5F; `kit::audio`); `None`
    /// for the stored 0 (O4: every test is `!= 0`).
    pub loop_sound: Option<SourceId>,
    /// The actor's vertex instance (+0x60); `None` for the stored 0.
    pub vertex_instance: Option<InstanceId>,
    /// The radius of the actor's model as it was measured (+0x62; group 1).
    /// Readers outside group 1 read the halfword as unsigned (Q-g3-15).
    pub model_radius: i16,
    /// The flag word at +0x64.
    pub lifecycle: LifecycleFlags,
    /// The first radius in the header of the model's vertex list (+0x68;
    /// group 1; read unsigned).
    pub vertex_radius: u16,
    /// The second radius in the header of the model's vertex list (+0x6A;
    /// group 1; read unsigned).
    pub vertex_draw_radius: u16,
    /// The word at +0x6C that holds the placement number and the actor id.
    pub ids: ActorIds,
    /// The word at +0x70: territory and resource options.
    pub territory: TerritoryFlags,
    /// The flag word at +0x74.
    pub behaviour: BehaviourFlags,
    /// The flag word at +0x78: fade and draw options.
    pub presentation: PresentationFlags,
    /// The word at +0x7C: radius, activity and the path follower.
    pub activity: ActivityFlags,
    /// The actor's surface attachment (+0x80; group 1: the carry code of
    /// group 3 reads it); `None` for the stored 0.
    pub surface_attachment: Option<SurfaceAttachmentId>,
    /// The kind's three extra data blocks (+0x82, handles of the original's
    /// movable heap blocks): owned blocks (decision A5 of stage F, D-20),
    /// empty where the original's handle is 0. A raw block's length is the
    /// size asked for, rounded up to a multiple of four.
    pub local_data: [KindBlock; 3],
    /// The lowest y of the actor's model (+0x88; group 1).
    pub model_min_y: i16,
    /// The highest y of the actor's model (+0x8A; group 1).
    pub model_max_y: i16,
    /// The actor's animation controller (+0x8C).
    pub animation: Option<AnimationId>,
    /// The actor's floor record (+0x8E).
    pub floor: Option<FloorRecordId>,
    /// The actor's mesh effect (+0x90).
    pub mesh_fx: Option<MeshFxId>,
    /// The scale of the actor's collision sphere in 8.8 fixed point (+0x92;
    /// group 3: the setter stores a converted float, so the halfword stays
    /// raw, O1-like).
    pub collision_scale: i16,
    /// The word at +0x94: the respawn record and options of the constructor.
    pub components: ComponentFlags,
    /// The tint laid over the actor (+0x98; `kit::fade`, the floor tint).
    pub tint: Rgb8,
    /// The actor's alpha (+0x9B; `kit::fade`).
    pub alpha: u8,
}

impl Default for Actor {
    /// The zeroed actor that [`Actors::push`] appends.
    fn default() -> Self {
        Actor {
            marker: None,
            position: Vec3::default(),
            kind: None,
            collision_filter: 0,
            local: KindBlock::default(),
            scale: 0.0,
            partner: None,
            link: None,
            rotation: Vec3::default(),
            target_pitch: 0.0,
            target_yaw: 0.0,
            timer: 0.0,
            health: [0; 3],
            loop_sound: None,
            vertex_instance: None,
            model_radius: 0,
            lifecycle: LifecycleFlags(0),
            vertex_radius: 0,
            vertex_draw_radius: 0,
            ids: ActorIds(0),
            territory: TerritoryFlags(0),
            behaviour: BehaviourFlags(0),
            presentation: PresentationFlags(0),
            activity: ActivityFlags(0),
            surface_attachment: None,
            local_data: [
                KindBlock::default(),
                KindBlock::default(),
                KindBlock::default(),
            ],
            model_min_y: 0,
            model_max_y: 0,
            animation: None,
            floor: None,
            mesh_fx: None,
            collision_scale: 0,
            components: ComponentFlags(0),
            tint: Rgb8::default(),
            alpha: 0,
        }
    }
}

impl Actor {
    /// The size of the kind's own state, [`Actor::local`] (Q-4a-3: the C
    /// settled 0x20 bytes; there is no separate `unknown_34`).
    pub const LOCAL_SIZE: usize = 0x20;

    /// Stores the collision scale (`scale` times 256, in 8.8 fixed point,
    /// the low 16 bits of the truncated product; a scale of 128.0 or more
    /// wraps).
    ///
    /// # Panics
    ///
    /// For a scale whose product does not convert to an integer (NaN,
    /// infinite, or beyond 2^31): the console stops there. Nothing is stored
    /// then.
    #[doc(alias = "func_8010A3E8")]
    pub fn set_collision_scale(&mut self, scale: f32) {
        let fixed = truncate_to_i32(256.0 * scale);
        self.collision_scale = fixed as i16;
    }

    /// The collision scale as a float: the stored 8.8 fixed-point halfword
    /// times 1/256.
    #[doc(alias = "func_8010A40C")]
    pub fn collision_scale(&self) -> f32 {
        f32::from(self.collision_scale) * 0.00390625
    }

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
            block.clear();
            return None;
        }
        // The original's mask also clears the sign bit.
        let rounded = (size.wrapping_add(3) & 0x7FFF_FFFC) as usize;
        if block.is_empty() {
            block.set(RawLocal::default());
        }
        let data = &mut block.expect_mut::<RawLocal>().0;
        data.resize(rounded, 0);
        Some(data.as_mut_slice())
    }

    /// Extra data block `slot`, if it exists.
    ///
    /// # Panics
    ///
    /// As [`Actor::resize_local_data`], and if the block holds a typed state
    /// (R-raw: this function is for blocks no kind has typed).
    #[doc(alias = "func_80100094")]
    pub fn local_data(&self, slot: usize) -> Option<&[u8]> {
        self.local_data[slot].raw_bytes()
    }

    /// Extra data block `slot`, to change it.
    ///
    /// # Panics
    ///
    /// As [`Actor::local_data`].
    pub fn local_data_mut(&mut self, slot: usize) -> Option<&mut [u8]> {
        self.local_data[slot].raw_bytes_mut()
    }

    /// Extra data block `slot`, made with `size` bytes if it is missing;
    /// `None` if it is missing and `size` is 0.
    ///
    /// # Panics
    ///
    /// As [`Actor::local_data`].
    #[doc(alias = "func_801000D8")]
    pub fn local_data_or_new(&mut self, slot: usize, size: u32) -> Option<&mut [u8]> {
        if self.local_data[slot].is_empty() {
            self.resize_local_data(slot, size);
        }
        self.local_data_mut(slot)
    }

    /// The local block's bytes, for the kinds no code has typed (R-raw): the
    /// zeroed block reads as [`Actor::LOCAL_SIZE`] zero bytes.
    ///
    /// # Panics
    ///
    /// If the block holds a typed state.
    pub fn local_raw(&self) -> &[u8] {
        const ZEROED: [u8; Actor::LOCAL_SIZE] = [0; Actor::LOCAL_SIZE];
        self.local.raw_bytes().unwrap_or(&ZEROED)
    }

    /// The local block's bytes, to change them: the zeroed block first
    /// becomes [`Actor::LOCAL_SIZE`] raw zero bytes.
    ///
    /// # Panics
    ///
    /// As [`Actor::local_raw`].
    pub fn local_raw_mut(&mut self) -> &mut [u8] {
        self.local.zeroed_bytes_mut(Actor::LOCAL_SIZE)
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

    #[test]
    fn the_collision_scale_is_8_8_fixed_point_and_truncates_towards_zero() {
        let mut actor = Actor::default();
        for (scale, stored) in [
            (1.0f32, 256i16),
            (-1.0, -256),
            (0.3, 76),
            (-0.3, -76),
            (0.001, 0),
            (-0.001, 0),
            (100.0, 25600),
        ] {
            actor.set_collision_scale(scale);
            assert_eq!(actor.collision_scale, stored, "scale {scale}");
        }
        actor.set_collision_scale(1.5);
        assert_eq!(actor.collision_scale(), 1.5);
        actor.collision_scale = -128;
        assert_eq!(actor.collision_scale(), -0.5);
    }

    #[test]
    fn a_collision_scale_of_128_or_more_wraps_into_the_halfword() {
        let mut actor = Actor::default();
        actor.set_collision_scale(128.0);
        assert_eq!(actor.collision_scale, i16::MIN);
        assert_eq!(actor.collision_scale(), -128.0);
        actor.set_collision_scale(256.0);
        assert_eq!(actor.collision_scale, 0);
        actor.set_collision_scale(-128.01);
        assert_eq!(actor.collision_scale, 32766);
    }

    #[test]
    #[should_panic]
    fn a_collision_scale_beyond_the_integer_range_stops() {
        // 2^23 times 256 is 2^31.
        Actor::default().set_collision_scale(8_388_608.0);
    }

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
    fn the_data_blocks_are_told_apart_by_slot_and_sized_by_the_masked_size() {
        let mut actor = Actor::default();
        actor.resize_local_data(2, 6).expect("made").fill(7);
        actor.resize_local_data(1, 4).expect("made").fill(1);
        assert_eq!(actor.local_data(0), None);
        assert_eq!(actor.local_data(1), Some(&[1; 4][..]));
        assert_eq!(actor.local_data(2), Some(&[7; 8][..]), "6 rounds up to 8");
        actor.local_data_mut(2).expect("block 2")[0] = 5;
        assert_eq!(actor.local_data(2).expect("block 2")[0], 5);
        assert_eq!(actor.local_data(1), Some(&[1; 4][..]));
        // The mask clears the sign bit: 0x8000_0005 is a size of 8.
        let rounded = actor.resize_local_data(0, 0x8000_0005).expect("made").len();
        assert_eq!(rounded, 8);
        // The raw local block of an actor that never made one is 32 bytes.
        assert_eq!(Actor::default().local_raw_mut().len(), Actor::LOCAL_SIZE);
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    struct Mover {
        speed: f32,
    }
    impl super::super::local::KindState for Mover {}

    #[test]
    fn a_typed_block_travels_with_its_actor_through_removal_and_copy() {
        let (mut actors, mut markers) = (Actors::default(), Markers::default());
        markers_for(&mut actors, &mut markers, 3);
        // The last actor holds typed blocks in its local block and a data block.
        let last = actors.get_mut(ActorIndex(2));
        last.local.or_default::<Mover>().speed = 4.5;
        last.local_data[1].set(Mover { speed: 9.0 });
        // The snapshot's path copies the actors: the blocks are equal copies.
        let copy = actors.clone();
        assert_eq!(copy, actors);
        actors
            .get_mut(ActorIndex(2))
            .local
            .expect_mut::<Mover>()
            .speed = 5.0;
        assert_ne!(copy, actors, "the copy does not share the state");
        assert_eq!(copy.get(ActorIndex(2)).local.expect::<Mover>().speed, 4.5);
        // The swap-remove moves the whole actor, blocks included.
        actors.remove(&mut markers, ActorIndex(0));
        let moved = actors.get(ActorIndex(0));
        assert_eq!(moved.marker, Some(MarkerId(12)));
        assert_eq!(moved.local.expect::<Mover>().speed, 5.0);
        assert_eq!(moved.local_data[1].expect::<Mover>().speed, 9.0);
        assert!(moved.local_data[0].is_empty());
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
