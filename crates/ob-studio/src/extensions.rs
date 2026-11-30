//! Extensions (docs/modding/studio.md, "Extensions"): content other people make for Studio, as a folder or a `.zip`
//! with a manifest (`extension.toml`). An extension is user content: it is **data**. Nothing in it runs inside
//! Studio's process, and nothing runs at install. It declares what it adds (external tools, forms, templates, check
//! rules, MCP tools) and, for every command it declares, exactly what that command may read and write; a command
//! only starts when the user starts it, and only ever with the access it declared.
//!
//! * [`plan`] reads a source (a folder or a `.zip`) and checks it without copying anything: the manifest, the files
//!   it names, the access it asks for. [`Plan::lines`] is the list the install dialog shows before anything is copied.
//! * [`install`] copies the files into the extensions folder, one folder per extension, and runs nothing.
//! * [`list`], [`set_enabled`] and [`remove`] keep the installed ones: they can be turned off (the loaders skip
//!   them) and removed.
//! * [`Access`] is what a declared command may touch. The game's folder and the player's saves are never writable:
//!   a manifest that asks is refused at install, and [`Roots::may_write`] refuses them again when a command is
//!   started, even if a mod's folder lies inside one.
//!
//! The manifest is the type the other loaders of declared content share: [`Manifest::items`] lists every declared
//! tool, form, template, rule and MCP tool with its file or command line and its access.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The manifest's file name, at the root of the extension.
pub const FILE: &str = "extension.toml";
/// The manifest's `format`.
pub const FORMAT: &str = "overbright-extension/1";
/// The installed extensions' state file, in the extensions folder.
pub const STATE: &str = "extensions.json";
/// At most this many files in one extension, each at most [`MAX_FILE`] bytes, all together [`MAX_TOTAL`].
pub const MAX_FILES: usize = 200;
pub const MAX_FILE: u64 = 8 << 20;
pub const MAX_TOTAL: u64 = 32 << 20;
/// At most this many declared items.
pub const MAX_ITEMS: usize = 100;

/// Where the installed extensions live: `extensions` in Overbright's own folder (never the game's folder or the saves).
pub fn default_root() -> PathBuf {
    ob_core::platform::dirs::app().join("studio-extensions")
}

/// What an extension adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// An external program with a command line the user starts.
    Tool,
    /// A form (a set of fields Studio shows for a kind of content), as a data file.
    Form,
    /// A template for a new mod, as a data file.
    Template,
    /// A check rule, as a data file.
    Rule,
    /// A tool offered to connected agents, with a command line; it runs only when the user lets it.
    Mcp,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::Tool, Kind::Form, Kind::Template, Kind::Rule, Kind::Mcp];

    /// The manifest's table name (`[[tool]]`).
    pub fn table(self) -> &'static str {
        match self {
            Kind::Tool => "tool",
            Kind::Form => "form",
            Kind::Template => "template",
            Kind::Rule => "rule",
            Kind::Mcp => "mcp",
        }
    }

    /// What the install dialog calls them.
    pub fn plural(self) -> &'static str {
        match self {
            Kind::Tool => "External tools",
            Kind::Form => "Forms",
            Kind::Template => "Templates",
            Kind::Rule => "Check rules",
            Kind::Mcp => "MCP tools",
        }
    }

    /// The kind runs a command (the others are data files).
    pub fn runs(self) -> bool {
        matches!(self, Kind::Tool | Kind::Mcp)
    }
}

/// A place a declared command may read or write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// The open mod's folder (not its `.editor` folder).
    Mod,
    /// The game's folder. Read only.
    Game,
    /// The extension's own folder. Read only.
    Extension,
    /// A folder the user names when they start the command.
    Output,
}

impl Scope {
    pub fn word(self) -> &'static str {
        match self {
            Scope::Mod => "mod",
            Scope::Game => "game",
            Scope::Extension => "extension",
            Scope::Output => "output",
        }
    }

    pub fn from_word(w: &str) -> Option<Scope> {
        [Scope::Mod, Scope::Game, Scope::Extension, Scope::Output].into_iter().find(|s| s.word() == w)
    }

    /// What the install dialog says for it.
    pub fn says(self) -> &'static str {
        match self {
            Scope::Mod => "the open mod's folder",
            Scope::Game => "the game's folder",
            Scope::Extension => "its own folder",
            Scope::Output => "a folder you choose when you start it",
        }
    }

    pub fn writable(self) -> bool {
        matches!(self, Scope::Mod | Scope::Output)
    }
}

