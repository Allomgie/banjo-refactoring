//! The fire torches (TU `ch/fire/gen.c`, overlay `chfiregen`, 34 functions): three families of
//! six kinds each, one family member per torch of the level.
//!
//! - The **torch** (actor ids 0x1AA to 0x1B4, even) burns for its variant minus 50 seconds once a
//!   fire egg has hit it, flickers, flares, smokes, plays its fire loop and morphs its flame. The
//!   progress flag of its number (0 to 5) says that it burns; the first lighting of the game
//!   starts a camera shot ([`FIRST_LIGHT_SEEN`]).
//! - The **light** (0x1AB to 0x1B5, odd) takes the nearest map light, saves its colour and fades it
//!   with the torch's flag.
//! - The **mesh glow** (0x2A7 to 0x2AC) fades two mesh groups of the map with the flag.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfiregen_entrypoint_0` to `_5` | [`torch_info`] |
//! | `chfiregen_entrypoint_6` to `_11` | [`light_info`] |
//! | `chfiregen_entrypoint_12` to `_17` | [`glow_info`] |
//! | `func_80800000_chfiregen` | [`torch_on_message`] |
//! | `func_808000EC_chfiregen` | [`torch_update`] |
//! | `func_80800824_chfiregen`, `func_80800890_chfiregen` | [`torch_of`], [`first_light_shot`] |
//! | `func_808008F4_chfiregen` | [`store_torch_flag`] |
//! | `func_80800978_chfiregen` | [`on_shot`] |
//! | `func_80800A78_chfiregen` | [`torch_first_update`] |
//! | `func_80800B4C_chfiregen` | [`emit_smoke`] |
//! | `func_80800C44_chfiregen`, `func_80800E54_chfiregen`, `func_80800EB8_chfiregen` | [`light_update`], [`light_on_remove`], [`light_first_update`] |
//! | `func_8080105C_chfiregen`, `func_808010B4_chfiregen` | [`glow_controller`] |
//! | `func_8080110C_chfiregen`, `func_808012F8_chfiregen`, `func_80801300_chfiregen` | [`glow_update`], [`glow_on_remove`], [`glow_first_update`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The descriptors.** The six descriptors of a family differ in the actor id only, and
//!   the ROM data fills that in ([`ActorInfo::with_data`]): one builder per family holds the
//!   hooks of the overlay, and the registry's entries ([`fire_torch_kinds`]) say where each
//!   kind's data lies. The generic hooks (draw, path step, spawn) are data of the build.
//! - **\[D\] The services.** One method per original callee that the oracle replaces by a stub
//!   ([`FireTorchServices`]; the point lights are [`LightServices`]).
//! - **\[A\]** The state number is written directly, six bits, without starting an animation.
//! - **\[A\]** The torch's roll update tests `target_pitch` against -1 and the torch only ever
//!   stores -1.0 there: the branch never runs; it is kept as the original has it.
//! - **\[A\]** For the glow ids 0x2A7, 0x2A8, 0x2A9 and 0x2AC the original passes an uninitialised
//!   stack word to the mesh-group lookup; the port stops ([`glow_controller`]).

use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, OverlayRef, local_mut};
use bt_audio::sfx::SourceId;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::mesh_fx::registry::MapEffectIndex;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The overlay `chfiregen`'s place in the overlay table.
const OVERLAY: OverlayRef = OverlayRef(404);

/// Where the descriptor of the first torch, light and glow lies in the overlay's data, and the
/// distance between two descriptors of a family.
const FIRST_TORCH_DATA: u32 = 0x15B4;
const FIRST_LIGHT_DATA: u32 = 0x17BC;
const FIRST_GLOW_DATA: u32 = 0x196C;
const DESCRIPTOR_SIZE: u32 = 0x48;

/// The actor ids of the six torches, lights and glows, in the order of the progress flags.
const TORCH_IDS: [u16; 6] = [0x1AA, 0x1AC, 0x1AE, 0x1B0, 0x1B2, 0x1B4];
const LIGHT_IDS: [u16; 6] = [0x1AB, 0x1AD, 0x1AF, 0x1B1, 0x1B3, 0x1B5];
const GLOW_IDS: [u16; 6] = [0x2A7, 0x2A8, 0x2A9, 0x2AA, 0x2AB, 0x2AC];

/// The marker kind of the fire egg: the only attacker that lights a torch.
const FIRE_EGG_MARKER: u32 = 0x26D;
/// The progress flag that says the first lighting has been seen (the shot has played).
pub const FIRST_LIGHT_SEEN: GameFlag = GameFlag(0x678);

