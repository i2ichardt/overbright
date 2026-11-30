//! Forms: the fields of a record (a race, a prop, a car value) with their defaults and checks, as a file
//! (`studio/forms/<id>.toml`). The window's form editor and `forms check` run the same checks, and a template names
//! a form for the values it asks for.
//!
//! ```toml
//! [form]
//! title = "A race"
//! record = "race"
//!
//! [[field]]
//! key = "name"
//! label = "Name"
//! type = "text"          # text, int, float, bool or choice
//! default = "My race"
//! required = true
//! max = 40               # text: the longest; int and float: the largest value
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Loaded, Origin, Roots};

/// The forms Studio has itself.
pub const BUILTIN: &[(&str, &str)] = &[("race", include_str!("builtin/forms/race.toml"))];

/// What a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ty {
    Text,
    Int,
    Float,
    Bool,
    Choice,
}

impl Ty {
    pub fn word(self) -> &'static str {
        match self {
            Ty::Text => "text",
            Ty::Int => "int",
            Ty::Float => "float",
            Ty::Bool => "bool",
            Ty::Choice => "choice",
        }
    }
}

/// One field of a form.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(rename = "type")]
    pub ty: Ty,
    #[serde(default)]
    pub default: Option<toml::Value>,
    #[serde(default)]
    pub required: bool,
    /// Text: at least this many characters; int and float: at least this.
    #[serde(default)]
    pub min: Option<f64>,
    /// Text: at most this many characters; int and float: at most this.
    #[serde(default)]
    pub max: Option<f64>,
    /// A text that is an id: `a-z`, `0-9`, `-`, `_`, at most 40.
    #[serde(default)]
    pub id: bool,
    /// A choice's words.
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub help: String,
}

impl Field {
    /// The label (the key when none is given).
    pub fn title(&self) -> &str {
        if self.label.is_empty() { &self.key } else { &self.label }
    }

    /// The default as JSON (what the field holds before anyone changes it).
    pub fn default_value(&self) -> Value {
        match (&self.default, self.ty) {
            (Some(toml::Value::String(s)), _) => json!(s),
            (Some(toml::Value::Integer(i)), Ty::Float) => json!(*i as f64),
            (Some(toml::Value::Integer(i)), _) => json!(i),
            (Some(toml::Value::Float(x)), _) => json!(x),
            (Some(toml::Value::Boolean(b)), _) => json!(b),
            _ => match self.ty {
                Ty::Text => json!(""),
                Ty::Int => json!(self.min.map_or(0, |m| m.max(0.0) as i64)),
                Ty::Float => json!(self.min.unwrap_or(0.0).max(0.0)),
                Ty::Bool => json!(false),
                Ty::Choice => json!(self.options.first().cloned().unwrap_or_default()),
            },
        }
    }

    /// `text` read as this field's value.
    pub fn parse(&self, text: &str) -> Result<Value, String> {
        let t = text.trim();
        match self.ty {
            Ty::Text | Ty::Choice => Ok(json!(text)),
            Ty::Int => t.parse::<i64>().map(|n| json!(n)).map_err(|_| format!("`{t}` is not a whole number")),
            Ty::Float => t
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .map(|x| json!(x))
                .ok_or_else(|| format!("`{t}` is not a number")),
            Ty::Bool => match t {
                "true" | "yes" | "on" => Ok(json!(true)),
                "false" | "no" | "off" => Ok(json!(false)),
                _ => Err(format!("`{t}` is not yes or no")),
            },
        }
    }

    /// Why `v` is not a good value of this field (None: it is).
    pub fn problem(&self, v: &Value) -> Option<String> {
        let bound = |x: f64, unit: &str| {
            if let Some(m) = self.min.filter(|m| x < *m) {
                return Some(format!("at least {m}{unit}"));
            }
            self.max.filter(|m| x > *m).map(|m| format!("at most {m}{unit}"))
        };
        match self.ty {
            Ty::Text => {
                let Some(s) = v.as_str() else { return Some("text expected".into()) };
                let n = s.chars().count();
                if self.required && s.trim().is_empty() {
                    return Some("needs a value".into());
                }
                if self.id && !s.is_empty() && !super::valid_id(s) {
                    return Some("use a-z, 0-9, - and _ (at most 40)".into());
                }
                bound(n as f64, " characters")
            }
            Ty::Int => match v.as_i64() {
                Some(n) => bound(n as f64, ""),
                None => Some("a whole number expected".into()),
            },
            Ty::Float => match v.as_f64() {
                Some(x) if x.is_finite() => bound(x, ""),
                _ => Some("a number expected".into()),
            },
            Ty::Bool => (!v.is_boolean()).then(|| "yes or no expected".into()),
            Ty::Choice => match v.as_str() {
                Some(s) if self.options.iter().any(|o| o == s) => None,
                _ => Some(format!("one of {}", self.options.join(", "))),
            },
        }
    }

