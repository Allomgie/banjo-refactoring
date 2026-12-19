# Architecture

Status: **draft**, pinned to the final decomp commit
[`dd255b2831`](https://github.com/Allomgie/banjo-tooie/tree/dd255b2831b7aa6bd8e6c6b88fedd2a8bf549462),
where the decompilation is complete. It covers every C translation unit (TU) of
the game: `boot`, `core1`, `core2` and the overlays. The mapping was first built
on commit
[`6eecd2a379`](https://github.com/Allomgie/banjo-tooie/tree/6eecd2a379ea5f8d5d5bd1873667d986cf7c94df),
where the overlays came from the author's then unpublished local matches (96 % of
the overlay functions); the remaining 238 were read from their assembly
([section 7](#7-overlays)). The re-pin to the final commit changed no assignment
([section 8](#8-how-the-mapping-was-made)).

This document describes the planned crate and module structure of the Rust
port, and why it looks the way it does. The detailed assignment of every TU is
in [`TU_MAP.md`](TU_MAP.md) (core) and [`TU_MAP_OVERLAYS.md`](TU_MAP_OVERLAYS.md)
(overlays), generated from [`mapping/core.toml`](../mapping/core.toml) and
[`mapping/overlays.toml`](../mapping/overlays.toml). The rules that govern the
port are in [`RULES.md`](RULES.md). How the port is verified is in
[`VERIFICATION.md`](VERIFICATION.md), and every intended difference from the
original is listed in [`DEVIATIONS.md`](DEVIATIONS.md).

## Contents

1. [What the original looks like](#1-what-the-original-looks-like)
2. [Crates](#2-crates), with [2.1 Phases](#21-phases)
3. [Module tree](#3-module-tree)
4. [What the code analysis found](#4-what-the-code-analysis-found)
5. [What is not ported](#5-what-is-not-ported)
6. [Open questions](#6-open-questions)
7. [Overlays](#7-overlays)
8. [How the mapping was made](#8-how-the-mapping-was-made)
9. [Verification](#9-verification)
10. [Decision log](#decision-log)

---

## 1. What the original looks like

The N64 game is split into segments because of RAM, not because of design:

| Segment | C TUs | Functions | What it really contains |
|---|---:|---:|---|
| `boot` | 3 | 8 | Cold boot: loads and decompresses `core1`, seeds the overlay table |
| `core1` | 55 | 494 | Mostly the N64 OS layer (scheduler, controllers, VI, audio manager) and Rare's modified copy of the libultra audio library; also the heap, the matrix stack, decompression, the crash screen |
| `core2` | 199 | 4,637 | The engine and the core of the game: player, actor framework, camera, rendering, assets, collision, audio control, flags, the main loop |
| overlays | 851 | 11,266 | Everything specific: player moves (`bs`), actors (`ch`), effects, menus, minigames, per-level code |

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
    gcore[bt_game_core] --> render
    gcore --> audio
    gcore --> input
    content[bt_game_content] --> gcore
    game[bt_game] --> content
    game --> gcore
    platform[bt_platform] -. implements traits of .-> render
    platform -. implements traits of .-> audio
    platform -. pad snapshots in, rumble commands out .-> input
    platform -. implements traits of .-> rom
    exe[bt_main executable] --> game
    exe --> platform
```

The platform layer reads the ROM file from disk. `bt_rom` defines a trait for
that (for example `RomSource`), so `bt_rom` stays free of file-system code and
testable ([R-1.3](RULES.md#1-legal-boundary-the-rom),
[R-3.3](RULES.md#3-architecture)). `bt_render` and `bt_audio`, which may not
use `bt_rom`, get the trait from `bt_assets`, which re-exports it, and only
pass it on to `bt_assets` ([D-26](#decision-log)).

Input goes the other way round ([D-19](#decision-log)). `bt_input` does not
call the hardware: once per frame `bt_platform` reads the pads and passes
`bt_input` a snapshot (per pad whether it answered, its buttons and its raw
stick), and the rumble logic in `bt_input` returns rumble commands per
channel, which `bt_platform` carries out on the motors. The OS glue of the
original around both (the joy and motor threads, their SI events, the SI
lock, `osCont*`, `__osMotorAccess`) is not ported (§5).

| Crate | Role | Core TUs | Core functions | Overlay TUs | Overlay functions |
|---|---|---:|---:|---:|---:|
| `bt_core` | Foundations without game or hardware knowledge | 42 | 439 | 2 | 26 |
| `bt_rom` | ROM verification, reading, decompression, decryption, ROM tables: the copyright boundary | 9 | 42 | 3 | 7 |
| `bt_assets` | Decoding and in-memory caching of asset formats | 12 | 136 | 9 | 57 |
| `bt_render` | Game-side rendering: builds draw lists, knows no GPU API | 54 | 850 | 22 | 138 |
| `bt_audio` | Game-side audio and Rare's audio engine | 25 | 322 | 2 | 11 |
| `bt_input` | Controller abstraction | 3 | 62 | 1 | 5 |
| `bt_platform` | Replaces the N64 hardware and libultra | 34 | 203 | 5 | 15 |
| `bt_game_core` | The game's engine: actor framework and kit, player, transformations, subsystems (camera, collision, physics, effects, dialog, ui, …), world infrastructure (manager, scene, spatial, transit, mesh_fx), the collectible registry and inventory, the minigame shell and records | 130 | 2,970 | 398 | 5,475 |
| `bt_game_content` | The game's content: npc, enemies, bosses, the individual collectibles, interactables, world environments, the individual minigames | 0 | 0 | 407 | 5,234 |
| `bt_game` | Top level: game loop, session and game modes (incl. replay, multiplayer, Bottles' Revenge), registry of all actor kinds | 4 | 70 | 8 | 288 |
| *(not ported)* | Byte-matching artefacts and code the Rust standard library covers | 22 | 45 | 2 | 10 |

A TU split across crates is counted in each. `bt_modding` comes later
([R-8.4](RULES.md#8-way-of-working)); it is not listed because nothing maps to
it yet.

Two things stand out in these numbers:

- **The game is split into three crates.** `bt_game_core` is the engine of the
  game, `bt_game_content` everything that is placed in the world, and `bt_game`
  ties them together. Content depends on the core, never the other way round;
  the only place that knows every actor kind is the registry in `bt_game`
  ([D-14](#decision-log)). Together they hold three fifths of the core and 98 %
  of the overlays. The player alone is about 1,400 core and 2,300 overlay
  functions; the transformations add almost 1,000 more. `bt_game_core` may be
  split further once the interfaces between player, camera and collision are
  stable. Which module goes to which crate is in [section 3](#3-module-tree).
- **`bt_platform` is small in functions but large in work.** Most of it
  replaces libultra and RSP microcode, which is not counted here: the GBI
  interpreter and the audio mixer have to be written, not ported.

### 2.1 Phases

The work runs in phases ([D-13](#decision-log)). The refactoring comes first and
covers every TU, graphics and audio included. Only then does the focus move to
the port with an own platform layer.

| Phase | Goal | What "done" means |
|---|---|---|
| **0, planning** (criteria met 2026-11-04) | Mapping, rules, type catalogue, verification concept, tooling | All documents are in place, the type catalogue is started, and the MIPS runner ([VERIFICATION.md §3](VERIFICATION.md#3-the-mips-runner)) runs for a first pure function. Met: the RNG (`core2/1EB5980.c`) is `verified` against the original |
| **1, refactoring** (next) | Every TU is refactored into Rust, **including the game-side graphics and audio code**. Verification works on functions, states and command lists | Every TU is `verified`, or `manual` with a reason |
| **2, port** | Own platform layer: renderer (for example Vulkan directly, or `wgpu` as the Rust-native way over Vulkan, Metal and DX12; B-8), audio output, input, save storage. Replaced modules become `legacy` | Playable. Trace comparisons against the original run |
| **3, upkeep** (optional) | Deviations as options, modding extension points, comfort | open-ended |

**Order within phase 1:** bottom-up along the dependency order
([R-8.1](RULES.md#8-way-of-working)). A suggestion for the first steps:

1. `bt_core::math`, the pure functions first (§4.11)
2. the RNG
3. rarezip / inflate
4. checksums
5. asset parsers
6. actor kit and framework
7. player
8. actors

`bt_rom` and `bt_assets` get priority early in phase 1 (C-11),
because without parsed assets there are no meaningful `snapshot` tests for
models, animations and level set-ups. Each asset format gets a description as a
Rust type with doc comments, recorded in the type catalogue: a readable
documentation of the format, without the data itself.

**Legacy code.** Code that is refactored and verified in phase 1 but replaced in
phase 2 (for example the display-list building, once an own renderer exists)
gets the status `legacy` ([R-6.4](RULES.md#6-provenance-and-documentation)). It
stays in the repository, keeps building and keeps its tests, so it does not rot
and serves as the reference for its replacement. Recommended: the replacement is
tested differentially against it, which makes the legacy code a second-order
oracle. Whether legacy code is kept behind a Cargo feature `legacy` or in a crate
`bt_legacy` is not decided yet (B-9).

## 3. Module tree

The numbers after each module are *TU parts / functions* from the core. Modules
without numbers are expected to be filled by the overlays.

```text
bt_core
├── math            20 / 254   vectors, matrices, matrix stack, angles, quaternions, geometry, splines (pure), RNG
├── memory          10 /  68   heap, handle tables, defrag (replaced by Rust ownership, D-20, §5)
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
│   │   ├── state_machine 8 / 139  states, interrupts, state timers, control masks
│   │   ├── input        4 / 136   buttons, locks, stick, move preconditions
│   │   ├── movement    10 / 170   physics, position, yaw/pitch/roll, ground/water, climbing
│   │   ├── collision    4 / 103   collision spheres, ledge grab, contact, damage response
│   │   ├── vitals       6 /  65   health, air, fall damage, invulnerability
│   │   ├── appearance   7 / 183   model, animation, eyes/blinking, bone lookups
│   │   ├── abilities    2 /  43   attacks, carrying, egg ammo
│   │   └── effects      4 /  75   footsteps, bubbles, shadow, player sounds
│   ├── transformations         Humba Wumba transformations (overlays)
│   ├── npc / enemies / bosses  (overlays, mainly `ch`)
├── collectibles     2 /  67   collectible registry, inventory counters
├── interactables              (overlays)
├── subsystems
│   ├── camera      23 / 353   the dynamic camera: 25 components, 27 modes, presets, node database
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

**Which game crate a module belongs to** ([D-14](#decision-log)). Module paths
in the mapping stay `bt_game::…`. They describe a module's place in the game,
and the crate follows from the path by the rule below. That keeps the paths
stable if `bt_game_core` is split further later.

| Crate | Modules |
|---|---|
| `bt_game_core` | `actors::framework`, `actors::player`, `actors::transformations`, `subsystems` (for `minigame` only the shared parts below), `world` except `environments` and `props`, and the shared parts of the content families: the module `collectibles` itself (registry, inventory counters), the module `subsystems::minigame` itself (records, tournaments), `subsystems::minigame::sub_game` (the minigame shell, `su/bgame`) and `subsystems::minigame::scoreboard` (`su/multiscore`) |
| `bt_game_content` | `actors::{npc, enemies, bosses, hazards}`, the individual collectibles (`collectibles::<kind>`), `interactables`, `world::environments`, `world::props`, the individual minigames (`subsystems::minigame::<game>`) |
| `bt_game` | `session` |

The rule for the content families is the same everywhere: what all members
share lives in the core, each member lives in the content ([D-15](#decision-log)).
`world::props` (1 TU) stays in the content.

### 3.1 What the overlays add

The overlays fill the leaves of this tree. Overlay modules are given down to the
file the code would live in (for example `bt_game::actors::enemies::bigfoot`).
These branches are new or much larger:

```text
bt_game
├── actors
│   ├── framework::kit::*        Rare's shared actor helper library (su/baddie/*, su/chase):
│   │                            find, link, fade, audio, talk, item exchange, route, skeleton, …
│   ├── framework::{expression, eye_blink, shadow, props, registry}
│   ├── player::states::*        one leaf per player state or state family (bs/*), incl.
│   │                            drone (12 sub-states), first_person, kazooie, banjo
│   ├── player::{abilities, movement, appearance, collision, …}::*   the ba/* subsystems
│   ├── transformations::<form>::{states, component, …}
│   │                            every alternative player form: bee, van, submarine, washing_machine,
│   │                            detonator, trex, snowball, stony, clockwork_kazooie, golden_goliath, mumbo
│   ├── npc::* (89 TUs) · enemies::* (48) · bosses::* (53)
│   └── enemies::ai::{walker, flyer}   shared walking and flying baddie AI (su/coaster*)
├── collectibles::*              jiggy, jinjo, glowbo, cheato_page, doubloon, stop_n_swop, pickups, …
├── interactables::*             doors, switches, breakables, pads, lifts (many are data rows, §4.14)
├── subsystems
│   ├── camera::{modes::*, pod::*, node_db, deflect}   camera modes (nc/*), scripted cameras, node database
│   ├── minigame::* (51 TUs)     kickball, Canary Mary races, quiz, Dodgems, FPS, tournament, …
│   ├── effects::*               exploder, fire, lights, sparkle, water, weather, Mumbo magic
│   ├── cutscene::{intro, credits, anim_sequence, sequence_tables}
│   └── dialog::{zoombox, state, exec, camera} · ui::{option_menu, infobar, intro_text}
├── session::{game_select, replay, multiplayer, attract, bottles_revenge}
└── world
    ├── environments::<world>::* (84 TUs)   level controllers and scenery
    └── mesh_fx::*               map-mesh vertex effects: registry + 16 kinds, vp/* plug-ins (§4.16)

bt_rom::crypt                    CIC-derived key stream (§4.9, Q-9)
bt_platform::{debug::crash_screen, storage::eeprom}
```

Actors that belong to one world stay under their role (`actors::npc::chuffy`,
not `actors::npc::isle_o_hags::chuffy`). The world is recorded as a field in
the mapping, and `TU_MAP_OVERLAYS.md` lists the TUs per world ([D-9](#decision-log)).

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

**In Rust** ([D-27](#decision-log), accepted; stage F proves it on the
skeleton): the actors stay a `Vec<Actor>` in the original's order with the
original's swap-remove, and the marker (`MarkerId`, its slot in the fixed
pool of 200) is the stable id; loops are the original's reverse cursor, a
`Copy` index that looks the actor up again after every call. A kind is a
`'static` descriptor `ActorInfo<W>` of data and `Option<fn>` hooks
(update, alternative update, first update, on-remove, message), reached
through a `KindRef` into the registry of `bt_game`. Framework code takes
`&mut W` with `W: ActorWorld` (accessors and up-calls); the game's `World`
implements every such trait, content takes `&mut World`. Components are
typed non-zero ids (`Option<AnimationId>`, ...) over the original's pools.
The `i32` reply of a message is the return value; the three reply
registers stay state, since a sender reads them whether or not a handler
wrote them.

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
  camera's behaviour. The overlays use the same probes for gameplay visuals as
  well: Hag 1's lamps, the onion platform's shadow, lens flares, light halos,
  cable sparks.
- **Render to texture:**
  - the projected player shadow (`1E7F6A0`)
  - the Jiggywiggy challenge (160×128 off-screen framebuffer, `1E831D0`,
    `1EC1990`)
  - `ch/bubble`, which samples the live framebuffer for refraction.
- **Frame pacing set by the game:** map markers, the bubble elevator, the cable
  car, the cannon and the onion platform change the number of VI retraces per
  frame (`core1` `D_8007913C`, `func_80015178`). The logic uses the retraces of
  the last frame as its timestep, so the game needs a hook into the frame pacer
  ([R-4.6](RULES.md#4-rust-code)).
- **Real time:** the Jiggywiggy puzzle timer runs on `osGetCount`, not on frame
  time.
- **Post-frame patches:** during the Jiggywiggy challenge, `chjiggygamenew` patches
  single pixels of the finished framebuffer. It is called from the core's z-probe
  step. The port needs a post-frame hook the game can register with, instead of
  core code calling into an overlay.

In phase 1 these tricks are verified on the game side: through the state they
produce and through the command lists, not through the picture. See the
equivalence boundaries in
[`VERIFICATION.md` §6](VERIFICATION.md#6-equivalence-boundaries).

### 4.9 Anti-tamper code: its values are game data

Banjo-Tooie is full of anti-tamper code, and in many places its results feed the
game itself. A port that simply drops the checks breaks the game silently.

**Checks whose results are used as values:**

- The stick scale is computed from `0xE955CCDD - D_8007DB54`. It only comes out as
  1/80 if a CRC is right (`core1/1E2D890` and others).
- `glreflight` returns `0x01C003FE` on a clean ROM. The `gleeprom` word must have
  the top byte `0x10`. `ch/nests` hands out ammo, `gc/collectDll` and `su/jiggy`
  branch, and `su/jiggy` masks the Jiggywiggy time limit with it.
- Every 1024 frames, `gldbDll_entrypoint_2` copies bits of these values into game
  flags `0x648`–`0x6A7`. Gameplay code reads several of those flags (footwear,
  stonehead, starspinner, `fire/gen`, `themedll`).
- Controller 0 is marked as broken if no 16K EEPROM is found.

**Constants hidden in the ROM:** several overlays read their data straight from
cartridge ROM with `rom_read_word(0xB0000000 + offset)` instead of storing it.
These are the destination maps of warp pads, Chuffy and the silos (each read
value + 0xA0), the piece codes of the Jiggywiggy puzzle, and the `su/jiggy`
world table.

**Obfuscated storage:** `crc.c` checksums machine code in RAM. The overlay headers
are XORed with CRCs from the decompressor (`core2/overlays.c`, `core1/1E33CF0`).
The inventory counters are XORed with a function's own instruction bytes
(`1EAAD80`).

**Needed: the CIC key stream.** `gldbDll` builds a key stream from the CIC
challenge/response. The assembly of `gldbDll_entrypoint_0` confirms how it is
used: the asset cache loads every type-10 asset through this function, which
reads it from ROM, XOR-decrypts it with a 14-byte repeating key (seeded with
asset id − 0x955) and then inflates it with rarezip. The port reproduces the
key derivation in Rust and decrypts each type-10 asset when it loads it
(`bt_rom::crypt`, Q-9). The keys are derived at run time and never stored
([R-1.3](RULES.md#1-legal-boundary-the-rom)).

**More places where the values matter:**

- The Game Select cursor only reads A/B while flag `0x64A` is set. That flag is in
  the block `gldbDll` fills from anti-tamper results, so a port that leaves the
  block at 0 gets a menu that ignores A/B.
- The Jiggywiggy puzzle shuffle also reads ROM offsets 0x934 and 0xA4.
- While the Jiggywiggy challenge runs, core2 (`1EC1AD0`) calls the overlay every
  frame to overwrite 7 or 10 fixed framebuffer pixels with their left neighbour
  (§4.8).

**In Rust:**

There are two different things here ([D-11](#decision-log)):

- **Check results the game uses** (the stick scale, the `glreflight` value, the
  top byte of the `gleeprom` word, the flags `0x648`–`0x6A7`) are computed from
  the ROM with the original checksum algorithms when the ROM is loaded. The N64
  computes them over code in RAM, and that code comes 1:1 from the ROM. Tests
  assert the known values for the supported ROM (NTSC-U,
  [R-1.4](RULES.md#1-legal-boundary-the-rom)), so the constants live only in
  the tests, not in the game code ([R-1.8](RULES.md#1-legal-boundary-the-rom)).
  Where the checksummed code lies in the ROM (the RAM range of each check and
  its ROM offset in the supported version) is layout knowledge: a code
  constant, like the offsets R-1.1 allows ([D-21](#decision-log)).
  Two values are not understood yet (`D_80079D70+0x1EC`, the `gleeprom` word).
  Until they are, they may be temporary constants marked `TODO(Q-10)` and listed
  in [`DEVIATIONS.md`](DEVIATIONS.md).
- **The checks themselves** no longer run during play, and what the original
  does when a check fails (the penalty effects) is not ported, not even as dead
  code ([D-21](#decision-log)). Each dropped check is a deviation: the module
  doc of the module that holds its code lists it under its equivalence
  decisions, and [`DEVIATIONS.md` §3](DEVIATIONS.md) lists it with what the
  original does on a failure.
- **Hidden game data** (warp destinations, the Jiggywiggy piece codes, the
  `su/jiggy` world table) is ROM content. It is read from the ROM at run time
  into typed tables, for example `WarpDestinations`. Hard-coding it would put ROM
  data into the repository ([R-1.1](RULES.md#1-legal-boundary-the-rom)).
- Storage is plain.
- Each check that is dropped rather than computed is listed in
  [`DEVIATIONS.md`](DEVIATIONS.md).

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
  its second loop, which may be a decompilation error. In `maps.h`, the ids
  `0xC9`–`0xCE` are all labelled `MT_KICKBALL_3`, but `0xCB` is the GGM Crushing
  Shed. Several flag names in `gameflags.h` look wrong too.
- At least one function in the overlay source used for the mapping is a "compile
  repair", not a verified match (`subaddierouteDll_entrypoint_9`). It has to be
  ported from the assembly.
- `ncbafly_entrypoint_4`/`_5` decompiled to empty bodies, because the decompiler
  dropped their contents.

This supports the planned clean fork of the decomp as a reading aid
([R-2.1](RULES.md#2-source-of-truth)), with the matching code as the arbiter.

### 4.11 Port the maths first

The maths TUs (`1EC8070`, `1EC9740`, `1ECA640`, `1ECB0F0`, `1ECBB80`, `1ECBCC0`,
`1ECD070`, `mlmtx`, the assembly units `1E2B200` and `1ECB9F0`) are pure, have no
global state, and are called from more than 80 TUs. They are the ideal first
target for the differential fuzzing set-up in
[R-7.2](RULES.md#7-verification). The RNG (`1EB5980`, two LCG streams) and the
inflate decompressor follow.

### 4.12 The real base classes are overlay libraries

Most `ch` actors are thin specialisations of a few shared overlays. These have to
exist as Rust types before the actors can be ported:

| Library | Overlays | Role | Users |
|---|---|---|---|
| actor kit | `su/baddie/*` (24 TUs), `su/chase` | find, link, fade, audio cues, talk triggers, item exchange, route, skeleton, joystick control | 100+ `ch` TUs, core2 framework |
| baddie AI | `su/coaster*` | walking and flying enemy state machines | hillbilly, goblin, pirate, bigfoot, warrior, 2D baddy, … |
| door / switch kit | `ch/doormake`, `ch/door`, `ch/swit` | configurable door and switch | 50+ door and 40+ switch TUs |
| exploder | `ch/exploder`, `ch/skeletonexplode` | break a model into debris | 56 TUs |
| minigame shell | `su/bgame`, `su/multiscore`, `su/subgame` | session, scoring, rewards | most minigames |
| dialog camera | `ca/pod`, `gc/dialog/camera` | conversation camera; copied by hand into several NPCs | ~150 TUs |
| deferred spawns | `ch/bad/diesetup`, `ch/bad/dieDll` + `core2/1E7F4D0` | queue of delayed spawns, **max. 22 entries, the rest is dropped** | ~50 TUs |
| option menu, zoombox | `gc/newoption`, `gc/zoombox` | menus and dialog boxes | warp pads, Chuffy, quiz, pause, game select |

This answers Q-6: the "AI" of enemies is `enemies::ai`, built on
`actors::framework::kit`.

### 4.13 Player states come in families

Every `bs` overlay has the same shape: groups of enter/update/exit functions,
plus a getter that returns a four-slot handler table (exit, enter, update,
interrupt). That maps directly onto the `PlayerState` trait from §4.2. Further
patterns:

- **Families share a session.** States of one family share a set-up that runs
  once, while the player moves between the family's states
  (`func_8009E77C`/`func_8009E74C`). They also share a scratch block at
  `PlayerState+0x188` (`ba/statemem`). In Rust that is one state struct per family.
- **Shared states are wrapped again and again.** `bs/drone` (12 sub-states,
  dispatched through a data table), `bs/rest` and `ba/bounce` are wrapped by
  dozens of families, which only add enter/exit hooks. In Rust they become
  generic states over a `CharacterHooks` / `TransformationForm` trait.
- **Each form has hooks,** selected by a "state class" id (0xC detonator … 0x11
  large T-Rex). core2 also calls these hooks directly.
- **Several overlays are near copies,** and each pair becomes one parameterised
  module:
  - `tntswim`/`vanswim`
  - `kaz/paddle`/`mum/swim`
  - `trexsmall`/`trexlarge`
  - `blongleg`/`kaz/stilt`
  - `eggass`/`egghead`

### 4.14 Many actor TUs are data

A large part of the `ch` overlays is a configuration of a shared kind:

- Doors and switches: a flag, allowed forms and angles.
- World entrance doors and train-station doors.
- Breakables and TNT targets.
- Mumbo spell targets: pad id, cast flag 0x9DE, done flag 0x9DF.
- Near-identical twins: burger and fries stands, Boggy's kids, the two
  shock-pad switches, the Mayan and Colosseum kickball.

In Rust these become rows in typed tables for one generic kind, not separate
modules. That shrinks the overlay code considerably.

Many TUs also hold several actor kinds, one per ActorInfo getter (Weldar with
body, torch, fuse boxes and head; Hoop Hurry; the quiz with five kinds). Each kind
becomes its own trait implementation in a shared module.

### 4.15 Camera modes and scripted cameras

Every `nc/ba/*` overlay is a camera mode with the same layout (size getter,
enter, empty exit, update on top of the `1EE9AB0` helpers). Fly, glide and bee
share their chase logic, and submarine, swim and Talon Torpedo share the "tilt by
thrust" maths. The "pod" family (`nc/pod`, `ca/pod`) holds the scripted cameras:
dialog, fixed and node splines. The camera node database is `ca/db*` together
with `core2/1E7EE40`. Which mode id belongs to which overlay is only in the data
of the mode table `D_801247A0`.

### 4.16 Map-mesh effects are one registry (Q-5)

`id/world` and `id/worldmake` keep a registry of 0xA8-byte entries. The effect
type is chosen by mesh-id range (101–2299, 16 types: bounce, flame, flash, glow,
light, scroll, twinkle, water, wave, wibble, …). `vp/module` is a second plug-in
family (light, wibble, flicker, glow, scroll). Actor models use the same effects
through `core2/1EDED00`, and `core2/1EC6180` is one of the registry's types.

The effects reach into gameplay: `id/bounce` launches the player, the `id/water`
height is the floor for particles, and the `id/wibble` water level is set by
actors in GI, CCL and Dippy's pool. **Decision:** `bt_game::world::mesh_fx`, with
one update pass in the registry's order, as the original does it (`flash` reads
the level `flasha` holds at that point of the pass, so a flash entered before its
flash alpha reads the previous frame's level; Q-4dL6-5), and traits for world
queries and the player. The generic vertex-group iteration (`gl/id`, `gl/idmake`) stays in
`bt_render::model::mesh_groups`.

### 4.17 Save data and the EEPROM layout

The save system is six overlays (`gl/crc`, `gamedata`, `gamestore`, `savegame`,
`obaldata`, `obalsettings`). The EEPROM layout is fixed: 2 × 0x80 for settings
plus 4 × 0x1C0 for slots, which is exactly 16 Kbit. There are four physical slots
for three visible files. A save writes the spare slot and then swaps the slot
map. The game image starts with the magic `KHJC`, followed by tagged sections.
`gl/crc` is a real save checksum, not anti-tamper. Its step function lies in the
hand-written assembly at `core2/1EF0140`, so it has to be bit-exact.

### 4.18 Game modes: Replay, multiplayer and the cut "Bottles' Revenge"

The four values of the byte `D_8012B3F2` are the **play modes** (normal,
Bottles' Revenge, Replay, multiplayer; `PlayMode` in the port). They are not the
"game mode" of the session's mode machine (loading, playing, paused, special
sequence), which stays `GameCore::mode`.

Play mode 2 (`func_800D395C`) is the **Replay menu** (`gc/frontend`), which
answers Q-8. About 30 boss and minigame overlays check it, and leave through
`gcfrontend` entrypoints 9/10/11. Play mode 3 (`func_800D3948`) is multiplayer.
Play mode 1 is **"Bottles' Revenge"**, a two-player mode that was cut from the
released game and can only be switched on through cheat devices or hacks. Player 2
plays the evil spirit of Bottles the mole and takes over the enemies near player 1:

- In this mode, `su/autobaddies` spawns the spirit (`ch/evilspirit`, probably actor
  0x153) on every map.
- To take over an enemy, the spirit sets its joystick bit (`actor+0x64` bit 0x20,
  controller 1) and sends message 1. Message 2 lets the enemy go again.
- Enemies such as `ch/eel`, `factory/drums` and `factory/battery` answer these
  messages and then steer by joystick. A radar shows where they are.

The code is complete, and the port keeps it: it is refactored and verified like
all other code. In the port it is hidden at first, as in the original. Making it
a playable mode is planned, with low priority; it is listed as cut content in
[`DEVIATIONS.md`](DEVIATIONS.md#2-cut-content) (Q-15). The actor kit needs a
"possessable" interface for it.

Single-player and multiplayer branches (egg counts, health, scores) are copied
into many states and minigames. A `MinigameMode::{Normal, Replay, Multiplayer}`
parameter and a shared ammo/health provider avoid those copies.

### 4.19 Hidden global state

Several systems keep state in raw global blocks:

- `D_80127194` is a per-map storage block. It holds the `co/sectionstor` table
  (0x10B words), the warp lock (+0x42C) and minigame data (+0x434). On map exit,
  `co/sectionstor` saves three things for maps 0xA0–0x1A9:
  - the game-flag word `D_8011B990`
  - the collectible state
  - a snapshot of the actors (`su/baddie/store`)

  It restores them when the map is entered again.
- `D_8012762C` is the current level id.
- `D_80127EF4`, `D_80127EF0` and `D_80127614` hold screen flashes, light tweens
  and quiz state.
- `D_80127610` holds credits state that survives warps.

Many small actor state machines and counters live in bit groups of game flags
(`func_800DA564`/`func_800DA7A8`). In Rust these become fields of `World`,
`Session` or `Progress`, plus typed counters over flag ranges.

Initialisation order is a contract. `gsworldDll` entrypoints 1/2 fix the order in
which about 60 subsystems are set up and torn down per map. Like the player's
update order (§4.1), it stays one explicit `World::load` / `Drop` sequence.

### 4.20 Bugs in the original

The assembly review found bugs in the original code. Each one has to be either
reproduced or fixed, and every fix is a deviation (R-2.3). This list is the start
of [`DEVIATIONS.md`](DEVIATIONS.md#1-bugs-in-the-original), which tracks the
status of each bug:

| Where | Bug |
|---|---|
| `gl/splinenode` ep1 + `func_800D7E38` | The function returns only 0 or 2, but the caller stops the node walk only on 1, so a teleport to another node never ends the walk |
| `gl/splinenode` ep1 | In the teleport branch, path, t and position are written before the target node is checked; an unknown event id writes uninitialised stack values |
| `id/flame` ep3 | Loops one band past its 8-slot arrays; with 8 band breaks, `freq[0]` is overwritten with 0 |
| `gc/collectDll` `func_808003E0` | Passes a word count as a byte count to `heap_realloc`, so the buffer is too small |
| `gc/dialog/camera` ep7 | Uses an uninitialised table index when `func_800F5D18` returns something other than 0–2 |
| `gc/sectionDll` ep2/ep4 | No NULL check; an unknown map gives a garbage index or a read from address 4 |
| `su/expressmorph` `func_808002BC` | Reads `rows[-1]` when no row matches |
| `core2/vector.c` `func_800B2C1C` | Use after realloc (no caller; `vector.c` is replaced by `Vec<T>`) |
| `ch/factory/robot` `func_80801278` | Always returns 1, so its callers' checks never fail (harmless, but surprising) |

Some original behaviour is deliberate and only looks like a bug. For example,
`ch/transparentfish` (Seemee) shuffles its items with a random seed stored in the
save file (flags 0x6C0/0x6C1). The RNG has to be exact, or existing saves get a
different layout.

## 5. What is not ported

A good part of the core exists only because of the N64. These functions are
recorded in the mapping, but have no Rust target or become trivial:

| What | Where | Why it goes |
|---|---|---|
| Overlay loading, relocation, syscall trampolines | `core2/overlays.c`, assembly `1E5B6F0`, `overlay_syscalls` | Static linking (R-3.6) |
| Heap defragmentation and pointer fix-ups | `defrag.c`, `tidy.c`, `1E32FE0`, `1E80A70` (`do_tidy`), `1E8DC70`, and a `*_defrag` function in about 40 TUs | Rust allocations do not move. Every `x = defrag(x)` disappears |
| The heap allocator and its handle tables | `heap.c` (alloc, realloc, free, the block list and free list), `1E33860` (block search), `1E36310` (heap bounds), `1E32FE0` (movable handles) | Rust owns the memory ([D-20](#decision-log)): callers use `Box` and `Vec`, and a handle becomes a plain reference or index. The module doc of each caller gives the equivalence. A heap query whose answer the game reads (free space, fragmentation) gets a fixed answer, listed in DEVIATIONS.md. The oracle tests of the callers use the runner's served heap (I11), so the allocator is not needed to verify them |
| OS glue of the pads and the rumble motors | `core1/1E2D890` (joy thread, SI events), `core1/1E2F380` (motor thread, start-up, `__osMotorAccess`), the SI lock | The platform reads the pads and drives the motors ([D-19](#decision-log), §2). A function of that glue that game code calls keeps its name in `bt_input`, as a function that emits the matching rumble command |
| Memory-pressure handling | `1E83680`, part of `1E837B0` | No 4 MB limit. May return as an optional cache budget |
| Decompression copies | `boot/1140.c` is a byte copy of `core1/1E33CF0`; `core2/1EF01E0` is a third inflate | One implementation in `bt_rom::compression` |
| Double buffering of vertex sets, dcache writebacks, fill-rect z-clears | map model, sky, reflection | Backend concerns |
| Anti-tamper checks and their penalty effects | see §4.9 | The checks no longer run during play, and their penalty effects are not ported (D-21); each is listed in the module doc and in DEVIATIONS.md §3. The results the game uses are game data and stay: they are computed from the ROM when it is loaded (D-11, R-1.8) |
| BSS placement units, padding | `core1bss*`, `core2bss*`, `core1bss2.c` | Byte-matching artefacts |

## 6. Open questions

These decisions are still to be made. Q-1 to Q-15 are described in more detail
in the `open_questions` field of the TUs concerned. B-1 to B-9 came up with the
decisions on verification and phases (D-12, D-13), B-10 with the answer to B-7;
they are not tied to single TUs.

| # | Question | Options | Status / leaning |
|---|---|---|---|
| Q-1 | Where do cube props live? | `actors::framework` (as now) or `world::spatial`, which owns the cube grid | Open. Grid and its storage in `world::spatial`, prop behaviour in `framework` |
| Q-2 | One collision module or two? | `subsystems::collision` + `world::spatial` (as now) or one `collision` module | Open. Decide when porting `1EA0210` |
| Q-3 | Do particles belong in `bt_render`? | Particle *update* does raycasts, water lookups (`id/water`) and plays sounds (rain) | Open. Keep in `bt_render::particles`, get world queries through a trait |
| Q-4 | Where does runtime animation live? | `bt_render::animation` (as now) or its own crate | Open. Its own module is enough. Gameplay reads animation progress, so `bt_game` depends on it |
| Q-5 | Map mesh effects | `world::scene` or `world::mesh_fx` | **Answered:** `world::mesh_fx` (§4.16) |
| Q-6 | Does the actor framework need an `ai` module? | Perception, targeting, navigation | **Answered:** `enemies::ai` on top of `framework::kit` (§4.12) |
| Q-7 | Frame layout and split-screen viewports | `bt_render::gfx` (as now) or `bt_render::frame` | Open. `frame`, if `gfx` keeps growing |
| Q-8 | Game mode 2 (`1EAD060`) | — | **Answered:** the Replay menu (§4.18) |
| Q-9 | How are type-10 assets decrypted in the port? | Port the CIC key derivation, store the keys as constants, or take them from an emulator | **Answered:** the CIC response and the key derivation of `gldbDll` are reproduced in Rust (`bt_rom::crypt`); keys are derived at run time and never stored (§4.9, R-1.3). Acceptance test for `bt_rom::crypt`: type-10 assets decrypted this way inflate with rarezip without errors. Still to research: where exactly the 14-byte keys come from |
| Q-10 | Clean-ROM values of the anti-tamper checks | Compute from the ROM, or hard-code per ROM version | **Answered:** computed from the ROM with the original algorithms; tests assert the expected values for the supported ROM (NTSC-U, D-21); values not yet understood (`D_80079D70+0x1EC`, the `gleeprom` word) may be temporary constants marked `TODO(Q-10)` (R-1.8). Still to work out: which values can be computed and which stay constants for now |
| Q-11 | Where do Mumbo spell targets live? | `interactables::mumbo_pad::spells::*` (as now), the world, or `transformations::mumbo::spells` | Open. Spell casting in `transformations::mumbo`, targets as data rows of one interactable kind |
| Q-12 | Which state of the screen transition is game logic? | `gc/transitionDll` turns off world update/draw, fades music and locks the player | Open. Split: logic in `world::transit`, drawing in `bt_render::effects` |
| Q-13 | Does moved map geometry move its collision? | `volcanobits` and others move mesh vertices through `glid` callbacks | Open. Check in the map collision code (`1E97EF0`) |
| Q-14 | Should `bt_game` be split into several crates? | One crate, or e.g. `bt_game_core` (framework, player, subsystems) + `bt_game_content` (actors, worlds) | **Answered:** three crates, `bt_game_core`, `bt_game_content` and `bt_game` (D-14, §2, §3). The reason is readability, and a natural flow that can be followed and documented ([RULES §0, §6](RULES.md)). The module layout allows further splits of `bt_game_core` without renaming |
| Q-15 | How does "Bottles' Revenge" (game mode 1) appear in the port? | Hidden as in the original, an option, or a recorded deviation; module `session::bottles_revenge` with a "possessable" interface in `framework::kit` | **Answered:** refactored and verified like all other code; hidden as in the original at first; planned as a playable mode, with low priority ([DEVIATIONS.md](DEVIATIONS.md#2-cut-content), §4.18) |
| B-1 | Technology of the MIPS runner | Unicorn (MIPS32 big-endian), an own VR4300 interpreter for the integer and FPU parts IDO code uses, or something else | **Decided 2026-11-04: Unicorn** with corrections for what it gets wrong (D-16, [VERIFICATION.md §3](VERIFICATION.md#3-the-mips-runner)) |
| B-2 | Can crossfuzz take an external target with its own coverage reporting? | Yes → an adapter; no → an own variant | **Answered 2026-11-04: yes** ([VERIFICATION.md §8](VERIFICATION.md#8-tooling-and-the-fuzz-engine)). The runner is a crossfuzz target that reports the edges of the MIPS code; tried on the RNG |
| B-3 | How are callee boundaries fixed per function, and who maintains the stubs? | Per specification, per TU, or automatically from the call graph | **Decided 2026-11-04** (R-7.4): per specification, written by the porter and accepted in review. Callees run for real by default; stubs only for hardware and OS and at the interfaces of the architecture; their call log is compared. Runner support follows |
| B-4 | Frame timing: how does the timestep enter the logic, and how do traces replay lag? | See [VERIFICATION.md §7](VERIFICATION.md#7-traces) | Open. Phase 1, before the first trace tests. Leaning: the timestep is an input of the logic (`World::step(dt_retraces, input)`) |
| B-5 | Tool for recording traces | An existing emulator with scripting or savestates, the MIPS runner grown into a partial emulator, or a hybrid | Open. Phase 1, once the first `snapshot` tests run |
| B-6 | How is the state for `snapshot` tests produced? | Random from the type catalogue, from real dumps, or both | Open. With the type catalogue |
| B-7 | What does the original do on float-to-int overflow and on integer division by zero on the target hardware? | Measure in the MIPS runner | **Answered 2026-11-04** ([VERIFICATION.md §3](VERIFICATION.md#3-the-mips-runner), "Hardware behaviour"): out-of-range, infinite, NaN and subnormal conversions stop the game (unimplemented operation); C divisions are guarded by IDO's checks. The runner models what Unicorn gets wrong |
| B-10 | Flush to zero on the host: the console flushes subnormal results (FS), x86 and ARM keep them unless the FPU is told to flush | Set flush-to-zero (and denormals-are-zero) for the game thread in `bt_platform` and for the candidate in the harness; or prove per module that no subnormal arises | **Decided** (author, 2026-11-04, confirmed 2026-11-08): no global flush-to-zero. Each module proves where it diverges (the B-10 special values of the harness, VERIFICATION §4) and judges the reachability; the standing rule of PORTING_GUIDE §6.1 accepts what is not reachable, and DEVIATIONS §5 lists every case. Exceptions where they make sense, each decided by the author and recorded here: for example a module with a reachable case emulates the flush in its own functions. Found with B-7 and shown by the crossfuzz trial: `func_800DC178` diverges without flush-to-zero and agrees with it |
| B-8 | Renderer technology for phase 2 | Vulkan directly, `wgpu`, or something else | Open. Phase 2, not now |
| B-9 | How is `legacy` code kept apart (§2.1)? | A Cargo feature `legacy`, a crate `bt_legacy`, or decide later | Open |

Low-confidence classifications: 2 core TUs (`1E7EC10`, `1EDD9C0`; a third,
`1EA4CD0`, turned out to be the Taxi Pack registry) and 27 overlay TUs.
Most of the overlay cases are actors whose code checks no map id, so their world
is inferred from flags, names or the overlay order.

## 7. Overlays

All 851 overlay TUs (11,266 functions) are mapped in
[`TU_MAP_OVERLAYS.md`](TU_MAP_OVERLAYS.md):

- **Confidence:** 521 high, 303 medium, 27 low.
- **Splits:** 69 TUs are split across modules.
- **Coverage of the source used** when the mapping was built: 96 % of the overlay
  functions were available as C. 389 entries were still assembly. 151 of those are
  rodata (`R_*`), and 238 are code. All 238 were then read from their assembly,
  with the author's partial C attempts as a reading aid. In the final decomp all of
  them are C; their placement has not been re-read against that C yet. Each one is
  recorded per TU (`asm_review`):
  - what it does
  - its module
  - which partials can be trusted

  229 of them stayed in the module they had been placed in. 9 moved: for example
  `gcmapsects_entrypoint_6` is a water-level query, `chhoneyb_entrypoint_2` draws
  the honeycomb HUD row, and `gspropsDll_entrypoint_2` registers zone bounds. Many
  guessed roles were corrected, and 8 TUs went from low to medium or high
  confidence.

Where the groups go:

| Group | TUs | Main targets |
|---|---:|---|
| `ch` | 456 | `actors::npc` (88), `world::environments` (80), `actors::bosses` (53), `subsystems::minigame` (44), `actors::enemies`, `interactables`, `collectibles` |
| `bs` | 105 | `actors::player::states` (103), `actors::transformations` (40) |
| `su` | 58 | `actors::framework::kit` (28), `subsystems::minigame`, `actors::enemies::ai` |
| `ba` | 57 | `actors::player::*` (46), `actors::transformations` (10) |
| `gc` | 32 | game control: `world::{spatial, manager, scene}`, `subsystems::{dialog, ui}`, `session::replay`; most merge with their core2 counterpart |
| `nc` | 29 | `subsystems::camera` (29: modes and the pod family) |
| `gl` | 25 | `subsystems::progress` (save system), `subsystems::paths`, `bt_render::model`, `bt_rom::verify` |
| `fx` | 17 | `subsystems::effects` (presets), `bt_render::particles::weather`, `bt_render::sprite` |
| `id`, `vp` | 23 | `world::mesh_fx` (§4.16) |
| `db` | 11 | `bt_assets::model` (model file parts), `bt_render::model` |
| `gs` | 8 | `actors::framework::props`, `bt_assets::level::stream`, `session::attract` |
| `sc` | 5 | `subsystems::ui::infobar`, radar |
| `ca` | 4 | `subsystems::camera::{node_db, pod}` |
| `gz`, `in`, `co`, `an`, `seq`, `pl`, `rt`, `tr`, `ml`, `ge` | 17 | debugger, cutscene cues, audio themes, lighting, maths |

By world: 486 TUs are not tied to one world (`global`). The rest are spread over
the eleven worlds, the cutscenes and multiplayer.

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
5. For the overlays:
   - Each decomp TU file had its `GLOBAL_ASM` lines replaced by the matched
     functions from the author's local work. Functions still in assembly stayed
     marked.
   - The fact sheets were rebuilt with `extract_facts.py --overlays`, which also
     resolves the `_<overlay>_entrypoint_N` trampolines.
   - 34 batches were classified as before, with the module tree of this
     document and the core mapping as the reference.
   - The consolidation applied the decisions D-7 to D-10 and fed corrections
     back into the core mapping (`1EA4CD0`, `1EC6180`, `1EC7E20`, `1EDED00`,
     the units `1E358F0` and `1EF0140`).
6. The 238 overlay functions without C were read from their target assembly by 11
   agents, with the author's partial C attempts as a reading aid. The results
   were merged per function (`asm_review` in `mapping/overlays.toml`), moved 9
   functions, updated TU summaries, confidence and open questions, and split
   `core2/1EAEB40` (dialog speaker state vs. trigger dispatch).
7. A coverage check against the decomp at the pinned commit (2026-10-25)
   confirmed that every C TU and every function is assigned to exactly one
   target. It corrected the `functions` count of 13 TUs: alternative
   definitions of one function (`#ifdef NONMATCHING`/`NON_MATCHING`, `#if 0`)
   had been counted twice, and the parser of `extract_facts.py` misses
   definitions that return a function pointer or take one as a K&R parameter.
   It also added the assembly stub `func_80017840` (`core1/1E2F380_head.inc`)
   and `src/buffers.c`, a C file with data only, as a non-C unit.
8. When the decomp was complete (2026-11-04), the mapping was re-pinned to its
   final commit `dd255b2`. The parser of `extract_facts.py` now reads only the
   branches of `#if`/`#ifdef`/`#ifndef` that the matching build compiles. The
   comparison with the final commit found every TU and every function, all
   names and all counts unchanged: the cleanup of the decomp renamed no
   function. The only change was that no function is assembly any more, so the
   overlay `asm_only` lists are empty; `asm_review` is kept as the record of how
   those functions were placed.

Every entry in the mappings records its evidence, its confidence and its open
questions. Before a TU is ported, its classification should be checked again
([R-8.2](RULES.md#8-way-of-working)).

## 9. Verification

How the port shows that it behaves like the original is described in
[`VERIFICATION.md`](VERIFICATION.md). In short ([D-12](#decision-log)):

- The decompiled C is the **blueprint** for every test: input ranges, edge
  cases and the state a function touches are taken from it.
- The **oracle** is the original code as the matching project builds it with
  IDO, run in a MIPS runner. A host-native build of the C code is never the
  oracle ([R-7.2](RULES.md#7-verification)).
- The Rust function is the **candidate**.
- Each TU has a verification kind (`pure`, `snapshot`, `trace`,
  `command_list`, `manual`, `none`), recorded in the mapping. For graphics and
  audio, phase 1 compares command lists, not pictures or sound.

## Decision log

| ID | Date | Decision | Status |
|---|---|---|---|
| D-1 | 2026-10-20 | Crates are prefixed `bt_`. There is no crate named `core` | accepted |
| D-2 | 2026-10-20 | Original segments and TU boundaries do not shape the Rust tree. TUs may be merged or split | accepted |
| D-3 | 2026-10-20 | No dynamic overlays: static linking, entrypoints become trait implementations or enums | accepted |
| D-4 | 2026-10-20 | The port is equivalent, not identical: verified by differential fuzzing, not byte-matching | accepted |
| D-5 | 2026-10-20 | Rare's audio engine is ported faithfully. Only synthesis moves to the platform backend | proposed |
| D-6 | 2026-10-20 | Behaviour-relevant rendering tricks (depth readback, render-to-texture, game-controlled frame pacing) are supported by the backend | proposed |
| D-7 | 2026-10-20 | Overlay modules are given down to the leaf file. The overlay mapping records a `world` per TU | accepted |
| D-8 | 2026-10-20 | `actors::transformations` holds every alternative player form, including Mumbo, Golden Goliath and Clockwork Kazooie. Banjo and Kazooie on their own stay in `player::states::{banjo, kazooie}` | accepted |
| D-9 | 2026-10-20 | World-bound actors stay under their role (`actors::npc::chuffy`); their world is metadata, not a path segment. Only `world::environments::<world>` is ordered by world | accepted |
| D-10 | 2026-10-20 | Shared actor helpers are `actors::framework::kit`; shared enemy AI is `actors::enemies::ai`; map-mesh effects are `world::mesh_fx` | accepted |
| D-11 | 2026-10-20 | ROM content that the original reads at run time (hidden tables such as warp destinations) is read from the ROM at run time into typed tables. Anti-tamper results that the game uses are computed from the ROM with the original algorithms; tests assert the known values per supported ROM version. A value that is not yet understood may stay a marked temporary constant (`TODO(Q-10)`), listed in DEVIATIONS.md | accepted |
| D-12 | 2026-10-20 | Oracle = IDO-built original functions in a MIPS runner; the C is the blueprint (§9, VERIFICATION.md) | accepted |
| D-13 | 2026-10-20 | Phases: planning → refactoring (all TUs incl. graphics/audio) → port (own platform layer; replaced modules become legacy) (§2.1) | accepted |
| D-14 | 2026-10-20 | `bt_game` is split into `bt_game_core`, `bt_game_content` and `bt_game`; further splits of `bt_game_core` once its interfaces are stable (§2, §3) | accepted |
| D-15 | 2026-10-22 | In the content families, what all members share stays in `bt_game_core`: the module `collectibles` itself (registry, inventory), the module `subsystems::minigame` itself (records, tournaments), `subsystems::minigame::sub_game` and `subsystems::minigame::scoreboard`. Each individual collectible and minigame goes to `bt_game_content`; `world::props` stays there too (§3) | accepted |
| D-16 | 2026-11-04 | The MIPS runner (B-1) runs the original functions on Unicorn 2.1.5 and corrects what Unicorn gets wrong against the VR4300 (B-7). It lives in its own repository `mips-runner` next to the port, with the adapters and the oracle tests (`port_tests`), and depends on the port crates by path; the port repository keeps the harness specifications (`verification/specs/`) and needs no build or ROM for its own tests. Unicorn is GPL-2.0, so keeping it out of the port repository keeps the port's licence free of it (VERIFICATION.md §3) | accepted |
| D-17 | 2026-11-05 | The porting pipeline, decided after the pilot (stage P: `bt_core::math::scalar`, `bt_input::controller`, `bt_core::collections`, 88 functions compared without a mismatch). **Per module:** the coordinator (Claude, Opus) analyses the dependencies, writes the dossier and the spec skeleton, and briefs one porter agent (Sonnet) from a fixed template that points into the porting guide. The porter ports, fills the spec, writes the adapter and the oracle test, runs a mutation check without a limit on the number of changes, and reports. The coordinator reviews first and the author second; only the coordinator commits, only the author pushes. Functions that cannot be ported yet go to `mapping/deferred.toml`; findings go to DEVIATIONS (G), DECOMP_NOTES (D) and the TUs' open questions (Q). **In parallel:** several porters at once, each in its own git worktrees of both repositories with its own build directory, a limit on build jobs and a time limit on every command. Porters do not edit the shared registers (mapping, deferred register, type catalogue, DEVIATIONS, DECOMP_NOTES, the runner's module list and dependencies) but write fragments, which the coordinator applies one module at a time with the full gate. Porters do not change the runner and do not fuzz; a missing runner feature stops the porter at that function and is built by the coordinator. Start with two porters and measure. **Runner work found on the way:** block state globals (I10), scalar state by size and range, the served heap (I11), and store tracking in the instruction hook (I12), which made the oracle about twenty times faster (VERIFICATION.md §3). **Cost in the pilot** (porter only): about 17,000 tokens and 20 minutes of agent time per function, rising with the state a module touches | accepted |
| D-18 | 2026-11-05 | An immutable table from the ROM that code of every layer reads, such as the sine table of the angle helpers (core1/1E2B200: 2,048 values over a full period that sin() does not reproduce bit for bit) and the arcsine index next to it (1,792 bytes), is one documented global per table, set once at start-up from the user's ROM and never changed. Reading it before it is set is a panic. It is not passed through every call: the values are game data that never change, so a single read-only instance is the clean and the fast form (R-4.1, R-1.10, D-11). The loader (bt_rom) sets it at start-up; the oracle tests set it from the developer's build. Tables that change, or that only one module reads, stay fields of that module's state | accepted |
| D-19 | 2026-11-06 | The interface between `bt_input` and the platform: once per frame `bt_platform` reads the pads and passes `bt_input` a snapshot (per pad whether it answered, its buttons, its raw stick); the per-frame update of the controller takes it where the original reads the pads through libultra, and everything after the read (hold counters, edges, stick normalisation, the rumble decisions) stays in `bt_input` and is compared against the original, with stubs for the libultra calls. The rumble logic returns commands per channel (start, stop), which the platform carries out. The OS glue around the pads and the motors (threads, SI events, SI lock, `osCont*`, `__osMotorAccess`) is not ported; a glue function that game code calls keeps its name in `bt_input` and emits the matching command. `bt_input` stays free of hardware access (§2, §5, R-3.3) | accepted |
| D-20 | 2026-11-06 | The original heap is replaced, not ported: the allocator (`heap.c`), its search helpers and the movable-handle table give way to Rust ownership (`Box`, `Vec`, plain references or indices), as `core2/vector.c` gave way to `Vec<T>`; defragmentation was already dropped (§5). The callers' module docs give the equivalence. A heap query whose answer the game reads (free space, fragmentation, the out-of-memory eviction) gets a fixed answer, each listed in DEVIATIONS.md. The callers are verified with the runner's served heap (I11) | accepted |
| D-21 | 2026-11-06 | Anti-tamper and ROM versions: the only supported ROM is NTSC-U, the version the decomp builds (R-1.4); language versions may come later by other means. The check results the game uses are computed from that ROM with the original algorithms (D-11); where the checksummed code lies in the ROM is a code constant (layout knowledge, R-1.1, R-1.10). The checks no longer run during play, and their penalty effects are not ported, not even as dead code; each dropped check is listed in the module doc of its module and in DEVIATIONS.md §3 (§4.9, §5) | accepted |
| D-22 | 2026-11-08 | Differential fuzzing is a polish phase at the end of the project: once every wave is done, the coordinator runs a crossfuzz campaign per specification entry of every module, original against the port, and sorts every finding (a class accepted in DEVIATIONS, a runner artefact, or a port bug, which becomes an oracle case). The review of each module stays as it is (oracle test and mutation check); a single campaign during the waves only where a review needs it. Porters do not fuzz. Decided after a catch-up over every module ported by then (stage P, wave 1 packages 1 and 2), which found no port bug: two known traps, one new B-10 case (`vec3::dot`) and two faults of the tooling (VERIFICATION.md §8) | accepted |
| D-23 | 2026-11-09 | The asset caches: of the three levels (the slot table with refcounts of `core2/1EAED30.c`, the frame-aged cache with garbage collection and a memory budget of `core2/1EAF950.c`, the streaming loader of `core2/1EBE020.c` that inflates an asset over several frames with a code budget per call), what the game can see is ported: the refcounts, the ages, and the frames a streamed asset takes, because the game polls a stream once per frame. What D-20 already replaced is not: defragmentation, the collection under memory pressure and the budgets on free memory. Chosen over porting everything (defrag and GC included) and over a plain map that loads at once | accepted |
| D-24 | 2026-11-09 | Compression: one Rust inflate, `bt_rom::compression`, for the three decoders of the game (the core1 inflate and its boot copy, core2's streaming decoder, core2's hand-written loader), ported from the original and not taken from a crate, so that the checksums of the core1 inflate, its quirks on corrupt input and the steps of the streaming decoder stay; the copies are doc aliases. Its DEFLATE constant tables are derived from RFC 1951 in code (R-1.10b). Ported by the coordinator in stage 2.0, before the parsers, and verified against the original over every compressed asset of the developer's ROM (I9); the parsers get their inflated inputs from it | accepted |
| D-25 | 2026-11-10 | The display list of `bt_render` is a list of **typed commands** (author, 2026-11-10; designed by the first unit of wave 3b). **Representation:** `DisplayList` is a growable sequence of `Command`, an enum with one variant per command of `gbi.h` that the game writes (one per family where several macros differ in one field), with typed fields: modes and formats are enums, packed numbers are value types that do what the macro does to its argument (the float scaling of the scissor, the wrap to the field's width), and what a command points to is an `Address` that names the data (`Static`: initialised data of the build by name, R-1.10; `Segmented`: segment and offset; `Image`: a handle of the platform; `Frame`: a place in a per-frame buffer). A render function takes `&mut DisplayList` and appends; it never sees a cursor, an address or a word. **Encoding:** `bt_render::gfx::gbi` turns a command into the two words of F3DEX2, one function per command or family, documented against `gbi.h` and unit-tested per field; it is the only code that knows the bit layout, and it exists for the oracle (VERIFICATION §6), which compares the encoded list with the original's, addresses as what they refer to. The game never encodes: in phase 2 `bt_platform::gfx_backend` interprets the typed commands (D-13). **Where it lives:** in `bt_render::gfx` (`display_list`, `address`, `modes`, `combine`, `gbi`), because `bt_render` is the lowest crate that writes lists and the platform already depends on it for its traits (R-3.2), so the backend can read the type without a new crate; the files lie directly under `gfx/` because the tree check allows one level below a mapped module. **Why typed and not words:** the commands say what they do, so the port's render code reads as rendering and not as bit packing; an invalid combination does not compile; the backend matches on variants instead of decoding words; and the N64 specifics that survive (pipe syncs, the depth clear through the colour image) are visible variants that phase 2 can map or drop one by one. **Limits:** values the typed fields cannot hold (a mode word that is no constant of `gbi.h`) have no counterpart; the game passes none, and the specifications stay inside the typed domain. Static lists of the build are opaque names until phase 2 decides how the platform loads and interprets them (they are lists of words in the ROM). **Decisions left open:** whether the type should move to a small crate of its own if `bt_platform` is to be built without `bt_render`'s game-side code (it is not needed now: the platform links `bt_render` anyway); whether `DisplayList` gets a capacity that models the original's fixed arenas (R-4.11), which the unit that ports the arenas of `core1/1E31B40.c` decides (decided there: an optional capacity, `DisplayList::with_capacity`, and a panic when full; PORTING_GUIDE §6.2 "Fixed capacities") | accepted |
| D-26 | 2026-11-10 | `bt_render` and `bt_audio` reach the ROM through `bt_assets` (author, 2026-11-10). R-3.2 lets them use `bt_assets` and `bt_core`, not `bt_rom`, but the functions of `bt_assets` that may read the ROM (the asset caches, the wave cache of `bt_assets::sound`) take a `bt_rom::read::RomSource`. `bt_assets` re-exports the trait at its crate root (`bt_assets::RomSource`). The two crates take `rom: &impl RomSource` (`&dyn RomSource` where a struct holds it; a reference to a source is a source) and pass it on to the functions of `bt_assets`; they never read the ROM themselves. Chosen over an arrow `bt_audio → bt_rom` in R-3.2, because the re-export hands on only the reading interface, not the tables, the decompression or the DMA reads. It replaces the trait `WaveSource` of `bt_audio::engine` (wave 3, layer A), which the owner of the ROM implemented with `SoundBanks::wave`: the sound player and the sequence player now take the ROM and the frame counter that the wave cache needs, and call `SoundBanks::wave` themselves | accepted |
| D-27 | 2026-11-14 | The actor framework's form (stage F; the reasons and the oracle constraints are in the stage F decision record). (1) **Storage:** `Actors` holds `Option<Vec<Actor>>` in the original's order; removal is the original's unordered erase (`swap_remove`) with the fix-up of the moved actor's marker; `MarkerId`, the marker's slot, is the stable id, without generations (a stale id behaves as a stale marker pointer). (2) **Iteration:** loops use the original's reverse cursor (`ActorCursor`, an index the caller keeps) and look the actor up again after every call that can change the world; deletion stays deferred (flag and counter, swept later). (3) **World access:** each core module defines a world trait (accessors to the state it reads, and its up-calls into modules later in the order, documented with the original's name); its functions take `&mut W`; the game's concrete `World` implements every trait, and content (wave 5) takes `&mut World`; calls down the order go to the module directly. (4) **Kinds:** `ActorInfo<W>`, a `'static` descriptor of typed data and `Option<fn>` hooks; the actor holds a `KindRef` into the registry of `bt_game`; a hook the original calls without a NULL test panics on `None`. (5) **Components:** typed non-zero ids per pool, `Option<Id>` on the actor, pools as slot vectors with the original's capacity and free order. (6) **Messages:** `Message(i32)`; the reply is the return value; the reply registers stay state (`MessageReplies`). (7) **Markers:** the fixed pool of 200 with its allocation bitmap and running id. Verified with runner piece I19 (calls through function pointers as callback stubs) | accepted (author, 2026-11-14) |
