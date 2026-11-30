//! Suggestions: the edits an agent made while the server was started with `--suggest`. The edit is checked as a
//! dry run, then kept as a file in the mod's `.editor/suggestions/` instead of being made; Studio's Agents page
//! (and `suggestions accept` / `suggestions reject`) lists them, and accepting one runs the very same tool call as
//! one undo step of the mod's history, authored by the agent. A suggestion the mod has since moved away from is
//! refused when accepted, with the reason, and stays listed until it is rejected.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::cli::{self, Env};

use super::session::{self, Entry};

/// The folder of the suggestions, inside the mod's editor folder.
pub const DIR: &str = "suggestions";

/// One suggested edit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub format: u32,
    pub id: String,
    pub session: String,
    pub time_ms: u64,
    /// The agent's program.
    pub agent: String,
    /// The author its step carries once accepted.
    pub author: String,
    pub tool: String,
    pub arguments: Value,
    /// The step's name, as Edit > Undo shows it.
    pub label: String,
    /// What the edit changes: the command's diff items.
    pub items: Vec<Value>,
    /// `pending`, `accepted`, `rejected` or `failed` (accepting was refused: `why` says why).
    pub status: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub step: Option<u64>,
}

impl Suggestion {
    pub fn pending(&self) -> bool {
        self.status == "pending" || self.status == "failed"
    }
}

fn dir(edir: &Path) -> PathBuf {
    edir.join(DIR)
}

fn file(edir: &Path, id: &str) -> PathBuf {
    dir(edir).join(format!("{id}.json"))
}

fn save(edir: &Path, s: &Suggestion) -> Result<(), String> {
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())? + "\n";
    ob_core::platform::fs::write_atomic(&file(edir, &s.id), text.as_bytes(), false).map_err(|e| e.to_string())
}

/// A new id: the time and a counter, so two in one millisecond differ and the list sorts by it.
fn new_id(edir: &Path) -> String {
    let now = session::now_ms();
    let taken = std::fs::read_dir(dir(edir)).map_or(0, |d| d.count());
    format!("{now:013}-{taken}")
}

/// Keep an edit as a suggestion: `doc` is the command's dry-run document.
pub fn make(edir: &Path, session: &str, agent: &str, author: &str, tool: &str, args: &Value, doc: &Value) -> Result<Suggestion, String> {
    let s = Suggestion {
        format: 1,
        id: new_id(edir),
        session: session.into(),
        time_ms: session::now_ms(),
        agent: agent.into(),
        author: author.into(),
        tool: tool.into(),
        arguments: args.clone(),
        label: doc["label"].as_str().unwrap_or(tool).into(),
        items: doc["diff"]["items"].as_array().cloned().unwrap_or_default(),
        status: "pending".into(),
        ..Suggestion::default()
    };
    save(edir, &s)?;
    Ok(s)
}

/// Every suggestion, oldest first.
pub fn list(edir: &Path) -> Vec<Suggestion> {
    let mut v: Vec<Suggestion> = std::fs::read_dir(dir(edir))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect();
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}

/// The suggestion with this id (a unique start of it is enough).
pub fn find(edir: &Path, id: &str) -> Result<Suggestion, String> {
    let all = list(edir);
    let hits: Vec<&Suggestion> = all.iter().filter(|s| s.id == id || (!id.is_empty() && s.id.starts_with(id))).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!("no suggestion {id}")),
        _ => Err(format!("{id} fits more than one suggestion; give more of it")),
    }
}

fn decision(edir: &Path, s: &Suggestion, what: &str, step: Option<u64>) {
    let mut e = Entry::new("decision", &s.session, &s.agent);
    e.tool = s.tool.clone();
    e.outcome = what.into();
    e.suggestion = s.id.clone();
    e.label = s.label.clone();
    e.step = step;
    e.ok = what != "failed";
    session::append(edir, &e);
}

/// Take the suggestion back out of the list without making it.
pub fn reject(edir: &Path, id: &str) -> Result<Suggestion, String> {
    let mut s = find(edir, id)?;
    if !s.pending() {
        return Err(format!("suggestion {} is already {}", s.id, s.status));
    }
    s.status = "rejected".into();
    s.why.clear();
    save(edir, &s)?;
    decision(edir, &s, "rejected", None);
    Ok(s)
}

/// Make the suggestion: the same tool call, now for real, as one undo step. `env.author` is set to the agent's.
/// The command's document (`ok`, `step`, `error`) is returned with the suggestion as it now stands.
pub fn accept(env: &Env, mod_dir: &Path, id: &str) -> Result<(Suggestion, Value), String> {
    let edir = mod_dir.join(ob_map::tools::map::store::EDITOR_DIR);
    let mut s = find(&edir, id)?;
    if !s.pending() {
        return Err(format!("suggestion {} is already {}", s.id, s.status));
    }
    let cmd = super::tools::command_of_tool(&s.tool).ok_or_else(|| format!("no tool {}", s.tool))?;
    let obj = s.arguments.as_object().cloned().unwrap_or_default();
    let mut argv = super::argv_for(cmd, &obj, mod_dir);
    argv.retain(|a| a != "--dry-run");
    let before = std::mem::replace(&mut *env.author.borrow_mut(), s.author.clone());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    cli::run(&argv, env, &mut out, &mut err);
    *env.author.borrow_mut() = before;
    let doc: Value = serde_json::from_slice(&out).unwrap_or_else(|_| json!({ "ok": false, "error": { "message": String::from_utf8_lossy(&err) } }));
    if doc["ok"] == true {
        s.status = "accepted".into();
        s.step = doc["step"].as_u64();
        s.why.clear();
        decision(&edir, &s, "accepted", s.step);
    } else {
        s.status = "failed".into();
        s.why = doc["error"]["message"].as_str().unwrap_or("the edit was refused").to_string();
        decision(&edir, &s, "failed", None);
    }
    save(&edir, &s)?;
    Ok((s, doc))
}
