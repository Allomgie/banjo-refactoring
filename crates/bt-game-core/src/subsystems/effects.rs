//! Gameplay effects that game code spawns.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the state [`Effects`] (S15, empty:
//! the tables are ROM content held by `bt_game`) with the state trait
//! [`EffectsState`] (F15), the records [`DebrisKind`], [`DebrisBurst`] and
//! [`DebrisColumn`] and the service trait [`EffectsWorld`] (F35). The module is
//! one file (`g4/effects.md` section 6), which the functions of `core2/1E78BF0.c`
//! (the player's effects), `core2/1E8DCD0.c` and `core2/1EE27C0.c` fill.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use bt_core::math::color::Rgba8;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// T35 \[fixed 4b S15\]. The state of `subsystems::effects`: the root keeps no
/// global (the debris slots are `bt_render::particles`' `SharedEmitterCache`);
/// the leaves (4d L5) add theirs (R-leaf).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {}

/// The state trait \[fixed 4b F15\].
pub trait EffectsState {
    fn effects(&self) -> &Effects;
    fn effects_mut(&mut self) -> &mut Effects;
}

/// T37 \[preferred; O2 newtype, O5 Q-4b4-11, P2-53\]. A kind of debris: the
/// slot of `SharedEmitterCache` and the sprite (`func_800B4470`'s last
/// argument). A kind of 3 or more panics with "debris kind outside the three
/// slots" (the original reads beside the cache and the sprite table;
/// DEVIATIONS row). The case check (`CASE_CHECKS_W4.md`, bundle P2-53)
/// closes the domain: all 12 callers (core2/1EE27C0.c:447 and eleven in
/// wave 5) pass literals 0 to 2; not data-driven, no pointer use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DebrisKind(pub u8);

impl DebrisKind {
    /// The three debris slots (`D_80127F00[3]`, R-4.11).
    pub const COUNT: usize = 3;
    /// Kind 0: the only kind whose particles get a frame rate (the original
    /// compares the sprite's address with the table's first element).
    pub const FIRST: Self = Self(0);
}

/// T38 \[preferred\]. A burst of debris: `func_800B4470`'s arguments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisBurst<'a> {
    pub position: &'a Vec3,
    /// \[O4: tested against NULL\] the direction (scaled to 30); none: no velocity.
    pub direction: Option<&'a Vec3>,
    /// \[O4: tested against NULL\] the particles' colour; none leaves the emitter's.
    pub color: Option<&'a Rgba8>,
    /// \[O1: tested against 0, P\] flags 0x228 when non-zero, 0x238 when 0.
    pub without_flag_10: i32,
    /// The particles' lifetime (both ends of the range).
    pub lifetime: f32,
    /// Added to the upward speed after a division by `lifetime` (not when 0.0).
    pub lift: f32,
    /// The start size and the growth to the end size, in 175ths (code: the divisor).
    pub size: i32,
    pub growth: i32,
    pub kind: DebrisKind,
}

/// T39 \[preferred\]. A column of debris (`func_80109748`'s arguments after the base).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisColumn {
    pub count: i32,
    /// The height above the base, drawn per burst.
    pub height_min: i32,
    pub height_max: i32,
    pub lifetime: f32,
    pub size: i32,
    /// The growth, drawn per burst.
    pub growth_min: i32,
    pub growth_max: i32,
}

/// Up-calls into `subsystems::effects` and its leaves (4b's F35, which the
/// interface plan left empty, with the methods `g4/effects.md` adds): the
/// player's effects, debris and hit sparks.
pub trait EffectsWorld: Sized {
    /// `func_8009FBB0`, `func_8009FC34`, `func_8009FC80`, `func_8009FD24` (callers: 4c).
    fn spawn_player_air_bubbles(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        half_size: f32,
    ) -> EmitterId;
    fn spawn_player_ripple(&mut self, player: PlayerSlot, size: i32);
    fn spawn_player_sparkle(&mut self, player: PlayerSlot);
    fn spawn_player_splash(&mut self, player: PlayerSlot, from_feet: i32);
    /// `func_800B4470` (5b-1's `spawn_dust_cloud`; callers 4a, 4d, wave 5).
    fn spawn_debris(&mut self, burst: DebrisBurst<'_>);
    /// `func_801094E0`, `func_80109600`, `func_8010963C`, `func_8010965C`,
    /// `func_801096C8`, `func_80109704`, `func_80109748`.
    fn spawn_hit_flash(&mut self, position: &Vec3, scale: f32);
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_hit_sparks_at(
        &mut self,
        actor: ActorIndex,
        fallback: &Vec3,
        attacker: Option<MarkerId>,
    );
    fn spawn_custom_hit_sparks(&mut self, actor: ActorIndex);
    fn spawn_hit_flash_only(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_debris_column_at(&mut self, actor: ActorIndex, column: DebrisColumn);
    fn spawn_debris_column(&mut self, base: &Vec3, column: DebrisColumn);
    // -- NEW: the root's call into its leaf (R-leaf; 4d §5.5 L5 `fx/ripple.c` 1)
    /// `_fxripple_entrypoint_1`: a ripple of a size at a position with the water's flags.
    fn spawn_ripple_with_flags(&mut self, size: i32, position: &Vec3, flags: u32);
}
