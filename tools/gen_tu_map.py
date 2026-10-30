#!/usr/bin/env python3
"""Generate the TU maps in docs/ from the mappings in mapping/.

    mapping/core.toml      -> docs/TU_MAP.md            (boot, core1, core2)
    mapping/overlays.toml  -> docs/TU_MAP_OVERLAYS.md   (overlays)
                              + docs/tu_map/tu_map_overlays_<group>.md

Usage: python3 tools/gen_tu_map.py [--check]

--check exits with status 1 if a generated file is out of date instead of writing it.
"""
import sys
import tomllib
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAPS = [
    (ROOT / "mapping" / "core.toml", ROOT / "docs" / "TU_MAP.md", "TU map"),
    (ROOT / "mapping" / "overlays.toml", ROOT / "docs" / "TU_MAP_OVERLAYS.md", "TU map: overlays"),
]
DECOMP_BLOB = "https://github.com/Allomgie/banjo-tooie/blob/{commit}/src/{path}"
CRATE_ORDER = ["bt_core", "bt_rom", "bt_assets", "bt_render", "bt_audio",
               "bt_input", "bt_platform", "bt_game", "none"]
VERIFY_KINDS = ["pure", "snapshot", "trace", "command_list", "manual", "none"]
# The game is split into three crates (docs/ARCHITECTURE.md §3, D-14, D-15). Module paths
# stay bt_game::…; the crate follows from the path.
GAME_CRATES = ["bt_game_core", "bt_game_content", "bt_game"]
CONTENT_PREFIXES = ("actors::npc", "actors::enemies", "actors::bosses", "actors::hazards",
                    "collectibles", "interactables", "world::environments", "world::props",
                    "subsystems::minigame")
CORE_EXCEPTIONS = ("collectibles", "subsystems::minigame")          # the family roots themselves
CORE_SHELLS = ("subsystems::minigame::sub_game", "subsystems::minigame::scoreboard")


def under(path, prefix):
    return path == prefix or path.startswith(prefix + "::")


def crate_of(module):
    """The crate a module belongs to (D-14, D-15)."""
    if not module.startswith("bt_game::"):
        return module.split("::")[0]
    rest = module[len("bt_game::"):]
    if under(rest, "session"):
        return "bt_game"
    if rest in CORE_EXCEPTIONS or any(under(rest, s) for s in CORE_SHELLS):
        return "bt_game_core"
    if any(under(rest, p) for p in CONTENT_PREFIXES):
        return "bt_game_content"
    return "bt_game_core"


def crate_summary(tus):
    """TU parts and functions per crate."""
    parts, funcs = Counter(), Counter()
    for tu in tus:
        for t in tu["target"]:
            crate = crate_of(t["module"])
            parts[crate] += 1
            funcs[crate] += tu["functions"] if t["functions"] == "all" else len(t["functions"])
    order = [c for c in CRATE_ORDER if c != "bt_game"]
    order[order.index("bt_platform") + 1:order.index("bt_platform") + 1] = GAME_CRATES
    crates = [c for c in order if c in parts] + sorted(c for c in parts if c not in order)
    lines = ["## By crate", "",
             "Which crate each TU part goes to; for the game, the crate follows from the "
             "module path (docs/ARCHITECTURE.md §3). A TU split across crates counts in each.", "",
             "| Crate | TU parts | Functions |", "|---|---:|---:|"]
    lines += [f"| `{c}` | {parts[c]} | {funcs[c]} |" for c in crates]
    lines.append("")
    return lines


def esc(text):
    return " ".join(str(text).split()).replace("|", "\\|")


def crate_key(module):
    crate = module.split("::")[0]
    rank = CRATE_ORDER.index(crate) if crate in CRATE_ORDER else len(CRATE_ORDER)
    return (rank, module)


def group_of(module, depth):
    """Section a module is listed under: the module itself, or its first `depth` segments."""
    if not depth:
        return module
    parts = module.split("::")
    return "::".join(parts[:depth + 1 if parts[0] == "bt_game" else depth])


def tu_link(tu, commit):
    return f"[`{tu['path']}`]({DECOMP_BLOB.format(commit=commit, path=tu['path'])})"