/// What one command may read and write.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Access {
    pub read: Vec<Scope>,
    pub write: Vec<Scope>,
}

impl Access {
    /// "reads the open mod's folder; writes a folder you choose when you start it" (or "reads and writes nothing").
    pub fn says(&self) -> String {
        let part = |verb: &str, list: &[Scope]| {
            (!list.is_empty()).then(|| format!("{verb} {}", list.iter().map(|s| s.says()).collect::<Vec<_>>().join(" and ")))
        };
        let parts: Vec<String> = [part("reads", &self.read), part("writes", &self.write)].into_iter().flatten().collect();
        if parts.is_empty() { "reads and writes nothing".into() } else { parts.join("; ") }
    }
}

/// One declared thing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub summary: String,
    /// A data file inside the extension (forms, templates, rules).
    pub file: Option<String>,
    /// The command line (tools, MCP tools): the program, then its arguments. `{mod}`, `{output}` and `{extension}`
    /// stand for the folders of those scopes.
    pub command: Vec<String>,
    pub access: Access,
}

impl Serialize for Kind {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.table())
    }
}
impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Kind, D::Error> {
        let w = String::deserialize(d)?;
        Kind::ALL.into_iter().find(|k| k.table() == w).ok_or_else(|| serde::de::Error::custom("not a kind"))
    }
}

/// A checked manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub title: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub items: Vec<Item>,
}

impl Manifest {
    /// The declared items of one kind.
    pub fn of(&self, kind: Kind) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| i.kind == kind)
    }

    /// Everything its commands may read and write, together.
    pub fn access(&self) -> Access {
        let mut read = BTreeSet::new();
        let mut write = BTreeSet::new();
        for i in &self.items {
            read.extend(i.access.read.iter().copied());
            write.extend(i.access.write.iter().copied());
        }
        Access { read: read.into_iter().collect(), write: write.into_iter().collect() }
    }

    /// The name to show: the title, else the name.
    pub fn shown(&self) -> &str {
        if self.title.is_empty() { &self.name } else { &self.title }
    }
}

fn valid_name(n: &str) -> bool {
    let b = n.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-' || *c == b'_')
}

/// A path inside the extension: relative, `/`-separated, no `..`, no drive.
pub fn safe_rel(rel: &str) -> bool {
    !rel.is_empty()
        && rel.len() <= 200
        && !rel.starts_with('/')
        && !rel.contains('\\')
        && !rel.contains(':')
        && !rel.chars().any(char::is_control)
        && rel.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn text(t: &toml::Table, key: &str, max: usize, at: &str) -> Result<String, String> {
    match t.get(key) {
        None => Ok(String::new()),
        Some(toml::Value::String(s)) if s.chars().count() <= max && !s.chars().any(char::is_control) => Ok(s.clone()),
        Some(toml::Value::String(_)) => Err(format!("{at}`{key}` is longer than {max} characters or has a control character")),
        Some(_) => Err(format!("{at}`{key}` is text")),
    }
}

fn only(t: &toml::Table, keys: &[&str], at: &str) -> Result<(), String> {
    match t.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(k) => Err(format!("{at}unknown key `{k}`")),
        None => Ok(()),
    }
}

fn scopes(t: &toml::Table, key: &str, write: bool, at: &str) -> Result<Vec<Scope>, String> {
    let Some(v) = t.get(key) else { return Ok(vec![]) };
    let list = v.as_array().ok_or_else(|| format!("{at}`{key}` is a list of places"))?;
    let mut out = Vec::new();
    for w in list {
        let w = w.as_str().ok_or_else(|| format!("{at}`{key}` is a list of places"))?;
        let s = Scope::from_word(w)
            .ok_or_else(|| format!("{at}`{w}` is not a place a command may touch (mod, game, extension or output)"))?;
        if write && !s.writable() {
            return Err(format!(
                "{at}a command may not write {}: only the open mod's folder and a folder the user chooses",
                s.says()
            ));
        }
        if !out.contains(&s) {
            out.push(s);
        }
    }
    Ok(out)
}

