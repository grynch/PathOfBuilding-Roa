use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

use pob_mods::{Mod, ModType, Value};

use crate::view::View;

/// Modifiers grouped by name, in the order they were added.
///
/// Lua databases can have a parent database. Those of the player and the enemy
/// do not, so there is no parent here yet.
#[derive(Debug, Clone, Default)]
pub struct ModDb {
    mods: HashMap<String, Vec<Mod>>,
    pub conditions: HashMap<String, bool>,
    pub multipliers: HashMap<String, f64>,
}

impl ModDb {
    pub fn add(&mut self, m: Mod) {
        self.mods.entry(m.name.clone()).or_default().push(m);
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.mods.keys().map(String::as_str)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Mod> {
        self.mods.values().flatten()
    }

    pub(crate) fn add_all(&mut self, mods: impl IntoIterator<Item = Mod>) {
        mods.into_iter().for_each(|m| self.add(m));
    }

    pub(crate) fn add_number(
        &mut self,
        name: impl Into<String>,
        mod_type: ModType,
        value: f64,
        source: Option<String>,
    ) {
        let mut m = Mod::new(name, mod_type, Value::Number(value));
        m.source = source;
        self.add(m);
    }

    pub(crate) fn named(&self, name: &str) -> &[Mod] {
        self.mods.get(name).map_or(&[], Vec::as_slice)
    }
}

/// Base defences of an equipped item, after its local modifiers.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArmourData {
    pub armour: f64,
    pub evasion: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Actor {
    pub mods: ModDb,
    /// Results so far. Modifiers can scale with any of them.
    pub output: HashMap<String, f64>,
    /// Keyed by slot name, for the equipped items that have base defences.
    pub armour_data: HashMap<String, ArmourData>,
    /// Set if a weapon counts as all one-handed melee types (Varunastra). Says
    /// for each `Using...` condition whether that weapon was what added it.
    pub all_one_handed: Option<HashMap<String, bool>>,
}

#[derive(Debug, Default)]
pub struct Env {
    pub player: Actor,
    pub enemy: Actor,
    /// Rules that a calculation reached but that are not ported. They count as
    /// not applying, so a result is only reliable while this is empty.
    pub unsupported: RefCell<BTreeSet<String>>,
    /// The modifier lines of the build that were left out because their meaning is not known. Those
    /// that can change the results are in `unsupported` too.
    pub unread_lines: BTreeSet<String>,
    /// The conditions and multipliers that are off or zero if they have no value, as
    /// `Condition:X` and `Multiplier:X`. Any other one without a value is unsupported. `None`
    /// means that every value that matters is there.
    pub known: Option<HashSet<String>>,
}

impl Env {
    pub fn player(&self) -> View<'_> {
        View::player(self)
    }
}
