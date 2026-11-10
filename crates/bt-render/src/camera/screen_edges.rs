//! Five fixed directions of a camera that looks 68 degrees down: its
//! centre and four corners.
//!
//! Ported from `core2/1E7EC10.c` (decomp `dd255b2`): `func_800A5320`, the
//! one function of that TU the mapping gives to the camera. Its one caller
//! is the world overlay (`overlays/gs/worldDll.c`), at start-up.
//!
//! # What the original does
//!
//! It turns the vector (0, -1, 0) by 68 degrees about the x axis into a
//! *centre* direction, builds a sideways offset from it and a factor of
//! the build's read-only data (`D_801255C0`), and stores the centre and
//! the four combinations of offset and centre in five global vectors
//! (`D_801270A0` to `D_801270E0`). No decompiled code reads them
//! (category Q of the findings report).
//!
//! # Shape of the port
//!
//! The five globals are the fields of [`ScreenEdgeDirections`], computed
//! by [`ScreenEdgeDirections::compute`]. The factor is initialised data of
//! the build (ROM content, R-1.10): the caller reads it from the ROM and
//! passes it in.
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_801270A0`, `D_801270B0`, `D_801270C0`, `D_801270D0` | [`ScreenEdgeDirections::corners`] |
//! | `D_801270E0` | [`ScreenEdgeDirections::center`] |
//! | `D_801255C0` | the argument `side_factor` |

use bt_core::math::vec3::{self, Vec3};

/// The angle of the centre direction about the x axis, in degrees.
const CENTER_PITCH: f32 = 68.0;

/// The centre direction and the four corner directions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScreenEdgeDirections {
    /// The four corners: edge plus centre, edge minus centre, minus edge
    /// minus centre, minus edge plus centre (in x and y; z is the
    /// centre's).
    #[doc(alias = "D_801270A0")]
    #[doc(alias = "D_801270B0")]
    #[doc(alias = "D_801270C0")]
    #[doc(alias = "D_801270D0")]
    pub corners: [Vec3; 4],
    /// The centre direction: (0, -1, 0) turned by 68 degrees about the x
    /// axis.
    #[doc(alias = "D_801270E0")]
    pub center: Vec3,
}

impl ScreenEdgeDirections {
    /// Computes the five directions. `side_factor` is the float the
    /// build holds at `D_801255C0`.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "func_800A5320")]
    pub fn compute(side_factor: f32) -> ScreenEdgeDirections {
        let mut down = Vec3::ZERO;
        let mut edge = Vec3::ZERO;
        let mut center = Vec3::ZERO;
        vec3::set(&mut down, 0.0, -1.0, 0.0);
        vec3::rotate_x(&mut center, &down, CENTER_PITCH);
        vec3::set(&mut edge, side_factor * center.y, 0.0, center.z);
        ScreenEdgeDirections {
            center,
            corners: [
                Vec3::new(edge.x + center.x, edge.y + center.y, center.z),
                Vec3::new(edge.x - center.x, edge.y - center.y, center.z),
                Vec3::new(-edge.x - center.x, -edge.y - center.y, center.z),
                Vec3::new(-edge.x + center.x, -edge.y + center.y, center.z),
            ],
        }
    }
}
