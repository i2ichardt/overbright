//! Check rules as data (`studio/rules/<id>.toml`): limits on what the mod holds, run with the built-in checks (`checks
//! run`, the Problems list, the Mod page's readiness). A rule names a measure, a range it must stay in and how bad it
//! is when it does not; its findings are listed like any other and a passed rule is listed as passed.
//!
//! ```toml
//! [[rule]]
//! id = "low-walls"
//! title = "Drawn walls are at most 8 m tall"
//! measure = "wall.height"
//! max = 8
//! level = "warning"                  # error, warning (the default) or info
//! text = "Wall {id} is {value} m tall; the limit is {max} m"      # optional
//! ```
//!
//! The measures are in [`MEASURES`]; a rule reads the mod's own documents only (never the game's files), so it gives
//! the same answer on every computer.

use std::path::Path;

use glam::Vec2;
use ob_map::tools::map::format::{CollisionEdit, MapMod, PropEdit};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Loaded, Origin, Roots};
use crate::session::Level;
use crate::validate::Check;

/// A measure: its name, the group of checks it belongs to, what it is measured on, its unit and what it counts.
#[derive(Debug, PartialEq, Eq)]
pub struct Measure {
    pub name: &'static str,
    /// The checks it sits with: `placement`, `collision`, `races` or `records`.
    pub group: &'static str,
    /// What one value belongs to: the mod, a wall, a ground, a race, a record's field.
    pub per: &'static str,
    pub unit: &'static str,
    pub what: &'static str,
}

/// Every measure a rule can use.
pub const MEASURES: &[Measure] = &[
    Measure { name: "props.added", group: "placement", per: "mod", unit: "", what: "how many props the mod adds" },
    Measure { name: "props.moved", group: "placement", per: "mod", unit: "", what: "how many of the game's props the mod moves" },
    Measure { name: "props.hidden", group: "placement", per: "mod", unit: "", what: "how many of the game's props the mod hides" },
    Measure { name: "wall.height", group: "collision", per: "wall", unit: "m", what: "the height of each drawn wall" },
    Measure { name: "wall.length", group: "collision", per: "wall", unit: "m", what: "the length of each drawn wall along the ground" },
    Measure { name: "ground.points", group: "collision", per: "ground", unit: "", what: "the corners of each drawn ground" },
    Measure { name: "collision.removed", group: "collision", per: "mod", unit: "", what: "how many faces of the game's collision the mod removes" },
    Measure { name: "race.laps", group: "races", per: "race", unit: "", what: "the laps of each race" },
    Measure { name: "race.checkpoints", group: "races", per: "race", unit: "", what: "the checkpoints of each race" },
    Measure { name: "race.grid", group: "races", per: "race", unit: "", what: "the grid slots of each race" },
    Measure { name: "record.value", group: "records", per: "record", unit: "", what: "each value the mod sets in a record kind (`kind`, and `field` for some: a trailing * matches a start)" },
    Measure { name: "record.count", group: "records", per: "kind", unit: "", what: "how many values the mod sets in a record kind (`kind`)" },
];

/// One rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// The file it is in.
    pub file: String,
    pub origin: Origin,
    pub id: String,
    pub title: String,
    pub measure: &'static Measure,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub level: Level,
    pub text: String,
    pub kind: Option<String>,
    pub field: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    id: String,
    title: String,
    measure: String,
    #[serde(default)]
    min: Option<f64>,
    #[serde(default)]
    max: Option<f64>,
    #[serde(default)]
    level: Option<String>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    field: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "rule")]
    rules: Vec<Raw>,
}

/// The most rules in one file.
pub const MAX_RULES: usize = 200;

/// Level's word.
pub fn level_word(l: Level) -> &'static str {
    match l {
        Level::Error => "error",
        Level::Warning => "warning",
        Level::Info => "info",
    }
}

