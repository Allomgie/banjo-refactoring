//! The walker's reactions to hits (`su/coaster/hit.c`): the four handlers of its marker
//! (touched, struck, shot, and the hit proper with health, knock back, sparks, reward and
//! reaction), the frame of the stunned state with its ring of particles and its looped sound, and
//! the stomp of an attack.

use bt_audio::sfx::SourceId;
use bt_core::math::angle::{yaw_between_points, yaw_of_xz_vector};
use bt_core::math::scalar::max_i32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, length_squared, set_xz_direction};
use bt_core::time::seconds_to_frames;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::handlers::{HitMatch, MarkerHandlers};
use bt_game_core::actors::framework::markers::{MarkerId, prop_position_f32};
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::abilities::eggs::common::is_egg;
use bt_game_core::subsystems::camera::shakes::ShakeAxis;

use super::common::{
    HitFacts, actor_of, drop_reward, hit_counts, lower_health, marker_of, play_hit_sound,
    settle_counters, show_hit,
};
use super::params::WalkerCue;
use super::{
    ChangeReason, WalkerHost, WalkerWorld, block_bits, burning, keep_players_out, part, part_mut,
    request_state, row_of, set_notice_delay, state, state_of, suspended,
};

/// The marker kind whose blow stuns a walker (and doubles the damage).
pub const STUNNING_KIND: u32 = 0x27D;
/// The slot of the move group's emitter the stun ring uses.
const STUN_RING_SLOT: u32 = 0x12;
/// The points the stun ring may take from the hit volumes.
const STUN_RING_POINTS: usize = 5;
/// The seconds a renewed stun lasts.
const STUN_SECONDS: f32 = 0.7;
/// How far a stunned walker jitters each frame, on x and on z.
const STUN_JITTER: f32 = 10.0;
/// Below this squared speed a player's knock back takes the player's facing.
const STILL_PLAYER_SPEED_SQUARED: f32 = 100.0;
/// The speed a still player's knock back is given.
const STILL_PLAYER_SPEED: f32 = 200.0;
/// The bounce row of a knock back of strength 0.
const KNOCK_BACK_ROW_BASE: i32 = 15;

/// How a hit is treated (O1, O2: three bits the hit handler tests one by one; the filter gives 0
/// or all three).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitTreatment(pub u32);

impl HitTreatment {
    /// The damage is the loss itself (else the loss is 100 over the damage).
    pub const PLAIN_LOSS: HitTreatment = HitTreatment(1);
    /// The hit shows no sparks and no sound unless it beats the walker.
    pub const NO_SHOW: HitTreatment = HitTreatment(2);
    /// The hit knocks the walker back only when it beats it.
    pub const NO_KNOCK_BACK: HitTreatment = HitTreatment(4);
    /// A stunning blow: all three.
    pub const STUN: HitTreatment = HitTreatment(7);

    /// Whether every bit of `treatment` is set.
    pub fn has(self, treatment: HitTreatment) -> bool {
        self.0 & treatment.0 == treatment.0
    }
}

/// The walker's sounds and particle scripts of hits and stuns (ROM content of
/// `su/coaster/hit.c`; `Content::enemies.walker_hit`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalkerHitData {
    /// The sound of a hit that shows (`D_80800CC4_sucoasterhit`).
    pub hit_sound: SoundScriptRef,
    /// The stunned walker's looped sound (`D_80800CDC_sucoasterhit`).
    pub dizzy_sound: SoundScriptRef,
    /// The stun ring's emitter set-up (`D_80800CE8_sucoasterhit`).
    pub stun_ring_emitter: ParticleScriptRef,
    /// A particle of the stun ring (`D_80800D14_sucoasterhit`).
    pub stun_ring_particle: ParticleScriptRef,
}

/// The walker's table of contact handlers: a touch, an attack and a shot go to the reactions,
/// a hit is the walker's own.
#[doc(alias = "sucoasterhit_entrypoint_0")]
#[doc(alias = "D_80800CB0_sucoasterhit")]
pub fn hit_handlers<W: WalkerWorld, S: WalkerHost>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [
            Some(on_touched::<W, S>),
            Some(on_struck::<W, S>),
            Some(on_shot::<W, S>),
        ],
        hit: Some(on_hit::<W, S>),
        accepts_hit: None,
    }
}

/// The marker kind of the other marker of a contact.
///
/// # Panics
///
/// Without an other marker (the original reads through the pointer; Q-5b1-14).
fn kind_of_other<W: WalkerWorld>(world: &W, other: Option<MarkerId>) -> u32 {
    let other = other.expect("a contact has another marker");
    world.framework().markers.get(other).packed.kind()
}

