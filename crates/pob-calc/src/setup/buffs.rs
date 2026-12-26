//! Effects that come and go: flasks, shrines, charges, warcries, guard skills and the like. Ported
//! from `src/Modules/CalcPerform.lua`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use pob_build::{Build, Gem, Rarity};
use pob_mods::ModType::{self, Base, Inc};
use pob_mods::{Mod, Value};

use super::data::{GameData, TableExt};
use super::items::ReadItem;
use super::{inner_mod, scale_mod};
use crate::env::Env;
use crate::round;
use crate::view::Cfg;

/// A flask in use.
pub(super) struct Flask<'a> {
    pub(super) item: ReadItem<'a>,
    /// The number of its slot.
    pub(super) slot: u32,
    pub(super) mods: Vec<Mod>,
    /// Increased effect from the flask itself.
    pub(super) effect: f64,
}

// shortcut: a flask that only recovers instantly also counts as in use; test that when recovery is ported.
/// `mergeFlasks`. `filled` has the numbers of the slots with a flask, whether it is in use or not.
pub(super) fn flasks(env: &mut Env, flasks: Vec<Flask>, filled: &BTreeSet<u32>) {
    let on_player = Some(Cfg {
        actor: Some("player"),
        ..Cfg::default()
    });
    let effect = |env: &Env, name: &str| env.player().sum(Inc, on_player, &[name]);
    let utility_off = env.player().flag(None, "UtilityFlasksDoNotApplyToPlayer");
    // The same flask twice counts once.
    let mut buffs: BTreeMap<String, Vec<Mod>> = BTreeMap::new();
    let mut conditions = Vec::new();
    if env.player().flag(None, "FlasksDoNotApplyToPlayer") {
        return;
    }
    for flask in flasks {
        let base = flask.item.base_name;
        let kind = flask.item.base.table("flask");
        let restores = |what| kind.is_some_and(|kind| kind.num(what).is_some());
        let is_utility = !restores("life") && !restores("mana");
        if is_utility && utility_off {
            continue;
        }
        let is_magic = flask.item.item.rarity == Rarity::Magic;
        let mut inc = effect(env, "FlaskEffect") + flask.effect;
        if let "Iron Flask" | "Granite Flask" | "Ruby Flask" | "Sapphire Flask" | "Topaz Flask" =
            base
        {
            inc += effect(env, &format!("{}Effect", base.replace(' ', "")));
        }
        if is_magic && is_utility {
            inc += effect(env, "MagicUtilityFlaskEffect");
        }
        let has_neighbour = [flask.slot.wrapping_sub(1), flask.slot + 1]
            .iter()
            .any(|slot| filled.contains(slot));
        if is_magic && !has_neighbour {
            inc += effect(env, "MagicFlaskNoAdjacentEffect");
        }

        conditions.push("UsingFlask".to_owned());
        conditions.push(format!("Using{}", base.replace(' ', "")));
        if restores("life") && !env.player().flag(None, "CannotRecoverLifeOutsideLeech") {
            conditions.push("UsingLifeFlask".to_owned());
        }
        if restores("mana") {
            conditions.push("UsingManaFlask".to_owned());
        }

        let key = match &flask.item.item.title {
            Some(title) if flask.item.is_unique() => title.clone(),
            _ => flask.mods.iter().map(params).collect(),
        };
        for (key, mods) in [(base.to_owned(), flask.item.buffs), (key, flask.mods)] {
            let merged = buffs.entry(key).or_default();
            for mut m in mods {
                scale_mod(&mut m, 1.0 + inc / 100.0);
                merge(merged, m);
            }
        }
    }
    for condition in conditions {
        env.player.mods.conditions.insert(condition, true);
    }
    env.player.mods.add_all(buffs.into_values().flatten());
}

/// What two modifiers have in common if only their value and source differ.
fn params(m: &Mod) -> String {
    let mut m = m.clone();
    m.value = Value::Bool(true);
    m.source = None;
    m.into_lua().to_string()
}

/// `mergeBuff`: of modifiers that only differ in their value, the larger one counts.
fn merge(merged: &mut Vec<Mod>, m: Mod) {
    let same = merged
        .iter_mut()
        .find(|other| m.mod_type != ModType::List && params(other) == params(&m));
    match same {
        Some(other) => {
            if let (Value::Number(old), Value::Number(new)) = (&other.value, &m.value)
                && new > old
            {
                *other = m;
            }
        }
        None => merged.push(m),
    }
}

