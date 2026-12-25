//! The content's own globals (wave 5's kind pattern, K6): what the overlays
//! keep outside actors.
//!
//! One struct, [`Content`], with one field per family; each family is a
//! struct with one field per module that has variables or ROM tables. A
//! group adds the fields of its modules; [`Default`] is the state at
//! start-up. [`ContentWorld`] is the crate's one state trait: an adapter
//! builds `Content::default()` and fills its module's field.
//!
//! A variable of an overlay (its `.bss`, the variables of its data that the
//! code writes) is a field named by meaning. Initialised data (scripts,
//! parameter tables, dialog tables) is ROM content: a struct of typed tables
//! per module, loaded by `bt_game`'s loader at start-up.

use crate::actors::bosses::dragon_brothers::DragonBrothersContent;
use crate::interactables::area51_gate::Area51GateData;
use crate::interactables::beehive::BeehiveData;
use crate::interactables::beehive::walking::WalkingBeehiveData;
use crate::interactables::bill_drill_boulder::BoulderData;
use crate::interactables::bill_drill_plate::BillDrillPlateData;
use crate::interactables::breakables::hfp_stone_building::StoneBuildingData;
use crate::interactables::cauldron_energy_bars::EnergyBarsData;
use crate::interactables::cauldron_keep_entry_door::CauldronKeepEntryData;
use crate::interactables::cave_of_horrors_doors::CaveOfHorrorsDoorsData;
use crate::interactables::climb_base::ClimbBaseData;
use crate::interactables::code_chamber_door::CodeChamberDoorData;
use crate::interactables::colosseum_portcullis::PortcullisData;
use crate::interactables::cracked_arch_wall::CrackedArchWallData;
use crate::interactables::crates::CrateData;
use crate::interactables::davy_jones_locker_doors::LockerDoorsData;
use crate::interactables::dirt_pile::DirtPiles;
use crate::interactables::electric_fence::ElectricFenceData;
use crate::interactables::exploding_chain_links::ChainLinksData;
use crate::interactables::footwear::FootwearData;
use crate::interactables::heggy_split_up_cover::SplitUpCoverData;
use crate::interactables::ice_key_vault_door::IceKeyVaultData;
use crate::interactables::jade_snake_grove_gate::JadeSnakeGroveGateData;
use crate::interactables::kickball_stadium_doors::KickballDoorsData;
use crate::interactables::link_grills::LinkGrillsData;
use crate::interactables::mermaid_statue_puzzle::MermaidPuzzleData;
use crate::interactables::mumbo_pad::MumboPadData;
use crate::interactables::mumbo_pad::spells::enlarge_platform::SwampPlatformData;
use crate::interactables::mumbo_pad::spells::life_force::LifeForceData;
use crate::interactables::mumbo_pad::spells::oxygenate::SunlightData;
use crate::interactables::mumbo_pad::statue::PadStatueData;
use crate::interactables::mumbo_skull::decor::SkullDecorData;
use crate::interactables::mumbo_skull::fake_wall::FakeWallData;
use crate::interactables::perspex_box::PerspexBoxData;
use crate::interactables::poster::PosterData;
use crate::interactables::roof_breakables::RoofBreakablesData;
use crate::interactables::spiral_mountain_egg_grate::EggGrateData;
use crate::interactables::talon_torpedo_boulder::TalonTorpedoBoulderData;
use crate::interactables::talon_torpedo_wall::TalonTorpedoWallData;
use crate::interactables::targitzan_temple::TempleDoorsContent;
use crate::interactables::tnt::detonator::DetonatorData;
use crate::interactables::tnt::targets::TntTargetsData;
use crate::interactables::ufo_exterior_door::UfoExteriorDoorData;
use crate::interactables::van_door::VanDoorData;
use crate::interactables::wall_crusher::WallCrusherData;
use crate::interactables::world_entry_doors::WorldEntryDoorsData;

/// Everything the overlays of the content keep outside actors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Content {
    /// Doors, switches, platforms.
    pub interactables: Interactables,
    /// The enemies and their shared AI.
    pub enemies: Enemies,
    /// The bosses.
    pub bosses: Bosses,
    /// The characters that talk.
    pub npc: Npc,
    /// The collectibles.
    pub collectibles: Collectibles,
    /// The minigames.
    pub minigames: Minigames,
    /// The code and data of single levels.
    pub environments: Environments,
}

