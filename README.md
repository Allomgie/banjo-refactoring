# Banjo-Tooie: Rust refactoring

An experimental refactoring of Banjo-Tooie's C decompilation into Rust: not
a line-by-line transliteration, but a restructuring into a clean, idiomatic
architecture that still behaves exactly like the original. Its aim is to
document the original code in a readable form, verified function by
function against the original.

## Status: work in progress

**This is an experiment, and it is not finished.** It is not meant as a
playable port, and it may never become one. The refactoring is written
wave by wave, from the bottom up
([R-8.1](docs/RULES.md#8-way-of-working)):

- **Waves 1 to 3, done:** the foundations: `bt_core`, `bt_rom`, `bt_input`,
  `bt_assets`, `bt_audio` and `bt_render`.
- **Wave 4, in progress:** the game core (`bt_game_core`).
  - Done: the actor framework (4a), and the world and subsystem core (4b).
  - Being ported now: the player's core (4c).
  - Next: the leaves of the core (4d).
- **Wave 5:** the game's content. It is partly planned
  ([`docs/plans/`](docs/plans/README.md)).
- **Last:** wave 6, the session, and the platform layer `bt_platform`.

Every function is tested against the original in the MIPS runner as it is
ported. A review phase follows at the end. In it, the whole port is
reviewed, polished and fuzzed against the original
([D-22](docs/ARCHITECTURE.md#decision-log)) until it meets the project's
quality standards. Until then, code, plans and documents can change at any
time.

This is a personal project. Issues and pull requests are not accepted at
this point.

The decompilation this project is based on,
[`Allomgie/banjo-tooie`](https://github.com/Allomgie/banjo-tooie), is complete:
every function of `boot`, `core1`, `core2` and the overlays is matching C.
All of its TUs are mapped onto the Rust architecture, pinned to the final
decomp commit.

## Like the decompilation, this needs your ROM

This repository contains no game data and never will. The finished program
needs your own copy of Banjo-Tooie (NTSC-U) and reads all assets from it. See
[R-1 in the rules](docs/RULES.md#1-legal-boundary-the-rom).

## Documents

| Document | Contents |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Crates and modules of the port, what goes where and why, dependency rules, decision log |
| [`docs/RULES.md`](docs/RULES.md) | Rules for the port (legal boundary, architecture, Rust code, naming, verification), with IDs so they can be cited |
| [`docs/VERIFICATION.md`](docs/VERIFICATION.md) | How the port is verified: the C as blueprint, the IDO-built original as oracle in a MIPS runner, verification kinds, equivalence boundaries, traces |
| [`docs/PORTING_GUIDE.md`](docs/PORTING_GUIDE.md) | Draft work instructions for porting one Rust module, for people and AI agents: unit of work, patterns per module family, translation pitfalls, findings report, open points |
| [`docs/PORTING_GUIDE_LOCAL_MODELS.md`](docs/PORTING_GUIDE_LOCAL_MODELS.md) | Optional variant, under evaluation: an open-weight model run locally writes the first port of each function in a loop with the compiler, clippy and the oracle; server settings, prompt, feedback, known weaknesses |
| [`docs/DECOMP_NOTES.md`](docs/DECOMP_NOTES.md) | Places where the decompiled C matches but misleads (names, types, struct views), collected for the decomp author |
| [`docs/DEVIATIONS.md`](docs/DEVIATIONS.md) | Every intended difference from the original: bugs reproduced or fixed as options, cut content, ROM-dependent values |
| [`docs/ROM_CONTENT_EXCEPTIONS.md`](docs/ROM_CONTENT_EXCEPTIONS.md) | Register of the few initialised values written as code because they follow from a public standard (R-1.10a), each approved by the author |
| [`docs/TU_MAP.md`](docs/TU_MAP.md) | Every TU of `boot`, `core1` and `core2` and the Rust module it goes to (generated) |
| [`docs/TU_MAP_OVERLAYS.md`](docs/TU_MAP_OVERLAYS.md) | The same for the 851 overlay TUs, by module and by world, with one page per overlay group (generated) |
| [`mapping/core.toml`](mapping/core.toml), [`mapping/overlays.toml`](mapping/overlays.toml) | The mappings as data: the source for the TU maps |
| [`mapping/types.toml`](mapping/types.toml) | The type catalogue: the original's data types, their fields and local views, and the Rust types they become (R-5.4). Every header type has an entry; field meanings are added family by family |
| [`mapping/types_local.toml`](mapping/types_local.toml) | Generated: every struct, union and enum definition of the decomp with its class (canonical, view, per-actor data, shared layout, private, …), module and the basis of the classification |
| [`verification/specs/`](verification/specs) | Harness specifications: per ported module part, the state, inputs, ranges and special values the tests against the original use (VERIFICATION §4) |
| [`reports/porting/`](reports/porting) | One findings report per ported module (porting guide §9) |

Regenerate `TU_MAP.md` after editing the mapping:

```sh
python3 tools/gen_tu_map.py          # write the TU maps in docs/
python3 tools/gen_tu_map.py --check  # fail if one is out of date
```

Check the mapping itself:

```sh
python3 tools/check_mapping.py coverage             # every function in exactly one target
python3 tools/check_mapping.py decomp <checkout>    # TUs and functions against a decomp checkout
python3 tools/check_mapping.py diff <rev>           # every field that changed since a git revision
python3 tools/check_mapping.py tree                 # the Rust module files against the mapping
python3 tools/check_mapping.py deferred             # functions left for later, and which are ready (--wave n: fail while one is open)
python3 tools/lint_port.py                          # rules the compiler does not check (R-1.1, R-4.2, R-4.5a, R-5.1, ...)
```

Before porting a module, write its dossier outside this repository (it quotes
the decomp):

```sh
python3 tools/dossier.py <module> <checkout> <out dir>  # mapping entries, functions, callers, globals, types
python3 tools/spec_skeleton.py <module> <checkout> --adapter <file>  # skeleton of the spec and the adapter
python3 tools/spec_skeleton.py --check <spec>           # fail while a TODO is left
```

Type catalogue, from a decomp checkout outside this repository:

```sh
python3 tools/types_classify.py <checkout>          # write mapping/types_local.toml, validate types.toml
python3 tools/types_classify.py <checkout> --check  # fail if out of date or incomplete
```

(Python 3.11 or newer, no dependencies.) `tools/extract_facts.py` produces the
per-TU fact sheets (functions, cross-TU calls, callers) from a decomp checkout
that the mapping was built from.

## How the project is made

The project is developed by Allomgie with the help of Claude, an AI model by
Anthropic, which works on the whole project: planning, mapping, tooling and
code. Besides Claude, open-weight models run locally may write first ports
of functions, following
[`docs/PORTING_GUIDE_LOCAL_MODELS.md`](docs/PORTING_GUIDE_LOCAL_MODELS.md)
(optional, still being evaluated). AI-assisted work goes through the same
tests and the same review as any other. Every commit has one author, the
person responsible for it ([R-8.2](docs/RULES.md#8-way-of-working)).

## Building and testing

```sh
cargo test                      # all crates; needs neither a ROM nor the decomp
cargo clippy --all-targets
cargo fmt --check
```

The tests against the original run in a separate repository, the MIPS runner
(`mips-runner`, next to this one; [D-16](docs/ARCHITECTURE.md#decision-log)).
It loads your local matching build of the decompilation and compares the
original functions with the Rust ones, as the specifications in
`verification/specs/` describe.

## Crates

| Crate | Role |
|---|---|
| `bt_core` | Foundations without game or hardware knowledge: maths, collections, utilities |
| `bt_rom` | ROM verification, reading, decompression, ROM tables: the copyright boundary |
| `bt_assets` | Decoding and in-memory caching of the game's asset formats |
| `bt_render` | Game-side rendering: builds draw lists, knows no GPU API |
| `bt_audio` | Game-side audio: sound effects, music, voices |
| `bt_input` | Controller abstraction |
| `bt_platform` | Replaces the N64 hardware and libultra: window, GPU, audio output, save storage |
| `bt_game_core` | The game's engine: actor framework, player, transformations, subsystems, world infrastructure |
| `bt_game_content` | The game's content: NPCs, enemies, bosses, collectibles, interactables, levels, minigames |
| `bt_game` | Top level: game loop, game modes, registry of all actor kinds |
| `bt_modding` | Later, not created yet: extension points for mods |

Details and the module tree are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