/// The part of `doActorShrineBuffs` that changes life, resistances, armour and charges.
pub(super) fn shrines(env: &mut Env, before_life: bool) {
    let effect = 1.0
        + env
            .player()
            .sum(Inc, None, &["BuffEffectOnSelf", "ShrineBuffEffect"])
            / 100.0;
    type Shrine = (&'static str, &'static [(&'static str, ModType, f64)]);
    let shrines: &[Shrine] = if before_life {
        &[
            ("Massive Shrine", &[("Life", Inc, 40.0)]),
            ("Lesser Massive Shrine", &[("Life", Inc, 20.0)]),
        ]
    } else {
        &[
            (
                "Impenetrable Shrine",
                &[("Armour", Inc, 100.0), ("Evasion", Inc, 100.0)],
            ),
            (
                "Lesser Impenetrable Shrine",
                &[("Armour", Inc, 50.0), ("Evasion", Inc, 50.0)],
            ),
            (
                "Resistance Shrine",
                &[
                    ("ElementalResist", Base, 50.0),
                    ("ElementalResistMax", Base, 10.0),
                    ("ChaosResistMax", Base, 10.0),
                ],
            ),
            (
                "Lesser Resistance Shrine",
                &[
                    ("ElementalResist", Base, 25.0),
                    ("ElementalResistMax", Base, 2.0),
                    ("ChaosResistMax", Base, 2.0),
                ],
            ),
            (
                "Resonating Shrine",
                &[
                    ("PowerChargesMax", Base, 1.0),
                    ("FrenzyChargesMax", Base, 1.0),
                    ("EnduranceChargesMax", Base, 1.0),
                ],
            ),
            ("Blood Shrine of Crows", &[("ChaosResist", Base, 50.0)]),
        ]
    };
    for (shrine, mods) in shrines {
        let name = shrine.replace(" of ", "Of").replace(' ', "");
        let greater = name.strip_prefix("Lesser");
        if greater.is_some_and(|greater| env.player().condition(greater, None))
            || !env.player().condition(&name, None)
        {
            continue;
        }
        for (name, mod_type, value) in *mods {
            let source = Some((*shrine).to_owned());
            env.player
                .mods
                .add_number(*name, *mod_type, (value * effect).floor(), source);
        }
    }
}

/// `doActorCharges` for power, frenzy and endurance charges.
// shortcut: the charges that replace them only turn them off here; add their own counts when something ported uses those.
pub(super) fn charges(env: &mut Env) {
    let mut max_before = None;
    let (mut total, mut removable) = (0.0, 0.0);
    for (kind, replaced_by) in [
        ("Power", "Absorption"),
        ("Frenzy", "Affliction"),
        ("Endurance", "Brutal"),
    ] {
        let player = env.player();
        let flag = |name: String| player.flag(None, &name);
        let same_max = match kind {
            "Frenzy" => flag("MaximumFrenzyChargesIsMaximumPowerCharges".to_owned()),
            "Endurance" => flag("MaximumEnduranceChargesIsMaximumFrenzyCharges".to_owned()),
            _ => false,
        };
        let name = format!("{kind}ChargesMax");
        let max = max_before.filter(|_| same_max).unwrap_or_else(|| {
            let sum = player.sum(Base, None, &[&name]).max(0.0);
            player.override_value(None, &name).unwrap_or(sum)
        });
        max_before = Some(max);
        let min = if flag(format!("Minimum{kind}ChargesIsMaximum{kind}Charges")) {
            max
        } else {
            player
                .sum(Base, None, &[&format!("{kind}ChargesMin")])
                .max(0.0)
        };
        let mut count = 0.0;
        if flag(format!("Use{kind}Charges")) {
            let chosen = player.override_value(None, &format!("{kind}Charges"));
            count = chosen.unwrap_or(max);
        }
        count = if flag(format!("{kind}ChargesConvertTo{replaced_by}Charges")) {
            0.0
        } else {
            count.max(min.min(max))
        };
        let above_min = (count - min).max(0.0);
        if flag(format!("HaveMaximum{kind}Charges")) {
            count = max;
        }
        total += count;
        removable += above_min;
        let actor = &mut env.player;
        actor.output.insert(format!("{kind}ChargesMin"), min);
        actor.output.insert(format!("{kind}ChargesMax"), max);
        actor.output.insert(format!("{kind}Charges"), count);
        actor
            .mods
            .multipliers
            .insert(format!("{kind}Charge"), count);
        actor
            .mods
            .multipliers
            .insert(format!("Removable{kind}Charge"), above_min);
        if kind == "Power" {
            actor
                .mods
                .multipliers
                .insert("PowerChargeMax".to_owned(), max);
        }
    }
    let multipliers = &mut env.player.mods.multipliers;
    multipliers.insert("TotalCharges".to_owned(), total);
    multipliers.insert("RemovableTotalCharges".to_owned(), removable);
}

/// The part of `doActorMisc` that sets conditions and multipliers: fortification, leech and rage.
pub(super) fn misc(env: &mut Env) {
    let player = env.player();
    let base = |name: &str| player.sum(Base, None, &[name]);
    let on = |name: &str| Mod::new(name, ModType::Flag, Value::Bool(true));
    let mut added = Vec::new();
    let mut numbers = Vec::new();
    let mut conditions = Vec::new();

    let min = base("MinimumFortification");
    let granted = player.flag(None, "Fortified") || base("Multiplier:Fortification") > 0.0;
    if min > 0.0 {
        conditions.push("Fortified");
    }
    if granted || min > 0.0 {
        let max = player.override_value(None, "MaximumFortification");
        let max = max.unwrap_or_else(|| base("MaximumFortification"));
        let min = if player.condition("HaveMaxFortification", None) {
            max
        } else {
            min.min(max)
        };
        let stacks = player.override_value(None, "FortificationStacks");
        let stacks = stacks.unwrap_or(if granted { max } else { min }).min(max);
        numbers.push(("FortificationStacks", stacks));
        if stacks >= max {
            added.push(on("Condition:HaveMaximumFortification"));
        }
    }

    if player.flag(None, "CanLeechLifeOnFullLife") && !player.flag(None, "GhostReaver") {
        conditions.extend(["Leeching", "LeechingLife"]);
    }
    if player.flag(None, "CanLeechEnergyShieldOnFullEnergyShield") {
        conditions.extend(["Leeching", "LeechingEnergyShield"]);
    }

    if player.flag(None, "Condition:CanGainRage") || base("RageRegen") > 0.0 {
        let max = (base("MaximumRage") * player.more(None, &["MaximumRage"])).floor();
        let min = base("MinimumRage").min(max).max(0.0);
        let rage = base("Multiplier:RageStack").min(max).max(min);
        let effect = (rage * player.factor(None, &["RageEffect"])).floor();
        for (name, value) in [("Multiplier:Rage", rage), ("Multiplier:RageEffect", effect)] {
            added.push(Mod::new(name, Base, Value::Number(value)));
        }
        if rage == max {
            added.push(on("Condition:HaveMaximumRage"));
        }
    }
    if player.flag(None, "Scorch") {
        env.unsupported
            .borrow_mut()
            .insert("Scorch on the player".to_owned());
    }

    let numbers = numbers
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value));
    env.player.output.extend(numbers);
    env.player.mods.add_all(added);
    for name in conditions {
        env.player.mods.conditions.insert(name.to_owned(), true);
    }
}

/// `WarcryPower` in `calcs.perform`.
pub(super) fn warcry_power(env: &mut Env) {
    let player = env.player();
    let sum = player.sum(Base, None, &["WarcryPower"]);
    let mut power = player.override_value(None, "WarcryPower").unwrap_or(sum);
    if player.flag(None, "CryWolfMinimumPower") && sum < 10.0 {
        power = 10.0;
    }
    if player.flag(None, "WarcryInfinitePower") {
        power = 999_999.0;
    }
    env.player
        .mods
        .multipliers
        .insert("WarcryPower".to_owned(), power);
}

/// Skills with a buff to life, attributes, resistances, armour or evasion that is not ported.
// shortcut: a list instead of the skill data; replace it when active skills are ported.
const BUFF_SKILLS: [&str; 17] = [
    "Ancestral Cry",
    "Defiance Banner",
    "Determination",
    "Divine Sentinel",
    "Grace",
    "Purity of Elements",
    "Purity of Fire",
    "Purity of Ice",
    "Purity of Lightning",
    "Seismic Cry",
    "Summon Chaos Golem",
    "Summon Stone Golem",
    "Vaal Impurity of Fire",
    "Vaal Impurity of Ice",
    "Vaal Impurity of Lightning",
    "Vaal Molten Shell",
    "Vengeful Cry",
];

const GUARD_SKILLS: [&str; 6] = [
    "Arcane Cloak",
    "Bone Armour",
    "Immortal Call",
    "Molten Shell",
    "Steelskin",
    "Vaal Molten Shell",
];

/// The enabled gems of the build.
pub(super) fn enabled_gems(build: &Build) -> impl Iterator<Item = &Gem> {
    let set = build
        .skill_sets
        .iter()
        .find(|set| set.id == build.active_skill_set);
    let groups = set.into_iter().flat_map(|set| &set.groups);
    let gems = groups
        .filter(|group| group.enabled)
        .flat_map(|group| &group.gems);
    gems.filter(|gem| gem.enabled)
}

/// Adds the buffs of skills. Only the armour of Molten Shell is ported.
pub(super) fn skills(data: &GameData, build: &Build, env: &mut Env) -> Result<(), String> {
    let mut shells = Vec::new();
    for gem in enabled_gems(build).filter(|gem| gem.enable_global1) {
        let name = gem.name.as_str();
        if name == "Molten Shell" {
            shells.push(molten_shell(data, gem)?);
        } else if BUFF_SKILLS.contains(&name) {
            env.unsupported.borrow_mut().insert(format!("skill {name}"));
        }
        if GUARD_SKILLS.contains(&name) {
            let conditions = &mut env.player.mods.conditions;
            conditions.insert("AffectedByGuardSkill".to_owned(), true);
            conditions.insert(format!("AffectedBy{}", name.replace(' ', "")), true);
            if !name.starts_with("Vaal") {
                conditions.insert("AffectedByNonVaalGuardSkill".to_owned(), true);
            }
        }
    }
    if let Some(armour) = shells.into_iter().reduce(f64::max) {
        let effects = ["BuffEffect", "BuffEffectOnSelf", "BuffEffectOnPlayer"];
        let player = env.player();
        let effect = (1.0 + player.sum(Inc, None, &effects) / 100.0)
            * player.more(None, &["BuffEffect", "BuffEffectOnSelf"]);
        let mut m = Mod::new("Armour", Base, Value::Number(armour));
        m.source = Some("Skill:MoltenShell".to_owned());
        scale_mod(&mut m, effect);
        env.player.mods.add(m);
    }
    Ok(())
}

/// The auras that modifiers grant to the player and allies, without a skill.
pub(super) fn extra_auras(env: &mut Env) {
    let player = env.player();
    let names = ["BuffEffectOnSelf", "AuraEffectOnSelf"];
    let effect = player.factor(None, &names);
    let allies_only = player.flag(None, "AlliesAurasCannotAffectSelf");
    let mut added = Vec::new();
    for (value, _) in player.tabulate(ModType::List, None, &["ExtraAura"]) {
        let Value::Table(aura) = value else {
            continue;
        };
        let on = |name: &str| aura.get(name) == Some(&Value::Bool(true));
        if on("onlyAllies") || (on("fromAllies") && allies_only) {
            continue;
        }
        if let Some(mut m) = inner_mod(&aura) {
            scale_mod(&mut m, effect);
            added.push(m);
        }
    }
    env.player.mods.add_all(added);
}

/// The armour from Molten Shell at the level of the gem, from `calcLib.buildSkillInstanceStats`.
// shortcut: modifiers to the level of the gem do not count; add them with active skills.
fn molten_shell(data: &GameData, gem: &Gem) -> Result<f64, String> {
    let path = data.source.join("Data/Skills/act_str.lua");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let level = gem.level.unwrap_or(1);
    let find = || {
        let number_after = |text: &str, key: &str| -> Option<f64> {
            let (_, rest) = text.split_once(key)?;
            rest.split(',').next()?.trim().parse().ok()
        };
        let (_, skill) = text.split_once("skills[\"MoltenShell\"] = {")?;
        let (_, levels) = skill.split_once("levels = {")?;
        let row = levels.lines().map(str::trim);
        let row = row
            .take_while(|row| *row != "},")
            .find_map(|row| row.strip_prefix(&format!("[{level}] = {{")))?;
        let stat = number_after(&format!("={row}"), "=")?;
        let above_first = number_after(row, "levelRequirement =")? - 1.0;
        let growth = 1.0 + number_after(skill, "incrementalEffectiveness =")?;
        let at_level = 3.885_209 + 0.360_246 * above_first;
        let base = number_after(skill, "baseEffectiveness =")?;
        Some(round(at_level * base * growth.powf(above_first) * stat))
    };
    find().ok_or_else(|| format!("{}: no level {level} of Molten Shell", path.display()))
}