def suggested_kind(module):
    """The automatic verification kind for a target module (docs/VERIFICATION.md §5)."""
    if module == "bt_core::math" or module.startswith("bt_core::math::"):
        return "pure"
    if module == "bt_render" or module.startswith("bt_render::"):
        return "command_list"
    if module.split("::")[0] == "none":
        return "none"
    return "snapshot"


def verify_cell(tu):
    kind = tu.get("verification", "—")
    if tu.get("verification_source") == "auto":
        kind += " (auto)"
    overrides = len(tu.get("verify_override", []))
    return kind + (f", {overrides} overrides" if overrides else "")


def verification_summary(tus):
    """TUs per verification kind, and the TUs whose targets suggest different kinds."""
    total, auto = Counter(), Counter()
    for tu in tus:
        kind = tu.get("verification", "—")
        total[kind] += 1
        auto[kind] += tu.get("verification_source") == "auto"
    kinds = [k for k in VERIFY_KINDS if k in total] + sorted(k for k in total if k not in VERIFY_KINDS)
    lines = ["## Verification kinds", "",
             "How each TU is to be verified (docs/VERIFICATION.md §5). `auto` kinds were "
             "suggested from the target modules and must be confirmed before a TU becomes "
             "`in_progress` (R-6.5).", "",
             "| Kind | TUs | of these auto |", "|---|---:|---:|"]
    lines += [f"| `{k}` | {total[k]} | {auto[k]} |" for k in kinds]
    lines.append("")
    mixed = [tu for tu in tus
             if len({suggested_kind(t["module"]) for t in tu["target"]}) > 1
             and not tu.get("verify_override")]
    if mixed:
        lines += [f"{len(mixed)} TUs have targets that suggest different kinds; their smaller "
                  "parts need overrides when the kind is confirmed: "
                  + ", ".join(f"`{t['path']}`" for t in mixed) + ".", ""]
    return lines


def render(data, source, title, out):
    meta = data["meta"]
    commit = meta["decomp_commit"]
    tus = data.get("tu", [])
    non_c = data.get("non_c", [])
    depth = meta.get("group_depth", 0)
    has_world = any("world" in tu for tu in tus)

    by_group = defaultdict(list)
    modules = set()
    for tu in tus:
        for target in tu["target"]:
            by_group[group_of(target["module"], depth)].append((tu, target))
            modules.add(target["module"])

    lines = [
        f"# {title}",
        "",
        f"<!-- Generated by tools/gen_tu_map.py from {source}. Do not edit by hand. -->",
        "",
        f"Decomp commit: [`{commit[:10]}`](https://github.com/Allomgie/banjo-tooie/tree/{commit}) · "
        f"scope: {meta['scope']} · {len(tus)} C TUs, "
        f"{sum(t['functions'] for t in tus)} functions, {len(modules)} target modules.",
        "",
    ]
    if "source_note" in meta:
        lines += [meta["source_note"], ""]
    lines += [
        "Confidence: **high** = clear from code and callers, **medium** = likely, "
        "**low** = best guess, needs a closer look before porting.",
        "",
    ]

    lines += crate_summary(tus)
    lines += verification_summary(tus)

    if has_world:
        worlds = Counter(tu["world"] for tu in tus)
        lines += ["## By world", "", "| World | TUs |", "|---|---:|"]
        lines += [f"| `{w}` | {n} |" for w, n in worlds.most_common()]
        lines.append("")

    lines += ["## By target module", ""]
    for group in sorted(by_group, key=crate_key):
        entries = by_group[group]
        if depth:
            head = "| TU | Module | Functions | World | What | Conf. |" if has_world else \
                   "| TU | Module | Functions | What | Conf. |"
        else:
            head = "| TU | Name | Functions | What | Conf. |"
        lines += [f"### `{group}`", "", head, "|" + "---|" * (head.count("|") - 1)]
        for tu, target in sorted(entries, key=lambda e: (e[1]["module"], e[0]["path"])):
            funcs = target["functions"]
            fdesc = "all" if funcs == "all" else f"{len(funcs)} of {tu['functions']}"
            first = f"`{target['module'][len(group):].lstrip(':') or '(root)'}`" if depth else f"`{tu['name']}`"
            world = f" {tu['world']} |" if depth and has_world else ""
            # The large overlay map links each TU only once, in "By TU", to stay small enough to render.
            ref = f"`{tu['path']}`" if depth else tu_link(tu, commit)
            lines.append(f"| {ref} | {first} | {fdesc} |{world} "
                         f"{esc(target['what'])} | {tu['confidence']} |")
        lines.append("")

    extra = []
    if meta.get("split_by_group"):
        # One "By TU" file per overlay group keeps every page small enough to render on GitHub.
        groups = defaultdict(list)
        for tu in tus:
            groups[tu["group"]].append(tu)
        lines += ["## By TU", "", "One page per overlay group:", ""]
        for g in sorted(groups, key=lambda g: -len(groups[g])):
            page = out.parent / "tu_map" / f"{out.stem.lower()}_{g}.md"
            lines.append(f"- [`{g}`]({page.relative_to(out.parent).as_posix()}) ({len(groups[g])} TUs)")
            body = [f"# {title}: `{g}`", "",
                    f"<!-- Generated by tools/gen_tu_map.py from {source}. Do not edit by hand. -->", "",
                    f"Back to [{out.name}](../{out.name})."
                    , ""] + by_tu_table(groups[g], commit, has_world) + asm_review_table(groups[g])
            extra.append((page, "\n".join(body)))
        lines.append("")
    else:
        lines += ["## By TU", ""] + by_tu_table(tus, commit, has_world)

    if non_c:
        lines += ["## Units without C source", "",
                  "Hand-written assembly, libultra, RSP microcode and raw data.", "",
                  "| Unit | Kind | Segment | Target | Note |", "|---|---|---|---|---|"]
        for unit in non_c:
            lines.append(f"| `{unit['unit']}` | {unit['kind']} | {unit['segment']} | "
                         f"`{unit['module']}` | {esc(unit['note'])} |")
        lines.append("")

    split = [t for t in tus if len(t["target"]) > 1]
    lines += ["## Split TUs", "",
              f"{len(split)} TUs mix concerns and are split across modules: "
              + ", ".join(f"`{t['path']}`" for t in split) + ".", ""]
    return [(out, "\n".join(lines))] + extra


