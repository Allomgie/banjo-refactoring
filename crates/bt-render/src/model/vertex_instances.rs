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
//!   [`VertexList`]), the id of the variant (a byte, 0 for none), an *active*
//!   byte and the release timer. [`VertexInstance`].
//! - A **variant** record (12 bytes): the packed vertex buffer that the
//!   `glpackvtx` overlay built for a model, an animation and a tint, the model
//!   and animation ids, a reference count and the tint (three bytes).
//!   [`VertexVariant`].
//!
//! The two kinds of record are named by their index in their pool:
//! [`InstanceId`] (the `s16` the callers keep) and [`VariantId`] (the byte an
//! instance stores, never 0).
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
//!   instance owns; `func_800B23E0` (the free of a copy) is dropping it. A
//!   released record keeps its other fields: the original does not clear the
//!   dead pointers either, and nothing reads them (the only way to a record
//!   is `func_80100D24`, which sets every field). The oracle's adapter leaves
//!   the bytes of the dead pointers as the original leaves them (category A
//!   of the findings report).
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
//!   and animation ids are `s16`, its reference count is a byte (`as`); the
//!   reference count wraps at 255.
//! - **Ids.** The original passes a variant's index as an `s32` and stores its
//!   low byte in the instance; [`VariantId`] is that byte. A variant pool of
//!   more than 255 records, which the specs do not reach, would give ids whose
//!   byte names another record or none; the port names the record of the byte
//!   and panics for a byte of 0. An instance's index fits the `s16` of
//!   [`InstanceId`], since a pool's capacity is an `s16`.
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

use std::num::NonZeroU8;

use bt_assets::model::{Model, VertexList};
use bt_core::collections::FreeListPool;
use bt_core::math::color::{self, IntRgb, Rgb8};

/// The records a pool has when its first allocation creates it
/// (`freelist_new(0xC, 2)`).
pub const INITIAL_POOL_RECORDS: i32 = 2;

/// The first unique animation id: `func_80100B3C` sets the counter to it. Ids
/// below [`ASSET_ANIM_ID_END`] are real animation assets.
#[doc(alias = "D_80135A68")]
pub const FIRST_UNIQUE_ANIM_ID: i32 = 0x3667;

/// The end of the animation asset ids: a variant whose animation id is below
/// it was packed for a real asset, one at or above it has a unique id of
/// `func_80100F0C`.
pub const ASSET_ANIM_ID_END: i16 = 0x3666;

/// The number of frames a released instance waits (`func_80100E18`).
pub const RELEASE_DELAY_FRAMES: u8 = 2;

/// A packed vertex buffer the renderer's overlay built: an opaque handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedVertexBuffer(pub u32);

/// A loaded animation asset: an opaque handle (`func_800D674C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationHandle(pub u32);

/// An instance record: its index in the instance pool, as the `s16` the
/// callers keep (`func_80100D24` returns it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstanceId(pub i16);

impl InstanceId {
    /// The record at a pool index (the index of a pool, whose capacity is an
    /// `s16`, fits).
    fn from_index(index: i32) -> InstanceId {
        InstanceId(index as i16)
    }

    fn index(self) -> i32 {
        i32::from(self.0)
    }
}

/// A variant record: its index in the variant pool, as the byte an instance
/// stores (the byte 0 is no variant, so an id is never 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VariantId(NonZeroU8);

impl VariantId {
    /// The variant an instance's byte names, `None` for 0.
    pub fn from_byte(byte: u8) -> Option<VariantId> {
        NonZeroU8::new(byte).map(VariantId)
    }

    /// The byte an instance stores.
    pub fn byte(self) -> u8 {
        self.0.get()
    }

    /// The record at a pool index, by the low byte the original stores.
    ///
    /// # Panics
    ///
    /// For an index whose low byte is 0 (see the module doc, "Ids").
    fn from_index(index: i32) -> VariantId {
        VariantId::from_byte(index as u8).expect("a variant index has a low byte other than 0")
    }

    fn index(self) -> i32 {
        i32::from(self.0.get())
    }
}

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
    /// The packed variant (the byte at `+8`, 0 for none).
    pub variant: Option<VariantId>,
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

