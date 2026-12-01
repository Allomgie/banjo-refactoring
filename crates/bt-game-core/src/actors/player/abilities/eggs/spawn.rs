//! The egg spawn (`EggSpawn`, `ba/egg/setup.c`) and the launch ways: stores the position, velocity
//! and kind of an egg and spawns the egg's actor one frame later; variants for the beak's shot,
//! the laying from the rear and the first person; the shot and lay sounds.
//!
//! Equivalence decisions:
//! - The spawn's hooks are deferred calls ([`DeferredHook`]) with the slot as their one word.
//! - `baeggsetup_entrypoint_2`, `_5` and `_6` call `func_80094C0C` (spend an egg) with the
//!   arguments of their own: the player and the kind are still in the registers.
//! - The one `match` over the kinds (`spawn_egg`) is the only place that names the launch
//!   functions of the kinds.
//! - The sound calls of the original (default pitch, volume and sound, then the pooled play) are
//!   one service call ([`FirstPersonServices::play_egg_sound`](super::super::first_person::FirstPersonServices::play_egg_sound)).

use crate::actors::framework::deferred::DeferredHook;
use crate::actors::player::abilities::eggs::clockwork;
use crate::actors::player::abilities::eggs::plain::{self, PlainEgg};
use crate::actors::player::abilities::eggs::proximity;
use crate::actors::player::abilities::first_person::FirstPersonBounds;
use crate::actors::player::{EggKind, PlayerSlot};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The pool the egg sounds play in.
const SOUND_POOL: i32 = 11;
/// The pool of the launch sound.
const LAUNCH_SOUND_POOL: i32 = 10;
/// The sound of a launched egg.
const LAUNCH_SOUND: i32 = 0x4A5;
/// The sound of a laid or shot egg of any kind.
const LAYING_SOUND: i32 = 0x42B;

/// U3 T5. +0x70 (0x28 bytes).
#[derive(Default)]
pub struct EggSpawn {
    pub origin: Vec3,
    pub position: Vec3,
    pub velocity: Vec3,
    pub kind: EggKind,
}

/// The two ways an egg leaves the player: laid on the ground in front of it, or fired in the line
/// of its aim (the launch functions of the egg kinds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchWay {
    /// The egg is laid: it bounces once and then rests.
    Laid,
    /// The egg is fired: it flies straight until it hits something.
    Fired,
}

/// Whether the player's clockwork egg is under the player's control: the player is not in a state
/// with the water trait (`func_80800008_baeggsetup`).
#[doc(alias = "func_80800008_baeggsetup")]
pub fn controls_clockwork<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    !world.in_water_state(player)
}

/// The launch function a kind spawns through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    /// The five plain kinds.
    Plain(PlainEgg),
    /// The clockwork egg.
    Clockwork,
    /// The proximity egg (fired only).
    Proximity,
}

/// Which launch the kind spawns through; none for a kind outside 1 to 7, and for the proximity
/// egg when laid (`baeggsetup_entrypoint_1`'s switch has no case 6).
pub fn launch_of(kind: EggKind, way: LaunchWay) -> Option<Launch> {
    match kind {
        EggKind::BLUE => Some(Launch::Plain(PlainEgg::Normal)),
        EggKind::FIRE => Some(Launch::Plain(PlainEgg::Fire)),
        EggKind::ICE => Some(Launch::Plain(PlainEgg::Ice)),
        EggKind::GRENADE => Some(Launch::Plain(PlainEgg::Grenade)),
        EggKind::GOLDEN => Some(Launch::Plain(PlainEgg::Golden)),
        EggKind::CLOCKWORK => Some(Launch::Clockwork),
        EggKind::PROXIMITY if way == LaunchWay::Fired => Some(Launch::Proximity),
        _ => None,
    }
}

/// Spawns the egg actor of the kind the way the launch functions of the kind do.
fn spawn_egg<W: FirstPersonBounds>(
    world: &mut W,
    slot: PlayerSlot,
    way: LaunchWay,
    kind: EggKind,
    origin: &Vec3,
    position: &Vec3,
    velocity: &Vec3,
) {
    match launch_of(kind, way) {
        Some(Launch::Plain(plain_kind)) => {
            plain::launch(world, plain_kind, way, origin, position, velocity, slot);
        }
        Some(Launch::Clockwork) => {
            world.prepare_clockwork(slot);
            let controllable = u32::from(controls_clockwork(world, slot));
            clockwork::launch(world, origin, position, velocity, slot, controllable);
        }
        Some(Launch::Proximity) => {
            proximity::launch(world, origin, position, velocity, slot);
        }
        None => {}
    }
}

