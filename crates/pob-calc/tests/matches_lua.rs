//! Runs each step from the modifiers that Lua had at that point, and compares
//! the results with what Lua got. `saved_builds` starts from the build files
//! instead. `README.md` in this folder says how the
//! states in `lua_states` are made.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use pob_build::Build;
use pob_calc::setup::{GameData, calculate};
use pob_calc::{Actor, ArmourData, Cfg, Env, armour, attributes, life_mana, resistances};
use pob_mods::ModType::{Base, Inc};
use pob_mods::lua::{self, Key, LuaValue, Table};
use pob_mods::tag::PerStat;
use pob_mods::{Mod, Value};

fn table(value: LuaValue) -> Table {
    match value {
        LuaValue::Table(table) => table,
        other => panic!("expected a table, found {other}"),
    }
}

fn field(table: &mut Table, name: &str) -> Table {
    self::table(table.remove(&Key::Str(name.to_owned())).expect(name))
}

/// The entries with string keys whose value `read` accepts.
fn entries<T>(table: Table, read: impl Fn(LuaValue) -> Option<T>) -> HashMap<String, T> {
    let read_entry = |(key, value)| match key {
        Key::Str(name) => Some((name, read(value)?)),
        Key::Int(_) => None,
    };
    table.into_iter().filter_map(read_entry).collect()
}

fn number(value: LuaValue) -> Option<f64> {
    match value {
        LuaValue::Number(n) => Some(n),
        _ => None,
    }
}

fn boolean(value: LuaValue) -> Option<bool> {
    match value {
        LuaValue::Bool(b) => Some(b),
        _ => None,
    }
}

fn actor(mut state: Table, keep: fn(&Mod) -> bool) -> Actor {
    let mut actor = Actor {
        output: entries(field(&mut state, "output"), number),
        armour_data: entries(field(&mut state, "armourData"), |item| {
            let item = entries(table(item), number);
            Some(ArmourData {
                armour: item["Armour"],
                evasion: item["Evasion"],
            })
        }),
        ..Actor::default()
    };
    let all_one_handed = entries(field(&mut state, "allOneHanded"), boolean);
    actor.all_one_handed = Some(all_one_handed).filter(|added| !added.is_empty());
    actor.mods.conditions = entries(field(&mut state, "conditions"), boolean);
    actor.mods.multipliers = entries(field(&mut state, "multipliers"), number);
    for (_, m) in field(&mut state, "mods") {
        let m = Mod::from_lua(m).unwrap();
        if keep(&m) {
            actor.mods.add(m);
        }
    }
    actor
}

fn env(mut state: Table, keep: fn(&Mod) -> bool) -> Env {
    Env {
        player: actor(field(&mut state, "player"), keep),
        enemy: actor(field(&mut state, "enemy"), |_| true),
        ..Env::default()
    }
}

fn states() -> Vec<(String, Table)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lua_states");
    let states: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|file| {
            let path = file.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            // Line breaks only separate values. Those inside a string are escaped.
            let text = fs::read_to_string(&path).unwrap().replace('\n', "");
            (name, table(lua::parse(&text).unwrap().unwrap()))
        })
        .collect();
    assert_eq!(states.len(), 7, "five sample builds and two extra cases");
    states
}

