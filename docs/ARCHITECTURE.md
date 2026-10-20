# Architecture

Status: **draft**, based on decomp commit
[`6eecd2a379`](https://github.com/Allomgie/banjo-tooie/tree/6eecd2a379ea5f8d5d5bd1873667d986cf7c94df).
It covers `boot`, `core1` and `core2`. The overlays are only previewed in
[section 7](#7-overlays-preview), and will be mapped once they are decompiled
upstream.

This document describes the planned crate and module structure of the Rust
port, and why it looks the way it does. The detailed assignment of every
original translation unit (TU) is in [`TU_MAP.md`](TU_MAP.md), generated from
[`mapping/core.toml`](../mapping/core.toml). The rules that govern the port are
in [`RULES.md`](RULES.md).

## Contents

1. [What the original looks like](#1-what-the-original-looks-like)
2. [Crates](#2-crates)
3. [Module tree](#3-module-tree)
4. [What the code analysis found](#4-what-the-code-analysis-found)
5. [What is not ported](#5-what-is-not-ported)
6. [Open questions](#6-open-questions)
7. [Overlays (preview)](#7-overlays-preview)
8. [How the mapping was made](#8-how-the-mapping-was-made)
9. [Decision log](#decision-log)

---

## 1. What the original looks like

The N64 game is split into segments because of RAM, not because of design:

| Segment | C TUs | Functions | What it really contains |
|---|---:|---:|---|
| `boot` | 3 | 8 | Cold boot: loads and decompresses `core1`, seeds the overlay table |
| `core1` | 55 | 493 | Mostly the N64 OS layer (scheduler, controllers, VI, audio manager) and Rare's modified copy of the libultra audio library; also the heap, the matrix stack, decompression, the crash screen |
| `core2` | 199 | 4,639 | The engine and the core of the game: player, actor framework, camera, rendering, assets, collision, audio control, flags, the main loop |
| overlays | 851 | the rest of the game's ~13,000 | Everything specific: player moves (`bs`), actors (`ch`), effects, menus, minigames, per-level code |

Besides the C TUs there are 149 libultra modules in `core1` (56 in `boot`),
hand-written assembly units, RSP microcode and data. They are listed at the end
of [`TU_MAP.md`](TU_MAP.md#units-without-c-source).

The segment a TU is in says little about what it is. `core2` holds both the
player's stick processing and the asset cache; `core1` holds both the MIDI
sequencer and the crash screen. The port therefore ignores the segments
([R-3.4](RULES.md#3-architecture)) and sorts by function.

## 2. Crates

```mermaid
graph BT
    core[bt_core]
    rom[bt_rom] --> core
    assets[bt_assets] --> rom
    render[bt_render] --> assets
    audio[bt_audio] --> assets
    input[bt_input] --> core
    game[bt_game] --> render
    game --> audio
    game --> input
    platform[bt_platform] -. implements traits of .-> render
    platform -. implements traits of .-> audio
    platform -. implements traits of .-> input
    exe[bt_main executable] --> game
    exe --> platform
```

| Crate | Role | Core TUs (parts) | Functions |
|---|---|---:|---:|
| `bt_core` | Foundations without game or hardware knowledge | 42 | 439 |
| `bt_rom` | ROM verification, reading, decompression, ROM tables: the copyright boundary | 9 | 42 |
| `bt_assets` | Decoding and caching of asset formats | 12 | 136 |
| `bt_render` | Game-side rendering: builds draw lists, knows no GPU API | 55 | 865 |
| `bt_audio` | Game-side audio and Rare's audio engine | 25 | 322 |
| `bt_input` | Controller abstraction | 3 | 62 |
| `bt_platform` | Replaces the N64 hardware and libultra | 34 | 203 |
| `bt_game` | The game | 133 | 3,028 |
| *(not ported)* | Byte-matching artefacts and code the Rust standard library covers | 22 | 44 |

A TU split across crates is counted in each. `bt_modding` comes later
([R-8.4](RULES.md#8-way-of-working)); it is not listed because nothing in the
core maps to it yet.

Two things stand out in these numbers:

- **`bt_game` is three fifths of the core**, and the player alone is about
  1,400 functions. Even before the overlays, the player and the actor framework
  need internal structure (section 3).
- **`bt_platform` is small in functions but large in work.** Most of it
  replaces libultra and RSP microcode, which is not counted here: the GBI
  interpreter and the audio mixer have to be written, not ported.

## 3. Module tree

The numbers after each module are *TU parts / functions* from the core. Modules
without numbers are expected to be filled by the overlays.

```text
bt_core
├── math            20 / 254   vectors, matrices, matrix stack, angles, quaternions, geometry, splines (pure), RNG
├── memory          10 /  68   heap, handle tables, defrag (mostly dropped, see §5)
├── collections      5 /  59   Rare's vector, freelist, run pool, bitfields → Vec / slab
├── time             6 /  40   frame timing, delta time, countdowns
└── util             2 /  18   printing, formatting, small helpers

bt_rom
├── verify           1 /   4   ROM identification (anti-tamper parts become no-ops)
├── read             2 /  10   ROM reads
├── compression      4 /  21   rarezip / inflate (three copies in the original, one in Rust)
└── tables           2 /   7   asset table, overlay table

bt_assets
├── cache            5 /  67   refcounted loader (130 slots) + id-sorted cache (136) + async prefetch
├── model            2 /  27   model header, vertex lists
├── anim             2 /  11   animation file formats
├── texture          2 /  13   textures, fonts
├── sound            1 /  17   instrument / wave tables
└── text, level                dialog text, level setup data

bt_render
├── gfx             11 /  89   display-list building, frame setup, render targets, viewports
├── model           13 / 215   model renderer, bone matrices, vertex instances, vertex effects
├── animation        2 /  86   runtime skeletal animation: poses (109 bones), blending, evaluation
├── lighting         8 /  91   light sets, directional / point / additive lights, env-map UVs, floor tint
├── particles        7 / 105   emitters, emitter script interpreter, particle draw, weather
├── sprite           6 / 103   sprites, sprite animation, bitmap-font text
├── effects          7 /  48   fog, reflections, shadows, screen tints, transitions, letterbox
├── camera           6 / 117   view and projection maths, viewport objects
└── occlusion        1 /  11   z-buffer visibility probes for the camera (see §4.8)

bt_audio
├── engine          16 /  84   Rare's modified libultra audio library
│   ├── sndplayer               sound player (sound ids, chained sounds, volume groups)
│   ├── seqplayer               MIDI sequence player, voice allocation
│   ├── cseq                    compact-MIDI sequence parser
│   └── evtq                    event queue
├── music            5 / 119   music track manager, level themes, zone music, ducking
└── sfx              4 / 119   sound sources (59 slots), sound script interpreter

bt_input
├── controller       2 /  44   pad state, hold counters, edges, stick normalisation, rumble
└── mapping          1 /  18   per-controller button history (also used for demo playback)

bt_platform
├── os               7 /  48   boot, threads, scheduler → native main loop
├── gfx_backend      3 /  26   VI, framebuffers, GBI interpretation (plus the microcode it replaces)
├── audio_backend   19 /  78   synthesizer driver, voices, reverb, mixer (plus n_aspMain)
├── storage                    EEPROM, controller pak
├── overlay          2 /  16   overlay loader: not ported (R-3.6)
└── debug            4 /  35   crash screen, debug console, gz debugger hooks

bt_game
├── session          4 /  70   top-level game modes, main game loop
├── actors
│   ├── framework   23 / 417   actor array, spawn/despawn, update/draw loop, messages,
│   │                          component pools, markers, props, respawn, ActorInfo
│   ├── player                 Banjo & Kazooie and every other playable character
│   │   ├── lifecycle    6 / 125   PlayerState object, subsystem init/update order, flags
│   │   ├── api          2 / 266   index-based facade used by actors → methods on Player
│   │   ├── party        2 /  89   player roster (8 slots), split-up / character swap
│   │   ├── state_machine 8 / 140  states, interrupts, state timers, control masks
│   │   ├── input        4 / 136   buttons, locks, stick, move preconditions
│   │   ├── movement    10 / 170   physics, position, yaw/pitch/roll, ground/water, climbing
│   │   ├── collision    4 / 103   collision spheres, ledge grab, contact, damage response
│   │   ├── vitals       6 /  65   health, air, fall damage, invulnerability
│   │   ├── appearance   7 / 184   model, animation, eyes/blinking, bone lookups
│   │   ├── abilities    2 /  43   attacks, carrying, egg ammo
│   │   └── effects      4 /  75   footsteps, bubbles, shadow, player sounds
│   ├── transformations         Humba Wumba transformations (overlays)
│   ├── npc / enemies / bosses  (overlays, mainly `ch`)
├── collectibles     2 /  67   collectible registry, inventory counters
├── interactables              (overlays)
├── subsystems
│   ├── camera      23 / 354   the dynamic camera: 25 components, 27 modes, presets, node database
│   ├── collision   11 /  71   collision providers, hitboxes, push-out, ray probes, surface types
│   ├── physics      4 /  64   shared physics, moving-platform carry
│   ├── paths        3 /  51   spline paths and path following
│   ├── progress     3 /  45   game flags, save data contents
│   ├── ui           4 /  62   HUD logic, pause glue, counters
│   ├── cutscene     3 /  22   cutscene player control, delayed actions
│   ├── dialog       1 /  26   dialog front-end
│   ├── timers       1 /  26   shared countdown slots with HUD display
│   ├── minigame     2 /  28   minigame records, tournaments
│   ├── cheats       1 /  15   cheat table
│   ├── combat       1 /   6   damage rules for actors
│   └── effects      3 /  15   gameplay-side effect spawning
└── world
    ├── manager      3 /  32   map loading and switching
    ├── scene        9 /  96   per-frame world drawing order, sky, map layers, map mesh effects
    ├── spatial      7 / 121   cube grid, triangle-mesh queries, nearest-prop search, world bounds
    ├── triggers     2 /  18   map trigger volumes and their handlers
    ├── transit      3 /  26   warps, return points, entrances
    └── environments            per-level code (overlays)
```

Changes against the first sketch: `core` became `bt_core` (name clash), and
`plattform` became `bt_platform`. `third_party` was dropped, because Cargo
handles dependencies. These modules were added because the code needed them:
`bt_audio::engine`, `bt_render::{animation, lighting, particles, occlusion}`,
`player::*`, `subsystems::{paths, timers, cheats, combat}` and `world::triggers`.

## 4. What the code analysis found

These findings shape the design. Each one names the TUs it comes from, so it can
be checked.

### 4.1 The player is a component system

`PlayerState` (`core2/1ECD170.c`) allocates 86 sub-blocks, with sizes taken from a
table of function pointers (`D_801235D0`). Almost every TU between `1E64F00` and
`1E7BFA0` owns one of these blocks and follows the same pattern:
`get_size / init / free / update / defrag`. `core2/1E72180.c` calls about 60 of
them in a fixed order, and that order matters for behaviour.

**In Rust:** a `Player` struct with typed fields instead of the pointer table, and
one explicit `update` that keeps the original order. Optional subsystems that live
in overlays become `Option<…>` fields.

### 4.2 The player's state machine runs on interrupts

The state machine is spread over three TUs: `1E77A20` (`bs_setState`, sending
interrupts), `1E72EA0` (receiving interrupts, deferred queue) and `1E76360`
(the per-state handler table). There are about 30 helpers that fill an argument
block and ask the current state whether it accepts an interrupt (as in
Banjo-Kazooie's `bs_checkInterrupt`).

**In Rust:** a `PlayerState` trait (`enter / update / exit / interrupt`), an
`Interrupt` enum instead of the argument block, and the `bs` overlays as the
trait's implementations. The 266 functions of `player::api` (`1ECE0B0`,
`1E691A0`) are one-line wrappers that look up `players[index]`. They become
methods and largely disappear.

### 4.3 The actor framework is driven by one descriptor

Actors are reached through an `ActorInfo` pointer at `actor+0x10`: update, init,
free and message callbacks, plus flag words that decide which components an actor
allocates (`1ED8C80`, `1EE1510`, `1EE06E0`). The components (animation, model
resources, floor tint, path following, vertex instances) are pools addressed by
`s16` handles (`1EDDA60`, `1EDCA30`, `1EDDC40`, `1EDED00`, `1ED9D70`). Message
replies travel through global mailbox variables (`D_80135A70/7C/80` in
`1EDA900`).

**In Rust:** an actor-kind trait (or registry) with typed bitflags, components as
`Option<Component>` or slot-map handles, and return values instead of mailboxes.

### 4.4 The camera is one big system, and its modes live in the overlays

`1EE9AB0` allocates a header with 25 component pointers (target, yaw, pitch,
distance, roll, collision, …), sized by the table `D_80124950`. The camera TUs
from `1E7D460` to `1E82660` and from `1EE92B0` to `1EEF790` all belong to it. The
mode table `D_801247A0` has 27 entries with enter/update/exit callbacks. The modes
themselves are in `overlays/nc/ba/*`. Despite the `ba` prefix, these are camera
modes, not player code.

**In Rust:** `subsystems::camera` with typed components, `enum CameraMode` plus a
trait. Yaw and pitch use the same "rotate towards a goal over a duration" request.
Together with the copies in `yaw.c`, `baroll.c` and `1E75710`, that becomes one
`AngleRotator` type in `bt_core::math`.

### 4.5 The world has one drawing backbone

`func_800E9F20` (`core2/1EC3810.c`) fixes the order of a frame: sky (`1E995C0`),
reflection set-up (`1E95F80`), opaque map layer (`1E97EF0`), cubes and props
(`1E96E60`, `1EAC810`), translucent map layer, particles, then the reflection
pass. This is the skeleton of `world::scene`.

The **cube grid** (`1E96E60`) is used by collision queries, visibility culling,
prop counts and trigger scans. It needs one owner (see §6).

### 4.6 Several systems are small interpreters

- The particle emitter (`1E93440`) runs a bytecode script with opcodes 0x01–0x34.
- The sound sources (`1E9A960`, 59 slots) run a sound script with 36 opcodes.
- Collision is a registry of up to 8 providers, each a table of function pointers
  (`1EA0210`).
- The world triggers dispatch through handler tables (`1EAEB40`).

**In Rust:** an enum per opcode set, and traits (`CollisionProvider`) for the
pointer tables.

### 4.7 Audio is Rare's own engine and has to be ported, not replaced

`core1/1E36640`–`1E44F80` is a modified copy of the libultra audio library (sound
player, sequence player, compact-MIDI parser, event queue, synthesizer driver,
reverb). Rare added parameter events 0x11–0x13 that drive per-voice low-pass
filters, and mono/headphone/surround modes. The music sounds right only if this
engine is ported faithfully. A generic MIDI player would not be equivalent
([R-0.3](RULES.md#0-principle-equivalent-not-identical)).

**Split:** sequencing and sound logic go to `bt_audio::engine`. The synthesis
(voices, envelopes, ADPCM, resampling, reverb) goes to
`bt_platform::audio_backend` as a software mixer.

### 4.8 Some rendering tricks change behaviour

These are not just visual details. A renderer that drops them makes the game
behave differently:

- **Z-buffer probes** (`1EC1AD0`): the camera checks whether its target is hidden
  by reading back depth values, one frame late. The backend has to support depth
  readback. Raycasts on the CPU would be cleaner, but they would change the
  camera's behaviour.
- **Render to texture:** the projected player shadow (`1E7F6A0`) and the
  Jiggywiggy challenge (160×128 off-screen framebuffer, `1E831D0`, `1EC1990`).
- **Frame pacing set by the game:** map markers and the bubble elevator change the
  number of VI retraces per frame (`core1` `D_8007913C`), and the logic uses the
  retraces of the last frame as its timestep. The game needs a hook into the frame
  pacer ([R-4.6](RULES.md#4-rust-code)).

### 4.9 Anti-tamper code has to be removed on purpose

Several checks fail silently in a port that doesn't know about them:

- The stick scale is computed from `0xE955CCDD - D_8007DB54`. It only comes out as
  1/80 if a CRC is right (`core1/1E2D890` and others; `overlays/gl/reflight.c`
  also reads it).
- Controller 0 is marked as broken if no 16K EEPROM is found.
- `crc.c` checksums machine code in RAM. The overlay headers are XORed with CRCs
  from the decompressor (`core2/overlays.c`, `core1/1E33CF0`), and the inventory
  counters are XORed with a function's own instruction bytes (`1EAAD80`).
- The `gldb` overlay runs a check on the flag blocks every 1024 frames (`1EB3750`).
  What exactly it checks is not known yet.

**In Rust:** the original values become plain constants or plain storage, and each
removed check is listed in `DEVIATIONS.md`.

### 4.10 Do not port from the matching C blindly

The decompiled C is byte-matching, not always readable in the sense the port
needs:

- `#ifdef NONMATCHING` variants can differ in behaviour. In
  `bastatetimerlist_init`, the matching version freezes timers 2 and 3 while the
  player cannot be controlled, and the NONMATCHING version does not.
- K&R-style functions often drop their `return` statements (`1E66990`, `1E691A0`,
  the maths TUs). The real return value has to be read from the assembly or from
  the caller.
- Some names in the decomp are wrong: the parameter of `func_800B5680` is called
  `map_id`, but it receives a height. `func_801013A8` tests a stale `local_3` in
  its second loop, which may be a decompilation error.

This supports the planned clean fork of the decomp as a reading aid
([R-2.1](RULES.md#2-source-of-truth)), with the matching code as the arbiter.

### 4.11 Port the maths first

The maths TUs (`1EC8070`, `1EC9740`, `1ECA640`, `1ECB0F0`, `1ECBB80`, `1ECBCC0`,
`1ECD070`, `mlmtx`, the assembly units `1E2B200` and `1ECB9F0`) are pure, have no
global state, and are called from more than 80 TUs. They are the ideal first
target for the differential fuzzing set-up in
[R-7.2](RULES.md#7-verification). The RNG (`1EB5980`, two LCG streams) and the
inflate decompressor follow.

## 5. What is not ported

A good part of the core exists only because of the N64. These functions are
recorded in the mapping, but have no Rust target or become trivial:

| What | Where | Why it goes |
|---|---|---|
| Overlay loading, relocation, syscall trampolines | `core2/overlays.c`, assembly `1E5B6F0`, `overlay_syscalls` | Static linking (R-3.6) |
| Heap defragmentation and pointer fix-ups | `defrag.c`, `tidy.c`, `1E32FE0`, `1E80A70` (`do_tidy`), `1E8DC70`, and a `*_defrag` function in about 40 TUs | Rust allocations do not move. Every `x = defrag(x)` disappears |
| Memory-pressure handling | `1E83680`, part of `1E837B0` | No 4 MB limit. May return as an optional cache budget |
| Decompression copies | `boot/1140.c` is a byte copy of `core1/1E33CF0`; `core2/1EF01E0` is a third inflate | One implementation in `bt_rom::compression` |
| Double buffering of vertex sets, dcache writebacks, fill-rect z-clears | map model, sky, reflection | Backend concerns |
| Anti-tamper and CIC | see §4.9 | Replaced by plain values |
| BSS placement units, padding | `core1bss*`, `core2bss*`, `core1bss2.c` | Byte-matching artefacts |

## 6. Open questions

These decisions are still to be made. Each one is described in more detail in
the `open_questions` field of the TUs concerned.

| # | Question | Options | Leaning |
|---|---|---|---|
| Q-1 | Where do cube props live? | `actors::framework` (as now) or `world::spatial`, which owns the cube grid | Grid and its storage in `world::spatial`, prop behaviour in `framework` |
| Q-2 | One collision module or two? | `subsystems::collision` + `world::spatial` (as now) or one `collision` module | Decide when porting `1EA0210` |
| Q-3 | Do particles belong in `bt_render`? | Particle *update* does raycasts, water lookups and plays sounds | Keep in `bt_render::particles`, get world queries through a trait |
| Q-4 | Where does runtime animation live? | `bt_render::animation` (as now) or its own crate | Its own module is enough. Gameplay reads animation progress, so `bt_game` depends on it |
| Q-5 | Map mesh effects (`1EC6180`, `1EC7E20`, `overlays/id/*`, `gl/id*`) | `world::scene` (as now) or `world::mesh_fx` | `world::mesh_fx`, once the overlays are mapped |
| Q-6 | Does the actor framework need an `ai` module? | Perception and targeting queries (`1EE5DF0`, `1EE27C0`) | Wait for the `ch` overlays |
| Q-7 | Frame layout and split-screen viewports | `bt_render::gfx` (as now) or `bt_render::frame` | `frame`, if `gfx` keeps growing |
| Q-8 | Game mode 2 (`1EAD060`) | Looks like a replay or challenge mode, not confirmed | Check with `glrecord` (`1E831D0`) |

Three TUs are classified with low confidence: `1E7EC10`, `1EA4CD0` and `1EDD9C0`.
Their users are mostly in overlays that are not decompiled yet.

## 7. Overlays (preview)

The overlays will be mapped once they are decompiled. Their name prefixes already
show where most of them will go. **This table is preliminary.**

| Prefix | TUs | Probable target |
|---|---:|---|
| `ch` | 456 | `actors::{npc, enemies, bosses}`, `collectibles`, `interactables`, `world::environments` (by actor) |
| `bs` | 105 | `actors::player::state_machine` states, `actors::transformations` |
| `ba` | 57 | `actors::player` optional subsystems |
| `nc` | 29 | `subsystems::camera` modes (including `nc/ba/*`, see §4.4) |
| `su` | 58 | various subsystems, minigames, bosses |
| `gc` | 32 | game control: `world::scene`, `subsystems::ui`, `session`; many have a thin `core2` wrapper they merge with |
| `gl` | 25 | `subsystems::progress` (save data, flags, EEPROM), `paths`, `world::scene` |
| `fx` | 17 | `bt_render::particles`, `subsystems::effects` |
| `id`, `vp` | 23 | map mesh effects (Q-5) |
| `sc` | 5 | `subsystems::ui` (HUD, info bar, radar) |
| `gz` | 4 | `bt_platform::debug` |
| `ml` | 2 | `bt_core::math` |
| `co`, `an`, `seq` | 6 | `bt_audio::music` (themes), cutscene sequences |
| `db`, `ca`, `gs`, `ge`, `in`, `pl`, `rt`, `tr` | 30 | to be checked |

## 8. How the mapping was made

1. A script ([`tools/extract_facts.py`](../tools/extract_facts.py)) extracted from the decomp sources the functions of each core TU
   (including K&R definitions), the calls between TUs, the callers, the GBI and
   libultra usage and the string literals.
2. The 257 C TUs were split into 17 contiguous batches in ROM order, since
   neighbours are often related. Each batch was read and classified by an AI
   agent (Claude). The agent read the C code itself, followed callers and callees
   across TUs, and had to back every classification with evidence from the code.
   Banjo-Kazooie knowledge was allowed as a hint only.
3. A script checked that every function of every TU is assigned to exactly one
   target.
4. The results were consolidated by hand: module names were unified, the player
   and rendering modules were given submodules, and the non-C units were added.

Every entry in `mapping/core.toml` records its evidence, its confidence and its
open questions. Before a TU is ported, its classification should be checked
again ([R-8.2](RULES.md#8-way-of-working)).

## Decision log

| ID | Date | Decision | Status |
|---|---|---|---|
| D-1 | 2026-10-20 | Crates are prefixed `bt_`. There is no crate named `core` | accepted |
| D-2 | 2026-10-20 | Original segments and TU boundaries do not shape the Rust tree. TUs may be merged or split | accepted |
| D-3 | 2026-10-20 | No dynamic overlays: static linking, entrypoints become trait implementations or enums | accepted |
| D-4 | 2026-10-20 | The port is equivalent, not identical: verified by differential fuzzing, not byte-matching | accepted |
| D-5 | 2026-10-20 | Rare's audio engine is ported faithfully. Only synthesis moves to the platform backend | proposed |
| D-6 | 2026-10-20 | Behaviour-relevant rendering tricks (depth readback, render-to-texture, game-controlled frame pacing) are supported by the backend | proposed |
