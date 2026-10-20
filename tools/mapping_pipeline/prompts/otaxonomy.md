# Target module tree for the overlay classification

The core segments (boot/core1/core2) are already mapped; the resulting module tree is in
/home/user/banjo-refactoring/docs/ARCHITECTURE.md (section 3 "Module tree" and section 4 "findings").
READ SECTIONS 3 AND 4 OF THAT FILE FIRST. Use those module paths. The core mapping per TU is in
/home/user/banjo-refactoring/mapping/core.toml (search it for the core2 TU an overlay calls into, to see which
module that core code went to — an overlay usually belongs next to the core system it extends).

For overlays, give the module path down to the LEAF (the Rust file the code would live in), e.g.
`bt_game::actors::enemies::bigfoot`, `bt_game::actors::player::states::flap`, `bt_game::subsystems::camera::modes::fly`.

## Rules for overlays

- Classify by ROLE first, then note the WORLD separately in the `world` field.
  - `bt_game::actors::npc::<name>`        friendly / talking characters, shopkeepers, quest givers
  - `bt_game::actors::enemies::<name>`    baddies
  - `bt_game::actors::bosses::<name>`     bosses (and their sub-parts: `bosses::<boss>::<part>`)
  - `bt_game::actors::transformations::<form>`  Humba Wumba transformations (player-side code for a form)
  - `bt_game::actors::player::states::<state>`  player states (bs* overlays) — one leaf per state
  - `bt_game::actors::player::<submodule>`      player subsystems (ba* overlays) using the existing player submodules
  - `bt_game::collectibles::<name>`       jiggies, notes, honeycombs, glowbos, cheato pages, eggs, tickets, items
  - `bt_game::interactables::<name>`      switches, doors, gates, platforms, lifts, warp pads, Mumbo/Wumba pads, chests, breakables
  - `bt_game::world::environments::<world>::<name>`  level-specific scenery, level controllers, map scripts, level-wide state
  - `bt_game::subsystems::minigame::<name>` minigames and their controllers
  - `bt_game::subsystems::camera::modes::<mode>`  camera modes (nc/ba/*, nc/*, pl/camera)
  - everything else: the fitting core module from ARCHITECTURE.md §3 (ui, dialog, cutscene, progress, effects, scene, …),
    or bt_render / bt_audio / bt_platform / bt_core where the code is engine-level.
- `world` is one of: spiral_mountain, isle_o_hags (incl. Jinjo Village, Wooded Hollow, Plateau, Pine Grove, Cliff Top,
  Wasteland, Quagmire, Heggy's), mayahem_temple, glitter_gulch_mine, witchyworld, jolly_rogers_lagoon, terrydactyland,
  grunty_industries, hailfire_peaks, cloud_cuckooland, cauldron_keep, multiplayer, cutscenes, global (used in several
  worlds / not world-bound). Use include/maps.h (map ids with world prefixes MT_, GGM_, WW_, JRL_, TDL_, GI_, HFP_,
  CCL_, CK_, IOH_, SM_, CS_) and the map ids the code checks to decide. Use "global" when the code is used in several worlds.
- If an actor is a generic, reusable kind (used in many worlds), put it under its role WITHOUT a world-specific path.
- A TU that only exists to provide entrypoints for a core2 system (a "Dll" style overlay) merges with that core2
  module: name the core2 TU(s) in merge_with.
- Not ported: `none::matching_artifact`, `none::replaced_by_std`, and code that is only N64 plumbing.
