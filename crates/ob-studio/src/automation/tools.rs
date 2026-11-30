//! External tools (`studio/tools/<id>.toml`): a program Studio runs on a file of the mod, or on a selection, with
//! its output shown or taken back as one history step. A tool runs only when the user starts it (from the window or
//! with `tools run`); it is never an agent's tool.
//!
//! ```toml
//! [tool]
//! name = "Round positions"
//! summary = "Rounds every position in the map to a decimetre."
//! command = ["python3", "round.py", "{file}"]   # one program and its words; never run through a shell
//! on = "file"                                   # file, or selection (then `{selection}` is in the command)
//! file = "map.obmap"                            # the document `{file}` is (default map.obmap)
//! reads = ["map.obmap"]                         # the documents it may read: copies are put in a scratch folder
//! writes = ["map.obmap"]                        # the documents it may change: only these are taken back
//! output = "step"                               # step: the changed copies become one history step; show: its output is shown
//! timeout = 30                                  # seconds (1 to 600)
//! ```
//!
//! What Studio keeps from a tool: it gets copies of the documents it reads in a scratch folder, an empty environment
//! apart from `PATH`, a time limit and a cap on its output; only the documents it declares it writes are taken back,
//! and they go through the history's checks like any edit. It is not a sandbox: the program runs as you, so run only
//! the tools of mods you trust. The window shows what each may read and write before it runs.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use super::{Loaded, Origin, Roots};

/// What a tool works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    File,
    Selection,
}

/// What becomes of a tool's output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// Its output is shown; nothing changes.
    Show,
    /// The documents it changed (of those it declares) become one history step.
    Step,
}

/// A tool.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub id: String,
    pub origin: Origin,
    /// The folder of its file: the program runs there, and a relative program name is looked for there first.
    pub dir: PathBuf,
    pub name: String,
    pub summary: String,
    pub command: Vec<String>,
    pub on: On,
    pub file: String,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub output: Output,
    pub timeout: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    name: String,
    #[serde(default)]
    summary: String,
    command: Vec<String>,
    #[serde(default)]
    on: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    reads: Vec<String>,
    #[serde(default)]
    writes: Vec<String>,
    #[serde(default)]
    output: Option<String>,
    #[serde(default)]
    timeout: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    tool: Head,
}

/// The longest a tool may be given to run (seconds).
pub const MAX_TIMEOUT: u64 = 600;
/// How much of a tool's output is kept (bytes, each of its two outputs).
pub const OUTPUT_CAP: usize = 1 << 20;

/// Read a tool file found in `dir`.
pub fn parse(id: &str, origin: Origin, dir: &Path, text: &str) -> Result<Tool, String> {
    if !super::valid_id(id) {
        return Err("the file's name is a-z, 0-9, - and _".into());
    }
    let f: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    let h = f.tool;
    if h.name.trim().is_empty() {
        return Err("the tool needs a name".into());
    }
    if h.command.is_empty() || h.command[0].trim().is_empty() {
        return Err("`command` is the program and its words, as a list".into());
    }
    let on = match h.on.as_deref() {
        None | Some("file") => On::File,
        Some("selection") => On::Selection,
        Some(o) => return Err(format!("`on` is file or selection, not `{o}`")),
    };
    let output = match h.output.as_deref() {
        None | Some("show") => Output::Show,
        Some("step") => Output::Step,
        Some(o) => return Err(format!("`output` is show or step, not `{o}`")),
    };
    let file = h.file.unwrap_or_else(|| ob_map::tools::map::store::FILE.to_string());
    for d in std::iter::once(&file).chain(&h.reads).chain(&h.writes) {
        if !crate::MOD_DOCS.contains(&d.as_str()) {
            return Err(format!("`{d}` is not a document of a mod ({})", crate::MOD_DOCS.join(", ")));
        }
    }
    let mut reads = h.reads;
    if reads.is_empty() {
        reads.push(file.clone());
    }
    if !reads.contains(&file) {
        return Err(format!("`file` ({file}) has to be one of `reads`"));
    }
    if let Some(w) = h.writes.iter().find(|w| !reads.contains(w)) {
        return Err(format!("it writes `{w}` without reading it: `writes` are among `reads`"));
    }
    match output {
        Output::Step if h.writes.is_empty() => return Err("`output = \"step\"` needs `writes`".into()),
        Output::Show if !h.writes.is_empty() => return Err("a tool that only shows its output writes nothing: use `output = \"step\"`".into()),
        _ => {}
    }
    let mut seen_selection = false;
    for w in &h.command {
        let mut rest = w.as_str();
        while let Some(i) = rest.find('{') {
            let Some(j) = rest[i..].find('}') else { return Err(format!("`{w}`: a `{{` is not closed")) };
            match &rest[i + 1..i + j] {
                "file" => {}
                "selection" => seen_selection = true,
                other => return Err(format!("`{{{other}}}` is not known: use {{file}} or {{selection}}")),
            }
            rest = &rest[i + j + 1..];
        }
    }
    if on == On::Selection && !seen_selection {
        return Err("a tool on a selection puts `{selection}` in its command".into());
    }
    if on == On::File && seen_selection {
        return Err("`{selection}` is for a tool with `on = \"selection\"`".into());
    }
    let timeout = h.timeout.unwrap_or(30);
    if !(1..=MAX_TIMEOUT).contains(&timeout) {
        return Err(format!("`timeout` is 1 to {MAX_TIMEOUT} seconds"));
    }
    Ok(Tool {
        id: id.into(),
        origin,
        dir: dir.to_path_buf(),
        name: h.name,
        summary: h.summary,
        command: h.command,
        on,
        file,
        reads,
        writes: h.writes,
        output,
        timeout,
    })
}

