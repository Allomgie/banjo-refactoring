# Plan: `abilities::eggs::common`, `eggs::motion`, `eggs::types` (from `overlays/su/egg.c`, `su/eggmisc.c`, `su/eggmove.c`, `gc/egg.c`; decomp `dd255b2`)

Unit U4 of group 4c-6. Read `abilities.md` §0 first (the group's
decisions G1 to G6 and the shared questions).

## 1. Summary

What every egg kind shares: the egg's state (sprite clock, bounce
counters, homing, age, owner, light), its spawn, its per-frame update
(homing, one motion step, sprite, light, age), its hit test against props
and players along the frame's path, its removal, its message answers, the
tests the kinds' updates use (settled, expired, near the collect point),
collecting an egg back, and the egg table of `gc/egg` (per kind: the ids,
sounds, sparkle colour, item, ability, hit kind).

Shape: library functions of the egg kinds (G2): free functions
`fn x<W: EggActorBounds>(world: &mut W, actor: ActorIndex, …)` that the kinds
of U5 call from their hooks; the descriptors of U5 name four of them
directly (on_remove, first_update, on_message, the handler table). Data
block 0 of every egg kind is `EggState` (T1); the local block is 4b's
`Motion` (T2). The egg table is a ROM table held by `Players` (T4).

## 2. Contract (ids C…)

No stop point, no random draw, no wrap unless a row says so. "Data" is
data block 0 (`EggState`, through K0's `block_part`); "flags" is
`EggState::flags`. Frame time: `ClockWorld`'s `delta_time` (4a,
`func_800D8FF8`).

