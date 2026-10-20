#!/usr/bin/env python3
"""Second round of core corrections, from the asm-only review of the overlays. Run once."""
import json, sys
S = sys.argv[1]
p = S + '/final/all.json'
res = json.load(open(p))
r = res['core2/1EAEB40.c']
assert len(r['targets']) == 1, 'already applied'
dialog = ['func_800D5250', 'func_800D5270', 'func_800D527C', 'func_800D5298',
          'func_800D52A4', 'func_800D52B0', 'func_800D52CC', 'func_800D52F4']
rest = ['func_800D5300', 'func_800D530C', 'func_800D5318', 'func_800D5424', 'func_800D542C']
r['targets'] = [
    {'module': 'bt_game::subsystems::dialog', 'functions': dialog,
     'what': 'current dialog speaker and facial expression (D_8012B430/D_8012B432): set by gc/zoombox, '
             'cleared every frame by 1EC3810, read by su/expressmorph and su/expressjoint'},
    {'module': 'bt_game::world::triggers', 'functions': rest, 'what': r['targets'][0]['what']},
]
r['evidence'] += (' Overlay asm review: the D_8012B430/D_8012B432 accessors are the dialog speaker/expression '
                  'state, written by gc/zoombox func_808009E4 and read by the expression components.')
json.dump(res, open(p, 'w'), indent=1)
print('ok')