/// The state of `interactables` (a field per module that has state).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interactables {
    /// The code chamber door's ROM content.
    pub code_chamber_door: CodeChamberDoorData,
    /// The cracked arch wall's ROM content.
    pub cracked_arch_wall: CrackedArchWallData,
    /// The Talon Torpedo wall's ROM content.
    pub talon_torpedo_wall: TalonTorpedoWallData,
    /// The UFO exterior door's ROM content.
    pub ufo_exterior_door: UfoExteriorDoorData,
    /// The Cave of Horrors doors' ROM content.
    pub cave_of_horrors_doors: CaveOfHorrorsDoorsData,
    /// The Spiral Mountain egg grate's ROM content.
    pub spiral_mountain_egg_grate: EggGrateData,
    /// The Talon Torpedo boulders' ROM content.
    pub talon_torpedo_boulder: TalonTorpedoBoulderData,
    /// Mumbo's skull's fake wall's ROM content.
    pub fake_wall: FakeWallData,
    /// Mumbo's skull's decor's ROM content.
    pub skull_decor: SkullDecorData,
    /// The exploding chain links' ROM content.
    pub chain_links: ChainLinksData,
    /// The Hailfire Peaks stone building's ROM content.
    pub stone_building: StoneBuildingData,
    /// The poster's ROM content.
    pub poster: PosterData,
    /// The roof breakables' ROM content.
    pub roof_breakables: RoofBreakablesData,
    /// The TNT detonator's ROM content.
    pub tnt_detonator: DetonatorData,
    /// The TNT targets' ROM content.
    pub tnt_targets: TntTargetsData,
    /// The crates' ROM content (`chcrate`: `D_808004E8_chcrate`, `D_808004F8_chcrate`,
    /// `D_80800508_chcrate`, `D_8080053C_chcrate`).
    pub crates: CrateData,
    /// The static beehive's ROM content (`chbeehive`: `D_808002F0_chbeehive`,
    /// `D_80800300_chbeehive`, `D_80800320_chbeehive`, `D_80800364_chbeehive`).
    pub beehive: BeehiveData,
    /// The walking beehive's ROM content (`chbadbeehive`: `D_80800AEC_chbadbeehive` and the
    /// symbols of [`WalkingBeehiveData`]).
    pub walking_beehive: WalkingBeehiveData,
    /// The entrances' ROM content (`ch/lava/entrydoor.c`, `ch/mine/entrygrille.c`,
    /// `ch/terryteeth.c`, `ch/factory/entrydoors.c`, `ch/worlddoors.c`).
    pub world_entry_doors: WorldEntryDoorsData,
    /// The vault door's ROM content (`chicekeydoor`).
    pub vault_door: IceKeyVaultData,
    /// The van doors' ROM content (`chvandoor`).
    pub van_door: VanDoorData,
    /// The mermaid statue puzzle's ROM content (`chmermaidstatue`).
    pub mermaid_puzzle: MermaidPuzzleData,
    /// The lockers' doors' ROM content (`chlagoonlockerdoorhits`).
    pub locker_doors: LockerDoorsData,
    /// The Cauldron Keep energy bars' ROM content.
    pub cauldron_energy_bars: EnergyBarsData,
    /// The Canary Mary cage's ROM content.
    pub canary_mary_cage: crate::interactables::canary_mary_cage::CageData,
    /// The golden snake heads' ROM content.
    pub gold_snakehead: crate::interactables::gold_snakehead::SnakeheadData,
    /// The ice cubes' ROM content.
    pub ice_cube: crate::interactables::ice_cube::IceCubeData,
    /// The Lagoon Inn's blocked wall and its rubble's ROM content.
    pub lagoon_inn_blocked_wall: crate::interactables::lagoon_inn_blocked_wall::BlockedWallData,
    /// The roar grill's ROM content.
    pub roar_grill: crate::interactables::roar_grill::RoarGrillData,
    /// The door library's tables (`interactables::door`).
    pub door: crate::interactables::door::DoorData,
    /// The bubble elevator's ROM content.
    pub bubble_elevator: crate::interactables::bubble_elevator::BubbleElevatorData,
    /// The onion platform's ROM content.
    pub onion_platform: crate::interactables::onion_platform::OnionPlatformData,
    /// The Superstash safe's ROM content.
    pub superstash: crate::interactables::superstash::SuperstashData,
    /// Swappy's ROM content.
    pub swappy: crate::interactables::swappy::SwappyData,
    /// The Bill Drill boulders' ROM content.
    pub bill_drill_boulder: BoulderData,
    /// The bolts', the plate's and the cover's ROM content.
    pub bill_drill_plate: BillDrillPlateData,
    /// The temple doors' ROM content and the boss lobby door's hint.
    pub targitzan_temple: TempleDoorsContent,
    /// The kickball doors' ROM content.
    pub kickball_doors: KickballDoorsData,
    /// The gate to Jade Snake Grove's ROM content.
    pub jade_snake_grove_gate: JadeSnakeGroveGateData,
    /// The dirt piles' records and ROM content.
    pub dirt_pile: DirtPiles,
    /// The Heggy split up cover's ROM content.
    pub heggy_split_up_cover: SplitUpCoverData,
    /// The warp pads' ROM content.
    pub warp_pad: crate::interactables::warp_pad::WarpPadData,
    /// The warp silos' ROM content.
    pub warp_silo: crate::interactables::warp_silo::WarpSiloData,
    /// The Mumbo pads' ROM content.
    pub mumbo_pad: MumboPadData,
    /// The pad statue's ROM content.
    pub mumbo_pad_statue: PadStatueData,
    /// The enlarged swamp platform's ROM content.
    pub swamp_platform: SwampPlatformData,
    /// The life force spell's ROM content.
    pub life_force: LifeForceData,
    /// The sunlight spell's ROM content.
    pub sunlight: SunlightData,
    /// The Terrydactyland switches' ROM content.
    pub dino_switches: crate::interactables::dino_switches::DinoSwitchesData,
    /// The climb bases' ROM content.
    pub climb_base: ClimbBaseData,
    /// The shoe pickups' ROM content.
    pub footwear: FootwearData,
    /// The electric fence's ROM content.
    pub electric_fence: ElectricFenceData,
    /// Area 51's gate's ROM content.
    pub area51_gate: Area51GateData,
    /// The batteries' ROM content.
    pub battery: crate::interactables::battery::BatteryData,
    /// The perspex box's ROM content.
    pub perspex_box: PerspexBoxData,
    /// The link grills' ROM content.
    pub link_grills: LinkGrillsData,
    /// The wall crusher's ROM content.
    pub wall_crusher: WallCrusherData,
    /// The factory's lobby door's ROM content.
    pub lobby_door: crate::interactables::lobby_door::LobbyDoorData,
    /// The mine's lobby door's ROM content.
    pub ggm_lobby_door: crate::interactables::ggm_lobby_door::GgmLobbyDoorData,
    /// The roof doors' ROM content.
    pub roof_doors: crate::interactables::roof_doors::RoofDoorsData,
    /// The main entrance's ROM content.
    pub main_entrance: crate::interactables::main_entrance::MainEntranceData,
    /// The washer door's ROM content.
    pub washer_door: crate::interactables::washer_door::WasherDoorData,
    /// Weldar's door's and the washing-machine switch's ROM content.
    pub weldar_door: crate::interactables::weldar_door::WeldarDoorData,
    /// The dumbwaiter lift's ROM content.
    pub dumbwaiter_lift: crate::interactables::dumbwaiter_lift::DumbwaiterData,
    /// The Colosseum portcullis' ROM content (`chlavaarchgrill`: `D_80800610_chlavaarchgrill`,
    /// `D_80800688_chlavaarchgrill`, `D_80800698_chlavaarchgrill`).
    pub colosseum_portcullis: PortcullisData,
    /// The Cauldron Keep entrance's ROM content (`chcauldronentrydoor`: `D_80800520_`, `D_80800534_`,
    /// `D_80800540_chcauldronentrydoor`).
    pub cauldron_keep_entry: CauldronKeepEntryData,
    /// The station doors' ROM content.
    pub station_doors: crate::interactables::station_doors::StationDoorsData,
}

