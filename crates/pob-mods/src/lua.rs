//! Reads and writes Lua table literals, as produced by `writeLuaTable` in
//! `src/Modules/Common.lua`. This is not a Lua interpreter.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum LuaValue {
    Bool(bool),
    Number(f64),
    String(String),
    Table(Table),
}

/// Integer keys sort before string keys, which is the order `writeLuaTable` uses.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Int(i64),
    Str(String),
}

pub type Table = BTreeMap<Key, LuaValue>;

/// Parses a single literal. `nil` gives `None`.
pub fn parse(text: &str) -> Result<Option<LuaValue>, String> {
    let mut parser = Parser { text, pos: 0 };
    let value = parser.value()?;
    parser.end()?;
    Ok(value)
}

pub(crate) struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Parser { text, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn eat(&mut self, token: &str) -> bool {
        let found = self.rest().starts_with(token);
        if found {
            self.pos += token.len();
        }
        found
    }

    pub(crate) fn expect(&mut self, token: &str) -> Result<(), String> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(self.error(&format!("expected `{token}`")))
        }
    }

    pub(crate) fn end(&self) -> Result<(), String> {
        if self.rest().is_empty() {
            Ok(())
        } else {
            Err(self.error("unexpected text after the value"))
        }
    }

    fn error(&self, message: &str) -> String {
        let near: String = self.rest().chars().take(30).collect();
        format!("{message} at byte {}, near `{near}`", self.pos)
    }

    fn take_while(&mut self, accept: impl Fn(u8) -> bool) -> &'a str {
        let rest = self.rest();
        let len = rest.bytes().take_while(|&b| accept(b)).count();
        self.pos += len;
        &rest[..len]
    }

    pub(crate) fn value(&mut self) -> Result<Option<LuaValue>, String> {
        match self.rest().bytes().next() {
            Some(b'{') => return self.table().map(|t| Some(LuaValue::Table(t))),
            Some(b'"') => return self.string().map(|s| Some(LuaValue::String(s))),
            Some(b'-' | b'0'..=b'9') => return self.number().map(|n| Some(LuaValue::Number(n))),
            _ => {}
        }
        let start = self.pos;
        match self.take_while(|b| b.is_ascii_alphabetic() || b == b'.') {
            "nil" => Ok(None),
            "true" => Ok(Some(LuaValue::Bool(true))),
            "false" => Ok(Some(LuaValue::Bool(false))),
            "math.huge" => Ok(Some(LuaValue::Number(f64::INFINITY))),
            _ => {
                self.pos = start;
                Err(self.error("expected a value"))
            }
        }
    }

    fn number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.eat("-math.huge") {
            return Ok(f64::NEG_INFINITY);
        }
        let digits = self.take_while(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
        digits.parse().map_err(|_| {
            self.pos = start;
            self.error("bad number")
        })
    }

    pub(crate) fn string(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            out.push_str(self.take_while(|b| b != b'"' && b != b'\\'));
            if self.eat("\"") {
                return Ok(out);
            } else if self.eat("\\n") {
                out.push('\n');
            } else if self.eat("\\\"") {
                out.push('"');
            } else if self.eat("\\\\") {
                out.push('\\');
            } else {
                return Err(self.error("unsupported escape or unterminated string"));
            }
        }
    }

    fn table(&mut self) -> Result<Table, String> {
        self.expect("{")?;
        let mut table = Table::new();
        let mut next_index = 1;
        while !self.eat("}") {
            let key = if self.eat("[") {
                let key = if self.rest().starts_with('"') {
                    Key::Str(self.string()?)
                } else {
                    let digits = self.take_while(|b| b.is_ascii_digit() || b == b'-');
                    Key::Int(digits.parse().map_err(|_| self.error("bad integer key"))?)
                };
                self.expect("]=")?;
                key
            } else {
                let start = self.pos;
                let name = self.take_while(|b| b.is_ascii_alphanumeric() || b == b'_');
                if !name.is_empty() && self.eat("=") {
                    Key::Str(name.to_owned())
                } else {
                    self.pos = start;
                    next_index += 1;
                    Key::Int(next_index - 1)
                }
            };
            if let Some(value) = self.value()? {
                table.insert(key, value);
            }
            if !self.eat(",") && !self.rest().starts_with('}') {
                return Err(self.error("expected `,` or `}`"));
            }
        }
        Ok(table)
    }
}

/// Writes a literal that both Lua and [`parse`] can read.
impl fmt::Display for LuaValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LuaValue::Bool(b) => write!(f, "{b}"),
            LuaValue::Number(n) if n.is_infinite() => {
                f.write_str(if *n > 0.0 { "math.huge" } else { "-math.huge" })
            }
            LuaValue::Number(n) => write!(f, "{n}"),
            LuaValue::String(s) => write_string(f, s),
            LuaValue::Table(table) => {
                f.write_str("{")?;
                for (i, (key, value)) in table.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    match key {
                        Key::Int(n) => write!(f, "[{n}]=")?,
                        Key::Str(s) => {
                            f.write_str("[")?;
                            write_string(f, s)?;
                            f.write_str("]=")?;
                        }
                    }
                    write!(f, "{value}")?;
                }
                f.write_str("}")
            }
        }
    }
}

