use std::collections::HashMap;

use crate::lua::{Key, LuaValue, Parser, Table};
use crate::modifier::Mod;

/// What the Lua parser made of one text line.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedLine {
    /// `None` if the parser does not support the line. An empty list means
    /// that the line is known and has no effect on calculations.
    pub mods: Option<Vec<Mod>>,
    /// The part of the line that the parser did not understand.
    pub extra: Option<String>,
}

/// Parsed modifiers by item or passive text line.
///
/// Jewel functions (`JewelFunc` and `ExtraJewelFunc`) are not in the cache,
/// because `main:SaveModCache` leaves them out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModCache {
    pub lines: HashMap<String, ParsedLine>,
}

impl ModCache {
    /// Reads the text of `src/Data/ModCache.lua`.
    pub fn parse(text: &str) -> Result<ModCache, String> {
        let mut lines = HashMap::new();
        for (number, statement) in (1..).zip(text.lines()) {
            // The statements that split the table over several functions.
            if matches!(
                statement,
                "local c = {}" | "(function()" | "end)();(function()" | "end)();" | "return c"
            ) {
                continue;
            }
            let (line, parsed) =
                parse_entry(statement).map_err(|e| format!("ModCache line {number}: {e}"))?;
            lines.insert(line, parsed);
        }
        Ok(ModCache { lines })
    }
}

/// Reads `c["text line"]={mods,"extra"}`.
fn parse_entry(statement: &str) -> Result<(String, ParsedLine), String> {
    let mut parser = Parser::new(statement);
    parser.expect("c[")?;
    let line = parser.string()?;
    parser.expect("]=")?;
    let Some(LuaValue::Table(mut entry)) = parser.value()? else {
        return Err("expected a table".to_owned());
    };
    parser.end()?;

    let mods = match entry.remove(&Key::Int(1)) {
        None => None,
        Some(LuaValue::Table(mods)) => Some(parse_mods(mods)?),
        Some(other) => return Err(format!("expected a modifier list, found {other}")),
    };
    let extra = match entry.remove(&Key::Int(2)) {
        None => None,
        Some(LuaValue::String(extra)) => Some(extra),
        Some(other) => return Err(format!("expected the unparsed text, found {other}")),
    };
    if let Some(key) = entry.keys().next() {
        return Err(format!("unexpected key {key:?}"));
    }
    Ok((line, ParsedLine { mods, extra }))
}

fn parse_mods(table: Table) -> Result<Vec<Mod>, String> {
    (1..)
        .zip(table)
        .map(|(i, (key, value))| {
            if key != Key::Int(i) {
                return Err(format!("expected modifier {i}, found {key:?}"));
            }
            Mod::from_lua(value)
        })
        .collect()
}
