//! Unit tests of the torpedo: the block's defaults, the trail and the blast, the phase change, the update's
//! order and windows, the spawn, the messages and the descriptor's hooks. The oracle
//! (`actors_transformations_submarine_torpedo`) compares each function with the original.

use super::*;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::markers::is_collidable;
use crate::actors::framework::world::Framework;
use crate::subsystems::combat::homing::TurnMode;
use std::ptr::fn_addr_eq;

const ACTOR: ActorIndex = ActorIndex(0);
const MARKER: MarkerId = MarkerId(3);
const OWNER: PlayerSlot = PlayerSlot(1);

/// A world with one actor that has a marker, and what the services were asked, in order.
struct World {
    framework: Framework,
    life: TorpedoLife<World>,
    delta: f32,
    calls: Vec<String>,
    /// The phase `start_phase` leaves in the kind state.
    phase_after: u8,
    /// What the sweep, the crossing test and the wall test answer.
    sweep_hit: bool,
    crossed: Option<PlayerSlot>,
    moved: MoveResult,
    /// The players the blast finds.
    players: Vec<PlayerSlot>,
    cursor: usize,
    map: MapId,
    split: bool,
    wall_hit: bool,
    spawns: bool,
    /// The collidable bit while the sweep ran.
    on_during_sweep: Option<bool>,
}

