## o15
- proposed bt_game::actors::hazards::* (fog, toxicroombits, factory/toxiccloud, volcanobits, boiler/id push air-drain types onto player air meter 1EA78C0)
- twins: burgerstand/friesstand (+foodwarn) -> one config-driven witchyworld::food_stands; freezy/newfreezy/su/freezy -> subsystems::combat::freeze
- one TU defines several actors (flysaucer 2, footwear 5, friesstand 4); door/switch parts are configs on ch/doormake, ch/swit -> generic door/switch interactables take config+callback
- maps.h names wrong 0xC9-0xCD all MT_KICKBALL_3 (0xCA prob GGM Fuel Depot)
- minigame scores in raw globals (D_80127194+0x434, record 0x8D, HUD 0xC0); multiplayer FPS on su/multiscore, gc/statusDll, ba/deathmatch, su/deathmatch -> minigame::multiplayer core
## o05
- bsX_entrypoint_N(type) returns D_xxx[type] = 4-entry table exit/enter/update/interrupt -> one PlayerState trait impl per state; core2/1E76360 tables rebuilt
- transformation form hooks (tnt 0xC, van 0xD, taxi pack 0xE, sub 0xF, trex small 0x10, large 0x11) via func_8009CBDC state class; called from core2 1E7BFA0, 1E68670 -> TransformationForm trait (on_enter, on_exit, tick, on_land, attack_range)
- per-form copies of drone/rest/bounce/spin states, tntswim~vanswim, water enter/exit ~ swim.c -> generic templates FormWaterStates<F>; trexsmall+trexlarge one module w/ size
- transformations::<form>::{states, subsystem} (ba/sub, ba/van, ba/sudie, ba/ckpack, packctrl); banjo solo pack moves group
- interrupt codes carry actor handles -> typed payloads; ability ids (0x20 = FLAG_10D - 0xED)
## o01
- per-form ba component + bs states: transformations::<form>::{component, states}; Mumbo (TRANSFORM_D) and Clockwork Kazooie (TRANSFORM_11) also forms
- bs TUs hold families of states (BsScript tables {end,init,update,interrupt}); shared helper states drone/rest/bounce -> one module per family + enum substates + trait composition
- timer lists: ba/timer (15 slots via _batimer_*) + core2/bastatetimer (10) -> player::state_machine::timers; slots 0 state, 7 cam zoom, 9 death, 0xD unlimited eggs, 0xE regen
- ba/sudie death sequence (~17 die states + 1E72EA0) -> player::states::die; ba/swim movement::swim; ba/translate root_motion (needs root bone from render::animation); ba/wobble appearance
- ability n = game flag 0xED+n; func_800C6DA0 move-used flag 0x3D-0x44 -> Ability enum + MoveUsed enum in progress
## o02
- drone family: bs/drone.c dispatches to 12 bs/drone/* substates via data table D_80800180; 33 bs overlays wrap it -> player::states::drone
- families re-wrap rest/drone with enter/exit hooks -> generic wrapper with family hooks
- shoes: ba/shoes, ba/shoessuck, bs/btrot (turbo trainers, springy step, claw clamber), bs/blongleg + bs/kaz/stilt near copies (wading boots) -> shoe enum
- ba/data (per-form anim + next-state data), ba/sudie (death) used everywhere; first-person pitch clamp in drone/look used by ba/egg/aim, ba/fpctrl; crouch move table used by egg aim
- state convention exceptions (breegullbash, claw order exit/enter/update; carry only descriptor) -> map by role; interrupt filters -> PlayerState::interrupt()
## o06
- transformation states location: actors::transformations::<form>::states vs player::states::<form> -> NEED one decision
- ca/db* (dbfunc, dbio, dbmgrDll) = per-map camera node DB (+core2 1E7EE40) -> subsystems::camera::node_db; ca/pod + nc/pod = scripted pod camera used by ~150 ch actors -> subsystems::camera::pod
- ch actors built on su/* frameworks: su/baddie/* (dialog, fade, audio, skeleton, find, expression), su/deflect, su/bgame, su/coaster (full baddie SM used by hillbilly, warriorbaddy, dino/coaster) -> actors::baddie / framework traits; port before ch
- aliendad (3 kinds) + alienkids + alienbeam -> actors::npc::alien_family; breakable walls data-driven
- glcutDll first arg not always map id (0x119 TDL in MT actor)
## o12
- ch/exploder (actor 0x1FF) debris; 16 entrypoints used by 56 TUs -> subsystems::effects::exploder w/ ExploderOptions
- 7 egg projectiles near identical (su/egg, su/eggmove) -> player::abilities::eggs::<kind> w/ EggKind table; merge su/egg, eggmove, eggmisc
- shared effects inside actor overlays: electricfence ep1/2 used by 9 actors -> subsystems::effects::electric_sparks; light fader, chbaddiesetup deferred spawns
- cheats::menu (eatomenu, eato) over gcnewoption (~40 entrypoints, generic option menu) + 1EAD6C0; dialog camera capod/gcdialogcamera
- evilmumbo = Mingy Jongo (4 actor infos); battery/crusher pairs; boss signals via global flags; game modes 2 (replay?) 3 (multiplayer?) gate drops/damage
## o10
- Q-8 answered: game mode 2 = Replay menu (func_800D395C); ~30 boss/minigame overlays check it then exit via gcfrontend -> shared replay session service
- digger/boss = Hag 1 (CK maps 0x15D,0x19A,0x18A, flags 0x43/0x44); dino/boss = Terry (flag 0xE5); boss TUs hold 2 actor kinds linked via actor+0x3C
- su/coaster, su/coaster/fly = generic walking/flying baddie AI; many ch are settings on top -> actors::enemies::ai (Q-6)
- Hag 1 lamps use z-buffer occlusion probes 1EC1AD0 too; digger/bossdoor moves mesh vertices via glid callback (Q-5)
- dino/familyfx helper -> npc::styracosaurus_family
## o14
- fantasy = CCL; fire/ mixed (fx generic TDL/JRL, icestorm HFP)
- fire/fx + flamer -> subsystems::effects::fire (shared particle record, sprite 0x9CE); fire/gen light/mesh fade from flag pattern
- Q-8: in special mode icestorm clears Chilly Willy/Billi defeated flags -> boss replay
- su/baddie family (dialog, link, fade, taxi, routeDll, joy, audioloop/quick, find) used by nearly all actors; chdoormake, chswitch config-only (trashcanbits pure data); su/bgame minigame shell; talk-once dialog gate
- onion uses z-probe 1EC1AD0; cannon & onion change frame pacing func_80015178(4); lakebits uses mesh fx; proposed world::props (floater); floaty calls 1EA4CD0 (low-conf core TU)
## o16
- gameselect split: session::game_select + minigame::tournament; handcart: minigame::canary_mary_race + npc::canary_mary; handcart asm-only items are rodata R_808043C0..D0
- gold/statue under transformations::golden_goliath (Mumbo spell!) flagged
- station doors (ghostdoor WW 0x96, hagstraindoor/swit IoH 0x403, lava/traindoorswitch) on doormake/door/swit -> interactables::station_doors; base door/switch kit module
- Mumbo spell targets pattern (pad id, su/mumbofx beams, flag, _chglowbo_entrypoint_6 used by 13 TUs) -> MumboSpellTarget trait
- front-end: session::game_select merge core2/1EAD060 + gc/frontend; gczoombox, gcnewoption, gcstatusDll, glsavegame homes
- su/baddie/* + ca/pod in nearly every ch -> actors::framework or actors::common
- counters/state in game flag bit groups (func_800DA564/func_800DA7A8) -> typed counters in progress
## o04
- bs/mum split 8; Mumbo and Kazooie-solo states under player::states::{mumbo,kazooie}; snowball, golden goliath (bs/statue), stony (bs/stonehead) under transformations; bs/snowball+ba/snowll merge
- shared libs not states: bs/rest (ep13-20, lock-held behaviour, ~30 users; hold types 1-4 enum w/ 1E76500), bs/drone, ba/bounce, bs/splat ep0 fall damage, kaz/move ep0, bsmum_entrypoint_13
- character duplication: kaz.c/mum.c hooks; kaz/paddle ~ mum/swim; idles differ in fidget tables -> CharacterHooks trait + generic Swim/Idle/Bounce
- DECISION: Mumbo (TRANSFORM_D) & Kazooie (TRANSFORM_B) placement (player::states vs transformations)
- hidden handshakes: Mumbo pad flags 0x9DE/0x9DF + interrupt 0x43; Golden Goliath timer slot 2 in 1EA78C0; silo interrupt 0x90; split-up party records 1ED2190 -> explicit messages; permuter artifacts
## o09
- breakable props pattern (crate, crackarwall, coderoomdoor): flag +0x76>>7, msgs 0x40/0x90/0x95 -> exploder+particles+sound -> interactables::BreakableProp config
- clockworkmouse = CCL Canary Mary race; handcart GGM same helpers -> minigame::canary_mary_race per world; collballcontrol (HFP) + stoneballcontrol (MT) on su/kickball -> minigame::kickball::{common,colosseum,mayan}
- maps.h C9-CE wrong; 0xCB = GGM Crushing Shed
- coderoombits -> cheats::code_chamber (1EAD6C0, _gcfrontend_entrypoint_9 = frontend unlock API); credits uses BSS global D_80127610 surviving warps
## o11
- door kit door.c + doormake.c used by >50 door overlays; swit.c generic switch -> interactables::door / switch config rows; train station doors one module
- several actor types per TU (dippy, dodgemcontrol, dragonbrothers 5 parts, familysick, switches)
- masks: func_800F64A4 / func_80090178 use 1<<(TransformationId-1); collectibles 1EA9160 (index, category): 0 jinjos, 1 jiggies, 7 doubloons -> typed enums
- shared: dialog camera (ca/pod, gc/dialog/camera), timer slots 1EA78C0, su/baddie/taxi (train passengers), su/mumbofx, gc/newoption
## o00
- ba overlays leaves: movement::modes::{goto,hover,ledge,spline,thrust} (physics types handed off from baphysics), movement::flight, collision::knockback, appearance::{backpack,squash,invisibility}, abilities::{eggs,flamethrower,shoes,first_person,talon_torpedo,carry}, state_machine::{drone,form_data}, party::duo, lifecycle::{spawn,attach}
- ba sub-blocks enabled by 15 flags +0xC4; update order in 1E72180 -> Option<Component> fields
- form-specific ba code -> transformations::<form> (bee, buzz, bykaz, mum, pulse=detonator, snowball)
- ba/data per-form table (~36 profiles) hub with ba/drone -> enum + const tables; port before bs/drone
- missing: timed-callback/deferred-spawn scheduler (func_800C9DE4, _chbaddiesetup_entrypoint_1, an/seq) ; first-person mode interface (fpctrl, egg aim/cursor/fire, nc/ba/1p)
## o13
- MumboSpellTarget pattern again (empspell FLAG_57F, magnet FLAG_57E): pad id, su/mumbofx, timer 1EA78C0 w/ expiry, Tannoy dialog
- ConveyorBelt duplicated (trashbelt, empspell); goblin, groundworker configs on su/coaster -> CoasterEnemy data
- GI doors/switches = settings for doormake/door/swit; naming <role>::grunty_industries::<name> vs flat -> agree
- toxicpools mesh fx (Q-5); point lights 1EA1DA0 as gameplay handles -> RAII light handles; zone volumes 1EA5180 hazard primitive
- cross links: entrydoors GI entrance on IoH; workerdirty/workerwear driven by bs/washer; fair/coin(box) by bs/van -> WasherTarget/VanCoinTarget traits; twinklies minigame on su/bgame + su/baddie/multi
## o08
- thin variants of shared helpers: doormake, swit, electricfence, exploder, fire/fx, su/baddie/taxi (escort), su/bgame (rideable vehicles) -> interactables::common::{door,switch,breakable}, escort behaviour
- cablecar also changes VI retraces func_80015178; ch/bubble samples live framebuffer as texture (refraction); cablespark uses z-probe
- ch/bounce = shared bouncing-object physics (BK bundle), random enemy drop -> subsystems::physics::bounce / collectibles::drops; boiler/id mesh vertex callbacks -> world::scene::mesh_effects
- world gate pattern (jiggy check, open-worlds cheat func_800D3E40(0xB), cutscene) helper; boggy kids & food stands near copies
## o17
- shared behaviour overlays = base classes: su/coaster, chswitch, chdoormake/chdoor, su/bgame + su/multiscore, capod + gc/dialog/camera, su/baddie/* -> traits with default handlers BEFORE actors
- mesh fx: idgoldhorde, hot/waterpoolbits, intro/char via gl/id, gl/idmake -> world::mesh_fx
- intro cutscene director: ch/intro/{cam,char,ticker} + in/drv_audio + in/antab + gl/introsyncDll -> subsystems::cutscene::intro; intro/text title card (>20 users) + gc/introtext -> ui::intro_text
- Stop 'n' Swop: heggy eggs, ice key, vault door, mega glowbo (items 0x53/0x54) -> collectibles::stop_n_swop
- hidden globals: honey counter D_80127194, current level D_8012762C, FLAG2_6AD
## o03
- bs shape: enter/update/exit + 4-slot handler table getter -> PlayerState impl
- family session setup guarded func_8009E77C/func_8009E74C/func_8009E6C4; scratch block PlayerState+0x188 via ba/statemem (kazfly misnamed) -> per-family state struct
- bs/firstp = Breegull Blaster FP mode 306 funcs ~22 states -> states::first_person::{viewmodel,camera,aim,movement,combat}; many callers
- player::states::kazooie parent (bs/kaz.c shared hooks for 17 kaz overlays); eggass/egghead near dup
- SP vs MP branches (player+0x158, game mode 3 func_800D3948) -> Ammo/Health provider
## o18
- ANTI-TAMPER: jiggy/gamenew func_808007E4 reads piece-state codes via rom_read_word(0xB0000000+off) (0x18 solved, 0x800, 0x1FFF, 0xA000); puzzle timer uses osGetCount (real time) -> constants from US ROM
- Q-8 confirmed: func_800D395C replay mode; gcfrontend ep 9 (unlock flag), 10/11 (back to replay menu) in klungo, anglerboss, boiler/boss, clinker, balloonburst; jigsaw ep1 skips unlock notice
- DialogCameraPod component duplicated (jollyroger, kingjinjo, klungo/spiral)
- families: collectibles::jiggy::{collect,dance,bits,unlock_notice} (jigsaw/collect shared); isle_o_hags::jiggywiggy_temple; bosses::klungo (5 sub-actors); collectibles::jinjo::family_cutscene
- kingjinjobits radial vertex alpha dissolve (mesh_fx); story director spanning IoH + CK -> story module?
## o07
- deferred spawns: ch/bad/diesetup queue owned by core2/1E7F4D0, ch/bad/dieDll runs it; ~50 users; max 22 entries, drops rest (observable!) -> framework; DEVIATIONS if removed
- su/baddie/* = actor toolkit: audioquick, dialog, fade, routeDll, find, skeleton, link, Dll, marker, joy, expression, deflect -> actors::framework::{route,fade,audio_cue,skeleton}
- new modules used: collectibles::stop_n_swop, framework::{shadow,eye_blink}, cutscene::anim_sequence (ch/anim + an/seq), session::attract, world::triggers::player_control_zone (banjoctrl), physics::water_current
- per-level tables by D_8012762C (15..26); per-instance flags base + (marker>>7) - 0x32/0x33
- world attribution often indirect (overlay order in overlays.us.toml)
## o33
- vp/* = plug-in family of map mesh vertex effects: vp/module driver, table D_808008C0 5 kinds (create/update/destroy/apply/init); ids: 0 light, 1200-1699 & 2100-2199 wibble, 200-299 flicker, 500-599 glow, 100-199 scroll -> world::mesh_fx::vp; VertexEffect trait; map model 1E97EF0 owns vertex groups
- NORMALIZE mesh fx naming (world::mesh_fx vs world::scene::mesh_effects); id/* + rt/light siblings
- point light vertex lighting 3 copies: 1EE8100, tr/angler (func_8010EECC copy + pinned light), vp/light -> one render::lighting fn
- vp deps: 1EB2840 delta, RNG stream 2, 1EBCFC0 frustum, 1EA1DA0 lights; wibble needs core1 asm trig func_800136D0/13788/137D4
## o19
- world entrance doors (JRL, HFP, MT, GGM, lagoon) -> interactables::world_entry_doors table; ch/mole/_* 7 of 10 differ only in data -> npc::mole w/ su/mole
- multi-kind TUs split (ufoint, lakemonster, masterjiggy, mayafarmer, prospector); cross-actor via marker lookups -> quest-state struct
- light/fader service (~22 users, fade light while visible) + light/halo + light/demon -> subsystems::effects::lights; lensflare, halo use z-probes
- glid vertex callbacks + _idworld_entrypoint_3 + 1EC6180 part moves -> world::mesh_fx trait
- ch/lava mixes IoH and HFP; _glcutDll_entrypoint_6(map, cutscene) reliable world clue
## o27
- gcmapsects state inside 1E97EF0 map model singleton D_801285B0; only JRL maps 0x1A7-0x1A9; _lagoon* TUs = section tables + visibility callback -> environments::jolly_rogers_lagoon::map_sections const
- gczoombox (BK zoombox) + gcnewoption (ui::option_menu) used by ~12 overlays -> port early
- per-map lookup tables keyed by map id (sectionDll, skyDll, transitionDll, sectionskip) -> one MapInfo layer (assets::level or const tables)
- new leaves: session::multiplayer (statusDll ~20 readers), ui::option_menu, world::spatial::water (flag 0x6B5 has_water)
- transitionDll: logic disables world update/draw, fades music, player control -> world::transit logic + render drawing
## o30
- nc/ba/* camera modes one pattern (size getter, enter, empty exit, update using 1EE9AB0 helpers) -> CameraMode trait/enum; near copies: fly/glide/bee chase; kaztorp/sub/swim tilt-by-thrust; climb/ledge/suck yaw window clamp
- helpers: camera::deflect, modes::waypoint (<=4 waypoints)
- camera::pod::{dialog, fixed, node_cam}; controller types dynamic=2, fixposrot=3, pod=8; LookTarget enum; ncpod_entrypoint_5 dispatcher not decompiled; pod/ucam deps su/spline, su/splinet
- ml overlays -> bt_core::math::{spline (merge 1EA1270), wave}; 6 of 14 mlspline entrypoints asm-only (cubic eval, arc length) -> decompile/fuzz first
- ncbafly ep4/5 empty bodies (K&R dropped); mode table D_801247A0 data not in decomp
## o25
- func_800F64A4 mask bit 1<<(TRANSFORM_x-1): 0x20 bee, 0x40000 big trex, 1 BK -> document in player::api
- witchy/shockpadswitch == castleshockpadswit (flag 0x365 vs 0xA2) -> interactables::shock_pad_switch (reconcile with crazy_castle leaf); world_entrances table
- ch/weather 8 zone actors pick leaves/rain/particle weather (1E91790 via 1E8F430) -> subsystems::effects::weather
- bosses multi file -> bosses::weldar::*; minigame::zubbas_nest
## o29
- Q-5 ANSWERED: id/world + id/worldmake registry (0xA8 entries, 16 types by mesh id 101-2299), per-type kernels -> world::mesh_fx::{registry,bounce,flame,flash,glow,light,scroll,twinkle,water,wave,wibble}; 2-phase update (flash<-flasha, twinklea<-twinkle)
- 2 hosts: map/sky via idworld + gl/id*, actor models via 1EDED00 vertex-group list D_80124440 (11 types); id/flashbaddie actor flash; 1EC6180 = effect type 2 of same registry; 1EC7E20 -> unify all in world::mesh_fx (+ vp/*)
- id/bounce launches player from vertex kernel; id/water height used by particles 1E8DFA0 (Q-3); id/wibble water setter used by dippy, GI toxic pools, CCL lake; visibility-gated -> mesh_fx needs world-query + player traits
- in/* = story cutscene cue system (antab table + drv_audio/fx/lights) -> cutscene::intro::{anim_cues, cue_drivers}; antab -> data
- gz -> platform::debug::crash_screen with core1 1E35DD0/1E34E70/1E34F80; gz/trace unwinder -> std; gz/reg 110 R_* and gz/thread 10 = rodata strings, NOT code
## o24
- ANTI-TAMPER/obfuscation: warppad func_80800E10 + uffy func_8080000C read map ids from ROM 0xB0000000+off (+0xA0) -> MapId constants, DEVIATIONS
- Chuffy station table twice (uffy D_8080247C, uffycont D_80800B20); gc/sectionskip, gc/newpause call uffycont -> world::transit::chuffy + npc::chuffy; option menu glue
- minigame pattern: timer 1EA78C0, HUD 1EAB8B0, records func_800D2054, su/subgame, gc/frontend, replay/MP branches -> MinigameMode::{Normal,Replay,Multiplayer}
- breakable only by attack X (0x14 talon torpedo); TNT-linked demolition via _chtntdetonator_entrypoint_1; packed sound word pitch<<21|vol<<11|id -> sfx builder; interrupts from actors (0x67 invisible)
- volcanobits moves mesh vertices via glid -> does collision move? open
## o20
- dialog camera helper copies again (mrsboggy, nicecavemen, newmumbo) -> subsystems::dialog helper
- Mumbo spell handshake flags 0x9DE/0x9DF + su/mumbofx; ch/mumbo/pad 17 pads by map id; spells healspell, sunlightspell, empspell, gold/statue -> transformations::mumbo::spells (MumboSpell trait) [or player::characters::mumbo]
- ANTI-TAMPER: ch/nests gives ammo only if (_gleeprom_entrypoint_0()>>24)==16
- baddie brain: nutsnbolts, newshovel, monsterinterior ulcers, octopus from su/baddie/* (routeDll, joy, fx, fade, sect, customhits); su/baddie/joy = MP steering hook
- maps.h/gameflags.h suspicious names: map 0xD7, 0x121, flag 0x1C9
## o28 (IMPORTANT)
- save system: gl/{crc,gamedata,gamestore,savegame,obaldata,obalsettings} -> progress::{save_checksum,save_data,save_store,save_slots,global_settings}; EEPROM layout 2x0x80 settings + 4x0x1C0 slots = 16Kbit; 4 physical for 3 files (write spare, swap map); magic 'KHJC' tagged sections; gl/crc = save checksum bit-exact; step func_801168AC in core2 hasm 1EF0140 (was "unidentified")
- anti-tamper values ARE gameplay data: glreflight returns 0x01C003FE clean; gleeprom top byte 0x10; ch/nests, gc/collectDll, su/jiggy branch; gldbDll_entrypoint_2 copies bits into flags 0x648-0x6A7 every 1024 frames, read by footwear, stonehead, starspinner, fire/gen, themedll -> need exact clean-ROM constants (D_80079D70+0x1EC, gleeprom word to determine)
- CIC handshake NOT a no-op (inferred): gldbDll builds key stream from CIC challenge/response, XOR decrypts; asset type 10 loaded via _gldbDll_entrypoint_0 (asm-only) -> CIC-6105 algorithm or decrypt at ROM import -> new bt_rom::crypt; contradicts core.toml 1E358F0 note
- new leaves: render::model::{mesh_groups,zones,vertex_instances} (gl/id, idmake generic vertex-group iteration - conflicts with world::mesh_fx), paths::{loader,script,find,node_events} (gl/spline/cs ~40 opcode interpreter), combat::hit_table (153 kinds x 32 rules), bt_input::playback, assets::level::stream (gs/maker), assets::texture::block_codec (gl/rtc DXT1-like, no caller), session::attract, framework::{props,registry}
- gsworldDll ep2/1 fix init/free order of ~60 subsystems per map -> explicit World::load / Drop sequence
## o26
- db/* = model file part readers (skinning, morph, zones, skeleton, vtx-id groups, normals, vpl, texture, palette, prelight, UV proj) -> assets::model::* / texture + render::model::{skinning,morph,zones,palette,uv_projection}, render::lighting::vertex_prelight; db/id, db/vpl, db/vtxnormal feed mesh fx
- fx/* = particle presets -> subsystems::effects::{water::{ripple,splash,splash_25d,air_bubbles}, sparkle, egg_effects, smoke_puff, footsteps, generic_presets}; rain+leaves -> render::particles::weather (rain ~ BK code_70F20, plays sounds); fx/kern, fontstring -> render::sprite
- gc Dll fill core2 systems: boundDll->spatial::zone_bounds(1EA5180), cubeDll->spatial::cube_grid(1E96E60), cubesearch->spatial::prop_search (~80 actors), lightsDll->lighting::map_lights(1EA1DA0), mapDll->scene::map_model(1E97EF0), collectDll->collectibles::map_setup(1EA9160), dialog/{Dll,exec,camera}->dialog::{state,exec,camera}(1E99980)
- gc/frontend = Replay menu (mode 2) -> session::replay (item tables, unlock flags, setup interpreter ops 0-7)
- raw global block D_80127194 (co/sectionstor per-map storage 0x10B words; gc/goto warp lock +0x42C; minigame +0x434); D_8012762C current level (0x13 SM) -> world::manager fields; new: session::{start_maps,game_init,replay}, manager::{level,map_state_store}, transit::goto, progress::fixups (gc/gamefix)
## o22
- quiz family (ch/quiz 5 kinds + su/quiz + quizremotectrl + quizexitdoor) -> minigame::tower_of_tragedy (CK + MP quiz, flag 0x442)
- ANTI-TAMPER/obfuscation: ch/silo func_80800000 destination map from ROM halfwords +0xA0 (same as warppad, uffy)
- skeletonexplode ~ exploder by-bone mode -> effects::exploder::skeleton
- helpers: powerhut (power-up sequence for Mumbo-powered rides), scorepoints (score popup 6 minigames), stadiumdoors (MT) ~ colldoors (HFP)
- thin map-object actors (sounder, sparkle, rainripples, statictor) -> data-driven; world layer toggle func_800BF744, glid callbacks (rainbow, starspinner/ctrl) -> public effect API
## o31
- NEW actors::framework::kit::* = 24 su/baddie/* + su/chase ("subaddie" library: find, link, fade, audio, talk triggers, item exchange, joy, skeleton, volume, route, section, store); 100+ ch callers + core2 1ED8C80, 1EE06E0, 1EE1510, 1EE27C0; kit::link -> generational handles; kit::find/route = perception/navigation (Q-6)
- CORE FIX: core2/1EA4CD0 = 16-slot Taxi Pack passenger registry -> player::abilities::taxi_pack with su/baddie/taxi + bs/taxi; pl/camera = per-player camera command layer (1E7EAB0)
- actors::enemies::coaster generic walking baddie AI (su/coaster{,data,fly,flydata,hit,player})
- sc/infobar = element object behind core2/1ED3900; sc/custom* style renderers -> ui::infobar::{counter_text,icon_row} InfoBarStyle enum; seq/dat, seq/define data tables for gl/spline/cs -> cutscene::sequence_tables
- rt/light relights map mesh vertices on CPU every frame fixed-point -> render::lighting::map_point_lights
- subaddierouteDll_entrypoint_9 is a "compile repair" of broken partial match, NOT verified -> port from asm
## o32
- conflict: batch 31 placed su/coaster under actors::enemies::coaster + su/baddie under framework::kit; batch 32 used actors::enemies::ai::{flyer, walker::hit, walker::input_control} -> NORMALIZE
- su components in actor local slots (func_80100074/94): expression (~50 NPCs + 1EDAEA0) -> framework::expression; flame, mumbo fx, spline follower, homing, ice block -> Option<Component>
- ANTI-TAMPER: su/jiggy reads world table (puzzle/cutscene ids) from ROM via rom_read_word; masks Jiggywiggy time limit with _glreflight_entrypoint_0(); HOMING cheat func_800D3E40(0xC); flag 0xA31 homing off in Pot o' Gold
- su state in core2 globals: D_80127EF4 screen flashes, D_80127EF0 light tweens, D_80127614 quiz; drained by 1EC3810, freed by gs/worldDll
- minigame: su/kickball (MT, HFP, MP), su/multiscore, su/quiz, su/deathmatch (FPS respawn); su/jiggy split progress::world_unlocks + minigame::jiggywiggy_challenge
## o21
- credits-running predicate _glcutDll_entrypoint_20 (cutscene 0x8C) read by many actors -> Credits::is_running
- swit/doormake configured w/ flag, allowed form masks (ALLOW_* in 1ECE0B0.h), angles, size; powerhut shared base (WW huts + starspinner/ctrl); msg 0xA to 0x33D also from weldarboss/fusebox
- pickups.c receiving side of su/baddie/item.c; 1EAAD80 func_800D1B34 maps actor ids -> items; collectibles::pickups
- submarine naming (fixed by normalisation); dodgems doors dup; new leaves cutscene::credits::chompas_lunch, framework::prop_lighter (Q-1)
## o23
- FIX: bs/tnt, bs/tntswim world -> glitter_gulch_mine (Detonator = GGM)
- kickball twice (stoneballcontrol MT + MP 0x17F, collballcontrol HFP) on su/kickball -> one generic w/ arena config
- Mumbo spell targets: interactables::mumbo_pad::spells::*; pad indices world order MT 2, WW 3, JRL 6, TDL 7/8/9, GI 10/11
- breakables/detonator targets config rows; ch/swit ~40 users -> Switch trait
- split-up interaction 0x53 (_plsu_entrypoint_3) shared; jade statues/temple doors placement conflict
