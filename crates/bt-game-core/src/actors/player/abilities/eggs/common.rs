//! What every egg shares: the sprite, the homing, the flags, and the library functions the egg
//! kinds call (`overlays/su/egg.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/eggs.md` fills it in. Step K0-F declares the
//! egg types of the plan's §4 ([`EggState`] and what it holds), the world's views of an egg
//! actor ([`KindStates`], [`EggServices`], [`EggActorBounds`]) and ports the level-0 functions:
//! [`set_sprite_speed`] (`suegg_entrypoint_1`), [`start_sprite`] (`func_8080000C_suegg`),
//! [`advance_sprite`] (`func_80800064_suegg`), [`near_collect_point`] (`suegg_entrypoint_12`),
//! [`expired`] (`suegg_entrypoint_14`), [`on_remove_end`] (`suegg_entrypoint_15`),
//! [`previous_position`] (`suegg_entrypoint_18`), [`velocity`] (`suegg_entrypoint_20`),
//! [`attach_light`] (`suegg_entrypoint_21`), [`follow_light`] (`suegg_entrypoint_22`) and
//! [`bounce_sound`] (`suegg_entrypoint_23`).
//!
//! Which original global became which field: the egg's data block 0 (0x4C bytes) is
//! [`EggState`]; the local block at +0x18 is 4b's [`Motion`]; the actor header's +0x3C and +0x54
//! are `Actor::partner` and `Actor::target_yaw` (the terminal fall speed).
//!
//! Equivalence decisions:
//! - The kinds' state lives in the world, behind [`KindStates`]; how the world keeps an actor's
//!   local bytes as typed state is open (4a's Q-4a-3).
//! - The original reaches the frame time, the player sense and the prop records through their
//!   own functions; the port reads them from the world's framework state.
//! - `suegg_entrypoint_15` is empty; the plan drops it (its one caller is the removal's end), the
//!   port keeps it as a no-op so that the original has a counterpart.
//! - The plan's private functions (`start_sprite`, `advance_sprite`) are public here: the oracle
//!   adapter lives in another crate.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, EngineWorld, MusicWorld};
use crate::actors::player::{EggKind, PlayerSlot, PlayersState};
use crate::session::SessionWorld;
use crate::subsystems::physics::steps::Motion;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::fmod;
use bt_core::math::vec3::{Vec3, subtract};
use bt_render::lighting::light_list::LightId;

/// T1. Data block 0 of every egg kind (0x4C bytes). The kinds of U5 use the same type (their own
/// bits in `flags`, the trail timer, the clockwork's history).
#[derive(Clone, Debug, PartialEq)]
pub struct EggState {
    pub sprite: EggSprite,
    /// +0x0C \[O1: literals 0 and 1\].
    pub contact: bool,
    pub bounce_timer: u8,
    /// +0x0E \[O1 not proved: `set_bounces` stores its argument; tested `== 0`\].
    pub bounces: u8,
    /// +0x0F \[O1 not proved: `set_moving` stores its argument; tested `== 1`\].
    pub moving: u8,
    /// +0x14 (4d T22, embedded; +0x24 is unused). +0x10 is written every step and read nowhere
    /// (O10): not kept.
    pub homing: Homing,
    /// +0x28: the trail's timer (U5's trails).
    pub trail_timer: f32,
    /// +0x2C: the clockwork egg's handle block, an owned block of three points (U5; bt-core's
    /// memory rule: a handle becomes an owned block).
    pub clockwork_history: Option<Box<[Vec3; 3]>>,
    pub age: f32,
    /// +0x34: the surface word of the last hit.
    pub surface: i32,
    pub homing_mode: HomingMode,
    pub flags: EggFlags,
    /// +0x3A (a halfword) \[O5: a player slot from the launches\].
    pub owner: PlayerSlot,
    /// +0x3C \[O4\].
    pub light: Option<LightId>,
    /// +0x40: where the light was put last.
    pub light_last_position: Vec3,
}

impl Default for EggState {
    fn default() -> Self {
        EggState {
            sprite: EggSprite::default(),
            contact: false,
            bounce_timer: 0,
            bounces: 0,
            moving: 0,
            homing: Homing::default(),
            trail_timer: 0.0,
            clockwork_history: None,
            age: 0.0,
            surface: 0,
            homing_mode: HomingMode::Off,
            flags: EggFlags::default(),
            owner: PlayerSlot(0),
            light: None,
            light_last_position: Vec3::ZERO,
        }
    }
}

