//! Compares the reader with what the Lua code holds after loading the same build.
//! `dump.lua` writes the files in `golden`.

use std::collections::BTreeSet;
use std::fmt::{Display, Write};
use std::fs;

use pob_build::{Build, GemData, decode_share_code};

const BUILDS: [&str; 5] = [
    "Dual Savior",
    "Dual Wield Cospris CoC",
    "Generals Perforate Zerker",
    "Mirage Archer Toxic Rain",
    "OccVortex",
];

fn read(path: &str) -> String {
    let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn saved_xml(name: &str) -> String {
    read(&format!("../../spec/TestBuilds/3.13/{name}.xml"))
}

fn golden(file: &str) -> String {
    read(&format!("tests/golden/{file}"))
}

struct GameData {
    bases: Vec<String>,
    gems: Vec<GemData>,
}

fn game_data() -> GameData {
    GameData {
        bases: base_names(),
        gems: gems(),
    }
}

fn gems() -> Vec<GemData> {
    read("../../src/Data/Gems.lua")
        .split("\n\t[")
        .skip(1)
        .map(|gem| {
            let field = |name: &str| {
                let start = gem
                    .find(&format!("\n\t\t{name} = \""))
                    .unwrap_or_else(|| panic!("no {name}: {gem}"));
                gem[start..].split('"').nth(1).unwrap().to_string()
            };
            GemData {
                name: field("name"),
                gem_id: field("gameId"),
                variant_id: field("variantId"),
                skill_id: field("grantedEffectId"),
            }
        })
        .collect()
}

/// The names of all item bases in the Lua data.
fn base_names() -> Vec<String> {
    let dir = format!("{}/../../src/Data/Bases", env!("CARGO_MANIFEST_DIR"));
    let mut names = Vec::new();
    for file in fs::read_dir(dir).unwrap() {
        let text = fs::read_to_string(file.unwrap().path()).unwrap();
        names.extend(
            text.lines()
                .filter_map(|line| line.strip_prefix("itemBases[\"")?.split_once("\"]"))
                .map(|(name, _)| name.to_string()),
        );
    }
    names
}

fn or_nil<T: Display>(value: Option<T>) -> String {
    value.map_or("nil".to_string(), |value| value.to_string())
}

/// Whether the text contains a range such as `(10-20)`.
fn has_value_range(text: &str) -> bool {
    text.split('(').skip(1).any(|rest| {
        let inside = rest.split(')').next().unwrap();
        inside.contains('-')
            && inside
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | '.'))
    })
}

/// The passives of each tree that the Lua loader removed because it found no path to them.
fn dropped_nodes(expected: &str) -> Vec<BTreeSet<u32>> {
    expected
        .lines()
        .filter_map(|line| line.strip_prefix("  dropped: "))
        .map(|nodes| nodes.split(',').filter_map(|id| id.parse().ok()).collect())
        .collect()
}

fn join(nodes: impl Iterator<Item = u32>) -> String {
    nodes.map(|id| id.to_string()).collect::<Vec<_>>().join(",")
}