fn owner_hook(world: &mut World, marker: MarkerId, message: Message, argument: i32) {
    world
        .calls
        .push(format!("owner {} {} {argument}", marker.0, message.0));
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the tests make no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl TorpedoServices for World {
    fn torpedo_life(&mut self, actor: ActorIndex) -> TorpedoLife<Self> {
        assert_eq!(actor, ACTOR);
        self.calls.push("life".into());
        self.life
    }
    fn store_torpedo_life(&mut self, actor: ActorIndex, life: &TorpedoLife<Self>) {
        assert_eq!(actor, ACTOR);
        self.calls.push("store".into());
        self.life = *life;
    }
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn spawn_air_bubbles(&mut self, p: &Vec3, size: f32, count: f32, scale: f32) -> EmitterId {
        self.calls.push(format!(
            "bubbles {} {} {} {size} {count} {scale}",
            p.x, p.y, p.z
        ));
        EmitterId(7)
    }
    fn spawn_smoke_puff(&mut self, p: &Vec3) -> EmitterId {
        self.calls.push(format!("smoke {} {} {}", p.x, p.y, p.z));
        EmitterId(8)
    }
    fn run_script(
        &mut self,
        emitter: Option<EmitterId>,
        p: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) {
        self.calls.push(format!(
            "script {:?} {} {} {} {:?} {scale} {}",
            emitter.map(|e| e.0),
            p.x,
            p.y,
            p.z,
            point.map(|q| (q.x, q.y, q.z)),
            script.0
        ));
    }
    fn start_shake_at(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32, p: &Vec3) {
        self.calls.push(format!(
            "shake {} {amplitude} {decay} {} {} {}",
            axis.0, p.x, p.y, p.z
        ));
    }
    fn allocate_light(&mut self) -> LightId {
        self.calls.push("light".into());
        LightId(5)
    }
    fn set_light_colour(&mut self, light: LightId, colour: TorpedoLightColour) {
        assert_eq!(light, LightId(5));
        self.calls.push(format!("colour {}", colour.0));
    }
    fn set_light_position(&mut self, light: LightId, p: &Vec3) {
        assert_eq!(light, LightId(5));
        self.calls.push(format!("light at {} {} {}", p.x, p.y, p.z));
    }
    fn set_light_radii(&mut self, light: LightId, inner: f32, outer: f32) {
        assert_eq!(light, LightId(5));
        self.calls.push(format!("radii {inner} {outer}"));
    }
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) {
        assert_eq!(light, LightId(5));
        self.calls.push(format!("fade {duration} {flags}"));
    }
    fn set_querier(&mut self, mode: i16, actor: ActorIndex) {
        assert_eq!(actor, ACTOR);
        self.calls.push(format!("querier {mode}"));
    }
    fn clear_querier(&mut self) {
        self.calls.push("clear".into());
    }
    fn hit_markers_in_radius(
        &mut self,
        p: &Vec3,
        radius: f32,
        kind: i32,
        attacker: Option<MarkerId>,
    ) {
        self.calls.push(format!(
            "hit {} {} {} {radius} {kind} {:?}",
            p.x,
            p.y,
            p.z,
            attacker.map(|m| m.0)
        ));
    }
    fn collect_players_within(&mut self, p: &Vec3, radius: f32) -> bool {
        self.calls
            .push(format!("collect {} {} {} {radius}", p.x, p.y, p.z));
        !self.players.is_empty()
    }
    fn rewind_players(&mut self) {
        self.calls.push("rewind".into());
        self.cursor = 0;
    }
    fn next_player(&mut self) -> Option<PlayerSlot> {
        self.calls.push("next".into());
        let next = self.players.get(self.cursor).copied();
        self.cursor += 1;
        next
    }
    fn player_crossed_by(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
        searcher: PlayerSlot,
    ) -> Option<PlayerSlot> {
        self.calls.push(format!(
            "crossed {} -> {} {radius} {}",
            from.x, to.x, searcher.0
        ));
        self.crossed
    }
    fn shoot_player(
        &mut self,
        player: PlayerSlot,
        shooter: PlayerSlot,
        damage: i32,
        kind: i32,
        from: &Vec3,
    ) {
        self.calls.push(format!(
            "shoot {} {} {damage} {kind} {} {} {}",
            player.0, shooter.0, from.x, from.y, from.z
        ));
    }
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult {
        // The original's steps work on the actor's own block: it holds the steered motion by now.
        assert_eq!(motion_of(self, actor).velocity, motion.velocity);
        self.calls
            .push(format!("move {:#x} {}", steps.0, motion.velocity.x));
        // What the steps leave in the motion is stored back.
        motion.vertical = 3.0;
        self.moved
    }
    fn last_step_end(&mut self) -> Vec3 {
        self.calls.push("wall end".into());
        Vec3::new(-5.0, -6.0, -7.0)
    }
    fn first_marker_on_sweep(
        &mut self,
        asker: MarkerId,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
    ) -> Option<MarkerId> {
        assert_eq!(asker, MARKER);
        self.on_during_sweep = Some(is_collidable(&self.framework, ACTOR));
        self.calls
            .push(format!("sweep {} -> {} {radius}", from.x, to.x));
        self.sweep_hit.then_some(MarkerId(9))
    }
    fn search_target(&mut self, _: ActorIndex, homing: &mut Homing, v: &Vec3, l: f32, r: f32) {
        self.calls.push(format!(
            "search {} {} {l} {r} {}",
            v.x, v.y, homing.searcher.0
        ));
    }
    fn steer(&mut self, _: ActorIndex, homing: &mut Homing, velocity: &mut Vec3) {
        self.calls.push(format!("steer {}", homing.searcher.0));
        velocity.x += 1.0;
    }
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        _: &mut Vec3,
        skip: SurfaceFlags,
    ) -> bool {
        self.calls
            .push(format!("segment {} {} {:#x}", from.x, to.x, skip.0));
        if self.wall_hit {
            *to = Vec3::new(10.0, 0.0, 0.0);
        }
        self.wall_hit
    }
    fn spawn_torpedo_actor(&mut self, p: &Vec3) -> Option<ActorIndex> {
        self.calls.push(format!("spawn {} {} {}", p.x, p.y, p.z));
        self.framework.actors.get_mut(ACTOR).position = *p;
        self.spawns.then_some(ACTOR)
    }
    fn start_phase(&mut self, actor: ActorIndex, phase: TorpedoPhase) {
        assert_eq!(actor, ACTOR);
        self.calls.push(format!("phase {}", phase.0));
        let territory = &mut self.framework.actors.get_mut(ACTOR).territory;
        territory.set_kind_state(u32::from(self.phase_after));
    }
    fn current_map(&mut self) -> MapId {
        self.map
    }
    fn split_screen(&mut self) -> bool {
        self.split
    }
}

