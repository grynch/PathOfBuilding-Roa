//! The modifiers of an item. Ported from `src/Classes/Item.lua`.

use pob_build::{Item, ModLine, ModSection, Rarity};
use pob_mods::lua::{self, LuaValue, Table};
use pob_mods::tag::Tag;
use pob_mods::{Mod, ModType, Value};

use super::Gaps;
use super::data::{GameData, TableExt};
use super::lines::Parsed;
use super::text::{apply_range, has_range, is_zero};
use super::tree::set_source;
use crate::env::ArmourData;
use crate::round;

/// What a jewel does to the passive tree.
#[derive(Debug, Clone, Default)]
pub(super) struct Jewel {
    pub(super) cluster: Option<ClusterJewel>,
    /// Counted from 1, as in `data.jewelRadii`.
    pub(super) radius_index: Option<usize>,
    /// Passives in the radius need no connection.
    pub(super) intuitive_leap_like: bool,
    pub(super) life_becomes_energy_shield: bool,
    /// `Limited to`.
    pub(super) limit: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct ClusterJewel {
    pub(super) base: String,
    pub(super) size: String,
    pub(super) keystone: Option<String>,
    pub(super) skill: Option<String>,
    pub(super) notables: Vec<String>,
    pub(super) added_mods: Vec<String>,
    pub(super) node_count: Option<usize>,
    pub(super) socket_count: usize,
    pub(super) nothing_count: usize,
    pub(super) small_effect: Option<f64>,
}

pub(super) struct ReadItem<'a> {
    pub(super) item: &'a Item,
    pub(super) base_name: &'a str,
    pub(super) base: &'a Table,
    pub(super) name: String,
    /// The modifiers of the lines, before the local ones are taken out.
    pub(super) mods: Vec<Mod>,
    /// What a flask does while it is in use.
    pub(super) buffs: Vec<Mod>,
    pub(super) jewel: Option<Jewel>,
}

/// An item in one slot.
pub(super) struct SlotItem {
    pub(super) mods: Vec<Mod>,
    pub(super) armour: Option<ArmourData>,
    /// `flaskData.effectInc`.
    pub(super) flask_effect: f64,
    pub(super) abyssal_sockets: usize,
    pub(super) socketed_jewel_effect: f64,
}

/// The modifier tags that each catalyst improves.
const CATALYSTS: [(&str, &[&str]); 12] = [
    ("Abrasive", &["attack"]),
    ("Accelerating", &["speed"]),
    ("Dextral", &["suffix"]),
    ("Fertile", &["life", "mana", "resource"]),
    ("Imbued", &["caster"]),
    ("Intrinsic", &["jewellery_attribute", "attribute"]),
    ("Noxious", &["physical_damage", "chaos_damage"]),
    ("Prismatic", &["jewellery_resistance", "resistance"]),
    ("Sinistral", &["prefix"]),
    (
        "Tempering",
        &[
            "jewellery_defense",
            "defences",
            "armour",
            "evasion",
            "energyshield",
        ],
    ),
    ("Turbulent", &["jewellery_elemental", "elemental_damage"]),
    ("Unstable", &["critical"]),
];

/// How much the catalyst on the item scales the line.
fn catalyst_scale(item: &Item, line: &ModLine) -> f64 {
    let catalyst = item.property("Catalyst");
    let Some((_, improved)) = CATALYSTS.iter().find(|(name, _)| Some(*name) == catalyst) else {
        return 1.0;
    };
    // An item needs tags of its own before "prefix" and "suffix" count.
    let tags = line.annotation("tags").unwrap_or_default();
    let has = |tag: &&str| {
        tags.split(',').any(|t| t.trim() == *tag)
            || (matches!(*tag, "prefix" | "suffix") && line.annotation(tag).is_some())
    };
    if tags.is_empty() || !improved.iter().any(has) {
        return 1.0;
    }
    let quality = item.property("CatalystQuality").and_then(leading_number);
    (100.0 + quality.unwrap_or(20.0)) / 100.0
}

