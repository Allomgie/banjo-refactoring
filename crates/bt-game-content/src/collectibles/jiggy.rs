//! The jiggy (`overlays/ch/jigsaw.c`, overlay `chjigsaw`, 11 functions): the golden puzzle piece that spins
//! and twinkles, may fall to the floor or follow the registry's movable slot, and carries a light. The
//! player's touch collects it in the registry; the message after the actor loop (`AFTER_LOOP`) starts the
//! collect sequence ([`collect`]) and deletes it. The overlay's second kind, the unlock notice
//! ([`unlock_notice`]), lives beside it. The collect sequence, the dance double and the pieces of a
//! jiggy in parts have their own overlays ([`collect`], [`dance`], [`bits`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chjigsaw_entrypoint_0` | [`jiggy_entry`], [`jiggy_info`] |
//! | `func_80800000_chjigsaw` | [`on_touch`] |
//! | `func_80800070_chjigsaw` | [`first_update`] |
//! | `func_8080011C_chjigsaw` | [`spin`] |
//! | `func_8080017C_chjigsaw` | [`on_remove`] |
//! | `func_808001D0_chjigsaw` | [`second_update`] |
//! | `func_808001F8_chjigsaw` | [`update`] |
//! | `func_808004A0_chjigsaw` | [`draw`] |
//! | `func_80800518_chjigsaw` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The registry number** is kept as a float in `target_pitch` (+0x50), as the original does (`actor->unk50 =
//!   data` converts the integer): the readers truncate it back. A stored number the conversion cannot hold
//!   stops the original there (the registry only writes numbers it knows).
//! - **The light** is the nine bits of the ids word (`kind_value`); the original reads back what it stored, so
//!   does the port (as in the empty honeycomb).
//! - **\[D\]** The original's on-remove hook is declared `int` and returns nothing.
//! - **The touch's argument** is the marker word of the toucher; its player is the slot in the marker.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, set};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

use self::shared::{JiggyServices, Twinkle, twinkle_around};
use super::pickups::shared::kind_entry;
use crate::kind::{KindState, local_mut};

pub mod bits;
pub mod collect;
pub mod dance;
pub mod shared;
pub mod unlock_notice;

/// The actor id of the jiggy.
pub const JIGGY: ActorId = ActorId(0x21F);

/// The overlay `chjigsaw`'s place in the overlay table.
const OVERLAY: u16 = 178;

/// Where the descriptor lies (`D_80800770_chjigsaw`).
const DESCRIPTOR: u32 = 0x8080_0770;

/// The flag that keeps a touched jiggy from being collected at once.
const NO_COLLECT_FLAG: GameFlag = GameFlag(0x665);

/// The track of the fanfare a jiggy with a sparkle time plays when it appears.
const APPEAR_FANFARE: i32 = 0x18;

/// The degrees a jiggy turns in a second.
const SPIN_PER_SECOND: f32 = 230.0;

/// The distance above and below the jiggy the floor probe reaches.
const PROBE_REACH: f32 = 100.0;

/// The tries, the chance and the distance of a twinkle (the chance is per try and frame).
const TWINKLE_CHANCE: f32 = 0.015;
const TWINKLE_DISTANCE: f32 = 40.0;

/// The jiggy's sparkles (message 0x14) last this long in seconds.
const SPARKLE_TIME: f32 = 3.0;

/// The slot of the emitter of the sparkles and the share of the sparkle time that is the chance of a puff.
const SPARKLE_EMITTER_SLOT: u32 = 0x10;
const SPARKLE_CHANCE_PER_THIRD: f32 = 2.0;
const THIRD: f32 = 3.0;

/// How far above the jiggy its light hangs.
const LIGHT_RISE: f32 = 100.0;

/// The state of a jiggy in its local block: words 4 to 6 are the step the Ssslumber jiggy travels (written by
/// another unit, read by none here), word 7 the speed at which the jiggy falls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyLocal {
    /// Words 4 to 6.
    pub travel_step: Vec3,
    /// Word 7: the height the jiggy falls by in a second.
    pub fall_speed: f32,
}

impl KindState for JiggyLocal {}

