//! Turns a saved build into the modifiers of the player. Ported from `src/Modules/CalcSetup.lua` and
//! the steps of `src/Modules/CalcPerform.lua` up to the defences.

mod buffs;
mod config;
mod data;
mod items;
mod lines;
mod text;
mod tree;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use pob_build::{Build, ConfigValue, ItemSet, Rarity, Spec};
use pob_mods::ModType::{Base, Flag, Inc, List};
use pob_mods::tag::{Condition, Multiplier, Tag};
use pob_mods::{Mod, ModType, Value};

pub use data::GameData;

use crate::env::Env;
use crate::{armour, attributes, life_mana, resistances, round};
use buffs::Flask;
use data::TableExt;
use items::{Jewel, ReadItem};
use lines::Parsed;
use tree::{Kind, Tree, set_source};

/// What a build uses that is not ported.
#[derive(Debug, Clone, Default)]
struct Gaps {
    /// Modifier lines without a known meaning.
    lines: BTreeSet<String>,
    rules: BTreeSet<String>,
}

impl Gaps {
    fn extend(&mut self, other: &Gaps) {
        self.lines.extend(other.lines.iter().cloned());
        self.rules.extend(other.rules.iter().cloned());
    }

    /// Lists all of it in `env`. Only a line that names something the calculations use makes the
    /// results unreliable.
    fn report(self, env: &mut Env) {
        const USED: [&str; 14] = [
            "all attributes",
            "armour",
            "defences",
            "dexterity",
            "effect of",
            "evasion",
            "fortif",
            "intelligence",
            "life",
            "mana",
            "maximum",
            "passive",
            "resist",
            "strength",
        ];
        const NOT_USED: [&str; 6] = [
            "leeched as",
            "life gained",
            "mana cost",
            "mana reserv",
            "nearby enemies",
            "enemies you hit",
        ];
        let used = |line: &&String| {
            let line = line.to_lowercase();
            let has = |names: &[&str]| names.iter().any(|name| line.contains(name));
            has(&USED) && !has(&NOT_USED)
        };
        let used = self.lines.iter().filter(used).cloned();
        env.unsupported.get_mut().extend(used.chain(self.rules));
        env.unread_lines = self.lines;
    }
}

/// Calculates life, resistances and armour of a saved build. `env.player.output` has the results,
/// which are only reliable while `env.unsupported` is empty.
pub fn calculate(data: &GameData, build: &Build) -> Result<Env, String> {
    let mut gaps = Gaps::default();
    let mut env = Env::default();
    base_values(data, build, &mut env, &mut gaps)?;
    let spec = active_spec(build)?;
    let mut setup = Setup {
        data,
        build,
        env,
        gaps,
        keystones: HashSet::new(),
    };
    setup.known_names();

    let items = setup.read_items(spec);
    let mut jewels = BTreeMap::new();
    for id in spec.jewels.values() {
        if let Some((item, _)) = items.get(id)
            && let Some(jewel) = &item.jewel
        {
            jewels.insert(*id, jewel.clone());
        }
    }
    let mut tree = Tree::load(data, spec)?;
    tree.allocate(spec, &jewels);
    for (name, value) in ["Str", "Dex", "Int"].into_iter().zip(tree.attributes) {
        let source = Some("Base".to_owned());
        setup.env.player.mods.add_number(name, Base, value, source);
    }
    if !spec.overrides.is_empty() {
        setup.gaps.rules.insert("tattoos".to_owned());
    }
    setup.count_passives(&tree);
    let flasks = setup.add_items(&tree, items);
    setup.add_passives(&mut tree, &jewels);
    setup.merge_keystones(&tree);
    setup.report_unported();

    let Setup { env, .. } = &mut setup;
    buffs::warcry_power(env);
    if env.player().condition("AlchemistsGenius", None) {
        let effect = 1.0 + env.player().sum(Inc, None, &["BuffEffectOnSelf"]) / 100.0;
        env.player
            .mods
            .add_number("FlaskEffect", Inc, (10.0 * effect).floor(), None);
    }
    let filled = flasks.iter().map(|(flask, _)| flask.slot).collect();
    let in_use = flasks.into_iter().filter(|(_, active)| *active);
    buffs::flasks(env, in_use.map(|(flask, _)| flask).collect(), &filled);
    setup.merge_keystones(&tree);

    let Setup { env, .. } = &mut setup;
    buffs::shrines(env, true);
    attributes(env);
    life_mana(env);
    buffs::shrines(env, false);
    buffs::charges(env);
    buffs::skills(data, build, env)?;
    buffs::extra_auras(env);
    setup.merge_keystones(&tree);

    let Setup { mut env, gaps, .. } = setup;
    for (slot, armour) in env.player.armour_data.clone() {
        for (name, value) in [("Armour", armour.armour), ("Evasion", armour.evasion)] {
            let ignored = env.player().flag(None, &format!("GainNo{name}From{slot}"));
            let value = if ignored { 0.0 } else { value };
            env.player.output.insert(format!("{name}On{slot}"), value);
        }
    }
    buffs::charges(&mut env);
    buffs::misc(&mut env);
    resistances(&mut env);
    armour(&mut env);
    gaps.report(&mut env);
    Ok(env)
}

