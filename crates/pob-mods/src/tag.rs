//! Tags: the conditions and scaling rules attached to a modifier.
//!
//! Each struct has the fields that `ModStore:EvalMod` and the skill setup code
//! read, under their Lua names in snake case. Loading fails on a field that is
//! not listed here, so that new Lua data cannot lose information silently.

use crate::lua::{Field, Fields, Key, LuaValue, Table};

macro_rules! tags {
    ($(
        $(#[$doc:meta])*
        $kind:ident { $($(#[$field_doc:meta])* $field:ident = $lua:literal: $type:ty,)* }
    )*) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, PartialEq, Default)]
            pub struct $kind { $($(#[$field_doc])* pub $field: $type,)* }

            impl From<$kind> for Tag {
                fn from(tag: $kind) -> Tag {
                    Tag::$kind(tag)
                }
            }
        )*

        #[derive(Debug, Clone, PartialEq)]
        pub enum Tag { $($kind($kind),)* }

        impl Tag {
            pub(crate) fn from_table(table: Table) -> Result<Tag, String> {
                let mut fields = Fields(table);
                let kind: String = fields.take("type")?;
                let tag = match kind.as_str() {
                    $(stringify!($kind) => Tag::$kind($kind {
                        $($field: fields.take($lua).map_err(|e| format!("{kind} tag: {e}"))?,)*
                    }),)*
                    _ => return Err(format!("unknown tag type {kind}")),
                };
                fields.finish().map_err(|e| format!("{kind} tag: {e}"))?;
                Ok(tag)
            }

            pub(crate) fn into_table(self) -> Table {
                let (kind, fields): (&str, Vec<(&str, Option<LuaValue>)>) = match self {
                    $(Tag::$kind(tag) => {
                        let $kind { $($field,)* } = tag;
                        (stringify!($kind), vec![$(($lua, $field.write()),)*])
                    })*
                };
                fields
                    .into_iter()
                    .chain([("type", kind.to_owned().write())])
                    .filter_map(|(name, value)| Some((Key::Str(name.to_owned()), value?)))
                    .collect()
            }
        }
    };
}

tags! {
    /// Scales the value by a multiplier variable.
    Multiplier {
        var = "var": Option<String>,
        var_list = "varList": Vec<String>,
        actor = "actor": Option<String>,
        div = "div": Option<f64>,
        div_var = "divVar": Option<String>,
        base = "base": Option<f64>,
        no_floor = "noFloor": bool,
        invert = "invert": bool,
        limit = "limit": Option<f64>,
        limit_var = "limitVar": Option<String>,
        limit_stat = "limitStat": Option<String>,
        limit_actor = "limitActor": Option<String>,
        limit_total = "limitTotal": bool,
        limit_neg_total = "limitNegTotal": bool,
        global_limit = "globalLimit": Option<f64>,
        global_limit_key = "globalLimitKey": Option<String>,
    }
    MultiplierThreshold {
        var = "var": Option<String>,
        var_list = "varList": Vec<String>,
        actor = "actor": Option<String>,
        threshold = "threshold": Option<f64>,
        threshold_var = "thresholdVar": Option<String>,
        threshold_actor = "thresholdActor": Option<String>,
        upper = "upper": bool,
        equals = "equals": bool,
    }
    /// Scales the value by a stat of the actor.
    PerStat {
        stat = "stat": Option<String>,
        stat_list = "statList": Vec<String>,
        actor = "actor": Option<String>,
        div = "div": Option<f64>,
        div_var = "divVar": Option<String>,
        base = "base": Option<f64>,
        limit = "limit": Option<f64>,
        limit_var = "limitVar": Option<String>,
        limit_total = "limitTotal": bool,
        global_limit = "globalLimit": Option<f64>,
        global_limit_key = "globalLimitKey": Option<String>,
    }
    /// Scales the value by a percentage of a stat.
    PercentStat {
        stat = "stat": Option<String>,
        stat_list = "statList": Vec<String>,
        actor = "actor": Option<String>,
        percent = "percent": Option<f64>,
        percent_var = "percentVar": Option<String>,
        base = "base": Option<f64>,
        floor = "floor": bool,
        limit = "limit": Option<f64>,
        limit_var = "limitVar": Option<String>,
        limit_total = "limitTotal": bool,
    }
    StatThreshold {
        stat = "stat": Option<String>,
        stat_list = "statList": Vec<String>,
        threshold = "threshold": Option<f64>,
        threshold_stat = "thresholdStat": Option<String>,
        threshold_percent = "thresholdPercent": Option<f64>,
        threshold_percent_var = "thresholdPercentVar": Option<String>,
        upper = "upper": bool,
    }
    /// Scales the value by skill distance. Each ramp point is `[distance, scale]`.
    DistanceRamp {
        ramp = "ramp": Vec<[f64; 2]>,
    }
    /// Scales the value from `ramp[0]` in melee range to `ramp[1]`.
    MeleeProximity {
        ramp = "ramp": [f64; 2],
    }
    Limit {
        limit = "limit": Option<f64>,
        limit_var = "limitVar": Option<String>,
    }
    Condition {
        var = "var": Option<String>,
        var_list = "varList": Vec<String>,
        neg = "neg": bool,
        /// Present in one cached line. `EvalMod` ignores it.
        actor = "actor": Option<String>,
    }
    ActorCondition {
        actor = "actor": Option<String>,
        var = "var": Option<String>,
        var_list = "varList": Vec<String>,
        neg = "neg": bool,
    }
    ItemCondition {
        item_slot = "itemSlot": String,
        all_slots = "allSlots": bool,
        both_slots = "bothSlots": bool,
        exclude_self = "excludeSelf": bool,
        search_cond = "searchCond": Option<String>,
        rarity_cond = "rarityCond": Option<String>,
        corrupted_cond = "corruptedCond": Option<bool>,
        shaper_cond = "shaperCond": Option<bool>,
        elder_cond = "elderCond": Option<bool>,
        name_cond = "nameCond": Option<String>,
        neg = "neg": bool,
    }
    SocketedIn {
        slot_name = "slotName": Option<String>,
        keyword = "keyword": Option<String>,
        socket_color = "socketColor": Option<String>,
        sockets = "sockets": Option<Sockets>,
        neg = "neg": bool,
    }
    SkillName {
        skill_name = "skillName": Option<String>,
        skill_name_list = "skillNameList": Vec<String>,
        include_transfigured = "includeTransfigured": bool,
        summon_skill = "summonSkill": bool,
        /// Present in one cached line. `EvalMod` ignores it.
        skill_id = "skillId": Option<String>,
        neg = "neg": bool,
    }
    SkillId {
        skill_id = "skillId": String,
    }
    SkillPart {
        skill_part = "skillPart": Option<u32>,
        skill_part_list = "skillPartList": Vec<u32>,
        neg = "neg": bool,
    }
    /// Holds values of the `SkillType` table in `src/Data/Global.lua`.
    SkillType {
        skill_type = "skillType": Option<u32>,
        skill_type_list = "skillTypeList": Vec<u32>,
        neg = "neg": bool,
    }
    BaseFlag {
        base_flag = "baseFlag": String,
        neg = "neg": bool,
    }
    SlotName {
        slot_name = "slotName": Option<String>,
        slot_name_list = "slotNameList": Vec<String>,
        neg = "neg": bool,
    }
    /// Applies in slot 1 or 2 of a pair, such as the left or right ring.
    SlotNumber {
        num = "num": u32,
    }
    InSlot {
        num = "num": u32,
    }
    DisablesItem {
        slot_name = "slotName": String,
        exclude_item_type = "excludeItemType": Option<String>,
    }
    ModFlagOr {
        mod_flags = "modFlags": u32,
    }
    KeywordFlagAnd {
        keyword_flags = "keywordFlags": u32,
    }
    MonsterTag {
        monster_tag = "monsterTag": Option<String>,
        monster_tag_list = "monsterTagList": Vec<String>,
        neg = "neg": bool,
    }
    /// Applies the modifier as part of a buff, aura, curse or similar effect.
    GlobalEffect {
        effect_type = "effectType": String,
        effect_name = "effectName": Option<String>,
        effect_cond = "effectCond": Option<String>,
        effect_stack_var = "effectStackVar": Option<String>,
        effect_stack_limit = "effectStackLimit": Option<f64>,
        mod_cond = "modCond": Option<String>,
        div = "div": Option<f64>,
        limit = "limit": Option<f64>,
        unscalable = "unscalable": bool,
        allow_totem_buff = "allowTotemBuff": bool,
        apply_not_player = "applyNotPlayer": bool,
        apply_minions = "applyMinions": bool,
    }
    /// Marks a modifier that is not local to its item.
    Global {}
    IgnoreCond {}
}

/// The `sockets` field of a [`SocketedIn`] tag.
#[derive(Debug, Clone, PartialEq)]
pub enum Sockets {
    /// Every socketed gem has the tag's colour.
    All,
    /// The gem is in one of these socket positions.
    Positions(Vec<u32>),
    /// Fewer gems than this have the tag's colour.
    FewerThan(u32),
}

impl Field for Sockets {
    fn read(value: Option<LuaValue>) -> Result<Self, String> {
        match value {
            Some(LuaValue::String(s)) if s == "all" => Ok(Sockets::All),
            table @ Some(LuaValue::Table(_)) => Vec::read(table).map(Sockets::Positions),
            other => u32::read(other).map(Sockets::FewerThan),
        }
    }

    fn write(self) -> Option<LuaValue> {
        match self {
            Sockets::All => "all".to_owned().write(),
            Sockets::Positions(positions) => positions.write(),
            Sockets::FewerThan(count) => count.write(),
        }
    }
}
