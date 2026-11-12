//! The planar mirror: the set-up of a map's mirror and the questions about
//! it.
//!
//! Ported from `core2/1E95F80.c` (decomp `dd255b2`): 6 of the 8 functions
//! of the file. The two that redirect the scene's rendering into the
//! mirror's own display lists and draw the reflection are deferred (below).
//!
//! # What the original does
//!
//! Three maps have a mirror (a floor or a wall that reflects the scene). A
//! table of the build, `D_8011A760`, gives each of them the mirror's plane (a
//! point and a normal), the asset of the mirror's surface, the surface's
//! render mode and whether the particles get a reflection plane at the
//! height of the point. When such a map is loaded, [`MirrorState::set_up`]
//! turns the plane into a reflection matrix (`I - 2 n nᵀ`, with the
//! translation `2 (p · n) n`) and keeps it, together with the same matrix
//! in fixed point (for the RSP) and the plane itself, and takes two
//! display-list buffers of 0x5DC0 bytes for the reflected scene.
//! [`MirrorState::release`] gives the buffers back when the map is left.
//! The questions "is the mirror on" and "where is this point in the mirror"
//! are asked by the camera and by the particles.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BC690` | [`MirrorState::set_up`] |
//! | `func_800BC8A0` | [`MirrorState::release`] |
//! | `func_800BCC28` | [`MirrorState::reflect`] |
//! | `func_800BCC58` | [`MirrorState::is_reflecting`] |
//! | `func_800BCC84` | [`MirrorState::is_set_up`] |
//! | `func_800BCC90` | [`push_mirror_matrix`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_801282E0` (0x128 bytes) | [`MirrorState`] |
//! | `D_801282E0.dl_buf` (+0x00, two pointers) | [`MirrorState::scene_lists`] |
//! | `D_801282E0.buf_idx` (+0x0C) | [`MirrorState::buffer_index`] |
//! | `D_801282E0.active` (+0x0D, also `D_801282ED`) | [`MirrorState::active`] |
//! | `D_801282E0.unk_E`, `unk_F` (+0x0E, +0x0F) | [`MirrorState::bounds_known`], [`MirrorState::bounds_measured`] |
//! | `D_801282E0.reflecting` (+0x10) | [`MirrorState::reflecting`] |
//! | `D_801282E0.mode`, `model_id` (+0x11, +0x12) | [`MirrorState::surface_mode`], [`MirrorState::surface_model`] |
//! | `D_801282F4` (+0x14, a float matrix) | [`MirrorState::reflection`] |
//! | `D_80128338` (+0x58, a fixed-point matrix) | [`MirrorState::fixed_reflection`] |
//! | `D_80128378`, `D_80128384` (+0x98, +0xA4) | [`MirrorState::plane_point`], [`MirrorState::plane_normal`] |
//! | `D_8011A760` (3 entries of 0x20 bytes) | an argument, [`MirrorMapEntry`] |
//!
//! # Deferred
//!
//! `func_800BC8F8` (redirects the caller's cursor into the mirror's buffer
//! and remembers the old one) and `func_800BC948` (closes the buffer,
//! restores the cursor, writes the mirror matrix and the calls of the
//! buffered scene, and draws the mirror surface's model): see
//! `mapping/deferred.toml`. The first stores a pointer to a heap block in
//! the cursor, which the oracle's lists (objects of the case) cannot
//! follow; the second also calls the model draw (`func_800DE498`), which
//! writes into the list and is not ported. The fields they use
//! (`saved_dl`, `unk_E`, `unk_F`, `matrix_dl`, the surface bounds) are in
//! [`MirrorState`] where the functions here set or clear them.
//!
//! # Equivalence decisions
//!
//! - **The buffers** are owned display lists ([`MIRROR_BUFFER_COMMANDS`]
//!   commands each), taken when the mirror is set up. Their pointers in the
//!   original's block are not part of the port.
//! - **The table** `D_8011A760` is ROM content (R-1.10): an argument.
//! - **The surface mode** is an `s16` of the table stored into a byte: the
//!   low byte is kept.
//! - **The reflection** of a point runs the point through the stored
//!   matrix (`bt_core::math::matrix::transform_point_row_vector`); the
//!   original returns the value of its callee (a K&R function without a
//!   `return`), which nobody reads.
//! - **A map without a mirror** leaves the state alone. A mirror that is set
//!   up twice without a release takes two more buffers (the first two are
//!   dropped, as the original leaks them); the game releases first.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{self, Mat4};
use bt_core::math::vec3::{self, Vec3};

use crate::gfx::display_list::{Address, Command, DisplayList, MatrixOperation, MatrixTarget};
use crate::gfx::matrix::FixedPointMatrix;
use crate::particles::manager::EmitterManager;

/// The number of maps with a mirror (the entries of the build's table).
pub const MIRROR_MAP_COUNT: usize = 3;
/// The commands each of the mirror's two display-list buffers holds: the
/// buffer is 0x5DC0 bytes of 8-byte commands.
pub const MIRROR_BUFFER_COMMANDS: usize = 0x5DC0 / 8;

