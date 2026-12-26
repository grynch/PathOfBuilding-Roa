//! Rolls and scaling in the text of an item line. Ported from `src/Modules/ItemTools.lua`.

use pob_mods::lua::{Key, LuaValue, Table};

use super::data::{GameData, TableExt, strings};
use super::lines::{Parsed, number_len};
use crate::round;

/// Lua's `tostring`, which writes 14 digits.
fn number_text(n: f64) -> String {
    let rounded: f64 = format!("{n:.13e}").parse().unwrap_or(n);
    // Avoids "-0".
    (rounded + 0.0).to_string()
}

/// The number at the start of the text, with its sign if it is a minus.
fn signed_number(text: &str) -> Option<(f64, usize)> {
    let sign = usize::from(text.starts_with('-'));
    let len = number_len(&text[sign..]);
    let value = text[..sign + len].parse().ok()?;
    (len > 0).then_some((value, sign + len))
}

/// The range `(min-max)` at the start of the text, with its length.
fn range_at(text: &str) -> Option<(f64, f64, usize)> {
    let rest = text.strip_prefix('(')?;
    let (min, len) = signed_number(rest)?;
    let rest = rest[len..].strip_prefix('-')?;
    let (max, max_len) = signed_number(rest)?;
    rest[max_len..].strip_prefix(')')?;
    Some((min, max, len + max_len + 3))
}

pub(super) fn has_range(line: &str) -> bool {
    line.match_indices('(')
        .any(|(i, _)| range_at(&line[i..]).is_some())
}

/// Replaces each range. `replace` gets the sign in front of it, which it also has to write.
fn replace_ranges(
    line: &str,
    signs: &[char],
    mut replace: impl FnMut(&str, f64, f64) -> String,
) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('(') {
        let (before, tail) = rest.split_at(start);
        match range_at(tail) {
            Some((min, max, len)) => {
                let text = before.strip_suffix(signs).unwrap_or(before);
                out.push_str(text);
                out.push_str(&replace(&before[text.len()..], min, max));
                rest = &tail[len..];
            }
            None => {
                out.push_str(before);
                out.push('(');
                rest = &tail[1..];
            }
        }
    }
    out + rest
}

/// Turns "-10% increased" into "10% reduced".
fn use_antonyms(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('-') {
        let (before, tail) = rest.split_at(start);
        out.push_str(before);
        let len = 1 + number_len(&tail[1..]);
        let word = tail[len..].strip_prefix("% ").unwrap_or_default();
        let word = &word[..word.bytes().take_while(u8::is_ascii_alphabetic).count()];
        let antonym = match word {
            _ if len == 1 => None,
            "increased" => Some("reduced"),
            "reduced" => Some("increased"),
            "more" => Some("less"),
            "less" => Some("more"),
            _ => None,
        };
        match antonym {
            Some(antonym) => {
                out.push_str(&tail[1..len]);
                out.push_str("% ");
                out.push_str(antonym);
                rest = &tail[len + 2 + word.len()..];
            }
            None => {
                out.push('-');
                rest = &tail[1..];
            }
        }
    }
    out + rest
}

/// `itemLib.applyRange`: writes the rolled values into a line. `range` goes from 0 to 1.
pub(super) fn apply_range(data: &GameData, line: &str, range: f64, scale: f64) -> String {
    let rolled = replace_ranges(line, &['+', '-'], |sign, min, max| {
        let value = min + range * (max - min);
        let value = if sign == "-" { -value } else { value };
        let sign = if sign == "+" && value > 0.0 { "+" } else { "" };
        sign.to_owned() + &number_text(value)
    });
    let rolled = use_antonyms(&rolled);
    let mut shape = String::new();
    let mut values = Vec::new();
    let mut rest = rolled.as_str();
    while let Some(digit) = rest.find(|c: char| c.is_ascii_digit()) {
        let start = digit - usize::from(rest[..digit].ends_with('-'));
        let len = digit - start + number_len(&rest[digit..]);
        shape.push_str(&rest[..start]);
        shape.push('#');
        values.push(rest[start..start + len].to_owned());
        rest = &rest[start + len..];
    }
    shape.push_str(rest);

    let Some((shape, values, formats)) = scalable_line(&data.scalability, &shape, &values) else {
        return unlisted_line(data, line, range, scale);
    };
    let mut parts = shape.split('#');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (i, part) in parts.enumerate() {
        if let (Some(value), Some(LuaValue::Table(format))) =
            (values.get(i), formats.get(&Key::Int(i as i64 + 1)))
        {
            let scale = if format.is_true("isScalable") {
                scale
            } else {
                1.0
            };
            let value = value.parse().unwrap_or(0.0);
            out.push_str(&format_value(
                value,
                scale,
                &strings(format.table("formats")),
            ));
        } else if let Some(value) = values.get(i) {
            out.push_str(value);
        }
        out.push_str(part);
    }
    out
}

