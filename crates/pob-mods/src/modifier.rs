use std::collections::BTreeMap;

use crate::lua::{Field, Fields, Key, LuaValue, Table};
use crate::tag::Tag;

/// How a modifier combines with others of the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModType {
    Base,
    Inc,
    More,
    Override,
    Flag,
    List,
    Max,
    Min,
    Chance,
    Dummy,
    /// The type spelled `"Flag"` in Lua, which only `CanNotUseItem` uses. It
    /// has a number value and is not the same as [`ModType::Flag`] (`"FLAG"`).
    CanNotUseItem,
}

const MOD_TYPES: [(ModType, &str); 11] = [
    (ModType::Base, "BASE"),
    (ModType::Inc, "INC"),
    (ModType::More, "MORE"),
    (ModType::Override, "OVERRIDE"),
    (ModType::Flag, "FLAG"),
    (ModType::List, "LIST"),
    (ModType::Max, "MAX"),
    (ModType::Min, "MIN"),
    (ModType::Chance, "CHANCE"),
    (ModType::Dummy, "DUMMY"),
    (ModType::CanNotUseItem, "Flag"),
];

impl Field for ModType {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        let name = String::read(value)?;
        MOD_TYPES
            .iter()
            .find(|(_, lua)| *lua == name)
            .map(|(mod_type, _)| *mod_type)
            .ok_or_else(|| format!("unknown modifier type {name}"))
    }

    fn write(self) -> Option<LuaValue> {
        let (_, lua) = MOD_TYPES.iter().find(|(mod_type, _)| *mod_type == self)?;
        lua.to_string().write()
    }
}

/// The value of a modifier. `LIST` modifiers carry strings and tables; the
/// fields of a table depend on the modifier name.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
    String(String),
    /// A modifier inside another one, such as the `mod` field of a
    /// `MinionModifier` value.
    Mod(Box<Mod>),
    List(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    fn from_lua(value: LuaValue) -> Result<Value, String> {
        let table = match value {
            LuaValue::Bool(b) => return Ok(Value::Bool(b)),
            LuaValue::Number(n) => return Ok(Value::Number(n)),
            LuaValue::String(s) => return Ok(Value::String(s)),
            LuaValue::Table(table) => table,
        };
        let has = |name: &str| table.contains_key(&Key::Str(name.to_owned()));
        if ["name", "type", "flags", "keywordFlags"]
            .into_iter()
            .all(has)
        {
            return Mod::from_table(table).map(|m| Value::Mod(Box::new(m)));
        }
        if table.contains_key(&Key::Int(1)) {
            return Vec::read(Some(LuaValue::Table(table))).map(Value::List);
        }
        table
            .into_iter()
            .map(|(key, value)| match key {
                Key::Str(name) => match Value::from_lua(value) {
                    Ok(value) => Ok((name, value)),
                    Err(e) => Err(format!("{name}: {e}")),
                },
                Key::Int(i) => Err(format!("unexpected index {i} in a value table")),
            })
            .collect::<Result<_, _>>()
            .map(Value::Table)
    }

    fn into_lua(self) -> LuaValue {
        LuaValue::Table(match self {
            Value::Number(n) => return LuaValue::Number(n),
            Value::Bool(b) => return LuaValue::Bool(b),
            Value::String(s) => return LuaValue::String(s),
            Value::Mod(m) => m.into_table(),
            Value::List(list) => (1..)
                .map(Key::Int)
                .zip(list.into_iter().map(Value::into_lua))
                .collect(),
            Value::Table(table) => table
                .into_iter()
                .map(|(k, v)| (Key::Str(k), v.into_lua()))
                .collect(),
        })
    }
}

impl Field for Value {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        Value::from_lua(value.ok_or("missing")?)
    }

    fn write(self) -> Option<LuaValue> {
        Some(self.into_lua())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mod {
    pub name: String,
    pub mod_type: ModType,
    pub value: Value,
    /// `ModFlag` bits from `src/Data/Global.lua`.
    pub flags: u32,
    /// `KeywordFlag` bits from `src/Data/Global.lua`.
    pub keyword_flags: u32,
    pub source: Option<String>,
    /// Applied in order.
    pub tags: Vec<Tag>,
}

impl Mod {
    /// A modifier with no flags, source or tags.
    pub fn new(name: impl Into<String>, mod_type: ModType, value: Value) -> Mod {
        Mod {
            name: name.into(),
            mod_type,
            value,
            flags: 0,
            keyword_flags: 0,
            source: None,
            tags: Vec::new(),
        }
    }

    /// Converts a modifier table, such as one read with [`crate::lua::parse`].
    pub fn from_lua(value: LuaValue) -> Result<Mod, String> {
        match value {
            LuaValue::Table(table) => Mod::from_table(table),
            other => Err(format!("expected a modifier table, found {other}")),
        }
    }

    pub fn into_lua(self) -> LuaValue {
        LuaValue::Table(self.into_table())
    }

    fn from_table(table: Table) -> Result<Mod, String> {
        let mut fields = Fields(table);
        let name: String = fields.take("name")?;
        let in_mod = |e| format!("modifier {name}: {e}");
        let mod_type = fields.take("type").map_err(in_mod)?;
        let value = match mod_type {
            ModType::Base | ModType::Inc | ModType::More | ModType::Max | ModType::Min => {
                fields.take("value").map(Value::Number)
            }
            _ => fields.take("value"),
        }
        .map_err(in_mod)?;
        let flags = fields.take("flags").map_err(in_mod)?;
        let keyword_flags = fields.take("keywordFlags").map_err(in_mod)?;
        let source = fields.take("source").map_err(in_mod)?;
        let mut tags = Vec::new();
        while let Some(tag) = fields.0.remove(&Key::Int(tags.len() as i64 + 1)) {
            let LuaValue::Table(tag) = tag else {
                return Err(in_mod(format!("expected a tag table, found {tag}")));
            };
            tags.push(Tag::from_table(tag).map_err(in_mod)?);
        }
        // Lua reads tags with `ipairs`, which stops at the first gap. A few
        // cached modifiers have one, and Lua ignores the tags after it.
        fields.0.retain(|key, _| !matches!(key, Key::Int(_)));
        fields.finish().map_err(in_mod)?;
        Ok(Mod {
            name,
            mod_type,
            value,
            flags,
            keyword_flags,
            source,
            tags,
        })
    }

    fn into_table(self) -> Table {
        let Mod {
            name,
            mod_type,
            value,
            flags,
            keyword_flags,
            source,
            tags,
        } = self;
        let tags = tags
            .into_iter()
            .map(|tag| LuaValue::Table(tag.into_table()));
        let fields = [
            ("name", name.write()),
            ("type", mod_type.write()),
            ("value", value.write()),
            ("flags", flags.write()),
            ("keywordFlags", keyword_flags.write()),
            ("source", source.write()),
        ];
        fields
            .into_iter()
            .filter_map(|(name, value)| Some((Key::Str(name.to_owned()), value?)))
            .chain((1..).map(Key::Int).zip(tags))
            .collect()
    }
}
