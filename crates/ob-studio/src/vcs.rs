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
//! - **Per-field merge**: the mod's documents are attributed to the merge driver (`merge=overbright-studio`,
//!   [`crate::vcs_merge`]), and `init` sets the driver in the repository's own git configuration when the folder is
//!   in one; two branches that changed different fields of a record merge cleanly, and a field both changed becomes
//!   a conflict entry instead of a conflict marker in the file.
//!
//! The tool writes two files into the mod's folder; the lines it adds sit between two marker lines, so running it
//! again changes nothing and a file the user has already written keeps its own lines. The one `git` it runs is
//! `git config` for the driver, in a repository that exists already (it never runs `git init`).

use std::path::Path;

/// The first and last line of the block the tool owns in each file.
const BEGIN: &str = "# >>> overbright-studio (version control)";
const END: &str = "# <<< overbright-studio";

/// `.gitattributes`: text files diff and merge as text with line feeds; images and sounds are binary.
const ATTRIBUTES_BASE: &str = "*.obmap text eol=lf\n\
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

/// `.gitattributes`'s block: the text and binary lines, then each document of the mod on the merge driver.
pub fn attributes() -> String {
    let mut s = ATTRIBUTES_BASE.to_string();
    for d in crate::vcs_merge::attributed_docs() {
        s.push_str(&format!("{d} merge={}\n", crate::vcs_merge::DRIVER));
    }
    s
}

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

/// Make the mod folder `dir` ready for git: `.gitattributes` and `.gitignore`, then the merge driver in the
/// repository's configuration when the folder is in one, as `(what, outcome)`.
pub fn init(dir: &Path) -> Result<Vec<(&'static str, Outcome)>, String> {
    let exe = std::env::current_exe().ok();
    init_with(dir, &crate::mcp::connect::program_near(exe.as_deref()))
}

/// [`init`] with the program the merge driver names.
pub fn init_with(dir: &Path, program: &Path) -> Result<Vec<(&'static str, Outcome)>, String> {
    let mut out =
        vec![(".gitattributes", put(dir, ".gitattributes", &attributes())?), (".gitignore", put(dir, ".gitignore", IGNORE)?)];
    if let Some(repo) = find_repo(dir) {
        out.push(("merge driver", set_driver(&repo, program)?));
    }
    Ok(out)
}

fn find_repo(dir: &Path) -> Option<std::path::PathBuf> {
    dir.ancestors().find(|d| d.join(".git").exists()).map(Path::to_path_buf)
}

/// The command git runs to merge one file.
pub fn driver_command(program: &Path) -> String {
    format!("{} vcs merge-driver %O %A %B %P", crate::mcp::connect::quote(&program.to_string_lossy()))
}

fn git_config(repo: &Path, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").arg("-C").arg(repo).arg("config").arg("--local").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set_driver(repo: &Path, program: &Path) -> Result<Outcome, String> {
    let key = format!("merge.{}.driver", crate::vcs_merge::DRIVER);
    let want = driver_command(program);
    let had = git_config(repo, &["--get", &key]);
    if had.as_deref() == Some(want.as_str()) {
        return Ok(Outcome::Unchanged);
    }
    let name_key = format!("merge.{}.name", crate::vcs_merge::DRIVER);
    for (k, v) in [(&key, want.as_str()), (&name_key, "Overbright Studio per-field merge")] {
        if git_config(repo, &[k, v]).is_none() {
            return Err(format!("`git config {k}` failed in {} (is git installed?)", repo.display()));
        }
    }
    Ok(if had.is_some() { Outcome::Updated } else { Outcome::Written })
}

/// Whether the repository's configuration names the merge driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverState {
    /// The folder is in no git repository.
    NoRepo,
    /// The repository does not have it (run `vcs init`).
    Missing,
    Ready,
}

impl DriverState {
    pub fn word(self) -> &'static str {
        match self {
            DriverState::NoRepo => "no repository",
            DriverState::Missing => "not set",
            DriverState::Ready => "ready",
        }
    }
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
    /// The per-field merge driver in the repository's git configuration.
    pub driver: DriverState,
}

impl Status {
    /// Both files are as `vcs init` writes them.
    pub fn ready(&self) -> bool {
        self.files.iter().all(|(_, s)| *s == FileState::Ready) && self.driver != DriverState::Missing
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
    let repo = find_repo(dir);
    let driver = match &repo {
        None => DriverState::NoRepo,
        Some(r) => {
            if git_config(r, &["--get", &format!("merge.{}.driver", crate::vcs_merge::DRIVER)]).is_some() {
                DriverState::Ready
            } else {
                DriverState::Missing
            }
        }
    };
    Status {
        driver,
        files: vec![
            (".gitattributes", state_of(dir, ".gitattributes", &attributes())),
            (".gitignore", state_of(dir, ".gitignore", IGNORE)),
        ],
        repo,
    }
}