/// The seconds a torch burns beyond its variant (the variant is the burn time plus this).
const BURN_TIME_OFFSET: i32 = 50;
/// How much longer a torch burns when it is lit again while its counter is below
/// [`RELIGHT_WINDOW`] frames.
const RELIGHT_BONUS: f32 = 1.5;
/// The frames after a lighting in which a second fire egg earns the bonus.
const RELIGHT_WINDOW: u32 = 40;
/// The jingle of a quick relight: music track and volume.
const RELIGHT_TRACK: i32 = 14;
const RELIGHT_VOLUME: i32 = 0x7FBC;

/// The hits that light a torch; the next one is a relight.
const HITS_TO_BURN: i32 = 2;

/// The torch's flicker: the range it moves in, and the flame frames it maps to.
const FLICKER_TOP: f32 = 0.3;
const FLAME_FRAMES: f32 = 4.49;

/// The keep-out cylinder every torch pushes eggs and players out of: height, floor, radius.
const KEEP_OUT_TOP: f32 = 80.0;
const KEEP_OUT_FLOOR: f32 = 0.0;
const KEEP_OUT_RADIUS: f32 = 75.0;

/// The loop's pitch: its range while the torch burns.
const LOOP_PITCH_MIN: f32 = 0.6;
const LOOP_PITCH_MAX: f32 = 1.0;

/// The first lighting's camera shot holds the player still while it plays.
const SHOT_FLAGS: PodFlags = PodFlags::FREEZE_PLAYER;

/// The bone of the torch's model that smoke rises from, and how far below it the emitter sits.
const SMOKE_BONE: i32 = 4;
const SMOKE_DROP: f32 = 100.0;
/// The two assets of the smoke, and the chance of the first.
const SMOKE_ASSET: u16 = 0x9DC;
const SMOKE_ASSET_DARK: u16 = 0x9CA;
const SMOKE_ASSET_CHANCE: f32 = 0.7;

/// The seconds the glow's fade takes.
const GLOW_FADE_SECONDS: f32 = 5.0;
/// The seconds between two steps of a light's or glow's fade.
const FADE_STEP_DELAY: f32 = 0.15;

/// A torch of the level, 0 to 5; its number is the progress flag that says it burns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Torch(pub u8);

impl Torch {
    /// The scratch flag (0 to 5) that says the torch burns. The light's and glow's flag index is
    /// the same number.
    pub fn flag(self) -> GameFlag {
        GameFlag(u16::from(self.0))
    }

    /// The torch whose actor id is `id`.
    fn of_actor_id(id: ActorId) -> Option<Torch> {
        TORCH_IDS
            .iter()
            .position(|&torch| torch == id.0)
            .map(|index| Torch(index as u8))
    }

    /// The row of the camera shot the first lighting plays; the sixth torch has none.
    fn first_light_shot(self) -> Option<i32> {
        const SHOTS: [Option<i32>; 6] = [Some(0), Some(5), Some(8), Some(11), Some(15), None];
        SHOTS[usize::from(self.0)]
    }
}

/// The torch's words of the local block, named by their use; the words 1, 2 and 4 are not used.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TorchState {
    /// The flicker's position, 0 to 0.3 (word 0).
    pub flicker: f32,
    /// The seconds until the roll is stored again (word 3).
    pub roll_delay: f32,
    /// The fire eggs that have hit the torch since it went out, as a float (word 5).
    pub hits: f32,
    /// The flame's level, 0 to 1 (word 6).
    pub level: f32,
    /// The flame's morph weight (word 7).
    pub morph: f32,
}

impl KindState for TorchState {}

/// The state of a light and of a mesh glow: the fade that follows the torch's flag (the words 0
/// to 2, 3 and 6 of the local block).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlowState {
    /// The map light's own colour, which the light fades (words 0 to 2; the glow has none).
    pub base_colour: [f32; 3],
    /// The seconds until the next step of the fade (word 3).
    pub delay: f32,
    /// The fade's level, 0 to 1 (word 6).
    pub level: f32,
}

impl KindState for GlowState {}

