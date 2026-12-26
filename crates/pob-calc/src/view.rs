use std::collections::HashMap;

use pob_mods::tag::{self, Sockets, Tag};
use pob_mods::{Mod, ModType, Value};

use crate::env::{Actor, Env};
use crate::round;

/// `KeywordFlag.MatchAll` in `src/Data/Global.lua`.
const MATCH_ALL: u32 = 0x4000_0000;

/// What a total is for. Modifiers that need flags or a slot only count when
/// these match. A field that Lua leaves out is `None`.
///
/// Skill details are not ported, so tags that test the skill see none.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cfg<'a> {
    pub flags: Option<u32>,
    pub keyword_flags: Option<u32>,
    pub slot_name: Option<&'a str>,
    /// Whom an effect applies to, such as `player`.
    pub actor: Option<&'a str>,
}

/// The modifiers of one actor, with access to the other actor.
#[derive(Clone, Copy)]
pub struct View<'a> {
    env: &'a Env,
    actor: &'a Actor,
}

type GlobalLimits<'a> = HashMap<&'a str, f64>;

impl<'a> View<'a> {
    pub(crate) fn player(env: &'a Env) -> Self {
        View {
            env,
            actor: &env.player,
        }
    }

    /// `ModStore:Sum`, for `BASE` and `INC`.
    pub fn sum(self, mod_type: ModType, cfg: Option<Cfg>, names: &[&str]) -> f64 {
        let mut limits = GlobalLimits::new();
        self.matching(mod_type, cfg, names)
            .filter_map(|m| self.eval(m, cfg, Some(&mut limits)))
            .map(|value| number(&value))
            .sum()
    }

    /// `ModStore:More`. The total for each name is rounded to whole percents.
    // shortcut: SupportManaMultiplier needs 4 decimals (data.highPrecisionMods); add that when mana costs are ported.
    pub fn more(self, cfg: Option<Cfg>, names: &[&str]) -> f64 {
        let mut limits = GlobalLimits::new();
        let mut result = 1.0;
        for name in names {
            let mut total = 1.0;
            for m in self.matching(ModType::More, cfg, &[name]) {
                if let Some(value) = self.eval(m, cfg, Some(&mut limits)) {
                    total *= 1.0 + number(&value) / 100.0;
                }
            }
            result *= round(total * 100.0) / 100.0;
        }
        result
    }

    /// `calcLib.mod`: increased and more combined.
    pub fn factor(self, cfg: Option<Cfg>, names: &[&str]) -> f64 {
        (1.0 + self.sum(ModType::Inc, cfg, names) / 100.0) * self.more(cfg, names)
    }

    /// `calcLib.val`: the base value with increased and more applied.
    pub fn val(self, name: &str) -> f64 {
        let base = self.sum(ModType::Base, None, &[name]);
        if base == 0.0 {
            0.0
        } else {
            base * self.factor(None, &[name])
        }
    }

    pub fn flag(self, cfg: Option<Cfg>, name: &str) -> bool {
        self.matching(ModType::Flag, cfg, &[name])
            .any(|m| self.eval(m, cfg, None).is_some_and(|v| truthy(&v)))
    }

    /// The first override that applies.
    pub fn override_value(self, cfg: Option<Cfg>, name: &str) -> Option<f64> {
        self.matching(ModType::Override, cfg, &[name])
            .filter_map(|m| self.eval(m, cfg, None))
            .find(truthy)
            .map(|value| number(&value))
    }

    /// Each modifier that applies, with its value.
    pub fn tabulate(
        self,
        mod_type: ModType,
        cfg: Option<Cfg>,
        names: &[&str],
    ) -> Vec<(Value, &'a Mod)> {
        let mut limits = GlobalLimits::new();
        self.matching(mod_type, cfg, names)
            .filter_map(|m| Some((self.eval(m, cfg, Some(&mut limits))?, m)))
            .filter(|(value, _)| {
                truthy(value) && (*value != Value::Number(0.0) || mod_type == ModType::Override)
            })
            .collect()
    }

