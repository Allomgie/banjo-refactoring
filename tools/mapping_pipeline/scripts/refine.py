#!/usr/bin/env python3
"""Apply consolidation decisions to the agent results -> final/all.json"""
import json, glob, sys
S = sys.argv[1]
res = {}
for p in sorted(glob.glob(S + '/results/batch_*.json')):
    for r in json.load(open(p)):
        res[r['tu']] = r

P = 'bt_game::actors::player::'
R = 'bt_render::'
# (tu, target index or None for all targets) -> module
by_target = {
  # player submodules
  'core2/1ECD170.c': P+'lifecycle', ('core2/1E72180.c',0): P+'lifecycle', 'core2/1E78170.c': P+'lifecycle',
  ('core2/baphysics.c',0): P+'lifecycle', ('core2/1E7BFA0.c',1): P+'lifecycle', 'core2/baflag.c': P+'lifecycle',
  ('core2/1E72180.c',1): 'bt_game::world::spatial',
  ('core2/1ECE0B0.c',1): P+'api', 'core2/1E691A0.c': P+'api',
  'core2/1E72EA0.c': P+'state_machine', 'core2/1E76360.c': P+'state_machine', ('core2/1E77A20.c',1): P+'state_machine',
  'core2/1E76500.c': P+'state_machine', ('core2/1ECE0B0.c',2): P+'state_machine', ('core2/1E78BF0.c',0): P+'state_machine',
  ('core2/1E6B700.c',0): P+'state_machine', ('core2/1E6B700.c',1): P+'state_machine', 'core2/bastatetimer.c': P+'state_machine',
  'core2/bakey.c': P+'input', 'core2/bainput.c': P+'input', 'core2/bastick.c': P+'input', 'core2/1E66990.c': P+'input',
  ('core2/baphysics.c',1): P+'movement', 'core2/1E75920.c': P+'movement', 'core2/yaw.c': P+'movement', 'core2/baroll.c': P+'movement',
  'core2/1E75710.c': P+'movement', 'core2/1E76880.c': P+'movement', 'core2/1E6E760.c': P+'movement',
  ('core2/1E9F060.c',2): P+'movement', ('core2/1E79FD0.c',1): P+'movement', ('core2/1E71B00.c',1): P+'movement',
  'core2/1E6F080.c': P+'collision', 'core2/1E700B0.c': P+'collision', ('core2/1E77A20.c',0): P+'collision', 'core2/1E67DA0.c': P+'collision',
  ('core2/1E7AB30.c',0): P+'vitals', 'core2/1EAE6C0.c': P+'vitals', 'core2/1ED37B0.c': P+'vitals', 'core2/1E6EC70.c': P+'vitals',
  'core2/1E75620.c': P+'vitals', ('core2/1EA78C0.c',2): P+'vitals',
  'core2/baanim.c': P+'appearance', ('core2/1E6B900.c',0): P+'appearance', 'core2/1E6A190.c': P+'appearance', 'core2/1E6E870.c': P+'appearance',
  ('core2/1E71B00.c',0): P+'appearance', 'core2/1E75B90.c': P+'appearance', ('core2/1E79FD0.c',0): P+'appearance',
  'core2/1E68670.c': P+'abilities', ('core2/1E6B900.c',1): P+'abilities',
  'core2/1E6A730.c': P+'effects', ('core2/1E7BFA0.c',0): P+'effects', 'core2/1E76CC0.c': P+'effects', ('core2/1E7F6A0.c',1): P+'effects',
  # render: lighting / particles
  'core2/1E7B250.c': R+'lighting', 'core2/1E7BAB0.c': R+'lighting', ('core2/1E8CC00.c',0): R+'lighting', ('core2/1EA1DA0.c',1): R+'lighting',
  'core2/1EE7960.c': R+'lighting', 'core2/1EE8100.c': R+'lighting', 'core2/1EE8860.c': R+'lighting', 'core2/1EE8B70.c': R+'lighting',
  ('core2/1E8DCD0.c',0): R+'particles', ('core2/1E8DFA0.c',0): R+'particles', 'core2/1E8EFC0.c': R+'particles',
  ('core2/1E8F430.c',0): R+'particles', ('core2/1E8F430.c',3): R+'particles', ('core2/1E91790.c',1): R+'particles',
  'core2/1E93440.c': R+'particles', ('core2/1E95650.c',0): R+'particles',
  # paths
  ('core2/1EAF950.c',1): 'bt_game::subsystems::paths', ('core2/1EA1270.c',1): 'bt_game::subsystems::paths',
  ('core2/1EDED00.c',0): 'bt_game::subsystems::paths',
}
rename = {
  'bt_audio::sequencer': 'bt_audio::engine::seqplayer',
  'bt_game::subsystems::splines': 'bt_game::subsystems::paths',
  'bt_render::animation': 'bt_render::animation',
}
special = {('core1/1E42660.c', 1): 'bt_audio::engine::cseq'}
by_target.update(special)

used = set()
for k, r in res.items():
    for i, t in enumerate(r['targets']):
        new = by_target.get((k, i)) or (by_target.get(k) if len(r['targets']) == 1 or k in by_target and (k, i) not in by_target and False else None)
        if new is None and k in by_target and isinstance(k, str):
            # whole-TU rule only for TUs with exactly the targets we expect to move together
            if t['module'].startswith('bt_game::actors::player') or t['module'].startswith('bt_render::effects'):
                new = by_target[k]
        if new:
            used.add((k, i) if (k, i) in by_target else k)
            t['module'] = new
        t['module'] = rename.get(t['module'], t['module'])
unused = [k for k in by_target if k not in used]
print('unused rules:', unused)
json.dump(res, open(S + '/final/all.json', 'w'), indent=1)
from collections import Counter
c = Counter(t['module'] for r in res.values() for t in r['targets'])
left = [(k, i, t['what'][:70]) for k, r in res.items() for i, t in enumerate(r['targets']) if t['module'] in ('bt_game::actors::player', 'bt_render::effects')]
print('left in flat player/effects:'); [print(' ', *x) for x in left]