fn active_spec(build: &Build) -> Result<&Spec, String> {
    let spec = build
        .active_spec
        .checked_sub(1)
        .and_then(|index| build.specs.get(index));
    spec.ok_or_else(|| "the build has no active passive tree".to_owned())
}

/// The modifiers that every character has, and the choices on the configuration tab.
fn base_values(
    data: &GameData,
    build: &Build,
    env: &mut Env,
    gaps: &mut Gaps,
) -> Result<(), String> {
    let constant = |name: &str| {
        let value = data.character.get(name).copied();
        value.ok_or_else(|| format!("no character constant {name}"))
    };
    for actor in [&mut env.player, &mut env.enemy] {
        for condition in ["Buffed", "Combat", "Effective"] {
            actor.mods.conditions.insert(condition.to_owned(), true);
        }
    }
    let level = f64::from(build.level.clamp(1, 100));
    let mods = &mut env.player.mods;
    mods.multipliers.insert("Level".to_owned(), level);

    let base = |name: &str, value: f64| {
        let mut m = Mod::new(name, Base, Value::Number(value));
        m.source = Some("Base".to_owned());
        m
    };
    let per_level = |name: &str, value: f64, first: f64| {
        let mut m = base(name, value);
        let level = Multiplier {
            var: Some("Level".to_owned()),
            base: Some(first),
            ..Multiplier::default()
        };
        m.tags.push(level.into());
        m
    };
    let max_resist = constant("base_maximum_all_resistances_%")?;
    for element in ["Fire", "Cold", "Lightning", "Chaos"] {
        mods.add(base(&format!("{element}ResistMax"), max_resist));
        mods.add(base(&format!("Totem{element}ResistMax"), max_resist));
        let penalty = match build.config.inputs.get("resistancePenalty") {
            Some(ConfigValue::Number(penalty)) => *penalty,
            _ => -60.0,
        };
        mods.add(base(&format!("{element}Resist"), penalty));
        let totem = if element == "Chaos" { 20.0 } else { 40.0 };
        mods.add(base(&format!("Totem{element}Resist"), totem));
    }
    mods.add(per_level("Life", constant("life_per_level")?, 38.0));
    mods.add(per_level("Mana", constant("mana_per_level")?, 34.0));
    for (name, value) in [
        ("Evasion", "base_evasion_rating"),
        ("PowerChargesMax", "max_power_charges"),
        ("FrenzyChargesMax", "max_frenzy_charges"),
        ("EnduranceChargesMax", "max_endurance_charges"),
        ("MaximumRage", "maximum_rage"),
        ("MaximumFortification", "base_max_fortification"),
    ] {
        mods.add(base(name, constant(value)?));
    }
    // A flag that a condition of the same name turns on, or that another one turns off.
    for (name, condition, neg) in [
        ("Fortified", "Fortified", false),
        ("Scorch", "Scorched", false),
        ("Condition:BloodStance", "SandStance", true),
    ] {
        let mut m = Mod::new(name, Flag, Value::Bool(true));
        m.source = Some("Base".to_owned());
        let condition = Condition {
            var: Some(condition.to_owned()),
            neg,
            ..Condition::default()
        };
        m.tags.push(condition.into());
        mods.add(m);
    }

    let choice = |name: &str| match build.config.inputs.get(name) {
        Some(ConfigValue::Text(choice)) => choice.as_str(),
        _ => "None",
    };
    let bandit = match choice("bandit") {
        "Alira" => Some(("ElementalResist", 15.0)),
        "Oak" => Some(("Life", 40.0)),
        _ => None,
    };
    if let Some((name, value)) = bandit {
        mods.add_number(name, Base, value, Some("Bandit".to_owned()));
    }
    for god in [choice("pantheonMajorGod"), choice("pantheonMinorGod")] {
        let souls = data.pantheons.table(god).and_then(|god| god.table("souls"));
        let souls: Vec<_> = souls.into_iter().flat_map(tables).collect();
        let name = souls
            .first()
            .and_then(|soul| soul.text("name"))
            .unwrap_or(god);
        for line in souls
            .iter()
            .filter_map(|soul| soul.table("mods"))
            .flat_map(tables)
        {
            let line = line.text("line").unwrap_or_default();
            mods.add_all(parse(data, line, &format!("Pantheon:{name}"), gaps));
        }
    }
    config::apply(&data.config_options, &build.config, env, gaps);
    for block in &build.config.custom_mods {
        for line in block.lines().map(str::trim).filter(|line| !line.is_empty()) {
            env.player.mods.add_all(parse(data, line, "Custom", gaps));
        }
    }
    Ok(())
}

