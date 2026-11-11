//! The per-actor vertex instances of a model and the cache of tinted packed
//! vertices: the records that give an actor its own copies of a model's
//! vertex list (to deform them) and a packed vertex buffer for its tint, with a
//! delayed release.
//!
//! Ported from `core2/1ED9D70.c`, 14 of the 15 functions the mapping gives to
//! `bt_render::model` (the other TU parts are `bt_core::memory`'s scratch
//! buffer cache and the defragmentation, `none::replaced_by_std`).
//! `func_80100E54`, the defragmentation of the two pools, is not ported.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80100690` | [`VertexInstances::allocate_instance`] |
//! | `func_801006E0` | [`VertexInstances::allocate_variant`] |
//! | `func_8010072C` | [`VertexInstances::tint_matches`] |
//! | `func_801007B8` | [`VertexInstances::find_or_create_variant`] |
//! | `func_80100938` | [`VertexInstances::release_variant`] |
//! | `func_801009C4` | [`VertexInstances::release_instance`] |
//! | `func_80100A74` | [`VertexInstances::instance_buffer`] |
//! | `func_80100AC4` | [`VertexInstances::packed_buffer`] |
//! | `func_80100B3C` | [`VertexInstances::reset_anim_id`] |
//! | `func_80100B4C` | [`VertexInstances::free_all`] |
//! | `func_80100C74` | [`VertexInstances::release_pending`] |
//! | `func_80100D24` | [`VertexInstances::create_instance`] |
//! | `func_80100E18` | [`VertexInstances::start_release`] |
//! | `func_80100F0C` | [`VertexInstances::regenerate_variant`] |
//!
//! # The data
//!
//! The original keeps three globals next to each other (`D_80135A60`,
//! `D_80135A64`, `D_80135A68`): a free list of instance records, a free list
//! of variant records, and a counter for unique animation ids. Both lists are
//! created by their first allocation (`freelist_new(0xC, 2)`: two usable
//! records), grow by 10 records when they are full and are freed when their
//! last record is erased. [`VertexInstances`] holds them as
//! `Option<FreeListPool<_>>` of `bt_core::collections`, which keeps the
//! indices the callers hold (R-4.10: the record a request gets, the growth).
//!
//! - An **instance** record (12 bytes): two pointers to private copies of a
//!   model's vertex list (a copy is the clone of `func_800B2400`, a
//!   [`VertexList`]), the id of the variant (0 for none), an *active* byte and
//!   the release timer. [`VertexInstance`].
//! - A **variant** record (12 bytes): the packed vertex buffer that the
//!   `glpackvtx` overlay built for a model, an animation and a tint, the model
//!   and animation ids, a reference count and the tint (three bytes).
//!   [`VertexVariant`].
//!
//! The renderer's overlay (`glpackvtx`, ported as [`packed_vertices`]) and the
//! asset cache (`func_800D674C`, which returns a loaded model or animation) are
//! reached through [`VertexInstanceEnvironment`], called in the original's order
//! and only where it calls. A packed buffer and an animation are opaque handles
//! ([`PackedVertexBuffer`], [`AnimationHandle`]): the instance code only
//! stores and returns them.
//!
//! # Equivalence decisions
//!
//! - **Pointers become ownership.** The vertex copies are `VertexList`s the
//!   instance owns; `func_800B23E0` (the free of a copy) is dropping it
//!   (`take`). A released record keeps its other fields: the original does
//!   not clear the dead pointers either, and nothing reads them (the only way
//!   to a record is `func_80100D24`, which sets every field). The oracle's
//!   adapter leaves the bytes of the dead pointers as the original leaves them
//!   (category A of the findings report).
//! - **The first two bytes of a record** are its pointer to the first vertex
//!   copy and, while the record is free, its link in the chain of free records;
//!   the port's pool keeps the link in a field of its own
//!   (`bt_core::collections::FreeListPool`). The adapter writes the link over
//!   the first two bytes of a free record and the whole record otherwise.
//! - **Defragmentation disappears.** `func_80100E54` moves the two pools and
//!   the packed buffers; in the port nothing moves (`none::replaced_by_std`).
//! - **The handle table is not used here.** The vertex copies come from
//!   `func_800B2400`, which takes them from the heap's high end
//!   (`heap_alloc_sided`); the side is dropped (D-20).
//! - **The unique id counter** `D_80135A68` is 0 until `func_80100B3C` sets it
//!   to [`FIRST_UNIQUE_ANIM_ID`] (`0x3667`). The map load calls it before any
//!   `func_80100F0C`; the port starts at 0 too (§6.2) and does not guess.
//! - **Stores into narrower fields** keep the low bits: the variant's model
//!   and animation ids are `s16`, its reference count and the instance's
//!   variant id are bytes (`as`); the reference count wraps at 255.
//! - **A packed buffer that is NULL.** `_glpackvtx_entrypoint_0` returns a
//!   buffer; the port's [`VertexInstanceEnvironment::pack_vertices`] returns a
//!   handle and no NULL is modelled (category A).
//! - **A missing pool.** `func_80100A74`, `func_80100AC4`, `func_80100E18`,
//!   `func_80100F0C` and `func_801009C4` read through the pool without a test;
//!   with no pool the original stops on a NULL pointer and the port panics.
//!   The instance id must be that of a record in use, or a record the
//!   original would read as stale data (the port panics for an id outside
//!   the pool).
//! - **The model argument.** `func_80100D24` and `func_801007B8` take the
//!   model asset's bytes ([`Model`]) and use its vertex list through
//!   `func_800B2840`.
//! - **The tint** is the original's `s32 *` of three channels (the C types
//!   `func_801007B8`'s argument `u8 *`, which `func_8010072C` and
//!   `func_800F2F20` read as `s32[3]`; category D): [`IntRgb`].