fn world(phase: u8) -> World {
    let mut framework = Framework::default();
    framework.actors.init();
    let at = framework.actors.push();
    assert_eq!(at, ACTOR);
    let actor = framework.actors.get_mut(at);
    actor.marker = Some(MARKER);
    actor.position = Vec3::new(100.0, 200.0, 300.0);
    actor.territory.set_kind_state(u32::from(phase));
    let mut world = World {
        framework,
        life: TorpedoLife {
            homing: Homing {
                searcher: OWNER,
                ..Homing::default()
            },
            last_position: Vec3::new(90.0, 200.0, 300.0),
            age: 1.0,
            water_height: 500.0,
            quiet: false,
            owner: Some(owner_hook),
            argument: 4,
        },
        delta: 0.5,
        calls: Vec::new(),
        phase_after: 3,
        sweep_hit: false,
        crossed: None,
        moved: MoveResult::NONE,
        players: Vec::new(),
        cursor: 0,
        map: MapId(1),
        split: false,
        wall_hit: false,
        spawns: true,
        on_during_sweep: None,
    };
    store_motion(
        &mut world,
        ACTOR,
        &Motion {
            velocity: Vec3::new(10.0, 0.0, 0.0),
            ..Motion::default()
        },
    );
    world
}

fn has(world: &World, prefix: &str) -> bool {
    world.calls.iter().any(|c| c.starts_with(prefix))
}

fn at(world: &World, prefix: &str) -> usize {
    world
        .calls
        .iter()
        .position(|c| c.starts_with(prefix))
        .unwrap_or_else(|| panic!("no call {prefix}: {:?}", world.calls))
}

fn deleted(world: &World) -> bool {
    world.framework.pending_deletes == 1
}

fn collidable(world: &World) -> bool {
    is_collidable(&world.framework, ACTOR)
}

#[test]
#[allow(clippy::clone_on_copy)]
fn the_default_block_has_no_owner() {
    let life = TorpedoLife::<World>::default();
    assert!(life.owner.is_none());
    assert!(!life.quiet);
    assert_eq!(life.age, 0.0);
    let copy = life.clone();
    assert_eq!(copy.argument, 0);
}

#[test]
fn the_trail_is_bubbles_under_the_water() {
    let mut w = world(2);
    spawn_trail(&mut w, ACTOR, 201.0);
    assert_eq!(
        w.calls,
        [
            "bubbles 100 200 300 5 400 1",
            "script Some(7) 100 200 300 None 1 0"
        ]
    );
}

#[test]
fn the_trail_is_smoke_at_the_water_height_and_above() {
    let mut w = world(2);
    spawn_trail(&mut w, ACTOR, 200.0);
    assert_eq!(
        w.calls,
        ["smoke 100 200 300", "script Some(8) 100 200 300 None 1 1"]
    );
}

#[test]
fn a_quiet_blast_does_nothing() {
    let mut w = world(2);
    w.life.quiet = true;
    spawn_blast_effects(&mut w, ACTOR);
    assert_eq!(w.calls, ["life"]);
}

#[test]
fn a_blast_in_water_shakes_flashes_and_bubbles() {
    let mut w = world(2);
    spawn_blast_effects(&mut w, ACTOR);
    assert_eq!(
        w.calls,
        [
            "life",
            "shake 0 20 0.6 100 200 300",
            "script None 30 200 300 None 1 2",
            "bubbles 50 200 300 100 400 1",
            "script Some(7) 50 200 300 Some((100.0, 200.0, 300.0)) 1 3",
        ]
    );
}

#[test]
fn a_blast_above_the_water_has_no_bubbles() {
    let mut w = world(2);
    w.life.water_height = 200.0;
    spawn_blast_effects(&mut w, ACTOR);
    assert_eq!(w.calls.len(), 3);
    assert!(!has(&w, "bubbles"));
}

#[test]
fn the_same_phase_changes_nothing() {
    let mut w = world(2);
    set_torpedo_phase(&mut w, ACTOR, TorpedoPhase::FLYING);
    assert!(w.calls.is_empty());
}

#[test]
fn a_phase_that_does_not_stick_ends_there() {
    let mut w = world(2);
    w.phase_after = 4;
    set_torpedo_phase(&mut w, ACTOR, TorpedoPhase::EXPLODED);
    assert_eq!(w.calls, ["phase 3"]);
}