/// +0x00 (0x0C bytes): the egg's sprite clock.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EggSprite {
    /// +0x00: how fast the clock runs.
    pub speed: f32,
    /// +0x04: the clock, in frames.
    pub time: f32,
    /// +0x08: the sprite's frame count.
    pub frames: i32,
}

/// 4d T22. A projectile's homing (0x10 bytes), embedded in [`EggState`] at +0x14.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Homing {
    pub searcher: u8,
    pub target_player: u8,
    pub tracked_kind: i16,
    pub turn_rate: f32,
    pub track_actor: u8,
    pub track_player: u8,
    pub turn_mode: u8,
    pub link: Option<MarkerId>,
}

/// +0x38 \[O2: every writer stores a literal\]. The value 0 (a block before the spawn wrote it)
/// is not drawable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HomingMode {
    Off = 1,
    Starting = 2,
    On = 3,
}

/// +0x39 \[O3\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EggFlags(pub u8);

impl EggFlags {
    /// Hit or done (the kinds' `done`, `expired` and `hit` are one bit).
    pub const FINISHED: Self = Self(0x80);
    /// Removed without the burst.
    pub const QUIET: Self = Self(0x40);
    /// The light is freed on removal, not handed to the fader.
    pub const DROP_LIGHT: Self = Self(0x20);
    /// The normal egg's trail follows the velocity (U5).
    pub const VELOCITY_TRAIL: Self = Self(0x10);
    /// The clockwork egg is steered (U5).
    pub const CONTROLLABLE: Self = Self(0x08);
}

impl EggState {
    /// Marks the contact and starts the bounce timer, unless the timer runs
    /// (`func_80800108_sueggmove`).
    #[doc(alias = "func_80800108_sueggmove")]
    pub fn start_bounce(&mut self) {
        if self.bounce_timer == 0 {
            self.contact = true;
            self.bounce_timer = EggState::BOUNCE_TIME;
        }
    }

    /// The frames a bounce's contact flag lasts.
    pub const BOUNCE_TIME: u8 = 8;
}

/// A light's colour: the three words of a ROM record, handed to `bt_render` as they are.
pub type LightColour = [u32; 3];

/// The sounds the eggs play at a position (ROM content: the overlay's sound scripts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EggSound {
    /// The sound of a bounce (`D_80800E64_suegg`).
    Bounce,
    /// The sound of the egg's removal (`D_80800E54_suegg`).
    Removal,
}

/// The world's typed view of an egg actor's local data; how the world stores it is open (4a's
/// Q-4a-3).
pub trait KindStates {
    /// The egg's data block 0.
    fn egg_state(&self, actor: ActorIndex) -> &EggState;
    /// The egg's data block 0, to change.
    fn egg_state_mut(&mut self, actor: ActorIndex) -> &mut EggState;
    /// The egg's local block (4b's motion).
    fn motion(&self, actor: ActorIndex) -> &Motion;
    /// The egg's local block, to change.
    fn motion_mut(&mut self, actor: ActorIndex) -> &mut Motion;
}

/// What the egg functions ask of the lower crates and the camera, one method per original
/// callee (R-lower, form 2; step K0-F, D-4b-5).
pub trait EggServices {
    /// `func_800BF8E4` > 0: the map has lights.
    fn lights_in_map(&mut self) -> bool;
    /// `func_800C8A98`: a new point light.
    fn new_light(&mut self) -> LightId;
    /// `func_800C8CB8`: puts a light at a point.
    fn place_light(&mut self, light: LightId, position: &Vec3);
    /// `func_800C8E84`: colours a light.
    fn colour_light(&mut self, light: LightId, colour: &LightColour);
    /// `func_800C8E54`: sets a light's two radii.
    fn size_light(&mut self, light: LightId, inner: f32, outer: f32);
    /// `func_800E3E8C`: whether a sphere may be visible.
    fn sphere_visible(&mut self, centre: &Vec3, radius: f32) -> bool;
    /// `func_8010D930`: plays a sound of a pool at a position.
    fn play_pooled_sound(&mut self, pool: i32, territory: bool, position: &Vec3, sound: EggSound);
    /// `func_800EC3E8` and `func_800AF5A0`: the frame count of the sprite of a marker.
    fn sprite_frame_count(&mut self, marker: MarkerId) -> i32;
    /// `func_800A940C` and `func_800C5190`: the zoom of the pane of a player's view.
    fn pane_zoom_of(&mut self, player: PlayerSlot) -> f32;
}