pub mod packed_vertices;

use bt_assets::model::{Model, VertexList};
use bt_core::collections::FreeListPool;
use bt_core::math::color::{self, IntRgb, Rgb8};

/// The records a pool has when its first allocation creates it
/// (`freelist_new(0xC, 2)`).
pub const INITIAL_POOL_RECORDS: i32 = 2;

/// The first unique animation id: `func_80100B3C` sets the counter to it. Ids
/// below `0x3666` are real animation assets.
#[doc(alias = "D_80135A68")]
pub const FIRST_UNIQUE_ANIM_ID: i32 = 0x3667;

/// The animation id below which a variant's animation is a real asset (and
/// above which it is a unique id of `func_80100F0C`).
const LAST_ASSET_ANIM_ID: i16 = 0x3666;

/// The number of frames a released instance waits (`func_80100E18`).
pub const RELEASE_DELAY_FRAMES: u8 = 2;

/// A packed vertex buffer the renderer's overlay built: an opaque handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedVertexBuffer(pub u32);

/// A loaded animation asset: an opaque handle (`func_800D674C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationHandle(pub u32);

/// What the instance code asks of the asset cache and the renderer's overlay.
pub trait VertexInstanceEnvironment {
    /// The original's `func_800D674C` for an animation asset: the loaded
    /// animation with the id.
    fn animation(&mut self, asset_id: i32) -> AnimationHandle;

    /// The original's `func_800D674C` for a model asset: the loaded model with
    /// the id.
    fn model(&mut self, asset_id: i32) -> Model;

    /// The original's `_glpackvtx_entrypoint_0`: packs the vertices of the
    /// model's vertex list (the original passes `func_800B2840(model)`),
    /// animated by `animation` if there is one, with the colour `tint` (white
    /// without).
    fn pack_vertices(
        &mut self,
        model: &Model,
        animation: Option<AnimationHandle>,
        tint: Option<&IntRgb>,
    ) -> PackedVertexBuffer;

    /// The original's `_glpackvtx_entrypoint_1`: releases a packed buffer
    /// (the original passes the record's word, which may be NULL).
    fn release_packed_vertices(&mut self, packed: Option<PackedVertexBuffer>);
}

