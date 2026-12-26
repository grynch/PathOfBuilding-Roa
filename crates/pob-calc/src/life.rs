use pob_mods::ModType::{Base, Inc};

use crate::env::Env;
use crate::round;

/// The attribute part of `doActorAttribsConditions`: totals for strength,
/// dexterity and intelligence, the conditions that compare them, and their
/// bonuses to life, mana and evasion. The bonuses to damage, accuracy and
/// energy shield belong to steps that are not ported.
pub fn attributes(env: &mut Env) {
    if env.player().flag(None, "Omniscience") {
        env.unsupported
            .borrow_mut()
            .insert("Omniscience".to_owned());
    }
    // Twice, because an attribute can depend on which other one is higher.
    for _ in 0..2 {
        for stat in ["Str", "Dex", "Int"] {
            let total = round(env.player().val(stat)).max(0.0);
            env.player.output.insert(stat.to_owned(), total);
        }
        let [str, dex, int] = ["Str", "Dex", "Int"].map(|stat| env.player.output[stat]);
        let mut sorted = [str, dex, int];
        sorted.sort_by(f64::total_cmp);
        env.player
            .output
            .insert("LowestAttribute".to_owned(), sorted[0]);
        let conditions = [
            ("TwoHighestAttributesEqual", sorted[1] == sorted[2]),
            ("DexHigherThanInt", dex > int),
            ("StrHigherThanInt", str > int),
            ("IntHigherThanDex", int > dex),
            ("StrHigherThanDex", str > dex),
            ("IntHigherThanStr", int > str),
            ("DexHigherThanStr", dex > str),
            ("StrHighestAttribute", str >= dex && str >= int),
            ("IntHighestAttribute", int >= str && int >= dex),
            ("DexHighestAttribute", dex >= str && dex >= int),
            ("IntSingleHighestAttribute", int > str && int > dex),
            ("DexSingleHighestAttribute", dex > str && dex > int),
        ];
        for (name, met) in conditions {
            env.player.mods.conditions.insert(name.to_owned(), met);
        }
    }

    let [str, dex, int] = ["Str", "Dex", "Int"].map(|stat| env.player.output[stat]);
    env.player
        .output
        .insert("TotalAttr".to_owned(), str + dex + int);
    let devotion = env.player().sum(Base, None, &["Devotion"]);
    env.player.output.insert("Devotion".to_owned(), devotion);

    if env.player().flag(None, "NoAttributeBonuses") {
        return;
    }
    let bonuses = [
        (
            ["NoStrengthAttributeBonuses", "NoStrBonusToLife"],
            ("Life", Base, str / 2.0, "Strength"),
        ),
        (
            ["NoDexterityAttributeBonuses", "NoDexBonusToEvasion"],
            ("Evasion", Inc, dex / 5.0, "Dexterity"),
        ),
        (
            ["NoIntelligenceAttributeBonuses", "NoIntBonusToMana"],
            ("Mana", Base, int / 2.0, "Intelligence"),
        ),
    ];
    for (disabled_by, (name, mod_type, bonus, source)) in bonuses {
        if !disabled_by.iter().any(|flag| env.player().flag(None, flag)) {
            let source = Some(source.to_owned());
            env.player
                .mods
                .add_number(name, mod_type, bonus.floor(), source);
        }
    }
}

/// `doActorLifeMana`: the maximum life and mana, and the life percentages that
/// count as low and full.
pub fn life_mana(env: &mut Env) {
    let player = env.player();
    let percentage = |name, default| {
        let set = player.sum(Base, None, &[name]);
        100.0 * if set > 0.0 { set } else { default }
    };
    let low_life = percentage("LowLifePercentage", 0.5);
    let full_life = percentage("FullLifePercentage", 1.0);

    let chaos_inoculation = player.flag(None, "ChaosInoculation");
    let life = if chaos_inoculation {
        1.0
    } else {
        player.override_value(None, "Life").unwrap_or_else(|| {
            let base = player.sum(Base, None, &["Life"]);
            let converted = player.sum(Base, None, &["LifeConvertToEnergyShield"]);
            round(base * player.factor(None, &["Life"]) * (1.0 - converted / 100.0)).max(1.0)
        })
    };
    let converted = player.sum(Base, None, &["ManaConvertToArmour"]);
    let mana = round(player.val("Mana") * (1.0 - converted / 100.0));

    if chaos_inoculation {
        let conditions = &mut env.player.mods.conditions;
        conditions.insert("FullLife".to_owned(), true);
    }
    env.player.output.extend(
        [
            ("LowLifePercentage", low_life),
            ("FullLifePercentage", full_life),
            ("Life", life),
            ("Mana", mana),
            ("LowestOfMaximumLifeAndMaximumMana", life.min(mana)),
            ("MaximumLifeManaDifference", (life - mana).abs()),
        ]
        .map(|(name, value)| (name.to_owned(), value)),
    );
}
