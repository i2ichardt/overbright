//! What the window shows of an agent's session, kept in the open mod's editor folder: the journal of the calls
//! (`mcp-session.jsonl`, one JSON line each, written by the server), and the control file (`mcp-control.json`,
//! written by Studio's Agents page or `agents stop` / `agents mode`, read by the server before every call). Both
//! are local to the computer, like the rest of `.editor/`, and are never exported or committed.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Mode;

/// The journal's file name.
pub const JOURNAL: &str = "mcp-session.jsonl";
/// The control file's name.
pub const CONTROL: &str = "mcp-control.json";

/// One line of the journal.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub format: u32,
    /// `session` (an agent connected), `call` (a tool call) or `decision` (the user accepted or rejected a suggestion).
    pub kind: String,
    /// The connection the line belongs to.
    pub session: String,
    pub time_ms: u64,
    /// The agent's program as it named itself.
    #[serde(default)]
    pub agent: String,
    /// `call`: the tool, its arguments, whether it worked, its outcome word and what it said in a line.
    #[serde(default)]
    pub tool: String,
    #[serde(default)]
    pub arguments: Value,
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub result: String,
    /// The history step an edit made (`call` of an edit, or the `decision` that accepted a suggestion).
    #[serde(default)]
    pub step: Option<u64>,
    #[serde(default)]
    pub label: String,
    /// The suggestion a call made, or a decision is about.
    #[serde(default)]
    pub suggestion: String,
    /// `session`: the mode the server was started in.
    #[serde(default)]
    pub mode: String,
}

impl Entry {
    pub fn new(kind: &str, session: &str, agent: &str) -> Entry {
        Entry {
            format: 1,
            kind: kind.into(),
            session: session.into(),
            time_ms: now_ms(),
            agent: agent.into(),
            arguments: Value::Null,
            ..Entry::default()
        }
    }
}

/// Unix time in milliseconds.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Add a line to the journal of the mod whose editor folder is `edir`; a failure never undoes what was done.
pub fn append(edir: &Path, e: &Entry) {
    use std::io::Write;
    let path = edir.join(JOURNAL);
    let _ = std::fs::create_dir_all(edir);
    if let (Ok(line), Ok(mut f)) =
        (serde_json::to_string(e), std::fs::OpenOptions::new().create(true).append(true).open(&path))
    {
        let _ = writeln!(f, "{line}");
    }
}

/// Every line of the journal, oldest first (a line that does not read is skipped).
pub fn read(edir: &Path) -> Vec<Entry> {
    std::fs::read_to_string(edir.join(JOURNAL))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// What the journal says of the latest connection: its `session` line and its calls and decisions, oldest first,
/// and how many earlier connections there were.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Latest {
    pub session: Option<Entry>,
    pub lines: Vec<Entry>,
    pub earlier: usize,
}

/// The latest connection of the journal `all`.
pub fn latest(all: &[Entry]) -> Latest {
    let sessions: Vec<&Entry> = all.iter().filter(|e| e.kind == "session").collect();
    let Some(last) = sessions.last() else {
        // Decisions made with no connection of this journal (an accepted suggestion after the journal was cleared).
        return Latest { session: None, lines: all.to_vec(), earlier: 0 };
    };
    // A decision belongs to the connection that made the suggestion, but the user makes it later: it is shown with
    // the latest connection too.
    let lines = all.iter().filter(|e| e.kind != "session" && (e.session == last.session || e.kind == "decision")).cloned().collect();
    Latest { session: Some((*last).clone()), lines, earlier: sessions.len() - 1 }
}

/// What the user lets agents do right now, over what the server was started with (it can only lower it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Control {
    #[serde(default)]
    pub format: u32,
    /// Every tool call is refused until the user lets agents work again.
    #[serde(default)]
    pub stopped: bool,
    /// The most the server may do: `read-only`, `suggest` or `write` (absent: what it was started with).
    #[serde(default)]
    pub mode: Option<String>,
}

impl Control {
    pub fn mode(&self) -> Option<Mode> {
        self.mode.as_deref().and_then(Mode::from_word)
    }
}

/// The control file of `edir`; missing or unreadable is "no limits".
pub fn read_control(edir: &Path) -> Control {
    std::fs::read_to_string(edir.join(CONTROL)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Write the control file (atomically).
pub fn write_control(edir: &Path, c: &Control) -> Result<(), String> {
    let c = Control { format: 1, ..c.clone() };
    let text = serde_json::to_string_pretty(&c).map_err(|e| e.to_string())? + "\n";
    let path: PathBuf = edir.join(CONTROL);
    ob_core::platform::fs::write_atomic(&path, text.as_bytes(), false).map_err(|e| format!("{}: {e}", path.display()))
}