def asm_review_table(tus):
    rows = [(tu, a) for tu in tus for a in tu.get("asm_review", [])]
    if not rows:
        return []
    lines = ["## Functions reviewed from assembly", "",
             "These functions had no C yet; they were placed from their assembly and the partial C attempts.", "",
             "| Function | TU | What | Module | Conf. | Porting note |", "|---|---|---|---|---|---|"]
    for tu, a in rows:
        lines.append(f"| `{a['function']}` | `{tu['path']}` | {esc(a['what'])} | `{a['module']}` | "
                     f"{a['confidence']} | {esc(a['porting_note'])} |")
    lines.append("")
    return lines


def by_tu_table(tus, commit, has_world):
    cols = "| TU | Lines | Name | " + ("World | " if has_world else "") + \
        "Summary | Targets | Merge with | " + ("Asm only | " if has_world else "") + "Verify | Conf. |"
    rule = "|" + "---|" * (cols.count("|") - 1)
    lines = [cols, rule.replace("|---|---|", "|---|---:|", 1)]
    for tu in tus:
        targets = "<br>".join(f"`{t['module']}`" for t in tu["target"])
        merges = ", ".join(f"`{m}`" for m in tu.get("merge_with", []))
        world = f" {tu['world']} |" if has_world else ""
        asm = f" {len(tu.get('asm_only', []))} |" if has_world else ""
        lines.append(f"| {tu_link(tu, commit)} | {tu['lines']} | `{tu['name']}` |{world} "
                     f"{esc(tu['summary'])} | {targets} | {merges} |{asm} {verify_cell(tu)} | "
                     f"{tu['confidence']} |")
    lines.append("")
    return lines


def main():
    stale = False
    for mapping, out, title in MAPS:
        if not mapping.exists():
            continue
        data = tomllib.loads(mapping.read_text(encoding="utf-8"))
        for path, text in render(data, mapping.relative_to(ROOT).as_posix(), title, out):
            if "--check" in sys.argv:
                if not path.exists() or path.read_text(encoding="utf-8") != text:
                    print(f"{path.relative_to(ROOT)} is out of date; run tools/gen_tu_map.py")
                    stale = True
                continue
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            print(f"wrote {path.relative_to(ROOT)}")
    if stale:
        sys.exit(1)


if __name__ == "__main__":
    main()
