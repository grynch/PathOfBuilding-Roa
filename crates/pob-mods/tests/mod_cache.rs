//! Checks the typed modifiers against the Lua data they came from.

use std::fs;
use std::path::Path;
use std::process::Command;

use pob_mods::lua::{self, LuaValue};
use pob_mods::tag::{Condition, Multiplier};
use pob_mods::{Mod, ModCache, ModType, Value};

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn load() -> ModCache {
    let text = fs::read_to_string(manifest_dir().join("../../src/Data/ModCache.lua")).unwrap();
    ModCache::parse(&text).unwrap()
}

/// Writes the typed modifiers back to Lua, and has LuaJIT compare them with
/// the original table. `compare.lua` lists the two differences it allows.
#[test]
fn matches_the_lua_data() {
    // One statement per line, which `compare.lua` loads separately: LuaJIT
    // limits the number of constants in one function.
    let mut out = String::new();
    for (line, parsed) in load().lines {
        let mods = parsed.mods.map(|mods| {
            let mods: Vec<String> = mods.into_iter().map(|m| m.into_lua().to_string()).collect();
            format!("{{{}}}", mods.join(","))
        });
        out += &format!(
            "return {},{},{}\n",
            LuaValue::String(line),
            mods.unwrap_or("nil".to_owned()),
            parsed
                .extra
                .map_or("nil".to_owned(), |e| LuaValue::String(e).to_string()),
        );
    }
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mods.lua");
    fs::write(&path, out).unwrap();

    let result = Command::new("luajit")
        .arg(manifest_dir().join("tests/compare.lua"))
        .arg(manifest_dir().join("../../src/Data/ModCache.lua"))
        .arg(&path)
        .output()
        .expect("this test needs `luajit` on the PATH");
    let stdout = String::from_utf8_lossy(&result.stdout);
    println!("{stdout}");
    assert!(
        result.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn loads_a_known_line() {
    let cache = load();
    let parsed = &cache.lines["(2-4)% chance to deal Double Damage"];
    let mut damage = Mod::new("Damage", ModType::More, Value::Number(100.0));
    damage.tags.push(
        Multiplier {
            var: Some("DamageDoubled".to_owned()),
            global_limit: Some(100.0),
            global_limit_key: Some("DamageDoubledLimit".to_owned()),
            ..Default::default()
        }
        .into(),
    );
    let doubled = Mod::new(
        "Multiplier:DamageDoubled",
        ModType::Override,
        Value::Number(1.0),
    );
    assert_eq!(parsed.mods, Some(vec![damage, doubled]));
    assert_eq!(parsed.extra.as_deref(), Some("(2-4)% chance to deal   "));
}

fn read_mod(text: &str) -> Result<Mod, String> {
    Mod::from_lua(lua::parse(text)?.unwrap())
}

#[test]
fn rejects_data_that_the_types_do_not_cover() {
    let with_tag = |tag| {
        read_mod(&format!(
            r#"{{[1]={tag},flags=0,keywordFlags=0,name="Life",type="BASE",value=1}}"#
        ))
    };
    let expected = Condition {
        var: Some("Blind".to_owned()),
        ..Default::default()
    };
    assert_eq!(
        with_tag(r#"{type="Condition",var="Blind"}"#).unwrap().tags,
        [expected.into()]
    );
    assert!(
        with_tag(r#"{type="Condition",var="Blind",new=1}"#)
            .unwrap_err()
            .contains("new")
    );
    assert!(with_tag(r#"{type="New"}"#).unwrap_err().contains("New"));
}