fn tables(list: &pob_mods::lua::Table) -> impl Iterator<Item = &pob_mods::lua::Table> {
    list.values().filter_map(|value| match value {
        pob_mods::lua::LuaValue::Table(table) => Some(table),
        _ => None,
    })
}

fn parse(data: &GameData, line: &str, source: &str, gaps: &mut Gaps) -> Vec<Mod> {
    match data.lines.parse(line) {
        Parsed::Mods(mut mods) => {
            mods.iter_mut().for_each(|m| set_source(m, source));
            mods
        }
        Parsed::NotUnderstood => Vec::new(),
        Parsed::Unknown => {
            gaps.lines.insert(line.to_owned());
            Vec::new()
        }
    }
}

/// Conditions that steps which are not ported can turn on: the main skill, reservation, buffs of
/// skills, ailments and minions. Some can also be chosen, and then they have a value.
const NOT_WORKED_OUT: [&str; 32] = [
    "Adrenaline",
    "AttackedRecently",
    "Burning",
    "CanApplyColdExposure",
    "CanApplyFireExposure",
    "CanApplyLightningExposure",
    "CanInflictBrittle",
    "CanInflictSap",
    "CanInflictScorch",
    "CanWither",
    "CastSpellRecently",
    "Channelling",
    "Chilled",
    "CritInPast8Sec",
    "DetonatedMinesRecently",
    "Elusive",
    "HaveDamageableMinion",
    "HaveTotem",
    "HitRecently",
    "HitSpellRecently",
    "LowLife",
    "LowMana",
    "Onslaught",
    "Poisoned",
    "Shocked",
    "SummonedTotemRecently",
    "TotemsHitRecently",
    "TotemsSpellHitRecently",
    "TriggeredTrapsRecently",
    "UsedMinionSkillRecently",
    "UsedMovementSkillRecently",
    "UsedVaalSkillRecently",
];

/// Conditions about the equipment that [`Setup::equipment_conditions`] turns on.
const EQUIPMENT: [&str; 27] = [
    "DualWielding",
    "DualWieldingClaws",
    "DualWieldingDaggers",
    "OffHandIsEmpty",
    "Unarmed",
    "Unencumbered",
    "UsingAxe",
    "UsingBody Armour",
    "UsingBoots",
    "UsingBow",
    "UsingClaw",
    "UsingDagger",
    "UsingFishing",
    "UsingFlask",
    "UsingGloves",
    "UsingHelmet",
    "UsingLifeFlask",
    "UsingMace",
    "UsingManaFlask",
    "UsingMeleeWeapon",
    "UsingOneHandedWeapon",
    "UsingShield",
    "UsingStaff",
    "UsingSword",
    "UsingTwoHandedWeapon",
    "UsingWand",
    "WieldingDifferentWeaponTypes",
];

/// Modifiers whose effect on other modifiers is not ported.
const NOT_PORTED: [&str; 11] = [
    "DisableWeapons",
    "EffectOfBonusesFromBoots",
    "EffectOfBonusesFromGloves",
    "EffectOfBonusesFromQuiver",
    "ExtraJewelFunc",
    "GrantReservedLifeAsAura",
    "GrantReservedManaAsAura",
    "GrantedAscendancyNode",
    "MinionLifeAppliesToPlayer",
    "ManaIncreasedByOvercappedLightningRes",
    "NodeModifier",
];

struct Setup<'a> {
    data: &'a GameData,
    build: &'a Build,
    env: Env,
    gaps: Gaps,
    /// The keystones whose modifiers are already there.
    keystones: HashSet<String>,
}

type Items<'a> = HashMap<u32, (ReadItem<'a>, Gaps)>;