/// The state of `actors::enemies`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Enemies {
    /// The 2D baddy's ROM content.
    pub baddy_2d: crate::actors::enemies::baddy_2d::Baddy2dData,
    /// The armoured caveman's ROM content.
    pub armoured_caveman: crate::actors::enemies::armoured_caveman::ArmouredCavemanData,
    /// The biggafoot's and its projectile's ROM content.
    pub biggafoot: crate::actors::enemies::biggafoot::BiggafootData,
    /// The boxing glove's and its base's ROM content.
    pub boxing_glove: crate::actors::enemies::boxing_glove::BoxingGloveData,
    /// The crystal baddie's ROM content.
    pub crystal_baddie: crate::actors::enemies::crystal_baddie::CrystalBaddieData,
    /// The eyeball plant's and its seed's ROM content.
    pub eyeball_plant: crate::actors::enemies::eyeball_plant::EyeballPlantData,
    /// The fairground workers' ROM content.
    pub fairground_worker: crate::actors::enemies::fairground_worker::FairgroundWorkerData,
    /// The fire imp's ROM content.
    pub fire_imp: crate::actors::enemies::fire_imp::FireImpData,
    /// The gargoyle's and its fireball's ROM content.
    pub gargoyle: crate::actors::enemies::gargoyle::GargoyleData,
    /// The goblin's ROM content.
    pub goblin: crate::actors::enemies::goblin::GoblinData,
    /// The hillbilly's ROM content.
    pub hillbilly: crate::actors::enemies::hillbilly::HillbillyData,
    /// The lava hand's ROM content.
    pub lava_hand: crate::actors::enemies::lava_hand::LavaHandData,
    /// The Minjo's ROM content.
    pub minjo: crate::actors::enemies::minjo::MinjoData,
    /// The piranha schools' ROM content.
    pub piranha: crate::actors::enemies::piranha::PiranhaData,
    /// The Stomping Plains foot's ROM content.
    pub stomping_plains_foot: crate::actors::enemies::stomping_plains_foot::StompingPlainsFootData,
    /// The stone dart gun's and its dart's ROM content.
    pub stone_dart_gun: crate::actors::enemies::stone_dart_gun::StoneDartGunData,
    /// The Terrydactyland dinosaur's ROM content.
    pub tdl_dinosaur: crate::actors::enemies::tdl_dinosaur::DinosaurData,
    /// The TNT box's and its stick's ROM content.
    pub tnt_box: crate::actors::enemies::tnt_box::TntBoxData,
    /// The flyer library's tables: its kinds, their ice chunks and its sounds.
    pub flyer: crate::actors::enemies::ai::flyer::FlyerData,
    /// The walker library's tables: its kinds and their ice chunks.
    pub walker: crate::actors::enemies::ai::walker::WalkerData,
    /// The walker's sounds and particle scripts of hits and stuns.
    pub walker_hit: crate::actors::enemies::ai::walker::hit::WalkerHitData,
    /// The wall snake's ROM content.
    pub wall_snake: crate::actors::enemies::wall_snake::WallSnakeData,
    /// The Zubba's ROM content.
    pub zubba: crate::actors::enemies::zubba::ZubbaData,
}

