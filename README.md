# Banjo-Tooie: Rust refactoring

A planned port of Banjo-Tooie from its C decompilation to Rust: not a
line-by-line transliteration, but a restructuring into a clean, idiomatic
architecture that still behaves exactly like the original.

**Status: planning.** There is no Rust code yet. The decompilation this
project is based on,
[`Allomgie/banjo-tooie`](https://github.com/Allomgie/banjo-tooie), is still
in its byte-matching phase: `boot`, `core1` and `core2` are fully decompiled,
and the overlays follow.

## Like the decompilation, this needs your ROM

This repository contains no game data and never will. The finished program
needs your own copy of Banjo-Tooie (NTSC-U) and reads all assets from it. See
[R-1 in the rules](docs/RULES.md#1-legal-boundary-the-rom).

## Documents

| Document | Contents |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Crates and modules of the port, what goes where and why, dependency rules, decision log |
| [`docs/RULES.md`](docs/RULES.md) | Rules for the port (legal boundary, architecture, Rust code, naming, verification), with IDs so they can be cited |
| [`docs/TU_MAP.md`](docs/TU_MAP.md) | Every original translation unit and the Rust module it goes to (generated) |
| [`mapping/core.toml`](mapping/core.toml) | The mapping as data: the source for `TU_MAP.md` |

Regenerate `TU_MAP.md` after editing the mapping:

```sh
python3 tools/gen_tu_map.py          # write docs/TU_MAP.md
python3 tools/gen_tu_map.py --check  # fail if it is out of date
```

(Python 3.11 or newer, no dependencies.) `tools/extract_facts.py` produces the
per-TU fact sheets (functions, cross-TU calls, callers) from a decomp checkout
that the mapping was built from.

## Planned crates

| Crate | Role |
|---|---|
| `bt_core` | Foundations without game or hardware knowledge: maths, collections, utilities |
| `bt_rom` | ROM verification, reading, decompression, ROM tables: the copyright boundary |
| `bt_assets` | Decoding and caching of the game's asset formats |
| `bt_render` | Game-side rendering: builds draw lists, knows no GPU API |
| `bt_audio` | Game-side audio: sound effects, music, voices |
| `bt_input` | Controller abstraction |
| `bt_platform` | Replaces the N64 hardware and libultra: window, GPU, audio output, save storage |
| `bt_game` | The game: actors, collectibles, interactables, subsystems, world and levels |
| `bt_modding` | Later: extension points for mods |

Details and the module tree are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