/// The deferred spawn of a laid egg, from the block (`baeggsetup_entrypoint_1`).
#[doc(alias = "baeggsetup_entrypoint_1")]
pub fn spawn_laid_egg<W: FirstPersonBounds>(world: &mut W, words: &[u32]) {
    spawn_from_block(world, words, LaunchWay::Laid);
}

/// The deferred spawn of a fired egg, from the block (`baeggsetup_entrypoint_4`; the original
/// hands the block's three vectors to `baeggsetup_entrypoint_3`).
#[doc(alias = "baeggsetup_entrypoint_4")]
pub fn spawn_fired_egg<W: FirstPersonBounds>(world: &mut W, words: &[u32]) {
    spawn_from_block(world, words, LaunchWay::Fired);
}

fn spawn_from_block<W: FirstPersonBounds>(world: &mut W, words: &[u32], way: LaunchWay) {
    let slot = PlayerSlot(words[0] as i32);
    let block = &world.player(slot).egg_spawn;
    let (origin, position, velocity, kind) =
        (block.origin, block.position, block.velocity, block.kind);
    spawn_egg(world, slot, way, kind, &origin, &position, &velocity);
}

/// Spawns the egg of a kind now, with the vectors given (`baeggsetup_entrypoint_3`).
#[doc(alias = "baeggsetup_entrypoint_3")]
pub fn spawn_now<W: FirstPersonBounds>(
    world: &mut W,
    slot: PlayerSlot,
    kind: EggKind,
    origin: &Vec3,
    position: &Vec3,
    velocity: &Vec3,
) {
    spawn_egg(
        world,
        slot,
        LaunchWay::Fired,
        kind,
        origin,
        position,
        velocity,
    );
}

/// Stores the three vectors and the kind in the spawn block and defers the hook for the slot.
fn store_and_defer<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: EggKind,
    vectors: (&Vec3, &Vec3, &Vec3),
    hook: DeferredHook<W>,
) {
    let block = &mut world.player_mut(player).egg_spawn;
    block.origin = *vectors.0;
    block.position = *vectors.1;
    block.velocity = *vectors.2;
    block.kind = kind;
    defer_spawn_hook(world, player, hook);
}

/// Lays an egg from the rear: stores the vectors, spawns one frame later
/// (`baeggsetup_entrypoint_2`).
#[doc(alias = "baeggsetup_entrypoint_2")]
pub fn lay_egg<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: EggKind,
    height: f32,
    distance: f32,
) {
    world.spend_egg_of(player, kind);
    let block = world.player(player);
    let mut position = block.position.get();
    position.y += height;
    let origin = position;
    let mut rotation = block.rotation();
    rotation.y = normalize_degrees(rotation.y + 180.0);
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction(&mut velocity, rotation.y, distance);
    vec3::add_assign(&mut position, &velocity);
    rotation.y += world.rng_mut().next_unit() * 6.0 - 3.0;
    vec3::set_xz_direction(&mut velocity, rotation.y, 200.0);
    velocity.y = world.rng_mut().next_unit() * 20.0 + 700.0;
    store_and_defer(
        world,
        player,
        kind,
        (&origin, &position, &velocity),
        spawn_laid_egg::<W>,
    );
}

/// Shoots an egg from the beak: stores the vectors, spawns one frame later
/// (`baeggsetup_entrypoint_5`).
#[doc(alias = "baeggsetup_entrypoint_5")]
pub fn shoot_egg<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: EggKind,
    height: f32,
    distance: f32,
) {
    world.spend_egg_of(player, kind);
    let block = world.player(player);
    let mut position = block.position.get();
    position.y += height;
    let origin = position;
    let rotation = block.rotation();
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction(&mut velocity, rotation.y, distance);
    vec3::add_assign(&mut position, &velocity);
    vec3::set_xz_direction(&mut velocity, rotation.y, 800.0);
    velocity.y = 0.0;
    store_and_defer(
        world,
        player,
        kind,
        (&origin, &position, &velocity),
        spawn_fired_egg::<W>,
    );
}

