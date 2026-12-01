//! The collision block's getters.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the getters that read the block alone (`func_80095870`,
//! `func_8009588C`, `func_80096394`, `func_8009640C`, `func_80096434`, `func_80096440`,
//! `func_8009646C`, `func_800964D0`, `func_8009650C`, `func_80096518`, `func_80096524`,
//! `func_800965D4`); the others (the forwards to the tracker, the rest of the block's own) are the
//! plan's rest, which wave 4c's rest of `g4/collision` ports (the keep-position byte, the mode,
//! the three flags, the tracker's setters and the vertices, colours, owner and water triangle,
//! the two heights above the floor).
//!
//! The original's getters take the player and read the block through the word at +0x94; here the
//! block is the receiver. The mover state's fields (the first 0x58 bytes of the block) are 4b's
//! `MoverState`; its names for them are used.

use super::{CollisionMode, Medium, PlayerCollision};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::AssetRef;
use crate::actors::player::{Player, PlayerSlot, PlayersState};
use crate::subsystems::collision::CollisionState;
use crate::subsystems::collision::queries::{SurfaceKind, surface_kind as kind_of};
use crate::world::spatial::{CollisionTriangle, SurfaceFlags};
use bt_core::math::scalar::max_f32;
use bt_core::math::trig::arccos_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

impl<W> PlayerCollision<W> {
    /// The size the sweep uses, as `(lift, radius)` (`func_80095870`: the original hands out the two
    /// floats at +0x04 and +0x08 through its two pointers).
    #[doc(alias = "func_80095870")]
    pub fn size(&self) -> (f32, f32) {
        (self.mover.lift, self.mover.radius)
    }

    /// The surfaces the mover skips (`func_8009588C`).
    #[doc(alias = "func_8009588C")]
    pub fn skip(&self) -> SurfaceFlags {
        self.mover.skip
    }

    /// The frame's whole move (`func_80096394`).
    #[doc(alias = "func_80096394")]
    #[doc(alias = "func_800F58CC")]
    pub fn displacement(&self) -> Vec3 {
        self.displacement
    }

    /// Whether the player stood in the air the frame before and stands on something now
    /// (`func_8009640C`; the original's last branch returns the register that holds the comparison
    /// "was in the air", which is 0 there).
    #[doc(alias = "func_8009640C")]
    pub fn just_landed(&self) -> bool {
        self.mover.was_on_ground == 0 && self.mover.on_ground != 0
    }

    /// The flags of the contact triangle's copy (`func_80096434`; +0x74).
    #[doc(alias = "func_80096434")]
    pub fn contact_flags(&self) -> SurfaceFlags {
        self.contact_copy.flags
    }

    /// The normal of the contact (`func_80096440`).
    #[doc(alias = "func_80096440")]
    pub fn contact_normal(&self) -> Vec3 {
        self.mover.contact_normal
    }

    /// The three vertices of the contact triangle (`func_8009646C`).
    #[doc(alias = "func_8009646C")]
    pub fn contact_vertices(&self) -> [Vec3; 3] {
        self.mover.contact_vertices
    }

    /// The medium the player is in (`func_800964D0`).
    #[doc(alias = "func_800964D0")]
    pub fn medium(&self) -> Medium {
        self.medium
    }

    /// How many frames running the sweep hit something (`func_8009650C`; the byte at +0x55).
    #[doc(alias = "func_8009650C")]
    pub fn contact(&self) -> u8 {
        self.mover.contact_count
    }

    /// The byte the sweep sets when the player stands on something (`func_80096518`; +0x56).
    #[doc(alias = "func_80096518")]
    pub fn stable(&self) -> u8 {
        self.mover.on_ground
    }

    /// Whether the player is below the water's surface (`func_80096524`).
    #[doc(alias = "func_80096524")]
    pub fn below_water(&self) -> bool {
        self.below_water
    }

    /// The marker the player stands on (`func_800965D4`).
    #[doc(alias = "func_800965D4")]
    #[doc(alias = "func_800F55D0")]
    pub fn standing_on(&self) -> Option<MarkerId> {
        self.mover.standing_on
    }

    /// The floor's height (`func_80096364`; the tracker's, which raises a wading floor).
    #[doc(alias = "func_80096364")]
    #[doc(alias = "func_800F5628")]
    pub fn floor_height(&self) -> f32 {
        self.tracker.floor_height()
    }

    /// The floor's normal (`func_800963C0`).
    #[doc(alias = "func_800963C0")]
    #[doc(alias = "func_800F5680")]
    pub fn floor_normal(&self) -> Vec3 {
        self.tracker.floor_normal()
    }

    /// The angle between the floor's normal and straight up, in degrees (`func_800963E4`: the
    /// arccosine of the normal's y; the original is declared `int` and leaves the float in its
    /// result register \[D\]).
    #[doc(alias = "func_800963E4")]
    pub fn floor_slope(&self) -> f32 {
        arccos_degrees(self.floor_normal().y)
    }

    /// The water surface's height (`func_800964DC`).
    #[doc(alias = "func_800964DC")]
    pub fn water_height(&self) -> f32 {
        self.tracker.water_height()
    }

