//! Objects the player interacts with, such as doors, switches and platforms.
//!
//! The family's list of kinds is [`interactable_kinds`]; the TUs this module
//! receives are listed under `bt_game::interactables` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod area51_gate;
pub mod battery;
pub mod battery_door;
pub mod beehive;
pub mod bill_drill_boulder;
pub mod bill_drill_plate;
pub mod bob_panel;
pub mod bottles_plant_grill;
pub mod bounce;
pub mod breakables;
pub mod bubble_elevator;
pub mod canary_mary_cage;
pub mod cannon;
pub mod cauldron_energy_bars;
pub mod cauldron_keep_entry_door;
pub mod cave_of_horrors_doors;
pub mod climb_base;
pub mod code_chamber_door;
pub mod colosseum_doors;
pub mod colosseum_portcullis;
pub mod cracked_arch_wall;
pub mod crash_mat;
pub mod crates;
pub mod davy_jones_locker_doors;
pub mod deflector;
pub mod dino_switches;
pub mod dirt_pile;
pub mod door;
pub mod drawbridge_switches;
pub mod dumbwaiter_lift;
pub mod electric_fence;
pub mod exploding_chain_links;
pub mod fire_torch;
pub mod flight_pad_switch;
pub mod footwear;
pub mod ggm_lobby_door;
pub mod gold_snakehead;
pub mod grill_door;
pub mod heggy_split_up_cover;
pub mod ice_cube;
pub mod ice_key_vault_door;
pub mod jade_snake_grove_gate;
pub mod kickball_stadium_doors;
pub mod lagoon_inn_blocked_wall;
pub mod lift_doors;
pub mod link_grills;
pub mod lobby_door;
pub mod loggo_breakable;
pub mod madame_grunty_tent_door;
pub mod main_entrance;
pub mod mermaid_statue_puzzle;
pub mod move_pads;
pub mod mumbo_pad;
pub mod mumbo_skull;
pub mod old_king_coal_door;
pub mod onion_platform;
pub mod perspex_box;
pub mod pine_grove_door;
pub mod poster;
pub mod roar_grill;
pub mod roof_breakables;
pub mod roof_doors;
pub mod shock_pad_switch;
pub mod signpost;
pub mod slab_door;
pub mod small_trex_door;
pub mod spiral_mountain_egg_grate;
pub mod split_up_pads;
pub mod station_doors;
pub mod superstash;
pub mod swappy;
pub mod switch;
pub mod talon_torpedo_boulder;
pub mod talon_torpedo_wall;
pub mod targitzan_temple;
pub mod tnt;
pub mod tnt_demolition;
pub mod trash_can_lid;
pub mod ufo_exterior_door;
pub mod van_door;
pub mod wall_crusher;
pub mod warp_pad;
pub mod warp_silo;
pub mod washer_door;
pub mod wasp_statue;
pub mod waterfall_grill;
pub mod weldar_door;
pub mod world_entry_doors;

use bt_game_core::actors::framework::{KindDataRef, KindEntry, OverlayRef, kind::ActorId};

/// The descriptor reference of a kind: the index of its overlay in
/// `overlays.us.toml` and the address of the descriptor's symbol. The offset is
/// the address less the overlays' base `0x80800000` (not relative to `.data`).
pub(crate) const fn kind_data(overlay: u16, symbol_address: u32) -> KindDataRef {
    KindDataRef {
        overlay: OverlayRef(overlay),
        offset: symbol_address - OVERLAY_BASE,
    }
}

/// Where the overlays are loaded.
const OVERLAY_BASE: u32 = 0x8080_0000;

