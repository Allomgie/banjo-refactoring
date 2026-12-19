//! `subsystems::effects::floor_smoke` (TU `overlays/ch/hot/floorsmoke.c`, overlay `chhotfloorsmoke`; plan
//! `4d/l5/ambient_kinds.md`, F19 to F23): the floor smoke (actor 0x326), an ambient emitter that puffs
//! rising smoke, and sometimes a hiss, from random on-screen points of its territory; the map decides the
//! variant.
//!
//! | Original | Item |
//! |---|---|
//! | `chhotfloorsmoke_entrypoint_0`, `D_808002D0_chhotfloorsmoke` | [`floor_smoke_entry`] |
//! | `func_8080000C_chhotfloorsmoke` | [`pick_floor_smoke_variant`] |
//! | `func_80800090_chhotfloorsmoke` | [`update_floor_smoke`] |
//! | `func_808000FC_chhotfloorsmoke` | [`emit_floor_smoke`] |
//! | `func_808001E8_chhotfloorsmoke` | [`floor_smoke_at`] |
//!
//! - **\[D\]** The descriptor's data is initialised data of the build; [`floor_smoke_entry`] sets the actor
//!   id and the update and first update hooks.
//! - **\[D\]** `func_808000FC_chhotfloorsmoke` is K&R; `func_808001E8_chhotfloorsmoke` takes the position
//!   as an `int` (the address of a vector): the port passes the vector.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.

use super::ambient_kit::{AmbientBounds, AmbientCue, AmbientScript};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use bt_core::math::vec3::Vec3;
use bt_core::time::countdown_step;

/// The floor smoke's actor id.
pub const FLOOR_SMOKE: ActorId = ActorId(0x326);
/// The map of the boiler.
const BOILER_MAP: i32 = 0xD1;
/// The map of the Chilli Billi arena.
const ARENA_MAP: i32 = 0x12B;
/// The game flag that the boiler variant waits for (and that silences the hiss).
const BOILER_FLAG: i32 = 0x66F;
/// The state that picks the next point.
const STATE_EMIT: i32 = 1;
/// The state that waits for the interval.
const STATE_WAIT: i32 = 2;
/// The radius of the sphere that must be in view for the smoke to run.
const VIEW_RADIUS: f32 = 500.0;
/// How far below the point the smoke's target is.
const TARGET_DROP: f32 = 400.0;
/// How far below the point the smoke starts.
const START_DROP: f32 = 20.0;

impl LifecycleFlags {
    /// The floor smoke's view of [`kind_latch`](Self::kind_latch) (lifecycle bit 20): the smoke
    /// plays its hiss where it is set (D-W5-8).
    pub(super) fn hisses(self) -> bool {
        self.kind_latch()
    }

    /// Sets or clears [`hisses`](Self::hisses); the other bits stay.
    pub(super) fn set_hisses(&mut self, on: bool) {
        self.set_kind_latch(on);
    }
}

/// T5. The variant of the floor smoke, by the map (the kind value; open set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorSmokeVariant(pub u16);

impl FloorSmokeVariant {
    /// Any other map: the slow interval.
    pub const OTHER: FloorSmokeVariant = FloorSmokeVariant(0);
    /// The boiler: it waits for the game flag.
    pub const BOILER: FloorSmokeVariant = FloorSmokeVariant(1);
    /// The Chilli Billi arena: its own script, no hiss.
    pub const ARENA: FloorSmokeVariant = FloorSmokeVariant(2);
}

/// F19. The floor smoke's descriptor.
#[doc(alias = "chhotfloorsmoke_entrypoint_0")]
pub fn floor_smoke_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FLOOR_SMOKE,
        update: Some(update_floor_smoke::<W>),
        first_update: Some(pick_floor_smoke_variant::<W>),
        ..ActorInfo::default()
    }
}

/// F20. The first update: the hiss is on; the boiler's map makes the variant 1, the arena's the
/// variant 2 (and the hiss off), any other the variant 0.
#[doc(alias = "func_8080000C_chhotfloorsmoke")]
pub fn pick_floor_smoke_variant<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).lifecycle.set_hisses(true);
    let map = world.current_map();
    let this = world.actors_mut().get_mut(actor);
    match map {
        BOILER_MAP => this
            .ids
            .set_kind_value(u32::from(FloorSmokeVariant::BOILER.0)),
        ARENA_MAP => {
            this.lifecycle.set_hisses(false);
            this.ids
                .set_kind_value(u32::from(FloorSmokeVariant::ARENA.0));
        }
        _ => this
            .ids
            .set_kind_value(u32::from(FloorSmokeVariant::OTHER.0)),
    }
}

/// F21. The update: state 1 picks the next point ([`emit_floor_smoke`]); state 2 counts the interval
/// down and goes back to state 1 when it is over.
#[doc(alias = "func_80800090_chhotfloorsmoke")]
pub fn update_floor_smoke<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() as i32 {
        STATE_EMIT => emit_floor_smoke(world, actor),
        STATE_WAIT => {
            let delta = world.frame_delta();
            let mut timer = world.actors().get(actor).timer;
            let done = countdown_step(&mut timer, delta);
            world.actors_mut().get_mut(actor).timer = timer;
            if done {
                world.start_state(actor, STATE_EMIT);
            }
        }
        _ => {}
    }
}

/// F22. Chooses the next interval (the boiler waits for the game flag first and stays in state 1
/// without it; the boiler and the arena 1 to 1.5 seconds, any other variant 2 to 3) and a random point
/// of the territory at the actor's height, smokes there ([`floor_smoke_at`]), goes to state 2 and
/// sets the timer.
#[doc(alias = "func_808000FC_chhotfloorsmoke")]
pub fn emit_floor_smoke<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let interval = match world.actors().get(actor).ids.kind_value() {
        1 => {
            if !world.game_flag(BOILER_FLAG) {
                return;
            }
            world.random_float(1.0, 1.5)
        }
        2 => world.random_float(1.0, 1.5),
        _ => world.random_float(2.0, 3.0),
    };
    let this = world.actors().get(actor);
    let (group, height) = (this.territory.territory_group(), this.position.y);
    let mut point = world.random_territory_point(group);
    point.y = height;
    floor_smoke_at(world, actor, &point);
    world.start_state(actor, STATE_WAIT);
    world.actors_mut().get_mut(actor).timer = interval;
}

/// F23. Smokes at a point: when the point is in view the script runs from 20 below it to 400 below it
/// (the arena's script for the variant 2, the other for the rest); with the hiss on and the game flag
/// clear the actor's hiss plays at the point.
#[doc(alias = "func_808001E8_chhotfloorsmoke")]
pub fn floor_smoke_at<W: AmbientBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    if world.sphere_visible(position, VIEW_RADIUS) {
        let mut low = *position;
        low.y -= TARGET_DROP;
        let mut high = *position;
        high.y -= START_DROP;
        let script = if world.actors().get(actor).ids.kind_value()
            == u32::from(FloorSmokeVariant::ARENA.0)
        {
            AmbientScript::FloorSmokeArena
        } else {
            AmbientScript::FloorSmoke
        };
        world.run_script(None, &high, Some(&low), 1.0, script);
    }
    if world.actors().get(actor).lifecycle.hisses() && !world.game_flag(BOILER_FLAG) {
        world.play_one_shot(actor, position, AmbientCue::FloorSmokeHiss);
    }
}