/// The ROM content of the jiggy's overlays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JiggyData {
    /// The two sounds of the collect sequence (`D_808006B8_chjigsawcollect`, `D_808006C4_chjigsawcollect`):
    /// the one at the top of the arc, the one at each turn of the orbit.
    pub collect_sounds: [SoundScriptRef; 2],
    /// The collect sequence's sparkle (`D_808006D0_chjigsawcollect`).
    pub collect_sparkle: ParticleScriptRef,
    /// The jiggies in parts (`D_808009A8_chjigsawbitcont`).
    pub bits_rows: Vec<bits::JiggyBitsRow>,
    /// The sound of a piece's bounce (`D_808009A0_chjigsawbitcont`).
    pub piece_sound: SoundScriptRef,
    /// The sparkle of a piece at rest (`D_80800A00_chjigsawbitcont`).
    pub piece_sparkle: ParticleScriptRef,
}

/// The registry item of the jiggy's number.
///
/// # Panics
///
/// If the stored number does not fit an `i32` (the console stops there).
fn item_of<W: JiggyServices>(world: &W, actor: ActorIndex) -> CollectibleRef {
    let number = truncate_to_i32(world.actors().get(actor).target_pitch);
    CollectibleRef::new(number as u32, CollectibleCategory::JIGGIES)
}

/// Whether the jiggy follows the registry's movable slot (the bit the original reads at +0x78).
fn movable<W: JiggyServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).presentation.bounces()
}

/// `func_80800000_chjigsaw`: the touch: a jiggy the player sees and that nothing holds back is collected in
/// the registry, and the auto-spawn announces it.
#[doc(alias = "func_80800000_chjigsaw")]
pub fn on_touch<W: JiggyServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let player = world.markers().get(toucher).player();
    if world.player_sees_actor(actor, player) && !world.flag_is_set(NO_COLLECT_FLAG) {
        world.defer_message(actor, 0);
        let item = item_of(world, actor);
        world.mark_collected(item);
        world.announce_jiggies();
    }
}

/// `func_80800070_chjigsaw`: the first update: a jiggy that is collected is deleted; the others put their
/// marker and place into the registry's slot and, with a sparkle time, play the fanfare.
///
/// # Panics
///
/// As `item_of`.
#[doc(alias = "func_80800070_chjigsaw")]
pub fn first_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let item = item_of(world, actor);
    if world.collected_state(item) != 0 {
        world.mark_for_deletion(actor);
        return;
    }
    let (marker, position, timer) = {
        let this = world.actors().get(actor);
        (this.marker, this.position, this.timer)
    };
    world.set_jiggy_marker(item, marker);
    if timer != 0.0 {
        world.start_track_if_free(APPEAR_FANFARE);
    }
    world.set_jiggy_position(item, &position);
}

/// `func_8080011C_chjigsaw`: the spin, 230 degrees a second, wrapped once at 360.
#[doc(alias = "func_8080011C_chjigsaw")]
pub fn spin<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw += delta * SPIN_PER_SECOND;
    if this.target_yaw >= 360.0 {
        this.target_yaw -= 360.0;
    }
}

/// `func_8080017C_chjigsaw`: the removal: the registry's slot forgets the actor and the light is freed.
///
/// # Panics
///
/// As `item_of`.
#[doc(alias = "func_8080017C_chjigsaw")]
pub fn on_remove<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let item = item_of(world, actor);
    world.set_jiggy_marker(item, None);
    let light = world.actors().get(actor).ids.kind_value();
    if light != 0 {
        world.free_light(LightId(light as i32));
    }
}

/// `func_808001D0_chjigsaw`: the second update: the path, then the spin.
#[doc(alias = "func_808001D0_chjigsaw")]
pub fn second_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
    spin(world, actor);
}

/// `func_808001F8_chjigsaw`: the update: a movable jiggy reports its place to the registry, one that falls
/// drops to the floor, one on screen twinkles and puffs sparkles while its sparkle time runs; in state 1 the
/// light follows and the jiggy spins.
///
/// # Panics
///
/// As `item_of`, in a movable jiggy.
#[doc(alias = "func_808001F8_chjigsaw")]
pub fn update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if movable(world, actor) {
        let item = item_of(world, actor);
        let position = world.actors().get(actor).position;
        world.set_jiggy_position(item, &position);
    } else if world.actors().get(actor).lifecycle.kind_latch_2() {
        drop_to_floor(world, actor, delta);
    }
    if world.actors().get(actor).activity.drawn_this_frame() {
        twinkle_around(
            world,
            actor,
            TWINKLE_CHANCE,
            TWINKLE_DISTANCE,
            Twinkle::Gold,
        );
        sparkle_puffs(world, actor, delta);
    }
    if world.actors().get(actor).territory.kind_state() == 1 {
        let this = world.actors().get(actor);
        let (light, position) = (this.ids.kind_value(), this.position);
        if movable(world, actor) && light != 0 {
            let mut above = position;
            above.y += LIGHT_RISE;
            world.set_light_position(LightId(light as i32), &above);
        }
        spin(world, actor);
    }
}