/// Writes the build in the format of `dump.lua`.
fn dump(build: &Build, data: &GameData, dropped: &[BTreeSet<u32>]) -> String {
    let mut out = String::new();
    macro_rules! line {
        ($($arg:tt)*) => { writeln!(out, $($arg)*).unwrap() };
    }
    line!("level: {}", build.level);
    line!("bandit: {}", build.bandit);
    line!(
        "pantheon: {} | {}",
        build.pantheon_major,
        build.pantheon_minor
    );
    line!("mainSocketGroup: {}", build.main_socket_group);

    line!("activeSkillSet: {}", build.active_skill_set);
    for set in &build.skill_sets {
        line!("skillSet: {} | {}", set.id, or_nil(set.title.as_ref()));
        for group in set.groups.iter().filter(|group| group.source.is_none()) {
            line!(
                "  group: {} | {} | {} | {} | {} | {}",
                or_nil(group.slot.as_ref()),
                or_nil(group.label.as_ref()),
                group.enabled,
                group.include_in_full_dps,
                group.main_active_skill,
                group.main_active_skill_calcs
            );
            for gem in &group.gems {
                let known = gem.find(&data.gems);
                line!(
                    "    gem: {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
                    known.map_or(&gem.name, |known| &known.name),
                    or_nil(known.map(|known| &known.gem_id)),
                    or_nil(known.map(|known| &known.skill_id)),
                    or_nil(gem.level),
                    or_nil(gem.quality),
                    gem.enabled,
                    gem.enable_global1,
                    gem.enable_global2,
                    gem.count,
                    or_nil(gem.options.part),
                    or_nil(gem.options.minion.as_ref())
                );
            }
        }
    }

    for item in &build.items {
        let base = item.base_name(data.bases.iter().map(String::as_str));
        line!(
            "item: {} | {} | {} | {}",
            item.id,
            format!("{:?}", item.rarity).to_uppercase(),
            or_nil(item.title.as_ref()),
            or_nil(base)
        );
        let mut sockets = String::new();
        for (index, socket) in item.sockets.iter().enumerate() {
            if index > 0 {
                sockets.push(if item.sockets[index - 1].group == socket.group {
                    '-'
                } else {
                    ' '
                });
            }
            sockets.push(socket.color);
        }
        line!(
            "  properties: {} | {} | {} | {} | {} | {}",
            or_nil(item.property("Unique ID")),
            or_nil(item.item_level()),
            or_nil(item.quality()),
            sockets,
            or_nil(item.variant()),
            item.corrupted
        );
        let mut mods: Vec<_> = item.mods.iter().collect();
        mods.sort_by_key(|line| line.section);
        for modifier in mods {
            let section = format!("{:?}", modifier.section).to_lowercase();
            // Without a value range in the line, the saved range is only a default
            let range = modifier.range().filter(|_| has_value_range(&modifier.text));
            line!("  {section}: {} | {}", modifier.text, or_nil(range));
        }
    }
    line!("activeItemSet: {}", build.active_item_set);
    for set in &build.item_sets {
        line!(
            "itemSet: {} | {} | {}",
            set.id,
            set.title,
            set.use_second_weapon_set
        );
        for (name, slot) in &set.slots {
            line!("  slot: {name} | {} | {}", slot.item_id, slot.active);
        }
    }

    line!("activeSpec: {}", build.active_spec);
    for (spec, dropped) in build.specs.iter().zip(dropped) {
        line!(
            "spec: {} | {} | {} | {} | {}",
            or_nil(spec.title.as_ref()),
            spec.tree_version,
            spec.class_id,
            spec.ascend_class_id,
            spec.secondary_ascend_class_id
        );
        line!("  nodes: {}", join(spec.nodes.difference(dropped).copied()));
        line!(
            "  dropped: {}",
            join(spec.nodes.intersection(dropped).copied())
        );
        for (node, effect) in &spec.masteries {
            line!("  mastery: {node} | {effect}");
        }
        for (node, item) in &spec.jewels {
            line!("  jewel: {node} | {item}");
        }
    }
    out
}

fn assert_same(name: &str, build: &Build, expected: &str, data: &GameData) {
    let actual = dump(build, data, &dropped_nodes(expected));
    let differences: Vec<_> = actual
        .lines()
        .zip(expected.lines())
        .enumerate()
        .filter(|(_, (rust, lua))| rust != lua)
        .map(|(index, (rust, lua))| format!("line {}\n  rust {rust}\n  lua  {lua}", index + 1))
        .take(8)
        .collect();
    assert!(
        differences.is_empty(),
        "{name} differs from Lua:\n{}",
        differences.join("\n")
    );
    assert_eq!(actual.lines().count(), expected.lines().count(), "{name}");
}

#[test]
fn saved_builds_match_lua() {
    let data = game_data();
    for name in BUILDS {
        let build = Build::from_xml(&saved_xml(name)).unwrap();
        assert_same(name, &build, &golden(&format!("{name}.txt")), &data);
    }
}

#[test]
fn share_codes_match_lua() {
    let data = game_data();
    for name in BUILDS {
        let build = Build::from_share_code(&golden(&format!("{name}.code"))).unwrap();
        assert_same(name, &build, &golden(&format!("{name}.code.txt")), &data);
    }
}

/// Builds from before the `nodes` attribute only have the tree link, which the Lua code still writes.
#[test]
fn tree_links_give_the_same_passives() {
    for name in BUILDS {
        let shared_xml = decode_share_code(&golden(&format!("{name}.code"))).unwrap();
        for (xml, has_cluster_nodes) in [(saved_xml(name), false), (shared_xml, true)] {
            let expected = Build::from_xml(&xml).unwrap();
            let actual = Build::from_xml(&xml.replace(" nodes=\"", " unused=\"")).unwrap();
            for (expected, actual) in expected.specs.iter().zip(&actual.specs) {
                assert_eq!(actual.class_id, expected.class_id, "{name}");
                assert_eq!(actual.ascend_class_id, expected.ascend_class_id, "{name}");
                assert_eq!(actual.masteries, expected.masteries, "{name}");
                assert!(actual.nodes.is_subset(&expected.nodes), "{name}");
                // The version 4 links in the saved builds have no cluster jewel nodes, and every link leaves
                // out the start nodes of the class and the ascendancy
                let missing: Vec<_> = expected
                    .nodes
                    .difference(&actual.nodes)
                    .filter(|id| has_cluster_nodes || **id < 65536)
                    .collect();
                assert!(missing.len() <= 2, "{name}: {missing:?}");
            }
        }
    }
}

#[test]
fn rejects_text_that_is_not_a_build() {
    for code in ["", "not a share code", "https://pobb.in/abc"] {
        assert!(Build::from_share_code(code).is_err(), "{code}");
    }
    // Cut off in the middle
    let code = golden("OccVortex.code");
    assert!(Build::from_share_code(&code[..code.len() / 2]).is_err());
    assert!(Build::from_xml("<Other/>").is_err());
}
