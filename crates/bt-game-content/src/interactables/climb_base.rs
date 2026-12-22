//! The foot of a pole, ladder or rope (TU `ch/climbbase.c`, overlay `chclimbbase`, 6 functions):
//! finds the nearest top marker, picks a climb style, and offers the climb to the main player
//! while it stands in the radius below the top.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chclimbbase` | [`find_top`] |
//! | `func_808000FC_chclimbbase` | [`climb_style`] |
//! | `func_80800128_chclimbbase` | [`first_update`] |
//! | `func_80800200_chclimbbase` | [`update`] |
//! | `chclimbbase_entrypoint_0`, `_1` | [`pole_info`], [`pole_entry`], [`wall_info`], [`wall_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The two descriptors** share their hooks; the pole's (`0x1F9`) offers a pole, the
//!   wall's (`0x16E`) a wall with the actor's facing.
//! - **\[D\] The nearest top** is chosen by the horizontal distance (`func_800EFB8C`,
//!   [`distance_xz`]; the plan's `distance` was the vector's length): the second marker wins only
//!   when strictly nearer.
//! - **\[D\] The activity radius** is the truncated distance plus 500, stored in 16 bits.
//! - **\[D\] The services.** One method per callee that leaves the content ([`ClimbBaseServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, distance, distance_xz};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::PlayerSlot;

/// The actor id of the climb base that offers a pole.
pub const CLIMB_POLE: ActorId = ActorId(0x1F9);
/// The actor id of the climb base that offers a wall.
pub const CLIMB_WALL: ActorId = ActorId(0x16E);
/// The overlay `chclimbbase`'s place in the overlay table and where the descriptors lie in it
/// (`D_808003D0_chclimbbase`, `D_80800418_chclimbbase`).
const OVERLAY: u16 = 172;
const POLE_DESCRIPTOR: u32 = 0x8080_03D0;
const WALL_DESCRIPTOR: u32 = 0x8080_0418;

/// The search ids of the tops: a top of the first or the second kind.
const FIRST_TOP: i32 = 0x1FA;
const SECOND_TOP: i32 = 0x1FB;
/// The level feature that gives the better climb style, and the styles.
const STYLE_FEATURE: i32 = 0x80;
const STYLE_BETTER: i32 = 2;
const STYLE_PLAIN: i32 = 1;
/// The style that ends the table of scale presets.
const LAST_PRESET: i32 = 4;
/// The player is offered the climb within the radius variant plus this much.
const REACH: i32 = 25;
/// Added to the distance to the top for the activity radius.
const ACTIVITY_MARGIN: i32 = 500;

/// The climb base's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClimbBaseData {
    /// `D_808003B0_chclimbbase`: the climb style of each scale a base can have, as (style, scale);
    /// the table ends with style 4.
    pub scale_presets: Vec<(i32, f32)>,
}

/// The climb base's local block (words 0 to 3).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClimbBase {
    /// Words 0 to 2: where the climb ends.
    pub top: Vec3,
    /// Word 3: the climb style.
    pub style: i32,
}

impl KindState for ClimbBase {}