/// A per-actor model instance record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexInstance {
    /// The private copies of the model's vertex list (up to two, for double
    /// buffering).
    pub vertex_copies: [Option<VertexList>; 2],
    /// The id of the packed variant, 0 for none.
    pub variant_id: u8,
    /// Whether the instance is in use (the byte at `+9`).
    pub active: bool,
    /// The release countdown in frames, 0 for none.
    pub release_timer: u8,
}

/// A packed variant record, shared by the instances with the same model,
/// animation and tint.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexVariant {
    /// The packed vertex buffer.
    pub packed: Option<PackedVertexBuffer>,
    /// The id of the model asset.
    pub model_id: i16,
    /// The id of the animation asset, or a unique id from
    /// [`FIRST_UNIQUE_ANIM_ID`] on.
    pub anim_id: i16,
    /// How many instances use the record.
    pub refcount: u8,
    /// The tint the buffer was packed with.
    pub rgb: Rgb8,
}

/// The pools of vertex instances and variants and the counter of unique
/// animation ids.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexInstances {
    /// `D_80135A60`.
    instances: Option<FreeListPool<VertexInstance>>,
    /// `D_80135A64`.
    variants: Option<FreeListPool<VertexVariant>>,
    /// `D_80135A68`.
    next_anim_id: i32,
}

impl VertexInstances {
    /// The state as stored: the two pools (or none) and the counter.
    pub fn from_parts(
        instances: Option<FreeListPool<VertexInstance>>,
        variants: Option<FreeListPool<VertexVariant>>,
        next_anim_id: i32,
    ) -> VertexInstances {
        VertexInstances {
            instances,
            variants,
            next_anim_id,
        }
    }

    /// The instance pool, if it exists.
    pub fn instances(&self) -> Option<&FreeListPool<VertexInstance>> {
        self.instances.as_ref()
    }

    /// The variant pool, if it exists.
    pub fn variants(&self) -> Option<&FreeListPool<VertexVariant>> {
        self.variants.as_ref()
    }

    /// The counter of unique animation ids.
    pub fn next_anim_id(&self) -> i32 {
        self.next_anim_id
    }

    fn instance_pool(&mut self) -> &mut FreeListPool<VertexInstance> {
        self.instances.as_mut().expect("the instance pool exists")
    }

    fn variant_pool(&mut self) -> &mut FreeListPool<VertexVariant> {
        self.variants.as_mut().expect("the variant pool exists")
    }

    /// Takes a record of the instance pool, creating the pool on first use,
    /// and returns its index (the original also returns the record's
    /// address).
    #[doc(alias = "func_80100690")]
    pub fn allocate_instance(&mut self) -> i32 {
        self.instances
            .get_or_insert_with(|| FreeListPool::new(INITIAL_POOL_RECORDS))
            .take_slot()
            .0
    }

    /// Takes a record of the variant pool, creating the pool on first use,
    /// and returns its index.
    #[doc(alias = "func_801006E0")]
    pub fn allocate_variant(&mut self) -> i32 {
        self.variants
            .get_or_insert_with(|| FreeListPool::new(INITIAL_POOL_RECORDS))
            .take_slot()
            .0
    }

    /// Whether a tint equals the one a variant was packed with: no tint
    /// counts as white (255, 255, 255). The channels are compared as
    /// integers.
    #[doc(alias = "func_8010072C")]
    pub fn tint_matches(rgb: Option<&IntRgb>, cached: &Rgb8) -> bool {
        match rgb {
            Some(rgb) => {
                rgb.r == i32::from(cached.r)
                    && rgb.g == i32::from(cached.g)
                    && rgb.b == i32::from(cached.b)
            }
            None => cached.r == 255 && cached.g == 255 && cached.b == 255,
        }
    }