/// A touch: unless the walker is suspended or burning, the target is not noticed for two
/// seconds, and a walker that is not idle, attacking, leaving or driven strolls off (turning
/// away from a player that touched it). Always 0.
#[doc(alias = "func_8080000C_sucoasterhit")]
pub fn on_touched<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    let actor = actor_of(world, marker);
    if suspended(world, actor) || burning(world, actor) {
        return 0;
    }
    set_notice_delay(world, actor, seconds_to_frames(2.0));
    if !matches!(
        state_of(world, actor),
        state::IDLE | state::ATTACK | state::LEAVE
    ) && !world.actors().get(actor).lifecycle.player_driven()
        && request_state::<W, S>(world, actor, state::STROLL, ChangeReason::TOUCHED)
        && kind_of_other(world, other) == 0
    {
        let block = block_bits::<W, S>(world, actor);
        world.turn_randomly_unless_blocked(actor, block, 0, 1.0, 70, 120);
    }
    0
}

/// An attack: unless the walker is suspended, a stunning blow stuns it (or renews the stun);
/// another flinches it if its kind can flinch. Always 0.
#[doc(alias = "func_80800114_sucoasterhit")]
pub fn on_struck<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    let actor = actor_of(world, marker);
    if suspended(world, actor) {
        return 0;
    }
    if kind_of_other(world, other) == STUNNING_KIND {
        if state_of(world, actor) != state::STUNNED {
            request_state::<W, S>(world, actor, state::STUNNED, ChangeReason::STRUCK);
        }
        part_mut::<W, S>(world, actor).flags.set_stun_renewed(true);
    } else if world.has_animation_entry(actor, state::FLINCH) {
        request_state::<W, S>(world, actor, state::FLINCH, ChangeReason::STRUCK);
    }
    0
}

/// A shot: unless the walker is suspended, it dies. Always 0.
#[doc(alias = "func_808001C8_sucoasterhit")]
pub fn on_shot<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    marker: MarkerId,
    _other: Option<MarkerId>,
) -> i32 {
    let actor = actor_of(world, marker);
    if !suspended(world, actor) {
        request_state::<W, S>(world, actor, state::DIE, ChangeReason::BEATEN);
    }
    0
}

/// How a hit by a marker of `attacker_kind` is treated, and its damage: a stunning blow is
/// [`HitTreatment::STUN`] with twice the damage (wrapping); on the first counter a damage is at
/// least 1, and a damage of 0 stays 0 unless a player hit; otherwise the damage is as it came.
#[doc(alias = "func_80800208_sucoasterhit")]
pub fn filter_damage(attacker_kind: u32, damage: i32, counter: i32) -> (HitTreatment, i32) {
    if attacker_kind == STUNNING_KIND {
        return (HitTreatment::STUN, damage.wrapping_mul(2));
    }
    let by_player = attacker_kind == 0;
    let damage = if counter != 0 {
        damage
    } else if damage != 0 || by_player {
        max_i32(1, damage)
    } else {
        0
    };
    (HitTreatment::default(), damage)
}

/// A hit: the hit table's reward, knock back, damage and counter; nothing for a hit that does
/// not count or does no damage. The counter loses health; the knock back is halved for a hit
/// that leaves health, and dropped for a hit that does not knock back unless it beats the
/// walker. A hit that shows sparks (and burns or freezes for the eggs); a hit during an attack on
/// a marker of contact shape 1 cancels the stomp. When a counter is spent the reaction follows
/// (with the reward of a beaten walker), and a hit that shows plays its sound.
///
/// # Panics
///
/// Without an attacker (Q-5b1-14), for a counter outside 0 to 2 (the original writes beside the
/// counters), and where the services do.
#[doc(alias = "func_80800294_sucoasterhit")]
pub fn on_hit<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    marker: MarkerId,
    attacker: Option<MarkerId>,
    hit: HitMatch,
) {
    let actor = actor_of(world, marker);
    let reward = world.hit_reward(hit);
    let mut knock_back = world.hit_knock_back(hit);
    let facts = HitFacts {
        reward,
        damage: world.hit_damage(hit),
        counter: world.hit_health_counter(hit),
    };
    let counter = facts.counter;
    let attacker = attacker.expect("a hit has an attacker");
    if !hit_counts(world, attacker, hit) {
        return;
    }
    let attacker_kind = world.framework().markers.get(attacker).packed.kind();
    let (treatment, damage) = filter_damage(attacker_kind, facts.damage, counter);
    if damage == 0 {
        return;
    }
    let loss = if treatment.has(HitTreatment::PLAIN_LOSS) {
        damage
    } else {
        100 / damage
    };
    lower_health(world, actor, counter, loss);
    let left = world.actors().get(actor).health[counter as usize];
    if left != 0 && !treatment.has(HitTreatment::PLAIN_LOSS) && damage >= 2 {
        knock_back /= 2;
    }
    let beaten = counter == 2 && left == 0;
    if treatment.has(HitTreatment::NO_KNOCK_BACK) && !beaten {
        knock_back = 0;
    }
    if knock_back != 0 {
        knock_back_from(world, actor, attacker, knock_back);
    }
    let shows = !treatment.has(HitTreatment::NO_SHOW) || beaten;
    if shows {
        show_hit(world, actor, attacker, counter);
    }
    let own = marker_of(world, actor);
    if state_of(world, actor) == state::ATTACK
        && world.framework().markers.get(own).contact_kind() == 1
    {
        world.spawn_custom_hit_sparks(actor);
        part_mut::<W, S>(world, actor)
            .flags
            .set_stomp_cancelled(true);
    }
    if let Some(counter) = settle_counters(world, actor, counter) {
        if counter == 2 && facts.reward != 0 && world.drops_reward(actor) {
            drop_reward(world, actor, marker, facts.reward);
        }
        react::<W, S>(world, marker, Some(attacker), counter);
    }
    if shows {
        let sound = world.content().enemies.walker_hit.hit_sound;
        play_hit_sound(world, actor, sound);
    }
}

