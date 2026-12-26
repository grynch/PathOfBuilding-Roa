use pob_mods::ModType::{Base, Flag, Inc, More, Override};
use pob_mods::{ModType, Value};

use crate::env::Env;
use crate::round;
use crate::view::Cfg;

/// `ModFlag.Dot` in `src/Data/Global.lua`.
const DOT: u32 = 0x8;
/// `data.misc.MaxResistCap` and `data.misc.ResistFloor` in `src/Modules/Data.lua`.
const MAX_RESIST_CAP: f64 = 90.0;
const RESIST_FLOOR: f64 = -200.0;

/// Whether each resistance type is elemental, in the order Lua handles them.
const RESISTS: [(&str, bool); 4] = [
    ("Fire", true),
    ("Cold", true),
    ("Lightning", true),
    ("Chaos", false),
];

/// The names to total for one resistance, such as `FireResist` and `ElementalResist`.
fn resist_names(prefix: &str, elem: &str, elemental: bool, suffix: &str) -> Vec<String> {
    let mut names = vec![format!("{prefix}{elem}{suffix}")];
    if elemental {
        names.push(format!("{prefix}Elemental{suffix}"));
    }
    names
}

/// `calcs.resistances`: maximum, total and final resistances for the player
/// and their totems.
pub fn resistances(env: &mut Env) {
    env.player.output.insert("PhysicalResist".to_owned(), 0.0);
    convert(env, "MaxResConvertTo", "ResistMax", "Max Resistance");
    convert(env, "ResConvertTo", "Resist", "Resistance");

    if env
        .player()
        .flag(None, "ElementalResistMaxIsHighestResistMax")
    {
        let mut highest = (0.0, "");
        for (elem, _) in RESISTS.into_iter().filter(|(_, elemental)| *elemental) {
            let max = max_resist(env, "", elem, true);
            if max > highest.0 {
                highest = (max, elem);
            }
        }
        for (elem, _) in RESISTS.into_iter().filter(|(_, elemental)| *elemental) {
            let source = Some(format!("{} Melding of the Flesh", highest.1));
            let name = format!("{elem}ResistMax");
            env.player
                .mods
                .add_number(name, Override, highest.0, source);
        }
    }

    for (elem, elemental) in RESISTS {
        let max = max_resist(env, "", elem, elemental).trunc();
        let (total, over_time) = total_resist(env, "", elem, elemental);
        let totem_max = max_resist(env, "Totem", elem, elemental).trunc();
        let (totem_total, _) = total_resist(env, "Totem", elem, elemental);

        let resist = total.min(max).max(RESIST_FLOOR);
        let totem_resist = totem_total.min(totem_max).max(RESIST_FLOOR);
        env.player.output.extend([
            (format!("{elem}Resist"), resist),
            (format!("{elem}ResistTotal"), total),
            (format!("{elem}ResistOverCap"), (total - max).max(0.0)),
            (format!("{elem}ResistOver75"), (resist - 75.0).max(0.0)),
            (format!("Missing{elem}Resist"), (max - resist).max(0.0)),
            (
                format!("{elem}ResistOverTime"),
                over_time.min(max).max(RESIST_FLOOR),
            ),
            (format!("Totem{elem}Resist"), totem_resist),
            (format!("Totem{elem}ResistTotal"), totem_total),
            (
                format!("Totem{elem}ResistOverCap"),
                (totem_total - totem_max).max(0.0),
            ),
            (
                format!("MissingTotem{elem}Resist"),
                (totem_max - totem_resist).max(0.0),
            ),
        ]);
    }
}

/// Adds the modifiers for one resistance that also apply to another. Each
/// conversion sees the results of the ones before it, as in Lua.
fn convert(env: &mut Env, conversion: &str, stat: &str, label: &str) {
    for (from, _) in RESISTS {
        let from_stat = format!("{from}{stat}");
        let mut base = None;
        for (to, _) in RESISTS {
            let player = env.player();
            let rate = player.sum(Base, None, &[&format!("{from}{conversion}{to}")]) / 100.0;
            if rate == 0.0 {
                continue;
            }
            let base = *base.get_or_insert_with(|| {
                let mods = numbers(env, Base, &from_stat).into_iter();
                mods.filter(|(_, source)| source.as_deref() != Some("Base"))
                    .map(|(value, _)| value)
                    .sum::<f64>()
            });
            let to_stat = format!("{to}{stat}");
            if base != 0.0 {
                let source = Some(format!("{from} To {to} {label} Conversion"));
                env.player
                    .mods
                    .add_number(&to_stat, Base, base * rate, source);
            }
            if stat == "Resist" {
                for mod_type in [Inc, More] {
                    for (value, source) in numbers(env, mod_type, &from_stat) {
                        env.player
                            .mods
                            .add_number(&to_stat, mod_type, value * rate, source);
                    }
                }
            }
        }
    }
}

fn numbers(env: &Env, mod_type: ModType, name: &str) -> Vec<(f64, Option<String>)> {
    env.player()
        .tabulate(mod_type, None, &[name])
        .into_iter()
        .filter_map(|(value, m)| match value {
            Value::Number(n) => Some((n, m.source.clone())),
            _ => None,
        })
        .collect()
}

fn max_resist(env: &Env, prefix: &str, elem: &str, elemental: bool) -> f64 {
    let names = resist_names(prefix, elem, elemental, "ResistMax");
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let player = env.player();
    player
        .override_value(None, names[0])
        .unwrap_or_else(|| player.sum(Base, None, &names).min(MAX_RESIST_CAP))
}