/// The state of `actors::bosses`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bosses {
    /// The ROM content of the dragon brothers (`chdragonbrothers`: `D_808053A0_chdragonbrothers` to
    /// `D_80805A50_chdragonbrothers`).
    pub dragon_brothers: DragonBrothersContent,
    /// The ROM content of the batteries inside Hag 1's machine.
    pub hag1_battery: crate::actors::bosses::hag1::battery::Hag1BatteryData,
    /// The ROM content of the lift out of Hag 1's arena.
    pub hag1_exit_lift: crate::actors::bosses::hag1::exit_lift::ExitLiftData,
    /// The ROM content of the room inside Hag 1's machine.
    pub hag1_interior: crate::actors::bosses::hag1::interior::InteriorData,
    /// The ROM content of Hag 1's mortar shell and its bomblets.
    pub hag1_shell: crate::actors::bosses::hag1::shell::ShellData,
    /// The ROM content of the minions of Hag 1's arena.
    pub hag1_minions: crate::actors::bosses::hag1::minions::MinionsData,
    /// The ROM content of Klungo's doors, forcefield, leaving and phial.
    pub klungo_parts: crate::actors::bosses::klungo::KlungoPartsData,
    /// Lord Woo Fak Fak's ROM content (`changlerboss`: `D_80802DA0_changlerboss` to
    /// `D_80803060_changlerboss`) and the point he offers as a target.
    pub lord_woo_fak_fak: crate::actors::bosses::lord_woo_fak_fak::LordWooFakFakContent,
    /// Mingy Jongo's ROM content.
    pub mingy_jongo: crate::actors::bosses::mingy_jongo::MingyData,
    /// Mr. Patch's ROM content (`chinflatableboss`: `D_80802D80_chinflatableboss` to
    /// `D_80803008_chinflatableboss`) and the points he offers as targets.
    pub mr_patch: crate::actors::bosses::mr_patch::MrPatchContent,
    /// Old King Coal's ROM content.
    pub old_king_coal: crate::actors::bosses::old_king_coal::OldKingCoalData,
    /// The ROM content of Terry's family (`chdinoboss`: `D_80802A20_chdinoboss` to
    /// `D_80802CA8_chdinoboss`; `chbigterrysbits`: `D_80800458_chbigterrysbits`; `chphlegm`:
    /// `D_80800C30_chphlegm` to `D_80800CD8_chphlegm`).
    pub terry: crate::actors::bosses::terry::TerryContent,
}

