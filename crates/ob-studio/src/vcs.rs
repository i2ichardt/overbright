//! A mod as a git-friendly folder (`vcs init`, docs/modding/studio-cli.md "Version control"): the files a mod keeps
//! are text with stable content, so `git diff` shows the change an edit made and two branches that changed
//! different fields merge as text.
//!
//! - **Stable text**: `map.obmap` is written in one fixed order ([`ob_map::tools::map::format::MapMod::write`]:
//!   the same mod is the same bytes, an edit changes only its own lines), and `.gitattributes` pins every text
//!   file to line feeds, so a checkout on another system does not turn the whole file into one change.
//! - **Kept out**: Studio's own folder (`.editor/`: the history, the lock, the inbox, reference exports made from
//!   the game's files) and the Looks work files (`work/`) are local to one computer and are never committed.
//!
//! The tool writes two files into the mod's folder and runs no `git` itself; the lines it adds sit between two
//! marker lines, so running it again changes nothing and a file the user has already written keeps its own lines.

use std::path::Path;

/// The first and last line of the block the tool owns in each file.
const BEGIN: &str = "# >>> overbright-studio (version control)";
const END: &str = "# <<< overbright-studio";

/// `.gitattributes`: text files diff and merge as text with line feeds; images and sounds are binary.
pub const ATTRIBUTES: &str = "*.obmap text eol=lf\n\
*.toml text eol=lf\n\
*.json text eol=lf\n\
*.jsonl text eol=lf\n\
*.csv text eol=lf\n\
*.gltf text eol=lf\n\
*.md text eol=lf\n\
*.png binary\n\
*.wav binary\n\
*.bin binary\n\
*.obpk binary\n";

/// `.gitignore`: what stays on this computer.
pub const IGNORE: &str = "/.editor/\n/work/\n";

/// What the tool did to one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The file did not exist.
    Written,
    /// The file had lines of its own; the block was added or brought up to date.
    Updated,
    /// The block was already as it should be.
    Unchanged,
}

impl Outcome {
    pub fn word(self) -> &'static str {
        match self {
            Outcome::Written => "written",
            Outcome::Updated => "updated",
            Outcome::Unchanged => "unchanged",
        }
    }
}

fn block(lines: &str) -> String {
    format!("{BEGIN}\n{lines}{END}\n")
}

/// `existing` with the tool's block of `lines` in it: replaced when there, else added at the end.
fn with_block(existing: &str, lines: &str) -> String {
    let want = block(lines);
    if let (Some(a), Some(b)) = (existing.find(BEGIN), existing.find(END)) {
        if a < b {
            let end = existing[b..].find('\n').map_or(existing.len(), |n| b + n + 1);
            return format!("{}{}{}", &existing[..a], want, &existing[end..]);
        }
    }
    let mut out = existing.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&want);
    out
}

fn put(dir: &Path, name: &str, lines: &str) -> Result<Outcome, String> {
    let path = dir.join(name);
    let existing = match std::fs::read_to_string(&path) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let text = with_block(existing.as_deref().unwrap_or(""), lines);
    if existing.as_deref() == Some(text.as_str()) {
        return Ok(Outcome::Unchanged);
    }
    ob_core::platform::fs::write_atomic(&path, text.as_bytes(), false)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(if existing.is_none() { Outcome::Written } else { Outcome::Updated })
}

/// Make the mod folder `dir` ready for git: `.gitattributes` and `.gitignore`, as `(file, outcome)`.
pub fn init(dir: &Path) -> Result<Vec<(&'static str, Outcome)>, String> {
    Ok(vec![(".gitattributes", put(dir, ".gitattributes", ATTRIBUTES)?), (".gitignore", put(dir, ".gitignore", IGNORE)?)])
}

/// How one of the two files stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    /// No such file.
    Missing,
    /// The file is there with other lines, without the tool's block (or with an out-of-date one).
    Other,
    /// The tool's block is in it as it should be.
    Ready,
}

impl FileState {
    pub fn word(self) -> &'static str {
        match self {
            FileState::Missing => "missing",
            FileState::Other => "needs the lines",
            FileState::Ready => "ready",
        }
    }
}

/// Where the mod stands for git, without changing anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// `.gitattributes` and `.gitignore`.
    pub files: Vec<(&'static str, FileState)>,
    /// The folder that holds the `.git` the mod is in (the mod's own or one above it), when there is one.
    pub repo: Option<std::path::PathBuf>,
}

impl Status {
    /// Both files are as `vcs init` writes them.
    pub fn ready(&self) -> bool {
        self.files.iter().all(|(_, s)| *s == FileState::Ready)
    }
}

fn state_of(dir: &Path, name: &str, lines: &str) -> FileState {
    match std::fs::read_to_string(dir.join(name)) {
        Err(_) => FileState::Missing,
        Ok(t) if with_block(&t, lines) == t => FileState::Ready,
        Ok(_) => FileState::Other,
    }
}

/// The state of the mod folder `dir`: its two files and the git repository it is in.
pub fn status(dir: &Path) -> Status {
    let repo = dir.ancestors().find(|d| d.join(".git").exists()).map(Path::to_path_buf);
    Status {
        files: vec![
            (".gitattributes", state_of(dir, ".gitattributes", ATTRIBUTES)),
            (".gitignore", state_of(dir, ".gitignore", IGNORE)),
        ],
        repo,
    }
}