#[test]
fn exploding_flashes_hits_shoots_and_fades_in_order() {
    let mut w = world(2);
    w.players = vec![PlayerSlot(0), PlayerSlot(2)];
    set_torpedo_phase(&mut w, ACTOR, TorpedoPhase::EXPLODED);
    assert_eq!(
        w.calls,
        [
            "phase 3",
            "light",
            "colour 0",
            "light at 100 200 300",
            "radii 300 750",
            "querier 6",
            "hit 100 200 300 150 2 Some(3)",
            "collect 100 200 300 150",
            "rewind",
            "next",
            "life",
            "shoot 0 1 1 7 -100 200 300",
            "next",
            "life",
            "shoot 2 1 1 7 -100 200 300",
            "next",
            "fade 1 1",
            "clear",
            "life",
            "shake 0 20 0.6 100 200 300",
            "script None 30 200 300 None 1 2",
            "bubbles 50 200 300 100 400 1",
            "script Some(7) 50 200 300 Some((100.0, 200.0, 300.0)) 1 3",
        ]
    );
}

#[test]
fn no_player_in_range_skips_the_shots() {
    let mut w = world(2);
    set_torpedo_phase(&mut w, ACTOR, TorpedoPhase::EXPLODED);
    assert!(has(&w, "collect"));
    assert!(!has(&w, "rewind"));
    assert!(!has(&w, "shoot"));
    assert!(has(&w, "fade"));
}

#[test]
fn the_torpedo_faces_its_flight() {
    let mut w = world(2);
    store_motion(
        &mut w,
        ACTOR,
        &Motion {
            velocity: Vec3::new(0.0, 0.0, 5.0),
            ..Motion::default()
        },
    );
    face_velocity(&mut w, ACTOR);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&Vec3::new(0.0, 0.0, 5.0), &mut angles);
    let rotation = w.framework.actors.get(ACTOR).rotation;
    assert_eq!(rotation.x, -angles.x);
    assert_eq!(rotation.y, angles.y);
}

#[test]
fn removal_calls_the_owner_with_the_detonation() {
    let mut w = world(2);
    torpedo_on_remove(&mut w, ACTOR);
    assert_eq!(w.calls, ["life", "owner 3 5 4"]);
}

#[test]
fn removal_without_an_owner_is_silent() {
    let mut w = world(2);
    w.life.owner = None;
    torpedo_on_remove(&mut w, ACTOR);
    assert_eq!(w.calls, ["life"]);
}

#[test]
fn a_quiet_flight_runs_in_order() {
    let mut w = world(2);
    torpedo_update(&mut w, ACTOR);
    let order = ["steer", "store", "move", "move", "sweep", "crossed"];
    let mut last = 0;
    for step in order {
        let found = w.calls[last..]
            .iter()
            .position(|c| c.starts_with(step))
            .unwrap_or_else(|| panic!("{step} missing after {last}: {:?}", w.calls));
        last += found;
    }
    assert!(at(&w, "bubbles") < at(&w, "querier 6"));
    assert!(at(&w, "querier 6") < at(&w, "sweep"));
    assert!(at(&w, "sweep") < at(&w, "clear"));
    assert_eq!(w.on_during_sweep, Some(true));
    assert!(!collidable(&w));
    assert!(!has(&w, "phase"));
    assert_eq!(w.life.age, 1.5);
    assert_eq!(w.life.last_position, Vec3::new(100.0, 200.0, 300.0));
    // The steering's change of the velocity reached the actor and its rotation.
    assert_eq!(velocity_of(&w, ACTOR).x, 11.0);
    assert_eq!(motion_of(&w, ACTOR).vertical, 3.0);
    assert_eq!(w.framework.actors.get(ACTOR).rotation.z, 600.0);
    assert!(!deleted(&w));
}

#[test]
fn the_flight_moves_with_the_flight_word_and_the_crossing_test_uses_the_radius() {
    let mut w = world(2);
    torpedo_update(&mut w, ACTOR);
    assert!(has(&w, "move 0x100004 11"));
    assert!(has(&w, "sweep 90 -> 100 40"));
    assert!(has(&w, "crossed 90 -> 100 40 1"));
}