/// Read and check a manifest's text. The files it names are checked by [`plan`].
pub fn parse(src: &str) -> Result<Manifest, String> {
    let t: toml::Table = src.parse::<toml::Table>().map_err(|e| format!("{FILE}: {}", one_line(&e.to_string())))?;
    let root = "";
    only(&t, &["format", "name", "title", "version", "author", "description", "tool", "form", "template", "rule", "mcp"], root)?;
    if t.get("format").and_then(|f| f.as_str()) != Some(FORMAT) {
        return Err(format!("{FILE}: `format` must be \"{FORMAT}\""));
    }
    let name = text(&t, "name", 40, root)?;
    if !valid_name(&name) {
        return Err(format!("{FILE}: `name` is a short id of a-z, 0-9, - and _ (it names the extension's folder)"));
    }
    let version = text(&t, "version", 40, root)?;
    if semver::Version::parse(&version).is_err() {
        return Err(format!("{FILE}: `version` is a version number like 1.0.0"));
    }
    let mut items: Vec<Item> = Vec::new();
    for kind in Kind::ALL {
        let Some(v) = t.get(kind.table()) else { continue };
        let list = v.as_array().ok_or_else(|| format!("{FILE}: `{}` is a list of tables ([[{}]])", kind.table(), kind.table()))?;
        for (n, e) in list.iter().enumerate() {
            let at = format!("{FILE}: [[{}]] {}: ", kind.table(), n + 1);
            let e = e.as_table().ok_or_else(|| format!("{at}a table"))?;
            let keys: &[&str] = if kind.runs() {
                &["name", "summary", "command", "read", "write"]
            } else {
                &["name", "summary", "file"]
            };
            only(e, keys, &at)?;
            let iname = text(e, "name", 40, &at)?;
            if !valid_name(&iname) {
                return Err(format!("{at}`name` is a short id of a-z, 0-9, - and _"));
            }
            if items.iter().any(|i| i.kind == kind && i.name == iname) {
                return Err(format!("{at}`{iname}` is declared twice"));
            }
            let summary = text(e, "summary", 200, &at)?;
            let (mut file, mut command, mut access) = (None, vec![], Access::default());
            if kind.runs() {
                let c = e.get("command").and_then(|c| c.as_array()).filter(|c| !c.is_empty());
                let c = c.ok_or_else(|| format!("{at}`command` is the program and its arguments, as a list of text"))?;
                for w in c {
                    let w = w.as_str().filter(|w| w.len() <= 500 && !w.chars().any(char::is_control));
                    command.push(w.ok_or_else(|| format!("{at}`command` is a list of short text"))?.to_string());
                }
                let program = &command[0];
                if program.starts_with('/') || program.contains('\\') || program.contains(':') || program.split('/').any(|p| p == "..") {
                    return Err(format!(
                        "{at}the program is a name found on the PATH or a path inside the extension, not `{program}`"
                    ));
                }
                access = Access { read: scopes(e, "read", false, &at)?, write: scopes(e, "write", true, &at)? };
            } else {
                let f = text(e, "file", 200, &at)?;
                if !safe_rel(&f) {
                    return Err(format!("{at}`file` is a path inside the extension"));
                }
                file = Some(f);
            }
            items.push(Item { kind, name: iname, summary, file, command, access });
        }
    }
    if items.len() > MAX_ITEMS {
        return Err(format!("{FILE}: at most {MAX_ITEMS} things in one extension"));
    }
    Ok(Manifest {
        name,
        title: text(&t, "title", 80, root)?,
        version,
        author: text(&t, "author", 80, root)?,
        description: text(&t, "description", 400, root)?,
        items,
    })
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One file of an extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanFile {
    pub rel: String,
    pub size: u64,
}

/// Where an extension comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Source {
    Folder(PathBuf),
    Zip(PathBuf),
}

/// What installing would do: the checked manifest and the files it would copy. Nothing is copied by making one.
#[derive(Clone, Debug)]
pub struct Plan {
    pub manifest: Manifest,
    pub files: Vec<PlanFile>,
    pub bytes: u64,
    /// The version already installed under this name, if any (installing replaces it).
    pub replaces: Option<String>,
    source: Source,
}

