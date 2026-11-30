//! The version-control commands that do more than write two files (docs/modding/studio-cli.md, "Version control"):
//! git's merge driver, the conflicts it leaves, and deciding one; and the extensions' commands (install dialog's
//! list, install, on, off, remove).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};

use super::{Done, Env, FAILED, Mod, OK, TIMED_OUT, USAGE, args, fail};
use crate::extensions;
use crate::history::{History, Outcome, disk, inbox};
use crate::vcs_merge::{self, Conflict};

fn arg(line: &args::Line, k: &str) -> String {
    line.args.get(k).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// `vcs merge-driver %O %A %B %P`: git's merge of one file.
pub(super) fn merge_driver(line: &args::Line) -> Done {
    let [base, ours, theirs, rel] = line.rest.as_slice() else {
        return fail(USAGE, "vcs merge-driver is run by git: it takes the base, ours and theirs files and the file's path");
    };
    let cwd = std::env::current_dir().unwrap_or_default();
    match vcs_merge::drive(Path::new(base), Path::new(ours), Path::new(theirs), rel, &cwd) {
        Err(e) => fail(FAILED, e),
        Ok(d) if d.conflicts.is_empty() => Done { code: OK, doc: json!({ "document": d.doc, "conflicts": 0 }), text: vec![] },
        Ok(d) => {
            let names: Vec<String> = d.conflicts.iter().map(Conflict::name).collect();
            Done {
                code: FAILED,
                doc: json!({ "document": d.doc, "conflicts": names }),
                text: names
                    .iter()
                    .map(|n| format!("conflict: {n} (kept ours in the file; decide it in Studio's Conflicts view or with `vcs resolve`)"))
                    .collect(),
            }
        }
    }
}

fn entry(c: &Conflict) -> Value {
    json!({ "doc": c.doc, "item": c.item, "field": c.field, "base": c.base, "ours": c.ours, "theirs": c.theirs })
}

fn short(v: &Option<String>) -> String {
    v.as_deref().map_or("(not there)".into(), |t| if t.chars().count() > 60 { format!("{}...", t.chars().take(57).collect::<String>()) } else { t.to_string() })
}

/// `vcs conflicts`: the entries a merge left.
pub(super) fn conflicts(m: &Mod) -> Done {
    let list = vcs_merge::read(&m.edir);
    let mut text: Vec<String> = Vec::new();
    if list.is_empty() {
        text.push("No conflicts".into());
    }
    for c in &list {
        text.push(c.name());
        text.push(format!("  base:   {}", short(&c.base)));
        text.push(format!("  ours:   {}", short(&c.ours)));
        text.push(format!("  theirs: {}", short(&c.theirs)));
    }
    Done { code: OK, doc: json!({ "conflicts": list.iter().map(entry).collect::<Vec<_>>() }), text }
}

/// `vcs resolve`: decide one conflict as one step of the history.
pub(super) fn resolve(line: &args::Line, env: &Env, m: &Mod) -> Done {
    match try_resolve(line, env, m) {
        Ok(d) | Err(d) => d,
    }
}

fn try_resolve(line: &args::Line, env: &Env, m: &Mod) -> Result<Done, Done> {
    let (docname, item, field, pick) = (arg(line, "doc"), arg(line, "item"), arg(line, "field"), arg(line, "pick"));
    let list = vcs_merge::read(&m.edir);
    let c = list
        .iter()
        .find(|c| c.doc == docname && c.item == item && c.field == field)
        .ok_or_else(|| fail(FAILED, format!("no conflict {docname}#{item}{} (see `vcs conflicts`)", if field.is_empty() { String::new() } else { format!(".{field}") })))?
        .clone();
    let value: Option<String> = match pick.as_str() {
        "ours" => c.ours.clone(),
        "theirs" => c.theirs.clone(),
        "value" => {
            let v = arg(line, "value");
            serde_json::from_str::<Value>(&v).map_err(|e| fail(USAGE, format!("--value is not JSON: {e}")))?;
            Some(v)
        }
        other => return Err(fail(USAGE, format!("--pick: expected ours, theirs or value, got `{other}`"))),
    };
    let wait = std::time::Duration::from_secs_f64(line.flag("wait").and_then(|t| t.parse().ok()).unwrap_or(super::WAIT.as_secs_f64()));
    let label = format!("Merge: {} for {}", if pick == "value" { "your value" } else { &pick }, c.name());
    let mut h = History::open(&m.dir, &m.edir, crate::MOD_DOCS, &env.author.borrow(), Arc::new(disk::Real))
        .map_err(|e| fail(FAILED, format!("{}: {e}", m.dir.display())))?;
    let current = h.doc(&docname).unwrap_or_default().to_string();
    let text = vcs_merge::apply(&docname, &current, &c, value.as_deref()).map_err(|e| fail(FAILED, e))?;
    let docs = BTreeMap::from([(docname.clone(), Some(text))]);
    // A step is made even when the file already holds the value (keeping ours): the decision is in the history.
    let request = format!("conflict-{}", inbox::new_id());
    let (seq, via) = if h.writable() {
        let seq = match h.transact(&env.author.borrow(), &label, None, &docs, Some(request)) {
            Ok(Outcome::Made(s)) => s,
            Ok(Outcome::Unchanged) => h.seq(),
            Ok(Outcome::Refused(why)) => return Err(fail(FAILED, format!("refused: {why}"))),
            Ok(o) => return Err(fail(FAILED, format!("not made: {o:?}"))),
            Err(e) => return Err(fail(FAILED, e.to_string())),
        };
        h.save().map_err(|e| fail(FAILED, format!("not saved: {e}")))?;
        (seq, "file")
    } else {
        let req = inbox::Request { id: inbox::new_id(), author: env.author.borrow().clone(), label: label.clone(), base: None, docs };
        if line.switch("no-inbox") {
            return Err(fail(super::BUSY, "another program has the mod open; nothing was changed"));
        }
        inbox::submit(&m.edir, &req).map_err(|e| fail(FAILED, format!("the request was not sent: {e}")))?;
        let start = Instant::now();
        let reply = loop {
            if let Some(r) = inbox::reply(&m.edir, &req.id) {
                inbox::forget(&m.edir, &req.id);
                break r;
            }
            if start.elapsed() >= wait {
                return Err(fail(TIMED_OUT, "the program that has the mod open did not answer in time"));
            }
            std::thread::sleep(env.poll);
        };
        match reply {
            inbox::Reply::Ok { seq } => (seq, "inbox"),
            inbox::Reply::Conflict { items } => return Err(fail(FAILED, format!("changed meanwhile: {}", items.join(", ")))),
            inbox::Reply::Refused { reason } => return Err(fail(FAILED, format!("refused: {reason}"))),
        }
    };
    vcs_merge::forget(&m.edir, &c).map_err(|e| fail(FAILED, e))?;
    Ok(Done {
        code: OK,
        doc: json!({ "label": label, "step": seq, "via": via, "left": vcs_merge::read(&m.edir).len() }),
        text: vec![format!("Made step {seq}: {label}")],
    })
}

// ---- extensions ----------------------------------------------------------------------------------------------------

fn root_of(line: &args::Line) -> PathBuf {
    line.args.get("folder").and_then(Value::as_str).filter(|f| !f.is_empty()).map_or_else(extensions::default_root, PathBuf::from)
}

fn plan_doc(p: &extensions::Plan) -> Value {
    let m = &p.manifest;
    let a = m.access();
    let words = |l: &[extensions::Scope]| l.iter().map(|s| s.word()).collect::<Vec<_>>();
    json!({
        "name": m.name, "title": m.title, "version": m.version, "author": m.author, "description": m.description,
        "replaces": p.replaces, "files": p.files.len(), "bytes": p.bytes,
        "adds": m.items.iter().map(|i| json!({
            "kind": i.kind.table(), "name": i.name, "summary": i.summary, "file": i.file, "command": i.command,
            "read": words(&i.access.read), "write": words(&i.access.write),
        })).collect::<Vec<_>>(),
        "may_read": words(&a.read), "may_write": words(&a.write),
    })
}

/// The `ext` commands.
pub(super) fn ext(name: &str, line: &args::Line) -> Done {
    let root = root_of(line);
    let who = arg(line, "name");
    let from = arg(line, "from");
    match name {
        "ext.show" | "ext.install" => {
            let installed;
            let plan = if name == "ext.show" && from.is_empty() {
                if who.is_empty() {
                    return fail(USAGE, "`ext show` needs --from (a folder or .zip) or --name (an installed one)");
                }
                installed = extensions::list(&root).into_iter().find(|i| i.name == who);
                match installed {
                    Some(i) => extensions::plan(&root, &i.dir),
                    None => Err(format!("no extension `{who}` is installed")),
                }
            } else {
                extensions::plan(&root, Path::new(&from))
            };
            let p = match plan {
                Ok(p) => p,
                Err(e) => return fail(FAILED, e),
            };
            let mut text = p.lines();
            let mut doc = json!({ "extension": plan_doc(&p), "installed": false });
            if name == "ext.install" {
                if !line.switch("yes") && !line.args.get("yes").is_some_and(|v| v == &Value::Bool(true)) {
                    text.push("Nothing was installed. Give --yes to install it.".into());
                    doc["outcome"] = json!("shown");
                    return Done { code: OK, doc, text };
                }
                return match extensions::install(&root, &p) {
                    Ok(i) => {
                        doc["installed"] = json!(true);
                        doc["outcome"] = json!("installed");
                        Done { code: OK, doc, text: vec![format!("Installed {} {} (on)", i.name, p.manifest.version)] }
                    }
                    Err(e) => fail(FAILED, e),
                };
            }
            Done { code: OK, doc, text }
        }
        "ext.list" => {
            let list = extensions::list(&root);
            let mut text = Vec::new();
            if list.is_empty() {
                text.push("No extensions installed".into());
            }
            let docs: Vec<Value> = list
                .iter()
                .map(|i| match &i.manifest {
                    Ok(m) => {
                        text.push(format!("{} {} - {} - {}", i.name, m.version, extensions::Plan::adds(m), if i.enabled { "on" } else { "off" }));
                        json!({ "name": i.name, "version": m.version, "title": m.title, "enabled": i.enabled, "adds": extensions::Plan::adds(m) })
                    }
                    Err(e) => {
                        text.push(format!("{} - does not read: {e}", i.name));
                        json!({ "name": i.name, "enabled": i.enabled, "error": e })
                    }
                })
                .collect();
            Done { code: OK, doc: json!({ "extensions": docs }), text }
        }
        "ext.on" | "ext.off" => {
            let on = name == "ext.on";
            match extensions::set_enabled(&root, &who, on) {
                Ok(()) => Done { code: OK, doc: json!({ "name": who, "enabled": on }), text: vec![format!("{who} is {}", if on { "on" } else { "off" })] },
                Err(e) => fail(FAILED, e),
            }
        }
        _ => {
            if !line.switch("yes") && !line.args.get("yes").is_some_and(|v| v == &Value::Bool(true)) {
                return fail(USAGE, format!("`ext remove` deletes {who}'s files: give --yes"));
            }
            match extensions::remove(&root, &who) {
                Ok(()) => Done { code: OK, doc: json!({ "name": who, "removed": true }), text: vec![format!("Removed {who}")] },
                Err(e) => fail(FAILED, e),
            }
        }
    }
}