/// What the mirror asks of the rest of the game.
pub trait MirrorEnvironment {
    /// The map that is loaded. The original's `func_800EA05C`.
    fn current_map(&mut self) -> i32;
}

/// One entry of the build's table of mirrors (`D_8011A760`, 32 bytes): the
/// map and what its mirror looks like.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MirrorMapEntry {
    /// The map (+0x00); 0 if the entry is unused.
    pub map: i16,
    /// The asset of the mirror's surface (+0x02).
    pub surface_model: i16,
    /// The render mode of the surface (+0x04); the state keeps the low byte.
    pub surface_mode: i16,
    /// Whether the particles get a reflection plane at the height of the
    /// mirror (+0x06).
    pub reflection_plane: bool,
    /// A point on the mirror's plane (+0x08).
    pub origin: Vec3,
    /// The normal of the mirror's plane (+0x14); it is normalised when the
    /// mirror is set up.
    pub normal: Vec3,
}

/// The mirror of the loaded map.
#[doc(alias = "D_801282E0")]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MirrorState {
    /// The two buffers of the reflected scene (+0x00, +0x04), while the
    /// mirror is set up.
    pub scene_lists: Option<[DisplayList; 2]>,
    /// Which of the two buffers the next reflection uses (+0x0C).
    pub buffer_index: u8,
    /// The mirror is set up (+0x0D). A byte of its own beside the buffers,
    /// as in the original: [`MirrorState::release`] and
    /// [`MirrorState::is_set_up`] test it, not the buffers.
    pub active: bool,
    /// The bounds of the surface are known, so the surface is only drawn when
    /// the view sees them (+0x0E); set by the deferred draw.
    pub bounds_known: bool,
    /// The bounds of the surface have been measured (+0x0F); set by the
    /// deferred draw.
    pub bounds_measured: bool,
    /// The scene is being reflected or may be (+0x10).
    pub reflecting: bool,
    /// The render mode of the surface (+0x11).
    pub surface_mode: u8,
    /// The asset of the surface (+0x12).
    pub surface_model: i16,
    /// The reflection matrix (+0x14).
    pub reflection: Mat4,
    /// The reflection matrix in fixed point, for the RSP (+0x58).
    pub fixed_reflection: FixedPointMatrix,
    /// A point on the plane (+0x98).
    pub plane_point: Vec3,
    /// The unit normal of the plane (+0xA4).
    pub plane_normal: Vec3,
}

impl MirrorState {
    /// Sets the mirror up if the loaded map has one in `table`: takes the
    /// two buffers, computes the reflection matrix and keeps the plane. A map
    /// that has none changes nothing. A mirror with the flag for it gives the
    /// particles a reflection plane at the height of its point. Returns
    /// whether the map has a mirror (the original returns nothing).
    ///
    /// # Panics
    ///
    /// As [`truncate_to_i32`] for the height of the point, and as
    /// [`FixedPointMatrix::from_floats`] for a matrix element the console
    /// does not convert.
    #[doc(alias = "func_800BC690")]
    pub fn set_up(
        &mut self,
        env: &mut impl MirrorEnvironment,
        particles: &mut EmitterManager,
        table: &[MirrorMapEntry; MIRROR_MAP_COUNT],
    ) -> bool {
        let map = env.current_map();
        let Some(entry) = table.iter().find(|entry| i32::from(entry.map) == map) else {
            return false;
        };
        if entry.reflection_plane {
            particles.set_reflection_plane(truncate_to_i32(entry.origin.y));
        }
        self.reflecting = true;
        self.active = true;
        self.bounds_measured = false;
        self.bounds_known = false;
        self.surface_model = entry.surface_model;
        self.surface_mode = entry.surface_mode as u8;
        self.scene_lists = Some([
            DisplayList::with_capacity(MIRROR_BUFFER_COMMANDS),
            DisplayList::with_capacity(MIRROR_BUFFER_COMMANDS),
        ]);
        let mut normal = Vec3::ZERO;
        vec3::normalize_into(&mut normal, &entry.normal);
        let m = &mut self.reflection.rows;
        m[0][0] = 1.0 - (2.0 * normal.x) * normal.x;
        m[1][0] = (2.0 * -normal.y) * normal.x;
        m[2][0] = (2.0 * -normal.z) * normal.x;
        m[0][1] = (2.0 * -normal.x) * normal.y;
        m[1][1] = 1.0 - (2.0 * normal.y) * normal.y;
        m[2][1] = (2.0 * -normal.z) * normal.y;
        m[0][2] = (2.0 * -normal.x) * normal.z;
        m[1][2] = (2.0 * -normal.y) * normal.z;
        m[2][2] = 1.0 - (2.0 * normal.z) * normal.z;
        m[0][3] = 0.0;
        m[1][3] = 0.0;
        m[2][3] = 0.0;
        let distance = 2.0 * vec3::dot(&entry.origin, &normal);
        m[3][0] = normal.x * distance;
        m[3][1] = normal.y * distance;
        m[3][2] = normal.z * distance;
        m[3][3] = 1.0;
        self.fixed_reflection = FixedPointMatrix::from_floats(&self.reflection);
        self.plane_normal = normal;
        self.plane_point = entry.origin;
        true
    }

