# Plan: bt_game::session::bottles_revenge::radar (from overlays/ch/evilspirit.c, unit U3; decomp dd255b2)

Group conventions, the bundle, T1..T4, the progress note, the questions
and the group report: `bottles_revenge.md`. "B" is the spirit's data
block 0.

## 1. Summary

Player 2's radar, drawn in draw layer 3 (U1 C6): a sprite in the corner
of the main player's pane, a cross for the spirit in the middle (not
while it follows player 1 or waits for its first sight), and a blip per
possessable actor within 2000 units of player 1, turned with player 1's
camera yaw and faded out between 1600 and 2000; the candidate the
shoulder button would take is coloured apart, the host and the spirit
itself get their own blips. Verification kind `command_list`.

## 2. Contract (ids C-R…)

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-R1 | `func_808007B4(list)` → U1 C6 | r B, the actor array | [not `in_cutscene`] m := `roster::main`; p := `position(m)`; (_, rotation) := `camera_pose(player_camera(m))`; rect := `pane_rect(split_screen::current())`; centre from the rectangle (offsets 25 and 21, quarter pixels); sprites: `set_scale(1.5)`, `set_alpha(spirit alpha × 96 / 256)`, `set_blend_alpha(1)`; `draw_screen_sprite_centered(list, cache get(RADAR_SPRITE), 0, centre)`; `call_tint_setup(list)`; C-R4; selected := none; [B.count ≥ 2] s := candidates[cursor] (F-C2); [s and `holds_marker(s)`] selected := `of_marker(s)`; for each actor by `last`/`previous` (a local cursor): [bit 24] C-R2(it, rotation.y, selected = it ? blip_selected : blip_other); [`B.host.actor()`] C-R2(host, blip_other); C-R2(self, blip_self); pipe sync; cycle type 2-cycle | the sprite alpha by the C's shift | cursor 0..12 | the cache's age is observable (aged cache) |
| C-R2 | `func_80800A4C` → C-R1 | – (O8 below) | delta := `subtract` (player 1, target; the C's argument order), y := 0; d² := x² + z²; [d² ≥ REACH_SQUARED] return; d := `sqrtf`; angle := `normalize_degrees(atan2_degrees_with_hypot(x, z, d) − yaw)`; alpha := `remap_clamped(d, 1600, 2000, 255, 0)` as `u8` (`truncate_to_u32`); [alpha ≠ 0] d × BLIP_SCALE; offset := (−sin, −cos of the angle, `sin_cos_degrees`) × d, each `truncate_to_i32` then `as i16`; C-R3 | the conversions truncate (PORTING_GUIDE §6.1) | d < 2000: the offsets lie within ±50, the alpha within 0..255 | no stop reachable (finite positions; no NaN arises in a running game, VERIFICATION §3); the alpha byte the C stores into the ROM colour table (O8) is passed by value |
| C-R3 | `func_80800BFC` → C-R2 | – | x, y := centre + offset with the two low bits cleared, kept to 16 bits; pipe sync; a := spirit alpha × colour alpha / 256; fog colour (the colour's RGB a quarter, a three quarters by the C's two shifts); texture rectangle 16 by 16 around (x, y); pipe sync; fog colour (RGB, a); texture rectangle 8 by 8 | the 16-bit mask (a negative sum becomes large) | – | – |
| C-R4 | `func_80800E20` → C-R1 | – | [state not 1, 2, 3] x, y := centre with the two low bits cleared (full width); pipe sync; fog colour white, alpha half the spirit's; two texture rectangles: the cross's horizontal and vertical bar at the C's offsets | the alpha by the C's shift and byte mask | states | K&R |

**The texture rectangle.** The C writes the 48-bit form by hand (the
rectangle word pair, then the two immediate words with the texture
coordinates and steps): one typed `Command` (`gSPTextureRectangle`'s
form; PORTING_GUIDE §6.9: add the variant and its `gbi.rs` encoding if
`bt_render` lacks it, with the unit test). C-R4's raw words are the same
commands (pipe sync, fog colour, texture rectangle) and are written as
typed commands too.

**Exceptions.** O6: none. O7: none. O8: C-R2 stores the alpha into the
fourth byte of the colour table it was given (ROM content) and C-R3
reads it back; nothing else reads the byte (every read follows a write
in the same call), so the port passes the colour by value with the new
alpha and leaves the table alone; the specification does not declare
the table as state. O9: no reachable stop (C-R2's domain).

## 3. State

None of its own. Reads B (count, cursor, candidates, host) and the
spirit's alpha and state; the blip colours of T4.

## 4. Types (ids T)

Compiled in `workers/p6/g6_3/src/bottles_revenge/radar.rs`:

```rust
pub struct RadarCentre { pub x: i32, pub y: i32 }   // T6, quarter pixels
pub const REACH_SQUARED: f32 = 4_000_000.0;          // N7 (literals of the code)
pub const FADE_START: f32 = 1600.0;
pub const FADE_END: f32 = 2000.0;
pub const BLIP_SCALE: f32 = 0.025;
pub const RADAR_SPRITE: u16 = 0xB81;
pub const RADAR_SCALE: f32 = 1.5;
```

The colour is the `[u8; 4]` of T4 (one type with the tables; REVIEW
§4.10).

## 5. Functions (ids F-R…)

| F | Original | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F-R1 | `808007B4` | `draw_radar(world, actor, list)` | ported | C-R1 | fixed |
| F-R2 | `80800A4C` | `draw_blip(world, actor, list, centre, player, target, yaw, colour)` | ported | C-R2 | fixed |
| F-R3 | `80800BFC` | `blip_squares(list, spirit_alpha, centre, offset, colour)` | ported | C-R3 | fixed |
| F-R4 | `80800E20` | `centre_cross(list, state, spirit_alpha, centre)` | ported | C-R4 | fixed |

4 originals, all ported. F-R2 has eight arguments (REVIEW §4.5): the
spirit's actor, the list, the centre, player 1's position and the yaw
travel together; the porter may bundle centre, player position and yaw
into a `RadarView` passed by reference (preferred), keeping one entry
per original (§6.8).

## 6. The cut

`session/bottles_revenge/radar.rs`. C-R1 (60 lines of C): one helper for
the selected candidate (the cursor's slot through `holds_marker`).

## 7. Idioms

- The actor loop with `ActorCursor` and `last`/`previous` (STAGE_F §4).
- Typed GBI commands only (PORTING_GUIDE §6.9); the 2-cycle mode is the
  `modes` enum's variant, not a number.
- The float conversions through `truncate_to_i32` / `truncate_to_u32`
  (§6.1), each with the comment why they cannot stop here.

## 8. Names (ids N)

N7 the radar's constants above; the pane offsets 25 and 21 as
`RADAR_INSET_X`, `RADAR_INSET_Y`; the sprite alpha factor 96 as
`RADAR_ALPHA`. Data symbols: `D_808022D4`, `D_808022D8`, `D_808022DC`
(T4 `blip_self`, `blip_selected`, `blip_other`).

## 9. For the specification and the adapter

- `verification = "command_list"`, overlay `chevilspirit`; the list's
  size for the sprite, the cross, three blips per actor of a small
  array (two squares each) and the tail.
- Stubs: the cutscene query, the roster, the player's position, the
  camera pose, the pane rectangle (out-parameters), the sprite renderer
  and the cache (an object per asset), the tint setup.
- C-R2: distances on both sides of 1600, 2000 and the reach; targets
  in every quadrant; the colour table not declared as state (O8).
- C-R1: B's count 0, 1, 2, 12 with the cursor at the count (stale slot)
  and, as its own entry, the cursor at 12 (F-C2's panic).

## 10. Considered and rejected

- Sharing 5c-11's radar (`multiplayer_fps::radar`, `sc/radar.c`):
  rejected; other blips (squares against crosses and dots), other
  layout and inputs; only the idea is common.
- Writing the alpha into the ROM table like the C: rejected (O8 above:
  not observable; ROM content stays immutable).

## 11. Open questions

None of this unit's own (F-C2 decides the read past the list).

## 12. Checks

- [x] 4 of 4 functions in a contract row.
- [x] Declarations compile.
- [ ] Not checked: whether `bt_render`'s `Command` already has the
  texture rectangle and the fog colour (5c-11's radar plan needs the
  same; the first porter adds them).