/// `specToNumber`.
fn leading_number(text: &str) -> Option<f64> {
    let text = text.trim_start_matches('+');
    let digits = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
    text[..text.find(|c| !digits(c)).unwrap_or(text.len())]
        .parse()
        .ok()
}

/// `GetModLineVariantCount`: how many of the selected variants have the line.
fn variant_count(item: &Item, line: &ModLine) -> usize {
    let mut selected: Vec<usize> = item.variant().into_iter().collect();
    for suffix in ["", " Two", " Three", " Four", " Five"] {
        if item.property(&format!("Has Alt Variant{suffix}")).is_some()
            && let Some(variant) = item
                .property(&format!("Selected Alt Variant{suffix}"))
                .and_then(leading_number)
        {
            selected.push(variant as usize);
        }
    }
    if line.annotation("variant").is_none() {
        return 1;
    }
    let count = selected
        .iter()
        .filter(|variant| line.has_variant(**variant))
        .count();
    match item.property("Allow Duplicate Variants") {
        Some("true") => count,
        _ => count.min(1),
    }
}

impl<'a> ReadItem<'a> {
    /// `None` if the base is unknown. Lua drops such an item too.
    pub(super) fn read(
        data: &'a GameData,
        item: &'a Item,
        gaps: &mut Gaps,
    ) -> Option<ReadItem<'a>> {
        let base_name = item.base_name(data.bases.keys().map(String::as_str))?;
        let base = &data.bases[base_name];
        let short_base = base_name.split(" (").next().unwrap_or(base_name);
        let name = match &item.title {
            Some(title) => format!("{title}, {short_base}"),
            None => item.type_line.clone(),
        };
        let mut read = ReadItem {
            item,
            base_name,
            base,
            name,
            mods: Vec::new(),
            buffs: Vec::new(),
            jewel: None,
        };
        let is_jewel = base.text("type") == Some("Jewel");
        if is_jewel {
            read.jewel = Some(Jewel {
                cluster: read.cluster_jewel(data),
                limit: item
                    .property("Limited to")
                    .and_then(leading_number)
                    .map(|n| n as usize),
                ..Jewel::default()
            });
        }
        let grouped = |line: &ModLine| {
            ["group", "version"]
                .iter()
                .any(|k| line.annotation(k).is_some())
        };
        if item.mods.iter().any(grouped) {
            gaps.rules
                .insert(format!("variant groups of {}", read.name));
        }

        let buff_lines = base.table("flask").or(base.table("tincture"));
        let buff_lines = super::data::strings(buff_lines.and_then(|flask| flask.table("buff")));
        for line in &buff_lines {
            match data.lines.parse(line) {
                Parsed::Mods(mods) => read.buffs.extend(mods),
                Parsed::NotUnderstood => {}
                Parsed::Unknown => {
                    gaps.lines.insert(line.clone());
                }
            }
        }