#[test]
fn a_wall_ends_the_flight_at_the_step_end() {
    let mut w = world(2);
    w.moved = MoveResult(0x20);
    torpedo_update(&mut w, ACTOR);
    assert!(at(&w, "move") < at(&w, "wall end"));
    assert!(has(&w, "phase 3"));
    assert_eq!(w.life.last_position, w.framework.actors.get(ACTOR).position);
    assert_eq!(w.life.last_position, Vec3::new(-5.0, -6.0, -7.0));
}

#[test]
fn another_move_result_is_no_wall() {
    let mut w = world(2);
    w.moved = MoveResult(0x28);
    torpedo_update(&mut w, ACTOR);
    assert!(!has(&w, "wall end"));
    assert!(!has(&w, "phase"));
}

#[test]
fn a_marker_on_the_sweep_explodes_the_torpedo() {
    let mut w = world(2);
    w.sweep_hit = true;
    torpedo_update(&mut w, ACTOR);
    assert!(has(&w, "phase 3"));
}

#[test]
fn a_crossed_player_explodes_the_torpedo() {
    let mut w = world(2);
    w.crossed = Some(PlayerSlot(0));
    torpedo_update(&mut w, ACTOR);
    assert!(has(&w, "phase 3"));
}

#[test]
fn three_seconds_is_not_enough_but_more_is() {
    let mut w = world(2);
    w.life.age = 3.0;
    torpedo_update(&mut w, ACTOR);
    assert!(!has(&w, "phase"));
    let mut w = world(2);
    w.life.age = 3.01;
    torpedo_update(&mut w, ACTOR);
    assert!(has(&w, "phase 3"));
}

#[test]
fn an_exploded_torpedo_is_removed_and_ages() {
    let mut w = world(3);
    torpedo_update(&mut w, ACTOR);
    assert!(deleted(&w));
    assert!(!has(&w, "steer"));
    assert_eq!(w.life.age, 1.5);
}

#[test]
fn another_phase_only_ages() {
    let mut w = world(1);
    torpedo_update(&mut w, ACTOR);
    assert!(!deleted(&w));
    assert!(!has(&w, "steer"));
    assert_eq!(w.life.age, 1.5);
    assert_eq!(w.life.last_position, Vec3::new(100.0, 200.0, 300.0));
}

#[test]
fn the_spawn_sets_the_block_and_starts_flying() {
    let mut w = world(0);
    w.phase_after = 2;
    w.life = TorpedoLife::default();
    let marker = spawn_torpedo(
        &mut w,
        &Vec3::new(1.0, 2.0, 3.0),
        &Vec3::new(0.0, 0.0, 0.0),
        &Vec3::new(0.0, 0.0, 20.0),
        owner_hook,
        1,
        77.0,
    );
    assert_eq!(marker, MARKER);
    assert!(w.life.owner.is_some());
    assert_eq!(w.life.argument, 1);
    assert_eq!(w.life.water_height, 77.0);
    assert_eq!(w.life.age, 0.0);
    assert!(!w.life.quiet);
    assert_eq!(w.life.last_position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(w.life.homing.searcher, PlayerSlot(1));
    assert_eq!(w.life.homing.turn_rate, 4000.0);
    assert_eq!(w.life.homing.turn_mode, TurnMode::LIMITED);
    assert_eq!(velocity_of(&w, ACTOR), Vec3::new(0.0, 0.0, 20.0));
    assert!(!collidable(&w));
    assert!(has(&w, "search 0 0 4000 1200 1"));
    assert!(at(&w, "search") < at(&w, "phase 2"));
    assert!(!w.life.homing.track_actor);
    assert!(!w.life.homing.tracks_player());
}

#[test]
fn the_minisub_map_homes_on_actors() {
    let mut w = world(0);
    w.map = MINISUB_MAP;
    w.split = true;
    w.phase_after = 2;
    spawn_torpedo(
        &mut w,
        &Vec3::ZERO,
        &Vec3::ZERO,
        &Vec3::new(1.0, 0.0, 0.0),
        owner_hook,
        0,
        0.0,
    );
    assert!(w.life.homing.track_actor);
    assert_eq!(w.life.homing.tracked_kind, 0x1C7);
    assert!(!w.life.homing.tracks_player());
}

#[test]
fn a_split_screen_map_homes_on_players() {
    let mut w = world(0);
    w.split = true;
    w.phase_after = 2;
    spawn_torpedo(
        &mut w,
        &Vec3::ZERO,
        &Vec3::ZERO,
        &Vec3::new(1.0, 0.0, 0.0),
        owner_hook,
        0,
        0.0,
    );
    assert!(w.life.homing.tracks_player());
    assert!(!w.life.homing.track_actor);
}

#[test]
fn a_wall_pulls_the_spawn_a_step_back_towards_the_aim() {
    let mut w = world(0);
    w.wall_hit = true;
    w.phase_after = 2;
    spawn_torpedo(
        &mut w,
        &Vec3::new(50.0, 0.0, 0.0),
        &Vec3::new(0.0, 0.0, 0.0),
        &Vec3::new(1.0, 0.0, 0.0),
        owner_hook,
        0,
        0.0,
    );
    assert!(has(&w, "segment 0 50 0x20020"));
    assert!(has(&w, "spawn 9 0 0"));
}

#[test]
#[should_panic(expected = "torpedo: the spawn finds no actor")]
fn a_full_actor_array_is_a_glitch() {
    let mut w = world(0);
    w.spawns = false;
    spawn_torpedo(
        &mut w,
        &Vec3::ZERO,
        &Vec3::ZERO,
        &Vec3::ZERO,
        owner_hook,
        0,
        0.0,
    );
}

#[test]
fn the_owner_gone_removes_without_a_callback() {
    let mut w = world(2);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, OWNER_GONE, 0), 1);
    assert!(w.life.owner.is_none());
    assert!(deleted(&w));
    assert!(!has(&w, "owner"));
}