/// The reaction to a spent counter: a touch, an attack or a shot by the counter; nothing for
/// another.
fn react<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    marker: MarkerId,
    attacker: Option<MarkerId>,
    counter: i32,
) {
    match counter {
        0 => {
            on_touched::<W, S>(world, marker, attacker);
        }
        1 => {
            on_struck::<W, S>(world, marker, attacker);
        }
        2 => {
            on_shot::<W, S>(world, marker, attacker);
        }
        _ => {}
    }
}

/// Knocks the walker back away from the attacker: along the way an egg or a player moves (a
/// still player's facing), else away from the attacker's position, give or take 30 degrees;
/// the walker then faces the attacker.
fn knock_back_from<W: WalkerWorld>(
    world: &mut W,
    actor: ActorIndex,
    attacker: MarkerId,
    strength: i32,
) {
    let (source, velocity) = if is_egg(world, attacker) {
        let egg = actor_of(world, attacker);
        (world.previous_position(egg), world.last_move(egg))
    } else if world.framework().markers.get(attacker).packed.kind() == 0 {
        let player = world.framework().markers.get(attacker).player();
        let (source, _) = world.first_hit_sphere(player);
        let mut velocity = world.velocity_of(player);
        if length_squared(&velocity) < STILL_PLAYER_SPEED_SQUARED {
            let yaw = world.yaw_of(player);
            set_xz_direction(&mut velocity, yaw, STILL_PLAYER_SPEED);
        }
        (source, velocity)
    } else {
        (prop_position_f32(world, attacker), Vec3::default())
    };
    let away = yaw_between_points(&source, &world.actors().get(actor).position);
    let along = yaw_of_xz_vector(&velocity).unwrap_or(away) + world.next_float_in(-30.0, 30.0);
    let heading = normalize_degrees(along);
    world.set_bounce_yaw(heading);
    world.set_bounce_angle(heading);
    world.start_bounce(strength.wrapping_add(KNOCK_BACK_ROW_BASE) as usize, actor);
    let body = world.actors_mut().get_mut(actor);
    body.target_yaw = normalize_degrees(heading + 180.0);
    body.rotation.y = body.target_yaw;
}

/// The looped sound of a cue: on, it is made (with the cue's sound, volume and pitch, varied a
/// little) and restarted at the walker; off, it is finished. Nothing for a cue the kind has no
/// sound for. A frame whose script hands out no source draws the pitch and starts nothing.
#[doc(alias = "func_80800870_sucoasterhit")]
pub fn update_cue_loop<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    cue: WalkerCue,
    on: bool,
) {
    let sound = *row_of::<W, S>(world, actor).cue(cue);
    if sound.sound == 0 {
        return;
    }
    let position = world.actors().get(actor).position;
    if !on {
        if let Some(source) = world.actors().get(actor).loop_sound {
            world.finish_source(source);
            world.actors_mut().get_mut(actor).loop_sound = None;
        }
        return;
    }
    if world.actors().get(actor).loop_sound.is_none() {
        let script = world.content().enemies.walker_hit.dizzy_sound;
        let source = world.run_sound_script(None, Some(&position), Some(script));
        world.actors_mut().get_mut(actor).loop_sound = source;
        // The pitch is drawn without a source too; the setters do nothing for `NONE`.
        let pitch = world.next_float_in(-0.05, 0.05) + f32::from(sound.pitch) * (1.0 / 256.0);
        let source = source.unwrap_or(SourceId::NONE);
        world.set_source_sound(source, i32::from(sound.sound));
        world.set_source_volume(source, sound.volume as u32);
        world.set_source_pitch(source, pitch);
    }
    if let Some(source) = world.actors().get(actor).loop_sound {
        world.run_sound_script(Some(source), Some(&position), None);
        world.play_source(Some(source));
    }
}