/// What the egg library functions need of the world (plan g6/eggs §5; the plan's collision,
/// combat and player-state traits join with the functions that use them).
pub trait EggActorBounds:
    ActorWorld + KindStates + EngineWorld + SessionWorld + ProgressWorld + EggServices
{
}

impl<W> EggActorBounds for W where
    W: ActorWorld + KindStates + EngineWorld + SessionWorld + ProgressWorld + EggServices
{
}

/// The game flag whose clear state ends an egg's life early.
const EGG_LIFETIME_FLAG: GameFlag = GameFlag(0x662);

/// Sets how fast the sprite's clock runs (`suegg_entrypoint_1`).
#[doc(alias = "suegg_entrypoint_1")]
pub fn set_sprite_speed<W: EggActorBounds>(world: &mut W, actor: ActorIndex, speed: f32) {
    world.egg_state_mut(actor).sprite.speed = speed;
}

/// The marker of an egg actor; an actor of the framework always has one.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("eggs: the actor has no marker")
}

/// Starts the sprite's clock: time 0, the sprite's frame count, speed 1
/// (`func_8080000C_suegg`).
///
/// # Panics
/// With "eggs: the actor has no marker" for an actor without a marker.
#[doc(alias = "func_8080000C_suegg")]
pub fn start_sprite<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    world.egg_state_mut(actor).sprite.time = 0.0;
    let frames = world.sprite_frame_count(marker);
    let sprite = &mut world.egg_state_mut(actor).sprite;
    sprite.frames = frames;
    sprite.speed = 1.0;
}

/// Advances the sprite's clock by the frame's time and writes the frame into the marker's prop
/// record (`func_80800064_suegg`).
///
/// # Panics
/// With "egg sprite: no frames" when the sprite has no frames (the original divides by zero), and
/// with "eggs: the actor has no marker" or "eggs: the marker has no prop" where the original
/// reads through NULL.
#[doc(alias = "func_80800064_suegg")]
pub fn advance_sprite<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    let sprite = world.egg_state(actor).sprite;
    assert!(sprite.frames != 0, "egg sprite: no frames");
    let delta = world.frame_time().delta();
    let step = delta * sprite.speed + sprite.time;
    let time = fmod(step, sprite.frames as f32);
    world.egg_state_mut(actor).sprite.time = time;
    let frame = truncate_to_i32(time) % sprite.frames;
    let marker = marker_of(world, actor);
    let prop = world
        .markers()
        .get(marker)
        .prop
        .expect("eggs: the marker has no prop");
    world
        .framework_mut()
        .props
        .update_prop(prop, |prop| prop.flags.set_frame(frame as u16));
}

/// Whether the egg is close above the main player: outside multiplayer, at least 0.6 seconds
/// old, higher than the player, less than 100 above, and within 70 horizontally
/// (`suegg_entrypoint_12`).
#[must_use]
#[doc(alias = "suegg_entrypoint_12")]
pub fn near_collect_point<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> bool {
    if world.in_multiplayer() {
        return false;
    }
    if world.egg_state(actor).age < 0.6 {
        return false;
    }
    let centre = world.framework().player_sense.position();
    let position = world.actors().get(actor).position;
    let mut delta = Vec3::ZERO;
    subtract(&mut delta, &centre, &position);
    centre.y < position.y
        && position.y < centre.y + 100.0
        && delta.x * delta.x + delta.z * delta.z < 4900.0
}

/// Whether the egg has lived long enough: older than twice the zoom of its owner's pane (at most
/// 2), or the game flag clear (`suegg_entrypoint_14`).
#[must_use]
#[doc(alias = "suegg_entrypoint_14")]
pub fn expired<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let owner = world.egg_state(actor).owner;
    let mut limit = world.pane_zoom_of(owner);
    if limit > 2.0 {
        limit = 2.0;
    }
    world.egg_state(actor).age > limit + limit || !world.progress_flag(EGG_LIFETIME_FLAG)
}

