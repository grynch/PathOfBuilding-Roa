//! The choices on the configuration tab.
//!
//! `src/Modules/ConfigOptions.lua` says in Lua code what each choice does. Nearly all of that code
//! only adds modifiers with fixed parts, so it is read as data here. The few options with other code
//! are either handled in [`Options::apply`] or reported.

use pob_build::{Config, ConfigValue};
use pob_mods::lua::{Key, LuaValue, Table};
use pob_mods::{Mod, ModType, Value};

use super::Gaps;
use super::data::strip;
use crate::env::Env;

struct Choice<'a> {
    var: &'a str,
    /// Counts of zero have an effect.
    allow_zero: bool,
    /// The calls that add modifiers, or `None` if the option runs other code.
    calls: Option<Vec<Call>>,
}

struct Call {
    for_enemy: bool,
    args: Vec<String>,
}

/// Options that only matter to steps that are not ported: skills, damage and recovery.
const ELSEWHERE: [&str; 17] = [
    "ChanceToIgnoreEnemyPhysicalDamageReductionMode",
    "armourCalculationMode",
    "aspectOfTheSpiderWebStacks",
    "deliriousPercentage",
    "elementalArmyExposureType",
    "enemySizePreset",
    "highestDamageType",
    "lifeRegenMode",
    "maniaDebuffsCount",
    "misc_buffMode",
    "plagueBearerState",
    "presetBossSkills",
    "prideEffect",
    "repeatMode",
    "resourceGainMode",
    "warcryMode",
    "waveOfConvictionExposureType",
];

/// Adds the modifiers of the choices to the player and the enemy.
pub(super) fn apply(options: &str, config: &Config, env: &mut Env, gaps: &mut Gaps) {
    for choice in read(options) {
        let set = |value: &ConfigValue| match value {
            ConfigValue::Bool(on) => *on,
            ConfigValue::Number(n) => *n != 0.0 || choice.allow_zero,
            ConfigValue::Text(_) => true,
        };
        let input = config.inputs.get(choice.var);
        let input = input.filter(|value| set(value));
        let placeholder = config.placeholders.get(choice.var);
        if let Some(value) = input.or(placeholder.filter(|value| set(value)))
            && !apply_special(choice.var, value, env)
            && !ELSEWHERE.contains(&choice.var)
        {
            let calls = choice.calls.as_deref().unwrap_or(&[]);
            let mods: Option<Vec<_>> = calls.iter().map(|call| call.build(value)).collect();
            match mods.filter(|_| choice.calls.is_some()) {
                Some(mods) => {
                    for (for_enemy, m) in mods.into_iter().flatten() {
                        if for_enemy {
                            &mut env.enemy
                        } else {
                            &mut env.player
                        }
                        .mods
                        .add(m);
                    }
                }
                None => {
                    gaps.rules
                        .insert(format!("configuration option {}", choice.var));
                }
            }
        }
    }
    // The default is a pinnacle boss. Older builds have the names that it had before.
    let boss = match config.inputs.get("enemyIsBoss") {
        Some(ConfigValue::Text(boss)) => boss.as_str(),
        _ => "Pinnacle",
    };
    if boss.eq_ignore_ascii_case("none") {
        return;
    }
    let mut conditions = vec!["Condition:RareOrUnique"];
    if !["boss", "uber atziri"].contains(&boss.to_lowercase().as_str()) {
        conditions.push("Condition:PinnacleBoss");
    }
    env.enemy.mods.add_all(conditions.into_iter().map(flag));
    for name in ["WarcryPower", "Multiplier:EnemyPower"] {
        env.player
            .mods
            .add_number(name, ModType::Base, 20.0, Some("Boss".to_owned()));
    }
}

fn flag(name: &str) -> Mod {
    let mut m = Mod::new(name, ModType::Flag, Value::Bool(true));
    m.source = Some("Config".to_owned());
    m
}

/// The options whose code matters but does more than add modifiers.
fn apply_special(var: &str, value: &ConfigValue, env: &mut Env) -> bool {
    match (var, value) {
        ("enemyIsBoss", _) => {}
        ("bloodSandStance", ConfigValue::Text(stance)) => {
            if stance == "SAND" {
                env.player.mods.add(flag("Condition:SandStance"));
            }
        }
        ("conditionStationary", ConfigValue::Number(_) | ConfigValue::Bool(true)) => {
            let seconds = match value {
                ConfigValue::Number(n) => n.max(0.0),
                _ => 1.0,
            };
            let source = Some("Config".to_owned());
            let name = "Multiplier:StationarySeconds";
            env.player
                .mods
                .add_number(name, ModType::Base, seconds, source);
            if seconds > 0.0 {
                env.player.mods.add(flag("Condition:Stationary"));
            }
        }
        _ => return false,
    }
    true
}

