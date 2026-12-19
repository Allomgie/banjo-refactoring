//! `world::triggers::player_control_zone` (TU `overlays/ch/banjoctrl.c`, 29 functions): the player control zone, one
//! actor kind placed in maps whose **mode** (its state, set from the spawn's yaw) decides what it does to the main
//! player each frame.
//!
//! | Mode | What |
//! |---|---|
//! | 1 | nothing |
//! | 2 | kill plane: in the zone and below the zone's height, the interrupt 0x91 ([`kill_plane`]) |
//! | 3 | hot water: launches the player out of the pool at a clear angle ([`hot_water_launch`]) |
//! | 4, 5 | cooldown effects: while a condition holds an effect, at most every 3 seconds ([`cooldown_step`]) |
//! | 6 | a box: the player kept 1200 inside the map's bounds, and the kill plane's guard ([`bounded`]) |
//! | 7 | a cube the player is thrown out of from its top ([`cube_throw`]) |
//! | 8 | a ceiling at the zone's height ([`ceiling`]) |
//! | 9 | sinks the player in medium 0x19 every 3 seconds ([`sink`]) |
//! | 10 | launches the player onto the middle of a ground span far out ([`ledge_launch`]) |
//! | 11 | music: track 0x4A and a duck faded by the player's height above the zone ([`music_by_height`]) |
//! | 12 | pushes the player out of a sphere while it is in the first-person family ([`sphere_push`]) |
//!
//! # Decisions
//!
//! * **Services.** The kind asks the rest of the game through [`ControlZoneServices`], one method per original callee that
//!   the oracle replaces by a stub (the family pattern of the fire and the ambient kinds); [`ControlZoneBounds`] bundles it
//!   with the actor world. bt_core's maths and timers run for real. The ROM content (the two points and the three
//!   sound scripts) comes through [`ControlZoneData`] and is read by symbol at run time (R-1.10).
//! * **The mode** is stage F's state (`kind_state`, bits 15 to 10 of the word at +0x70); the first update starts it
//!   from the spawn's yaw (R1: the yaw truncated to an `int`). [`ZoneMode`] is a newtype with the nine named
//!   values; any other state does nothing.
//! * **The cooldown rule** (the original's two function pointers at +0x24 and +0x50) is the closed set
//!   [`CooldownRule`]; [`ZoneLocal::rule`] keeps what [`start_cooldown`] stored, so a zone whose state became 4 or 5
//!   after the first update (G1) has none. Q-4dL8-23: the rule is kept in the word +0x24 of the local block only; the
//!   word +0x50 is stage F's neutral field and stays untouched.
//! * **The zone's local block** (+0x18 to +0x30) is [`ZoneLocal`]: the player's position of the frame (three
//!   floats), the rule, the cooldown timer and its length, and the phase byte.
//! * **Bit 20 of the lifecycle word** (+0x65 bit 0x10) means "this zone splashes" for mode 3 (set outside Chilli
//!   Billi) and "the music duck is on" for mode 11; the kinds do not mix modes.
//! * **\[D\]** The original calls some callees with arguments they ignore or through registers it did not set
//!   (`func_800EA05C(actor, mode)`, `func_800CC338` with a fourth argument, `func_800F5D70` and `func_800F8418` with
//!   an extra actor, `func_808007D8` and the effects without a declared parameter); the port passes what the callee
//!   uses. The framework's generic update hooks (the alternative update, the draw hook, the remove hook of the
//!   descriptor's tail) are stage F's and not repeated here.
//!
//! # Panics
//!
//! * G1: a zone in mode 4 or 5 whose rule was never set (the state changed after the first update; no writer of the
//!   state exists in this TU): the original calls through a null pointer; the port panics ([`set_phase`],
//!   [`cooldown_condition`]).
//! * The first update panics where the yaw does not fit an `int` (the console stops at the conversion).
//! * [`nearest_clear_angle`] does not return for a NaN angle, as the original does not.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerSlot, TransformationId, TransformationMask,
};
use crate::world::manager::MapId;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::{angle_difference_magnitude, yaw_between_points};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::vec3::{
    Vec3, is_nonzero, set_length, set_xz_direction, set_xz_direction_keep_y, subtract,
};
use bt_core::time::FrameTime;

/// The zone's actor id (the descriptor's first word).
#[doc(alias = "D_80801270_chbanjoctrl")]
pub const ZONE_ACTOR: ActorId = ActorId(0x14D);

/// The map in which the hot-water zone does not splash (Chilli Billi, `HP_CHILLI_BILLI`).
pub const HP_CHILLI_BILLI: MapId = MapId(0x12B);

/// The transformation set of the van (`ALLOW_VAN`).
pub const VAN: TransformationMask = TransformationMask(0x8000);

/// The interrupt that voids the player out (the kill plane).
const KILL_INTERRUPT: InterruptId = InterruptId(0x91);
/// The interrupt that launches the player (modes 3 and 10).
const LAUNCH_INTERRUPT: InterruptId = InterruptId(0x52);
/// The interrupt that makes the player sink or scald (modes 4 and 9).
const SINK_INTERRUPT: InterruptId = InterruptId(0x51);
/// The interrupt of the floor guard.
const GUARD_INTERRUPT: InterruptId = InterruptId(0x18);