use area51_gate::{Area51GateServices, area51_gate_kinds};
use battery::{BatteryWorld, battery_kinds};
use battery_door::{BatteryDoorServices, battery_door_kinds};
use beehive::{BeehiveServices, beehive_kinds};
use bill_drill_boulder::{BillDrillServices, bill_drill_kinds};
use bob_panel::{BobPanelServices, bob_panel_kinds};
use bounce::bounce_kinds;
use breakables::{BreakablesWorld, breakables_kinds};
use bubble_elevator::{BubbleElevatorBounds, bubble_elevator_kinds};
use canary_mary_cage::{CanaryMaryCageServices, canary_mary_cage_kinds};
use cannon::{CannonBounds, cannon_kinds};
use cauldron_energy_bars::cauldron_energy_bars_kinds;
use cauldron_keep_entry_door::{CauldronKeepEntryServices, cauldron_keep_entry_door_kinds};
use climb_base::{ClimbBaseServices, climb_base_kinds};
use colosseum_portcullis::{ColosseumPortcullisWorld, colosseum_portcullis_kinds};
use crash_mat::{CrashMatServices, crash_mat_kinds};
use crates::{CratesServices, crates_kinds};
use deflector::{DeflectorServices, deflector_kinds};
use dino_switches::{DinoSwitchesWorld, dino_switches_kinds};
use drawbridge_switches::drawbridge_switches_kinds;
use dumbwaiter_lift::{DumbwaiterWorld, dumbwaiter_lift_kinds};
use electric_fence::{ElectricFenceServices, electric_fence_kinds};
use fire_torch::{FireTorchBounds, fire_torch_kinds};
use flight_pad_switch::{FlightPadWorld, flight_pad_kinds};
use footwear::{FootwearServices, footwear_kinds};
use gold_snakehead::{GoldSnakeheadServices, gold_snakehead_kinds};
use grill_door::{GrillDoorWorld, grill_door_kinds};
use ice_cube::{IceCubeServices, ice_cube_kinds};
use lagoon_inn_blocked_wall::{LagoonInnBlockedWallServices, lagoon_inn_blocked_wall_kinds};
use link_grills::{LinkGrillsWorld, link_grills_kinds};
use move_pads::{MovePadsBounds, move_pads_kinds};
use mumbo_pad::{MumboPadFamilyWorld, mumbo_pad_kinds};
use onion_platform::{OnionPlatformBounds, onion_platform_kinds};
use perspex_box::{PerspexBoxWorld, perspex_box_kinds};
use pine_grove_door::{PineGroveDoorServices, pine_grove_door_kinds};
use roar_grill::{RoarGrillServices, roar_grill_kinds};
use shock_pad_switch::{ShockPadSwitchWorld, shock_pad_switch_kinds};
use signpost::{SignpostServices, signpost_kinds};
use split_up_pads::{SplitUpPadsBounds, split_up_pads_kinds};
use superstash::{SuperstashBounds, superstash_kinds};
use swappy::{SwappyBounds, swappy_kinds};
use wall_crusher::switch::WallCrusherSwitchWorld;
use wall_crusher::{WallCrusherWorld, wall_crusher_kinds};

use crate::actor_ids::{SLAB_DOOR, SLAB_SWITCH};
use ggm_lobby_door::ggm_lobby_door_kinds;
use ice_key_vault_door::{PuzzleDoorsServices, puzzle_doors_kinds};
use jade_snake_grove_gate::{JadeSnakeGroveGateServices, jade_snake_grove_gate_kinds};
use kickball_stadium_doors::RoundDoorsServices;
use lift_doors::{LiftDoorsWorld, lift_doors_kinds};
use lobby_door::{LobbyDoorServices, lobby_door_kinds};
use main_entrance::{EntranceSwitchesWorld, MainDoorServices, main_entrance_kinds};
use roof_doors::{RoofDoorsServices, RoofSwitchesWorld, roof_doors_kinds};
use slab_door::slab_switch::{SlabSwitchWorld, slab_switch_entry};
use slab_door::{SlabDoorWorld, slab_door_entry};
use station_doors::{StationDoorServices, StationSwitchWorld, station_doors_kinds};
use targitzan_temple::{TempleDoorsServices, targitzan_temple_kinds};
use tnt::{TntServices, tnt_kinds};
use trash_can_lid::{TrashCanLidWorld, trash_can_lid_kinds};
use warp_pad::{WarpPadBounds, warp_pad_kinds};
use warp_silo::{WarpSiloBounds, warp_silo_kinds};
use washer_door::{WasherDoorServices, washer_door_kinds};
use wasp_statue::{WaspStatueWorld, wasp_statue_kinds};
use waterfall_grill::{WaterfallGrillWorld, waterfall_grill_kinds};
use weldar_door::{WashingMachineSwitchWorld, WeldarDoorServices, weldar_door_kinds};
use world_entry_doors::{WorldEntryServices, world_entry_doors_kinds};

