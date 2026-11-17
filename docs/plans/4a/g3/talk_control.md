# Plan: `actors::framework::kit::{talk, item_exchange, joy}` (from `su/baddie/dialog.c`, `item.c`, `joy.c`; decomp `dd255b2`)

Read `damage_targets.md` §0 first (files, flag views, up-calls,
questions against the interface plan).

## 1. Summary

`talk` (25 functions): when an actor may talk to the player (in range,
the player able to talk, one or both facing the other, with or without
the talk button), the two data-driven "approach" dialogs that nearly
every talking kind uses, starting a dialog, and the four messages the
dialog system sends back to an actor. `item_exchange` (5): an actor
waits for the player to hold out an item, lets it travel, then takes it
(jingle, deletion, the item count, a message). `joy` (11): the pad of an
actor a player drives: the stick as a heading relative to the camera,
buttons, rumble.

Shape: free functions; `ItemExchange` is a kit struct the kind embeds;
the approach rules are typed tables the kinds supply (their data is wave
5's ROM content, the row types are declared here). The pads and the
rumble are `bt_input`'s, reached directly through `EngineWorld`
(R-lower form 1).

## 2. Contract (ids C…)

`dN`, `iN`, `jN` are the entry points of `dialog.c`, `item.c`, `joy.c`;
`d:XXXX` the static `func_8080XXXX_subaddiedialog`. "Sense" is
`Framework::player_sense`. Unless a row says otherwise: no stop point, no
wrap, no random draw.

**talk**

| Id | Original, callers | Reads / writes | Calls, in order | Raw values | Domain, specials |
|---|---|---|---|---|---|
| C1 | `d:0000`; the TU | sense | `PlayerSense::player_within(point, range)` when any of the classes' low three bits is set, else `player_within_cylinder(point, range, 150, -150)` | – | classes 0, 1, 8 |
| C2 | `d0`; kinds | behaviour bit 30 (the latch) | latched: C1, and the latch becomes its answer (false is returned). Else `d1`; on true the latch is set | fires once per visit of the player | – |
| C3 | `d1`, `d2`, `d3` | sense | C1; `main_player`, `can_talk(slot, all ones, classes)`; `d2`: C5; `d3`: C5 then C6; a failed facing test calls C7 and gives false | – | – |
| C4 | `d4`, `d5`, `d6`, `d:1208` | sense, the pad of the game's player | C1 (`d4`: only with a point; `d:1208`: with the sphere bit added for `SPHERE_RANGE`); `d5`: C5, `d6`: C5 then C6 (failures give 0 without C7); the B button's hold count of pad 0 must be exactly 1; `main_player`, `can_talk_on_button` | the result is `can_talk_on_button`'s word as it is | hold counts 0, 1, 2 |
| C5 | `d:110C` | sense position | `main_player`, `yaw_of`, `yaw_between_points(player, point)`, `signed_angle_difference`, `abs_f32` | strictly below the angle; the range parameter is not read | the difference equal to the angle |
| C6 | `d:118C` | sense position | `yaw_between_points(point, player)`, `signed_angle_difference`, `abs_f32` | the yaw is an integer made a float | as C5 |
| C7 | `d:141C` | – | `main_player`, `cancel_talk` | the original returns 0 for its callers' `return` | – |
| C8 | `d7`; kinds | the latch; the dialog's row | §6's three cases; per case its tests, then C12, then the flag or latch, then the animation | the result is the dialog started, 0 for none; see §6 for which failure cancels (C7) | each case, each failing test |
| C9 | `d8`; kinds | as C8, and the rows of texts | `main_player` once; per row up to three `has_transformation_in` (short-circuited by the role already found); then §6's cases with C11 before the start | – | no row for the player's form; two rows of one role (the first counts) |
| C10 | `d9`, `d10` | – | `d9`: `main_player`, per row `has_transformation_in` and C11; `d10`: none | `d9`: the role of the first row for the player's form whose resolved dialog is the asked one, 0 for none. `d10`: true for a role other than 0 and 3 ([D]: the false path returns 0, assembly) | – |
| C11 | `d:10C8` | – | for a negative dialog: `send_message(actor, RESOLVE_DIALOG, argument)` | **Wrap:** the argument is the role in the high half and the low 16 bits of the negated dialog in the low half; the reply is the dialog | dialog -1, -0x8000 |
| C12 | `d11`; the TU, kinds | – | `start_dialog(dialog, options, camera_target, owner, argument)` | the answer as it is; the argument is an `s16` | – |
| C13 | `d12`, `d13`, `d14`, `d15`; `gc/dialog/exec` | – | `send_to_marker(target, message, argument)` | **Wrap:** the argument is the two values' low halves, the first in the high half; [D] the reply is returned (two callers use it) | values above 0xFFFF |
| C14 | `d:1394`, `d:13E4` | the latch | with `ONCE_PER_ACTOR` the latch is read / set; else `progress_flag(flag)` / `set_progress_flag(flag)` | `d:1394`: pending when the flag is not 0 and not set ([D]: a flag of 0 gives false, assembly) | flag 0 |
| C15 | `d16`; 3 kinds | – | `in_cutscene`; `main_player`, `is_present` (not asked for slot -1); `can_interact`; `dialog_active` | each asked only when the one before allowed | main player -1 |

**item_exchange**

| Id | Original, callers | Reads / writes | Calls | Raw values | Domain |
|---|---|---|---|---|---|
| C16 | `i0`, `i1`; 10 kinds | the state's 0x14 bytes | – | **Wrap:** item and radius keep their low 16 bits, options and count their low 8 | – |
| C17 | `i2` | phase, `input_frozen`, elapsed, the tracked actor | `set_input_frozen(true)` first | – | – |
| C18 | `i3` | the state; the carried actor's lifecycle bits 23 and 22 | the frame's delta is added to `elapsed` first, in every phase. Waiting: `offers_item(position, radius, item, receiver's marker)`, `held_item`, `held_item_ready`; then group 1's `model_centre` when no point is given, `held_item_marker`, `TrackedActor::track`, `hand_over_to(point)`. On its way: `validate`; gone: C19 with no item; there: `actor`, and C19 with it once neither bit is set. Finishing: `set_input_frozen(false)` if frozen, clear, true | the radius is an integer made a float; a phase outside 1 to 3 does nothing [O2] | each phase; the item deleted on its way |
| C19 | `i:0224` | options, count, item | `start_track(EXCHANGE_JINGLE)` with `JINGLE`; `mark_for_deletion(item)` with `DELETE_ITEM` and an item; clear the tracked actor; with a count: `item_counter(item)`, `add_to_counter(counter, -count)`; `send_message(receiver, ITEM_RECEIVED, item)` | the phase becomes finishing | options 0 to 3; count 0 |

**joy**

| Id | Original, callers | Reads / writes | Calls | Raw values, stops | Domain |
|---|---|---|---|---|---|
| C20 | `j0`, `j2`; 6 kinds | lifecycle 28..27 | the pad's stick direction (`j2`: with the mode); for a moved stick `camera_yaw`, `normalize_degrees` | at rest the fallback is normalised and returned. **Stop:** the camera's yaw is converted to an integer (before the sum), and the normalised sum again | camera yaw in [0, 360) |
| C21 | `j1`, `j4`, `j5` | lifecycle 28..27 | the pad's shoulder hold counts; `j4`, `j5`: then the face and C hold counts | `j1`: the first shoulder count is 1. `j4`: the first shoulder count, or the first or second face count, is not 0. `j5`: one of the three is exactly 1 | counts 0, 1, 2 |
| C22 | `j6`, `j7`, `j8` | lifecycle 28..27 | `hold_frames`, `shoulder_button_hold_frames`, `stick` of the pad | the original passes its caller's second (and third) argument on unchanged ([D], assembly): the button, the shoulder, the output | – |
| C23 | `j3` | writes `target_yaw` (+0x54) for a moved stick | `stick`, `sqrtf`, `atan2_degrees_with_hypot`, `camera_yaw`, `normalize_degrees`, `min_f32` | the strength is at most 1; an exact 0 writes nothing | stick (0, 0) |
| C24 | `j9` | actor yaw | as C23 | writes the caller's yaw: the stick's heading with `HEADING` and a moved stick; the actor's yaw with `OWN_YAW_AT_REST` and a resting stick; else nothing [O6 exception] | options 0 to 3 |
| C25 | `j10`; `core2/1EE27C0.c`, kinds | lifecycle 29, 28..27 | `Rumble::request_constant(pad, intensity, duration)` only for a player-driven actor | – | bit 29 clear |

Exceptions:

- **O6, C24.** `yaw: &mut f32` stays an output written on two of four
  paths: the caller's value survives the others, and a returned
  `Option` would have to be merged by every caller. No stop point is
  involved.
- **O7.** §6's helpers for C8 and C9 keep the original's order of
  up-calls at every use; the table of §6 says where the uses differ.

## 3. State (ids T…)

None in the framework. The exchange's state and the talk latch live in
the kind's block and the actor's flags. The pads and the rumble are
`bt_input`'s state (`EngineWorld::input`, `rumble_mut`).

## 4. Types (ids T…)

```rust
// kit/talk.rs
pub const RANGE_HALF_HEIGHT: i32 = 150;

/// T1. The word passed to the player's talk tests [O5: it passes through].
pub struct TalkClasses(pub u32);
impl TalkClasses { pub const SPHERE_RANGE: Self = Self(0x7); pub const FIRST: Self = Self(0x1); }

/// T2. The option byte of approach rules [O2: bit tests].
pub struct ApproachOptions(pub u8);
// SKIP_PLAYER_TEST 0x01, PLAYER_MUST_FACE 0x02, ACTOR_MUST_FACE 0x04, PLAIN_REPEAT 0x08,
// PLAIN_FIRST 0x10, SPHERE_RANGE 0x20, ONCE_PER_ACTOR 0x40

pub const DIALOG_OPTIONS_FIRST: u32 = 2;  // added unless PLAIN_FIRST
pub const DIALOG_OPTIONS_REPEAT: u32 = 3; // added unless PLAIN_REPEAT

/// T3. What both approach tables share.
pub struct ApproachRules {
    pub first_flag: u16,        // 0: none
    pub other_form_flag: u16,   // 0: none
    pub range: u16,
    pub dialog_argument: i16,
    pub classes: u16,
    pub dialog_options: u16,
    pub options: ApproachOptions,
    pub facing_angle: u8,
    pub animation: u8,          // 0: none
}
/// T4. `subaddiedialog_UnkStruct0` (0x1A bytes).
pub struct ApproachDialog {
    pub rules: ApproachRules,
    pub first_dialog: u16,
    pub repeat_dialog: u16,
    pub transformations: u32,   // all ones: any form
    pub other_form_dialog: u16, // 0: none
}
/// T5 [O2: a row's byte; `role_of_dialog` returns it as it is].
pub struct DialogRole(pub u8);
// NONE 0, FIRST 1, REPEAT 2, OTHER_FORM 3
/// T6. `subaddiedialog_UnkStruct1` (8 bytes).
pub struct FormDialog { pub transformations: u32, pub dialog: i16, pub role: DialogRole }

// kit/item_exchange.rs
pub const EXCHANGE_JINGLE: i32;
/// T7 [O2: the update switches on 1, 2, 3 and ignores the rest].
pub struct ExchangePhase(pub u8);
// IDLE 0, WAITING_FOR_OFFER 1, ITEM_ON_ITS_WAY 2, FINISHING 3
/// T8.
pub struct ExchangeOptions(pub u8); // DELETE_ITEM 0x01, JINGLE 0x02
/// T9. 0x14 bytes; `Copy`, `Default`.
pub struct ItemExchange {
    pub phase: ExchangePhase,     // +0x00
    pub options: ExchangeOptions, // +0x01
    pub count: u8,                // +0x02
    pub input_frozen: bool,       // +0x03 [O1: every writer stores 0 or 1; read only as a test]
    pub item: i16,                // +0x04
    pub radius: i16,              // +0x06
    pub carried: TrackedActor,    // +0x08
    pub elapsed: f32,             // +0x10
}

// kit/joy.rs
pub const STICK_TO_YAW: i32 = 90;
/// T10.
pub struct StickYawOptions(pub u32); // HEADING 1, OWN_YAW_AT_REST 2
```

The mapping of `ApproachRules` to the two original layouts (for the
adapter and for wave 5's table loaders):

| Field | `UnkStruct0` | `UnkStruct2` |
|---|---|---|
| `first_flag` | +0x00 | +0x00 |
| `other_form_flag` | +0x0E | +0x02 |
| `range` | +0x02 | +0x04 |
| `dialog_argument` | +0x10 | +0x06 |
| `classes` | +0x12 | +0x08 |
| `dialog_options` | +0x14 | +0x0A |
| `options` | +0x16 | +0x0C |
| `facing_angle` | +0x17 | +0x0D |
| `animation` | +0x18 | +0x0E |

`ApproachDialog`'s own fields: `first_dialog` +0x04, `repeat_dialog`
+0x06, `transformations` +0x08, `other_form_dialog` +0x0C.

`Message` gets (N33): `DIALOG_ENDED`, `DIALOG_STEP`, `DIALOG_CHOICE`,
`DIALOG_QUERY` (the ids of `d12` to `d15`), `RESOLVE_DIALOG` (C11),
`ITEM_RECEIVED` (C19); Q-g3-32.

Catalogue: `ApproachDialog` (alias `subaddiedialog_UnkStruct0`),
`ApproachRules` (`subaddiedialog_UnkStruct2`), `FormDialog`
(`subaddiedialog_UnkStruct1`), `ItemExchange`, `TalkClasses`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `d:0000` | `talk::player_in_talk_range(framework: &Framework, point: &Vec3, range: i32, classes: TalkClasses) -> bool` | ported | C1 |
| F2 | `d0` | `talk_once_per_visit<W>(world, actor: ActorIndex, range: i32, classes: TalkClasses) -> bool` | ported | C2 |
| F3 | `d1` | `can_talk<W>(world, point: &Vec3, range: i32, classes: TalkClasses) -> bool` | ported | C3 |
| F4 | `d2` | `can_talk_facing<W>(world, point: &Vec3, range: i32, angle: i32, classes: TalkClasses) -> bool` | ported | C3 |
| F5 | `d3` | `can_talk_face_to_face<W>(world, point: &Vec3, yaw: i32, range: i32, angle: i32, classes: TalkClasses) -> bool` | ported | C3 |
| F6 | `d4` | `talk_button<W>(world, point: Option<&Vec3>, range: i32, classes: TalkClasses) -> i32` | ported | C4 |
| F7 | `d5` | `talk_button_facing<W>(world, point: &Vec3, range: i32, angle: i32, classes: TalkClasses) -> i32` | ported | C4 |
| F8 | `d6` | `talk_button_face_to_face<W>(world, point: &Vec3, yaw: i32, range: i32, angle: i32, classes: TalkClasses) -> i32` | ported | C4 |
| F9 | `d:1208` | `talk_button_in_range<W>(world, point: &Vec3, range: i32, classes: TalkClasses, options: ApproachOptions) -> i32` | ported | C4 |
| F10 | `d:110C` | `player_faces<W: ActorWorld + PlayerWorld>(world, point: &Vec3, angle: i32) -> bool` | ported | C5 |
| F11 | `d:118C` | `faces_player(framework: &Framework, point: &Vec3, yaw: i32, angle: i32) -> bool` | ported | C6 |
| F12 | `d:141C` | `cancel_talk<W: PlayerWorld>(world)` | ported | C7 |
| F13 | `d7` | `approach<W: ApproachWorld>(world, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog) -> Option<u32>` | ported | C8 |
| F14 | `d8` | `approach_by_form<W: ApproachWorld>(world, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog]) -> Option<u32>` | ported | C9 |
| F15 | `d9` | `role_of_dialog<W>(world, actor: ActorIndex, dialog: i32, texts: &[FormDialog]) -> DialogRole` | ported | C10 |
| F16 | `d10` | `DialogRole::is_for_own_form(role: i32) -> bool` | ported | C10 |
| F17 | `d:10C8` | `resolve_dialog<W: ActorWorld>(world, actor: ActorIndex, dialog: i32, role: DialogRole) -> i32` | ported | C11 |
| F18 | `d11` | `start_dialog<W: DialogWorld>(world, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` | ported | C12 |
| F19 | `d12`, `d13`, `d14`, `d15` | `send_dialog_message<W: ActorWorld>(world, target: MarkerId, message: Message, first: i32, second: i32) -> i32` | merged (thin wrappers that differ in the message; four aliases; four entries of the specification, each with its message) | C13 |
| F20 | `d:1394` | `first_dialog_pending<W>(world, actor: ActorIndex, options: ApproachOptions, flag: i32) -> bool` | ported | C14 |
| F21 | `d:13E4` | `mark_first_dialog_held<W>(world, actor: ActorIndex, options: ApproachOptions, flag: u32)` | ported | C14 |
| F22 | `d16` | `dialog_may_start<W: PlayerWorld + CutsceneWorld + DialogWorld>(world) -> bool` | ported | C15 |
| F23 | `i0` | `ItemExchange::init(&mut self, item: i32, radius: i32, options: u32)` | ported | C16 |
| F24 | `i1` | `ItemExchange::set_count(&mut self, count: i32)` | ported | C16 |
| F25 | `i2` | `ItemExchange::begin<W: PlayerWorld>(&mut self, world: &mut W)` | ported | C17 |
| F26 | `i3` | `ItemExchange::update<W: ExchangeWorld>(&mut self, world: &mut W, receiver: ActorIndex, hand_over_point: Option<&Vec3>) -> bool` | ported | C18 |
| F27 | `i:0224` | `ItemExchange::complete<W: ExchangeWorld>(&mut self, world: &mut W, receiver: ActorIndex, item: Option<ActorIndex>)` | ported | C19 |
| F28 | `j0` | `joy::stick_heading<W: JoyWorld>(world, actor: ActorIndex, fallback: i32) -> i32` | ported | C20 |
| F29 | `j2` | `stick_heading_with<W: JoyWorld>(world, actor: ActorIndex, fallback: i32, mode: i32) -> i32` | ported (a copy of F28 with the mode passed through; shared private `heading_or`) | C20 |
| F30 | `j1` | `first_shoulder_pressed<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool` | ported | C21 |
| F31 | `j4` | `action_button_down<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool` | ported | C21 |
| F32 | `j5` | `action_button_pressed<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool` | ported | C21 |
| F33 | `j6` | `button_frames<W: JoyWorld>(world: &W, actor: ActorIndex, button: i32) -> i32` | ported | C22 |
| F34 | `j7` | `shoulder_frames<W: JoyWorld>(world: &W, actor: ActorIndex, shoulder: i32) -> i32` | ported | C22 |
| F35 | `j8` | `stick<W: JoyWorld>(world: &W, actor: ActorIndex) -> [f32; 2]` | ported | C22 |
| F36 | `j3` | `steer_by_stick<W: JoyWorld>(world, actor: ActorIndex) -> f32` | ported | C23 |
| F37 | `j9` | `stick_strength_or_yaw<W: JoyWorld>(world, actor: ActorIndex, yaw: &mut f32, options: StickYawOptions) -> f32` | ported | C24 |
| F38 | `j10` | `rumble<W: JoyWorld>(world, actor: ActorIndex, intensity: f32, duration: f32)` | ported | C25 |

41 originals: 38 items (F19 merges four), all ported, all fixed.
`ApproachWorld`, `ExchangeWorld` and `JoyWorld` are blanket traits for
the bounds their functions share (`workers/p4a/g3/src/kit/…`).

Parameters and results:

- F13, F14 return `Option<u32>` [O4]: 0 is the original's one "no
  dialog"; the adapter maps `None` and `Some(0)` to 0.
- F6 to F9 return the player's word as it is [O13].
- F14's and F15's tables are slices; the original's count is the
  slice's length (the adapter builds the slice).
- F33, F34 keep the integers: the original passes them through to
  `bt_input`'s functions; the port converts at the call
  (`Button` by its index) and says what an index outside the pad's
  buttons does (as `bt_input`'s function: Q-g3-33).
- F26: the receiver is an index; the original's pointer to its own
  parameter (handed to the player's item test) is the receiver's marker.
- F23, F24 keep the original's integers [O5] and truncate.

## 6. The cut

`talk.rs` in four parts: the tests (F1 to F12, F22), the approach
dialogs (F13 to F17, F20, F21), starting and answering (F18, F19).

`approach` (130 lines in the C) and `approach_by_form` (190) are the
same procedure over two tables. Each tries up to three cases in a fixed
order and ends at the first that applies:

| Case | Applies when | Walk-up path (the dialog was not held yet) | Button path (it was) |
|---|---|---|---|
| other form | F13: the dialog names forms, has an other-form dialog, and the player is **not** in those forms. F14: a text of role 3 exists | when the other-form flag is set and not yet raised: position tests, the player's talk test, start with `FIRST` options, raise the flag | else `talk_button_in_range`, facing tests, start with `REPEAT` options |
| first | `first_dialog_pending` (F14: and a text of role 1) | F13 only: the player must be in the forms (else none, no cancel); position tests, talk test, start, `mark_first_dialog_held` | – |
| repeat | `talk_button_in_range` (F14: and a text of role 2; without the button F14 ends with none) | – | F13 only: the player must be in the forms (else cancel); facing tests, start with `REPEAT` options |

Order of the cases: F13 other form, first, repeat; F14 first, repeat,
other form. A failed test on a **walk-up** path ends with none and no
cancel; a failed test on a **button** path, and a start that the dialog
system refuses on either path, ends with `cancel_talk` and none. In the
other-form case the button path also cancels when the button test itself
fails (so an actor whose other-form dialog was held cancels the talk
press in every frame the player stands there in another form); in the
repeat case a failed button test is "not this case". After a
start the actor's animation is started when the rules name one (group
1's `func_80102424`), after the flag or latch.

Private helpers (fixed in their contract, preferred in their names):

```rust
/// What one case decided.
enum Attempt { NotThisCase, Done(Option<u32>) }
/// The facing tests the rules ask for (PLAYER_MUST_FACE, then ACTOR_MUST_FACE).
fn facing_tests_pass<W: ApproachWorld>(world: &mut W, actor: ActorIndex, point: &Vec3, rules: &ApproachRules) -> bool;
/// The range test of a walk-up (with the sphere bit for SPHERE_RANGE), then the facing tests.
fn in_talk_position<W: ApproachWorld>(world: &mut W, actor: ActorIndex, point: &Vec3, rules: &ApproachRules) -> bool;
/// Starts the rules' animation, if any.
fn start_talk_animation<W: ApproachWorld>(world: &mut W, actor: ActorIndex, rules: &ApproachRules);
```

and one private function per case and table (`other_form_case`,
`first_case`, `repeat_case` in F13; the three of F14 take the resolved
texts). The player's talk test stays at the call sites: F13 asks
`main_player` anew for every test, F14 asks it once at the start and
keeps the slot; a helper would hide which.

`ItemExchange::update` (55 lines): one `match` on the phase with a
private method per phase (`await_offer`, `await_arrival`, `finish`;
preferred).

`joy.rs`: private `pad_of(world, actor) -> usize` (the controller view)
and `heading_or` (F28, F29).

## 7. Idioms

- F2: the latch is rewritten with the range test's answer while it is
  set; that is how it re-arms.
- F14's first loop finds, in one pass, the first row of each role for
  the player's form; `has_transformation_in` is asked per row and role
  only while that role is still unfound (up to three calls per row, in
  the order first, repeat, other form).
- F17: `(role << 16) | (dialog.wrapping_neg() & 0xFFFF)`.
- F19: `((first as i16 as i32) << 16) | (second as u16 as i32)`: the
  original builds two `s16` in memory and reads them as one word.
- F26 adds the frame's delta before the `match`, in every phase.
- F27 reads the options once before the jingle and again after it, as
  the original; nothing can change them in between, so one read is
  equivalent (state it in a comment).
- F28: the integer sum is camera yaw (truncated), the stick's angle and
  `STICK_TO_YAW`, then made a float and normalised, then truncated.
- F31, F32: the shoulder counts are read first; the face counts only
  when the first test fails.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `dialog.c`'s `flags` | **talk classes** |
| `unk74_30` | the **talk latch** |
| `UnkStruct0` / `UnkStruct2` | **approach dialog** / **approach rules** |
| `UnkStruct1` | a **form dialog**; its `unk6` is the **role** |
| "dialog 1 / 2 / 3" | **first**, **repeat**, **other form** |
| `func_8080141C` | cancel talk |
| `item.c`'s state byte | the **phase** |
| byte +0x03 | **input frozen** |
| `joy.c`'s "controller" bits | the actor's **controller** (a pad index) |
| `j1`, `j4`, `j5` | by the buttons they read (Q-g3-33) |

## 9. For the specification and the adapter

- Talk: the sense block; the stubs of each row in order; `random_bool`
  for `can_talk`, `has_transformation_in`, `progress_flag`,
  `in_cutscene`, `is_present`, `can_interact`, `dialog_active`; the pads'
  state block of `bt_input`'s specification with the B button's hold
  count of pad 0 drawn from 0, 1, 2.
- C8, C9: the dialog's row as a struct input with small sets per field
  (flags 0 and one id; dialogs 0, a positive and, for C9, a negative
  one; every option bit); texts of zero to four rows. Raise `cases`:
  the paths are many and each needs several stub answers to line up.
- Thresholds: C5, C6 (the angle), C1 through the sense's tests.
- C18: the state struct with each phase and 4 (ignored); the carried
  item an actor with bits 23 and 22 in all four combinations, or
  deleted.
- Joy: the pads' block; `camera_yaw` a stub in [0, 360) (C20's stop is
  outside it); the stick at (0, 0), on an axis, at full tilt.
- Unit tests: the two layouts of `ApproachRules` map to the same value
  (adapter's test); `send_dialog_message`'s packing; `ItemExchange`
  through its phases with a scripted world.

## 10. Considered and rejected

- **One `TalkTrigger { range, facing, require_button, once }`** (the
  mapping's note): seven entry points with three independent tests each
  are what about 160 call sites name; the struct would be built at every
  call and hide which test runs.
- **`enum ExchangeState { Idle, Waiting, Linked(TrackedActor), Done }`**
  (the mapping's note): the phase byte, the tracked actor and the timer
  are written independently (`begin` clears the tracked actor in every
  phase), and the update ignores unknown phases [O2, O3].
- **An event instead of message `ITEM_RECEIVED`:** the receiver's
  message hook is the original's interface (decision A6).
- **`ActorController { pad }`** (the mapping's note): the pad is two bits
  of the actor's flag word; the functions read it each time.
- **`bool` for F6 to F9's results:** the word comes from the player's
  code and is returned as it is [O13].
- **Separate types for the two approach tables:** one concept (§5.2 of
  the planner brief); the adapter maps the two layouts.

## 11. Open questions

Against the interface plan: Q-g3-11, 12 (§0.4 of `damage_targets.md`).

- **Q-g3-32. The names of the dialog's four messages.** `d12` is sent
  when a dialog ends, `d14`'s reply is used as a choice, `d15`'s as a
  yes or no; `d13` is sent during a dialog. Assumed: `DIALOG_ENDED`,
  `DIALOG_STEP`, `DIALOG_CHOICE`, `DIALOG_QUERY`; checked when
  `gc/dialog/exec` is ported (4d).
- **Q-g3-33. `joy` 1, 4, 5, 6, 7 by button.** The functions read
  `bt_input`'s shoulder counts (three) and face-and-C counts (six) by
  position; the names of F30 to F32 follow which buttons those are in
  `bt_input::controller` (`Button`'s order), which the porter confirms;
  if "the first shoulder count" is not one button's count, F30's name
  changes with a reported deviation.
- **Q-g3-34. `ApproachOptions`' bits 0x08 and 0x10.** They only decide
  whether the dialog options get `REPEAT` or `FIRST` added; the meaning
  of those options is the dialog system's (4d). Assumed: `PLAIN_REPEAT`,
  `PLAIN_FIRST`.
- **Q-g3-35. `talk` in the kit or in `subsystems::dialog`** (the
  mapping's question): kept in the kit; it reaches the dialog system by
  two up-calls only.

## 12. Checks

- [x] All 41 functions read in full; each once in §5.
- [x] Stop points: C20; wraps: C11, C13, C16; the rest checked "none".
- [x] Thresholds in §9.
- [x] Tables: the approach rows are the kinds' typed tables (R-1.10: no
      value here); no raw pointer.
- [x] O1 (`input_frozen`: `i0`, `i2`, `i3` store 0 or 1, `i3` tests it),
      O2, O4, O5, O13 cited; the one `&mut` output named (C24).
- [x] Grep: `Dialog`, `Talk`, `Approach`, `Exchange`, `Item` in the
      crates: `bt_input::controller::Button`, `StickDirection`, `Rumble`
      exist and are used; nothing else.
- [x] Long functions cut (§6); no signature over seven parameters.
- [x] Declarations compile (`workers/p4a/g3/src/kit/{talk,item_exchange,
      joy}.rs`).
- [ ] Not checked: the order of F14's facing and talk tests against the
      assembly (read from the C, which is long); `bt_input`'s button
      order for Q-g3-33; the kinds' tables (wave 5) for values of the
      option byte beyond the seven bits.