impl<'a> Setup<'a> {
    /// Lists the conditions and multipliers that have no value unless the setup gives them one.
    fn known_names(&mut self) {
        let mut known = HashSet::new();
        for kind in ["Condition:", "Multiplier:"] {
            for text in self.data.config_options.split(&format!("\"{kind}")).skip(1) {
                let name = text.split('"').next().unwrap_or_default();
                known.insert(format!("{kind}{name}"));
            }
        }
        // Modifier lines can also set them. The modifiers of the build show whether one does.
        known.extend(
            self.data
                .lines
                .names()
                .filter(|name| name.contains(':'))
                .map(str::to_owned),
        );
        for name in NOT_WORKED_OUT {
            known.remove(&format!("Condition:{name}"));
        }
        for name in ["SummonedMinion", "PermanentMinion", "NonVaalSummonedMinion"] {
            known.remove(&format!("Multiplier:{name}"));
        }
        for name in EQUIPMENT {
            known.insert(format!("Condition:{name}"));
        }
        for (name, base) in &self.data.bases {
            let name = name.replace(' ', "");
            let names = match base.text("type") {
                Some("Flask") => [
                    format!("Condition:Using{name}"),
                    format!("Condition:Have{name}"),
                ],
                Some("Ring") => [format!("Multiplier:{name}Equipped"), String::new()],
                Some("Jewel") => [
                    format!("Condition:Have{name}"),
                    format!("Multiplier:{name}"),
                ],
                _ => continue,
            };
            known.extend(names);
        }
        for name in [
            "Condition:LeechingLife",
            "Condition:LeechingEnergyShield",
            "Condition:AffectedByGuardSkill",
            "Condition:AffectedByNonVaalGuardSkill",
            "Condition:HaveMaximumFortification",
            "Condition:HaveMaxFortification",
            "Condition:HaveMaximumRage",
            "Multiplier:Rage",
            "Multiplier:RageEffect",
            "Multiplier:Fortification",
            "Multiplier:GrandSpectrum",
            "Multiplier:AbyssJewel",
            "Multiplier:AbyssJewelType",
        ] {
            known.insert(name.to_owned());
        }
        for name in [
            "Notable",
            "Keystone",
            "Mastery",
            "MasteryType",
            "LifeMastery",
        ] {
            known.insert(format!("Multiplier:Allocated{name}"));
        }
        let mods = &mut self.env.player.mods;
        for name in INFLUENCED {
            mods.multipliers.insert(format!("{name}Item"), 0.0);
            mods.multipliers.insert(format!("Non{name}Item"), 0.0);
        }
        for name in ["UniqueItem", "RareItem", "MagicItem", "NormalItem"] {
            mods.multipliers.insert(name.to_owned(), 0.0);
            for slot in SLOTS {
                mods.conditions.insert(format!("{name}In{slot}"), false);
            }
        }
        mods.multipliers.insert("ShaperOrElderItem".to_owned(), 0.0);
        self.env.known = Some(known);
    }