    /// The id of the variant for the model, the animation and the tint: the
    /// first record in use that matches gets a reference more; with none, a
    /// new record is packed (an animation id of 0 means no animation).
    #[doc(alias = "func_801007B8")]
    pub fn find_or_create_variant(
        &mut self,
        model: &Model,
        model_id: i32,
        anim_id: i32,
        rgb: Option<&IntRgb>,
        env: &mut impl VertexInstanceEnvironment,
    ) -> i32 {
        if let Some(pool) = self.variants.as_mut() {
            let mut id = 1;
            while id < i32::from(pool.capacity()) {
                if pool.is_element_alive(id) {
                    let entry = &mut pool.slots[id as usize].value;
                    if model_id == i32::from(entry.model_id)
                        && anim_id == i32::from(entry.anim_id)
                        && Self::tint_matches(rgb, &entry.rgb)
                    {
                        entry.refcount = entry.refcount.wrapping_add(1);
                        return id;
                    }
                }
                id += 1;
            }
        }
        let id = self.allocate_variant();
        let animation = (anim_id != 0).then(|| env.animation(anim_id));
        let packed = env.pack_vertices(model, animation, rgb);
        let entry = &mut self.variant_pool().slots[id as usize].value;
        entry.packed = Some(packed);
        entry.model_id = model_id as i16;
        entry.anim_id = anim_id as i16;
        entry.refcount = 1;
        match rgb {
            Some(rgb) => color::int_rgb_to_rgb8(&mut entry.rgb, rgb),
            None => color::set_rgb8(&mut entry.rgb, 0xFF, 0xFF, 0xFF),
        }
        id
    }

    /// Drops a reference to a variant; at zero the packed buffer is released,
    /// the record is cleared of the buffer and the model id and erased, and an
    /// empty pool is freed.
    ///
    /// # Panics
    ///
    /// If there is no variant pool or the id is not a record of it.
    #[doc(alias = "func_80100938")]
    pub fn release_variant(&mut self, cache_id: i32, env: &mut impl VertexInstanceEnvironment) {
        let pool = self.variant_pool();
        let entry = &mut pool.slots[cache_id as usize].value;
        entry.refcount = entry.refcount.wrapping_sub(1);
        if entry.refcount == 0 {
            let packed = entry.packed.take();
            entry.model_id = 0;
            env.release_packed_vertices(packed);
            pool.erase(cache_id);
            if pool.used_count() == 0 {
                self.variants = None;
            }
        }
    }

    /// Releases an instance: frees its vertex copies, drops its reference to
    /// its variant, clears its *active* byte and erases the record; an empty
    /// pool is freed. The record keeps its other fields.
    ///
    /// # Panics
    ///
    /// If there is no instance pool or the id is not a record of it.
    #[doc(alias = "func_801009C4")]
    pub fn release_instance(&mut self, instance_id: i32, env: &mut impl VertexInstanceEnvironment) {
        let instance = &mut self.instance_pool().slots[instance_id as usize].value;
        for copy in &mut instance.vertex_copies {
            if let Some(copy) = copy.take() {
                drop(copy);
            }
        }
        let variant_id = instance.variant_id;
        if variant_id != 0 {
            self.release_variant(i32::from(variant_id), env);
        }
        let pool = self.instance_pool();
        pool.slots[instance_id as usize].value.active = false;
        pool.erase(instance_id);
        if pool.used_count() == 0 {
            self.instances = None;
        }
    }

    /// The instance's vertex copy `buffer_index` (0 or 1), if the instance is
    /// active and has it.
    ///
    /// # Panics
    ///
    /// If there is no instance pool, the id is not a record of it, or the
    /// index is not 0 or 1.
    #[doc(alias = "func_80100A74")]
    pub fn instance_buffer(&self, instance_id: i16, buffer_index: usize) -> Option<&VertexList> {
        let instance = self
            .instances
            .as_ref()
            .expect("the instance pool exists")
            .at(i32::from(instance_id));
        if instance.active {
            instance.vertex_copies[buffer_index].as_ref()
        } else {
            None
        }
    }