/// The uncapped resistance against hits, and against damage over time.
/// Fractions are cut off.
fn total_resist(env: &Env, prefix: &str, elem: &str, elemental: bool) -> (f64, f64) {
    let names = resist_names(prefix, elem, elemental, "Resist");
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let player = env.player();
    if let Some(total) = player.override_value(None, names[0]) {
        return (total.trunc(), total.trunc());
    }
    let factor = player.factor(None, &names).max(0.0);
    let over_time = Cfg {
        flags: Some(DOT),
        keyword_flags: Some(0),
        slot_name: None,
        ..Cfg::default()
    };
    let total = |cfg| (player.sum(Base, cfg, &names) * factor).trunc();
    (total(None), total(Some(over_time)))
}

/// The armour part of `calcs.defence`. Run [`resistances`] first, because
/// armour can scale with fire resistance.
///
/// Lua works out block chance between the two. Until that is ported, armour
/// that scales with block chance is too low and is reported in
/// [`Env::unsupported`].
pub fn armour(env: &mut Env) {
    for (flag, stat) in [
        ("ArmourIncreasedByUncappedFireRes", "FireResistTotal"),
        ("ArmourIncreasedByOvercappedFireRes", "FireResistOverCap"),
    ] {
        let granted = env.player().tabulate(Flag, None, &[flag]);
        if let Some((_, m)) = granted.first() {
            let (resist, source) = (env.player.output[stat], m.source.clone());
            env.player.mods.add_number("Armour", Inc, resist, source);
        }
    }

    const ARMOUR: [&str; 3] = ["Armour", "ArmourAndEvasion", "Defences"];
    const EVASION_AS_ARMOUR: [&str; 4] = ["Armour", "Evasion", "ArmourAndEvasion", "Defences"];
    let player = env.player();
    let flag = |name: &str| player.flag(None, name);
    let base = |names: &[&str]| player.sum(Base, None, names);

    let iron_reflexes = flag("IronReflexes");
    let mut armour = 0.0;
    let mut gear_armour = 0.0;
    let mut gear_evasion = 0.0;
    for slot in [
        "Helmet",
        "Gloves",
        "Boots",
        "Body Armour",
        "Weapon 2",
        "Weapon 3",
    ] {
        let Some(item) = env.player.armour_data.get(slot) else {
            continue;
        };
        let cfg = Some(Cfg {
            slot_name: Some(slot),
            ..Cfg::default()
        });
        let no_armour = flag(&format!("GainNoArmourFrom{slot}"));
        let no_evasion = flag(&format!("GainNoEvasionFrom{slot}")) || (no_armour && iron_reflexes);
        let mut armour_base = if no_armour { 0.0 } else { item.armour };
        let mut evasion_base = if no_evasion { 0.0 } else { item.evasion };
        if slot == "Body Armour" && flag("ConvertBodyArmourArmourEvasionToWard") {
            let to_ward = (base(&["BodyArmourArmourEvasionToWardPercent"]) / 100.0).min(1.0);
            armour_base -= armour_base * to_ward;
            evasion_base -= evasion_base * to_ward;
        }
        if armour_base > 0.0 {
            let shared = format!("{slot}ESAndArmour");
            let names = [ARMOUR[0], ARMOUR[1], ARMOUR[2], &shared];
            armour += armour_base * player.factor(cfg, &names);
            gear_armour += armour_base;
        }
        if evasion_base > 0.0 {
            gear_evasion += evasion_base;
            if iron_reflexes {
                armour += evasion_base * player.factor(cfg, &EVASION_AS_ARMOUR);
            }
        }
    }

    let global_armour = base(&["Armour", "ArmourAndEvasion"]);
    if global_armour > 0.0 {
        armour += global_armour * player.factor(None, &ARMOUR);
    }
    let global_evasion = base(&["Evasion", "ArmourAndEvasion"]);
    if global_evasion > 0.0 && iron_reflexes {
        armour += global_evasion * player.factor(None, &EVASION_AS_ARMOUR);
    }
    let from_mana = base(&["ManaConvertToArmour"]);
    if from_mana > 0.0 {
        let converted = 2.0 * base(&["Mana"]) * from_mana / 100.0;
        let names = ["Mana", "Armour", "ArmourAndEvasion", "Defences"];
        armour += converted * player.factor(None, &names);
    }
    let from_life = base(&["LifeGainAsArmour"]);
    if from_life > 0.0 {
        armour += if flag("ChaosInoculation") {
            1.0
        } else {
            let names = ["Life", "Armour", "ArmourAndEvasion", "Defences"];
            base(&["Life"]) * from_life / 100.0 * player.factor(None, &names)
        };
    }
    let from_evasion = base(&["EvasionGainAsArmour"]);
    if from_evasion > 0.0 {
        let names = ["Evasion", "Armour", "ArmourAndEvasion", "Defences"];
        armour +=
            (global_evasion + gear_evasion) * from_evasion / 100.0 * player.factor(None, &names);
    }

    let total = player
        .override_value(None, "Armour")
        .unwrap_or_else(|| round(armour).max(0.0));
    env.player.output.insert("Armour".to_owned(), total);
    env.player
        .output
        .insert("Gear:Armour".to_owned(), gear_armour);
}
