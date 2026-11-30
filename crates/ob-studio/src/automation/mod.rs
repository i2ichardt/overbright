//! Studio's automation as data (docs/modding/studio-automation.md): what a mod, or Studio's own folder, declares in
//! files and Studio shows and runs from its window and the command line.
//!
//! * [`tools`]: external tools, a command line run on a file of the mod, its output shown or taken back as one
//!   history step. A tool runs only when the user starts it (never as an agent's tool).
//! * [`forms`]: the fields of a record, with their defaults and checks.
//! * [`templates`]: a new race, prop or record made from a template, as one history step.
//! * [`rules`]: rules for the checks, run with the built-in ones.
//! * [`script`]: a history step as the command line that makes the same edit, and a pasted line run as one step.
//!
//! The files live in `studio/<kind>/` in a mod's folder, in `<kind>/` in Studio's own folder, and a few are
//! built in; the same id in a nearer place wins (the mod's, then Studio's, then the built-in one). A file that does
//! not read is listed with why and never stops the others.

pub mod forms;
pub mod rules;
pub mod script;
pub mod templates;
pub mod tools;

use std::path::{Path, PathBuf};

use serde::Serialize;

/// The folder in a mod that holds its automation files.
pub const DIR: &str = "studio";
/// The largest declaration file read.
pub const MAX_FILE: u64 = 256 * 1024;

/// Where a declaration came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Studio itself.
    Builtin,
    /// Studio's own folder (all your mods).
    Studio,
    /// The open mod's `studio/` folder.
    Mod,
}

impl Origin {
    /// Its word in the lists.
    pub fn word(self) -> &'static str {
        match self {
            Origin::Builtin => "built in",
            Origin::Studio => "Studio",
            Origin::Mod => "this mod",
        }
    }
}

/// Where the files are looked for.
#[derive(Clone, Debug, Default)]
pub struct Roots {
    /// The open mod's folder (its `studio/` folder holds the files).
    pub mod_dir: Option<PathBuf>,
    /// Studio's own folder.
    pub studio: Option<PathBuf>,
}

impl Roots {
    /// Studio's own folder as the programs have it.
    pub fn own_folder() -> PathBuf {
        ob_core::platform::dirs::config().join(DIR)
    }

    /// The open mod, with Studio's own folder.
    pub fn of(mod_dir: &Path) -> Roots {
        Roots { mod_dir: Some(mod_dir.to_path_buf()), studio: Some(Roots::own_folder()) }
    }
}

/// A declaration file that does not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unread {
    pub origin: Origin,
    pub file: String,
    pub why: String,
}

/// The declarations of one kind, and the files that did not read.
#[derive(Clone, Debug)]
pub struct Loaded<T> {
    pub items: Vec<T>,
    pub unread: Vec<Unread>,
}

impl<T> Default for Loaded<T> {
    fn default() -> Self {
        Loaded { items: Vec::new(), unread: Vec::new() }
    }
}

/// One declaration file found.
pub struct Source {
    pub origin: Origin,
    /// The file's name without its extension: the id.
    pub id: String,
    /// The file (for a built-in one, its name).
    pub path: PathBuf,
    pub text: Result<String, String>,
}

fn read_dir(origin: Origin, dir: &Path, out: &mut Vec<Source>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml") && p.is_file())
        .collect();
    names.sort();
    for path in names {
        let id = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let text = match std::fs::metadata(&path) {
            Ok(m) if m.len() > MAX_FILE => Err(format!("longer than {} KiB", MAX_FILE / 1024)),
            Ok(_) => std::fs::read_to_string(&path).map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        out.push(Source { origin, id, path, text });
    }
}

/// The files of kind `sub` (`tools`, `forms`, `templates`, `rules`): the built-in ones, Studio's own, the mod's. An
/// id found in a nearer place replaces the farther one.
pub fn sources(roots: &Roots, sub: &str, builtin: &[(&str, &str)]) -> Vec<Source> {
    let mut all: Vec<Source> = builtin
        .iter()
        .map(|(id, text)| Source {
            origin: Origin::Builtin,
            id: (*id).to_string(),
            path: PathBuf::from(format!("{id}.toml")),
            text: Ok((*text).to_string()),
        })
        .collect();
    if let Some(s) = &roots.studio {
        read_dir(Origin::Studio, &s.join(sub), &mut all);
    }
    if let Some(m) = &roots.mod_dir {
        read_dir(Origin::Mod, &m.join(DIR).join(sub), &mut all);
    }
    // A nearer origin sorts after the farther one: keep the last of each id.
    let mut kept: Vec<Source> = Vec::new();
    for s in all {
        kept.retain(|k| k.id != s.id);
        kept.push(s);
    }
    kept.sort_by(|a, b| a.id.cmp(&b.id));
    kept
}

/// Read every file of kind `sub` with `parse` (which gets the file's id, origin, folder and text).
pub fn load<T>(
    roots: &Roots,
    sub: &str,
    builtin: &[(&str, &str)],
    mut parse: impl FnMut(&str, Origin, &Path, &str) -> Result<T, String>,
) -> Loaded<T> {
    let mut out = Loaded::default();
    for s in sources(roots, sub, builtin) {
        let folder = s.path.parent().map(Path::to_path_buf).unwrap_or_default();
        let r = s.text.and_then(|t| parse(&s.id, s.origin, &folder, &t));
        match r {
            Ok(v) => out.items.push(v),
            Err(why) => out.unread.push(Unread { origin: s.origin, file: format!("{sub}/{}.toml", s.id), why }),
        }
    }
    out
}

/// A declaration's id: lower case letters, digits, `-` and `_`.
pub fn valid_id(id: &str) -> bool {
    ob_map::tools::map::format::valid_id(id)
}

/// The text of a TOML error in a line.
pub fn toml_why(e: &toml::de::Error) -> String {
    e.to_string().lines().filter(|l| !l.trim().is_empty()).last().unwrap_or("does not read").trim().to_string()
}
