#!/usr/bin/env python3
"""Apply corrections to the core mapping that came out of the overlay analysis."""
import json, sys
S = sys.argv[1]
p = S + '/final/all.json'
res = json.load(open(p))

r = res['core2/1EA4CD0.c']
r['suggested_name'] = 'taxi_pack_passengers'
r['confidence'] = 'medium'
r['summary'] = ('Taxi Pack passenger registry: 16 slots (D_8012AB70, 0x30 bytes each) with index, state, '
                'type, a handler table, and a current and committed pose per passenger.')
r['evidence'] += (' Overlay analysis: overlays/su/baddie/taxi.c is the client of this registry and '
                  'overlays/bs/taxi.c the player state that uses it.')
r['merge_with'] = sorted(set(r.get('merge_with', [])) | {'overlays/su/baddie/taxi.c', 'overlays/bs/taxi.c'})
r['targets'][0]['module'] = 'bt_game::actors::player::abilities::taxi_pack'
r['open_questions'] = 'Reclassified after the overlay analysis; the per-slot fields still need names.'

r = res['core2/1EC6180.c']
r['targets'][0]['module'] = 'bt_game::world::mesh_fx'
r['evidence'] += ' Overlay analysis: this is effect type 2 of the id/world mesh-effect registry.'
r = res['core2/1EC7E20.c']
r['targets'][1]['module'] = 'bt_game::world::mesh_fx'
r = res['core2/1EDED00.c']
r['targets'][1]['module'] = 'bt_game::world::mesh_fx'
r['evidence'] += ' Overlay analysis: the actor-model host of the same mesh effects as overlays/id/* (Q-5).'
json.dump(res, open(p, 'w'), indent=1)

n = json.load(open(S + '/non_c.json'))
for u in n:
    if u['unit'].startswith('1E358F0'):
        u['module'] = 'bt_rom::crypt'
        u['note'] = ('cic_send_challenge, cic_read_response, rom_read_word: CIC handshake. Probably not a no-op: '
                     'overlays/gl/dbDll derives a key stream from the CIC response to decrypt asset type 10 '
                     '(inferred, the loader entrypoint is still asm). rom_read_word also feeds obfuscated '
                     'constants (warp pads, silo, Jiggywiggy).')
    if u['unit'] == '1EF0140':
        u['module'] = 'bt_game::subsystems::progress'
        u['note'] = ('Hand-written assembly: func_801168AC is the step function of the save-file checksum '
                     '(caller overlays/gl/crc.c). Must be bit-exact.')
json.dump(n, open(S + '/non_c.json', 'w'), indent=1)
print('ok')