/// What the climb base asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait ClimbBaseServices: ActorWorld + ContentWorld {
    /// `_gccubesearch_entrypoint_13`: the position of the prop with an id that is nearest to a
    /// point horizontally (`prop_search::nearest_prop_position_by_id_flat`; bound
    /// `SpatialState + ActorWorld`).
    fn nearest_prop_position_by_id_flat(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;

    /// `_gclevel_entrypoint_4`: the features of the current level that a mask selects
    /// (`ManagerWorld::level_feature`).
    fn level_feature(&mut self, mask: i32) -> i32;

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F7F50`: offers a player a pole to climb (`PlayerWorld::offer_climb`,
    /// `ClimbTarget::offer`).
    fn offer_climb(
        &mut self,
        player: PlayerSlot,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        top_exit: i32,
        surface: i32,
    );

    /// `func_800F7F00`: offers a player a wall to climb, with the direction it faces
    /// (`PlayerWorld::offer_climb_at`, `ClimbTarget::offer_with`).
    #[allow(clippy::too_many_arguments)] // the port item's signature (`PlayerWorld::offer_climb_at`)
    fn offer_climb_at(
        &mut self,
        player: PlayerSlot,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        top_exit: i32,
        surface: i32,
        facing: f32,
    );
}

/// The pole's entry for the registry.
pub fn pole_entry<W: ClimbBaseServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, POLE_DESCRIPTOR),
        info: pole_info::<W>,
    }
}

/// The wall's entry for the registry.
pub fn wall_entry<W: ClimbBaseServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, WALL_DESCRIPTOR),
        info: wall_info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn climb_base_kinds<W: ClimbBaseServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (CLIMB_POLE, pole_entry::<W>()),
        (CLIMB_WALL, wall_entry::<W>()),
    ]
}

/// The pole's descriptor: the hooks of this module.
#[doc(alias = "chclimbbase_entrypoint_0")]
pub fn pole_info<W: ClimbBaseServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The wall's descriptor: the same hooks.
#[doc(alias = "chclimbbase_entrypoint_1")]
pub fn wall_info<W: ClimbBaseServices>() -> ActorInfo<W> {
    pole_info::<W>()
}

/// Finds the nearest top marker of the two kinds; its position is the base's top and the
/// kind's number (1 or 2) goes to the actor's own value. `false`, and nothing changed, when
/// there is none.
#[doc(alias = "func_80800000_chclimbbase")]
pub fn find_top<W: ClimbBaseServices>(world: &mut W, actor: ActorIndex) -> bool {
    let position = world.actors().get(actor).position;
    let first = world.nearest_prop_position_by_id_flat(FIRST_TOP, &position);
    let second = world.nearest_prop_position_by_id_flat(SECOND_TOP, &position);
    let (top, kind) = match (first, second) {
        (None, None) => return false,
        (Some(first), Some(second)) => {
            if distance_xz(&position, &second) < distance_xz(&position, &first) {
                (second, 2)
            } else {
                (first, 1)
            }
        }
        (Some(first), None) => (first, 1),
        (None, Some(second)) => (second, 2),
    };
    local_mut::<W, ClimbBase>(world, actor).top = top;
    world.actors_mut().get_mut(actor).ids.set_kind_value(kind);
    true
}

/// The climb style of a base of scale 1: the better one when the level has the feature.
#[doc(alias = "func_808000FC_chclimbbase")]
pub fn climb_style<W: ClimbBaseServices>(world: &mut W) -> i32 {
    if world.level_feature(STYLE_FEATURE) != 0 {
        STYLE_BETTER
    } else {
        STYLE_PLAIN
    }
}

/// The first update: the top, the climb style (by the actor's scale: 1.0 asks the level, the
/// others the table of presets) and the activity radius, which reaches the top and 500 more.
///
/// # Panics
///
/// If the scale is not 1.0 and the table of presets has no row for it or does not end with
/// style 4 (the original reads on past its table).
#[doc(alias = "func_80800128_chclimbbase")]
pub fn first_update<W: ClimbBaseServices>(world: &mut W, actor: ActorIndex) {
    find_top(world, actor);
    let scale = world.actors().get(actor).scale;
    let style = if scale == 1.0 {
        climb_style(world)
    } else {
        let presets = &world.content().interactables.climb_base.scale_presets;
        presets
            .iter()
            .find(|&&(style, preset)| style == LAST_PRESET || preset == scale)
            .expect("the table of scale presets ends with style 4")
            .0
    };
    let top = {
        let state = local_mut::<W, ClimbBase>(world, actor);
        state.style = style;
        state.top
    };
    let position = world.actors().get(actor).position;
    let range = truncate_to_i32(distance(&position, &top)) + ACTIVITY_MARGIN;
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_radius(range as u16);
}

/// A frame: when the main player stands inside the radius (the actor's radius variant plus 25,
/// horizontally), above the base and not above the top, the climb is offered: a pole for the
/// first kind, a wall with the actor's facing for the second.
#[doc(alias = "func_80800200_chclimbbase")]
pub fn update<W: ClimbBaseServices>(world: &mut W, actor: ActorIndex) {
    let (position, facing, variant, id, kind) = {
        let this = world.actors().get(actor);
        (
            this.position,
            this.rotation.y,
            this.behaviour.placement_value() as i32,
            this.ids.actor_id(),
            this.ids.kind_value() as i32,
        )
    };
    let radius = (variant + REACH) as f32;
    let player_position = world.framework().player_sense.position();
    let (top, style) = {
        let state = local_mut::<W, ClimbBase>(world, actor);
        (state.top, state.style)
    };
    let dx = position.x - player_position.x;
    let dz = position.z - player_position.z;
    if dx * dx + dz * dz < radius * radius
        && position.y < player_position.y
        && player_position.y <= top.y
    {
        if id == CLIMB_POLE {
            let player = world.main_player();
            world.offer_climb(player, &position, &top, variant as f32, kind, style);
        } else if id == CLIMB_WALL {
            let player = world.main_player();
            world.offer_climb_at(player, &position, &top, variant as f32, kind, style, facing);
        }
    }
}
