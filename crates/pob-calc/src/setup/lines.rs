//! Modifiers of a text line.
//!
//! `src/Data/ModCache.lua` holds the modifiers of the lines that the game data contains. A build has
//! others, mostly the same lines with other numbers. Those are worked out from the stored lines that
//! differ only in their numbers. This is not a port of `src/Modules/ModParser.lua`: a line that has no
//! such match is reported as unknown.

use std::collections::HashMap;

use super::Gaps;
use pob_mods::lua::{self, Key, LuaValue};
use pob_mods::{Mod, ModCache, ModType, Value};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Parsed {
    Mods(Vec<Mod>),
    /// The Lua parser does not understand the line, so it has no effect.
    NotUnderstood,
    /// The Lua parser may understand the line, but nothing here says how.
    Unknown,
}

pub(crate) struct Lines {
    cache: ModCache,
    /// Stored lines by their lower-case text with `#` for each number.
    by_shape: HashMap<String, Vec<String>>,
}

impl Lines {
    pub(crate) fn new(cache: ModCache) -> Lines {
        let mut by_shape: HashMap<String, Vec<String>> = HashMap::new();
        for line in cache.lines.keys() {
            let (shape, _) = split_numbers(&line.to_lowercase(), false);
            by_shape.entry(shape).or_default().push(line.clone());
        }
        Lines { cache, by_shape }
    }

    /// The names of all stored modifiers.
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        let mods = self
            .cache
            .lines
            .values()
            .filter_map(|line| line.mods.as_ref());
        mods.flatten().map(|m| m.name.as_str())
    }

    /// `modLib.parseMod`.
    pub(crate) fn parse(&self, line: &str) -> Parsed {
        match self.cache.lines.get(line) {
            Some(parsed) => match (&parsed.mods, &parsed.extra) {
                (Some(mods), None) => Parsed::Mods(mods.clone()),
                _ => Parsed::NotUnderstood,
            },
            None => special(line).unwrap_or_else(|| self.infer(line)),
        }
    }

    /// The stats of a passive, `ProcessStats` in `src/Classes/PassiveTree.lua`. A line that has no
    /// meaning alone is joined with the lines after it.
    pub(super) fn parse_all(&self, stats: &[String], gaps: &mut Gaps) -> Vec<Mod> {
        let lines: Vec<&str> = stats.iter().flat_map(|stat| stat.lines()).collect();
        let mut mods = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            let mut end = i + 1;
            let mut parsed = self.parse(lines[i]);
            while !matches!(parsed, Parsed::Mods(_)) && end < lines.len() {
                end += 1;
                let joined = self.parse(&lines[i..end].join(" "));
                if matches!(joined, Parsed::Mods(_)) {
                    parsed = joined;
                } else if end == lines.len() {
                    end = i + 1;
                    break;
                }
            }
            match parsed {
                Parsed::Mods(found) => mods.extend(found),
                Parsed::NotUnderstood => {}
                Parsed::Unknown => {
                    gaps.lines.insert(lines[i].to_owned());
                }
            }
            i = end;
        }
        mods
    }

    /// Works out the modifiers from stored lines with the same words. Every number in them must be
    /// either the same in all of those lines, or always one of the numbers in the line.
    fn infer(&self, line: &str) -> Parsed {
        let lower = line
            .to_lowercase()
            .replace("while you have fortify", "while fortified")
            .replace("to elemental resistance", "to all elemental resistances")
            .replace("resistancess", "resistances");
        let (shape, numbers) = split_numbers(&lower, false);
        let examples = self.by_shape.get(&shape).into_iter().flatten();
        let mut results = None;
        let mut known = Vec::new();
        let mut not_understood = 0;
        for example in examples.filter(|example| *example != line) {
            let parsed = &self.cache.lines[example];
            let (Some(mods), None) = (&parsed.mods, &parsed.extra) else {
                not_understood += 1;
                continue;
            };
            let text = mods.iter().cloned().map(Mod::into_lua);
            let table = LuaValue::Table((1..).map(Key::Int).zip(text).collect()).to_string();
            let (result, values) = split_numbers(&table, true);
            if results.get_or_insert_with(|| result.clone()) != &result {
                return Parsed::Unknown;
            }
            known.push((split_numbers(example, false).1, values));
        }
        match results {
            None if not_understood > 1 => Parsed::NotUnderstood,
            Some(result) if not_understood == 0 => fill(&result, &numbers, &known)
                .and_then(|text| read_mods(&text))
                .map_or(Parsed::Unknown, Parsed::Mods),
            _ => Parsed::Unknown,
        }
    }
}