/// The state of `actors::npc`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Npc {}

/// The state of the collectibles' kinds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collectibles {
    /// The thrown pickups' ROM content.
    pub pickups: crate::collectibles::pickups::PickupsData,
    /// The doubloon's ROM content.
    pub doubloon: crate::collectibles::doubloon::DoubloonData,
    /// The Cheato page's ROM content.
    pub cheato_page: crate::collectibles::cheato_page::CheatoPageData,
    /// The empty honeycomb's ROM content.
    pub empty_honeycomb: crate::collectibles::empty_honeycomb::EmptyHoneycombData,
    /// The invisibility pot's ROM content.
    pub invisibility_pot: crate::collectibles::invisibility_pot::InvisibilityPotData,
    /// The bean seed's ROM content.
    pub bean_seed: crate::collectibles::bean_seed::BeanSeedData,
    /// The jiggy's ROM content.
    pub jiggy: crate::collectibles::jiggy::JiggyData,
    /// The Jinjo's ROM content.
    pub jinjo: crate::collectibles::jinjo::JinjoData,
    /// The family cutscene's controller's ROM content.
    pub family_cutscene: crate::collectibles::jinjo::family_cutscene::FamilyCutsceneData,
    /// The nests' ROM content.
    pub nests: crate::collectibles::nests::NestsData,
    /// The honeycomb energy kinds' ROM content.
    pub honeycomb_energy: crate::collectibles::honeycomb_energy::HoneycombEnergyData,
    /// The Glowbo's ROM content.
    pub glowbo: crate::collectibles::glowbo::GlowboData,
    /// The ice key's ROM content.
    pub ice_key: crate::collectibles::stop_n_swop::ice_key::IceKeyData,
    /// The eggs' ROM content.
    pub eggs: crate::collectibles::stop_n_swop::eggs::EggsData,
    /// The BK cart's ROM content.
    pub bk_cart: crate::collectibles::stop_n_swop::bk_cart::BkCartData,
    /// The honeycomb energy kinds' state: the live drops (`D_80127194`).
    pub honey_drops: crate::collectibles::honeycomb_energy::HoneycombEnergy,
}

/// The state of the minigames' kinds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Minigames {}

/// The state of `world::environments`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Environments {}

/// The world's access to the content's state: the game's world holds one
/// [`Content`], an oracle adapter builds one.
pub trait ContentWorld {
    /// The content's state, to read.
    fn content(&self) -> &Content;

    /// The content's state, to change.
    fn content_mut(&mut self) -> &mut Content;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World(Content);

    impl ContentWorld for World {
        fn content(&self) -> &Content {
            &self.0
        }

        fn content_mut(&mut self) -> &mut Content {
            &mut self.0
        }
    }

    #[test]
    fn the_content_starts_as_its_default_and_the_world_hands_it_out() {
        let mut world = World(Content::default());
        assert_eq!(world.content(), &Content::default());
        let copy = world.content().clone();
        *world.content_mut() = copy;
        assert_eq!(world.content(), &Content::default());
    }
}