/// What the interactables reach, all kinds together: the union of the kinds'
/// bundles (T27). `bt_game`'s world satisfies it; an adapter implements the
/// traits of one kind's bundle.
pub trait InteractablesWorld:
    Area51GateServices
    + BillDrillServices
    + BobPanelServices
    + BatteryWorld
    + BreakablesWorld
    + BubbleElevatorBounds
    + CannonBounds
    + DinoSwitchesWorld
    + FireTorchBounds
    + JadeSnakeGroveGateServices
    + ClimbBaseServices
    + CrashMatServices
    + DeflectorServices
    + ElectricFenceServices
    + FootwearServices
    + MovePadsBounds
    + MumboPadFamilyWorld
    + OnionPlatformBounds
    + SlabDoorWorld
    + RoundDoorsServices
    + SignpostServices
    + SlabSwitchWorld
    + TempleDoorsServices
    + TntServices
    + BeehiveServices
    + CanaryMaryCageServices
    + GoldSnakeheadServices
    + IceCubeServices
    + LagoonInnBlockedWallServices
    + RoarGrillServices
    + CratesServices
    + SplitUpPadsBounds
    + SuperstashBounds
    + SwappyBounds
    + WarpPadBounds
    + WarpSiloBounds
    + WaspStatueWorld
    + FlightPadWorld
    + LinkGrillsWorld
    + PerspexBoxWorld
    + ShockPadSwitchWorld
    + WallCrusherSwitchWorld
    + WallCrusherWorld
    + WorldEntryServices
    + BatteryDoorServices
    + LiftDoorsWorld
    + LobbyDoorServices
    + MainDoorServices
    + EntranceSwitchesWorld
    + RoofDoorsServices
    + RoofSwitchesWorld
    + WasherDoorServices
    + WeldarDoorServices
    + WashingMachineSwitchWorld
    + DumbwaiterWorld
    + ColosseumPortcullisWorld
    + GrillDoorWorld
    + CauldronKeepEntryServices
    + PineGroveDoorServices
    + TrashCanLidWorld
    + WaterfallGrillWorld
    + PuzzleDoorsServices
    + StationDoorServices
    + StationSwitchWorld
{
}

impl<
    W: Area51GateServices
        + BillDrillServices
        + BobPanelServices
        + BatteryWorld
        + BreakablesWorld
        + BubbleElevatorBounds
        + CannonBounds
        + DinoSwitchesWorld
        + FireTorchBounds
        + JadeSnakeGroveGateServices
        + ClimbBaseServices
        + CrashMatServices
        + DeflectorServices
        + ElectricFenceServices
        + FootwearServices
        + MovePadsBounds
        + MumboPadFamilyWorld
        + OnionPlatformBounds
        + SlabDoorWorld
        + RoundDoorsServices
        + SignpostServices
        + SlabSwitchWorld
        + TempleDoorsServices
        + TntServices
        + BeehiveServices
        + CanaryMaryCageServices
        + GoldSnakeheadServices
        + IceCubeServices
        + LagoonInnBlockedWallServices
        + RoarGrillServices
        + CratesServices
        + SplitUpPadsBounds
        + SuperstashBounds
        + SwappyBounds
        + WarpPadBounds
        + WarpSiloBounds
        + WaspStatueWorld
        + FlightPadWorld
        + LinkGrillsWorld
        + PerspexBoxWorld
        + ShockPadSwitchWorld
        + WallCrusherSwitchWorld
        + WallCrusherWorld
        + WorldEntryServices
        + BatteryDoorServices
        + LiftDoorsWorld
        + LobbyDoorServices
        + MainDoorServices
        + EntranceSwitchesWorld
        + RoofDoorsServices
        + RoofSwitchesWorld
        + WasherDoorServices
        + WeldarDoorServices
        + WashingMachineSwitchWorld
        + DumbwaiterWorld
        + ColosseumPortcullisWorld
        + GrillDoorWorld
        + CauldronKeepEntryServices
        + PineGroveDoorServices
        + TrashCanLidWorld
        + WaterfallGrillWorld
        + PuzzleDoorsServices
        + StationDoorServices
        + StationSwitchWorld,
> InteractablesWorld for W
{
}