    fn item_set(&self) -> Option<&'a ItemSet> {
        let sets = &self.build.item_sets;
        sets.iter()
            .find(|set| set.id == self.build.active_item_set)
            .or(sets.first())
    }

    /// Reads the equipped items and the jewels on the tree, each with its unknown lines.
    fn read_items(&self, spec: &Spec) -> Items<'a> {
        let slots = self
            .item_set()
            .into_iter()
            .flat_map(|set| set.slots.values());
        let used: HashSet<u32> = slots
            .map(|slot| slot.item_id)
            .chain(spec.jewels.values().copied())
            .collect();
        let items = self
            .build
            .items
            .iter()
            .filter(|item| used.contains(&item.id));
        items
            .filter_map(|item| {
                let mut gaps = Gaps::default();
                let read = ReadItem::read(self.data, item, &mut gaps)?;
                Some((item.id, (read, gaps)))
            })
            .collect()
    }

    fn count_passives(&mut self, tree: &Tree) {
        let nodes = || tree.allocated.iter().map(|id| &tree.nodes[id]);
        let count = |kind| nodes().filter(|node| node.kind == kind).count();
        let masteries: Vec<&str> = nodes()
            .filter(|node| node.kind == Kind::Mastery)
            .map(|node| node.name.as_str())
            .collect();
        let life = masteries
            .iter()
            .filter(|name| **name == "Life Mastery")
            .count();
        for (name, count) in [
            ("Notable", count(Kind::Notable)),
            ("Keystone", count(Kind::Keystone)),
            ("Mastery", masteries.len()),
            (
                "MasteryType",
                masteries.iter().collect::<HashSet<_>>().len(),
            ),
            ("LifeMastery", life),
        ] {
            let name = format!("Multiplier:Allocated{name}");
            self.env
                .player
                .mods
                .add_number(name, Base, count as f64, None);
        }
    }

    /// Adds the modifiers of the items. Gives the flasks, with whether each one is in use.
    fn add_items(&mut self, tree: &Tree, mut items: Items<'a>) -> Vec<(Flask<'a>, bool)> {
        let set = self.item_set();
        let second_set = set.is_some_and(|set| set.use_second_weapon_set);
        let mut equipped: BTreeMap<String, (u32, bool)> = BTreeMap::new();
        for (name, slot) in set.into_iter().flat_map(|set| &set.slots) {
            // `Weapon 1 Swap` and `Weapon 1 Swap Abyssal Socket 1` belong to the second set.
            let is_weapon = name.starts_with("Weapon ");
            if !is_weapon || name.contains(" Swap") == second_set {
                equipped.insert(name.replacen(" Swap", "", 1), (slot.item_id, slot.active));
            }
        }
        if !self.tree_has_flag(tree, "AdditionalRingSlot") {
            equipped.remove("Ring 3");
        }
        self.disable_items(tree, &mut equipped, &items);
        self.equipment_conditions(&equipped, &items);

        let mut flasks = Vec::new();
        // The abyssal sockets of each slot, and the effect of the jewels in them.
        let mut abyssal: HashMap<String, (usize, f64)> = HashMap::new();
        let (sockets, slots): (Vec<_>, Vec<_>) = equipped
            .iter()
            .partition(|(name, _)| name.contains(" Abyssal Socket "));
        for (slot, (id, active)) in slots.into_iter().chain(sockets) {
            let Some((item, gaps)) = items.get(id) else {
                continue;
            };
            let mut scale = 1.0;
            let parent = slot.split_once(" Abyssal Socket ");
            if let Some((parent, number)) = parent {
                let (count, effect) = abyssal.get(parent).copied().unwrap_or_default();
                if number.parse().map_or(true, |number: usize| number > count) {
                    continue;
                }
                scale = effect;
            }
            self.gaps.extend(gaps);
            let number = slot
                .rsplit(' ')
                .next()
                .and_then(|number| number.parse().ok());
            let has_number = item.base.table("weapon").is_some() || item.item_type() == "Ring";
            let in_slot = item.in_slot(number.filter(|_| has_number));
            if let Some(number) = number.filter(|_| slot.starts_with("Flask ")) {
                if item.item_type() != "Flask" {
                    if *active {
                        self.gaps.rules.insert(item.name.clone());
                    }
                    continue;
                }
                let name = format!("Have{}", item.base_name.replace(' ', ""));
                self.env.player.mods.conditions.insert(name, true);
                let (item, _) = items.remove(id).expect("it was there");
                let (mods, effect) = (in_slot.mods, in_slot.flask_effect);
                flasks.push((
                    Flask {
                        item,
                        slot: number,
                        mods,
                        effect,
                    },
                    *active,
                ));
                continue;
            }
            if let Some(armour) = in_slot.armour {
                self.env.player.armour_data.insert(slot.clone(), armour);
            }
            let sockets = (in_slot.abyssal_sockets, in_slot.socketed_jewel_effect);
            abyssal.insert(slot.clone(), sockets);
            for mut m in in_slot.mods {
                scale_mod(&mut m, scale);
                self.env.player.mods.add(m);
            }
            self.count_item(item, slot, parent.map(|(parent, _)| parent));
        }

        let ignore_limits = self.build.config.inputs.get("ignoreJewelLimits");
        let ignore_limits = ignore_limits == Some(&ConfigValue::Bool(true));
        let mut used: HashMap<&str, usize> = HashMap::new();
        for (socket, id) in &tree.jewels {
            let Some((item, gaps)) = items.get(id) else {
                continue;
            };
            if !tree.allocated.contains(socket) {
                continue;
            }
            let title = item.item.title.as_deref().unwrap_or_default();
            if let Some(limit) = item.jewel.as_ref().and_then(|jewel| jewel.limit)
                && !ignore_limits
            {
                let used = used.entry(title).or_default();
                if *used >= limit {
                    continue;
                }
                *used += 1;
            }
            if title == "The Adorned" || item.base.text("subType") == Some("Timeless") {
                self.gaps.rules.insert(item.name.clone());
            }
            self.gaps.extend(gaps);
            self.env.player.mods.add_all(item.in_slot(None).mods);
            self.count_item(item, "", None);
        }
        flasks
    }

    /// Takes items out of the slots that another item or a passive disables.
    fn disable_items(
        &mut self,
        tree: &Tree,
        equipped: &mut BTreeMap<String, (u32, bool)>,
        items: &Items,
    ) {
        let item = |slot: &str| Some(&items.get(&equipped.get(slot)?.0)?.0);
        let mut disabled = Vec::new();
        let mut find = |by: &str, mods: &[Mod]| {
            for tag in mods.iter().flat_map(|m| &m.tags) {
                if let Tag::DisablesItem(t) = tag
                    && let Some(target) = item(&t.slot_name)
                    && t.exclude_item_type.as_deref() != Some(target.item_type())
                {
                    disabled.push((by.to_owned(), t.slot_name.clone()));
                }
            }
        };
        for id in &tree.allocated {
            find("", &tree.stats(&tree.nodes[id], &mut Gaps::default()));
        }
        for slot in equipped.keys() {
            if let Some(item) = item(slot) {
                find(slot, &item.mods);
            }
        }
        for (_, slot) in &disabled {
            // An item that is disabled itself no longer disables others.
            if disabled.iter().any(|(by, _)| by == slot) {
                self.gaps
                    .rules
                    .insert(format!("{slot} is disabled and disables an item"));
            }
            equipped.remove(slot);
        }
    }

    /// Whether an allocated passive has the flag, before the items count.
    fn tree_has_flag(&mut self, tree: &Tree, name: &str) -> bool {
        let nodes = tree.allocated.iter().map(|id| &tree.nodes[id]);
        let mut mods = nodes.flat_map(|node| tree.stats(node, &mut Gaps::default()));
        mods.any(|m| m.name == name)
    }

    /// The conditions and multipliers that count equipped items.
    fn count_item(&mut self, item: &ReadItem, slot: &str, parent: Option<&str>) {
        let mods = &mut self.env.player.mods;
        let mut count = |name: String, n: f64| *mods.multipliers.entry(name).or_insert(0.0) += n;
        let base = item.base_name.replace(' ', "");
        let rarity = match item.item.rarity {
            _ if item.is_unique() => "Unique",
            Rarity::Rare => "Rare",
            Rarity::Magic => "Magic",
            _ => "Normal",
        };
        if item.item_type() == "Jewel" {
            if item.base.text("subType") != Some("Abyss") {
                return;
            }
            count("AbyssJewel".to_owned(), 1.0);
            count(format!("{rarity}AbyssJewels"), 1.0);
            count(base.clone(), 1.0);
            if let Some(parent) = parent {
                count(format!("{base}In{parent}"), 1.0);
            }
            if !mods.conditions.contains_key(&format!("Have{base}")) {
                *mods
                    .multipliers
                    .entry("AbyssJewelType".to_owned())
                    .or_insert(0.0) += 1.0;
            }
            let places = [
                Some(format!("Have{base}")),
                parent.map(|p| format!("Have{base}In{p}")),
            ];
            for condition in places.into_iter().flatten() {
                mods.conditions.insert(condition, true);
            }
            return;
        }
        count(format!("{rarity}Item"), 1.0);
        for name in INFLUENCED {
            let has = if name == "Corrupted" {
                item.item.corrupted
            } else {
                item.item
                    .influences
                    .iter()
                    .any(|influence| influence == name)
            };
            count(format!("{}{name}Item", if has { "" } else { "Non" }), 1.0);
        }
        if ["Shaper", "Elder"]
            .iter()
            .any(|name| item.item.influences.iter().any(|i| i == name))
        {
            count("ShaperOrElderItem".to_owned(), 1.0);
        }
        let kind = item.item_type().replace(' ', "");
        let kind = kind
            .rsplit_once("Handed")
            .map_or(kind.as_str(), |(_, kind)| kind);
        count(format!("{kind}Item"), 1.0);
        if item.item_type() == "Ring" {
            count(format!("{base}Equipped"), 1.0);
        }
        mods.conditions
            .insert(format!("{rarity}ItemIn{slot}"), true);

        // Each of these replaces how the item, or another one, counts.
        for name in [
            "Kalandra's Touch",
            "The Iron Mass",
            "The Dancing Dervish",
            "Widowhail",
        ] {
            if item.name.starts_with(name) {
                self.gaps.rules.insert(item.name.clone());
            }
        }
    }

    /// The part of `doActorAttribsConditions` about weapons and armour.
    fn equipment_conditions(&mut self, equipped: &BTreeMap<String, (u32, bool)>, items: &Items) {
        let item = |slot: &str| Some(&items.get(&equipped.get(slot)?.0)?.0);
        let mut on: Vec<String> = Vec::new();
        for slot in ["Helmet", "Body Armour", "Gloves", "Boots"] {
            if item(slot).is_some() {
                on.push(format!("Using{slot}"));
            }
        }
        match item("Weapon 2") {
            None => on.push("OffHandIsEmpty".to_owned()),
            Some(item) if item.item_type() == "Shield" => on.push("UsingShield".to_owned()),
            Some(_) => {}
        }
        let mut hands = Vec::new();
        for slot in ["Weapon 1", "Weapon 2"] {
            let Some(weapon) = item(slot).filter(|item| item.base.table("weapon").is_some()) else {
                if slot == "Weapon 1" {
                    on.push("Unarmed".to_owned());
                    if item("Weapon 2").is_none() && item("Gloves").is_none() {
                        on.push("Unencumbered".to_owned());
                    }
                }
                continue;
            };
            if weapon.name.starts_with("Varunastra") {
                self.gaps.rules.insert(weapon.name.clone());
            }
            // `data.weaponTypeInfo`
            let kind = weapon.item_type().trim_start_matches("Thrusting ");
            let name = match kind.rsplit(' ').next() {
                Some("Sceptre") => "Mace",
                Some("Rod") => "Fishing",
                name => name.unwrap_or_default(),
            };
            let one_handed = kind.starts_with("One Handed")
                || matches!(kind, "Claw" | "Dagger" | "Wand" | "Sceptre");
            on.push(format!("Using{name}"));
            if !matches!(kind, "Bow" | "Wand") {
                on.push("UsingMeleeWeapon".to_owned());
            }
            on.push(format!(
                "Using{}HandedWeapon",
                if one_handed { "One" } else { "Two" }
            ));
            let subtype = weapon
                .base
                .text("subType")
                .filter(|_| !matches!(kind, "Sceptre" | "One Handed Sword"));
            hands.push((kind, subtype.unwrap_or(kind).to_owned(), one_handed));
        }
        if let [
            (kind, subtype, one_handed),
            (other, other_subtype, other_one_handed),
        ] = &hands[..]
        {
            on.push("DualWielding".to_owned());
            if kind == other && matches!(*kind, "Claw" | "Dagger") {
                on.push(format!("DualWielding{kind}s"));
            }
            if subtype != other_subtype && *one_handed && *other_one_handed {
                on.push("WieldingDifferentWeaponTypes".to_owned());
            }
        }
        let conditions = &mut self.env.player.mods.conditions;
        conditions.extend(on.into_iter().map(|name| (name, true)));
    }

    /// Adds the modifiers of the allocated passives, and of those that items grant.
    fn add_passives(&mut self, tree: &mut Tree, jewels: &BTreeMap<u32, Jewel>) {
        let mut granted: Vec<String> = names(&self.env, "GrantedPassive");
        let nodes = tree.allocated.iter().map(|id| &tree.nodes[id]);
        let from_tree = nodes.flat_map(|node| tree.stats(node, &mut Gaps::default()));
        for m in from_tree.filter(|m| m.name == "GrantedPassive") {
            if let Value::String(name) = m.value {
                granted.push(name);
            }
        }
        for name in granted {
            match tree.notable(&name) {
                Some(id) => {
                    tree.allocated.insert(id);
                }
                None => {
                    self.gaps.rules.insert(format!("Allocates {name}"));
                }
            }
        }
        for id in &tree.allocated {
            let mods = tree.node_mods(*id, jewels, &mut self.gaps);
            self.env.player.mods.add_all(mods);
            // Necromantic Aegis gives the shield to minions.
            if tree.nodes[id].name == "Necromantic Aegis" {
                self.gaps.rules.insert("Necromantic Aegis".to_owned());
            }
        }
    }

    /// `modLib.mergeKeystones`.
    fn merge_keystones(&mut self, tree: &Tree) {
        let keystones: Vec<(Value, Option<String>)> = self
            .env
            .player()
            .tabulate(List, None, &["Keystone"])
            .into_iter()
            .map(|(value, m)| (value, m.source.clone()))
            .collect();
        for (name, source) in keystones {
            let Value::String(name) = name else {
                continue;
            };
            if let Some(node) = tree.keystone(&name)
                && self.keystones.insert(name)
            {
                let mut mods = tree.stats(node, &mut self.gaps);
                if let Some(source) = source.filter(|s| !s.to_lowercase().contains("tree")) {
                    mods.iter_mut().for_each(|m| set_source(m, &source));
                }
                self.env.player.mods.add_all(mods);
            }
        }
    }

    /// Reports modifiers that change others in a way that is not ported, passes modifiers for the
    /// enemy on, and settles the conditions for skills that the build does not have.
    fn report_unported(&mut self) {
        let mods = &self.env.player.mods;
        for name in NOT_PORTED {
            if !mods.named(name).is_empty() {
                self.gaps.rules.insert(name.to_owned());
            }
        }
        let gems: HashSet<String> = buffs::enabled_gems(self.build)
            .map(|gem| format!("AffectedBy{}", gem.name.replace(' ', "")))
            .collect();
        let mut off = Vec::new();
        for m in mods.iter() {
            for tag in &m.tags {
                if let Tag::Condition(t) = tag {
                    let names = t.var.iter().chain(&t.var_list);
                    let absent =
                        |name: &&String| name.starts_with("AffectedBy") && !gems.contains(*name);
                    off.extend(names.filter(absent).cloned());
                }
            }
        }
        let known = self.env.known.get_or_insert_default();
        known.extend(off.into_iter().map(|name| format!("Condition:{name}")));

        let for_enemy = self.env.player().tabulate(List, None, &["EnemyModifier"]);
        let for_enemy: Vec<Mod> = for_enemy
            .into_iter()
            .filter_map(|(value, _)| match value {
                Value::Table(table) => inner_mod(&table),
                _ => None,
            })
            .collect();
        self.env.enemy.mods.add_all(for_enemy);
    }
}

