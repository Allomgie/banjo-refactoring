# Draft target taxonomy for the Rust port of Banjo-Tooie (classification aid)

This is a DRAFT. Use these module paths when they fit. If none fits, propose a new
submodule under the most fitting crate (and say so in `new_module_reason`).
Module paths use `crate::module::submodule` syntax. Crate names carry a `bt_` prefix
(never plain `core`, which collides with Rust's built-in `core`).

## bt_core — engine-agnostic foundations (no game knowledge, no N64 knowledge)
- bt_core::memory        heap/allocator, defrag, pools, free lists (in Rust: mostly replaced by Vec/Box/arenas)
- bt_core::math          vectors, matrices, angles/yaw, trig tables, interpolation, splines (pure math), random
- bt_core::collections   generic arrays/lists/queues/ring buffers/vlas/bitsets written by Rare
- bt_core::util          memcpy/memset-like helpers, string formatting, crc/hash (non-ROM), bit tricks
- bt_core::time          frame timers, delta time, countdowns (generic)

## bt_rom — everything tied to the user's ROM (copyright boundary: no assets in the repo)
- bt_rom::verify         ROM identification, checksums, CIC/anti-tamper CRC checks
- bt_rom::read           raw ROM/PI/DMA reads
- bt_rom::compression    rarezip / inflate decompression
- bt_rom::tables         ROM asset tables, overlay table, file/index lookup

## bt_assets — decoding and caching of asset formats (data read from bt_rom)
- bt_assets::cache       asset manager: load/refcount/free assets by id
- bt_assets::model       model (display list, vertex) format parsing
- bt_assets::anim        animation file formats, bone/keyframe data
- bt_assets::texture     textures, sprites, palettes, fonts (format side)
- bt_assets::text        dialog/string tables, language data
- bt_assets::level       level setup/map files, object placement data
- bt_assets::sound       sound bank / sequence data formats

## bt_render — game-side rendering (builds draw lists; no GPU API knowledge)
- bt_render::gfx         display list building helpers, render state, scissor/viewport, framebuffer
- bt_render::model       drawing models, skeleton/bone matrices, mesh deformation
- bt_render::sprite      2D sprites, billboards, HUD element drawing, font/text drawing
- bt_render::effects     particles, fog, lighting, screen effects, transitions/fades (visual side)
- bt_render::camera      projection/view matrices (math of the view, not camera behaviour)

## bt_audio — game-side audio
- bt_audio::sfx          sound effect playback, positional sounds, sfx sources
- bt_audio::music        music/sequence control, jingles, volume/fades
- bt_audio::voice        character voice/gibberish playback

## bt_input — controller abstraction
- bt_input::controller   polling, buttons, stick, rumble pak
- bt_input::mapping      button remapping / input buffering (game-agnostic)

## bt_platform — replaces the N64 hardware/OS (libultra) layer
- bt_platform::os        threads, message queues, scheduler, boot, main loop entry
- bt_platform::gfx_backend   RSP/RDP microcode emulation / GBI interpretation, VI/video
- bt_platform::audio_backend audio synthesis output
- bt_platform::storage   EEPROM/flash/controller-pak backends
- bt_platform::overlay   overlay loading/relocation (in Rust: replaced by static linking + registry)
- bt_platform::debug     crash screen, debug printing, profiling

## bt_game — the game itself
- bt_game::actors::framework       actor/object system (spawn, update, despawn, actor tables, markers, props)
- bt_game::actors::player          Banjo/Kazooie/Mumbo... core player: state machine, movement, physics, abilities
- bt_game::actors::transformations Humba Wumba transformations
- bt_game::actors::npc             friendly characters
- bt_game::actors::enemies         enemies
- bt_game::actors::bosses          bosses
- bt_game::collectibles            jiggies, notes, eggs, honeycombs, glowbos, cheato pages, items in general
- bt_game::interactables           switches, doors, platforms, warp pads, Mumbo pads, chests ...
- bt_game::subsystems::*           cross-cutting gameplay systems; use a named submodule, e.g.
    subsystems::collision     (game collision queries, hitboxes)
    subsystems::physics       (game physics shared by actors)
    subsystems::camera        (camera *behaviour*: follow, modes, cutscene cameras)
    subsystems::dialog        (text box logic, conversations)
    subsystems::cutscene      (cutscene scripting/sequencing)
    subsystems::progress      (game flags, save data contents, progression)
    subsystems::minigame      (minigames, multiplayer scoring)
    subsystems::ui            (pause menu, HUD logic, menus, file select)
    subsystems::effects       (gameplay-side effect spawning, as opposed to render::effects)
- bt_game::world::manager       map loading, map switching, global level state
- bt_game::world::scene         scene graph, rooms/sections, visibility, environment rendering setup per map
- bt_game::world::spatial       spatial queries: collision geometry of the map, cubes/voxels, floor/wall tests
- bt_game::world::transit       warps, exits, entrances, transitions between maps
- bt_game::world::environments  per-level specifics (Mayahem Temple, Glitter Gulch Mine, ...)
- bt_game::session              top-level game loop/state machine (title, file select, in-game, pause, game over)

## Not ported (keep as a recorded fact, but no Rust target)
- `none::matching_artifact`   code that only exists for byte-matching (padding, permuter probes, dead stubs)
- `none::replaced_by_std`     functionality fully covered by the Rust standard library
