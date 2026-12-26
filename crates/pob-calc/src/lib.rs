//! Calculations ported from the Lua modules `ModStore`, `ModDB`, `CalcPerform`
//! and `CalcDefence`.
//!
//! An [`Env`] holds the player and the enemy. [`View`] totals the modifiers of
//! one of them. [`attributes`], [`life_mana`], [`resistances`] and [`armour`]
//! are the calculation steps, run in that order on the player. Each writes its
//! results to `env.player.output`. [`setup::calculate`] runs all of it from a
//! saved build.

mod defence;
mod env;
mod life;
pub mod setup;
mod view;

pub use defence::{armour, resistances};
pub use env::{Actor, ArmourData, Env, ModDb};
pub use life::{attributes, life_mana};
pub use view::{Cfg, View};

/// `round` in `src/Modules/Common.lua`. Halves round up, also below zero.
fn round(n: f64) -> f64 {
    (n + 0.5).floor()
}