const INFLUENCED: [&str; 7] = [
    "Corrupted",
    "Shaper",
    "Elder",
    "Warlord",
    "Hunter",
    "Crusader",
    "Redeemer",
];

const SLOTS: [&str; 11] = [
    "Weapon 1",
    "Weapon 2",
    "Helmet",
    "Body Armour",
    "Gloves",
    "Boots",
    "Amulet",
    "Ring 1",
    "Ring 2",
    "Ring 3",
    "Belt",
];

/// The names in a list, such as the granted passives.
fn names(env: &Env, name: &str) -> Vec<String> {
    let list = env.player().tabulate(List, None, &[name]);
    let names = list.into_iter().filter_map(|(value, _)| match value {
        Value::String(name) => Some(name),
        _ => None,
    });
    names.collect()
}

/// The modifier that a list entry such as `EnemyModifier` or `ExtraAura` passes on.
fn inner_mod(entry: &BTreeMap<String, Value>) -> Option<Mod> {
    match entry.get("mod")? {
        Value::Mod(m) => Some((**m).clone()),
        _ => None,
    }
}

/// `ModStore:ScaleAddMod`.
fn scale_mod(m: &mut Mod, scale: f64) {
    let unscalable = |tag: &Tag| matches!(tag, Tag::GlobalEffect(t) if t.unscalable);
    if scale == 1.0 || m.tags.iter().any(unscalable) {
        return;
    }
    let m = match &mut m.value {
        Value::Table(table) => {
            if let Some(Value::String(key)) = table.get("keyOfScaledMod").cloned()
                && let Some(Value::Number(n)) = table.get_mut(&key)
            {
                *n = round(*n * scale * 100.0) / 100.0;
            }
            match table.get_mut("mod") {
                Some(Value::Mod(inner)) => inner,
                _ => return,
            }
        }
        _ => m,
    };
    if let Value::Number(n) = &mut m.value {
        let precision = high_precision(&m.name, m.mod_type).or((n.fract() != 0.0).then_some(1));
        *n = match precision {
            Some(precision) => {
                let power = 10_f64.powi(precision);
                (*n * scale * power).floor() / power
            }
            None => (round(*n * scale * 100.0) / 100.0).trunc(),
        };
    }
}

