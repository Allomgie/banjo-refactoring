# Port report: `subsystems::effects::mumbo_magic` (L5)

## Wave 4d unit l5/mumbo_magic — Mumbo's spell effect, the spell bag and the sparkles preset

Worker w6, session W4_P04. Status: **41 of 41 functions ported and verified**, in `crates/bt-game-core/src/subsystems/
effects/mumbo_magic.rs` (the preset), `mumbo_magic/effect.rs` (the effect: `overlays/su/mumbofx.c`, 32 functions) and
`mumbo_magic/spell_bag.rs` (the bag: `overlays/ch/jujubagfx.c`, 8 functions). Every function carries its
`#[doc(alias)]`; the interface plan's T21 shell `MagicEffect` is filled in (`effect.rs`).

### Findings and function table

The effect is a record in an actor's data block: the header of 0x64 bytes and `count` sparkles of 0x2C bytes. It is
an R-object: what depends on the effect alone is a method of `MagicEffect`; what needs the rest of the game is a free
function over narrow traits, one method per original callee, in the original's order of calls and random draws.

| Original | Rust item |
|---|---|
| `sumumbofx_entrypoint_0` | `effect::create_magic_effect` |
| `sumumbofx_entrypoint_1` | `effect::free_magic_effect` |
| `sumumbofx_entrypoint_2` | `effect::reset_magic_effect` |
| `sumumbofx_entrypoint_3` | `MagicEffect::randomise` |
| `sumumbofx_entrypoint_4` | `MagicEffect::fill` |
| `sumumbofx_entrypoint_5` | `effect::fade_in_magic_effect` |
| `sumumbofx_entrypoint_6` | `effect::update_magic_column` |
| `sumumbofx_entrypoint_7` | `effect::update_magic_sphere` |
| `sumumbofx_entrypoint_8` | `effect::draw_magic_effect` |
| `sumumbofx_entrypoint_9` | `effect::apply_magic_tint` |
| `sumumbofx_entrypoint_10` | `MagicEffect::alpha` |
| `sumumbofx_entrypoint_11` | `effect::set_magic_light_position` |
| `sumumbofx_entrypoint_12` | `effect::create_magic_light` |
| `sumumbofx_entrypoint_13` | `effect::free_magic_light` |
| `sumumbofx_entrypoint_14` | `effect::update_magic_effect` |
| `sumumbofx_entrypoint_15` / `_16` / `_17` / `_18` | `MagicEffect::begin_fade_in` / `begin_fade_out` / `begin_steady` / `begin_held` |
| `sumumbofx_entrypoint_19` | `MagicEffect::set_music_mode` |
| `sumumbofx_entrypoint_20` | `MagicEffect::set_duration` |
| `sumumbofx_entrypoint_21`, `_22` | `MagicEffect::time_left`, `MagicEffect::intensity` |
| `sumumbofx_entrypoint_23`, `_24`, `_25` | `MagicEffect::set_intensity`, `set_scale`, `set_tint` |
| `sumumbofx_entrypoint_26` | `MagicEffect::progress` |
| `sumumbofx_entrypoint_27` | `MagicEffect::is_finished` |
| `sumumbofx_entrypoint_28` | `MagicEffect::fade_with_distance` |
| `func_808003E4_sumumbofx` | `effect::blend_from_player` |
| `func_8080060C_sumumbofx` | `effect::animate_sparkle` |
| `func_80800F8C_sumumbofx` | `effect::update_light_colour` |
| `chjujubagfx_entrypoint_0` | `spell_bag::spell_bag_info` |
| `chjujubagfx_entrypoint_1` | `spell_bag::spawn_spell_bag` |
| `chjujubagfx_entrypoint_2` | `spell_bag::spawn_spell_bag_effect` |
| `func_8080000C_chjujubagfx` | `spell_bag::set_bag_state` |
| `func_80800100_chjujubagfx` | `spell_bag::bag_first_update` |
| `func_80800174_chjujubagfx` | `spell_bag::bag_on_remove` |
| `func_808001A8_chjujubagfx` | `spell_bag::bag_update` |
| `func_808003D4_chjujubagfx` | `spell_bag::bag_draw` |
| `fxmumbo_entrypoint_0` | `spawn_magic_sparkles` |

The specifications are `verification/specs/bt_game_core/subsystems/effects_mumbo_magic_{effect,spell_bag,
spell_bag_descriptor,sparkles}.toml`. The effect and the bag run the original's pure maths, the random stream, the
frame time and the sine for real (`allow`); the bag runs the effect's functions of the original for real, from the
overlay `sumumbofx` (`overlays`), so its call log is the effect's too. Every other callee is a stub, and the order of
the stubs' calls is compared.

Findings of the unit:

- **The bag.** It follows the player's anchor (bone 1) when the player is Mumbo (transformation 0xD), else the NPC
  Mumbo's bag point through the partner marker; the following stops with the lifecycle bit 20 (set when the cast cue
  starts the fade-out). The cast cue is the game flag 0x9F3; the bag clears it. The state numbers are 2 (casting), 3
  (holding) and 4 (fading); the state change `func_80101FDC` stores the state, which the specification's stub does
  not (the adapter's world does not change the state either, so the hooks see the case's state throughout).
