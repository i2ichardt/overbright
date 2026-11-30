//! Templates: a new race, prop or record made from a file (`studio/templates/<id>.toml`), as one history step. A
//! template asks for values (its own fields, and the fields of a form it names), puts them into its edits, and
//! applies the edits as a group, so the result is one undo step like any edit.
//!
//! ```toml
//! [template]
//! title = "Sprint race"
//! kind = "race"                  # what it makes: race, prop or record (a word to list it under)
//! label = "New sprint {name}"    # the step's name
//! form = "race"                  # a form whose fields it asks for (the fields below come after them)
//!
//! [[field]]
//! key = "lap_note"
//! type = "text"
//!
//! [[op]]                         # the edits, as `ops apply` reads them
//! op = "new_race"
//! track = "{track}"              # a value alone in a text keeps its type; inside a text it is written out
//! kind = "sprint"
//! id = "{id}"
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::{Value, json};

use super::forms::{self, Field, Form, Problem};
use super::{Loaded, Origin, Roots, Unread};

/// The templates Studio has itself.
pub const BUILTIN: &[(&str, &str)] = &[
    ("sprint", include_str!("builtin/templates/sprint.toml")),
    ("circuit", include_str!("builtin/templates/circuit.toml")),
];

/// The most edits one template may make.
pub const MAX_OPS: usize = 200;

/// A template.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub id: String,
    pub origin: Origin,
    pub title: String,
    pub summary: String,
    pub kind: String,
    pub label: String,
    /// The form it names, if any.
    pub form: Option<String>,
    /// Every field it asks for: the form's, then its own.
    pub fields: Vec<Field>,
    /// The edits, with the values still to be put in.
    pub ops: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    form: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    template: Head,
    #[serde(default, rename = "field")]
    fields: Vec<Field>,
    #[serde(default, rename = "op")]
    ops: Vec<toml::Table>,
}

fn keys_in(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else { break };
        out.push(&rest[i + 1..i + j]);
        rest = &rest[i + j + 1..];
    }
    out
}

fn walk_strings(v: &Value, f: &mut dyn FnMut(&str)) {
    match v {
        Value::String(s) => f(s),
        Value::Array(a) => a.iter().for_each(|x| walk_strings(x, f)),
        Value::Object(o) => o.values().for_each(|x| walk_strings(x, f)),
        _ => {}
    }
}

/// `v` with each `{key}` put in from `values`: a text that is only `{key}` becomes the value itself.
pub fn expand(v: &Value, values: &BTreeMap<String, Value>) -> Value {
    match v {
        Value::String(s) => {
            if let Some(k) = s.strip_prefix('{').and_then(|r| r.strip_suffix('}'))
                && !k.contains(['{', '}'])
                && let Some(x) = values.get(k)
            {
                return x.clone();
            }
            let mut out = s.clone();
            for k in keys_in(s) {
                if let Some(x) = values.get(k) {
                    out = out.replace(&format!("{{{k}}}"), &forms::shown(x));
                }
            }
            Value::String(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| expand(x, values)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), expand(x, values))).collect()),
        other => other.clone(),
    }
}

/// Read a template file; `form_of` finds the form it names.
pub fn parse(id: &str, origin: Origin, text: &str, form_of: &dyn Fn(&str) -> Option<Form>) -> Result<Template, String> {
    if !super::valid_id(id) {
        return Err("the file's name is a-z, 0-9, - and _".into());
    }
    let f: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    let h = f.template;
    if h.title.trim().is_empty() {
        return Err("the template needs a title".into());
    }
    if f.ops.is_empty() {
        return Err("a template needs at least one `[[op]]`".into());
    }
    if f.ops.len() > MAX_OPS {
        return Err(format!("more than {MAX_OPS} edits"));
    }
    let mut fields: Vec<Field> = Vec::new();
    if let Some(form_id) = &h.form {
        let form = form_of(form_id).ok_or_else(|| format!("the form `{form_id}` is not there"))?;
        fields.extend(form.fields);
    }
    fields.extend(f.fields);
    forms::check_fields(&fields)?;
    let ops: Vec<Value> = f
        .ops
        .iter()
        .map(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let label = if h.label.trim().is_empty() { h.title.clone() } else { h.label.clone() };
    // Every `{key}` names a field.
    let mut unknown = Vec::new();
    let mut check = |s: &str| {
        for k in keys_in(s) {
            if !fields.iter().any(|f| f.key == k) && !unknown.contains(&k.to_string()) {
                unknown.push(k.to_string());
            }
        }
    };
    check(&label);
    ops.iter().for_each(|o| walk_strings(o, &mut check));
    if !unknown.is_empty() {
        return Err(format!("`{{{}}}` is not a field", unknown.join("}`, `{")));
    }
    // With the defaults put in, every edit is one Studio knows.
    let t = Template { id: id.into(), origin, title: h.title, summary: h.summary, kind: h.kind, label, form: h.form, fields, ops };
    for (i, o) in t.ops.iter().enumerate() {
        crate::cli::ops::read(&expand(o, &forms::defaults(&t.fields))).map_err(|e| format!("edit {}: {e}", i + 1))?;
    }
    Ok(t)
}

/// Every template, with the forms they name read first.
pub fn load(roots: &Roots) -> Loaded<Template> {
    let forms = forms::load(roots);
    let form_of = |id: &str| forms.items.iter().find(|f| f.id == id).cloned();
    let mut out = super::load(roots, "templates", BUILTIN, |id, origin, _: &Path, text| parse(id, origin, text, &form_of));
    let known = out.unread.clone();
    out.unread.extend(forms.unread.into_iter().filter(|u: &Unread| !known.contains(u)));
    out
}

/// What a template makes of the given values: the step's name and the group edit that makes it, or every problem
/// with the values.
pub fn request(t: &Template, given: &BTreeMap<String, Value>) -> Result<(String, Value), Vec<Problem>> {
    let values = forms::resolve(&t.fields, given)?;
    let label = match expand(&Value::String(t.label.clone()), &values) {
        Value::String(s) => s,
        _ => t.label.clone(),
    };
    let ops: Vec<Value> = t.ops.iter().map(|o| expand(o, &values)).collect();
    Ok((label.clone(), json!({ "op": "group", "label": label, "ops": ops })))
}

impl Template {
    /// The template as JSON (what `templates show` prints).
    pub fn json(&self) -> Value {
        json!({
            "template": self.id,
            "title": self.title,
            "summary": self.summary,
            "kind": self.kind,
            "origin": self.origin.word(),
            "form": self.form,
            "fields": self.fields.iter().map(forms::field_json).collect::<Vec<_>>(),
            "edits": self.ops.len(),
        })
    }
}
