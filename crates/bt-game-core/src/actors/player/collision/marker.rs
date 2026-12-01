//! The player's marker (`PlayerMarker`) and its handlers.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the block's getters and the setter (`func_8008E92C`,
//! `func_8008E938`, `func_8008E9A0`, `func_8008E9AC`) and the two functions that switch the marker's
//! collision bit (`func_8008E944`, `func_8008E95C`). Wave 4c's rest ports the marker's making and
//! freeing (`func_8008E618`, `func_8008E6BC`), its per-frame test against the other markers
//! (`func_8008E6F0`, `func_8008E530`), the hit handler (`func_8008E9E4`) with the table that names
//! it (`func_8008ED70`) and the collidable getter (`func_8008E974`).
//!
//! The services the functions ask of other modules (the marker grid, the sphere queries, the
//! combat's hit table, the party, the state machine) are the methods of [`ContactWorld`]: a narrow
//! trait the adapter implements and logs (D-4b-5; the plan's `ContactBounds` is the wide form).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::handlers::{HitMatch, MarkerHandlers};
use crate::actors::framework::markers::{HandlersRef, MarkerId, Markers};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::collision::hit_spheres::{BoneWorld, hit_sphere_position};
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::HitSource;
use crate::actors::player::{
    ControlMask, InterruptId, PartyMode, PlayerFlagId, PlayerSlot, PlayersState, TransformationId,
};
use crate::world::manager::MapOptions;
use bt_core::math::scalar::clamp_i32;
use bt_core::math::vec3::Vec3;

/// T1. The player's marker (+0x0C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerMarker {
    pub marker: Option<MarkerId>,
    pub carried_item: i32,
    pub sphere_radii: [i32; 3],
    pub hit_sphere: Option<u8>,
}

impl PlayerMarker {
    /// The sphere of the hit being handled; `None` when no hit is being handled (the original's -1;
    /// `func_8008E92C`).
    #[doc(alias = "func_8008E92C")]
    pub fn hit_sphere(&self) -> Option<u8> {
        self.hit_sphere
    }

    /// The framework's marker that stands for the player (`func_8008E938`).
    #[doc(alias = "func_8008E938")]
    #[doc(alias = "func_800F53A4")]
    pub fn marker(&self) -> Option<MarkerId> {
        self.marker
    }

    /// Stores the item the player carries (`func_8008E9A0`).
    #[doc(alias = "func_8008E9A0")]
    pub fn set_carried_item(&mut self, item: i32) {
        self.carried_item = item;
    }

    /// The item the player carries (`func_8008E9AC`).
    #[doc(alias = "func_8008E9AC")]
    pub fn carried_item(&self) -> i32 {
        self.carried_item
    }
}

impl PlayerMarker {
    /// Sets or clears the collidable bit (bit 9 of the flags) of the player's marker in the pool
    /// (the body of `func_8008E944` and `func_8008E95C`).
    ///
    /// # Panics
    ///
    /// If the player has no marker: the original reads the marker's flags through the block's first
    /// word, which is NULL until the lifecycle makes the marker (glitch candidate: a NULL read).
    pub fn set_collidable(&self, markers: &mut Markers, collidable: bool) {
        let marker = self.marker.unwrap_or_else(|| {
            panic!("the player has no marker to switch the collision of (the original reads through NULL)")
        });
        markers.get_mut(marker).packed.set_collidable(collidable);
    }
}

/// Makes the player's marker not collidable: clears bit 9 of its flags (`func_8008E944`).
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E944")]
pub fn disable_marker_collision<W: PlayersState + ActorWorld>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player).marker;
    block.set_collidable(world.markers_mut(), false);
}

/// Makes the player's marker collidable: sets bit 9 of its flags (`func_8008E95C`).
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E95C")]
pub fn enable_marker_collision<W: PlayersState + ActorWorld>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player).marker;
    block.set_collidable(world.markers_mut(), true);
}

impl PlayerMarker {
    /// Whether the player's marker is collidable (the body of `func_8008E974`).
    ///
    /// # Panics
    ///
    /// If the player has no marker (see [`PlayerMarker::set_collidable`]).
    pub fn is_collidable(&self, markers: &Markers) -> bool {
        let marker = self.marker.unwrap_or_else(|| {
            panic!("the player has no marker to read the collision of (the original reads through NULL)")
        });
        markers.get(marker).packed.collidable()
    }
}