/// Whether the egg has settled: older than 2.8 seconds and either in contact or older than 3.5
/// (`suegg_entrypoint_13`).
#[must_use]
#[doc(alias = "suegg_entrypoint_13")]
pub fn settled<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let age = world.egg_state(actor).age;
    age > 2.8 && (super::motion::contact(world, actor) || age > 3.5)
}

/// The end of an egg's removal; the original's function is empty (`suegg_entrypoint_15`).
#[doc(alias = "suegg_entrypoint_15")]
pub fn on_remove_end<W: EggActorBounds>(_world: &mut W, _actor: ActorIndex) {}

/// Where the egg was before its last step: the position less the last move
/// (`suegg_entrypoint_18`).
#[must_use]
#[doc(alias = "suegg_entrypoint_18")]
pub fn previous_position<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> Vec3 {
    let position = world.actors().get(actor).position;
    let mut previous = Vec3::ZERO;
    subtract(&mut previous, &position, &world.motion(actor).anchor);
    previous
}

/// The egg's velocity (`suegg_entrypoint_20`).
#[must_use]
#[doc(alias = "suegg_entrypoint_20")]
pub fn velocity<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> Vec3 {
    world.motion(actor).velocity
}

/// The light's two radii: inner and outer.
const LIGHT_RADII: (f32, f32) = (80.0, 450.0);
/// The distance within which the light follows the egg (and a sphere counts as visible).
const LIGHT_VISIBLE_RADIUS: f32 = 450.0;

/// Gives the egg a point light of the colour, where the egg is, if the map has lights
/// (`suegg_entrypoint_21`).
#[doc(alias = "suegg_entrypoint_21")]
pub fn attach_light<W: EggActorBounds>(world: &mut W, actor: ActorIndex, colour: &LightColour) {
    if world.lights_in_map() {
        let light = world.new_light();
        world.egg_state_mut(actor).light = Some(light);
        let position = world.actors().get(actor).position;
        world.place_light(light, &position);
        world.colour_light(light, colour);
        world.size_light(light, LIGHT_RADII.0, LIGHT_RADII.1);
        world.egg_state_mut(actor).light_last_position = position;
    }
}

/// Moves the egg's light to the egg while the egg or the light's last place may be seen
/// (`suegg_entrypoint_22`).
#[doc(alias = "suegg_entrypoint_22")]
pub fn follow_light<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    let state = world.egg_state(actor);
    let (light, last) = (state.light, state.light_last_position);
    let Some(light) = light else {
        return;
    };
    let position = world.actors().get(actor).position;
    if world.sphere_visible(&position, LIGHT_VISIBLE_RADIUS)
        || world.sphere_visible(&last, LIGHT_VISIBLE_RADIUS)
    {
        world.place_light(light, &position);
        world.egg_state_mut(actor).light_last_position = position;
    }
}

/// What an egg's removal asks of the light system (a trait of its own: the light services above
/// are implemented by more worlds than need the removal).
pub trait EggLightExit {
    /// `func_800C8B84`: frees a light at once.
    fn free_light(&mut self, light: LightId);
    /// `_chlightfader_entrypoint_1`: fades a light out to `strength` over `frames` frames; the
    /// fader's own light handle is not kept.
    fn fade_light(&mut self, light: LightId, strength: f32, frames: i32);
}

/// The fade of a released light: its strength and its frames.
const LIGHT_FADE: (f32, i32) = (1.0, 2);

/// Lets go of the egg's light: freed at once if the egg says so, else left where the egg is and
/// faded out; then the end of the removal (`suegg_entrypoint_2`).
#[doc(alias = "suegg_entrypoint_2")]
pub fn release_light<W: EggActorBounds + EggLightExit>(world: &mut W, actor: ActorIndex) {
    let state = world.egg_state(actor);
    let (light, flags) = (state.light, state.flags);
    if let Some(light) = light {
        if flags.0 & EggFlags::DROP_LIGHT.0 != 0 {
            world.free_light(light);
        } else {
            let position = world.actors().get(actor).position;
            world.place_light(light, &position);
            world.fade_light(light, LIGHT_FADE.0, LIGHT_FADE.1);
        }
        world.egg_state_mut(actor).light = None;
    }
    on_remove_end(world, actor);
}

/// What an egg's removal asks of the effects (`_fxegg_entrypoint_0`).
pub trait EggBurstWorld {
    /// Starts the burst of an egg kind at a point, at the actor's scale.
    fn spawn_egg_burst(&mut self, kind: EggKind, at: &Vec3, scale: f32);
}