/// Runs `calculate` on every recorded state, without the player modifiers that
/// `keep` rejects, and compares the results it names with the Lua ones.
fn compare(stage: &str, keep: fn(&Mod) -> bool, calculate: impl Fn(&mut Env) -> Vec<String>) {
    let mut wrong = Vec::new();
    for (name, mut state) in states() {
        let expected = entries(field(&mut state, "expected"), number);
        let mut env = env(field(&mut state, stage), keep);
        for key in calculate(&mut env) {
            let (ours, lua) = (env.player.output.get(&key), expected.get(&key));
            if ours != lua || ours.is_none() {
                wrong.push(format!("{name}: {key} is {ours:?}, Lua has {lua:?}"));
            }
        }
        let unsupported = env.unsupported.borrow();
        if !unsupported.is_empty() {
            wrong.push(format!("{name}: reached unsupported {unsupported:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn keys(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The results of [`resistances`] and [`armour`].
fn defence_keys() -> Vec<String> {
    let mut compared = keys(&["Armour", "Gear:Armour"]);
    for elem in ["Fire", "Cold", "Lightning", "Chaos"] {
        compared.extend([
            format!("{elem}Resist"),
            format!("{elem}ResistTotal"),
            format!("{elem}ResistOverCap"),
            format!("{elem}ResistOver75"),
            format!("Missing{elem}Resist"),
            format!("{elem}ResistOverTime"),
            format!("Totem{elem}Resist"),
            format!("Totem{elem}ResistTotal"),
            format!("Totem{elem}ResistOverCap"),
            format!("MissingTotem{elem}Resist"),
        ]);
    }
    compared
}

/// The states already hold the attributes and their bonuses, so those are
/// removed first.
#[test]
fn attributes_and_life() {
    let not_a_bonus = |m: &Mod| {
        !matches!(
            m.source.as_deref(),
            Some("Strength" | "Dexterity" | "Intelligence")
        )
    };
    compare("life", not_a_bonus, |env| {
        for name in ["Str", "Dex", "Int", "Life", "Mana"] {
            env.player.output.remove(name);
        }
        let conditions = &mut env.player.mods.conditions;
        conditions.retain(|name, _| !name.contains("HigherThan") && !name.contains("Attribute"));
        attributes(env);
        life_mana(env);
        keys(&[
            "Str",
            "Dex",
            "Int",
            "Life",
            "Mana",
            "LowLifePercentage",
            "FullLifePercentage",
        ])
    });
}

#[test]
fn resistances_and_armour() {
    compare(
        "defence",
        |_| true,
        |env| {
            resistances(env);
            armour(env);
            defence_keys()
        },
    );
}

/// Starts from the saved build files, so it covers items, passives, configuration and buffs too.
#[test]
fn saved_builds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = GameData::load(&root.join("src")).unwrap();
    let mut wrong = Vec::new();
    // The extra cases use lines that are not in `ModCache.lua`.
    let sample_builds = states()
        .into_iter()
        .filter(|(name, _)| !name.contains(" - "));
    for (name, mut state) in sample_builds {
        let expected = entries(field(&mut state, "expected"), number);
        let xml = root.join(format!("spec/TestBuilds/3.13/{name}.xml"));
        let build = Build::from_xml(&fs::read_to_string(xml).unwrap()).unwrap();
        let env = calculate(&data, &build).unwrap();
        let mut compared = keys(&["Str", "Dex", "Int", "Life", "Mana"]);
        compared.extend(defence_keys());
        for key in compared {
            let (ours, lua) = (env.player.output.get(&key), expected.get(&key));
            if ours != lua || ours.is_none() {
                wrong.push(format!("{name}: {key} is {ours:?}, Lua has {lua:?}"));
            }
        }
        // Modifier lines without a known meaning are fine here, because the results match.
        let unsupported = env.unsupported.borrow();
        let rules: Vec<_> = unsupported.difference(&env.unread_lines).collect();
        if !rules.is_empty() {
            wrong.push(format!("{name}: reached unsupported {rules:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Loading must not hide what is missing: Determination is not ported and changes the armour.
#[test]
fn unported_parts_of_a_build_are_reported() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = GameData::load(&root.join("src")).unwrap();
    let xml = fs::read_to_string(root.join("spec/TestBuilds/3.13/OccVortex.xml")).unwrap();
    let mut build = Build::from_xml(&xml).unwrap();
    let gems = build.skill_sets.iter_mut().flat_map(|set| &mut set.groups);
    let gem = gems
        .filter(|group| group.enabled)
        .flat_map(|group| &mut group.gems)
        .next();
    let gem = gem.unwrap();
    gem.name = "Determination".to_owned();
    gem.enabled = true;
    build
        .config
        .custom_mods
        .push("Armour is increased by Uncapped Fire Resistance".to_owned());
    let env = calculate(&data, &build).unwrap();
    let unsupported = env.unsupported.borrow();
    assert!(
        unsupported.contains("skill Determination"),
        "{unsupported:?}"
    );
    assert!(
        unsupported.contains("Armour is increased by Uncapped Fire Resistance"),
        "{unsupported:?}"
    );
}

/// Compares the total for every modifier name a player has, so that the rules
/// for combining modifiers are checked beyond the names that life, resistances
/// and armour use.
#[test]
fn modifier_totals() {
    // The flags of `totalCfgs` in `export_states.lua`.
    let attack = Cfg {
        flags: Some(0x2401_2105),
        keyword_flags: Some(0x0005_0010),
        slot_name: Some("Weapon 1"),
        actor: None,
    };
    let mut wrong = Vec::new();
    let mut compared = 0;
    for (build, mut state) in states() {
        for stage in ["life", "defence"] {
            let mut state = field(&mut state, stage);
            let mut totals = field(&mut state, "totals");
            let env = env(state, |_| true);
            for (cfg_name, cfg) in [("none", None), ("attack", Some(attack))] {
                let mut totals = field(&mut totals, cfg_name);
                let mut lua_totals = |mod_type| {
                    entries(field(&mut totals, mod_type), |value| match value {
                        LuaValue::Bool(b) => Some(f64::from(b)),
                        value => number(value),
                    })
                };
                let player = env.player();
                type Total<'a> = Box<dyn Fn(&str) -> f64 + 'a>;
                let ours: [(&str, f64, Total); 5] = [
                    ("BASE", 0.0, Box::new(|name| player.sum(Base, cfg, &[name]))),
                    ("INC", 0.0, Box::new(|name| player.sum(Inc, cfg, &[name]))),
                    ("MORE", 1.0, Box::new(|name| player.more(cfg, &[name]))),
                    (
                        "FLAG",
                        0.0,
                        Box::new(|name| f64::from(player.flag(cfg, name))),
                    ),
                    (
                        "OVERRIDE",
                        f64::NAN,
                        Box::new(|name| player.override_value(cfg, name).unwrap_or(f64::NAN)),
                    ),
                ];
                for (mod_type, default, total) in ours {
                    let lua = lua_totals(mod_type);
                    for name in env.player.mods.names() {
                        let (ours, lua) = (total(name), *lua.get(name).unwrap_or(&default));
                        compared += 1;
                        if ours != lua && !(ours.is_nan() && lua.is_nan()) {
                            wrong.push(format!(
                                "{build}, {stage}, {cfg_name}: {mod_type} {name} is {ours}, Lua has {lua}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(compared > 10_000, "only {compared} totals compared");
}

/// From the line "+4 to Armour and Evasion Rating per 1% Chance to Block Attack Damage".
#[test]
fn armour_from_block_is_reported() {
    let mut m = Mod::new("ArmourAndEvasion", Base, Value::Number(4.0));
    m.tags.push(
        PerStat {
            stat: Some("BlockChance".to_owned()),
            div: Some(1.0),
            ..PerStat::default()
        }
        .into(),
    );
    let mut env = Env::default();
    env.player.mods.add(m);
    resistances(&mut env);
    assert!(env.unsupported.borrow().is_empty());
    armour(&mut env);
    assert!(env.unsupported.borrow().contains("stat BlockChance"));
}