/// The part of the update that lets the jiggy fall: the floor within the probe's reach stops it, else it
/// sinks by its fall speed.
fn drop_to_floor<W: JiggyServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let (position, filter) = {
        let this = world.actors().get(actor);
        (this.position, this.collision_filter)
    };
    let mut top = position;
    top.y += PROBE_REACH;
    let mut bottom = position;
    bottom.y -= PROBE_REACH;
    let mut normal = Vec3::ZERO;
    if world.map_segment_hit(&top, &mut bottom, &mut normal, SurfaceFlags(filter)) {
        world.actors_mut().get_mut(actor).position.y = bottom.y;
    } else {
        let speed = local_mut::<W, JiggyLocal>(world, actor).fall_speed;
        world.actors_mut().get_mut(actor).position.y += speed * delta;
    }
}

/// The sparkle time's puffs: while the time runs, a draw below two thirds of it makes an emitter with the
/// jiggy's generic script; the time shrinks by the frame time.
fn sparkle_puffs<W: JiggyServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let (time, position) = {
        let this = world.actors().get(actor);
        (this.timer, this.position)
    };
    if time > 0.0 {
        if world.next_unit() < SPARKLE_CHANCE_PER_THIRD * (time / THIRD) {
            let emitter = world.slot_emitter(SPARKLE_EMITTER_SLOT);
            let script = world.jiggy_script();
            world.run_particle_script(emitter, Some(&position), Some(&position), 1.0, script);
            world.spawn_particles(emitter, 1);
        }
        world.actors_mut().get_mut(actor).timer -= delta;
    }
}

/// `func_808004A0_chjigsaw`: the draw: the spin, the draw distance, the standard pre-draw and the model.
#[doc(alias = "func_808004A0_chjigsaw")]
pub fn draw<W: JiggyServices>(world: &mut W, actor: ActorIndex, _list: &mut DisplayList) {
    let spin = world.actors().get(actor).target_yaw;
    let mut rotation = Vec3::ZERO;
    set(&mut rotation, 0.0, spin, 0.0);
    world.set_draw_distance_of(actor);
    world.draw_actor_model(actor, &rotation);
}

/// `func_80800518_chjigsaw`: the message hook: the touch, the registry's announcements (falls, number,
/// sparkles, light) and the message after the actor loop, which starts the collect sequence and deletes the
/// jiggy.
///
/// # Panics
///
/// If a touch comes from no marker, and as `item_of`.
#[doc(alias = "func_80800518_chjigsaw")]
pub fn on_message<W: JiggyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let toucher = word_marker(argument as u32).expect("jiggy: touched by no marker");
            on_touch(world, actor, toucher);
        }
        Message::COLLECTIBLE_FALLS => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            // A one-bit field: the original stores the low bit of the word.
            .set_kind_latch_2(argument & 1 != 0),
        Message::COLLECTIBLE_NUMBER => {
            world.actors_mut().get_mut(actor).target_pitch = argument as f32;
        }
        Message::COLLECTIBLE_SPARKLES => {
            world.actors_mut().get_mut(actor).timer =
                if argument != 0 { SPARKLE_TIME } else { 0.0 };
        }
        Message::AFTER_LOOP => {
            let item = item_of(world, actor);
            // Bit 0 of the territory word, which the original passes on to the sequence.
            let territory_bit0 = world.actors().get(actor).territory.sounds_are_positional();
            collect::start(world, actor, item, territory_bit0);
            world.mark_for_deletion(actor);
        }
        Message::COLLECTIBLE_LIGHT => attach_light(world, actor),
        _ => return 0,
    }
    1
}

/// The light's claim, set-up and place above the jiggy (message 0x55).
fn attach_light<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let allocated = world.allocate_light();
    let (light, position) = {
        let this = world.actors_mut().get_mut(actor);
        this.ids.set_kind_value(allocated.0 as u32);
        (LightId(this.ids.kind_value() as i32), this.position)
    };
    let item = item_of(world, actor);
    world.set_up_light(item, light);
    let mut above = position;
    above.y += LIGHT_RISE;
    world.set_light_position(light, &above);
}

/// The jiggy's descriptor entry.
pub fn jiggy_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(second_update::<W>),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chjigsaw_entrypoint_0`: the jiggy's entry of the family's list.
#[doc(alias = "chjigsaw_entrypoint_0")]
pub fn jiggy_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, jiggy_info::<W>)
}

#[cfg(test)]
pub(crate) mod tests;