/// The medium of mode 9: the surface kind the sink acts in.
const SINK_MEDIUM: i32 = 0x19;
/// The medium of mode 10: the surface kind the ledge launch acts on.
const LEDGE_MEDIUM: i32 = 0x14;
/// Bit 20 of the lifecycle word (+0x65, mask 0x10).
const FLAG_20: u32 = 1 << 20;
/// The word's bits 31 to 25 (the territory group) cleared by [`enter_mode`].
const TERRITORY_GROUP_BITS: u32 = 0xFE00_0000;
/// The music track of mode 11.
const TRACK: i32 = 0x4A;
/// The duck category mode 11 adds.
const DUCK: u32 = 3;
/// The track's fade-out time in milliseconds.
const FADE_OUT_MILLIS: i32 = 0x7D0;
/// The track's fade time while the player is above the zone.
const FADE_MILLIS: i32 = 2000;
/// The volume the track has at its loudest.
const TRACK_VOLUME: f32 = 20000.0;
/// The height above the zone over which the music fades out.
const MUSIC_RANGE: f32 = 2000.0;
/// The cooldown of the effects of modes 4 and 5, in seconds.
const COOLDOWN: f32 = 3.0;
/// The timer of mode 9, in seconds.
const SINK_TIMER: f32 = 3.0;
/// The length of the hot-water launch.
const LAUNCH_LENGTH: f32 = 3100.0;
/// The box's inset from the map's bounds.
const BOX_INSET: f32 = 1200.0;
/// The push's length while the player is in the first-person family.
const BOX_PUSH: f32 = 100.0;
/// The kind of the push of [`keep_in_bounds`].
const BOX_PUSH_KIND: i32 = 10;
/// The floor guard's band above the zone's height.
const GUARD_BAND: f32 = 200.0;
/// The cube's top margin.
const CUBE_MARGIN: f32 = 100.0;
/// The height of the ledge launch's ground line.
const LEDGE_LINE: f32 = -3000.0;
/// The ledge's floor window (above and below the line).
const LEDGE_WINDOW: f32 = 20.0;
/// The first distance of the ledge search.
const LEDGE_FIRST: f32 = 3200.0;
/// The step of the ledge search.
const LEDGE_STEP: i32 = 100;
/// The end of the ledge search (offsets 0 up to this, not including).
const LEDGE_END: i32 = 600;

/// The state numbers of the zone's modes (T1, N2; the state is stage F's field).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoneMode(pub i32);

impl ZoneMode {
    /// Mode 1: nothing.
    pub const NOTHING: Self = Self(1);
    /// Mode 2: the kill plane.
    pub const KILL_PLANE: Self = Self(2);
    /// Mode 3: the hot water's launch.
    pub const HOT_WATER: Self = Self(3);
    /// Mode 4: the effect while on the hot pool's floor.
    pub const HOT_FLOOR: Self = Self(4);
    /// Mode 5: the effect while high above the water.
    pub const HIGH_ABOVE_WATER: Self = Self(5);
    /// Mode 6: the box.
    pub const BOX: Self = Self(6);
    /// Mode 7: the cube the player is thrown out of.
    pub const CUBE_THROW: Self = Self(7);
    /// Mode 8: the ceiling.
    pub const CEILING: Self = Self(8);
    /// Mode 9: the sink.
    pub const SINK: Self = Self(9);
    /// Mode 10: the ledge launch.
    pub const LEDGE_LAUNCH: Self = Self(10);
    /// Mode 11: the music by height.
    pub const MUSIC: Self = Self(11);
    /// Mode 12: the sphere push.
    pub const SPHERE_PUSH: Self = Self(12);
}

/// T2. What a cooldown zone tests and does: the closed set of the original's two pairs of function pointers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CooldownRule {
    /// Mode 4: the player stands on the hot pool's floor (`func_800F69E8`); the effect is the pool's steam
    /// (`_chbanjoctrl_entrypoint_1`).
    HotWaterFloor,
    /// Mode 5: the player is high above the water (`func_800F6968`); the effect is a hit and a splash
    /// (`_chbanjoctrl_entrypoint_2`).
    HighAboveWater,
}

/// The phases of the cooldown machine (the byte at +0x30).
const PHASE_WAITING: u8 = 1;
/// See [`PHASE_WAITING`]: the timer counts down.
const PHASE_COOLING: u8 = 2;

/// T3. The zone's local block (+0x18 to +0x30 of the actor).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneLocal {
    /// The player's position of the frame (+0x18, three floats), copied by [`zone_update`].
    pub player_position: Vec3,
    /// What [`start_cooldown`] stored (the original's words +0x24 and +0x50); `None` before it ran (G1).
    pub rule: Option<CooldownRule>,
    /// The cooldown's timer (+0x28).
    pub timer: f32,
    /// The cooldown's length (+0x2C).
    pub cooldown: f32,
    /// The phase (+0x30): 1 waits for the condition, 2 counts the timer down, anything else does nothing.
    pub phase: u8,
}

/// The offset of the rule's code in the actor's local block (word 3, +0x24).
const RULE_WORD: usize = 3;
/// The offset of the phase byte in the local block (+0x30).
const PHASE_BYTE: usize = 0x18;