impl Plan {
    /// The lines the install dialog shows before anything is copied.
    pub fn lines(&self) -> Vec<String> {
        let m = &self.manifest;
        let mut v = vec![format!("{} {}", m.shown(), m.version)];
        if !m.author.is_empty() {
            v.push(format!("by {}", m.author));
        }
        if !m.description.is_empty() {
            v.push(m.description.clone());
        }
        if let Some(old) = &self.replaces {
            v.push(format!("Replaces the installed version {old}"));
        }
        for k in Kind::ALL {
            let items: Vec<&Item> = m.of(k).collect();
            if items.is_empty() {
                continue;
            }
            v.push(format!("{}: {}", k.plural(), items.len()));
            for i in items {
                let what = if i.summary.is_empty() { i.name.clone() } else { format!("{} - {}", i.name, i.summary) };
                v.push(if k.runs() {
                    format!("  {what} (runs `{}`; {})", i.command.join(" "), i.access.says())
                } else {
                    format!("  {what}")
                });
            }
        }
        v.push(format!("May read: {}", scope_list(&m.access().read)));
        v.push(format!("May write: {}", scope_list(&m.access().write)));
        v.push("Never touches your saves or the game's folder; it can only write where a command above says".into());
        v.push(format!("Copies {} files ({} KB) into Studio's extensions folder", self.files.len(), self.bytes.div_ceil(1024)));
        v.push("Nothing runs when it is installed: a command starts only when you start it".into());
        v
    }

    /// A short line for lists: what it adds, in numbers.
    pub fn adds(m: &Manifest) -> String {
        let parts: Vec<String> = Kind::ALL
            .into_iter()
            .filter_map(|k| {
                let n = m.of(k).count();
                (n > 0).then(|| format!("{n} {}", if n == 1 { k.singular() } else { k.plural_lower() }))
            })
            .collect();
        if parts.is_empty() { "nothing".into() } else { parts.join(", ") }
    }
}

impl Kind {
    fn singular(self) -> &'static str {
        match self {
            Kind::Tool => "tool",
            Kind::Form => "form",
            Kind::Template => "template",
            Kind::Rule => "rule",
            Kind::Mcp => "MCP tool",
        }
    }
    fn plural_lower(self) -> &'static str {
        match self {
            Kind::Tool => "tools",
            Kind::Form => "forms",
            Kind::Template => "templates",
            Kind::Rule => "rules",
            Kind::Mcp => "MCP tools",
        }
    }
}

fn scope_list(l: &[Scope]) -> String {
    if l.is_empty() { "nothing".into() } else { l.iter().map(|s| s.says()).collect::<Vec<_>>().join(", ") }
}

fn walk(dir: &Path, rel: &str, depth: usize, out: &mut Vec<PlanFile>) -> Result<(), String> {
    if depth > 8 {
        return Err("folders inside folders more than 8 deep".into());
    }
    let mut names: Vec<_> = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().collect();
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let meta = std::fs::symlink_metadata(e.path()).map_err(|e| format!("{r}: {e}"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("{r} is a link; an extension holds plain files only"));
        }
        if !safe_rel(&r) {
            return Err(format!("{r} is not a name an extension may have"));
        }
        if meta.is_dir() {
            walk(&e.path(), &r, depth + 1, out)?;
        } else if meta.is_file() {
            out.push(PlanFile { rel: r, size: meta.len() });
        } else {
            return Err(format!("{r} is not a plain file"));
        }
        if out.len() > MAX_FILES {
            return Err(format!("more than {MAX_FILES} files"));
        }
    }
    Ok(())
}