        let mut lines: Vec<&ModLine> = item.mods.iter().collect();
        // Lines are joined in the order of the text, and used in the order of the sections.
        let mut parsed = Vec::new();
        lines.reverse();
        while let Some(line) = lines.pop() {
            if line.annotation("disabled").is_some() || buff_lines.contains(&line.text) {
                continue;
            }
            if let Some(cluster) = read.jewel.as_mut().and_then(|jewel| jewel.cluster.as_mut()) {
                if cluster.read_line(data, &line.text) {
                    continue;
                }
                let joined = lines
                    .last()
                    .map(|next| format!("{} {}", line.text, next.text));
                if joined.is_some_and(|joined| cluster.read_line(data, &joined)) {
                    lines.pop();
                    continue;
                }
            }
            let count = variant_count(item, line);
            let text = line.text.trim_end_matches(" - Unscalable Value");
            let scale = if text == line.text {
                catalyst_scale(item, line)
            } else {
                1.0
            };
            let mut text = text.to_owned();
            let mut mods = data.lines.parse(&apply_range(data, &text, 1.0, scale));
            if !matches!(mods, Parsed::Mods(_))
                && let Some(next) = lines.last()
            {
                let joined = format!("{text} {}", next.text);
                let both = data.lines.parse(&apply_range(data, &joined, 1.0, scale));
                if matches!(both, Parsed::Mods(_)) {
                    mods = both;
                    text = joined;
                    lines.pop();
                }
            }
            if count == 0 {
                continue;
            }
            if has_range(&text) && matches!(mods, Parsed::Mods(_)) {
                let rolled = apply_range(data, &text, line.range().unwrap_or(0.5), scale);
                mods = if is_zero(&rolled) {
                    Parsed::Mods(Vec::new())
                } else {
                    data.lines.parse(&rolled)
                };
            }
            let lower = text.to_lowercase();
            if lower.contains("modifier magnitudes")
                || lower.contains("effect of prefixes")
                || lower.contains("effect of suffixes")
            {
                gaps.rules.insert(text);
                continue;
            }
            if let Some(jewel) = &mut read.jewel
                && lower
                    == "increases and reductions to life in radius are transformed to apply to energy shield"
            {
                jewel.life_becomes_energy_shield = true;
                continue;
            }
            match mods {
                Parsed::Mods(mods) => {
                    for _ in 0..count {
                        parsed.push((line.section, mods.clone()));
                    }
                }
                Parsed::NotUnderstood => {}
                Parsed::Unknown => {
                    gaps.lines.insert(text);
                }
            }
        }
        // Items saved before their base gained an enchantment have it as an implicit modifier.
        if !item
            .mods
            .iter()
            .any(|line| line.section == ModSection::Enchant)
        {
            for line in base.text("enchant").unwrap_or_default().split('\n') {
                let saved = item.mods.iter().any(|saved| saved.text == line);
                if let Parsed::Mods(mods) = data.lines.parse(line)
                    && !saved
                {
                    parsed.push((ModSection::Enchant, mods));
                }
            }
        }
        parsed.sort_by_key(|(section, _)| *section);
        read.mods = parsed.into_iter().flat_map(|(_, mods)| mods).collect();
        let source = read.source();
        for m in read.mods.iter_mut().chain(&mut read.buffs) {
            set_source(m, &source);
        }