    /// Whether water was found at the player (`func_80096544`; the original is declared `void` and
    /// hands out the tracker's answer, the register of its callee).
    #[doc(alias = "func_80096544")]
    pub fn water_found(&self) -> bool {
        self.tracker.water_found()
    }

    /// Whether the floor's material bits (mask 0x1F00) equal `material` (`func_80096568`).
    #[doc(alias = "func_80096568")]
    pub fn floor_material_is(&self, material: u32) -> bool {
        self.tracker.floor_flags().0 & SurfaceFlags::ALL_MATERIALS.0 == material
    }

    /// The floor's flags masked by `mask` (`func_8009659C`).
    #[doc(alias = "func_8009659C")]
    #[doc(alias = "func_800F84D0")]
    pub fn floor_has(&self, mask: u32) -> u32 {
        self.tracker.floor_flags().0 & mask
    }

    /// The floor's surface flags (`func_80096628`).
    #[doc(alias = "func_80096628")]
    #[doc(alias = "func_800F55FC")]
    pub fn floor_flags(&self) -> SurfaceFlags {
        self.tracker.floor_flags()
    }

    /// The water's surface flags (`func_800966BC`).
    #[doc(alias = "func_800966BC")]
    #[doc(alias = "func_800F5E24")]
    pub fn water_flags(&self) -> SurfaceFlags {
        self.tracker.water_flags()
    }

    /// The byte that makes the update put the player back (`func_80095898`).
    #[doc(alias = "func_80095898")]
    pub fn keep_position(&self) -> u8 {
        self.keep_position
    }

    /// The collision mode (`func_80096388`).
    #[doc(alias = "func_80096388")]
    pub fn mode(&self) -> CollisionMode {
        self.mode
    }

    /// Whether the player was held at the water's surface this frame (`func_80096500`).
    #[doc(alias = "func_80096500")]
    pub fn clamped(&self) -> bool {
        self.clamped
    }

    /// Whether the sweep hit something three frames running (`func_80096530`).
    #[doc(alias = "func_80096530")]
    pub fn hit_three_times(&self) -> bool {
        self.hit_count == 3
    }

    /// Whether the update ran this frame (`func_800965C8`).
    #[doc(alias = "func_800965C8")]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Sets the floor the tracker treats as wading (`func_800962B0`).
    #[doc(alias = "func_800962B0")]
    pub fn set_wading_floor(&mut self, value: u8) {
        self.tracker.set_wading_floor(value);
    }

    /// Restarts the tracker (`func_80096704`).
    #[doc(alias = "func_80096704")]
    pub fn restart_tracker(&mut self) {
        self.tracker.restart();
    }

    /// Makes the tracker search again (`func_8009679C`).
    #[doc(alias = "func_8009679C")]
    pub fn search_again(&mut self) {
        self.tracker.search_again();
    }

    /// The colours of the floor triangle's three vertices (`func_800965E0`).
    #[doc(alias = "func_800965E0")]
    pub fn floor_colours(&self) -> [[u8; 4]; 3] {
        self.tracker.floor_colours()
    }

    /// The three vertices of the floor triangle (`func_80096604`).
    #[doc(alias = "func_80096604")]
    pub fn floor_vertices(&self) -> [Vec3; 3] {
        self.tracker.floor_vertices()
    }

    /// The floor triangle's reserved half word (`func_8009664C`).
    #[doc(alias = "func_8009664C")]
    pub fn floor_reserved(&self) -> u16 {
        self.tracker.floor_reserved()
    }

    /// What owns the floor triangle (`func_80096670`).
    #[doc(alias = "func_80096670")]
    #[doc(alias = "func_800F5654")]
    pub fn floor_owner(&self) -> Option<AssetRef> {
        self.tracker.floor_owner()
    }

    /// The water triangle under the player (`func_800966E0`).
    #[doc(alias = "func_800966E0")]
    #[doc(alias = "func_800F5E50")]
    pub fn water_triangle(&self) -> CollisionTriangle {
        self.tracker.water_triangle()
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// How high the player is above the floor (`func_800962D4`).
    #[doc(alias = "func_800962D4")]
    pub fn height_above_floor(&self) -> f32 {
        self.position.y() - self.collision.tracker.floor_height()
    }

    /// How high the player is above the higher of the floor and the water's surface
    /// (`func_8009630C`).
    #[doc(alias = "func_8009630C")]
    pub fn height_above_floor_or_water(&self) -> f32 {
        let floor = self.collision.tracker.floor_height();
        self.position.y() - max_f32(floor, self.collision.tracker.water_height())
    }
}

/// The kind of surface under the player: the kind the flags of the floor give (`func_80096694`,
/// which is declared `void` and leaves the kind of `func_800C84B0` in its result register \[D\]).
#[doc(alias = "func_80096694")]
#[doc(alias = "func_800F56AC")]
pub fn surface_kind<W: PlayersState + CollisionState>(
    world: &W,
    player: PlayerSlot,
) -> SurfaceKind {
    kind_of(world, world.player(player).collision.floor_flags())
}