/// What the torches, lights and glows ask of the world besides the actors and the point lights,
/// one method per original callee that the oracle replaces by a stub (R-reach).
pub trait FireTorchServices {
    /// `func_800D9004`: the frame's time, not clamped.
    fn unclamped_delta(&mut self) -> f32;
    /// `func_800D8FF8`: the frame's time.
    fn frame_delta(&mut self) -> f32;
    /// `func_800DC0C0`: a float in 0 to 1.
    fn next_unit(&mut self) -> f32;
    /// `func_800DC178`: a float in a range.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC298`: true with a probability.
    fn chance(&mut self, probability: f32) -> bool;
    /// `_sudeflect_entrypoint_1`: pushes what the mask selects out of a cylinder.
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        top: f32,
        floor: f32,
        radius: f32,
        mask: KeepOutMask,
    );
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA3B8`: stores a value into a progress flag.
    fn store_flag(&mut self, flag: GameFlag, value: i32);
    /// `_capod_entrypoint_13`: the camera shot of a node (`node`) for the main player, held by an
    /// actor's marker.
    fn enter_node_camera(&mut self, marker: MarkerId, node: i32, flags: PodFlags);
    /// `func_800FC63C`: starts a music track at a volume.
    fn start_music(&mut self, track: i32, volume: i32);
    /// `func_800D731C`: the animated-texture slot of a model asset, 0 for none.
    fn animated_texture_slot(&mut self, model: u16) -> u8;
    /// `func_801015D0`: the standard pre-draw of an actor.
    fn pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DBE60`: sets the frame of an entry of an animated texture.
    fn set_texture_frame(&mut self, slot: u8, entry: i32, frame: i32);
    /// `func_800C4350(0, position, table)` with the torch's fire sounds (ROM content): starts the
    /// actor's loop sound at its position; its source, `None` if none was made.
    fn start_loop_sound(&mut self, actor: ActorIndex) -> Option<SourceId>;
    /// `func_800C31DC`: sets the pitch of the actor's loop sound source.
    fn set_loop_pitch(&mut self, actor: ActorIndex, pitch: f32);
    /// `func_800C4350(source, 0, 0)`: keeps the actor's loop sound going.
    fn keep_loop_sound(&mut self, actor: ActorIndex);
    /// `_subaddieaudioloop_entrypoint_2`: stops the loop sound of the actor.
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `_subaddieaudioquick_entrypoint_2` with the flare's sound (ROM content): plays it at the
    /// actor's position.
    fn play_flare_sound(&mut self, actor: ActorIndex);
    /// `func_80101CDC`: sets the duration of the actor's animation.
    fn set_animation_duration(&mut self, actor: ActorIndex, duration: f32);
    /// `func_80101D0C`: the duration of the actor's animation.
    fn animation_duration(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101E14`: whether the actor's animation has passed a time since the last update.
    fn animation_has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_800DBEFC`: where a bone of the actor's model is.
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Vec3;
    /// `func_800B53A4`: a new emitter with room for `capacity` particles.
    fn make_smoke_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA3FC`: sets the asset an emitter draws.
    fn set_smoke_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8` with the smoke's script (ROM content): runs it at a point.
    fn run_smoke_script(&mut self, emitter: EmitterId, position: &Vec3);
    /// `func_800BA22C`: spawns particles of an emitter.
    fn emit_smoke_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_801039E4`, `func_80103CB8`, `func_800B2768`, `func_800B2840` and
    /// `_dbmorph_entrypoint_3`: morphs the actor's model with one weight.
    fn morph_model(&mut self, actor: ActorIndex, weight: f32);
    /// `_idworld_entrypoint_3`: the map's controller of a mesh group.
    fn find_glow_controller(&mut self, group: i32) -> Option<MapEffectIndex>;
    /// `func_800EDDDC`: fades a controller's mesh group to a level (the same four values from
    /// and to) over a time.
    fn start_glow_fade(&mut self, controller: MapEffectIndex, level: f32, seconds: f32);
}

/// What the torches', lights' and glows' functions need of the world.
pub trait FireTorchBounds: ActorWorld + LightServices + FireTorchServices {}

impl<W> FireTorchBounds for W where W: ActorWorld + LightServices + FireTorchServices {}

/// The descriptor of the torches (`chfiregen_entrypoint_0` to `chfiregen_entrypoint_5`): the
/// update, the first update and the message hook of the overlay.
#[doc(alias = "chfiregen_entrypoint_0")]
#[doc(alias = "chfiregen_entrypoint_1")]
#[doc(alias = "chfiregen_entrypoint_2")]
#[doc(alias = "chfiregen_entrypoint_3")]
#[doc(alias = "chfiregen_entrypoint_4")]
#[doc(alias = "chfiregen_entrypoint_5")]
pub fn torch_info<W: FireTorchBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(torch_update::<W>),
        first_update: Some(torch_first_update::<W>),
        on_message: Some(torch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the lights (`chfiregen_entrypoint_6` to `chfiregen_entrypoint_11`): the
/// update, the removal and the first update.
#[doc(alias = "chfiregen_entrypoint_6")]
#[doc(alias = "chfiregen_entrypoint_7")]
#[doc(alias = "chfiregen_entrypoint_8")]
#[doc(alias = "chfiregen_entrypoint_9")]
#[doc(alias = "chfiregen_entrypoint_10")]
#[doc(alias = "chfiregen_entrypoint_11")]
pub fn light_info<W: FireTorchBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(light_update::<W>),
        on_remove: Some(light_on_remove::<W>),
        first_update: Some(light_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the mesh glows (`chfiregen_entrypoint_12` to `chfiregen_entrypoint_17`): the
/// update, the removal and the first update.
#[doc(alias = "chfiregen_entrypoint_12")]
#[doc(alias = "chfiregen_entrypoint_13")]
#[doc(alias = "chfiregen_entrypoint_14")]
#[doc(alias = "chfiregen_entrypoint_15")]
#[doc(alias = "chfiregen_entrypoint_16")]
#[doc(alias = "chfiregen_entrypoint_17")]
pub fn glow_info<W: FireTorchBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(glow_update::<W>),
        on_remove: Some(glow_on_remove::<W>),
        first_update: Some(glow_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The eighteen kinds of the overlay with the actor id each is registered under, in the order of
/// the original's getters: the six torches, the six lights, the six glows.
pub fn fire_torch_kinds<W: FireTorchBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    let entries = |ids: [u16; 6], first_data: u32, info: fn() -> ActorInfo<W>| {
        ids.into_iter()
            .zip(0..)
            .map(|(id, index)| {
                let data = KindDataRef {
                    overlay: OVERLAY,
                    offset: first_data + index * DESCRIPTOR_SIZE,
                };
                (ActorId(id), KindEntry { data, info })
            })
            .collect::<Vec<_>>()
    };
    let mut kinds = entries(TORCH_IDS, FIRST_TORCH_DATA, torch_info::<W>);
    kinds.extend(entries(LIGHT_IDS, FIRST_LIGHT_DATA, light_info::<W>));
    kinds.extend(entries(GLOW_IDS, FIRST_GLOW_DATA, glow_info::<W>));
    kinds
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("fire torch: the actor has no marker")
}

/// The torch's message hook: before the draw the model's animated texture shows the flame's frame;
/// a shot may light the torch. The reply is 1 for these two messages, 0 for the others.
#[doc(alias = "func_80800000_chfiregen")]
pub fn torch_on_message<W: FireTorchBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::PRE_DRAW => {
            let model = world.markers().get(marker_of(world, actor)).model;
            let slot = world.animated_texture_slot(model);
            world.pre_draw(actor);
            if slot != 0 {
                let frame = world.actors().get(actor).presentation.kind_index();
                world.set_texture_frame(slot, 0, frame as i32);
            }
            1
        }
        Message::SHOT => {
            let attacker =
                word_marker(argument as u32).expect("fire torch: a shot without an attacker");
            on_shot(world, actor, attacker);
            1
        }
        _ => 0,
    }
}

/// A frame of the torch: the flicker, the timer and the counter, then what the torch's state does
/// (burning, out or flaring), the roll and the morph.
#[doc(alias = "func_808000EC_chfiregen")]
pub fn torch_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.unclamped_delta();
    let position = world.actors().get(actor).position;
    world.keep_out_of_cylinder(
        &position,
        KEEP_OUT_TOP,
        KEEP_OUT_FLOOR,
        KEEP_OUT_RADIUS,
        KeepOutMask(KeepOutMask::EGGS.0 | KeepOutMask::PLAYERS.0),
    );
    flicker(world, actor, delta);
    count_down(world, actor, delta);
    let this = world.actors_mut().get_mut(actor);
    this.ids.set_kind_value(this.ids.kind_value() + 1);
    match this.territory.kind_state() {
        STATE_BURNING => burn(world, actor),
        STATE_OUT => go_out(world, actor),
        STATE_FLARING => flare(world, actor),
        _ => {}
    }
    store_roll(world, actor, delta);
    let weight = local_mut::<W, TorchState>(world, actor).morph;
    if weight > MORPH_ACTIVE {
        world.morph_model(actor, weight);
    }
}

/// The seconds between two stores of the roll.
const ROLL_DELAY: f32 = 0.25;

/// The torch's states: burning, out and flaring up (the state number is the original's).
const STATE_BURNING: u32 = 2;
const STATE_OUT: u32 = 1;
const STATE_FLARING: u32 = 3;
/// The morph weight above which the flame's model is morphed.
const MORPH_ACTIVE: f32 = 0.02;

/// The flicker goes up and down between 0 and its top, a way each frame, and sets the flame's
/// frame from where it is.
fn flicker<W: ActorWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let this = world.actors().get(actor);
    let falling = this.lifecycle.kind_latch_2();
    let mut position = local_mut::<W, TorchState>(world, actor).flicker;
    let mut now_falling = falling;
    if falling {
        position -= delta;
        if position < 0.0 {
            position = 0.0;
            now_falling = false;
        }
    } else {
        position += delta;
        if position > FLICKER_TOP {
            position = FLICKER_TOP;
            now_falling = true;
        }
    }
    local_mut::<W, TorchState>(world, actor).flicker = position;
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch_2(now_falling);
    let frame = remap_clamped(position, 0.0, FLICKER_TOP, 0.0, FLAME_FRAMES);
    this.presentation
        .set_kind_index(truncate_to_i32(frame) as u32);
}

/// The burn timer counts down by the frame; at its end the hits are forgotten.
fn count_down<W: ActorWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let this = world.actors_mut().get_mut(actor);
    if delta < this.timer {
        this.timer -= delta;
    } else {
        this.timer = 0.0;
        local_mut::<W, TorchState>(world, actor).hits = 0.0;
    }
}

/// The torch burns: its level and morph rise, the loop's pitch climbs; at the end of the time it
/// goes out; now and then it flares up or smokes.
fn burn<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let torch = local_mut::<W, TorchState>(world, actor);
    if torch.level <= 0.95 {
        torch.level += 0.05;
    }
    if torch.morph <= 1.0 - 0.16 {
        torch.morph += 0.16;
    }
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw += 0.0075;
    this.target_yaw = this.target_yaw.clamp(LOOP_PITCH_MIN, LOOP_PITCH_MAX);
    let pitch = this.target_yaw;
    start_loop_if_none(world, actor);
    world.set_loop_pitch(actor, pitch);
    world.keep_loop_sound(actor);
    if world.actors().get(actor).timer <= 0.0 {
        world.stop_loop_sound(actor);
        store_torch_flag(world, actor, false);
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(STATE_OUT);
    }
    if world.next_unit() < 0.005 {
        let this = world.actors_mut().get_mut(actor);
        this.territory.set_kind_state(STATE_FLARING);
        this.rotation.x = 1.0;
        store_torch_flag(world, actor, false);
        world.set_animation_duration(actor, 0.7);
    }
    if world.next_unit() < 0.08 && world.animation_has_passed(actor, 0.1) {
        emit_smoke(world, actor, 3);
        world.play_flare_sound(actor);
    }
    if world.next_unit() < 0.25 {
        emit_smoke(world, actor, 1);
    }
}

/// The torch is out: its level and morph fall; a lit timer (a new hit) relights it; the flare's
/// animation climbs to four seconds, then it smokes and the loop stops.
fn go_out<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let torch = local_mut::<W, TorchState>(world, actor);
    if torch.level > 0.02 {
        torch.level -= 0.02;
    }
    if torch.morph >= 0.16 {
        torch.morph -= 0.16;
    }
    if world.actors().get(actor).timer != 0.0 {
        store_torch_flag(world, actor, true);
        let this = world.actors_mut().get_mut(actor);
        this.territory.set_kind_state(STATE_BURNING);
        world.set_animation_duration(actor, 0.4);
        world.actors_mut().get_mut(actor).target_yaw = LOOP_PITCH_MIN;
    }
    let mut time = world.animation_duration(actor);
    if time != NO_FLARE {
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw -= 0.02;
        if this.target_yaw < LOOP_PITCH_MIN {
            this.target_yaw = LOOP_PITCH_MIN;
        }
        let pitch = this.target_yaw;
        start_loop_if_none(world, actor);
        world.set_loop_pitch(actor, pitch);
        world.keep_loop_sound(actor);
        time += world.next_float_in(0.05, 0.15);
        if time > 4.0 {
            emit_smoke(world, actor, 3);
            world.play_flare_sound(actor);
            time = NO_FLARE;
            world.stop_loop_sound(actor);
        }
        world.set_animation_duration(actor, time);
    }
}

/// The animation duration that stands for "no flare".
const NO_FLARE: f32 = 10_000_000.0;

/// The torch flares up: level and morph fall for a moment, the loop sound dips, and the torch
/// burns again.
fn flare<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let torch = local_mut::<W, TorchState>(world, actor);
    if torch.level > 0.02 {
        torch.level -= 0.02;
    }
    if torch.morph >= 0.16 {
        torch.morph -= 0.16;
    }
    if world.next_unit() < 0.03 && world.animation_has_passed(actor, 0.1) {
        world.play_flare_sound(actor);
    }
    let this = world.actors_mut().get_mut(actor);
    if this.target_yaw < LOOP_PITCH_MIN {
        this.target_yaw = LOOP_PITCH_MIN;
    }
    let pitch = this.target_yaw;
    if this.loop_sound.is_none() {
        let source = world.start_loop_sound(actor);
        world.actors_mut().get_mut(actor).loop_sound = source;
    } else {
        world.set_loop_pitch(actor, pitch - 0.2);
        world.keep_loop_sound(actor);
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_kind_state(STATE_BURNING);
    store_torch_flag(world, actor, true);
}

/// Starts the actor's loop sound if it has none.
fn start_loop_if_none<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).loop_sound.is_none() {
        let source = world.start_loop_sound(actor);
        world.actors_mut().get_mut(actor).loop_sound = source;
    }
}

/// The roll caches the last level; the branch needs a light index in `target_pitch` that the
/// torch never has (it stores -1.0), so it never runs.
fn store_roll<W: FireTorchBounds>(world: &mut W, actor: ActorIndex, delta: f32) {
    let level = local_mut::<W, TorchState>(world, actor).level;
    let this = world.actors().get(actor);
    if this.rotation.z != level && truncate_to_i32(this.target_pitch) != NO_LIGHT {
        let torch = local_mut::<W, TorchState>(world, actor);
        let due = torch.roll_delay < 0.0;
        if due {
            torch.roll_delay = ROLL_DELAY;
        } else {
            torch.roll_delay -= delta;
        }
        if due {
            world.actors_mut().get_mut(actor).rotation.z = level;
        }
    }
}

/// The torch of a torch actor: the one whose id the actor has; the first for any other id.
#[doc(alias = "func_80800824_chfiregen")]
pub fn torch_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Torch {
    Torch::of_actor_id(world.actors().get(actor).ids.actor_id()).unwrap_or(Torch(0))
}

/// The row of the camera shot of the first lighting for a torch actor's id; `None` for the last
/// torch and for any other id.
#[doc(alias = "func_80800890_chfiregen")]
pub fn first_light_shot<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<i32> {
    Torch::of_actor_id(world.actors().get(actor).ids.actor_id())?.first_light_shot()
}

/// Stores that the torch burns or not; the first lighting of the game also plays the camera shot
/// of the torch and remembers that it has.
#[doc(alias = "func_808008F4_chfiregen")]
pub fn store_torch_flag<W: FireTorchBounds>(world: &mut W, actor: ActorIndex, lit: bool) {
    let flag = torch_of(world, actor).flag();
    world.store_flag(flag, i32::from(lit));
    if lit
        && !world.flag_is_set(FIRST_LIGHT_SEEN)
        && let Some(node) = first_light_shot(world, actor)
    {
        world.store_flag(FIRST_LIGHT_SEEN, 1);
        let marker = marker_of(world, actor);
        world.enter_node_camera(marker, node, SHOT_FLAGS);
    }
}

/// A shot hits the torch: a fire egg lights it for its burn time; a third hit within
/// `RELIGHT_WINDOW` frames plays the jingle and lights it 1.5 times as long.
#[doc(alias = "func_80800978_chfiregen")]
pub fn on_shot<W: FireTorchBounds>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    if world.markers().get(attacker).packed.kind() != FIRE_EGG_MARKER {
        return;
    }
    let hits = truncate_to_i32(local_mut::<W, TorchState>(world, actor).hits);
    let this = world.actors_mut().get_mut(actor);
    if hits == 0 {
        this.ids.set_kind_value(0);
    }
    let burn_time = this.behaviour.placement_value() as i32 - BURN_TIME_OFFSET;
    if hits < HITS_TO_BURN {
        this.timer = burn_time as f32;
        local_mut::<W, TorchState>(world, actor).hits += 1.0;
    } else if hits == HITS_TO_BURN {
        local_mut::<W, TorchState>(world, actor).hits += 1.0;
        if world.actors().get(actor).ids.kind_value() < RELIGHT_WINDOW {
            world.start_music(RELIGHT_TRACK, RELIGHT_VOLUME);
            world.actors_mut().get_mut(actor).timer = burn_time as f32 * RELIGHT_BONUS;
        }
    }
}

/// The torch's first update: the actor is three times its size, no light index (-1.0), the
/// flicker and the roll start at random, and a torch whose flag is set burns from the start.
#[doc(alias = "func_80800A78_chfiregen")]
pub fn torch_first_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.scale = 3.0;
    this.target_pitch = -1.0;
    this.lifecycle.set_kind_latch(false);
    let roll_delay = world.next_float_in(0.0, 0.25);
    let flicker = world.next_float_in(0.0, 1.0);
    let torch = local_mut::<W, TorchState>(world, actor);
    torch.roll_delay = roll_delay;
    torch.flicker = flicker;
    let falling = world.chance(0.5);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(falling);
    let flag = torch_of(world, actor).flag();
    if world.flag_is_set(flag) {
        let this = world.actors_mut().get_mut(actor);
        this.timer = (this.behaviour.placement_value() as i32 - BURN_TIME_OFFSET) as f32;
        this.territory.set_kind_state(STATE_BURNING);
    }
}

/// Smoke rises from the torch's fourth bone while it was drawn this frame: `count` particles of
/// one of two assets.
#[doc(alias = "func_80800B4C_chfiregen")]
pub fn emit_smoke<W: FireTorchBounds>(world: &mut W, actor: ActorIndex, count: i32) {
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    let mut point = world.bone_position(actor, SMOKE_BONE);
    point.y -= SMOKE_DROP;
    let emitter = world.make_smoke_emitter(count);
    let asset = if world.chance(SMOKE_ASSET_CHANCE) {
        SMOKE_ASSET
    } else {
        SMOKE_ASSET_DARK
    };
    world.set_smoke_asset(emitter, asset);
    world.run_smoke_script(emitter, &point);
    world.emit_smoke_particles(emitter, count);
}

/// A frame of a fade that follows the torch's flag: the state steps towards lit (up to 0.85 in
/// steps of 0.15) or towards dark (down in steps of 0.08), once the delay has run out. The answer
/// is the level when it differs from the one stored last (the roll), `None` while the delay runs
/// or nothing changed.
fn step_fade<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) -> Option<f32> {
    let delta = world.frame_delta();
    let state = local_mut::<W, GlowState>(world, actor);
    if state.delay > 0.0 {
        state.delay -= delta;
        return None;
    }
    let flag = GameFlag(world.actors().get(actor).ids.kind_value() as u16);
    let lit = world.flag_is_set(flag);
    let this = world.actors_mut().get_mut(actor);
    let mode = this.territory.kind_state();
    if lit {
        if mode != FADE_FULL {
            this.territory.set_kind_state(FADE_UP);
        }
    } else if mode != FADE_OFF {
        this.territory.set_kind_state(FADE_DOWN);
    }
    let mode = this.territory.kind_state();
    let roll = this.rotation.z;
    let state = local_mut::<W, GlowState>(world, actor);
    let mut settled = None;
    match mode {
        FADE_UP if state.level <= 0.85 => state.level += 0.15,
        FADE_UP => settled = Some(FADE_FULL),
        FADE_DOWN if state.level >= 0.08 => state.level -= 0.08,
        FADE_DOWN => settled = Some(FADE_OFF),
        _ => {}
    }
    let level = state.level;
    if let Some(mode) = settled {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(mode);
    }
    (roll != level).then_some(level)
}

/// The states of a fade: rising, at the top, falling and at the bottom (the original's numbers).
const FADE_UP: u32 = 2;
const FADE_FULL: u32 = 3;
const FADE_DOWN: u32 = 4;
const FADE_OFF: u32 = 1;

/// Stores the level a fade has stepped to as the last one and delays the next step.
fn finish_fade_step<W: ActorWorld>(world: &mut W, actor: ActorIndex, level: f32) {
    world.actors_mut().get_mut(actor).rotation.z = level;
    local_mut::<W, GlowState>(world, actor).delay = FADE_STEP_DELAY;
}

/// A frame of the light: its fade steps with the torch's flag, and the map light takes its own
/// colour times the level.
#[doc(alias = "func_80800C44_chfiregen")]
pub fn light_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let Some(level) = step_fade(world, actor) else {
        return;
    };
    let base = local_mut::<W, GlowState>(world, actor).base_colour;
    let colour = IntRgb {
        r: truncate_to_i32(base[0] * level),
        g: truncate_to_i32(base[1] * level),
        b: truncate_to_i32(base[2] * level),
    };
    let light = LightId(truncate_to_i32(world.actors().get(actor).target_pitch));
    world.set_light_colour(light, &colour);
    finish_fade_step(world, actor, level);
}

/// The light is removed: the map light gets its own colour back.
#[doc(alias = "func_80800E54_chfiregen")]
pub fn light_on_remove<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    if truncate_to_i32(world.actors().get(actor).target_pitch) == NO_LIGHT {
        return;
    }
    let base = local_mut::<W, GlowState>(world, actor).base_colour;
    let colour = IntRgb {
        r: truncate_to_i32(base[0]),
        g: truncate_to_i32(base[1]),
        b: truncate_to_i32(base[2]),
    };
    let light = LightId(truncate_to_i32(world.actors().get(actor).target_pitch));
    world.set_light_colour(light, &colour);
}

/// What `target_pitch` holds before the light has found its map light.
const NO_LIGHT: i32 = -1;

/// The light's first update: a random delay, the flag index of the light's torch, the map light
/// nearest to the actor (its index kept as a float), its colour saved and the light switched off.
#[doc(alias = "func_80800EB8_chfiregen")]
pub fn light_first_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let delay = world.next_float_in(0.0, FADE_STEP_DELAY);
    local_mut::<W, GlowState>(world, actor).delay = delay;
    let this = world.actors_mut().get_mut(actor);
    this.target_pitch = NO_LIGHT as f32;
    if let Some(index) = LIGHT_IDS.iter().position(|&id| id == this.ids.actor_id().0) {
        this.ids.set_kind_value(index as u32);
    }
    let position = this.position;
    let light = world.nearest_light(&position).unwrap_or(LightId(0));
    world.actors_mut().get_mut(actor).target_pitch = light.0 as f32;
    let _centre = world.light_position(light);
    let colour = world.light_colour(light);
    local_mut::<W, GlowState>(world, actor).base_colour =
        [colour.r as f32, colour.g as f32, colour.b as f32];
    let black = IntRgb { r: 0, g: 0, b: 0 };
    let light = LightId(truncate_to_i32(world.actors().get(actor).target_pitch));
    world.set_light_colour(light, &black);
}

/// The map's controller of one of a glow's two mesh groups (the first or the second), if the map
/// has one: the glow of the second torch and of the third use groups 0x1AD, 0x1AE and 0x1B0,
/// 0x1B1.
///
/// # Panics
///
/// For a glow id other than 0x2AA and 0x2AB: the original passes an uninitialised stack word to
/// the lookup (the decompilation's `sp1C`), which this port does not reproduce.
#[doc(alias = "func_8080105C_chfiregen")]
#[doc(alias = "func_808010B4_chfiregen")]
pub fn glow_controller<W: FireTorchBounds>(
    world: &mut W,
    actor: ActorIndex,
    second: bool,
) -> Option<MapEffectIndex> {
    const GROUPS: [(u16, [i32; 2]); 2] = [(0x2AA, [0x1AD, 0x1B0]), (0x2AB, [0x1AE, 0x1B1])];
    let id = world.actors().get(actor).ids.actor_id().0;
    let (_, groups) = GROUPS
        .iter()
        .find(|(glow, _)| *glow == id)
        .expect("fire torch glow: no mesh group for this id");
    world.find_glow_controller(groups[usize::from(second)])
}

/// Fades a glow's mesh groups to a level, the first and then the second.
fn fade_glow<W: FireTorchBounds>(world: &mut W, actor: ActorIndex, level: f32) {
    for second in [false, true] {
        if let Some(controller) = glow_controller(world, actor, second) {
            world.start_glow_fade(controller, level, GLOW_FADE_SECONDS);
        }
    }
}

/// A frame of the glow: its fade steps with the torch's flag and the two mesh groups follow the
/// level.
#[doc(alias = "func_8080110C_chfiregen")]
pub fn glow_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let Some(level) = step_fade(world, actor) else {
        return;
    };
    fade_glow(world, actor, level);
    finish_fade_step(world, actor, level);
}

/// The glow's removal: nothing.
#[doc(alias = "func_808012F8_chfiregen")]
pub fn glow_on_remove<W: FireTorchBounds>(_world: &mut W, _actor: ActorIndex) {}

/// The glow's first update: a random delay, the flag index of the glow's torch, and both mesh
/// groups faded to the level the state starts with.
#[doc(alias = "func_80801300_chfiregen")]
pub fn glow_first_update<W: FireTorchBounds>(world: &mut W, actor: ActorIndex) {
    let level = local_mut::<W, GlowState>(world, actor).level;
    let delay = world.next_float_in(0.0, FADE_STEP_DELAY);
    local_mut::<W, GlowState>(world, actor).delay = delay;
    let this = world.actors_mut().get_mut(actor);
    if let Some(index) = GLOW_IDS.iter().position(|&id| id == this.ids.actor_id().0) {
        this.ids.set_kind_value(index as u32);
    }
    fade_glow(world, actor, level);
}
