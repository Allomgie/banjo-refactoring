# Plan: `tower_of_tragedy::{contestant, podium, drop, light, exit_door, remote_display}` (from `ch/quiz.c`: 23 functions; `ch/quizexitdoor.c`; `ch/quizremotectrl.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`; `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `TAKEN_OVER` → `Message::POSSESSED` (1); `LET_GO` → `Message::RELEASED` (2); `HEAD_OFFSET` → `Message::ATTACH_POINT` (0x97). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name. Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6). Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97` (the callees' and the messages' main names in §5 and §6; `drop::release` and `podium::buzz` are public, PC_5c-6 §8). Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`;
the shared types and vocabulary in `tower_of_tragedy.md` (U6); the
contestants' rows and the host's functions in U7 and U8.

## 1. Summary

The quiz's six other kinds (5-0 N18: its parts):

- the **contestant** (0x529): a sister, the player's stand-in or a
  multiplayer player at a podium; sixteen states (listening, buzzing,
  right, wrong, doomed, under the drop, …) driven by the host's
  messages; it spawns its podium and its drop;
- the **podium** (0x52B): the buzzer's animation, light and voice;
- the **drop** (0x52C): the weight that falls on a loser, with shadow,
  dust, rumble and shake;
- the **light** (0x52E): flashes on a right answer;
- the **exit door** (0x4CD): fades out when the quiz is won;
- the **remote display** (0x217): the picture that spins in before a
  special question's scene, holds while the scene's camera runs and
  spins out.

The shape: six kind modules by 5-0's pattern, one file each, with their
state in typed local blocks (lights as `Option<LightId>`), the
contestant's eye blinks in data block 0, states as constants of
`AnimationIndex`. They reach the quiz (U6) and the contestants' rows
(U7) by direct calls, each other by messages and by the three public
functions `podium::buzz`, `drop::release`, and the contestant's
`doom_podium`.

## 2. Contract (ids C…)

