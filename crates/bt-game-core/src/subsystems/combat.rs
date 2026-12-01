//! Damage rules between actors.
//!
//! Nothing is ported here yet but the service trait [`CombatWorld`], with the
//! one method the collision's area hits call (wave 4b's step
//! `rest_collision_volumes`, D-4b-5). The TUs this module receives are listed
//! under `bt_game::subsystems::combat` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod freeze;
pub mod hit_table;
pub mod homing;

use crate::actors::framework::markers::MarkerId;

/// Up-calls into `subsystems::combat` (4d's F17, group L9, which completes
/// the trait with `apply_hit` and the hit table's methods).
pub trait CombatWorld {
    /// Matches an attacker and a target against the hit table and sends the
    /// hit to both markers; `false` without a row (`_glhittableDll_entrypoint_1`;
    /// the plan of L9 names it `resolve_hit`). The attacker is `None` where the
    /// original passes NULL (`func_80109C20`, which has no caller in the game).
    /// `g2/collision_volumes.md` F17 to F20, step `rest_collision_volumes`,
    /// D-4b-5; owner: 4d L9.
    fn resolve_hit(&mut self, attacker: Option<MarkerId>, target: MarkerId) -> bool;

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `func_80108F08`. Applies a matched hit to an actor: the health counter, the knock back, the reactions, the drop (4a §15).
    fn apply_hit(
        &mut self,
        victim: crate::actors::framework::markers::MarkerId,
        attacker: crate::actors::framework::markers::MarkerId,
        hit: crate::subsystems::combat::hit_table::HitMatch,
    );
    /// `_glhittableDll_entrypoint_0`. Builds the index from a marker's kind to its row of the hit table.
    fn init_hit_table(&mut self);
    /// `_glhittableDll_entrypoint_4`. The first rule of the target's row that matches the attacker.
    fn match_hit(
        &mut self,
        attacker: crate::actors::framework::markers::MarkerId,
        target: crate::actors::framework::markers::MarkerId,
    ) -> crate::subsystems::combat::hit_table::HitMatch;
    /// `_glhittableDll_entrypoint_3`. The same with a match the caller has.
    fn resolve_matched_hit(
        &mut self,
        attacker: crate::actors::framework::markers::MarkerId,
        target: crate::actors::framework::markers::MarkerId,
        hit: crate::subsystems::combat::hit_table::HitMatch,
    ) -> bool;
    /// `_glhittableDll_entrypoint_5`. The player's response to a hit, with the row's default (L9's name; P2-116).
    fn hit_player_response(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_6`. The health counter a hit works on (0 to 2).
    fn hit_health_counter(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_7`. A hit's knock back (5b-1's addition; P2-116).
    fn hit_knock_back(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_8`. The damage a hit does to a player (L9's name; P2-116).
    fn hit_player_damage(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_9`. A hit's damage.
    fn hit_damage(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_10`. A hit's reward (5b-1's addition; P2-116).
    fn hit_reward(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `func_8010A430`. Whether a beaten actor drops its reward (5b-1's addition; P2-116).
    fn drops_reward(&mut self, actor: crate::actors::framework::array::ActorIndex) -> bool;
    /// `_sumissilehome_entrypoint_5`. A frame's search for a target along the projectile's velocity: an actor of the tracked kind in a cone of a length and a radius, or a player in range (the velocity is the holder's state; P2-117).
    fn search_homing_target(
        &mut self,
        projectile: crate::actors::framework::array::ActorIndex,
        homing: &mut crate::subsystems::combat::homing::Homing,
        velocity: &bt_core::math::vec3::Vec3,
        length: f32,
        radius: f32,
    );
    /// `_sumissilehome_entrypoint_6`. Turns the projectile's velocity towards its target, at once or by the turn rate (P2-117).
    fn steer_homing(
        &mut self,
        projectile: crate::actors::framework::array::ActorIndex,
        homing: &mut crate::subsystems::combat::homing::Homing,
        velocity: &mut bt_core::math::vec3::Vec3,
    );
    /// `_sufreezy_entrypoint_4`. Shatters an ice block: sound, pieces, damage around it (P: `pieces`).
    fn shatter_ice_block(
        &mut self,
        block: crate::actors::framework::markers::MarkerId,
        pieces: i32,
    );
}