    fn check(&self) -> Result<(), String> {
        if !super::valid_id(&self.key) {
            return Err(format!("field `{}`: the key is a-z, 0-9, - and _", self.key));
        }
        if self.ty == Ty::Choice && self.options.is_empty() {
            return Err(format!("field `{}`: a choice needs `options`", self.key));
        }
        if self.ty != Ty::Choice && !self.options.is_empty() {
            return Err(format!("field `{}`: only a choice has `options`", self.key));
        }
        if self.id && self.ty != Ty::Text {
            return Err(format!("field `{}`: only a text can be an id", self.key));
        }
        if let (Some(a), Some(b)) = (self.min, self.max)
            && a > b
        {
            return Err(format!("field `{}`: min is above max", self.key));
        }
        if self.default.is_some() {
            let d = self.default_value();
            let right = match self.ty {
                Ty::Text | Ty::Choice => d.is_string(),
                Ty::Int => d.is_i64(),
                Ty::Float => d.is_number(),
                Ty::Bool => d.is_boolean(),
            };
            if !right {
                return Err(format!("field `{}`: the default is not a {}", self.key, self.ty.word()));
            }
            if !self.required || self.ty != Ty::Text {
                if let Some(why) = self.problem(&d) {
                    return Err(format!("field `{}`: the default is wrong: {why}", self.key));
                }
            }
        }
        Ok(())
    }
}

/// A form.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub id: String,
    pub origin: Origin,
    pub title: String,
    pub summary: String,
    /// The record it is for (`race`, `prop`, `car`, ...), as a word to list it under.
    pub record: String,
    pub fields: Vec<Field>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    record: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    form: Head,
    #[serde(default, rename = "field")]
    fields: Vec<Field>,
}

/// The most fields a form may have.
pub const MAX_FIELDS: usize = 40;

/// Check a list of fields (keys unique, each field right).
pub fn check_fields(fields: &[Field]) -> Result<(), String> {
    if fields.len() > MAX_FIELDS {
        return Err(format!("more than {MAX_FIELDS} fields"));
    }
    for (i, f) in fields.iter().enumerate() {
        f.check()?;
        if fields[..i].iter().any(|g| g.key == f.key) {
            return Err(format!("field `{}` is there twice", f.key));
        }
    }
    Ok(())
}

/// Read a form file.
pub fn parse(id: &str, origin: Origin, text: &str) -> Result<Form, String> {
    if !super::valid_id(id) {
        return Err("the file's name is a-z, 0-9, - and _".into());
    }
    let f: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    if f.form.title.trim().is_empty() {
        return Err("the form needs a title".into());
    }
    check_fields(&f.fields)?;
    Ok(Form { id: id.into(), origin, title: f.form.title, summary: f.form.summary, record: f.form.record, fields: f.fields })
}

/// Every form: the built-in ones, Studio's, the mod's.
pub fn load(roots: &Roots) -> Loaded<Form> {
    super::load(roots, "forms", BUILTIN, |id, origin, _: &Path, text| parse(id, origin, text))
}

/// A problem with one field's value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub key: String,
    pub why: String,
}

/// The values of `fields`: what `given` says, else the field's default.
pub fn defaults(fields: &[Field]) -> BTreeMap<String, Value> {
    fields.iter().map(|f| (f.key.clone(), f.default_value())).collect()
}

/// The values of `fields` with `given` over the defaults, each checked; every problem, or the values.
pub fn resolve(fields: &[Field], given: &BTreeMap<String, Value>) -> Result<BTreeMap<String, Value>, Vec<Problem>> {
    let mut out = defaults(fields);
    let mut problems = Vec::new();
    for k in given.keys() {
        if !fields.iter().any(|f| &f.key == k) {
            problems.push(Problem { key: k.clone(), why: "no such field".into() });
        }
    }
    for f in fields {
        if let Some(v) = given.get(&f.key) {
            // A number given as text is read by the field's type (the command line gives everything as text).
            let v = match (v, f.ty) {
                (Value::String(s), Ty::Int | Ty::Float | Ty::Bool) => match f.parse(s) {
                    Ok(v) => v,
                    Err(why) => {
                        problems.push(Problem { key: f.key.clone(), why });
                        continue;
                    }
                },
                (Value::Number(n), Ty::Float) => json!(n.as_f64()),
                (v, _) => v.clone(),
            };
            out.insert(f.key.clone(), v);
        }
        if let Some(why) = f.problem(&out[&f.key]) {
            problems.push(Problem { key: f.key.clone(), why });
        }
    }
    if problems.is_empty() { Ok(out) } else { Err(problems) }
}

impl Form {
    /// The form as JSON (what `forms show` prints).
    pub fn json(&self) -> Value {
        json!({
            "form": self.id,
            "title": self.title,
            "summary": self.summary,
            "record": self.record,
            "origin": self.origin.word(),
            "fields": self.fields.iter().map(field_json).collect::<Vec<_>>(),
        })
    }
}

/// A field as JSON.
pub fn field_json(f: &Field) -> Value {
    let mut o = json!({
        "key": f.key,
        "label": f.title(),
        "type": f.ty.word(),
        "default": f.default_value(),
        "required": f.required,
    });
    if let Some(m) = f.min {
        o["min"] = json!(m);
    }
    if let Some(m) = f.max {
        o["max"] = json!(m);
    }
    if f.id {
        o["id"] = json!(true);
    }
    if !f.options.is_empty() {
        o["options"] = json!(f.options);
    }
    if !f.help.is_empty() {
        o["help"] = json!(f.help);
    }
    o
}

/// The text of a value as a field shows it.
pub fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "yes".into(),
        Value::Bool(false) => "no".into(),
        other => other.to_string(),
    }
}