"Me": the actor's variant as a `Contestant`. "Find": `_subaddiefind_
entrypoint_11(actor id, variant)`. "Light set-up": `func_800C8A98`,
then in the order given `func_800C8F64(0xF)`, `func_800C8E84`,
`func_800C8D4C`, `func_800C8CB8`, `func_800C8FE0`.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| **the contestant** | | | | | | | | | |
| C1 | `chquiz_entrypoint_1` | – | – | – | – | – | – | K7 | the slots |
| C2 | `func_80802628_chquiz` (first update) | w the variant | `func_80108B04(actor, 0)` | none | the variant less 0x32, in nine bits | the nine-bit field wraps | placements' variants 0x32 to 0x38 | – | – |
| C3 | `func_80802004_chquiz` (C7) | w the two lights | per light: the light set-up (flags, colour, radii, position, lit 1); between them `func_80103EF4` | none | – | – | – | – | – |
| C4 | `func_80802108_chquiz`, `func_8080216C_chquiz` (C8, C6) | r/w the lights | per light that exists: `func_800C8FE0(light, lit)`; `func_800C8B84(light)` and the slot cleared | none | – | – | – | – | – |
| C5 | `func_808021C8_chquiz` (C7) | r yaw | `_gcstatusDll_entrypoint_11`; the player is below it: `func_800F6438`; present: `func_800F8294`, `func_800F832C`, `func_800F4CEC(player, 0)` | none | – | – | player 0 to 3 | – | – |
| C6 | `func_808029A4_chquiz` (on remove) | r blinks, block 1 | per blink that exists `_chblink_entrypoint_3`; with block 1 `_suexpression_entrypoint_8(actor, 1)`; C4 (free) | none | – | – | – | – | – |
| C7 | `func_80802250_chquiz` (message "activated") | w blinks, lifecycle bit 24 | the quiz's `is_out(me)`: yes → `func_800FFAB0`, return. By me: the player: `func_800DA298(0x441)` → delete and return; `_chblink_entrypoint_1` twice, C5 at a point of ROM content; the second sister: one blink, bit 24; the first sister: bit 24; the four players: C5 at the own position (the third gets two blinks first). Then U7's `contestant_model` (with its `func_8009EA2C` for the player), `func_80103140(actor, model, the marker's animation)`, U7's scale, `func_80102FDC`, C3, `func_80102424(actor, the state number)` | none | a variant above 6: no blinks, then the rows are read beside the table (Q-5c6-8) | the model's low 16 bits | 0 to 6 | – | – |
| C8 | `func_80802434_chquiz` (C9, C10) | w partner | by state: lights lit or dark (C4); `BUZZING`: C12 with voice; `DOOMED`: C4 (free); `UNDER_DROP`: C16, the partner is the drop, C11; `SQUASHED`: find the podium, `func_800FFAB0` on it and on the actor, and for the player outside the replay `func_800D395C`, `func_800F54E4`, `func_800F4CC0`, `func_800F4CEC(player, 0x20)`, `func_800F7B9C(player, 0x91)` (the main player asked before each); `RELEASED`: `func_800F4CC0`, `func_800FFAB0`. Always `func_80102424(actor, state)` | none | states without a case: only the animation | – | 1 to 16 | – | – |
| C9 | `func_80802664_chquiz` (update) | r state number, partner | by state: listening: the quiz's `buzzed` is me → `BUZZING`. `BUZZING`: at the row's buzz time: send `QUIZ_BUZZED` to the contestants and to the host (its reply decides `HAS_FLOOR` or `BEATEN_TO_IT`); stopped: `BUZZER_HELD`. Cheering, celebrating, right: stopped → `IDLE`, else at a moment the quiz's `speak(Right)`. `WRONG`: stopped → `BARRED`, else `speak(Wrong)`. `DOOMED`: stopped → `UNDER_DROP`. `UNDER_DROP`: at two moments of the drop's animation `speak(Squashed)` twice, or for the second sister a sound. Then for a multiplayer player `func_801039E4(marker)`; with block 1 and resources `_suexpression_entrypoint_10` | none | – | – | every state | – | – |
| C10 | `func_80802A2C_chquiz` (message) | – | by message (§6's table) | the stage's two spawns convert the yaw to an integer: stops for 2^31 or more, before any store of the arm | answers 0 for messages it does not know and for some contestants' talk | – | every message of §6, the argument me and not me | the spawned actors as stub objects | – |
| C11 | `func_80803320_chquiz` (C8) | w the podium's partner | find the podium, `func_80102424(podium, 4)` | none | – | – | – | – | no podium: the original writes through NULL, the port panics |
| **the podium** | | | | | | | | | |
| C12 | `func_80803368_chquiz` (C8, C10) | w lifecycle bit 20, the light | find; `func_80102424(podium, 2)`; `_subaddieskeleton_entrypoint_2(marker, 4)`, and without the joint `func_80103EF4`; the light set-up (flags, colour, radii, position, lit 0) | none | a light the podium already has is overwritten (not freed) | – | – | – | – |
| C13 | `func_80803470_chquiz` (update) | r/w timer, light | `BUZZING`: stopped → timer, `LIT`; else at the buzz time: with bit 20 the quiz's `speak(Buzz)`; the light lit. `LIT`: `func_800D90A4(&timer)` → free the light, `IDLE` | none | – | – | timer around 0 | – | – |
| C14 | `func_80803588_chquiz` (message) | – | "activated": `func_80103140` with U7's podium model, `func_80102FDC`, `func_80102424`; 0x99: `func_80101074(table)` by me (five tables for seven contestants), 0 beyond; pre-draw: `func_801015D0`, `func_800DF744` twice by me and by state, and under the drop C15a | none | – | – | me 0 to 7 | the reply as a table reference | – |
| C15 | `func_80803910_chquiz` (on remove), `chquiz_entrypoint_2` | the light | `func_800C8B84` | none | – | – | – | – | – |
| C15a | the squash (in C10's and C14's pre-draw) | r partner | `func_80106790(partner)`; `func_80101F24(drop)`; past the first moment `func_800F10B4` and `func_800DF500(1.0, height, 1.0)` | none | no partner: nothing | – | progress around the two moments | – | – |
| **the drop** | | | | | | | | | |
| C16 | `func_80801C7C_chquiz` (C8, U8) | w the drop's lifecycle bit 16 | find the drop, `func_80102424(drop, 2)` | none | answers the drop's marker | – | 0 to 6 | – | no drop: the original stops, the port panics |
| C17 | `func_80801CC4_chquiz` (update), `chquiz_entrypoint_0` | r/w position, shake | `func_80101F24`; by the playing animation the sway or the scale and height; `_chbadshad_entrypoint_1(actor, landing, scale)`; `FALLING`: at a first moment send `QUIZ_DROP_RELEASED` to the host; else at the landing's moment two `func_800BBCB8`, `func_800C3F48`, `func_800187B4`, `func_800E15CC` (kept), `_subaddieaudioloop_entrypoint_2`; else stopped: `func_80101238(QUIZ_DROP_LANDED, 0)`, `func_80102424(actor, 3)`, the shake ended; before the landing's moment `_subaddieaudioloop_entrypoint_4`. `LANDED`: `func_8010C908(actor, position)` | none | the shake is ended with its kept number less one | – | the animation's timer around the three moments | – | – |
| **the light** | | | | | | | | | |
| C18 | `func_80803954_chquiz` (update), `chquiz_entrypoint_3` | r/w timer, light | `DARK`: `func_80103110(actor, 0)`; `SHINING`: `func_800D90A4(&timer)` → `func_800C8B84`, `func_80101FDC(actor, 1)` | none | – | – | – | – | – |
| C19 | `func_808039D4_chquiz` (message) | w light, timer | `QUIZ_LIGHT`: for an argument other than the player's: the light set-up (flags, colour, radii, position, lit 1), a sound for one variant, timer, `func_80103110(actor, 1)`, `func_80101FDC(actor, 2)`; for the player's: a sound. Pre-draw: `func_801015D0`, two `func_800DF744` by state | none | – | – | argument 0 to 6 | – | – |
| **the exit door** | | | | | | | | | |
| C20 | `func_80800000_chquizexitdoor` (update), `chquizexitdoor_entrypoint_0`, `func_80800124_chquizexitdoor` (on remove, empty) | r/w timer, alpha | `CLOSED`: `func_80103110(actor, 0)`; `FADING`: `func_800D90A4(&timer)` → `func_800DA544(0x440)`, `func_800FFAB0`; then the alpha from the timer | the alpha's conversion (after the flag and the mark): cannot stop for a timer in 0 to 2; stops for a NaN timer | – | the alpha's low byte | timer 0 to 2 and beside | – | – |
| C21 | `func_8080012C_chquizexitdoor` (message) | w timer | message 7: timer, `func_80101FDC(actor, 2)`, `func_80103110(actor, 1)`; answers 1; else 0 | none | – | – | – | – | – |
| **the remote display** | | | | | | | | | |
| C22 | `chquizremotectrl_entrypoint_0`, `func_808003A0` (on remove, empty), `func_808005E4` (message: 3 for a shot's end, else 0) | – | – | none | – | – | – | – | – |
| C23 | `func_80800000_chquizremotectrl`, `func_80800068_chquizremotectrl` | r/w `target_pitch`, `target_yaw`, the zoom's four bits | pulling back: `func_800D90A4(&target_pitch)`; closing in: `func_800D91EC(&target_pitch, 0.5)`; `func_800F10B4` | none | the zoom's four bits take the argument's low bits | – | zoom 0 to 3 | – | – |
| C24 | `func_8080012C_chquizremotectrl` | – | the quiz's `scene_node`, `func_800A5854(node)`; a fixed node: `_capod_entrypoint_21(marker, 0, node, flags)`; three node kinds: `_capod_entrypoint_13(marker, 0, node, flags)`; C23 (near) | none | other node kinds: no camera | – | kinds 0 to 9 | – | – |
| C25 | `func_808001BC_chquizremotectrl` | w distance, spin, timer | `func_80102424(actor, state)`; by the new state: `_glglobalsettings_entrypoint_3`, `func_800FC660`, C24; `func_800FC74C`, the quiz's `phase_limit(SCENE)`, C23; `func_800FC660`, C23; `func_800FC74C`, the quiz's `end_question_scene` | none | – | – | 1 to 5 | – | – |
| C26 | `func_808002C8_chquizremotectrl` (update) | timers | the quiz's `update`; by state: the spin's or the hold's timer (`func_800D90A4`), the hold also the quiz's `someone_buzzed`; C25; then C23's update | none | – | – | – | – | – |
| C27 | `func_808003A8_chquizremotectrl` (first update) | w position, rotation | `func_800CEA38(0, 1)`, C25 (1) | none | – | – | – | – | – |
| C28 | `func_80800410_chquizremotectrl` (draw) | r the quiz's camera; w the picture's third angle | the quiz's two camera getters; the view's save, clip range, pose, rebuild, load (`func_800E41CC`, `E3C8C`, `E39D8`, `E3CE8`, `E44FC`), `func_800E7C28`, `func_800E7CF4`; with a scale above 0: `func_800D674C`, `func_800DE498`; `func_80101870(actor, gfx)`; `func_800E4208`, `func_800E44FC` | none | – | – | spin 0 to 1, the four states | the picture's rotation as a state word (its third float is the variable) | – |

No exception to O6 or O7. One stop point with a named input: C10's
stage arm with a yaw of 3.0e9 (nothing is stored before it).

## 3. State (ids T…)

| Where | Class | Becomes |
|---|---|---|
| contestant: data block 0 (4 bytes: two halfwords) | game state | `contestant::Blinks` (T-R3); the descriptor's block (the constructor makes it) |
| contestant: local words 4 and 5 | game state | `ContestantLocal::lights` (T-R4) |
| contestant: +0x3C; lifecycle bit 24; data block 1 | game state | `Actor::partner` (the drop while under it); 4a's bit ("set by the constructor from kind flags": here set by the kind for the two sisters; 4a's accessor `lifecycle_bit_24`, Q-5c6-7, P1-17); 4a's expression |
| podium: local word 3; lifecycle bit 20; +0x3C; timer | game state | `PodiumLocal::light`; the view `buzzes_with_voice(actor)` over `kind_latch` (Q-5c6-7); `partner` (the drop); `Actor::timer` |
| drop: local word 3, words 4 to 6; lifecycle bit 16 | game state | `DropLocal::shake`, `landing`; bit 16 is 4a group 1's `visible` (Q-5c6-7, Q-5a1-3) |
| light: local word 7; timer | game state | `LightLocal::light`; `Actor::timer` |
| exit door: timer; alpha | game state | `Actor::timer`, `Actor::alpha` |
| remote display: local words 3 and 7; `target_pitch`, `target_yaw` as floats of its own; presentation bits 23 to 20; timer | game state | `RemoteDisplay` (T-R10); the two fields under 4a's names (the zoom's timer and progress; 5-0 §3.2 allows a float of the kind's own there); the view `zoom(actor) -> Zoom` over `kind_presentation_field` (Q-5c6-7); `Actor::timer` |
| `D_80800664_chquizremotectrl` (a float the draw writes) with `D_8080065C` before it | a variable with ROM content in front: together the picture's rotation | `RemoteDisplayContent::picture_rotation` in `Content::minigames.remote_display`; its first two angles are loaded, the third is state |
| `D_80800650_chquizremotectrl` | initialised data | `RemoteDisplayContent::picture_offset` |
| `D_80807314`, `D_8080731C`, `D_8080746C`, `D_80807474`, `D_808074C8`, `D_808074D0` (radii and colours) | initialised data | `PartsData`: three `LightRow`s |
| `D_80807328` (a point), `D_8080737C` to `D_80807444` (five animation tables), `D_8080723C`, `D_80807274`, `D_808072BC` (scripts), the kinds' animation tables | initialised data | `PartsData::banjo_position`, `podium_animations` (a reference per contestant), the scripts' references; the tables are the descriptors' and 4a's |
| the six descriptors | initialised data | `KindData` each |

## 4. Types (ids T-R…)

Compiled in `workers/p5/g5c6/src/tot/parts.rs`.

```rust
pub struct LightRow { pub radii: [f32; 2], pub colour: [u32; 3] }          // T-R1
pub struct PartsData { contestant_light, podium_light, answer_light: LightRow, banjo_position: Vec3,
    podium_animations: [AnimationTableRef; 7], drop_dust, drop_debris: ParticleScriptRef, drop_sound: SoundScriptRef } // T-R2
// contestant: states IDLE 1, CHEERING 2, LISTENING 3, LISTENING_AGAIN 4, BUZZING 5, BUZZER_HELD 6, BEATEN_TO_IT 7,
//   HAS_FLOOR 8, WRONG 9, BARRED 10, RIGHT 11, DOOMED 12, UNDER_DROP 13, CELEBRATING 14, SQUASHED 15, RELEASED 16
pub struct Blinks(pub [i16; 2]);                                            // T-R3 [O4: 0 none]
pub struct ContestantLocal { pub lights: [Option<LightId>; 2] }             // T-R4 [O4]
// podium: IDLE 1, BUZZING 2, LIT 3, UNDER_DROP 4
pub struct PodiumLocal { pub light: Option<LightId> }                       // T-R5
// drop: WAITING 1, FALLING 2, LANDED 3
pub struct DropLocal { pub shake: Option<ShakeRef>, pub landing: Vec3 }     // T-R6 [O4]
// light: DARK 1, SHINING 2; SHINE_SECONDS
pub struct LightLocal { pub light: Option<LightId> }                        // T-R7
// exit door: CLOSED 1, FADING 2; FADE_SECONDS
pub struct RemoteDisplayContent { pub picture_offset: Vec3, pub picture_rotation: Vec3 }   // T-R8
// remote display: SPINNING_IN 1, HOLDING 2, SPINNING_OUT 3, DONE 4, GONE 5
pub struct Zoom(pub u8);                                                    // T-R9 [O2]: NEAR 0, PULLING_BACK 1, FAR 2, CLOSING_IN 3
pub struct RemoteDisplay { pub distance: f32, pub spin: f32 }               // T-R10
```

- Every local-block state lists only the words its kind uses, at the
  offsets in the scratch file; `Default` is the zeroed block (a light
  handle of 0 is `None`; `LightId` is `bt_render`'s).
- `DropLocal::shake` holds what the shake's starter answers; the drop
  ends the shake with that number less one (as the original; 5a-1's
  arch grill has the same pair of calls: the owner of `stop_shake`
  decides whether the one less is the caller's or its own).
- The contestant and the podium answer message 0x99 with their
  animation table: `ReplyRef::AnimationTable(AnimationTableRef)`
  (Q-5c6-10) [O14].
- Catalogue: the seven state types (origins: the local blocks and data
  block 0 of the kinds), `PartsData`, `RemoteDisplayContent`
  (alias `Mass45QuizDisplay` for the actor's two floats the TU views).

## 5. Functions (ids F-R…)

All `W: HostWorld` (U7's bundle with what the parts add); hooks have
the hooks' signatures (`fn(world, actor)`, the message hook, the draw
hook).

| Id | Original | Rust item | Contract | |
|---|---|---|---|---|
| F-R1 | `chquiz_entrypoint_1` | `contestant::contestant_entry`, `contestant_info` | C1 | fixed |
| F-R2 | `func_80802004_chquiz` | `contestant::make_lights(world, actor)` (private) | C3 | fixed |
| F-R3 | `func_80802108_chquiz` | `contestant::set_lights_lit(world, actor, lit: bool)` (private) | C4 | fixed |
| F-R4 | `func_8080216C_chquiz` | `contestant::free_lights(world, actor)` (private) | C4 | fixed |
| F-R5 | `func_808021C8_chquiz` | `contestant::place_player(world, actor, player: i32, position: &Vec3)` (private) | C5 | fixed |
| F-R6 | `func_80802250_chquiz` | `contestant::set_up(world, actor)` (private) | C7 | fixed |
| F-R7 | `func_80802434_chquiz` | `contestant::enter(world, actor, state: AnimationIndex)` (private) | C8 | fixed |
| F-R8 | `func_80802628_chquiz` | `contestant::first_update` (hook) | C2 | fixed |
| F-R9 | `func_80802664_chquiz` | `contestant::update` (hook) | C9 | fixed |
| F-R10 | `func_808029A4_chquiz` | `contestant::on_remove` (hook) | C6 | fixed |
| F-R11 | `func_80802A2C_chquiz` | `contestant::on_message` (hook); helpers `spawn_stage(world, actor) -> i32`, `pre_draw(world, actor)`, `start_talking(world, actor) -> i32` | C10 | fixed (helpers preferred) |
| F-R12 | `func_80803320_chquiz` | `contestant::doom_podium(world, contestant: Contestant, drop: Option<MarkerId>)` (private) | C11 | fixed |
| F-R13 | `chquiz_entrypoint_2` | `podium::podium_entry`, `podium_info` | C15 | fixed |
| F-R14 | `func_80803368_chquiz` | `podium::buzz(world, contestant: Contestant, with_voice: bool)` (public: the contestant calls it) | C12 | fixed |
| F-R15 | `func_80803470_chquiz` | `podium::update` (hook) | C13 | fixed |
| F-R16 | `func_80803588_chquiz` | `podium::on_message` (hook); helper `pre_draw` | C14 | fixed |
| F-R17 | `func_80803910_chquiz` | `podium::on_remove` (hook) | C15 | fixed |
| F-R18 | `chquiz_entrypoint_0` | `drop::drop_entry`, `drop_info` | C17 | fixed |
| F-R19 | `func_80801C7C_chquiz` | `drop::release(world, contestant: Contestant) -> Option<MarkerId>` (public: the contestant and the show call it) | C16 | fixed |
| F-R20 | `func_80801CC4_chquiz` | `drop::update` (hook) | C17 | fixed |
| F-R21 | `chquiz_entrypoint_3` | `light::light_entry`, `light_info` | C18 | fixed |
| F-R22 | `func_80803954_chquiz` | `light::update` (hook) | C18 | fixed |
| F-R23 | `func_808039D4_chquiz` | `light::on_message` (hook) | C19 | fixed |
| F-R24 | `chquizexitdoor_entrypoint_0` | `exit_door::exit_door_entry`, `exit_door_info` | C20 | fixed |
| F-R25 | `func_80800000_chquizexitdoor` | `exit_door::update` (hook) | C20 | fixed |
| F-R26 | `func_80800124_chquizexitdoor` | `exit_door::on_remove` (hook, empty: it stays a hook, since the framework marks "the remove hook ran" only for a kind that has one) | C20 | fixed |
| F-R27 | `func_8080012C_chquizexitdoor` | `exit_door::on_message` (hook) | C21 | fixed |
| F-R28 | `chquizremotectrl_entrypoint_0` | `remote_display::remote_display_entry`, `remote_display_info` | C22 | fixed |
| F-R29 | `func_80800000_chquizremotectrl` | `remote_display::set_zoom(world, actor, zoom: Zoom)` (private) | C23 | fixed |
| F-R30 | `func_80800068_chquizremotectrl` | `remote_display::update_zoom(world, actor)` (private) | C23 | fixed |
| F-R31 | `func_8080012C_chquizremotectrl` | `remote_display::start_scene_camera(world, actor)` (private) | C24 | fixed |
| F-R32 | `func_808001BC_chquizremotectrl` | `remote_display::enter(world, actor, state: AnimationIndex)` (private) | C25 | fixed |
| F-R33 | `func_808002C8_chquizremotectrl` | `remote_display::update` (hook) | C26 | fixed |
| F-R34 | `func_808003A0_chquizremotectrl` | `remote_display::on_remove` (hook, empty; as F-R26) | C22 | fixed |
| F-R35 | `func_808003A8_chquizremotectrl` | `remote_display::first_update` (hook) | C27 | fixed |
| F-R36 | `func_80800410_chquizremotectrl` | `remote_display::draw` (draw hook) | C28 | fixed |
| F-R37 | `func_808005E4_chquizremotectrl` | `remote_display::on_message` (hook) | C22 | fixed |
| F-R38 | – | `contestant_of(world, actor) -> Contestant` (the variant); `make_light(world, row: &LightRow, position: &Vec3, lit: bool) -> LightId` (private to the module: C3, C12, C19 and U8's flash repeat the set-up, see §6); `squash_under_drop(world, drop: Option<MarkerId>)` (C15a: the contestant's and the podium's pre-draw) | – | preferred |

37 originals, 37 ported. `drop::release` answers the drop's marker (the
original returns the actor's first word). The descriptors, from the C
that defines them: contestant: update, the paths' alternative update,
the standard draw of `func_801018A4`, on remove, the combat's standard
handlers, data block 0 (`Blinks`), first update, the standard spawn,
message. Podium: as the contestant without first update and data block.
Drop: update, the paths' alternative update, `func_80101870`'s draw,
the standard handlers, the standard spawn; no message hook (the drop
accepts no messages by its hooks; the framework's rule for a missing
hook holds). Light: update, the standard draw of `func_801018A4`,
handlers, spawn, message. Exit door: update, `func_80101870`'s draw,
on remove, spawn, message. Remote display: update, draw, on remove,
first update, spawn, message.

**Bound (erratum above; plan check 5c-6):** the six kinds share U7's
`HostServices` (one family for the module, K3), with one method per
callee below whose bound lies outside `ActorWorld`.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Every
callee is on main (paths below `bt_game_core` unless a crate is named):

- The lights: `bt_render::lighting::light_list`'s `allocate(defaults) -> LightId`, `reset_to_defaults`, `set_position`, `set_radii(&[f32; 2])`, `set_color(&[u32; 3])`, `set_flags`, `set_lit` (as planned).
- The eye blinks (`_chblink_entrypoint_1` to `_4`) → `actors::framework::eye_blink`: `EyeBlink::new(rng, eye_set)`, `update(rng, tables, time)`, `free(self)`, `apply_eye_blink(world, blink, tables)` (the blink is owned by the contestant, no handle: `Blinks` holds `EyeBlink` values).
- The expression (`_suexpression_entrypoint_7`, `_8`, `_10`, `_12`) → `actors::framework::expression`: `acquire_expression(tables, slot, model)`, `release_expression(slot)`, `update_expression(world, actor, target)`, `set_look_limits(yaw_limit, pitch_limit)`.
- `_subaddiefind_entrypoint_11` → `actors::framework::kit::find::actor_by_instance(framework, id, instance) -> Option<ActorIndex>`.
- `_chbadshad_entrypoint_1` (the plan's "shadow's entry point 1") → `actors::framework::shadow::place_shadow(world, owner, position, scale)`.
- The loop sound (`_subaddieaudioloop_entrypoint_2`, `_4`) → `kit::audio::{stop_loop_sound, update_loop_sound}`; `_subaddieaudioquick_entrypoint_3`, `_4` → `kit::audio::{play_one_shot_at, play_one_shot_at_any}`; `_subaddieskeleton_entrypoint_0`, `_2` → `kit::skeleton::{bone_position, drawn_point}`.
- `func_800F4CEC`, `func_800F4CC0` → `actors::player::state_machine::control_mask`'s `ControlMaskStack::{push(mask), pop()}`; `func_800F7B9C` → `state_machine::send_interrupt`; `place`, `set_rotation`, `is_present` as U2 names them (`actors::player::lifecycle::place`, `Player::set_rotation`, `api::queries::is_present`).
- `SessionWorld`: `in_multiplayer`, `in_replay_mode`, `player_count` (erratum above).
- The camera: `func_800A5854` `node_kind` → `subsystems::camera::nodes`' `kind_of(node) -> u8`; `start_fixed_camera`, `start_node_camera` → `subsystems::camera::pod`'s free functions (`W: PodWorld`, the camera first); the shake: `func_800E15CC` → `subsystems::camera::shakes::start_shake` and `func_800E1720` → `Shakes::stop(shake: ShakeRef)`.
- `func_8010C908` → `subsystems::physics::push_out::push_players_out_of_actor_scaled` (`W: PhysicsEnv`).
- `func_800CEA38` → `subsystems::timers::set_timer_sounds_when_gated(world, slot, on: u8)`.
- `func_800FC74C` → `MusicWorld::stop_track(track)` (`actors::framework::world`).
- The model's draw: `func_800DE498` → `bt_render::model::draw::draw`; `func_800DF500`, `func_800DF744` → `bt_render::model::settings`' `set_extra_scale(x, y, z)`, `set_part_selector(index, value)`; the draw's eight functions in `bt_render::camera` and `::gfx::frame` as planned.
- `func_800187B4` → `bt_input::controller`'s `request` (the rumble).
- `_glglobalsettings_entrypoint_3` → `subsystems::progress::global_settings::widescreen_enabled(world) -> bool` (`W: ProgressWorld`); `ProgressWorld::widescreen_enabled` also exists.
- `_chlightfader_entrypoint_1` → `subsystems::effects::lights::fader::fade_out_light`.
- The messages: 0x3D `DEFERRED_SETUP` → main's `Message::AFTER_LOOP` (the deferred send's message); 0x99 `ANIMATION_TABLE` → main's `Message::ANIMATION_TABLE`, its reply `ReplyRef::AnimationTable(AnimationTableRef)`; 1, 2 → `Message::POSSESSED`, `Message::RELEASED` (on main); 0x97 `ATTACH_POINT` is **not on main** (D-W5-70: the first unit that needs it adds it; PC_5c-6 M4); 7 `OPEN` (the exit door's) is `interactables::door`'s module constant on main, not a catalogue constant: the exit door's own module constant, as the door's; 0x1F `PRE_DRAW`, 0x29/0x2A `RESOURCES_ACQUIRED`/`RESOURCES_RELEASED`, 0x95 `ACTIVATED` as the catalogue names them.
- Game flag 0x440 `QUIZ_EXIT_OPEN`: not on main, new as planned.

## 6. The cut

**Files** (one per kind, as the mapping's modules): `contestant.rs`,
`podium.rs`, `drop.rs`, `light.rs`, `exit_door.rs`, `remote_display.rs`
under `tower_of_tragedy/`; `PartsData`, `LightRow`, `contestant_of`,
`make_light` and `squash_under_drop` in `tower_of_tragedy.rs`.

**The contestant's message hook (280 lines of C)** is a `match` on the
message; arms of more than a call are helpers:

| Message | Arm |
|---|---|
| `AFTER_LOOP` (0x3D, the framework's deferred message of the first update) | `spawn_stage`: the drop unless one exists (placed below the contestant, its landing point the contestant's place), then either "out": the drop lies landed and the contestant is removed, or the podium |
| `ANIMATION_TABLE` (0x99) | the animation table as the reply (`ReplyRef::AnimationTable`) |
| `ACTIVATED` | `set_up` |
| `QUIZ_LISTEN`, `QUIZ_BUZZED`, `QUIZ_RIGHT`, `QUIZ_WRONG`, `QUIZ_SECOND_CHANCE`, `QUIZ_VERDICT`, `QUIZ_DROP_LANDED`, `QUIZ_RESUME`, `QUIZ_RELEASE_PLAYER`, `QUIZ_CHEER`, `QUIZ_REST` | one `enter` each, on the condition of §7 |
| `POSSESSED`, `RELEASED` (1, 2; the second player takes a baddy over and lets it go: ARCHITECTURE §4.18) | the quiz's `set_player` |
| `ATTACH_POINT` (0x97) | a point above the head as the reply vector |
| pre-draw (0x1F) | `pre_draw`: the model's parts by contestant (rows of pairs, literals of the code: a `const` table of the file), the blinks, the squash |
| `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED` (0x29, 0x2A; the plan's "talk starts, talk ends") | `start_talking`: the expression's animation by contestant (a `const` table); five contestants talk, the others answer 0 |

**Repeated blocks:**

- The light's set-up occurs four times (C3 twice in a loop, C12, C19;
  U8's flash a fifth time) with the setters in **different orders**
  (C3: flags, colour, radii, position, lit; C12 and C19 the same; U8's
  flash: position, flags, radii, colour). `make_light` serves C3, C12
  and C19 [O7: the same five setters in the same order; the stubs' log
  compares it]; the flash keeps its own order.
- The squash (C15a) twice: `squash_under_drop`.
- "Find the actor of a kind with my variant" five times:
  `kit::find`'s function, no helper.

No function exceeds 80 lines once the message hook is cut; the drop's
update (63 lines) keeps its three parts in order: the pose by the
animation, the shadow, the state's events.

## 7. Idioms

- The contestant's reactions, in the problem's terms: `QUIZ_BUZZED`:
  everyone but the one named is beaten to it. `QUIZ_RIGHT`, `QUIZ_WRONG`,
  `QUIZ_RELEASE_PLAYER`, `QUIZ_CHEER`: only the one named.
  `QUIZ_SECOND_CHANCE`: everyone who is neither wrong nor barred
  listens again. `QUIZ_VERDICT`: single player: the one named is
  doomed, the others celebrate; multiplayer: the one named celebrates,
  the others are doomed. `QUIZ_DROP_LANDED`: who is under the drop is
  squashed. `QUIZ_RESUME`: who had buzzed holds the buzzer (and the
  podium buzzes without a voice), the others are beaten to it.
- C9, `BUZZING`: the send to the contestants comes first, then the send
  to the host, whose reply is read (non-zero: the host took the buzz).
- C7 returns early twice (out; the player after the quiz is won): the
  model and the lights are then not set up.
- C2's variant arithmetic is in the nine-bit field; write it with the
  variant's accessor (`set_variant(variant.wrapping_sub(0x32))`
  truncated by the setter).
- The drop's pose is chosen by the animation the state number plays
  (two animations, literals of the code); the events by the state
  number. Keep the two switches apart.
- C17's events in `FALLING` are an `if / else if / else if` chain on
  the animation's timer (only one fires per frame), then the loop sound
  on its own condition.
- The exit door's alpha is written every frame of `FADING`, also in the
  frame that marks the door for deletion.
- The remote display's `enter` plays the animation first and then acts
  on the actor's state number (which the animation call has just set):
  for the states 1 to 5 that is the argument.
- R-local: every kind looks its actor up again after a send, a find or
  a spawn (K5 point 4); the contestant holds no borrow of its lights
  across the light functions (copy the two ids out).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `unk74_7` of the six kinds | `contestant_of(actor)` |
| contestant: `actorData[4]`, `[5]`; block 0 | `lights`; `Blinks` |
| podium: `actorData[3]`, `unk64_20` | `light`, `buzzes_with_voice` |
| drop: `actorData[3]`, `[4..6]` | `shake`, `landing` |
| light: +0x34 | `light` |
| remote display: `actorData[3]`, `[7]`, +0x50, +0x54, `unk79_4`, `D_80800664` | `distance`, `spin`, the zoom's timer (`target_pitch`), the zoom's progress (`target_yaw`), `Zoom`, `picture_rotation.z` |
| the states | the constants of §4 |
| messages | U8's `Message` constants; 0x3D, 0x97, 0x99, 1, 2, 7 under their owners' names (Q-5c6-11). Plan check 5c-6, main's names: `Message::AFTER_LOOP` (0x3D, was `DEFERRED_SETUP`), `Message::ATTACH_POINT` (0x97, not yet on main, D-W5-70), `Message::ANIMATION_TABLE` (0x99), `Message::POSSESSED` (1), `Message::RELEASED` (2), `OPEN` (7, a module constant as `interactables::door`'s) |
| game flag 0x440 | `QUIZ_EXIT_OPEN` |
| tracks 0x1D, 0x1E; the model 0x9A1 | constants of the file: `SPIN_OUT_JINGLE`, `SPIN_IN_JINGLE`, `CURTAIN_MODEL` (P: named after its use, the model drawn while the picture spins) |
| the functions | §5 |

## 9. For the specification and the adapter

- Each hook as an entry with the overlay loaded (`chquiz`,
  `chquizexitdoor`, `chquizremotectrl`); the actor with its local
  block's model, the contestant's data block 0, the variant 0 to 7
  (0x32 to 0x39 for C2), the state number over all 64 values (Q-5-9).
- Lights: the handle words 0 and non-zero; the lighting functions are
  stubs with their arguments (the rows as pointees by symbol).
- C9: the animation's timer around each moment (the buzz time is ROM
  content per contestant: the cases place the timer before, on and
  after it); the host's reply to the buzz 0 and 1.
- C10: every message of §6 with the argument equal to and different
  from the variant; `spawn_stage` with and without a drop found, the
  three "out" conditions, a yaw of 3.0e9 (the stop).
- C13, C18, C20, C26: the timers at 0, the delta, above; the exit
  door's timer also beyond 2 and a NaN pattern (the stop on both
  sides, or excluded with a reason if the framework can never store
  one).
- C17: the drop's animation timer around the three moments and the
  squash's two.
- C23: `target_pitch` at 0, 0.5 and beside; the zoom's bits 0 to 3 and
  4 to 15 (no case).
- C28: the draw's stubs log the view's and the model's calls; the
  picture's rotation is a state word of three floats at
  `D_8080065C_chquizremotectrl`.
- The quiz's functions run under `allow` with U6's state (as U8).
- Unit tests: the six descriptors' slots; `Default` of every state type
  maps to zeros; the contestant's reactions by message for every
  contestant (a table from §7).
- Runner: nothing beyond 5-0's trial points (hooks of an overlay as
  entries; a data block in a case).

## 10. Considered and rejected

- **One "quiz actor" kind with a role enum:** six descriptors with
  different hooks and models; the original has six kinds.
- **An enum for the contestant's states:** the state number is 4a's
  field, stored by the animation calls; constants of `AnimationIndex`
  (K2).
- **A `Light` wrapper type that frees itself:** the lights are handles
  of `bt_render`'s list; the frees and their order are stub calls.
- **`make_light` for U8's flash too:** another order of the setters
  [O7].
- **The contestant's three tables (model parts, talk animations, the
  verdict's reactions) as ROM content:** they are literals of the code
  (`switch` cases): code constants (R-1.10).
- **Merging the podium's five animation tables' choice into the
  contestants' rows:** it is a `switch` of the code over ROM tables;
  `PartsData::podium_animations` holds the reference per contestant as
  the code's `match` gives it (the loader fills seven references from
  five tables).
- **The remote display's rotation as a field of its actor's state:**
  the variable is the overlay's, shared by whatever display exists, and
  outlives the actor.

## 11. Open questions

Q-5c6-7 (the kinds' own bits: the contestant's bit 24, the podium's bit
20, the drop's bit 16, the display's four bits), Q-5c6-8 (the variant's
domain), Q-5c6-10 (the reply's animation table), Q-5c6-11 (the
messages' names) of `minigame.md`.

## 12. Checks

- [x] All 37 functions read in full; each once in §5.
- [x] Contract complete (per kind); stop points and wraps filled; the
      stopping input of C10 named.
- [x] Thresholds: the timers, the animations' moments, the squash's
      band (§9).
- [x] Pointers into tables cite O14 (the animation tables, the rows);
      lights and the shake are `Option`s of ids [O4].
- [x] Sets and sentinels cite O2, O4.
- [x] No `&mut` output.
- [x] No duplicate type (`LightId` is `bt_render`'s; `ShakeRef`,
      `AnimationIndex`, `AnimationTableRef` the earlier plans').
- [x] The long message hook has its helpers; at most four parameters.
- [x] Repeated blocks: `make_light` (O7 checked, the flash excluded),
      `squash_under_drop`.
- [x] Names; ROM content; no values, bodies, C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: the meaning of messages 0x3D, 0x97 and 0x99 in their
      senders (the framework's and the kit's plans name them or will);
      the drop's bit 16 and the sisters' bit 24 in the framework; what
      the model 0x9A1 shows.
