## a10
- CORE FIX: core2/1EAEB40 D_8012B430/D_8012B432 = current dialog speaker + expression (set by gc/zoombox func_808009E4 via func_800D52CC/func_800D527C, cleared each frame by 1EC3810; read by su/expressmorph, su/expressjoint) -> that part to subsystems::dialog, not world::triggers
- vp/light confirmed high
- su/spline, splinet bits = angle channels; splinet speed percentage, cut detection; suspline_entrypoint_17 has callers (flysaucer, nc/pod/ucam)
- suquiz ep28 = contestant buzz sound; sumultiscore ep4 score-card column
- experten partials wrong for multiscore ep4, mole ep2, quiz ep28; func_808002BC_suexpressmorph reads rows[-1] OOB
## a09
- su/baddie/store only callers co/sectionstor ep3 (save on map exit) / ep4 (restore) -> actors::framework::snapshot (move from kit::store)
- su/baddie/fx = stun "dizzy stars" visual + loop sound -> kit::stun_fx
- dialog box drives NPC face poses (suexpressjoint ep3 reads speaker/pose/new flag written by gc/zoombox); core2/1EAEB40 func_800D5250..func_800D52F4 = dialog expression state (not world::triggers)
- walker/flyer damage handlers near copies (func_80800294_sucoasterhit, func_80801108_sucoasterfly): burn/freeze hooks 0x26D/0x26E -> shared fn in enemies::ai; sucoaster ep21 default message handler
- nc/pod/dialog shot types 0-9 named; radar blips fade for invisible players
## a05
- minelobbydoor = Ordnance Storage entrance (flags 0x102 Breegull Blaster, 0x107 Beak Bayonet, jiggy 0xF) low->high; rename ordnance_storage_door
- summary fixes: mini-sub homing mines; Pot O' Gold polar grid 5x4x5; quicksand baddy spits/kills
- message 0x38 = ask enemy for freeze setup (nutsnbolts, newshovel answer; read by newfreezy combat::freeze) -> enemy kind method
- enemy AI uses zone volumes 1EA5180 (world::spatial)
## a01
- Hag 1: 8 funcs; lamps point lights flicker, electrified; Grunty msg handler spawns machine 0x203; attack round spells 0x4F2 HUD 0x10A
- answered: biggafoot 0x44E thrown object; bonfire 6s; bounce launch formula; groundgen landing points; collballcontrol MP branch
- boggy kids boy/girl same for states 1-6 -> generic BoggyKid
- lamp halos read z-probe per viewport (§4.8); groundgen + bouncy castle use deferred spawn queue (22 entries) (§4.12)
- many experten partials wrong; some nonmatchings partials semantically correct
## a06
- co/sectionstor ep3/ep4 save/restore per map: game flags word D_8011B990, collectibles (gccollectDll ep6/7), actor snapshot (su/baddie/store ep0/1); maps >=0xA0 slot map-0xA0+1 (0xA0..0x1A9) -> §4.19
- transparentfish = Seemee (JRL, jiggy 0x26 FLAG_275); func_80800B60 shuffles fish->item with per-save random seed flags 0x6C0/0x6C1 -> RNG must be exact or saves differ
- weldarboss func_808026BC = anim events; starspinner star = lift rising while touched (flag 0x679)
- terryegg flags 0x175..0x178; toothyfish tooth from collision surface region bits 27-30; db/light ep1 bakes static point lights once (vs rt/light per frame)
- misleading partials: skeletonexplode (compile repair), transparentfish, toothyfish, star
## a08
- MOVED: gspropsDll_entrypoint_2 -> world::spatial::zone_bounds (registers cube zone-bound volumes kinds 7/9/12 with gc/boundDll; called by gccubeDll ep6)
- glsplineDll ep2 loads spline-script asset + 2x128-byte var tables; ep0 builds paths from node props, deletes orphans, B-spline if header matches D_80800FC0
- mlspline: Catmull-Rom (ep4 pos, ep8 deriv, ep9 1D), uniform cubic B-spline clamped (ep5, ep10), ep7 quadratic deriv, ep13 arc-length Newton steps
- BUGS for DEVIATIONS: glsplinenode ep1 returns 0/2 but caller func_800D7E38 stops only on 1 (teleport never ends walk); teleport writes uninit stack on unknown event id; idflame ep3 loops one band past 8-slot arrays (freq[0]=0)
- idbounce ep0/ep1 mode kernels; ncpod ep5 experten partial matches
## a00
- kaztorpedo +0x10 = remaining torpedo time 20s, HUD 0xCB
- balloonburst func_80800BE8 spawner on msg 0x3D (also anglerboss) -> 0x3D general timed-callback message
- armouredcaveman: only egg 0x270 from behind; all 5 -> flag 0x5D, jiggy 0x31 TDL_ROCKNUT_TRIBE (high)
- exact behaviour: snowball grows per 1000 units, melts 7.5s/size in hot areas; banjocurrent writes player pos directly (kind 1 floor texture flow, kind 2 sine rings); beanstalk -> climbable pole via func_80098730; flight ep11 wing sfx pitch 0x4A3
- bs/sub partial is compile repair (gravity -100 vs -1800); firstp func_80808148 duplicates floor tint
## a03
- MOVED: chhoneyb_entrypoint_2 -> subsystems::ui::infobar::icon_row (health honeycomb icons, sprite 0xB4D)
- ANTI-TAMPER: game select cursor func_80800E24 reads A/B only if flag 0x64A set (in 0x648-0x6A7 block filled by gldbDll) -> menu breaks if dropped
- chfirefx ep3 hurts player via _chhotwaterpoolbits_entrypoint_5 (HFP level module) -> burn helper to shared module; fire particle ageing ~ chflamer
- factory twinklies packing box scoring; GI lamp = warning beacon; QC sparks zap player
- func_80801278_chfactoryrobot always returns 1; faircoinbox branch to next instr; gameselect experten stride wrong (4 vs 0x34); coinbox func_808003E4 is data table
## a02
- GAME MODE 1 = possession mode for player 2 (inferred): evilspirit actor 0x153, su/autobaddies spawns it on every map in mode 1 (flag 0x6A7 handshake); spirit takes over enemies near P1: joystick bit actor+0x64 0x20, controller 1, msg 1 take over / msg 2 release; radar. -> session::possession + kit::possession; §4.18 add mode 1
- possessable enemies: ch/eel, factory/drums, factory/battery steer by joystick, answer msg 1/2 + attach query 0x97 -> "possessable" interface in kit
- exploder: per bone, current pose vs rest pose; ep2 spawn from model id
- dumbwaiter rows {map, entrance, flag, camera, menu text}; crusher keeps player between walls; dragon pods egg launchers; battery flees
- func_80108B04 sends delayed msg 0x3D to self = usual spawn pattern
## a04
- chjiggygamenew ep2 called each frame from core2/1EC1AD0 func_800E82EC while FLAG5_D4E/D4F (Jiggywiggy challenge): overwrites 7 or 10 fixed framebuffer pixels with left neighbour (_glglobalsettings ep3 picks list) -> post-frame patch hook (anti-tamper/watermark?) §4.8
- puzzle shuffle func_80800834 reads ROM 0x934, 0xA4 (§4.9)
- jigsaw/collect = jiggy circles player, vanishes; laundry uses shared physics; Mr. Patch +0x43C particle emitters; hoops 3/2/1
## a07
- MOVED: gcmapsects_entrypoint_6 = water-level fallback query (+0x34 height; used by 1E6F080, 1EEE770) -> world::spatial::map_sections
- Q-9 CONFIRMED: gldbDll ep0 reads type-10 asset from ROM, XOR-decrypts (14-byte repeating key seeded with asset id - 0x955), then rarezip inflate -> decrypt at import w/ keys or CIC algo
- hit-rule table D_80802DD4 32 {fn,value}: 20 attack kind (func_808004D8 via func_800F52B8 -> 1E68670 func_8008EF3C), 12 hit id; func_800F52B8 declared void but returns value
- BUGS: func_808003E0_gccollectDll word count as byte count to heap_realloc; gcdialogcamera ep7 uninit index; gcsectionDll ep2/4 no NULL check
- fx/fontstring ep3 icon chars 0x7F-0x87 -> 0xFD 'i'; ep2 0xFD 'c' colour; zoombox ctor (y, portrait, voice_mode, side, callback); gcdialogDll ep0 full reset incl 4-entry pending queue +0x184
