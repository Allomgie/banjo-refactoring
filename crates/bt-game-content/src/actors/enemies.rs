//! Enemies, and the enemy AI they share.
//!
//! [`ai`] holds the shared AI libraries. The TUs this module receives are listed under
//! `bt_game::actors::enemies` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`. The family's list of
//! kinds is [`enemy_kinds`].

pub mod ai;
pub mod armoured_caveman;
pub mod baddy_2d;
pub mod bigfoot;
pub mod biggafoot;
pub mod boxing_glove;
pub mod crystal_baddie;
pub mod eyeball_plant;
pub mod fairground_worker;
pub mod fire_imp;
pub mod gargoyle;
pub mod goblin;
pub mod hillbilly;
pub mod lava_hand;
pub mod lil_terry;
pub mod minjo;
pub mod piranha;
pub mod pirate;
pub mod stomping_plains_foot;
pub mod stone_dart_gun;
pub mod tdl_dinosaur;
pub mod tnt_box;
pub mod wall_snake;
pub mod warrior;
pub mod zubba;

use armoured_caveman::{ArmouredCavemanWorld, armoured_caveman_kinds};
use baddy_2d::{Baddy2dWorld, baddy_2d_kinds};
use bigfoot::bigfoot_kinds;
use biggafoot::{BiggafootWorld, biggafoot_kinds};
use boxing_glove::{BoxingGloveWorld, boxing_glove_kinds};
use bt_game_core::actors::framework::{KindEntry, kind::ActorId};
use crystal_baddie::{CrystalBaddieWorld, crystal_baddie_kinds};
use eyeball_plant::{EyeballPlantWorld, eyeball_plant_kinds};
use fairground_worker::{FairgroundWorkerWorld, fairground_worker_kinds};
use fire_imp::{FireImpWorld, fire_imp_kinds};
use gargoyle::{GargoyleWorld, gargoyle_kinds};
use goblin::{GoblinWorld, goblin_kinds};
use hillbilly::{HillbillyWorld, hillbilly_kinds};
use lava_hand::{LavaHandWorld, lava_hand_kinds};
use lil_terry::lil_terry_kinds;
use minjo::{MinjoWorld, minjo_kinds};
use piranha::{PiranhaWorld, piranha_kinds};
use pirate::pirate_kinds;
use stomping_plains_foot::{StompingPlainsFootWorld, stomping_plains_foot_kinds};
use stone_dart_gun::{StoneDartGunWorld, stone_dart_gun_kinds};
use tdl_dinosaur::{DinosaurWorld, tdl_dinosaur_kinds};
use tnt_box::{TntBoxWorld, tnt_box_kinds};
use wall_snake::{WallSnakeWorld, wall_snake_kinds};
use warrior::warrior_kinds;
use zubba::{ZubbaWorld, zubba_kinds};

/// What the kinds of the family need of the world.
pub trait EnemiesWorld:
    ArmouredCavemanWorld
    + BiggafootWorld
    + BoxingGloveWorld
    + CrystalBaddieWorld
    + EyeballPlantWorld
    + FireImpWorld
    + GargoyleWorld
    + LavaHandWorld
    + MinjoWorld
    + PiranhaWorld
    + StompingPlainsFootWorld
    + StoneDartGunWorld
    + TntBoxWorld
    + FairgroundWorkerWorld
    + GoblinWorld
    + HillbillyWorld
    + Baddy2dWorld
    + DinosaurWorld
    + WallSnakeWorld
    + ZubbaWorld
{
}

impl<W> EnemiesWorld for W where
    W: ArmouredCavemanWorld
        + BiggafootWorld
        + BoxingGloveWorld
        + CrystalBaddieWorld
        + EyeballPlantWorld
        + FireImpWorld
        + GargoyleWorld
        + LavaHandWorld
        + MinjoWorld
        + PiranhaWorld
        + StompingPlainsFootWorld
        + StoneDartGunWorld
        + TntBoxWorld
        + FairgroundWorkerWorld
        + GoblinWorld
        + HillbillyWorld
        + Baddy2dWorld
        + DinosaurWorld
        + WallSnakeWorld
        + ZubbaWorld
{
}

/// The kinds of the family, each with the actor id it is registered under (the rows of the
/// original's table of getters, `ge/markersDll.c`).
pub fn enemy_kinds<W: EnemiesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = gargoyle_kinds::<W>();
    kinds.extend(armoured_caveman_kinds::<W>());
    kinds.extend(biggafoot_kinds::<W>());
    kinds.extend(boxing_glove_kinds::<W>());
    kinds.extend(crystal_baddie_kinds::<W>());
    kinds.extend(eyeball_plant_kinds::<W>());
    kinds.extend(lava_hand_kinds::<W>());
    kinds.extend(minjo_kinds::<W>());
    kinds.extend(piranha_kinds::<W>());
    kinds.extend(stomping_plains_foot_kinds::<W>());
    kinds.extend(tnt_box_kinds::<W>());
    kinds.extend(stone_dart_gun_kinds::<W>());
    kinds.extend(wall_snake_kinds::<W>());
    kinds.extend(bigfoot_kinds::<W>());
    kinds.extend(fairground_worker_kinds::<W>());
    kinds.extend(goblin_kinds::<W>());
    kinds.extend(hillbilly_kinds::<W>());
    kinds.extend(baddy_2d_kinds::<W>());
    kinds.extend(pirate_kinds::<W>());
    kinds.extend(tdl_dinosaur_kinds::<W>());
    kinds.extend(warrior_kinds::<W>());
    kinds.extend(lil_terry_kinds::<W>());
    kinds.extend(zubba_kinds::<W>());
    kinds.extend(fire_imp_kinds::<W>());
    kinds
}