/// Read and check the extension at `source` (a folder with [`FILE`] at its root, or a `.zip` with it at its root)
/// without copying anything. `root` is the extensions folder, to say what an install would replace.
pub fn plan(root: &Path, source: &Path) -> Result<Plan, String> {
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", source.display());
    let (files, manifest_text, src) = if source.is_dir() {
        let mut files = Vec::new();
        walk(source, "", 0, &mut files).map_err(|e| at(&e))?;
        let text = std::fs::read_to_string(source.join(FILE)).map_err(|_| at(&format!("no {FILE} at its top")))?;
        (files, text, Source::Folder(source.to_path_buf()))
    } else if source.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
        if std::fs::metadata(source).map_err(|e| at(&e))?.len() > MAX_TOTAL {
            return Err(at(&"too large for an extension"));
        }
        let zip = ob_formats::formats::zip::Zip::open(source).map_err(|e| at(&format!("{e:#}")))?;
        let mut files = Vec::new();
        for e in &zip.entries {
            if e.name.ends_with('/') {
                continue;
            }
            if !safe_rel(&e.name) {
                return Err(at(&format!("{} is not a name an extension may have", e.name)));
            }
            files.push(PlanFile { rel: e.name.clone(), size: e.size as u64 });
            if files.len() > MAX_FILES {
                return Err(at(&format!("more than {MAX_FILES} files")));
            }
        }
        let e = zip.find(FILE).ok_or_else(|| at(&format!("no {FILE} at its top")))?;
        let text = String::from_utf8(zip.read(e).map_err(|e| at(&format!("{e:#}")))?).map_err(|_| at(&"the manifest is not text"))?;
        (files, text, Source::Zip(source.to_path_buf()))
    } else {
        return Err(at(&"an extension is a folder or a .zip"));
    };
    let manifest = parse(&manifest_text).map_err(|e| at(&e))?;
    let bytes: u64 = files.iter().map(|f| f.size).sum();
    if let Some(f) = files.iter().find(|f| f.size > MAX_FILE) {
        return Err(at(&format!("{} is larger than {} MB", f.rel, MAX_FILE >> 20)));
    }
    if bytes > MAX_TOTAL {
        return Err(at(&format!("more than {} MB in all", MAX_TOTAL >> 20)));
    }
    for i in &manifest.items {
        if let Some(f) = &i.file
            && !files.iter().any(|x| &x.rel == f)
        {
            return Err(at(&format!("{} `{}` names {f}, which is not in the extension", i.kind.table(), i.name)));
        }
    }
    let replaces = list(root).into_iter().find(|i| i.name == manifest.name).and_then(|i| i.manifest.ok()).map(|m| m.version);
    Ok(Plan { manifest, files, bytes, replaces, source: src })
}

/// One installed extension.
#[derive(Clone, Debug)]
pub struct Installed {
    /// Its folder's name (the manifest's `name`).
    pub name: String,
    pub dir: PathBuf,
    /// Its manifest as it is on the disk now, or why it does not read.
    pub manifest: Result<Manifest, String>,
    pub enabled: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    /// Names turned off.
    #[serde(default)]
    off: Vec<String>,
}