/// What the contact functions ask of the rest of the game: the marker grid and the sphere queries
/// of the collision, the combat's hit table (`_glhittableDll`), the party, the state machine and
/// the player's other services. One narrow trait, one method for each original function called,
/// so that the oracle can stub each at its address (INTERFACE §5.1; the plan's `ContactBounds` is
/// the wide form of the same list). The concrete `World` implements it by forwarding.
pub trait ContactWorld: BoneWorld {
    /// `func_800EBFD4` with the model flag set and the kind 0: makes a marker in the cube grid.
    fn create_marker(&mut self, position: &Vec3) -> MarkerId;
    /// `func_800EBFF4`. Frees a marker.
    fn free_marker(&mut self, marker: MarkerId);
    /// `func_800EC0EC`. Moves a marker to a position of floats.
    fn move_marker(&mut self, marker: MarkerId, position: &Vec3);
    /// `func_800CB840` with the mode 1. The collision's querier becomes the player's slot.
    fn begin_sphere_query(&mut self, player: PlayerSlot);
    /// `func_800CDBA8`. The markers that the spheres touch; their number.
    fn markers_hit_by_spheres(&mut self, asker: MarkerId, centres: &[Vec3], radii: &[f32])
    -> usize;
    /// `func_800CDFA8`. The marker of a hit and the sphere that touched it.
    fn marker_hit(&mut self, index: usize) -> (Option<MarkerId>, u8);
    /// `func_800CB870`. Nobody asks the collision any more.
    fn end_sphere_query(&mut self);
    /// `_bsfirstp_entrypoint_14` (4d). The first-person state's step that touches the other players.
    fn touch_other_players(&mut self, player: PlayerSlot);
    /// `func_800EB210` with the slot 0. Tells the handlers of a marker of a touch.
    fn dispatch_touch(&mut self, marker: MarkerId, other: MarkerId);
    /// `_chbounce_entrypoint_10`. Whether the actor's bounce is flying and young.
    fn bounce_is_fresh(&mut self, actor: ActorIndex) -> bool;
    /// `_glhittableDll_entrypoint_4` (L9). The hit table's row for a player's marker and another one.
    fn match_hit(&mut self, player_marker: MarkerId, other: MarkerId) -> HitMatch;
    /// `_glhittableDll_entrypoint_2` (L9). Whether the hit is a cell's.
    fn hit_is_cell(&mut self, hit: HitMatch) -> bool;
    /// `_glhittableDll_entrypoint_8` (L9). The damage the hit does to a player.
    fn hit_player_damage(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_3` (L9). Lets the hit table settle the hit; whether it did.
    fn resolve_matched_hit(
        &mut self,
        player_marker: MarkerId,
        other: MarkerId,
        hit: HitMatch,
    ) -> bool;
    /// `_glhittableDll_entrypoint_5` (L9). The kind of response a hit makes the player show.
    fn hit_player_response(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_6` (L9). Which of the hitter's health counters decides (-1: none).
    fn hit_health_counter(&mut self, hit: HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_9` (L9). The damage of the hit.
    fn hit_damage(&mut self, hit: HitMatch) -> i32;
    /// `func_8008DAA8`. Whether the player is the main player.
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F54E4`. The main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5410`. The player's transformation.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F6D24`. Whether a control lock is on the player.
    fn is_locked(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F8B88`. The party's mode.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_800EA068`. Whether the map's record has the options.
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// `func_800D3948`. Whether the game runs in multiplayer.
    fn in_multiplayer(&mut self) -> bool;
    /// `func_800F6774`. Whether nothing keeps the player from interacting.
    fn can_interact(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F9184`. Whether the section's flags were not reset yet.
    fn talk_allowed(&mut self) -> bool;
    /// `func_800F424C`. Whether the actors may notice the player.
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6C1C`. Whether the player's state has an interrupt hook.
    fn state_has_interrupt_hook(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A17A8`. Changes the player's health by a (negative: damage) amount.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `func_8009E7C8`. Delivers an interrupt to the player's state.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800F76B0`. The interrupt 0x24: a push without damage from a marker.
    fn push(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800F79DC`. The interrupt 0x20: a hit of a kind that costs health.
    fn hit(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;
    /// `_bamotor_entrypoint_1` and its siblings. Rumble on the player's controller.
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
    /// `func_80106790`. The actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_8010108C`. Sends an actor a message with an argument; the reply of its kind's hook (-1:
    /// the actor takes no messages).
    fn send_actor_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;
    /// `func_80100368`, the first flag word of the descriptor it hands out (+0x24).
    fn actor_kind_flags(&mut self, actor: ActorIndex) -> u32;
    /// `func_801096C8`. A flash at the model's centre of an actor without sparks.
    fn spawn_hit_flash_only(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
}

/// The map options the contact test asks (the original's literals): a split-screen map, the options
/// the first-person step needs.
const SPLIT_SCREEN_MAP: MapOptions = MapOptions(0x20);
const FIRST_PERSON_MAP_OPTION: MapOptions = MapOptions(0x8);
const FIRST_PERSON_MAP_OPTION_2: MapOptions = MapOptions(0x4000);
/// The player flag the first-person step needs (`baflag_isTrue(player, 0x3B)`).
const FIRST_PERSON_FLAG: PlayerFlagId = PlayerFlagId(0x3B);
/// The player flag the marker's test clears and a hit sets (`baflag_clear(player, 8)`).
const HIT_FLAG: PlayerFlagId = PlayerFlagId(8);
/// The message the hit handler sends the hitter: the reply picks the kind of push or hit.
const HIT_REPLY_MESSAGE: Message = Message(0x50);
/// The interrupt of the unnoticed hit (an interrupt without a push or a hit).
const HIT_INTERRUPT: InterruptId = InterruptId(0x72);
/// The kind flags (bits 24 and 25) of a hitter that flashes when it hits the player.
const FLASHES_ON_HIT: u32 = 0x300_0000;
/// The health the damage 3 takes: a fixed large loss.
const FIXED_LOSS_DAMAGE: i32 = 3;
const FIXED_LOSS: i32 = -999;
/// The party mode in which Kazooie's contact test depends on the lock.
const PARTY_MODE_SWAP: PartyMode = PartyMode(3);

/// Makes the player's marker in the cube grid and fills it: the trigger bit, the table of handlers
/// of the player and the player's slot; clears the player's flag 8 and the sphere of the hit being
/// handled (`func_8008E618`).
#[doc(alias = "func_8008E618")]
pub fn create_player_marker<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let position = world.player(player).position.get();
    let marker = world.create_marker(&position);
    world.player_mut(player).marker.marker = Some(marker);
    let entry = world.markers_mut().get_mut(marker);
    entry.packed.set_touches_triggers(true);
    entry.handlers = Some(HandlersRef::PLAYER);
    entry.set_actor_index(ActorIndex(player.index()));
    let state = world.player_mut(player);
    state.flags.clear(HIT_FLAG);
    state.marker.hit_sphere = None;
}

/// Frees the player's marker and forgets it (`func_8008E6BC`).
///
/// # Panics
///
/// If the player has no marker (the original frees the marker its block's first word names).
#[doc(alias = "func_8008E6BC")]
pub fn free_player_marker<W: PlayersState + ContactWorld>(world: &mut W, player: PlayerSlot) {
    let marker = world.player(player).marker.marker.unwrap_or_else(|| {
        panic!("the player has no marker to free (the original reads through NULL)")
    });
    world.free_marker(marker);
    world.player_mut(player).marker.marker = None;
}

/// Whether the player's marker is collidable (`func_8008E974`).
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::is_collidable`]).
#[doc(alias = "func_8008E974")]
pub fn marker_collidable<W: PlayersState + ActorWorld>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).marker.is_collidable(world.markers())
}

/// The table of the player's marker's handlers: only the hit hook is set (`func_8008ED70`; the
/// original hands out the address of the table `D_80117CAC`).
#[doc(alias = "func_8008ED70")]
pub fn player_marker_handlers<W: PlayersState + ActorWorld + ContactWorld>() -> MarkerHandlers<W> {
    MarkerHandlers {
        hit: Some(player_hit::<W>),
        ..MarkerHandlers::default()
    }
}

/// Moves the player's marker to the player and tests the player's hit spheres against the other
/// markers (`func_8008E6F0`): not at all for a marker that is not collidable or a control mask that
/// does not allow the marker's hits.
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E6F0")]
pub fn update_player_marker<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let state = world.player(player);
    let position = state.position.get();
    let block = state.marker;
    let marker = block.marker.unwrap_or_else(|| {
        panic!("the player has no marker to move (the original reads through NULL)")
    });
    world.move_marker(marker, &position);
    world.player_mut(player).flags.clear(HIT_FLAG);
    if !marker_collidable(world, player) {
        return;
    }
    if !world
        .player(player)
        .control_mask
        .allows(ControlMask::MARKER_HITS)
    {
        return;
    }
    if hit_test_wanted(world, player) {
        test_sphere_hits(world, player);
    }
}

/// Whether the player's marker is to be tested now: always on a split-screen map (after the
/// first-person step, when the map and the player's flag want it), else for the main player, or
/// when the main player is the first-person form, the clockwork Kazooie or Kazooie in the swapping
/// party, unless a control lock is on the main player.
fn hit_test_wanted<W: PlayersState + ContactWorld>(world: &mut W, player: PlayerSlot) -> bool {
    if world.map_has(SPLIT_SCREEN_MAP) {
        let first = world.map_has(FIRST_PERSON_MAP_OPTION);
        let second = world.map_has(FIRST_PERSON_MAP_OPTION_2);
        let flag = world.player(player).flags.get(FIRST_PERSON_FLAG) != 0;
        if first && second && flag {
            world.touch_other_players(player);
        }
        return true;
    }
    if world.is_controlled(player) {
        return true;
    }
    let main = world.main_player();
    let form = world.transformation_of(main);
    if form == TransformationId::FIRST_PERSON {
        return true;
    }
    let clockwork = form == TransformationId::CLOCKWORK_KAZOOIE;
    if form == TransformationId::KAZOOIE {
        if world.party_mode() != PARTY_MODE_SWAP {
            return false;
        }
    } else if !clockwork {
        return false;
    }
    !world.is_locked(main)
}

/// Tests the player's hit spheres, up to the first one without a radius, against the other markers
/// and offers each hit to [`offer_contact`], with the sphere that touched in the player's marker
/// block while it does.
fn test_sphere_hits<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    world.begin_sphere_query(player);
    let mut centres = [Vec3::ZERO; 3];
    let mut radii = [0.0_f32; 3];
    let mut count = 0;
    while count < 3 {
        let radius = world.player(player).hit_spheres.radius(count);
        if radius == 0.0 {
            break;
        }
        radii[count] = radius;
        centres[count] = hit_sphere_position(world, player, count);
        count += 1;
    }
    let marker = world
        .player(player)
        .marker
        .marker
        .expect("the marker was moved above");
    let hits = world.markers_hit_by_spheres(marker, &centres[..count], &radii[..count]);
    for index in 0..hits {
        let (other, sphere) = world.marker_hit(index);
        world.player_mut(player).marker.hit_sphere = Some(sphere);
        let other = other.unwrap_or_else(|| {
            panic!("the collision names a hit without a marker (the original passes NULL on)")
        });
        offer_contact(world, player, other);
    }
    world.end_sphere_query();
    world.player_mut(player).marker.hit_sphere = None;
}

/// Offers another marker's contact to the player (`func_8008E530`): not for an actor that is to be
/// deleted, nor for one that bounces and whose bounce is young; the hit table settles the hit if it
/// can (a player nobody notices takes no damage from a cell); else the other marker's handlers hear
/// of a touch.
///
/// # Panics
///
/// If the player has no marker or the other marker's actor does not exist (see
/// [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E530")]
pub fn offer_contact<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    player: PlayerSlot,
    other: MarkerId,
) {
    if world.markers().get(other).has_actor() {
        let index = world.actor_of_marker(other);
        let actor = world.actors().get(index);
        if actor.lifecycle.pending_delete() {
            return;
        }
        let bounces = actor.presentation.bounces();
        if bounces && world.bounce_is_fresh(index) {
            return;
        }
    }
    let own = world.player(player).marker.marker.unwrap_or_else(|| {
        panic!("the player has no marker to offer a contact to (the original reads through NULL)")
    });
    let hit = world.match_hit(own, other);
    if !world.is_noticeable(player) && world.hit_is_cell(hit) && world.hit_player_damage(hit) != 0 {
        return;
    }
    if !world.resolve_matched_hit(own, other, hit) {
        world.dispatch_touch(other, own);
    }
}

/// What the player's hit handler does with a hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HitResponse {
    /// An interrupt that knows the hitter's marker.
    Interrupt = 0,
    /// A push without damage.
    Push = 1,
    /// A hit that costs health.
    Hit = 2,
}

/// The response to a hit and the kind of response the hit table named (`func_8008E9E4`'s first
/// half): a response of 1 to 5 is a hit with one damage less, one of 7 to 11 is a push if the hit's
/// damage is below 2 or the hitter's health counter the table names is not 0.
fn hit_response<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    hitter: ActorIndex,
    hit: HitMatch,
    damage: &mut i32,
) -> (HitResponse, i32) {
    let mut response = HitResponse::Interrupt;
    let kind = world.hit_player_response(hit);
    if (1..6).contains(&kind) {
        response = HitResponse::Hit;
        *damage = if *damage - 1 < 0 { 0 } else { *damage - 1 };
    }
    if (7..12).contains(&kind) {
        // The original asks the table for the counter twice (once to test it, once to index with
        // it), and so does the port: the oracle compares the calls.
        let strong = world.hit_damage(hit) < 2 || {
            if world.hit_health_counter(hit) == -1 {
                false
            } else {
                let counter = world.hit_health_counter(hit);
                let counter = usize::try_from(counter)
                    .ok()
                    .filter(|counter| *counter < 3)
                    .unwrap_or_else(|| {
                        panic!("the hit's health counter {counter} is beside the three counters")
                    });
                world.actors().get(hitter).health[counter] != 0
            }
        };
        if strong {
            response = HitResponse::Push;
        }
    }
    (response, kind)
}

/// The player was hit (`func_8008E9E4`; the hit hook of the player's table): the table names the
/// damage and the response, the player loses health if the game lets it, and the hit is an
/// interrupt, a push or a hit of the player's state, with a rumble.
///
/// # Panics
///
/// If the hit has no attacker (the original reads the marker's actor through NULL), or the hit
/// table names a health counter beside the hitter's three.
#[doc(alias = "func_8008E9E4")]
pub fn player_hit<W: PlayersState + ActorWorld + ContactWorld>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
    hit: HitMatch,
) {
    let other = other.unwrap_or_else(|| {
        panic!("the player's hit handler has no attacker marker (the original reads through NULL)")
    });
    let may_damage = (!world.in_multiplayer() || {
        let main = world.main_player();
        world.can_interact(main)
    }) && !world.talk_allowed();
    let mut damage = world.hit_player_damage(hit);
    let hitter = world.actor_of_marker(other);
    let slot = world.markers().get(marker).player();
    if world.hit_damage(hit) != 0 {
        world.player_mut(slot).flags.set(HIT_FLAG);
    }
    let vulnerable = world.player(slot).invulnerability.state() != 3;
    if !((vulnerable && world.state_has_interrupt_hook(slot)) || damage == 0) {
        return;
    }
    let (mut response, kind) = hit_response(world, hitter, hit, &mut damage);
    if damage != 0 && may_damage {
        if world.hit_player_damage(hit) == FIXED_LOSS_DAMAGE {
            world.change_health(slot, FIXED_LOSS);
        } else {
            world.change_health(slot, -damage);
        }
    }
    if world.health(slot) == 0 {
        response = HitResponse::Hit;
    }
    if response == HitResponse::Hit && !may_damage {
        return;
    }
    match response {
        HitResponse::Interrupt => {
            world.player_mut(slot).interrupt.set_marker(Some(other));
            world.send_interrupt(slot, HIT_INTERRUPT);
        }
        HitResponse::Push => {
            let mut reaction = clamp_i32(kind, 7, 11) - 7;
            reaction = reply_reaction(world, hitter, reaction, slot);
            world.push(slot, reaction + 8, HitSource::Marker(Some(other)));
            world.rumble(
                slot,
                RumbleRequest::Fading {
                    start: 0.8,
                    end: reaction as f32 + 0.2,
                    duration: 0.3,
                },
            );
        }
        HitResponse::Hit => {
            let mut reaction = clamp_i32(kind, 1, 5) - 1;
            reaction = reply_reaction(world, hitter, reaction, slot);
            world.hit(slot, reaction + 3, HitSource::Marker(Some(other)));
            world.rumble(
                slot,
                RumbleRequest::Fading {
                    start: 1.0,
                    end: reaction as f32 + 0.3,
                    duration: 0.5,
                },
            );
            if world.actor_kind_flags(hitter) & FLASHES_ON_HIT != 0 {
                let own = world.player(slot).marker.marker;
                world.spawn_hit_flash_only(hitter, own);
            }
        }
    }
}

/// Tells the hitter of the reaction (the message 0x50 with the reaction and the slot) and takes the
/// reaction its reply names, if the reply is above 0, clamped to 0 to 4.
fn reply_reaction<W: ContactWorld>(
    world: &mut W,
    hitter: ActorIndex,
    reaction: i32,
    slot: PlayerSlot,
) -> i32 {
    let argument = (reaction << 16) | (slot.0 & 0xFFFF);
    let reply = world.send_actor_message(hitter, HIT_REPLY_MESSAGE, argument);
    if reply > 0 {
        clamp_i32(reply - 1, 0, 4)
    } else {
        reaction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_sets_and_clears_bit_nine_of_the_markers_flags() {
        let mut markers = Markers::default();
        let block = PlayerMarker {
            marker: Some(MarkerId(7)),
            ..PlayerMarker::default()
        };
        block.set_collidable(&mut markers, true);
        assert_eq!(markers.get(MarkerId(7)).packed.0, 0x200);
        assert!(!markers.get(MarkerId(6)).packed.collidable());
        block.set_collidable(&mut markers, false);
        assert_eq!(markers.get(MarkerId(7)).packed.0, 0);
    }

    /// A world with a player in slot 2 that owns the marker 5 (step K0-E: the wrappers
    /// `func_8008E944` and `func_8008E95C` are reachable now that a player can be built).
    fn world_with_marker(marker: Option<MarkerId>) -> crate::actors::player::test_world::TestWorld {
        use crate::actors::player::{Player, PlayerSlot};
        let mut world = crate::actors::player::test_world::TestWorld::default();
        let mut player = Player::new(PlayerSlot(2));
        player.marker.marker = marker;
        world.players.slots[2] = Some(Box::new(player));
        world
    }

    #[test]
    fn the_world_switches_disable_and_enable_the_players_marker() {
        let mut world = world_with_marker(Some(MarkerId(5)));
        enable_marker_collision(&mut world, PlayerSlot(2));
        assert!(world.markers().get(MarkerId(5)).packed.collidable());
        assert!(!world.markers().get(MarkerId(4)).packed.collidable());
        disable_marker_collision(&mut world, PlayerSlot(2));
        assert!(!world.markers().get(MarkerId(5)).packed.collidable());
        enable_marker_collision(&mut world, PlayerSlot(2));
        enable_marker_collision(&mut world, PlayerSlot(2));
        assert_eq!(world.markers().get(MarkerId(5)).packed.0, 0x200);
    }

    #[test]
    #[should_panic(expected = "the player has no marker to switch the collision of")]
    fn the_world_switch_of_a_player_without_a_marker_panics() {
        disable_marker_collision(&mut world_with_marker(None), PlayerSlot(2));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to switch the collision of")]
    fn a_player_without_a_marker_reads_through_null() {
        PlayerMarker::default().set_collidable(&mut Markers::default(), true);
    }

    #[test]
    fn the_getters_hand_out_the_blocks_words() {
        let mut block = PlayerMarker {
            hit_sphere: Some(2),
            ..PlayerMarker::default()
        };
        block.set_carried_item(-5);
        assert_eq!(block.carried_item(), -5);
        assert_eq!(block.hit_sphere(), Some(2));
        assert_eq!(block.marker(), None);
    }

    use crate::actors::player::test_world::TestWorld;

    // `BoneWorld for TestWorld` is the tests of `hit_spheres` (one impl serves both).

    /// What the few services the unit tests use answer.
    #[derive(Default)]
    struct Script {
        hits: usize,
        hit: (Option<MarkerId>, u8),
        kind: i32,
        strength: i32,
        counter: i32,
        calls: Vec<&'static str>,
        /// The hit sphere of the player's marker block at each offered contact.
        seen: Vec<Option<u8>>,
    }

    thread_local! {
        static SCRIPT: std::cell::RefCell<Script> = std::cell::RefCell::default();
    }

    fn script(set: impl FnOnce(&mut Script)) {
        SCRIPT.with(|s| {
            *s.borrow_mut() = Script::default();
            set(&mut s.borrow_mut());
        });
    }

    /// The services no unit test of this module reaches: the oracle (`actors_player_collision_contact`)
    /// runs the functions against the original with every service stubbed, so that the unit tests
    /// here only cover what it cannot: the glitch candidates that stop before the first service.
    impl ContactWorld for TestWorld {
        fn create_marker(&mut self, _position: &Vec3) -> MarkerId {
            unreachable!("the unit tests' world has no create_marker")
        }
        fn free_marker(&mut self, _marker: MarkerId) {
            unreachable!("the unit tests' world has no free_marker")
        }
        fn move_marker(&mut self, _marker: MarkerId, _position: &Vec3) {
            unreachable!("the unit tests' world has no move_marker")
        }
        fn begin_sphere_query(&mut self, _player: PlayerSlot) {
            SCRIPT.with(|s| s.borrow_mut().calls.push("begin"));
        }
        fn markers_hit_by_spheres(
            &mut self,
            _asker: MarkerId,
            _centres: &[Vec3],
            _radii: &[f32],
        ) -> usize {
            SCRIPT.with(|s| s.borrow().hits)
        }
        fn marker_hit(&mut self, _index: usize) -> (Option<MarkerId>, u8) {
            SCRIPT.with(|s| s.borrow().hit)
        }
        fn end_sphere_query(&mut self) {
            SCRIPT.with(|s| s.borrow_mut().calls.push("end"));
        }
        fn touch_other_players(&mut self, _player: PlayerSlot) {
            unreachable!("the unit tests' world has no touch_other_players")
        }
        fn dispatch_touch(&mut self, _marker: MarkerId, _other: MarkerId) {
            unreachable!("the unit tests' world has no dispatch_touch")
        }
        fn bounce_is_fresh(&mut self, _actor: ActorIndex) -> bool {
            unreachable!("the unit tests' world has no bounce_is_fresh")
        }
        fn match_hit(&mut self, _player_marker: MarkerId, _other: MarkerId) -> HitMatch {
            let sphere = self.players.slots[2]
                .as_ref()
                .expect("player")
                .marker
                .hit_sphere;
            SCRIPT.with(|s| s.borrow_mut().seen.push(sphere));
            HitMatch(0)
        }
        fn hit_is_cell(&mut self, _hit: HitMatch) -> bool {
            unreachable!("the unit tests' world has no hit_is_cell")
        }
        fn hit_player_damage(&mut self, _hit: HitMatch) -> i32 {
            unreachable!("the unit tests' world has no hit_player_damage")
        }
        fn resolve_matched_hit(
            &mut self,
            _player_marker: MarkerId,
            _other: MarkerId,
            _hit: HitMatch,
        ) -> bool {
            true
        }
        fn hit_player_response(&mut self, _hit: HitMatch) -> i32 {
            SCRIPT.with(|s| s.borrow().kind)
        }
        fn hit_health_counter(&mut self, _hit: HitMatch) -> i32 {
            SCRIPT.with(|s| s.borrow().counter)
        }
        fn hit_damage(&mut self, _hit: HitMatch) -> i32 {
            SCRIPT.with(|s| s.borrow().strength)
        }
        fn is_controlled(&mut self, _player: PlayerSlot) -> bool {
            unreachable!("the unit tests' world has no is_controlled")
        }
        fn main_player(&mut self) -> PlayerSlot {
            unreachable!("the unit tests' world has no main_player")
        }
        fn transformation_of(&mut self, _player: PlayerSlot) -> TransformationId {
            unreachable!("the unit tests' world has no transformation_of")
        }
        fn is_locked(&mut self, _player: PlayerSlot) -> bool {
            unreachable!("the unit tests' world has no is_locked")
        }
        fn party_mode(&mut self) -> PartyMode {
            unreachable!("the unit tests' world has no party_mode")
        }
        fn map_has(&mut self, _options: MapOptions) -> bool {
            unreachable!("the unit tests' world has no map_has")
        }
        fn in_multiplayer(&mut self) -> bool {
            unreachable!("the unit tests' world has no in_multiplayer")
        }
        fn can_interact(&mut self, _player: PlayerSlot) -> bool {
            unreachable!("the unit tests' world has no can_interact")
        }
        fn talk_allowed(&mut self) -> bool {
            unreachable!("the unit tests' world has no talk_allowed")
        }
        fn is_noticeable(&mut self, _player: PlayerSlot) -> bool {
            true
        }
        fn state_has_interrupt_hook(&mut self, _player: PlayerSlot) -> bool {
            unreachable!("the unit tests' world has no state_has_interrupt_hook")
        }
        fn change_health(&mut self, _player: PlayerSlot, _delta: i32) {
            unreachable!("the unit tests' world has no change_health")
        }
        fn health(&mut self, _player: PlayerSlot) -> i32 {
            unreachable!("the unit tests' world has no health")
        }
        fn send_interrupt(&mut self, _player: PlayerSlot, _interrupt: InterruptId) {
            unreachable!("the unit tests' world has no send_interrupt")
        }
        fn push(&mut self, _player: PlayerSlot, _kind: i32, _from: HitSource<'_>) -> bool {
            unreachable!("the unit tests' world has no push")
        }
        fn hit(&mut self, _player: PlayerSlot, _kind: i32, _from: HitSource<'_>) -> bool {
            unreachable!("the unit tests' world has no hit")
        }
        fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
            unreachable!("the unit tests' world has no rumble")
        }
        fn actor_of_marker(&mut self, _marker: MarkerId) -> ActorIndex {
            unreachable!("the unit tests' world has no actor_of_marker")
        }
        fn send_actor_message(
            &mut self,
            _actor: ActorIndex,
            _message: Message,
            _argument: i32,
        ) -> i32 {
            unreachable!("the unit tests' world has no send_actor_message")
        }
        fn actor_kind_flags(&mut self, _actor: ActorIndex) -> u32 {
            unreachable!("the unit tests' world has no actor_kind_flags")
        }
        fn spawn_hit_flash_only(&mut self, _actor: ActorIndex, _attacker: Option<MarkerId>) {
            unreachable!("the unit tests' world has no spawn_hit_flash_only")
        }
    }

    fn marker_world(marker: Option<MarkerId>) -> TestWorld {
        world_with_marker(marker)
    }

    #[test]
    #[should_panic(expected = "the player's hit handler has no attacker marker")]
    fn a_hit_without_an_attacker_reads_through_null() {
        let mut world = marker_world(Some(MarkerId(5)));
        player_hit(&mut world, MarkerId(5), None, HitMatch(0));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to move")]
    fn updating_a_player_without_a_marker_reads_through_null() {
        update_player_marker(&mut marker_world(None), PlayerSlot(2));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to free")]
    fn freeing_a_player_without_a_marker_reads_through_null() {
        free_player_marker(&mut marker_world(None), PlayerSlot(2));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to offer a contact to")]
    fn offering_a_contact_to_a_player_without_a_marker_reads_through_null() {
        offer_contact(&mut marker_world(None), PlayerSlot(2), MarkerId(9));
    }

    #[test]
    fn the_collidable_getter_reads_the_markers_bit() {
        let mut world = marker_world(Some(MarkerId(5)));
        assert!(!marker_collidable(&world, PlayerSlot(2)));
        enable_marker_collision(&mut world, PlayerSlot(2));
        assert!(marker_collidable(&world, PlayerSlot(2)));
        disable_marker_collision(&mut world, PlayerSlot(2));
        assert!(!marker_collidable(&world, PlayerSlot(2)));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to read the collision of")]
    fn the_collidable_getter_of_a_player_without_a_marker_reads_through_null() {
        marker_collidable(&marker_world(None), PlayerSlot(2));
    }

    #[test]
    fn the_players_table_has_only_the_hit_hook() {
        let handlers = player_marker_handlers::<TestWorld>();
        assert!(handlers.hit.is_some());
        assert!(handlers.contact.iter().all(Option::is_none) && handlers.accepts_hit.is_none());
    }

    #[test]
    #[should_panic(
        expected = "the collision names a hit without a marker (the original passes NULL on)"
    )]
    fn a_hit_without_a_marker_is_passed_on_as_null() {
        let mut world = marker_world(Some(MarkerId(5)));
        let player = world.players.slots[2].as_mut().expect("player");
        player.hit_spheres.spheres[0].radius = 1.0;
        player.hit_spheres.spheres[0].anchor = Some(|_, _, _| Vec3::ZERO);
        script(|s| {
            s.hits = 1;
            s.hit = (None, 1);
        });
        test_sphere_hits(&mut world, PlayerSlot(2));
    }

    #[test]
    fn each_offered_contact_sees_the_sphere_that_touched() {
        let mut world = marker_world(Some(MarkerId(5)));
        let player = world.players.slots[2].as_mut().expect("player");
        player.hit_spheres.spheres[0].radius = 1.0;
        player.hit_spheres.spheres[0].anchor = Some(|_, _, _| Vec3::ZERO);
        script(|s| {
            s.hits = 2;
            s.hit = (Some(MarkerId(9)), 2);
        });
        test_sphere_hits(&mut world, PlayerSlot(2));
        assert_eq!(SCRIPT.with(|s| s.borrow().seen.clone()), [Some(2), Some(2)]);
    }

    #[test]
    fn the_sphere_test_ends_with_the_query_and_no_hit_sphere() {
        let mut world = marker_world(Some(MarkerId(5)));
        let player = world.players.slots[2].as_mut().expect("player");
        player.hit_spheres.spheres[0].radius = 1.0;
        player.hit_spheres.spheres[0].anchor = Some(|_, _, _| Vec3::ZERO);
        player.marker.hit_sphere = Some(1);
        script(|_| {});
        test_sphere_hits(&mut world, PlayerSlot(2));
        assert_eq!(SCRIPT.with(|s| s.borrow().calls.clone()), ["begin", "end"]);
        assert_eq!(world.player(PlayerSlot(2)).marker.hit_sphere, None);
    }

    fn response(kind: i32, strength: i32, counter: i32, damage: i32) -> (HitResponse, i32, i32) {
        let mut world = marker_world(Some(MarkerId(5)));
        world.framework.actors = crate::actors::framework::array::Actors::from_actors(vec![
            crate::actors::framework::array::Actor {
                health: [0, 4, 5],
                ..Default::default()
            },
        ]);
        script(|s| {
            s.kind = kind;
            s.strength = strength;
            s.counter = counter;
        });
        let mut damage = damage;
        let (response, kind) = hit_response(&mut world, ActorIndex(0), HitMatch(0), &mut damage);
        (response, kind, damage)
    }

    #[test]
    fn a_response_of_one_to_five_is_a_hit_with_one_damage_less() {
        assert_eq!(response(1, 0, -1, 3), (HitResponse::Hit, 1, 2));
        assert_eq!(response(5, 0, -1, 3), (HitResponse::Hit, 5, 2));
        assert_eq!(response(3, 0, -1, 0), (HitResponse::Hit, 3, 0));
        assert_eq!(response(6, 0, -1, 3), (HitResponse::Interrupt, 6, 3));
        assert_eq!(response(0, 0, -1, 3), (HitResponse::Interrupt, 0, 3));
    }

    #[test]
    fn a_response_of_seven_to_eleven_pushes_when_weak_or_the_counter_is_not_zero() {
        assert_eq!(response(7, 1, -1, 3), (HitResponse::Push, 7, 3));
        assert_eq!(response(11, 0, -1, 3), (HitResponse::Push, 11, 3));
        assert_eq!(response(11, 2, -1, 3), (HitResponse::Interrupt, 11, 3));
        assert_eq!(response(7, 2, -1, 3), (HitResponse::Interrupt, 7, 3));
        assert_eq!(response(12, 0, -1, 3), (HitResponse::Interrupt, 12, 3));
        assert_eq!(response(8, 2, 1, 3), (HitResponse::Push, 8, 3));
        assert_eq!(response(8, 2, 0, 3), (HitResponse::Interrupt, 8, 3));
        assert_eq!(response(8, 2, 2, 3), (HitResponse::Push, 8, 3));
    }

    #[test]
    #[should_panic(expected = "the hit's health counter 3 is beside the three counters")]
    fn a_health_counter_beside_the_three_reads_beside_the_block() {
        response(8, 2, 3, 3);
    }
}
