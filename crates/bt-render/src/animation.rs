//! Skeletal animation at run time: the playback controller, the animation
//! object that evaluates and cross-fades poses, and the cache of pose
//! buffers.
//!
//! Ported from `core2/anctrl.c` (the playback controller, 43 functions) and
//! `core2/1E64F00.c` (the pose buffer cache, 12 functions, and the animation
//! object embedded in the controller, 31 functions) of the decomp `dd255b2`:
//! 86 functions. `func_8008AEB4` and `func_8008BA5C`, which defragment a
//! block of the heap, are empty methods (D-20).
//!
//! | Module | What it is | Original |
//! |---|---|---|
//! | [`controller`] | the timeline of an animation: playback types, direction, subrange, transition, the queries | `core2/anctrl.c` |
//! | [`instance`] | the animation object: evaluation into a pose, the cross-fade, the callback | `core2/1E64F00.c`, second part |
//! | [`pose_cache`] | the pool of pose buffers with a time to live | `core2/1E64F00.c`, first part |
//! | [`keyframes`] | the keyframe interpolation and the store of a bone's transform into a pose (hand-written assembly, 2 functions) | `core2/1EB9DB0` |
//!
//! # The shape of the port
//!
//! The controller owns its animation object as a field, as the original
//! embeds it 0x1C bytes into the block. The pose cache (`D_80126CC0`, with
//! `D_80126CC4`) is an owned [`pose_cache::PoseCache`] that the functions
//! take as an argument; the slots an animation holds are indices into it.
//!
//! What the animation code asks of the rest of the game goes through traits
//! that stand for functions of other modules (their methods carry no
//! `#[doc(alias)]`, and their docs name the originals):
//!
//! - [`PoseBuffers`]: the pose buffer library of `core2/1EB93C0.c`
//!   (`bt_render::model`, ported by another unit at the same time): allocate,
//!   release and look up a pose buffer by handle, reset one to the identity
//!   and blend two.
//! - [`AnimationEvaluator`]: the animation asset of the asset cache and its
//!   evaluation into a pose (`bt_assets::cache`, `bt_assets::anim`).
//! - [`PosedModelDrawing`]: the bone matrices of a model from a pose
//!   (`core2/1E875C0.c`).
//! - [`ControllerTiming`]: the time step of the controller's timing modes.
//!
//! The animation assets and the walk over an animation's tracks are ported
//! (`bt_assets::anim`). The keyframe evaluator and the pose store that walk
//! calls, the two hand-written functions of `core2/1EB9DB0`, are
//! [`keyframes`]: `keyframes::KeyframeInterpolator` implements
//! `bt_assets::anim::KeyframeEvaluator` and
//! `bt_render::model::bone_pose::BonePose` implements
//! `bt_assets::anim::BonePose`.
//!
//! # Not ported here
//!
//! The pose buffers themselves, and the callback of the player's bone
//! scaling (`baanim.c`, `bt_game`).
//!
//! # Findings
//!
//! See `reports/porting/bt_render/animation.md`.

pub mod controller;
pub mod instance;
pub mod keyframes;
pub mod pose_cache;

/// The handle of a pose buffer of the [`PoseBuffers`] library (an `s16` in
/// the original). The library hands out handles other than 0: the
/// original's allocator answers 0 only when its handle table is full, a
/// limit the port does not have (R-4.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseHandle(pub i16);

impl PoseHandle {
    /// Handle 0, which no buffer has. The flush of the pose cache
    /// ([`pose_cache::PoseCache::release_all_and_shrink`]) asks the library
    /// to release it for an entry without a buffer, as the original does.
    pub const ZERO: PoseHandle = PoseHandle(0);

    /// The handle of the original's word: `None` for 0.
    pub const fn from_word(word: i16) -> Option<PoseHandle> {
        if word == 0 {
            None
        } else {
            Some(PoseHandle(word))
        }
    }

    /// The original's word of a handle: 0 for `None`.
    pub const fn word(handle: Option<PoseHandle>) -> i16 {
        match handle {
            Some(handle) => handle.0,
            None => 0,
        }
    }
}

/// The pose buffer library: the pool of bone-transform buffers behind the
/// handles of the pose cache (`core2/1EB93C0.c`, ported by the model unit).
pub trait PoseBuffers {
    /// A pose buffer: the original's pointer to the 0x1110 bytes of the
    /// buffer, valid until the handle is released.
    type Buffer: Copy;

    /// Allocates a pose buffer holding the identity pose and returns its
    /// handle. The original's `func_800DFD10`.
    fn allocate_pose(&mut self) -> PoseHandle;

    /// Releases the buffer of a handle. The original's `func_800DFCC0`.
    fn release_pose(&mut self, handle: PoseHandle);

    /// The buffer of a handle. The original's `func_800DFCE8`.
    fn pose_buffer(&mut self, handle: PoseHandle) -> Self::Buffer;

    /// Resets every bone of a pose to the identity transform. The original's
    /// `func_800DFAD0`.
    fn reset_pose_to_identity(&mut self, pose: Self::Buffer);