/// The options that change the calculation, in the order of the file.
fn read(options: &str) -> Vec<Choice<'_>> {
    let options = options.split("{ var = \"").skip(1);
    options
        .filter_map(|text| {
            let (var, text) = text.split_once('"')?;
            let (head, code) = text.split_once("apply = function(")?;
            let (_, code) = code.split_once(')')?;
            Some(Choice {
                var,
                allow_zero: head.contains("type = \"countAllowZero\""),
                calls: calls(&strip(code)),
            })
        })
        .collect()
}

fn calls(mut code: &str) -> Option<Vec<Call>> {
    let mut calls = Vec::new();
    while !code.starts_with("end}") {
        let after = code.strip_prefix("enemyModList:NewMod(");
        let for_enemy = after.is_some();
        code = after.or(code.strip_prefix("modList:NewMod("))?;
        let mut args = vec![String::new()];
        let (mut depth, mut quoted, mut end) = (0, false, None);
        for (i, c) in code.char_indices() {
            quoted ^= c == '"';
            match c {
                ')' if depth == 0 && !quoted => {
                    end = Some(i + 1);
                    break;
                }
                ',' if depth == 0 && !quoted => {
                    args.push(String::new());
                    continue;
                }
                '(' | '{' if !quoted => depth += 1,
                ')' | '}' if !quoted => depth -= 1,
                _ => {}
            }
            args.last_mut()?.push(c);
        }
        code = &code[end?..];
        calls.push(Call { for_enemy, args });
    }
    Some(calls)
}

impl Call {
    /// The modifier, with whether it is for the enemy. The outer `None` means that the call is not
    /// understood, the inner one that it only matters to steps that are not ported.
    fn build(&self, input: &ConfigValue) -> Option<Option<(bool, Mod)>> {
        let literal = |text: &str| pob_mods::lua::parse(text).ok().flatten();
        let [name, mod_type, value, rest @ ..] = self.args.as_slice() else {
            return None;
        };
        // Those lists hold skill data and modifiers of minions.
        if value.starts_with("{key=") || value.starts_with("{mod=") {
            return Some(None);
        }
        // Flags limit a modifier to some kind of damage.
        // shortcut: such modifiers are left out; read the flags when damage is ported.
        if rest.iter().any(|arg| arg.contains("Flag.")) {
            return Some(None);
        }
        let mut table: Table = [
            ("name", literal(name)?),
            ("type", literal(mod_type)?),
            ("value", evaluate(value, input)?),
            ("flags", LuaValue::Number(0.0)),
            ("keywordFlags", LuaValue::Number(0.0)),
        ]
        .map(|(name, value)| (Key::Str(name.to_owned()), value))
        .into();
        let mut rest = rest;
        if let Some((source, tags)) = rest.split_first()
            && !source.starts_with('{')
        {
            // Some sources include the chosen number, which only matters in a breakdown.
            let source = literal(source).unwrap_or(LuaValue::String("Config".to_owned()));
            table.insert(Key::Str("source".to_owned()), source);
            rest = tags;
        }
        for (i, tag) in (1..).zip(rest.iter().filter(|arg| *arg != "0")) {
            table.insert(Key::Int(i), literal(tag)?);
        }
        let m = Mod::from_lua(LuaValue::Table(table)).ok()?;
        Some(Some((self.for_enemy, m)))
    }
}

/// The value argument of a call: a literal, or a simple formula of the input `val`.
fn evaluate(text: &str, input: &ConfigValue) -> Option<LuaValue> {
    if !text.contains("val") {
        return pob_mods::lua::parse(text).ok().flatten();
    }
    let input = match input {
        ConfigValue::Number(n) => *n,
        ConfigValue::Text(s) if text == "val" => return Some(LuaValue::String(s.clone())),
        _ => return None,
    };
    let value = if let Some(limit) = text.strip_prefix("m_min(val,") {
        input.min(limit.strip_suffix(')')?.parse().ok()?)
    } else if let Some(limit) = text.strip_prefix("m_max(val,") {
        input.max(limit.strip_suffix(')')?.parse().ok()?)
    } else {
        let (sign, text) = match text.strip_prefix('-') {
            Some(text) => (-1.0, text),
            None => (1.0, text),
        };
        let factor = match text.strip_prefix("val")? {
            "" => 1.0,
            factor => factor.strip_prefix('*')?.parse().ok()?,
        };
        sign * input * factor
    };
    Some(LuaValue::Number(value))
}
