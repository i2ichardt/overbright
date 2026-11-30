//! The automation commands (docs/modding/studio-automation.md): `tools`, `forms`, `templates`, `rules` and
//! `script run`. What the window's Automation page lists and runs, by the same code: the files are read by
//! [`crate::automation`].

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::{Done, Env, FAILED, Mod, OK, USAGE, args, fail, make_step};
use crate::automation::forms::{self, Problem};
use crate::automation::tools::Output;
use crate::automation::{Roots, Unread, rules, script, templates, tools};
use crate::history::{History, disk};

fn roots(env: &Env, m: &Mod) -> Roots {
    Roots { mod_dir: Some(m.dir.clone()), studio: Some(env.studio.clone()) }
}

fn text(line: &args::Line, key: &str) -> String {
    line.args.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn unread_json(u: &[Unread]) -> Vec<Value> {
    u.iter().map(|u| json!({ "origin": u.origin.word(), "file": u.file, "why": u.why })).collect()
}

fn unread_text(u: &[Unread]) -> Vec<String> {
    u.iter().map(|u| format!("does not read ({}): {}: {}", u.origin.word(), u.file, u.why)).collect()
}

fn not_found(what: &str, id: &str, all: Vec<&str>) -> Done {
    let mut m = format!("no {what} `{id}`");
    if let Some(n) = crate::browse::did_you_mean(id, all.iter().copied()) {
        m.push_str(&format!(". Did you mean `{n}`?"));
    } else if !all.is_empty() {
        m.push_str(&format!(": use {}", all.join(", ")));
    }
    let mut d = fail(USAGE, m);
    d.doc["error"]["reason"] = json!(format!("no_{what}"));
    d
}

fn problems_done(what: &str, p: &[Problem]) -> Done {
    let msg = p.iter().map(|p| format!("{}: {}", p.key, p.why)).collect::<Vec<_>>().join("; ");
    let mut d = fail(USAGE, format!("{what}: {msg}"));
    d.doc["error"]["reason"] = json!("bad_values");
    d.doc["error"]["problems"] = json!(p);
    d
}

/// The `--values` object, as the values of a form's fields.
fn values_of(line: &args::Line) -> Result<BTreeMap<String, Value>, Done> {
    match line.args.get("values") {
        None | Some(Value::Null) => Ok(BTreeMap::new()),
        Some(Value::Object(o)) => Ok(o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()),
        Some(_) => Err(fail(USAGE, "--values: expected a JSON object by field key")),
    }
}

pub(super) fn run(name: &str, line: &args::Line, env: &Env, m: &Mod) -> Done {
    let roots = roots(env, m);
    match name {
        "tools.list" => {
            let l = tools::load(&roots);
            let mut text: Vec<String> = l
                .items
                .iter()
                .map(|t| {
                    format!(
                        "{:<16} {} ({}): reads {}; {}; runs {}",
                        t.id,
                        t.name,
                        t.origin.word(),
                        t.reads.join(", "),
                        if t.writes.is_empty() { "writes nothing".to_string() } else { format!("may change {}", t.writes.join(", ")) },
                        t.command_line()
                    )
                })
                .collect();
            if text.is_empty() {
                text.push(format!("No tools: put a file in {}/tools/ of the mod or of Studio's own folder", crate::automation::DIR));
            }
            text.extend(unread_text(&l.unread));
            Done { code: OK, text, doc: json!({ "tools": l.items.iter().map(tools::Tool::json).collect::<Vec<_>>(), "unread": unread_json(&l.unread) }) }
        }
        "tools.run" => run_tool(line, env, m, &roots),
        "forms.list" => {
            let l = forms::load(&roots);
            let mut text: Vec<String> = l
                .items
                .iter()
                .map(|f| format!("{:<16} {} ({}): {} fields{}", f.id, f.title, f.origin.word(), f.fields.len(), if f.record.is_empty() { String::new() } else { format!(", for {}", f.record) }))
                .collect();
            text.extend(unread_text(&l.unread));
            Done { code: OK, text, doc: json!({ "forms": l.items.iter().map(forms::Form::json).collect::<Vec<_>>(), "unread": unread_json(&l.unread) }) }
        }
        "forms.show" | "forms.check" => {
            let l = forms::load(&roots);
            let id = text(line, "form");
            let Some(f) = l.items.iter().find(|f| f.id == id) else {
                return not_found("form", &id, l.items.iter().map(|f| f.id.as_str()).collect());
            };
            if name == "forms.show" {
                let mut text = vec![format!("{} ({}): {}", f.title, f.origin.word(), f.summary)];
                for x in &f.fields {
                    text.push(format!("  {:<12} {:<7} default {}{}", x.key, x.ty.word(), forms::shown(&x.default_value()), if x.required { ", needed" } else { "" }));
                }
                return Done { code: OK, text, doc: f.json() };
            }
            let given = match values_of(line) {
                Ok(g) => g,
                Err(d) => return d,
            };
            match forms::resolve(&f.fields, &given) {
                Ok(v) => Done {
                    code: OK,
                    text: v.iter().map(|(k, v)| format!("  {k} = {}", forms::shown(v))).collect(),
                    doc: json!({ "form": f.id, "valid": true, "values": v }),
                },
                Err(p) => {
                    let mut d = problems_done(&f.title, &p);
                    d.doc["valid"] = json!(false);
                    d
                }
            }
        }
        "templates.list" => {
            let l = templates::load(&roots);
            let mut text: Vec<String> = l
                .items
                .iter()
                .map(|t| format!("{:<16} {} ({}): makes a {}; asks for {}", t.id, t.title, t.origin.word(), if t.kind.is_empty() { "thing" } else { &t.kind }, t.fields.iter().map(|f| f.key.as_str()).collect::<Vec<_>>().join(", ")))
                .collect();
            text.extend(unread_text(&l.unread));
            Done { code: OK, text, doc: json!({ "templates": l.items.iter().map(templates::Template::json).collect::<Vec<_>>(), "unread": unread_json(&l.unread) }) }
        }
        "templates.show" => {
            let l = templates::load(&roots);
            let id = text(line, "template");
            let Some(t) = l.items.iter().find(|t| t.id == id) else {
                return not_found("template", &id, l.items.iter().map(|t| t.id.as_str()).collect());
            };
            let mut text = vec![format!("{} ({}): {}", t.title, t.origin.word(), t.summary)];
            for x in &t.fields {
                text.push(format!("  {:<12} {:<7} default {}{}", x.key, x.ty.word(), forms::shown(&x.default_value()), if x.required { ", needed" } else { "" }));
            }
            text.push(format!("  makes {} edit(s) as one step", t.ops.len()));
            Done { code: OK, text, doc: t.json() }
        }
        _ => {
            // rules.list
            let l = rules::load(&roots);
            let mut text: Vec<String> = l
                .items
                .iter()
                .map(|r| {
                    let range = match (r.min, r.max) {
                        (Some(a), Some(b)) => format!("{a} to {b}"),
                        (Some(a), None) => format!("at least {a}"),
                        (None, Some(b)) => format!("at most {b}"),
                        (None, None) => String::new(),
                    };
                    format!("{}/{:<18} {} [{}] {}: {range} ({})", r.file, r.id, rules::level_word(r.level), r.measure.group, r.measure.name, r.title)
                })
                .collect();
            if text.is_empty() {
                text.push("No rules: put a file in studio/rules/ of the mod or of Studio's own folder".into());
            }
            text.extend(unread_text(&l.unread));
            text.push(format!("Measures: {}", rules::MEASURES.iter().map(|m| m.name).collect::<Vec<_>>().join(", ")));
            let measures: Vec<Value> = rules::MEASURES
                .iter()
                .map(|m| json!({ "measure": m.name, "group": m.group, "per": m.per, "unit": m.unit, "what": m.what }))
                .collect();
            Done {
                code: OK,
                text,
                doc: json!({ "rules": l.items.iter().map(rules::Rule::json).collect::<Vec<_>>(), "measures": measures, "unread": unread_json(&l.unread) }),
            }
        }
    }
}

/// `templates apply`: the request (a group of the template's edits with the values put in).
pub(super) fn template_request(line: &args::Line, env: &Env, m: &Mod) -> Result<Value, Done> {
    let l = templates::load(&roots(env, m));
    let id = text(line, "template");
    let Some(t) = l.items.iter().find(|t| t.id == id) else {
        return Err(not_found("template", &id, l.items.iter().map(|t| t.id.as_str()).collect()));
    };
    let given = values_of(line)?;
    templates::request(t, &given).map(|(_, op)| op).map_err(|p| problems_done(&t.title, &p))
}

fn run_tool(line: &args::Line, env: &Env, m: &Mod, roots: &Roots) -> Done {
    let l = tools::load(roots);
    let id = text(line, "tool");
    let Some(tool) = l.items.iter().find(|t| t.id == id) else {
        return not_found("tool", &id, l.items.iter().map(|t| t.id.as_str()).collect());
    };
    let mut h = match History::open(&m.dir, &m.edir, &crate::mod_docs(&m.dir), &env.author.borrow(), Arc::new(disk::Real)) {
        Ok(h) => h,
        Err(e) => return fail(FAILED, format!("{}: {e}", m.dir.display())),
    };
    let selection = line.args.get("selection").and_then(Value::as_str);
    let ran = match tools::run(tool, &m.dir, &|d| h.doc(d).map(str::to_string), selection) {
        Ok(r) => r,
        Err(e) => return fail(FAILED, e),
    };
    let mut text = vec![format!("Ran {}: {}", tool.name, tool.command_line())];
    if ran.timed_out {
        text.push(format!("It did not finish in {} s and was stopped; nothing was changed", tool.timeout));
    } else {
        text.push(format!("It ended with {}", ran.exit.map_or("no exit code".to_string(), |c| format!("exit code {c}"))));
    }
    text.extend(ran.stdout.lines().map(|l| format!("  {l}")));
    text.extend(ran.stderr.lines().map(|l| format!("  (error output) {l}")));
    for d in &ran.ignored {
        text.push(format!("It changed {d}, which it does not declare it writes: left as it was"));
    }
    let mut doc = json!({
        "tool": tool.id,
        "exit": ran.exit,
        "timed_out": ran.timed_out,
        "stdout": ran.stdout,
        "stderr": ran.stderr,
        "ignored": ran.ignored,
        "changed": ran.changed.keys().collect::<Vec<_>>(),
    });
    let ok = !ran.timed_out && ran.exit == Some(0);
    if !ok {
        let mut d = fail(FAILED, format!("{} did not finish well; nothing was changed", tool.name));
        d.text.splice(0..0, text);
        d.doc["tool"] = doc["tool"].take();
        d.doc["exit"] = doc["exit"].take();
        d.doc["timed_out"] = doc["timed_out"].take();
        d.doc["stdout"] = doc["stdout"].take();
        d.doc["stderr"] = doc["stderr"].take();
        return d;
    }
    if tool.output == Output::Show || ran.changed.is_empty() {
        doc["outcome"] = json!(if tool.output == Output::Show { "shown" } else { "unchanged" });
        if tool.output == Output::Step {
            text.push("It changed nothing".into());
        }
        return Done { code: OK, doc, text };
    }
    let docs: BTreeMap<String, Option<String>> = ran.changed.iter().map(|(k, v)| (k.clone(), Some(v.clone()))).collect();
    let summary: Vec<String> = ran.changed.keys().map(|k| format!("  changed {k}")).collect();
    let words = vec!["tools".to_string(), "run".into(), "--tool".into(), tool.id.clone()];
    let mut words = words;
    if let Some(s) = selection {
        words.push("--selection".into());
        words.push(s.into());
    }
    match make_step(line, env, m, &mut h, &tool.name, docs, doc, summary, &words) {
        Ok(mut d) | Err(mut d) => {
            let mut all = text;
            all.extend(std::mem::take(&mut d.text));
            d.text = all;
            d
        }
    }
}

/// `script run`: a pasted line, run on this mod as the one edit it is.
pub(super) fn script_run(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let given = text(line, "line");
    let words = match script::clean(&given) {
        Ok(w) => w,
        Err(e) => return fail(USAGE, format!("--line: {e}")),
    };
    let mut argv = words.clone();
    argv.push("--mod".into());
    argv.push(m.dir.to_string_lossy().into_owned());
    for k in ["game", "region", "wait"] {
        if let Some(v) = line.flag(k) {
            argv.push(format!("--{k}"));
            argv.push(v.to_string());
        }
    }
    for k in ["dry-run", "no-inbox"] {
        if line.switch(k) {
            argv.push(format!("--{k}"));
        }
    }
    let parsed = match args::parse(&argv) {
        Ok(p) => p,
        Err(e) => return fail(USAGE, format!("--line: {e}")),
    };
    let Some(cmd) = parsed.command else { return fail(USAGE, "--line: the line names no command") };
    if cmd.kind != crate::registry::CommandKind::Edit || cmd.name == "script.run" {
        let mut d = fail(USAGE, format!("--line: `{}` is not an edit: only an edit can be run from a pasted line", cmd.name.replace('.', " ")));
        d.doc["error"]["reason"] = json!("not_an_edit");
        return d;
    }
    // Only this mod's own files (the way an agent's tools are held to the open mod).
    for key in crate::mcp::tools::PATH_ARGS {
        if let Some(p) = parsed.args.get(*key).and_then(Value::as_str)
            && !crate::mcp::inside(&m.dir, p)
        {
            let mut d = fail(USAGE, format!("--line: --{key} `{p}` is outside this mod; a pasted line works only inside {}", m.dir.display()));
            d.doc["error"]["reason"] = json!("outside_the_mod");
            return d;
        }
    }
    let mut d = super::dispatch(&parsed, env);
    if let Value::Object(o) = &mut d.doc {
        let mut extra = Map::new();
        extra.insert("script".into(), json!(words));
        o.extend(extra);
    }
    d
}

/// The values of a race as a form's fields name them (the flags of `race set`).
pub const RACE_KEYS: &[&str] = &["name", "id", "track", "kind", "laps", "backward"];

fn race_values(r: &ob_map::tools::map::format::CustomRace) -> BTreeMap<String, Value> {
    let kind = serde_json::to_value(r.kind).unwrap_or_default();
    BTreeMap::from([
        ("name".to_string(), json!(r.name)),
        ("id".to_string(), json!(r.id)),
        ("track".to_string(), json!(r.track)),
        ("kind".to_string(), kind),
        ("laps".to_string(), json!(r.laps)),
        ("backward".to_string(), json!(r.backward)),
    ])
}

/// The current values of the race `id`, as the fields of a form for races hold them (the window's form editor starts
/// from these).
pub fn race_form_values(map: &ob_map::tools::map::format::MapMod, id: &str) -> Option<BTreeMap<String, Value>> {
    map.races.iter().find(|r| r.id == id).map(race_values)
}

/// `forms apply`: the edit that makes a record what a form's values say (nothing when they say what it is).
pub(super) fn form_request(
    line: &args::Line,
    env: &Env,
    m: &Mod,
    map: &ob_map::tools::map::format::MapMod,
) -> Result<Value, Done> {
    let l = forms::load(&roots(env, m));
    let id = text(line, "form");
    let Some(form) = l.items.iter().find(|f| f.id == id) else {
        return Err(not_found("form", &id, l.items.iter().map(|f| f.id.as_str()).collect()));
    };
    if form.record != "race" {
        let mut d = fail(USAGE, format!("form `{id}` is for {}: only a form for a race edits a record (a template may use any form)", if form.record.is_empty() { "no record" } else { &form.record }));
        d.doc["error"]["reason"] = json!("no_record_kind");
        return Err(d);
    }
    let rid = text(line, "record");
    let Some(current) = race_form_values(map, &rid) else {
        return Err(not_found("race", &rid, map.races.iter().map(|r| r.id.as_str()).collect()));
    };
    if let Some(f) = form.fields.iter().find(|f| !RACE_KEYS.contains(&f.key.as_str())) {
        let mut d = fail(USAGE, format!("field `{}` is not a value of a race: use {}", f.key, RACE_KEYS.join(", ")));
        d.doc["error"]["reason"] = json!("bad_field");
        return Err(d);
    }
    let mut values: BTreeMap<String, Value> =
        current.iter().filter(|(k, _)| form.fields.iter().any(|f| &f.key == *k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    values.extend(values_of(line)?);
    let resolved = forms::resolve(&form.fields, &values).map_err(|p| problems_done(&form.title, &p))?;
    let mut a: BTreeMap<String, Value> = BTreeMap::from([("race".to_string(), json!(rid))]);
    for f in &form.fields {
        if resolved.get(&f.key) != current.get(&f.key)
            && let Some(v) = resolved.get(&f.key)
        {
            a.insert(f.key.clone(), v.clone());
        }
    }
    if a.len() == 1 {
        return Err(Done {
            code: OK,
            doc: json!({ "outcome": "unchanged" }),
            text: vec![format!("Nothing to change: race {rid} already has these values")],
        });
    }
    super::ops::request("race.set", &a, map, std::path::Path::new("")).map_err(|e| fail(USAGE, e))
}