        if let Some(jewel) = &mut read.jewel {
            let label = item.property("Radius").map(str::trim);
            jewel.radius_index = ["Small", "Medium", "Large", "Very Large", "Massive"]
                .iter()
                .position(|name| Some(*name) == label)
                .map(|index| index + 1);
            for m in read.mods.iter().filter(|m| m.name == "JewelData") {
                let Value::Table(table) = &m.value else {
                    continue;
                };
                match (table.get("key"), table.get("value")) {
                    (Some(Value::String(key)), Some(Value::Number(n))) if key == "radiusIndex" => {
                        if label == Some("Variable") {
                            jewel.radius_index = Some(*n as usize);
                        }
                    }
                    (Some(Value::String(key)), _) if key == "intuitiveLeapLike" => {
                        jewel.intuitive_leap_like = true;
                    }
                    (Some(Value::String(key)), _) => {
                        gaps.rules.insert(format!("{key} of {}", read.name));
                    }
                    _ => {}
                }
            }
            jewel.cluster.take_if(|cluster| !cluster.finish(data));
        }
        Some(read)
    }

    pub(super) fn source(&self) -> String {
        format!("Item:{}:{}", self.item.id, self.name)
    }

    pub(super) fn item_type(&self) -> &str {
        self.base.text("type").unwrap_or_default()
    }

    pub(super) fn is_unique(&self) -> bool {
        matches!(self.item.rarity, Rarity::Unique | Rarity::Relic)
    }

    fn cluster_jewel(&self, data: &GameData) -> Option<ClusterJewel> {
        let cluster = data.cluster_jewels.table("jewels")?.table(self.base_name)?;
        Some(ClusterJewel {
            base: self.base_name.to_owned(),
            size: cluster.text("size")?.to_owned(),
            ..ClusterJewel::default()
        })
    }

    /// `GetPrimarySlot`, for the given one of the slots that take this type.
    pub(super) fn slot_name(&self, slot_number: Option<u32>) -> String {
        let slot = match self.item_type() {
            _ if self.base.table("weapon").is_some() => "Weapon 1",
            "Quiver" | "Shield" => "Weapon 2",
            "Ring" => "Ring 1",
            "Flask" | "Tincture" => "Flask 1",
            other => other,
        };
        match slot_number {
            Some(number) => slot.replace('1', &number.to_string()),
            None => slot.to_owned(),
        }
    }

    /// `BuildModListForSlotNum`. Only weapons and rings have a slot number.
    // shortcut: local weapon modifiers stay in the list; take them out when weapon damage is ported.
    pub(super) fn in_slot(&self, slot_number: Option<u32>) -> SlotItem {
        let slot = self.slot_name(slot_number);
        let item = self.item;
        let hand = if slot_number == Some(1) {
            "MainHand"
        } else {
            "OffHand"
        };
        let other_slot = if slot_number == Some(1) { "2" } else { "1" };
        let mut mods: Vec<Mod> = self
            .mods
            .iter()
            .filter(|m| {
                m.tags.iter().all(|tag| match tag {
                    Tag::SlotNumber(t) => slot_number == Some(t.num),
                    Tag::InSlot(t) => slot_number == Some(t.num),
                    _ => true,
                })
            })
            .map(|m| fill_slot_names(m, &slot, hand, other_slot))
            .collect();

        let abyssal_sockets = take_local(&mut mods, "AbyssalSocketCount", ModType::Base) as usize;
        let socketed_jewel_effect =
            1.0 + take_local(&mut mods, "SocketedJewelEffect", ModType::Inc) / 100.0;
        for (color, name) in [('R', "Red"), ('G', "Green"), ('B', "Blue"), ('W', "White")] {
            let count = item
                .sockets
                .iter()
                .filter(|socket| socket.color == color)
                .count();
            if count > 0 {
                let name = format!("Multiplier:{name}SocketIn{slot}");
                mods.push(Mod::new(name, ModType::Base, Value::Number(count as f64)));
            }
        }
        take_local(&mut mods, "Quality", ModType::Base);
        let has_quality = ["armour", "weapon", "flask", "tincture"]
            .iter()
            .any(|kind| self.base.table(kind).is_some());
        let quality = item.quality().map(f64::from).or(has_quality.then_some(0.0));
        if let Some(quality) = quality {
            let name = format!("Multiplier:QualityOn{slot}");
            mods.push(Mod::new(name, ModType::Base, Value::Number(quality)));
        }
        let armour = self
            .base
            .table("armour")
            .map(|base| armour_data(base, item, quality.unwrap_or(0.0), &mut mods));
        let mut flask_effect = 0.0;
        if self.base.table("flask").is_some() {
            for (name, mod_type) in [
                ("Duration", ModType::Inc),
                ("Duration", ModType::More),
                ("FlaskInstantRecovery", ModType::Base),
                ("FlaskLowLifeInstantRecovery", ModType::Base),
                ("FlaskRecovery", ModType::Inc),
                ("FlaskRecoveryRate", ModType::Inc),
                ("FlaskAdditionalLifeRecovery", ModType::Base),
                ("FlaskCharges", ModType::Base),
                ("FlaskChargesUsed", ModType::Inc),
                ("FlaskChargeRecovery", ModType::Inc),
            ] {
                take_local(&mut mods, name, mod_type);
            }
            flask_effect = take_local(&mut mods, "FlaskEffect", ModType::Inc)
                + take_local(&mut mods, "LocalEffect", ModType::Inc);
        }
        if self.jewel.is_some() && self.name.contains("Grand Spectrum") {
            let mut m = Mod::new(
                "Multiplier:GrandSpectrum",
                ModType::Base,
                Value::Number(1.0),
            );
            m.source = Some(self.name.clone());
            mods.push(m);
        }
        SlotItem {
            mods,
            armour,
            flask_effect,
            abyssal_sockets,
            socketed_jewel_effect,
        }
    }
}