- **`fxmumbo_entrypoint_0` has no caller in the game** (the decomp's `dd255b2` fact). Its script `D_80800060_fxmumbo`
  is ROM content: it is the world's service `MumboSparkleScript`, not a value in the port.
- **The effect's bits.** The byte +0x60 holds the mode in bits 1 to 7 and the dirty bit in bit 0; the begin functions
  keep the dirty bit. `sumumbofx_entrypoint_27` reads the time left through the register that still holds the effect.
- **The light colour** is the lerp of black towards the light's colour by the intensity (the original's black is a
  global of zeros, `D_808014DC_sumumbofx`; the port's is the zero colour).

### Deviations from the plan

- **The four begin functions are methods** (`begin_steady`, `begin_fade_in`, `begin_fade_out`, `begin_held`; the
  plan's `begin_magic_mode(mode, duration)` would have joined four functions that each have their own caller and
  alias). Each carries the aliases `sumumbofx_entrypoint_15` to `_18` and `begin_magic_mode_0` to `_3`.
- **`randomise` draws the second speed after the first.** The plan's table has the speeds the other way round; the C
  draws the turn speed (+0xC) first and the elevation speed (+8) second, as `reset` does. See the C lookups.
- **`spell_bag_info` sets the actor id and the four hooks only.** The other fields of the descriptor (the actor's
  flags, the model, the size) are the registration's (`alternative_update` is left out); the unit test checks the id
  and the hooks.
- **`NpcMumboWorld` is declared in this unit** (`spell_bag.rs`), not taken from wave 5's `ch/newmumbo.c`, which is
  not on main: one method, `npc_mumbo_bag_point` (`_chnewmumbo_entrypoint_0`). Wave 5 implements it for its world.
- **`nearest_actor_marker` is a narrow method** of `SpellBagServices` (the original's `_subaddiefind_entrypoint_0` with
  the actor id 0x190, `-1` and `NULL`) instead of a call to the framework's `nearest_to_point`: the result is the
  marker, which the bag keeps.
- **`with_magic_effect` and the unlogged `detach_magic_effect` / `attach_magic_effect`.** A function that needs the
  world and the effect together takes the effect out of its block for the call and puts it back; the logged fetch
  (`magic_effect_mut`, `func_80100094`) is made where the original makes it.
- **The helpers are `pub`** (`create_magic_effect` and the others of the effect): the bag and the adapter call them.
- **The bag's two vectors are the world's** (`SpellBagServices::bag_vectors`, `BagVectors`): ROM content of the overlay
  (`D_808004B8_chjujubagfx`, `D_808004C4_chjujubagfx`), the case's state in the oracle; no value is in the code.
- **The fxmumbo script is not observable in the oracle.** Its address moves with the overlay, so the stub of
  `func_800BABB8` logs the first four arguments only; the unit test checks that the world's script is passed.

### C lookups

- `sumumbofx_entrypoint_3` (`randomise`): the draws are the period, the phase, the angle, the offset, the speed at
  +0xC and the speed at +8, in that order (the plan's order of the two speeds is wrong).
- `sumumbofx_entrypoint_8` (`draw_magic_effect`): the alpha is `(s32)(intensity * 127 + 128)`; a sparkle is drawn above
  the size 0.005 only; the batch is `func_800E2588(2)`, `func_800E2594(gfx, sprite)`, `func_800E24D8(1)` and
  `func_800E2A14(gfx)` after the loop.
- `sumumbofx_entrypoint_11`: the original passes the position through the register it was given (its second
  argument), so the stub of `func_800C8CB8` logs the caller's pointer.
- `sumumbofx_entrypoint_6` and `_7`: the blend's maximum height and radius are the literals 125 and 40.

### Glitch candidates and narrowed domains

Rows in `integration/deviations.md`: a sparkle range outside the effect (the column and the sphere), a negative count at
the creation, the alpha of an effect without sparkles, the free of a missing block, a bag without a Mumbo NPC and a
bag hook without its effect. All are latent or unknown for the game's callers; the port panics with a unique message.

Narrowed domains of the oracle:

- The column's and the sphere's optional pointers (offset and rotation) are always given: an input cannot be NULL,
  and the bag passes both. The `None` paths are covered by the unit tests only.
- The effect's layout gives a count of 0 to 10 sparkles; where a sparkle range is read (the column, the sphere) or the
  mean is taken (the alpha) and in the bag, the count is fixed at 10, the number the game's effects have.
- B-10 (values just above the smallest normal float) is switched off for four entries: `func_808003E4_sumumbofx` and
  the column, for the maximum height (a height that small makes the original's subtraction loop run for ever; the
  callers pass 125), and `sumumbofx_entrypoint_3` and `func_8080060C_sumumbofx`, where the console flushes a subnormal
  elevation or size to zero and the port keeps it (rows in `integration/deviations_sec5.md`; unreachable: the callers
  pass 360, and the progress and the scale are not near 10^-38).

### Declarations added or missing

`MagicEffect`, `MagicSparkle`, `MagicMode`, `TintStrength` and `BagVectors` are added to the type table
(`integration/types.toml`, module `bt_game::subsystems::effects::mumbo_magic`). `EffectsWorld` (`subsystems/effects.rs`)
declares the magic methods of the concrete world; this unit did not touch it.

### Deferred entries closed

None. No function waits for a unit that is not on main: `NpcMumboWorld` is a narrow trait of this unit, which wave 5's
`ch/newmumbo.c` implements.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

- `subsystems_effects_mumbo_magic_world` — the world of the adapter (`MagicWorld`): one actor, the effect built from and
  written back into its object, and the services answered by the case's stubs.

### Files and fragments

Port: `mumbo_magic.rs`, `mumbo_magic/effect.rs`, `mumbo_magic/spell_bag.rs`, `mumbo_magic/test_world.rs` (unit tests).
Specifications: the four files above (generated by `scripts/gen_specs.py`). Adapter: `subsystems_effects_mumbo_magic.rs`
and the helper; test `tests/subsystems_effects_mumbo_magic.rs` (`SUBSYSTEMS_EFFECTS_MUMBO_MAGIC_ONLY`). Fragments:
`mapping.toml`, `types.toml`, `deviations.md`, `deviations_sec5.md`, `lib_rs.txt`.