/// What the egg's sparkle asks of the effects (`_fxsparkle_entrypoint_1`).
pub trait EggSparkleWorld {
    /// Starts the sparkle of a colour at a point.
    fn spawn_egg_sparkle(&mut self, at: &Vec3, colour: i32);
}

/// The sparkle of the kind's colour at a point, and the kind's jingle
/// (`sueggmisc_entrypoint_2`).
///
/// # Panics
/// As [`EggTypes::row`](super::types::EggTypes::row).
#[doc(alias = "sueggmisc_entrypoint_2")]
pub fn egg_sparkle<W: PlayersState + EggSparkleWorld + MusicWorld>(
    world: &mut W,
    at: &Vec3,
    kind: EggKind,
) {
    let colour = world.players().egg_types.sparkle_colour(kind);
    world.spawn_egg_sparkle(at, i32::from(colour));
    let jingle = world.players().egg_types.jingle(kind);
    world.start_track(i32::from(jingle));
}

/// The pool of the removal sound.
const REMOVAL_SOUND_POOL: i32 = 0;

/// Removes the egg: unless it is being deleted already, and unless it is quiet, its finished bit
/// is cleared, the removal sound plays and, with `explode`, the burst of its kind starts; then
/// the actor is marked for deletion (`suegg_entrypoint_4`; `suegg_entrypoint_3` is this with
/// `explode`).
#[doc(alias = "suegg_entrypoint_4")]
pub fn remove<W: EggActorBounds + EggBurstWorld + PlayersState>(
    world: &mut W,
    actor: ActorIndex,
    explode: bool,
) {
    if world.actors().get(actor).lifecycle.pending_delete() {
        return;
    }
    let flags = world.egg_state(actor).flags;
    if flags.0 & EggFlags::QUIET.0 == 0 {
        world.egg_state_mut(actor).flags = EggFlags(flags.0 & !EggFlags::FINISHED.0);
        let this = world.actors().get(actor);
        let (position, scale) = (this.position, this.scale);
        let (positional, id) = (this.territory.sounds_are_positional(), this.ids.actor_id());
        world.play_pooled_sound(REMOVAL_SOUND_POOL, positional, &position, EggSound::Removal);
        if explode {
            let kind = world.players().egg_types.kind_of_actor_id(i32::from(id.0));
            world.spawn_egg_burst(kind, &position, scale);
        }
    }
    world.framework_mut().mark_for_deletion(actor);
}

/// The pool of the bounce sound.
const BOUNCE_SOUND_POOL: i32 = 8;