/// The `ModParser.lua` rules whose result is text from the line, and those for older lines that
/// have no stored form: Thread of Hope and the keystone Acrobatics.
fn special(line: &str) -> Option<Parsed> {
    let text = |name: &str, value: String| {
        let m = Mod::new(name, ModType::List, Value::String(value));
        Some(Parsed::Mods(vec![m]))
    };
    if let Some(added) = line.strip_prefix("Added Small Passive Skills also grant: ") {
        return text("AddToClusterJewelNode", added.to_owned());
    }
    let lower = line.to_lowercase();
    if lower == "passives in radius can be allocated without being connected to your tree" {
        let data = [
            (
                "key".to_owned(),
                Value::String("intuitiveLeapLike".to_owned()),
            ),
            ("value".to_owned(), Value::Bool(true)),
        ];
        let data = Value::Table(data.into());
        return Some(Parsed::Mods(vec![Mod::new(
            "JewelData",
            ModType::List,
            data,
        )]));
    }
    if let Some(passive) = lower.strip_prefix("allocates ")
        && !passive.contains(" if you have the matching modifier")
    {
        return text("GrantedPassive", passive.to_owned());
    }
    if lower
        .starts_with("30% chance to dodge attack hits. 50% less armour, 30% less energy shield,")
    {
        let mods = [
            ("AttackDodgeChance", ModType::Base, 30.0),
            ("Armour", ModType::More, -50.0),
            ("EnergyShield", ModType::More, -30.0),
            ("BlockChance", ModType::More, -30.0),
            ("SpellBlockChance", ModType::More, -30.0),
        ];
        let mods =
            mods.map(|(name, mod_type, value)| Mod::new(name, mod_type, Value::Number(value)));
        return Some(Parsed::Mods(mods.into()));
    }
    None
}

/// Replaces each `#` of a stored result by the number that the line implies.
fn fill(result: &str, numbers: &[f64], known: &[(Vec<f64>, Vec<f64>)]) -> Option<String> {
    // A number that is the same in all stored lines may still depend on a number of the line that
    // never varies in them, such as a percentage stored as a fraction.
    let explained = numbers.iter().enumerate().all(|(n, number)| {
        let varies = known.iter().any(|(line, _)| line[n] != known[0].0[n]);
        let copied = (0..known[0].1.len()).any(|i| {
            known
                .iter()
                .all(|(line, values)| values[i].abs() == line[n])
        });
        varies || copied || known[0].0[n] == *number
    });
    let mut parts = result.split('#');
    let mut text = parts.next()?.to_owned();
    for (i, part) in parts.enumerate() {
        let constant = |(_, values): &(Vec<f64>, Vec<f64>)| values[i] == known[0].1[i];
        let mut candidates = Vec::new();
        let is_flags = text.ends_with("lags=");
        if known.iter().all(constant) && (explained || is_flags) {
            candidates.push(known[0].1[i]);
        }
        for (n, number) in numbers.iter().enumerate() {
            for sign in [1.0, -1.0] {
                if known
                    .iter()
                    .all(|(line, values)| values[i] == sign * line[n])
                {
                    candidates.push(sign * number);
                }
            }
        }
        let value = *candidates.first()?;
        if candidates.iter().any(|other| *other != value) {
            return None;
        }
        text.push_str(&value.to_string());
        text.push_str(part);
    }
    Some(text)
}

fn read_mods(text: &str) -> Option<Vec<Mod>> {
    let Ok(Some(LuaValue::Table(mods))) = lua::parse(text) else {
        return None;
    };
    mods.into_values().map(|m| Mod::from_lua(m).ok()).collect()
}

/// Replaces each number by `#`. A minus sign belongs to the number only if `signed` is set and no
/// text comes before it.
pub(crate) fn split_numbers(text: &str, signed: bool) -> (String, Vec<f64>) {
    let mut shape = String::new();
    let mut numbers = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        let number = &rest[start..start + number_len(&rest[start..])];
        let mut before = &rest[..start];
        let mut value: f64 = number.parse().unwrap_or(0.0);
        if signed && let Some(head) = before.strip_suffix("=-") {
            before = &rest[..head.len() + 1];
            value = -value;
        }
        shape.push_str(before);
        shape.push('#');
        numbers.push(value);
        rest = &rest[start + number.len()..];
    }
    (shape + rest, numbers)
}

/// The length of the match of `%d+%.?%d*`, but without a dot that no digit follows.
pub(crate) fn number_len(text: &str) -> usize {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let whole = digits(text);
    match text[whole..].strip_prefix('.').map(digits) {
        Some(fraction) if fraction > 0 => whole + 1 + fraction,
        _ => whole,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines whose modifiers depend on their numbers in a way that the other stored lines hide.
    const KNOWN_WRONG: [&str; 3] = [
        "Gain a random Shrine Buff for 2.5 seconds when you Kill a Rare or Unique Enemy",
        "100% chance to Defend with 200% of Armour",
        "15% chance for Poisons inflicted with this Weapon to deal 100% more Damage",
    ];

    /// Leaves out each stored line in turn and works it out from the others.
    #[test]
    fn inferred_lines_match_the_stored_ones() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/Data/ModCache.lua");
        let lines = Lines::new(ModCache::parse(&std::fs::read_to_string(path).unwrap()).unwrap());
        let mut inferred = 0;
        let mut wrong = Vec::new();
        let stored = lines.cache.lines.iter();
        for (line, stored) in stored.filter(|(line, _)| !KNOWN_WRONG.contains(&line.as_str())) {
            match (lines.infer(line), &stored.mods, &stored.extra) {
                (Parsed::Mods(mods), Some(stored), None) if mods == *stored => inferred += 1,
                (Parsed::Unknown, ..) => {}
                (Parsed::NotUnderstood, None, _) | (Parsed::NotUnderstood, _, Some(_)) => {}
                (parsed, ..) => wrong.push(format!("{line}: {parsed:?}\n    stored: {stored:?}")),
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
        assert!(inferred > 5_000, "only {inferred} lines inferred");
    }
}