/// `data.highPrecisionMods` in `src/Modules/Data.lua`: how many decimals a scaled value keeps.
fn high_precision(name: &str, mod_type: ModType) -> Option<i32> {
    if mod_type != Base {
        return (name == "SupportManaMultiplier" && mod_type == ModType::More).then_some(4);
    }
    let name = name.strip_suffix("Tincture").unwrap_or(name);
    let pool = |name: &str| matches!(name, "Life" | "Mana" | "EnergyShield");
    match name {
        "CritChance" | "SelfCritChance" => Some(2),
        "RageRegen" => Some(1),
        _ if ["RegenPercent", "DegenPercent"]
            .iter()
            .any(|end| name.strip_suffix(end).is_some_and(pool)) =>
        {
            Some(2)
        }
        _ if ["Regen", "Degen"]
            .iter()
            .any(|end| name.strip_suffix(end).is_some_and(pool)) =>
        {
            Some(1)
        }
        _ => {
            let (damage, leech) = name.split_once("Damage")?;
            let known = [
                "",
                "Physical",
                "Elemental",
                "Fire",
                "Cold",
                "Lightning",
                "Chaos",
            ];
            let leeched = leech.strip_suffix("Leech")?;
            (known.contains(&damage) && pool(leeched)).then_some(2)
        }
    }
}