/// Puts the slot into the tags that name it.
fn fill_slot_names(m: &Mod, slot: &str, hand: &str, other_slot: &str) -> Mod {
    let text = m.clone().into_lua().to_string();
    if !text.contains("{SlotName}") && !text.contains("{Hand}") && !text.contains("{OtherSlotNum}")
    {
        return m.clone();
    }
    let text = text
        .replace("{SlotName}", slot)
        .replace("{Hand}", hand)
        .replace("{OtherSlotNum}", other_slot);
    let filled = lua::parse(&text)
        .ok()
        .flatten()
        .unwrap_or(LuaValue::Bool(false));
    Mod::from_lua(filled).expect("the modifier only has other slot names")
}

/// `calcLocal`: takes modifiers that only affect the item itself out of the list, and totals them.
fn take_local(mods: &mut Vec<Mod>, name: &str, mod_type: ModType) -> f64 {
    let mut total = if mod_type == ModType::More { 1.0 } else { 0.0 };
    mods.retain(|m| {
        let is_local = m.name == name
            && m.mod_type == mod_type
            && m.flags == 0
            && m.keyword_flags == 0
            && matches!(m.tags.first(), None | Some(Tag::InSlot(_)));
        if let (true, Value::Number(n)) = (is_local, &m.value) {
            if mod_type == ModType::More {
                total *= (100.0 + n) / 100.0;
            } else {
                total += n;
            }
        }
        !is_local
    });
    total
}

/// The armour part of `BuildModListForSlotNum`.
fn armour_data(base: &Table, item: &Item, quality: f64, mods: &mut Vec<Mod>) -> ArmourData {
    let mut flat = |name| take_local(mods, name, ModType::Base);
    let (armour, evasion) = (flat("Armour"), flat("Evasion"));
    let armour_evasion = flat("ArmourAndEvasion");
    let armour_shield = flat("ArmourAndEnergyShield");
    let evasion_shield = flat("EvasionAndEnergyShield");
    flat("EnergyShield");
    flat("Ward");
    let quality = if flat("AlternateQualityArmour") > 0.0 {
        0.0
    } else {
        quality
    };
    flat("BlockChance");

    let mut inc = |name| take_local(mods, name, ModType::Inc);
    let defences_inc = inc("Defences");
    let armour_evasion_inc = inc("ArmourAndEvasion");
    let armour_shield_inc = inc("ArmourAndEnergyShield");
    let evasion_shield_inc = inc("EvasionAndEnergyShield");
    let armour_inc = inc("Armour") + armour_evasion_inc + armour_shield_inc + defences_inc;
    let evasion_inc = inc("Evasion") + armour_evasion_inc + evasion_shield_inc + defences_inc;
    inc("EnergyShield");
    inc("Ward");
    inc("BlockChance");

    let defence = |name: &str, saved: &[&str], flat: f64, shared: f64, inc: f64| {
        let min = base.num(&format!("{name}BaseMin")).unwrap_or(0.0);
        let spread = base.num(&format!("{name}BaseMax")).unwrap_or(0.0) - min;
        let factor = (1.0 + inc / 100.0) * (1.0 + quality / 100.0);
        let percentile = item
            .property(&format!("{name}BasePercentile"))
            .map(|p| leading_number(p).unwrap_or(0.0));
        // Where the saved total lies between the lowest and the highest value of the base.
        let from_total = || {
            let saved = saved.iter().find_map(|key| item.property(key));
            let total = saved
                .and_then(leading_number)
                .filter(|total| *total > 0.0)?;
            let percentile = (total / factor - (flat + min)) / spread;
            // Lua's `min` and `max` give 1 for 0/0 here.
            let percentile = if percentile.is_nan() { 1.0 } else { percentile };
            Some(round(percentile.clamp(0.0, 1.0) * 1e4) / 1e4)
        };
        let percentile = percentile.or_else(from_total).unwrap_or(1.0);
        round((flat + min + shared + spread * percentile) * factor)
    };
    let mut result = ArmourData {
        armour: defence(
            "Armour",
            &["Armour"],
            armour,
            armour_evasion + armour_shield,
            armour_inc,
        ),
        evasion: defence(
            "Evasion",
            &["Evasion Rating", "Evasion"],
            evasion,
            armour_evasion + evasion_shield,
            evasion_inc,
        ),
    };
    for m in mods.iter().filter(|m| m.name == "ArmourData") {
        if let Value::Table(table) = &m.value
            && let (Some(Value::String(key)), Some(Value::Number(n))) =
                (table.get("key"), table.get("value"))
        {
            match key.as_str() {
                "Armour" => result.armour = *n,
                "Evasion" => result.evasion = *n,
                _ => {}
            }
        }
    }
    result
}