    /// Gives the two buffers back, if the mirror is set up, and switches it
    /// off. The rest of the state stays.
    #[doc(alias = "func_800BC8A0")]
    pub fn release(&mut self) {
        if self.active {
            self.scene_lists = None;
            self.active = false;
        }
    }

    /// The mirror image of a point: the point run through the reflection
    /// matrix.
    #[doc(alias = "func_800BCC28")]
    pub fn reflect(&self, point: &Vec3) -> Vec3 {
        let mut image = Vec3::default();
        matrix::transform_point_row_vector(&mut image, &self.reflection, point);
        image
    }

    /// Whether the scene is reflected now: the mirror is set up and the
    /// reflection is on.
    #[doc(alias = "func_800BCC58")]
    pub fn is_reflecting(&self) -> bool {
        self.active && self.reflecting
    }

    /// Whether the loaded map's mirror is set up. The original's
    /// `func_800BCC84` returns the byte; the game's shadow code uses it to
    /// switch the shadows off.
    #[doc(alias = "func_800BCC84")]
    pub fn is_set_up(&self) -> bool {
        self.active
    }
}

/// Appends the command that multiplies the projection matrix with the
/// mirror's fixed-point matrix (`D_80128338`).
#[doc(alias = "func_800BCC90")]
pub fn push_mirror_matrix(list: &mut DisplayList) {
    list.push(Command::Matrix {
        matrix: Address::MirrorMatrix,
        target: MatrixTarget::Projection,
        operation: MatrixOperation::Multiply,
        push: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Map(i32);

    impl MirrorEnvironment for Map {
        fn current_map(&mut self) -> i32 {
            self.0
        }
    }

    fn floor() -> MirrorMapEntry {
        MirrorMapEntry {
            map: 0x151,
            surface_model: 0x861,
            surface_mode: 0xFF,
            reflection_plane: true,
            origin: Vec3 {
                x: 0.0,
                y: 100.0,
                z: 0.0,
            },
            normal: Vec3 {
                x: 0.0,
                y: 2.0,
                z: 0.0,
            },
        }
    }

    fn table() -> [MirrorMapEntry; MIRROR_MAP_COUNT] {
        [
            MirrorMapEntry {
                map: 1,
                ..MirrorMapEntry::default()
            },
            floor(),
            MirrorMapEntry {
                map: 3,
                ..MirrorMapEntry::default()
            },
        ]
    }

    #[test]
    fn a_floor_mirror_reflects_heights_about_its_plane() {
        let mut state = MirrorState::default();
        let mut particles = EmitterManager::new();
        assert!(state.set_up(&mut Map(0x151), &mut particles, &table()));
        assert!(state.is_reflecting() && state.is_set_up());
        assert_eq!(particles.reflection_plane(), Some(100));
        // The normal is normalised: the plane is y = 100, a point at 130 is
        // at 70 in the mirror and x and z stay.
        let image = state.reflect(&Vec3 {
            x: 5.0,
            y: 130.0,
            z: -7.0,
        });
        assert_eq!((image.x, image.y, image.z), (5.0, 70.0, -7.0));
        assert_eq!(state.surface_mode, 0xFF);
        let lists = state.scene_lists.as_ref().expect("two buffers");
        assert_eq!(lists[0].capacity(), Some(MIRROR_BUFFER_COMMANDS));
    }

    #[test]
    fn a_map_without_a_mirror_changes_nothing() {
        let mut state = MirrorState::default();
        let mut particles = EmitterManager::new();
        assert!(!state.set_up(&mut Map(7), &mut particles, &table()));
        assert_eq!(state, MirrorState::default());
        assert_eq!(particles.reflection_plane(), None);
    }

    #[test]
    fn releasing_takes_the_buffers_and_the_mirror_away() {
        let mut state = MirrorState::default();
        let mut particles = EmitterManager::new();
        state.set_up(&mut Map(0x151), &mut particles, &table());
        state.release();
        assert!(!state.is_set_up() && !state.is_reflecting());
        assert!(state.scene_lists.is_none());
        // Releasing an unset mirror does nothing.
        state.release();
    }

    #[test]
    fn the_matrix_command_points_to_the_mirror_matrix() {
        let mut list = DisplayList::new();
        push_mirror_matrix(&mut list);
        assert_eq!(
            list.commands(),
            [Command::Matrix {
                matrix: Address::MirrorMatrix,
                target: MatrixTarget::Projection,
                operation: MatrixOperation::Multiply,
                push: false,
            }]
        );
    }
}