/// Takes a record of a pool, creating the pool on first use, and returns its
/// index.
fn allocate<T: Default>(pool: &mut Option<FreeListPool<T>>) -> i32 {
    pool.get_or_insert_with(|| FreeListPool::new(INITIAL_POOL_RECORDS))
        .take_slot()
        .0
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

    fn instance(&self, id: InstanceId) -> &VertexInstance {
        self.instances
            .as_ref()
            .expect("the instance pool exists")
            .at(id.index())
    }

    fn instance_mut(&mut self, id: InstanceId) -> &mut VertexInstance {
        self.instance_pool().at_mut(id.index())
    }

    fn variant(&self, id: VariantId) -> &VertexVariant {
        self.variants
            .as_ref()
            .expect("the variant pool exists")
            .at(id.index())
    }

    fn variant_mut(&mut self, id: VariantId) -> &mut VertexVariant {
        self.variant_pool().at_mut(id.index())
    }

    /// Takes a record of the instance pool, creating the pool on first use,
    /// and returns its id (the original returns the record's address and
    /// writes the index to the caller's word).
    #[doc(alias = "func_80100690")]
    pub fn allocate_instance(&mut self) -> InstanceId {
        InstanceId::from_index(allocate(&mut self.instances))
    }

    /// Takes a record of the variant pool, creating the pool on first use,
    /// and returns its id.
    #[doc(alias = "func_801006E0")]
    pub fn allocate_variant(&mut self) -> VariantId {
        VariantId::from_index(allocate(&mut self.variants))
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

    /// The variant for the model, the animation and the tint: the first
    /// record in use that matches gets a reference more; with none, a new
    /// record is packed (an animation id of 0 means no animation).
    #[doc(alias = "func_801007B8")]
    pub fn find_or_create_variant(
        &mut self,
        model: &Model,
        model_id: i32,
        anim_id: i32,
        rgb: Option<&IntRgb>,
        env: &mut impl VertexInstanceEnvironment,
    ) -> VariantId {
        if let Some(pool) = self.variants.as_mut() {
            let found = (1..i32::from(pool.capacity())).find(|&index| {
                let entry = pool.at(index);
                pool.is_element_alive(index)
                    && model_id == i32::from(entry.model_id)
                    && anim_id == i32::from(entry.anim_id)
                    && Self::tint_matches(rgb, &entry.rgb)
            });
            if let Some(index) = found {
                let entry = pool.at_mut(index);
                entry.refcount = entry.refcount.wrapping_add(1);
                return VariantId::from_index(index);
            }
        }
        let id = self.allocate_variant();
        let animation = (anim_id != 0).then(|| env.animation(anim_id));
        let packed = env.pack_vertices(model, animation, rgb);
        let entry = self.variant_mut(id);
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
    pub fn release_variant(&mut self, id: VariantId, env: &mut impl VertexInstanceEnvironment) {
        let entry = self.variant_mut(id);
        entry.refcount = entry.refcount.wrapping_sub(1);
        if entry.refcount != 0 {
            return;
        }
        let packed = entry.packed.take();
        entry.model_id = 0;
        env.release_packed_vertices(packed);
        let pool = self.variant_pool();
        pool.erase(id.index());
        if pool.used_count() == 0 {
            self.variants = None;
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
    pub fn release_instance(&mut self, id: InstanceId, env: &mut impl VertexInstanceEnvironment) {
        let instance = self.instance_mut(id);
        instance.vertex_copies = [None, None];
        if let Some(variant) = instance.variant {
            self.release_variant(variant, env);
        }
        self.instance_mut(id).active = false;
        let pool = self.instance_pool();
        pool.erase(id.index());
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
    pub fn instance_buffer(&self, id: InstanceId, buffer_index: usize) -> Option<&VertexList> {
        let instance = self.instance(id);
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
    pub fn packed_buffer(&self, id: InstanceId) -> Option<PackedVertexBuffer> {
        let variant = self.variant(self.instance(id).variant?);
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

    /// Whether the instance pool exists and has a record at `index`: the
    /// condition of the walks over the pool, which a release may free.
    fn pool_reaches(&self, index: i32) -> bool {
        self.instances
            .as_ref()
            .is_some_and(|pool| index < i32::from(pool.capacity()))
    }

    /// Frees every instance and variant: the pending releases run twice (two
    /// frames' countdown), then every instance in use is released, and the
    /// packed buffer of every remaining variant is released; the pools go.
    #[doc(alias = "func_80100B4C")]
    pub fn free_all(&mut self, env: &mut impl VertexInstanceEnvironment) {
        self.release_pending(env);
        self.release_pending(env);
        let mut index = 1;
        while self.pool_reaches(index) {
            if self.instance_pool().is_element_alive(index) {
                self.release_instance(InstanceId::from_index(index), env);
            }
            index += 1;
        }
        self.instances = None;
        if let Some(pool) = self.variants.take() {
            for index in 1..i32::from(pool.capacity()) {
                if pool.is_element_alive(index) {
                    env.release_packed_vertices(pool.at(index).packed);
                }
            }
        }
    }

    /// Counts down the release timer of every instance that has one and
    /// releases the instance when it reaches zero. A pool of fewer than two
    /// records (the head only) has nothing to do.
    #[doc(alias = "func_80100C74")]
    pub fn release_pending(&mut self, env: &mut impl VertexInstanceEnvironment) {
        let mut index = 1;
        while self.pool_reaches(index) {
            let pool = self.instance_pool();
            if pool.is_element_alive(index) {
                let instance = pool.at_mut(index);
                if instance.release_timer != 0 {
                    instance.release_timer -= 1;
                    if instance.release_timer == 0 {
                        self.release_instance(InstanceId::from_index(index), env);
                    }
                }
            }
            index += 1;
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
    ) -> InstanceId {
        let id = self.allocate_instance();
        let list = model
            .vertex_list()
            .expect("a model has a readable vertex list");
        let mut copies = [None, None];
        for (i, copy) in (0..).zip(copies.iter_mut()) {
            if i < copy_count {
                *copy = Some(list.with_copy_flag());
            }
        }
        let variant =
            with_variant.then(|| self.find_or_create_variant(model, model_id, anim_id, rgb, env));
        let instance = self.instance_mut(id);
        instance.vertex_copies = copies;
        instance.variant = variant;
        instance.active = true;
        instance.release_timer = 0;
        id
    }

    /// Starts the release countdown of an instance: [`RELEASE_DELAY_FRAMES`]
    /// frames.
    ///
    /// # Panics
    ///
    /// If there is no instance pool or the id is not a record of it.
    #[doc(alias = "func_80100E18")]
    pub fn start_release(&mut self, id: InstanceId) {
        self.instance_mut(id).release_timer = RELEASE_DELAY_FRAMES;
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
        id: InstanceId,
        animation: AnimationHandle,
        env: &mut impl VertexInstanceEnvironment,
    ) {
        let Some(old) = self.instance_mut(id).variant else {
            return;
        };
        let variant = self.variant(old);
        if variant.refcount == 0 {
            return;
        }
        let model_id = i32::from(variant.model_id);
        let target = if variant.anim_id < ASSET_ANIM_ID_END {
            self.release_variant(old, env);
            let new = self.allocate_variant();
            self.instance_mut(id).variant = Some(new);
            new
        } else {
            env.release_packed_vertices(variant.packed);
            old
        };
        let model = env.model(model_id);
        let packed = env.pack_vertices(&model, Some(animation), None);
        let next_anim_id = self.next_anim_id;
        let variant = self.variant_mut(target);
        variant.packed = Some(packed);
        variant.model_id = model_id as i16;
        variant.anim_id = next_anim_id as i16;
        variant.refcount = 1;
        self.next_anim_id += 1;
    }
}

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

    fn variant(byte: u8) -> VariantId {
        VariantId::from_byte(byte).expect("a variant byte other than 0")
    }

    #[test]
    fn instances_take_the_first_free_record_and_the_pool_grows() {
        let mut state = VertexInstances::default();
        assert_eq!(state.allocate_instance(), InstanceId(1));
        assert_eq!(state.allocate_instance(), InstanceId(2));
        assert_eq!(state.allocate_instance(), InstanceId(3));
        assert_eq!(state.instances().unwrap().capacity(), 13);
    }

    #[test]
    fn an_instance_has_flagged_copies_and_is_released_after_two_frames() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        let id = state.create_instance(&model(), 5, 2, false, 0, None, &mut env);
        assert_eq!(id, InstanceId(1));
        let copy = state.instance_buffer(id, 1).expect("a second copy");
        assert_eq!(copy.vertex_count(), 2);
        // The low bit of the count word (the byte at +0x17).
        assert_eq!(copy.to_bytes()[0x17] & 1, 1);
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
        assert_eq!((a, b, c), (variant(1), variant(1), variant(2)));
        assert_eq!(state.variants().unwrap().at(1).refcount, 2);
        state.release_variant(a, &mut env);
        assert!(env.released.is_empty());
        state.release_variant(a, &mut env);
        assert_eq!(env.released, [Some(PackedVertexBuffer(1))]);
        state.release_variant(c, &mut env);
        assert!(state.variants().is_none());
    }

    #[test]
    fn regenerating_a_variant_gives_it_a_unique_animation_id() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        state.reset_anim_id();
        let id = state.create_instance(&model(), 7, 0, true, 3, None, &mut env);
        state.regenerate_variant(id, AnimationHandle(9), &mut env);
        let regenerated = state.instance(id).variant.expect("a variant");
        let entry = state.variant(regenerated);
        assert_eq!(i32::from(entry.anim_id), FIRST_UNIQUE_ANIM_ID);
        assert_eq!(state.next_anim_id(), FIRST_UNIQUE_ANIM_ID + 1);
        assert_eq!(entry.model_id, 7);
        // A second regeneration repacks in place.
        state.regenerate_variant(id, AnimationHandle(9), &mut env);
        assert_eq!(state.instance(id).variant, Some(regenerated));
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
    fn an_instance_without_a_variant_has_no_packed_buffer() {
        let mut env = Env::default();
        let mut state = VertexInstances::default();
        let plain = state.create_instance(&model(), 1, 0, false, 0, None, &mut env);
        let packed = state.create_instance(&model(), 1, 0, true, 0, None, &mut env);
        assert_eq!(state.packed_buffer(plain), None);
        assert_eq!(state.packed_buffer(packed), Some(PackedVertexBuffer(1)));
    }

    #[test]
    fn a_variant_byte_of_zero_is_no_variant() {
        assert_eq!(VariantId::from_byte(0), None);
        assert_eq!(variant(5).byte(), 5);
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