/// Looks the line up, first with all of its numbers written out, then with fewer and fewer. Gives the
/// line and the numbers that were not written out.
fn scalable_line<'t>(
    scalability: &'t Table,
    shape: &str,
    values: &[String],
) -> Option<(String, Vec<String>, &'t Table)> {
    let count = values.len().min(16);
    let mut choices: Vec<Vec<usize>> = (0..1_u32 << count)
        .map(|bits| (0..count).filter(|i| bits & (1 << i) != 0).collect())
        .collect();
    choices.sort_by(|a: &Vec<usize>, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    choices.into_iter().find_map(|written| {
        let mut parts = shape.split('#');
        let mut line = parts.next()?.to_owned();
        for (i, part) in parts.enumerate() {
            line.push_str(if written.contains(&i) {
                &values[i]
            } else {
                "#"
            });
            line.push_str(part);
        }
        let formats = scalability.table(&line.replace("+#", "#"))?;
        let left = (0..values.len()).filter(|i| !written.contains(i));
        Some((line, left.map(|i| values[i].clone()).collect(), formats))
    })
}

fn round_symmetric(value: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    ((value.abs() * factor + 0.5).floor() / factor).copysign(value)
}

/// `itemLib.formatValue`. The formats say in what steps the game stores the value.
fn format_value(value: f64, scale: f64, formats: &[String]) -> String {
    let (mut steps, mut decimals, mut if_required) = (1.0, None, false);
    for format in formats {
        let words = format.as_str();
        let step = match words {
            _ if words.starts_with("divide_by_two_") => 2.0,
            "divide_by_three" => 3.0,
            "divide_by_four" => 4.0,
            "divide_by_five" => 5.0,
            "divide_by_six" => 6.0,
            _ if words.starts_with("divide_by_ten_thousand") => 10_000.0,
            _ if words.starts_with("divide_by_ten_") => 10.0,
            "divide_by_twelve" => 12.0,
            "divide_by_fifteen_0dp" => 15.0,
            "divide_by_twenty" => 20.0,
            "divide_by_twenty_then_double_0dp" => 10.0,
            "divide_by_one_thousand" => 1000.0,
            _ if words.starts_with("divide_by_one_hundred") => 100.0,
            _ if words.starts_with("per_minute_to_per_second") => 60.0,
            _ if words.starts_with("milliseconds_to_seconds") => 1000.0,
            "locations_to_metres" | "deciseconds_to_seconds" => 10.0,
            _ => continue,
        };
        steps = step;
        decimals = ["0dp", "1dp", "2dp"]
            .iter()
            .position(|dp| words.contains(dp))
            .map(|n| n as i32);
        if words == "locations_to_metres" {
            decimals = Some(1);
        }
        if_required = words.ends_with("if_required") || words == "divide_by_two_0dp";
    }
    let mut value = round_symmetric(value * steps, 0);
    if scale != 1.0 {
        value = (value * scale).trunc();
    }
    value /= steps;
    match decimals {
        Some(n) if if_required => number_text(round_symmetric(value, n)),
        Some(n) => format!("{:.*}", n as usize, round_symmetric(value, n)),
        None => {
            let decimals = (steps.log10() + 0.001).floor().min(2.0) as i32;
            number_text(round_symmetric(value, decimals))
        }
    }
}

/// The fallback in `applyRange` for lines that `ModScalability.lua` does not list.
fn unlisted_line(data: &GameData, line: &str, range: f64, scale: f64) -> String {
    let mut same_precision = true;
    let plain = replace_ranges(line, &['+'], |sign, min, max| {
        let value = min + range * (max - min);
        let whole = round(value);
        same_precision &= whole == value;
        if whole < 0.0 { "" } else { sign }.to_owned() + &number_text(whole)
    });
    let plain = use_antonyms(&plain);
    if same_precision && scale == 1.0 {
        return plain;
    }

    let mut precision = None;
    if let Parsed::Mods(mods) = data.lines.parse(&plain) {
        for m in &mods {
            precision = super::high_precision(&m.name, m.mod_type).or(precision);
        }
    }
    let has_decimals = line
        .split('.')
        .skip(1)
        .any(|part| part.starts_with(|c: char| c.is_ascii_digit()));
    let precision = precision.or(has_decimals.then_some(1));
    let power = 10_f64.powi(precision.unwrap_or(0));
    let mut numbers = 0;
    let rolled = replace_ranges(line, &['+'], |sign, min, max| {
        numbers += 1;
        let value = round((min + range * (max - min)) * power) / power;
        if value < 0.0 { "" } else { sign }.to_owned() + &number_text(value)
    });
    let rolled = use_antonyms(&rolled);
    if scale == 1.0 {
        return rolled;
    }
    // `applyValueScalar`. Without a range, only the first number scales.
    let mut left = numbers.max(1);
    let mut out = String::new();
    let mut rest = rolled.as_str();
    while left > 0
        && let Some(start) = rest.find(|c: char| c.is_ascii_digit())
    {
        let len = number_len(&rest[start..]);
        let value: f64 = rest[start..start + len].parse().unwrap_or(0.0);
        let nudge = if precision.is_some() { 0.0 } else { 0.001 };
        out.push_str(&rest[..start]);
        out.push_str(&number_text(
            (value * scale * power + nudge).floor() / power,
        ));
        rest = &rest[start + len..];
        left -= 1;
    }
    out + rest
}

/// `itemLib.isZeroValueLine`.
pub(super) fn is_zero(line: &str) -> bool {
    let zero = |text: &str| {
        let text = text.strip_prefix('+').unwrap_or(text);
        text.strip_prefix('0')
            .is_some_and(|rest| rest.strip_prefix('%').unwrap_or(rest).starts_with(' '))
    };
    let counts_up = ["0 to ", "0% to "].iter().any(|text| {
        line.split(text)
            .skip(1)
            .any(|rest| rest.starts_with(|c: char| ('1'..='9').contains(&c)))
    });
    zero(line)
        || (line.match_indices(' ').any(|(i, _)| zero(&line[i + 1..])) && !counts_up)
        || line.contains(" 0-0 ")
        || line.contains(" 0 to 0 ")
}
