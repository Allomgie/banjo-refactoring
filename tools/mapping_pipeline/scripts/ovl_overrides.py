#!/usr/bin/env python3
"""Facts confirmed by the author, applied on top of final/overlays_reviewed.json."""
import json, sys
S = sys.argv[1]
p = S + '/final/overlays_reviewed.json'
o = json.load(open(p))
r = o['overlays/ch/evilspirit.c']
r['summary'] = ("The evil spirit of Bottles the mole, player 2's avatar in \"Bottles' Revenge\" (game mode 1), "
                "a two-player mode that was cut from the released game and can only be enabled through cheat "
                "devices or hacks. su/autobaddies spawns it on every map in that mode; it takes over enemies near "
                "player 1 by setting their joystick bit (actor+0x64 bit 0x20, controller 1) and sending message 1 "
                "(take over) / 2 (release), with a radar of nearby enemies.")
r['confidence'] = 'high'
r['world'] = 'global'
for t in r['targets']:
    t['module'] = 'bt_game::session::bottles_revenge'
r['open_questions'] = ("Mode confirmed by the author as the cut \"Bottles' Revenge\" feature. Still open: that the spirit "
                       "is actor 0x153 (rests on the flag 0x6A7 handshake), and how the port exposes the mode (Q-15).")
r['merge_with'] = sorted(set(r.get('merge_with', [])) | {'overlays/su/autobaddies.c'})
json.dump(o, open(p, 'w'), indent=1)
print('ok')