    /// Blends two poses into a third: the rotation by spherical
    /// interpolation, the scale and the translation linearly, at `blend`
    /// (0 is `from`, 1 is `to`). The original's `func_800DFD64`.
    fn blend_poses(
        &mut self,
        destination: Self::Buffer,
        from: Self::Buffer,
        to: Self::Buffer,
        blend: f32,
    );
}

/// The animation assets and their evaluation into a pose.
pub trait AnimationEvaluator: PoseBuffers {
    /// An animation asset: the original's pointer to its inflated bytes.
    type Asset: Copy;

    /// The animation asset of an asset id, loaded on a miss. The original's
    /// `func_800D674C` (`bt_assets::cache::AssetCache::get`).
    fn animation_asset(&mut self, animation_id: i16) -> Self::Asset;

    /// Evaluates the animation at the normalised `time` into `pose`. With
    /// `use_span` the keyframe evaluator gets the animation's frame span. The
    /// original's `func_800E0170`
    /// (`bt_assets::anim::Animation::write_pose`).
    fn evaluate_animation(
        &mut self,
        asset: Self::Asset,
        time: f32,
        use_span: bool,
        pose: Self::Buffer,
    );
}

/// The bone matrices of a model, built from a pose (`core2/1E875C0.c`).
pub trait PosedModelDrawing: PoseBuffers {
    /// A model's skeleton: the original's pointer to the skeleton asset.
    type Skeleton: Copy;

    /// Builds the bone matrices of the model whose matrix list has the
    /// handle, from the skeleton and the pose, applying the transform
    /// overrides of the model. The original's `func_800AE1E8`.
    fn build_bone_matrices_with_overrides(
        &mut self,
        matrix_list: i16,
        skeleton: Self::Skeleton,
        pose: Self::Buffer,
    );

    /// Builds the bone matrices of the model whose matrix list has the
    /// handle, from the skeleton and the pose. The original's `func_800AE290`.
    fn build_bone_matrices(
        &mut self,
        matrix_list: i16,
        skeleton: Self::Skeleton,
        pose: Self::Buffer,
    );
}

/// The time steps of the controller's timing modes, in seconds.
pub trait ControllerTiming {
    /// The time of the last frame ("game speed"). The original's
    /// `func_800D8FF8` (`bt_core::time::FrameTime::delta`).
    fn frame_delta(&mut self) -> f32;

    /// The time step of the intro synchronisation. The original's
    /// `_glintrosyncDll_entrypoint_5`, a function of an overlay.
    fn intro_sync_delta(&mut self) -> f32;
}

/// A recording environment for the unit tests of the submodules.
#[cfg(test)]
pub(crate) mod fake {
    use super::*;

    /// One call the animation code made on the environment.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Call {
        Allocate(i16),
        Release(i16),
        Buffer(i16),
        Identity(i16),
        Blend(i16, i16, i16, f32),
        Asset(i16),
        Evaluate(i16, f32, bool, i16),
        Matrices(i16, u32, i16),
        MatricesWithOverrides(i16, u32, i16),
        FrameDelta,
        IntroSync,
    }

    /// Hands out the handles 1, 2, 3 and so on; a buffer is its handle.
    #[derive(Default)]
    pub struct Fake {
        pub next_handle: i16,
        pub calls: Vec<Call>,
        pub delta: f32,
        pub intro: f32,
    }

    impl PoseBuffers for Fake {
        type Buffer = i16;

        fn allocate_pose(&mut self) -> PoseHandle {
            self.next_handle += 1;
            self.calls.push(Call::Allocate(self.next_handle));
            PoseHandle(self.next_handle)
        }

        fn release_pose(&mut self, handle: PoseHandle) {
            self.calls.push(Call::Release(handle.0));
        }

        fn pose_buffer(&mut self, handle: PoseHandle) -> i16 {
            self.calls.push(Call::Buffer(handle.0));
            handle.0
        }

        fn reset_pose_to_identity(&mut self, pose: i16) {
            self.calls.push(Call::Identity(pose));
        }

        fn blend_poses(&mut self, destination: i16, from: i16, to: i16, blend: f32) {
            self.calls.push(Call::Blend(destination, from, to, blend));
        }
    }

    impl AnimationEvaluator for Fake {
        type Asset = i16;

        fn animation_asset(&mut self, animation_id: i16) -> i16 {
            self.calls.push(Call::Asset(animation_id));
            animation_id
        }

        fn evaluate_animation(&mut self, asset: i16, time: f32, use_span: bool, pose: i16) {
            self.calls.push(Call::Evaluate(asset, time, use_span, pose));
        }
    }

    impl PosedModelDrawing for Fake {
        type Skeleton = u32;

        fn build_bone_matrices_with_overrides(&mut self, list: i16, skeleton: u32, pose: i16) {
            self.calls
                .push(Call::MatricesWithOverrides(list, skeleton, pose));
        }

        fn build_bone_matrices(&mut self, list: i16, skeleton: u32, pose: i16) {
            self.calls.push(Call::Matrices(list, skeleton, pose));
        }
    }

    impl ControllerTiming for Fake {
        fn frame_delta(&mut self) -> f32 {
            self.calls.push(Call::FrameDelta);
            self.delta
        }

        fn intro_sync_delta(&mut self) -> f32 {
            self.calls.push(Call::IntroSync);
            self.intro
        }
    }
}