/// The frame of the stunned state: a renewed stun starts the timer again; the dizzy sound runs
/// while the walker is stunned. Over, the animation runs again and the walker strolls (`true`);
/// else it jitters, keeps the players out and shows its ring (`false`).
#[doc(alias = "sucoasterhit_entrypoint_1")]
pub fn update_stunned<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let renewed = part::<W, S>(world, actor).flags.stun_renewed();
    let dizzy = renewed || world.actors().get(actor).timer > 0.0;
    if renewed {
        world.actors_mut().get_mut(actor).timer = STUN_SECONDS;
    }
    part_mut::<W, S>(world, actor).flags.set_stun_renewed(false);
    update_cue_loop::<W, S>(world, actor, WalkerCue::Dizzy, dizzy);
    if !dizzy {
        world.actors_mut().get_mut(actor).freeze_animation(false);
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::RECOVERED);
        return true;
    }
    let dx = if world.frame_masked(1) != 0 {
        -STUN_JITTER
    } else {
        STUN_JITTER
    };
    world.actors_mut().get_mut(actor).position.x += dx;
    let dz = if world.frame_masked(1) != 0 {
        STUN_JITTER
    } else {
        -STUN_JITTER
    };
    world.actors_mut().get_mut(actor).position.z += dz;
    keep_players_out::<W, S>(world, actor);
    emit_stun_ring::<W, S>(world, actor);
    false
}

/// The stun ring: particles from points on the walker's hit volumes towards its centre (the
/// cursor of the points is the part's); whether the volumes gave a count of 0 or more.
#[doc(alias = "func_80800AEC_sucoasterhit")]
pub fn emit_stun_ring<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let mut cursor = i32::from(part::<W, S>(world, actor).stun_cursor);
    let mut points = [Vec3::default(); 20];
    let count = world.surface_points(actor, &mut points[..STUN_RING_POINTS], 1, &mut cursor);
    part_mut::<W, S>(world, actor).stun_cursor = cursor as u8;
    if count > 0 {
        let data = world.content().enemies.walker_hit.clone();
        let mut centre = Vec3::default();
        world.sphere_centre(actor, Some(&mut centre));
        let emitter = world.slot_emitter(STUN_RING_SLOT);
        world.run_particle_script(emitter, None, None, 1.0, data.stun_ring_emitter);
        for point in points.iter().take(count as usize) {
            world.run_particle_script(
                emitter,
                Some(point),
                Some(&centre),
                1.0,
                data.stun_ring_particle,
            );
        }
    }
    count >= 0
}

/// The stomp of a kind whose attack stomps: a camera shake, a rumble of the first controller
/// and of the player near the walker, and [`Message::STOMPED`] to the walker itself.
#[doc(alias = "sucoasterhit_entrypoint_2")]
pub fn stomp<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !row_of::<W, S>(world, actor).options.stomps() {
        return;
    }
    let position = world.actors().get(actor).position;
    world.start_shake_at(ShakeAxis::UP, 12.0, 0.85, &position);
    world.request_constant(0, 1.5, 0.4);
    world.rumble(actor, 1.5, 0.6);
    send_message(world, actor, Message::STOMPED, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_damage_filter_doubles_stuns_and_floors_the_first_counter() {
        let plain = HitTreatment::default();
        for (kind, damage, counter, expected) in [
            (STUNNING_KIND, 3, 0, (HitTreatment::STUN, 6)),
            (STUNNING_KIND, i32::MAX, 2, (HitTreatment::STUN, -2)),
            (0, 0, 0, (plain, 1)),
            (0, -5, 0, (plain, 1)),
            (0x100, 0, 0, (plain, 0)),
            (0x100, -5, 0, (plain, 1)),
            (0x100, 7, 0, (plain, 7)),
            (0x100, 0, 1, (plain, 0)),
            (0, -5, 2, (plain, -5)),
        ] {
            assert_eq!(
                filter_damage(kind, damage, counter),
                expected,
                "{kind:#x} {damage} {counter}"
            );
        }
        assert!(HitTreatment::STUN.has(HitTreatment::NO_SHOW));
        assert!(!plain.has(HitTreatment::PLAIN_LOSS));
    }
}