fn read_state(root: &Path) -> State {
    std::fs::read_to_string(root.join(STATE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_state(root: &Path, s: &State) -> Result<(), String> {
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())? + "\n";
    std::fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    ob_core::platform::fs::write_atomic(&root.join(STATE), text.as_bytes(), false).map_err(|e| e.to_string())
}

/// The installed extensions, by name.
pub fn list(root: &Path) -> Vec<Installed> {
    let state = read_state(root);
    let mut out: Vec<Installed> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir() && valid_name(&e.file_name().to_string_lossy()))
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let manifest = std::fs::read_to_string(e.path().join(FILE))
                .map_err(|e| format!("{FILE}: {e}"))
                .and_then(|t| parse(&t))
                .and_then(|m| if m.name == name { Ok(m) } else { Err(format!("{FILE}: `name` is not {name}")) });
            Installed { enabled: !state.off.contains(&name), dir: e.path(), name, manifest }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The installed extensions that are on and read: what the loaders of declared content take.
pub fn enabled(root: &Path) -> Vec<(PathBuf, Manifest)> {
    list(root).into_iter().filter(|i| i.enabled).filter_map(|i| i.manifest.ok().map(|m| (i.dir, m))).collect()
}

/// Install the planned extension: its files into `root/<name>`, nothing run. An installed one of the same name is
/// replaced and keeps its on/off state. The source is checked again against the plan, so a source changed since the
/// dialog showed it is refused.
pub fn install(root: &Path, plan: &Plan) -> Result<Installed, String> {
    let name = plan.manifest.name.clone();
    let again = self::plan(root, &plan.source_path()).map_err(|e| format!("changed since it was shown: {e}"))?;
    if again.manifest != plan.manifest || again.files != plan.files {
        return Err("the extension changed since it was shown; look at it again".into());
    }
    std::fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let stage = root.join(format!(".incoming-{name}"));
    let _ = std::fs::remove_dir_all(&stage);
    let result = (|| -> Result<(), String> {
        std::fs::create_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
        match &plan.source {
            Source::Folder(dir) => {
                for f in &plan.files {
                    let to = stage.join(&f.rel);
                    if let Some(p) = to.parent() {
                        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
                    }
                    std::fs::copy(dir.join(&f.rel), &to).map_err(|e| format!("{}: {e}", f.rel))?;
                }
            }
            Source::Zip(path) => {
                let zip = ob_formats::formats::zip::Zip::open(path).map_err(|e| format!("{e:#}"))?;
                for f in &plan.files {
                    let e = zip.find(&f.rel).ok_or_else(|| format!("{} is gone from the archive", f.rel))?;
                    let bytes = zip.read(e).map_err(|e| format!("{}: {e:#}", f.rel))?;
                    if bytes.len() as u64 != f.size {
                        return Err(format!("{} is not the size the archive said", f.rel));
                    }
                    let to = stage.join(&f.rel);
                    if let Some(p) = to.parent() {
                        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
                    }
                    std::fs::write(&to, bytes).map_err(|e| format!("{}: {e}", f.rel))?;
                }
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(e);
    }
    let dir = root.join(&name);
    let old = root.join(format!(".replaced-{name}"));
    let _ = std::fs::remove_dir_all(&old);
    if dir.exists() {
        std::fs::rename(&dir, &old).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if let Err(e) = std::fs::rename(&stage, &dir) {
        if old.exists() {
            let _ = std::fs::rename(&old, &dir);
        }
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("{}: {e}", dir.display()));
    }
    let _ = std::fs::remove_dir_all(&old);
    list(root).into_iter().find(|i| i.name == name).ok_or_else(|| "installed, but not found again".into())
}

impl Plan {
    fn source_path(&self) -> PathBuf {
        match &self.source {
            Source::Folder(p) | Source::Zip(p) => p.clone(),
        }
    }
}

/// Turn an installed extension on or off. Off: the loaders skip it; its files stay.
pub fn set_enabled(root: &Path, name: &str, on: bool) -> Result<(), String> {
    if !list(root).iter().any(|i| i.name == name) {
        return Err(format!("no extension `{name}` is installed"));
    }
    let mut s = read_state(root);
    s.off.retain(|n| n != name);
    if !on {
        s.off.push(name.to_string());
        s.off.sort();
    }
    write_state(root, &s)
}

/// Remove an installed extension: its folder and its state. Nothing outside `root/<name>` is touched.
pub fn remove(root: &Path, name: &str) -> Result<(), String> {
    if !valid_name(name) || !list(root).iter().any(|i| i.name == name) {
        return Err(format!("no extension `{name}` is installed"));
    }
    std::fs::remove_dir_all(root.join(name)).map_err(|e| format!("{name}: {e}"))?;
    let mut s = read_state(root);
    s.off.retain(|n| n != name);
    write_state(root, &s)
}

/// The folders a command's access is measured against, when the user starts it.
#[derive(Clone, Debug, Default)]
pub struct Roots {
    /// The open mod's folder.
    pub mod_dir: Option<PathBuf>,
    /// The folder the user named for output.
    pub output: Option<PathBuf>,
    /// The game's folder.
    pub game: Option<PathBuf>,
    /// The extension's own folder.
    pub extension: Option<PathBuf>,
    /// The player's saves folder, and any other folder that is never written ([`ob_core::platform::dirs::data_home`]).
    pub never: Vec<PathBuf>,
}

fn clean(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

impl Roots {
    /// The roots of a command started on the mod `mod_dir`, with the player's own folders filled in.
    pub fn for_start(mod_dir: &Path, output: Option<&Path>, game: Option<&Path>, extension: &Path) -> Roots {
        Roots {
            mod_dir: Some(mod_dir.to_path_buf()),
            output: output.map(Path::to_path_buf),
            game: game.map(Path::to_path_buf),
            extension: Some(extension.to_path_buf()),
            never: vec![ob_core::platform::dirs::data_home()],
        }
    }

    fn root(&self, s: Scope) -> Option<&PathBuf> {
        match s {
            Scope::Mod => self.mod_dir.as_ref(),
            Scope::Output => self.output.as_ref(),
            Scope::Game => self.game.as_ref(),
            Scope::Extension => self.extension.as_ref(),
        }
    }

    fn inside(&self, s: Scope, path: &Path) -> bool {
        let p = clean(path);
        self.root(s).is_some_and(|r| p.starts_with(clean(r)))
    }

    /// Whether a command with `access` may read `path`.
    pub fn may_read(&self, access: &Access, path: &Path) -> bool {
        access.read.iter().chain(&access.write).any(|s| self.inside(*s, path))
    }

    /// Whether a command with `access` may write `path`: inside a place it declared for writing, and never inside
    /// the game's folder, the player's saves, the extension's own folder or the mod's own `.editor` folder (the
    /// history is Studio's).
    pub fn may_write(&self, access: &Access, path: &Path) -> bool {
        let p = clean(path);
        if self.game.iter().chain(&self.extension).chain(&self.never).any(|r| p.starts_with(clean(r))) {
            return false;
        }
        if self.mod_dir.as_ref().is_some_and(|m| p.starts_with(clean(&m.join(ob_map::tools::map::store::EDITOR_DIR)))) {
            return false;
        }
        access.write.iter().any(|s| s.writable() && self.inside(*s, path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
format = "overbright-extension/1"
name = "slope-tools"
title = "Slope tools"
version = "1.2.0"
author = "Someone"
description = "Reports road slopes."

[[tool]]
name = "slope-report"
summary = "Report the steepest roads"
command = ["python3", "slope.py", "{mod}"]
read = ["mod", "game"]
write = ["output"]

[[form]]
name = "bridge"
file = "forms/bridge.toml"

[[mcp]]
name = "slope-report"
command = ["python3", "slope.py"]
read = ["mod"]
"#;

    #[test]
    fn a_manifest_reads_and_says_what_it_adds() {
        let m = parse(GOOD).unwrap();
        assert_eq!((m.name.as_str(), m.version.as_str()), ("slope-tools", "1.2.0"));
        assert_eq!(Plan::adds(&m), "1 tool, 1 form, 1 MCP tool");
        assert_eq!(m.access().read, vec![Scope::Mod, Scope::Game]);
        assert_eq!(m.access().write, vec![Scope::Output]);
        assert_eq!(m.items[0].access.says(), "reads the open mod's folder and the game's folder; writes a folder you choose when you start it");
    }

    #[test]
    fn a_manifest_that_asks_for_the_game_or_the_saves_is_refused() {
        for (bad, why) in [
            (GOOD.replace("write = [\"output\"]", "write = [\"game\"]"), "may not write the game's folder"),
            (GOOD.replace("write = [\"output\"]", "write = [\"extension\"]"), "may not write its own folder"),
            (GOOD.replace("write = [\"output\"]", "write = [\"saves\"]"), "`saves` is not a place"),
            (GOOD.replace("\"python3\", \"slope.py\", \"{mod}\"", "\"/usr/bin/python3\""), "not `/usr/bin/python3`"),
            (GOOD.replace("version = \"1.2.0\"", "version = \"one\""), "version number"),
            (GOOD.replace("name = \"slope-tools\"", "name = \"../x\""), "short id"),
            (GOOD.replace("file = \"forms/bridge.toml\"", "file = \"../bridge.toml\""), "a path inside the extension"),
            (format!("{GOOD}\n[[tool]]\nname = \"x\"\ncommand = [\"a\"]\nrun_at_install = true\n"), "unknown key `run_at_install`"),
            (GOOD.replace("overbright-extension/1", "overbright-extension/2"), "`format` must be"),
        ] {
            let e = parse(&bad).unwrap_err();
            assert!(e.contains(why), "{why}: {e}");
        }
    }

    #[test]
    fn access_never_reaches_the_game_the_saves_or_the_history() {
        let r = Roots {
            mod_dir: Some("/m/harbour".into()),
            output: Some("/out".into()),
            game: Some("/g".into()),
            extension: Some("/x/ext".into()),
            never: vec!["/m/harbour/saves".into()],
        };
        let a = Access { read: vec![Scope::Mod, Scope::Game], write: vec![Scope::Mod, Scope::Output] };
        assert!(r.may_read(&a, Path::new("/g/GLOBAL/GLOBALB.BUN")));
        assert!(!r.may_write(&a, Path::new("/g/GLOBAL/GLOBALB.BUN")));
        assert!(r.may_write(&a, Path::new("/m/harbour/report.txt")));
        assert!(r.may_write(&a, Path::new("/out/a.txt")));
        assert!(!r.may_write(&a, Path::new("/m/harbour/.editor/history.journal")), "the history is Studio's");
        assert!(!r.may_write(&a, Path::new("/m/harbour/saves/PROFILE")), "saves are never written");
        assert!(!r.may_write(&a, Path::new("/m/harbour/../other/x")), "a .. does not get out");
        assert!(!r.may_write(&a, Path::new("/x/ext/own.txt")));
        assert!(!r.may_read(&Access::default(), Path::new("/m/harbour/map.obmap")));
    }
}