| Id | Original, callers | Reads / writes | Calls, in order | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `suegg_entrypoint_0` (the egg kinds' descriptors, +0x2C; U5 §3) | – | – | the overlay's handler table: its fourth word names C14 (R-hook: the association is taken from the C; the table is not copied); form by Q-5-6 (a) | – |
| C2 | `func_8080000C_suegg` (C15) | sprite time, frames, speed | `func_800EC3E8` (4a: the marker's sprite asset), `func_800AF5A0` (bt_assets: its frame count) | time 0, frames, speed 1, in this order | – |
| C3 | `func_80800064_suegg` (C20) | sprite; the prop's frame bits | `delta_time`; `fmod` (bt-core) of time + dt × speed by the frames as `f32`; the frame := `truncate` of the time `%` frames into the marker's prop record (`CubePropFlags::set_frame`, bits 15..11 of +0x0A, 4a group 2; P4-01, P4-08) | – | frames 0: the integer `%` traps in the original (the divide check; porter confirms from the assembly): panic `"egg sprite: no frames"` (same outcome, no DEVIATIONS row) |
| C4 | `suegg_entrypoint_1` (the kinds' launches) | sprite speed | – | – | – |
| C5 | `suegg_entrypoint_2` (descriptors' on_remove +0x28), `_15` | light, flags | light set: `DROP_LIGHT` → free (`func_800C8B84`); else place at the position (`func_800C8CB8`) and hand to the fader (`_chlightfader_entrypoint_1`, the code's two values); light := none; then `_15` (empty) | the fader's result is stored and overwritten at once (not ported: O7 checked, no read between) | light none, set with and without `DROP_LIGHT` |
| C6 | `suegg_entrypoint_3` (7: kinds, C26), `_4` (C6, grenade, proximity) | lifecycle bit 17, flags | unless bit 17: unless `QUIET`: `FINISHED` := 0, 4a `play_pooled_sound(0, territory bit 0, position, the overlay's script)`, and with `explode` `fxegg_entrypoint_0(C39 by the actor's 12-bit id, position, scale)`; then `mark_for_deletion` | `_3` is `_4(true)` | bit 17 on/off × `QUIET` × explode |
| C7 | `suegg_entrypoint_5` (descriptors' first_update; `cheggfire`'s) | the marker's packed bit (+0x2A, 0x04: bit 10 of the word at +0x28, stage F's `MarkerPacked::touches_triggers`) | C24 with the owner | false → the bit := 1 (`set_touches_triggers(true)` (P), stage F's code item); **[D]** `cheggfire`'s first_update calls `_5` without arguments: the actor is its own first argument, still in the register | C24 true/false |
| C8 | `suegg_entrypoint_6` (group 3's `func_80099B94`, 4d `bs/firstp`) | position, `Motion::anchor`, owner | **[D]** `of_marker()` without arguments: the marker is the caller's first argument, in the register; C39 (marker id) of the marker's 10-bit kind | O6: (position − last move, the kind, the owner as `i16`); the first value is the position **before** the last step (Q-4c6-18) | – |
| C9 | `suegg_entrypoint_7` (`ch/fpsgame`, `su/baddie/multi`) | owner | **[D]** as C8 | – | – |
| C10 | `func_80800390_suegg` (C12) | map options 0x4000, 8; players | only with 0x4000: previous position (C19), position; for each slot below `slot_count`: present and not the owner → `player_position_of`, squared distance from the previous position; when no result yet or nearer: the radius and height (option 8: 4d `first_person_aim_values(Players::get(slot))`; else `func_800F551C(slot)`, its middle output discarded), `segment_cylinder_intersection_shared_output` (bt-core) previous → position against the player's cylinder → the slot and its distance | O4: `None` for -1; ties keep the first (strict `<`) | option off; owner skipped; absent slot; two players at equal distance |
| C11 | `suegg_entrypoint_8` (6 kinds), `_9` (C11, clockwork) | flags, the marker's `centre.y` | C10 first; 4b `set_querier(3, actor)`; `centre.y` := 0; C19; not collidable (4a group 3's `set_collidable(world, actor, false)`, `func_8010A590`); the prop sweep (4b-2's `first_marker_on_sweep(marker, previous, position, 38)`, `func_800CD820`); both found: the player wins only when strictly nearer the previous position than the prop's actor; prop: `deflect` → L9's `CombatWorld::resolve_hit(marker, prop)` (`_glhittableDll_entrypoint_1`), else `FINISHED` := 1; player: `send_interrupt_from(slot, 0x47, marker)`, `FINISHED` := 1; `clear_querier`; collidable | returns `FINISHED` (also when set before); `_8` is `_9(true)` | prop/player none/some; equal distances (the prop wins) |
| C12 | `suegg_entrypoint_10` (the handler table, C1) | flags of the marker's egg | L9's `CombatWorld::hit_health_counter` (`_glhittableDll_entrypoint_6`), then `hit_damage` (`_9`) of the hit (P2-116) → `FINISHED` := 1 | **[D]** `int` without `return`: planned as the handler slot's type of 4a's `MarkerHandlers`; if the slot has a result, the porter confirms the register from the assembly | both tests |
| C13 | `suegg_entrypoint_11` (12 launches of U5) | all of `EggState` but the sprite's speed; `Motion`; behaviour bit 20 | 4a `spawn_at_point(id, position, 0)`; C2; owner; surface 0; homing mode `Off`; trail timer 0; age 0; cheat 0xC on and game flag 0xA31 clear → 4d `Homing` init, `set_searcher(owner)`, `track_actors(-1)`, `limit_turn` (the code's float, passed as its bits), mode `Starting`; C34; collidable; `func_800F693C(owner)` or `func_800F690C(owner)` → behaviour bit 20 := 0 | this order; the spawn's `None` (4a: the actor table full): the original reads through NULL: panic `"eggs: no actor for the egg"` (DEVIATIONS N-2, glitch candidate) | cheat × flag; both owner tests; spawn `None` |
| C14 | `suegg_entrypoint_12` (5 kinds) | age, position | not in multiplayer; age not below 0.6; 4a `player_sense_position`; above the centre, below the centre + 100, horizontal squared distance below 4900 | – | each bound ±1 ulp |
| C15 | `suegg_entrypoint_13` (5 kinds) | age, contact | C32 (contact) | age > 2.8 and (contact or age > 3.5) | 2.8, 3.5 ±1 ulp |
| C16 | `suegg_entrypoint_14` (6 kinds) | age, owner | `func_800A940C(owner)` (the pane), `func_800C5190` (its zoom), capped at 2; game flag 0x662 | age > twice the cap, or the flag clear | cap at 2 ±; age at the bound |
| C17 | `suegg_entrypoint_16` (8 kinds' updates) | homing mode, homing, age | mode not `Off`: `Starting` → `On` and 4d `_sumissilehome_entrypoint_5` (two speeds of the code); then `_sumissilehome_entrypoint_6`; C33; C3; C22; age += dt | this order | each mode |
| C18 | `suegg_entrypoint_17` (descriptors' on_message +0x40) | flags | 5: `FINISHED`, collidable; 0x2C: `QUIET`, collidable, `mark_for_deletion`; 0x92: `DROP_LIGHT`; 0x98: `QUIET`; 0x9F: C24(the message's player) | `true` for these five (0x9F whatever C24 returns), `false` else | each message; another |
| C19 | `suegg_entrypoint_18` (C10, C11, `su/coaster/hit`) | position, `Motion::anchor` | – | O6: position − last move; **[D]** K&R without `return`: void → the value | – |
| C20 | `suegg_entrypoint_19` (`su/coaster/fly`, `/hit`), `_20` (grenade, proximity) | `Motion::anchor`, `Motion::velocity` | – | O6: copies; **[D]** `s32` without `return` | – |
| C21 | `suegg_entrypoint_21` (`cheggfire`'s first_update) | light, its last position | `map_light_state` (4a) > 0: new light (`func_800C8A98`), stored, placed at the position, coloured from the caller's record (`func_800C8E84`), sized (`func_800C8E54`, the code's two floats), last position := position | the light stays none otherwise | 0 and 1 lights |
| C22 | `suegg_entrypoint_22` (C17) | light, last position | light set and (`sphere_is_visible(position, 450)` or the same for the last position) → place, last := position | – | light none; each visible |
| C23 | `suegg_entrypoint_23` (6 kinds) | – | `play_pooled_sound(8, false, position, the overlay's script)` | – | – |
| C24 | `func_80800DC0_suegg` (C7, C18) | flags | not in multiplayer and `is_busy` (`func_800F6CC8(player)`, 4c-1's facade; P4-08) → `QUIET`, C6 | `true` when removed | each test |
| C25 | `sueggmisc_entrypoint_0` (10 callers: 5b, 5c, 4d's `su/deflect`) | the marker's `flags` bit 0, its packed kind | – | bit clear → false; kinds 0x16D, 0x26C, 0x26D, 0x26E → true; 0x26F, 0x270 → the kind equals the first id of its actor's descriptor (`func_80100368(of_marker(marker))`, 4a); else false | each kind; bit clear |
| C26 | `sueggmisc_entrypoint_1` (5 kinds) | the actor's 12-bit id | C39 (actor id) → kind; C27 at the position; `give_item(main_player, C40 item, 1)`; `mark_for_deletion` | the C's extra copy of the kind is the same value | – |
| C27 | `sueggmisc_entrypoint_2` (C26, proximity, 4d `bs/firstp`) | – | `_fxsparkle_entrypoint_1(at, C40 sparkle colour)`, `func_800FC660(C40 jingle)` (4a `start_track`) | **[D]** K&R without a type: void | – |
| C28 | `sueggmisc_entrypoint_3` (`ch/potogoldgame`) | game flag 0xA31 | `set_progress_flag` | **[D]** `s32` without `return`: void | – |
| C29 | `func_80800000_sueggmove` (C31) | `Motion::velocity`, `vertical`, `target_yaw` | `delta_time`; `scale_into`, `add` (bt-core) | velocity.y += vertical × dt, raised to `target_yaw` × dt when below; step = velocity × dt; O6: the new point | velocity.y at the floor ±1 ulp |
| C30 | `sueggmove_entrypoint_0` (the marker-hit hook, set by C31) | the egg's `partner` | `of_marker(the hook's word)` | the hit marker as it comes (4b `MarkerHitHook<W>`'s first argument); **[D]** `int` without `return`: void (the hook type has none) | hit `None` and `Some` |
| C31 | `func_80800108_sueggmove`, `func_8080012C_sueggmove` (C33) | contact, bounce timer, bounces, `Motion::velocity`, rotation x/y, surface, position | contact := false; C29; 4b `set_marker_hit_hook(C30, the egg's marker)`; `segment_hit_with_margin(position, new, normal, the code's mask, 15)`; `clear_marker_hit_hook`; hit with bounces 0: velocity zeroed, `yaw_and_tilt_of_vector(normal)` into rotation x and y in the C's order (`None` leaves them, bt-core's contract), rotation x := `normalize_degrees(x − 90)`; hit with bounces: `reflect`, velocity.y := `max_f32(velocity.y, 250)`, then the bounce start (timer 0 → contact := true, timer := 8); surface := the hit's surface word; position := new | the store of −9000 at data +0x10 is not ported (O10: nothing reads it) | hit none; bounces 0 and 1; bounce timer 0 and 1 |
| C32 | `sueggmove_entrypoint_3`, `_5`, `_6`, `_8` (kinds, C15, C34) | contact; bounces; vertical, `target_yaw`; moving | – | `_6`: gravity into `Motion::vertical`, the terminal speed into `target_yaw` | – |
| C33 | `sueggmove_entrypoint_9` (C17) | bounce timer, position, `Motion::anchor` | timer − 1 if not 0; previous := position; moving = 1 → C31; anchor := position − previous | **[D]** `int` without `return`: void | moving 0, 1, 2 |
| C34 | `sueggmove_entrypoint_4` (C13) | `target_yaw`, `vertical`, `anchor`, contact, bounces, moving, bounce timer | `_8(1)` last | in the C's order | – |
| C35 | `sueggmove_entrypoint_7` (12 launches) | `Motion::velocity` | – | **[D]** the source is the caller's second argument, in the register; `s32` without `return`: void | – |
| C36 | `sueggmove_entrypoint_1`, `_2` (`ch/toothyfish`) | `partner`; surface | **[D]** `of_marker()` without arguments: the marker in the register | – | – |
| C37 | `sueggmove_entrypoint_10` (12 launches) | – | `segment_hit_with_margin(from, to, normal, the mask of C31, 15)` | the end point moved to the hit, as 4b's `to: &mut` says (O6: returned); the hit itself is discarded; **[D]** eight launches pass one, two or four arguments: the end point is the launch's second argument, in the register | hit and none |
| C38 | `func_800EE7F8` (listed under `eggs::motion`) | – | – | – | dropped: not a function of the TU (bt-core's `vec3::copy`; the mapping's fragment, Q-4c6-1) |
| C39 | `gcegg_entrypoint_0`, `_1` (C8, C26, C6, grenade, proximity) | `EggTypes` | – | the first row whose marker id (`_0`) or actor id (`_1`) matches → its kind; none → kind 0 (the unrolled search is a linear one; same result) | id of the first and last row; none |
| C40 | `gcegg_entrypoint_2` to `_5` (U1, C27, C26) | `EggTypes` | – | selection sound, jingle, sparkle colour, item | kind beyond the table: the original reads beside it: panic `"egg types: kind beyond the table"` (DEVIATIONS N-1, glitch candidate) |
| C41 | `gcegg_entrypoint_6` (U1) | `EggTypes` | 4b `ability_learned` unless the row's ability is the code's "always" value (0x3C) | – | the always value; learned or not; N-1 |
| C42 | `gcegg_entrypoint_7` (group 3, 4d `bs/firstp`, U5 explosion) | `EggTypes` | `in_multiplayer` | 1 outside multiplayer, else the row's hit kind | both; N-1 |

**Exceptions.** O6: C8 (tuple), C10 (`Option<PlayerSlot>`), C19, C20,
C29, C37 (the point). O7: C5 (the fader's dead store), C13, C31's order.
O10: data +0x10. **DEVIATIONS:** N-1, N-2.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| egg data block 0 (0x4C) | game state (per egg actor) | `EggState` (T1) |
| egg local block (+0x18, 0x20) | game state | 4b's `Motion` (T2): `anchor` holds the last step's move |
| actor +0x3C, +0x54 | game state (header) | `partner` (the marker last hit), `target_yaw` (the terminal fall speed): 5-0's fact table names, the eggs' use named in §8 |
| `D_80800200_gcegg` (records of 14 bytes) | initialised data | `EggTypes` (T4), ROM content, in `Players::egg_types` (Q-4c6-13) |
| `D_80800E40_suegg`, `D_80800E54`, `D_80800E64` | initialised data | the handler table (C1), two sound scripts (ROM content, `SoundScriptRef`) |

## 4. Types (ids T…)

```rust
/// T1. Data block 0 of every egg kind (0x4C bytes). U5's kinds use the
/// same type (their own bits in `flags`, the trail timer, the clockwork's
/// history).
pub struct EggState {
    pub sprite: EggSprite,          // +0x00 (0x0C)
    pub contact: bool,              // +0x0C [O1: literals 0/1]
    pub bounce_timer: u8,           // +0x0D
    pub bounces: u8,                // +0x0E [O1 not proved: `_5` stores its argument; tested `== 0`]
    pub moving: u8,                 // +0x0F [O1 not proved: `_8` stores its argument; tested `== 1`]
    // +0x10: O10 (written every step, read nowhere)
    pub homing: Homing,             // +0x14 (4d T22, embedded; +0x24 unused)
    pub trail_timer: f32,           // +0x28 (U5's trails)
    pub clockwork_history: Option<Box<[Vec3; 3]>>, // +0x2C: the clockwork's handle block (U5; bt-core's memory rule: a handle becomes an owned block)
    pub age: f32,                   // +0x30
    pub surface: i32,               // +0x34 (the last hit's surface word)
    pub homing_mode: HomingMode,    // +0x38
    pub flags: EggFlags,            // +0x39
    pub owner: PlayerSlot,          // +0x3A (an s16) [O5: C13's argument, a player slot from the launches]
    pub light: Option<LightId>,     // +0x3C [O4] (`bt_render::lighting::light_list::LightId`, P2-97)
    pub light_last_position: Vec3,  // +0x40
}
pub struct EggSprite { pub speed: f32, pub time: f32, pub frames: i32 } // +0x00, +0x04, +0x08
#[repr(u8)] pub enum HomingMode { Off = 1, Starting = 2, On = 3 } // [O2: every writer stores a literal]
/// +0x39 [O3]: FINISHED 0x80 (hit or done; C11's result), QUIET 0x40,
/// DROP_LIGHT 0x20; U5: VELOCITY_TRAIL 0x10 (normal), CONTROLLABLE 0x08
/// (clockwork).
pub struct EggFlags(pub u8);
/// The interface's `EggKind` (T27) gains its constants here (P: from the
/// kinds' getters, U5, and U1's and U3's literals; O2 not closed).
impl EggKind {
    pub const NONE: Self = Self(0); pub const BLUE: Self = Self(1); pub const FIRE: Self = Self(2);
    pub const ICE: Self = Self(3); pub const GRENADE: Self = Self(4); pub const CLOCKWORK: Self = Self(5);
    pub const PROXIMITY: Self = Self(6); pub const GOLDEN: Self = Self(7);
}
/// T4. The egg table (`gc/egg`), one row per kind.
pub struct EggTypes { pub rows: Vec<EggTypeRow> }
pub struct EggTypeRow {
    pub marker_id: i16, pub selection_sound: i16, pub actor_id: i16, pub jingle: i16, // +0x0, +0x2, +0x4, +0x6
    pub kind: EggKind, pub item: u8, pub ability: u8, pub hit_kind: u8, pub sparkle_colour: u8, // +0x8 … +0xC
}
```

T2 is 4b's `Motion` (no new type; Q-4c6-19). Catalogue: T1, `EggSprite`,
`HomingMode`, `EggFlags` (origin: the data block), T4, `EggTypeRow` (the
ROM table). `HomingMode` 0 (a block before C13) is not drawable: C13
writes it first.

## 5. Functions (ids F…)

All fixed unless marked (P). `EggActorBounds = ActorsWorld + KindStates +
CollisionWorld + PlayersState + PlayerStatesWorld + CombatWorld +
LightsWorld + SfxWorld + ProgressWorld + WorldOptions + ClockWorld`
(stand-in in `src/up.rs`). `actor: ActorIndex` throughout.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `suegg_entrypoint_0` | `hit_handlers<W>() -> MarkerHandlers<W>` | ported (Q-5-6 a) | C1 |
| F2 | `func_8080000C_suegg`, `func_80800064_suegg`, `_1` | `fn start_sprite<W>`, `fn advance_sprite<W>` (private), `set_sprite_speed<W>(world, actor, speed: f32)` | ported | C2–C4 |
| F3 | `_2` | `on_remove<W>(world, actor)` | ported | C5 |
| F4 | `_15` | – | dropped (empty; its one caller F3) | C5 |
| F5 | `_3`, `_4` | `finish<W>(world, actor)`, `remove<W>(world, actor, explode: bool)` | ported (two entry points, §6.8) | C6 |
| F6 | `_5` | `first_update<W>(world, actor)` | ported [D] | C7 |
| F7 | `_6` | `egg_impact<W>(world, egg: MarkerId) -> (Vec3, EggKind, i16)` (interface) | ported [D, O6] | C8 |
| F8 | `_7` | `egg_owner<W>(world, egg: MarkerId) -> PlayerSlot` (interface) | ported [D] | C9 |
| F9 | `func_80800390_suegg` | `fn player_in_path<W>(world, actor) -> Option<PlayerSlot>` (private) | ported [O4] | C10 |
| F10 | `_8`, `_9` | `hit_test<W>(world, actor) -> bool`, `hit_test_as<W>(world, actor, deflect: bool) -> bool` | ported | C11 |
| F11 | `_10` | `fn on_marker_hit<W>(…)` (the table's slot type) | ported [D] | C12 |
| F12 | `_11` | `spawn_egg<W>(world, id: ActorId, at: &Vec3, owner: PlayerSlot) -> ActorIndex` | ported | C13 |
| F13 | `_12`, `_13`, `_14` | `near_collect_point<W>`, `settled<W>`, `expired<W>` (each `-> bool`) | ported | C14–C16 |
| F14 | `_16` | `update<W>(world, actor)` | ported | C17 |
| F15 | `_17` | `on_message<W>(world, actor, message: Message, player: PlayerSlot) -> bool` | ported | C18 |
| F16 | `_18`, `_19`, `_20` | `previous_position<W>`, `last_move<W>`, `velocity<W>` (each `-> Vec3`) | ported [D, O6] | C19, C20 |
| F17 | `_21`, `_22` | `attach_light<W>(world, actor, colour: &LightColour)`, `fn follow_light<W>` (private) | ported | C21, C22 |
| F18 | `_23` | `bounce_sound<W>(world, actor)` | ported | C23 |
| F19 | `func_80800DC0_suegg` | `fn remove_if_player_out<W>(world, actor, player: PlayerSlot) -> bool` (P: the facade's meaning) | ported | C24 |
| F20 | `sueggmisc_entrypoint_0` | `is_egg<W>(world, marker: MarkerId) -> bool` (interface) | ported | C25 |
| F21 | `sueggmisc_entrypoint_1` | `collect<W>(world, actor)` | ported | C26 |
| F22 | `sueggmisc_entrypoint_2` | `egg_sparkle<W>(world, at: &Vec3, kind: EggKind)` | ported [D] | C27 |
| F23 | `sueggmisc_entrypoint_3` | `disable_homing_eggs<W>(world)` | ported [D] | C28 |
| F24 | `func_80800000_sueggmove` | `fn next_position<W>(world, actor, from: &Vec3) -> Vec3` (private) | ported [O6] | C29 |
| F25 | `sueggmove_entrypoint_0` | `fn record_hit_marker<W>(world, hit: Option<MarkerId>, egg: i32)` (a `MarkerHitHook<W>`) | ported [D] | C30 |
| F26 | `func_80800108_sueggmove` | `EggState::start_bounce(&mut self)` (private) | ported (level 1) | C31 |
| F27 | `func_8080012C_sueggmove` | `fn step<W>(world, actor)` (private) | ported | C31 |
| F28 | `sueggmove_entrypoint_3`, `_5`, `_6`, `_8` | `contact<W>`, `set_bounces<W>(…, u8)`, `set_fall<W>(…, gravity: f32, terminal: f32)`, `set_moving<W>(…, u8)` | ported | C32 |
| F29 | `sueggmove_entrypoint_4` | `fn init_motion<W>(world, actor)` | ported | C34 |
| F30 | `sueggmove_entrypoint_7` | `set_velocity<W>(world, actor, velocity: &Vec3)` | ported [D] | C35 |
| F31 | `sueggmove_entrypoint_9` | `fn update_motion<W>(world, actor)` | ported [D] | C33 |
| F32 | `sueggmove_entrypoint_1`, `_2` | `egg_hit_marker<W>(world, egg: MarkerId) -> Option<MarkerId>`, `egg_surface<W>(world, egg: MarkerId) -> i32` | ported [D] | C36 |
| F33 | `sueggmove_entrypoint_10` | `clip_launch<W>(world, from: &Vec3, to: Vec3) -> Vec3` | ported [D, O6] | C37 |
| F34 | `func_800EE7F8` | – | dropped (Q-4c6-1) | C38 |
| F35 | `gcegg_entrypoint_0`, `_1` | `EggTypes::kind_of_marker_id(&self, id: i32) -> EggKind`, `kind_of_actor_id` | ported (level 1) | C39 |
| F36 | `gcegg_entrypoint_2` to `_5` | `EggTypes::row(&self, kind: EggKind) -> &EggTypeRow` (N-1's panic) and the four field reads | ported (level 1) | C40 |
| F37 | `gcegg_entrypoint_6` | `egg_available<W>(world, kind: EggKind) -> bool` | ported | C41 |
| F38 | `gcegg_entrypoint_7` | `egg_hit_kind<W>(world, kind: EggKind) -> u8` (interface) | ported | C42 |

55 entries: 2 dropped (F4, F34), 53 ported. **Added to
`AbilitiesWorld`** (R-outside, for 5b, 5c and the minigames):
`egg_previous_position(egg: ActorIndex) -> Vec3`, `egg_last_move(egg:
ActorIndex) -> Vec3` (5b-1's `egg_position`, `egg_velocity`, Q-4c6-18),
`egg_hit_marker`, `egg_surface` (`ch/toothyfish`),
`eggs_disable_homing()` (`ch/potogoldgame`). The interface's four
(`egg_owner`, `egg_impact`, `is_egg`, `egg_hit_kind`) as declared. 4d and
the player's core call the module directly.

## 6. The cut

- `eggs/common.rs`: T1, `EggSprite`, `HomingMode`, `EggFlags`, F1 to F23.
  `eggs/motion.rs`: F24 to F33 (the step, the bounce, the launch clip).
  `eggs/types.rs`: T4, F35 to F38.
- F10 (43 lines): the two candidates (F9's player, the prop sweep) are
  found first; the private `fn nearer_wins(…) -> (Option<MarkerId>,
  Option<PlayerSlot>)` decides (strict `<`, the prop wins ties); then the
  two deliveries in the C's order (prop, then player).
- F12: the homing set-up is a helper `fn start_homing(…)` (the four calls
  in order), run only under the cheat test.
- F35: the C unrolls the search by four rows and tests the end after each
  four; the table's length is a multiple of four (the adapter checks it),
  so a plain loop gives the same answer.

## 7. Idioms

- F9: the C reuses its `actor` variable for the player's record inside
  the loop; the egg is not read after that point (checked), so the port
  keeps two names.
- C29: the floor compares a speed (velocity.y) with the terminal value
  times the frame's time, as the C does; not a unit error to fix (the
  launches' values are tuned for it).
- C33's copy of the position names its arguments in an unusual order in
  the C (a third argument the copy ignores): it is a plain copy of the
  position.
- C37: the launches call the probe for its effect on the end point
  (4b's segment test moves `to` to the hit); the port returns the point
  and the launch spawns there (U5).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| data +0x0C, +0x0D, +0x0E, +0x0F | `contact`, `bounce_timer`, `bounces` (bounces allowed: 0 sticks to the surface), `moving` |
| data +0x30, +0x34, +0x38, +0x3A | `age`, `surface`, `homing_mode`, `owner` |
| +0x39 bits | `FINISHED` (the kinds' `done`/`expired`/`hit` are one bit), `QUIET` (removed without the burst), `DROP_LIGHT` |
| local +0x18 | `Motion::anchor` holds `position − previous position` each step: the eggs' "last move" |
| actor +0x3C, +0x54 | `partner`: the marker whose model the last step hit (4b's hook); `target_yaw`: the terminal fall speed (`set_fall`) |
| `suegg_entrypoint_18`, `_19`, `_20` | `previous_position`, `last_move`, `velocity` |
| `sueggmove_entrypoint_10` | `clip_launch` |
| `gcegg` row bytes | `kind`, `item`, `ability`, `hit_kind`, `sparkle_colour` (P: +0xC from C27's use) |
| marker kinds 0x26F, 0x270 | the two explosion kinds' markers (U5: the explosion passes them to the area hit) |

## 9. For the specification and the adapter

- State: `EggState`, `Motion`, the header's `partner`, `target_yaw`,
  `rotation`, `position`, `scale`, lifecycle bit 17, behaviour bit 20, the
  marker's `centre.y`, `MarkerPacked::touches_triggers` (+0x2A, 0x04) and
  the prop's `CubePropFlags::frame()`; the collision querier and the marker-hit hook (both must be clear
  after C11 and C31); game flags 0xA31, 0x662.
- Adapter: `HomingMode` from the byte (1 to 3; 0 refused); `light` 0 →
  `None`; `owner` from the s16; `partner` from the marker pointer (5-0's
  rule, Q-5-5); `EggTypes` from the ROM table (rows of 14 bytes; length
  a multiple of four). The hook word of the marker-hit hook: C30's address
  → `record_hit_marker`.
- Specials: C14's three bounds; C15 2.8, 3.5; C16's cap and bound; C29's
  floor; C10's ties; C11 equal distances; C3 frames 0 (panic test);
  N-1 (panic test).
- Stubs in order: C11 (C10's calls, querier, sweep, deliveries); C13;
  C31 (hook set, segment test, hook clear).

## 10. Considered and rejected

- An egg-own local type with fields named `last_move`, `velocity`,
  `gravity`: the layout and the use are 4b's `Motion` (the move steps'
  block); a second type would duplicate it. The eggs' meaning is in §8.
- Keeping `func_800EE7F8` as an entry of `eggs::motion`: it is the vector
  copy of bt-core (the dump shows a fragment of C33 under its name).
- One `remove(explode)` without `finish`: the kinds call both entry points
  (§6.8).
- `EggTypes` as code constants: ROM content (G5, D-11).
- Naming C19/C20 `egg_position`/`egg_velocity` as 5b-1 asks: they return
  the previous position and the last step's move (a distance per frame,
  not a velocity); Q-4c6-18.

## 11. Open questions (ids Q-4c6-…)

- **Q-4c6-18. What `_suegg_entrypoint_6`, `_18`, `_19` return** (against
  the interface's line for `egg_impact`, and 5b-1's demand). The code
  subtracts the last step's move from the position: the first value of
  `egg_impact` and `_18` are the position before the last step; `_19` is
  the last step's move; `_20` the velocity. The halfword of `egg_impact`
  is the owner. Recommendation: the interface's doc line says so (no
  signature change); 5b-1 calls `egg_previous_position` and
  `egg_last_move`.
  (The alternative of keeping 5b-1's names is void: P2-161.)
  **Answered (2026-11-18, P2-161):** the group's reading is accepted; the interface's doc line for `egg_impact` says so, and 5b-1 adapts (`egg_previous_position`, `egg_last_move`).
- **Q-4c6-19. The eggs' local block is 4b's `Motion`** with `anchor`
  holding the last move: the eggs read it (C8, C19, C20). Demand on 4b
  (an earlier round): its doc line "no step reads it (the kinds' anchor)"
  gains "the eggs' last move". No type change.
  **Answered (2026-11-18, P4-05):** 4b-2 adds `Motion`'s doc line on `anchor` (part A's plan).
- **Q-4c6-20. Names the group needs from 4a, 4b and 4c-1** (L1: the
  placeholders C3, C7, C11 touch): 4a/4b the prop record's 5 frame bits
  (+0x0A), `MarkerPacked`'s bit (+0x2A, 0x04) (proposed `sprite_frame`,
  `hidden`, P), the prop sweep `func_800CD820` and `func_8010A590` (the
  collidable switch's off form) as 4b names them; 4c-1 the facades
  `func_800F551C` (a player's hit cylinder), `func_800F6CC8`,
  `func_800F693C`, `func_800F690C` (player tests the eggs use; names by
  4c-1).
  **Answered (2026-11-18, P4-08, part A's names):** the frame bits are 4a group 2's `CubePropFlags::frame()` / `set_frame` (bits 15..11); the packed bit is stage F's `MarkerPacked::touches_triggers()` (bit 10 of the word at +0x28), its setter `set_touches_triggers` (P) a stage-F code item, not `hidden`; the sweep is 4b-2's `first_marker_on_sweep` (F28); the collidable switch's off form is 4a group 3's `set_collidable(world, actor, false)` (F16) (C3, C7, C11).
  **Answered (2026-11-18, P4-08):** 4c-1's names (`api_by_slot.md` §11): `func_800F551C` merged into `extent`, `func_800F6CC8` `is_busy`, `func_800F693C` `in_first_person_class_of` (P), `func_800F690C` `has_flag_17` (P); the names of 4a and 4b are part A's.

## 12. Checks

- [x] The C of every function read in full; 55 entries in §5 once each.
- [x] Contract complete; no random draw.
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: `EggTypes::row` by kind (O14), N-1.
- [x] Closed sets: O1/O2/O3 per field (T1).
- [x] No `&mut` out-parameter; O6 per C8, C10, C19, C20, C29, C37.
- [x] No duplicate type (T2 is 4b's `Motion`; `Homing` is 4d's).
- [x] Functions over ~80 lines: none; F10 cut anyway (§6).
- [x] Declarations compiled (`src/eggs.rs`).
- Not checked: the [D] rows' assembly (C7, C8, C9, C12, C19, C20, C27,
  C28, C30, C33, C35, C36, C37); the divide check of C3; whether N-1 and
  N-2 are reachable.