    fn matching(
        self,
        mod_type: ModType,
        cfg: Option<Cfg>,
        names: &[&str],
    ) -> impl Iterator<Item = &'a Mod> {
        let cfg = cfg.unwrap_or_default();
        let flags = cfg.flags.unwrap_or(0);
        let keyword_flags = cfg.keyword_flags.unwrap_or(0);
        let db = &self.actor.mods;
        names
            .iter()
            .flat_map(|name| db.named(name))
            .filter(move |m| {
                m.mod_type == mod_type
                    && flags & m.flags == m.flags
                    && keywords_match(keyword_flags, m.keyword_flags)
            })
    }

    /// `getActor`. The player has no parent. Lua skips a modifier, or falls
    /// back to this actor, when there is no such actor.
    fn related(self, name: &str) -> Option<View<'a>> {
        let actor = match name {
            "player" => &self.env.player,
            "enemy" if std::ptr::eq(self.actor, &self.env.player) => &self.env.enemy,
            "enemy" => &self.env.player,
            "parent" => return None,
            _ => {
                self.unsupported(format!("actor {name}"));
                return None;
            }
        };
        Some(View { actor, ..self })
    }

    fn unsupported(self, what: String) {
        self.env.unsupported.borrow_mut().insert(what);
    }

    pub(crate) fn condition(self, var: &str, cfg: Option<Cfg>) -> bool {
        let name = format!("Condition:{var}");
        let set = self.actor.mods.conditions.get(var);
        let met = set == Some(&true) || self.flag(cfg, &name);
        if !met && set.is_none() {
            self.check_known(name);
        }
        met
    }

    /// Reports a condition or multiplier that has no value because nothing here works it out.
    fn check_known(self, name: String) {
        if let Some(known) = &self.env.known
            && !known.contains(&name)
        {
            self.unsupported(name);
        }
    }

    fn multiplier(self, var: &str, cfg: Option<Cfg>) -> f64 {
        let name = format!("Multiplier:{var}");
        self.override_value(cfg, &name).unwrap_or_else(|| {
            let set = self.actor.mods.multipliers.get(var);
            let added = self.sum(ModType::Base, cfg, &[&name]);
            if set.is_none() && added == 0.0 {
                self.check_known(name);
            }
            set.unwrap_or(&0.0) + added
        })
    }

    fn stat(self, stat: &str) -> f64 {
        let output = |name: &str| self.actor.output.get(name).copied();
        match stat {
            // Needs the skill that reserves, and there is none in `Cfg`.
            "ManaReservedPercent" => 0.0,
            "LifeReservedPercent" if output("Life") == Some(0.0) => 0.0,
            // Not a number at -100 reservation efficiency.
            "ManaUnreserved" if output(stat).is_some_and(f64::is_nan) => {
                output("Mana").unwrap_or(0.0)
            }
            "ManaUnreserved" => output(stat).unwrap_or(0.0).max(0.0),
            _ => output(stat).unwrap_or_else(|| {
                // Lua works out block between resistances and armour. Other
                // absent stats are zero in Lua too.
                if stat.contains("BlockChance") || self.env.known.is_some() {
                    self.unsupported(format!("stat {stat}"));
                }
                0.0
            }),
        }
    }

    fn multipliers(self, var: &Option<String>, list: &[String], cfg: Option<Cfg>) -> f64 {
        names(var, list).map(|var| self.multiplier(var, cfg)).sum()
    }

    fn stats(self, stat: &Option<String>, list: &[String]) -> f64 {
        names(stat, list).map(|stat| self.stat(stat)).sum()
    }

    /// `ModStore:EvalMod`. `None` means that the modifier does not apply.
    fn eval<'m>(
        self,
        m: &'m Mod,
        cfg: Option<Cfg>,
        global_limits: Option<&mut GlobalLimits<'m>>,
    ) -> Option<Value> {
        let mut value = m.value.clone();
        for tag in &m.tags {
            self.apply(tag, &mut value, cfg)?;
        }
        if let Some(totals) = global_limits {
            for tag in &m.tags {
                let (limit, key) = match tag {
                    Tag::Multiplier(t) => (t.global_limit, &t.global_limit_key),
                    Tag::PerStat(t) => (t.global_limit, &t.global_limit_key),
                    _ => continue,
                };
                if let (Some(limit), Some(key), Value::Number(n)) = (limit, key, &mut value) {
                    let total = totals.entry(key).or_insert(0.0);
                    if *total + *n > limit {
                        *n = limit - *total;
                    }
                    *total += *n;
                }
            }
        }
        Some(value)
    }

    /// Applies one tag to the value, or gives `None` if its test fails.
    fn apply(self, tag: &Tag, value: &mut Value, cfg: Option<Cfg>) -> Option<()> {
        let pass = match tag {
            Tag::Multiplier(t) => {
                let limit_target = self.or_related(&t.limit_actor)?;
                let base = self
                    .or_related(&t.actor)?
                    .multipliers(&t.var, &t.var_list, cfg);
                let mut mult = base / self.divisor(t.div, &t.div_var, cfg);
                if !t.no_floor {
                    mult = (mult + 0.0001).floor();
                }
                let limit = t
                    .limit
                    .or_else(|| Some(limit_target.multiplier(t.limit_var.as_ref()?, cfg)))
                    .or_else(|| Some(limit_target.stat(t.limit_stat.as_ref()?)));
                let total_limit = t.limit_total || t.limit_neg_total;
                if let Some(limit) = limit.filter(|_| !total_limit) {
                    mult = mult.min(limit);
                }
                if t.invert && mult != 0.0 {
                    mult = 1.0 / mult;
                }
                scale(value, |n| {
                    let n = n * mult + t.base.unwrap_or(0.0);
                    match limit {
                        Some(limit) if t.limit_total => n.min(limit),
                        Some(limit) if t.limit_neg_total => n.max(limit),
                        _ => n,
                    }
                });
                true
            }
            Tag::MultiplierThreshold(t) => {
                let threshold_target = self.or_related(&t.threshold_actor)?;
                let target = self.or_related(&t.actor)?;
                let mult = target.multipliers(&t.var, &t.var_list, cfg);
                let threshold = t.threshold.unwrap_or_else(|| {
                    let from = match t.threshold_actor {
                        Some(_) => threshold_target,
                        None => target,
                    };
                    from.multipliers(&t.threshold_var, &[], cfg)
                });
                !((t.upper && mult > threshold)
                    || (t.equals && mult != threshold)
                    || (!t.upper && mult < threshold))
            }
            Tag::PerStat(t) => {
                let base = self
                    .or_related(&t.actor)
                    .unwrap_or(self)
                    .stats(&t.stat, &t.stat_list);
                let div = self.divisor(t.div, &t.div_var, cfg);
                let mult = (base / div + 0.0001).floor();
                let limit = self.limit(t.limit, &t.limit_var, cfg);
                scale_limited(value, mult, t.base, limit, t.limit_total, |n| n);
                true
            }
            Tag::PercentStat(t) => {
                let base = self
                    .or_related(&t.actor)
                    .unwrap_or(self)
                    .stats(&t.stat, &t.stat_list);
                let percent = t
                    .percent
                    .unwrap_or_else(|| self.multipliers(&t.percent_var, &[], cfg));
                let mut mult = base * (percent / 100.0);
                if t.floor {
                    mult = mult.floor();
                }
                let limit = self.limit(t.limit, &t.limit_var, cfg);
                scale_limited(value, mult, t.base, limit, t.limit_total, f64::ceil);
                true
            }
            Tag::StatThreshold(t) => {
                let stat = self.stats(&t.stat, &t.stat_list);
                let mut threshold = t
                    .threshold
                    .unwrap_or_else(|| self.stats(&t.threshold_stat, &[]));
                let percent = t
                    .threshold_percent
                    .or_else(|| Some(self.multiplier(t.threshold_percent_var.as_ref()?, cfg)));
                if let Some(percent) = percent {
                    threshold *= percent / 100.0;
                }
                if t.upper {
                    stat <= threshold
                } else {
                    stat >= threshold
                }
            }
            Tag::Limit(t) => {
                if let Some(limit) = self.limit(t.limit, &t.limit_var, cfg) {
                    scale(value, |n| n.min(limit));
                }
                true
            }
            Tag::Condition(t) => {
                let mut met = false;
                for var in names(&t.var, &t.var_list) {
                    // A condition that Varunastra itself added does not fail
                    // a "not using" test.
                    let added = self.actor.all_one_handed.as_ref().filter(|_| t.neg);
                    match added.and_then(|added| added.get(var)) {
                        Some(true) => {}
                        Some(false) => return None,
                        None if self.condition(var, cfg) => {
                            met = true;
                            break;
                        }
                        None => {}
                    }
                }
                met != t.neg
            }
            Tag::ActorCondition(t) => {
                // Without a condition name, Lua compares the actors.
                let met = if t.var.is_none() && t.var_list.is_empty() {
                    t.actor.is_some() && t.actor.as_deref() == cfg.and_then(|cfg| cfg.actor)
                } else {
                    self.or_related(&t.actor).is_some_and(|target| {
                        names(&t.var, &t.var_list).any(|var| target.condition(var, cfg))
                    })
                };
                met != t.neg
            }
            Tag::ItemCondition(_) => {
                self.unsupported("ItemCondition".to_owned());
                false
            }
            Tag::SocketedIn(t) => socketed_in(t, cfg?)?,
            // There is no skill, so no name, type or flag of one matches.
            Tag::SkillName(t) => t.neg,
            Tag::SkillType(t) => t.neg,
            Tag::BaseFlag(t) => t.neg,
            Tag::SkillPart(t) => cfg.is_some() && t.neg,
            Tag::SlotName(t) => {
                let slot = cfg?.slot_name;
                let met = names(&t.slot_name, &t.slot_name_list).any(|name| slot == Some(name));
                met != t.neg
            }
            Tag::ModFlagOr(t) => cfg?.flags? & t.mod_flags != 0,
            Tag::KeywordFlagAnd(t) => cfg?.keyword_flags? & t.keyword_flags == t.keyword_flags,
            // These need a skill, a distance to the enemy, or a minion.
            Tag::SkillId(_)
            | Tag::DistanceRamp(_)
            | Tag::MeleeProximity(_)
            | Tag::MonsterTag(_) => false,
            // `EvalMod` ignores these.
            Tag::SlotNumber(_)
            | Tag::InSlot(_)
            | Tag::DisablesItem(_)
            | Tag::GlobalEffect(_)
            | Tag::Global(_)
            | Tag::IgnoreCond(_) => true,
        };
        pass.then_some(())
    }

    /// The named actor, this one if there is no name, or `None` if it does not exist.
    fn or_related(self, name: &Option<String>) -> Option<View<'a>> {
        match name {
            Some(name) => self.related(name),
            None => Some(self),
        }
    }

    fn divisor(self, div: Option<f64>, div_var: &Option<String>, cfg: Option<Cfg>) -> f64 {
        match div_var {
            Some(var) => self.multiplier(var, cfg),
            None => div.unwrap_or(1.0),
        }
    }

    fn limit(
        self,
        limit: Option<f64>,
        limit_var: &Option<String>,
        cfg: Option<Cfg>,
    ) -> Option<f64> {
        limit.or_else(|| Some(self.multiplier(limit_var.as_ref()?, cfg)))
    }
}