/// Read a rules file.
pub fn parse(file: &str, origin: Origin, text: &str) -> Result<Vec<Rule>, String> {
    let f: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    if f.rules.is_empty() {
        return Err("no `[[rule]]` in the file".into());
    }
    if f.rules.len() > MAX_RULES {
        return Err(format!("more than {MAX_RULES} rules"));
    }
    let mut out: Vec<Rule> = Vec::new();
    for r in f.rules {
        let at = |m: &str| format!("rule `{}`: {m}", r.id);
        if !super::valid_id(&r.id) {
            return Err(at("the id is a-z, 0-9, - and _"));
        }
        if out.iter().any(|o| o.id == r.id) {
            return Err(at("the id is there twice"));
        }
        let Some(measure) = MEASURES.iter().find(|m| m.name == r.measure) else {
            let names: Vec<&str> = MEASURES.iter().map(|m| m.name).collect();
            return Err(at(&format!("`{}` is not a measure: use {}", r.measure, names.join(", "))));
        };
        if r.min.is_none() && r.max.is_none() {
            return Err(at("give `min`, `max` or both"));
        }
        if let (Some(a), Some(b)) = (r.min, r.max)
            && a > b
        {
            return Err(at("min is above max"));
        }
        if r.title.trim().is_empty() {
            return Err(at("it needs a title"));
        }
        let level = match r.level.as_deref() {
            None | Some("warning") => Level::Warning,
            Some("error") => Level::Error,
            Some("info") => Level::Info,
            Some(o) => return Err(at(&format!("`{o}` is not a level: error, warning or info"))),
        };
        if measure.group == "records" {
            match r.kind.as_deref() {
                Some(k) if crate::records::kind(k).is_some() => {}
                _ => return Err(at(&format!("`kind` is one of {}", crate::records::KINDS.join(", ")))),
            }
        } else if r.kind.is_some() || r.field.is_some() {
            return Err(at("`kind` and `field` are for the record measures"));
        }
        if r.field.is_some() && measure.name != "record.value" {
            return Err(at("`field` is for `record.value`"));
        }
        out.push(Rule {
            file: file.into(),
            origin,
            id: r.id,
            title: r.title,
            measure,
            min: r.min,
            max: r.max,
            level,
            text: r.text,
            kind: r.kind,
            field: r.field,
        });
    }
    Ok(out)
}

/// Every rule: Studio's own folder's, the mod's.
pub fn load(roots: &Roots) -> Loaded<Rule> {
    let l = super::load(roots, "rules", &[], |id, origin, _: &Path, text| parse(id, origin, text));
    Loaded { items: l.items.into_iter().flatten().collect(), unread: l.unread }
}

/// What the rules read.
pub struct Inputs<'a> {
    pub map: &'a MapMod,
    /// A document of the mod by name (`records/car.toml`).
    pub doc: &'a dyn Fn(&str) -> Option<String>,
}

/// One value a measure gave.
struct Value1 {
    /// What it is of: a wall's id, a race's id, `kind:record.field`.
    item: String,
    value: f64,
    wall: Option<String>,
    race: Option<usize>,
    at: Option<Vec2>,
}

fn plain(item: &str, value: f64) -> Value1 {
    Value1 { item: item.into(), value, wall: None, race: None, at: None }
}

fn matches_field(pattern: &str, field: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(start) => field.starts_with(start),
        None => pattern == field,
    }
}

fn measured(r: &Rule, i: &Inputs) -> Vec<Value1> {
    let m = i.map;
    match r.measure.name {
        "props.added" => vec![plain("", m.props.iter().filter(|p| matches!(p, PropEdit::Add { .. })).count() as f64)],
        "props.moved" => vec![plain("", m.props.iter().filter(|p| matches!(p, PropEdit::Move { .. })).count() as f64)],
        "props.hidden" => vec![plain("", m.props.iter().filter(|p| matches!(p, PropEdit::Delete { .. })).count() as f64)],
        "collision.removed" => {
            vec![plain("", m.collision.iter().filter(|c| matches!(c, CollisionEdit::Remove { .. })).count() as f64)]
        }
        "wall.height" | "wall.length" => m
            .collision
            .iter()
            .filter_map(|c| match c {
                CollisionEdit::Wall { id, from, to, height, .. } => {
                    let v = if r.measure.name == "wall.height" { f64::from(*height) } else { f64::from(from.truncate().distance(to.truncate())) };
                    let mid = (from.truncate() + to.truncate()) * 0.5;
                    Some(Value1 { item: id.clone(), value: v, wall: Some(id.clone()), race: None, at: Some(mid) })
                }
                _ => None,
            })
            .collect(),
        "ground.points" => m
            .collision
            .iter()
            .filter_map(|c| match c {
                CollisionEdit::Ground { id, outline, .. } => Some(Value1 {
                    item: id.clone(),
                    value: outline.len() as f64,
                    wall: Some(id.clone()),
                    race: None,
                    at: outline.first().map(|p| p.truncate()),
                }),
                _ => None,
            })
            .collect(),
        "race.laps" | "race.checkpoints" | "race.grid" => m
            .races
            .iter()
            .enumerate()
            .map(|(k, race)| {
                let v = match r.measure.name {
                    "race.laps" => f64::from(race.laps),
                    "race.checkpoints" => race.checkpoints.len() as f64,
                    _ => race.grid.len() as f64,
                };
                Value1 { item: race.id.clone(), value: v, wall: None, race: Some(k), at: None }
            })
            .collect(),
        "record.value" | "record.count" => {
            let kind = r.kind.as_deref().unwrap_or_default();
            let text = (i.doc)(crate::records::file_of(kind)).unwrap_or_default();
            let Ok(file) = crate::records::read(kind, &text) else { return Vec::new() };
            if r.measure.name == "record.count" {
                return vec![plain(kind, file.entries.len() as f64)];
            }
            file.entries
                .iter()
                .filter(|e| r.field.as_deref().is_none_or(|f| matches_field(f, &e.field)))
                .map(|e| plain(&format!("{kind}:{}.{}", e.record, e.field), e.value))
                .collect()
        }
        _ => Vec::new(),
    }
}