    /// The instance's packed vertex buffer: the buffer of its variant if it
    /// has one that still has a reference.
    ///
    /// # Panics
    ///
    /// If there is no instance pool, or the id is not a record of it.
    #[doc(alias = "func_80100AC4")]
    pub fn packed_buffer(&self, instance_id: i16) -> Option<PackedVertexBuffer> {
        let instance = self
            .instances
            .as_ref()
            .expect("the instance pool exists")
            .at(i32::from(instance_id));
        if instance.variant_id == 0 {
            return None;
        }
        let variant = self
            .variants
            .as_ref()
            .expect("the variant pool exists")
            .at(i32::from(instance.variant_id));
        if variant.refcount != 0 {
            variant.packed
        } else {
            None
        }
    }

    /// Sets the counter of unique animation ids to [`FIRST_UNIQUE_ANIM_ID`].
    #[doc(alias = "func_80100B3C")]
    pub fn reset_anim_id(&mut self) {
        self.next_anim_id = FIRST_UNIQUE_ANIM_ID;
    }

    /// Frees every instance and variant: the pending releases run twice (two
    /// frames' countdown), then every instance in use is released, and the
    /// packed buffer of every remaining variant is released; the pools go.
    #[doc(alias = "func_80100B4C")]
    pub fn free_all(&mut self, env: &mut impl VertexInstanceEnvironment) {
        self.release_pending(env);
        self.release_pending(env);
        let mut id = 1;
        while self
            .instances
            .as_ref()
            .is_some_and(|pool| id < i32::from(pool.capacity()))
        {
            if self.instance_pool().is_element_alive(id) {
                self.release_instance(id, env);
            }
            id += 1;
        }
        self.instances = None;
        if let Some(pool) = self.variants.take() {
            for id in 1..i32::from(pool.capacity()) {
                if pool.is_element_alive(id) {
                    env.release_packed_vertices(pool.at(id).packed);
                }
            }
        }
    }

    /// Counts down the release timer of every instance that has one and
    /// releases the instance when it reaches zero. A pool of fewer than two
    /// records (the head only) has nothing to do.
    #[doc(alias = "func_80100C74")]
    pub fn release_pending(&mut self, env: &mut impl VertexInstanceEnvironment) {
        let Some(pool) = self.instances.as_ref() else {
            return;
        };
        if i32::from(pool.capacity()) < 2 {
            return;
        }
        let mut id = 1;
        loop {
            let pool = self.instance_pool();
            if pool.is_element_alive(id) {
                let instance = &mut pool.slots[id as usize].value;
                if instance.release_timer != 0 {
                    instance.release_timer -= 1;
                    if instance.release_timer == 0 {
                        self.release_instance(id, env);
                    }
                }
            }
            id += 1;
            match self.instances.as_ref() {
                Some(pool) if id < i32::from(pool.capacity()) => {}
                _ => break,
            }
        }
    }

    /// Creates an instance of the model with up to two private copies of its
    /// vertex list (`copy_count` of 0, 1 or 2; the copies are flagged in the
    /// low bit of their count word) and, if `with_variant`, a packed variant
    /// for the animation and the tint. Returns the instance's id.
    ///
    /// # Panics
    ///
    /// If the model has no readable vertex list.
    #[doc(alias = "func_80100D24")]
    #[allow(clippy::too_many_arguments)]
    pub fn create_instance(
        &mut self,
        model: &Model,
        model_id: i32,
        copy_count: i32,
        with_variant: bool,
        anim_id: i32,
        rgb: Option<&IntRgb>,
        env: &mut impl VertexInstanceEnvironment,
    ) -> i16 {
        let instance_id = self.allocate_instance();
        let list = model
            .vertex_list()
            .expect("a model has a readable vertex list");
        let mut copies = [None, None];
        for (i, copy) in copies.iter_mut().enumerate() {
            if (i as i32) < copy_count {
                *copy = Some(flagged_copy(&list));
            }
        }
        let variant_id = if with_variant {
            self.find_or_create_variant(model, model_id, anim_id, rgb, env) as u8
        } else {
            0
        };
        let instance = &mut self.instance_pool().slots[instance_id as usize].value;
        instance.vertex_copies = copies;
        instance.variant_id = variant_id;
        instance.active = true;
        instance.release_timer = 0;
        instance_id as i16
    }