/// Plays the bounce sound at the egg (`suegg_entrypoint_23`).
#[doc(alias = "suegg_entrypoint_23")]
pub fn bounce_sound<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.play_pooled_sound(BOUNCE_SOUND_POOL, false, &position, EggSound::Bounce);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;
    use crate::session::SessionWorld;
    use crate::subsystems::progress::GameFlag;

    /// One egg actor with its typed data and a frame time; no service answers.
    #[derive(Default)]
    pub(crate) struct World {
        pub(crate) framework: Framework,
        pub(crate) egg: EggState,
        pub(crate) motion: Motion,
        pub(crate) time: bt_core::time::FrameTime,
    }

    macro_rules! never_ref {
        ($($name:ident(&self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {$(
            fn $name(&self $(, $arg: $ty)*) -> $ret {
                $(let _ = $arg;)*
                unreachable!(concat!("the unit tests do not call ", stringify!($name)))
            }
        )*};
    }

    macro_rules! never {
        ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                $(let _ = $arg;)*
                unreachable!(concat!("the unit tests do not call ", stringify!($name)))
            }
        )*};
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("no kind is asked")
        }
    }

    impl EngineWorld for World {
        fn frame_time(&self) -> &bt_core::time::FrameTime {
            &self.time
        }
        never_ref! {
            actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting;
            frame_counter(&self) -> &bt_core::time::FrameCounter;
            animation_settings(&self) -> &bt_assets::anim::AnimationSettings;
            model_points(&self, handle: bt_render::model::settings::ModelPointsHandle) -> &bt_render::model::points::ModelPoints;
            input(&self) -> &bt_input::controller::InputState;
        }
        never! {
            actor_lighting_mut() -> &mut bt_render::model::actor_lighting::ActorLighting;
            rng_mut() -> &mut bt_core::math::rng::Rng;
            timed_calls_mut() -> &mut bt_core::time::TimedQueue<Self>;
            matrix_stack_mut() -> &mut bt_core::math::matrix_stack::MatrixStack;
            pose_cache_mut() -> &mut bt_render::animation::pose_cache::PoseCache;
            add_model_points(points: bt_render::model::points::ModelPoints) -> bt_render::model::settings::ModelPointsHandle;
            remove_model_points(handle: bt_render::model::settings::ModelPointsHandle) -> bt_render::model::points::ModelPoints;
            rumble_mut() -> &mut bt_input::controller::Rumble;
            frame_throttle_mut() -> &mut bt_core::time::FrameThrottle;
            frame_pacing_mut() -> &mut bt_core::time::FramePacing;
            age_pose_buffers();
            release_pose_buffers();
        }
    }

    impl SessionWorld for World {
        fn in_multiplayer(&mut self) -> bool {
            false
        }
        never! {
            in_special_sequence() -> bool;
            special_sequence() -> u8;
            in_story_mode() -> bool;
            in_replay_mode() -> bool;
            replay_entry_unlocked(entry: i32) -> bool;
            population_suppressed() -> bool;
            return_to_replay_menu();
            set_status_map(map: crate::world::manager::MapId);
            game_running() -> bool;
            end_special_sequence();
            game_sub_mode() -> i16;
            game_mode() -> i16;
            player_count() -> i32;
            set_game_mode(mode: i16, fade_in: i32);
            free_game();
            init_game(with_fixups: bool);
        }
    }

    impl ProgressWorld for World {
        never! {
            progress_flag(flag: GameFlag) -> bool;
            set_progress_flag(flag: GameFlag);
            clear_progress_flag(flag: GameFlag);
            replace_progress_flag(flag: GameFlag, on: bool) -> bool;
            update_play_time();
            store_progress_flag(flag: GameFlag, value: i32);
            progress_counter(first: GameFlag, bits: i32) -> i32;
            set_progress_counter(first: GameFlag, value: i32, bits: i32);
            increment_progress_counter(first: GameFlag, bits: i32) -> i32;
            count_progress_flags(first: GameFlag, count: i32) -> i32;
            ability_learned(ability: crate::actors::player::AbilityId) -> bool;
            ability_used(ability: crate::actors::player::AbilityId) -> bool;
            use_ability(ability: crate::actors::player::AbilityId);
            learn_ability_announced(ability: crate::actors::player::AbilityId, learned: i32);
            set_ability_learned(ability: crate::actors::player::AbilityId, learned: i32);
            set_ability_used(ability: crate::actors::player::AbilityId, used: i32);
            save_settings_if_changed() -> i32;
            widescreen_enabled() -> bool;
            abilities_hook();
            progress_word() -> i32;
            set_progress_word(word: i32);
            saved_flag(save: &[u8], flag: GameFlag) -> Option<bool>;
            saved_total_time(save: &[u8]) -> Option<i32>;
            saved_level_time(save: &[u8], level: crate::world::manager::LevelId) -> Option<i32>;
        }
    }

    impl KindStates for World {
        fn egg_state(&self, _: ActorIndex) -> &EggState {
            &self.egg
        }
        fn egg_state_mut(&mut self, _: ActorIndex) -> &mut EggState {
            &mut self.egg
        }
        fn motion(&self, _: ActorIndex) -> &Motion {
            &self.motion
        }
        fn motion_mut(&mut self, _: ActorIndex) -> &mut Motion {
            &mut self.motion
        }
    }

    impl EggServices for World {
        never! {
            lights_in_map() -> bool;
            new_light() -> LightId;
            place_light(light: LightId, position: &Vec3);
            colour_light(light: LightId, colour: &LightColour);
            size_light(light: LightId, inner: f32, outer: f32);
            sphere_visible(centre: &Vec3, radius: f32) -> bool;
            play_pooled_sound(pool: i32, territory: bool, position: &Vec3, sound: EggSound);
            sprite_frame_count(marker: MarkerId) -> i32;
            pane_zoom_of(player: PlayerSlot) -> f32;
        }
    }

    pub(crate) fn world_with_one_actor() -> World {
        let mut world = World::default();
        world.framework.actors = crate::actors::framework::array::Actors::from_actors(vec![
            crate::actors::framework::array::Actor::default(),
        ]);
        world
    }

    /// An egg `age` seconds old at (`x`, `y`, 0), with the player at the origin.
    fn collect_world(age: f32, x: f32, y: f32) -> World {
        let mut world = world_with_one_actor();
        world.egg.age = age;
        world.framework.actors.get_mut(ActorIndex(0)).position = Vec3::new(x, y, 0.0);
        world
    }

    #[test]
    fn the_collect_point_needs_an_egg_of_0_6_seconds() {
        let at = ActorIndex(0);
        assert!(!near_collect_point(&mut collect_world(0.59, 0.0, 50.0), at));
        // The bound is exclusive: exactly 0.6 is old enough; so is 0.65.
        assert!(near_collect_point(&mut collect_world(0.6, 0.0, 50.0), at));
        assert!(near_collect_point(&mut collect_world(0.65, 0.0, 50.0), at));
    }

    #[test]
    fn the_collect_point_is_a_cylinder_above_the_player() {
        let at = ActorIndex(0);
        assert!(near_collect_point(&mut collect_world(1.0, 0.0, 99.5), at));
        assert!(!near_collect_point(&mut collect_world(1.0, 0.0, 100.5), at));
        assert!(!near_collect_point(&mut collect_world(1.0, 0.0, 0.0), at));
        assert!(!near_collect_point(&mut collect_world(1.0, 0.0, -5.0), at));
        // 70 away is outside (4900 is exclusive), 69 is inside.
        assert!(!near_collect_point(&mut collect_world(1.0, 70.0, 50.0), at));
        assert!(near_collect_point(&mut collect_world(1.0, 69.0, 50.0), at));
    }

    #[test]
    fn set_sprite_speed_stores_the_speed() {
        let mut world = world_with_one_actor();
        set_sprite_speed(&mut world, ActorIndex(0), 30.0);
        assert_eq!(world.egg.sprite.speed, 30.0);
    }

    #[test]
    #[should_panic(expected = "egg sprite: no frames")]
    fn a_sprite_without_frames_panics() {
        let mut world = world_with_one_actor();
        world.egg.sprite.frames = 0;
        advance_sprite(&mut world, ActorIndex(0));
    }

    #[test]
    #[should_panic(expected = "eggs: the actor has no marker")]
    fn starting_the_sprite_of_an_actor_without_marker_panics() {
        let mut world = world_with_one_actor();
        start_sprite(&mut world, ActorIndex(0));
    }

    #[test]
    fn the_velocity_and_the_previous_position_come_from_the_local_block() {
        let mut world = world_with_one_actor();
        world.framework.actors.get_mut(ActorIndex(0)).position = Vec3::new(5.0, 6.0, 7.0);
        world.motion.anchor = Vec3::new(1.0, 2.0, 3.0);
        world.motion.velocity = Vec3::new(9.0, 8.0, 7.0);
        assert_eq!(
            previous_position(&mut world, ActorIndex(0)),
            Vec3::new(4.0, 4.0, 4.0)
        );
        assert_eq!(
            velocity(&mut world, ActorIndex(0)),
            Vec3::new(9.0, 8.0, 7.0)
        );
    }

    #[test]
    fn the_end_of_the_removal_changes_nothing() {
        let mut world = world_with_one_actor();
        let before = world.egg.clone();
        on_remove_end(&mut world, ActorIndex(0));
        assert_eq!(world.egg, before);
    }

    #[test]
    fn a_bounce_starts_once() {
        let mut egg = EggState::default();
        egg.start_bounce();
        assert!(egg.contact);
        assert_eq!(egg.bounce_timer, EggState::BOUNCE_TIME);
        egg.contact = false;
        egg.start_bounce();
        assert!(!egg.contact, "a running timer keeps the contact clear");
    }

    #[test]
    fn the_flags_are_distinct_bits() {
        let all = [
            EggFlags::FINISHED,
            EggFlags::QUIET,
            EggFlags::DROP_LIGHT,
            EggFlags::VELOCITY_TRAIL,
            EggFlags::CONTROLLABLE,
        ];
        let union = all.iter().fold(0, |bits, flag| bits | flag.0);
        assert_eq!(union.count_ones() as usize, all.len());
    }
}