fn number(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 { format!("{}", x as i64) } else { format!("{}", (x * 1000.0).round() / 1000.0) }
}

fn said(r: &Rule, v: &Value1) -> String {
    let range = |x: Option<f64>| x.map(number).unwrap_or_default();
    let text = if r.text.trim().is_empty() {
        let limit = match (r.min, r.max) {
            (Some(a), Some(b)) => format!("between {} and {}", number(a), number(b)),
            (Some(a), None) => format!("at least {}", number(a)),
            (None, Some(b)) => format!("at most {}", number(b)),
            (None, None) => String::new(),
        };
        let who = if v.item.is_empty() { String::new() } else { format!("{} is ", v.item) };
        let unit = if r.measure.unit.is_empty() { String::new() } else { format!(" {}", r.measure.unit) };
        format!("{}: {who}{}{unit} (needs {limit})", r.title, number(v.value))
    } else {
        r.text.clone()
    };
    text.replace("{id}", &v.item)
        .replace("{value}", &number(v.value))
        .replace("{min}", &range(r.min))
        .replace("{max}", &range(r.max))
        .replace("{rule}", &r.id)
        .replace("{title}", &r.title)
        .replace("{kind}", r.kind.as_deref().unwrap_or_default())
        .replace("{field}", r.field.as_deref().unwrap_or_default())
}

fn check_of(level: Level, ok: bool, text: String) -> Check {
    Check { level, ok, text, race: None, point: None, at: None, fix: None, wall: None, prop: None, code: Some("rule") }
}

/// Run `rules` on the mod: a finding for each value out of range, and a passed entry for each rule that found none.
pub fn run(rules: &[Rule], i: &Inputs) -> Vec<Check> {
    let mut out = Vec::new();
    for r in rules {
        let values = measured(r, i);
        let mut found = 0;
        for v in &values {
            let low = r.min.is_some_and(|m| v.value < m);
            let high = r.max.is_some_and(|m| v.value > m);
            if !low && !high {
                continue;
            }
            found += 1;
            let mut c = check_of(r.level, false, said(r, v));
            c.race = v.race;
            c.wall = v.wall.clone();
            c.at = v.at;
            out.push(c);
        }
        if found == 0 {
            out.push(check_of(Level::Info, true, r.title.clone()));
        }
    }
    out
}

/// The rules' loading problems as entries of the checks (a file that does not read is a warning, not silence).
pub fn unread_checks(l: &Loaded<Rule>) -> Vec<Check> {
    l.unread
        .iter()
        .map(|u| check_of(Level::Warning, false, format!("Rules file {} does not read: {}", u.file, u.why)))
        .collect()
}

/// The rules of a mod as the checks see them: loaded from its folder and Studio's own, run, with the files that did not
/// read.
pub fn checks_of(roots: &Roots, i: &Inputs) -> Vec<Check> {
    let l = load(roots);
    let mut out = run(&l.items, i);
    out.extend(unread_checks(&l));
    out
}

impl Rule {
    /// The rule as JSON (what `rules list` prints).
    pub fn json(&self) -> Value {
        json!({
            "rule": format!("{}/{}", self.file, self.id),
            "title": self.title,
            "group": self.measure.group,
            "measure": self.measure.name,
            "min": self.min,
            "max": self.max,
            "level": level_word(self.level),
            "origin": self.origin.word(),
            "kind": self.kind,
            "field": self.field,
        })
    }
}