    /// Starts the release countdown of an instance: [`RELEASE_DELAY_FRAMES`]
    /// frames.
    ///
    /// # Panics
    ///
    /// If there is no instance pool or the id is not a record of it.
    #[doc(alias = "func_80100E18")]
    pub fn start_release(&mut self, instance_id: i16) {
        self.instance_pool().slots[instance_id as usize]
            .value
            .release_timer = RELEASE_DELAY_FRAMES;
    }

    /// Gives an instance its own packed variant built from `animation`, with a
    /// unique animation id: a variant that was made for a real animation is
    /// released and replaced by a new record, one with a unique id already is
    /// repacked in place. The instance must have a variant that still has a
    /// reference, or nothing happens.
    ///
    /// # Panics
    ///
    /// If there is no instance pool or the id is not a record of it.
    #[doc(alias = "func_80100F0C")]
    pub fn regenerate_variant(
        &mut self,
        instance_id: i16,
        animation: AnimationHandle,
        env: &mut impl VertexInstanceEnvironment,
    ) {
        let variant_id = self.instance_pool().slots[instance_id as usize]
            .value
            .variant_id;
        if variant_id == 0 {
            return;
        }
        let variant = &self.variant_pool().slots[usize::from(variant_id)].value;
        if variant.refcount == 0 {
            return;
        }
        let model_id = i32::from(variant.model_id);
        let slot = if variant.anim_id < LAST_ASSET_ANIM_ID {
            self.release_variant(i32::from(variant_id), env);
            let slot = self.allocate_variant();
            self.instance_pool().slots[instance_id as usize]
                .value
                .variant_id = slot as u8;
            slot
        } else {
            let packed = variant.packed;
            env.release_packed_vertices(packed);
            i32::from(variant_id)
        };
        let model = env.model(model_id);
        let packed = env.pack_vertices(&model, Some(animation), None);
        let next_anim_id = self.next_anim_id;
        let variant = &mut self.variant_pool().slots[slot as usize].value;
        variant.packed = Some(packed);
        variant.model_id = model_id as i16;
        variant.anim_id = next_anim_id as i16;
        variant.refcount = 1;
        self.next_anim_id += 1;
    }
}

/// A private copy of a model's vertex list as `func_80100D24` makes it: the
/// clone of `func_800B2400`, with the low bit of the count word set (the
/// original sets the one-bit field at the end of the word at `+0x14`).
fn flagged_copy(list: &VertexList) -> VertexList {
    let mut bytes = list.clone().to_bytes();
    bytes[COUNT_WORD_LOW_BYTE] |= 1;
    VertexList::parse(&bytes).expect("a flagged copy parses like the list")
}

