//! Modifier types and the pre-parsed modifier cache.
//!
//! A [`Mod`] is one parsed modifier, as built by `modLib.createMod` in
//! `src/Modules/ModTools.lua`. [`ModCache`] holds the modifiers that the Lua
//! parser produced for each known item or passive text line, as stored in
//! `src/Data/ModCache.lua`.

mod cache;
pub mod lua;
mod modifier;
pub mod tag;

pub use cache::{ModCache, ParsedLine};
pub use modifier::{Mod, ModType, Value};
pub use tag::Tag;