/// A tag names either one thing or a list of them.
fn names<'t>(one: &'t Option<String>, list: &'t [String]) -> impl Iterator<Item = &'t str> {
    let one = one.iter().filter(|_| list.is_empty());
    one.chain(list).map(String::as_str)
}

fn keywords_match(flags: u32, mod_flags: u32) -> bool {
    let wanted = mod_flags & !MATCH_ALL;
    let found = flags & wanted;
    if mod_flags & MATCH_ALL != 0 {
        found == wanted
    } else {
        wanted == 0 || found != 0
    }
}

fn truthy(value: &Value) -> bool {
    *value != Value::Bool(false)
}

fn number(value: &Value) -> f64 {
    match value {
        Value::Number(n) => *n,
        _ => 0.0,
    }
}

/// Changes the number that a tag scales: the value itself, that of a nested
/// modifier, or the `value` field of a table.
fn scale(value: &mut Value, change: impl Fn(f64) -> f64) {
    match value {
        Value::Number(n) => *n = change(*n),
        Value::Mod(m) => scale(&mut m.value, change),
        Value::Table(table) => {
            let key = if table.contains_key("mod") {
                "mod"
            } else {
                "value"
            };
            if let Some(inner) = table.get_mut(key) {
                scale(inner, change);
            }
        }
        Value::Bool(_) | Value::String(_) | Value::List(_) => {}
    }
}