/// Where the low byte of a vertex list's count word lies.
const COUNT_WORD_LOW_BYTE: usize = 0x17;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Env {
        packed: u32,
        released: Vec<Option<PackedVertexBuffer>>,
    }

    impl VertexInstanceEnvironment for Env {
        fn animation(&mut self, asset_id: i32) -> AnimationHandle {
            AnimationHandle(asset_id as u32)
        }
        fn model(&mut self, _asset_id: i32) -> Model {
            model()
        }
        fn pack_vertices(
            &mut self,
            _model: &Model,
            _animation: Option<AnimationHandle>,
            _tint: Option<&IntRgb>,
        ) -> PackedVertexBuffer {
            self.packed += 1;
            PackedVertexBuffer(self.packed)
        }
        fn release_packed_vertices(&mut self, packed: Option<PackedVertexBuffer>) {
            self.released.push(packed);
        }
    }

    /// A model whose vertex list (at 0x40) holds two vertices.
    fn model() -> Model {
        let mut bytes = vec![0; 0x40 + 0x18 + 2 * 16];
        bytes[0x10..0x14].copy_from_slice(&0x40u32.to_be_bytes());
        bytes[0x40 + 0x16..0x40 + 0x18].copy_from_slice(&4u16.to_be_bytes());
        Model::new(bytes)
    }

    #[test]
    fn instances_take_the_first_free_record_and_the_pool_grows() {
        let mut state = VertexInstances::default();
        assert_eq!(state.allocate_instance(), 1);
        assert_eq!(state.allocate_instance(), 2);
        assert_eq!(state.allocate_instance(), 3);
        assert_eq!(state.instances().unwrap().capacity(), 13);
    }

    #[test]
    fn an_instance_has_flagged_copies_and_is_released_after_two_frames() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        let id = state.create_instance(&model(), 5, 2, false, 0, None, &mut env);
        assert_eq!(id, 1);
        let copy = state.instance_buffer(id, 1).expect("a second copy");
        assert_eq!(copy.vertex_count(), 2);
        assert_eq!(copy.to_bytes()[COUNT_WORD_LOW_BYTE] & 1, 1);
        state.start_release(id);
        state.release_pending(&mut env);
        assert!(state.instances().is_some());
        state.release_pending(&mut env);
        assert!(state.instances().is_none());
    }

    #[test]
    fn variants_are_shared_by_model_animation_and_tint() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        let a = state.find_or_create_variant(&model(), 1, 0, None, &mut env);
        let b = state.find_or_create_variant(&model(), 1, 0, None, &mut env);
        let tint = IntRgb::new(1, 2, 3);
        let c = state.find_or_create_variant(&model(), 1, 0, Some(&tint), &mut env);
        assert_eq!((a, b, c), (1, 1, 2));
        assert_eq!(state.variants().unwrap().at(1).refcount, 2);
        state.release_variant(1, &mut env);
        assert!(env.released.is_empty());
        state.release_variant(1, &mut env);
        assert_eq!(env.released, [Some(PackedVertexBuffer(1))]);
        state.release_variant(2, &mut env);
        assert!(state.variants().is_none());
    }

    #[test]
    fn regenerating_a_variant_gives_it_a_unique_animation_id() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        state.reset_anim_id();
        let id = state.create_instance(&model(), 7, 0, true, 3, None, &mut env);
        state.regenerate_variant(id, AnimationHandle(9), &mut env);
        let instance = state.instances().unwrap().at(1);
        let variant = state.variants().unwrap().at(i32::from(instance.variant_id));
        assert_eq!(i32::from(variant.anim_id), FIRST_UNIQUE_ANIM_ID);
        assert_eq!(state.next_anim_id(), FIRST_UNIQUE_ANIM_ID + 1);
        assert_eq!(variant.model_id, 7);
        // A second regeneration repacks in place.
        let before = instance.variant_id;
        state.regenerate_variant(id, AnimationHandle(9), &mut env);
        assert_eq!(state.instances().unwrap().at(1).variant_id, before);
    }

    #[test]
    fn free_all_leaves_nothing() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        state.create_instance(&model(), 1, 1, true, 0, None, &mut env);
        state.create_instance(&model(), 1, 0, true, 0, None, &mut env);
        state.free_all(&mut env);
        assert!(state.instances().is_none());
        assert!(state.variants().is_none());
    }

    #[test]
    fn a_tint_of_none_is_white() {
        assert!(VertexInstances::tint_matches(
            None,
            &Rgb8 {
                r: 255,
                g: 255,
                b: 255
            }
        ));
        assert!(!VertexInstances::tint_matches(
            None,
            &Rgb8 {
                r: 255,
                g: 255,
                b: 0
            }
        ));
        assert!(VertexInstances::tint_matches(
            Some(&IntRgb::new(1, 2, 3)),
            &Rgb8 { r: 1, g: 2, b: 3 }
        ));
    }
}