impl ZoneLocal {
    /// Reads the zone's block of an actor.
    pub fn of(actor: &Actor) -> Self {
        let float = |word: usize| {
            f32::from_be_bytes(
                actor.local_raw()[4 * word..4 * word + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        let code = u32::from_be_bytes(
            actor.local_raw()[4 * RULE_WORD..4 * RULE_WORD + 4]
                .try_into()
                .expect("four bytes"),
        );
        ZoneLocal {
            player_position: Vec3::new(float(0), float(1), float(2)),
            rule: match code {
                1 => Some(CooldownRule::HotWaterFloor),
                2 => Some(CooldownRule::HighAboveWater),
                _ => None,
            },
            timer: float(4),
            cooldown: float(5),
            phase: actor.local_raw()[PHASE_BYTE],
        }
    }

    /// Stores the block into an actor (the bytes of the block beside the fields stay).
    pub fn store(&self, actor: &mut Actor) {
        let mut put = |word: usize, value: f32| {
            actor.local_raw_mut()[4 * word..4 * word + 4].copy_from_slice(&value.to_be_bytes());
        };
        put(0, self.player_position.x);
        put(1, self.player_position.y);
        put(2, self.player_position.z);
        put(4, self.timer);
        put(5, self.cooldown);
        let code: u32 = match self.rule {
            None => 0,
            Some(CooldownRule::HotWaterFloor) => 1,
            Some(CooldownRule::HighAboveWater) => 2,
        };
        actor.local_raw_mut()[4 * RULE_WORD..4 * RULE_WORD + 4]
            .copy_from_slice(&code.to_be_bytes());
        actor.local_raw_mut()[PHASE_BYTE] = self.phase;
    }
}

/// Which of the three splash scripts plays (the sound of [`splash`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplashSound {
    /// Kazooie's (`D_808012C4`).
    Kazooie,
    /// Mumbo's (`D_808012D4`).
    Mumbo,
    /// Everyone else's (`D_808012E4`).
    Other,
}

/// The zone's ROM content: initialised data of the overlay, read by symbol.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoneTables {
    /// The centre of the hot water's launch cylinder (`D_808012B8`, three words).
    pub hot_water_centre: Vec3,
    /// The origin the ledge launch looks away from (`D_808012F4`, twelve bytes).
    pub ledge_origin: Vec3,
    /// The three sound scripts (`D_808012C4`, `D_808012D4`, `D_808012E4`; sixteen bytes each) as halfwords, in the
    /// order of [`SplashSound`].
    pub scripts: [[i16; 8]; 3],
}

/// The loader's one step: the tables from the bytes of their symbols (`D_808012B8` and `D_808012F4`, three
/// big-endian floats each; `D_808012C4`, `D_808012D4` and `D_808012E4`, eight big-endian halfwords each).
pub fn load_zone_tables(
    centre: &[u8; 12],
    origin: &[u8; 12],
    scripts: [&[u8; 16]; 3],
) -> ZoneTables {
    let vector = |bytes: &[u8; 12]| {
        let float = |index: usize| {
            f32::from_be_bytes([
                bytes[index * 4],
                bytes[index * 4 + 1],
                bytes[index * 4 + 2],
                bytes[index * 4 + 3],
            ])
        };
        Vec3::new(float(0), float(1), float(2))
    };
    let script = |bytes: &[u8; 16]| {
        let mut halfwords = [0i16; 8];
        for (index, halfword) in halfwords.iter_mut().enumerate() {
            *halfword = i16::from_be_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
        }
        halfwords
    };
    ZoneTables {
        hot_water_centre: vector(centre),
        ledge_origin: vector(origin),
        scripts: scripts.map(script),
    }
}

/// The zone's ROM content.
pub trait ControlZoneData {
    /// The tables of the overlay (O14).
    fn zone_tables(&self) -> &ZoneTables;
}

/// What the zone asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach). The player of a call is the slot `main_player` answered.
pub trait ControlZoneServices {
    /// `func_800D8FF8`, `func_800D9078`, `func_800D90A4`: the frame's time (the timers count by it).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_80101FDC`: starts the animation of a state number (the state becomes the actor's mode).
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `_subaddieDll_entrypoint_1`: gives the actor the territory at its own position.
    fn assign_territory_here(&mut self, actor: ActorIndex);
    /// `func_800CC338`: the volume of a territory group that holds a point; -1 for none.
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;
    /// `func_8001210C`: the frame's parity for a divisor.
    fn frame_parity(&mut self, divisor: i32) -> i32;
    /// `func_80090128`: whether the main player is in play.
    fn main_player_present(&mut self) -> bool;
    /// `func_8008FE68`: where the main player is.
    fn player_position(&mut self) -> Vec3;
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800904C8`: sends an interrupt to the main player.
    fn main_player_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7B9C`: sends an interrupt to a player.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7D90`: sends an interrupt with a point and the first word.
    fn send_interrupt_at_with_word(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        point: &Vec3,
        word: i32,
    ) -> InterruptReply;
    /// `func_8010CB0C`: whether the main player is inside the upright cylinder around a centre.
    fn player_within_cylinder(&mut self, centre: &Vec3, radius: i32, top: i32, bottom: i32)
    -> bool;
    /// `func_8010CD28`: the yaw from the actor to the player.
    fn yaw_to_player(&mut self, actor: ActorIndex) -> f32;
    /// `func_800F6C5C`: whether the player stands firm.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6478`: whether the actors may notice the player.
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6438`: whether the slot holds a player in play.
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5410`: the player's transformation.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F64A4`: whether the player's transformation is in the set.
    fn has_transformation_in(&mut self, player: PlayerSlot, set: TransformationMask) -> bool;
    /// `func_800F6DA0`: whether the player is in the class 12.
    fn in_class_12(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6E40`: whether the player is in the class 13.
    fn in_class_13(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6590`: whether the player is in the class 0xA.
    fn in_class_a(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7018`: whether the player is in the class 8.
    fn in_class_8(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6AA4`: whether the player is in a climb state.
    fn in_climb_state(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6720`: whether the player is in the first-person family.
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F69E8`: whether the player stands firm on the water's floor.
    fn stable_on_water_floor(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6968`: whether the player is high above the water.
    fn high_above_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7058`: the shoes the player wears.
    fn shoes_worn(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F56AC`: the kind of surface under the player.
    fn medium_of(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F55D0`: whether the player stands on a marker.
    fn standing_on(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5D70`: the player's velocity.
    fn velocity_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F586C`: the two points of the player's world bounds.
    fn bounds_points_of(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `func_800F8418`: makes the player's next move lead to a point.
    fn move_to(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F7700`: pushes the player from a point; whether the state accepted it.
    fn push_from_point(&mut self, player: PlayerSlot, kind: i32, point: &Vec3) -> bool;
    /// `func_800F7814`: throws the player away from a point.
    fn throw_from(&mut self, player: PlayerSlot, point: &Vec3);
    /// `func_800F7E3C`: asks the player's state for a hurt sound.
    fn request_hurt_sound(&mut self, player: PlayerSlot, sound: i32);
    /// `func_800F798C`: hits the player from a side; whether the state accepted it.
    fn hit(&mut self, player: PlayerSlot, kind: i32, side: i32) -> bool;
    /// `func_800F4F34`: pushes the player out of a sphere.
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool;
    /// `func_800F7620`: the player's motor: rumble from a strength to another over a time.
    fn rumble(&mut self, player: PlayerSlot, start: f32, end: f32, duration: f32);
    /// `func_800C696C`: the floor height between two heights above a position, where there is one.
    fn floor_height_between(
        &mut self,
        position: &Vec3,
        above: f32,
        below: f32,
        skip: SurfaceFlags,
    ) -> Option<f32>;
    /// `_chhotwaterpoolbits_entrypoint_5`: the steam burst of a hot pool.
    fn steam_burst(&mut self, actor: ActorIndex, scale: f32);
    /// `func_800C4AF0`: plays a sound script at a position.
    fn play_script(&mut self, position: &Vec3, script: &[i16; 8]);
    /// `func_800FEC60`: adds a duck of the music.
    fn add_duck(&mut self, category: u32);
    /// `func_800FECB8`: removes a duck of the music.
    fn remove_duck(&mut self, category: u32);
    /// `func_800FEC1C`: sets the factor the scaled duck applies.
    fn set_duck_scale(&mut self, scale: f32);
    /// `func_800FCCD4`: whether a track is playing.
    fn is_track_playing(&mut self, track: i32) -> bool;
    /// `func_800FC6B0`: starts a track if a slot is free.
    fn start_track_if_free(&mut self, track: i32);
    /// `func_800FCAE0`: fades a track to a volume over milliseconds.
    fn fade_track(&mut self, track: i32, volume: i32, millis: i32);
    /// `func_800FCA90`: stops the track once its volume is zero.
    fn stop_track_at_zero(&mut self, track: i32);
}

/// What the zone's functions need of the world.
pub trait ControlZoneBounds: ActorWorld + ControlZoneServices + ControlZoneData {}

impl<W> ControlZoneBounds for W where W: ActorWorld + ControlZoneServices + ControlZoneData {}

/// The zone's block of an actor.
fn local_of<W: ControlZoneBounds>(world: &W, actor: ActorIndex) -> ZoneLocal {
    ZoneLocal::of(world.actors().get(actor))
}

/// Stores the zone's block.
fn set_local<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex, local: &ZoneLocal) {
    local.store(world.actors_mut().get_mut(actor));
}

/// The zone's mode: the actor's state.
fn mode_of<W: ControlZoneBounds>(world: &W, actor: ActorIndex) -> ZoneMode {
    ZoneMode(world.actors().get(actor).territory.kind_state() as i32)
}

/// The radius of the cube and the sphere: the placement value of the behaviour word (bits 15 to 7).
fn radius_of<W: ControlZoneBounds>(world: &W, actor: ActorIndex) -> f32 {
    ((world.actors().get(actor).behaviour.0 >> 7) & 0x1FF) as f32
}

/// F1. The zone's descriptor: the update, the remove hook and the first update (the descriptor's other
/// hooks are the framework's).
#[doc(alias = "chbanjoctrl_entrypoint_0")]
#[doc(alias = "_chbanjoctrl_entrypoint_0")]
pub fn zone_kind<W: ControlZoneBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ZONE_ACTOR,
        update: Some(zone_update::<W>),
        on_remove: Some(zone_removed::<W>),
        first_update: Some(zone_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The first update: the state starts from the spawn's yaw (R1); in mode 3 the zone's x and z are zeroed
/// and the splash flag is cleared in Chilli Billi and set elsewhere; then the mode's set-up.
///
/// # Panics
///
/// If the yaw does not fit an `int`.
#[doc(alias = "func_8080000C_chbanjoctrl")]
pub fn zone_first_update<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let mode = truncate_to_i32(world.actors().get(actor).rotation.y);
    if mode == ZoneMode::HOT_WATER.0 {
        let this = world.actors_mut().get_mut(actor);
        this.position.x = 0.0;
        this.position.z = 0.0;
        let in_chilli_billi = world.current_map() == HP_CHILLI_BILLI;
        let flags = &mut world.actors_mut().get_mut(actor).lifecycle.0;
        if in_chilli_billi {
            *flags &= !FLAG_20;
        } else {
            *flags |= FLAG_20;
        }
    }
    world.start_state(actor, mode);
    enter_mode(world, actor);
}

/// F3. The mode's set-up: the territory group of the word is cleared; mode 2 takes the territory at its position,
/// modes 4 and 5 start their cooldown with the rule of the mode.
#[doc(alias = "func_80800098_chbanjoctrl")]
pub fn enter_mode<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).territory.0 &= !TERRITORY_GROUP_BITS;
    match mode_of(world, actor) {
        ZoneMode::KILL_PLANE => world.assign_territory_here(actor),
        ZoneMode::HOT_FLOOR => {
            start_cooldown(world, actor, COOLDOWN, CooldownRule::HotWaterFloor);
        }
        ZoneMode::HIGH_ABOVE_WATER => {
            start_cooldown(world, actor, COOLDOWN, CooldownRule::HighAboveWater);
        }
        _ => {}
    }
}

/// F4. The remove hook: the music mode ends its music.
#[doc(alias = "func_8080012C_chbanjoctrl")]
pub fn zone_removed<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    if mode_of(world, actor) == ZoneMode::MUSIC {
        end_music_on_remove(world, actor);
    }
}

/// F5. The update: with the main player in play its position is copied into the block, then the mode acts.
#[doc(alias = "func_80800160_chbanjoctrl")]
pub fn zone_update<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    if !world.main_player_present() {
        return;
    }
    let position = world.player_position();
    let mut local = local_of(world, actor);
    local.player_position = position;
    set_local(world, actor, &local);
    match mode_of(world, actor) {
        ZoneMode::KILL_PLANE => kill_plane(world, actor),
        ZoneMode::HOT_WATER => hot_water_launch(world, actor),
        ZoneMode::HOT_FLOOR | ZoneMode::HIGH_ABOVE_WATER => cooldown_step(world, actor),
        ZoneMode::BOX => bounded(world, actor),
        ZoneMode::CUBE_THROW => cube_throw(world, actor),
        ZoneMode::CEILING => ceiling(world, actor),
        ZoneMode::SINK => sink(world, actor),
        ZoneMode::LEDGE_LAUNCH => ledge_launch(world, actor),
        ZoneMode::MUSIC => music_by_height(world, actor),
        ZoneMode::SPHERE_PUSH => sphere_push(world, actor),
        _ => {}
    }
}

/// F6. Mode 2: in the zone and below its height the player is voided out.
#[doc(alias = "func_8080025C_chbanjoctrl")]
pub fn kill_plane<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    if in_zone(world, actor)
        && local_of(world, actor).player_position.y < world.actors().get(actor).position.y
    {
        world.main_player_interrupt(KILL_INTERRUPT);
    }
}

/// F7. Whether an angle is clear of the eight directions: at least 6 degrees from each of 0, 90, 180 and 270 and
/// at least 7 from each of 45, 135, 225 and 315 (strictly).
#[doc(alias = "func_808002A4_chbanjoctrl")]
pub fn angle_is_clear(angle: f32) -> bool {
    let near = |centre: i32, width: f32| angle_difference_magnitude(centre as f32, angle) < width;
    !(0..360).step_by(90).any(|degrees| near(degrees, 6.0))
        && !(45..405).step_by(90).any(|degrees| near(degrees, 7.0))
}

/// F8. The nearest clear angle to `angle`: tries `angle + 1`, `angle - 1`, `angle + 3`, `angle - 3`, and so on.
/// Does not return for a NaN angle, as the original does not.
#[doc(alias = "func_80800360_chbanjoctrl")]
pub fn nearest_clear_angle(angle: f32) -> f32 {
    let mut step = 1.0f32;
    loop {
        let above = angle + step;
        if angle_is_clear(above) {
            return above;
        }
        let below = angle - step;
        if angle_is_clear(below) {
            return below;
        }
        step += 2.0;
    }
}

/// F9. Mode 3: with the player in the pool's cylinder, standing firm and noticeable, below the zone's height, it
/// is launched out along the nearest clear angle; where it accepts, the splash (outside Chilli Billi) or the
/// pool's steam.
#[doc(alias = "func_808003F8_chbanjoctrl")]
pub fn hot_water_launch<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let height = world.actors().get(actor).position.y;
    if local_of(world, actor).player_position.y > height {
        return;
    }
    let centre = world.zone_tables().hot_water_centre;
    if !world.player_within_cylinder(&centre, 0xC1C, -140, -250) {
        return;
    }
    let player = world.main_player();
    if !(world.is_stable(player) && world.is_noticeable(player)) {
        return;
    }
    let yaw = world.yaw_to_player(actor);
    let angle = nearest_clear_angle(yaw);
    // R2: the original's target has two floats and the direction's third lands beside it; the interrupt reads
    // all three.
    let mut target = Vec3::default();
    set_xz_direction_keep_y(&mut target, angle, LAUNCH_LENGTH);
    target.y = 0.0;
    let player = world.main_player();
    if world.send_interrupt_at_with_word(player, LAUNCH_INTERRUPT, &target, 1)
        == InterruptReply::ACCEPTED
    {
        if world.actors().get(actor).lifecycle.0 & FLAG_20 != 0 {
            splash(world, actor);
        } else {
            world.steam_burst(actor, 1.0);
        }
    }
}

/// F10. The effect of mode 4: the player is sunk (interrupt 0x51); where it accepts, the pool's steam.
#[doc(alias = "_chbanjoctrl_entrypoint_1")]
#[doc(alias = "chbanjoctrl_entrypoint_1")]
pub fn hot_water_floor_effect<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let player = world.main_player();
    if world.send_interrupt(player, SINK_INTERRUPT) == InterruptReply::ACCEPTED {
        world.steam_burst(actor, 1.0);
        return true;
    }
    false
}

/// F11. The splash: the sound script of the player's transformation at the zone's position, then the motor's
/// rumble.
#[doc(alias = "func_80800544_chbanjoctrl")]
pub fn splash<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let sound = match world.transformation_of(player) {
        TransformationId::KAZOOIE => SplashSound::Kazooie,
        TransformationId::MUMBO => SplashSound::Mumbo,
        _ => SplashSound::Other,
    };
    let script = world.zone_tables().scripts[sound as usize];
    let position = world.actors().get(actor).position;
    world.play_script(&position, &script);
    let player = world.main_player();
    world.rumble(player, 1.0, 0.5, 0.4);
}

/// F12. The effect of mode 5: the player is hit (kind 0xD, side 3); where it accepts, the splash.
#[doc(alias = "_chbanjoctrl_entrypoint_2")]
#[doc(alias = "chbanjoctrl_entrypoint_2")]
pub fn high_above_water_effect<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let player = world.main_player();
    if world.hit(player, 0xD, 3) {
        splash(world, actor);
        return true;
    }
    false
}

/// Runs a rule's effect.
fn run_effect<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex, rule: CooldownRule) -> bool {
    match rule {
        CooldownRule::HotWaterFloor => hot_water_floor_effect(world, actor),
        CooldownRule::HighAboveWater => high_above_water_effect(world, actor),
    }
}

/// F13. Moves the cooldown machine to a phase; entering phase 2 runs the rule's effect, and where it acted the
/// timer is set to the cooldown.
///
/// # Panics
///
/// G1: if entering phase 2 and the zone has no rule (the original calls a null pointer).
#[doc(alias = "func_80800638_chbanjoctrl")]
pub fn set_phase<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex, phase: u8) {
    if phase == PHASE_COOLING {
        let rule = local_of(world, actor)
            .rule
            .expect("a cooldown zone without a rule");
        if run_effect(world, actor, rule) {
            let mut local = local_of(world, actor);
            local.timer = local.cooldown;
            set_local(world, actor, &local);
        }
    }
    let mut local = local_of(world, actor);
    local.phase = phase;
    set_local(world, actor, &local);
}

/// F14. Starts a zone's cooldown machine: its rule, phase 1, the cooldown and a timer of 0.
#[doc(alias = "func_80800684_chbanjoctrl")]
pub fn start_cooldown<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    cooldown: f32,
    rule: CooldownRule,
) {
    let this = world.actors_mut().get_mut(actor);
    let mut local = ZoneLocal::of(this);
    local.rule = Some(rule);
    local.phase = PHASE_WAITING;
    local.cooldown = cooldown;
    local.timer = 0.0;
    local.store(this);
}

/// F15. Whether the cooldown's condition holds: the player is in neither of the classes 12 and 13, is not a van,
/// and the rule's test passes.
///
/// # Panics
///
/// G1: without a rule (the original calls a null pointer).
#[doc(alias = "func_808006A8_chbanjoctrl")]
pub fn cooldown_condition<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let player = world.main_player();
    let rule = local_of(world, actor)
        .rule
        .expect("a cooldown zone without a rule");
    !world.in_class_12(player)
        && !world.in_class_13(player)
        && !world.has_transformation_in(player, VAN)
        && match rule {
            CooldownRule::HotWaterFloor => world.stable_on_water_floor(player),
            CooldownRule::HighAboveWater => world.high_above_water(player),
        }
}

/// F16. Modes 4 and 5: phase 1 waits for the condition; phase 2 counts the timer down and at exactly 0.0 tests
/// the condition again (phase 2 again, else phase 1).
#[doc(alias = "func_80800728_chbanjoctrl")]
pub fn cooldown_step<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    match local_of(world, actor).phase {
        PHASE_WAITING => {
            if cooldown_condition(world, actor) {
                set_phase(world, actor, PHASE_COOLING);
            }
        }
        PHASE_COOLING => {
            let time = *world.frame_time();
            let mut local = local_of(world, actor);
            time.step_timer(&mut local.timer);
            let expired = local.timer == 0.0;
            set_local(world, actor, &local);
            if expired {
                if cooldown_condition(world, actor) {
                    set_phase(world, actor, PHASE_COOLING);
                } else {
                    set_phase(world, actor, PHASE_WAITING);
                }
            }
        }
        _ => {}
    }
}

/// F17. Whether the player's position is in the zone's territory; a zone without a territory group holds
/// everything.
#[doc(alias = "func_808007D8_chbanjoctrl")]
pub fn in_zone<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let territory = world.actors().get(actor).territory;
    if !territory.has_territory() {
        return true;
    }
    let position = local_of(world, actor).player_position;
    world.territory_volume_at(&position, territory.territory_group(), 0) != -1
}

/// F18. The box's floor guard: a falling player (velocity y not above 0) at most 200 above the zone's height is
/// voided out below the height (the kill plane), and told 0x18 in the first-person family above it.
#[doc(alias = "func_80800824_chbanjoctrl")]
pub fn floor_guard<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let velocity = world.velocity_of(player);
    if velocity.y > 0.0 {
        return;
    }
    let limit = world.actors().get(actor).position.y;
    let height = local_of(world, actor).player_position.y;
    if height > limit + GUARD_BAND {
        return;
    }
    if height <= limit {
        kill_plane(world, actor);
        return;
    }
    if world.in_first_person_family(player) {
        let main = world.main_player();
        world.send_interrupt(main, GUARD_INTERRUPT);
    }
}

/// F19. A vector moved by `dx` and `dz` on x and z (O6: the original adds in place; the result is returned).
#[doc(alias = "func_808008D8_chbanjoctrl")]
pub fn add_xz(vector: Vec3, dx: f32, dz: f32) -> Vec3 {
    Vec3::new(vector.x + dx, vector.y, vector.z + dz)
}

/// F20. Mode 6: the player's position is kept inside the map's bounds (x and z inset by 1200 on both sides, y at
/// the top only); a push away from the side it was beyond makes the first-person family be pushed from a point
/// behind it; a moved position leads the player's next move.
#[doc(alias = "func_8080091C_chbanjoctrl")]
pub fn keep_in_bounds<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let mut moved = false;
    let mut push = Vec3::default();
    let main = world.main_player();
    let (mut lower, mut upper) = world.bounds_points_of(main);
    lower.x += BOX_INSET;
    upper.x -= BOX_INSET;
    upper.y -= BOX_INSET;
    lower.z += BOX_INSET;
    upper.z -= BOX_INSET;
    let mut local = local_of(world, actor);
    let position = &mut local.player_position;
    if upper.y < position.y {
        position.y = upper.y;
        moved = true;
    }
    if position.x < lower.x {
        position.x = lower.x;
        push = add_xz(push, 1.0, 0.0);
    } else if upper.x < position.x {
        position.x = upper.x;
        push = add_xz(push, -1.0, 0.0);
    }
    if position.z < lower.z {
        position.z = lower.z;
        push = add_xz(push, 0.0, 1.0);
    } else if upper.z < position.z {
        position.z = upper.z;
        push = add_xz(push, 0.0, -1.0);
    }
    let position = *position;
    set_local(world, actor, &local);
    if is_nonzero(&push) {
        moved = true;
        if world.in_first_person_family(player) {
            set_length(&mut push, BOX_PUSH);
            let mut from = Vec3::default();
            subtract(&mut from, &position, &push);
            world.push_from_point(player, BOX_PUSH_KIND, &from);
        }
    }
    if moved {
        world.move_to(player, &position);
    }
}

/// F21. Mode 6: the floor guard, then the box.
#[doc(alias = "func_80800ADC_chbanjoctrl")]
pub fn bounded<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    floor_guard(world, actor, player);
    keep_in_bounds(world, actor, player);
}

/// F22. Mode 7: a player other than Banjo-Kazooie inside the cube (its radius from the behaviour word; the top
/// 100 short) is told a hurt sound and thrown from a point at the cube's top, shifted to the nearer of the two
/// sides on the axis with the smaller distance.
#[doc(alias = "func_80800B18_chbanjoctrl")]
pub fn cube_throw<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let radius = radius_of(world, actor);
    let player = world.main_player();
    if world.transformation_of(player) == TransformationId::BANJO_KAZOOIE {
        return;
    }
    let inside = local_of(world, actor).player_position;
    let centre = world.actors().get(actor).position;
    if inside.x < centre.x - radius
        || centre.x + radius <= inside.x
        || inside.y < centre.y - radius
        || centre.y + radius - CUBE_MARGIN <= inside.y
        || inside.z < centre.z - radius
        || centre.z + radius <= inside.z
    {
        return;
    }
    world.request_hurt_sound(player, 0);
    let mut target = Vec3::new(inside.x, centre.y + radius, inside.z);
    let mut dx = centre.x + radius - target.x;
    if radius < dx {
        dx -= radius + radius;
    }
    let mut dz = centre.z + radius - target.z;
    if radius < dz {
        dz -= radius + radius;
    }
    if abs_f32(dx) < abs_f32(dz) {
        target.x += dx;
    } else {
        target.z += dz;
    }
    world.throw_from(player, &target);
}

/// F23. Mode 8: a player above the zone's height is put on it.
#[doc(alias = "func_80800D04_chbanjoctrl")]
pub fn ceiling<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let limit = world.actors().get(actor).position.y;
    let mut local = local_of(world, actor);
    if limit < local.player_position.y {
        local.player_position.y = limit;
        set_local(world, actor, &local);
        let player = world.main_player();
        world.move_to(player, &local.player_position);
    }
}

/// F24. Mode 9: every 3 seconds a player on the surface kind 0x19, outside the class 12 and standing firm is told
/// 0x51; where it accepts, the timer restarts.
#[doc(alias = "func_80800D50_chbanjoctrl")]
pub fn sink<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    let mut timer = world.actors().get(actor).timer;
    let expired = time.step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    if !expired {
        return;
    }
    let player = world.main_player();
    if world.medium_of(player) != SINK_MEDIUM {
        return;
    }
    let player = world.main_player();
    if world.in_class_12(player) {
        return;
    }
    let player = world.main_player();
    if !world.is_stable(player) {
        return;
    }
    let player = world.main_player();
    if world.send_interrupt(player, SINK_INTERRUPT) == InterruptReply::ACCEPTED {
        world.actors_mut().get_mut(actor).timer = SINK_TIMER;
    }
}

/// Whether the ledge launch is out of the question for the player (the original's tests in its order).
fn ledge_busy<W: ControlZoneBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.shoes_worn(player) == 2
        || world.in_class_a(player)
        || world.in_class_8(player)
        || world.in_class_12(player)
        || world.in_class_13(player)
        || world.medium_of(player) != LEDGE_MEDIUM
        || world.in_climb_state(player)
        || world.standing_on(player)
        || !world.is_noticeable(player)
        || !world.is_present(player)
        || !world.is_stable(player)
}

/// F25. Mode 10: every fourth frame a free-standing player is launched (0x52) to the middle of the ground span
/// found on the line from the fixed point through it: the first and the last of six distances 3200 to 3700 at
/// whose end a floor within 100 of the line's height −3000 lies strictly between −3020 and −2980 (both 0 where
/// none does).
#[doc(alias = "func_80800DF8_chbanjoctrl")]
pub fn ledge_launch<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    if world.frame_parity(4) == 0 {
        return;
    }
    let player = world.main_player();
    if ledge_busy(world, player) {
        return;
    }
    let origin = world.zone_tables().ledge_origin;
    let inside = local_of(world, actor).player_position;
    let yaw = yaw_between_points(&origin, &inside);
    let (mut near, mut far) = (0.0f32, 0.0f32);
    for offset in (0..LEDGE_END).step_by(LEDGE_STEP as usize) {
        let distance = offset as f32 + LEDGE_FIRST;
        let mut point = Vec3::default();
        set_xz_direction(&mut point, yaw, distance);
        point.y = LEDGE_LINE;
        if let Some(height) = world.floor_height_between(&point, 100.0, -100.0, SurfaceFlags(0))
            && LEDGE_LINE - LEDGE_WINDOW < height
            && height < LEDGE_LINE + LEDGE_WINDOW
        {
            far = distance;
            if near == 0.0 {
                near = distance;
            }
        }
    }
    let mut target = Vec3::default();
    set_xz_direction(&mut target, yaw, (near + far) * 0.5);
    target.y = LEDGE_LINE;
    let player = world.main_player();
    world.send_interrupt_at_with_word(player, LAUNCH_INTERRUPT, &target, 1);
}

/// F26. Ends the music effect: where the zone's flag is set, the duck is removed, the track faded out and stopped
/// at zero, and the flag cleared.
#[doc(alias = "func_8080102C_chbanjoctrl")]
pub fn end_music<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.0 & FLAG_20 != 0 {
        world.remove_duck(DUCK);
        world.fade_track(TRACK, 0, FADE_OUT_MILLIS);
        world.stop_track_at_zero(TRACK);
        world.actors_mut().get_mut(actor).lifecycle.0 &= !FLAG_20;
    }
}

/// F27. Mode 12: a player in the first-person family is pushed out of the sphere (the radius from the behaviour
/// word) around the zone.
#[doc(alias = "func_80801088_chbanjoctrl")]
pub fn sphere_push<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    if world.in_first_person_family(player) {
        let centre = world.actors().get(actor).position;
        let radius = radius_of(world, actor);
        world.push_out_of_sphere(player, &centre, 0.0, radius);
    }
}

/// F28. Mode 11: with the player above the zone the duck is added once (the flag), its scale follows the height
/// (1 at the zone, 0 at 2000 above) and the track plays at `(1 - scale) * 20000`; otherwise the music ends.
///
/// # Panics
///
/// If the volume does not fit an `int` (the console stops at the conversion; the scale is in 0 to 1 here).
#[doc(alias = "func_808010FC_chbanjoctrl")]
pub fn music_by_height<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.player_position();
    let height = world.actors().get(actor).position.y;
    if height < player.y {
        if world.actors().get(actor).lifecycle.0 & FLAG_20 == 0 {
            world.add_duck(DUCK);
            world.actors_mut().get_mut(actor).lifecycle.0 |= FLAG_20;
        }
        let blend = remap_clamped(player.y - height, 0.0, MUSIC_RANGE, 1.0, 0.0);
        world.set_duck_scale(blend);
        if !world.is_track_playing(TRACK) {
            world.start_track_if_free(TRACK);
        }
        let volume = truncate_to_i32((1.0 - blend) * TRACK_VOLUME);
        world.fade_track(TRACK, volume, FADE_MILLIS);
    } else {
        end_music(world, actor);
    }
}

/// F29. The remove hook's music end.
#[doc(alias = "func_808011F4_chbanjoctrl")]
pub fn end_music_on_remove<W: ControlZoneBounds>(world: &mut W, actor: ActorIndex) {
    end_music(world, actor);
}

#[cfg(test)]
mod tests;
