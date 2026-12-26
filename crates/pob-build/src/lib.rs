//! Reads Path of Building builds: the build XML and the share codes made from it.
//!
//! The result holds what the build says. The Lua loader also checks it against the game data: it drops
//! items with an unknown base and passives that the tree doesn't have, and it updates changed gem ids.
//! [`Item::base_name`] and [`Gem::find`] do the lookups that need no more than a list of names and ids.
//! Notes and calculated stats are not read.

mod code;
mod item;
mod xml;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

pub use code::decode_share_code;
pub use item::{Item, ModLine, ModSection, Rarity, Socket};
use xml::Element;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The text is not a share code.
    ShareCode(String),
    /// The build XML is malformed.
    Xml(String),
    /// The XML is well formed but is not a usable build.
    Build(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::ShareCode(message) => write!(f, "invalid share code: {message}"),
            Error::Xml(message) => write!(f, "invalid build XML: {message}"),
            Error::Build(message) => write!(f, "invalid build: {message}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    pub level: u32,
    pub bandit: String,
    pub pantheon_major: String,
    pub pantheon_minor: String,
    /// Position of the main skill in the active skill set, counted from 1.
    pub main_socket_group: usize,
    /// `id` of the active entry in `skill_sets`.
    pub active_skill_set: u32,
    pub skill_sets: Vec<SkillSet>,
    pub items: Vec<Item>,
    /// `id` of the active entry in `item_sets`.
    pub active_item_set: u32,
    pub item_sets: Vec<ItemSet>,
    /// Position of the active entry in `specs`, counted from 1.
    pub active_spec: usize,
    /// The passive trees. Empty if the build has none.
    pub specs: Vec<Spec>,
    /// The active set of choices from the Configuration tab.
    pub config: Config,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Config {
    /// What the player set, by the name of the option in `src/Modules/ConfigOptions.lua`. The bandit
    /// and pantheon choices that count are here, and [`Build::bandit`] only holds what was saved.
    pub inputs: BTreeMap<String, ConfigValue>,
    /// Values that apply where `inputs` has none.
    pub placeholders: BTreeMap<String, ConfigValue>,
    /// The enabled blocks of custom modifiers, with one modifier on each line.
    pub custom_mods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Bool(bool),
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SkillSet {
    pub id: u32,
    pub title: Option<String>,
    pub groups: Vec<SkillGroup>,
}

/// Gems that are linked together.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillGroup {
    pub slot: Option<String>,
    pub label: Option<String>,
    /// Set when an item or passive grants the skill.
    pub source: Option<String>,
    pub enabled: bool,
    pub include_in_full_dps: bool,
    pub count: Option<u32>,
    pub main_active_skill: usize,
    pub main_active_skill_calcs: usize,
    pub imbued_support: Option<String>,
    pub gems: Vec<Gem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gem {
    pub name: String,
    /// The game's id for the gem. Transfigured gems share it with the original.
    pub gem_id: Option<String>,
    /// Tells transfigured gems apart. Saved since 3.23.
    pub variant_id: Option<String>,
    pub skill_id: Option<String>,
    pub level: Option<u32>,
    pub quality: Option<i32>,
    pub enabled: bool,
    pub enable_global1: bool,
    pub enable_global2: bool,
    pub count: u32,
    pub options: GemOptions,
    /// The same choices for the Calcs tab.
    pub calcs_options: GemOptions,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GemOptions {
    pub part: Option<u32>,
    pub stage_count: Option<u32>,
    pub mine_count: Option<u32>,
    pub minion: Option<String>,
    pub minion_item_set: Option<u32>,
    pub minion_skill: Option<u32>,
}

/// What a gem in the game data (`src/Data/Gems.lua`) is known by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GemData {
    pub name: String,
    pub gem_id: String,
    pub variant_id: String,
    pub skill_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemSet {
    pub id: u32,
    pub title: String,
    pub use_second_weapon_set: bool,
    /// Slots that hold an item, by slot name.
    pub slots: BTreeMap<String, Slot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub item_id: u32,
    /// Whether a flask or tincture is in use.
    pub active: bool,
}

/// One passive tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub title: Option<String>,
    pub tree_version: String,
    pub class_id: u32,
    pub ascend_class_id: u32,
    pub secondary_ascend_class_id: u32,
    /// Allocated nodes. Ids from 65536 are nodes of cluster jewels.
    pub nodes: BTreeSet<u32>,
    /// How the ids of cluster jewel nodes are made. Builds without this number use the older format 1.
    pub cluster_hash_format: u32,
    /// Selected effect by mastery node.
    pub masteries: BTreeMap<u32, u32>,
    /// Item id by jewel socket node.
    pub jewels: BTreeMap<u32, u32>,
    /// Name of the tattoo or other replacement by node.
    pub overrides: BTreeMap<u32, String>,
}

/// Lua's `tonumber`, for whole numbers. Text such as `nil` gives `None`.
pub(crate) fn number<T: FromStr>(text: Option<&str>) -> Option<T> {
    let text = text?.trim();
    text.strip_prefix('+').unwrap_or(text).parse().ok()
}

fn string(element: &Element, name: &str) -> Option<String> {
    element.attr(name).map(str::to_string)
}

fn flag(element: &Element, name: &str) -> bool {
    element.attr(name) == Some("true")
}

impl Build {
    pub fn from_share_code(code: &str) -> Result<Build, Error> {
        Build::from_xml(&decode_share_code(code)?)
    }

    pub fn from_xml(text: &str) -> Result<Build, Error> {
        let document = xml::parse(text)?;
        let root = document
            .elements()
            .next()
            .filter(|root| root.name == "PathOfBuilding")
            .ok_or_else(|| Error::Build("'PathOfBuilding' root element missing".to_string()))?;

        let empty = Element::default();
        let first = |name| {
            root.elements()
                .find(|section| section.name == name)
                .unwrap_or(&empty)
        };
        // Each section of these types replaces the one before it
        let last = |name| {
            root.elements()
                .filter(|section| section.name == name)
                .last()
                .unwrap_or(&empty)
        };

        let build = first("Build");
        let choice = |name| string(build, name).unwrap_or_else(|| "None".to_string());
        let mut config = Config::load(last("Config"));
        if !root.elements().any(|section| section.name == "Config") {
            // As in Lua, where loading a Config section replaces the choices saved here
            for name in ["bandit", "pantheonMajorGod", "pantheonMinorGod"] {
                config
                    .inputs
                    .insert(name.to_string(), ConfigValue::Text(choice(name)));
            }
        }
        let (active_skill_set, skill_sets) = load_skills(last("Skills"));
        let (items, active_item_set, item_sets) = load_items(last("Items"));

        // Builds from before multiple trees hold a single Spec at the top level
        let tree = root
            .elements()
            .filter(|node| matches!(node.name.as_str(), "Tree" | "Spec"))
            .last();
        let specs = match tree {
            Some(spec) if spec.name == "Spec" => vec![Spec::load(spec)?],
            Some(tree) => tree
                .elements()
                .filter(|node| node.name == "Spec")
                .map(Spec::load)
                .collect::<Result<_, _>>()?,
            None => Vec::new(),
        };
        let active_spec = tree
            .and_then(|tree| number(tree.attr("activeSpec")))
            .unwrap_or(1)
            .min(specs.len());

        Ok(Build {
            level: number(build.attr("level")).unwrap_or(1),
            bandit: choice("bandit"),
            pantheon_major: choice("pantheonMajorGod"),
            pantheon_minor: choice("pantheonMinorGod"),
            main_socket_group: number(build.attr("mainSkillIndex"))
                .or_else(|| number(build.attr("mainSocketGroup")))
                .unwrap_or(1),
            active_skill_set,
            skill_sets,
            items,
            active_item_set,
            item_sets,
            active_spec,
            specs,
            config,
        })
    }
}

/// The saved active id, or the first set if there is no set with that id.
fn active_id(saved: Option<&str>, ids: impl Iterator<Item = u32> + Clone) -> u32 {
    let active = number(saved).unwrap_or(1);
    if ids.clone().any(|id| id == active) {
        active
    } else {
        ids.clone().next().unwrap_or(1)
    }
}

fn load_skills(section: &Element) -> (u32, Vec<SkillSet>) {
    let mut sets: Vec<SkillSet> = Vec::new();
    for node in section.elements() {
        match node.name.as_str() {
            // Builds from before skill sets
            "Skill" => {
                if sets.is_empty() {
                    sets.push(SkillSet {
                        id: 1,
                        title: None,
                        groups: Vec::new(),
                    });
                }
                sets[0].groups.push(SkillGroup::load(node));
            }
            "SkillSet" => sets.push(SkillSet {
                id: number(node.attr("id")).unwrap_or(sets.len() as u32 + 1),
                title: string(node, "title"),
                groups: node
                    .elements()
                    .filter(|child| child.name == "Skill")
                    .map(SkillGroup::load)
                    .collect(),
            }),
            _ => {}
        }
    }
    if sets.is_empty() {
        sets.push(SkillSet {
            id: 1,
            title: None,
            groups: Vec::new(),
        });
    }
    (
        active_id(
            section.attr("activeSkillSet"),
            sets.iter().map(|set| set.id),
        ),
        sets,
    )
}

impl SkillGroup {
    fn load(node: &Element) -> SkillGroup {
        let mut gems: Vec<Gem> = node.elements().map(Gem::load).collect();
        if let Some(part) = number(node.attr("skillPart"))
            && let Some(gem) = gems.first_mut()
        {
            gem.options.part = Some(part);
        }
        SkillGroup {
            slot: string(node, "slot"),
            label: string(node, "label"),
            source: string(node, "source"),
            enabled: flag(node, "active") || flag(node, "enabled"),
            include_in_full_dps: flag(node, "includeInFullDPS"),
            count: number(node.attr("groupCount")),
            main_active_skill: number(node.attr("mainActiveSkill")).unwrap_or(1),
            main_active_skill_calcs: number(node.attr("mainActiveSkillCalcs")).unwrap_or(1),
            imbued_support: string(node, "imbuedSupport"),
            gems,
        }
    }
}

impl Gem {
    /// Finds the gem in the game data by the same steps as the Lua loader. Old builds can hold a skill id that
    /// has changed since, and then the name decides.
    pub fn find<'a>(&self, gems: &'a [GemData]) -> Option<&'a GemData> {
        let by_id =
            gems.iter().find(
                |gem| match (&self.gem_id, &self.variant_id, &self.skill_id) {
                    (Some(gem_id), Some(variant_id), _) => {
                        gem.gem_id == *gem_id && gem.variant_id == *variant_id
                    }
                    (Some(gem_id), None, Some(skill_id)) => {
                        gem.gem_id == *gem_id && gem.skill_id == *skill_id
                    }
                    (None, _, Some(skill_id)) => gem.skill_id == *skill_id,
                    _ => false,
                },
            );
        // shortcut: builds from before 1.4.20 can hold abbreviated names, which FindSkillGem also matches
        by_id.or_else(|| {
            gems.iter()
                .find(|gem| gem.name.eq_ignore_ascii_case(&self.name))
        })
    }

    fn load(node: &Element) -> Gem {
        let options = |suffix: &str| {
            let attr = |name: &str| node.attr(&format!("{name}{suffix}"));
            GemOptions {
                part: number(attr("skillPart")),
                stage_count: number(attr("skillStageCount")),
                mine_count: number(attr("skillMineCount")),
                minion: attr("skillMinion").map(str::to_string),
                minion_item_set: number(attr("skillMinionItemSet")),
                minion_skill: number(attr("skillMinionSkill")),
            }
        };
        Gem {
            name: string(node, "nameSpec").unwrap_or_default(),
            gem_id: string(node, "gemId"),
            variant_id: string(node, "variantId"),
            skill_id: string(node, "skillId"),
            level: number(node.attr("level")),
            quality: number(node.attr("quality")),
            enabled: node.attr("enabled").is_none_or(|value| value == "true"),
            enable_global1: node
                .attr("enableGlobal1")
                .is_none_or(|value| value == "true"),
            enable_global2: flag(node, "enableGlobal2"),
            count: number(node.attr("count")).unwrap_or(1),
            options: options(""),
            calcs_options: options("Calcs"),
        }
    }
}

fn load_items(section: &Element) -> (Vec<Item>, u32, Vec<ItemSet>) {
    let mut items = Vec::new();
    let mut sets: Vec<ItemSet> = Vec::new();
    for node in section.elements() {
        match node.name.as_str() {
            "Item" => items.extend(Item::load(node)),
            "ItemSet" => sets.push(ItemSet {
                id: number(node.attr("id")).unwrap_or(sets.len() as u32 + 1),
                title: string(node, "title").unwrap_or_else(|| "Default".to_string()),
                use_second_weapon_set: flag(node, "useSecondWeaponSet"),
                slots: load_slots(node),
            }),
            _ => {}
        }
    }
    if sets.is_empty() {
        // Builds from before item sets list the slots directly
        sets.push(ItemSet {
            id: 1,
            title: "Default".to_string(),
            use_second_weapon_set: flag(section, "useSecondWeaponSet"),
            slots: load_slots(section),
        });
    }
    (
        items,
        active_id(section.attr("activeItemSet"), sets.iter().map(|set| set.id)),
        sets,
    )
}

fn load_slots(node: &Element) -> BTreeMap<String, Slot> {
    node.elements()
        .filter(|child| child.name == "Slot")
        .filter_map(|slot| {
            let item_id = number(slot.attr("itemId")).filter(|id| *id > 0)?;
            Some((
                string(slot, "name")?,
                Slot {
                    item_id,
                    active: flag(slot, "active"),
                },
            ))
        })
        .collect()
}

impl Config {
    fn load(section: &Element) -> Config {
        let sets: Vec<&Element> = section
            .elements()
            .filter(|child| child.name == "ConfigSet")
            .collect();
        let ids = sets.iter().map(|set| number(set.attr("id")).unwrap_or(1));
        let active = active_id(section.attr("activeConfigSet"), ids.clone());
        let set = ids.zip(&sets).find(|(id, _)| *id == active);
        // Builds from before configuration sets list the choices directly
        let set = set.map_or(section, |(_, set)| set);

        let mut config = Config::default();
        for child in set.elements() {
            if child.name == "CustomModifierBlock" {
                if child.attr("enabled").is_none_or(|value| value == "true") {
                    config.custom_mods.extend(child.texts().map(str::to_string));
                }
                continue;
            }
            let value = number(child.attr("number"))
                .map(ConfigValue::Number)
                .or_else(|| string(child, "string").map(ConfigValue::Text))
                .or_else(|| Some(ConfigValue::Bool(child.attr("boolean")? == "true")));
            let (Some(name), Some(value)) = (string(child, "name"), value) else {
                continue;
            };
            match child.name.as_str() {
                "Input" => config.inputs.insert(name, value),
                // As in Lua, which keeps only numbers as placeholders
                "Placeholder" if matches!(value, ConfigValue::Text(_)) => {
                    config.inputs.insert(name, value)
                }
                "Placeholder" => config.placeholders.insert(name, value),
                _ => None,
            };
        }
        // Builds from before blocks hold the custom modifiers as one input
        if let Some(ConfigValue::Text(text)) = config.inputs.remove("customMods")
            && config
                .custom_mods
                .iter()
                .all(|block| block.trim().is_empty())
        {
            config.custom_mods.push(text);
        }
        config
    }
}

impl Spec {
    fn load(node: &Element) -> Result<Spec, Error> {
        fn required<T: FromStr>(node: &Element, name: &str) -> Result<T, Error> {
            number(node.attr(name)).ok_or_else(|| {
                Error::Build(format!(
                    "'{}' element needs a number in '{name}'",
                    node.name
                ))
            })
        }

        let mut spec = Spec {
            title: string(node, "title"),
            // defaultTreeVersion in src/GameVersions.lua
            tree_version: string(node, "treeVersion").unwrap_or_else(|| "3_6".to_string()),
            class_id: 0,
            ascend_class_id: 0,
            secondary_ascend_class_id: 0,
            nodes: BTreeSet::new(),
            cluster_hash_format: number(node.attr("clusterHashFormatVersion"))
                .unwrap_or(if node.attr("nodes").is_some() { 1 } else { 2 }),
            masteries: BTreeMap::new(),
            jewels: BTreeMap::new(),
            overrides: BTreeMap::new(),
        };
        for sockets in node.elements().filter(|child| child.name == "Sockets") {
            for socket in sockets.elements().filter(|child| child.name == "Socket") {
                let item_id: u32 = required(socket, "itemId")?;
                if item_id > 0 {
                    spec.jewels.insert(required(socket, "nodeId")?, item_id);
                }
            }
        }
        if let Some(nodes) = node.attr("nodes") {
            spec.class_id = required(node, "classId")?;
            spec.ascend_class_id = required(node, "ascendClassId")?;
            spec.secondary_ascend_class_id =
                number(node.attr("secondaryAscendClassId")).unwrap_or(0);
            spec.nodes = nodes.split(',').filter_map(|id| number(Some(id))).collect();
            // "{node,effect},{node,effect}"
            for pair in node.attr("masteryEffects").unwrap_or("").split('}') {
                let pair = pair.trim_start_matches([',', '{']).split_once(',');
                if let Some((mastery, effect)) = pair
                    && let (Some(mastery), Some(effect)) =
                        (number(Some(mastery)), number(Some(effect)))
                {
                    spec.masteries.insert(mastery, effect);
                }
            }
            for overrides in node.elements().filter(|child| child.name == "Overrides") {
                for child in overrides.elements() {
                    spec.overrides.insert(
                        required(child, "nodeId")?,
                        string(child, "dn").unwrap_or_default(),
                    );
                }
            }
        } else if let Some(url) = node.elements().filter(|child| child.name == "URL").last() {
            let url = url
                .texts()
                .next()
                .ok_or_else(|| Error::Build("'URL' element missing content".to_string()))?;
            spec.load_url(url)?;
        }
        Ok(spec)
    }

    /// Reads the official tree link format, which older builds use instead of the `nodes` attribute.
    fn load_url(&mut self, url: &str) -> Result<(), Error> {
        let invalid = || Error::Build("invalid tree link".to_string());
        let data = code::decode_base64(url.rsplit('/').next().unwrap_or(url));
        let (header, mut rest) = data.split_at_checked(6).ok_or_else(invalid)?;
        let version = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
        if version > 6 {
            return Err(Error::Build(format!("unknown tree link version {version}")));
        }
        self.class_id = header[4].into();
        if version >= 4 {
            self.ascend_class_id = (header[5] & 3).into();
            self.secondary_ascend_class_id = (header[5] >> 2 & 3).into();
        }

        let ids = |bytes: &[u8]| -> Vec<u32> {
            bytes
                .as_chunks()
                .0
                .iter()
                .map(|id| u16::from_be_bytes(*id).into())
                .collect()
        };
        if version < 5 {
            // Version 4 has one more byte, the fullscreen flag, before the nodes
            let start = if version == 4 { 1 } else { 0 };
            self.nodes = ids(rest.get(start..).unwrap_or_default())
                .into_iter()
                .collect();
            return Ok(());
        }
        let mut section = |size: usize| -> Result<Vec<u32>, Error> {
            let (&count, tail) = rest.split_first().ok_or_else(invalid)?;
            let (bytes, tail) = tail
                .split_at_checked(usize::from(count) * size)
                .ok_or_else(invalid)?;
            rest = tail;
            Ok(ids(bytes))
        };
        self.nodes = section(2)?.into_iter().collect();
        self.nodes
            .extend(section(2)?.into_iter().map(|id| id + 65536));
        if version >= 6 {
            self.masteries = section(4)?
                .as_chunks()
                .0
                .iter()
                .map(|&[effect, mastery]| (mastery, effect))
                .collect();
        }
        Ok(())
    }
}
