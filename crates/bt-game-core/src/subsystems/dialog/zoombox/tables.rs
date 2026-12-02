//! `subsystems::dialog::zoombox::tables`: the TU's initialised data (T10, R-1.10). The values are ROM content and
//! never appear in the repository; the world's loader reads them from the ROM and hands them out through
//! [`ZoomboxWorld::zoombox_tables`](super::frame::ZoomboxWorld::zoombox_tables).

use bt_core::math::curve_lookup::CurvePoint;

/// T10. The zoombox's initialised data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoomboxTables {
    /// `D_80803E44_gczoombox`: the slide's curve, read by [`bt_core::math::curve_lookup::evaluate`] (seven
    /// points).
    pub slide_curve: Vec<CurvePoint>,
    /// `D_80803E30_gczoombox`: the sprite of each icon code, indexed by `0x87` minus the code (the original
    /// reaches it through a negative index off the scratch `D_80803E80`).
    pub icon_sprites: Vec<i16>,
}