fn write_string(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('"', "\\\"");
    write!(f, "\"{escaped}\"")
}

/// Removes the fields of a table one by one, so that [`Fields::finish`] can
/// reject any that nobody asked for.
pub(crate) struct Fields(pub(crate) Table);

impl Fields {
    pub(crate) fn take<T: Field>(&mut self, name: &str) -> Result<T, String> {
        let value = self.0.remove(&Key::Str(name.to_owned()));
        T::read(value).map_err(|e| format!("{name}: {e}"))
    }

    pub(crate) fn finish(self) -> Result<(), String> {
        match self.0.keys().next() {
            None => Ok(()),
            Some(key) => Err(format!("unknown field {key:?}")),
        }
    }
}

/// A Rust type that can be stored in a Lua table field. `None` is an absent field.
pub(crate) trait Field: Sized {
    fn read(value: Option<LuaValue>) -> Result<Self, String>;
    fn write(self) -> Option<LuaValue>;
}

fn unexpected<T>(wanted: &str, value: Option<LuaValue>) -> Result<T, String> {
    match value {
        None => Err("missing".to_owned()),
        Some(value) => Err(format!("expected {wanted}, found {value}")),
    }
}

/// An absent flag is false, as in Lua.
impl Field for bool {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        match value {
            None => Ok(false),
            Some(LuaValue::Bool(b)) => Ok(b),
            other => unexpected("a boolean", other),
        }
    }

    fn write(self) -> Option<LuaValue> {
        self.then_some(LuaValue::Bool(true))
    }
}

/// The Lua parser leaves some captured numbers as strings. Lua converts them
/// when it does arithmetic, so they are converted here.
impl Field for f64 {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        match value {
            Some(LuaValue::Number(n)) => Ok(n),
            Some(LuaValue::String(s)) => s
                .trim()
                .parse()
                .map_err(|_| format!("expected a number, found \"{s}\"")),
            other => unexpected("a number", other),
        }
    }

    fn write(self) -> Option<LuaValue> {
        Some(LuaValue::Number(self))
    }
}

impl Field for u32 {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        let n = f64::read(value)?;
        if n >= 0.0 && n <= f64::from(u32::MAX) && n.fract() == 0.0 {
            Ok(n as u32)
        } else {
            Err(format!("expected an unsigned 32-bit integer, found {n}"))
        }
    }

    fn write(self) -> Option<LuaValue> {
        Some(LuaValue::Number(f64::from(self)))
    }
}

impl Field for String {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        match value {
            Some(LuaValue::String(s)) => Ok(s),
            other => unexpected("a string", other),
        }
    }

    fn write(self) -> Option<LuaValue> {
        Some(LuaValue::String(self))
    }
}

/// `Some(false)` stays distinct from an absent field.
impl Field for Option<bool> {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        value.map(|v| bool::read(Some(v))).transpose()
    }

    fn write(self) -> Option<LuaValue> {
        self.map(LuaValue::Bool)
    }
}

macro_rules! optional_fields {
    ($($type:ty),*) => {$(
        impl Field for Option<$type> {
            fn read(value: Option<LuaValue>) -> Result<Self, String> {
                value.map(|v| <$type>::read(Some(v))).transpose()
            }

            fn write(self) -> Option<LuaValue> {
                self.and_then(Field::write)
            }
        }
    )*};
}
optional_fields!(f64, u32, String, crate::tag::Sockets);

/// An absent list is empty.
impl<T: Field> Field for Vec<T> {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        match value {
            None => Ok(Vec::new()),
            Some(LuaValue::Table(table)) => {
                let mut list = Vec::with_capacity(table.len());
                for (i, (key, item)) in (1..).zip(table) {
                    if key != Key::Int(i) {
                        return Err(format!("expected list index {i}, found {key:?}"));
                    }
                    list.push(T::read(Some(item))?);
                }
                Ok(list)
            }
            other => unexpected("a list", other),
        }
    }

    fn write(self) -> Option<LuaValue> {
        if self.is_empty() {
            return None;
        }
        let items = self.into_iter().filter_map(Field::write);
        Some(LuaValue::Table((1..).map(Key::Int).zip(items).collect()))
    }
}

impl Field for [f64; 2] {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        let list = Vec::<f64>::read(value)?;
        list.try_into()
            .map_err(|l: Vec<f64>| format!("expected 2 numbers, found {}", l.len()))
    }

    fn write(self) -> Option<LuaValue> {
        self.to_vec().write()
    }
}