fn scale_limited(
    value: &mut Value,
    mult: f64,
    base: Option<f64>,
    limit: Option<f64>,
    limit_total: bool,
    rounding: impl Fn(f64) -> f64,
) {
    let limit = limit.unwrap_or(f64::INFINITY);
    let mult = if limit_total { mult } else { mult.min(limit) };
    scale(value, |n| {
        let n = rounding(n * mult + base.unwrap_or(0.0));
        if limit_total { n.min(limit) } else { n }
    });
}

/// Every test in the tag must pass, or every one must fail if it is negated.
/// There is no gem, so only the slot can match.
fn socketed_in(t: &tag::SocketedIn, cfg: Cfg) -> Option<bool> {
    let slot = t
        .slot_name
        .as_deref()
        .map(|slot| cfg.slot_name == Some(slot));
    let all_sockets = t.sockets == Some(Sockets::All);
    let gem = (t.keyword.is_some() || (t.socket_color.is_some() && !all_sockets)).then_some(false);
    if slot.is_none() && t.keyword.is_none() && t.socket_color.is_none() {
        return None;
    }
    let sockets = match &t.sockets {
        None => None,
        Some(Sockets::All) => Some(false),
        Some(Sockets::Positions(_)) => return None,
        Some(Sockets::FewerThan(count)) => Some(*count > 0),
    };
    Some(
        [slot, gem, sockets]
            .into_iter()
            .flatten()
            .all(|met| met != t.neg),
    )
}