/// Fires an egg with the vectors the caller gives (`baeggsetup_entrypoint_6`; the original
/// calls `func_80094C0C` with the player and the kind still in the registers).
#[doc(alias = "baeggsetup_entrypoint_6")]
pub fn fire_egg_from<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    kind: EggKind,
    origin: &Vec3,
    position: &Vec3,
    velocity: &Vec3,
) {
    world.spend_egg_of(player, kind);
    store_and_defer(
        world,
        player,
        kind,
        (origin, position, velocity),
        spawn_fired_egg::<W>,
    );
}

/// Defers a hook for the player's slot (`baeggsetup_entrypoint_7`; the original is declared `s32`
/// without a `return`).
#[doc(alias = "baeggsetup_entrypoint_7")]
pub fn defer_spawn_hook<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    hook: DeferredHook<W>,
) {
    world.deferred_mut().push(hook, &[player.0 as u32]);
}

/// Plays an egg's sound at the player (`baeggsetup_entrypoint_8`, `_9` and `_10`'s shared part).
fn play_egg_sound<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    pool: i32,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let position = world.player(player).position.get();
    let (sound, pitch) = world.split_sound_flags(sound, pitch);
    world.play_egg_sound(pool, &position, volume, pitch, sound);
}

/// Plays the sound of a kind (`baeggsetup_entrypoint_8`).
#[doc(alias = "baeggsetup_entrypoint_8")]
pub fn play_kind_sound<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot, kind: EggKind) {
    let sound = match kind {
        EggKind::BLUE | EggKind::GOLDEN => 0x443E,
        EggKind::FIRE => 0x4590,
        EggKind::ICE => 0x4597,
        EggKind::GRENADE => 0x4591,
        EggKind::CLOCKWORK | EggKind::PROXIMITY => 0x458F,
        _ => 0,
    };
    if sound != 0 {
        play_egg_sound(world, player, SOUND_POOL, sound, 1.0, 0x7FFF);
    }
}

/// Plays the laying sound of the selected kind (`baeggsetup_entrypoint_9`).
#[doc(alias = "baeggsetup_entrypoint_9")]
pub fn play_laying_sound<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let kind = world.selected_egg(player);
    let sound = if (1..=7).contains(&kind.0) {
        LAYING_SOUND
    } else {
        0
    };
    if sound != 0 {
        play_egg_sound(world, player, SOUND_POOL, sound, 1.4, 0x6D60);
    }
}

/// Plays the launch sound (`baeggsetup_entrypoint_10`; no pitch split: the original does not
/// call `func_8009DAAC` there).
#[doc(alias = "baeggsetup_entrypoint_10")]
pub fn play_launch_sound<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    world.play_egg_sound(LAUNCH_SOUND_POOL, &position, 0x7FFF, 1.0, LAUNCH_SOUND);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_spawn_through_their_launch_functions() {
        let way = LaunchWay::Fired;
        assert_eq!(
            launch_of(EggKind::BLUE, way),
            Some(Launch::Plain(PlainEgg::Normal))
        );
        assert_eq!(
            launch_of(EggKind::FIRE, way),
            Some(Launch::Plain(PlainEgg::Fire))
        );
        assert_eq!(
            launch_of(EggKind::ICE, way),
            Some(Launch::Plain(PlainEgg::Ice))
        );
        assert_eq!(
            launch_of(EggKind::GRENADE, way),
            Some(Launch::Plain(PlainEgg::Grenade))
        );
        assert_eq!(
            launch_of(EggKind::GOLDEN, way),
            Some(Launch::Plain(PlainEgg::Golden))
        );
        assert_eq!(launch_of(EggKind::CLOCKWORK, way), Some(Launch::Clockwork));
        assert_eq!(launch_of(EggKind::PROXIMITY, way), Some(Launch::Proximity));
    }

    #[test]
    fn a_laid_proximity_egg_and_the_other_kinds_spawn_nothing() {
        assert_eq!(launch_of(EggKind::PROXIMITY, LaunchWay::Laid), None);
        for kind in [0, 8, 9, 255] {
            assert_eq!(launch_of(EggKind(kind), LaunchWay::Fired), None);
            assert_eq!(launch_of(EggKind(kind), LaunchWay::Laid), None);
        }
    }
}