/// The kinds of the family, each with the actor id it is registered under
/// (the rows of the original's table of getters, `ge/markersDll.c`).
/// `bt_game` walks the lists of all families in a fixed order and fills its
/// table of kinds from them.
pub fn interactable_kinds<W: InteractablesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = Vec::new();
    kinds.extend(breakables_kinds::<W>());
    kinds.push((SLAB_SWITCH, slab_switch_entry::<W>()));
    kinds.push((SLAB_DOOR, slab_door_entry::<W>()));
    kinds.extend(fire_torch_kinds::<W>());
    kinds.extend(bubble_elevator_kinds::<W>());
    kinds.extend(cannon_kinds::<W>());
    kinds.extend(onion_platform_kinds::<W>());
    kinds.extend(mumbo_pad_kinds::<W>());
    kinds.extend(tnt_kinds::<W>());
    kinds.extend(beehive_kinds::<W>());
    kinds.extend(crates_kinds::<W>());
    kinds.extend(move_pads_kinds::<W>());
    kinds.extend(split_up_pads_kinds::<W>());
    kinds.extend(swappy_kinds::<W>());
    kinds.extend(superstash_kinds::<W>());
    kinds.extend(bill_drill_kinds::<W>());
    kinds.extend(warp_pad_kinds::<W>());
    kinds.extend(warp_silo_kinds::<W>());
    kinds.extend(dino_switches_kinds::<W>());
    kinds.extend(targitzan_temple_kinds::<W>());
    kinds.push((
        kickball_stadium_doors::STADIUM_DOOR,
        kickball_stadium_doors::stadium_door_entry(),
    ));
    kinds.push((
        colosseum_doors::COLOSSEUM_DOOR,
        colosseum_doors::colosseum_door_entry(),
    ));
    kinds.extend(jade_snake_grove_gate_kinds::<W>());
    kinds.extend(climb_base_kinds::<W>());
    kinds.extend(signpost_kinds::<W>());
    kinds.extend(footwear_kinds::<W>());
    kinds.extend(deflector_kinds::<W>());
    kinds.extend(crash_mat_kinds::<W>());
    kinds.extend(bounce_kinds::<W>());
    kinds.extend(bob_panel_kinds::<W>());
    kinds.extend(wasp_statue_kinds::<W>());
    kinds.extend(electric_fence_kinds::<W>());
    kinds.extend(area51_gate_kinds::<W>());
    kinds.extend(battery_kinds::<W>());
    kinds.extend(drawbridge_switches_kinds::<W>());
    kinds.extend(perspex_box_kinds::<W>());
    kinds.extend(shock_pad_switch_kinds::<W>());
    kinds.extend(flight_pad_kinds::<W>());
    kinds.extend(link_grills_kinds::<W>());
    kinds.extend(wall_crusher_kinds::<W>());
    kinds.extend(world_entry_doors_kinds::<W>());
    kinds.extend(cauldron_energy_bars_kinds::<W>());
    kinds.extend(lobby_door_kinds::<W>());
    kinds.extend(ggm_lobby_door_kinds::<W>());
    kinds.extend(lift_doors_kinds::<W>());
    kinds.extend(battery_door_kinds::<W>());
    kinds.extend(roof_doors_kinds::<W>());
    kinds.extend(main_entrance_kinds::<W>());
    kinds.extend(washer_door_kinds::<W>());
    kinds.extend(weldar_door_kinds::<W>());
    kinds.extend(dumbwaiter_lift_kinds::<W>());
    kinds.extend(canary_mary_cage_kinds::<W>());
    kinds.extend(gold_snakehead_kinds::<W>());
    kinds.extend(ice_cube_kinds::<W>());
    kinds.extend(lagoon_inn_blocked_wall_kinds::<W>());
    kinds.extend(roar_grill_kinds::<W>());
    kinds.extend(colosseum_portcullis_kinds::<W>());
    kinds.extend(grill_door_kinds::<W>());
    kinds.extend(waterfall_grill_kinds::<W>());
    kinds.extend(pine_grove_door_kinds::<W>());
    kinds.extend(trash_can_lid_kinds::<W>());
    kinds.extend(cauldron_keep_entry_door_kinds::<W>());
    kinds.extend(puzzle_doors_kinds::<W>());
    kinds.extend(station_doors_kinds::<W>());
    kinds
}
