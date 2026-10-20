#!/usr/bin/env python3
"""Normalise overlay classification results -> final/overlays.json.

Usage: ovl_refine.py <scratch_dir>
"""
import glob
import json
import re
import sys
from collections import defaultdict

S = sys.argv[1]
res = []
for p in sorted(glob.glob(S + "/oresults/batch_*.json")):
    res += json.load(open(p))

WORLDS = {"spiral_mountain", "isle_o_hags", "mayahem_temple", "glitter_gulch_mine", "witchyworld",
          "jolly_rogers_lagoon", "terrydactyland", "grunty_industries", "hailfire_peaks",
          "cloud_cuckooland", "cauldron_keep", "multiplayer", "cutscenes"}
FLAT_ROLES = ["bt_game::actors::npc::", "bt_game::actors::enemies::", "bt_game::actors::bosses::",
              "bt_game::collectibles::", "bt_game::interactables::", "bt_game::subsystems::minigame::"]

# (regex, replacement) applied in order to every module path
RULES = [
    # D-8: every alternative player form is a transformation, incl. Mumbo
    (r"^bt_game::actors::transformations::sub(::|$)", r"bt_game::actors::transformations::submarine\1"),
    (r"^bt_game::actors::transformations::washer(::|$)", r"bt_game::actors::transformations::washing_machine\1"),
    (r"^bt_game::actors::player::states::mumbo(::|$)", r"bt_game::actors::transformations::mumbo::states\1"),
    # D-10: shared baddie AI lives in enemies::ai
    (r"^bt_game::actors::enemies::coaster::params$", "bt_game::actors::enemies::ai::walker::params"),
    (r"^bt_game::actors::enemies::coaster$", "bt_game::actors::enemies::ai::walker"),
    # Q-5: map mesh effects
    (r"^bt_game::world::scene::mesh_effects::", "bt_game::world::mesh_fx::"),
    # duplicate leaves
    (r"^bt_game::interactables::train_station_doors?(::|$)", r"bt_game::interactables::station_doors\1"),
    (r"^bt_game::interactables::world_entrances(::|$)", r"bt_game::interactables::world_entry_doors\1"),
    (r"^bt_game::interactables::crazy_castle_shock_pad_switch(::|$)", r"bt_game::interactables::shock_pad_switch\1"),
]


def normalise(m):
    for pat, rep in RULES:
        m = re.sub(pat, rep, m)
    # D-9: world-bound actors stay flat under their role; the world is a field
    for role in FLAT_ROLES:
        if m.startswith(role):
            rest = m[len(role):].split("::")
            if len(rest) > 1 and rest[0] in WORLDS:
                m = role + "::".join(rest[1:])
    return m


# corrections found by later batches
WORLD_FIX = {"overlays/bs/tnt.c": "glitter_gulch_mine", "overlays/bs/tntswim.c": "glitter_gulch_mine"}
for r in res:
    if r["tu"] in WORLD_FIX:
        r["world"] = WORLD_FIX[r["tu"]]
        # the Detonator is the Glitter Gulch Mine transformation (found by batch 23)
        for key in ("summary", "evidence", "rust_notes"):
            r[key] = r.get(key, "").replace("Grunty Industries", "Glitter Gulch Mine")

changed = 0
for r in res:
    for t in r["targets"]:
        new = normalise(t["module"])
        if new != t["module"]:
            changed += 1
            t["module"] = new
print("normalised targets:", changed)

# collisions after flattening: same leaf used by TUs of different worlds is fine (shared kind),
# but report it so the doc can mention it
leaf_worlds = defaultdict(set)
for r in res:
    for t in r["targets"]:
        leaf_worlds[t["module"]].add(r.get("world", ""))
multi = {m: w for m, w in leaf_worlds.items() if len(w - {"global"}) > 1}
print("leaves spanning several worlds:", len(multi))
json.dump({r["tu"]: r for r in res}, open(S + "/final/overlays.json", "w"), indent=1)
print("TUs:", len(res))