impl ClusterJewel {
    fn data<'d>(&self, data: &'d GameData) -> Option<&'d Table> {
        data.cluster_jewels.table("jewels")?.table(&self.base)
    }

    /// Reads a line that only cluster jewels have.
    fn read_line(&mut self, data: &GameData, line: &str) -> bool {
        let lower = line.to_lowercase();
        let count = |text: &str| text.split(' ').next().and_then(|n| n.parse().ok());
        let named = |name: &str, table: &str| {
            let names = data.cluster_jewels.table(table)?;
            names.iter().find_map(|(key, value)| match (key, value) {
                (_, LuaValue::String(s)) if s.eq_ignore_ascii_case(name) => Some(s.clone()),
                (lua::Key::Str(s), LuaValue::Number(_)) if s.eq_ignore_ascii_case(name) => {
                    Some(s.clone())
                }
                _ => None,
            })
        };
        if let Some(added) = line.strip_prefix("Added Small Passive Skills also grant: ") {
            self.added_mods.push(added.to_owned());
        } else if lower == "1 added passive skill is a jewel socket" {
            self.socket_count = 1;
        } else if let Some(name) = lower.strip_prefix("1 added passive skill is ") {
            match named(name, "notableSortOrder") {
                Some(notable) => self.notables.push(notable),
                None => return false,
            }
        } else if let Some(n) = lower
            .strip_suffix(" added passive skills are jewel sockets")
            .and_then(count)
        {
            self.socket_count = n;
        } else if lower == "added small passive skills grant nothing" {
            self.skill = Some("nothing".to_owned());
        } else if let Some(rest) = lower.strip_prefix("added small passive skills have ")
            && rest.ends_with("% increased effect")
        {
            self.small_effect = rest.split('%').next().and_then(|n| n.parse().ok());
        } else if lower.starts_with("added small passive skills grant: ") {
            return self.read_skill(data, &lower);
        } else if let Some(rest) = lower.strip_prefix("adds ") {
            if let Some(keystone) = named(rest, "keystones") {
                self.keystone = Some(keystone);
            } else if let Some(n) = count(rest) {
                if rest.ends_with(" jewel socket passive skills") {
                    self.socket_count = n;
                } else if rest.ends_with(" passive skills") {
                    self.node_count = Some(n);
                } else if rest.contains(" small passive skill") {
                    self.nothing_count = n;
                } else {
                    return false;
                }
            } else {
                return false;
            }
        } else {
            return false;
        }
        true
    }

    /// The enchantment names the kind of small passive by its text.
    fn read_skill(&mut self, data: &GameData, line: &str) -> bool {
        let skills = self.data(data).and_then(|base| base.table("skills"));
        let skill = skills.into_iter().flatten().find(|(_, skill)| match skill {
            LuaValue::Table(skill) => {
                let enchant = super::data::strings(skill.table("enchant"))
                    .join(" ")
                    .to_lowercase();
                enchant == line
            }
            _ => false,
        });
        if let Some((lua::Key::Str(id), _)) = skill {
            self.skill = Some(id.clone());
        }
        skill.is_some()
    }

    /// Limits the passives to what the size allows. False if Lua ignores the jewel.
    fn finish(&mut self, data: &GameData) -> bool {
        if let (Some(count), Some(base)) = (
            &mut self.node_count,
            data.cluster_jewels
                .table("jewels")
                .and_then(|t| t.table(&self.base)),
        ) {
            let limit = |name, default| base.num(name).map_or(default, |n| n as usize);
            *count = (*count)
                .max(limit("minNodes", 0))
                .min(limit("maxNodes", usize::MAX));
        }
        self.keystone.is_some()
            || (self.skill.is_some() && self.node_count.is_some())
            || (self.socket_count > 0 && self.nothing_count > 0)
    }
}
