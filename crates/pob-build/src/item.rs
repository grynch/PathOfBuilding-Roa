//! The item text that Path of Building saves (`ItemClass:BuildRaw` in `src/Classes/Item.lua`).
//!
//! Only what the text itself says is read. The Lua loader also looks up base items and parses modifiers,
//! which needs game data.

use crate::number;
use crate::xml::{Element, is_space};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Relic,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub rarity: Rarity,
    /// The name of a rare or unique item.
    pub title: Option<String>,
    /// The base name. On a magic item it includes the affix names. See [`Item::base_name`].
    pub type_line: String,
    /// The `Key: value` lines in saved order, such as `Item Level`, `Prefix` and `LevelReq`.
    pub properties: Vec<(String, String)>,
    pub sockets: Vec<Socket>,
    /// Such as `Shaper` or `Searing Exarch`.
    pub influences: Vec<String>,
    pub corrupted: bool,
    pub mirrored: bool,
    pub split: bool,
    pub fractured: bool,
    pub synthesised: bool,
    /// One entry for each saved line. The Lua loader joins two lines when its modifier parser needs both.
    pub mods: Vec<ModLine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Socket {
    pub color: char,
    /// Sockets with the same group are linked.
    pub group: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModSection {
    Enchant,
    Scourge,
    Implicit,
    Explicit,
    Crucible,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModLine {
    pub section: ModSection,
    pub text: String,
    /// The `{key:value}` prefixes in saved order. The value is empty for a flag such as `{crafted}`.
    pub annotations: Vec<(String, String)>,
}

impl Item {
    /// The first property with this key.
    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn item_level(&self) -> Option<u32> {
        number(self.property("Item Level"))
    }

    pub fn quality(&self) -> Option<i32> {
        number(self.property("Quality"))
    }

    /// The selected variant, counted from 1. The Lua loader falls back to the last variant.
    pub fn variant(&self) -> Option<usize> {
        let count = self
            .properties
            .iter()
            .filter(|(key, _)| key == "Variant")
            .count();
        let selected = number(self.property("Selected Variant"));
        if count == 0 {
            selected
        } else {
            Some(selected.unwrap_or(count).min(count))
        }
    }

    /// Finds the base of the item among the names of all bases. This is the longest base name inside the
    /// type line, which removes the affix names of a magic item.
    pub fn base_name<'a>(&self, bases: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
        let exact_only = !matches!(self.rarity, Rarity::Normal | Rarity::Magic);
        bases
            .into_iter()
            .filter(|base| {
                if exact_only {
                    self.type_line == *base
                } else {
                    self.type_line.contains(base)
                }
            })
            .max_by_key(|base| base.len())
    }

    pub(crate) fn load(element: &Element) -> Option<Item> {
        let mut item = parse_text(number(element.attr("id"))?, element.texts().next()?)?;
        for (attribute, key) in [
            ("variant", "Selected Variant"),
            ("variantAlt", "Selected Alt Variant"),
            ("variantAlt2", "Selected Alt Variant Two"),
            ("variantAlt3", "Selected Alt Variant Three"),
            ("variantAlt4", "Selected Alt Variant Four"),
            ("variantAlt5", "Selected Alt Variant Five"),
        ] {
            if let Some(value) = element.attr(attribute)
                && item.property(key).is_none()
            {
                item.properties.push((key.to_string(), value.to_string()));
            }
        }
        // Old builds keep the rolls outside the text. An id counts the modifier lines from 1.
        // shortcut: ids are off after a line the Lua loader joins or adds from the base, so they only fill
        // in lines without a {range:} prefix. Revisit when modifiers are parsed.
        for range in element.elements().filter(|child| child.name == "ModRange") {
            let id: usize = number(range.attr("id")).unwrap_or(0);
            if let Some(line) = id.checked_sub(1).and_then(|index| item.mods.get_mut(index))
                && line.range().is_none()
            {
                line.annotations.push((
                    "range".to_string(),
                    range.attr("range").unwrap_or("1").to_string(),
                ));
            }
        }
        Some(item)
    }
}

impl ModLine {
    pub fn annotation(&self, key: &str) -> Option<&str> {
        self.annotations
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// Where between the ends of a `(10-20)` range the modifier rolled, from 0 to 1.
    pub fn range(&self) -> Option<f64> {
        self.annotation("range")?.parse().ok()
    }

    /// Whether the line belongs to this variant. Lines without variants belong to all of them.
    pub fn has_variant(&self, variant: usize) -> bool {
        has_variant(&self.annotations, variant)
    }
}

fn has_variant(annotations: &[(String, String)], variant: usize) -> bool {
    annotations
        .iter()
        .find(|(key, _)| key == "variant")
        .is_none_or(|(_, ids)| ids.split(',').any(|id| id.trim().parse() == Ok(variant)))
}

/// Splits the `{key:value}` annotations from the text of a line.
fn split_annotations(line: &str) -> (Vec<(String, String)>, String) {
    let mut annotations = Vec::new();
    let mut text = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else {
            break;
        };
        let annotation = &rest[start + 1..start + len];
        let (key, value) = annotation.split_once(':').unwrap_or((annotation, ""));
        annotations.push((key.to_string(), value.to_string()));
        text.push_str(&rest[..start]);
        rest = &rest[start + len + 1..];
    }
    (annotations, text + rest)
}

fn parse_sockets(text: &str) -> Vec<Socket> {
    let mut group = 0;
    let mut sockets = Vec::new();
    for c in text.chars() {
        match c {
            'R' | 'G' | 'B' | 'W' | 'A' => sockets.push(Socket { color: c, group }),
            ' ' => group += 1,
            _ => {}
        }
    }
    sockets
}

fn parse_text(id: u32, text: &str) -> Option<Item> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.trim_matches(is_space))
        .filter(|line| !line.is_empty())
        .collect();
    let mut rest = lines.as_slice();
    let mut rarity = Rarity::Unique;
    if let Some(name) = rest.first()?.strip_prefix("Rarity: ") {
        rarity = match name.to_ascii_uppercase().as_str() {
            "NORMAL" => Rarity::Normal,
            "MAGIC" => Rarity::Magic,
            "RARE" => Rarity::Rare,
            "RELIC" => Rarity::Relic,
            _ => Rarity::Unique,
        };
        rest = &rest[1..];
    }
    if rarity == Rarity::Unique && lines.iter().any(|line| line.starts_with("Foil Unique")) {
        rarity = Rarity::Relic;
    }
    let mut title = None;
    if !matches!(rarity, Rarity::Normal | Rarity::Magic) && !lines.contains(&"Unidentified") {
        title = Some(rest.first()?.to_string());
        rest = &rest[1..];
    }
    let mut item = Item {
        id,
        rarity,
        title,
        type_line: rest.first()?.to_string(),
        properties: Vec::new(),
        sockets: Vec::new(),
        influences: Vec::new(),
        corrupted: false,
        mirrored: false,
        split: false,
        fractured: false,
        synthesised: false,
        mods: Vec::new(),
    };
    rest = &rest[1..];

    // Everything before the "Implicits" line describes the item. Very old builds don't have the line, and
    // their modifiers start at the first line that is not a property.
    let has_implicits_line = rest.iter().any(|line| line.starts_with("Implicits: "));
    let mut in_header = true;
    let mut implicits = 0;
    for &line in rest {
        match line {
            "Corrupted" => item.corrupted = true,
            "Mirrored" => item.mirrored = true,
            "Split" => item.split = true,
            "Fractured Item" => item.fractured = true,
            "Synthesised Item" => item.synthesised = true,
            "Unidentified" => {}
            _ if line.starts_with("Foil Unique") => {}
            _ if in_header && line.ends_with(" Item") => {
                item.influences
                    .push(line[..line.len() - " Item".len()].to_string());
            }
            _ if in_header && !line.starts_with('{') && line.contains(": ") => {
                let (key, value) = line.split_once(": ")?;
                match key {
                    "Implicits" => {
                        implicits = number(Some(value)).unwrap_or(0);
                        in_header = false;
                    }
                    "Sockets" => item.sockets = parse_sockets(value),
                    _ => item.properties.push((key.to_string(), value.to_string())),
                }
            }
            _ if in_header && line.starts_with("Requires Class ") => {
                item.properties.push((
                    "Requires Class".to_string(),
                    line["Requires Class ".len()..].to_string(),
                ));
            }
            _ => {
                let (annotations, text) = split_annotations(line);
                if in_header && (has_implicits_line || text == item.type_line) {
                    // The base again. Items whose variants have different bases list one line for each.
                    if item
                        .variant()
                        .is_none_or(|variant| has_variant(&annotations, variant))
                    {
                        item.type_line = text;
                    }
                    continue;
                }
                in_header = false;
                let has = |flag| annotations.iter().any(|(key, _)| key == flag);
                let section = if has("enchant") || (has("crafted") && item.mods.len() < implicits) {
                    ModSection::Enchant
                } else if has("scourge") {
                    ModSection::Scourge
                } else if has("implicit") || (!has("crafted") && item.mods.len() < implicits) {
                    ModSection::Implicit
                } else if has("crucible") {
                    ModSection::Crucible
                } else {
                    ModSection::Explicit
                };
                item.mods.push(ModLine {
                    section,
                    text,
                    annotations,
                });
            }
        }
    }
    Some(item)
}