/// Every tool: Studio's own folder's and the mod's (none is built in).
pub fn load(roots: &Roots) -> Loaded<Tool> {
    super::load(roots, "tools", &[], parse)
}

/// What a tool may read, change and run, in words a person reads before starting it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub runs: String,
    pub step: bool,
}

impl Tool {
    /// The command line, as one text.
    pub fn command_line(&self) -> String {
        self.command.iter().map(|w| if w.contains(' ') { format!("\"{w}\"") } else { w.clone() }).collect::<Vec<_>>().join(" ")
    }

    pub fn access(&self) -> Access {
        Access { reads: self.reads.clone(), writes: self.writes.clone(), runs: self.command_line(), step: self.output == Output::Step }
    }

    pub fn json(&self) -> Value {
        json!({
            "tool": self.id,
            "name": self.name,
            "summary": self.summary,
            "origin": self.origin.word(),
            "on": if self.on == On::File { "file" } else { "selection" },
            "file": self.file,
            "command": self.command,
            "reads": self.reads,
            "writes": self.writes,
            "output": if self.output == Output::Step { "step" } else { "show" },
            "timeout": self.timeout,
        })
    }
}

/// What a run came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    /// How it ended: its exit code (None: it was stopped or has none).
    pub exit: Option<i32>,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    /// The documents it declares it writes that it changed, as they are now.
    pub changed: BTreeMap<String, String>,
    /// Documents it changed without declaring them (left out).
    pub ignored: Vec<String>,
}

fn drain(mut r: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buf = [0u8; 8192];
        while let Ok(n) = r.read(&mut buf) {
            if n == 0 {
                break;
            }
            let room = OUTPUT_CAP.saturating_sub(kept.len());
            kept.extend_from_slice(&buf[..n.min(room)]);
        }
        String::from_utf8_lossy(&kept).into_owned()
    })
}

/// Run `tool` on the mod in `mod_dir`, whose documents `doc` reads (the history's state, not the disk). The caller
/// has asked the user.
pub fn run(tool: &Tool, mod_dir: &Path, doc: &dyn Fn(&str) -> Option<String>, selection: Option<&str>) -> Result<Ran, String> {
    if tool.on == On::Selection && selection.is_none_or(|s| s.trim().is_empty()) {
        return Err(format!("`{}` works on a selection: give --selection", tool.id));
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let scratch = mod_dir.join(ob_map::tools::map::store::EDITOR_DIR).join("tools").join(format!("{}-{stamp}", tool.id));
    std::fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let result = run_in(tool, &scratch, doc, selection);
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

fn run_in(tool: &Tool, scratch: &Path, doc: &dyn Fn(&str) -> Option<String>, selection: Option<&str>) -> Result<Ran, String> {
    let mut before: BTreeMap<&str, String> = BTreeMap::new();
    for d in &tool.reads {
        let text = doc(d).unwrap_or_default();
        let path = scratch.join(d);
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
        before.insert(d, text);
    }
    let put = |w: &str| {
        w.replace("{file}", &scratch.join(&tool.file).to_string_lossy())
            .replace("{selection}", selection.unwrap_or_default())
    };
    let program = {
        let first = put(&tool.command[0]);
        let near = tool.dir.join(&first);
        if (first.contains('/') || first.contains('\\')) && near.is_file() { near.to_string_lossy().into_owned() } else { first }
    };
    let mut cmd = Command::new(&program);
    cmd.args(tool.command[1..].iter().map(|w| put(w)))
        .current_dir(if tool.dir.is_dir() { &tool.dir } else { scratch })
        .env_clear()
        .env("OB_STUDIO_TOOL", &tool.id)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for k in ["PATH", "LANG", "LC_ALL", "SYSTEMROOT", "TMPDIR"] {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    let mut child = cmd.spawn().map_err(|e| format!("`{program}` did not start: {e}"))?;
    let out = child.stdout.take().map(drain);
    let err = child.stderr.take().map(drain);
    let start = Instant::now();
    let limit = Duration::from_secs(tool.timeout);
    let (status, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(s)) => break (Some(s), false),
            Ok(None) if start.elapsed() >= limit => {
                let _ = child.kill();
                let _ = child.wait();
                break (None, true);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(15)),
            Err(e) => return Err(format!("`{program}`: {e}")),
        }
    };
    let stdout = out.and_then(|h| h.join().ok()).unwrap_or_default();
    let stderr = err.and_then(|h| h.join().ok()).unwrap_or_default();
    let mut ran = Ran { exit: status.and_then(|s| s.code()), timed_out, stdout, stderr, ..Ran::default() };
    if timed_out || ran.exit != Some(0) {
        return Ok(ran);
    }
    for (d, was) in &before {
        let now = std::fs::read_to_string(scratch.join(d)).unwrap_or_else(|_| was.clone());
        if now == *was {
            continue;
        }
        if tool.writes.iter().any(|w| w == d) && tool.output == Output::Step {
            ran.changed.insert((*d).to_string(), now);
        } else {
            ran.ignored.push((*d).to_string());
        }
    }
    Ok(ran)
}
