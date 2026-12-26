//! Reads the game data that the Lua program keeps as Lua source files.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use pob_mods::ModCache;
use pob_mods::lua::{self, Key, LuaValue, Table};

use super::lines::Lines;

/// Everything from the `src` folder that turning a build into modifiers needs.
pub struct GameData {
    pub(crate) source: PathBuf,
    pub(crate) lines: Lines,
    /// `data.itemBases` by base name.
    pub(crate) bases: HashMap<String, Table>,
    /// Which numbers of a line scale, by line with `#` for each number.
    pub(crate) scalability: Table,
    /// `src/Data/ClusterJewels.lua`.
    pub(crate) cluster_jewels: Table,
    pub(crate) pantheons: Table,
    pub(crate) character: HashMap<String, f64>,
    /// The source text of `src/Modules/ConfigOptions.lua`.
    pub(crate) config_options: String,
}

impl GameData {
    /// Reads the data below `source`, which is the `src` folder of this repository.
    pub fn load(source: &Path) -> Result<GameData, String> {
        let cache = ModCache::parse(&read(&source.join("Data/ModCache.lua"))?)?;
        let mut bases = HashMap::new();
        let folder = source.join("Data/Bases");
        let files = fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for file in files {
            let path = file.map_err(|e| e.to_string())?.path();
            read_bases(&read(&path)?, &mut bases)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let misc = strip(&read(&source.join("Data/Misc.lua"))?);
        let character = literal_after(&misc, "data.characterConstants=")?;
        Ok(GameData {
            source: source.to_owned(),
            lines: Lines::new(cache),
            bases,
            scalability: returned_table(source, "Data/ModScalability.lua")?,
            cluster_jewels: returned_table(source, "Data/ClusterJewels.lua")?,
            pantheons: returned_table(source, "Data/Pantheons.lua")?,
            character: character
                .into_iter()
                .filter_map(|entry| match entry {
                    (Key::Str(name), LuaValue::Number(n)) => Some((name, n)),
                    _ => None,
                })
                .collect(),
            config_options: read(&source.join("Modules/ConfigOptions.lua"))?,
        })
    }

    /// The parts of one passive tree file that `names` lists.
    pub(crate) fn tree(&self, version: &str, names: &[&str]) -> Result<Table, String> {
        let path = self.source.join("TreeData").join(version).join("tree.lua");
        let text = strip(&read(&path)?);
        let text = text.strip_prefix("return").unwrap_or(&text);
        names
            .iter()
            .map(|name| {
                let value = field_text(text, name).ok_or_else(|| format!("no {name}"))?;
                let value = lua::parse(value)?.ok_or_else(|| format!("{name} is nil"))?;
                Ok((Key::Str((*name).to_owned()), value))
            })
            .collect::<Result<_, String>>()
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn returned_table(source: &Path, name: &str) -> Result<Table, String> {
    literal_after(&strip(&read(&source.join(name))?), "return").map_err(|e| format!("{name}: {e}"))
}

/// Reads the statements `itemBases["Name"] = { ... }`.
fn read_bases(text: &str, bases: &mut HashMap<String, Table>) -> Result<(), String> {
    let text = strip(text);
    for statement in text.split("itemBases[").skip(1) {
        let (name, value) = statement.split_once("]=").ok_or("expected a base")?;
        let Some(LuaValue::String(name)) = lua::parse(name)? else {
            return Err(format!("expected a base name, found {name}"));
        };
        bases.insert(name, literal_after(value, "")?);
    }
    Ok(())
}

/// The table literal that follows the first `marker` in stripped source text.
fn literal_after(text: &str, marker: &str) -> Result<Table, String> {
    let start = text.find(marker).ok_or_else(|| format!("no {marker}"))? + marker.len();
    let text = &text[start..];
    match lua::parse(&text[..literal_len(text)])? {
        Some(LuaValue::Table(table)) => Ok(table),
        _ => Err(format!("expected a table after {marker}")),
    }
}

/// The value of a field at the top level of a stripped table literal. The tree files also hold
/// image data with fractional keys, which [`lua::parse`] does not accept.
fn field_text<'t>(table: &'t str, name: &str) -> Option<&'t str> {
    let mut rest = table.strip_prefix('{')?;
    while !rest.starts_with('}') {
        let (key, value) = rest.split_once('=')?;
        let len = literal_len(value);
        if key == format!("[\"{name}\"]") {
            return Some(&value[..len]);
        }
        rest = value[len..].trim_start_matches(',');
    }
    None
}

/// The length of the literal at the start of stripped source text.
fn literal_len(text: &str) -> usize {
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (i, b) in text.bytes().enumerate() {
        if in_string {
            match b {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b',' if depth == 0 => return i,
            b'}' if depth == 0 => return i,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// Removes comments and the whitespace outside strings, because [`lua::parse`] accepts neither.
pub(crate) fn strip(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                out.push(c);
                while let Some(c) = chars.next() {
                    out.push(c);
                    match c {
                        // A line break after a backslash is one in the text as well.
                        '\\' => out.extend(chars.next().map(|c| if c == '\n' { 'n' } else { c })),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '-' if chars.peek() == Some(&'-') => while chars.next().is_some_and(|c| c != '\n') {},
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    // Lua allows a comma after the last entry. So does `lua::parse`.
    out
}

pub(crate) trait TableExt {
    fn field(&self, name: &str) -> Option<&LuaValue>;
    fn table(&self, name: &str) -> Option<&Table>;
    fn num(&self, name: &str) -> Option<f64>;
    fn text(&self, name: &str) -> Option<&str>;
    fn is_true(&self, name: &str) -> bool;
}

impl TableExt for Table {
    fn field(&self, name: &str) -> Option<&LuaValue> {
        self.get(&Key::Str(name.to_owned()))
    }

    fn table(&self, name: &str) -> Option<&Table> {
        match self.field(name)? {
            LuaValue::Table(table) => Some(table),
            _ => None,
        }
    }

    /// Some tree files hold numbers as strings.
    fn num(&self, name: &str) -> Option<f64> {
        match self.field(name)? {
            LuaValue::Number(n) => Some(*n),
            LuaValue::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    fn text(&self, name: &str) -> Option<&str> {
        match self.field(name)? {
            LuaValue::String(s) => Some(s),
            _ => None,
        }
    }

    fn is_true(&self, name: &str) -> bool {
        self.field(name) == Some(&LuaValue::Bool(true))
    }
}

/// The strings of a list, in order.
pub(crate) fn strings(list: Option<&Table>) -> Vec<String> {
    let values = list.into_iter().flat_map(|list| list.values());
    values
        .filter_map(|value| match value {
            LuaValue::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}