#[test]
fn a_detonation_explodes_it() {
    let mut w = world(2);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, DETONATE, 0), 1);
    assert!(has(&w, "phase 3"));
    assert!(!deleted(&w));
}

#[test]
fn the_activation_ignores_a_hit_source() {
    let mut w = world(2);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, Message::ACTIVATED, 0), 1);
    let lifecycle = w.framework.actors.get(ACTOR).lifecycle;
    assert_eq!(lifecycle.ignored_hit_sources_among(0xFFFF), 0x10);
}

#[test]
fn a_recall_calls_the_owner_and_removes() {
    let mut w = world(2);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, Message::RECALLED, 0), 1);
    assert!(has(&w, "owner 3 120 4"));
    assert!(w.life.owner.is_none());
    assert!(deleted(&w));
}

#[test]
fn a_recall_without_an_owner_still_removes() {
    let mut w = world(2);
    w.life.owner = None;
    assert_eq!(torpedo_on_message(&mut w, ACTOR, Message::RECALLED, 0), 1);
    assert!(!has(&w, "owner"));
    assert!(deleted(&w));
}

#[test]
fn the_quiet_blast_message_silences() {
    let mut w = world(2);
    assert_eq!(
        torpedo_on_message(&mut w, ACTOR, Message::QUIET_BLAST, 0),
        1
    );
    assert!(w.life.quiet);
}

#[test]
fn another_message_is_not_handled() {
    let mut w = world(2);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, Message(0x99), 0), 0);
    assert_eq!(torpedo_on_message(&mut w, ACTOR, Message(0), 0), 0);
    assert!(!deleted(&w));
    assert!(!w.life.quiet);
}

#[test]
fn the_descriptor_names_the_three_hooks() {
    type W = World;
    let info = torpedo_entry::<W>();
    assert_eq!(info.actor_id, ActorId(0x168));
    assert!(fn_addr_eq(
        info.update.unwrap(),
        torpedo_update::<W> as fn(&mut W, ActorIndex)
    ));
    assert!(fn_addr_eq(
        info.on_remove.unwrap(),
        torpedo_on_remove::<W> as fn(&mut W, ActorIndex)
    ));
    assert!(fn_addr_eq(
        info.on_message.unwrap(),
        torpedo_on_message::<W> as fn(&mut W, ActorIndex, Message, i32) -> i32
    ));
    assert!(info.draw.is_none());
}
