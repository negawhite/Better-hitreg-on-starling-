//! Starling port of BetterHitreg by Jass (Apache-2.0). Modified: rewritten in Rust.
//! UNTESTED DRAFT, step 1: check that the attack hook compiles.
//! The hook signature below is a guess based on the template's login hook.
use mod_api::{self, AttackEntityEvent, Hooks, ServerHost};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    /// Fires when a player attacks an entity. Instant hit sound goes here next.
    fn attack_entity(&self, _host: &mut dyn ServerHost, _event: &mut AttackEntityEvent<'_>) {}
}
